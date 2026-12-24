//! What the collider's tests share: an oracle that knows nothing of planes or bevels, the
//! ground they walk, and the test room's floor and ramp as land.
#![allow(dead_code)]

use glam::Vec3;
use gm_core::trace::Hull;
use gm_land::noise::{ONE, ValueNoise};
use gm_land::{Ground, Tile};

/// The highest the ground rises over the rectangle `x0..x1` by `y0..y1` (the land's frame),
/// in f64: each triangle of each cell that is not a hole is clipped to the rectangle and its
/// plane taken at the clipped corners. `None` where no ground is under it.
pub fn highest_under(g: &Ground, x0: f64, y0: f64, x1: f64, y1: f64) -> Option<f64> {
    let s = f64::from(g.spacing());
    let mut best: Option<f64> = None;
    for t in g.tiles() {
        let [cx, cy] = t.corner().map(|c| c as f64);
        let side = f64::from(t.side());
        let (lx0, lx1, ly0, ly1) = (x0 - cx, x1 - cx, y0 - cy, y1 - cy);
        if lx1 < 0.0 || ly1 < 0.0 || lx0 > side || ly0 > side {
            continue;
        }
        let last = f64::from(t.cells() - 1);
        let cell = |v: f64| (v / s).floor().clamp(0.0, last) as u32;
        for j in cell(ly0)..=cell(ly1) {
            for i in cell(lx0)..=cell(lx1) {
                if t.is_hole(i, j) {
                    continue;
                }
                let [h00, h10, h01, h11] = t.cell_corners(i, j).map(f64::from);
                let (ox, oy) = (f64::from(i) * s, f64::from(j) * s);
                let lower = [[ox, oy, h00], [ox + s, oy, h10], [ox + s, oy + s, h11]];
                let upper = [[ox, oy, h00], [ox + s, oy + s, h11], [ox, oy + s, h01]];
                for tri in [lower, upper] {
                    if let Some(h) = highest_on(tri, lx0, ly0, lx1, ly1) {
                        best = Some(best.map_or(h, |b: f64| b.max(h)));
                    }
                }
            }
        }
    }
    best
}

/// The highest point of a triangle over a rectangle, if they overlap.
fn highest_on(tri: [[f64; 3]; 3], x0: f64, y0: f64, x1: f64, y1: f64) -> Option<f64> {
    let mut poly: Vec<[f64; 2]> = tri.iter().map(|p| [p[0], p[1]]).collect();
    // Sutherland-Hodgman against the four sides: keep where `side(p) >= 0`.
    let sides: [(usize, f64, f64); 4] = [(0, x0, 1.0), (0, x1, -1.0), (1, y0, 1.0), (1, y1, -1.0)];
    for (axis, at, sign) in sides {
        let inside = |p: &[f64; 2]| (p[axis] - at) * sign >= 0.0;
        let mut out = Vec::new();
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            if inside(&a) {
                out.push(a);
            }
            if inside(&a) != inside(&b) {
                let t = (at - a[axis]) / (b[axis] - a[axis]);
                out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
        poly = out;
        if poly.is_empty() {
            return None;
        }
    }
    let [p, q, r] = tri;
    let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    let v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    poly.iter()
        .map(|c| p[2] - (n[0] * (c[0] - p[0]) + n[1] * (c[1] - p[1])) / n[2])
        .reduce(f64::max)
}

/// How far the box of `hull` at `p` reaches into the ground, upward (positive: it overlaps;
/// negative: the clearance under its lowest corner). The footprint is shrunk by `shrink` on
/// every side, so a box only touching a cliff's face does not count as in it.
pub fn depth(g: &Ground, hull: Hull, p: Vec3, shrink: f64) -> f64 {
    let (lo, hi) = (p + hull.mins(), p + hull.maxs());
    let (x0, y0) = (f64::from(lo.x) + shrink, f64::from(lo.y) + shrink);
    let (x1, y1) = (f64::from(hi.x) - shrink, f64::from(hi.y) - shrink);
    match highest_under(g, x0, y0, x1, y1) {
        Some(h) => h - f64::from(lo.z),
        None => f64::NEG_INFINITY,
    }
}

/// The shape of rolling ground: fractal noise of `relief` units either side of `middle`,
/// its octaves from `period` (units) down.
pub struct Hills {
    pub seed: u64,
    pub period: u32,
    pub octaves: u32,
    pub relief: i64,
    pub middle: i64,
}

/// Rolling ground of that shape on the given tiles.
pub fn rolling(tiles: &[[i32; 2]], side: u32, spacing: u32, hills: Hills) -> Ground {
    let noise = ValueNoise::new(hills.seed);
    let height = |x: i64, y: i64| {
        let n = noise.fractal(x, y, hills.period, hills.octaves);
        (n * hills.relief * 4 / ONE + hills.middle * 4) as i32
    };
    Ground::new(
        tiles
            .iter()
            .map(|&at| Tile::from_fn(at, side, spacing, height).unwrap())
            .collect(),
    )
    .unwrap()
}

/// The smallest normal z of any triangle of the ground: walkable where at least 0.7.
pub fn steepest(g: &Ground) -> f32 {
    let mut least = 1.0f32;
    for t in g.tiles() {
        for j in 0..t.cells() {
            for i in 0..t.cells() {
                for upper in [false, true] {
                    least = least.min(t.normal(i, j, upper).z);
                }
            }
        }
    }
    least
}

/// The test room's floor, ramp and platform (assets/maps/src/test_room.map) as land: z = 0
/// west of x = -32, rising 1 in 2 to z = 64 at x = 96, level beyond; the same for every y.
/// Its cells are 32 units, so the ramp's foot and top are cell lines.
pub fn test_room_as_land() -> Ground {
    let ramp = |x: i64, _y: i64| (2 * (x + 32)).clamp(0, 256) as i32;
    Ground::new(vec![
        Tile::from_fn([-1, -1], 512, 32, ramp).unwrap(),
        Tile::from_fn([0, -1], 512, 32, ramp).unwrap(),
    ])
    .unwrap()
}

pub const HULLS: [Hull; 3] = [Hull::Point, Hull::Player, Hull::Crouch];
