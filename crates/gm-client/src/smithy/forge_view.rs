//! How the forge is drawn (ITEMS.md 6.6): on the left what to make, its slots and what
//! they would make; on the right the parts of the inventory; the money and the buttons.

use super::*;

/// The rows of parts shown at once.
const PART_ROWS: usize = 4;
/// The rows of what to make.
const TEMPLATES: usize = 6;
/// The width of the left side, in dots.
const LEFT: f32 = 330.0;
const GUTTER: f32 = 14.0;

/// One slot of the craft.
pub(super) struct Slot {
    /// What its id ends in: its layer, a gem's with its number.
    pub key: String,
    pub name: String,
    pub thing: Option<SlotThing>,
}

pub(super) struct View {
    /// What can be made: the templates' keys and their rows.
    pub keys: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub slots: Vec<Slot>,
    /// What the slots would make: a first line, the rest, whether it is a refusal.
    pub told: (String, String, bool),
    pub fee: String,
    pub have: String,
    pub count: String,
    pub things: Vec<SlotThing>,
    pub how: &'static str,
    pub said: (String, [f32; 4]),
    /// Why Forge and Clear are off.
    pub make_off: Option<String>,
    pub clear_off: Option<String>,
}

#[derive(Clone)]
pub(super) struct Picks {
    pub template: usize,
    pub part: Option<i64>,
}

/// What a person did on the page.
#[derive(Default)]
pub(super) struct Did {
    pub make: bool,
    pub clear: bool,
    /// A part of the grid clicked.
    pub clicked: Option<i64>,
    /// A part let go on a slot: which slot, which part.
    pub dropped: Option<(usize, i64)>,
    /// A part let go on the grid, out of a slot.
    pub taken_out: Option<i64>,
}

/// The page's width.
pub(super) fn wide<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    (LEFT + GUTTER) * ui.scale + grid_wide(ui)
}

/// The slots in a row, each with its name under it: what was let go on one of them.
fn slots<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    slots: &[Slot],
    tip: &dyn Fn(&SlotThing) -> ui::TipLines,
) -> Option<(usize, i64)> {
    let side = ui.slot_side();
    let mut dropped = None;
    let cells = Row::new(r, 4.0 * ui.scale).split(slots.len().max(4));
    for (i, (slot, at)) in slots.iter().zip(cells).enumerate() {
        let cell = Rect::new(at.x, at.y, side, side);
        let id = Id::of("forge.slot", &slot.key);
        // The ghost of an empty slot is its layer's ("gem_2" is a gem's).
        let ghost = slot.key.split('_').next().unwrap_or(&slot.key);
        let named = (slot.name.as_str(), ghost);
        let let_go = ui.drop_slot_ghost(id, cell, named, slot.thing.as_ref(), tip);
        if let Some((_, id)) = let_go {
            dropped = Some((i, id));
        }
        // Under the slot: what is in it by its name, or what goes there (the empty box
        // holds a picture of it, not the word cut to the box).
        let y = at.y + side + 2.0 * ui.scale;
        match &slot.thing {
            Some(thing) => ui.text(Style::Small, Ink::Dim, at.x, y, &thing.name),
            None => ui.text(Style::Small, Ink::Off, at.x, y, &slot.name),
        };
    }
    dropped
}

/// The page into `r`: what was done.
pub(super) fn draw<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    v: &View,
    p: &mut Picks,
    tip: &dyn Fn(&SlotThing) -> ui::TipLines,
) -> Did {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (line, h, side) = (ui.line(), ui.button_height(), ui.slot_side());
    let mut did = Did::default();
    let list_h = ui.list_height(TEMPLATES);
    let slots_h = side + ui.line_of(Style::Small) + 2.0 * s;
    let told_h = 5.0 * line;
    let mut col = Column::new(r, gap);
    let mut cols = Row::new(
        col.take(line + list_h + slots_h + told_h + 3.0 * gap),
        GUTTER * s,
    );

    let mut left = Column::new(cols.take(LEFT * s), gap);
    heading(ui, left.take(line), w(W::UiForgeWhat));
    let place = left.take(list_h);
    ui.row_keys(v.keys.iter().map(String::as_str));
    let columns = [0.0, 0.62];
    ui.list(
        id!("forge.template"),
        place,
        &columns,
        &v.rows,
        &mut p.template,
    );
    did.dropped = slots(ui, left.take(slots_h), &v.slots, tip);
    let told = left.take(told_h);
    let (first, rest, refused) = &v.told;
    let mut y = told.y;
    if !first.is_empty() {
        y += ui.paragraph(Rect { h: line, ..told }, ui::TEXT, first);
    }
    if !rest.is_empty() {
        let room = Rect::new(told.x, y, told.w, told.y + told.h - y);
        let colour = if *refused { ui::WARN } else { ui::FAINT };
        ui.paragraph(room, colour, rest);
    }

    let mut right = Column::new(cols.rest(), gap);
    heading(ui, right.take(line), w(W::UiForgeYours));
    let place = right.take(PART_ROWS as f32 * (side + 2.0 * s));
    let before = p.part;
    let event = ui.grid(
        id!("forge.part"),
        place,
        "parts",
        COLS,
        COLS * PART_ROWS,
        &v.things,
        &mut p.part,
        0.0,
        tip,
    );
    // (A click on the part that is picked already, one that did not go in, tries again.)
    if event != ListEvent::None && p.part != before {
        did.clicked = p.part;
    }
    if let Some((from, id)) = ui.dropped("parts")
        && from != "parts"
    {
        did.taken_out = Some(id);
    }
    let at = right.take(line);
    ui.label(at.x, at.y, at.w, ui::TEXT, &v.count);
    ui.paragraph(right.take(3.0 * line), ui::FAINT, v.how);

    let said = col.take(line);
    if !v.said.0.is_empty() {
        ui.label(said.x, said.y, said.w, v.said.1, &v.said.0);
    }
    let mut row = Row::new(col.take(h), gap);
    let wide = 92.0 * s;
    let (make, clear) = (row.take_right(wide), row.take_right(wide));
    let money = row.rest();
    let y = money.y + ((h - ui.ascent()) * 0.5).round();
    let mut parts = vec![(v.fee.clone(), ui::FOCUS), (v.have.clone(), ui::TEXT)];
    parts.retain(|(text, _)| !text.is_empty());
    if parts.len() > 1 {
        parts.insert(1, (w(W::RulesJoin).trim().to_string(), ui::FAINT));
    }
    ui.spans(money.x, y, &parts);
    let words = w(W::UiForgeClear);
    did.clear = ui.button_or(id!("forge.clear"), clear, words, v.clear_off.as_deref());
    let words = w(W::UiForgeForge);
    did.make = ui.button_or(id!("forge.make"), make, words, v.make_off.as_deref());
    did
}
