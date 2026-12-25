//! The ground as the things on it read it (study W5's reference: `gq`, `groundUnder`,
//! `cellSteep`): the rounded heights on each cell's two triangles, the lowest and highest
//! ground under a turned rectangle, a cell's steepness; and the scatter rules' draws.

use super::ground::Sheet;
use super::heights::Heights;

/// The rounded ground of the sheet.
pub struct Surface<'a> {
    pub sheet: &'a Sheet,
    pub q: &'a [i32],
}

impl<'a> Surface<'a> {
    pub fn new(sheet: &'a Sheet, h: &'a Heights) -> Surface<'a> {
        Surface { sheet, q: &h.q }
    }

    fn corners(&self, x: f64, y: f64) -> (f64, f64, [f64; 4]) {
        let s = self.sheet;
        let (fx, fy) = ((x - s.x0) / s.step, (y - s.y0) / s.step);
        let (i, j) = (fx.floor(), fy.floor());
        let (u, v) = (fx - i, fy - j);
        let (i, j) = (i as usize, j as usize);
        let n = s.idx(i, j);
        let h = |k: usize| f64::from(self.q[k]);
        (u, v, [h(n), h(n + 1), h(n + s.w), h(n + s.w + 1)])
    }

    /// The ground at `(x, y)` (metres) in quarter units, on the cell's triangles.
    pub fn quarters(&self, x: f64, y: f64) -> f64 {
        let (u, v, [h00, h10, h01, h11]) = self.corners(x, y);
        if u >= v {
            h00 + (h10 - h00) * u + (h11 - h10) * v
        } else {
            h00 + (h11 - h01) * u + (h01 - h00) * v
        }
    }

    /// The ground at `(x, y)` in metres.
    pub fn metres(&self, x: f64, y: f64) -> f64 {
        self.quarters(x, y) / 128.0
    }

    /// The lowest and highest ground (quarter units) under a rectangle `len` by `wid` metres
    /// turned `yaw` radians about `(cx, cy)`, sampled every 2 m and at its corners.
    pub fn under(&self, cx: f64, cy: f64, len: f64, wid: f64, yaw: f64) -> (f64, f64) {
        let (s, c) = yaw.sin_cos();
        let na = (len / 2.0).ceil().max(1.0) as usize;
        let nb = (wid / 2.0).ceil().max(1.0) as usize;
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for a in 0..=na {
            for b in 0..=nb {
                let u = (a as f64 / na as f64 - 0.5) * len;
                let v = (b as f64 / nb as f64 - 0.5) * wid;
                let q = self.quarters(cx + u * c - v * s, cy + u * s + v * c);
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
        (lo, hi)
    }

    /// The highest ground a body can walk within `reach` metres of the segment from `a` to
    /// `b` (metres), on the side `side` points to and along it (`side` none: either side): the
    /// highest corner of every walkable triangle (a floor, its normal's z 0.7 or more) whose
    /// middle lies there, in units.
    pub fn walkable_high(
        &self,
        a: [f64; 2],
        b: [f64; 2],
        side: Option<[f64; 2]>,
        reach: f64,
    ) -> Option<f64> {
        let s = self.sheet;
        let bb = [
            a[0].min(b[0]) - reach,
            a[0].max(b[0]) + reach,
            a[1].min(b[1]) - reach,
            a[1].max(b[1]) + reach,
        ];
        let (i0, i1) = (
            ((bb[0] - s.x0) / s.step).floor().max(0.0) as usize,
            ((bb[1] - s.x0) / s.step).ceil().max(0.0) as usize,
        );
        let (j0, j1) = (
            ((bb[2] - s.y0) / s.step).floor().max(0.0) as usize,
            ((bb[3] - s.y0) / s.step).ceil().max(0.0) as usize,
        );
        let d = [b[0] - a[0], b[1] - a[1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
        // A triangle's rise per unit across the 4 m between two nodes, from quarter units.
        let per = 4.0 * s.step * 32.0;
        let mut best: Option<f64> = None;
        for j in j0..j1.min(s.h - 1) {
            for i in i0..i1.min(s.w - 1) {
                let n = s.idx(i, j);
                let h = |k: usize| f64::from(self.q[k]);
                let (h00, h10, h01, h11) = (h(n), h(n + 1), h(n + s.w), h(n + s.w + 1));
                for upper in [false, true] {
                    let (gx, gy, (u, v), top) = if upper {
                        (
                            (h11 - h01) / per,
                            (h01 - h00) / per,
                            (1.0 / 3.0, 2.0 / 3.0),
                            h00.max(h11).max(h01),
                        )
                    } else {
                        (
                            (h10 - h00) / per,
                            (h11 - h10) / per,
                            (2.0 / 3.0, 1.0 / 3.0),
                            h00.max(h11).max(h10),
                        )
                    };
                    if 1.0 / (1.0 + gx * gx + gy * gy).sqrt() < 0.7 {
                        continue;
                    }
                    let m = [s.x(i) + u * s.step, s.y(j) + v * s.step];
                    let q = [m[0] - a[0], m[1] - a[1]];
                    if side.is_some_and(|n| q[0] * n[0] + q[1] * n[1] < -0.5) {
                        continue;
                    }
                    let t = ((q[0] * d[0] + q[1] * d[1]) / l2).clamp(0.0, 1.0);
                    if (q[0] - d[0] * t).hypot(q[1] - d[1] * t) > reach {
                        continue;
                    }
                    let top = top / 4.0;
                    best = Some(best.map_or(top, |b: f64| b.max(top)));
                }
            }
        }
        best
    }

    /// How steep the cell under `(x, y)` is, in degrees: the steeper of its two triangles.
    pub fn steep(&self, x: f64, y: f64) -> f64 {
        let (_, _, [h00, h10, h01, h11]) = self.corners(x, y);
        let m = |v: f64| v / 128.0;
        let (h00, h10, h01, h11) = (m(h00), m(h10), m(h01), m(h11));
        let a = ((h00 - h10).powi(2) + (h10 - h11).powi(2)).sqrt() / self.sheet.step;
        let b = ((h01 - h11).powi(2) + (h00 - h01).powi(2)).sqrt() / self.sheet.step;
        a.max(b).atan().to_degrees()
    }
}

/// SplitMix64's finaliser (gm_land::noise's mix).
pub fn mix(v: u64) -> u64 {
    let mut z = v.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Four numbers in `0..1` from one hash of a seed and a cell (W5 `[scatter]`: the key is
/// `(i as u32 as u64) << 32 | (j as u32 as u64)`, each number 16 bits from the high end).
pub fn draw(seed: u64, i: i64, j: i64) -> [f64; 4] {
    let key = (u64::from(i as u32) << 32) | u64::from(j as u32);
    let h = mix(seed ^ key);
    [0, 1, 2, 3].map(|k| ((h >> (48 - 16 * k)) & 0xffff) as f64 / 65536.0)
}

/// A number in `0..1` from a seed and a count (W5 4.5's `unit`): the finaliser of
/// `seed ^ n`, its top 53 bits.
pub fn unit(seed: u64, n: u64) -> f64 {
    (mix(seed ^ n) >> 11) as f64 / (1u64 << 53) as f64
}

/// Metres to whole units as the reference rounds them (`Math.round`: halves upward).
pub fn units(m: f64) -> f64 {
    (m * 32.0 + 0.5).floor()
}

/// A number rounded as the reference's `Math.round`.
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_draws_are_the_reference_s() {
        // The reference's numbers for a few draws (finish.mjs's `draw` and derive.mjs's
        // `unit` under Node 24, WL3 log 11).
        assert_eq!(
            draw(0x5049_4e45, -10, 300),
            [
                0.39300537109375,
                0.5298309326171875,
                0.901641845703125,
                0.5590362548828125
            ]
        );
        assert_eq!(
            draw(0x4f50_454e + 3, 7, -2),
            [
                0.9082183837890625,
                0.9953460693359375,
                0.9475250244140625,
                0.5417938232421875
            ]
        );
        assert_eq!(unit(0x5735_4853, 1), 0.6910225495238842);
        assert_eq!(unit(0x5735_4853, 1364), 0.30440681049655527);
        assert_eq!(draw(1, 0, 0), draw(1, 0, 0));
        assert_ne!(draw(1, 0, 1), draw(1, 1, 0));
        // A key of a negative cell is its u32's bits.
        let key = (u64::from(-1i64 as u32) << 32) | u64::from(2u32);
        assert_eq!(key, 0xffff_ffff_0000_0002);
        assert!((0.0..1.0).contains(&unit(0x5735_4853, 1)));
        assert_eq!(units(-0.5 / 32.0), 0.0);
        assert_eq!(js_round(-2.5), -2.0);
    }
}
