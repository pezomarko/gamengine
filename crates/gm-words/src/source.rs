//! A words table as authored: TOML to sorted `(key, text)` pairs, the blob, the lint's lists.
//! Shared with the build script (`#[path]`), which is why it names its neighbours by `crate::`.

use crate::lists::Lists;
use toml::{Table, Value};

/// The sections whose second name is a content key, found by string at run time
/// (`find("ability", "fire_blow", "name")`).
pub const FAMILIES: &[&str] = &[
    "ability",
    "attribute",
    "body",
    "cell",
    "companion",
    "creature",
    "element",
    "item",
    "layer",
    "material",
    "person",
    "place",
    "stage",
    "stat",
    "status",
    "style",
    "trial",
];

/// Every string of a words table by its dotted key, sorted by key. A list's strings are
/// `key.0`, `key.1`; a plural's forms `key.one`, `key.few`, `key.other`.
pub fn flatten(text: &str) -> Result<Vec<(String, String)>, String> {
    let table: Table = text.parse().map_err(|e| format!("{e}"))?;
    let mut out = Vec::new();
    for (name, value) in &table {
        walk(name.clone(), value, &mut out)?;
    }
    out.sort();
    Ok(out)
}

fn walk(key: String, value: &Value, out: &mut Vec<(String, String)>) -> Result<(), String> {
    match value {
        Value::String(text) => out.push((key, text.clone())),
        Value::Table(table) => {
            for (name, value) in table {
                if name.contains('.') {
                    return Err(format!("{key}: {name:?} has a dot in its name"));
                }
                walk(format!("{key}.{name}"), value, out)?;
            }
        }
        Value::Array(items) => {
            for (i, value) in items.iter().enumerate() {
                walk(format!("{key}.{i}"), value, out)?;
            }
        }
        _ => return Err(format!("{key}: a word is a string")),
    }
    Ok(())
}

/// The plurals of a table: `(base key, [one, few, other])` as indices into `entries`, for
/// every `base.other` whose siblings are plural forms and nothing else.
pub fn plurals(entries: &[(String, String)]) -> Vec<(String, [Option<usize>; 3])> {
    let at = |key: &str| entries.binary_search_by(|(k, _)| k.as_str().cmp(key)).ok();
    let mut out = Vec::new();
    for (key, _) in entries {
        let Some(base) = key.strip_suffix(".other") else {
            continue;
        };
        let prefix = format!("{base}.");
        let plain = entries
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .all(|(k, _)| matches!(&k[prefix.len()..], "one" | "few" | "other"));
        if plain {
            let forms = ["one", "few", "other"].map(|form| at(&format!("{base}.{form}")));
            out.push((base.to_string(), forms));
        }
    }
    out
}

/// A key as a variant's name: `ui.login.title` is `UiLoginTitle`.
pub fn variant(key: &str) -> String {
    let mut out = String::new();
    let mut up = true;
    for c in key.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(if up { c.to_ascii_uppercase() } else { c });
            up = false;
        } else {
            up = true;
        }
    }
    out
}

/// What a blob is checked against: the keys it was built from, in order (FNV-1a).
pub fn schema<'a>(keys: impl Iterator<Item = &'a str>) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for key in keys {
        for byte in key.bytes().chain(*b"\n") {
            hash = (hash ^ byte as u32).wrapping_mul(0x0100_0193);
        }
    }
    hash
}

/// The blob of a table (docs/WORDS.md 5.2): the magic, the schema, the language, the texts
/// by index, then the families' keys, sorted, each with the index of its text.
pub fn blob(entries: &[(String, String)], lang: &str) -> Vec<u8> {
    fn strings(out: &mut Vec<u8>, items: &[&str]) {
        let mut at = 0u32;
        out.extend(at.to_le_bytes());
        for item in items {
            at += item.len() as u32;
            out.extend(at.to_le_bytes());
        }
        for item in items {
            out.extend(item.as_bytes());
        }
    }
    let mut out = b"GMW1".to_vec();
    out.extend(schema(entries.iter().map(|(k, _)| k.as_str())).to_le_bytes());
    out.push(lang.len() as u8);
    out.extend(lang.as_bytes());
    out.extend((entries.len() as u32).to_le_bytes());
    strings(
        &mut out,
        &entries.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
    );
    let family = |key: &str| FAMILIES.contains(&key.split('.').next().unwrap_or(""));
    let found: Vec<(usize, &str)> = entries
        .iter()
        .enumerate()
        .filter(|(_, (k, _))| family(k))
        .map(|(i, (k, _))| (i, k.as_str()))
        .collect();
    out.extend((found.len() as u32).to_le_bytes());
    for (i, _) in &found {
        out.extend((*i as u32).to_le_bytes());
    }
    strings(&mut out, &found.iter().map(|(_, k)| *k).collect::<Vec<_>>());
    out
}

/// The lint's lists from `lint.toml`.
pub fn lists(text: &str) -> Result<Lists, String> {
    let table: Table = text.parse().map_err(|e| format!("{e}"))?;
    let words = |section: &str, name: &str| -> Vec<String> {
        table
            .get(section)
            .and_then(|s| s.get(name))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    let banned = table
        .get("banned")
        .and_then(Value::as_table)
        .ok_or("lint.toml has no [banned]")?
        .values()
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_lowercase)
        .collect();
    let mut limits = Vec::new();
    for (pattern, limit) in table
        .get("limit")
        .and_then(Value::as_table)
        .into_iter()
        .flatten()
    {
        let n = limit
            .as_integer()
            .ok_or(format!("limit {pattern}: a number"))?;
        limits.push((pattern.clone(), n as usize));
    }
    Ok(Lists {
        banned,
        shapes: words("shapes", "on"),
        allow_terms: words("allow", "terms"),
        allow_lower: words("allow", "lower"),
        formats: words("allow", "formats"),
        also: table
            .get("charset")
            .and_then(|c| c.get("also"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        limits,
        placeholders: words("placeholders", "names"),
    })
}
