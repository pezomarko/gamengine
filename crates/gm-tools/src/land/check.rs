//! `gm-tools land check DIR`: study W5's own checks (its reference's `diag.mjs` and
//! `edgecheck.mjs`) on what a land's directory holds: every tile read and of the smallest
//! step that holds it; neighbours that agree along every edge; no walkable way out of the
//! pair but the tunnel's notch; every spawn, post, sign and goal on walkable ground reached
//! from the fork; the roads' grades; the counts of W5 section 10. What is checked is read
//! from the files alone; what the specification fixes (the roads' lines, the fork, the
//! notch, the counts) comes from the land's inputs.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use glam::Vec3;
use gm_bsp::Entity;
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::file::{self, TileData};
use gm_land::land::{FileEntry, Manifest};
use gm_land::regions::zone_at;
use gm_land::tile::MAX_RISE;
use gm_land::{Ground, LandWorld, Parts, Piece, Scale, Tile};

use super::geom::{P, arcs, dist};
use super::ground::crossing;
use super::inputs::Inputs;

/// What the specification counts (W5 section 10), as this land carries it: one solid a house
/// (walls and gable), the civic buildings 4 solids for 7 boxes, eight stretches more of the
/// City's wall and eight of its parapet (docs/WORLD.md 15).
pub struct Counts {
    pub tiles: usize,
    pub solids: usize,
    pub unseen: usize,
    pub instances: [usize; 2],
    pub pieces: usize,
    pub zones: usize,
    pub waters: usize,
    pub areas: usize,
    pub signs: usize,
    pub goals: usize,
    pub spawns: usize,
    pub starts: usize,
    pub stalls: usize,
    pub props: usize,
}

pub const PAIR: Counts = Counts {
    tiles: 1482,
    // 1,552 houses, 255 + 255 of the wall, 20 towers, 12 + 6 of the gates, 141 landmarks,
    // 227 of the test's edge, 227 rocks.
    solids: 2695,
    // 14,085 trunks and 52 colliders of props.
    unseen: 14_137,
    instances: [13_433, 652],
    pieces: 1,
    zones: 2,
    waters: 15,
    areas: 19,
    signs: 13,
    goals: 3,
    spawns: 31,
    starts: 1,
    stalls: 1,
    props: 66,
};

/// The steepest grade each road may have where it is built (W5 2.4: 8.9% designed on the North
/// Road, 7.8% to the West Pass, 10.6% to High Moor), within 30 m of the fork the junction's
/// 9.3% (where each node takes its nearest road's template), and a margin for the whole-unit
/// samples.
const GRADES: [(&str, f64); 3] = [
    ("road.north", 0.089),
    ("road.qhE", 0.078),
    ("road.qhW", 0.106),
];
const FORK_GRADE: f64 = 0.093;
const FORK_M: f64 = 30.0;
const GRADE_MARGIN: f64 = 0.003;
/// How far outside its zone's line a reached triangle may lie and be the line's own: the
/// plan's water gates stand 3.6 and 8.2 m off the wall's line (the river's control points),
/// and the strip of river between the line and a grille is the City's side of it.
const BY_THE_LINE_M: f64 = 12.0;
/// How many triangles outside the pair the flood finds before it stops: a way out is one.
const OUT_CAP: usize = 500;

/// Where a reached triangle lies.
enum Where {
    Inside,
    Notch,
    ByTheLine,
    Out([f64; 2]),
}

/// A floor's least upward normal (docs/WORLD.md 4, point 3).
const FLOOR: f32 = 0.7;
/// How high a body steps (18) and how high it gets its feet by a jump and a step (45.6 + 18):
/// a transition is open when a body's box clears what stands there at either height.
const LIFTS: [f32; 2] = [18.0, 64.0];

/// A land as read: its manifest, every tile with what its file holds, its pieces.
pub struct View {
    pub manifest: Manifest,
    pub tiles: Vec<(Tile, TileData, FileEntry)>,
    pub pieces: Vec<Piece>,
    pub places: Vec<Entity>,
    /// Tiles refused on reading, with why.
    pub refused: Vec<String>,
}

impl View {
    /// The land in a directory.
    pub fn open(dir: &Path) -> Result<View> {
        let land = gm_land::LandDir::open(dir)?;
        let mut tiles = Vec::new();
        let mut refused = Vec::new();
        for t in &land.manifest.tiles {
            match land.tile(t.at) {
                Ok(r) => tiles.push((r.tile, r.data, t.file)),
                Err(e) => refused.push(e.to_string()),
            }
        }
        let pieces = land
            .manifest
            .pieces
            .iter()
            .map(|p| land.piece(&p.name))
            .collect::<Result<Vec<_>, _>>()?;
        let places = land.manifest.entities()?;
        Ok(View {
            manifest: land.manifest,
            tiles,
            pieces,
            places,
            refused,
        })
    }

    /// A land's files as a writer makes them, read back from their bytes.
    #[cfg(test)]
    pub fn of_files(files: &[(String, Vec<u8>)]) -> Result<View> {
        let get = |path: &str| {
            files
                .iter()
                .find(|(p, _)| p == path)
                .map(|(_, b)| b.as_slice())
                .ok_or_else(|| anyhow!("no file {path}"))
        };
        let (manifest, _) = Manifest::from_bytes(get(gm_land::land::MANIFEST)?)?;
        let mut tiles = Vec::new();
        let mut refused = Vec::new();
        for t in &manifest.tiles {
            let bytes = get(&gm_land::land::tile_file(t.at))?;
            match file::read(bytes) {
                Ok(r) => tiles.push((r.tile, r.data, FileEntry::of(bytes))),
                Err(e) => refused.push(format!(
                    "The land's tile at column {}, row {} is refused. {e}",
                    t.at[0], t.at[1]
                )),
            }
        }
        let mut pieces = Vec::new();
        for p in &manifest.pieces {
            let [bsp, lit] = gm_land::land::piece_files(&p.name);
            let mut map = gm_bsp::Bsp::parse(get(&bsp)?)?;
            if p.lit.is_some() {
                map.attach_lit(get(&lit)?)?;
            }
            pieces.push(Piece::new(&p.name, map, p.offset, p.mins, p.maxs)?);
        }
        let places = manifest.entities()?;
        Ok(View {
            manifest,
            tiles,
            pieces,
            places,
            refused,
        })
    }
}

/// What a check found: lines to print and faults.
#[derive(Default)]
pub struct Report {
    pub lines: Vec<String>,
    pub faults: Vec<String>,
}

impl Report {
    fn say(&mut self, s: String) {
        self.lines.push(s);
    }

    fn fault(&mut self, s: String) {
        self.lines.push(format!("FAULT: {s}"));
        self.faults.push(s);
    }
}

/// The pair's tiles: those a node of every 16 m of which lies in Quarry Hills or the City.
fn pair_tiles(view: &View) -> Vec<[i32; 2]> {
    let zones = &view.manifest.zones;
    view.tiles
        .iter()
        .filter(|(t, _, _)| {
            let [cx, cy] = t.corner();
            let step = (t.spacing() * 4) as i64;
            (0..=t.side() as i64).step_by(step as usize).any(|b| {
                (0..=t.side() as i64)
                    .step_by(step as usize)
                    .any(|a| zone_at(zones, (cx + a) as f32, (cy + b) as f32).is_some())
            })
        })
        .map(|(t, _, _)| t.at())
        .collect()
}

/// Every check of the land against its inputs.
pub fn check(view: &View, inp: &Inputs, want: &Counts) -> Report {
    let mut r = Report::default();
    tiles(view, &mut r);
    let ground = match Ground::new(view.tiles.iter().map(|(t, _, _)| t.clone()).collect()) {
        Ok(g) => {
            r.say(format!(
                "seams: the {} tiles meet along every edge",
                view.tiles.len()
            ));
            Some(g)
        }
        Err(e) => {
            r.fault(format!("seams: {e}"));
            None
        }
    };
    counts(view, want, &mut r);
    if ground.is_none() {
        r.say("not checked: the way out, the places, the roads (the land does not meet)".into());
        return r;
    }
    let world = LandWorld::from_parts(Parts {
        tiles: view
            .tiles
            .iter()
            .map(|(t, d, _)| (t.clone(), d.clone()))
            .collect(),
        pieces: view.pieces.clone(),
        zones: view.manifest.zones.clone(),
        waters: view.manifest.waters.clone(),
        places: view.places.clone(),
    });
    let world = match world {
        Ok(w) => w,
        Err(e) => {
            r.fault(format!("world: {e}"));
            return r;
        }
    };
    if let Err(e) = reach(view, &world, inp, &mut r) {
        r.fault(format!("the way out: {e:#}"));
    }
    if let Err(e) = grades(&world, inp, &mut r) {
        r.fault(format!("roads: {e:#}"));
    }
    r
}

/// Every tile read, of the smallest step that holds it; their bytes.
fn tiles(view: &View, r: &mut Report) {
    for e in &view.refused {
        r.fault(e.clone());
    }
    let (mut half, mut wrong) = (0, Vec::new());
    for (t, _, _) in &view.tiles {
        let q = t.to_quarters();
        let rise =
            i64::from(*q.iter().max().unwrap_or(&0)) - i64::from(*q.iter().min().unwrap_or(&0));
        let needs = if rise > i64::from(MAX_RISE) {
            Scale::Half
        } else {
            Scale::Quarter
        };
        if t.scale() == Scale::Half {
            half += 1;
        }
        if t.scale() != needs {
            wrong.push(t.at());
        }
    }
    r.say(format!(
        "tiles: {} read, {} of half units, every rise within its step",
        view.tiles.len(),
        half
    ));
    for at in wrong {
        r.fault(format!(
            "the tile at column {}, row {} is not of the step that holds it",
            at[0], at[1]
        ));
    }
    let pair = pair_tiles(view);
    let (mut packed, mut raw) = ([0u64; 2], [0u64; 2]);
    for (t, d, f) in &view.tiles {
        let k = usize::from(!pair.contains(&t.at()));
        packed[k] += u64::from(f.bytes);
        raw[k] += raw_bytes(t, d);
    }
    r.say(format!(
        "bytes: the pair's {} tiles {} packed ({} raw), the bare land's {} tiles {} packed ({} raw)",
        pair.len(),
        packed[0],
        raw[0],
        view.tiles.len() - pair.len(),
        packed[1],
        raw[1]
    ));
}

/// A tile's sections' bytes before they are deflated.
pub fn raw_bytes(t: &Tile, d: &TileData) -> u64 {
    let bytes = file::write_with(t, d).unwrap_or_default();
    u64::from(u32::from_le_bytes([
        bytes[24], bytes[25], bytes[26], bytes[27],
    ])) + 28
}

/// The counts of W5 10.
fn counts(view: &View, want: &Counts, r: &mut Report) {
    let unseen = view
        .manifest
        .palette
        .iter()
        .position(|p| p.key == super::things::UNSEEN)
        .map(|k| k as u8);
    let mut solids: Vec<(gm_land::Solid, bool)> = Vec::new();
    let mut instances = [0usize; 2];
    for (_, d, _) in &view.tiles {
        for (k, s) in d.solids.iter().enumerate() {
            let hidden = d.looks.get(k).is_some_and(|l| Some(l.walls) == unseen);
            solids.push((s.clone(), hidden));
        }
        for i in &d.instances {
            if let Some(n) = instances.get_mut(usize::from(i.model)) {
                *n += 1;
            }
        }
    }
    solids.sort();
    solids.dedup();
    let shown = solids.iter().filter(|s| !s.1).count();
    let hidden = solids.len() - shown;
    let class = |c: &str| view.places.iter().filter(|e| e.classname() == c).count();
    let got = [
        ("tiles", view.tiles.len(), want.tiles),
        ("solids drawn as themselves", shown, want.solids),
        ("colliders of models (unseen)", hidden, want.unseen),
        ("pines", instances[0], want.instances[0]),
        ("broadleaves", instances[1], want.instances[1]),
        ("pieces", view.pieces.len(), want.pieces),
        ("zones", view.manifest.zones.len(), want.zones),
        ("bodies of water", view.manifest.waters.len(), want.waters),
        ("areas", class("gm_area"), want.areas),
        ("signs", class("gm_sign"), want.signs),
        ("goals", class("gm_goal"), want.goals),
        ("spawns", class("gm_spawn"), want.spawns),
        ("starts", class("info_player_start"), want.starts),
        ("stall grids", class("gm_stall_grid"), want.stalls),
        ("props", class("gm_prop"), want.props),
    ];
    let line: Vec<String> = got.iter().map(|(k, n, _)| format!("{n} {k}")).collect();
    r.say(format!("counts: {}", line.join(", ")));
    for (k, n, w) in got {
        if n != w {
            r.fault(format!("counts: {n} {k}, where W5 10 has {w}"));
        }
    }
}

/// The triangles of the ground, numbered over the land's tiles: tile, cell, upper.
struct Mesh<'a> {
    tiles: BTreeMap<[i32; 2], &'a Tile>,
    cells: i64,
    spacing: f32,
}

impl Mesh<'_> {
    /// A cell of the land, by its global column and row, and its tile.
    fn tile_of(&self, ci: i64, cj: i64) -> Option<(&Tile, u32, u32)> {
        let at = [
            ci.div_euclid(self.cells) as i32,
            cj.div_euclid(self.cells) as i32,
        ];
        let t = self.tiles.get(&at)?;
        Some((
            t,
            ci.rem_euclid(self.cells) as u32,
            cj.rem_euclid(self.cells) as u32,
        ))
    }

    /// Whether a triangle is ground a body stands on: a floor, or a hole (a piece's floor).
    fn walkable(&self, ci: i64, cj: i64, upper: bool) -> bool {
        match self.tile_of(ci, cj) {
            Some((t, i, j)) => t.is_hole(i, j) || t.normal(i, j, upper).z >= FLOOR,
            None => false,
        }
    }

    /// A point of a cell (`u`, `v` fractions of it) and the ground there on the triangle.
    fn at(&self, ci: i64, cj: i64, u: f32, v: f32) -> Vec3 {
        let (t, i, j) = self.tile_of(ci, cj).expect("a cell of the land");
        let [h00, h10, h01, h11] = t.cell_corners(i, j);
        let z = if u >= v {
            h00 + (h10 - h00) * u + (h11 - h10) * v
        } else {
            h00 + (h11 - h01) * u + (h01 - h00) * v
        };
        let s = self.spacing;
        Vec3::new((ci as f32 + u) * s, (cj as f32 + v) * s, z)
    }
}

/// The walkable triangles the flood of the land's check reached from the fork (`reach`).
pub struct Reached {
    c0: i64,
    r0: i64,
    w: i64,
    h: i64,
    spacing: f32,
    seen: Vec<bool>,
}

impl Reached {
    /// Whether a triangle of the land's cell under `(x, y)` is reached.
    pub fn at(&self, x: f32, y: f32) -> bool {
        let (ci, cj) = (
            (x / self.spacing).floor() as i64 - self.c0,
            (y / self.spacing).floor() as i64 - self.r0,
        );
        if ci < 0 || cj < 0 || ci >= self.w || cj >= self.h {
            return false;
        }
        let k = ((cj * self.w + ci) * 2) as usize;
        self.seen[k] || self.seen[k + 1]
    }
}

/// The land's check's flood alone: what it reaches from the fork.
pub fn reached(view: &View, world: &LandWorld, inp: &Inputs) -> Result<Reached> {
    reach(view, world, inp, &mut Report::default())
}

/// The flood of walkable triangles from the fork (W5's `edgecheck.mjs`), each step from a
/// triangle into its neighbour across their shared edge open unless a body's box, at a
/// step's height or a jump's over the ground, is stopped going from the one's middle to the
/// edge's middle and on to the other's. Cells reached outside Quarry Hills and the City must
/// lie by the tunnel's notch; every spawn, post, sign and goal must be on a reached cell.
fn reach(view: &View, world: &LandWorld, inp: &Inputs, r: &mut Report) -> Result<Reached> {
    let side = i64::from(view.manifest.side);
    let spacing = i64::from(view.manifest.spacing);
    let cells = side / spacing;
    let mesh = Mesh {
        tiles: view.tiles.iter().map(|(t, _, _)| (t.at(), t)).collect(),
        cells,
        spacing: spacing as f32,
    };
    // Where something stands that may stop a body: the bounds of every solid and piece, in
    // buckets of 16 cells.
    let bucket = 16 * spacing;
    let mut stands: BTreeMap<(i64, i64), ()> = BTreeMap::new();
    let mut mark = |lo: [f32; 2], hi: [f32; 2]| {
        let (x0, y0) = (
            (lo[0] as i64 - 48).div_euclid(bucket),
            (lo[1] as i64 - 48).div_euclid(bucket),
        );
        let (x1, y1) = (
            (hi[0] as i64 + 48).div_euclid(bucket),
            (hi[1] as i64 + 48).div_euclid(bucket),
        );
        for bx in x0..=x1 {
            for by in y0..=y1 {
                stands.insert((bx, by), ());
            }
        }
    };
    for s in world.solids() {
        let (lo, hi) = s.bounds_quarters();
        mark(
            [lo[0] as f32 / 4.0, lo[1] as f32 / 4.0],
            [hi[0] as f32 / 4.0, hi[1] as f32 / 4.0],
        );
    }
    for p in world.pieces() {
        let (lo, hi) = p.bounds();
        mark([lo[0], lo[1]], [hi[0], hi[1]]);
    }
    let near = |p: Vec3, q: Vec3| {
        let (x0, x1) = (p.x.min(q.x) as i64, p.x.max(q.x) as i64);
        let (y0, y1) = (p.y.min(q.y) as i64, p.y.max(q.y) as i64);
        (x0.div_euclid(bucket)..=x1.div_euclid(bucket)).any(|bx| {
            (y0.div_euclid(bucket)..=y1.div_euclid(bucket)).any(|by| stands.contains_key(&(bx, by)))
        })
    };
    let clear = |from: Vec3, to: Vec3| {
        LIFTS.iter().any(|lift| {
            let up = Vec3::Z * (lift + 24.0);
            let t = world.trace(Hull::Player, from + up, to + up);
            !t.start_solid && t.fraction >= 1.0
        })
    };
    // The cells of the land, from its south-west tile.
    let c0 = mesh.tiles.keys().map(|a| a[0]).min().unwrap_or(0) as i64 * cells;
    let r0 = mesh.tiles.keys().map(|a| a[1]).min().unwrap_or(0) as i64 * cells;
    let c1 = (mesh.tiles.keys().map(|a| a[0]).max().unwrap_or(0) as i64 + 1) * cells;
    let r1 = (mesh.tiles.keys().map(|a| a[1]).max().unwrap_or(0) as i64 + 1) * cells;
    let (w, h) = (c1 - c0, r1 - r0);
    let id =
        |ci: i64, cj: i64, up: bool| (((cj - r0) * w + (ci - c0)) * 2 + i64::from(up)) as usize;
    let mut seen = vec![false; (w * h * 2) as usize];
    // Where a triangle is, by its middle: in a zone, in the tunnel's notch (or by it: the
    // faces' walkable toes, W5 2.3), within a few metres of a zone's line (a cell the line
    // crosses can hold a triangle reached on either side of a thin barrier on the line, the
    // water gates' grilles), or out. Which zone holds a point is found row by row from each
    // outline's crossings (W5's scanline rule; a point within 1/256 of a line may fall the
    // other way than `regions::inside` puts it, which a triangle's middle never is here).
    let third = 1.0 / 3.0;
    let zones = &view.manifest.zones;
    let notch_x = inp.f64s(&["north_tunnel", "notch", "x_m"])?;
    let notch_y = inp.f64s(&["north_tunnel", "notch", "y_m"])?;
    let outlines: Vec<Vec<P>> = zones
        .iter()
        .map(|z| {
            z.outline
                .iter()
                .map(|p| [f64::from(p[0]), f64::from(p[1])])
                .collect()
        })
        .collect();
    let rows: Vec<Vec<Vec<f64>>> = (r0..r1)
        .flat_map(|cj| [false, true].map(move |up| (cj, up)))
        .map(|(cj, up)| {
            let v = if up { 2.0 * third } else { third };
            let y = f64::from((cj as f32 + v) * mesh.spacing);
            outlines
                .iter()
                .map(|o| super::geom::crossings(o, y))
                .collect()
        })
        .collect();
    let place = |ci: i64, cj: i64, up: bool| -> Where {
        let (u, v) = if up {
            (third, 2.0 * third)
        } else {
            (2.0 * third, third)
        };
        let (x, y) = (
            (ci as f32 + u) * mesh.spacing,
            (cj as f32 + v) * mesh.spacing,
        );
        let row = &rows[((cj - r0) * 2 + i64::from(up)) as usize];
        if row
            .iter()
            .any(|xs| xs.partition_point(|&c| c < f64::from(x)) % 2 == 1)
        {
            return Where::Inside;
        }
        let (mx, my) = (f64::from(x) / 32.0, f64::from(y) / 32.0);
        if mx >= notch_x[0] - 8.0
            && mx <= notch_x[1] + 8.0
            && my >= notch_y[0] - 8.0
            && my <= notch_y[1] + 8.0
        {
            Where::Notch
        } else if zones
            .iter()
            .any(|z| z.distance(x, y) <= BY_THE_LINE_M * 32.0)
        {
            Where::ByTheLine
        } else {
            Where::Out([mx, my])
        }
    };
    let fork = [-75.0f32 * 32.0, 2550.0 * 32.0];
    let (fi, fj) = (
        (fork[0] / mesh.spacing).floor() as i64,
        (fork[1] / mesh.spacing).floor() as i64,
    );
    let mut stack = vec![(fi, fj, false)];
    seen[id(fi, fj, false)] = true;
    let (mut inside, mut by_notch, mut by_line, mut out) = (1usize, 0usize, 0usize, Vec::new());
    // A triangle's middle; the middles of its three edges and the triangle across each.
    'flood: while let Some((ci, cj, up)) = stack.pop() {
        let mid = if up {
            mesh.at(ci, cj, third, 2.0 * third)
        } else {
            mesh.at(ci, cj, 2.0 * third, third)
        };
        let next: [(f32, f32, i64, i64, bool); 3] = if up {
            [
                (0.5, 0.5, ci, cj, false),
                (0.5, 1.0, ci, cj + 1, false),
                (0.0, 0.5, ci - 1, cj, false),
            ]
        } else {
            [
                (0.5, 0.5, ci, cj, true),
                (0.5, 0.0, ci, cj - 1, true),
                (1.0, 0.5, ci + 1, cj, true),
            ]
        };
        for (u, v, ni, nj, nup) in next {
            if ni < c0 || nj < r0 || ni >= c1 || nj >= r1 || seen[id(ni, nj, nup)] {
                continue;
            }
            if !mesh.walkable(ni, nj, nup) {
                continue;
            }
            let edge = mesh.at(ci, cj, u, v);
            let there = if nup {
                mesh.at(ni, nj, third, 2.0 * third)
            } else {
                mesh.at(ni, nj, 2.0 * third, third)
            };
            if near(mid, there) && !(clear(mid, edge) && clear(edge, there)) {
                continue;
            }
            seen[id(ni, nj, nup)] = true;
            match place(ni, nj, nup) {
                Where::Inside => inside += 1,
                Where::Notch => by_notch += 1,
                Where::ByTheLine => by_line += 1,
                Where::Out(p) => {
                    out.push(p);
                    // A way out is one: the flood stops when it has found enough of one.
                    if out.len() >= OUT_CAP {
                        break 'flood;
                    }
                }
            }
            stack.push((ni, nj, nup));
        }
    }
    let leaked = out.len() >= OUT_CAP;
    r.say(format!(
        "the way out: from the fork {inside} triangles reached in Quarry Hills and the City, \
         {by_notch} in the tunnel's notch, {by_line} within {BY_THE_LINE_M} m of a zone's line \
         (the south water gate's grille stands 3.6 m outside it), {}{} anywhere else",
        out.len(),
        if leaked {
            " (the flood stopped there)"
        } else {
            ""
        }
    ));
    if !out.is_empty() {
        let first: Vec<String> = out
            .iter()
            .take(5)
            .map(|p| format!("({:.0}, {:.0} m)", p[0], p[1]))
            .collect();
        r.fault(format!(
            "the way out: {} triangles outside the pair are reached, first {}",
            out.len(),
            first.join(", ")
        ));
    }
    let reached = Reached {
        c0,
        r0,
        w,
        h,
        spacing: mesh.spacing,
        seen,
    };
    if leaked {
        r.say("not checked: the places (the flood stopped at a way out)".into());
        return Ok(reached);
    }
    let seen = &reached.seen;
    // Every spawn, post, sign and goal on a reached cell, or by one.
    let mut missed = Vec::new();
    let mut checked = 0;
    for e in &view.places {
        let class = e.classname();
        let post = class == "gm_prop" && e.get("model") == Some("sign_post");
        if !(post || ["gm_spawn", "info_player_start", "gm_sign", "gm_goal"].contains(&class)) {
            continue;
        }
        let Some(o) = e.origin() else { continue };
        checked += 1;
        let (ci, cj) = (
            (o.x / mesh.spacing).floor() as i64,
            (o.y / mesh.spacing).floor() as i64,
        );
        let ok = (-1..=1).any(|a| {
            (-1..=1).any(|b| {
                let (i, j) = (ci + a, cj + b);
                i >= c0
                    && j >= r0
                    && i < c1
                    && j < r1
                    && (seen[id(i, j, false)] || seen[id(i, j, true)])
            })
        });
        if !ok {
            missed.push(format!("{class} at {} {} {}", o.x, o.y, o.z));
        }
    }
    r.say(format!(
        "places: {} of {checked} spawns, posts, signs and goals on ground reached from the fork",
        checked - missed.len()
    ));
    for m in missed {
        r.fault(format!("places: no body walks from the fork to the {m}"));
    }
    Ok(reached)
}

/// The roads' grades where they are built (W5 2.4, `diag.mjs` 5): along each road's line,
/// between its samples more than 3 m apart, on the land's ground; at least two cells inside
/// Quarry Hills, the road to the West Pass two cells short of the test's edge. (Where a road
/// meets the zone's line its cell holds formed and unformed nodes: W5's own `diag.mjs`
/// finds 20.1% at the West Pass gate and 13.0% past the beck there; its table's grades are
/// the roads' own.)
fn grades(world: &LandWorld, inp: &Inputs, r: &mut Report) -> Result<()> {
    let qh = world
        .zones()
        .iter()
        .position(|z| z.key == "quarry_hills")
        .ok_or_else(|| anyhow!("the land has no zone quarry_hills"))?;
    let pass = crossing(&inp.pts("road.qhE")?, &inp.pts("border.qh_mv")?)
        .ok_or_else(|| anyhow!("road.qhE does not cross border.qh_mv"))?;
    let mut said = Vec::new();
    let fork = [-75.0, 2550.0];
    for (id, designed) in GRADES {
        let pts = inp.pts(id)?;
        let s = arcs(&pts);
        let ground = |p: P| {
            world
                .ground_at((p[0] * 32.0) as f32, (p[1] * 32.0) as f32)
                .map(|g| g.height)
        };
        let inside = |p: P| {
            world
                .zone_at((p[0] * 32.0) as f32, (p[1] * 32.0) as f32)
                .is_some_and(|z| z.zone == qh && z.distance > 8.0 * 32.0)
        };
        let (mut steepest, mut at, mut over) = (0.0f64, [0.0, 0.0], 0.0f64);
        for k in 1..pts.len() {
            let (a, b) = (pts[k - 1], pts[k]);
            if !inside(a) || !inside(b) || (id == "road.qhE" && s[k] > pass.1 - 8.0) {
                continue;
            }
            let (Some(za), Some(zb)) = (ground(a), ground(b)) else {
                continue;
            };
            let ds = dist(a, b);
            let g = (f64::from(zb) - f64::from(za)).abs() / 32.0 / ds;
            if ds <= 3.0 {
                continue;
            }
            if g > steepest {
                steepest = g;
                at = b;
            }
            let most = if dist(a, fork) < FORK_M || dist(b, fork) < FORK_M {
                FORK_GRADE
            } else {
                designed
            };
            if g > most + GRADE_MARGIN && g - most > over {
                over = g - most;
                r.fault(format!(
                    "roads: {id} rises {:.1}% at ({:.0}, {:.0} m), where W5 2.4 has {:.1}% at most",
                    g * 100.0,
                    b[0],
                    b[1],
                    most * 100.0
                ));
            }
        }
        said.push(format!(
            "{id} {:.1}% at ({:.0}, {:.0} m)",
            steepest * 100.0,
            at[0],
            at[1]
        ));
    }
    r.say(format!("roads: the steepest grades {}", said.join("; ")));
    Ok(())
}

/// `gm-tools land check DIR`.
pub fn run(dir: &Path, inputs: &Path) -> Result<()> {
    let t0 = std::time::Instant::now();
    let inp = Inputs::load(inputs)?;
    let view = View::open(dir).with_context(|| format!("reading the land in {}", dir.display()))?;
    let report = check(&view, &inp, &PAIR);
    for l in &report.lines {
        println!("land check: {l}");
    }
    println!("land check: {:.1} s", t0.elapsed().as_secs_f64());
    if !report.faults.is_empty() {
        anyhow::bail!(
            "{} things are wrong with the land in {}",
            report.faults.len(),
            dir.display()
        );
    }
    Ok(())
}
