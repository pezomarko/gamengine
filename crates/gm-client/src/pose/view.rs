//! Where the bodies are looked at from. The camera stands before the row and every body
//! turns where it stands, as on three turntables, so that no body hides another from the
//! side; it rises over them, comes nearer, and shifts.

use glam::{Mat4, Vec3};

use super::bodies::Drawn;
use crate::render::{fov_y_deg, view_proj_zoomed};
use crate::ui::Rect;

/// How far the camera stands off, units: far, through a long lens, so that the three are
/// seen nearly alike.
const OFF: f32 = 520.0;
/// How far apart the bodies stand, and the hands where those are looked at from near.
const APART: f32 = 60.0;
const HANDS_APART: f32 = 29.0;
/// The camera brought nearer brings the bodies nearer to each other, down to this: the three
/// stay in the frame.
const NEAREST: f32 = 28.0;
/// The height of the row's middle, and the units from the top of the frame to its foot
/// that a view begins with.
const MIDDLE: f32 = 38.0;
const TALL: f32 = 108.0;
const HAND_TALL: f32 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Front,
    Side,
    Quarter,
    Top,
    Hand,
}

impl View {
    pub const ALL: [View; 5] = [
        View::Front,
        View::Side,
        View::Quarter,
        View::Top,
        View::Hand,
    ];

    /// Its key, its words and its cap.
    pub fn shown(self) -> (&'static str, &'static str, &'static str) {
        match self {
            View::Front => ("front", "Front", "F"),
            View::Side => ("side", "Side", "S"),
            View::Quarter => ("quarter", "Three-quarter", "Q"),
            View::Top => ("top", "Top", "T"),
            View::Hand => ("hand", "Near the hand", "H"),
        }
    }
}

pub struct Camera {
    /// The bodies turned from facing the camera, degrees.
    pub turn: f32,
    /// The camera over them, degrees.
    pub over: f32,
    /// Units from the top of the free part of the frame to its foot.
    tall: f32,
    /// The row shifted in the frame, units: to the right and up.
    shift: (f32, f32),
    /// Each body is moved so that its hand is in the middle of its place.
    pub hands: bool,
}

impl Camera {
    pub fn new() -> Camera {
        let mut camera = Camera {
            turn: 0.0,
            over: 0.0,
            tall: TALL,
            shift: (0.0, 0.0),
            hands: false,
        };
        camera.take(View::Quarter);
        camera
    }

    pub fn take(&mut self, view: View) {
        if view == View::Hand {
            self.hands = !self.hands;
            self.tall = if self.hands { HAND_TALL } else { TALL };
            self.shift = (0.0, 0.0);
            return;
        }
        (self.turn, self.over) = match view {
            View::Front => (0.0, 4.0),
            // (The hand that holds towards the camera.)
            View::Side => (90.0, 4.0),
            View::Top => (0.0, 89.0),
            View::Quarter | View::Hand => (40.0, 12.0),
        };
        self.shift = (0.0, 0.0);
        self.tall = if self.hands { HAND_TALL } else { TALL };
    }

    pub fn drag(&mut self, dx: f32, dy: f32) {
        self.turn = (self.turn + dx * 0.4 + 180.0).rem_euclid(360.0) - 180.0;
        self.over = (self.over + dy * 0.3).clamp(-30.0, 89.0);
    }

    /// The row moved with the pointer, by pixels of a free part `high` pixels tall.
    pub fn pull(&mut self, dx: f32, dy: f32, high: f32) {
        let unit = self.tall / high.max(1.0);
        self.shift.0 += dx * unit;
        self.shift.1 -= dy * unit;
    }

    pub fn wheel(&mut self, turns: f32) {
        self.tall = (self.tall * 0.88f32.powf(turns)).clamp(8.0, 400.0);
    }

    /// The place of the body `i` (-1, 0, 1) in the row.
    pub fn place(&self, i: f32) -> Vec3 {
        let nearer = (APART * self.tall / TALL).clamp(NEAREST, APART);
        Vec3::Y * (i * if self.hands { HANDS_APART } else { nearer })
    }

    /// Where each body stands, turned: its feet at the row's place, or its hand there.
    pub fn stands(&self, drawn: &[Drawn; 3]) -> [Mat4; 3] {
        let turned = Mat4::from_rotation_z(self.turn.to_radians());
        std::array::from_fn(|i| {
            let place = self.place(i as f32 - 1.0);
            let at = match self.hands {
                true => place + Vec3::Z * MIDDLE - turned.transform_point3(drawn[i].palm),
                false => place,
            };
            Mat4::from_translation(at) * turned
        })
    }

    /// What the camera sees, with the row in the middle of `free`, in a frame
    /// of `size` pixels.
    pub fn sees(&self, size: (f32, f32), free: Rect) -> Mat4 {
        let unit = self.tall / free.h.max(1.0);
        let whole = unit * size.1;
        let half = (fov_y_deg().to_radians() * 0.5).tan();
        // (`view_proj_zoomed` divides the angle, not its tangent.)
        let angle = 2.0 * (whole * 0.5 / OFF).atan();
        let zoom = (2.0 * half.atan()) / angle;
        let (so, co) = self.over.to_radians().sin_cos();
        let back = Vec3::new(co, 0.0, so);
        let up = Vec3::new(-so, 0.0, co);
        let (mx, my) = free.centre();
        let right = (size.0 * 0.5 - mx) * unit - self.shift.0;
        let rise = (my - size.1 * 0.5) * unit - self.shift.1;
        let eye = Vec3::Z * MIDDLE + back * OFF + Vec3::Y * right + up * rise;
        view_proj_zoomed(eye, 180.0, self.over, size.0 / size.1.max(1.0), zoom)
    }
}

/// Where a point of the world is in a frame of `size` pixels.
pub fn seen_at(vp: Mat4, size: (f32, f32), at: Vec3) -> (f32, f32) {
    let p = vp.project_point3(at);
    ((p.x + 1.0) * 0.5 * size.0, (1.0 - p.y) * 0.5 * size.1)
}
