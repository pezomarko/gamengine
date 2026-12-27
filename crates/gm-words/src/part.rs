//! Taking part in a stage's fight, in a player's words (START.md 5): what counts for whom, that
//! it counts, why a fight that was won did not pass, and when it can be had again. The zone
//! (the sentence under a verdict) and the client (the tracker, the result card) say it from
//! here, so that they say one thing.

use crate::{P, W, count, num, say, w};

/// The role of a tank whose weapon leaves it no guard: it is told to draw the blows onto
/// itself, and not to take them on what it does not have.
pub const UNGUARDED: u8 = 4;

/// What counts as a part, for the role a kit makes (`SquadEntry::role`: 0 heal, 1 tank, 2
/// scout, 3 dps; `UNGUARDED`).
pub fn what_counts(role: u8) -> &'static str {
    w(match role {
        0 => W::StagecardCountsHeal,
        1 => W::StagecardCountsTank,
        UNGUARDED => W::StagecardCountsDraws,
        _ => W::StagecardCountsStrike,
    })
}

/// A share of the own work this large is named beside the largest, per mille.
const NAMED: u16 = 200;

/// That the fight counts, by what most of the part is made of (fought, guarded, mended,
/// helped: `PartMix`): the largest, and the next where it is a fifth of it or more. What he
/// did stands before what was done to him: a healer who also stood in the blows "healed your
/// side and took their blows".
pub fn it_counts(mix: [u16; 4]) -> String {
    let did = [
        W::StagecardDidMended,
        W::StagecardDidFought,
        W::StagecardDidHelped,
        W::StagecardDidGuarded,
    ];
    let of = [mix[2], mix[0], mix[3], mix[1]];
    let mut by: Vec<usize> = (0..4).collect();
    by.sort_by_key(|&i| std::cmp::Reverse(of[i]));
    let (most, next) = (by[0], by[1]);
    let said = match of[next] >= NAMED {
        true => say(
            W::StagecardDidBoth,
            &[
                ("a", w(did[most.min(next)]).into()),
                ("b", w(did[most.max(next)]).into()),
            ],
        ),
        false => w(did[most]).to_string(),
    };
    say(W::StagecardCounts, &[("did", said.as_str().into())])
}

/// How much of a fight makes it one's own, as it stands in a sentence ("a tenth", "5%").
fn share(need: u16) -> String {
    match need {
        100 => w(W::StagecardATenth).to_string(),
        _ => pct(asked(need)),
    }
}

/// What is asked, in whole per cent: never less than it is (2.5 is "3%").
fn asked(need: u16) -> u16 {
    need.div_ceil(10) * 10
}

/// The rule of a stage before its fight (the journey's map): so many `acts` of a kind (blows
/// struck, blows taken, heals; all 0: none will do), or `need` per mille of it; `wash`: and its
/// venom washed off.
pub fn rule(need: u16, acts: [u16; 3], wash: bool) -> String {
    let line = match (wash, acts) {
        (true, _) => W::StagecardPartWash,
        (false, [0, 0, 0]) => W::StagecardPartHow,
        (false, _) => W::StagecardPartOr,
    };
    let [a, b, c] = acts.map(u32::from);
    let share = share(need);
    say(
        line,
        &[
            ("share", share.as_str().into()),
            ("a", a.into()),
            ("b", b.into()),
            ("c", c.into()),
        ],
    )
}

/// What a body did of a fight that a stage asks for, against what is asked: a share of its
/// party's work, or a number of its own acts that told, of one kind (START.md 5). Either makes
/// it its own, and what is told is the one it is nearest to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Own {
    /// Its share of the work, per mille, and what is asked of it.
    pub part: u16,
    pub need: u16,
    /// Blows landed, blows taken while it held the fight, heals that were needed; and how many
    /// of each are asked (0: no number of them will do).
    pub acts: [u16; 3],
    pub asked: [u16; 3],
}

impl Own {
    /// Nothing of its own yet.
    pub fn nothing(&self) -> bool {
        self.part == 0 && self.acts == [0; 3]
    }

    /// Its share of what is asked of a share, and the kind of act it is nearest by, with that:
    /// 1.0 is enough.
    fn far(&self) -> (f32, Option<(usize, f32)>) {
        let of = |have: u16, need: u16| f32::from(have) / f32::from(need.max(1));
        let kinds = (0..3).filter(|&i| self.asked[i] > 0);
        let best = kinds
            .map(|i| (i, of(self.acts[i], self.asked[i])))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        (of(self.part, self.need), best)
    }

    /// It is its own by its share, or by its acts.
    pub fn enough(&self) -> bool {
        let (share, best) = self.far();
        share >= 1.0 || best.is_some_and(|(_, acts)| acts >= 1.0)
    }

    /// It is its own whatever its squad does from here on: it has done enough of one kind. (A
    /// share falls as the others work: 100% after the first blow, and 3% at the end.)
    pub fn for_good(&self) -> bool {
        self.far().1.is_some_and(|(_, acts)| acts >= 1.0)
    }

    /// The kind of act that is nearer to what is asked than its share is, while that is short.
    pub fn by(&self) -> Option<usize> {
        let (share, best) = self.far();
        best.filter(|(_, acts)| share < 1.0 && *acts > share)
            .map(|(i, _)| i)
    }

    /// How far it is, in a word or two, for the bar on the tracker, and how full that bar is.
    pub fn bar(&self) -> (String, f32) {
        if let Some(i) = self.by() {
            let (did, asked) = (self.acts[i], self.asked[i]);
            let words = say(
                W::StagecardActsOf,
                &[
                    ("n", u32::from(did).into()),
                    ("need", u32::from(asked).into()),
                ],
            );
            return (words, (f32::from(did) / f32::from(asked)).min(1.0));
        }
        let words = say(W::UiHudShare, &[("pct", pct(self.part).as_str().into())]);
        (words, f32::from(self.part) / 1000.0)
    }

    /// What it did, a sentence: "You healed 9 times.", or its share.
    pub fn did(&self) -> String {
        let Some(i) = self.by() else {
            return say(
                W::StagecardPartIs,
                &[("pct", pct(self.part).as_str().into())],
            );
        };
        let line = [
            P::StagecardActsStruck,
            P::StagecardActsGuarded,
            P::StagecardActsMended,
        ][i];
        count(line, i64::from(self.acts[i]), &[])
    }

    /// What is asked, a sentence that stands after it.
    pub fn asks(&self) -> String {
        match (self.by(), self.need) {
            (Some(i), _) => say(
                W::StagecardActsMake,
                &[("n", u32::from(self.asked[i]).into())],
            ),
            (None, 100) => w(W::StagecardMakesItTenth).to_string(),
            (None, need) => say(
                W::StagecardMakesIt,
                &[("pct", pct(asked(need)).as_str().into())],
            ),
        }
    }

    /// That the fight counts, and by what: its share, by what that was made of (`mix`), or
    /// what it did and that it is enough.
    pub fn counts(&self, mix: [u16; 4]) -> String {
        match self.by() {
            Some(_) => [&self.did(), w(W::StagecardActsMade)].join(" "),
            None => it_counts(mix),
        }
    }

    /// Why a fight that was won did not pass: its squad had won it before it was in it, or
    /// while it stood by, or it did something and less than is asked: how much, and what is.
    pub fn why_not(&self, there: bool) -> String {
        match there {
            false => w(W::StagecardWhyNotThere).to_string(),
            true if self.nothing() => w(W::StagecardWhyTooLittle).to_string(),
            true => [w(W::StagecardWhyCarried), &self.did(), &self.asks()].join(" "),
        }
    }
}

/// A part of a fight, in whole per cent: never rounded up to what is asked (9.9 is "9%"), and
/// one that is not nothing is 1 at the least.
pub fn whole(per_mille: u16) -> u16 {
    match per_mille {
        0 => 0,
        some => (some / 10).max(1),
    }
}

/// The same as a player reads it.
pub fn pct(per_mille: u16) -> String {
    num::pct(f32::from(whole(per_mille)) / 100.0)
}

/// When the foes stand there again.
pub fn back_in(secs: u32) -> String {
    say(
        W::StagecardBackIn,
        &[("secs", num::secs(secs * 1000).as_str().into())],
    )
}

/// The whole of a stage not passed: why, what would have counted, and what now.
pub fn not_passed(there: bool, own: &Own, role: u8, back: Option<u32>) -> String {
    let now = back.filter(|s| *s > 0).map(back_in);
    let why = own.why_not(there);
    let said = [why.as_str(), what_counts(role)];
    let said = said.into_iter().chain(now.as_deref());
    said.collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_not_passed_says_why_what_counts_and_what_now() {
        let own = |part, acts| Own {
            part,
            need: 100,
            acts,
            asked: [8, 5, 3],
        };
        let none = own(0, [0; 3]);
        assert_eq!(
            not_passed(false, &none, 3, Some(600)),
            "Your squad won this before you were in it. Strike them yourself and the fight is \
             yours. They stand again in 10 min."
        );
        for role in 0..=4 {
            for there in [false, true] {
                let said = not_passed(there, &none, role, None);
                assert!(!said.contains('%') && !said.contains("again in"), "{said}");
            }
        }
        // He did something: how much, and how much makes it his; by the way he is nearest to.
        assert_eq!(
            own(42, [2, 0, 0]).why_not(true),
            "Your squad carried this one. Your part 4%. A tenth makes it yours."
        );
        assert!(own(99, [0; 3]).why_not(true).contains("Your part 9%."));
        assert!(own(3, [0; 3]).why_not(true).contains("Your part 1%."));
        assert_eq!(
            own(31, [1, 0, 2]).why_not(true),
            "Your squad carried this one. You healed 2 times. 3 make it yours."
        );
        assert_eq!(own(5, [0, 1, 0]).did(), "You took one blow.");
        let share_alone = Own {
            need: 50,
            asked: [0; 3],
            ..own(31, [9, 9, 9])
        };
        assert!(share_alone.why_not(true).ends_with("5% makes it yours."));
        assert!(!share_alone.enough() && !own(99, [7, 4, 2]).enough());
        assert!(own(500, [1, 0, 0]).enough() && !own(500, [1, 0, 0]).for_good());
        // And that it counts: by the share, or by what he did.
        let heals = own(77, [1, 0, 9]);
        assert!(heals.enough() && heals.for_good() && own(100, [0; 3]).enough());
        assert_eq!(
            heals.counts([0, 0, 1000, 0]),
            "You healed 9 times. That makes it yours."
        );
        let struck = own(130, [9, 0, 0]).counts([900, 100, 0, 0]);
        assert!(struck.contains("you struck them."), "{struck}");
        assert_eq!(own(31, [4, 0, 0]).bar(), ("4 of 8".to_string(), 0.5));
        assert_eq!(own(420, [0; 3]).bar(), ("Your part 42%".to_string(), 0.42));
        // A tank and a healer read what is theirs to do (the owner, 2026-12-24).
        assert!(what_counts(1).contains("guard") && what_counts(0).contains("heal"));
        assert!(what_counts(UNGUARDED).contains("draw") && !what_counts(4).contains("guard"));
        let counts = "This fight counts for you: you ";
        for (mix, did) in [
            ([100, 750, 150, 0], "took their blows."),
            ([0, 0, 980, 20], "healed your side."),
            // (B-43: seven heals, and a line that praised the blows she took.)
            ([160, 490, 350, 0], "healed your side and took their blows."),
            ([500, 500, 0, 0], "struck them and took their blows."),
            ([700, 0, 300, 0], "healed your side and struck them."),
            ([0, 0, 0, 0], "healed your side."),
        ] {
            assert_eq!(it_counts(mix), format!("{counts}{did}"));
        }
        assert_eq!(
            rule(100, [0; 3], false),
            "You earn this stage with a tenth of the fight: strike, guard or heal."
        );
        assert_eq!(
            rule(50, [25, 12, 6], false),
            "You earn it with 25 blows struck, 12 taken, 6 heals, or 5% of it."
        );
        assert!(rule(25, [0; 3], false).contains("with 3% of the fight"));
        assert!(rule(100, [6, 6, 3], true).starts_with("Once washed"));
    }
}
