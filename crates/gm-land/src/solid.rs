//! Solids (docs/WORLD.md 2.2): convex solids standing on the land. A house with its roof, a
//! length of wall, a tower, a kerb, a rock, a trunk.
//!
//! A solid is a footprint, a convex polygon of 3 to 16 corners, with walls straight up from
//! its base to its top, and a [`Roof`] over them: flat, a gable (two roof planes meeting at
//! a ridge over a footprint of four corners whose opposite sides are parallel), or an apex
//! (a pyramid). Every coordinate is a whole number of quarter units from the solid's origin,
//! a point of whole units in the land's frame. Nothing in it is an angle: a generator turns
//! a yaw into corners once, when it makes the solid (`crate::make`), and the corners are what
//! is stored. Every reader, the zone, the native client and both browser builds, makes the
//! same plane list from the same whole numbers: the faces and the bevels are found by exact
//! integer arithmetic, and each plane is rounded once to f32 and made unit with f32 `/` and
//! `sqrt`, which round alike on every machine and in WebAssembly.
//!
//! The plane list is what the collider sweeps (`crate::trace::sweep_planes`): the faces, the
//! roof's first, and the bevels that make a box of any hull swept against the solid exact
//! (Quake III's way, as the ground's prisms have them): each edge crossed with x, y and z
//! where that plane bounds the solid, and the six axes through its farthest corners.

use thiserror::Error;

use crate::tile::MAX_REACH;
use crate::trace::Plane;

/// The most corners a footprint has.
pub const MAX_CORNERS: usize = 16;
/// How far a corner may lie from the solid's origin, in quarter units, along x and along y
/// (8,192 units).
pub const MAX_OFFSET: i32 = 1 << 15;
/// How far a height may lie from the solid's origin, in quarter units (131,072 units).
pub const MAX_HEIGHT: i32 = 1 << 19;

/// What stands over a solid's walls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Roof {
    /// Level at the walls' top.
    #[default]
    Flat,
    /// Two roof planes from the eaves, sides `eaves` and `eaves + 2` of a footprint of four
    /// corners whose opposite sides are parallel and equal, up to a ridge `rise` quarter
    /// units over the walls' top, over the middle of the two other sides (the gable ends).
    Gable { eaves: u8, rise: i32 },
    /// A plane from each side of the footprint up to one apex, `rise` quarter units over the
    /// walls' top, over `at` (quarter units from the solid's origin, inside the footprint).
    Apex { at: [i32; 2], rise: i32 },
}

/// A convex solid standing on the land.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Solid {
    /// The solid's own origin in the land's frame, in whole units. The collider works in the
    /// frame it sets, after a subtraction that is exact near the solid.
    pub at: [i32; 3],
    /// The footprint's corners, counter-clockwise seen from above, in quarter units from
    /// `at`.
    pub corners: Vec<[i32; 2]>,
    /// The bottom of the solid, in quarter units over `at`.
    pub base: i32,
    /// The top of its walls, in quarter units over `at`: over the base, or at it when the
    /// roof is all there is (a roof's wedge alone, a spire).
    pub top: i32,
    pub roof: Roof,
    /// Stops bodies but not bolts nor sight lines (the point hull passes it), as a map's
    /// `clip` brush: a low fence, a bush.
    pub clip: bool,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SolidError {
    #[error("A solid has {0} corners; it needs 3 to 16.")]
    Corners(usize),
    #[error(
        "A solid's corner or apex lies {0} quarter units from its origin along an axis; at \
         most 32,768."
    )]
    Far(i64),
    #[error(
        "A solid's heights reach {0} quarter units from its origin; at most 524,288 (131,072 \
         units)."
    )]
    High(i64),
    #[error("A solid's origin lies farther than 4,194,304 units from the land's origin.")]
    Reach,
    #[error(
        "A solid's footprint must be convex, its corners counter-clockwise seen from above; \
         at corner {0} it is not."
    )]
    NotConvex(usize),
    #[error(
        "A solid's walls must rise from its base: its base is {base} and its top {top} \
         quarter units, and only a roof can stand on walls of no height."
    )]
    Walls { base: i32, top: i32 },
    #[error("A roof must rise over the walls; this one rises {0} quarter units.")]
    Rise(i32),
    #[error(
        "A gable stands on a footprint of four corners whose opposite sides are parallel and \
         equal, with its eaves on side 0, 1, 2 or 3; this one is not."
    )]
    Gable,
    #[error("A pyramid's apex must stand inside its footprint.")]
    Apex,
}

impl Solid {
    /// Whether the solid can be made: its rules, each refused with a sentence.
    pub fn check(&self) -> Result<(), SolidError> {
        let c = &self.corners;
        let n = c.len();
        if !(3..=MAX_CORNERS).contains(&n) {
            return Err(SolidError::Corners(n));
        }
        // An apex is held as the corners are: it must stand inside them, and what is checked
        // below is then within whole numbers that cannot overflow.
        let apex = match self.roof {
            Roof::Apex { at, .. } => at,
            Roof::Flat | Roof::Gable { .. } => [0, 0],
        };
        if let Some(v) = c
            .iter()
            .flat_map(|p| p.iter())
            .chain(&apex)
            .map(|&v| i64::from(v))
            .find(|v| v.abs() > i64::from(MAX_OFFSET))
        {
            return Err(SolidError::Far(v));
        }
        let rise = match self.roof {
            Roof::Flat => 0,
            Roof::Gable { rise, .. } | Roof::Apex { rise, .. } => rise,
        };
        if self.roof != Roof::Flat && rise <= 0 {
            return Err(SolidError::Rise(rise));
        }
        let high = i64::from(self.base.min(self.top))
            .abs()
            .max((i64::from(self.top) + i64::from(rise)).abs());
        if high > i64::from(MAX_HEIGHT) {
            return Err(SolidError::High(high));
        }
        if self
            .at
            .iter()
            .any(|&v| i64::from(v).abs() > MAX_REACH - i64::from(MAX_OFFSET / 4 + MAX_HEIGHT / 4))
        {
            return Err(SolidError::Reach);
        }
        if self.top < self.base || (self.top == self.base && self.roof == Roof::Flat) {
            return Err(SolidError::Walls {
                base: self.base,
                top: self.top,
            });
        }
        // Strictly convex and counter-clockwise: every corner off a side strictly inside it.
        // Whole numbers, so exact.
        for i in 0..n {
            let (a, b) = (c[i], c[(i + 1) % n]);
            for (k, p) in c.iter().enumerate() {
                if k == i || k == (i + 1) % n {
                    continue;
                }
                let cross = i64::from(b[0] - a[0]) * i64::from(p[1] - a[1])
                    - i64::from(b[1] - a[1]) * i64::from(p[0] - a[0]);
                if cross <= 0 {
                    return Err(SolidError::NotConvex((i + 1) % n));
                }
            }
        }
        match self.roof {
            Roof::Flat => {}
            Roof::Gable { eaves, .. } => {
                let parallelogram = n == 4
                    && c[0][0] + c[2][0] == c[1][0] + c[3][0]
                    && c[0][1] + c[2][1] == c[1][1] + c[3][1];
                if !parallelogram || eaves > 3 {
                    return Err(SolidError::Gable);
                }
            }
            Roof::Apex { at, .. } => {
                let inside = (0..n).all(|i| {
                    let (a, b) = (c[i], c[(i + 1) % n]);
                    i64::from(b[0] - a[0]) * i64::from(at[1] - a[1])
                        - i64::from(b[1] - a[1]) * i64::from(at[0] - a[0])
                        > 0
                });
                if !inside {
                    return Err(SolidError::Apex);
                }
            }
        }
        Ok(())
    }

    /// The bounds of the solid in the land's frame, in quarter units: the lowest and the
    /// highest x, y and z of its corners and roof.
    pub fn bounds_quarters(&self) -> ([i64; 3], [i64; 3]) {
        let at = self.at.map(|v| i64::from(v) * 4);
        let (mut lo, mut hi) = ([i64::MAX; 3], [i64::MIN; 3]);
        for p in &self.corners {
            for a in 0..2 {
                lo[a] = lo[a].min(at[a] + i64::from(p[a]));
                hi[a] = hi[a].max(at[a] + i64::from(p[a]));
            }
        }
        let rise = match self.roof {
            Roof::Flat => 0,
            Roof::Gable { rise, .. } | Roof::Apex { rise, .. } => rise,
        };
        lo[2] = at[2] + i64::from(self.base);
        hi[2] = at[2] + i64::from(self.top) + i64::from(rise);
        (lo, hi)
    }

    /// Whether the solid's footprint reaches into the square `x0..=x0 + side` by
    /// `y0..=y0 + side` (units, the land's frame), by its bounds: the rule by which a tile's
    /// file carries the solids that touch the tile.
    pub fn touches(&self, corner: [i64; 2], side: u32) -> bool {
        let (lo, hi) = self.bounds_quarters();
        let side = i64::from(side) * 4;
        (0..2).all(|a| lo[a] <= corner[a] * 4 + side && hi[a] >= corner[a] * 4)
    }

    /// The solid's planes and bounds, as the collider sweeps them; the solid must
    /// [`check`](Solid::check).
    pub(crate) fn brush(&self) -> Brush {
        let geometry = Geometry::of(self);
        let mut planes: Vec<Plane> = geometry
            .faces
            .iter()
            .chain(&geometry.bevels)
            .map(|&p| unit_plane(p))
            .collect();
        planes.shrink_to_fit();
        let (lo, hi) = geometry.bounds();
        Brush {
            origin: self.at.map(|v| v as f32),
            planes,
            lo,
            hi,
            clip: self.clip,
        }
    }
}

/// A solid as the collider sweeps it: its plane list in its own frame, and its bounds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Brush {
    /// The solid's origin in the land's frame (whole units, exact).
    pub(crate) origin: [f32; 3],
    /// `n · q < d` inside, unit `n`, `q` in the solid's frame: the roof's faces (or the
    /// top), the base, the walls, then the bevels; the order breaks ties.
    pub(crate) planes: Vec<Plane>,
    /// The lowest and highest corner of the solid in its own frame, in units (exact).
    pub(crate) lo: [f32; 3],
    pub(crate) hi: [f32; 3],
    pub(crate) clip: bool,
}

/// A plane in whole numbers: `n · v <= d` for every corner `v` in eighths of a unit.
type Exact = ([i64; 3], i64);

/// A solid's corners, faces, edges and bevels in eighths of a unit (so that the middle of a
/// gable's end, half of two corners in quarter units, is whole).
struct Geometry {
    corners: Vec<[i64; 3]>,
    faces: Vec<Exact>,
    bevels: Vec<Exact>,
}

impl Geometry {
    fn of(s: &Solid) -> Geometry {
        let c: Vec<[i64; 2]> = s
            .corners
            .iter()
            .map(|p| [2 * i64::from(p[0]), 2 * i64::from(p[1])])
            .collect();
        let n = c.len();
        let (zb, zt) = (2 * i64::from(s.base), 2 * i64::from(s.top));
        let at = |k: usize, z: i64| [c[k % n][0], c[k % n][1], z];
        let mut corners: Vec<[i64; 3]> = (0..n).map(|k| at(k, zb)).collect();
        if zt > zb {
            corners.extend((0..n).map(|k| at(k, zt)));
        }
        // Edges, each as a direction and a point on it.
        let mut edges: Vec<([i64; 3], [i64; 3])> = Vec::new();
        for k in 0..n {
            let e = sub3(at(k + 1, zb), at(k, zb));
            edges.push((e, at(k, zb)));
            if zt > zb {
                edges.push((e, at(k, zt)));
                edges.push(([0, 0, 1], at(k, zb)));
            }
        }
        let mut faces: Vec<Exact> = Vec::new();
        match s.roof {
            Roof::Flat => faces.push(([0, 0, 1], zt)),
            Roof::Gable { eaves, rise } => {
                let k = usize::from(eaves);
                let zr = zt + 2 * i64::from(rise);
                let mid = |a: usize, b: usize| {
                    let (p, q) = (c[a % n], c[b % n]);
                    [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, zr]
                };
                let (ra, rb) = (mid(k + 1, k + 2), mid(k + 3, k));
                corners.push(ra);
                corners.push(rb);
                faces.push(upward(at(k, zt), at(k + 1, zt), ra));
                faces.push(upward(at(k + 2, zt), at(k + 3, zt), rb));
                edges.push((sub3(rb, ra), ra));
                for (from, to) in [(at(k + 1, zt), ra), (at(k + 2, zt), ra)] {
                    edges.push((sub3(to, from), from));
                }
                for (from, to) in [(at(k + 3, zt), rb), (at(k, zt), rb)] {
                    edges.push((sub3(to, from), from));
                }
            }
            Roof::Apex { at: apex, rise } => {
                let top = [
                    2 * i64::from(apex[0]),
                    2 * i64::from(apex[1]),
                    zt + 2 * i64::from(rise),
                ];
                corners.push(top);
                for k in 0..n {
                    faces.push(upward(at(k, zt), at(k + 1, zt), top));
                    edges.push((sub3(top, at(k, zt)), at(k, zt)));
                }
            }
        }
        faces.push(([0, 0, -1], -zb));
        for k in 0..n {
            let e = sub3(at(k + 1, zb), at(k, zb));
            faces.push(reduce([e[1], -e[0], 0], at(k, zb)));
        }
        let mut g = Geometry {
            corners,
            faces,
            bevels: Vec::new(),
        };
        // The bevels: each edge crossed with each axis where that plane bounds the solid,
        // then each axis through the farthest corner; none that is a plane already.
        for (e, p) in edges {
            for axis in AXES {
                let n = cross3(e, axis);
                if n == [0, 0, 0] {
                    continue;
                }
                for sign in [1, -1] {
                    let (n, d) = reduce(n.map(|v| v * sign), p);
                    if !g.has(n) && g.corners.iter().all(|&v| dot3(n, v) <= d) {
                        g.bevels.push((n, d));
                    }
                }
            }
        }
        for axis in AXES {
            for sign in [1, -1] {
                let n = axis.map(|v| v * sign);
                if !g.has(n) {
                    let d = g.corners.iter().map(|&v| dot3(n, v)).max().unwrap_or(0);
                    g.bevels.push((n, d));
                }
            }
        }
        g
    }

    /// Whether a plane of this normal (reduced) is in the list already.
    fn has(&self, n: [i64; 3]) -> bool {
        self.faces.iter().chain(&self.bevels).any(|p| p.0 == n)
    }

    /// The lowest and highest corner in units: whole eighths under 2^24, so exact.
    fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let (mut lo, mut hi) = ([i64::MAX; 3], [i64::MIN; 3]);
        for v in &self.corners {
            for a in 0..3 {
                lo[a] = lo[a].min(v[a]);
                hi[a] = hi[a].max(v[a]);
            }
        }
        (lo.map(eighths), hi.map(eighths))
    }
}

const AXES: [[i64; 3]; 3] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

fn eighths(v: i64) -> f32 {
    v as f32 / 8.0
}

fn sub3(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [i64; 3], b: [i64; 3]) -> i64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    (a, b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The plane of normal `n` through `p`, its normal divided by the greatest common divisor
/// of its parts, so that equal directions are equal numbers.
fn reduce(n: [i64; 3], p: [i64; 3]) -> Exact {
    let g = gcd(gcd(n[0], n[1]), n[2]).max(1);
    let n = n.map(|v| v / g);
    (n, dot3(n, p))
}

/// The plane through `a`, `b` and `c`, facing up.
fn upward(a: [i64; 3], b: [i64; 3], c: [i64; 3]) -> Exact {
    let n = cross3(sub3(b, a), sub3(c, a));
    let n = if n[2] < 0 { n.map(|v| -v) } else { n };
    reduce(n, a)
}

/// A whole-number plane in eighths as the collider's: rounded once to f32, made unit.
fn unit_plane((n, d): Exact) -> Plane {
    let n = n.map(|v| v as f32);
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    Plane {
        n: [n[0] / len, n[1] / len, n[2] / len],
        d: d as f32 / 8.0 / len,
        closed: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(corners: &[[i32; 2]], base: i32, top: i32, roof: Roof) -> Solid {
        Solid {
            at: [0, 0, 0],
            corners: corners.to_vec(),
            base,
            top,
            roof,
            clip: false,
        }
    }

    const SQUARE: [[i32; 2]; 4] = [[-40, -40], [40, -40], [40, 40], [-40, 40]];

    #[test]
    fn an_upright_box_has_its_six_faces_and_no_bevel() {
        let b = block(&SQUARE, 0, 80, Roof::Flat).brush();
        let normals: Vec<[f32; 3]> = b.planes.iter().map(|p| p.n).collect();
        assert_eq!(
            normals,
            [
                [0.0, 0.0, 1.0],
                [0.0, 0.0, -1.0],
                [0.0, -1.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [-1.0, 0.0, 0.0]
            ]
        );
        let d: Vec<f32> = b.planes.iter().map(|p| p.d).collect();
        assert_eq!(d, [20.0, 0.0, 10.0, 10.0, 10.0, 10.0]);
        assert_eq!((b.lo, b.hi), ([-10.0, -10.0, 0.0], [10.0, 10.0, 20.0]));
    }

    #[test]
    fn a_turned_box_has_the_four_axes_through_its_corners_as_bevels() {
        // A square turned 45 degrees: corners on the axes.
        let diamond = [[0, -40], [40, 0], [0, 40], [-40, 0]];
        let b = block(&diamond, 0, 80, Roof::Flat).brush();
        assert_eq!(b.planes.len(), 6 + 4);
        // Found as the upright edges crossed with x and y, in the order of the corners.
        let axial: Vec<([f32; 3], f32)> = b.planes[6..].iter().map(|p| (p.n, p.d)).collect();
        assert_eq!(
            axial,
            [
                ([0.0, -1.0, 0.0], 10.0),
                ([1.0, 0.0, 0.0], 10.0),
                ([0.0, 1.0, 0.0], 10.0),
                ([-1.0, 0.0, 0.0], 10.0)
            ]
        );
    }

    #[test]
    fn every_plane_bounds_the_solid_and_every_corner_lies_on_or_behind_it() {
        let gable = block(
            &[[-100, -60], [100, -20], [100, 60], [-100, 20]],
            0,
            40,
            Roof::Gable { eaves: 0, rise: 24 },
        );
        let spire = block(
            &[[-30, -50], [50, -10], [20, 60], [-50, 10]],
            -8,
            -8,
            Roof::Apex {
                at: [3, 4],
                rise: 90,
            },
        );
        for s in [gable, spire] {
            s.check().unwrap();
            let g = Geometry::of(&s);
            for &(n, d) in g.faces.iter().chain(&g.bevels) {
                assert!(g.corners.iter().all(|&v| dot3(n, v) <= d), "{n:?} {d}");
                // A plane through the solid touches it: some corner is on it.
                assert!(g.corners.iter().any(|&v| dot3(n, v) == d), "{n:?} {d}");
            }
            // No direction twice.
            let all: Vec<[i64; 3]> = g.faces.iter().chain(&g.bevels).map(|p| p.0).collect();
            for (i, a) in all.iter().enumerate() {
                assert!(!all[i + 1..].contains(a), "{a:?} twice");
            }
        }
    }

    #[test]
    fn a_solid_that_breaks_a_rule_is_refused_with_a_sentence() {
        let cases = [
            (
                block(&SQUARE[..2], 0, 8, Roof::Flat),
                SolidError::Corners(2),
            ),
            (
                block(&[[0, 0], [40, 0], [40, 40], [20, 10]], 0, 8, Roof::Flat),
                SolidError::NotConvex(3),
            ),
            (
                block(&[[0, 0], [0, 40], [40, 40], [40, 0]], 0, 8, Roof::Flat),
                SolidError::NotConvex(1),
            ),
            (
                block(&[[0, 0], [20, 0], [40, 0], [20, 30]], 0, 8, Roof::Flat),
                SolidError::NotConvex(1),
            ),
            (
                block(&SQUARE, 8, 8, Roof::Flat),
                SolidError::Walls { base: 8, top: 8 },
            ),
            (
                block(
                    &[[0, 0], [40, 0], [44, 40], [0, 40]],
                    0,
                    8,
                    Roof::Gable { eaves: 0, rise: 8 },
                ),
                SolidError::Gable,
            ),
            (
                block(&SQUARE, 0, 8, Roof::Gable { eaves: 4, rise: 8 }),
                SolidError::Gable,
            ),
            (
                block(&SQUARE, 0, 8, Roof::Gable { eaves: 0, rise: 0 }),
                SolidError::Rise(0),
            ),
            (
                block(
                    &SQUARE,
                    0,
                    8,
                    Roof::Apex {
                        at: [40, 0],
                        rise: 8,
                    },
                ),
                SolidError::Apex,
            ),
            (
                block(&[[0, 0], [MAX_OFFSET + 1, 0], [0, 4]], 0, 8, Roof::Flat),
                SolidError::Far(i64::from(MAX_OFFSET) + 1),
            ),
            // An apex as far as an i32 goes: refused as a corner is, before any arithmetic
            // on it (review RW1, F2: the subtraction overflowed).
            (
                block(
                    &SQUARE,
                    0,
                    8,
                    Roof::Apex {
                        at: [0, i32::MIN],
                        rise: 8,
                    },
                ),
                SolidError::Far(i64::from(i32::MIN)),
            ),
        ];
        for (solid, want) in cases {
            let e = solid.check().unwrap_err();
            assert_eq!(e, want);
            let s = e.to_string();
            assert!(s.starts_with(char::is_uppercase) && s.ends_with('.'), "{s}");
        }
        let far = Solid {
            at: [4_194_000, 0, 0],
            ..block(&SQUARE, 0, 8, Roof::Flat)
        };
        assert_eq!(far.check(), Err(SolidError::Reach));
    }
}
