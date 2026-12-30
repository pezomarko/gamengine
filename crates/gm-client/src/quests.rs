//! Brother Toma's questions as the client shows them (START.md 5, "Toma's questions, the
//! contract"; TB-221): what he says at `E`, the mark over him, the line under the objective,
//! the journey's page of them and the line at an answer. Where a question stands is worked
//! out here from the pack's table, the journey the zone sent and the client's own sheet; an
//! empty cell by `Sheet::cell_abilities`, the rule the zone judges a deed by. Whether he was
//! heard is this client's alone: a mark among the settings' lessons of the character
//! (`heard`), on this device.

use gm_core::build::{ContentPack, Sheet};
use gm_core::trial::{Cell, QuestDef};
use gm_words::{W, fill, find, say, w};

/// Where a question stands for a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands<'a> {
    Answered,
    /// Not asked before this trial's pass (a stage's).
    Later(&'a str),
    /// Asked, and nothing sits in the cell in these hands.
    Empty,
    /// Asked: the ability in the cell (its id).
    Open(u16),
}

pub(crate) fn stands<'a>(
    pack: &ContentPack,
    sheet: &Sheet,
    passed: &[String],
    q: &'a QuestDef,
) -> Stands<'a> {
    let has = |k: &str| passed.iter().any(|p| p == k);
    if has(&q.key) {
        Stands::Answered
    } else if !q.after.is_empty() && !has(&q.after) {
        Stands::Later(&q.after)
    } else {
        match sheet.cell_abilities(pack, q.cell).first() {
            Some(&a) => Stands::Open(a),
            None => Stands::Empty,
        }
    }
}

/// The settings' mark of a question heard (beside the lessons' marks of the character).
pub(crate) fn heard(key: &str) -> String {
    format!("heard.{key}")
}

/// An ability's key and its name for a player.
fn ability(pack: &ContentPack, id: u16) -> (&str, String) {
    let def = pack.abilities.iter().find(|d| d.ability.id.0 == id);
    def.map_or(("", String::new()), |d| {
        (
            d.key.as_str(),
            crate::words::ability_name(&d.key, &d.ability.name),
        )
    })
}

/// A cell's name (`cell.<slot>.name`).
pub(crate) fn cell_name(cell: Cell) -> &'static str {
    w(match cell {
        Cell::Attack => W::CellPrimaryName,
        Cell::Second => W::CellSecondaryName,
        Cell::Guard => W::CellGuardName,
        Cell::Skill => W::CellBodyName,
        Cell::Spell => W::CellWeaponName,
        Cell::Signature => W::CellSignatureName,
    })
}

/// A stage's name, by the trial whose pass it is.
pub(crate) fn stage_name<'a>(pack: &'a ContentPack, trial: &'a str) -> &'a str {
    pack.stage_of(trial)
        .map_or(trial, |(_, s)| crate::journey_map::stage_name(s))
}

/// A question's line with the ability in its cell (`{ability}`): `field` of its row, or his
/// own sentence for that ability (`questsay`) where he has one and asks.
fn line(pack: &ContentPack, q: &QuestDef, id: u16, field: &str) -> String {
    let (key, name) = ability(pack, id);
    let own = (field == "ask")
        .then(|| find("questsay", key, "ask"))
        .flatten();
    let text = own
        .or_else(|| find("quest", &q.key, field))
        .unwrap_or_default();
    fill(text, &[("ability", name.as_str().into())])
}

/// What brother Toma says at `E`, by turns (START.md 5, "What brother Toma says").
#[derive(Clone, Debug, Default)]
pub(crate) struct Toma {
    /// Where in the table the next `E` begins.
    next: usize,
    /// The questions whose cell he has said is empty.
    empty: Vec<String>,
}

impl Toma {
    /// His next line for this character, and the key of the question it asks (none: he asks
    /// nothing with it). The first question after the last he said, in the table's order,
    /// that is open, not answered and not empty; an empty cell said once on the way; with
    /// nothing open, the stage he waits for; with all answered, the letters.
    pub(crate) fn speak(
        &mut self,
        pack: &ContentPack,
        sheet: &Sheet,
        passed: &[String],
        giver: &str,
    ) -> (String, Option<String>) {
        let his: Vec<&QuestDef> = pack.quests.iter().filter(|q| q.giver == giver).collect();
        for round in 0..2 {
            for k in 0..his.len() {
                let i = (self.next + k) % his.len();
                let q = his[i];
                let said = match stands(pack, sheet, passed, q) {
                    Stands::Open(a) => (line(pack, q, a, "ask"), Some(q.key.clone())),
                    Stands::Empty if !self.empty.contains(&q.key) => {
                        self.empty.push(q.key.clone());
                        let cell = cell_name(q.cell);
                        (say(W::QuestionsEmpty, &[("cell", cell.into())]), None)
                    }
                    _ => continue,
                };
                self.next = i + 1;
                return said;
            }
            let later = his
                .iter()
                .find_map(|q| match stands(pack, sheet, passed, q) {
                    Stands::Later(after) => Some(after),
                    _ => None,
                });
            if let Some(after) = later {
                let stage = stage_name(pack, after);
                return (say(W::QuestionsLater, &[("stage", stage.into())]), None);
            }
            if round == 0 && his.iter().any(|q| !passed.contains(&q.key)) {
                // Only empty cells are left, each said once: round again.
                self.empty.clear();
            }
        }
        (w(W::QuestionsAll).to_string(), None)
    }
}

/// Whether `giver` gives questions.
pub(crate) fn gives(pack: &ContentPack, giver: &str) -> bool {
    pack.quests.iter().any(|q| q.giver == giver)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::build::Build;
    use gm_core::matrix::Aspects;

    fn pack() -> ContentPack {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let rate = gm_core::tick::TickRate::COMBAT;
        gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content")
    }

    /// The suggested build of `body`, wearing the starter's `hands` (right, left), with the
    /// ladder's cells as `locked` leaves them.
    fn sheet(pack: &ContentPack, body: &str, hands: [&str; 2], locked: u8) -> Sheet {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let looks = gm_content::looks::Looks::load_dir(std::path::Path::new(dir)).expect("looks");
        let i = pack
            .bodies
            .iter()
            .position(|b| b.key == body)
            .expect("the body");
        let b = &pack.bodies[i];
        let aspects = b.element.map_or(Aspects::NONE, Aspects::one);
        let build = Build::of_body(pack, i as u16, b.mode, b.suggested, aspects, Vec::new());
        let build = build.expect("a build");
        let templates: Vec<String> = hands.iter().map(|h| h.to_string()).collect();
        let mut worn = gm_content::worn::worn_of(&looks, pack, &build, &templates);
        worn.locked = locked;
        Sheet::wearing(build, worn, pack, 1)
    }

    fn passed(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|k| k.to_string()).collect()
    }

    /// He asks the open questions in the table's order, one an `E`, and round again; his own
    /// sentence for the soldier's overhead blow, the plain one with the name elsewhere.
    #[test]
    fn he_asks_the_open_ones_by_turns() {
        let pack = pack();
        let soldier = sheet(&pack, "soldier", ["sword", "shield"], 0b110);
        let mut toma = Toma::default();
        let none = passed(&[]);
        let asked: Vec<Option<String>> = (0..4)
            .map(|_| toma.speak(&pack, &soldier, &none, "toma").1)
            .collect();
        let keys = ["toma_attack", "toma_guard", "toma_body", "toma_attack"];
        assert_eq!(asked, keys.map(|k| Some(k.to_string())));
        let mut toma = Toma::default();
        let (said, _) = toma.speak(&pack, &soldier, &none, "toma");
        assert!(
            said.starts_with("What is ") && !said.contains('{'),
            "{said}"
        );
        toma.speak(&pack, &soldier, &none, "toma");
        let (said, _) = toma.speak(&pack, &soldier, &none, "toma");
        assert!(said.ends_with("one blow, and meant. Show the master that you mean it."));
    }
}
