//! The recorded sounds' table (SOUND.md 2.3): `samples.toml`, a sound to a key and the takes
//! it is played by. The takes are the names of finished recordings, `KEY-tN`; the files
//! themselves are outside the repository, and `gm-tools samples bank` cuts and packs the ones
//! named here into `assets/samples/samples.gsb`. A line of a sound set names a sound by its
//! key (`sounds.toml`'s `sample`). Every problem is listed, each in a sentence.

use std::path::Path;

/// The table, in the content directory.
pub const FILE: &str = "samples.toml";
/// How long after its beat a take may be before it is loud, in milliseconds, when its row
/// does not say: what the bank's tool cuts a slower one's beginning down to.
pub const RISE_MS: u32 = 40;
/// The most a row may say for that, and the longest a take may be (`secs`).
pub const MAX_RISE_MS: u32 = 2_000;
pub const MAX_SECS: f32 = 10.0;

const FIELDS: [&str; 5] = ["key", "takes", "of", "rise_ms", "secs"];

/// A sound of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct SampleRow {
    pub key: String,
    /// Its recordings, by name; empty for a sound of others' (`of`).
    pub takes: Vec<String>,
    /// The sounds whose takes are its own, when it has none: two recordings a blow's sound
    /// turns between (a cut, a clang).
    pub of: Vec<String>,
    pub rise_ms: u32,
    /// The longest its takes are kept: a cast's, which its release stops anyway.
    pub secs: Option<f32>,
}

/// The table, in its order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Samples {
    pub rows: Vec<SampleRow>,
}

fn names(
    owner: &str,
    field: &str,
    v: Option<&toml::Value>,
    problems: &mut Vec<String>,
) -> Vec<String> {
    let Some(v) = v else {
        return Vec::new();
    };
    let list = v.as_array().filter(|a| !a.is_empty());
    let got: Option<Vec<String>> = list.and_then(|a| {
        a.iter()
            .map(|s| s.as_str().map(str::to_string))
            .collect::<Option<_>>()
    });
    got.unwrap_or_else(|| {
        problems.push(format!(
            "{owner}: `{field}` is a list of names, one or more"
        ));
        Vec::new()
    })
}

fn row_of(row: &toml::Table, problems: &mut Vec<String>) -> Option<SampleRow> {
    let Some(key) = row.get("key").and_then(|k| k.as_str()) else {
        problems.push(format!("{FILE}: a `[[sample]]` has no `key`"));
        return None;
    };
    let owner = format!("{FILE}: sample {key}");
    for k in row.keys().filter(|k| !FIELDS.contains(&k.as_str())) {
        problems.push(format!(
            "{owner}: `{k}` is no field of a sample ({})",
            FIELDS.join(", ")
        ));
    }
    let takes = names(&owner, "takes", row.get("takes"), problems);
    let of = names(&owner, "of", row.get("of"), problems);
    if row.contains_key("takes") == row.contains_key("of") {
        problems.push(format!(
            "{owner}: a sample has `takes` of its own, or is `of` others' takes: one of the two"
        ));
    }
    let rise_ms = match row.get("rise_ms") {
        None => RISE_MS,
        Some(v) => v
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| (1..=MAX_RISE_MS).contains(n))
            .unwrap_or_else(|| {
                problems.push(format!(
                    "{owner}: rise_ms {v} is not a whole number from 1 to {MAX_RISE_MS}"
                ));
                RISE_MS
            }),
    };
    let secs = row.get("secs").and_then(|v| {
        let n = v.as_float().or_else(|| v.as_integer().map(|i| i as f64));
        let n = n.map(|n| n as f32).filter(|n| *n > 0.0 && *n <= MAX_SECS);
        if n.is_none() {
            problems.push(format!(
                "{owner}: secs {v} is not a number over 0 to {MAX_SECS}"
            ));
        }
        n
    });
    Some(SampleRow {
        key: key.to_string(),
        takes,
        of,
        rise_ms,
        secs,
    })
}

impl Samples {
    /// `samples.toml` of a content directory; a directory without one has no recorded sound.
    pub fn load_dir(dir: &Path) -> Result<Samples, Vec<String>> {
        let path = dir.join(FILE);
        if !path.exists() {
            return Ok(Samples::default());
        }
        let text =
            std::fs::read_to_string(&path).map_err(|e| vec![format!("{}: {e}", path.display())])?;
        Samples::load_str(&text)
    }

    pub fn load_str(text: &str) -> Result<Samples, Vec<String>> {
        let doc: toml::Table = toml::from_str(text).map_err(|e| vec![format!("{FILE}: {e}")])?;
        let mut problems = Vec::new();
        for k in doc.keys().filter(|k| k.as_str() != "sample") {
            problems.push(format!(
                "{FILE}: `{k}` is no part of the table: its rows are `[[sample]]`"
            ));
        }
        let mut all = Samples::default();
        let rows = doc.get("sample").and_then(|v| v.as_array());
        for row in rows.into_iter().flatten().filter_map(|r| r.as_table()) {
            let Some(row) = row_of(row, &mut problems) else {
                continue;
            };
            if all.get(&row.key).is_some() {
                problems.push(format!("{FILE}: two samples are called {}", row.key));
                continue;
            }
            all.rows.push(row);
        }
        for (row, other) in all
            .rows
            .iter()
            .flat_map(|r| r.of.iter().map(move |o| (r, o)))
        {
            if !all.get(other).is_some_and(|o| !o.takes.is_empty()) {
                problems.push(format!(
                    "{FILE}: sample {}: `of` names {other}, which has no takes of its own",
                    row.key
                ));
            }
        }
        if problems.is_empty() {
            Ok(all)
        } else {
            Err(problems)
        }
    }

    pub fn get(&self, key: &str) -> Option<&SampleRow> {
        self.rows.iter().find(|r| r.key == key)
    }

    /// The names of a sound's takes: its own, or those of the sounds it is `of`.
    pub fn takes(&self, row: &SampleRow) -> Vec<String> {
        let others = row.of.iter().filter_map(|o| self.get(o));
        let others = others.flat_map(|o| o.takes.iter());
        row.takes.iter().chain(others).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_has_takes_of_its_own_or_of_others() {
        let s = Samples::load_str(
            r#"
[[sample]]
key = "cut"
takes = ["cut-t2", "cut-t1"]

[[sample]]
key = "clang"
takes = ["clang-t1"]
rise_ms = 10
secs = 1.5

[[sample]]
key = "sword_hit"
of = ["cut", "clang"]
"#,
        )
        .expect("loads");
        assert_eq!(s.takes(&s.rows[2]), ["cut-t2", "cut-t1", "clang-t1"]);
        assert_eq!((s.rows[0].rise_ms, s.rows[0].secs), (RISE_MS, None));
        assert_eq!((s.rows[1].rise_ms, s.rows[1].secs), (10, Some(1.5)));
    }

    #[test]
    fn what_is_wrong_is_said_row_by_row() {
        let problems = Samples::load_str(
            r#"
[[sample]]
key = "a"
takes = []

[[sample]]
key = "b"
takes = ["b-t1"]
of = ["a"]
loud = 3

[[sample]]
key = "c"
of = ["nobody"]
rise_ms = 0
secs = 99

[[sample]]
key = "b"
takes = ["b-t2"]
"#,
        )
        .unwrap_err()
        .join("\n");
        for said in [
            "sample a: `takes` is a list of names",
            "sample b: a sample has `takes` of its own, or is `of`",
            "sample b: `loud` is no field",
            "sample c: `of` names nobody",
            "sample c: rise_ms 0",
            "sample c: secs 99",
            "two samples are called b",
        ] {
            assert!(problems.contains(said), "{said}\n{problems}");
        }
    }
}
