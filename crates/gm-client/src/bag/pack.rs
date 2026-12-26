//! The inventory's own window (ITEMS.md 6.1; the interface plan's mockup 15) and the
//! pieces the storage, the price and the stall share with it: the purse in a window's bar,
//! the picked thing in words, a button that says under itself why it is off.
//!
//! The window is docked to the frame's right edge at one place and is one size whatever is
//! in it: nothing moves under the pointer when another thing is picked or another window
//! opens. It is drawn from a `Pack`, made once a frame from the bag's state, in rows whose
//! heights size the window before anything is drawn (`Body`, `docked`).

use gm_core::vocab::Mode;
use gm_words::{W, w};

use super::*;
use crate::keys::{self, Action, Platform};
use crate::ui::{IconState, Ink, ListEvent, Row, Seen, Side, Style};

/// The window's width and its distance from the frame's right edge, in dots.
pub(super) const PACK_W: f32 = 270.0;
pub(super) const DOCK: f32 = 10.0;
/// The picture beside the picked thing's name, in dots.
const PICTURE: f32 = 32.0;
/// The lines of small print under the picture: in the inventory, whose window is full,
/// and in the storage and at a stall, which have the room for the thing beside what is
/// worn.
pub(super) const BODY_LINES: f32 = 3.0;
pub(super) const BODY_LINES_MORE: f32 = 5.0;
/// How wide a tip's lines are, in characters.
const TIP_CHARS: usize = 44;

/// The four things done to what is picked, in the order of their buttons.
pub(super) const USE: usize = 0;
pub(super) const WEAR: usize = 1;
pub(super) const SELL: usize = 2;
pub(super) const STORE: usize = 3;

/// Whose keys and whose hands: the control style of the character being played and the
/// platform it is played on (the key caps on the bar's cells, the sentence a weapon that
/// does not fit is refused with).
#[derive(Clone, Copy, Debug)]
pub struct Hands {
    pub style: Mode,
    pub platform: Platform,
}

impl Default for Hands {
    fn default() -> Hands {
        Hands {
            style: Mode::default(),
            platform: Platform::HERE,
        }
    }
}

/// The picked thing in words (mockup 15): its picture and name, a line of what kind of
/// thing it is and where it sits, and under them what it does. A paragraph of the body is
/// drawn whole or not at all: nothing is cut in the middle.
#[derive(Clone, Debug, Default)]
pub(super) struct Detail {
    pub icon: Option<String>,
    /// Its picture is dim: these hands cannot use it.
    pub off: bool,
    /// Empty when nothing is picked: the body is then all there is.
    pub title: String,
    pub sub: String,
    /// A key's cap after `sub` (the bar cell it sits on).
    pub cap: &'static str,
    pub body: Vec<(String, Ink)>,
}

impl Detail {
    /// `sentence` where a picked thing would be said: nothing is picked.
    pub fn nothing(sentence: &str) -> Detail {
        Detail {
            body: vec![(sentence.to_string(), Ink::Dim)],
            ..Detail::default()
        }
    }

    /// An item: `sits` is where it is, in words; `worn` what its holder wears, for the line
    /// that judges it against that (a stall, the storage); `None` leaves the line out.
    /// `carried_here`: it is in the inventory, and a stack says how many of the most.
    pub fn of(
        item: &ItemSummary,
        looks: ItemLooks<'_>,
        sits: &str,
        worn: Option<&[ItemSummary]>,
        style: Mode,
        carried_here: bool,
    ) -> Detail {
        let join = w(W::RulesJoin);
        let mut body = Vec::new();
        if let Some(why) = fit(item, style) {
            body.push((why, Ink::Bad));
        }
        if let Some(line) = line(item) {
            body.push((line.to_string(), Ink::Bone));
        }
        let facts = facts(item);
        if !facts.is_empty() {
            body.push((facts.join(join), Ink::Dim));
        }
        if let Some(count) = carried(item).filter(|_| carried_here) {
            body.push((count, Ink::Dim));
        }
        if let Some(now) = compared(item, worn) {
            body.push((now, Ink::Dim));
        }
        Detail {
            icon: looks.icon(item),
            off: !item.fits,
            title: title(item),
            sub: match sits.is_empty() {
                true => kind(item).to_string(),
                false => format!("{}{join}{sits}", kind(item)),
            },
            cap: "",
            body,
        }
    }

    /// The same with something said in place of the body: the answer to what was just
    /// done, or why it was not (WORDS.md 3.7: where the player was looking).
    pub fn saying(mut self, said: Option<(String, Ink)>) -> Detail {
        if let Some(said) = said {
            self.body = vec![said];
        }
        self
    }

    /// The room a detail takes: the picture and `lines` of small print under it.
    pub fn height<C: Canvas>(ui: &Ui<'_, C>, lines: f32) -> f32 {
        (PICTURE + 2.0) * ui.scale + lines * ui.line_of(Style::Small)
    }

    pub fn draw<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) {
        let s = ui.scale;
        let side = PICTURE * s;
        let small = ui.line_of(Style::Small);
        let mut y = r.y;
        if !self.title.is_empty() {
            let state = match self.off {
                true => IconState::Off,
                false => IconState::Ready,
            };
            ui.icon(
                Rect::new(r.x, r.y, side, side),
                self.icon.as_deref(),
                "item",
                state,
            );
            let x = r.x + side + 6.0 * s;
            // A name is data: the head face, or the text face for one too long for it.
            let room = r.x + r.w - x;
            let face = match ui.measure(Style::Head, &self.title) <= room {
                true => Style::Head,
                false => Style::Text,
            };
            ui.text(face, Ink::Bone, x, r.y, &self.title);
            let under = r.y + side - small;
            let said = ui.text(Style::Small, Ink::Dim, x, under, &self.sub);
            if !self.cap.is_empty() {
                ui.keycap_told(x + said + 4.0 * s, r.y + side - 16.0 * s, self.cap);
            }
            y += side + 2.0 * s;
        }
        let bottom = r.y + r.h + 0.5;
        for (text, ink) in &self.body {
            let lines = ui::wrap_measured(text, r.w, |t| ui.measure(Style::Small, t));
            let h = lines.len() as f32 * small;
            if y + h > bottom {
                continue;
            }
            ui.words(Style::Small, *ink, Rect::new(r.x, y, r.w, h), text);
            // (`Ui::words` records a line each: the sentence whole too, for a script
            // or a test that asks for it.)
            if lines.len() > 1 {
                ui.saw(Seen {
                    text: text.clone(),
                    rect: Rect::new(r.x, y, r.w, h),
                    style: Style::Small,
                    ..Seen::default()
                });
            }
            y += h;
        }
    }
}

/// A button that says under itself why it is off (mockup 15): its word, then the reason,
/// in a tip that stands beside it. `None`: the button is on.
pub(super) fn button_why<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: Id,
    r: Rect,
    words: &str,
    off: Option<&str>,
) -> bool {
    let Some(why) = off else {
        return ui.button(id, r, words);
    };
    ui.button_or(id.clone(), r, words, Some(""));
    ui.tip_on(&id, r, Side::Below, || {
        let mut lines = vec![(words.to_string(), ui::ink_of(Ink::Bone, ui::Ground::Wood))];
        let dim = ui::ink_of(Ink::Dim, ui::Ground::Wood);
        lines.extend(ui::wrap(why, TIP_CHARS).into_iter().map(|l| (l, dim)));
        lines
    });
    false
}

/// A button as wide as its words: in the face they are drawn in, and never narrower
/// than the built-in face needs (a client whose bundle has not arrived draws in that).
pub(super) fn button_width<C: Canvas>(ui: &Ui<'_, C>, words: &str) -> f32 {
    let s = ui.scale;
    let drawn = ui.measure(Style::Text, words) + 14.0 * s;
    drawn.max(crate::font::text_width(s, words) + 4.0 * s)
}

/// Coin at the right end of a window's bar, left of its close button: in words while
/// they fit beside the title, else in the short form (`3g 20s`). (The bar's own measures
/// are the toolkit's `Ui::window`: three dots of frame, a bar of 28, the title ten in, a
/// close button of 22 three from the end.)
pub(super) fn bar_coin<C: Canvas>(
    ui: &mut Ui<'_, C>,
    window: Rect,
    title: (Style, &str),
    coin: Option<i64>,
) {
    let Some(coin) = coin else { return };
    let s = ui.scale;
    let left = window.x + 13.0 * s + ui.measure(title.0, title.1) + 10.0 * s;
    let right = window.x + window.w - 34.0 * s;
    let width = |ui: &mut Ui<'_, C>, parts: &[(String, [f32; 4])]| {
        ui.dry_run(|ui| {
            ui.coins(0.0, 0.0, parts);
        })
        .0
    };
    let mut parts = coin_words(coin);
    let mut wide = width(ui, &parts);
    if wide > right - left {
        parts = vec![(crate::describe::coin_short(coin), SILVER)];
        wide = width(ui, &parts);
    }
    let y = (window.y + 17.0 * s - ui.ascent() * 0.5).round();
    ui.coins((right - wide).round(), y, &parts);
}

/// One of the four buttons under the grid: its id, its words, why it is off.
pub(super) struct Act {
    pub id: Id,
    pub words: &'static str,
    pub off: Option<String>,
}

/// What the inventory's window is drawn from.
pub(super) struct Pack<'v> {
    pub things: &'v [SlotThing],
    pub items: &'v [ItemSummary],
    pub sel: Option<i64>,
    pub detail: Detail,
    /// The bar's cells: the stack set on each, if one is.
    pub quick: Vec<Option<SlotThing>>,
    pub hands: Hands,
    pub acts: [Act; 4],
}

/// What a frame of the window was asked to do.
#[derive(Default)]
pub(super) struct PackEvents {
    pub sel: Option<i64>,
    /// Enter on the picked thing: its lead action.
    pub entered: bool,
    pub dropped_in_grid: Option<(String, i64)>,
    pub dropped_on_bar: Vec<Option<(String, i64)>>,
    pub pressed: [bool; 4],
    pub storage: bool,
    pub gear: bool,
    pub closed: bool,
}

/// The name a drag is from and onto a cell of the bar: none. (`Ui::drop_slot` writes its
/// name into an empty slot, and a cell of the bar has no word to show there: which cell a
/// drag left is told by what was dragged, `Bag::set_bar`.)
pub(super) const BAR: &str = "";

/// How far a cell of the bar stands under the top of its row when the keys' caps are
/// drawn over the cells, and when there are none (fingers), in dots.
const UNDER_CAPS: f32 = 14.0;
const NO_CAPS: f32 = 3.0;

/// What a docked window is filled with: rows from the top down. `rows` says how tall each
/// is, the window is sized by them, and `body` draws into the rectangles they then are: one
/// list is read by the sizing and by the drawing, so there is no height to keep in step.
/// (Not a dry run of the whole body: `Ui::dry_run` builds every widget of a page a second
/// time, for the canvas that measures.)
pub(super) trait Body {
    type Out;
    /// How tall each row is, top to bottom.
    fn rows<C: Canvas>(&self, ui: &Ui<'_, C>) -> Vec<f32>;
    /// Draw into the rows and say what was asked.
    fn body<C: Canvas>(&self, ui: &mut Ui<'_, C>, rows: &[Rect]) -> Self::Out;
}

/// The room between two rows of a docked window, in dots.
const ROW_GAP: f32 = 3.0;

/// A window at the inventory's place: `PACK_W` wide, as tall as its rows and its own
/// frame, docked to the right edge in the middle of the frame's height. Returns where it
/// stands, whether it was closed (its button, or Escape), and what its body was asked.
pub(super) fn docked<C: Canvas, B: Body>(
    ui: &mut Ui<'_, C>,
    id: &Id,
    face: Option<&str>,
    title: (Style, &str),
    body: &B,
) -> (Rect, bool, B::Out) {
    let right = ui.size().0 - DOCK * ui.scale;
    docked_at(ui, id, face, title, body, right)
}

/// How far a window that stands beside a docked one keeps from it, in dots.
pub(super) const BESIDE_GAP: f32 = 6.0;

/// Whether a window of the inventory's breadth has room left of one that stands at `at`.
pub(super) fn room_beside<C: Canvas>(ui: &Ui<'_, C>, at: Rect) -> Option<f32> {
    let s = ui.scale;
    let right = at.x - BESIDE_GAP * s;
    (right - PACK_W * s >= DOCK * s).then_some(right)
}

/// As `docked`, its right edge at `right`: the inventory beside a stall (ITEMS.md 6).
pub(super) fn docked_at<C: Canvas, B: Body>(
    ui: &mut Ui<'_, C>,
    id: &Id,
    face: Option<&str>,
    title: (Style, &str),
    body: &B,
    right: f32,
) -> (Rect, bool, B::Out) {
    let s = ui.scale;
    let fh = ui.size().1;
    let w = PACK_W * s;
    let gap = ROW_GAP * s;
    let heights = body.rows(ui);
    let inside = heights.iter().sum::<f32>() + gap * heights.len().saturating_sub(1) as f32;
    // The room the window's own frame and bar take round what is in it.
    let mut inner = Rect::new(0.0, 0.0, 0.0, 0.0);
    ui.dry_run(|ui| {
        let far = Rect::new(0.0, 0.0, w, fh);
        inner = ui.window(id, far, title, &[], &mut 0).inner;
    });
    let h = (inner.y + inside + inner.x).min(fh);
    let rect = Rect::new(right - w, ((fh - h) * 0.5).round(), w, h);
    let win = ui.window_of(id, rect, face, title, &[], &mut 0);
    let mut col = Column::new(win.inner, gap);
    let rows: Vec<Rect> = heights.iter().map(|h| col.take(*h)).collect();
    let out = body.body(ui, &rows);
    (rect, win.closed, out)
}

impl Pack<'_> {
    /// The window where it stands, with the purse in its bar.
    pub fn frame<C: Canvas>(&self, ui: &mut Ui<'_, C>, coin: Option<i64>) -> (Rect, PackEvents) {
        let right = ui.size().0 - DOCK * ui.scale;
        self.frame_at(ui, coin, right)
    }

    /// The window with its right edge at `right`.
    pub fn frame_at<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        coin: Option<i64>,
        right: f32,
    ) -> (Rect, PackEvents) {
        let title = (Style::Title, w(W::UiInventoryTitle));
        let (rect, closed, mut events) = docked_at(ui, &id!("bag"), None, title, self, right);
        bar_coin(ui, rect, title, coin);
        events.closed = closed;
        (rect, events)
    }
}

impl Body for Pack<'_> {
    type Out = PackEvents;

    /// The grid's four rows of cells, the picked thing in words, the bar's cells under
    /// their key caps, the buttons.
    fn rows<C: Canvas>(&self, ui: &Ui<'_, C>) -> Vec<f32> {
        let s = ui.scale;
        let side = ui.slot_side();
        let caps = match self.hands.platform {
            Platform::Touch => NO_CAPS,
            _ => UNDER_CAPS,
        };
        vec![
            4.0 * side + 3.0 * 2.0 * s,
            Detail::height(ui, BODY_LINES),
            side + caps * s,
            ui.button_height(),
        ]
    }

    fn body<C: Canvas>(&self, ui: &mut Ui<'_, C>, rows: &[Rect]) -> PackEvents {
        let s = ui.scale;
        let mut events = PackEvents {
            sel: self.sel,
            ..PackEvents::default()
        };
        let [grid, detail, bar, buttons] = [rows[0], rows[1], rows[2], rows[3]];
        let (items, style) = (self.items, self.hands.style);
        let tips = |t: &SlotThing| {
            items
                .iter()
                .find(|i| i.id == t.id)
                .map(|i| goods::tip_for(i, Some(items), style))
                .unwrap_or_default()
        };
        let event = ui.grid(
            id!("bag.item"),
            grid,
            "items",
            6,
            INVENTORY_SLOTS,
            self.things,
            &mut events.sel,
            0.0,
            &tips,
        );
        events.entered = event == ListEvent::Activated;
        events.dropped_in_grid = ui.dropped("items");
        self.detail.draw(ui, detail);
        ui.rule(Rect::new(bar.x, bar.y - 2.0 * s, bar.w, s));
        self.bar_row(ui, bar, &tips, &mut events);
        let mut row = Row::new(buttons, 4.0 * s);
        for (i, act) in self.acts.iter().enumerate() {
            let at = row.take(button_width(ui, act.words));
            events.pressed[i] = button_why(ui, act.id.clone(), at, act.words, act.off.as_deref());
        }
        events
    }
}

impl Pack<'_> {
    /// The bar's four cells with their keys (LOOK.md 3.2), and beside them the two ways
    /// out of the window: the storage and what is worn.
    fn bar_row<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        r: Rect,
        tip: &dyn Fn(&SlotThing) -> ui::TipLines,
        events: &mut PackEvents,
    ) {
        let s = ui.scale;
        let side = ui.slot_side();
        let top = r.y + r.h - side;
        let label = w(W::UiInventoryBar);
        let label_w = ui.text(
            Style::Text,
            Ink::Dim,
            r.x,
            (top + (side - ui.ascent()) * 0.5).round(),
            label,
        );
        let x0 = r.x + label_w + 6.0 * s;
        let pitch = side + 3.0 * s;
        for (cell, key) in crate::app::BAR_KEYS.iter().enumerate() {
            let at = Rect::new(x0 + cell as f32 * pitch, top, side, side);
            events.dropped_on_bar.push(ui.drop_slot(
                Id::of("bag.quick", key),
                at,
                BAR,
                self.quick.get(cell).and_then(Option::as_ref),
                tip,
            ));
            // How many of the stack are carried, as the hotbar's own cell says it (`×3`).
            if let Some(n) = self
                .quick
                .get(cell)
                .and_then(Option::as_ref)
                .and_then(|t| t.count)
            {
                let said = gm_words::num::times(n);
                let wide = ui.measure(Style::Small, &said);
                let line = ui.line_of(Style::Small);
                let (x, y) = (at.x + side - wide - 2.0 * s, at.y + side - line);
                ui.text(Style::Small, Ink::Bone, x.round(), y.round(), &said);
            }
            // Each key's cap over its cell, clear of the picture in it (a cap's plate
            // would lie under the picture). In here the key picks what is on the cell.
            if self.hands.platform != Platform::Touch {
                let action = Action::Item(cell as u8 + 1);
                let cap = keys::cap(action, self.hands.style, self.hands.platform);
                let (_, pressed) = ui.keycap_on(&Id::of("bag.quick", key), at.x, r.y, cap);
                let on = self.quick.get(cell).and_then(Option::as_ref);
                if let Some(on) = on.filter(|_| pressed) {
                    events.sel = Some(on.id);
                }
            }
        }
        // Two on top of each other; under fingers, whose buttons are higher, as high as
        // the row lets them be.
        let h = ui.button_height().min((r.h - 3.0 * s) * 0.5);
        let storage = w(W::UiInventoryOpenStorage);
        let gear = w(W::UiGearTitle);
        let cap = keys::cap(Action::OpenGear, self.hands.style, self.hands.platform);
        let cap_w = match cap.is_empty() {
            true => 0.0,
            false => ui.cap_width(cap) + 5.0 * s,
        };
        let wide = button_width(ui, storage).max(button_width(ui, gear) + cap_w);
        let x = r.x + r.w - wide;
        let upper = Rect::new(x, r.y + r.h - 2.0 * h - 3.0 * s, wide, h);
        events.storage = ui.button(id!("bag.storage"), upper, storage);
        let lower = Rect::new(x, r.y + r.h - h, wide, h);
        events.gear = ui.button_key(&id!("bag.gear"), lower, gear, cap, None);
    }
}
