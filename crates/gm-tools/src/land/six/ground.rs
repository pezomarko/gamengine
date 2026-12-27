//! The six zones' ground (study W8 section 2): each rule at its place in W8's order (2.16),
//! called by the pair's ground (`ground.rs`) and, for the hollow fill, by the valley's: the
//! relief's fade at the water and the gorge, the cuts and raises before the roads (the peat
//! cuts, the dry beck, the ditch and its bank, the charcoal mounds, the wooded rise, the downs'
//! edge), every road but the City's streets by W5's template with the area edges and the
//! bridges, the world's edge (the gorge, the cliffs, the cove, the shore), low ground, the
//! lake's and the tarn's shores, the stream and Forest Brook, the level areas, the quay, the
//! pans, the East Tunnel's notch, the three new gates' pads and the hollows filled last. This
//! is W8's reference (`six.mjs`, as corrected by W13) rule for rule: f64 `+ - * /` and `sqrt`
//! in its order, so that the generator's nodes are the reference's to the quarter unit.

use anyhow::{Result, anyhow, bail};

use super::super::geom::{Indexed, P, SegIndex, arcs, bounds, dist, in_poly};
use super::super::ground::{Ground, bicubic};
use super::super::inputs::{Inputs, points};
use super::super::valley::lines::{Profile, catmull, nearest_s, pit_face, pt_at, tangent_at};
use super::Six;

/// What shaped a node (the reference's `TAG`: the pair's 0 to 8 kept, W8's from 9).
pub mod tag {
    pub const ROAD: u8 = 3;
    pub const NOTCH: u8 = 4;
    pub const RIVER: u8 = 5;
    pub const PIT: u8 = 1;
    pub const GORGE: u8 = 9;
    pub const CLIFF: u8 = 10;
    pub const SHORE: u8 = 11;
    pub const QUAY: u8 = 12;
    pub const LAKE_SHORE: u8 = 13;
    pub const TARN_SHORE: u8 = 14;
    pub const STREAM: u8 = 15;
    pub const BROOK: u8 = 16;
    pub const BECK: u8 = 17;
    pub const DITCH: u8 = 18;
    pub const BANK: u8 = 19;
    pub const PEAT: u8 = 20;
    pub const MOUND: u8 = 21;
    pub const RIDGE: u8 = 22;
    pub const SCARP: u8 = 23;
    pub const COVE: u8 = 24;
    pub const LEVEL: u8 = 25;
    pub const PAN: u8 = 26;
    pub const GATE_PAD: u8 = 27;
    pub const LIP: u8 = 28;

    /// The name of a tag, as `check-heights.csv`'s `shaped_by` has it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn name(t: u8) -> &'static str {
        match t {
            0 => "natural",
            1 => "pit",
            2 => "heap",
            3 => "road",
            4 => "notch",
            5 => "river",
            6 => "area",
            7 => "street",
            8 => "pad",
            9 => "gorge",
            10 => "cliff",
            11 => "shore",
            12 => "quay",
            13 => "lake_shore",
            14 => "tarn_shore",
            15 => "stream",
            16 => "brook",
            17 => "beck",
            18 => "ditch",
            19 => "bank",
            20 => "peat",
            21 => "mound",
            22 => "ridge",
            23 => "scarp",
            24 => "cove",
            25 => "level",
            26 => "pan",
            27 => "gate_pad",
            28 => "lip",
            _ => "?",
        }
    }
}

/// The roads of `params.toml` `[roads]` in its order (the reference forms them in the order
/// its table lists them, and the nearest road wins ties in that order); the generator holds
/// the table to this list.
pub const ROADS: [&str; 12] = [
    "road.east",
    "road.south",
    "road.west",
    "road.eastN",
    "road.eastS",
    "road.tunnelE",
    "road.southW",
    "road.southE",
    "road.seaB",
    "road.westN",
    "road.westS",
    "road.qhW",
];

/// The last road of the table: W5's road to the West Pass, built on into the valley.
const ROAD_QHE: &str = "road.qhE";

/// The waist (`[water] waist_u`): the depth a body wades, in metres.
pub fn waist(six: &Six) -> Result<f64> {
    Ok(six.f64(&["water", "waist_u"])? / 32.0)
}

/// The nodes of a box (west, east, south, north), as the reference's `forBox`.
fn for_box(g: &Ground, bb: [f64; 4], mut f: impl FnMut(usize, f64, f64)) {
    if let Some(([i0, i1], [j0, j1])) = g.sheet.nodes_in(bb) {
        for j in j0..=j1 {
            for i in i0..=i1 {
                f(g.sheet.idx(i, j), g.sheet.x(i), g.sheet.y(j));
            }
        }
    }
}

/// The nodes of a box with their places, collected (the rules read the ground while they
/// write it, node by node, as the reference does).
fn nodes(g: &Ground, bb: [f64; 4]) -> Vec<(usize, f64, f64)> {
    let mut out = Vec::new();
    for_box(g, bb, |n, x, y| out.push((n, x, y)));
    out
}

/// A node array between nodes, on the cell's triangles (the reference's `triAt`).
pub fn tri_at(g: &Ground, a: &[f64], x: f64, y: f64) -> f64 {
    let s = &g.sheet;
    let (fx, fy) = ((x - s.x0) / s.step, (y - s.y0) / s.step);
    let (i, j) = (fx.floor(), fy.floor());
    let (u, v) = (fx - i, fy - j);
    let n = s.idx(i as usize, j as usize);
    let (h00, h10, h01, h11) = (a[n], a[n + 1], a[n + s.w], a[n + s.w + 1]);
    if u >= v {
        h00 + (h10 - h00) * u + (h11 - h10) * v
    } else {
        h00 + (h11 - h01) * u + (h01 - h00) * v
    }
}

/// The ground with the relief (2.2) between nodes: what W8's rules measure from.
fn n1_at(g: &Ground, x: f64, y: f64) -> f64 {
    tri_at(g, &g.relieved, x, y)
}

/// A line's points with its first again at its end (`concat([c[0]])`).
fn ring(pl: &[P]) -> Vec<P> {
    let mut r = pl.to_vec();
    r.push(pl[0]);
    r
}

/// The bounds of points grown by `m` on every side.
fn grown(pl: &[P], m: f64) -> [f64; 4] {
    let b = bounds(pl);
    [b[0] - m, b[1] + m, b[2] - m, b[3] + m]
}

/// W5 2.3's template outside a formation whose edge is at `level`, `e` metres out.
fn bank(z: f64, level: f64, e: f64) -> f64 {
    z.max(level - e / 2.0).min(level + e / 1.5)
}

/// The points of a line whose lengths along it lie in `[from, to]`, with those lengths.
fn stretch(pl: &[P], from: f64, to: f64) -> (Vec<P>, Vec<f64>) {
    let ss = arcs(pl);
    let (mut sub, mut s) = (Vec::new(), Vec::new());
    for (k, p) in pl.iter().enumerate() {
        if ss[k] >= from && ss[k] <= to {
            sub.push(*p);
            s.push(ss[k]);
        }
    }
    (sub, s)
}

/// Whether a point lies to the right of a line's segment `k` (the reference's `rightOf`).
fn right_of(pl: &[P], k: usize, x: f64, y: f64) -> bool {
    let (a, b) = (pl[k], pl[k + 1]);
    (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) < 0.0
}

/// The coast as y of x and the gorge's line as x of y (W8 2.2, 2.10), and the lines the
/// relief fades at.
pub struct Edges {
    coast_sorted: Vec<P>,
    pub coast: Vec<P>,
    /// The gorge's line, extended due south from its last point (to y -5,200 m).
    pub gorge_ext: Vec<P>,
    gorge_sorted: Vec<P>,
    /// North of it the mountains: the gorge's first point and 2.5 m.
    pub gorge_top_y: f64,
    lake: Vec<P>,
    lake_bb: [f64; 4],
    tarn: Vec<P>,
    tarn_bb: [f64; 4],
    fade: SegIndex,
}

impl Edges {
    pub fn new(inp: &Inputs) -> Result<Edges> {
        let coast = inp.pts("coast")?;
        let mut coast_sorted = coast.clone();
        coast_sorted.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let gorge = inp.pts("edge.gorge")?;
        let last = gorge[gorge.len() - 1];
        let mut gorge_ext = gorge.clone();
        gorge_ext.push([last[0], -5200.0]);
        let mut gorge_sorted = gorge_ext.clone();
        gorge_sorted.sort_by(|a, b| a[1].total_cmp(&b[1]));
        let lake = inp.pts("lake")?;
        let tarn = inp.pts("tarn")?;
        let fade = SegIndex::new(vec![
            Indexed::new(coast.clone(), 24.0),
            Indexed::new(ring(&lake), 24.0),
            Indexed::new(ring(&tarn), 24.0),
            Indexed::new(gorge_ext.clone(), 24.0),
        ]);
        Ok(Edges {
            coast_sorted,
            coast,
            gorge_top_y: gorge[0][1] + 2.5,
            gorge_ext,
            gorge_sorted,
            lake_bb: bounds(&lake),
            tarn_bb: bounds(&tarn),
            lake,
            tarn,
            fade,
        })
    }

    /// The coast's y at x, straight between its points sorted by x (`coastY`).
    pub fn coast_y(&self, x: f64) -> f64 {
        let c = &self.coast_sorted;
        if x <= c[0][0] {
            return c[0][1];
        }
        let (mut lo, mut hi) = (0usize, c.len() - 1);
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if c[m][0] <= x {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (a, b) = (c[lo], c[hi]);
        let span = b[0] - a[0];
        a[1] + (x - a[0]) / if span == 0.0 { 1.0 } else { span } * (b[1] - a[1])
    }

    /// The gorge's line's x at y (`gorgeX`).
    pub fn gorge_x(&self, y: f64) -> f64 {
        let g = &self.gorge_sorted;
        if y <= g[0][1] {
            return g[0][0];
        }
        if y >= g[g.len() - 1][1] {
            return g[g.len() - 1][0];
        }
        let (mut lo, mut hi) = (0usize, g.len() - 1);
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if g[m][1] <= y {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (a, b) = (g[lo], g[hi]);
        let span = b[1] - a[1];
        a[0] + (y - a[1]) / if span == 0.0 { 1.0 } else { span } * (b[0] - a[0])
    }

    /// West of the gorge's line, south of the mountains (`westOfGorge`).
    pub fn west_of_gorge(&self, x: f64, y: f64) -> bool {
        y <= self.gorge_top_y && x < self.gorge_x(y)
    }

    fn in_box(b: [f64; 4], x: f64, y: f64) -> bool {
        x > b[0] && x < b[1] && y > b[2] && y < b[3]
    }

    pub fn in_lake(&self, x: f64, y: f64) -> bool {
        Self::in_box(self.lake_bb, x, y) && in_poly(&self.lake, x, y)
    }

    pub fn in_tarn(&self, x: f64, y: f64) -> bool {
        Self::in_box(self.tarn_bb, x, y) && in_poly(&self.tarn, x, y)
    }

    /// The relief's factor at a point (W8 2.2, `makeReliefFade`): none on the sea's side
    /// (outside every zone south of the coast), west of the gorge's line, inside the lake and
    /// the tarn; `min(1, d / 24 m)` within 24 m of the coast, the lake's and the tarn's
    /// outlines and the gorge's line.
    pub fn relief_fade(&self, x: f64, y: f64, in_zone: bool) -> f64 {
        if !in_zone && y < self.coast_y(x) && !self.west_of_gorge(x, y) {
            return 0.0;
        }
        if self.west_of_gorge(x, y) || self.in_lake(x, y) || self.in_tarn(x, y) {
            return 0.0;
        }
        let q = self.fade.query(x, y);
        if q.is_empty() {
            return 1.0;
        }
        let d = q.iter().fold(f64::INFINITY, |d, r| d.min(r.d));
        (d / 24.0).min(1.0)
    }
}

/// The relief on low ground in a zone (`[relief_low]`): `clamp((natural - from) / over)`.
pub fn relief_low(six: &Six, natural: f64) -> Result<f64> {
    let from = six.f64(&["relief_low", "from_m"])?;
    let over = six.f64(&["relief_low", "over_m"])?;
    Ok(((natural - from) / over).clamp(0.0, 1.0))
}

/// The cuts and raises before the roads (2.14): the peat cuts, the dry beck, the ditch and
/// its bank, the charcoal mounds, the wooded rise, the downs' edge.
pub fn before_roads(g: &mut Ground, inp: &Inputs, six: &Six) -> Result<()> {
    // The peat cuts (High Moor).
    {
        let first = six.pt(&["peat_cuts", "first_m"])?;
        let pitch = six.f64s(&["peat_cuts", "pitch_m"])?;
        let strip = six.f64s(&["peat_cuts", "strip_m"])?;
        let grid = six.f64s(&["peat_cuts", "grid"])?;
        let depth = six.f64(&["peat_cuts", "depth_m"])?;
        for j in 0..grid[1] as usize {
            for i in 0..grid[0] as usize {
                let (cx, cy) = (
                    first[0] + i as f64 * pitch[0],
                    first[1] + j as f64 * pitch[1],
                );
                let (hx, hy) = (strip[0] / 2.0, strip[1] / 2.0);
                let level = n1_at(g, cx, cy) - depth;
                for (n, x, y) in nodes(
                    g,
                    [
                        cx - hx - 12.0,
                        cx + hx + 12.0,
                        cy - hy - 12.0,
                        cy + hy + 12.0,
                    ],
                ) {
                    let e = ((x - cx).abs() - hx)
                        .max(0.0)
                        .hypot(((y - cy).abs() - hy).max(0.0));
                    let p = level + pit_face(e);
                    if p < g.z[n] {
                        g.z[n] = p;
                        g.tag[n] = tag::PEAT;
                    }
                }
            }
        }
    }
    // The dry beck (decision 8).
    {
        let pl = inp.pts(six.str(&["beck", "line"])?)?;
        let (sub, _) = stretch(
            &pl,
            six.f64(&["beck", "from_s_m"])?,
            six.f64(&["beck", "to_s_m"])?,
        );
        let width = six.f64(&["beck", "width_m"])?;
        let depth = six.f64(&["beck", "depth_m"])?;
        let idx = SegIndex::new(vec![Indexed::new(sub.clone(), width / 2.0 + 3.0)]);
        let sub_s = arcs(&sub);
        for (n, x, y) in nodes(g, grown(&sub, 8.0)) {
            let Some(r) = idx.one(x, y) else { continue };
            let p = pt_at(&sub, &sub_s, r.s);
            let bed = n1_at(g, p[0], p[1]) - depth;
            let inside = r.d <= width / 2.0;
            let pz = if inside {
                bed
            } else {
                bed + (r.d - width / 2.0) / 1.5
            };
            if pz < g.z[n] {
                g.z[n] = pz;
                g.tag[n] = if inside || g.tag[n] == 0 {
                    tag::BECK
                } else {
                    g.tag[n]
                };
            } else if inside {
                g.tag[n] = tag::BECK;
            }
        }
    }
    // The ditch and its bank (decision 9).
    {
        let pl = inp.pts(six.str(&["ditch", "line"])?)?;
        let (sub, _) = stretch(
            &pl,
            six.f64(&["ditch", "from_s_m"])?,
            six.f64(&["ditch", "to_s_m"])?,
        );
        let sub_s = arcs(&sub);
        let idx = SegIndex::new(vec![Indexed::new(sub.clone(), 14.0)]);
        let rm = inp.zone_index("rm")? as i8;
        let depth = six.f64(&["ditch", "depth_m"])?;
        let half = six.f64(&["ditch", "bed_width_m"])? / 2.0;
        let run = six.f64(&["ditch", "side_run_per_rise"])?;
        let height = six.f64(&["ditch", "bank", "height_m"])?;
        let offset = six.f64(&["ditch", "bank", "offset_m"])?;
        let crest_w = six.f64(&["ditch", "bank", "crest_width_m"])?;
        let bank_run = six.f64(&["ditch", "bank", "side_run_per_rise"])?;
        for (n, x, y) in nodes(g, grown(&sub, 16.0)) {
            let Some(r) = idx.one(x, y) else { continue };
            let p = pt_at(&sub, &sub_s, r.s);
            let base = n1_at(g, p[0], p[1]);
            let bed = base - depth;
            let cut = if r.d <= half {
                bed
            } else {
                bed + (r.d - half) / run
            };
            if cut < g.z[n] {
                g.z[n] = cut;
                g.tag[n] = tag::DITCH;
            }
            if g.zone[n] != rm {
                continue;
            }
            let crest = base + height;
            let (c0, c1) = (offset - crest_w / 2.0, offset + crest_w / 2.0);
            let e = if r.d < c0 {
                c0 - r.d
            } else if r.d > c1 {
                r.d - c1
            } else {
                0.0
            };
            let raise = crest - e / bank_run;
            if raise > g.z[n] && r.d > half + 0.5 {
                g.z[n] = raise;
                g.tag[n] = tag::BANK;
            }
        }
    }
    // The charcoal mounds (decision 12).
    {
        let height = six.f64(&["clearing", "mound", "height_m"])?;
        let r0 = six.f64(&["clearing", "mound", "top_radius_m"])?;
        let run = six.f64(&["clearing", "mound", "side_run_per_rise"])?;
        for h in six.list(&["clearing", "hearths"])? {
            let at = super::super::valley::pt(
                h.get("at_m")
                    .ok_or_else(|| anyhow!("a hearth of [clearing] has no at_m"))?,
            )
            .ok_or_else(|| anyhow!("a hearth's at_m is not a point"))?;
            let top = n1_at(g, at[0], at[1]) + height;
            for (n, x, y) in nodes(g, [at[0] - 12.0, at[0] + 12.0, at[1] - 12.0, at[1] + 12.0]) {
                let r = (x - at[0]).hypot(y - at[1]);
                let v = top - (r - r0).max(0.0) / run;
                if v > g.z[n] {
                    g.z[n] = v;
                    g.tag[n] = tag::MOUND;
                }
            }
        }
    }
    // The wooded rise: a low ridge along border.lc_sc, from 40 m off the corner tower.
    {
        let pl = inp.pts(six.str(&["ridge", "line"])?)?;
        let ss = arcs(&pl);
        let sub: Vec<P> = pl
            .iter()
            .zip(&ss)
            .filter(|(_, s)| **s >= 40.0)
            .map(|(p, _)| *p)
            .collect();
        let sub_s = arcs(&sub);
        let height = six.f64(&["ridge", "height_m"])?;
        let crest_half = six.f64(&["ridge", "crest_half_width_m"])?;
        let run = six.f64(&["ridge", "side_run_per_rise"])?;
        let reach = crest_half + height * run + 4.0;
        let idx = SegIndex::new(vec![Indexed::new(sub.clone(), reach)]);
        for (n, x, y) in nodes(g, grown(&sub, reach)) {
            let Some(r) = idx.one(x, y) else { continue };
            let p = pt_at(&sub, &sub_s, r.s);
            let crest = n1_at(g, p[0], p[1]) + height;
            let v = crest - (r.d - crest_half).max(0.0) / run;
            if v > g.z[n] {
                g.z[n] = v;
                g.tag[n] = tag::RIDGE;
            }
        }
    }
    // The downs' edge: a scarp along border.rm_sc, its crest on the line, facing River Mouth.
    {
        let pl = inp.pts(six.str(&["scarp", "line"])?)?;
        let ss = arcs(&pl);
        let to = six.f64(&["scarp", "to_s_m"])?;
        let sub: Vec<P> = pl
            .iter()
            .zip(&ss)
            .filter(|(_, s)| **s >= 40.0 && **s <= to)
            .map(|(p, _)| *p)
            .collect();
        let sub_s = arcs(&sub);
        let idx = SegIndex::new(vec![Indexed::new(sub.clone(), 40.0)]);
        let sc = inp.zone_index("sc")? as i8;
        let height = six.f64(&["scarp", "height_m"])?;
        let crest_m = six.f64(&["scarp", "crest_m"])?;
        let ease = six.f64(&["scarp", "ease_run_per_rise"])?;
        let side = six.f64(&["scarp", "side_run_per_rise"])?;
        for (n, x, y) in nodes(g, grown(&sub, 40.0)) {
            let Some(r) = idx.one(x, y) else { continue };
            let p = pt_at(&sub, &sub_s, r.s);
            let crest = n1_at(g, p[0], p[1]) + height;
            let v = if g.zone[n] == sc {
                crest - (r.d - crest_m).max(0.0) / ease
            } else {
                crest - r.d / side
            };
            if v > g.z[n] {
                g.z[n] = v;
                g.tag[n] = tag::SCARP;
            }
        }
    }
    Ok(())
}

/// A change of a road's profile, in the order the reference applies them (`rd.mods`).
#[derive(Clone, Copy, Debug)]
enum Mod {
    /// A gate's pad: level at the sill to its edge, then straight to the next control point.
    Pad {
        se: f64,
        sill: f64,
        next: f64,
        h_next: f64,
    },
    /// The Ferry House's pad: from the control point before it straight to its level.
    Ferry {
        s0: f64,
        before: f64,
        h_before: f64,
        level: f64,
    },
    /// The harbour: level inside it, straight to the control points either side.
    Harbour {
        s0: f64,
        s1: f64,
        before: f64,
        h_before: f64,
        after: f64,
        h_after: f64,
        level: f64,
    },
    /// A bridge's deck, level over its length, ramped to at 1 in 20.
    Deck {
        e0: f64,
        e1: f64,
        top: f64,
        h0: f64,
        h1: f64,
        r0: f64,
        r1: f64,
    },
    /// A way out's deck at the road's end, climbed to at 1 in 20.
    End { l: f64, r: f64, top: f64, run: f64 },
}

impl Mod {
    fn apply(&self, sv: f64, h: f64) -> f64 {
        match *self {
            Mod::Pad {
                se,
                sill,
                next,
                h_next,
            } => {
                if sv <= se {
                    sill
                } else if sv < next {
                    sill + (h_next - sill) * (sv - se) / (next - se)
                } else {
                    h
                }
            }
            Mod::Ferry {
                s0,
                before,
                h_before,
                level,
            } => {
                if sv >= s0 {
                    level
                } else if sv > before {
                    h_before + (level - h_before) * (sv - before) / (s0 - before)
                } else {
                    h
                }
            }
            Mod::Harbour {
                s0,
                s1,
                before,
                h_before,
                after,
                h_after,
                level,
            } => {
                if sv >= s0 && sv <= s1 {
                    level
                } else if before.is_finite() && sv > before && sv < s0 {
                    h_before + (level - h_before) * (sv - before) / (s0 - before)
                } else if after.is_finite() && sv > s1 && sv < after {
                    level + (h_after - level) * (sv - s1) / (after - s1)
                } else {
                    h
                }
            }
            Mod::Deck {
                e0,
                e1,
                top,
                h0,
                h1,
                r0,
                r1,
            } => {
                if sv >= e0 && sv <= e1 {
                    top
                } else if sv < e0 && sv > e0 - r0 {
                    h + (top - h0) * (1.0 - (e0 - sv) / r0)
                } else if sv > e1 && sv < e1 + r1 {
                    h + (top - h1) * (1.0 - (sv - e1) / r1)
                } else {
                    h
                }
            }
            Mod::End { l, r, top, run } => {
                if sv > l - r {
                    h.max(top - (l - sv) / run)
                } else {
                    h
                }
            }
        }
    }
}

/// A road as the six zones' template forms it (`roadDefs`).
pub struct Road {
    pub id: String,
    pub pts: Vec<P>,
    pub s: Vec<f64>,
    prof: Profile,
    mods: Vec<Mod>,
    /// Half its formation (width and shoulders) and half its width.
    pub a: f64,
    pub half: f64,
    /// Formed to this length along it, where the table says.
    pub built: Option<f64>,
    /// Its control points (with a joined start, the drawn ones).
    pub control: Vec<P>,
}

impl Road {
    /// Its height at `sv` with its area edges and bridges (`roadHeight`).
    pub fn height(&self, sv: f64) -> f64 {
        let mut h = self.prof.at(sv);
        for m in &self.mods {
            h = m.apply(sv, h);
        }
        h
    }

    fn height_before(&self, sv: f64, k: usize) -> f64 {
        let mut h = self.prof.at(sv);
        for m in &self.mods[..k] {
            h = m.apply(sv, h);
        }
        h
    }

    /// The length along it of the sample nearest a point (the reference's loop over
    /// `rd.pts`, not the projection).
    fn nearest_sample(&self, c: P) -> f64 {
        let (mut bs, mut bd) = (0.0, f64::INFINITY);
        for (i, p) in self.pts.iter().enumerate() {
            let d = dist(*p, c);
            if d < bd {
                bd = d;
                bs = self.s[i];
            }
        }
        bs
    }
}

/// A water's channel model (the river outside the City, the stream, the brook): its line,
/// its half width and depth, each reach's level and bank top (`riverModel`, `steppedModel`).
pub struct Channel {
    pub pts: Vec<P>,
    pub s: Vec<f64>,
    pub hw: f64,
    pub depth: f64,
    /// From this length along the line (the stream: the Narrows' border).
    pub s0: f64,
    /// The reaches: from, to (length along), level.
    pub reaches: Vec<(f64, f64, f64)>,
    stepped: bool,
    design: Profile,
    over: f64,
}

impl Channel {
    pub fn level_at(&self, sv: f64) -> f64 {
        let r = &self.reaches;
        if !self.stepped {
            for &(_, s1, level) in r {
                if sv <= s1 {
                    return level;
                }
            }
            return r[r.len() - 1].2;
        }
        if sv <= r[0].1 {
            return r[0].2;
        }
        let (mut lo, mut hi) = (0usize, r.len() - 1);
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if r[m].0 <= sv {
                lo = m;
            } else {
                hi = m;
            }
        }
        if sv > r[lo].1 { r[hi].2 } else { r[lo].2 }
    }

    /// The bank's top: the designed surface and 1.5 m (the river), a reach's level and its
    /// freeboard (the stream, the brook).
    pub fn bank_top_at(&self, sv: f64) -> f64 {
        if self.stepped {
            self.level_at(sv) + self.over
        } else {
            self.design.at(sv) + self.over
        }
    }
}

/// The concept's river levels at `river.lower`'s fifteen control points (W5's, `RIVER_LOWER`).
const RIVER_LOWER: [f64; 15] = [
    30.0, 26.5, 22.0, 18.0, 16.5, 15.0, 13.5, 12.0, 10.5, 9.0, 7.5, 5.5, 3.5, 1.5, 0.0,
];
/// W5's reaches between the river's control points (weirs at 4, 5, 6, 8, 9; none at 7).
const RIVER_REACHES: [(usize, usize); 13] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (5, 6),
    (6, 8),
    (8, 9),
    (9, 10),
    (10, 11),
    (11, 12),
    (12, 13),
    (13, 14),
];
/// The concept's water at `river.upper`'s eleven control points (`RIVER_UPPER`).
const RIVER_UPPER: [f64; 11] = [
    340.0, 300.0, 262.0, 220.0, 208.0, 204.0, 193.0, 184.0, 175.0, 95.0, 30.0,
];

/// The river outside the City (`riverModel`): W5's reaches, the six zones' half width, the
/// bank top over the designed surface.
pub fn river_model(inp: &Inputs, six: &Six) -> Result<Channel> {
    let pts = inp.pts("river.lower")?;
    let s = arcs(&pts);
    let ctrl = points(
        &inp.plan["water"]["river"]["lower"]["control"]["m"],
        "river.lower",
    )?;
    let design = Profile::new(&pts, &ctrl, &RIVER_LOWER)?;
    let ci: Vec<usize> = ctrl
        .iter()
        .map(|c| {
            let (mut k, mut bd) = (0, f64::INFINITY);
            for (i, p) in pts.iter().enumerate() {
                let d = dist(*p, *c);
                if d < bd {
                    bd = d;
                    k = i;
                }
            }
            k
        })
        .collect();
    let reaches = RIVER_REACHES
        .iter()
        .map(|&(a, b)| (s[ci[a]], s[ci[b]], (RIVER_LOWER[a] + RIVER_LOWER[b]) / 2.0))
        .collect();
    Ok(Channel {
        hw: six.f64(&["water", "river_outside", "half_width_m"])?,
        depth: six.f64(&["water", "river_outside", "depth_m"])?,
        s0: 0.0,
        reaches,
        stepped: false,
        design,
        over: six.f64(&["water", "river_outside", "bank_top_over_design_m"])?,
        pts,
        s,
    })
}

/// A channel of reaches stepped wherever its design has fallen `fall` (`steppedModel`).
#[allow(clippy::too_many_arguments)]
fn stepped(
    pts: Vec<P>,
    design: Profile,
    fall: f64,
    hw: f64,
    depth: f64,
    over: f64,
    s0: f64,
) -> Channel {
    let s = arcs(&pts);
    let last = s[s.len() - 1];
    let mut reaches = Vec::new();
    let (mut start, mut top) = (s0, design.at(s0));
    let mut v = s0 + 1.0;
    while v <= last + 1e-9 {
        let h = design.at(v);
        if top - h >= fall || v + 1.0 > last {
            reaches.push((start, v.min(last), (top + h) / 2.0));
            start = v;
            top = h;
        }
        v += 1.0;
    }
    Channel {
        pts,
        s,
        hw,
        depth,
        s0,
        reaches,
        stepped: true,
        design,
        over,
    }
}

/// Forest Brook, its whole length (`brookModel`).
pub fn brook_model(inp: &Inputs, six: &Six) -> Result<Channel> {
    let pts = inp.pts("brook")?;
    let ctrl = points(&inp.plan["water"]["brook"]["control"]["m"], "brook")?;
    let design = Profile::new(&pts, &ctrl, &six.f64s(&["water", "brook", "design_m"])?)?;
    Ok(stepped(
        pts,
        design,
        six.f64(&["water", "brook", "fall_per_reach_m"])?,
        six.f64(&["water", "brook", "half_width_m"])?,
        six.f64(&["water", "brook", "depth_m"])?,
        six.f64(&["water", "brook", "bank_top_over_reach_m"])?,
        0.0,
    ))
}

/// The stream in the Narrows, Lake Country's part (`streamModel`): its last reach meets the
/// lake at the lake's level.
pub fn stream_model(inp: &Inputs, six: &Six) -> Result<Channel> {
    let pts = inp.pts("river.upper")?;
    let ctrl = points(
        &inp.plan["water"]["river"]["upper"]["control"]["m"],
        "river.upper",
    )?;
    let design = Profile::new(&pts, &ctrl, &RIVER_UPPER)?;
    let mut c = stepped(
        pts,
        design,
        six.f64(&["water", "stream", "fall_per_reach_m"])?,
        six.f64(&["water", "stream", "half_width_m"])?,
        six.f64(&["water", "stream", "depth_m"])?,
        six.f64(&["water", "stream", "bank_top_over_reach_m"])?,
        six.f64(&["water", "stream", "from_s_m"])?,
    );
    let lake = six.f64(&["water", "lake", "level_m"])?;
    for r in &mut c.reaches {
        r.2 = r.2.max(lake);
    }
    Ok(c)
}

/// A gate of the City (W8 13.2, `gateFrames`): its piece's origin on the land's grid, its
/// axes, and its pad and bounds in metres (west, east, south, north).
#[derive(Clone, Debug)]
pub struct Gate {
    pub outward: [f64; 2],
    pub along: [f64; 2],
    pub origin: [i64; 3],
    pub sill: f64,
    pub street: String,
    pub road: String,
    pub pad: [f64; 4],
    pub bounds: [f64; 4],
}

impl Gate {
    /// A point of the piece's frame (along, outward; units) in the land's units.
    pub fn to_land(&self, xl: f64, yl: f64) -> [f64; 2] {
        [
            self.origin[0] as f64 + xl * self.along[0] + yl * self.outward[0],
            self.origin[1] as f64 + xl * self.along[1] + yl * self.outward[1],
        ]
    }

    fn rect(&self, x0: f64, x1: f64, y0: f64, y1: f64) -> [f64; 4] {
        let (a, b) = (self.to_land(x0, y0), self.to_land(x1, y1));
        [
            a[0].min(b[0]) / 32.0,
            a[0].max(b[0]) / 32.0,
            a[1].min(b[1]) / 32.0,
            a[1].max(b[1]) / 32.0,
        ]
    }
}

/// The City's East, South and West Gates (`[gates]`).
pub fn gates(six: &Six) -> Result<Vec<Gate>> {
    let least = |p: i64, want: i64, out_sign: f64| -> i64 {
        let r = (p - want).rem_euclid(128);
        if r == 0 {
            return 0;
        }
        let (up, down) = (128 - r, -r);
        if up == -down {
            return if out_sign > 0.0 { up } else { down };
        }
        if up.abs() < down.abs() { up } else { down }
    };
    let along_u = six.f64(&["gates", "pad", "along_u"])?;
    let inward_u = six.f64(&["gates", "pad", "inward_u"])?;
    let outward_u = six.f64(&["gates", "pad", "outward_u"])?;
    let mut out = Vec::new();
    for key in ["east", "south", "west"] {
        let point = six.pt(&["gates", key, "point_m"])?;
        let o: [f64; 2] = match six.str(&["gates", key, "outward"])? {
            "north" => [0.0, 1.0],
            "east" => [1.0, 0.0],
            "south" => [0.0, -1.0],
            "west" => [-1.0, 0.0],
            other => return Err(anyhow!("the {key} gate faces {other}")),
        };
        let a = [o[1], -o[0]];
        let pu = [
            (point[0] * 32.0).round() as i64,
            (point[1] * 32.0).round() as i64,
        ];
        let axis = if o[0] != 0.0 { 0 } else { 1 };
        let alongc = 1 - axis;
        let mut origin = pu;
        origin[axis] += least(pu[axis], 64, o[axis]);
        origin[alongc] += least(pu[alongc], 0, a[alongc]);
        let sill = six.f64(&["gates", key, "sill_m"])?;
        let mut g = Gate {
            outward: o,
            along: a,
            origin: [origin[0], origin[1], (sill * 32.0).round() as i64],
            sill,
            street: six.str(&["gates", key, "street"])?.to_string(),
            road: six.str(&["gates", key, "road"])?.to_string(),
            pad: [0.0; 4],
            bounds: [0.0; 4],
        };
        g.bounds = g.rect(-1024.0, 1024.0, -448.0, 576.0);
        g.pad = g.rect(-along_u, along_u, -448.0 - inward_u, 576.0 + outward_u);
        out.push(g);
    }
    Ok(out)
}

/// The roads, formed (`roadDefs` and `applyRoads`): every road of the pair and of the six
/// zones, W5's template, the nearest road wins, not in the City; the gates' pads, the Ferry
/// House's pad and the harbour as area edges, the bridges' decks and the ways out's decks;
/// a road's template stops square at a dead end (2.3).
pub struct Roads {
    pub roads: Vec<Road>,
}

fn road_of(
    inp: &Inputs,
    six: &Six,
    id: &str,
    a: f64,
    half: f64,
    profile: Vec<f64>,
) -> Result<Road> {
    let drawn = inp.pts(id)?;
    let join = six
        .param(&["roads", id, "join_start_m"])
        .ok()
        .and_then(super::super::valley::pt);
    let pts = match join {
        Some(j) => {
            let mut p = vec![j];
            p.extend(drawn);
            p
        }
        None => drawn,
    };
    let s = arcs(&pts);
    let control = inp.control("roads", id)?;
    let prof = Profile::new(&pts, &control, &profile).map_err(|e| anyhow!("{id}: {e}"))?;
    let built = six
        .param(&["roads", id, "built_to_s_m"])
        .ok()
        .and_then(super::super::valley::num);
    Ok(Road {
        id: id.to_string(),
        pts,
        s,
        prof,
        mods: Vec::new(),
        a,
        half,
        built,
        control,
    })
}

pub fn roads(inp: &Inputs, six: &Six) -> Result<Roads> {
    // The table's roads must be the list's, in its order.
    let listed: Vec<&str> = ROADS.iter().copied().chain([ROAD_QHE]).collect();
    let mut keys: Vec<&str> = six
        .param(&["roads"])?
        .as_table()
        .ok_or_else(|| anyhow!("the six zones' [roads] is not a table"))?
        .iter()
        .filter(|(k, v)| k.starts_with("road.") && v.is_table())
        .map(|(k, _)| k.as_str())
        .collect();
    keys.sort();
    let mut want = listed.clone();
    want.sort();
    if keys != want {
        return Err(anyhow!(
            "the six zones' [roads] lists {keys:?}; the generator knows {want:?}"
        ));
    }
    let width = |kind: &str| -> Result<(f64, f64)> {
        let key = match kind {
            "main" => "main",
            "path" => "path",
            _ => "country",
        };
        Ok((
            six.f64(&["roads", key, "width_m"])?,
            six.f64(&["roads", key, "shoulder_m"])?,
        ))
    };
    let pair_width = |id: &str| -> Result<(f64, f64)> {
        Ok((
            inp.f64(&["roads", id, "width_m"])?,
            inp.f64(&["roads", id, "shoulder_m"])?,
        ))
    };
    let mut defs = Vec::new();
    let (w, sh) = pair_width("road.north")?;
    defs.push(road_of(
        inp,
        six,
        "road.north",
        w / 2.0 + sh,
        w / 2.0,
        inp.f64s(&["roads", "road.north", "profile_m"])?,
    )?);
    for id in listed {
        let kind = six.str(&["roads", id, "kind"])?;
        let (w, sh) = if kind == "pair" {
            pair_width(id)?
        } else {
            width(kind)?
        };
        defs.push(road_of(
            inp,
            six,
            id,
            w / 2.0 + sh,
            w / 2.0,
            six.f64s(&["roads", id, "profile_m"])?,
        )?);
    }
    let by = |defs: &[Road], id: &str| -> Result<usize> {
        defs.iter()
            .position(|d| d.id == id)
            .ok_or_else(|| anyhow!("no road {id}"))
    };
    // The gates' pads (the East, South and West Road; W5's North Road rule as W5 wrote it).
    for g in gates(six)? {
        let k = by(&defs, &g.road)?;
        let rd = &defs[k];
        let r = g.pad;
        let in_r = |p: &P| p[0] >= r[0] && p[0] <= r[1] && p[1] >= r[2] && p[1] <= r[3];
        let se = rd
            .pts
            .iter()
            .position(|p| !in_r(p))
            .map_or(0.0, |i| rd.s[i]);
        let mut next = f64::INFINITY;
        for c in &rd.control {
            let bs = rd.nearest_sample(*c);
            if bs > se + 0.01 && bs < next {
                next = bs;
            }
        }
        let h_next = rd.prof.at(next);
        defs[k].mods.push(Mod::Pad {
            se,
            sill: g.sill,
            next,
            h_next,
        });
    }
    // The Ferry House's pad: the East Road meets it at its level.
    {
        let k = by(&defs, "road.east")?;
        let rd = &defs[k];
        let at = six.pt(&["levels", "ferry_pad", "at_m"])?;
        let size = six.f64s(&["levels", "ferry_pad", "size_m"])?;
        let (hx, hy) = (size[0] / 2.0, size[1] / 2.0);
        let mut s0 = f64::INFINITY;
        for (i, p) in rd.pts.iter().enumerate() {
            if (p[0] - at[0]).abs() <= hx && (p[1] - at[1]).abs() <= hy {
                s0 = s0.min(rd.s[i]);
            }
        }
        if s0.is_finite() {
            let before = rd
                .control
                .iter()
                .map(|c| nearest_s(&rd.pts, &rd.s, *c))
                .filter(|v| *v < s0 - 0.01)
                .fold(f64::NEG_INFINITY, f64::max);
            let h_before = rd.prof.at(before);
            let level = six.f64(&["levels", "ferry_pad", "level_m"])?;
            defs[k].mods.push(Mod::Ferry {
                s0,
                before,
                h_before,
                level,
            });
        }
    }
    // The harbour.
    {
        let h = inp.pts(six.str(&["levels", "harbour", "outline"])?)?;
        let level = six.f64(&["levels", "harbour", "level_m"])?;
        for id in ["road.south", "road.seaB"] {
            let k = by(&defs, id)?;
            let rd = &defs[k];
            let (mut s0, mut s1) = (f64::INFINITY, f64::NEG_INFINITY);
            for (i, p) in rd.pts.iter().enumerate() {
                if in_poly(&h, p[0], p[1]) {
                    s0 = s0.min(rd.s[i]);
                    s1 = s1.max(rd.s[i]);
                }
            }
            let cs: Vec<f64> = rd.control.iter().map(|c| rd.nearest_sample(*c)).collect();
            let before = cs
                .iter()
                .copied()
                .filter(|v| *v < s0 - 0.01)
                .fold(f64::NEG_INFINITY, f64::max);
            let after = cs
                .iter()
                .copied()
                .filter(|v| *v > s1 + 0.01)
                .fold(f64::INFINITY, f64::min);
            let h_before = if before.is_finite() {
                rd.prof.at(before)
            } else {
                level
            };
            let h_after = if after.is_finite() {
                rd.prof.at(after)
            } else {
                level
            };
            defs[k].mods.push(Mod::Harbour {
                s0,
                s1,
                before,
                h_before,
                after,
                h_after,
                level,
            });
        }
    }
    // The bridges over water: a level deck, the road ramped to it.
    let river = river_model(inp, six)?;
    let brook = brook_model(inp, six)?;
    let overlap = six.f64(&["bridges", "overlap_m"])?;
    let ramp = six.f64(&["bridges", "ramp_run_per_rise"])?;
    for c in six.list(&["bridges", "crossings"])? {
        let road = c
            .get("road")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("a crossing of [bridges] names no road"))?;
        let water = c
            .get("water")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("a crossing of [bridges] names no water"))?;
        let at = c
            .get("at_m")
            .and_then(super::super::valley::pt)
            .ok_or_else(|| anyhow!("a crossing of [bridges] has no at_m"))?;
        let k = by(&defs, road)?;
        let rd = &defs[k];
        let sc = rd.nearest_sample(at);
        let w = if water == "brook" { &brook } else { &river };
        let ws = nearest_s(&w.pts, &w.s, at);
        let (level, hw) = (w.level_at(ws), w.hw);
        let tr = tangent_at(&rd.pts, &rd.s, sc, 8.0);
        let tw = tangent_at(&w.pts, &w.s, ws, 8.0);
        let sin_t = (tr[0] * tw[1] - tr[1] * tw[0]).abs();
        let cos_t = (tr[0] * tw[0] + tr[1] * tw[1]).abs();
        let half = (hw / sin_t.max(0.2)) + (rd.a * cos_t / sin_t.max(0.2)) + overlap;
        let clearance = six.f64(&[
            "bridges",
            "clearance_m",
            if water == "brook" { "brook" } else { "river" },
        ])?;
        let top = rd.height(sc).max(level + clearance);
        let pre = rd.mods.len();
        let (e0, e1) = (sc - half, sc + half);
        let (h0, h1) = (rd.height_before(e0, pre), rd.height_before(e1, pre));
        let (r0, r1) = ((top - h0).abs() * ramp, (top - h1).abs() * ramp);
        defs[k].mods.push(Mod::Deck {
            e0,
            e1,
            top,
            h0,
            h1,
            r0,
            r1,
        });
    }
    // The decks of the ways out: the harbour road to the Sea Bridge, the marsh road to the
    // Old Causeway.
    for (id, deck) in [("road.seaB", "sea_bridge"), ("road.southW", "old_causeway")] {
        let top = six.f64(&[deck, "deck_top_m"])?;
        let k = by(&defs, id)?;
        let rd = &defs[k];
        let l = rd.s[rd.s.len() - 1];
        let r = (top - rd.height(l)).abs() * ramp;
        defs[k].mods.push(Mod::End {
            l,
            r,
            top,
            run: ramp,
        });
    }
    Ok(Roads { roads: defs })
}

/// The roads' template over every node within reach of a road, outside the City (2.5).
pub fn apply_roads(g: &mut Ground, inp: &Inputs, six: &Six, rs: &Roads) -> Result<()> {
    let dead: Vec<String> = six
        .list(&["roads", "dead_ends"])?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let defs = &rs.roads;
    let city = g.city;
    // W5's North Road pad rule (W5 2.4, "At the gate"): level at the pad's height to its
    // north edge, then straight to the next control point's height (as the pair's roads).
    let north = &defs[0];
    let pad_level = inp.f64(&["city", "levels_m", "north_gate_pad", "level_m"])?;
    let pad_y = inp.f64s(&["city", "levels_m", "north_gate_pad", "y_m"])?;
    let pad_edge = north
        .pts
        .iter()
        .position(|p| p[1] >= pad_y[1])
        .map(|k| north.s[k])
        .ok_or_else(|| anyhow!("road.north never reaches the pad's north edge"))?;
    let (north_v, north_at) = super::super::geom::along(
        &north.pts,
        &north.s,
        &north.control,
        &inp.f64s(&["roads", "road.north", "profile_m"])?,
    )
    .ok_or_else(|| anyhow!("road.north's control points are off its line"))?;
    let next = (north.s[north_at[1]], north_v[north_at[1]]);
    let idx = SegIndex::new(
        defs.iter()
            .map(|d| Indexed::new(d.pts.clone(), d.a + 60.0))
            .collect(),
    );
    let all: Vec<P> = defs.iter().flat_map(|d| d.pts.iter().copied()).collect();
    let n = g.sheet.w * g.sheet.h;
    g.road_at = vec![f32::NAN; n];
    g.road_of = vec![0; n];
    for (n, x, y) in nodes(g, grown(&all, 80.0)) {
        if g.zone[n] == city {
            continue;
        }
        let mut qs = idx.query(x, y);
        qs.retain(|q| {
            let rd = &defs[q.line];
            !((q.k == 0 && q.t <= 0.0 && dead.contains(&format!("{} start", rd.id)))
                || (q.k == rd.pts.len() - 2
                    && q.t >= 1.0
                    && dead.contains(&format!("{} end", rd.id))))
        });
        if qs.is_empty() {
            continue;
        }
        qs.sort_by(|a, b| a.d.total_cmp(&b.d));
        let q = qs[0];
        let rd = &defs[q.line];
        if rd.built.is_some_and(|b| q.s > b) {
            continue;
        }
        let mut h = rd.height(q.s);
        if q.line == 0 && q.s < next.0 {
            h = if q.s <= pad_edge {
                pad_level
            } else {
                pad_level + (next.1 - pad_level) * (q.s - pad_edge) / (next.0 - pad_edge)
            };
        }
        if q.d <= rd.a {
            g.z[n] = h;
            g.tag[n] = tag::ROAD;
            g.road_at[n] = q.d as f32;
            g.road_of[n] = (q.line + 1) as u8;
            continue;
        }
        let z = bank(g.z[n], h, q.d - rd.a);
        if z != g.z[n] {
            g.z[n] = z;
            if g.tag[n] == 0 {
                g.tag[n] = tag::ROAD;
            }
        }
    }
    Ok(())
}

fn has_road(g: &Ground, n: usize) -> bool {
    g.road_at.get(n).is_some_and(|v| !v.is_nan())
}

/// The shore's seaward profile `e` metres out from the line where the ground is `b` (2.9).
pub fn shore_profile(six: &Six, e: f64, b: f64) -> Result<f64> {
    let run = six.f64(&["shore", "beach_run_per_rise"])?;
    let shelf_run = six.f64(&["shore", "shelf_run_per_rise"])?;
    let shelf_to = six.f64(&["shore", "shelf_to_m"])?;
    let beyond = six.f64(&["shore", "beyond_run_per_rise"])?;
    let w = -waist(six)?;
    let e1 = (b - w) * run;
    if e <= e1 {
        return Ok(b - e / run);
    }
    let e2 = e1 + (w - shelf_to) * shelf_run;
    if e <= e2 {
        return Ok(w - (e - e1) / shelf_run);
    }
    Ok(shelf_to - (e - e2) / beyond)
}

/// The world's edge (2.9 to 2.12, `edges`): the gorge, the cliffs and their lip, the cove and
/// its beach, the shore; then low ground.
pub fn edges(g: &mut Ground, inp: &Inputs, six: &Six, ed: &Edges) -> Result<()> {
    // The gorge: west of its line; the rim is the line, the face at 3 in 1, the sea on its
    // floor.
    {
        let pl = &ed.gorge_ext;
        let ss = arcs(pl);
        let idx = SegIndex::new(vec![Indexed::new(pl.clone(), 900.0)]);
        let face = six.f64(&["gorge", "face_rise_per_run"])?;
        let north = six.f64(&["gorge", "floor_north_m"])?;
        let south = six.f64(&["gorge", "floor_south_m"])?;
        let fy = six.f64s(&["gorge", "floor_y_m"])?;
        let from = six.f64(&["gorge", "far_wall", "from_m"])?;
        let to = six.f64(&["gorge", "far_wall", "to_m"])?;
        let over = six.f64(&["gorge", "far_wall", "over_rim_m"])?;
        let beyond = six.f64(&["gorge", "far_wall", "beyond_m"])?;
        let beyond_over = six.f64(&["gorge", "far_wall", "beyond_over_m"])?;
        let wall = FarWall::read(six)?;
        let s_len = ss[ss.len() - 1];
        for (n, x, y) in nodes(g, [-4864.0, -3600.0, -5120.0, ed.gorge_top_y]) {
            if g.zone[n] >= 0 || !ed.west_of_gorge(x, y) {
                continue;
            }
            let Some(r) = idx.one(x, y) else { continue };
            let p = pt_at(pl, &ss, r.s);
            let rim = bicubic(&g.grid, p[0], p[1]);
            let fl = south + (north - south) * ((y - fy[0]) / (fy[1] - fy[0])).clamp(0.0, 1.0);
            let profile = |d: f64| {
                if d < from {
                    fl.max(rim - face * d)
                } else if d < to {
                    fl + (rim + over - fl) * (d - from) / (to - from)
                } else {
                    rim + over + beyond * ((d - to) / beyond_over).min(1.0)
                }
            };
            let z = match &wall {
                Some(fw) if r.d > from => {
                    fw.shape(x, y, r.d, r.s, s_len, [from, to], fl, rim + over, &profile)
                }
                _ => profile(r.d),
            };
            g.z[n] = z;
            g.tag[n] = tag::GORGE;
        }
    }
    // The cliffs: the lip (landward, raise) and the face (seaward, down to 8 m under the sea).
    let cliffs = inp.pts(six.str(&["cliffs", "line"])?)?;
    let css = arcs(&cliffs);
    let cove_s = six.f64(&["cove", "cliffs_s_m"])?;
    let cove_half = six.f64(&["cove", "beach_half_width_m"])?;
    {
        let l = css[css.len() - 1];
        let ctrl = points(
            &inp.plan["world"]["edges"]["cliffs"]["control"]["m"],
            "cliffs",
        )?;
        let top = Profile::new(&cliffs, &ctrl, &six.f64s(&["cliffs", "top_m"])?)?;
        let idx = SegIndex::new(vec![Indexed::new(cliffs.clone(), 120.0)]);
        let fade = six.f64(&["cliffs", "end_fade_m"])?;
        let lip_flat = six.f64(&["cliffs", "lip_flat_m"])?;
        let lip_run = six.f64(&["cliffs", "lip_run_per_rise"])?;
        let face = six.f64(&["cliffs", "face_rise_per_run"])?;
        for (n, x, y) in nodes(g, grown(&cliffs, 120.0)) {
            let Some(r) = idx.one(x, y) else { continue };
            if r.s <= 0.01 || r.s >= l - 0.01 {
                continue;
            }
            let f = (r.s / fade).min((l - r.s) / fade).min(1.0);
            let t = top.at(r.s);
            if !right_of(&cliffs, r.k, x, y) {
                let lip = t - (r.d - lip_flat).max(0.0) / lip_run;
                if lip > g.z[n] {
                    g.z[n] += (lip - g.z[n]) * f;
                    g.tag[n] = tag::LIP;
                }
                continue;
            }
            if (r.s - cove_s).abs() <= cove_half {
                continue;
            }
            let fz = t - face * r.d;
            let target = if fz > -8.0 { fz } else { g.z[n].min(-8.0) };
            g.z[n] += (target - g.z[n]) * f;
            g.tag[n] = tag::CLIFF;
        }
    }
    // The cove: a gap down to a beach (cut only), and the beach (within its stretch).
    {
        let p0 = pt_at(&cliffs, &css, cove_s);
        let t = tangent_at(&cliffs, &css, cove_s, 8.0);
        let inl = [-t[1], t[0]];
        let inland = six.f64(&["cove", "inland_m"])?;
        let p1 = [p0[0] + inl[0] * inland, p0[1] + inl[1] * inland];
        let top_in = n1_at(g, p1[0], p1[1]);
        let gap = vec![p1, p0];
        let gs = arcs(&gap);
        let half = six.f64(&["cove", "floor_width_m"])? / 2.0;
        let beach = six.f64(&["cove", "beach_m"])?;
        let gidx = SegIndex::new(vec![Indexed::new(gap.clone(), 120.0)]);
        for (n, x, y) in nodes(
            g,
            [
                p0[0].min(p1[0]) - 140.0,
                p0[0].max(p1[0]) + 140.0,
                p0[1].min(p1[1]) - 140.0,
                p0[1].max(p1[1]) + 140.0,
            ],
        ) {
            let Some(r) = gidx.one(x, y) else { continue };
            let fl = top_in + (beach - top_in) * r.s / gs[1];
            let e = (r.d - half).max(0.0);
            let p = fl + pit_face(e);
            if p < g.z[n] {
                g.z[n] = p;
                g.tag[n] = tag::COVE;
            }
        }
        let cidx = SegIndex::new(vec![Indexed::new(cliffs.clone(), 140.0)]);
        for (n, x, y) in nodes(
            g,
            [p0[0] - 140.0, p0[0] + 140.0, p0[1] - 160.0, p0[1] + 40.0],
        ) {
            let Some(r) = cidx.one(x, y) else { continue };
            if (r.s - cove_s).abs() > cove_half || !right_of(&cliffs, r.k, x, y) {
                continue;
            }
            let p = shore_profile(six, r.d, beach)?;
            g.z[n] = g.z[n].max(beach.min(p)).min(p);
            g.tag[n] = tag::COVE;
        }
    }
    // The shore: the beaches, raised landward, cut seaward; not over a road's formation.
    {
        let from = six.f64(&["shore", "from_s_m"])?;
        let to = six.f64(&["shore", "to_s_m"])?;
        let beach = six.f64(&["shore", "beach_m"])?;
        let run = six.f64(&["shore", "beach_run_per_rise"])?;
        let (sub, sub_s) = stretch(&ed.coast, from - 1.0, to + 1.0);
        let idx = SegIndex::new(vec![Indexed {
            pts: sub.clone(),
            s: sub_s,
            reach: 130.0,
        }]);
        for (n, x, y) in nodes(g, grown(&sub, 130.0)) {
            if ed.west_of_gorge(x, y) || has_road(g, n) {
                continue;
            }
            let Some(r) = idx.one(x, y) else { continue };
            if r.s < from || r.s > to {
                continue;
            }
            if !right_of(&sub, r.k, x, y) {
                if r.d > run {
                    continue;
                }
                let v = beach + r.d / run;
                if v > g.z[n] {
                    g.z[n] = v;
                    g.tag[n] = tag::SHORE;
                }
                continue;
            }
            let p = shore_profile(six, r.d, beach)?;
            if p < g.z[n] {
                g.z[n] = p;
                g.tag[n] = tag::SHORE;
            }
        }
    }
    // No inland ground of the six zones under the sea (2.12).
    {
        let min = six.f64(&["low_ground", "min_m"])?;
        let inland = six.f64(&["low_ground", "inland_of_coast_m"])?;
        let six6: Vec<i8> = super::ZONES
            .iter()
            .map(|(id, _)| inp.zone_index(id).map(|z| z as i8))
            .collect::<Result<_>>()?;
        let cidx = SegIndex::new(vec![Indexed::new(ed.coast.clone(), inland)]);
        for (n, x, y) in nodes(g, [-4864.0, 4864.0, -5120.0, 4864.0]) {
            if !six6.contains(&g.zone[n]) || g.z[n] >= min {
                continue;
            }
            if !cidx.query(x, y).is_empty() {
                continue;
            }
            g.z[n] = min;
        }
    }
    Ok(())
}

/// The lake's and the tarn's shores (2.8): a beach that holds the water outside, a wading
/// shelf and the drop inside.
pub fn lake_and_tarn(g: &mut Ground, inp: &Inputs, six: &Six) -> Result<()> {
    let w = waist(six)?;
    let drop = six.f64(&["water", "drop_to_m"])?;
    for (key, tg) in [("lake", tag::LAKE_SHORE), ("tarn", tag::TARN_SHORE)] {
        let pl = inp.pts(six.str(&["water", key, "line"])?)?;
        let level = six.f64(&["water", key, "level_m"])?;
        let beach = six.f64(&["water", key, "beach_m"])?;
        let shelf = six.f64(&["water", key, "shelf_m"])?;
        let idx = SegIndex::new(vec![Indexed::new(ring(&pl), beach.max(60.0) + 4.0)]);
        for (n, x, y) in nodes(g, grown(&pl, beach + 8.0)) {
            if has_road(g, n) {
                continue;
            }
            let inside = in_poly(&pl, x, y);
            let d = idx.one(x, y).map_or(f64::INFINITY, |q| q.d);
            if !inside {
                if d > beach {
                    continue;
                }
                let v = level + 0.3 + d / 20.0;
                if v > g.z[n] {
                    g.z[n] = v;
                    g.tag[n] = tg;
                }
                continue;
            }
            let v = if d <= shelf {
                level - w * d / shelf
            } else {
                (level - drop).max(level - w - (d - shelf) / 2.0)
            };
            if v < g.z[n] {
                g.z[n] = v;
                g.tag[n] = tg;
            }
        }
    }
    Ok(())
}

/// A channel (2.7, `applyChannel`): within its half width the bed and banks; beyond, the
/// template to the bank top, not over a road's formation; it ends square at its mouth.
pub fn apply_channel(g: &mut Ground, m: &Channel, tg: u8) {
    let (mut sub, mut sub_s) = (Vec::new(), Vec::new());
    for (k, p) in m.pts.iter().enumerate() {
        if m.s[k] >= m.s0 - 6.0 {
            sub.push(*p);
            sub_s.push(m.s[k]);
        }
    }
    let reach = m.hw + 40.0;
    let last = sub.len() - 2;
    let idx = SegIndex::new(vec![Indexed {
        pts: sub.clone(),
        s: sub_s,
        reach,
    }]);
    let run = 1.5;
    for (n, x, y) in nodes(g, grown(&sub, reach)) {
        let Some(r) = idx.one(x, y) else { continue };
        if r.s < m.s0 || (r.k == last && r.t >= 1.0) {
            continue;
        }
        let level = m.level_at(r.s);
        let bed = level - m.depth;
        let t = m.bank_top_at(r.s);
        if r.d <= m.hw {
            let wb = m.hw - run * (t - bed);
            g.z[n] = if r.d <= wb {
                bed
            } else {
                t.min(bed + (r.d - wb) / run)
            };
            g.tag[n] = tg;
            continue;
        }
        if has_road(g, n) {
            continue;
        }
        let z = bank(g.z[n], t, r.d - m.hw);
        if z != g.z[n] {
            g.z[n] = z;
            if g.tag[n] == 0 {
                g.tag[n] = tg;
            }
        }
    }
}

/// The level areas of the six zones, the quay, the pans and the East Tunnel's notch (2.15,
/// 2.9, 2.14, `levels`).
pub fn levels(g: &mut Ground, inp: &Inputs, six: &Six) -> Result<()> {
    fn level(g: &mut Ground, inside: &dyn Fn(f64, f64) -> f64, bb: [f64; 4], l: f64) {
        for (n, x, y) in nodes(g, [bb[0] - 40.0, bb[1] + 40.0, bb[2] - 40.0, bb[3] + 40.0]) {
            let e = inside(x, y);
            if e <= 0.0 {
                g.z[n] = l;
                g.tag[n] = tag::LEVEL;
                continue;
            }
            if e > 40.0 {
                continue;
            }
            let z = bank(g.z[n], l, e);
            if z != g.z[n] {
                g.z[n] = z;
                if g.tag[n] == 0 {
                    g.tag[n] = tag::LEVEL;
                }
            }
        }
    }
    // The harbour.
    {
        let h = inp.pts(six.str(&["levels", "harbour", "outline"])?)?;
        let hi = SegIndex::new(vec![Indexed::new(ring(&h), 44.0)]);
        let inside = |x: f64, y: f64| {
            if in_poly(&h, x, y) {
                0.0
            } else {
                hi.one(x, y).map_or(99.0, |q| q.d)
            }
        };
        level(
            g,
            &inside,
            bounds(&h),
            six.f64(&["levels", "harbour", "level_m"])?,
        );
    }
    // The quay.
    {
        let coast = inp.pts(six.str(&["quay", "line"])?)?;
        let from = six.f64(&["quay", "from_s_m"])?;
        let to = six.f64(&["quay", "to_s_m"])?;
        let (sub, sub_s) = stretch(&coast, from, to);
        let lv = six.f64(&["quay", "level_m"])?;
        let landward = six.f64(&["quay", "landward_m"])?;
        let berth = six.f64(&["quay", "berth_m"])?;
        let berth_reach = six.f64(&["quay", "berth_reach_m"])?;
        let idx = SegIndex::new(vec![Indexed {
            pts: sub.clone(),
            s: sub_s,
            reach: 60.0,
        }]);
        for (n, x, y) in nodes(g, grown(&sub, 60.0)) {
            let Some(r) = idx.one(x, y) else { continue };
            let end = (from - r.s).max(0.0).max(r.s - to);
            if end > 0.0 {
                continue;
            }
            if !right_of(&sub, r.k, x, y) {
                if r.d <= landward {
                    g.z[n] = lv;
                    g.tag[n] = tag::QUAY;
                    continue;
                }
                let z = bank(g.z[n], lv, r.d - landward);
                if z != g.z[n] {
                    g.z[n] = z;
                    if g.tag[n] == 0 {
                        g.tag[n] = tag::QUAY;
                    }
                }
                continue;
            }
            let p = if r.d <= berth_reach {
                berth
            } else {
                berth + (r.d - berth_reach) / 4.0
            };
            if p < g.z[n] {
                g.z[n] = p;
                g.tag[n] = tag::QUAY;
            }
        }
    }
    // The four pads.
    for key in ["ferry_pad", "salt_yard", "lighthouse_pad", "beacon_pad"] {
        let at = six.pt(&["levels", key, "at_m"])?;
        let size = six.f64s(&["levels", key, "size_m"])?;
        let (hx, hy) = (size[0] / 2.0, size[1] / 2.0);
        let inside = move |x: f64, y: f64| {
            ((x - at[0]).abs() - hx)
                .max(0.0)
                .hypot(((y - at[1]).abs() - hy).max(0.0))
        };
        level(
            g,
            &inside,
            [at[0] - hx, at[0] + hx, at[1] - hy, at[1] + hy],
            six.f64(&["levels", key, "level_m"])?,
        );
    }
    // The pans: cut into the flats.
    {
        let size = six.f64s(&["pans", "size_m"])?;
        let (hx, hy) = (size[0] / 2.0, size[1] / 2.0);
        let floor = six.f64(&["pans", "floor_m"])?;
        let run = six.f64(&["pans", "side_run_per_rise"])?;
        for p in pans(inp)? {
            let [cx, cy] = p;
            for (n, x, y) in nodes(
                g,
                [cx - hx - 4.0, cx + hx + 4.0, cy - hy - 4.0, cy + hy + 4.0],
            ) {
                let e = ((x - cx).abs() - hx)
                    .max(0.0)
                    .hypot(((y - cy).abs() - hy).max(0.0));
                let v = floor + e / run;
                if v < g.z[n] {
                    g.z[n] = v;
                    g.tag[n] = tag::PAN;
                }
            }
        }
    }
    // The East Tunnel's notch: its floor level, its sides a pit's faces, its back face 3 in 1
    // with no toe.
    {
        let xs = six.f64s(&["east_tunnel_notch", "x_m"])?;
        let ys = six.f64s(&["east_tunnel_notch", "y_m"])?;
        let floor = six.f64(&["east_tunnel_notch", "floor_m"])?;
        for (n, x, y) in nodes(g, [xs[0] - 10.0, xs[1] + 40.0, ys[0] - 40.0, ys[1] + 40.0]) {
            if x < xs[0] {
                continue;
            }
            let ex = (x - xs[1]).max(0.0);
            let ey = (ys[0] - y).max(0.0).max(y - ys[1]);
            if ex == 0.0 && ey == 0.0 {
                g.z[n] = floor;
                g.tag[n] = tag::NOTCH;
                continue;
            }
            let v = if ex > 0.0 {
                floor + 3.0 * ex.hypot(ey)
            } else {
                floor + pit_face(ey)
            };
            if v < g.z[n] {
                g.z[n] = v;
                g.tag[n] = tag::NOTCH;
            }
        }
    }
    Ok(())
}

/// The six salt pans' middles (the plan's `water.salt_pans`).
pub fn pans(inp: &Inputs) -> Result<Vec<P>> {
    inp.plan["water"]["salt_pans"]
        .as_array()
        .ok_or_else(|| anyhow!("the plan has no salt pans"))?
        .iter()
        .map(|p| {
            let m = &p["at"]["m"];
            match (
                m.get(0).and_then(|v| v.as_f64()),
                m.get(1).and_then(|v| v.as_f64()),
            ) {
                (Some(x), Some(y)) => Ok([x, y]),
                _ => Err(anyhow!("a salt pan has no place")),
            }
        })
        .collect()
}

/// The three new gates' pads (after the streets, as W5's North Gate pad).
pub fn gate_pads(g: &mut Ground, six: &Six) -> Result<()> {
    for gt in gates(six)? {
        let r = gt.pad;
        for (n, x, y) in nodes(g, [r[0] - 40.0, r[1] + 40.0, r[2] - 40.0, r[3] + 40.0]) {
            let ex = (r[0] - x).max(0.0).max(x - r[1]);
            let ey = (r[2] - y).max(0.0).max(y - r[3]);
            let e = ex.hypot(ey);
            if e == 0.0 {
                g.z[n] = gt.sill;
                g.tag[n] = tag::GATE_PAD;
                continue;
            }
            let z = bank(g.z[n], gt.sill, e);
            if z != g.z[n] {
                g.z[n] = z;
                if g.tag[n] == 0 {
                    g.tag[n] = tag::GATE_PAD;
                }
            }
        }
    }
    Ok(())
}

/// What the hollow fill did.
#[derive(Clone, Debug, Default)]
pub struct Filled {
    pub nodes: usize,
    pub most: f64,
    pub at: P,
}

/// No pocket a fallen body cannot leave (2.13, `fillHollows`): on every node outside Quarry
/// Hills, the City and Monastery Valley, a node more than 1 m under its spill level (the
/// highest ground on the lowest 8-neighbour path to an outlet) is raised to 1 m under it.
/// Outlets: the sea (ground under 0 m), the lake and the tarn, the channels, the pans, the
/// pits, the notches, the sheet's border and the nodes of the three zones left out.
pub fn fill_hollows(g: &mut Ground, inp: &Inputs, six: &Six, ed: &Edges) -> Result<Filled> {
    let under = six.f64(&["hollows", "fill_to_under_spill_m"])?;
    let keep: Vec<i8> = ["qh", "city", "mv"]
        .iter()
        .map(|z| inp.zone_index(z).map(|k| k as i8))
        .collect::<Result<_>>()?;
    let chan = [
        tag::RIVER,
        tag::STREAM,
        tag::BROOK,
        tag::PAN,
        tag::PIT,
        tag::NOTCH,
    ];
    let (w, h) = (g.sheet.w, g.sheet.h);
    let n = w * h;
    let mut heap: std::collections::BinaryHeap<Low> = std::collections::BinaryHeap::new();
    let mut seen = vec![false; n];
    for j in 0..h {
        for i in 0..w {
            let k = j * w + i;
            let (x, y) = (g.sheet.x(i), g.sheet.y(j));
            let out = i == 0
                || j == 0
                || i == w - 1
                || j == h - 1
                || g.z[k] < 0.0
                || keep.contains(&g.zone[k])
                || chan.contains(&g.tag[k])
                || ed.in_lake(x, y)
                || ed.in_tarn(x, y);
            if out {
                seen[k] = true;
                heap.push(Low(g.z[k], k));
            }
        }
    }
    let mut f = Filled::default();
    while let Some(Low(l, c)) = heap.pop() {
        let (ci, cj) = ((c % w) as i64, (c / w) as i64);
        for dj in -1..=1i64 {
            for di in -1..=1i64 {
                if di == 0 && dj == 0 {
                    continue;
                }
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= w as i64 || j >= h as i64 {
                    continue;
                }
                let nb = j as usize * w + i as usize;
                if seen[nb] {
                    continue;
                }
                seen[nb] = true;
                let sp = g.z[nb].max(l);
                if sp - g.z[nb] > under {
                    let by = sp - under - g.z[nb];
                    if by > f.most {
                        f.most = by;
                        f.at = [g.sheet.x(i as usize), g.sheet.y(j as usize)];
                    }
                    g.z[nb] = sp - under;
                    f.nodes += 1;
                }
                heap.push(Low(sp, nb));
            }
        }
    }
    Ok(f)
}

/// A node by its spill level, the lowest first out of a max-heap.
#[derive(Clone, Copy, PartialEq)]
struct Low(f64, usize);

impl Eq for Low {}

impl PartialOrd for Low {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Low {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

/// The lake path's line (decision 2, `[roads.lake_path]`): a uniform Catmull-Rom spline
/// through its points, sampled every 6 m.
pub fn lake_path(six: &Six) -> Result<Vec<P>> {
    Ok(catmull(&six.pts(&["roads", "lake_path", "points_m"])?, 6.0))
}

/// The world's-edge mountains of the country outside the valley's stretch (G16, `[mountains]`;
/// docs/WORLD.md 17): beyond `edge.mountains` on the east (Sea Cliffs and Lake Country) and on
/// the north-west (Quarry Hills and High Moor), the valley's rule of G13 (a skyline of peaks
/// and saddles, buttresses and gullies down the faces) with the same numbers, each stretch
/// between two points of the line fading to nothing over its ends, so that it meets the
/// valley's at the corners. What a body may come to is kept as the valley's rule keeps it:
/// every node of a zone, every node another rule wrote (the notches, the gorge, the roads),
/// and what a flood from them reaches over cells gentler than the keep's slope. Last of the
/// country's rules, after the valley's.
pub fn mountains(
    g: &mut Ground,
    inp: &Inputs,
    six: &Six,
) -> Result<Vec<super::super::valley::ground::Mountains>> {
    let Some(table) = six.params.get("mountains").and_then(|v| v.as_table()) else {
        return Ok(Vec::new());
    };
    let stretches = table
        .get("stretches")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow!("[mountains] stretches is not a list"))?;
    let mut rules = Vec::new();
    for st in stretches {
        let mut rule = table.clone();
        rule.remove("stretches");
        let st = st
            .as_table()
            .ok_or_else(|| anyhow!("[mountains] a stretch is not a table"))?;
        for (k, v) in st {
            if k != "name" {
                rule.insert(k.clone(), v.clone());
            }
        }
        let mut params = toml::Table::new();
        params.insert("mountains".into(), toml::Value::Table(rule));
        let name = st.get("name").and_then(|n| n.as_str()).unwrap_or("?");
        rules.push((
            name.to_string(),
            super::super::valley::Valley {
                dir: six.dir.clone(),
                params,
                palette: Vec::new(),
                narrows_open: false,
            },
        ));
    }
    // A tile of quarter units that the rule would make rise more than a quarter unit's u16
    // holds (512 m) turns to half units, its edges included, and every node of it is rounded
    // anew (and one of half units it would lower under that turns back): where such a tile
    // holds a zone's node or another rule's, the rule's raise is capped under a ceiling of the
    // tile's lowest node and `cap.rise_m`, rising at `cap.rise_per_run` away from the tile so
    // that no step stands at its edge; where such a tile was of half units, its highest node
    // is not lowered, nor the ground round it under a cone at that slope; and the rule runs
    // again until no such tile turns.
    let cap = |k: &str| {
        table
            .get("cap")
            .and_then(|c| c.get(k))
            .and_then(super::super::valley::num)
            .ok_or_else(|| anyhow!("[mountains] cap {k} is not a number"))
    };
    let (cap_rise, cap_slope) = (cap("rise_m")?, cap("rise_per_run")?);
    // Outside every zone within `strip_m` of a zone's node a body may stand (W8 15.1: 48 m
    // under the edge's faces, and three nodes round what it reaches): the rule moves none of
    // it, and a node beyond it by at most `strip_rise_per_run` times its distance from it.
    let strip = table
        .get("strip_m")
        .and_then(super::super::valley::num)
        .ok_or_else(|| anyhow!("[mountains] strip_m is not a number"))?;
    let (w, h) = (g.sheet.w, g.sheet.h);
    let r = (strip / g.sheet.step).ceil() as i64;
    let mut held = vec![false; w * h];
    for j in 0..h {
        for i in 0..w {
            let n = g.sheet.idx(i, j);
            if g.zone[n] < 0 {
                continue;
            }
            let edge = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(di, dj)| {
                    let (a, b) = (i as i64 + di, j as i64 + dj);
                    a >= 0
                        && b >= 0
                        && (a as usize) < w
                        && (b as usize) < h
                        && g.zone[g.sheet.idx(a as usize, b as usize)] < 0
                });
            if !edge {
                continue;
            }
            for dj in -r..=r {
                for di in -r..=r {
                    let (a, b) = (i as i64 + di, j as i64 + dj);
                    if a < 0 || b < 0 || a as usize >= w || b as usize >= h {
                        continue;
                    }
                    let m = g.sheet.idx(a as usize, b as usize);
                    if g.zone[m] < 0
                        && g.tag[m] == super::super::ground::shaped::NATURAL
                        && ((di * di + dj * dj) as f64).sqrt() <= r as f64
                    {
                        held[m] = true;
                    }
                }
            }
        }
    }
    // the distance from the strip and the zones (8 neighbours, two passes), in metres
    let mut dist: Vec<f64> = (0..w * h)
        .map(|n| {
            if held[n] || g.zone[n] >= 0 {
                0.0
            } else {
                f64::INFINITY
            }
        })
        .collect();
    let (d1, d2) = (g.sheet.step, g.sheet.step * std::f64::consts::SQRT_2);
    for pass in 0..2 {
        let order: Vec<usize> = if pass == 0 {
            (0..w * h).collect()
        } else {
            (0..w * h).rev().collect()
        };
        let sgn: i64 = if pass == 0 { -1 } else { 1 };
        for n in order {
            let (i, j) = ((n % w) as i64, (n / w) as i64);
            for (di, dj, d) in [(sgn, 0, d1), (0, sgn, d1), (sgn, sgn, d2), (-sgn, sgn, d2)] {
                let (a, b) = (i + di, j + dj);
                if a < 0 || b < 0 || a as usize >= w || b as usize >= h {
                    continue;
                }
                let v = dist[b as usize * w + a as usize] + d;
                if v < dist[n] {
                    dist[n] = v;
                }
            }
        }
    }
    let strip_slope = table
        .get("strip_rise_per_run")
        .and_then(super::super::valley::num)
        .ok_or_else(|| anyhow!("[mountains] strip_rise_per_run is not a number"))?;
    let base = g.z.clone();
    let was = super::super::heights::round(g)?.half;
    let per = g.sheet.per_tile();
    let mut capped: Vec<([usize; 4], f64)> = Vec::new();
    let mut peaks: Vec<usize> = Vec::new();
    loop {
        g.z.clone_from(&base);
        let mut out = Vec::new();
        for (name, v) in &rules {
            out.push(
                super::super::valley::ground::mountains(g, inp, v)
                    .map_err(|e| anyhow!("[mountains] {name}: {e:#}"))?,
            );
        }
        for (n, z) in g.z.iter_mut().enumerate() {
            let lim = strip_slope * dist[n];
            *z = z.clamp(base[n] - lim, base[n] + lim);
        }
        let step = g.sheet.step;
        for &([i0, i1, j0, j1], lo) in &capped {
            let reach = (400.0 / cap_slope / step).ceil() as usize;
            for j in j0.saturating_sub(reach)..=(j1 + reach).min(g.sheet.h - 1) {
                for i in i0.saturating_sub(reach)..=(i1 + reach).min(g.sheet.w - 1) {
                    let di = i0.saturating_sub(i).max(i.saturating_sub(i1)) as f64;
                    let dj = j0.saturating_sub(j).max(j.saturating_sub(j1)) as f64;
                    // `sqrt` of the sum of squares, not `hypot`: the same on every machine
                    // (review RV13 finding 7; the pins are checked byte for byte elsewhere).
                    let ceiling = lo + cap_rise + cap_slope * step * (di * di + dj * dj).sqrt();
                    let n = g.sheet.idx(i, j);
                    if g.z[n] > base[n] && g.z[n] > ceiling {
                        g.z[n] = ceiling.max(base[n]);
                    }
                }
            }
        }
        for &p in &peaks {
            let (pi, pj) = (p % g.sheet.w, p / g.sheet.w);
            let reach = (400.0 / cap_slope / step).ceil() as usize;
            for j in pj.saturating_sub(reach)..=(pj + reach).min(g.sheet.h - 1) {
                for i in pi.saturating_sub(reach)..=(pi + reach).min(g.sheet.w - 1) {
                    let (di, dj) = (i.abs_diff(pi) as f64, j.abs_diff(pj) as f64);
                    let d = (di * di + dj * dj).sqrt() * step;
                    let floor = base[p] - cap_slope * d;
                    let n = g.sheet.idx(i, j);
                    if g.z[n] < base[n] && g.z[n] < floor {
                        g.z[n] = floor.min(base[n]);
                    }
                }
            }
        }
        let now = super::super::heights::round(g)?.half;
        let mut more = false;
        // The holding tiles that still turn their step though their cure is in place (review
        // RV13 finding 6): an error of the build when no cure is left to try.
        let mut stuck = Vec::new();
        for at in now.symmetric_difference(&was) {
            let (i0, j0) = super::super::heights::tile_nodes(&g.sheet, *at);
            let nodes: Vec<usize> = (j0..=j0 + per)
                .flat_map(|j| (i0..=i0 + per).map(move |i| (i, j)))
                .map(|(i, j)| g.sheet.idx(i, j))
                .collect();
            let holds = nodes.iter().any(|&n| {
                g.zone[n] >= 0 || held[n] || g.tag[n] != super::super::ground::shaped::NATURAL
            });
            let rect = [i0, i0 + per, j0, j0 + per];
            if !holds {
                continue;
            }
            if was.contains(at) {
                // it was of half units: its highest node is not lowered, nor the ground
                // round it over a cone at the same slope
                let top = *nodes
                    .iter()
                    .max_by(|&&a, &&b| base[a].total_cmp(&base[b]))
                    .unwrap_or(&nodes[0]);
                if !peaks.contains(&top) {
                    peaks.push(top);
                    more = true;
                } else {
                    stuck.push(*at);
                }
            } else if !capped.iter().any(|c| c.0 == rect) {
                let lo = nodes.iter().map(|&n| base[n]).fold(f64::INFINITY, f64::min);
                capped.push((rect, lo));
                more = true;
            } else {
                stuck.push(*at);
            }
        }
        if !more {
            if !stuck.is_empty() {
                bail!(
                    "[mountains] {} tiles holding a zone's ground still turn their height step                      after their cure (columns and rows): {stuck:?}",
                    stuck.len()
                );
            }
            return Ok(out);
        }
    }
}

/// The gorge's far wall shaped (G16, `[gorge] far_wall_relief`; docs/WORLD.md 17): it was one
/// smooth ramp from the floor to the sheet's edge, a curtain across the view from the Broken
/// Bridge and the rim. Gullies cut back into it between buttresses running down it, ledges
/// break it into bands by height, and its top is broken; nothing at its foot (the floor, the
/// water, the bridge's piers keep theirs) nor at the gorge's ends.
struct FarWall {
    gully_m: f64,
    spacing_m: f64,
    warp: f64,
    warp_period_u: u32,
    along: f64,
    vary: f64,
    vary_period_u: u32,
    rib: gm_land::noise::ValueNoise,
    vary_noise: gm_land::noise::ValueNoise,
    ledge_m: f64,
    ledge: f64,
    top_m: f64,
    top_period_u: u32,
    top: gm_land::noise::ValueNoise,
    foot_fade_m: f64,
    end_fade_m: f64,
}

impl FarWall {
    fn read(six: &Six) -> Result<Option<FarWall>> {
        if six
            .params
            .get("gorge")
            .and_then(|g| g.get("far_wall_relief"))
            .is_none()
        {
            return Ok(None);
        }
        let f = |k: &str| six.f64(&["gorge", "far_wall_relief", k]);
        let u = |k: &str| -> Result<u32> { Ok((f(k)? * 32.0).round() as u32) };
        let seed = f("seed")? as u64;
        Ok(Some(FarWall {
            gully_m: f("gully_m")?,
            spacing_m: f("spacing_m")?,
            warp: f("warp")?,
            warp_period_u: u("warp_period_m")?,
            along: f("along")?,
            vary: f("vary")?,
            vary_period_u: u("vary_period_m")?,
            rib: gm_land::noise::ValueNoise::new(seed),
            vary_noise: gm_land::noise::ValueNoise::new(seed ^ 0x5641_5259),
            ledge_m: f("ledge_m")?,
            ledge: f("ledge")?,
            top_m: f("top_m")?,
            top_period_u: u("top_period_m")?,
            top: gm_land::noise::ValueNoise::new(seed ^ 0x544f_5021),
            foot_fade_m: f("foot_fade_m")?,
            end_fade_m: f("end_fade_m")?,
        }))
    }

    /// The wall's height at a node `d` metres west of the gorge's line and `s` along it, from
    /// the plain wall's `profile`; `wall` its foot and top distances, `fl` the floor and `top`
    /// the plain wall's top.
    #[allow(clippy::too_many_arguments)]
    fn shape(
        &self,
        x: f64,
        y: f64,
        d: f64,
        s: f64,
        s_len: f64,
        wall: [f64; 2],
        fl: f64,
        top: f64,
        profile: &dyn Fn(f64) -> f64,
    ) -> f64 {
        let one = gm_land::noise::ONE as f64;
        let smooth = |t: f64| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let w = smooth((d - wall[0]) / self.foot_fade_m)
            * smooth(s / self.end_fade_m)
            * smooth((s_len - s) / self.end_fade_m);
        let (xu, yu) = ((x * 32.0).round() as i64, (y * 32.0).round() as i64);
        // a gully every spacing along the wall, cut back into it down the fall line (the
        // noise drawn out across the wall), deepest at its floor: 0 on a buttress, 1 in a gully
        let warp = self
            .rib
            .fractal((xu as f64 / self.along) as i64, yu, self.warp_period_u, 2)
            as f64
            / one;
        let u = y / self.spacing_m + self.warp * warp;
        let f = u - u.floor();
        let gully = 1.0 - 4.0 * f * (1.0 - f);
        let m = self.vary_noise.value(xu, yu, self.vary_period_u) as f64 / one;
        // never back to the floor: a gully's foot stays on the wall's own foot
        // and fading out over the wall's upper part, so that the top's line is the top's own
        // noise and not a row of notches
        let upper = smooth(((profile(d) - fl) / (top - fl) - 0.55) / 0.35);
        let back = (self.gully_m * gully * (1.0 - self.vary + self.vary * m) * w * (1.0 - upper))
            .min(0.8 * (d - wall[0]));
        let mut z = profile(d - back);
        // ledges: the rise between floor and top in bands of ledge_m, each band's foot
        // gentler and its face steeper (a softened stair), on the wall alone
        if z > fl && z < top && self.ledge_m > 0.0 {
            let h = (z - fl) / self.ledge_m;
            let (k, t) = (h.floor(), h - h.floor());
            let stair =
                k + t - self.ledge * (std::f64::consts::TAU * t).sin() / std::f64::consts::TAU;
            z += (fl + stair * self.ledge_m - z) * w;
        }
        // the top broken: up and down by top_m on the wall's upper half
        let up = smooth(((z - fl) / (top - fl) - 0.5) / 0.5);
        let n = self.top.fractal(xu, yu, self.top_period_u, 2) as f64 / one;
        z + self.top_m * n * up * w
    }
}
