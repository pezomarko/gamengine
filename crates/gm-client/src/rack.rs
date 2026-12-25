//! The weapon rack of the practice ground (START.md 3.3, CLIENT.md 4.5.3): `E` at a rack opens
//! it. On the left everything that hangs there, each with its picture and its name; on the
//! right the picked one, with every move it puts on the bar in a line of its own. **Take it**
//! lends it, **Put it back** ends the practice, Escape changes nothing.
//!
//! What hangs there, why these hands cannot take a thing and what it would bring this body
//! is the zone's word (`RackThing`): the window works no rule out. A thing the hands cannot
//! take hangs there dim, says why, and names the way to it: the control style is changed in
//! my character's window.

use gm_core::build::ContentPack;
use gm_model::manifest::Manifest;
use gm_net::control::{PracticeAsk, PracticeState, RackNo, RackThing};
use gm_words::{W, find, say, w};
use web_time::{Duration, Instant};

use crate::bag::Hands;
use crate::goods::{around, endless, no_use};
use crate::id;
use crate::keys::{self, Action};
use crate::ui::{self, Canvas, Column, IconState, Id, Ink, Key, Rect, Style, Ui};

/// Things across the shelf.
const COLS: usize = 6;
/// The slot of a thing (the kit's own size), the least a thing's place is wide, and what
/// stands between two of them, in dots.
const SLOT: f32 = 36.0;
const LEAST: f32 = 50.0;
const GAP: f32 = 4.0;
/// The width of what is said of the picked thing, in dots: under a finger, whose small print
/// is larger and whose frame is wider, more.
const TOLD: f32 = 218.0;
const TOLD_TOUCH: f32 = 288.0;
/// What the panel's frame keeps free round its words (`Ui::inset`), in dots.
const PAD: f32 = 6.0;
/// The buttons' height.
const BUTTON: f32 = 24.0;
/// An ask the zone never answers is given up after this.
const PATIENCE: Duration = Duration::from_secs(5);

/// The window.
#[derive(Debug)]
pub struct Rack {
    things: Vec<RackThing>,
    picked: usize,
    /// The hand that plays picked it, and a second press on it takes it. (What stands picked
    /// when the window opens is only shown.)
    chosen: bool,
    /// `Take` was asked, and not answered yet.
    asked: Option<Instant>,
    /// Why the last ask was not done, in the zone's words.
    refusal: String,
    /// How high the picked thing's panel is, for the wordiest of them all, and the scale and
    /// hands it was measured for: the window is one size whatever is picked.
    told_high: Option<(f32, bool, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RackAction {
    None,
    Close,
    /// Lend it (`PracticeAsk::Take`).
    Take(RackThing),
    /// The practice ends: the own weapon again.
    Back,
    /// My character's window, where the control style is changed.
    Build,
}

/// What a frame of the window reads beside its own state.
pub struct View<'a> {
    pub pack: &'a ContentPack,
    pub manifest: Option<&'a Manifest>,
    pub hands: Hands,
    /// What the rack has lent, when it has.
    pub lent: Option<&'a PracticeState>,
    /// The models in the right hand and in the left, whoever they belong to (`Look`).
    pub held: [Option<&'a str>; 2],
    pub now: Instant,
}

/// Something of the rack is in a hand.
pub fn lent(state: &PracticeState) -> bool {
    !state.weapon.is_empty() || !state.off.is_empty()
}

/// What of the rack is in the hands, by its name: the weapon, else the piece in the left.
pub fn lent_name(state: &PracticeState) -> Option<String> {
    [&state.weapon, &state.off]
        .into_iter()
        .find(|key| !key.is_empty())
        .map(|key| crate::words::item_name(key))
}

/// What taking `thing` asks for: it goes into its hand and leaves the other as it is; a
/// weapon for both hands empties the left.
pub fn take(state: Option<&PracticeState>, thing: &RackThing) -> PracticeAsk {
    let (weapon, off) = state.map_or((String::new(), String::new()), |s| {
        (s.weapon.clone(), s.off.clone())
    });
    let key = thing.template.clone();
    match (thing.left, thing.both) {
        (true, _) => PracticeAsk::Take { weapon, off: key },
        (false, both) => PracticeAsk::Take {
            weapon: key,
            off: if both { String::new() } else { off },
        },
    }
}

impl View<'_> {
    fn icon(&self, thing: &RackThing) -> Option<&str> {
        self.manifest?.template(&thing.template)?.icon.as_deref()
    }

    /// It is in the hand, off the rack.
    fn is_lent(&self, thing: &RackThing) -> bool {
        self.lent
            .is_some_and(|s| s.weapon == thing.template || s.off == thing.template)
    }

    /// One like it is in the hand, the rack's or the character's own.
    fn is_held(&self, thing: &RackThing) -> bool {
        let model = (self.manifest)
            .and_then(|m| m.template(&thing.template))
            .and_then(|t| t.model.as_deref());
        model.is_some() && self.held[usize::from(thing.left)] == model
    }

    /// Why the hands cannot take it, in a sentence.
    fn why_not(&self, thing: &RackThing) -> Option<String> {
        Some(match thing.no? {
            RackNo::Style => no_use(&crate::words::item_name(&thing.template), self.hands.style),
            RackNo::BothHands => w(W::PracticeHandsFull).to_string(),
        })
    }

    /// What it puts on the bar: the kind of cell each move sits in, and the ability's index.
    fn moves(&self, thing: &RackThing) -> Vec<(&'static str, u16)> {
        let b = &thing.brings;
        [
            ("attack", b.attack),
            ("guard", b.guard),
            ("second", b.second),
            ("spell", b.skill),
            ("signature", b.signature),
        ]
        .into_iter()
        .filter_map(|(kind, index)| Some((kind, index?)))
        .collect()
    }
}

/// The window's measures in this frame, in pixels.
struct Sizes {
    /// A thing's place on the shelf: its slot, and its name under it.
    cell: (f32, f32),
    shelf: (f32, f32),
    /// The picked one's panel.
    told: (f32, f32),
}

impl Sizes {
    fn of<C: Canvas>(ui: &Ui<'_, C>, things: &[RackThing], told_high: f32) -> Sizes {
        let s = ui.scale;
        let name = |t: &RackThing| ui.measure(Style::Small, &crate::words::item_name(&t.template));
        let wide = things.iter().map(name).fold(LEAST * s, f32::max).ceil();
        let high = SLOT * s + ui.line_of(Style::Small) + 2.0 * s;
        let rows = things.len().div_ceil(COLS).max(1) as f32;
        let across = |n: f32, each: f32| n * each + (n - 1.0) * GAP * s;
        Sizes {
            cell: (wide, high),
            shelf: (across(COLS as f32, wide), across(rows, high)),
            told: (told_wide(ui), told_high),
        }
    }
}

/// How wide the picked one's panel is, in pixels.
fn told_wide<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    let wide = if ui.touch { TOLD_TOUCH } else { TOLD };
    wide * ui.scale
}

impl Rack {
    /// The rack as the zone says it hangs; what is lent from it, else the first thing, is
    /// shown picked.
    pub fn open(things: Vec<RackThing>, lent: Option<&PracticeState>) -> Rack {
        let out = |t: &RackThing| {
            lent.is_some_and(|s| s.weapon == t.template || (t.left && s.off == t.template))
        };
        Rack {
            picked: things.iter().position(out).unwrap_or(0),
            things,
            chosen: false,
            asked: None,
            refusal: String::new(),
            told_high: None,
        }
    }

    pub fn name(&self) -> &'static str {
        "rack"
    }

    /// The zone did not do what was asked: why, in its words.
    pub fn refused(&mut self, why: String) {
        self.asked = None;
        self.refusal = why;
    }

    /// The height of the picked one's panel, whichever is picked.
    fn told_high<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, v: &View<'_>) -> f32 {
        if let Some((scale, touch, high)) = self.told_high
            && (scale, touch) == (ui.scale, ui.touch)
        {
            return high;
        }
        let mut high = 0.0f32;
        let pads = 2.0 * PAD * ui.scale;
        for thing in &self.things {
            let wide = told_wide(ui) - pads;
            let told = ui.dry_run(|ui| {
                detail(ui, endless(wide), v, thing);
            });
            high = high.max(told.1.ceil() + pads);
        }
        self.told_high = Some((ui.scale, ui.touch, high));
        high
    }

    /// One frame. `ui` was begun for `self.name()`.
    pub fn frame<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, v: &View<'_>) -> RackAction {
        if (self.asked).is_some_and(|at| v.now.duration_since(at) > PATIENCE) {
            self.refused(w(W::SaidNoAnswerText).to_string());
        }
        let told_high = self.told_high(ui, v);
        let sizes = Sizes::of(ui, &self.things, told_high);
        let wide = sizes.shelf.0 + 12.0 * ui.scale + sizes.told.0;
        let size = ui.dry_run(|ui| {
            self.body(ui, endless(wide), v, &sizes);
        });
        let title = (Style::Title, crate::words::place("rack").0);
        let at = around(ui, (wide, size.1));
        let window = ui.window_of(&id!("rack"), at, None, title, &[], &mut 0);
        let picked = self.picked;
        let action = self.body(ui, window.inner, v, &sizes);
        // The key drawn on the way to another control style does it with any thing picked.
        let build = ui.key(Key::Sheet);
        if self.picked != picked {
            self.refusal.clear();
        }
        match action {
            _ if window.closed => RackAction::Close,
            _ if build => RackAction::Build,
            RackAction::Take(thing) => {
                self.asked = Some(v.now);
                self.refusal.clear();
                RackAction::Take(thing)
            }
            action => action,
        }
    }

    fn body<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        r: Rect,
        v: &View<'_>,
        sizes: &Sizes,
    ) -> RackAction {
        let s = ui.scale;
        let mut col = Column::new(r, 6.0 * s);
        let lead = col.take(ui.line_of(Style::Text));
        ui.text(
            Style::Text,
            Ink::Dim,
            lead.x,
            lead.y,
            w(W::PracticeRackLine),
        );
        let mut row = col.take(sizes.shelf.1.max(sizes.told.1));
        let told = row.cut_right(sizes.told.0);
        let twice = self.shelf(ui, row, v, sizes);
        let Some(thing) = self.things.get(self.picked).cloned() else {
            return RackAction::None;
        };
        let panel = ui.inset(told);
        let mut action = match detail(ui, panel, v, &thing) {
            true => RackAction::Build,
            false => RackAction::None,
        };
        let foot = col.take(BUTTON * s);
        let off = self.why_off(v, &thing);
        let words = w(W::PracticeTake);
        let button = |ui: &Ui<'_, C>, words: &str| ui.measure(Style::Head, words) + 30.0 * s;
        let mut foot = foot;
        let at = foot.cut_right(button(ui, words));
        let pressed = ui.button_lead(&id!("rack.take"), at, words, off.as_deref());
        if (pressed || twice) && off.is_none() {
            action = RackAction::Take(thing.clone());
        }
        foot.cut_right(6.0 * s);
        let words = w(W::PracticePutBack);
        let at = foot.cut_right(button(ui, words));
        let nothing = (!v.lent.is_some_and(lent)).then(|| w(W::PracticeNothingOut));
        if ui.button_or(id!("rack.back"), at, words, nothing) {
            action = RackAction::Back;
        }
        foot.cut_right(8.0 * s);
        self.said(ui, foot, v, &thing);
        action
    }

    /// Why the picked thing cannot be taken now.
    fn why_off(&self, v: &View<'_>, thing: &RackThing) -> Option<String> {
        if self.asked.is_some() {
            return Some(w(W::PracticeAsking).to_string());
        }
        v.why_not(thing)
            .or_else(|| v.is_lent(thing).then(|| w(W::PracticeInHand).to_string()))
    }

    /// Beside the buttons: a refusal, that the zone is asked, or what is in the hand now.
    fn said<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect, v: &View<'_>, thing: &RackThing) {
        let (ink, text) = if !self.refusal.is_empty() {
            (Ink::Bad, self.refusal.clone())
        } else if self.asked.is_some() {
            (Ink::Dim, w(W::PracticeAsking).to_string())
        } else if let Some(item) = v.lent.and_then(lent_name) {
            let args = [("item", item.as_str().into())];
            (Ink::Gold, say(W::PracticeHolding, &args))
        } else if v.is_held(thing) {
            (Ink::Dim, w(W::PracticeOwnToo).to_string())
        } else {
            return;
        };
        // Two lines of small print beside a button; one stands in its middle.
        let line = ui.line_of(Style::Small);
        let lines = ui::wrap_measured(&text, r.w, |t| ui.measure(Style::Small, t)).len();
        let y = r.y + ((r.h - lines as f32 * line) * 0.5).round();
        ui.words(Style::Small, ink, Rect::new(r.x, y, r.w, 0.0), &text);
    }

    /// The shelf: every thing in its place, a press or an arrow picks. `true` when the picked
    /// one was pressed again, or Enter was: that takes it.
    fn shelf<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        r: Rect,
        v: &View<'_>,
        sizes: &Sizes,
    ) -> bool {
        let gap = GAP * ui.scale;
        let mut focused = None;
        let mut twice = false;
        let picked = self.picked;
        for (i, thing) in self.things.iter().enumerate() {
            let (row, col) = (i / COLS, i % COLS);
            let at = Rect::new(
                r.x + col as f32 * (sizes.cell.0 + gap),
                r.y + row as f32 * (sizes.cell.1 + gap),
                sizes.cell.0,
                sizes.cell.1,
            );
            let id = thing_id(thing);
            let name = crate::words::item_name(&thing.template);
            let held = || v.is_lent(thing).then(|| w(W::PracticeInHand).to_string());
            let words = match v.why_not(thing).or_else(held) {
                Some(said) => [name.as_str(), &said].join(w(W::RulesJoin)),
                None => name.clone(),
            };
            let spot = ui.spot(&id, at, &words, i == picked);
            if spot.focused {
                focused = Some(i);
            }
            if spot.pressed {
                // (Enter comes with the pointer anywhere: what it is on is the picked one.)
                twice |= i == picked && (self.chosen || !spot.hot);
                (self.picked, self.chosen) = (i, true);
            }
            hung(ui, at, v, thing, &name, (i == self.picked, spot));
        }
        let Some(thing) = self.things.get(self.picked) else {
            return false;
        };
        // The arrows are the shelf's from the start: nothing else of the window has them.
        ui.focus_default(&thing_id(thing));
        if let Some(from) = focused {
            let last = self.things.len() - 1;
            let mut to = from;
            for (key, step) in [
                (Key::Left, -1),
                (Key::Right, 1),
                (Key::Up, -(COLS as i32)),
                (Key::Down, COLS as i32),
            ] {
                while ui.key(key) {
                    let next = to as i32 + step;
                    if (0..=last as i32).contains(&next) {
                        to = next as usize;
                    }
                }
            }
            if to != from {
                (self.picked, self.chosen) = (to, true);
                ui.focus(&thing_id(&self.things[to]));
            }
        }
        twice
    }
}

fn thing_id(thing: &RackThing) -> Id {
    Id::of("rack.thing", &thing.template)
}

/// One thing in its place: its slot and picture, and its name under it.
fn hung<C: Canvas>(
    ui: &mut Ui<'_, C>,
    at: Rect,
    v: &View<'_>,
    thing: &RackThing,
    name: &str,
    (picked, spot): (bool, ui::Spot),
) {
    let s = ui.scale;
    let side = SLOT * s;
    let slot = Rect::new((at.x + (at.w - side) * 0.5).round(), at.y, side, side);
    let off = thing.no.is_some();
    let piece = match (picked, v.is_held(thing), spot.hot, off) {
        (true, ..) => "slot_picked",
        (_, true, ..) => "slot_worn",
        (_, _, true, _) => "slot_hot",
        (.., true) => "slot_off",
        _ => "slot",
    };
    ui.canvas.layer(ui::LAYER_PLATES);
    let drawn = ui
        .canvas
        .frame(slot.x, slot.y, slot.w, slot.h, piece, s, [1.0; 4]);
    if !drawn {
        let fill = if picked { ui::PICKED } else { ui::WELL };
        ui.canvas.rect(slot.x, slot.y, slot.w, slot.h, fill);
    }
    ui.canvas.layer(ui::LAYER_INK);
    let state = if off {
        IconState::Off
    } else {
        IconState::Ready
    };
    ui.icon(slot.inset(2.0 * s), v.icon(thing), "attack", state);
    if spot.focused {
        ui.mark(slot);
    }
    let ink = match (picked, off) {
        (true, _) => Ink::Gold,
        (false, true) => Ink::Off,
        (false, false) => Ink::Bone,
    };
    let x = (at.x + (at.w - ui.measure(Style::Small, name)) * 0.5).round();
    ui.text(Style::Small, ink, x, at.y + side + 2.0 * s, name);
}

/// The picked thing in words: its picture and name, which hands it takes, its line, and
/// every move it brings; for one these hands cannot take, why, and the way to it. `true`: the
/// way was pressed.
fn detail<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, v: &View<'_>, thing: &RackThing) -> bool {
    let s = ui.scale;
    let mut col = Column::new(r, 0.0);
    let (head, small) = (ui.line_of(Style::Head), ui.line_of(Style::Small));
    let side = 32.0 * s;
    let top = col.take(side.max(head + small) + 3.0 * s);
    let state = if thing.no.is_some() {
        IconState::Off
    } else {
        IconState::Ready
    };
    let picture = Rect::new(top.x, top.y, side, side);
    ui.icon(picture, v.icon(thing), "attack", state);
    let x = top.x + side + 7.0 * s;
    let name = crate::words::item_name(&thing.template);
    ui.text(Style::Head, Ink::Bone, x, top.y, &name);
    let hands = w(match (thing.left, thing.both) {
        (true, _) => W::SlotOff,
        (false, true) => W::SlotBoth,
        (false, false) => W::SlotWeapon,
    });
    ui.text(Style::Small, Ink::Gold, x, top.y + head, hands);
    let said = |ui: &mut Ui<'_, C>, col: &mut Column, style, ink, text: &str, under: f32| {
        let rest = col.rest();
        let used = ui.words(style, ink, Rect::new(rest.x, rest.y, rest.w, 0.0), text);
        col.take(used + under * s);
    };
    if let Some(line) = find("item", &thing.template, "line") {
        said(ui, &mut col, Style::Small, Ink::Dim, line, 3.0);
    }
    if let Some(why) = v.why_not(thing) {
        said(ui, &mut col, Style::Text, Ink::Bone, &why, 5.0);
        if thing.no == Some(RackNo::Style) {
            return style_button(ui, col.take(BUTTON * s), v);
        }
    }
    for (kind, index) in v.moves(thing) {
        brought(ui, &mut col, v, kind, index);
    }
    false
}

/// The way to a weapon of another control style: my character's window, with its key.
fn style_button<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, v: &View<'_>) -> bool {
    let s = ui.scale;
    let words = w(W::PracticeOtherStyle);
    let cap = match ui.touch {
        true => "",
        false => keys::cap(Action::OpenCharacter, v.hands.style, v.hands.platform),
    };
    let cap_w = match cap.is_empty() {
        true => 0.0,
        false => (ui.measure(Style::Small, cap) + 8.0 * s).max(16.0 * s) + 6.0 * s,
    };
    let wide = (ui.measure(Style::Text, words) + 20.0 * s + cap_w).min(r.w);
    let at = Rect::new(r.x, r.y, wide, r.h);
    let id = id!("rack.style");
    match cap.is_empty() {
        true => ui.button(id, at, words),
        false => ui.button_key(&id, at, words, cap, None),
    }
}

/// One move a thing brings: its picture, its name, the cell it sits in, and what it does in
/// the table's sentence.
fn brought<C: Canvas>(
    ui: &mut Ui<'_, C>,
    col: &mut Column,
    v: &View<'_>,
    kind: &'static str,
    index: u16,
) {
    let Some(def) = v.pack.abilities.get(index as usize) else {
        return;
    };
    let s = ui.scale;
    let (text, small) = (ui.line_of(Style::Text), ui.line_of(Style::Small));
    let side = 20.0 * s;
    let rest = col.rest();
    let room = Rect::new(
        rest.x + side + 6.0 * s,
        rest.y,
        rest.w - side - 6.0 * s,
        0.0,
    );
    let icon = (v.manifest)
        .and_then(|m| m.ability(&def.key))
        .and_then(|a| a.icon.as_deref());
    let picture = Rect::new(rest.x, rest.y + 2.0 * s, side, side);
    ui.icon(picture, icon, kind, IconState::Ready);
    let name = crate::words::ability_name(&def.key, &def.ability.name);
    ui.text(Style::Text, Ink::Bone, room.x, room.y, &name);
    let cell = cell_name(kind);
    let x = room.x + room.w - ui.measure(Style::Small, cell);
    ui.text(Style::Small, Ink::Gold, x, room.y + (text - small), cell);
    let line = find("ability", &def.key, "line").unwrap_or_default();
    let under = Rect::new(room.x, room.y + text, room.w, 0.0);
    let used = ui.words(Style::Small, Ink::Dim, under, line);
    col.take((text + used).max(side + 2.0 * s) + 3.0 * s);
}

/// The bar's own name for the cell a move sits in (`Second move`).
fn cell_name(kind: &str) -> &'static str {
    let cell = match kind {
        "attack" => "primary",
        "second" => "secondary",
        "spell" => "weapon",
        other => other,
    };
    find("cell", cell, "name").unwrap_or("")
}

#[cfg(test)]
mod tests;
