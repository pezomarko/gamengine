//! What an item is and does, as a player reads it (WORDS.md 2.11, 3.5): every line of it a
//! row of the words table (`kind.*`, `itemfact.*`, `damage.*`), filled from the content's
//! numbers. The hub says an item with these wherever it is shown (`ItemContent::view`), so
//! that the inventory, a stall, a trade, the smith and the forge read the same and no
//! client works any of it out.

use gm_core::matrix::{Element, Gear};
use gm_core::vocab::{DamageType, Status};
use gm_words::{W, find, num, say, w};

use crate::items::{Jobs, MAX_EDGE_PER_MILLE, Place};

const PHYSICAL: [DamageType; 3] = [DamageType::Slash, DamageType::Pierce, DamageType::Blunt];
const ELEMENTS: [DamageType; 6] = [
    DamageType::Fire,
    DamageType::Water,
    DamageType::Grass,
    DamageType::Electric,
    DamageType::Ground,
    DamageType::Air,
];
/// The nine kinds of damage by their names, in `DamageType`'s order.
const KINDS: [W; 9] = [
    W::DamageSlash,
    W::DamagePierce,
    W::DamageBlunt,
    W::DamageFire,
    W::DamageWater,
    W::DamageGrass,
    W::DamageElectric,
    W::DamageGround,
    W::DamageAir,
];

/// The kind of thing that is worn in `place`: `Weapon`, `Off hand`, `Armour`, `Accessory`.
pub fn kind(place: Place) -> &'static str {
    w(match place {
        Place::Weapon => W::KindWeapon,
        Place::Off => W::KindShield,
        Place::Armour | Place::Head | Place::Legs => W::KindArmour,
        Place::Accessory => W::KindTrinket,
    })
}

/// A place inside a sentence: `in the main hand`, `on the head`.
pub fn in_place(place: Place) -> &'static str {
    w(match place {
        Place::Weapon => W::SlotinWeapon,
        Place::Off => W::SlotinOff,
        Place::Armour => W::SlotinArmour,
        Place::Head => W::SlotinHead,
        Place::Legs => W::SlotinLegs,
        Place::Accessory => W::SlotinAccessory,
    })
}

/// A share as the change it makes: 60 per cent of a time is `40%` less, 150 is `50%` more.
fn change(percent: u8) -> String {
    num::pct((f32::from(percent) / 100.0 - 1.0).abs())
}

/// How much longer or less long an effect lasts.
fn lasts(key: W, effect: &str, percent: u8) -> String {
    let pct = change(percent);
    say(key, &[("effect", effect.into()), ("pct", (&pct).into())])
}

/// A cost in per cent of itself as the change it is: `−10%` for 90.
fn cost(key: W, percent: u8) -> String {
    let pct = num::signed_pct(f32::from(percent) / 100.0);
    say(key, &[("pct", (&pct).into())])
}

/// What a landing blow does one time in so many: `every` for each blow, `one_in` otherwise.
fn on_hit(every: Option<W>, one_in: W, effect: &str, chance: u8, ms: u32) -> String {
    let n = (100.0 / f32::from(chance.max(1))).round() as i64;
    let secs = num::secs(ms);
    let args = [
        ("n", n.into()),
        ("effect", effect.into()),
        ("secs", (&secs).into()),
    ];
    say(every.filter(|_| n <= 1).unwrap_or(one_in), &args)
}

/// The name of an effect (`Burning`); an effect with no name has none to tell.
fn effect(status: Status) -> Option<&'static str> {
    find("status", status.name(), "name")
}

/// The name of an element's own effect (GEAR.md 6: `Fire` is `Burning`).
fn effect_of(element: Element) -> Option<&'static str> {
    let own = |s: &Status| s.element() == Some(element);
    Status::ALL.into_iter().find(own).and_then(effect)
}

/// An edge in per mille as what it does (ITEMS.md 3.1): a weapon deals that much more of
/// the kind, an armour takes what `SCALE / (SCALE + edge)` leaves off it.
fn damage_line(deals: bool, kind: &str, edge: u16) -> String {
    let (e, scale) = (f32::from(edge), Gear::SCALE as f32);
    let (key, by) = match deals {
        true => (W::ItemfactDamage, 1.0 + e / scale),
        false => (W::ItemfactTaken, scale / (scale + e)),
    };
    let pct = num::signed_pct(by);
    say(key, &[("kind", kind.into()), ("pct", (&pct).into())])
}

/// The edges in words, the strongest first. Kinds of one group that share an edge are
/// said together (`Weapon`, `Spell`, or `Other spell` beside one that stands out).
pub fn damage(deals: bool, edge: &[u16; 9]) -> Vec<String> {
    let mut said: Vec<(u16, String)> = Vec::new();
    for (group, name) in [
        (&PHYSICAL[..], w(W::DamagePhysical)),
        (&ELEMENTS[..], w(W::DamageElements)),
    ] {
        let of = |v: u16| group.iter().filter(|k| edge[**k as usize] == v).count();
        // What most of the group shares, if two or more share anything.
        let shared = group
            .iter()
            .map(|k| edge[*k as usize])
            .filter(|v| *v > 0 && of(*v) >= 2)
            .max_by_key(|v| (of(*v), *v));
        let mut alone = false;
        for k in group {
            let v = edge[*k as usize];
            if v > 0 && Some(v) != shared {
                said.push((v, w(KINDS[*k as usize]).to_string()));
                alone = true;
            }
        }
        match shared {
            Some(v) if of(v) == group.len() => said.push((v, name.to_string())),
            // All but one, and that one said by its own name: these are the others.
            Some(v) if of(v) == group.len() - 1 && alone => {
                let kind = name.to_lowercase();
                said.push((v, say(W::ItemfactOtherKind, &[("kind", (&kind).into())])));
            }
            // Some of the group, and no word for which: each by its own name.
            Some(v) => {
                for k in group.iter().filter(|k| edge[**k as usize] == v) {
                    said.push((v, w(KINDS[*k as usize]).to_string()));
                }
            }
            None => {}
        }
    }
    said.sort_by_key(|(v, _)| std::cmp::Reverse(*v));
    said.into_iter()
        .map(|(v, kind)| damage_line(deals, &kind, v))
        .collect()
}

/// What the layers' jobs say (GEAR.md 6), after the edge: the element stone's effect on the
/// blows, the gems' wards, the mount's stamina.
pub fn jobs(deals: bool, jobs: &Jobs) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(oh) = jobs.on_hit
        && let Some(effect) = effect(oh.status)
    {
        out.push(on_hit(
            Some(W::ItemfactOnHitEvery),
            W::ItemfactOnHitOneIn,
            effect,
            oh.chance,
            u32::from(oh.duration_ms),
        ));
    }
    let (table, key) = match deals {
        true => (&jobs.status_dealt, W::ItemfactEffectOnThem),
        false => (&jobs.status_taken, W::ItemfactEffectOnYou),
    };
    for (e, percent) in Element::ALL.into_iter().zip(table) {
        if *percent != 100
            && let Some(effect) = effect_of(e)
        {
            out.push(lasts(key, effect, *percent));
        }
    }
    if jobs.stamina != 100 {
        let key = match deals {
            true => W::ItemfactBlowStamina,
            false => W::ItemfactBlockStamina,
        };
        out.push(cost(key, jobs.stamina));
    }
    out
}

/// How good a made thing is: `Quality 220 of 250`.
pub fn quality(edge: u16) -> String {
    let args = [("n", edge.into()), ("max", MAX_EDGE_PER_MILLE.into())];
    say(W::ItemfactQuality, &args)
}

/// What a stack that heals does, one of it: `Heals 30 health`.
pub fn heals(health: i32) -> String {
    say(W::ItemfactHeals, &[("n", health.into())])
}

/// Which guns take a stack of shot, by their names. (A round is loaded from what is
/// carried and nothing is equipped: the director, 2026-10-07.)
pub fn loads(guns: &[&str]) -> String {
    if guns.is_empty() {
        return w(W::ItemfactLoadsNothing).to_string();
    }
    let guns: Vec<String> = guns.iter().map(|g| g.to_string()).collect();
    let list = gm_words::joined(&guns, W::ListAnd);
    say(W::ItemfactLoads, &[("list", (&list).into())])
}

/// What a part adds to the thing it is put in.
pub fn adds(edge: u32) -> String {
    say(W::ItemfactAdds, &[("n", edge.into())])
}

/// What an element stone does before it is in anything: on a weapon, and on what is worn.
pub fn stone(status: Status, chance: u8, ms: u16, worn: u8) -> Vec<String> {
    let Some(effect) = effect(status) else {
        return Vec::new();
    };
    vec![
        on_hit(None, W::ItemfactPartOnHit, effect, chance, u32::from(ms)),
        lasts(W::ItemfactPartWorn, effect, worn),
    ]
}

/// What a gem does: the effect of `element`, or of whatever stone the thing has (`None`).
pub fn gem(element: Option<Element>, worn: u8, dealt: u8) -> Vec<String> {
    let of = element
        .and_then(effect_of)
        .unwrap_or(w(W::ItemfactPartStone));
    vec![
        lasts(W::ItemfactPartWorn, of, worn),
        lasts(W::ItemfactPartWeapon, of, dealt),
    ]
}

/// What a mount does for the stamina; one that changes nothing has nothing to tell.
pub fn mount(stamina: u8) -> Option<String> {
    (stamina != 100).then(|| cost(W::ItemfactWorkStamina, stamina))
}
