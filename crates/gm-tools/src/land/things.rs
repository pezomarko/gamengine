//! What stands on the ground (study W5 sections 4, 6 and 1.3): the City's wall, towers,
//! gates, houses and landmarks, Quarry Hills' crane, portal and rocks, the woods' trees, the
//! test's edge and the colliders of the places' props, each a solid with its paints.
//!
//! Derived here by W5's rules (its reference's `derive.mjs`, `things.mjs`, `finish.mjs`):
//! the wall's stretches, the houses, the castle's curtain, the Arena's ring, the rocks, the
//! field wall and its gates, the trees. Read from the designer's tables, box for box: the
//! towers, the shut gates and the water gates (`wall.csv`), the Bell Tower, the well, the
//! castle's towers and keep, the three civic buildings, the South Bridge, the Great Crane
//! and the tunnel's portal (`landmarks.csv`). Where W5 lays boxes overlapping past a joint
//! (the wall, the castle, the Arena, the field wall), they are mitred stretches instead
//! (docs/WORLD.md 2.2: overlapping boxes hold a body at the outside of a turn).

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use anyhow::{Context, Result, anyhow, bail};
use gm_bsp::Entity;
use gm_land::file::{Instance, Look};
use gm_land::make::{self, Lattice, Ridge};
use gm_land::{Solid, SolidError};

use super::geom::{Indexed, P, SegIndex, arcs, bounds, dist, in_poly, point_at};
use super::ground::Ground;
use super::inputs::{Inputs, points};
use super::surface::{Surface, draw, js_round, unit, units};
use crate::scenery;

/// A solid with its paints and what it is (for the counts).
#[derive(Clone, Debug)]
pub struct Placed {
    pub solid: Solid,
    pub look: Look,
    pub kind: &'static str,
    /// The distance in metres beyond which alone it is drawn (`TileData::beyond_m`): 0 at
    /// every distance; a box a building's model stands over, the model's reach.
    pub beyond_m: u16,
}

/// What stands on the land.
#[derive(Default)]
pub struct Things {
    pub solids: Vec<Placed>,
    pub instances: Vec<Instance>,
    /// Each instance's reach in metres (`TileData::within_m`): none, or one an instance.
    pub within_m: Vec<u16>,
    /// The models the instances index.
    pub models: Vec<String>,
    /// What the builder measured, to be said (the first build's barriers).
    pub notes: Vec<String>,
}

/// A barrier's rule (the architect's, 2026-12-24; docs/WORLD.md 15): its top at least 96
/// units over the highest ground a body can walk within 12 m of it, on the zone's side and
/// along it (so no joint leaves a step to its top). W5 1.3's 80 units over the ground under
/// the wall forgot the crouch in a jump (gm-core's 57.5 units over the floor at 64 ticks a
/// second), ground rising away from the wall, and the next stretch's ground where it climbs.
const BARRIER_CLEAR_U: f64 = 96.0;
const BARRIER_REACH_M: f64 = 12.0;

/// The test edge's gates by a running jump with its climb (2026-12-26, package K4; the tester's
/// finding TW4: at the West Pass gate a body running up the hump before it carries about 99
/// u/s of climb into its jump and its feet came within 5.9 units of the leaves' top). A gate's
/// posts and leaves, and the stretches beside it, stand a body's worth, 32 units, over the
/// highest feet of a jump at a run (320 u/s, 270 up, gravity 800, the tuck's 14) from any floor
/// within 40 m, the climb of the floor towards the gate (its slope times the run) added to the
/// jump.
const GATE_BODY_U: f64 = 32.0;
const GATE_JUMP_FROM_M: f64 = 40.0;
const GATE_NEAR_M: f64 = 12.0 + 4.25;
const RUN_U_S: f64 = 320.0;

/// The paint the colliders of models are given: a solid painted so is not drawn, its model
/// is (a trunk under its tree, a sign post, a portcullis's bay).
pub const UNSEEN: &str = "unseen";

/// The palette's index of each key, `UNSEEN` the last.
pub struct Paints(BTreeMap<String, u8>);

impl Paints {
    pub fn new(inp: &Inputs) -> Paints {
        let mut m: BTreeMap<String, u8> = inp
            .palette
            .iter()
            .enumerate()
            .map(|(k, c)| (c.key.clone(), k as u8))
            .collect();
        m.insert(UNSEEN.to_string(), inp.palette.len() as u8);
        Paints(m)
    }

    pub fn of(&self, key: &str) -> Result<u8> {
        self.0
            .get(key)
            .copied()
            .ok_or_else(|| anyhow!("the palette has no colour {key}"))
    }

    fn look(&self, walls: &str, roof: &str) -> Result<Look> {
        Ok(Look {
            walls: self.of(walls)?,
            roof: self.of(roof)?,
        })
    }
}

/// One row of a designer's table, by its columns.
#[derive(Clone)]
pub struct Row(BTreeMap<String, String>);

impl Row {
    pub fn get(&self, k: &str) -> Result<&str> {
        self.0
            .get(k)
            .map(String::as_str)
            .ok_or_else(|| anyhow!("no column {k}"))
    }

    pub fn num(&self, k: &str) -> Result<f64> {
        self.get(k)?
            .trim()
            .parse::<f64>()
            .with_context(|| format!("column {k}"))
    }

    /// The row with a cell set (the open Narrows' leaves, made from its shut gate's row).
    pub fn with(&self, k: &str, v: String) -> Row {
        let mut r = self.0.clone();
        r.insert(k.to_string(), v);
        Row(r)
    }
}

/// A table of the designer's: comma-separated, a header row, no quoted commas.
fn table(inp: &Inputs, name: &str) -> Result<Vec<Row>> {
    table_in(&inp.dir, name)
}

/// A table of the designer's in a directory.
pub fn table_in(dir: &std::path::Path, name: &str) -> Result<Vec<Row>> {
    let path = dir.join(name);
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("{name} is empty"))?
        .split(',')
        .map(str::to_string)
        .collect();
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let cells: Vec<&str> = l.split(',').collect();
            if cells.len() != head.len() {
                bail!("{name}: {l:?} has {} cells of {}", cells.len(), head.len());
            }
            Ok(Row(head
                .iter()
                .cloned()
                .zip(cells.iter().map(|c| c.to_string()))
                .collect()))
        })
        .collect()
}

/// A box of a designer's table as a solid: its middle and size in units, its yaw, its foot
/// and top.
fn table_box(r: &Row) -> Result<Solid> {
    let (cx, cy) = (r.num("cx")?, r.num("cy")?);
    let half = [r.num("len")? / 2.0, r.num("wid")? / 2.0];
    Ok(make::block(
        [cx, cy],
        half,
        r.num("yaw")?,
        r.num("z0")?,
        r.num("z1")?,
    )?)
}

/// The left normal of a direction.
fn left(d: P) -> P {
    [-d[1], d[0]]
}

fn unit_dir(a: P, b: P) -> P {
    let l = dist(a, b);
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}

/// A line of points moved `by` metres to its left (negative: right), its joints mitred as
/// `make::wall`'s are: the line of a parapet beside a wall.
fn offset(points: &[P], by: f64, closed: bool) -> Vec<P> {
    let n = points.len();
    (0..n)
        .map(|k| {
            let along = |j: usize| unit_dir(points[j], points[(j + 1) % n]);
            let m = if !closed && k == 0 {
                left(along(0))
            } else if !closed && k == n - 1 {
                left(along(n - 2))
            } else {
                let (a, b) = (left(along((k + n - 1) % n)), left(along(k)));
                let s = 1.0 + a[0] * b[0] + a[1] * b[1];
                [(a[0] + b[0]) / s, (a[1] + b[1]) / s]
            };
            [points[k][0] + by * m[0], points[k][1] + by * m[1]]
        })
        .collect()
}

fn to_units(p: &[P]) -> Vec<[f64; 2]> {
    p.iter().map(|q| [q[0] * 32.0, q[1] * 32.0]).collect()
}

/// The builder: the inputs, the ground and the paints.
pub struct Builder<'a> {
    /// Whether the City's East, South and West Gates stand as their pieces (the six zones'
    /// builds, W8 13): their shut boxes go and the wall runs into their towers as the North
    /// Gate's.
    pub gates_pieced: bool,
    pub inp: &'a Inputs,
    pub g: &'a Ground,
    pub surf: Surface<'a>,
    pub paints: &'a Paints,
    pub out: Things,
}

impl Builder<'_> {
    pub fn put(&mut self, kind: &'static str, solid: Solid, walls: &str, roof: &str) -> Result<()> {
        let look = self.paints.look(walls, roof)?;
        self.out.solids.push(Placed {
            solid,
            look,
            kind,
            beyond_m: 0,
        });
        Ok(())
    }

    fn put_all(
        &mut self,
        kind: &'static str,
        solids: Result<Vec<Solid>, SolidError>,
        paint: &str,
    ) -> Result<()> {
        for s in solids? {
            self.put(kind, s, paint, paint)?;
        }
        Ok(())
    }

    /// The City's wall (W5 4.1): its stretches as long as they can be up to 48 m while the
    /// curve stays within 0.5 m of them and the ground changes 1.5 m at most, between the
    /// gaps of the gates; mitred; 12 m to the walk over the ground at a stretch's middle, 4 m
    /// thick, the parapet a second mitred wall on its outer edge. At each gate the wall runs
    /// on into the gate's tower (the stretch from 2 m inside the tower to the gap's end):
    /// the shut gates' towers stand 6 to 18 m from their middle, so a wall that stopped at
    /// the gap, 32 m out, left 14 m open beside each; at the North Gate the same stretch is
    /// the piece's stub (W5 5.2).
    pub fn wall(&mut self) -> Result<()> {
        let inp = self.inp;
        let wall = inp.pts("wall")?;
        let ws = arcs(&wall);
        let wl = ws[ws.len() - 1];
        let nearest_s = |p: P| {
            let (mut best, mut bs) = (f64::INFINITY, 0.0);
            for (k, q) in wall.iter().enumerate() {
                let d = dist(*q, p);
                if d < best {
                    best = d;
                    bs = ws[k];
                }
            }
            bs
        };
        let at = |sv: f64| point_at(&wall, &ws, sv.rem_euclid(wl));
        let gate_half = inp.f64(&["city", "wall", "gaps", "gate_half_m"])?;
        let water_half = inp.f64(&["city", "wall", "gaps", "water_gate_half_m"])?;
        let chord = |k: &str| inp.f64(&["city", "wall", "chord", k]);
        let (longest, sagitta, change, shortest) = (
            chord("max_length_u")? / 32.0,
            chord("max_sagitta_u")? / 32.0,
            chord("max_ground_change_u")? / 32.0,
            chord("shortest_u")? / 32.0,
        );
        let half = inp.f64(&["city", "wall", "thickness_u"])? / 2.0;
        let walk = inp.f64(&["city", "wall", "walk_over_ground_u"])?;
        let parapet_t = inp.f64(&["city", "wall", "parapet", "thickness_u"])?;
        let parapet_h = inp.f64(&["city", "wall", "parapet", "height_u"])?;
        // A cut of the wall: a gate's or a water gate's place along it, its gap, and how far
        // from its middle the wall runs on into its tower (none for a water gate, whose
        // towers stand over the gap's end).
        struct Cut {
            s: f64,
            half: f64,
            into: Option<f64>,
        }
        let mut cuts = Vec::new();
        for g in inp.plan["city"]["wall"]["gates"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no gates"))?
        {
            let p = points(
                &serde_json::Value::Array(vec![g["at"]["m"].clone()]),
                "gate",
            )?[0];
            // 2 m inside the tower: the North Gate's (the piece's) reaches 16 m from the
            // middle, a shut gate's 18 m (12 m out, 12 m long).
            let into = if g["name"] == "North Gate" || self.gates_pieced {
                16.0 - 2.0
            } else {
                12.0 + 6.0 - 2.0
            };
            cuts.push(Cut {
                s: nearest_s(p),
                half: gate_half,
                into: Some(into),
            });
        }
        for g in inp.plan["city"]["wall"]["water_gates"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no water gates"))?
        {
            let p = points(
                &serde_json::Value::Array(vec![g["at"]["m"].clone()]),
                "water gate",
            )?[0];
            cuts.push(Cut {
                s: nearest_s(p),
                half: water_half,
                into: None,
            });
        }
        cuts.sort_by(|a, b| a.s.total_cmp(&b.s));
        let city_c = [20.1, -9.0];
        for c in 0..cuts.len() {
            let (from, to) = (&cuts[c], &cuts[(c + 1) % cuts.len()]);
            let a = from.s + from.half;
            let b0 = to.s - to.half;
            let b = if b0 > a { b0 } else { b0 + wl };
            let mut ends = vec![a];
            let mut s0 = a;
            while s0 < b - 0.01 {
                let mut best = s0;
                let mut st = 1.0;
                while st <= longest && s0 + st <= b + 1e-9 {
                    let s1 = b.min(s0 + st);
                    let (pa, pb) = (at(s0), at(s1));
                    let l = dist(pa, pb);
                    let (mut sag, mut glo, mut ghi) = (0.0f64, f64::INFINITY, f64::NEG_INFINITY);
                    for t in 0..=8 {
                        let sv = s0 + (s1 - s0) * f64::from(t) / 8.0;
                        let p = at(sv);
                        let (lx, ly) = (pb[0] - pa[0], pb[1] - pa[1]);
                        let d = ((p[0] - pa[0]) * ly - (p[1] - pa[1]) * lx).abs()
                            / if l == 0.0 { 1.0 } else { l };
                        sag = sag.max(d);
                        let gg = self.surf.metres(p[0], p[1]);
                        glo = glo.min(gg);
                        ghi = ghi.max(gg);
                    }
                    if sag > sagitta || ghi - glo > change {
                        break;
                    }
                    best = s1;
                    if s1 >= b {
                        break;
                    }
                    st += 1.0;
                }
                if best == s0 {
                    best = b.min(s0 + 1.0);
                }
                if b - best < shortest {
                    best = b;
                }
                ends.push(best);
                s0 = best;
            }
            let mut line: Vec<P> = Vec::new();
            if let Some(into) = from.into {
                line.push(at(from.s + into));
            }
            line.extend(ends.iter().map(|&sv| at(sv)));
            if let Some(into) = to.into {
                line.push(at(to.s - into));
            }
            // Each stretch's foot and walk, as the reference's chord's; its walk at least the
            // barrier's rule over the ground either side of it.
            let heights: Vec<(f64, f64)> = line
                .windows(2)
                .map(|ab| {
                    let (pa, pb) = (ab[0], ab[1]);
                    let m = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
                    let yaw = (pb[1] - pa[1]).atan2(pb[0] - pa[0]);
                    let (lo, _) = self.surf.under(m[0], m[1], dist(pa, pb) + 2.0, 4.0, yaw);
                    let top = js_round(self.surf.quarters(m[0], m[1]) / 4.0) + walk;
                    (
                        (lo / 4.0).floor() - 32.0,
                        top.max(self.barrier_top_from(pa, pb, None, half / 32.0)),
                    )
                })
                .collect();
            self.put_all(
                "wall",
                make::wall(&to_units(&line), half, &heights),
                "bo_curtain",
            )?;
            // The parapet: on the side away from the City's middle.
            let (pa, pb) = (line[0], line[1]);
            let m = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
            let n = left(unit_dir(pa, pb));
            let side = if (m[0] - city_c[0]) * n[0] + (m[1] - city_c[1]) * n[1] < 0.0 {
                -1.0
            } else {
                1.0
            };
            let by = side * (half - parapet_t / 2.0) / 32.0;
            let rail: Vec<(f64, f64)> = heights.iter().map(|&(_, t)| (t, t + parapet_h)).collect();
            self.put_all(
                "parapet",
                make::wall(&to_units(&offset(&line, by, false)), parapet_t / 2.0, &rail),
                "bo_curtain",
            )?;
        }
        Ok(())
    }

    /// The towers, the shut gates and the water gates of `wall.csv`, box for box.
    pub fn wall_boxes(&mut self) -> Result<()> {
        for r in table(self.inp, "wall.csv")? {
            let kind = match r.get("kind")? {
                "wall" | "parapet" => continue,
                "tower" | "corner tower" => "tower",
                "gate tower" | "gate block" | "gate panel" if self.gates_pieced => continue,
                "gate tower" | "gate block" | "gate panel" => "shut gate",
                "water gate tower" | "water gate arch" => "water gate",
                other => bail!("wall.csv: a box of kind {other}"),
            };
            let colour = r.get("colour")?.to_string();
            let mut b = table_box(&r)?;
            // By the barrier's rule: the top over the ground a body walks within 12 m of the
            // box, the foot 32 units under the ground under it (but the water gate's arch,
            // which spans the river).
            let (cx, cy, len, wid, yaw) = (
                r.num("cx")? / 32.0,
                r.num("cy")? / 32.0,
                r.num("len")? / 32.0,
                r.num("wid")? / 32.0,
                r.num("yaw")?.to_radians(),
            );
            let (s, c) = yaw.sin_cos();
            let (pa, pb) = (
                [cx - c * len / 2.0, cy - s * len / 2.0],
                [cx + c * len / 2.0, cy + s * len / 2.0],
            );
            let top = self.barrier_top_from(pa, pb, None, wid / 2.0);
            let at = f64::from(b.at[2]);
            if top > at + f64::from(b.top) / 4.0 {
                b.top = ((top - at) * 4.0).round() as i32;
            }
            if r.get("kind")? != "water gate arch" {
                let (lo, _) = self.surf.under(cx, cy, len, wid, yaw);
                let foot = (lo / 4.0).floor() - 32.0;
                if foot < at + f64::from(b.base) / 4.0 {
                    b.base = ((foot - at) * 4.0).round() as i32;
                }
            }
            b.check()?;
            self.put(kind, b, &colour, &colour)?;
        }
        Ok(())
    }

    /// The barrier's rule for a stretch from `a` to `b` (metres) `half` metres thick either
    /// side of its line: its top in units over the highest ground a body walks within 12 m of
    /// its sides, on `side` (none: either side).
    fn barrier_top_from(&self, a: P, b: P, side: Option<P>, half: f64) -> f64 {
        self.surf
            .walkable_high(a, b, side, BARRIER_REACH_M + half)
            .map_or(f64::NEG_INFINITY, |h| h.ceil() + BARRIER_CLEAR_U)
    }

    /// The highest feet a running jump with its climb brings over the segment from `a` to `b`
    /// (metres), from any floor within `GATE_JUMP_FROM_M`, a body's worth over them (units).
    fn gate_top(&self, a: P, b: P) -> f64 {
        let s = self.surf.sheet;
        let r = GATE_JUMP_FROM_M;
        let (i0, i1) = (
            ((a[0].min(b[0]) - r - s.x0) / s.step).floor().max(0.0) as usize,
            ((a[0].max(b[0]) + r - s.x0) / s.step).ceil().max(0.0) as usize,
        );
        let (j0, j1) = (
            ((a[1].min(b[1]) - r - s.y0) / s.step).floor().max(0.0) as usize,
            ((a[1].max(b[1]) + r - s.y0) / s.step).ceil().max(0.0) as usize,
        );
        let d = [b[0] - a[0], b[1] - a[1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
        let per = 4.0 * s.step * 32.0;
        let mut best = f64::NEG_INFINITY;
        for j in j0..j1.min(s.h - 1) {
            for i in i0..i1.min(s.w - 1) {
                let n = s.idx(i, j);
                let h = |k: usize| f64::from(self.surf.q[k]);
                let (h00, h10, h01, h11) = (h(n), h(n + 1), h(n + s.w), h(n + s.w + 1));
                for upper in [false, true] {
                    let (gx, gy, (u, v), top) = if upper {
                        (
                            (h11 - h01) / per,
                            (h01 - h00) / per,
                            (1.0 / 3.0, 2.0 / 3.0),
                            h00.max(h11).max(h01),
                        )
                    } else {
                        (
                            (h10 - h00) / per,
                            (h11 - h10) / per,
                            (2.0 / 3.0, 1.0 / 3.0),
                            h00.max(h11).max(h10),
                        )
                    };
                    if 1.0 / (1.0 + gx * gx + gy * gy).sqrt() < 0.7 {
                        continue;
                    }
                    let m = [s.x(i) + u * s.step, s.y(j) + v * s.step];
                    let t = (((m[0] - a[0]) * d[0] + (m[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
                    let q = [a[0] + d[0] * t, a[1] + d[1] * t];
                    let dm = dist(m, q);
                    if dm > r {
                        continue;
                    }
                    let climb = if dm > 1e-9 {
                        RUN_U_S * (gx * (q[0] - m[0]) + gy * (q[1] - m[1])).max(0.0) / dm
                    } else {
                        0.0
                    };
                    let time = (dm * 32.0 - 16.0).max(0.0) / RUN_U_S;
                    let feet = top / 4.0 + 14.0 + (270.0 + climb) * time - 400.0 * time * time;
                    best = best.max(feet);
                }
            }
        }
        (best + GATE_BODY_U).ceil()
    }

    /// The houses (W5 4.5): every row of the plan's, its parts as drawn on one lattice, a
    /// gable on each along its longer side, the eaves its storeys over the ground at its
    /// middle, the foot 32 u under the lowest ground under it.
    pub fn houses(&mut self) -> Result<()> {
        let inp = self.inp;
        // W5 4.5's rule for the extra storey: its seed, the distances and the chances (in
        // params.toml's text).
        const SEED: u64 = 0x5735_4853;
        let chance = |r: f64| {
            if r <= 500.0 {
                0.5
            } else if r >= 1300.0 {
                0.15
            } else {
                0.5 - 0.35 * (r - 500.0) / 800.0
            }
        };
        let storey = inp.f64(&["city", "houses", "storey_u"])?;
        let rh = RowHouses::read(inp, storey)?;
        let rows = inp.plan["city"]["houses"]["rows"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no houses"))?;
        for row in rows {
            let num = |k: usize| {
                row[k]
                    .as_f64()
                    .ok_or_else(|| anyhow!("a house's column {k} is not a number"))
            };
            let txt = |k: usize| {
                row[k]
                    .as_str()
                    .ok_or_else(|| anyhow!("a house's column {k} is not text"))
            };
            let (n, size) = (num(0)? as u64, txt(1)?);
            let (x, y, w, dep, yaw) = (num(2)?, num(3)?, num(4)?, num(5)?, num(6)?);
            let fp = txt(11)?;
            let base = inp.f64(&["city", "houses", "storeys", size])?;
            let extra = if unit(SEED, n) < chance(x.hypot(y)) {
                1.0
            } else {
                0.0
            };
            let parts: &[[f64; 4]] = match fp {
                "rect" => &[[-0.5, 0.5, -0.5, 0.5]],
                "L" => &[[-0.5, 0.5, -0.5, 0.05], [-0.5, -0.08, 0.05, 0.5]],
                "court" => &[
                    [-0.5, 0.5, -0.5, -0.225],
                    [-0.5, 0.5, 0.225, 0.5],
                    [-0.5, -0.25, -0.225, 0.225],
                    [0.25, 0.5, -0.225, 0.225],
                ],
                other => bail!("house {n}: a footprint {other}"),
            };
            let (lo, _) = self.surf.under(x, y, w, dep, yaw.to_radians());
            let foot = (lo / 4.0).floor() - 32.0;
            let lattice = Lattice::new([x * 32.0, y * 32.0], w * 32.0, dep * 32.0, yaw);
            for (part, p) in parts.iter().enumerate() {
                self.row_houses(
                    &rh,
                    &lattice,
                    (n, part as u64),
                    *p,
                    [w, dep],
                    base + extra,
                    foot,
                )
                .with_context(|| format!("house {n}"))?;
            }
        }
        Ok(())
    }

    /// A drawn part of a house (fractions of its frame) cut into its row houses
    /// (`[city.houses] row_houses`, G16): equal widths along the part's longer side, each
    /// with its own storeys, eaves, gable and roof, the gables to the street.
    #[allow(clippy::too_many_arguments)]
    fn row_houses(
        &mut self,
        rh: &RowHouses,
        lattice: &Lattice,
        (house, part): (u64, u64),
        p: [f64; 4],
        size_m: [f64; 2],
        storeys: f64,
        foot: f64,
    ) -> Result<()> {
        let (ext_a, ext_b) = ((p[1] - p[0]) * size_m[0], (p[3] - p[2]) * size_m[1]);
        let along = ext_a >= ext_b;
        let long = ext_a.max(ext_b);
        let count = (long / (rh.width_m[0] + rh.width_m[1] * unit(rh.width_seed, house)))
            .round()
            .max(1.0) as usize;
        let (f0, f1) = if along { (p[0], p[1]) } else { (p[2], p[3]) };
        let cut = |k: usize| {
            if k == count {
                f1
            } else {
                f0 + (f1 - f0) * k as f64 / count as f64
            }
        };
        let width_u = long * 32.0 / count as f64;
        let rise = (rh.rise_of_width * width_u).min(rh.rise_most_u).round();
        let ridge = if along { Ridge::Across } else { Ridge::Along };
        for k in 0..count {
            // One hash of the house, its part and the row house (review RV13 finding 5: with
            // `seed + k` the roof's draw was the next row house's storeys', and house h's row
            // k drew what house h ^ k's row 0 drew).
            let key = super::surface::mix(house ^ super::surface::mix(part << 32 | k as u64));
            let q = unit(rh.storey_seed, key);
            let st = (storeys
                + if q < rh.fewer_under {
                    -1.0
                } else if q > rh.more_over {
                    1.0
                } else {
                    0.0
                })
            .clamp(rh.storeys[0], rh.storeys[1]);
            let (a, b) = if along {
                ([cut(k), cut(k + 1)], [p[2], p[3]])
            } else {
                ([p[0], p[1]], [cut(k), cut(k + 1)])
            };
            let mid = [0, 1].map(|i| {
                lattice.centre[i]
                    + (a[0] + a[1]) / 2.0 * lattice.along[i]
                    + (b[0] + b[1]) / 2.0 * lattice.across[i]
            });
            let eaves =
                js_round(self.surf.quarters(mid[0] / 32.0, mid[1] / 32.0) / 4.0) + st * rh.storey_u;
            let roof = &rh.roofs[((unit(rh.roof_seed, key) * 3.0) as usize).min(2)];
            let solid = lattice.part(a, b, foot, eaves, Some((rise, ridge)))?;
            self.put("house", solid, "bo_wall", roof)?;
        }
        Ok(())
    }

    /// The landmarks of `landmarks.csv`, box for box but for the castle's curtain and the
    /// Arena's ring (rings here); a building's walls and roof are one solid with a gable.
    pub fn landmarks(&mut self) -> Result<()> {
        let rows = table(self.inp, "landmarks.csv")?;
        let mut k = 0;
        while k < rows.len() {
            let r = &rows[k];
            let (thing, part, solid) = (r.get("thing")?, r.get("part")?, r.get("solid")?);
            let colour = r.get("colour")?.to_string();
            k += 1;
            match (thing, part, solid) {
                ("castle", "curtain" | "parapet", _) | ("Arena", "ring", _) => {}
                (_, "walls", "box")
                    if rows
                        .get(k)
                        .is_some_and(|n| n.get("solid").ok() == Some("gable along len")) =>
                {
                    let roof = &rows[k];
                    k += 1;
                    let half = [r.num("len")? / 2.0, r.num("wid")? / 2.0];
                    let house = make::house(
                        [r.num("cx")?, r.num("cy")?],
                        half,
                        r.num("yaw")?,
                        r.num("z0")?,
                        r.num("z1")?,
                        true,
                        roof.num("z1")? - roof.num("z0")?,
                    )?;
                    let roof_colour = roof.get("colour")?.to_string();
                    self.put("civic", house, &colour, &roof_colour)?;
                }
                (_, _, "box") => self.put(landmark(thing), table_box(r)?, &colour, &colour)?,
                (_, _, "pyramid") => {
                    let s = make::spire(
                        [r.num("cx")?, r.num("cy")?],
                        [r.num("len")? / 2.0, r.num("wid")? / 2.0],
                        r.num("yaw")?,
                        r.num("z0")?,
                        r.num("z1")?,
                    )?;
                    self.put(landmark(thing), s, &colour, &colour)?;
                }
                (_, _, "prism8") => {
                    let s = make::prism(
                        [r.num("cx")?, r.num("cy")?],
                        r.num("len")? / 2.0,
                        8,
                        r.num("yaw")?,
                        r.num("z0")?,
                        r.num("z1")?,
                    )?;
                    self.put(landmark(thing), s, &colour, &colour)?;
                }
                other => bail!("landmarks.csv: {other:?}"),
            }
        }
        self.castle()?;
        self.arena()
    }

    /// The castle's curtain (W5 4.6): a ring of equal stretches about 40 m long along the
    /// drawn castle, 3 m thick, to 10 m over the court, a parapet 1 m thick and 1.5 m high
    /// on its outer edge.
    fn castle(&mut self) -> Result<()> {
        let inp = self.inp;
        let court = units(inp.f64(&["city", "levels_m", "city.castle"])?);
        let mut ring = inp.pts("city.castle")?;
        ring.push(ring[0]);
        let cs = arcs(&ring);
        let cl = cs[cs.len() - 1];
        let n = (cl / 40.0).ceil() as usize;
        let pts: Vec<P> = (0..n)
            .map(|k| point_at(&ring, &cs, cl * k as f64 / n as f64))
            .collect();
        let heights: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let (a, b) = (pts[k], pts[(k + 1) % n]);
                let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                let yaw = (b[1] - a[1]).atan2(b[0] - a[0]);
                let (lo, _) = self.surf.under(m[0], m[1], dist(a, b), 3.0, yaw);
                (js_round(lo / 4.0).min(court) - 32.0, court + units(10.0))
            })
            .collect();
        self.put_all(
            "castle",
            make::ring(&to_units(&pts), 48.0, &heights),
            "bo_curtain",
        )?;
        // Outward: away from the keep.
        let keep = [1035.0, 1020.0];
        let (a, b) = (pts[0], pts[1]);
        let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let nl = left(unit_dir(a, b));
        let side = if (m[0] - keep[0]) * nl[0] + (m[1] - keep[1]) * nl[1] < 0.0 {
            -1.0
        } else {
            1.0
        };
        let rail: Vec<(f64, f64)> = heights
            .iter()
            .map(|_| (court + units(10.0), court + units(11.5)))
            .collect();
        self.put_all(
            "castle",
            make::ring(&to_units(&offset(&pts, side * 1.0, true)), 16.0, &rail),
            "bo_curtain",
        )
    }

    /// The Arena (W5 4.6): a closed ring of 32 stretches along the drawn oval moved 7 m in,
    /// 14 m deep, 16 m over the ground at each.
    fn arena(&mut self) -> Result<()> {
        let (cx, cy, a, b, inward) = (930.0, 300.0, 168.0, 126.0, 7.0);
        let n = 32;
        let pts: Vec<P> = (0..n)
            .map(|k| {
                let t = k as f64 / n as f64 * TAU;
                [cx + (a - inward) * t.cos(), cy + (b - inward) * t.sin()]
            })
            .collect();
        let heights: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let (p, q) = (pts[k], pts[(k + 1) % n]);
                let m = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
                let yaw = (q[1] - p[1]).atan2(q[0] - p[0]);
                let (lo, _) = self.surf.under(m[0], m[1], dist(p, q), 14.0, yaw);
                let g = js_round(self.surf.quarters(m[0], m[1]) / 4.0);
                (js_round(lo / 4.0) - 32.0, g + units(16.0))
            })
            .collect();
        self.put_all(
            "arena",
            make::ring(&to_units(&pts), 7.0 * 32.0, &heights),
            "bo_curtain",
        )
    }

    /// Whether no road's formation lies within `m` metres of a point (the reference's
    /// `roadClear`).
    fn road_clear(&self, roads: &SegIndex, x: f64, y: f64, m: f64) -> bool {
        !roads
            .query(x, y)
            .iter()
            .any(|r| r.d <= self.g.roads[r.line].formation + m)
    }

    fn road_index(&self) -> SegIndex {
        SegIndex::new(
            self.g
                .roads
                .iter()
                .map(|r| Indexed::new(r.pts.clone(), 40.0))
                .collect(),
        )
    }

    fn rims(&self) -> Result<Vec<Vec<P>>> {
        (0..3)
            .map(|k| self.inp.pts(&format!("quarry.{k}")))
            .collect()
    }

    /// A rock (W5 6.4): a box at a yaw, its foot 32 u under the lowest ground under it, its
    /// top its height over the ground at its middle.
    fn rock(
        &mut self,
        kind: &'static str,
        at: P,
        size: [f64; 3],
        yaw: f64,
        paint: &str,
    ) -> Result<()> {
        let (lo, _) = self
            .surf
            .under(at[0], at[1], size[0], size[1], yaw.to_radians());
        let foot = (lo / 4.0).floor() - 32.0;
        let top = js_round(self.surf.quarters(at[0], at[1]) / 4.0) + units(size[2]);
        let s = make::block(
            [at[0] * 32.0, at[1] * 32.0],
            [size[0] * 16.0, size[1] * 16.0],
            yaw,
            foot,
            top,
        )?;
        self.put(kind, s, paint, paint)
    }

    /// The rocks of Quarry Hills (W5 6.4, params.toml `[scatter]`): outcrops at the drawn
    /// peaks, cut blocks on the pits' benches and floors, boulders along the mountain's foot.
    pub fn rocks(&mut self) -> Result<()> {
        let inp = self.inp;
        let roads = self.road_index();
        let rims = self.rims()?;
        let in_rim = |x: f64, y: f64| rims.iter().any(|r| in_poly(r, x, y));
        let qh = inp.zone("qh")?.to_vec();
        let seed = |k: &str| scatter_seed(inp, k);
        // Outcrops.
        let rock = seed("outcrops")?;
        let peaks = inp.symbols["peaks.quarry_hills"]["rows"]
            .as_array()
            .ok_or_else(|| anyhow!("the plan has no peaks of Quarry Hills"))?
            .clone();
        for (k, p) in peaks.iter().enumerate() {
            let v = |i: usize| p[i].as_f64().unwrap_or_default();
            let (px, py, hw) = (v(0), v(1), v(2));
            let k = k as i64;
            let n = 3 + (draw(rock, k, 0)[0] * 3.0).floor() as i64;
            for t in 0..n {
                let [e, f, _, _] = draw(rock, k, t + 1);
                let (x, y) = (px + (e - 0.5) * 0.8 * hw, py + (f - 0.5) * 0.8 * hw);
                if !self.road_clear(&roads, x, y, 12.0) || in_rim(x, y) || !in_poly(&qh, x, y) {
                    continue;
                }
                let [d0, d1, d2, d3] = draw(rock + 1, k, t + 1);
                let size = [3.0 + 5.0 * d0, 2.0 + 3.0 * d1, 1.5 + 2.5 * d2];
                self.rock("outcrop", [x, y], size, 360.0 * d3, "bo_stone")?;
            }
        }
        // Cut blocks.
        let block = seed("quarry_blocks")?;
        let per_pit = inp.f64s(&["scatter", "quarry_blocks", "per_pit"])?;
        for (k, want) in per_pit.iter().enumerate() {
            let s1 = inp.pts(&format!("quarry.{k}.step1"))?;
            let b = bounds(&s1);
            let (mut placed, mut t) = (0, 0i64);
            while placed < *want as usize && t < 2000 {
                let [a, bb, _, _] = draw(block + k as u64, t, 0);
                let (x, y) = (b[0] + a * (b[1] - b[0]), b[2] + bb * (b[3] - b[2]));
                let tried = t;
                t += 1;
                if !in_poly(&s1, x, y)
                    || self.surf.steep(x, y) > 20.0
                    || !self.road_clear(&roads, x, y, 14.0)
                {
                    continue;
                }
                let [d0, d1, d2, d3] = draw(block + k as u64, tried, 1);
                let size = [2.0 + d0, 1.5 + 0.5 * d1, 1.0 + 0.5 * d2];
                self.rock("quarry block", [x, y], size, 360.0 * d3, "bo_quarry")?;
                placed += 1;
            }
        }
        // Boulders along the mountain line's part over Quarry Hills.
        let foot = seed("boulders")?;
        let mountains = inp.pts("edge.mountains")?;
        let part: Vec<P> = mountains
            .into_iter()
            .filter(|p| p[0] >= -1800.0 && p[0] <= 1470.0)
            .collect();
        let ps = arcs(&part);
        let length = ps[ps.len() - 1];
        let mut t = 0i64;
        while (t as f64) * 40.0 < length {
            let [a, b, _, _] = draw(foot, t, 0);
            let sv = t as f64 * 40.0 + a * 40.0;
            if sv > length {
                break;
            }
            let p = point_at(&part, &ps, sv);
            let (pa, pb) = (
                point_at(&part, &ps, sv - 3.0),
                point_at(&part, &ps, sv + 3.0),
            );
            let yaw = (pb[1] - pa[1]).atan2(pb[0] - pa[0]);
            let inward = 20.0 + 40.0 * b;
            let (mut x, mut y) = (p[0] + yaw.sin() * inward, p[1] - yaw.cos() * inward);
            if !in_poly(&qh, x, y) {
                (x, y) = (p[0] - yaw.sin() * inward, p[1] + yaw.cos() * inward);
            }
            let tried = t;
            t += 1;
            if !in_poly(&qh, x, y)
                || !self.road_clear(&roads, x, y, 10.0)
                || self.surf.steep(x, y) > 40.0
            {
                continue;
            }
            let [d0, d1, d2, d3] = draw(foot, tried, 1);
            let side = 2.0 + 3.0 * d0;
            let size = [side, side * (0.7 + 0.3 * d1), side * (0.6 + 0.4 * d2)];
            self.rock("boulder", [x, y], size, 360.0 * d3, "bo_stone")?;
        }
        Ok(())
    }

    /// The test's edge (W5 1.3): a field wall in stretches of at most 16 m along the border
    /// stretches a body can reach, 32 u thick, from 32 u under the lowest ground to 80 u
    /// over the highest under each, mitred; and two shut gates where roads meet it. A
    /// stretch or a gate on `skip`'s line within its lengths is left out (in the first build
    /// the valley's West Pass wall and gateway stand in place of W5's: W10 1.2, 4.5).
    pub fn test_edge(&mut self, skip: Option<(&str, f64, f64)>) -> Result<()> {
        let skipped = |line: &str, a: f64, b: f64| {
            skip.is_some_and(|(l, from, to)| l == line && a >= from && b <= to)
        };
        let inp = self.inp;
        let chord = inp.f64(&["test_edge", "chord_m"])?;
        let half = inp.f64(&["test_edge", "thickness_u"])? / 2.0;
        let over = inp.f64(&["test_edge", "height_over_highest_ground_u"])?;
        let gap = inp.f64(&["test_edge", "gate", "gap_m"])? / 2.0;
        let stretches = inp
            .param(&["test_edge", "stretches"])?
            .as_array()
            .ok_or_else(|| anyhow!("test_edge.stretches"))?
            .clone();
        let gates = inp
            .param(&["test_edge", "gates"])?
            .as_array()
            .ok_or_else(|| anyhow!("test_edge.gates"))?
            .clone();
        let num = |v: &toml::Value, k: &str| {
            v.get(k)
                .and_then(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64)))
                .ok_or_else(|| anyhow!("test_edge: no {k}"))
        };
        // The gates' middles, for the stretches beside them.
        let gate_at: Vec<P> = gates
            .iter()
            .filter_map(|g| {
                let a = g.get("at_m")?.as_array()?;
                let f = |v: &toml::Value| v.as_float().or_else(|| v.as_integer().map(|i| i as f64));
                Some([f(a.first()?)?, f(a.get(1)?)?])
            })
            .collect();
        let near_gate = |pa: P, pb: P| {
            gate_at.iter().any(|g| {
                let d = [pb[0] - pa[0], pb[1] - pa[1]];
                let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
                let t = (((g[0] - pa[0]) * d[0] + (g[1] - pa[1]) * d[1]) / l2).clamp(0.0, 1.0);
                dist(*g, [pa[0] + d[0] * t, pa[1] + d[1] * t]) <= GATE_NEAR_M
            })
        };
        for st in &stretches {
            let id = st
                .get("line")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("a stretch's line"))?;
            let (s0, s1) = (num(st, "from_m")?, num(st, "to_m")?);
            if skipped(id, s0, s1) {
                continue;
            }
            // The road gates on this stretch cut it, the gap's width either side.
            let mut cuts: Vec<f64> = gates
                .iter()
                .filter(|g| g.get("line").and_then(|v| v.as_str()) == Some(id))
                .filter_map(|g| num(g, "line_s_m").ok())
                .filter(|s| *s > s0 && *s < s1)
                .collect();
            cuts.sort_by(f64::total_cmp);
            let mut pieces = Vec::new();
            let mut from = s0;
            for c in cuts {
                pieces.push((from, c - gap));
                from = c + gap;
            }
            pieces.push((from, s1));
            let pl = inp.pts(id)?;
            let ss = arcs(&pl);
            let qh = inp.zone("qh")?;
            for (a, b) in pieces {
                let n = ((b - a) / chord).ceil() as usize;
                let line: Vec<P> = (0..=n)
                    .map(|k| point_at(&pl, &ss, a + (b - a) * k as f64 / n as f64))
                    .collect();
                // W5 1.3's height over the ground under the stretch, and at least the
                // barrier's rule on Quarry Hills' side.
                let heights: Vec<(f64, f64)> = line
                    .windows(2)
                    .map(|ab| {
                        let (pa, pb) = (ab[0], ab[1]);
                        let m = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
                        let yaw = (pb[1] - pa[1]).atan2(pb[0] - pa[0]);
                        let (lo, hi) = self.surf.under(m[0], m[1], dist(pa, pb) + 1.0, 1.0, yaw);
                        let l = left(unit_dir(pa, pb));
                        let side = if in_poly(qh, m[0] + l[0] * 2.0, m[1] + l[1] * 2.0) {
                            l
                        } else {
                            [-l[0], -l[1]]
                        };
                        let top = ((hi / 4.0).ceil() + over).max(self.barrier_top_from(
                            pa,
                            pb,
                            Some(side),
                            half / 32.0,
                        ));
                        let top = if near_gate(pa, pb) {
                            top.max(self.gate_top(pa, pb))
                        } else {
                            top
                        };
                        ((lo / 4.0).floor() - 32.0, top)
                    })
                    .collect();
                self.put_all(
                    "field wall",
                    make::wall(&to_units(&line), half, &heights),
                    "bo_stone",
                )?;
            }
        }
        // The gates: two posts 4.25 m either side of the road's middle and two leaves, shut.
        for g in &gates {
            let id = g
                .get("line")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("a gate's line"))?;
            let f = |v: &toml::Value| v.as_float().or_else(|| v.as_integer().map(|i| i as f64));
            let at = g
                .get("at_m")
                .and_then(|v| v.as_array())
                .and_then(|a| Some([f(a.first()?)?, f(a.get(1)?)?]))
                .ok_or_else(|| anyhow!("a gate's at_m"))?;
            let sv = num(g, "line_s_m")?;
            if skipped(id, sv, sv) {
                continue;
            }
            let pl = inp.pts(id)?;
            let ss = arcs(&pl);
            let (pa, pb) = (point_at(&pl, &ss, sv - gap), point_at(&pl, &ss, sv + gap));
            let yaw = (pb[1] - pa[1]).atan2(pb[0] - pa[0]);
            let (s, c) = yaw.sin_cos();
            let deg = js_round(yaw.to_degrees() * 100.0) / 100.0;
            let gz = js_round(self.surf.quarters(at[0], at[1]) / 4.0);
            // By the barrier's rule against the road as it is formed: the posts' and the
            // leaves' tops over the ground a body walks within 12 m of the gate, the leaves'
            // feet 32 units under the ground under them.
            let (by_ground, by_jump) = (
                self.barrier_top_from(pa, pb, None, 0.5),
                self.gate_top(pa, pb),
            );
            let rule = by_ground.max(by_jump);
            self.out.notes.push(format!(
                "the test edge's gate on {id} at ({:.0}, {:.0} m): the rule's {by_ground:.0} u, a \
                 running jump with its climb {:.0} u (its feet) and a body's worth: posts and \
                 leaves to {:.0} u at the least",
                at[0],
                at[1],
                by_jump - GATE_BODY_U,
                (gz + 96.0).max(rule)
            ));
            for side in [-1.0, 1.0] {
                let post = [at[0] + side * 4.25 * c, at[1] + side * 4.25 * s];
                let solid = make::block(
                    [post[0] * 32.0, post[1] * 32.0],
                    [16.0, 16.0],
                    deg,
                    gz - 64.0,
                    (gz + 112.0).max(rule),
                )?;
                self.put("edge gate", solid, "bo_timber", "bo_timber")?;
                let leaf = [at[0] + side * 2.0 * c, at[1] + side * 2.0 * s];
                let (lo, _) = self.surf.under(leaf[0], leaf[1], 4.0, 10.0 / 32.0, yaw);
                let solid = make::block(
                    [leaf[0] * 32.0, leaf[1] * 32.0],
                    [64.0, 5.0],
                    deg,
                    (gz - 16.0).min((lo / 4.0).floor() - 32.0),
                    (gz + 96.0).max(rule),
                )?;
                self.put("edge gate", solid, "bo_timber", "bo_timber")?;
            }
        }
        Ok(())
    }

    /// The trees (W5 6.3 and 4.6, params.toml `[scatter]`): pines in the woods and in groups
    /// on the open hills of Quarry Hills, broadleaves on the City's Green and in the
    /// Gardens' rows; each an instance of its model at twice the rule's scale (the models are
    /// stored at half size), its origin at the lowest ground under its trunk, and its trunk a
    /// solid from the model's box.
    pub fn trees(&mut self, table: &scenery::Table) -> Result<()> {
        let inp = self.inp;
        let pine = Self::trunk_of(table, "bo_pine")?;
        let broad = Self::trunk_of(table, "bo_tree")?;
        self.out.models = vec!["bo_pine".into(), "bo_tree".into()];
        let roads = self.road_index();
        let rims = self.rims()?;
        let in_rim = |x: f64, y: f64| rims.iter().any(|r| in_poly(r, x, y));
        let seed = |k: &str| scatter_seed(inp, k);
        let woods: Vec<Vec<P>> = ["wood.01", "wood.02", "wood.03"]
            .iter()
            .map(|w| inp.pts(w))
            .collect::<Result<_>>()?;
        let mut trees: Vec<(u8, P, f64, f64)> = Vec::new();
        let pine_seed = seed("pines_in_woods")?;
        for poly in &woods {
            let b = bounds(poly);
            for i in (b[0] / 10.0).floor() as i64..=(b[1] / 10.0).floor() as i64 {
                for j in (b[2] / 10.0).floor() as i64..=(b[3] / 10.0).floor() as i64 {
                    let [a, bb, c, d] = draw(pine_seed, i, j);
                    let (x, y) = (
                        i as f64 * 10.0 + 1.0 + 8.0 * a,
                        j as f64 * 10.0 + 1.0 + 8.0 * bb,
                    );
                    if !in_poly(poly, x, y)
                        || !self.road_clear(&roads, x, y, 6.0)
                        || in_rim(x, y)
                        || self.surf.steep(x, y) > 35.0
                    {
                        continue;
                    }
                    trees.push((0, [x, y], 0.75 + 0.5 * c, 360.0 * d));
                }
            }
        }
        let open = seed("pines_on_open_hills")?;
        let qh = inp.zone("qh")?.to_vec();
        let qb = bounds(&qh);
        for i in (qb[0] / 80.0).floor() as i64..=(qb[1] / 80.0).floor() as i64 {
            for j in (qb[2] / 80.0).floor() as i64..=(qb[3] / 80.0).floor() as i64 {
                let [a, b, c, d] = draw(open, i, j);
                if c >= 0.4 {
                    continue;
                }
                let centre = [
                    i as f64 * 80.0 + 12.0 + 56.0 * a,
                    j as f64 * 80.0 + 12.0 + 56.0 * b,
                ];
                let n = 1 + (d * 5.0).floor() as u64;
                for t in 0..n {
                    let [e, f, g, h] = draw(open + 1 + t, i, j);
                    let (x, y) = (centre[0] + (e - 0.5) * 24.0, centre[1] + (f - 0.5) * 24.0);
                    if !in_poly(&qh, x, y)
                        || woods.iter().any(|w| in_poly(w, x, y))
                        || !self.road_clear(&roads, x, y, 12.0)
                        || in_rim(x, y)
                        || self.surf.steep(x, y) > 35.0
                        || self
                            .g
                            .heaps
                            .iter()
                            .any(|hp| dist([x, y], hp.at) < hp.base_radius)
                    {
                        continue;
                    }
                    trees.push((0, [x, y], 0.75 + 0.5 * g, 360.0 * h));
                }
            }
        }
        let green_seed = seed("green_trees")?;
        let green = inp.pts("city.green")?;
        let gb = bounds(&green);
        for i in (gb[0] / 32.0).floor() as i64..=(gb[1] / 32.0).floor() as i64 {
            for j in (gb[2] / 32.0).floor() as i64..=(gb[3] / 32.0).floor() as i64 {
                let [a, b, c, d] = draw(green_seed, i, j);
                if c >= 0.7 {
                    continue;
                }
                let (x, y) = (
                    i as f64 * 32.0 + 4.0 + 24.0 * a,
                    j as f64 * 32.0 + 4.0 + 24.0 * b,
                );
                if in_poly(&green, x, y) {
                    let scale = 0.8 + 0.4 * draw(green_seed + 1, i, j)[0];
                    trees.push((1, [x, y], scale, 360.0 * d));
                }
            }
        }
        let garden_seed = seed("garden_trees")?;
        let gardens = inp.pts("city.gardens")?;
        let corners = inp.plan["places"]
            .as_array()
            .and_then(|ps| ps.iter().find(|p| p["id"] == "gardens"))
            .ok_or_else(|| anyhow!("the plan has no gardens"))?;
        let g0 = points(&corners["outline"]["m"], "gardens")?;
        let ax = (g0[1][1] - g0[0][1]).atan2(g0[1][0] - g0[0][0]);
        let (s, c) = ax.sin_cos();
        let inset = inp.f64(&["scatter", "garden_trees", "inset_m"])?;
        let grid = inp.f64(&["scatter", "garden_trees", "grid_m"])?;
        let edge = SegIndex::new(vec![Indexed::new(gardens.clone(), inset)]);
        let reach = (600.0 / grid) as i64;
        for iu in -reach..=reach {
            for iv in -reach..=reach {
                let (u, v) = (iu as f64 * grid, iv as f64 * grid);
                let (x, y) = (g0[0][0] + u * c - v * s, g0[0][1] + u * s + v * c);
                if in_poly(&gardens, x, y) && edge.one(x, y).is_none() {
                    let [d0, d1, _, _] = draw(garden_seed, iu, iv);
                    trees.push((1, [x, y], 0.9 + 0.2 * d1, 360.0 * d0));
                }
            }
        }
        for (model, at, scale, yaw) in trees {
            let b = if model == 0 { &pine } else { &broad };
            self.stand_tree(b, model, at, scale, yaw)?;
        }
        Ok(())
    }

    /// A placeholder tree's box in the scenery table (its trunk).
    pub fn trunk_of(table: &scenery::Table, key: &str) -> Result<scenery::Brush> {
        let row = table.model.iter().find(|r| r.key == key).ok_or_else(|| {
            anyhow!(
                "the scenery table has no model {key} (pull request 201's rows): the trees' \
                 trunks are its boxes"
            )
        })?;
        row.boxes
            .iter()
            .find(|b| b.solid.blocks())
            .cloned()
            .ok_or_else(|| anyhow!("{key} has no box that stops a body"))
    }

    /// A tree of a rule as the land stands it: an instance of `model` at twice the rule's
    /// scale (the models are stored at half size), its origin at the lowest ground under its
    /// trunk, and its trunk's box a solid, unseen.
    pub fn stand_tree(
        &mut self,
        b: &scenery::Brush,
        model: u8,
        at: P,
        scale: f64,
        yaw: f64,
    ) -> Result<()> {
        {
            let k = 2.0 * scale;
            let (sx, sy) = (
                f64::from(b.maxs[0] - b.mins[0]) * k / 32.0,
                f64::from(b.maxs[1] - b.mins[1]) * k / 32.0,
            );
            let (lo, _) = self.surf.under(at[0], at[1], sx, sy, yaw.to_radians());
            // The origin: at the lowest ground under the trunk, in quarter units.
            let z = lo.floor();
            let yaw_t = (yaw * 10.0).round() as i64 % 3600;
            self.out.instances.push(Instance {
                model,
                at: [
                    (at[0] * 128.0).round() as i32,
                    (at[1] * 128.0).round() as i32,
                    z as i32,
                ],
                yaw: yaw_t as u16,
                scale: (k * 1000.0).round() as u16,
            });
            let base = z / 4.0;
            let mid = [
                f64::from(b.mins[0] + b.maxs[0]) / 2.0 * k,
                f64::from(b.mins[1] + b.maxs[1]) / 2.0 * k,
            ];
            let (ys, yc) = yaw.to_radians().sin_cos();
            let centre = [
                at[0] * 32.0 + mid[0] * yc - mid[1] * ys,
                at[1] * 32.0 + mid[0] * ys + mid[1] * yc,
            ];
            let solid = make::block(
                centre,
                [sx * 16.0, sy * 16.0],
                yaw,
                base + f64::from(b.mins[2]) * k,
                base + f64::from(b.maxs[2]) * k,
            )?;
            self.put("trunk", solid, UNSEEN, UNSEEN)?;
        }
        Ok(())
    }

    /// The colliders of the places' props (docs/BUILDING.md "Props"): each box of the model's
    /// row that stops a body, scaled, turned and stood as the prop is (as `Map::collider`),
    /// a land solid, clip where the box is clip; painted unseen, the model is what is drawn.
    /// A gate's leaves (a `when` that names a `gm_gate`) make none: they are drawn open or
    /// shut for the character who looks, and the gate's bar is the collider for whom it is
    /// shut (docs/WORLD.md 16, "A gate that opens by the journey"; review RV13).
    pub fn props(&mut self, places: &[Entity], table: &scenery::Table) -> Result<()> {
        let gates = gm_land::gate::gates_in(places);
        let of_a_gate = |e: &&Entity| {
            let when = e.get("when").and_then(gm_bsp::When::parse);
            let Some(gm_bsp::When::Open(key) | gm_bsp::When::Locked(key)) = when else {
                return false;
            };
            gates.iter().any(|g| g.key == key)
        };
        let props = places.iter().filter(|e| e.classname() == "gm_prop");
        for e in props.filter(|e| !of_a_gate(e)) {
            let model = e
                .get("model")
                .ok_or_else(|| anyhow!("a gm_prop without a model"))?;
            let row = table
                .model
                .iter()
                .find(|r| r.key == model)
                .ok_or_else(|| anyhow!("the scenery table has no model {model}"))?;
            let at = e
                .origin()
                .ok_or_else(|| anyhow!("a gm_prop without an origin"))?;
            let yaw: f64 = e.get("angle").unwrap_or("0").parse().unwrap_or(0.0);
            let k: f64 = e.get("scale").unwrap_or("1").parse().unwrap_or(1.0);
            let (s, c) = yaw.to_radians().sin_cos();
            for b in row.boxes.iter().filter(|b| b.solid.blocks()) {
                let f = |v: i32| f64::from(v) * k;
                let mid = [
                    (f(b.mins[0]) + f(b.maxs[0])) / 2.0,
                    (f(b.mins[1]) + f(b.maxs[1])) / 2.0,
                ];
                let half = [
                    (f(b.maxs[0]) - f(b.mins[0])) / 2.0,
                    (f(b.maxs[1]) - f(b.mins[1])) / 2.0,
                ];
                let centre = [
                    f64::from(at.x) + mid[0] * c - mid[1] * s,
                    f64::from(at.y) + mid[0] * s + mid[1] * c,
                ];
                let mut base = f64::from(at.z) + f(b.mins[2]);
                let top = base + f(b.maxs[2]) - f(b.mins[2]);
                // A grille's bay reaches 32 units under the lowest bed below it (the
                // architect's rule, docs/WORLD.md 15): no crouched body walks under it.
                if model == "portcullis" {
                    let (lo, _) = self.surf.under(
                        centre[0] / 32.0,
                        centre[1] / 32.0,
                        2.0 * half[0] / 32.0,
                        2.0 * half[1] / 32.0,
                        yaw.to_radians(),
                    );
                    base = base.min((lo / 4.0).floor() - 32.0);
                }
                let mut solid = make::block(centre, half, yaw, base, top)?;
                solid.clip = b.solid == scenery::Solid::Clip;
                self.put("prop", solid, UNSEEN, UNSEEN)?;
            }
        }
        Ok(())
    }
}

/// A scatter rule's seed: a number, or text that begins with one in hexadecimal (the quarry
/// blocks' "0x424c4f43 + k", whose `+ k` the rule adds itself).
fn scatter_seed(inp: &Inputs, rule: &str) -> Result<u64> {
    let v = inp.param(&["scatter", rule, "seed"])?;
    if let Some(i) = v.as_integer() {
        return Ok(i as u64);
    }
    let text = v.as_str().unwrap_or_default();
    let hex = text
        .split_whitespace()
        .next()
        .and_then(|t| t.strip_prefix("0x"))
        .ok_or_else(|| anyhow!("params.toml's scatter.{rule}.seed is not a number"))?;
    u64::from_str_radix(hex, 16).with_context(|| format!("params.toml's scatter.{rule}.seed"))
}

/// What a landmark of the table is, for the counts.
fn landmark(thing: &str) -> &'static str {
    match thing {
        "Bell Tower" => "bell tower",
        "well" => "well",
        "castle" => "castle",
        "South Bridge" => "bridge",
        "Great Crane" => "crane",
        "North Tunnel" => "tunnel",
        _ => "civic",
    }
}

/// The row houses' numbers (`[city.houses] row_houses`, G16).
struct RowHouses {
    width_m: [f64; 2],
    width_seed: u64,
    storey_seed: u64,
    roof_seed: u64,
    fewer_under: f64,
    more_over: f64,
    storeys: [f64; 2],
    storey_u: f64,
    rise_of_width: f64,
    rise_most_u: f64,
    roofs: Vec<String>,
}

impl RowHouses {
    fn read(inp: &Inputs, storey_u: f64) -> Result<RowHouses> {
        fn k(name: &str) -> [&str; 4] {
            ["city", "houses", "row_houses", name]
        }
        let pair = |name: &str| -> Result<[f64; 2]> {
            let v = inp.f64s(&k(name))?;
            match v.as_slice() {
                [a, b] => Ok([*a, *b]),
                _ => bail!("[city.houses] row_houses {name} is not two numbers"),
            }
        };
        let seed = |name: &str| -> Result<u64> {
            inp.param(&k(name))?
                .as_integer()
                .map(|v| v as u64)
                .ok_or_else(|| anyhow!("[city.houses] row_houses {name} is not a whole number"))
        };
        let roofs = inp
            .param(&k("roofs"))?
            .as_array()
            .ok_or_else(|| anyhow!("[city.houses] row_houses roofs is not a list"))?
            .iter()
            .map(|r| {
                let key = r.as_str().ok_or_else(|| anyhow!("a roof is not a name"))?;
                inp.param(&["city", "houses", "colours", key])?
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| anyhow!("a roof's colour"))
            })
            .collect::<Result<Vec<_>>>()?;
        if roofs.len() != 3 {
            bail!("[city.houses] row_houses names three roofs");
        }
        Ok(RowHouses {
            width_m: pair("width_m")?,
            width_seed: seed("width_seed")?,
            storey_seed: seed("storey_seed")?,
            roof_seed: seed("roof_seed")?,
            fewer_under: inp.f64(&k("fewer_under"))?,
            more_over: inp.f64(&k("more_over"))?,
            storeys: pair("storeys")?,
            storey_u,
            rise_of_width: inp.f64(&k("rise_of_width"))?,
            rise_most_u: inp.f64(&k("rise_most_u"))?,
            roofs,
        })
    }
}
