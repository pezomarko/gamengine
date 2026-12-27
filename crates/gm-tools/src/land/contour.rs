//! A body of water's outline as its level's contour on the ground as built (the architect's
//! rule of 2026-12-25, docs/WORLD.md 16): the part of each triangle of the land's 4 m cells
//! that lies under the level, clipped to the body's own stretch (between the cross lines at
//! its weirs), joined over the triangles it is made of; what is left of their edges is the
//! outline. Two triangles that share an edge cut it in the same points (every cut is made
//! from the edge's two ends taken in one order), so the edges inside the water cancel
//! exactly and the outline is where the level meets the ground, or a cross line.

use std::collections::HashMap;

use super::geom::P;
use super::ground::Sheet;

/// An edge of an outline: from, to (metres).
type Edge = ([f64; 2], [f64; 2]);

/// A corner of a clipped triangle: its place and the ground's height there (metres).
#[derive(Clone, Copy, Debug, PartialEq)]
struct V {
    x: f64,
    y: f64,
    z: f64,
}

/// A half-plane a body's water is clipped to: the points where `(p - at) . n <= 0`.
#[derive(Clone, Copy, Debug)]
pub struct Half {
    pub at: P,
    pub n: P,
}

impl Half {
    /// The half-plane before the cross line through `at`, square to `along` (the points
    /// upstream of it, `along` pointing downstream).
    pub fn before(at: P, along: P) -> Half {
        Half { at, n: along }
    }

    /// The half-plane after it.
    pub fn after(at: P, along: P) -> Half {
        Half {
            at,
            n: [-along[0], -along[1]],
        }
    }

    fn f(&self, v: &V) -> f64 {
        (v.x - self.at[0]) * self.n[0] + (v.y - self.at[1]) * self.n[1]
    }
}

/// The point where an edge crosses a boundary, from the edge's two ends taken in one order
/// (so that the two triangles that share the edge cut it in the same point).
fn cut(p: V, fp: f64, q: V, fq: f64) -> V {
    let ((a, fa), (b, fb)) = if (p.x, p.y) <= (q.x, q.y) {
        ((p, fp), (q, fq))
    } else {
        ((q, fq), (p, fp))
    };
    let t = fa / (fa - fb);
    V {
        x: a.x + t * (b.x - a.x),
        y: a.y + t * (b.y - a.y),
        z: a.z + t * (b.z - a.z),
    }
}

/// A polygon clipped to the side where `f <= 0` (Sutherland and Hodgman).
fn clip(poly: &[V], f: impl Fn(&V) -> f64) -> Vec<V> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for k in 0..poly.len() {
        let (p, q) = (poly[k], poly[(k + 1) % poly.len()]);
        let (fp, fq) = (f(&p), f(&q));
        if fp <= 0.0 {
            out.push(p);
        }
        if (fp <= 0.0) != (fq <= 0.0) {
            out.push(cut(p, fp, q, fq));
        }
    }
    out.dedup();
    if out.len() > 1 && out[0] == out[out.len() - 1] {
        out.pop();
    }
    out
}

/// A triangle of the land's cells: the cell's column and row, and whether it is the upper
/// one (north-west of the cell's south-west to north-east diagonal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tri {
    pub i: usize,
    pub j: usize,
    pub upper: bool,
}

impl Tri {
    /// Its three corners, counter-clockwise.
    pub fn corners(&self, sheet: &Sheet) -> [(P, usize); 3] {
        let at = |a: usize, b: usize| {
            (
                [sheet.x(self.i + a), sheet.y(self.j + b)],
                sheet.idx(self.i + a, self.j + b),
            )
        };
        if self.upper {
            [at(0, 0), at(1, 1), at(0, 1)]
        } else {
            [at(0, 0), at(1, 0), at(1, 1)]
        }
    }

    /// Its middle.
    pub fn middle(&self, sheet: &Sheet) -> P {
        let c = self.corners(sheet);
        [
            (c[0].0[0] + c[1].0[0] + c[2].0[0]) / 3.0,
            (c[0].0[1] + c[1].0[1] + c[2].0[1]) / 3.0,
        ]
    }
}

/// The outlines (counter-clockwise, metres) of the water at `level` (metres) over the
/// triangles of the cells in `cells` (first and last column, first and last row) that
/// `keep` gives, each clipped to the half-planes it names: the ground's heights are `q`, in
/// quarter units. Islands (the ground over the level inside the water) are left out: the
/// ground stands over the water there.
pub fn outlines(
    sheet: &Sheet,
    q: &[i32],
    level: f64,
    cells: [usize; 4],
    keep: impl Fn(&Tri) -> Option<Vec<Half>>,
) -> Vec<Vec<P>> {
    let mut edges: HashMap<[u64; 4], Edge> = HashMap::new();
    let key = |a: &V, b: &V| [a.x.to_bits(), a.y.to_bits(), b.x.to_bits(), b.y.to_bits()];
    for j in cells[2]..=cells[3].min(sheet.h - 2) {
        for i in cells[0]..=cells[1].min(sheet.w - 2) {
            for upper in [false, true] {
                let t = Tri { i, j, upper };
                let c = t.corners(sheet);
                let z = |k: usize| f64::from(q[c[k].1]) / 128.0;
                if (0..3).all(|k| z(k) >= level) {
                    continue;
                }
                let Some(halves) = keep(&t) else {
                    continue;
                };
                let mut poly: Vec<V> = (0..3)
                    .map(|k| V {
                        x: c[k].0[0],
                        y: c[k].0[1],
                        z: z(k),
                    })
                    .collect();
                for h in &halves {
                    poly = clip(&poly, |v| h.f(v));
                    if poly.len() < 3 {
                        break;
                    }
                }
                if poly.len() < 3 {
                    continue;
                }
                poly = clip(&poly, |v| v.z - level);
                if poly.len() < 3 {
                    continue;
                }
                for k in 0..poly.len() {
                    let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                    if (a.x, a.y) == (b.x, b.y) {
                        continue;
                    }
                    if edges.remove(&key(&b, &a)).is_none() {
                        edges.insert(key(&a, &b), ([a.x, a.y], [b.x, b.y]));
                    }
                }
            }
        }
    }
    // Chain what is left into loops.
    let mut from: HashMap<[u64; 2], Vec<Edge>> = HashMap::new();
    let mut all: Vec<_> = edges.into_values().collect();
    all.sort_by(|a, b| {
        (a.0[0], a.0[1], a.1[0], a.1[1])
            .partial_cmp(&(b.0[0], b.0[1], b.1[0], b.1[1]))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for e in &all {
        from.entry([e.0[0].to_bits(), e.0[1].to_bits()])
            .or_default()
            .push(*e);
    }
    let mut loops = Vec::new();
    for e in &all {
        let k = [e.0[0].to_bits(), e.0[1].to_bits()];
        let Some(list) = from.get_mut(&k) else {
            continue;
        };
        let Some(pos) = list.iter().position(|x| x == e) else {
            continue;
        };
        list.remove(pos);
        let mut ring = vec![e.0];
        let mut at = e.1;
        let start = e.0;
        let mut guard = 0;
        while at != start && guard < 1_000_000 {
            guard += 1;
            ring.push(at);
            let k = [at[0].to_bits(), at[1].to_bits()];
            let Some(next) = from
                .get_mut(&k)
                .and_then(|l| (!l.is_empty()).then(|| l.remove(0)))
            else {
                break;
            };
            at = next.1;
        }
        if at == start && ring.len() >= 3 && area(&ring) > 0.0 {
            loops.push(ring);
        }
    }
    loops
}

/// A ring's signed area (counter-clockwise positive).
pub fn area(ring: &[P]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(n: usize) -> Sheet {
        Sheet {
            x0: 0.0,
            y0: 0.0,
            w: n,
            h: n,
            step: 4.0,
            tile: 4.0 * (n - 1) as f64,
            columns: [0, 0],
            rows: [0, 0],
        }
    }

    #[test]
    fn a_bowl_s_water_is_one_ring_on_its_level_s_contour() {
        // A bowl of 9 by 9 nodes, its bottom at 0 and rising 1 m a node from its middle: the
        // water at 2.5 m is one ring, every corner of it at 2.5 m on the ground, inside the
        // nodes 2.5 from the middle.
        let s = sheet(9);
        let mut q = vec![0; 81];
        for j in 0..9 {
            for i in 0..9 {
                let d = (i as i32 - 4).abs().max((j as i32 - 4).abs());
                q[j * 9 + i] = d * 128;
            }
        }
        let rings = outlines(&s, &q, 2.5, [0, 7, 0, 7], |_| Some(Vec::new()));
        assert_eq!(rings.len(), 1);
        for p in &rings[0] {
            let d = ((p[0] / 4.0 - 4.0).abs()).max((p[1] / 4.0 - 4.0).abs());
            assert!((d - 2.5).abs() < 1e-9, "{p:?}");
        }
        // Cut by a line through the middle: two halves that meet on it, the same points.
        let east = outlines(&s, &q, 2.5, [0, 7, 0, 7], |_| {
            Some(vec![Half::after([16.0, 16.0], [1.0, 0.0])])
        });
        let west = outlines(&s, &q, 2.5, [0, 7, 0, 7], |_| {
            Some(vec![Half::before([16.0, 16.0], [1.0, 0.0])])
        });
        assert_eq!((east.len(), west.len()), (1, 1));
        let on = |r: &Vec<P>| r.iter().filter(|p| p[0] == 16.0).count();
        assert_eq!(on(&east[0]), on(&west[0]));
        assert!((area(&east[0]) + area(&west[0]) - area(&rings[0])).abs() < 1e-6);
    }
}
