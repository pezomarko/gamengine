//! Water as it is drawn (WORLD.md 2.3 and 8): each body a flat surface at its level inside
//! its outline, in one paint of the land's palette, and a fall where its edge stands over
//! a lower body (a weir, the lake's mouth).
//!
//! An outline is cut into triangles once, by ears, in whole numbers (its corners are whole
//! units, so every test is the sign of a product of whole numbers: the same triangles on
//! every machine, and no ear is refused or taken by a rounding). A tile then draws the
//! part of each triangle that lies within its square, where its ground dips under the
//! body's level: water is culled with its tile, as the ground and the solids are.

use std::collections::HashMap;

use gm_land::regions::{Water, inside};

/// The paint of a body whose key has none of its own in the palette (`bo_water`), and
/// what stands in for that when the palette has neither.
const WATER_PAINT: &str = "bo_water";
const NO_WATER_PAINT: [u8; 3] = [64, 104, 132];
/// How far outside a body's edge the ground is looked at, units: an edge stands over
/// lower ground when the ground there lies under the body's level.
const BEYOND: f64 = 4.0;
/// And how far out a lower body's water is looked for, nearest first: past the ramp a
/// weir's sill makes of the bed (a cell or two of the ground).
const FEET: [f64; 5] = [BEYOND, 64.0, 128.0, 256.0, 512.0];

type P = [i64; 2];

/// Twice the signed area of `a b c`. In i128: a corner is any i32, and a product of two
/// differences of them passes an i64 (review RV1, finding 5: an outline at the ends of i32
/// panicked a debug client and was cut inside out by a release one).
fn cross(a: P, b: P, c: P) -> i128 {
    let w = |v: i64| i128::from(v);
    w(b[0] - a[0]) * w(c[1] - a[1]) - w(b[1] - a[1]) * w(c[0] - a[0])
}

/// An outline's corners, each once, turning counter-clockwise.
fn ring(outline: &[[i32; 2]]) -> Vec<P> {
    let mut v: Vec<P> = outline
        .iter()
        .map(|p| [i64::from(p[0]), i64::from(p[1])])
        .collect();
    v.dedup();
    while v.len() > 1 && v.first() == v.last() {
        v.pop();
    }
    let twice: i128 = (0..v.len())
        .map(|k| {
            let (a, b) = (v[k], v[(k + 1) % v.len()]);
            i128::from(a[0]) * i128::from(b[1]) - i128::from(b[0]) * i128::from(a[1])
        })
        .sum();
    if twice < 0 {
        v.reverse();
    }
    v
}

/// A closed outline as triangles of its own corners, each counter-clockwise: cut by ears.
/// A corner on a straight run or at the tip of a spike is dropped without a triangle. An
/// outline that crosses itself has no ear at some point: what is left of it then is cut
/// as a fan, which is wrong there and never hangs.
pub fn triangles(outline: &[[i32; 2]]) -> Vec<[[i32; 2]; 3]> {
    let v = ring(outline);
    let mut left: Vec<usize> = (0..v.len()).collect();
    let mut out: Vec<[P; 3]> = Vec::with_capacity(v.len().saturating_sub(2));
    let mut k = 0;
    let mut refused = 0;
    while left.len() > 3 {
        let m = left.len();
        k %= m;
        let (ia, ib, ic) = (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
        let (a, b, c) = (v[ia], v[ib], v[ic]);
        let turn = cross(a, b, c);
        // An ear: a corner that turns left, with no other corner in or on its triangle.
        let ear = turn > 0
            && !left.iter().any(|&j| {
                let p = v[j];
                p != a
                    && p != b
                    && p != c
                    && cross(a, b, p) >= 0
                    && cross(b, c, p) >= 0
                    && cross(c, a, p) >= 0
            });
        if ear || turn == 0 {
            if ear {
                out.push([a, b, c]);
            }
            left.remove(k);
            k = k.saturating_sub(1);
            refused = 0;
        } else {
            k += 1;
            refused += 1;
            if refused > m {
                log::warn!("a water's outline crosses itself: {m} of its corners cut as a fan");
                break;
            }
        }
    }
    for w in 1..left.len().saturating_sub(1) {
        let (a, b, c) = (v[left[0]], v[left[w]], v[left[w + 1]]);
        if cross(a, b, c) != 0 {
            out.push([a, b, c]);
        }
    }
    out.into_iter()
        .map(|t| t.map(|p| [p[0] as i32, p[1] as i32]))
        .collect()
}

/// The part of a triangle within the square from `low` to `high`: a convex polygon in the
/// triangle's own turning, empty when they do not meet. A corner made on the square's
/// edge has that edge's own number.
pub fn within(tri: [[f64; 2]; 3], low: [f64; 2], high: [f64; 2]) -> Vec<[f64; 2]> {
    let mut poly: Vec<[f64; 2]> = tri.to_vec();
    for (axis, bound, keep_above) in [
        (0, low[0], true),
        (0, high[0], false),
        (1, low[1], true),
        (1, high[1], false),
    ] {
        let kept = |p: &[f64; 2]| {
            if keep_above {
                p[axis] >= bound
            } else {
                p[axis] <= bound
            }
        };
        let mut next = Vec::with_capacity(poly.len() + 2);
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            if kept(&a) {
                next.push(a);
            }
            if kept(&a) != kept(&b) {
                let t = (bound - a[axis]) / (b[axis] - a[axis]);
                let mut p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                p[axis] = bound;
                next.push(p);
            }
        }
        poly = next;
        if poly.len() < 3 {
            return Vec::new();
        }
    }
    poly
}

/// A body as it is drawn.
pub struct Body {
    /// Its level, units.
    pub level: f32,
    pub paint: [u8; 3],
    /// What its outline reaches, whole units.
    pub low: [i32; 2],
    pub high: [i32; 2],
    pub triangles: Vec<[[i32; 2]; 3]>,
    /// How it runs, where it is running water (LOOK.md 15.9); still water has none.
    pub flow: Option<Flow>,
}

/// How a running body flows (LOOK.md 15.9): the way from where it is fed to where it leaves
/// it, unit; how fast, units a second; and its outline, to find the bank's run near a point.
pub struct Flow {
    pub way: [f32; 2],
    pub speed: f32,
    ring: Vec<[f32; 2]>,
}

/// The keys (up to the first dot) of the bodies that run: the rest stand still.
const RUNNING: [&str; 5] = ["stream", "race", "head", "river", "brook"];
/// How near another body's outline must come for it to feed or take a running body, units
/// (16 m: past the ramp a weir makes of the bed).
const FED_WITHIN: i64 = 512;

impl Body {
    /// The water's velocity at `(x, y)` (the land's frame), units a second: along the run of
    /// its bank nearest the point (a bank that runs across the way, as a weir's straight
    /// cut, is passed over), the way it flows; nothing for still water.
    pub fn flow_at(&self, x: f32, y: f32) -> [f32; 2] {
        let Some(f) = &self.flow else {
            return [0.0, 0.0];
        };
        let mut best: Option<(f32, [f32; 2])> = None;
        for k in 0..f.ring.len() {
            let (p, q) = (f.ring[k], f.ring[(k + 1) % f.ring.len()]);
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let length = dx.hypot(dy);
            if length <= 0.0 {
                continue;
            }
            let t = [dx / length, dy / length];
            let along = t[0] * f.way[0] + t[1] * f.way[1];
            if along.abs() < 0.4 {
                continue;
            }
            let u = (((x - p[0]) * dx + (y - p[1]) * dy) / (length * length)).clamp(0.0, 1.0);
            let d = (x - p[0] - u * dx).hypot(y - p[1] - u * dy);
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, t.map(|c| c * along.signum())));
            }
        }
        let t = best.map_or(f.way, |b| b.1);
        [t[0] * f.speed, t[1] * f.speed]
    }
}

/// Each body's flow (LOOK.md 15.9): a body whose key runs flows from the highest body above
/// it whose outline comes within `FED_WITHIN` to the highest below it that does, as fast as
/// its fall over that way says and its width (twice its area over its outline's length),
/// 0.3 to 1.6 m a second, faster where it is narrower than 4.5 m.
fn flows_of(waters: &[Water], bodies: &[Body], rings: &[Vec<P>]) -> Vec<Option<Flow>> {
    let m = |v: f64| v / 32.0;
    (0..waters.len())
        .map(|k| {
            let stem = waters[k].key.split('.').next().unwrap_or("");
            if !RUNNING.contains(&stem) || rings[k].len() < 3 {
                return None;
            }
            // The body that feeds it and the one that takes it: their level, and the corner
            // of its outline nearest theirs.
            let mut fed: Option<(f32, P)> = None;
            let mut takes: Option<(f32, P)> = None;
            for (j, other) in bodies.iter().enumerate() {
                let apart = (0..2).any(|a| {
                    i64::from(other.low[a]) > i64::from(bodies[k].high[a]) + FED_WITHIN
                        || i64::from(other.high[a]) < i64::from(bodies[k].low[a]) - FED_WITHIN
                });
                if j == k || apart || other.level == bodies[k].level {
                    continue;
                }
                let mut near: Option<(i64, P)> = None;
                for &p in &rings[k] {
                    for &q in &rings[j] {
                        let d = (p[0] - q[0]).abs().max((p[1] - q[1]).abs());
                        if near.is_none_or(|n| d < n.0) {
                            near = Some((d, p));
                        }
                    }
                }
                let Some((_, at)) = near.filter(|n| n.0 <= FED_WITHIN) else {
                    continue;
                };
                if other.level > bodies[k].level {
                    if fed.is_none_or(|f| other.level < f.0) {
                        fed = Some((other.level, at));
                    }
                } else if takes.is_none_or(|t| other.level > t.0) {
                    takes = Some((other.level, at));
                }
            }
            let v = &rings[k];
            let middle =
                [0, 1].map(|a| v.iter().map(|p| p[a] as f64).sum::<f64>() / v.len() as f64);
            let point = |p: Option<(f32, P)>| p.map(|p| [p.1[0] as f64, p.1[1] as f64]);
            let (from, to) = (point(fed).unwrap_or(middle), point(takes).unwrap_or(middle));
            let way = [to[0] - from[0], to[1] - from[1]];
            let length = way[0].hypot(way[1]);
            if length < 32.0 {
                return None;
            }
            let fall = takes.map_or(0.0, |t| f64::from(bodies[k].level - t.0));
            let slope = fall / length.max(128.0);
            let (mut area2, mut around) = (0.0, 0.0);
            for e in 0..v.len() {
                let (p, q) = (v[e], v[(e + 1) % v.len()]);
                area2 += (p[0] as f64) * (q[1] as f64) - (q[0] as f64) * (p[1] as f64);
                around += ((q[0] - p[0]) as f64).hypot((q[1] - p[1]) as f64);
            }
            let width = m(area2.abs() / around.max(1.0));
            let speed =
                (0.35 + 12.0 * slope).clamp(0.3, 1.6) * (4.5 / width.max(0.1)).clamp(0.7, 1.5);
            Some(Flow {
                way: [(way[0] / length) as f32, (way[1] / length) as f32],
                speed: (speed * 32.0) as f32,
                ring: v.iter().map(|p| [p[0] as f32, p[1] as f32]).collect(),
            })
        })
        .collect()
}

/// A fall: the face under a body's edge where the edge stands over a lower body's water, from
/// `a` to `b` as seen from the lower side with `a` on the left, from `top` down to `foot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub top: f32,
    pub foot: f32,
    /// How far its foot stands out from its edge, units, towards the lower water: as far
    /// as a straight sheet from the edge needs to stand clear of the ground under it (a
    /// fall down a sloping cliff hung straight down inside the rock, and only its top
    /// showed at the lip as a notch, LOOK list item 13).
    pub out: [f32; 2],
    pub paint: [u8; 3],
    /// The paint of the water it falls into.
    pub foot_paint: [u8; 3],
    /// How far round its body's outline its first corner lies, units, wrapped at
    /// `ALONG_WRAP`: the streaks down two falls side by side run on from one to the next.
    pub along: f32,
    /// The face in `rows` strips from its lip to its foot, evenly out along `out`: the
    /// water's height at the start of each and at the foot (LOOK.md 15.9). A low step's
    /// water follows the bed down (the lowest of the ground across it and a film, never
    /// rising); a fall higher than `STEP_MOST`, or one that stands upright, is one strip.
    pub rows: u8,
    pub heights: [f32; ROWS_MOST + 1],
    /// And how much of the edge's width the water holds at each strip's start, from `a`
    /// (0) towards `b` (1): where the ground across it lies under its height, about the
    /// lowest of it (a strip stood as a plate over a low bank, G23's review).
    pub sides: [[f32; 2]; ROWS_MOST + 1],
}

/// The most strips a face is drawn in, and how long one is at least, units (1.5 m).
pub const ROWS_MOST: usize = 16;
const ROW_LENGTH: f32 = 48.0;
/// A step no higher than this follows the bed, units (3 m); the water over the bed, units.
pub const STEP_MOST: f32 = 96.0;
const FILM: f32 = 6.0;
/// How many steps across a strip's start its sides are looked for in.
const ACROSS: usize = 16;

/// Where a fall's distance round its outline wraps, units: the shader's streaks repeat
/// there (its noise repeats every 256 cells of 20 units).
pub const ALONG_WRAP: f64 = 5120.0;

/// A stretch of a body's outline as the ground beside it is told of it (LOOK.md 15.9): from
/// `p` to `q`, relative to a tile's corner, the water on its left, at `level`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shore {
    pub p: [f32; 2],
    pub q: [f32; 2],
    pub level: f32,
}

/// How wet the ground beside water is (LOOK.md 15.9): wet as far as `WET_FROM` units from
/// the shore (3 m), and from `WET_UP[0]` to `WET_UP[1]` units over the water's level it
/// dries (0.125 m to 0.8 m); ground in the water or at its edge is wet in full.
pub const WET_FROM: f32 = 96.0;
pub const WET_UP: [f32; 2] = [4.0, 26.0];
/// The most a ground vertex says of it (three bits of its paint's last byte).
pub const WET_FULL: u8 = 7;

/// The shores about a tile, in bins of `BIN` units, so that a node asks only those near it.
pub struct Shores {
    shores: Vec<Shore>,
    bins: Vec<Vec<u32>>,
    across: usize,
}

const BIN: f32 = 1024.0;

impl Shores {
    /// `shores` about a tile of `side` units (relative to its corner).
    pub fn of(shores: Vec<Shore>, side: f32) -> Shores {
        let across = ((side + 2.0 * WET_FROM) / BIN).ceil() as usize;
        let mut bins = vec![Vec::new(); across * across];
        let bin = |v: f32| {
            ((v + WET_FROM) / BIN)
                .floor()
                .clamp(0.0, across as f32 - 1.0) as usize
        };
        for (k, s) in shores.iter().enumerate() {
            let lo = [0, 1].map(|a| s.p[a].min(s.q[a]) - WET_FROM);
            let hi = [0, 1].map(|a| s.p[a].max(s.q[a]) + WET_FROM);
            if hi[0] < -WET_FROM
                || hi[1] < -WET_FROM
                || lo[0] > side + WET_FROM
                || lo[1] > side + WET_FROM
            {
                continue;
            }
            for j in bin(lo[1])..=bin(hi[1]) {
                for i in bin(lo[0])..=bin(hi[0]) {
                    bins[j * across + i].push(k as u32);
                }
            }
        }
        Shores {
            shores,
            bins,
            across,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.shores.is_empty()
    }

    /// How wet the ground at `(x, y)` (relative to the tile's corner) and height `z` is, 0
    /// to `WET_FULL`: by the nearest shore within `WET_FROM`, in full on its water's side,
    /// else less as it lies farther from it and higher over its level.
    pub fn wet(&self, x: f32, y: f32, z: f32) -> u8 {
        let bin = |v: f32| ((v + WET_FROM) / BIN).floor();
        let (i, j) = (bin(x), bin(y));
        if i < 0.0 || j < 0.0 || i >= self.across as f32 || j >= self.across as f32 {
            return 0;
        }
        let mut best: Option<(f32, f32, f32)> = None;
        for &k in &self.bins[j as usize * self.across + i as usize] {
            let s = self.shores[k as usize];
            let (dx, dy) = (s.q[0] - s.p[0], s.q[1] - s.p[1]);
            let (px, py) = (x - s.p[0], y - s.p[1]);
            let length2 = dx * dx + dy * dy;
            let t = if length2 > 0.0 {
                ((px * dx + py * dy) / length2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = (px - t * dx).hypot(py - t * dy);
            if d <= WET_FROM && best.is_none_or(|b| d < b.0) {
                best = Some((d, dx * py - dy * px, s.level));
            }
        }
        let Some((d, side, level)) = best else {
            return 0;
        };
        if side > 0.0 {
            return WET_FULL;
        }
        let ease = |a: f32, b: f32, v: f32| {
            let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let share = (1.0 - ease(0.0, WET_FROM, d)) * (1.0 - ease(WET_UP[0], WET_UP[1], z - level));
        (share * f32::from(WET_FULL)).round() as u8
    }
}

/// The land's water, cut once.
pub struct Wet {
    pub bodies: Vec<Body>,
    /// The falls, by the tile their middle stands on: all of them (`of`, for a test), or
    /// none, to be found a tile at a time (`bodies_of`, `falls_in`).
    #[cfg(test)]
    pub falls: HashMap<[i32; 2], Vec<Fall>>,
    /// Each body's outline turning left about its inside, how far round it each corner
    /// lies, and its edges by the tile their middle stands on (the body, the edge).
    rings: Vec<Vec<P>>,
    lengths: Vec<Vec<f64>>,
    edges: HashMap<[i32; 2], Vec<(usize, usize)>>,
}

impl Wet {
    /// The bodies of `waters` in the paints of `palette` (a body's own, `bo_<key>` up to
    /// the key's first dot, else `bo_water`), and their falls: `ground` gives the land's
    /// height at a point where a tile that holds it is held; `side` is a tile's.
    #[cfg(test)]
    pub fn of(
        waters: &[Water],
        palette: &[(String, [u8; 3])],
        side: u32,
        ground: impl Fn(f64, f64) -> Option<f32>,
    ) -> Wet {
        let mut wet = Wet::bodies_of(waters, palette, side);
        let tiles: Vec<[i32; 2]> = wet.edges.keys().copied().collect();
        for at in tiles {
            let falls = wet.falls_in(waters, at, &ground);
            if !falls.is_empty() {
                wet.falls.insert(at, falls);
            }
        }
        wet
    }

    /// The bodies alone, cut once, and where their edges are: their falls are found a tile
    /// at a time (`falls_in`), by the ground about that tile (WORLD.md 8: the land held by
    /// the eye holds no ground far from it).
    pub fn bodies_of(waters: &[Water], palette: &[(String, [u8; 3])], side: u32) -> Wet {
        let paint_of = |key: &str| {
            let stem = key.split('.').next().unwrap_or(key);
            let named = |name: &str| palette.iter().find(|(k, _)| k == name).map(|(_, c)| *c);
            named(&format!("bo_{stem}"))
                .or_else(|| named(WATER_PAINT))
                .unwrap_or(NO_WATER_PAINT)
        };
        let mut bodies: Vec<Body> = waters
            .iter()
            .map(|w| {
                let reach = |a: usize, pick: fn(i32, i32) -> i32| {
                    w.outline.iter().map(|p| p[a]).reduce(pick).unwrap_or(0)
                };
                Body {
                    level: w.level_units(),
                    paint: paint_of(&w.key),
                    low: [reach(0, i32::min), reach(1, i32::min)],
                    high: [reach(0, i32::max), reach(1, i32::max)],
                    triangles: triangles(&w.outline),
                    flow: None,
                }
            })
            .collect();
        let rings: Vec<Vec<P>> = waters.iter().map(|w| ring(&w.outline)).collect();
        let flows = flows_of(waters, &bodies, &rings);
        for (body, flow) in bodies.iter_mut().zip(flows) {
            body.flow = flow;
        }
        let lengths = rings
            .iter()
            .map(|v| {
                let mut at = 0.0;
                (0..v.len())
                    .map(|e| {
                        let here = at;
                        let (p, q) = (v[e], v[(e + 1) % v.len()]);
                        at += ((q[0] - p[0]) as f64).hypot((q[1] - p[1]) as f64);
                        here
                    })
                    .collect()
            })
            .collect();
        let mut edges: HashMap<[i32; 2], Vec<(usize, usize)>> = HashMap::new();
        for (k, v) in rings.iter().enumerate() {
            for e in 0..v.len() {
                let (p, q) = (v[e], v[(e + 1) % v.len()]);
                let mid = [(p[0] + q[0]) as f64 * 0.5, (p[1] + q[1]) as f64 * 0.5];
                let tile = [0, 1].map(|a| (mid[a] / f64::from(side.max(1))).floor() as i32);
                edges.entry(tile).or_default().push((k, e));
            }
        }
        Wet {
            bodies,
            #[cfg(test)]
            falls: HashMap::new(),
            rings,
            lengths,
            edges,
        }
    }

    /// The shores of every body whose edges' middles stand on tile `at` or its eight
    /// neighbours, relative to the corner of `at` (a tile of `side` units).
    pub fn shores_about(&self, at: [i32; 2], side: u32) -> Vec<Shore> {
        let corner = [0, 1].map(|a| f64::from(at[a]) * f64::from(side));
        let mut out = Vec::new();
        for dj in -1..=1 {
            for di in -1..=1 {
                for &(k, e) in self
                    .edges
                    .get(&[at[0] + di, at[1] + dj])
                    .into_iter()
                    .flatten()
                {
                    let v = &self.rings[k];
                    let (p, q) = (v[e], v[(e + 1) % v.len()]);
                    let local = |p: P| {
                        [
                            (p[0] as f64 - corner[0]) as f32,
                            (p[1] as f64 - corner[1]) as f32,
                        ]
                    };
                    out.push(Shore {
                        p: local(p),
                        q: local(q),
                        level: self.bodies[k].level,
                    });
                }
            }
        }
        out
    }

    /// The falls whose edge's middle stands on tile `at`: a fall under every edge that
    /// stands over lower ground with a lower body's water beyond it, down to that body's
    /// level. `ground` is asked no further than 512 units from such a middle, within the
    /// tiles about `at`.
    pub fn falls_in(
        &self,
        waters: &[Water],
        at: [i32; 2],
        ground: impl Fn(f64, f64) -> Option<f32>,
    ) -> Vec<Fall> {
        let mut falls = Vec::new();
        for &(k, e) in self.edges.get(&at).into_iter().flatten() {
            let v = &self.rings[k];
            let level = self.bodies[k].level;
            let (p, q) = (v[e], v[(e + 1) % v.len()]);
            let (dx, dy) = ((q[0] - p[0]) as f64, (q[1] - p[1]) as f64);
            let length = dx.hypot(dy);
            if length == 0.0 {
                continue;
            }
            // The outline turns left about its inside: outside is to the right.
            let mid = [(p[0] + q[0]) as f64 * 0.5, (p[1] + q[1]) as f64 * 0.5];
            let out = |d: f64| [mid[0] + dy / length * d, mid[1] - dx / length * d];
            let over = out(BEYOND);
            if ground(over[0], over[1]).is_none_or(|g| g >= level) {
                continue;
            }
            // The water it falls into: the highest lower body that holds a point
            // beyond the edge and stands over the ground there. (The sea's outline
            // holds all the land: under a shore it is no water.)
            let bodies = &self.bodies;
            let found = FEET.iter().find_map(|&d| {
                let at = out(d);
                let bed = ground(at[0], at[1])?;
                waters
                    .iter()
                    .enumerate()
                    .filter(|&(j, other)| {
                        j != k
                            && bodies[j].level < level
                            && bodies[j].level > bed
                            && (0..2).all(|a| {
                                at[a] >= f64::from(bodies[j].low[a])
                                    && at[a] <= f64::from(bodies[j].high[a])
                            })
                            && inside(&other.outline, at[0] as f32, at[1] as f32)
                    })
                    .map(|(j, _)| (bodies[j].level, bodies[j].paint))
                    .reduce(|a, b| if b.0 > a.0 { b } else { a })
                    .map(|(foot, paint)| (d, foot, paint))
            });
            let Some((d, foot, foot_paint)) = found else {
                continue;
            };
            // The nearest of these that a straight sheet from the edge down to the foot
            // clears the ground under, a quarter, a half and three quarters down.
            let clears = |o: f64| {
                [0.25, 0.5, 0.75].iter().all(|&t| {
                    let at = out(o * t);
                    let sheet = level + (foot - level) * t as f32;
                    ground(at[0], at[1]).is_none_or(|g| g < sheet - 2.0)
                })
            };
            let o = [0.0, d * 0.5, d, d + 64.0, d + 128.0]
                .into_iter()
                .find(|&o| clears(o))
                .unwrap_or(d + 128.0);
            // A low step's water down the bed: the lowest ground across each strip's start,
            // a film over it, between the two levels and never rising.
            let mut heights = [0.0; ROWS_MOST + 1];
            let rows = if level - foot <= STEP_MOST && o > 0.0 {
                ((o as f32 / ROW_LENGTH).ceil() as usize).clamp(1, ROWS_MOST)
            } else {
                1
            };
            heights[0] = level;
            for (i, h) in heights.iter_mut().enumerate().take(rows).skip(1) {
                let s = o * i as f64 / rows as f64;
                let lowest = [0.1, 0.3, 0.5, 0.7, 0.9]
                    .iter()
                    .filter_map(|&u| {
                        let x = p[0] as f64 + dx * u + dy / length * s;
                        let y = p[1] as f64 + dy * u - dx / length * s;
                        ground(x, y)
                    })
                    .reduce(f32::min)
                    .unwrap_or(foot);
                *h = (lowest + FILM).clamp(foot, level);
            }
            for i in 1..rows {
                heights[i] = heights[i].min(heights[i - 1]);
            }
            heights[rows] = foot;
            // How much of the edge's width holds water `s` out from it, under `under`: where
            // the ground across lies under it, about the lowest of it.
            let held = |s: f64, under: f32| -> Option<[f32; 2]> {
                let g: Vec<Option<f32>> = (0..=ACROSS)
                    .map(|k| {
                        let u = k as f64 / ACROSS as f64;
                        ground(
                            p[0] as f64 + dx * u + dy / length * s,
                            p[1] as f64 + dy * u - dx / length * s,
                        )
                    })
                    .collect();
                let low = (0..=ACROSS).filter(|&k| g[k].is_some()).min_by(|&x, &y| {
                    g[x].partial_cmp(&g[y]).unwrap_or(std::cmp::Ordering::Equal)
                })?;
                let wet = |k: usize| g[k].is_some_and(|h| h < under);
                let (mut l, mut r) = (low, low);
                while l > 0 && wet(l - 1) {
                    l -= 1;
                }
                while r < ACROSS && wet(r + 1) {
                    r += 1;
                }
                let n = ACROSS as f32;
                Some([
                    ((l as f32 - 0.5) / n).max(0.0),
                    ((r as f32 + 0.5) / n).min(1.0),
                ])
            };
            let mut sides = [[0.0, 1.0]; ROWS_MOST + 1];
            if rows > 1 {
                for (i, side) in sides.iter_mut().enumerate().take(rows + 1).skip(1) {
                    let s = o * i as f64 / rows as f64;
                    let under = heights[i] + if i == rows { FILM } else { 1.0 };
                    if let Some(h) = held(s, under) {
                        *side = h;
                    }
                }
                // No strip is wider than the water at the foot, and the first starts as wide
                // as it ends: an edge that runs on over the bank beside a sill hung plates
                // down the bank, a film over its own lowest ground (TB-88's V29).
                let foot_side = sides[rows];
                for side in sides.iter_mut().take(rows) {
                    let l = side[0].max(foot_side[0]);
                    *side = [l, side[1].min(foot_side[1]).max(l)];
                }
                sides[0] = sides[1];
            } else if let Some(h) = held(o.max(d.min(64.0)), foot + FILM) {
                // One face, upright or a high fall's: as wide as the lower water it falls
                // into, top to foot (a face beside a sill stood over the bank, TB-88's V29).
                sides[0] = h;
                sides[1] = h;
            }
            falls.push(Fall {
                a: [p[0] as f32, p[1] as f32],
                b: [q[0] as f32, q[1] as f32],
                top: level,
                foot,
                out: [(dy / length * o) as f32, (-dx / length * o) as f32],
                paint: bodies[k].paint,
                foot_paint,
                along: (self.lengths[k][e] % ALONG_WRAP) as f32,
                rows: rows as u8,
                heights,
                sides,
            });
        }
        falls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area2(t: &[[i32; 2]; 3]) -> i64 {
        let p = t.map(|p| [i64::from(p[0]), i64::from(p[1])]);
        cross(p[0], p[1], p[2]) as i64
    }

    fn outline_area2(o: &[[i32; 2]]) -> i64 {
        (0..o.len())
            .map(|k| {
                let (a, b) = (o[k], o[(k + 1) % o.len()]);
                i64::from(a[0]) * i64::from(b[1]) - i64::from(b[0]) * i64::from(a[1])
            })
            .sum::<i64>()
            .abs()
    }

    #[test]
    fn an_outline_is_cut_into_triangles_of_its_own_corners_that_fill_it() {
        // A square, either way round; an L; a comb whose teeth turn in and out; a strip
        // with corners on its straight runs and a point named twice (a reach's outline).
        let square = vec![[0, 0], [8, 0], [8, 8], [0, 8]];
        let mut back = square.clone();
        back.reverse();
        let l = vec![[0, 0], [10, 0], [10, 4], [4, 4], [4, 10], [0, 10]];
        let comb = vec![
            [0, 0],
            [70, 0],
            [70, 50],
            [60, 50],
            [60, 10],
            [50, 10],
            [50, 50],
            [40, 50],
            [40, 10],
            [30, 10],
            [30, 50],
            [20, 50],
            [20, 10],
            [10, 10],
            [10, 50],
            [0, 50],
        ];
        let strip = vec![
            [0, 0],
            [100, 0],
            [200, 0],
            [300, 10],
            [300, 10],
            [300, 50],
            [200, 40],
            [100, 40],
            [0, 40],
            [0, 0],
        ];
        for outline in [&square, &back, &l, &comb, &strip] {
            let tris = triangles(outline);
            // Each turns left, has an area, and they add up to the outline's.
            assert!(tris.iter().all(|t| area2(t) > 0), "{outline:?}");
            assert_eq!(
                tris.iter().map(area2).sum::<i64>(),
                outline_area2(outline),
                "{outline:?}"
            );
            // Every corner of every triangle is a corner of the outline.
            assert!(tris.iter().flatten().all(|p| outline.contains(p)));
            // And the middle of each lies inside the outline: none bridges a bay.
            for t in &tris {
                let (x, y) = (
                    (t[0][0] + t[1][0] + t[2][0]) as f32 / 3.0,
                    (t[0][1] + t[1][1] + t[2][1]) as f32 / 3.0,
                );
                assert!(inside(outline, x, y), "{t:?} of {outline:?}");
            }
        }
        assert_eq!(triangles(&square).len(), 2);
        assert_eq!(triangles(&comb).len(), comb.len() - 2);
        // Fewer than three corners, or all on one line: nothing.
        assert!(triangles(&[[0, 0], [5, 5]]).is_empty());
        assert!(triangles(&[[0, 0], [5, 5], [9, 9]]).is_empty());
    }

    /// Review RV1, finding 5: an outline at the ends of i32 is two triangles of its own
    /// area, turned the outline's way.
    #[test]
    fn an_outline_at_the_ends_of_i32_is_cut_into_its_two_triangles() {
        let far = 2_000_000_000;
        let tris = triangles(&[[-far, -far], [far, -far], [far, far], [-far, far]]);
        let area2: i128 = tris
            .iter()
            .map(|t| {
                cross(
                    t[0].map(i64::from),
                    t[1].map(i64::from),
                    t[2].map(i64::from),
                )
            })
            .sum();
        assert_eq!(
            (tris.len(), area2),
            (2, 2 * 4_000_000_000i128 * 4_000_000_000i128),
            "{tris:?}"
        );
    }

    #[test]
    fn a_triangle_is_cut_to_a_tiles_square() {
        let area = |p: &[[f64; 2]]| {
            (0..p.len())
                .map(|k| {
                    let (a, b) = (p[k], p[(k + 1) % p.len()]);
                    a[0] * b[1] - b[0] * a[1]
                })
                .sum::<f64>()
                * 0.5
        };
        let tri = [[-50.0, -50.0], [150.0, -50.0], [50.0, 150.0]];
        // Wholly inside: itself. Wholly outside: nothing.
        assert_eq!(within(tri, [-100.0, -100.0], [200.0, 200.0]), tri.to_vec());
        assert!(within(tri, [200.0, 0.0], [300.0, 100.0]).is_empty());
        // Across four squares that meet at a point inside it: the parts add up to it, each
        // turns as it does, and the corners made on a shared edge have the edge's number.
        let mut sum = 0.0;
        for (low, high) in [
            ([-100.0, -100.0], [50.0, 50.0]),
            ([50.0, -100.0], [200.0, 50.0]),
            ([-100.0, 50.0], [50.0, 200.0]),
            ([50.0, 50.0], [200.0, 200.0]),
        ] {
            let part = within(tri, low, high);
            assert!(area(&part) > 0.0);
            assert!(
                part.iter()
                    .all(|p| (0..2).all(|a| p[a] >= low[a] && p[a] <= high[a]))
            );
            sum += area(&part);
        }
        assert!((sum - area(&tri)).abs() < 1e-9, "{sum}");
    }

    /// LOOK.md 15.9: the ground is wet in a body's water and at its edge, less as it lies
    /// farther out and higher over its level, dry past 3 m or 0.8 m.
    #[test]
    fn the_ground_beside_water_is_wet_by_its_distance_and_its_height() {
        let pond = water(
            "pond",
            100 * 4,
            &[[1000, 1000], [3000, 1000], [3000, 3000], [1000, 3000]],
        );
        let wet = Wet::bodies_of(&[pond], &[], 8192);
        let shores = wet.shores_about([0, 0], 8192);
        assert_eq!(shores.len(), 4);
        assert!(shores.iter().all(|s| s.level == 100.0));
        let s = Shores::of(shores, 8192.0);
        assert_eq!(s.wet(2000.0, 1010.0, 90.0), WET_FULL, "in the water");
        assert_eq!(s.wet(2000.0, 1000.0, 100.0), WET_FULL, "at its edge");
        let near = s.wet(2000.0, 980.0, 101.0);
        let farther = s.wet(2000.0, 940.0, 101.0);
        assert!(near > farther && farther > 0, "{near} {farther}");
        assert!(s.wet(2000.0, 980.0, 112.0) < near, "higher over the level");
        assert_eq!(s.wet(2000.0, 900.0, 101.0), 0, "past 3 m");
        assert_eq!(s.wet(2000.0, 990.0, 127.0), 0, "past 0.8 m over the level");
        assert_eq!(s.wet(6000.0, 6000.0, 0.0), 0, "far from any shore");
        assert!(Shores::of(Vec::new(), 8192.0).is_empty());
    }

    /// LOOK.md 15.9: a low step's face follows the bed down in strips, a film over the
    /// lowest ground across each, never rising, from the upper level to the lower.
    #[test]
    fn a_low_steps_face_follows_the_bed_down() {
        // A channel along x: the upper reach's bed at 79 to x = 1000, a ramp down to 15 at
        // x = 1400, the lower reach (level 16) from there; banks at 100 beside it.
        let upper = water(
            "stream.00",
            80 * 4,
            &[[0, 0], [1000, 0], [1000, 400], [0, 400]],
        );
        let lower = water(
            "stream.01",
            16 * 4,
            &[[1400, 0], [2000, 0], [2000, 400], [1400, 400]],
        );
        let ground = |x: f64, y: f64| -> Option<f32> {
            Some(if !(0.0..=400.0).contains(&y) {
                100.0
            } else if x < 1000.0 {
                79.0
            } else {
                (79.0 - (x - 1000.0) * 0.16).max(15.0) as f32
            })
        };
        let wet = Wet::of(&[upper, lower], &[], 8192, ground);
        let falls: Vec<&Fall> = wet.falls.values().flatten().collect();
        assert_eq!(falls.len(), 1, "{falls:?}");
        let f = falls[0];
        // Its foot 512 units out, in 11 strips of at most 1.5 m.
        assert_eq!((f.out, f.rows), ([512.0, 0.0], 11));
        let h = &f.heights[..=11];
        assert_eq!((h[0], h[11]), (80.0, 16.0));
        assert!(h.windows(2).all(|w| w[1] <= w[0]), "{h:?}");
        // The first strip's end: the ramp 46.5 units out (71.6) and the film.
        assert!((h[1] - 77.6).abs() < 0.2, "{h:?}");
        // The channel is the edge's width all the way down: every strip holds all of it.
        assert!(
            f.sides[..=11].iter().all(|s| *s == [0.0, 1.0]),
            "{:?}",
            f.sides
        );
        // Where the channel narrows to its middle half below the edge (its banks at 100 a
        // quarter of the way in from each side past x = 1100), the strips hold that half.
        let narrow = |x: f64, y: f64| -> Option<f32> {
            if x > 1100.0 && !(100.0..=300.0).contains(&y) {
                Some(100.0)
            } else {
                ground(x, y)
            }
        };
        let upper = water(
            "stream.00",
            80 * 4,
            &[[0, 0], [1000, 0], [1000, 400], [0, 400]],
        );
        let lower = water(
            "stream.01",
            16 * 4,
            &[[1400, 0], [2000, 0], [2000, 400], [1400, 400]],
        );
        let wet = Wet::of(&[upper, lower], &[], 8192, narrow);
        let f = *wet.falls.values().flatten().next().expect("a fall");
        let last = f.sides[usize::from(f.rows)];
        assert!(last[0] > 0.2 && last[1] < 0.8, "{:?}", f.sides);
    }

    /// TB-88: a face is never wider than the lower water it falls into. An upright weir whose
    /// edge runs on over a bank holds only the channel's width, top to foot; a low step's
    /// strips hold no more than their foot does, the first as wide as it ends.
    #[test]
    fn a_face_holds_only_the_width_of_the_water_below_it() {
        // An upper reach 400 wide over a channel of 240 (y 0 to 240) whose bed drops upright
        // at x = 1000 to 29, the lower reach (level 30) in it; the bank beside the channel
        // (y 240 to 400) lies at 60 past the edge: under the upper level, over the lower
        // water.
        let upper = water(
            "stream.00",
            80 * 4,
            &[[0, 0], [1000, 0], [1000, 400], [0, 400]],
        );
        let lower = water(
            "stream.01",
            30 * 4,
            &[[1000, 0], [2000, 0], [2000, 240], [1000, 240]],
        );
        let ground = |x: f64, y: f64| -> Option<f32> {
            Some(
                if !(0.0..=400.0).contains(&y) || !(0.0..=2000.0).contains(&x) {
                    100.0
                } else if x < 1000.0 {
                    79.0
                } else if y > 240.0 {
                    60.0
                } else {
                    29.0
                },
            )
        };
        let wet = Wet::of(&[upper, lower], &[], 8192, ground);
        let falls: Vec<&Fall> = wet.falls.values().flatten().collect();
        assert_eq!(falls.len(), 1, "{falls:?}");
        let f = falls[0];
        assert_eq!((f.rows, f.top, f.foot), (1, 80.0, 30.0));
        // Seen from downstream its first corner is the channel's side (y 0): it holds about
        // the first three fifths of the edge, the same at its lip and its foot.
        assert_eq!(f.sides[0], f.sides[1]);
        assert!(
            f.sides[1][0] == 0.0 && (0.55..0.65).contains(&f.sides[1][1]),
            "{:?}",
            f.sides
        );
        // The low step of `a_low_steps_face_follows_the_bed_down`, its channel narrowing to
        // its middle half below the edge: no strip holds more than its foot does.
        let narrow = |x: f64, y: f64| -> Option<f32> {
            let bank = !(0.0..=400.0).contains(&y) || x > 1100.0 && !(100.0..=300.0).contains(&y);
            Some(if bank {
                100.0
            } else if x < 1000.0 {
                79.0
            } else {
                (79.0 - (x - 1000.0) * 0.16).max(15.0) as f32
            })
        };
        let upper = water(
            "stream.00",
            80 * 4,
            &[[0, 0], [1000, 0], [1000, 400], [0, 400]],
        );
        let lower = water(
            "stream.01",
            16 * 4,
            &[[1400, 0], [2000, 0], [2000, 400], [1400, 400]],
        );
        let wet = Wet::of(&[upper, lower], &[], 8192, narrow);
        let f = *wet.falls.values().flatten().next().expect("a fall");
        let rows = usize::from(f.rows);
        let foot = f.sides[rows];
        assert!(rows > 1 && foot[0] > 0.2 && foot[1] < 0.8, "{:?}", f.sides);
        assert_eq!(f.sides[0], f.sides[1]);
        assert!(
            f.sides[..rows]
                .iter()
                .all(|s| s[0] >= foot[0] && s[1] <= foot[1]),
            "{:?}",
            f.sides
        );
    }

    /// LOOK.md 15.9: a running body flows along its banks towards the lower body that takes
    /// it, faster where it falls more; still water has no flow.
    #[test]
    fn a_stream_flows_along_its_banks_towards_the_lower_reach() {
        // Two reaches of a channel 4 m wide along x, the upper west of x = 1000 falling 2 m
        // to the lower; a pond beside them, apart.
        let upper = water(
            "stream.00",
            80 * 4,
            &[[0, 0], [1000, 0], [1000, 128], [0, 128]],
        );
        let lower = water(
            "stream.01",
            16 * 4,
            &[[1000, 0], [2000, 0], [2000, 128], [1000, 128]],
        );
        let pond = water(
            "pond",
            80 * 4,
            &[[0, 5000], [900, 5000], [900, 5900], [0, 5900]],
        );
        let wet = Wet::bodies_of(&[upper, lower, pond], &[], 8192);
        let v = wet.bodies[0].flow_at(500.0, 64.0);
        assert!(v[0] > 0.0 && v[1].abs() < 1e-3, "{v:?}");
        // Its way from its middle (nothing feeds it) to the lower reach, 504 units: 2 m over
        // it is held to 1.6 m a second, times 4.5 over the channel's 3.55 m width.
        let speed = v[0] / 32.0;
        assert!((1.95..2.1).contains(&speed), "{speed}");
        // The lowest reach is fed from the west and flows on east, more slowly (no fall).
        let w = wet.bodies[1].flow_at(1500.0, 64.0);
        assert!(w[0] > 0.0 && w[0] < v[0], "{w:?}");
        assert_eq!(wet.bodies[2].flow_at(450.0, 5450.0), [0.0, 0.0]);
        assert!(wet.bodies[2].flow.is_none());
    }

    fn water(key: &str, level: i32, outline: &[[i32; 2]]) -> Water {
        Water {
            key: key.into(),
            level,
            outline: outline.to_vec(),
        }
    }

    #[test]
    fn a_fall_hangs_where_a_bodys_edge_stands_over_a_lower_body() {
        // Two reaches that share the weir's line x = 1000, in a channel whose bed lies a
        // unit under each; banks 100 high beside them and at both ends, but north of the
        // upper reach, where the ground lies 20 under its water and dry; the sea's outline
        // round everything.
        let upper = water(
            "river.00",
            80 * 4,
            &[[0, 0], [1000, 0], [1000, 400], [0, 400]],
        );
        let lower = water(
            "river.01",
            30 * 4,
            &[[1000, 0], [2000, 0], [2000, 400], [1000, 400]],
        );
        let sea = water(
            "sea",
            0,
            &[[-9000, -9000], [9000, -9000], [9000, 9000], [-9000, 9000]],
        );
        let ground = |x: f64, y: f64| -> Option<f32> {
            Some(if y > 400.0 && (0.0..1000.0).contains(&x) {
                60.0
            } else if !(0.0..=400.0).contains(&y) || !(0.0..=2000.0).contains(&x) {
                100.0
            } else if x < 1000.0 {
                79.0
            } else {
                29.0
            })
        };
        let palette = vec![
            ("bo_water".to_string(), [64, 104, 132]),
            ("bo_sea".to_string(), [44, 84, 120]),
        ];
        let wet = Wet::of(&[upper, lower, sea], &palette, 8192, ground);
        assert_eq!(
            wet.bodies.iter().map(|b| b.level).collect::<Vec<_>>(),
            [80.0, 30.0, 0.0]
        );
        assert_eq!(wet.bodies[0].paint, [64, 104, 132]);
        assert_eq!(wet.bodies[2].paint, [44, 84, 120]);
        assert_eq!(
            (wet.bodies[1].low, wet.bodies[1].high),
            ([1000, 0], [2000, 400])
        );
        // One fall: under the upper reach's edge on the weir's line, down to the lower
        // reach's level, seen from downstream with its first corner on the left. None
        // along the banks (the ground stands over the water), and none where the upper
        // reach stands over its low north shore: no water lies beyond it there, though
        // the sea's outline holds the place.
        let falls: Vec<&Fall> = wet.falls.values().flatten().collect();
        assert_eq!(falls.len(), 1, "{falls:?}");
        assert_eq!(
            *falls[0],
            Fall {
                a: [1000.0, 0.0],
                b: [1000.0, 400.0],
                top: 80.0,
                foot: 30.0,
                out: [0.0, 0.0],
                paint: [64, 104, 132],
                foot_paint: [64, 104, 132],
                along: 1000.0,
                rows: 1,
                heights: {
                    let mut h = [0.0; ROWS_MOST + 1];
                    (h[0], h[1]) = (80.0, 30.0);
                    h
                },
                sides: [[0.0, 1.0]; ROWS_MOST + 1],
            }
        );
        assert!(wet.falls.contains_key(&[0, 0]));
        // Over a cliff that slopes out under the edge (a unit down for two out, to 29),
        // the sheet's foot stands out as far as it must to clear it: where the lower
        // water was found, 128 units out (it hung inside the rock, a notch at the lip).
        let cliff = |x: f64, y: f64| -> Option<f32> {
            if (1000.0..=2000.0).contains(&x) && (0.0..=400.0).contains(&y) {
                Some((80.0 - (x - 1000.0) * 0.5).max(29.0) as f32)
            } else {
                ground(x, y)
            }
        };
        let upper = water("upper", 320, &[[0, 0], [1000, 0], [1000, 400], [0, 400]]);
        let lower = water(
            "lower",
            120,
            &[[1000, 0], [2000, 0], [2000, 400], [1000, 400]],
        );
        let over = Wet::of(&[upper, lower], &palette, 8192, cliff);
        let falls: Vec<&Fall> = over.falls.values().flatten().collect();
        assert_eq!(falls.len(), 1, "{falls:?}");
        assert_eq!(falls[0].out, [128.0, 0.0]);
        // A palette without the names: the paint that stands in.
        let bare = Wet::of(
            &[water("lake", 8, &[[0, 0], [9, 0], [0, 9]])],
            &[],
            8192,
            |_, _| None,
        );
        assert_eq!(bare.bodies[0].paint, NO_WATER_PAINT);
        assert!(bare.falls.is_empty());
    }
}
