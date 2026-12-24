//! A boss and a squad without its commander (COMPANIONS.md 9.1): the Warden was fighting
//! the squad before the player had reached his chamber.

mod common;

use common::content;
use glam::Vec3;
use gm_ai::companion::Order;
use gm_ai::director::{CompanionSpec, CreatureSpawn, Director};
use gm_core::build::Sheet;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Driver, Input, Spawn, Zone, ZoneEvent, buttons};
use gm_core::vocab::EntityId;

const BOSS: Vec3 = Vec3::new(700.0, 0.0, 24.0);
/// Behind the wall, out of the Warden's view; his companion is put where he sees it.
const HIDDEN: Vec3 = Vec3::new(0.0, 700.0, 24.0);
const IN_VIEW: Vec3 = Vec3::new(0.0, 0.0, 24.0);

struct Scene {
    world: BoxWorld,
    zone: Zone,
    director: Director,
    commander: EntityId,
    companion: EntityId,
    boss: EntityId,
}

impl Scene {
    fn new() -> Scene {
        let pack = content();
        let mut world = BoxWorld::floor();
        // The line from the hidden place to the Warden is shut, the other is open.
        world.push(
            Vec3::new(-400.0, 400.0, 0.0),
            Vec3::new(900.0, 432.0, 300.0),
        );
        let spawn = Spawn {
            origin: HIDDEN,
            yaw: 0.0,
            team: 1,
        };
        let mut zone = Zone::new(common::RATE, 1, vec![spawn], pack.clone());
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
        let commander = zone.add_body(sheet, HIDDEN, 0.0, Driver::Mind);
        let post = CreatureSpawn {
            creature: "warden".into(),
            encounter: "warden".into(),
            origin: BOSS,
            yaw: 180.0,
        };
        let mut director = Director::new(&mut zone, &world, "dungeon", &[HIDDEN], &[post], 1);
        let spec = CompanionSpec {
            name: "tank".into(),
            build: pack.build("ironclad").unwrap().clone(),
            recruit: true,
            hire: None,
        };
        let companion = director
            .add_companion(&mut zone, &world, commander, spec)
            .unwrap();
        zone.player_mut(companion).unwrap().mover.mv.origin = IN_VIEW;
        let boss = director.creatures_of(&zone, "warden")[0].0;
        Scene {
            world,
            zone,
            director,
            commander,
            companion,
            boss,
        }
    }

    fn run(&mut self, secs: u32, buttons: u16) {
        for _ in 0..secs * common::RATE.hz() {
            let input = Input {
                buttons,
                ..Input::default()
            };
            self.zone.drive(self.commander, input);
            self.director.pre_step(&mut self.zone, &self.world);
            self.zone.step(&self.world);
            let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
            self.director
                .post_step(&mut self.zone, &self.world, &events);
        }
    }

    fn roused(&self) -> bool {
        self.director.creature_target(self.boss).is_some()
    }
}

#[test]
fn a_boss_does_not_open_on_a_squad_whose_commander_it_has_not_seen() {
    let mut s = Scene::new();
    s.run(1, 0);
    assert!(!s.roused(), "roused by a companion alone");
    // The same place with its commander in the Warden's view.
    let mut s = Scene::new();
    s.zone.player_mut(s.commander).unwrap().mover.mv.origin = IN_VIEW + Vec3::Y * 100.0;
    s.run(1, 0);
    assert!(s.roused(), "he sees the commander");
}

#[test]
fn a_companion_ordered_onto_a_boss_is_seen_by_it() {
    let mut s = Scene::new();
    s.run(1, buttons::COMMAND);
    s.zone.player_mut(s.companion).unwrap().mover.mv.origin = IN_VIEW;
    let order = Order::Attack(s.boss);
    s.director
        .order(&s.zone, s.commander, 1, order, &|_| true)
        .expect("an order from the stance");
    s.run(1, 0);
    assert!(s.roused(), "an order opens the fight");
}
