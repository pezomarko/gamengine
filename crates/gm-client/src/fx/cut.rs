//! The cut a blade leaves across whom it struck (LOOK.md 13.14, `shape = "cut"`): a thin line
//! pointed at both ends, facing the eye, along the way the blade was moving. Unlit triangles of
//! the effects' one draw, like every other shape.

use glam::{Quat, Vec3};

use super::{FxMesh, Rgba};

/// A cut as a frame has it.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub at: Vec3,
    /// The way the blade went, and how far the line is turned from it about the eye's way, in
    /// radians.
    pub way: Vec3,
    pub turn: f32,
    pub long: f32,
    pub half: f32,
    /// The share of it there is, from where the blade came in.
    pub swept: f32,
}

/// The heart's share of the glow's breadth and of its length.
const HEART: (f32, f32) = (0.42, 0.86);

impl FxMesh {
    /// The glow in the first colour, its heart in the second: two thin diamonds. A way that
    /// points at the eye is drawn as the part of it across the eye's, never as nothing.
    pub fn cut(&mut self, c: &Cut, eye: Vec3, [glow, heart]: [Rgba; 2]) {
        if c.swept <= 0.0 || c.long <= 0.0 || c.half <= 0.0 {
            return;
        }
        let to = (eye - c.at).normalize_or(Vec3::X);
        let across =
            (c.way - to * c.way.dot(to)).normalize_or(to.cross(Vec3::Z).normalize_or(Vec3::Y));
        let along = Quat::from_axis_angle(to, c.turn) * across;
        let side = to.cross(along);
        for (ink, (broad, share)) in [(glow, (1.0, 1.0)), (heart, HEART)] {
            let (long, half) = (c.long * share, side * (c.half * broad));
            let tail = c.at - along * (long * 0.5);
            let head = tail + along * (long * c.swept);
            // (Broadest past its middle: it is drawn by the blade, tail first.)
            let waist = tail + (head - tail) * 0.58;
            self.tri((tail, ink), (waist - half, ink), (head, ink));
            self.tri((tail, ink), (head, ink), (waist + half, ink));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LOOK.md 13.14: a cut lies along the blade's way across the eye's, is no longer than it
    /// says, and begins where the blade came in.
    #[test]
    fn a_cut_lies_along_the_blade_s_way() {
        let eye = Vec3::new(0.0, -200.0, 40.0);
        let cut = Cut {
            at: Vec3::new(0.0, 0.0, 40.0),
            way: Vec3::new(1.0, 1.0, -1.0).normalize(),
            turn: 0.0,
            long: 40.0,
            half: 2.0,
            swept: 1.0,
        };
        let drawn = |c: Cut| {
            let mut mesh = FxMesh::default();
            mesh.cut(&c, eye, [[1.0; 4]; 2]);
            mesh.verts
        };
        let whole = drawn(cut);
        assert_eq!(whole.len(), 12);
        for v in &whole {
            let off = Vec3::from(v.pos) - cut.at;
            assert!(off.y.abs() < 1e-3, "it faces the eye");
            // (Down to the right, as the blade went.)
            assert!((off.x + off.z).abs() < 2.9 && off.length() < 20.1, "{off}");
        }
        for v in drawn(Cut { swept: 0.3, ..cut }) {
            assert!(
                v.pos[0] < 0.0,
                "its first third is on the side the blade came from"
            );
        }
        assert!(drawn(Cut { swept: 0.0, ..cut }).is_empty());
        // (The blade came straight at the eye: a level cut.)
        let at_the_eye = drawn(Cut {
            way: Vec3::NEG_Y,
            ..cut
        });
        assert!(at_the_eye.iter().all(|v| (v.pos[2] - 40.0).abs() < 2.1));
    }
}
