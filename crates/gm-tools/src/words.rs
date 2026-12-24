//! `gm-tools words` (docs/WORDS.md 6): the words table held to its lint and to the content.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use clap::Subcommand;
use gm_core::tick::TickRate;
use gm_core::vocab::{Mode, Status};
use gm_words::lint::{self, Rows};
use gm_words::source;

#[derive(Subcommand)]
pub enum WordsCmd {
    /// Every string against the lint's lists; every content row a player can see against
    /// its words, both ways; exit 1 with the list of what is wrong.
    Check {
        #[arg(long, default_value = "assets/words/en.toml")]
        words: PathBuf,
        #[arg(long, default_value = "assets/words/lint.toml")]
        lint: PathBuf,
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
    },
    /// Judge what a client drew (`gm-client --words-log FILE`, a line a string): the lint
    /// of a whole scripted journey, the only net that sees a server's sentence
    /// (docs/WORDS.md 6). Exit 1 with the list; `--count` only counts.
    Lint {
        #[arg(long)]
        log: PathBuf,
        #[arg(long, default_value = "assets/words/lint.toml")]
        lint: PathBuf,
        /// Print the number of strings and of breaches and exit 0.
        #[arg(long)]
        count: bool,
    },
    /// Write the blob a browser fetches beside the wasm (docs/WORDS.md 5.3).
    Build {
        #[arg(long, default_value = "assets/words/en.toml")]
        words: PathBuf,
        /// The file to write, `words.en.gmw` by custom.
        #[arg(long)]
        out: PathBuf,
    },
}

pub fn run(cmd: WordsCmd) -> Result<()> {
    match cmd {
        WordsCmd::Check {
            words,
            lint,
            content,
        } => check(&words, &lint, &content),
        WordsCmd::Lint { log, lint, count } => lint_log(&log, &lint, count),
        WordsCmd::Build { words, out } => {
            let blob = source::blob(&entries(&words)?, "en");
            std::fs::write(&out, &blob).with_context(|| format!("writing {}", out.display()))?;
            println!("words: {} bytes in {}", blob.len(), out.display());
            Ok(())
        }
    }
}

/// What is wrong with the strings of a `--words-log`, a line each.
pub fn drawn(log: &str, lists: &lint::Lists) -> Vec<lint::Finding> {
    log.lines()
        .filter(|line| !line.trim().is_empty())
        .flat_map(|line| {
            lint::drawn(line, lists)
                .into_iter()
                .chain(lint::key(line.trim()))
        })
        .collect()
}

fn lint_log(log: &Path, lint_path: &Path, count: bool) -> Result<()> {
    let text =
        std::fs::read_to_string(log).with_context(|| format!("reading {}", log.display()))?;
    let lint_text = std::fs::read_to_string(lint_path)
        .with_context(|| format!("reading {}", lint_path.display()))?;
    let lists = source::lists(&lint_text).map_err(|e| anyhow!("{}: {e}", lint_path.display()))?;
    let found = drawn(&text, &lists);
    let strings = text.lines().filter(|l| !l.trim().is_empty()).count();
    println!("words: {strings} strings drawn, {} breaches", found.len());
    if count || found.is_empty() {
        return Ok(());
    }
    for finding in &found {
        eprintln!("words: {:?}: {}", finding.rule, finding.what);
    }
    bail!(
        "{} things a player may not read in {}",
        found.len(),
        log.display()
    )
}

fn entries(path: &Path) -> Result<Vec<(String, String)>> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    source::flatten(&text).map_err(|e| anyhow!("{}: {e}", path.display()))
}

/// The rows of the content a player can see, by the family their words are filed under.
pub fn rows(content: &Path) -> Result<Vec<Rows<'static>>> {
    let pack = gm_content::load_dir(content, TickRate::COMBAT).map_err(|e| anyhow!("{e}"))?;
    let items = gm_content::items::load_items(content).map_err(|e| anyhow!("{e}"))?;
    let family = |family: &'static str, keys: Vec<String>, fields: &'static [&'static str]| Rows {
        family,
        keys,
        fields,
        unique_names: true,
        closed: true,
    };
    let fixed = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    let creatures = pack.creatures.iter().filter(|c| !c.npc);
    // A step of the journey is named as its stage; the other trials are named as trials.
    let (stages, trials): (Vec<_>, Vec<_>) = pack
        .trials
        .iter()
        .map(|t| t.key.clone())
        .partition(|key| gm_words::find("stage", key, "name").is_some());
    Ok(vec![
        family(
            "ability",
            pack.abilities.iter().map(|a| a.key.clone()).collect(),
            &["name", "line"],
        ),
        family(
            "item",
            items.templates.iter().map(|t| t.id.clone()).collect(),
            &["name", "line"],
        ),
        family(
            "material",
            items.materials.iter().map(|m| m.id.clone()).collect(),
            &["name", "line"],
        ),
        family(
            "body",
            pack.bodies.iter().map(|b| b.key.clone()).collect(),
            &["name", "who", "blurb", "play"],
        ),
        family(
            "creature",
            creatures.map(|c| c.key.clone()).collect(),
            &["name", "a", "line", "tip"],
        ),
        family(
            "companion",
            pack.builds.iter().map(|b| b.name.clone()).collect(),
            &["name", "line"],
        ),
        family("trial", trials, &["name", "line"]),
        Rows {
            family: "stage",
            keys: stages,
            fields: &["name", "do", "done"],
            unique_names: true,
            // The table has stages no trial stands behind (the arrival, what comes after).
            closed: false,
        },
        family(
            "status",
            Status::ALL.iter().map(|s| s.name().to_string()).collect(),
            &["name", "line"],
        ),
        family(
            "style",
            Mode::ALL.iter().map(|m| m.name().to_string()).collect(),
            &["name", "line"],
        ),
        family(
            "element",
            fixed(&["fire", "water", "grass", "electric", "ground", "air"]),
            &["name", "line", "beats"],
        ),
        family(
            "attribute",
            fixed(&["str", "agi", "con", "int", "spr"]),
            &["short", "name", "line", "each"],
        ),
    ])
}

fn check(words: &Path, lint_path: &Path, content: &Path) -> Result<()> {
    let entries = entries(words)?;
    let lint_text = std::fs::read_to_string(lint_path)
        .with_context(|| format!("reading {}", lint_path.display()))?;
    let lists = source::lists(&lint_text).map_err(|e| anyhow!("{}: {e}", lint_path.display()))?;
    let rows = rows(content)?;
    let covered: usize = rows.iter().map(|r| r.keys.len()).sum();
    let found = lint::table(&entries, &lists, &rows);
    let blob = source::blob(&entries, "en");
    if blob != gm_words::ENGLISH {
        bail!(
            "{} is not the table this program was built from: build again",
            words.display()
        );
    }
    let text: usize = entries.iter().map(|(_, t)| t.len()).sum();
    println!(
        "words: {} strings, {text} bytes of text, {} bytes as a blob; {covered} content rows have their words",
        entries.len(),
        blob.len()
    );
    if found.is_empty() {
        return Ok(());
    }
    for finding in &found {
        eprintln!("words: {finding}");
    }
    bail!("{} things are wrong with {}", found.len(), words.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/words");
    const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

    #[test]
    fn the_shipped_words_pass_the_check() {
        let dir = Path::new(WORDS);
        check(
            &dir.join("en.toml"),
            &dir.join("lint.toml"),
            Path::new(CONTENT),
        )
        .expect("words check");
    }

    #[test]
    fn every_content_row_a_player_can_see_has_its_words() {
        let rows = rows(Path::new(CONTENT)).unwrap();
        let of = |family: &str| rows.iter().find(|r| r.family == family).unwrap().keys.len();
        assert_eq!(
            (of("ability"), of("item"), of("material"), of("body")),
            (97, 37, 19, 8)
        );
        assert_eq!(
            (of("status"), of("style"), of("element"), of("attribute")),
            (20, 3, 6, 5)
        );
        for family in &rows {
            for (key, field) in family
                .keys
                .iter()
                .flat_map(|k| family.fields.iter().map(move |f| (k, f)))
            {
                assert!(
                    gm_words::find(family.family, key, field).is_some(),
                    "{}.{key}.{field} has no word",
                    family.family
                );
            }
        }
    }

    /// The web page is not drawn by the client and cannot ask by key: it is held to the
    /// table here, sentence by sentence (docs/WORDS.md 7).
    #[test]
    fn the_web_page_says_what_the_table_says() {
        use gm_words::{W, w};
        let web = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../web"));
        let page = std::fs::read_to_string(web.join("index.html")).unwrap();
        let boot = std::fs::read_to_string(web.join("boot.js")).unwrap();
        for key in [
            W::GameName,
            W::UiLoginAccount,
            W::UiLoginAccountHint,
            W::UiLoginPassword,
            W::UiLoginPasswordAgain,
            W::UiLoginNoRecovery,
            W::UiLoginNewTitle,
            W::UiLoginLogIn,
            W::UiLoginOffline,
            W::UiWebFullscreen,
        ] {
            assert!(
                page.contains(&format!("{}<", w(key))),
                "index.html lacks {key:?}: {:?}",
                w(key)
            );
        }
        for key in [
            W::UiLoginLogIn,
            W::UiLoginCreateAccount,
            W::UiLoginErrorPasswordsDiffer,
            W::UiLoginErrorOfflineOnly,
            W::UiWebLoading,
            W::UiWebEnded,
            W::UiWebNoDraw,
            W::UiWebNoConnect,
            W::UiWebOfflineOnly,
            W::UiWebTapFullscreen,
            W::UiWebFullscreenRefused,
            W::UiWebFullscreenStuck,
            W::UiWebDownloadFailed,
        ] {
            assert!(boot.contains(w(key)), "boot.js lacks {key:?}: {:?}", w(key));
        }
        // And nothing of what the page said before: the machine's words.
        for old in [
            "This browser has ",
            "config.json names",
            ">email<",
            ">log in<",
            ">walk around",
        ] {
            assert!(
                !page.contains(old) && !boot.contains(old),
                "the page still says {old:?}"
            );
        }
    }

    /// A map names its places by key (`gm_area`'s `key`, a `gm_sign`'s `text`
    /// `place.<key>.name`): the corner's label and the signposts take the name from the
    /// table, so every key a committed map names must be there.
    #[test]
    fn every_place_a_committed_map_names_has_its_words() {
        let maps = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/src"
        ));
        let value = |line: &str, field: &str| -> Option<String> {
            let rest = line.trim().strip_prefix(&format!("\"{field}\" \""))?;
            Some(rest.strip_suffix('"')?.to_string())
        };
        let mut named = 0;
        for entry in std::fs::read_dir(maps).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "map") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let zone = ["town", "dungeon", "arena"].contains(&stem);
            let (mut class, mut key, mut sign) = (String::new(), None, None);
            for line in text.lines() {
                if line.trim() == "{" {
                    (class, key, sign) = (String::new(), None, None);
                } else if let Some(c) = value(line, "classname") {
                    class = c;
                } else if let Some(k) = value(line, "key") {
                    key = Some(k);
                } else if let Some(t) = value(line, "text") {
                    sign = Some(t);
                } else if line.trim() == "}" {
                    // A goal of the journey points at a place, a stage, somebody of the
                    // town, or the way to another zone (`to:dungeon`).
                    if class == "gm_goal" {
                        let goal = key.take().unwrap_or_default();
                        named += 1;
                        let known = match goal.strip_prefix("to:") {
                            Some(zone) => gm_words::find("place", zone, "name").is_some(),
                            None => ["place", "stage", "person"]
                                .iter()
                                .any(|family| gm_words::find(family, &goal, "name").is_some()),
                        };
                        assert!(
                            known,
                            "{}: the goal {goal:?} has no word (place, stage or person)",
                            path.display()
                        );
                        continue;
                    }
                    let place = match class.as_str() {
                        "gm_area" => key.take(),
                        // A zone's signs name places; a tool's demonstration map
                        // (vocab.map) may say what it likes.
                        "gm_sign" => sign.take().and_then(|t| {
                            let key = t
                                .strip_prefix("place.")
                                .and_then(|t| t.strip_suffix(".name"));
                            assert!(
                                key.is_some() || !zone,
                                "{}: a sign says {t:?}, not place.KEY.name",
                                path.display()
                            );
                            key.map(str::to_string)
                        }),
                        _ => None,
                    };
                    if let Some(place) = place {
                        named += 1;
                        for field in ["name", "the", "line"] {
                            assert!(
                                gm_words::find("place", &place, field).is_some(),
                                "{} names place.{place}: the words table has no place.{place}.{field}",
                                path.display()
                            );
                        }
                    }
                }
            }
        }
        assert!(
            named >= 8,
            "the town alone names eight areas; found {named}"
        );
    }

    /// The skin's Title and Big faces hold letters, digits and a few marks
    /// (`content::Chars::Fixed`), its Display face fewer (`Headline`): a string set in
    /// them must stay inside. Which screen sets which string in which face the table does
    /// not know; held here are the keys that are names and titles by their place in the
    /// table, and the game's own name to the headline's set.
    #[test]
    fn names_and_titles_stay_inside_the_title_faces() {
        use crate::content::{Chars, charset};
        const TITLES: &[&str] = &[
            "game.name",
            "*.title",
            "*.title_*",
            "*_title",
            "ability.*.name",
            "item.*.name",
            "material.*.name",
            "body.*.name",
            "creature.*.name",
            "person.*.name",
            "companion.*.name",
            "place.*.name",
            "stage.*.name",
            "stage.*.done",
            "status.*.name",
            "element.*.name",
            "style.*.name",
            "trial.*.name",
            "cell.*.name",
            "layer.*.name",
            "attribute.*.name",
            "attribute.*.short",
            "stat.*.name",
            "pool.*",
        ];
        let text = std::fs::read_to_string(Path::new(WORDS).join("en.toml")).unwrap();
        let fixed = charset(Chars::Fixed);
        let headline = charset(Chars::Headline);
        let mut judged = 0;
        for (key, text) in source::flatten(&text).unwrap() {
            if !TITLES.iter().any(|pattern| lint::glob(pattern, &key)) {
                continue;
            }
            judged += 1;
            // A placeholder is filled with a name, which is judged under its own key.
            let mut plain = String::new();
            let mut rest = text.as_str();
            while let Some(open) = rest.find('{') {
                plain.push_str(&rest[..open]);
                rest = rest[open..]
                    .find('}')
                    .map_or("", |close| &rest[open + close + 1..]);
            }
            plain.push_str(rest);
            let set = if key == "game.name" {
                &headline
            } else {
                &fixed
            };
            let strange: String = plain.chars().filter(|c| !set.contains(c)).collect();
            assert!(
                strange.is_empty(),
                "{key} = {text:?}: {strange:?} is in no title face"
            );
        }
        assert!(judged > 250, "{judged} names and titles");
    }

    #[test]
    fn a_journey_s_log_is_judged_line_by_line() {
        let lists = lint::shipped();
        let log = "Town \u{b7} Esc Menu \u{b7} Enter Chat\nEmber Flick\n\nfire_blow\nparry\nblows x0.84\n";
        let rules: Vec<lint::Rule> = drawn(log, &lists).iter().map(|f| f.rule).collect();
        assert_eq!(
            rules,
            [
                lint::Rule::SnakeCase,
                lint::Rule::IsKey,
                lint::Rule::IsKey,
                lint::Rule::BareMultiplier,
                lint::Rule::FloatNoise,
            ]
        );
    }

    #[test]
    fn a_table_with_a_row_missing_or_a_banned_term_fails_the_check() {
        let dir = Path::new(WORDS);
        let text = std::fs::read_to_string(dir.join("en.toml")).unwrap();
        let lists =
            source::lists(&std::fs::read_to_string(dir.join("lint.toml")).unwrap()).unwrap();
        let rows = rows(Path::new(CONTENT)).unwrap();
        let found = |text: &str| lint::table(&source::flatten(text).unwrap(), &lists, &rows);
        assert_eq!(found(&text), Vec::new());
        let without = text.replace("[ability.kick]\nname = \"Kick\"\n", "[ability.kick]\n");
        assert_ne!(without, text);
        assert_eq!(
            found(&without)
                .iter()
                .map(|f| (f.rule, f.key.as_str()))
                .collect::<Vec<_>>(),
            [(lint::Rule::Missing, "ability.kick.name")]
        );
        let banned = text.replace("name = \"Kick\"", "name = \"Kick Mode\"");
        assert_eq!(
            found(&banned).iter().map(|f| f.rule).collect::<Vec<_>>(),
            [lint::Rule::Banned]
        );
        let long = text.replace(
            "name = \"Kick\"",
            "name = \"A Kick With Far Too Long A Name\"",
        );
        assert_eq!(
            found(&long).iter().map(|f| f.rule).collect::<Vec<_>>(),
            [lint::Rule::TooLong]
        );
    }
}
