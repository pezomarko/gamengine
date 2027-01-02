//! The people at their posts (docs/WORLD.md 16, "A person who stands at his post", TB-293):
//! a still person turns to the player before him at a man's pace and back to his post's way
//! when the player has gone; a dummy, still and no person, faces its post whoever comes. And
//! one who walks round his stops (TB-295, "A person who walks").

mod common;

use common::rooms::{CAMP, Scene, at};
use glam::{Vec2, Vec3};
use gm_ai::director::{CreatureSpawn, Director, DirectorEvent, LandGrid, Stop};
use gm_core::collide::BoxWorld;
use gm_core::sim::{Input, Spawn, Zone, ZoneEvent, anim};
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

fn stop(at: Vec3, yaw: f32, secs: u16) -> Stop {
    Stop {
        at,
        yaw: Some(yaw),
        secs: Some(secs),
    }
}

/// TB-295: the porter given a round of two stops walks it as a man walks. He stands his time
/// at his post, walks to the next stop at a walk, stands his time there facing its way, and
/// walks back; a player before him on his way stops him, and he turns to her; gone, she
/// leaves him to walk on. Nobody is told of a fight.
#[test]
fn a_person_walks_round_his_stops() {
    let hz = RATE.hz();
    let mut scene = Scene::new(
        RATE,
        &[("porter", "porter", 100.0), ("dummy", "dummies", -300.0)],
    );
    let person = scene.director.creatures_of(&scene.zone, "porter")[0].0;
    let round = vec![stop(at(100.0), 270.0, 1), stop(at(600.0), 90.0, 2)];
    let (zone, world) = (&scene.zone, &scene.world);
    scene.director.walk_rounds(zone, world, vec![(0, round)]);
    let x = |scene: &Scene| scene.x(person);
    scene.run(0.5, &[]);
    assert!(
        (x(&scene) - 100.0).abs() < 2.0,
        "at his post: {}",
        x(&scene)
    );
    // His second is up: he walks east, at a walk.
    scene.run(1.0, &[]);
    let (mut last, mut most) = (x(&scene), 0.0_f32);
    for _ in 0..5 * hz {
        scene.step(&[]);
        most = most.max((x(&scene) - last) * hz as f32);
        last = x(&scene);
    }
    assert!((250.0..500.0).contains(&last), "on his way: {last}");
    assert!(most < 60.0, "at a walk: {most} units a second");
    // At the second stop he stands his two seconds, turned to its way.
    let mut t = 0;
    while x(&scene) < 600.0 - 24.0 && t < 20 * hz {
        scene.step(&[]);
        t += 1;
    }
    // (What carries him on as he stops, a few units, is over in half a second.)
    scene.run(0.5, &[]);
    let there = x(&scene);
    scene.run(1.0, &[]);
    assert!(
        (x(&scene) - there).abs() < 2.0,
        "standing: {} from {there}",
        x(&scene)
    );
    assert!(
        apart(yaw(&scene, person), 90.0) < 1.0,
        "facing the stop's way"
    );
    // On his way back a player steps up beside him: he stops and turns to her.
    scene.run(1.5, &[]);
    assert!(x(&scene) < there - 20.0, "walking back: {}", x(&scene));
    let player = scene.human(2500.0, 0, 0);
    let p = scene.zone.player(person).unwrap().mover.mv.origin;
    scene.zone.player_mut(player).unwrap().mover.mv.origin = p + Vec3::new(-60.0, 100.0, 0.0);
    scene.run(0.25, &[]);
    let stopped = x(&scene);
    scene.run(1.0, &[]);
    assert!(
        (x(&scene) - stopped).abs() < 3.0,
        "stopped: {} from {stopped}",
        x(&scene)
    );
    let to_her = 100.0_f32.atan2(-60.0).to_degrees();
    assert!(apart(yaw(&scene, person), to_her) < 2.0, "turned to her");
    // She goes: he walks on.
    scene.stand(player, 2500.0);
    scene.run(2.0, &[]);
    assert!(x(&scene) < stopped - 40.0, "walking on: {}", x(&scene));
    let told = |e: &DirectorEvent| matches!(e, DirectorEvent::Encounter { .. });
    assert!(!scene.news.iter().any(told), "nobody is told of a fight");
}

/// TB-295: on land a round's ground is held for the minds (a circle round the post out to the
/// farthest stop and a margin), and he walks it to his second stop.
#[test]
fn a_round_on_land_has_its_ground_held() {
    use gm_land::{Ground, LandWorld, Tile};
    // Two by two level tiles of 4,096 units.
    let tiles = (0..4)
        .map(|i| Tile::from_fn([i % 2, i / 2], 4096, 64, |_, _| 256).unwrap())
        .collect();
    let world = LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap();
    let world: &'static LandWorld = Box::leak(Box::new(world));
    let ground = |p: Vec2| world.ground_at(p.x, p.y).unwrap().height;
    let post = Vec2::new(2048.0, 2048.0);
    let far = post + Vec2::new(600.0, 0.0);
    let on = |p: Vec2| p.extend(ground(p) + 40.0);
    let mut zone = Zone::new(RATE, 1, vec![], common::content());
    let height = |x: f32, y: f32| world.ground_at(x, y).map(|g| g.height);
    let grid = LandGrid::new(4096, Vec::new(), Box::new(height)).unwrap();
    let spawn = CreatureSpawn {
        creature: "porter".into(),
        encounter: "porter".into(),
        origin: on(post),
        yaw: 0.0,
    };
    let mut director = Director::on_land(&mut zone, world, "people", grid, &[spawn], 7);
    let before = director.land().unwrap().held().0;
    let round = vec![stop(on(post), 0.0, 1), stop(on(far), 0.0, 60)];
    director.walk_rounds(&zone, world, vec![(0, round)]);
    let held = director.land().unwrap().held().0;
    assert!(
        held > before,
        "the round's ground: {before} tiles, then {held}"
    );
    let person = director.creatures_of(&zone, "porter")[0].0;
    let hz = RATE.hz();
    let mut t = 0;
    let at = |zone: &Zone| zone.player(person).unwrap().mover.mv.origin.truncate();
    while (at(&zone) - far).length() > 24.0 && t < 30 * hz {
        director.pre_step(&mut zone, world);
        zone.step(world);
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        director.post_step(&mut zone, world, &events);
        t += 1;
    }
    assert!(
        (at(&zone) - far).length() <= 24.0,
        "at his second stop: {}",
        at(&zone)
    );
}

/// TB-339: a person posted seated (the land's `pose` `sit`) is held seated from the first
/// tick on the seat under his post (a bench's top, 18 units over the floor: neither floating
/// nor sunk), faces his post's way whoever comes, and walks nowhere though he has a round.
#[test]
fn a_person_posed_sits_on_a_bench_and_stays() {
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(64.0, -48.0, 0.0), Vec3::new(136.0, 48.0, 18.0));
    let spawn = Spawn {
        origin: CAMP,
        yaw: 0.0,
        team: 1,
    };
    let mut zone = Zone::new(RATE, 1, vec![spawn], common::content());
    let post = CreatureSpawn {
        creature: "porter".into(),
        encounter: "porter".into(),
        origin: Vec3::new(100.0, 0.0, 80.0),
        yaw: 180.0,
    };
    let director = Director::new(&mut zone, &world, "dungeon", &[CAMP], &[post], 1);
    let mut scene = Scene {
        rate: RATE,
        world,
        zone,
        director,
        events: Vec::new(),
        news: Vec::new(),
    };
    let person = scene.director.creatures_of(&scene.zone, "porter")[0].0;
    scene.director.pose_posts(&scene.zone, vec![(0, anim::SIT)]);
    let round = vec![stop(at(100.0), 180.0, 1), stop(at(600.0), 0.0, 1)];
    let (zone, world) = (&scene.zone, &scene.world);
    scene.director.walk_rounds(zone, world, vec![(0, round)]);
    scene.step(&[]);
    let p = scene.zone.player(person).unwrap();
    assert_eq!(p.staged, Some(anim::SIT), "seated from the first tick");
    let seat = p.mover.mv.origin;
    assert!(
        (seat.z - (18.0 + 24.0)).abs() < 0.1,
        "on the bench's top: {seat}"
    );
    let player = scene.human(160.0, 0, 0);
    scene.run(5.0, &[]);
    let p = scene.zone.player(person).unwrap();
    assert_eq!(p.staged, Some(anim::SIT));
    assert_eq!(p.mover.mv.origin, seat, "walks nowhere");
    assert_eq!(p.mover.yaw, 180.0, "turned to nobody");
    assert!(scene.zone.player(player).is_some());
}
