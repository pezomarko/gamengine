//! A corridor of three rooms after a camp, for the tests of the dungeon's order and its
//! lines: who is where, who strikes whom, and what the director says of it.

use glam::Vec3;
use gm_ai::director::{CompanionSpec, CreatureSpawn, Director, DirectorEvent};
use gm_ai::{EncounterState, Room};
use gm_core::build::Sheet;
use gm_core::collide::{Aabb, BoxWorld};
use gm_core::sim::{Driver, HitKind, Input, Spawn, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

use super::content;

/// The rooms, each from its first x to its last; between them a stretch that is nobody's.
pub const GATE: (f32, f32) = (400.0, 1000.0);
pub const HALL: (f32, f32) = (1200.0, 1800.0);
pub const KEEP: (f32, f32) = (2000.0, 3000.0);
/// As bits, in the order `set_rooms` is given them.
pub const G: u32 = 1;
pub const H: u32 = 2;
pub const K: u32 = 4;
pub const CAMP: Vec3 = Vec3::new(0.0, 0.0, 24.0);

pub fn at(x: f32) -> Vec3 {
    Vec3::new(x, 0.0, 24.0)
}

/// The room of an encounter, from one x to another.
pub fn room(encounter: &str, (from, to): (f32, f32)) -> Room {
    Room {
        encounter: encounter.into(),
        boxes: vec![Aabb::new(
            Vec3::new(from, -400.0, 0.0),
            Vec3::new(to, 400.0, 256.0),
        )],
        stage: encounter.into(),
    }
}

pub struct Scene {
    pub rate: TickRate,
    pub world: BoxWorld,
    pub zone: Zone,
    pub director: Director,
    /// What the simulation and the director said since the last look.
    pub events: Vec<ZoneEvent>,
    pub news: Vec<DirectorEvent>,
}

impl Scene {
    pub fn new(rate: TickRate, posts: &[(&str, &str, f32)]) -> Scene {
        let pack = content();
        let world = BoxWorld::floor();
        let spawn = Spawn {
            origin: CAMP,
            yaw: 0.0,
            team: 1,
        };
        let mut zone = Zone::new(rate, 1, vec![spawn], pack);
        let posts: Vec<CreatureSpawn> = posts
            .iter()
            .map(|&(creature, encounter, x)| CreatureSpawn {
                creature: creature.into(),
                encounter: encounter.into(),
                origin: at(x),
                yaw: 180.0,
            })
            .collect();
        let mut director = Director::new(&mut zone, &world, "dungeon", &[CAMP], &posts, 1);
        let rooms = vec![room("gate", GATE), room("hall", HALL), room("warden", KEEP)];
        director.set_rooms(&mut zone, rooms);
        director.events.clear();
        Scene {
            rate,
            world,
            zone,
            director,
            events: Vec::new(),
            news: Vec::new(),
        }
    }

    /// A human at `x`, with what the order says of it.
    pub fn human(&mut self, x: f32, shut: u32, needs: u32) -> EntityId {
        let build = self.zone.content.build("blade").unwrap().clone();
        let sheet = Sheet::new(build, &self.zone.content, 1);
        let id = self.zone.add_body(sheet, at(x), 0.0, Driver::Mind);
        self.director.set_order(&mut self.zone, id, shut, needs);
        id
    }

    /// Two of the lent squad for a human: a shield and a healer.
    pub fn squad(&mut self, commander: EntityId) -> Vec<EntityId> {
        ["ironclad", "mender"]
            .into_iter()
            .map(|preset| {
                let spec = CompanionSpec {
                    name: preset.into(),
                    build: self.zone.content.build(preset).unwrap().clone(),
                    recruit: true,
                    hire: None,
                };
                self.director
                    .add_companion(&mut self.zone, &self.world, commander, spec)
                    .unwrap()
            })
            .collect()
    }

    pub fn step(&mut self, inputs: &[(EntityId, Input)]) {
        for (id, input) in inputs {
            self.zone.drive(*id, *input);
        }
        self.director.pre_step(&mut self.zone, &self.world);
        self.zone.step(&self.world);
        let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
        self.settle(events);
    }

    /// The director's part of a tick, over `events`.
    pub fn settle(&mut self, events: Vec<ZoneEvent>) {
        self.director
            .post_step(&mut self.zone, &self.world, &events);
        self.events.extend(events);
        self.news.append(&mut self.director.events);
    }

    pub fn run(&mut self, secs: f32, inputs: &[(EntityId, Input)]) {
        for _ in 0..(secs * self.rate.hz() as f32).round() as u32 {
            self.step(inputs);
        }
    }

    pub fn x(&self, id: EntityId) -> f32 {
        self.zone.player(id).unwrap().mover.mv.origin.x
    }

    pub fn health(&self, id: EntityId) -> i32 {
        self.zone.player(id).unwrap().health
    }

    pub fn stand(&mut self, id: EntityId, x: f32) {
        self.zone.player_mut(id).unwrap().mover.mv.origin = at(x);
    }

    pub fn stands(&self, encounter: &str) -> bool {
        !self.director.creatures_of(&self.zone, encounter).is_empty()
    }

    /// `by` strikes everybody of an encounter once.
    pub fn strike(&mut self, by: EntityId, encounter: &str) -> Vec<(EntityId, i32)> {
        let hit = |&(target, _): &(EntityId, i32)| ZoneEvent::Hit {
            attacker: by,
            target,
            amount: 50,
            kind: HitKind::Melee,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
        };
        let living = self.director.creatures_of(&self.zone, encounter);
        self.settle(living.iter().map(hit).collect());
        living
    }

    /// `by` fells everybody of an encounter with one blow each.
    pub fn fell(&mut self, by: EntityId, encounter: &str) {
        for (id, _) in self.strike(by, encounter) {
            let p = self.zone.player_mut(id).unwrap();
            (p.alive, p.health) = (false, 0);
        }
        self.settle(Vec::new());
        assert!(!self.stands(encounter), "{encounter} is down");
    }

    /// Seconds until an encounter stands again, `None` if it does not within `most`.
    pub fn back_after(&mut self, encounter: &str, most: f32) -> Option<f32> {
        let hz = self.rate.hz();
        for tick in 0..(most * hz as f32) as u32 {
            if self.stands(encounter) {
                return Some(tick as f32 / hz as f32);
            }
            self.step(&[]);
        }
        None
    }

    pub fn loot(&self) -> usize {
        let paid = |e: &&DirectorEvent| matches!(e, DirectorEvent::Loot { .. });
        self.news.iter().filter(paid).count()
    }

    pub fn clears(&self, encounter: &str) -> usize {
        let cleared = |e: &&DirectorEvent| {
            matches!(e, DirectorEvent::Encounter { name, state: EncounterState::Cleared { .. }, .. }
                if name == encounter)
        };
        self.news.iter().filter(cleared).count()
    }
}

pub fn forward(buttons: u16, ability: u8) -> Input {
    Input {
        forward: 1.0,
        buttons,
        ability,
        ..Input::default()
    }
}
