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

/// A model of `[trees] models`: its trunk's boxes at rule scale 1 (placed units about the
/// origin before the yaw: x0, x1, y0, y1, foot, top; a model of one box gives x0, x1, y0, y1,
/// top), whether its boxes stop bolts too (shadowed) or only bodies (clip), how many times
/// the rule's scale it is placed at (`stored`: 2 for the models stored at half size, 4 for
/// the old trees stored at a quarter, 6 for the giants at a sixth, 1 for a bush or a fern at
/// its own size), its height and crown at rule scale 1, and where its crown's middle stands
/// off its origin (`crown_u`, placed units at rule scale 1 before the yaw).
#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Model {
    pub key: String,
    pub trunk: Option<[f64; 5]>,
    pub boxes: Vec<[f64; 6]>,
    pub clip: bool,
    pub stored: f64,
    pub height_m: f64,
    pub crown_m: f64,
    pub crown_u: [f64; 2],
}

impl Model {
    /// Its crown's middle (metres) for a tree at `at`, rule scale `k`, yaw `yaw` (degrees).
    pub fn crown_at(&self, at: P, k: f64, yaw: f64) -> P {
        let (s, c) = yaw.to_radians().sin_cos();
        let (u, v) = (self.crown_u[0] * k / 32.0, self.crown_u[1] * k / 32.0);
        [at[0] + u * c - v * s, at[1] + u * s + v * c]
    }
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
            let nums = |t: &toml::Value| -> Vec<f64> {
                t.as_array()
                    .map(|a| a.iter().filter_map(super::num).collect())
                    .unwrap_or_default()
            };
            let mut boxes = Vec::new();
            if let Some(t) = e.get("trunk_u").and_then(|t| t.as_array()) {
                if t.first().is_some_and(|f| f.is_array()) {
                    for b in t {
                        let n = nums(b);
                        if n.len() != 6 {
                            return Err(anyhow!("[trees] models {key}: a box is six numbers"));
                        }
                        boxes.push([n[0], n[1], n[2], n[3], n[4], n[5]]);
                    }
                } else {
                    let n = nums(&toml::Value::Array(t.clone()));
                    if n.len() != 5 {
                        return Err(anyhow!("[trees] models {key}: a trunk is five numbers"));
                    }
                    boxes.push([n[0], n[1], n[2], n[3], 0.0, n[4]]);
                }
            }
            let solid = e
                .get("solid")
                .and_then(|s| s.as_str())
                .unwrap_or("shadowed");
            if solid == "none" {
                boxes.clear();
            }
            let trunk = boxes.first().map(|b| {
                let top = boxes.iter().map(|b| b[5]).fold(b[5], f64::max);
                [b[0], b[1], b[2], b[3], top]
            });
            let own_size = e.get("own_size").and_then(|o| o.as_bool()).unwrap_or(false);
            let crown = e.get("crown_u").map(nums).unwrap_or_default();
            Ok(Model {
                trunk,
                boxes,
                clip: solid == "clip",
                stored: e.get("stored").and_then(super::num).unwrap_or(if own_size {
                    1.0
                } else {
                    2.0
                }),
                height_m: e.get("height_m").and_then(super::num).unwrap_or_default(),
                crown_m: e.get("crown_m").and_then(super::num).unwrap_or_default(),
                crown_u: [
                    crown.first().copied().unwrap_or_default(),
                    crown.get(1).copied().unwrap_or_default(),
                ],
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
    let raster = Raster::new(&forest, g, h, vg, water);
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
    // The hills (`[relief] hills`' table): their middles and the bearings their walked sides
    // face, for their tops, the views from them and the giants on them.
    let hills: Vec<(String, P, f64)> = {
        let hn = v.str(&["relief", "hills", "table"])?;
        let hp = v.dir.join(hn);
        let text =
            std::fs::read_to_string(&hp).map_err(|e| anyhow!("reading {}: {e}", hp.display()))?;
        let mut ls = text.lines();
        let head = super::dressing::cells(ls.next().unwrap_or_default());
        let col = |k: &str| {
            head.iter()
                .position(|h| h == k)
                .ok_or_else(|| anyhow!("{hn} has no column {k}"))
        };
        let (cn, hx, hy, cw) = (col("name")?, col("x_m")?, col("y_m")?, col("walk_deg")?);
        ls.filter(|l| !l.trim().is_empty())
            .map(|l| {
                let c = super::dressing::cells(l);
                let num = |k: usize| {
                    c[k].trim()
                        .parse::<f64>()
                        .map_err(|e| anyhow!("{hn} {}: {e}", c[cn]))
                };
                Ok((c[cn].clone(), [num(hx)?, num(hy)?], num(cw)?))
            })
            .collect::<Result<_>>()?
    };
    // The hills' tops and one view from each (`[forest] hill_views`, since 2026-12-31): no tree
    // of the forest within `top_m` of a hill's middle; a level line from an eye `eye_m` over the
    // middle toward the valley's middle, `length_m` long, a ride of the forest where it runs
    // less than the rides' room over the ground (within `half_m`), and no tree of any rule
    // whose top comes within `room_m` of it, as the kept sight lines are.
    struct HillView {
        e: [f64; 3],
        d: P,
    }
    let hv = |k: &str| v.f64(&["forest", "hill_views", k]);
    let (top_m, view_half, view_room, view_len) =
        (hv("top_m")?, hv("half_m")?, hv("room_m")?, hv("length_m")?);
    let ride_room = v.f64(&["forest", "ride_room_m"])?;
    let toward = {
        let t = v.f64s(&["forest", "hill_views", "toward_m"])?;
        [t[0], t[1]]
    };
    let views: Vec<HillView> = hills
        .iter()
        .map(|(_, mid, _)| {
            let (dx, dy) = (toward[0] - mid[0], toward[1] - mid[1]);
            let l = dx.hypot(dy);
            Ok(HillView {
                e: [mid[0], mid[1], gz(mid[0], mid[1]) + hv("eye_m")?],
                d: [dx / l, dy / l],
            })
        })
        .collect::<Result<_>>()?;
    // Whether a point lies within a view's half width where its line runs less than `room` over
    // the ground there raised by `top`.
    let in_view = |x: f64, y: f64, top: f64, room: f64| {
        views.iter().any(|w| {
            let (rx, ry) = (x - w.e[0], y - w.e[1]);
            let along = rx * w.d[0] + ry * w.d[1];
            (0.0..=view_len).contains(&along)
                && (-rx * w.d[1] + ry * w.d[0]).abs() <= view_half
                && w.e[2] - (gz(x, y) + top) < room
        })
    };
    let on_top = |x: f64, y: f64| hills.iter().any(|(_, mid, _)| dist(*mid, [x, y]) < top_m);
    // In the forest (`[forest]`, TB-207): no clearing, margin or ride (the ground's tag and
    // slope are the keep's), no hill's top or view.
    let in_wood = |x: f64, y: f64| {
        forest.site(x, y, gz(x, y)) == Site::Forest
            && !on_top(x, y)
            && !in_view(x, y, 0.0, ride_room)
    };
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
        // And every thing placed by a table (`dressing.csv`, `buildings.csv`; since TB-208:
        // the Green's Oak stood on the market's cart and sacks).
        for r in super::dressing::rows(v)?
            .into_iter()
            .chain(super::dressing::buildings(v)?)
        {
            let p = [r.at[0] / 32.0, r.at[1] / 32.0];
            places
                .entry(((p[0] / 16.0).floor() as i64, (p[1] / 16.0).floor() as i64))
                .or_default()
                .push(p);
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
    let ha = raster.hectares(g);
    let tf = |k: &str| v.f64(&["forest", "trees", k]);
    let fmix = |k: &str| mix(v, &["trees", "forest", k], &models);
    let (floor_mix, wet_mix, high_mix) = (fmix("floor")?, fmix("wet")?, fmix("high")?);
    let (old_mix, old_wet_mix, dead_mix, edge_tree_mix) =
        (fmix("old")?, fmix("old_wet")?, fmix("dead")?, fmix("edge")?);
    let (wet_m, high_m, rock_rise, rock_m) = (
        tf("wet_m")?,
        tf("high_m")?,
        tf("rock_deg")?.to_radians().tan(),
        tf("rock_m")?,
    );
    // The site at a point, its thresholds moved by a draw `j` (0..1) so that no kind changes
    // along a line: 0 the floor, 1 wet, 2 high ground or rock.
    let site = |x: f64, y: f64, j: f64| -> u8 {
        let Some(k) = raster.at(g, x, y) else {
            return 0;
        };
        let f = 0.7 + 0.6 * j;
        if raster.to_water[k] < wet_m * f {
            1
        } else if gz(x, y) > high_m + 20.0 * (j - 0.5)
            || raster.rise[k] > rock_rise * f
            || raster.to_face[k] < rock_m * f
        {
            2
        } else {
            0
        }
    };
    // Trunks that stand (their origins, by buckets of 8 m), for the spacing.
    let mut stood: std::collections::HashMap<(i64, i64), Vec<P>> = Default::default();
    let bucket = |p: P| ((p[0] / 8.0).floor() as i64, (p[1] / 8.0).floor() as i64);
    let near = |stood: &std::collections::HashMap<(i64, i64), Vec<P>>, p: P, r: f64| {
        let (bx, by) = bucket(p);
        let n = (r / 8.0).ceil() as i64;
        (-n..=n).any(|a| {
            (-n..=n).any(|b| {
                stood
                    .get(&(bx + a, by + b))
                    .is_some_and(|l| l.iter().any(|q| dist(*q, p) < r))
            })
        })
    };
    // The giants by their table (`[forest] giants`), first: the forest keeps off their crowns.
    let mut giants: Vec<(P, f64)> = Vec::new();
    // Each giant's trunk and height, for its ring.
    let mut giant_at: Vec<(P, f64)> = Vec::new();
    let (mut left_giants, mut moved_giants, mut off_tops) = (Vec::new(), Vec::new(), Vec::new());
    {
        // The hills' middles and the bearings their walked sides face (`[relief] hills`' table):
        // a giant whose place lies on a hill's top stands off it toward the rock side, so that
        // the walked top and its view stay the climber's (`[forest] giants` off_top, TB-208).
        let (giant_top_m, brink_m) = (
            v.f64(&["forest", "giants", "top_m"])?,
            v.f64(&["forest", "giants", "brink_m"])?,
        );

        let name = v.str(&["forest", "giants", "table"])?;
        let path = v.dir.join(name);
        let text = std::fs::read_to_string(&path)
            .map_err(|e| anyhow!("reading {}: {e}", path.display()))?;
        let mut lines = text.lines();
        let head = super::dressing::cells(lines.next().unwrap_or_default());
        let col = |k: &str| {
            head.iter()
                .position(|h| h == k)
                .ok_or_else(|| anyhow!("{name} has no column {k}"))
        };
        let (ck, cx, cy, cc, cm, cs) = (
            col("key")?,
            col("x_m")?,
            col("y_m")?,
            col("clear_m")?,
            col("model")?,
            col("scale")?,
        );
        for l in lines.filter(|l| !l.trim().is_empty()) {
            let c = super::dressing::cells(l);
            let num = |k: usize| {
                c[k].trim()
                    .parse::<f64>()
                    .map_err(|e| anyhow!("{name} {}: {e}", c[ck]))
            };
            let (x, y, clear, sc) = (num(cx)?, num(cy)?, num(cc)?, num(cs)?);
            let m = models
                .iter()
                .position(|mm| mm.key == c[cm])
                .ok_or_else(|| anyhow!("{name} {}: no model {}", c[ck], c[cm]))?;
            let mut yaw = 360.0 * draw(0x4749_414e, (x * 32.0) as i64, (y * 32.0) as i64)[0];
            let free = |p: P| {
                keep.ok(p[0], p[1], false, true)
                    && !by_place(p[0], p[1])
                    && !forest.low_wood(p[0], p[1], gz(p[0], p[1]))
            };
            // Off a hill's top: along the bearing opposite its walked side, the farthest free
            // point within `brink_m` before the keep fails (the rock side's brink), its crown
            // turned to hang out over the rock side.
            let (mut x, mut y) = (x, y);
            if let Some((hill, mid, walk)) = hills
                .iter()
                .find(|(_, mid, _)| dist(*mid, [x, y]) < giant_top_m)
            {
                let a = (walk + 180.0).to_radians();
                let mut best = None;
                for k in 1..=brink_m as i64 {
                    let p = [mid[0] + k as f64 * a.cos(), mid[1] + k as f64 * a.sin()];
                    if !keep.ok(p[0], p[1], false, true) {
                        break;
                    }
                    if free(p) {
                        best = Some(p);
                    }
                }
                if let Some(p) = best {
                    off_tops.push(format!(
                        "{} {:.0} m off {hill}'s middle",
                        c[ck],
                        dist(p, *mid)
                    ));
                    [x, y] = p;
                    let cu = models[m].crown_u;
                    yaw = (a.to_degrees() - cu[1].atan2(cu[0]).to_degrees()).rem_euclid(360.0);
                }
            }
            let (tx, ty) = (x, y);
            // Its place, or the nearest free one within 20 m (rings of 2 m, 16 bearings).
            let spot = (0..=10).find_map(|ring| {
                let r = 2.0 * f64::from(ring);
                (0..if ring == 0 { 1 } else { 16 }).find_map(|k| {
                    let a = std::f64::consts::TAU * f64::from(k) / 16.0;
                    let p = [x + r * a.cos(), y + r * a.sin()];
                    free(p).then_some(p)
                })
            });
            let Some([x, y]) = spot else {
                left_giants.push(format!("{} (no free ground within 20 m)", c[ck]));
                continue;
            };
            if (x, y) != (tx, ty) {
                moved_giants.push(format!("{} {:.0} m", c[ck], dist([x, y], [tx, ty])));
            }
            let crown = models[m].crown_at([x, y], sc, yaw);
            giants.push((crown, (models[m].crown_m * sc / 2.0).max(clear)));
            giant_at.push(([x, y], models[m].height_m * sc));
            stood.entry(bucket([x, y])).or_default().push([x, y]);
            put("giant", m, [x, y], sc, yaw);
        }
    }
    let by_giant = |p: P| giants.iter().any(|(c, r)| dist(*c, p) < *r);
    // A giant's ring (`[forest] giants` ring_heights, ring_over): within so many of its heights
    // of its trunk no tree of the forest taller than that share of it, so that its whole shape
    // stands over the wood round it.
    // The ring widens into a wedge toward the valley's middle (`wedge_heights` of the giant's
    // height long, `wedge_deg` either side of the bearing to `[forest] hill_views` toward_m):
    // seen from the valley's floor, a giant on a hill shows its trunk over its hill's own wood.
    let gv = |k: &str| v.f64(&["forest", "giants", k]);
    let (ring_k, ring_over, wedge_k, wedge_cos) = (
        gv("ring_heights")?,
        gv("ring_over")?,
        gv("wedge_heights")?,
        gv("wedge_deg")?.to_radians().cos(),
    );
    let in_ring = |g: P, gh: f64, p: P| {
        let d = dist(g, p);
        if d < ring_k * gh {
            return true;
        }
        if d >= wedge_k * gh {
            return false;
        }
        let (tx, ty) = (toward[0] - g[0], toward[1] - g[1]);
        ((p[0] - g[0]) * tx + (p[1] - g[1]) * ty) / (d * tx.hypot(ty)) >= wedge_cos
    };
    // And no tree of the forest whose top would stand in a hill's view (drawn elsewhere, so
    // that the counts hold).
    let too_tall = |p: P, h: f64| {
        giant_at
            .iter()
            .any(|(g, gh)| h > ring_over * gh && in_ring(*g, *gh, p))
            || in_view(p[0], p[1], h, view_room)
    };
    // The forest's candidates (TB-208): one a cell of `cell_m`, by the woods' seed.
    struct Cand {
        at: P,
        c: f64,
        u: [f64; 4],
        cell: (i64, i64),
        age: super::forest::Age,
    }
    let cell = tf("cell_m")?;
    let mut cands: Vec<Cand> = Vec::new();
    grid(&fb, cell, |i, j| {
        let [a, b, c, d] = draw(ws, i, j);
        let (x, y) = (
            cell * (i as f64 + 1.0 / 7.0 + 5.0 / 7.0 * a),
            cell * (j as f64 + 1.0 / 7.0 + 5.0 / 7.0 * b),
        );
        if !in_wood(x, y) || !keep.ok(x, y, true, false) || by_place(x, y) || by_face(x, y) {
            return;
        }
        if by_giant([x, y]) {
            return;
        }
        let e = draw(ws + 3, i, j);
        cands.push(Cand {
            at: [x, y],
            c: forest.clump(x, y),
            u: [c, d, e[0], e[1]],
            cell: (i, j),
            age: forest.age(x, y),
        });
    });
    // A weighted draw without return: the candidates by ln(u) / w, highest first.
    let order = |w: &dyn Fn(&Cand) -> f64, u: usize| -> Vec<usize> {
        let mut keyed: Vec<(f64, usize)> = cands
            .iter()
            .enumerate()
            .filter_map(|(k, cd)| {
                let wt = w(cd);
                (wt > 0.0).then(|| (cd.u[u].max(1e-12).ln() / wt, k))
            })
            .collect();
        keyed.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        keyed.into_iter().map(|(_, k)| k).collect()
    };
    let mut taken = vec![false; cands.len()];
    // Three sizes side by side (TB-261, `[forest] ages`): a young stand has no old tree and its
    // ordinary trees low, close and many; an old grove takes the old trees first, closer
    // together, over fewer ordinary trees at the top of their range; grown wood what is left.
    use super::forest::Age;
    let ta = |k: &str| v.f64(&["forest", "ages", k]);
    let (grove_first, grove_apart, young_first, young_apart, young_scale, grove_ord, grove_scale) = (
        ta("grove_first")?,
        ta("grove_old_apart_m")?,
        ta("young_first")?,
        ta("young_apart")?,
        ta("young_scale")?,
        ta("grove_ordinary")?,
        ta("grove_scale")?,
    );
    // The old trees.
    let (n_old, old_apart, old_face) = (
        (tf("old_ha")? * ha).round() as usize,
        tf("old_apart_m")?,
        tf("old_face_m")?,
    );
    let mut old_crowns: Vec<P> = Vec::new();
    let mut old_at: std::collections::HashMap<(i64, i64), Vec<P>> = Default::default();
    let old_w = |cd: &Cand| match cd.age {
        Age::Young => 0.0,
        Age::Grown => 0.25 + 0.75 * cd.c,
        Age::Old => grove_first * (0.25 + 0.75 * cd.c),
    };
    for k in order(&old_w, 2) {
        if old_crowns.len() >= n_old {
            break;
        }
        let cd = &cands[k];
        let [x, y] = cd.at;
        let st = site(x, y, cd.u[3]);
        if st == 2 || forest.low_wood(x, y, gz(x, y)) {
            continue;
        }
        if raster
            .at(g, x, y)
            .is_none_or(|r| raster.to_face[r] <= old_face)
        {
            continue;
        }
        let list = if st == 1 { &old_wet_mix } else { &old_mix };
        let (m, sc) = pick(list, ws + 5, cd.cell.0, cd.cell.1);
        let yaw = 360.0 * cd.u[1];
        let crown = models[m].crown_at(cd.at, sc, yaw);
        let apart_here = if cd.age == Age::Old {
            grove_apart
        } else {
            old_apart
        };
        if old_crowns.iter().any(|c| dist(*c, crown) < apart_here)
            || by_giant(crown)
            || too_tall(cd.at, models[m].height_m * sc)
        {
            continue;
        }
        old_crowns.push(crown);
        old_at.entry(bucket(cd.at)).or_default().push(cd.at);
        stood.entry(bucket(cd.at)).or_default().push(cd.at);
        taken[k] = true;
        put("forest old", m, cd.at, sc, yaw);
    }
    // The ordinary trees.
    let (n_ord, apart, under_old) = (
        (tf("ordinary_ha")? * ha).round() as usize,
        tf("apart_m")?,
        tf("under_old_m")?,
    );
    let mut n = 0;
    let ord_w = |cd: &Cand| match cd.age {
        Age::Young => young_first * cd.c,
        Age::Grown => cd.c,
        Age::Old => grove_ord * cd.c,
    };
    for k in order(&ord_w, 0) {
        if n >= n_ord {
            break;
        }
        let cd = &cands[k];
        let apart_here = if cd.age == Age::Young {
            apart * young_apart
        } else {
            apart
        };
        if taken[k] || near(&stood, cd.at, apart_here) || near(&old_at, cd.at, under_old) {
            continue;
        }
        let list = match site(cd.at[0], cd.at[1], cd.u[3]) {
            1 => &wet_mix,
            2 => &high_mix,
            _ => &floor_mix,
        };
        let (m, sc) = pick(list, ws, cd.cell.0, cd.cell.1);
        let sc = match cd.age {
            Age::Young => sc * young_scale,
            Age::Grown => sc,
            Age::Old => sc * grove_scale,
        };
        if too_tall(cd.at, models[m].height_m * sc) {
            continue;
        }
        stood.entry(bucket(cd.at)).or_default().push(cd.at);
        taken[k] = true;
        n += 1;
        put("forest", m, cd.at, sc, 360.0 * ((cd.u[0] + cd.u[1]) % 1.0));
    }
    // The dead trunks: a snag standing, or a log lying along the slope's contour on gentle
    // ground.
    let (n_dead, dead_apart, log_rise) = (
        (tf("dead_ha")? * ha).round() as usize,
        tf("dead_apart_m")?,
        tf("log_deg")?.to_radians().tan(),
    );
    let (snag, log) = (model("snag"), model("log_fallen"));
    let rise_at = |p: P| raster.at(g, p[0], p[1]).map_or(0.0, |r| raster.rise[r]);
    let mut n = 0;
    for k in order(&|cd| 0.4 + 2.0 * rise_at(cd.at), 3) {
        if n >= n_dead {
            break;
        }
        let cd = &cands[k];
        if taken[k] || near(&stood, cd.at, dead_apart) {
            continue;
        }
        let [x, y] = cd.at;
        let (mut m, sc) = pick(&dead_mix, ws + 9, cd.cell.0, cd.cell.1);
        if rise_at(cd.at) >= log_rise {
            m = snag;
        }
        if too_tall(cd.at, models[m].height_m * sc) {
            continue;
        }
        let yaw = if m == log {
            let (gx, gy) = (
                gz(x + 2.0, y) - gz(x - 2.0, y),
                gz(x, y + 2.0) - gz(x, y - 2.0),
            );
            if gx.hypot(gy) > 0.05 {
                gy.atan2(gx).to_degrees() + 90.0
            } else {
                360.0 * cd.u[1]
            }
        } else {
            360.0 * cd.u[1]
        };
        stood.entry(bucket(cd.at)).or_default().push(cd.at);
        taken[k] = true;
        n += 1;
        put("forest dead", m, cd.at, sc, yaw.rem_euclid(360.0));
    }
    // The edge band (the count's): the young trees and the bushes within `[forest] edge
    // width_m` inside the forest's edge, a tree a cell of 7 m kept by 0.7 (the leaning edge
    // tree turned so its crown hangs out of the wood; a birch with one or two more beside it;
    // a young broadleaf), a bush a cell of 5 m kept by 0.9, then thinned at one chance along
    // the whole edge to `[forest] edge.most`: every candidate's own draw, the lowest kept.
    let (most_trees, most_bushes) = (
        v.f64(&["forest", "edge", "most_trees"])? as usize,
        v.f64(&["forest", "edge", "most_bushes"])? as usize,
    );
    let (edge_tree, birch) = (model("edge_tree"), model("birch"));
    let lean = {
        let c = models[edge_tree].crown_u;
        c[1].atan2(c[0]).to_degrees()
    };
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
        let ok = |x: f64, y: f64| {
            to_edge(x, y) <= edge_m
                && in_wood(x, y)
                && keep.ok(x, y, true, false)
                && !by_place(x, y)
                && !by_face(x, y)
                && !by_giant([x, y])
        };
        if !ok(x, y) {
            return;
        }
        let (m, sc) = pick(&edge_tree_mix, es, i, j);
        if too_tall([x, y], models[m].height_m * sc) {
            return;
        }
        let u = draw(es + 7, i, j)[0];
        let mut yaw = 360.0 * d;
        if m == edge_tree
            && let Some(o) = raster.at(g, x, y).and_then(|k| raster.outward(k))
        {
            yaw = (o[1].atan2(o[0]).to_degrees() - lean).rem_euclid(360.0);
        }
        let tree = |m: usize, at: P, sc: f64, yaw: f64| Tree {
            rule: "forest edge".to_string(),
            model: m,
            at,
            scale: sc,
            yaw,
        };
        band.push((u, tree(m, [x, y], sc, yaw)));
        if m == birch {
            let [e0, e1, e2, e3] = draw(es + 11, i, j);
            for t in 0..(1 + (2.0 * e3) as usize) {
                let ang = std::f64::consts::TAU * (e0 + t as f64 * 0.37);
                let r = 2.5 + 2.0 * e1;
                let at = [x + r * ang.cos(), y + r * ang.sin()];
                let k = sc * (0.85 + 0.2 * e2);
                if ok(at[0], at[1]) && !too_tall(at, models[birch].height_m * k) {
                    band.push((u, tree(birch, at, k, 360.0 * e2)));
                }
            }
        }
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
        if by_place(x, y) || by_face(x, y) || by_giant([x, y]) {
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
    // Thinned at one chance each, the trees to `most_trees`, the bushes to `most_bushes`.
    for (rule, most) in [("forest edge", most_trees), ("edge bushes", most_bushes)] {
        let mut us: Vec<f64> = band
            .iter()
            .filter(|(_, t)| t.rule == rule)
            .map(|(u, _)| *u)
            .collect();
        if us.len() > most {
            us.sort_by(f64::total_cmp);
            let cut = us[most];
            band.retain(|(u, t)| t.rule != rule || *u < cut);
        }
    }
    let band_kept = band.len();
    let most = most_trees + most_bushes;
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
        for (at, scale, yaw) in precinct_orchard(v, &|x, y| keep.ok(x, y, false, true))? {
            put("precinct orchard", fruit, at, scale, yaw);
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
        let top = m.height_m * t.scale;
        !forest.blocks(t.at[0], t.at[1], gz(t.at[0], t.at[1]), top)
            && (t.rule == "giant" || !in_view(t.at[0], t.at[1], top, view_room))
    });
    let in_rides = before - out.len();
    let mut by_rule: std::collections::BTreeMap<&str, usize> = Default::default();
    for t in &out {
        *by_rule.entry(t.rule.as_str()).or_default() += 1;
    }
    let mut said = vec![format!(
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
    if !left_giants.is_empty() {
        said.push(format!("the giants left out: {}", left_giants.join(", ")));
    }
    if !off_tops.is_empty() {
        said.push(format!(
            "the giants set off their hills' tops toward the rock side: {}",
            off_tops.join(", ")
        ));
    }
    if !moved_giants.is_empty() {
        said.push(format!(
            "the giants moved off a thing placed there: {}",
            moved_giants.join(", ")
        ));
    }
    Ok(Trees {
        models,
        trees: out,
        said,
    })
}

/// A tree's trunk box (metres) and its top (units over the origin), its rule scale times the
/// model's lowest box at rule scale 1, turned by its yaw, the top its highest box's; none for
/// a model without one.
pub fn trunk_box(m: &Model, t: &Tree) -> Option<(Footprint, f64)> {
    let tb = m.trunk?;
    Some((footprint(&[tb[0], tb[1], tb[2], tb[3]], t), tb[4] * t.scale))
}

/// A box's footprint (x0, x1, y0, y1 at rule scale 1, placed units) for a tree, in metres.
fn footprint(b: &[f64; 4], t: &Tree) -> Footprint {
    let k = t.scale;
    let (s, c) = t.yaw.to_radians().sin_cos();
    let (mx, my) = (
        (b[0] + b[1]) / 2.0 * k / 32.0,
        (b[2] + b[3]) / 2.0 * k / 32.0,
    );
    Footprint {
        c: [t.at[0] + mx * c - my * s, t.at[1] + mx * s + my * c],
        hl: (b[1] - b[0]) / 2.0 * k / 32.0,
        hw: (b[3] - b[2]) / 2.0 * k / 32.0,
        cos: c,
        sin: s,
    }
}

/// Every box of a tree's trunk: its footprint (metres), its foot and top (units over the
/// origin).
pub fn trunk_boxes(m: &Model, t: &Tree) -> Vec<(Footprint, f64, f64)> {
    m.boxes
        .iter()
        .map(|b| {
            (
                footprint(&[b[0], b[1], b[2], b[3]], t),
                b[4] * t.scale,
                b[5] * t.scale,
            )
        })
        .collect()
}

/// The instances and trunks' solids of the valley's trees: each at its model's placed scale
/// (`stored` times the rule's), its origin at the lowest ground under its trunk's lowest box
/// (quarter units), each box of its trunk a solid (a bush's a clip box).
pub fn place(
    t: &Trees,
    surf: &Surface,
    model_base: u8,
) -> Result<(Vec<Instance>, Vec<gm_land::Solid>)> {
    let (mut inst, mut solids) = (Vec::new(), Vec::new());
    for tr in &t.trees {
        let m = &t.models[tr.model];
        let placed = m.stored * tr.scale;
        let boxes = trunk_boxes(m, tr);
        // The lowest ground under the boxes that stand on it (a fallen log's two).
        let lo = boxes
            .iter()
            .filter(|(_, foot, _)| *foot == 0.0)
            .map(|(fp, _, _)| {
                surf.under(
                    fp.c[0],
                    fp.c[1],
                    2.0 * fp.hl,
                    2.0 * fp.hw,
                    fp.sin.atan2(fp.cos),
                )
                .0
            })
            .reduce(f64::min)
            .unwrap_or_else(|| surf.under(tr.at[0], tr.at[1], 0.5, 0.5, 0.0).0);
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
        let base = z / 4.0;
        for (fp, foot, top) in boxes {
            let mut s = gm_land::make::block(
                [fp.c[0] * 32.0, fp.c[1] * 32.0],
                [fp.hl * 32.0, fp.hw * 32.0],
                fp.sin.atan2(fp.cos).to_degrees(),
                base + foot,
                base + top,
            )?;
            s.clip = m.clip;
            solids.push(s);
        }
    }
    Ok((inst, solids))
}

/// The points the strewn things keep off (`strewn::strew`'s trees): each tree's origin, and
/// for a trunk whose box on the ground reaches more than 2 m from it (an old tree, a giant, a
/// fallen log) its corners and middle too, so that no rock lies in it.
pub fn spots(t: &Trees) -> Vec<P> {
    let mut out = Vec::with_capacity(t.trees.len());
    for tr in &t.trees {
        out.push(tr.at);
        for (fp, foot, _) in trunk_boxes(&t.models[tr.model], tr) {
            let corners: Vec<P> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .map(|(a, b)| {
                    let (u, w) = (a * fp.hl, b * fp.hw);
                    [
                        fp.c[0] + u * fp.cos - w * fp.sin,
                        fp.c[1] + u * fp.sin + w * fp.cos,
                    ]
                })
                .collect();
            if foot == 0.0 && corners.iter().any(|c| dist(*c, tr.at) > 2.0) {
                out.extend(corners);
                out.push(fp.c);
            }
        }
    }
    out
}

/// The distance from `p` to the segment a..b (metres).
pub fn to_segment(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dist(p, [a[0] + t * dx, a[1] + t * dy])
}

/// Whether `p` stands in the sight from `eye` to the target's two ends `a` and `b`: inside
/// the triangle they make, or within `margin` metres of its two sides from the eye.
pub fn in_sight(p: P, eye: P, a: P, b: P, margin: f64) -> bool {
    let side = |u: P, w: P| (w[0] - u[0]) * (p[1] - u[1]) - (w[1] - u[1]) * (p[0] - u[0]);
    let (s1, s2, s3) = (side(eye, a), side(a, b), side(b, eye));
    let inside = (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0);
    inside || to_segment(p, eye, a) <= margin || to_segment(p, eye, b) <= margin
}

/// The sights the precinct's orchard leaves open (`[scatter] precinct_orchard` `sights`: each an
/// eye and a target's two ends, metres).
pub fn orchard_sights(v: &Valley) -> Result<Vec<[P; 3]>> {
    v.list(&["scatter", "precinct_orchard", "sights"])?
        .iter()
        .map(|s| {
            let n: Vec<f64> = s
                .as_array()
                .map(|a| a.iter().filter_map(super::num).collect())
                .unwrap_or_default();
            if n.len() != 6 {
                return Err(anyhow!(
                    "[scatter] precinct_orchard: a sight is six numbers"
                ));
            }
            Ok([[n[0], n[1]], [n[2], n[3]], [n[4], n[5]]])
        })
        .collect()
}

/// The precinct's orchard (board card TB-287, 2027-01-01; `[scatter] precinct_orchard`): rows
/// parallel to the way from the court to the church, between two of its points, at the rule's
/// offsets (+ to the way's left, the north-west), a place every `every_m` along from half that
/// in; a place is kept where the trees' keep (`ok`) lets it stand, outside the keep-outs (the
/// training ground's terraces), outside every sight the rule keeps open and, where the valley
/// draws the worn track to the cloister (`[court_ways] track_m`, TB-338, drawn after the
/// orchard), more than `track_off_m` off the track's line (2027-01-02: a trunk stood 0.76 m
/// from it, inside its half width). Each: its place,
/// its scale (1 + 0.2 d0 of the rule's draw at the place), its yaw (360 d1).
pub fn precinct_orchard(v: &Valley, ok: &dyn Fn(f64, f64) -> bool) -> Result<Vec<(P, f64, f64)>> {
    fn key(k: &str) -> [&str; 3] {
        ["scatter", "precinct_orchard", k]
    }
    let seed = v
        .param(&key("seed"))?
        .as_integer()
        .ok_or_else(|| anyhow!("[scatter] precinct_orchard's seed"))? as u64;
    let way = v.str(&key("way"))?;
    let pts = v.pts(&["roads", way, "points_m"])?;
    let (from, to) = (v.pt(&key("from_m"))?, v.pt(&key("to_m"))?);
    let at = |q: P| pts.iter().position(|p| dist(*p, q) < 1e-6);
    let (i0, i1) = match (at(from), at(to)) {
        (Some(a), Some(b)) if a < b => (a, b),
        _ => {
            return Err(anyhow!(
                "[scatter] precinct_orchard: from_m and to_m are not points of {way}, in order"
            ));
        }
    };
    let line = &pts[i0..=i1];
    let offsets = v.f64s(&key("offsets_m"))?;
    let every = v.f64(&key("every_m"))?;
    let margin = v.f64(&key("sight_margin_m"))?;
    let sights = orchard_sights(v)?;
    let outs: Vec<Vec<f64>> = v
        .list(&key("keep_out"))?
        .iter()
        .map(|k| {
            k.as_array()
                .map(|a| a.iter().filter_map(super::num).collect())
                .unwrap_or_default()
        })
        .collect();
    let track: Vec<P> = if v.params.contains_key("court_ways") {
        v.pts(&["court_ways", "track_m"])?
    } else {
        Vec::new()
    };
    let track_off = if track.is_empty() {
        0.0
    } else {
        v.f64(&key("track_off_m"))?
    };
    let off_track = |p: P| {
        track
            .windows(2)
            .all(|w| to_segment(p, w[0], w[1]) > track_off)
    };
    let lengths: Vec<f64> = line.windows(2).map(|w| dist(w[0], w[1])).collect();
    let total: f64 = lengths.iter().sum();
    let mut out = Vec::new();
    let steps = (total / every).floor() as usize;
    for k in 0..steps {
        let s = every * (k as f64 + 0.5);
        let (mut acc, mut seg) = (0.0, 0);
        while seg + 1 < lengths.len() && s > acc + lengths[seg] {
            acc += lengths[seg];
            seg += 1;
        }
        let (a, b, l) = (line[seg], line[seg + 1], lengths[seg]);
        let t = (s - acc) / l;
        let (ux, uy) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
        let c = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
        for o in &offsets {
            let p = [c[0] - o * uy, c[1] + o * ux];
            let out_of = outs.iter().any(|k| {
                k.len() == 5
                    && p[0] >= k[0] - k[4]
                    && p[0] <= k[2] + k[4]
                    && p[1] >= k[1] - k[4]
                    && p[1] <= k[3] + k[4]
            });
            if out_of
                || sights
                    .iter()
                    .any(|[e, a, b]| in_sight(p, *e, *a, *b, margin))
                || !off_track(p)
                || !ok(p[0], p[1])
            {
                continue;
            }
            let [d0, d1, ..] = draw(seed, p[0].round() as i64, p[1].round() as i64);
            out.push((p, 1.0 + 0.2 * d0, 360.0 * d1));
        }
    }
    Ok(out)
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
/// or the ferns; since 2027-01-01, TB-209, the forest's old trees, birches, firs and edge trees
/// too, not the giants, whose crowns stand 40 to 50 m over a wood of 15).
const CROWNS: [&str; 12] = [
    "oak",
    "oak_b",
    "broadleaf",
    "broadleaf_b",
    "pine_c",
    "alder",
    "orchard_tree",
    "oak_old",
    "ash_old",
    "birch",
    "fir",
    "edge_tree",
];

/// The forest's rules whose trees make its own shell outside the five woods of before (TB-209).
const FOREST_RULES: [&str; 3] = ["forest", "forest old", "forest edge"];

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
    // The five woods of before, each its shell; then the forest outside them (TB-209), its
    // cells those no wood's shell has.
    let woods = ["wood.04", "wood.05", "wood.06", "wood.07", "wood.08"];
    let polys = woods
        .iter()
        .map(|w| inp.pts(w))
        .collect::<Result<Vec<_>>>()?;
    let mut taken: BTreeSet<(i64, i64)> = BTreeSet::new();
    for (k, w) in woods.iter().chain(["forest"].iter()).enumerate() {
        let list: Vec<&Tree> = t
            .trees
            .iter()
            .filter(|tr| {
                tr.rule != "understorey"
                    && CROWNS.contains(&t.models[tr.model].key.as_str())
                    && match polys.get(k) {
                        Some(poly) => in_poly(poly, tr.at[0], tr.at[1]),
                        None => {
                            FOREST_RULES.contains(&tr.rule.as_str())
                                && !polys.iter().any(|p| in_poly(p, tr.at[0], tr.at[1]))
                        }
                    }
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
        if polys.get(k).is_none() {
            cells.retain(|c| !taken.contains(c));
        }
        taken.extend(cells.iter().copied());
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
