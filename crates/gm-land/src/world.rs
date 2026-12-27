//! The land as one world (docs/WORLD.md 4): the ground, the solids standing on it and the
//! pieces placed on it answer [`CollisionWorld`] together, as one map's hull tracer answers
//! for all its brushes.
//!
//! A sweep is put to the ground (its prisms, `crate::trace`), to every solid near it (a grid
//! of buckets over the land says which, `Grid`) and to every piece whose bounds it reaches
//! (`crate::piece`: the hull tracer, clipped to the piece's inner bounds). If the start is in
//! any of them the answer is the hull tracer's for a start in solid. Else the one that stops
//! the sweep soonest wins (where the sweep ends `DIST_EPSILON` in front of the plane it
//! crosses, as the hull tracer orders the planes of a map), ties to the ground, then to the
//! solids in their order (the order of their descriptions, sorted, so the answer is the same
//! whatever order they are given in), then to the pieces in theirs. Its end is made as the
//! ground's are (`crate::trace::stopped`), or is the piece's own; if that end is in anything
//! solid after all it backs up, as the hull tracer does.

use glam::Vec3;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};
use thiserror::Error;

use gm_bsp::Entity;

use crate::file::TileData;
use crate::gate::{Gate, gates_in};
use crate::ground::{Ground, GroundError};
use crate::piece::{Piece, PieceContact};
use crate::regions::{InZone, Water, WaterAt, Zone, water_at, zone_at};
use crate::solid::{Brush, Solid, SolidError};
use crate::tile::Tile;
use crate::trace::{
    Contact, Found, Hit, PAD, Reach, Unheld, backed_up, floor, inside_planes, started_inside,
    stopped, sub, sweep_planes,
};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum WorldError {
    #[error("The land's solid {index} cannot be made. {error}")]
    Solid { index: usize, error: SolidError },
    #[error("Two pieces of the land are called {0}.")]
    Piece(String),
    #[error("{0}")]
    Ground(#[from] GroundError),
}

/// What a land world is made of: its tiles with what their files hold, its pieces, its
/// zones and water, and its places (`crate::land` reads them off a land's directory).
#[derive(Clone, Debug, Default)]
pub struct Parts {
    pub tiles: Vec<(Tile, TileData)>,
    pub pieces: Vec<Piece>,
    pub zones: Vec<Zone>,
    pub waters: Vec<Water>,
    pub places: Vec<Entity>,
}

/// The ground under a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundAt {
    /// Its height, in units, on the cell's triangles.
    pub height: f32,
    /// The cell's ground kind, an index of the land's palette, when its tile has kinds.
    pub kind: Option<u8>,
}

/// The ground and what stands on it, as one world.
#[derive(Clone, Debug)]
pub struct LandWorld {
    ground: Ground,
    /// In their order: sorted, each once.
    solids: Vec<Solid>,
    brushes: Vec<Brush>,
    grid: Grid,
    /// In their order: by name.
    pieces: Vec<Piece>,
    /// Each piece's inner bounds in the land's frame, the lowest x and y and the highest: a
    /// piece is asked only when a sweep's or a point's own bounds reach them.
    piece_bounds: Vec<[f32; 4]>,
    /// Each ground tile's kinds, in the ground's order (empty where a tile has none).
    kinds: Vec<Vec<u8>>,
    zones: Vec<Zone>,
    waters: Vec<Water>,
    places: Vec<Entity>,
    /// The gates among the places (`crate::gate`), read once with them.
    gates: Vec<Gate>,
}

/// A solid checked and its planes made, once (docs/WORLD.md 8, "The land in a browser"): a
/// browser's client has no thread to make its world on, so it prepares a tile's solids when
/// the tile comes, a tile at a time, and makes its world of them (`LandWorld::from_prepared`)
/// within part of one frame; making the planes was nine tenths of making a world (4.0 of
/// 4.4 ms for the 29 tiles about the valley's Gateway, natively, 2026-12-26).
#[derive(Clone, Debug)]
pub struct Prepared {
    solid: Solid,
    brush: Brush,
}

impl Prepared {
    /// `solid` checked as a world checks it, and its planes made.
    pub fn of(solid: Solid) -> Result<Prepared, SolidError> {
        solid.check()?;
        let brush = solid.brush();
        Ok(Prepared { solid, brush })
    }

    pub fn solid(&self) -> &Solid {
        &self.solid
    }
}

/// The first stop a sweep meets: sooner by where the sweep stops, not by where it enters, as
/// the hull tracer orders the planes of a map (its pull-back from a plane the sweep crosses at
/// a slant can stop it before it reaches another plane it would enter first) and as gm-core's
/// `nearer` does; the stop is before every entry either way. A tie goes to the first in the
/// order: the ground, the solids, the pieces.
enum Best {
    /// In the ground or a solid: made into a trace by `stopped`.
    Hit(Hit),
    /// In a piece: its own trace, and its place in the order.
    Piece(Trace, u64),
}

impl Best {
    fn key(&self) -> (f32, u64) {
        match self {
            Best::Hit(h) => (h.fraction(), h.rank),
            Best::Piece(t, rank) => (t.fraction, *rank),
        }
    }
}

impl LandWorld {
    /// The ground with the solids standing on it. A solid given twice (it is in the files of
    /// both tiles it crosses) is one solid; a solid that breaks a rule is refused with a
    /// sentence.
    pub fn new(ground: Ground, solids: Vec<Solid>) -> Result<LandWorld, WorldError> {
        LandWorld::with(ground, solids, Vec::new())
    }

    /// The ground with its solids and its pieces (each piece's name once).
    pub fn with(
        ground: Ground,
        mut solids: Vec<Solid>,
        pieces: Vec<Piece>,
    ) -> Result<LandWorld, WorldError> {
        for (index, s) in solids.iter().enumerate() {
            s.check()
                .map_err(|error| WorldError::Solid { index, error })?;
        }
        solids.sort();
        solids.dedup();
        let brushes: Vec<Brush> = solids.iter().map(Solid::brush).collect();
        LandWorld::assembled(ground, solids, brushes, pieces)
    }

    /// The world of solids sorted and each once, their brushes in their order, and pieces.
    fn assembled(
        ground: Ground,
        solids: Vec<Solid>,
        brushes: Vec<Brush>,
        mut pieces: Vec<Piece>,
    ) -> Result<LandWorld, WorldError> {
        let grid = Grid::new(&brushes);
        pieces.sort_by(|a, b| a.name.cmp(&b.name));
        if let Some(w) = pieces.windows(2).find(|w| w[0].name == w[1].name) {
            return Err(WorldError::Piece(w[0].name.clone()));
        }
        let kinds = vec![Vec::new(); ground.tiles().len()];
        let piece_bounds = pieces
            .iter()
            .map(|p| {
                let (lo, hi) = p.bounds();
                [lo[0], lo[1], hi[0], hi[1]]
            })
            .collect();
        Ok(LandWorld {
            ground,
            solids,
            brushes,
            grid,
            pieces,
            piece_bounds,
            kinds,
            zones: Vec::new(),
            waters: Vec::new(),
            places: Vec::new(),
            gates: Vec::new(),
        })
    }

    /// A land world of its parts: every solid of every tile's file (one solid, however many
    /// files carry it), the tiles' kinds, the pieces, the zones, the water and the places.
    pub fn from_parts(parts: Parts) -> Result<LandWorld, WorldError> {
        let mut solids = Vec::new();
        let mut kinds = Vec::new();
        let mut tiles = Vec::new();
        for (tile, data) in parts.tiles {
            solids.extend(data.solids);
            kinds.push((tile.at(), data.kinds));
            tiles.push(tile);
        }
        let ground = Ground::new(tiles)?;
        let world = LandWorld::with(ground, solids, parts.pieces)?;
        Ok(world.told(kinds, parts.zones, parts.waters, parts.places))
    }

    /// The world of `parts` whose solids were made ready a tile at a time (`Prepared`):
    /// the tiles of `parts` give their ground and their kinds (their solids are not read),
    /// `solids` every one of their solids, prepared; a solid given twice is one. It is the
    /// world `from_parts` makes of the same tiles and solids, to the plane (a test holds
    /// it): only where the planes are made differs (docs/WORLD.md 8, "The land in a
    /// browser").
    pub fn from_prepared(parts: Parts, mut solids: Vec<Prepared>) -> Result<LandWorld, WorldError> {
        let mut kinds = Vec::new();
        let mut tiles = Vec::new();
        for (tile, data) in parts.tiles {
            kinds.push((tile.at(), data.kinds));
            tiles.push(tile);
        }
        let ground = Ground::new(tiles)?;
        solids.sort_by(|a, b| a.solid.cmp(&b.solid));
        solids.dedup_by(|a, b| a.solid == b.solid);
        let (solids, brushes): (Vec<Solid>, Vec<Brush>) =
            solids.into_iter().map(|p| (p.solid, p.brush)).unzip();
        let world = LandWorld::assembled(ground, solids, brushes, parts.pieces)?;
        Ok(world.told(kinds, parts.zones, parts.waters, parts.places))
    }

    /// The same world told its tiles' kinds (by tile), its zones, water and places.
    fn told(
        mut self,
        mut kinds: Vec<([i32; 2], Vec<u8>)>,
        zones: Vec<Zone>,
        waters: Vec<Water>,
        places: Vec<Entity>,
    ) -> LandWorld {
        kinds.sort_by_key(|(at, _)| (at[1], at[0]));
        self.kinds = kinds.into_iter().map(|(_, k)| k).collect();
        self.zones = zones;
        self.waters = waters;
        self.gates = gates_in(&places);
        for g in self.gates.iter_mut().filter(|g| g.inside.is_empty()) {
            let mid = (g.bar.mins + g.bar.maxs) * 0.5;
            if let Some(at) = zone_at(&self.zones, mid.x, mid.y) {
                g.inside = self.zones[at.zone].key.clone();
            }
        }
        self.places = places;
        self
    }

    /// The same world, told the tiles its land lists (a manifest's `tiles`): those of them
    /// it does not hold have not come yet, and a sweep that reaches one is stopped at its
    /// side, as by a wall; a start in one is a start in solid ([`Ground::with_listed`];
    /// docs/WORLD.md 4). A world of some of a land's tiles, a client's about a body, is told;
    /// a world that holds every tile its land lists, or was told nothing, answers as before.
    pub fn with_listed(mut self, listed: impl IntoIterator<Item = [i32; 2]>) -> LandWorld {
        self.ground = self.ground.with_listed(listed);
        self
    }

    /// The zones, in the land's order.
    pub fn zones(&self) -> &[Zone] {
        &self.zones
    }

    /// The bodies of water, in the land's order.
    pub fn waters(&self) -> &[Water] {
        &self.waters
    }

    /// The land's places, as a map's entities: `gm_bsp`'s readers read them.
    pub fn places(&self) -> &[Entity] {
        &self.places
    }

    /// The gates across its roads that open by the journey (`crate::gate`).
    pub fn gates(&self) -> &[Gate] {
        &self.gates
    }

    /// Which zone `(x, y)` is in and how far it is from the zone's line.
    pub fn zone_at(&self, x: f32, y: f32) -> Option<InZone> {
        zone_at(&self.zones, x, y)
    }

    /// The water over `(x, y)`: the highest body whose outline holds it.
    pub fn water_at(&self, x: f32, y: f32) -> Option<WaterAt> {
        water_at(&self.waters, x, y)
    }

    /// The ground under `(x, y)`: its height and its cell's kind; `None` where there is no
    /// tile or a hole.
    pub fn ground_at(&self, x: f32, y: f32) -> Option<GroundAt> {
        let height = self.ground.height_at(x, y)?;
        let side = self.ground.side() as f32;
        let k = self.ground.index([floor(x / side), floor(y / side)])?;
        let tile = &self.ground.tiles()[k];
        let [cx, cy] = tile.corner().map(|c| c as f32);
        let (s, last) = (tile.spacing() as f32, tile.cells() as i32 - 1);
        let (i, j) = (
            floor((x - cx) / s).clamp(0, last) as usize,
            floor((y - cy) / s).clamp(0, last) as usize,
        );
        let kind = self.kinds[k].get(j * tile.cells() as usize + i).copied();
        Some(GroundAt { height, kind })
    }

    pub fn ground(&self) -> &Ground {
        &self.ground
    }

    /// The solids, in their order (sorted, each once).
    pub fn solids(&self) -> &[Solid] {
        &self.solids
    }

    /// The pieces, in their order (by name).
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// Whether the box of `hull` at `p` is in the ground, a solid or a piece.
    fn inside(&self, hull: Hull, reach: &Reach, p: Vec3) -> bool {
        let (lo, hi) = (
            [p.x + reach.mins[0] - PAD, p.y + reach.mins[1] - PAD],
            [p.x + reach.maxs[0] + PAD, p.y + reach.maxs[1] + PAD],
        );
        if self.ground.inside(reach, p)
            || self.pieces_near(lo, hi).any(|(_, q)| q.contains(hull, p))
        {
            return true;
        }
        let mut found = false;
        self.grid.each(lo, hi, |k| {
            let b = &self.brushes[k];
            if found || (b.clip && hull == Hull::Point) {
                return;
            }
            let q = sub(p.to_array(), b.origin);
            found = near(b, reach, q, q) && inside_planes(&b.planes, reach, q);
        });
        found
    }
}

/// Whether the box swept from `q1` to `q2` (the solid's frame) can reach the solid's bounds:
/// a first test, before its planes.
fn near(b: &Brush, reach: &Reach, q1: [f32; 3], q2: [f32; 3]) -> bool {
    (0..3).all(|a| {
        q1[a].min(q2[a]) + reach.mins[a] <= b.hi[a] && q1[a].max(q2[a]) + reach.maxs[a] >= b.lo[a]
    })
}

impl CollisionWorld for LandWorld {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let reach = Reach::of(hull);
        let mut best: Option<Best> = match self.ground.first_contact(&reach, start, end) {
            Found::StartInside => {
                return started_inside(start, end, self.inside(hull, &reach, end));
            }
            Found::Hit(first) => Some(Best::Hit(self.ground.hit_of(&first))),
            Found::Nothing => None,
        };
        let (lo, hi) = (
            [
                start.x.min(end.x) + reach.mins[0] - PAD,
                start.y.min(end.y) + reach.mins[1] - PAD,
            ],
            [
                start.x.max(end.x) + reach.maxs[0] + PAD,
                start.y.max(end.y) + reach.maxs[1] + PAD,
            ],
        );
        let keep = |candidate: Best, best: &mut Option<Best>| {
            if best.as_ref().is_none_or(|b| candidate.key() < b.key()) {
                *best = Some(candidate);
            }
        };
        let mut start_inside = false;
        self.grid.each(lo, hi, |k| {
            let b = &self.brushes[k];
            if start_inside || (b.clip && hull == Hull::Point) {
                return;
            }
            let (q1, q2) = (
                sub(start.to_array(), b.origin),
                sub(end.to_array(), b.origin),
            );
            if !near(b, &reach, q1, q2) {
                return;
            }
            match sweep_planes(&b.planes, &reach, q1, q2) {
                Contact::Miss => {}
                Contact::Inside => start_inside = true,
                Contact::Enter { plane, d1, d2, .. } => {
                    let hit = Hit {
                        rank: 1 + k as u64,
                        plane,
                        d1,
                        d2,
                        origin: b.origin,
                        frame: b.origin,
                    };
                    keep(Best::Hit(hit), &mut best);
                }
            }
        });
        let first_piece = 1 + self.brushes.len() as u64;
        // Whether any piece's bounds are near the sweep: if none is, none holds its end.
        let mut pieces_near = false;
        for (k, piece) in self.pieces_near(lo, hi) {
            pieces_near = true;
            if start_inside {
                break;
            }
            match piece.sweep(hull, start, end) {
                PieceContact::Miss => {}
                PieceContact::StartInside => start_inside = true,
                PieceContact::Hit(t) => keep(Best::Piece(t, first_piece + k as u64), &mut best),
            }
        }
        // Last in the order, the tiles the land lists that have not come, if there is any
        // (asked here: a world that holds every tile pays one comparison and no call).
        if !self.ground.unheld().is_empty() {
            let first_unheld = first_piece + self.pieces.len() as u64;
            match self.ground.unheld_contact(&reach, start, end, first_unheld) {
                Unheld::Clear => {}
                Unheld::StartInside => start_inside = true,
                Unheld::Hit(hit) => keep(Best::Hit(hit), &mut best),
            }
        }
        if start_inside {
            return started_inside(start, end, self.inside(hull, &reach, end));
        }
        match best {
            None if pieces_near => Trace {
                contents: self.liquid(hull, end),
                ..Trace::clear(start, end)
            },
            None => Trace::clear(start, end),
            Some(Best::Hit(hit)) => stopped(start, end, &hit, |p| self.inside(hull, &reach, p)),
            Some(Best::Piece(t, _)) => {
                if !self.inside(hull, &reach, t.end) {
                    return t;
                }
                // In another part after all: back up from the piece's end, as the hull tracer.
                let (fraction, stop) = backed_up(start, end, t.fraction, [0.0; 3], |p| {
                    self.inside(hull, &reach, p)
                });
                Trace {
                    fraction,
                    end: stop,
                    ..t
                }
            }
        }
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        if self.inside(hull, &Reach::of(hull), point) {
            Contents::Solid
        } else {
            self.liquid(hull, point)
        }
    }

    /// Yes: a body pressing along a face at a slant would otherwise come to rest a hair from
    /// it and be held there by the rounding of its next position (docs/WORLD.md 4, "held by
    /// rounding"), far sooner far from the origin.
    fn slide_steps_off(&self) -> bool {
        true
    }
}

impl LandWorld {
    /// What a piece holds at `p` that is not solid (its water, slime or lava), or empty.
    fn liquid(&self, hull: Hull, p: Vec3) -> Contents {
        self.pieces_near([p.x - PAD, p.y - PAD], [p.x + PAD, p.y + PAD])
            .find_map(|(_, q)| q.contents(hull, p).filter(|c| c.is_liquid()))
            .unwrap_or(Contents::Empty)
    }

    /// The pieces whose inner bounds the box `lo..hi` (x and y, a hull's reach and a unit
    /// wider than what is asked about) can meet, with their places in the order. The bounds
    /// are kept as numbers side by side and asked first, so that a piece far from a sweep
    /// costs it four comparisons and not a look into the piece (review RW1, F4).
    fn pieces_near(&self, lo: [f32; 2], hi: [f32; 2]) -> impl Iterator<Item = (usize, &Piece)> {
        self.piece_bounds
            .iter()
            .enumerate()
            .filter(move |(_, b)| lo[0] <= b[2] && hi[0] >= b[0] && lo[1] <= b[3] && hi[1] >= b[1])
            .map(|(k, _)| (k, &self.pieces[k]))
    }
}

/// The side of a bucket of the solids' grid, in units, before it is doubled to fit.
const BUCKET: f32 = 512.0;
/// The most buckets the grid has; past it the buckets are made larger.
const MAX_BUCKETS: i64 = 1 << 22;

/// Buckets of the land's frame, each listing the solids whose bounds reach into it, in their
/// order. A sweep is put to the solids of the buckets its own bounds reach into, each solid
/// once: in the first of those buckets that holds it.
#[derive(Clone, Debug, Default)]
struct Grid {
    /// 1 over a bucket's side: a power of two, so products by it are exact.
    per: f32,
    /// The first bucket's column and row, and how many there are.
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    /// Each bucket's first entry in `items` and how many it has.
    cells: Vec<[u32; 2]>,
    items: Vec<u32>,
    /// Each solid's first and last bucket, column and row.
    spans: Vec<[i32; 4]>,
}

impl Grid {
    fn new(brushes: &[Brush]) -> Grid {
        if brushes.is_empty() {
            return Grid::default();
        }
        let mut side = BUCKET;
        loop {
            let per = 1.0 / side;
            let spans: Vec<[i32; 4]> = brushes
                .iter()
                .map(|b| {
                    let lo = [b.origin[0] + b.lo[0] - PAD, b.origin[1] + b.lo[1] - PAD];
                    let hi = [b.origin[0] + b.hi[0] + PAD, b.origin[1] + b.hi[1] + PAD];
                    [
                        floor(lo[0] * per),
                        floor(lo[1] * per),
                        floor(hi[0] * per),
                        floor(hi[1] * per),
                    ]
                })
                .collect();
            let x0 = spans.iter().map(|s| s[0]).min().unwrap_or(0);
            let y0 = spans.iter().map(|s| s[1]).min().unwrap_or(0);
            let x1 = spans.iter().map(|s| s[2]).max().unwrap_or(0);
            let y1 = spans.iter().map(|s| s[3]).max().unwrap_or(0);
            let (w, h) = (i64::from(x1 - x0) + 1, i64::from(y1 - y0) + 1);
            if w * h > MAX_BUCKETS {
                side *= 2.0;
                continue;
            }
            let (w, h) = (w as i32, h as i32);
            let cell = |x: i32, y: i32| ((y - y0) * w + (x - x0)) as usize;
            let mut cells = vec![[0u32; 2]; (w * h) as usize];
            for s in &spans {
                for y in s[1]..=s[3] {
                    for x in s[0]..=s[2] {
                        cells[cell(x, y)][1] += 1;
                    }
                }
            }
            let mut next = 0u32;
            for c in &mut cells {
                c[0] = next;
                next += c[1];
                c[1] = 0;
            }
            let mut items = vec![0u32; next as usize];
            for (k, s) in spans.iter().enumerate() {
                for y in s[1]..=s[3] {
                    for x in s[0]..=s[2] {
                        let c = &mut cells[cell(x, y)];
                        items[(c[0] + c[1]) as usize] = k as u32;
                        c[1] += 1;
                    }
                }
            }
            return Grid {
                per,
                x0,
                y0,
                w,
                h,
                cells,
                items,
                spans,
            };
        }
    }

    /// Every solid whose bounds reach into `lo..hi` (x and y, the land's frame) by their
    /// buckets, each once, bucket by bucket from the south-west.
    fn each(&self, lo: [f32; 2], hi: [f32; 2], mut visit: impl FnMut(usize)) {
        if self.cells.is_empty() {
            return;
        }
        let bx0 = floor(lo[0] * self.per).max(self.x0);
        let by0 = floor(lo[1] * self.per).max(self.y0);
        let bx1 = floor(hi[0] * self.per).min(self.x0 + self.w - 1);
        let by1 = floor(hi[1] * self.per).min(self.y0 + self.h - 1);
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let [first, count] = self.cells[((y - self.y0) * self.w + (x - self.x0)) as usize];
                for &k in &self.items[first as usize..(first + count) as usize] {
                    let s = self.spans[k as usize];
                    if x == s[0].max(bx0) && y == s[1].max(by0) {
                        visit(k as usize);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod prepared {
    use super::*;
    use crate::make;

    /// Houses, spires, walls and trunks over four tiles, some given twice (a solid on a
    /// tile's edge is in both files), in a shuffled order.
    fn solids() -> Vec<Solid> {
        let mut out = Vec::new();
        for k in 0..60 {
            let (x, y) = (
                (k * 977 % 30_000) as f64 - 15_000.0,
                (k * 1_543 % 30_000) as f64 - 15_000.0,
            );
            let yaw = (k * 37 % 360) as f64;
            let s = match k % 4 {
                0 => make::house([x, y], [160.0, 96.0], yaw, 0.0, 256.0, k % 8 == 0, 96.0),
                1 => make::spire([x, y], [64.0, 64.0], yaw, 0.0, 512.0),
                2 => make::block([x, y], [512.0, 16.0], yaw, -8.0, 128.0),
                _ => make::prism([x, y], 24.0, 7, yaw, 0.0, 300.0),
            };
            out.push(s.unwrap());
        }
        let twice: Vec<Solid> = out.iter().step_by(5).cloned().collect();
        out.extend(twice);
        out.reverse();
        out
    }

    fn parts(solids: Vec<Solid>) -> Parts {
        let tiles = [[-1, -1], [0, -1], [-1, 0], [0, 0]]
            .map(|at| {
                let data = TileData {
                    solids: solids.clone(),
                    ..TileData::default()
                };
                (Tile::flat(at, 16_384, 128, 0).unwrap(), data)
            })
            .to_vec();
        Parts {
            tiles,
            pieces: Vec::new(),
            zones: Vec::new(),
            waters: Vec::new(),
            places: Vec::new(),
        }
    }

    #[test]
    fn a_world_of_prepared_solids_is_the_world_of_the_solids_to_the_plane() {
        let solids = solids();
        let whole = LandWorld::from_parts(parts(solids.clone())).unwrap();
        let prepared: Vec<Prepared> = solids
            .iter()
            .cloned()
            .map(|s| Prepared::of(s).unwrap())
            .collect();
        let mut bare = parts(Vec::new());
        for (_, data) in &mut bare.tiles {
            data.solids.clear();
        }
        let ready = LandWorld::from_prepared(bare, prepared).unwrap();
        assert_eq!(whole.solids, ready.solids);
        assert_eq!(whole.brushes, ready.brushes);
        assert_eq!(whole.solids.len(), 60, "each solid once");
        assert_eq!(whole.kinds, ready.kinds);
    }

    #[test]
    fn a_solid_that_breaks_a_rule_is_not_prepared() {
        let mut s = make::block([0.0, 0.0], [64.0, 64.0], 0.0, 0.0, 128.0).unwrap();
        s.corners.truncate(2);
        assert!(Prepared::of(s).is_err());
    }
}
