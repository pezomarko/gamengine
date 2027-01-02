//! The table of quests (CONTENT.md 3.5; START.md 5, "Toma's questions, the contract"):
//! `assets/content/quests.toml`, a `[[quest]]` a row, compiled into `ContentPack::quests`.
//! What a row may name of the other tables (a person, a trial that opens it, a trial whose
//! creature it is done against) and that its key is nobody else's is
//! `ContentPack::validate_quests`, once the pack has them; here a row is read and its deed
//! made of the field of its kind, one a row (TB-306 to TB-308): `cell` (with `against`), whose
//! cell is one of the six, `speak` (the persons to speak to) or `carry` (the person a thing
//! is carried to).

use gm_core::trial::{Cell, Deed, QuestDef};
use serde::Deserialize;

use crate::ContentError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestsFile {
    #[serde(default)]
    quest: Vec<QuestRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestRow {
    key: String,
    giver: String,
    #[serde(default)]
    cell: Option<String>,
    #[serde(default)]
    speak: Option<Vec<String>>,
    #[serde(default)]
    carry: Option<String>,
    #[serde(default)]
    take: Option<String>,
    #[serde(default)]
    after: String,
    #[serde(default)]
    against: String,
    map: String,
    #[serde(default)]
    letter: Option<u8>,
}

fn compile(row: &QuestRow) -> Result<QuestDef, ContentError> {
    let fault =
        |what: String| ContentError::Invalid(format!("quests.toml: quest {}: {what}", row.key));
    // (Each kind of deed is a field of its own, and a row names one.)
    let named = [
        row.cell.is_some(),
        row.speak.is_some(),
        row.carry.is_some(),
        row.take.is_some(),
    ];
    match named.iter().filter(|n| **n).count() {
        0 => {
            return Err(fault(
                "it names no deed (`cell`, `speak`, `carry` or `take`)".into(),
            ));
        }
        1 => {}
        _ => {
            return Err(fault(
                "it names two deeds (one of `cell`, `speak`, `carry`, `take`)".into(),
            ));
        }
    }
    if row.cell.is_none() && !row.against.is_empty() {
        return Err(fault("`against` is a cell's deed's".into()));
    }
    let deed = match (&row.cell, &row.speak, &row.carry) {
        (Some(cell), _, _) => {
            let cell = Cell::from_name(cell).ok_or_else(|| {
                let names: Vec<&str> = Cell::ALL.iter().map(|c| c.name()).collect();
                fault(format!("cell {cell:?} ({})", names.join(", ")))
            })?;
            Deed::Cell {
                cell,
                against: row.against.clone(),
            }
        }
        (_, Some(to), _) => Deed::Speak { to: to.clone() },
        (_, _, Some(to)) => Deed::Carry { to: to.clone() },
        (_, _, None) => Deed::Take {
            place: row.take.clone().unwrap_or_default(),
        },
    };
    Ok(QuestDef {
        key: row.key.clone(),
        giver: row.giver.clone(),
        deed,
        after: row.after.clone(),
        map: row.map.clone(),
        letter: row.letter,
    })
}

/// The rows of `quests.toml` (an empty text: none), read; not yet held to the pack.
pub fn load(text: &str) -> Result<Vec<QuestDef>, ContentError> {
    let file: QuestsFile = toml::from_str(text).map_err(|e| ContentError::Toml {
        path: "quests.toml".into(),
        source: e,
    })?;
    file.quest.iter().map(compile).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::tick::TickRate;
    use std::path::Path;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

    /// The shipped table: brother Toma's six, in the order he asks them, each carried as the
    /// act of its map at the end of the trials; the first three are done against the Yard's
    /// Sparring Masters, the other three wait for the Yard, the Gate and the Rite. Beside them
    /// (TB-307) prior Dobrovit's count of the eight brethren, after the Yard, with no letter,
    /// each brother a part carried as an act of its own.
    #[test]
    fn the_shipped_questions_are_toma_s_six_and_the_prior_s_count() {
        let pack = crate::load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let toma: Vec<&QuestDef> = pack.quests.iter().filter(|q| q.giver == "toma").collect();
        let rows: Vec<(&str, &str, &str, &str, Option<u8>)> = toma
            .iter()
            .map(|q| {
                let against = match &q.deed {
                    Deed::Cell { against, .. } => against.as_str(),
                    Deed::Speak { .. } | Deed::Carry { .. } | Deed::Take { .. } => "",
                };
                (
                    q.key.as_str(),
                    q.after.as_str(),
                    against,
                    q.map.as_str(),
                    q.letter,
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("toma_attack", "", "yard", "town", Some(1)),
                ("toma_guard", "", "yard", "town", Some(2)),
                ("toma_body", "", "yard", "town", Some(3)),
                ("toma_second", "yard", "", "town", Some(4)),
                ("toma_weapon", "gate", "", "dungeon", Some(5)),
                ("toma_signature", "rite", "", "town", Some(6)),
            ]
        );
        let cells: Vec<Cell> = toma.iter().filter_map(|q| q.cell()).collect();
        assert_eq!(
            cells,
            [
                Cell::Attack,
                Cell::Guard,
                Cell::Skill,
                Cell::Second,
                Cell::Spell,
                Cell::Signature
            ]
        );
        let count = &pack.quests[6];
        assert_eq!(pack.quests.len(), 9);
        // (TB-309) brother Krševan's ringed stone, taken at the land's goal of its key.
        let stone = &pack.quests[8];
        let at = Deed::Take {
            place: "ringed_stone".into(),
        };
        assert_eq!(
            (stone.key.as_str(), stone.giver.as_str(), stone.back_to()),
            ("ringed_stone", "krsevan", "krsevan")
        );
        assert_eq!((&stone.deed, stone.after.as_str()), (&at, "yard"));
        assert_eq!((stone.map.as_str(), stone.letter), ("town", None));
        // (TB-308) the gardener's basket for the infirmarian.
        let herbs = &pack.quests[7];
        let basket = Deed::Carry {
            to: "infirmarian".into(),
        };
        assert_eq!(
            (herbs.key.as_str(), herbs.giver.as_str()),
            ("herbs", "gardener")
        );
        assert_eq!((&herbs.deed, herbs.after.as_str()), (&basket, "yard"));
        let brethren = [
            "krsevan",
            "stjepan",
            "gardener",
            "cook",
            "sacristan",
            "infirmarian",
            "mason",
            "carpenter",
        ];
        assert_eq!(
            (
                count.key.as_str(),
                count.giver.as_str(),
                count.after.as_str()
            ),
            ("count_brethren", "prior", "yard")
        );
        assert_eq!(count.parts(), brethren);
        assert_eq!((count.map.as_str(), count.letter), ("town", None));
        // `yard` is the Sparring Masters' trial.
        let yard = pack.trials.iter().find(|t| t.key == "yard").unwrap();
        assert_eq!(yard.creature, "yard_master");
        let acts: Vec<_> = pack.quests.iter().flat_map(QuestDef::acts).collect();
        assert_eq!(acts.len(), 6 + 1 + 8 + 2 + 2);
        assert_eq!(pack.trials[pack.trials.len() - acts.len()..].to_vec(), acts);
        // The seven stages are what they were: a question completes none.
        assert_eq!(pack.stages.len(), 7);
        assert!(pack.quests.iter().all(|q| pack.stage_of(&q.key).is_none()));
    }

    /// A row the reader cannot make a question of is refused with the row and the fault: an
    /// unknown cell, a row with no deed, and a field the table does not have (the round's
    /// deed and the master's round of the contract's first text among them). A row with no
    /// letter lights none (TB-306).
    #[test]
    fn a_row_that_is_no_question_is_refused() {
        let row = |extra: &str| {
            format!("[[quest]]\nkey = \"toma_x\"\ngiver = \"toma\"\nmap = \"town\"\n{extra}")
        };
        let fault = |extra: &str| match load(&row(extra)) {
            Err(e) => e.to_string(),
            Ok(q) => panic!("{extra:?} was read as {q:?}"),
        };
        let says = |extra: &str, what: &str| {
            let found = fault(extra);
            assert!(
                found.contains("quest toma_x") || found.contains("quests.toml"),
                "{found}"
            );
            assert!(found.contains(what), "{extra:?}: {found}");
        };
        says("cell = \"kick\"", "cell \"kick\" (attack, second, guard");
        says("letter = 1", "names no deed");
        says("against = \"yard\"", "names no deed");
        says("cell = \"attack\"\ndeed = \"round\"", "unknown field");
        says("cell = \"attack\"\nround = 1", "unknown field");
        says("cell = \"second\"\nreward = 2", "unknown field");
        let read = load(&row("cell = \"guard\"\nagainst = \"yard\"\nletter = 2")).expect("a row");
        let guard = Deed::Cell {
            cell: Cell::Guard,
            against: "yard".into(),
        };
        assert_eq!((&read[0].deed, read[0].letter), (&guard, Some(2)));
        assert_eq!(read[0].after, "");
        let none = load(&row("cell = \"guard\"")).expect("a row with no letter");
        assert_eq!(none[0].letter, None);
        // TB-307: the persons to speak to, in place of a cell; never both, never `against`.
        let speak = load(&row("speak = [\"porter\", \"ciril\"]")).expect("a speak row");
        let to = vec!["porter".to_string(), "ciril".to_string()];
        assert_eq!(speak[0].deed, Deed::Speak { to });
        says("cell = \"guard\"\nspeak = [\"porter\"]", "two deeds");
        says(
            "speak = [\"porter\"]\nagainst = \"yard\"",
            "a cell's deed's",
        );
        // TB-308: the person a thing is carried to.
        let carry = load(&row("carry = \"porter\"")).expect("a carry row");
        assert_eq!(
            carry[0].deed,
            Deed::Carry {
                to: "porter".into()
            }
        );
        says("carry = \"porter\"\nspeak = [\"ciril\"]", "two deeds");
        // TB-309: a place of the land where the thing is taken.
        let take = load(&row("take = \"ringed_stone\"")).expect("a take row");
        assert_eq!(
            take[0].deed,
            Deed::Take {
                place: "ringed_stone".into()
            }
        );
        assert_eq!(load("").expect("no table"), Vec::new());
    }
}
