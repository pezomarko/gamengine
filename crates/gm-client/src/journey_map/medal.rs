//! The stages on the map: the way between them, and each one's medallion (a ring of the
//! skin's round a picture), its name and what it gives.

use super::path::{HALO, Lines, MEDAL, Plan, TAG};
use super::*;
use crate::ui::{IconState, LAYER_INK, wrap_measured};

/// Whom a stage's fight is with, by the creature's key: the bundle's face of it is the
/// medallion's picture. Only a picture hangs on this: a stage that is not here shows what
/// its pass opens. (The creatures of an encounter are the map's to say, `gm_creature`, and
/// a client has the map it stands in alone.)
pub(super) const MET: &[(&str, &str)] = &[
    ("arrival", "dummy"),
    ("yard", "yard_master"),
    ("gate", "shieldbearer"),
    ("hall", "cutthroat"),
    ("antechamber", "venomer"),
    ("warden", "warden"),
];

/// A stage's picture: its key in the atlas, and the kind whose glyph stands in for it.
pub(super) fn picture<'a>(v: &MapView<'a>, stage: &StageDef) -> (Option<&'a str>, &'static str) {
    let met = MET.iter().find(|(key, _)| *key == stage.key);
    let face = met.and_then(|(_, who)| v.manifest?.portrait(who));
    let opens = v.walk.opens(stage);
    let ability = || {
        let (_, _, def) = opens?;
        v.manifest?.ability(&def?.key)?.icon.as_deref()
    };
    (
        face.or_else(ability),
        opens.map_or("attack", |(_, kind, _)| kind),
    )
}

/// The face of one not to be met yet, and the padlock over it (the skin's is the off ink
/// of wood: this makes it bone).
const SHUT: [f32; 4] = [0.4, 0.38, 0.36, 1.0];
const LOCK: [f32; 4] = [2.47, 2.83, 3.28, 1.0];

/// The way: a line where it was walked, red dots to where the character stands, and dots
/// from there on.
pub(super) fn path<C: Canvas>(ui: &mut Ui<'_, C>, plan: &Plan, walk: &Walk<'_>) {
    let s = ui.scale;
    let clear = (HALO * 0.5 + 3.0) * s;
    let n = plan.at.len();
    for i in 1..=n {
        let after = i == n;
        // (Walked: squares a pixel apart, which is a line.)
        let (step, color) = match (after, after || walk.state(i) == State::Later) {
            (true, _) if walk.bound() => (1.0, palette::INK_GREEN),
            (false, false) if walk.state(i) == State::Done => (1.0, palette::INK_GREEN),
            (false, false) => (6.0 * s, palette::INK_RED),
            _ => (8.0 * s, palette::INK_OFF),
        };
        for (a, b) in legs(plan, i, clear, s) {
            ui.dots(a, b, step, color);
        }
    }
}

type Leg = ((f32, f32), (f32, f32));

/// The way from the place before `i` to it, in straight parts, clear of both medallions.
fn legs(plan: &Plan, i: usize, clear: f32, s: f32) -> Vec<Leg> {
    let (a, b) = (plan.middle(i - 1), plan.middle(i));
    if i == plan.at.len() {
        // To the box at the end: up to its foot, or along to its near side.
        let r = plan.after;
        return if plan.wide {
            vec![((a.0, a.1 - clear - 16.0 * s), (a.0, r.y + r.h + 5.0 * s))]
        } else {
            vec![((a.0 - clear, a.1), (r.x + r.w + 4.0 * s, a.1))]
        };
    }
    if (a.0 - b.0).abs() < s {
        // The end of a row: round the words under the medallion, by the card's edge.
        let x = a.0 + plan.hit_w * 0.5 + 3.0 * s;
        return vec![
            ((a.0 + clear, a.1), (x, a.1)),
            ((x, a.1), (x, b.1)),
            ((x, b.1), (b.0 + clear, b.1)),
        ];
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len * clear, dy / len * clear);
    vec![((a.0 + ux, a.1 + uy), (b.0 - ux, b.1 - uy))]
}

/// One stage: its medallion, its name and what it gives under it, the plate that says one
/// stands there, a box round the picked one. Whether it was pressed.
pub(super) fn stage<C: Canvas>(
    ui: &mut Ui<'_, C>,
    plan: &Plan,
    lines: Lines,
    v: &MapView<'_>,
    (i, stage): (usize, &StageDef),
    picked: bool,
) -> bool {
    let s = ui.scale;
    let at = plan.at[i];
    let state = v.walk.state(i);
    let here = state == State::Now;
    // The words under it: what fits the place whole, or nothing.
    let gives =
        find("stage", &stage.key, "short").map_or_else(|| v.walk.gives(stage), str::to_string);
    let mut under = wrap_measured(&gives, plan.words_w, |t| ui.measure(Style::Small, t));
    if under.len() > plan.lines {
        under.clear();
    }
    let tag_under = here && !plan.wide;
    if tag_under {
        under.clear();
    }
    let name = stage_name(stage);
    let name_w = ui.measure(Style::Title, name);
    let widest = under
        .iter()
        .map(|l| ui.measure(Style::Small, l))
        .fold(name_w, f32::max);
    let top = at.1 - (HALO * 0.5 + 3.0) * s - if here && plan.wide { 15.0 * s } else { 0.0 };
    let foot = at.1 + plan.to_name(s) + lines.name + (under.len().max(1) as f32) * lines.small + s;
    let hit = Rect::new(
        (at.0 - plan.hit_w * 0.5).round(),
        top,
        plan.hit_w.round(),
        foot - top,
    );
    let spot = ui.spot(&stage_id(stage), hit, name, picked);
    // The box: round the picked one, and faintly round the one under the pointer.
    let boxed = picked || spot.hot || spot.focused;
    if boxed {
        let w = (widest + 14.0 * s).max(plan.hit_w).round();
        let r = Rect::new((at.0 - w * 0.5).round(), top, w, foot - top);
        ui.inset(r);
        if picked || spot.focused {
            let line = if spot.focused { 2.0 * s } else { s };
            outline(ui, r, line, palette::INK);
        }
    }
    // (The names stand on the card's own ground: the way passes behind the longest.)
    ui.canvas.layer(crate::ui::LAYER_PLATES);
    ui.canvas.rect(
        (at.0 - name_w * 0.5 - 3.0 * s).round(),
        at.1 + plan.to_name(s) - s,
        name_w + 6.0 * s,
        lines.name - s,
        ground(boxed),
    );
    medallion(ui, at, state, picture(v, stage), boxed);
    let ink = match state {
        State::Later => Ink::Off,
        _ => Ink::Bone,
    };
    let mut y = at.1 + plan.to_name(s);
    ui.text(Style::Title, ink, (at.0 - name_w * 0.5).round(), y, name);
    y += lines.name;
    for l in &under {
        let w = ui.measure(Style::Small, l);
        ui.text(Style::Small, ink, (at.0 - w * 0.5).round(), y, l);
        y += lines.small;
    }
    if here {
        let y = if tag_under { y - s } else { top + 2.0 * s };
        // One stands at it, or it is where to go next: in another place of the world, or
        // at an altar of this one.
        let words = w(match stage.zone == v.zone {
            true => W::UiTravelHere,
            false => W::UiTravelNext,
        });
        tag(ui, (at.0, y), words);
    }
    spot.pressed
}

/// The card's colour under a place, in the box of the picked one or out of it.
fn ground(boxed: bool) -> [f32; 4] {
    match boxed {
        true => palette::PAPER_SHADE,
        false => palette::PAPER,
    }
}

/// The plate over the stage the character stands at, `x` its middle.
fn tag<C: Canvas>(ui: &mut Ui<'_, C>, (x, y): (f32, f32), words: &str) {
    let s = ui.scale;
    let tw = ui.measure(Style::Small, words);
    let r = Rect::new((x - tw * 0.5 - 5.0 * s).round(), y, tw + 10.0 * s, TAG * s);
    ui.canvas.layer(crate::ui::LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, palette::INK_RED);
    let was = ui.set_ground(Ground::Wood);
    let ty = mid(ui, Style::Small, r);
    ui.text(Style::Small, Ink::Bone, r.x + 5.0 * s, ty, words);
    ui.set_ground(was);
}

/// The medallion: a dark round with the picture in it (the square picture's corners are
/// covered by the card's own colour: `medal_cut`), a ring in the state's colour; a gold
/// halo where the character stands, a tick at the shoulder of one that is done, a
/// padlock over the dimmed face of one that is shut.
fn medallion<C: Canvas>(
    ui: &mut Ui<'_, C>,
    (x, y): (f32, f32),
    state: State,
    (key, kind): (Option<&str>, &str),
    boxed: bool,
) {
    let s = ui.scale;
    let square = |side: f32| {
        let half = side * 0.5 * s;
        Rect::new((x - half).round(), (y - half).round(), side * s, side * s)
    };
    let r = square(MEDAL);
    ui.canvas.layer(crate::ui::LAYER_PLATES);
    let dark = r.inset(2.0 * s);
    ui.canvas
        .rect(dark.x, dark.y, dark.w, dark.h, palette::OAK_DEEP);
    let was = ui.set_ground(Ground::Wood);
    // A face fills the round; a glyph stands in the middle of it. One that is shut is
    // dim enough for the padlock to read over it, and still somebody's.
    match (state, key) {
        (State::Later, Some(key)) => {
            let at = square(40.0);
            ui.canvas.layer(LAYER_INK);
            ui.canvas.icon(at.x, at.y, at.w, key, SHUT);
            let lock = square(16.0);
            ui.canvas
                .image(lock.x, lock.y, lock.w, lock.h, "lock", LOCK);
        }
        (State::Later, None) => ui.icon(square(26.0), None, kind, IconState::Locked),
        (_, Some(_)) => ui.icon(square(40.0), key, kind, IconState::Ready),
        (_, None) => ui.icon(square(26.0), None, kind, IconState::Ready),
    }
    ui.set_ground(was);
    ui.canvas.layer(LAYER_INK);
    let ring = match state {
        State::Done => palette::INK_GREEN,
        State::Now => palette::INK_RED,
        State::Later => palette::OAK_DEEP,
    };
    ui.canvas
        .image(r.x, r.y, r.w, r.h, "medal_cut", ground(boxed));
    ui.canvas.image(r.x, r.y, r.w, r.h, "medal_ring", ring);
    match state {
        State::Now => {
            let h = square(HALO);
            ui.canvas
                .image(h.x, h.y, h.w, h.h, "medal_halo", palette::GOLD);
        }
        State::Done => {
            let side = 16.0 * s;
            let (tx, ty) = (r.x + r.w - 9.0 * s, r.y - 5.0 * s);
            ui.canvas
                .image(tx, ty, side, side, "tick", palette::INK_GREEN);
        }
        State::Later => {}
    }
}
