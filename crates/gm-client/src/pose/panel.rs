//! The bench's own screen, drawn with the client's toolkit: what is set at the top, its
//! numbers at the right, the time line at the bottom, the bodies in what is left. Everything
//! a key does has a button too, and says its key.

use winit::keyboard::KeyCode;

use super::bodies::{GRAZE, PLACES};
use super::chooser::{Asks, Chooser};
use super::desk::{Desk, Param, What};
use super::plays::Kind;
use super::points;
use super::speed;
use super::stage;
use super::strip;
use super::timeline;
use super::verdict::News;
use super::view::{Camera, View};
use crate::id;
use crate::ui::{
    BUTTON, Canvas, EDGE, FAINT, FOCUS, Field, Id, Ink, Key, LAYER_INK, LAYER_PLATES, PICKED, Rect,
    Row, Style, TEXT, Ui, UiInput, UiState, WELL,
};

/// The bars at the top and at the bottom and the panel at the right, in dots.
const TOP: f32 = 34.0;
const BOTTOM: f32 = 128.0;
const RIGHT: f32 = 232.0;
/// A movement's ten numbers leave room for more words under them in so many dots.
const ROOMY: f32 = 400.0;

/// The bars' own wood: nothing of the bodies shows through it.
pub const BAR: [f32; 4] = {
    let [r, g, b, _] = crate::ui::PLATE;
    [r, g, b, 1.0]
};

/// The room the camera's buttons take at the left of the bodies, and the bodies' names under
/// them.
const VIEWS: f32 = 120.0;
const NAMES: f32 = 32.0;

/// Beside a film: over it its buttons, under it its words, at its sides wood; the least width
/// its buttons take, and what is left to the bodies' names.
const FILM_TOP: f32 = 50.0;
const FILM_LOW: f32 = 30.0;
const FILM_SIDE: f32 = 6.0;
const FILM_LEAST: f32 = 160.0;
const BODIES: f32 = 384.0;

/// The colour of the bodies' lanes under the time line: a guide to where, and red only where
/// the build refuses the weapon.
const LANE: [f32; 4] = [0.30, 0.42, 0.55, 1.0];
const LANE_BAD: [f32; 4] = [0.90, 0.10, 0.05, 1.0];

/// What the hand holds on the panel, between frames.
#[derive(Default)]
pub struct Panel {
    /// The time line is dragged, or a moment on it, from where.
    scrubs: bool,
    moves: Option<(usize, f32, bool)>,
    /// The field that is written in, and what is in it.
    field: Option<(Param, String)>,
    /// The field that is written in is left at the end of this frame: what was written in
    /// the same frame is taken first.
    pub leaves: bool,
    /// The list that is open over the bodies.
    pub list: Option<Chooser>,
    /// The numbers at the right, where the window has not the height for all of them.
    numbers: Scrolled,
    /// What of a whole-body take's time line is in the hand, and of an own movement's.
    held: stage::Held,
    key: timeline::Held,
}

/// Numbers that are higher than their place: scrolled by the wheel over them, by the bar at
/// their right, and by whoever lights another number with a key.
#[derive(Default)]
struct Scrolled {
    /// How far down, and how high all of them were when they were last drawn, in pixels.
    by: f32,
    high: f32,
    /// What of the frame they are seen in: a press beside it is not theirs.
    sight: Option<Rect>,
    /// The bar is in the hand, and where on its knob.
    held: Option<f32>,
    /// What they were of, and which of them was lit: another one that a key lit is brought
    /// into sight.
    of: Option<What>,
    lit: Option<Param>,
}

impl Scrolled {
    /// The pointer is on `r`, and on what is seen of it.
    fn over(&self, r: Rect, input: &UiInput) -> bool {
        r.contains(input.cursor) && self.sight.is_none_or(|v| v.contains(input.cursor))
    }
}

/// What is written in a number's field, as a number.
fn number(text: &str) -> Option<f32> {
    let v = text.trim().replace(',', ".").parse::<f32>().ok()?;
    v.is_finite().then_some(v)
}

pub fn words_of(key: &str) -> String {
    let mut out = key.replace('_', " ");
    if let Some(first) = out.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    out
}

/// A number with one decimal at the most.
fn short(v: f32) -> String {
    let v = (v * 10.0).round() / 10.0 + 0.0;
    format!("{v}")
}

/// Which of a movement's moments the numbers are of.
fn title_of(desk: &Desk) -> String {
    match desk.on_key() {
        Some(key) => format!("Moment {} of {}", key + 1, desk.keys().len()),
        None => "No moment".into(),
    }
}

/// Between which two moments the numbers are the path's.
fn between(desk: &Desk) -> String {
    let now = desk.moment();
    let before = desk.keys().iter().filter(|k| k.t < now).count();
    match before {
        0 => "before moment 1".into(),
        n if n == desk.keys().len() => format!("after moment {n}"),
        n => format!("between moments {n} and {}", n + 1),
    }
}

/// One of many, between the one before it and the one after (`<id>.minus`, `<id>.plus`).
fn choose<C: Canvas>(ui: &mut Ui<'_, C>, id: &Id, r: Rect, name: &str) -> i32 {
    let side = r.h;
    let before = Rect::new(r.x, r.y, side, side);
    let after = Rect::new(r.x + r.w - side, r.y, side, side);
    let (style, w) = (Style::Head, ui.measure(Style::Head, name));
    let y = r.y + (r.h - ui.line_of(style)) * 0.5 + 3.0 * ui.scale;
    let x = r.x + ((r.w - w) * 0.5).max(side);
    ui.text(style, Ink::Bone, x.round(), y.round(), name);
    let back = ui.button(Id::of(id, "minus"), before, "‹");
    let on = ui.button(Id::of(id, "plus"), after, "›");
    i32::from(on) - i32::from(back)
}

/// A button with the key that does the same.
pub fn keyed<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: Id,
    r: Rect,
    words: &str,
    cap: &str,
    on: bool,
) -> bool {
    let off = if on { None } else { Some("") };
    ui.button_key(&id, r, words, cap, off)
}

impl Panel {
    /// The letters a frame brings a field that is written in: those of a number go on to it,
    /// and whoever wrote another is told.
    pub fn letters(text: &mut String, desk: &mut Desk) {
        let all = text.len();
        text.retain(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'));
        if text.len() != all {
            desk.say(
                "Only a number goes here: digits, a point or a comma, a minus",
                true,
            );
        }
    }

    /// A key that goes down while a list is open: the list's, and nobody else's. What the
    /// bench itself does by Ctrl (save, undo) closes it first.
    pub fn listens(
        &mut self,
        code: KeyCode,
        shift: bool,
        ctrl: bool,
        text: &str,
        input: &mut UiInput,
    ) -> bool {
        if self.list.is_none() {
            return false;
        }
        if ctrl && matches!(code, KeyCode::KeyS | KeyCode::KeyZ | KeyCode::KeyY) {
            // (A name that is being written is taken first, then it is saved.)
            if let Some(list) = self.list.as_mut().filter(|l| l.names()) {
                if code != KeyCode::KeyS {
                    list.wrong = Some("Enter makes it, Esc throws the name away".into());
                    return true;
                }
                list.takes = true;
                return false;
            }
            self.list = None;
            self.leaves = true;
            return false;
        }
        match crate::app::toolkit_key(Some(code), shift, ctrl) {
            Some(key) => input.keys.push(key),
            None if ctrl && code == KeyCode::KeyA => input.keys.push(Key::PickAll),
            None if ctrl => {}
            None => input.text += text,
        }
        true
    }

    /// The field that is written in is left: what stands in it was taken letter by letter,
    /// and what is no number is said.
    fn leave(&mut self, desk: &mut Desk) {
        let Some((param, text)) = self.field.take() else {
            return;
        };
        desk.let_go();
        if !text.trim().is_empty() && number(&text).is_none() {
            let name = param.name();
            desk.say(
                format!("\u{201c}{text}\u{201d} is no number: {name} is not changed by it"),
                true,
            );
        }
    }

    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        camera: &mut Camera,
        saved: bool,
    ) {
        let s = ui.scale;
        let (w, h) = ui.size();
        if input.released || input.pressed {
            desk.let_go();
        }
        // (What is written into a field is one step, as a pull at a slider is.)
        desk.pulled = input.down || self.field.is_some();
        let free = free_of((w, h), s);
        // (Beside the picture there is wood: nothing of it is behind a button.)
        let picture = picture_of(free, s);
        let column = column_of(free, s, desk.film_size());
        ui.canvas.layer(LAYER_PLATES);
        if let Some(c) = column {
            (ui.canvas).rect(c.x, c.y, c.w, c.h, BAR);
        }
        let high = free.h - picture.h;
        (ui.canvas).rect(free.x, free.y, free.w - picture.w, free.h, BAR);
        (ui.canvas).rect(picture.x, picture.y + picture.h, picture.w, high, BAR);
        let films = self.top(ui, desk, Rect::new(0.0, 0.0, w, TOP * s));
        let under = Rect::new(0.0, TOP * s, free.w, strip::HIGH * s);
        let alone = desk.alone();
        let asks = match alone {
            true => {
                stage::strip(ui, desk, under);
                None
            }
            false if desk.poses() => points::strip(ui, desk, under),
            false => strip::frame(ui, desk, under),
        };
        if let Some(list) = strip::opened(asks.or(films), desk) {
            // (The field that was written in is left; the list's own has the letters.)
            self.leave(desk);
            self.list = Some(list);
        } else if let Some(list) = self.list.take() {
            self.list = list.frame(ui, input, desk, free);
            // (The keys that waited for a name are done now that it is taken.)
            self.leaves |= self.list.is_none();
        }
        let right = Rect::new(w - RIGHT * s, TOP * s, RIGHT * s, h - (TOP + BOTTOM) * s);
        let low = Rect::new(0.0, h - BOTTOM * s, w, BOTTOM * s);
        // (A take of the whole body has no numbers, and its time line is the film's. It may have
        // been opened or closed by this very frame.)
        if desk.alone() {
            stage::told(ui, desk, right);
            stage::bottom(ui, input, desk, low, &mut self.held);
        } else if desk.poses() {
            match desk.sets_speed() {
                true => self.numbers(ui, input, desk, right),
                false => self.posed_side(ui, input, desk, right),
            }
            // (What was pressed there may have taken it away.)
            timeline::bottom(ui, input, desk, low, &mut self.key);
        } else {
            self.numbers(ui, input, desk, right);
            self.bottom(ui, input, desk, low);
        }
        // (Under an open list there is nothing to press.)
        if self.list.is_none() {
            views(ui, camera, desk, free);
            names(ui, desk, bodies_of(free, s, desk.film_size()));
            if let Some(column) = column_of(free, s, desk.film_size()) {
                film(ui, desk, column);
            }
            if desk.poses() && !saved {
                points::draw(ui, input, desk, bodies_of(free, s, desk.film_size()));
            }
        }
        if let Some(turn) = desk.turns_as_filmed() {
            camera.as_filmed(turn);
        }
        if saved && !alone {
            let r = Rect::new(
                free.x + free.w * 0.5 - 90.0 * s,
                free.y + 8.0 * s,
                180.0 * s,
                20.0 * s,
            );
            ui.canvas.layer(LAYER_PLATES);
            ui.canvas.rect(r.x, r.y, r.w, r.h, BUTTON);
            ui.text(
                Style::Head,
                Ink::Gold,
                r.x + 12.0 * s,
                r.y + 3.0 * s,
                "As it was saved",
            );
        } else if desk.is_against() {
            let words = match alone {
                true => "The game's own".into(),
                false => format!("The game's own: {}", desk.film_is_of()),
            };
            let r = bodies_of(free, s, desk.film_size());
            let w = ui.measure(Style::Head, &words) + 24.0 * s;
            let at = Rect::new(r.x + (r.w - w) * 0.5, r.y + 8.0 * s, w, 20.0 * s);
            ui.canvas.layer(LAYER_PLATES);
            ui.canvas.rect(at.x, at.y, at.w, at.h, BUTTON);
            let ink = (at.x + 12.0 * s, at.y + 3.0 * s);
            ui.text(Style::Head, Ink::Gold, ink.0, ink.1, &words);
        }
        if std::mem::take(&mut self.leaves) {
            self.leave(desk);
            ui.focus(&id!("pose.nothing"));
        }
    }

    /// The weapon, and what of it is set.
    fn top<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> Option<Asks> {
        let s = ui.scale;
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
        let h = ui.button_height();
        let y = r.y + (r.h - h) * 0.5;
        let mut row = Row::new(Rect::new(8.0 * s, y, r.w - 16.0 * s, h), 8.0 * s);
        let hold = format!("Hold: {}", desk.hold);
        match choose(ui, &id!("pose.hold"), row.take(132.0 * s), &hold) {
            0 => {}
            by => desk.next_hold(by),
        }
        let weapon = words_of(&desk.weapon);
        match choose(ui, &id!("pose.weapon"), row.take(140.0 * s), &weapon) {
            0 => {}
            by => desk.next_weapon(by),
        }
        if desk.alone() {
            let at = row.take_right(100.0 * s);
            let films = ui.button(id!("pose.takes"), at, "Filmed takes");
            if films {
                desk.read_takes();
            }
            return films.then_some(Asks::Take);
        }
        let moving = row.take_right(130.0 * s);
        let mut running = usize::from(desk.running);
        let ways = [("stands", "Standing"), ("runs", "Running")];
        if ui.segmented(&id!("pose.legs"), moving, &ways, &mut running) {
            desk.run(running == 1);
        }
        // (Only where there are takes: without any the screen is what it was.)
        let films = desk.takes.any && {
            let at = row.take_right(100.0 * s);
            ui.button(id!("pose.takes"), at, "Filmed takes")
        };
        if films {
            desk.read_takes();
        }
        let mut whats = vec![
            (
                What::Fist,
                "fist".to_string(),
                "Grip in the fist".to_string(),
            ),
            (What::Carry, "carry".into(), "Carry".into()),
        ];
        whats.push((What::Guard, "guard".into(), "Guard".into()));
        let place = match desk.what {
            What::Blow(i) => i,
            _ => 0,
        };
        whats.push((What::Blow(place), "movement".into(), "Movement".into()));
        let named: Vec<(&str, &str)> = (whats.iter())
            .map(|(_, key, words)| (key.as_str(), words.as_str()))
            .collect();
        let mut picked = whats.iter().position(|w| w.0 == desk.what).unwrap_or(0);
        let room = row.rest();
        let wide = (named.len() as f32 * 96.0 * s).min(room.w);
        let at = Rect::new(room.x, room.y, wide, room.h);
        if ui.segmented(&id!("pose.what"), at, &named, &mut picked) {
            desk.set_what(whats[picked].0);
        }
        films.then_some(Asks::Take)
    }

    /// The numbers of what is picked, each as a slider, two small steps and a field. What is
    /// done with a movement's moments stands over them, always in sight; the numbers under it
    /// are scrolled where the window has not the height for all of them.
    fn numbers<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        r: Rect,
    ) {
        let s = ui.scale;
        let speed = desk.sets_speed();
        if let (What::Blow(_), true, false) = (desk.what, desk.keys().is_empty(), speed) {
            self.numbers = Scrolled::default();
            return recorded(ui, desk, r);
        }
        let title = match desk.what {
            _ if speed => speed::whole(desk),
            What::Fist => "Grip in the fist".to_string(),
            What::Carry => "Carry".into(),
            What::Guard => "Guard".into(),
            What::Blow(_) => title_of(desk),
        };
        let mut inner = ui.panel(r, "");
        speed::head(ui, desk, &mut inner, &title);
        let h = ui.button_height();
        // (What was pressed there is on the panel from the next frame on.)
        if speed {
            speed::over(ui, desk, &mut inner);
            if let Some(list) = speed::under(ui, desk, &mut inner) {
                self.leave(desk);
                self.list = Some(list);
            }
        } else if let What::Blow(_) = desk.what {
            let row = inner.cut_top(h + 6.0 * s);
            let row = Rect::new(row.x, row.y, row.w, h);
            let [a, b] = [0, 1].map(|i| Row::new(row, 6.0 * s).split(2)[i]);
            if keyed(ui, id!("pose.add"), a, "Add here", "N", true) {
                desk.add();
            }
            let off = desk.between().then_some("No moment stands at the cursor");
            if ui.button_key(&id!("pose.remove"), b, "Take out", "Del", off) {
                desk.remove();
            }
        }
        // The whole body by hand, before what the numbers can.
        points::make(ui, desk, &mut inner);
        if desk.poses() && !speed {
            return;
        }
        // A carry and a guard: whose they are, over their numbers and always in sight. One
        // of a hold is every weapon's of it; a weapon can have its own.
        if desk.shares() {
            let row = inner.cut_top(h + 4.0 * s);
            let row = Rect::new(row.x, row.y, row.w, h);
            let alone = format!("{} alone", words_of(&desk.weapon));
            let ways = [("hold", "As the others"), ("own", alone.as_str())];
            let mut own = usize::from(desk.own() == Some(true));
            if ui.segmented(&id!("pose.whose"), row, &ways, &mut own) {
                match own {
                    1 => desk.take_own(),
                    _ => desk.give_own(),
                }
            }
            let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
            let used = ui.words(Style::Small, Ink::Dim, at, &desk.words_of_whose());
            inner.cut_top(used + 6.0 * s);
        }
        // (The switch over it looks like a choice of what is set.)
        if desk.what == What::Carry && desk.running && desk.stance_row(false).is_some() {
            let words = "Standing and Running are ONE setting: what you change here is the \
                         standing one's too. The switch at the top only picks what you see.";
            let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
            let used = ui.words(Style::Small, Ink::Gold, at, words);
            inner.cut_top(used + 6.0 * s);
        }
        let high = ui.line() + 14.0 * s;
        let beside = if speed { ui.line_of(Style::Small) } else { 0.0 };
        let heading = ui.line() + 8.0 * s;
        // Where each number stands under the first, and the lit one's place among them.
        let (mut at, mut whose, mut lit) = (0.0, None, None);
        let mut rows = Vec::new();
        for param in desk.params().iter().filter(|p| p.is_the_skill_s() == speed) {
            let own = param.is_the_weapon_s();
            let named = desk.what == What::Fist && whose.replace(own) != Some(own);
            let top = at;
            at += if named { heading } else { 0.0 };
            rows.push((*param, named.then_some(own), top, at));
            at += high + beside + 2.0 * s;
            if *param == desk.param {
                lit = Some((top, at));
            }
        }
        let what = match desk.what {
            What::Blow(_) => What::Blow(usize::from(speed)),
            what => what,
        };
        let scrolled = &mut self.numbers;
        if scrolled.of.replace(what) != Some(what) {
            scrolled.by = 0.0;
        }
        let most = (scrolled.high - inner.h).max(0.0).round();
        if inner.contains(input.cursor) && input.wheel != 0.0 {
            scrolled.by -= input.wheel * 3.0 * ui.line();
        }
        // (A number that a key lit; one that was pressed is where the hand is.)
        if let Some((top, low)) = lit.filter(|_| scrolled.lit != Some(desk.param)) {
            scrolled.by = scrolled.by.min(top).max(low - inner.h);
        }
        let bar = if most > 0.0 { 8.0 * s } else { 0.0 };
        if most > 0.0 {
            let rail = Rect::new(inner.x + inner.w - 5.0 * s, inner.y, 5.0 * s, inner.h);
            let knob = (rail.h * rail.h / (rail.h + most))
                .max(12.0 * s)
                .min(rail.h);
            let way = (rail.h - knob).max(1.0);
            let _ = ui.pressed_on(&id!("pose.more"), rail, "More numbers");
            if input.pressed && rail.contains(input.cursor) {
                // (On the knob it is held where it is taken; beside it, the knob comes.)
                let on = input.cursor.1 - (rail.y + way * scrolled.by.clamp(0.0, most) / most);
                scrolled.held = Some(if (0.0..knob).contains(&on) {
                    on
                } else {
                    knob * 0.5
                });
            }
            if !input.down {
                scrolled.held = None;
            }
            if let Some(on) = scrolled.held {
                scrolled.by = (input.cursor.1 - on - rail.y) / way * most;
            }
            scrolled.by = scrolled.by.clamp(0.0, most).round();
            ui.canvas.layer(LAYER_PLATES);
            ui.canvas.rect(rail.x, rail.y, rail.w, rail.h, WELL);
            let ink = if scrolled.held.is_some() {
                FOCUS
            } else {
                FAINT
            };
            let y = (rail.y + way * scrolled.by / most).round();
            ui.canvas.layer(LAYER_INK);
            ui.canvas.rect(rail.x, y, rail.w, knob, ink);
        } else {
            (scrolled.by, scrolled.held) = (0.0, None);
        }
        let view = Rect::new(inner.x, inner.y, inner.w - bar, inner.h);
        let top = view.y - scrolled.by;
        scrolled.sight = Some(view);
        let mut used = 0.0;
        ui.clipped(view, |ui| {
            for (param, named, heads, y) in rows {
                // (The grip in the fist: whose each number is stands over it.)
                if let Some(own) = named {
                    let words = match own {
                        true => format!("Of the {} alone", words_of(&desk.weapon).to_lowercase()),
                        false => format!("Of every weapon of the hold: {}", desk.hold),
                    };
                    ui.text(
                        Style::Text,
                        Ink::Gold,
                        view.x,
                        top + heads + 4.0 * s,
                        &words,
                    );
                }
                let at = Rect::new(view.x, top + y, view.w, high);
                self.number(ui, input, desk, param, at);
                if speed {
                    let words = desk.beside_number(param);
                    ui.text(Style::Small, Ink::Dim, at.x, at.y + high + s, &words);
                }
            }
            let about = speed::told(desk);
            let own = points::told_of_make(desk);
            let own_told = format!(
                "Every weapon that plays it takes this way. {}",
                own.as_deref().unwrap_or_default()
            );
            let told = match desk.what {
                _ if speed => about.as_str(),
                What::Fist if desk.params().contains(&Param::Apart) => {
                    "Along the weapon: from its butt towards its head. The hands are apart by the \
                     shoulders' breadth (100%), and the second goes no farther than its own number."
                }
                What::Fist => "Along the weapon: from its butt towards its head.",
                What::Blow(_) if desk.keys().len() == 1 => "One moment is a pose, held to 2.00.",
                // (Where the window has not the height for it, the button says it alone.)
                What::Blow(_) if inner.h > ROOMY * s && own.is_some() => &own_told,
                What::Carry => {
                    "Where it is while nothing is done with it: standing, and running too (one \
                     setting for both)."
                }
                What::Guard if desk.params().is_empty() => {
                    "Everybody guards with it by a rule of the game's: there are no numbers here."
                }
                What::Guard => "Where it is held to guard and to parry.",
                What::Blow(_) => "Every weapon that plays it takes this way.",
            };
            let under = Rect::new(view.x, top + at + 4.0 * s, view.w, 0.0);
            // (What the build would refuse has the place of the words, as long as it stands.)
            let refused = match desk.what {
                What::Fist => refused(ui, desk, under),
                What::Carry | What::Guard => refused_with_it(ui, desk, under),
                What::Blow(_) => None,
            };
            let words = refused.unwrap_or_else(|| ui.words(Style::Small, Ink::Dim, under, told));
            used = at + 4.0 * s + words;
        });
        self.numbers.high = used;
        self.numbers.lit = Some(desk.param);
    }

    /// Nothing of the side is scrolled: a press anywhere on it is on what is seen.
    pub(super) fn sees_all_of(&mut self, r: Rect) {
        self.numbers = Scrolled {
            sight: Some(r),
            ..Scrolled::default()
        };
    }

    pub(super) fn number<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        param: Param,
        r: Rect,
    ) {
        let s = ui.scale;
        let shown = param.shown();
        if desk.param == param {
            ui.canvas.layer(LAYER_PLATES);
            let (x, y) = (r.x - 4.0 * s, r.y - 2.0 * s);
            ui.canvas.rect(x, y, r.w + 8.0 * s, r.h + 3.0 * s, PICKED);
        }
        if input.pressed && self.numbers.over(r, input) {
            desk.param = param;
        }
        let (field_w, side, gap) = (52.0 * s, 14.0 * s, 3.0 * s);
        let track = r.y + ui.line();
        let Some(value) = desk.get(param) else {
            if param != Param::Edge {
                return;
            }
            // An edge left to the wrist has no number until it is taken.
            ui.text(Style::Text, Ink::Dim, r.x, r.y, shown.words);
            let at = Rect::new(r.x, track, r.w, side);
            if ui.button(id!("pose.take_edge"), at, "Left to the wrist: set it") {
                desk.take_edge();
            }
            return;
        };
        if param == Param::When && desk.between() {
            // (No moment stands here to be moved in time: this is the cursor's place.)
            let words = format!("At {value:.2}, {}", between(desk));
            ui.text(Style::Text, Ink::Dim, r.x, r.y, &words);
            let words = "Change a number: a moment is made here.";
            ui.text(Style::Small, Ink::Gold, r.x, track, words);
            return;
        }
        let wide = r.w - field_w - 2.0 * side - 3.0 * gap;
        let mut moved = value;
        let said = match param {
            Param::When => format!("{value:.2}"),
            _ if param.is_seconds() => format!("{value:.2} s"),
            // (Their names take the line; the field has the number.)
            _ if param.is_the_weapon_s() || param.is_a_place().is_some() => String::new(),
            _ => format!("{}{}", short(value), shown.unit),
        };
        let slider = Rect::new(r.x, r.y, wide, r.h);
        let id = Id::of("pose.slider", shown.key);
        if ui.slider(
            id,
            slider,
            shown.words,
            &mut moved,
            desk.whole(param),
            &said,
        ) {
            desk.set(param, (moved / shown.step).round() * shown.step);
        }
        let mut x = r.x + wide + gap;
        for (part, mark, by) in [("pose.less", "−", -1.0), ("pose.more", "+", 1.0)] {
            let at = Rect::new(x, track, side, side);
            if ui.button(Id::of(part, shown.key), at, mark) {
                desk.nudge(param, by);
            }
            x += side + gap;
        }
        let at = Rect::new(x, r.y, field_w, r.h);
        self.written(ui, input, desk, param, at);
        if param == Param::Edge {
            // (Over the two steps and the field: the edge's way back.)
            let at = Rect::new(r.x + wide + gap, r.y - 1.0 * s, r.w - wide - gap, side - s);
            if ui.button(id!("pose.give_edge"), at, "To the wrist") {
                desk.give_edge();
            }
        }
    }

    /// A number written by hand: taken as it is written, letter by letter.
    fn written<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        param: Param,
        r: Rect,
    ) {
        let at = |v: f32| match param {
            Param::When => format!("{v:.2}"),
            _ if param.is_seconds() => format!("{v:.2}"),
            _ => short(v),
        };
        let now = desk.get(param).map_or(String::new(), at);
        let mut entered = false;
        if input.pressed {
            let here = self.numbers.over(r, input);
            match (&self.field, here) {
                (Some((p, _)), false) if *p == param => self.leave(desk),
                (Some((p, _)), true) if *p == param => {}
                (_, true) => {
                    self.field = Some((param, now.clone()));
                    entered = true;
                }
                _ => {}
            }
        }
        let mut text = match &self.field {
            Some((p, text)) if *p == param => text.clone(),
            _ => now,
        };
        let id = Id::of("pose.field", param.shown().key);
        let wrote = ui.text_field(id.clone(), r, "", &mut text, Field::text(7));
        // (What is typed after the click stands in the old number's place; a second click puts
        // the caret between its digits.)
        if entered {
            ui.pick_all(&id);
        }
        if wrote {
            if let Some(v) = number(&text) {
                desk.set(param, v);
                let (lo, hi) = desk.range(param);
                if v < lo - 0.05 || v > hi + 0.05 {
                    let (name, unit) = (param.name(), param.shown().unit);
                    let words =
                        format!("{name} goes from {}{unit} to {}{unit} here", at(lo), at(hi));
                    desk.say(words, true);
                }
            }
            self.field = Some((param, text));
        }
    }

    /// The time line and what plays it.
    fn bottom<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, input: &UiInput, desk: &mut Desk, r: Rect) {
        let s = ui.scale;
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
        let h = ui.button_height();
        let row = Rect::new(8.0 * s, r.y + 6.0 * s, r.w - 16.0 * s, h);
        buttons(ui, desk, row);
        let left = r.x + 84.0 * s;
        let track = Rect::new(left, row.y + h + 20.0 * s, r.w - left - 20.0 * s, 14.0 * s);
        self.track(ui, input, desk, track);
        let y = r.y + r.h - 13.0 * s;
        lanes(ui, desk, track, y - 24.0 * s);
        let room = verdicts(ui, desk, y - 12.0 * s);
        let (said, _) = &desk.said;
        let help = "Left, Right: a frame (Shift: a moment)   Up, Down: the lit number (Shift: ten steps)   \
                    Page Up, Page Down: another number   Hold X: as saved";
        match said.is_empty() {
            true => {
                let help = fitting(ui, help, room);
                ui.text(Style::Small, Ink::Dim, 8.0 * s, y, &help)
            }
            false => {
                let ink = ink_of(desk.said_news());
                let said = fitting(ui, said, room);
                ui.text(Style::Small, ink, 8.0 * s, y, &said)
            }
        };
    }

    fn track<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, input: &UiInput, desk: &mut Desk, r: Rect) {
        let s = ui.scale;
        let x_of = |share: f32| r.x + r.w * share;
        let share = |x: f32| (x - r.x) / r.w.max(1.0);
        let kind = desk
            .strikes()
            .filter(|_| desk.counts())
            .map(|m| m.player.kind);
        let blow = kind.is_some();
        // The rail; darker where the game does not show it.
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(r.x, r.y, r.w, r.h, crate::ui::WELL);
        for (from, to) in desk.seen() {
            ui.canvas
                .rect(x_of(from), r.y, r.w * (to - from), r.h, BUTTON);
        }
        let names: &[&str] = match kind {
            Some(Kind::Blow) => &["0 Start", "1 The cut begins", "2 It is through", "3 End"],
            Some(Kind::Cast) => &["0 Start", "1 The spell leaves", "2 It is through", "3 End"],
            Some(Kind::Guard) => &["0 Start", "1 It is up", "2 Held to here", "3"],
            None => &[],
        };
        for (i, name) in names.iter().enumerate() {
            let x = x_of(i as f32 / 3.0);
            ui.canvas.rect(x, r.y - 4.0 * s, s, r.h + 4.0 * s, EDGE);
            let w = ui.measure(Style::Small, name);
            let at = (x - w * i as f32 / 3.0).round();
            ui.text(Style::Small, Ink::Dim, at, r.y - 14.0 * s, name);
        }
        let _ = ui.pressed_on(&id!("pose.time"), r, "Time");
        // The moments of the path: a press picks one, a drag moves it in time.
        let marks: Vec<(usize, f32)> =
            (desk.keys().iter().map(|k| k.t / 3.0).enumerate()).collect();
        let (mut on, here) = (None, desk.on_key());
        for (i, at) in marks {
            let x = x_of(at);
            let body = Rect::new(x - 5.0 * s, r.y - 2.0 * s, 10.0 * s, r.h + 4.0 * s);
            let picked = here == Some(i);
            let words = format!("Moment {}", i + 1);
            let spot = ui.spot(&Id::n("pose.key", i + 1), body, &words, picked);
            if spot.hot {
                on = Some(i);
            }
            let ink = match (picked, spot.hot) {
                (true, _) => FOCUS,
                (_, true) => TEXT,
                _ => FAINT,
            };
            ui.canvas.layer(LAYER_INK);
            let thick = if picked { 7.0 * s } else { 5.0 * s };
            ui.canvas
                .rect((x - thick * 0.5).round(), body.y, thick, body.h, ink);
        }
        if input.pressed {
            match on {
                Some(i) => {
                    desk.pick(i);
                    self.moves = Some((i, input.cursor.0, false));
                }
                None => self.scrubs = r.contains(input.cursor),
            }
        }
        if !input.down {
            (self.scrubs, self.moves) = (false, None);
        }
        if self.scrubs {
            desk.seek(share(input.cursor.0));
        }
        if let Some((i, from, far)) = self.moves {
            let far = far || (input.cursor.0 - from).abs() > 3.0 * s;
            self.moves = Some((i, from, far));
            if far && desk.key == i {
                let t = share(input.cursor.0) * 3.0;
                desk.set(Param::When, (t * 100.0).round() / 100.0);
            }
        }
        let x = x_of(desk.cursor()).round();
        ui.canvas.layer(LAYER_INK);
        ui.canvas
            .rect(x - s, r.y - 6.0 * s, 2.0 * s, r.h + 36.0 * s, TEXT);
        let at = match blow {
            true => format!("{:.2}  ({:.2} s)", desk.moment(), desk.t),
            false => format!("{:.2} s", desk.t),
        };
        ui.text(Style::Text, Ink::Bone, 8.0 * s, r.y, &at);
    }
}

/// What of it the bodies are seen in: beside the camera's buttons and over the names.
pub fn picture_of(free: Rect, s: f32) -> Rect {
    let (w, h) = (free.w - VIEWS * s, free.h - NAMES * s);
    Rect::new(free.x + VIEWS * s, free.y, w.max(1.0), h.max(1.0))
}

/// What the bodies are seen in, with a film of this size beside them.
pub fn bodies_of(free: Rect, s: f32, film: Option<(u32, u32)>) -> Rect {
    let picture = picture_of(free, s);
    let column = column_of(free, s, film).map_or(0.0, |c| c.w);
    Rect::new(
        picture.x,
        picture.y,
        (picture.w - column).max(1.0),
        picture.h,
    )
}

/// The film's place at the right of the bodies, with its buttons over it and its words under
/// it: as wide as the film is at the height that is left, and never so wide that the bodies'
/// names have no room.
fn column_of(free: Rect, s: f32, film: Option<(u32, u32)>) -> Option<Rect> {
    let (w, h) = film?;
    let room = free.h - (FILM_TOP + FILM_LOW) * s;
    let wide = room * w as f32 / h.max(1) as f32 + 2.0 * FILM_SIDE * s;
    let most = (free.w - (VIEWS + BODIES) * s).max(FILM_LEAST * s);
    let wide = wide.clamp(FILM_LEAST * s, most).round();
    Some(Rect::new(free.x + free.w - wide, free.y, wide, free.h))
}

/// Where the film itself is drawn, in whole pixels.
pub fn film_of(free: Rect, s: f32, film: Option<(u32, u32)>) -> Option<Rect> {
    let column = column_of(free, s, film)?;
    let (w, h) = film?;
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let room = (
        column.w - 2.0 * FILM_SIDE * s,
        column.h - (FILM_TOP + FILM_LOW) * s,
    );
    let by = (room.0 / w).min(room.1 / h).max(0.0);
    let (w, h) = ((w * by).round().max(1.0), (h * by).round().max(1.0));
    let x = column.x + ((column.w - w) * 0.5).round();
    Some(Rect::new(x, column.y + FILM_TOP * s, w, h))
}

/// The dots the screen is laid out for.
const DOTS: (f32, f32) = (960.0, 540.0);

/// The whole scale at which the screen fits a frame of `size` pixels.
pub fn scale_of(size: (f32, f32)) -> u8 {
    (size.0 / DOTS.0).min(size.1 / DOTS.1).clamp(1.0, 4.0) as u8
}

/// A frame of the bench's screen, at the scale it is laid out for. (The toolkit's own choice
/// goes by the frame's height alone, for the game's HUD: a window on a screen of 2560 by 1440
/// had three pixels a dot from it, 853 dots by 461, and a third of a moment's numbers under
/// the time line with the buttons that put a moment in; 2026-12-28.)
pub fn begin<'a, C: Canvas>(
    canvas: &'a mut C,
    state: &'a mut UiState,
    input: &'a UiInput,
) -> Ui<'a, C> {
    let scale = scale_of(canvas.size());
    Ui::begin_at(canvas, state, input, "pose", 1.0, scale)
}

/// Where the bodies have the frame to themselves, in pixels: a press here that is on no
/// button turns the camera. (Handles on the weapon itself are to be asked before it is.)
pub fn free_of((w, h): (f32, f32), s: f32) -> Rect {
    let (top, low, right) = ((TOP + strip::HIGH) * s, BOTTOM * s, RIGHT * s);
    Rect::new(0.0, top, (w - right).max(1.0), (h - top - low).max(1.0))
}

/// As many whole words of `text` as fit a line of small ones, and what is left.
pub fn short_line<'t, C: Canvas>(ui: &Ui<'_, C>, text: &'t str, room: f32) -> (String, &'t str) {
    if ui.measure(Style::Small, text) <= room {
        return (text.to_string(), "");
    }
    let spaces = text.match_indices(' ').map(|(i, _)| i);
    let fits = |i: &usize| ui.measure(Style::Small, &text[..*i]) <= room;
    let at = spaces.take_while(fits).last().unwrap_or(text.len());
    (text[..at].to_string(), text[at..].trim_start())
}

/// What of a line of small words fits into `room`, the rest cut.
pub fn fitting<C: Canvas>(ui: &Ui<'_, C>, words: &str, room: f32) -> String {
    let mut out = words.to_string();
    while !out.is_empty() && ui.measure(Style::Small, &out) > room {
        let kept = out.trim_end_matches('…').chars().count().saturating_sub(4);
        out = out.chars().take(kept).chain(['…']).collect();
        if kept == 0 {
            break;
        }
    }
    out
}

pub fn buttons<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    let mut row = Row::new(r, 6.0 * s);
    playing(ui, desk, &mut row);
    let (back, on) = desk.undoes();
    if keyed(
        ui,
        id!("pose.undo"),
        row.take(88.0 * s),
        "Undo",
        "Ctrl Z",
        back,
    ) {
        desk.undo(false);
    }
    if keyed(
        ui,
        id!("pose.redo"),
        row.take(88.0 * s),
        "Redo",
        "Ctrl Y",
        on,
    ) {
        desk.undo(true);
    }
    let save = row.take_right(110.0 * s);
    let changed = desk.table.changed();
    let answer = desk.answers_the_save().filter(|_| !changed);
    // (Where the answer stands there is nothing to add under the pointer.)
    let off = match (changed, &answer) {
        (true, _) => None,
        (_, Some(_)) => Some(""),
        _ => Some("Nothing to save: all of it is as in the files"),
    };
    if ui.button_lead_key(&id!("pose.save"), save, "Save", "Ctrl S", off) {
        desk.save();
    }
    if changed {
        let room = row.rest();
        let rows = format!("Changed: {}", desk.changes());
        let rows = fitting(ui, &rows, room.w - 12.0 * s);
        let y = room.y + (room.h - ui.line_of(Style::Small)) * 0.5;
        ui.text(Style::Small, Ink::Gold, room.x + 6.0 * s, y, &rows);
    } else if let Some(answer) = answer {
        // (Two lines against the button: the hand and the eye are there.)
        let (room, line) = (row.rest(), ui.line_of(Style::Small));
        let top = room.y + room.h * 0.5 - line;
        for (i, (words, news)) in answer.into_iter().enumerate() {
            let words = fitting(ui, &words, room.w - 12.0 * s);
            let x = room.x + room.w - 6.0 * s - ui.measure(Style::Small, &words);
            let ink = if news == News::Waits {
                Ink::Dim
            } else {
                ink_of(news)
            };
            ui.text(Style::Small, ink, x, top + line * i as f32, &words);
        }
    }
}

/// Play, once or again, and how fast.
pub fn playing<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, row: &mut Row) {
    let s = ui.scale;
    let words = if desk.playing { "Stop" } else { "Play" };
    if keyed(
        ui,
        id!("pose.play"),
        row.take(76.0 * s),
        words,
        "Space",
        true,
    ) {
        desk.play();
    }
    let mut looped = usize::from(desk.looped);
    let ways = [("once", "Once"), ("loop", "Loop")];
    if ui.segmented(&id!("pose.again"), row.take(92.0 * s), &ways, &mut looped) {
        desk.looped = looped == 1;
    }
    const SPEEDS: [f32; 3] = [1.0, 0.5, 0.25];
    let mut speed = SPEEDS.iter().position(|v| *v == desk.speed).unwrap_or(0);
    let ways = [("full", "Full"), ("half", "Half"), ("quarter", "Quarter")];
    if ui.segmented(&id!("pose.speed"), row.take(150.0 * s), &ways, &mut speed) {
        desk.speed = SPEEDS[speed];
    }
}

/// The build's word, and behind it, in its own ink, that on what the build does not act. Both
/// are always there: where the line has not room for all, each has a part of it.
/// What is refused is a press away: it stands behind both lines. The width that is left to them.
fn verdicts<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, y: f32) -> f32 {
    let s = ui.scale;
    let (left, gap) = (8.0 * s, 10.0 * s);
    let mut room = ui.size().0 - 2.0 * left;
    if desk.can_show() {
        let wide = 70.0 * s;
        let at = Rect::new(left + room - wide, y + 2.0 * s, wide, ui.button_height());
        if ui.button(id!("pose.show"), at, "Show me") {
            desk.show_refused();
        }
        room -= wide + gap;
    }
    let (words, news) = desk.says_the_build();
    let beside = desk.says_beside();
    let more = beside.as_ref().map_or(0.0, |(words, _)| {
        (ui.measure(Style::Small, words) + gap).min(room * 0.5)
    });
    let words = fitting(ui, &words, room - more);
    // (Green is for where nothing is wrong: not over what is said in red.)
    let ink = match (news, desk.said_news()) {
        (News::Good, News::Bad) => Ink::Dim,
        _ => ink_of(news),
    };
    ui.text(Style::Small, ink, left, y, &words);
    if let Some((beside, news)) = beside {
        let x = left + ui.measure(Style::Small, &words) + gap;
        let beside = fitting(ui, &beside, left + room - x);
        ui.text(Style::Small, ink_of(news), x, y, &beside);
    }
    room
}

pub fn ink_of(news: News) -> Ink {
    match news {
        News::Good => Ink::Good,
        News::Bad => Ink::Bad,
        News::Waits => Ink::Gold,
    }
}

/// Under the time line, a lane a body: where the weapon had to be moved out of it, the
/// farther the stronger; and in the line `low` what the lanes say, and how far it is here.
fn lanes<C: Canvas>(ui: &mut Ui<'_, C>, desk: &Desk, track: Rect, low: f32) {
    let s = ui.scale;
    let blow = desk.strikes().is_some();
    let here = ((desk.cursor() * (PLACES - 1) as f32).round() as usize).min(PLACES - 1);
    // (A blow's weapon is moved out by the game; a carry's and a guard's stays as it is.)
    let between = if blow { "out of" } else { "too near" };
    let mut said = Vec::new();
    let ink = match desk.refuses_this_weapon() {
        true => LANE_BAD,
        false => LANE,
    };
    for lane in 0..desk.marks.cm.first().map_or(0, |cm| cm.len()) {
        let y = track.y + track.h + (4.0 + 9.0 * lane as f32) * s;
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas
            .rect(track.x, y, track.w, 7.0 * s, crate::ui::WELL);
        let wide = track.w / (PLACES - 1) as f32;
        for (i, cm) in desk.marks.cm.iter().enumerate() {
            let far = cm[lane];
            if far < GRAZE {
                continue;
            }
            let x = (track.x + wide * (i as f32 - 0.5)).max(track.x);
            let to = (track.x + wide * (i as f32 + 0.5)).min(track.x + track.w);
            let strong = (0.45 + far / 20.0).min(1.0);
            let c = [ink[0], ink[1], ink[2], strong];
            ui.canvas.rect(x, y, to - x, 7.0 * s, c);
        }
        let name = words_of(&desk.shown()[lane].key);
        ui.canvas.layer(LAYER_INK);
        ui.text(Style::Small, Ink::Dim, 8.0 * s, y - 2.0 * s, &name);
        let far = desk.marks.cm[here][lane];
        if far >= GRAZE {
            said.push(format!("{far:.0} cm {between} the {name}"));
        }
    }
    // (Both cases, always: whoever reads it at a carry goes on to a blow.)
    let what = "Coloured, a guide: there the numbers have the weapon in that body, or near it. A blow's \
                or a cast's the game moves out, a carry's and a guard's stays.";
    ui.text(Style::Small, Ink::Dim, 8.0 * s, low, what);
    if !said.is_empty() {
        let moved = if blow { "moved " } else { "" };
        let words = format!("Weapon {moved}{}", said.join(", "));
        let used = ui.measure(Style::Small, what) + 32.0 * s;
        let words = fitting(ui, &words, ui.size().0 - used);
        let x = ui.size().0 - ui.measure(Style::Small, &words) - 12.0 * s;
        ui.text(Style::Small, Ink::Dim, x, low, &words);
    }
}

/// The right side for a recorded movement: it has no numbers here.
fn recorded<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    let mut inner = ui.panel(r, "");
    speed::head(ui, desk, &mut inner, "Recorded");
    let what = desk
        .strikes()
        .map_or(String::new(), |m| desk.words_of_play(m));
    let times = desk.strikes().and_then(|m| m.timed());
    let times = times.map_or("A guard lasts as long as it is held.".into(), |a| {
        let rest = match a.active > 0.0 {
            true => format!(", {:.2} s through, {:.2} s after", a.active, a.recover),
            false => String::new(),
        };
        let whose = if desk.is_set() { "Your" } else { "The game's" };
        format!("{whose} times: {:.2} s of wind-up{rest}.", a.windup)
    });
    // (Never that it is played where it is not.)
    let plays = match desk.not_seen() {
        Some(why) => format!("What you see is {what}; but {why}."),
        None => format!("What you see is what the game plays: {what}."),
    };
    let own = points::told_of_make(desk);
    let all = [
        plays,
        times,
        own.unwrap_or_default(),
        "Its arms and body cannot be set here. Its legs can be another's: planted, or any from \
         the list above."
            .into(),
        "To set it by hand press New from this: you get a movement of your own, measured from \
         this one, played in its place."
            .into(),
    ];
    let mut y = inner.y + 4.0 * s;
    for words in all {
        let at = Rect::new(inner.x, y, inner.w, 0.0);
        y += ui.words(Style::Text, Ink::Dim, at, &words) + 8.0 * s;
    }
}

/// What the content's build would refuse of the weapon as it is held now, as long as it
/// stands, and how high that is said.
fn refused<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> Option<f32> {
    let s = ui.scale;
    let first = desk.refused_here().into_iter().next()?;
    let words = format!("The game cannot be built like this: {first}.");
    let mut used = ui.words(Style::Small, Ink::Bad, r, &words);
    if desk.thinks_wrong() {
        let at = Rect::new(r.x, r.y + used + 4.0 * s, r.w, ui.button_height());
        if ui.button(id!("pose.thickness"), at, "As thick as it is there") {
            desk.take_thickness();
        }
        used += 4.0 * s + at.h;
    }
    Some(used)
}

/// A carry or a guard that is fine on the weapon that is looked at and that the build refuses
/// for another weapon of the hold, which has the same: said where it is set, with the two ways
/// out of it. (The line under the time line names the frames.)
fn refused_with_it<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> Option<f32> {
    let s = ui.scale;
    let others = desk.refused_with_it();
    let first = others.first()?.clone();
    let what = if desk.what == What::Guard {
        "guard"
    } else {
        "carry"
    };
    let this = words_of(&desk.weapon);
    let named = super::whose::capital(&super::whose::listed(&others));
    let (has, goes, its) = match others.len() {
        1 => ("has", "goes", "its"),
        _ => ("have", "go", "their"),
    };
    // (Short: the two ways out stand under it, and are in sight with all the numbers.)
    let words = format!(
        "Fine on the {this}. {named} {has} the same {what} and {goes} through {its} holder \
         with it."
    );
    let used = ui.words(Style::Small, Ink::Bad, r, &words);
    let h = ui.button_height();
    let row = Rect::new(r.x, r.y + used + 4.0 * s, r.w, h);
    let [a, b] = [0, 1].map(|i| Row::new(row, 6.0 * s).split(2)[i]);
    if ui.button(id!("pose.alone"), a, &format!("{this} alone")) {
        desk.take_own();
    }
    if ui.button(id!("pose.other"), b, &format!("Show {}", words_of(&first))) {
        desk.turn_to(&first);
    }
    Some(used + 4.0 * s + h)
}

/// A film's buttons and its words; the picture itself is drawn by the window (`film::Screen`).
fn film<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, column: Rect) {
    let s = ui.scale;
    let h = ui.button_height();
    let inner = Rect::new(
        column.x + FILM_SIDE * s,
        column.y + 4.0 * s,
        column.w - 2.0 * FILM_SIDE * s,
        h,
    );
    let mut against = usize::from(desk.is_against());
    let ways = [("film", "Filmed"), ("game", "The game's")];
    if ui.segmented(&id!("pose.film.who"), inner, &ways, &mut against) {
        desk.compares(against == 1);
    }
    let low = Rect::new(inner.x, inner.y + h + 4.0 * s, inner.w, h);
    let mut row = Row::new(low, 4.0 * s);
    if ui.button(id!("pose.film.close"), row.take_right(48.0 * s), "Close") {
        return desk.close_take();
    }
    if keyed(
        ui,
        id!("pose.film.turn"),
        row.rest(),
        "Seen as filmed",
        "C",
        true,
    ) {
        desk.turn_as_filmed();
    }
    let free = Rect::new(0.0, column.y, column.x + column.w, column.h);
    let at = film_of(free, s, desk.film_size());
    let (Some(at), Some((frame, seen))) = (at, desk.film()) else {
        return;
    };
    let (of, fps) = desk.film_has().unwrap_or((0, 1.0));
    let y = column.y + column.h - (FILM_LOW - 4.0) * s;
    let line = ui.line_of(Style::Small);
    let words = format!("Frame {} of {of}, {:.2} s", frame + 1, frame as f32 / fps);
    ui.text(Style::Small, Ink::Bone, inner.x, y, &words);
    let words = "G: filmed, the game's";
    ui.text(Style::Small, Ink::Dim, inner.x, y + line, words);
    if let Err(why) = seen {
        ui.words(Style::Small, Ink::Bad, Rect { h: 0.0, ..at }, &why);
    }
}

/// The camera's own buttons, down the left edge.
fn views<C: Canvas>(ui: &mut Ui<'_, C>, camera: &mut Camera, desk: &mut Desk, free: Rect) {
    let s = ui.scale;
    let h = ui.button_height();
    let mut y = free.y + 8.0 * s;
    for view in View::ALL {
        let (key, words, cap) = view.shown();
        let at = Rect::new(free.x + 8.0 * s, y, 104.0 * s, h);
        // (The one that is on is lit, as the picked one of a switch is.)
        let taken = match camera.is_on(view) {
            true => {
                let lit = format!("{words}  {cap}");
                ui.segmented(&id!("pose.view"), at, &[(key, lit.as_str())], &mut 0)
            }
            false => keyed(ui, Id::of("pose.view", key), at, words, cap, true),
        };
        if taken {
            camera.take(view);
        }
        y += h + 4.0 * s;
    }
    let words = "Turn: drag. Nearer: wheel. Move: middle button.";
    let at = Rect::new(free.x + 10.0 * s, y + 2.0 * s, 104.0 * s, 0.0);
    let used = ui.words(Style::Small, Ink::Dim, at, words);
    if desk.poses() {
        y += used + 10.0 * s;
        points::how_many(ui, desk, Rect::new(free.x + 8.0 * s, y, 104.0 * s, h));
    }
}

/// The bodies' names in a row at the foot of the picture, each with another before and after
/// it: where they are whatever the camera does, as every button here is.
fn names<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, row: Rect) {
    let s = ui.scale;
    let h = ui.button_height();
    let low = row.y + row.h + NAMES * s - h - 6.0 * s;
    for place in 0..3 {
        // (One that is alone stands in the middle, and is every one of the three.)
        if desk.single() && place != 1 {
            continue;
        }
        let w = 124.0 * s;
        let x = row.x + row.w * (place as f32 + 0.5) / 3.0 - w * 0.5;
        let name = format!("{} {}", place + 1, words_of(&desk.shown()[place].key));
        let at = Rect::new(x.round(), low, w, h);
        match choose(ui, &Id::n("pose.body", place + 1), at, &name) {
            0 => {}
            by => desk.next_body(place, by),
        }
    }
}
