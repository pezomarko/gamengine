//! Lines and outlines of the plan, in metres of the land's frame: lengths along them, the
//! nearest point of a line within a reach, and which points an outline holds. These are the
//! rules study W5's reference implementation runs (`reference/lib.mjs`), so that the
//! generator and the reference draw the same lines: f64 `+ - * /` and `sqrt` only.

/// A point in metres.
pub type P = [f64; 2];

pub fn dist(a: P, b: P) -> f64 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])).sqrt()
}

/// The length along a polyline at each of its points.
pub fn arcs(pts: &[P]) -> Vec<f64> {
    let mut s = Vec::with_capacity(pts.len());
    let mut total = 0.0;
    for (k, p) in pts.iter().enumerate() {
        if k > 0 {
            total += dist(pts[k - 1], *p);
        }
        s.push(total);
    }
    s
}

/// The point `sv` along a polyline whose lengths are `s` (clamped to its first and last
/// segment), as the reference's `at` and `onLine`.
pub fn point_at(pts: &[P], s: &[f64], sv: f64) -> P {
    let mut k = 0;
    while k + 2 < s.len() && s[k + 1] < sv {
        k += 1;
    }
    let span = s[k + 1] - s[k];
    let t = (sv - s[k]) / if span == 0.0 { 1.0 } else { span };
    [
        pts[k][0] + t * (pts[k + 1][0] - pts[k][0]),
        pts[k][1] + t * (pts[k + 1][1] - pts[k][1]),
    ]
}

/// Whether an outline holds `(x, y)`: crossings of a ray to the east, an edge counted when it
/// spans y (its upper end not), even-odd; as the reference's `inPoly`.
pub fn in_poly(poly: &[P], x: f64, y: f64) -> bool {
    let mut c = false;
    let n = poly.len();
    let mut b = n - 1;
    for a in 0..n {
        let ([x1, y1], [x2, y2]) = (poly[a], poly[b]);
        if (y1 > y) != (y2 > y) && x < x1 + (y - y1) * (x2 - x1) / (y2 - y1) {
            c = !c;
        }
        b = a;
    }
    c
}

/// Where an outline crosses the row `y`, sorted: the spans between pairs are inside it (the
/// reference's scanline fill, `rasterPoly` and `fillPoly`).
pub fn crossings(poly: &[P], y: f64) -> Vec<f64> {
    let mut xs = Vec::new();
    let n = poly.len();
    let mut b = n - 1;
    for a in 0..n {
        let ([x1, y1], [x2, y2]) = (poly[a], poly[b]);
        if (y1 > y) != (y2 > y) {
            xs.push(x1 + (y - y1) * (x2 - x1) / (y2 - y1));
        }
        b = a;
    }
    xs.sort_by(f64::total_cmp);
    xs
}

/// The bounds of an outline: west, east, south, north.
pub fn bounds(poly: &[P]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    for p in poly {
        b[0] = b[0].min(p[0]);
        b[1] = b[1].max(p[0]);
        b[2] = b[2].min(p[1]);
        b[3] = b[3].max(p[1]);
    }
    b
}

/// The nearest point of a line to a query: its distance, the length along the line there,
/// the segment and the fraction of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub line: usize,
    pub d: f64,
    pub s: f64,
    pub k: usize,
    pub t: f64,
}

/// A line put into a [`SegIndex`]: its points, their lengths along it and how far from it a
/// query finds it.
pub struct Indexed {
    pub pts: Vec<P>,
    pub s: Vec<f64>,
    pub reach: f64,
}

impl Indexed {
    pub fn new(pts: Vec<P>, reach: f64) -> Indexed {
        let s = arcs(&pts);
        Indexed { pts, s, reach }
    }
}

/// Buckets of 64 m over the lines' segments, each listing the segments within the line's
/// reach of it: the nearest segment of each line within its reach of a point, exactly (the
/// reference's `SegIndex`, which ties to the first segment of a line).
pub struct SegIndex {
    pub lines: Vec<Indexed>,
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    cells: Vec<Vec<(u32, u32)>>,
}

const CELL: f64 = 64.0;

impl SegIndex {
    pub fn new(lines: Vec<Indexed>) -> SegIndex {
        let cell = |v: f64| (v / CELL).floor() as i64;
        let (mut x0, mut x1, mut y0, mut y1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
        let mut spans = Vec::new();
        for (li, l) in lines.iter().enumerate() {
            for k in 0..l.pts.len().saturating_sub(1) {
                let (a, b) = (l.pts[k], l.pts[k + 1]);
                let r = l.reach;
                let span = [
                    cell(a[0].min(b[0]) - r),
                    cell(a[0].max(b[0]) + r),
                    cell(a[1].min(b[1]) - r),
                    cell(a[1].max(b[1]) + r),
                ];
                x0 = x0.min(span[0]);
                x1 = x1.max(span[1]);
                y0 = y0.min(span[2]);
                y1 = y1.max(span[3]);
                spans.push((li as u32, k as u32, span));
            }
        }
        if spans.is_empty() {
            return SegIndex {
                lines,
                x0: 0,
                y0: 0,
                w: 0,
                h: 0,
                cells: Vec::new(),
            };
        }
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut cells = vec![Vec::new(); (w * h) as usize];
        for (li, k, span) in spans {
            for i in span[0]..=span[1] {
                for j in span[2]..=span[3] {
                    cells[((j - y0) * w + (i - x0)) as usize].push((li, k));
                }
            }
        }
        SegIndex {
            lines,
            x0,
            y0,
            w,
            h,
            cells,
        }
    }

    /// The nearest segment of each line within its reach of `(x, y)`, in the order the lines
    /// first appear in the point's bucket.
    pub fn query(&self, x: f64, y: f64) -> Vec<Near> {
        let (i, j) = (
            (x / CELL).floor() as i64 - self.x0,
            (y / CELL).floor() as i64 - self.y0,
        );
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return Vec::new();
        }
        let mut best: Vec<Near> = Vec::new();
        for &(li, k) in &self.cells[(j * self.w + i) as usize] {
            let (li, k) = (li as usize, k as usize);
            let l = &self.lines[li];
            let (a, b) = (l.pts[k], l.pts[k + 1]);
            let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = vx * vx + vy * vy;
            let t = if l2 == 0.0 {
                0.0
            } else {
                (((x - a[0]) * vx + (y - a[1]) * vy) / l2).clamp(0.0, 1.0)
            };
            let (dx, dy) = (x - a[0] - t * vx, y - a[1] - t * vy);
            let d = (dx * dx + dy * dy).sqrt();
            if d > l.reach {
                continue;
            }
            let near = Near {
                line: li,
                d,
                k,
                t,
                s: l.s[k] + t * l2.sqrt(),
            };
            match best.iter_mut().find(|n| n.line == li) {
                Some(cur) if d < cur.d => *cur = near,
                Some(_) => {}
                None => best.push(near),
            }
        }
        best
    }

    /// The nearest of the lines within reach, ties to the first found (the reference's
    /// stable sort of `query`).
    pub fn nearest(&self, x: f64, y: f64) -> Option<Near> {
        let mut all = self.query(x, y);
        all.sort_by(|a, b| a.d.total_cmp(&b.d));
        all.first().copied()
    }

    /// The nearest point of the one line indexed, within its reach.
    pub fn one(&self, x: f64, y: f64) -> Option<Near> {
        self.query(x, y).first().copied()
    }
}

/// Values given at a line's control points carried along it by length, as the plan's
/// `along`: each control point is the first sample after the previous one within 5 cm of
/// it; between two, the value runs straight by length. `None` if a control point is off
/// its line or the line runs past its first or last control point.
pub fn along(
    pts: &[P],
    s: &[f64],
    control: &[P],
    values: &[f64],
) -> Option<(Vec<f64>, Vec<usize>)> {
    let mut at = Vec::with_capacity(control.len());
    let mut from = 0;
    for c in control {
        let mut k = from;
        while k < pts.len() && dist(pts[k], *c) > 0.05 {
            k += 1;
        }
        if k >= pts.len() {
            return None;
        }
        at.push(k);
        from = k;
    }
    if at[0] != 0 || at[at.len() - 1] != pts.len() - 1 {
        return None;
    }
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
    Some((v, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_segment_within_reach_is_found_exactly() {
        let line = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]];
        let idx = SegIndex::new(vec![Indexed::new(line.clone(), 30.0)]);
        // Brute force at points on a grid about the line.
        for i in -40..140 {
            for j in -40..140 {
                let (x, y) = (i as f64 * 0.97, j as f64 * 1.03);
                let mut best: Option<(f64, usize)> = None;
                for k in 0..2 {
                    let (a, b) = (line[k], line[k + 1]);
                    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
                    let t =
                        (((x - a[0]) * vx + (y - a[1]) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
                    let d = ((x - a[0] - t * vx).powi(2) + (y - a[1] - t * vy).powi(2)).sqrt();
                    if d <= 30.0 && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, k));
                    }
                }
                let got = idx.one(x, y).map(|n| (n.d, n.k));
                assert_eq!(got, best, "{x} {y}");
            }
        }
    }

    #[test]
    fn an_outline_s_crossings_and_its_inside_agree() {
        let poly = vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 10.0],
            [5.0, 4.0],
            [0.0, 10.0],
        ];
        for j in 0..=40 {
            let y = j as f64 * 0.25 + 0.01;
            let xs = crossings(&poly, y);
            for i in 0..=40 {
                let x = i as f64 * 0.25 + 0.003;
                let by_spans = xs.chunks(2).any(|p| p.len() == 2 && x >= p[0] && x <= p[1]);
                assert_eq!(by_spans, in_poly(&poly, x, y), "{x} {y}");
            }
        }
    }

    #[test]
    fn values_are_carried_along_a_line_by_length() {
        let pts = vec![[0.0, 0.0], [3.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let s = arcs(&pts);
        let (v, at) = along(
            &pts,
            &s,
            &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
            &[0.0, 10.0, 30.0],
        )
        .unwrap();
        assert_eq!(at, vec![0, 2, 3]);
        assert_eq!(v, vec![0.0, 3.0, 10.0, 30.0]);
        assert!(along(&pts, &s, &[[0.0, 0.0], [10.0, 0.0]], &[0.0, 1.0]).is_none());
        assert_eq!(point_at(&pts, &s, 12.0), [10.0, 2.0]);
    }
}
