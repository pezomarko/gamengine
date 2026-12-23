//! The net over what a screen draws (WORDS.md 6): every layout test ends in `tidy`, and
//! `tidy` hands the frame's record here. A string that breaks the lint (a banned term, a
//! content key, an engine unit, a brace nobody filled) fails the test that drew it, unless
//! it is a line of the debt file: what the screens said the day the net went up. The debt
//! only shrinks: a screen's package deletes its lines as it takes its copy from the table,
//! and `scripts/check-words-debt.sh` fails on a line no test draws any more.
//!
//! (The recorder's own assertions, sizes and contrast, are `ui/tests.rs`'s; this file is
//! the words' alone, and the two meet in one line of `tidy_in`.)

use std::io::Write;
use std::sync::OnceLock;

use gm_words::lint;

use super::{Seen, SeenKind, UiState};

/// What the screens said on 2026-12-24, a line a string: `screen | text`.
const DEBT: &str = include_str!("../words_debt.txt");

/// The game's own words in one thing a frame drew. A picture has none; a field's value
/// was typed by a person; a row's cells are judged one by one (the record joins them
/// with two spaces).
fn words_of(seen: &Seen) -> Vec<&str> {
    match seen.kind {
        SeenKind::Image | SeenKind::Off => Vec::new(),
        SeenKind::Field => vec![
            seen.text
                .split_once(": ")
                .map_or(seen.text.as_str(), |(label, _)| label),
        ],
        SeenKind::Row => seen
            .text
            .split("  ")
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect(),
        _ => vec![seen.text.as_str()],
    }
}

/// The debt's line for a string on a screen.
fn line(screen: &str, text: &str) -> String {
    format!("{screen} | {}", text.replace('\n', " "))
}

/// Judge what a frame drew. With `GM_WORDS_DEBT_OUT=FILE` every breach is appended to
/// FILE and nothing fails: how the debt file is written and checked for stale lines.
pub fn judge(state: &UiState) {
    static LISTS: OnceLock<lint::Lists> = OnceLock::new();
    let lists = LISTS.get_or_init(lint::shipped);
    let out = std::env::var_os("GM_WORDS_DEBT_OUT");
    let mut fresh = Vec::new();
    for text in state.seen.iter().flat_map(words_of) {
        let mut found = lint::drawn(text, lists);
        found.extend(lint::key(text));
        if found.is_empty() {
            continue;
        }
        let line = line(&state.screen, text);
        if let Some(path) = &out {
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path);
            // One write a line: tests run side by side and append to one file.
            let _ = file.and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()));
        } else if !DEBT.lines().any(|known| known == line) {
            let rules: Vec<_> = found.iter().map(|f| f.rule).collect();
            fresh.push(format!("{line}   {rules:?}"));
        }
    }
    assert!(
        fresh.is_empty(),
        "words a player may not read (WORDS.md 6); take them from the table, or see \
         scripts/check-words-debt.sh:\n{}",
        fresh.join("\n")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(screen: &str, seen: &[(SeenKind, &str)]) -> UiState {
        UiState {
            screen: screen.to_string(),
            seen: seen
                .iter()
                .map(|(kind, text)| Seen {
                    kind: *kind,
                    text: text.to_string(),
                    ..Seen::default()
                })
                .collect(),
            ..UiState::default()
        }
    }

    #[test]
    fn plain_words_pass_and_a_person_s_own_do_not_count() {
        judge(&frame(
            "a screen of the net's own",
            &[
                (SeenKind::Label, "Weapon damage \u{2212}16%"),
                (SeenKind::Button, "Put in storage"),
                (SeenKind::Row, "Mirela  Thief  In the Town"),
                (SeenKind::Field, "Name: fire_blow x0.84"),
                (SeenKind::Image, "elem_fire"),
                (SeenKind::Off, "fire_blow"),
            ],
        ));
    }

    #[test]
    #[should_panic(expected = "a screen of the net's own | fire_blow")]
    fn a_content_key_on_a_screen_fails_the_test_that_drew_it() {
        if std::env::var_os("GM_WORDS_DEBT_OUT").is_some() {
            panic!("a screen of the net's own | fire_blow (collecting: nothing fails)");
        }
        judge(&frame(
            "a screen of the net's own",
            &[(SeenKind::Label, "fire_blow")],
        ));
    }

    #[test]
    #[should_panic(expected = "a screen of the net's own | parry")]
    fn a_key_that_is_a_plain_word_fails_too_and_a_row_is_judged_by_its_cells() {
        if std::env::var_os("GM_WORDS_DEBT_OUT").is_some() {
            panic!("a screen of the net's own | parry (collecting: nothing fails)");
        }
        judge(&frame(
            "a screen of the net's own",
            &[(SeenKind::Row, "Parry  parry  ready")],
        ));
    }

    #[test]
    fn the_debt_file_is_sorted_and_says_nothing_twice() {
        let lines: Vec<&str> = DEBT.lines().collect();
        let mut sorted = lines.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            lines, sorted,
            "words_debt.txt: `scripts/check-words-debt.sh --write` keeps it so"
        );
        assert!(lines.iter().all(|l| l.contains(" | ")));
    }
}
