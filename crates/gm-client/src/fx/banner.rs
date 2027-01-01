//! The banner of War Standard (LOOK.md 13.14, `picture = "banner"`): the icon's, a red cloth on a
//! pole, blown out to the right and cut in two tails, with a gold shield on it and a gold hem.

use glam::Vec3;

use super::emblem::flashed;
use super::{FxMesh, Rgba};

/// The pole, in half heights: how far left of the middle it stands (the cloth's weight is to
/// its right, the pole about over the body), half its width, its foot and its top (its point
/// stands over that).
const POLE: f32 = -0.24;
const POLE_HALF: f32 = 0.036;
const POLE_ENDS: (f32, f32) = (-1.0, 0.86);
/// The cloth from the pole outward: at each fold how far out, the middle's height, half its
/// width there and how much light falls on it (the folds of a cloth in the wind).
const FOLDS: [(f32, f32, f32, f32); 8] = [
    (-0.21, 0.36, 0.44, 0.55),
    (-0.04, 0.41, 0.43, 1.0),
    (0.18, 0.37, 0.42, 1.25),
    (0.42, 0.29, 0.41, 0.72),
    (0.62, 0.27, 0.40, 0.48),
    (0.84, 0.33, 0.38, 1.05),
    (1.02, 0.40, 0.36, 1.25),
    // (The notch between the tails begins here.)
    (1.20, 0.38, 0.34, 0.66),
];
/// Where the two tails end, from the last fold's middle.
const TAILS: [(f32, f32); 2] = [(1.62, 0.76), (1.54, 0.06)];
/// How far in the notch is cut: at the last fold but one.
const NOTCH: (f32, f32) = (1.08, 0.39);
/// Half how wide the hem is.
const HEM: f32 = 0.05;
/// The device on the cloth: a shield, its two halves lit apart, from its brow round to its
/// point, and the bar across it in the cloth's own dark.
const SHIELD: [[(f32, f32); 4]; 4] = [
    [(0.04, 0.60), (0.27, 0.54), (0.27, 0.34), (0.04, 0.34)],
    [(0.04, 0.34), (0.27, 0.34), (0.23, 0.18), (0.27, 0.04)],
    [(0.27, 0.54), (0.50, 0.58), (0.50, 0.32), (0.27, 0.34)],
    [(0.27, 0.34), (0.50, 0.32), (0.43, 0.15), (0.27, 0.04)],
];
const BARS: [[(f32, f32); 4]; 2] = [
    [(0.235, 0.52), (0.305, 0.52), (0.305, 0.12), (0.235, 0.12)],
    [(0.08, 0.41), (0.46, 0.40), (0.46, 0.33), (0.08, 0.34)],
];

impl FxMesh {
    pub(super) fn banner(
        &mut self,
        p: impl Fn(f32, f32) -> Vec3,
        [cloth, gold]: [Rgba; 2],
        flash: f32,
    ) {
        let red = |shade: f32| flashed(cloth, shade, flash);
        let gilt = |shade: f32| flashed(gold, shade, flash);
        // The pole, lit on one side, and the point on it.
        for (from, to, shade) in [(-1.0, 0.0, 0.95), (0.0, 1.0, 0.55)] {
            let (l, r) = (POLE + POLE_HALF * from, POLE + POLE_HALF * to);
            let ink = gilt(shade);
            self.quad(
                (p(l, POLE_ENDS.0), ink),
                (p(r, POLE_ENDS.0), ink),
                (p(r, POLE_ENDS.1), ink),
                (p(l, POLE_ENDS.1), ink),
            );
            let wide = POLE + 0.085 * (from + to);
            self.tri(
                (p(POLE, POLE_ENDS.1 - 0.02), ink),
                (p(wide, POLE_ENDS.1 + 0.05), ink),
                (p(POLE, POLE_ENDS.1 + 0.24), ink),
            );
        }
        // The cloth, fold by fold, and its hem above and below.
        for pair in FOLDS.windows(2) {
            let [(x0, y0, h0, s0), (x1, y1, h1, s1)] = [pair[0], pair[1]];
            // (The last piece is cut to the notch.)
            let last = x1 == FOLDS[FOLDS.len() - 1].0;
            if last {
                for to in [1.0, -1.0] {
                    self.quad(
                        (p(x0, y0), red(s0)),
                        (p(x0, y0 + h0 * to), red(s0)),
                        (p(x1, y1 + h1 * to), red(s1)),
                        (p(NOTCH.0, NOTCH.1), red(s1)),
                    );
                }
            } else {
                self.quad(
                    (p(x0, y0 - h0), red(s0 * 0.86)),
                    (p(x0, y0 + h0), red(s0)),
                    (p(x1, y1 + h1), red(s1)),
                    (p(x1, y1 - h1), red(s1 * 0.86)),
                );
            }
            for to in [1.0, -1.0] {
                let edge = |x: f32, y: f32, s: f32| (p(x, y), gilt(0.4 + 0.6 * s));
                self.quad(
                    edge(x0, y0 + (h0 + HEM) * to, s0),
                    edge(x1, y1 + (h1 + HEM) * to, s1),
                    edge(x1, y1 + (h1 - HEM) * to, s1),
                    edge(x0, y0 + (h0 - HEM) * to, s0),
                );
            }
        }
        // The tails.
        let (x, y, h, s) = FOLDS[FOLDS.len() - 1];
        for (to, (tx, ty)) in [(1.0, TAILS[0]), (-1.0, TAILS[1])] {
            let tip = p(tx, ty);
            self.tri(
                (p(NOTCH.0, NOTCH.1), red(s)),
                (p(x, y + h * to), red(s)),
                (tip, red(1.1)),
            );
            let ink = gilt(0.9);
            self.tri(
                (p(x, y + (h + HEM) * to), ink),
                (p(x, y + (h - HEM) * to), ink),
                (tip, ink),
            );
        }
        for (k, corners) in SHIELD.into_iter().enumerate() {
            let ink = gilt(if k < 2 { 1.15 } else { 0.8 });
            let at = |i: usize| (p(corners[i].0, corners[i].1), ink);
            self.quad(at(0), at(1), at(2), at(3));
        }
        for corners in BARS {
            let at = |i: usize| (p(corners[i].0, corners[i].1), red(0.6));
            self.quad(at(0), at(1), at(2), at(3));
        }
    }
}
