//! What is higher than its place, scrolled: by the wheel over it, by the bar at its right, and by
//! whoever brings a part of it into sight.

use crate::ui::{Canvas, FAINT, FOCUS, Id, LAYER_INK, LAYER_PLATES, Rect, Ui, UiInput, WELL};

#[derive(Clone, Debug, Default)]
pub struct Scroll {
    /// How far down, and how high all of it was when it was last drawn, pixels.
    by: f32,
    high: f32,
    /// The bar is in the hand, and where on its knob.
    held: Option<f32>,
}

impl Scroll {
    /// The bar and the wheel; what is left for the things themselves, and where their top is now.
    pub fn place<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        input: &UiInput,
        id: Id,
        r: Rect,
    ) -> (Rect, f32) {
        let s = ui.scale;
        let most = (self.high - r.h).max(0.0).round();
        if most <= 0.0 {
            (self.by, self.held) = (0.0, None);
            return (r, r.y);
        }
        if r.contains(input.cursor) && input.wheel != 0.0 {
            self.by -= input.wheel * 3.0 * ui.line();
        }
        let rail = Rect::new(r.x + r.w - 5.0 * s, r.y, 5.0 * s, r.h);
        let knob = (rail.h * rail.h / self.high).max(12.0 * s).min(rail.h);
        let way = (rail.h - knob).max(1.0);
        let _ = ui.pressed_on(&id, rail, "More");
        if input.pressed && rail.contains(input.cursor) {
            // (On the knob it is held where it is taken; beside it, the knob comes.)
            let on = input.cursor.1 - (rail.y + way * self.by.clamp(0.0, most) / most);
            let there = (0.0..knob).contains(&on);
            self.held = Some(if there { on } else { knob * 0.5 });
        }
        if !input.down {
            self.held = None;
        }
        if let Some(on) = self.held {
            self.by = (input.cursor.1 - on - rail.y) / way * most;
        }
        self.by = self.by.clamp(0.0, most).round();
        ui.canvas.layer(LAYER_PLATES);
        ui.canvas.rect(rail.x, rail.y, rail.w, rail.h, WELL);
        let ink = if self.held.is_some() { FOCUS } else { FAINT };
        let y = (rail.y + way * self.by / most).round();
        ui.canvas.layer(LAYER_INK);
        ui.canvas.rect(rail.x, y, rail.w, knob, ink);
        let room = Rect::new(r.x, r.y, r.w - 8.0 * s, r.h);
        (room, r.y - self.by)
    }

    /// How high all of it is, now that it is drawn.
    pub fn is(&mut self, high: f32) {
        self.high = high;
    }

    /// From `top` to `low`, counted from the first of it, brought into a place so high.
    pub fn show(&mut self, top: f32, low: f32, room: f32) {
        self.by = self.by.min(top).max(low - room);
    }

    pub fn rewind(&mut self) {
        self.by = 0.0;
    }

    /// It is higher than its place.
    pub fn has_more(&self, room: f32) -> bool {
        self.high > room + 1.0
    }
}
