//! The valley's ground kinds (study W10 section 3, its reference's `kinds10.mjs`): one a cell
//! whose south-west node lies in the valley, decided at the cell's middle by that node's tag,
//! the first that matches winning: the ways (the precinct's gravel), under water, the banks,
//! snow, the quarry and the cutting, scree, rock, the heart's level ground, the monastery's,
//! the farms' and the mill's yards, the herb garden and the graveyard, the terraces, the
//! orchard, the camps' grounds and the forest (since 2026-12-31, TB-207: wood unless a
//! clearing, in place of the five woods), the cottages' plots, the open land. The training
//! ground's packed earth is worn by use (`[yard]`, G14): hard-trodden where people walk and
//! train, thin turf inside the Yard's walls where nobody goes. Since 2026-12-31 (TB-200) it
//! stands in the monastery's wall alone: the heart's old Yard and rings are open land. Since
//! 2027-01-02 (TB-338) the ways across the outer court are drawn in it (`[court_ways]`), and
//! (TB-288) the house's fields in the precinct's north strip and their cart ways (`[fields]`).

use std::collections::BTreeMap;

use anyhow::{Result, anyhow, bail};
use gm_land::noise::{ONE, ValueNoise};

use super::super::geom::{Indexed, P, SegIndex, dist, in_poly};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::{Inputs, points};
use super::Valley;
use super::ground::{ValleyGround, tag};
use super::things::Footprint;

/// The graveyard's ground (W10 5.9: three rows of eight stones from (3,226, 3,552), 6 by 4 m
/// apart) with a few metres round it, as the reference draws it: west, east, south, north.
const GRAVES: [f64; 4] = [3220.0, 3274.0, 3548.0, 3566.0];
/// The open land above this is rough grass (W10 3, kind 15).
const ROUGH_OVER_M: f64 = 400.0;
const SNOW_M: f64 = 850.0;
const ROCK_DEG: f64 = 40.0;

/// A turned rectangle: its middle, its width and depth, its yaw in degrees.
struct Plot {
    c: P,
    w: f64,
    d: f64,
    yaw: f64,
}

/// What the valley's kinds are decided from.
pub struct ValleyKinds {
    index: BTreeMap<String, u8>,
    /// The training ground's two terraces inside the monastery's wall (west, east, south,
    /// north) and its rings' middles.
    training: [[f64; 4]; 2],
    training_rings: Vec<P>,
    green: [f64; 4],
    market: [f64; 4],
    /// The forest (`[forest]`, since 2026-12-31, TB-207): its floor wherever it is wood, the
    /// camps' grounds trodden (`clearings.csv`), in place of the five woods' outlines.
    forest: super::forest::Forest,
    orchard: Vec<P>,
    terraces: Vec<P>,
    herb: [f64; 4],
    church: [f64; 4],
    cloister: [f64; 4],
    plots: Vec<Plot>,
    precinct: Vec<usize>,
    base: f64,
    step: f64,
    /// Each node's water level (NaN dry), the valley's.
    water: Vec<f32>,
    /// The heart's earth worn by use (`[yard]`), when the valley has the table.
    worn: Option<Worn>,
    /// The ways across the monastery's outer court (`[court_ways]`, TB-338), when the valley
    /// has the table.
    court: Option<CourtWays>,
    /// The house's fields (`[fields]`, TB-288): the plots and their kinds, the cart ways and
    /// theirs, when the valley has the table.
    fields: Option<(super::fields::Fields, BTreeMap<String, u8>, u8)>,
}

/// The ways across the monastery's outer court drawn under the feet (TB-338, the valley's
/// `[court_ways]`; docs/WORLD.md 16): the precinct's ways' centre lines, found within
/// `mid_within_m` of a cell's middle; the court's well and the spur from the church road to it,
/// and the track along the posts from the church to the cloister, packed earth. Kinds only: nothing a body walks on moves.
struct CourtWays {
    lines: SegIndex,
    worn: u8,
    well: P,
    well_r: f64,
    spur: (P, P),
    spur_half: f64,
    /// The gate's passage: a line and its half width.
    passage: (P, P),
    passage_half: f64,
    /// The worn track to the cloister: its line and its half width.
    track: Vec<P>,
    track_half: f64,
}

impl CourtWays {
    fn new(v: &Valley, index: &BTreeMap<String, u8>, vg: &ValleyGround) -> Result<Self> {
        let kind = |k: &str| -> Result<u8> {
            let key = v.str(&["court_ways", k])?;
            index
                .get(key)
                .copied()
                .ok_or_else(|| anyhow!("[court_ways] {k}: the palette has no {key}"))
        };
        let mid = v.f64(&["court_ways", "mid_within_m"])?;
        let lines = SegIndex::new(
            vg.ways
                .iter()
                .filter(|w| w.id.starts_with("precinct_"))
                .map(|w| Indexed::new(w.pts.clone(), mid))
                .collect(),
        );
        let at = v.f64s(&["things", "monastery", "court_well", "at_m"])?;
        let well = [at[0], at[1]];
        let well_r = v.f64(&["things", "monastery", "court_well", "radius_m"])?
            + v.f64(&["court_ways", "well_round_m"])?;
        let id = v.str(&["court_ways", "spur_way"])?;
        let way = vg
            .ways
            .iter()
            .find(|w| w.id == id)
            .ok_or_else(|| anyhow!("[court_ways] spur_way: no way {id}"))?;
        let gate = v.f64s(&["court_ways", "passage_m"])?;
        if gate.len() != 4 {
            bail!("[court_ways] passage_m: two points, four numbers");
        }
        let mut near = (f64::INFINITY, well);
        for k in 0..way.pts.len().saturating_sub(1) {
            let (a, b) = (way.pts[k], way.pts[k + 1]);
            let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = ux * ux + uy * uy;
            let t = if l2 > 0.0 {
                (((well[0] - a[0]) * ux + (well[1] - a[1]) * uy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let q = [a[0] + t * ux, a[1] + t * uy];
            if dist(q, well) < near.0 {
                near = (dist(q, well), q);
            }
        }
        Ok(CourtWays {
            lines,
            worn: kind("worn")?,
            well,
            well_r,
            spur: (well, near.1),
            spur_half: v.f64(&["court_ways", "spur_half_m"])?,
            passage: ([gate[0], gate[1]], [gate[2], gate[3]]),
            passage_half: v.f64(&["court_ways", "passage_half_m"])?,
            track: v.pts(&["court_ways", "track_m"])?,
            track_half: v.f64(&["court_ways", "track_half_m"])?,
        })
    }

    /// Whether a cell's middle lies within reach of a precinct way's centre line.
    fn on_line(&self, p: P) -> bool {
        !self.lines.query(p[0], p[1]).is_empty()
    }

    /// Whether a cell's middle is on the worn track to the cloister.
    fn on_track(&self, p: P) -> bool {
        self.track
            .windows(2)
            .any(|w| seg_dist(w[0], w[1], p).0.abs() <= self.track_half)
    }

    /// Whether a cell's middle is on the gate's passage.
    fn in_passage(&self, p: P) -> bool {
        seg_dist(self.passage.0, self.passage.1, p).0.abs() <= self.passage_half
    }

    /// Whether a cell's middle is on the court's well's worn earth.
    fn at_well(&self, p: P) -> bool {
        dist(p, self.well) <= self.well_r
            || seg_dist(self.spur.0, self.spur.1, p).0.abs() <= self.spur_half
    }
}

/// The heart's packed earth worn by use (G14, the valley's `[yard]`; docs/WORLD.md 16): which
/// of its cells are hard-trodden, which thin turf, from what the valley's tables say stands
/// and happens there. Kinds only: nothing a body walks on moves.
struct Worn {
    trodden: u8,
    turf: u8,
    /// The trodden lines' segments, each with its half width.
    lines: Vec<(P, P, f64)>,
    /// The trodden patches: a middle and a radius.
    patches: Vec<(P, f64)>,
    /// The rings' middles and their trodden floors' radius.
    rings: Vec<P>,
    ring_floor: f64,
    wander: f64,
    edge: f64,
    /// The Yard inside its walls (west, east, south, north) and the gaps in them.
    walls: [f64; 4],
    gaps: Vec<(P, P)>,
    /// What stands in the Yard and breaks the turf: boxes' footprints and dressing's feet.
    boxes: Vec<Footprint>,
    feet: Vec<P>,
    band: f64,
    band_noise: f64,
    gap_off: f64,
    thing_off: f64,
    /// The noises: the lines' wander, every edge, the turf's band; their periods in units.
    noise: [(ValueNoise, u32); 3],
}

/// A unit vector from an angle of the valley's tables (degrees, 0 east, 90 north), exact on
/// the quarter turns.
fn facing(angle: f64) -> P {
    let a = angle.rem_euclid(360.0);
    let quarter = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
    let k = (a / 90.0).round();
    if a == k * 90.0 {
        quarter[(k as usize) % 4]
    } else {
        [a.to_radians().cos(), a.to_radians().sin()]
    }
}

/// The distance of `p` from the segment `a`-`b`, and whether its nearest point lies inside
/// the segment: then signed (left of the way from `a` to `b` positive), else to the nearer
/// end.
fn seg_dist(a: P, b: P, p: P) -> (f64, bool) {
    let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = ux * ux + uy * uy;
    let t = if l2 > 0.0 {
        ((p[0] - a[0]) * ux + (p[1] - a[1]) * uy) / l2
    } else {
        0.0
    };
    if t > 0.0 && t < 1.0 {
        ((ux * (p[1] - a[1]) - uy * (p[0] - a[0])) / l2.sqrt(), true)
    } else {
        (dist(p, a).min(dist(p, b)), false)
    }
}

impl Worn {
    fn new(v: &Valley, index: &BTreeMap<String, u8>, rings: &[P]) -> Result<Self> {
        let num = |k: &str| v.f64(&["yard", k]);
        let kind = |k: &str| -> Result<u8> {
            let key = v.str(&["yard", k])?;
            index
                .get(key)
                .copied()
                .ok_or_else(|| anyhow!("[yard] {k}: {key} is no colour of the palette"))
        };
        // The places the lines join, from the valley's tables: since 2026-12-31 the training
        // ground's inside the monastery's wall (`frame.training`, `[things.training]`); where
        // the heart's street ran on to the arch, the Yard's street leaves the rings' terrace
        // for the cloister (`[yard] north_end_local`).
        let posts = v.pts(&["things", "training", "gateway_posts", "at_local"])?;
        let mean = |ps: &[P]| {
            let n = ps.len().max(1) as f64;
            [
                ps.iter().map(|p| p[0]).sum::<f64>() / n,
                ps.iter().map(|p| p[1]).sum::<f64>() / n,
            ]
        };
        let gate = v.training(mean(&posts))?;
        let arch = v.training(v.pt(&["yard", "north_end_local"])?)?;
        let path = v.dir.join("entities.map.txt");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| anyhow!("reading {}: {e}", path.display()))?;
        let ents = gm_bsp::entity::parse_entities(&text)
            .map_err(|e| anyhow!("{}: {e}", path.display()))?;
        let at = |e: &gm_bsp::Entity| {
            e.origin()
                .map(|o| [f64::from(o.x) / 32.0, f64::from(o.y) / 32.0])
        };
        let spawns: Vec<P> = ents
            .iter()
            .filter(|e| e.classname() == "gm_spawn" && e.get("first") == Some("1"))
            .filter_map(at)
            .collect();
        if spawns.is_empty() {
            bail!("[yard]: the valley has no first spawns");
        }
        let spawns = mean(&spawns);
        let goal = |key: &str| -> Result<P> {
            ents.iter()
                .find(|e| e.classname() == "gm_goal" && e.get("key") == Some(key))
                .and_then(at)
                .ok_or_else(|| anyhow!("[yard]: the valley has no goal {key}"))
        };
        let dummies: Vec<(P, P, &str)> = ents
            .iter()
            .filter(|e| e.classname() == "gm_creature" && e.get("creature") == Some("dummy"))
            .filter_map(|e| {
                let a = e.get("angle").and_then(|a| a.parse::<f64>().ok())?;
                Some((at(e)?, facing(a), e.get("encounter")?))
            })
            .collect();
        // The walls: the Yard's stretches in boxes.csv, the box they close and the gaps between
        // the stretches along a side.
        let rows = v.boxes()?;
        let stretches: Vec<(P, P)> = rows
            .iter()
            .filter(|r| {
                r.get("thing").ok() == Some("Training Yard")
                    && r.get("part").ok() == Some("wall stretch")
            })
            .map(|r| {
                let m = |k: &str| -> Result<P> {
                    let u = super::things::upoint(r, k)?;
                    Ok([u[0] / 32.0, u[1] / 32.0])
                };
                Ok((m("from_u")?, m("to_u")?))
            })
            .collect::<Result<_>>()?;
        if stretches.is_empty() {
            bail!("[yard]: boxes.csv has no stretch of the Training Yard's walls");
        }
        let mut walls = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for (a, b) in &stretches {
            for p in [a, b] {
                walls = [
                    walls[0].min(p[0]),
                    walls[1].max(p[0]),
                    walls[2].min(p[1]),
                    walls[3].max(p[1]),
                ];
            }
        }
        let mut gaps = Vec::new();
        for (along, side) in [(0, walls[2]), (0, walls[3]), (1, walls[0]), (1, walls[1])] {
            let across = 1 - along;
            let mut cover: Vec<(f64, f64)> = stretches
                .iter()
                .filter(|(a, b)| (a[across] - side).abs() < 1.0 && (b[across] - side).abs() < 1.0)
                .map(|(a, b)| (a[along].min(b[along]), a[along].max(b[along])))
                .collect();
            cover.sort_by(|p, q| p.0.total_cmp(&q.0));
            for w in cover.windows(2) {
                if w[1].0 - w[0].1 > 2.0 {
                    let (mut p, mut q) = ([0.0; 2], [0.0; 2]);
                    p[along] = w[0].1;
                    q[along] = w[1].0;
                    p[across] = side;
                    q[across] = side;
                    gaps.push((p, q));
                }
            }
        }
        let inside =
            |p: P| p[0] > walls[0] && p[0] < walls[1] && p[1] > walls[2] && p[1] < walls[3];
        let boxes = rows
            .iter()
            .filter(|r| r.get("part").ok() != Some("wall stretch"))
            .map(Footprint::of_row)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|f| inside(f.c) || gaps.iter().any(|g| seg_dist(g.0, g.1, f.c).0.abs() < 2.0))
            .collect();
        let keeps: Vec<String> = v
            .list(&["yard", "turf_keeps"])?
            .iter()
            .filter_map(|m| m.as_str().map(str::to_string))
            .collect();
        let feet = super::dressing::rows(v)?
            .into_iter()
            .filter(|r| !keeps.contains(&r.model))
            .map(|r| [r.at[0] / 32.0, r.at[1] / 32.0])
            .filter(|p| inside(*p))
            .collect();
        // The lines: the Yard's street from outside the Gateway through it to its north end;
        // from the first spawns to the rack, the range's line and up its lane; from the first
        // spawns to the dummies' ground and on to the rack; from the north gap to each side
        // ring and on to the north end. The patches: before every dummy, the rack's and the
        // range's goals.
        let (street, fork) = (num("street_half_m")?, num("fork_half_m")?);
        let outside = num("outside_m")?;
        let mut lines = vec![
            ([gate[0], gate[1] - outside], gate, street),
            (gate, arch, street),
        ];
        let range = goal("range")?;
        let lane_end = dummies
            .iter()
            .filter(|d| d.2 == "range")
            .map(|d| d.0)
            .max_by(|p, q| dist(*p, range).total_cmp(&dist(*q, range)))
            .ok_or_else(|| anyhow!("[yard]: the range has no dummy"))?;
        let mut chain = |ps: &[P]| {
            for w in ps.windows(2) {
                lines.push((w[0], w[1], fork));
            }
        };
        chain(&[spawns, goal("rack")?, range, lane_end]);
        chain(&[spawns, goal("arrival")?]);
        // From the dummies' ground on to the rack, the next lesson (TB-201, 2026-12-31): seen
        // from the first spawns it runs under the church and points on at its road.
        chain(&[goal("arrival")?, goal("rack")?]);
        let north = gaps
            .iter()
            .filter(|g| (g.0[1] - walls[3]).abs() < 1.0)
            .map(|g| [(g.0[0] + g.1[0]) / 2.0, walls[3]])
            .next()
            .ok_or_else(|| anyhow!("[yard]: the Yard's north wall has no gap"))?;
        for r in rings {
            if (r[0] - arch[0]).abs() > 1.0 {
                chain(&[north, *r, arch]);
            }
        }
        let (before, patch) = (num("before_m")?, num("patch_m")?);
        let mut patches: Vec<(P, f64)> = dummies
            .iter()
            .map(|(p, f, _)| ([p[0] + before * f[0], p[1] + before * f[1]], patch))
            .collect();
        patches.push((goal("rack")?, patch));
        patches.push((range, patch));
        let seed = num("seed")? as u64;
        let period = |k: &str| -> Result<u32> { Ok((num(k)? * 32.0).round() as u32) };
        Ok(Worn {
            trodden: kind("trodden")?,
            turf: kind("turf")?,
            lines,
            patches,
            rings: rings.to_vec(),
            ring_floor: num("ring_floor_m")?,
            wander: num("wander_m")?,
            edge: num("edge_m")?,
            walls,
            gaps,
            boxes,
            feet,
            band: num("turf_band_m")?,
            band_noise: num("turf_noise_m")?,
            gap_off: num("gap_off_m")?,
            thing_off: num("thing_off_m")?,
            noise: [
                (ValueNoise::new(seed), period("wander_period_m")?),
                (ValueNoise::new(seed ^ 0x45_4447), period("edge_period_m")?),
                (ValueNoise::new(seed ^ 0x54_5552), period("turf_period_m")?),
            ],
        })
    }

    /// The noise `k` at a point, in -1..1.
    fn noise(&self, k: usize, p: P) -> f64 {
        let (n, period) = &self.noise[k];
        let (xu, yu) = ((p[0] * 32.0).round() as i64, (p[1] * 32.0).round() as i64);
        n.value(xu, yu, *period) as f64 / ONE as f64
    }

    /// The kind of a cell of the heart's packed earth whose middle is `p`: trodden, thin turf
    /// or none (the yard's own).
    fn of(&self, p: P) -> Option<u8> {
        let edge = self.edge * self.noise(1, p);
        let wander = self.wander * self.noise(0, p);
        let on_line = self.lines.iter().any(|&(a, b, half)| {
            let (d, inner) = seg_dist(a, b, p);
            let d = if inner { (d + wander).abs() } else { d };
            d < half + edge
        });
        if on_line
            || self.patches.iter().any(|&(c, r)| dist(p, c) < r + edge)
            || self
                .rings
                .iter()
                .any(|&c| dist(p, c) < self.ring_floor + edge)
        {
            return Some(self.trodden);
        }
        let w = self.walls;
        let (dx, dy) = (
            (p[0] - w[0]).min(w[1] - p[0]),
            (p[1] - w[2]).min(w[3] - p[1]),
        );
        if dx <= 0.0 || dy <= 0.0 {
            return None;
        }
        // Nearness to the walls summed over both sides: a corner's turf runs twice as deep
        // along its diagonal as the band along a wall.
        let deep = dx * dy / (dx + dy);
        if deep >= self.band + self.band_noise * self.noise(2, p) {
            return None;
        }
        let off = |r: f64| r + edge.abs() * 0.5;
        if self
            .gaps
            .iter()
            .any(|g| seg_dist(g.0, g.1, p).0.abs() < off(self.gap_off))
            || self
                .boxes
                .iter()
                .any(|f| f.dist(p[0], p[1]) < off(self.thing_off))
            || self.feet.iter().any(|f| dist(p, *f) < off(self.thing_off))
        {
            return None;
        }
        Some(self.turf)
    }
}

impl ValleyKinds {
    pub fn new(inp: &Inputs, v: &Valley, vg: &ValleyGround, water: Vec<f32>) -> Result<Self> {
        let index = inp
            .palette
            .iter()
            .enumerate()
            .map(|(k, c)| (c.key.clone(), k as u8))
            .collect();
        let hbox = |b: [f64; 4]| -> Result<[f64; 4]> {
            let (a, c) = (v.heart([b[0], b[1]])?, v.heart([b[2], b[3]])?);
            Ok([a[0], c[0], a[1], c[1]])
        };
        let rect = |path: &[&str]| -> Result<[f64; 4]> {
            let r = v.f64s(path)?;
            Ok([r[0], r[2], r[1], r[3]])
        };
        let level_rect = |key: &str| -> Result<[f64; 4]> {
            let e = v
                .list(&["levels", "monastery"])?
                .iter()
                .find(|e| e.get("key").and_then(|k| k.as_str()) == Some(key))
                .ok_or_else(|| anyhow!("no monastery level area {key}"))?;
            let r: Vec<f64> = e
                .get("rect_m")
                .and_then(|r| r.as_array())
                .and_then(|r| r.iter().map(super::num).collect())
                .ok_or_else(|| anyhow!("{key}'s rect_m"))?;
            Ok([r[0], r[2], r[1], r[3]])
        };
        let orchard = inp.plan["places"]
            .as_array()
            .and_then(|ps| ps.iter().find(|p| p["id"] == "orchard"))
            .ok_or_else(|| anyhow!("the plan has no orchard"))?;
        let mut plots = Vec::new();
        for h in inp.plan["valley"]["heart"]["houses"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no heart's houses"))?
        {
            let l = points(
                &serde_json::Value::Array(vec![h["at"]["local_m"].clone()]),
                "a heart's house",
            )?[0];
            plots.push(Plot {
                c: v.heart(l)?,
                w: h["width_m"].as_f64().unwrap_or_default(),
                d: h["depth_m"].as_f64().unwrap_or_default(),
                yaw: h["yaw_deg"].as_f64().unwrap_or_default(),
            });
        }
        let precinct = vg
            .ways
            .iter()
            .enumerate()
            .filter(|(_, w)| w.id.starts_with("precinct_"))
            .map(|(k, _)| k)
            .collect();
        // The training ground inside the monastery's wall (2026-12-31): its rings in its own
        // frame, its two terraces; the worn earth is its Yard's. The heart keeps no Yard and no
        // rings (TB-200).
        let training_rings: Vec<P> = [[-28.0, 114.0], [0.0, 114.0], [28.0, 114.0]]
            .iter()
            .map(|&p| v.training(p))
            .collect::<Result<_>>()?;
        let worn = if v.params.contains_key("yard") {
            Some(Worn::new(v, &index, &training_rings)?)
        } else {
            None
        };
        let court = if v.params.contains_key("court_ways") {
            Some(CourtWays::new(v, &index, vg)?)
        } else {
            None
        };
        let fields = match super::fields::Fields::of(v)? {
            Some(f) => {
                let kind = |k: &str| -> Result<u8> {
                    index
                        .get(k)
                        .copied()
                        .ok_or_else(|| anyhow!("[fields]: the palette has no {k}"))
                };
                let mut plots = BTreeMap::new();
                for p in &f.plots {
                    for k in std::iter::once(&p.kind).chain(p.swathes.iter().map(|w| &w.kind)) {
                        plots.insert(k.clone(), kind(k)?);
                    }
                }
                let way = kind(&f.way_kind)?;
                Some((f, plots, way))
            }
            None => None,
        };
        Ok(ValleyKinds {
            index,
            training: [level_rect("training_yard")?, level_rect("training_rings")?],
            training_rings,
            green: hbox([-42.0, 150.0, 42.0, 246.0])?,
            market: hbox([50.0, 154.0, 92.0, 240.0])?,
            forest: super::forest::Forest::new(inp, v, vg)?,
            orchard: points(&orchard["outline"]["m"], "the orchard")?,
            terraces: vg.terraces.clone(),
            herb: rect(&["things", "monastery", "herb_garden", "rect_m"])?,
            church: level_rect("church")?,
            cloister: level_rect("cloister")?,
            plots,
            precinct,
            base: v.f64(&["terraces", "base_m"])?,
            step: v.f64(&["terraces", "step_m"])?,
            water,
            worn,
            court,
            fields,
        })
    }

    /// The kind of a field's cart way at a cell's middle, if one passes there.
    fn field_way(&self, p: P) -> Option<u8> {
        self.fields
            .as_ref()
            .filter(|(f, _, _)| f.on_way(p))
            .map(|(_, _, w)| *w)
    }

    fn key(&self, k: &str) -> u8 {
        self.index[k]
    }

    /// Whether a point lies on a camp's ground (`clearings.csv`, kind `camp`).
    pub fn in_camp(&self, x: f64, y: f64) -> bool {
        self.forest.in_camp(x, y)
    }

    /// The kind of cell `(i, j)` (its south-west node in the valley).
    pub fn of(&self, g: &Ground, vg: &ValleyGround, h: &Heights, i: usize, j: usize) -> u8 {
        let s = &g.sheet;
        let n = s.idx(i, j);
        let (x, y) = (s.x(i) + s.step / 2.0, s.y(j) + s.step / 2.0);
        let m = |k: usize| f64::from(h.q[k]) / 128.0;
        let (h00, h10, h01, h11) = (m(n), m(n + 1), m(n + s.w), m(n + s.w + 1));
        let z = h00;
        let t = g.tag[n];
        let a = ((h00 - h10).powi(2) + (h10 - h11).powi(2)).sqrt();
        let b = ((h01 - h11).powi(2) + (h00 - h01).powi(2)).sqrt();
        let steep = (a.max(b) / s.step).atan().to_degrees();
        let inb = |r: [f64; 4]| x >= r[0] && x <= r[1] && y >= r[2] && y <= r[3];
        if !vg.road_at[n].is_nan() && t == tag::ROAD {
            let k = usize::from(vg.road_of[n]) - 1;
            if self.precinct.contains(&k) {
                return self.key("bo_gravel");
            }
            return if f64::from(vg.road_at[n]) <= vg.ways[k].half {
                self.key("bo_road")
            } else {
                self.key("bo_verge")
            };
        }
        // A precinct way's cell whose node stands off its formation (at its bends), on open
        // ground (`[court_ways]`, TB-338).
        if t != tag::MONASTERY && self.court.as_ref().is_some_and(|c| c.on_line([x, y])) {
            return self.key("bo_gravel");
        }
        // The worn track to the cloister, on open ground and the pads' banks.
        if let Some(c) = self
            .court
            .as_ref()
            .filter(|c| t != tag::MONASTERY && c.on_track([x, y]))
        {
            return c.worn;
        }
        // The fields' cart ways on open ground (`[fields]`, TB-288).
        if t != tag::MONASTERY
            && let Some(k) = self.field_way([x, y])
        {
            return k;
        }
        let wl = self.water[n];
        if !wl.is_nan() && f64::from(wl) > z {
            return self.key("bo_riverbed");
        }
        if [
            tag::STREAM,
            tag::RACE,
            tag::POND,
            tag::FISHPOND,
            tag::HEAD,
            tag::W8_STREAM,
        ]
        .contains(&t)
        {
            return self.key("bo_earthbank");
        }
        if z > SNOW_M {
            return self.key("bo_snow");
        }
        if t == tag::QUARRY || t == tag::CUTTING {
            return self.key("bo_quarry");
        }
        if t == tag::HEAP || t == tag::HOLLOW || t == tag::POOL {
            return self.key("bo_scree");
        }
        if steep > ROCK_DEG || t == tag::SHELF || t == tag::CLIFF || t == tag::RIDGE {
            return self.key("bo_rock");
        }
        // The packed earth (the Yard, the rings' ground, the smith's plot, the banks), worn by
        // use where `[yard]` says.
        let earth = || {
            self.worn
                .as_ref()
                .and_then(|w| w.of([x, y]))
                .unwrap_or_else(|| self.key("bo_yard"))
        };
        if t == tag::HEART {
            if inb(self.market) {
                return self.key("bo_gravel");
            }
            if inb(self.green) {
                return self.key("bo_grass");
            }
            return earth();
        }
        if t == tag::MONASTERY {
            // The training ground's terraces (2026-12-31): the rings' sand and the Yard's
            // packed earth, as they were in the heart.
            if self.training_rings.iter().any(|c| dist([x, y], *c) <= 9.0) {
                return self.key("bo_flats");
            }
            if self.training.iter().any(|r| inb(*r)) {
                return earth();
            }
            if inb(self.church) || inb(self.cloister) {
                return self.key("bo_paving");
            }
            // The ways across the outer court and its forecourt, as each is drawn elsewhere,
            // and the court's well's packed earth (`[court_ways]`, TB-338).
            if let Some(c) = &self.court {
                if !vg.road_at[n].is_nan() {
                    let k = usize::from(vg.road_of[n]) - 1;
                    if self.precinct.contains(&k) {
                        return self.key("bo_gravel");
                    }
                    return if f64::from(vg.road_at[n]) <= vg.ways[k].half {
                        self.key("bo_road")
                    } else {
                        self.key("bo_verge")
                    };
                }
                if c.on_line([x, y]) || c.in_passage([x, y]) {
                    return self.key("bo_gravel");
                }
                if c.at_well([x, y]) || c.on_track([x, y]) {
                    return c.worn;
                }
            }
            // A field's cart way down a pad's bank (the church's north side, TB-288).
            if let Some(k) = self.field_way([x, y]) {
                return k;
            }
            return self.key("bo_rough");
        }
        if t == tag::FARM {
            return self.key("bo_mud");
        }
        if t == tag::MILL {
            return self.key("bo_yard");
        }
        if inb(self.herb) {
            return self.key("bo_gravel");
        }
        if inb(GRAVES) {
            return self.key("bo_grass");
        }
        // The house's fields on natural ground (`[fields]`, TB-288): each plot its kind.
        if let Some((f, kinds, _)) = &self.fields
            && let Some(p) = f.plot_at([x, y])
        {
            return kinds[p.kind_at([x, y])];
        }
        if t == tag::TERRACE && in_poly(&self.terraces, x, y) {
            let k = ((g.natural[n] - self.base) / self.step).floor() as i64;
            return if k % 3 == 0 {
                self.key("bo_soil")
            } else {
                self.key("bo_field")
            };
        }
        if in_poly(&self.orchard, x, y) {
            return self.key("bo_garden");
        }
        if self.forest.in_camp(x, y) {
            return self.key("bo_clearing");
        }
        // The forest's floor under its stands; an opening in it (the clumps' weight under
        // `grass_below`) has the open land's kind (since TB-208).
        if self.forest.site(x, y, (h00 + h10 + h01 + h11) / 4.0) == super::forest::Site::Forest
            && self.forest.clump(x, y) >= self.forest.grass_below
        {
            return self.key("bo_forest");
        }
        if self.plots.iter().any(|p| {
            let a = p.yaw.to_radians();
            let (dx, dy) = (x - p.c[0], y - p.c[1]);
            (dx * a.cos() + dy * a.sin()).abs() <= p.w / 2.0
                && (-dx * a.sin() + dy * a.cos()).abs() <= p.d / 2.0
        }) {
            return self.key("bo_garden");
        }
        if z > ROUGH_OVER_M {
            self.key("bo_rough")
        } else {
            self.key("bo_grass")
        }
    }
}
