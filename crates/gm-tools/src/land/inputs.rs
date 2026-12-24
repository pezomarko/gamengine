//! The generator's inputs (`assets/land/pair/`), copied from the designer's drafts as they
//! are: `params.toml` (every constant, seed and rule of study W5), the world plan's
//! `world-plan.json` and `world-curves.json` (every line and outline of the map), the
//! elevation concept's `elevation-64m.csv`, the palette `palette.csv`, and the designer's
//! tables of what the generator does not derive itself.
//!
//! Every line is the polyline of its `u` samples (whole units), taken to metres by an exact
//! division by 32 (W5 1.1).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value;

use super::geom::P;

/// A line of the plan, in metres; a closed one repeats its first point at its end.
#[derive(Clone, Debug)]
pub struct Line {
    pub closed: bool,
    pub pts: Vec<P>,
}

/// The concept's heights on its grid of 64 m (`elevation-64m.csv`): columns from the west,
/// rows from the north, as the file has them.
#[derive(Clone, Debug)]
pub struct Grid64 {
    pub x0: f64,
    pub y_north: f64,
    pub step: f64,
    pub nx: usize,
    pub ny: usize,
    pub z: Vec<f64>,
}

impl Grid64 {
    pub fn x(&self, i: usize) -> f64 {
        self.x0 + i as f64 * self.step
    }

    pub fn y(&self, j: usize) -> f64 {
        self.y_north - j as f64 * self.step
    }

    pub fn at(&self, i: usize, j: usize) -> f64 {
        self.z[j * self.nx + i]
    }
}

/// A colour of the palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Colour {
    pub key: String,
    pub rgb: [u8; 3],
}

/// Everything the generator reads.
pub struct Inputs {
    pub dir: PathBuf,
    pub params: toml::Table,
    pub plan: Value,
    pub lines: BTreeMap<String, Line>,
    /// Each zone's outline in metres, by the plan's id (`qh`, `city`), not closed.
    pub zones: BTreeMap<String, Vec<P>>,
    /// The zones in the plan's order: id and key (`qh`, `quarry_hills`).
    pub zone_order: Vec<(String, String)>,
    pub symbols: Value,
    pub grid: Grid64,
    pub palette: Vec<Colour>,
}

fn read(dir: &Path, name: &str) -> Result<String> {
    let path = dir.join(name);
    std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))
}

/// The `u` samples of a curve as metres.
fn metres(v: &Value, what: &str) -> Result<Vec<P>> {
    v.as_array()
        .ok_or_else(|| anyhow!("{what}: no samples"))?
        .iter()
        .map(|p| {
            let x = p.get(0).and_then(Value::as_f64);
            let y = p.get(1).and_then(Value::as_f64);
            match (x, y) {
                (Some(x), Some(y)) => Ok([x / 32.0, y / 32.0]),
                _ => Err(anyhow!("{what}: a sample is not two numbers")),
            }
        })
        .collect()
}

impl Inputs {
    pub fn load(dir: &Path) -> Result<Inputs> {
        let params: toml::Table = read(dir, "params.toml")?
            .parse()
            .with_context(|| format!("parsing {}/params.toml", dir.display()))?;
        let plan: Value = serde_json::from_str(&read(dir, "world-plan.json")?)
            .context("parsing world-plan.json")?;
        let curves: Value = serde_json::from_str(&read(dir, "world-curves.json")?)
            .context("parsing world-curves.json")?;
        let mut lines = BTreeMap::new();
        for (id, l) in curves["lines"]
            .as_object()
            .ok_or_else(|| anyhow!("world-curves.json has no lines"))?
        {
            let closed = l["closed"].as_bool().unwrap_or(false);
            let pts = metres(&l["u"], id)?;
            lines.insert(id.clone(), Line { closed, pts });
        }
        let mut zones = BTreeMap::new();
        for (id, z) in curves["zones"]
            .as_object()
            .ok_or_else(|| anyhow!("world-curves.json has no zones"))?
        {
            zones.insert(id.clone(), metres(&z["u"], id)?);
        }
        let zone_order = plan["zones"]
            .as_array()
            .ok_or_else(|| anyhow!("world-plan.json has no zones"))?
            .iter()
            .map(|z| {
                let id = z["id"].as_str().unwrap_or_default().to_string();
                let key = z["key"].as_str().unwrap_or_default().to_string();
                (id, key)
            })
            .collect();
        let grid = read_grid(&read(dir, "elevation-64m.csv")?)?;
        let palette = read_palette(&read(dir, "palette.csv")?)?;
        Ok(Inputs {
            dir: dir.to_path_buf(),
            params,
            plan,
            lines,
            zones,
            zone_order,
            symbols: curves["symbols"].clone(),
            grid,
            palette,
        })
    }

    pub fn line(&self, id: &str) -> Result<&Line> {
        self.lines
            .get(id)
            .ok_or_else(|| anyhow!("the plan has no line {id}"))
    }

    /// A line's points (a closed one with its first point again at its end).
    pub fn pts(&self, id: &str) -> Result<Vec<P>> {
        Ok(self.line(id)?.pts.clone())
    }

    pub fn zone(&self, id: &str) -> Result<&[P]> {
        self.zones
            .get(id)
            .map(Vec::as_slice)
            .ok_or_else(|| anyhow!("the plan has no zone {id}"))
    }

    /// The index of a zone in the plan's order.
    pub fn zone_index(&self, id: &str) -> Result<usize> {
        self.zone_order
            .iter()
            .position(|(z, _)| z == id)
            .ok_or_else(|| anyhow!("the plan has no zone {id}"))
    }

    /// A value of `params.toml` by its dotted path (`ground.relief.seed`); a key with a dot
    /// in it (`"road.north"`) is one step.
    pub fn param(&self, path: &[&str]) -> Result<&toml::Value> {
        let mut v: Option<&toml::Value> = None;
        for (k, step) in path.iter().enumerate() {
            v = if k == 0 {
                self.params.get(*step)
            } else {
                v.and_then(|t| t.get(*step))
            };
        }
        v.ok_or_else(|| anyhow!("params.toml has no {}", path.join(".")))
    }

    pub fn f64(&self, path: &[&str]) -> Result<f64> {
        let v = self.param(path)?;
        v.as_float()
            .or_else(|| v.as_integer().map(|i| i as f64))
            .ok_or_else(|| anyhow!("params.toml's {} is not a number", path.join(".")))
    }

    pub fn i64(&self, path: &[&str]) -> Result<i64> {
        self.param(path)?
            .as_integer()
            .ok_or_else(|| anyhow!("params.toml's {} is not a whole number", path.join(".")))
    }

    /// A list of numbers.
    pub fn f64s(&self, path: &[&str]) -> Result<Vec<f64>> {
        self.param(path)?
            .as_array()
            .ok_or_else(|| anyhow!("params.toml's {} is not a list", path.join(".")))?
            .iter()
            .map(|v| {
                v.as_float()
                    .or_else(|| v.as_integer().map(|i| i as f64))
                    .ok_or_else(|| anyhow!("params.toml's {} holds a non-number", path.join(".")))
            })
            .collect()
    }

    /// The control points of a route of the plan (`routes.roads`, `routes.streets`), metres.
    pub fn control(&self, group: &str, id: &str) -> Result<Vec<P>> {
        let route = self.plan["routes"][group]
            .as_array()
            .and_then(|rs| rs.iter().find(|r| r["id"] == id))
            .ok_or_else(|| anyhow!("the plan has no route {id} in {group}"))?;
        points(&route["control"]["m"], id)
    }
}

/// Points as the plan's `m` arrays hold them.
pub fn points(v: &Value, what: &str) -> Result<Vec<P>> {
    v.as_array()
        .ok_or_else(|| anyhow!("{what}: no points"))?
        .iter()
        .map(|p| {
            match (
                p.get(0).and_then(Value::as_f64),
                p.get(1).and_then(Value::as_f64),
            ) {
                (Some(x), Some(y)) => Ok([x, y]),
                _ => Err(anyhow!("{what}: a point is not two numbers")),
            }
        })
        .collect()
}

fn read_grid(text: &str) -> Result<Grid64> {
    let mut rows = text.trim().lines();
    let head: Vec<f64> = rows
        .next()
        .ok_or_else(|| anyhow!("elevation-64m.csv is empty"))?
        .split(',')
        .skip(1)
        .map(|v| v.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .context("elevation-64m.csv's header")?;
    if head.len() < 4 {
        bail!("elevation-64m.csv has {} columns", head.len());
    }
    let (x0, step) = (head[0], head[1] - head[0]);
    let mut z = Vec::new();
    let mut ys = Vec::new();
    for (j, row) in rows.enumerate() {
        let mut cells = row.split(',');
        let y: f64 = cells
            .next()
            .unwrap_or_default()
            .trim()
            .parse()
            .with_context(|| format!("elevation-64m.csv row {j}"))?;
        ys.push(y);
        let values: Vec<f64> = cells
            .map(|v| v.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .with_context(|| format!("elevation-64m.csv row {j}"))?;
        if values.len() != head.len() {
            bail!("elevation-64m.csv row {j} has {} values", values.len());
        }
        z.extend(values);
    }
    let ny = ys.len();
    for (j, y) in ys.iter().enumerate() {
        if *y != ys[0] - j as f64 * step {
            bail!("elevation-64m.csv row {j} is at {y}, not on the grid");
        }
    }
    for (i, x) in head.iter().enumerate() {
        if *x != x0 + i as f64 * step {
            bail!("elevation-64m.csv column {i} is at {x}, not on the grid");
        }
    }
    Ok(Grid64 {
        x0,
        y_north: ys[0],
        step,
        nx: head.len(),
        ny,
        z,
    })
}

/// `palette.csv`: a colour a row (name, r, g, b, and notes).
fn read_palette(text: &str) -> Result<Vec<Colour>> {
    text.trim()
        .lines()
        .skip(1)
        .map(|row| {
            let c: Vec<&str> = row.splitn(5, ',').collect();
            if c.len() < 4 {
                bail!("palette.csv: {row:?} is not a colour");
            }
            let byte = |v: &str| {
                v.trim()
                    .parse::<u8>()
                    .with_context(|| format!("palette.csv: {row:?}"))
            };
            Ok(Colour {
                key: c[0].trim().to_string(),
                rgb: [byte(c[1])?, byte(c[2])?, byte(c[3])?],
            })
        })
        .collect()
}
