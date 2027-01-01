//! An arrow, or a crossbow's bolt, as a thing one sees (LOOK.md 13.14, `shape = "arrow"`): a
//! shaft with a lit and a shaded side, a steel head with barbs, three vanes. It flies along its
//! way with its point first; stuck in a wall or in a body it stands the way it came, its head
//! in, and quivers a moment.

use glam::Vec3;

use super::{FxMesh, Rgba};

/// An arrow's measures: how long, half its shaft's width, how far its vanes stand out.
#[derive(Clone, Copy, Debug)]
pub struct Measure {
    pub long: f32,
    pub half: f32,
    pub vane: f32,
}

/// How far its vanes stand out where the recipe does not say, and its head's length and half
/// width: in half widths of the shaft.
const VANE: f32 = 3.4;
const HEAD: (f32, f32) = (6.0, 2.7);
/// How much of a stuck one is in what it struck.
const SUNK: f32 = 0.2;
/// It is never drawn thinner than this share of its distance from the eye, half a side (a pixel
/// and a half of a frame 1080 high): an arrow fifteen metres off is a line still.
const LEAST: f32 = 0.0013;
/// How fast a stuck one's quiver dies away: to a third in that many seconds.
const STILLS: f32 = 0.16;
/// The shaded side of the shaft and of the head, and the vanes' own shades.
const SHADED: f32 = 0.58;
const VANES: [f32; 3] = [1.0, 0.72, 0.5];

/// The way of an arrow stuck for `t` seconds, `sway` [degrees, times a second] of it: its tail
/// swings up and down about its point, less and less.
pub fn quivers(way: Vec3, [far, often]: [f32; 2], t: f32) -> Vec3 {
    let swing = far.to_radians() * (-t / STILLS).exp();
    let over = (Vec3::Z - way * way.z).normalize_or(Vec3::X);
    (way + over * (swing * (t * often * std::f32::consts::TAU).sin())).normalize_or(way)
}

impl FxMesh {
    /// An arrow along `way`, in the colours of its shaft, its vanes and its head: its point at
    /// `at`, or, `stuck`, so far past it as it has gone in.
    pub fn shot_arrow(
        &mut self,
        (at, way): (Vec3, Vec3),
        m: Measure,
        stuck: bool,
        eye: Vec3,
        [wood, feather, steel]: [Rgba; 3],
    ) {
        let point = at + way * if stuck { m.long * SUNK } else { 0.0 };
        let half = m.half.max((eye - at).length() * LEAST);
        let vane = if m.vane > 0.0 {
            m.vane * half / m.half.max(1e-3)
        } else {
            half * VANE
        };
        let over = (Vec3::Z - way * way.z).normalize_or(Vec3::X);
        let side = way.cross(eye - point).normalize_or(over);
        let dim = |c: Rgba, k: f32| [c[0] * k, c[1] * k, c[2] * k, c[3]];
        let p = |back: f32, out: f32| point - way * back + side * out;
        let head = (half * HEAD.0).min(m.long * 0.4);
        // (The side the sun is on: what of the ribbon's two halves looks up.)
        let up = if side.z >= 0.0 { 1.0 } else { -1.0 };
        for (out, k) in [(up, 1.0), (-up, SHADED)] {
            let (wood, steel) = (dim(wood, k), dim(steel, k));
            self.quad(
                (p(m.long, 0.0), wood),
                (p(m.long, out * half), wood),
                (p(head * 0.7, out * half), wood),
                (p(head * 0.7, 0.0), wood),
            );
            self.tri(
                (p(head, out * half * HEAD.1), steel),
                (p(0.0, 0.0), steel),
                (p(head * 0.7, 0.0), steel),
            );
        }
        let across = way.cross(over);
        for (i, k) in VANES.into_iter().enumerate() {
            let (sin, cos) = (i as f32 * std::f32::consts::TAU / 3.0).sin_cos();
            let out = over * cos + across * sin;
            let v = |back: f32, far: f32| point - way * (m.long * back) + out * (vane * far);
            let (foot, rim) = (dim(feather, k * 0.72), dim(feather, k));
            self.quad(
                (v(0.97, 0.1), foot),
                (v(1.0, 1.0), rim),
                (v(0.8, 0.72), rim),
                (v(0.7, 0.1), foot),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INKS: [Rgba; 3] = [
        [0.3, 0.2, 0.1, 1.0],
        [0.9, 0.9, 0.8, 1.0],
        [0.6, 0.7, 0.8, 1.0],
    ];
    const ARROW: Measure = Measure {
        long: 40.0,
        half: 1.0,
        vane: 0.0,
    };

    fn of(at: Vec3, way: Vec3, stuck: bool, eye: Vec3) -> Vec<Vec3> {
        let mut mesh = FxMesh::default();
        mesh.shot_arrow((at, way), ARROW, stuck, eye, INKS);
        mesh.verts.iter().map(|v| Vec3::from(v.pos)).collect()
    }

    /// It flies point first and lies along its way; stuck, its head is in what it struck and
    /// most of it stands out the way it came.
    #[test]
    fn an_arrow_lies_along_its_way_and_sticks_by_its_head() {
        let (at, eye) = (Vec3::new(50.0, 10.0, 30.0), Vec3::new(0.0, -200.0, 80.0));
        let way = Vec3::new(0.8, 0.0, -0.6);
        let along = |v: &Vec3| (*v - at).dot(way);
        for (stuck, most) in [(false, 0.0), (true, 8.0)] {
            let verts = of(at, way, stuck, eye);
            let far = verts.iter().map(along).fold(f32::MIN, f32::max);
            let near = verts.iter().map(along).fold(f32::MAX, f32::min);
            assert!((far - most).abs() < 1e-3, "{far}");
            assert!((near - (most - ARROW.long)).abs() < 1e-3, "{near}");
            for v in &verts {
                let off = (*v - at - way * along(v)).length();
                assert!(off < ARROW.half * VANE + 0.01, "{off}");
            }
        }
        assert!(of(at, way, false, eye).len() <= 48);
    }

    /// From straight behind, as its shooter sees it, its vanes still stand out to three sides.
    #[test]
    fn its_shooter_sees_its_vanes() {
        let (at, eye) = (Vec3::X * 300.0, Vec3::ZERO);
        let verts = of(at, Vec3::X, false, eye);
        let wide = |d: Vec3| verts.iter().map(|v| v.dot(d)).fold(f32::MIN, f32::max);
        assert!(wide(Vec3::Z) > 2.5 && wide(Vec3::Y) > 2.0 && wide(-Vec3::Y) > 2.0);
    }

    /// Its quiver is there at once and gone within the second.
    #[test]
    fn a_stuck_arrow_quivers_and_stills() {
        let way = Vec3::X;
        let off = |t: f32| quivers(way, [6.0, 14.0], t).angle_between(way).to_degrees();
        let first = (0..10).map(|i| off(i as f32 * 0.01)).fold(0.0, f32::max);
        assert!(first > 2.5, "{first}");
        let last = (0..20)
            .map(|i| off(0.8 + i as f32 * 0.01))
            .fold(0.0, f32::max);
        assert!(last < 0.1, "{last}");
        assert_eq!(quivers(way, [0.0, 0.0], 0.01), way);
    }
}
