//! The quests as the client shows them (START.md 5, "Toma's questions, the contract", "Any
//! giver's quests"; TB-221, TB-306): what a giver says at `E`, the mark over him, the line
//! under the objective, the journey's pages of them and the line at an answer. Where a quest
//! stands is worked out here from the pack's table, the journey the zone sent and the client's
//! own sheet, by its kind of deed ([`stands`], an arm a kind): a cell's empty by
//! `Sheet::cell_abilities`, the rule the zone judges a deed by. Whether a quest was heard is
//! this client's alone: a mark among the settings' lessons of the character (`heard`), on
//! this device.

use gm_core::build::{ContentPack, Sheet};
use gm_core::trial::{Cell, Deed, QuestDef, TAKEN};
use gm_words::{W, fill, find, say, w};

/// Where a question stands for a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands<'a> {
    Answered,
    /// Not asked before this trial's pass (a stage's).
    Later(&'a str),
    /// Asked, and nothing sits in the cell in these hands.
    Empty,
    /// Asked: the ability in the cell (its id); of a quest of parts, how many are in.
    Open(u16),
    /// Every part in: its giver waits to be spoken to.
    Return,
}

pub(crate) fn stands<'a>(
    pack: &ContentPack,
    sheet: &Sheet,
    passed: &[String],
    q: &'a QuestDef,
) -> Stands<'a> {
    let has = |k: &str| passed.iter().any(|p| p == k);
    let cell = match &q.deed {
        Deed::Cell { cell, .. } => *cell,
        // A quest of parts: how many of its parts the journey holds (TB-307); a thing carried
        // is one part, taken (TB-308). All in, it waits for whom it goes back to.
        _ if has(&q.key) => return Stands::Answered,
        _ if !q.after.is_empty() && !has(&q.after) => return Stands::Later(&q.after),
        Deed::Speak { to } => {
            let done = to.iter().filter(|r| q.part_done(r, passed)).count();
            return match done == to.len() {
                true => Stands::Return,
                false => Stands::Open(done as u16),
            };
        }
        Deed::Carry { .. } | Deed::Take { .. } => {
            return match q.part_done(TAKEN, passed) {
                true => Stands::Return,
                false => Stands::Open(0),
            };
        }
    };
    if has(&q.key) {
        Stands::Answered
    } else if !q.after.is_empty() && !has(&q.after) {
        // Later where the cell will hold something once its stage opens it; empty where these
        // hands will find it empty then too (a gun's weapon skill). The Signature is the
        // Rite's: whether these hands will take a form the sheet cannot tell, so it waits.
        let opens = cell == Cell::Signature || sheet.cell_opens(pack, cell);
        if opens {
            Stands::Later(&q.after)
        } else {
            Stands::Empty
        }
    } else {
        match sheet.cell_abilities(pack, cell).first() {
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

/// A quest's line, `field` of its row: a cell's with the ability in it (`{ability}`, of the
/// id `n`), or brother Toma's own sentence for that ability (`questsay`) where he has one and
/// asks; a quest of parts' with its count (`{done}` of `{max}`, `n` of them in).
fn line(pack: &ContentPack, q: &QuestDef, n: u16, field: &str) -> String {
    let (key, name) = match q.cell() {
        Some(_) => ability(pack, n),
        None => ("", String::new()),
    };
    let own = (field == "ask")
        .then(|| find("questsay", key, "ask"))
        .flatten();
    let text = own
        .or_else(|| find("quest", &q.key, field))
        .unwrap_or_default();
    let all = match &q.deed {
        Deed::Speak { to } => to.len() as i64,
        _ => 0,
    };
    let args = [
        ("ability", name.as_str().into()),
        ("done", (n as i64).into()),
        ("max", all.into()),
    ];
    fill(text, &args)
}

/// What a giver of quests says at `E`, by turns (START.md 5, "What brother Toma says"): one a
/// giver, so that each keeps his own turn ([`talk`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Talk {
    /// Where in his quests the next `E` begins.
    next: usize,
    /// The quests whose cell he has said is empty.
    empty: Vec<String>,
}

/// The talk of `giver` among `talks` (a giver's role and his talk), begun where he has none.
pub(crate) fn talk<'a>(talks: &'a mut Vec<(String, Talk)>, giver: &str) -> &'a mut Talk {
    let i = match talks.iter().position(|(g, _)| g == giver) {
        Some(i) => i,
        None => {
            talks.push((giver.to_string(), Talk::default()));
            talks.len() - 1
        }
    };
    &mut talks[i].1
}

impl Talk {
    /// His next line for this character, and the key of the quest it asks (none: he asks
    /// nothing with it). The first of his quests after the last he said, in the table's order,
    /// that is open, not answered and not empty; an empty cell said once on the way; with
    /// nothing open, his `hello` where he has one (he goes on sending newcomers on), else the
    /// stage he waits for; a quest whose parts are all in is answered by this `E` at whom it
    /// waits for (the giver, or a carried thing's receiver, TB-308) and he says its `thanks`;
    /// with all of his answered, his own line for it (`person.<role>.done`: brother Toma's is
    /// the letters'); one with nothing to do with a quest now says his `hello`.
    pub(crate) fn speak(
        &mut self,
        pack: &ContentPack,
        sheet: &Sheet,
        passed: &[String],
        giver: &str,
    ) -> (String, Option<String>) {
        let his: Vec<&QuestDef> = (pack.quests.iter())
            .filter(|q| q.giver == giver || q.back_to() == giver)
            .collect();
        let gives = |q: &QuestDef| q.giver == giver;
        for round in 0..2 {
            for k in 0..his.len() {
                let i = (self.next + k) % his.len();
                let q = his[i];
                let said = match stands(pack, sheet, passed, q) {
                    Stands::Open(a) if gives(q) => (line(pack, q, a, "ask"), Some(q.key.clone())),
                    Stands::Return if q.back_to() == giver => {
                        (line(pack, q, 0, "thanks"), Some(q.key.clone()))
                    }
                    Stands::Empty if !self.empty.contains(&q.key) => {
                        self.empty.push(q.key.clone());
                        let cell = q.cell().map_or("", cell_name);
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
                if let Some(hello) = find("person", giver, "hello") {
                    return (hello.to_string(), None);
                }
                let stage = stage_name(pack, after);
                return (say(W::QuestionsLater, &[("stage", stage.into())]), None);
            }
            if round == 0 && his.iter().any(|q| !passed.contains(&q.key)) {
                // Only empty cells are left, each said once: round again.
                self.empty.clear();
            }
        }
        // (Every quest he gives answered: his line for it; else nothing of his is his to say.)
        let mut mine = his.iter().filter(|q| q.giver == giver).peekable();
        let all = mine.peek().is_some() && mine.all(|q| passed.contains(&q.key));
        let field = if all { "done" } else { "hello" };
        (
            find("person", giver, field).unwrap_or_default().to_string(),
            None,
        )
    }
}

/// The client's own lesson of a cell (`teach.rs`, its id in the teaching lane).
pub(crate) fn lesson_of(cell: Cell) -> &'static str {
    match cell {
        Cell::Attack => "attack",
        Cell::Second => "second",
        Cell::Guard => "guard",
        Cell::Skill => "body_skill",
        Cell::Spell => "weapon_skill",
        Cell::Signature => "signature",
    }
}

/// What the question `key` asks one to do, while it is open in these hands (START.md 5, "What
/// a player sees"): the objective's paper says it set apart, and the journey's page. While
/// the client's own lesson of that cell stands (`teaching`), it waits: the two would say one
/// thing twice.
pub(crate) fn todo(
    pack: &ContentPack,
    sheet: &Sheet,
    passed: &[String],
    key: &str,
    teaching: Option<&str>,
) -> Option<String> {
    let q = pack.quests.iter().find(|q| q.key == key)?;
    if q.cell().is_some_and(|c| teaching == Some(lesson_of(c))) {
        return None;
    }
    match stands(pack, sheet, passed, q) {
        Stands::Open(a) => Some(line(pack, q, a, "do")),
        Stands::Return => Some(line(pack, q, 0, "back")),
        _ => None,
    }
}

/// Who asks the quest `key`, as the block under the objective heads it ("Brother Toma asks").
pub(crate) fn asker(pack: &ContentPack, key: &str) -> String {
    let giver = pack
        .quests
        .iter()
        .find(|q| q.key == key)
        .map(|q| q.giver.as_str());
    let name = find("person", giver.unwrap_or_default(), "name").unwrap_or_default();
    say(W::QuestionsAsks, &[("who", name.into())])
}

/// The quest the block under the objective shows (START.md 5, "The block under the objective"):
/// of the quests heard on this client, still open, the one heard or advanced last. `lately` is
/// this connection's, in that order (`now_on`); before them, those heard earlier, by the
/// settings' `marks` of the character (the order they were learned in). Never a quest not heard.
pub(crate) fn shown<'a>(
    pack: &ContentPack,
    sheet: &Sheet,
    passed: &[String],
    lately: &'a [String],
    marks: &'a [String],
) -> Option<&'a str> {
    let heard = marks.iter().rev().filter_map(|m| m.strip_prefix("heard."));
    let mut keys = lately.iter().rev().map(String::as_str).chain(heard);
    keys.find(|k| todo(pack, sheet, passed, k, None).is_some())
}

/// `key` heard or advanced now: the last of `lately`.
pub(crate) fn now_on(lately: &mut Vec<String>, key: String) {
    lately.retain(|k| *k != key);
    lately.push(key);
}

/// Whether `giver` has a quest this character has not heard (`heard`): open, not answered
/// and not empty (START.md 5, "A mark over brother Toma"); or one whose parts are all in, heard
/// or not, that waits for him to be spoken to (TB-307): its giver, or the receiver of the thing
/// carried (TB-308).
pub(crate) fn waits(
    pack: &ContentPack,
    sheet: &Sheet,
    passed: &[String],
    giver: &str,
    heard: impl Fn(&str) -> bool,
) -> bool {
    pack.quests
        .iter()
        .any(|q| match stands(pack, sheet, passed, q) {
            Stands::Open(_) => q.giver == giver && !heard(&q.key),
            Stands::Return => q.back_to() == giver,
            _ => false,
        })
}

/// The lines at the answers a journey brings (START.md 5, "At an answer"): one a question
/// newly on the books, by its key, with the letter it lights, or its own line at the answer
/// where it lights none (`done`, TB-307); and one a thing newly taken whose row has a line for
/// it (`taken`: a thing taken at a place, TB-309, where nobody speaks).
pub(crate) fn lit(pack: &ContentPack, before: &[String], now: &[String]) -> Vec<(String, String)> {
    let new = now.iter().filter(|k| !before.contains(k));
    new.filter_map(|k| {
        let q = (pack.quests.iter()).find(|q| q.key == *k || q.part_key(TAKEN) == *k)?;
        let said = match find("quest", &q.key, "letter") {
            _ if q.key != *k => find("quest", &q.key, "taken")?.to_string(),
            Some(name) => say(W::QuestionsLit, &[("name", name.into())]),
            None => find("quest", k, "done")?.to_string(),
        };
        Some((k.clone(), said))
    })
    .collect()
}

/// Where the thing of the quest `q` is to be taken (TB-309): its place's key (the map's
/// `gm_goal` of it) while the quest is open and the thing not taken.
pub(crate) fn to_take<'a>(
    pack: &ContentPack,
    sheet: &Sheet,
    passed: &[String],
    q: &'a QuestDef,
) -> Option<&'a str> {
    match &q.deed {
        Deed::Take { place } if stands(pack, sheet, passed, q) == Stands::Open(0) => Some(place),
        _ => None,
    }
}

/// The quest a journey advanced (TB-308): one heard on this client (`heard`) a part of which is
/// newly among `now` (a key `<quest>_<part>` that is no quest's own), so that the block under
/// the objective follows it. Not by a part the `E` that heard a quest wrote (at the person of
/// the role `spoke`: his greeting, or a thing carried taken from him): the hearing wins.
pub(crate) fn advanced(
    pack: &ContentPack,
    (before, now): (&[String], &[String]),
    heard: impl Fn(&str) -> bool,
    spoke: Option<&str>,
) -> Option<String> {
    let quest = |k: &str| pack.quests.iter().any(|q| q.key == k);
    let part_of = |k: &str| {
        let of = |q: &&QuestDef| {
            k.strip_prefix(q.key.as_str())
                .is_some_and(|r| r.starts_with('_'))
        };
        pack.quests.iter().find(of)
    };
    let carried = |q: &QuestDef| matches!(q.deed, Deed::Carry { .. });
    let of_talk = |q: &QuestDef, k: &str| {
        spoke.is_some_and(|r| k == q.part_key(r) || (carried(q) && q.giver == r))
    };
    let new = now.iter().filter(|k| !before.contains(k) && !quest(k));
    new.rev().find_map(|k| {
        let q = part_of(k)?;
        (heard(&q.key) && !of_talk(q, k)).then(|| q.key.clone())
    })
}

/// Whether `giver` gives quests, or waits to be handed a thing one carries (TB-308).
pub(crate) fn gives(pack: &ContentPack, giver: &str) -> bool {
    pack.quests
        .iter()
        .any(|q| q.giver == giver || q.back_to() == giver)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::build::{Build, locked};
    use gm_core::matrix::Aspects;
    use gm_core::vocab::Mode;

    fn pack() -> ContentPack {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let rate = gm_core::tick::TickRate::COMBAT;
        gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content")
    }

    /// The suggested build of `body` in `mode`, wearing `hands` (right, left), with the
    /// ladder's cells as `locked` leaves them.
    fn sheet(pack: &ContentPack, body: &str, mode: Mode, hands: [&str; 2], locked: u8) -> Sheet {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let looks = gm_content::looks::Looks::load_dir(std::path::Path::new(dir)).expect("looks");
        let i = pack
            .bodies
            .iter()
            .position(|b| b.key == body)
            .expect("the body");
        let b = &pack.bodies[i];
        let aspects = b.element.map_or(Aspects::NONE, Aspects::one);
        let build = Build::of_body(pack, i as u16, mode, b.suggested, aspects, Vec::new());
        let build = build.expect("a build");
        let templates: Vec<String> = hands.iter().map(|h| h.to_string()).collect();
        let mut worn = gm_content::worn::worn_of(&looks, pack, &build, &templates);
        worn.locked = locked;
        Sheet::wearing(build, worn, pack, 1)
    }

    fn soldier(pack: &ContentPack, locked: u8) -> Sheet {
        sheet(pack, "soldier", Mode::Action, ["sword", "shield"], locked)
    }

    fn passed(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|k| k.to_string()).collect()
    }

    const NEW: u8 = locked::SECOND | locked::SPELL;

    /// He asks the open questions in the table's order, one an `E`, and round again; his own
    /// sentence for the soldier's overhead blow, the plain one with the name elsewhere.
    #[test]
    fn he_asks_the_open_ones_by_turns() {
        let pack = pack();
        let soldier = soldier(&pack, NEW);
        let mut toma = Talk::default();
        let none = passed(&[]);
        let asked: Vec<Option<String>> = (0..4)
            .map(|_| toma.speak(&pack, &soldier, &none, "toma").1)
            .collect();
        let keys = ["toma_attack", "toma_guard", "toma_body", "toma_attack"];
        assert_eq!(asked, keys.map(|k| Some(k.to_string())));
        let mut toma = Talk::default();
        let (said, _) = toma.speak(&pack, &soldier, &none, "toma");
        assert!(
            said.starts_with("What is ") && !said.contains('{'),
            "{said}"
        );
        toma.speak(&pack, &soldier, &none, "toma");
        let (said, _) = toma.speak(&pack, &soldier, &none, "toma");
        assert!(said.ends_with("one blow, and meant. Show the master that you mean it."));
    }

    /// An empty cell is said once and he goes on (a First Person body holds no guard); with
    /// nothing open he names the stage he waits for; with all six answered, the letters.
    #[test]
    fn an_empty_cell_once_then_the_stage_then_the_letters() {
        let pack = pack();
        let gun = sheet(&pack, "veteran", Mode::Fps, ["musket", ""], NEW);
        assert_eq!(stands(&pack, &gun, &[], &pack.quests[1]), Stands::Empty);
        let mut toma = Talk::default();
        let first = passed(&["toma_attack", "toma_body"]);
        let (said, asked) = toma.speak(&pack, &gun, &first, "toma");
        assert_eq!(asked, None);
        assert!(said.starts_with("Guard: nothing sits there"), "{said}");
        // A gun brings no weapon skill: that cell is empty too, not later (F4).
        let (said, _) = toma.speak(&pack, &gun, &first, "toma");
        assert!(
            said.starts_with("Weapon skill: nothing sits there"),
            "{said}"
        );
        let (said, _) = toma.speak(&pack, &gun, &first, "toma");
        assert_eq!(said, "No more for now. I ask again after The Yard.");
        // Before the Gate a gun's weapon skill is empty, not later: the Gate opens nothing in
        // those hands (F4); a sword's is later, and every Signature before the Rite is.
        let weapon = &pack.quests[4];
        assert_eq!(stands(&pack, &gun, &first, weapon), Stands::Empty);
        let sword = soldier(&pack, NEW);
        assert_eq!(stands(&pack, &sword, &first, weapon), Stands::Later("gate"));
        let signature = &pack.quests[5];
        assert_eq!(
            stands(&pack, &gun, &first, signature),
            Stands::Later("rite")
        );
        let all: Vec<String> = pack.quests.iter().map(|q| q.key.clone()).collect();
        let (said, asked) = toma.speak(&pack, &soldier(&pack, 0), &all, "toma");
        let letters = find("person", "toma", "done").expect("his line when all are answered");
        assert_eq!((said.as_str(), asked), (letters, None));
    }

    /// The mark waits for a question not heard; the line under the objective is the heard
    /// one's while it is open; a journey that brings an answer lights its letter, once.
    #[test]
    fn the_mark_the_line_and_the_letter() {
        let pack = pack();
        let new = soldier(&pack, NEW);
        let none = passed(&[]);
        assert!(waits(&pack, &new, &none, "toma", |_| false));
        let heard3 = |k: &str| ["toma_attack", "toma_guard", "toma_body"].contains(&k);
        assert!(
            !waits(&pack, &new, &none, "toma", heard3),
            "the second is not asked yet"
        );
        assert!(!waits(&pack, &new, &none, "porter", |_| false));
        let yard = passed(&["arrival", "yard"]);
        let opened = soldier(&pack, locked::SPELL);
        assert!(
            waits(&pack, &opened, &yard, "toma", heard3),
            "the Yard opened the second"
        );
        assert_eq!(todo(&pack, &new, &none, "toma_second", None), None);
        let line = todo(&pack, &opened, &yard, "toma_second", None).expect("open");
        assert!(
            line.starts_with("Use Shield Bash, your second move."),
            "{line}"
        );
        // While the client's own lesson of the Second move stands, the line waits (F2); the
        // lesson of another cell does not hold it back.
        assert_eq!(
            todo(&pack, &opened, &yard, "toma_second", Some("second")),
            None
        );
        let other = todo(&pack, &opened, &yard, "toma_second", Some("guard"));
        assert_eq!(other.as_deref(), Some(line.as_str()));
        let answered = passed(&["arrival", "yard", "toma_second"]);
        assert_eq!(todo(&pack, &opened, &answered, "toma_second", None), None);
        let lines = lit(
            &pack,
            &passed(&["arrival"]),
            &passed(&["arrival", "toma_attack", "yard"]),
        );
        let az = (
            "toma_attack".to_string(),
            "Az is lit in the cloister.".to_string(),
        );
        assert_eq!(lines, [az]);
        assert!(lit(&pack, &answered, &answered).is_empty());
    }

    /// TB-306: a second giver (the prior, of a pack that has him ask of the Attack with no
    /// letter) keeps his own turn and his own mark; brother Toma's turn is not moved by him;
    /// the block under the objective names who asks; with all his answered the prior says
    /// his own line and never the letters.
    #[test]
    fn two_givers_keep_their_own_turns() {
        let mut pack = pack();
        let prior = QuestDef {
            key: "prior_attack".into(),
            giver: "prior".into(),
            deed: Deed::Cell {
                cell: Cell::Attack,
                against: "yard".into(),
            },
            after: String::new(),
            map: "town".into(),
            letter: None,
        };
        pack.trials.push(prior.act());
        pack.quests.push(prior);
        let soldier = soldier(&pack, NEW);
        let none = passed(&[]);
        let mut talks = Vec::new();
        let mut asks = |giver: &str| {
            talk(&mut talks, giver)
                .speak(&pack, &soldier, &none, giver)
                .1
        };
        assert_eq!(asks("toma").as_deref(), Some("toma_attack"));
        assert_eq!(asks("prior").as_deref(), Some("prior_attack"));
        assert_eq!(
            asks("toma").as_deref(),
            Some("toma_guard"),
            "his turn is his own"
        );
        assert_eq!(
            asks("prior").as_deref(),
            Some("prior_attack"),
            "and round again"
        );
        assert!(waits(&pack, &soldier, &none, "prior", |_| false));
        assert!(!waits(&pack, &soldier, &none, "prior", |k| k == "prior_attack"));
        assert!(waits(&pack, &soldier, &none, "toma", |k| k == "prior_attack"));
        assert_eq!(asker(&pack, "toma_attack"), "Brother Toma asks");
        assert_eq!(asker(&pack, "prior_attack"), "Prior Dobrovit asks");
        let answered = passed(&["prior_attack"]);
        let (said, asked) = Talk::default().speak(&pack, &soldier, &answered, "prior");
        assert_eq!(asked, None);
        assert_ne!(said, find("person", "toma", "done").unwrap_or_default());
        // A letterless quest lights nothing at its answer.
        assert!(lit(&pack, &none, &answered).is_empty());
    }

    /// TB-307: a quest of parts (the prior's, to greet the porter and Sveti Ćiril, after the
    /// Yard). Before it opens the prior greets as he always has; open, it counts the parts the
    /// journey holds, whether or not he was heard; all in, it waits for him (his mark again,
    /// heard or not) and `E` at him is its answer; the line under the objective follows it.
    #[test]
    fn a_quest_of_parts_counts_and_sends_back_to_its_giver() {
        let mut pack = pack();
        let greet = QuestDef {
            key: "greet".into(),
            giver: "prior".into(),
            deed: Deed::Speak {
                to: vec!["porter".into(), "ciril".into()],
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        // (The prior's own count of the brethren set aside: this quest is his one.)
        pack.quests.retain(|q| q.giver != "prior");
        pack.trials.extend(greet.acts());
        pack.quests.push(greet);
        let q = pack.quests.last().expect("the quest").clone();
        let soldier = soldier(&pack, locked::SPELL);
        let at = |keys: &[&str]| stands(&pack, &soldier, &passed(keys), &q);
        assert_eq!(at(&["arrival"]), Stands::Later("yard"));
        let hello = find("person", "prior", "hello").expect("his greeting");
        let mut talks = Vec::new();
        let (said, asked) = talk(&mut talks, "prior").speak(&pack, &soldier, &passed(&[]), "prior");
        assert_eq!(
            (said.as_str(), asked),
            (hello, None),
            "he greets while nothing is open"
        );
        let yard = ["arrival", "yard"];
        assert_eq!(at(&yard), Stands::Open(0));
        let one = ["arrival", "yard", "greet_ciril"];
        assert_eq!(at(&one), Stands::Open(1), "counted before he was heard");
        let (_, asked) = talk(&mut talks, "prior").speak(&pack, &soldier, &passed(&one), "prior");
        assert_eq!(asked.as_deref(), Some("greet"));
        let waits_at = |keys: &[&str], heard: bool| {
            waits(&pack, &soldier, &passed(keys), "prior", |k| {
                heard && k == "greet"
            })
        };
        assert!(waits_at(&one, false) && !waits_at(&one, true));
        let all = ["arrival", "yard", "greet_ciril", "greet_porter"];
        assert_eq!(at(&all), Stands::Return);
        assert!(
            waits_at(&all, true),
            "all in: he waits for the return, heard or not"
        );
        assert!(todo(&pack, &soldier, &passed(&all), "greet", None).is_some());
        let (_, asked) = talk(&mut talks, "prior").speak(&pack, &soldier, &passed(&all), "prior");
        assert_eq!(
            asked.as_deref(),
            Some("greet"),
            "his thanks, the quest heard"
        );
        let done = ["arrival", "yard", "greet_ciril", "greet_porter", "greet"];
        assert_eq!(at(&done), Stands::Answered);
        assert!(!waits_at(&done, false));
        assert_eq!(todo(&pack, &soldier, &passed(&done), "greet", None), None);
        // A part is no answer: it lights nothing and says nothing at a toast.
        assert!(lit(&pack, &passed(&yard), &passed(&one)).is_empty());
    }

    /// TB-308: a thing carried (the prior's, for the porter). Open, the prior is marked and
    /// `E` at him is its `ask` and the taking; taken, the porter is marked, heard or not, and
    /// `E` at him is the hand-over (its `thanks`), while the prior, with nothing more to give,
    /// greets; the porter without the thing greets as he always has; the line under the
    /// objective says where to take it.
    #[test]
    fn a_thing_carried_marks_its_receiver_and_is_handed_over() {
        let mut pack = pack();
        let bring = QuestDef {
            key: "bring".into(),
            giver: "prior".into(),
            deed: Deed::Carry {
                to: "porter".into(),
            },
            after: String::new(),
            map: "town".into(),
            letter: None,
        };
        // (The prior's own count set aside: this quest is his one.)
        pack.quests.retain(|q| q.giver != "prior");
        pack.trials.extend(bring.acts());
        pack.quests.push(bring);
        let q = pack.quests.last().expect("the quest").clone();
        let soldier = soldier(&pack, NEW);
        let (open, taken) = (passed(&[]), passed(&["bring_taken"]));
        let done = passed(&["bring_taken", "bring"]);
        assert_eq!(stands(&pack, &soldier, &open, &q), Stands::Open(0));
        assert_eq!(stands(&pack, &soldier, &taken, &q), Stands::Return);
        let waits_at = |keys: &[String], role: &str| waits(&pack, &soldier, keys, role, |_| false);
        assert!(waits_at(&open, "prior") && !waits_at(&open, "porter"));
        assert!(!waits_at(&taken, "prior") && waits_at(&taken, "porter"));
        assert!(!waits_at(&done, "prior") && !waits_at(&done, "porter"));
        assert!(gives(&pack, "porter"), "the receiver speaks by the table");
        let mut talks = Vec::new();
        let mut says =
            |keys: &[String], role: &str| talk(&mut talks, role).speak(&pack, &soldier, keys, role);
        let hello = |role: &str| {
            find("person", role, "hello")
                .expect("a greeting")
                .to_string()
        };
        assert_eq!(
            says(&open, "porter"),
            (hello("porter"), None),
            "nothing to hand over"
        );
        assert_eq!(
            says(&open, "prior").1.as_deref(),
            Some("bring"),
            "his ask, and the taking"
        );
        assert_eq!(
            says(&taken, "prior"),
            (hello("prior"), None),
            "given: he greets"
        );
        assert_eq!(
            says(&taken, "porter").1.as_deref(),
            Some("bring"),
            "the hand-over"
        );
        assert_eq!(says(&done, "porter"), (hello("porter"), None));
        assert!(todo(&pack, &soldier, &taken, "bring", None).is_some());
        assert_eq!(todo(&pack, &soldier, &done, "bring", None), None);
        // The block follows the quest advanced last: the basket taken, it is this quest's;
        // its answer, or a journey of nothing new, moves nothing.
        let on = |a: &[String], b: &[String]| advanced(&pack, (a, b), |_| true, None);
        assert_eq!(on(&open, &taken).as_deref(), Some("bring"));
        assert_eq!(on(&taken, &done), None);
        assert_eq!(on(&taken, &taken), None);
    }

    /// The block under the objective (the tester's judgement of TB-308): of the quests heard
    /// here and still open, the one heard or advanced last; a hearing wins over what its own
    /// `E` writes; never a quest not heard; never empty while one such is open.
    #[test]
    fn the_block_shows_the_open_heard_quest_heard_or_advanced_last() {
        let pack = pack();
        let soldier = soldier(&pack, NEW);
        let with = |keys: &[&str]| passed(&[&["arrival", "yard"], keys].concat());
        let (mut lately, mut marks) = (Vec::new(), Vec::new());
        let show = |passed: &[String], lately: &[String], marks: &[String]| {
            shown(&pack, &soldier, passed, lately, marks).map(str::to_string)
        };
        // 1. A brother greeted before the prior was heard: not his count.
        let cook = with(&["count_brethren_cook"]);
        let nobody = |_: &str| false;
        assert_eq!(advanced(&pack, (&with(&[]), &cook), nobody, None), None);
        assert_eq!(show(&cook, &lately, &marks), None, "nothing heard");
        marks.push(heard("count_brethren"));
        now_on(&mut lately, "count_brethren".into());
        assert_eq!(
            show(&cook, &lately, &marks).as_deref(),
            Some("count_brethren")
        );
        // 2. One `E` at the gardener hears his basket, greets him for the count and gives the
        // basket: the quest heard wins over what that `E` wrote.
        marks.push(heard("herbs"));
        now_on(&mut lately, "herbs".into());
        let both = with(&[
            "count_brethren_cook",
            "herbs_taken",
            "count_brethren_gardener",
        ]);
        let heard_here = |k: &str| marks.contains(&heard(k));
        let by_gardener = advanced(&pack, (&cook, &both), heard_here, Some("gardener"));
        assert_eq!(by_gardener, None, "the hearing wins");
        assert_eq!(show(&both, &lately, &marks).as_deref(), Some("herbs"));
        // A brother greeted at a later `E` (no hearing) advances the count.
        let more = [&both[..], &passed(&["count_brethren_mason"])].concat();
        let later = advanced(&pack, (&both, &more), heard_here, None);
        assert_eq!(later.as_deref(), Some("count_brethren"));
        // 3. The basket handed over while the count is open: the block falls back to the count,
        // also after a new login (this connection's list empty: the marks' order).
        let handed = [&both[..], &passed(&["herbs"])].concat();
        assert_eq!(
            show(&handed, &lately, &marks).as_deref(),
            Some("count_brethren")
        );
        assert_eq!(
            show(&handed, &[], &marks).as_deref(),
            Some("count_brethren")
        );
        assert_eq!(
            show(&both, &[], &marks).as_deref(),
            Some("herbs"),
            "heard last"
        );
        let all = ["arrival", "yard", "herbs_taken", "herbs", "count_brethren"];
        assert_eq!(show(&passed(&all), &lately, &marks), None, "nothing open");
    }

    /// TB-309: a thing taken at a place. While it is open and not taken its place is where to
    /// take it (the prompt, `E` and the pointer ask `to_take`); taken, it goes back to its
    /// giver, whose mark stands; a thing whose row has no `taken` line (the gardener's basket,
    /// said by him) brings no line of its own when it is taken, and the answer its own.
    #[test]
    fn a_thing_taken_at_a_place_is_to_take_there_then_goes_back_to_its_giver() {
        let mut pack = pack();
        let stone = QuestDef {
            key: "stone".into(),
            giver: "krsevan".into(),
            deed: Deed::Take {
                place: "stones".into(),
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        pack.trials.extend(stone.acts());
        pack.quests.push(stone);
        let q = pack.quests.last().expect("the quest").clone();
        let soldier = soldier(&pack, NEW);
        let early = passed(&["arrival"]);
        let open = passed(&["arrival", "yard"]);
        let taken = passed(&["arrival", "yard", "stone_taken"]);
        let done = passed(&["arrival", "yard", "stone_taken", "stone"]);
        assert_eq!(
            to_take(&pack, &soldier, &early, &q),
            None,
            "before the Yard"
        );
        assert_eq!(to_take(&pack, &soldier, &open, &q), Some("stones"));
        assert_eq!(to_take(&pack, &soldier, &taken, &q), None);
        assert_eq!(to_take(&pack, &soldier, &done, &q), None);
        assert_eq!(stands(&pack, &soldier, &taken, &q), Stands::Return);
        let waits_at = |keys: &[String]| waits(&pack, &soldier, keys, "krsevan", |_| true);
        assert!(!waits_at(&open) && waits_at(&taken) && !waits_at(&done));
        assert!(todo(&pack, &soldier, &taken, "stone", None).is_some());
        let herbs = |keys: &[&str]| passed(&[&["arrival", "yard"], keys].concat());
        let basket = herbs(&["herbs_taken"]);
        assert_eq!(lit(&pack, &herbs(&[]), &basket), Vec::new());
        let done_line = find("quest", "herbs", "done")
            .expect("its line")
            .to_string();
        let answered = herbs(&["herbs_taken", "herbs"]);
        assert_eq!(
            lit(&pack, &basket, &answered),
            [("herbs".into(), done_line)]
        );
        // The shipped stone's row has its `taken`: the line at `E` when the part comes.
        let line = find("quest", "ringed_stone", "taken").expect("its line");
        let quarry = passed(&["arrival", "yard", "ringed_stone_taken"]);
        let said = lit(&pack, &open, &quarry);
        assert_eq!(said, [("ringed_stone_taken".into(), line.to_string())]);
    }
}
