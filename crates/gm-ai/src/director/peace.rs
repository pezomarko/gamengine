//! Whoever has beaten a boss walks on in peace (START.md 5, COMPANIONS.md 9.5; decided
//! 2026-12-25: the Warden had stood up two minutes after his fall and killed the player who
//! was reading what he had won, on his way to the altar).
//!
//! A character has beaten a boss when it has passed the stage of the journey his fight is.
//! For it, and for its squad:
//!
//! - in his own time the boss does not stand up again while it is in his room, in one of the
//!   rooms behind it, or on the way between them. Somebody who still needs him calls him back
//!   all the same (`order`): nobody can stand in another's way by standing there;
//! - standing, he does not notice it (`Creature::overlooks`): he strikes whoever strikes him;
//! - somebody else's fight with him is not its own, his party's neither: its squad does not
//!   join it and mends nobody in it, until it strikes him itself or sends the squad at him.
//!
//! The other rooms' keepers know no such peace: a second walk down is a walk through fights.

use gm_core::sim::Zone;
use gm_core::vocab::EntityId;

use super::{Director, Phase};

/// The way between two rooms belongs to neither: this near to one is on it.
const BETWEEN: f32 = 256.0;

impl Director {
    /// Whether a human has beaten the boss of an encounter.
    pub(super) fn has_beaten(&self, enc: usize, human: EntityId) -> bool {
        let e = &self.encounters[enc];
        let passed = self.passed.get(&human);
        let both = e.stage.as_ref().zip(passed);
        e.boss.is_some() && both.is_some_and(|(stage, passed)| passed.contains(stage))
    }

    /// Everybody who has beaten a boss of this map, with his encounter.
    pub(super) fn victors(&self) -> Vec<(EntityId, usize)> {
        let bosses = (0..self.encounters.len()).filter(|&e| self.encounters[e].boss.is_some());
        bosses
            .flat_map(|enc| self.passed.keys().map(move |&human| (human, enc)))
            .filter(|&(human, enc)| self.has_beaten(enc, human))
            .collect()
    }

    /// Whether somebody who has beaten the boss of a cleared encounter still walks in his
    /// room or past it.
    pub(super) fn a_victor_walks(&self, zone: &Zone, enc: usize) -> bool {
        let e = &self.encounters[enc];
        if e.room == 0 || e.boss.is_none() {
            return false;
        }
        // (The rooms stand in the journey's order: his own bit and every one after it.)
        let onwards = !(e.room - 1);
        let mut victors = self.passed.keys().filter(|&&h| self.has_beaten(enc, h));
        victors.any(|&h| self.within(zone, h, onwards, BETWEEN))
    }

    /// Whether an engaged fight is none of this commander's, though it may be his party's:
    /// he has beaten its boss, and has not struck him since.
    pub(super) fn stays_out(&self, enc: usize, commander: EntityId) -> bool {
        let e = &self.encounters[enc];
        let mut minds = e.creatures.iter().map(|&c| &self.creatures[c].mind);
        self.has_beaten(enc, commander)
            && !e.opened.contains(&commander)
            && !minds.any(|m| m.knows(commander))
    }

    /// Whom a commander's squad leaves to their own fight: everybody else in one that is none
    /// of his ([`Director::stays_out`]).
    pub(super) fn left_alone(&self, commander: EntityId) -> Vec<EntityId> {
        let mut theirs = Vec::new();
        for (i, e) in self.encounters.iter().enumerate() {
            if e.phase != Phase::Engaged || !self.stays_out(i, commander) {
                continue;
            }
            let own = |id: &EntityId| {
                *id == commander || self.owners.get(id).is_some_and(|&o| o == commander)
            };
            let ids = e.ledger.participants().map(|(id, _)| id);
            theirs.extend(ids.filter(|id| !own(id)));
        }
        theirs
    }
}
