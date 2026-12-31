use super::*;
use gm_words::{W, num, say, w};

/// The tracker's padding in dots: left and right, top, bottom.
const PAD: (f32, f32, f32) = (9.0, 6.0, 7.0);

/// The objective tracker, top right, on paper (LOOK.md 3.5): the stage and which of how
/// many it is, what to do, the own part in the stage's fight while that is on, what the
/// pass earns, where it is and how far, and the journey map's key. As
/// high as its content (`tracker_height`: no dry run, which would compile the toolkit's
/// drawing a second time for a canvas that draws nothing): `plate`, by `tracker_plate`.
/// Returns its bottom edge.
pub(super) fn hud_tracker<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    t: &TrackerFacts,
    keys: (gm_core::vocab::Mode, Platform),
    plate: Rect,
) -> f32 {
    ui.paper(plate);
    let foot = tracker_body(ui, t, keys, ui.touch, plate);
    debug_assert!(
        (foot + PAD.2 * ui.scale - (plate.y + plate.h)).abs() < 1.0,
        "the tracker ends at {foot} on a paper {plate:?}"
    );
    ui.set_ground(ui::Ground::Wood);
    saw(ui, Id::lit("hud.tracker"), &t.title, plate);
    plate.y + plate.h
}

/// The tracker's paper this frame.
pub(super) fn tracker_plate<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    t: &TrackerFacts,
    layout: &HudPlaces,
) -> Rect {
    let at = layout.tracker;
    let h = tracker_height(ui, t, at.w) + PAD.2 * ui.scale;
    Rect::new(at.x, at.y, at.w, h)
}

/// How many lines `text` takes in `style` across `room`.
fn lines_of<C: ui::Canvas>(ui: &Ui<'_, C>, style: Style, room: f32, text: &str) -> f32 {
    ui::wrap_measured(text, room, |t| ui.measure(style, t)).len() as f32
}

/// How high the tracker's content is in a paper `w` wide: what `tracker_body` draws, step
/// for step (a debug build holds the two together).
fn tracker_height<C: ui::Canvas>(ui: &Ui<'_, C>, t: &TrackerFacts, w: f32) -> f32 {
    let s = ui.scale;
    let room = w - 2.0 * PAD.0 * s;
    let small = ui.line_of(Style::Small);
    let mut y = (PAD.1 + 18.0 + 2.0) * s;
    if !count_beside(ui, t, room) {
        y += small - 2.0 * s;
    }
    y += lines_of(ui, Style::Text, room, &t.task) * ui.line_of(Style::Text) - 2.0 * s;
    for note in &t.notes {
        y += 3.0 * s + lines_of(ui, Style::Small, room, note) * small - 2.0 * s;
    }
    y += t.keys.len() as f32 * (KEY_ROW + 4.0) * s;
    if let Some(share) = &t.share {
        let row = if share.bar.is_some() { 12.0 + 1.0 } else { 0.0 };
        y += (3.0 + row) * s + lines_of(ui, Style::Small, room, &share.line) * small - 2.0 * s;
    }
    if let Some((_, kind, words)) = &t.earns {
        y += 3.0 * s;
        let side = 16.0 * s;
        let tx = earns_from(ui, kind);
        let n = lines_of(ui, Style::Small, room - tx, words);
        let top = if n > 1.0 {
            y
        } else {
            y + ((side - ascent(ui, Style::Small)) * 0.5).round()
        };
        y = (y + side).max(top + n * small - 3.0 * s);
    }
    if let Some(q) = &t.question {
        y += 8.0 * s + small + lines_of(ui, Style::Small, room, q) * small - 2.0 * s;
    }
    y + (4.0 + 4.0 + 16.0) * s
}

/// Which of how many the stage is, in words.
fn count_words(t: &TrackerFacts) -> Option<String> {
    t.count
        .map(|(n, max)| say(W::UiHudStageOf, &[("n", n.into()), ("max", max.into())]))
}

/// Whether the count stands on the title's own row: beside the longest name ("The
/// Antechamber") there is no room, and it takes a row under it. (Until 2026-12-25 that one
/// name was set in another face than the six others.)
fn count_beside<C: ui::Canvas>(ui: &Ui<'_, C>, t: &TrackerFacts, room: f32) -> bool {
    count_words(t).is_none_or(|count| {
        let title = ui.measure(Style::Title, &t.title) + 6.0 * ui.scale;
        title + ui.measure(Style::Small, &count) <= room
    })
}

/// How far from the row's start what is earned is said: after the label, and after the
/// picture where it is of a kind that has one.
fn earns_from<C: ui::Canvas>(ui: &Ui<'_, C>, kind: &str) -> f32 {
    let pictured = if kind.is_empty() { 0.0 } else { 16.0 + 4.0 };
    ui.measure(Style::Small, w_earns()) + (4.0 + pictured) * ui.scale
}

fn w_earns() -> &'static str {
    w(W::UiHudEarns)
}

/// The tracker's content from the top of `at` (its width is the paper's). Returns where
/// it ends.
fn tracker_body<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    t: &TrackerFacts,
    keys: (gm_core::vocab::Mode, Platform),
    touch: bool,
    at: Rect,
) -> f32 {
    let s = ui.scale;
    ui.set_ground(ui::Ground::Paper);
    let (x, right) = (at.x + PAD.0 * s, at.x + at.w - PAD.0 * s);
    let room = right - x;
    let mut y = at.y + PAD.1 * s;
    // The stage (a fixed string: the title face) and which of how many, on one foot.
    let title_h = 18.0 * s;
    text_mid(ui, Style::Title, Ink::Bone, x, (y, title_h), &t.title);
    let beside = count_beside(ui, t, room);
    if let Some(count) = count_words(t) {
        let (cx, cy) = if beside {
            let foot = y + ((title_h + ascent(ui, Style::Title)) * 0.5).round();
            let cw = ui.measure(Style::Small, &count);
            (right - cw, foot - ascent(ui, Style::Small))
        } else {
            (x, y + title_h + s)
        };
        ui.text(Style::Small, Ink::Dim, cx, cy, &count);
    }
    y += title_h + 2.0 * s;
    if !beside {
        y += ui.line_of(Style::Small) - 2.0 * s;
    }
    y = lines(ui, Style::Text, Ink::Bone, (x, y), room, &t.task);
    for note in &t.notes {
        y = lines(ui, Style::Small, Ink::Bad, (x, y + 3.0 * s), room, note);
    }
    for (i, key) in t.keys.iter().enumerate() {
        y += 3.0 * s;
        let chip = Rect::new(x, y, room, KEY_ROW * s);
        tracker_key(ui, chip, key);
        saw(ui, Id::n("hud.tracker.key", i + 1), &key.name, chip);
        y += (KEY_ROW + 1.0) * s;
    }
    if let Some(share) = &t.share {
        y += 3.0 * s;
        y = tracker_share(ui, (x, y), room, share);
    }
    if let Some((icon, kind, words)) = &t.earns {
        y += 3.0 * s;
        let label = w_earns();
        let side = 16.0 * s;
        let lw = ui.measure(Style::Small, label);
        let tx = x + earns_from(ui, kind);
        text_mid(ui, Style::Small, Ink::Dim, x, (y, side), label);
        if !kind.is_empty() {
            let at = Rect::new(x + lw + 4.0 * s, y, side, side);
            ui.icon(at, icon.as_deref(), kind, ui::IconState::Ready);
        }
        // One line beside the picture, in its middle; a second under it where one is
        // too few.
        let wrapped = ui::wrap_measured(words, right - tx, |t| ui.measure(Style::Small, t));
        let line = ui.line_of(Style::Small);
        let top = if wrapped.len() > 1 {
            y
        } else {
            y + ((side - ascent(ui, Style::Small)) * 0.5).round()
        };
        for (i, l) in wrapped.iter().enumerate() {
            ui.text(Style::Small, Ink::Bone, tx, top + i as f32 * line, l);
        }
        y = (y + side).max(top + wrapped.len() as f32 * line - 3.0 * s);
    }
    // What brother Toma asks, set apart after all of the stage's own lines under a rule of its
    // own and a label, in the quieter ink: nothing of the stage waits for it (TB-221 review).
    if let Some(q) = &t.question {
        y += 4.0 * s;
        ui.canvas.rect(x, y, room, s, ui::palette::PAPER_EDGE);
        y += 4.0 * s;
        let label = w(W::QuestionsAsks);
        ui.text(Style::Small, Ink::Dim, x, y, label);
        let top = y + ui.line_of(Style::Small);
        y = lines(ui, Style::Small, Ink::Dim, (x, top), room, q);
        saw(
            ui,
            Id::lit("hud.question"),
            q,
            Rect::new(x, top, room, y - top),
        );
    }
    y += 4.0 * s;
    ui.canvas.rect(x, y, room, s, ui::palette::PAPER_EDGE);
    y += 4.0 * s;
    tracker_foot(ui, t, keys, touch, Rect::new(x, y, room, 16.0 * s));
    y + 16.0 * s
}

/// `text` in `style`, wrapped to `room` from `(x, y)`; returns where the next thing goes.
fn lines<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    style: Style,
    ink: Ink,
    (x, y): (f32, f32),
    room: f32,
    text: &str,
) -> f32 {
    let wrapped = ui::wrap_measured(text, room, |t| ui.measure(style, t));
    let line = ui.line_of(style);
    for (i, l) in wrapped.iter().enumerate() {
        ui.text(style, ink, x, y + i as f32 * line, l);
    }
    y + wrapped.len() as f32 * line - 2.0 * ui.scale
}

/// How high the chip of a raid's key is, in dots: its picture is a square of it.
const KEY_ROW: f32 = 24.0;

/// A key the raid holds: its picture, its name, and whose it is. It lands in gold.
fn tracker_key<C: ui::Canvas>(ui: &mut Ui<'_, C>, row: Rect, key: &KeyFacts) {
    let s = ui.scale;
    let [r, g, b, _] = ui::palette::GOLD;
    if key.fresh > 0.0 {
        ui.canvas
            .rect(row.x, row.y, row.w, row.h, [r, g, b, 0.55 * key.fresh]);
    }
    let tint = [1.0, 1.0, 1.0, key.there];
    let pictured = ui.canvas.icon(row.x, row.y, row.h, &key.icon, tint);
    let x = row.x + if pictured { row.h + 5.0 * s } else { 0.0 };
    let (name, whose) = match key.there < 1.0 {
        true => (Ink::Off, Ink::Off),
        false => (Ink::Bone, Ink::Dim),
    };
    text_mid(ui, Style::Text, name, x, (row.y, 13.0 * s), &key.name);
    let raids = w(W::UiHudRaidsKey);
    if x + ui.measure(Style::Small, raids) <= row.x + row.w {
        let under = (row.y + 13.0 * s, 11.0 * s);
        text_mid(ui, Style::Small, whose, x, under, raids);
    }
}

/// The own part of the fight: once it counts, its number and a bar of it; and the sentence
/// of what would count, or that it does.
fn tracker_share<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    (x, y): (f32, f32),
    room: f32,
    share: &ShareFacts,
) -> f32 {
    let s = ui.scale;
    let Some((words, full, mark)) = &share.bar else {
        return lines(ui, Style::Small, Ink::Bone, (x, y), room, &share.line);
    };
    let row_h = 12.0 * s;
    let lw = text_mid(ui, Style::Small, Ink::Bone, x, (y, row_h), words);
    // The bar is of the whole of the party's work, with a mark where the stage is his; or of
    // the acts that make it his.
    let bar = Rect::new(x + lw + 6.0 * s, y, room - lw - 6.0 * s, row_h);
    if bar.w >= 30.0 * s {
        ui.meter(bar, "", *full, "", ui::palette::INK_RED, *mark);
    }
    let y = y + row_h + s;
    lines(ui, Style::Small, Ink::Dim, (x, y), room, &share.line)
}

/// The foot: where the objective is and how far, and the journey map's key.
fn tracker_foot<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    t: &TrackerFacts,
    (style, platform): (gm_core::vocab::Mode, Platform),
    touch: bool,
    row: Rect,
) {
    let s = ui.scale;
    let journey = w(W::JourneyTitle);
    let jw = ui.measure(Style::Small, journey);
    let right = row.x + row.w;
    text_mid(
        ui,
        Style::Small,
        Ink::Dim,
        right - jw,
        (row.y, row.h),
        journey,
    );
    let mut left_end = right - jw - 4.0 * s;
    if !touch {
        let cap = keys::cap(keys::Action::OpenJourney, style, platform);
        if !cap.is_empty() {
            let cw = (ui.measure(Style::Small, cap) + 8.0 * s).max(16.0 * s);
            ui.keycap_for(
                left_end - cw,
                row.y,
                keys::Action::OpenJourney,
                style,
                platform,
            );
            left_end -= cw + 6.0 * s;
        }
    }
    let Some((place, dist)) = &t.place else {
        return;
    };
    let words = match dist {
        Some(units) => say(
            W::UiHudGoal,
            &[
                ("place", place.as_str().into()),
                ("dist", num::metres(*units).as_str().into()),
            ],
        ),
        None => w(W::UiHudHere).to_string(),
    };
    // The mark of the way (the waypoint's own, small), then the words; the place alone
    // where both do not fit beside the key.
    let mark = 9.0 * s;
    let x = row.x + mark + 4.0 * s;
    let shown = if x + ui.measure(Style::Small, &words) <= left_end {
        words
    } else if dist.is_some() {
        num::metres(dist.unwrap_or(0.0))
    } else {
        words
    };
    let my = (row.y + (row.h - mark) * 0.5).round();
    if !ui
        .canvas
        .image(row.x, my, mark, mark, "waypoint", ui::palette::INK_DIM)
    {
        ui.canvas.rect(
            row.x + 2.0 * s,
            my + 2.0 * s,
            mark - 4.0 * s,
            mark - 4.0 * s,
            ui::palette::INK_DIM,
        );
    }
    text_mid(ui, Style::Small, Ink::Dim, x, (row.y, row.h), &shown);
}

/// How the frame says where the objective is (LOOK.md 3.5).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Way {
    /// It is in the frame: the mark over it and the plate over that, with what it says.
    There {
        mark: Rect,
        words: Rect,
        said: String,
    },
    /// It is not: the plate at the edge of the side it is on, whether that is the right.
    Edge { plate: Rect, to_right: bool },
}

/// The way to the objective this frame, clear of the plates that stand still (`still`);
/// none where it is here.
pub(super) fn way_of<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    vp: glam::Mat4,
    goal: &GoalFacts,
    still: &[Rect],
) -> Option<Way> {
    if goal.here {
        return None;
    }
    goal_in_frame(ui, vp, goal, still).or_else(|| goal_at_edge(ui, vp, goal, still))
}

/// The mark and its words while the objective is in the frame. `None` while it is out of
/// it, or behind plates with no room beside them.
fn goal_in_frame<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    vp: glam::Mat4,
    goal: &GoalFacts,
    still: &[Rect],
) -> Option<Way> {
    let s = ui.scale;
    let (fw, fh) = ui.size();
    let clip = vp * (goal.at + Vec3::Z * 40.0).extend(1.0);
    let (nx, ny) = (clip.w > 1.0).then(|| (clip.x / clip.w, clip.y / clip.w))?;
    if nx.abs() > 0.9 || ny.abs() > 0.86 {
        return None;
    }
    let (x, y) = ((nx + 1.0) * 0.5 * fw, (1.0 - ny) * 0.5 * fh);
    let side = 22.0 * s;
    let mark = Rect::new((x - side * 0.5).round(), (y - side).round(), side, side);
    let said = say(
        W::UiHudGoal,
        &[
            ("place", goal.name.as_str().into()),
            ("dist", num::metres(goal.dist).as_str().into()),
        ],
    );
    if phone(ui) {
        // A phone's frame has the tracker say where and how far, a hand's breadth away: the
        // mark alone stands in the world.
        let (mark, _) = way_clear((mark, mark), still, s, (fw, fh))?;
        let words = Rect::new(mark.x, mark.y, mark.w, 0.0);
        return Some(Way::There { mark, words, said });
    }
    let tw = ui.measure(Style::Small, &said);
    let h = 13.0 * s;
    let px = (x - tw * 0.5 - 5.0 * s).clamp(0.0, (fw - tw - 10.0 * s).max(0.0));
    let words = Rect::new(px.round(), mark.y - h - 2.0 * s, tw + 10.0 * s, h);
    let (mark, words) = way_clear((mark, words), still, s, (fw, fh))?;
    Some(Way::There { mark, words, said })
}

/// The chevron on the way's plate at the frame's edge, in dots.
const GOAL_ARROW: f32 = 16.0;

/// The plate while the objective is not in the frame: on the edge of the side it is on, a
/// little over the middle, where the prompt's and the bar's rows stay clear; beside a
/// finger's buttons, under a long squad's plate or a toast, and over none of them. `None`
/// where the windows leave it no place at that edge (half of a word looked out from under a
/// trade's).
fn goal_at_edge<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    vp: glam::Mat4,
    goal: &GoalFacts,
    still: &[Rect],
) -> Option<Way> {
    let s = ui.scale;
    let (fw, fh) = ui.size();
    let to_right = (vp * (goal.at + Vec3::Z * 40.0).extend(1.0)).x > 0.0;
    let nw = ui.measure(Style::Text, &goal.name);
    let dw = ui.measure(Style::Small, &num::metres(goal.dist));
    let w = nw.max(dw) + (8.0 + GOAL_ARROW + 10.0) * s;
    let x = if to_right {
        fw - MARGIN * s - w
    } else {
        MARGIN * s
    };
    let plate = Rect::new(x.round(), (fh * 0.43).round(), w.round(), 32.0 * s);
    // (Two of a finger's buttons side by side are as far as it goes from its edge.)
    let clear = slid(plate, still, 4.0 * s, fw + fh, (fw, fh));
    let plate = clear.filter(|at| (at.x - plate.x).abs() <= 130.0 * s)?;
    Some(Way::Edge { plate, to_right })
}

/// The way to the objective (LOOK.md 3.5): a gold mark over the place with its name and
/// how far while it is in the frame, a plate with a chevron at the nearer edge while it is
/// not (behind the camera: the side it is on). `way`: where (`way_of`).
/// With a sight (`aimed`) the mark thins while the sight is on it: it hid whom one shot at.
pub(super) fn hud_goal<C: HudCanvas>(ui: &mut Ui<'_, C>, goal: &GoalFacts, way: Way, aimed: bool) {
    let s = ui.scale;
    let dist = num::metres(goal.dist);
    let (plate, to_right) = match way {
        Way::Edge { plate, to_right } => (plate, to_right),
        Way::There { mark, words, said } => {
            let under = |r| sight_on(ui.size(), s, r);
            if aimed && (under(mark) || under(words)) {
                ui.canvas.image(
                    mark.x,
                    mark.y,
                    mark.w,
                    mark.h,
                    "waypoint",
                    [1.0, 1.0, 1.0, 0.3],
                );
                saw(ui, Id::lit("hud.goal"), &said, words);
                return;
            }
            goal_mark(ui, mark, words, &said);
            return;
        }
    };
    let nw = ui.measure(Style::Text, &goal.name);
    let dw = ui.measure(Style::Small, &dist);
    let arrow = GOAL_ARROW * s;
    ui.plate(plate);
    let (piece, ax, tx) = if to_right {
        (
            "edge_arrow",
            plate.x + plate.w - 5.0 * s - arrow,
            plate.x + plate.w - 5.0 * s - arrow - 8.0 * s,
        )
    } else {
        (
            "edge_arrow_left",
            plate.x + 5.0 * s,
            plate.x + 5.0 * s + arrow + 8.0 * s,
        )
    };
    let ay = (plate.y + (plate.h - arrow) * 0.5).round();
    if !ui.canvas.image(ax, ay, arrow, arrow, piece, [1.0; 4]) {
        ui.canvas
            .rect(ax + 5.0 * s, ay + 5.0 * s, 6.0 * s, 6.0 * s, ui::FOCUS);
    }
    // The words end at the chevron on the right edge and begin after it on the left.
    let (name_x, dist_x) = if to_right {
        (tx - nw, tx - dw)
    } else {
        (tx, tx)
    };
    text_mid(
        ui,
        Style::Text,
        Ink::Bone,
        name_x,
        (plate.y + 3.0 * s, 14.0 * s),
        &goal.name,
    );
    text_mid(
        ui,
        Style::Small,
        Ink::Dim,
        dist_x,
        (plate.y + 17.0 * s, 12.0 * s),
        &dist,
    );
    saw(ui, Id::lit("hud.goal"), &goal.name, plate);
}

/// The mark over the objective and the plate over that.
fn goal_mark<C: HudCanvas>(ui: &mut Ui<'_, C>, at: Rect, plate: Rect, words: &str) {
    let s = ui.scale;
    if !ui
        .canvas
        .image(at.x, at.y, at.w, at.h, "waypoint", [1.0; 4])
    {
        let inner = at.inset(5.0 * s);
        ui.canvas
            .rect(inner.x, inner.y, inner.w, inner.h, ui::FOCUS);
    }
    if plate.h <= 0.0 {
        saw(ui, Id::lit("hud.goal"), words, at);
        return;
    }
    ui.plate(plate);
    text_mid(
        ui,
        Style::Small,
        Ink::Bone,
        plate.x + 5.0 * s,
        (plate.y, plate.h),
        words,
    );
    saw(ui, Id::lit("hud.goal"), words, plate);
}
