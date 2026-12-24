//! The ground's kinds (study W5 section 3): one a cell, decided at the cell's middle, the
//! first that matches winning, as the reference draws them (`reference/render.mjs`,
//! `kindAt`): the river's bed and banks, the City's paving, markets, lanes, greens, gardens
//! and yards, Quarry Hills' roads, verges, quarries, scree, rock, snow, pine floor and hills,
//! and the bare land's one colour a zone.

use std::collections::BTreeMap;

use anyhow::{Result, anyhow};

use super::geom::{Indexed, P, SegIndex, bounds, in_poly};
use super::ground::{Ground, shaped};
use super::heights::Heights;
use super::inputs::Inputs;

/// An outline with its bounds, for quick refusals.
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

/// What the kinds are decided from.
pub struct Kinds {
    /// Each palette key's index.
    index: BTreeMap<String, u8>,
    main: SegIndex,
    ring: SegIndex,
    lanes: SegIndex,
    river: SegIndex,
    roads: SegIndex,
    outlines: BTreeMap<&'static str, Outline>,
    /// The bare land's colour of each zone of the plan, by index.
    zone_kind: Vec<Option<u8>>,
    pad: [f64; 4],
    /// The gate piece's passage on the line (paving).
    passage: [f64; 3],
}

/// Above this a cell is snow (m); steeper than this (degrees) rock.
const SNOW_M: f64 = 850.0;
const ROCK_DEG: f64 = 40.0;

impl Kinds {
    pub fn new(inp: &Inputs, g: &Ground) -> Result<Kinds> {
        let index: BTreeMap<String, u8> = inp
            .palette
            .iter()
            .enumerate()
            .map(|(k, c)| (c.key.clone(), k as u8))
            .collect();
        let mk = |ids: &[String], reach: f64| -> Result<SegIndex> {
            Ok(SegIndex::new(
                ids.iter()
                    .map(|id| Ok(Indexed::new(inp.pts(id)?, reach)))
                    .collect::<Result<Vec<_>>>()?,
            ))
        };
        let main_ids: Vec<String> = ["street.north", "street.south", "street.east", "street.west"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let lane_ids: Vec<String> = inp.plan["routes"]["lanes"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no lanes"))?
            .iter()
            .filter_map(|l| l["id"].as_str())
            .filter(|id| *id != "lane.ring")
            .map(str::to_string)
            .collect();
        let half = inp.f64(&["city", "streets", "main_width_m"])? / 2.0;
        let ring_half = inp.f64(&["city", "streets", "ring_width_m"])? / 2.0;
        let lane_half = inp.f64(&["city", "streets", "lane_width_m"])? / 2.0;
        let quay = g.river.half + g.river.quay;
        let mut outlines = BTreeMap::new();
        for id in [
            "city.square",
            "city.market",
            "city.fish",
            "city.castle",
            "city.green",
            "city.gardens",
            "city.hill",
            "wood.01",
            "wood.02",
            "wood.03",
            "quarry.0",
            "quarry.1",
            "quarry.2",
        ] {
            outlines.insert(id, Outline::new(inp.pts(id)?));
        }
        let by_zone = [
            ("hm", "bo_moor"),
            ("of", "bo_forest"),
            ("mv", "bo_grass"),
            ("lc", "bo_grass"),
            ("rm", "bo_field"),
            ("sm", "bo_marsh"),
            ("sc", "bo_downs"),
        ];
        let zone_kind = inp
            .zone_order
            .iter()
            .map(|(id, _)| {
                by_zone
                    .iter()
                    .find(|(z, _)| z == id)
                    .and_then(|(_, k)| index.get(*k).copied())
            })
            .collect();
        let pad_x = inp.f64s(&["city", "levels_m", "north_gate_pad", "x_m"])?;
        let pad_y = inp.f64s(&["city", "levels_m", "north_gate_pad", "y_m"])?;
        Ok(Kinds {
            main: mk(&main_ids, half)?,
            ring: mk(&["lane.ring".to_string()], ring_half)?,
            lanes: mk(&lane_ids, lane_half)?,
            river: SegIndex::new(vec![Indexed::new(g.river.pts.clone(), quay)]),
            roads: SegIndex::new(
                g.roads
                    .iter()
                    .map(|r| Indexed::new(r.pts.clone(), r.formation))
                    .collect(),
            ),
            outlines,
            zone_kind,
            pad: [pad_x[0], pad_x[1], pad_y[0], pad_y[1]],
            // The gate piece's floor on the wall's line: 32 m either side, 1,472 to 1,504 m.
            passage: [32.0, 1472.0, 1504.0],
            index,
        })
    }

    fn key(&self, key: &str) -> u8 {
        self.index[key]
    }

    fn inside(&self, id: &str, x: f64, y: f64) -> bool {
        self.outlines[id].holds(x, y)
    }

    /// The kind of cell `(i, j)` of the sheet (its south-west node).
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
        let river = self.river.one(x, y);
        let dr = river.map_or(f64::INFINITY, |r| r.d);
        if let Some(r) = river.filter(|r| r.d <= g.river.half) {
            // Under the water: the bed; above it, the bank.
            return if z < g.river.level(&r) {
                self.key("bo_riverbed")
            } else {
                self.key("bo_bank")
            };
        }
        let zone = g.zone[n];
        let on_pad = x >= self.pad[0] && x <= self.pad[1] && y >= self.pad[2] && y <= self.pad[3];
        if zone == g.city {
            let [px, py0, py1] = self.passage;
            if x.abs() <= px && y >= py0 && y <= py1 {
                return self.key("bo_paving");
            }
            if !self.main.query(x, y).is_empty()
                || self.inside("city.square", x, y)
                || on_pad
                || dr <= g.river.half + g.river.quay
            {
                return self.key("bo_paving");
            }
            if self.inside("city.market", x, y) || self.inside("city.fish", x, y) {
                return self.key("bo_market");
            }
            if self.inside("city.castle", x, y) {
                return self.key("bo_paving");
            }
            let green = self.inside("city.green", x, y);
            let gardens = self.inside("city.gardens", x, y);
            if !green
                && !gardens
                && (!self.ring.query(x, y).is_empty() || !self.lanes.query(x, y).is_empty())
            {
                return self.key("bo_lane");
            }
            if green {
                return self.key("bo_grass");
            }
            if gardens {
                return self.key("bo_garden");
            }
            if self.inside("city.hill", x, y) {
                return self.key("bo_grass");
            }
            return self.key("bo_yard");
        }
        if zone == g.qh {
            if on_pad {
                return self.key("bo_road");
            }
            if let Some(q) = self.roads.query(x, y).first() {
                return if q.d <= g.roads[q.line].half {
                    self.key("bo_road")
                } else {
                    self.key("bo_verge")
                };
            }
            let tag = g.tag[n];
            if tag == shaped::PIT
                || self.inside("quarry.0", x, y)
                || self.inside("quarry.1", x, y)
                || self.inside("quarry.2", x, y)
            {
                return self.key("bo_quarry");
            }
            if tag == shaped::HEAP {
                return self.key("bo_scree");
            }
            if tag == shaped::NOTCH {
                return self.key("bo_rock");
            }
            if z > SNOW_M {
                return self.key("bo_snow");
            }
            if steep > ROCK_DEG {
                return self.key("bo_rock");
            }
            if ["wood.01", "wood.02", "wood.03"]
                .iter()
                .any(|w| self.inside(w, x, y))
            {
                return self.key("bo_pinefloor");
            }
            return self.key("bo_hills");
        }
        if z > SNOW_M {
            return self.key("bo_snow");
        }
        if steep > ROCK_DEG {
            return self.key("bo_rock");
        }
        if zone >= 0
            && let Some(k) = self.zone_kind[zone as usize]
        {
            return k;
        }
        if z < 0.0 {
            self.key("bo_flats")
        } else {
            self.key("bo_rock")
        }
    }
}
