//! The squad's card (2026-12-25): the three lent at the Dungeon's door, once a character, the
//! first time it comes in with them. By face and name, what each does, and what a newcomer
//! asks: who they are, what they cost, whether they are players, whether they can be lost.

use gm_words::{W, find, w};

use super::{CardAction, height, lead, rule, unarmed};
use crate::id;
use crate::notice::Frame;
use crate::ui::{Canvas, Ink, Key, Rect, Style, Ui};

/// A face and what is kept under its row, in dots: of three, and of the larger squad a war
/// standard leads.
const FACE: (f32, f32) = (40.0, 5.0);
const SMALL_FACE: (f32, f32) = (30.0, 2.0);

/// One of the squad.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Mate {
    pub name: String,
    /// Its role in words (`Healer`).
    pub role: String,
    /// What it does in a fight; empty where the table has no line of it.
    pub line: String,
    pub portrait: Option<String>,
}

impl Mate {
    /// A companion by its preset's key: the table's name and line of it.
    pub(crate) fn of(key: &str, role: &str, portrait: Option<String>) -> Mate {
        let text = |field| find("companion", key, field);
        Mate {
            name: text("name").unwrap_or(key).to_string(),
            role: role.to_string(),
            line: text("line").unwrap_or_default().to_string(),
            portrait,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    pub mates: Vec<Mate>,
}

pub(super) fn draw<C: Canvas>(
    facts: &Facts,
    ui: &mut Ui<'_, C>,
    slot: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let s = ui.scale;
    let high = height(ui, slot, super::WIDE, |ui, r| top(facts, ui, r, f));
    let foot_h = (super::LEAD_H + 8.0) * s;
    let r = super::paper(ui, slot, super::WIDE, high + foot_h);
    top(facts, ui, r, f);
    let mut foot = r;
    let mut foot = foot.cut_bottom(super::LEAD_H * s);
    let go = id!("squad.go");
    let pressed = lead(ui, &go, &mut foot, w(W::SquadcardGo), unarmed(armed));
    if !armed {
        return CardAction::None;
    }
    ui.focus_default(&go);
    if pressed || ui.key(Key::Enter) || ui.key(Key::Escape) {
        return CardAction::Done;
    }
    CardAction::None
}

/// Everything over the foot, from the top of `r`. Returns the height.
fn top<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect, f: &Frame<'_>) -> f32 {
    let s = ui.scale;
    let mut y = r.y + super::head(ui, r, w(W::SquadcardOver), w(W::SquadcardTitle));
    y = rule(ui, r, y);
    let (face, under) = if facts.mates.len() > 3 {
        SMALL_FACE
    } else {
        FACE
    };
    for mate in &facts.mates {
        y += row(mate, face, ui, Rect::new(r.x, y, r.w, 0.0)) + under * s;
    }
    y = rule(ui, r, y - under * s);
    for line in [
        W::SquadcardWho,
        W::SquadcardWaits,
        W::SquadcardMind,
        W::SquadcardFalls,
    ] {
        let at = Rect::new(r.x, y, r.w, 0.0);
        y += super::sentence(ui, Ink::Bone, at, w(line), f);
    }
    y - r.y
}

/// One of them: the face, the name with the role after it, what it does. Returns the height.
fn row<C: Canvas>(mate: &Mate, face: f32, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
    let s = ui.scale;
    let side = face * s;
    ui.portrait(
        Rect::new(r.x, r.y, side, side),
        mate.portrait.as_deref(),
        &mate.name,
    );
    let x = r.x + side + 9.0 * s;
    let (name, small) = (ui.line_of(Style::Head), ui.line_of(Style::Text));
    let wide = ui.text(Style::Head, Ink::Bone, x, r.y, &mate.name);
    ui.text(
        Style::Text,
        Ink::Dim,
        x + wide + 6.0 * s,
        r.y + ((name - small) * 0.5).round(),
        &mate.role,
    );
    let at = Rect::new(x, r.y + name, r.x + r.w - x, 0.0);
    let line = ui.words(Style::Text, Ink::Bone, at, &mate.line);
    (name + line).max(side)
}
