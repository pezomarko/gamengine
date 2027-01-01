//! The people at their posts (docs/WORLD.md 16, "A person who stands at his post", TB-293):
//! a still person turns to the player before him at a man's pace and back to his post's way
//! when the player has gone; a dummy, still and no person, faces its post whoever comes.

mod common;

use common::rooms::{Scene, at};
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
