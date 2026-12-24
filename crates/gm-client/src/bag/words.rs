//! An item in the words table's words (WORDS.md 2.11, 3.5, 3.6; ITEMS.md 6): what it is
//! called, what kind of thing it is, its line, what it does in numbers, where it sits, and
//! whether this character's hands can use it. The inventory, the storage and the stall say
//! nothing about an item that does not come from here.
//!
//! The hub still words what an item does itself (`ItemSummary::what` and `does`: `a weapon,
//! 20 of 250`, `slash +1.8%`, `heals 30, used with F`). Until it takes those sentences from
//! the table (the servers' sweep, WORDS.md 7.4), `fact` says each of today's shapes in the
//! table's words and lets any other line through as the hub wrote it.

use gm_core::vocab::Mode;
use gm_words::{Arg, W, find, num, say, w};

use super::*;

/// What an item is called: the table's name for its template, or for a part its
/// material's (`Iron`); never the template's id.
pub(crate) fn item_name(item: &ItemSummary) -> String {
    match (item.place, item.components.first()) {
        (PLACE_NONE, Some((_, m))) if item.cap == 0 => match find("material", m, "name") {
            Some(name) => name.to_string(),
            None => crate::words::item_name(&material(m)),
        },
        _ => crate::words::item_name(&item.template),
    }
}

/// The name with how many there are of a stack: `Bandage ×3`.
pub(crate) fn title(item: &ItemSummary) -> String {
    match item.cap {
        0 => item_name(item),
        _ => format!("{} {}", item_name(item), num::times(item.quantity)),
    }
}

/// The kind of thing it is (`Weapon`, `Armour`, `Supplies`, `Crafting part`), by where it
/// is worn and whether it stacks.
pub(crate) fn kind(item: &ItemSummary) -> &'static str {
    w(match item.place {
        PLACE_WEAPON => W::KindWeapon,
        PLACE_OFF => W::KindShield,
        PLACE_ARMOUR | PLACE_HEAD | PLACE_LEGS => W::KindArmour,
        PLACE_ACCESSORY => W::KindTrinket,
        _ if item.cap > 0 => W::KindStack,
        _ => W::KindPart,
    })
}

/// The table's sentence about it: the template's, or a part's material's.
pub(crate) fn line(item: &ItemSummary) -> Option<&'static str> {
    match (item.place, item.components.first()) {
        (PLACE_NONE, Some((_, m))) if item.cap == 0 => find("material", m, "line"),
        _ => find("item", &item.template, "line"),
    }
}

/// A place of the body by its name (`Main hand`).
pub(crate) fn slot_name(place: u8) -> &'static str {
    w(match place {
        PLACE_WEAPON => W::SlotWeapon,
        PLACE_OFF => W::SlotOff,
        PLACE_ARMOUR => W::SlotArmour,
        PLACE_HEAD => W::SlotHead,
        PLACE_LEGS => W::SlotLegs,
        _ => W::SlotAccessory,
    })
}

/// A kind of damage as the hub's lines name it, in the table's word.
fn damage_word(kind: &str) -> Option<&'static str> {
    Some(w(match kind {
        "slash" => W::DamageSlash,
        "pierce" => W::DamagePierce,
        "blunt" => W::DamageBlunt,
        "physical" => W::DamagePhysical,
        "fire" => W::DamageFire,
        "water" => W::DamageWater,
        "grass" => W::DamageGrass,
        "electric" => W::DamageElectric,
        "ground" => W::DamageGround,
        "air" => W::DamageAir,
        "elements" => W::DamageElements,
        _ => return None,
    }))
}

/// `+11.0%` or `-9.9%` as a whole per cent with its sign, a half rounding up (in whole
/// numbers: 9.5 as a float is 9.4999): `(1, 11)`, `(-1, 10)`.
fn change(text: &str) -> Option<(i32, i32)> {
    let number = text.strip_suffix('%')?;
    let (sign, digits) = match number.as_bytes().first()? {
        b'+' => (1, &number[1..]),
        b'-' => (-1, &number[1..]),
        _ => return None,
    };
    let (whole, tenth) = digits.split_once('.').unwrap_or((digits, "0"));
    let all_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(whole) || !all_digits(tenth) || tenth.len() > 1 {
        return None;
    }
    let tenths: i32 = whole.parse::<i32>().ok()?.checked_mul(10)? + tenth.parse::<i32>().ok()?;
    Some((sign, (tenths + 5) / 10))
}

/// One of the hub's lines about what an item does, in the table's words: `slash +11.0%`
/// is `Slash damage +11%`, `other elements -9.9%` is `Other spell damage taken −10%`,
/// `heals 30, used with F` is `Heals 30 health`. A line of no shape known here is the
/// hub's own, with a capital.
pub(crate) fn fact(line: &str) -> String {
    let (other, rest) = match line.strip_prefix("other ") {
        Some(rest) => (true, rest),
        None => (false, line),
    };
    if let Some((kind, amount)) = rest.split_once(' ')
        && let (Some(kind), Some((sign, by))) = (damage_word(kind), change(amount))
    {
        let kind = match other {
            true => say(
                W::UiInventoryOtherKind,
                &[("kind", (&kind.to_lowercase()).into())],
            ),
            false => kind.to_string(),
        };
        // More dealt, or less taken: the sign is the hub's.
        let key = match sign {
            1 => W::ItemfactDamage,
            _ => W::ItemfactTaken,
        };
        let pct = num::signed_pct(1.0 + (sign * by) as f32 / 100.0);
        return say(key, &[("kind", (&kind).into()), ("pct", (&pct).into())]);
    }
    if let Some(n) = line
        .strip_prefix("heals ")
        .and_then(|rest| rest.split(',').next())
        .and_then(|n| n.trim().parse::<i64>().ok())
    {
        return say(W::ItemfactHeals, &[("n", Arg::Int(n))]);
    }
    capital(line)
}

/// A sentence somebody else wrote (the hub's, the zone's), beginning with a capital.
pub(crate) fn capital(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// How good a made thing is, from the hub's `a weapon, 220 of 250`: `Quality 220 of 250`.
fn quality(what: &str) -> Option<String> {
    let (_, budget) = what.rsplit_once(", ")?;
    let (n, max) = budget.split_once(" of ")?;
    let (n, max): (i64, i64) = (n.parse().ok()?, max.parse().ok()?);
    Some(say(
        W::ItemfactQuality,
        &[("n", Arg::Int(n)), ("max", Arg::Int(max))],
    ))
}

/// Everything it does in numbers, the strongest first, then how good it is and how many
/// are carried. (When the hub says a weapon does not fit, its last line is its own words
/// for that: `fit` says it for this character instead.)
pub(crate) fn facts(item: &ItemSummary) -> Vec<String> {
    let said = match item.fits {
        true => &item.does[..],
        false => &item.does[..item.does.len().saturating_sub(1)],
    };
    let mut out: Vec<String> = said.iter().map(|line| fact(line)).collect();
    out.extend(quality(&item.what));
    if item.cap > 0 {
        out.push(say(
            W::ItemfactCount,
            &[
                ("n", Arg::Int(item.quantity as i64)),
                ("max", Arg::Int(item.cap as i64)),
            ],
        ));
    }
    out
}

/// A control style by its name (`First Person`).
pub(crate) fn style_name(style: Mode) -> &'static str {
    w(match style {
        Mode::Action => W::StyleActionName,
        Mode::Rpg => W::StyleRpgName,
        Mode::Fps => W::StyleFpsName,
    })
}

/// Why this character's hands cannot use it, when the hub says they cannot (ITEMS.md 2,
/// GEAR.md 5.1: the First Person style takes what shoots and nothing else; the other two
/// take anything but a gun). The hub decides; the style picks the sentence.
pub(crate) fn fit(item: &ItemSummary, style: Mode) -> Option<String> {
    if item.fits {
        return None;
    }
    Some(match style {
        Mode::Fps => say(
            W::UiInventoryWearStyle,
            &[
                ("style", style_name(style).into()),
                ("item", (&item_name(item)).into()),
            ],
        ),
        _ => w(W::SaidBuildGunStyleText).to_string(),
    })
}

/// Coin in words (`3 gold 20 silver`), each unit in its colour, for `Ui::coins`.
pub(crate) fn coin_words(silver: i64) -> Vec<(String, [f32; 4])> {
    let silver = silver.max(0);
    let (gold, rest) = (silver / SILVER_PER_GOLD, silver % SILVER_PER_GOLD);
    let mut parts = Vec::new();
    if gold > 0 {
        parts.push((num::coin(gold * SILVER_PER_GOLD), GOLD));
    }
    if rest > 0 || parts.is_empty() {
        parts.push((num::coin(rest), SILVER));
    }
    parts
}

/// The lines of an item's tip, wrapped to `width` characters: its name, its kind, its
/// line, what it does, why it does not fit, what is worn in its place (when `worn`, the
/// inventory, is known) and what it is made of.
pub(crate) fn tip(
    item: &ItemSummary,
    worn: Option<&[ItemSummary]>,
    style: Mode,
    width: usize,
) -> Vec<(String, [f32; 4])> {
    let ink = |ink: ui::Ink| ui::ink_of(ink, ui::Ground::Wood);
    let mut lines = vec![(title(item), ink(ui::Ink::Gold))];
    let mut add = |text: &str, colour: [f32; 4]| {
        for l in ui::wrap(text, width) {
            lines.push((l, colour));
        }
    };
    add(kind(item), ink(ui::Ink::Dim));
    if let Some(line) = line(item) {
        add(line, ink(ui::Ink::Bone));
    }
    for f in facts(item) {
        add(&f, ink(ui::Ink::Bone));
    }
    if let Some(why) = fit(item, style) {
        add(&why, ink(ui::Ink::Bad));
    }
    if let Some(now) = compared(item, worn) {
        add(&now, ink(ui::Ink::Dim));
    }
    if let Some(of) = made_of_words(item) {
        add(&of, ink(ui::Ink::Dim));
    }
    lines
}

/// What is worn in the place this thing would take, for judging it against what one has
/// (PLAN.md 6); `None` for what is not worn anywhere, what is worn already, and while the
/// inventory is not known.
pub(crate) fn compared(item: &ItemSummary, worn: Option<&[ItemSummary]>) -> Option<String> {
    let worn = worn.filter(|_| item.place != PLACE_NONE && !item.worn)?;
    let now = worn
        .iter()
        .find(|w| w.worn && w.place == item.place && w.id != item.id);
    Some(match now {
        Some(now) => {
            let name = item_name(now);
            let does = facts(now);
            match does.first() {
                Some(first) => say(
                    W::UiInventoryYouWear,
                    &[("item", (&name).into()), ("text", first.into())],
                ),
                None => say(W::UiInventoryYouWearPlain, &[("item", (&name).into())]),
            }
        }
        None => w(W::UiGearWearingNothing).to_string(),
    })
}

/// `Made of Tin, Oak`: the materials by their names; `None` for a stack and for a part,
/// which is its material.
pub(crate) fn made_of_words(item: &ItemSummary) -> Option<String> {
    if item.place == PLACE_NONE || item.components.is_empty() {
        return None;
    }
    let names: Vec<String> = item
        .components
        .iter()
        .map(|(_, m)| match find("material", m, "name") {
            Some(name) => name.to_string(),
            None => material(m),
        })
        .collect();
    let list = names.join(", ");
    Some(say(W::UiInventoryMadeOf, &[("list", (&list).into())]))
}
