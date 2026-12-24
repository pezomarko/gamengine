//! A change of build, and the hands that follow the style (MATRIX.md 25.2).
//!
//! A control style's hands hold a class of weapon: the first-person style's take what
//! shoots, the action and the classic styles' take anything but a firearm
//! (`economy::fits`). A build that changes from one class to the other would leave in the
//! hands what the new style cannot use: a sword that the first-person hands do not swing,
//! a musket the others do not fire. So the change of build changes the hands with it, in
//! one transaction under the character's row:
//!
//! 1. what the two hands hold is remembered for the class that is left (`hands_kept`);
//! 2. what the new style's hands do not hold comes off (it stays in the bag, where a worn
//!    thing is anyway: taking off needs no room);
//! 3. what was remembered for the class that is entered goes on again, if the character
//!    still carries it and it fits;
//! 4. the starter's own first grant, where one is owed (the first-person firearm and its
//!    shot: `starter.rs`); a bag with no room for it refuses the whole change;
//! 5. a weapon hand that is still empty takes the class's own starter weapon, if the
//!    character carries one (the body's, or the kit's firearm), and the left hand the
//!    body's own second thing.
//!
//! Nothing here moves between holders but the grant, which has its own rows in the books:
//! the audit is as sound after as before. A hand that ends empty is the zone's to say
//! (`gm-server` `zone/words.rs`): it sees what the worn things bring.

use gm_content::items::Place;
use gm_core::build::Build;
use gm_core::vocab::Mode;
use sqlx::Row;

use crate::economy::{
    EconError, Economy, Tx, character_holder, internal, leave_open_offers, lock_holders,
};
use crate::starter::{Granted, Starter};

/// The two classes of control style, by what their hands hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hands {
    /// The first-person style: what shoots.
    Gun,
    /// The action and the classic styles: anything but a firearm.
    Other,
}

impl Hands {
    pub fn of(mode: Mode) -> Hands {
        match mode {
            Mode::Fps => Hands::Gun,
            Mode::Action | Mode::Rpg => Hands::Other,
        }
    }

    /// The class as `hands_kept.class` has it.
    fn name(self) -> &'static str {
        match self {
            Hands::Gun => "gun",
            Hands::Other => "other",
        }
    }
}

/// What a change of build did.
#[derive(Clone, Debug, PartialEq)]
pub struct Changed {
    /// The build's number after it (`characters.build_seq`).
    pub seq: u64,
    /// Whether anything was written: the build the character has already is no change.
    pub wrote: bool,
    /// What the starter gave on the way.
    pub granted: Granted,
}

/// Why a change of build was not made. Nothing was written.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The character does not play in the asking zone (any more).
    Elsewhere,
    /// The rite has bound it.
    Bound,
    /// Its body is another than the build's.
    OtherBody,
    /// The bag has no room for what the new style's first entry brings.
    Full,
    Other(EconError),
}

impl From<EconError> for Refused {
    fn from(e: EconError) -> Refused {
        match e {
            EconError::Full => Refused::Full,
            other => Refused::Other(other),
        }
    }
}

impl Economy {
    /// `SetBuild` (MATRIX.md 25, 25.2): the build of a character playing in `zone`,
    /// whose body is `body` and which the rite has not bound, becomes `build`, and its
    /// hands follow the style. All of it or nothing.
    pub async fn change_build(
        &self,
        character: i64,
        zone: &str,
        body: u16,
        build: &Build,
        starter: &Starter<'_>,
    ) -> Result<Changed, Refused> {
        let mut tx = self.begin().await?;
        // The character's row first (ECONOMY.md 5's order), held to the end: a rite, a
        // handoff or another change waits here, or came first and is seen.
        let row = sqlx::query(
            "select build, build_seq, location_kind, location_zone from characters \
             where id = $1 for no key update",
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
        // Whether the rite has bound it is asked in a statement of its own, after the
        // lock is held. Asked inside the locking statement it was read as of that
        // statement's start: a change that had waited here for the rite (`rite.rs`
        // holds this row to its commit) did not see the `rite` it had waited for, and
        // changed the build of a bound character (found by `tests/rite.rs`,
        // `the_bind_and_a_change_of_build_never_cross`, 2026-12-24).
        let bound: bool = sqlx::query_scalar(
            "select exists (select 1 from trials where character_id = $1 and trial = $2)",
        )
        .bind(character)
        .bind(gm_net::control::RITE)
        .fetch_one(&mut *tx)
        .await
        .map_err(internal)?;
        if bound {
            return Err(Refused::Bound);
        }
        let was: Build =
            serde_json::from_value(row.try_get("build").map_err(internal)?).map_err(|e| {
                tracing::error!(character, "stored build does not parse: {e}");
                EconError::Internal
            })?;
        if was.body != Some(body) {
            return Err(Refused::OtherBody);
        }
        let seq = |n: i64| n.max(0) as u64;
        if was == *build {
            return Ok(Changed {
                seq: seq(row.try_get("build_seq").map_err(internal)?),
                wrote: false,
                granted: Granted::default(),
            });
        }
        let json = serde_json::to_value(build).map_err(|_| EconError::Internal)?;
        // (The number is the row's trigger's to raise: migration 0024.)
        let now: i64 = sqlx::query_scalar(
            "update characters set build = $2, updated = now() where id = $1 returning build_seq",
        )
        .bind(character)
        .bind(json)
        .fetch_one(&mut *tx)
        .await
        .map_err(internal)?;
        let inv = character_holder(&mut tx, character).await?;
        lock_holders(&mut tx, &[inv]).await?;
        let (left, entered) = (Hands::of(was.mode), Hands::of(build.mode));
        if left != entered {
            remember(&mut tx, character, left).await?;
            take_off_misfits(&mut tx, character, starter, build.mode).await?;
            put_on_remembered(&mut tx, character, inv, starter, build.mode, entered).await?;
        }
        let granted = self.grant_owed(&mut tx, character, starter, build).await?;
        if left != entered {
            put_on_own(&mut tx, character, inv, starter, build).await?;
        }
        tx.commit().await.map_err(internal)?;
        Ok(Changed {
            seq: seq(now),
            wrote: true,
            granted,
        })
    }
}

/// What the two hands hold: the place, the item and its template.
async fn in_hands(tx: &mut Tx<'_>, character: i64) -> Result<Vec<(Place, i64, String)>, EconError> {
    let rows: Vec<(String, i64, String)> = sqlx::query_as(
        "select w.slot, w.item_id, i.template from worn w join items i on i.id = w.item_id \
         where w.character_id = $1 and w.slot in ('weapon', 'off') order by w.slot desc",
    )
    .bind(character)
    .fetch_all(&mut **tx)
    .await
    .map_err(internal)?;
    Ok(rows
        .into_iter()
        .map(|(slot, item, template)| (hand(&slot), item, template))
        .collect())
}

/// The hand a slot's name is of (only the two hands are asked for).
fn hand(slot: &str) -> Place {
    if slot == Place::Off.name() {
        Place::Off
    } else {
        Place::Weapon
    }
}

/// Step 1: what the hands hold now is what the class that is left is remembered by.
async fn remember(tx: &mut Tx<'_>, character: i64, left: Hands) -> Result<(), EconError> {
    sqlx::query("delete from hands_kept where character_id = $1 and class = $2")
        .bind(character)
        .bind(left.name())
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    sqlx::query(
        "insert into hands_kept (character_id, class, slot, item_id) \
         select w.character_id, $2, w.slot, w.item_id from worn w \
         where w.character_id = $1 and w.slot in ('weapon', 'off')",
    )
    .bind(character)
    .bind(left.name())
    .execute(&mut **tx)
    .await
    .map_err(internal)?;
    Ok(())
}

/// Step 2: what the hands of `mode` do not hold comes off.
async fn take_off_misfits(
    tx: &mut Tx<'_>,
    character: i64,
    starter: &Starter<'_>,
    mode: Mode,
) -> Result<(), EconError> {
    for (place, _, template) in in_hands(tx, character).await? {
        if !starter.fits(mode, &template, place) {
            take_off(tx, character, place).await?;
        }
    }
    Ok(())
}

async fn take_off(tx: &mut Tx<'_>, character: i64, place: Place) -> Result<(), EconError> {
    sqlx::query("delete from worn where character_id = $1 and slot = $2")
        .bind(character)
        .bind(place.name())
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    Ok(())
}

/// Step 3: what was remembered for the class entered goes into the hands again, the
/// right hand first: each thing the character still carries in its bag (`inv`) and the
/// hands of `mode` take. It takes its hand from whatever is there.
async fn put_on_remembered(
    tx: &mut Tx<'_>,
    character: i64,
    inv: i64,
    starter: &Starter<'_>,
    mode: Mode,
    entered: Hands,
) -> Result<(), EconError> {
    let kept: Vec<(String, i64, String)> = sqlx::query_as(
        "select k.slot, k.item_id, i.template from hands_kept k join items i on i.id = k.item_id \
         where k.character_id = $1 and k.class = $2 and i.holder_id = $3 order by k.slot desc",
    )
    .bind(character)
    .bind(entered.name())
    .bind(inv)
    .fetch_all(&mut **tx)
    .await
    .map_err(internal)?;
    for (slot, item, template) in kept {
        put_in_hand(tx, character, starter, mode, hand(&slot), item, &template).await?;
    }
    Ok(())
}

/// Step 5: a hand that is empty takes the character's own thing for the style, if it
/// carries one that is not worn: the right hand the kit's firearm (the first-person
/// style) or the body's weapon (the others), the left hand the body's second thing
/// (the others only).
async fn put_on_own(
    tx: &mut Tx<'_>,
    character: i64,
    inv: i64,
    starter: &Starter<'_>,
    build: &Build,
) -> Result<(), EconError> {
    let start = build
        .body
        .and_then(|i| starter.pack.bodies.get(i as usize))
        .map(|b| &b.start);
    let own: [(Place, &str); 2] = match (Hands::of(build.mode), start) {
        (Hands::Gun, _) => [
            (Place::Weapon, starter.pack.start.fps_weapon.as_str()),
            (Place::Off, ""),
        ],
        (Hands::Other, Some(s)) => [
            (Place::Weapon, s.weapon.as_str()),
            (Place::Off, s.off.as_str()),
        ],
        (Hands::Other, None) => return Ok(()),
    };
    for (place, template) in own {
        let held = in_hands(tx, character).await?;
        if template.is_empty() || held.iter().any(|(p, _, _)| *p == place) {
            continue;
        }
        let carried: Option<i64> = sqlx::query_scalar(
            "select i.id from items i where i.holder_id = $1 and i.template = $2 \
             and not exists (select 1 from worn w where w.item_id = i.id) order by i.id limit 1",
        )
        .bind(inv)
        .bind(template)
        .fetch_optional(&mut **tx)
        .await
        .map_err(internal)?;
        if let Some(item) = carried {
            put_in_hand(tx, character, starter, build.mode, place, item, template).await?;
        }
    }
    Ok(())
}

/// One thing into one hand, by `Economy::wear`'s rules: nothing happens when the thing
/// does not go there, the hands of `mode` do not take it, or it would go into the left
/// hand under a two-hander. Otherwise it leaves every trade it was offered in and any
/// place it was worn in, takes the hand from whatever was there, and a two-hander
/// empties the left hand.
async fn put_in_hand(
    tx: &mut Tx<'_>,
    character: i64,
    starter: &Starter<'_>,
    mode: Mode,
    place: Place,
    item: i64,
    template: &str,
) -> Result<(), EconError> {
    let items = starter.items;
    if !items.may_wear_in(template, place) || !starter.fits(mode, template, place) {
        return Ok(());
    }
    let held = in_hands(tx, character).await?;
    let under_two_hander = place == Place::Off
        && held
            .iter()
            .any(|(p, other, t)| *p == Place::Weapon && *other != item && items.two_handed(t));
    if under_two_hander {
        return Ok(());
    }
    leave_open_offers(tx, item).await?;
    sqlx::query("delete from worn where character_id = $1 and (item_id = $2 or slot = $3)")
        .bind(character)
        .bind(item)
        .bind(place.name())
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    if place == Place::Weapon && items.two_handed(template) {
        take_off(tx, character, Place::Off).await?;
    }
    sqlx::query("insert into worn (character_id, slot, item_id) values ($1, $2, $3)")
        .bind(character)
        .bind(place.name())
        .bind(item)
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    Ok(())
}
