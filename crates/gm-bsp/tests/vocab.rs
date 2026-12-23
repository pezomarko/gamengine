//! The map vocabulary against the pinned compiler (docs/BUILDING.md, "Maps"): the committed
//! `assets/maps/built/vocab.bsp` is `gm-tools map gen-vocab` compiled, one of everything a
//! generator can write. These tests say what each helper becomes in a compiled map; a new
//! compiler that changes any of it fails here and not in a town.

use std::path::PathBuf;

use glam::Vec3;
use gm_bsp::{Bsp, When};
use gm_core::trace::{CollisionWorld, Contents, Hull};

fn load() -> Bsp {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps/built/vocab.bsp");
    Bsp::load(&path)
        .expect("vocab.bsp must exist; run gm-tools map build assets/maps/src/vocab.map")
}

/// The row of props of `crates/gm-tools/src/vocab.rs`: the n-th stands here, its box 48
/// wide and deep and 64 high.
fn row(n: f32) -> Vec3 {
    Vec3::new(-320.0 + 160.0 * n, 160.0, 0.0)
}

fn contents(bsp: &Bsp, p: Vec3) -> [Contents; 3] {
    [Hull::Point, Hull::Player, Hull::Crouch].map(|h| bsp.point_contents(h, p))
}

/// The baked light on the floor at `p`, summed over its channels.
fn floor_light(bsp: &Bsp, p: Vec3) -> f32 {
    let at = Vec3::new(p.x, p.y, 0.0);
    bsp.light_point(at + Vec3::Z * 4.0, at - Vec3::Z * 4.0)
        .expect("the floor is lit")
        .iter()
        .sum()
}

#[test]
fn brush_entities_of_the_vocabulary_are_the_world() {
    let bsp = load();
    assert_eq!(
        bsp.models.len(),
        1,
        "func_detail* brushes merge into the world"
    );
    assert!(bsp.has_crouch_hull());
    // The compiler keeps none of them as entities: what is left is the vocabulary's points.
    assert!(
        bsp.entities
            .iter()
            .all(|e| !e.classname().starts_with("func_"))
    );
}

#[test]
fn a_collider_is_solid_to_what_its_kind_says() {
    let bsp = load();
    use Contents::{Empty, Solid};
    let middle = Vec3::Z * 32.0;
    // Shadowed and plain: bodies, crouched bodies and projectiles. Clip: bodies only.
    // Shadow only: nothing.
    assert_eq!(
        contents(&bsp, row(0.0) + middle),
        [Solid, Solid, Solid],
        "barrel"
    );
    assert_eq!(
        contents(&bsp, row(1.0) + middle),
        [Solid, Solid, Solid],
        "crate"
    );
    assert_eq!(
        contents(&bsp, row(2.0) + middle),
        [Empty, Solid, Solid],
        "fence"
    );
    assert_eq!(
        contents(&bsp, row(3.0) + middle),
        [Empty, Empty, Empty],
        "banner"
    );
    // Between two props there is room to walk, and nothing floats above one.
    assert_eq!(contents(&bsp, row(0.5) + middle), [Empty, Empty, Empty]);
    assert_eq!(
        bsp.point_contents(Hull::Point, row(0.0) + Vec3::Z * 72.0),
        Empty
    );
    // A body stands on a solid prop: its feet come to rest on the box's top.
    let top = bsp.trace(Hull::Player, row(1.0) + Vec3::Z * 200.0, row(1.0));
    assert!(
        (top.end.z - (64.0 + 24.0)).abs() < 1.0,
        "rests at {}",
        top.end.z
    );
}

#[test]
fn a_turned_collider_is_turned() {
    let bsp = load();
    // The cart: 96 long and 48 wide, turned 30 degrees about its foot.
    let cart = row(4.5) + Vec3::Z * 24.0;
    let (sin, cos) = 30f32.to_radians().sin_cos();
    let local = |x: f32, y: f32| cart + Vec3::new(x * cos - y * sin, x * sin + y * cos, 0.0);
    // Inside the turned box, and outside the same box left unturned.
    assert_eq!(
        bsp.point_contents(Hull::Point, local(40.0, 20.0)),
        Contents::Solid
    );
    assert_eq!(
        bsp.point_contents(Hull::Point, local(-40.0, -20.0)),
        Contents::Solid
    );
    // Inside the unturned box, outside the turned one.
    assert_eq!(
        bsp.point_contents(Hull::Point, cart + Vec3::new(40.0, -20.0, 0.0)),
        Contents::Empty
    );
    assert_eq!(
        bsp.point_contents(Hull::Point, local(0.0, 30.0)),
        Contents::Empty
    );
    assert_eq!(
        bsp.point_contents(Hull::Point, local(54.0, 0.0)),
        Contents::Empty
    );
}

#[test]
fn a_shadow_is_baked_by_the_kinds_that_cast_one() {
    let bsp = load();
    // The sun shines along yaw 38: a box's shadow lies to its north-east.
    let (sin, cos) = 38f32.to_radians().sin_cos();
    let along = Vec3::new(cos, sin, 0.0);
    for (n, name, casts) in [
        (0.0, "barrel (shadowed)", true),
        (1.0, "crate (plain)", false),
        (2.0, "fence (clip)", false),
        (3.0, "banner (shadow only)", true),
    ] {
        let (shade, sun) = (
            floor_light(&bsp, row(n) + along * 44.0),
            floor_light(&bsp, row(n) - along * 64.0),
        );
        if casts {
            assert!(
                shade < sun * 0.7,
                "{name}: {shade} in its shadow, {sun} in the sun"
            );
        } else {
            assert!(
                shade > sun * 0.9,
                "{name}: {shade} where no shadow is, {sun} in the sun"
            );
        }
    }
    // No collider leaves a hole in the floor: the floor under each is still a lit face.
    for n in [0.0, 1.0, 2.0, 3.0] {
        let p = row(n);
        assert!(
            bsp.light_point(p + Vec3::Z * 4.0, p - Vec3::Z * 4.0)
                .is_some()
        );
    }
}

#[test]
fn a_roof_is_a_prism_and_a_flight_of_steps_is_walked_up() {
    let bsp = load();
    let solid = |x: f32, y: f32, z: f32| bsp.point_contents(Hull::Point, Vec3::new(x, y, z));
    // The roof whose ridge runs along x (at y 480, z 240, eaves at 160 over y 384..576).
    assert_eq!(
        solid(-300.0, 480.0, 230.0),
        Contents::Solid,
        "under the ridge"
    );
    assert_eq!(
        solid(-300.0, 400.0, 230.0),
        Contents::Empty,
        "over the eaves"
    );
    assert_eq!(solid(-300.0, 400.0, 166.0), Contents::Solid, "in the eaves");
    // The roof whose ridge runs along y (at x -16).
    assert_eq!(solid(-16.0, 480.0, 230.0), Contents::Solid);
    assert_eq!(solid(-100.0, 480.0, 230.0), Contents::Empty);
    // Six steps of 16 up to the platform at 96, each 32 deep, along x and along y.
    let floor = |x: f32, y: f32| {
        let from = Vec3::new(x, y, 300.0);
        bsp.trace(Hull::Point, from, from - Vec3::Z * 400.0).end.z
    };
    for i in 0..6 {
        let want = 16.0 * (i + 1) as f32;
        let along_x = floor(256.0 + (i as f32 + 0.5) * 32.0, -520.0);
        let along_y = floor(528.0, -240.0 - (i as f32 + 0.5) * 32.0);
        assert!(
            (along_x - want).abs() < 0.1,
            "step {i} along x is at {along_x}"
        );
        assert!(
            (along_y - want).abs() < 0.1,
            "step {i} along y is at {along_y}"
        );
    }
    assert!((floor(528.0, -520.0) - 96.0).abs() < 0.1);
}

#[test]
fn the_entities_come_back_as_they_were_written() {
    let bsp = load();
    let props = bsp.props();
    assert_eq!(props.len(), 9);
    assert_eq!(
        (props[0].model.as_str(), props[0].origin),
        ("barrel", row(0.0))
    );
    assert_eq!((props[4].model.as_str(), props[4].yaw), ("cart", 30.0));
    assert_eq!(props[5].when, Some(When::Locked("arena".into())));
    assert_eq!(props[6].when, Some(When::Open("arena".into())));
    assert_eq!(
        (props[5].origin, props[5].yaw),
        (props[6].origin, props[6].yaw)
    );
    assert!(props[7].detail && props[7].scale == 1.5);

    let air = bsp.atmosphere();
    assert!(air.sky.is_some() && air.fog.is_some());
    let sun = air.sun.expect("the court has a sun");
    assert!(sun.towards.x < 0.0 && sun.towards.y < 0.0 && sun.towards.z > 0.7);

    assert_eq!(bsp.signs()[0].text, "sign.dungeon");
    assert_eq!(bsp.travels()[0].to, "dungeon");
    assert_eq!(
        bsp.camera("title").unwrap().drift,
        Some((Vec3::new(0.0, -200.0, 70.0), 40.0))
    );
    assert_eq!(bsp.camera("creation").unwrap().pitch, 4.0);
    assert_eq!(bsp.stages()[0].name, "creation");
    assert_eq!(bsp.flames().len(), 1);
    // What the journey's readers take from the same lump: the keys are there for them.
    let first = bsp
        .entities
        .iter()
        .filter(|e| e.classname() == "gm_spawn" && e.get("first") == Some("1"))
        .count();
    assert_eq!(first, 1);
    let yard = bsp
        .entities
        .iter()
        .find(|e| e.classname() == "gm_area" && e.get("key") == Some("yard"))
        .expect("the practice ground");
    assert_eq!(yard.get("practice"), Some("1"));
    assert_eq!(yard.vec3("size"), Some(Vec3::new(1200.0, 192.0, 256.0)));
    assert_eq!(bsp.points("gm_altar").len(), 1);
    assert_eq!(bsp.points("gm_rack").len(), 1);
    assert_eq!(
        bsp.entities
            .iter()
            .filter(|e| e.classname() == "gm_goal")
            .count(),
        3
    );
}
