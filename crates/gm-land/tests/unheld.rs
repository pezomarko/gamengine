//! A tile the land lists and the world does not hold (docs/WORLD.md 4; review RW1, F6, the
//! architect's decision of 2026-12-24): a sweep that reaches it is stopped at its side, as by
//! a wall, so a body does not fall off a tile that has not come and a bolt does not fly
//! through a hill that is on its way. A place the land does not list is open, as the land's
//! end has always been.
//!
//! The land here: tiles (0, 0) and (1, 0) held; (2, 0), (0, 1), (1, 1) and (2, 1) listed and
//! not held; nothing listed south of row 0 or west of column 0.

mod common;

use common::{HULLS, Hills, rolling};
use glam::Vec3;
use gm_core::collide::DIST_EPSILON;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::{Ground, LandWorld, make};

const SIDE: f32 = 8192.0;
const HELD: [[i32; 2]; 2] = [[0, 0], [1, 0]];
const LISTED: [[i32; 2]; 6] = [[0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1]];

/// Gentle land about 600 units up, with a house near the held tiles' north edge.
fn held() -> LandWorld {
    let hills = Hills {
        seed: 9,
        period: 8192,
        octaves: 2,
        relief: 120,
        middle: 600,
    };
    let ground = rolling(&HELD, 8192, 128, hills);
    let house = make::block([3000.0, 8000.0], [200.0, 100.0], 0.0, 300.0, 900.0).unwrap();
    LandWorld::new(ground, vec![house]).unwrap()
}

/// The same world, told the tiles its land lists.
fn told() -> LandWorld {
    held().with_listed(LISTED)
}

fn floor(w: &LandWorld, x: f32, y: f32) -> f32 {
    w.ground().height_at(x, y).unwrap()
}

fn walk(w: &LandWorld, st: &mut PlayerState, yaw: f32, secs: f32, dt: f32) {
    let input = MoveInput {
        yaw,
        forward: 1.0,
        ..Default::default()
    };
    for _ in 0..(secs / dt) as usize {
        player_move(w, &MoveVars::QUAKE, st, &input, dt);
    }
}

#[test]
fn a_body_walking_toward_a_tile_that_has_not_come_stops_at_its_side_and_walks_back() {
    let w = told();
    assert_eq!(w.ground().unheld(), [[2, 0], [0, 1], [1, 1], [2, 1]]);
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        // East, toward (2, 0), and north, toward (1, 1): held at the tile's side, its box
        // against it, standing on the ground; then back the way it came, at its full speed.
        for (yaw, from, axis, side) in [
            (0.0f32, [2.0 * SIDE - 300.0, 3000.0], 0usize, 2.0 * SIDE),
            (90.0, [12_000.0, SIDE - 300.0], 1, SIDE),
        ] {
            let top = floor(&w, from[0], from[1]);
            let mut st = PlayerState::new(Vec3::new(from[0], from[1], top + 40.0));
            walk(&w, &mut st, yaw, 0.5, dt);
            walk(&w, &mut st, yaw, 2.0, dt);
            let at = st.origin;
            let gap = side - 16.0 - at[axis];
            assert!(
                (0.0..=0.1).contains(&gap),
                "dt {dt}, yaw {yaw}: stopped {gap} from the side: {st:?}"
            );
            let ground = floor(&w, at.x.min(2.0 * SIDE), at.y.min(SIDE));
            assert!((at.z - 24.0 - ground).abs() < 2.0, "standing: {st:?}");
            assert_eq!(w.point_contents(Hull::Player, at), Contents::Empty);
            walk(&w, &mut st, yaw + 180.0, 1.0, dt);
            let back = at[axis] - st.origin[axis];
            assert!(
                back > 250.0,
                "dt {dt}, yaw {yaw}: walked back {back}: {st:?}"
            );
        }
        // Along the side at a slant: it slides, as along a wall.
        let mut st = PlayerState::new(Vec3::new(
            2.0 * SIDE - 100.0,
            3000.0,
            floor(&w, 2.0 * SIDE - 100.0, 3000.0) + 40.0,
        ));
        walk(&w, &mut st, 45.0, 3.0, dt);
        assert!(st.origin.x <= 2.0 * SIDE - 16.0, "{st:?}");
        assert!(st.origin.y > 3000.0 + 400.0, "slid north: {st:?}");
    }
}

#[test]
fn a_bolt_a_long_ray_and_a_look_from_above_stop_at_the_side_of_a_tile_that_has_not_come() {
    let w = told();
    let wall = 2.0 * SIDE;
    let z = floor(&w, wall - 500.0, 3000.0) + 200.0;
    // A bolt east: stopped `DIST_EPSILON` before the side, which it names as a wall facing
    // west; a body's box stops with its face there.
    for (hull, reach) in [
        (Hull::Point, 0.0f32),
        (Hull::Player, 16.0),
        (Hull::Crouch, 16.0),
    ] {
        let start = Vec3::new(wall - 500.0, 3000.0, z);
        let t = w.trace(hull, start, start + Vec3::X * 2000.0);
        assert!(t.hit() && !t.start_solid, "{hull:?}: {t:?}");
        assert_eq!(t.end.x, wall - reach - DIST_EPSILON, "{hull:?}");
        assert_eq!(t.plane_normal, Vec3::NEG_X, "{hull:?}");
        assert_eq!(t.plane_dist, -(wall - reach), "{hull:?}");
        assert_eq!(w.point_contents(hull, t.end), Contents::Empty);
        // From the stop, away and along the side: free. Into it again: no way.
        assert!(!w.trace(hull, t.end, t.end - Vec3::X * 50.0).hit());
        assert!(!w.trace(hull, t.end, t.end + Vec3::Y * 50.0).hit());
        assert_eq!(w.trace(hull, t.end, t.end + Vec3::X * 50.0).fraction, 0.0);
    }
    // A sight line of 6,144 units at a slant, north-east from the first tile: it ends at
    // the north side of the held land, x where the line crosses y = 8,192.
    let eye = Vec3::new(2000.0, 6000.0, 1500.0);
    let to = eye + Vec3::new(4000.0, 4663.0, 0.0);
    let t = w.trace(Hull::Point, eye, to);
    assert!(t.hit() && t.plane_normal == Vec3::NEG_Y, "{t:?}");
    assert!((t.end.y - (SIDE - DIST_EPSILON)).abs() < 1e-3, "{t:?}");
    assert!((t.end.x - (2000.0 + 4000.0 * 2192.0 / 4663.0)).abs() < 0.1);
    // A look down from high over the held land into the tile north of it: its side, at
    // that height; the tile stands at every height.
    let high = Vec3::new(5000.0, 7000.0, 60_000.0);
    let t = w.trace(Hull::Point, high, Vec3::new(5000.0, 9000.0, 500.0));
    assert!(t.hit() && t.plane_normal == Vec3::NEG_Y, "{t:?}");
    assert!(t.end.z > 24_000.0, "{t:?}");
    for z in [-90_000.0f32, 0.0, 700.0, 90_000.0] {
        let over = Vec3::new(SIDE + 100.0, SIDE + 100.0, z);
        assert_eq!(w.point_contents(Hull::Point, over), Contents::Solid, "{z}");
    }
    // A sweep that starts in such a tile starts in solid, as in a wall.
    let within = Vec3::new(wall + 300.0, 3000.0, z);
    let t = w.trace(Hull::Player, within, within + Vec3::X * 100.0);
    assert!(t.start_solid && t.all_solid && t.fraction == 1.0, "{t:?}");
    let t = w.trace(Hull::Player, within, within - Vec3::X * 600.0);
    assert!(t.start_solid && !t.all_solid, "{t:?}");
}

#[test]
fn nothing_passes_between_two_tiles_that_have_not_come_or_under_the_side_of_one() {
    let w = told();
    // Exactly along the line the tiles (0, 1) and (1, 1) share, x = 8,192, from the held
    // land northward: a point on a line two solids share is in them.
    let start = Vec3::new(SIDE, SIDE - 400.0, 2000.0);
    let t = w.trace(Hull::Point, start, start + Vec3::Y * 2000.0);
    assert!(t.hit(), "{t:?}");
    assert_eq!(t.end.y, SIDE - DIST_EPSILON);
    assert_eq!(
        w.point_contents(Hull::Point, Vec3::new(SIDE, SIDE + 50.0, 2000.0)),
        Contents::Solid
    );
    // Exactly on the side of (2, 0), over the ground: open, as on a wall's face, and a
    // sweep along it is free; under the ground there: the ground's, not a seam.
    let wall = 2.0 * SIDE;
    let top = floor(&w, wall - 1.0, 3000.0);
    let on = Vec3::new(wall, 3000.0, top + 50.0);
    assert_eq!(w.point_contents(Hull::Point, on), Contents::Empty);
    assert!(!w.trace(Hull::Point, on, on + Vec3::Y * 300.0).hit());
    let under = Vec3::new(wall, 3000.0, top - 50.0);
    assert_eq!(w.point_contents(Hull::Point, under), Contents::Solid);
    let t = w.trace(Hull::Point, on, under - Vec3::Z * 500.0);
    assert!(
        t.hit() && t.end.z > top,
        "stopped by the ground on the line: {t:?}"
    );
    // Through the corner where the held land, (2, 0) and the two tiles north of them meet:
    // a body does not pass, at any slant.
    for (dx, dy) in [(1.0f32, 1.0f32), (1.0, 0.4), (0.4, 1.0)] {
        let start = Vec3::new(wall - 300.0 * dx, SIDE - 300.0 * dy, top + 400.0);
        let t = w.trace(Hull::Player, start, start + Vec3::new(dx, dy, 0.0) * 900.0);
        assert!(t.hit(), "{dx} {dy}: {t:?}");
        assert!(
            t.end.x < wall - 15.9 && t.end.y < SIDE - 15.9,
            "{dx} {dy}: {t:?}"
        );
    }
}

#[test]
fn the_land_s_end_is_open_as_before_and_the_held_land_answers_to_the_bit() {
    let (w, before) = (told(), held());
    // South of row 0 and west of column 0 the land lists nothing: a body walks off its end
    // and falls, as it always did, and a bolt flies on.
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        let (mut a, mut b) = (
            PlayerState::new(Vec3::new(200.0, 3000.0, floor(&w, 200.0, 3000.0) + 40.0)),
            PlayerState::new(Vec3::new(200.0, 3000.0, floor(&w, 200.0, 3000.0) + 40.0)),
        );
        walk(&w, &mut a, 180.0, 3.0, dt);
        walk(&before, &mut b, 180.0, 3.0, dt);
        assert!(a.origin.x < -300.0 && a.origin.z < -500.0, "fell: {a:?}");
        assert_eq!(
            a.origin.to_array().map(f32::to_bits),
            b.origin.to_array().map(f32::to_bits)
        );
    }
    let bolt = Vec3::new(3000.0, 300.0, 1000.0);
    assert!(!w.trace(Hull::Point, bolt, bolt - Vec3::Y * 3000.0).hit());
    for at in [
        Vec3::new(-50.0, 3000.0, 100.0),
        Vec3::new(3000.0, -50.0, 100.0),
    ] {
        assert_eq!(w.point_contents(Hull::Player, at), Contents::Empty);
    }
    // A point exactly on the land's west end, under its ground: open, as a face (WORLD.md 4).
    let on = Vec3::new(0.0, 3000.0, floor(&w, 0.0, 3000.0) - 50.0);
    assert_eq!(w.point_contents(Hull::Point, on), Contents::Empty);
    // Every sweep that keeps a body's reach from the tiles that have not come is answered
    // as by the world that was told nothing, to the bit; those across the land's end too.
    let mut rng = Rng::new(41);
    let (mut sweeps, mut hits) = (0u32, 0u32);
    for hull in HULLS {
        for n in 0..4000 {
            let (x, y) = (
                rng.range_f32(-600.0, 2.0 * SIDE - 700.0),
                rng.range_f32(-600.0, SIDE - 700.0),
            );
            let ground = before.ground().height_at(x, y).unwrap_or(600.0);
            let start = Vec3::new(x, y, ground + rng.range_f32(-10.0, 300.0));
            let reach = [8.0, 600.0, 120.0][n % 3];
            let to = start
                + Vec3::new(
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach * 0.3),
                );
            let (a, b) = (w.trace(hull, start, to), before.trace(hull, start, to));
            sweeps += 1;
            hits += u32::from(a.hit());
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "{hull:?} {start} {to}");
            assert_eq!(a.fraction.to_bits(), b.fraction.to_bits());
            assert_eq!(
                a.end.to_array().map(f32::to_bits),
                b.end.to_array().map(f32::to_bits)
            );
            assert_eq!(
                w.point_contents(hull, a.end),
                before.point_contents(hull, a.end)
            );
        }
    }
    println!("{sweeps} sweeps, {hits} stopped, the same to the bit");
    assert!(hits > 2000, "{hits}");
    // A world that holds every tile its land lists is the world that was told nothing.
    let all = held().with_listed(HELD);
    assert!(all.ground().unheld().is_empty());
    assert_eq!(all.ground(), before.ground());
    // And what is listed where a tile is held, twice, or past the land's reach, is nothing.
    let odd = held().with_listed([[0, 0], [2, 0], [2, 0], [600, 0], [i32::MAX, i32::MIN]]);
    assert_eq!(odd.ground().unheld(), [[2, 0]]);
}

#[test]
fn a_sweep_far_past_the_tiles_that_have_not_come_returns() {
    // As for the ground (review RW1, F3): the tiles looked for are those the land lists.
    let w = told();
    let start = Vec3::new(3000.0, 3000.0, 2000.0);
    for far in [1e9f32, f32::MAX, f32::INFINITY, f32::NAN] {
        for to in [
            Vec3::new(far, 3000.0, 2000.0),
            Vec3::new(-far, far, 2000.0),
            Vec3::new(far, far, -far),
        ] {
            let begun = std::time::Instant::now();
            for hull in HULLS {
                let _ = (w.trace(hull, start, to), w.trace(hull, to, start));
                let _ = w.point_contents(hull, to);
            }
            assert!(begun.elapsed().as_secs_f64() < 5.0, "{far} {to}");
        }
    }
    let t = w.trace(Hull::Point, start, Vec3::new(1e9, 3000.0, 2000.0));
    assert_eq!(t.end.x, 2.0 * SIDE - DIST_EPSILON, "{t:?}");
}

#[test]
fn a_bare_ground_told_its_land_s_tiles_answers_as_the_world_does() {
    let (w, told) = (told(), held().ground().clone().with_listed(LISTED));
    let mut rng = Rng::new(43);
    let mut hits = 0u32;
    for hull in HULLS {
        for _ in 0..1500 {
            // About the held land's north-east corner, where three unheld tiles meet it,
            // clear of the house.
            let (x, y) = (
                rng.range_f32(15_000.0, 17_500.0),
                rng.range_f32(7000.0, 9300.0),
            );
            let ground: &Ground = w.ground();
            let z = ground.height_at(x, y).unwrap_or(600.0) + rng.range_f32(-10.0, 200.0);
            let start = Vec3::new(x, y, z);
            let to = start
                + Vec3::new(
                    rng.range_f32(-900.0, 900.0),
                    rng.range_f32(-900.0, 900.0),
                    rng.range_f32(-200.0, 60.0),
                );
            let (a, b) = (w.trace(hull, start, to), told.trace(hull, start, to));
            hits += u32::from(a.hit());
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "{hull:?} {start} {to}");
            assert_eq!(w.point_contents(hull, to), told.point_contents(hull, to));
        }
    }
    assert!(hits > 500, "{hits}");
}
