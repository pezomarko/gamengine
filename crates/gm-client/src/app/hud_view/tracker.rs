use super::*;
use gm_words::{W, num, say, w};

/// The tracker's padding in dots: left and right, top, bottom.
const PAD: (f32, f32, f32) = (9.0, 6.0, 7.0);

/// The objective tracker, top right, on paper (LOOK.md 3.5): the stage and which of how
/// many it is, what to do, the own part of the trial under way against what the trial
/// asks, what the pass earns, where it is and how far, and the journey map's key. As
/// high as its content (`tracker_height`: no dry run, which would compile the toolkit's
/// drawing a second time for a canvas that draws nothing). Returns its bottom edge.
pub(super) fn hud_tracker<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    t: &TrackerFacts,
    keys: (gm_core::vocab::Mode, Platform),
    layout: &HudPlaces,
) -> f32 {
    let s = ui.scale;
    let w = layout.tracker.w;
    let touch = layout.touch;
    let h = tracker_height(ui, t, w);
    let plate = Rect::new(layout.tracker.x, layout.tracker.y, w, h + PAD.2 * s);
    ui.paper(plate);
    let foot = tracker_body(ui, t, keys, touch, plate);
    debug_assert!(
        (foot - (plate.y + h)).abs() < 1.0,
        "the tracker is {} high and was measured {h}",
        foot - plate.y
    );
    ui.set_ground(ui::Ground::Wood);
    saw(ui, Id::lit("hud.tracker"), &t.title, plate);
    plate.y + plate.h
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
    y += lines_of(ui, Style::Text, room, &t.task) * ui.line_of(Style::Text) - 2.0 * s;
    if let Some(note) = &t.note {
        y += 3.0 * s + lines_of(ui, Style::Small, room, note) * small - 2.0 * s;
    }
    if let Some((_, need)) = t.share {
        let rule = share_rule(need);
        y += (3.0 + 12.0 + 1.0) * s + lines_of(ui, Style::Small, room, &rule) * small - 2.0 * s;
    }
    if let Some((_, _, words)) = &t.earns {
        y += 3.0 * s;
        let side = 16.0 * s;
        let tx = ui.measure(Style::Small, w_earns()) + 4.0 * s + side + 4.0 * s;
        let n = lines_of(ui, Style::Small, room - tx, words);
        let top = if n > 1.0 {
            y
        } else {
            y + ((side - ascent(ui, Style::Small)) * 0.5).round()
        };
        y = (y + side).max(top + n * small - 3.0 * s);
    }
    y + (4.0 + 4.0 + 16.0) * s
}

fn w_earns() -> &'static str {
    w(W::UiHudEarns)
}

/// The rule of the own part in the table's words, with the trial's number in it.
fn share_rule(need: u16) -> String {
    let pct = num::pct(need as f32 / 1000.0);
    say(W::UiHudShareRule, &[("need", pct.as_str().into())])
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
    let count = t
        .count
        .map(|(n, max)| say(W::UiHudStageOf, &[("n", n.into()), ("max", max.into())]));
    let cw = count.as_ref().map_or(0.0, |c| ui.measure(Style::Small, c));
    let title = if ui.measure(Style::Title, &t.title) + 6.0 * s + cw <= room {
        Style::Title
    } else {
        Style::Head
    };
    text_mid(ui, title, Ink::Bone, x, (y, title_h), &t.title);
    if let Some(count) = &count {
        let foot = y + ((title_h + ascent(ui, title)) * 0.5).round();
        let cy = foot - ascent(ui, Style::Small);
        ui.text(Style::Small, Ink::Dim, right - cw, cy, count);
    }
    y += title_h + 2.0 * s;
    y = lines(ui, Style::Text, Ink::Bone, (x, y), room, &t.task);
    if let Some(note) = &t.note {
        y = lines(ui, Style::Small, Ink::Bad, (x, y + 3.0 * s), room, note);
    }
    if let Some((part, need)) = t.share {
        y += 3.0 * s;
        y = tracker_share(ui, (x, y), room, part, need);
    }
    if let Some((icon, kind, words)) = &t.earns {
        y += 3.0 * s;
        let label = w_earns();
        let side = 16.0 * s;
        let lw = ui.measure(Style::Small, label);
        let tx = x + lw + 4.0 * s + side + 4.0 * s;
        text_mid(ui, Style::Small, Ink::Dim, x, (y, side), label);
        ui.icon(
            Rect::new(x + lw + 4.0 * s, y, side, side),
            icon.as_deref(),
            kind,
            ui::IconState::Ready,
        );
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

/// The own part of the fight: the number, a bar of it with the line where the trial
/// puts it, and the rule in the table's words, which take the number.
fn tracker_share<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    (x, y): (f32, f32),
    room: f32,
    part: u16,
    need: u16,
) -> f32 {
    let s = ui.scale;
    let pct = |pm: u16| num::pct(pm as f32 / 1000.0);
    let words = say(W::UiHudShare, &[("pct", pct(part).as_str().into())]);
    let row_h = 12.0 * s;
    let lw = text_mid(ui, Style::Small, Ink::Bone, x, (y, row_h), &words);
    // The bar is of the whole of the party's work; the line stands where the trial asks.
    let bar = Rect::new(x + lw + 6.0 * s, y, room - lw - 6.0 * s, row_h);
    if bar.w >= 30.0 * s {
        ui.meter(
            bar,
            "",
            part as f32 / 1000.0,
            "",
            ui::palette::INK_RED,
            Some(need as f32 / 1000.0),
        );
    }
    let rule = share_rule(need);
    lines(ui, Style::Small, Ink::Dim, (x, y + row_h + s), room, &rule)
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

/// Where the way's mark and its words stand while the objective is in the frame: the
/// mark, the plate over it, and the words. `None` while it is out of the frame or
/// within three metres.
pub(super) fn goal_in_frame<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    vp: glam::Mat4,
    goal: &GoalFacts,
) -> Option<(Rect, Rect, String)> {
    if goal.dist <= HERE_UNITS {
        return None;
    }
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
    let words = say(
        W::UiHudGoal,
        &[
            ("place", goal.name.as_str().into()),
            ("dist", num::metres(goal.dist).as_str().into()),
        ],
    );
    let tw = ui.measure(Style::Small, &words);
    let h = 13.0 * s;
    let px = (x - tw * 0.5 - 5.0 * s).clamp(0.0, (fw - tw - 10.0 * s).max(0.0));
    let plate = Rect::new(px.round(), mark.y - h - 2.0 * s, tw + 10.0 * s, h);
    Some((mark, plate, words))
}

/// The way to the objective (LOOK.md 3.5): a gold mark over the place with its name and
/// how far while it is in the frame, a plate with a chevron at the nearer edge while it
/// is not (behind the camera: the side it is on). Nothing within three metres.
pub(super) fn hud_goal<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    vp: glam::Mat4,
    goal: &GoalFacts,
    layout: &HudPlaces,
) {
    if goal.dist <= HERE_UNITS {
        return;
    }
    let s = ui.scale;
    let (fw, fh) = layout.size;
    let dist = num::metres(goal.dist);
    let clip = vp * (goal.at + Vec3::Z * 40.0).extend(1.0);
    if let Some((at, plate, words)) = goal_in_frame(ui, vp, goal) {
        if !ui
            .canvas
            .image(at.x, at.y, at.w, at.h, "waypoint", [1.0; 4])
        {
            ui.canvas.rect(
                at.x + 5.0 * s,
                at.y + 5.0 * s,
                12.0 * s,
                12.0 * s,
                ui::FOCUS,
            );
        }
        ui.plate(plate);
        text_mid(
            ui,
            Style::Small,
            Ink::Bone,
            plate.x + 5.0 * s,
            (plate.y, plate.h),
            &words,
        );
        saw(ui, Id::lit("hud.goal"), &words, plate);
        return;
    }
    // Out of the frame: on the edge of the side it is on, a little over the middle (the
    // prompt's and the bar's rows stay clear).
    let to_right = clip.x > 0.0;
    let nw = ui.measure(Style::Text, &goal.name);
    let dw = ui.measure(Style::Small, &dist);
    let arrow = 16.0 * s;
    let w = nw.max(dw) + 8.0 * s + arrow + 10.0 * s;
    let h = 32.0 * s;
    let x = if to_right {
        fw - MARGIN * s - w
    } else {
        MARGIN * s
    };
    let plate = Rect::new(x.round(), (fh * 0.43).round(), w.round(), h);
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
