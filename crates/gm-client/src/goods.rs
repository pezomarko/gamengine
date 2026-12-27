//! What the inventory, the people's screens and the smith's say of things and of refusals.
//! What a thing is and does is the hub's to say, in the words table's sentences
//! (`ItemSummary::what` and `does`, gm-content `item_words`), and is shown as it comes; its
//! name and its line are the table's by key. A refusal is the server's own sentence; what
//! the hub answers in a code is worded here.

use gm_core::vocab::Mode;
use gm_hub_proto::protocol::{
    HubError, ItemSummary, PLACE_ARMOUR, PLACE_HEAD, PLACE_LEGS, PLACE_NONE, PLACE_OFF,
    PLACE_WEAPON,
};
use gm_model::manifest::Manifest;
use gm_words::{Arg, W, find, num, say, w};

use crate::bag::{ItemLooks, key};
use crate::hub::RpcError;
use crate::ui::{self, Canvas, Rect, SlotThing, TipLines, Ui};

/// How many characters a tip's line is wrapped to.
const TIP_WIDE: usize = 44;

// ---------- a window as large as what is in it ----------

/// A page as tall as nothing on a screen is: what a dry run draws into, to find how tall
/// the content comes out.
pub fn endless(width: f32) -> Rect {
    Rect::new(0.0, 0.0, width, 1.0e5)
}

/// The rectangle of a window (`Ui::window`) whose inside is `size`, in the middle of the
/// frame: what the window keeps for its frame and its bar is asked of the window itself.
pub fn around<C: Canvas>(ui: &Ui<'_, C>, size: (f32, f32)) -> Rect {
    ui.window_rect((size.0.ceil(), size.1.ceil()))
}

// ---------- a thing ----------

/// A part of a craft: worn nowhere, and no stack.
fn is_part(item: &ItemSummary) -> bool {
    item.place == PLACE_NONE && item.cap == 0
}

/// A material by its name (`core/iron` is `Iron`).
pub fn material_name(material: &str) -> String {
    match find("material", material, "name") {
        Some(name) => name.to_string(),
        None => gm_words::capital(&crate::bag::material(material)),
    }
}

/// A layer of a craft by its name (`catalyst` is `Element Stone`), and by its plural.
pub fn layer_name(layer: &str) -> &str {
    find("layer", layer, "name").unwrap_or(layer)
}

pub fn layer_plural(layer: &str) -> &str {
    find("layer", layer, "plural").unwrap_or(layer)
}

/// What a thing is called: its template's name in the table, a part's material's.
pub fn item_name(item: &ItemSummary) -> String {
    match item.components.first() {
        Some((_, m)) if is_part(item) => material_name(m),
        _ => crate::words::item_name(&item.template),
    }
}

/// The name with how many there are of a stack: `Bandage ×3`.
pub fn title(item: &ItemSummary) -> String {
    match item.cap {
        0 => item_name(item),
        _ => format!("{} {}", item_name(item), num::times(item.quantity)),
    }
}

/// The kind of thing it is: `Weapon`, `Armour`, `Supplies`; for a part its layer.
pub fn kind(item: &ItemSummary) -> &str {
    &item.what
}

/// The table's sentence about it.
pub fn line(item: &ItemSummary) -> Option<&'static str> {
    match item.components.first() {
        Some((_, m)) if is_part(item) => find("material", m, "line"),
        _ => find("item", &item.template, "line"),
    }
}

/// Everything a thing does in numbers, the strongest first, then how good it is.
pub fn facts(item: &ItemSummary) -> &[String] {
    &item.does
}

/// How many of a stack are carried, of the most one may carry: `3 of 5 carried`.
pub fn carried(item: &ItemSummary) -> Option<String> {
    (item.cap > 0).then(|| {
        let args = [
            ("n", Arg::Int(item.quantity as i64)),
            ("max", Arg::Int(item.cap as i64)),
        ];
        say(W::ItemfactCount, &args)
    })
}

/// A place of the body by its name (`Main hand`).
pub fn slot_name(place: u8) -> &'static str {
    w(match place {
        PLACE_WEAPON => W::SlotWeapon,
        PLACE_OFF => W::SlotOff,
        PLACE_ARMOUR => W::SlotArmour,
        PLACE_HEAD => W::SlotHead,
        PLACE_LEGS => W::SlotLegs,
        _ => W::SlotAccessory,
    })
}

/// An ability's picture: its own where the bundle has one, else the picture of the weapon
/// whose blow it is (a warhammer's blow is the warhammer), before the glyph of its kind.
pub fn ability_picture<'m>(manifest: &'m Manifest, ability: &str) -> Option<&'m str> {
    let entry = manifest.ability(ability)?;
    entry.icon.as_deref().or_else(|| {
        let prop = entry.prop.as_ref()?;
        let weapon = |t: &&gm_model::manifest::TemplateEntry| t.model.as_ref() == Some(prop);
        manifest.templates.iter().find(weapon)?.icon.as_deref()
    })
}

/// Why a character of this control style cannot use a thing, when the hub says its hands
/// cannot (ITEMS.md 2, GEAR.md 5.1: the First Person style takes what shoots and nothing
/// else; the other two take anything but a gun). The hub decides; the style picks the
/// sentence.
pub fn fit(item: &ItemSummary, style: Mode) -> Option<String> {
    if item.fits {
        return None;
    }
    Some(no_use(&item_name(item), style))
}

/// The sentence of it: what the hands of this control style have no use for, by its name
/// (the inventory's, and the practice ground's rack).
pub fn no_use(name: &str, style: Mode) -> String {
    match style {
        Mode::Fps => say(
            W::UiInventoryWearStyle,
            &[("style", w(W::StyleFpsName).into()), ("item", name.into())],
        ),
        Mode::Action | Mode::Rpg => w(W::SaidBuildGunStyleText).to_string(),
    }
}

/// What is worn in the place a thing would take, for judging it against what one has
/// (PLAN.md 6); `None` for what is worn nowhere, what is worn already, and while what is
/// worn (`worn`, the inventory) is not known.
pub fn compared(item: &ItemSummary, worn: Option<&[ItemSummary]>) -> Option<String> {
    let worn = worn.filter(|_| item.place != PLACE_NONE && !item.worn)?;
    let now = worn
        .iter()
        .find(|w| w.worn && w.place == item.place && w.id != item.id);
    Some(match now {
        Some(now) => {
            let name = item_name(now);
            match facts(now).first() {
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

/// What a script reads on a cell: the name, the first thing it does, and what is to be
/// said of it here.
fn said(item: &ItemSummary, note: &str) -> String {
    let first = facts(item).first().map_or(kind(item), String::as_str);
    let mut out = format!("{}  {first}", title(item));
    if !note.is_empty() {
        out.push_str("  ");
        out.push_str(note);
    }
    out
}

/// The thing a grid shows for an item; `note` is what is to be said of it here (`New`).
pub fn thing(looks: &ItemLooks<'_>, item: &ItemSummary, note: &str) -> SlotThing {
    SlotThing {
        id: item.id,
        key: key(item),
        name: item_name(item),
        said: said(item, note),
        // (A stack is worn nowhere and made of nothing: its picture is its template's.)
        icon: looks.icon(item).or_else(|| {
            let template = looks.manifest?.template(&item.template);
            template?.icon.clone()
        }),
        count: (item.cap > 0).then_some(item.quantity),
        ..Default::default()
    }
}

/// The lines of a thing's tip: its name, what kind it is, its line, what it does, what it
/// is made of.
pub fn tip(item: &ItemSummary) -> TipLines {
    let mut lines = vec![(title(item), ui::FOCUS)];
    let mut add = |text: &str, colour| {
        for l in ui::wrap(text, TIP_WIDE) {
            lines.push((l, colour));
        }
    };
    add(kind(item), ui::FAINT);
    if let Some(line) = line(item) {
        add(line, ui::TEXT);
    }
    for fact in facts(item) {
        add(fact, ui::TEXT);
    }
    if !is_part(item) && !item.components.is_empty() {
        let of: Vec<String> = item
            .components
            .iter()
            .map(|(_, m)| material_name(m))
            .collect();
        let list = of.join(", ");
        add(
            &say(W::ItemfactMadeOf, &[("list", (&list).into())]),
            ui::FAINT,
        );
    }
    lines
}

/// A thing's tip for the character who looks: `tip`, then why its hands cannot use it
/// and what it wears in that place now.
pub fn tip_for(item: &ItemSummary, worn: Option<&[ItemSummary]>, style: Mode) -> TipLines {
    let mut lines = tip(item);
    let more = [
        (fit(item, style), ui::WARN),
        (compared(item, worn), ui::FAINT),
    ];
    for (text, colour) in more {
        for l in text.iter().flat_map(|t| ui::wrap(t, TIP_WIDE)) {
            lines.push((l, colour));
        }
    }
    lines
}

// ---------- what a server said ----------

/// A refusal of the hub's in the table's words: its own sentence where it sent one, else
/// the sentence for its code. (A screen that knows more of what was asked, whose room was
/// short or what was no longer there, says its own before it asks this.)
pub fn refusal(e: &RpcError) -> String {
    w(match e {
        RpcError::Refused(HubError::Invalid(why)) => return why.clone(),
        RpcError::Refused(HubError::Cooldown) => W::SaidTradeTooSoonText,
        RpcError::Refused(HubError::Insufficient) => W::SaidNoCoinPlainText,
        RpcError::Refused(HubError::Full) => W::SaidBagFullText,
        RpcError::Refused(HubError::Busy | HubError::Taken) => W::SaidTryAgainText,
        RpcError::Refused(HubError::Bound) => W::SaidBuildBoundText,
        RpcError::Refused(HubError::NotFound) => W::SaidNotPossibleText,
        RpcError::Refused(HubError::Unauthorized) => W::SaidTradeNotYoursText,
        RpcError::Refused(_) => W::SaidServerTroubleText,
        RpcError::Version(hub) => crate::front::another_build(*hub),
        RpcError::Other(_) => W::SaidNoAnswerText,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_words::lint;

    /// A refusal in a code has a sentence, and the hub's own is said as it came.
    #[test]
    fn every_refusal_of_the_hub_is_a_sentence_of_the_table() {
        let lists = lint::shipped();
        for e in [
            HubError::Credentials,
            HubError::Taken,
            HubError::NotFound,
            HubError::Busy,
            HubError::Unauthorized,
            HubError::Internal,
            HubError::Insufficient,
            HubError::Full,
            HubError::Cooldown,
            HubError::Gone,
            HubError::Locked("warden or rite".into()),
            HubError::Bound,
        ] {
            let said = refusal(&RpcError::Refused(e.clone()));
            assert!(said.ends_with('.'), "{e:?}: {said:?}");
            assert!(lint::drawn(&said, &lists).is_empty(), "{e:?}: {said:?}");
        }
        let own = w(W::SaidPriceChangedText);
        let refused = RpcError::Refused(HubError::Invalid(own.into()));
        assert_eq!(refusal(&refused), own);
    }
}
