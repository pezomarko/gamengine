//! A zone's tables as text (docs/EDITOR.md 2): a CSV table and the places' entity text, read
//! line for line and written back line for line, so that a change to one cell of one row
//! leaves every other byte of the file where it was: the other rows, their order, the
//! comments, the quoting, the line ends. A table read and written unchanged is the same
//! bytes (`the_tables_of_every_land_are_written_back_byte_for_byte`).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};

/// One cell of a row: its text as written (quotes and all) and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub raw: String,
    pub value: String,
}

/// A row of a table: which line it is and its cells.
#[derive(Clone, Debug)]
pub struct Row {
    /// The line's index in the file, from 0.
    pub line: usize,
    pub cells: Vec<Cell>,
}

/// A CSV table, its lines kept as they are.
#[derive(Clone, Debug)]
pub struct Csv {
    pub path: PathBuf,
    /// The file's name (`dressing.csv`).
    pub name: String,
    /// Every line of the file without its end; `ends` says what ended each.
    lines: Vec<String>,
    /// Each line's end (`\n`, `\r\n`, or nothing for the last line of a file without one).
    ends: Vec<&'static str>,
    /// The header's columns.
    pub header: Vec<String>,
    pub rows: Vec<Row>,
    /// The file's text as it was last read or written: a save refuses a file that changed
    /// meanwhile (a hand edit, a `git checkout` under the editor).
    on_disk: String,
}

/// `text` written to `path` in place of `on_disk`: refused when the file's bytes are not
/// `on_disk` any more (changed outside the editor); written to a file beside it and renamed
/// over it, so that a crash never leaves a cut table.
pub fn save_text(path: &Path, on_disk: &str, text: &str) -> Result<()> {
    if let Ok(now) = std::fs::read_to_string(path)
        && now != on_disk
    {
        bail!(
            "{} changed outside the editor since it was read: press Reload, then make the change again",
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
    }
    let tmp = path.with_extension(format!(
        "{}.editing",
        path.extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));
    std::fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))
}

/// A line of a table split into cells: a quoted cell may hold commas and doubled quotes.
pub fn split_cells(line: &str) -> Vec<Cell> {
    let mut out = Vec::new();
    let mut raw = String::new();
    let mut value = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                raw.push_str("\"\"");
                value.push('"');
                chars.next();
            }
            '"' => {
                raw.push('"');
                quoted = !quoted;
            }
            ',' if !quoted => {
                out.push(Cell {
                    raw: std::mem::take(&mut raw),
                    value: std::mem::take(&mut value),
                });
            }
            _ => {
                raw.push(c);
                value.push(c);
            }
        }
    }
    out.push(Cell { raw, value });
    out
}

/// A value as a cell's text: quoted when it needs to be (a comma, a quote, a space at an end).
pub fn quote(value: &str) -> String {
    let needs = value.contains(',')
        || value.contains('"')
        || value.starts_with(' ')
        || value.ends_with(' ');
    if needs {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// A text split into lines and their ends, so that joining them gives the text back.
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

impl Csv {
    /// The table in a file: its first line that is not empty and not a comment is the header.
    pub fn read(path: &Path) -> Result<Csv> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Csv::parse(path, &name, &text)
    }

    pub fn parse(path: &Path, name: &str, text: &str) -> Result<Csv> {
        let (lines, ends) = split_lines(text);
        let header_line = lines
            .iter()
            .position(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .ok_or_else(|| anyhow!("{name}: no header line"))?;
        let header: Vec<String> = split_cells(&lines[header_line])
            .into_iter()
            .map(|c| c.value.trim().to_string())
            .collect();
        let rows = lines
            .iter()
            .enumerate()
            .skip(header_line + 1)
            .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|(k, l)| Row {
                line: k,
                cells: split_cells(l),
            })
            .collect();
        Ok(Csv {
            path: path.to_path_buf(),
            name: name.to_string(),
            lines,
            ends,
            header,
            rows,
            on_disk: text.to_string(),
        })
    }

    /// The column's index, or none.
    pub fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    /// A row's value in a column (empty when the row is short).
    pub fn get<'a>(&self, row: &'a Row, name: &str) -> &'a str {
        self.col(name)
            .and_then(|k| row.cells.get(k))
            .map(|c| c.value.as_str())
            .unwrap_or("")
    }

    /// The file's text as it stands now.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for (l, e) in self.lines.iter().zip(&self.ends) {
            out.push_str(l);
            out.push_str(e);
        }
        out
    }

    /// One line's text.
    pub fn line(&self, k: usize) -> Option<&str> {
        self.lines.get(k).map(String::as_str)
    }

    /// Set cells of the row at line `line`: `changes` are column names and values. Only the
    /// changed cells are written anew; the others keep their text. A row shorter than the
    /// header grows empty cells up to the changed column.
    pub fn set(&mut self, line: usize, changes: &[(&str, String)]) -> Result<()> {
        let r = self
            .rows
            .iter_mut()
            .find(|r| r.line == line)
            .ok_or_else(|| anyhow!("{}: no row at line {}", self.name, line + 1))?;
        for (col, value) in changes {
            let k = self
                .header
                .iter()
                .position(|h| h == col)
                .ok_or_else(|| anyhow!("{}: no column {col}", self.name))?;
            while r.cells.len() <= k {
                r.cells.push(Cell {
                    raw: String::new(),
                    value: String::new(),
                });
            }
            if r.cells[k].value != *value {
                r.cells[k] = Cell {
                    raw: quote(value),
                    value: value.clone(),
                };
            }
        }
        let text: Vec<&str> = r.cells.iter().map(|c| c.raw.as_str()).collect();
        self.lines[line] = text.join(",");
        Ok(())
    }

    /// A new row at the end of the file, its cells by column name (the others empty). The
    /// file ends in a line end afterwards as it did before, or in `\n` if it had none.
    pub fn append(&mut self, values: &[(&str, String)]) -> Result<usize> {
        let mut cells: Vec<Cell> = self
            .header
            .iter()
            .map(|_| Cell {
                raw: String::new(),
                value: String::new(),
            })
            .collect();
        for (col, value) in values {
            let k = self
                .header
                .iter()
                .position(|h| h == col)
                .ok_or_else(|| anyhow!("{}: no column {col}", self.name))?;
            cells[k] = Cell {
                raw: quote(value),
                value: value.clone(),
            };
        }
        let end = match self.ends.last() {
            Some(&"") => {
                // The last line had no end: give it one before the new line.
                let last = self.ends.len() - 1;
                let e = if self.ends.contains(&"\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                self.ends[last] = e;
                e
            }
            Some(&e) => e,
            None => "\n",
        };
        let text: Vec<&str> = cells.iter().map(|c| c.raw.as_str()).collect();
        self.lines.push(text.join(","));
        self.ends.push(end);
        let line = self.lines.len() - 1;
        self.rows.push(Row { line, cells });
        Ok(line)
    }

    /// The row's line at `line` written anew from `text` (a line the editor took from this
    /// file before: its cells are read again).
    pub fn replace_line(&mut self, line: usize, text: &str) -> Result<()> {
        let r = self
            .rows
            .iter_mut()
            .find(|r| r.line == line)
            .ok_or_else(|| anyhow!("{}: no row at line {}", self.name, line + 1))?;
        r.cells = split_cells(text);
        self.lines[line] = text.to_string();
        Ok(())
    }

    /// A row's line put in at `line` (or at the end when the file is shorter now).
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
        for r in &mut self.rows {
            if r.line >= at {
                r.line += 1;
            }
        }
        self.rows.push(Row {
            line: at,
            cells: split_cells(text),
        });
        self.rows.sort_by_key(|r| r.line);
        Ok(())
    }

    /// The row at `line` taken out of the file.
    pub fn remove(&mut self, line: usize) -> Result<()> {
        let k = self
            .rows
            .iter()
            .position(|r| r.line == line)
            .ok_or_else(|| anyhow!("{}: no row at line {}", self.name, line + 1))?;
        self.rows.remove(k);
        self.lines.remove(line);
        self.ends.remove(line);
        for r in &mut self.rows {
            if r.line > line {
                r.line -= 1;
            }
        }
        Ok(())
    }

    /// Written to its file (refused when the file changed outside the editor).
    pub fn save(&mut self) -> Result<()> {
        let text = self.text();
        save_text(&self.path, &self.on_disk, &text)?;
        self.on_disk = text;
        Ok(())
    }
}

/// One block of entity text: `{`, lines of `"key" "value"`, `}`.
#[derive(Clone, Debug)]
pub struct Block {
    /// The line of its `{`.
    pub start: usize,
    /// The line of its `}`.
    pub end: usize,
    /// Its keys and values with the line each stands on.
    pub props: Vec<(String, String, usize)>,
}

impl Block {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.props
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, v, _)| v.as_str())
    }

    pub fn classname(&self) -> &str {
        self.get("classname").unwrap_or("")
    }

    /// `"origin"` as three numbers, or none.
    pub fn origin(&self) -> Option<[f64; 3]> {
        let v: Vec<f64> = self
            .get("origin")?
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        <[f64; 3]>::try_from(v).ok()
    }
}

/// The places' file (`entities.map.txt`), its lines kept as they are.
#[derive(Clone, Debug)]
pub struct Entities {
    pub path: PathBuf,
    lines: Vec<String>,
    ends: Vec<&'static str>,
    pub blocks: Vec<Block>,
    on_disk: String,
}

/// A `"key" "value"` line, or none.
fn key_value(line: &str) -> Option<(String, String)> {
    let t = line.trim();
    let rest = t.strip_prefix('"')?;
    let (k, rest) = rest.split_once('"')?;
    let rest = rest.trim_start().strip_prefix('"')?;
    let v = rest.strip_suffix('"')?;
    if v.contains('"') {
        return None;
    }
    Some((k.to_string(), v.to_string()))
}

impl Entities {
    pub fn read(path: &Path) -> Result<Entities> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Entities::parse(path, &text)
    }

    pub fn parse(path: &Path, text: &str) -> Result<Entities> {
        let (lines, ends) = split_lines(text);
        let mut blocks = Vec::new();
        let mut open: Option<Block> = None;
        for (k, l) in lines.iter().enumerate() {
            let t = l.trim();
            if t.starts_with("//") || t.is_empty() {
                continue;
            }
            if t == "{" {
                if open.is_some() {
                    bail!(
                        "{}: line {}: a block opens inside a block",
                        path.display(),
                        k + 1
                    );
                }
                open = Some(Block {
                    start: k,
                    end: k,
                    props: Vec::new(),
                });
            } else if t == "}" {
                let mut b = open.take().ok_or_else(|| {
                    anyhow!(
                        "{}: line {}: a block closes that never opened",
                        path.display(),
                        k + 1
                    )
                })?;
                b.end = k;
                blocks.push(b);
            } else if let Some(b) = open.as_mut() {
                match key_value(t) {
                    Some((key, value)) => b.props.push((key, value, k)),
                    None => bail!(
                        "{}: line {}: not a \"key\" \"value\" line: {t:?}",
                        path.display(),
                        k + 1
                    ),
                }
            } else {
                bail!(
                    "{}: line {}: text outside a block: {t:?}",
                    path.display(),
                    k + 1
                );
            }
        }
        if open.is_some() {
            bail!("{}: the last block never closes", path.display());
        }
        Ok(Entities {
            path: path.to_path_buf(),
            lines,
            ends,
            blocks,
            on_disk: text.to_string(),
        })
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for (l, e) in self.lines.iter().zip(&self.ends) {
            out.push_str(l);
            out.push_str(e);
        }
        out
    }

    /// The block that starts at `start`.
    pub fn block(&self, start: usize) -> Option<&Block> {
        self.blocks.iter().find(|b| b.start == start)
    }

    /// One line's text.
    pub fn line(&self, k: usize) -> Option<&str> {
        self.lines.get(k).map(String::as_str)
    }

    /// Set keys of the block that starts at `start`: a key the block has is written on its
    /// own line; a new key gets a line before the `}`.
    pub fn set(&mut self, start: usize, changes: &[(&str, String)]) -> Result<()> {
        let k = self
            .blocks
            .iter()
            .position(|b| b.start == start)
            .ok_or_else(|| anyhow!("{}: no block at line {}", self.path.display(), start + 1))?;
        for (key, value) in changes {
            if key.contains('"') || value.contains('"') {
                bail!("a key or a value cannot hold a quote");
            }
            let text = format!("\"{key}\" \"{value}\"");
            let b = &self.blocks[k];
            match b.props.iter().position(|(pk, _, _)| pk == key) {
                Some(p) => {
                    let line = b.props[p].2;
                    self.lines[line] = text;
                    self.blocks[k].props[p].1 = value.clone();
                }
                None => {
                    let at = b.end;
                    self.lines.insert(at, text);
                    self.ends.insert(at, self.ends[at]);
                    self.blocks[k]
                        .props
                        .push((key.to_string(), value.clone(), at));
                    self.blocks[k].end += 1;
                    for b in self.blocks.iter_mut().skip(k + 1) {
                        b.start += 1;
                        b.end += 1;
                        for p in &mut b.props {
                            p.2 += 1;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// A new block at the end of the file.
    pub fn append(&mut self, props: &[(&str, String)]) -> Result<usize> {
        let end = match self.ends.last() {
            Some(&"") => {
                let last = self.ends.len() - 1;
                self.ends[last] = "\n";
                "\n"
            }
            Some(&e) => e,
            None => "\n",
        };
        let start = self.lines.len();
        self.lines.push("{".into());
        self.ends.push(end);
        let mut out = Vec::new();
        for (key, value) in props {
            if key.contains('"') || value.contains('"') {
                bail!("a key or a value cannot hold a quote");
            }
            out.push((key.to_string(), value.clone(), self.lines.len()));
            self.lines.push(format!("\"{key}\" \"{value}\""));
            self.ends.push(end);
        }
        let close = self.lines.len();
        self.lines.push("}".into());
        self.ends.push(end);
        self.blocks.push(Block {
            start,
            end: close,
            props: out,
        });
        Ok(start)
    }

    /// The block that starts at `start` written anew from `lines` (a block the editor took
    /// from this file before, `{` to `}`).
    pub fn replace_block_lines(&mut self, start: usize, lines: &[String]) -> Result<()> {
        self.remove(start)?;
        self.insert_block_lines(start, lines)
    }

    /// A block's lines put in at `start` (or at the end when the file is shorter now), read
    /// as the file's are.
    pub fn insert_block_lines(&mut self, start: usize, lines: &[String]) -> Result<()> {
        let at = start.min(self.lines.len());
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
        for (k, l) in lines.iter().enumerate() {
            self.lines.insert(at + k, l.clone());
            self.ends.insert(at + k, end);
        }
        let text = self.text();
        let again = Entities::parse(&self.path, &text)?;
        self.blocks = again.blocks;
        Ok(())
    }

    /// The block that starts at `start` taken out, with its lines.
    pub fn remove(&mut self, start: usize) -> Result<()> {
        let k = self
            .blocks
            .iter()
            .position(|b| b.start == start)
            .ok_or_else(|| anyhow!("{}: no block at line {}", self.path.display(), start + 1))?;
        let b = self.blocks.remove(k);
        let n = b.end - b.start + 1;
        self.lines.drain(b.start..=b.end);
        self.ends.drain(b.start..=b.end);
        for b in self.blocks.iter_mut().skip(k) {
            b.start -= n;
            b.end -= n;
            for p in &mut b.props {
                p.2 -= n;
            }
        }
        Ok(())
    }

    pub fn save(&mut self) -> Result<()> {
        let text = self.text();
        save_text(&self.path, &self.on_disk, &text)?;
        self.on_disk = text;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every land's inputs in the repository: `assets/land/*`.
    fn lands() -> Vec<PathBuf> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land");
        let mut out: Vec<PathBuf> = std::fs::read_dir(&root)
            .expect("assets/land")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        out.sort();
        assert!(!out.is_empty());
        out
    }

    /// The writer's proof: every table and every places file of every land, read and
    /// written back, is the same bytes.
    #[test]
    fn the_tables_of_every_land_are_written_back_byte_for_byte() {
        let mut n = 0;
        for land in lands() {
            for e in std::fs::read_dir(&land).unwrap().filter_map(|e| e.ok()) {
                let p = e.path();
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                let text = std::fs::read_to_string(&p).unwrap();
                if name.ends_with(".csv") {
                    let t = Csv::parse(&p, &name, &text)
                        .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
                    assert_eq!(t.text(), text, "{}", p.display());
                    n += 1;
                } else if name == "entities.map.txt" {
                    let t = Entities::parse(&p, &text)
                        .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
                    assert_eq!(t.text(), text, "{}", p.display());
                    assert!(!t.blocks.is_empty());
                    n += 1;
                }
            }
        }
        assert!(n >= 20, "{n} files read");
    }

    /// One cell changed: only that line differs, and the rest of the file is as it was.
    #[test]
    fn one_cell_changed_changes_one_line() {
        let valley = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley");
        let p = valley.join("dressing.csv");
        let text = std::fs::read_to_string(&p).unwrap();
        let mut t = Csv::read(&p).unwrap();
        let row = t.rows[3].clone();
        let was = t.get(&row, "x_u").to_string();
        t.set(
            row.line,
            &[("x_u", "12345".into()), ("yaw_deg", "90".into())],
        )
        .unwrap();
        let after = t.text();
        let (a, b): (Vec<&str>, Vec<&str>) = (text.lines().collect(), after.lines().collect());
        assert_eq!(a.len(), b.len());
        let differ: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
        assert_eq!(differ, vec![row.line]);
        assert_ne!(was, "12345");
        assert_eq!(t.get(&t.rows[3], "x_u"), "12345");
        assert_eq!(t.get(&t.rows[3], "yaw_deg"), "90");
        // A quoted cell keeps its quotes when it is not the one changed.
        let note_was = row.cells.last().unwrap().raw.clone();
        assert_eq!(t.rows[3].cells.last().unwrap().raw, note_was);

        let p = valley.join("entities.map.txt");
        let text = std::fs::read_to_string(&p).unwrap();
        let mut e = Entities::read(&p).unwrap();
        let b = e
            .blocks
            .iter()
            .find(|b| b.classname() == "gm_creature")
            .cloned()
            .unwrap();
        e.set(b.start, &[("origin", "1 2 3".into())]).unwrap();
        let after = e.text();
        let (a, c): (Vec<&str>, Vec<&str>) = (text.lines().collect(), after.lines().collect());
        let differ: Vec<usize> = (0..a.len()).filter(|&k| a[k] != c[k]).collect();
        assert_eq!(differ.len(), 1);
        assert_eq!(c[differ[0]], "\"origin\" \"1 2 3\"");
        assert_eq!(e.block(b.start).unwrap().origin(), Some([1.0, 2.0, 3.0]));
    }

    /// A save refuses a file that changed outside the editor since it was read, and writes
    /// through a file beside the table (nothing of the table is ever cut).
    #[test]
    fn a_save_refuses_a_file_changed_outside_the_editor() {
        let dir = std::env::temp_dir().join(format!("gm-editor-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.csv");
        std::fs::write(&p, "a,b\n1,2\n3,4\n").unwrap();
        let mut t = Csv::read(&p).unwrap();
        t.set(1, &[("b", "9".into())]).unwrap();
        t.save().unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "a,b\n1,9\n3,4\n");
        assert!(
            !dir.join("t.csv.editing").exists(),
            "the file beside the table is gone"
        );
        // A hand change meanwhile: the next save is refused and the hand change stays.
        std::fs::write(&p, "a,b\n1,9\n3,5\n").unwrap();
        t.set(2, &[("a", "7".into())]).unwrap();
        let e = t.save().unwrap_err().to_string();
        assert!(e.contains("changed outside the editor"), "{e}");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "a,b\n1,9\n3,5\n");
        // Read anew, the change goes through.
        let mut t = Csv::read(&p).unwrap();
        t.set(2, &[("a", "7".into())]).unwrap();
        t.save().unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "a,b\n1,9\n7,5\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rows_are_added_and_removed_and_the_rest_stands() {
        let p = Path::new("t.csv");
        let text = "# a comment\na,b,c\n1,2,\"x, y\"\n4,5,6";
        let mut t = Csv::parse(p, "t.csv", text).unwrap();
        assert_eq!(t.rows.len(), 2);
        assert_eq!(t.get(&t.rows[0], "c"), "x, y");
        let line = t
            .append(&[("a", "7".into()), ("c", "he said \"no\"".into())])
            .unwrap();
        assert_eq!(line, 4);
        assert_eq!(
            t.text(),
            "# a comment\na,b,c\n1,2,\"x, y\"\n4,5,6\n7,,\"he said \"\"no\"\"\"\n"
        );
        t.remove(3).unwrap();
        assert_eq!(
            t.text(),
            "# a comment\na,b,c\n1,2,\"x, y\"\n7,,\"he said \"\"no\"\"\"\n"
        );
        assert_eq!(t.rows[1].line, 3);
        assert_eq!(t.get(&t.rows[1], "a"), "7");
        t.set(3, &[("b", "8".into())]).unwrap();
        assert_eq!(t.line(3), Some("7,8,\"he said \"\"no\"\"\""));

        let p = Path::new("e.txt");
        let text = "// head\n{\n\"classname\" \"gm_spawn\"\n\"origin\" \"1 2 3\"\n}\n{\n\"classname\" \"gm_goal\"\n}\n";
        let mut e = Entities::parse(p, text).unwrap();
        assert_eq!(e.text(), text);
        e.set(5, &[("angle", "90".into())]).unwrap();
        assert_eq!(
            e.text(),
            "// head\n{\n\"classname\" \"gm_spawn\"\n\"origin\" \"1 2 3\"\n}\n{\n\"classname\" \"gm_goal\"\n\"angle\" \"90\"\n}\n"
        );
        let s = e
            .append(&[
                ("classname", "gm_creature".into()),
                ("origin", "4 5 6".into()),
            ])
            .unwrap();
        assert_eq!(s, 9);
        e.remove(1).unwrap();
        assert_eq!(
            e.text(),
            "// head\n{\n\"classname\" \"gm_goal\"\n\"angle\" \"90\"\n}\n{\n\"classname\" \"gm_creature\"\n\"origin\" \"4 5 6\"\n}\n"
        );
        assert_eq!(e.blocks[1].start, 5);
        assert_eq!(e.blocks[1].props[1].2, 7);
    }
}
