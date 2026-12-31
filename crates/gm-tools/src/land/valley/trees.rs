//! The valley's woods and growth (study W10 7, with W13's real models, its edge bushes and
//! its understorey: the reference's `trees13.mjs`): every tree by its rule's draw (W5's), a
//! second draw at the same cell picking its model by the shares and its scale in the model's
//! range; each placed at twice the rule's scale (the models are stored at half size; bushes
//! and ferns at their own), its origin at the lowest ground under its trunk, its trunk's box
//! (`[trees] models`, at rule scale 1) times its scale and turned by its yaw a solid of the
//! land, unseen; a bush's a clip box, a flowering bush's and a fern's none.

use anyhow::{Result, anyhow};
use gm_land::file::Instance;

use super::super::geom::{Indexed, P, SegIndex, dist, in_poly};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::{Inputs, points};
use super::super::surface::{Surface, draw};
use super::Valley;
use super::forest::{Forest, Raster, Site};
use super::ground::{ValleyGround, tag};
use super::lines::bbox;
use super::things::Footprint;

/// A model of `[trees] models`: its trunk box at rule scale 1 (placed units about the origin
/// before the yaw: x0, x1, y0, y1, top), whether its box stops bolts too (shadowed) or only
/// bodies (clip), whether it is placed at its own size.
#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Model {
    pub key: String,
    pub trunk: Option<[f64; 5]>,
    pub clip: bool,
    pub own_size: bool,
    pub height_m: f64,
    pub crown_m: f64,
}

/// A tree as its rule placed it: the rule's name, its model's index in `models`, where
/// (metres), its rule scale, its yaw (degrees).
#[derive(Clone, Debug)]
pub struct Tree {
    pub rule: String,
    pub model: usize,
    pub at: P,
    pub scale: f64,
    pub yaw: f64,
}

/// The valley's trees and what they are made of, and what the forest's rule measured, in
/// words for the build's notes.
pub struct Trees {
    pub models: Vec<Model>,
    pub trees: Vec<Tree>,
    pub said: Vec<String>,
}

/// The forest's bushes that stop a body, inside the wood (docs/WORLD.md 16, "the forest's
/// count", board card TB-204: six a hectare): one a cell of 25 m, kept by a chance of 0.375.
/// Since 2026-12-31 (TB-207, forest by default); it was the understorey of the five woods, a
/// clump of five every 17.7 m (150 a hectare), whose flowering bushes, ferns and young trees
/// stopped nobody but the young trees.
pub const UNDER_CELL_M: f64 = 25.0;
pub const UNDER_CHANCE: f64 = 0.375;

/// A list of models with shares and scale ranges (`[trees] woods.models` and the like).
fn mix(v: &Valley, path: &[&str], models: &[Model]) -> Result<Vec<(usize, f64, f64, f64)>> {
    v.list(path)?
        .iter()
        .map(|e| {
            let a = e
                .as_array()
                .ok_or_else(|| anyhow!("{}: a model's row", path.join(".")))?;
            let key = a.first().and_then(|k| k.as_str()).unwrap_or_default();
            let m = models
                .iter()
                .position(|m| m.key == key)
                .ok_or_else(|| anyhow!("{}: no model {key}", path.join(".")))?;
            let n = |k: usize| a.get(k).and_then(super::num).unwrap_or_default();
            Ok((m, n(1), n(2), n(3)))
        })
        .collect()
}

/// The model and scale of a cell's tree by the second draw (`pick`).
fn pick(list: &[(usize, f64, f64, f64)], seed: u64, i: i64, j: i64) -> (usize, f64) {
    let [m0, m1, _, _] = draw(seed + 1, i, j);
    let mut acc = 0.0;
    let last = list[list.len() - 1];
    for &(k, share, lo, hi) in list {
        acc += share;
        if m0 < acc || (share == last.1 && k == last.0) {
            return (k, lo + (hi - lo) * m1);
        }
    }
    (last.0, last.2 + (last.3 - last.2) * m1)
}

/// Every cell of a `cell` grid over an outline's bounds.
fn grid(poly: &[P], cell: f64, mut f: impl FnMut(i64, i64)) {
    let b = bbox(poly);
    for i in (b[0] / cell).floor() as i64..=(b[1] / cell).floor() as i64 {
        for j in (b[2] / cell).floor() as i64..=(b[3] / cell).floor() as i64 {
            f(i, j);
        }
    }
}

/// What a tree keeps clear of (W10 7.1, `[scatter] keep`): the valley; natural ground, the
/// terraces' banks and the hollow fill (the single trees and the garden's also the heart's
/// and the monastery's level ground); 8 m off every solid of the table and every piece's
/// bounds (4 m for the orchard's, the stream's, the bushes and the understorey); off water;
/// 6 m off a way's formation; the camps' grounds (`clearings.csv`, since TB-207: 45 m round
/// the two woods' camps, where 18 and 24 m were kept); no cell steeper than 35 degrees.
struct Keep<'a> {
    g: &'a Ground,
    h: &'a Heights,
    vg: &'a ValleyGround,
    mask8: Vec<bool>,
    mask4: Vec<bool>,
    water: &'a [f32],
    ways: SegIndex,
    forest: &'a Forest,
}

impl Keep<'_> {
    fn cell(&self, x: f64, y: f64) -> (i64, i64) {
        let s = &self.g.sheet;
        (
            ((x - s.x0) / s.step).floor() as i64,
            ((y - s.y0) / s.step).floor() as i64,
        )
    }

    fn steep(&self, x: f64, y: f64) -> f64 {
        let s = &self.g.sheet;
        let (i, j) = self.cell(x, y);
        let n = s.idx(i as usize, j as usize);
        let q = |k: usize| f64::from(self.h.q[k]) / 128.0;
        let (h00, h10, h01, h11) = (q(n), q(n + 1), q(n + s.w), q(n + s.w + 1));
        let a = ((h00 - h10).powi(2) + (h10 - h11).powi(2)).sqrt();
        let b = ((h01 - h11).powi(2) + (h00 - h01).powi(2)).sqrt();
        (a.max(b) / s.step).atan().to_degrees()
    }

    fn ok(&self, x: f64, y: f64, near8: bool, on_level: bool) -> bool {
        let s = &self.g.sheet;
        let (i, j) = self.cell(x, y);
        if i < 1 || j < 1 || i >= s.w as i64 - 2 || j >= s.h as i64 - 2 {
            return false;
        }
        let (iu, ju) = (i as usize, j as usize);
        let n = s.idx(iu, ju);
        if self.g.zone[n] != self.vg.mv {
            return false;
        }
        let t = self.g.tag[n];
        let natural = [0, tag::FILL, tag::TERRACE, tag::RELIEF].contains(&t);
        if !natural && !(on_level && (t == tag::HEART || t == tag::MONASTERY)) {
            return false;
        }
        let c = ju * (s.w - 1) + iu;
        if (if near8 { &self.mask8 } else { &self.mask4 })[c] {
            return false;
        }
        for (a, b) in [(0i64, 0i64), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
            let m = s.idx((i + a) as usize, (j + b) as usize);
            let wl = self.water[m];
            if !wl.is_nan() && f64::from(wl) > f64::from(self.h.q[m]) / 128.0 - 4.0 {
                return false;
            }
        }
        for r in self.ways.query(x, y) {
            if r.d <= self.vg.ways[r.line].a + 6.0 {
                return false;
            }
        }
        if self.forest.in_camp(x, y) {
            return false;
        }
        self.steep(x, y) <= 35.0
    }
}

/// Mark the cells within `grow` metres of a turned box (sampled every 2 m, as the reference).
pub fn mark(sheet: &super::super::ground::Sheet, fp: &Footprint, grow: f64, m: &mut [bool]) {
    let (hl, hw) = (fp.hl + grow, fp.hw + grow);
    let rad = hl.hypot(hw);
    let mut y = fp.c[1] - rad;
    while y <= fp.c[1] + rad {
        let mut x = fp.c[0] - rad;
        while x <= fp.c[0] + rad {
            let u = (x - fp.c[0]) * fp.cos + (y - fp.c[1]) * fp.sin;
            let v = -(x - fp.c[0]) * fp.sin + (y - fp.c[1]) * fp.cos;
            if u.abs() <= hl && v.abs() <= hw {
                let i = ((x - sheet.x0) / sheet.step).floor();
                let j = ((y - sheet.y0) / sheet.step).floor();
                if i >= 0.0 && j >= 0.0 && i < (sheet.w - 1) as f64 && j < (sheet.h - 1) as f64 {
                    m[j as usize * (sheet.w - 1) + i as usize] = true;
                }
            }
            x += 2.0;
        }
        y += 2.0;
    }
}

/// The valley's models (`[trees] models`), in their table's order.
pub fn models(v: &Valley) -> Result<Vec<Model>> {
    v.list(&["trees", "models"])?
        .iter()
        .map(|e| {
            let key = e
                .get("key")
                .and_then(|k| k.as_str())
                .ok_or_else(|| anyhow!("a tree model without its key"))?
                .to_string();
            let trunk = e.get("trunk_u").and_then(|t| t.as_array()).map(|t| {
                let n = |k: usize| t.get(k).and_then(super::num).unwrap_or_default();
                [n(0), n(1), n(2), n(3), n(4)]
            });
            let solid = e
                .get("solid")
                .and_then(|s| s.as_str())
                .unwrap_or("shadowed");
            Ok(Model {
                trunk: if solid == "none" { None } else { trunk },
                clip: solid == "clip",
                own_size: e.get("own_size").and_then(|o| o.as_bool()).unwrap_or(false),
                height_m: e.get("height_m").and_then(super::num).unwrap_or_default(),
                crown_m: e.get("crown_m").and_then(super::num).unwrap_or_default(),
                key,
            })
        })
        .collect()
}

/// The trees of the valley by rule.
#[allow(clippy::too_many_arguments)]
pub fn trees(
    inp: &Inputs,
    v: &Valley,
    g: &Ground,
    h: &Heights,
    vg: &ValleyGround,
    water: &[f32],
    footprints: &[Footprint],
    pieces: &[super::PieceAt],
    understorey: (f64, f64),
) -> Result<Trees> {
    let models = models(v)?;
    let s = &g.sheet;
    let cells = (s.w - 1) * (s.h - 1);
    let (mut mask8, mut mask4) = (vec![false; cells], vec![false; cells]);
    for fp in footprints {
        mark(s, fp, 8.0, &mut mask8);
        mark(s, fp, 4.0, &mut mask4);
    }
    for p in pieces {
        let (x0, x1) = (
            f64::from(p.offset[0] + p.mins[0]) / 32.0,
            f64::from(p.offset[0] + p.maxs[0]) / 32.0,
        );
        let (y0, y1) = (
            f64::from(p.offset[1] + p.mins[1]) / 32.0,
            f64::from(p.offset[1] + p.maxs[1]) / 32.0,
        );
        let fp = Footprint {
            c: [(x0 + x1) / 2.0, (y0 + y1) / 2.0],
            hl: (x1 - x0) / 2.0,
            hw: (y1 - y0) / 2.0,
            cos: 1.0,
            sin: 0.0,
        };
        mark(s, &fp, 8.0, &mut mask8);
        mark(s, &fp, 8.0, &mut mask4);
    }
    let forest = Forest::new(inp, v, vg)?;
    let raster = Raster::new(&forest, g, h, vg);
    let keep = Keep {
        g,
        h,
        vg,
        mask8,
        mask4,
        water,
        forest: &forest,
        ways: SegIndex::new(
            vg.ways
                .iter()
                .map(|w| Indexed {
                    pts: w.pts.clone(),
                    s: w.s.clone(),
                    reach: 12.0,
                })
                .collect(),
        ),
    };
    let seed = |rule: &str| -> Result<u64> {
        v.param(&["scatter", rule, "seed"])?
            .as_integer()
            .map(|i| i as u64)
            .ok_or_else(|| anyhow!("[scatter] {rule}'s seed"))
    };
    let n0 = |x: f64, y: f64| {
        let i = ((x - s.x0) / s.step).round() as usize;
        let j = ((y - s.y0) / s.step).round() as usize;
        g.natural[s.idx(i, j)]
    };
    // The ground's height at a point (its nearest node): a ride runs low over it or not.
    let gz = |x: f64, y: f64| {
        let i = ((x - s.x0) / s.step).round() as usize;
        let j = ((y - s.y0) / s.step).round() as usize;
        f64::from(h.q[s.idx(i, j)]) / 128.0
    };
    // In the forest (`[forest]`, TB-207): no clearing, margin or ride (the ground's tag and
    // slope are the keep's).
    let in_wood = |x: f64, y: f64| forest.site(x, y, gz(x, y)) == Site::Forest;
    // The places (`entities.map.txt`: every spawn, goal, post, sign, person and thing of
    // a rest place but the areas and the sounds), each kept `[forest] place_m` clear of the
    // forest's own trees and bushes, in buckets of 16 m.
    let place_m = v.f64(&["forest", "place_m"])?;
    let mut places: std::collections::HashMap<(i64, i64), Vec<P>> = Default::default();
    {
        let path = v.dir.join("entities.map.txt");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| anyhow!("reading {}: {e}", path.display()))?;
        for e in
            gm_bsp::entity::parse_entities(&text).map_err(|e| anyhow!("{}: {e}", path.display()))?
        {
            if ["gm_area", "gm_sound"].contains(&e.classname()) {
                continue;
            }
            if let Some(o) = e.origin() {
                let p = [f64::from(o.x) / 32.0, f64::from(o.y) / 32.0];
                places
                    .entry(((p[0] / 16.0).floor() as i64, (p[1] / 16.0).floor() as i64))
                    .or_default()
                    .push(p);
            }
        }
    }
    let by_place = |x: f64, y: f64| {
        let (bx, by) = ((x / 16.0).floor() as i64, (y / 16.0).floor() as i64);
        (-1..=1).any(|a| {
            (-1..=1).any(|b| {
                places
                    .get(&(bx + a, by + b))
                    .is_some_and(|l| l.iter().any(|p| dist(*p, [x, y]) < place_m))
            })
        })
    };
    let to_edge = |x: f64, y: f64| raster.at(g, x, y).map_or(0.0, |k| raster.to_edge[k]);
    // Off the faces' feet (`[forest] face_m`): a trunk beside a face a body slides off holds it
    // between them (the land check's low places found one at the west wall's foot).
    let face_m = v.f64(&["forest", "face_m"])?;
    let by_face = |x: f64, y: f64| {
        raster
            .at(g, x, y)
            .is_none_or(|k| raster.to_face[k] <= face_m)
    };
    let edge_m = v.f64(&["forest", "edge", "width_m"])?;
    let wood_mix = mix(v, &["trees", "woods", "models"], &models)?;
    let above_mix = mix(v, &["trees", "woods", "above_330_m"], &models)?;
    let edge_mix = mix(v, &["trees", "wood_edge", "models"], &models)?;
    let bush_mix = mix(v, &["trees", "edge_bushes", "models"], &models)?;
    let orchard_mix = mix(v, &["trees", "orchard", "models"], &models)?;
    let stream_mix = mix(v, &["trees", "stream", "models"], &models)?;
    let model = |k: &str| models.iter().position(|m| m.key == k).unwrap_or(0);
    let mut out: Vec<Tree> = Vec::new();
    let mut put = |rule: &str, m: usize, at: P, scale: f64, yaw: f64| {
        out.push(Tree {
            rule: rule.to_string(),
            model: m,
            at,
            scale,
            yaw,
        });
    };
    let (ws, es, bs) = (
        seed("woods")?,
        seed("wood_edge")?,
        v.param(&["trees", "edge_bushes", "seed"])?
            .as_integer()
            .unwrap_or_default() as u64,
    );
    // The forest's bounds (metres), the raster's.
    let fb = {
        let (x0, y0) = (s.x(raster.i0), s.y(raster.j0));
        let poly = [
            [x0, y0],
            [x0 + raster.w as f64 * s.step, y0 + raster.h as f64 * s.step],
        ];
        poly.to_vec()
    };
    // The forest's trees (TB-207): the woods' even grid of 11 m over the whole forest, kept
    // by `[forest] trees.chance` (43 a hectare, the count's living trees, where the five
    // woods kept 0.85: 70), the models of `[trees] woods` (the pines above 330 m natural).
    let tree_chance = v.f64(&["forest", "trees", "chance"])?;
    grid(&fb, 11.0, |i, j| {
        let [a, b, c, _] = draw(ws, i, j);
        if c >= tree_chance {
            return;
        }
        let (x, y) = (
            11.0 * i as f64 + 1.5 + 8.0 * a,
            11.0 * j as f64 + 1.5 + 8.0 * b,
        );
        if !in_wood(x, y) || !keep.ok(x, y, true, false) || by_place(x, y) || by_face(x, y) {
            return;
        }
        let list = if n0(x, y) > 330.0 {
            &above_mix
        } else {
            &wood_mix
        };
        let (m, sc) = pick(list, ws, i, j);
        put("forest", m, [x, y], sc, 360.0 * ((a + b) % 1.0));
    });
    // The edge band (the count's): the young trees and the bushes within `[forest] edge
    // width_m` inside the forest's edge, drawn as the woods' edge was (a tree a cell of 7 m
    // kept by 0.7, a bush a cell of 5 m kept by 0.9), then thinned at one chance along the
    // whole edge to `[forest] edge.most`: every candidate's own draw, the lowest kept.
    let most = v.f64(&["forest", "edge", "most"])? as usize;
    let mut band: Vec<(f64, Tree)> = Vec::new();
    grid(&fb, 7.0, |i, j| {
        let [a, b, c, d] = draw(es, i, j);
        if c >= 0.7 {
            return;
        }
        let (x, y) = (
            7.0 * i as f64 + 1.0 + 5.0 * a,
            7.0 * j as f64 + 1.0 + 5.0 * b,
        );
        if to_edge(x, y) > edge_m || !in_wood(x, y) || !keep.ok(x, y, true, false) {
            return;
        }
        if by_place(x, y) || by_face(x, y) {
            return;
        }
        let (m, sc) = pick(&edge_mix, es, i, j);
        let u = draw(es + 7, i, j)[0];
        band.push((
            u,
            Tree {
                rule: "forest edge".to_string(),
                model: m,
                at: [x, y],
                scale: sc,
                yaw: 360.0 * d,
            },
        ));
    });
    grid(&fb, 5.0, |i, j| {
        let [a, b, c, d] = draw(bs, i, j);
        if c >= 0.9 {
            return;
        }
        let (x, y) = (
            5.0 * i as f64 + 0.5 + 4.0 * a,
            5.0 * j as f64 + 0.5 + 4.0 * b,
        );
        if to_edge(x, y) > edge_m || !in_wood(x, y) || !keep.ok(x, y, false, false) {
            return;
        }
        if by_place(x, y) || by_face(x, y) {
            return;
        }
        let (m, sc) = pick(&bush_mix, bs, i, j);
        let u = draw(bs + 7, i, j)[0];
        band.push((
            u,
            Tree {
                rule: "edge bushes".to_string(),
                model: m,
                at: [x, y],
                scale: sc,
                yaw: 360.0 * d,
            },
        ));
    });
    let drawn_band = band.len();
    if band.len() > most {
        let mut us: Vec<f64> = band.iter().map(|(u, _)| *u).collect();
        us.sort_by(f64::total_cmp);
        let cut = us[most];
        band.retain(|(u, _)| *u < cut);
    }
    let band_kept = band.len();
    for (_, t) in band {
        put(&t.rule, t.model, t.at, t.scale, t.yaw);
    }
    // The orchard: a 12 m grid along its first edge.
    {
        let o = inp.plan["places"]
            .as_array()
            .and_then(|ps| ps.iter().find(|p| p["id"] == "orchard"))
            .ok_or_else(|| anyhow!("the plan has no orchard"))?;
        let o = points(&o["outline"]["m"], "the orchard")?;
        let (a0, a1) = (o[0], o[1]);
        let ang = (a1[1] - a0[1]).atan2(a1[0] - a0[0]);
        let (sa, ca) = ang.sin_cos();
        let gm = v.f64(&["scatter", "orchard", "grid_m"])?;
        let ins = v.f64(&["scatter", "orchard", "inset_m"])?;
        let os = seed("orchard")?;
        for u in -60i64..=60 {
            for w in -60i64..=60 {
                let lu = ins + u as f64 * gm;
                let lv = -(ins + w as f64 * gm);
                let (x, y) = (a0[0] + lu * ca - lv * sa, a0[1] + lu * sa + lv * ca);
                if !in_poly(&o, x, y) || !keep.ok(x, y, false, false) {
                    continue;
                }
                let [_, d1, _, _] = draw(os, u + 1000, w + 1000);
                let (m, sc) = pick(&orchard_mix, os, u + 1000, w + 1000);
                put("orchard", m, [x, y], sc, 360.0 * d1);
            }
        }
    }
    // Along the stream, every 15 m on alternate banks.
    {
        let ss = seed("stream")?;
        let (mut sv, mut k) = (100.0, 0i64);
        while sv <= 2820.0 {
            let r = vg.stream.level_at(sv);
            let off = if k % 2 == 1 { 1.0 } else { -1.0 } * (r.hw + 1.5 + 3.0);
            let p = vg.stream.point(sv, off);
            if keep.ok(p[0], p[1], false, false) {
                let [_, d1, _, _] = draw(ss, k, 0);
                let (m, sc) = pick(&stream_mix, ss, k, 0);
                put("stream", m, p, sc, 360.0 * d1);
            }
            sv += 15.0;
            k += 1;
        }
    }
    // Single oaks and groups on the open land; pines on the slopes above 330 m.
    {
        let heart = points(
            &inp.plan["valley"]["heart"]["built_area"]["m"],
            "the heart's built area",
        )?;
        let precinct = points(
            &inp.plan["valley"]["monastery"]["enclosure"]["m"],
            "the monastery's enclosure",
        )?;
        let orchard = inp.plan["places"]
            .as_array()
            .and_then(|ps| ps.iter().find(|p| p["id"] == "orchard"))
            .ok_or_else(|| anyhow!("the plan has no orchard"))?;
        let orchard = points(&orchard["outline"]["m"], "the orchard")?;
        let yards: Vec<&Vec<P>> = vg
            .levels
            .iter()
            .filter(|l| l.group == "farm" || l.group == "mill")
            .map(|l| &l.poly)
            .collect();
        // The open land (since TB-207): a clearing of the Green, the fields or the meadows,
        // not a way's margin or a ride.
        let open = |x: f64, y: f64| {
            forest
                .clearing(x, y)
                .is_some_and(|k| forest.clearings[k].open_land())
                && !forest.margin(x, y)
                && !forest.ride(x, y, gz(x, y))
                && !in_poly(&orchard, x, y)
                && !in_poly(&vg.terraces, x, y)
                && !in_poly(&heart, x, y)
                && !in_poly(&precinct, x, y)
                && !yards.iter().any(|p| in_poly(p, x, y))
        };
        let bx = bbox(inp.zone("mv")?);
        let ms = seed("meadow")?;
        let oak = model("oak");
        for i in (bx[0] / 141.0).floor() as i64..=(bx[1] / 141.0).floor() as i64 {
            for j in (bx[2] / 141.0).floor() as i64..=(bx[3] / 141.0).floor() as i64 {
                let [a, b, c, d] = draw(ms, i, j);
                if c >= 0.5 {
                    continue;
                }
                let (cx, cy) = (
                    141.0 * i as f64 + 20.0 + 101.0 * a,
                    141.0 * j as f64 + 20.0 + 101.0 * b,
                );
                if n0(cx, cy) > 330.0 || !open(cx, cy) {
                    continue;
                }
                let n = 1 + (3.0 * d).floor() as u64;
                for t in 0..n {
                    let [e0, e1, e2, e3] = draw(ms + 1 + t, i, j);
                    let (x, y) = (cx + 16.0 * (e0 - 0.5), cy + 16.0 * (e1 - 0.5));
                    if !open(x, y) || !keep.ok(x, y, true, false) {
                        continue;
                    }
                    put("meadow", oak, [x, y], 0.9 + 0.3 * e2, 360.0 * e3);
                }
            }
        }
        let sl = seed("slopes")?;
        let pine = model("pine_c");
        for i in (bx[0] / 80.0).floor() as i64..=(bx[1] / 80.0).floor() as i64 {
            for j in (bx[2] / 80.0).floor() as i64..=(bx[3] / 80.0).floor() as i64 {
                let [a, b, c, d] = draw(sl, i, j);
                if c >= 0.45 {
                    continue;
                }
                let (cx, cy) = (
                    80.0 * i as f64 + 12.0 + 56.0 * a,
                    80.0 * j as f64 + 12.0 + 56.0 * b,
                );
                if n0(cx, cy) <= 330.0 || !open(cx, cy) {
                    continue;
                }
                let n = 1 + (5.0 * d).floor() as u64;
                for t in 0..n {
                    let [e0, e1, e2, e3] = draw(sl + 1 + t, i, j);
                    let (x, y) = (cx + 24.0 * (e0 - 0.5), cy + 24.0 * (e1 - 0.5));
                    if !open(x, y) || !keep.ok(x, y, true, false) {
                        continue;
                    }
                    put("slopes", pine, [x, y], 0.85 + 0.5 * e2, 360.0 * e3);
                }
            }
        }
        for sgl in v.list(&["scatter", "single"])? {
            let l = sgl
                .get("at_local")
                .and_then(super::pt)
                .ok_or_else(|| anyhow!("a single tree's at_local"))?;
            let yaw = sgl.get("yaw").and_then(super::num).unwrap_or_default();
            let p = v.heart(l)?;
            if keep.ok(p[0], p[1], false, true) {
                put("single", oak, p, 1.05, yaw);
            }
        }
        let fruit = model("orchard_tree");
        for r in inp.symbols["trees.monastery_garden"]["rows"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no garden trees"))?
        {
            let (x, y) = (
                r[0].as_f64().unwrap_or_default(),
                r[1].as_f64().unwrap_or_default(),
            );
            if keep.ok(x, y, false, true) {
                let d1 = draw(0x5647, x.round() as i64, y.round() as i64)[1];
                put(
                    "monastery garden",
                    fruit,
                    [x, y],
                    1.0 + 0.3 * d1,
                    (x * 7.0 + y) % 360.0,
                );
            }
        }
    }
    // The understorey: clumps of five in each wood's interior, 1.2 m off any trunk.
    {
        let trunks: Vec<Footprint> = out
            .iter()
            .filter_map(|t| trunk_box(&models[t.model], t).map(|(fp, _)| fp))
            .collect();
        let mut buckets: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
        for (k, fp) in trunks.iter().enumerate() {
            buckets
                .entry((
                    (fp.c[0] / 8.0).floor() as i64,
                    (fp.c[1] / 8.0).floor() as i64,
                ))
                .or_default()
                .push(k);
        }
        let near_trunk = |x: f64, y: f64, r: f64| {
            let (bx, by) = ((x / 8.0).floor() as i64, (y / 8.0).floor() as i64);
            (-1..=1).any(|a| {
                (-1..=1).any(|b| {
                    buckets.get(&(bx + a, by + b)).is_some_and(|l| {
                        l.iter().any(|&k| {
                            let fp = &trunks[k];
                            let u = (x - fp.c[0]) * fp.cos + (y - fp.c[1]) * fp.sin;
                            let w = -(x - fp.c[0]) * fp.sin + (y - fp.c[1]) * fp.cos;
                            u.abs() <= fp.hl + r && w.abs() <= fp.hw + r
                        })
                    })
                })
            })
        };
        let us = v
            .param(&["trees", "understorey", "seed"])?
            .as_integer()
            .unwrap_or_default() as u64;
        let bush = model("bush");
        let (uc, chance) = understorey;
        let mut under = Vec::new();
        // Since TB-207 the forest's bushes that stop a body, inside the wood (not its edge
        // band): one a cell of `uc` kept by `chance`, the clump's first draw for its place.
        grid(&fb, uc, |i, j| {
            let [a, b, c, _] = draw(us, i, j);
            if c >= chance {
                return;
            }
            let x = uc * i as f64 + 4.0 * uc / 25.0 + 17.0 * uc / 25.0 * a;
            let y = uc * j as f64 + 4.0 * uc / 25.0 + 17.0 * uc / 25.0 * b;
            if to_edge(x, y) <= edge_m || !in_wood(x, y) || !keep.ok(x, y, false, false) {
                return;
            }
            if near_trunk(x, y, 1.2) || by_place(x, y) || by_face(x, y) {
                return;
            }
            let [_, _, e2, e3] = draw(us + 1, i, j);
            under.push(Tree {
                rule: "understorey".to_string(),
                model: bush,
                at: [x, y],
                scale: 0.9 + 0.4 * e3,
                yaw: 360.0 * e2,
            });
        });
        out.extend(under);
    }
    // The Old Quarry's top (`[scatter] quarry_top`, G25): a thin stand on the hill behind the
    // back wall and scrub under it, after every other rule (none of theirs moves for it).
    if let (Ok(_), Some(top)) = (
        v.param(&["scatter", "quarry_top"]),
        super::shapes::HillTop::of(inp, v)?,
    ) {
        const T: [&str; 2] = ["scatter", "quarry_top"];
        const WOOD_M: f64 = 6.0;
        let pair = |path: &[&str]| -> Result<[f64; 2]> {
            v.f64s(path)?
                .try_into()
                .map_err(|_| anyhow!("{}: two numbers", path.join(".")))
        };
        let across = pair(&[T[0], T[1], "across_m"])?;
        let ts = seed("quarry_top")?;
        // No tree where a node of the quarry's (a face, its brink) lies within `brink` metres.
        let off_brink = |x: f64, y: f64, brink: f64| {
            s.nodes_in([x - brink, x + brink, y - brink, y + brink])
                .is_none_or(|([i0, i1], [j0, j1])| {
                    (j0..=j1).all(|j| {
                        (i0..=i1).all(|i| {
                            g.tag[s.idx(i, j)] != tag::QUARRY
                                || dist([s.x(i), s.y(j)], [x, y]) > brink
                        })
                    })
                })
        };
        let bounds = top.bounds();
        // One of a part's cells: its place by the rule's draw, kept by a chance that grows
        // from the brink to the back of the top and thins to nothing with the arc's fades.
        let part =
            |name: &str, which: &str, seed: u64, near8: bool, others: &[P]| -> Result<Vec<Tree>> {
                let (cell, brink, apart) = (
                    v.f64(&[T[0], T[1], which, "cell_m"])?,
                    v.f64(&[T[0], T[1], which, "brink_m"])?,
                    v.f64(&[T[0], T[1], which, "apart_m"])?,
                );
                let chance = pair(&[T[0], T[1], which, "chance"])?;
                let list = mix(v, &[T[0], T[1], which, "models"], &models)?;
                let mut made: Vec<Tree> = Vec::new();
                for i in (bounds[0] / cell).floor() as i64..=(bounds[1] / cell).floor() as i64 {
                    for j in (bounds[2] / cell).floor() as i64..=(bounds[3] / cell).floor() as i64 {
                        let [a, b, c, d] = draw(seed, i, j);
                        let (x, y) = (
                            cell * (i as f64 + 0.1 + 0.8 * a),
                            cell * (j as f64 + 0.1 + 0.8 * b),
                        );
                        let Some((out, arc)) = top.out(x, y) else {
                            continue;
                        };
                        let t = ((out - across[0]) / (across[1] - across[0])).clamp(0.0, 1.0);
                        if out > across[1] || c >= arc * (chance[0] + (chance[1] - chance[0]) * t) {
                            continue;
                        }
                        // Not in a wood, nor within `WOOD_M` of one (a wood's rocks keep off a
                        // tree's foot: none of them moves for these).
                        let by_wood =
                            [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                                .iter()
                                .chain(&[(0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)])
                                .any(|(a, b)| in_wood(x + a * WOOD_M, y + b * WOOD_M));
                        if by_wood || !keep.ok(x, y, near8, false) || !off_brink(x, y, brink) {
                            continue;
                        }
                        if others.iter().any(|o| dist(*o, [x, y]) < apart) {
                            continue;
                        }
                        let (m, sc) = pick(&list, seed, i, j);
                        made.push(Tree {
                            rule: name.to_string(),
                            model: m,
                            at: [x, y],
                            scale: sc,
                            yaw: 360.0 * d,
                        });
                    }
                }
                Ok(made)
            };
        // What stands there already (the meadow's oaks, the wood's edge beside it).
        let mut stood: Vec<P> = out
            .iter()
            .filter(|t| {
                (bounds[0]..=bounds[1]).contains(&t.at[0])
                    && (bounds[2]..=bounds[3]).contains(&t.at[1])
            })
            .map(|t| t.at)
            .collect();
        let stand = part("quarry top", "stand", ts, true, &stood)?;
        stood.extend(stand.iter().map(|t| t.at));
        let scrub = part("quarry top scrub", "scrub", ts + 2, false, &stood)?;
        out.extend(stand);
        out.extend(scrub);
    }
    // No tree of any rule whose top comes within a ride's line's room of it (the kept lines
    // a canopy would cut: the Green's north-east oak stood on the line from the Green's rest
    // place to the tower, the abbey slope's first oaks before V26's eye).
    let before = out.len();
    out.retain(|t| {
        let m = &models[t.model];
        !forest.blocks(t.at[0], t.at[1], gz(t.at[0], t.at[1]), m.height_m * t.scale)
    });
    let in_rides = before - out.len();
    let mut by_rule: std::collections::BTreeMap<&str, usize> = Default::default();
    for t in &out {
        *by_rule.entry(t.rule.as_str()).or_default() += 1;
    }
    let said = vec![format!(
        "the forest: {:.1} ha, its edge {:.0} m; its edge band {band_kept} of the {drawn_band} \
         the band's rules drew (at most {most}); {in_rides} left out as their tops stood in a \
         ride's line; the growth by rule: {}",
        raster.hectares(g),
        raster.edge_m(g),
        by_rule
            .iter()
            .map(|(r, n)| format!("{r} {n}"))
            .collect::<Vec<_>>()
            .join(", ")
    )];
    Ok(Trees {
        models,
        trees: out,
        said,
    })
}

/// A tree's trunk box (metres) and its top (units over the origin), its rule scale times the
/// model's box at rule scale 1, turned by its yaw; none for a model without one.
pub fn trunk_box(m: &Model, t: &Tree) -> Option<(Footprint, f64)> {
    let tb = m.trunk?;
    let k = t.scale;
    let (s, c) = t.yaw.to_radians().sin_cos();
    let (mx, my) = (
        (tb[0] + tb[1]) / 2.0 * k / 32.0,
        (tb[2] + tb[3]) / 2.0 * k / 32.0,
    );
    Some((
        Footprint {
            c: [t.at[0] + mx * c - my * s, t.at[1] + mx * s + my * c],
            hl: (tb[1] - tb[0]) / 2.0 * k / 32.0,
            hw: (tb[3] - tb[2]) / 2.0 * k / 32.0,
            cos: c,
            sin: s,
        },
        tb[4] * k,
    ))
}

/// The instances and trunks' solids of the valley's trees: each at its model's placed scale
/// (twice the rule's, a bush's and a fern's its own), its origin at the lowest ground under
/// its trunk (quarter units), its trunk a solid (a bush's a clip box).
pub fn place(
    t: &Trees,
    surf: &Surface,
    model_base: u8,
) -> Result<(Vec<Instance>, Vec<gm_land::Solid>)> {
    let (mut inst, mut solids) = (Vec::new(), Vec::new());
    for tr in &t.trees {
        let m = &t.models[tr.model];
        let placed = if m.own_size { tr.scale } else { 2.0 * tr.scale };
        let trunk = trunk_box(m, tr);
        let (lo, _) = match &trunk {
            Some((fp, _)) => surf.under(
                fp.c[0],
                fp.c[1],
                2.0 * fp.hl,
                2.0 * fp.hw,
                fp.sin.atan2(fp.cos),
            ),
            None => surf.under(tr.at[0], tr.at[1], 0.5, 0.5, 0.0),
        };
        let z = lo.floor();
        let yaw_t = ((tr.yaw * 10.0).round() as i64).rem_euclid(3600);
        inst.push(Instance {
            model: model_base + tr.model as u8,
            at: [
                (tr.at[0] * 128.0).round() as i32,
                (tr.at[1] * 128.0).round() as i32,
                z as i32,
            ],
            yaw: yaw_t as u16,
            scale: (placed * 1000.0).round() as u16,
        });
        if let Some((fp, top)) = trunk {
            let base = z / 4.0;
            let mut s = gm_land::make::block(
                [fp.c[0] * 32.0, fp.c[1] * 32.0],
                [fp.hl * 32.0, fp.hw * 32.0],
                fp.sin.atan2(fp.cos).to_degrees(),
                base,
                base + top,
            )?;
            s.clip = m.clip;
            solids.push(s);
        }
    }
    Ok((inst, solids))
}

/// The count of the valley's trees by rule and model, as `trees.csv` has them.
#[cfg_attr(not(test), allow(dead_code))]
pub fn counts(t: &Trees) -> std::collections::BTreeMap<(String, String), usize> {
    let mut by = std::collections::BTreeMap::new();
    for tr in &t.trees {
        *by.entry((tr.rule.to_string(), t.models[tr.model].key.clone()))
            .or_default() += 1;
    }
    by
}

/// The far canopy shells' paint, a colour of the first build's palette after the valley's:
/// the mean of the valley's real trees' crown paint (W13 5.1).
pub const SHELL_PAINT: &str = "bo_shell";
pub const SHELL_RGB: [u8; 3] = [44, 53, 30];

/// The models whose crowns make a wood's far canopy shell (W13 5: the trees, not the bushes
/// or the ferns).
const CROWNS: [&str; 7] = [
    "oak",
    "oak_b",
    "broadleaf",
    "broadleaf_b",
    "pine_c",
    "alder",
    "orchard_tree",
];

/// What a wood's shell is, for the counts: its cells of 8 m, the edges of their outline, its
/// trees' mean height (m).
#[derive(Clone, Debug, PartialEq)]
pub struct ShellCount {
    pub wood: String,
    pub trees: usize,
    pub cells: usize,
    pub edges: usize,
    pub mean_height_m: f64,
}

/// Shells by the tile they are written into.
pub type ShellsByTile = std::collections::BTreeMap<[i32; 2], Vec<gm_land::file::Shell>>;

/// Every wood's far canopy shell (W13 5.1, the reference's `canopy13.mjs`): on the land's
/// lattice at 8 m (every second node), the cells within reach of the wood's trees' crowns (a
/// cell whose middle lies within a crown's half width + 4 m of its tree); at each corner of
/// them the top of the highest crown dome over it, z + H (0.7 + 0.3 sqrt(1 - (d/R)^2)) (z the
/// ground at the tree, H its height, R its crown's half width, at least 2 m), a corner no
/// crown reaches the mean of its neighbours', every corner a metre over the ground at the
/// least (a dome's foot is the ground at its tree, and a corner of its crown on a slope may lie
/// higher); cut into the tiles' blocks of 64 m, by tile.
pub fn shells(
    inp: &Inputs,
    t: &Trees,
    g: &Ground,
    h: &Heights,
    paint: u8,
) -> Result<(ShellsByTile, Vec<ShellCount>)> {
    use gm_land::file::{SHELL_CELLS, SHELL_CORNERS, Shell};
    use std::collections::{BTreeMap, BTreeSet};
    const CELL: f64 = 8.0;
    let s = &g.sheet;
    let gz = |x: f64, y: f64| {
        let i = ((x - s.x0) / s.step).round() as usize;
        let j = ((y - s.y0) / s.step).round() as usize;
        f64::from(h.q[s.idx(i, j)]) / 128.0
    };
    let mut by_tile: BTreeMap<[i32; 2], Vec<Shell>> = BTreeMap::new();
    let mut counts = Vec::new();
    for w in ["wood.04", "wood.05", "wood.06", "wood.07", "wood.08"] {
        let poly = inp.pts(w)?;
        let list: Vec<&Tree> = t
            .trees
            .iter()
            .filter(|tr| {
                tr.rule != "understorey"
                    && CROWNS.contains(&t.models[tr.model].key.as_str())
                    && in_poly(&poly, tr.at[0], tr.at[1])
            })
            .collect();
        let mut cells: BTreeSet<(i64, i64)> = BTreeSet::new();
        let mut verts: BTreeMap<(i64, i64), f64> = BTreeMap::new();
        let mut heights = 0.0;
        for tr in &list {
            let m = &t.models[tr.model];
            let hh = m.height_m * tr.scale;
            heights += hh;
            let r = (m.crown_m / 2.0 * tr.scale).max(2.0);
            let z0 = gz(tr.at[0], tr.at[1]);
            let (x, y) = (tr.at[0], tr.at[1]);
            for i in ((x - r) / CELL).floor() as i64..=((x + r) / CELL).floor() as i64 {
                for j in ((y - r) / CELL).floor() as i64..=((y + r) / CELL).floor() as i64 {
                    let (cx, cy) = (i as f64 * CELL + CELL / 2.0, j as f64 * CELL + CELL / 2.0);
                    if dist([cx, cy], [x, y]) <= r + CELL / 2.0 {
                        cells.insert((i, j));
                    }
                }
            }
            for i in ((x - r) / CELL).ceil() as i64..=((x + r) / CELL).floor() as i64 {
                for j in ((y - r) / CELL).ceil() as i64..=((y + r) / CELL).floor() as i64 {
                    let dd = dist([i as f64 * CELL, j as f64 * CELL], [x, y]);
                    if dd > r {
                        continue;
                    }
                    let z = z0 + hh * (0.7 + 0.3 * (1.0 - (dd / r).powi(2)).sqrt());
                    let e = verts.entry((i, j)).or_insert(f64::NEG_INFINITY);
                    *e = e.max(z);
                }
            }
        }
        // Every corner of a covered cell its top: a corner no crown reaches takes the mean
        // of its neighbours' that have one, pass by pass.
        let corners: BTreeSet<(i64, i64)> = cells
            .iter()
            .flat_map(|&(i, j)| [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)])
            .collect();
        let over = |(i, j): (i64, i64), z: f64| z.max(gz(i as f64 * CELL, j as f64 * CELL) + 1.0);
        let mut top: BTreeMap<(i64, i64), f64> = corners
            .iter()
            .filter_map(|c| verts.get(c).map(|z| (*c, over(*c, *z))))
            .collect();
        for _ in 0..64 {
            let missing: Vec<(i64, i64)> = corners
                .iter()
                .filter(|c| !top.contains_key(c))
                .copied()
                .collect();
            if missing.is_empty() {
                break;
            }
            let mut found = Vec::new();
            for (i, j) in missing {
                let near: Vec<f64> = [
                    (-1, -1),
                    (0, -1),
                    (1, -1),
                    (-1, 0),
                    (1, 0),
                    (-1, 1),
                    (0, 1),
                    (1, 1),
                ]
                .iter()
                .filter_map(|(a, b)| top.get(&(i + a, j + b)).copied())
                .collect();
                if !near.is_empty() {
                    // Never under the ground there (a corner between crowns on a slope):
                    // a metre over it at the least.
                    let mean = near.iter().sum::<f64>() / near.len() as f64;
                    found.push(((i, j), over((i, j), mean)));
                }
            }
            if found.is_empty() {
                break;
            }
            top.extend(found);
        }
        // A corner of a lone cell that no crown and no neighbour reaches: the wood's mean
        // height over the ground there.
        let mean_h = heights / list.len().max(1) as f64;
        for &c in &corners {
            top.entry(c)
                .or_insert_with(|| gz(c.0 as f64 * CELL, c.1 as f64 * CELL) + mean_h);
        }
        let edges = cells
            .iter()
            .map(|&(i, j)| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter(|(a, b)| !cells.contains(&(i + a, j + b)))
                    .count()
            })
            .sum();
        // By block: 8 cells of 8 m a side, 4 blocks a tile of 256 m.
        let per_block = SHELL_CELLS as i64;
        let blocks_a_tile = (s.tile / (CELL * per_block as f64)).round() as i64;
        let mut by_block: BTreeMap<(i64, i64), Vec<(i64, i64)>> = BTreeMap::new();
        for &(i, j) in &cells {
            by_block
                .entry((i.div_euclid(per_block), j.div_euclid(per_block)))
                .or_default()
                .push((i, j));
        }
        for ((bi, bj), list) in by_block {
            let mut mask = 0u64;
            for (i, j) in &list {
                let (a, b) = (i.rem_euclid(per_block), j.rem_euclid(per_block));
                mask |= 1 << (b * per_block + a);
            }
            let mut tops = vec![0i32; SHELL_CORNERS];
            for b in 0..=per_block {
                for a in 0..=per_block {
                    let c = (bi * per_block + a, bj * per_block + b);
                    if let Some(z) = top.get(&c) {
                        tops[(b * (per_block + 1) + a) as usize] = (z * 128.0).round() as i32;
                    }
                }
            }
            let tile = [
                bi.div_euclid(blocks_a_tile) as i32,
                bj.div_euclid(blocks_a_tile) as i32,
            ];
            by_tile.entry(tile).or_default().push(Shell {
                block: [
                    bi.rem_euclid(blocks_a_tile) as u8,
                    bj.rem_euclid(blocks_a_tile) as u8,
                ],
                paint,
                cells: mask,
                top: tops,
            });
        }
        counts.push(ShellCount {
            wood: w.to_string(),
            trees: list.len(),
            cells: cells.len(),
            edges,
            mean_height_m: heights / list.len().max(1) as f64,
        });
    }
    Ok((by_tile, counts))
}
