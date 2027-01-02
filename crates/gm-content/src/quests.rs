//! The table of quests (CONTENT.md 3.5; START.md 5, "Toma's questions, the contract"):
//! `assets/content/quests.toml`, a `[[quest]]` a row, compiled into `ContentPack::quests`.
//! What a row may name of the other tables (a person, a trial that opens it, a trial whose
//! creature it is done against) and that its key is nobody else's is
//! `ContentPack::validate_quests`, once the pack has them; here a row is read and its deed
//! made of the field of its kind (TB-306): `cell` (with `against`) is the one kind today, and
//! the cell is one of the six.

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
    // (A later kind of deed is a field of its own beside `cell`, and a row names one.)
    let Some(cell) = &row.cell else {
        return Err(fault("it names no deed (`cell`)".into()));
    };
    let cell = Cell::from_name(cell).ok_or_else(|| {
        let names: Vec<&str> = Cell::ALL.iter().map(|c| c.name()).collect();
        fault(format!("cell {cell:?} ({})", names.join(", ")))
    })?;
    Ok(QuestDef {
        key: row.key.clone(),
        giver: row.giver.clone(),
        deed: Deed::Cell {
            cell,
            against: row.against.clone(),
        },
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
    /// Sparring Masters, the other three wait for the Yard, the Gate and the Rite.
    #[test]
    fn the_shipped_questions_are_toma_s_six() {
        let pack = crate::load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let rows: Vec<(&str, &str, &str, &str, Option<u8>)> = pack
            .quests
            .iter()
            .map(|q| {
                let Deed::Cell { against, .. } = &q.deed;
                (
                    q.key.as_str(),
                    q.after.as_str(),
                    against.as_str(),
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
        let cells: Vec<Cell> = pack.quests.iter().filter_map(QuestDef::cell).collect();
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
        assert!(pack.quests.iter().all(|q| q.giver == "toma"));
        // `yard` is the Sparring Masters' trial.
        let yard = pack.trials.iter().find(|t| t.key == "yard").unwrap();
        assert_eq!(yard.creature, "yard_master");
        let acts = &pack.trials[pack.trials.len() - pack.quests.len()..];
        assert_eq!(
            acts.to_vec(),
            pack.quests.iter().map(QuestDef::act).collect::<Vec<_>>()
        );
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
        assert_eq!(load("").expect("no table"), Vec::new());
    }
}
