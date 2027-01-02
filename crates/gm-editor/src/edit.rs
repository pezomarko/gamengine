//! Changing things (docs/EDITOR.md 5): a row of `dressing.csv` or `buildings.csv`, or a
//! `gm_creature` block of `entities.map.txt`, moved, turned, set, added or deleted, written to
//! its own line and noted in the journal; a thing's changes taken back from the journal.
//! Every write goes through `tables.rs`, so the file's other bytes stay where they were.

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use crate::journal::{Entry, Journal, now};
use crate::land::Built;
use crate::things::{Thing, U, Zone};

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

/// The columns of a table the editor may set.
fn allowed(file: &str) -> &'static [&'static str] {
    match file {
        "dressing.csv" | "buildings.csv" => &[
            "x_u", "y_u", "z_u", "yaw_deg", "scale", "model", "thing", "place", "note",
        ],
        "entities.map.txt" => &["origin", "angle", "creature", "encounter"],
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

/// What to add, where: `scenery` (a model of the pack) or `person` (a creature of the
/// content), at `(x, y)` units, facing `yaw`.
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

/// The thing at `id`, as the tables have it now.
pub fn thing(zone: &Zone, id: &str) -> Result<Thing> {
    zone.things()
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| anyhow!("no thing {id} (the tables may have changed: reload)"))
}

/// The lines a thing is written on.
fn lines_of(zone: &Zone, file: &str, line: usize) -> Result<Vec<String>> {
    if file == "entities.map.txt" {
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
    } else {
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
    }
}

/// Cells of a thing set to values (only the columns the editor may set); the thing's id
/// afterwards (the same: a set moves no line).
pub fn set(
    zone: &mut Zone,
    journal: &mut Journal,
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
    if !t.editable {
        bail!(
            "{} ({}) is shown, not changed by the editor",
            t.name,
            t.kind
        );
    }
    let cs: Vec<(&str, String)> = changes
        .iter()
        .map(|(c, v)| (c.as_str(), v.clone()))
        .collect();
    if file == "entities.map.txt" {
        let e = zone.entities.as_mut().unwrap();
        e.set(line, &cs)?;
        e.save()?;
    } else {
        let tb = zone.csvs.get_mut(&file).unwrap();
        tb.set(line, &cs)?;
        tb.save()?;
    }
    let after = lines_of(zone, &file, line)?;
    let words = format!(
        "set {} of {} ({file} line {}) to {}",
        changes
            .iter()
            .map(|(c, _)| c.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        t.name,
        line + 1,
        changes
            .iter()
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    journal.push(entry(&file, "set", line, before, after, words))?;
    Ok(id.to_string())
}

/// A thing moved to `(x, y)` and, when given, turned to `yaw`: its foot follows the ground
/// (its old height over the ground kept where the built land gives it).
pub fn move_to(
    zone: &mut Zone,
    journal: &mut Journal,
    built: Option<&Built>,
    id: &str,
    x: f64,
    y: f64,
    yaw: Option<f64>,
) -> Result<String> {
    let (file, line) = parse_id(id)?;
    let t = thing(zone, id)?;
    if !t.editable {
        bail!(
            "{} ({}) is shown, not changed by the editor",
            t.name,
            t.kind
        );
    }
    let b = built.ok_or_else(|| {
        anyhow!("no built land to take the ground's height from: press Build first")
    })?;
    let new_ground = b.height(x, y).ok_or_else(|| {
        anyhow!(
            "no ground under {:.0}, {:.0} (off the land, or a hole)",
            x,
            y
        )
    })?;
    let over = b.height(t.at[0], t.at[1]).map_or(0.0, |g| t.at[2] - g);
    let z = new_ground + over;
    let before = lines_of(zone, &file, line)?;
    let yaw_v = yaw.unwrap_or(t.yaw);
    if file == "entities.map.txt" {
        let e = zone.entities.as_mut().unwrap();
        let mut cs = vec![("origin", format!("{} {} {}", num(x), num(y), num(z)))];
        if yaw.is_some() {
            cs.push(("angle", num(yaw_v)));
        }
        e.set(line, &cs)?;
        e.save()?;
    } else {
        let tb = zone
            .csvs
            .get_mut(&file)
            .ok_or_else(|| anyhow!("no table {file}"))?;
        let mut cs = vec![("x_u", num(x)), ("y_u", num(y)), ("z_u", num(z))];
        if yaw.is_some() {
            cs.push(("yaw_deg", num(yaw_v)));
        }
        tb.set(line, &cs)?;
        tb.save()?;
    }
    let after = lines_of(zone, &file, line)?;
    let mut words = format!(
        "moved {} ({file} line {}) from {} to {}",
        t.name,
        line + 1,
        metres(t.at),
        metres([x, y, z])
    );
    if let Some(v) = yaw
        && (v - t.yaw).abs() > 0.05
    {
        words.push_str(&format!(", turned from {} to {}", num(t.yaw), num(v)));
    }
    journal.push(entry(&file, "set", line, before, after, words))?;
    Ok(id.to_string())
}

/// A new thing: a model of the pack as a row of `dressing.csv` (its foot on the ground), or a
/// creature of the content as a `gm_creature` block (16 units over the ground, as the valley
/// posts its people). The new thing's id.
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
    let ground = b.height(x, y).ok_or_else(|| {
        anyhow!(
            "no ground under {:.0}, {:.0} (off the land, or a hole)",
            x,
            y
        )
    })?;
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
            let words = format!(
                "added {what} (dressing.csv line {}) at {}",
                line + 1,
                metres([x, y, ground])
            );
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
        other => bail!("nothing of the kind {other} is added: scenery or person"),
    }
}

/// A thing taken out of its table.
pub fn delete(zone: &mut Zone, journal: &mut Journal, id: &str) -> Result<()> {
    let (file, line) = parse_id(id)?;
    let t = thing(zone, id)?;
    if !t.editable {
        bail!(
            "{} ({}) is shown, not changed by the editor",
            t.name,
            t.kind
        );
    }
    let before = lines_of(zone, &file, line)?;
    if file == "entities.map.txt" {
        let e = zone.entities.as_mut().unwrap();
        e.remove(line)?;
        e.save()?;
    } else {
        let tb = zone
            .csvs
            .get_mut(&file)
            .ok_or_else(|| anyhow!("no table {file}"))?;
        tb.remove(line)?;
        tb.save()?;
    }
    let words = format!(
        "deleted {} ({file} line {}) at {}",
        t.name,
        line + 1,
        metres(t.at)
    );
    journal.push(entry(&file, "delete", line, before, Vec::new(), words))
}

/// A thing's changes taken back: its lines as they were before the editor touched them, or
/// gone when the editor added it. What was done, in words.
pub fn discard_thing(zone: &mut Zone, journal: &mut Journal, id: &str) -> Result<String> {
    let (file, line) = parse_id(id)?;
    let now_lines = lines_of(zone, &file, line)?;
    let (origin, walked) = journal.origin_of(&file, &now_lines)?;
    let t = thing(zone, id)?;
    let words = match origin {
        None => {
            if file == "entities.map.txt" {
                let e = zone.entities.as_mut().unwrap();
                e.remove(line)?;
                e.save()?;
            } else {
                let tb = zone.csvs.get_mut(&file).unwrap();
                tb.remove(line)?;
                tb.save()?;
            }
            format!("{} taken out again (the editor had added it)", t.name)
        }
        Some(orig) => {
            if file == "entities.map.txt" {
                let e = zone.entities.as_mut().unwrap();
                e.replace_block_lines(line, &orig)?;
                e.save()?;
            } else {
                let tb = zone.csvs.get_mut(&file).unwrap();
                tb.replace_line(line, &orig[0])?;
                tb.save()?;
            }
            format!("{} put back as it was", t.name)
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
    if e.file == "entities.map.txt" {
        let en = zone
            .entities
            .as_mut()
            .ok_or_else(|| anyhow!("no entities.map.txt"))?;
        en.insert_block_lines(e.line, &e.before)?;
        en.save()?;
    } else {
        let tb = zone
            .csvs
            .get_mut(&e.file)
            .ok_or_else(|| anyhow!("no table {}", e.file))?;
        tb.insert_line(e.line, &e.before[0])?;
        tb.save()?;
    }
    journal.drop(&[index])?;
    Ok(format!("put back: {}", e.words))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A copy of the valley's tables in a directory of the test's own.
    fn copy_of_the_valley() -> PathBuf {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley");
        let dir = std::env::temp_dir().join(format!("gm-editor-edit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for n in [
            "dressing.csv",
            "buildings.csv",
            "entities.map.txt",
            "params.toml",
        ] {
            std::fs::copy(src.join(n), dir.join(n)).unwrap();
        }
        dir
    }

    #[test]
    fn things_are_set_deleted_and_put_back_and_only_their_lines_move() {
        let dir = copy_of_the_valley();
        let mut zone = Zone::read(&dir).unwrap();
        let mut journal = Journal::load(&dir.join("journal.json"));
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
                &area.id,
                &[("key".into(), "x".into())]
            )
            .is_err()
        );
        // Discard the thing: the file is the original again, the journal empty.
        let words = discard_thing(&mut zone, &mut journal, &t.id).unwrap();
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
        delete(&mut zone, &mut journal, &p.id).unwrap();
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
    }
}
