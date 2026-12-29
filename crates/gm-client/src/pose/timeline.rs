//! Under the picture of a weapon's own (LOOK.md 6.9, "A movement by hand"): what plays it, what is
//! done with its keys, and its time line in seconds, where a key is a diamond and the skill's
//! wind-up and active part end at two gold marks.

use gm_model::keyed::Ease;

use super::desk::Desk;
use super::keying::{PAUSE, Part};
use super::panel::{BAR, buttons, fitting, ink_of, keyed, words_of};
use super::posed::{EASES, Posed, STEP};
use super::sheet;
use super::verdict::News;
use crate::id;
use crate::ui::{
    BUTTON, Canvas, EDGE, FOCUS, Id, Ink, LAYER_INK, LAYER_PLATES, Rect, Row, Style, TEXT, Ui,
    UiInput, WELL,
};

/// The part of a blow that hurts, on the line.
const CUT: [f32; 4] = [0.20, 0.13, 0.04, 1.0];
const RING: [f32; 4] = [0.05, 0.04, 0.03, 1.0];
/// Where a hand turns over within a frame.
const LEAP: [f32; 4] = [0.98, 0.50, 0.10, 1.0];
/// A key that is the bench's and not his.
const BENCH: [f32; 4] = [0.36, 0.86, 0.42, 1.0];
/// So near a key the cursor that is pulled along the line stands on it, dots.
const NEAR: f32 = 4.0;

/// What of the time line is in the hand; of a key and a mark, where it was taken and whether it
/// was moved already.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Held {
    #[default]
    Nothing,
    Cursor,
    Key(usize, f32, bool),
    Mark(Part, f32, bool),
}

/// Everything under the picture.
pub fn bottom<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    desk: &mut Desk,
    r: Rect,
    held: &mut Held,
) {
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
    let h = ui.button_height();
    let row = Rect::new(8.0 * s, r.y + 6.0 * s, r.w - 16.0 * s, h);
    buttons(ui, desk, row);
    if !desk.poses() {
        *held = Held::Nothing;
        return;
    }
    let row = Rect::new(row.x, row.y + h + 4.0 * s, row.w, h);
    tools(ui, desk, row);
    let left = r.x + 84.0 * s;
    let line = Rect::new(left, row.y + h + 14.0 * s, r.w - left - 20.0 * s, 14.0 * s);
    track(ui, input, desk, line, held);
    sheet::lane(ui, input, desk, line);
    told(
        ui,
        desk,
        Rect::new(
            8.0 * s,
            line.y + line.h,
            r.w - 16.0 * s,
            r.y + r.h - line.y - line.h,
        ),
    );
}

/// What is done with the key at the cursor, and with its pose.
fn tools<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    let mut row = Row::new(r, 6.0 * s);
    let here = desk.stop_here();
    let off = here.map(|_| "A key stands at the cursor already");
    if ui.button_key(
        &id!("pose.key.add"),
        row.take(84.0 * s),
        "Key here",
        "N",
        off,
    ) {
        desk.add_key();
    }
    let off = match (here, desk.own_keys().len()) {
        (None, _) if desk.bench_key_here().is_some() => None,
        (None, _) => Some("No key stands at the cursor: press a diamond"),
        (_, 1) => Some("It is the only key"),
        _ => None,
    };
    if ui.button_key(
        &id!("pose.key.out"),
        row.take(86.0 * s),
        "Take out",
        "Del",
        off,
    ) {
        desk.take_key_out();
    }
    let at = row.take(106.0 * s);
    if keyed(ui, id!("pose.key.copy"), at, "Copy pose", "Ctrl C", true) {
        desk.copy_pose();
    }
    let off = (!desk.has_copy()).then_some("Copy a pose first");
    if ui.button_key(
        &id!("pose.key.paste"),
        row.take(80.0 * s),
        "Paste",
        "Ctrl V",
        off,
    ) {
        desk.paste_pose();
    }
    let at = row.take(140.0 * s);
    if keyed(
        ui,
        id!("pose.key.mirror"),
        at,
        "Mirror body and legs",
        "M",
        true,
    ) {
        desk.mirror_pose();
    }
    if desk.can_propose() {
        let at = row.take(84.0 * s);
        if ui.button(id!("pose.key.propose"), at, "Propose keys") {
            desk.propose_keys();
        }
    }
    if desk.own_keys().len() < 2 {
        return;
    }
    let mut ghosts = usize::from(!desk.sees_keys_beside());
    let ways = [("on", "Ghosts"), ("off", "None")];
    if ui.segmented(&id!("pose.ghosts"), row.take(88.0 * s), &ways, &mut ghosts) {
        desk.posing.ghosts = Some(ghosts == 0);
    }
    ways_on(ui, desk, &mut row);
}

/// How it goes on from the key before the cursor.
fn ways_on<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, row: &mut Row) {
    let s = ui.scale;
    let (Some(now), Some(before)) = (desk.ease(), desk.stop_before()) else {
        let room = row.rest();
        let y = room.y + (room.h - ui.line_of(Style::Small)) * 0.5 + 2.0 * s;
        let words = fitting(ui, "The last key: nothing comes after it.", room.w);
        ui.text(Style::Small, Ink::Dim, room.x, y, &words);
        return;
    };
    let next = (before + 1) % desk.own_keys().len();
    let words = format!("Key {} to {}:", before + 1, next + 1);
    let wide = ui.measure(Style::Small, &words) + 2.0 * s;
    let at = row.take(wide);
    let y = at.y + (at.h - ui.line_of(Style::Small)) * 0.5 + 2.0 * s;
    ui.text(Style::Small, Ink::Bone, at.x, y, &words);
    let mut picked = EASES.iter().position(|e| e.0 == now).unwrap_or(0);
    let ways = EASES.map(|(_, key, words)| (key, words));
    if ui.segmented(&id!("pose.ease"), row.take(146.0 * s), &ways, &mut picked) {
        desk.set_ease(EASES[picked].0);
    }
    let room = row.rest();
    let words = match now {
        Ease::Smooth if desk.goes_over_nothing() => "through the keys, without a stop",
        Ease::Smooth => "slowly off, slowly in",
        Ease::Straight => "at one pace",
        Ease::Hold => "it stays, then jumps",
    };
    let words = fitting(ui, words, room.w);
    ui.text(Style::Small, Ink::Dim, room.x, y, &words);
}

/// A diamond: filled, or its ring alone.
fn diamond<C: Canvas>(
    ui: &mut Ui<'_, C>,
    (x, y): (f32, f32),
    radius: f32,
    ink: [f32; 4],
    filled: bool,
) {
    let mut lay = |radius: f32, ink: [f32; 4]| {
        let rows = radius.round() as i32;
        for i in -rows..=rows {
            let half = (radius - i.abs() as f32).max(0.0).round();
            let at = (x.round() - half, y.round() + i as f32);
            ui.canvas.rect(at.0, at.1, half * 2.0 + 1.0, 1.0, ink);
        }
    };
    lay(radius + 2.0, RING);
    lay(radius, ink);
    if !filled {
        lay((radius - 4.0).max(1.0), RING);
    }
}

/// The time line: the skill's parts as bands, a number at every tenth, its keys, its cursor.
fn track<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    desk: &mut Desk,
    r: Rect,
    held: &mut Held,
) {
    let s = ui.scale;
    let long = desk.long().0.max(STEP);
    let x_of = |t: f32| r.x + r.w * t / long;
    let t_of = |x: f32| (x - r.x) / r.w.max(1.0) * long;
    let marks = desk.posed().and_then(|p| p.marks);
    let cast = desk.is_a_cast();
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, WELL);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BUTTON);
    if let Some([strike, rest]) = marks.filter(|_| !cast) {
        let (from, to) = (x_of(strike), x_of(rest));
        ui.canvas.rect(from, r.y, to - from, r.h, CUT);
    }
    numbers(ui, r, long);
    let _ = ui.pressed_on(&id!("pose.time"), r, "Time");
    let on_mark = marks.and_then(|m| parts(ui, input, r, m, cast, x_of, *held));
    let on_key = diamonds(ui, input, desk, r, x_of);
    let on_leap = leaps(ui, input, desk, r, x_of);
    let on_bench = bench_s(ui, desk, r, x_of);
    desk.posing.leap = on_leap.filter(|_| on_key.is_none());
    if input.pressed {
        *held = match (on_mark, on_key) {
            // (Before the words of a gold mark, which may lie behind it.)
            _ if on_bench.is_some() => {
                desk.go_to_bench_key(on_bench.unwrap_or(0));
                Held::Nothing
            }
            (Some(part), _) => Held::Mark(part, input.cursor.0, false),
            (_, Some(at)) => {
                desk.go_to(at);
                Held::Key(at, input.cursor.0, false)
            }
            _ if desk.posing.leap.is_some() => {
                let t = on_leap.and_then(|i| desk.leaps().get(i)).map(|l| l.t);
                desk.stand_at(t.unwrap_or(desk.t));
                Held::Nothing
            }
            _ if r.contains(input.cursor) => Held::Cursor,
            _ => Held::Nothing,
        };
    }
    pulled(input, desk, held, t_of, long / r.w.max(1.0) * NEAR * s);
    if !input.down {
        *held = Held::Nothing;
    }
    let x = x_of(desk.t).round();
    ui.canvas.layer(LAYER_INK);
    ui.canvas
        .rect(x - s, r.y - 4.0 * s, 2.0 * s, r.h + 8.0 * s, TEXT);
    let words = format!("{:.2} s", desk.t);
    ui.text(Style::Text, Ink::Bone, 8.0 * s, r.y, &words);
    let all = desk.own_keys().len();
    let words = match desk.stop_here() {
        _ if desk.playing => String::new(),
        _ if desk.posed().is_some_and(|p| desk.holds_for_all(p)) => "Key 1: all".into(),
        Some(i) => format!("Key {} of {all}", i + 1),
        None => match desk.bench_key_here() {
            Some(i) => format!("Bench's {}", i + 1),
            None => "Between keys".into(),
        },
    };
    ui.text(Style::Small, Ink::Gold, 8.0 * s, r.y + 11.0 * s, &words);
}

/// What the hand on the time line does. The first move of a pull is where the undo comes back to.
fn pulled(input: &UiInput, desk: &mut Desk, held: &mut Held, t_of: impl Fn(f32) -> f32, near: f32) {
    let t = t_of(input.cursor.0);
    let far = |from: f32| (t - t_of(from)).abs() > near * 0.75;
    match *held {
        Held::Nothing => {}
        Held::Cursor => {
            let keys = desk.own_keys().iter().map(|k| k.t);
            let off = |k: &f32| (k - t).abs();
            let key = keys
                .filter(|k| off(k) <= near)
                .min_by(|a, b| off(a).total_cmp(&off(b)));
            desk.stand_at(key.unwrap_or(t));
        }
        Held::Key(at, from, moved) => {
            if !moved && !far(from) {
                return;
            }
            if desk.stays(at) {
                *held = Held::Nothing;
                return desk.say(
                    "This key is the start and the end of what goes round: it stays there. Drag \
                     another, or make one with Key here",
                    true,
                );
            }
            if !moved {
                desk.keep();
            }
            *held = Held::Key(at, from, true);
            desk.move_key(at, t);
        }
        Held::Mark(part, from, moved) => {
            if !moved && !far(from) {
                return;
            }
            if !moved {
                desk.keep();
            }
            *held = Held::Mark(part, from, true);
            desk.set_part(part, t);
            // (The body stands in the moment the mark is put to: he sees what he marks.)
            let marks = desk.posed().and_then(|p| p.marks).unwrap_or_default();
            desk.stand_at(marks[usize::from(part == Part::Rest)]);
        }
    }
}

/// Seconds under the line, as many as there is room for.
fn numbers<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, long: f32) {
    let s = ui.scale;
    let room = 34.0 * s;
    let steps = [0.05, 0.1, 0.2, 0.5, 1.0, 2.0];
    let step = steps.into_iter().find(|step| r.w * step / long >= room);
    let step = step.unwrap_or(5.0);
    for i in 0..=((long / step) + 0.01) as usize {
        let t = i as f32 * step;
        let x = r.x + r.w * t / long;
        ui.canvas.layer(LAYER_PLATES);
        (ui.canvas).rect(x.round(), r.y + r.h, s, (sheet::LANE + 3.0) * s, EDGE);
        let words = match step < 0.1 {
            true => format!("{t:.2}"),
            false => format!("{t:.1}"),
        };
        let w = ui.measure(Style::Small, &words);
        let at = (x - w * 0.5).clamp(r.x, r.x + r.w - w).round();
        let y = r.y + r.h + (sheet::LANE + 2.0) * s;
        ui.text(Style::Small, Ink::Dim, at, y, &words);
    }
}

/// The gold marks and their words over the line; the one that the pointer is on.
fn parts<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    r: Rect,
    [strike, rest]: [f32; 2],
    cast: bool,
    x_of: impl Fn(f32) -> f32,
    held: Held,
) -> Option<Part> {
    let s = ui.scale;
    let mut on = None;
    let first = if cast {
        "The spell leaves"
    } else {
        "Wind-up ends"
    };
    let marks = [
        (Part::Strike, "strike", strike, first),
        (Part::Rest, "rest", rest, "Cut is over"),
    ];
    for (part, key, t, words) in marks.into_iter().take(if cast { 1 } else { 2 }) {
        let x = x_of(t);
        let words = format!("{words} {t:.2}");
        let wide = ui.measure(Style::Small, &words);
        // (Each on its own side of its mark: they never lie on one another.)
        let (at, body) = match part {
            Part::Strike => {
                let at = (x - 4.0 * s - wide).max(r.x);
                (
                    at,
                    Rect::new(at, r.y - 13.0 * s, x + 2.0 * s - at, 12.0 * s),
                )
            }
            Part::Rest => {
                let at = (x + 4.0 * s).min(r.x + r.w - wide);
                let from = x - 2.0 * s;
                (
                    at,
                    Rect::new(from, r.y - 13.0 * s, at + wide - from, 12.0 * s),
                )
            }
        };
        let picked = matches!(held, Held::Mark(p, ..) if p == part);
        let spot = ui.spot(&Id::of("pose.part", key), body, &words, picked);
        if spot.hot && on.is_none() && body.contains(input.cursor) {
            on = Some(part);
        }
        ui.canvas.layer(LAYER_INK);
        let ink = if picked || spot.hot { TEXT } else { FOCUS };
        ui.canvas.rect(
            (x - s).round(),
            r.y - 12.0 * s,
            2.0 * s,
            r.h + 12.0 * s,
            ink,
        );
        ui.text(Style::Small, Ink::Gold, at.round(), r.y - 13.0 * s, &words);
    }
    on
}

/// The keys, and the one the pointer is on. What goes round has its first at its end too.
fn diamonds<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    desk: &Desk,
    r: Rect,
    x_of: impl Fn(f32) -> f32,
) -> Option<usize> {
    let s = ui.scale;
    let posed = desk.posed()?;
    let over = posed.goes_round() || !desk.goes_over_nothing();
    let all = posed.keys.iter().enumerate();
    let mut at: Vec<(usize, f32, bool)> =
        all.map(|(i, k)| (i, k.t, !over || !k.is_bare())).collect();
    if posed.goes_round() && posed.keys[0].t == 0.0 {
        at.push((0, desk.long().0, at[0].2));
    }
    let here = desk.stop_here().filter(|_| !desk.playing);
    let (y, mut on) = (r.y + r.h * 0.5, None::<(usize, f32)>);
    for (n, (i, t, filled)) in at.into_iter().enumerate() {
        let x = x_of(t);
        let body = Rect::new(x - 6.0 * s, r.y - s, 12.0 * s, r.h + 2.0 * s);
        let picked = here == Some(i);
        let words = format!("Key {} at {t:.2} s", i + 1);
        let spot = ui.spot(&Id::n("pose.stop", n + 1), body, &words, picked);
        let far = (input.cursor.0 - x).abs();
        if body.contains(input.cursor) && on.is_none_or(|(_, f)| far < f) {
            on = Some((i, far));
        }
        let ink = if picked { FOCUS } else { TEXT };
        let large = if picked || spot.hot { 6.0 } else { 5.0 };
        ui.canvas.layer(LAYER_INK);
        diamond(ui, (x, y), large * s, ink, filled);
    }
    on.map(|(i, _)| i)
}

/// The marks under the keys where a hand or the weapon turns over within one frame, and the one the
/// pointer is on.
fn leaps<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    desk: &Desk,
    r: Rect,
    x_of: impl Fn(f32) -> f32,
) -> Option<usize> {
    let s = ui.scale;
    let mut on = None;
    for (i, leap) in desk.leaps().iter().enumerate() {
        let words = format!("At {:.2} s {}", leap.t, leap.words());
        if arrow(ui, x_of(leap.t), r, i, &words) {
            on = Some(i);
        }
    }
    on.filter(|_| s < input.cursor.1 - r.y + s)
}

/// One of those marks, a small arrow from below: it hides neither the line nor a key. Whether the
/// pointer is on it.
pub fn arrow<C: Canvas>(ui: &mut Ui<'_, C>, x: f32, r: Rect, i: usize, words: &str) -> bool {
    let s = ui.scale;
    let body = Rect::new(x - 4.0 * s, r.y + r.h - 5.0 * s, 8.0 * s, 9.0 * s);
    let spot = ui.spot(&Id::n("pose.leap", i + 1), body, words, false);
    ui.canvas.layer(LAYER_INK);
    let ink = if spot.hot { TEXT } else { LEAP };
    for row in 0..5 {
        let half = row as f32 * 0.8 * s;
        let y = r.y + r.h - 1.0 * s + row as f32 * s;
        (ui.canvas).rect((x - half).round(), y, (half * 2.0).max(s), s, ink);
    }
    spot.hot
}

/// The bench's own keys, over the line and smaller than his: what moves the weapon out of the body.
/// The one the pointer is on.
fn bench_s<C: Canvas>(
    ui: &mut Ui<'_, C>,
    desk: &Desk,
    r: Rect,
    x_of: impl Fn(f32) -> f32,
) -> Option<usize> {
    let s = ui.scale;
    let here = desk.bench_key_here().filter(|_| !desk.playing);
    let mut on = None;
    for (i, key) in desk.posed()?.aside.iter().enumerate() {
        let x = x_of(key.t);
        let body = Rect::new(x - 5.0 * s, r.y - 7.0 * s, 10.0 * s, 9.0 * s);
        let words = format!("The bench's key {} at {:.2} s", i + 1, key.t);
        let spot = ui.spot(&Id::n("pose.bench", i + 1), body, &words, here == Some(i));
        if spot.hot {
            on = Some(i);
        }
        ui.canvas.layer(LAYER_INK);
        let ink = if here == Some(i) { FOCUS } else { BENCH };
        diamond(ui, (x, r.y - 2.0 * s), 3.5 * s, ink, !key.is_bare());
    }
    on
}

/// What is to be known of it, under the line: how it is played, that the game has it not, and what
/// was last said.
fn told<C: Canvas>(ui: &mut Ui<'_, C>, desk: &Desk, r: Rect) {
    let s = ui.scale;
    let low = r.y + r.h - 13.0 * s;
    let how = how_it_goes(desk);
    let words = fitting(ui, &how, r.w);
    ui.text(Style::Small, Ink::Bone, r.x, low - 23.5 * s, &words);
    // (A seam that does not close is the first to be said.)
    let mut said: Vec<(Ink, String)> = desk
        .told_of_seam()
        .map(|w| (Ink::Bad, w))
        .into_iter()
        .collect();
    let does = match desk.action().as_deref() {
        Some("guard") => "still guards as everybody does",
        Some("stand") => "still stands as everybody does",
        Some(_) if desk.done().is_some() => "still does it as everybody does",
        _ => "still plays its own movement",
    };
    let weapon = words_of(&desk.weapon);
    let pointed = desk.posing.lane.and_then(|p| desk.told_of_place(p));
    if let Some((words, _)) = pointed {
        said.insert(0, (Ink::Bad, words));
    }
    said.extend(desk.told_of_haste().map(|w| (Ink::Bad, w)));
    said.extend(desk.told_of_leaps().map(|w| (Ink::Gold, w)));
    said.push((
        Ink::Gold,
        format!(
            "Not in the game yet: there the {weapon} {does}. Save keeps yours in a file of its own."
        ),
    ));
    let others = desk.told_of_others();
    if !others.is_empty() {
        said.push((Ink::Gold, others));
    } else if let Some(words) = desk.told_of_flesh() {
        said.push((Ink::Dim, words));
    }
    // (The build's word is on the tables: it says nothing of this.)
    let (words, news) = desk.says_the_build();
    if news == News::Bad {
        said.push((Ink::Bad, format!("The tables, without this: {words}")));
    }
    let mut x = r.x;
    for (ink, words) in said {
        let room = r.x + r.w - x;
        if room < 60.0 * s {
            break;
        }
        let words = fitting(ui, &words, room);
        ui.text(Style::Small, ink, x, low - 12.0 * s, &words);
        x += ui.measure(Style::Small, &words) + 10.0 * s;
    }
    let help = "Space: play   Left, Right: a frame (Shift: a key)   N, Del: a key here, away with it   \
                Ctrl C, Ctrl V: its pose   M: mirrored   O: ghosts   Up, Down: the lit number   Hold X: \
                as saved";
    let (ink, words) = match desk.said.0.is_empty() {
        true => (Ink::Dim, help),
        false => (ink_of(desk.said_news()), desk.said.0.as_str()),
    };
    let words = fitting(ui, words, r.w);
    ui.text(Style::Small, ink, r.x, low, &words);
}

fn how_it_goes(desk: &Desk) -> String {
    let long = desk.long().0;
    if desk.posed().is_some_and(Posed::goes_round) {
        let secs = format!("{long:.1}");
        let secs = secs.strip_suffix(".0").unwrap_or(&secs);
        let steps = if desk.strides() {
            "Two steps"
        } else {
            "It goes"
        };
        return match desk.own_keys().len() {
            1 if desk.done().is_some() => format!(
                "{steps}, over again every {long:.2} s. One key: what you drag is so all the way \
                 through. To change one moment of it alone, put the cursor there and press Key here."
            ),
            1 => format!(
                "One held pose that breathes and goes round every {secs} seconds: one key, drawn at \
                 its start and at its end. Put the cursor between them and drag a point: it goes to \
                 that pose and back."
            ),
            n => format!(
                "{n} keys, round and round every {secs} seconds. The key at the start is drawn at \
                 the end too: it is one, and the last goes on into it."
            ),
        };
    }
    match desk.playing && desk.looped {
        true => format!(
            "It does not go round: played again and again it rests on its last moment for {PAUSE} s \
             before each start."
        ),
        false if desk.done().is_some() => format!(
            "It takes {long:.2} s in the game, from standing: a key at its start and one at its end. \
             Put the cursor between them and drag a point: that makes another."
        ),
        false => desk.words_of_times(),
    }
}
