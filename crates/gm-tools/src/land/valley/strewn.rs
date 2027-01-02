//! The valley's strewn things (study W14, `dressing-rules.toml` as the valley's `[dressing]`;
//! docs/WORLD.md 16): rocks on the slopes, in the woods and on the meadows, the ground cover
//! of the meadows, the woods, the banks and the verges, haystacks in the fields and rows of
//! vines on the terraces, each rule as the designer's `dressing14.mjs` runs it, as the trees'
//! rules are run: a grid of `cell_m` over the valley's bounds, a cell drawn as a tree's
//! (`surface::draw`), kept by `chance`, placed by its draw, its model and scale by a second
//! draw, and kept off what the rules' words keep it off (the constants below, named so). A
//! thing is an instance of its model, its foot at the lowest ground under its model's bounds,
//! and what of it stops a body a solid as the placed things' are (`dressing::stand`). Since
//! 2027-01-02 (TB-288) the house's fields (`[fields]`, `fields.rs`): the grid rules leave their
//! plots alone, and their rows and things stand by the fields' own rule, within its reach.

use std::collections::{BTreeMap, HashMap};

use anyhow::{Result, anyhow, bail};

use super::super::geom::{Indexed, P, SegIndex};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::Inputs;
use super::super::surface::{Surface, draw};
use super::Valley;
use super::dressing::{Row, model};
use super::ground::{ValleyGround, tag};
use super::kinds::ValleyKinds;
use super::things::{Footprint, upoint};
use super::trees::mark;
use crate::scenery;

/// "off every solid and 3 m" (the rules' words).
const OFF_SOLID_M: f64 = 3.0;
/// "every piece's hole and 4 m".
const OFF_PIECE_M: f64 = 4.0;
/// "every placed thing (dressing.csv) and 2 m": the designer's box of 6 m about each row.
const PLACED_BOX_M: f64 = 6.0;
const OFF_PLACED_M: f64 = 2.0;
/// "the water and 2 m": a node of the cell or of its neighbours under water within 2 m of its
/// ground; the banks' rule keeps only off the water standing 5 cm over the cell's node.
const OFF_WATER_M: f64 = 2.0;
const BANK_WATER_M: f64 = 0.05;
/// "a way's formation and 3 m (a verge: off the way's half and 0.6 m)".
const OFF_WAY_M: f64 = 3.0;
const OFF_HALF_M: f64 = 0.6;
/// How far from a way's line the ways' index finds it (the reference's 14 m).
const WAY_REACH_M: f64 = 14.0;
/// "a tree's foot by the rule's largest model's reach at its largest scale and 1.6 m".
const OFF_TREE_M: f64 = 1.6;
/// The vineyards' words: "from 2 m up the terrace every 2.5 m to 14 m, a row every 4.5 m along
/// the stretch (2.5 m from its ends)", "off every solid, a way's formation and 2 m, a tree's
/// foot and 3.6 m"; a stretch shorter than 5 m holds none (the designer's).
const VINE_FIRST_M: f64 = 2.0;
const VINE_UP_M: f64 = 2.5;
const VINE_DEPTH_M: f64 = 14.0;
const VINE_ALONG_M: f64 = 4.5;
const VINE_END_M: f64 = 2.5;
const VINE_SHORTEST_M: f64 = 5.0;
const VINE_OFF_WAY_M: f64 = 2.0;
const VINE_OFF_TREE_M: f64 = 3.6;
const VINE_WORDS: [&str; 3] = [
    "from 2 m up the terrace every 2.5 m to 14 m, a row every 4.5 m along the stretch (2.5 m \
     from its ends)",
    "a way's formation and 2 m",
    "a tree's foot and 3.6 m",
];

/// How far a strewn thing is drawn (`TileData::within_m`, metres): the ground cover (the
/// `detail` models) within 60 m and what stands (rocks, haystacks, vines) within 400 m, the
/// distances the designer's own renderer drew them to in W14's pictures. Without a reach the
/// client draws a model that has no crown to its crown band's end, 2.4 km.
pub const COVER_WITHIN_M: u16 = 60;
pub const STANDING_WITHIN_M: u16 = 400;

/// A thing strewn by a rule: the rule, its model, where (metres), its yaw (degrees), its scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub rule: String,
    pub model: String,
    pub at: P,
    pub yaw: f64,
    pub scale: f64,
    /// Its foot's height (units): the lowest ground under its model's bounds.
    pub z: f64,
    /// How far it is drawn (metres), where its rule says (the fields'); else by its model's
    /// tier, `COVER_WITHIN_M` or `STANDING_WITHIN_M`.
    pub reach_m: Option<u16>,
}

/// The strewn things' count by rule and model, as `dressing-strewn.csv` has them.
pub type Counts = BTreeMap<(String, String), usize>;

/// A rule on a grid (`[dressing]`'s rows but the vineyards).
struct Rule {
    name: String,
    seed: u64,
    cell: f64,
    chance: f64,
    kinds: Vec<String>,
    steep: [f64; 2],
    detail: bool,
    water_ok: bool,
    road_ok: bool,
    terrace: Option<i64>,
    /// Model, share, least and largest scale.
    models: Vec<(String, f64, f64, f64)>,
}

fn rules(v: &Valley) -> Result<(Vec<Rule>, Option<String>)> {
    let table = v
        .param(&["dressing"])?
        .as_table()
        .ok_or_else(|| anyhow!("the valley's [dressing] is not a table"))?;
    let mut out = Vec::new();
    let mut vines = None;
    for (name, r) in table {
        let num = |k: &str| {
            r.get(k)
                .and_then(super::num)
                .ok_or_else(|| anyhow!("[dressing] {name}: no {k}"))
        };
        if let Some(words) = r.get("rows").and_then(|w| w.as_str()) {
            for w in VINE_WORDS {
                if !words.contains(w) {
                    bail!("[dressing] {name}'s rows no longer say {w:?}: read them again");
                }
            }
            if r.get("model").and_then(|m| m.as_str()) != Some("vine_row") {
                bail!("[dressing] {name}: its model is not vine_row");
            }
            vines = Some(name.clone());
            continue;
        }
        let list = |k: &str| r.get(k).and_then(|l| l.as_array());
        let kinds = list("kinds")
            .ok_or_else(|| anyhow!("[dressing] {name}: no kinds"))?
            .iter()
            .filter_map(|k| k.as_str().map(str::to_string))
            .collect();
        let steep = list("steep_deg")
            .and_then(|s| Some([super::num(s.first()?)?, super::num(s.get(1)?)?]))
            .ok_or_else(|| anyhow!("[dressing] {name}: no steep_deg"))?;
        let models = list("models")
            .ok_or_else(|| anyhow!("[dressing] {name}: no models"))?
            .iter()
            .map(|m| {
                let a = m.as_array()?;
                Some((
                    a.first()?.as_str()?.to_string(),
                    super::num(a.get(1)?)?,
                    super::num(a.get(2)?)?,
                    super::num(a.get(3)?)?,
                ))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| anyhow!("[dressing] {name}: a model's row"))?;
        let flag = |k: &str| r.get(k).and_then(|b| b.as_bool()).unwrap_or(false);
        out.push(Rule {
            name: name.clone(),
            seed: r
                .get("seed")
                .and_then(|s| s.as_integer())
                .ok_or_else(|| anyhow!("[dressing] {name}: no seed"))? as u64,
            cell: num("cell_m")?,
            chance: num("chance")?,
            kinds,
            steep,
            detail: flag("detail"),
            water_ok: flag("water_ok"),
            road_ok: flag("road_ok"),
            terrace: r.get("terrace_k_mod_3").and_then(|t| t.as_integer()),
            models,
        });
    }
    Ok((out, vines))
}

/// What the strewn things keep off, and what they are decided by.
pub struct Land<'a> {
    pub inp: &'a Inputs,
    pub g: &'a Ground,
    pub h: &'a Heights,
    pub vg: &'a ValleyGround,
    /// Each node's water level (NaN dry), the valley's.
    pub water: &'a [f32],
    /// The valley's bodies of water as the land holds them (`water::bodies`).
    pub waters: &'a [gm_land::regions::Water],
    /// The land's solids that are not the table's (the weirs' sills): a thing is not strewn in
    /// one, and may stand beside it.
    pub sills: &'a [gm_land::Solid],
    pub kinds: &'a ValleyKinds,
}

/// What the rules strewed: the things the land keeps, their count by rule and model, the
/// count the rules drew before the land's own facts were asked (the designer's table's), and
/// how many of those were left out and why.
pub struct Strewn {
    pub things: Vec<Thing>,
    pub kept: Counts,
    pub drawn: Counts,
    pub left: BTreeMap<&'static str, usize>,
}

/// The valley's strewn things by its rules, kept off the table's solids (`footprints`), the
/// pieces, the placed things (`rows`), the water, the ways and the trees (`trees`, where each
/// stands). Then, in the order of what stands (rocks, haystacks, vines) before the ground
/// cover, a thing whose footprint meets one kept before it, stands in a weir's sill (not in
/// the designer's table, so not kept 3 m off) or in the water as the land holds it, is left
/// out: the check's own tests (`dressing::check`), so that the land passes it.
pub fn strew(
    v: &Valley,
    at: &Land,
    footprints: &[Footprint],
    pieces: &[super::PieceAt],
    rows: &[Row],
    trees: &[P],
    table: &scenery::Table,
) -> Result<Strewn> {
    let (g, h, vg) = (at.g, at.h, at.vg);
    let s = &g.sheet;
    let (rules, vines) = rules(v)?;
    let fields = super::fields::Fields::of(v)?;
    let cells = (s.w - 1) * (s.h - 1);
    let mut mask = vec![false; cells];
    for fp in footprints {
        mark(s, fp, OFF_SOLID_M, &mut mask);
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
        mark(s, &fp, OFF_PIECE_M, &mut mask);
    }
    for r in rows {
        let fp = Footprint {
            c: [r.at[0] / 32.0, r.at[1] / 32.0],
            hl: PLACED_BOX_M / 2.0,
            hw: PLACED_BOX_M / 2.0,
            cos: 1.0,
            sin: 0.0,
        };
        mark(s, &fp, OFF_PLACED_M, &mut mask);
    }
    let ways = SegIndex::new(
        vg.ways
            .iter()
            .map(|w| Indexed {
                pts: w.pts.clone(),
                s: w.s.clone(),
                reach: WAY_REACH_M,
            })
            .collect(),
    );
    let mut buckets: HashMap<(i64, i64), Vec<P>> = HashMap::new();
    for t in trees {
        buckets
            .entry(((t[0] / 8.0).floor() as i64, (t[1] / 8.0).floor() as i64))
            .or_default()
            .push(*t);
    }
    let near_tree = |x: f64, y: f64, d: f64| {
        let (bx, by) = ((x / 8.0).floor() as i64, (y / 8.0).floor() as i64);
        (-1..=1).any(|a| {
            (-1..=1).any(|b| {
                buckets
                    .get(&(bx + a, by + b))
                    .is_some_and(|l| l.iter().any(|t| (t[0] - x).hypot(t[1] - y) < d))
            })
        })
    };
    let key_of = |k: u8| at.inp.palette.get(usize::from(k)).map(|c| c.key.as_str());
    let terrace_k = |n: usize| {
        ((g.natural[n] - v.f64(&["terraces", "base_m"]).unwrap_or(0.0))
            / v.f64(&["terraces", "step_m"]).unwrap_or(1.0))
        .floor() as i64
    };
    let steep = |i: usize, j: usize| {
        let n = s.idx(i, j);
        let q = |k: usize| f64::from(h.q[k]) / 128.0;
        let (h00, h10, h01, h11) = (q(n), q(n + 1), q(n + s.w), q(n + s.w + 1));
        let a = (h00 - h10).hypot(h10 - h11);
        let b = (h01 - h11).hypot(h00 - h01);
        (a.max(b) / s.step).atan().to_degrees()
    };
    // The valley's bounds: its nodes every 16 m.
    let (mut x0, mut x1, mut y0, mut y1) = (1e9f64, -1e9f64, 1e9f64, -1e9f64);
    for j in (0..s.h).step_by(4) {
        for i in (0..s.w).step_by(4) {
            if g.zone[s.idx(i, j)] == vg.mv {
                let (x, y) = (s.x(i), s.y(j));
                (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
            }
        }
    }
    let reach = |key: &str| -> Result<f64> {
        let r = model(table, key)?;
        Ok(r.mins
            .iter()
            .chain(&r.maxs[..2])
            .map(|v| f64::from(v.abs()))
            .fold(0.0, f64::max)
            / 32.0)
    };
    let mut out = Vec::new();
    let mut counts = Counts::new();
    for rule in &rules {
        let c = rule.cell;
        let mut largest = 0.0f64;
        for m in &rule.models {
            largest = largest.max(reach(&m.0)? * m.3);
        }
        let off_tree = largest + OFF_TREE_M;
        for i in (x0 / c).floor() as i64..=(x1 / c).floor() as i64 {
            for j in (y0 / c).floor() as i64..=(y1 / c).floor() as i64 {
                let [d0, d1, d2, d3] = draw(rule.seed, i, j);
                if d2 >= rule.chance {
                    continue;
                }
                let x = c * i as f64 + 0.1 * c + 0.8 * c * d0;
                let y = c * j as f64 + 0.1 * c + 0.8 * c * d1;
                let ci = ((x - s.x0) / s.step).floor() as i64;
                let cj = ((y - s.y0) / s.step).floor() as i64;
                if ci < 1 || cj < 1 || ci >= s.w as i64 - 2 || cj >= s.h as i64 - 2 {
                    continue;
                }
                let (ci, cj) = (ci as usize, cj as usize);
                let n = s.idx(ci, cj);
                if g.zone[n] != vg.mv {
                    continue;
                }
                // A field's plot is its own rows' (TB-288).
                if fields.as_ref().is_some_and(|f| f.plot_at([x, y]).is_some()) {
                    continue;
                }
                let kind = key_of(at.kinds.of(g, vg, h, ci, cj)).unwrap_or_default();
                if !rule.kinds.iter().any(|k| k == kind) {
                    continue;
                }
                if rule.terrace.is_some_and(|t| terrace_k(n) % 3 != t) {
                    continue;
                }
                if !rule.water_ok
                    && !rule.road_ok
                    && ![0, tag::FILL, tag::TERRACE, tag::RELIEF].contains(&g.tag[n])
                {
                    continue;
                }
                let st = steep(ci, cj);
                if st < rule.steep[0] || st > rule.steep[1] {
                    continue;
                }
                if mask[cj * (s.w - 1) + ci] {
                    continue;
                }
                let wet = |m: usize, by: f64| {
                    let wl = at.water[m];
                    !wl.is_nan() && f64::from(wl) > f64::from(h.q[m]) / 128.0 + by
                };
                if !rule.water_ok {
                    let near = [(0i64, 0i64), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)]
                        .iter()
                        .any(|(a, b)| {
                            wet(
                                s.idx((ci as i64 + a) as usize, (cj as i64 + b) as usize),
                                -OFF_WATER_M,
                            )
                        });
                    if near {
                        continue;
                    }
                } else if wet(n, BANK_WATER_M) {
                    continue;
                }
                let on_way = ways.query(x, y).iter().any(|q| {
                    let w = &vg.ways[q.line];
                    if rule.road_ok {
                        q.d <= w.half + OFF_HALF_M
                    } else {
                        q.d <= w.a + OFF_WAY_M
                    }
                });
                if on_way {
                    continue;
                }
                if !rule.detail && at.kinds.in_camp(x, y) {
                    continue;
                }
                if near_tree(x, y, off_tree) {
                    continue;
                }
                let [m0, m1, _, _] = draw(rule.seed + 1, i, j);
                let mut acc = 0.0;
                let mut pick = &rule.models[rule.models.len() - 1];
                for m in &rule.models {
                    acc += m.1;
                    if m0 < acc {
                        pick = m;
                        break;
                    }
                }
                *counts
                    .entry((rule.name.clone(), pick.0.clone()))
                    .or_default() += 1;
                out.push(Thing {
                    rule: rule.name.clone(),
                    model: pick.0.clone(),
                    at: [x, y],
                    yaw: 360.0 * d3,
                    scale: pick.2 + (pick.3 - pick.2) * m1,
                    z: 0.0,
                    reach_m: None,
                });
            }
        }
    }
    // The vineyards: every terrace whose index is 1 mod 3 is vines, rows parallel to each
    // terrace wall's stretch below it, up the slope.
    if let Some(name) = vines {
        let surf = |x: f64, y: f64| {
            let (fx, fy) = ((x - s.x0) / s.step, (y - s.y0) / s.step);
            let (i, j) = (fx.floor(), fy.floor());
            let (u, w) = (fx - i, fy - j);
            let n = s.idx(i as usize, j as usize);
            let q = |k: usize| f64::from(h.q[k]);
            let (h00, h10, h01, h11) = (q(n), q(n + 1), q(n + s.w), q(n + s.w + 1));
            (if u >= w {
                h00 + (h10 - h00) * u + (h11 - h10) * w
            } else {
                h00 + (h11 - h01) * u + (h01 - h00) * w
            }) / 128.0
        };
        let field = at
            .inp
            .palette
            .iter()
            .position(|c| c.key == "bo_field")
            .ok_or_else(|| anyhow!("the palette has no bo_field"))? as u8;
        for r in v.boxes()? {
            if !r.get("thing")?.starts_with("terrace wall")
                || r.get("from_u")?.trim().is_empty()
                || r.get("to_u")?.trim().is_empty()
            {
                continue;
            }
            let (a, b) = (upoint(&r, "from_u")?, upoint(&r, "to_u")?);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]) / 32.0;
            if l < VINE_SHORTEST_M {
                continue;
            }
            let (tx, ty) = ((b[0] - a[0]) / 32.0 / l, (b[1] - a[1]) / 32.0 / l);
            let (mut nx, mut ny) = (-ty, tx);
            let (mx, my) = ((a[0] + b[0]) / 2.0 / 32.0, (a[1] + b[1]) / 2.0 / 32.0);
            if surf(mx + nx * 4.0, my + ny * 4.0) < surf(mx - nx * 4.0, my - ny * 4.0) {
                (nx, ny) = (-nx, -ny);
            }
            let mut off = VINE_FIRST_M;
            while off <= VINE_DEPTH_M {
                let mut sv = VINE_END_M;
                while sv <= l - VINE_END_M {
                    let x = a[0] / 32.0 + tx * sv + nx * off;
                    let y = a[1] / 32.0 + ty * sv + ny * off;
                    sv += VINE_ALONG_M;
                    let ci = ((x - s.x0) / s.step).floor() as usize;
                    let cj = ((y - s.y0) / s.step).floor() as usize;
                    let n = s.idx(ci, cj);
                    if g.zone[n] != vg.mv
                        || at.kinds.of(g, vg, h, ci, cj) != field
                        || terrace_k(n) % 3 != 1
                        || mask[cj * (s.w - 1) + ci]
                    {
                        continue;
                    }
                    if ways
                        .query(x, y)
                        .iter()
                        .any(|q| q.d <= vg.ways[q.line].a + VINE_OFF_WAY_M)
                    {
                        continue;
                    }
                    if near_tree(x, y, VINE_OFF_TREE_M) {
                        continue;
                    }
                    *counts
                        .entry((name.clone(), "vine_row".to_string()))
                        .or_default() += 1;
                    out.push(Thing {
                        rule: name.clone(),
                        model: "vine_row".to_string(),
                        at: [x, y],
                        yaw: ty.atan2(tx).to_degrees() - 90.0,
                        scale: 1.0,
                        z: 0.0,
                        reach_m: None,
                    });
                }
                off += VINE_UP_M;
            }
        }
    }
    // The house's fields (TB-288): each plot's things where the table says, then its rows, a
    // spot kept where its cell is still the plot's kind, off every solid and 3 m, every piece
    // and 4 m, every placed thing, a way's formation and 2 m and a tree's foot and 3.6 m (the
    // vineyards' keep-offs); every one drawn within the table's reach.
    if let Some(f) = &fields {
        let kind_of = |key: &str| {
            at.inp
                .palette
                .iter()
                .position(|c| c.key == key)
                .map(|k| k as u8)
                .ok_or_else(|| anyhow!("[fields]: the palette has no {key}"))
        };
        for t in &f.things {
            *counts
                .entry((format!("fields {}", t.plot), t.model.clone()))
                .or_default() += 1;
            out.push(Thing {
                rule: format!("fields {}", t.plot),
                model: t.model.clone(),
                at: t.at,
                yaw: t.yaw,
                scale: 1.0,
                z: 0.0,
                reach_m: Some(f.reach_m),
            });
        }
        for r in &f.rows {
            let plot = f
                .plots
                .iter()
                .find(|p| p.key == r.plot)
                .ok_or_else(|| anyhow!("[fields]: no plot {}", r.plot))?;
            let want = kind_of(&plot.kind)?;
            let swathe = plot
                .swathes
                .as_ref()
                .map(|w| kind_of(&w.kind))
                .transpose()?;
            let rule = format!("fields {}", r.plot);
            for spot in r.spots() {
                let (mut x, mut y, mut yaw) = (spot.at[0], spot.at[1], spot.yaw);
                if let Some(seed) = r.seed {
                    let [d0, d1, _, d3] = draw(seed, spot.cell.0, spot.cell.1);
                    let (sn, c) = (yaw + 90.0).to_radians().sin_cos();
                    let (u, w) = ((2.0 * d0 - 1.0) * r.jitter, (2.0 * d1 - 1.0) * r.jitter);
                    (x, y) = (x + u * c - w * sn, y + u * sn + w * c);
                    yaw = 360.0 * d3;
                }
                let ci = ((x - s.x0) / s.step).floor();
                let cj = ((y - s.y0) / s.step).floor();
                if ci < 1.0 || cj < 1.0 || ci >= (s.w - 2) as f64 || cj >= (s.h - 2) as f64 {
                    continue;
                }
                let (ci, cj) = (ci as usize, cj as usize);
                let n = s.idx(ci, cj);
                let kind = at.kinds.of(g, vg, h, ci, cj);
                if g.zone[n] != vg.mv
                    || (kind != want && Some(kind) != swathe)
                    || mask[cj * (s.w - 1) + ci]
                {
                    continue;
                }
                if ways
                    .query(x, y)
                    .iter()
                    .any(|q| q.d <= vg.ways[q.line].a + VINE_OFF_WAY_M)
                    || near_tree(x, y, VINE_OFF_TREE_M)
                {
                    continue;
                }
                *counts.entry((rule.clone(), r.model.clone())).or_default() += 1;
                out.push(Thing {
                    rule: rule.clone(),
                    model: r.model.clone(),
                    at: [x, y],
                    yaw,
                    scale: 1.0,
                    z: 0.0,
                    reach_m: Some(f.reach_m),
                });
            }
        }
    }
    // The land's own facts: what stands first, then the ground cover; each thing's foot.
    let surf = Surface::new(&g.sheet, h);
    let water_ok: Vec<&str> = rules
        .iter()
        .filter(|r| r.water_ok)
        .map(|r| r.name.as_str())
        .collect();
    let mut order: Vec<usize> = (0..out.len()).collect();
    let detail = |t: &Thing| model(table, &t.model).is_ok_and(|r| r.tier == scenery::Tier::Detail);
    order.sort_by_key(|&k| (detail(&out[k]), k));
    let mut grid = super::dressing::Grid::default();
    let mut keep = vec![false; out.len()];
    let mut left: BTreeMap<&'static str, usize> = BTreeMap::new();
    for k in order {
        let row = model(table, &out[k].model)?;
        out[k].z = foot(&out[k], row, &surf)[2];
        let t = &out[k];
        let boxes = super::dressing::foot(row);
        let place = [t.at[0] * 32.0, t.at[1] * 32.0, t.z];
        let ps = super::dressing::samples(&boxes, place, t.yaw, t.scale, 3.0);
        let mut meets = false;
        for p in &ps {
            grid.near(p, |_| meets = true);
        }
        if meets {
            *left
                .entry("its footprint meets a thing strewn before it")
                .or_default() += 1;
            continue;
        }
        if super::dressing::samples(&boxes, place, t.yaw, t.scale, 2.0)
            .iter()
            .any(|p| at.sills.iter().any(|s| super::dressing::inside(s, p)))
        {
            *left.entry("it stands in a weir's sill").or_default() += 1;
            continue;
        }
        if !water_ok.contains(&t.rule.as_str()) {
            let wet = super::dressing::samples(&boxes, place, t.yaw, t.scale, 0.0)
                .iter()
                .any(|p| {
                    gm_land::regions::water_at(at.waters, p[0] as f32, p[1] as f32).is_some_and(
                        |w| {
                            f64::from(w.level) > surf.quarters(p[0] / 32.0, p[1] / 32.0) / 4.0 + 1.6
                        },
                    )
                });
            if wet {
                *left
                    .entry("it stands in the water as the land holds it")
                    .or_default() += 1;
                continue;
            }
        }
        for p in ps {
            grid.add(p, k);
        }
        keep[k] = true;
    }
    let mut kept = Counts::new();
    let things: Vec<Thing> = out
        .into_iter()
        .zip(keep)
        .filter_map(|(t, k)| k.then_some(t))
        .collect();
    for t in &things {
        *kept.entry((t.rule.clone(), t.model.clone())).or_default() += 1;
    }
    Ok(Strewn {
        things,
        kept,
        drawn: counts,
        left,
    })
}

/// A strewn thing's foot (units): its place at the lowest ground under its model's bounds,
/// scaled and turned (a rock on a slope sinks into it on the high side, as a tree's trunk).
pub fn foot(t: &Thing, row: &scenery::Row, surf: &Surface) -> [f64; 3] {
    let k = t.scale;
    let (sn, c) = t.yaw.to_radians().sin_cos();
    let mid = [
        f64::from(row.mins[0] + row.maxs[0]) / 2.0 * k / 32.0,
        f64::from(row.mins[1] + row.maxs[1]) / 2.0 * k / 32.0,
    ];
    let (lo, _) = surf.under(
        t.at[0] + mid[0] * c - mid[1] * sn,
        t.at[1] + mid[0] * sn + mid[1] * c,
        f64::from(row.maxs[0] - row.mins[0]) * k / 32.0,
        f64::from(row.maxs[1] - row.mins[1]) * k / 32.0,
        t.yaw.to_radians(),
    );
    [t.at[0] * 32.0, t.at[1] * 32.0, (lo / 4.0).floor()]
}
