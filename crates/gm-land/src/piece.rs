//! Pieces (docs/WORLD.md 2.2 and 4): small BSP maps built by today's pipeline, placed on the
//! land at a whole-unit offset, without rotation: a gatehouse, a church, a dungeon's mouth.
//!
//! A piece is traced by today's hull tracer (gm-bsp) in its own coordinates, reached from the
//! land's by subtracting its offset, exact near it, and **clipped to its inner bounds**: a
//! box in its own coordinates within which the piece is there and outside which it is not.
//! A compiled map's outside is solid (it is sealed with sky), so the sealing must stand far
//! enough outside the inner bounds that no hull's box reaching out of them touches it: 48
//! units for the standing and the crouched body (32 up, 24 down, 16 aside) and for a point.
//! The bounds are for the hull's origin, as the hull tracer's clip hulls are: where a
//! solid of the piece crosses the bounds, the bounds' face is its face there.
//!
//! The land is holed under the piece's footprint and meets its floor flush around it (its
//! generator's work): within a box's reach of the bounds the land and the piece both answer,
//! and they agree there.

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::collide::DIST_EPSILON;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};
use thiserror::Error;

use crate::tile::MAX_REACH;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PieceError {
    #[error(
        "Piece {0}'s inner bounds are empty: each of its lowest corner's coordinates must be \
         under its highest's."
    )]
    Bounds(String),
    #[error("Piece {0} lies farther than 4,194,304 units from the land's origin.")]
    Reach(String),
    #[error(
        "Piece {0} has no crouched hull: build it with `gm-tools map build`, as a zone's map \
         must be."
    )]
    Crouch(String),
}

/// A BSP map placed on the land.
#[derive(Clone, Debug)]
pub struct Piece {
    /// Its name: its files are `pieces/<name>.bsp` and `.lit` (docs/WORLD.md 14).
    pub name: String,
    pub bsp: Bsp,
    /// Where the piece's own origin is in the land's frame, in whole units.
    pub offset: [i32; 3],
    /// Its inner bounds in its own coordinates, in whole units: the lowest corner and the
    /// highest.
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
}

/// What a piece makes of a sweep.
pub(crate) enum PieceContact {
    Miss,
    StartInside,
    /// Stopped, with the trace in the land's frame (its fraction is the whole sweep's).
    Hit(Trace),
}

impl Piece {
    /// A piece, or why it cannot be placed.
    pub fn new(
        name: &str,
        bsp: Bsp,
        offset: [i32; 3],
        mins: [i32; 3],
        maxs: [i32; 3],
    ) -> Result<Piece, PieceError> {
        if (0..3).any(|a| mins[a] >= maxs[a]) {
            return Err(PieceError::Bounds(name.to_string()));
        }
        let far = |a: usize| {
            let (lo, hi) = (
                i64::from(offset[a]) + i64::from(mins[a]),
                i64::from(offset[a]) + i64::from(maxs[a]),
            );
            lo.abs() > MAX_REACH || hi.abs() > MAX_REACH
        };
        if (0..3).any(far) {
            return Err(PieceError::Reach(name.to_string()));
        }
        if !bsp.has_crouch_hull() {
            return Err(PieceError::Crouch(name.to_string()));
        }
        Ok(Piece {
            name: name.to_string(),
            bsp,
            offset,
            mins,
            maxs,
        })
    }

    fn origin(&self) -> Vec3 {
        Vec3::new(
            self.offset[0] as f32,
            self.offset[1] as f32,
            self.offset[2] as f32,
        )
    }

    /// The inner bounds in the land's frame, in units.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let at = |b: [i32; 3]| [0, 1, 2].map(|a| (self.offset[a] + b[a]) as f32);
        (at(self.mins), at(self.maxs))
    }

    /// Whether a point of the piece's own coordinates is within its inner bounds, their faces
    /// included.
    fn holds(&self, q: Vec3) -> bool {
        (0..3).all(|a| q[a] >= self.mins[a] as f32 && q[a] <= self.maxs[a] as f32)
    }

    /// Whether the box of `hull` at `p` (the land's frame) is in the piece.
    pub(crate) fn contains(&self, hull: Hull, p: Vec3) -> bool {
        let q = p - self.origin();
        self.holds(q) && self.bsp.point_contents(hull, q) == Contents::Solid
    }

    /// What the piece holds at `p` for `hull`, when `p` is within its bounds.
    pub(crate) fn contents(&self, hull: Hull, p: Vec3) -> Option<Contents> {
        let q = p - self.origin();
        self.holds(q).then(|| self.bsp.point_contents(hull, q))
    }

    /// Whether a sweep's bounds, a hull's reach and a unit wider, can meet the piece's.
    pub(crate) fn near(&self, lo: [f32; 2], hi: [f32; 2]) -> bool {
        let (b0, b1) = self.bounds();
        lo[0] <= b1[0] && hi[0] >= b0[0] && lo[1] <= b1[1] && hi[1] >= b0[1]
    }

    /// The sweep against the piece, clipped to its bounds. Where the sweep starts within the
    /// bounds the hull tracer answers for it, as far as it stays within them; where it enters
    /// them from outside, the hull tracer answers from where it enters, and if the piece is
    /// solid there the bounds' face stops it.
    pub(crate) fn sweep(&self, hull: Hull, start: Vec3, end: Vec3) -> PieceContact {
        let o = self.origin();
        let (q1, q2) = (start - o, end - o);
        let Some((t0, t1)) = self.clip(q1, q2) else {
            return PieceContact::Miss;
        };
        // Whether the hull tracer's stop lies within the bounds: where the sweep crosses the
        // plane it names, before it leaves them. A sweep that is within them for no length
        // (it starts on their face and goes outward, or passes through one point of their
        // edge) nears no plane within them, so nothing of the piece stops it.
        let within = |t: &Trace, from: Vec3, to: Vec3| {
            let (d1, d2) = (
                t.plane_normal.dot(from) - t.plane_dist,
                t.plane_normal.dot(to) - t.plane_dist,
            );
            d1 - d2 > 0.0 && d1 / (d1 - d2) <= 1.0
        };
        if t0 <= 0.0 {
            if self.bsp.point_contents(hull, q1) == Contents::Solid {
                return PieceContact::StartInside;
            }
            let t = self.bsp.trace(hull, q1, q2);
            if t.start_solid {
                return PieceContact::StartInside;
            }
            let leave = q1 + (q2 - q1) * t1;
            if !t.hit() || (t1 < 1.0 && !within(&t, q1, leave)) {
                return PieceContact::Miss;
            }
            return PieceContact::Hit(self.to_land(t));
        }
        let enter = q1 + (q2 - q1) * t0;
        if self.bsp.point_contents(hull, enter) == Contents::Solid {
            return PieceContact::Hit(self.bounds_face(q1, q2, t0));
        }
        let t = self.bsp.trace(hull, enter, q2);
        if t.start_solid {
            return PieceContact::Hit(self.bounds_face(q1, q2, t0));
        }
        let leave = q1 + (q2 - q1) * t1;
        if !t.hit() || (t1 < 1.0 && !within(&t, enter, leave)) {
            return PieceContact::Miss;
        }
        let whole = Trace {
            fraction: t0 + (1.0 - t0) * t.fraction,
            ..t
        };
        PieceContact::Hit(self.to_land(whole))
    }

    /// Where the sweep from `q1` to `q2` (its own coordinates) is within the bounds: the
    /// first and the last of its parameter there, or `None` if it never is.
    fn clip(&self, q1: Vec3, q2: Vec3) -> Option<(f32, f32)> {
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for a in 0..3 {
            let (lo, hi) = (self.mins[a] as f32, self.maxs[a] as f32);
            let (p, d) = (q1[a], q2[a] - q1[a]);
            if d == 0.0 {
                if p < lo || p > hi {
                    return None;
                }
                continue;
            }
            let (mut a0, mut a1) = ((lo - p) / d, (hi - p) / d);
            if a0 > a1 {
                (a0, a1) = (a1, a0);
            }
            t0 = t0.max(a0);
            t1 = t1.min(a1);
            if t0 > t1 {
                return None;
            }
        }
        Some((t0, t1))
    }

    /// A sweep entering the bounds at `t0` where the piece is solid: stopped by the bounds'
    /// face it enters by, `DIST_EPSILON` in front of it along the sweep, as the hull tracer
    /// stops a sweep.
    fn bounds_face(&self, q1: Vec3, q2: Vec3, t0: f32) -> Trace {
        // The face it enters by: the axis whose slab it enters last.
        let mut best = (f32::MIN, Vec3::ZERO, 0.0f32);
        for a in 0..3 {
            let (lo, hi) = (self.mins[a] as f32, self.maxs[a] as f32);
            let d = q2[a] - q1[a];
            if d == 0.0 {
                continue;
            }
            let (t, n, dist) = if d > 0.0 {
                ((lo - q1[a]) / d, -1.0, -lo)
            } else {
                ((hi - q1[a]) / d, 1.0, hi)
            };
            if t > best.0 {
                let mut normal = Vec3::ZERO;
                normal[a] = n;
                best = (t, normal, dist);
            }
        }
        let (_, normal, dist) = best;
        let (d1, d2) = (normal.dot(q1) - dist, normal.dot(q2) - dist);
        let fraction = ((d1 - DIST_EPSILON) / (d1 - d2)).clamp(0.0, t0.max(0.0));
        let t = Trace {
            fraction,
            end: q1 + (q2 - q1) * fraction,
            plane_normal: normal,
            plane_dist: dist,
            start_solid: false,
            all_solid: false,
            contents: Contents::Empty,
        };
        self.to_land(t)
    }

    /// A trace of the piece's own coordinates in the land's frame.
    fn to_land(&self, t: Trace) -> Trace {
        let o = self.origin();
        Trace {
            end: t.end + o,
            plane_dist: t.plane_dist + t.plane_normal.dot(o),
            ..t
        }
    }
}
