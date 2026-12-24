//! Tips beside what they explain (CLIENT.md 3): opaque, on the side of their subject that
//! has room, raised by the pointer resting there, by the keyboard's focus and by a long
//! press, never over the thing they are about.

// The kit's API (CLIENT.md 3): the screens' packages are its users.
#![allow(dead_code)]

use super::*;

/// The side of its subject a tip is put on, when there is room there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Above,
    Below,
}

impl<'a, C: Canvas> Ui<'a, C> {
    /// Show `lines` beside `subject` at the end of this frame (the first tip asked for in
    /// a frame is the one shown).
    pub fn tip_for(&mut self, subject: Rect, side: Side, lines: TipLines) {
        if self.tip.is_none() && !lines.is_empty() {
            self.tip = Some((subject, side, lines));
        }
    }

    /// The tip of the widget `id` standing at `subject`: shown while the widget has the
    /// keyboard (not under fingers, which have none: a tap gives it the focus), and once
    /// the pointer (or a finger held down) has rested on it for 150 ms.
    /// `lines` is only asked for when the tip shows.
    pub fn tip_on(&mut self, id: &Id, subject: Rect, side: Side, lines: impl FnOnce() -> TipLines) {
        let key = id.as_str();
        let focused = !self.touch && self.state.focus.as_deref() == Some(key);
        let mut rested = false;
        if self.over(subject) {
            let time = self.input.time;
            let since = match &self.state.hover {
                Some((k, t)) if k == key => *t,
                _ => time,
            };
            self.hovered = Some(key.to_string());
            self.state.hover = Some((key.to_string(), since));
            rested = time - since >= 0.15;
        }
        if (rested || focused) && self.tip.is_none() {
            self.tip_for(subject, side, lines());
        }
    }

    /// Where a tip of `w` by `h` goes beside `subject`: on `side` if it fits in the frame,
    /// else the opposite side, else under, over, right, left; at last inside the frame.
    pub(super) fn tip_place(&self, subject: Rect, side: Side, w: f32, h: f32) -> (f32, f32) {
        let gap = 4.0 * self.scale;
        let (fw, fh) = self.size();
        let at = |side: Side| match side {
            Side::Right => (subject.x + subject.w + gap, subject.y),
            Side::Left => (subject.x - gap - w, subject.y),
            Side::Below => (subject.x, subject.y + subject.h + gap),
            Side::Above => (subject.x, subject.y - gap - h),
        };
        let opposite = match side {
            Side::Right => Side::Left,
            Side::Left => Side::Right,
            Side::Above => Side::Below,
            Side::Below => Side::Above,
        };
        let order = [
            side,
            opposite,
            Side::Below,
            Side::Above,
            Side::Right,
            Side::Left,
        ];
        let fits = |(x, y): (f32, f32)| x >= 0.0 && y >= 0.0 && x + w <= fw && y + h <= fh;
        // Beside the subject, slid along it to stay in the frame: it never covers it.
        let slid = |side: Side| {
            let (x, y) = at(side);
            match side {
                Side::Right | Side::Left => (x, y.min(fh - h).max(0.0)),
                Side::Above | Side::Below => (x.min(fw - w).max(0.0), y),
            }
        };
        let (x, y) = order
            .into_iter()
            .map(slid)
            .find(|p| fits(*p))
            .unwrap_or_else(|| {
                let (x, y) = at(Side::Below);
                (x.min(fw - w).max(0.0), y.min(fh - h).max(0.0))
            });
        (x.round(), y.round())
    }

    /// The frame's tip, drawn over everything (called by `end`).
    pub(super) fn draw_tip(&mut self) {
        let Some((subject, side, lines)) = self.tip.take() else {
            return;
        };
        let s = self.scale;
        let pad = 6.0 * s;
        let line = self.line();
        let w = lines
            .iter()
            .map(|(t, _)| self.text_width(t))
            .fold(0.0, f32::max)
            + 2.0 * pad;
        let h = line * lines.len() as f32 + 2.0 * pad;
        let (x, y) = self.tip_place(subject, side, w, h);
        self.canvas.layer(LAYER_OVER);
        if !self.canvas.frame(x, y, w, h, "tooltip", s, [1.0; 4]) {
            self.canvas.rect(x, y, w, h, [0.07, 0.055, 0.045, 1.0]);
            self.outline(Rect::new(x, y, w, h), EDGE);
        }
        for (i, (t, c)) in lines.iter().enumerate() {
            self.canvas
                .text_in(self.face, x + pad, y + pad + line * i as f32, s, *c, t);
        }
        let whole: Vec<String> = lines.iter().map(|(t, _)| t.clone()).collect();
        // A tip is wood wherever its subject stands.
        let was = self.set_ground(Ground::Wood);
        self.note(
            SeenKind::Label,
            &format!("tooltip: {}", whole.join(" / ")),
            Rect::new(x, y, w, h),
        );
        self.ground = was;
    }
}
