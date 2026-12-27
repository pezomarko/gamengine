//! The gear's tab (mockup 11): the body from the front in a well with its six places at
//! its sides, what is worn in each, what the weapon in hand brings with its locks, and
//! the ways to change it: a drag from the inventory onto a place, Take off, and the
//! inventory's own window beside this one. What is carried and worn is the hub's word,
//! kept by the inventory (`bag`), which also asks for every change: this tab shows and
//! hands on.

use gm_hub_proto::protocol::{
    ItemSummary, PLACE_ACCESSORY, PLACE_ARMOUR, PLACE_HEAD, PLACE_LEGS, PLACE_OFF, PLACE_WEAPON,
};
use gm_words::{W, say, w};

use super::skills::SkillCell;
use super::window::{Dropped, GearEvents, MyCharacter, SheetView};
use crate::bag::place_name;
use crate::goods::{self, slot_name};
use crate::id;
use crate::keys::Action;
use crate::ui::{Canvas, Column, IconState, Id, Ink, Rect, Row, SlotThing, Style, Ui};

/// The places down the body's left and right in the well (head, chest, legs; the hands
/// and the accessory), and all six in the order the list names them.
const LEFT: [u8; 3] = [PLACE_HEAD, PLACE_ARMOUR, PLACE_LEGS];
const RIGHT: [u8; 3] = [PLACE_WEAPON, PLACE_OFF, PLACE_ACCESSORY];
const LISTED: [u8; 6] = [
    PLACE_WEAPON,
    PLACE_OFF,
    PLACE_HEAD,
    PLACE_ARMOUR,
    PLACE_LEGS,
    PLACE_ACCESSORY,
];
/// The well's width, and a row of the list, in dots.
const WELL: f32 = 262.0;
const ROW: f32 = 18.0;

fn worn_in(items: &[ItemSummary], code: u8) -> Option<&ItemSummary> {
    items.iter().find(|i| i.worn && i.worn_in == code)
}

impl MyCharacter {
    /// The tab beside the inventory in a frame with no room for both whole: the well alone,
    /// where a drag lands. What is worn, what it does and the ways to change it are the
    /// inventory's own there.
    pub(super) fn gear_places<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        inner: Rect,
        v: &SheetView<'_>,
    ) -> GearEvents {
        let items = v.gear.items.unwrap_or(&[]);
        let of_the_grid = v.gear.picked.and_then(|id| {
            let worn = |code: &u8| worn_in(items, *code).is_some_and(|i| i.id == id);
            LISTED.into_iter().find(worn)
        });
        let (pressed, dropped_on) = places(ui, inner, items, v, of_the_grid);
        GearEvents {
            dropped_on,
            picked: pressed
                .and_then(|code| worn_in(items, code))
                .map(|item| item.id),
            shown: true,
            ..GearEvents::default()
        }
    }

    pub(super) fn gear<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        inner: Rect,
        v: &SheetView<'_>,
    ) -> GearEvents {
        let s = ui.scale;
        let items = v.gear.items.unwrap_or(&[]);
        let mut area = inner;
        let well = area.cut_left(WELL * s);
        area.cut_left(12.0 * s);
        if self.place >= LISTED.len() {
            self.place = 0;
        }
        let (pressed, dropped_on) = places(ui, well, items, v, Some(LISTED[self.place]));
        if let Some(code) = pressed {
            self.place = LISTED.iter().position(|c| *c == code).unwrap_or(0);
            ui.focus(&id!("sheet.worn"));
        }
        let mut events = GearEvents {
            dropped_on,
            shown: true,
            ..GearEvents::default()
        };
        let mut col = Column::new(area, 0.0);
        let head = col.take(ui.line_of(Style::Text) + 3.0 * s);
        ui.text(Style::Text, Ink::Gold, head.x, head.y, w(W::UiGearWorn));
        let list = col.take(LISTED.len() as f32 * ROW * s);
        let (rows, _) = ui.rows(
            &id!("sheet.worn"),
            list,
            LISTED.len(),
            ROW * s,
            &mut self.place,
        );
        for (i, at) in rows {
            listed(ui, at, LISTED[i], worn_in(items, LISTED[i]));
        }
        col.take(4.0 * s);
        ui.rule(col.take(5.0 * s));
        let buttons = col.take_bottom(ui.button_height());
        let said = col.take_bottom(2.0 * ui.line_of(Style::Small) + 6.0 * s);
        let code = LISTED[self.place];
        let picked = worn_in(items, code);
        detail(ui, col.rest(), code, picked, v);
        notice(ui, said, v);
        let off = match (picked, v.gear.held) {
            (None, _) => Some(w(W::UiGearWearingNothing)),
            (Some(item), None) if v.gear.busy.iter().any(|(id, _)| *id == item.id) => {
                Some(w(W::UiInventoryWhyWait))
            }
            (Some(_), held) => held,
        };
        let mut row = Row::new(buttons, 6.0 * s);
        let words = w(W::UiGearTakeOff);
        let at = row.take(ui.measure(Style::Text, words) + 20.0 * s);
        if ui.button_or(id!("sheet.take_off"), at, words, off) {
            events.take_off = picked.map(|i| i.id);
        }
        if v.gear.inventory {
            events.want_inventory = inventory_button(ui, &mut row, v);
        }
        events
    }
}

/// The inventory's button with its key inside (the kit's): shows or hides its window
/// beside this one.
fn inventory_button<C: Canvas>(ui: &mut Ui<'_, C>, row: &mut Row, v: &SheetView<'_>) -> bool {
    let s = ui.scale;
    let words = w(W::UiInventoryTitle);
    let cap = crate::keys::cap(Action::OpenBag, v.hands.style, v.hands.platform);
    let cap_w = match cap.is_empty() {
        true => 0.0,
        false => ui.cap_width(cap) + 6.0 * s,
    };
    let r = row.take_right(ui.measure(Style::Text, words) + 20.0 * s + cap_w);
    ui.button_key(&id!("sheet.inventory"), r, words, cap, None)
}

/// The well: the body in the open between two columns of places, each a slot that takes
/// a drop and lets what is in it be dragged away, with its name under it; the picked one
/// (`on`) is lit, and with a two-hander the off hand's that shows it too: a press on that one
/// is a press on the main hand's. Returns the place pressed and what was dropped on each.
fn places<C: Canvas>(
    ui: &mut Ui<'_, C>,
    well: Rect,
    items: &[ItemSummary],
    v: &SheetView<'_>,
    on: Option<u8>,
) -> (Option<u8>, Dropped) {
    let s = ui.scale;
    let inner = ui.inset(well);
    let side = ui.slot_side();
    let label = ui.line_of(Style::Small);
    // Each column is as wide as the widest of its places' names.
    let wide = |codes: [u8; 3], ui: &Ui<'_, C>| {
        codes
            .iter()
            .map(|c| ui.measure(Style::Small, slot_name(*c)))
            .fold(side, f32::max)
    };
    let (left_w, right_w) = (wide(LEFT, ui), wide(RIGHT, ui));
    let body = Rect::new(
        inner.x + left_w + 4.0 * s,
        inner.y,
        (inner.w - left_w - right_w - 8.0 * s).max(0.0),
        inner.h,
    );
    if body.w >= 20.0 * s {
        ui.paperdoll_open(body);
    }
    let style = v.hands.style;
    let tips = |t: &SlotThing| {
        items
            .iter()
            .find(|i| i.id == t.id)
            .map(|i| goods::tip_for(i, Some(items), style))
            .unwrap_or_default()
    };
    let weapon = worn_in(items, PLACE_WEAPON);
    let two = weapon.is_some_and(|i| i.both_hands);
    let pitch = ((inner.h - side - 2.0 * label) / 2.0).floor();
    let (mut pressed, mut dropped) = (None, Vec::new());
    let columns = [
        (inner.x, left_w, LEFT),
        (inner.x + inner.w - right_w, right_w, RIGHT),
    ];
    for (x, col_w, codes) in columns {
        for (row, code) in codes.into_iter().enumerate() {
            let r = Rect::new(
                (x + (col_w - side) * 0.5).round(),
                inner.y + row as f32 * pitch,
                side,
                side,
            );
            // Under a two-hander the off hand shows it dim (GEAR.md 3).
            let ghost = code == PLACE_OFF && two && worn_in(items, PLACE_OFF).is_none();
            let thing = match (worn_in(items, code), ghost) {
                (Some(i), _) => Some(v.gear.looks.slot(i)),
                (None, true) => weapon.map(|i| SlotThing {
                    off: true,
                    mark: None,
                    ..v.gear.looks.slot(i)
                }),
                (None, false) => None,
            };
            // What is on its way into the place is shown in it before the zone has
            // answered, and said to be on its way; so is what is on its way out of it.
            let coming = v
                .gear
                .coming
                .iter()
                .find(|(place, _)| *place == code)
                .and_then(|(_, id)| items.iter().find(|i| i.id == *id));
            let thing = coming.map(|i| v.gear.looks.slot(i)).or(thing);
            let of = match (ghost, coming) {
                (true, None) => PLACE_WEAPON,
                _ => code,
            };
            let moving = coming.or(worn_in(items, code)).and_then(|i| {
                let busy = v.gear.busy.iter().find(|(id, _)| *id == i.id);
                busy.map(|(_, words)| *words)
            });
            let id = Id::of("sheet.place", place_name(code));
            let (press, got) = ui.pick_slot(
                id,
                r,
                place_name(code),
                thing.as_ref(),
                on == Some(code) || on == Some(of),
                &tips,
            );
            if press {
                pressed = Some(of);
            }
            dropped.push((code, got));
            let name = match (moving, ghost) {
                (Some(words), _) => words,
                (None, true) => w(W::UiGearBothHands),
                (None, false) => slot_name(code),
            };
            let nx = (x + (col_w - ui.measure(Style::Small, name)) * 0.5).round();
            ui.text(Style::Small, Ink::Dim, nx, r.y + side + s, name);
        }
    }
    (pressed, dropped)
}

/// A place's row in the list: its name, and what is worn there.
fn listed<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, code: u8, item: Option<&ItemSummary>) {
    let s = ui.scale;
    let y = at.y + ((at.h - ui.line_of(Style::Small)) * 0.5).round();
    ui.text(Style::Small, Ink::Dim, at.x + 5.0 * s, y, slot_name(code));
    let x = at.x + 76.0 * s;
    let y = at.y + ((at.h - ui.line_of(Style::Text)) * 0.5).round();
    match item {
        Some(item) => ui.text(Style::Text, Ink::Bone, x, y, &goods::title(item)),
        None => ui.text(Style::Text, Ink::Off, x, y, w(W::UiGearNothing)),
    };
}

/// What is worn in the picked place: its name, the table's line about it and what it
/// does in numbers; for a hand, what it brings to the bar, each with its lock.
fn detail<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    code: u8,
    item: Option<&ItemSummary>,
    v: &SheetView<'_>,
) {
    let s = ui.scale;
    let mut col = Column::new(area, 0.0);
    let kinds: &[&str] = match code {
        PLACE_WEAPON => &["attack", "second", "spell"],
        PLACE_OFF => &["guard"],
        _ => &[],
    };
    let title = match (item, code) {
        (Some(item), _) => goods::title(item),
        (None, PLACE_WEAPON) => w(W::UiSkillsEmptyHand).to_string(),
        (None, _) => w(W::UiGearWearingNothing).to_string(),
    };
    let head = col.take(ui.line_of(Style::Head) + 2.0 * s);
    let ink = if item.is_some() { Ink::Bone } else { Ink::Dim };
    ui.text(Style::Head, ink, head.x, head.y, &title);
    if let Some(item) = item {
        let mut said: Vec<String> = goods::line(item).map(str::to_string).into_iter().collect();
        if kinds.is_empty() {
            said.extend(goods::facts(item).iter().cloned());
        }
        for text in said.iter().take(3) {
            let rest = col.rest();
            let used = ui.words(
                Style::Small,
                Ink::Dim,
                Rect::new(rest.x, rest.y, rest.w, 0.0),
                text,
            );
            col.take(used);
        }
    }
    // One cell of each kind the hand brings: the first of its kind on the bar (the
    // first-person style's knife is an attack of its own key, and no thing of this hand's).
    let brings: Vec<&SkillCell> = kinds
        .iter()
        .filter_map(|kind| v.cells.iter().find(|c| c.kind == *kind))
        .collect();
    if brings.is_empty() {
        return;
    }
    col.take(4.0 * s);
    let head = col.take(ui.line_of(Style::Text) + 2.0 * s);
    // (With a thing of the practice ground's rack in hand the bar is that thing's.)
    let title = match &v.lent {
        Some(item) => say(W::PracticeBrings, &[("item", item.as_str().into())]),
        None => w(W::UiGearBrings).to_string(),
    };
    ui.text(Style::Text, Ink::Gold, head.x, head.y, &title);
    // Rows of 20 dots, a little closer where that lets the last one in.
    let shared = (col.rest().h / brings.len() as f32).floor();
    let high = if shared >= 16.0 * s {
        shared.min(20.0 * s)
    } else {
        20.0 * s
    };
    for cell in brings {
        if col.rest().h < high {
            break;
        }
        brought(ui, col.take(high), cell);
    }
}

/// One thing a hand brings to the bar: its picture, its name, the cell it stands in, and
/// where it is earned when it is not yet.
fn brought<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, cell: &SkillCell) {
    let s = ui.scale;
    let side = at.h - 2.0 * s;
    let state = match cell.locked {
        true => IconState::Locked,
        false => IconState::Ready,
    };
    ui.icon(
        Rect::new(at.x, at.y + s, side, side),
        cell.icon.as_deref(),
        cell.kind,
        state,
    );
    let ink = if cell.locked { Ink::Off } else { Ink::Bone };
    let y = at.y + ((at.h - ui.line_of(Style::Text)) * 0.5).round();
    ui.text(Style::Text, ink, at.x + side + 6.0 * s, y, &cell.name);
    let said = super::skills::cell_said(cell);
    let x = at.x + at.w - ui.measure(Style::Small, &said);
    let y = at.y + ((at.h - ui.line_of(Style::Small)) * 0.5).round();
    ui.text(
        Style::Small,
        if cell.locked { Ink::Off } else { Ink::Dim },
        x,
        y,
        &said,
    );
}

/// Under the picked place: what the inventory last answered (a refusal in red), that it
/// is still asking, or how a thing is put on.
fn notice<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, v: &SheetView<'_>) {
    let (said, ink) = match (v.gear.said, v.gear.items) {
        (Some((said, true)), _) => (said, Ink::Bad),
        (Some((said, false)), _) => (said, Ink::Good),
        (None, None) if v.gear.asking => (w(W::UiGearWaiting), Ink::Dim),
        (None, None) => (w(W::UiGearNoList), Ink::Dim),
        (None, Some(_)) if !v.gear.inventory => return,
        (None, Some(_)) => (w(W::UiGearHint), Ink::Dim),
    };
    let room = Rect::new(at.x, at.y, at.w, 0.0);
    ui.words(Style::Small, ink, room, said);
}
