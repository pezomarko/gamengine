//! The land's collider (docs/WORLD.md 4): [`CollisionWorld`] answered by a [`Ground`], to the
//! contract of the hull tracer (gm-bsp/src/trace.rs).
//!
//! Each cell is two prisms: one of its triangles and everything under it. A hull is swept as
//! its box against each prism made convex with bevels (Quake III's way, with our epsilon):
//! the prism's faces, the box's axes, and each sloped edge crossed with the x and the y axis
//! where that plane bounds the prism, each pushed out by the box's reach along its normal. The
//! box overlaps the prism exactly when its origin is behind every one of them, so a box swept
//! over a ridge or into a fold meets the ground where it touches it and nowhere else.
//!
//! As the hull tracer: a sweep is stopped only by a plane it crosses into the ground (a start
//! or an end exactly on the ground's face is open, as on a floor of a map); the first plane
//! crossed is the one reported, and the end is put where it lies `DIST_EPSILON` in front of
//! that plane, along the sweep; if that end is in the ground after all, it backs up a tenth
//! of the sweep at a time. A start in the ground gives `start_solid`, `fraction` 1 and the
//! requested end (`all_solid` when that end is in the ground too), as the hull tracer gives
//! them. A side two prisms share is the ground's, so nothing passes between them, even along
//! a cell's line; a side facing a hole or the end of the land is open, as a face.
//!
//! The arithmetic is f32 `+ - * /` and `sqrt`, in the cell's own coordinates reached from the
//! frame by subtractions that are exact near the cell; whole numbers only pick cells.
//! Ties between prisms go to the first in the land's rows from the south, then its columns
//! from the west, the lower triangle first; within a prism, to the first plane of its list.
//!
//! The solids standing on the land (crate::solid) are swept by the same rule against their
//! own plane lists ([`sweep_planes`]), and the world (crate::world) ends a sweep that met
//! any of them by [`stopped`], as the ground's own sweeps end.

use glam::Vec3;
use gm_core::collide::DIST_EPSILON;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};

use crate::ground::Ground;
use crate::tile::Tile;

/// How much farther than the swept box the cells are looked for, against rounding.
pub(crate) const PAD: f32 = 1.0;
/// How much under the box's bottom a cell's highest corner may be and the cell still be
/// looked at, against rounding: more than an f32's step at 130,000 units up, less than
/// `DIST_EPSILON`, so a body at rest over level ground looks at nothing under it.
const Z_PAD: f32 = 1.0 / 64.0;
/// The most pieces a sweep is looked at in: a sweep farther than this many cells looks at
/// wider pieces.
const MAX_PIECES: i32 = 1 << 16;
/// The most sloped or level planes a prism has: its top, the cap and two edge bevels; and
/// five upright ones, its three sides and two axes.
const MAX_SLOPED: usize = 4;

/// `n · q < d` is inside, or `<=` when `closed`; `n` is not unit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Plane {
    pub(crate) n: [f32; 3],
    pub(crate) d: f32,
    pub(crate) closed: bool,
}

impl Plane {
    /// Whether a point this far in front of the (pushed-out) plane is outside it.
    fn out(&self, d: f32) -> bool {
        if self.closed { d > 0.0 } else { d >= 0.0 }
    }
}

pub(crate) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The planes of one prism in its cell's coordinates: the cell's south-west corner at the
/// origin, heights over that corner's. In the list's order, which breaks ties: the sloped
/// ones (the top first, then the cap and the edge bevels), then the upright ones (the sides
/// and the axes).
struct Prism {
    sloped: [Plane; MAX_SLOPED],
    sloped_len: usize,
    upright: [Plane; 5],
    upper: bool,
    s: f32,
}

impl Prism {
    fn new(top: [f32; 3], upright: [Plane; 5], upper: bool, s: f32) -> Prism {
        let mut sloped = [Plane::default(); MAX_SLOPED];
        sloped[0] = Plane {
            n: top,
            d: 0.0,
            closed: false,
        };
        Prism {
            sloped,
            sloped_len: 1,
            upright,
            upper,
            s,
        }
    }

    fn slope(&mut self, n: [f32; 3], d: f32) {
        self.sloped[self.sloped_len] = Plane {
            n,
            d,
            closed: false,
        };
        self.sloped_len += 1;
    }

    /// The lower triangle, south and east of the diagonal: corners (0, 0, 0), (s, 0, b),
    /// (s, s, c). `open` says which of its south and east sides face no ground.
    fn lower(s: f32, b: f32, c: f32, open: [bool; 2]) -> Prism {
        let side = |n, d, closed| Plane { n, d, closed };
        let mut p = Prism::new(
            [-b, b - c, s],
            [
                side([0.0, -1.0, 0.0], 0.0, !open[0]),
                side([1.0, 0.0, 0.0], s, !open[1]),
                side([-1.0, 1.0, 0.0], 0.0, true),
                side([-1.0, 0.0, 0.0], 0.0, true),
                side([0.0, 1.0, 0.0], s, true),
            ],
            false,
            s,
        );
        // The cap over the highest corner, unless the top is level and so is the cap.
        if b != 0.0 || c != 0.0 {
            p.slope([0.0, 0.0, 1.0], 0.0f32.max(b).max(c));
        }
        // The sloped edges against x and y, where the plane bounds the prism and is not
        // its top or its cap.
        if c < b && b != 0.0 {
            p.slope([-b, 0.0, s], 0.0); // south edge, along y
        }
        if b > 0.0 && b != c {
            p.slope([0.0, b - c, s], s * b); // east edge, along x
        }
        if b < 0.0 && c != 0.0 {
            p.slope([0.0, -c, s], 0.0); // diagonal, along x
        }
        if b < c && c != 0.0 {
            p.slope([-c, 0.0, s], 0.0); // diagonal, along y
        }
        p
    }

    /// The upper triangle, north and west of the diagonal: corners (0, 0, 0), (s, s, c),
    /// (0, s, e). `open` says which of its west and north sides face no ground.
    fn upper(s: f32, c: f32, e: f32, open: [bool; 2]) -> Prism {
        let side = |n, d, closed| Plane { n, d, closed };
        let mut p = Prism::new(
            [e - c, -e, s],
            [
                side([-1.0, 0.0, 0.0], 0.0, !open[0]),
                side([0.0, 1.0, 0.0], s, !open[1]),
                side([1.0, -1.0, 0.0], 0.0, true),
                side([1.0, 0.0, 0.0], s, true),
                side([0.0, -1.0, 0.0], 0.0, true),
            ],
            true,
            s,
        );
        if c != 0.0 || e != 0.0 {
            p.slope([0.0, 0.0, 1.0], 0.0f32.max(c).max(e));
        }
        if e < c && c != 0.0 {
            p.slope([0.0, -c, s], 0.0); // diagonal, along x
        }
        if e < 0.0 && c != 0.0 {
            p.slope([-c, 0.0, s], 0.0); // diagonal, along y
        }
        if e > 0.0 && e != c {
            p.slope([e - c, 0.0, s], s * e); // north edge, along y
        }
        if c < e && e != 0.0 {
            p.slope([0.0, -e, s], 0.0); // west edge, along x
        }
        p
    }

    /// Every plane, in the list's order.
    fn planes(&self) -> impl Iterator<Item = &Plane> {
        self.sloped[..self.sloped_len].iter().chain(&self.upright)
    }
}

/// The hull's box, as far as it reaches along a direction.
#[derive(Clone, Copy)]
pub(crate) struct Reach {
    pub(crate) mins: [f32; 3],
    pub(crate) maxs: [f32; 3],
    /// [`Reach::along`] the upright normals: -x, +x, -y, +y, (-1, 1) and (1, -1).
    upright: [f32; 6],
}

impl Reach {
    pub(crate) fn of(hull: Hull) -> Reach {
        let (mins, maxs) = (hull.mins().to_array(), hull.maxs().to_array());
        Reach {
            mins,
            maxs,
            upright: [
                maxs[0],
                -mins[0],
                maxs[1],
                -mins[1],
                maxs[0] - mins[1],
                maxs[1] - mins[0],
            ],
        }
    }

    /// How far a plane moves out so the box's origin crosses it when the box touches it.
    pub(crate) fn along(&self, n: [f32; 3]) -> f32 {
        let k = |a: usize| (-n[a] * self.mins[a]).max(-n[a] * self.maxs[a]);
        k(0) + k(1) + k(2)
    }
}

/// What one prism makes of a sweep.
pub(crate) enum Contact {
    Miss,
    /// The start is in the prism.
    Inside,
    /// The sweep enters the prism at `t` through `plane` (pushed out), `d1` and `d2` in front
    /// of it at the start and the end.
    Enter {
        t: f32,
        plane: Plane,
        d1: f32,
        d2: f32,
    },
}

/// Where the sweep is against one plane: the plane's distance pushed out, and how far the
/// start and the end are in front of it.
fn place(p: &Plane, reach: &Reach, q1: [f32; 3], q2: [f32; 3]) -> [f32; 3] {
    let d = p.d + reach.along(p.n);
    [d, dot(p.n, q1) - d, dot(p.n, q2) - d]
}

/// [`place`] for each of a prism's upright planes, in their order: their normals are the
/// axes and the diagonals, so it takes no product (the same numbers, as a test checks).
fn upright_places(upper: bool, s: f32, r: &Reach, q1: [f32; 3], q2: [f32; 3]) -> [[f32; 3]; 5] {
    let [nx, px, ny, py, lower_diagonal, upper_diagonal] = r.upright;
    let at = |d: f32, f: fn([f32; 3]) -> f32| [d, f(q1) - d, f(q2) - d];
    if upper {
        [
            at(nx, |q| -q[0]),
            at(s + py, |q| q[1]),
            at(upper_diagonal, |q| q[0] - q[1]),
            at(s + px, |q| q[0]),
            at(ny, |q| -q[1]),
        ]
    } else {
        [
            at(ny, |q| -q[1]),
            at(s + px, |q| q[0]),
            at(lower_diagonal, |q| q[1] - q[0]),
            at(nx, |q| -q[0]),
            at(s + py, |q| q[1]),
        ]
    }
}

fn sweep_prism(prism: &Prism, reach: &Reach, q1: [f32; 3], q2: [f32; 3]) -> Contact {
    // Out of any plane all along is a miss, whichever: the upright ones are asked first, as
    // they cost least and a prism beside the box is missed by them.
    let upright = upright_places(prism.upper, prism.s, reach, q1, q2);
    for (p, at) in prism.upright.iter().zip(&upright) {
        if p.out(at[1]) && p.out(at[2]) {
            return Contact::Miss;
        }
    }
    let mut sloped = [[0.0f32; 3]; MAX_SLOPED];
    for (at, p) in sloped.iter_mut().zip(&prism.sloped[..prism.sloped_len]) {
        *at = place(p, reach, q1, q2);
        if p.out(at[1]) && p.out(at[2]) {
            return Contact::Miss;
        }
    }
    // Then, in the list's order, the plane crossed into last is the one the sweep enters by.
    let (mut enter, mut leave) = (-1.0f32, 1.0f32);
    let mut first = None;
    let places = sloped[..prism.sloped_len].iter().chain(&upright);
    for (p, &[d, d1, d2]) in prism.planes().zip(places) {
        if p.out(d1) {
            let t = d1 / (d1 - d2);
            if t > enter {
                enter = t;
                first = Some((Plane { d, ..*p }, d1, d2));
            }
        } else if p.out(d2) {
            leave = leave.min(d1 / (d1 - d2));
        }
    }
    match first {
        None => Contact::Inside,
        Some((plane, d1, d2)) if enter < leave => Contact::Enter {
            t: enter,
            plane,
            d1,
            d2,
        },
        Some(_) => Contact::Miss,
    }
}

/// What a convex solid's plane list makes of a sweep from `q1` to `q2` (its own frame): the
/// hull tracer's rule, as the ground's prisms keep it, with every plane open as a brush's
/// faces are (a start or an end exactly on a face is outside). The planes are faces and
/// bevels, each pushed out here by the hull's reach; a plane both ends are in front of is a
/// miss, the plane crossed into last is the one the sweep enters by, ties to the first in the
/// list. So a sweep may end anywhere in front of a face, nearer than `DIST_EPSILON`: far from
/// the origin a body sliding along a face that is not along an axis can be held there (the
/// rounding of its next position takes it into the face; docs/WORLD.md 4 and 13).
pub(crate) fn sweep_planes(planes: &[Plane], reach: &Reach, q1: [f32; 3], q2: [f32; 3]) -> Contact {
    let (mut enter, mut leave) = (-1.0f32, 1.0f32);
    let mut first = None;
    for p in planes {
        let d = p.d + reach.along(p.n);
        let (d1, d2) = (dot(p.n, q1) - d, dot(p.n, q2) - d);
        if d1 >= 0.0 && d2 >= 0.0 {
            return Contact::Miss;
        }
        if d1 >= 0.0 {
            let t = d1 / (d1 - d2);
            if t > enter {
                enter = t;
                first = Some((Plane { d, ..*p }, d1, d2));
            }
        } else if d2 >= 0.0 {
            leave = leave.min(d1 / (d1 - d2));
        }
    }
    match first {
        None => Contact::Inside,
        Some((plane, d1, d2)) if enter < leave => Contact::Enter {
            t: enter,
            plane,
            d1,
            d2,
        },
        Some(_) => Contact::Miss,
    }
}

/// Whether the hull's box at `q` (the solid's frame) is in a convex solid's plane list.
pub(crate) fn inside_planes(planes: &[Plane], reach: &Reach, q: [f32; 3]) -> bool {
    planes
        .iter()
        .all(|p| dot(p.n, q) - (p.d + reach.along(p.n)) < 0.0)
}

fn contains(prism: &Prism, reach: &Reach, q: [f32; 3]) -> bool {
    let upright = upright_places(prism.upper, prism.s, reach, q, q);
    prism
        .upright
        .iter()
        .zip(&upright)
        .all(|(p, at)| !p.out(at[1]))
        && prism.sloped[..prism.sloped_len]
            .iter()
            .all(|p| !p.out(place(p, reach, q, q)[1]))
}

/// A cell a sweep may touch: its tile, its place and its corners' heights.
#[derive(Clone, Copy)]
struct Cell {
    tile: usize,
    i: u32,
    j: u32,
    /// The cell's south-west corner in the tile's coordinates, with its height.
    origin: [f32; 3],
    /// South-east, north-east and north-west heights over the south-west one.
    b: f32,
    c: f32,
    e: f32,
}

impl Cell {
    /// The top of one of its prisms, as the first plane of [`Cell::prism`]'s list.
    fn top(&self, s: f32, upper: bool) -> Plane {
        let n = if upper {
            [self.e - self.c, -self.e, s]
        } else {
            [-self.b, self.b - self.c, s]
        };
        Plane {
            n,
            d: 0.0,
            closed: false,
        }
    }

    /// The level plane over one of its prisms' highest corner: its cap, or its top if level.
    fn cap(&self, upper: bool) -> Plane {
        let high = if upper {
            0.0f32.max(self.c).max(self.e)
        } else {
            0.0f32.max(self.b).max(self.c)
        };
        Plane {
            n: [0.0, 0.0, 1.0],
            d: high,
            closed: false,
        }
    }

    /// One of its prisms whole; `open` says which of its south, east, north and west sides
    /// face a hole or no tile.
    fn prism(&self, s: f32, upper: bool, open: [bool; 4]) -> Prism {
        let [south, east, north, west] = open;
        if upper {
            Prism::upper(s, self.c, self.e, [west, north])
        } else {
            Prism::lower(s, self.b, self.c, [south, east])
        }
    }

    /// Its place in the land's order: rows from the south, columns from the west, the
    /// lower triangle first.
    fn key(&self, tile: &Tile, upper: bool) -> (i64, i64, bool) {
        let n = i64::from(tile.cells());
        let [column, row] = tile.at();
        (
            i64::from(row) * n + i64::from(self.j),
            i64::from(column) * n + i64::from(self.i),
            upper,
        )
    }
}

/// The first prism a sweep enters.
pub(crate) struct First {
    t: f32,
    key: (i64, i64, bool),
    plane: Plane,
    d1: f32,
    d2: f32,
    tile: usize,
    /// The cell's south-west corner in the land's frame.
    origin: [f32; 3],
}

pub(crate) enum Found {
    Nothing,
    StartInside,
    Hit(First),
}

/// Where a sweep first enters something solid of the land (the ground, a solid), as the end
/// of a sweep is made from it ([`stopped`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hit {
    /// Its place in the world's order, which breaks a tie of `t`: the ground first, then
    /// the solids in their order, then the pieces.
    pub(crate) rank: u64,
    /// The plane entered by, pushed out by the hull's reach, in the frame of `origin`.
    pub(crate) plane: Plane,
    /// How far in front of `plane` the start and the end are.
    pub(crate) d1: f32,
    pub(crate) d2: f32,
    /// Where the plane's own frame is, in the land's frame.
    pub(crate) origin: [f32; 3],
    /// A whole-unit point near the sweep in which its end is computed: a tile's corner, a
    /// solid's origin.
    pub(crate) frame: [f32; 3],
}

impl Hit {
    /// The fraction of the sweep where it stops: `DIST_EPSILON` in front of the plane, along
    /// the sweep, as [`stopped`] puts it (before any backing up).
    pub(crate) fn fraction(&self) -> f32 {
        self.fraction_with(dot(self.plane.n, self.plane.n).sqrt())
    }

    /// [`Hit::fraction`] for the plane's normal of length `len`: the same bits.
    fn fraction_with(&self, len: f32) -> f32 {
        let (t1, t2) = (self.d1 / len, self.d2 / len);
        ((t1 - DIST_EPSILON) / (t1 - t2)).clamp(0.0, 1.0)
    }
}

impl Ground {
    /// The ground's first hit as the world orders hits: first of all at a tie.
    pub(crate) fn hit_of(&self, first: &First) -> Hit {
        Hit {
            rank: 0,
            plane: first.plane,
            d1: first.d1,
            d2: first.d2,
            origin: first.origin,
            frame: corner_of(&self.tiles()[first.tile]),
        }
    }
}

/// One sweep: the hull's reach, the cells' spacing, where it starts and where it ends.
struct Sweep<'a> {
    reach: &'a Reach,
    s: f32,
    start: Vec3,
    end: Vec3,
}

impl Ground {
    /// Every cell, outside a hole, that the box can touch in `lo..hi` (x and y, in the frame)
    /// with its bottom, `z_low` at its lowest, under the cell's highest corner. Inlined, as
    /// the sweep that calls it is: a call each costs a third of a short sweep (measured).
    #[inline(always)]
    fn cells_near(&self, lo: [f32; 2], hi: [f32; 2], z_low: f32, mut visit: impl FnMut(&Cell)) {
        let s = self.spacing() as f32;
        // Products, not quotients: these only pick tiles and cells, a unit wider than needed.
        let (per_tile, per_cell) = (1.0 / self.side() as f32, 1.0 / s);
        let tiles = |a: f32, b: f32| (floor(a * per_tile), floor(b * per_tile));
        let (mut cx0, mut cx1) = tiles(lo[0], hi[0]);
        let (mut cy0, mut cy1) = tiles(lo[1], hi[1]);
        // A box across more tiles than a piece of a sweep reaches goes far, or to a place
        // that is not finite (`floor` saturates: 2^32 columns): it is looked for only in the
        // columns and rows the land has, so that it returns. (Asked only then: the lookup of
        // the land's extent on every sweep cost a short one 2 ns of its 29, measured.)
        if cx1.wrapping_sub(cx0) as u32 > 2 || cy1.wrapping_sub(cy0) as u32 > 2 {
            let (low, high) = self.extent();
            (cx0, cx1) = (cx0.max(low[0]), cx1.min(high[0]));
            (cy0, cy1) = (cy0.max(low[1]), cy1.min(high[1]));
        }
        for row in cy0..=cy1 {
            for column in cx0..=cx1 {
                let Some(k) = self.index([column, row]) else {
                    continue;
                };
                let tile = &self.tiles()[k];
                let [x0, y0] = tile.corner().map(|c| c as f32);
                let n = tile.cells();
                let last = (n - 1) as i32;
                let range = |a: f32, b: f32| {
                    let cell = |v: f32| floor(v * per_cell).clamp(0, last) as u32;
                    (cell(a), cell(b))
                };
                let (i0, i1) = range(lo[0] - x0, hi[0] - x0);
                let (j0, j1) = range(lo[1] - y0, hi[1] - y0);
                // A cell's highest corner against the box's bottom, in quarter units: whole
                // numbers under 2^24, exact as the heights are (a rise is in the tile's
                // steps, one or two quarter units).
                let (base, quarters_low) = (tile.base(), z_low * 4.0);
                let step = tile.scale().quarters();
                let rise = tile.rises();
                let stride = n as usize + 1;
                for j in j0..=j1 {
                    let south = &rise[j as usize * stride..];
                    let north = &rise[(j as usize + 1) * stride..];
                    for i in i0..=i1 {
                        let c = i as usize;
                        let top = south[c].max(south[c + 1]).max(north[c]).max(north[c + 1]);
                        if (base + i32::from(top) * step) as f32 <= quarters_low
                            || tile.is_hole(i, j)
                        {
                            continue;
                        }
                        let [h00, h10, h01, h11] = tile.cell_corners(i, j);
                        visit(&Cell {
                            tile: k,
                            i,
                            j,
                            origin: [i as f32 * s, j as f32 * s, h00],
                            b: h10 - h00,
                            c: h11 - h00,
                            e: h01 - h00,
                        });
                    }
                }
            }
        }
    }

    /// Which of a cell's south, east, north and west sides face a hole or no tile.
    fn open_sides(&self, cell: &Cell) -> [bool; 4] {
        let tile = &self.tiles()[cell.tile];
        let [column, row] = tile.at();
        let (i, j, last) = (cell.i, cell.j, tile.cells() - 1);
        let across = |dx: i32, dy: i32, here: Option<(u32, u32)>, there: (u32, u32)| match here {
            Some((x, y)) => tile.is_hole(x, y),
            None => match self.tile([column + dx, row + dy]) {
                Some(t) => t.is_hole(there.0, there.1),
                // No tile there: the land's end, open; unless the land lists one there that
                // has not come, which stands solid: the side is the ground's and its.
                None => !self.is_unheld([column + dx, row + dy]),
            },
        };
        [
            across(0, -1, j.checked_sub(1).map(|y| (i, y)), (i, last)),
            across(1, 0, (i < last).then_some((i + 1, j)), (0, j)),
            across(0, 1, (j < last).then_some((i, j + 1)), (i, 0)),
            across(-1, 0, i.checked_sub(1).map(|x| (x, j)), (last, j)),
        ]
    }

    /// Whether the box of a hull at `p` is in the ground: the test a sweep's start meets,
    /// made the same way.
    pub(crate) fn inside(&self, reach: &Reach, p: Vec3) -> bool {
        let s = self.spacing() as f32;
        let lo = [p.x + reach.mins[0] - PAD, p.y + reach.mins[1] - PAD];
        let hi = [p.x + reach.maxs[0] + PAD, p.y + reach.maxs[1] + PAD];
        let mut found = false;
        self.cells_near(lo, hi, p.z + reach.mins[2] - Z_PAD, |cell| {
            if found {
                return;
            }
            let corner = corner_of(&self.tiles()[cell.tile]);
            let q = sub(sub(p.to_array(), corner), cell.origin);
            for upper in [false, true] {
                // Beside it, over its top or over its cap, not in it; else every plane says.
                let (top, cap) = (cell.top(s, upper), cell.cap(upper));
                if upright_places(upper, s, reach, q, q)
                    .iter()
                    .any(|at| at[1] > 0.0)
                    || [top, cap]
                        .iter()
                        .any(|p| p.out(dot(p.n, q) - (p.d + reach.along(p.n))))
                {
                    continue;
                }
                if contains(&cell.prism(s, upper, self.open_sides(cell)), reach, q) {
                    found = true;
                    return;
                }
            }
        });
        // Asked here whether there is any, so that a ground that holds every tile its land
        // lists pays one comparison and no call (a call each cost a sweep 3 to 12 ns).
        found || (!self.unheld().is_empty() && self.in_unheld(reach, p))
    }

    /// The tiles the land lists and this ground does not hold whose squares the box `lo..hi`
    /// (x and y, the land's frame) can reach: each one's place in their list, its
    /// south-west corner in the land's frame and the sides it shares with another of them.
    fn unheld_near(&self, lo: [f32; 2], hi: [f32; 2], mut visit: impl FnMut(usize, [f32; 3], u8)) {
        let (unheld, shared) = (self.unheld(), self.unheld_shared());
        let (side, per_tile) = (i64::from(self.side()), 1.0 / self.side() as f32);
        let (cx0, cx1) = (floor(lo[0] * per_tile), floor(hi[0] * per_tile));
        let (cy0, cy1) = (floor(lo[1] * per_tile), floor(hi[1] * per_tile));
        // Row by row of the box, from the first of them at or past its first column: one
        // search a row that has any, so a box in the middle of what is held pays one, and
        // a box that goes far, or to a place that is not finite, passes each row once.
        let (mut k, mut row) = (0, cy0);
        loop {
            k += unheld[k..].partition_point(|t| (t[1], t[0]) < (row, cx0));
            let Some(t) = unheld.get(k) else { break };
            if t[1] > cy1 {
                break;
            }
            if t[1] > row {
                row = t[1];
            } else if t[0] > cx1 {
                if row >= cy1 {
                    break;
                }
                row += 1;
            } else {
                // Whole numbers within the land's reach: exact.
                let corner = [i64::from(t[0]) * side, i64::from(t[1]) * side];
                visit(k, [corner[0] as f32, corner[1] as f32, 0.0], shared[k]);
                k += 1;
            }
        }
    }

    /// Whether the box of a hull at `p` is in a tile the land lists and this ground does not
    /// hold.
    #[inline(never)]
    fn in_unheld(&self, reach: &Reach, p: Vec3) -> bool {
        let lo = [p.x + reach.mins[0] - PAD, p.y + reach.mins[1] - PAD];
        let hi = [p.x + reach.maxs[0] + PAD, p.y + reach.maxs[1] + PAD];
        let side = self.side() as f32;
        let mut found = false;
        self.unheld_near(lo, hi, |_, corner, shared| {
            let q = [p.x - corner[0], p.y - corner[1]];
            found = found || matches!(sweep_square(side, shared, reach, q, q), Contact::Inside);
        });
        found
    }

    /// What the tiles the land lists and this ground does not hold make of a sweep
    /// (docs/WORLD.md 4): the one that stops it soonest, as the world orders stops, ties to
    /// the first in their list; `rank` is the first one's place in the world's order. Asked
    /// only by a ground that has any ([`Ground::unheld`]).
    #[inline(never)]
    pub(crate) fn unheld_contact(
        &self,
        reach: &Reach,
        start: Vec3,
        end: Vec3,
        rank: u64,
    ) -> Unheld {
        let lo = [
            start.x.min(end.x) + reach.mins[0] - PAD,
            start.y.min(end.y) + reach.mins[1] - PAD,
        ];
        let hi = [
            start.x.max(end.x) + reach.maxs[0] + PAD,
            start.y.max(end.y) + reach.maxs[1] + PAD,
        ];
        let side = self.side() as f32;
        let mut best: Option<Hit> = None;
        let mut inside = false;
        self.unheld_near(lo, hi, |k, corner, shared| {
            let q1 = [start.x - corner[0], start.y - corner[1]];
            let q2 = [end.x - corner[0], end.y - corner[1]];
            match sweep_square(side, shared, reach, q1, q2) {
                Contact::Miss => {}
                Contact::Inside => inside = true,
                Contact::Enter { plane, d1, d2, .. } => {
                    let hit = Hit {
                        rank: rank + k as u64,
                        plane,
                        d1,
                        d2,
                        origin: corner,
                        frame: corner,
                    };
                    let sooner = |b: &Hit| (hit.fraction(), hit.rank) < (b.fraction(), b.rank);
                    if best.as_ref().is_none_or(sooner) {
                        best = Some(hit);
                    }
                }
            }
        });
        match best {
            _ if inside => Unheld::StartInside,
            Some(hit) => Unheld::Hit(hit),
            None => Unheld::Clear,
        }
    }

    /// The first prism the sweep enters, or that its start is in one. Inlined into both
    /// worlds that sweep the ground: called from two, it is not inlined by itself, and a
    /// short sweep of the ground then costs 45% more (measured: 30 against 44 ns).
    #[inline(always)]
    pub(crate) fn first_contact(&self, reach: &Reach, start: Vec3, end: Vec3) -> Found {
        let s = self.spacing() as f32;
        let delta = end - start;
        // Pieces of the sweep, so a long one looks only at the cells along it and stops at
        // the piece where it meets the ground.
        let piece = s.max(64.0);
        let reach_xy = delta.x.abs().max(delta.y.abs()) / piece;
        let pieces = (floor(reach_xy).saturating_add(1)).clamp(1, MAX_PIECES) as u32;
        let mut best: Option<First> = None;
        let mut inside = false;
        let sweep = Sweep {
            reach,
            s,
            start,
            end,
        };
        for k in 0..pieces {
            let tb = (k + 1) as f32 / pieces as f32;
            let a = if k == 0 {
                start
            } else {
                start + delta * (k as f32 / pieces as f32)
            };
            let b = if k + 1 == pieces {
                end
            } else {
                start + delta * tb
            };
            let lo = [
                a.x.min(b.x) + reach.mins[0] - PAD,
                a.y.min(b.y) + reach.mins[1] - PAD,
            ];
            let hi = [
                a.x.max(b.x) + reach.maxs[0] + PAD,
                a.y.max(b.y) + reach.maxs[1] + PAD,
            ];
            let z_low = a.z.min(b.z) + reach.mins[2] - Z_PAD;
            self.cells_near(lo, hi, z_low, |cell| {
                if inside {
                    return;
                }
                let tile = &self.tiles()[cell.tile];
                let (q1, q2) = self.cell_frame(cell, start, end);
                for upper in [false, true] {
                    // Its upright planes, its top and its cap first, all its own: a sweep
                    // out of one all along never enters the prism, and one that crosses into
                    // them enters no sooner, so it cannot beat a first hit found already.
                    // (The uprights as closed here, which lets more through: safe.)
                    let mut soonest = -1.0f32;
                    let mut missed = false;
                    for [_, d1, d2] in upright_places(upper, s, reach, q1, q2) {
                        if d1 > 0.0 && d2 > 0.0 {
                            missed = true;
                            break;
                        }
                        if d1 > 0.0 {
                            soonest = soonest.max(d1 / (d1 - d2));
                        }
                    }
                    let top = cell.top(s, upper);
                    let cap = cell.cap(upper);
                    for p in [&top, &cap] {
                        if missed {
                            break;
                        }
                        let d = p.d + reach.along(p.n);
                        let (d1, d2) = (dot(p.n, q1) - d, dot(p.n, q2) - d);
                        if p.out(d1) && p.out(d2) {
                            missed = true;
                            break;
                        }
                        if p.out(d1) {
                            soonest = soonest.max(d1 / (d1 - d2));
                        }
                    }
                    if missed {
                        continue;
                    }
                    let key = cell.key(tile, upper);
                    inside = self.enter(&sweep, cell, upper, (soonest, key), &mut best);
                    if inside {
                        return;
                    }
                }
            });
            if inside {
                return Found::StartInside;
            }
            if best.as_ref().is_some_and(|f| f.t <= tb) {
                break;
            }
        }
        best.map_or(Found::Nothing, Found::Hit)
    }

    /// A sweep's start and end in a cell's own coordinates.
    fn cell_frame(&self, cell: &Cell, start: Vec3, end: Vec3) -> ([f32; 3], [f32; 3]) {
        let corner = corner_of(&self.tiles()[cell.tile]);
        (
            sub(sub(start.to_array(), corner), cell.origin),
            sub(sub(end.to_array(), corner), cell.origin),
        )
    }

    /// Sweep one prism, keeping it in `best` if it is entered first; whether the start is
    /// in it. `soonest` is the earliest it can be entered, with its place in the order.
    fn enter(
        &self,
        sweep: &Sweep,
        cell: &Cell,
        upper: bool,
        soonest: (f32, (i64, i64, bool)),
        best: &mut Option<First>,
    ) -> bool {
        if best.as_ref().is_some_and(|f| soonest > (f.t, f.key)) {
            return false;
        }
        let (q1, q2) = self.cell_frame(cell, sweep.start, sweep.end);
        let prism = cell.prism(sweep.s, upper, self.open_sides(cell));
        match sweep_prism(&prism, sweep.reach, q1, q2) {
            Contact::Miss => false,
            Contact::Inside => true,
            Contact::Enter { t, plane, d1, d2 } => {
                let key = soonest.1;
                if best.as_ref().is_none_or(|f| (t, key) < (f.t, f.key)) {
                    let (o, corner) = (cell.origin, corner_of(&self.tiles()[cell.tile]));
                    *best = Some(First {
                        t,
                        key,
                        plane,
                        d1,
                        d2,
                        tile: cell.tile,
                        origin: [o[0] + corner[0], o[1] + corner[1], o[2]],
                    });
                }
                false
            }
        }
    }
}

/// What the tiles the land lists and the ground does not hold make of a sweep.
pub(crate) enum Unheld {
    Clear,
    /// The start is in one of them.
    StartInside,
    /// The sweep is stopped at the side of one, as [`stopped`] ends it.
    Hit(Hit),
}

/// What a tile that has not come makes of a sweep from `q1` to `q2` (x and y from its
/// south-west corner): it stands solid over its square of `side` units at every height, so
/// it is its four sides, each pushed out by the hull's reach, swept as a prism's upright
/// planes are. A side it shares with another such tile (`shared`: bit 0 its west side, 1 its
/// east, 2 its south, 3 its north) is closed, as a side two prisms share, so nothing passes
/// between the two, even exactly along their line; a side that faces held land or the
/// land's end is open, as a face: a start or an end exactly on it is outside.
fn sweep_square(side: f32, shared: u8, reach: &Reach, q1: [f32; 2], q2: [f32; 2]) -> Contact {
    let [west, east, south, north, ..] = reach.upright;
    let sides = [
        ([-1.0, 0.0], west, -q1[0], -q2[0]),
        ([1.0, 0.0], side + east, q1[0], q2[0]),
        ([0.0, -1.0], south, -q1[1], -q2[1]),
        ([0.0, 1.0], side + north, q1[1], q2[1]),
    ];
    let (mut enter, mut leave) = (-1.0f32, 1.0f32);
    let mut first = None;
    for (k, ([nx, ny], d, at1, at2)) in sides.into_iter().enumerate() {
        let plane = Plane {
            n: [nx, ny, 0.0],
            d,
            closed: (shared >> k) & 1 == 1,
        };
        let (d1, d2) = (at1 - d, at2 - d);
        if plane.out(d1) && plane.out(d2) {
            return Contact::Miss;
        }
        if plane.out(d1) {
            let t = d1 / (d1 - d2);
            if t > enter {
                enter = t;
                first = Some((plane, d1, d2));
            }
        } else if plane.out(d2) {
            leave = leave.min(d1 / (d1 - d2));
        }
    }
    match first {
        None => Contact::Inside,
        Some((plane, d1, d2)) if enter < leave => Contact::Enter {
            t: enter,
            plane,
            d1,
            d2,
        },
        Some(_) => Contact::Miss,
    }
}

/// The trace of a sweep that entered something solid first at `hit`: the end `DIST_EPSILON`
/// in front of the plane, along the sweep, as the hull tracer puts it; if that end is in
/// anything solid after all (`inside`: rounding at a crease), backed up a tenth of the sweep
/// at a time, as the hull tracer backs up.
pub(crate) fn stopped(start: Vec3, end: Vec3, hit: &Hit, inside: impl Fn(Vec3) -> bool) -> Trace {
    let n = hit.plane.n;
    let len = dot(n, n).sqrt();
    let (fraction, stop) = backed_up(start, end, hit.fraction_with(len), hit.frame, inside);
    let unit = [n[0] / len, n[1] / len, n[2] / len];
    Trace {
        fraction,
        end: stop,
        plane_normal: Vec3::from_array(unit),
        plane_dist: hit.plane.d / len + dot(unit, hit.origin),
        start_solid: false,
        all_solid: false,
        contents: Contents::Empty,
    }
}

/// The end of a sweep stopped at `fraction`, made in `frame` (a whole-unit point near the
/// sweep, so the arithmetic is exact near it); backed up a tenth of the sweep at a time while
/// it is in anything solid, as the hull tracer backs up.
pub(crate) fn backed_up(
    start: Vec3,
    end: Vec3,
    mut fraction: f32,
    frame: [f32; 3],
    inside: impl Fn(Vec3) -> bool,
) -> (f32, Vec3) {
    let frame = Vec3::from_array(frame);
    let (p1, p2) = (start - frame, end - frame);
    let at = |f: f32| {
        if f > 0.0 {
            p1 + (p2 - p1) * f + frame
        } else {
            start
        }
    };
    let mut stop = at(fraction);
    while fraction > 0.0 && inside(stop) {
        fraction = (fraction - 0.1).max(0.0);
        stop = at(fraction);
    }
    (fraction, stop)
}

/// The trace of a sweep whose start is in something solid, as the hull tracer gives it:
/// `start_solid`, fraction 1 and the requested end, `all_solid` when that end is in it too.
pub(crate) fn started_inside(start: Vec3, end: Vec3, all: bool) -> Trace {
    Trace {
        start_solid: true,
        all_solid: all,
        contents: if all {
            Contents::Solid
        } else {
            Contents::Empty
        },
        ..Trace::clear(start, end)
    }
}

/// The whole number at or below `v`, saturating: exact, and without the library call that
/// `f32::floor` is on a machine without SSE4.1.
pub(crate) fn floor(v: f32) -> i32 {
    let t = v as i32;
    if (t as f32) > v {
        t.saturating_sub(1)
    } else {
        t
    }
}

fn corner_of(tile: &Tile) -> [f32; 3] {
    let [x, y] = tile.corner();
    [x as f32, y as f32, 0.0]
}

impl Ground {
    /// A sweep's trace where the land lists tiles this ground does not hold: the ground's
    /// own first contact and theirs, the sooner stop of the two, as the world orders stops,
    /// the ground's at a tie. Apart, so that a ground that holds every tile sweeps as it did.
    #[inline(never)]
    fn trace_with_unheld(&self, reach: &Reach, start: Vec3, end: Vec3) -> Trace {
        let ground = match self.first_contact(reach, start, end) {
            Found::Nothing => None,
            Found::StartInside => return started_inside(start, end, self.inside(reach, end)),
            Found::Hit(first) => Some(self.hit_of(&first)),
        };
        let hit = match (ground, self.unheld_contact(reach, start, end, 1)) {
            (_, Unheld::StartInside) => {
                return started_inside(start, end, self.inside(reach, end));
            }
            (ground, Unheld::Clear) => ground,
            (None, Unheld::Hit(wall)) => Some(wall),
            (Some(ground), Unheld::Hit(wall)) => {
                let sooner = (wall.fraction(), wall.rank) < (ground.fraction(), ground.rank);
                Some(if sooner { wall } else { ground })
            }
        };
        match hit {
            None => Trace::clear(start, end),
            Some(hit) => stopped(start, end, &hit, |p| self.inside(reach, p)),
        }
    }
}

impl CollisionWorld for Ground {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let reach = Reach::of(hull);
        // Asked before the sweep, and answered apart, so that a ground that holds every
        // tile its land lists sweeps by the very code it did (the answer kept until after
        // the sweep cost a short one on level land 4 ns of 33, and one that stops 12 of 93).
        if !self.unheld().is_empty() {
            return self.trace_with_unheld(&reach, start, end);
        }
        match self.first_contact(&reach, start, end) {
            Found::Nothing => Trace::clear(start, end),
            Found::StartInside => started_inside(start, end, self.inside(&reach, end)),
            Found::Hit(first) => {
                stopped(start, end, &self.hit_of(&first), |p| self.inside(&reach, p))
            }
        }
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        if self.inside(&Reach::of(hull), point) {
            Contents::Solid
        } else {
            Contents::Empty
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every plane of a prism, from its corners by cross products in whole numbers, for the
    /// hand-written lists to be checked against: as `[nx, ny, nz, d]`, unit.
    fn planes_by_brute_force(corners: [[i64; 3]; 3]) -> Vec<[f64; 4]> {
        let cross = |a: [i64; 3], b: [i64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let dot = |a: [i64; 3], b: [i64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let mut out: Vec<[f64; 4]> = Vec::new();
        let mut add = |n: [i64; 3], through: [i64; 3]| {
            // Down is unbounded, so no plane faces it; a plane must have every corner on it
            // or behind it.
            if n == [0, 0, 0] || n[2] < 0 {
                return;
            }
            let d = dot(n, through);
            if corners.iter().any(|&c| dot(n, c) > d) {
                return;
            }
            let len = (dot(n, n) as f64).sqrt();
            let p = [n[0], n[1], n[2], d].map(|v| v as f64 / len);
            if !out
                .iter()
                .any(|q| (0..4).all(|k| (q[k] - p[k]).abs() < 1e-9))
            {
                out.push(p);
            }
        };
        let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        let edge = |a: [i64; 3], b: [i64; 3]| [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        add(
            cross(edge(corners[0], corners[1]), edge(corners[0], corners[2])),
            corners[0],
        );
        for k in 0..3 {
            let (a, b) = (corners[k], corners[(k + 1) % 3]);
            for axis in axes {
                let n = cross(edge(a, b), axis);
                add(n, a);
                add(n.map(|v| -v), a);
                for c in corners {
                    add(axis, c);
                    add(axis.map(|v| -v), c);
                }
            }
        }
        out
    }

    fn unit_planes(p: &Prism) -> Vec<[f64; 4]> {
        p.planes()
            .map(|q| {
                let n = q.n.map(f64::from);
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                [n[0] / len, n[1] / len, n[2] / len, f64::from(q.d) / len]
            })
            .collect()
    }

    #[test]
    fn the_upright_planes_are_placed_as_any_plane_is() {
        let mut rng = gm_core::rng::Rng::new(9);
        for hull in [Hull::Point, Hull::Player, Hull::Crouch, Hull::Large] {
            let reach = Reach::of(hull);
            for upper in [false, true] {
                let prism = if upper {
                    Prism::upper(96.0, 3.25, -7.5, [true, false])
                } else {
                    Prism::lower(96.0, 3.25, -7.5, [false, true])
                };
                for _ in 0..1000 {
                    let mut q = || [0; 3].map(|_| rng.range_f32(-300.0, 300.0));
                    let (q1, q2) = (q(), q());
                    let fast = upright_places(upper, 96.0, &reach, q1, q2);
                    for (p, at) in prism.upright.iter().zip(fast) {
                        assert_eq!(at, place(p, &reach, q1, q2), "{hull:?} {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn each_prism_has_exactly_the_planes_of_its_sum_with_a_box() {
        // Every order of three heights, equal ones and zeros included: the hand-written lists
        // hold the planes the brute force finds, each once, the top first.
        let values = [-3i64, 0, 2, 5];
        let s = 4i64;
        for b in values {
            for c in values {
                for e in values {
                    let lower = Prism::lower(s as f32, b as f32, c as f32, [false; 2]);
                    let upper = Prism::upper(s as f32, c as f32, e as f32, [false; 2]);
                    for (name, prism, corners) in [
                        ("lower", lower, [[0, 0, 0], [s, 0, b], [s, s, c]]),
                        ("upper", upper, [[0, 0, 0], [s, s, c], [0, s, e]]),
                    ] {
                        let got = unit_planes(&prism);
                        let want = planes_by_brute_force(corners);
                        assert_eq!(
                            got.len(),
                            want.len(),
                            "{name} {b} {c} {e}: {got:?} {want:?}"
                        );
                        assert!((0..4).all(|k| (got[0][k] - want[0][k]).abs() < 1e-6));
                        for p in &want {
                            assert!(
                                got.iter()
                                    .any(|q| (0..4).all(|k| (q[k] - p[k]).abs() < 1e-6)),
                                "{name} {b} {c} {e}: missing {p:?} in {got:?}"
                            );
                        }
                        // Only the vertical planes can be closed, and only the sides can open.
                        for q in prism.planes() {
                            assert!(!q.closed || q.n[2] == 0.0, "{q:?}");
                        }
                        assert!(prism.upright.iter().all(|q| q.n[2] == 0.0));
                    }
                }
            }
        }
    }
}
