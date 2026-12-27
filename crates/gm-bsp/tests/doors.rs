//! The Dungeon's way out is a door wherever somebody stands who wants to go out by it
//! (CLIENT.md 4.7; B-20, 2026-12-25: at the bars at the head of the entrance's stairs nothing
//! answered), and nowhere else. The map says so by its mark alone.

use std::path::PathBuf;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::trace::{CollisionWorld, Contents, Hull};

fn load(map: &str) -> Bsp {
    let built = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps/built");
    Bsp::load(&built.join(format!("{map}.bsp"))).expect("the map is built")
}

#[test]
fn the_dungeons_stairs_are_a_door_up_to_the_bars() {
    let bsp = load("dungeon");
    let mark = bsp.goals().into_iter().find(|g| g.key == "to:town");
    let mark = mark.expect("the way out is marked").origin;
    let at = |feet: Vec3| bsp.door_at(feet).map(|d| d.to);
    assert_eq!(at(mark), Some("town".into()));
    // Up the stairs: away from the room the mark stands in, wherever a body has room.
    let areas = bsp.areas();
    let room = areas.iter().find(|a| a.contains(mark + Vec3::Z * 8.0));
    let out = (mark - room.expect("the mark is in a place").centre()) * Vec3::new(1.0, 1.0, 0.0);
    let up = Vec3::Z * -Hull::Player.mins().z;
    let mut furthest = 0.0;
    for k in 0..80 {
        let along = mark + out.normalize() * (k as f32 * 8.0);
        let free = (-10..50).map(|z| along + Vec3::Z * (z as f32 * 4.0));
        let mut free = free.filter(|p| {
            let solid = |p: Vec3| bsp.point_contents(Hull::Player, p + up) == Contents::Solid;
            !solid(*p) && solid(*p - Vec3::Z * 8.0)
        });
        let Some(feet) = free.next() else {
            break;
        };
        assert_eq!(at(feet), Some("town".into()), "at {feet}");
        furthest = (feet - mark).truncate().length();
    }
    assert!(furthest > 200.0, "up to the bars: {furthest}");
    // Not where one arrives, nor in the first fight.
    for e in bsp.entities.iter().filter(|e| e.classname() == "gm_spawn") {
        assert_eq!(at(e.origin().unwrap() - up), None);
    }
    for g in bsp.goals().iter().filter(|g| g.key != "to:town") {
        assert_eq!(at(g.origin), None, "{}", g.key);
    }
}

#[test]
fn the_towns_gates_are_as_wide_as_the_map_says() {
    let bsp = load("town");
    for gate in bsp.travels() {
        let at = |off: f32| bsp.door_at(gate.origin - Vec3::X * off).map(|d| d.to);
        assert_eq!(at(gate.radius - 1.0).as_deref(), Some(gate.to.as_str()));
        assert_eq!(at(gate.radius + 1.0), None);
    }
}
