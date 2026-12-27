//! What a player is told at a door or a chest of a map (START.md 5, "Doors"): what `E` does
//! there, why it would do nothing, the raid's key and where it lies. The zone's refusal and
//! the client's dimmed prompt are the same sentence from here.
//!
//! A fixture's own words are its row's, `fixture.<key>.*` by the key the map gives it; one
//! the table does not know has the words of any door or any chest.

use crate::{W, capital, find, say, w};

/// A word of the fixture `key`, else of any chest or any door.
fn of(key: &str, field: &str) -> &'static str {
    let any = if key.starts_with("chest") {
        "chest"
    } else {
        "door"
    };
    find("fixture", key, field)
        .or_else(|| find("fixture", any, field))
        .unwrap_or_default()
}

/// What `E` does at it: `Open the door to the Hall`.
pub fn does(key: &str) -> &'static str {
    of(key, "does")
}

/// The same as the tracker's task: `Open the chest.`
pub fn task(key: &str) -> String {
    format!("{}.", does(key))
}

/// A thing inside a sentence: `the Gate's chest`, `the door to the Hall`.
pub fn the(key: &str) -> &'static str {
    of(key, "the")
}

/// The key of a door, by the door's key: `The Hall's key`.
pub fn key(door: &str) -> &'static str {
    of(door, "key")
}

/// The place behind a door, alone: `The Hall`.
pub fn beyond(door: &str) -> &'static str {
    of(door, "beyond")
}

/// A chest whose guards live.
pub fn guarded() -> &'static str {
    w(W::SaidChestGuardedText)
}

/// A chest, to one with the venom on him who won the room.
pub fn wash() -> &'static str {
    w(W::SaidChestWashText)
}

/// An open chest; `door`: the one its key is for, while that is shut.
pub fn empty(door: Option<&str>) -> String {
    match door {
        Some(door) => say(W::SaidChestEmptyText, &[("name", key(door).into())]),
        None => w(W::SaidChestBareText).to_string(),
    }
}

/// A shut door, and the chest its key lies in; `None`: nobody knows of one.
pub fn locked(chest: Option<&str>) -> String {
    match chest {
        Some(chest) => say(W::SaidDoorLockedText, &[("place", the(chest).into())]),
        None => w(W::SaidDoorShutText).to_string(),
    }
}

/// The tracker, while a door whose key nobody has found lies before one's stage.
pub fn way_locked(door: &str, chest: &str) -> String {
    let door = capital(the(door));
    let args = [("the", door.as_str().into()), ("place", the(chest).into())];
    say(W::SaidWayLockedText, &args)
}

/// `E` while a scene plays in the room.
pub fn busy() -> &'static str {
    w(W::SaidFixtureBusyText)
}

/// The first `E` at a door while `name`, of the same party, is elsewhere in the dungeon.
pub fn wait(name: &str) -> String {
    say(W::SaidDoorWaitText, &[("name", name.into())])
}

/// What a chest held goes out before it was opened, because `name`, whom it owes, is
/// leaving; `chest` is its key.
pub fn shared_early(name: &str, chest: &str) -> String {
    let args = [("name", name.into()), ("place", the(chest).into())];
    say(W::SaidChestSharedEarlyText, &args)
}

/// A later room's fight becomes his while `stage`, by its key, is still before him.
pub fn not_yours(stage: &str) -> String {
    let stage = capital(crate::order::the(stage));
    say(W::SaidRaidNotYoursText, &[("stage", stage.as_str().into())])
}

/// To an arrival in a raid that has won `rooms` (their places' keys) already.
pub fn under_way(rooms: &[&str]) -> String {
    let names: Vec<String> = rooms
        .iter()
        .map(|r| crate::order::the(r).to_string())
        .collect();
    // (`the Gate, the Hall and the Antechamber`: the table's word between the last two.)
    let rooms = match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            crate::joined(&[rest.join(", "), last.clone()], W::ListAnd)
        }
        _ => names.concat(),
    };
    say(W::SaidRaidUnderWayText, &[("place", rooms.as_str().into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dungeon_s_doors_and_chests_are_said_in_plain_sentences() {
        assert_eq!(does("chest_gate"), "Open the chest");
        assert_eq!(task("door_hall"), "Open the door to the Hall.");
        assert_eq!(key("door_warden"), "The Warden's key");
        assert_eq!(beyond("door_altar"), "The Altar");
        assert_eq!(
            empty(Some("door_hall")),
            "It is empty. The Hall's key is the raid's."
        );
        assert_eq!(empty(None), "It is empty.");
        assert_eq!(
            locked(Some("chest_gate")),
            "Locked. Its key lies in the Gate's chest."
        );
        assert_eq!(
            way_locked("door_hall", "chest_gate"),
            "The door to the Hall is locked. Its key lies in the Gate's chest."
        );
    }

    #[test]
    fn a_fixture_of_another_map_has_the_words_of_any() {
        assert_eq!(does("door_cellar"), "Open the door");
        assert_eq!(does("chest_cellar"), "Open the chest");
        assert_eq!(key("door_cellar"), "The key");
        assert_eq!(
            locked(Some("chest_cellar")),
            "Locked. Its key lies in the chest."
        );
    }

    #[test]
    fn the_raids_sentences_name_their_rooms_and_people() {
        assert_eq!(
            not_yours("gate"),
            "This fight will not count for you and pays you nothing: The Gate comes first, in a \
             new Dungeon."
        );
        assert_eq!(
            under_way(&["gate", "hall"]),
            "A raid is under way: the Gate and the Hall already down. The Dungeon is new when \
             everybody has left it."
        );
        assert_eq!(
            under_way(&["gate", "hall", "antechamber", "warden"]),
            "A raid is under way: the Gate, the Hall, the Antechamber and the Warden's Chamber \
             already down. The Dungeon is new when everybody has left it."
        );
        assert_eq!(
            under_way(&["gate"]),
            "A raid is under way: the Gate already down. The Dungeon is new when everybody has \
             left it."
        );
        assert_eq!(
            wait("Ana"),
            "Ana is not at the door. Press again to go on without them."
        );
        assert_eq!(
            shared_early("Ana", "chest_warden"),
            "Ana is gone: what the Warden's chest holds is shared out now."
        );
        assert_eq!(busy(), "Not now.");
    }
}
