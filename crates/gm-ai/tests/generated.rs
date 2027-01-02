//! The generated creatures (docs/CONTENT.md 7.10) stand on no map yet: here each is posted alone on
//! open ground, sees a soldier come, goes to him and strikes him, as a creature of the dungeon's.

mod common;

use common::content;
use glam::Vec3;
use gm_ai::director::{CreatureSpawn, Director};
use gm_core::build::Sheet;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Driver, Input, Spawn, Zone, ZoneEvent};

const HOME: Vec3 = Vec3::new(0.0, 0.0, 24.0);
const POST: Vec3 = Vec3::new(300.0, 0.0, 24.0);

/// The seconds until the creature's first blow lands on a soldier who stands where he is.
fn first_blow(creature: &str) -> Option<f32> {
    let pack = content();
    let world = BoxWorld::floor();
    let spawn = Spawn {
        origin: HOME,
        yaw: 0.0,
        team: 1,
    };
    let mut zone = Zone::new(common::RATE, 1, vec![spawn], pack.clone());
    let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
    let me = zone.add_body(sheet, HOME, 0.0, Driver::Mind);
    let post = CreatureSpawn {
        creature: creature.into(),
        encounter: "yard".into(),
        origin: POST,
        yaw: 180.0,
    };
    let mut director = Director::new(&mut zone, &world, "nowhere", &[HOME], &[post], 1);
    let foe = director.creatures_of(&zone, "yard")[0].0;
    (1..=common::RATE.ms_to_ticks(20_000)).find_map(|tick| {
        zone.drive(me, Input::default());
        director.pre_step(&mut zone, &world);
        zone.step(&world);
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        director.post_step(&mut zone, &world, &events);
        let struck = |e: &ZoneEvent| matches!(e, ZoneEvent::Hit { attacker, target, .. } if (*attacker, *target) == (foe, me));
        events
            .iter()
            .any(struck)
            .then(|| tick as f32 / common::RATE.ms_to_ticks(1000) as f32)
    })
}

#[test]
fn each_comes_for_a_soldier_and_strikes_him() {
    for creature in ["ogre", "skeleton", "goblin", "ghoul"] {
        let after = first_blow(creature);
        println!("{creature}: its first blow after {after:?} s");
        assert!(
            after.is_some(),
            "{creature}: no blow of its in twenty seconds"
        );
    }
}
