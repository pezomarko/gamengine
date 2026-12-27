//! The line helpers the valley's rules use, as the six zones' reference has them (study W8's
//! `six.mjs`, which W10's `valley.mjs` calls): a point at a length along a line (clamped to
//! the line), its direction there, the length of a line's nearest point, a uniform
//! Catmull-Rom spline through points, values carried along a line by length. f64 `+ - * /`
//! and `sqrt` only, in the reference's order, so that the generator draws the reference's
//! lines.

use anyhow::{Result, anyhow};

use super::super::geom::{P, arcs, dist};

/// The point `v` along a line whose lengths are `ss`, `v` clamped to the line (`ptAt`).
pub fn pt_at(pl: &[P], ss: &[f64], v: f64) -> P {
    let last = ss.len() - 1;
    let v = v.min(ss[last]).max(0.0);
    let (mut lo, mut hi) = (0usize, last);
    while hi - lo > 1 {
        let m = (lo + hi) >> 1;
        if ss[m] <= v {
            lo = m;
        } else {
            hi = m;
        }
    }
    let span = ss[hi] - ss[lo];
    let t = (v - ss[lo]) / if span == 0.0 { 1.0 } else { span };
    [
        pl[lo][0] + t * (pl[hi][0] - pl[lo][0]),
        pl[lo][1] + t * (pl[hi][1] - pl[lo][1]),
    ]
}

/// The line's direction at `v`: from `h` metres before it to `h` after (`tangentAt`).
pub fn tangent_at(pl: &[P], ss: &[f64], v: f64, h: f64) -> P {
    let (a, b) = (pt_at(pl, ss, v - h), pt_at(pl, ss, v + h));
    let l = dist(a, b);
    let l = if l == 0.0 { 1.0 } else { l };
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}

/// The length along a line of its point nearest `p`, ties to the first segment
/// (`nearestS`).
pub fn nearest_s(pl: &[P], ss: &[f64], p: P) -> f64 {
    let (mut bs, mut bd) = (0.0, f64::INFINITY);
    for k in 0..pl.len() - 1 {
        let (a, b) = (pl[k], pl[k + 1]);
        let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = vx * vx + vy * vy;
        let t = if l2 == 0.0 {
            0.0
        } else {
            (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l2).clamp(0.0, 1.0)
        };
        let (dx, dy) = (p[0] - a[0] - t * vx, p[1] - a[1] - t * vy);
        let d = (dx * dx + dy * dy).sqrt();
        if d < bd {
            bd = d;
            bs = ss[k] + t * l2.sqrt();
        }
    }
    bs
}

/// A uniform Catmull-Rom spline through points (open: its end points repeated), sampled about
/// every `step` metres, its last point the last given (`catmull`, world-plan.md 0).
pub fn catmull(p0: &[P], step: f64) -> Vec<P> {
    let mut pts = Vec::with_capacity(p0.len() + 2);
    pts.push(p0[0]);
    pts.extend_from_slice(p0);
    pts.push(p0[p0.len() - 1]);
    let mut out = Vec::new();
    for k in 1..pts.len() - 2 {
        let (a, b, c, d) = (pts[k - 1], pts[k], pts[k + 1], pts[k + 2]);
        let n = (dist(c, b) / step).ceil().max(1.0) as usize;
        for t in 0..n {
            let u = t as f64 / n as f64;
            let (u2, u3) = (u * u, u * u * u);
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (-a + c) * u
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * u2
                    + (-a + 3.0 * b - 3.0 * c + d) * u3)
            };
            out.push([f(a[0], b[0], c[0], d[0]), f(a[1], b[1], c[1], d[1])]);
        }
    }
    out.push(p0[p0.len() - 1]);
    out
}

/// Values given at a line's control points carried along it by length (the plan's `along`:
/// each control point the first sample after the previous one within 5 cm of it), held at
/// the first value before the first control point and the last after the last
/// (`profileFn`).
pub struct Profile {
    pub s: Vec<f64>,
    pub v: Vec<f64>,
}

impl Profile {
    pub fn new(pts: &[P], control: &[P], values: &[f64]) -> Result<Profile> {
        let mut at = Vec::with_capacity(control.len());
        let mut from = 0;
        for c in control {
            let mut k = from;
            while k < pts.len() && dist(pts[k], *c) > 0.05 {
                k += 1;
            }
            if k >= pts.len() {
                return Err(anyhow!("a control point is off its line"));
            }
            at.push(k);
            from = k;
        }
        let s = arcs(pts);
        let mut v = vec![0.0; pts.len()];
        for c in 0..at.len() - 1 {
            let (a, b) = (at[c], at[c + 1]);
            for (k, slot) in v.iter_mut().enumerate().take(b + 1).skip(a) {
                let t = if s[b] == s[a] {
                    0.0
                } else {
                    (s[k] - s[a]) / (s[b] - s[a])
                };
                *slot = values[c] + t * (values[c + 1] - values[c]);
            }
        }
        for slot in v.iter_mut().take(at[0]) {
            *slot = values[0];
        }
        let last = at[at.len() - 1];
        for slot in v.iter_mut().skip(last + 1) {
            *slot = values[values.len() - 1];
        }
        Ok(Profile { s, v })
    }

    /// The value at length `sv`.
    pub fn at(&self, sv: f64) -> f64 {
        let (s, v) = (&self.s, &self.v);
        let last = s.len() - 1;
        if sv <= s[0] {
            return v[0];
        }
        if sv >= s[last] {
            return v[last];
        }
        let (mut lo, mut hi) = (0usize, last);
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if s[m] <= sv {
                lo = m;
            } else {
                hi = m;
            }
        }
        let span = s[hi] - s[lo];
        let t = (sv - s[lo]) / if span == 0.0 { 1.0 } else { span };
        v[lo] + t * (v[hi] - v[lo])
    }
}

/// A line's points with its first again at its end (the reference's `concat([c[0]])`,
/// whether or not the line is closed already).
pub fn closed(pl: &[P]) -> Vec<P> {
    let mut r = pl.to_vec();
    r.push(pl[0]);
    r
}

/// The bounds of points: west, east, south, north (the reference's `Math.min(...xs)`).
pub fn bbox(pl: &[P]) -> [f64; 4] {
    super::super::geom::bounds(pl)
}

/// The distance of a point from a rectangle (west, east, south, north), 0 inside
/// (`rectDist`).
pub fn rect_dist(r: [f64; 4], x: f64, y: f64) -> f64 {
    let dx = (r[0] - x).max(0.0).max(x - r[1]);
    let dy = (r[2] - y).max(0.0).max(y - r[3]);
    (dx * dx + dy * dy).sqrt()
}

/// W5 2.3's template outside a formation whose edge is at `level`, `e` metres out: fill at 1
/// in 2, cut at 1 in 1.5 (`bank`).
pub fn bank(z: f64, level: f64, e: f64) -> f64 {
    z.max(level - e / 2.0).min(level + e / 1.5)
}

/// W5's pit face: a 3 m toe at 1 in 1.5, then 3 in 1 (`pitFace`).
pub fn pit_face(e: f64) -> f64 {
    if e <= 4.5 {
        e / 1.5
    } else {
        3.0 + 3.0 * (e - 4.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_s_points_and_its_spline_are_the_reference_s() {
        let pl = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let ss = arcs(&pl);
        assert_eq!(pt_at(&pl, &ss, -5.0), [0.0, 0.0]);
        assert_eq!(pt_at(&pl, &ss, 15.0), [10.0, 5.0]);
        assert_eq!(pt_at(&pl, &ss, 99.0), [10.0, 10.0]);
        assert_eq!(tangent_at(&pl, &ss, 5.0, 4.0), [1.0, 0.0]);
        assert_eq!(nearest_s(&pl, &ss, [12.0, 4.0]), 14.0);
        // A spline through two points is the straight line, sampled every step.
        let c = catmull(&[[0.0, 0.0], [12.0, 0.0]], 6.0);
        assert_eq!(c, vec![[0.0, 0.0], [6.0, 0.0], [12.0, 0.0]]);
        let p = Profile::new(&pl, &[[10.0, 0.0], [10.0, 10.0]], &[1.0, 3.0]).unwrap();
        assert_eq!(p.at(0.0), 1.0);
        assert_eq!(p.at(15.0), 2.0);
        assert_eq!(p.at(30.0), 3.0);
        assert_eq!(bank(0.0, 10.0, 4.0), 8.0);
        assert_eq!(pit_face(3.0), 2.0);
        assert_eq!(pit_face(5.5), 6.0);
        assert_eq!(rect_dist([0.0, 1.0, 0.0, 1.0], 4.0, 5.0), 5.0);
    }
}
