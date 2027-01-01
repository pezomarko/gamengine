//! The lint (docs/WORDS.md 6): what no player may read, and what a words table must hold.
//! One rule set judges the table (`gm-tools words check`) and, from W2, what a test draws.

pub use crate::lists::Lists;

include!(concat!(env!("OUT_DIR"), "/lists.rs"));

/// What was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// A banned term: the engine's taxonomy, the machine, slang.
    Banned,
    /// `fire_blow`.
    SnakeCase,
    /// `core/iron`.
    MaterialId,
    /// `48 u`, `u/s`.
    EngineUnit,
    /// `x0.84`.
    BareMultiplier,
    /// `|`.
    Pipe,
    /// Two spaces between words.
    DoubleSpace,
    /// `70.00`.
    FloatNoise,
    /// A string that starts in lower case.
    LowerStart,
    /// A brace on a screen: a placeholder nobody filled.
    Brace,
    /// A character outside the set.
    Charset,
    /// Longer than its surface allows.
    TooLong,
    /// A placeholder the lists do not name, or a brace left open.
    Placeholder,
    /// A content row a player can see without its words.
    Missing,
    /// Words for a row the content does not have.
    Orphan,
    /// One name on two rows.
    Duplicate,
    /// A drawn string that is a content key and not its name.
    IsKey,
}

/// One breach: the key (empty for a drawn string), the rule, and what it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub key: String,
    pub rule: Rule,
    pub what: String,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}: {}", self.rule, self.key, self.what)
    }
}

/// `pattern` with `*` for any run of characters: `ability.*.name`, `teach.*`.
pub fn glob(pattern: &str, key: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == key,
        Some((head, tail)) => {
            let Some(rest) = key.strip_prefix(head) else {
                return false;
            };
            (0..=rest.len())
                .filter(|i| rest.is_char_boundary(*i))
                .any(|i| glob(tail, &rest[i..]))
        }
    }
}

/// Whether `c` is a letter of the words: an ASCII one or one of Gaj's (`Lists::letters`,
/// TB-237: "mač_ka" is snake case and "Šhub" holds no "hub").
fn letter(c: Option<char>, lists: &Lists) -> bool {
    c.is_some_and(|c| c.is_ascii_alphabetic() || lists.letters.contains(c))
}

/// The first banned term in `text`, as a whole word in any case.
fn banned<'a>(text: &str, lists: &'a Lists) -> Option<&'a str> {
    let lower = text.to_lowercase();
    lists.banned.iter().map(String::as_str).find(|term| {
        lower.match_indices(*term).any(|(at, _)| {
            let before = lower[..at].chars().next_back();
            let after = lower[at + term.len()..].chars().next();
            !letter(before, lists) && !letter(after, lists)
        })
    })
}

/// The shapes `text` has, of those that are on (but the lower-case start, which is the
/// table's to judge with its allow-list).
fn shapes(text: &str, lists: &Lists) -> Vec<Rule> {
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied();
    let back = |i: usize, n: usize| i.checked_sub(n).and_then(|j| c.get(j).copied());
    // A lower-case letter, a digit, a letter or digit of the words: Gaj's letters count.
    let gaj = |x: char| lists.letters.contains(x);
    let lower =
        |x: Option<char>| x.is_some_and(|x| x.is_ascii_lowercase() || (gaj(x) && x.is_lowercase()));
    let digit = |x: Option<char>| x.is_some_and(|x| x.is_ascii_digit());
    let word = |x: Option<char>| x.is_some_and(|x| x.is_ascii_alphanumeric() || gaj(x));
    let mut found = Vec::new();
    let mut hit = |rule: Rule, name: &str, yes: bool| {
        if yes && lists.shapes.iter().any(|s| s == name) && !found.contains(&rule) {
            found.push(rule);
        }
    };
    for (i, ch) in c.iter().enumerate() {
        let (prev, next) = (back(i, 1), at(i + 1));
        match ch {
            '_' => hit(
                Rule::SnakeCase,
                "snake_case",
                lower(prev) && (lower(next) || digit(next)),
            ),
            '|' => hit(Rule::Pipe, "pipe", true),
            '/' => {
                let unit = prev == Some('u') && next == Some('s') && !letter(back(i, 2), lists);
                hit(Rule::EngineUnit, "engine_unit", unit);
                let layer = ["core", "frame", "catalyst", "gem"].iter().any(|l| {
                    let n = l.chars().count();
                    i >= n
                        && c[i - n..i].iter().copied().eq(l.chars())
                        && !letter(back(i, n + 1), lists)
                });
                hit(Rule::MaterialId, "material_id", layer && lower(next));
            }
            'u' => {
                let after_number = digit(prev) || (prev == Some(' ') && digit(back(i, 2)));
                hit(Rule::EngineUnit, "engine_unit", after_number && !word(next));
            }
            'x' => {
                let before =
                    !word(prev) && (digit(next) || (next == Some(' ') && digit(at(i + 2))));
                let after =
                    !word(next) && (digit(prev) || (prev == Some(' ') && digit(back(i, 2))));
                hit(Rule::BareMultiplier, "bare_multiplier", before || after);
            }
            ' ' => {
                let glued = next == Some(' ') && prev.is_some_and(|p| p != ' ');
                let more = c[i..].iter().any(|x| *x != ' ');
                hit(Rule::DoubleSpace, "double_space", glued && more);
            }
            '.' => hit(
                Rule::FloatNoise,
                "float_noise",
                digit(prev) && digit(next) && digit(at(i + 2)),
            ),
            _ => {}
        }
    }
    found
}

/// The first character of `key`'s string outside the set (docs/WORDS.md 3.8): printable
/// ASCII; `also` but where the content holds the string to ASCII (`ascii`); and Gaj's
/// `letters` but where the display face draws the string or the content holds it to ASCII;
/// and whether it is one of those letters there.
fn outside(key: &str, text: &str, lists: &Lists) -> Option<(char, bool)> {
    let ascii = lists.ascii.iter().any(|p| glob(p, key));
    let display = ascii || lists.display.iter().any(|p| glob(p, key));
    let c = text.chars().find(|c| {
        !(' '..='~').contains(c)
            && (ascii || !lists.also.contains(*c))
            && (display || !lists.letters.contains(*c))
    })?;
    Some((c, lists.letters.contains(c)))
}

/// What is wrong with a string a screen drew: no placeholder is left in it by now.
pub fn drawn(text: &str, lists: &Lists) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut add = |rule, what: String| {
        out.push(Finding {
            key: String::new(),
            rule,
            what,
        })
    };
    if let Some(term) = banned(text, lists) {
        add(Rule::Banned, format!("{term:?} in {text:?}"));
    }
    for rule in shapes(text, lists) {
        add(rule, format!("{text:?}"));
    }
    // The chat log's own lines begin `* `: one that goes on in lower case is a fragment
    // some code wrote. (A lower-case start is otherwise a wrapped row's right.)
    if let Some(rest) = text.strip_prefix("* ")
        && rest.starts_with(|c: char| c.is_lowercase())
    {
        add(Rule::LowerStart, format!("{text:?}"));
    }
    if text.contains(['{', '}']) {
        add(Rule::Brace, format!("{text:?}"));
    }
    // A letter of another alphabet is a person's name (the atlas has Gaj's letters); a
    // sign the faces do not have is the game's mistake.
    if let Some(c) = text
        .chars()
        .find(|c| !(' '..='~').contains(c) && !lists.also.contains(*c) && !c.is_alphabetic())
    {
        add(Rule::Charset, format!("{c:?} in {text:?}"));
    }
    out
}

/// A drawn string that *is* a content key: `parry` on a hotbar, `great_helm` in a bag,
/// `town` in a corner. Keys are lower case and names are not, so `Parry` passes. Judged
/// against the program's own table (every family's rows).
pub fn key(text: &str) -> Option<Finding> {
    let keyish = text
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/');
    if text.is_empty() || !keyish {
        return None;
    }
    let family = crate::lists::FAMILIES
        .iter()
        .find(|family| crate::find(family, text, "name").is_some())?;
    Some(Finding {
        key: String::new(),
        rule: Rule::IsKey,
        what: format!("{text:?} is the key of {family} {text}, not its name"),
    })
}

/// `text` with every placeholder replaced by an `X`, and the placeholders' names; `None`
/// when a brace is left open or stands alone.
fn placeholders(text: &str) -> Option<(String, Vec<&str>)> {
    let (mut plain, mut names, mut rest) = (String::new(), Vec::new(), text);
    while let Some(open) = rest.find('{') {
        if rest[..open].contains('}') {
            return None;
        }
        plain.push_str(&rest[..open]);
        let close = rest[open..].find('}')?;
        names.push(&rest[open + 1..open + close]);
        plain.push('X');
        rest = &rest[open + close + 1..];
    }
    if rest.contains('}') {
        return None;
    }
    plain.push_str(rest);
    Some((plain, names))
}

/// What is wrong with one entry of a words table.
pub fn entry(key: &str, text: &str, lists: &Lists) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut add = |rule, what: String| {
        out.push(Finding {
            key: key.to_string(),
            rule,
            what,
        })
    };
    let Some((plain, names)) = placeholders(text) else {
        add(
            Rule::Placeholder,
            format!("a brace without its pair in {text:?}"),
        );
        return out;
    };
    for name in names {
        if !name.starts_with("k.") && !lists.placeholders.iter().any(|p| p == name) {
            add(
                Rule::Placeholder,
                format!("{{{name}}} is not a placeholder of lint.toml"),
            );
        }
    }
    match outside(key, text, lists) {
        Some((c, _)) if lists.ascii.iter().any(|p| glob(p, key)) => add(
            Rule::Charset,
            format!("{c:?} in {text:?}, which the content holds to printable ASCII"),
        ),
        Some((c, true)) => add(
            Rule::Charset,
            format!("{c:?} in {text:?}, which the display face draws: it has no Gaj's letters"),
        ),
        Some((c, false)) => add(Rule::Charset, format!("{c:?} in {text:?}")),
        None => {}
    }
    if lists.formats.iter().any(|p| glob(p, key)) {
        return out;
    }
    if !lists.allow_terms.iter().any(|k| k == key)
        && let Some(term) = banned(&plain, lists)
    {
        add(Rule::Banned, format!("{term:?} in {text:?}"));
    }
    for rule in shapes(&plain, lists) {
        add(rule, format!("{text:?}"));
    }
    let lower_on = lists.shapes.iter().any(|s| s == "lower_start");
    if lower_on
        && text.starts_with(char::is_lowercase)
        && !lists.allow_lower.iter().any(|p| glob(p, key))
    {
        add(Rule::LowerStart, format!("{text:?}"));
    }
    let limit = lists
        .limits
        .iter()
        .filter(|(pattern, _)| glob(pattern, key))
        .max_by_key(|(pattern, _)| pattern.len());
    let long = text.chars().count();
    if let Some((_, limit)) = limit
        && long > *limit
    {
        add(
            Rule::TooLong,
            format!("{long} characters, {limit} at most: {text:?}"),
        );
    }
    out
}

/// The rows of one content table that a player can see: each needs these fields of words.
#[derive(Clone, Debug)]
pub struct Rows<'a> {
    pub family: &'a str,
    pub keys: Vec<String>,
    pub fields: &'a [&'a str],
    /// No two rows of the family may carry one name.
    pub unique_names: bool,
    /// But these may: pairs of keys that are one thing to a player in two forms (a
    /// body's woman and her man, BODIES.md 6.10: the Elder and the Elder).
    pub same: Vec<(String, String)>,
    /// Words of the family for a key that is no row are a breach (off for a family another
    /// table adds rows to).
    pub closed: bool,
}

/// What is wrong with a words table: every entry by [`entry`], then the content's rows
/// against it, both ways.
pub fn table(entries: &[(String, String)], lists: &Lists, rows: &[Rows<'_>]) -> Vec<Finding> {
    let mut out: Vec<Finding> = entries
        .iter()
        .flat_map(|(key, text)| entry(key, text, lists))
        .collect();
    let has = |key: &str| {
        entries
            .binary_search_by(|(k, _)| k.as_str().cmp(key))
            .is_ok()
    };
    for family in rows {
        for (row, field) in family
            .keys
            .iter()
            .flat_map(|k| family.fields.iter().map(move |f| (k, f)))
        {
            let key = format!("{}.{row}.{field}", family.family);
            if !has(&key) {
                out.push(Finding {
                    key,
                    rule: Rule::Missing,
                    what: "a row a player can see has no such word".into(),
                });
            }
        }
        let prefix = format!("{}.", family.family);
        let mut names: Vec<(&str, &str)> = Vec::new();
        for (key, text) in entries.iter().filter(|(k, _)| k.starts_with(&prefix)) {
            let row = key[prefix.len()..].split('.').next().unwrap_or("");
            if !family.keys.iter().any(|k| k == row) {
                if !family.closed {
                    continue;
                }
                out.push(Finding {
                    key: key.clone(),
                    rule: Rule::Orphan,
                    what: format!("the content has no {} {row:?}", family.family),
                });
            } else if family.unique_names && key.ends_with(".name") {
                let pair = |other: &str| {
                    let other = other[prefix.len()..].split('.').next().unwrap_or("");
                    let is = |a: &str, b: &str| a == row && b == other;
                    family.same.iter().any(|(a, b)| is(a, b) || is(b, a))
                };
                let twice = |(other, name): &&(&str, &str)| *name == text.as_str() && !pair(other);
                if let Some((other, _)) = names.iter().find(twice) {
                    out.push(Finding {
                        key: key.clone(),
                        rule: Rule::Duplicate,
                        what: format!("{text:?} is {other}'s name too"),
                    });
                }
                names.push((key.as_str(), text.as_str()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source;

    const TABLE: &str = include_str!("../../../assets/words/en.toml");
    const LINT: &str = include_str!("../../../assets/words/lint.toml");

    fn rules(found: &[Finding]) -> Vec<Rule> {
        found.iter().map(|f| f.rule).collect()
    }

    #[test]
    fn the_shipped_table_breaks_no_rule() {
        let entries = source::flatten(TABLE).unwrap();
        let found = table(&entries, &shipped(), &[]);
        assert!(
            found.is_empty(),
            "{}",
            found.iter().map(|f| format!("{f}\n")).collect::<String>()
        );
    }

    #[test]
    fn the_baked_lists_are_the_files() {
        assert_eq!(shipped(), source::lists(LINT).unwrap());
        assert!(shipped().banned.len() > 40 && shipped().limits.len() > 30);
    }

    #[test]
    fn what_today_s_screens_print_is_refused_when_drawn() {
        let lists = shipped();
        let refused = |text: &str, rule: Rule| {
            assert!(
                rules(&drawn(text, &lists)).contains(&rule),
                "{text:?} passes {rule:?}"
            );
        };
        refused("fire_blow", Rule::SnakeCase);
        refused("blows x0.84", Rule::BareMultiplier);
        refused("speed 280 u/s", Rule::EngineUnit);
        refused("a swing of 48 u: 2 blunt, staggers", Rule::EngineUnit);
        refused("loot (warden): core/iron, frame/ash", Rule::MaterialId);
        refused(
            "Brute  |  colossus  |  melee  |  no aspect  |  action mode",
            Rule::Pipe,
        );
        refused("Brute  |  colossus", Rule::DoubleSpace);
        refused("Brute | colossus | melee | no aspect", Rule::Banned);
        refused("frame infiltrator (the body's)", Rule::Banned);
        refused("asking the hub", Rule::Banned);
        refused("travel refused: that zone asks for rite", Rule::Banned);
        refused("1 Ironclad tank follow", Rule::Banned);
        refused("volume 70.00", Rule::FloatNoise);
        refused("Hold {k.guard} to guard.", Rule::Brace);
        refused("coin \u{25c9} 0 s", Rule::Charset);
        refused("* not hearing Bojan any more", Rule::LowerStart);
        // A person's name in Gaj's letters is not the game's word to judge.
        assert_eq!(
            drawn("\u{17d}anamarija \u{160}krinjari\u{107}", &lists),
            Vec::new()
        );
    }

    #[test]
    fn plain_sentences_pass_when_drawn() {
        let lists = shipped();
        for text in [
            "Weapon damage \u{2212}16%",
            "Bandage \u{d7}3",
            "Not enough coin. It costs 15 silver and you have 4 silver.",
            "The Warden's Chamber",
            "Max 3 of 5",
            "1 Blunt damage \u{b7} Knocked Down 1 s \u{b7} 3 ST \u{b7} Cooldown 0.6 s",
            "Six paces. Fix it. Exit.",
            "Mouse speed 4",
            "+1.4/s",
            "You are focused on the Warden.",
        ] {
            assert_eq!(drawn(text, &lists), Vec::new(), "{text:?}");
        }
    }

    #[test]
    fn a_banned_term_an_over_limit_string_and_a_strange_placeholder_fail_the_table() {
        let lists = shipped();
        let one = |key: &str, text: &str| rules(&entry(key, text, &lists));
        assert_eq!(
            one("ui.travel.locked", "That zone is locked."),
            [Rule::Banned]
        );
        assert_eq!(
            one("ability.kick.name", "A Very Long Name Indeed"),
            [Rule::TooLong]
        );
        assert_eq!(one("ability.kick.name", "Kick"), []);
        assert_eq!(
            one("ui.x.y", "{k.guard} to guard, {thing} to go."),
            [Rule::Placeholder]
        );
        assert_eq!(one("ui.x.y", "An open {brace"), [Rule::Placeholder]);
        assert_eq!(one("ui.x.y", "lower case"), [Rule::LowerStart]);
        assert_eq!(one("order.hold", "holding here"), []);
        assert_eq!(one("game.name", "Gamengine"), []);
        assert_eq!(one("ui.x.y", "Gamengine"), [Rule::Banned]);
        assert_eq!(one("stat.stamina.format", "{n} (+{rate}/s)"), []);
        assert_eq!(one("ui.x.y", "Ma\u{f1}ana"), [Rule::Charset]);
        // The longest pattern is the limit: a prompt's 80, not a shorter family rule.
        assert_eq!(
            one("teach.look.text", &"a".repeat(81).replacen('a', "A", 1)),
            [Rule::TooLong]
        );
    }

    /// docs/WORDS.md 3.8 (2026-12-30, Josip, for Sveti Ćiril): Gaj's ten letters pass in
    /// every string but those the display face draws, which keep the old set; every other
    /// letter is refused where it was, and what a screen drew is judged as before.
    #[test]
    fn gaj_s_ten_letters_pass_and_no_other_letter_does() {
        let lists = shipped();
        let one = |key: &str, text: &str| rules(&entry(key, text, &lists));
        assert_eq!(lists.letters, "čćđšžČĆĐŠŽ");
        assert_eq!(one("person.abbot.name", "Sveti Ćiril"), []);
        assert_eq!(one("person.x.line", "Petar Svačić was the last king."), []);
        for c in lists.letters.chars() {
            assert_eq!(one("item.x.name", &format!("Na{c}")), [], "{c:?}");
            assert_eq!(one("ui.x.y", &format!("A {c} is a letter.")), [], "{c:?}");
        }
        // A lower-case one is a lower-case start as an ASCII one is.
        assert_eq!(one("ui.x.y", "čaša"), [Rule::LowerStart]);
        assert_eq!(one("ui.x.y", "Čaša"), []);
        // Latin-1 and the rest of Latin Extended-A, the digraph dž as one letter, Cyrillic,
        // Glagolitic (the stones are models, not words), Greek.
        let others = "ñßéüçłőşěřǆǄЖжⰀⰰΩ";
        for c in others.chars() {
            let text = format!("Sveti {c}iril");
            assert_eq!(one("person.abbot.name", &text), [Rule::Charset], "{c:?}");
            assert_eq!(one("ui.x.y", &text), [Rule::Charset], "{c:?}");
        }
        // The display face has none of them and is not widened: a string it draws keeps
        // printable ASCII and the five signs.
        for key in [
            "game.name",
            "body.brute.name",
            "stage.yard.name",
            "stage.yard.done",
            "stagecard.title_not",
            "rite.title",
            "rite.done_title",
            "squadcard.title",
            "death.title",
            "ui.map.title",
            "ui.travel.title",
            "fixture.door.key",
            "fixture.hall_door.beyond",
            "ability.fire_blow.name",
        ] {
            assert_eq!(one(key, "Ciril"), [], "{key}");
            let found = entry(key, "Ćiril", &lists);
            assert_eq!(rules(&found), [Rule::Charset], "{key}");
            assert!(found[0].what.contains("display face"), "{key}");
        }
        assert_eq!(one("place.yard.name", "Ćiril"), []);
        // On a screen any letter is a person's (the hub's names hold Gaj's alone), as before.
        assert_eq!(drawn("Sveti Ćiril", &lists), Vec::new());
        for c in others.chars() {
            assert_eq!(
                drawn(&format!("Sveti {c}iril"), &lists),
                Vec::new(),
                "{c:?}"
            );
        }
        assert_eq!(rules(&drawn("coin \u{25c9}", &lists)), [Rule::Charset]);
    }

    /// Each of the display face's patterns names strings the table has: one that names none
    /// is a key mistyped, and its strings go unguarded.
    #[test]
    fn every_display_pattern_names_a_string_of_the_table() {
        let entries = source::flatten(TABLE).unwrap();
        let lists = shipped();
        assert!(lists.display.len() >= 10, "{:?}", lists.display);
        for pattern in &lists.display {
            assert!(
                entries.iter().any(|(key, _)| glob(pattern, key)),
                "lint.toml [charset] display: {pattern:?} names no string"
            );
        }
    }

    #[test]
    fn a_row_without_words_and_words_without_a_row_fail_the_table() {
        let entries = source::flatten(
            "[ability.kick]\nname = \"Kick\"\nline = \"A short kick.\"\n\
             [ability.gone]\nname = \"Kick\"\nline = \"Nothing has this.\"\n",
        )
        .unwrap();
        let rows = |keys: &[&str]| Rows {
            family: "ability",
            keys: keys.iter().map(|k| k.to_string()).collect(),
            fields: &["name", "line"],
            unique_names: true,
            same: Vec::new(),
            closed: true,
        };
        let found = table(&entries, &shipped(), &[rows(&["kick", "parry"])]);
        let of = |rule: Rule| {
            found
                .iter()
                .filter(|f| f.rule == rule)
                .map(|f| f.key.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            of(Rule::Missing),
            ["ability.parry.name", "ability.parry.line"]
        );
        assert_eq!(of(Rule::Orphan), ["ability.gone.line", "ability.gone.name"]);
        assert_eq!(found.len(), 4);
        let twice = table(&entries, &shipped(), &[rows(&["kick", "gone"])]);
        assert_eq!(rules(&twice), [Rule::Duplicate]);
        // Two that are one thing in two forms may carry one name.
        let pair = Rows {
            same: vec![("gone".into(), "kick".into())],
            ..rows(&["kick", "gone"])
        };
        assert!(table(&entries, &shipped(), &[pair]).is_empty());
    }

    #[test]
    fn a_pattern_s_star_is_any_run_of_characters() {
        assert!(glob("ability.*.name", "ability.fire_blow.name"));
        assert!(glob("teach.*", "teach.look.text_touch"));
        assert!(glob("body.*.good.*", "body.brute.good.0"));
        assert!(!glob("ability.*.name", "ability.fire_blow.line"));
        assert!(!glob("order.hold", "order.holding"));
    }

    /// TB-237: Gaj's ten letters are letters to the shapes and to the banned words'
    /// boundary, as ASCII ones are: a mark beside one is still snake case or a material's
    /// key, and one beside a banned term makes it part of a longer word. A body's blurb
    /// keeps printable ASCII, as gm-content holds it (`checked_blurb`), and the lint says so.
    #[test]
    fn gaj_s_letters_are_letters_to_the_shapes_and_the_banned_words() {
        let lists = shipped();
        let one = |key: &str, text: &str| rules(&entry(key, text, &lists));
        assert_eq!(one("ui.x.y", "A mač_ka sits."), [Rule::SnakeCase]);
        assert_eq!(one("ui.x.y", "A ma_čka sits."), [Rule::SnakeCase]);
        assert!(rules(&drawn("mač_ka", &lists)).contains(&Rule::SnakeCase));
        assert_eq!(one("ui.x.y", "Loot: core/čelik."), [Rule::MaterialId]);
        assert!(rules(&drawn("frame/čelik", &lists)).contains(&Rule::MaterialId));
        assert_eq!(one("ui.x.y", "Ša_ka"), [Rule::SnakeCase]);
        // A banned term inside a word with a Gaj letter is no term; beside a mark it is.
        assert_eq!(one("person.x.name", "Šhub"), []);
        assert_eq!(one("person.x.name", "Hubš"), []);
        assert_eq!(one("ui.x.y", "Ćiril asks the hub."), [Rule::Banned]);
        assert_eq!(one("ui.x.y", "The hub, Ćiril."), [Rule::Banned]);
        // A unit after a Gaj letter is part of a word.
        assert_eq!(one("ui.x.y", "Its šu/s is odd."), []);
        // The blurb: printable ASCII, the reason given.
        let found = entry("body.brute.blurb", "A big man from Čakovec.", &lists);
        assert_eq!(rules(&found), [Rule::Charset]);
        assert!(found[0].what.contains("printable ASCII"), "{found:?}");
        assert_eq!(one("body.brute.blurb", "A big man from Cakovec."), []);
        // The signs of `also` too (TB-237, the tester's read): refused in a blurb with the
        // same reason, still passed elsewhere.
        for sign in lists.also.chars() {
            let text = format!("A big man {sign} from Cakovec.");
            let found = entry("body.brute.blurb", &text, &lists);
            assert_eq!(rules(&found), [Rule::Charset], "{sign:?}");
            assert!(found[0].what.contains("printable ASCII"), "{found:?}");
            assert_eq!(one("ui.x.y", &text), [], "{sign:?} elsewhere");
        }
        assert_eq!(lists.also.chars().count(), 5);
        assert_eq!(
            one("body.brute.name", "Ćiril").len(),
            1,
            "the display face, as before"
        );
    }
}
