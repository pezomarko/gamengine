//! The six zones' kinds (W8 section 3): one a cell, decided at its middle from its south-west
//! node, the first that matches winning, as the reference draws them (`render8.mjs`
//! `kindAt`): roads and verges, the lake path, the pads, the quay, the cuts, the water's beds,
//! the channels' banks, snow, chalk and rock, the beaches and the cove, the reeds, the hearths,
//! then each zone's ground by its drawn moor, woods, fields, marsh and flats. The cells of the
//! six zones and those outside every zone take them; Quarry Hills', the City's and the
//! valley's keep their own.

use std::collections::BTreeMap;

use anyhow::{Result, anyhow};

use super::super::geom::{Indexed, P, SegIndex, arcs, bounds, in_poly};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::{Inputs, points};
use super::Six;
use super::ground::{lake_path, tag};
use super::water::{Levels, body};

/// Above this a cell is snow (m); steeper than this (degrees) rock or chalk.
const SNOW_M: f64 = 850.0;
const ROCK_DEG: f64 = 40.0;
/// A beach by the coast: within 40 m of it, in a zone, under 3 m.
const COAST_M: f64 = 40.0;
const BEACH_UNDER_M: f64 = 3.0;
/// A reed bed: a shore's cell within 60 m of a drawn reed mark.
const REEDS_M: f64 = 60.0;
/// Chalk: a steep face within 300 m of the cliffs' line (the cliffs and the cove; the look's
/// review of 2026-12-26: the east mountains' foot in Sea Cliffs is rock, not chalk).
const CHALK_M: f64 = 300.0;
/// The wooded rise's belt: within 30 m of `border.lc_sc`.
const RISE_M: f64 = 30.0;

struct Outline {
    poly: Vec<P>,
    b: [f64; 4],
}

impl Outline {
    fn new(poly: Vec<P>) -> Outline {
        let b = bounds(&poly);
        Outline { poly, b }
    }

    fn holds(&self, x: f64, y: f64) -> bool {
        x >= self.b[0]
            && x <= self.b[1]
            && y >= self.b[2]
            && y <= self.b[3]
            && in_poly(&self.poly, x, y)
    }
}

pub struct SixKinds {
    index: BTreeMap<String, u8>,
    zones: [i8; 6],
    outlines: BTreeMap<&'static str, Outline>,
    fields: Vec<Outline>,
    flats_top: Vec<P>,
    coast: SegIndex,
    reeds: Vec<P>,
    rise: SegIndex,
    cliffs: SegIndex,
    path: SegIndex,
    clearing: ([f64; 2], [f64; 2]),
    hearths: Vec<(P, f64)>,
    water: Levels,
    /// The grounds a road's shoulders wear the verge on (`[verge] on`); on any other they
    /// wear that ground.
    verge_on: Vec<String>,
    /// The lake's and the tarn's strand (`[water] strand`): their outlines within its
    /// width, their levels, and its kind.
    strand: Vec<(SegIndex, Vec<P>, f64)>,
    strand_over: f64,
    strand_kind: String,
    /// Lake Country's and Salt Marsh's open land (`[open_land]`; bo_grass when not named).
    open_lc: &'static str,
    open_sm: &'static str,
}

impl SixKinds {
    pub fn new(inp: &Inputs, six: &Six, g: &Ground, water: Levels) -> Result<SixKinds> {
        let index: BTreeMap<String, u8> = inp
            .palette
            .iter()
            .enumerate()
            .map(|(k, c)| (c.key.clone(), k as u8))
            .collect();
        let mut zones = [0i8; 6];
        for (k, (id, _)) in super::ZONES.iter().enumerate() {
            zones[k] = inp.zone_index(id)? as i8;
        }
        let mut outlines = BTreeMap::new();
        for id in [
            "moor", "marsh", "wood.00", "wood.09", "wood.10", "wood.11", "wood.12",
        ] {
            outlines.insert(id, Outline::new(inp.pts(id)?));
        }
        let mut fields = Vec::new();
        for b in inp.plan["land"]["fields"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no fields"))?
        {
            for f in b["fields"]
                .as_array()
                .ok_or_else(|| anyhow!("a field block has no fields"))?
            {
                fields.push(Outline::new(points(f, "a field")?));
            }
        }
        let flats_top = points(
            &inp.plan["land"]["tidal_flats"]["top_edge"]["m"],
            "the flats",
        )?;
        let reeds = inp.symbols["reeds.lake"]["rows"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no reeds.lake"))?
            .iter()
            .map(|r| {
                match (
                    r.get(0).and_then(|v| v.as_f64()),
                    r.get(1).and_then(|v| v.as_f64()),
                ) {
                    (Some(x), Some(y)) => Ok([x, y]),
                    _ => Err(anyhow!("a reed mark is not a point")),
                }
            })
            .collect::<Result<Vec<P>>>()?;
        let hearths = six
            .list(&["clearing", "hearths"])?
            .iter()
            .map(|h| {
                let at = h.get("at_m").and_then(super::super::valley::pt);
                let r = h.get("radius_m").and_then(super::super::valley::num);
                at.zip(r)
                    .ok_or_else(|| anyhow!("a hearth is not a place and a radius"))
            })
            .collect::<Result<Vec<_>>>()?;
        let _ = g;
        Ok(SixKinds {
            zones,
            outlines,
            fields,
            flats_top,
            coast: SegIndex::new(vec![Indexed::new(inp.pts("coast")?, COAST_M)]),
            reeds,
            rise: SegIndex::new(vec![Indexed::new(inp.pts("border.lc_sc")?, RISE_M)]),
            cliffs: SegIndex::new(vec![Indexed::new(
                inp.pts(six.str(&["cliffs", "line"])?)?,
                CHALK_M,
            )]),
            path: {
                let p = lake_path(six)?;
                let half = six.f64(&["roads", "path", "width_m"])? / 2.0;
                let s = arcs(&p);
                SegIndex::new(vec![Indexed {
                    pts: p,
                    s,
                    reach: half,
                }])
            },
            clearing: (
                six.pt(&["clearing", "centre_m"])?,
                six.pt(&["clearing", "semi_axes_m"])?,
            ),
            hearths,
            water,
            verge_on: six
                .list(&["verge", "on"])?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| anyhow!("[verge] on names a kind that is not a string"))
                })
                .collect::<Result<Vec<_>>>()?,
            strand: ["lake", "tarn"]
                .iter()
                .map(|key| -> Result<(SegIndex, Vec<P>, f64)> {
                    let pl = inp.pts(six.str(&["water", key, "line"])?)?;
                    let mut ring = pl.clone();
                    ring.push(pl[0]);
                    Ok((
                        SegIndex::new(vec![Indexed::new(
                            ring,
                            six.f64(&["water", "strand", "width_m"])?,
                        )]),
                        pl,
                        six.f64(&["water", key, "level_m"])?,
                    ))
                })
                .collect::<Result<Vec<_>>>()?,
            strand_over: six.f64(&["water", "strand", "over_level_m"])?,
            strand_kind: six.str(&["water", "strand", "kind"])?.to_string(),
            open_lc: open_land(six, "lake_country")?,
            open_sm: open_land(six, "salt_marsh")?,
            index,
        })
    }

    fn key(&self, k: &str) -> u8 {
        self.index[k]
    }

    fn inside(&self, id: &str, x: f64, y: f64) -> bool {
        self.outlines[id].holds(x, y)
    }

    fn flats_y(&self, x: f64) -> f64 {
        let f = &self.flats_top;
        if x <= f[0][0] {
            return f[0][1];
        }
        for k in 1..f.len() {
            if f[k][0] >= x {
                return f[k - 1][1]
                    + (x - f[k - 1][0]) / (f[k][0] - f[k - 1][0]) * (f[k][1] - f[k - 1][1]);
            }
        }
        f[f.len() - 1][1]
    }

    /// Whether the six zones' kinds decide a cell whose south-west node lies in `zone`.
    pub fn decides(&self, zone: i8) -> bool {
        zone < 0 || self.zones.contains(&zone)
    }

    /// The kind of cell `(i, j)` (its south-west node).
    pub fn of(&self, g: &Ground, h: &Heights, i: usize, j: usize) -> u8 {
        let s = &g.sheet;
        let n = s.idx(i, j);
        let (x, y) = (s.x(i) + s.step / 2.0, s.y(j) + s.step / 2.0);
        let m = |k: usize| f64::from(h.q[k]) / 128.0;
        let (h00, h10, h01, h11) = (m(n), m(n + 1), m(n + s.w), m(n + s.w + 1));
        let z = h00;
        let a = ((h00 - h10).powi(2) + (h10 - h11).powi(2)).sqrt();
        let b = ((h01 - h11).powi(2) + (h00 - h01).powi(2)).sqrt();
        let steep = (a.max(b) / s.step).atan().to_degrees();
        let zone = g.zone[n];
        let t = g.tag[n];
        if t == tag::ROAD
            && let Some(&d) = g.road_at.get(n).filter(|d| !d.is_nan())
            && let Some(rs) = &g.six_roads
        {
            let rd = &rs.roads[usize::from(g.road_of[n]) - 1];
            if f64::from(d) <= rd.half {
                return self.key("bo_road");
            }
            let own = self.ground(zone, x, y, z);
            return self.key(if self.verge_on.iter().any(|k| k == own) {
                "bo_verge"
            } else {
                own
            });
        }
        if !self.path.query(x, y).is_empty() {
            return self.key("bo_road");
        }
        match t {
            tag::GATE_PAD => return self.key("bo_road"),
            tag::LEVEL => return self.key("bo_yard"),
            tag::QUAY => return self.key(if z > 2.0 { "bo_paving" } else { "bo_flats" }),
            tag::PEAT => return self.key("bo_peat"),
            tag::BECK => return self.key("bo_beckbed"),
            tag::DITCH => return self.key("bo_mud"),
            tag::BANK => return self.key("bo_grass"),
            tag::MOUND => return self.key("bo_charcoal"),
            _ => {}
        }
        let wl = self.water.level[n];
        if !wl.is_nan() && f64::from(wl) > g.z[n] {
            return self.key(if self.water.body[n] == body::SEA {
                "bo_flats"
            } else {
                "bo_riverbed"
            });
        }
        if [tag::RIVER, tag::STREAM, tag::BROOK, tag::PAN].contains(&t) {
            return self.key("bo_earthbank");
        }
        if z > SNOW_M {
            return self.key("bo_snow");
        }
        if steep > ROCK_DEG {
            let chalk = !self.cliffs.query(x, y).is_empty();
            return self.key(if chalk { "bo_chalk" } else { "bo_rock" });
        }
        if t == tag::COVE
            || t == tag::SHORE
            || (zone >= 0 && z < BEACH_UNDER_M && !self.coast.query(x, y).is_empty())
        {
            return self.key("bo_flats");
        }
        if let Some(k) = self.strand_at(x, y, z) {
            return k;
        }
        if (t == tag::LAKE_SHORE || t == tag::TARN_SHORE)
            && self
                .reeds
                .iter()
                .any(|r| (r[0] - x).hypot(r[1] - y) < REEDS_M)
        {
            return self.key("bo_reeds");
        }

        if self
            .hearths
            .iter()
            .any(|(at, r)| (x - at[0]).hypot(y - at[1]) < *r)
        {
            return self.key("bo_charcoal");
        }
        self.key(self.ground(zone, x, y, z))
    }

    /// The lake's or the tarn's strand at a place outside its outline: within the strand's
    /// width of the outline and under its height over the water.
    fn strand_at(&self, x: f64, y: f64, z: f64) -> Option<u8> {
        self.strand
            .iter()
            .any(|(idx, pl, level)| {
                z < level + self.strand_over && !idx.query(x, y).is_empty() && !in_poly(pl, x, y)
            })
            .then(|| self.key(&self.strand_kind))
    }

    /// Each zone's own ground at a place: its drawn moor, woods, fields, marsh and flats, and
    /// its open land.
    fn ground(&self, zone: i8, x: f64, y: f64, z: f64) -> &'static str {
        let [hm, of, lc, sm, rm, sc] = self.zones;
        let field = || self.fields.iter().any(|f| f.holds(x, y));
        let rise = || !self.rise.query(x, y).is_empty();
        if zone == hm {
            if self.inside("moor", x, y) {
                "bo_moor"
            } else if self.inside("wood.00", x, y) {
                "bo_forest"
            } else {
                "bo_rough"
            }
        } else if zone == of {
            if self.inside("wood.00", x, y) {
                let (c, a) = self.clearing;
                if ((x - c[0]) / a[0]).powi(2) + ((y - c[1]) / a[1]).powi(2) <= 1.0 {
                    "bo_clearing"
                } else {
                    "bo_forest"
                }
            } else {
                "bo_grass"
            }
        } else if zone == lc {
            if field() {
                "bo_field"
            } else if self.inside("wood.09", x, y) || self.inside("wood.10", x, y) || rise() {
                "bo_forest"
            } else {
                self.open_lc
            }
        } else if zone == sm {
            if self.inside("marsh", x, y) {
                "bo_marsh"
            } else if y < self.flats_y(x) {
                "bo_flats"
            } else if self.inside("wood.00", x, y) {
                "bo_forest"
            } else {
                self.open_sm
            }
        } else if zone == rm {
            if field() {
                "bo_field"
            } else if self.inside("wood.11", x, y) {
                "bo_forest"
            } else {
                "bo_grass"
            }
        } else if zone == sc {
            if self.inside("wood.12", x, y) || rise() {
                "bo_forest"
            } else {
                "bo_downs"
            }
        } else if z < 0.0 {
            "bo_flats"
        } else {
            "bo_rock"
        }
    }
}

/// A zone's open land as `[open_land]` names it, or the meadow (`bo_grass`). The kinds are the
/// palette's own keys, so a key read from the table is matched to one of them.
fn open_land(six: &Six, zone: &str) -> Result<&'static str> {
    const KINDS: [&str; 3] = ["bo_grass", "bo_lakegrass", "bo_saltgrass"];
    let Some(k) = six.params.get("open_land").and_then(|t| t.get(zone)) else {
        return Ok("bo_grass");
    };
    let k = k
        .as_str()
        .ok_or_else(|| anyhow!("[open_land] {zone} is not a kind"))?;
    KINDS
        .iter()
        .find(|c| **c == k)
        .copied()
        .ok_or_else(|| anyhow!("[open_land] {zone}: {k} is not one of {KINDS:?}"))
}
