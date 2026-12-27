//! The grips' table as the bench holds it: read with the holds of `anims.toml`, changed in
//! memory, and saved ([`super::write`] makes the text). What is saved is read back before it
//! takes the old file's place, and nothing that somebody else wrote is written over.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use gm_content::grips::{
    BackRow, BlowRow, Grips, HoldRow, KeyRow, KickRow, Laid, PropRow, Reach, SecondRow, StanceRow,
};

use super::toml::{self, Item, Section};
use super::write::written;

/// What the bench changes: the holds' rows, the weapons' own and the blows' paths.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    pub holds: BTreeMap<String, HoldRow>,
    pub props: BTreeMap<String, PropRow>,
    pub blows: BTreeMap<String, BlowRow>,
}

/// The names of the rows of `now` that are not the same in `was`, and of those it lost.
fn apart<R: PartialEq>(
    kind: &str,
    was: &BTreeMap<String, R>,
    now: &BTreeMap<String, R>,
) -> Vec<String> {
    let gone = was.keys().filter(|k| !now.contains_key(*k));
    let other = (now.iter())
        .filter(|(k, row)| was.get(*k) != Some(row))
        .map(|(k, _)| k);
    other.chain(gone).map(|k| format!("{kind} {k}")).collect()
}

impl Rows {
    fn of(grips: &Grips) -> Rows {
        Rows {
            holds: grips.holds.clone(),
            props: grips.props.clone(),
            blows: grips.blows.clone(),
        }
    }

    /// The names of the rows that differ from those of `was`.
    pub fn apart(&self, was: &Rows) -> Vec<String> {
        let mut out = apart("hold", &was.holds, &self.holds);
        out.extend(apart("weapon", &was.props, &self.props));
        out.extend(apart("blow", &was.blows, &self.blows));
        out
    }
}

pub struct Table {
    /// Where it is saved.
    pub path: PathBuf,
    /// The file as the bench last read or wrote it.
    text: String,
    /// The rows as the file has them.
    pub saved: Rows,
    /// The rows as they are now.
    pub rows: Rows,
    /// Which prop is of which hold.
    of: BTreeMap<String, Vec<String>>,
    /// The blows of the file that named their edge at some moments only, which nothing
    /// reads: their rows here leave it to the wrist.
    pub mended: Vec<String>,
}

/// Where a save went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// Nothing was to be written.
    Nothing,
    /// Into the file that was opened.
    There,
    /// The file was gone: written there anew.
    Anew,
    /// Somebody else had changed the file: beside it, and the bench goes on with that one.
    Beside,
}

/// As a number is kept and written: four decimals (a direction's angle to a hundredth of a
/// degree).
pub fn tidy(v: f32) -> f32 {
    let v = (f64::from(v) * 1e4).round() / 1e4;
    // (No -0.)
    v as f32 + 0.0
}

/// A blow that names its edge at some of its moments and not at the others.
fn half_edged(row: &BlowRow) -> bool {
    let edged = row.keys.iter().filter(|k| k.edge.is_some()).count();
    edged != 0 && edged != row.keys.len()
}

impl Table {
    /// The table at `path`, with the holds of the `anims.toml` beside it, or of `content`
    /// where there is none beside it.
    pub fn open(path: &Path, content: &Path) -> Result<Table, String> {
        // (Whole: it is found again when the directory the bench was started in is gone.)
        let path = std::path::absolute(path).unwrap_or(path.to_path_buf());
        let text = read_file(&path)?;
        let beside = path.with_file_name("anims.toml");
        let anims = match beside.is_file() {
            true => read_file(&beside)?,
            false => read_file(&content.join("anims.toml"))?,
        };
        let bad = |e: String| format!("{}: {e}", path.display());
        let mut grips = grips(&text, &anims).map_err(bad)?;
        let saved = Rows::of(&grips);
        // (The bench wrote such a table until 2026-12-28; whoever has one is not shut out.)
        let mut mended = Vec::new();
        for (name, row) in grips.blows.iter_mut().filter(|(_, row)| half_edged(row)) {
            row.keys.iter_mut().for_each(|k| k.edge = None);
            mended.push(name.clone());
        }
        let problems = grips.problems();
        if !problems.is_empty() {
            return Err(bad(problems.join("; ")));
        }
        Ok(Table {
            text,
            saved,
            rows: Rows::of(&grips),
            of: grips.of,
            mended,
            path,
        })
    }

    /// The whole table with these rows in it.
    pub fn with(&self, rows: &Rows) -> Grips {
        Grips {
            holds: rows.holds.clone(),
            props: rows.props.clone(),
            blows: rows.blows.clone(),
            of: self.of.clone(),
        }
    }

    /// The props of each hold.
    pub fn of(&self) -> &BTreeMap<String, Vec<String>> {
        &self.of
    }

    pub fn changed(&self) -> bool {
        self.rows != self.saved
    }

    /// The names of the rows that differ from the file's.
    pub fn changes(&self) -> Vec<String> {
        self.rows.apart(&self.saved)
    }

    /// A text that is about to take the file's place, read back: refused where its rows are
    /// not the bench's, or are none that gm-content takes. Whatever the writer does wrong,
    /// the old file stays and the bench says so.
    pub fn check(&self, text: &str) -> Result<(), String> {
        let back = rows_of(text).map_err(|e| {
            let rows = self.changes().join(", ");
            format!("{rows} cannot be written into this file ({e}); the file is as it was")
        })?;
        let wrong = back.apart(&self.rows);
        if !wrong.is_empty() {
            let rows = wrong.join(", ");
            return Err(format!(
                "{rows} would not be in the file as it is here; the file is as it was"
            ));
        }
        match self.with(&back).problems().into_iter().next() {
            Some(first) => Err(first),
            None => Ok(()),
        }
    }

    /// The changed rows written into the file; which, and where. Never over what somebody
    /// else wrote there meanwhile, and never a text that does not read back as it is here.
    pub fn save(&mut self) -> Result<(Vec<String>, Saved), String> {
        let changes = self.changes();
        let file = end_of_links(&self.path);
        let there = std::fs::read(&file);
        let gone = (there.as_ref()).is_err_and(|e| e.kind() == ErrorKind::NotFound);
        if changes.is_empty() && !gone {
            return Ok((changes, Saved::Nothing));
        }
        let text = written(&self.text, &self.saved, &self.rows)?;
        self.check(&text)?;
        let (to, saved) = match there {
            _ if gone => (file, Saved::Anew),
            Ok(bytes) if bytes == self.text.as_bytes() => (file, Saved::There),
            _ => (free_name(&self.path), Saved::Beside),
        };
        put(&to, &text).map_err(|e| format!("{}: {e}", to.display()))?;
        if saved == Saved::Beside {
            self.path = to;
        }
        self.text = text;
        self.saved = self.rows.clone();
        Ok((changes, saved))
    }
}

/// The file a path leads to, through whatever links: that one is written, and the link stays
/// a link.
fn end_of_links(path: &Path) -> PathBuf {
    let mut at = path.to_path_buf();
    for _ in 0..16 {
        let Ok(to) = std::fs::read_link(&at) else {
            break;
        };
        at = at.parent().unwrap_or(Path::new("")).join(to);
    }
    at
}

/// A name beside `path` that no file has: `my-grips.mine-1.toml`.
fn free_name(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = |n: u32| path.with_file_name(format!("{stem}.mine-{n}.toml"));
    let free = (1..).map(name).find(|p| !p.exists());
    free.unwrap_or_else(|| name(0))
}

/// A file written whole: beside its place, onto the disk, then renamed. (A full disk or a
/// lost current leaves the old one.)
fn put(to: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = to.with_extension("toml.part");
    let done = std::fs::File::create(&part).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&part, to)
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

fn read_file(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The rows of a table's text, as gm-content reads them. A prop's `fit` is left out: it is
/// the built model's, and the bench draws those.
fn rows_of(text: &str) -> Result<Rows, String> {
    let mut out = Rows::default();
    for s in toml::read(text)? {
        let (kind, name) = match s.path.as_slice() {
            [] => continue,
            [kind, name] => (kind.as_str(), name.clone()),
            other => return Err(format!("[{}] is no row of this table", other.join("."))),
        };
        let bad = |e: String| format!("[{kind}.{name}]: {e}");
        let twice = match kind {
            "hold" => (out.holds.insert(name.clone(), hold(&s).map_err(bad)?)).is_some(),
            "prop" => (out.props.insert(name.clone(), prop(&s).map_err(bad)?)).is_some(),
            "blow" => (out.blows.insert(name.clone(), blow(&s).map_err(bad)?)).is_some(),
            _ => return Err(format!("[{kind}.{name}] is no row of this table")),
        };
        if twice {
            return Err(format!("[{kind}.{name}] is written twice"));
        }
    }
    Ok(out)
}

/// The whole table: its rows, with the holds of an `anims.toml`.
pub fn grips(text: &str, anims: &str) -> Result<Grips, String> {
    let rows = rows_of(text)?;
    let mut out = Grips {
        holds: rows.holds,
        props: rows.props,
        blows: rows.blows,
        ..Grips::default()
    };
    let anims = toml::read(anims).map_err(|e| format!("anims.toml: {e}"))?;
    for s in anims.iter().filter(|s| s.path == ["holds"]) {
        for (hold, props) in &s.entries {
            out.of.insert(hold.clone(), props.texts());
        }
    }
    Ok(out)
}

fn number(of: Option<&Item>) -> f32 {
    of.and_then(Item::num).unwrap_or(0.0)
}

fn word(of: Option<&Item>) -> Option<String> {
    of.and_then(Item::text).map(str::to_string)
}

fn three(of: &Item, key: &str) -> Result<[f32; 3], String> {
    let v = of.get(key).and_then(Item::nums::<3>);
    v.ok_or(format!("`{key}` is three numbers"))
}

fn edge(of: &Item) -> Result<Option<[f32; 3]>, String> {
    of.get("edge").map(|_| three(of, "edge")).transpose()
}

fn stance(of: &Item) -> Result<StanceRow, String> {
    Ok(StanceRow {
        at: three(of, "at")?,
        to: three(of, "to")?,
        edge: edge(of)?,
        two: of.get("two").is_some_and(Item::yes),
        turn: number(of.get("turn")),
        states: of.get("states").map(Item::texts),
    })
}

fn back(of: Option<&Item>) -> Option<BackRow> {
    let of = of?;
    Some(BackRow {
        way: match of.get("way").and_then(Item::text) {
            Some("up") => Laid::Up,
            Some("flat") => Laid::Flat,
            _ => Laid::Down,
        },
        lean: of.get("lean").and_then(Item::num),
        roll: number(of.get("roll")),
    })
}

fn hold(s: &Section) -> Result<HoldRow, String> {
    Ok(HoldRow {
        hand: word(s.get("hand")),
        turn: number(s.get("turn")),
        roll: number(s.get("roll")),
        shape: word(s.get("shape")),
        two: s.get("two").map(Item::texts).unwrap_or_default(),
        stance: s.get("stance").map(stance).transpose()?,
        guard: s.get("guard").map(stance).transpose()?,
        view: s.get("view").map(stance).transpose()?,
        kick: s.get("kick").map(|k| KickRow {
            back: number(k.get("back")),
            up: number(k.get("up")),
            secs: number(k.get("secs")),
        }),
        back: back(s.get("back")),
        second: s.get("second").map(|k| SecondRow {
            apart: number(k.get("apart")),
            palm: word(k.get("palm")),
            slide: k.get("slide").and_then(Item::num).unwrap_or(1.0),
        }),
    })
}

fn reach(of: Option<&Item>) -> Option<Reach> {
    let of = of?;
    let pair = of.nums::<2>().map(Reach::Off);
    of.num().map(Reach::Along).or(pair)
}

fn prop(s: &Section) -> Result<PropRow, String> {
    Ok(PropRow {
        fit: None,
        palm: reach(s.get("palm")),
        radius: s.get("radius").and_then(Item::num).ok_or("no `radius`")?,
        second: reach(s.get("second")),
        radius2: s.get("radius2").and_then(Item::num),
        back: back(s.get("back")),
        turn: number(s.get("turn")),
        roll: number(s.get("roll")),
    })
}

fn key(of: &Item) -> Result<KeyRow, String> {
    Ok(KeyRow {
        t: of.get("t").and_then(Item::num).ok_or("a key without `t`")?,
        at: three(of, "at")?,
        to: three(of, "to")?,
        edge: edge(of)?,
        turn: number(of.get("turn")),
        lean: number(of.get("lean")),
        slide: number(of.get("slide")),
    })
}

fn blow(s: &Section) -> Result<BlowRow, String> {
    let keys = s.get("keys").map(Item::list).unwrap_or_default();
    Ok(BlowRow {
        two: s.get("two").is_some_and(Item::yes),
        keys: keys.iter().map(key).collect::<Result<_, _>>()?,
    })
}
