//! Every word a player reads (docs/WORDS.md). `assets/words/en.toml` is compiled by the build
//! script into the typed keys [`W`] and [`P`] and a blob; code asks by key and never writes a
//! player's sentence itself:
//!
//! ```
//! use gm_words::{P, W, count, find, num, say, w};
//! assert_eq!(w(W::UiCharactersPlay), "Play");
//! assert_eq!(say(W::UiTravelGoing, &[("the", "the Town".into())]), "Travelling to the Town...");
//! assert_eq!(count(P::BuildPointsLeft, 1, &[]), "1 point to place");
//! assert_eq!(find("ability", "charge", "name"), Some("Bull Rush"));
//! assert_eq!(num::signed_pct(1.16), "+16%");
//! ```
//!
//! Natively the English blob is compiled in. A browser has no words until the page hands it
//! the blob it fetched beside the wasm ([`install`], docs/WORDS.md 5.3).

use std::borrow::Cow;
use std::sync::OnceLock;

pub mod fixture;
pub mod lint;
pub mod lists;
pub mod num;
pub mod order;
pub mod part;
pub mod raid;
#[cfg(any(test, feature = "source"))]
pub mod source;

include!(concat!(env!("OUT_DIR"), "/keys.rs"));

pub use lists::FAMILIES;

/// The English blob, as the build script made it of `assets/words/en.toml`.
#[cfg(not(target_arch = "wasm32"))]
pub const ENGLISH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/en.gmw"));

/// Why a blob is not this build's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not a words blob, or cut short.
    NotWords,
    /// Built from other keys than this program was: an old file beside a new program.
    Stale { have: u32, want: u32 },
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::NotWords => write!(f, "not a words blob"),
            Refused::Stale { have, want } => {
                write!(
                    f,
                    "the words blob is of schema {have:08x}, this build asks for {want:08x}"
                )
            }
        }
    }
}

impl std::error::Error for Refused {}

/// `text` with its first letter a capital: a form of the table's that is read inside a
/// sentence (`the Arena`), at the beginning of one.
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// A name inside a sentence: one of a kind keeps its capital, its article does not
/// (docs/WORDS.md 3.4: "after the Warden").
pub fn in_sentence(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => name.to_string(),
    }
}

/// Several names in one sentence: `the Warden`, `the Warden or the Rite`; `join` is the
/// table's word between two ([`W::ListOr`], [`W::ListAnd`]).
pub fn joined(names: &[String], join: W) -> String {
    let mut names = names.iter();
    let Some(first) = names.next() else {
        return String::new();
    };
    names.fold(first.clone(), |a, b| {
        say(join, &[("a", (&a).into()), ("b", b.into())])
    })
}

/// How a language counts (docs/WORDS.md 5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Counting {
    /// one, other: English.
    Two,
    /// one, few, other: Croatian.
    Three,
}

/// A words table as loaded: the blob and where its parts are.
#[derive(Debug)]
pub struct Words {
    bytes: Cow<'static, [u8]>,
    counting: Counting,
    /// How many texts; where their offsets and their bytes begin.
    texts: (usize, usize, usize),
    /// How many family keys; where their text indices, their offsets and their bytes begin.
    keys: (usize, usize, usize, usize),
}

impl Words {
    /// The words of a blob (`gm-tools words build`, or the build script's own).
    pub fn from_bytes(bytes: impl Into<Cow<'static, [u8]>>) -> Result<Words, Refused> {
        let bytes = bytes.into();
        let u32_at = |at: usize| -> Result<usize, Refused> {
            let four = bytes.get(at..at + 4).ok_or(Refused::NotWords)?;
            Ok(u32::from_le_bytes([four[0], four[1], four[2], four[3]]) as usize)
        };
        if bytes.get(..4) != Some(b"GMW1") {
            return Err(Refused::NotWords);
        }
        let have = u32_at(4)? as u32;
        if have != SCHEMA {
            return Err(Refused::Stale { have, want: SCHEMA });
        }
        let lang_len = *bytes.get(8).ok_or(Refused::NotWords)? as usize;
        let lang = bytes.get(9..9 + lang_len).ok_or(Refused::NotWords)?;
        let counting = match lang {
            b"hr" | b"sr" | b"bs" => Counting::Three,
            _ => Counting::Two,
        };
        let at = 9 + lang_len;
        let n = u32_at(at)?;
        let (offsets, text) = (at + 4, at + 4 + 4 * (n + 1));
        let after = text + u32_at(offsets + 4 * n)?;
        let m = u32_at(after)?;
        let (index, key_offsets) = (after + 4, after + 4 + 4 * m);
        let key_text = key_offsets + 4 * (m + 1);
        let end = key_text + u32_at(key_offsets + 4 * m)?;
        let utf8 = |from: usize, to: usize| {
            bytes
                .get(from..to)
                .is_some_and(|part| std::str::from_utf8(part).is_ok())
        };
        if n != COUNT || end != bytes.len() || !utf8(text, after) || !utf8(key_text, end) {
            return Err(Refused::NotWords);
        }
        Ok(Words {
            bytes,
            counting,
            texts: (n, offsets, text),
            keys: (m, index, key_offsets, key_text),
        })
    }

    fn u32_at(&self, at: usize) -> usize {
        let b = &self.bytes[at..at + 4];
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize
    }

    fn slice(&self, offsets: usize, text: usize, i: usize) -> &str {
        let (from, to) = (
            self.u32_at(offsets + 4 * i),
            self.u32_at(offsets + 4 * i + 4),
        );
        std::str::from_utf8(&self.bytes[text + from..text + to]).unwrap_or("")
    }

    /// The text at an index of the table's order (a [`W`] as a number).
    pub fn at(&self, i: usize) -> &str {
        let (n, offsets, text) = self.texts;
        if i < n {
            self.slice(offsets, text, i)
        } else {
            ""
        }
    }

    /// The word of a key.
    pub fn get(&self, key: W) -> &str {
        self.at(key as usize)
    }

    /// A family's word by its content key: `find("ability", "fire_blow", "name")`.
    pub fn find(&self, family: &str, key: &str, field: &str) -> Option<&str> {
        let wanted = format!("{family}.{key}.{field}");
        let (m, index, offsets, text) = self.keys;
        let (mut lo, mut hi) = (0, m);
        while lo < hi {
            let mid = (lo + hi) / 2;
            match self.slice(offsets, text, mid).cmp(wanted.as_str()) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(self.at(self.u32_at(index + 4 * mid))),
            }
        }
        None
    }

    /// The form of a plural for a count.
    pub fn form(&self, key: P, n: i64) -> &str {
        let [one, few, other] = FORMS[key as usize];
        let (ones, tens) = ((n % 10).abs(), (n % 100).abs());
        let pick = match self.counting {
            Counting::Two if n == 1 => one,
            Counting::Two => other,
            Counting::Three if ones == 1 && tens != 11 => one,
            Counting::Three if (2..=4).contains(&ones) && !(12..=14).contains(&tens) => few,
            Counting::Three => other,
        };
        self.at(if pick == u16::MAX { other } else { pick } as usize)
    }
}

static WORDS: OnceLock<Words> = OnceLock::new();

/// Make `words` the program's words. Once, before the first word is asked for: `false` when
/// the program has its words already.
pub fn install(words: Words) -> bool {
    WORDS.set(words).is_ok()
}

/// The program's words: what was installed, else the English compiled in. A browser that
/// asks before the page handed it the blob gets empty strings.
pub fn words() -> &'static Words {
    WORDS.get_or_init(|| {
        #[cfg(not(target_arch = "wasm32"))]
        let bytes: &'static [u8] = ENGLISH;
        #[cfg(target_arch = "wasm32")]
        let bytes: &'static [u8] = &[];
        Words::from_bytes(bytes).unwrap_or(Words {
            bytes: Cow::Borrowed(&[]),
            counting: Counting::Two,
            texts: (0, 0, 0),
            keys: (0, 0, 0, 0),
        })
    })
}

/// The word of a key.
pub fn w(key: W) -> &'static str {
    words().get(key)
}

/// A family's word by its content key: `find("item", "great_helm", "name")`.
pub fn find(family: &str, key: &str, field: &str) -> Option<&'static str> {
    words().find(family, key, field)
}

/// What fills a placeholder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg<'a> {
    Int(i64),
    Text(&'a str),
}

impl From<i64> for Arg<'_> {
    fn from(n: i64) -> Self {
        Arg::Int(n)
    }
}
impl From<i32> for Arg<'_> {
    fn from(n: i32) -> Self {
        Arg::Int(n as i64)
    }
}
impl From<u16> for Arg<'_> {
    fn from(n: u16) -> Self {
        Arg::Int(n as i64)
    }
}
impl From<u8> for Arg<'_> {
    fn from(n: u8) -> Self {
        Arg::Int(n as i64)
    }
}
impl From<u32> for Arg<'_> {
    fn from(n: u32) -> Self {
        Arg::Int(n as i64)
    }
}
impl From<usize> for Arg<'_> {
    fn from(n: usize) -> Self {
        Arg::Int(n as i64)
    }
}
impl<'a> From<&'a str> for Arg<'a> {
    fn from(text: &'a str) -> Self {
        Arg::Text(text)
    }
}
impl<'a> From<&'a String> for Arg<'a> {
    fn from(text: &'a String) -> Self {
        Arg::Text(text)
    }
}

/// `template` with each `{name}` that `args` names filled in. A placeholder nobody named
/// stays as it is: a server leaves `{k.guard}` for the client, which knows the keys.
pub fn fill(template: &str, args: &[(&str, Arg<'_>)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            rest = &rest[open..];
            break;
        };
        let name = &rest[open + 1..open + close];
        match args.iter().find(|(n, _)| *n == name) {
            Some((_, Arg::Int(n))) => out.push_str(&n.to_string()),
            Some((_, Arg::Text(text))) => out.push_str(text),
            None => out.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// The placeholder of `template` that `args` leaves unfilled, a key cap's (`{k.guard}`:
/// the client's to fill) apart.
pub fn unfilled<'t>(template: &'t str, args: &[(&str, Arg<'_>)]) -> Option<&'t str> {
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}')?;
        let name = &rest[open + 1..open + close];
        if !name.starts_with("k.") && !args.iter().any(|(n, _)| *n == name) {
            return Some(name);
        }
        rest = &rest[open + close + 1..];
    }
    None
}

/// The sentence of a key with its placeholders filled. Every placeholder but a key cap's
/// is the caller's to name: one left out is a `{who}` on a player's screen, so a debug
/// build stops there (every test that walks the sentence proves its facts).
pub fn say(key: W, args: &[(&str, Arg<'_>)]) -> String {
    debug_assert!(
        unfilled(w(key), args).is_none(),
        "{key:?} is said without its {{{}}}",
        unfilled(w(key), args).unwrap_or_default()
    );
    fill(w(key), args)
}

/// The sentence of a plural for `n`, which fills `{n}`; `args` fill the rest.
pub fn count(key: P, n: i64, args: &[(&str, Arg<'_>)]) -> String {
    let counted = fill(words().form(key, n), &[("n", Arg::Int(n))]);
    if args.is_empty() {
        counted
    } else {
        fill(&counted, args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = include_str!("../../../assets/words/en.toml");

    #[test]
    fn a_key_is_a_type_and_its_word_is_the_tables() {
        assert_eq!(w(W::GameName), "Gamengine");
        assert_eq!(w(W::AbilityChargeName), "Bull Rush");
        assert_eq!(w(W::CellPrimaryName), "Attack");
        assert_eq!(COUNT, source::flatten(TABLE).unwrap().len());
    }

    #[test]
    fn every_key_of_the_table_reads_back_its_own_text() {
        let entries = source::flatten(TABLE).unwrap();
        for (i, (key, text)) in entries.iter().enumerate() {
            assert_eq!(words().at(i), text, "{key}");
        }
    }

    #[test]
    fn a_family_is_found_by_its_content_key_and_nothing_else_is() {
        assert_eq!(find("ability", "fire_blow", "name"), Some("Ember Flick"));
        assert_eq!(find("material", "core/iron", "name"), Some("Iron"));
        assert_eq!(find("body", "whelp", "who"), Some("A boy of fourteen"));
        assert_eq!(find("ability", "no_such", "name"), None);
        assert_eq!(
            find("ui", "login", "title"),
            None,
            "an interface string is asked by W"
        );
        let entries = source::flatten(TABLE).unwrap();
        for (key, text) in &entries {
            let mut parts = key.splitn(3, '.');
            let (family, row, field) = (parts.next().unwrap(), parts.next(), parts.next());
            if let (true, Some(row), Some(field)) = (source::FAMILIES.contains(&family), row, field)
            {
                assert_eq!(find(family, row, field), Some(text.as_str()), "{key}");
            }
        }
    }

    #[test]
    fn a_name_stands_in_a_sentence_and_several_are_joined() {
        assert_eq!(capital("the Arena"), "The Arena");
        assert_eq!(capital(""), "");
        assert_eq!(in_sentence("The Warden"), "the Warden");
        assert_eq!(in_sentence("Arrival"), "Arrival");
        let names = |n: &[&str]| n.iter().map(|n| in_sentence(n)).collect::<Vec<_>>();
        assert_eq!(joined(&[], W::ListOr), "");
        assert_eq!(joined(&names(&["The Yard"]), W::ListOr), "the Yard");
        assert_eq!(
            joined(&names(&["The Warden", "The Rite"]), W::ListOr),
            "the Warden or the Rite"
        );
        assert_eq!(
            joined(&names(&["Musket", "Pistol"]), W::ListAnd),
            "Musket and Pistol"
        );
    }

    #[test]
    fn placeholders_are_filled_by_name_and_a_key_cap_is_left_for_the_client() {
        assert_eq!(
            say(
                W::SaidNoCoinText,
                &[("coin", "15 silver".into()), ("have", "4 silver".into())]
            ),
            "Not enough coin. It costs 15 silver and you have 4 silver."
        );
        assert_eq!(
            fill("{a} and {n}", &[("n", 3.into()), ("a", "x".into())]),
            "x and 3"
        );
        assert_eq!(
            say(W::SaidPartyInvitedText, &[("who", "Mirela".into())]),
            "Mirela invites you to a party. {k.people} to answer."
        );
        assert_eq!(fill("an open {brace", &[]), "an open {brace");
    }

    /// What a caller did not name is found before it is drawn; a key cap is not asked of
    /// it, and what a player typed between braces is nobody's placeholder.
    #[test]
    fn a_fact_left_out_is_found() {
        let invited = w(W::SaidPartyInvitedText);
        assert_eq!(unfilled(invited, &[]), Some("who"));
        assert_eq!(unfilled(invited, &[("who", "{x}".into())]), None);
        assert_eq!(unfilled("{k.guard} and {n}", &[("n", 1.into())]), None);
        assert_eq!(unfilled("an open {brace", &[]), None);
    }

    #[test]
    #[should_panic(expected = "is said without its {who}")]
    #[cfg(debug_assertions)]
    fn a_sentence_said_without_its_fact_stops_a_debug_build() {
        say(W::SaidPartyInvitedText, &[]);
    }

    #[test]
    fn a_plural_takes_the_form_of_its_count() {
        assert_eq!(count(P::BuildPointsLeft, 1, &[]), "1 point to place");
        assert_eq!(count(P::BuildPointsLeft, 30, &[]), "30 points to place");
        assert_eq!(count(P::UiTravelPlayers, 0, &[]), "0 players");
        assert_eq!(count(P::UnitPaces, 2, &[]), "2 paces");
    }

    #[test]
    fn a_language_with_three_forms_counts_as_croatian_does() {
        let table =
            "[points]\nleft = { one = \"{n} bod\", few = \"{n} boda\", other = \"{n} bodova\" }\n";
        let entries = source::flatten(table).unwrap();
        // The blob of another table is refused; the counting is checked on the forms' rule.
        assert!(matches!(
            Words::from_bytes(source::blob(&entries, "hr")),
            Err(Refused::Stale { .. })
        ));
        let hr = Words {
            counting: Counting::Three,
            ..Words::from_bytes(ENGLISH).unwrap()
        };
        let form = |n| hr.form(P::BuildPointsLeft, n).contains("points");
        // one for 1, 21, 101; few for 2-4, 22-24; other for 0, 5-20, 11-14, 25.
        assert!(!form(1) && !form(21) && !form(101));
        assert!(form(11) && form(5) && form(0) && form(12) && form(25));
        // English has no `few`: the other form stands in for it.
        assert!(form(2) && form(23));
    }

    #[test]
    fn a_blob_that_is_not_this_builds_is_refused() {
        assert_eq!(
            Words::from_bytes(&b"nope"[..]).unwrap_err(),
            Refused::NotWords
        );
        let mut cut = ENGLISH.to_vec();
        cut.truncate(cut.len() - 1);
        assert_eq!(Words::from_bytes(cut).unwrap_err(), Refused::NotWords);
        let rebuilt = source::blob(&source::flatten(TABLE).unwrap(), "en");
        assert_eq!(
            rebuilt, ENGLISH,
            "gm-tools writes the blob the build script compiled in"
        );
        assert!(Words::from_bytes(rebuilt).is_ok());
    }
}
