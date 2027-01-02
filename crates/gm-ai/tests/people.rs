//! The people at their posts (docs/WORLD.md 16, "A person who stands at his post", TB-293):
//! a still person turns to the player before him at a man's pace and back to his post's way
//! when the player has gone; a dummy, still and no person, faces its post whoever comes.

mod common;

use common::rooms::{CAMP, Scene, at};
use gm_ai::director::{CreatureSpawn, Director};
use gm_core::collide::BoxWorld;
use gm_core::sim::{Input, Spawn, Zone, anim};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

const RATE: TickRate = TickRate::COMBAT;

fn yaw(scene: &Scene, id: EntityId) -> f32 {
    scene.zone.player(id).unwrap().mover.yaw
}

/// The angle between two yaws, in degrees, 0 to 180.
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

#[test]
fn a_person_turns_to_the_player_before_him_and_back() {
    // The porter at x 100 and a dummy at x 150, both facing their posts' way (180: away
    // from where the player will stand), in the stretch before the first room.
    let mut scene = Scene::new(
        RATE,
        &[("porter", "porter", 100.0), ("dummy", "dummies", 150.0)],
    );
    let person = scene.director.creatures_of(&scene.zone, "porter")[0].0;
    let dummy = scene.director.creatures_of(&scene.zone, "dummies")[0].0;
    let player = scene.human(2500.0, 0, 0);
    scene.run(0.5, &[]);
    assert_eq!(yaw(&scene, person), 180.0, "nobody near: his post's way");
    // The player comes to stand before him, within the reach `E` speaks at (160).
    scene.stand(player, 200.0);
    scene.step(&[]);
    let first = apart(yaw(&scene, person), 180.0);
    let most = 180.0 / RATE.hz() as f32;
    assert!(
        first > 0.0 && first <= most + 1e-3,
        "a man's pace: {first} of {most}"
    );
    scene.run(1.1, &[]);
    assert!(
        apart(yaw(&scene, person), 0.0) < 0.5,
        "turned to him: {}",
        yaw(&scene, person)
    );
    assert_eq!(yaw(&scene, dummy), 180.0, "a dummy turns to nobody");
    // A second player, nearer (90 units the other side), does not take him away from the
    // first while the first stays within reach.
    let second = scene.human(10.0, 0, 0);
    assert_eq!(scene.zone.player(second).unwrap().mover.mv.origin, at(10.0));
    scene.run(0.5, &[]);
    assert!(
        apart(yaw(&scene, person), 0.0) < 0.5,
        "the one he faces first"
    );
    // Both gone: back to his post's way.
    scene.stand(player, 2500.0);
    scene.stand(second, 2600.0);
    scene.run(1.1, &[]);
    assert!(
        apart(yaw(&scene, person), 180.0) < 0.5,
        "back: {}",
        yaw(&scene, person)
    );
}

/// A person whose row kneels (the sacristan's, TB-291; here the porter's, a person `main`
/// has) is on his knees from the first tick, held so by the zone: the stance every client
/// is sent is the kneel (`staged`), he turns to nobody, stands on the floor at his post as a
/// standing body does however long the zone runs, and a player cannot walk through him.
#[test]
fn a_person_who_kneels_is_held_on_his_knees() {
    let mut pack = common::content();
    let row = pack.creatures.iter_mut().find(|c| c.key == "porter");
    row.expect("the porter").kneels = true;
    pack.validate(RATE).expect("a still npc may kneel");
    let mut wrong = pack.clone();
    let row = wrong.creatures.iter_mut().find(|c| c.key == "dummy");
    row.expect("the dummy").kneels = true;
    let refused = wrong.validate(RATE).expect_err("a dummy is no person");
    assert!(refused.to_string().contains("only a still npc kneels"));
    let world = BoxWorld::floor();
    let spawn = Spawn {
        origin: CAMP,
        yaw: 0.0,
        team: 1,
    };
    let mut zone = Zone::new(RATE, 1, vec![spawn], pack);
    let post = |creature: &str, x: f32| CreatureSpawn {
        creature: creature.into(),
        encounter: creature.into(),
        origin: at(x),
        yaw: 180.0,
    };
    let posts = [post("porter", 100.0), post("dummy", -300.0)];
    let director = Director::new(&mut zone, &world, "dungeon", &[CAMP], &posts, 1);
    let mut scene = Scene {
        rate: RATE,
        world,
        zone,
        director,
        events: Vec::new(),
        news: Vec::new(),
    };
    let person = scene.director.creatures_of(&scene.zone, "porter")[0].0;
    let dummy = scene.director.creatures_of(&scene.zone, "dummy")[0].0;
    scene.step(&[]);
    let p = scene.zone.player(person).unwrap();
    assert_eq!(
        p.staged,
        Some(anim::KNEEL),
        "on his knees from the first tick"
    );
    let origin = p.mover.mv.origin;
    let floor = scene.zone.player(dummy).unwrap().mover.mv.origin.z;
    assert_eq!(origin.z, floor, "on the floor, as the dummy stands on it");
    // A player walks at him from before him: he does not turn, and stops the player.
    let player = scene.human(300.0, 0, 0);
    let walk = Input {
        forward: 1.0,
        yaw: 180.0,
        ..Input::default()
    };
    scene.run(2.0, &[(player, walk)]);
    let x = scene.x(player);
    assert!(
        x > 120.0 && x < 160.0,
        "walked up to him and not through: {x}"
    );
    assert_eq!(yaw(&scene, person), 180.0, "turned to nobody");
    // A minute on: as he was.
    scene.run(60.0, &[]);
    let p = scene.zone.player(person).unwrap();
    assert_eq!(p.staged, Some(anim::KNEEL));
    assert_eq!((p.mover.mv.origin, p.mover.yaw), (origin, 180.0));
}
