//! The grips' table as the bench holds it: read with the holds of `anims.toml`, changed in
//! memory, and written back over the places of the numbers that changed. Every other byte
//! of the file stays as it was, its comments and its spacing with it.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use gm_content::grips::{
    BackRow, BlowRow, Grips, HoldRow, KeyRow, KickRow, Laid, PropRow, Reach, SecondRow, StanceRow,
};

use super::toml::{self, Item, Section};

/// What the bench changes: the holds' rows and the blows' paths.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    pub holds: BTreeMap<String, HoldRow>,
    pub blows: BTreeMap<String, BlowRow>,
}

pub struct Table {
    pub path: PathBuf,
    text: String,
    /// The rows as the file has them.
    pub saved: Rows,
    /// The rows as they are now.
    pub rows: Rows,
    /// The rest of the table: the props' rows, and which prop is of which hold.
    rest: Grips,
}

/// As a number is kept and written: four decimals (a direction's angle to a hundredth of a
/// degree).
pub fn tidy(v: f32) -> f32 {
    let v = (f64::from(v) * 1e4).round() / 1e4;
    // (No -0.)
    v as f32 + 0.0
}

impl Table {
    /// The table at `path`, with the holds of the `anims.toml` beside it, or of `content`
    /// where there is none beside it.
    pub fn open(path: &Path, content: &Path) -> Result<Table, String> {
        let text = read_file(path)?;
        let beside = path.with_file_name("anims.toml");
        let anims = match beside.is_file() {
            true => read_file(&beside)?,
            false => read_file(&content.join("anims.toml"))?,
        };
        let grips = grips(&text, &anims).map_err(|e| format!("{}: {e}", path.display()))?;
        let problems = grips.problems();
        if !problems.is_empty() {
            return Err(format!("{}: {}", path.display(), problems.join("; ")));
        }
        let rows = Rows {
            holds: grips.holds.clone(),
            blows: grips.blows.clone(),
        };
        Ok(Table {
            path: path.to_path_buf(),
            text,
            saved: rows.clone(),
            rows,
            rest: grips,
        })
    }

    /// The whole table with these rows in it.
    pub fn with(&self, rows: &Rows) -> Grips {
        Grips {
            holds: rows.holds.clone(),
            blows: rows.blows.clone(),
            ..self.rest.clone()
        }
    }

    /// The props of each hold.
    pub fn of(&self) -> &BTreeMap<String, Vec<String>> {
        &self.rest.of
    }

    pub fn changed(&self) -> bool {
        self.rows != self.saved
    }

    /// The names of the rows that differ from the file's.
    pub fn changes(&self) -> Vec<String> {
        let holds = (self.rows.holds.iter())
            .filter(|(k, row)| self.saved.holds.get(*k) != Some(row))
            .map(|(k, _)| format!("hold {k}"));
        let blows = (self.rows.blows.iter())
            .filter(|(k, row)| self.saved.blows.get(*k) != Some(row))
            .map(|(k, _)| format!("blow {k}"));
        holds.chain(blows).collect()
    }

    /// The changed rows written into the file; which. Refused where a row is out of the
    /// table's ranges, and where somebody else changed the file since it was opened.
    pub fn save(&mut self) -> Result<Vec<String>, String> {
        let changes = self.changes();
        if changes.is_empty() {
            return Ok(changes);
        }
        let problems = self.with(&self.rows).problems();
        if let Some(first) = problems.first() {
            return Err(first.clone());
        }
        if read_file(&self.path)? != self.text {
            return Err("the file was changed by somebody else since the bench opened it".into());
        }
        let text = written(&self.text, &self.saved, &self.rows)?;
        // (Beside the file, then renamed: a full disk leaves the table whole.)
        let part = self.path.with_extension("toml.part");
        std::fs::write(&part, &text).map_err(|e| format!("{}: {e}", part.display()))?;
        std::fs::rename(&part, &self.path).map_err(|e| format!("{}: {e}", self.path.display()))?;
        self.text = text;
        self.saved = self.rows.clone();
        Ok(changes)
    }
}

fn read_file(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The rows of a table's text, as gm-content reads them. A prop's `fit` is left out: it is
/// the built model's, and the bench draws those.
pub fn grips(text: &str, anims: &str) -> Result<Grips, String> {
    let mut out = Grips::default();
    for s in toml::read(text)? {
        let (kind, name) = match s.path.as_slice() {
            [] => continue,
            [kind, name] => (kind.as_str(), name.clone()),
            other => return Err(format!("[{}] is no row of this table", other.join("."))),
        };
        let bad = |e: String| format!("[{kind}.{name}]: {e}");
        match kind {
            "hold" => _ = out.holds.insert(name.clone(), hold(&s).map_err(bad)?),
            "prop" => _ = out.props.insert(name.clone(), prop(&s).map_err(bad)?),
            "blow" => _ = out.blows.insert(name.clone(), blow(&s).map_err(bad)?),
            _ => return Err(format!("[{kind}.{name}] is no row of this table")),
        }
    }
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

/// A number as the table writes one: `16`, `-0.3`.
fn num(v: f32) -> String {
    format!("{}", tidy(v))
}

/// A number of a list or a time, with its point: `1.0`, `0.48`.
fn real(v: f32) -> String {
    let text = num(v);
    match text.contains('.') {
        true => text,
        false => format!("{text}.0"),
    }
}

fn vector(v: [f32; 3]) -> String {
    format!("[{}]", v.map(real).join(", "))
}

fn key_text(k: &KeyRow) -> String {
    let mut out = format!(
        "{{ t = {:.2}, at = {}, to = {}",
        k.t,
        vector(k.at),
        vector(k.to)
    );
    if let Some(edge) = k.edge {
        out += &format!(", edge = {}", vector(edge));
    }
    out += &format!(", turn = {}", num(k.turn));
    for (name, v) in [("lean", k.lean), ("slide", k.slide)] {
        if v != 0.0 {
            out += &format!(", {name} = {}", num(v));
        }
    }
    out + " }"
}

/// Places of the text and what is written over them.
type Edits = Vec<(Range<usize>, String)>;

/// The text with the rows `now` where it had the rows `was`.
pub fn written(text: &str, was: &Rows, now: &Rows) -> Result<String, String> {
    let sections = toml::read(text)?;
    let mut edits = Edits::new();
    for s in &sections {
        let [kind, name] = s.path.as_slice() else {
            continue;
        };
        match kind.as_str() {
            "hold" => {
                if let (Some(a), Some(b)) = (was.holds.get(name), now.holds.get(name)) {
                    hold_edits(s, a, b, &mut edits);
                }
            }
            "blow" => {
                if let (Some(a), Some(b)) = (was.blows.get(name), now.blows.get(name)) {
                    let keys = s.get("keys").ok_or("a blow without `keys`")?;
                    keys_edits(text, keys.list(), (&a.keys, &b.keys), &mut edits);
                }
            }
            _ => {}
        }
    }
    // From the end to the front, so that the places before stay where they are.
    edits.sort_by_key(|(at, _)| (at.start, at.end));
    let mut out = text.to_string();
    for (at, with) in edits.into_iter().rev() {
        out.replace_range(at, &with);
    }
    Ok(out)
}

fn hold_edits(s: &Section, was: &HoldRow, now: &HoldRow, edits: &mut Edits) {
    for (key, a, b) in [("turn", was.turn, now.turn), ("roll", was.roll, now.roll)] {
        if a == b {
            continue;
        }
        match s.get(key) {
            Some(item) => edits.push((item.span.clone(), num(b))),
            None => edits.push((s.body..s.body, format!("{key} = {}\n", num(b)))),
        }
    }
    let stances = [
        ("stance", &was.stance, &now.stance),
        ("guard", &was.guard, &now.guard),
    ];
    for (key, a, b) in stances {
        let (Some(item), Some(a), Some(b)) = (s.get(key), a, b) else {
            continue;
        };
        let fields = [
            ("at", a.at != b.at, Some(vector(b.at))),
            ("to", a.to != b.to, Some(vector(b.to))),
            ("edge", a.edge != b.edge, b.edge.map(vector)),
            ("turn", a.turn != b.turn, Some(num(b.turn))),
        ];
        field_edits(item, fields, edits);
    }
}

/// The fields of an inline table that changed: written over, or put after its last one.
fn field_edits<const N: usize>(
    item: &Item,
    fields: [(&str, bool, Option<String>); N],
    edits: &mut Edits,
) {
    let mut added = String::new();
    for (key, changed, value) in fields {
        let Some(value) = value.filter(|_| changed) else {
            continue;
        };
        match item.get(key) {
            Some(at) => edits.push((at.span.clone(), value)),
            None => added += &format!(", {key} = {value}"),
        }
    }
    if let (false, Some((_, last))) = (added.is_empty(), item.map().last()) {
        edits.push((last.span.end..last.span.end, added));
    }
}

/// How many fields of two keys differ: what writing one over the other changes.
fn apart(a: &KeyRow, b: &KeyRow) -> u32 {
    [
        a.t != b.t,
        a.at != b.at,
        a.to != b.to,
        a.edge != b.edge,
        a.turn != b.turn,
        a.lean != b.lean,
        a.slide != b.slide,
    ]
    .map(u32::from)
    .iter()
    .sum()
}

/// Which key now was which: pairs in order that change the fewest fields, a key put in or
/// taken out counted as five.
fn paired(was: &[KeyRow], now: &[KeyRow]) -> Vec<(Option<usize>, Option<usize>)> {
    const WHOLE: u32 = 5;
    let (n, m) = (was.len(), now.len());
    let mut cost = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..=n).rev() {
        for j in (0..=m).rev() {
            let gone = (i < n).then(|| cost[i + 1][j] + WHOLE);
            let new = (j < m).then(|| cost[i][j + 1] + WHOLE);
            let kept = (i < n && j < m).then(|| cost[i + 1][j + 1] + apart(&was[i], &now[j]));
            cost[i][j] = [kept, gone, new].into_iter().flatten().min().unwrap_or(0);
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < n || j < m {
        let least = cost[i][j];
        if i < n && j < m && least == cost[i + 1][j + 1] + apart(&was[i], &now[j]) {
            out.push((Some(i), Some(j)));
            (i, j) = (i + 1, j + 1);
        } else if i < n && least == cost[i + 1][j] + WHOLE {
            out.push((Some(i), None));
            i += 1;
        } else {
            out.push((None, Some(j)));
            j += 1;
        }
    }
    out
}

fn keys_edits(text: &str, items: &[Item], (was, now): (&[KeyRow], &[KeyRow]), edits: &mut Edits) {
    let pairs = paired(was, now);
    let first = pairs.iter().find_map(|(i, j)| i.filter(|_| j.is_some()));
    let mut last: Option<usize> = None;
    let mut added: Vec<(Option<usize>, Vec<String>)> = Vec::new();
    for (i, j) in pairs {
        match (i, j) {
            (Some(i), Some(j)) => {
                last = Some(i);
                let (a, b, item) = (&was[i], &now[j], &items[i]);
                let fields = [
                    ("t", a.t != b.t, Some(format!("{:.2}", b.t))),
                    ("at", a.at != b.at, Some(vector(b.at))),
                    ("to", a.to != b.to, Some(vector(b.to))),
                    ("edge", a.edge != b.edge, b.edge.map(vector)),
                    ("turn", a.turn != b.turn, Some(num(b.turn))),
                    ("lean", a.lean != b.lean, Some(num(b.lean))),
                    ("slide", a.slide != b.slide, Some(num(b.slide))),
                ];
                field_edits(item, fields, edits);
            }
            (Some(i), None) => edits.push((taken_out(text, items, i), String::new())),
            (None, Some(j)) => match added.last_mut() {
                Some((after, rows)) if *after == last => rows.push(key_text(&now[j])),
                _ => added.push((last, vec![key_text(&now[j])])),
            },
            (None, None) => {}
        }
    }
    for (after, rows) in added {
        match after {
            Some(i) => edits.push(put_after(text, &items[i], &rows)),
            None => {
                if let Some(item) = first.map(|i| &items[i]) {
                    let before = item.span.start;
                    let indent = indent(text, before);
                    let rows: String = rows.iter().map(|r| format!("{r},\n{indent}")).collect();
                    edits.push((before..before, rows));
                }
            }
        }
    }
}

fn line_of(text: &str, at: &Range<usize>) -> Range<usize> {
    let from = text[..at.start].rfind('\n').map_or(0, |n| n + 1);
    let to = text[at.end..]
        .find('\n')
        .map_or(text.len(), |n| at.end + n + 1);
    from..to
}

fn indent(text: &str, at: usize) -> &str {
    let line = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let end = text[line..at].find(|c: char| !c.is_whitespace());
    &text[line..end.map_or(at, |n| line + n)]
}

/// The place of a key and its comma: its whole line where it stands alone on it.
fn taken_out(text: &str, items: &[Item], i: usize) -> Range<usize> {
    let span = &items[i].span;
    let line = line_of(text, span);
    let after = text[span.end..line.end].trim_start();
    let alone = text[line.start..span.start].trim().is_empty()
        && !after.starts_with(']')
        && !items
            .iter()
            .enumerate()
            .any(|(k, other)| k != i && line.contains(&other.span.start));
    match (alone, items.get(i + 1)) {
        (true, _) => line,
        (false, Some(next)) => span.start..next.span.start,
        (false, None) => i.checked_sub(1).map_or(span.start, |k| items[k].span.end)..span.end,
    }
}

/// New keys after one that stays: each on a line of its own, as the one before them is; a
/// comment behind that one stays behind it.
fn put_after(text: &str, item: &Item, rows: &[String]) -> (Range<usize>, String) {
    let end = item.span.end;
    let indent = indent(text, item.span.start);
    let line = line_of(text, &item.span);
    let rest = text[end..line.end].trim_end();
    if rest.starts_with(',') && (rest.len() == 1 || rest[1..].trim_start().starts_with('#')) {
        let at = end + rest.len();
        let rows: String = rows.iter().map(|r| format!("\n{indent}{r},")).collect();
        return (at..at, rows);
    }
    let rows: String = rows.iter().map(|r| format!(",\n{indent}{r}")).collect();
    (end..end, rows)
}
