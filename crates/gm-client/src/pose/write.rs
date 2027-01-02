//! The table's text with other rows in it: written over the places of the numbers that
//! changed, so that every other byte of the file stays as it was, its comments and its
//! spacing with it. ([`super::table::Table::check`] reads it back before it is saved.)

use std::ops::Range;

use gm_content::grips::{BlowRow, HoldRow, KeyRow, PropRow, Reach, StanceRow};

use super::table::{Rows, tidy};
use super::toml::{self, Item, Section};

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

/// A carry or a guard as the table writes one, whole: a weapon's own, new to its row.
fn stance_text(s: &StanceRow) -> String {
    let mut out = format!("{{ at = {}, to = {}", vector(s.at), vector(s.to));
    if let Some(edge) = s.edge {
        out += &format!(", edge = {}", vector(edge));
    }
    if s.two {
        out += ", two = true";
    }
    if s.turn != 0.0 {
        out += &format!(", turn = {}", num(s.turn));
    }
    if let Some(states) = &s.states {
        let names: Vec<String> = states.iter().map(|n| quoted(n)).collect();
        out += &format!(", states = [{}]", names.join(", "));
    }
    out + " }"
}

/// The numbers of a carry or a guard that are set here, where they changed.
fn stance_fields(a: &StanceRow, b: &StanceRow) -> [(&'static str, bool, Option<String>); 4] {
    [
        ("at", a.at != b.at, Some(vector(b.at))),
        ("to", a.to != b.to, Some(vector(b.to))),
        ("edge", a.edge != b.edge, b.edge.map(vector)),
        ("turn", a.turn != b.turn, Some(num(b.turn))),
    ]
}

/// A place along a haft, and how far off its axis where that is said.
fn reach(r: Reach) -> String {
    match r {
        Reach::Along(at) => real(at),
        Reach::Off([at, off]) => format!("[{}, {}]", real(at), real(off)),
    }
}

/// Places of the text and what is written over them.
pub type Edits = Vec<(Range<usize>, String)>;

/// The text with these written over their places; of those at one place the first stands first.
pub fn laid(text: &str, mut edits: Edits) -> String {
    // From the end to the front, so that the places before stay where they are.
    edits.sort_by_key(|(at, _)| (at.start, at.end));
    let mut out = text.to_string();
    for (at, with) in edits.into_iter().rev() {
        out.replace_range(at, &with);
    }
    out
}

/// A section that is taken out, with the blank lines before it.
pub fn whole(text: &str, s: &Section) -> Range<usize> {
    let before = text[..s.head].trim_end_matches(['\r', '\n']).len();
    let line = text[before..s.head]
        .find('\n')
        .map_or(before, |n| before + n + 1);
    let from = if before == 0 { 0 } else { line };
    from..s.end(text)
}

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
                    hold_edits(text, s, a, b, &mut edits);
                }
            }
            "prop" => {
                if let (Some(a), Some(b)) = (was.props.get(name), now.props.get(name)) {
                    prop_edits(text, s, a, b, &mut edits);
                }
            }
            "blow" => match (was.blows.get(name), now.blows.get(name)) {
                (Some(a), Some(b)) if a.two == b.two => {
                    if a.name != b.name {
                        name_edit(text, s, b.name.as_deref(), &mut edits);
                    }
                    let keys = s.get("keys").ok_or("a blow without `keys`")?;
                    keys_edits(text, keys.list(), (&a.keys, &b.keys), &mut edits);
                }
                // (Another movement under the same name: its text anew.)
                (Some(_), Some(b)) => {
                    let row = format!("{}\n", blow_text(name, b).trim_end());
                    edits.push((s.head..s.end(text), row));
                }
                (Some(_), None) => edits.push((whole(text, s), String::new())),
                (None, _) => {}
            },
            _ => {}
        }
    }
    let mut out = laid(text, edits);
    // Rows the file has none of, behind the others.
    let new = |kind: &str, name: &str| !sections.iter().any(|s| s.path == [kind, name]);
    let props = (now.props.iter()).filter(|(name, _)| new("prop", name));
    let blows = (now.blows.iter()).filter(|(name, _)| new("blow", name));
    let props = props.map(|(name, row)| prop_text(name, row));
    for row in props.chain(blows.map(|(name, row)| blow_text(name, row))) {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out += &format!("\n{row}");
    }
    Ok(out)
}

/// A weapon's row that the file has not yet.
fn prop_text(name: &str, row: &PropRow) -> String {
    let own = [("stance", &row.stance), ("guard", &row.guard)];
    let own = own.map(|(key, s)| (key, s.as_ref().map(stance_text)));
    let fields = prop_fields(row).into_iter().chain(own);
    let lines = fields.filter_map(|(key, v)| Some((key, v?)));
    let lines: String = lines.map(|(key, v)| format!("{key} = {v}\n")).collect();
    format!("[prop.{name}]\n{lines}")
}

/// A text as the table writes one.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// What a movement is called put in the place of what it was called, or taken out.
fn name_edit(text: &str, s: &Section, name: Option<&str>, edits: &mut Edits) {
    match (s.get("name"), name) {
        (Some(item), Some(name)) => edits.push((item.span.clone(), quoted(name))),
        (None, Some(name)) => {
            edits.push((s.body..s.body, format!("name = {}\n", quoted(name))));
        }
        (Some(item), None) => {
            let line = text[..item.span.start].rfind('\n').map_or(0, |n| n + 1);
            let after = text[item.span.end..].find('\n');
            let to = after.map_or(text.len(), |n| item.span.end + n + 1);
            edits.push((line..to, String::new()));
        }
        (None, None) => {}
    }
}

/// A blow that the file has not yet.
fn blow_text(name: &str, row: &BlowRow) -> String {
    let keys = row.keys.iter().map(|k| format!("    {},\n", key_text(k)));
    let (two, keys) = (row.two, keys.collect::<String>());
    let called = row.name.as_deref();
    let called = called.map_or(String::new(), |n| format!("name = {}\n", quoted(n)));
    format!("[blow.{name}]\n{called}two = {two}\nkeys = [\n{keys}]\n")
}

/// What of a weapon's row is set here, as it is written.
fn prop_fields(row: &PropRow) -> [(&'static str, Option<String>); 4] {
    [
        ("palm", row.palm.map(reach)),
        ("radius", Some(real(row.radius))),
        ("second", row.second.map(reach)),
        ("radius2", row.radius2.map(real)),
    ]
}

fn prop_edits(text: &str, s: &Section, was: &PropRow, now: &PropRow, edits: &mut Edits) {
    // (A new field stands before the radius, which every row has, on a line of its own.)
    let radius = s.get("radius").map(|r| r.span.start);
    let at = radius.map_or(s.body, |r| text[..r].rfind('\n').map_or(0, |n| n + 1));
    for ((key, a), (_, b)) in prop_fields(was).into_iter().zip(prop_fields(now)) {
        let Some(b) = b.filter(|b| a.as_ref() != Some(b)) else {
            continue;
        };
        match s.get(key) {
            Some(item) => edits.push((item.span.clone(), b)),
            None => edits.push((at..at, format!("{key} = {b}\n"))),
        }
    }
    // Its own carry and guard: new to the row behind its last line, changed in their place,
    // or taken out with their line.
    let own = [
        ("stance", &was.stance, &now.stance),
        ("guard", &was.guard, &now.guard),
    ];
    let end = s.end(text);
    for (key, a, b) in own {
        match (s.get(key), a, b) {
            (Some(item), Some(a), Some(b)) => field_edits(text, item, stance_fields(a, b), edits),
            (Some(item), _, None) => edits.push((line_of(text, &item.span), String::new())),
            (None, _, Some(b)) => {
                let ended = end == 0 || text[..end].ends_with('\n');
                let before = if ended { "" } else { "\n" };
                let line = format!("{before}{key} = {}\n", stance_text(b));
                edits.push((end..end, line));
            }
            _ => {}
        }
    }
}

fn hold_edits(text: &str, s: &Section, was: &HoldRow, now: &HoldRow, edits: &mut Edits) {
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
        field_edits(text, item, stance_fields(a, b), edits);
    }
    if let (Some(item), Some(a), Some(b)) = (s.get("second"), &was.second, &now.second) {
        let fields = [("apart", a.apart != b.apart, Some(num(b.apart)))];
        field_edits(text, item, fields, edits);
    }
}

/// The place behind the comma that follows `at`, past spaces, line ends and comments; none
/// where something else comes first.
fn past_comma(text: &str, mut at: usize) -> Option<usize> {
    loop {
        let rest = &text[at..];
        at += rest.len() - rest.trim_start().len();
        match text.as_bytes().get(at)? {
            b',' => return Some(at + 1),
            b'#' => at += text[at..].find('\n')?,
            _ => return None,
        }
    }
}

/// The fields of an inline table that changed: written over, put after its last one, or (a
/// field that is no more) taken out with its comma.
fn field_edits<const N: usize>(
    text: &str,
    item: &Item,
    fields: [(&str, bool, Option<String>); N],
    edits: &mut Edits,
) {
    let map = item.map();
    let mut added = String::new();
    for (key, _, value) in fields.into_iter().filter(|(_, changed, _)| *changed) {
        match (map.iter().position(|(k, _)| k == key), value) {
            (Some(i), Some(value)) => edits.push((map[i].1.span.clone(), value)),
            (None, Some(value)) => added += &format!(", {key} = {value}"),
            (Some(i), None) => {
                let end = map[i].1.span.end;
                let gone = match i.checked_sub(1) {
                    Some(before) => map[before].1.span.end..end,
                    None => item.span.start + 1..past_comma(text, end).unwrap_or(end),
                };
                edits.push((gone, String::new()));
            }
            (None, None) => {}
        }
    }
    if let (false, Some((_, last))) = (added.is_empty(), map.last()) {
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
    // (All of them new, a movement made anew under its name: the first stands in for the list.)
    let first = pairs.iter().find_map(|(i, j)| i.filter(|_| j.is_some()));
    if first.is_none() && !now.is_empty() && !was.is_empty() {
        for item in &items[1..] {
            edits.push((taken_out(text, item), String::new()));
        }
        let rows: Vec<String> = now.iter().map(key_text).collect();
        let between = format!(",\n{}", indent(text, items[0].span.start));
        edits.push((items[0].span.clone(), rows.join(&between)));
        return;
    }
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
                field_edits(text, item, fields, edits);
            }
            (Some(i), None) => edits.push((taken_out(text, &items[i]), String::new())),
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

/// The place of a key and of the comma behind it (whatever is taken out so, one key or
/// neighbours, what is left is a list); its whole line where it stands alone on it.
fn taken_out(text: &str, item: &Item) -> Range<usize> {
    let span = &item.span;
    let end = past_comma(text, span.end).unwrap_or(span.end);
    let line = line_of(text, &(span.start..end));
    let before = text[line.start..span.start].trim();
    let after = text[end..line.end].trim_start();
    if before.is_empty() && (after.is_empty() || after.starts_with('#')) {
        return line;
    }
    let spaces = text[end..line.end].len() - text[end..line.end].trim_start_matches(' ').len();
    span.start..end + spaces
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
