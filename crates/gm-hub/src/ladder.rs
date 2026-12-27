//! The ladder (SKILLS.md 5, START.md 5): the cells of the kit a character has not earned
//! yet, and what a stage of the journey pays at its first pass. Both are read from the
//! pack's stages (`assets/content/journey.toml`): which stage opens what and pays what is
//! data, and the hub holds no list of its own. And the journey's order (START.md 5, "In
//! order"): a pass that comes before its turn is not written ([`first_comes`]).

use gm_core::build::{ContentPack, Reward, locked};
use gm_core::trial::TrialDef;
use gm_net::control::RITE;
use gm_words::{W, w};
use sqlx::Row;

use crate::economy::{
    EconError, Economy, Tx, character_holder, create_item_n, has_room, internal, lock_holders,
    move_coin, recount_offers, singleton, weapon_in,
};

/// The stack a kit is (items.toml): what a stage's `kits` are paid in.
pub const KIT: &str = "kit";

/// The reason of a stage's pay in the coin ledger and the item log; the reference is the
/// stage's place on the journey, from 1.
pub const JOURNEY: &str = "journey";

/// The trial of the Yard, the first fight a character wins with its own hand: before it
/// nothing leaves a character (`Economy::past_the_yard`).
pub const YARD: &str = "yard";

/// One stage of the journey, as the hub reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The trial whose pass completes the stage.
    pub trial: String,
    /// The other trials the same fight is judged by (the Warden's role trials): their turn
    /// is the stage's.
    pub beside: Vec<String>,
    /// What the pass opens, bits of `gm_core::build::opens`.
    pub opens: u8,
    /// An encounter's clearing passes it: until it has, no later stage opens its cell (a
    /// character carried past a step has not learned it). An act (the first blow, the
    /// rite) holds nothing back.
    pub blocks: bool,
    pub reward: Reward,
    /// Of the journey's own part: only its stages wait for one another, and the rite asks
    /// for them alone (START.md 5, "Stages in parts").
    pub journey: bool,
}

/// The pack's stages in the order they are walked.
pub fn ladder_of(pack: &ContentPack) -> Vec<Step> {
    let beside = |trial: &str| -> Vec<String> {
        let Some(own) = pack.trials.iter().find(|t| t.key == trial) else {
            return Vec::new();
        };
        let same = |t: &&TrialDef| {
            t.key != own.key
                && !t.encounter.is_empty()
                && (&t.map, &t.encounter) == (&own.map, &own.encounter)
        };
        let others = pack.trials.iter().filter(same);
        others.map(|t| t.key.clone()).collect()
    };
    pack.stages
        .iter()
        .map(|s| Step {
            trial: s.trial.clone(),
            beside: beside(&s.trial),
            opens: s.opens,
            blocks: pack.fought(s),
            reward: s.reward,
            journey: s.part.is_empty(),
        })
        .collect()
}

/// The stage a pass of `trial` has to wait for (START.md 5, "In order"): the trial of the
/// first fought stage before `trial`'s own that a character with `passed` has not passed.
/// `None`: it is `trial`'s turn; or it has no turn to wait for: no stage's fight is judged
/// by it, the character has it already, its journey is walked (the rite is done), or its
/// stage is of another part than the journey's own (START.md 5, "Stages in parts").
pub fn first_comes<'a>(ladder: &'a [Step], trial: &str, passed: &[String]) -> Option<&'a str> {
    let has = |t: &str| passed.iter().any(|p| p == t);
    if has(trial) || has(RITE) {
        return None;
    }
    let at = ladder
        .iter()
        .position(|s| s.trial == trial || s.beside.iter().any(|t| t == trial))
        .filter(|&at| ladder[at].journey)?;
    ladder[..at]
        .iter()
        .find(|s| s.journey && s.blocks && !has(&s.trial))
        .map(|s| s.trial.as_str())
}

/// The cells of the kit that `passed` has not opened (bits of `locked`): every cell some
/// stage opens is locked until that stage's trial and the trial of every fought stage
/// before it have passed.
pub fn locked_by(ladder: &[Step], passed: &[String]) -> u8 {
    const CELLS: u8 = locked::SECOND | locked::SPELL;
    let mut bits = ladder.iter().fold(0, |b, s| b | s.opens) & CELLS;
    for step in ladder.iter().filter(|s| s.journey) {
        if passed.contains(&step.trial) {
            bits &= !step.opens;
        } else if step.blocks {
            break;
        }
    }
    bits
}

/// What a pass did (`Economy::pass_trial`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// The character had not passed this trial before.
    pub first: bool,
    /// What the first pass was paid: the stage's reward, less what the character had already
    /// (the coin of an account that was paid, kits and shot up to the reward's level) and
    /// what found no room (a stack with no free slot, shot with no firearm in hand). At a
    /// later one it is read from the books (`trials.paid`): nothing is paid again.
    pub paid: Reward,
    /// How long ago the first pass was written, in milliseconds by the database's clock;
    /// 0 when it is this one.
    pub age_ms: u64,
    /// The name of the account's other character that was paid this stage's coin: this
    /// one then is paid none.
    pub coin_went_to: Option<String>,
    /// The pass came before its turn and nothing of it was written ([`first_comes`]): the
    /// trial of the stage that comes first. The rest of this is then nothing.
    pub waits_for: Option<String>,
}

/// The trials a character has passed, by key.
pub(crate) async fn passes_of(tx: &mut Tx<'_>, character: i64) -> Result<Vec<String>, EconError> {
    sqlx::query_scalar("select trial from trials where character_id = $1")
        .bind(character)
        .fetch_all(&mut **tx)
        .await
        .map_err(internal)
}

pub(crate) async fn locked_in(
    tx: &mut Tx<'_>,
    character: i64,
    ladder: &[Step],
) -> Result<u8, EconError> {
    Ok(locked_by(ladder, &passes_of(tx, character).await?))
}

/// Fill the stack `template` of the holder `inv` up to `to`, or to its cap if that is less:
/// a stage's things are a refill, and who carries that much is given none. A new row where
/// it carries none and has a free slot. Returns what was added.
async fn top_up(
    tx: &mut Tx<'_>,
    econ: &Economy,
    inv: i64,
    template: &str,
    to: u32,
    reference: i64,
) -> Result<u32, EconError> {
    let Some(&(cap, _)) = econ.stacks.get(template) else {
        return Ok(0);
    };
    let there = sqlx::query(
        "select id, quantity from items where holder_id = $1 and template = $2 order by id",
    )
    .bind(inv)
    .bind(template)
    .fetch_optional(&mut **tx)
    .await
    .map_err(internal)?;
    let (id, added) = match there {
        Some(r) => {
            let id: i64 = r.try_get("id").map_err(internal)?;
            let have: i32 = r.try_get("quantity").map_err(internal)?;
            let add = to.min(cap).saturating_sub(have.max(0) as u32);
            if add == 0 {
                return Ok(0);
            }
            // Before the row's lock: trades before items (`recount_offers`).
            recount_offers(tx, &[inv], template).await?;
            sqlx::query("update items set quantity = quantity + $2 where id = $1")
                .bind(id)
                .bind(add as i32)
                .execute(&mut **tx)
                .await
                .map_err(internal)?;
            (id, add)
        }
        None => {
            let add = to.min(cap);
            if add == 0 || !has_room(tx, inv, 1).await? {
                return Ok(0);
            }
            (create_item_n(tx, inv, template, &[], add).await?, add)
        }
    };
    let source = singleton(tx, "source").await?;
    sqlx::query(
        "insert into item_moves (item_id, from_holder, to_holder, reason, ref) values ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(source)
    .bind(inv)
    .bind(JOURNEY)
    .bind(reference)
    .execute(&mut **tx)
    .await
    .map_err(internal)?;
    Ok(added)
}

/// `quantity` of the stack `template` was used out of the inventory `inv`, which the caller
/// holds: a bandage is counted, for the dungeon's door to give back
/// (`Economy::risen_at_the_door`).
pub(crate) async fn bandage_used(
    tx: &mut Tx<'_>,
    inv: i64,
    template: &str,
    quantity: u32,
) -> Result<(), EconError> {
    if template != KIT {
        return Ok(());
    }
    sqlx::query("update holders set bandages_used = bandages_used + $2 where id = $1")
        .bind(inv)
        .bind(quantity.min(i32::MAX as u32 / 2) as i32)
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    Ok(())
}

/// `given` bandages came back to the inventory `inv` for those used out of it.
pub(crate) async fn bandages_back(tx: &mut Tx<'_>, inv: i64, given: u32) -> Result<(), EconError> {
    sqlx::query("update holders set bandages_used = greatest(bandages_used - $2, 0) where id = $1")
        .bind(inv)
        .bind(given.min(i32::MAX as u32) as i32)
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    Ok(())
}

/// The coin of a stage is an account's, once (ECONOMY.md 9.2): claimed here for `character`
/// at its first pass of the stage's trial, by a row of `journey_paid` that lives or dies with
/// this transaction, as the row of `trials` does. `None`: it is `character`'s. Else the name
/// of the account's character that has it (another pass of the account in this very moment is
/// waited for).
async fn coin_claimed(
    tx: &mut Tx<'_>,
    character: i64,
    trial: &str,
    first: bool,
) -> Result<Option<String>, EconError> {
    if first {
        sqlx::query(
            "insert into journey_paid (account_id, stage, character_id) \
             select account_id, $2, id from characters where id = $1 \
             on conflict (account_id, stage) do nothing",
        )
        .bind(character)
        .bind(trial)
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    }
    sqlx::query_scalar(
        "select o.name from characters c join journey_paid p on p.account_id = c.account_id \
         join characters o on o.id = p.character_id \
         where c.id = $1 and p.stage = $2 and p.character_id <> c.id",
    )
    .bind(character)
    .bind(trial)
    .fetch_optional(&mut **tx)
    .await
    .map_err(internal)
}

/// Write down what a pass gave its character, on the pass's own row and in its own
/// transaction (`trials.paid`, migration 0028): what went into the bag, not what the stage
/// promises. A report repeated because the answer to it was lost is answered from this.
pub(crate) async fn write_paid(
    tx: &mut Tx<'_>,
    character: i64,
    trial: &str,
    paid: &Reward,
) -> Result<(), EconError> {
    sqlx::query("update trials set paid = $3 where character_id = $1 and trial = $2")
        .bind(character)
        .bind(trial)
        .bind(serde_json::json!({ "coin": paid.coin, "kits": paid.kits, "ammo": paid.ammo }))
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    Ok(())
}

/// What `write_paid` wrote; nothing where nothing was (a trial of no stage, a row no zone's
/// report made).
fn read_paid(paid: Option<serde_json::Value>) -> Reward {
    let Some(paid) = paid else {
        return Reward::default();
    };
    let count = |key: &str| paid[key].as_u64().unwrap_or(0);
    Reward {
        coin: count("coin").min(u32::MAX as u64) as u32,
        kits: count("kits").min(u8::MAX as u64) as u8,
        ammo: paid["ammo"].as_bool().unwrap_or(false),
    }
}

impl Economy {
    /// A character got up at the dungeon's door (START.md 5, 2026-12-25): the bandages it has
    /// used since it was last given any are given back, up to what it started with
    /// (`bandages`), and no coin. Not to a bound one: the lent squad and the refills are the
    /// start's. Returns how many.
    pub async fn risen_at_the_door(&self, character: i64, bandages: u32) -> Result<u32, EconError> {
        let mut tx = self.begin().await?;
        if passes_of(&mut tx, character)
            .await?
            .iter()
            .any(|t| t == RITE)
        {
            return Ok(0);
        }
        let inv = character_holder(&mut tx, character).await?;
        lock_holders(&mut tx, &[inv]).await?;
        let used: i32 =
            sqlx::query_scalar("select bandages_used from holders where id = $1 for update")
                .bind(inv)
                .fetch_one(&mut *tx)
                .await
                .map_err(internal)?;
        let have: Option<i32> = sqlx::query_scalar(
            "select sum(quantity)::int from items where holder_id = $1 and template = $2",
        )
        .bind(inv)
        .bind(KIT)
        .fetch_one(&mut *tx)
        .await
        .map_err(internal)?;
        let have = have.unwrap_or(0).max(0) as u32;
        let to = bandages.min(have + used.max(0) as u32);
        let added = top_up(&mut tx, self, inv, KIT, to, character).await?;
        bandages_back(&mut tx, inv, added).await?;
        tx.commit().await.map_err(internal)?;
        Ok(added)
    }

    /// Learn the journey's stages from the content (START.md 5).
    pub fn with_ladder(mut self, pack: &ContentPack) -> Economy {
        self.ladder = ladder_of(pack);
        self
    }

    /// Before the Yard nothing leaves a character (ECONOMY.md 9.2): an account costs nothing
    /// and holds ten, so what a new one is handed would be anybody's for clicking. Asked
    /// first by every operation that gives a character's coin or things to somebody else, or
    /// puts them where another can take them; the smith and the forge are nobody. (A pass is
    /// never taken back, so nothing is locked.) The stack's bots, the accounts an operator
    /// marked, are not asked (HUB.md 2.1). An economy that knows no Yard asks nothing.
    pub(crate) async fn past_the_yard(
        &self,
        tx: &mut Tx<'_>,
        character: i64,
    ) -> Result<(), EconError> {
        if !self.ladder.iter().any(|s| s.trial == YARD) {
            return Ok(());
        }
        let passed: bool = sqlx::query_scalar(
            "select exists (select 1 from trials where character_id = $1 and trial = $2) \
             or exists (select 1 from characters c join accounts a on a.id = c.account_id \
             where c.id = $1 and a.bot)",
        )
        .bind(character)
        .bind(YARD)
        .fetch_one(&mut **tx)
        .await
        .map_err(internal)?;
        if !passed {
            return Err(EconError::State(w(W::SaidYardFirstText).into()));
        }
        Ok(())
    }

    /// A character passed a trial (COMPANIONS.md 11). **In its turn** (START.md 5, "In
    /// order"): a pass that comes while a fought stage before it is missing is refused
    /// whole, before anything is written: no row, no pay, no cell, no Essence
    /// (`Passed::waits_for`). Else it is recorded once, the fastest time
    /// kept; and at the first pass of a stage's trial the stage's reward is paid (START.md
    /// 5), in the same transaction, in which the insert was the first or nothing is
    /// paid: a pass reported twice pays once. Its coin is paid once an account
    /// (`coin_claimed`). `ammo_of`: the stack a weapon template's
    /// firearm is loaded from, if it is one. No pass wakes the Essence: the rite does,
    /// at an altar (`rite.rs`; until 2026-12-24 the Warden's fall did, here).
    pub async fn pass_trial(
        &self,
        character: i64,
        trial: &str,
        zone: &str,
        secs: u32,
        ammo_of: impl Fn(&str) -> Option<String>,
    ) -> Result<Passed, EconError> {
        let secs = secs.min(i32::MAX as u32) as i32;
        let mut tx = self.begin().await?;
        // (Passes are only ever added: whatever is written beside this statement can make a
        // pass's turn come, never take it away.)
        let passes = passes_of(&mut tx, character).await?;
        if let Some(stage) = first_comes(&self.ladder, trial, &passes) {
            return Ok(Passed {
                waits_for: Some(stage.to_string()),
                ..Passed::default()
            });
        }
        let first = sqlx::query(
            "insert into trials (character_id, trial, zone, secs) values ($1, $2, $3, $4) \
             on conflict (character_id, trial) do nothing",
        )
        .bind(character)
        .bind(trial)
        .bind(zone)
        .bind(secs)
        .execute(&mut *tx)
        .await
        .map_err(internal)?
        .rows_affected()
            == 1;
        let mut paid = Reward::default();
        let mut age_ms = 0;
        if !first {
            let (books, age): (Option<serde_json::Value>, i64) = sqlx::query_as(
                "update trials set secs = least(secs, $3) where character_id = $1 and trial = $2 \
                 returning paid, floor(extract(epoch from now() - passed_at) * 1000)::bigint",
            )
            .bind(character)
            .bind(trial)
            .bind(secs)
            .fetch_one(&mut *tx)
            .await
            .map_err(internal)?;
            paid = read_paid(books);
            age_ms = age.max(0) as u64;
        }
        let inv = character_holder(&mut tx, character).await?;
        lock_holders(&mut tx, &[inv]).await?;
        let stage = self.ladder.iter().position(|s| s.trial == trial);
        let mut coin_went_to = None;
        if stage.is_some_and(|at| self.ladder[at].reward.coin > 0) {
            coin_went_to = coin_claimed(&mut tx, character, trial, first).await?;
        }
        if first && let Some(at) = stage {
            let mut reward = self.ladder[at].reward;
            if coin_went_to.is_some() {
                reward.coin = 0;
            }
            let reference = at as i64 + 1;
            if reward.coin > 0 {
                let source = singleton(&mut tx, "source").await?;
                move_coin(&mut tx, source, inv, reward.coin as i64, JOURNEY, reference).await?;
                paid.coin = reward.coin;
            }
            if reward.kits > 0 {
                paid.kits =
                    top_up(&mut tx, self, inv, KIT, reward.kits as u32, reference).await? as u8;
                bandages_back(&mut tx, inv, paid.kits.into()).await?;
            }
            if reward.ammo
                && let Some((_, weapon)) = weapon_in(&mut tx, character).await?
                && let Some(stack) = ammo_of(&weapon)
            {
                paid.ammo = top_up(&mut tx, self, inv, &stack, u32::MAX, reference).await? > 0;
            }
            write_paid(&mut tx, character, trial, &paid).await?;
        }
        tx.commit().await.map_err(internal)?;
        Ok(Passed {
            first,
            paid,
            age_ms,
            coin_went_to,
            waits_for: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::build::opens;

    fn step(trial: &str, opens: u8, blocks: bool) -> Step {
        Step {
            trial: trial.into(),
            beside: Vec::new(),
            opens,
            blocks,
            reward: Reward::default(),
            journey: true,
        }
    }

    /// START.md 5, "In order": a pass waits for the first fought stage missing before its
    /// own; a role trial's turn is that of the fight it is judged by; an act neither waits
    /// nor is waited for; what is there already, or a journey walked, waits for nothing.
    #[test]
    fn a_pass_waits_for_the_stages_before_it() {
        let mut warden = step("warden", 0, true);
        warden.beside = vec!["warden_leader".into()];
        let ladder = [
            step("arrival", 0, false),
            step("yard", opens::SECOND, true),
            step("gate", opens::SPELL, true),
            warden,
        ];
        let waits = |trial: &str, passed: &[&str]| {
            let passed: Vec<String> = passed.iter().map(|s| s.to_string()).collect();
            first_comes(&ladder, trial, &passed).map(str::to_string)
        };
        let yard = Some("yard".to_string());
        assert_eq!(waits("arrival", &[]), None);
        assert_eq!(waits("yard", &[]), None, "the first blow holds nobody back");
        assert_eq!(waits("gate", &["arrival"]), yard);
        assert_eq!(waits("gate", &["yard"]), None);
        assert_eq!(waits("warden", &["arrival", "warden_leader"]), yard);
        for trial in ["warden", "warden_leader"] {
            assert_eq!(waits(trial, &["yard"]).as_deref(), Some("gate"));
            assert_eq!(waits(trial, &["yard", "gate"]), None);
            assert_eq!(waits(trial, &["rite"]), None);
        }
        assert_eq!(waits("warden", &["warden"]), None);
        // No stage's fight: a trial of its own has no turn. And no ladder, no order.
        assert_eq!(waits("fishing", &[]), None);
        assert_eq!(first_comes(&[], "warden", &[]), None);
        // A stage of another part waits for none of the journey's, nor for its own part's
        // (START.md 5, "Stages in parts"), and holds nothing of the journey's back.
        let valley = |trial: &str| Step {
            journey: false,
            ..step(trial, 0, true)
        };
        let ladder = [ladder.to_vec(), vec![valley("orchard"), valley("spring")]].concat();
        let passed: Vec<String> = vec!["arrival".into()];
        assert_eq!(first_comes(&ladder, "spring", &passed), None);
        assert_eq!(first_comes(&ladder, "orchard", &[]), None);
        assert_eq!(first_comes(&ladder, "gate", &passed), Some("yard"));
    }

    /// START.md 5: a cell opens with its stage's pass once every fought stage before it
    /// has passed; an act holds nothing back; what no stage opens is never locked.
    #[test]
    fn cells_open_in_the_order_of_the_stages() {
        let ladder = [
            step("arrival", 0, false),
            step("yard", opens::SECOND, true),
            step("gate", opens::SPELL, true),
            step("hall", 0, true),
            step("rite", opens::SIGNATURE | opens::ARENA, false),
        ];
        let locked = |passed: &[&str]| {
            let passed: Vec<String> = passed.iter().map(|s| s.to_string()).collect();
            locked_by(&ladder, &passed)
        };
        assert_eq!(locked(&[]), locked::SECOND | locked::SPELL);
        assert_eq!(locked(&["arrival"]), locked::SECOND | locked::SPELL);
        // The first blow never landed, and the Yard still counts.
        assert_eq!(locked(&["yard"]), locked::SPELL);
        assert_eq!(locked(&["arrival", "yard", "gate"]), 0);
        // Carried past the Yard: the Gate's cell waits for it.
        assert_eq!(locked(&["gate", "hall"]), locked::SECOND | locked::SPELL);
        assert_eq!(locked(&["gate", "hall", "yard"]), 0);
        // The body skill is no step's to give.
        assert_eq!(locked(&[]) & locked::TRICK, 0);
        assert_eq!(locked_by(&[], &[]), 0);
    }
}
