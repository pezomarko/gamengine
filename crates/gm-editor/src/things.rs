//! The things of a zone as its tables say them (docs/EDITOR.md 2): every row that stands
//! somewhere, with the file and the line it is, so that a click on the plan finds a row and a
//! change goes back to that line. The tables are the truth the generator reads; the built
//! land (`land.rs`) is what they made.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::params::{Params, pairs_of};
use crate::tables::{Csv, Entities};

/// Units a metre.
pub const U: f64 = 32.0;

/// Where a thing is on the plan.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A point (units).
    Point,
    /// A rectangle square to the axes (units).
    Rect { x0: f64, y0: f64, x1: f64, y1: f64 },
    /// A box turned by `yaw` degrees about `(cx, cy)`: `len` along its yaw, `wid` across.
    Box { len: f64, wid: f64 },
    /// An outline (units).
    Poly(Vec<[f64; 2]>),
    /// A line of points (units): a way.
    Line(Vec<[f64; 2]>),
}

/// A row of a table that stands somewhere.
#[derive(Clone, Debug)]
pub struct Thing {
    /// `file:line` (the line from 1), unique in the zone.
    pub id: String,
    pub kind: String,
    pub file: String,
    /// The line's index from 0 (an entity's: its `{`).
    pub line: usize,
    pub name: String,
    pub model: String,
    /// Its place in units (a rectangle's middle; z 0 where the table has none).
    pub at: [f64; 3],
    pub yaw: f64,
    pub scale: f64,
    pub shape: Shape,
    /// The row's cells, or the block's keys, in their order.
    pub cells: Vec<(String, String)>,
    /// Which of its cells may be changed by the editor: none yet, or `x_u`-style names.
    pub editable: bool,
}

impl Thing {
    pub fn to_json(&self) -> Value {
        let shape = match &self.shape {
            Shape::Point => json!({"type": "point"}),
            Shape::Rect { x0, y0, x1, y1 } => {
                json!({"type": "rect", "x0": x0, "y0": y0, "x1": x1, "y1": y1})
            }
            Shape::Box { len, wid } => json!({"type": "box", "len": len, "wid": wid}),
            Shape::Poly(p) => json!({"type": "poly", "points": p}),
            Shape::Line(p) => json!({"type": "line", "points": p}),
        };
        json!({
            "id": self.id, "kind": self.kind, "file": self.file, "line": self.line + 1,
            "name": self.name, "model": self.model,
            "x": self.at[0], "y": self.at[1], "z": self.at[2], "yaw": self.yaw, "scale": self.scale,
            "shape": shape, "cells": self.cells, "editable": self.editable,
        })
    }
}

/// Tables that are copies of the places or notes for people, which the generator does not
/// read: not things (docs/WORLD.md 16: "read by people, not by the generator").
const NOT_THINGS: &[&str] = &[
    "people.csv",
    "spawns.csv",
    "signposts.csv",
    "check-heights.csv",
    "walk-loop-valley.csv",
    "palette.csv",
    "trees.csv",
    "dressing-strewn.csv",
    "views.csv",
];

/// The kind a table's rows are.
fn kind_of(file: &str) -> &'static str {
    match file {
        "dressing.csv" => "scenery",
        "buildings.csv" => "building",
        "boxes.csv" => "box",
        "areas.csv" => "area",
        "clearings.csv" => "clearing",
        "hills.csv" => "hill",
        "giants.csv" => "giant tree",
        "fixed-points.csv" => "fixed point",
        "landmarks.csv" => "landmark",
        "houses.csv" => "house",
        _ => "row",
    }
}

fn num(s: &str) -> Option<f64> {
    s.trim().parse().ok()
}

/// A zone's inputs: its tables and its places, as files.
pub struct Zone {
    pub dir: PathBuf,
    pub csvs: BTreeMap<String, Csv>,
    pub entities: Option<Entities>,
    /// `params.toml`: the fields, the level pads, the ways, read line for line.
    pub params: Option<Params>,
}

impl Zone {
    /// Every `.csv` of the directory that is a table of things, and `entities.map.txt`.
    pub fn read(dir: &Path) -> Result<Zone> {
        let mut csvs = BTreeMap::new();
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .with_context(|| format!("reading {}", dir.display()))?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".csv") && !NOT_THINGS.contains(&n.as_str()))
            .collect();
        names.sort();
        for n in names {
            let t = Csv::read(&dir.join(&n))?;
            csvs.insert(n, t);
        }
        let ep = dir.join("entities.map.txt");
        let entities = if ep.is_file() {
            Some(Entities::read(&ep)?)
        } else {
            None
        };
        let pp = dir.join("params.toml");
        let params = if pp.is_file() {
            Some(Params::read(&pp)?)
        } else {
            None
        };
        Ok(Zone {
            dir: dir.to_path_buf(),
            csvs,
            entities,
            params,
        })
    }

    /// The table names the editor knows in this zone (what a request may name).
    pub fn files(&self) -> Vec<String> {
        let mut v: Vec<String> = self.csvs.keys().cloned().collect();
        if self.entities.is_some() {
            v.push("entities.map.txt".into());
        }
        if self.params.is_some() {
            v.push("params.toml".into());
        }
        v
    }

    /// Every thing of every table.
    pub fn things(&self) -> Vec<Thing> {
        let mut out = Vec::new();
        for (name, t) in &self.csvs {
            things_of_csv(name, t, &mut out);
        }
        if let Some(e) = &self.entities {
            things_of_entities(e, &mut out);
        }
        if let Some(p) = &self.params {
            things_of_params(p, &mut out);
        }
        out
    }

    /// A frame of `[frame]` (`heart`, `training`): its origin in metres and its scale, so
    /// that a local box is put in the land's frame: `x = ox + s * lx`.
    pub fn frame(&self, name: &str) -> Option<([f64; 2], f64)> {
        let p = self.params.as_ref()?;
        let item = p
            .items
            .iter()
            .find(|i| i.section == "frame" && i.get(name).is_some())?;
        let pairs = pairs_of(item.get(name)?)?;
        let o = crate::params::numbers(pairs.iter().find(|(k, _)| k == "origin_m")?.1.as_str());
        let s = pairs
            .iter()
            .find(|(k, _)| k == "scale")
            .and_then(|(_, v)| v.parse().ok())
            .unwrap_or(1.0);
        (o.len() == 2).then(|| ([o[0], o[1]], s))
    }

    /// The rules of the zone that name a model, for a thing the built land has and no row does
    /// (a crop, a rock, a tree): `params.toml [fields] line 251`.
    pub fn rules_naming(&self, model: &str) -> Vec<String> {
        let mut out = Vec::new();
        for file in ["params.toml", "dressing-rules.toml"] {
            let Ok(text) = std::fs::read_to_string(self.dir.join(file)) else {
                continue;
            };
            let mut section = String::new();
            let quoted = format!("\"{model}\"");
            for (k, l) in text.lines().enumerate() {
                let t = l.trim_start();
                if t.starts_with('[')
                    && !t.starts_with("[[")
                    && let Some(end) = t.find(']')
                {
                    section = t[..=end].to_string();
                }
                if t.starts_with('#') {
                    continue;
                }
                let code = t.split_once('#').map_or(t, |(c, _)| c);
                if code.contains(&quoted) {
                    out.push(format!("{file} {section} line {}", k + 1));
                }
            }
        }
        out
    }
}

/// A table's rows as things, by its columns: `x_u,y_u` a point in units; `x_m,y_m` one in
/// metres; `cx,cy,len,wid,yaw` a box; `x0_m..y1_m` a rectangle; `points_m` an outline.
fn things_of_csv(file: &str, t: &Csv, out: &mut Vec<Thing>) {
    let kind = kind_of(file);
    let has = |c: &str| t.col(c).is_some();
    let name_col = ["thing", "name", "key", "what", "post", "id"]
        .into_iter()
        .find(|c| has(c));
    for r in &t.rows {
        let g = |c: &str| t.get(r, c);
        let cells: Vec<(String, String)> = t
            .header
            .iter()
            .enumerate()
            .map(|(k, h)| {
                (
                    h.clone(),
                    r.cells.get(k).map(|c| c.value.clone()).unwrap_or_default(),
                )
            })
            .collect();
        let mut name = name_col.map(g).unwrap_or("").to_string();
        if file == "boxes.csv" {
            name = format!("{}: {}", g("thing"), g("part"));
        }
        let model = g("model").to_string();
        let (at, yaw, scale, shape) = if has("cx") && has("cy") && has("len") && has("wid") {
            let Some((cx, cy)) = num(g("cx")).zip(num(g("cy"))) else {
                continue;
            };
            let z = num(g("z0")).unwrap_or(0.0);
            (
                [cx, cy, z],
                num(g("yaw")).unwrap_or(0.0),
                1.0,
                Shape::Box {
                    len: num(g("len")).unwrap_or(0.0),
                    wid: num(g("wid")).unwrap_or(0.0),
                },
            )
        } else if has("x_u") && has("y_u") {
            let Some((x, y)) = num(g("x_u")).zip(num(g("y_u"))) else {
                continue;
            };
            let z = num(g("z_u")).or_else(|| num(g("ground_u"))).unwrap_or(0.0);
            let yaw = num(g("yaw_deg"))
                .or_else(|| num(g("yaw")))
                .or_else(|| num(g("angle")))
                .unwrap_or(0.0);
            ([x, y, z], yaw, num(g("scale")).unwrap_or(1.0), Shape::Point)
        } else if has("x_m") && has("y_m") {
            let Some((x, y)) = num(g("x_m")).zip(num(g("y_m"))) else {
                continue;
            };
            let z = num(g("ground_u")).unwrap_or(0.0);
            (
                [x * U, y * U, z],
                num(g("yaw_deg")).unwrap_or(0.0),
                1.0,
                Shape::Point,
            )
        } else if has("x0_m") && has("x1_m") && has("y0_m") && has("y1_m") {
            let Some(((x0, x1), (y0, y1))) = num(g("x0_m"))
                .zip(num(g("x1_m")))
                .zip(num(g("y0_m")).zip(num(g("y1_m"))))
            else {
                continue;
            };
            let (x0, x1, y0, y1) = (x0 * U, x1 * U, y0 * U, y1 * U);
            (
                [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0],
                0.0,
                1.0,
                Shape::Rect { x0, y0, x1, y1 },
            )
        } else if has("points_m") {
            // An outline, "x y; x y; ...", or a circle, "x y r" (`shape` says which).
            let mut pts: Vec<[f64; 2]> = g("points_m")
                .split(';')
                .filter_map(|p| {
                    let mut it = p.split_whitespace();
                    let x = num(it.next()?)?;
                    let y = num(it.next()?)?;
                    Some([x * U, y * U])
                })
                .collect();
            if g("shape") == "circle" {
                let n: Vec<f64> = g("points_m").split_whitespace().filter_map(num).collect();
                if n.len() == 3 {
                    pts = (0..24)
                        .map(|k| {
                            let a = f64::from(k) * std::f64::consts::TAU / 24.0;
                            [(n[0] + n[2] * a.cos()) * U, (n[1] + n[2] * a.sin()) * U]
                        })
                        .collect();
                }
            }
            if pts.len() < 3 {
                continue;
            }
            let n = pts.len() as f64;
            let cx = pts.iter().map(|p| p[0]).sum::<f64>() / n;
            let cy = pts.iter().map(|p| p[1]).sum::<f64>() / n;
            ([cx, cy, 0.0], 0.0, 1.0, Shape::Poly(pts))
        } else {
            // A table with no place of its own (a rule's counts): nothing to show.
            return;
        };
        out.push(Thing {
            id: format!("{file}:{}", r.line + 1),
            kind: kind.to_string(),
            file: file.to_string(),
            line: r.line,
            name,
            model,
            at,
            yaw,
            scale,
            shape,
            cells,
            editable: matches!(file, "dressing.csv" | "buildings.csv" | "clearings.csv"),
        });
    }
}

/// A rectangle of metres (west, south, east, north) as a shape in units, with its middle.
fn rect_m(r: &[f64]) -> Option<([f64; 3], Shape)> {
    if r.len() != 4 {
        return None;
    }
    let (x0, y0, x1, y1) = (r[0] * U, r[1] * U, r[2] * U, r[3] * U);
    Some((
        [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0],
        Shape::Rect { x0, y0, x1, y1 },
    ))
}

fn line_m(p: &[[f64; 2]]) -> Option<([f64; 3], Shape)> {
    if p.len() < 2 {
        return None;
    }
    let pts: Vec<[f64; 2]> = p.iter().map(|q| [q[0] * U, q[1] * U]).collect();
    let n = pts.len() as f64;
    let cx = pts.iter().map(|q| q[0]).sum::<f64>() / n;
    let cy = pts.iter().map(|q| q[1]).sum::<f64>() / n;
    Some(([cx, cy, 0.0], Shape::Line(pts)))
}

/// The items of `params.toml` that stand somewhere (docs/EDITOR.md 6): the fields' plots,
/// rows, things and ways; the level pads (the monastery's and the farms' in the land's
/// frame, the heart's in its own frame); the roads' lines of W10's own.
fn things_of_params(p: &Params, out: &mut Vec<Thing>) {
    // The heart's frame for `heart_local` boxes.
    let heart = p
        .items
        .iter()
        .find(|i| i.section == "frame" && i.get("heart").is_some())
        .and_then(|i| pairs_of(i.get("heart")?))
        .and_then(|pairs| {
            let o = crate::params::numbers(pairs.iter().find(|(k, _)| k == "origin_m")?.1.as_str());
            let s: f64 = pairs
                .iter()
                .find(|(k, _)| k == "scale")
                .and_then(|(_, v)| v.parse().ok())
                .unwrap_or(1.0);
            (o.len() == 2).then_some(([o[0], o[1]], s))
        });
    /// An item's kind, name, model and, when it stands somewhere, its place and shape.
    type Read<'a> = (&'a str, String, String, Option<([f64; 3], Shape)>);
    for i in &p.items {
        let (kind, name, model, placed): Read = match (i.section.as_str(), i.array.as_str()) {
            ("fields", "plots") => (
                "plot",
                i.text("key").unwrap_or("").to_string(),
                i.text("kind").unwrap_or("").to_string(),
                rect_m(&i.numbers("rect_m")),
            ),
            ("fields", "rows") => (
                "crop rows",
                format!(
                    "{}: {}",
                    i.text("plot").unwrap_or(""),
                    i.text("model").unwrap_or("")
                ),
                String::new(),
                if i.get("rect_m").is_some() {
                    rect_m(&i.numbers("rect_m"))
                } else {
                    line_m(&i.points("line_m"))
                },
            ),
            ("fields", "things") => {
                let at = i.numbers("at_m");
                (
                    "field thing",
                    format!(
                        "{} ({})",
                        i.text("model").unwrap_or(""),
                        i.text("plot").unwrap_or("")
                    ),
                    i.text("model").unwrap_or("").to_string(),
                    (at.len() == 2).then(|| ([at[0] * U, at[1] * U, 0.0], Shape::Point)),
                )
            }
            ("fields", "ways") => (
                "field way",
                i.text("key").unwrap_or("").to_string(),
                String::new(),
                line_m(&i.points("line_m")),
            ),
            ("levels", "monastery") => (
                "level pad",
                i.text("key").unwrap_or("").to_string(),
                String::new(),
                rect_m(&i.numbers("rect_m")),
            ),
            ("levels", "farms") => {
                let c = i.numbers("centre_m");
                let s = i.numbers("size_m");
                (
                    "level pad",
                    i.text("key").unwrap_or("").to_string(),
                    String::new(),
                    (c.len() == 2 && s.len() == 2)
                        .then(|| {
                            rect_m(&[
                                c[0] - s[0] / 2.0,
                                c[1] - s[1] / 2.0,
                                c[0] + s[0] / 2.0,
                                c[1] + s[1] / 2.0,
                            ])
                        })
                        .flatten(),
                )
            }
            ("levels", "heart_local") => {
                let b = i.numbers("box");
                (
                    "level pad",
                    i.text("key").unwrap_or("").to_string(),
                    String::new(),
                    heart.and_then(|(o, s)| {
                        (b.len() == 4)
                            .then(|| {
                                rect_m(&[
                                    o[0] + s * b[0],
                                    o[1] + s * b[1],
                                    o[0] + s * b[2],
                                    o[1] + s * b[3],
                                ])
                            })
                            .flatten()
                    }),
                )
            }
            (s, "") if s.starts_with("roads.") && i.get("points_m").is_some() => (
                "way",
                s.trim_start_matches("roads.").to_string(),
                String::new(),
                line_m(&i.points("points_m")),
            ),
            _ => continue,
        };
        let Some((at, shape)) = placed else {
            continue;
        };
        out.push(Thing {
            id: format!("params.toml:{}", i.line + 1),
            kind: kind.to_string(),
            file: "params.toml".into(),
            line: i.line,
            name,
            model,
            at,
            yaw: i.numbers("yaw").first().copied().unwrap_or(0.0),
            scale: 1.0,
            shape,
            cells: i.pairs.clone(),
            editable: true,
        });
    }
}

/// The places' blocks with an origin as things: a person, a spawn, a prop, a sign, a goal, an
/// area (a box about its origin), a light.
fn things_of_entities(e: &Entities, out: &mut Vec<Thing>) {
    for b in &e.blocks {
        let Some(o) = b.origin() else {
            continue;
        };
        let class = b.classname();
        let (kind, name) = match class {
            "gm_creature" => (
                "person",
                format!(
                    "{} ({})",
                    b.get("creature").unwrap_or(""),
                    b.get("encounter").unwrap_or("")
                ),
            ),
            "gm_spawn" => (
                "spawn",
                if b.get("first") == Some("1") {
                    "first spawn".to_string()
                } else {
                    b.get("rest")
                        .map(|r| format!("rest {r}"))
                        .unwrap_or_else(|| "spawn".into())
                },
            ),
            "gm_prop" => ("prop", b.get("model").unwrap_or("").to_string()),
            "gm_sign" => ("sign", b.get("text").unwrap_or("").to_string()),
            "gm_goal" => ("goal", b.get("key").unwrap_or("").to_string()),
            "gm_area" => ("area", b.get("key").unwrap_or("").to_string()),
            "light" | "gm_flame" => ("light", class.to_string()),
            other => (
                "place",
                format!(
                    "{} {}",
                    other,
                    b.get("key").or_else(|| b.get("model")).unwrap_or("")
                ),
            ),
        };
        let shape = if class == "gm_area" {
            let size: Vec<f64> = b
                .get("size")
                .unwrap_or("")
                .split_whitespace()
                .filter_map(num)
                .collect();
            if size.len() == 3 {
                Shape::Rect {
                    x0: o[0] - size[0] / 2.0,
                    y0: o[1] - size[1] / 2.0,
                    x1: o[0] + size[0] / 2.0,
                    y1: o[1] + size[1] / 2.0,
                }
            } else {
                Shape::Point
            }
        } else {
            Shape::Point
        };
        out.push(Thing {
            id: format!("entities.map.txt:{}", b.start + 1),
            kind: kind.to_string(),
            file: "entities.map.txt".into(),
            line: b.start,
            name,
            model: b.get("model").unwrap_or("").to_string(),
            at: o,
            yaw: b.get("angle").and_then(num).unwrap_or(0.0),
            scale: b.get("scale").and_then(num).unwrap_or(1.0),
            shape,
            cells: b
                .props
                .iter()
                .map(|(k, v, _)| (k.clone(), v.clone()))
                .collect(),
            editable: class == "gm_creature",
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_valley_s_things_are_found_with_their_lines() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley");
        let z = Zone::read(&dir).unwrap();
        let things = z.things();
        let of = |k: &str| things.iter().filter(|t| t.kind == k).count();
        assert!(of("scenery") > 1000, "{}", of("scenery"));
        assert!(of("building") >= 24);
        assert!(of("box") > 1000);
        assert!(of("person") >= 40);
        assert!(of("spawn") > 100);
        assert!(of("area") >= 29 + 20, "{}", of("area"));
        assert!(of("clearing") >= 20);
        // A row is found by its line again, and the line is that row.
        let t = things.iter().find(|t| t.kind == "scenery").unwrap();
        let line = z.csvs["dressing.csv"].line(t.line).unwrap();
        assert!(line.contains(&t.model), "{line}");
        let p = things.iter().find(|t| t.kind == "person").unwrap();
        let b = z.entities.as_ref().unwrap().block(p.line).unwrap();
        assert_eq!(b.classname(), "gm_creature");
        assert_eq!(b.origin().unwrap(), p.at);
        // A model of the fields is named by a rule of params.toml.
        let rules = z.rules_naming("haystack");
        assert!(
            rules.iter().any(|r| r.starts_with("params.toml [")),
            "{rules:?}"
        );
        assert!(z.rules_naming("no_such_model").is_empty());
    }
}
