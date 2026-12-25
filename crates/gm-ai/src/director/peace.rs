//! Whoever has beaten a boss walks on in peace (START.md 5, COMPANIONS.md 9.5; decided
//! 2026-12-25: the Warden had stood up two minutes after his fall and killed the player who
//! was reading what he had won; and one who had died or left in between found him standing,
//! was refused the rite because his squad had fallen upon him, and was killed at the altar).
//!
//! A character has beaten a boss when it has passed the stage of the journey his fight is: for
//! good, whatever visit it is on. For it, and for its squad:
//!
//! - in his own time the boss does not stand up again while it is on its way to what comes
//!   after him (the altar, until the rite is done): in his room, in one of the rooms behind it,
//!   or between them. Somebody who still needs him calls him back all the same (`order`):
//!   nobody can stand in another's way by standing there. Who has nothing left to do behind
//!   him waits for him as for anybody else: it has come for what he carries;
//! - standing, he has no eyes for it: he goes for none of them, whatever they do for others;
//! - his fight with somebody else is not its own, his party's neither: its squad does not
//!   join it and mends nobody in it, and a blow that was meant for another does not make it so.
//!
//! All that ends when it strikes him by its own hand, or sends its squad at him: then the fight
//! is its own until it is over ([`super::Encounter::join`]).
//!
//! The other rooms' keepers know no such peace: a second walk down is a walk through fights,
//! which its commander opens for his squad as the first time (`Director::held_back`).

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

    /// Whether a fight with a boss is none of this human's: he has beaten him before, and has
    /// not struck him since.
    pub(super) fn stays_out(&self, enc: usize, human: EntityId) -> bool {
        self.has_beaten(enc, human) && !self.encounters[enc].joined.contains(&human)
    }

    /// Everybody of whom that is so, with the boss's encounter.
    pub(super) fn out_of_it(&self) -> Vec<(EntityId, usize)> {
        let bosses = (0..self.encounters.len()).filter(|&e| self.encounters[e].boss.is_some());
        bosses
            .flat_map(|enc| self.passed.keys().map(move |&human| (human, enc)))
            .filter(|&(human, enc)| self.stays_out(enc, human))
            .collect()
    }

    /// Whether somebody who has beaten the boss of a cleared encounter, and has the next step
    /// of its journey behind him, is in his room or past it.
    pub(super) fn a_victor_walks(&self, zone: &Zone, enc: usize) -> bool {
        let e = &self.encounters[enc];
        if e.room == 0 || e.boss.is_none() {
            return false;
        }
        // (The rooms stand in the journey's order: his own bit and every one after it.)
        let onwards = !(e.room - 1);
        let behind = &self.in_order.rooms[e.room.trailing_zeros() as usize + 1..];
        self.passed.iter().any(|(&human, passed)| {
            self.has_beaten(enc, human)
                && behind.iter().any(|r| !passed.contains(&r.stage))
                && self.within(zone, human, onwards, BETWEEN)
        })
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
