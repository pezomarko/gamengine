//! What the zone says to a player about the start phase (START.md 6): every sentence of
//! the journey's requests that reaches a screen, in one place, so that the words pass
//! and the lint of machine language have one file to read. Where a message carries
//! facts (`TrialResult` and its `TrialFailure`, `Death` and its `Advice`, `Unlocked`) the
//! client words them and nothing is said here; these are for the messages that carry a
//! sentence (a `RespecResult`, a refusal of `Practice` or `Rite`, a line of the zone).

/// An ask of the journey this build of the zone does not do yet.
pub const NOT_BUILT: &str = "that is not built yet";

// A change of build in the world (MATRIX.md 25): the answers of `RespecResult`. What the
// build itself breaks (points, floors, elements) is said by `gm_core::build::BuildError`.

/// Anything but the character's own body's build (a preset, a whole build).
pub const OWN_BUILD_ONLY: &str = "only your own build changes here: its points, elements and mode";
/// Dead, on the way to another zone, or no character of the hub.
pub const NOT_NOW: &str = "not now";
/// Within the fight lock (ITEMS.md 5), as wearing is.
pub const IN_FIGHT: &str = "not in a fight: wait a moment";
/// Its encounter is engaged, or its squad's (`Director::engaged`): whoever stands back
/// while the others fight is in the fight too.
pub const ENGAGED: &str = "not while the fight goes on: you or your squad are in it";
/// An earlier ask of the kind is unanswered.
pub const BUSY: &str = "one thing at a time: try again in a moment";
/// The hub has not answered a change of build within the zone's patience. Said once; the
/// change is not lost: the build follows when the answer comes, and nothing else is
/// asked for that character until then.
pub const LATE: &str = "no answer yet: your build changes when it comes";
/// The late answer was a refusal: a line of the zone, with the refusal's own words after.
pub const LATE_REFUSED: &str = "your build did not change";
/// The first switch to the first-person style brings its firearm and shot, and the bag
/// has no room for them (`HubError::Full`): nothing was changed.
pub const NO_ROOM: &str = "your inventory is full: make room for two things and change again";
/// After a change of style the weapon hand holds nothing the style uses (nothing was
/// remembered for it and the character carries no weapon of its own for it): a line of
/// the zone after the change, by the style.
pub const HANDS_EMPTY_GUN: &str = "your hands are empty: put on a bow or a gun from your inventory";
pub const HANDS_EMPTY: &str = "your hands are empty: put on a weapon from your inventory";
/// The rite has bound the character (the hub says the same).
pub const BOUND: &str = "your build was bound at the rite and cannot change";
/// Another body than the character's.
pub const BODY_FOR_KEEPS: &str = "a body is for keeps: only its points, elements and mode change";
/// Abilities slotted by hand (MATRIX.md 20).
pub const NOTHING_BOUGHT: &str =
    "nothing is bought: a build is its points, its elements and its mode";

/// A pass the hub could not be given (START.md 5): the fight was won and is not on the
/// books. `name`: the trial's.
pub fn pass_not_recorded(name: &str) -> String {
    format!("{name}: your pass could not be recorded (the hub did not take it). Fight it again.")
}
