//! The bench's screen while a weapon's own pose is on it (LOOK.md 6.9, "A guard by hand"): the
//! points on the body, whose the pose is, and the picked joint with its numbers. The numbers of
//! everybody's guard move nothing then: they are gone, and it is said why. Its keys in time are
//! under the picture ([`super::timeline`]).

use super::chooser::Asks as Opens;
use super::desk::{Desk, Param};
use super::joints::Joint;
use super::panel::{BAR, Panel, fitting, words_of};
use super::posing::{Asks, NEAR};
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
const RING: [f32; 4] = [0.05, 0.04, 0.03, 1.0];
/// The width of what is said beside a point, dots.
const SAID: f32 = 178.0;

/// `your own guard`: what the button on everybody's makes.
fn makes(desk: &Desk) -> Option<(String, String)> {
    let action = desk.action().filter(|_| !desk.sets_speed())?;
    let this = words_of(&desk.weapon);
    let (does, told) = match action.as_str() {
        "guard" => (
            "guard".to_string(),
            format!(
                "The whole body: drag its joints (back, head, arms, legs). For the {this} alone; \
                 everybody's guard stays as it is."
            ),
        ),
        // (A carry has the build's word on the hold's other weapons under its numbers.)
        "stand" => ("way to stand".into(), String::new()),
        other => (
            desk.words_of_action(&desk.weapon, other),
            format!(
                "A movement of the whole body: stop it anywhere, drag a joint, and that is a key. \
                 It begins as what you see. For the {this} alone."
            ),
        ),
    };
    Some((format!("Make the {this}'s own {does}"), told))
}

/// On everybody's movement: the button that makes the weapon's own, at the left of the row under
/// whose movement it is; how wide it is.
pub fn make_here<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> f32 {
    let Some((words, _)) = makes(desk).filter(|_| desk.strikes().is_some()) else {
        return 0.0;
    };
    let wide = ui.measure(Style::Head, &words) + 16.0 * ui.scale;
    let at = Rect::new(r.x, r.y, wide.min(r.w * 0.5), r.h);
    if ui.button_lead(&id!("pose.own.make"), at, &words, None) {
        desk.make_pose();
    }
    at.w
}

/// The same in words, where a movement is told of.
pub fn told_of_make(desk: &Desk) -> Option<String> {
    let (words, told) = makes(desk).filter(|_| desk.strikes().is_some())?;
    Some(format!("{words} (over the bodies). {told}"))
}

/// On everybody's guard (carry): the button that makes the weapon's own, and what it gives.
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
    let row = inner.cut_top(ui.button_height() + 3.0 * s);
    let at = Rect::new(row.x, row.y, row.w, ui.button_height());
    let pressed = ui.button_lead_key(&id!("pose.own.make"), at, &words, "", None);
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

/// The strip under the top bar: what is on the body, and what a hand does to it. A movement of one
/// skill has the list of the others at its right, as everybody's has.
pub fn strip<C: Canvas>(ui: &mut Ui<'_, C>, desk: &Desk, r: Rect) -> Option<Opens> {
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
    let name = desk.pose_key().map(|k| desk.name_of_posed(&k));
    let name = capital(&name.unwrap_or_default());
    let x = r.x + 8.0 * s;
    ui.text(Style::Head, Ink::Gold, x, r.y + 5.0 * s, &name);
    let moves = desk.moves_by_hand();
    let mut opens = None;
    if let Some(m) = desk.strikes().filter(|_| moves) {
        let at = Rect::new(
            r.x + r.w - 214.0 * s,
            r.y + 3.0 * s,
            206.0 * s,
            ui.button_height(),
        );
        let words = format!("For: {}", desk.words_of_player(&m.player));
        let words = ui.fit_text(at.w - 10.0 * s, &words);
        if ui.button(id!("pose.who"), at, &words) {
            opens = Some(Opens::Who);
        }
    }
    let second = match moves {
        true => {
            "A diamond on the time line is a key: the whole body at that second (hollow: \
             nothing changed there). Stop anywhere, drag a point: a new key. Shift: turn it round. Ctrl: \
             slower. Esc: put it back."
        }
        false => {
            "Shift and drag: turn it round. Ctrl: slower. Esc, or the right button, before you let \
             go: put it back."
        }
    };
    let words = [
        "Drag a point. Pale: it bends the body there. Blue: it is pulled, and the arm or the leg \
         follows. Green, beside a fist: that hand slides along the weapon, and the weapon stays.",
        second,
    ];
    let line = ui.line_of(Style::Small);
    for (i, words) in words.iter().enumerate() {
        let words = fitting(ui, words, r.w - 16.0 * s);
        let y = r.y + 7.0 * s + ui.button_height() + line * i as f32;
        ui.text(Style::Small, Ink::Dim, x, y, &words);
    }
    opens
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
        Joint::Tip => "Drag: the weapon points there. Shift: it turns about itself.",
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
        Asks::Film => desk.make_of_take(),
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
        let words = "Begin from standing: the body stands up, the hands stay where they hold \
                     the weapon. As everybody's: this pose is taken away, and everybody's \
                     numbers (fist, points, edge), which move nothing here, are back.";
        say(ui, inner, Ink::Dim, words, 6.0);
    }
}

impl Panel {
    /// The right side: whose it is, what is done with the whole of it, the picked joint.
    pub(super) fn posed_side<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        desk: &mut Desk,
        r: Rect,
    ) {
        let s = ui.scale;
        let h = ui.button_height();
        let moves = desk.moves_by_hand();
        let action = desk.action().unwrap_or_default();
        let title = match action.as_str() {
            "guard" => format!("{}'s own guard", words_of(&desk.weapon)),
            "stand" => format!("{}'s own standing", words_of(&desk.weapon)),
            other => format!("Own {}", desk.words_of_action(&desk.weapon, other)),
        };
        let mut inner = ui.panel(r, "");
        self.sees_all_of(inner);
        speed::head(ui, desk, &mut inner, &title);
        inner.cut_top(if moves { 4.0 * s } else { 0.0 });
        say(ui, &mut inner, Ink::Dim, &desk.words_of_posed(), 6.0);
        begins_anew(ui, desk, &mut inner);
        let Some(both) = desk.posed().map(|p| p.both) else {
            return;
        };
        if desk.holds_two() {
            let row = inner.cut_top(h + 8.0 * s);
            let row = Rect::new(row.x, row.y, row.w, h);
            let ways = [("on", "Left hand on it"), ("off", "Left hand free")];
            let mut now = usize::from(!both);
            if ui.segmented(&id!("pose.own.left"), row, &ways, &mut now) {
                desk.hold_both(now == 0);
            }
        }
        self.places(ui, input, desk, &mut inner);
        let Some(joint) = desk.posing.joint else {
            let words = "No point is picked. Press one on the body: what it does and its numbers \
                         stand here.";
            return say(ui, &mut inner, Ink::Bone, words, 0.0);
        };
        let (_, name) = joint.named();
        let row = inner.cut_top(ui.line_of(Style::Head) + 2.0 * s);
        ui.text(Style::Head, Ink::Bone, row.x, row.y, &capital(name));
        say(ui, &mut inner, Ink::Dim, does(joint, both), 5.0);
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
        for (at, words) in desk.told_of_points() {
            let words = match at == joint {
                true => words,
                // (It stands at its own point already.)
                false if moves => continue,
                false => format!("{}: {words}", capital(at.named().1)),
            };
            say(ui, &mut inner, Ink::Gold, &words, 4.0);
        }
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
        let words = match desk.action().as_deref() {
            Some("guard" | "stand") | None => {
                let what = match desk.action().as_deref() {
                    Some("guard") => "guard",
                    _ => "way to stand",
                };
                format!(
                    "In this {what} alone. Grip in the fist stays the {weapon}'s for everything \
                     else. Or drag the green point beside a fist."
                )
            }
            _ => "One place each, all through it. Or drag a green point.".into(),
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
                    desk.give_place(left);
                }
            }
        }
        inner.cut_top(3.0 * s);
    }
}

/// One body large, or the three: under the camera's own buttons.
pub fn how_many<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, at: Rect) {
    let words = match desk.posing.large {
        true => "Show all three",
        false => "One body, large",
    };
    if ui.button(id!("pose.own.large"), at, words) {
        desk.posing.large = !desk.posing.large;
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
    for (joint, words) in &told {
        if let Some(at) = at_of(*joint) {
            plate(ui, at, Ink::Gold, Style::Small, words);
        }
    }
}
