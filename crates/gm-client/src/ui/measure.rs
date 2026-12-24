//! A dry run (CLIENT.md 3): a screen's drawing run without drawing, to learn how far it
//! reaches, so that a window is sized by what goes into it before it is drawn.
//!
//! The measuring is done by the frame's own canvas (`Canvas::measure`): the same `Ui`
//! type draws and measures, so a screen's code is compiled once. (It was a second canvas
//! type until 2026-12-24, and every screen that measured itself was compiled twice: 84 KB
//! of the browser build for the first five.)

// The kit's API (CLIENT.md 3): the screens' packages are its users.
#![allow(dead_code)]

use super::*;

/// What a canvas keeps while it measures instead of drawing: the far corner of what it
/// was asked to draw. Every canvas holds one and asks it first in each drawing call.
#[derive(Default)]
pub struct Reach {
    on: bool,
    /// The largest `x + w` and `y + h` asked for.
    reach: (f32, f32),
    clip: Option<Rect>,
    /// The runs this one is inside (a measured thing may measure a part of itself).
    outer: Vec<(bool, (f32, f32), Option<Rect>)>,
}

impl Reach {
    /// A dry run begins, or ends and says how far it reached (`Canvas::measure`).
    pub fn measure(&mut self, on: bool) -> (f32, f32) {
        if on {
            self.outer.push((self.on, self.reach, self.clip));
            (self.on, self.reach, self.clip) = (true, (0.0, 0.0), None);
            return (0.0, 0.0);
        }
        let reached = self.reach;
        if let Some((on, reach, clip)) = self.outer.pop() {
            (self.on, self.reach, self.clip) = (on, reach, clip);
        }
        reached
    }

    /// Whether the canvas measures now: then nothing is drawn.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Something would be drawn as far as `(x, y)`.
    pub fn grow(&mut self, x: f32, y: f32) {
        // What is cut reaches no further than its clip.
        let (x, y) = match self.clip {
            Some(c) => (x.min(c.x + c.w), y.min(c.y + c.h)),
            None => (x, y),
        };
        self.reach = (self.reach.0.max(x), self.reach.1.max(y));
    }

    /// What follows is cut to `r` (a measured `Ui::clipped`).
    pub fn clip(&mut self, r: Option<Rect>) {
        self.clip = r;
    }
}

impl<'a, C: Canvas> Ui<'a, C> {
    /// Run `draw` without drawing: no input reaches it, nothing it does is kept, and what
    /// comes back is how far right and down it drew, at this frame's scale and on this
    /// frame's ground. Draw from `(0, 0)` and the answer is the content's width and height.
    pub fn dry_run(&mut self, draw: impl FnOnce(&mut Ui<'_, C>)) -> (f32, f32) {
        let mut state = UiState::default();
        let input = UiInput {
            cursor: (-1.0e6, -1.0e6),
            last_cursor: (-1.0e6, -1.0e6),
            time: self.input.time,
            ..UiInput::default()
        };
        self.canvas.measure(true);
        {
            let mut ui = Ui::at_scale(&mut *self.canvas, &mut state, &input, self.scale);
            ui.ground = self.ground;
            ui.touch = self.touch;
            draw(&mut ui);
        }
        self.canvas.measure(false)
    }
}
