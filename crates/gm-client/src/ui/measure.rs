//! A dry run (CLIENT.md 3): a screen's drawing run against a canvas that draws nothing and
//! remembers how far it reached, so that a window is sized by what goes into it before it
//! is drawn. The faces are the real canvas's, so the measure is the drawing's own.

// The kit's API (CLIENT.md 3): the screens' packages are its users.
#![allow(dead_code)]

use super::*;

/// A canvas that draws nothing and keeps the far corner of what it was asked to draw.
pub struct Measure<'m, C: Canvas> {
    real: &'m C,
    /// The largest `x + w` and `y + h` drawn.
    pub reach: (f32, f32),
    clip: Option<Rect>,
}

impl<C: Canvas> Measure<'_, C> {
    fn grow(&mut self, x: f32, y: f32) {
        // What is cut reaches no further than its clip.
        let (x, y) = match self.clip {
            Some(c) => (x.min(c.x + c.w), y.min(c.y + c.h)),
            None => (x, y),
        };
        self.reach = (self.reach.0.max(x), self.reach.1.max(y));
    }
}

impl<C: Canvas> Canvas for Measure<'_, C> {
    fn size(&self) -> (f32, f32) {
        self.real.size()
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, _color: [f32; 4]) {
        self.grow(x + w, y + h);
    }
    fn text(&mut self, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) {
        self.text_in(FaceId::Small, x, y, scale, color, text);
    }
    fn text_in(&mut self, face: FaceId, x: f32, y: f32, scale: f32, _color: [f32; 4], text: &str) {
        let (line, _) = self.real.metrics(face);
        self.grow(x + self.real.width_in(face, scale, text), y + line * scale);
    }
    fn width_in(&self, face: FaceId, scale: f32, text: &str) -> f32 {
        self.real.width_in(face, scale, text)
    }
    fn metrics(&self, face: FaceId) -> (f32, f32) {
        self.real.metrics(face)
    }
    fn has_face(&self, face: FaceId) -> bool {
        self.real.has_face(face)
    }
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, _piece: &str, _color: [f32; 4]) -> bool {
        self.grow(x + w, y + h);
        true
    }
    fn frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        _piece: &str,
        _scale: f32,
        _color: [f32; 4],
    ) -> bool {
        self.grow(x + w, y + h);
        true
    }
    fn icon(&mut self, x: f32, y: f32, side: f32, _key: &str, _color: [f32; 4]) -> bool {
        self.grow(x + side, y + side);
        true
    }
    fn clip(&mut self, r: Option<Rect>) {
        self.clip = r;
    }
}

impl<'a, C: Canvas> Ui<'a, C> {
    /// Run `draw` without drawing: no input reaches it, nothing it does is kept, and what
    /// comes back is how far right and down it drew, at this frame's scale and on this
    /// frame's ground. Draw from `(0, 0)` and the answer is the content's width and height.
    pub fn dry_run(&self, draw: impl FnOnce(&mut Ui<'_, Measure<'_, C>>)) -> (f32, f32) {
        let mut canvas = Measure {
            real: &*self.canvas,
            reach: (0.0, 0.0),
            clip: None,
        };
        let mut state = UiState::default();
        let input = UiInput {
            cursor: (-1.0e6, -1.0e6),
            last_cursor: (-1.0e6, -1.0e6),
            time: self.input.time,
            ..UiInput::default()
        };
        let mut ui = Ui::at_scale(&mut canvas, &mut state, &input, self.scale);
        ui.ground = self.ground;
        ui.touch = self.touch;
        draw(&mut ui);
        canvas.reach
    }
}
