//! The left column: every weapon, then everything the picked one does, by name; what is typed
//! narrows it, whatever weapon it is of. A line pressed is on the bench. Each says whose it is.

use winit::keyboard::KeyCode;

use super::actions::{Action, Group, Pick};
use super::desk::Desk;
use super::panel::{BAR, fitting_in, words_of};
use super::scroll::Scroll;
use crate::id;
use crate::ui::{
    Canvas, FAINT, FOCUS, Field, Id, Ink, Key, LAYER_INK, LAYER_PLATES, PICKED, Rect, Style, Ui,
    UiInput,
};

/// Its width, dots.
pub const WIDE: f32 = 204.0;
/// Found lines of other weapons are shown up to so many: who wants more writes more.
const MOST: usize = 60;
/// A dot before what is the weapon's own.
const MARK: f32 = 5.0;

pub struct List {
    /// The weapons are in it, and not what the weapon does.
    pub weapons: bool,
    /// What is typed, and whether letters come here.
    text: String,
    pub finds: bool,
    /// They came here in the frame before.
    found: bool,
    /// The line that Enter opens, among those found.
    at: usize,
    scroll: Scroll,
    /// What was on the bench when it was last drawn: another line is brought into sight.
    seen: String,
}

impl Default for List {
    fn default() -> List {
        List {
            weapons: true,
            text: String::new(),
            finds: false,
            found: false,
            at: 0,
            scroll: Scroll::default(),
            seen: String::new(),
        }
    }
}

/// A line as it is drawn.
struct Line {
    id: Id,
    name: String,
    /// At its right, or under it where there is no room for both.
    whose: String,
    /// Small, under it.
    more: String,
    own: bool,
    picked: bool,
    does: Does,
}

#[derive(Clone)]
enum Does {
    /// A heading: nothing.
    Nothing,
    Weapon(String),
    Open(String, Pick),
}

fn heading(words: &str) -> Line {
    Line {
        id: id!("pose.list.heading"),
        name: words.to_string(),
        whose: String::new(),
        more: String::new(),
        own: false,
        picked: false,
        does: Does::Nothing,
    }
}

/// Whether every word typed is in a word of its names, each in another one: `staff jog`, `jog`,
/// `flame`, and `greataxe greataxe` for the blow and not for the grip.
fn fits(typed: &str, a: &Action) -> bool {
    let all = format!("{} {}", a.name, a.called).to_lowercase();
    let mut left: Vec<&str> = all.split([' ', '_', '-']).collect();
    let mut words = typed.split([' ', '_', '-']).filter(|w| !w.is_empty());
    words.all(|w| {
        let there = left.iter().position(|of| of.contains(w));
        there.map(|i| left.remove(i)).is_some()
    })
}

impl List {
    /// A line of the list.
    fn line(desk: &Desk, weapon: &str, a: &Action, here: &str) -> Line {
        let own = desk.own_of(&a.name);
        let mut more = Vec::new();
        if let Some((_, saved)) = own {
            if !saved {
                more.push("not saved yet");
            }
            more.push(match a.shared {
                true => "the game cannot play this per weapon yet",
                false => "not in the game yet",
            });
        } else if !a.note.is_empty() {
            more.push(&a.note);
        }
        // (What the game calls it, where its key says something else.)
        let called = a.called.to_lowercase().replace([' ', '-'], "_");
        let told = matches!(a.pick, Pick::Plays(_) | Pick::Grip);
        let more = match told && !a.name.contains(&called) {
            true if more.is_empty() => a.called.clone(),
            true => format!("{}: {}", a.called, more.join(", ")),
            false => more.join(", "),
        };
        Line {
            id: Id::of("pose.do", &a.name),
            picked: a.name == here,
            name: a.name.clone(),
            whose: match own {
                Some(_) => format!("the {}'s own", words_of(weapon)),
                None => a.whose.clone(),
            },
            more,
            own: own.is_some(),
            does: Does::Open(weapon.to_string(), a.pick.clone()),
        }
    }

    fn weapons_of(desk: &Desk) -> Vec<Line> {
        let mut out = Vec::new();
        for w in desk.every_action().iter() {
            let own = w.actions.iter().filter(|a| desk.own_of(&a.name).is_some());
            let own = own.count();
            out.push(Line {
                id: Id::of("pose.weapon", &w.key),
                name: words_of(&w.key),
                whose: match own {
                    0 => String::new(),
                    n => format!("{n} your own"),
                },
                more: String::new(),
                own: own > 0,
                picked: w.key == desk.weapon,
                does: Does::Weapon(w.key.clone()),
            });
        }
        out
    }

    fn actions_of(desk: &Desk) -> Vec<Line> {
        let here = desk.name_here();
        let mut out = Vec::new();
        let mut under: Option<Group> = None;
        let all = desk.every_action();
        let mine = all.iter().filter(|w| w.key == desk.weapon);
        let mine = mine.flat_map(|w| w.actions.iter().cloned());
        for a in mine.chain(desk.loose_ones()) {
            if under.replace(a.group) != Some(a.group) {
                out.push(heading(a.group.words()));
            }
            out.push(List::line(desk, &desk.weapon, &a, &here));
        }
        out
    }

    /// What is typed found in every weapon's, the picked one's first.
    fn found(&self, desk: &Desk) -> Vec<Line> {
        let typed = self.text.to_lowercase();
        let here = desk.name_here();
        let all = desk.every_action();
        let mut out = Vec::new();
        let (mine, others): (Vec<_>, Vec<_>) = all.iter().partition(|w| w.key == desk.weapon);
        for w in &mine {
            let found = w.actions.iter().filter(|a| fits(&typed, a));
            out.extend(found.map(|a| List::line(desk, &w.key, a, &here)));
        }
        let loose = desk.loose_ones();
        let loose = loose.iter().filter(|a| fits(&typed, a));
        out.extend(loose.map(|a| List::line(desk, &desk.weapon, a, &here)));
        let found = others
            .iter()
            .flat_map(|w| w.actions.iter().map(move |a| (w, a)));
        let mut found = found.filter(|(_, a)| fits(&typed, a)).peekable();
        if found.peek().is_some() {
            out.push(heading("Of other weapons"));
        }
        out.extend(
            found
                .take(MOST)
                .map(|(w, a)| List::line(desk, &w.key, a, "")),
        );
        out
    }

    /// A key that goes down while it is typed in: whether it is the list's.
    pub fn listens(
        &mut self,
        code: KeyCode,
        shift: bool,
        ctrl: bool,
        text: &str,
        input: &mut UiInput,
    ) -> bool {
        if ctrl && code == KeyCode::KeyF {
            self.finds = true;
            return true;
        }
        if !self.finds {
            return false;
        }
        if ctrl && matches!(code, KeyCode::KeyS | KeyCode::KeyZ | KeyCode::KeyY) {
            self.finds = false;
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

    /// Every weapon, to pick another.
    pub fn open_weapons(&mut self) {
        self.clear();
        self.weapons = !self.weapons;
    }

    fn clear(&mut self) {
        (self.text, self.finds, self.at) = (String::new(), false, 0);
        self.scroll.rewind();
        self.seen.clear();
    }

    /// The field; whether something was typed.
    fn field<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, input: &UiInput, r: Rect) {
        let id = id!("pose.find");
        if input.pressed {
            let was = std::mem::replace(&mut self.finds, r.contains(input.cursor));
            if self.finds && !was {
                ui.caret_to_end(&id);
            }
        }
        if self.finds {
            ui.focus(&id);
        } else if self.found {
            ui.focus(&id!("pose.nothing"));
        }
        self.found = self.finds;
        let before = self.text.clone();
        let label = "Find: jog, guard, greataxe kick";
        ui.text_field(id, r, label, &mut self.text, Field::text(32));
        if self.text != before {
            self.at = 0;
            self.scroll.rewind();
        }
    }

    /// All of it. (The button of the filmed takes stands under it: the room is given without.)
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        r: Rect,
    ) {
        let s = ui.scale;
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
        let mut inner = Rect::new(r.x + 8.0 * s, r.y + 2.0 * s, r.w - 12.0 * s, r.h - 4.0 * s);
        let field = inner.cut_top(ui.field_height() + 4.0 * s);
        let field = Rect::new(field.x, field.y, field.w - 4.0 * s, ui.field_height());
        self.field(ui, input, field);
        let finds = !self.text.trim().is_empty();
        let title = match (finds, self.weapons) {
            (true, _) => "Found: press one".to_string(),
            (_, true) => "1. Pick a weapon".into(),
            _ => format!("2. What the {} does", words_of(&desk.weapon)),
        };
        let row = inner.cut_top(ui.line_of(Style::Head) + 1.0 * s);
        let title = fitting_in(ui, Style::Head, &title, row.w - 4.0 * s);
        ui.text(Style::Head, Ink::Gold, row.x, row.y, &title);
        let lines = match (finds, self.weapons) {
            (true, _) => self.found(desk),
            (_, true) => List::weapons_of(desk),
            _ => List::actions_of(desk),
        };
        let taken = self.lines(ui, input, inner, &lines, finds);
        match taken.map(|i| lines[i].does.clone()) {
            Some(Does::Weapon(weapon)) => {
                desk.open_weapon(&weapon);
                self.clear();
                self.weapons = false;
            }
            Some(Does::Open(weapon, pick)) => {
                desk.open_action(&weapon, &pick);
                self.weapons = false;
                if finds {
                    self.clear();
                }
            }
            _ => {}
        }
    }

    /// The keys of who looks for a line: up and down among those found, Enter opens one, Esc leaves.
    fn typed<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        real: &[usize],
        finds: bool,
    ) -> Option<usize> {
        if !self.finds {
            return None;
        }
        let by = i32::from(ui.key(Key::Down)) - i32::from(ui.key(Key::Up));
        let last = real.len().saturating_sub(1) as i32;
        self.at = (self.at as i32 + by).clamp(0, last) as usize;
        let enters = ui.key(Key::Enter) && finds;
        let entered = real.get(self.at).copied().filter(|_| enters);
        if ui.key(Key::Escape) {
            self.clear();
        }
        entered
    }

    /// The lines, and which was pressed or entered.
    fn lines<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        r: Rect,
        lines: &[Line],
        finds: bool,
    ) -> Option<usize> {
        let s = ui.scale;
        let (text, small) = (ui.line_of(Style::Text), ui.line_of(Style::Small));
        let real: Vec<usize> = (0..lines.len())
            .filter(|i| !matches!(lines[*i].does, Does::Nothing))
            .collect();
        let entered = self.typed(ui, &real, finds);
        let lit = real.get(self.at).filter(|_| self.finds && finds).copied();
        // (How high each is: what does not fit beside its name stands under it.)
        let wide = r.w - 14.0 * s;
        let beside: Vec<bool> = lines
            .iter()
            .map(|l| {
                let name = ui.measure(Style::Text, &l.name);
                name + ui.measure(Style::Small, &l.whose) + 12.0 * s < wide
            })
            .collect();
        let under = |ui: &Ui<'_, C>, l: &Line, beside: bool| -> Vec<String> {
            let mut out = Vec::new();
            if !beside && !l.whose.is_empty() {
                out.push(l.whose.clone());
            }
            let mut left = l.more.as_str();
            while !left.is_empty() {
                let (line, rest) = super::panel::short_line(ui, left, wide - 8.0 * s);
                out.push(line);
                left = rest;
            }
            out
        };
        let all: Vec<Vec<String>> = lines
            .iter()
            .zip(&beside)
            .map(|(l, b)| under(ui, l, *b))
            .collect();
        let high = |i: usize| match lines[i].does {
            Does::Nothing => small + 7.0 * s,
            _ => text + 1.0 * s + small * all[i].len() as f32,
        };
        let mut tops = vec![0.0];
        for i in 0..lines.len() {
            tops.push(tops[i] + high(i));
        }
        self.scroll.is(*tops.last().unwrap_or(&0.0) + 4.0 * s);
        let now = match lines.iter().position(|l| l.picked) {
            // (One that has more to say than before is higher: it is brought into sight again.)
            Some(i) => format!("{}{:?}{}", lines[i].name, self.weapons, all[i].len()),
            None => String::new(),
        };
        let shows = lit.or_else(|| {
            let other = now != self.seen && !finds;
            lines.iter().position(|l| l.picked).filter(|_| other)
        });
        if let Some(i) = shows {
            self.scroll.show(tops[i], tops[i + 1], r.h);
        }
        if !finds {
            self.seen = now;
        }
        let (view, top) = self.scroll.place(ui, input, id!("pose.actions.more"), r);
        let mut pressed = None;
        ui.clipped(view, |ui| {
            for (i, l) in lines.iter().enumerate() {
                let at = Rect::new(view.x, top + tops[i], view.w, tops[i + 1] - tops[i]);
                if at.y + at.h < view.y || at.y > view.y + view.h {
                    continue;
                }
                if matches!(l.does, Does::Nothing) {
                    ui.text(Style::Small, Ink::Gold, at.x, at.y + 5.0 * s, &l.name);
                    continue;
                }
                if line(ui, l, at, beside[i], &all[i], lit == Some(i)) {
                    pressed = Some(i);
                }
            }
            if real.is_empty() {
                let words = "Nothing is called that. Try a part of it: gua, jog, kick.";
                let at = Rect::new(view.x, view.y + 4.0 * s, view.w, 0.0);
                ui.words(Style::Text, Ink::Dim, at, words);
            }
        });
        entered.or(pressed)
    }
}

/// One line drawn; whether it was pressed.
fn line<C: Canvas>(
    ui: &mut Ui<'_, C>,
    l: &Line,
    r: Rect,
    beside: bool,
    under: &[String],
    lit: bool,
) -> bool {
    let s = ui.scale;
    let words = format!("{}, {}", l.name, l.whose);
    let spot = ui.spot(&l.id, r, &words, l.picked);
    ui.canvas.layer(LAYER_PLATES);
    if l.picked || spot.hot || lit {
        ui.canvas.rect(r.x, r.y, r.w, r.h, PICKED);
    }
    if l.picked || lit {
        let ink = if l.picked { FOCUS } else { FAINT };
        ui.canvas.rect(r.x, r.y, 2.0 * s, r.h, ink);
    }
    let x = r.x + 5.0 * s;
    let line = ui.line_of(Style::Text);
    if l.own {
        let y = (r.y + line * 0.5 - MARK * 0.5 * s).round();
        ui.canvas.layer(LAYER_INK);
        ui.canvas.rect(x, y, MARK * s, MARK * s, FOCUS);
    }
    let x = x + 9.0 * s;
    let ink = if l.picked { Ink::Gold } else { Ink::Bone };
    ui.text(Style::Text, ink, x, r.y + 1.0 * s, &l.name);
    let small = ui.line_of(Style::Small);
    let quiet = if l.own { Ink::Gold } else { Ink::Dim };
    if beside && !l.whose.is_empty() {
        let w = ui.measure(Style::Small, &l.whose);
        let y = r.y + 1.0 * s + (line - small) * 0.5;
        ui.text(Style::Small, quiet, r.x + r.w - w - 4.0 * s, y, &l.whose);
    }
    for (i, words) in under.iter().enumerate() {
        let y = r.y + line + small * i as f32;
        ui.text(Style::Small, quiet, x, y, words);
    }
    spot.pressed
}
