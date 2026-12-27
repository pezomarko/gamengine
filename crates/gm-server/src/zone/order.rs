//! The dungeon is walked in order (START.md 5, "In order"), the zone's side: which rooms of
//! its map are shut to a character, by the journey the hub reads for it, told to the
//! director that keeps them shut; whose creatures are on their way back before their time,
//! told to whoever stands in the room; and the words for a body that strikes into a room
//! that is shut to it, is found in one, or has won a fight before its turn.
//!
//! The rule itself is nobody's here: `gm_bsp::shut_rooms` says which rooms are shut (a
//! client asks it the same of the same map and the same journey), `gm_ai`'s director does
//! what follows, and the hub writes no pass out of its turn whatever a zone says.

use gm_bsp::rooms;
use gm_core::collide::Aabb;
use gm_core::tick::Tick;
use gm_words::order;

use super::*;

/// A land's gate's sentence (`said.gate_<key>`): the words table finds no `said` row by its
/// key at run time, so each gate's is named here, as the client names them.
fn gate_said(key: &str) -> Option<&'static str> {
    Some(gm_words::w(match key {
        "narrows" => gm_words::W::SaidGateNarrowsText,
        "pass" => gm_words::W::SaidGatePassText,
        _ => return None,
    }))
}

/// What a body is told of a room's return: the stage's room, when, for whom (itself, when
/// it needs the room too), whether they carry nothing, and the tick's length by the wall it
/// was reckoned with (another pace is another number of milliseconds: told again).
type Told = (usize, Tick, EntityId, bool, Duration);

/// A sentence of the order is said to one body this often at most: whoever stands at a door
/// and shoots through it hears it now and then, not at every shot.
const SAID_EVERY: Duration = Duration::from_secs(8);

#[derive(Default)]
pub(super) struct Order {
    /// The journey's rooms on this map; empty where no creature is posted.
    rooms: Vec<rooms::Room>,
    /// Characters with passes on their way to the hub, and how many: until it has answered,
    /// nobody knows what they still need.
    passing: HashMap<CharacterId, u32>,
    told: HashMap<EntityId, Told>,
    said: HashMap<EntityId, Instant>,
    /// The land's gates that open by the journey (docs/WORLD.md, "A gate that opens by the
    /// journey"); none on a map.
    gates: Vec<gm_land::gate::Gate>,
}

impl Order {
    /// The rooms of `world`, and the director told of them. A zone without creatures (an
    /// arena, a team zone) has no order.
    pub(super) fn of(
        cfg: &ZoneConfig,
        world: &ZoneWorld,
        pack: &ContentPack,
        zone: &mut Zone,
        director: &mut Director,
    ) -> Order {
        let gates = match &world.geometry {
            crate::world::Geometry::Land(land) => land.gates().to_vec(),
            crate::world::Geometry::Map(_) => Vec::new(),
        };
        if !cfg.wild {
            return Order {
                gates,
                ..Order::default()
            };
        }
        let rooms = rooms::rooms_in(&world.areas, &world.goals, pack, &world.name);
        let of_it = rooms.iter().map(|r| gm_ai::Room {
            encounter: r.encounter.clone(),
            boxes: r.boxes.clone(),
        });
        director.set_rooms(zone, of_it.collect());
        let grounds = world.areas.iter().map(|a| Aabb::new(a.min, a.max));
        director.set_grounds(&grounds.collect::<Vec<_>>());
        Order {
            rooms,
            gates,
            ..Order::default()
        }
    }

    /// What one whose fight in a stage's room was thrown away is told (COMPANIONS.md 9.4):
    /// its creatures are whole again, or others carry the fight on (`goes_on`).
    pub(super) fn again_words(
        &self,
        pack: &ContentPack,
        encounter: &str,
        squad: bool,
        goes_on: bool,
    ) -> Option<String> {
        let room = self.rooms.iter().find(|r| r.encounter == encounter)?;
        let again = order::again(&pack.stages[room.stage].key, squad)?;
        Some(match goes_on {
            true => order::undone(&room.place),
            false => again,
        })
    }

    /// Whether the stage fought in an encounter's room is behind a character.
    pub(super) fn passed(
        &self,
        pack: &ContentPack,
        encounter: &str,
        journey: &control::Journey,
    ) -> bool {
        let room = self.rooms.iter().find(|r| r.encounter == encounter);
        room.is_some_and(|r| journey.passed.contains(&pack.stages[r.stage].trial))
    }

    /// What whoever begins a fight with creatures that came back early is told.
    pub(super) fn bare_words(&self, encounter: &str) -> String {
        let room = self.rooms.iter().find(|r| r.encounter == encounter);
        order::bare_fight(room.map_or(encounter, |r| &r.place))
    }
}

impl Run {
    /// What the order says of a body, from its character's journey as the zone has it now:
    /// asked when the body comes, when a reading moves its journey, and when a pass goes to
    /// the hub or is answered. A body that is no hub's character has no journey, and every
    /// room is open to it.
    pub(super) fn keep_order(&mut self, body: EntityId) {
        let Some(slot) = self.hub_slots.get(&body) else {
            return;
        };
        // The land's gates shut to it: walls to it alone, as its client predicts them.
        let (journey, gates) = (&slot.journey, &self.order.gates);
        let bars = gm_land::gate::shut_bars(gates, &journey.passed, journey.bound);
        self.zone.set_gates(body, bars);
        if self.order.rooms.is_empty() {
            return;
        }
        // A map with doors holds nobody by a line of his own (START.md 5, "Doors"): its
        // doors are everybody's walls, and nothing is called back for anybody.
        if !self.fixed.all.is_empty() {
            self.director.set_order(&mut self.zone, body, 0, 0);
            return;
        }
        let (journey, rooms) = (&slot.journey, &self.order.rooms);
        let shut = rooms::shut_rooms(rooms, &self.pack, &journey.passed, journey.bound)
            .iter()
            .fold(0, |bits, (room, _)| bits | 1 << room);
        // (A pass the hub has not answered yet: the room it is for is not needed again.)
        let waits = journey.bound || self.order.passing.contains_key(&slot.character);
        let needs = rooms::needed_room(rooms, &self.pack, &journey.passed)
            .filter(|_| !waits)
            .map_or(0, |room| 1 << room);
        self.director.set_order(&mut self.zone, body, shut, needs);
    }

    /// Once a second, on land (docs/WORLD.md 16, "A gate that opens by the journey"; review
    /// RV13): a body found outside the zone of the land that every gate of it keeps it in
    /// (`gm_land::gate::keeping`: an unbound one, outside Monastery Valley) went round a gate,
    /// over a wall's end, and is put back at the rest place of that zone nearest to it, and
    /// told the nearest gate's sentence. Out of every zone (the world's edge) is outside. A
    /// body in a zone that keeps it too is left where it is.
    pub(super) fn keep_inside(&mut self) {
        let Some(land) = self.world.land() else {
            return;
        };
        let (zones, gates) = (land.zones(), land.gates());
        if gates.is_empty() {
            return;
        }
        let zone_of = |at: Vec3| land.zone_at(at.x, at.y).map(|z| zones[z.zone].key.as_str());
        let mut back = Vec::new();
        for (id, slot) in self
            .hub_slots
            .iter()
            .filter(|(_, s)| s.ghost_since.is_none())
        {
            let Some(p) = self.zone.player(*id).filter(|p| p.alive) else {
                continue;
            };
            let (j, at) = (&slot.journey, p.mover.mv.origin);
            let keeps = gm_land::gate::keeping(gates, &j.passed, j.bound);
            let here = zone_of(at);
            if keeps.is_empty() || here.is_some_and(|z| keeps.contains(&z)) {
                continue;
            }
            let inside =
                |r: &&crate::world::RestPlace| zone_of(r.middle.extend(at.z)) == Some(keeps[0]);
            let places: Vec<_> = self
                .world
                .rest_places
                .iter()
                .filter(inside)
                .cloned()
                .collect();
            let far = |r: &&crate::world::RestPlace| r.middle.distance(at.truncate());
            let Some(place) = places.iter().min_by(|a, b| far(a).total_cmp(&far(b))) else {
                continue;
            };
            let walled = super::fixtures::walled(&self.world, &self.fixed);
            let (to, yaw) = super::rest::spot_in(&self.zone, &walled, place);
            let near = |g: &&gm_land::gate::Gate| (g.bar.mins + g.bar.maxs).distance(at * 2.0);
            let gate = gates.iter().min_by(|a, b| near(a).total_cmp(&near(b)));
            back.push((*id, to, yaw, gate.map(|g| g.key.clone())));
        }
        for (id, to, yaw, gate) in back {
            info!(entity = id, gate = ?gate, "found beyond a gate shut to it: put back inside");
            self.zone.put_at(id, to, yaw);
            let said = gate.as_deref().and_then(gate_said);
            if let (Some(s), Some(said)) = (self.sessions.get(&id), said) {
                zone_line(s, said);
            }
        }
    }

    /// A pass of `character` goes to the hub, or the hub has answered it. Only a stage's own
    /// trial makes its room one he needs no more: who has a role's trial of a fight and not
    /// the stage's needs that fight again, and is told how soon.
    pub(super) fn passing(&mut self, character: CharacterId, trial: &str, out: bool) {
        if self.pack.stage_of(trial).is_none() {
            return;
        }
        let count = self.order.passing.entry(character).or_default();
        *count = if out {
            *count + 1
        } else {
            count.saturating_sub(1)
        };
        if *count == 0 {
            self.order.passing.remove(&character);
        }
        if let Some(body) = self.body_of(character) {
            self.keep_order(body);
        }
    }

    /// `DirectorEvent::PutBack`: a body was found in a room that is shut to it.
    pub(super) fn directed_put_back(&mut self, human: EntityId, room: usize) {
        info!(human, room, "found in a room that is shut to it: put back");
        self.say_shut(human, room);
    }

    /// `ZoneEvent::Shut`: a blow that landed for nothing, because the room is shut to who
    /// struck it.
    pub(super) fn happened_shut(&mut self, attacker: EntityId, target: EntityId) {
        let (Some(own), Some(other)) = (self.zone.player(attacker), self.zone.player(target))
        else {
            return;
        };
        // (Its room, or the one it stands in: a line holds whoever is beyond it.)
        let there = other.aabb();
        let stands_in = |(i, room): (usize, &rooms::Room)| {
            u32::from(room.boxes.iter().any(|b| there.gap(b) < 0.0)) << i
        };
        let rooms = self.order.rooms.iter().enumerate();
        let of_it = rooms
            .map(stands_in)
            .fold(other.room, |bits, bit| bits | bit);
        let room = own.shut & of_it;
        if room != 0 {
            self.say_shut(attacker, room.trailing_zeros() as usize);
        }
    }

    fn say_shut(&mut self, body: EntityId, room: usize) {
        let (Some(s), Some(slot)) = (self.sessions.get(&body), self.hub_slots.get(&body)) else {
            return;
        };
        let journey = &slot.journey;
        let rooms = &self.order.rooms;
        let shut = rooms::shut_rooms(rooms, &self.pack, &journey.passed, journey.bound);
        let Some((_, first)) = shut.iter().find(|(i, _)| *i == room) else {
            return;
        };
        let now = Instant::now();
        let lately = |at: &Instant| now.duration_since(*at) < SAID_EVERY;
        if !self.order.said.get(&body).is_some_and(lately) {
            self.order.said.insert(body, now);
            zone_line(s, order::shut(&rooms[room].place, &first.key));
        }
    }

    /// The hub did not write a pass: `first`, a stage's trial, comes before it. The verdict
    /// is told as what it is, not passed, and why in a line. (An honest player never hears
    /// this: he was held before the room.)
    pub(super) fn out_of_turn(
        &mut self,
        body: EntityId,
        first: &str,
        card: Option<Box<(control::TrialResult, String, String)>>,
    ) {
        let (Some(s), Some((index, stage))) = (self.sessions.get(&body), self.pack.stage_of(first))
        else {
            return;
        };
        let why = order::out_of_turn(&stage.key);
        if let Some(mut card) = card {
            card.0.passed = false;
            card.0.failure = Some(control::TrialFailure::OutOfTurn { first: index as u8 });
            card.2.clone_from(&why);
            minds::tell_verdict(s, *card, false);
        }
        zone_line(s, why);
    }

    /// `FromZone::Returning`: everybody who stands in a room whose creatures are on their
    /// way back before their time is told so, four times a second at most and only when it
    /// changed (whoever comes in meanwhile is told then).
    pub(super) fn tell_returning(&mut self) {
        let every = (self.zone.rate.hz() / 4).max(1);
        if self.order.rooms.is_empty() || !self.zone.tick.is_multiple_of(every) {
            return;
        }
        let period = self.scheduler.period();
        let mut now: BTreeMap<EntityId, Told> = BTreeMap::new();
        for r in self.director.returning(&self.zone) {
            let base = encounter_base(r.encounter);
            let rooms = &self.order.rooms;
            if let Some(room) = rooms.iter().position(|room| room.encounter == base) {
                now.extend(r.here.iter().map(|&(id, needs)| {
                    let by = if needs { id } else { r.by };
                    (id, (room, r.at, by, r.bare, period))
                }));
            }
        }
        let here = |id: &EntityId| self.sessions.contains_key(id);
        self.order.told.retain(|id, _| here(id));
        self.order.said.retain(|id, _| here(id));
        for (&id, s) in &self.sessions {
            let is = now.get(&id);
            if self.order.told.get(&id) == is {
                continue;
            }
            let news = is.map(|&(room, at, by, bare, _)| {
                let left = gm_core::sim::tick_delta(at, self.zone.tick).max(0) as u32;
                let who = self.sessions.get(&by).filter(|_| by != id);
                info!(human = id, room, by, "its creatures are on their way back");
                control::Returning {
                    stage: self.pack.stages[self.order.rooms[room].stage].key.clone(),
                    in_ms: self.scheduler.wall_ms(left),
                    who: who.map_or_else(String::new, |s| s.name.clone()),
                    bare,
                }
            });
            s.send_control(FromZone::Returning(news));
            match is {
                Some(&told) => self.order.told.insert(id, told),
                None => self.order.told.remove(&id),
            };
        }
    }
}
