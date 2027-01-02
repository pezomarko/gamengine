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
        same: Vec::new(),
        closed: true,
    };
    let fixed = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    let creatures = pack.creatures.iter().filter(|c| !c.npc);
    // A step of the journey is named as its stage; the other trials are named as trials,
    // but a question's act, which is named as its question (`quest`).
    let question = |key: &str| pack.is_quest_act(key);
    let quests = |of: &dyn Fn(&gm_core::trial::QuestDef) -> bool| -> Vec<String> {
        pack.quests
            .iter()
            .filter(|q| of(q))
            .map(|q| q.key.clone())
            .collect()
    };
    let mut givers: Vec<String> = pack.quests.iter().map(|q| q.giver.clone()).collect();
    givers.sort();
    givers.dedup();
    let (stages, trials): (Vec<_>, Vec<_>) = pack
        .trials
        .iter()
        .filter(|t| !question(&t.key))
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
        Rows {
            // A woman and her man are one body (BODIES.md 6.10): where the word has no
            // sex they are named alike, the Elder and the Elder.
            same: pack
                .bodies
                .iter()
                .filter_map(|man| {
                    let woman = pack.bodies.get(man.man_of? as usize)?;
                    Some((woman.key.clone(), man.key.clone()))
                })
                .collect(),
            ..family(
                "body",
                pack.bodies.iter().map(|b| b.key.clone()).collect(),
                &["name", "who", "blurb", "play"],
            )
        },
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
        // The quests (WORDS.md 4 and 6): a row of quests.toml has its `ask` and `do`, and a
        // word of the family is a row's. A row that lights a letter has its `letter` too (the
        // second rows, TB-306); one that lights none has none ([`stray_letters`]).
        // (`questsay`, brother Toma's own sentence by an ability's key, is held to nothing: a
        // row there may outlive its ability.)
        Rows {
            unique_names: false,
            ..family(
                "quest",
                pack.quests.iter().map(|q| q.key.clone()).collect(),
                &["ask", "do"],
            )
        },
        Rows {
            unique_names: false,
            closed: false,
            ..family(
                "quest",
                pack.quests
                    .iter()
                    .filter(|q| q.letter.is_some())
                    .map(|q| q.key.clone())
                    .collect(),
                LETTER,
            )
        },
        // (TB-307) One that lights none has the line at its answer; one with no cell a name of
        // its own, which heads its row on the journey's page; one of parts the line that sends
        // the player back to the giver and the giver's thanks.
        Rows {
            unique_names: false,
            closed: false,
            ..family("quest", quests(&|q| q.letter.is_none()), &["done"])
        },
        Rows {
            closed: false,
            ..family("quest", quests(&|q| q.cell().is_none()), &["name"])
        },
        Rows {
            unique_names: false,
            closed: false,
            ..family(
                "quest",
                quests(&|q| !q.parts().is_empty()),
                &["back", "thanks"],
            )
        },
        // (TB-309) One of a thing taken at a place: the place's name, the prompt there and the
        // line at `E` (the place has no model: the words carry it).
        Rows {
            unique_names: false,
            closed: false,
            ..family(
                "quest",
                quests(&|q| matches!(q.deed, gm_core::trial::Deed::Take { .. })),
                &["at", "take", "taken"],
            )
        },
        // A giver of quests has his own line for when every one of his is answered (TB-306).
        Rows {
            unique_names: false,
            closed: false,
            ..family("person", givers, &["done"])
        },
        Rows {
            family: "stage",
            keys: stages,
            fields: &["name", "do", "done"],
            unique_names: true,
            same: Vec::new(),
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

/// The field of the quests' second rows: those that light a letter.
const LETTER: &[&str] = &["letter"];

/// A letter's word for a quest that lights none (TB-306): the client would light a letter the
/// table does not. The quests that light one are the family's rows asked for [`LETTER`]; a
/// `letter` of any other row of the family is an `Orphan`.
fn stray_letters(entries: &[(String, String)], rows: &[Rows<'_>]) -> Vec<lint::Finding> {
    let quest = |r: &&Rows<'_>| r.family == "quest";
    let lit: Vec<&String> = (rows.iter().filter(quest))
        .filter(|r| r.fields == LETTER)
        .flat_map(|r| &r.keys)
        .collect();
    let rows: Vec<&String> = rows.iter().filter(quest).flat_map(|r| &r.keys).collect();
    (entries.iter().map(|(key, _)| key))
        .filter_map(|key| {
            let row = key.strip_prefix("quest.")?.strip_suffix(".letter")?;
            let stray = rows.iter().any(|r| *r == row) && !lit.iter().any(|r| *r == row);
            stray.then(|| lint::Finding {
                key: key.clone(),
                rule: lint::Rule::Orphan,
                what: format!("the quest {row:?} lights no letter"),
            })
        })
        .collect()
}

/// What is wrong with a words table against the content's rows: the lint's table, and a
/// letter for a quest that lights none.
fn findings(
    entries: &[(String, String)],
    lists: &lint::Lists,
    rows: &[Rows<'_>],
) -> Vec<lint::Finding> {
    let mut found = lint::table(entries, lists, rows);
    found.extend(stray_letters(entries, rows));
    found
}

fn check(words: &Path, lint_path: &Path, content: &Path) -> Result<()> {
    let entries = entries(words)?;
    let lint_text = std::fs::read_to_string(lint_path)
        .with_context(|| format!("reading {}", lint_path.display()))?;
    let lists = source::lists(&lint_text).map_err(|e| anyhow!("{}: {e}", lint_path.display()))?;
    let rows = rows(content)?;
    // (The quests' further rows are rows counted already.)
    let rows_of = |r: &&Rows<'_>| r.family != "quest" || r.fields == ["ask", "do"];
    let covered: usize = rows.iter().filter(rows_of).map(|r| r.keys.len()).sum();
    let found = findings(&entries, &lists, &rows);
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
        // (The bodies: the eight and the men of four, BODIES.md 6.10, each pair of which
        // may carry one name.)
        assert_eq!(
            (of("ability"), of("item"), of("material"), of("body")),
            (99, 37, 19, 12)
        );
        let bodies = rows.iter().find(|r| r.family == "body").unwrap();
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            bodies.same,
            [
                pair("huntress", "hunter"),
                pair("sorceress", "sorcerer"),
                pair("elder", "elderman"),
                pair("thief", "thiefman")
            ]
        );
        assert_eq!(
            (of("status"), of("style"), of("element"), of("attribute")),
            (21, 3, 6, 5)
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

    /// The web page is not drawn by the client: it takes its words by key from the JSON the
    /// build writes (`gm-tools web`, docs/WEB.md 5). Every key it names is in the table and
    /// in that JSON; the two things it says without the JSON are the table's too; and it
    /// writes no sentence of its own.
    #[test]
    fn the_web_page_asks_the_table_for_its_words() {
        use gm_words::{W, w};
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let page = std::fs::read_to_string(root.join("web/index.html")).unwrap();
        let boot = std::fs::read_to_string(root.join("web/boot.js")).unwrap();
        let table = std::fs::read_to_string(root.join("assets/words/en.toml")).unwrap();
        let json = crate::web::page_json(&source::flatten(&table).unwrap());
        let json: std::collections::BTreeMap<String, String> = serde_json::from_str(&json).unwrap();
        let mut named = 0;
        let mut ask = |key: &str, by: &str| {
            assert!(
                json.contains_key(key),
                "{by} asks for {key:?}, which the page's JSON lacks"
            );
            named += 1;
        };
        for part in page.split("data-w=\"").skip(1) {
            ask(part.split('"').next().unwrap(), "index.html");
        }
        for part in boot.split("T(\"").skip(1) {
            let key = part.split('"').next().unwrap();
            // (A key that ends in a dot is a family's: its members are listed below.)
            if !key.ends_with('.') {
                ask(key, "boot.js");
            }
        }
        // Keys put together in the page (`"ui.login_error." + fault`, a choice of two).
        for key in [
            "ui.login_error.no_account",
            "ui.login_error.short_password",
            "ui.login_error.passwords_differ",
            "ui.login.create_account",
            "ui.login.log_in",
            "ui.web.tap_fullscreen",
            "ui.web.fullscreen",
            "ui.web.stopped",
            "ui.web.download_failed",
        ] {
            ask(key, "boot.js");
        }
        assert!(named > 30, "the page names {named} keys: was it read?");
        // Said before the JSON is there: the tab's title, the canvas's label, and the one
        // sentence for a JSON that did not come.
        assert!(page.contains(&format!("<title>{}</title>", w(W::GameName))));
        assert!(page.contains(&format!("aria-label=\"{}\"", w(W::GameName))));
        assert!(boot.contains(&format!(
            "const NO_WORDS = \"{}\";",
            w(W::UiWebDownloadFailed)
        )));
        // No other sentence: no text between the body's tags (its comments apart), and no
        // string of three words in the loader but the console's.
        let mut body = page.split("<body>").nth(1).unwrap().to_string();
        while let Some(from) = body.find("<!--") {
            let to = from + body[from..].find("-->").unwrap() + 3;
            body.replace_range(from..to, "");
        }
        for part in body.split('>') {
            let text = part.split('<').next().unwrap().trim();
            assert!(text.is_empty(), "index.html writes {text:?} itself");
        }
        // What the loader hands the console as the client's reason, and wasm-bindgen's own
        // exception, which it must know by its words.
        let machine = [
            "the client did not start: ",
            "Using exceptions for control flow",
        ];
        for line in boot.lines().map(str::trim) {
            if line.starts_with("//") || line.contains("console.") || line.contains("NO_WORDS =") {
                continue;
            }
            for quoted in line.split('"').skip(1).step_by(2) {
                let words = quoted.split(' ').filter(|w| w.len() > 1).count();
                assert!(
                    words < 3 || machine.contains(&quoted),
                    "boot.js writes {quoted:?} itself"
                );
            }
        }
    }

    /// The page's colours are the palette's (LOOK.md 2.1): each `--name: #hex` of its
    /// `:root` is `name` of `palette.toml`, and no colour is written anywhere else.
    #[test]
    fn the_web_page_wears_the_palette() {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let page = std::fs::read_to_string(root.join("web/index.html")).unwrap();
        let palette: toml::Table =
            std::fs::read_to_string(root.join("assets/content/ui/palette.toml"))
                .unwrap()
                .parse()
                .unwrap();
        let (before, rest) = page.split_once(":root {").unwrap();
        let (vars, after) = rest.split_once('}').unwrap();
        let mut held = 0;
        for decl in vars.split(';').map(str::trim).filter(|d| !d.is_empty()) {
            let (name, value) = decl.split_once(':').unwrap();
            let key = name.trim().trim_start_matches("--").replace('-', "_");
            assert_eq!(
                palette.get(&key).and_then(|v| v.as_str()),
                Some(value.trim()),
                "--{key} of index.html against palette.toml"
            );
            held += 1;
        }
        assert!(held > 20, "{held} colours: was the page read?");
        for part in [before, after] {
            let stray = part
                .match_indices('#')
                .map(|(at, _)| &part[at + 1..])
                .find(|s| {
                    let hex = s.chars().take_while(char::is_ascii_hexdigit).count();
                    let ends = s[hex..].chars().next().is_none_or(|c| !c.is_alphanumeric());
                    matches!(hex, 3 | 4 | 6 | 8) && ends
                });
            let stray = stray.map(|s| s.chars().take(8).collect::<String>());
            assert_eq!(stray, None, "a colour outside :root");
            assert!(!part.contains("rgb("), "a colour outside :root");
            assert!(!part.contains("rgba("), "a colour outside :root");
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

    /// The lint lets Gaj's letters into every string but those the display face draws
    /// (WORDS.md 3.8, 2026-12-30): every other face holds all ten, the display face none.
    /// A face widened or cut is a change to `lint.toml` too.
    #[test]
    fn the_lint_s_letters_are_in_every_face_but_the_display_one() {
        use crate::content::{Chars, FACES, charset};
        let letters = lint::shipped().letters;
        assert_eq!(letters.chars().count(), 10);
        for (name, _, chars) in FACES {
            let set = charset(*chars);
            let held: String = letters.chars().filter(|c| set.contains(c)).collect();
            let want = if *name == "display" {
                ""
            } else {
                letters.as_str()
            };
            assert_eq!(held, want, "face {name}");
        }
        assert!(
            FACES
                .iter()
                .any(|(n, _, c)| *n == "display" && *c == Chars::Headline)
        );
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

    /// WORDS.md 6, the questions' words: the family `quest` is held to quests.toml both ways
    /// (a question without its `ask` is `Missing`, words for a question the table has not are
    /// an `Orphan`), and `questsay` to nothing: a row for an ability the content does not
    /// have is no fault, and is linted as any other string.
    #[test]
    fn the_questions_words_are_held_to_the_table_and_toma_s_own_are_not() {
        let dir = Path::new(WORDS);
        let text = std::fs::read_to_string(dir.join("en.toml")).unwrap();
        let lists =
            source::lists(&std::fs::read_to_string(dir.join("lint.toml")).unwrap()).unwrap();
        let rows = rows(Path::new(CONTENT)).unwrap();
        let pack = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).unwrap();
        let quests = rows.iter().find(|r| r.family == "quest").unwrap();
        let keys: Vec<&str> = pack.quests.iter().map(|q| q.key.as_str()).collect();
        assert_eq!(quests.keys, keys);
        assert!(quests.closed);
        // The questions' acts are no trials of the words: no `trial.<a quest's key>` is asked.
        let trials = rows.iter().find(|r| r.family == "trial").unwrap();
        assert!(
            trials.keys.iter().all(|k| !keys.contains(&k.as_str())),
            "{:?}",
            trials.keys
        );
        let found = |text: &str| {
            findings(&source::flatten(text).unwrap(), &lists, &rows)
                .iter()
                .map(|f| (f.rule, f.key.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(found(&text), Vec::new());
        let ask = "ask = \"What is {ability} worth if it lands on nothing? Land it on the Sparring Master.\"\n";
        let without = text.replacen(ask, "", 1);
        assert_ne!(without, text);
        assert_eq!(
            found(&without),
            [(lint::Rule::Missing, "quest.toma_attack.ask".to_string())]
        );
        let stray = format!("{text}\n[quest.toma_extra]\nletter = \"Glagolje\"\n");
        assert_eq!(
            found(&stray),
            [(lint::Rule::Orphan, "quest.toma_extra.letter".to_string())]
        );
        let gone = format!(
            "{text}\n[questsay.no_such_ability]\nask = \"{{ability}}: is it still here?\"\n"
        );
        assert_eq!(found(&gone), Vec::new());
        let loud =
            format!("{text}\n[questsay.no_such_ability]\nask = \"{{ability}}: a kit, then?\"\n");
        assert_eq!(
            found(&loud),
            [(
                lint::Rule::Banned,
                "questsay.no_such_ability.ask".to_string()
            )]
        );
        // And every row's words are where the client will ask for them.
        for q in [
            "toma_attack",
            "toma_guard",
            "toma_body",
            "toma_second",
            "toma_weapon",
            "toma_signature",
        ] {
            for field in ["ask", "do", "letter"] {
                assert!(
                    gm_words::find("quest", q, field).is_some(),
                    "quest.{q}.{field}"
                );
            }
        }
        assert!(gm_words::find("questsay", "charge", "ask").is_some());
    }

    /// TB-306: `letter` is asked of the quests that light one, and is an `Orphan` for one
    /// that lights none (as brother Toma's Az would be if his first question lit nothing).
    #[test]
    fn a_letter_is_held_to_the_quests_that_light_one() {
        let dir = Path::new(WORDS);
        let text = std::fs::read_to_string(dir.join("en.toml")).unwrap();
        let entries = source::flatten(&text).unwrap();
        let lists =
            source::lists(&std::fs::read_to_string(dir.join("lint.toml")).unwrap()).unwrap();
        let mut rows = rows(Path::new(CONTENT)).unwrap();
        let found = |rows: &[Rows<'_>], entries: &[(String, String)]| {
            findings(entries, &lists, rows)
                .iter()
                .map(|f| (f.rule, f.key.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(found(&rows, &entries), Vec::new());
        let lit = rows.iter_mut().find(|r| r.fields == LETTER).unwrap();
        lit.keys.retain(|k| k != "toma_attack");
        let az = "quest.toma_attack.letter".to_string();
        assert_eq!(found(&rows, &entries), [(lint::Rule::Orphan, az.clone())]);
        let without: Vec<_> = entries.iter().filter(|(k, _)| *k != az).cloned().collect();
        assert_eq!(found(&rows, &without), Vec::new());
        // Lit again, and its word gone: `Missing`.
        let rows = super::rows(Path::new(CONTENT)).unwrap();
        assert_eq!(found(&rows, &without), [(lint::Rule::Missing, az)]);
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
