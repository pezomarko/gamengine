//! Compiles `assets/words/en.toml` into the typed keys (`W`, `P`) and the English blob, and
//! bakes `assets/words/lint.toml` in (docs/WORDS.md 5).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

#[path = "src/lists.rs"]
mod lists;
#[path = "src/source.rs"]
mod source;

fn main() {
    let words = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/words");
    let table = words.join("en.toml");
    let lint = words.join("lint.toml");
    println!("cargo:rerun-if-changed={}", table.display());
    println!("cargo:rerun-if-changed={}", lint.display());
    println!("cargo:rerun-if-changed=build.rs");
    let read = |path: &Path| {
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let entries = source::flatten(&read(&table)).unwrap_or_else(|e| panic!("en.toml: {e}"));
    let lists = source::lists(&read(&lint)).unwrap_or_else(|e| panic!("lint.toml: {e}"));
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("en.gmw"), source::blob(&entries, "en")).expect("writing the blob");
    std::fs::write(out.join("keys.rs"), keys(&entries)).expect("writing the keys");
    std::fs::write(out.join("lists.rs"), baked(&lists)).expect("writing the lists");
}

/// `W`, a variant a key in the table's order, and `P`, a variant a plural.
fn keys(entries: &[(String, String)]) -> String {
    assert!(
        entries.len() < u16::MAX as usize,
        "a words table has room for 65,534 strings"
    );
    let mut seen = std::collections::HashMap::new();
    let mut out = String::from(
        "/// A word of the table by its key (`ui.login.title` is `W::UiLoginTitle`).\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[repr(u16)]\npub enum W {\n",
    );
    for (i, (key, text)) in entries.iter().enumerate() {
        let name = source::variant(key);
        if let Some(other) = seen.insert(name.clone(), key) {
            panic!("en.toml: {key} and {other} are both W::{name}");
        }
        let _ = writeln!(out, "    /// `{key}`: {:?}\n    {name} = {i},", text);
    }
    let _ = writeln!(
        out,
        "}}\n/// How many words the table has.\npub const COUNT: usize = {};",
        entries.len()
    );
    let schema = source::schema(entries.iter().map(|(k, _)| k.as_str()));
    let _ = writeln!(
        out,
        "/// The keys' hash: a blob built from other keys is refused.\npub const SCHEMA: u32 = {schema};"
    );
    let plurals = source::plurals(entries);
    out.push_str(
        "/// A plural of the table by its key (`build.points_left` is `P::BuildPointsLeft`).\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[repr(u16)]\npub enum P {\n",
    );
    for (i, (key, _)) in plurals.iter().enumerate() {
        let _ = writeln!(out, "    /// `{key}`\n    {} = {i},", source::variant(key));
    }
    let _ = writeln!(
        out,
        "}}\n/// A plural's forms as indices: one, few, other ({NONE} for none).\npub(crate) const FORMS: [[u16; 3]; {}] = [",
        plurals.len()
    );
    for (_, forms) in &plurals {
        let [one, few, other] = forms.map(|f| f.map_or(NONE, |i| i as u16));
        let _ = writeln!(out, "    [{one}, {few}, {other}],");
    }
    out.push_str("];\n");
    out
}

const NONE: u16 = u16::MAX;

/// The shipped lists as a function that builds them.
fn baked(l: &lists::Lists) -> String {
    let words = |items: &[String]| {
        let quoted: Vec<String> = items.iter().map(|w| format!("{w:?}.into()")).collect();
        format!("vec![{}]", quoted.join(", "))
    };
    let limits: Vec<String> = l
        .limits
        .iter()
        .map(|(p, n)| format!("({p:?}.into(), {n})"))
        .collect();
    format!(
        "/// The lists of the shipped `assets/words/lint.toml`.\npub fn shipped() -> Lists {{\n    Lists {{\n        banned: {},\n        shapes: {},\n        allow_terms: {},\n        allow_lower: {},\n        formats: {},\n        also: {:?}.into(),\n        letters: {:?}.into(),\n        display: {},\n        ascii: {},\n        limits: vec![{}],\n        placeholders: {},\n    }}\n}}\n",
        words(&l.banned),
        words(&l.shapes),
        words(&l.allow_terms),
        words(&l.allow_lower),
        words(&l.formats),
        l.also,
        l.letters,
        words(&l.display),
        words(&l.ascii),
        limits.join(", "),
        words(&l.placeholders),
    )
}
