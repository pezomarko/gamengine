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
}
