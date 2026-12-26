//! The valley's ground kinds (study W10 section 3, its reference's `kinds10.mjs`): one a cell
//! whose south-west node lies in the valley, decided at the cell's middle by that node's tag,
//! the first that matches winning: the ways (the precinct's gravel), under water, the banks,
//! snow, the quarry and the cutting, scree, rock, the heart's level ground, the monastery's,
//! the farms' and the mill's yards, the herb garden and the graveyard, the terraces, the
//! orchard, the woods and the camps' clearings, the cottages' plots, the open land.

use std::collections::BTreeMap;

use anyhow::{Result, anyhow};

use super::super::geom::{P, dist, in_poly};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::{Inputs, points};
use super::Valley;
use super::ground::{ValleyGround, tag};

/// The graveyard's ground (W10 5.9: three rows of eight stones from (3,226, 3,552), 6 by 4 m
/// apart) with a few metres round it, as the reference draws it: west, east, south, north.
const GRAVES: [f64; 4] = [3220.0, 3274.0, 3548.0, 3566.0];
/// The camps' clearings (`[scatter] woods` keep_out): centre and radius, metres.
const CLEARINGS: [[f64; 3]; 2] = [[3960.0, 2520.0, 18.0], [1950.0, 2062.0, 24.0]];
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
    yard: [f64; 4],
    rings: Vec<P>,
    green: [f64; 4],
    market: [f64; 4],
    woods: Vec<Vec<P>>,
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
        Ok(ValleyKinds {
            index,
            yard: hbox([-56.0, -3.0, 56.0, 87.0])?,
            rings: [[-28.0, 114.0], [0.0, 114.0], [28.0, 114.0]]
                .iter()
                .map(|&p| v.heart(p))
                .collect::<Result<_>>()?,
            green: hbox([-42.0, 150.0, 42.0, 246.0])?,
            market: hbox([50.0, 154.0, 92.0, 240.0])?,
            woods: ["wood.04", "wood.05", "wood.06", "wood.07", "wood.08"]
                .iter()
                .map(|w| inp.pts(w))
                .collect::<Result<_>>()?,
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
        })
    }

    fn key(&self, k: &str) -> u8 {
        self.index[k]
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
        if t == tag::HEART {
            if self.rings.iter().any(|c| dist([x, y], *c) <= 9.0) {
                return self.key("bo_flats");
            }
            if inb(self.yard) {
                return self.key("bo_yard");
            }
            if inb(self.market) {
                return self.key("bo_gravel");
            }
            if inb(self.green) {
                return self.key("bo_grass");
            }
            return self.key("bo_yard");
        }
        if t == tag::MONASTERY {
            if inb(self.church) || inb(self.cloister) {
                return self.key("bo_paving");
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
        if self.woods.iter().any(|w| in_poly(w, x, y)) {
            return if CLEARINGS.iter().any(|c| dist([x, y], [c[0], c[1]]) < c[2]) {
                self.key("bo_clearing")
            } else {
                self.key("bo_forest")
            };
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
