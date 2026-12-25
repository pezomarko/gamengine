use super::*;

/// How far, in dots, a name is moved from over its head to be clear of a plate; one that
/// would have to go further is not drawn (the plate it would lie under says who is
/// fought, and the body is still there to see).
const TAG_REACH: f32 = 60.0;
/// The same for the way's mark, which matters more; past this it is a plate at the edge.
const WAY_REACH: f32 = 110.0;

/// Whether two rects have a point in common, or are nearer than `gap`.
pub(super) fn cross(a: Rect, b: Rect, gap: f32) -> bool {
    a.x < b.x + b.w + gap && b.x < a.x + a.w + gap && a.y < b.y + b.h + gap && b.y < a.y + a.h + gap
}

/// `r` moved by the least that takes it off all of `plates`, `gap` from them and inside a
/// frame of `size`: beside them, or over or under them, or both. `None` where that is
/// further than `reach`.
pub(super) fn slid(
    r: Rect,
    plates: &[Rect],
    gap: f32,
    reach: f32,
    size: (f32, f32),
) -> Option<Rect> {
    // (A frame narrower than it holds what it can of it.)
    let r = Rect::new(
        r.x.clamp(0.0, (size.0 - r.w).max(0.0)),
        r.y.clamp(0.0, (size.1 - r.h).max(0.0)),
        r.w,
        r.h,
    );
    if !plates.iter().any(|p| cross(r, *p, 0.0)) {
        return Some(r);
    }
    // What it can meet on the way: the others do not matter.
    let near: Vec<Rect> = plates
        .iter()
        .copied()
        .filter(|p| cross(r, *p, reach + gap))
        .collect();
    let mut xs = vec![r.x];
    let mut ys = vec![r.y];
    for p in &near {
        xs.extend([p.x - gap - r.w, p.x + p.w + gap]);
        ys.extend([p.y - gap - r.h, p.y + p.h + gap]);
    }
    let mut best: Option<(f32, Rect)> = None;
    for x in &xs {
        for y in &ys {
            let far = (x - r.x).abs() + (y - r.y).abs();
            let to = Rect::new(*x, *y, r.w, r.h);
            let inside =
                to.x >= 0.0 && to.y >= 0.0 && to.x + to.w <= size.0 && to.y + to.h <= size.1;
            if inside
                && far <= reach
                && best.is_none_or(|(b, _)| far < b)
                && !near.iter().any(|p| cross(to, *p, 0.0))
            {
                best = Some((far, to));
            }
        }
    }
    best.map(|(_, to)| to)
}

/// The plates that stand still this frame, measured once before any is drawn.
#[derive(Default)]
pub(super) struct Still {
    /// The plate of the one fought, and the tracker's paper: as high as what they say.
    pub target: Rect,
    pub tracker: Rect,
    /// All of them.
    pub all: Vec<Rect>,
}

/// The plates that stand still this frame (LOOK.md 3.7), before any of them is drawn: the
/// HUD's own, a finger's buttons, and what the frame before had up of what the game says
/// (`HudView::over`). What follows the world, the names over the heads and the way's
/// mark, keeps clear of them.
pub(super) fn plates<C: HudCanvas>(
    ui: &Ui<'_, C>,
    facts: &HudFacts,
    layout: &HudPlaces,
    view: &HudView<'_>,
) -> Still {
    let s = ui.scale;
    let mut still = Still {
        all: [view.over, view.windows].concat(),
        ..Still::default()
    };
    let out = &mut still.all;
    out.extend(
        view.touch
            .buttons
            .iter()
            .filter(|(b, _)| !matches!(b, TouchButton::Hot(_)))
            .map(|(_, r)| *r),
    );
    if let Some(gun) = &facts.gun {
        out.push(ammo_plate(ui, gun, layout).0);
    }
    if facts.own.is_none() {
        return still;
    }
    out.push(layout.own);
    out.extend(squad_plate(&facts.squad, layout));
    if let Some(t) = &facts.target {
        still.target = target_plate(ui, t, layout);
        out.push(still.target);
    }
    if let Some(t) = &facts.tracker {
        still.tracker = tracker_plate(ui, t, layout);
        out.push(still.tracker);
    }
    // The statuses over the bar; the bar with its key caps and its names, as one.
    out.extend(status_chips(ui, &facts.statuses, layout));
    if let (Some(first), Some(last)) = (layout.cells.first(), layout.cells.last()) {
        let (left, top) = (first.x - 6.0 * s, first.y - 5.0 * s);
        let foot = first.y + ui.cell_height(first.h);
        out.push(Rect::new(
            left,
            top,
            last.x + last.w + 6.0 * s - left,
            foot - top,
        ));
    }
    still
}

/// A name's plate clear of the plates that stand still (`still`), and of `others`, by the
/// least move; `None` where there is no room for it near its head.
pub(super) fn tag_clear(
    plate: Rect,
    still: &[Rect],
    others: &[Rect],
    s: f32,
    size: (f32, f32),
) -> Option<Rect> {
    // (The health's rule under a name is part of it.)
    let with_rule = |r: &Rect| Rect::new(r.x, r.y, r.w, r.h + 3.0 * s);
    let whole = with_rule(&plate);
    let all: Vec<Rect> = still
        .iter()
        .copied()
        .chain(others.iter().map(with_rule))
        .collect();
    slid(whole, &all, s, TAG_REACH * s, size).map(|r| Rect::new(r.x, r.y, plate.w, plate.h))
}

/// The way's mark and its words, moved together clear of the plates that stand still;
/// `None` where there is no room for them near the place.
pub(super) fn way_clear(
    (mark, words): (Rect, Rect),
    still: &[Rect],
    s: f32,
    size: (f32, f32),
) -> Option<(Rect, Rect)> {
    let x = mark.x.min(words.x);
    let both = Rect::new(
        x,
        words.y,
        (mark.x + mark.w).max(words.x + words.w) - x,
        mark.y + mark.h - words.y,
    );
    let to = slid(both, still, 2.0 * s, WAY_REACH * s, size)?;
    let by = |r: Rect| Rect::new(r.x + to.x - both.x, r.y + to.y - both.y, r.w, r.h);
    Some((by(mark), by(words)))
}
