//! `params.toml` read line for line (docs/EDITOR.md 6): the valley keeps its fields, its
//! level pads, its ways and its placed things as arrays of inline tables, one item a line
//! (`  { key = "grain", rect_m = [2956, 3677, 3027, 3786], kind = "bo_field", why = "..." },`),
//! so that an item can be shown and one of its values changed without a TOML writer, which
//! would move every comment and every line of the file. Only items written one a line are
//! read; anything else is left as it is.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};

/// One item of an array of a section: its line and its top-level pairs as written.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// The section (`fields`, `levels`) and the array (`plots`, `monastery`).
    pub section: String,
    pub array: String,
    /// The item's line, from 0.
    pub line: usize,
    /// Its keys and their value texts, as written (`"grain"`, `[2956, 3677, 3027, 3786]`).
    pub pairs: Vec<(String, String)>,
}

impl Item {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// A string value without its quotes.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.get(key).map(unquote)
    }

    /// A value's numbers, in order (`[1, 2]` gives 1 and 2; `[[1, 2], [3, 4]]` all four).
    pub fn numbers(&self, key: &str) -> Vec<f64> {
        numbers(self.get(key).unwrap_or(""))
    }

    /// A value's points (`[[x, y], [x, y]]`).
    pub fn points(&self, key: &str) -> Vec<[f64; 2]> {
        let n = self.numbers(key);
        n.chunks(2)
            .filter(|c| c.len() == 2)
            .map(|c| [c[0], c[1]])
            .collect()
    }
}

pub fn unquote(v: &str) -> &str {
    v.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(v)
}

pub fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| {
        !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == 'x')
    })
    .filter(|s| !s.is_empty())
    .filter_map(|s| {
        if let Some(h) = s.strip_prefix("0x") {
            u64::from_str_radix(h, 16).ok().map(|v| v as f64)
        } else {
            s.parse().ok()
        }
    })
    .collect()
}

/// The code of a line: what stands before a `#` that is not inside a string.
fn code(line: &str) -> &str {
    let mut quoted = false;
    for (k, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..k],
            _ => {}
        }
    }
    line
}

/// The top-level pairs of an inline table `{ k = v, k = v }` (nested tables and arrays kept
/// whole as text), or none when the text is not one.
pub fn pairs_of(line: &str) -> Option<Vec<(String, String)>> {
    let t = code(line).trim().trim_end_matches(',').trim();
    let inner = t.strip_prefix('{')?.strip_suffix('}')?;
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut quoted = false;
    let mut start = 0;
    let bytes: Vec<char> = inner.chars().collect();
    let mut k = 0;
    let cut = |a: usize, b: usize, out: &mut Vec<(String, String)>| {
        let piece: String = bytes[a..b].iter().collect();
        let piece = piece.trim();
        if piece.is_empty() {
            return;
        }
        if let Some((key, value)) = piece.split_once('=') {
            out.push((key.trim().to_string(), value.trim().to_string()));
        }
    };
    while k < bytes.len() {
        match bytes[k] {
            '"' => quoted = !quoted,
            '[' | '{' if !quoted => depth += 1,
            ']' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                cut(start, k, &mut out);
                start = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    cut(start, bytes.len(), &mut out);
    Some(out)
}

/// Where `key`'s value stands in the inside of an inline table (`inner` is the text between
/// its braces): the byte range of the value's text, trimmed, or none when the key is not
/// there. The same walk as `pairs_of`, so that the two agree on what a value is.
pub fn value_span(inner: &str, key: &str) -> Option<(usize, usize)> {
    let mut depth = 0i32;
    let mut quoted = false;
    let mut start = 0;
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    for (k, ch) in inner.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '[' | '{' if !quoted => depth += 1,
            ']' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                pieces.push((start, k));
                start = k + 1;
            }
            _ => {}
        }
    }
    pieces.push((start, inner.len()));
    for (a, b) in pieces {
        let piece = &inner[a..b];
        let Some(eq) = piece.find('=') else {
            continue;
        };
        if piece[..eq].trim() != key {
            continue;
        }
        let v = &piece[eq + 1..];
        let lead = v.len() - v.trim_start().len();
        let trail = v.len() - v.trim_end().len();
        return Some((a + eq + 1 + lead, b - trail));
    }
    None
}

/// The decimals a number is written with in the tables (`3613.5` has one, `3340` none).
pub fn decimals(text: &str) -> usize {
    text.trim()
        .split_once('.')
        .map(|(_, d)| d.trim_end_matches(|c: char| !c.is_ascii_digit()).len())
        .unwrap_or(0)
}

/// The finest decimals among the numbers of a value's text, at most 2: the table's own
/// precision, in which a shift is written (docs/EDITOR.md 6).
pub fn precision_of(text: &str) -> usize {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter(|s| s.parse::<f64>().is_ok())
        .map(decimals)
        .max()
        .unwrap_or(0)
        .min(2)
}

/// A shift brought to `d` decimals (a drag of 0.01 m on a table of whole metres is no
/// shift at all).
pub fn snap(v: f64, d: usize) -> f64 {
    let step = 10f64.powi(d as i32);
    (v * step).round() / step
}

/// A number written with at most `d` decimals, trailing zeros off (`3616.0` is `3616`).
pub fn num_at(v: f64, d: usize) -> String {
    let s = format!("{:.*}", d, snap(v, d));
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    if s == "-0" { "0".to_string() } else { s }
}

/// Numbers as `[a, b]` at `d` decimals.
pub fn list_at(v: &[f64], d: usize) -> String {
    let n: Vec<String> = v.iter().map(|x| num_at(*x, d)).collect();
    format!("[{}]", n.join(", "))
}

/// Points as `[[x, y], [x, y]]` at `d` decimals.
pub fn point_list_at(p: &[[f64; 2]], d: usize) -> String {
    let n: Vec<String> = p
        .iter()
        .map(|q| format!("[{}, {}]", num_at(q[0], d), num_at(q[1], d)))
        .collect();
    format!("[{}]", n.join(", "))
}

/// The file, its lines kept, and every item of every array written one a line.
#[derive(Clone, Debug)]
pub struct Params {
    pub path: PathBuf,
    lines: Vec<String>,
    ends: Vec<&'static str>,
    pub items: Vec<Item>,
    /// The file's text as last read or written (`tables::save_text`).
    on_disk: String,
}

fn split_lines(text: &str) -> (Vec<String>, Vec<&'static str>) {
    let mut lines = Vec::new();
    let mut ends = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        match rest.find('\n') {
            Some(k) => {
                let line = &rest[..k];
                if let Some(l) = line.strip_suffix('\r') {
                    lines.push(l.to_string());
                    ends.push("\r\n");
                } else {
                    lines.push(line.to_string());
                    ends.push("\n");
                }
                rest = &rest[k + 1..];
            }
            None => {
                lines.push(rest.to_string());
                ends.push("");
                rest = "";
            }
        }
    }
    (lines, ends)
}

impl Params {
    pub fn read(path: &Path) -> Result<Params> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Params::parse(path, &text)
    }

    pub fn parse(path: &Path, text: &str) -> Result<Params> {
        let (lines, ends) = split_lines(text);
        let mut p = Params {
            path: path.to_path_buf(),
            lines,
            ends,
            items: Vec::new(),
            on_disk: text.to_string(),
        };
        p.index();
        Ok(p)
    }

    /// The items found again from the lines.
    fn index(&mut self) {
        self.items.clear();
        let mut section = String::new();
        let mut array: Option<String> = None;
        for (k, l) in self.lines.iter().enumerate() {
            let c = code(l).trim();
            if c.is_empty() {
                continue;
            }
            if let Some(s) = c.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = s.trim().to_string();
                array = None;
                continue;
            }
            if let Some(a) = array.as_ref() {
                if c == "]" || c.starts_with(']') {
                    array = None;
                } else if c.starts_with('{')
                    && let Some(pairs) = pairs_of(l)
                {
                    self.items.push(Item {
                        section: section.clone(),
                        array: a.clone(),
                        line: k,
                        pairs,
                    });
                }
                continue;
            }
            if let Some((key, value)) = c.split_once('=')
                && !key.trim().contains(' ')
            {
                let key = key.trim().trim_matches('"').to_string();
                if value.trim() == "[" {
                    array = Some(key);
                } else if !section.is_empty() {
                    // A plain `key = value` line of a section (`points_m = [[...]]` of a road,
                    // `heart = { origin_m = ... }` of the frames): an item with no array.
                    self.items.push(Item {
                        section: section.clone(),
                        array: String::new(),
                        line: k,
                        pairs: vec![(key, value.trim().to_string())],
                    });
                }
            }
        }
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for (l, e) in self.lines.iter().zip(&self.ends) {
            out.push_str(l);
            out.push_str(e);
        }
        out
    }

    pub fn line(&self, k: usize) -> Option<&str> {
        self.lines.get(k).map(String::as_str)
    }

    /// The item at `line`.
    pub fn item(&self, line: usize) -> Option<&Item> {
        self.items.iter().find(|i| i.line == line)
    }

    /// One value of the item at `line` written anew in the value's own place, so that the
    /// line's other text, its spacing and its comment stay as they are (a key the item lacks
    /// is put before its `why` or `note`, or last).
    pub fn set(&mut self, line: usize, key: &str, value: &str) -> Result<()> {
        let item = self
            .item(line)
            .cloned()
            .ok_or_else(|| anyhow!("{}: no item at line {}", self.path.display(), line + 1))?;
        if value.contains('\n') || value.contains('#') && !value.starts_with('"') {
            bail!("a value cannot hold a line end or a comment");
        }
        let l = self.lines[line].clone();
        let c = code(&l);
        let comment = &l[c.len()..];
        if item.array.is_empty() {
            // A plain line: `key = value`, the key as it stands.
            let (k, _) = &item.pairs[0];
            if k != key {
                bail!("line {} holds {k}, not {key}", line + 1);
            }
            let head = c.split_once('=').map(|(h, _)| h).unwrap_or("");
            self.lines[line] = format!("{head}= {value}{comment}");
            self.index();
            return Ok(());
        }
        let open = c
            .find('{')
            .ok_or_else(|| anyhow!("line {} is not an item", line + 1))?;
        let close = c
            .rfind('}')
            .ok_or_else(|| anyhow!("line {} is not an item", line + 1))?;
        let new = match value_span(&c[open + 1..close], key) {
            Some((a, b)) => {
                // The value's own bytes replaced, nothing else of the line touched (G3: a
                // rebuilt line lost the aligning spaces after `key = "green",`).
                let (a, b) = (open + 1 + a, open + 1 + b);
                format!("{}{value}{}{comment}", &c[..a], &c[b..])
            }
            None => {
                let mut pairs = item.pairs.clone();
                let at = pairs
                    .iter()
                    .position(|(k, _)| k == "why" || k == "note")
                    .unwrap_or(pairs.len());
                pairs.insert(at, (key.to_string(), value.to_string()));
                let inner: Vec<String> = pairs.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                format!(
                    "{}{{ {} }}{}{}",
                    &c[..open],
                    inner.join(", "),
                    &c[close + 1..],
                    comment
                )
            }
        };
        self.lines[line] = new;
        self.index();
        Ok(())
    }

    /// A new item appended to an array of a section (before its closing `]`), its pairs as
    /// given; the new item's line.
    pub fn append(
        &mut self,
        section: &str,
        array: &str,
        pairs: &[(&str, String)],
    ) -> Result<usize> {
        // The array's closing line: the first `]` after its opening, in the section.
        let mut in_section = false;
        let mut open: Option<usize> = None;
        let mut close: Option<usize> = None;
        for (k, l) in self.lines.iter().enumerate() {
            let c = code(l).trim();
            if let Some(s) = c.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                in_section = s.trim() == section;
                continue;
            }
            if !in_section {
                continue;
            }
            if open.is_none() {
                if let Some((key, value)) = c.split_once('=')
                    && value.trim() == "["
                    && key.trim().trim_matches('"') == array
                {
                    open = Some(k);
                }
            } else if c.starts_with(']') {
                close = Some(k);
                break;
            }
        }
        let close = close
            .ok_or_else(|| anyhow!("{}: no array {array} in [{section}]", self.path.display()))?;
        let inner: Vec<String> = pairs.iter().map(|(k, v)| format!("{k} = {v}")).collect();
        let end = self
            .ends
            .get(close.saturating_sub(1))
            .copied()
            .filter(|e| !e.is_empty())
            .unwrap_or("\n");
        self.lines
            .insert(close, format!("  {{ {} }},", inner.join(", ")));
        self.ends.insert(close, end);
        self.index();
        Ok(close)
    }

    /// The item at `line` taken out.
    pub fn remove(&mut self, line: usize) -> Result<()> {
        self.item(line)
            .ok_or_else(|| anyhow!("{}: no item at line {}", self.path.display(), line + 1))?;
        self.lines.remove(line);
        self.ends.remove(line);
        self.index();
        Ok(())
    }

    /// The line at `line` written anew from `text` (one the editor took from this file).
    pub fn replace_line(&mut self, line: usize, text: &str) -> Result<()> {
        if line >= self.lines.len() {
            bail!("no line {}", line + 1);
        }
        self.lines[line] = text.to_string();
        self.index();
        Ok(())
    }

    /// A line put in at `line` (or at the end).
    pub fn insert_line(&mut self, line: usize, text: &str) -> Result<()> {
        let at = line.min(self.lines.len());
        let end = self
            .ends
            .get(at.saturating_sub(1))
            .copied()
            .filter(|e| !e.is_empty())
            .unwrap_or("\n");
        if at == self.lines.len()
            && let Some(last) = self.ends.last_mut()
            && last.is_empty()
        {
            *last = end;
        }
        self.lines.insert(at, text.to_string());
        self.ends.insert(at, end);
        self.index();
        Ok(())
    }

    /// Written to its file (refused when the file changed outside the editor).
    pub fn save(&mut self) -> Result<()> {
        let text = self.text();
        crate::tables::save_text(&self.path, &self.on_disk, &text)?;
        self.on_disk = text;
        Ok(())
    }
}

/// Numbers as the tables write them: whole when they are, else to two decimals.
pub fn list(v: &[f64]) -> String {
    let n: Vec<String> = v.iter().map(|x| num(*x)).collect();
    format!("[{}]", n.join(", "))
}

pub fn num(v: f64) -> String {
    if (v - v.round()).abs() < 0.005 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').to_string()
    }
}

/// Points as `[[x, y], [x, y]]`.
pub fn point_list(p: &[[f64; 2]]) -> String {
    let n: Vec<String> = p
        .iter()
        .map(|q| format!("[{}, {}]", num(q[0]), num(q[1])))
        .collect();
    format!("[{}]", n.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valley() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley/params.toml")
    }

    #[test]
    fn the_valley_s_params_are_read_and_written_back_byte_for_byte() {
        let p = valley();
        let text = std::fs::read_to_string(&p).unwrap();
        let t = Params::parse(&p, &text).unwrap();
        assert_eq!(t.text(), text);
        let plots: Vec<&Item> = t
            .items
            .iter()
            .filter(|i| i.section == "fields" && i.array == "plots")
            .collect();
        assert!(plots.len() >= 10, "{}", plots.len());
        let grain = plots
            .iter()
            .find(|i| i.text("key") == Some("grain"))
            .unwrap();
        assert_eq!(
            grain.numbers("rect_m"),
            vec![2956.0, 3677.0, 3027.0, 3786.0]
        );
        assert_eq!(grain.text("kind"), Some("bo_field"));
        let levels: Vec<&Item> = t.items.iter().filter(|i| i.section == "levels").collect();
        assert!(
            levels
                .iter()
                .any(|i| i.array == "monastery" && i.text("key") == Some("church"))
        );
        let ways: Vec<&Item> = t
            .items
            .iter()
            .filter(|i| i.section == "fields" && i.array == "ways")
            .collect();
        assert_eq!(
            ways[0].points("line_m"),
            vec![[3114.0, 3597.0], [3114.0, 3788.0]]
        );
        let things: Vec<&Item> = t
            .items
            .iter()
            .filter(|i| i.section == "fields" && i.array == "things")
            .collect();
        assert!(things.iter().any(|i| i.text("model") == Some("scarecrow")));
        let people: Vec<&Item> = t.items.iter().filter(|i| i.section == "people").collect();
        assert!(people.len() >= 20);
        // A road's line and a frame are plain lines of their sections.
        let road = t
            .items
            .iter()
            .find(|i| i.section == "roads.cart_track" && i.get("points_m").is_some())
            .unwrap();
        assert_eq!(road.points("points_m")[0], [2296.0, 3340.0]);
        let frame = t
            .items
            .iter()
            .find(|i| i.section == "frame" && i.get("heart").is_some())
            .unwrap();
        let fp = pairs_of(frame.get("heart").unwrap()).unwrap();
        assert_eq!(fp[0], ("origin_m".into(), "[2430, 2133]".into()));
    }

    #[test]
    fn a_plain_line_s_value_is_set_and_its_comment_stays() {
        let p = valley();
        let text = std::fs::read_to_string(&p).unwrap();
        let mut t = Params::parse(&p, &text).unwrap();
        let road = t
            .items
            .iter()
            .find(|i| i.section == "roads.precinct_east" && i.get("points_m").is_some())
            .cloned()
            .unwrap();
        t.set(
            road.line,
            "points_m",
            &point_list(&[[3266.0, 3614.0], [3300.0, 3613.5], [3346.0, 3612.0]]),
        )
        .unwrap();
        let after = t.text();
        let (a, b): (Vec<&str>, Vec<&str>) = (text.lines().collect(), after.lines().collect());
        let differ: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
        assert_eq!(differ, vec![road.line]);
        assert_eq!(
            b[road.line],
            "points_m = [[3266, 3614], [3300, 3613.5], [3346, 3612]]"
        );
        assert!(t.set(road.line, "kind", "\"x\"").is_err());
    }

    #[test]
    fn one_value_set_changes_one_line_and_the_comment_stays() {
        let p = valley();
        let text = std::fs::read_to_string(&p).unwrap();
        let mut t = Params::parse(&p, &text).unwrap();
        let grain = t
            .items
            .iter()
            .find(|i| i.array == "plots" && i.text("key") == Some("grain"))
            .cloned()
            .unwrap();
        t.set(
            grain.line,
            "rect_m",
            &list(&[2950.0, 3677.0, 3027.0, 3786.5]),
        )
        .unwrap();
        let after = t.text();
        let (a, b): (Vec<&str>, Vec<&str>) = (text.lines().collect(), after.lines().collect());
        let differ: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
        assert_eq!(differ, vec![grain.line]);
        let item = t.item(grain.line).unwrap();
        assert_eq!(item.numbers("rect_m"), vec![2950.0, 3677.0, 3027.0, 3786.5]);
        assert_eq!(item.text("why"), grain.text("why"));
        assert!(
            b[grain.line].ends_with(a[grain.line].rsplit('}').next().unwrap()),
            "the tail stays"
        );
        // Added and removed: the rest stands.
        let line = t
            .append(
                "fields",
                "things",
                &[
                    ("plot", "\"meadow\"".into()),
                    ("model", "\"haystack\"".into()),
                    ("at_m", list(&[3210.0, 3700.0])),
                    ("yaw", "15".into()),
                ],
            )
            .unwrap();
        assert_eq!(t.item(line).unwrap().text("model"), Some("haystack"));
        assert!(t.line(line + 1).unwrap().trim_start().starts_with(']'));
        t.remove(line).unwrap();
        t.replace_line(grain.line, a[grain.line]).unwrap();
        assert_eq!(t.text(), text);
    }

    #[test]
    fn inline_tables_are_split_at_the_top_level() {
        let p = pairs_of(r#"  { key = "a, b", rect_m = [1, 2, 3, 4], swathes = { rect_m = [5, 6], along = "x" }, why = "c # d" },  # a comment"#).unwrap();
        assert_eq!(p[0], ("key".into(), "\"a, b\"".into()));
        assert_eq!(p[1], ("rect_m".into(), "[1, 2, 3, 4]".into()));
        assert_eq!(p[2].1, "{ rect_m = [5, 6], along = \"x\" }");
        assert_eq!(p[3].1, "\"c # d\"");
        assert_eq!(
            numbers("[[3114, 3597.5], [3114, 3788]]"),
            vec![3114.0, 3597.5, 3114.0, 3788.0]
        );
        assert_eq!(num(3786.5), "3786.5");
        assert_eq!(list(&[1.0, 2.25]), "[1, 2.25]");
        assert_eq!(point_list(&[[1.0, 2.0]]), "[[1, 2]]");
        assert!(pairs_of("plots = [").is_none());
        // A value's own place on the line (G3: the spacing round it stays).
        let inner =
            r#" key = "green",  box = [-42, 150, 42, 246], level_m = 202.5, note = "a, b" "#;
        let (a, b) = value_span(inner, "box").unwrap();
        assert_eq!(&inner[a..b], "[-42, 150, 42, 246]");
        let (a, b) = value_span(inner, "note").unwrap();
        assert_eq!(&inner[a..b], "\"a, b\"");
        assert!(value_span(inner, "why").is_none());
        // The table's precision and a shift written in it.
        assert_eq!(precision_of("[2296, 3340]"), 0);
        assert_eq!(precision_of("[[3266, 3614], [3300, 3613.5]]"), 1);
        assert_eq!(precision_of("[3745.5, 2.25]"), 2);
        assert_eq!(precision_of("2290 2050; 2590 2050"), 0);
        assert_eq!(snap(2.03125, 0), 2.0);
        assert_eq!(snap(-0.0094, 0), 0.0);
        assert_eq!(snap(1.96, 1), 2.0);
        assert_eq!(num_at(3339.99, 0), "3340");
        assert_eq!(num_at(-0.004, 0), "0");
        assert_eq!(num_at(3615.5, 1), "3615.5");
        assert_eq!(num_at(3616.0, 1), "3616");
        assert_eq!(list_at(&[2936.0, 3260.0], 0), "[2936, 3260]");
        assert_eq!(point_list_at(&[[2298.0, 3340.0]], 0), "[[2298, 3340]]");
    }
}
