//! Land against the hull tracer on the same ground: the test room's floor, the fold at the
//! ramp's foot, the ramp, the ridge at its top and the platform (assets/maps/src/test_room.map)
//! are land too, and where the room is nothing else (between its walls, the ramp's sides and
//! the ceiling) the two must answer alike.

mod common;

use std::path::Path;

use common::{HULLS, test_room_as_land};
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::collide::DIST_EPSILON;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};

fn room() -> Bsp {
    let map = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    Bsp::load(Path::new(map)).expect("the committed test room")
}

/// Where the box of `hull` meets nothing of the room but its floor, fold, ramp, ridge and
/// platform: inside the walls (x 256), the ramp's sides (y -192 and -64) and the ceiling
/// (192), two units clear of each.
fn region(hull: Hull) -> (Vec3, Vec3) {
    let (lo, hi) = (hull.mins(), hull.maxs());
    (
        Vec3::new(-254.0 - lo.x, -190.0 - lo.y, -60.0),
        Vec3::new(254.0 - hi.x, -66.0 - hi.y, 190.0 - hi.z),
    )
}

fn inside(rng: &mut Rng, (lo, hi): (Vec3, Vec3)) -> Vec3 {
    Vec3::new(
        rng.range_f32(lo.x, hi.x),
        rng.range_f32(lo.y, hi.y),
        rng.range_f32(lo.z, hi.z),
    )
}

/// Whether a plane passes within `tol` of `DIST_EPSILON` behind a point: it is one of the
/// faces the point was stopped against.
fn against(normal: Vec3, dist: f32, p: Vec3, tol: f32) -> bool {
    (normal.dot(p) - dist - DIST_EPSILON).abs() < tol
}

#[test]
fn land_traces_as_the_hull_tracer_on_the_same_ground() {
    let (bsp, land) = (room(), test_room_as_land());
    let mut rng = Rng::new(10);
    let mut counts = std::collections::BTreeMap::new();
    let mut count = |what: &'static str| *counts.entry(what).or_insert(0u32) += 1;
    let (mut worst_end, mut worst_crease) = (0.0f32, 0.0f32);
    for hull in HULLS {
        for _ in 0..20_000 {
            let start = inside(&mut rng, region(hull));
            let end = if rng.below(4) == 0 {
                start // a point test
            } else {
                inside(&mut rng, region(hull))
            };
            let (b, l) = (bsp.trace(hull, start, end), land.trace(hull, start, end));
            assert_eq!(
                b.start_solid, l.start_solid,
                "{hull:?} {start} {end}\n{b:?}\n{l:?}"
            );
            if l.start_solid {
                count("started in the ground");
                // The hull tracer gives fraction 1 and the requested end unless its tree
                // finds a later hit after the sweep leaves the ground; land always does.
                assert_eq!((l.fraction, l.end), (1.0, end));
                if b.fraction == 1.0 && b.end == end {
                    count("  of them, the same fraction and end");
                }
                if b.all_solid == l.all_solid {
                    count("  of them, the same all_solid");
                }
                continue;
            }
            assert_eq!(b.hit(), l.hit(), "{hull:?} {start} {end}\n{b:?}\n{l:?}");
            if !l.hit() {
                count("met nothing");
                assert_eq!(b, l);
                continue;
            }
            count("stopped");
            let apart = (b.end - l.end).length();
            if (b.plane_normal - l.plane_normal).length() < 1e-5 {
                count("  of them, the same plane");
                worst_end = worst_end.max(apart);
                assert!(apart < 2e-3, "{hull:?} {start} {end}\n{b:?}\n{l:?}");
                assert!((b.fraction - l.fraction).abs() < 1e-4, "{b:?}\n{l:?}");
                assert!((b.plane_dist - l.plane_dist).abs() < 1e-3, "{b:?}\n{l:?}");
            } else {
                // At a crease the hull tracer's tree may name a face the box does not touch
                // there (the ramp's plane carried past the ridge's line), or name one face
                // and stop the box in front of the other: land's end is in front of the
                // plane it names, each end is open in both worlds, and they are close.
                count("  of them, another face at a crease");
                worst_crease = worst_crease.max(apart);
                assert!(apart < 0.1, "{hull:?} {start} {end}\n{b:?}\n{l:?}");
                assert!(against(l.plane_normal, l.plane_dist, l.end, 1e-3), "{l:?}");
                if !against(b.plane_normal, b.plane_dist, b.end, 1e-3) {
                    count("  of them, the hull tracer's end not in front of its plane");
                }
                for p in [b.end, l.end] {
                    assert_eq!(bsp.point_contents(hull, p), Contents::Empty, "{b:?}\n{l:?}");
                    assert_eq!(
                        land.point_contents(hull, p),
                        Contents::Empty,
                        "{b:?}\n{l:?}"
                    );
                }
            }
        }
    }
    println!(
        "{counts:#?}\nlargest difference of an end: {worst_end:.6} units on the same plane, \
         {worst_crease:.6} at a crease"
    );
    assert!(counts["stopped"] > 10_000, "{counts:?}");
}

#[test]
fn a_point_is_in_the_ground_on_land_where_it_is_in_the_room() {
    let (bsp, land) = (room(), test_room_as_land());
    let mut rng = Rng::new(11);
    let mut solid = 0;
    for hull in HULLS {
        for _ in 0..20_000 {
            let p = inside(&mut rng, region(hull));
            let b = bsp.point_contents(hull, p);
            assert_eq!(b, land.point_contents(hull, p), "{hull:?} {p}");
            solid += u32::from(b == Contents::Solid);
        }
    }
    assert!(solid > 10_000, "{solid}");
}

/// Two bodies driven alike, one in the room and one on land: how far apart they get.
fn walk_both(
    bsp: &Bsp,
    land: &impl CollisionWorld,
    from: Vec3,
    inputs: &[(MoveInput, usize)],
    dt: f32,
) -> f32 {
    let (mut a, mut b) = (PlayerState::new(from), PlayerState::new(from));
    let mut worst = 0.0f32;
    for &(input, ticks) in inputs {
        for _ in 0..ticks {
            player_move(bsp, &MoveVars::QUAKE, &mut a, &input, dt);
            player_move(land, &MoveVars::QUAKE, &mut b, &input, dt);
            worst = worst.max((a.origin - b.origin).length());
            assert_eq!(a.on_ground, b.on_ground, "{a:?}\n{b:?}");
            assert!((a.velocity - b.velocity).length() < 0.05, "{a:?}\n{b:?}");
        }
    }
    worst
}

#[test]
fn a_body_walks_the_land_as_it_walks_the_room() {
    // gm-core's own movement, ticked alike in both: up through the fold, the ramp and over
    // the ridge onto the platform; back, off the ridge, down the ramp and through the fold;
    // across the ramp at a slant; a run and a stop (the friction is doubled on both, since
    // its edge test starts in the floor); jumping up the ramp; at 64 and 20 ticks a second.
    // Every walk stays inside the walls, which the land does not have.
    let (bsp, land) = (room(), test_room_as_land());
    let go = |yaw: f32, jump: bool| MoveInput {
        yaw,
        forward: 1.0,
        jump,
        ..Default::default()
    };
    let idle = MoveInput::default();
    let mut worst = Vec::new();
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        let s = |seconds: f32| (seconds / dt) as usize;
        let walks: [(Vec3, Vec<(MoveInput, usize)>); 5] = [
            (
                Vec3::new(-230.0, -128.0, 40.0),
                vec![(idle, s(0.5)), (go(0.0, false), s(1.3))],
            ),
            (
                Vec3::new(230.0, -128.0, 100.0),
                vec![(idle, s(0.5)), (go(180.0, false), s(1.3))],
            ),
            (
                Vec3::new(-150.0, -160.0, 40.0),
                vec![(idle, s(0.5)), (go(10.0, false), s(1.15))],
            ),
            (
                Vec3::new(-220.0, -128.0, 40.0),
                vec![(idle, s(0.5)), (go(0.0, false), s(0.4)), (idle, s(1.0))],
            ),
            (
                Vec3::new(-230.0, -128.0, 40.0),
                vec![(idle, s(0.5)), (go(0.0, true), s(1.2))],
            ),
        ];
        for (from, inputs) in walks {
            worst.push(walk_both(&bsp, &land, from, &inputs, dt));
        }
    }
    println!("largest distance between the two bodies, a walk each: {worst:?}");
    assert!(worst.iter().all(|&w| w < 0.01), "{worst:?}");
}

#[test]
fn the_box_sweep_of_gm_core_is_not_the_hull_tracer_at_a_slant() {
    // The rule land keeps is the hull tracer's: the end lies DIST_EPSILON from the plane
    // (gm-bsp/src/trace.rs:85-91). gm-core's box sweep pulls back DIST_EPSILON of length along
    // the sweep instead (gm-core/src/collide.rs:98-103): the same for a sweep straight into
    // a face, closer to the face at a slant.
    let (bsp, land) = (room(), test_room_as_land());
    let floor = gm_core::collide::BoxWorld::floor();
    let (start, end) = (
        Vec3::new(-176.0, -128.0, 40.0),
        Vec3::new(-136.0, -128.0, 0.0),
    );
    let [b, l, f]: [Trace; 3] = [
        bsp.trace(Hull::Player, start, end),
        land.trace(Hull::Player, start, end),
        floor.trace(Hull::Player, start, end),
    ];
    assert!((b.end.z - (24.0 + DIST_EPSILON)).abs() < 1e-5, "{b:?}");
    assert!((l.end.z - (24.0 + DIST_EPSILON)).abs() < 1e-5, "{l:?}");
    assert!(
        (f.end.z - (24.0 + DIST_EPSILON / 2f32.sqrt())).abs() < 1e-5,
        "{f:?}"
    );
}
