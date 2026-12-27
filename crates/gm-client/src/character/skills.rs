//! The skills' tab (mockup 12): every cell of the bar in its order, with the key that
//! does it in the control style played, what kind of thing it is and when it is back; a
//! cell not earned yet with the stage that opens it; and the picked one in the table's
//! words and the content's numbers (`describe::rules_line`). The cells are the HUD's own
//! reading of the bar: this tab lists them, it works nothing out.

use gm_core::build::AbilityDef;
use gm_words::{W, find, num, say, w};

use super::window::{MyCharacter, SheetView};
use crate::describe;
use crate::id;
use crate::ui::{Canvas, Column, Ground, IconState, Id, Ink, Rect, Style, Ui};

/// One cell of the bar, as the tab lists it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkillCell {
    /// The cap of the key that does it; empty where none does (fingers).
    pub cap: &'static str,
    /// `attack`, `second`, `guard`, `skill`, `spell`, `signature` or `item`: the cell's
    /// name in the table, and the glyph that stands in for a missing picture.
    pub kind: &'static str,
    /// The ability's key in the pack (an item's cell: its template); empty for a cell
    /// whose ability is not known yet (the signature before the Rite).
    pub key: String,
    pub name: String,
    pub icon: Option<String>,
    /// Not earned yet, and the stage whose pass opens it (its key), when one does.
    pub locked: bool,
    pub earned_at: Option<String>,
    /// An item's cell: how many are carried.
    pub count: Option<u32>,
}

/// A row of the list, in dots.
const ROW: f32 = 31.0;
/// The list's part of the tab's width.
const LIST: f32 = 0.54;

/// The cell's own name (`Second move`) and where what is in it comes from, as the table
/// has them (`cell.<slot>`).
fn cell_words(kind: &str) -> (&'static str, &'static str) {
    let slot = match kind {
        "attack" => "primary",
        "second" => "secondary",
        "skill" => "body",
        "spell" => "weapon",
        other => other,
    };
    (
        find("cell", slot, "name").unwrap_or(""),
        find("cell", slot, "source").unwrap_or(""),
    )
}

/// A stage as a sentence names it (`the Yard`, `the Rite`).
pub(super) fn stage_the(key: &str) -> &'static str {
    if key == gm_net::control::RITE {
        return w(W::BindingTheAct);
    }
    find("place", key, "the")
        .or_else(|| find("stage", key, "name"))
        .unwrap_or("")
}

/// A cell in a few words, for another tab: its own name, and where it is earned when it
/// is not yet.
pub(super) fn cell_said(cell: &SkillCell) -> String {
    let (own, _) = cell_words(cell.kind);
    if !cell.locked {
        return own.to_string();
    }
    let lock = match &cell.earned_at {
        Some(stage) => say(W::CellstateLockedAt, &[("stage", stage_the(stage).into())]),
        None => w(W::CellstateLocked).to_string(),
    };
    format!("{own}{}{lock}", w(W::RulesJoin))
}

impl SkillCell {
    fn def<'p>(&self, v: &'p SheetView<'_>) -> Option<&'p AbilityDef> {
        if self.kind == "item" {
            return None;
        }
        v.described.0.abilities.iter().find(|d| d.key == self.key)
    }

    /// When it is back, or where it is earned: the right end of its row.
    fn right(&self, v: &SheetView<'_>) -> String {
        if self.locked {
            return match &self.earned_at {
                Some(stage) => say(W::CellstateLockedAt, &[("stage", stage_the(stage).into())]),
                None => w(W::CellstateLocked).to_string(),
            };
        }
        if let Some(n) = self.count {
            return num::times(n);
        }
        // When it is back, with its word (`Cooldown 0.7 s`): no bare number.
        self.def(v)
            .and_then(|def| describe::cooldown(def, v.described.1))
            .map(|secs| say(W::SkillwordCooldown, &[("secs", secs.as_str().into())]))
            .unwrap_or_default()
    }
}

impl MyCharacter {
    pub(super) fn skills<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, inner: Rect, v: &SheetView<'_>) {
        let s = ui.scale;
        let mut area = inner;
        let mut list = area.cut_left((inner.w * LIST).floor());
        area.cut_left(12.0 * s);
        let head = list.cut_top(ui.line_of(Style::Text) + 4.0 * s);
        ui.text(Style::Text, Ink::Gold, head.x, head.y, w(W::UiSkillsOnBar));
        let style = super::window::style_name(v.hands.style);
        let keys = say(W::UiSkillsKeysOf, &[("style", style.into())]);
        if v.cells.iter().any(|c| !c.cap.is_empty()) {
            let x = head.x + head.w - ui.measure(Style::Small, &keys);
            ui.text(Style::Small, Ink::Dim, x, head.y + 2.0 * s, &keys);
        }
        if self.skill >= v.cells.len() {
            self.skill = 0;
        }
        let id = id!("sheet.skill");
        let (rows, _) = ui.rows(&id, list, v.cells.len(), ROW * s, &mut self.skill);
        for (i, at) in rows {
            // (Its key picks a row here: the blow itself is the game's, not a window's.)
            if row(ui, &Id::n(&id, i), at, &v.cells[i], v) {
                self.skill = i;
            }
        }
        if let Some(cell) = v.cells.get(self.skill) {
            detail(ui, area, cell, v);
        }
    }
}

/// A cell's row: the key's cap, the picture, the name over the cell's own name, and at
/// the right when it is back or where it is earned. Whether its key was pressed.
fn row<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: &Id,
    at: Rect,
    cell: &SkillCell,
    v: &SheetView<'_>,
) -> bool {
    let s = ui.scale;
    let mid = |h: f32| at.y + ((at.h - h) * 0.5).round();
    let cap_x = at.x + 4.0 * s + ((30.0 * s - ui.cap_width(cell.cap)) * 0.5).round();
    let (_, pressed) = ui.keycap_on(id, cap_x, mid(16.0 * s), cell.cap);
    let side = 24.0 * s;
    let state = match cell.locked {
        true => IconState::Locked,
        false => IconState::Ready,
    };
    // The caps' column, where hands with keys look at it.
    let caps = if v.cells.iter().any(|c| !c.cap.is_empty()) {
        40.0
    } else {
        8.0
    };
    let picture = Rect::new(at.x + caps * s, mid(side), side, side);
    ui.icon(picture, cell.icon.as_deref(), cell.kind, state);
    let ink = if cell.locked { Ink::Off } else { Ink::Bone };
    let x = picture.x + side + 7.0 * s;
    let (text, small) = (ui.line_of(Style::Text), ui.line_of(Style::Small));
    let (own, _) = cell_words(cell.kind);
    let under = if cell.locked { Ink::Off } else { Ink::Dim };
    if cell.name == own {
        // A cell whose ability is not known yet (the signature before the Rite) has
        // its own name and nothing to say twice.
        ui.text(Style::Text, ink, x, mid(text), &cell.name);
    } else {
        let top = mid(text + small);
        ui.text(Style::Text, ink, x, top, &cell.name);
        ui.text(Style::Small, under, x, top + text, own);
    }
    let right = cell.right(v);
    if !right.is_empty() {
        let rx = at.x + at.w - 6.0 * s - ui.measure(Style::Small, &right);
        ui.text(Style::Small, under, rx, mid(small), &right);
    }
    pressed
}

/// The picked cell: its picture and name, where it comes from, what it does in the
/// table's sentence and the content's numbers, its key, and where it is earned.
fn detail<C: Canvas>(ui: &mut Ui<'_, C>, area: Rect, cell: &SkillCell, v: &SheetView<'_>) {
    let s = ui.scale;
    let mut col = Column::new(area, 0.0);
    let (own, source) = cell_words(cell.kind);
    let side = 48.0 * s;
    // As high as the picture, or as the words beside it where they need more (a finger's
    // small print is larger).
    let x = area.x + side + 9.0 * s;
    let room = area.x + area.w - x;
    let from = crate::ui::wrap_measured(source, room, |t| ui.measure(Style::Small, t)).len();
    let beside = 2.0 * s + ui.line_of(Style::Head) + (1 + from) as f32 * ui.line_of(Style::Small);
    let top = col.take(side.max(beside) + 6.0 * s);
    let state = match cell.locked {
        true => IconState::Locked,
        false => IconState::Ready,
    };
    ui.icon(
        Rect::new(top.x, top.y, side, side),
        cell.icon.as_deref(),
        cell.kind,
        state,
    );
    ui.text(Style::Head, Ink::Bone, x, top.y + 2.0 * s, &cell.name);
    let y = top.y + 2.0 * s + ui.line_of(Style::Head);
    ui.text(Style::Small, Ink::Gold, x, y, own);
    let under = Rect::new(x, y + ui.line_of(Style::Small), room, 0.0);
    ui.words(Style::Small, Ink::Dim, under, source);
    let words = |ui: &mut Ui<'_, C>, col: &mut Column, style, ink, text: &str| {
        if text.is_empty() {
            return;
        }
        let rest = col.rest();
        let used = ui.words(style, ink, Rect::new(rest.x, rest.y, rest.w, 0.0), text);
        col.take(used + 4.0 * s);
    };
    let def = cell.def(v);
    let line = match (cell.kind, def) {
        ("item", _) => find("item", &cell.key, "line").unwrap_or(""),
        (_, Some(def)) => find("ability", &def.key, "line").unwrap_or(""),
        ("signature", None) => w(W::UiSkillsNoSignature),
        _ => "",
    };
    words(ui, &mut col, Style::Text, Ink::Bone, line);
    if let Some(def) = def {
        let rules = describe::rules_line(def, v.described.1);
        words(ui, &mut col, Style::Small, Ink::Dim, &rules);
    }
    if cell.kind == "item" {
        words(ui, &mut col, Style::Small, Ink::Dim, w(W::UiSkillsItem));
    }
    if !cell.cap.is_empty() {
        ui.rule(col.take(5.0 * s));
        let at = col.take(20.0 * s);
        let label = w(W::UiSkillsItsKey);
        let lw = ui.text(Style::Text, Ink::Dim, at.x, at.y + 2.0 * s, label);
        ui.keycap_told(at.x + lw + 6.0 * s, at.y + s, cell.cap);
    }
    if cell.locked {
        let said = match &cell.earned_at {
            Some(stage) => say(W::UiSkillsLocked, &[("stage", stage_the(stage).into())]),
            None => w(W::CellstateLocked).to_string(),
        };
        let rest = col.rest();
        let lines =
            crate::ui::wrap_measured(&said, rest.w - 16.0 * s, |t| ui.measure(Style::Text, t));
        let high = lines.len().max(1) as f32 * ui.line_of(Style::Text) + 10.0 * s;
        let inner = ui.paper(Rect::new(rest.x, rest.y + 2.0 * s, rest.w, high));
        ui.words(
            Style::Text,
            Ink::Bone,
            Rect::new(inner.x + 2.0 * s, inner.y, inner.w - 4.0 * s, 0.0),
            &said,
        );
        ui.set_ground(Ground::Wood);
    }
}
