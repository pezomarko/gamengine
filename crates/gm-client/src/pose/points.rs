//! The bench's screen while a weapon's own pose is on it (LOOK.md 6.9, "A guard by hand"): the
//! points on the body, whose the pose is, and the picked joint with its numbers. The numbers of
//! everybody's guard move nothing then: they are gone, and it is said why. Its keys in time are
//! under the picture ([`super::timeline`]).

use super::desk::{Desk, Param};
use super::joints::Joint;
use super::keying::Part;
use super::panel::{Panel, words_of};
use super::posing::{Asks, NEAR, QUARTER, WHOLE};
use super::speed;
use super::whose::capital;
use crate::id;
use crate::ui::{
    BUTTON, Canvas, FOCUS, Id, Ink, LAYER_INK, LAYER_PLATES, Rect, Row, Style, TEXT, Ui, UiInput,
};

/// A point that is pulled to a place, one with something to say, and the ring round each.
const PULLED: [f32; 4] = [0.35, 0.62, 0.95, 1.0];
const TELLS: [f32; 4] = [0.98, 0.62, 0.12, 1.0];
/// One that slides its hand along the weapon.
const SLIDES: [f32; 4] = [0.36, 0.86, 0.42, 1.0];
/// The one that rolls the weapon: a ring round it, so large, dots, and so flat along the weapon.
const ROLLS: [f32; 4] = [0.62, 0.18, 0.92, 1.0];
const ROUND: f32 = 13.0;
const FLAT: f32 = 0.38;
const RING: [f32; 4] = [0.05, 0.04, 0.03, 1.0];
/// The width of what is said beside a point, dots.
const SAID: f32 = 178.0;

/// What the button on everybody's makes, and what that gives: none where the weapon has its own, or
/// on what is no action of a weapon's.
fn makes(desk: &Desk) -> Option<(String, String)> {
    let _ = desk
        .action()
        .filter(|_| !desk.sets_speed() && !desk.poses())?;
    let words = format!("Make it the {}'s own", words_of(&desk.weapon));
    Some((words, desk.words_of_making()))
}

/// The same words where there is room for them.
pub fn that_fit<C: Canvas>(ui: &Ui<'_, C>, words: String, room: f32) -> String {
    match ui.measure(Style::Head, &words) + 10.0 * ui.scale <= room {
        true => words,
        false => "Make it its own".into(),
    }
}

/// On everybody's movement: the button that makes the weapon's own, at the left of the row under
/// whose movement it is; how wide it is.
pub fn make_here<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> f32 {
    let Some((words, _)) = makes(desk).filter(|_| desk.strikes().is_some()) else {
        return 0.0;
    };
    let words = that_fit(ui, words, r.w * 0.6);
    let wide = ui.measure(Style::Head, &words) + 16.0 * ui.scale;
    let at = Rect::new(r.x, r.y, wide, r.h);
    if ui.button_lead(&id!("pose.own.make"), at, &words, None) {
        desk.make_pose();
    }
    at.w
}

/// The same in words, where a movement is told of.
pub fn told_of_make(desk: &Desk) -> Option<String> {
    let (words, told) = makes(desk).filter(|_| desk.strikes().is_some())?;
    Some(format!("{words} (over the body): {told}"))
}

/// On everybody's guard, stand, stride: whose it is today, the button that makes the weapon's own, and what it gives.
pub fn make<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let s = ui.scale;
    if let Some(words) = desk.runs_without() {
        let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
        let used = ui.words(Style::Small, Ink::Gold, at, &words);
        inner.cut_top(used + 3.0 * s);
        let row = inner.cut_top(ui.button_height() + 6.0 * s);
        let at = Rect::new(row.x, row.y, row.w, ui.button_height());
        if ui.button(id!("pose.own.still"), at, "Show it standing") {
            desk.run(false);
        }
        return;
    }
    let Some((words, told)) = makes(desk).filter(|_| desk.strikes().is_none()) else {
        return;
    };
    let today = desk.words_of_today();
    if !today.is_empty() {
        say(ui, inner, Ink::Bone, &today, 5.0);
    }
    let row = inner.cut_top(ui.button_height() + 3.0 * s);
    let at = Rect::new(row.x, row.y, row.w, ui.button_height());
    let words = that_fit(ui, words, at.w);
    let pressed = ui.button_lead(&id!("pose.own.make"), at, &words, None);
    let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
    let used = match told.is_empty() {
        true => 0.0,
        false => ui.words(Style::Small, Ink::Dim, at, &told),
    };
    inner.cut_top(used + 6.0 * s);
    if pressed {
        desk.make_pose();
    }
}

/// What is thrown away by a press, asked before it is; and the two answers.
fn asked(desk: &Desk, asks: Asks) -> (String, [(&'static str, &'static str); 2]) {
    let keys = match desk.own_keys().len() {
        1 => "Your pose is".to_string(),
        n => format!("All {n} keys are"),
    };
    let keep = ("keep", "Keep it");
    match asks {
        Asks::Away if desk.moves_by_hand() => (
            format!(
                "Take it away? {keys} gone, and the game's movement is back. Undo brings yours."
            ),
            [("away", "Take it away"), keep],
        ),
        Asks::Away => (
            "Take this pose away? The weapon has everybody's again.".into(),
            [("away", "Take it away"), keep],
        ),
        Asks::Game => (
            format!("Begin again from the game's movement? {keys} thrown away. Undo brings them."),
            [("away", "Begin again"), keep],
        ),
        Asks::Film => (String::new(), [("away", "Put it there"), keep]),
        Asks::Stand => (
            format!("Begin again from standing? {keys} thrown away. Undo brings them."),
            [("away", "Begin again"), keep],
        ),
    }
}

/// What a drag of this point does.
fn does(joint: Joint, both: bool) -> &'static str {
    match joint {
        Joint::Hips => "Drag: the body moves and the legs bend; the feet stay.",
        Joint::Spine => "Drag: the back bends at the waist.",
        Joint::Chest => "Drag: the whole back bends. Up and back makes it upright.",
        Joint::Neck => "Drag: the neck bends, the head goes on looking where it looks.",
        Joint::Head => "Drag: the head nods and tilts. Shift: it looks aside.",
        Joint::Shoulder(_) => "Drag: the shoulder lifts or comes forward; the hands stay.",
        Joint::Elbow(_) => "Drag: the elbow swings; shoulder and hand stay.",
        Joint::Knee(_) => "Drag: the knee swings; hip and foot stay.",
        Joint::Hand(true) if both => "Drag: it slides along the weapon.",
        Joint::Hand(_) if both => {
            "Drag: the weapon goes along, and the left hand with it. To hold it elsewhere, drag the \
             green point beside the fist."
        }
        Joint::Hand(_) => "Drag: the arm follows.",
        Joint::Foot(_) => "Drag: the foot goes there and the leg follows. Near the floor it lands.",
        Joint::Slide(_) => {
            "Drag: the hand slides along the weapon and the arm follows. The weapon and the other \
             hand stay."
        }
        Joint::Tip => {
            "Drag: the weapon points there. Shift: fists and arms turn about it. To roll it in the \
             fists, drag the ring round it."
        }
        Joint::Roll => {
            "Drag across the weapon: it rolls about itself in the fists, and the hands stay. Ctrl: \
             slowly."
        }
    }
}

/// Small words, and the room under them.
fn say<C: Canvas>(ui: &mut Ui<'_, C>, inner: &mut Rect, ink: Ink, words: &str, gap: f32) {
    let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
    let used = ui.words(Style::Small, ink, at, words);
    inner.cut_top(used + gap * ui.scale);
}

/// What it begins from and what takes it away; and the question before keys are thrown away.
fn begins_anew<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let (s, h, moves) = (ui.scale, ui.button_height(), desk.moves_by_hand());
    let button = |ui: &mut Ui<'_, C>, inner: &mut Rect, words: [(&str, &str); 2]| {
        let row = inner.cut_top(h + 5.0 * s);
        let row = Rect::new(row.x, row.y, row.w, h);
        let mut row = Row::new(row, 6.0 * s);
        let cells = [row.take(118.0 * s), row.rest()];
        [0, 1].map(|i| {
            let (key, words) = words[i];
            ui.button(Id::of("pose.own", key), cells[i], words)
        })
    };
    let begins = |desk: &mut Desk, asks: Asks| match asks {
        Asks::Away => desk.drop_pose(),
        Asks::Game => {
            desk.begin_from_the_game();
        }
        Asks::Stand => desk.begin_standing(),
        Asks::Film => desk.make_of_take(false),
    };
    // (What throws away more than it says is asked first; what throws nothing away is done.)
    let wants = |desk: &mut Desk, asks: Asks| match asks == Asks::Away || desk.has_work() {
        true => desk.posing.asks = Some(asks),
        false => begins(desk, asks),
    };
    if let Some(asks) = desk.posing.asks {
        let (words, ways) = asked(desk, asks);
        say(ui, inner, Ink::Gold, &words, 4.0);
        match button(ui, inner, ways) {
            [true, _] => begins(desk, asks),
            [_, true] => desk.posing.asks = None,
            _ => {}
        }
    } else if moves {
        if let Some(why) = desk.film_is_gone() {
            let words = format!(
                "The film itself cannot be shown: {why}. The movement is whole without it."
            );
            say(ui, inner, Ink::Gold, &words, 4.0);
        } else if desk.words_of_cut().is_some() {
            let row = inner.cut_top(h + 3.0 * s);
            let at = Rect::new(row.x, row.y, row.w, h);
            if ui.button(id!("pose.own.film"), at, "Open the take under it") {
                desk.open_take_under();
                return;
            }
            let words = "To cut it elsewhere, or to put another take under your keys: they stay.";
            say(ui, inner, Ink::Dim, words, 6.0);
        }
        say(ui, inner, Ink::Bone, &desk.words_of_base(), 4.0);
        let ways = [("game", "The game's movement"), ("stand", "Standing")];
        match button(ui, inner, ways) {
            [true, _] => wants(desk, Asks::Game),
            [_, true] => wants(desk, Asks::Stand),
            _ => {}
        }
        let words = "The game's: it goes on under your keys, and each changes it from the key \
                     before to the key after. Standing: nothing goes on under them.";
        say(ui, inner, Ink::Dim, words, 5.0);
        let row = inner.cut_top(h + 7.0 * s);
        let at = Rect::new(row.x, row.y, row.w, h);
        if ui.button(id!("pose.own.give"), at, "Take it away: as everybody's") {
            desk.posing.asks = Some(Asks::Away);
        }
    } else {
        let ways = [("stand", "Begin from standing"), ("give", "As everybody's")];
        match button(ui, inner, ways) {
            [true, _] => wants(desk, Asks::Stand),
            [_, true] => wants(desk, Asks::Away),
            _ => {}
        }
        let words = match desk.done().is_some() {
            true => {
                "Begin from standing: the body stands still, and nothing of the game's movement goes \
                 on under your keys. As everybody's: yours is taken away, and the game's is back."
            }
            false => {
                "Begin from standing: the body stands up, the hands stay where they hold the weapon. As \
                 everybody's: this pose is taken away, and everybody's numbers (fist, points, edge), \
                 which move nothing here, are back."
            }
        };
        say(ui, inner, Ink::Dim, words, 6.0);
    }
}

/// What is to be said at the points, the picked one's first, and the buttons that cure it. (Here and
/// not over the body: a plate there is in the way of what it is about.)
fn told<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect, joint: Option<Joint>) {
    for (at, words) in desk.told_of_points() {
        let words = match Some(at) == joint {
            true => words,
            false => format!("{}: {words}", capital(at.named().1)),
        };
        say(ui, inner, Ink::Gold, &words, 4.0);
    }
    let h = ui.button_height();
    for (i, (cure, words)) in desk.cures().into_iter().enumerate() {
        let row = inner.cut_top(h + 5.0 * ui.scale);
        let at = Rect::new(row.x, row.y, row.w, h);
        if ui.button(Id::of("pose.own.cure", &i.to_string()), at, &words) {
            return desk.cure(cure);
        }
    }
}

/// A heading of the side.
fn title<C: Canvas>(ui: &mut Ui<'_, C>, inner: &mut Rect, words: &str) {
    let row = inner.cut_top(ui.line_of(Style::Head) + 2.0 * ui.scale);
    ui.text(Style::Head, Ink::Bone, row.x, row.y, words);
}

/// Of a blow or a skill: where it cuts, how fast it goes by, and what can be done where that is too
/// fast to be seen.
fn the_time<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let Some(parts) = desk.parts_of_time() else {
        return;
    };
    let (s, h) = (ui.scale, ui.button_height());
    title(ui, inner, "How fast it goes by");
    let cast = parts.len() == 1;
    for (name, his, game) in parts {
        let words = match his > 0.0 && game > 0.0 {
            true => format!(
                "{}: {his:.2} s here, {game:.2} s played: {:.1} times as fast.",
                capital(name),
                his / game
            ),
            false => format!("{}: {his:.2} s here.", capital(name)),
        };
        say(ui, inner, Ink::Dim, &words, 0.0);
    }
    inner.cut_top(4.0 * s);
    let row = inner.cut_top(h + 5.0 * s);
    let row = Rect::new(row.x, row.y, row.w, h);
    let cells = Row::new(row, 6.0 * s).split(if cast { 1 } else { 2 });
    let first = if cast {
        "It leaves here"
    } else {
        "It cuts from here"
    };
    if ui.button(id!("pose.part.here.strike"), cells[0], first) {
        desk.mark_here(Part::Strike);
    }
    if !cast && ui.button(id!("pose.part.here.rest"), cells[1], "To here") {
        desk.mark_here(Part::Rest);
    }
    let Some(words) = desk.told_of_haste() else {
        inner.cut_top(3.0 * s);
        return;
    };
    say(ui, inner, Ink::Gold, &words, 4.0);
    if desk.has_an_unseen_end() {
        let row = inner.cut_top(h + 4.0 * s);
        let at = Rect::new(row.x, row.y, row.w, h);
        if ui.button(
            id!("pose.part.end"),
            at,
            "Let it end where the game leaves it",
        ) {
            desk.end_where_it_is_left();
        }
    }
    if desk.is_a_blow() {
        let row = inner.cut_top(h + 7.0 * s);
        let at = Rect::new(row.x, row.y, row.w, h);
        if ui.button(id!("pose.part.speed"), at, "Set how fast the skill is") {
            desk.show_speed(true);
        }
    }
}

/// How it is on all the bodies, and what takes the weapon out of them; and which keys are the
/// bench's then.
fn on_every_body<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let (s, h) = (ui.scale, ui.button_height());
    title(ui, inner, "On every body");
    let Some((words, bad)) = desk.told_of_every() else {
        return say(ui, inner, Ink::Dim, "Looking at every body ...", 6.0);
    };
    say(
        ui,
        inner,
        if bad { Ink::Gold } else { Ink::Dim },
        &words,
        4.0,
    );
    let into = desk.goes_into_a_body();
    let keys = desk.posed().map_or(0, |p| p.aside.len());
    let row = inner.cut_top(h + 4.0 * s);
    let at = Rect::new(row.x, row.y, row.w, h);
    if keys == 0 {
        let off = (!into).then_some("It is in none of the bodies: there is nothing to move");
        let id = id!("pose.own.out");
        if ui.button_or(id, at, "Move the weapon out of the body", off) {
            desk.move_out();
        }
        let words = "One push for the whole movement and for every body, laid over your keys as green \
                     ones of the bench's.";
        if into {
            say(ui, inner, Ink::Dim, words, 7.0);
        }
        return;
    }
    let [a, b] = [0, 1].map(|i| Row::new(at, 6.0 * s).split(2)[i]);
    if ui.button(id!("pose.own.out"), a, "Move it out anew") {
        desk.move_out();
    } else if ui.button(id!("pose.own.out.away"), b, "Take that out") {
        desk.take_aside_out();
    }
    let words = desk.words_of_bench_keys();
    say(ui, inner, Ink::Good, &words, 7.0);
}

/// Which way each hand lies on the haft, and the other way at a press.
fn thumbs<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let (s, h) = (ui.scale, ui.button_height());
    let mut palms = Vec::new();
    for left in [false, true] {
        let Some((head, side)) = desk.way_of(left) else {
            continue;
        };
        let (key, this) = if left {
            ("left", "Left")
        } else {
            ("right", "Right")
        };
        let row = inner.cut_top(h + 4.0 * s);
        let row = Rect::new(row.x, row.y, row.w, h);
        let room = 84.0 * s;
        let line = row.y + (h - ui.line()) * 0.5;
        ui.text(
            Style::Text,
            Ink::Bone,
            row.x,
            line,
            &format!("{this} thumb"),
        );
        let row = Rect::new(row.x + room, row.y, row.w - room, h);
        let ways = [("head", "To its head"), ("foot", "To its foot")];
        let mut now = usize::from(!head);
        if ui.segmented(&Id::of("pose.own.thumb", key), row, &ways, &mut now) {
            return desk.turn_hand_over(left);
        }
        palms.push(match palms.is_empty() {
            true => format!("{this} palm {side}"),
            false => format!("{} palm {side}", this.to_lowercase()),
        });
    }
    if !palms.is_empty() {
        let words = format!(
            "{}, here. In {} alone, all through it.",
            palms.join(", "),
            desk.name_here()
        );
        say(ui, inner, Ink::Dim, &words, 4.0);
        for words in [false, true]
            .into_iter()
            .filter_map(|l| desk.told_of_way(l))
        {
            say(ui, inner, Ink::Dim, &words, 4.0);
        }
        inner.cut_top(2.0 * s);
    }
}

/// Where the bench has a hand turn slowly that was turned over at once; and the button that does it
/// where the movement under the keys has it still.
fn steadied<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let (s, h) = (ui.scale, ui.button_height());
    if let Some(words) = desk.words_of_steadied() {
        say(ui, inner, Ink::Good, &words, 6.0);
    }
    if !desk.can_steady() {
        return;
    }
    let words =
        "A hand turns over within a frame in the movement under your keys (the orange marks).";
    say(ui, inner, Ink::Gold, words, 3.0);
    let row = inner.cut_top(h + 7.0 * s);
    let at = Rect::new(row.x, row.y, row.w, h);
    if ui.button(id!("pose.own.steady"), at, "Let the hands turn slowly") {
        desk.steady_it();
    }
}

/// On a stride of his own: the other strides are the game's until he gives them the same.
fn to_the_strides<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let s = ui.scale;
    let others = desk.other_strides();
    if others.is_empty() {
        return;
    }
    title(ui, inner, "The other strides");
    let names: Vec<&str> = others.iter().map(|(_, name)| name.as_str()).collect();
    let theirs: Vec<&str> = (names.iter().copied())
        .filter(|name| desk.own_of(name).is_some())
        .collect();
    let (here, all) = (desk.name_here(), names.join(" and "));
    let words = match theirs.is_empty() {
        true => {
            format!("Only {here} is changed. This lays the same keys over the game's {all} too.")
        }
        false => format!(
            "You have a {} of your own. This lays the keys of {here} over the game's {all}, in the \
             place of what is set there now.",
            theirs.join(" and a ")
        ),
    };
    say(ui, inner, Ink::Dim, &words, 4.0);
    let row = inner.cut_top(ui.button_height() + 7.0 * s);
    let at = Rect::new(row.x, row.y, row.w, ui.button_height());
    let plain: Vec<String> = others.iter().map(|(d, _)| desk.word_of(*d)).collect();
    let words = format!("Give it to {} too", plain.join(" and "));
    if ui.button(id!("pose.own.strides"), at, &words) {
        desk.give_to_the_strides();
    }
}

impl Panel {
    /// The right side: the picked joint, the hands on the weapon, whose it is and what is done with
    /// the whole of it. Where the window is low it is scrolled.
    pub(super) fn posed_side<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        r: Rect,
    ) {
        let s = ui.scale;
        let mut inner = ui.panel(r, "");
        // (A blow has the two sides of the panel at its right, and little room for a title.)
        let title = match desk.is_a_blow() {
            true => "Yours".to_string(),
            false => format!("Your {}", desk.name_here()),
        };
        speed::head(ui, desk, &mut inner, &title);
        inner.cut_top(if desk.is_a_blow() { 4.0 * s } else { 0.0 });
        let mut scroll = std::mem::take(&mut self.side);
        // (Where there is more of it, a line at the foot says so, and has the place to itself.)
        let line = ui.line_of(Style::Small) + 1.0 * s;
        let more = scroll.has_more(inner.h);
        let foot = inner.y + inner.h - line;
        inner.h -= if more { line } else { 0.0 };
        let (view, top) = scroll.place(ui, input, id!("pose.side.more"), inner);
        self.sees_all_of(view);
        ui.clipped(view, |ui| {
            // (As high as it needs: what is under the foot of the window is scrolled to.)
            let mut all = Rect::new(view.x, top + 2.0 * s, view.w, 1e4);
            self.of_the_pose(ui, input, desk, &mut all);
            scroll.is(all.y - top);
        });
        if more {
            let words = "More below: turn the wheel here";
            ui.text(Style::Small, Ink::Gold, view.x, foot + 1.0 * s, words);
        }
        self.side = scroll;
    }

    fn of_the_pose<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        inner: &mut Rect,
    ) {
        // (A question stands first: it was asked by a press.)
        if desk.posing.asks.is_some() {
            begins_anew(ui, desk, inner);
        }
        let s = ui.scale;
        let Some(both) = desk.posed().map(|p| p.both) else {
            return;
        };
        self.joint(ui, input, desk, both, inner);
        if let Some(words) = desk.words_of_here() {
            say(ui, inner, Ink::Bone, &words, 4.0);
            let his = desk.stop_here().filter(|i| !desk.own_keys()[*i].is_bare());
            if his.is_some() {
                let row = inner.cut_top(ui.button_height() + 7.0 * s);
                let at = Rect::new(row.x, row.y, row.w, ui.button_height());
                let words = match desk.posed().is_some_and(|p| p.cut.is_some()) {
                    true => "This pose as the film has it",
                    false => "This pose as the game has it",
                };
                if ui.button(id!("pose.key.clear"), at, words) {
                    desk.clear_key();
                }
            }
        }
        self.hands(ui, input, desk, both, inner);
        on_every_body(ui, desk, inner);
        steadied(ui, desk, inner);
        the_time(ui, desk, inner);
        if desk.strides() {
            to_the_strides(ui, desk, inner);
        }
        title(ui, inner, "All of it");
        say(ui, inner, Ink::Dim, &desk.words_of_posed(), 6.0);
        if desk.posing.asks.is_none() {
            begins_anew(ui, desk, inner);
        }
    }

    /// The picked joint: what a drag of it does, its numbers, what it ran into.
    fn joint<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        both: bool,
        inner: &mut Rect,
    ) {
        let (s, h) = (ui.scale, ui.button_height());
        let Some(joint) = desk.posing.joint else {
            title(ui, inner, "No joint is picked");
            let words = "Press a point on the body: what it does and its numbers stand here. Pale \
                         points bend the body, blue ones are pulled and the limb follows, green ones \
                         slide a hand along the weapon, the ring rolls the weapon.";
            say(ui, inner, Ink::Dim, words, 6.0);
            return told(ui, desk, inner, None);
        };
        let (_, name) = joint.named();
        title(ui, inner, &capital(name));
        say(ui, inner, Ink::Dim, does(joint, both), 5.0);
        let high = ui.line() + 14.0 * s;
        for param in desk.params().iter().filter(|p| p.is_a_joint_s()) {
            let row = inner.cut_top(high + 2.0 * s);
            let at = Rect::new(row.x, row.y, row.w, high);
            self.number(ui, input, desk, *param, at);
        }
        inner.cut_top(3.0 * s);
        let row = inner.cut_top(h + 6.0 * s);
        let at = Rect::new(row.x, row.y, row.w, h);
        if ui.button(id!("pose.own.reset"), at, &format!("Reset the {name}")) {
            desk.reset_joint();
        }
        told(ui, desk, inner, Some(joint));
    }

    fn hands<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        both: bool,
        inner: &mut Rect,
    ) {
        let (s, h) = (ui.scale, ui.button_height());
        self.places(ui, input, desk, inner);
        if desk.holds_two() {
            if desk.can_swap() {
                let row = inner.cut_top(h + 5.0 * s);
                let at = Rect::new(row.x, row.y, row.w, h);
                if ui.button(id!("pose.own.swap"), at, "Hands change places") {
                    desk.swap_hands();
                }
            }
            let row = inner.cut_top(h + 6.0 * s);
            let row = Rect::new(row.x, row.y, row.w, h);
            let ways = [("on", "Left hand on it"), ("off", "Left hand free")];
            let mut now = usize::from(!both);
            if ui.segmented(&id!("pose.own.left"), row, &ways, &mut now) {
                desk.hold_both(now == 0);
            }
            if both && !desk.slides(true) && desk.slides(false) {
                let words = "At this moment the movement under your keys has the left hand off it: its \
                             numbers are here where it is on.";
                say(ui, inner, Ink::Dim, words, 5.0);
            }
        }
        thumbs(ui, desk, inner);
        self.roll(ui, input, desk, inner);
    }

    /// How far the weapon is rolled about itself, whose that is, and its quarter and whole turns.
    fn roll<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        inner: &mut Rect,
    ) {
        let Some(is) = desk.get(Param::Rolled) else {
            return;
        };
        let (s, h, high) = (ui.scale, ui.button_height(), ui.line() + 14.0 * ui.scale);
        let row = inner.cut_top(high + 3.0 * s);
        let at = Rect::new(row.x, row.y, row.w, high);
        self.number(ui, input, desk, Param::Rolled, at);
        let row = inner.cut_top(h + 4.0 * s);
        let row = Row::new(Rect::new(row.x, row.y, row.w, h), 5.0 * s).split(3);
        let ways = [
            ("back", "−90°", -QUARTER),
            ("on", "+90°", QUARTER),
            ("whole", "+360°", WHOLE),
        ];
        for (at, (key, words, by)) in row.into_iter().zip(ways) {
            if ui.button(Id::of("pose.own.roll", key), at, words) {
                desk.let_go();
                desk.set(Param::Rolled, is + by);
                desk.let_go();
            }
        }
        if let Some(words) = desk.told_of_rolled_hand() {
            say(ui, inner, Ink::Gold, &words, 3.0);
        }
        say(ui, inner, Ink::Dim, &desk.words_of_roll(), 7.0);
    }

    /// Where along the weapon this pose has each hand, and the way back to where the weapon's grip
    /// has it.
    fn places<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        inner: &mut Rect,
    ) {
        let s = ui.scale;
        let hands = [(Param::RightAt, false), (Param::LeftAt, true)];
        let mut hands = hands.into_iter().filter(|(_, left)| desk.slides(*left));
        let hands: [Option<_>; 2] = [hands.next(), hands.next()];
        let Some(first) = hands[0] else { return };
        let weapon = words_of(&desk.weapon);
        let row = inner.cut_top(ui.line_of(Style::Head) + 2.0 * s);
        let title = match hands[1] {
            Some(_) => format!("Hands on the {weapon}"),
            None => format!("Hand on the {weapon}"),
        };
        ui.text(Style::Head, Ink::Bone, row.x, row.y, &title);
        let words = match desk.moves_by_hand() {
            false => {
                format!(
                    "In {} alone. Grip in the fist stays the {weapon}'s for everything \
                     else. Or drag the green point beside a fist.",
                    desk.name_here()
                )
            }
            true => match desk.words_of_both() {
                Some(words) => format!("One place each, all through it. {words}"),
                None => "One place each, all through it. Or drag a green point.".into(),
            },
        };
        let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
        let used = ui.words(Style::Small, Ink::Dim, at, &words);
        inner.cut_top(used + 5.0 * s);
        let (high, h) = (ui.line() + 14.0 * s, ui.button_height());
        let mut back = Vec::new();
        for (param, left) in [Some(first), hands[1]].into_iter().flatten() {
            let row = inner.cut_top(high + 3.0 * s);
            let at = Rect::new(row.x, row.y, row.w, high);
            self.number(ui, input, desk, param, at);
            let Some((place, own)) = desk.grip_s_place(left) else {
                continue;
            };
            let id = Id::of("pose.own.place", if left { "left" } else { "right" });
            let led = desk.is_led(left);
            let (words, off) = match (own, led) {
                (true, true) => ("As the movement has it".to_string(), None),
                (true, _) => (format!("As the weapon's: {place:.0} cm"), None),
                (_, true) => ("It is as the movement has it".into(), Some("")),
                _ => ("It is as the weapon's".into(), Some("")),
            };
            if desk.words_of_cut().is_some() {
                // (Of a film: where he had it.)
                if let Some((cm, false)) = desk.place_as_filmed(left) {
                    let hand = if left { "Left" } else { "Right" };
                    back.push((id, format!("{hand} to {cm:.0}, as filmed"), left));
                }
                continue;
            }
            if desk.moves_by_hand() {
                // (A movement has more to show: nothing where there is nothing to give back, and
                // both hands' ways back in one row.)
                let hand = if left { "Left" } else { "Right" };
                let words = match led {
                    true => format!("{hand} as it was"),
                    false => format!("{hand} to {place:.0} again"),
                };
                back.extend(own.then_some((id, words, left)));
                continue;
            }
            let row = inner.cut_top(h + 7.0 * s);
            let at = Rect::new(row.x, row.y, row.w, h);
            if ui.button_or(id, at, &words, off) {
                desk.give_place(left);
            }
        }
        if !back.is_empty() {
            let row = inner.cut_top(h + 5.0 * s);
            let row = Row::new(Rect::new(row.x, row.y, row.w, h), 6.0 * s).split(back.len());
            for (at, (id, words, left)) in row.into_iter().zip(back) {
                if ui.button(id, at, &words) {
                    match desk.words_of_cut() {
                        Some(_) => desk.hand_as_filmed(left),
                        None => desk.give_place(left),
                    }
                }
            }
        }
        inner.cut_top(3.0 * s);
    }
}

/// One body large, the three, or every one there is: beside the camera's own buttons.
pub fn how_many<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, at: Rect) {
    let mut now = match (desk.sheet(), desk.posing.large) {
        (true, _) => 2,
        (_, true) => 0,
        _ => 1,
    };
    let ways = [
        ("one", "One body"),
        ("three", "Three"),
        ("all", "All bodies"),
    ];
    if ui.segmented(&id!("pose.own.many"), at, &ways, &mut now) {
        desk.posing.sheet = now == 2;
        desk.posing.large = now != 1;
    }
}

/// A round spot (the canvas has rectangles alone).
fn dot<C: Canvas>(ui: &mut Ui<'_, C>, (x, y): (f32, f32), radius: f32, ink: [f32; 4]) {
    let rows = radius.round() as i32;
    for i in -rows..rows {
        let off = i as f32 + 0.5;
        let half = (radius * radius - off * off).max(0.0).sqrt();
        let left = (x - half).round();
        let wide = (x + half).round() - left;
        ui.canvas.rect(left, y.round() + i as f32, wide, 1.0, ink);
    }
}

/// A ring round the weapon, as if seen aslant: wide across it, flat along it, open where the weapon
/// is before it.
fn ring<C: Canvas>(ui: &mut Ui<'_, C>, at: (f32, f32), way: (f32, f32), large: f32, ink: [f32; 4]) {
    const DOTS: usize = 56;
    let s = ui.scale;
    let (wide, flat) = (ROUND * s * large.sqrt(), ROUND * FLAT * s * large.sqrt());
    for (radius, ink) in [(2.4 * s, RING), (1.4 * s, ink)] {
        for i in 0..DOTS {
            let round = i as f32 / DOTS as f32 * std::f32::consts::TAU;
            let (across, along) = (round.cos() * wide, round.sin() * flat);
            // (Its far side is behind the weapon.)
            if along > 0.0 && across.abs() < wide * 0.35 {
                continue;
            }
            let x = at.0 - way.1 * across + way.0 * along;
            let y = at.1 + way.0 * across + way.1 * along;
            dot(ui, (x, y), radius, ink);
        }
    }
}

/// The points on the body, and what is said beside them.
pub fn draw<C: Canvas>(ui: &mut Ui<'_, C>, input: &UiInput, desk: &Desk, free: Rect) {
    let s = ui.scale;
    let told = desk.told_of_points();
    let hot = match desk.grabs() {
        true => None,
        false => desk.point_at(input.cursor, NEAR * s),
    };
    let points = &desk.posing.points;
    for p in points {
        let (key, name) = p.joint.named();
        let picked = desk.posing.joint == Some(p.joint);
        let tells = told.iter().any(|(j, _)| *j == p.joint);
        let near = NEAR * s;
        let r = Rect::new(p.at.0 - near, p.at.1 - near, near * 2.0, near * 2.0);
        let _ = ui.spot(&Id::of("pose.joint", key), r, name, picked);
        let ink = match (picked, tells, p.joint.pulls()) {
            (_, true, _) => TELLS,
            (true, ..) => FOCUS,
            _ if p.way.is_some() => SLIDES,
            (_, _, true) => PULLED,
            _ => TEXT,
        };
        let large = if picked || hot == Some(p.joint) {
            6.0
        } else {
            4.5
        };
        ui.canvas.layer(LAYER_INK);
        if let (Joint::Roll, Some(way)) = (p.joint, p.way) {
            let ink = if ink == SLIDES { ROLLS } else { ink };
            ring(ui, p.at, way, large / 4.5, ink);
            continue;
        }
        // (One that slides has a smaller one before and behind it: the way it goes.)
        for (x, y) in p.way.into_iter().flat_map(|(x, y)| [(x, y), (-x, -y)]) {
            let at = (p.at.0 + x * 9.0 * s, p.at.1 + y * 9.0 * s);
            dot(ui, at, 3.0 * s, RING);
            dot(ui, at, 2.0 * s, ink);
        }
        dot(ui, p.at, (large + 1.0) * s, RING);
        dot(ui, p.at, large * s, ink);
    }
    let at_of = |joint: Joint| points.iter().find(|p| p.joint == joint).map(|p| p.at);
    // (The name of what is under the pointer, or in the hand. What is picked and let go of has its
    // name at the side: a plate here is in the way of the body.)
    let named = hot.or(desk.posing.joint.filter(|_| desk.grabs()));
    let mut taken: Vec<Rect> = Vec::new();
    let mut plate = |ui: &mut Ui<'_, C>, at: (f32, f32), ink: Ink, style: Style, words: &str| {
        let wide = ui.measure(style, words).min(SAID * s) + 10.0 * s;
        let lines = (ui.measure(style, words) / (SAID * s - 14.0 * s))
            .ceil()
            .max(1.0);
        let high = lines * ui.line_of(style) + 6.0 * s;
        // (Beside its point, on the side with more room; and under what is there already.)
        let right = at.0 + 14.0 * s + wide < free.x + free.w;
        let x = match right {
            true => at.0 + 14.0 * s,
            false => at.0 - 14.0 * s - wide,
        };
        let mut r = Rect::new(x.max(free.x), at.1 - high * 0.5, wide, high);
        while let Some(t) = taken.iter().find(|t| t.meet(r).is_some()) {
            r.y = t.y + t.h + 2.0 * s;
        }
        r.y = r.y.clamp(free.y, (free.y + free.h - r.h).max(free.y));
        taken.push(r);
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(r.x, r.y, r.w, r.h, BUTTON);
        let inner = Rect::new(r.x + 5.0 * s, r.y + 3.0 * s, r.w - 8.0 * s, 0.0);
        ui.words(style, ink, inner, words);
    };
    if let Some((joint, at)) = named.and_then(|j| Some((j, at_of(j)?))) {
        let ink = if hot.is_some() { Ink::Bone } else { Ink::Gold };
        plate(ui, at, ink, Style::Text, &capital(joint.named().1));
    }
}
