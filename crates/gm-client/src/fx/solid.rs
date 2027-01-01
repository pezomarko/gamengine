//! What of a layer of particles has a body of its own (LOOK.md 13.14, `each = "crystal"` and
//! `"slab"`): ice and rock with facets, each lit by the way it faces, those turned from the
//! eye left out. The effects write no depth, so a layer of them is drawn from the farthest to
//! the nearest (`order`).

use glam::{Vec2, Vec3};
use gm_model::fx::{Each, Layer, Row};

use super::particles::From;
use super::{FxMesh, Rgba};

/// Where the light on them comes from: high, over the left shoulder of whoever looks north.
pub(super) const LIGHT: Vec3 = Vec3::new(-0.45, -0.35, 0.82);
/// A crystal's sides, and the share of it under its point.
const SIDES: usize = 5;
const SHOULDER: f32 = 0.68;
/// How thick a slab is, of its half width, and how much narrower its top.
const THICK: f32 = 0.55;
const TAPER: f32 = 0.78;

/// The particles of a layer in the order they are drawn in: as they are numbered, or, of what
/// is solid, from the farthest from the eye to the nearest.
pub fn order(l: &Layer, row: &Row, t: f32, from: &From) -> impl Iterator<Item = u8> + use<> {
    let mut all: Vec<u8> = (0..l.n).collect();
    let solid = matches!(
        l.each,
        Each::Crystal | Each::Slab | Each::Rock | Each::Chip | Each::Stone
    );
    if solid {
        let far = |k: &u8| {
            l.particle(*k, row, t).map_or(0.0, |p| {
                let (sin, cos) = p.yaw.to_radians().sin_cos();
                let level = p.base + p.out * p.pitch.to_radians().cos();
                let at = from.at + (from.fwd * cos + from.left * sin) * level;
                at.distance_squared(from.eye)
            })
        };
        all.sort_by(|a, b| far(b).total_cmp(&far(a)));
    }
    all.into_iter()
}

/// A colour on a face turned `normal`: darker away from the light, a glint on what faces it.
pub(super) fn lit(ink: Rgba, normal: Vec3, shine: f32) -> Rgba {
    let f = normal.normalize_or_zero().dot(LIGHT.normalize()).max(-0.4);
    let (k, glint) = (0.62 + 0.5 * f, shine * f.max(0.0).powi(4));
    let c = |i: usize| (ink[i] * k + glint).max(0.0);
    [c(0), c(1), c(2), ink[3]]
}

/// A slab of rock (`Each::Slab`): its middle, the ground it stands out of, the way its broad
/// face looks on the level, and its size.
pub struct Slab {
    pub at: Vec3,
    pub ground: f32,
    pub to: Vec2,
    pub tall: f32,
    pub half: f32,
}

impl FxMesh {
    /// A crystal from `foot` as far as `way` goes, `r` from its middle to its corners, turned
    /// `turn` turns about itself: the first colour at its foot, the second at its point.
    pub fn crystal(
        &mut self,
        foot: Vec3,
        way: Vec3,
        r: f32,
        turn: f32,
        eye: Vec3,
        inks: [Rgba; 2],
    ) {
        let tall = way.length();
        if tall < 0.5 {
            return;
        }
        let up = way / tall;
        let right = up.cross(Vec3::X).normalize_or(Vec3::Y);
        let ahead = right.cross(up);
        let corner = |i: usize| {
            let a = (i as f32 / SIDES as f32 + turn) * std::f32::consts::TAU;
            right * a.cos() + ahead * a.sin()
        };
        let (shoulder, tip) = (foot + way * SHOULDER, foot + way);
        let mid: Rgba = std::array::from_fn(|c| inks[0][c] + (inks[1][c] - inks[0][c]) * SHOULDER);
        for i in 0..SIDES {
            let (a, b) = (corner(i), corner(i + 1));
            let out = a + b;
            // (Its foot three quarters as wide as its shoulder.)
            let (la, lb) = (foot + a * (r * 0.75), foot + b * (r * 0.75));
            let (ha, hb) = (shoulder + a * r, shoulder + b * r);
            if out.dot(eye - ha) > 0.0 {
                let (low, high) = (lit(inks[0], out, 0.1), lit(mid, out, 0.35));
                self.quad((la, low), (lb, low), (hb, high), (ha, high));
            }
            let slope = out.normalize_or_zero() * (tall * (1.0 - SHOULDER)) + up * r;
            if slope.dot(eye - ha) > 0.0 {
                let (low, high) = (lit(mid, slope, 0.4), lit(inks[1], slope, 0.6));
                self.tri((ha, low), (hb, low), (tip, high));
            }
        }
    }

    /// A slab of rock standing upright, its top broken by `lots`; what is under the ground is
    /// cut off.
    pub fn slab(&mut self, s: &Slab, eye: Vec3, inks: [Rgba; 2], lots: impl Fn(u8) -> f32) {
        let (top, foot) = (s.at.z + s.tall * 0.5, (s.at.z - s.tall * 0.5).max(s.ground));
        if top - foot < 1.0 {
            return;
        }
        let to = s.to.extend(0.0);
        let side = Vec3::new(-to.y, to.x, 0.0);
        let (wide, thick) = (side * s.half, to * (s.half * THICK));
        let level = |z: f32| Vec3::new(s.at.x, s.at.y, z);
        // The four corners round it, and how far each has broken off at the top.
        let signs = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
        let corner = |i: usize| {
            let (t, w) = signs[i % 4];
            let broken = (top - foot) * 0.3 * lots(i as u8 % 4);
            (
                level(foot) + thick * t + wide * w,
                level(top - broken) + (thick * t + wide * w) * TAPER,
            )
        };
        for i in 0..4 {
            let ((la, ha), (lb, hb)) = (corner(i), corner(i + 1));
            let out = (la + lb) * 0.5 - level(foot);
            if out.dot(eye - la) > 0.0 {
                let (low, high) = (lit(inks[0], out, 0.0), lit(inks[1], out, 0.0));
                self.quad((la, low), (lb, low), (hb, high), (ha, high));
            }
        }
        let tops: [Vec3; 4] = std::array::from_fn(|i| corner(i).1);
        if eye.z > top {
            let ink = lit(inks[1], Vec3::Z, 0.06);
            self.quad(
                (tops[0], ink),
                (tops[1], ink),
                (tops[2], ink),
                (tops[3], ink),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a crystal and a slab are drawn with is never more than the table counts them at,
    /// from whichever side they are seen, and nothing of them is under the ground they stand on.
    #[test]
    fn a_crystal_and_a_slab_are_no_more_than_the_table_says() {
        let inks = [[1.0; 4]; 2];
        for turn in 0..12u8 {
            let (sin, cos) = (f32::from(turn) * 30.0).to_radians().sin_cos();
            let eye = Vec3::new(cos * 200.0, sin * 200.0, 90.0);
            let mut mesh = FxMesh::default();
            let way = Vec3::new(8.0, 3.0, 50.0);
            mesh.crystal(Vec3::ZERO, way, 5.0, 0.2, eye, inks);
            let crystal = mesh.verts.len();
            assert!(
                (3..=Each::Crystal.vertices()).contains(&crystal),
                "{crystal}"
            );
            let tip = mesh.verts.iter().map(|v| v.pos[2]).fold(0.0, f32::max);
            assert!((tip - way.z).abs() < 0.01, "{tip}");
            let mut mesh = FxMesh::default();
            let slab = Slab {
                at: Vec3::new(0.0, 0.0, 10.0),
                ground: 0.0,
                to: Vec2::X,
                tall: 40.0,
                half: 8.0,
            };
            mesh.slab(&slab, eye, inks, |_| 0.5);
            let count = mesh.verts.len();
            assert!((6..=Each::Slab.vertices()).contains(&count), "{count}");
            assert!(mesh.verts.iter().all(|v| v.pos[2] >= -0.01));
        }
    }
}
