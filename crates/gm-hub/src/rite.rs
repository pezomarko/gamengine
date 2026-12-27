//! The rite as an act (START.md 3.2): what its card shows, and the one transaction that
//! binds a character's build, wakes its Essence in a weapon it carries and opens the
//! arena (the trial `rite`). Nothing else in the game cannot be undone.
//!
//! **The card and the bind are tied by the build's number** (`characters.build_seq`,
//! MATRIX.md 25.2: raised by a trigger at every write of the build). The card carries
//! the build as the row holds it and that number; the bind names the number, and under
//! the character's row lock refuses a row whose number is another. So the build that is
//! fixed is the build that was shown, whatever was asked for in between and however
//! late it landed. Rejected: binding whatever the row holds (a card could show one build
//! and fix another); sending the build back to be compared (the number says the same in
//! eight bytes, without leaning on a build's equality through two encodings, and it is
//! what a zone already knows its body by).
//!
//! **Every stage before it** (START.md 5): the rite is for a character that has passed all
//! of them, as the pack lists them, the first blow too ([`first_missing`]). It is asked for
//! once more here, under the lock, though the passes themselves are written in their order
//! (`ladder::first_comes`): this is the act that cannot be undone, and it leans on nothing.
//!
//! **The Essence wakes in the weapon chosen**, not in whatever is in hand: a weapon the
//! character carries (its own inventory: not at its stall, not in storage), offered in
//! no open trade, whose model has a form, **and that the hands of its control style take**:
//! the rite fixes the style for good, the Essence wakes once and moves between weapons of
//! one form alone, so a First Person character that woke it in the dagger in its bag would
//! have a Signature it could never use (seen on the card in the real client, 2026-12-24:
//! the dagger was all it offered). None chosen: bound without one, and such a
//! character wakes it once later, at an altar. A character whose Essence is awake
//! already keeps it (the Warden's fall woke it in the weapon in hand for some hours of
//! 2026-12-24, before the rite was an act): its card offers no weapon and its bind
//! binds; moving an Essence is the smith's (`Economy::infuse`).

use gm_core::build::Build;
use gm_core::vocab::Mode;
use gm_hub_proto::protocol::{RiteCard, RiteForm, RiteOther};
use gm_net::control::RITE;
use sqlx::Row;
use tracing::error;

use crate::economy::{EconError, Economy, Tx, character_holder, internal, lock_holders, weapon_in};
use crate::ladder::{Step, passes_of};

/// The rite's card, and the number of the build it shows: what the bind must name.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub card: RiteCard,
    pub build_seq: u64,
}

/// What a bind did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    /// This bind wrote the `rite`: the character was unbound until now. False for the
    /// one late waking of a character bound without an Essence.
    pub first: bool,
    /// The form the Essence woke in with this bind, if it did.
    pub woke: Option<String>,
    /// The form of the character's Essence after it: the one that woke, or the one it
    /// had; none: bound without one.
    pub form: Option<String>,
}

/// Why the rite was not performed. Nothing was written. (`words::rite` says each to the
/// player.)
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The character does not play in the asking zone (any more).
    Elsewhere,
    /// A stage before the rite is not passed: the trial of the first one missing.
    Stage(String),
    /// The build's number is not the one the card showed: the build changed since.
    BuildChanged,
    /// The build has abilities slotted by hand (a preset's; MATRIX.md 20: nothing is
    /// bought). A change of build refuses such a build; the one act that cannot be undone
    /// does not fix one that slipped in at another door.
    Bought,
    /// Bound already, and nothing is left to wake.
    Done,
    /// A weapon was chosen and the Essence is awake already.
    Awake,
    /// The weapon chosen is not in the character's inventory.
    NotCarried,
    /// It is for sale at the character's own stall.
    Listed,
    /// It is offered in an open trade.
    Offered,
    /// It takes no form (a firearm; a thing that is no weapon).
    NoForm,
    /// It takes one, and the control style the rite fixes does not hold it: the words for
    /// the player (`economy::fits`).
    NotHeld(String),
    Other(EconError),
}

impl From<EconError> for Refused {
    fn from(e: EconError) -> Refused {
        Refused::Other(e)
    }
}

/// The trial of the first stage before the rite that `passed` lacks (START.md 5): every
/// stage of the journey's own part the pack lists before the one whose trial is the rite
/// ("Stages in parts": another part's are not asked). None: the rite may be performed.
pub fn first_missing<'a>(ladder: &'a [Step], passed: &[String]) -> Option<&'a str> {
    ladder
        .iter()
        .take_while(|s| s.trial != RITE)
        .find(|s| s.journey && !passed.contains(&s.trial))
        .map(|s| s.trial.as_str())
}

/// What the Essence would become in the weapons that are not on the card: each form once, with
/// the first template of `kinds` (the content's order) it takes in a hand of the style `mode`.
pub fn others_of<'a>(
    kinds: impl Iterator<Item = &'a str>,
    mode: Mode,
    forms: &[RiteForm],
    wakes_in: impl Fn(Mode, &str) -> Result<String, Refused>,
) -> Vec<RiteOther> {
    let mut others: Vec<RiteOther> = Vec::new();
    for template in kinds {
        let Ok(form) = wakes_in(mode, template) else {
            continue;
        };
        if forms.iter().any(|f| f.form == form) || others.iter().any(|o| o.form == form) {
            continue;
        }
        let template = template.to_string();
        others.push(RiteOther { template, form });
    }
    others
}

/// The form the Essence would take in `item`, which must be a weapon `character`, whose
/// build has the style `mode`, may choose at the rite: in its own inventory `inv` (locked by
/// the caller: nothing leaves it meanwhile), in no open trade, one it `wakes_in`.
async fn chosen(
    tx: &mut Tx<'_>,
    character: i64,
    inv: i64,
    item: i64,
    mode: Mode,
    wakes_in: &impl Fn(Mode, &str) -> Result<String, Refused>,
) -> Result<String, Refused> {
    let row = sqlx::query(
        "select i.template, i.holder_id, \
         exists (select 1 from trade_items t join trades tr on tr.id = t.trade_id \
         where t.item_id = i.id and tr.state = 'open') as offered, \
         exists (select 1 from listings l join stalls s on s.id = l.stall_id \
         where l.item_id = i.id and s.owner_character = $2) as listed \
         from items i where i.id = $1 for update of i",
    )
    .bind(item)
    .bind(character)
    .fetch_optional(&mut **tx)
    .await
    .map_err(internal)?
    .ok_or(Refused::NotCarried)?;
    if row.try_get::<bool, _>("listed").map_err(internal)? {
        return Err(Refused::Listed);
    }
    if row
        .try_get::<Option<i64>, _>("holder_id")
        .map_err(internal)?
        != Some(inv)
    {
        return Err(Refused::NotCarried);
    }
    if row.try_get::<bool, _>("offered").map_err(internal)? {
        return Err(Refused::Offered);
    }
    let template: String = row.try_get("template").map_err(internal)?;
    wakes_in(mode, &template)
}

/// The build of a character's row, which every one the hub made parses.
fn build_of(row: &sqlx::postgres::PgRow, character: i64) -> Result<Build, EconError> {
    serde_json::from_value(row.try_get("build").map_err(internal)?).map_err(|e| {
        error!(character, "stored build does not parse: {e}");
        EconError::Internal
    })
}

impl Economy {
    /// The rite's card for `character` (START.md 3.2): whether the rite may be performed
    /// (every stage before it is passed), whether it was, the build the rite fixes with
    /// its number, and the weapons the Essence may wake in (`wakes_in`: the form it takes in
    /// a template for a control style, or why none), the one in hand first. A character whose
    /// Essence is awake is offered none. What the weapons it does not carry would wake is the
    /// content's to say (`others_of`). Reads only: looking at the card changes nothing.
    pub async fn rite_view(
        &self,
        character: i64,
        wakes_in: impl Fn(Mode, &str) -> Result<String, Refused>,
    ) -> Result<Shown, EconError> {
        let mut tx = self.begin().await?;
        // The build and its number in one statement: the number is of that build.
        let row =
            sqlx::query("select build, build_seq, essence_form from characters where id = $1")
                .bind(character)
                .fetch_optional(&mut *tx)
                .await
                .map_err(internal)?
                .ok_or(EconError::NotFound)?;
        let build = build_of(&row, character)?;
        let mode = build.mode;
        let build_seq: i64 = row.try_get("build_seq").map_err(internal)?;
        let essence: Option<String> = row.try_get("essence_form").map_err(internal)?;
        let passed = passes_of(&mut tx, character).await?;
        let bound = passed.iter().any(|t| t == RITE);
        let in_hand = weapon_in(&mut tx, character).await?;
        let mut forms = Vec::new();
        if essence.is_none() {
            let inv = character_holder(&mut tx, character).await?;
            // (What is offered in an open trade is not offered here: the bind refuses it.)
            let carried: Vec<(i64, String)> = sqlx::query_as(
                "select i.id, i.template from items i where i.holder_id = $1 and not exists \
                 (select 1 from trade_items t join trades tr on tr.id = t.trade_id \
                 where t.item_id = i.id and tr.state = 'open') order by i.id",
            )
            .bind(inv)
            .fetch_all(&mut *tx)
            .await
            .map_err(internal)?;
            for (item, template) in carried {
                let Ok(form) = wakes_in(mode, &template) else {
                    continue;
                };
                let in_hand = in_hand.as_ref().is_some_and(|(held, _)| *held == item);
                forms.push(RiteForm {
                    item,
                    template,
                    form,
                    in_hand,
                });
            }
            // (Stable: the one in hand first, the rest as they were made.)
            forms.sort_by_key(|f| !f.in_hand);
        }
        tx.commit().await.map_err(internal)?;
        Ok(Shown {
            card: RiteCard {
                ready: bound || first_missing(&self.ladder, &passed).is_none(),
                bound,
                build,
                forms,
                others: Vec::new(),
                in_hand_takes_none: in_hand.is_none_or(|(_, t)| wakes_in(mode, &t).is_err()),
                essence,
            },
            build_seq: build_seq.max(0) as u64,
        })
    }

    /// The rite, for a character playing in `zone` whose build has the number
    /// `build_seq` (the card's): it is bound, and its Essence wakes in the carried
    /// weapon `item`, in that weapon's form (none: bound without one). One transaction
    /// under the character's row: the trial `rite`, `essence_form` and `essence_item`,
    /// all of it or nothing.
    ///
    /// A character bound already, without an Essence, wakes it this way, once (`item`
    /// given); anything else of a bound character is `Refused::Done`.
    pub async fn bind(
        &self,
        character: i64,
        zone: &str,
        item: Option<i64>,
        build_seq: u64,
        wakes_in: impl Fn(Mode, &str) -> Result<String, Refused>,
    ) -> Result<Bound, Refused> {
        let mut tx = self.begin().await?;
        // The character's row first, held to the end (ECONOMY.md 5's order, as a change
        // of build takes it: `hands.rs`): a `SetBuild`, a handoff or another bind waits
        // here, or came first and is read: the number, the place and the Essence are the
        // row's own columns, so a row that was written while this waited is seen as
        // written.
        let row = sqlx::query(
            "select build, build_seq, location_kind, location_zone, essence_form \
             from characters where id = $1 for no key update",
        )
        .bind(character)
        .fetch_optional(&mut *tx)
        .await
        .map_err(internal)?
        .ok_or(Refused::Other(EconError::NotFound))?;
        let kind: String = row.try_get("location_kind").map_err(internal)?;
        let at: Option<String> = row.try_get("location_zone").map_err(internal)?;
        if kind != "zone" || at.as_deref() != Some(zone) {
            return Err(Refused::Elsewhere);
        }
        let build = build_of(&row, character)?;
        let mode = build.mode;
        let now: i64 = row.try_get("build_seq").map_err(internal)?;
        let has: Option<String> = row.try_get("essence_form").map_err(internal)?;
        // Then the bag: what is in it stays in it until the end.
        let inv = character_holder(&mut tx, character).await?;
        lock_holders(&mut tx, &[inv]).await?;
        // (A statement of its own, after the lock: it reads what was committed by then.)
        let passed = passes_of(&mut tx, character).await?;
        if passed.iter().any(|t| t == RITE) {
            // The one late waking of a character bound without an Essence (a firearm
            // takes no form). Its build is fixed: no number is asked.
            let (Some(item), None) = (item, &has) else {
                return Err(Refused::Done);
            };
            let form = chosen(&mut tx, character, inv, item, mode, &wakes_in).await?;
            wake(&mut tx, character, item, &form).await?;
            tx.commit().await.map_err(internal)?;
            return Ok(Bound {
                first: false,
                woke: Some(form.clone()),
                form: Some(form),
            });
        }
        if now.max(0) as u64 != build_seq {
            return Err(Refused::BuildChanged);
        }
        if !build.actives.is_empty() {
            return Err(Refused::Bought);
        }
        if let Some(trial) = first_missing(&self.ladder, &passed) {
            return Err(Refused::Stage(trial.to_string()));
        }
        let woke = match (item, &has) {
            (Some(_), Some(_)) => return Err(Refused::Awake),
            (Some(item), None) => {
                let form = chosen(&mut tx, character, inv, item, mode, &wakes_in).await?;
                Some((item, form))
            }
            (None, _) => None,
        };
        // The rite has no time: an act, not a fight. An operator's hand may have
        // written the row in this instant (it takes no lock of ours): then it is done.
        let first = sqlx::query(
            "insert into trials (character_id, trial, zone, secs) values ($1, $2, $3, null) \
             on conflict (character_id, trial) do nothing",
        )
        .bind(character)
        .bind(RITE)
        .bind(zone)
        .execute(&mut *tx)
        .await
        .map_err(internal)?
        .rows_affected()
            == 1;
        if !first {
            return Err(Refused::Done);
        }
        if let Some((item, form)) = &woke {
            wake(&mut tx, character, *item, form).await?;
        }
        tx.commit().await.map_err(internal)?;
        let woke = woke.map(|(_, form)| form);
        Ok(Bound {
            first: true,
            form: woke.clone().or(has),
            woke,
        })
    }
}

/// The Essence wakes in `item`, in `form`. Once: the caller holds the character's row
/// and has read that none is awake.
async fn wake(tx: &mut Tx<'_>, character: i64, item: i64, form: &str) -> Result<(), EconError> {
    let done = sqlx::query(
        "update characters set essence_form = $2, essence_item = $3 \
         where id = $1 and essence_form is null",
    )
    .bind(character)
    .bind(form)
    .bind(item)
    .execute(&mut **tx)
    .await
    .map_err(internal)?
    .rows_affected();
    if done == 1 {
        Ok(())
    } else {
        error!(character, item, form, "an Essence was awake under the lock");
        Err(EconError::Internal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::build::Reward;

    /// START.md 5: the rite asks for every stage the pack lists before it, in whatever
    /// order they were passed, and names the first one missing; what comes after the
    /// rite in the list is not asked, nor a stage of another part before it ("Stages in
    /// parts": `valley`).
    #[test]
    fn the_first_stage_missing_is_named() {
        let step = |trial: &str| Step {
            trial: trial.into(),
            beside: Vec::new(),
            opens: 0,
            blocks: true,
            reward: Reward::default(),
            journey: trial != "valley",
        };
        let ladder: Vec<Step> = ["arrival", "valley", "yard", "gate", "rite", "later"]
            .into_iter()
            .map(step)
            .collect();
        let missing = |passed: &[&str]| {
            let passed: Vec<String> = passed.iter().map(|s| s.to_string()).collect();
            first_missing(&ladder, &passed).map(str::to_string)
        };
        assert_eq!(missing(&[]).as_deref(), Some("arrival"));
        assert_eq!(missing(&["gate", "arrival"]).as_deref(), Some("yard"));
        assert_eq!(missing(&["yard", "arrival"]).as_deref(), Some("gate"));
        assert_eq!(missing(&["gate", "yard", "arrival"]), None);
        // A pack without the journey asks nothing.
        assert_eq!(first_missing(&[], &[]), None);
    }
}
