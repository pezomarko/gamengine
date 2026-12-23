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
