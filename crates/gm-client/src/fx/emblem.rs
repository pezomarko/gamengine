//! An emblem drawn (LOOK.md 13.14, `shape = "emblem"`): a picture as a flat mesh facing the eye,
//! see-through, that flashes white. Unlit triangles of the effects' one draw, like every
//! other shape: the effects have no texture, so a picture is built here, to read as the icon
//! of the ability it stands for does.

use glam::Vec3;
use gm_model::fx::Picture;

use super::{FxMesh, Rgba};

/// The right half of a knight's shield, from the middle of its top to its point, in half
/// heights (x to the right, y up): the outline of the icon `ab_will_of_steel`.
pub(super) const SHIELD: [(f32, f32); 9] = [
    (0.0, 1.0),
    (0.26, 0.82),
    (0.54, 0.71),
    (0.80, 0.66),
    (0.81, 0.24),
    (0.74, -0.14),
    (0.56, -0.50),
    (0.30, -0.80),
    (0.0, -1.0),
];
/// How much of the outline the field inside the rim is; the boss's radius and its cap's.
pub(super) const FIELD: f32 = 0.84;
const BOSS: (f32, f32) = (0.23, 0.15);
/// How bright the shield is where the light falls on it and where it does not: the rim's outer
/// and inner edge, the field's two halves, the boss's edge.
pub(super) const RIM: (f32, f32) = (1.0, 0.62);
pub(super) const HALVES: (f32, f32) = (1.0, 0.78);
const BOSS_EDGE: f32 = 0.5;
/// The right half of a tiger's head from the front, from the middle of its brow to its chin,
/// in half heights: the ear, then the ruff's three points. A fan from its middle.
const HEAD: [(f32, f32); 18] = [
    (0.0, 0.76),
    (0.18, 0.78),
    (0.3, 0.76),
    (0.4, 0.96),
    (0.58, 1.0),
    (0.76, 0.88),
    (0.77, 0.6),
    (0.86, 0.36),
    (1.0, 0.12),
    (0.87, 0.05),
    (0.98, -0.2),
    (0.82, -0.22),
    (0.88, -0.48),
    (0.68, -0.48),
    (0.62, -0.76),
    (0.46, -0.76),
    (0.28, -0.95),
    (0.0, -1.0),
];
/// How much of the outline the coat inside the rim is; its two halves' shades.
const COAT: f32 = 0.93;
const COAT_HALVES: (f32, f32) = (1.0, 0.85);
/// A part of the head: whether it is of the second colour, that colour's shade, how much more
/// it covers than the colour does, and its corners in the right half (convex, both halves have
/// it). Drawn in this order, one over another.
type Part = (bool, f32, f32, &'static [(f32, f32)]);
const PARTS: [Part; 23] = [
    // The brow.
    (
        true,
        0.95,
        1.0,
        &[
            (0.12, 0.44),
            (0.3, 0.58),
            (0.52, 0.56),
            (0.58, 0.42),
            (0.2, 0.3),
        ],
    ),
    // The cheek.
    (
        true,
        0.8,
        1.0,
        &[
            (0.6, 0.12),
            (0.8, 0.1),
            (0.8, -0.3),
            (0.6, -0.46),
            (0.48, -0.1),
        ],
    ),
    // The ear.
    (
        false,
        0.12,
        1.7,
        &[
            (0.45, 0.8),
            (0.5, 0.9),
            (0.62, 0.9),
            (0.68, 0.8),
            (0.64, 0.66),
        ],
    ),
    // Round the eye.
    (
        false,
        0.1,
        1.9,
        &[
            (0.1, 0.2),
            (0.22, 0.36),
            (0.52, 0.42),
            (0.48, 0.26),
            (0.3, 0.16),
        ],
    ),
    // The eye.
    (
        true,
        1.25,
        1.9,
        &[
            (0.22, 0.24),
            (0.32, 0.34),
            (0.44, 0.34),
            (0.4, 0.25),
            (0.3, 0.2),
        ],
    ),
    // Its slit.
    (
        false,
        0.05,
        2.0,
        &[(0.315, 0.31), (0.35, 0.31), (0.345, 0.23), (0.32, 0.23)],
    ),
    // The bridge of the nose.
    (
        false,
        1.25,
        1.0,
        &[(0.0, 0.5), (0.08, 0.4), (0.13, 0.06), (0.0, 0.06)],
    ),
    // The muzzle.
    (
        true,
        1.0,
        1.4,
        &[
            (0.0, -0.04),
            (0.16, 0.04),
            (0.38, -0.02),
            (0.5, -0.16),
            (0.46, -0.28),
            (0.22, -0.27),
            (0.0, -0.2),
        ],
    ),
    // The mouth.
    (
        false,
        0.1,
        2.0,
        &[
            (0.0, -0.2),
            (0.22, -0.27),
            (0.46, -0.28),
            (0.5, -0.44),
            (0.42, -0.66),
            (0.24, -0.8),
            (0.0, -0.83),
        ],
    ),
    // The tongue.
    (
        false,
        0.62,
        1.6,
        &[
            (0.0, -0.52),
            (0.13, -0.56),
            (0.17, -0.7),
            (0.1, -0.79),
            (0.0, -0.8),
        ],
    ),
    // The nose.
    (
        false,
        0.18,
        2.0,
        &[(0.0, 0.05), (0.15, 0.05), (0.11, -0.05), (0.0, -0.13)],
    ),
    // A fang above.
    (
        true,
        1.3,
        2.0,
        &[(0.17, -0.25), (0.33, -0.27), (0.24, -0.52)],
    ),
    // A fang below.
    (true, 1.3, 2.0, &[(0.24, -0.8), (0.38, -0.7), (0.32, -0.55)]),
    // The teeth above.
    (
        true,
        1.15,
        1.8,
        &[(0.0, -0.2), (0.14, -0.24), (0.13, -0.31), (0.0, -0.28)],
    ),
    // The teeth below.
    (
        true,
        1.15,
        1.8,
        &[(0.0, -0.83), (0.16, -0.82), (0.15, -0.75), (0.0, -0.76)],
    ),
    // Stripes.
    (false, 0.1, 1.8, &[(0.0, 0.75), (0.045, 0.72), (0.0, 0.46)]),
    (false, 0.1, 1.8, &[(0.1, 0.77), (0.18, 0.76), (0.1, 0.5)]),
    (false, 0.1, 1.8, &[(0.25, 0.75), (0.33, 0.7), (0.2, 0.56)]),
    (false, 0.1, 1.8, &[(0.78, 0.54), (0.83, 0.4), (0.58, 0.4)]),
    (false, 0.1, 1.8, &[(0.9, 0.24), (0.94, 0.13), (0.58, 0.16)]),
    (
        false,
        0.1,
        1.8,
        &[(0.9, -0.03), (0.92, -0.14), (0.56, -0.02)],
    ),
    (
        false,
        0.1,
        1.8,
        &[(0.82, -0.26), (0.84, -0.38), (0.54, -0.18)],
    ),
    (
        false,
        0.1,
        1.8,
        &[(0.68, -0.5), (0.64, -0.62), (0.54, -0.36)],
    ),
];
/// A point of the boot, as it lies in the icon `ab_haste` drawn 400 to a side, in half heights.
const fn boot(x: f32, y: f32) -> (f32, f32) {
    ((x - 208.0) / 148.0, (197.0 - y) / 148.0)
}
/// The boot's outline, from the front of its cuff round by the heel and the sole.
const BOOT: [(f32, f32); 14] = [
    boot(95.0, 118.0),
    boot(158.0, 84.0),
    boot(220.0, 62.0),
    boot(235.0, 130.0),
    boot(244.0, 205.0),
    boot(290.0, 240.0),
    boot(284.0, 258.0),
    boot(230.0, 290.0),
    boot(122.0, 346.0),
    boot(56.0, 332.0),
    boot(62.0, 300.0),
    boot(118.0, 262.0),
    boot(150.0, 200.0),
    boot(128.0, 165.0),
];
/// A part of the boot: whether it is of the second colour, that colour's shade, how much more it
/// covers than the colour does, and its corners (convex). Drawn in this order over one another.
type Piece = (bool, f32, f32, &'static [(f32, f32)]);
const PIECES: [Piece; 9] = [
    // The shaft, the foot and the toe.
    (
        false,
        1.0,
        1.0,
        &[
            boot(95.0, 118.0),
            boot(220.0, 62.0),
            boot(235.0, 130.0),
            boot(244.0, 205.0),
            boot(150.0, 200.0),
            boot(128.0, 165.0),
        ],
    ),
    (
        false,
        0.9,
        1.0,
        &[
            boot(150.0, 200.0),
            boot(244.0, 205.0),
            boot(290.0, 240.0),
            boot(225.0, 274.0),
            boot(118.0, 262.0),
        ],
    ),
    (
        false,
        0.9,
        1.0,
        &[
            boot(118.0, 262.0),
            boot(225.0, 274.0),
            boot(121.0, 331.0),
            boot(58.0, 318.0),
            boot(62.0, 300.0),
        ],
    ),
    // The sole and the heel.
    (
        false,
        0.35,
        1.5,
        &[
            boot(58.0, 318.0),
            boot(121.0, 331.0),
            boot(122.0, 346.0),
            boot(56.0, 332.0),
        ],
    ),
    (
        false,
        0.35,
        1.5,
        &[
            boot(121.0, 331.0),
            boot(225.0, 274.0),
            boot(230.0, 290.0),
            boot(122.0, 346.0),
        ],
    ),
    (
        false,
        0.35,
        1.5,
        &[
            boot(225.0, 274.0),
            boot(290.0, 240.0),
            boot(284.0, 258.0),
            boot(230.0, 290.0),
        ],
    ),
    // The cuff, and the strap over the instep.
    (
        false,
        0.5,
        1.3,
        &[
            boot(95.0, 118.0),
            boot(220.0, 62.0),
            boot(224.0, 82.0),
            boot(104.0, 135.0),
        ],
    ),
    (
        false,
        0.5,
        1.3,
        &[
            boot(146.0, 208.0),
            boot(244.0, 212.0),
            boot(250.0, 222.0),
            boot(140.0, 220.0),
        ],
    ),
    // The wing's shoulder.
    (
        true,
        1.0,
        1.4,
        &[
            boot(220.0, 216.0),
            boot(228.0, 150.0),
            boot(258.0, 112.0),
            boot(276.0, 128.0),
            boot(262.0, 178.0),
        ],
    ),
];
/// The wing's feathers, each from its quill to its tip, the longest first; the streaks of air
/// behind the heel the same way.
const FEATHERS: [[(f32, f32); 2]; 6] = [
    [boot(244.0, 146.0), boot(328.0, 46.0)],
    [boot(246.0, 158.0), boot(338.0, 88.0)],
    [boot(244.0, 170.0), boot(330.0, 124.0)],
    [boot(240.0, 182.0), boot(316.0, 154.0)],
    [boot(234.0, 194.0), boot(298.0, 180.0)],
    [boot(226.0, 206.0), boot(276.0, 200.0)],
];
const STREAKS: [[(f32, f32); 2]; 3] = [
    [boot(296.0, 236.0), boot(368.0, 186.0)],
    [boot(292.0, 262.0), boot(374.0, 212.0)],
    [boot(238.0, 304.0), boot(326.0, 262.0)],
];
/// Half how wide a feather and a streak are, and how wide the light along the outline.
const FEATHER: f32 = 0.085;
const STREAK: f32 = 0.028;
const LINE: f32 = 0.035;
/// What a flash adds to how much the picture covers, and how near white it brings it.
const FLASH_COVERS: f32 = 0.35;
const FLASH_WHITE: f32 = 0.75;

pub(super) fn flashed(ink: Rgba, shade: f32, flash: f32) -> Rgba {
    let white = flash * FLASH_WHITE;
    let lit = |c: f32| c * shade * (1.0 - white) + white;
    // (Of what it covers now: one that has faded out does not flash.)
    let covers = ink[3] * (1.0 + flash * FLASH_COVERS / ink[3].max(FLASH_COVERS));
    [lit(ink[0]), lit(ink[1]), lit(ink[2]), covers.min(1.0)]
}

impl FxMesh {
    /// The picture at `at`, facing `eye`, `r` half its height, in its two colours, `flash` of
    /// the way to white and, a shield, its pieces `apart` (`blade.rs`). An eye within twice its
    /// size sees it thinner and one inside it not at all: a first person's own does not cover
    /// his view.
    pub fn emblem(
        &mut self,
        picture: Picture,
        at: Vec3,
        r: f32,
        eye: Vec3,
        inks: [Rgba; 2],
        (flash, apart): (f32, f32),
    ) {
        let near = ((eye - at).length() / r.max(1e-3) - 1.0).clamp(0.0, 1.0);
        let [field, rim] = inks.map(|c| [c[0], c[1], c[2], c[3] * near]);
        if near <= 0.0 || r <= 0.0 {
            return;
        }
        let to = (eye - at).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y) * -1.0;
        let up = to.cross(right).normalize_or(Vec3::Z);
        let p = |x: f32, y: f32| at + (right * x + up * y) * r;
        match picture {
            Picture::Shield if apart > 0.0 => self.broken_shield(p, [field, rim], flash, apart),
            Picture::Shield => self.shield(p, [field, rim], flash),
            // (A head is known by what is dark in it: a flash leaves half of that.)
            Picture::Tiger => self.tiger(p, [field, rim], flash * 0.5),
            Picture::Boot => self.boot(p, [field, rim], flash),
            Picture::Seal => self.seal(p, [field, rim], flash),
            Picture::Banner => self.banner(p, [field, rim], flash),
            Picture::Wrath => self.wrath(p, [field, rim], flash),
        }
    }

    fn shield(&mut self, p: impl Fn(f32, f32) -> Vec3, [field, rim]: [Rgba; 2], flash: f32) {
        let edge = |shade| flashed(rim, shade, flash);
        for (side, half) in [(-1.0, HALVES.0), (1.0, HALVES.1)] {
            // (Lighter at the top of each half than at its foot.)
            let plate = |y: f32| flashed(field, half * (0.88 + 0.12 * y), flash);
            for pair in SHIELD.windows(2) {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]].map(|(x, y)| (x * side, y));
                let (outer, inner) = (edge(RIM.0), edge(RIM.1));
                let (in0, in1) = ((x0 * FIELD, y0 * FIELD), (x1 * FIELD, y1 * FIELD));
                self.quad(
                    (p(x0, y0), outer),
                    (p(x1, y1), outer),
                    (p(in1.0, in1.1), inner),
                    (p(in0.0, in0.1), inner),
                );
                self.tri(
                    (p(0.0, 0.0), plate(0.0)),
                    (p(in0.0, in0.1), plate(in0.1)),
                    (p(in1.0, in1.1), plate(in1.1)),
                );
            }
        }
        let on = |k: usize, r: f32| {
            let (sin, cos) = (k as f32 * std::f32::consts::TAU / 12.0).sin_cos();
            p(cos * r, sin * r)
        };
        for k in 0..12 {
            let (dark, lit) = (edge(BOSS_EDGE), edge(1.0));
            self.quad(
                (on(k, BOSS.0), dark),
                (on(k + 1, BOSS.0), dark),
                (on(k + 1, BOSS.1), lit),
                (on(k, BOSS.1), lit),
            );
            self.tri(
                (p(-0.03, 0.04), lit),
                (on(k, BOSS.1), lit),
                (on(k + 1, BOSS.1), lit),
            );
        }
    }
}

impl FxMesh {
    fn boot(&mut self, p: impl Fn(f32, f32) -> Vec3, [leather, white]: [Rgba; 2], flash: f32) {
        let ink = |light: bool, shade: f32, more: f32| {
            let mut ink = flashed(if light { white } else { leather }, shade, flash);
            ink[3] = (ink[3] * more).min(1.0);
            ink
        };
        // A blade from `a` to `b`, widest at `waist` of the way: one half a shade darker.
        let blade = |mesh: &mut FxMesh, [a, b]: [(f32, f32); 2], half, waist: f32, inks| {
            let (x, y) = (b.0 - a.0, b.1 - a.1);
            let k: f32 = half / (x * x + y * y).sqrt();
            let mid = (a.0 + x * waist, a.1 + y * waist);
            let [lit, dim]: [Rgba; 2] = inks;
            let (root, tip) = (p(a.0, a.1), p(b.0, b.1));
            let (up, down) = (
                p(mid.0 - y * k, mid.1 + x * k),
                p(mid.0 + y * k, mid.1 - x * k),
            );
            mesh.tri((root, lit), (up, lit), (tip, lit));
            mesh.tri((root, dim), (tip, dim), (down, dim));
        };
        let streak = ink(true, 1.0, 0.8);
        for way in STREAKS {
            blade(self, way, STREAK, 0.25, [streak, streak]);
        }
        for &(light, shade, more, corners) in &PIECES[..8] {
            let ink = ink(light, shade, more);
            let at = |i: usize| (p(corners[i].0, corners[i].1), ink);
            for i in 1..corners.len() - 1 {
                self.tri(at(0), at(i), at(i + 1));
            }
        }
        // The light along the outline: what the boot is known by against anything behind it.
        let line = ink(true, 1.0, 1.0);
        for i in 0..BOOT.len() {
            let (a, b) = (BOOT[i], BOOT[(i + 1) % BOOT.len()]);
            let (x, y) = (b.0 - a.0, b.1 - a.1);
            let k = LINE / (x * x + y * y).sqrt();
            let out = |q: (f32, f32)| p(q.0 - y * k, q.1 + x * k);
            self.quad(
                (p(a.0, a.1), line),
                (p(b.0, b.1), line),
                (out(b), line),
                (out(a), line),
            );
        }
        for way in FEATHERS {
            blade(
                self,
                way,
                FEATHER,
                0.6,
                [ink(true, 1.1, 1.5), ink(true, 0.72, 1.5)],
            );
        }
        let (_, shade, more, shoulder) = PIECES[8];
        let ink = ink(true, shade, more);
        let at = |i: usize| (p(shoulder[i].0, shoulder[i].1), ink);
        for i in 1..shoulder.len() - 1 {
            self.tri(at(0), at(i), at(i + 1));
        }
    }

    fn tiger(&mut self, p: impl Fn(f32, f32) -> Vec3, [coat, white]: [Rgba; 2], flash: f32) {
        for (side, half) in [(-1.0, COAT_HALVES.0), (1.0, COAT_HALVES.1)] {
            let (skin, edge) = (flashed(coat, half, flash), flashed(white, 1.0, flash));
            for pair in HEAD.windows(2) {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]].map(|(x, y)| (x * side, y));
                let [in0, in1] = [(x0, y0), (x1, y1)].map(|(x, y)| p(x * COAT, y * COAT));
                self.quad(
                    (p(x0, y0), edge),
                    (p(x1, y1), edge),
                    (in1, edge),
                    (in0, edge),
                );
                self.tri((p(0.0, 0.0), skin), (in0, skin), (in1, skin));
            }
            for &(light, shade, more, corners) in &PARTS {
                let mut ink = flashed(if light { white } else { coat }, shade, flash);
                ink[3] = (ink[3] * more).min(1.0);
                let at = |i: usize| (p(corners[i].0 * side, corners[i].1), ink);
                for i in 1..corners.len() - 1 {
                    self.tri(at(0), at(i), at(i + 1));
                }
            }
        }
    }
}

/// The right half of an angry flame, from its highest tongue down to the middle of its foot, in
/// half heights; a fan from `WRATH_HEART`.
const WRATH: [(f32, f32); 11] = [
    (0.0, 1.0),
    (0.15, 0.56),
    (0.27, 0.34),
    (0.52, 0.74),
    (0.6, 0.27),
    (0.66, 0.16),
    (0.94, 0.3),
    (0.88, -0.25),
    (0.68, -0.62),
    (0.36, -0.87),
    (0.0, -0.95),
];
const WRATH_HEART: (f32, f32) = (0.0, -0.25);
/// Its right eye, slanted down to the middle.
const WRATH_EYE: [(f32, f32); 4] = [(0.07, -0.36), (0.5, 0.02), (0.52, -0.24), (0.2, -0.46)];

impl FxMesh {
    /// Dark at its rim, red, and hot at its heart, with two dark slanted eyes in that.
    fn wrath(&mut self, p: impl Fn(f32, f32) -> Vec3, [red, hot]: [Rgba; 2], flash: f32) {
        let ink = |of: Rgba, shade: f32| flashed(of, shade, flash);
        for (size, inner, outer) in [
            (1.18, ink(red, 0.12), ink(red, 0.12)),
            (1.0, ink(red, 1.25), ink(red, 0.8)),
            (0.62, ink(hot, 1.0), ink(red, 1.3)),
        ] {
            let (x0, y0) = WRATH_HEART;
            let at = |(x, y): (f32, f32), side: f32| {
                p((x0 + (x - x0) * size) * side, y0 + (y - y0) * size)
            };
            for side in [-1.0, 1.0] {
                for pair in WRATH.windows(2) {
                    let (a, b) = (at(pair[0], side), at(pair[1], side));
                    self.tri((p(x0, y0), inner), (a, outer), (b, outer));
                }
            }
        }
        let dark = ink(red, 0.05);
        for side in [-1.0, 1.0] {
            let [a, b, c, d] = WRATH_EYE.map(|(x, y)| (p(x * side, y), dark));
            self.quad(a, b, c, d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::recipes::shipped_manifest;
    use super::super::{Effects, Fighter, Of, Side};
    use super::*;
    use gm_core::sim::anim;

    const AT: Vec3 = Vec3::new(10.0, 20.0, 40.0);
    const INKS: [Rgba; 2] = [[0.3, 0.4, 0.6, 0.45], [0.7, 0.8, 0.9, 0.7]];

    fn shield(r: f32, eye: Vec3, flash: f32) -> FxMesh {
        let mut mesh = FxMesh::default();
        mesh.emblem(Picture::Shield, AT, r, eye, INKS, (flash, 0.0));
        mesh
    }

    /// It stands upright in the plane facing the eye, twice `r` high, its point down; it is
    /// see-through and a flash whitens it; an eye inside it is not blinded.
    #[test]
    fn a_shield_faces_the_eye_and_flashes() {
        let eye = Vec3::new(200.0, -60.0, 120.0);
        let mesh = shield(40.0, eye, 0.0);
        assert_eq!(mesh.verts.len(), 16 * 9 + 12 * 9);
        let to = (eye - AT).normalize();
        let ways: Vec<Vec3> = mesh.verts.iter().map(|v| Vec3::from(v.pos) - AT).collect();
        assert!(ways.iter().all(|w| w.dot(to).abs() < 1e-3));
        let up = (Vec3::Z - to * to.z).normalize();
        let heights = ways.iter().map(|w| w.dot(up));
        let (lo, hi) = heights.fold((0.0_f32, 0.0_f32), |(l, h), y| (l.min(y), h.max(y)));
        assert!((lo + 40.0).abs() < 1e-2 && (hi - 40.0).abs() < 1e-2);
        let point = ways
            .iter()
            .min_by(|a, b| a.dot(up).total_cmp(&b.dot(up)))
            .unwrap();
        assert!((*point - up * -40.0).length() < 1e-2, "its point is down");
        let sum = |m: &FxMesh, c: usize| m.verts.iter().map(|v| v.color[c]).sum::<f32>();
        let bright = shield(40.0, eye, 1.0);
        for c in 0..4 {
            assert!(sum(&bright, c) > sum(&mesh, c) * 1.2, "{c}");
        }
        assert!(shield(40.0, AT + Vec3::X * 20.0, 1.0).verts.is_empty());
    }

    /// The tiger's head stands the same way, twice `r` high from its chin to its ears, one
    /// half the other's mirror, and its nose is of its own coat and not the mouth's dark.
    #[test]
    fn a_tiger_faces_the_eye() {
        let eye = Vec3::new(200.0, -60.0, 120.0);
        let mut mesh = FxMesh::default();
        mesh.emblem(Picture::Tiger, AT, 40.0, eye, INKS, (0.0, 0.0));
        let to = (eye - AT).normalize();
        let right = Vec3::Z.cross(to).normalize();
        let up = to.cross(right);
        let ways: Vec<Vec3> = mesh.verts.iter().map(|v| Vec3::from(v.pos) - AT).collect();
        assert!(ways.iter().all(|w| w.dot(to).abs() < 1e-3));
        let most = |d: Vec3| ways.iter().map(|w| w.dot(d)).fold(0.0_f32, f32::max);
        assert!((most(right) - most(-right)).abs() < 1e-2);
        assert!((60.0..=85.0).contains(&(most(up) + most(-up))));
        assert!(mesh.verts.len() < 1000, "{}", mesh.verts.len());
    }

    /// The seal stands the same way, as wide as it is high, its lips and its thread the lightest of
    /// it and its mouth the darkest, over the middle.
    #[test]
    fn a_seal_faces_the_eye_with_its_mouth_sewn_shut() {
        let eye = Vec3::new(200.0, -60.0, 120.0);
        let mut mesh = FxMesh::default();
        mesh.emblem(Picture::Seal, AT, 40.0, eye, INKS, (0.0, 0.0));
        let to = (eye - AT).normalize();
        let up = to.cross(Vec3::Z.cross(to).normalize());
        let way = |v: &super::super::FxVertex| Vec3::from(v.pos) - AT;
        assert!(mesh.verts.iter().all(|v| way(v).dot(to).abs() < 1e-3));
        let most = |d: Vec3| mesh.verts.iter().map(|v| way(v).dot(d)).fold(0.0, f32::max);
        for d in [up, -up, up.cross(to), to.cross(up)] {
            assert!((most(d) - 40.0).abs() < 0.6, "{}", most(d));
        }
        let light = |v: &&super::super::FxVertex| v.color[..3].iter().sum::<f32>();
        let by = |a: &&super::super::FxVertex, b: &&super::super::FxVertex| {
            light(a).total_cmp(&light(b))
        };
        let dark = mesh.verts.iter().min_by(by).unwrap();
        assert!(way(dark).dot(up).abs() < 40.0 * 0.2, "the mouth");
        let thread = mesh.verts.iter().max_by(by).unwrap();
        assert!(way(thread).dot(up).abs() < 40.0 * 0.4, "the thread");
        assert!(mesh.verts.len() < 500, "{}", mesh.verts.len());
    }

    /// The winged boot stands the same way, twice `r` high from its sole to its cuff, its toe to
    /// the left of who looks and its wing to the right, the wing the lightest of it.
    #[test]
    fn a_winged_boot_faces_the_eye() {
        let eye = Vec3::new(200.0, -60.0, 120.0);
        let mut mesh = FxMesh::default();
        mesh.emblem(Picture::Boot, AT, 40.0, eye, INKS, (0.0, 0.0));
        let to = (eye - AT).normalize();
        let right = Vec3::Z.cross(to).normalize();
        let up = to.cross(right);
        let ways: Vec<Vec3> = mesh.verts.iter().map(|v| Vec3::from(v.pos) - AT).collect();
        assert!(ways.iter().all(|w| w.dot(to).abs() < 1e-3));
        let most = |d: Vec3| ways.iter().map(|w| w.dot(d)).fold(0.0_f32, f32::max);
        assert!((76.0..=88.0).contains(&(most(up) + most(-up))));
        let toe = ways
            .iter()
            .min_by(|a, b| a.dot(right).total_cmp(&b.dot(right)));
        assert!(toe.unwrap().dot(up) < -20.0, "its toe is down on the left");
        let light = |v: &super::super::FxVertex| v.color[0];
        let lightest = mesh.verts.iter().map(light).fold(0.0_f32, f32::max);
        let wing = mesh
            .verts
            .iter()
            .zip(&ways)
            .filter(|(v, _)| light(v) == lightest);
        assert!(wing.into_iter().all(|(_, w)| w.dot(right) > 0.0));
        assert!(mesh.verts.len() < 1000, "{}", mesh.verts.len());
    }

    /// A frame of the body 9 at `feet` in `fx`: with `anim`, the statuses `mask` and its row
    /// where it acts one; what was drawn.
    fn frame(
        fx: &mut Effects,
        (feet, side): (Vec3, Side),
        anim: u8,
        mask: u32,
        act: Option<(Of, f32)>,
    ) -> FxMesh {
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / 64.0);
        if let Some((of, cast)) = act {
            fx.acting(9, of, cast);
        }
        let body = Fighter {
            key: 9,
            feet,
            chest: 32.0,
            yaw: 0.0,
            anim,
            swing: None,
            side,
            health: None,
        };
        fx.fighter(&body, &mut mesh);
        fx.carries(&body, mask, &mut mesh);
        fx.draw(Vec3::new(-220.0, 0.0, 160.0), &mut mesh);
        mesh
    }

    fn content() -> (Effects, gm_core::build::ContentPack) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::TOWN)
            .expect("the content");
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        (fx, pack)
    }

    /// Primal Rage is a stance: its fire bursts at the end of the wind-up and not at the
    /// press, on the own body as on another's.
    #[test]
    fn a_stance_lets_go_at_the_end_of_its_wind_up() {
        for side in [Side::Own, Side::Foe] {
            let (mut fx, pack) = content();
            let of = Of::acting(pack.find("primal_rage").expect("the row") + 1);
            let mut most = [0_usize; 2];
            for n in 0..90 {
                let cast = (2..40).contains(&n);
                let state = if cast { anim::CAST } else { anim::IDLE };
                let act = cast.then_some((of, 0.3));
                let mesh = frame(&mut fx, (Vec3::ZERO, side), state, 0, act);
                fx.end();
                let i = usize::from(n >= 2 + 19);
                most[i] = most[i].max(mesh.verts.len());
                assert!(n < 80 || mesh.verts.is_empty(), "{side:?}, frame {n}");
            }
            assert!(most[0] < 200 && most[1] > 600, "{side:?}: {most:?}");
        }
    }

    /// Fury on a body, whoever put it there: its colours go red and flames rise off it while
    /// the zone says so, on every side; both go with it, and the body is as it was.
    #[test]
    fn a_status_with_a_look_is_seen_while_it_is_carried() {
        let bit = 1 << gm_core::vocab::Status::Fury as u32;
        for side in [Side::Own, Side::Friend, Side::Foe] {
            let (mut fx, _) = content();
            for n in 0..200 {
                let on = (10..130).contains(&n);
                let feet = Vec3::X * (n as f32 * 5.0);
                let mask = if on { bit } else { 0 };
                let mesh = frame(&mut fx, (feet, side), anim::IDLE, mask, None);
                fx.end();
                let [r, g, b] = fx.tint(9);
                match n {
                    0..10 | 170.. => {
                        assert_eq!([r, g, b], [1.0; 3], "{side:?}, frame {n}");
                        assert!(mesh.verts.is_empty(), "{side:?}, frame {n}");
                    }
                    40..130 => {
                        assert!(r > 1.5 && g < 1.0 && b < 1.0, "{side:?}: {r} {g} {b}");
                        assert!((60..=552).contains(&mesh.verts.len()));
                        let far = |v: &super::super::FxVertex| Vec3::from(v.pos) - feet;
                        assert!(mesh.verts.iter().all(|v| far(v).truncate().length() < 50.0));
                    }
                    _ => {}
                }
            }
            assert_eq!(fx.tint(10), [1.0; 3], "a body nobody spoke of");
        }
    }

    /// Tiger Roar does no damage, so no hit tells whom it struck: a body that gets a status
    /// the area lays, near it, shows its `caught` once; not the roarer, and not one far off.
    #[test]
    fn an_area_shows_on_whom_its_status_lands() {
        let weak = 1 << gm_core::vocab::Status::Weaken as u32;
        for (at, by, shows) in [(120.0, 4, true), (120.0, 9, false), (600.0, 4, false)] {
            let (mut fx, pack) = content();
            let of = Of::acting(pack.find("tiger_roar").expect("the row") + 1);
            let feet = Vec3::X * at;
            let mut caught = 0;
            for n in 0..60 {
                let mask = if n > 6 { weak } else { 0 };
                let mut mesh = frame(&mut fx, (feet, Side::Foe), anim::IDLE, mask, None);
                if (4..6).contains(&n) {
                    let lies = (Vec3::ZERO, 0.0);
                    fx.area(3, lies, 200.0, None, true, (of, Some(by)), &mut mesh);
                }
                let there = fx.moments.iter().flatten();
                caught = caught.max(there.filter(|m| (m.lasts - 0.45).abs() < 1e-3).count());
                fx.end();
            }
            assert_eq!(caught, usize::from(shows), "{at} from {by}");
        }
    }

    /// Will of Steel on another body: made on the one tick of its cast, once, it goes with the
    /// body that walks off, stands before it toward the eye, and is gone after a second. The
    /// own body's is made by its prediction alone (`on_himself`).
    #[test]
    fn what_a_body_puts_on_itself_shows_once_and_goes_with_it() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::TOWN)
            .expect("the content");
        let of = Of::acting(pack.find("will_of_steel").expect("the row") + 1);
        let eye = Vec3::new(-220.0, 0.0, 160.0);
        for (side, shows) in [(Side::Foe, true), (Side::Own, false)] {
            let mut fx = Effects::default();
            fx.know(Some(&shipped_manifest()), Some(&pack));
            for n in 0..70 {
                let mut mesh = FxMesh::default();
                let feet = Vec3::X * (n as f32 * 5.0);
                fx.begin(1.0 / 64.0);
                let cast = (2..5).contains(&n);
                if cast {
                    fx.acting(9, of, 0.0);
                }
                let body = Fighter {
                    key: 9,
                    feet,
                    chest: 32.0,
                    yaw: 0.0,
                    anim: if cast { anim::CAST } else { anim::IDLE },
                    swing: None,
                    side,
                    health: None,
                };
                fx.fighter(&body, &mut mesh);
                fx.draw(eye, &mut mesh);
                fx.end();
                let drawn = !mesh.verts.is_empty();
                // (The last hundredths have faded to nothing.)
                if !(60..66).contains(&n) {
                    let there = shows && (2..60).contains(&n);
                    assert_eq!(drawn, there, "{side:?}, frame {n}");
                }
                let far =
                    |v: &super::super::FxVertex| (Vec3::from(v.pos) - feet).truncate().length();
                assert!(mesh.verts.iter().all(|v| far(v) < 60.0), "frame {n}");
            }
        }
    }
}
