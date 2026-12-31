//! What things do, in numbers a player can read (WORDS.md 3.5 and 3.6): the rules line
//! under an ability's description, the rows a build comes to, coin. The sentences are the
//! words table's (`gm_words`); the numbers are the content's and the matrix's; nothing here
//! decides anything.

use gm_core::build::AbilityDef;
use gm_core::matrix::{Attributes, Derived};
use gm_core::tick::TickRate;
use gm_core::vocab::{
    ApplyStatus, AreaEffect, DamagePacket, DamageType, Guard, MoveKind, Origin, Shape, Status,
    Trigger, Verb,
};
use gm_words::{Arg, P, W, count, fill, find, num, say, w};

/// The rate a description is read at: the rate of the pack the hub serves (gm-hub
/// `content_rate`), which is the finest there is. A zone compiles the same content at its
/// own rate, rounding every time up to its tick, so the town's pack (20 Hz, 50 ms a tick)
/// says a katana's 520 ms is 550 and the arena's (64 Hz) says 531: both true where they
/// are fought, and two answers on two screens. A screen describes an ability from the
/// hub's pack at this rate, wherever the character stands.
pub const RATE: TickRate = TickRate::COMBAT;

/// Ticks as seconds a player reads (`0.5 s`, `6 s`): the one place a screen gets an
/// ability's time from.
pub fn seconds(rate: TickRate, ticks: u32) -> String {
    num::secs(rate.ticks_to_ms(ticks))
}

/// When an ability is back, alone: `0.5 s`; nothing for one without a cooldown. (The
/// character page's short list; the rules line says `Cooldown 0.5 s`.)
pub fn cooldown(def: &AbilityDef, rate: TickRate) -> Option<String> {
    (def.ability.cooldown.ticks > 0).then(|| seconds(rate, def.ability.cooldown.ticks))
}

/// The speed every signed percent of "Speed" is against: 10 Agility on a medium build
/// (`(280 + 2 * 10) * 1.0`, MATRIX.md 6).
pub const BASE_SPEED: f32 = 300.0;

fn kind(dtype: DamageType) -> &'static str {
    w(match dtype {
        DamageType::Slash => W::DamageSlash,
        DamageType::Pierce => W::DamagePierce,
        DamageType::Blunt => W::DamageBlunt,
        DamageType::Fire => W::DamageFire,
        DamageType::Water => W::DamageWater,
        DamageType::Grass => W::DamageGrass,
        DamageType::Electric => W::DamageElectric,
        DamageType::Ground => W::DamageGround,
        DamageType::Air => W::DamageAir,
    })
}

/// `6 Slash damage`: a number that came off somebody, of its kind.
pub fn damage_of(n: u32, dtype: DamageType) -> String {
    say(
        W::RulesDamage,
        &[("n", n.into()), ("kind", kind(dtype).into())],
    )
}

/// The kind of damage an ability's first blow, bolt or area deals; nothing for one that
/// deals none.
pub fn damage_kind(def: &AbilityDef) -> Option<DamageType> {
    def.ability.steps.iter().find_map(|step| match &step.verb {
        Verb::MeleeArc(m) => Some(m.damage.dtype),
        Verb::Projectile(p) => Some(p.damage.dtype),
        Verb::AreaEffect(area) => area.damage.map(|d| d.dtype),
        _ => None,
    })
}

/// What a blow deals: `6 Slash damage`, and `20 toward a stagger` beside it (against Poise).
fn damage(chips: &mut Vec<String>, d: &DamagePacket) {
    if d.amount > 0 {
        chips.push(damage_of(d.amount as u32, d.dtype));
    }
    if d.stagger > 0 {
        chips.push(say(W::RulesStagger, &[("n", (d.stagger as u32).into())]));
    }
}

/// An effect put on someone: `Knocked Down 1 s`, `Slowed 30% for 6 s`, `Burning: 1 a
/// second for 6 s`, `Cleanse`.
fn effect(rate: TickRate, st: &ApplyStatus) -> String {
    let name = find("status", st.status.name(), "name").unwrap_or_default();
    let secs = seconds(rate, st.duration);
    let args = [("effect", Arg::Text(name)), ("secs", Arg::Text(&secs))];
    match st.status {
        Status::Venom => {
            let args = [
                ("effect", name.into()),
                ("n", Arg::Int(st.magnitude.round() as i64)),
            ];
            say(W::RulesEffectRateWhile, &args)
        }
        Status::Cleanse | Status::Dispel => say(W::RulesEffectNow, &args),
        // A tick or two: it interrupts and is gone.
        _ if rate.ticks_to_ms(st.duration) < 100 => say(W::RulesEffectNow, &args),
        Status::Burn | Status::Bleed | Status::Regen => {
            let n = st.magnitude.round() as i64;
            fill(&fill(w(W::RulesEffectRate), &args), &[("n", Arg::Int(n))])
        }
        Status::Slow | Status::Haste | Status::Fortify | Status::Weaken | Status::Fury => {
            let pct = num::pct(st.magnitude);
            fill(
                &fill(w(W::RulesEffectPct), &args),
                &[("pct", Arg::Text(&pct))],
            )
        }
        _ => say(W::RulesEffect, &args),
    }
}

/// What an area deals each pulse and puts on those in it.
fn area_deals(chips: &mut Vec<String>, rate: TickRate, ar: &AreaEffect) {
    let pulses = ar.duration > 0 && ar.interval > 0;
    if let Some(d) = &ar.damage {
        if d.amount > 0 && pulses {
            let every = rate.ticks_to_ms(ar.interval);
            let secs = seconds(rate, ar.interval);
            let args = [
                ("n", Arg::Int(d.amount as i64)),
                ("kind", Arg::Text(kind(d.dtype))),
                ("secs", Arg::Text(&secs)),
            ];
            let key = if every == 1000 {
                W::RulesDamageEach
            } else {
                W::RulesDamageEvery
            };
            chips.push(say(key, &args));
        } else {
            damage(chips, d);
        }
    }
    for st in &ar.effects {
        // An area that stays puts its effect on again every pulse: what a player gets is
        // the rate while standing in it, not the few ticks one pulse lasts.
        let renewed = pulses && st.duration <= 2 * ar.interval;
        let rated = matches!(st.status, Status::Burn | Status::Bleed | Status::Regen);
        if renewed && rated {
            let name = find("status", st.status.name(), "name").unwrap_or_default();
            let n = st.magnitude.round() as i64;
            chips.push(say(
                W::RulesEffectRateWhile,
                &[("effect", name.into()), ("n", Arg::Int(n))],
            ));
        } else {
            chips.push(effect(rate, st));
        }
    }
}

/// It is laid where the player aims, and not before the body or round it.
fn aimed(area: &AreaEffect) -> bool {
    matches!(area.origin, Origin::Aim { .. })
}

/// Where an area is: its size, and around what.
fn area_place(ar: &AreaEffect, landed: bool) -> String {
    let (size, shaped) = match ar.shape {
        Shape::Sphere { radius } | Shape::Cylinder { radius, .. } => (radius, None),
        Shape::Cone { length, .. } => (length, Some(W::RulesCone)),
        Shape::Box { half_extents } => (half_extents[0] * 2.0, Some(W::RulesAcross)),
    };
    let key = shaped.unwrap_or(match ar.origin {
        _ if landed => W::RulesThenArea,
        Origin::Aim { .. } => W::RulesAroundAim,
        Origin::Impact => W::RulesAroundImpact,
        Origin::Weapon { .. } | Origin::SelfEyes | Origin::Ahead { .. } => W::RulesAroundAhead,
        _ => W::RulesAroundYou,
    });
    say(key, &[("dist", num::metres(size).as_str().into())])
}

/// An area of its own: what it deals, where it is, when it comes and how long it stays.
fn area(chips: &mut Vec<String>, rate: TickRate, ar: &AreaEffect) {
    area_deals(chips, rate, ar);
    chips.push(area_place(ar, false));
    if ar.delay > 0 {
        chips.push(say(
            W::RulesAfter,
            &[("secs", seconds(rate, ar.delay).as_str().into())],
        ));
    }
    if ar.duration > 0 {
        chips.push(say(
            W::RulesLasts,
            &[("secs", seconds(rate, ar.duration).as_str().into())],
        ));
    }
}

/// One verb of an ability's script as chips.
fn verb(chips: &mut Vec<String>, rate: TickRate, verb: &Verb) {
    let secs = |ticks| seconds(rate, ticks);
    match verb {
        Verb::MeleeArc(m) => {
            damage(chips, &m.damage);
            chips.push(num::reach(m.reach));
            if m.max_targets > 1 {
                chips.push(say(
                    W::RulesHitsUpTo,
                    &[("n", (m.max_targets as u32).into())],
                ));
            }
        }
        Verb::Projectile(p) => {
            damage(chips, &p.damage);
            if p.count > 1 {
                chips.push(say(W::RulesAtOnce, &[("n", (p.count as u32).into())]));
            }
            if p.pierce > 0 {
                chips.push(say(
                    W::RulesPassesThrough,
                    &[("n", (p.pierce as u32 + 1).into())],
                ));
            }
            for trigger in &p.on_hit {
                match trigger {
                    Trigger::Status(st) => chips.push(effect(rate, st)),
                    // What a bolt sets off where it lands: the place first, so the second
                    // damage is plainly the burst's and not the bolt's.
                    Trigger::Area(ar) => {
                        chips.push(area_place(ar, true));
                        area_deals(chips, rate, ar);
                    }
                }
            }
        }
        Verb::AreaEffect(ar) => area(chips, rate, ar),
        Verb::ApplyStatus(st) => chips.push(effect(rate, st)),
        Verb::MoveSelf(m) => {
            let travelled =
                |speed: f32, ticks| num::metres(speed * rate.ticks_to_ms(ticks) as f32 / 1000.0);
            chips.push(match m.kind {
                MoveKind::Dash { speed, duration } => say(
                    W::RulesDash,
                    &[("dist", travelled(speed, duration).as_str().into())],
                ),
                MoveKind::Charge {
                    speed, duration, ..
                } => say(
                    W::RulesCharge,
                    &[("dist", travelled(speed, duration).as_str().into())],
                ),
                MoveKind::Blink { distance } => say(
                    W::RulesBlink,
                    &[("dist", num::metres(distance).as_str().into())],
                ),
                MoveKind::Leap { .. } => w(W::RulesLeap).to_string(),
            });
            if m.iframes > 0 {
                chips.push(say(
                    W::RulesUntouchable,
                    &[("secs", secs(m.iframes).as_str().into())],
                ));
            }
        }
        Verb::Guard(Guard::Block(b)) => {
            chips.push(say(
                W::RulesBlock,
                &[("pct", num::pct(b.mitigation).as_str().into())],
            ));
            chips.push(say(
                W::RulesBlockCost,
                &[("n", (b.stamina_per_hit as u32).into())],
            ));
            if b.stops_projectiles {
                chips.push(w(W::RulesBlockArrows).to_string());
            }
            if b.move_speed_scale < 1.0 {
                let pct = num::pct(b.move_speed_scale);
                chips.push(say(W::RulesGuardMove, &[("pct", pct.as_str().into())]));
            }
        }
        Verb::Guard(Guard::Parry(p)) => {
            chips.push(say(
                W::RulesParry,
                &[("secs", secs(p.window).as_str().into())],
            ));
        }
    }
}

/// The rules line of an ability (WORDS.md 3.6): chips in a fixed order, what it deals and
/// puts on whom, how far it reaches, what it costs, when it is back, what it does to you.
/// The description above it is the table's `ability.<key>.line`; the two are never merged.
pub fn rules_line(def: &AbilityDef, rate: TickRate) -> String {
    let a = &def.ability;
    let secs = |ticks| seconds(rate, ticks);
    let mut chips: Vec<String> = Vec::new();
    for step in &a.steps {
        verb(&mut chips, rate, &step.verb);
    }
    // A blow's reach is its range, and a cone's length is; only what flies or is placed has
    // one of its own.
    let said = a.steps.iter().any(|s| match &s.verb {
        Verb::MeleeArc(_) => true,
        Verb::AreaEffect(area) => area.reach() == Some(a.range) && !aimed(area),
        _ => false,
    });
    if a.range > 0.0 && !said {
        chips.push(say(
            W::RulesRange,
            &[("dist", num::metres(a.range).as_str().into())],
        ));
    }
    if let Some(f) = &a.firearm {
        chips.push(count(P::RulesMagazine, f.magazine as i64, &[]));
        chips.push(say(
            W::RulesReload,
            &[("secs", secs(f.reload).as_str().into())],
        ));
        if f.headshot > 1.0 {
            chips.push(say(
                W::RulesHead,
                &[("n", (f.headshot.round() as u32).into())],
            ));
        }
    }
    let share = |per_mille: u16| num::pct(per_mille as f32 / 1000.0);
    for (flat, part, flat_key, part_key) in [
        (
            a.cost.stamina,
            a.cost.stamina_share,
            W::SkillwordCostSt,
            W::SkillwordCostShareSt,
        ),
        (
            a.cost.focus,
            a.cost.focus_share,
            W::SkillwordCostMp,
            W::SkillwordCostShareMp,
        ),
    ] {
        if flat > 0 {
            chips.push(say(flat_key, &[("n", (flat as u32).into())]));
        }
        if part > 0 {
            chips.push(say(part_key, &[("pct", share(part).as_str().into())]));
        }
    }
    if let Some(back) = cooldown(def, rate) {
        chips.push(say(W::SkillwordCooldown, &[("secs", back.as_str().into())]));
    }
    if let Some(element) = def.aspect {
        let name = find("element", element.name(), "name").unwrap_or_default();
        chips.push(say(W::SkillwordNeedsElement, &[("element", name.into())]));
    }
    if a.move_scale == 0.0 {
        chips.push(w(W::RulesStandStill).to_string());
    } else if a.move_scale < 0.5 {
        let pct = num::pct(a.move_scale);
        chips.push(say(W::RulesYouMove, &[("pct", pct.as_str().into())]));
    }
    // A chip said twice (two steps that stagger alike) is said once.
    let mut said: Vec<String> = Vec::new();
    for chip in chips {
        if !said.contains(&chip) {
            said.push(chip);
        }
    }
    said.join(w(W::RulesJoin))
}

/// A row of a build: its name (and its short form, for a tight row), its value as a
/// player reads it, and the tooltip that says what it means and what 0% is.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: &'static str,
    pub short: Option<&'static str>,
    pub value: String,
    pub tip: &'static str,
}

/// The five attributes as rows: `Strength` (`STR`), the points, what the attribute is for.
pub fn attribute_rows(attributes: Attributes) -> [Row; 5] {
    let keys = [
        (
            W::AttributeStrName,
            W::AttributeStrShort,
            W::AttributeStrLine,
        ),
        (
            W::AttributeAgiName,
            W::AttributeAgiShort,
            W::AttributeAgiLine,
        ),
        (
            W::AttributeConName,
            W::AttributeConShort,
            W::AttributeConLine,
        ),
        (
            W::AttributeIntName,
            W::AttributeIntShort,
            W::AttributeIntLine,
        ),
        (
            W::AttributeSprName,
            W::AttributeSprShort,
            W::AttributeSprLine,
        ),
    ];
    let points = attributes.as_array();
    std::array::from_fn(|i| Row {
        name: w(keys[i].0),
        short: Some(w(keys[i].1)),
        value: points[i].to_string(),
        tip: w(keys[i].2),
    })
}

fn row(name: W, format: W, tip: W, args: &[(&str, Arg<'_>)]) -> Row {
    Row {
        name: w(name),
        short: None,
        value: say(format, args),
        tip: w(tip),
    }
}

/// What a build comes to (WORDS.md 2.3): the pools, then what it deals, what it takes and
/// how it moves, each a signed percent against 10 in the attribute or a plain share.
pub fn build_rows(d: &Derived) -> Vec<Row> {
    let whole = |v: f32| Arg::Int(v.round() as i64);
    let share = |v: f32| Arg::Int((v * 100.0).round() as i64);
    let regen = format!("{:.1}", d.stamina_regen);
    let (blows, spells) = (
        num::signed_pct(d.physical_mult),
        num::signed_pct(d.elemental_mult),
    );
    let speed = num::signed_pct(d.max_speed / BASE_SPEED);
    vec![
        row(
            W::StatHealthName,
            W::StatHealthFormat,
            W::StatHealthLine,
            &[("n", d.health.into())],
        ),
        row(
            W::StatStaminaName,
            W::StatStaminaFormat,
            W::StatStaminaLine,
            &[("n", whole(d.stamina)), ("rate", regen.as_str().into())],
        ),
        row(
            W::StatManaName,
            W::StatManaFormat,
            W::StatManaLine,
            &[("n", whole(d.focus))],
        ),
        row(
            W::StatWeaponDamageName,
            W::StatWeaponDamageFormat,
            W::StatWeaponDamageLine,
            &[("pct", blows.as_str().into())],
        ),
        row(
            W::StatSpellDamageName,
            W::StatSpellDamageFormat,
            W::StatSpellDamageLine,
            &[("pct", spells.as_str().into())],
        ),
        row(
            W::StatWeaponDefenceName,
            W::StatWeaponDefenceFormat,
            W::StatWeaponDefenceLine,
            &[("n", share(d.armour))],
        ),
        row(
            W::StatSpellDefenceName,
            W::StatSpellDefenceFormat,
            W::StatSpellDefenceLine,
            &[("n", share(d.ward))],
        ),
        row(
            W::StatDodgeName,
            W::StatDodgeFormat,
            W::StatDodgeLine,
            &[("n", share(d.evasion))],
        ),
        row(
            W::StatSpeedName,
            W::StatSpeedFormat,
            W::StatSpeedLine,
            &[("pct", speed.as_str().into())],
        ),
    ]
}

/// The numbers under the fold ("More numbers"): what returns at rest, Poise, knockback,
/// and how long a harmful effect stays.
pub fn more_rows(d: &Derived) -> Vec<Row> {
    let rate = |v: f32| format!("{v:.1}");
    let (health, stamina, mana) = (
        rate(d.rest_health),
        rate(d.rest_stamina),
        rate(d.rest_focus),
    );
    let (taken, dealt) = (
        num::signed_pct(d.knockback_taken),
        num::signed_pct(d.knockback_dealt),
    );
    let effects = num::signed_pct(d.status_duration);
    vec![
        row(
            W::StatRestHealthName,
            W::StatRestHealthFormat,
            W::StatRestHealthLine,
            &[("rate", health.as_str().into())],
        ),
        row(
            W::StatRestStaminaName,
            W::StatRestStaminaFormat,
            W::StatRestStaminaLine,
            &[("rate", stamina.as_str().into())],
        ),
        row(
            W::StatRestManaName,
            W::StatRestManaFormat,
            W::StatRestManaLine,
            &[("rate", mana.as_str().into())],
        ),
        row(
            W::StatPoiseName,
            W::StatPoiseFormat,
            W::StatPoiseLine,
            &[("n", Arg::Int(d.stagger_threshold.round() as i64))],
        ),
        row(
            W::StatKnockbackTakenName,
            W::StatKnockbackTakenFormat,
            W::StatKnockbackTakenLine,
            &[("pct", taken.as_str().into())],
        ),
        row(
            W::StatKnockbackDealtName,
            W::StatKnockbackDealtFormat,
            W::StatKnockbackDealtLine,
            &[("pct", dealt.as_str().into())],
        ),
        row(
            W::StatEffectTimeName,
            W::StatEffectTimeFormat,
            W::StatEffectTimeLine,
            &[("pct", effects.as_str().into())],
        ),
    ]
}

/// Coin in words, from silver: `3 gold 20 silver`, `No coin`.
pub fn coin(silver: i64) -> String {
    num::coin(silver)
}

/// Coin for a tight column: `3g 20s`, `20s`, `0s`.
pub fn coin_short(silver: i64) -> String {
    let (gold, rest) = (silver / 100, silver % 100);
    let gold_text = say(W::CoinShortGold, &[("n", Arg::Int(gold))]);
    let rest_text = say(W::CoinShortSilver, &[("n", Arg::Int(rest))]);
    match (gold, rest) {
        (0, _) => rest_text,
        (_, 0) => gold_text,
        _ => format!("{gold_text} {rest_text}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::sim::test_content;
    use gm_words::lint;

    const RATE: TickRate = TickRate::COMBAT;

    fn clean(text: &str, what: &str) {
        let found = lint::drawn(text, &lint::shipped());
        assert!(found.is_empty(), "{what}: {text:?} breaks {found:?}");
    }

    fn line_of(key: &str) -> String {
        let pack = test_content::pack(RATE);
        let def = pack
            .abilities
            .iter()
            .find(|a| a.key == key)
            .unwrap_or_else(|| panic!("{key}"));
        rules_line(def, RATE)
    }

    #[test]
    fn every_ability_s_rules_line_is_fit_to_draw() {
        let pack = test_content::pack(RATE);
        assert_eq!(pack.abilities.len(), 99);
        for def in &pack.abilities {
            let line = rules_line(def, RATE);
            assert!(!line.is_empty(), "{} has nothing to say", def.key);
            clean(&line, &def.key);
            // The same in the town's rate: seconds do not depend on the zone's ticks.
            clean(&rules_line(def, TickRate::TOWN), &def.key);
            if std::env::var("GM_PRINT_RULES").is_ok() {
                println!("{:16} {line}", def.key);
            }
        }
    }

    /// The line under seven abilities, to the letter: a blow, a body skill, a guard, a bolt
    /// that bursts, a cone (its length is its range, said once), an area that stays, a gun.
    #[test]
    fn seven_rules_lines_to_the_letter() {
        for (key, line) in [
            (
                "fists",
                "2 Blunt damage \u{b7} 8 toward a stagger \u{b7} arm's length \u{b7} Cooldown 0.5 s",
            ),
            (
                "charge",
                "Charge 9 m \u{b7} 1 Blunt damage \u{b7} arm's length \u{b7} Knocked Down 1 s \u{b7} 3 ST \u{b7} Cooldown 6 s",
            ),
            (
                "shield_wall",
                "Blocks 80% from the front \u{b7} 1 ST a blocked hit \u{b7} stops arrows \u{b7} you move at 50%",
            ),
            (
                "fireball",
                "2 Fire damage \u{b7} 10 toward a stagger \u{b7} then 3 m around where it lands \u{b7} 9 Fire damage \u{b7} 15 toward a stagger \u{b7} Burning: 1 a second for 8 s \u{b7} range 19 m \u{b7} 4 MP \u{b7} Cooldown 8 s \u{b7} Needs Fire",
            ),
            (
                "chill_wave",
                "8 Water damage \u{b7} 10 toward a stagger \u{b7} Chilled 6 s \u{b7} 6 m in front of you \u{b7} 2 MP \u{b7} Cooldown 4 s \u{b7} Needs Water",
            ),
            (
                "sanctuary",
                "Mending: 4 a second \u{b7} Cleanse \u{b7} 5 m around where you aim \u{b7} lasts 10 s \u{b7} range 16 m \u{b7} 60% of your mana \u{b7} Cooldown 40 s",
            ),
            (
                "musket",
                "11 Pierce damage \u{b7} 15 toward a stagger \u{b7} Slowed 50% for 1.5 s \u{b7} range 47 m \u{b7} 1 shot \u{b7} Reload 2.8 s \u{b7} Head \u{d7}4 \u{b7} Cooldown 1.2 s",
            ),
        ] {
            assert_eq!(line_of(key), line, "{key}");
        }
    }

    /// The defect of 2026-12-23: the selector (the hub's pack, 64 Hz) said the Fists are
    /// back in 0.5 s and the character page (the town's pack, 20 Hz) said 0.4 s. The
    /// content says 450 ms: 29 ticks (453 ms) at 64 Hz, 9 ticks (450 ms) at 20 Hz, and
    /// `{:.1}` of 0.45 as a float printed 0.4. Both are half a second here.
    #[test]
    fn the_fists_are_back_in_half_a_second_whatever_pack_says_it() {
        for rate in [TickRate::COMBAT, TickRate::TOWN] {
            let pack = test_content::pack(rate);
            let fists = pack.abilities.iter().find(|a| a.key == "fists").unwrap();
            assert_eq!(
                rate.ticks_to_ms(fists.ability.cooldown.ticks) / 10,
                45,
                "{rate:?}"
            );
            assert_eq!(cooldown(fists, rate).as_deref(), Some("0.5 s"), "{rate:?}");
            assert!(
                rules_line(fists, rate).contains("Cooldown 0.5 s"),
                "{rate:?}"
            );
        }
    }

    /// What a zone's own pack would say against the hub's, for every ability's cooldown:
    /// where a tick's rounding crosses a tenth they differ, which is why a screen reads
    /// the hub's pack at [`RATE`] and never the zone's.
    #[test]
    fn a_cooldown_is_read_from_the_hub_s_pack_because_a_zone_s_rounds_to_its_tick() {
        let (hub, town) = (test_content::pack(RATE), test_content::pack(TickRate::TOWN));
        let mut differ = Vec::new();
        for (a, b) in hub.abilities.iter().zip(&town.abilities) {
            assert_eq!(a.key, b.key);
            let (said, in_town) = (cooldown(a, RATE), cooldown(b, TickRate::TOWN));
            // A zone never says a cooldown is shorter than the content wrote it.
            assert!(
                TickRate::TOWN.ticks_to_ms(b.ability.cooldown.ticks) + 16
                    > RATE.ticks_to_ms(a.ability.cooldown.ticks)
            );
            if said != in_town {
                differ.push(format!("{} {:?} {:?}", a.key, said, in_town));
            }
        }
        if std::env::var("GM_PRINT_RULES").is_ok() {
            println!("cooldowns the town's pack says otherwise: {differ:#?}");
        }
        // Not the Fists, nor any cooldown written in fifties of a millisecond.
        assert!(
            !differ.iter().any(|d| d.starts_with("fists ")),
            "{differ:?}"
        );
    }

    #[test]
    fn the_eight_bodies_rows_are_fit_to_draw() {
        let pack = test_content::pack(RATE);
        // (The eight, and the men of four, who are their women's numbers: BODIES.md 6.10.)
        assert_eq!(pack.bodies.len(), 12);
        for body in &pack.bodies {
            let f = body.floors;
            // Thirty points spread evenly over the body's base: a build a player could have.
            let spread = Attributes {
                str_: f.str_ + 6,
                agi: f.agi + 6,
                con: f.con + 6,
                int: f.int + 6,
                spr: f.spr + 6,
            };
            for attributes in [f, spread] {
                let d = Derived::compute(attributes, body.frame);
                let rows = attribute_rows(attributes)
                    .into_iter()
                    .chain(build_rows(&d))
                    .chain(more_rows(&d));
                for r in rows {
                    assert!(!r.name.is_empty() && !r.value.is_empty() && !r.tip.is_empty());
                    for text in [r.name, r.value.as_str(), r.tip] {
                        clean(text, &body.key);
                    }
                    if let Some(short) = r.short {
                        clean(short, &body.key);
                    }
                }
            }
        }
    }

    #[test]
    fn a_build_s_numbers_are_signed_percents_against_ten_in_the_attribute() {
        // The Elder of the review's capture c_05: STR 6, AGI 6, CON 9, INT 14, SPR 20.
        let pack = test_content::pack(RATE);
        let elder = pack.bodies.iter().find(|b| b.key == "elder").unwrap();
        let attributes = Attributes {
            str_: 6,
            agi: 6,
            con: 9,
            int: 14,
            spr: 20,
        };
        let d = Derived::compute(attributes, elder.frame);
        let value = |name: &str| {
            let rows: Vec<Row> = build_rows(&d).into_iter().chain(more_rows(&d)).collect();
            rows.into_iter()
                .find(|r| r.name == name)
                .unwrap_or_else(|| panic!("{name}"))
                .value
        };
        assert_eq!(value("Health"), "86");
        assert_eq!(value("Weapon damage"), "\u{2212}16%"); // was "blows x0.84"
        assert_eq!(value("Spell damage"), "+16%"); // was "spells x1.16"
        assert_eq!(value("Weapon defence"), "13%"); // was "DEF 13%"
        assert_eq!(value("Spell defence"), "50%"); // was "ward 50%"
        assert_eq!(value("Dodge"), "9%"); // was "evasion 9%"
        assert_eq!(value("Speed"), "\u{2212}7%"); // was "speed 280 u/s"
        assert_eq!(value("Health while resting"), "+1.4/s"); // was "rest HP +1.4/s"
        assert_eq!(value("Poise"), "67"); // was "stagger at 67"
        assert_eq!(value("Harmful effects on you"), "\u{2212}30% time"); // was "status time x0.70"
        let strength = &attribute_rows(attributes)[0];
        assert_eq!(
            (strength.name, strength.short, strength.value.as_str()),
            ("Strength", Some("STR"), "6")
        );
        // Ten everywhere on a medium build is the baseline: every signed percent is +0%.
        let soldier = pack.bodies.iter().find(|b| b.key == "soldier").unwrap();
        let ten = Attributes {
            str_: 10,
            agi: 10,
            con: 10,
            int: 10,
            spr: 10,
        };
        let d = Derived::compute(ten, soldier.frame);
        for r in build_rows(&d).into_iter().chain(more_rows(&d)) {
            if r.value.contains('%')
                && (r.value.starts_with('+') || r.value.starts_with('\u{2212}'))
            {
                assert!(r.value.starts_with("+0%"), "{}: {}", r.name, r.value);
            }
        }
    }

    #[test]
    fn coin_is_said_in_gold_and_silver() {
        assert_eq!(coin(320), "3 gold 20 silver");
        assert_eq!(coin(0), "No coin");
        assert_eq!(coin_short(320), "3g 20s");
        assert_eq!(coin_short(20), "20s");
        assert_eq!(coin_short(300), "3g");
        assert_eq!(coin_short(0), "0s");
        for silver in [0, 7, 100, 320, 10_005] {
            clean(&coin(silver), "coin");
            clean(&coin_short(silver), "coin");
        }
    }
}
