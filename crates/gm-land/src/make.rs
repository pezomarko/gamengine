//! Solids from the descriptions a generator holds (docs/WORLD.md 2.2): a footprint's centre,
//! its half extents and a yaw in degrees, base and top heights, a roof's ridge. These are the
//! only place a yaw is turned into anything, once, when the solid is made, with the machine's
//! sine and cosine; what they make is whole numbers, and only those are stored and read.
//!
//! Units in, quarter units out: a solid's origin is its centre rounded to whole units, its
//! corners are rounded to quarter units from there. A box's two half axes are rounded once,
//! each, so that its four corners are an exact parallelogram (`c ± u ± v`), whatever the yaw:
//! a gable's roof planes then meet in a level ridge. A yaw is degrees counter-clockwise from
//! east (+x), as gm-core's.

use crate::solid::{Roof, Solid, SolidError};

/// A whole number of quarter units, rounded half away from zero.
fn quarters(v: f64) -> i32 {
    (v * 4.0).round() as i32
}

/// The origin of a solid centred at `centre` with its base at `base`: whole units.
fn origin(centre: [f64; 2], base: f64) -> [i32; 3] {
    [
        centre[0].round() as i32,
        centre[1].round() as i32,
        base.floor() as i32,
    ]
}

/// The corners of a box: `centre ± u ± v`, where `u` runs along the yaw for `half[0]` and `v`
/// across it for `half[1]`; counter-clockwise from the corner at `-u - v`. Side 0 (and 2) is
/// along `u`, the length; side 1 (and 3) along `v`.
fn box_corners(at: [i32; 3], centre: [f64; 2], half: [f64; 2], yaw_degrees: f64) -> Vec<[i32; 2]> {
    let (sin, cos) = yaw_degrees.to_radians().sin_cos();
    let c = [
        quarters(centre[0] - f64::from(at[0])),
        quarters(centre[1] - f64::from(at[1])),
    ];
    let u = [quarters(half[0] * cos), quarters(half[0] * sin)];
    let v = [quarters(-half[1] * sin), quarters(half[1] * cos)];
    [(-1, -1), (1, -1), (1, 1), (-1, 1)]
        .iter()
        .map(|&(a, b)| [c[0] + a * u[0] + b * v[0], c[1] + a * u[1] + b * v[1]])
        .collect()
}

/// A box at a yaw from `base` to `top` (units): a house's walls, a length of wall, a tower,
/// a kerb, a rock.
pub fn block(
    centre: [f64; 2],
    half: [f64; 2],
    yaw_degrees: f64,
    base: f64,
    top: f64,
) -> Result<Solid, SolidError> {
    let at = origin(centre, base);
    let z = f64::from(at[2]);
    let solid = Solid {
        at,
        corners: box_corners(at, centre, half, yaw_degrees),
        base: quarters(base - z),
        top: quarters(top - z),
        roof: Roof::Flat,
        clip: false,
    };
    solid.check()?;
    Ok(solid)
}

/// A house: a box at a yaw from `base` to its eaves, with a gable roof `rise` units over
/// them whose ridge runs along the box's length (`half[0]`) or across it.
pub fn house(
    centre: [f64; 2],
    half: [f64; 2],
    yaw_degrees: f64,
    base: f64,
    eaves: f64,
    ridge_along_length: bool,
    rise: f64,
) -> Result<Solid, SolidError> {
    let at = origin(centre, base);
    let z = f64::from(at[2]);
    let solid = Solid {
        at,
        corners: box_corners(at, centre, half, yaw_degrees),
        base: quarters(base - z),
        top: quarters(eaves - z),
        roof: Roof::Gable {
            eaves: if ridge_along_length { 0 } else { 1 },
            rise: quarters(rise),
        },
        clip: false,
    };
    solid.check()?;
    Ok(solid)
}

/// A pyramid on a box's footprint at a yaw, from `base` up to an apex over its centre at
/// `apex` (units): a spire.
pub fn spire(
    centre: [f64; 2],
    half: [f64; 2],
    yaw_degrees: f64,
    base: f64,
    apex: f64,
) -> Result<Solid, SolidError> {
    let at = origin(centre, base);
    let z = f64::from(at[2]);
    let corners = box_corners(at, centre, half, yaw_degrees);
    let middle = [
        (corners[0][0] + corners[2][0]) / 2,
        (corners[0][1] + corners[2][1]) / 2,
    ];
    let solid = Solid {
        at,
        corners,
        base: quarters(base - z),
        top: quarters(base - z),
        roof: Roof::Apex {
            at: middle,
            rise: quarters(apex - base),
        },
        clip: false,
    };
    solid.check()?;
    Ok(solid)
}

/// A regular polygon of `sides` corners at `radius` from its centre, the first at the yaw,
/// from `base` to `top` (units): a well's curb, a round tower's stand-in, a trunk.
pub fn prism(
    centre: [f64; 2],
    radius: f64,
    sides: usize,
    yaw_degrees: f64,
    base: f64,
    top: f64,
) -> Result<Solid, SolidError> {
    let at = origin(centre, base);
    let z = f64::from(at[2]);
    let corners = (0..sides)
        .map(|k| {
            let a = (yaw_degrees + 360.0 * k as f64 / sides as f64).to_radians();
            [
                quarters(centre[0] - f64::from(at[0]) + radius * a.cos()),
                quarters(centre[1] - f64::from(at[1]) + radius * a.sin()),
            ]
        })
        .collect();
    let solid = Solid {
        at,
        corners,
        base: quarters(base - z),
        top: quarters(top - z),
        roof: Roof::Flat,
        clip: false,
    };
    solid.check()?;
    Ok(solid)
}

/// A wall along a line of `points` (units), `half_thickness` either side of it, one solid a
/// stretch between two points, from its own base to its own top (`heights`, one a stretch).
/// Each stretch's ends are mitred: cut along the line that halves the turn at its point, so
/// that two stretches meet in one face, with nothing between them and nothing standing out
/// of the wall at the joint. (Stretches as boxes that overlap at the joints stand out of the
/// outside of a turn by up to a unit or two, and a body sliding along it there is caught:
/// docs/WORLD.md 2.2.) The ends of the line are square. Corners are rounded once, at each
/// joint, so two stretches share them exactly.
pub fn wall(
    points: &[[f64; 2]],
    half_thickness: f64,
    heights: &[(f64, f64)],
) -> Result<Vec<Solid>, SolidError> {
    let n = points.len();
    assert!(
        n >= 2 && heights.len() == n - 1,
        "a wall needs a height a stretch"
    );
    stretches(points, half_thickness, heights, false)
}

/// A wall all round a closed line of `points` (units; the last joins the first, which is not
/// given twice), `half_thickness` either side of it, one solid a stretch, every joint mitred
/// as [`wall`]'s are, the last stretch's too: a castle's curtain, an arena's ring.
pub fn ring(
    points: &[[f64; 2]],
    half_thickness: f64,
    heights: &[(f64, f64)],
) -> Result<Vec<Solid>, SolidError> {
    let n = points.len();
    assert!(
        n >= 3 && heights.len() == n,
        "a ring needs three points and a height a stretch"
    );
    stretches(points, half_thickness, heights, true)
}

/// The stretches of a wall along `points`, open (square ends) or closed (the last point
/// joined to the first).
fn stretches(
    points: &[[f64; 2]],
    half_thickness: f64,
    heights: &[(f64, f64)],
    closed: bool,
) -> Result<Vec<Solid>, SolidError> {
    let n = points.len();
    let next = |k: usize| (k + 1) % n;
    let along = |k: usize| {
        let (a, b) = (points[k], points[next(k)]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt();
        [dx / len, dy / len]
    };
    // The joint's two corners, left and right of the line, in quarter units of the frame.
    let joint = |k: usize| -> ([i64; 2], [i64; 2]) {
        let left = |d: [f64; 2]| [-d[1], d[0]];
        let offset = if !closed && k == 0 {
            left(along(0))
        } else if !closed && k == n - 1 {
            left(along(n - 2))
        } else {
            let (a, b) = (left(along((k + n - 1) % n)), left(along(k)));
            let s = 1.0 + a[0] * b[0] + a[1] * b[1];
            [(a[0] + b[0]) / s, (a[1] + b[1]) / s]
        };
        let p = points[k];
        let q = |v: f64| (v * 4.0).round() as i64;
        (
            [
                q(p[0] + half_thickness * offset[0]),
                q(p[1] + half_thickness * offset[1]),
            ],
            [
                q(p[0] - half_thickness * offset[0]),
                q(p[1] - half_thickness * offset[1]),
            ],
        )
    };
    let joints: Vec<([i64; 2], [i64; 2])> = (0..n).map(joint).collect();
    let count = if closed { n } else { n - 1 };
    (0..count)
        .map(|k| {
            let (base, top) = heights[k];
            let mid = [
                (points[k][0] + points[next(k)][0]) / 2.0,
                (points[k][1] + points[next(k)][1]) / 2.0,
            ];
            let at = origin(mid, base);
            let rel = |p: [i64; 2]| {
                [
                    (p[0] - i64::from(at[0]) * 4) as i32,
                    (p[1] - i64::from(at[1]) * 4) as i32,
                ]
            };
            let ((l0, r0), (l1, r1)) = (joints[k], joints[next(k)]);
            let z = f64::from(at[2]);
            let solid = Solid {
                at,
                corners: vec![rel(r0), rel(r1), rel(l1), rel(l0)],
                base: quarters(base - z),
                top: quarters(top - z),
                roof: Roof::Flat,
                clip: false,
            };
            solid.check()?;
            Ok(solid)
        })
        .collect()
}

/// A frame whose solids share their corners exactly: a corner is `centre + a × along + b ×
/// across` for fractions `a` and `b`, where the centre and each `a × along` and `b ×
/// across` are rounded once to quarter units, so every solid that names the same `a` or the
/// same `b` has the same numbers there. The parts of one house (an L's two, a court's four)
/// meet so, their outer faces with nothing standing out between them, as a wall's stretches
/// meet at a mitred joint; and each part is an exact parallelogram, so its gable is level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lattice {
    pub centre: [f64; 2],
    /// The frame's two axes, in units: the whole of each (a fraction of 1 spans it).
    pub along: [f64; 2],
    pub across: [f64; 2],
}

impl Lattice {
    /// A frame of a box `length` by `width` at a yaw (units, degrees): `along` runs along the
    /// yaw, `across` 90 degrees to its right (towards yaw − 90).
    pub fn new(centre: [f64; 2], length: f64, width: f64, yaw_degrees: f64) -> Lattice {
        let (sin, cos) = yaw_degrees.to_radians().sin_cos();
        Lattice {
            centre,
            along: [length * cos, length * sin],
            across: [width * sin, -width * cos],
        }
    }

    /// The corner at fractions `a` (along) and `b` (across), in quarter units of the land.
    fn corner(&self, a: f64, b: f64) -> [i64; 2] {
        let q = |v: f64| (v * 4.0).round() as i64;
        [0, 1].map(|k| q(self.centre[k]) + q(a * self.along[k]) + q(b * self.across[k]))
    }

    /// The part `a[0]..a[1]` along by `b[0]..b[1]` across, from `base` to `top` (units), with
    /// a gable `rise` units over its top whose ridge runs along or across, or flat.
    pub fn part(
        &self,
        a: [f64; 2],
        b: [f64; 2],
        base: f64,
        top: f64,
        gable: Option<(f64, Ridge)>,
    ) -> Result<Solid, SolidError> {
        let mid = [0, 1].map(|k| {
            self.centre[k]
                + (a[0] + a[1]) / 2.0 * self.along[k]
                + (b[0] + b[1]) / 2.0 * self.across[k]
        });
        let at = origin(mid, base);
        let rel = |p: [i64; 2]| {
            [
                (p[0] - i64::from(at[0]) * 4) as i32,
                (p[1] - i64::from(at[1]) * 4) as i32,
            ]
        };
        let mut corners = vec![
            rel(self.corner(a[0], b[0])),
            rel(self.corner(a[1], b[0])),
            rel(self.corner(a[1], b[1])),
            rel(self.corner(a[0], b[1])),
        ];
        // Counter-clockwise seen from above: the first side runs along, unless the frame is
        // turned the other way, when the order is turned and the first side runs across.
        let area = |c: &[[i32; 2]]| {
            (0..4)
                .map(|k| {
                    let (p, q) = (c[k], c[(k + 1) % 4]);
                    i64::from(p[0]) * i64::from(q[1]) - i64::from(q[0]) * i64::from(p[1])
                })
                .sum::<i64>()
        };
        let first_along = area(&corners) > 0;
        if !first_along {
            corners = vec![corners[0], corners[3], corners[2], corners[1]];
        }
        let z = f64::from(at[2]);
        let roof = match gable {
            None => Roof::Flat,
            Some((rise, ridge)) => Roof::Gable {
                eaves: u8::from((ridge == Ridge::Along) != first_along),
                rise: quarters(rise),
            },
        };
        let solid = Solid {
            at,
            corners,
            base: quarters(base - z),
            top: quarters(top - z),
            roof,
            clip: false,
        };
        solid.check()?;
        Ok(solid)
    }
}

/// Which way a gable's ridge runs on a lattice's part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ridge {
    Along,
    Across,
}
