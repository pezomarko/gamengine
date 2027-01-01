//! Broken stone and broken ice in the air (LOOK.md 13.14, `each = "rock"` and `"chip"`): lumps
//! with flat faces that tumble as they fly, no two alike, each face a shade of its own between
//! the layer's two colours and lit by the way it faces (`solid.rs`), those turned from the eye
//! left out.

use glam::{Quat, Vec3};

use super::solid::lit;
use super::{FxMesh, Rgba};

/// The corners of a rock before it is broken: a twenty-sided die's, on the unit ball.
const A: f32 = 0.525_731_1;
const B: f32 = 0.850_650_8;
const CORNERS: [Vec3; 12] = [
    Vec3::new(-A, B, 0.0),
    Vec3::new(A, B, 0.0),
    Vec3::new(-A, -B, 0.0),
    Vec3::new(A, -B, 0.0),
    Vec3::new(0.0, -A, B),
    Vec3::new(0.0, A, B),
    Vec3::new(0.0, -A, -B),
    Vec3::new(0.0, A, -B),
    Vec3::new(B, 0.0, -A),
    Vec3::new(B, 0.0, A),
    Vec3::new(-B, 0.0, -A),
    Vec3::new(-B, 0.0, A),
];
const FACES: [[u8; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];
/// How much nearer its middle than `half` a corner may be broken off, and its three sizes, of
/// the largest.
const BROKEN: f32 = 0.34;
const SIZES: Vec3 = Vec3::new(1.0, 0.82, 0.68);
/// A chip's two lesser sizes, of its width.
const CHIP: (f32, f32) = (1.0, 0.62);

/// A lump in the air: its middle, its half width, its half length (a chip's; none: as its
/// width) and how it lies.
pub struct Rock {
    pub at: Vec3,
    pub half: f32,
    pub long: f32,
    pub turned: Quat,
}

/// How a lump lies that has turned `turn` turns: it was born lying anyhow, and rolls the way
/// it flies (`fwd`, with its `left`), a little askew.
pub fn tumbled((fwd, left): (Vec3, Vec3), turn: f32, lots: impl Fn(u8) -> f32) -> Quat {
    let tau = std::f32::consts::TAU;
    let born = Quat::from_euler(
        glam::EulerRot::XYZ,
        lots(20) * tau,
        lots(21) * tau,
        lots(22) * tau,
    );
    let askew = fwd * (lots(23) - 0.5) + fwd.cross(left) * (lots(24) - 0.5);
    let axis = (left + askew).normalize_or(Vec3::Y);
    Quat::from_axis_angle(axis, turn * tau) * born
}

/// A shade between the two colours.
fn between(inks: [Rgba; 2], share: f32) -> Rgba {
    std::array::from_fn(|c| inks[0][c] + (inks[1][c] - inks[0][c]) * share)
}

impl FxMesh {
    /// A face of a lump about `middle`, when it is turned to the eye.
    fn facet(&mut self, middle: Vec3, [a, b, c]: [Vec3; 3], eye: Vec3, ink: Rgba, shine: f32) {
        let normal = (b - a).cross(c - a);
        let out = if normal.dot(a + b + c - middle * 3.0) < 0.0 {
            -normal
        } else {
            normal
        };
        if out.dot(eye - a) > 0.0 {
            let ink = lit(ink, out, shine);
            self.tri((a, ink), (b, ink), (c, ink));
        }
    }

    /// A rock: its corners broken off by `lots`.
    pub fn rock(&mut self, s: &Rock, eye: Vec3, inks: [Rgba; 2], lots: impl Fn(u8) -> f32) {
        if s.half <= 0.05 {
            return;
        }
        let corners: [Vec3; 12] = std::array::from_fn(|i| {
            let far = s.half * (1.0 - BROKEN * lots(i as u8));
            s.at + s.turned * (CORNERS[i] * SIZES * far)
        });
        for (i, f) in FACES.iter().enumerate() {
            let ink = between(inks, lots(64 + i as u8));
            self.facet(s.at, f.map(|k| corners[k as usize]), eye, ink, 0.1);
        }
    }

    /// A chip: two points and four corners between them.
    pub fn chip(&mut self, s: &Rock, eye: Vec3, inks: [Rgba; 2], lots: impl Fn(u8) -> f32) {
        if s.half <= 0.05 {
            return;
        }
        let long = if s.long > 0.0 { s.long } else { s.half * 1.25 };
        let x = s.turned * (Vec3::X * long);
        let y = s.turned * (Vec3::Y * (s.half * CHIP.0));
        let z = s.turned * (Vec3::Z * (s.half * CHIP.1));
        for i in 0..8u8 {
            let side = |bit: u8, v: Vec3| s.at + if i & bit == 0 { v } else { -v };
            let ink = between(inks, lots(64 + i));
            self.facet(s.at, [side(1, x), side(2, y), side(4, z)], eye, ink, 0.25);
        }
    }
}

#[cfg(test)]
mod tests {
    use gm_model::fx::{Each, lot};

    use super::*;

    const EYE: Vec3 = Vec3::new(-300.0, 80.0, 190.0);
    const INKS: [Rgba; 2] = [[0.2, 0.1, 0.1, 1.0], [0.6, 0.5, 0.4, 1.0]];

    fn lump(turn: f32, seed: u16) -> Rock {
        Rock {
            at: Vec3::new(5.0, 7.0, 40.0),
            half: 10.0,
            long: 0.0,
            turned: tumbled((Vec3::X, Vec3::Y), turn, |i| lot(seed, 0, 0, i)),
        }
    }

    /// Whatever way it lies, a rock draws no more than its kind says, none of it farther from
    /// its middle than its size, and is seen from every side; a chip's faces are four.
    #[test]
    fn a_lump_is_no_larger_and_no_heavier_than_it_says() {
        for seed in 0..60 {
            for turn in 0..12 {
                let (s, lots) = (lump(turn as f32 / 12.0, seed), |i: u8| lot(seed, 0, 0, i));
                let mut mesh = FxMesh::default();
                mesh.rock(&s, EYE, INKS, lots);
                let n = mesh.verts.len();
                assert!((18..=Each::Rock.vertices()).contains(&n), "{n}");
                for v in &mesh.verts {
                    let far = (Vec3::from(v.pos) - s.at).length();
                    assert!((4.4..=10.01).contains(&far), "{far}");
                }
                mesh.clear();
                mesh.chip(&s, EYE, INKS, lots);
                // (Near the eye a face may turn from it that from afar would not.)
                assert!(
                    (9..=Each::Chip.vertices()).contains(&mesh.verts.len()),
                    "{}",
                    mesh.verts.len()
                );
            }
        }
    }

    /// It tumbles: a quarter of a turn on, its corners are elsewhere, and no two rocks of a
    /// layer are one shape.
    #[test]
    fn a_rock_tumbles_and_is_like_no_other() {
        let drawn = |turn: f32, seed: u16| {
            let mut mesh = FxMesh::default();
            mesh.rock(&lump(turn, seed), EYE, INKS, |i| lot(seed, 0, 0, i));
            mesh.verts.iter().map(|v| v.pos).collect::<Vec<_>>()
        };
        assert_eq!(
            drawn(0.1, 3),
            drawn(0.1, 3),
            "the same turn is the same frame"
        );
        assert_ne!(drawn(0.1, 3), drawn(0.35, 3));
        assert_ne!(drawn(0.1, 3), drawn(0.1, 4));
    }
}
