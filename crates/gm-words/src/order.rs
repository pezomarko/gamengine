//! What a player is told of the journey's order (START.md 5, "In order"): the sentences the
//! zone and the client both say, each from one place, so that the wall a player meets and
//! the server's own word for it read the same.

use crate::{W, find, say, w};

/// A place inside a sentence (`the Hall`): the table's `the` of a room or a stage, by its
/// key; the stage's name for one that is no place.
pub fn the(key: &str) -> &str {
    find("place", key, "the")
        .or_else(|| find("stage", key, "name"))
        .unwrap_or(key)
}

/// The same at a sentence's start (`The Hall`).
fn begins(key: &str) -> String {
    let mut letters = the(key).chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

/// At the edge of `room`: `stage` is what opens it.
pub fn shut(room: &str, stage: &str) -> String {
    let args = [("place", begins(room)), ("stage", the(stage).to_string())];
    let args = args.each_ref().map(|(k, v)| (*k, v.as_str().into()));
    say(W::SaidRoomShutText, &args)
}

/// A fight was won before its turn: `stage` comes first.
pub fn out_of_turn(stage: &str) -> String {
    let stage = begins(stage);
    say(W::SaidOutOfTurnText, &[("stage", stage.as_str().into())])
}

/// The altar, to one who comes before the journey is walked (3.2): `stage` is the first that
/// is missing, by its key. The hub refuses a bind with it, and the client says it in place of
/// a card. (The stage by its own name: the place of the first is the training dummies, and
/// nobody finishes those.)
pub fn rite_waits(stage: &str) -> String {
    if stage == "warden" {
        return w(W::SaidRiteWardenStandsText).to_string();
    }
    let name = crate::in_sentence(find("stage", stage, "name").unwrap_or(stage));
    say(W::SaidRiteNotReadyText, &[("stage", name.as_str().into())])
}

/// Why this raid can no longer give a stage (START.md 5, "Doors"): its room is down, the
/// stage is not his, and nothing stands up while raiders are inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone {
    /// He was in the dungeon when it fell: the squad won it before he was in the fight, or
    /// did the work while he stood by.
    WithoutHim,
    /// It was down when he came in: a guest in a dungeon half done.
    BeforeHeCame,
}

fn stage_name(stage: &str) -> &str {
    find("stage", stage, "name").unwrap_or(stage)
}

/// The tracker's task at a stage this raid can no longer give, by the stage's key, in place
/// of what the stage asks (`Kill the Warden.`).
pub fn stage_gone(stage: &str, gone: Gone) -> String {
    let words = match gone {
        Gone::WithoutHim => W::SaidStageGoneText,
        Gone::BeforeHeCame => W::SaidStageGoneBeforeText,
    };
    say(words, &[("stage", stage_name(stage).into())])
}

/// What to do about it: when the dungeon is new. The tracker's note under that task.
pub fn new_when() -> &'static str {
    w(W::SaidDungeonNewWhenText)
}

/// The altar, to one whose next stage this raid can no longer give: in place of
/// [`rite_waits`], which would send him to a fight that is not there.
pub fn rite_gone(stage: &str, gone: Gone) -> String {
    let words = match gone {
        Gone::WithoutHim => W::SaidRiteStageGoneText,
        Gone::BeforeHeCame => W::SaidRiteStageGoneBeforeText,
    };
    say(words, &[("stage", stage_name(stage).into())])
}

/// A room's creatures are on their way back: for whoever is told (`who` empty), or for
/// somebody else. `bare`: they would have carried something, and do not.
pub fn returns(room: &str, who: &str, bare: bool) -> String {
    let said = if who.is_empty() {
        let room = begins(room);
        say(W::SaidRoomEmptyText, &[("place", room.as_str().into())])
    } else {
        let args = [("place", the(room).into()), ("who", who.into())];
        say(W::SaidRoomReturnsForText, &args)
    };
    if bare {
        format!("{said} {}", w(W::SaidRoomBareText))
    } else {
        said
    }
}

/// The fight that begins is with enemies that came back early: they drop nothing.
pub fn bare_fight(room: &str) -> String {
    say(W::SaidRoomBareFightText, &[("place", the(room).into())])
}

/// A stage's fight is thrown away and its creatures are whole again; `squad`: the one who is
/// told has one, and it is up again too. `None` for a stage where nobody says so (the Yard's
/// bouts end and begin all day).
pub fn again(stage: &str, squad: bool) -> Option<String> {
    let said = find("stage", stage, "again")?;
    Some(if squad {
        format!("{said} {}", w(W::SaidFightAgainSquadText))
    } else {
        said.to_string()
    })
}

/// The same for one whose party went out of a fight that others carry on.
pub fn undone(room: &str) -> String {
    say(W::SaidFightUndoneText, &[("place", the(room).into())])
}

/// The tracker's word under a stage's task, right after its fight was thrown away.
pub fn from_nothing() -> &'static str {
    w(W::SaidFightFromNothingText)
}

/// The tracker's countdown under a stage's task: its enemies are back in `ms`.
pub fn back_in(ms: u32) -> String {
    // (Whole seconds, and the last one is a second, not nothing.)
    let secs = crate::num::secs(ms.div_ceil(1000).max(1) * 1000);
    say(W::SaidRoomBackInText, &[("secs", secs.as_str().into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_is_said_in_plain_sentences() {
        assert_eq!(
            shut("hall", "gate"),
            "The Hall is shut to you until the Gate is yours."
        );
        assert_eq!(
            shut("altar_room", "warden"),
            "The Altar Room is shut to you until the Warden's Chamber is yours."
        );
        assert_eq!(
            out_of_turn("yard"),
            "The Yard comes first and is fought once a raid. Leave together: an empty Dungeon is \
             made new."
        );
        assert_eq!(
            [rite_waits("hall"), rite_waits("arrival")],
            [
                "The Rite is the end of the journey. Finish the Hall first.",
                "The Rite is the end of the journey. Finish Arrival first."
            ]
        );
        assert_eq!(
            rite_waits("warden"),
            "The Warden still lives. The Rite is for those who killed it."
        );
        // A stage its raid can no longer give: what is true, and what to do.
        assert_eq!(
            stage_gone("warden", Gone::WithoutHim),
            "The Warden fell without your part. This raid cannot give you this stage."
        );
        assert_eq!(
            stage_gone("antechamber", Gone::BeforeHeCame),
            "The Antechamber fell before you came. This raid cannot give you this stage."
        );
        assert_eq!(
            new_when(),
            "The Dungeon is new when everybody has left it, or when its clock runs out after the \
             Warden."
        );
        assert_eq!(
            [
                rite_gone("warden", Gone::WithoutHim),
                rite_gone("hall", Gone::BeforeHeCame)
            ],
            [
                "The Warden fell without your part. The Rite waits for you in a new Dungeon.",
                "The Hall fell before you came. The Rite waits for you in a new Dungeon."
            ]
        );
        assert_eq!(
            returns("hall", "", false),
            "The Hall is empty. Its enemies come back for you."
        );
        assert_eq!(
            returns("warden", "Ana", true),
            "The enemies of the Warden's Chamber come back for Ana. They carry nothing this time."
        );
        assert_eq!(
            bare_fight("warden"),
            "The enemies of the Warden's Chamber came back early. They carry nothing this time."
        );
        assert_eq!(
            again("warden", true).unwrap(),
            "The Warden is back in the chamber and whole again. Your squad is on its feet."
        );
        assert_eq!(
            again("hall", false).unwrap(),
            "The cutthroats are back in the Hall and whole again."
        );
        assert_eq!(again("yard", false), None);
        assert_eq!(
            undone("hall"),
            "Your side is out of the fight. What you did in the Hall is undone, and others fight on there."
        );
        assert_eq!(
            [back_in(4_200), back_in(1)],
            [
                "Its enemies are back in 5 s.",
                "Its enemies are back in 1 s."
            ]
        );
    }
}
