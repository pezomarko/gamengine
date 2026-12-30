//! The valley's ground (study W10 section 2, in W8's order, 2.2): the Old Quarry's tiers and
//! heaps, the valley's ways by W5's template with their bridges, the level areas, the
//! Captain's hollow, the Spring's shelf and cliff, Ridge Wood's shelf, the terraces on the
//! land's contours with the east path over them, the door's cutting, the water (the head
//! reach, the pool, the stream's reaches and the mill's pond, the race, the fishpond), and
//! the hollow fill last. This is W10's reference (`reference/valley.mjs`) rule for rule, run
//! after the pair's ground: every rule of the pair that comes between the valley's in W8's
//! order writes no node of the valley or of its band, so the order is the reference's.

use anyhow::{Context, Result, anyhow, bail};

use gm_land::noise::{ONE, ValueNoise};

use super::super::geom::{Indexed, P, SegIndex, arcs, dist, in_poly};
use super::super::ground::{Ground, bicubic};
use super::super::inputs::{Inputs, points};
use super::Valley;
use super::lines::{
    Profile, bank, bbox, catmull, closed, nearest_s, pit_face, pt_at, rect_dist, tangent_at,
};

/// What shaped a node of the valley, as the reference names them (`valley.mjs` `TAG`: the
/// pair's 0 to 8 kept, the valley's from 40).
pub mod tag {
    pub const ROAD: u8 = 40;
    pub const STREAM: u8 = 41;
    pub const POOL: u8 = 42;
    pub const POND: u8 = 43;
    pub const RACE: u8 = 44;
    pub const HEART: u8 = 45;
    pub const MONASTERY: u8 = 46;
    pub const FARM: u8 = 47;
    pub const QUARRY: u8 = 48;
    pub const HEAP: u8 = 49;
    pub const CUTTING: u8 = 50;
    pub const SHELF: u8 = 51;
    pub const HOLLOW: u8 = 52;
    pub const TERRACE: u8 = 53;
    pub const RIDGE: u8 = 54;
    pub const FILL: u8 = 55;
    pub const HEAD: u8 = 56;
    pub const FISHPOND: u8 = 57;
    pub const MILL: u8 = 58;
    pub const CLIFF: u8 = 60;
    /// The new ground (`relief`, 2026-12-30): natural ground raised by the rolling ground, a
    /// hill or the foothills; the trees, the kinds and the strewn things read it as natural.
    pub const RELIEF: u8 = 61;
    /// W8's stream in the Narrows (the six zones' rule; none in the first build).
    pub const W8_STREAM: u8 = 15;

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
            ROAD => "v_road",
            STREAM => "v_stream",
            POOL => "v_pool",
            POND => "v_pond",
            RACE => "v_race",
            HEART => "v_heart",
            MONASTERY => "v_monastery",
            FARM => "v_farm",
            QUARRY => "v_quarry",
            HEAP => "v_heap",
            CUTTING => "v_cutting",
            SHELF => "v_shelf",
            HOLLOW => "v_hollow",
            TERRACE => "v_terrace",
            RIDGE => "v_ridge",
            FILL => "v_fill",
            HEAD => "v_head",
            FISHPOND => "v_fishpond",
            MILL => "v_mill",
            CLIFF => "v_cliff",
            RELIEF => "v_relief",
            _ => "?",
        }
    }
}

/// W8's waist (the six zones' `[water] waist_u`, 30 units: the architect's answer to W5): a
/// body wades to 0.94 m.
pub const WAIST_M: f64 = 30.0 / 32.0;
/// W8's stream below the valley (the six zones' `[water.stream]`): a weir wherever its design
/// has fallen 3 m, 3 m its half width. The valley's last metres take W8's first reach.
const W8_FALL_M: f64 = 3.0;
const W8_HALF_M: f64 = 3.0;
/// The concept's water heights at `river.upper`'s eleven control points (W10 2.3; W8's
/// `streamModel` and the valley's reference carry the same eleven).
const UPPER_DESIGN_M: [f64; 11] = [
    340.0, 300.0, 262.0, 220.0, 208.0, 204.0, 193.0, 184.0, 175.0, 95.0, 30.0,
];

/// A reach of the stream: from and to (length along `river.upper`), its level, its half width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub s0: f64,
    pub s1: f64,
    pub level: f64,
    pub hw: f64,
    pub kind: ReachKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReachKind {
    Reach,
    Pond,
    /// W8's first reach of the stream, the valley's last metres.
    W8,
}

/// The stream (W10 2.3): `river.upper` from the Spring, its design, its reaches.
pub struct Stream {
    pub pts: Vec<P>,
    pub s: Vec<f64>,
    pub reaches: Vec<Reach>,
    /// The pool's outlet: where the reaches begin.
    pub s_out: f64,
    pub depth: f64,
    pub freeboard: f64,
}

impl Stream {
    /// The reach at length `sv` (the first that runs to it).
    pub fn level_at(&self, sv: f64) -> &Reach {
        self.reaches
            .iter()
            .find(|r| sv <= r.s1)
            .unwrap_or(&self.reaches[self.reaches.len() - 1])
    }

    /// A point of the stream's frame: `s` along it, `off` to the right of the flow.
    pub fn point(&self, s: f64, off: f64) -> P {
        let p = pt_at(&self.pts, &self.s, s);
        let t = tangent_at(&self.pts, &self.s, s, 3.0);
        [p[0] + off * t[1], p[1] - off * t[0]]
    }
}

/// A bridge's deck over the stream (W10 2.7): where along its way, its half length, its top.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug)]
pub struct Deck {
    pub key: String,
    pub s: f64,
    pub half_len: f64,
    pub top: f64,
    /// The reach under it.
    pub level: f64,
    pub mid: P,
    /// Degrees, the way's direction.
    pub yaw: f64,
    e0: f64,
    e1: f64,
    r0: f64,
    r1: f64,
    ramp: f64,
}

/// A way of the valley (W10 2.6): its line, its profile's control points, its formation.
#[derive(Clone, Debug)]
pub struct Way {
    pub id: String,
    pub pts: Vec<P>,
    pub s: Vec<f64>,
    pub cps: Vec<(f64, f64)>,
    /// Half its width, and half its formation (width and shoulders).
    pub half: f64,
    pub a: f64,
    pub reach: f64,
    pub kind: String,
    pub from_s: f64,
    pub deck: Option<Deck>,
}

impl Way {
    /// Its profile before a deck: straight between its control points, level beyond them.
    fn profile(&self, sv: f64) -> f64 {
        let c = &self.cps;
        if sv <= c[0].0 {
            return c[0].1;
        }
        for k in 1..c.len() {
            if sv <= c[k].0 {
                let span = c[k].0 - c[k - 1].0;
                let t = (sv - c[k - 1].0) / if span == 0.0 { 1.0 } else { span };
                return c[k - 1].1 + t * (c[k].1 - c[k - 1].1);
            }
        }
        c[c.len() - 1].1
    }

    /// Its height at length `sv`: the profile, the deck over the stream and the ramps to it.
    pub fn height(&self, sv: f64) -> f64 {
        let h = self.profile(sv);
        let Some(d) = &self.deck else {
            return h;
        };
        if sv >= d.e0 && sv <= d.e1 {
            return d.top;
        }
        if sv < d.e0 && sv > d.e0 - d.r0 {
            return h.max(d.top - (d.e0 - sv) / d.ramp);
        }
        if sv > d.e1 && sv < d.e1 + d.r1 {
            return h.max(d.top - (sv - d.e1) / d.ramp);
        }
        h
    }
}

/// A level area of `[levels]` and the Captain's hollow (W10 2.9).
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug)]
pub struct Level {
    pub key: String,
    pub group: &'static str,
    /// A rectangle (west, east, south, north), or none for the hollow's outline.
    pub rect: Option<[f64; 4]>,
    pub poly: Vec<P>,
    pub level: f64,
    pub no_edge: bool,
    pub pit_faces: bool,
}

/// The mill's race (W10 2.5): its line, the wheel's length along it, its two levels.
#[derive(Clone, Debug)]
pub struct Race {
    pub pl: Vec<P>,
    pub ps: Vec<f64>,
    pub sw: f64,
    pub head: f64,
    pub tail: f64,
}

/// The door's cutting (W10 2.8): its axis, where it begins along it, its length.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug)]
pub struct Cutting {
    pub ax: Vec<P>,
    pub s: Vec<f64>,
    pub s0: f64,
    pub length: f64,
}

/// What the hollow fill did (W10 2.12).
#[derive(Clone, Debug, Default)]
pub struct Filled {
    pub nodes: usize,
    pub valley: usize,
    pub outside: usize,
    pub most: f64,
    pub at: P,
}

/// What the valley's rules made, for what stands on the ground and for the checks.
#[cfg_attr(not(test), allow(dead_code))]
pub struct ValleyGround {
    /// The valley's zone index in the plan's order.
    pub mv: i8,
    pub ways: Vec<Way>,
    pub stream: Stream,
    pub levels: Vec<Level>,
    pub race: Race,
    pub cutting: Cutting,
    /// Each node on a way's formation: its distance from the way's line, NaN off every
    /// formation (W10's `roadAt10`, single precision as the reference keeps it), and the way
    /// (its index + 1).
    pub road_at: Vec<f32>,
    pub road_of: Vec<u8>,
    /// The terraces' outline (W10 2.10).
    pub terraces: Vec<P>,
    /// The pool's centre.
    pub pool: P,
    pub filled: Filled,
    /// The nodes the valley's rules shaped outside every zone (the band), before the
    /// mountains' shape.
    pub band: usize,
    /// What the mountains' rule did (G13).
    pub mountains: Mountains,
    /// What the Spring's shelf over the Leap did (TB-232), in words for the build's notes.
    pub shelf: String,
    /// What the new ground did (`relief`, 2026-12-30), if the valley has it.
    pub relief: Option<super::relief::Relief>,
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

/// The ground of a node array between nodes, on the cell's triangles (the reference's
/// `triAt`).
fn tri_at(g: &Ground, a: &[f64], x: f64, y: f64) -> f64 {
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

/// The rectangle of a box given as west, south, east, north (`rectM`).
fn rect_m(r: &[f64]) -> [f64; 4] {
    [r[0], r[2], r[1], r[3]]
}

fn rect_poly(r: [f64; 4]) -> Vec<P> {
    vec![[r[0], r[2]], [r[1], r[2]], [r[1], r[3]], [r[0], r[3]]]
}

/// The stream's model (W10 2.3, the reference's `streamModel`).
pub fn stream(inp: &Inputs, v: &Valley) -> Result<Stream> {
    let pts = inp.pts(v.str(&["stream", "line"])?)?;
    let s = arcs(&pts);
    let control = points(
        &inp.plan["water"]["river"]["upper"]["control"]["m"],
        "river.upper",
    )?;
    let concept = Profile::new(&pts, &control, &UPPER_DESIGN_M)?;
    let pool_level = v.f64(&["spring", "pool", "level_m"])?;
    let s_out = v.f64(&["spring", "pool", "on_s_m"])? + v.f64(&["spring", "pool", "radius_m"])?;
    let design = |sv: f64| pool_level.min(concept.at(sv));
    let steps = |path: &[&str], key: &str| -> Result<Vec<(f64, f64)>> {
        v.list(path)?
            .iter()
            .map(|e| {
                Ok((
                    super::num(e.get("to_s_m").ok_or_else(|| anyhow!("no to_s_m"))?)
                        .ok_or_else(|| anyhow!("to_s_m"))?,
                    super::num(e.get(key).ok_or_else(|| anyhow!("no {key}"))?)
                        .ok_or_else(|| anyhow!("{key}"))?,
                ))
            })
            .collect()
    };
    let falls = steps(&["stream", "fall_per_reach_m"], "fall_m")?;
    let halves = steps(&["stream", "half_width_m"], "half_m")?;
    let pick = |t: &[(f64, f64)], sv: f64| t.iter().find(|f| sv < f.0).unwrap_or(&t[t.len() - 1]).1;
    let to_s = v.f64(&["stream", "to_s_m"])?;
    let (pond_from, pond_to) = (
        v.f64(&["mill", "pond", "from_s_m"])?,
        v.f64(&["mill", "pond", "to_s_m"])?,
    );
    let mut rule = Vec::new();
    let mut top = design(s_out);
    let mut sv = s_out + 1.0;
    while sv <= to_s {
        if sv > pond_from && sv <= pond_to {
            top = design(pond_to);
            sv += 1.0;
            continue;
        }
        let h = design(sv);
        if top - h >= pick(&falls, sv - 1.0) {
            rule.push(sv);
            top = h;
        }
        sv += 1.0;
    }
    let min_r = v.f64(&["stream", "min_reach_m"])?;
    let forced = [pond_from, pond_to];
    let mut cuts: Vec<f64> = rule
        .into_iter()
        .filter(|c| forced.iter().all(|f| (c - f).abs() >= min_r) && to_s - c >= min_r)
        .collect();
    cuts.extend(forced);
    cuts.sort_by(f64::total_cmp);
    let mut bounds = vec![s_out];
    bounds.extend(cuts);
    bounds.push(to_s);
    let pond_level = v.f64(&["mill", "pond", "level_m"])?;
    let pond_half = v.f64(&["mill", "pond", "half_width_m"])?;
    let mut reaches = Vec::new();
    for k in 0..bounds.len() - 1 {
        let (a, b) = (bounds[k], bounds[k + 1]);
        let pond = (a - pond_from).abs() < 1e-6;
        reaches.push(Reach {
            s0: a,
            s1: b,
            level: if pond {
                pond_level
            } else {
                (design(a) + design(b)) / 2.0
            },
            hw: if pond { pond_half } else { pick(&halves, a) },
            kind: if pond {
                ReachKind::Pond
            } else {
                ReachKind::Reach
            },
        });
    }
    // A reach's flat bed is no narrower than `[stream] bed_half_min_m` each side of the line,
    // its half width widened to hold it with W8 2.7's banks: within the template the bed of a
    // 4 m channel is 1.3 m wide and its water 2.5 m, which the 4 m cells do not resolve where
    // the line runs between their nodes, and the water of the steep reaches (every reach from
    // the pool to the mill falls 1 in 26 to 1 in 10) broke into puddles (TB-88).
    let bed_min = v.f64(&["stream", "bed_half_min_m"])?;
    let freeboard = v.f64(&["stream", "bank_top_over_reach_m"])?;
    let depth = v.f64(&["stream", "depth_m"])?;
    let run = v.f64(&["stream", "bank_run_per_rise"])?;
    for r in reaches.iter_mut().filter(|r| r.kind == ReachKind::Reach) {
        r.hw = r.hw.max(bed_min + run * (freeboard + depth));
    }
    // The valley's last metres take W8's first reach: from its start, a weir wherever the
    // concept has fallen 3 m (W8's stepped model; W8 lifts its reaches to the lake's 30 m,
    // which this one is far over).
    let w8_top = concept.at(to_s);
    let last = s[s.len() - 1];
    let mut w8_level = None;
    let mut sv = to_s + 1.0;
    while sv <= last + 1e-9 {
        let h = concept.at(sv);
        if w8_top - h >= W8_FALL_M || sv + 1.0 > last {
            w8_level = Some(((w8_top + h) / 2.0).max(30.0));
            break;
        }
        sv += 1.0;
    }
    reaches.push(Reach {
        s0: to_s,
        s1: v.f64(&["stream", "border_s_m"])? + 8.0,
        level: w8_level.ok_or_else(|| anyhow!("W8's stream has no first reach"))?,
        hw: W8_HALF_M,
        kind: ReachKind::W8,
    });
    Ok(Stream {
        pts,
        s,
        reaches,
        s_out,
        depth: v.f64(&["stream", "depth_m"])?,
        freeboard: v.f64(&["stream", "bank_top_over_reach_m"])?,
    })
}

/// The level areas as outlines (the reference's `levelPolys`): the heart's in its frame, the
/// monastery's, the farms' and the mill's yard, and the Captain's hollow.
pub fn levels(v: &Valley) -> Result<Vec<Level>> {
    let mut out = Vec::new();
    let num = |e: &toml::Value, k: &str| {
        e.get(k)
            .and_then(super::num)
            .ok_or_else(|| anyhow!("a level area without {k}"))
    };
    let key = |e: &toml::Value| {
        e.get("key")
            .and_then(|k| k.as_str())
            .unwrap_or("")
            .to_string()
    };
    for e in v.list(&["levels", "heart_local"])? {
        let b = e
            .get("box")
            .and_then(|b| b.as_array())
            .and_then(|b| b.iter().map(super::num).collect::<Option<Vec<f64>>>())
            .filter(|b| b.len() == 4)
            .ok_or_else(|| anyhow!("a heart's level area without its box"))?;
        let (a, c) = (v.heart([b[0], b[1]])?, v.heart([b[2], b[3]])?);
        let r = [a[0], c[0], a[1], c[1]];
        out.push(Level {
            key: key(e),
            group: "heart",
            rect: Some(r),
            poly: rect_poly(r),
            level: num(e, "level_m")?,
            no_edge: false,
            pit_faces: false,
        });
    }
    for e in v.list(&["levels", "monastery"])? {
        let rr = e
            .get("rect_m")
            .and_then(|r| r.as_array())
            .and_then(|r| r.iter().map(super::num).collect::<Option<Vec<f64>>>())
            .ok_or_else(|| anyhow!("a monastery's level area without its rect"))?;
        let r = rect_m(&rr);
        out.push(Level {
            key: key(e),
            group: "monastery",
            rect: Some(r),
            poly: rect_poly(r),
            level: num(e, "level_m")?,
            no_edge: false,
            pit_faces: false,
        });
    }
    for e in v.list(&["levels", "farms"])? {
        let c = e
            .get("centre_m")
            .and_then(super::pt)
            .ok_or_else(|| anyhow!("a farm without its centre"))?;
        let sz = e
            .get("size_m")
            .and_then(super::pt)
            .ok_or_else(|| anyhow!("a farm without its size"))?;
        let r = [
            c[0] - sz[0] / 2.0,
            c[0] + sz[0] / 2.0,
            c[1] - sz[1] / 2.0,
            c[1] + sz[1] / 2.0,
        ];
        let k = key(e);
        out.push(Level {
            group: if k == "mill_yard" { "mill" } else { "farm" },
            key: k,
            rect: Some(r),
            poly: rect_poly(r),
            level: num(e, "level_m")?,
            no_edge: false,
            pit_faces: false,
        });
    }
    out.push(Level {
        key: "hollow".into(),
        group: "spring",
        rect: None,
        poly: v.pts(&["spring", "hollow", "outline_m"])?,
        level: v.f64(&["spring", "hollow", "level_m"])?,
        no_edge: true,
        pit_faces: v.str(&["spring", "hollow", "cut_faces"])? == "pit",
    });
    Ok(out)
}

/// The order of the ways of the valley: the plan's seven, the heart's street, then the
/// valley's own lines in `params.toml`'s order (the reference reads that file in order; a
/// way's index is its place here).
const PLAN_WAYS: [&str; 7] = [
    "road.qhE",
    "road.eastN",
    "path.dungeon",
    "path.abbey",
    "path.bridge",
    "path.upper",
    "path.lower",
];
const OWN_WAYS: [&str; 8] = [
    "cart_track",
    "east_path",
    "ridge_path",
    "orchard_path",
    "spring_path",
    "precinct_church",
    "precinct_cloister",
    "precinct_east",
];

/// The ways of the valley (the reference's `roadDefs`): each line, its profile at its
/// control points, the area-edge rules (W5 2.5), the bridges' decks.
pub fn ways(inp: &Inputs, v: &Valley, stream: &Stream, levels: &[Level]) -> Result<Vec<Way>> {
    let bank_reach = v.f64(&["roads", "bank_reach_m"])?;
    let mut ways = Vec::new();
    let mut mk =
        |id: &str, pts: Vec<P>, cps: Vec<(f64, f64)>, kind: &str, from_s: f64| -> Result<()> {
            let s = arcs(&pts);
            let width = v.f64(&["roads", kind, "width_m"])?;
            let shoulder = v.f64(&["roads", kind, "shoulder_m"])?;
            let mut c = cps;
            // Where the centre line enters a level area, that point is a control point at the
            // area's level and those inside are dropped.
            for a in levels.iter().filter(|a| !a.no_edge) {
                let ins: Vec<bool> = pts.iter().map(|p| in_poly(&a.poly, p[0], p[1])).collect();
                let (Some(first), Some(last)) =
                    (ins.iter().position(|&b| b), ins.iter().rposition(|&b| b))
                else {
                    continue;
                };
                let (sa, sb) = (s[first], s[last]);
                c.retain(|p| p.0 < sa - 0.01 || p.0 > sb + 0.01);
                c.push((sa, a.level));
                if sb > sa {
                    c.push((sb, a.level));
                }
            }
            // A way whose end lies within its formation's half width and 2 m of a level area
            // takes the area's level at that end.
            for a in levels.iter().filter(|a| !a.no_edge) {
                for (k, sv) in [(0usize, 0.0), (pts.len() - 1, s[s.len() - 1])] {
                    let p = pts[k];
                    if in_poly(&a.poly, p[0], p[1]) {
                        continue;
                    }
                    let ring = closed(&a.poly);
                    let mut dmin = f64::INFINITY;
                    for i in 0..ring.len() - 1 {
                        let (a2, b2) = (ring[i], ring[i + 1]);
                        let (vx, vy) = (b2[0] - a2[0], b2[1] - a2[1]);
                        let l2 = vx * vx + vy * vy;
                        let t = if l2 == 0.0 {
                            0.0
                        } else {
                            (((p[0] - a2[0]) * vx + (p[1] - a2[1]) * vy) / l2).clamp(0.0, 1.0)
                        };
                        let (dx, dy) = (p[0] - a2[0] - t * vx, p[1] - a2[1] - t * vy);
                        dmin = dmin.min((dx * dx + dy * dy).sqrt());
                    }
                    if dmin <= width / 2.0 + shoulder + 2.0 {
                        c.retain(|q| (q.0 - sv).abs() > 0.01);
                        c.push((sv, a.level));
                    }
                }
            }
            c.sort_by(|p, q| p.0.total_cmp(&q.0));
            ways.push(Way {
                id: id.to_string(),
                pts,
                s,
                cps: c,
                half: width / 2.0,
                a: width / 2.0 + shoulder,
                reach: width / 2.0 + shoulder + bank_reach,
                kind: kind.to_string(),
                from_s,
                deck: None,
            });
            Ok(())
        };
    let ctrl_s = |pts: &[P], ctrl: &[P]| {
        let s = arcs(pts);
        ctrl.iter()
            .map(|c| nearest_s(pts, &s, *c))
            .collect::<Vec<f64>>()
    };
    for id in PLAN_WAYS {
        let pts = inp.pts(id)?;
        let group = if id.starts_with("road.") {
            "roads"
        } else {
            "paths"
        };
        let control = inp.control(group, id)?;
        let profile = v.f64s(&["roads", id, "profile_m"])?;
        let cs = ctrl_s(&pts, &control);
        if cs.len() != profile.len() {
            bail!(
                "{id}: {} control points and {} heights",
                cs.len(),
                profile.len()
            );
        }
        let mut cps: Vec<(f64, f64)> = cs.into_iter().zip(profile).collect();
        if let Ok(ins) = v.param(&["roads", id, "insert"]) {
            let at = ins.get("at_s_m").and_then(super::num);
            let level = ins.get("level_m").and_then(super::num);
            match (at, level) {
                (Some(a), Some(l)) => cps.push((a, l)),
                _ => bail!("{id}: an insert without at_s_m and level_m"),
            }
        }
        let from_s = v.f64(&["roads", id, "from_s_m"]).unwrap_or(0.0);
        let kind = v.str(&["roads", id, "kind"])?.to_string();
        mk(id, pts, cps, &kind, from_s)?;
    }
    {
        let local = v.pts(&["roads", "heart_street", "local_m"])?;
        let at: Vec<P> = local.iter().map(|&p| v.heart(p)).collect::<Result<_>>()?;
        let pts = catmull(&at, 2.0);
        let y0 = local[0][1];
        let scale = v.f64(&["frame", "heart", "scale"])?;
        let cps = v
            .pts(&["roads", "heart_street", "profile_local_m"])?
            .into_iter()
            .map(|[ly, h]| ((ly - y0) * scale, h))
            .collect();
        let kind = v.str(&["roads", "heart_street", "kind"])?.to_string();
        mk("heart_street", pts, cps, &kind, 0.0)?;
    }
    for id in OWN_WAYS {
        let given = v.pts(&["roads", id, "points_m"])?;
        let pts = catmull(&given, 6.0);
        let cs = ctrl_s(&pts, &given);
        let profile = v.f64s(&["roads", id, "profile_m"])?;
        let cps = cs.into_iter().zip(profile).collect();
        let kind = v.str(&["roads", id, "kind"])?.to_string();
        mk(id, pts, cps, &kind, 0.0)?;
    }
    // The bridges: a level deck over the stream, the way ramped up to it at 1 in 10.
    let overlap = v.f64(&["bridges", "overlap_m"])?;
    let ramp = v.f64(&["bridges", "ramp_run_per_rise"])?;
    for key in ["mill_bridge", "footbridge"] {
        let way = v.str(&["bridges", key, "way"])?.to_string();
        let near = v
            .pt(&["bridges", key, "at_m"])
            .or_else(|_| v.pt(&["bridges", key, "near_m"]))?;
        let w = ways
            .iter_mut()
            .find(|w| w.id == way)
            .ok_or_else(|| anyhow!("the bridge {key}'s way {way} is not a way of the valley"))?;
        let (mut best, mut sc) = (f64::INFINITY, 0.0);
        for k in 0..w.pts.len() {
            let q = nearest_s(&stream.pts, &stream.s, w.pts[k]);
            let d = dist(pt_at(&stream.pts, &stream.s, q), w.pts[k]);
            if d < best && dist(w.pts[k], near) < 40.0 {
                best = d;
                sc = w.s[k];
            }
        }
        let ws = nearest_s(&stream.pts, &stream.s, pt_at(&w.pts, &w.s, sc));
        let r = *stream.level_at(ws);
        let tr = tangent_at(&w.pts, &w.s, sc, 6.0);
        let tw = tangent_at(&stream.pts, &stream.s, ws, 6.0);
        let sin_t = (tr[0] * tw[1] - tr[1] * tw[0]).abs();
        let cos_t = (tr[0] * tw[0] + tr[1] * tw[1]).abs();
        let half = (r.hw / sin_t.max(0.2)) + (w.a * cos_t / sin_t.max(0.2)) + overlap;
        let over = v.f64(&["bridges", "deck_over_reach_m", &w.kind])?;
        let top = w.height(sc).max(r.level + over);
        let (e0, e1) = (sc - half, sc + half);
        let (h0, h1) = (w.height(e0), w.height(e1));
        w.deck = Some(Deck {
            key: key.to_string(),
            s: sc,
            half_len: half,
            top,
            level: r.level,
            mid: pt_at(&w.pts, &w.s, sc),
            yaw: tr[1].atan2(tr[0]).to_degrees(),
            e0,
            e1,
            r0: (top - h0).max(0.0) * ramp,
            r1: (top - h1).max(0.0) * ramp,
            ramp,
        });
    }
    Ok(ways)
}

/// The valley's rules on the ground the pair's left (W10 2.2's order, the valley's nodes
/// only, but the shelf and the fill's band), with a rule of another's run between its water
/// and its own hollow fill
/// (the six zones' hollow fill, which comes there in W8's and W10's order, docs/WORLD.md 17).
pub fn apply_with(
    g: &mut Ground,
    inp: &Inputs,
    v: &Valley,
    before_fill: &mut dyn FnMut(&mut Ground) -> Result<()>,
) -> Result<ValleyGround> {
    let mv = inp.zone_index(v.str(&["frame", "zone"])?)? as i8;
    let stream = stream(inp, v).context("the stream")?;
    let levels = levels(v).context("the level areas")?;
    let ways = ways(inp, v, &stream, &levels).context("the ways")?;
    let n = g.sheet.w * g.sheet.h;
    let pool_s = v.f64(&["spring", "pool", "on_s_m"])?;
    let pool = pt_at(&stream.pts, &stream.s, pool_s);
    let mut vg = ValleyGround {
        mv,
        race: race(v, &stream)?,
        cutting: Cutting {
            ax: Vec::new(),
            s: Vec::new(),
            s0: 0.0,
            length: 0.0,
        },
        road_at: vec![f32::NAN; n],
        road_of: vec![0; n],
        terraces: inp.pts(v.str(&["terraces", "outline"])?)?,
        pool,
        filled: Filled::default(),
        band: 0,
        mountains: Mountains::default(),
        shelf: String::new(),
        relief: None,
        ways,
        stream,
        levels,
    };
    let before: Vec<f64> = g.z.clone();
    super::shapes::quarry_hill(g, inp, v, mv).context("the quarry's hill")?;
    quarry(g, inp, v, &vg)?;
    super::shapes::quarry_faces(g, inp, v, mv).context("the quarry's faces")?;
    super::shapes::quarry_talus(g, inp, v, mv).context("the quarry's talus")?;
    roads(g, inp, &mut vg, None, None)?;
    level_areas(g, inp, v, &mut vg)?;
    super::shapes::door_way(g, v, &vg).context("the door's way")?;
    channel(g, v, &vg)?;
    before_fill(g)?;
    fill(g, v, &mut vg)?;
    // The new ground (2026-12-30): after the hollow fill, so that the fill does not turn its
    // basins into pans, and before the decks and the mountains (the architect's decision).
    // The nodes the mountains' rule moves (its west face is the valley's own ground) are
    // moved by another rule for the new ground as well: it is looked ahead on the ground as
    // it stands, which it alone writes, and put back.
    let ahead = {
        let z0 = g.z.clone();
        mountains(g, inp, v).context("the mountains, looked ahead")?;
        let moved: Vec<bool> = (0..n).map(|k| g.z[k] != z0[k]).collect();
        g.z = z0;
        moved
    };
    vg.relief = super::relief::apply(g, inp, v, mv, vg.pool, &ahead).context("the new ground")?;
    decks(g, v, mv)?;
    vg.shelf = shelf_over_flight(g, v, mv).context("the Spring's shelf over the Leap")?;
    vg.band = (0..n)
        .filter(|&k| g.zone[k] < 0 && g.z[k] != before[k])
        .count();
    vg.mountains = mountains(g, inp, v).context("the mountains")?;
    Ok(vg)
}

/// The Spring's shelf over the Leap (board card TB-232, 2026-12-30). The shelf lies beyond
/// the valley's line, and from the walked west rim of the Captain's hollow a body leapt onto
/// it (TB-125: `land check`'s flood, and gm-core's own mover). Every node of the shelf now
/// stands `[spring] shelf over_flight_m` over every flight onto it from a floor of the valley
/// within the flight's whole range: the fastest body with the Leap, hasted (`check::Flight`,
/// from gm-core and the content), at its top within its reach, falling beyond, tucked. A
/// floor of the valley is a node of a triangle whose normal's z is 0.7 or more. Raise only,
/// the shelf's own nodes alone. Beside it, what cutting the valley's floors down instead
/// would have moved is counted for the notes.
fn shelf_over_flight(g: &mut Ground, v: &Valley, mv: i8) -> Result<String> {
    let over = v.f64(&["spring", "shelf", "over_flight_m"])?;
    let f = super::super::check::Flight::leap().whole();
    let range = f64::from(f.range_u()) / 32.0;
    let tuck = f64::from(gm_core::sim::CROUCH_TUCK) / 32.0;
    // How high over a floor a flight from it comes over a place `d` metres off, tucked, and
    // the margin (metres).
    let lift = |d: f64| f64::from(f.height_at((d * 32.0) as f32)) / 32.0 + tuck + over;
    let s = g.sheet;
    let shelf: Vec<usize> = (0..s.w * s.h).filter(|&k| g.tag[k] == tag::SHELF).collect();
    if shelf.is_empty() {
        return Ok(String::new());
    }
    let at = |k: usize| [s.x(k % s.w), s.y(k / s.w)];
    let b = shelf
        .iter()
        .fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |b, &k| {
            let p = at(k);
            [
                b[0].min(p[0]),
                b[1].max(p[0]),
                b[2].min(p[1]),
                b[3].max(p[1]),
            ]
        });
    // The valley's floors within the range of the shelf's bounds.
    let mut floors: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    if let Some(([i0, i1], [j0, j1])) =
        s.nodes_in([b[0] - range, b[1] + range, b[2] - range, b[3] + range])
    {
        for j in j0..j1.min(s.h - 1) {
            for i in i0..i1.min(s.w - 1) {
                let q = |a: usize, c: usize| g.z[s.idx(i + a, j + c)];
                let (h00, h10, h01, h11) = (q(0, 0), q(1, 0), q(0, 1), q(1, 1));
                for (tri, (a, c)) in [
                    ([(0, 0), (1, 0), (1, 1)], (h00 - h10, h10 - h11)),
                    ([(0, 0), (1, 1), (0, 1)], (h01 - h11, h00 - h01)),
                ] {
                    if s.step / (a * a + c * c + s.step * s.step).sqrt() < 0.7 {
                        continue;
                    }
                    for (di, dj) in tri {
                        let k = s.idx(i + di, j + dj);
                        if g.zone[k] == mv {
                            floors.insert(k);
                        }
                    }
                }
            }
        }
    }
    let before: Vec<f64> = shelf.iter().map(|&k| g.z[k]).collect();
    let (mut raised, mut most) = (0usize, 0.0f64);
    for &k in &shelf {
        let p = at(k);
        let need = floors
            .iter()
            .filter_map(|&w| {
                let d = dist(p, at(w));
                (d <= range).then(|| g.z[w] + lift(d))
            })
            .fold(f64::MIN, f64::max);
        if need > g.z[k] {
            most = most.max(need - g.z[k]);
            raised += 1;
            g.z[k] = need;
        }
    }
    // The other way: the valley's floors cut down under every flight onto the shelf as it was.
    let (mut cut, mut deepest) = (0usize, 0.0f64);
    for &w in &floors {
        let p = at(w);
        let allowed = shelf
            .iter()
            .zip(&before)
            .filter_map(|(&k, &z)| {
                let d = dist(p, at(k));
                (d <= range).then(|| z - lift(d))
            })
            .fold(f64::MAX, f64::min);
        if g.z[w] > allowed {
            cut += 1;
            deepest = deepest.max(g.z[w] - allowed);
        }
    }
    Ok(format!(
        "the Spring's shelf over the Leap: {raised} of its {} nodes raised, the most {most:.2} \
         m (cutting the valley's floors down instead: {cut} nodes, the most {deepest:.2} m)",
        shelf.len()
    ))
}

/// How far under a bridge's deck the ground under and beside it is kept (2026-12-26, the
/// designer's finding at the mill bridge: the ground poked up through the deck): a quarter
/// metre, inside the deck's slab.
pub const DECK_COVER_M: f64 = 0.25;

/// A bridge's deck as `boxes.csv` has it (a row whose `walk` is `deck`): its middle (metres),
/// its half length and width (metres), its yaw (radians), its walked top (metres).
#[derive(Clone, Copy, Debug)]
pub struct DeckBox {
    pub c: P,
    pub hl: f64,
    pub hw: f64,
    pub yaw: f64,
    pub top: f64,
}

/// The bridges' decks of `boxes.csv`.
pub fn deck_boxes(v: &Valley) -> Result<Vec<DeckBox>> {
    let mut out = Vec::new();
    for r in v.boxes()? {
        if r.get("walk")? != "deck" {
            continue;
        }
        out.push(DeckBox {
            c: [r.num("cx")? / 32.0, r.num("cy")? / 32.0],
            hl: r.num("len")? / 64.0,
            hw: r.num("wid")? / 64.0,
            yaw: r.num("yaw")?.to_radians(),
            top: r.num("z1")? / 32.0,
        });
    }
    Ok(out)
}

/// The ground at the bridges' decks (last, after every rule): every node of the valley under
/// a deck, or beside it within a cell, kept `DECK_COVER_M` under its walked top, so that no
/// ground stands through it; and every node within a cell beyond either end, as wide, at the
/// walked top, so that the way meets the deck level (at the mill bridge's west end it met it
/// about half a metre low).
fn decks(g: &mut Ground, v: &Valley, mv: i8) -> Result<()> {
    let s = g.sheet;
    for d in deck_boxes(v)? {
        let (sn, c) = d.yaw.sin_cos();
        let reach = d.hl.hypot(d.hw) + 2.0 * s.step;
        let Some(([i0, i1], [j0, j1])) = s.nodes_in([
            d.c[0] - reach,
            d.c[0] + reach,
            d.c[1] - reach,
            d.c[1] + reach,
        ]) else {
            continue;
        };
        for j in j0..=j1 {
            for i in i0..=i1 {
                let k = s.idx(i, j);
                if g.zone[k] != mv {
                    continue;
                }
                let (dx, dy) = (s.x(i) - d.c[0], s.y(j) - d.c[1]);
                let (u, w) = ((dx * c + dy * sn).abs(), (-dx * sn + dy * c).abs());
                if w > d.hw + s.step {
                    continue;
                }
                if u <= d.hl {
                    g.z[k] = g.z[k].min(d.top - DECK_COVER_M);
                } else if u <= d.hl + s.step {
                    g.z[k] = d.top;
                }
            }
        }
    }
    Ok(())
}

/// The Old Quarry (W10 2.8): W5's level tiers on `quarry.3` and its two steps, cut only, and
/// its two spoil heaps.
fn quarry(g: &mut Ground, inp: &Inputs, v: &Valley, vg: &ValleyGround) -> Result<()> {
    let k = v.f64(&["quarry", "k"])? as i64;
    let curves = [
        inp.pts(&format!("quarry.{k}"))?,
        inp.pts(&format!("quarry.{k}.step1"))?,
        inp.pts(&format!("quarry.{k}.step2"))?,
    ];
    let level = v.f64s(&["quarry", "levels_m"])?;
    let idx: Vec<SegIndex> = curves
        .iter()
        .map(|c| SegIndex::new(vec![Indexed::new(closed(c), 40.0)]))
        .collect();
    let b = bbox(&curves[0]);
    let mut cut = Vec::new();
    for_box(
        g,
        [b[0] - 40.0, b[1] + 40.0, b[2] - 40.0, b[3] + 40.0],
        |n, x, y| {
            cut.push((n, x, y));
        },
    );
    for (n, x, y) in cut {
        if g.zone[n] != vg.mv {
            continue;
        }
        let mut p = f64::INFINITY;
        for t in 0..3 {
            if in_poly(&curves[t], x, y) {
                p = p.min(level[t]);
                continue;
            }
            if let Some(q) = idx[t].query(x, y).first() {
                p = p.min(level[t] + pit_face(q.d));
            }
        }
        if p < g.z[n] {
            g.z[n] = p;
            g.tag[n] = tag::QUARRY;
        }
    }
    let side = v.f64(&["quarry", "heap_side_run_per_rise"])?;
    for hp in v.list(&["quarry", "heaps"])? {
        let at = hp
            .get("at_m")
            .and_then(super::pt)
            .ok_or_else(|| anyhow!("a heap's at_m"))?;
        let h = hp
            .get("h_m")
            .and_then(super::num)
            .ok_or_else(|| anyhow!("a heap's h_m"))?;
        let r = hp
            .get("r_m")
            .and_then(super::num)
            .ok_or_else(|| anyhow!("a heap's r_m"))?;
        let top = bicubic(&g.grid, at[0], at[1]) + h;
        let rb = r + h / side;
        let mut set = Vec::new();
        for_box(
            g,
            [at[0] - rb, at[0] + rb, at[1] - rb, at[1] + rb],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != vg.mv {
                continue;
            }
            let d = dist([x, y], at);
            let z = top - (d - r).max(0.0) * side;
            if z > g.z[n] {
                g.z[n] = z;
                g.tag[n] = tag::HEAP;
            }
        }
    }
    Ok(())
}

/// The ways (W10 2.6): W5's template on the valley's nodes, nearest wins; `only` the ways of
/// these ids, `within` the nodes it holds (the east path over the terraces).
fn roads(
    g: &mut Ground,
    inp: &Inputs,
    vg: &mut ValleyGround,
    only: Option<&[&str]>,
    within: Option<&dyn Fn(f64, f64) -> bool>,
) -> Result<()> {
    let chosen: Vec<usize> = (0..vg.ways.len())
        .filter(|&k| only.is_none_or(|ids| ids.contains(&vg.ways[k].id.as_str())))
        .collect();
    let idx = SegIndex::new(
        chosen
            .iter()
            .map(|&k| Indexed::new(vg.ways[k].pts.clone(), vg.ways[k].reach))
            .collect(),
    );
    let dead_end = |id: &str| id == "ridge_path" || id == "orchard_path";
    let vb = bbox(inp.zone("mv")?);
    let mut set = Vec::new();
    for_box(g, vb, |n, x, y| set.push((n, x, y)));
    for (n, x, y) in set {
        if g.zone[n] != vg.mv {
            continue;
        }
        if within.is_some_and(|f| !f(x, y)) {
            continue;
        }
        let mut qs = idx.query(x, y);
        if qs.is_empty() {
            continue;
        }
        qs.retain(|q| {
            let w = &vg.ways[chosen[q.line]];
            !(q.k == w.pts.len() - 2 && q.t >= 1.0 && dead_end(&w.id))
        });
        if qs.is_empty() {
            continue;
        }
        qs.sort_by(|a, b| a.d.total_cmp(&b.d));
        let q = qs[0];
        let wk = chosen[q.line];
        let w = &vg.ways[wk];
        if q.s < w.from_s - 1.0 {
            continue;
        }
        let h = w.height(q.s);
        if q.d <= w.a {
            g.z[n] = h;
            g.tag[n] = tag::ROAD;
            vg.road_at[n] = q.d as f32;
            vg.road_of[n] = (wk + 1) as u8;
            continue;
        }
        let z = bank(g.z[n], h, q.d - w.a);
        if z != g.z[n] {
            g.z[n] = z;
            if g.tag[n] == 0 {
                g.tag[n] = tag::ROAD;
            }
        }
    }
    Ok(())
}

/// The level areas, the Captain's hollow, the Spring's shelf and cliff, Ridge Wood's shelf,
/// the terraces with the east path over them, the door's cutting (W10 2.4, 2.8 to 2.11).
fn level_areas(g: &mut Ground, inp: &Inputs, v: &Valley, vg: &mut ValleyGround) -> Result<()> {
    let mv = vg.mv;
    for a in vg.levels.clone() {
        let tg = match a.group {
            "heart" => tag::HEART,
            "monastery" => tag::MONASTERY,
            "farm" => tag::FARM,
            "mill" => tag::MILL,
            _ => tag::HOLLOW,
        };
        let bb = a.rect.unwrap_or_else(|| bbox(&a.poly));
        let si = a
            .rect
            .is_none()
            .then(|| SegIndex::new(vec![Indexed::new(closed(&a.poly), 41.0)]));
        let mut set = Vec::new();
        for_box(
            g,
            [bb[0] - 40.0, bb[1] + 40.0, bb[2] - 40.0, bb[3] + 40.0],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            let e = match (&a.rect, &si) {
                (Some(r), _) => rect_dist(*r, x, y),
                (None, Some(si)) => {
                    if in_poly(&a.poly, x, y) {
                        0.0
                    } else {
                        si.query(x, y).first().map_or(99.0, |q| q.d)
                    }
                }
                (None, None) => unreachable!(),
            };
            if e <= 0.0 {
                g.z[n] = a.level;
                g.tag[n] = tg;
                continue;
            }
            if e > 40.0 {
                continue;
            }
            let z = if a.pit_faces {
                g.z[n].max(a.level - e / 2.0).min(a.level + pit_face(e))
            } else {
                bank(g.z[n], a.level, e)
            };
            if z != g.z[n] {
                g.z[n] = z;
                if g.tag[n] == 0 {
                    g.tag[n] = tg;
                }
            }
        }
    }
    // The Spring's shelf: raise only, outside every zone within its reach of the pool; on the
    // valley's nodes whose nearest point of the mountain line lies within it, a 3 in 1 cliff.
    {
        let level = v.f64(&["spring", "shelf", "level_m"])?;
        let within = v.f64(&["spring", "shelf", "within_m"])?;
        let rise = v.f64(&["spring", "shelf", "side_rise_per_run"])?;
        let pc = vg.pool;
        let mt = inp.pts("edge.mountains")?;
        let mts = arcs(&mt);
        let mti = SegIndex::new(vec![Indexed::new(mt.clone(), 20.0)]);
        let r = within + 20.0;
        let mut set = Vec::new();
        for_box(
            g,
            [pc[0] - r, pc[0] + r, pc[1] - r, pc[1] + r],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            let d = dist([x, y], pc);
            if g.zone[n] < 0 {
                if d > within {
                    continue;
                }
                if level > g.z[n] {
                    g.z[n] = level;
                    g.tag[n] = tag::SHELF;
                }
                continue;
            }
            if g.zone[n] != mv {
                continue;
            }
            let Some(q) = mti.query(x, y).first().copied() else {
                continue;
            };
            let lp = pt_at(&mt, &mts, q.s);
            if dist(lp, pc) > within {
                continue;
            }
            let z = level - rise * q.d;
            if z > g.z[n] {
                g.z[n] = z;
                g.tag[n] = tag::CLIFF;
            }
        }
    }
    // Ridge Wood's shelf and its ramp: raise only.
    {
        let r = rect_m(&v.f64s(&["ridge_shelf", "rect_m"])?);
        let mid = [(r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0];
        let level =
            tri_at(g, &g.relieved, mid[0], mid[1]) + v.f64(&["ridge_shelf", "over_ground_m"])?;
        let rise = v.f64(&["ridge_shelf", "side_rise_per_run"])?;
        let mut set = Vec::new();
        for_box(
            g,
            [r[0] - 12.0, r[1] + 12.0, r[2] - 12.0, r[3] + 12.0],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            let z = level - rise * rect_dist(r, x, y);
            if z > g.z[n] {
                g.z[n] = z;
                g.tag[n] = tag::RIDGE;
            }
        }
        let a = v.pt(&["ridge_shelf", "ramp", "from_m"])?;
        let b = v.pt(&["ridge_shelf", "ramp", "to_m"])?;
        let half = v.f64(&["ridge_shelf", "ramp", "width_m"])? / 2.0;
        let h0 = tri_at(g, &g.relieved, a[0], a[1]);
        let lr = dist(a, b);
        let d = [(b[0] - a[0]) / lr, (b[1] - a[1]) / lr];
        let mut set = Vec::new();
        for_box(
            g,
            [
                a[0].min(b[0]) - 4.0,
                a[0].max(b[0]) + 4.0,
                a[1].min(b[1]) - 4.0,
                a[1].max(b[1]) + 4.0,
            ],
            |n, x, y| set.push((n, x, y)),
        );
        for (n, x, y) in set {
            // The reference's ramp asks no zone (it lies in the valley).
            let u = (x - a[0]) * d[0] + (y - a[1]) * d[1];
            let w = (-(x - a[0]) * d[1] + (y - a[1]) * d[0]).abs();
            if u < 0.0 || u > lr || w > half {
                continue;
            }
            let z = h0 + (level - h0) * u / lr;
            if z > g.z[n] {
                g.z[n] = z;
                g.tag[n] = tag::RIDGE;
            }
        }
    }
    // The terraces: level strips on the land's contours (S, the natural ground without
    // relief), banks outside the outline to the terrace's level at its nearest point.
    {
        let poly = vg.terraces.clone();
        let ring = closed(&poly);
        let rs = arcs(&ring);
        let si = SegIndex::new(vec![Indexed::new(ring.clone(), 41.0)]);
        let base = v.f64(&["terraces", "base_m"])?;
        let step = v.f64(&["terraces", "step_m"])?;
        let lev = |s: f64| base + step * (((s - base) / step).floor() + 0.5);
        let b = bbox(&poly);
        let mut set = Vec::new();
        for_box(
            g,
            [b[0] - 40.0, b[1] + 40.0, b[2] - 40.0, b[3] + 40.0],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            if in_poly(&poly, x, y) {
                g.z[n] = lev(g.natural[n]);
                g.tag[n] = tag::TERRACE;
                continue;
            }
            let Some(q) = si.query(x, y).first().copied() else {
                continue;
            };
            if q.d > 40.0 {
                continue;
            }
            let p = pt_at(&ring, &rs, q.s);
            let l = lev(bicubic(&g.grid, p[0], p[1]));
            let z = bank(g.z[n], l, q.d);
            if z != g.z[n] {
                g.z[n] = z;
                if g.tag[n] == 0 {
                    g.tag[n] = tag::TERRACE;
                }
            }
        }
        // The east path over the terraces, on its own profile: inside the outline, and in its
        // box within 6 m of the outline.
        let near = SegIndex::new(vec![Indexed::new(ring, 6.0)]);
        let within = move |x: f64, y: f64| {
            in_poly(&poly, x, y)
                || (x > 3300.0
                    && x < 4050.0
                    && y > 2750.0
                    && y < 3380.0
                    && !near.query(x, y).is_empty())
        };
        roads(g, inp, vg, Some(&["east_path"]), Some(&within))?;
    }
    // The door's cutting: cut only, along the Dungeon Road's last 86 m and on to the door.
    {
        let from = v.f64(&["door_cutting", "from_s_m"])?;
        let door = v.pt(&["door_cutting", "door_m"])?;
        let floor = v.f64s(&["door_cutting", "floor_m"])?;
        let half = v.f64(&["door_cutting", "half_width_m"])?;
        let rise = v.f64(&["door_cutting", "side_rise_per_run"])?;
        let past = v.f64(&["door_cutting", "floor_past_door_m"])?;
        let pl = inp.pts("path.dungeon")?;
        let ps = arcs(&pl);
        let mut ax: Vec<P> = pl
            .iter()
            .zip(&ps)
            .filter(|(_, s)| **s >= from - 12.0)
            .map(|(p, _)| *p)
            .collect();
        ax.push(door);
        let axs = arcs(&ax);
        let l = axs[axs.len() - 1];
        let s0 = nearest_s(&ax, &axs, pt_at(&pl, &ps, from));
        let floor_at = |sv: f64| {
            if sv <= s0 {
                floor[0]
            } else {
                floor[0] + (floor[1] - floor[0]) * ((sv - s0) / (l - s0)).min(1.0)
            }
        };
        let di = SegIndex::new(vec![Indexed::new(ax.clone(), 40.0)]);
        let end = ax[ax.len() - 1];
        let prev = ax[ax.len() - 2];
        let de = dist(end, prev);
        let ed = [(end[0] - prev[0]) / de, (end[1] - prev[1]) / de];
        let b = bbox(&ax);
        let mut set = Vec::new();
        for_box(
            g,
            [b[0] - 40.0, b[1] + 40.0, b[2] - 40.0, b[3] + 40.0],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            let Some(r) = di.query(x, y).first().copied() else {
                continue;
            };
            let along = (x - end[0]) * ed[0] + (y - end[1]) * ed[1];
            let beyond = (along - past).max(0.0);
            let perp = if along > 0.0 {
                (-(x - end[0]) * ed[1] + (y - end[1]) * ed[0]).abs()
            } else {
                r.d
            };
            let ex = (perp - half).max(0.0);
            let e = (ex * ex + beyond * beyond).sqrt();
            let z = floor_at(r.s.min(l)) + rise * e;
            if z < g.z[n] {
                g.z[n] = z;
                g.tag[n] = tag::CUTTING;
            }
        }
        vg.cutting = Cutting {
            ax,
            s: axs,
            s0,
            length: l,
        };
    }
    Ok(())
}

/// The race's line and levels (W10 2.5): through its points in the stream's frame, the wheel
/// on it, the head race at the pond's level, the tail race at the reach's below the weir.
fn race(v: &Valley, stream: &Stream) -> Result<Race> {
    let given = v.pts(&["mill", "race", "stream_s_offset_m"])?;
    let at: Vec<P> = given.iter().map(|&[s, o]| stream.point(s, o)).collect();
    let pl = catmull(&at, 2.0);
    let ps = arcs(&pl);
    let wheel = v.f64(&["mill", "race", "wheel_s_m"])?;
    let sw = nearest_s(&pl, &ps, stream.point(wheel, given[2][1]));
    Ok(Race {
        sw,
        head: v.f64(&["mill", "pond", "level_m"])?,
        tail: stream
            .level_at(v.f64(&["mill", "pond", "to_s_m"])? + 1.0)
            .level,
        pl,
        ps,
    })
}

/// How far under a kerb's top the ground at its water side is raised: a body steps 18 units
/// (gm-core's step); 16 leave it room at 20 ticks a second.
const KERB_STEP_M: f64 = 0.5;

/// The water's channels (W10 2.3 to 2.5, 2.9): the head reach on the shelf, the pool, the
/// stream's reaches and the mill's pond, the race, the fishpond.
fn channel(g: &mut Ground, v: &Valley, vg: &ValleyGround) -> Result<()> {
    let mv = vg.mv;
    let st = &vg.stream;
    let run = v.f64(&["stream", "bank_run_per_rise"])?;
    // The head reach: from the head to the lip, cut into the shelf.
    {
        let level = v.f64(&["spring", "head_reach", "level_m"])?;
        let half = v.f64(&["spring", "head_reach", "half_width_m"])?;
        let depth = v.f64(&["spring", "head_reach", "depth_m"])?;
        let lip = v.f64(&["spring", "fall", "lip_s_m"])?;
        let sub: Vec<P> = st
            .pts
            .iter()
            .zip(&st.s)
            .filter(|(_, s)| **s <= lip + 1.0)
            .map(|(p, _)| *p)
            .collect();
        let idx = SegIndex::new(vec![Indexed::new(sub, half + 1.0)]);
        let mut set = Vec::new();
        for_box(g, [3700.0, 3800.0, 4040.0, 4130.0], |n, x, y| {
            set.push((n, x, y))
        });
        for (n, x, y) in set {
            let Some(q) = idx.query(x, y).first().copied() else {
                continue;
            };
            if q.d > half || q.s > lip {
                continue;
            }
            let bed = level - depth;
            let top = level + depth;
            let wb = half - run * (top - bed);
            let z = if q.d <= wb {
                bed
            } else {
                top.min(bed + (q.d - wb) / run)
            };
            if z < g.z[n] {
                g.z[n] = z;
                g.tag[n] = tag::HEAD;
            }
        }
    }
    let pool_r = v.f64(&["spring", "pool", "radius_m"])?;
    // The pool: a wading shelf from its edge to waist depth, then 1 in 2 down to its depth.
    {
        let level = v.f64(&["spring", "pool", "level_m"])?;
        let shelf = v.f64(&["spring", "pool", "shelf_m"])?;
        let depth = v.f64(&["spring", "pool", "depth_m"])?;
        let pc = vg.pool;
        let mut set = Vec::new();
        for_box(
            g,
            [
                pc[0] - pool_r - 1.0,
                pc[0] + pool_r + 1.0,
                pc[1] - pool_r - 1.0,
                pc[1] + pool_r + 1.0,
            ],
            |n, x, y| set.push((n, x, y)),
        );
        for (n, x, y) in set {
            let d = dist([x, y], pc);
            if d > pool_r {
                continue;
            }
            let e = pool_r - d;
            let bed = if e <= shelf {
                level - WAIST_M * e / shelf
            } else {
                (level - depth).max(level - WAIST_M - (e - shelf) / 2.0)
            };
            if bed < g.z[n] {
                g.z[n] = bed;
                g.tag[n] = tag::POOL;
            }
        }
    }
    // The stream's reaches and the mill's pond, from the pool's outlet to the border.
    {
        let (mut sub, mut sub_s) = (Vec::new(), Vec::new());
        for (p, s) in st.pts.iter().zip(&st.s) {
            if *s >= st.s_out - 8.0 {
                sub.push(*p);
                sub_s.push(*s);
            }
        }
        let reach = 30.0;
        let b = bbox(&sub);
        let len = sub.len();
        let idx = SegIndex::new(vec![Indexed {
            pts: sub,
            s: sub_s,
            reach,
        }]);
        let pond_half = v.f64(&["mill", "pond", "half_width_m"])?;
        let pond_level = v.f64(&["mill", "pond", "level_m"])?;
        let pond_shelf = v.f64(&["mill", "pond", "shelf_m"])?;
        let pond_depth = v.f64(&["mill", "pond", "depth_m"])?;
        let pc = vg.pool;
        let mut set = Vec::new();
        for_box(
            g,
            [b[0] - reach, b[1] + reach, b[2] - reach, b[3] + reach],
            |n, x, y| set.push((n, x, y)),
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            let Some(r) = idx.query(x, y).first().copied() else {
                continue;
            };
            if r.s < st.s_out || dist([x, y], pc) <= pool_r + 0.5 {
                continue;
            }
            if r.k == len - 2 && r.t >= 1.0 {
                continue;
            }
            let rc = st.level_at(r.s);
            let bed = rc.level - st.depth;
            let top = rc.level + st.freeboard;
            if rc.kind == ReachKind::Pond {
                if r.d <= pond_half {
                    let e = pond_half - r.d;
                    g.z[n] = if e <= pond_shelf {
                        pond_level - WAIST_M * e / pond_shelf
                    } else {
                        (pond_level - pond_depth).max(pond_level - WAIST_M - (e - pond_shelf) / 2.0)
                    };
                    g.tag[n] = tag::POND;
                    continue;
                }
            } else if r.d <= rc.hw {
                let wb = rc.hw - run * (top - bed);
                g.z[n] = if r.d <= wb {
                    bed
                } else {
                    top.min(bed + (r.d - wb) / run)
                };
                g.tag[n] = tag::STREAM;
                continue;
            }
            if !vg.road_at[n].is_nan() {
                continue;
            }
            let e = r.d - rc.hw;
            if e > reach {
                continue;
            }
            let z = bank(g.z[n], top, e);
            if z != g.z[n] {
                g.z[n] = z;
                if g.tag[n] == 0 {
                    g.tag[n] = tag::STREAM;
                }
            }
        }
    }
    // The race: the head race at the pond's level to the wheel, the tail race below it.
    {
        let rc = &vg.race;
        let half = v.f64(&["mill", "race", "half_width_m"])?;
        let depth = v.f64(&["mill", "race", "depth_m"])?;
        let over = v.f64(&["stream", "bank_top_over_reach_m"])?;
        let idx = SegIndex::new(vec![Indexed {
            pts: rc.pl.clone(),
            s: rc.ps.clone(),
            reach: half + 4.0,
        }]);
        let b = bbox(&rc.pl);
        let mut set = Vec::new();
        for_box(
            g,
            [b[0] - 6.0, b[1] + 6.0, b[2] - 6.0, b[3] + 6.0],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            let Some(r) = idx.query(x, y).first().copied() else {
                continue;
            };
            let lv = if r.s <= rc.sw { rc.head } else { rc.tail };
            let bed = lv - depth;
            let top = lv + over;
            if r.d <= half {
                let wb = half - 0.5 * (top - bed);
                g.z[n] = if r.d <= wb {
                    bed
                } else {
                    top.min(bed + (r.d - wb) / 0.5)
                };
                g.tag[n] = tag::RACE;
                continue;
            }
            let e = r.d - half;
            if e > 3.0 || g.tag[n] == tag::STREAM || g.tag[n] == tag::POND {
                continue;
            }
            g.z[n] = bank(g.z[n], top, e);
        }
    }
    // The fishpond: cut into its ground.
    {
        let r = rect_m(&v.f64s(&["water_bodies", "fishpond", "rect_m"])?);
        let level = v.f64(&["water_bodies", "fishpond", "level_m"])?;
        let shelf = v.f64(&["water_bodies", "fishpond", "shelf_m"])?;
        let depth = v.f64(&["water_bodies", "fishpond", "depth_m"])?;
        let mut set = Vec::new();
        for_box(
            g,
            [r[0] - 1.0, r[1] + 1.0, r[2] - 1.0, r[3] + 1.0],
            |n, x, y| {
                set.push((n, x, y));
            },
        );
        for (n, x, y) in set {
            if g.zone[n] != mv {
                continue;
            }
            let e = (x - r[0]).min(r[1] - x).min(y - r[2]).min(r[3] - y);
            if e < 0.0 {
                continue;
            }
            let bed = if e <= shelf {
                level - WAIST_M * e / shelf
            } else {
                (level - depth).max(level - WAIST_M - (e - shelf) / 2.0)
            };
            if bed < g.z[n] {
                g.z[n] = bed;
                g.tag[n] = tag::FISHPOND;
            }
        }
        // Its kerb (0.3 m on the pond's level ground) stood 0.8 to 1.0 m over the shelf
        // inside, the water's edge at its foot: a body that stepped in walked out only at the
        // corners. Every bank a body can get into is walked up (the architect's answer 4 of
        // 2026-12-25, after TW3): the ground at the kerb's inner face is raised to its top
        // less `KERB_STEP_M`, so that a body on the shelf steps out over it. On the lattice:
        // a node within a cell inside an edge is raised so that the ground at the face,
        // between it and the node outside, is that height.
        let ground = vg
            .levels
            .iter()
            .find(|l| l.group == "monastery" && l.key == "fishpond")
            .map(|l| l.level)
            .ok_or_else(|| anyhow!("the fishpond's level ground is not among [levels]"))?;
        let kerb = v.f64(&["things", "monastery", "fishpond_kerb", "height_m"])?;
        let want = ground + kerb - KERB_STEP_M;
        let cell = g.sheet.step;
        let mut raise = Vec::new();
        for_box(g, [r[0], r[1], r[2], r[3]], |n, x, y| raise.push((n, x, y)));
        for (n, x, y) in raise {
            if g.zone[n] != mv {
                continue;
            }
            let (i, j) = (n % g.sheet.w, n / g.sheet.w);
            let mut need = f64::MIN;
            for (d, di, dj) in [
                (x - r[0], -1, 0),
                (r[1] - x, 1, 0),
                (y - r[2], 0, -1),
                (r[3] - y, 0, 1),
            ] {
                if !(0.0..cell).contains(&d) {
                    continue;
                }
                let (Some(oi), Some(oj)) = (i.checked_add_signed(di), j.checked_add_signed(dj))
                else {
                    continue;
                };
                if oi >= g.sheet.w || oj >= g.sheet.h {
                    continue;
                }
                let o = g.sheet.idx(oi, oj);
                // The face at `d` inside the edge: a fraction (cell - d) / cell of the way
                // from the outside node to this one.
                let f = (cell - d) / cell;
                need = need.max(g.z[o] - (g.z[o] - want) / f);
            }
            if need > g.z[n] {
                g.z[n] = need;
            }
        }
    }
    Ok(())
}

/// No pocket a fallen body cannot leave (W10 2.12, W8 2.13's fill): over the valley's nodes
/// and those outside every zone within 150 m of its outline, a node more than 1 m under its
/// spill level (the highest ground on the lowest 8-neighbour path to an outlet) is raised to
/// 1 m under it. Outlets: every node outside that domain, the sheet's edge, the valley's
/// water, the quarry's cut and the door's cutting.
fn fill(g: &mut Ground, v: &Valley, vg: &mut ValleyGround) -> Result<()> {
    let under = v.f64(&["hollows", "fill_to_under_spill_m"])?;
    let (w, h) = (g.sheet.w, g.sheet.h);
    let n = w * h;
    let mv = vg.mv;
    // The domain: the valley's nodes (1), and those outside every zone within 38 nodes of the
    // valley's edge (2).
    let mut dom = vec![0u8; n];
    for (d, z) in dom.iter_mut().zip(&g.zone) {
        if *z == mv {
            *d = 1;
        }
    }
    {
        const R: i64 = 38;
        let mut near = vec![false; n];
        for j in 0..h as i64 {
            for i in 0..w as i64 {
                let k = j as usize * w + i as usize;
                if dom[k] == 0 {
                    continue;
                }
                let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| {
                    let (ii, jj) = (i + a, j + b);
                    ii >= 0
                        && jj >= 0
                        && ii < w as i64
                        && jj < h as i64
                        && dom[jj as usize * w + ii as usize] == 0
                });
                if !edge {
                    continue;
                }
                for b in -R..=R {
                    for a in -R..=R {
                        if a * a + b * b > R * R {
                            continue;
                        }
                        let (ii, jj) = (i + a, j + b);
                        if ii < 0 || jj < 0 || ii >= w as i64 || jj >= h as i64 {
                            continue;
                        }
                        let m = jj as usize * w + ii as usize;
                        if g.zone[m] < 0 {
                            near[m] = true;
                        }
                    }
                }
            }
        }
        for (d, near) in dom.iter_mut().zip(&near) {
            if *near {
                *d = 2;
            }
        }
    }
    let water = [
        tag::STREAM,
        tag::POOL,
        tag::POND,
        tag::RACE,
        tag::HEAD,
        tag::FISHPOND,
        tag::QUARRY,
        tag::CUTTING,
        tag::W8_STREAM,
    ];
    let mut outlet = vec![false; n];
    for j in 0..h {
        for i in 0..w {
            let k = j * w + i;
            if dom[k] == 0
                || i == 0
                || j == 0
                || i == w - 1
                || j == h - 1
                || water.contains(&g.tag[k])
            {
                outlet[k] = true;
            }
        }
    }
    // A priority flood from the outlets that touch the domain: each node's spill level is
    // the lowest, over the paths to an outlet, of the highest ground on the path.
    let mut lev = vec![0.0f64; n];
    let mut seen = vec![false; n];
    let mut heap: std::collections::BinaryHeap<Low> = std::collections::BinaryHeap::new();
    for k in 0..n {
        if !outlet[k] {
            continue;
        }
        let (i, j) = ((k % w) as i64, (k / w) as i64);
        let mut touch = dom[k] > 0;
        if !touch {
            'look: for b in -1..=1i64 {
                for a in -1..=1i64 {
                    let (ii, jj) = (i + a, j + b);
                    if ii >= 0 && jj >= 0 && ii < w as i64 && jj < h as i64 {
                        let m = jj as usize * w + ii as usize;
                        if dom[m] > 0 && !outlet[m] {
                            touch = true;
                            break 'look;
                        }
                    }
                }
            }
        }
        if !touch {
            continue;
        }
        seen[k] = true;
        lev[k] = g.z[k];
        heap.push(Low(g.z[k], k));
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
                if seen[nb] || dom[nb] == 0 || outlet[nb] {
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
                    if dom[nb] == 1 {
                        f.valley += 1;
                    } else {
                        f.outside += 1;
                    }
                    g.z[nb] = sp - under;
                    g.tag[nb] = tag::FILL;
                    f.nodes += 1;
                }
                lev[nb] = sp;
                heap.push(Low(sp, nb));
            }
        }
    }
    vg.filled = f;
    Ok(())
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

/// What the mountains' rule did (G13, `[mountains]`): the ring's nodes it looked at, those it
/// kept (ground a body may come to by its own reckoning, and their margin), those it moved
/// and how far; and what a body could walk on after it that it could not before.
#[derive(Clone, Debug, Default)]
pub struct Mountains {
    pub ring: usize,
    /// The west wall's face: the valley's nodes looked at, and those moved.
    pub west: usize,
    pub west_moved: usize,
    /// The most a node of the west wall's face moved either way (metres).
    pub west_most: f64,
    pub kept: usize,
    pub moved: usize,
    /// The most a node was raised and lowered (metres).
    pub raised: f64,
    pub lowered: f64,
    /// Cells of the ring's box under the mover's walkable slope after the rule, not before.
    pub newly_walkable: usize,
    /// Nodes the walkable flood from the zones' ground reaches after the rule, not before.
    pub grew: usize,
}

/// The steepest ground a body stands on (gm-core's mover: a floor's normal at 0.7 up or
/// more), as the square of a rise per run.
const WALK_RISE2: f64 = 1.0 / (0.7 * 0.7) - 1.0;

/// `3t² − 2t³` of `t` held to 0..1.
fn smooth01(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A box of the sheet's nodes, its own indices row by row.
#[derive(Clone, Copy)]
struct NodeBox {
    i0: usize,
    j0: usize,
    w: usize,
    h: usize,
}

impl NodeBox {
    fn sheet(&self, g: &Ground, k: usize) -> usize {
        g.sheet.idx(self.i0 + k % self.w, self.j0 + k / self.w)
    }

    /// The square of the gentler slope of the cell whose south-west node is `k` (its two
    /// triangles as the land splits them, the reference's `triAt`).
    fn cell_rise2(&self, z: &[f64], k: usize, step: f64) -> f64 {
        let (h00, h10, h01, h11) = (z[k], z[k + 1], z[k + self.w], z[k + self.w + 1]);
        let a = (h10 - h00) * (h10 - h00) + (h11 - h10) * (h11 - h10);
        let b = (h11 - h01) * (h11 - h01) + (h01 - h00) * (h01 - h00);
        a.min(b) / (step * step)
    }

    /// The nodes a flood from `seeds` reaches over cells whose gentler triangle rises at
    /// most `rise2` (squared rise per run): a cell it may cross brings in its four nodes.
    fn flood(&self, z: &[f64], seeds: &[bool], rise2: f64, step: f64) -> Vec<bool> {
        let mut seen = seeds.to_vec();
        let mut stack: Vec<usize> = (0..seen.len()).filter(|&k| seen[k]).collect();
        while let Some(k) = stack.pop() {
            let (i, j) = (k % self.w, k / self.w);
            for (ci, cj) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
                let (Some(a), Some(b)) = (i.checked_add_signed(ci), j.checked_add_signed(cj))
                else {
                    continue;
                };
                if a + 1 >= self.w || b + 1 >= self.h {
                    continue;
                }
                let c = b * self.w + a;
                if self.cell_rise2(z, c, step) > rise2 {
                    continue;
                }
                for m in [c, c + 1, c + self.w, c + self.w + 1] {
                    if !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
        }
        seen
    }

    /// Each node's distance (metres, a chamfer of the 8 neighbours) from the nearest of
    /// `from`, and that node's height.
    fn distance(&self, z: &[f64], from: &[bool], step: f64) -> (Vec<f64>, Vec<f64>) {
        let n = self.w * self.h;
        let mut d = vec![f64::INFINITY; n];
        let mut src = vec![0.0; n];
        for k in 0..n {
            if from[k] {
                d[k] = 0.0;
                src[k] = z[k];
            }
        }
        let diag = step * 2f64.sqrt();
        let (w, h) = (self.w as i64, self.h as i64);
        let mut relax = |k: usize, i: i64, j: i64, di: i64, dj: i64, c: f64| {
            let (a, b) = (i + di, j + dj);
            if a < 0 || b < 0 || a >= w || b >= h {
                return;
            }
            let m = (b * w + a) as usize;
            if d[m] + c < d[k] {
                d[k] = d[m] + c;
                src[k] = src[m];
            }
        };
        for j in 0..h {
            for i in 0..w {
                let k = (j * w + i) as usize;
                relax(k, i, j, -1, 0, step);
                relax(k, i, j, -1, -1, diag);
                relax(k, i, j, 0, -1, step);
                relax(k, i, j, 1, -1, diag);
            }
        }
        for j in (0..h).rev() {
            for i in (0..w).rev() {
                let k = (j * w + i) as usize;
                relax(k, i, j, 1, 0, step);
                relax(k, i, j, 1, 1, diag);
                relax(k, i, j, 0, 1, step);
                relax(k, i, j, -1, 1, diag);
            }
        }
        (d, src)
    }

    /// A field's mean over the square of `r` nodes each way about each node (the box's
    /// edges held), two passes of running sums.
    fn blur(&self, f: &[f64], r: usize) -> Vec<f64> {
        let pass = |src: &[f64], along_rows: bool| -> Vec<f64> {
            let (len, lines) = if along_rows {
                (self.w, self.h)
            } else {
                (self.h, self.w)
            };
            let at = |line: usize, k: usize| {
                if along_rows {
                    line * self.w + k
                } else {
                    k * self.w + line
                }
            };
            let mut out = vec![0.0; src.len()];
            for line in 0..lines {
                for k in 0..len {
                    let (a, b) = (k.saturating_sub(r), (k + r).min(len - 1));
                    let mut sum = 0.0;
                    for m in a..=b {
                        sum += src[at(line, m)];
                    }
                    out[at(line, k)] = sum / (b - a + 1) as f64;
                }
            }
            out
        };
        pass(&pass(f, true), false)
    }
}

/// The mountains round the valley (G13, the valley's `[mountains]`; docs/WORLD.md 16), last
/// of its rules: beyond the mountain line on the north and the east, outside every zone,
/// between the corners with Lake Country and with Quarry Hills, a skyline of peaks and
/// saddles from the land's own integer noise, and on it buttresses and gullies down the
/// faces, deepest in the face's middle and nothing at its foot and where it rolls over into
/// the crest. What a body may come to is kept: every node of a zone, every node another rule
/// wrote, and every node a flood from them reaches over cells gentler than `[keep]
/// rise_per_run` (steeper than the mover's floors), with a margin; the shape fades in beyond
/// it, and to nothing at either end of the ring. The west wall's face (`[mountains] west`,
/// G14) is the valley's own ground between its border with Quarry Hills and its floor: it
/// takes the relief alone, nothing within `fixed_m` of the border moving (the crest and the
/// seam with the neighbour's ground), its nodes kept as the ring's are but for being the
/// valley's, and every node within `solids_m` of a solid of the valley's table kept too.
pub(crate) fn mountains(g: &mut Ground, inp: &Inputs, v: &Valley) -> Result<Mountains> {
    let mut out = Mountains::default();
    if !v.params.contains_key("mountains") {
        return Ok(out);
    }
    let num = |path: &[&str]| -> Result<f64> {
        let mut p = vec!["mountains"];
        p.extend_from_slice(path);
        v.f64(&p)
    };
    let line = inp.pts(v.str(&["mountains", "line"])?)?;
    let ls = arcs(&line);
    let ends = v.pts(&["mountains", "ends_m"])?;
    if ends.len() != 2 {
        bail!("[mountains] ends_m names two points of the line");
    }
    let reach = num(&["reach_m"])?;
    let end_fade = num(&["end_fade_m"])?;
    // The valley's part of the line and `reach` beyond either end, every 16 m.
    let (mut sa, mut sb) = (
        nearest_s(&line, &ls, ends[0]),
        nearest_s(&line, &ls, ends[1]),
    );
    if sa > sb {
        std::mem::swap(&mut sa, &mut sb);
    }
    for e in &ends {
        let d = dist(pt_at(&line, &ls, nearest_s(&line, &ls, *e)), *e);
        if d > 1.0 {
            bail!("[mountains] ends_m: {e:?} lies {d:.1} m off the line");
        }
    }
    let (from, to) = ((sa - reach).max(0.0), (sb + reach).min(ls[ls.len() - 1]));
    let parts = ((to - from) / 16.0).ceil().max(1.0) as usize;
    let sub: Vec<P> = (0..=parts)
        .map(|k| pt_at(&line, &ls, from + (to - from) * k as f64 / parts as f64))
        .collect();
    let subs = arcs(&sub);
    let (sa, sb) = (
        nearest_s(&sub, &subs, ends[0]),
        nearest_s(&sub, &subs, ends[1]),
    );
    let (sa, sb) = (sa.min(sb), sa.max(sb));
    let idx = SegIndex::new(vec![Indexed::new(sub.clone(), reach)]);
    let b = bbox(&sub);
    let Some(([i0, i1], [j0, j1])) =
        g.sheet
            .nodes_in([b[0] - reach, b[1] + reach, b[2] - reach, b[3] + reach])
    else {
        return Ok(out);
    };
    let bx = NodeBox {
        i0,
        j0,
        w: i1 - i0 + 1,
        h: j1 - j0 + 1,
    };
    let n = bx.w * bx.h;
    let step = g.sheet.step;
    let base: Vec<f64> = (0..n).map(|k| g.z[bx.sheet(g, k)]).collect();
    // The west wall's face: the valley's nodes within its reach of the border with Quarry
    // Hills, between the border's ends, and how far each lies from the border and along it.
    let west = west_face(g, inp, v, bx)?;
    // What a body may come to: the zones' nodes (but the west face's), what another rule
    // wrote, the ground by a solid of the west face, and the ground a flood from them
    // reaches over cells gentler than the keep's slope.
    let seeds: Vec<bool> = (0..n)
        .map(|k| {
            let m = bx.sheet(g, k);
            (g.zone[m] >= 0 && west.as_ref().is_none_or(|w| w.at[k].is_none()))
                || (g.tag[m] != super::super::ground::shaped::NATURAL && g.tag[m] != tag::RELIEF)
                || west.as_ref().is_some_and(|w| w.by_solid[k])
        })
        .collect();
    let keep_rise = num(&["keep", "rise_per_run"])?;
    let kept = bx.flood(&base, &seeds, keep_rise * keep_rise, step);
    let (kd, foot) = bx.distance(&base, &kept, step);
    let margin = num(&["keep", "margin_m"])?;
    let keep_fade = num(&["keep", "fade_m"])?;
    // The skyline: ridges where the noise crosses nothing, sharp, and broad saddles between.
    let sky = |k: &str| num(&["skyline", k]);
    let sky_noise = ValueNoise::new(sky("seed")? as u64);
    let sky_period = (sky("period_m")? * 32.0).round() as u32;
    let sky_octaves = sky("octaves")? as u32;
    let (sky_amp, sky_ridge) = (sky("amplitude_m")?, sky("ridge")?);
    let sky_round = sky("round")?;
    let (sky_from, sky_full) = (sky("from_m")?, sky("full_m")?);
    let mut z = base.clone();
    for k in 0..n {
        let m = bx.sheet(g, k);
        if g.zone[m] >= 0 || kept[k] {
            continue;
        }
        let (x, y) = (g.sheet.x(i0 + k % bx.w), g.sheet.y(j0 + k / bx.w));
        let Some(q) = idx.one(x, y) else {
            continue;
        };
        if q.s <= sa || q.s >= sb {
            continue;
        }
        out.ring += 1;
        let w = smooth01((q.s - sa) / end_fade)
            * smooth01((sb - q.s) / end_fade)
            * smooth01((kd[k] - margin) / keep_fade);
        if w <= 0.0 {
            continue;
        }
        let h = base[k];
        let (xu, yu) = ((x * 32.0).round() as i64, (y * 32.0).round() as i64);
        let nv = sky_noise.fractal(xu, yu, sky_period, sky_octaves) as f64 / ONE as f64;
        let t = (((nv * nv + sky_round * sky_round).sqrt() - sky_round) / sky_ridge).min(1.0);
        let peak = 1.0 - 2.0 * t * (2.0 - t);
        let up = smooth01((h - sky_from) / (sky_full - sky_from));
        z[k] = h + sky_amp * w * up * peak;
    }
    // The faces' relief, on the skyline's ground: buttresses and gullies running down the
    // fall line (the noise drawn out along it: the north and south faces' along y, the east
    // and west faces' along x, between them both by the bearing).
    let rel = |k: &str| num(&["relief", k]);
    let rel_noise = ValueNoise::new(rel("seed")? as u64);
    let vary_noise = ValueNoise::new(rel("seed")? as u64 ^ 0x5641_5259);
    let (rel_amp, rel_along, spacing, warp) = (
        rel("amplitude_m")?,
        rel("along")?,
        rel("spacing_m")?,
        rel("warp")?,
    );
    let warp_period = (rel("warp_period_m")? * 32.0).round() as u32;
    let (vary, vary_period) = (rel("vary")?, (rel("vary_period_m")? * 32.0).round() as u32);
    let face_reach = rel("reach_m")?;
    let (keep_fade, reach_fade) = (rel("keep_fade_m")?, rel("reach_fade_m")?);
    // A buttress and its gully: -1 at the gully's floor (a V), +1 on the buttress (round).
    let rib = |u: f64| {
        let f = u - u.floor();
        8.0 * f * (1.0 - f) - 1.0
    };
    let foot_rise = rel("foot_rise_m")?;
    // The foot's height under each node: the nearest kept node's, blurred over 64 m so that
    // it does not jump where the nearest changes.
    let foot = bx.blur(&foot, (64.0 / step).round() as usize);
    let (crest0, crest1) = (
        rel("crest_from_rise_per_run")?,
        rel("crest_full_rise_per_run")?,
    );
    let sky_z = z.clone();
    let at = |k: usize, di: i64, dj: i64| {
        let (i, j) = ((k % bx.w) as i64 + di, (k / bx.w) as i64 + dj);
        let (i, j) = (i.clamp(0, bx.w as i64 - 1), j.clamp(0, bx.h as i64 - 1));
        sky_z[j as usize * bx.w + i as usize]
    };
    for k in 0..n {
        let m = bx.sheet(g, k);
        if kept[k] {
            continue;
        }
        let (x, y) = (g.sheet.x(i0 + k % bx.w), g.sheet.y(j0 + k / bx.w));
        // The ring's ground beyond the line, or the west wall's face (its own margin, fade
        // and height of growth: a face a tenth as deep as the ring's).
        let (mut kmargin, mut kfade, mut grow) = (margin, keep_fade, foot_rise);
        let along = if g.zone[m] >= 0 {
            match west.as_ref().and_then(|w| w.at[k].map(|a| (a, w))) {
                Some((a, w)) => {
                    (kmargin, kfade, grow) = (w.margin, w.fade, w.grow);
                    a
                }
                None => continue,
            }
        } else {
            let Some(q) = idx.one(x, y) else {
                continue;
            };
            if q.s <= sa || q.s >= sb {
                continue;
            }
            smooth01((q.s - sa) / end_fade)
                * smooth01((sb - q.s) / end_fade)
                * smooth01((face_reach - q.d) / reach_fade)
        };
        let w = along
            * smooth01((kd[k] - kmargin) / kfade)
            * if grow > 0.0 {
                smooth01((base[k] - foot[k]) / grow)
            } else {
                1.0
            };
        if w <= 0.0 {
            continue;
        }
        let (gx, gy) = (
            (at(k, 4, 0) - at(k, -4, 0)) / (8.0 * step),
            (at(k, 0, 4) - at(k, 0, -4)) / (8.0 * step),
        );
        let g2 = gx * gx + gy * gy;
        let face = smooth01((g2.sqrt() - crest0) / (crest1 - crest0));
        if face <= 0.0 {
            continue;
        }
        let (xu, yu) = ((x * 32.0).round() as i64, (y * 32.0).round() as i64);
        // Across the fall line every `spacing`, the place warped by the noise drawn out down
        // it: the north and south faces' ribs counted along x, the east and west faces' along
        // y, mixed by the bearing.
        let warp_y = rel_noise.fractal(xu, (yu as f64 / rel_along).round() as i64, warp_period, 2)
            as f64
            / ONE as f64;
        let warp_x = rel_noise.fractal((xu as f64 / rel_along).round() as i64, yu, warp_period, 2)
            as f64
            / ONE as f64;
        let across = (gy * gy * rib(x / spacing + warp * warp_y)
            + gx * gx * rib(y / spacing + warp * warp_x))
            / g2;
        let depth =
            1.0 - vary + vary * vary_noise.fractal(xu, yu, vary_period, 1) as f64 / ONE as f64;
        z[k] += rel_amp * w * face * depth * across;
    }
    // The west face moves only where every cell a moved node touches stays steeper than
    // `steep_deg` before and after (both its triangles): the face's kinds, its trees and the
    // things strewn by slope stay what they were. A node that would make one gentler goes
    // back, until none does.
    if let Some(w) = west.as_ref() {
        let steep2 = w.steep2;
        let steep_cell = |z: &[f64], c: usize| bx.cell_rise2(z, c, step) > steep2;
        loop {
            let mut back = 0;
            for k in 0..n {
                if z[k] == base[k] || w.at[k].is_none() {
                    continue;
                }
                let (i, j) = (k % bx.w, k / bx.w);
                let cells = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .into_iter()
                    .filter(|&(di, dj)| {
                        i >= di && j >= dj && i - di + 1 < bx.w && j - dj + 1 < bx.h
                    })
                    .map(|(di, dj)| (j - dj) * bx.w + (i - di));
                if cells
                    .into_iter()
                    .any(|c| !steep_cell(&base, c) || !steep_cell(&z, c))
                {
                    z[k] = base[k];
                    back += 1;
                }
            }
            if back == 0 {
                break;
            }
        }
    }
    for k in 0..n {
        out.kept += usize::from(kept[k]);
        if z[k] == base[k] {
            continue;
        }
        out.moved += 1;
        if g.zone[bx.sheet(g, k)] >= 0 {
            out.west_moved += 1;
            out.west_most = out.west_most.max((z[k] - base[k]).abs());
        }
        out.raised = out.raised.max(z[k] - base[k]);
        out.lowered = out.lowered.max(base[k] - z[k]);
        let m = bx.sheet(g, k);
        g.z[m] = z[k];
    }
    for k in 0..n {
        let (i, j) = (k % bx.w, k / bx.w);
        if i + 1 < bx.w
            && j + 1 < bx.h
            && bx.cell_rise2(&z, k, step) <= WALK_RISE2
            && bx.cell_rise2(&base, k, step) > WALK_RISE2
        {
            out.newly_walkable += 1;
        }
    }
    let was = bx.flood(&base, &seeds, WALK_RISE2, step);
    let now = bx.flood(&z, &seeds, WALK_RISE2, step);
    out.grew = (0..n).filter(|&k| now[k] && !was[k]).count();
    out.west = west.map_or(0, |w| w.at.iter().filter(|a| a.is_some()).count());
    Ok(out)
}

/// The west wall's face as the mountains' rule reads it (`[mountains] west`): for each node
/// of the box, its weight along and across the face when it is one of the face's (the
/// valley's, within the reach of the border with Quarry Hills and between its ends: growing
/// from nothing over `end_fade_m` inside either end and over `fixed_fade_m` past `fixed_m`
/// from the border), and whether it lies within `solids_m` of a solid of the valley's table.
struct WestFace {
    at: Vec<Option<f64>>,
    by_solid: Vec<bool>,
    margin: f64,
    fade: f64,
    grow: f64,
    /// The squared rise per run of `steep_deg`.
    steep2: f64,
}

fn west_face(g: &Ground, inp: &Inputs, v: &Valley, bx: NodeBox) -> Result<Option<WestFace>> {
    if v.param(&["mountains", "west"]).is_err() {
        return Ok(None);
    }
    let num = |k: &str| v.f64(&["mountains", "west", k]);
    let line = inp.pts(v.str(&["mountains", "west", "line"])?)?;
    let ls = arcs(&line);
    let ends = v.pts(&["mountains", "west", "ends_m"])?;
    if ends.len() != 2 {
        bail!("[mountains] west: ends_m names two points of the line");
    }
    let (mut sa, mut sb) = (
        nearest_s(&line, &ls, ends[0]),
        nearest_s(&line, &ls, ends[1]),
    );
    if sa > sb {
        std::mem::swap(&mut sa, &mut sb);
    }
    let (reach, end_fade) = (num("reach_m")?, num("end_fade_m")?);
    let (fixed, fixed_fade, near) = (num("fixed_m")?, num("fixed_fade_m")?, num("solids_m")?);
    let idx = SegIndex::new(vec![Indexed::new(line.clone(), reach)]);
    let mv = inp.zone_index(v.str(&["frame", "zone"])?)? as i8;
    let n = bx.w * bx.h;
    let mut at = vec![None; n];
    let mut lo = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    for (k, at) in at.iter_mut().enumerate() {
        let m = bx.sheet(g, k);
        if g.zone[m] != mv {
            continue;
        }
        let (x, y) = (g.sheet.x(bx.i0 + k % bx.w), g.sheet.y(bx.j0 + k / bx.w));
        let Some(q) = idx.one(x, y) else {
            continue;
        };
        if q.s <= sa || q.s >= sb || q.d >= reach {
            continue;
        }
        *at = Some(
            smooth01((q.s - sa) / end_fade)
                * smooth01((sb - q.s) / end_fade)
                * smooth01((q.d - fixed) / fixed_fade),
        );
        lo = [lo[0].min(x), lo[1].max(x), lo[2].min(y), lo[3].max(y)];
    }
    let solids: Vec<super::things::Footprint> = v
        .boxes()?
        .iter()
        .map(super::things::Footprint::of_row)
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .filter(|f| {
            let b = f.bbox(near);
            b[0] <= lo[1] && b[1] >= lo[0] && b[2] <= lo[3] && b[3] >= lo[2]
        })
        .collect();
    let by_solid = (0..n)
        .map(|k| {
            at[k].is_some() && {
                let (x, y) = (g.sheet.x(bx.i0 + k % bx.w), g.sheet.y(bx.j0 + k / bx.w));
                solids.iter().any(|f| f.dist(x, y) < near)
            }
        })
        .collect();
    Ok(Some(WestFace {
        at,
        by_solid,
        margin: num("margin_m")?,
        fade: num("keep_fade_m")?,
        grow: num("foot_rise_m")?,
        steep2: num("steep_deg")?.to_radians().tan().powi(2),
    }))
}
