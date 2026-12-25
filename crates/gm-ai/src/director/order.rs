//! The dungeon is walked in order (START.md 5, "In order"; COMPANIONS.md 9.3). The map's
//! rooms are the journey's stages (`gm_bsp::rooms`); a human is shut out of every room
//! behind the one of its own stage, and that one stands again for it when it is empty.
//!
//! - **Shut out.** The edge of a room that is shut is a wall to that body alone, in its own
//!   mover, here and in its client's prediction (`gm_core::collide::sweep_ward`). A body
//!   that is found inside all the same is put back where it last stood outside. A creature
//!   of the room and whoever is shut out of it are nothing to each other: it does not see
//!   them, neither hurts the other (`gm_core::sim::Player::apart`), and nothing they do for
//!   somebody who fights in there makes the fight theirs. A squad is its commander's: the
//!   same walls and the rest.
//! - **A line holds the whole fight** (2026-12-25: the Warden and the squad had walked past
//!   a player into the room behind his line and fought on where he could not go). A line
//!   that is shut to somebody a creature fights is a wall to that creature as well
//!   ([`Director::draw_lines`]), and nothing lands across a line, either way
//!   (`gm_core::sim::Player::apart`): who stands beyond it is nobody to it.
//!   A companion that is beyond one all the same comes back to its commander.
//! - **A room keeps its own.** A creature of the journey does not follow anybody out of its
//!   room (`Creature::room`): it stops at the mouth and turns to who is still in there.
//! - **Called back.** A cleared encounter whose creatures are long in coming back is called
//!   back by a human who needs its stage and stands in its room, or has run through it to
//!   the door it opens: a few seconds after it is seen there, and not while whoever felled
//!   them is still reading what came of it.
//! - **No farm.** What was called back carries nothing (`Encounter::lent`), and the
//!   ordinary return keeps its own time: a kill that pays stands no sooner than it would
//!   have stood with nobody calling, so an hour never holds more of them.

use std::collections::BTreeMap;

use glam::Vec3;
use gm_core::collide::{Aabb, WARD_SKIN};
use gm_core::sim::{Player, Zone, tick_delta};
use gm_core::tick::Tick;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::EntityId;

use super::{Director, DirectorEvent, Encounter, Phase, encounter_base};

/// From the moment somebody who needs a room is seen in it until its creatures stand there.
pub const CALL_MS: u32 = 5_000;
/// No encounter is called back sooner after its clearing: whoever fought it reads what came
/// of it, and a pass that is on its way to the books arrives.
pub const DOWN_MS: u32 = 20_000;
/// An encounter that is back by itself within this many seconds is left to itself (the
/// Yard's masters).
pub const SOON_S: u16 = 60;
/// Whoever needs a room calls its creatures back from inside it, or from the door it opens
/// (this near to a room that is still shut to it: it ran through the empty one), and goes on
/// calling while it is this near to the room.
const AT_THE_DOOR: f32 = 96.0;
const NEAR_BY: f32 = 512.0;
/// A post somebody stands on waits; for one who needs the room this long at most.
const POST_WAITS_MS: u32 = 10_000;

/// A room of the journey on this map.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// The encounter fought in it (every post of that name before a `#`); empty: none.
    pub encounter: String,
    pub boxes: Vec<Aabb>,
    /// What passes the stage it is the room of (a trial's key; the altar's is `rite`).
    pub stage: String,
}

/// Where one human stands in the order.
#[derive(Clone, Copy, Debug, Default)]
struct Stand {
    /// The rooms shut to it, and the room it needs, as bits.
    shut: u32,
    needs: u32,
    /// Where it last stood outside every room that is shut to it.
    outside: Option<Vec3>,
}

#[derive(Default)]
pub(super) struct InOrder {
    pub(super) rooms: Vec<Room>,
    humans: BTreeMap<EntityId, Stand>,
    /// Some creature has a line of somebody it fights.
    drawn: bool,
}

/// Creatures on their way back before their time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Call {
    /// When they stand there, and for whom.
    pub(super) at: Tick,
    by: EntityId,
}

/// Creatures that stand before their time: they carry nothing. `until`: when they would
/// have stood there by themselves (`None`: never); an encounter nobody fights is an
/// ordinary one from then on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lent {
    until: Option<Tick>,
}

/// An encounter on its way back, for the zone to tell of.
#[derive(Clone, Debug, PartialEq)]
pub struct Returning<'a> {
    /// The encounter, by its post's own name.
    pub encounter: &'a str,
    /// The human it comes back for.
    pub by: EntityId,
    pub at: Tick,
    /// It would have carried something, and will not.
    pub bare: bool,
    /// The humans in the room and whom it comes back for, and whether each needs it.
    pub here: Vec<(EntityId, bool)>,
}

/// A body that is alive and in person (not on its way to another zone).
fn present(zone: &Zone, id: EntityId) -> Option<&Player> {
    zone.player(id).filter(|p| p.alive && !p.ghost)
}

impl Director {
    /// The journey's rooms on this map, once, before anybody is here. A room is a bit from
    /// here on: its place in the list.
    pub fn set_rooms(&mut self, zone: &mut Zone, rooms: Vec<Room>) {
        for c in &mut self.creatures {
            let base = encounter_base(&self.encounters[c.encounter].name);
            let at = rooms.iter().position(|r| r.encounter == base);
            c.room = at.map_or(0, |i| 1 << i);
            // (One that is posted outside keeps to no room: the Yard's masters stand beside the
            // ground the Yard's stage is named after.)
            let post = Aabb::around(c.home, Hull::Player);
            let posted = |boxes: &&Vec<Aabb>| boxes.iter().any(|b| post.gap(b) < 0.0);
            let boxes = at.map(|i| &rooms[i].boxes).filter(posted);
            c.mind.room = boxes.cloned().unwrap_or_default();
            self.encounters[c.encounter].room = c.room;
            zone.set_room(c.id, c.room);
        }
        self.in_order.rooms = rooms;
    }

    /// What the order says of a human now (bits of the rooms): what is shut to it, and the
    /// room of the stage it has to pass next, if that is one of them. Its squad goes with
    /// it. Of a human nothing was said of, nothing is shut.
    pub fn set_order(&mut self, zone: &mut Zone, human: EntityId, shut: u32, needs: u32) {
        let stand = self.in_order.humans.entry(human).or_default();
        (stand.shut, stand.needs) = (shut, needs);
        let wards = self.boxes_of(shut);
        for m in self.squads.get(&human).into_iter().flatten() {
            zone.set_shut(m.id, shut, wards.clone());
        }
        zone.set_shut(human, shut, wards);
    }

    /// The boxes of some rooms (bits).
    fn boxes_of(&self, rooms: u32) -> Vec<Aabb> {
        let of_them = self.in_order.rooms.iter().enumerate();
        of_them
            .filter(|(i, _)| rooms & (1 << i) != 0)
            .flat_map(|(_, r)| r.boxes.iter().copied())
            .collect()
    }

    /// The lines of whoever a creature fights are its own: the rooms shut to a human who is
    /// on its table or on its fight's ledger, himself or by his squad, and is here and
    /// alive. Not a room it stands in already (it was in there when that human came to the
    /// fight): out of that it may walk, and the two are nothing to each other until it has.
    pub(super) fn draw_lines(&mut self, zone: &mut Zone) {
        if self.in_order.humans.values().all(|s| s.shut == 0) && !self.in_order.drawn {
            return;
        }
        self.in_order.drawn = false;
        for c in 0..self.creatures.len() {
            let slot = &self.creatures[c];
            let e = &self.encounters[slot.encounter];
            let known = slot.mind.table().into_iter().map(|(id, _)| id);
            let on_it = e.ledger.participants().map(|(id, _)| id);
            let engaged = e.phase == Phase::Engaged;
            let mut shut = 0;
            for id in known.chain(on_it.filter(|_| engaged)) {
                let human = self.owners.get(&id).copied().unwrap_or(id);
                let stand = self.in_order.humans.get(&human);
                if stand.is_some_and(|s| s.shut & !shut != 0) && present(zone, human).is_some() {
                    shut |= stand.map_or(0, |s| s.shut);
                }
            }
            shut &= !slot.room;
            if let Some(p) = zone.player(slot.id) {
                let own = p.aabb();
                for (i, room) in self.in_order.rooms.iter().enumerate() {
                    if room.boxes.iter().any(|b| own.gap(b) < -WARD_SKIN) {
                        shut &= !(1 << i);
                    }
                }
            }
            self.in_order.drawn |= shut != 0;
            if shut != slot.lines {
                zone.set_wards(slot.id, self.boxes_of(shut));
                self.creatures[c].lines = shut;
            }
        }
    }

    /// Whether a fight has somebody left in its room: on its ledger or on a creature's
    /// table, alive, and with no line between them. (A room nobody stands in any more, and
    /// a fight of no room, start again after a while with no blow.)
    pub(super) fn somebody_is_in_there(&self, zone: &Zone, enc: usize) -> bool {
        let e = &self.encounters[enc];
        let mut minds = e.creatures.iter().map(|&c| &self.creatures[c].mind);
        if minds.all(|m| m.room.is_empty()) {
            return false;
        }
        let known = e
            .creatures
            .iter()
            .flat_map(|&c| self.creatures[c].mind.table());
        let known = known.map(|(id, _)| id);
        let on_it = e.ledger.participants().map(|(id, _)| id);
        let one = e
            .creatures
            .first()
            .and_then(|&c| zone.player(self.creatures[c].id));
        known.chain(on_it).any(|id| {
            self.within(zone, id, e.room, 0.0)
                && !zone.player(id).zip(one).is_some_and(|(p, c)| p.apart(c))
        })
    }

    pub(super) fn forget_order(&mut self, human: EntityId) {
        self.in_order.humans.remove(&human);
    }

    /// Whether an encounter's room is shut to a human (or to the squad of one: `owner`).
    pub(super) fn shut_out(&self, enc: usize, owner: EntityId) -> bool {
        let stand = self.in_order.humans.get(&owner);
        stand.is_some_and(|s| s.shut & self.encounters[enc].room != 0)
    }

    /// Whether anything on this map is shut to anybody: nobody is kept from anybody else
    /// otherwise.
    pub(super) fn any_line(&self) -> bool {
        self.in_order.drawn || self.in_order.humans.values().any(|s| s.shut != 0)
    }

    /// Whoever is found in a room that is shut to it (a place it was saved in, a spawn that
    /// overflowed; its own legs do not bring it there) is put back where it last stood
    /// outside, or at the map's entry.
    pub(super) fn put_back(&mut self, zone: &mut Zone, world: &dyn CollisionWorld) {
        let InOrder { rooms, humans, .. } = &mut self.in_order;
        for (&human, stand) in humans.iter_mut().filter(|(_, s)| s.shut != 0) {
            let Some(p) = zone.player(human).filter(|p| p.alive && !p.ghost) else {
                continue;
            };
            let own = p.aabb();
            let inside = rooms.iter().enumerate().position(|(i, r)| {
                stand.shut & (1 << i) != 0 && r.boxes.iter().any(|b| own.gap(b) < -WARD_SKIN)
            });
            match inside {
                None if p.mover.mv.on_ground => stand.outside = Some(p.mover.mv.origin),
                None => {}
                Some(room) => {
                    zone.put(world, human, stand.outside);
                    self.events.push(DirectorEvent::PutBack { human, room });
                }
            }
        }
    }

    /// Whether a human needs an encounter's fight: its room is the one of his stage, and
    /// he has not won it already (who owes only the wash needs a shrine, and nobody raised
    /// over his head).
    fn needs(&self, human: EntityId, enc: usize) -> bool {
        let e = &self.encounters[enc];
        let stand = self.in_order.humans.get(&human);
        stand.is_some_and(|s| s.needs & e.room != 0) && !self.owes(human, &e.name)
    }

    /// The human a cleared encounter has to come back for: it needs the stage and stands in
    /// the room, or at a door that is shut to it until the stage is its own.
    fn needed_by(&self, zone: &Zone, enc: usize) -> Option<EntityId> {
        let room = self.encounters[enc].room;
        if room == 0 {
            return None;
        }
        let at_a_door = |id: EntityId| {
            present(zone, id).is_some_and(|p| {
                let own = p.aabb();
                p.wards.iter().any(|w| own.gap(w) <= AT_THE_DOOR)
            })
        };
        let mut needs = (self.in_order.humans.keys().copied()).filter(|&id| self.needs(id, enc));
        needs.find(|&id| self.within(zone, id, room, 0.0) || at_a_door(id))
    }

    /// Whether whoever needs an encounter's fight can call its creatures back: it is fought
    /// in a room of the journey, and they are long in coming back by themselves.
    fn comes_when_called(&self, zone: &Zone, enc: usize) -> bool {
        let e = &self.encounters[enc];
        let of = |c: &usize| zone.content.creatures[self.creatures[*c].def as usize].respawn_s;
        let respawn = e.creatures.iter().map(of).max().unwrap_or(0);
        e.room != 0 && (respawn == 0 || respawn >= SOON_S)
    }

    /// When creatures called now would stand there.
    fn soonest(&self, enc: usize, now: Tick, hz: u32) -> Tick {
        let ticks = |ms: u32| (ms as u64 * hz as u64).div_ceil(1000) as Tick;
        let read = self.encounters[enc].cleared_at.wrapping_add(ticks(DOWN_MS));
        let at = now.wrapping_add(ticks(CALL_MS));
        if tick_delta(read, at) > 0 { read } else { at }
    }

    /// `returns_in`, for a human who is told why he has not passed: he needs the room, so
    /// they are back as soon as he can have them.
    pub fn returns_for(&self, zone: &Zone, human: EntityId, encounter: &str) -> Option<u32> {
        let itself = self.returns_in(zone, encounter);
        let enc = self.encounters.iter().position(|e| e.name == encounter)?;
        let cleared = self.encounters[enc].phase == Phase::Cleared;
        if !cleared || !self.needs(human, enc) || !self.comes_when_called(zone, enc) {
            return itself;
        }
        let hz = zone.rate.hz().max(1);
        let left = tick_delta(self.soonest(enc, zone.tick, hz), zone.tick).max(0) as u32;
        let called = left.div_ceil(hz);
        Some(itself.map_or(called, |secs| secs.min(called)))
    }

    /// Whether a human, alive and in person, is in a room, or no further from it than `off`.
    pub(super) fn within(&self, zone: &Zone, human: EntityId, room: u32, off: f32) -> bool {
        present(zone, human).is_some_and(|p| {
            let own = p.aabb();
            let rooms = self.in_order.rooms.iter().enumerate();
            let mut boxes = rooms
                .filter(|(i, _)| room & (1 << i) != 0)
                .flat_map(|(_, r)| &r.boxes);
            boxes.any(|b| own.gap(b) < off)
        })
    }

    /// Whether a cleared encounter's creatures are due back for somebody who needs them.
    /// Begins and ends the call as whoever needs them comes and goes.
    pub(super) fn called_back(&mut self, zone: &Zone, enc: usize, now: Tick, hz: u32) -> bool {
        let call = (CALL_MS as u64 * hz as u64).div_ceil(1000) as i32;
        let near = |at: Tick| tick_delta(at, now) <= call;
        // (They are there by themselves as soon, unless whoever has beaten them keeps them
        // away: `peace`.)
        let itself = self.encounters[enc].respawn_at.is_some_and(near);
        let itself = itself && !self.a_victor_walks(zone, enc);
        let e = &self.encounters[enc];
        let by = match e.call {
            _ if itself || !self.comes_when_called(zone, enc) => None,
            // (The one it was begun for, while that one is still near.)
            Some(Call { by, .. })
                if self.needs(by, enc) && self.within(zone, by, e.room, NEAR_BY) =>
            {
                Some(by)
            }
            _ => self.needed_by(zone, enc),
        };
        let at = self.soonest(enc, now, hz);
        let e = &mut self.encounters[enc];
        e.call = by.map(|by| match e.call {
            Some(call) => Call { by, ..call },
            None => Call { at, by },
        });
        e.call.is_some_and(|c| tick_delta(now, c.at) >= 0)
    }

    /// A post that is stood on does not keep a called encounter waiting for ever: its
    /// creature then stands beside whoever is on it.
    pub(super) fn waited_enough(&self, enc: usize, now: Tick, hz: u32) -> bool {
        let patience = (POST_WAITS_MS as u64 * hz as u64 / 1000) as i32;
        let call = self.encounters[enc].call;
        call.is_some_and(|c| tick_delta(now, c.at) >= patience)
    }

    /// The creatures of a cleared encounter are on their posts again: in their own time, or
    /// called back before it (`early`), and then with nothing to lose.
    pub(super) fn stands_again(&mut self, enc: usize, early: bool) {
        let e = &mut self.encounters[enc];
        e.phase = Phase::Idle;
        e.call = None;
        let until = e.respawn_at.take();
        e.lent = early.then_some(Lent { until });
    }

    /// Nobody fights them: once the time of their own return has come, creatures that were
    /// called back early are what would be standing there anyway.
    pub(super) fn settle_lent(&mut self, enc: usize, now: Tick) {
        let e = &mut self.encounters[enc];
        let over = |l: &Lent| l.until.is_some_and(|at| tick_delta(now, at) >= 0);
        if e.lent.as_ref().is_some_and(over) {
            e.lent = None;
        }
    }

    /// When an encounter cleared now returns by itself: `ordinary` ticks from now; for one
    /// that had been called back early, when it would have anyway, and never at once.
    pub(super) fn returns_at(
        lent: Option<Lent>,
        ordinary: Option<Tick>,
        now: Tick,
        hz: u32,
    ) -> Option<Tick> {
        let Some(Lent { until }) = lent else {
            return ordinary.map(|after| now.wrapping_add(after));
        };
        let soonest = now.wrapping_add((DOWN_MS as u64 * hz as u64).div_ceil(1000) as Tick);
        until.map(|at| {
            if tick_delta(at, soonest) > 0 {
                at
            } else {
                soonest
            }
        })
    }

    /// The encounters on their way back before their time, and who stands in their rooms.
    pub fn returning(&self, zone: &Zone) -> Vec<Returning<'_>> {
        let humans = || self.in_order.humans.keys().copied();
        let called =
            (self.encounters.iter().enumerate()).filter_map(|(enc, e)| Some((enc, e, e.call?)));
        called
            .map(|(enc, e, call)| Returning {
                encounter: e.name.as_str(),
                by: call.by,
                at: call.at,
                bare: self.carries(zone, e),
                here: humans()
                    .filter(|&h| h == call.by || self.within(zone, h, e.room, 0.0))
                    .map(|h| (h, self.needs(h, enc)))
                    .collect(),
            })
            .collect()
    }

    /// Whether an encounter drops anything when it is not called back.
    fn carries(&self, zone: &Zone, e: &Encounter) -> bool {
        e.creatures.iter().any(|&c| {
            let def = &zone.content.creatures[self.creatures[c].def as usize];
            let loot = def.loot.as_ref();
            loot.is_some_and(|l| l.components > 0 || l.coin > 0)
        })
    }

    /// Whether an encounter is fought with a boss.
    pub fn has_boss(&self, encounter: &str) -> bool {
        let mut of_it = self.encounters.iter().filter(|e| e.name == encounter);
        of_it.any(|e| e.boss.is_some())
    }

    /// Whether what stands at an encounter's posts would have dropped something and will
    /// not, having come back before its time: whoever begins that fight is told.
    pub fn bare(&self, zone: &Zone, encounter: &str) -> bool {
        let e = self.encounters.iter().find(|e| e.name == encounter);
        e.is_some_and(|e| e.lent.is_some() && self.carries(zone, e))
    }
}
