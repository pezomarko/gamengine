//! Where everything of the map stands, worked out from the frame and the number of
//! stages: the data has no positions (START.md 7.3). A wide frame has the stages as one
//! descent from the top left to the bottom right, what comes after them over its end and
//! the picked one's description in the corner it leaves free; a frame of 640 by 360 dots
//! has them in two rows, the second walked back, and the description under both.

use crate::ui::Rect;

/// A medallion is 44 dots across (the skin's `medal_*`), its halo 48.
pub(super) const MEDAL: f32 = 44.0;
pub(super) const HALO: f32 = 48.0;
/// From a medallion's middle down to its name.
const TO_NAME: f32 = 26.0;
/// The plate over the medallion that says one stands there, and the room it takes.
pub(super) const TAG: f32 = 13.0;
const TAG_ROOM: f32 = 16.0;

/// The most the card takes, in dots (mockup 14), and the least of a frame that is wide.
const WIDEST: (f32, f32) = (900.0, 496.0);
const WIDE_FROM: (f32, f32) = (800.0, 440.0);
/// The card of a small frame.
const SMALL: (f32, f32) = (764.0, 376.0);

/// The map's places in pixels.
pub(super) struct Plan {
    pub wide: bool,
    pub paper: Rect,
    pub head: Rect,
    /// The middles of the medallions, in the order of the stages.
    pub at: Vec<(f32, f32)>,
    /// How wide a stage's place under the pointer is, and how wide its words may be.
    pub hit_w: f32,
    pub words_w: f32,
    /// Lines of small print there is room for under a name.
    pub lines: usize,
    /// What the world offers after the last stage.
    pub after: Rect,
    /// The picked stage in words.
    pub detail: Rect,
    /// Where the descent begins and ends, for the line between two places.
    pub body: Rect,
}

/// What the plan is told of the faces, in pixels: a name's line and a line of small print.
#[derive(Clone, Copy)]
pub(super) struct Lines {
    pub name: f32,
    pub small: f32,
}

impl Plan {
    /// The map of `n` stages in a frame of `size` pixels at `s` pixels a dot.
    pub fn of(size: (f32, f32), s: f32, n: usize, lines: Lines) -> Plan {
        let (dw, dh) = (size.0 / s, size.1 / s);
        if dw >= WIDE_FROM.0 && dh >= WIDE_FROM.1 {
            Plan::wide(size, s, n, lines)
        } else {
            Plan::rows(size, s, n, lines)
        }
    }

    fn wide(size: (f32, f32), s: f32, n: usize, lines: Lines) -> Plan {
        let paper = Rect::centred(
            size,
            (size.0 - 32.0 * s).min(WIDEST.0 * s).round(),
            (size.1 - 24.0 * s).min(WIDEST.1 * s).round(),
        );
        let mut body = paper.inset(18.0 * s);
        let head = {
            body.y -= 6.0 * s;
            body.h += 6.0 * s;
            body.cut_top(42.0 * s)
        };
        let words_w = 132.0 * s;
        let detail = {
            let w = (body.w * 0.4).clamp(306.0 * s, 344.0 * s);
            let h = (body.h * 0.5).clamp(192.0 * s, 214.0 * s).round();
            Rect::new(body.x, body.y + body.h - h, w.round(), h)
        };
        let after = {
            let (w, h) = (188.0 * s, lines.name + 3.0 * lines.small + 14.0 * s);
            Rect::new(body.x + body.w - w, body.y, w, h)
        };
        // Under a medallion's middle: its name and two lines of what it gives.
        let foot = TO_NAME * s + lines.name + 2.0 * lines.small;
        let first = (body.x + words_w * 0.5, body.y + (TAG_ROOM + HALO * 0.5) * s);
        let last = (body.x + body.w - words_w * 0.5, body.y + body.h - foot);
        let steps = n.saturating_sub(1).max(1) as f32;
        let dx = (last.0 - first.0) / steps;
        // The stages over the description end above it: the way falls more gently there
        // than after them.
        let over = (0..n)
            .take_while(|i| {
                first.0 + *i as f32 * dx - words_w * 0.5 < detail.x + detail.w + 6.0 * s
            })
            .count()
            .max(1);
        let floor = detail.y - 8.0 * s - foot;
        let straight = (last.1 - first.1) / steps;
        let gentle = match over {
            0 | 1 => straight,
            over => straight.min((floor - first.1) / (over - 1) as f32).max(0.0),
        };
        let bend = first.1 + gentle * (over - 1) as f32;
        let steep = (last.1 - bend) / (n.saturating_sub(over)).max(1) as f32;
        let at = (0..n)
            .map(|i| {
                let y = if i < over {
                    first.1 + gentle * i as f32
                } else {
                    bend + steep * (i + 1 - over) as f32
                };
                ((first.0 + i as f32 * dx).round(), y.round())
            })
            .collect();
        Plan {
            wide: true,
            paper,
            head,
            at,
            hit_w: (dx - 4.0 * s).min(words_w),
            words_w,
            lines: 2,
            after,
            detail,
            body,
        }
    }

    /// Two rows of places, what comes after the last stage being one more of them.
    fn rows(size: (f32, f32), s: f32, n: usize, lines: Lines) -> Plan {
        let paper = Rect::centred(
            size,
            (size.0 - 12.0 * s).min(SMALL.0 * s).round(),
            (size.1 - 8.0 * s).min(SMALL.1 * s).round(),
        );
        let mut body = paper.inset(12.0 * s);
        let head = {
            body.y -= 4.0 * s;
            body.h += 8.0 * s;
            body.cut_top(28.0 * s)
        };
        let cols = (n + 1).div_ceil(2).max(1);
        let cell_w = body.w / cols as f32;
        let row_h = TO_NAME * s + HALO * 0.5 * s + lines.name + lines.small + 2.0 * s;
        let place = |i: usize| {
            let (row, col) = (i / cols, i % cols);
            // The second row is walked back: the way turns at the right edge.
            let col = if row == 0 { col } else { cols - 1 - col };
            (
                (body.x + (col as f32 + 0.5) * cell_w).round(),
                (body.y + row as f32 * row_h + HALO * 0.5 * s).round(),
            )
        };
        let at: Vec<(f32, f32)> = (0..n).map(place).collect();
        let (ax, ay) = place(n);
        let after = Rect::new(
            (ax - cell_w * 0.5 + 2.0 * s).round(),
            (ay - HALO * 0.5 * s + 3.0 * s).round(),
            (cell_w - 6.0 * s).round(),
            row_h - 8.0 * s,
        );
        let top = body.y + 2.0 * row_h + 2.0 * s;
        let detail = Rect::new(body.x, top, body.w, body.y + body.h - top);
        Plan {
            wide: false,
            paper,
            head,
            at,
            hit_w: cell_w - 4.0 * s,
            words_w: cell_w - 8.0 * s,
            lines: 1,
            after,
            detail,
            body,
        }
    }

    /// How far under a medallion's middle its name begins.
    pub fn to_name(&self, s: f32) -> f32 {
        TO_NAME * s
    }

    /// What stands at place `i`: a stage's middle, or what comes after them.
    pub fn middle(&self, i: usize) -> (f32, f32) {
        self.at.get(i).copied().unwrap_or(self.after.centre())
    }

    /// The place an arrow leads to from `i`, of the `n` stages and what comes after them:
    /// the neighbour along the way that lies the arrow's way; where neither does, down
    /// goes on and up goes back.
    pub fn step(&self, i: usize, (dx, dy): (f32, f32)) -> usize {
        let last = self.at.len();
        let from = self.middle(i);
        let toward = |j: usize| {
            let to = self.middle(j);
            let (x, y) = (to.0 - from.0, to.1 - from.1);
            (x * dx + y * dy) / (x * x + y * y).sqrt().max(1.0)
        };
        let next = (i < last).then_some(i + 1);
        let before = i.checked_sub(1);
        let best = [next, before]
            .into_iter()
            .flatten()
            .map(|j| (j, toward(j)))
            .filter(|(_, along)| *along > 0.2)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(j, _)| j);
        match best {
            Some(j) => j,
            None if dy > 0.0 => next.unwrap_or(i),
            None if dy < 0.0 => before.unwrap_or(i),
            None => i,
        }
    }
}
