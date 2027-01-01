use super::*;

/// The HUD's margin, the side of a cell and how far apart cells stand, in dots (LOOK.md
/// 3): 60 in a wide frame, 56 in a narrow one (under `NARROW_DOTS`, a 1280 x 720 frame),
/// which is as wide as a cell's name plate: no name lies on another.
pub(crate) const MARGIN: f32 = 10.0;
pub(crate) const CELL: f32 = 44.0;
const PITCH: f32 = 60.0;
const PITCH_NARROW: f32 = 56.0;
/// The gap between the abilities' cells and the items'.
const ITEM_GAP: f32 = 10.0;
/// A frame under this many dots wide is narrow: no portraits on the squad and the one
/// fought, no corner plate, cells closer.
pub(crate) const NARROW_DOTS: f32 = 760.0;
/// The log beside the bar is no narrower than this many dots: a line of it is then some 25
/// characters.
pub(crate) const CHAT_LEAST: f32 = 150.0;
/// A frame a finger plays in that is under this many dots wide is a phone's (780 to 932;
/// a tablet's 1024 are a desk's room and more): it has a few names and not all of them
/// (`few_tags`).
const PHONE_DOTS: f32 = 950.0;

/// Whether the frame is a phone's.
pub(super) fn phone<C: ui::Canvas>(ui: &Ui<'_, C>) -> bool {
    ui.touch && ui.size().0 < PHONE_DOTS * ui.scale
}

/// Under fingers the right edge is the thumb's (MODES.md 5.6): Menu and Sit stand there, one
/// under the other in the corner, and the tracker and the banners keep this much left of it.
/// A button a thumb has learned stays where it is, whatever a plate has to say.
pub(crate) const FINGER_COLUMN: f32 = CELL + 8.0;
/// From the bar's cells up to the foot of the lessons' lane: the keys' caps (5 dots), 4
/// between, the statuses' row (22), 6 between.
const OVER_BAR: f32 = 37.0;
/// A lesson's strip with one line in it, and the room under the own body's feet, for the
/// ring round them.
const LESSON_H: f32 = 25.0;
const FEET_ROOM: f32 = 16.0;
/// The player's plate.
const OWN_W: f32 = 218.0;
const OWN_H: f32 = 68.0;

/// Where everything of the HUD stands this frame, in pixels (LOOK.md 3): its own plates,
/// and what the lanes of what the game says are moved by (`lanes`; `notice.rs` draws
/// those, the HUD only keeps their places clear).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HudPlaces {
    pub size: (f32, f32),
    pub scale: f32,
    /// Under `NARROW_DOTS` wide.
    pub narrow: bool,
    /// A finger's frame: no key caps, a finger's controls on the right.
    pub touch: bool,
    /// The player's plate, top left.
    pub own: Rect,
    /// The squad's plate under it: its place and width; its height is its rows' once it is
    /// drawn, nothing with nobody in it.
    pub squad: Rect,
    /// The plate of the one fought, top middle (right of the own plate in a narrow frame):
    /// its place and width; its height is its content's once it is drawn, nothing without
    /// one.
    pub target: Rect,
    /// The tracker, top right: its place and width; its height is its content's
    /// (`tracker_bottom` once it is drawn).
    pub tracker: Rect,
    pub tracker_bottom: f32,
    /// The hotbar's cells, in the bar's order, and the top of the statuses' row over them.
    pub cells: Vec<Rect>,
    pub statuses: (f32, f32),
    /// The teaching lane: the middle of its strip and its bottom edge, over the statuses.
    pub teaching: (f32, f32),
    /// The toast lane: its right edge and its top, under the tracker.
    pub toast: (f32, f32),
    /// The corner plate (the place, the menu's and the chat's keys): its right and bottom
    /// edges; `None` where it would touch the bar (a narrow frame, a finger's).
    pub corner: Option<(f32, f32)>,
}

impl HudPlaces {
    /// The frame's layout for a bar of these cells (`true`: an item's cell).
    pub(crate) fn of<C: ui::Canvas>(
        ui: &Ui<'_, C>,
        cells: impl Iterator<Item = bool>,
    ) -> HudPlaces {
        let items: Vec<bool> = cells.collect();
        let n_items = items.iter().filter(|i| **i).count();
        HudPlaces::at(
            ui.size(),
            ui.scale,
            ui.touch,
            items.len(),
            n_items,
            ui.cell_height(CELL * ui.scale),
        )
    }

    /// The same from plain numbers: `cell_h` is a cell with its name plate (`Ui::cell_height`).
    pub(crate) fn at(
        size: (f32, f32),
        s: f32,
        touch: bool,
        n: usize,
        items: usize,
        cell_h: f32,
    ) -> HudPlaces {
        let (w, h) = size;
        let m = MARGIN * s;
        let narrow = w / s < NARROW_DOTS;
        let own = Rect::new(m, m, OWN_W * s, OWN_H * s);
        let side_w = if narrow { 190.0 } else { OWN_W } * s;
        let squad = Rect::new(m, own.y + own.h, side_w, 0.0);
        let edge = w - m - if touch { FINGER_COLUMN * s } else { 0.0 };
        let tracker_w = side_w.min(200.0 * s);
        let tracker = Rect::new(edge - tracker_w, m, tracker_w, 0.0);
        // The one fought: in the middle; where the middle lies under the own plate or the
        // tracker (a narrow frame), between the two.
        let target = {
            let tw = 300.0 * s;
            let mid = ((w - tw) * 0.5).round();
            let (left, right) = (own.x + own.w + 8.0 * s, tracker.x - 8.0 * s);
            if !narrow && mid >= left && mid + tw <= right {
                Rect::new(mid, m, tw, 0.0)
            } else {
                Rect::new(left, m, (right - left).max(120.0 * s), 0.0)
            }
        };
        let cells = hotbar_rects(size, s, n, items, cell_h);
        let bar_top = cells.first().map_or(h - m - cell_h, |r| r.y);
        let bar_left = cells.first().map_or(w * 0.5, |r| r.x);
        // The statuses: over the key caps of the cells, from the bar's left end.
        let statuses = (bar_left - 4.0 * s, bar_top - (OVER_BAR - 6.0) * s);
        let teaching = (w * 0.5, bar_top - OVER_BAR * s);
        let bar_right = cells.last().map_or(w * 0.5, |r| r.x + r.w + 6.0 * s);
        // The corner plate is about 150 dots wide: where the bar leaves it no room, none.
        let corner =
            (!narrow && !touch && bar_right + 160.0 * s <= w - m).then_some((w - m, h - m));
        HudPlaces {
            size,
            scale: s,
            narrow,
            touch,
            own,
            squad,
            target,
            tracker,
            tracker_bottom: tracker.y,
            statuses,
            teaching,
            toast: (w - m, tracker.y + 8.0 * s),
            corner,
            cells,
        }
    }

    /// The tracker's paper as it was drawn; `None` in a frame without one.
    pub(crate) fn tracker_paper(&self) -> Option<Rect> {
        let r = self.tracker;
        let h = self.tracker_bottom - r.y;
        (h > 0.0).then(|| Rect::new(r.x, r.y, r.w, h))
    }

    /// The tracker was drawn down to `bottom`: what stands under it moves there.
    pub(crate) fn under_tracker(&mut self, bottom: f32) {
        self.tracker_bottom = bottom;
        self.toast.1 = bottom + 12.0 * self.scale;
    }
}

impl HudPlaces {
    /// The line of the frame, from its middle (0) to its lower edge (1), that the Classic
    /// style's camera has the own body's feet on: just over the lane of the lessons, whether
    /// one is up or not, so that nothing of the HUD lies on the body (MODES.md 14.5).
    pub(crate) fn feet(&self) -> f32 {
        // (The lane as it stands without a line of the HUD's own over the bar.)
        let bar = self.cells.first().map_or(self.size.1, |r| r.y);
        let line = bar - (OVER_BAR + LESSON_H + FEET_ROOM) * self.scale;
        (line / self.size.1.max(1.0) * 2.0 - 1.0).clamp(-0.2, 0.8)
    }

    /// The lanes of what the game says (`notice.rs`), moved to where this frame's HUD
    /// leaves them room: the toasts hang under the tracker's foot, the banner under the plate
    /// of the one fought, the lesson's strip
    /// stands over the statuses' row, the chat's plate keeps left of the bar, and the
    /// corner's plate goes where the bar reaches it.
    pub(crate) fn lanes(&self, at: &mut crate::notice::HudLayout) {
        let s = self.scale;
        if let Some(toasts) = &mut at.toasts {
            let foot = toasts.y + toasts.h;
            toasts.y = self.toast.1;
            toasts.h = (foot - toasts.y).max(0.0);
        }
        // The banner hangs under the plate of the one fought, as high as its statuses make it.
        let under = self.target.y + self.target.h + 4.0 * s;
        let beside = at.banner.x >= self.target.x + self.target.w
            || at.banner.x + at.banner.w <= self.target.x;
        if self.target.h > 0.0 && !beside && at.banner.y < under {
            at.banner.h = (at.banner.y + at.banner.h - under).max(0.0);
            at.banner.y = under;
        }
        let foot = at.teach.y + at.teach.h;
        at.teach.h = (self.teaching.1 - at.teach.y).max(0.0);
        if at.low {
            // What shares a low frame's height with the strip rises with it.
            let up = (foot - self.teaching.1).max(0.0);
            at.prompt.1 -= up;
            at.chat.y -= up;
            if let Some(toasts) = &mut at.toasts {
                toasts.h = (toasts.h - up).max(0.0);
            }
        }
        if self.corner.is_none() {
            at.corner = None;
        }
        // The open log stops under the squad: its state is what one looks at in a fight.
        at.chat_top = self.squad.y + self.squad.h + 6.0 * s;
        if let Some(first) = self.cells.first() {
            // The bar begins with its first cell's name, up to 8 dots wider than the cell on
            // each side. The log stands beside it, narrower where it must be; where even
            // that is no column to read, over the bar.
            let room = first.x - 12.0 * s - at.chat.x;
            if at.chat.y + at.chat.h > first.y - 8.0 * s && room < at.chat.w {
                if room >= CHAT_LEAST * s {
                    at.chat.w = room;
                } else {
                    at.chat.h = (first.y - 8.0 * s - at.chat.y).max(0.0);
                }
            }
        }
    }
}

/// The hotbar's cells (LOOK.md 3.2): `n` squares of 44 dots, 60 apart (56 in a narrow
/// frame), bottom centre, the last `items` of them (the item cells) a wider gap after the
/// abilities; each stands `cell_h` (the box and its name plate) over the margin.
pub(crate) fn hotbar_rects(
    size: (f32, f32),
    s: f32,
    n: usize,
    items: usize,
    cell_h: f32,
) -> Vec<ui::Rect> {
    let side = CELL * s;
    let pitch = if size.0 / s < NARROW_DOTS {
        PITCH_NARROW
    } else {
        PITCH
    } * s;
    let wide = ITEM_GAP * s;
    let abilities = n.saturating_sub(items);
    let mut total = n.saturating_sub(1) as f32 * pitch + side;
    if abilities > 0 && items > 0 {
        total += wide;
    }
    let x0 = ((size.0 - total) * 0.5).round();
    let y0 = (size.1 - MARGIN * s - cell_h).round();
    (0..n)
        .map(|i| {
            let shift = if i >= abilities && abilities > 0 {
                wide
            } else {
                0.0
            };
            ui::Rect::new(x0 + i as f32 * pitch + shift, y0, side, side)
        })
        .collect()
}

/// The controls a finger may land on (MODES.md 5.6): the menu in the top right corner and
/// the rest under it, always there (until 2026-12-25 they hung under the tracker, and moved
/// whenever it had more or less to say: a playtester's Sit was Menu in the middle of a
/// fight); in the action and gun styles the jump and the second move bottom
/// right, over the bar's line where the bar reaches under them; `E` above them while
/// something is in reach to use (`use_in_reach`); and the bar's cells, where the last
/// frame's HUD drew them (`last`). None is smaller than a cell of the bar: 44 dots, 7 to
/// 8 mm on a phone. Nothing without a finger seen.
pub(crate) fn touch_controls(
    size: (f32, f32),
    s: f32,
    last: Option<&HudPlaces>,
    rpg: bool,
    use_in_reach: bool,
) -> Vec<(TouchButton, ui::Rect)> {
    let (w, h) = size;
    let m = MARGIN * s;
    let mut out = Vec::new();
    let small = CELL * s;
    // The objective's paper opens the journey's map.
    out.extend(
        last.and_then(HudPlaces::tracker_paper)
            .map(|paper| (TouchButton::Journey, paper)),
    );
    let side = 60.0 * s;
    let gap = 10.0 * s;
    // Over the cells' line where the bar reaches under them: a finger's buttons never lie
    // on a cell or its name.
    let cells: &[Rect] = last.map_or(&[], |l| &l.cells);
    let bar_right = cells.last().map_or(0.0, |r| r.x + r.w + 8.0 * s);
    let y = if bar_right > w - m - 2.0 * side - gap {
        cells.first().map_or(h - m, |r| r.y) - 8.0 * s - side
    } else {
        h - m - side
    };
    let step = small + 8.0 * s;
    for (button, top) in [(TouchButton::Menu, m), (TouchButton::Sit, m + step)] {
        let at = ui::Rect::new(w - m - small, top, small, small);
        out.push((button, at));
    }
    if rpg {
        out.push((
            TouchButton::Secondary,
            ui::Rect::new(w - m - side, y, side, side),
        ));
    } else {
        out.push((
            TouchButton::Jump,
            ui::Rect::new(w - m - side, y, side, side),
        ));
        out.push((
            TouchButton::Secondary,
            ui::Rect::new(w - m - side - gap - side, y, side, side),
        ));
    }
    if use_in_reach {
        out.push((
            TouchButton::Use,
            ui::Rect::new(w - m - side, y - gap - side, side, side),
        ));
    }
    for (i, r) in cells.iter().enumerate() {
        out.push((TouchButton::Hot(i as u8), *r));
    }
    out
}
