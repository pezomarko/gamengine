//! Changing things (docs/EDITOR.md 5 and 6): a row of `dressing.csv`, `buildings.csv` or
//! `clearings.csv`, a `gm_creature` block of `entities.map.txt`, or an item of `params.toml`
//! (a plot, a row of crops, a thing of the fields, a way, a level pad, a road's line), moved,
//! turned, set, added or deleted, written to its own line and noted in the journal; a thing's
//! changes taken back from the journal. Every write goes through `tables.rs` or `params.rs`,
//! so the file's other bytes stay where they were.

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use crate::journal::{Entry, Journal, now};
use crate::land::Built;
use crate::params;
use crate::things::{Shape, Thing, U, Zone};

/// What may be added and how things are named: the pack's models with their bounds, the
/// content's creatures with their shown names, the places' names of the words table.
#[derive(Clone, Debug, Default)]
pub struct Lists {
    pub models: Vec<String>,
    /// A model's bounds (`mins`, `maxs` of scenery.toml, units), by its name.
    pub bounds: Vec<(String, [f64; 3], [f64; 3])>,
    pub creatures: Vec<String>,
    /// A creature's shown name (`name` of creatures.toml), by its key.
    pub names: Vec<(String, String)>,
    /// A place's name (`[place.KEY] name` of `assets/words/en.toml`), by its key.
    pub places: Vec<(String, String)>,
}

/// A `key = "value"` or `key = [1, 2, 3]` line's value text, comments off.
fn value_of<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let v = line
        .trim()
        .strip_prefix(key)?
        .trim_start()
        .strip_prefix('=')?;
    let v = v.trim();
    Some(if let Some(q) = v.strip_prefix('"') {
        q.split('"').next().unwrap_or("")
    } else if let Some(a) = v.strip_prefix('[') {
        a.split(']').next().unwrap_or("")
    } else {
        v.split('#').next().unwrap_or("").trim()
    })
}

/// A model of scenery.toml being read: its name, its `mins` and its `maxs` when seen.
type ModelRead = Option<(String, Option<[f64; 3]>, Option<[f64; 3]>)>;

fn three(text: &str) -> Option<[f64; 3]> {
    let v: Vec<f64> = text
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    <[f64; 3]>::try_from(v).ok()
}

/// The lists read from `assets/scenery/scenery.toml` (its tables' names and bounds, crowns
/// left out), `assets/content/creatures.toml` (its `key`s and `name`s) and
/// `assets/words/en.toml` (`[place.KEY]` and its `name`), by their lines alone.
pub fn lists(root: &Path) -> Lists {
    let mut out = Lists::default();
    if let Ok(t) = std::fs::read_to_string(root.join("assets/scenery/scenery.toml")) {
        let mut cur: ModelRead = None;
        let close = |cur: &mut ModelRead, out: &mut Lists| {
            if let Some((name, Some(a), Some(b))) = cur.take() {
                out.bounds.push((name, a, b));
            }
        };
        for l in t.lines() {
            let l = l.trim();
            if let Some(name) = l.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                close(&mut cur, &mut out);
                if !name.starts_with('[')
                    && !name.ends_with("_crown")
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                {
                    out.models.push(name.to_string());
                    cur = Some((name.to_string(), None, None));
                }
            } else if let Some(c) = cur.as_mut() {
                if let Some(v) = value_of(l, "mins") {
                    c.1 = three(v);
                } else if let Some(v) = value_of(l, "maxs") {
                    c.2 = three(v);
                }
            }
        }
        close(&mut cur, &mut out);
    }
    if let Ok(t) = std::fs::read_to_string(root.join("assets/content/creatures.toml")) {
        let mut key = String::new();
        for l in t.lines() {
            if let Some(v) = value_of(l, "key") {
                key = v.to_string();
                if !key.is_empty() {
                    out.creatures.push(key.clone());
                }
            } else if let Some(v) = value_of(l, "name")
                && !key.is_empty()
            {
                out.names.push((key.clone(), v.to_string()));
            }
        }
    }
    if let Ok(t) = std::fs::read_to_string(root.join("assets/words/en.toml")) {
        let mut place = String::new();
        for l in t.lines() {
            let l = l.trim();
            if let Some(s) = l.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                place = s
                    .strip_prefix("place.")
                    .map(str::to_string)
                    .unwrap_or_default();
            } else if !place.is_empty()
                && let Some(v) = value_of(l, "name")
            {
                out.places.push((place.clone(), v.to_string()));
            }
        }
    }
    out
}

/// The columns (or keys) of a table the editor may set.
fn allowed(file: &str) -> &'static [&'static str] {
    match file {
        "dressing.csv" | "buildings.csv" => &[
            "x_u", "y_u", "z_u", "yaw_deg", "scale", "model", "thing", "place", "note",
        ],
        "clearings.csv" => &["key", "name", "kind", "shape", "points_m", "why"],
        "entities.map.txt" => &["origin", "angle", "creature", "encounter"],
        "params.toml" => &[
            "rect_m", "at_m", "yaw", "line_m", "points_m", "centre_m", "size_m", "box", "kind",
            "model", "key", "level_m", "plot", "along", "across_m", "along_m", "stagger",
            "jitter_m", "gaps_m", "why", "note",
        ],
        _ => &[],
    }
}

/// `file:line` (the line from 1) as the file and the line from 0.
fn parse_id(id: &str) -> Result<(String, usize)> {
    let (file, line) = id
        .rsplit_once(':')
        .ok_or_else(|| anyhow!("not a thing's id: {id}"))?;
    let line: usize = line
        .parse()
        .map_err(|_| anyhow!("not a thing's id: {id}"))?;
    if line == 0 {
        bail!("not a thing's id: {id}");
    }
    Ok((file.to_string(), line - 1))
}

/// What to add, where: `scenery` (a model of the pack), `person` (a creature of the
/// content), `plot`, `field thing` (a model in the plot under the click), `field way`,
/// `level pad` or `clearing`, at `(x, y)` units, facing `yaw`.
pub struct New {
    pub kind: String,
    pub what: String,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
}

/// A number as the tables write it: whole when it is, else to one decimal.
pub fn num(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

fn metres(at: [f64; 3]) -> String {
    format!("{:.1}, {:.1} m", at[0] / U, at[1] / U)
}

/// A thing's one name, as the plan and the faults call it: a person by the content's name,
/// a thing of the dressing by its `thing` (or its model), an item of the ground by its key.
pub fn plain_name(t: &Thing, lists: &Lists) -> String {
    if t.kind == "person" {
        let key = t
            .cells
            .iter()
            .find(|(k, _)| k == "creature")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        if let Some((_, n)) = lists.names.iter().find(|(k, _)| k == key) {
            return n.clone();
        }
    }
    if t.name.is_empty() {
        t.model.clone()
    } else {
        t.name.clone()
    }
}

/// Why a point has no ground to stand on: a piece there (the church: its floor is the
/// piece's own), or nothing (off the land).
fn no_ground(b: &Built, x: f64, y: f64) -> anyhow::Error {
    match b.piece_at(x, y) {
        Some(p) => anyhow!(
            "no ground under {:.0}, {:.0}: the piece {p} stands there (its rooms are in its own table): put it on the ground beside it",
            x,
            y
        ),
        None => anyhow!(
            "no ground under {:.0}, {:.0} (off the land, or a hole)",
            x,
            y
        ),
    }
}

/// The thing at `id`, as the tables have it now.
pub fn thing(zone: &Zone, id: &str) -> Result<Thing> {
    zone.things()
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| anyhow!("no thing {id} (the tables may have changed: reload)"))
}

// The files, each written its own way: one function a step, so that every operation above
// them reads the same whatever the file.

/// The lines a thing is written on.
fn lines_of(zone: &Zone, file: &str, line: usize) -> Result<Vec<String>> {
    match file {
        "entities.map.txt" => {
            let e = zone
                .entities
                .as_ref()
                .ok_or_else(|| anyhow!("no entities.map.txt"))?;
            let b = e
                .block(line)
                .ok_or_else(|| anyhow!("no block at line {}", line + 1))?;
            Ok((b.start..=b.end)
                .filter_map(|k| e.line(k).map(str::to_string))
                .collect())
        }
        "params.toml" => {
            let p = zone
                .params
                .as_ref()
                .ok_or_else(|| anyhow!("no params.toml"))?;
            Ok(vec![
                p.line(line)
                    .ok_or_else(|| anyhow!("no line {}", line + 1))?
                    .to_string(),
            ])
        }
        _ => {
            let t = zone
                .csvs
                .get(file)
                .ok_or_else(|| anyhow!("no table {file}"))?;
            Ok(vec![
                t.line(line)
                    .ok_or_else(|| anyhow!("no line {}", line + 1))?
                    .to_string(),
            ])
        }
    }
}

/// Values of the thing at `line` set and the file saved.
fn write_set(zone: &mut Zone, file: &str, line: usize, cs: &[(&str, String)]) -> Result<()> {
    match file {
        "entities.map.txt" => {
            let e = zone
                .entities
                .as_mut()
                .ok_or_else(|| anyhow!("no entities.map.txt"))?;
            e.set(line, cs)?;
            e.save()
        }
        "params.toml" => {
            let p = zone
                .params
                .as_mut()
                .ok_or_else(|| anyhow!("no params.toml"))?;
            for (k, v) in cs {
                p.set(line, k, v)?;
            }
            p.save()
        }
        _ => {
            let t = zone
                .csvs
                .get_mut(file)
                .ok_or_else(|| anyhow!("no table {file}"))?;
            t.set(line, cs)?;
            t.save()
        }
    }
}

/// The thing at `line` taken out and the file saved.
fn write_remove(zone: &mut Zone, file: &str, line: usize) -> Result<()> {
    match file {
        "entities.map.txt" => {
            let e = zone
                .entities
                .as_mut()
                .ok_or_else(|| anyhow!("no entities.map.txt"))?;
            e.remove(line)?;
            e.save()
        }
        "params.toml" => {
            let p = zone
                .params
                .as_mut()
                .ok_or_else(|| anyhow!("no params.toml"))?;
            p.remove(line)?;
            p.save()
        }
        _ => {
            let t = zone
                .csvs
                .get_mut(file)
                .ok_or_else(|| anyhow!("no table {file}"))?;
            t.remove(line)?;
            t.save()
        }
    }
}

/// The thing at `line` written anew from `lines` (ones the editor took from this file).
fn write_replace(zone: &mut Zone, file: &str, line: usize, lines: &[String]) -> Result<()> {
    match file {
        "entities.map.txt" => {
            let e = zone
                .entities
                .as_mut()
                .ok_or_else(|| anyhow!("no entities.map.txt"))?;
            e.replace_block_lines(line, lines)?;
            e.save()
        }
        "params.toml" => {
            let p = zone
                .params
                .as_mut()
                .ok_or_else(|| anyhow!("no params.toml"))?;
            p.replace_line(line, &lines[0])?;
            p.save()
        }
        _ => {
            let t = zone
                .csvs
                .get_mut(file)
                .ok_or_else(|| anyhow!("no table {file}"))?;
            t.replace_line(line, &lines[0])?;
            t.save()
        }
    }
}

/// `lines` put in at `line` (or at the end).
fn write_insert(zone: &mut Zone, file: &str, line: usize, lines: &[String]) -> Result<()> {
    match file {
        "entities.map.txt" => {
            let e = zone
                .entities
                .as_mut()
                .ok_or_else(|| anyhow!("no entities.map.txt"))?;
            e.insert_block_lines(line, lines)?;
            e.save()
        }
        "params.toml" => {
            let p = zone
                .params
                .as_mut()
                .ok_or_else(|| anyhow!("no params.toml"))?;
            p.insert_line(line, &lines[0])?;
            p.save()
        }
        _ => {
            let t = zone
                .csvs
                .get_mut(file)
                .ok_or_else(|| anyhow!("no table {file}"))?;
            t.insert_line(line, &lines[0])?;
            t.save()
        }
    }
}

fn entry(
    file: &str,
    action: &str,
    line: usize,
    before: Vec<String>,
    after: Vec<String>,
    words: String,
) -> Entry {
    Entry {
        when: now(),
        file: file.to_string(),
        action: action.to_string(),
        line,
        before,
        after,
        words,
        place: String::new(),
    }
}

fn editable(t: &Thing) -> Result<()> {
    if !t.editable {
        bail!(
            "{} ({}) is shown, not changed by the editor",
            t.name,
            t.kind
        );
    }
    Ok(())
}

/// What a key of a `params.toml` item holds, for a value typed by hand.
enum Holds {
    Text,
    Number,
    Numbers(usize),
    Points,
    Other,
}

/// What `key` holds: told by the value the item has (a quoted word, `[[` points, `[` a
/// list, a number), else by the key's name; a rectangle and a point are always their count.
fn holds(key: &str, current: Option<&str>) -> Holds {
    match key {
        "rect_m" | "box" => return Holds::Numbers(4),
        "at_m" | "centre_m" | "size_m" => return Holds::Numbers(2),
        _ => {}
    }
    if let Some(c) = current.map(str::trim) {
        return if c.starts_with('"') {
            Holds::Text
        } else if c.starts_with("[[") {
            Holds::Points
        } else if c.starts_with('[') {
            Holds::Numbers(params::numbers(c).len())
        } else if c.parse::<f64>().is_ok() {
            Holds::Number
        } else {
            Holds::Other
        };
    }
    match key {
        "key" | "kind" | "model" | "plot" | "along" | "why" | "note" => Holds::Text,
        "yaw" | "level_m" | "across_m" | "along_m" | "jitter_m" => Holds::Number,
        "line_m" | "points_m" | "gaps_m" => Holds::Points,
        _ => Holds::Other,
    }
}

/// What a number of `key` is of, for the words of a refusal.
fn unit(key: &str) -> &'static str {
    match key {
        "yaw" => " of degrees (0 east, 90 north)",
        k if k.ends_with("_m") => " of metres",
        _ => "",
    }
}

/// The numbers of a typed list, brackets optional, or none when a token is not a number.
fn number_list(t: &str) -> Option<Vec<f64>> {
    let inner = t.trim().trim_start_matches('[').trim_end_matches(']');
    let mut out = Vec::new();
    for tok in inner.split([',', '[', ']']) {
        let tok = tok.trim();
        if tok.is_empty() {
            continue;
        }
        out.push(tok.parse::<f64>().ok().filter(|v| v.is_finite())?);
    }
    Some(out)
}

/// A value typed by hand for `key` of a `params.toml` item, made into what the table's own
/// reader reads back as the same kind of thing (G1, G2): a word is quoted (he does not type
/// quotes), a number is checked, a list is counted, a rectangle must be the right way round,
/// points come two numbers each; anything else is refused with words that say what is
/// wanted. A value typed in quotes is taken as the word it is.
pub fn typed_value(key: &str, current: Option<&str>, typed: &str) -> Result<String> {
    let t = typed.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        if t[1..t.len() - 1].contains('"') {
            bail!("{key}: a word in quotes cannot hold a quote ({t})");
        }
        return Ok(t.to_string());
    }
    match holds(key, current) {
        Holds::Text => {
            if t.is_empty() {
                bail!("{key} needs a word");
            }
            if t.contains('"') {
                bail!("{key} is a word: write it without quotes inside ({t})");
            }
            Ok(format!("\"{t}\""))
        }
        Holds::Number => {
            let v: f64 = t
                .parse()
                .ok()
                .filter(|v: &f64| v.is_finite())
                .ok_or_else(|| anyhow!("{key} is a number{}, not \"{t}\"", unit(key)))?;
            Ok(params::num(v))
        }
        Holds::Numbers(n) => {
            let form = match key {
                "rect_m" | "box" => " [west, south, east, north]",
                "at_m" | "centre_m" => " [x, y]",
                "size_m" => " [width, depth]",
                _ => "",
            };
            let v = number_list(t)
                .filter(|v| v.len() == n)
                .ok_or_else(|| anyhow!("{key} is {n} numbers{}{form}, not \"{t}\"", unit(key)))?;
            if (key == "rect_m" || key == "box") && (v[0] >= v[2] || v[1] >= v[3]) {
                bail!(
                    "{key}: a rectangle inside out or empty: [west, south, east, north] with west less than east and south less than north, not {t}"
                );
            }
            if key == "size_m" && (v[0] <= 0.0 || v[1] <= 0.0) {
                bail!("size_m is a width and a depth in metres, both more than 0, not {t}");
            }
            Ok(params::list(&v))
        }
        Holds::Points => {
            let v = number_list(t)
                .filter(|v| v.len() >= 4 && v.len() % 2 == 0)
                .ok_or_else(|| {
                    anyhow!(
                        "{key} is points in metres, two numbers each and two points at least, [[x, y], [x, y]], not \"{t}\""
                    )
                })?;
            let pts: Vec<[f64; 2]> = v.chunks(2).map(|c| [c[0], c[1]]).collect();
            Ok(params::point_list(&pts))
        }
        Holds::Other => {
            if t == "true" || t == "false" {
                return Ok(t.to_string());
            }
            if let Ok(v) = t.parse::<f64>()
                && v.is_finite()
            {
                return Ok(params::num(v));
            }
            bail!(
                "{key} holds {} here, which the editor does not write by hand",
                current
                    .map(|c| format!("`{c}`"))
                    .unwrap_or_else(|| "nothing yet".into())
            )
        }
    }
}

/// A cell of `clearings.csv` typed by hand: `points_m` must read as an outline ("x y; x y;
/// x y", three points at least) or, for a circle, as "x y r"; `shape` is `poly` or `circle`.
fn clearing_value(col: &str, shape: &str, typed: &str) -> Result<String> {
    let t = typed.trim();
    match col {
        "shape" if t != "poly" && t != "circle" => {
            bail!("shape is poly (an outline) or circle, not \"{t}\"")
        }
        "points_m" => {
            let parts: Vec<Vec<f64>> = t
                .split(';')
                .map(|p| {
                    p.split_whitespace()
                        .map(|s| s.parse::<f64>().ok().filter(|v| v.is_finite()))
                        .collect::<Option<Vec<f64>>>()
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| anyhow!("points_m is numbers in metres, \"x y; x y; x y\" (or \"x y r\" for a circle), not \"{t}\""))?;
            let ok = if shape == "circle" {
                parts.len() == 1 && parts[0].len() == 3 && parts[0][2] > 0.0
            } else {
                parts.len() >= 3 && parts.iter().all(|p| p.len() == 2)
            };
            if !ok {
                bail!(
                    "points_m of a {shape} is {}, not \"{t}\"",
                    if shape == "circle" {
                        "\"x y r\" (its middle and its radius in metres)"
                    } else {
                        "three points at least, \"x y; x y; x y\" in metres"
                    }
                );
            }
            Ok(t.to_string())
        }
        "key" | "name" | "kind" if t.is_empty() => bail!("{col} needs a word"),
        _ => Ok(t.to_string()),
    }
}

/// Cells of a thing set to values (only the columns the editor may set); the thing's id
/// afterwards (the same: a set moves no line). A hand-typed value is brought into the form
/// the table's reader reads back (`typed_value`), and after the write the thing must still
/// be found at its line: if it is not, the write is taken back and said.
pub fn set(
    zone: &mut Zone,
    journal: &mut Journal,
    lists: &Lists,
    id: &str,
    changes: &[(String, String)],
) -> Result<String> {
    let (file, line) = parse_id(id)?;
    if !zone.files().contains(&file) {
        bail!("no table {file} in this zone");
    }
    let ok = allowed(&file);
    for (c, v) in changes {
        if !ok.contains(&c.as_str()) {
            bail!(
                "{c} of {file} is not a column the editor sets (it sets {})",
                ok.join(", ")
            );
        }
        if v.contains('\n') || v.contains('\r') {
            bail!("a value cannot hold a line end");
        }
    }
    let before = lines_of(zone, &file, line)?;
    let t = thing(zone, id)?;
    editable(&t)?;
    let current = |k: &str| {
        t.cells
            .iter()
            .find(|(c, _)| c == k)
            .map(|(_, v)| v.as_str())
    };
    let mut cs: Vec<(&str, String)> = Vec::new();
    for (c, v) in changes {
        let value = match file.as_str() {
            "params.toml" => typed_value(c, current(c), v)?,
            "clearings.csv" => {
                let shape = changes
                    .iter()
                    .find(|(k, _)| k == "shape")
                    .map(|(_, v)| v.trim())
                    .or_else(|| current("shape"))
                    .unwrap_or("poly");
                clearing_value(c, shape, v)?
            }
            _ => v.clone(),
        };
        cs.push((c.as_str(), value));
    }
    write_set(zone, &file, line, &cs)?;
    if thing(zone, id).is_err() {
        write_replace(zone, &file, line, &before)?;
        bail!(
            "the change was taken back: with it {} ({file} line {}) could not be read as a {} any more (the value does not read as the table needs it)",
            plain_name(&t, lists),
            line + 1,
            t.kind
        );
    }
    let after = lines_of(zone, &file, line)?;
    let words = format!(
        "set {} of {} ({file} line {}) to {}",
        changes
            .iter()
            .map(|(c, _)| c.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        plain_name(&t, lists),
        line + 1,
        cs.iter()
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    journal.push(entry(&file, "set", line, before, after, words))?;
    Ok(id.to_string())
}

/// Metres shifted by `(dx, dy)`, two at a time.
fn shifted(v: &[f64], dx: f64, dy: f64) -> Vec<f64> {
    v.iter()
        .enumerate()
        .map(|(k, x)| if k % 2 == 0 { x + dx } else { x + dy })
        .collect()
}

/// A `points_m` cell of `clearings.csv` ("x y; x y" or a circle's "x y r") shifted, in the
/// cell's own precision; none when the shift is nothing in that precision.
fn shifted_cell(text: &str, dx: f64, dy: f64) -> Option<String> {
    let d = params::precision_of(text);
    let (sx, sy) = (params::snap(dx, d), params::snap(dy, d));
    if sx == 0.0 && sy == 0.0 {
        return None;
    }
    let parts: Vec<String> = text
        .split(';')
        .map(|p| {
            let n: Vec<f64> = p
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            let mut out: Vec<String> = Vec::new();
            for (k, v) in n.iter().enumerate() {
                out.push(params::num_at(
                    match k {
                        0 => v + sx,
                        1 => v + sy,
                        _ => *v,
                    },
                    d,
                ));
            }
            out.join(" ")
        })
        .collect();
    Some(parts.join("; "))
}

/// The values a move writes (`key`, the value's text).
type Values = Vec<(String, String)>;

/// The values that move a `params.toml` item or a clearing by `(dx, dy)` metres: every
/// geometry it has, shifted in its own precision (G3: a drag's 0.01 m on a table of whole
/// metres moves nothing and dirties no number), and the shift as written. An empty list
/// when the shift is nothing in the table's precision.
fn shifted_values(zone: &Zone, t: &Thing, dx: f64, dy: f64) -> Result<(Values, [f64; 2])> {
    let mut cs: Values = Vec::new();
    let mut applied = [0.0, 0.0];
    if t.file == "clearings.csv" {
        let v = t
            .cells
            .iter()
            .find(|(k, _)| k == "points_m")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let d = params::precision_of(v);
        applied = [params::snap(dx, d), params::snap(dy, d)];
        if let Some(cell) = shifted_cell(v, dx, dy) {
            cs.push(("points_m".to_string(), cell));
        }
        return Ok((cs, applied));
    }
    let p = zone
        .params
        .as_ref()
        .ok_or_else(|| anyhow!("no params.toml"))?;
    let item = p
        .item(t.line)
        .ok_or_else(|| anyhow!("no item at line {}", t.line + 1))?;
    let mut geometry = false;
    for key in GEOMETRY {
        let Some(text) = item.get(key) else {
            continue;
        };
        geometry = true;
        // A box of the heart's frame: its numbers are local metres at the frame's scale.
        let scale = if key == "box" {
            zone.frame("heart").map(|(_, s)| s).unwrap_or(1.0)
        } else {
            1.0
        };
        let Some((value, shift)) = shifted_text(key, text, dx / scale, dy / scale) else {
            continue;
        };
        applied = [shift[0] * scale, shift[1] * scale];
        cs.push((key.to_string(), value));
    }
    // A nested table on the item's line (`swathes = { rect_m = [...], along = "y" }`, G4):
    // its geometry shifts with the item's, each value in its own place and precision.
    for (k, v) in &item.pairs {
        if !v.trim_start().starts_with('{') {
            continue;
        }
        let Some(nested) = params::pairs_of(v) else {
            continue;
        };
        let mut text = v.clone();
        let mut changed = false;
        for (nk, nv) in &nested {
            if !GEOMETRY.contains(&nk.as_str()) {
                continue;
            }
            geometry = true;
            let Some((value, _)) = shifted_text(nk, nv, dx, dy) else {
                continue;
            };
            let Some((open, close)) = text.find('{').zip(text.rfind('}')) else {
                continue;
            };
            if let Some((a, b)) = params::value_span(&text[open + 1..close], nk) {
                let (a, b) = (open + 1 + a, open + 1 + b);
                text = format!("{}{value}{}", &text[..a], &text[b..]);
                changed = true;
            }
        }
        if changed {
            cs.push((k.clone(), text));
        }
    }
    if !geometry {
        bail!("{} has nothing the editor can move", t.name);
    }
    Ok((cs, applied))
}

/// The keys of an item that are geometry in metres.
const GEOMETRY: [&str; 6] = ["rect_m", "at_m", "centre_m", "line_m", "points_m", "box"];

/// A geometry value's text shifted by `(dx, dy)` metres in its own precision, with the
/// shift as written; none when the shift is nothing in that precision.
fn shifted_text(key: &str, text: &str, dx: f64, dy: f64) -> Option<(String, [f64; 2])> {
    let d = params::precision_of(text);
    let (sx, sy) = (params::snap(dx, d), params::snap(dy, d));
    if sx == 0.0 && sy == 0.0 {
        return None;
    }
    let s = shifted(&params::numbers(text), sx, sy);
    let value = if key == "line_m" || key == "points_m" {
        let pts: Vec<[f64; 2]> = s.chunks(2).map(|c| [c[0], c[1]]).collect();
        params::point_list_at(&pts, d)
    } else {
        params::list_at(&s, d)
    };
    Some((value, [sx, sy]))
}

/// A thing moved to `(x, y)` and, when given, turned to `yaw`: a row's foot follows the
/// ground (its old height over the ground kept where the built land gives it); a shape of
/// the ground (a plot, a pad, a way, a clearing) is shifted so that its middle lands there.
#[allow(
    clippy::too_many_arguments,
    reason = "the thing, where it goes, how it turns, and the lists that name it"
)]
pub fn move_to(
    zone: &mut Zone,
    journal: &mut Journal,
    lists: &Lists,
    built: Option<&Built>,
    id: &str,
    x: f64,
    y: f64,
    yaw: Option<f64>,
) -> Result<String> {
    let (file, line) = parse_id(id)?;
    if !(x.is_finite() && y.is_finite()) {
        bail!("a place is two numbers");
    }
    if let Some(v) = yaw
        && !v.is_finite()
    {
        bail!("a yaw is a number of degrees (0 east, 90 north)");
    }
    let t = thing(zone, id)?;
    editable(&t)?;
    let before = lines_of(zone, &file, line)?;
    // A yaw brought into 0 to 360 (720 is 0, -90 is 270).
    let yaw = yaw.map(|v| v.rem_euclid(360.0));
    let yaw_v = yaw.unwrap_or(t.yaw);
    // Nothing moved and nothing turned: nothing written, nothing in the journal.
    if (x - t.at[0]).abs() <= 0.05
        && (y - t.at[1]).abs() <= 0.05
        && !yaw.is_some_and(|v| (v - t.yaw).abs() > 0.05)
    {
        return Ok(id.to_string());
    }
    let mut z = t.at[2];
    // Where it stands afterwards (units): the place asked for, or, for an item of the ground,
    // the old place plus the shift as the table's precision writes it.
    let (mut nx, mut ny) = (x, y);
    match file.as_str() {
        "entities.map.txt" | "dressing.csv" | "buildings.csv" => {
            let b = built.ok_or_else(|| {
                anyhow!("no built land to take the ground's height from: press Build first")
            })?;
            let new_ground = b.height(x, y).ok_or_else(|| no_ground(b, x, y))?;
            let over = b.height(t.at[0], t.at[1]).map_or(0.0, |g| t.at[2] - g);
            z = new_ground + over;
            if file == "entities.map.txt" {
                let mut cs = vec![("origin", format!("{} {} {}", num(x), num(y), num(z)))];
                if yaw.is_some() {
                    cs.push(("angle", num(yaw_v)));
                }
                write_set(zone, &file, line, &cs)?;
            } else {
                let mut cs = vec![("x_u", num(x)), ("y_u", num(y)), ("z_u", num(z))];
                if yaw.is_some() {
                    cs.push(("yaw_deg", num(yaw_v)));
                }
                write_set(zone, &file, line, &cs)?;
            }
        }
        _ => {
            let (dx, dy) = ((x - t.at[0]) / U, (y - t.at[1]) / U);
            let mut cs = if matches!(t.shape, Shape::Point) && file == "params.toml" {
                // A point of the fields: its place anew, in the precision it was written in.
                let current = t
                    .cells
                    .iter()
                    .find(|(k, _)| k == "at_m")
                    .map(|(_, v)| v.as_str())
                    .unwrap_or("");
                let d = params::precision_of(current);
                let value = params::list_at(&[x / U, y / U], d);
                (nx, ny) = (params::snap(x / U, d) * U, params::snap(y / U, d) * U);
                if value == current.trim() {
                    Vec::new()
                } else {
                    vec![("at_m".to_string(), value)]
                }
            } else {
                let (cs, applied) = shifted_values(zone, &t, dx, dy)?;
                (nx, ny) = (t.at[0] + applied[0] * U, t.at[1] + applied[1] * U);
                cs
            };
            let turns = yaw.is_some_and(|v| (v - t.yaw).abs() > 0.05) && file == "params.toml";
            if turns {
                cs.push(("yaw".to_string(), params::num(yaw_v)));
            }
            if cs.is_empty() {
                // Nothing moves in the table's own precision (a drag of a few centimetres):
                // nothing written, nothing in the journal.
                return Ok(id.to_string());
            }
            let cs: Vec<(&str, String)> = cs.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            write_set(zone, &file, line, &cs)?;
        }
    }
    let after = lines_of(zone, &file, line)?;
    let name = plain_name(&t, lists);
    let moved = (nx - t.at[0]).abs() > 0.05 || (ny - t.at[1]).abs() > 0.05;
    let turned = yaw.is_some_and(|v| (v - t.yaw).abs() > 0.05);
    let words = match (moved, turned) {
        (true, true) => format!(
            "moved {name} ({file} line {}) from {} to {}, turned from {} to {}",
            line + 1,
            metres(t.at),
            metres([nx, ny, z]),
            num(t.yaw),
            num(yaw_v)
        ),
        (true, false) => format!(
            "moved {name} ({file} line {}) from {} to {}",
            line + 1,
            metres(t.at),
            metres([nx, ny, z])
        ),
        (false, true) => format!(
            "turned {name} ({file} line {}) from {} to {} at {}",
            line + 1,
            num(t.yaw),
            num(yaw_v),
            metres(t.at)
        ),
        // The place written anew in the table's form, the same place (a `[2950.0, 3010]`
        // written as `[2950, 3010]`).
        (false, false) => format!(
            "wrote the place of {name} ({file} line {}) anew at {}",
            line + 1,
            metres(t.at)
        ),
    };
    journal.push(entry(&file, "set", line, before, after, words))?;
    Ok(id.to_string())
}

/// A name nobody of the file has yet: `stem`, `stem 2`, ...
fn fresh_name(taken: &[String], stem: &str) -> String {
    let mut n = 1;
    loop {
        let name = if n == 1 {
            stem.to_string()
        } else {
            format!("{stem} {n}")
        };
        if !taken.contains(&name) {
            return name;
        }
        n += 1;
    }
}

/// A new thing (the kinds of [`New`]). The new thing's id.
pub fn add(
    zone: &mut Zone,
    journal: &mut Journal,
    built: Option<&Built>,
    lists: &Lists,
    new: &New,
) -> Result<String> {
    let New {
        kind,
        what,
        x,
        y,
        yaw,
    } = new;
    let (kind, what, x, y, yaw) = (kind.as_str(), what.as_str(), *x, *y, *yaw);
    let b = built.ok_or_else(|| {
        anyhow!("no built land to take the ground's height from: press Build first")
    })?;
    let ground = b.height(x, y).ok_or_else(|| no_ground(b, x, y))?;
    let (xm, ym) = (x / U, y / U);
    let things = zone.things();
    let taken = |kind: &str| -> Vec<String> {
        things
            .iter()
            .filter(|t| t.kind == kind)
            .map(|t| t.name.clone())
            .collect()
    };
    let q = |s: &str| format!("\"{}\"", s.replace('"', ""));
    let added = |file: &str, line: usize, what: &str, at: [f64; 3]| {
        format!("added {what} ({file} line {}) at {}", line + 1, metres(at))
    };
    match kind {
        "scenery" => {
            if !lists.models.iter().any(|m| m == what) {
                bail!("{what} is not a model of the pack");
            }
            let tb = zone
                .csvs
                .get_mut("dressing.csv")
                .ok_or_else(|| anyhow!("this zone has no dressing.csv"))?;
            let line = tb.append(&[
                ("thing", what.to_string()),
                ("model", what.to_string()),
                ("x_u", num(x)),
                ("y_u", num(y)),
                ("z_u", num(ground)),
                ("yaw_deg", num(yaw)),
                ("scale", "1".into()),
                ("stands_on", "ground".into()),
                ("note", format!("placed in the editor, {}", &now()[..10])),
            ])?;
            tb.save()?;
            let after = vec![tb.line(line).unwrap_or("").to_string()];
            let words = added("dressing.csv", line, what, [x, y, ground]);
            journal.push(entry("dressing.csv", "add", line, Vec::new(), after, words))?;
            Ok(format!("dressing.csv:{}", line + 1))
        }
        "person" => {
            if !lists.creatures.iter().any(|c| c == what) {
                bail!("{what} is not a creature of the content");
            }
            let e = zone
                .entities
                .as_mut()
                .ok_or_else(|| anyhow!("this zone has no entities.map.txt"))?;
            // The encounter's name: the creature's, or "creature#N" for another post of it.
            let n = e
                .blocks
                .iter()
                .filter(|b| b.classname() == "gm_creature" && b.get("creature") == Some(what))
                .count();
            let encounter = if n == 0 {
                what.to_string()
            } else {
                format!("{what}#{}", n + 1)
            };
            let z = ground + 16.0;
            let start = e.append(&[
                ("classname", "gm_creature".into()),
                ("creature", what.into()),
                ("encounter", encounter.clone()),
                ("origin", format!("{} {} {}", num(x), num(y), num(z))),
                ("angle", num(yaw)),
            ])?;
            e.save()?;
            let after = lines_of(zone, "entities.map.txt", start)?;
            let words = format!(
                "added {what} ({encounter}; entities.map.txt line {}) at {}",
                start + 1,
                metres([x, y, z])
            );
            journal.push(entry(
                "entities.map.txt",
                "add",
                start,
                Vec::new(),
                after,
                words,
            ))?;
            Ok(format!("entities.map.txt:{}", start + 1))
        }
        "plot" | "level pad" | "field way" | "field thing" => {
            let (section, array, pairs, name): (&str, &str, Vec<(&str, String)>, String) =
                match kind {
                    "plot" => {
                        let key = fresh_name(&taken("plot"), "new plot");
                        let kind_v = if lists.models.iter().any(|m| m == what) || what.is_empty() {
                            "bo_field".to_string()
                        } else {
                            what.to_string()
                        };
                        (
                            "fields",
                            "plots",
                            vec![
                                ("key", q(&key)),
                                (
                                    "rect_m",
                                    params::list(&[xm - 10.0, ym - 10.0, xm + 10.0, ym + 10.0]),
                                ),
                                ("kind", q(&kind_v)),
                                ("why", q("placed in the editor")),
                            ],
                            key,
                        )
                    }
                    "level pad" => {
                        let key = fresh_name(&taken("level pad"), "new pad");
                        let level = (ground / U * 2.0).round() / 2.0;
                        (
                            "levels",
                            "monastery",
                            vec![
                                ("key", q(&key)),
                                (
                                    "rect_m",
                                    params::list(&[xm - 8.0, ym - 8.0, xm + 8.0, ym + 8.0]),
                                ),
                                ("level_m", params::num(level)),
                                ("note", q("placed in the editor")),
                            ],
                            key,
                        )
                    }
                    "field way" => {
                        let key = fresh_name(&taken("field way"), "new way");
                        (
                            "fields",
                            "ways",
                            vec![
                                ("key", q(&key)),
                                ("line_m", params::point_list(&[[xm, ym], [xm, ym + 20.0]])),
                                ("why", q("placed in the editor")),
                            ],
                            key,
                        )
                    }
                    _ => {
                        if !lists.models.iter().any(|m| m == what) {
                            bail!("{what} is not a model of the pack");
                        }
                        let plot = things
                        .iter()
                        .find(|t| {
                            t.kind == "plot"
                                && matches!(&t.shape, Shape::Rect { x0, y0, x1, y1 } if x >= *x0 && x <= *x1 && y >= *y0 && y <= *y1)
                        })
                        .map(|t| t.name.clone())
                        .ok_or_else(|| anyhow!("a thing of the fields stands in a plot: click inside one"))?;
                        (
                            "fields",
                            "things",
                            vec![
                                ("plot", q(&plot)),
                                ("model", q(what)),
                                ("at_m", params::list(&[xm, ym])),
                                ("yaw", params::num(yaw)),
                                ("why", q("placed in the editor")),
                            ],
                            format!("{what} ({plot})"),
                        )
                    }
                };
            let p = zone
                .params
                .as_mut()
                .ok_or_else(|| anyhow!("this zone has no params.toml"))?;
            let line = p.append(section, array, &pairs)?;
            p.save()?;
            let after = vec![p.line(line).unwrap_or("").to_string()];
            let words = added("params.toml", line, &name, [x, y, 0.0]);
            let mut e = entry("params.toml", "add", line, Vec::new(), after, words);
            e.place = format!("{section}/{array}");
            journal.push(e)?;
            Ok(format!("params.toml:{}", line + 1))
        }
        "clearing" => {
            let tb = zone
                .csvs
                .get_mut("clearings.csv")
                .ok_or_else(|| anyhow!("this zone has no clearings.csv"))?;
            let keys: Vec<String> = tb
                .rows
                .iter()
                .map(|r| tb.get(r, "key").to_string())
                .collect();
            let mut n = keys.len() + 1;
            let key = loop {
                let k = format!("E{n:02}");
                if !keys.contains(&k) {
                    break k;
                }
                n += 1;
            };
            let name = fresh_name(&taken("clearing"), "new clearing");
            let line = tb.append(&[
                ("key", key),
                ("name", name.clone()),
                (
                    "kind",
                    if what.is_empty() {
                        "glade".into()
                    } else {
                        what.to_string()
                    },
                ),
                ("shape", "circle".into()),
                (
                    "points_m",
                    format!("{} {} 20", params::num(xm), params::num(ym)),
                ),
                ("why", "placed in the editor".into()),
            ])?;
            tb.save()?;
            let after = vec![tb.line(line).unwrap_or("").to_string()];
            let words = added("clearings.csv", line, &name, [x, y, 0.0]);
            journal.push(entry(
                "clearings.csv",
                "add",
                line,
                Vec::new(),
                after,
                words,
            ))?;
            Ok(format!("clearings.csv:{}", line + 1))
        }
        other => bail!(
            "nothing of the kind {other} is added: scenery, person, plot, field thing, field way, level pad or clearing"
        ),
    }
}

/// A thing taken out of its table.
pub fn delete(zone: &mut Zone, journal: &mut Journal, lists: &Lists, id: &str) -> Result<()> {
    let (file, line) = parse_id(id)?;
    let t = thing(zone, id)?;
    editable(&t)?;
    let before = lines_of(zone, &file, line)?;
    write_remove(zone, &file, line)?;
    let words = format!(
        "deleted {} ({file} line {}) at {}",
        plain_name(&t, lists),
        line + 1,
        metres(t.at)
    );
    journal.push(entry(&file, "delete", line, before, Vec::new(), words))
}

/// A thing's changes taken back: its lines as they were before the editor touched them, or
/// gone when the editor added it. What was done, in words.
pub fn discard_thing(
    zone: &mut Zone,
    journal: &mut Journal,
    lists: &Lists,
    id: &str,
) -> Result<String> {
    let (file, line) = parse_id(id)?;
    let now_lines = lines_of(zone, &file, line)?;
    let (origin, walked) = journal.origin_of(&file, &now_lines)?;
    let t = thing(zone, id)?;
    let name = plain_name(&t, lists);
    let words = match origin {
        None => {
            write_remove(zone, &file, line)?;
            format!("{name} taken out again (the editor had added it)")
        }
        Some(orig) => {
            write_replace(zone, &file, line, &orig)?;
            format!("{name} put back as it was")
        }
    };
    journal.drop(&walked)?;
    Ok(words)
}

/// A deleted thing put back where it was (or at the end when the file is shorter now).
pub fn restore(zone: &mut Zone, journal: &mut Journal, index: usize) -> Result<String> {
    let e = journal
        .entries
        .get(index)
        .cloned()
        .ok_or_else(|| anyhow!("no such change"))?;
    if e.action != "delete" {
        bail!("that change is not a deletion");
    }
    write_insert(zone, &e.file, e.line, &e.before)?;
    journal.drop(&[index])?;
    Ok(format!("put back: {}", e.words))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A copy of the valley's tables in a directory of the test's own.
    fn copy_of_the_valley(tag: &str) -> PathBuf {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley");
        let dir = std::env::temp_dir().join(format!("gm-editor-edit-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for n in [
            "dressing.csv",
            "buildings.csv",
            "clearings.csv",
            "entities.map.txt",
            "params.toml",
        ] {
            std::fs::copy(src.join(n), dir.join(n)).unwrap();
        }
        dir
    }

    #[test]
    fn things_are_set_deleted_and_put_back_and_only_their_lines_move() {
        let dir = copy_of_the_valley("rows");
        let mut zone = Zone::read(&dir).unwrap();
        let mut journal = Journal::load(&dir.join("journal.json"));
        let lists = lists(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let original = std::fs::read_to_string(dir.join("dressing.csv")).unwrap();
        let t = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "scenery")
            .unwrap();
        // Set: one line differs.
        set(
            &mut zone,
            &mut journal,
            &lists,
            &t.id,
            &[("yaw_deg".into(), "33".into())],
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.join("dressing.csv")).unwrap();
        let differ = original
            .lines()
            .zip(text.lines())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(differ, 1);
        assert_eq!(thing(&zone, &t.id).unwrap().yaw, 33.0);
        // A column the editor does not set is refused; a thing that is not editable too.
        assert!(
            set(
                &mut zone,
                &mut journal,
                &lists,
                &t.id,
                &[("replaces".into(), "x".into())]
            )
            .is_err()
        );
        let area = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "area")
            .unwrap();
        assert!(
            set(
                &mut zone,
                &mut journal,
                &lists,
                &area.id,
                &[("key".into(), "x".into())]
            )
            .is_err()
        );
        // Discard the thing: the file is the original again, the journal empty.
        let words = discard_thing(&mut zone, &mut journal, &lists, &t.id).unwrap();
        assert!(words.contains("put back"), "{words}");
        assert_eq!(
            std::fs::read_to_string(dir.join("dressing.csv")).unwrap(),
            original
        );
        assert!(journal.entries.is_empty());
        // Delete and restore a person: the places file is the original again.
        let original_e = std::fs::read_to_string(dir.join("entities.map.txt")).unwrap();
        let p = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "person")
            .unwrap();
        delete(&mut zone, &mut journal, &lists, &p.id).unwrap();
        assert!(
            zone.things()
                .iter()
                .all(|t| t.name != p.name || t.at != p.at)
        );
        assert_eq!(journal.deleted().len(), 1);
        restore(&mut zone, &mut journal, 0).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("entities.map.txt")).unwrap(),
            original_e
        );
        assert!(journal.entries.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A plot of the fields shifted, a thing of the fields added in it, a clearing shifted, a
    /// level pad added: one line each, and everything the original again after the discards.
    #[test]
    fn the_ground_s_items_are_moved_added_and_put_back() {
        let dir = copy_of_the_valley("ground");
        let mut zone = Zone::read(&dir).unwrap();
        let mut journal = Journal::load(&dir.join("journal.json"));
        let lists = lists(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let original = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let original_c = std::fs::read_to_string(dir.join("clearings.csv")).unwrap();
        let grain = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "plot" && t.name == "grain")
            .unwrap();
        let Shape::Rect { x0, y0, x1, y1 } = grain.shape.clone() else {
            panic!()
        };
        // Moved 3 m east: its rectangle shifts, nothing else of the line.
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &grain.id,
            grain.at[0] + 3.0 * U,
            grain.at[1],
            None,
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let differ: Vec<usize> = original
            .lines()
            .zip(text.lines())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(k, _)| k)
            .collect();
        assert_eq!(differ, vec![grain.line]);
        let moved = thing(&zone, &grain.id).unwrap();
        assert_eq!(
            moved.shape,
            Shape::Rect {
                x0: x0 + 96.0,
                y0,
                x1: x1 + 96.0,
                y1
            }
        );
        assert!(
            text.lines()
                .nth(grain.line)
                .unwrap()
                .contains("why = \"north of the cloister")
        );
        // A haystack added in the (moved) grain plot needs the built land for the ground: refused
        // without it, with a clear sentence.
        let new = New {
            kind: "field thing".into(),
            what: "haystack".into(),
            x: moved.at[0],
            y: moved.at[1],
            yaw: 30.0,
        };
        let e = add(&mut zone, &mut journal, None, &lists, &new).unwrap_err();
        assert!(e.to_string().contains("Build first"), "{e}");
        // A clearing shifted 10 m north: its points_m cell alone.
        let glade = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "clearing" && t.name == "the west glade")
            .unwrap();
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &glade.id,
            glade.at[0],
            glade.at[1] + 10.0 * U,
            None,
        )
        .unwrap();
        let text_c = std::fs::read_to_string(dir.join("clearings.csv")).unwrap();
        let differ: Vec<usize> = original_c
            .lines()
            .zip(text_c.lines())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(k, _)| k)
            .collect();
        assert_eq!(differ, vec![glade.line]);
        let again = thing(&zone, &glade.id).unwrap();
        assert!(
            (again.at[1] - glade.at[1] - 320.0).abs() < 1.0,
            "{} {}",
            again.at[1],
            glade.at[1]
        );
        // Put back, one by one: both files the originals, the journal empty.
        discard_thing(&mut zone, &mut journal, &lists, &glade.id).unwrap();
        discard_thing(&mut zone, &mut journal, &lists, &grain.id).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("params.toml")).unwrap(),
            original
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("clearings.csv")).unwrap(),
            original_c
        );
        assert!(journal.entries.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A turn is logged as a turn, its yaw brought into 0 to 360; a word for a yaw, or a place
    /// that is no number, is refused; a thing has one name in the words (the content's for a
    /// person).
    #[test]
    fn a_turn_is_a_turn_and_a_yaw_is_brought_into_the_circle() {
        let dir = copy_of_the_valley("turn");
        let mut zone = Zone::read(&dir).unwrap();
        let mut journal = Journal::load(&dir.join("journal.json"));
        let lists = lists(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let p = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "person" && t.name.starts_with("prior"))
            .unwrap();
        // A person turns without the built land (no ground needed): refused today, since a
        // row's move asks the ground; so the turn is tried on a plot, which needs none.
        assert!(
            move_to(
                &mut zone,
                &mut journal,
                &lists,
                None,
                &p.id,
                p.at[0],
                p.at[1],
                Some(f64::NAN)
            )
            .is_err()
        );
        let grain = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "plot" && t.name == "grain")
            .unwrap();
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &grain.id,
            grain.at[0],
            grain.at[1],
            Some(450.0),
        )
        .unwrap();
        let words = &journal.entries.last().unwrap().words;
        assert!(
            words.starts_with("turned grain (params.toml line"),
            "{words}"
        );
        assert!(words.contains("from 0 to 90 at"), "{words}");
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &grain.id,
            grain.at[0],
            grain.at[1],
            Some(-90.0),
        )
        .unwrap();
        assert_eq!(thing(&zone, &grain.id).unwrap().yaw, 270.0);
        assert_eq!(plain_name(&p, &lists), "Prior Dobrovit");
        let words = &journal.entries.last().unwrap().words;
        assert!(words.contains("from 90 to 270"), "{words}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The tester's third round (G1 to G3): a word typed without quotes is written quoted; a
    /// word where a number stands is refused and the file untouched; a value that would make
    /// the item vanish is taken back; a drag's dust moves nothing that did not move, and a
    /// line's aligning spaces stay.
    #[test]
    fn hand_typed_values_and_moves_keep_the_table_s_form() {
        let dir = copy_of_the_valley("typed");
        let mut zone = Zone::read(&dir).unwrap();
        let mut journal = Journal::load(&dir.join("journal.json"));
        let lists = lists(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let original = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let grain = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "plot" && t.name == "grain")
            .unwrap();
        // G1: the word quoted; the rest of the line as it was.
        set(
            &mut zone,
            &mut journal,
            &lists,
            &grain.id,
            &[("kind".into(), "bo_grass".into())],
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let line = text.lines().nth(grain.line).unwrap();
        assert!(line.contains("kind = \"bo_grass\""), "{line}");
        assert_eq!(
            line.replace("\"bo_grass\"", "\"bo_field\""),
            original.lines().nth(grain.line).unwrap()
        );
        assert_eq!(thing(&zone, &grain.id).unwrap().model, "bo_grass");
        // G2: a word for a number refused, nothing written; an inside-out rectangle refused.
        let e = set(
            &mut zone,
            &mut journal,
            &lists,
            &grain.id,
            &[("rect_m".into(), "[abc, 3260, 2987, 3297]".into())],
        )
        .unwrap_err()
        .to_string();
        assert!(e.contains("rect_m is 4 numbers"), "{e}");
        assert!(
            set(
                &mut zone,
                &mut journal,
                &lists,
                &grain.id,
                &[("rect_m".into(), "[2989, 3297, 2936, 3260]".into())]
            )
            .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("params.toml")).unwrap(),
            text,
            "a refused value leaves the file as it was"
        );
        assert_eq!(journal.entries.len(), 1);
        // A quoted word where a rectangle stands passes the typing rule but makes the plot
        // vanish from the list: the write is taken back and said.
        let e = set(
            &mut zone,
            &mut journal,
            &lists,
            &grain.id,
            &[("rect_m".into(), "\"wide\"".into())],
        )
        .unwrap_err()
        .to_string();
        assert!(e.contains("taken back"), "{e}");
        assert_eq!(
            std::fs::read_to_string(dir.join("params.toml")).unwrap(),
            text
        );
        assert!(thing(&zone, &grain.id).is_ok());
        assert_eq!(journal.entries.len(), 1);
        // G3: the cart track dragged 2 m east and a third of a unit south: every x + 2, no y
        // touched, whole metres stay whole.
        let road = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "way" && t.name == "cart_track")
            .unwrap();
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &road.id,
            road.at[0] + 2.0 * U + 0.4,
            road.at[1] - 0.3,
            None,
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let line = text.lines().nth(road.line).unwrap();
        assert!(
            line.starts_with("points_m = [[2298, 3340], [2452, 3343], [2602, 3338]"),
            "{line}"
        );
        assert!(
            journal.entries.last().unwrap().words.contains("to "),
            "{}",
            journal.entries.last().unwrap().words
        );
        // The Green's pad: `key = "green",  box = ...` keeps its two aligning spaces when its
        // level is set and when it is moved.
        let green = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "level pad" && t.name == "green")
            .unwrap();
        set(
            &mut zone,
            &mut journal,
            &lists,
            &green.id,
            &[("level_m".into(), "203".into())],
        )
        .unwrap();
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &green.id,
            green.at[0] + 1.0 * U + 0.2,
            green.at[1] + 0.1,
            None,
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let line = text.lines().nth(green.line).unwrap();
        assert!(
            line.contains("key = \"green\",  box = [-41, 150, 43, 246], level_m = 203, note"),
            "{line}"
        );
        // G4: the lower meadow's swathes, a nested table on its line, move with the plot
        // (1 m south: both rectangles' south and north, nothing else of the line).
        let meadow = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "plot" && t.name == "lower meadow")
            .unwrap();
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &meadow.id,
            meadow.at[0] + 0.2,
            meadow.at[1] - 1.0 * U - 0.3,
            None,
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        let line = text.lines().nth(meadow.line).unwrap();
        let was = original.lines().nth(meadow.line).unwrap();
        assert!(
            line.contains("rect_m = [2858, 3605, 2946, 3725], kind = \"bo_grass\", swathes = { rect_m = [2858, 3639, 2946, 3725], along = \"y\""),
            "{line}"
        );
        assert_eq!(
            line.replace("[2858, 3605, 2946, 3725]", "[2858, 3606, 2946, 3726]")
                .replace("[2858, 3639, 2946, 3725]", "[2858, 3640, 2946, 3726]"),
            was
        );
        discard_thing(&mut zone, &mut journal, &lists, &meadow.id).unwrap();
        let text = std::fs::read_to_string(dir.join("params.toml")).unwrap();
        assert_eq!(text.lines().nth(meadow.line).unwrap(), was);
        // A drag of centimetres on a table of whole metres writes nothing.
        let n = journal.entries.len();
        move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &grain.id,
            grain.at[0] + 0.2,
            grain.at[1] - 0.3,
            None,
        )
        .unwrap();
        assert_eq!(journal.entries.len(), n);
        assert_eq!(
            std::fs::read_to_string(dir.join("params.toml")).unwrap(),
            text
        );
        // The way back still leads to the original bytes.
        discard_thing(&mut zone, &mut journal, &lists, &green.id).unwrap();
        discard_thing(&mut zone, &mut journal, &lists, &road.id).unwrap();
        discard_thing(&mut zone, &mut journal, &lists, &grain.id).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("params.toml")).unwrap(),
            original
        );
        assert!(journal.entries.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_lists_name_the_pack_s_models_and_the_content_s_creatures() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let l = lists(&root);
        assert!(
            l.models.iter().any(|m| m == "barrel"),
            "{:?}",
            &l.models[..5]
        );
        assert!(!l.models.iter().any(|m| m.ends_with("_crown")));
        assert!(
            l.creatures.iter().any(|c| c == "prior"),
            "{:?}",
            l.creatures
        );
        assert!(
            l.names
                .iter()
                .any(|(k, n)| k == "prior" && n == "Prior Dobrovit"),
            "{:?}",
            l.names
        );
        assert!(
            l.places
                .iter()
                .any(|(k, n)| k == "green" && n == "The Green"),
            "{:?}",
            &l.places[..3]
        );
        let barrel = l.bounds.iter().find(|(m, _, _)| m == "barrel").unwrap();
        assert_eq!(
            (barrel.1, barrel.2),
            ([-12.0, -12.0, 0.0], [12.0, 12.0, 29.0])
        );
        assert_eq!(
            parse_id("dressing.csv:12").unwrap(),
            ("dressing.csv".into(), 11)
        );
        assert!(parse_id("dressing.csv:0").is_err());
        assert_eq!(num(7752.0), "7752");
        assert_eq!(num(6485.4), "6485.4");
        // A shift is written in the cell's own precision: whole metres stay whole, a drag's
        // centimetres move nothing.
        assert_eq!(
            shifted_cell("2290 2050; 2590 2050", 1.0, -0.5).as_deref(),
            Some("2291 2049; 2591 2049")
        );
        assert_eq!(
            shifted_cell("3960 2520 45", 2.0, 2.0).as_deref(),
            Some("3962 2522 45")
        );
        assert_eq!(
            shifted_cell("2290.5 2050; 2590 2050", 1.0, -0.04).as_deref(),
            Some("2291.5 2050; 2591 2050")
        );
        assert_eq!(shifted_cell("2290 2050; 2590 2050", 0.3, -0.4), None);
        // Hand-typed values (G1, G2): a word is quoted, a number checked, a list counted, a
        // rectangle the right way round.
        assert_eq!(
            typed_value("kind", Some("\"bo_field\""), "bo_grass").unwrap(),
            "\"bo_grass\""
        );
        assert_eq!(
            typed_value("model", None, "haystack").unwrap(),
            "\"haystack\""
        );
        assert_eq!(
            typed_value("kind", None, "\"bo_soil\"").unwrap(),
            "\"bo_soil\""
        );
        assert_eq!(typed_value("level_m", Some("202.5"), "203").unwrap(), "203");
        let e = typed_value("level_m", Some("202.5"), "high")
            .unwrap_err()
            .to_string();
        assert!(e.contains("level_m is a number of metres"), "{e}");
        let e = typed_value("rect_m", Some("[1, 2, 3, 4]"), "[abc, 3260, 2987, 3297]")
            .unwrap_err()
            .to_string();
        assert!(e.contains("rect_m is 4 numbers"), "{e}");
        let e = typed_value("rect_m", None, "[2989, 3297, 2936, 3260]")
            .unwrap_err()
            .to_string();
        assert!(e.contains("inside out"), "{e}");
        assert_eq!(
            typed_value("rect_m", None, "2936, 3260, 2989, 3297").unwrap(),
            "[2936, 3260, 2989, 3297]"
        );
        assert_eq!(
            typed_value(
                "line_m",
                Some("[[1, 2], [3, 4]]"),
                "[[3114, 3597], [3114, 3788]]"
            )
            .unwrap(),
            "[[3114, 3597], [3114, 3788]]"
        );
        let e = typed_value("line_m", None, "[[abc, 3597], [3114, 3788]]")
            .unwrap_err()
            .to_string();
        assert!(e.contains("line_m is points"), "{e}");
        let e = typed_value("yaw", Some("90"), "abc")
            .unwrap_err()
            .to_string();
        assert!(e.contains("degrees"), "{e}");
        assert_eq!(
            typed_value("yaw", Some("\"along:stream\""), "along:x").unwrap(),
            "\"along:x\""
        );
        assert_eq!(
            typed_value("stagger", Some("true"), "false").unwrap(),
            "false"
        );
        assert!(clearing_value("points_m", "poly", "1 2; 3 4").is_err());
        assert!(clearing_value("points_m", "poly", "1 2; 3 4; 5 x").is_err());
        assert_eq!(
            clearing_value("points_m", "circle", "3960 2520 45").unwrap(),
            "3960 2520 45"
        );
        assert!(clearing_value("points_m", "circle", "3960 2520").is_err());
        assert!(clearing_value("shape", "poly", "round").is_err());
        assert_eq!(
            fresh_name(&["new plot".into(), "new plot 2".into()], "new plot"),
            "new plot 3"
        );
    }
}
