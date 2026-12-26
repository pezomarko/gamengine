//! What the zone says of a raid's end (START.md 5, "Doors"): the clock that runs when its
//! last fight is won, the taking home, and the dungeon made new. A place is named by its
//! zone's or its map's key, a stage by its own.

use crate::order::the;
use crate::{W, capital, find, num, say};

/// `The Dungeon`, `the Town` and a time in one sentence of the table.
fn said(key: W, place: &str, home: &str, ms: u32) -> String {
    let (place, time) = (capital(the(place)), num::secs(ms));
    let args = [
        ("place", place.as_str().into()),
        ("home", the(home).into()),
        ("time", time.as_str().into()),
    ];
    say(key, &args)
}

/// The raid's last fight is won: `who` is down, by the stage's key.
pub fn over(who: &str, place: &str, home: &str, ms: u32) -> String {
    // (Himself: his stage's place is his chamber.)
    let who = find("stage", who, "name").unwrap_or(who);
    let time = num::secs(ms);
    let place = capital(the(place));
    let args = [
        ("who", who.into()),
        ("place", place.as_str().into()),
        ("home", the(home).into()),
        ("time", time.as_str().into()),
    ];
    say(W::SaidRaidOverText, &args)
}

/// The raid has lasted `long`, the longest it may, and begins to close.
pub fn old(long: u32, place: &str, home: &str, ms: u32) -> String {
    let (long, time) = (num::secs(long), num::secs(ms));
    let place = capital(the(place));
    let args = [
        ("long", long.as_str().into()),
        ("place", place.as_str().into()),
        ("home", the(home).into()),
        ("time", time.as_str().into()),
    ];
    say(W::SaidRaidOldText, &args)
}

/// The same, `ms` before it.
pub fn ages(place: &str, ms: u32) -> String {
    let time = num::secs(ms);
    let args = [("place", the(place).into()), ("time", time.as_str().into())];
    say(W::SaidRaidAgesText, &args)
}

/// So long is left.
pub fn closes(place: &str, ms: u32) -> String {
    let (place, time) = (capital(the(place)), num::secs(ms));
    let args = [
        ("place", place.as_str().into()),
        ("time", time.as_str().into()),
    ];
    say(W::SaidRaidClosesText, &args)
}

/// The same to who arrives while the clock runs, who has not heard what it means.
pub fn closing(place: &str, home: &str, ms: u32) -> String {
    said(W::SaidRaidClosingText, place, home, ms)
}

/// To one who is back after his line dropped: `stage`, his next, was won without him.
pub fn missed(stage: &str) -> String {
    let stage = capital(the(stage));
    say(W::SaidRaidMissedText, &[("stage", stage.as_str().into())])
}

/// The clock is at its end and he is taken home; `rite`: the Rite is what he has left to do.
pub fn home(place: &str, home: &str, rite: bool) -> String {
    let place = capital(the(place));
    let key = match rite {
        true => W::SaidRaidHomeRiteText,
        false => W::SaidRaidHomeText,
    };
    let args = [("place", place.as_str().into()), ("home", the(home).into())];
    say(key, &args)
}

/// Made new around somebody who could not be taken home.
pub fn new(place: &str) -> String {
    let place = capital(the(place));
    say(W::SaidRaidNewText, &[("place", place.as_str().into())])
}

/// To who comes in as everybody is taken home.
pub fn shut(place: &str) -> String {
    say(W::SaidRaidShutText, &[("place", the(place).into())])
}

/// Who does nothing is taken home, in so long; and he is.
pub fn idle_soon(home: &str, ms: u32) -> String {
    let time = num::secs(ms);
    let args = [("time", time.as_str().into()), ("home", the(home).into())];
    say(W::SaidRaidIdleSoonText, &args)
}

pub fn idle(home: &str, ms: u32) -> String {
    let time = num::secs(ms);
    let args = [("time", time.as_str().into()), ("home", the(home).into())];
    say(W::SaidRaidIdleText, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raids_end_is_said_in_plain_sentences() {
        let (d, t) = ("dungeon", "town");
        for (said, want) in [
            (
                over("warden", d, t, 180_000),
                "The Warden is down. The Dungeon closes in 3 min, and everybody is taken to the Town.",
            ),
            (
                old(3_600_000, d, t, 180_000),
                "This raid has lasted 1 h. The Dungeon closes in 3 min, and everybody is taken to the Town.",
            ),
            (
                ages(d, 60_000),
                "This raid has lasted long. In 1 min the Dungeon begins to close.",
            ),
            (closes(d, 10_000), "The Dungeon closes in 10 s."),
            (
                missed("gate"),
                "The Gate was won without you, and it is fought once a raid. What comes after it \
                 does not count for you this time.",
            ),
            (
                closing(d, t, 161_000),
                "The Dungeon closes in 2 min 41 s, and everybody is taken to the Town.",
            ),
            (
                home(d, t, false),
                "The Dungeon is closed. You are taken to the Town.",
            ),
            (
                home(d, t, true),
                "The Dungeon is closed. The altar in the Town serves the Rite as well.",
            ),
            (new(d), "The Dungeon is new. Its enemies stand again."),
            (
                shut(d),
                "A raid has just ended in the Dungeon. It opens new in a moment.",
            ),
            (
                idle_soon(t, 60_000),
                "You have done nothing for a while. In 1 min you are taken to the Town.",
            ),
            (
                idle(t, 300_000),
                "You did nothing for 5 min. You are taken to the Town.",
            ),
        ] {
            assert_eq!(said, want);
        }
    }
}
