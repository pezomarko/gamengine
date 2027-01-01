//! The valley's things as scenery (study W14, docs/WORLD.md 16): the designer's table of where
//! each stands (`dressing.csv`), read row for row. A row is an instance of its scenery model at
//! its place, yaw and scale, its foot at the row's height. The solids and props it replaces are
//! no longer drawn: a solid that closes the valley stays, unseen, as the thing's collider (the
//! barrier's rule is the generator's floor, whatever is drawn over it); every other replaced
//! solid and prop goes, and the thing stops a body with its model's boxes, unseen, as a prop's
//! colliders do (`Builder::props`). A row's light moves the land's flame and light of the
//! thing it dresses.
//!
//! The check (`land check` on the first build): no thing of the dressing inside a solid that
//! is drawn, on a way's formation, in the water or inside another thing (another instance, a
//! tree's trunk, a prop), each by its footprint sampled every 0.25 m as the designer's own
//! check (`dressingcheck.mjs`) samples it; the few placings that are so by design let off.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, anyhow, bail};
use gm_bsp::Entity;
use gm_land::Solid;
use gm_land::file::Instance;
use gm_land::make;

use super::super::geom::{Indexed, SegIndex};
use super::super::inputs::Inputs;
use super::super::surface::Surface;
use super::Valley;
use super::things::{Footprint, Made};
use crate::scenery;

/// What a row replaces: a solid of `boxes.csv` by its name ("thing: part at cx cy"), or a prop
/// of the places by its model and its origin's x and y (units).
#[derive(Clone, Debug, PartialEq)]
pub enum Replaced {
    Solid(String),
    Prop { model: String, at: [i64; 2] },
}

/// A light a row moves: the size of the land's flame and the value of its light that it
/// moves, and where the flame goes (units); the light keeps its height over the flame.
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub flame: f64,
    pub light: f64,
    pub at: [f64; 3],
}

/// A row of `dressing.csv`.
#[derive(Clone, Debug)]
pub struct Row {
    /// Its line in the file.
    pub line: usize,
    pub model: String,
    /// Its foot (units).
    pub at: [f64; 3],
    pub yaw: f64,
    pub scale: f64,
    /// Whether it stands on the ground (not on a tower's top, a gate's floor or a race's bed).
    pub on_ground: bool,
    pub replaces: Vec<Replaced>,
    /// The solids it hides (a building's: they stay, drawn only far), by name.
    pub hides: Vec<String>,
    pub light: Option<Light>,
    /// How far its model is drawn and from where the boxes it hides are (a building's row,
    /// `reach_m`; empty: `BUILDING_REACH_M`).
    pub reach_m: u16,
}

/// A building's reach (the orchestrator's decision of 2026-12-26): its model is drawn within
/// 256 m, the boxes it hides only beyond, unless its row says otherwise in `reach_m` (the bell
/// tower's 1,200 m: it stands as its model from across the valley).
pub const BUILDING_REACH_M: u16 = 256;

/// A line of a table with quoted cells (a quote in a quoted cell doubled).
pub(super) fn cells(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// A name that ends in a place, "<name> at <x> <y>" (whole units).
fn ends_at(item: &str) -> Option<(&str, [i64; 2])> {
    let (name, rest) = item.rsplit_once(" at ")?;
    let mut it = rest.split(' ');
    let x = it.next()?.parse().ok()?;
    let y = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((name, [x, y]))
}

/// The `replaces` column: names joined by "; ", each ending in its place (a name may hold a
/// "; " of its own: "the camp in Orchard Wood; tent: walls at 126400 81024").
fn replaces(text: &str) -> Result<Vec<Replaced>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for tok in text.split("; ").filter(|t| !t.trim().is_empty()) {
        if !cur.is_empty() {
            cur.push_str("; ");
        }
        cur.push_str(tok);
        let Some((name, at)) = ends_at(&cur) else {
            continue;
        };
        if name.contains(": ") {
            out.push(Replaced::Solid(cur.clone()));
        } else if let Some(model) = name.strip_prefix("the ") {
            out.push(Replaced::Prop {
                model: model.to_string(),
                at,
            });
        } else {
            bail!("{cur:?} is neither a solid (thing: part) nor a prop (the model)");
        }
        cur.clear();
    }
    if !cur.is_empty() {
        bail!("{cur:?} says no place");
    }
    Ok(out)
}

/// The `light` column: "gm_flame S and light L at X Y Z (...)" moves the land's flame and
/// light; empty, or one placed as it is ("... as placed"), moves nothing.
fn light(text: &str) -> Result<Option<Light>> {
    let t = text.trim();
    if t.is_empty() || t.contains("as placed") {
        return Ok(None);
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    match words.as_slice() {
        ["gm_flame", s, "and", "light", l, "at", x, y, z, ..] => Ok(Some(Light {
            flame: s.parse()?,
            light: l.parse()?,
            at: [x.parse()?, y.parse()?, z.parse()?],
        })),
        _ => bail!("a light {t:?} that says neither where it goes nor that it stays"),
    }
}

/// The rows of the valley's `dressing.csv`.
pub fn rows(v: &Valley) -> Result<Vec<Row>> {
    read(v, "dressing.csv", "replaces")
}

/// The rows of the valley's `buildings.csv` (the houses' table, 2026-12-26): as `dressing.csv`'s
/// but for `hides`, each part of the row's thing ("walls at 75583 71810") a solid of
/// `boxes.csv` that stays, the building's collider, drawn only beyond its model's reach.
pub fn buildings(v: &Valley) -> Result<Vec<Row>> {
    read(v, "buildings.csv", "hides")
}

/// `hides`: the row's thing's parts, each ending in its place, joined by "; " (a part may hold
/// a "; " of its own: "front; pier at 72384 110464"), as solids' names.
fn hides(thing: &str, text: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for tok in text.split("; ").filter(|t| !t.trim().is_empty()) {
        if !cur.is_empty() {
            cur.push_str("; ");
        }
        cur.push_str(tok);
        if ends_at(&cur).is_some() {
            out.push(format!("{thing}: {cur}"));
            cur.clear();
        }
    }
    if !cur.is_empty() {
        bail!("{cur:?} says no place");
    }
    Ok(out)
}

/// A table of things placed by hand: `dressing.csv` (`what` its `replaces`) or
/// `buildings.csv` (its `hides`).
fn read(v: &Valley, name: &str, what: &str) -> Result<Vec<Row>> {
    let path = v.dir.join(name);
    let mut text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    if v.narrows_open && name == "dressing.csv" {
        text = narrows_open(v, &text)?;
    }
    let mut lines = text.lines();
    let head = cells(lines.next().ok_or_else(|| anyhow!("{name} is empty"))?);
    let k = |c: &str| {
        head.iter()
            .position(|h| h == c)
            .ok_or_else(|| anyhow!("{name} has no column {c}"))
    };
    let (thing, model, x, y, z, yaw, scale, on, rep, li) = (
        k("thing")?,
        k("model")?,
        k("x_u")?,
        k("y_u")?,
        k("z_u")?,
        k("yaw_deg")?,
        k("scale")?,
        k("stands_on")?,
        k(what)?,
        k("light")?,
    );
    let reach = head.iter().position(|h| h == "reach_m");
    let mut out = Vec::new();
    for (n, l) in lines.enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        let line = n + 2;
        let c = cells(l);
        if c.len() != head.len() {
            bail!("{name} line {line} has {} cells of {}", c.len(), head.len());
        }
        let num = |k: usize| -> Result<f64> {
            c[k].trim()
                .parse::<f64>()
                .with_context(|| format!("{name} line {line}, column {}", head[k]))
        };
        let at = || format!("{name} line {line}");
        let (replaced, hidden) = if what == "hides" {
            (Vec::new(), hides(&c[thing], &c[rep]).with_context(at)?)
        } else {
            (replaces(&c[rep]).with_context(at)?, Vec::new())
        };
        out.push(Row {
            line,
            model: c[model].clone(),
            at: [num(x)?, num(y)?, num(z)?],
            yaw: num(yaw)?,
            scale: num(scale)?,
            on_ground: c[on].starts_with("ground"),
            replaces: replaced,
            hides: hidden,
            light: light(&c[li]).with_context(at)?,
            reach_m: match reach.map(|k| c[k].trim()).filter(|v| !v.is_empty()) {
                Some(v) => v.parse::<u16>().with_context(at)?,
                None => BUILDING_REACH_M,
            },
        });
    }
    Ok(out)
}

/// Which of the table's solids the buildings' rows hide (each stays, drawn only beyond its
/// model's reach); a name the table does not have is refused.
pub fn hiding(rows: &[Row], table: &[(Made, Footprint)]) -> Result<Vec<bool>> {
    Ok(hidden_reaches(rows, table)?
        .iter()
        .map(|r| *r > 0)
        .collect())
}

/// Each of the table's solids' reach from where it is drawn: its hiding building's reach, 0 for
/// one no building hides.
pub fn hidden_reaches(rows: &[Row], table: &[(Made, Footprint)]) -> Result<Vec<u16>> {
    let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, (m, _)) in table.iter().enumerate() {
        for n in &m.names {
            by_name.entry(n.as_str()).or_default().push(k);
        }
    }
    let mut hidden = vec![0u16; table.len()];
    for row in rows {
        for name in &row.hides {
            let found = by_name.get(name.as_str()).ok_or_else(|| {
                anyhow!(
                    "buildings.csv line {}: it hides {name:?}, which boxes.csv does not have",
                    row.line
                )
            })?;
            for &k in found {
                hidden[k] = row.reach_m;
            }
        }
    }
    Ok(hidden)
}

/// Which of the table's solids the rows replace, and which rows replace a solid that closes
/// the valley (that solid stays, unseen, as the thing's collider, and the row's model adds
/// none of its own).
pub struct Replacing {
    pub solids: Vec<bool>,
    pub keeps: Vec<bool>,
}

/// The rows' replaced solids found in `boxes.csv` as built (`things::solids`); a name the
/// table does not have is refused.
pub fn replacing(rows: &[Row], table: &[(Made, Footprint)]) -> Result<Replacing> {
    let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, (m, _)) in table.iter().enumerate() {
        for n in &m.names {
            by_name.entry(n.as_str()).or_default().push(k);
        }
    }
    let mut solids = vec![false; table.len()];
    let mut keeps = vec![false; rows.len()];
    for (r, row) in rows.iter().enumerate() {
        for rep in &row.replaces {
            let Replaced::Solid(name) = rep else { continue };
            let found = by_name.get(name.as_str()).ok_or_else(|| {
                anyhow!(
                    "dressing.csv line {}: it replaces {name:?}, which boxes.csv does not have",
                    row.line
                )
            })?;
            for &k in found {
                solids[k] = true;
                keeps[r] |= table[k].0.closing;
            }
        }
    }
    Ok(Replacing { solids, keeps })
}

/// The places as the rows dress them: every prop a row replaces taken away (and with it its
/// colliders), every flame and light a row moves moved. What was done, said.
pub fn dress_places(rows: &[Row], places: &mut Vec<Entity>) -> Result<Vec<String>> {
    let mut gone = 0;
    for row in rows {
        for rep in &row.replaces {
            let Replaced::Prop { model, at } = rep else {
                continue;
            };
            let found: Vec<usize> = places
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    e.classname() == "gm_prop"
                        && e.get("model") == Some(model.as_str())
                        && e.origin().is_some_and(|o| {
                            f64::from(o.x) == at[0] as f64 && f64::from(o.y) == at[1] as f64
                        })
                })
                .map(|(k, _)| k)
                .collect();
            match found.as_slice() {
                [k] => {
                    places.remove(*k);
                    gone += 1;
                }
                [] => bail!(
                    "dressing.csv line {}: it replaces the {model} at {} {}, which the places do \
                     not have",
                    row.line,
                    at[0],
                    at[1]
                ),
                _ => bail!(
                    "dressing.csv line {}: the places have {} props {model} at {} {}",
                    row.line,
                    found.len(),
                    at[0],
                    at[1]
                ),
            }
        }
    }
    let set = |e: &mut Entity, p: [f64; 3]| {
        let text = format!("{} {} {}", p[0], p[1], p[2]);
        for kv in &mut e.props {
            if kv.0 == "origin" {
                kv.1 = text.clone();
            }
        }
    };
    let mut moved = 0;
    for row in rows {
        let Some(l) = &row.light else { continue };
        let nearest = |class: &str, key: &str, value: f64| -> Option<usize> {
            places
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    e.classname() == class
                        && e.f32(key)
                            .is_some_and(|v| (f64::from(v) - value).abs() < 1e-3)
                })
                .filter_map(|(k, e)| {
                    let o = e.origin()?;
                    let d = (f64::from(o.x) - l.at[0]).hypot(f64::from(o.y) - l.at[1]);
                    (d < 64.0).then_some((k, d))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(k, _)| k)
        };
        let (Some(f), Some(li)) = (
            nearest("gm_flame", "size", l.flame),
            nearest("light", "light", l.light),
        ) else {
            bail!(
                "dressing.csv line {}: no flame of {} and light of {} within 2 m of {:?}",
                row.line,
                l.flame,
                l.light,
                l.at
            );
        };
        let (fz, lz) = (
            places[f].origin().map_or(0.0, |o| f64::from(o.z)),
            places[li].origin().map_or(0.0, |o| f64::from(o.z)),
        );
        set(&mut places[f], l.at);
        set(&mut places[li], [l.at[0], l.at[1], l.at[2] + lz - fz]);
        moved += 1;
    }
    Ok(vec![format!(
        "{gone} props replaced by things of the dressing, {moved} flames and their lights moved \
         to them"
    )])
}

/// A model of the scenery table by its key.
pub fn model<'a>(table: &'a scenery::Table, key: &str) -> Result<&'a scenery::Row> {
    table
        .model
        .iter()
        .find(|r| r.key == key)
        .ok_or_else(|| anyhow!("the scenery table has no model {key}"))
}

/// A thing as the land holds it: an instance of its model (`model` its index of the land's
/// list), its foot `at` (units), and, when `colliders`, what of it stops a body: each box of
/// its row that is not shadow only, times the scale and turned by the yaw about the foot, a
/// solid (clip where the box is), reaching 32 units under the lowest ground under it when the
/// thing stands on the ground.
#[allow(clippy::too_many_arguments)]
pub fn stand(
    row: &scenery::Row,
    model: u8,
    at: [f64; 3],
    yaw: f64,
    scale: f64,
    on_ground: bool,
    colliders: bool,
    surf: &Surface,
) -> Result<(Instance, Vec<Solid>)> {
    let inst = Instance {
        model,
        at: [
            (at[0] * 4.0).round() as i32,
            (at[1] * 4.0).round() as i32,
            (at[2] * 4.0).round() as i32,
        ],
        yaw: ((yaw * 10.0).round() as i64).rem_euclid(3600) as u16,
        scale: (scale * 1000.0).round() as u16,
    };
    let mut solids = Vec::new();
    if !colliders {
        return Ok((inst, solids));
    }
    let (s, c) = yaw.to_radians().sin_cos();
    for b in row.boxes.iter().filter(|b| b.solid.blocks()) {
        let f = |v: i32| f64::from(v) * scale;
        let mid = [
            (f(b.mins[0]) + f(b.maxs[0])) / 2.0,
            (f(b.mins[1]) + f(b.maxs[1])) / 2.0,
        ];
        let half = [
            (f(b.maxs[0]) - f(b.mins[0])) / 2.0,
            (f(b.maxs[1]) - f(b.mins[1])) / 2.0,
        ];
        let centre = [
            at[0] + mid[0] * c - mid[1] * s,
            at[1] + mid[0] * s + mid[1] * c,
        ];
        let mut base = at[2] + f(b.mins[2]);
        let top = at[2] + f(b.maxs[2]);
        if on_ground {
            let (lo, _) = surf.under(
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
        solids.push(solid);
    }
    Ok((inst, solids))
}

/// The placed things: each row's instance (its model's index `models` gives) and its
/// colliders (none for a row whose replaced solid stays as its collider).
pub fn place(
    rows: &[Row],
    keeps: &[bool],
    table: &scenery::Table,
    models: &dyn Fn(&str) -> Result<u8>,
    surf: &Surface,
) -> Result<(Vec<Instance>, Vec<Solid>)> {
    let (mut inst, mut solids) = (Vec::new(), Vec::new());
    for (row, keep) in rows.iter().zip(keeps) {
        let (i, s) = stand(
            model(table, &row.model)?,
            models(&row.model)?,
            row.at,
            row.yaw,
            row.scale,
            row.on_ground,
            !keep,
            surf,
        )
        .with_context(|| format!("dressing.csv line {}", row.line))?;
        inst.push(i);
        solids.extend(s);
    }
    Ok((inst, solids))
}

// ------------------------------------------------------------------------------- the check

/// A box of a thing's footprint, in its model's space (units).
pub type Boxed = ([f64; 3], [f64; 3]);

/// A tree's footprint by its model's key and its placed scale: its trunk's boxes and the
/// scale they are placed at (none for a model that is not a tree's).
pub type Trunks<'a> = &'a dyn Fn(&str, f64) -> Option<(Vec<Boxed>, f64)>;

/// A thing the check judges: its instance's place in the list, its model, its foot
/// (units), its yaw, its scale, its footprint.
struct Judged<'a> {
    k: usize,
    key: &'a str,
    at: [f64; 3],
    yaw: f64,
    s: f64,
    boxes: Vec<Boxed>,
}

/// What a model's footprint is for the check (the designer's `foot`): its boxes that stop a
/// body, or else all its boxes, or else its bounds.
pub fn foot(row: &scenery::Row) -> Vec<Boxed> {
    let conv = |b: &scenery::Brush| (b.mins.map(f64::from), b.maxs.map(f64::from));
    let blocking: Vec<Boxed> = row
        .boxes
        .iter()
        .filter(|b| b.solid.blocks())
        .map(conv)
        .collect();
    if !blocking.is_empty() {
        blocking
    } else if !row.boxes.is_empty() {
        row.boxes.iter().map(conv).collect()
    } else {
        vec![(row.mins.map(f64::from), row.maxs.map(f64::from))]
    }
}

/// A point of a footprint: x, y, and the heights it spans (units).
pub type Sample = [f64; 4];

/// A footprint's points every 0.25 m as placed (8 units over the scale), its boxes drawn in
/// by `inset` placed units first (what only touches is not inside), each at its box's heights
/// (the designer's `samples`).
pub fn samples(boxes: &[Boxed], at: [f64; 3], yaw: f64, s: f64, inset: f64) -> Vec<Sample> {
    let (sn, c) = yaw.to_radians().sin_cos();
    let mut out = Vec::new();
    for (lo, hi) in boxes {
        let (st, e) = (8.0 / s, inset / s);
        let mx = (lo[0] + hi[0]) / 2.0;
        let my = (lo[1] + hi[1]) / 2.0;
        let (x0, x1) = ((lo[0] + e).min(mx), (hi[0] - e).max(mx));
        let (y0, y1) = ((lo[1] + e).min(my), (hi[1] - e).max(my));
        let du = 1f64.max(st.min((x1 - x0) / 2.0));
        let dv = 1f64.max(st.min((y1 - y0) / 2.0));
        let mut u = x0;
        while u <= x1 + 1e-6 {
            let mut v = y0;
            while v <= y1 + 1e-6 {
                out.push([
                    at[0] + s * (u * c - v * sn),
                    at[1] + s * (u * sn + v * c),
                    at[2] + s * lo[2],
                    at[2] + s * hi[2],
                ]);
                v += dv;
            }
            u += du;
        }
    }
    out
}

/// Whether a point of a footprint is inside a solid: in its footprint, and its heights over
/// the solid's base and under its top (its roof's ridge or apex) by more than a unit.
pub fn inside(s: &Solid, p: &Sample) -> bool {
    let rise = match s.roof {
        gm_land::solid::Roof::Flat => 0,
        gm_land::solid::Roof::Gable { rise, .. } | gm_land::solid::Roof::Apex { rise, .. } => rise,
    };
    let z = f64::from(s.at[2]);
    let (base, top) = (
        z + f64::from(s.base) / 4.0,
        z + f64::from(s.top + rise) / 4.0,
    );
    if p[3] <= base + 1.0 || p[2] >= top - 1.0 {
        return false;
    }
    let q = [
        (p[0] - f64::from(s.at[0])) * 4.0,
        (p[1] - f64::from(s.at[1])) * 4.0,
    ];
    let n = s.corners.len();
    (0..n).all(|e| {
        let (a, b) = (s.corners[e], s.corners[(e + 1) % n]);
        let (a, b) = (
            [f64::from(a[0]), f64::from(a[1])],
            [f64::from(b[0]), f64::from(b[1])],
        );
        (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) >= 0.0
    })
}

/// Points kept by cells of 256 units, each with its owner.
#[derive(Default)]
pub struct Grid(BTreeMap<(i64, i64), Vec<(Sample, usize)>>);

impl Grid {
    fn key(x: f64, y: f64) -> (i64, i64) {
        ((x / 256.0).floor() as i64, (y / 256.0).floor() as i64)
    }

    pub fn add(&mut self, p: Sample, who: usize) {
        self.0
            .entry(Self::key(p[0], p[1]))
            .or_default()
            .push((p, who));
    }

    /// The owners of the points within 6 units of `p` whose heights overlap its own by more
    /// than a unit (the designer's test).
    pub fn near(&self, p: &Sample, mut f: impl FnMut(usize)) {
        let (i, j) = Self::key(p[0], p[1]);
        for a in i - 1..=i + 1 {
            for b in j - 1..=j + 1 {
                for (q, who) in self.0.get(&(a, b)).into_iter().flatten() {
                    if (q[0] - p[0]).hypot(q[1] - p[1]) <= 6.0
                        && p[3] > q[2] + 1.0
                        && p[2] < q[3] - 1.0
                    {
                        f(*who);
                    }
                }
            }
        }
    }
}

/// What the check reads of a land: its instances with their models' keys, its props, its
/// drawn solids, its waters and ground.
pub struct Seen<'a> {
    pub models: &'a [String],
    pub instances: Vec<Instance>,
    pub props: Vec<&'a Entity>,
    /// The solids that are drawn as themselves, each once (a building's boxes among them,
    /// drawn far: they are what a thing beside a building is judged against).
    pub drawn: Vec<Solid>,
    /// The buildings' models (`buildings.csv`): a building is its boxes to the check, so its
    /// instance is neither judged nor another thing.
    pub houses: Vec<String>,
    pub world: &'a gm_land::LandWorld,
}

/// The models a thing may stand in by design, as the designer's check lets them off: the
/// wheel and the sluice stand in the race and the banks' reeds at the water's edge; a gate's
/// leaves stand on the way they shut; the pot hangs over its fire and a well's kerb stands
/// under its roof. Ground cover (`detail`) may stand on a way's verge, not on the way.
fn by_design(model: &str, what: &str, other: Option<&str>) -> bool {
    match (model, what) {
        ("mill_wheel" | "sluice" | "reeds", "water") => true,
        ("gate_leaf", "way") => true,
        ("camp_tripod", "thing") => other == Some("campfire_logs"),
        ("well_ring", "thing") => other == Some("well_roof"),
        _ => false,
    }
}

/// The check of the dressing: every instance of a model that is not a tree's (`trees`, the
/// pair's and the valley's keys) against the drawn solids, the valley's ways, the water and
/// every other thing (instances, the trees' trunks as `trunks` gives them, props).
pub fn check(
    seen: &Seen,
    inp: &Inputs,
    v: &Valley,
    table: &scenery::Table,
    trunks: Trunks,
) -> Result<(Vec<String>, Vec<String>)> {
    let (mut lines, mut faults) = (Vec::new(), Vec::new());
    let stream = super::ground::stream(inp, v)?;
    let levels = super::ground::levels(v)?;
    let ways = super::ground::ways(inp, v, &stream, &levels)?;
    let index = SegIndex::new(
        ways.iter()
            .map(|w| Indexed {
                pts: w.pts.clone(),
                s: w.s.clone(),
                reach: 14.0,
            })
            .collect(),
    );
    let at_of = |i: &Instance| i.at.map(|q| f64::from(q) / 4.0);
    // The other things' points: every instance (a tree by its trunk), every prop.
    let mut others = Grid(BTreeMap::new());
    let mut whose: Vec<String> = Vec::new();
    let mut checked: Vec<Judged> = Vec::new();
    for (k, i) in seen.instances.iter().enumerate() {
        let key = seen
            .models
            .get(usize::from(i.model))
            .ok_or_else(|| anyhow!("an instance of model {} the land does not list", i.model))?;
        let (at, yaw, s) = (
            at_of(i),
            f64::from(i.yaw) / 10.0,
            f64::from(i.scale) / 1000.0,
        );
        whose.push(key.clone());
        if seen.houses.contains(key) {
            continue;
        }
        if let Some((boxes, rule_scale)) = trunks(key, s) {
            for p in samples(&boxes, at, yaw, rule_scale, 0.0) {
                others.add(p, k);
            }
            continue;
        }
        let boxes = foot(model(table, key)?);
        for p in samples(&boxes, at, yaw, s, 3.0) {
            others.add(p, k);
        }
        checked.push(Judged {
            k,
            key: key.as_str(),
            at,
            yaw,
            s,
            boxes,
        });
    }
    let n_inst = seen.instances.len();
    for (k, e) in seen.props.iter().enumerate() {
        let (Some(m), Some(o)) = (e.get("model"), e.origin()) else {
            continue;
        };
        let Ok(row) = model(table, m) else { continue };
        let yaw: f64 = e.get("angle").unwrap_or("0").parse().unwrap_or(0.0);
        let s: f64 = e.get("scale").unwrap_or("1").parse().unwrap_or(1.0);
        let at = [f64::from(o.x), f64::from(o.y), f64::from(o.z)];
        whose.push(m.to_string());
        for p in samples(&foot(row), at, yaw, s, 0.0) {
            others.add(p, n_inst + k);
        }
    }
    // The drawn solids by cells of 256 units over their bounds.
    let mut solid_cells: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
    for (k, s) in seen.drawn.iter().enumerate() {
        let (lo, hi) = s.bounds_quarters();
        let (a0, b0) = Grid::key(lo[0] as f64 / 4.0, lo[1] as f64 / 4.0);
        let (a1, b1) = Grid::key(hi[0] as f64 / 4.0, hi[1] as f64 / 4.0);
        for a in a0..=a1 {
            for b in b0..=b1 {
                solid_cells.entry((a, b)).or_default().push(k);
            }
        }
    }
    let in_solid = |p: &Sample| -> bool {
        solid_cells
            .get(&Grid::key(p[0], p[1]))
            .into_iter()
            .flatten()
            .any(|&k| inside(&seen.drawn[k], p))
    };
    let tier = |key: &str| model(table, key).map(|r| r.tier).ok();
    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    let mut said = 0;
    for Judged {
        k,
        key,
        at,
        yaw,
        s,
        boxes,
    } in &checked
    {
        let mut hit: BTreeSet<String> = BTreeSet::new();
        if !by_design(key, "solid", None)
            && samples(boxes, *at, *yaw, *s, 2.0).iter().any(&in_solid)
        {
            hit.insert("inside a solid that is drawn".into());
        }
        let detail = tier(key) == Some(scenery::Tier::Detail);
        for p in samples(boxes, *at, *yaw, *s, 0.0) {
            let (x, y) = (p[0] / 32.0, p[1] / 32.0);
            if !by_design(key, "way", None) {
                for q in index.query(x, y) {
                    let w = &ways[q.line];
                    if q.d <= w.half || (q.d <= w.a && !detail) {
                        hit.insert(format!("on the way {}", w.id));
                    }
                }
            }
            if !by_design(key, "water", None) {
                let wet = seen
                    .world
                    .water_at(p[0] as f32, p[1] as f32)
                    .is_some_and(|w| {
                        seen.world
                            .ground_at(p[0] as f32, p[1] as f32)
                            .is_some_and(|g| f64::from(w.level) > f64::from(g.height) + 1.6)
                    });
                if wet {
                    hit.insert("in the water".into());
                }
            }
        }
        for p in samples(boxes, *at, *yaw, *s, 3.0) {
            others.near(&p, |who| {
                if who == *k {
                    return;
                }
                let other = whose[who].as_str();
                if !by_design(key, "thing", Some(other)) {
                    hit.insert(format!("inside a {other}"));
                }
            });
        }
        for h in &hit {
            let kind = if h.starts_with("on the way") {
                "on a way"
            } else if h.starts_with("inside a solid") {
                "in a solid"
            } else if h == "in the water" {
                "in the water"
            } else {
                "inside another thing"
            };
            *by_kind.entry(kind).or_default() += 1;
        }
        if !hit.is_empty() {
            if said < 200 {
                faults.push(format!(
                    "dressing: the {key} at ({:.1}, {:.1} m): {}",
                    at[0] / 32.0,
                    at[1] / 32.0,
                    hit.into_iter().collect::<Vec<_>>().join("; ")
                ));
            }
            said += 1;
        }
    }
    if said > 200 {
        faults.push(format!("dressing: and {} things more", said - 200));
    }
    lines.push(format!(
        "dressing: {} things of the dressing checked against the drawn solids, the valley's \
         ways, the water and {} other things: {}",
        checked.len(),
        whose.len() - checked.len(),
        if by_kind.is_empty() {
            "none inside a solid, on a way, in the water or inside another thing".to_string()
        } else {
            by_kind
                .iter()
                .map(|(k, n)| format!("{n} {k}"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    ));
    Ok((lines, faults))
}

/// The dressing with the Narrows open: the four leaves of its shut gate give way to two pairs
/// standing open, side by side along each open leaf's box, as the West Pass's (yaw the wall's,
/// 32 units either side of the box's middle along it).
fn narrows_open(v: &Valley, text: &str) -> Result<String> {
    let rows = super::super::things::table_in(&v.dir, "boxes.csv")?;
    let (_, mids, yaw) = super::narrows_open_rows(rows)?;
    let shut = "Narrows watch post: gate; shut (its two leaves) at";
    let mut out = String::new();
    let mut done = false;
    let w = {
        let r = (yaw + 90.0).to_radians();
        [r.cos(), r.sin()]
    };
    let mut foot = None;
    for l in text.lines() {
        if !l.contains(shut) {
            out.push_str(l);
            out.push('\n');
            continue;
        }
        if foot.is_none() {
            foot = cells(l).get(5).cloned();
        }
        if done {
            continue;
        }
        done = true;
        let z = foot
            .clone()
            .ok_or_else(|| anyhow!("the Narrows' leaves have no foot"))?;
        let turned = (yaw + 360.0).rem_euclid(360.0);
        for c in &mids {
            for (k, side) in [(1, -1.0), (2, 1.0)] {
                out.push_str(&format!(
                    "the Narrows watch post,the gate's leaf (open),gate_leaf,{},{},{z},{turned:.2},1,the gate's floor (the leaf's foot),Narrows watch post: gate leaf; open at {} {},,{k} of 2 side by side\n",
                    (c[0] + side * 32.0 * w[0]).round(),
                    (c[1] + side * 32.0 * w[1]).round(),
                    c[0],
                    c[1]
                ));
            }
        }
    }
    if !done {
        return Err(anyhow!(
            "dressing.csv has no leaves of the Narrows' shut gate"
        ));
    }
    Ok(out)
}
