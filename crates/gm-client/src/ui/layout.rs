use super::*;

/// The one scale HUD and screens are drawn at: whole dots, larger on larger frames, or the
/// one somebody chose (1 to 4; 0: by the frame), and never so large that a panel `need`
/// units wide and the tallest one would not fit. By the frame, a line of text is 2 to 3
/// hundredths of the frame's height: two pixels a dot from 720 lines to 1200 (the tallest
/// panel is then two thirds of a 1080-line frame, not all of it), three to 1800, four on
/// 4K. The bundle has an atlas for each (LOOK.md 2.2).
pub fn scale_for(size: (f32, f32), need: f32, chosen: u8) -> f32 {
    let mut s: f32 = match (chosen, size.1) {
        (0, h) if h < 600.0 => 1.0,
        (0, h) if h < 1300.0 => 2.0,
        (0, h) if h < 1900.0 => 3.0,
        (0, _) => 4.0,
        (n, _) => n.min(4) as f32,
    };
    while s > 1.0 && (need * s > size.0 || PANEL_HIGH * s > size.1) {
        s -= 1.0;
    }
    s
}

/// The scale a touch screen asks for when none is chosen (MODES.md 5.6): a dot per
/// device pixel of the browser's ratio (a phone's 2.6 to 3.5 is 3; a tablet's 2 is 2),
/// at least 2, because a finger is wider than a mouse. `scale_for` still shrinks it to
/// what the panels can fit.
pub fn touch_scale(device_pixel_ratio: f32) -> u8 {
    (device_pixel_ratio.round() as u8).clamp(2, 4)
}

/// The same for the screens before the game, which stand alone in the frame: one larger where
/// every panel of theirs fits at it, which is a tablet's frame and no phone's. (At the ratio
/// alone a tablet's small print is 9 of its pixels high, with half the frame empty under it;
/// the game's own HUD wants that room.)
pub fn front_scale(size: (f32, f32), touch: u8) -> u8 {
    let larger = (touch + 1).min(4);
    let fits = size.0 >= FRONT.0 * larger as f32 && size.1 >= FRONT.1 * larger as f32;
    if fits { larger } else { touch }
}

/// The frame those screens are laid out for at the least, in dots (a 1280 by 720 one's).
const FRONT: (f32, f32) = (640.0, 360.0);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    /// A rectangle of this size in the middle of a frame.
    pub fn centred(size: (f32, f32), w: f32, h: f32) -> Rect {
        Rect::new(
            ((size.0 - w) * 0.5).round(),
            ((size.1 - h) * 0.5).round(),
            w,
            h,
        )
    }

    /// What this and `o` share; `None` when they do not meet.
    pub fn meet(&self, o: Rect) -> Option<Rect> {
        let (x0, y0) = (self.x.max(o.x), self.y.max(o.y));
        let (x1, y1) = (
            (self.x + self.w).min(o.x + o.w),
            (self.y + self.h).min(o.y + o.h),
        );
        (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
    }

    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }

    pub fn centre(&self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    /// The rectangle inside, `pad` away from every edge.
    pub fn inset(&self, pad: f32) -> Rect {
        Rect::new(
            self.x + pad,
            self.y + pad,
            (self.w - 2.0 * pad).max(0.0),
            (self.h - 2.0 * pad).max(0.0),
        )
    }
}

/// Rows handed out from the top of a rectangle downwards.
pub struct Column {
    area: Rect,
    at: f32,
    gap: f32,
}

impl Column {
    pub fn new(area: Rect, gap: f32) -> Column {
        Column {
            area,
            at: area.y,
            gap,
        }
    }

    /// The next row, `h` high and as wide as the column.
    pub fn take(&mut self, h: f32) -> Rect {
        let r = Rect::new(self.area.x, self.at, self.area.w, h);
        self.at += h + self.gap;
        r
    }

    /// What is left below the rows taken so far.
    pub fn rest(&self) -> Rect {
        Rect::new(
            self.area.x,
            self.at,
            self.area.w,
            (self.area.y + self.area.h - self.at).max(0.0),
        )
    }
}

#[allow(dead_code)]
impl Rect {
    /// Cut `h` off the top: the piece cut is returned and `self` is what is left.
    pub fn cut_top(&mut self, h: f32) -> Rect {
        let h = h.min(self.h).max(0.0);
        let cut = Rect::new(self.x, self.y, self.w, h);
        self.y += h;
        self.h -= h;
        cut
    }

    pub fn cut_bottom(&mut self, h: f32) -> Rect {
        let h = h.min(self.h).max(0.0);
        self.h -= h;
        Rect::new(self.x, self.y + self.h, self.w, h)
    }

    pub fn cut_left(&mut self, w: f32) -> Rect {
        let w = w.min(self.w).max(0.0);
        let cut = Rect::new(self.x, self.y, w, self.h);
        self.x += w;
        self.w -= w;
        cut
    }

    pub fn cut_right(&mut self, w: f32) -> Rect {
        let w = w.min(self.w).max(0.0);
        self.w -= w;
        Rect::new(self.x + self.w, self.y, w, self.h)
    }

    /// A rectangle of `w` by `h` in the middle of this one.
    pub fn centre_in(&self, w: f32, h: f32) -> Rect {
        Rect::new(
            (self.x + (self.w - w) * 0.5).round(),
            (self.y + (self.h - h) * 0.5).round(),
            w,
            h,
        )
    }
}

#[allow(dead_code)]
impl Column {
    /// A row of `h` off the bottom of what is left.
    pub fn take_bottom(&mut self, h: f32) -> Rect {
        let bottom = self.area.y + self.area.h;
        self.area.h = (self.area.h - h - self.gap).max(0.0);
        Rect::new(self.area.x, bottom - h, self.area.w, h)
    }

    /// The next `n` rows, each `h` high.
    pub fn rows(&mut self, n: usize, h: f32) -> Vec<Rect> {
        (0..n).map(|_| self.take(h)).collect()
    }
}

/// Cells handed out from the left of a rectangle rightwards, as high as it is.
#[allow(dead_code)]
pub struct Row {
    area: Rect,
    gap: f32,
}

#[allow(dead_code)]
impl Row {
    pub fn new(area: Rect, gap: f32) -> Row {
        Row { area, gap }
    }

    /// The next cell from the left, `w` wide.
    pub fn take(&mut self, w: f32) -> Rect {
        let cut = self.area.cut_left(w);
        self.area.cut_left(self.gap);
        cut
    }

    /// The next cell from the right, `w` wide.
    pub fn take_right(&mut self, w: f32) -> Rect {
        let cut = self.area.cut_right(w);
        self.area.cut_right(self.gap);
        cut
    }

    /// What is left between the cells taken from both ends.
    pub fn rest(&self) -> Rect {
        self.area
    }

    /// What is left, in `n` equal cells.
    pub fn split(&self, n: usize) -> Vec<Rect> {
        self.weights(&vec![1.0; n])
    }

    /// What is left, shared out by weight (`&[2.0, 1.0]`: two thirds and a third).
    pub fn weights(&self, weights: &[f32]) -> Vec<Rect> {
        let n = weights.len();
        let room = (self.area.w - self.gap * n.saturating_sub(1) as f32).max(0.0);
        let total: f32 = weights.iter().sum::<f32>().max(f32::EPSILON);
        let mut x = self.area.x;
        weights
            .iter()
            .map(|w| {
                let cw = (room * w / total).floor();
                let r = Rect::new(x.round(), self.area.y, cw, self.area.h);
                x += cw + self.gap;
                r
            })
            .collect()
    }
}

/// Cells of one size in rows of `cols`, from the top left of a rectangle.
#[allow(dead_code)]
pub struct Grid {
    area: Rect,
    cols: usize,
    cell: (f32, f32),
    gap: f32,
}

#[allow(dead_code)]
impl Grid {
    pub fn new(area: Rect, cols: usize, cell: (f32, f32), gap: f32) -> Grid {
        Grid {
            area,
            cols: cols.max(1),
            cell,
            gap,
        }
    }

    /// The `i`th cell, row by row.
    pub fn cell(&self, i: usize) -> Rect {
        let (row, col) = (i / self.cols, i % self.cols);
        Rect::new(
            self.area.x + col as f32 * (self.cell.0 + self.gap),
            self.area.y + row as f32 * (self.cell.1 + self.gap),
            self.cell.0,
            self.cell.1,
        )
    }

    /// The height of `n` cells laid out.
    pub fn height(&self, n: usize) -> f32 {
        let rows = n.div_ceil(self.cols);
        rows as f32 * self.cell.1 + rows.saturating_sub(1) as f32 * self.gap
    }
}
