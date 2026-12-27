//! The build's tab (mockup 10): what is free and what is for good on a strip of paper, the
//! five attributes with what each comes to, the six elements, the control style and the
//! pools. While the character is unbound and out of a fight every control is live: a
//! press changes what is shown at once and is asked of the zone (`link.rs`).

use std::cell::Cell;

use gm_core::build::Build;
use gm_core::matrix::{Aspects, Attributes, BEATS, Derived, Element, RESISTED, element_mult};
use gm_core::vocab::Mode;
use gm_words::{P, W, count, find, say, w};

use super::link::{BuildLink, Choice};
use super::window::{MyCharacter, SheetView, shown};
use crate::describe::{self, Row as Stat};
use crate::id;
use crate::ui::{
    self, Canvas, Column, FaceId, Ground, Id, Ink, Rect, Row, Side, Style, TipLines, Ui,
};

/// The attributes' keys in their ids (`sheet.points.<key>`), in `Attributes::as_array`'s
/// order, and the table's line of what a point of each buys.
const ATTRIBUTES: [(&str, W); 5] = [
    ("str", W::AttributeStrEach),
    ("agi", W::AttributeAgiEach),
    ("con", W::AttributeConEach),
    ("int", W::AttributeIntEach),
    ("spr", W::AttributeSprEach),
];
/// The control styles in the order the table lists them, with their keys in the ids.
const STYLES: [(Mode, &str); 3] = [
    (Mode::Action, "action"),
    (Mode::Rpg, "rpg"),
    (Mode::Fps, "fps"),
];
/// A bar is full at this many points, or at the most any attribute has.
const BAR_POINTS: f32 = 25.0;
/// A tip's lines are wrapped to this many characters (the kit's tips do not wrap).
const TIP_CHARS: usize = 44;
/// The elements' column, in dots: six pictures 48 apart (a name in the text face under
/// each: "Electric" is 46 wide).
const ELEMENTS_WIDE: f32 = 288.0;

/// What a press on the tab changed.
struct Pressed {
    to: Option<Choice>,
    /// The attribute whose plus (`+1`) or minus (`-1`) shows its tip: the pools show the
    /// same change.
    weighed: Option<(usize, i8)>,
    /// The sides of the steppers that are on: the attribute, plus or minus, and where
    /// the button stands. Each has a tip that weighs its point (`weigh`).
    live: Vec<(usize, i8, Rect)>,
}

/// The build's numbers a page shows: the pools, and the rest (what a build comes to
/// beside them, and Poise).
struct Numbers {
    pools: Vec<Stat>,
    stats: Vec<Stat>,
}

impl Numbers {
    fn of(build: &Build, v: &SheetView<'_>) -> Numbers {
        let d: Derived = build.derived_wearing(v.worn, v.pack);
        let pools = [W::StatHealthName, W::StatStaminaName, W::StatManaName].map(w);
        let (pools, mut stats): (Vec<Stat>, Vec<Stat>) = describe::build_rows(&d)
            .into_iter()
            .partition(|row| pools.contains(&row.name));
        let poise = w(W::StatPoiseName);
        stats.extend(
            describe::more_rows(&d)
                .into_iter()
                .filter(|r| r.name == poise),
        );
        Numbers { pools, stats }
    }

    fn all(&self) -> impl Iterator<Item = &Stat> {
        self.stats.iter().chain(&self.pools)
    }
}

/// `choice` with one attribute set.
fn with(choice: Choice, i: usize, points: u8) -> Choice {
    let mut a = choice.attributes.as_array();
    a[i] = points;
    Choice {
        attributes: Attributes::new(a[0], a[1], a[2], a[3], a[4]),
        ..choice
    }
}

fn tip_of(head: &str, body: &[&str]) -> TipLines {
    let ink = |ink| ui::ink_of(ink, Ground::Wood);
    let mut lines = vec![(head.to_string(), ink(Ink::Gold))];
    for text in body {
        lines.extend(
            ui::wrap(text, TIP_CHARS)
                .into_iter()
                .map(|l| (l, ink(Ink::Bone))),
        );
    }
    lines
}

/// What one point more or less in attribute `i` changes, as the table writes a change
/// (`build.preview`): every number that moves, the pools too.
fn weighed(v: &SheetView<'_>, choice: Choice, i: usize, by: i8) -> Vec<String> {
    let points = choice.attributes.as_array()[i];
    let to = with(choice, i, points.saturating_add_signed(by));
    let before = Numbers::of(&choice.build(v.pack, v.build), v);
    let after = Numbers::of(&to.build(v.pack, v.build), v);
    before
        .all()
        .zip(after.all())
        .filter(|(a, b)| a.value != b.value)
        .map(|(a, b)| {
            say(
                W::BuildPreview,
                &[
                    ("name", a.name.into()),
                    ("from", a.value.as_str().into()),
                    ("to", b.value.as_str().into()),
                ],
            )
        })
        .collect()
}

impl MyCharacter {
    /// Why no control of the tab may be pressed now; `None`: they are live. (A bound
    /// character has no controls at all: `SheetView::bound`.)
    fn why_off(v: &SheetView<'_>, link: &BuildLink) -> Option<&'static str> {
        if !v.alive {
            return Some(w(W::UiMeDead));
        }
        link.why_off(v.now)
    }

    pub(super) fn me<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        inner: Rect,
        v: &SheetView<'_>,
        link: &mut BuildLink,
    ) {
        let s = ui.scale;
        let (choice, build) = shown(v, link);
        let off = MyCharacter::why_off(v, link);
        let mut col = Column::new(inner, 0.0);
        strip(ui, &mut col, v);
        col.take(3.0 * s);
        notice(ui, col.take(ui.line_of(Style::Small)), v, link, off);
        col.take(5.0 * s);
        let pools_at = col.take_bottom(ui.line_of(Style::Text) + 6.0 * s);
        let mut body = col.rest();
        let right = body.cut_right(ELEMENTS_WIDE * s);
        body.cut_right(12.0 * s);
        let mut pressed = self.points(ui, body, v, choice, &build, off);
        let picked = self.elements(ui, right, v, choice, off);
        pressed.to = pressed.to.or(picked);
        pools(ui, pools_at, v, choice, pressed.weighed);
        if let Some(to) = pressed.to.filter(|_| off.is_none() && !v.bound()) {
            link.change(to, v.build);
        }
    }

    /// The five attributes (the left of the tab): the points left to place, a row each,
    /// what the mark on a bar is, and the two presses that place all thirty at once.
    fn points<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        area: Rect,
        v: &SheetView<'_>,
        choice: Choice,
        build: &Build,
        off: Option<&str>,
    ) -> Pressed {
        let s = ui.scale;
        let floors = build.floors(v.pack);
        let left = Attributes::FREE_POINTS.saturating_sub(choice.attributes.spent(floors));
        let mut col = Column::new(area, 0.0);
        let head = col.take(ui.line_of(Style::Text) + 2.0 * s);
        ui.text(Style::Text, Ink::Gold, head.x, head.y, w(W::UiMePoints));
        let placed = match left {
            0 => say(W::BuildPointsDone, &[("n", Attributes::FREE_POINTS.into())]),
            n => count(P::BuildPointsLeft, n as i64, &[]),
        };
        let x = head.x + head.w - ui.measure(Style::Text, &placed);
        ui.text(Style::Text, Ink::Bone, x, head.y, &placed);
        let mut pressed = Pressed {
            to: None,
            weighed: None,
            live: Vec::new(),
        };
        let numbers = Numbers::of(build, v);
        let names = describe::attribute_rows(choice.attributes);
        let name_w = names
            .iter()
            .map(|row| ui.measure(Style::Text, row.name))
            .fold(0.0, f32::max)
            + 6.0 * s;
        // The rows as far apart as the column allows (the mockup's 29 dots, a little more
        // where there is room), the note and the two presses right under them.
        let said = say(W::UiMeBaseNote, &[("body", v.body_name().into())]);
        let lines = ui::wrap_measured(&said, col.rest().w, |t| ui.measure(Style::Small, t)).len();
        let note_h = lines.max(1) as f32 * ui.line_of(Style::Small) + 8.0 * s;
        let under = note_h + ui.button_height();
        let pitch = ((col.rest().h - under) / 5.0).floor().min(32.0 * s);
        let rows = col.take(5.0 * pitch);
        let note = col.take(note_h);
        let buttons = col.take(ui.button_height());
        for (i, name) in names.iter().enumerate() {
            let at = Rect::new(rows.x, rows.y + i as f32 * pitch, rows.w, pitch);
            let cells = AttributeRow {
                i,
                name,
                name_w,
                left,
                floor: floors.as_array()[i],
                off,
            };
            cells.draw(ui, at, v, choice, &numbers, &mut pressed);
        }
        weigh(ui, v, choice, &mut pressed);
        let at = Rect::new(note.x, note.y + 3.0 * s, note.w, 0.0);
        ui.words(Style::Small, Ink::Dim, at, &said);
        if !v.bound() {
            let to = spreads(ui, buttons, v, choice, off);
            pressed.to = pressed.to.or(to);
        }
        pressed
    }

    /// The six elements (one or two, or none), the words of the one pointed at, and
    /// under them the control style.
    fn elements<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        area: Rect,
        v: &SheetView<'_>,
        choice: Choice,
        off: Option<&str>,
    ) -> Option<Choice> {
        let s = ui.scale;
        let mut col = Column::new(area, 0.0);
        let head = col.take(ui.line_of(Style::Text) + 2.0 * s);
        ui.text(Style::Text, Ink::Gold, head.x, head.y, w(W::UiMeElements));
        let names: Vec<&str> = choice.aspects.iter().map(element_name).collect();
        let held = match names[..] {
            [a] => say(W::ElementscreenOne, &[("a", a.into())]),
            [a, b] => say(W::ElementscreenTwo, &[("a", a.into()), ("b", b.into())]),
            _ => w(W::ElementscreenNone).to_string(),
        };
        let x = head.x + head.w - ui.measure(Style::Text, &held);
        ui.text(Style::Text, Ink::Bone, x, head.y, &held);
        let side = 34.0 * s;
        let boxes = col.take(side + ui.line());
        let pitch = boxes.w / Element::ALL.len() as f32;
        let pointed: Cell<Option<Element>> = Cell::new(None);
        let mut to = None;
        for (n, e) in Element::ALL.into_iter().enumerate() {
            let at = Rect::new(
                (boxes.x + n as f32 * pitch + (pitch - side) * 0.5).round(),
                boxes.y,
                side,
                boxes.h,
            );
            let on = choice.aspects.contains(e);
            if v.bound() {
                // The record of a build: the pictures, the held ones lit, nothing to press.
                picture(ui, at, e, on);
                continue;
            }
            let why = off
                .or_else(|| (!on && choice.aspects.count() >= 2).then(|| w(W::ElementscreenMost)));
            // The words of an element stand in the box under the pictures, not beside the
            // pointer: the tip's hook says which one is pointed at.
            let tip = || {
                pointed.set(Some(e));
                TipLines::new()
            };
            let id = Id::of("sheet.element", e.name());
            if ui.picture_box(id, at, &icon_of(e), element_name(e), on, why, &tip) {
                to = Some(Choice {
                    aspects: Aspects(choice.aspects.0 ^ Aspects::one(e).0),
                    ..choice
                });
            }
        }
        self.element = pointed.get().or(self.element);
        let said = self.element.or_else(|| choice.aspects.iter().next());
        col.take(3.0 * s);
        let bar = said.filter(|e| choice.aspects.contains(*e));
        let bar = bar.map(|e| on_bar(v, e));
        let room = col.take(5.0 * ui.line_of(Style::Small) + 9.0 * s);
        element_words(ui, room, said, bar.as_deref());
        col.take(6.0 * s);
        to.or(style(ui, col.rest(), v, choice, off))
    }
}

/// The strip (paper: the game speaking): whether the build is bound, and what that means.
fn strip<C: Canvas>(ui: &mut Ui<'_, C>, col: &mut Column, v: &SheetView<'_>) {
    let s = ui.scale;
    let (tag, sentence) = match v.bound() {
        true => (w(W::BindingBound), w(W::BuildBound)),
        false => (w(W::BindingUnbound), w(W::UiMeStrip)),
    };
    let tag_w = ui.measure(Style::Head, tag) + 8.0 * s;
    let line = ui.line_of(Style::Text);
    let room = col.rest().w - 16.0 * s - tag_w;
    let lines = ui::wrap_measured(sentence, room, |t| ui.measure(Style::Text, t)).len();
    let high = (lines.max(1) as f32 * line).max(ui.line_of(Style::Head)) + 8.0 * s;
    let inner = ui.paper(col.take(high));
    // In the middle by their capitals: a line's own height has the gap under it.
    let capitals = |ui: &Ui<'_, C>, style| {
        let has = |face| ui.canvas.has_face(face);
        let (face, part) = ui::face_of(style, has(FaceId::Text), has(FaceId::Title));
        ui.canvas.metrics(face).1 * (s * part).max(1.0)
    };
    let head_y = inner.y + ((inner.h - capitals(ui, Style::Head)) * 0.5).round();
    ui.text(Style::Head, Ink::Bone, inner.x + 2.0 * s, head_y, tag);
    let text_h = (lines.max(1) - 1) as f32 * line + capitals(ui, Style::Text);
    let at = Rect::new(
        inner.x + 2.0 * s + tag_w,
        inner.y + ((inner.h - text_h) * 0.5).round(),
        room,
        0.0,
    );
    ui.words(Style::Text, Ink::Dim, at, sentence);
    ui.set_ground(Ground::Wood);
}

/// The line under the strip: the zone's answer to the last change (a refusal in red,
/// until the next press), that a change is on its way, why the controls are off, or,
/// with nothing to say, where and when this build is bound.
fn notice<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    v: &SheetView<'_>,
    link: &BuildLink,
    off: Option<&str>,
) {
    let (said, ink) = match (link.said(), off) {
        _ if v.bound() => (w(W::BindingBoundLine), Ink::Dim),
        (Some((said, true)), _) => (said, Ink::Bad),
        (_, Some(why)) => (why, Ink::Gold),
        (Some((said, false)), _) if !link.changing() => (said, Ink::Good),
        _ if link.changing() => (w(W::UiMeChanging), Ink::Dim),
        _ if v.costume => (w(W::UiMeCostume), Ink::Gold),
        _ => (w(W::UiMeToBind), Ink::Dim),
    };
    ui.text(Style::Small, ink, r.x, r.y, said);
}

/// What a point would change, said beside the plus or the minus that would place or free
/// it: under the pointer once it rests there, else beside the one that has the keyboard.
/// The pointer's tips are asked for first and by ids of their own (of two tips the first
/// asked for in a frame is the one shown, and a tip asked for by a button's own id is
/// raised by the keyboard too): a button pressed with the mouse keeps the keyboard, and
/// its tip must not stand in the way of the one the pointer is on.
fn weigh<C: Canvas>(ui: &mut Ui<'_, C>, v: &SheetView<'_>, choice: Choice, pressed: &mut Pressed) {
    let live = std::mem::take(&mut pressed.live);
    for pointer in [true, false] {
        for (i, by, button) in &live {
            let (i, by) = (*i, *by);
            let (part, head, side) = match by {
                1 => ("plus", W::UiMeOneMore, Side::Right),
                _ => ("minus", W::UiMeOneLess, Side::Left),
            };
            let own = Id::of(Id::of("sheet.points", ATTRIBUTES[i].0), part);
            // (The keyboard's tip stands at the button's far edge, where no pointer is:
            // the pointer's own was asked for above.)
            let (id, subject) = match (pointer, by) {
                (true, _) => (Id::of(&own, "tip"), *button),
                (false, 1) => (own, Rect::new(button.x + button.w, button.y, 0.0, button.h)),
                (false, _) => (own, Rect::new(button.x, button.y, 0.0, button.h)),
            };
            ui.tip_on(&id, subject, side, || {
                pressed.weighed = Some((i, by));
                let lines = weighed(v, choice, i, by);
                let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                tip_of(w(head), &lines)
            });
        }
    }
}

/// One attribute's row: its name, its points between a minus and a plus, the bar with the
/// body's base marked, and the numbers it moves.
struct AttributeRow<'r> {
    i: usize,
    name: &'r Stat,
    name_w: f32,
    /// Points left to place.
    left: u32,
    floor: u8,
    off: Option<&'r str>,
}

impl AttributeRow<'_> {
    fn draw<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        at: Rect,
        v: &SheetView<'_>,
        choice: Choice,
        numbers: &Numbers,
        pressed: &mut Pressed,
    ) {
        let s = ui.scale;
        let (i, (key, each)) = (self.i, ATTRIBUTES[self.i]);
        let points = choice.attributes.as_array()[i];
        let mut row = Row::new(at, 0.0);
        let name_at = row.take(self.name_w);
        let text_y = at.y + ((at.h - ui.line_of(Style::Text)) * 0.5).round();
        ui.text(Style::Text, Ink::Bone, name_at.x, text_y, self.name.name);
        let label = Rect::new(name_at.x, at.y, name_at.w, at.h);
        ui.tip_on(&Id::of("sheet.attribute", key), label, Side::Below, || {
            tip_of(self.name.name, &[self.name.tip, w(each)])
        });
        let side = 20.0 * s;
        let stepper = row.take(66.0 * s).centre_in(66.0 * s, side);
        let id = Id::of("sheet.points", key);
        if v.bound() {
            let x =
                stepper.x + ((stepper.w - ui.measure(Style::Head, &self.name.value)) * 0.5).round();
            let y = at.y + ((at.h - ui.line_of(Style::Head)) * 0.5).round();
            ui.text(Style::Head, Ink::Bone, x, y, &self.name.value);
        } else {
            let at_base = say(W::BuildAtBase, &[("body", v.body_name().into())]);
            let minus = self
                .off
                .or((points <= self.floor).then_some(at_base.as_str()));
            let plus = self.off.or((self.left == 0).then(|| w(W::BuildNoPoints)));
            let step = ui.stepper(&id, stepper, &self.name.value, minus, plus);
            if step != 0 {
                pressed.to = Some(with(choice, i, points.saturating_add_signed(step as i8)));
            }
            // The sides that are on weigh their point in a tip (`weigh`).
            if minus.is_none() {
                let button = Rect::new(stepper.x, stepper.y, side, side);
                pressed.live.push((i, -1, button));
            }
            if plus.is_none() {
                let button = Rect::new(stepper.x + stepper.w - side, stepper.y, side, side);
                pressed.live.push((i, 1, button));
            }
        }
        row.take(6.0 * s);
        let bar = row.take(46.0 * s).centre_in(46.0 * s, 12.0 * s);
        let most = choice
            .attributes
            .as_array()
            .iter()
            .fold(BAR_POINTS, |most, p| most.max(*p as f32));
        let gold = ui::palette::GOLD;
        ui.meter(
            bar,
            "",
            points as f32 / most,
            "",
            gold,
            Some(self.floor as f32 / most),
        );
        row.take(6.0 * s);
        self.moved(ui, row.rest(), v, choice, numbers);
    }

    /// The numbers this attribute moves (found by asking `gm-core` for the build with the
    /// attribute at its least and at its most: no table of effects stands here), two at
    /// most, each with what it means beside it on rest.
    fn moved<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        at: Rect,
        v: &SheetView<'_>,
        choice: Choice,
        numbers: &Numbers,
    ) {
        let i = self.i;
        let ends = [Attributes::MIN, Attributes::MAX]
            .map(|points| Numbers::of(&with(choice, i, points).build(v.pack, v.build), v));
        let moved: Vec<&Stat> = numbers
            .stats
            .iter()
            .zip(ends[0].stats.iter().zip(&ends[1].stats))
            .filter(|(_, (least, most))| least.value != most.value)
            .map(|(now, _)| now)
            .take(2)
            .collect();
        let line = ui.line_of(Style::Small);
        let top = at.y + ((at.h - line * moved.len() as f32) * 0.5).round();
        for (n, stat) in moved.into_iter().enumerate() {
            let y = top + n as f32 * line;
            let name_w = ui.text(Style::Small, Ink::Dim, at.x, y, stat.name);
            let x = at.x + name_w + 3.0 * ui.scale;
            let value_w = ui.text(Style::Small, Ink::Bone, x, y, &stat.value);
            let said = Rect::new(at.x, y, x + value_w - at.x, line);
            let id = Id::of(
                Id::of("sheet.stat", ATTRIBUTES[i].0),
                if n == 0 { "a" } else { "b" },
            );
            ui.tip_on(&id, said, Side::Below, || tip_of(stat.name, &[stat.tip]));
        }
    }
}

/// The two presses that place all thirty points: as the body suggests (where the
/// character began), and every point back in hand.
fn spreads<C: Canvas>(
    ui: &mut Ui<'_, C>,
    at: Rect,
    v: &SheetView<'_>,
    choice: Choice,
    off: Option<&str>,
) -> Option<Choice> {
    let s = ui.scale;
    let body = v.build.body_def(v.pack)?;
    let mut row = Row::new(at, 6.0 * s);
    let mut to = None;
    for (id, words, attributes, tip) in [
        (
            id!("sheet.suggested"),
            w(W::BuildSuggested),
            body.suggested,
            W::UiMeSuggestedTip,
        ),
        (
            id!("sheet.reset"),
            w(W::BuildReset),
            body.floors,
            W::UiMeResetTip,
        ),
    ] {
        let r = row.take(ui.measure(Style::Text, words) + 20.0 * s);
        // (A tip of its own id: the pointer's alone, not the keyboard's a press leaves.)
        let tip_id = Id::of(&id, "tip");
        if ui.button_or(id, r, words, off) {
            to = Some(Choice {
                attributes,
                ..choice
            });
        }
        if off.is_none() {
            let said = say(tip, &[("body", v.body_name().into())]);
            ui.tip_on(&tip_id, r, Side::Above, || tip_of(words, &[&said]));
        }
    }
    to
}

fn element_name(e: Element) -> &'static str {
    find("element", e.name(), "name").unwrap_or("")
}

fn icon_of(e: Element) -> String {
    format!("elem_{}", e.name())
}

/// An element of a bound build: its picture and its name, lit when the build holds it.
fn picture<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, e: Element, on: bool) {
    let side = at.w;
    let state = match on {
        true => ui::IconState::Ready,
        false => ui::IconState::Off,
    };
    ui.icon(
        Rect::new(at.x, at.y, side, side),
        Some(&icon_of(e)),
        "spell",
        state,
    );
    let name = element_name(e);
    let x = at.x + ((side - ui.measure(Style::Text, name)) * 0.5).round();
    let ink = if on { Ink::Gold } else { Ink::Off };
    ui.text(Style::Text, ink, x, at.y + side + ui.scale, name);
}

/// What an element the build holds is to its own bar: the names of the blows and skills made
/// of it (one not earned yet is on the bar too, locked), or that there is none. A man with an
/// axe who reads what Ground spells do and what hurts him more would take it for a mere
/// weakness (PLAY-A, A-15).
fn on_bar(v: &SheetView<'_>, e: Element) -> String {
    let worn = v.worn;
    let cells = [
        Some(worn.primary.unwrap_or(v.build.primary)),
        Some(worn.secondary.unwrap_or(v.build.secondary)),
        worn.spell,
        worn.signature,
    ];
    let mut names: Vec<&str> = Vec::new();
    for def in cells
        .into_iter()
        .flatten()
        .filter_map(|i| v.pack.abilities.get(i as usize))
        .filter(|def| def.aspect == Some(e))
    {
        let name = find("ability", &def.key, "name").unwrap_or(&def.ability.name);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    match names.is_empty() {
        true => w(W::ElementscreenOffBar).to_string(),
        false => say(
            W::ElementscreenOnBar,
            &[("list", names.join(", ").as_str().into())],
        ),
    }
}

/// The words of an element in the box under the pictures: what it is like, what its
/// spells hit harder, what whoever holds it takes more and less from (the matrix is
/// `gm-core`'s), and, held, what it is to this build's own bar.
fn element_words<C: Canvas>(
    ui: &mut Ui<'_, C>,
    at: Rect,
    e: Option<Element>,
    on_bar: Option<&str>,
) {
    let s = ui.scale;
    let inner = ui.inset(at);
    let room = Rect::new(inner.x + 4.0 * s, inner.y + 2.0 * s, inner.w - 8.0 * s, 0.0);
    let Some(e) = e else {
        ui.words(Style::Small, Ink::Dim, room, w(W::ElementscreenHover));
        return;
    };
    let list = |which: &dyn Fn(Element) -> bool| -> String {
        let names: Vec<&str> = Element::ALL
            .into_iter()
            .filter(|o| which(*o))
            .map(element_name)
            .collect();
        names.join(", ")
    };
    let line = ui.line_of(Style::Small);
    let name_w = ui.text(Style::Small, Ink::Gold, room.x, room.y, element_name(e));
    let like = find("element", e.name(), "line").unwrap_or("");
    ui.text(
        Style::Small,
        Ink::Dim,
        room.x + name_w + 5.0 * s,
        room.y,
        like,
    );
    let strong = list(&|o| element_mult(e, o) >= BEATS);
    let more = list(&|o| element_mult(o, e) >= BEATS);
    let less = list(&|o| element_mult(o, e) <= RESISTED);
    let strong = say(
        W::ElementscreenStrong,
        &[
            ("element", element_name(e).into()),
            ("list", strong.as_str().into()),
        ],
    );
    let takes = say(
        W::ElementscreenTakes,
        &[("a", more.as_str().into()), ("b", less.as_str().into())],
    );
    let mut y = room.y + line;
    // (A line's own gap under it may lie on the box's edge.)
    let foot = at.y + at.h + 3.0 * s;
    for (ink, said) in [
        (Ink::Gold, on_bar),
        (Ink::Bone, Some(takes.as_str())),
        (Ink::Bone, Some(strong.as_str())),
    ] {
        let Some(said) = said else { continue };
        // (Under fingers the lines wrap: what the box has no room for is left out, and the
        // last is what its spells do to others.)
        let lines = ui::wrap_measured(said, room.w, |t| ui.measure(Style::Small, t)).len();
        if y + lines as f32 * line > foot {
            break;
        }
        let at = Rect::new(room.x, y, room.w, 0.0);
        y += ui.words(Style::Small, ink, at, said);
    }
}

/// The control style: its name, the three to choose from (off with the reason in a
/// fight; the name alone when bound), and what the picked one is like.
fn style<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    v: &SheetView<'_>,
    choice: Choice,
    off: Option<&str>,
) -> Option<Choice> {
    let s = ui.scale;
    let mut col = Column::new(area, 0.0);
    ui.rule(col.take(5.0 * s));
    let head = col.take(ui.line_of(Style::Text) + 2.0 * s);
    ui.text(Style::Text, Ink::Gold, head.x, head.y, w(W::UiMeStyle));
    let name = super::window::style_name(choice.mode);
    let x = head.x + head.w - ui.measure(Style::Text, name);
    ui.text(Style::Text, Ink::Bone, x, head.y, name);
    let options = STYLES.map(|(mode, key)| (key, super::window::style_name(mode)));
    let mut at = STYLES
        .iter()
        .position(|(m, _)| *m == choice.mode)
        .unwrap_or(0);
    let mut to = None;
    if !v.bound() {
        let row = col.take(ui.button_height() + 2.0 * s);
        let row = Rect::new(row.x, row.y, row.w, ui.button_height());
        match off {
            // (The kit's segmented choice has no off state: three buttons that say why.)
            Some(why) => {
                for ((key, words), r) in options.iter().zip(Row::new(row, 0.0).split(3)) {
                    ui.button_or(Id::of("sheet.style", key), r, words, Some(why));
                }
            }
            None => {
                if ui.segmented(&id!("sheet.style"), row, &options, &mut at) {
                    to = Some(Choice {
                        mode: STYLES[at].0,
                        ..choice
                    });
                }
            }
        }
        col.take(2.0 * s);
    }
    let like = crate::words::style_line(choice.mode, ui.touch);
    let rest = col.rest();
    let used = ui.words(
        Style::Small,
        Ink::Dim,
        Rect::new(rest.x, rest.y, rest.w, 0.0),
        &like,
    );
    if !v.bound() {
        let at = Rect::new(rest.x, rest.y + used, rest.w, 0.0);
        let note = w(match ui.touch {
            true => W::UiMeStyleNoteTouch,
            false => W::UiMeStyleNote,
        });
        // (Not over the pools' row, which a phone's lines reach.)
        let lines = ui::wrap_measured(note, rest.w, |t| ui.measure(Style::Small, t)).len();
        if used + lines as f32 * ui.line_of(Style::Small) <= rest.h + 3.0 * s {
            ui.words(Style::Small, Ink::Dim, at, note);
        }
    }
    to
}

/// What it comes to: the three pools, each with what it means on rest; while a plus or a
/// minus shows its tip, what the point would make of each.
fn pools<C: Canvas>(
    ui: &mut Ui<'_, C>,
    at: Rect,
    v: &SheetView<'_>,
    choice: Choice,
    weighed: Option<(usize, i8)>,
) {
    let s = ui.scale;
    ui.rule(Rect::new(at.x, at.y, at.w, s));
    let y = at.y + 5.0 * s;
    let now = Numbers::of(&choice.build(v.pack, v.build), v);
    let then = weighed.map(|(i, by)| {
        let points = choice.attributes.as_array()[i].saturating_add_signed(by);
        Numbers::of(&with(choice, i, points).build(v.pack, v.build), v)
    });
    let mut x = at.x + ui.text(Style::Text, Ink::Gold, at.x, y, w(W::UiMePools)) + 14.0 * s;
    for (n, pool) in now.pools.iter().enumerate() {
        let from = x;
        x += ui.text(Style::Text, Ink::Dim, x, y, pool.name) + 5.0 * s;
        x += ui.text(Style::Text, Ink::Bone, x, y, &pool.value);
        let to = then.as_ref().and_then(|t| t.pools.get(n));
        if let Some(to) = to.filter(|to| to.value != pool.value) {
            x += ui.text(
                Style::Text,
                Ink::Good,
                x + 4.0 * s,
                y,
                &format!("→ {}", to.value),
            ) + 4.0 * s;
        }
        let said = Rect::new(from, y, x - from, ui.line_of(Style::Text));
        let id = Id::n("sheet.pool", n);
        ui.tip_on(&id, said, Side::Above, || tip_of(pool.name, &[pool.tip]));
        x += 16.0 * s;
    }
}
