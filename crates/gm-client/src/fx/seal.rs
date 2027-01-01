//! The seal of silence as an emblem (`picture = "seal"`, LOOK.md 13.14): a round of wax seen
//! from the front, a mouth across it that is sewn shut. Its field is in the first colour, its
//! rim, its lips and the thread in the second; the mouth is what is dark in it.

use std::f32::consts::TAU;

use glam::Vec3;

use super::emblem::flashed;
use super::{FxMesh, Rgba};

/// The round's sides, its rim's inner edge, and the thin ring inside the rim.
const SIDES: usize = 20;
const RIM: f32 = 0.84;
const RING: (f32, f32) = (0.74, 0.69);
/// The mouth: half its width, half its height in the middle; its lips stand so much out over it.
const MOUTH: (f32, f32) = (0.58, 0.17);
const LIPS: f32 = 0.1;
/// Its parts from one corner to the other.
const PARTS: usize = 8;
/// The stitches across it, how far over the lips they go and half how thick they are.
const STITCHES: [f32; 5] = [-0.4, -0.2, 0.0, 0.2, 0.4];
const OVER: f32 = 0.13;
const THREAD: f32 = 0.034;
/// The dark of the mouth: how much of the field's light, and how much more it covers.
const DARK: (f32, f32) = (0.06, 2.6);

impl FxMesh {
    pub(super) fn seal(
        &mut self,
        p: impl Fn(f32, f32) -> Vec3,
        [wax, light]: [Rgba; 2],
        flash: f32,
    ) {
        let ink = |of: Rgba, shade: f32, more: f32| {
            let mut ink = flashed(of, shade, flash);
            ink[3] = (ink[3] * more).min(1.0);
            ink
        };
        let on = |k: usize, r: f32| {
            let (sin, cos) = (k as f32 * TAU / SIDES as f32).sin_cos();
            p(cos * r, sin * r)
        };
        let (edge, inner) = (ink(light, 1.0, 1.0), ink(light, 0.55, 1.0));
        for k in 0..SIDES {
            // (Lighter above than below, as light falls on it.)
            let high = |k: usize| (k as f32 * TAU / SIDES as f32).sin();
            let field = |k: usize| ink(wax, 0.82 + 0.18 * high(k), 1.0);
            let (a, b) = (k, k + 1);
            self.tri(
                (p(0.0, 0.0), ink(wax, 0.9, 1.0)),
                (on(a, RIM), field(a)),
                (on(b, RIM), field(b)),
            );
            self.quad(
                (on(a, 1.0), edge),
                (on(b, 1.0), edge),
                (on(b, RIM), inner),
                (on(a, RIM), inner),
            );
            self.quad(
                (on(a, RING.0), edge),
                (on(b, RING.0), edge),
                (on(b, RING.1), edge),
                (on(a, RING.1), edge),
            );
        }
        // The lips and the dark between them, a leaf's shape; then the thread across.
        let leaf = |i: usize, over: f32| {
            let x = i as f32 / PARTS as f32 * 2.0 - 1.0;
            let half = (MOUTH.1 + over) * (1.0 - x * x);
            (x * (MOUTH.0 + over), half)
        };
        let (lip, dark) = (ink(light, 0.9, 1.3), ink(wax, DARK.0, DARK.1));
        for (over, ink) in [(LIPS, lip), (0.0, dark)] {
            for i in 0..PARTS {
                let ((x0, h0), (x1, h1)) = (leaf(i, over), leaf(i + 1, over));
                self.quad(
                    (p(x0, h0), ink),
                    (p(x1, h1), ink),
                    (p(x1, -h1), ink),
                    (p(x0, -h0), ink),
                );
            }
        }
        let thread = ink(light, 1.25, 1.8);
        for x in STITCHES {
            let u = x / MOUTH.0;
            let tall = MOUTH.1 * (1.0 - u * u) + OVER;
            // (Each a little aslant, as a thread is drawn through.)
            let (top, foot) = (x + 0.035, x - 0.035);
            self.quad(
                (p(top - THREAD, tall), thread),
                (p(top + THREAD, tall), thread),
                (p(foot + THREAD, -tall), thread),
                (p(foot - THREAD, -tall), thread),
            );
        }
    }
}
