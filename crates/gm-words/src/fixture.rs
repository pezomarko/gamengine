//! What a player is told at a door or a chest, and of the raid he is in (START.md 5,
//! "Doors"): the sentences the zone says, each from one place.

use crate::order::the;
use crate::{W, joined, say, w};

/// `E` at a chest whose room's fight is not won.
pub fn guarded() -> &'static str {
    w(W::SaidChestGuardedText)
}

/// `E` at a chest, to one who has won its room's fight and still carries the venom.
pub fn wash() -> &'static str {
    w(W::SaidChestWashText)
}

/// `E` at a chest that is open.
pub fn empty() -> &'static str {
    w(W::SaidChestEmptyText)
}

/// `E` while a scene plays in the room.
pub fn busy() -> &'static str {
    w(W::SaidFixtureBusyText)
}

/// `E` at a door whose key is still in the chest of `room` (the room's key).
pub fn locked(room: &str) -> String {
    say(W::SaidDoorLockedText, &[("place", the(room).into())])
}

/// The first `E` at a door while `name`, of the same party, is elsewhere in the dungeon.
pub fn wait(name: &str) -> String {
    say(W::SaidDoorWaitText, &[("name", name.into())])
}

/// The drop a chest held goes out before it was opened, because `name`, whom it owes, is
/// leaving; `room` is the chest's.
pub fn shared_early(name: &str, room: &str) -> String {
    let args = [("name", name.into()), ("place", the(room).into())];
    say(W::SaidChestSharedEarlyText, &args)
}

/// A later room's fight becomes his while `stage`, by its key, is still before him.
pub fn not_yours(stage: &str) -> String {
    let stage = begins(stage);
    say(W::SaidRaidNotYoursText, &[("stage", stage.as_str().into())])
}

/// To an arrival in a raid that has won `rooms` (their keys) already.
pub fn under_way(rooms: &[&str]) -> String {
    let names: Vec<String> = rooms.iter().map(|r| the(r).to_string()).collect();
    let rooms = joined(&names, W::ListAnd);
    say(W::SaidRaidUnderWayText, &[("rooms", rooms.as_str().into())])
}

/// A place or a stage at a sentence's start (`The Gate`).
fn begins(key: &str) -> String {
    let mut letters = the(key).chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_doors_sentences_name_their_rooms() {
        assert_eq!(
            locked("gate"),
            "Locked. Its key lies in the chest of the Gate."
        );
        assert_eq!(
            not_yours("gate"),
            "This fight will not count for you, and pays you nothing: The Gate comes first."
        );
        assert_eq!(
            under_way(&["gate", "hall"]),
            "A raid is under way: the Gate and the Hall already won. They stand again when the \
             Dungeon is empty."
        );
        assert_eq!(
            wait("Ana"),
            "Ana is not at the door. Press again to go on without them."
        );
        assert!(shared_early("Ana", "warden").contains("the drop of the Warden's Chamber"));
    }
}
