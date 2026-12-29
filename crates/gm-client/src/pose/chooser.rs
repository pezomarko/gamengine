//! The bench's lists: who plays a movement, which movement, whose legs; narrowed by what is
//! written, picked by a click or by Enter; and the field a movement gets its name in. One at a
//! time, over the bodies. While it is open the letters are its own.

use super::desk::{Desk, What};
use super::own::Line;
use super::panel::words_of;
use super::plays::Player;
use super::take::Either;
use crate::id;
use crate::ui::{Canvas, Field, Ink, Key, LAYER_INK, Rect, Style, Ui, UiInput};

/// What is picked.
#[derive(Clone, Debug, PartialEq)]
pub enum Asks {
    /// Whom to look at.
    Who,
    /// Who plays this movement from here on.
    Give(String),
    Plays,
    Legs,
    /// The name of a new movement; another name for the one that is looked at.
    New,
    Rename,
    /// Which filmed take to open.
    Take,
    /// Every weapon's own strike, and what it is in a fight.
    Strikes,
}

pub struct Chooser {
    pub asks: Asks,
    /// What is written, and the line that Enter picks.
    text: String,
    at: usize,
    fresh: bool,
    /// The name that is written is taken in the next frame: something else was pressed.
    pub takes: bool,
    /// Why it is not taken, as long as nothing else is written.
    pub wrong: Option<String>,
    /// A new movement is every weapon's of the hold, where it could be one's alone.
    shared: bool,
}

/// Where the columns of the strikes stand, of the list's width: whose, with what, the game's
/// three numbers, his.
const STRIKES: [f32; 8] = [0.0, 0.26, 0.42, 0.53, 0.63, 0.74, 0.84, 0.92];

/// What stands over them, in two lines.
fn headings<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect) {
    let x = |i: usize| r.x + 4.0 * ui.scale + r.w * STRIKES[i];
    let low = r.y + ui.line();
    let over = [(2, "In the game"), (5, "As you set it")];
    let each = ["Strike", "Weapon", "a minute", "damage", "a second"];
    let his = [(5, "a min."), (6, "dam."), (7, "a sec.")];
    let places: Vec<(f32, f32, Ink, &str)> = (over.into_iter())
        .map(|(i, words)| (x(i), r.y, Ink::Gold, words))
        .chain(
            each.into_iter()
                .enumerate()
                .map(|(i, w)| (x(i), low, Ink::Dim, w)),
        )
        .chain(his.into_iter().map(|(i, w)| (x(i), low, Ink::Dim, w)))
        .collect();
    for (x, y, ink, words) in places {
        ui.text(Style::Small, ink, x, y, words);
    }
}

/// What the list's lines are when picked.
enum Picked {
    Who(Player),
    Key(Option<String>),
    /// A take, by its place in the list, or why it cannot be opened.
    Take(Result<Either, String>),
}

impl Chooser {
    pub fn new(asks: Asks, desk: &Desk) -> Chooser {
        let text = match &asks {
            Asks::Rename => desk.movement().map_or(String::new(), |k| desk.name_of(&k)),
            _ => String::new(),
        };
        Chooser {
            asks,
            text,
            at: 0,
            fresh: true,
            takes: false,
            wrong: None,
            shared: false,
        }
    }

    /// Whether a name is written, and nothing picked.
    pub fn names(&self) -> bool {
        matches!(self.asks, Asks::New | Asks::Rename)
    }

    fn title(&self, desk: &Desk) -> String {
        match &self.asks {
            Asks::Who => "Whose movement to look at".into(),
            Asks::Give(key) => format!("Who plays {}?", desk.name_of(key)),
            Asks::Plays => "Which movement it plays".into(),
            Asks::Legs => "Whose hips and legs".into(),
            Asks::New => "A new movement of your own".into(),
            Asks::Rename => "Another name".into(),
            Asks::Strikes => "Every weapon's own strike, the most damage a second first".into(),
            Asks::Take => "What you filmed: open one beside the bodies".into(),
        }
    }

    /// The lines, as the list shows them, and what each picks.
    fn lines(&self, desk: &Desk) -> Vec<(Picked, Vec<String>)> {
        fn all<T, const N: usize>(
            lines: Vec<Line<T, N>>,
            pick: impl Fn(T) -> Picked,
        ) -> Vec<(Picked, Vec<String>)> {
            let line = |l: Line<T, N>| (pick(l.pick), l.cells.to_vec());
            lines.into_iter().map(line).collect()
        }
        match self.asks {
            Asks::Who => all(desk.who(&self.text), Picked::Who),
            Asks::Give(_) => {
                let mut lines = desk.who(&self.text);
                lines.retain(|l| !matches!(l.pick.who, super::plays::Who::Nobody(_)));
                all(lines, Picked::Who)
            }
            Asks::Plays => all(desk.movements(&self.text), Picked::Key),
            Asks::Legs => all(desk.legs(&self.text), Picked::Key),
            Asks::Take => all(desk.takes_listed(&self.text), Picked::Take),
            Asks::Strikes => all(desk.strikes_listed(&self.text), Picked::Who),
            Asks::New | Asks::Rename => Vec::new(),
        }
    }

    /// Drawn and asked over the bodies. What stands in its place after: itself, the next, or
    /// nothing.
    pub fn frame<C: Canvas>(
        mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        free: Rect,
    ) -> Option<Chooser> {
        let s = ui.scale;
        let named = self.names();
        let (w, h) = match named {
            true if self.asks == Asks::New => (330.0 * s, 150.0 * s),
            true => (330.0 * s, 104.0 * s),
            false => (590.0 * s, free.h - 12.0 * s),
        };
        let r = Rect::new(
            free.x + 8.0 * s,
            free.y + 6.0 * s,
            w.min(free.w - 16.0 * s),
            h,
        );
        let mut inner = ui.panel(r, "");
        let mut head = inner.cut_top(ui.button_height() + 4.0 * s);
        let close = head.cut_right(84.0 * s);
        let close = Rect::new(close.x, close.y, close.w, ui.button_height());
        ui.text(
            Style::Head,
            Ink::Gold,
            head.x,
            head.y + 2.0 * s,
            &self.title(desk),
        );
        let away = input.pressed && !r.contains(input.cursor);
        let closed = ui.button_key(&id!("pose.list.close"), close, "Close", "Esc", None);
        // (A press beside it leaves it. A name that is written is taken then, as a number's
        // field takes its number: only Esc and Close throw it away.)
        let left = named && away && !self.text.trim().is_empty();
        if closed || (away && !left) {
            return None;
        }
        if named {
            self.takes |= left;
            let next = self.name(ui, input, desk, inner);
            return next.filter(|list| !left || list.names());
        }
        let step = i32::from(ui.key(Key::Down)) - i32::from(ui.key(Key::Up))
            + 8 * (i32::from(ui.key(Key::PageDown)) - i32::from(ui.key(Key::PageUp)));
        let enters = ui.key(Key::Enter);
        let field = inner.cut_top(ui.field_height() + 4.0 * s);
        let field = Rect::new(field.x, field.y, 250.0 * s, ui.field_height());
        let before = self.text.clone();
        self.written(ui, field, 40);
        let more = Rect::new(
            field.x + field.w + 8.0 * s,
            field.y,
            inner.w - field.w - 8.0 * s,
            0.0,
        );
        ui.words(
            Style::Small,
            Ink::Dim,
            more,
            match self.asks {
                Asks::Strikes => {
                    "A click shows one. One target, hit every time; guns without reloading."
                }
                _ => "Write to narrow it. Up, Down and Enter, or a click, pick.",
            },
        );
        if self.text != before {
            self.at = 0;
        }
        let lines = self.lines(desk);
        let last = lines.len().saturating_sub(1) as i32;
        self.at = (self.at as i32 + step).clamp(0, last) as usize;
        let rows: Vec<Vec<String>> = lines.iter().map(|l| l.1.clone()).collect();
        let list = id!("pose.list");
        // (A take's name says of what it is and when it was filmed: it is the longest here.)
        let columns: &[f32] = match self.asks {
            Asks::Take => &[0.0, 0.55, 0.78],
            Asks::Strikes => &STRIKES,
            _ => &[0.0, 0.29, 0.68],
        };
        if self.asks == Asks::Strikes {
            headings(ui, inner.cut_top(2.0 * ui.line() + 2.0 * s));
        }
        ui.list(list.clone(), inner, columns, &rows, &mut self.at);
        let clicked = ui.row_over(&list).filter(|_| input.pressed);
        if lines.is_empty() {
            ui.canvas.layer(LAYER_INK);
            let at = (inner.x + 8.0 * s, inner.y + 6.0 * s);
            ui.text(Style::Text, Ink::Dim, at.0, at.1, "Nothing is called that");
        }
        let picked = clicked.or_else(|| enters.then_some(self.at));
        let Some((picked, ..)) = picked.and_then(|i| lines.into_iter().nth(i)) else {
            return Some(self);
        };
        self.picks(desk, picked)
    }

    /// What was picked, done; and the list that is open after it.
    fn picks(&self, desk: &mut Desk, picked: Picked) -> Option<Chooser> {
        match (picked, &self.asks) {
            (Picked::Who(player), Asks::Give(key)) => desk.give(player, Some(key)),
            (Picked::Who(player), Asks::Strikes) => {
                desk.show(&super::own::Row::Plays(player));
                desk.said = Default::default();
            }
            (Picked::Who(player), _) => {
                desk.look_at(player);
                desk.said = Default::default();
            }
            (Picked::Key(legs), Asks::Legs) => desk.set_legs(legs.as_deref()),
            (Picked::Key(path), _) => desk.plays(path.as_deref()),
            (Picked::Take(take), _) => match take.and_then(|take| desk.open_either(take)) {
                // (As with *New from this*: nobody plays it yet, and who does is asked.)
                Ok(true) => {
                    let key = desk.movement()?;
                    return Some(Chooser::new(Asks::Give(key), desk));
                }
                Ok(false) => {}
                Err(why) => desk.say(why, true),
            },
        }
        None
    }

    fn written<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, r: Rect, most: usize) {
        let field = id!("pose.list.field");
        // (The letters are the list's from the moment it is open.)
        ui.focus(&field);
        if std::mem::take(&mut self.fresh) {
            ui.caret_to_end(&field);
        }
        ui.text_field(field, r, "", &mut self.text, Field::text(most));
    }

    fn name<C: Canvas>(
        mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        mut inner: Rect,
    ) -> Option<Chooser> {
        let s = ui.scale;
        let enters = ui.key(Key::Enter) || std::mem::take(&mut self.takes);
        let before = self.text.clone();
        let mut row = inner.cut_top(ui.field_height() + 5.0 * s);
        row.h = ui.field_height();
        let makes = row.cut_right(84.0 * s);
        row.w -= 6.0 * s;
        self.written(ui, row, 28);
        if self.text != before {
            self.wrong = None;
        }
        let strange = |c: &char| !c.is_control() && !crate::font::has_glyph(*c);
        if let Some(c) = input.text.chars().find(strange) {
            let words = format!(
                "The screen has no letter for one of those (U+{:04X})",
                c as u32
            );
            self.wrong = Some(words);
        } else if ui.text_dropped() {
            self.wrong = Some("A name has 28 letters at the most".into());
        }
        let words = match self.asks {
            Asks::New => "Make it",
            _ => "Name it",
        };
        let makes = Rect::new(makes.x, makes.y, makes.w, ui.button_height());
        let pressed = ui.button(id!("pose.list.make"), makes, words) || enters;
        let begins = match self.asks {
            Asks::New => match desk.begins_as() {
                Ok(what) => format!("It begins as {what}. Give it a name of your own."),
                Err(why) => why.into(),
            },
            _ => "Whoever plays it goes on playing it.".into(),
        };
        let (ink, begins) = match &self.wrong {
            Some(why) => (Ink::Bad, why.clone()),
            None => (Ink::Dim, begins),
        };
        let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
        let used = ui.words(Style::Small, ink, at, &begins);
        inner.cut_top(used + 6.0 * s);
        if self.asks == Asks::New {
            self.whose(ui, desk, inner);
        }
        if !pressed {
            return Some(self);
        }
        let done = match self.asks {
            Asks::New if !self.shared => desk.make_alone(&self.text),
            Asks::New => desk.make(&self.text),
            _ => desk.rename(&self.text).map(|()| false),
        };
        match done {
            // (Nobody plays it yet: who does is asked at once.)
            Ok(true) => (desk.movement()).map(|key| Chooser::new(Asks::Give(key), desk)),
            Ok(false) => None,
            Err(why) => {
                self.wrong = Some(why);
                Some(self)
            }
        }
    }

    /// Whose the new movement will be, before it is made: this weapon's alone unless he says
    /// otherwise, where the tables have a place for that; else who shares it and why.
    fn whose<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, desk: &Desk, mut inner: Rect) {
        let s = ui.scale;
        let shown = desk.player().filter(|_| matches!(desk.what, What::Blow(_)));
        let alone = desk.strike_alone();
        if alone.is_some() {
            let row = inner.cut_top(ui.button_height() + 5.0 * s);
            let row = Rect::new(row.x, row.y, row.w, ui.button_height());
            let one = format!("The {} alone", words_of(&desk.weapon));
            let all = format!("All of {}", desk.hold);
            let ways = [("alone", one.as_str()), ("all", all.as_str())];
            let mut picked = usize::from(self.shared);
            if ui.segmented(&id!("pose.new.whose"), row, &ways, &mut picked) {
                self.shared = picked == 1;
            }
        }
        let who = alone.filter(|_| !self.shared).or(shown);
        let words = desk.will_be_whose(who.as_ref());
        let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
        ui.words(Style::Small, Ink::Gold, at, &words);
    }
}
