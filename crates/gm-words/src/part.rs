//! Taking part in a stage's fight, in a player's words (START.md 5): what counts for whom, that
//! it counts, why a fight that was won did not pass, and when it can be had again. The zone
//! (the sentence under a verdict) and the client (the tracker, the result card) say it from
//! here, so that they say one thing. No threshold is ever a number: the rule is "you took
//! part".

use crate::{W, num, say, w};

/// What counts as a part, for the role a kit makes (`SquadEntry::role`: 0 heal, 1 tank, 2
/// scout, 3 dps).
pub fn what_counts(role: u8) -> &'static str {
    w(match role {
        0 => W::StagecardCountsHeal,
        1 => W::StagecardCountsTank,
        _ => W::StagecardCountsStrike,
    })
}

/// That the fight counts, by what most of the part is made of (fought, guarded, mended,
/// helped: `PartMix`).
pub fn it_counts(mix: [u16; 4]) -> &'static str {
    let most = (0..4).rev().max_by_key(|&i| mix[i]).unwrap_or(0);
    w([
        W::StagecardTookFought,
        W::StagecardTookGuarded,
        W::StagecardTookMended,
        W::StagecardTookHelped,
    ][most])
}

/// Why a fight that was won did not pass: its squad had won it before it was in it, or it
/// was there and did too little.
pub fn why_not(there: bool) -> &'static str {
    w(match there {
        true => W::StagecardWhyTooLittle,
        false => W::StagecardWhyNotThere,
    })
}

/// When the foes stand there again.
pub fn back_in(secs: u32) -> String {
    say(
        W::StagecardBackIn,
        &[("secs", num::secs(secs * 1000).as_str().into())],
    )
}

/// The whole of a stage not passed: why, what would have counted, and what now.
pub fn not_passed(there: bool, role: u8, back: Option<u32>) -> String {
    let now = back.filter(|s| *s > 0).map(back_in);
    let said = [why_not(there), what_counts(role)];
    let said = said.into_iter().chain(now.as_deref());
    said.collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_not_passed_says_why_what_counts_and_what_now() {
        assert_eq!(
            not_passed(false, 3, Some(600)),
            "Your squad won this before you were in it. Strike them yourself and the fight is \
             yours. They stand again in 10 min."
        );
        for role in 0..=4 {
            for there in [false, true] {
                let said = not_passed(there, role, None);
                assert!(!said.contains('%') && !said.contains("again in"), "{said}");
            }
        }
        // A tank and a healer read what is theirs to do (the owner, 2026-12-24).
        assert!(what_counts(1).contains("guard") && what_counts(0).contains("heal"));
        assert!(it_counts([100, 700, 200, 0]).contains("you take their blows"));
        assert!(it_counts([0, 0, 980, 20]).contains("healing"));
        assert!(
            it_counts([500, 500, 0, 0]).contains("your blows"),
            "an even mix"
        );
    }
}
