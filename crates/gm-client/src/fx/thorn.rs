//! A thorn drawn (LOOK.md 13.14, `each = "thorn"`): a rose's: round and broad at its foot, bent to
//! one side as it thins, to a point; one side of it in the light and one in the shade, with a pale
//! ridge between.

use glam::Vec3;
use gm_model::fx::THORN_PARTS;

use super::{FxMesh, Rgba};

/// How dark its shaded side is, and how far toward its point the ridge lies over the middle.
const SHADE: f32 = 0.42;
/// How far its round foot stands back of it, in half widths.
const ROUND: f32 = 0.75;

/// A thorn: where its foot is, how far and which way its point lies, half its width at the foot,
/// how far its point is bent aside and, in turns about its way, to which side.
pub struct Thorn {
    pub foot: Vec3,
    pub way: Vec3,
    pub half: f32,
    pub bend: f32,
    pub turn: f32,
}

impl FxMesh {
    pub fn thorn(&mut self, t: &Thorn, eye: Vec3, inks: [Rgba; 2]) {
        let long = t.way.length();
        if long < 0.5 {
            return;
        }
        let up = t.way.cross(Vec3::Z).cross(t.way).normalize_or(Vec3::Z);
        let across = t.way.cross(up).normalize_or(Vec3::Y);
        let (sin, cos) = (t.turn * std::f32::consts::TAU).sin_cos();
        let aside = (up * cos + across * sin) * t.bend;
        let n = THORN_PARTS as usize;
        let spine = |i: usize| {
            let u = i as f32 / n as f32;
            t.foot + t.way * u + aside * (u * u)
        };
        let side = |i: usize| {
            let (a, b) = (spine(i.saturating_sub(1)), spine((i + 1).min(n)));
            let u = i as f32 / n as f32;
            (b - a).cross(eye - spine(i)).normalize_or_zero() * (t.half * (1.0 - u).powf(0.8))
        };
        let [foot, point] = inks;
        let ink = |i: usize, k: f32| -> Rgba {
            let u = i as f32 / n as f32;
            let c = |j: usize| (foot[j] + (point[j] - foot[j]) * u) * k;
            [c(0), c(1), c(2), foot[3] + (point[3] - foot[3]) * u]
        };
        // (Its foot: round, seen from behind as from aside.)
        let back = spine(0) - t.way / long * (t.half * ROUND);
        let (left, right) = (spine(0) - side(0), spine(0) + side(0));
        self.tri(
            (left, ink(0, 1.0)),
            (back, ink(0, 0.8)),
            (spine(0), ink(0, 1.3)),
        );
        self.tri(
            (spine(0), ink(0, SHADE)),
            (back, ink(0, SHADE)),
            (right, ink(0, SHADE)),
        );
        for i in 0..n {
            let (a, b) = (spine(i), spine(i + 1));
            let (sa, sb) = (side(i), side(i + 1));
            self.quad(
                (a - sa, ink(i, 1.0)),
                (b - sb, ink(i + 1, 1.0)),
                (b, ink(i + 1, 1.3)),
                (a, ink(i, 1.3)),
            );
            self.quad(
                (a, ink(i, SHADE)),
                (b, ink(i + 1, SHADE)),
                (b + sb, ink(i + 1, SHADE)),
                (a + sa, ink(i, SHADE)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use gm_model::fx::Each;

    use super::*;

    /// LOOK.md 13.14: a thorn goes from its round foot to a point bent aside by `bend`, broadest
    /// at the foot, one side darker than the other, in the vertices the table counts for it.
    #[test]
    fn a_thorn_is_round_at_its_foot_and_bent_to_a_point() {
        let mut mesh = FxMesh::default();
        let t = Thorn {
            foot: Vec3::ZERO,
            way: Vec3::X * 40.0,
            half: 5.0,
            bend: 8.0,
            turn: 0.0,
        };
        let ink = [[0.5, 0.5, 0.5, 1.0]; 2];
        mesh.thorn(&t, Vec3::new(20.0, -300.0, 0.0), ink);
        assert_eq!(mesh.verts.len(), Each::Thorn.vertices());
        let at = |v: &super::super::FxVertex| Vec3::from(v.pos);
        let far = mesh.verts.iter().map(at).max_by(|a, b| a.x.total_cmp(&b.x));
        assert!(
            (far.unwrap() - Vec3::new(40.0, 0.0, 8.0)).length() < 1e-3,
            "{far:?}"
        );
        let near = mesh.verts.iter().map(|v| at(v).x).fold(0.0, f32::min);
        assert!((near + 5.0 * ROUND).abs() < 1e-3);
        let wide = |x: std::ops::Range<f32>| {
            let here = mesh.verts.iter().map(at).filter(|p| x.contains(&p.x));
            here.map(|p| p.z).fold(f32::MIN, f32::max)
        };
        assert!(wide(-1.0..1.0) > 4.5);
        let dark = mesh.verts.iter().map(|v| v.color[0]);
        let (lo, hi) = dark.fold((1.0_f32, 0.0_f32), |(l, h), c| (l.min(c), h.max(c)));
        assert!(lo < 0.25 && hi > 0.6);
    }
}
