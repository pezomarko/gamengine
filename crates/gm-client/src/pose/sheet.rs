//! *All bodies* (LOOK.md 6.9, "On every body"): the sheet of them, each in a cell with its worst
//! numbers, and the lane under the time line that says where in a movement which body has the weapon
//! in it.

use super::clear::IN;
use super::desk::Desk;
use super::every::{OFF, Worst};
use super::panel::{BAR, fitting, words_of};
use crate::ui::{
    BUTTON, Canvas, EDGE, FOCUS, Id, Ink, LAYER_INK, LAYER_PLATES, Rect, Style, Ui, UiInput, WELL,
};

/// The words under a body, dots.
const WORDS: f32 = 52.0;
/// The gap between two cells, dots.
const GAP: f32 = 4.0;
/// How high the lane is, dots: it lies right under the line.
pub const LANE: f32 = 4.0;
/// The weapon in a body; a left palm off the weapon.
const INTO: [f32; 3] = [0.90, 0.16, 0.08];
const PALM: [f32; 3] = [0.98, 0.62, 0.12];

/// The cells of so many bodies in a part of the window: what each body is seen in, and its words.
pub fn cells(free: Rect, s: f32, n: usize) -> Vec<(Rect, Rect)> {
    let gap = GAP * s;
    let of = |cols: usize| {
        let rows = n.div_ceil(cols).max(1);
        let w = (free.w - gap * (cols + 1) as f32) / cols as f32;
        let h = (free.h - gap * (rows + 1) as f32) / rows as f32;
        (cols, w, h)
    };
    // (As large as they get: a body with its weapon is about as wide as four fifths of its height.)
    let large = |(_, w, h): &(usize, f32, f32)| (w / 0.8).min(h - WORDS * s);
    let best = (1..=n.max(1)).map(of);
    let best = best.max_by(|a, b| large(a).total_cmp(&large(b)));
    let (cols, w, h) = best.unwrap_or((1, free.w, free.h));
    (0..n)
        .map(|i| {
            let x = free.x + gap + (i % cols) as f32 * (w + gap);
            let y = free.y + gap + (i / cols) as f32 * (h + gap);
            let low = WORDS * s;
            (
                Rect::new(x, y, w, (h - low).max(1.0)),
                Rect::new(x, y + h - low, w, low),
            )
        })
        .collect()
}

/// The sheet over the bodies: whose each is, its worst numbers; a press makes that one large.
pub fn draw<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, free: Rect) {
    let s = ui.scale;
    let mut pressed = None;
    let here = desk.every.at(desk.t).cloned().unwrap_or_default();
    let two = desk.posed().map_or(desk.holds_two(), |p| p.both);
    let worst: Vec<[Worst; 3]> = (0..desk.bodies.len())
        .map(|b| desk.every.worst(b))
        .collect();
    for (i, (seen, words)) in cells(free, s, desk.bodies.len()).into_iter().enumerate() {
        let key = desk.bodies[i].key.clone();
        let name = words_of(&key);
        let whole = Rect::new(seen.x, seen.y, seen.w, seen.h + words.h);
        let large = desk.three[1] == i;
        let spot = ui.spot(&Id::of("pose.sheet", &key), whole, &name, large);
        if spot.pressed {
            pressed = Some(i);
        }
        ui.canvas.layer(LAYER_PLATES);
        // (Wood between the cells, as beside every picture.)
        let gap = GAP * s;
        for (x, y, w, h) in [
            (whole.x - gap, whole.y - gap, whole.w + 2.0 * gap, gap),
            (whole.x - gap, whole.y + whole.h, whole.w + 2.0 * gap, gap),
            (whole.x - gap, whole.y, gap, whole.h),
            (whole.x + whole.w, whole.y, gap, whole.h),
        ] {
            ui.canvas.rect(x, y, w, h, BAR);
        }
        let ink = if spot.hot || large { FOCUS } else { EDGE };
        for (x, y, w, h) in [
            (whole.x, whole.y, whole.w, s),
            (whole.x, whole.y + whole.h - s, whole.w, s),
            (whole.x, whole.y, s, whole.h),
            (whole.x + whole.w - s, whole.y, s, whole.h),
        ] {
            ui.canvas.rect(x, y, w, h, ink);
        }
        (ui.canvas).rect(words.x + s, words.y, words.w - 2.0 * s, words.h - s, WELL);
        let left = words.x + 5.0 * s;
        let room = words.w - 9.0 * s;
        let ink = if large { Ink::Gold } else { Ink::Bone };
        // (At the right of its name how it is in this very moment: that is what is seen.)
        let now = here.get(i).map_or(0.0, |c| c.inside);
        let (told, bad) = match (spot.hot, now > IN) {
            (true, _) => ("press: large".to_string(), Ink::Gold),
            (_, true) => (format!("here {now:.0} cm in"), Ink::Bad),
            _ => (String::new(), Ink::Dim),
        };
        let wide = ui.measure(Style::Small, &told);
        ui.text(
            Style::Small,
            bad,
            left + room - wide,
            words.y + 3.0 * s,
            &told,
        );
        let head = fitting(ui, &name, room - wide - 4.0 * s);
        ui.text(Style::Text, ink, left, words.y + 2.0 * s, &head);
        let mut y = words.y + 14.0 * s;
        for (bad, told) in lines(worst[i], two) {
            let ink = if bad { Ink::Bad } else { Ink::Dim };
            let told = fitting(ui, &told, room);
            ui.text(Style::Small, ink, left, y, &told);
            y += ui.line_of(Style::Small);
        }
    }
    if let Some(body) = pressed {
        desk.make_large(body);
    }
}

/// A body's three lines, its worst at any moment, and which of them is bad news.
fn lines([into, palm, foot]: [Worst; 3], two: bool) -> [(bool, String); 3] {
    let weapon = match into.cm > IN {
        true => format!("In the body {:.0} cm, {:.2} s", into.cm, into.t),
        false => "Clear of the body".into(),
    };
    let hand = match palm.cm > OFF {
        _ if !two => "Left hand free".into(),
        true => format!("Left palm {:.0} cm off, {:.2} s", palm.cm, palm.t),
        false => "Left palm on the weapon".into(),
    };
    let stands = match foot.cm {
        cm if cm > OFF => format!("Foot {cm:.0} cm up, {:.2} s", foot.t),
        cm if cm < -OFF => format!("Foot {:.0} cm too low, {:.2} s", -cm, foot.t),
        _ => "Feet on the floor".into(),
    };
    [
        (into.cm > IN, weapon),
        (palm.cm > OFF, hand),
        (foot.cm.abs() > OFF, stands),
    ]
}

/// The lane under the time line `r`: where the weapon is in one of the bodies, the deeper the
/// stronger, or a left palm off it. The place the pointer is on is remembered; a press goes there.
pub fn lane<C: Canvas>(ui: &mut Ui<'_, C>, input: &UiInput, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    let at = Rect::new(r.x, r.y + r.h + s, r.w, LANE * s);
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(at.x, at.y, at.w, at.h, BUTTON);
    ui.canvas.layer(LAYER_INK);
    ui.text(
        Style::Small,
        Ink::Dim,
        8.0 * s,
        at.y + 5.0 * s,
        "All bodies",
    );
    desk.posing.lane = None;
    let n = desk.every.times.len();
    if n < 2 {
        return;
    }
    let wide = at.w / (n - 1) as f32;
    let mut any = false;
    for (i, all) in desk.every.counts.iter().enumerate() {
        let into = all.iter().fold(0.0f32, |a, c| a.max(c.inside));
        let palm = all.iter().fold(0.0f32, |a, c| a.max(c.palm));
        let (ink, far) = match (into > IN, palm > OFF) {
            (true, _) => (INTO, into),
            (_, true) => (PALM, palm),
            _ => continue,
        };
        any = true;
        let from = (at.x + wide * (i as f32 - 0.5)).max(at.x);
        let to = (at.x + wide * (i as f32 + 0.5)).min(at.x + at.w);
        let strong = (0.35 + far / 15.0).min(1.0);
        (ui.canvas).rect(
            from,
            at.y,
            to - from,
            at.h,
            [ink[0], ink[1], ink[2], strong],
        );
    }
    let spot = ui.spot(&Id::lit("pose.lane"), at, "All bodies", false);
    if !any || !spot.hot && !spot.pressed {
        return;
    }
    let place = ((input.cursor.0 - at.x) / wide).round().max(0.0) as usize;
    let place = place.min(n - 1);
    if desk.told_of_place(place).is_none() {
        return;
    }
    desk.posing.lane = Some(place);
    if spot.pressed {
        desk.go_to_place(place);
    }
}
