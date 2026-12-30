//! The table of quests (CONTENT.md 3.5; START.md 5, "Toma's questions, the contract"):
//! `assets/content/quests.toml`, a `[[quest]]` a row, compiled into `ContentPack::quests`.
//! What a row may name of the other tables (a person, a stage, a trial's round) and that its
//! key is nobody else's is `ContentPack::validate_quests`, once the pack has them; here a row
//! is read: its cell is one of the six, its deed one of the two kinds, with what that kind
//! needs and nothing it does not.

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
    cell: String,
    #[serde(default)]
    after: String,
    deed: String,
    #[serde(default)]
    trial: String,
    #[serde(default)]
    round: u8,
    map: String,
    letter: u8,
}

fn compile(row: &QuestRow) -> Result<QuestDef, ContentError> {
    let bad =
        |what: String| ContentError::Invalid(format!("quests.toml: quest {}: {what}", row.key));
    let cell = Cell::from_name(&row.cell).ok_or_else(|| {
        let names: Vec<&str> = Cell::ALL.iter().map(|c| c.name()).collect();
        bad(format!("cell {:?} ({})", row.cell, names.join(", ")))
    })?;
    let deed = match row.deed.as_str() {
        "round" if row.trial.is_empty() || row.round == 0 => {
            return Err(bad(
                "a round names its trial and its number (trial, round)".into()
            ));
        }
        "round" => Deed::Round {
            trial: row.trial.clone(),
            round: row.round,
        },
        "used" if !row.trial.is_empty() || row.round != 0 => {
            return Err(bad("a cell used names no trial and no round".into()));
        }
        "used" => Deed::Used,
        other => return Err(bad(format!("deed {other:?} (round, used)"))),
    };
    Ok(QuestDef {
        key: row.key.clone(),
        giver: row.giver.clone(),
        cell,
        after: row.after.clone(),
        deed,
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
    /// act of its map at the end of the trials; the first three are the Yard's rounds in
    /// their order, the other three wait for the Yard, the Gate and the Rite.
    #[test]
    fn the_shipped_questions_are_toma_s_six() {
        let pack = crate::load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let rows: Vec<(&str, &str, &str, &str, u8)> = pack
            .quests
            .iter()
            .map(|q| {
                let deed = match &q.deed {
                    Deed::Round { trial, round: 1 } if trial == "yard" => "round 1",
                    Deed::Round { trial, round: 2 } if trial == "yard" => "round 2",
                    Deed::Round { trial, round: 3 } if trial == "yard" => "round 3",
                    Deed::Round { .. } => "another round",
                    Deed::Used => "used",
                };
                (
                    q.key.as_str(),
                    q.after.as_str(),
                    deed,
                    q.map.as_str(),
                    q.letter,
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("toma_attack", "", "round 1", "town", 1),
                ("toma_guard", "", "round 2", "town", 2),
                ("toma_body", "", "round 3", "town", 3),
                ("toma_second", "yard", "used", "town", 4),
                ("toma_weapon", "gate", "used", "dungeon", 5),
                ("toma_signature", "rite", "used", "town", 6),
            ]
        );
        assert!(pack.quests.iter().all(|q| q.giver == "toma"));
        let acts = &pack.trials[pack.trials.len() - 6..];
        assert_eq!(
            acts.to_vec(),
            pack.quests.iter().map(QuestDef::act).collect::<Vec<_>>()
        );
        // The seven stages are what they were: a question completes none.
        assert_eq!(pack.stages.len(), 7);
        assert!(pack.quests.iter().all(|q| pack.stage_of(&q.key).is_none()));
    }

    /// A row the reader cannot make a question of is refused with the row and the fault.
    #[test]
    fn a_row_that_is_no_question_is_refused() {
        let row = |extra: &str| {
            format!(
                "[[quest]]\nkey = \"toma_x\"\ngiver = \"toma\"\nmap = \"town\"\nletter = 1\n{extra}"
            )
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
        says(
            "cell = \"kick\"\ndeed = \"used\"",
            "cell \"kick\" (attack, second, guard",
        );
        says(
            "cell = \"second\"\ndeed = \"asked\"",
            "deed \"asked\" (round, used)",
        );
        says(
            "cell = \"attack\"\ndeed = \"round\"\nround = 1",
            "names its trial and its number",
        );
        says(
            "cell = \"attack\"\ndeed = \"round\"\ntrial = \"yard\"",
            "names its trial and its number",
        );
        says(
            "cell = \"second\"\ndeed = \"used\"\nround = 2",
            "names no trial and no round",
        );
        says(
            "cell = \"second\"\ndeed = \"used\"\nreward = 2",
            "unknown field",
        );
        let read = load(&row(
            "cell = \"guard\"\ndeed = \"round\"\ntrial = \"yard\"\nround = 2",
        ))
        .expect("a round");
        assert_eq!(read[0].cell, Cell::Guard);
        assert_eq!(
            read[0].deed,
            Deed::Round {
                trial: "yard".into(),
                round: 2
            }
        );
        assert_eq!(load("").expect("no table"), Vec::new());
    }
}
