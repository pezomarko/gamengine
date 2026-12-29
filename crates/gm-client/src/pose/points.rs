//! The bench's screen while a weapon's own pose is on it (LOOK.md 6.9, "A guard by hand"): the
//! points on the body, whose the pose is, and the picked joint with its numbers. The numbers of
//! everybody's guard move nothing then: they are gone, and it is said why.

use super::desk::{Desk, Param};
use super::joints::Joint;
use super::panel::{BAR, Panel, fitting, ink_of, words_of};
use super::posing::NEAR;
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
    let does = match desk.action()? {
        "guard" => "guard",
        _ => "way to stand",
    };
    let this = words_of(&desk.weapon);
    Some((
        format!("Make the {this}'s own {does}"),
        match does {
            "guard" => format!(
                "The whole body: drag its joints (back, head, arms, legs). For the {this} alone; \
                 everybody's guard stays as it is."
            ),
            // (A carry has the build's word on the hold's other weapons under its numbers.)
            _ => String::new(),
        },
    ))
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
    let Some((words, told)) = makes(desk) else {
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

/// The strip under the top bar: what is on the body, and what a hand does to it.
pub fn strip<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
    let name = desk.pose_key().map(|k| desk.name_of_posed(&k));
    let name = capital(&name.unwrap_or_default());
    let x = r.x + 8.0 * s;
    ui.text(Style::Head, Ink::Gold, x, r.y + 5.0 * s, &name);
    let words = [
        "Drag a point. Pale: it bends the body there. Blue: it is pulled, and the arm or the leg \
         follows. Green, beside a fist: that hand slides along the weapon, and the weapon stays.",
        "Shift and drag: turn it round. Ctrl: slower. Esc, or the right button, before you let go: \
         put it back.",
    ];
    let line = ui.line_of(Style::Small);
    for (i, words) in words.iter().enumerate() {
        let words = fitting(ui, words, r.w - 16.0 * s);
        let y = r.y + 7.0 * s + ui.button_height() + line * i as f32;
        ui.text(Style::Small, Ink::Dim, x, y, &words);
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
        let title = match desk.action() {
            Some("guard") => format!("{}'s own guard", words_of(&desk.weapon)),
            _ => format!("{}'s own standing", words_of(&desk.weapon)),
        };
        let mut inner = ui.panel(r, "");
        self.sees_all_of(inner);
        let row = inner.cut_top(ui.line_of(Style::Head) + 4.0 * s);
        ui.text(Style::Head, Ink::Gold, row.x, row.y, &title);
        let say = |ui: &mut Ui<'_, C>, inner: &mut Rect, ink: Ink, words: &str, gap: f32| {
            let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
            let used = ui.words(Style::Small, ink, at, words);
            inner.cut_top(used + gap * s);
        };
        say(ui, &mut inner, Ink::Dim, &desk.words_of_posed(), 6.0);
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
        if desk.posing.asks {
            let words = "Take this pose away? The weapon has everybody's again.";
            say(ui, &mut inner, Ink::Gold, words, 4.0);
            let ways = [("away", "Take it away"), ("keep", "Keep it")];
            match button(ui, &mut inner, ways) {
                [true, _] => desk.drop_pose(),
                [_, true] => desk.posing.asks = false,
                _ => {}
            }
        } else {
            let ways = [("stand", "Begin from standing"), ("give", "As everybody's")];
            match button(ui, &mut inner, ways) {
                [true, _] => desk.begin_standing(),
                [_, true] => desk.posing.asks = true,
                _ => {}
            }
            let words = "Begin from standing: the body stands up, the hands stay where they hold \
                         the weapon. As everybody's: this pose is taken away, and everybody's \
                         numbers (fist, points, edge), which move nothing here, are back.";
            say(ui, &mut inner, Ink::Dim, words, 6.0);
        }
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
        let what = match desk.action() {
            Some("guard") => "guard",
            _ => "way to stand",
        };
        let words = format!(
            "In this {what} alone. Grip in the fist stays the {weapon}'s for everything else. Or drag \
             the green point beside a fist."
        );
        let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
        let used = ui.words(Style::Small, Ink::Dim, at, &words);
        inner.cut_top(used + 5.0 * s);
        let (high, h) = (ui.line() + 14.0 * s, ui.button_height());
        for (param, left) in [Some(first), hands[1]].into_iter().flatten() {
            let row = inner.cut_top(high + 3.0 * s);
            let at = Rect::new(row.x, row.y, row.w, high);
            self.number(ui, input, desk, param, at);
            let Some((place, own)) = desk.grip_s_place(left) else {
                continue;
            };
            let row = inner.cut_top(h + 7.0 * s);
            let at = Rect::new(row.x, row.y, row.w, h);
            let id = Id::of("pose.own.place", if left { "left" } else { "right" });
            let (words, off) = match own {
                true => (format!("As the weapon's: {place:.0} cm"), None),
                false => ("It is as the weapon's".to_string(), Some("")),
            };
            if ui.button_or(id, at, &words, off) {
                desk.give_place(left);
            }
        }
        inner.cut_top(3.0 * s);
    }

    /// Under the picture: no time line, for it is one held pose; and that the game has it not.
    pub(super) fn posed_bottom<C: Canvas>(&self, ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
        let s = ui.scale;
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
        let row = Rect::new(8.0 * s, r.y + 6.0 * s, r.w - 16.0 * s, ui.button_height());
        super::panel::buttons(ui, desk, row);
        let line = ui.line_of(Style::Small);
        let (room, mut y) = (r.w - 16.0 * s, row.y + row.h + 10.0 * s);
        let mut say = |ui: &mut Ui<'_, C>, ink: Ink, words: &str| {
            let words = fitting(ui, words, room);
            ui.text(Style::Small, ink, 8.0 * s, y, &words);
            y += line + 2.0 * s;
        };
        let what = desk.action().unwrap_or("guard");
        let what = if what == "guard" { "guards" } else { "stands" };
        let round = desk.round().map_or(String::new(), |secs| {
            let secs = format!("{secs:.1}");
            let secs = secs.strip_suffix(".0").unwrap_or(&secs);
            format!(" and goes round every {secs} seconds")
        });
        let words = format!(
            "One held pose that breathes{round}: it has no keyframes and no time line. Play shows it; \
             stop to take hold of a point again."
        );
        say(ui, Ink::Bone, &words);
        let others = desk.told_of_others();
        if !others.is_empty() {
            say(ui, Ink::Gold, &others);
        } else if let Some(words) = desk.told_of_flesh() {
            say(ui, Ink::Dim, &words);
        }
        let words = format!(
            "Not in the game yet: there the {} still {what} as everybody does. Save keeps your pose \
             in a file of its own.",
            words_of(&desk.weapon)
        );
        say(ui, Ink::Gold, &words);
        // (The build's word is on the tables: it says nothing of this pose.)
        let (words, news) = desk.says_the_build();
        let good = news == super::verdict::News::Good;
        let ink = if good { Ink::Dim } else { ink_of(news) };
        say(ui, ink, &format!("The tables, without this pose: {words}"));
        let y = r.y + r.h - 13.0 * s;
        let help = "Up, Down: the lit number (Shift: ten steps)   Page Up, Page Down: another number   \
                    Hold X: as saved";
        match desk.said.0.is_empty() {
            true => ui.text(Style::Small, Ink::Dim, 8.0 * s, y, help),
            false => {
                let said = fitting(ui, &desk.said.0, room);
                ui.text(Style::Small, ink_of(desk.said_news()), 8.0 * s, y, &said)
            }
        };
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
    // (The name of what is under the pointer, or in the hand.)
    let named = hot.or(desk.posing.joint);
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
