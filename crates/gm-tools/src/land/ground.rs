//! The ground of the land (study W5 section 2, in its order, 2.9): the concept's 64 m heights
//! with the pits filled back in, Catmull-Rom to every 4 m node, the small relief, then the
//! pits, the spoil heaps, the roads of Quarry Hills, the tunnel's notch, the river, the City's
//! level areas, its main streets and the North Gate's pad; at the end each node is rounded to
//! the step of its tile. Heights are metres in f64 `+ - * /` and `sqrt` with `floor`,
//! `round`, `min` and `max`; the noise is integer. This is W5's reference implementation
//! (`reference/ground.mjs`) rule for rule, over the whole sheet: outside the pair only the
//! natural ground, the relief and the river's channel touch it (W5 1.2, the bare land).

use anyhow::{Result, anyhow, bail};
use gm_land::noise::{ONE, ValueNoise};

use super::geom::{
    Indexed, Near, P, SegIndex, along, arcs, bounds, crossings, dist, in_poly, point_at,
};
use super::inputs::{Grid64, Inputs};

/// What shaped a node, as the reference names them (check-heights.csv's `shaped_by`).
pub mod shaped {
    pub const NATURAL: u8 = 0;
    pub const PIT: u8 = 1;
    pub const HEAP: u8 = 2;
    pub const ROAD: u8 = 3;
    pub const NOTCH: u8 = 4;
    pub const RIVER: u8 = 5;
    pub const AREA: u8 = 6;
    pub const STREET: u8 = 7;
    pub const PAD: u8 = 8;
}

/// The nodes of the sheet: every 4 m over the tiles whose corners lie on the concept's grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// The south-west node, metres.
    pub x0: f64,
    pub y0: f64,
    /// Nodes east and north.
    pub w: usize,
    pub h: usize,
    /// Metres between nodes.
    pub step: f64,
    /// Metres a tile's side.
    pub tile: f64,
    /// The first and last tile column and row.
    pub columns: [i32; 2],
    pub rows: [i32; 2],
}

impl Sheet {
    pub fn x(&self, i: usize) -> f64 {
        self.x0 + i as f64 * self.step
    }

    pub fn y(&self, j: usize) -> f64 {
        self.y0 + j as f64 * self.step
    }

    pub fn idx(&self, i: usize, j: usize) -> usize {
        j * self.w + i
    }

    /// The node of a point that lies on the grid, if it is on the sheet.
    #[cfg(test)]
    pub fn node(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        let (fi, fj) = ((x - self.x0) / self.step, (y - self.y0) / self.step);
        let (i, j) = (fi.round(), fj.round());
        ((i - fi).abs() < 1e-9 && (j - fj).abs() < 1e-9 && i >= 0.0 && j >= 0.0)
            .then_some((i as usize, j as usize))
            .filter(|&(i, j)| i < self.w && j < self.h)
    }

    /// The nodes of a box (metres: west, east, south, north) on the sheet, as the reference's
    /// `forBox`: from the first node at or after its west and south edges to the last at or
    /// before its east and north ones.
    pub fn nodes_in(&self, bb: [f64; 4]) -> Option<([usize; 2], [usize; 2])> {
        let lo = |v: f64, o: f64| ((v - o) / self.step).ceil().max(0.0);
        let hi = |v: f64, o: f64, n: usize| ((v - o) / self.step).floor().min(n as f64 - 1.0);
        let (i0, i1) = (lo(bb[0], self.x0), hi(bb[1], self.x0, self.w));
        let (j0, j1) = (lo(bb[2], self.y0), hi(bb[3], self.y0, self.h));
        (i0 <= i1 && j0 <= j1).then_some(([i0 as usize, i1 as usize], [j0 as usize, j1 as usize]))
    }

    /// The nodes per tile side.
    pub fn per_tile(&self) -> usize {
        (self.tile / self.step).round() as usize
    }
}

/// A road of Quarry Hills or a main street, as the formations read it.
pub struct Route {
    pub pts: Vec<P>,
    pub s: Vec<f64>,
    /// Its profile at each point (the plan's heights carried along by length).
    pub v: Vec<f64>,
    /// Each control point's sample.
    pub at: Vec<usize>,
    /// Half its width, and half its formation (width and shoulders).
    pub half: f64,
    pub formation: f64,
}

/// The river: its line, the designed surface along it, and each point's reach level.
pub struct River {
    pub pts: Vec<P>,
    pub design: Vec<f64>,
    pub reach_of: Vec<f64>,
    /// Each control point's sample.
    pub at: Vec<usize>,
    pub index: SegIndex,
    pub half: f64,
    pub quay: f64,
    pub depth: f64,
    pub freeboard: f64,
    pub bank: f64,
    /// The reaches: from and to control point, level (m).
    pub reaches: Vec<(usize, usize, f64)>,
    /// Each reach's first sample: its from point's, but where a weir moved off a grille.
    pub begin: Vec<usize>,
}

/// How far out of the City a weir at a water gate moves along the river (the architect's
/// rule of 2026-12-24, docs/WORLD.md 15: no weir stands under a grille): the gate's arch is
/// 2 m thick either side of its grille and its towers 6 m, so the City's reach runs under
/// all three and the fall stands 2 m beyond the towers.
const WEIR_OUT_M: f64 = 8.0;

impl River {
    /// The level of the water at the nearest point of the line, as the reference takes it: of
    /// the segment's nearer end.
    pub fn level(&self, n: &Near) -> f64 {
        if n.t < 0.5 {
            self.reach_of[n.k]
        } else {
            self.reach_of[n.k + 1]
        }
    }

    pub fn design_at(&self, n: &Near) -> f64 {
        self.design[n.k] + (self.design[n.k + 1] - self.design[n.k]) * n.t
    }
}

/// A spoil heap: its centre and the radius of its foot.
#[derive(Clone, Copy, Debug)]
pub struct Heap {
    pub at: P,
    pub base_radius: f64,
}

/// The ground of the sheet, before it is rounded to its tiles' steps.
pub struct Ground {
    pub sheet: Sheet,
    /// The final ground in metres.
    pub z: Vec<f64>,
    /// What shaped each node last (`shaped`).
    pub tag: Vec<u8>,
    /// Each node's zone, an index of the plan's zones, or -1.
    pub zone: Vec<i8>,
    pub roads: Vec<Route>,
    pub streets: Vec<Route>,
    /// Each main street's profile: its control points as (length along, height), the
    /// square's and the pad's edges among them.
    pub street_profiles: Vec<Vec<(f64, f64)>>,
    pub river: River,
    pub heaps: Vec<Heap>,
    /// The concept's grid with the pits filled back in.
    pub grid: Grid64,
    /// The zone indices of Quarry Hills and the City.
    pub qh: i8,
    pub city: i8,
    /// Each node's natural ground (2.1), and with the small relief (2.2): what the rules
    /// that come after the pair's read (the valley's terraces and Ridge Wood's shelf).
    pub natural: Vec<f64>,
    pub relieved: Vec<f64>,
    /// With the six zones (docs/WORLD.md 17): each node's distance from the line of the road
    /// whose formation holds it (NaN: none) and that road (its index in `six_roads` and 1);
    /// empty in the pair's and the first build.
    pub road_at: Vec<f32>,
    pub road_of: Vec<u8>,
    /// With the six zones: their roads as formed and the road bridges' decks.
    pub six_roads: Option<super::six::ground::Roads>,
}

/// A bank of the formation template (2.3): fill at `fill` run a rise, cut at `cut`.
#[derive(Clone, Copy, Debug)]
pub struct Banks {
    pub fill: f64,
    pub cut: f64,
}

impl Banks {
    /// The ground `e` metres outside a formation whose edge is at `level`.
    pub fn clamp(&self, z: f64, level: f64, e: f64) -> f64 {
        z.max(level - e / self.fill).min(level + e / self.cut)
    }
}

/// A cut-only face (2.3): the allowed height over the level `e` metres outside the line.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub toe: f64,
    pub toe_run: f64,
    pub rise: f64,
}

impl Face {
    pub fn over(&self, e: f64) -> f64 {
        if e <= self.toe * self.toe_run {
            e / self.toe_run
        } else {
            self.toe + self.rise * (e - self.toe * self.toe_run)
        }
    }
}

/// The 64 m grid with the pits filled back in (2.1, step 2): 12 m for the rim, 12 more inside
/// step 1 and 12 more inside step 2, put back on every node inside a quarry's rim by the
/// concept's scanline rule, farther than 40 m from the three roads of Quarry Hills.
fn natural_grid(inp: &Inputs) -> Result<Grid64> {
    let mut g = inp.grid.clone();
    // The rule's numbers are in params.toml's text (`pits_filled_back`): 12 m a step, roads
    // within 40 m kept, found within 60 m.
    const STEP_M: f64 = 12.0;
    const KEEP_M: f64 = 40.0;
    let mut near_road = vec![false; g.nx * g.ny];
    for id in ["road.north", "road.qhE", "road.qhW"] {
        let pts = inp.pts(id)?;
        for d in near_field64(&g, &pts, 60.0).iter().enumerate() {
            if *d.1 < KEEP_M {
                near_road[d.0] = true;
            }
        }
    }
    for k in 0..4 {
        let rim = raster64(&g, &inp.pts(&format!("quarry.{k}"))?);
        let s1 = raster64(&g, &inp.pts(&format!("quarry.{k}.step1"))?);
        let s2 = raster64(&g, &inp.pts(&format!("quarry.{k}.step2"))?);
        for n in 0..g.z.len() {
            if rim[n] && !near_road[n] {
                g.z[n] += STEP_M * (1.0 + f64::from(u8::from(s1[n])) + f64::from(u8::from(s2[n])));
            }
        }
    }
    Ok(g)
}

/// The 64 m nodes inside an outline, by the concept's scanline rule.
fn raster64(g: &Grid64, poly: &[P]) -> Vec<bool> {
    let mut m = vec![false; g.nx * g.ny];
    for j in 0..g.ny {
        let xs = crossings(poly, g.y(j));
        for pair in xs.chunks(2) {
            if pair.len() < 2 {
                continue;
            }
            let i0 = ((pair[0] - g.x0) / g.step).ceil().max(0.0) as usize;
            let i1 = ((pair[1] - g.x0) / g.step).floor().min(g.nx as f64 - 1.0);
            if i1 < 0.0 {
                continue;
            }
            for i in i0..=i1 as usize {
                m[j * g.nx + i] = true;
            }
        }
    }
    m
}

/// Each 64 m node's distance to a polyline, where it is within `reach` (else infinite).
fn near_field64(g: &Grid64, pl: &[P], reach: f64) -> Vec<f64> {
    let mut d = vec![f64::INFINITY; g.nx * g.ny];
    for k in 0..pl.len() - 1 {
        let (a, b) = (pl[k], pl[k + 1]);
        let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = vx * vx + vy * vy;
        let clampi = |v: f64, n: usize| v.max(0.0).min(n as f64 - 1.0) as usize;
        let i0 = clampi(((a[0].min(b[0]) - reach - g.x0) / g.step).floor(), g.nx);
        let i1 = clampi(((a[0].max(b[0]) + reach - g.x0) / g.step).ceil(), g.nx);
        let j0 = clampi(
            ((g.y_north - a[1].max(b[1]) - reach) / g.step).floor(),
            g.ny,
        );
        let j1 = clampi(((g.y_north - a[1].min(b[1]) + reach) / g.step).ceil(), g.ny);
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (x, y) = (g.x(i), g.y(j));
                let t = if l2 == 0.0 {
                    0.0
                } else {
                    (((x - a[0]) * vx + (y - a[1]) * vy) / l2).clamp(0.0, 1.0)
                };
                let (dx, dy) = (x - a[0] - t * vx, y - a[1] - t * vy);
                let dd = (dx * dx + dy * dy).sqrt();
                let n = j * g.nx + i;
                if dd <= reach && dd < d[n] {
                    d[n] = dd;
                }
            }
        }
    }
    d
}

/// Catmull-Rom (Keys, a = -0.5) through four values at `t` of the way from the second to the
/// third, in the reference's order of operations.
fn cr(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    p1 + 0.5
        * t
        * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
}

/// The separable bicubic of the 64 m grid at a point (2.1, step 3).
pub fn bicubic(g: &Grid64, x: f64, y: f64) -> f64 {
    let (fx, fy) = ((x - g.x0) / g.step, (g.y_north - y) / g.step);
    let i = (fx.floor() as i64).clamp(1, g.nx as i64 - 3) as usize;
    let j = (fy.floor() as i64).clamp(1, g.ny as i64 - 3) as usize;
    let (tx, ty) = (fx - i as f64, fy - j as f64);
    let r: Vec<f64> = (0..4)
        .map(|m| {
            let jj = j + m - 1;
            cr(
                g.at(i - 1, jj),
                g.at(i, jj),
                g.at(i + 1, jj),
                g.at(i + 2, jj),
                tx,
            )
        })
        .collect();
    cr(r[0], r[1], r[2], r[3], ty)
}

/// A closed line's points with its first again at its end (once).
fn ring(mut pts: Vec<P>) -> Vec<P> {
    if pts.first() != pts.last() {
        pts.push(pts[0]);
    }
    pts
}

impl Ground {
    /// The ground with the six zones' rules at their places in W8's order (2.16; the hollow
    /// fill, last, is the caller's: after the valley's water, `six::ground::fill_hollows`).
    pub fn build_with(inp: &Inputs, six: Option<&super::six::Six>) -> Result<Ground> {
        let sheet = sheet(inp)?;
        let grid = natural_grid(inp)?;
        let n = sheet.w * sheet.h;
        let mut natural = vec![0.0; n];
        for j in 0..sheet.h {
            for i in 0..sheet.w {
                natural[sheet.idx(i, j)] = bicubic(&grid, sheet.x(i), sheet.y(j));
            }
        }
        // The zones, the first in the plan's order winning, by the scanline rule.
        let mut zone = vec![-1i8; n];
        for (zk, (id, _)) in inp.zone_order.iter().enumerate() {
            let poly = inp.zone(id)?;
            for j in 0..sheet.h {
                for pair in crossings(poly, sheet.y(j)).chunks(2) {
                    if pair.len() < 2 {
                        continue;
                    }
                    let i0 = ((pair[0] - sheet.x0) / sheet.step).ceil().max(0.0) as usize;
                    let i1 = ((pair[1] - sheet.x0) / sheet.step)
                        .floor()
                        .min(sheet.w as f64 - 1.0);
                    if i1 < 0.0 {
                        continue;
                    }
                    for i in i0..=i1 as usize {
                        let k = sheet.idx(i, j);
                        if zone[k] < 0 {
                            zone[k] = zk as i8;
                        }
                    }
                }
            }
        }
        let qh = inp.zone_index("qh")? as i8;
        let city = inp.zone_index("city")? as i8;
        // The small relief (2.2), outside the City, fading to nothing at its wall line.
        let relief_seed = inp.i64(&["ground", "relief", "seed"])? as u64;
        let period = inp.i64(&["ground", "relief", "period_u"])? as u32;
        let octaves = inp.i64(&["ground", "relief", "octaves"])? as u32;
        let amp = inp.f64(&["ground", "relief", "amplitude_m"])?;
        let fade = inp.f64(&["ground", "relief", "wall_fade_m"])?;
        let noise = ValueNoise::new(relief_seed);
        let wall = SegIndex::new(vec![Indexed::new(inp.pts("wall")?, 40.0)]);
        let edges = match six {
            Some(_) => Some(super::six::ground::Edges::new(inp)?),
            None => None,
        };
        let mut z = natural.clone();
        for j in 0..sheet.h {
            for i in 0..sheet.w {
                let k = sheet.idx(i, j);
                if zone[k] == city {
                    continue;
                }
                let (x, y) = (sheet.x(i), sheet.y(j));
                let (xu, yu) = ((x * 32.0).round() as i64, (y * 32.0).round() as i64);
                let mut r = amp * noise.fractal(xu, yu, period, octaves) as f64 / ONE as f64;
                if let Some(q) = wall.one(x, y) {
                    r *= (q.d / fade).min(1.0);
                }
                // W8 2.2: the relief fades at the water and the gorge, and on low ground.
                if let (Some(six), Some(ed)) = (six, &edges) {
                    r *= ed.relief_fade(x, y, zone[k] >= 0);
                    if zone[k] >= 0 {
                        r *= super::six::ground::relief_low(six, natural[k])?;
                    }
                }
                z[k] += r;
            }
        }
        let banks = Banks {
            fill: inp.f64(&["ground", "banks", "fill_run_per_rise"])?,
            cut: inp.f64(&["ground", "banks", "cut_run_per_rise"])?,
        };
        let face = Face {
            toe: inp.f64(&["ground", "face", "toe_height_m"])?,
            toe_run: inp.f64(&["ground", "face", "toe_run_per_rise"])?,
            rise: inp.f64(&["ground", "face", "face_rise_per_run"])?,
        };
        let face_reach = inp.f64(&["ground", "face", "face_reach_m"])?;
        let mut tag = vec![shaped::NATURAL; n];
        let relieved = z.clone();
        let mut g = Ground {
            sheet,
            z,
            tag: Vec::new(),
            zone,
            roads: Vec::new(),
            streets: Vec::new(),
            street_profiles: Vec::new(),
            river: river(inp)?,
            heaps: Vec::new(),
            grid,
            qh,
            city,
            natural,
            relieved,
            road_at: Vec::new(),
            road_of: Vec::new(),
            six_roads: None,
        };
        g.pits(inp, face, face_reach, &mut tag)?;
        g.heaps(inp, &mut tag)?;
        let Some(six) = six else {
            g.roads(inp, banks, &mut tag, true)?;
            g.notch(inp, face, &mut tag)?;
            g.channel(banks, &mut tag, None)?;
            g.areas(inp, banks, &mut tag)?;
            g.main_streets(inp, banks, &mut tag, None)?;
            g.pad(inp, banks, &mut tag)?;
            g.tag = tag;
            return Ok(g);
        };
        // The six zones' rules at their places (W8 2.16); the rules read and write the tags
        // as they go, as the reference's do.
        use super::six::ground as sg;
        let ed = edges.ok_or_else(|| anyhow!("the six zones' edges"))?;
        g.tag = tag;
        sg::before_roads(&mut g, inp, six)?;
        let mut tag = std::mem::take(&mut g.tag);
        // W5's three roads as routes (the pair's kinds and checks read them); every road is
        // formed by the six zones' template, the nearest winning.
        g.roads(inp, banks, &mut tag, false)?;
        g.tag = tag;
        let rs = sg::roads(inp, six)?;
        sg::apply_roads(&mut g, inp, six, &rs)?;
        g.six_roads = Some(rs);
        let mut tag = std::mem::take(&mut g.tag);
        g.notch(inp, face, &mut tag)?;
        g.tag = tag;
        sg::edges(&mut g, inp, six, &ed)?;
        sg::lake_and_tarn(&mut g, inp, six)?;
        let mut tag = std::mem::take(&mut g.tag);
        g.channel(banks, &mut tag, Some(six))?;
        g.tag = tag;
        sg::apply_channel(&mut g, &sg::stream_model(inp, six)?, sg::tag::STREAM);
        sg::apply_channel(&mut g, &sg::brook_model(inp, six)?, sg::tag::BROOK);
        let mut tag = std::mem::take(&mut g.tag);
        g.areas(inp, banks, &mut tag)?;
        g.tag = tag;
        sg::levels(&mut g, inp, six)?;
        let mut tag = std::mem::take(&mut g.tag);
        g.main_streets(inp, banks, &mut tag, Some(six))?;
        g.pad(inp, banks, &mut tag)?;
        g.tag = tag;
        sg::gate_pads(&mut g, six)?;
        Ok(g)
    }

    /// Each node of a box, with its index and place.
    fn each(&self, bb: [f64; 4], mut f: impl FnMut(usize, f64, f64)) {
        if let Some(([i0, i1], [j0, j1])) = self.sheet.nodes_in(bb) {
            for j in j0..=j1 {
                for i in i0..=i1 {
                    f(self.sheet.idx(i, j), self.sheet.x(i), self.sheet.y(j));
                }
            }
        }
    }

    /// The pits (2.6): three tiers cut into the slope, cut only, the spine of the North Road
    /// left standing through the Main Quarry.
    fn pits(&mut self, inp: &Inputs, face: Face, reach: f64, tag: &mut [u8]) -> Result<()> {
        let north = inp.pts("road.north")?;
        let north_s = arcs(&north);
        let control = inp.control("roads", "road.north")?;
        let profile = inp.f64s(&["roads", "road.north", "profile_m"])?;
        let (north_v, _) = along(&north, &north_s, &control, &profile)
            .ok_or_else(|| anyhow!("road.north's control points are off its line"))?;
        let spine = SegIndex::new(vec![Indexed::new(north, 80.0)]);
        let spine_half = inp.f64(&["quarries", "spine", "half_width_m"])?;
        let spine_side = inp.f64(&["quarries", "spine", "side_rise_per_run"])?;
        // params.toml's spine.top: "the road's profile + 1 m".
        const SPINE_OVER_M: f64 = 1.0;
        for k in 0..3 {
            let key = format!("quarry.{k}");
            let levels = [
                inp.f64(&["quarries", &key, "bench1_m"])?,
                inp.f64(&["quarries", &key, "bench2_m"])?,
                inp.f64(&["quarries", &key, "floor_m"])?,
            ];
            let curves = [
                inp.pts(&key)?,
                inp.pts(&format!("{key}.step1"))?,
                inp.pts(&format!("{key}.step2"))?,
            ];
            let idx: Vec<SegIndex> = curves
                .iter()
                .map(|c| SegIndex::new(vec![Indexed::new(ring(c.clone()), reach)]))
                .collect();
            let b = bounds(&curves[0]);
            let bb = [b[0] - reach, b[1] + reach, b[2] - reach, b[3] + reach];
            let mut cuts = Vec::new();
            self.each(bb, |n, x, y| {
                let mut p = f64::INFINITY;
                for t in 0..3 {
                    if in_poly(&curves[t], x, y) {
                        p = p.min(levels[t]);
                        continue;
                    }
                    if let Some(q) = idx[t].one(x, y) {
                        p = p.min(levels[t] + face.over(q.d));
                    }
                }
                if p == f64::INFINITY {
                    return;
                }
                if k == 0
                    && let Some(sp) = spine.one(x, y)
                {
                    let top =
                        north_v[sp.k] + (north_v[sp.k + 1] - north_v[sp.k]) * sp.t + SPINE_OVER_M;
                    let side = if sp.d <= spine_half {
                        f64::INFINITY
                    } else {
                        top - spine_side * (sp.d - spine_half)
                    };
                    p = p.max(side);
                }
                cuts.push((n, p));
            });
            for (n, p) in cuts {
                if p < self.z[n] {
                    self.z[n] = p;
                    tag[n] = shaped::PIT;
                }
            }
        }
        Ok(())
    }

    /// The spoil heaps (2.6): raise only, a flat top over the natural ground at the centre,
    /// sides 1 in 0.7.
    fn heaps(&mut self, inp: &Inputs, tag: &mut [u8]) -> Result<()> {
        // params.toml's [[heaps]]: "sides 1 in 0.7 (35 deg)".
        const SIDE: f64 = 0.7;
        let list = inp
            .param(&["heaps"])?
            .as_array()
            .ok_or_else(|| anyhow!("params.toml's heaps is not a list"))?
            .clone();
        for h in list {
            let num = |k: &str| {
                h.get(k)
                    .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)))
                    .ok_or_else(|| anyhow!("a heap has no {k}"))
            };
            let at = h
                .get("at_m")
                .and_then(|v| v.as_array())
                .and_then(|a| {
                    Some([
                        a.first()?.as_integer()? as f64,
                        a.get(1)?.as_integer()? as f64,
                    ])
                })
                .ok_or_else(|| anyhow!("a heap has no at_m"))?;
            let (hh, r) = (num("h_m")?, num("r_m")?);
            let top = bicubic(&self.grid, at[0], at[1]) + hh;
            let rb = r + hh / SIDE;
            self.heaps.push(Heap {
                at,
                base_radius: rb,
            });
            let mut raise = Vec::new();
            self.each(
                [at[0] - rb, at[0] + rb, at[1] - rb, at[1] + rb],
                |n, x, y| {
                    let d = dist([x, y], at);
                    raise.push((n, top - (d - r).max(0.0) * SIDE));
                },
            );
            for (n, v) in raise {
                if v > self.z[n] {
                    self.z[n] = v;
                    tag[n] = shaped::HEAP;
                }
            }
        }
        Ok(())
    }

    /// The roads of Quarry Hills (2.4): formations level across, profiles of the plan, the
    /// nearest road's template at each node, inside Quarry Hills only.
    fn roads(&mut self, inp: &Inputs, banks: Banks, tag: &mut [u8], form: bool) -> Result<()> {
        for id in ["road.north", "road.qhE", "road.qhW"] {
            let pts = inp.pts(id)?;
            let s = arcs(&pts);
            let control = inp.control("roads", id)?;
            let profile = inp.f64s(&["roads", id, "profile_m"])?;
            let (v, at) = along(&pts, &s, &control, &profile)
                .ok_or_else(|| anyhow!("{id}'s control points are off its line"))?;
            let w = inp.f64(&["roads", id, "width_m"])?;
            let sh = inp.f64(&["roads", id, "shoulder_m"])?;
            self.roads.push(Route {
                pts,
                s,
                v,
                at,
                half: w / 2.0,
                formation: w / 2.0 + sh,
            });
        }
        if !form {
            return Ok(());
        }
        let pad_level = inp.f64(&["city", "levels_m", "north_gate_pad", "level_m"])?;
        let pad_y = inp.f64s(&["city", "levels_m", "north_gate_pad", "y_m"])?;
        // The North Road is level at the pad's height to the pad's north edge, then runs
        // straight to its next control point's height there (2.4, "At the gate").
        let north = &self.roads[0];
        let pad_edge = north
            .pts
            .iter()
            .position(|p| p[1] >= pad_y[1])
            .map(|k| north.s[k])
            .ok_or_else(|| anyhow!("road.north never reaches the pad's north edge"))?;
        let next = (north.s[north.at[1]], north.v[north.at[1]]);
        // The West Pass road is built to the test's edge: the gate on the border (W5 1.3),
        // where the road crosses border.qh_mv, and 30 m on.
        let pass = crossing(&self.roads[1].pts, &inp.pts("border.qh_mv")?)
            .ok_or_else(|| anyhow!("road.qhE does not cross border.qh_mv"))?;
        let pass_s = pass.1 + 30.0;
        let index = SegIndex::new(
            self.roads
                .iter()
                .map(|r| Indexed::new(r.pts.clone(), r.formation + 60.0))
                .collect(),
        );
        let qh = self.qh;
        // Over Quarry Hills' bounds: W5 2.4 forms each road to the test's edge. (The
        // reference forms them in a box whose west edge, x -1,800 m, stops 24 m short of the
        // moor road's gate at -1,824 m.)
        let b = bounds(inp.zone("qh")?);
        let mut out = Vec::new();
        self.each(b, |n, x, y| out.push((n, x, y)));
        for (n, x, y) in out {
            if self.zone[n] != qh {
                continue;
            }
            let Some(q) = index.nearest(x, y) else {
                continue;
            };
            let rd = &self.roads[q.line];
            if q.line == 1 && q.s > pass_s {
                continue;
            }
            let mut h = rd.v[q.k] + (rd.v[q.k + 1] - rd.v[q.k]) * q.t;
            if q.line == 0 && q.s < next.0 {
                h = if q.s <= pad_edge {
                    pad_level
                } else {
                    pad_level + (next.1 - pad_level) * (q.s - pad_edge) / (next.0 - pad_edge)
                };
            }
            if q.d <= rd.formation {
                self.z[n] = h;
                tag[n] = shaped::ROAD;
                continue;
            }
            let z = banks.clamp(self.z[n], h, q.d - rd.formation);
            if z != self.z[n] {
                self.z[n] = z;
                if tag[n] == shaped::NATURAL {
                    tag[n] = shaped::ROAD;
                }
            }
        }
        Ok(())
    }

    /// The North Tunnel's notch (2.8): cut only, a level floor at the road's end, faces as a
    /// pit's on its sides and back.
    fn notch(&mut self, inp: &Inputs, face: Face, tag: &mut [u8]) -> Result<()> {
        let x = inp.f64s(&["north_tunnel", "notch", "x_m"])?;
        let y = inp.f64s(&["north_tunnel", "notch", "y_m"])?;
        let level = inp.f64(&["north_tunnel", "notch", "floor_m"])?;
        let mut cuts = Vec::new();
        self.each(
            [x[0] - 40.0, x[1] + 40.0, y[0] - 10.0, y[1] + 40.0],
            |n, px, py| {
                if py < y[0] {
                    return;
                }
                let ex = (x[0] - px).max(0.0).max(px - x[1]);
                let ey = (py - y[1]).max(0.0);
                let e = (ex * ex + ey * ey).sqrt();
                cuts.push((n, level + if e == 0.0 { 0.0 } else { face.over(e) }));
            },
        );
        for (n, p) in cuts {
            if p < self.z[n] {
                self.z[n] = p;
                tag[n] = shaped::NOTCH;
            }
        }
        Ok(())
    }

    /// The river's channel (2.7) all along the lower river: a level bed under each reach,
    /// stone banks up to the quays, the quays inside the City, then the template's banks.
    fn channel(
        &mut self,
        banks: Banks,
        tag: &mut [u8],
        six: Option<&super::six::Six>,
    ) -> Result<()> {
        // W8 2.7: outside the City the river is deep (its bed 2.5 m under each reach), but the
        // City's reaches (its control points 3 to 10: W13) keep W5's 0.9 m wherever they run;
        // the channel ends square at its mouth; its banks do not cut a road's formation.
        let deep = match six {
            Some(s) => Some(s.f64(&["water", "river_outside", "depth_m"])?),
            None => None,
        };
        let last = self.river.pts.len() - 2;
        let r = &self.river;
        let b = bounds(&r.pts);
        let reach = 60.0;
        let city = self.city;
        let mut set = Vec::new();
        self.each(
            [b[0] - reach, b[1] + reach, b[2] - reach, b[3] + reach],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        let city_levels: Vec<f64> = r
            .reaches
            .iter()
            .filter(|&&(a, b, _)| a >= 3 && b <= 10)
            .map(|&(_, _, l)| l)
            .collect();
        let road_at = std::mem::take(&mut self.road_at);
        for (n, x, y) in set {
            let Some(q) = r.index.one(x, y) else {
                continue;
            };
            if deep.is_some() && q.k == last && q.t >= 1.0 {
                continue;
            }
            let qy = r.design_at(&q) + r.freeboard;
            let level = r.level(&q);
            let in_city = self.zone[n] == city;
            let depth = match deep {
                Some(d) if !in_city && !city_levels.contains(&level) => d,
                _ => r.depth,
            };
            let bed = level - depth;
            if q.d <= r.half {
                let wb = r.half - r.bank * (qy - bed);
                self.z[n] = if q.d <= wb {
                    bed
                } else {
                    qy.min(bed + (q.d - wb) / r.bank)
                };
                tag[n] = shaped::RIVER;
                continue;
            }
            if in_city && q.d <= r.half + r.quay {
                self.z[n] = qy;
                tag[n] = shaped::RIVER;
                continue;
            }
            if road_at.get(n).is_some_and(|v| !v.is_nan()) {
                continue;
            }
            let e = q.d - r.half - if in_city { r.quay } else { 0.0 };
            if e < 0.0 {
                continue;
            }
            let z = banks.clamp(self.z[n], qy, e);
            if z != self.z[n] {
                self.z[n] = z;
                if tag[n] == shaped::NATURAL {
                    tag[n] = shaped::RIVER;
                }
            }
        }
        self.road_at = road_at;
        Ok(())
    }

    /// The City's level areas (2.5): the Great Square, the markets, the castle's court.
    fn areas(&mut self, inp: &Inputs, banks: Banks, tag: &mut [u8]) -> Result<()> {
        for (id, key) in [
            ("city.square", "city.square"),
            ("city.market", "city.market"),
            ("city.fish", "city.fish"),
            ("city.castle", "city.castle"),
        ] {
            let level = inp.f64(&["city", "levels_m", key])?;
            let poly = inp.pts(id)?;
            let idx = SegIndex::new(vec![Indexed::new(ring(poly.clone()), 40.0)]);
            let b = bounds(&poly);
            let mut set = Vec::new();
            self.each(
                [b[0] - 40.0, b[1] + 40.0, b[2] - 40.0, b[3] + 40.0],
                |n, x, y| {
                    set.push((n, x, y));
                },
            );
            for (n, x, y) in set {
                if in_poly(&poly, x, y) {
                    self.z[n] = level;
                    tag[n] = shaped::AREA;
                    continue;
                }
                let Some(q) = idx.one(x, y) else {
                    continue;
                };
                let z = banks.clamp(self.z[n], level, q.d);
                if z != self.z[n] {
                    self.z[n] = z;
                    if tag[n] == shaped::NATURAL {
                        tag[n] = shaped::AREA;
                    }
                }
            }
        }
        Ok(())
    }

    /// The four main streets (2.5): formations level across, each street's profile pulled to
    /// the square's level where its line meets the square (and North Street to the pad's),
    /// not over the river's channel.
    fn main_streets(
        &mut self,
        inp: &Inputs,
        banks: Banks,
        tag: &mut [u8],
        six: Option<&super::six::Six>,
    ) -> Result<()> {
        // W8 13.2: East, South and West Street are pulled to their gate's pad at the sill.
        let gates = match six {
            Some(s) => super::six::ground::gates(s)?,
            None => Vec::new(),
        };
        let square = inp.pts("city.square")?;
        let square_level = inp.f64(&["city", "levels_m", "city.square"])?;
        let pad_level = inp.f64(&["city", "levels_m", "north_gate_pad", "level_m"])?;
        let pad_y = inp.f64s(&["city", "levels_m", "north_gate_pad", "y_m"])?;
        let half = inp.f64(&["city", "streets", "main_width_m"])? / 2.0;
        let mut profiles = Vec::new();
        for id in ["street.north", "street.south", "street.east", "street.west"] {
            let pts = inp.pts(id)?;
            let s = arcs(&pts);
            let control = inp.control("streets", id)?;
            let hs = inp.f64s(&["city", "streets", id])?;
            let (v, at) = along(&pts, &s, &control, &hs)
                .ok_or_else(|| anyhow!("{id}'s control points are off its line"))?;
            let inside: Vec<bool> = pts.iter().map(|p| in_poly(&square, p[0], p[1])).collect();
            let mut cps: Vec<(f64, f64)> = at.iter().zip(&hs).map(|(&a, &h)| (s[a], h)).collect();
            if id == "street.north" {
                // It ends in the square: the first point inside it is the square's edge.
                let edge = inside
                    .iter()
                    .position(|&b| b)
                    .map(|k| s[k])
                    .ok_or_else(|| anyhow!("street.north never enters the square"))?;
                cps.retain(|c| c.0 < edge);
                cps.push((edge, square_level));
                let pe = pts
                    .iter()
                    .position(|p| p[1] <= pad_y[0])
                    .map(|k| s[k])
                    .unwrap_or(0.0);
                cps.retain(|c| c.0 > pe);
                cps.insert(0, (pe, pad_level));
            } else {
                // It starts in the square: the first point outside it is the square's edge.
                let edge = inside
                    .iter()
                    .position(|&b| !b)
                    .map(|k| s[k])
                    .ok_or_else(|| anyhow!("{id} never leaves the square"))?;
                cps.retain(|c| c.0 > edge);
                cps.insert(0, (edge, square_level));
            }
            if let Some(gt) = gates.iter().find(|g| g.street == id) {
                let r = gt.pad;
                let pe = pts
                    .iter()
                    .position(|p| p[0] >= r[0] && p[0] <= r[1] && p[1] >= r[2] && p[1] <= r[3])
                    .map_or(s[s.len() - 1], |k| s[k]);
                cps.retain(|c| c.0 < pe);
                cps.push((pe, gt.sill));
            }
            profiles.push(cps);
            self.streets.push(Route {
                pts,
                s,
                v,
                at,
                half,
                formation: half,
            });
        }
        let index = SegIndex::new(
            self.streets
                .iter()
                .map(|r| Indexed::new(r.pts.clone(), r.half + 40.0))
                .collect(),
        );
        let city = self.city;
        let mut set = Vec::new();
        self.each([-1560.0, 1560.0, -1560.0, 1530.0], |n, x, y| {
            set.push((n, x, y))
        });
        for (n, x, y) in set {
            if self.zone[n] != city {
                continue;
            }
            let Some(q) = index.nearest(x, y) else {
                continue;
            };
            if in_poly(&square, x, y) {
                continue;
            }
            if self
                .river
                .index
                .one(x, y)
                .is_some_and(|r| r.d <= self.river.half)
            {
                continue;
            }
            let h = profile_at(&profiles[q.line], q.s);
            let sd = &self.streets[q.line];
            if q.d <= sd.half {
                self.z[n] = h;
                tag[n] = shaped::STREET;
                continue;
            }
            let z = banks.clamp(self.z[n], h, q.d - sd.half);
            if z != self.z[n] {
                self.z[n] = z;
                if tag[n] == shaped::NATURAL {
                    tag[n] = shaped::STREET;
                }
            }
        }
        self.street_profiles = profiles;
        Ok(())
    }

    /// The North Gate's pad (2.5, 5.3): a level rectangle at the sill, the template's banks.
    fn pad(&mut self, inp: &Inputs, banks: Banks, tag: &mut [u8]) -> Result<()> {
        let level = inp.f64(&["city", "levels_m", "north_gate_pad", "level_m"])?;
        let x = inp.f64s(&["city", "levels_m", "north_gate_pad", "x_m"])?;
        let y = inp.f64s(&["city", "levels_m", "north_gate_pad", "y_m"])?;
        let mut set = Vec::new();
        self.each(
            [x[0] - 40.0, x[1] + 40.0, y[0] - 40.0, y[1] + 40.0],
            |n, px, py| {
                set.push((n, px, py));
            },
        );
        for (n, px, py) in set {
            let ex = (x[0] - px).max(0.0).max(px - x[1]);
            let ey = (y[0] - py).max(0.0).max(py - y[1]);
            let e = (ex * ex + ey * ey).sqrt();
            if e == 0.0 {
                self.z[n] = level;
                tag[n] = shaped::PAD;
                continue;
            }
            let z = banks.clamp(self.z[n], level, e);
            if z != self.z[n] {
                self.z[n] = z;
                if tag[n] == shaped::NATURAL {
                    tag[n] = shaped::PAD;
                }
            }
        }
        Ok(())
    }
}

/// A street's profile at length `s` along it: straight between its control points, level
/// before the first and after the last.
pub fn profile_at(cps: &[(f64, f64)], s: f64) -> f64 {
    if s <= cps[0].0 {
        return cps[0].1;
    }
    for c in 1..cps.len() {
        if s <= cps[c].0 {
            let (a, b) = (cps[c - 1], cps[c]);
            return a.1 + (b.1 - a.1) * (s - a.0) / (b.0 - a.0);
        }
    }
    cps[cps.len() - 1].1
}

/// Where a line first crosses another: the point and the length along the first line there.
pub fn crossing(line: &[P], other: &[P]) -> Option<(P, f64)> {
    let s = arcs(line);
    for k in 0..line.len() - 1 {
        for m in 0..other.len() - 1 {
            let (p1, p2, q1, q2) = (line[k], line[k + 1], other[m], other[m + 1]);
            let d = (p2[0] - p1[0]) * (q2[1] - q1[1]) - (p2[1] - p1[1]) * (q2[0] - q1[0]);
            if d == 0.0 {
                continue;
            }
            let t = ((q1[0] - p1[0]) * (q2[1] - q1[1]) - (q1[1] - p1[1]) * (q2[0] - q1[0])) / d;
            let u = ((q1[0] - p1[0]) * (p2[1] - p1[1]) - (q1[1] - p1[1]) * (p2[0] - p1[0])) / d;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                let p = [p1[0] + t * (p2[0] - p1[0]), p1[1] + t * (p2[1] - p1[1])];
                return Some((p, s[k] + t * dist(p1, p2)));
            }
        }
    }
    None
}

/// The river (2.7): `river.lower`, its designed surface carried along by length and each
/// point's reach level.
fn river(inp: &Inputs) -> Result<River> {
    let pts = inp.pts("river.lower")?;
    let s = arcs(&pts);
    let control = super::inputs::points(
        &inp.plan["water"]["river"]["lower"]["control"]["m"],
        "river.lower",
    )?;
    let design_m = inp.f64s(&["river", "designed_surface_m"])?;
    let (design, at) = along(&pts, &s, &control, &design_m)
        .ok_or_else(|| anyhow!("river.lower's control points are off its line"))?;
    let mut reaches = Vec::new();
    for r in inp
        .param(&["river", "reaches"])?
        .as_array()
        .ok_or_else(|| anyhow!("params.toml's river.reaches is not a list"))?
    {
        let from = r.get("from").and_then(|v| v.as_integer());
        let to = r.get("to").and_then(|v| v.as_integer());
        let level = r.get("level_m").and_then(|v| v.as_float());
        match (from, to, level) {
            (Some(a), Some(b), Some(l)) => reaches.push((a as usize, b as usize, l)),
            _ => bail!("a reach of params.toml's river is not from, to and level_m"),
        }
    }
    // Each reach from its first sample to the next reach's; a weir at a water gate's river
    // point moved out of the City, the City's reach running on under the grille.
    let mut begin: Vec<usize> = reaches.iter().map(|r| at[r.0]).collect();
    let city = inp.zone("city")?;
    for g in inp.plan["city"]["wall"]["water_gates"]
        .as_array()
        .ok_or_else(|| anyhow!("the plan has no water gates"))?
    {
        let p = g["river_point"]
            .as_u64()
            .ok_or_else(|| anyhow!("a water gate without its river_point"))?
            as usize;
        let Some(r) = reaches.iter().position(|q| q.0 == p) else {
            continue;
        };
        let sp = s[at[p]];
        let outside = |d: f64| {
            let q = point_at(&pts, &s, sp + d);
            !in_poly(city, q[0], q[1])
        };
        // Which way is out of the City: the plan's water gates stand 3.6 and 8.2 m off the
        // wall's line (the river's control points), so it is asked 24 m either side.
        let to = if outside(24.0) && !outside(-24.0) {
            sp + WEIR_OUT_M
        } else if outside(-24.0) && !outside(24.0) {
            sp - WEIR_OUT_M
        } else {
            bail!("the water gate at river point {p} is not on the City's line");
        };
        begin[r] = s.partition_point(|&v| v < to);
    }
    let mut reach_of = vec![0.0; pts.len()];
    for (k, &(_, b, level)) in reaches.iter().enumerate() {
        let end = begin.get(k + 1).map_or(at[b] + 1, |&e| e);
        for slot in reach_of.iter_mut().take(end).skip(begin[k]) {
            *slot = level;
        }
    }
    Ok(River {
        index: SegIndex::new(vec![Indexed::new(pts.clone(), 60.0)]),
        pts,
        design,
        reach_of,
        at,
        half: inp.f64(&["river", "half_width_m"])?,
        quay: inp.f64(&["river", "quay_m"])?,
        depth: inp.f64(&["river", "depth_m"])?,
        freeboard: inp.f64(&["river", "freeboard_m"])?,
        bank: inp.f64(&["river", "bank_run_per_rise"])?,
        reaches,
        begin,
    })
}

/// The sheet: the tiles whose corners lie on the concept's grid (W5 1.2), at the land's
/// spacing.
fn sheet(inp: &Inputs) -> Result<Sheet> {
    let tile = inp.f64(&["frame", "tile_side_u"])? / 32.0;
    let step = inp.f64(&["frame", "cell_u"])? / 32.0;
    let g = &inp.grid;
    let (west, east) = (g.x0, g.x(g.nx - 1));
    let (south, north) = (g.y(g.ny - 1), g.y_north);
    let columns = [
        (west / tile).ceil() as i32,
        (east / tile).floor() as i32 - 1,
    ];
    let rows = [
        (south / tile).ceil() as i32,
        (north / tile).floor() as i32 - 1,
    ];
    let per = (tile / step).round() as usize;
    let w = (columns[1] - columns[0] + 1) as usize * per + 1;
    let h = (rows[1] - rows[0] + 1) as usize * per + 1;
    Ok(Sheet {
        x0: f64::from(columns[0]) * tile,
        y0: f64::from(rows[0]) * tile,
        w,
        h,
        step,
        tile,
        columns,
        rows,
    })
}
