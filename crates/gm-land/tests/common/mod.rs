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
pub fn highest_on(tri: [[f64; 3]; 3], x0: f64, y0: f64, x1: f64, y1: f64) -> Option<f64> {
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
                let mut q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                // On the side exactly, so that a rectangle of no width (a point's) keeps it.
                q[axis] = at;
                out.push(q);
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
/// every side, so a box only touching a cliff's face does not count as in it. A point has
/// no footprint to shrink (shrunk, it was inside out and its depth minus infinity wherever
/// it was: review RW1, F8): it is judged by the ground under it alone.
pub fn depth(g: &Ground, hull: Hull, p: Vec3, shrink: f64) -> f64 {
    let (lo, hi) = (p + hull.mins(), p + hull.maxs());
    let shrink = if hull == Hull::Point {
        shrink.min(0.0)
    } else {
        shrink
    };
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

/// A solid as the oracle sees it: its footprint's corners, its base and the triangles of its
/// top in the land's frame, in f64, from its description alone (no planes).
#[derive(Clone, Debug)]
pub struct Shape {
    pub base: f64,
    pub tops: Vec<[[f64; 3]; 3]>,
    /// Bolts and sight lines pass it.
    pub clip: bool,
    /// Its bounds, for a first test.
    pub lo: [f64; 3],
    pub hi: [f64; 3],
}

pub fn shape(s: &gm_land::Solid) -> Shape {
    let at = s.at.map(f64::from);
    let q = |v: i32| f64::from(v) / 4.0;
    let corner = |k: usize, z: f64| {
        let p = s.corners[k % s.corners.len()];
        [at[0] + q(p[0]), at[1] + q(p[1]), z]
    };
    let n = s.corners.len();
    let top = at[2] + q(s.top);
    let tops = match s.roof {
        gm_land::Roof::Flat => (1..n - 1)
            .map(|k| [corner(0, top), corner(k, top), corner(k + 1, top)])
            .collect(),
        gm_land::Roof::Gable { eaves, rise } => {
            let k = usize::from(eaves);
            let ridge = top + q(rise);
            let mid = |a: usize, b: usize| {
                let (p, r) = (corner(a, ridge), corner(b, ridge));
                [(p[0] + r[0]) / 2.0, (p[1] + r[1]) / 2.0, ridge]
            };
            let (ra, rb) = (mid(k + 1, k + 2), mid(k + 3, k));
            vec![
                [corner(k, top), corner(k + 1, top), ra],
                [corner(k, top), ra, rb],
                [corner(k + 2, top), corner(k + 3, top), rb],
                [corner(k + 2, top), rb, ra],
            ]
        }
        gm_land::Roof::Apex { at: apex, rise } => {
            let tip = [at[0] + q(apex[0]), at[1] + q(apex[1]), top + q(rise)];
            (0..n)
                .map(|k| [corner(k, top), corner(k + 1, top), tip])
                .collect()
        }
    };
    let mut lo = [f64::MAX, f64::MAX, at[2] + q(s.base)];
    let mut hi = [f64::MIN; 3];
    for p in tops.iter().flatten() {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    lo[2] = at[2] + q(s.base);
    Shape {
        base: at[2] + q(s.base),
        tops,
        clip: s.clip,
        lo,
        hi,
    }
}

/// The box a hull's sweep is judged with: a point is a box of 2 × `TOUCH` a side, so that
/// "in a solid by more than `TOUCH`" means the same for it.
pub fn judged_box(hull: Hull, p: Vec3, touch: f64) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = (
        (p + hull.mins()).to_array().map(f64::from),
        (p + hull.maxs()).to_array().map(f64::from),
    );
    if hull == Hull::Point {
        for a in 0..3 {
            lo[a] -= 2.0 * touch;
            hi[a] += 2.0 * touch;
        }
    }
    (lo, hi)
}

/// How far the box of `hull` at `p`, shrunk by `shrink` on every side, reaches into the
/// solid (positive: it overlaps by that much; negative: the clearance in height), by
/// clipping its top's triangles to the box's footprint; `NEG_INFINITY` where the footprints
/// do not meet.
pub fn solid_depth(s: &Shape, hull: Hull, p: Vec3, shrink: f64) -> f64 {
    let (lo, hi) = judged_box(hull, p, 2e-3);
    let (x0, y0, x1, y1) = (
        lo[0] + shrink,
        lo[1] + shrink,
        hi[0] - shrink,
        hi[1] - shrink,
    );
    if x0 > x1 || y0 > y1 || x1 < s.lo[0] || x0 > s.hi[0] || y1 < s.lo[1] || y0 > s.hi[1] {
        return f64::NEG_INFINITY;
    }
    let Some(top) = s
        .tops
        .iter()
        .filter_map(|&t| highest_on(t, x0, y0, x1, y1))
        .reduce(f64::max)
    else {
        return f64::NEG_INFINITY;
    };
    (top - (lo[2] + shrink)).min((hi[2] - shrink) - s.base)
}

/// The deepest the box of `hull` at `p` reaches into the ground or any solid (the solids'
/// rule for the point hull kept: a clip solid does not hold it).
pub fn world_depth(g: &Ground, solids: &[Shape], hull: Hull, p: Vec3, shrink: f64) -> f64 {
    let ground = if g.tiles().is_empty() {
        f64::NEG_INFINITY
    } else {
        let (lo, hi) = judged_box(hull, p, 2e-3);
        match highest_under(
            g,
            lo[0] + shrink,
            lo[1] + shrink,
            hi[0] - shrink,
            hi[1] - shrink,
        ) {
            Some(h) => h - (lo[2] + shrink),
            None => f64::NEG_INFINITY,
        }
    };
    solids
        .iter()
        .filter(|s| !(s.clip && hull == Hull::Point))
        .map(|s| solid_depth(s, hull, p, shrink))
        .fold(ground, f64::max)
}
