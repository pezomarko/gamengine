//! The hull tracer's contract on land (docs/WORLD.md 4), a point at a time.

mod common;

use common::{HULLS, Hills, depth, highest_under, rolling};
use glam::Vec3;
use gm_core::collide::DIST_EPSILON;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};
use gm_land::{Ground, Tile};

const DT: f32 = 1.0 / 64.0;

fn one(tile: Tile) -> Ground {
    Ground::new(vec![tile]).unwrap()
}

/// Level ground `z` units high.
fn flat(z: i32) -> Ground {
    one(Tile::flat([0, 0], 8192, 128, z * 4).unwrap())
}

/// Ground rising `rise` units a unit east.
fn slope(rise: f64) -> Ground {
    one(Tile::from_fn([0, 0], 8192, 128, |x, _| (x as f64 * rise * 4.0) as i32).unwrap())
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

fn hills() -> Ground {
    rolling(
        &[[0, 0], [1, 0], [0, 1], [1, 1]],
        8192,
        128,
        Hills {
            seed: 5,
            period: 4096,
            octaves: 4,
            relief: 1500,
            middle: 2000,
        },
    )
}

/// A sweep from somewhere over the hills (the box clear of the ground under all of it) to
/// somewhere within `reach`.
fn sweep_over(g: &Ground, rng: &mut Rng, hull: Hull, reach: f32) -> (Vec3, Vec3) {
    let x = rng.range_f32(500.0, 15_800.0);
    let y = rng.range_f32(500.0, 15_800.0);
    let (lo, hi) = (hull.mins(), hull.maxs());
    let top = highest_under(
        g,
        f64::from(x + lo.x),
        f64::from(y + lo.y),
        f64::from(x + hi.x),
        f64::from(y + hi.y),
    )
    .unwrap() as f32;
    let start = Vec3::new(x, y, top - lo.z + rng.range_f32(0.5, 300.0));
    let to = start
        + Vec3::new(
            rng.range_f32(-reach, reach),
            rng.range_f32(-reach, reach),
            rng.range_f32(-reach, reach * 0.5),
        );
    (start, to)
}

#[test]
fn on_flat_ground_a_hit_stops_dist_epsilon_over_it() {
    let g = flat(100);
    for hull in HULLS {
        let rest = 100.0 - hull.mins().z;
        let at = |z| Vec3::new(1000.3, 2000.7, z);
        let t = g.trace(hull, at(300.0), at(0.0));
        assert_eq!(t.end, at(rest + DIST_EPSILON), "{hull:?}");
        assert!(close(
            t.fraction,
            (300.0 - rest - DIST_EPSILON) / 300.0,
            1e-6
        ));
        assert_eq!((t.plane_normal, t.plane_dist), (Vec3::Z, rest), "{hull:?}");
        assert!(!t.start_solid && !t.all_solid && t.contents == Contents::Empty);
        // At an angle the end is DIST_EPSILON over the plane, not DIST_EPSILON back along
        // the sweep: the hull tracer's rule (gm-bsp/src/trace.rs:85-91).
        let t = g.trace(
            hull,
            Vec3::new(1000.0, 2000.0, rest + 26.0),
            Vec3::new(1100.0, 2000.0, rest - 74.0),
        );
        assert_eq!(t.fraction, (26.0 - DIST_EPSILON) / 100.0, "{hull:?}");
        assert_eq!(
            t.end,
            Vec3::new(1000.0 + 26.0 - DIST_EPSILON, 2000.0, rest + DIST_EPSILON),
            "{hull:?}"
        );
        // Grazing: the same rule, so a body sliding along stays DIST_EPSILON over it.
        let t = g.trace(
            hull,
            Vec3::new(1000.0, 2000.0, rest + 1.0),
            Vec3::new(2000.0, 2000.0, rest - 1.0),
        );
        assert_eq!(t.end.z, rest + DIST_EPSILON, "{hull:?}");
        // An end exactly on the plane is open; a start on it moving in stops at once.
        let t = g.trace(hull, at(300.0), at(rest));
        assert!(!t.hit() && t.end == at(rest), "{t:?}");
        let t = g.trace(hull, at(rest), at(rest - 1.0));
        assert_eq!(
            (t.fraction, t.end, t.plane_normal),
            (0.0, at(rest), Vec3::Z)
        );
    }
}

#[test]
fn a_hit_ends_dist_epsilon_in_front_of_a_unit_plane_along_the_sweep() {
    let g = hills();
    let mut rng = Rng::new(1);
    let (mut hits, mut backed) = (0, 0);
    for hull in HULLS {
        for _ in 0..3000 {
            let (start, to) = sweep_over(&g, &mut rng, hull, 400.0);
            let t = g.trace(hull, start, to);
            assert!((0.0..=1.0).contains(&t.fraction), "{t:?}");
            assert!(!t.start_solid, "{start} {t:?}");
            if !t.hit() {
                assert_eq!((t.end, t.plane_normal), (to, Vec3::ZERO));
                continue;
            }
            hits += 1;
            assert!(close(t.plane_normal.length(), 1.0, 1e-6), "{t:?}");
            let on_line = start + (to - start) * t.fraction;
            assert!((t.end - on_line).length() < 2e-3, "{t:?} {on_line}");
            let over = t.plane_normal.dot(t.end) - t.plane_dist;
            if close(over, DIST_EPSILON, 2e-3) {
                continue;
            }
            // Backed up because the end was in the ground at another plane: farther away.
            assert!(over > DIST_EPSILON, "{start} {to} {t:?}: {over}");
            backed += 1;
        }
    }
    assert!(hits > 3000, "{hits}");
    println!("{hits} hits, {backed} backed up");
}

#[test]
fn a_box_swept_down_stops_where_it_first_touches_the_ground() {
    // Boxes swept exactly: dropped anywhere, a box stops where the highest ground under its
    // footprint (the oracle's, which knows no planes) meets its bottom.
    let g = hills();
    let mut rng = Rng::new(2);
    let mut worst = 0.0f64;
    for hull in HULLS {
        for _ in 0..2000 {
            let (x, y) = (
                rng.range_f32(300.0, 16_000.0),
                rng.range_f32(300.0, 16_000.0),
            );
            let t = g.trace(hull, Vec3::new(x, y, 4000.0), Vec3::new(x, y, -4000.0));
            assert!(t.hit(), "{x} {y}");
            let touch = t.end.z - DIST_EPSILON / t.plane_normal.z + hull.mins().z;
            let (lo, hi) = (
                Vec3::new(x, y, 0.0) + hull.mins(),
                Vec3::new(x, y, 0.0) + hull.maxs(),
            );
            let top =
                highest_under(&g, lo.x as f64, lo.y as f64, hi.x as f64, hi.y as f64).unwrap();
            worst = worst.max((f64::from(touch) - top).abs());
        }
    }
    assert!(worst < 2e-3, "{worst}");
    println!("largest difference from the oracle: {worst:.6} units");
}

#[test]
fn the_crouch_is_the_standing_body_on_the_same_feet() {
    // The ground is under the box, so only the box's feet and footprint meet it: the
    // crouched and the standing body sweep alike, to the bit.
    let g = hills();
    let mut rng = Rng::new(3);
    for _ in 0..3000 {
        let (start, to) = sweep_over(&g, &mut rng, Hull::Player, 300.0);
        assert_eq!(
            g.trace(Hull::Crouch, start, to),
            g.trace(Hull::Player, start, to)
        );
        assert_eq!(
            g.point_contents(Hull::Crouch, to),
            g.point_contents(Hull::Player, to)
        );
    }
    assert_eq!(Hull::Crouch.mins(), Hull::Player.mins());
}

#[test]
fn a_walkable_slope_holds_a_body_and_a_steeper_one_does_not() {
    // 1 in 2 (normal z 0.894) is a floor; 5 in 4 (0.625) is under 0.7, a wall to the mover.
    for (rise, floor) in [(0.5, true), (1.25, false)] {
        let g = slope(rise);
        let x = 4000.0;
        let ground = (x * rise) as f32;
        let t = g.trace(
            Hull::Player,
            Vec3::new(x as f32, 3000.0, ground + 200.0),
            Vec3::new(x as f32, 3000.0, ground - 200.0),
        );
        let z = 1.0 / (1.0 + rise * rise).sqrt();
        assert!(close(t.plane_normal.z, z as f32, 1e-6), "{t:?}");
        let mut st = PlayerState::new(t.end);
        for _ in 0..64 {
            player_move(&g, &MoveVars::QUAKE, &mut st, &MoveInput::default(), DT);
        }
        if floor {
            assert!(
                st.on_ground && (st.origin - t.end).length() < 0.05,
                "{st:?}"
            );
        } else {
            assert!(!st.on_ground, "{st:?}");
            assert!(st.origin.x < x as f32 - 100.0, "did not slide down: {st:?}");
            assert!(depth(&g, Hull::Player, st.origin, 1e-3) < 1e-3, "{st:?}");
        }
    }
}

#[test]
fn at_a_crease_the_normal_is_one_of_its_faces_the_same_every_time() {
    // A ridge along y at x = 4096 (a cell line): 1 in 4 up from the west, down to the east;
    // and a fold, the same turned over.
    let ridge =
        one(Tile::from_fn([0, 0], 8192, 128, |x, _| (8192 - (x - 4096).abs()) as i32).unwrap());
    let fold = one(Tile::from_fn([0, 0], 8192, 128, |x, _| (x - 4096).abs() as i32).unwrap());
    let west = Vec3::new(-0.25, 0.0, 1.0).normalize();
    let east = Vec3::new(0.25, 0.0, 1.0).normalize();
    let face = |n: Vec3| (n - west).length() < 1e-6 || (n - east).length() < 1e-6;
    for (g, hull) in [
        (&ridge, Hull::Point),
        (&fold, Hull::Point),
        (&fold, Hull::Player),
    ] {
        let mut seen = Vec::new();
        for (from, y) in [(3000.0, 1000.0), (5000.0, 1000.25), (2500.0, 7000.5)] {
            let t = g.trace(
                hull,
                Vec3::new(4096.0, y, from),
                Vec3::new(4096.0, y, -100.0),
            );
            assert!(face(t.plane_normal), "{hull:?}: {t:?}");
            // Asked again, the same answer to the bit.
            assert_eq!(
                g.trace(
                    hull,
                    Vec3::new(4096.0, y, from),
                    Vec3::new(4096.0, y, -100.0)
                ),
                t
            );
            seen.push(t.plane_normal);
        }
        println!("{hull:?}: {seen:?}");
    }
    // A box on a ridge rests on the ridge's line: the face of their sum there is level, a
    // floor, as the hull tracer's clip hull has it (its bevel).
    let t = ridge.trace(
        Hull::Player,
        Vec3::new(4096.0, 1000.0, 3000.0),
        Vec3::new(4096.0, 1000.0, -100.0),
    );
    assert_eq!(t.plane_normal, Vec3::Z);
    assert_eq!(t.end.z, 2048.0 + 24.0 + DIST_EPSILON);
    // A peak where six triangles meet: a point on it gets one of the six.
    let mut q = vec![0; 9];
    q[4] = 4 * 64;
    let peak = one(Tile::new([0, 0], 256, 128, &q).unwrap());
    let t = peak.trace(
        Hull::Point,
        Vec3::new(128.0, 128.0, 500.0),
        Vec3::new(128.0, 128.0, -1.0),
    );
    let tile = &peak.tiles()[0];
    let faces: Vec<Vec3> = (0..2)
        .flat_map(|j| (0..2).flat_map(move |i| [(i, j, false), (i, j, true)]))
        .map(|(i, j, u)| tile.normal(i, j, u))
        .collect();
    assert!(
        faces.iter().any(|f| (*f - t.plane_normal).length() < 1e-6),
        "{t:?}"
    );
    assert!(
        close(t.end.z, 64.0 + DIST_EPSILON / t.plane_normal.z, 1e-4),
        "{t:?}"
    );
}

/// Walk `ticks` ticks east from `x` (the box clear over the ground first), checking every
/// tick that the box is not in the ground; the body at the end.
fn walk_east(g: &Ground, x: f32, dt: f32, ticks: usize) -> PlayerState {
    let top = highest_under(g, x as f64 - 16.0, 984.0, x as f64 + 16.0, 1016.0).unwrap();
    let mut st = PlayerState::new(Vec3::new(x, 1000.0, top as f32 + 24.0 + 1.0));
    let walk = MoveInput {
        forward: 1.0,
        ..Default::default()
    };
    for _ in 0..ticks {
        player_move(g, &MoveVars::QUAKE, &mut st, &walk, dt);
        assert!(depth(g, Hull::Player, st.origin, 1e-3) < 2e-3, "{st:?}");
    }
    st
}

#[test]
fn the_step_carries_a_body_up_every_walkable_slope_at_full_speed() {
    // gm-core's ground move climbs a slope by its step (up 18, across, down 18): on land
    // as on a map's ramp, every slope that is a floor is climbed at the full 320 u/s, at
    // 64 ticks a second and at the town's 20, and walked down without a stop.
    for rise in [0.25, 0.5, 0.8, 1.0] {
        let up = slope(rise);
        let down = slope(-rise);
        for dt in [DT, 1.0 / 20.0] {
            let st = walk_east(&up, 1000.0, dt, 20);
            let before = st.origin;
            let mut st = st;
            let walk = MoveInput {
                forward: 1.0,
                ..Default::default()
            };
            let ticks = (1.0 / dt) as usize;
            for _ in 0..ticks {
                let from = st.origin;
                player_move(&up, &MoveVars::QUAKE, &mut st, &walk, dt);
                let across = (st.origin - from).truncate().length();
                assert!(
                    across > 0.99 * 320.0 * dt,
                    "1 in {}: {across} {st:?}",
                    1.0 / rise
                );
            }
            assert!(st.origin.z > before.z + 300.0 * rise as f32, "{st:?}");
            // Down, the body leaves the slope and lands on it again, each landing turning
            // its speed along the slope (gm-core's ground move, as off a map's ramp): slower
            // than on the level, 1 in 1 at about 135 u/s, but never stopped.
            let st = walk_east(&down, 1000.0, dt, 20 + ticks);
            assert!(
                st.origin.x > 1000.0 + 120.0,
                "down 1 in {}: {st:?}",
                1.0 / rise
            );
        }
    }
}

#[test]
fn a_rise_steeper_than_a_floor_and_lower_than_a_step_is_climbed_only_when_one_move_clears_it() {
    // Not the map's step (WORLD.md 4.4 and 13): heights every 4 units on a 1 in 4 slope, a
    // riser between x = 1024 and 1028 (normal z 0.23, no floor). gm-core steps up 18, moves
    // a tick across and steps down: if that lands on the riser's face, not on the floor
    // beyond, it keeps the slide instead and the body stays at the foot. At 64 ticks a
    // second a 16-unit riser is so climbed only from some of the places a tick can end
    // (11 of 40 when this was written); at 20, a tick's move clears it on the first or the
    // second try. A 24 never.
    let mut climbed = Vec::new();
    for riser in [16i64, 24] {
        let g = one(Tile::from_fn([0, 0], 4096, 4, |x, _| {
            let up = ((x - 1024).clamp(0, 4) * riser) / 4;
            (x + up * 4) as i32
        })
        .unwrap());
        for dt in [DT, 1.0 / 20.0] {
            let mut count = 0;
            for k in 0..40 {
                // Full speed before the riser, from forty different places a tick can end.
                let st = walk_east(&g, 600.0 + k as f32 * 0.4, dt, (2.0 / dt) as usize);
                if st.origin.x > 1100.0 {
                    count += 1;
                } else {
                    assert!(st.origin.x < 1012.0, "{st:?}");
                }
            }
            climbed.push((riser, (1.0 / dt) as u32, count));
        }
    }
    println!("(riser, ticks a second, climbed of 40): {climbed:?}");
    for (riser, rate, count) in &climbed {
        match (riser, rate) {
            (24, _) => assert_eq!(*count, 0, "{climbed:?}"),
            (_, 64) => assert!(*count > 0 && *count < 40, "{climbed:?}"),
            _ => assert!(*count > 0, "{climbed:?}"),
        }
    }
}

#[test]
fn a_start_in_the_ground_is_start_solid_and_ends_where_asked() {
    // As the hull tracer gives it (gm-bsp/src/trace.rs:191-202): fraction 1 and the
    // requested end, all_solid when that end is in the ground too.
    let g = flat(100);
    let p = Vec3::new(2000.0, 3000.0, 110.0);
    let up = g.trace(Hull::Player, p, p + Vec3::Z * 100.0);
    let expect = Trace {
        start_solid: true,
        ..Trace::clear(p, p + Vec3::Z * 100.0)
    };
    assert_eq!(up, expect);
    let across = g.trace(Hull::Player, p, p + Vec3::X * 300.0);
    assert_eq!(
        across,
        Trace {
            start_solid: true,
            all_solid: true,
            contents: Contents::Solid,
            ..Trace::clear(p, p + Vec3::X * 300.0)
        }
    );
    assert_eq!(g.point_contents(Hull::Player, p), Contents::Solid);
    // gm-core's edge friction traces 34 down from the feet: in the ground, so fraction 1 and
    // the friction doubled on land as on every map (gm-core/src/movement.rs:206-210).
    let feet = Vec3::new(2016.0, 3000.0, 100.0 + DIST_EPSILON);
    let t = g.trace(Hull::Player, feet, feet - Vec3::Z * 34.0);
    assert!(t.start_solid && t.all_solid && t.fraction == 1.0, "{t:?}");
}

#[test]
fn a_zero_length_trace_is_a_point_test() {
    let g = hills();
    let mut rng = Rng::new(4);
    let (mut solid, mut open) = (0, 0);
    for hull in HULLS {
        for _ in 0..3000 {
            let (x, y) = (
                rng.range_f32(300.0, 16_000.0),
                rng.range_f32(300.0, 16_000.0),
            );
            let z = g.height_at(x, y).unwrap() - hull.mins().z + rng.range_f32(-60.0, 60.0);
            let p = Vec3::new(x, y, z);
            let t = g.trace(hull, p, p);
            let inside = g.point_contents(hull, p) == Contents::Solid;
            assert_eq!((t.fraction, t.end), (1.0, p));
            assert_eq!((t.start_solid, t.all_solid), (inside, inside));
            let d = depth(&g, hull, p, 0.0);
            if d.abs() > 1e-3 {
                assert_eq!(inside, d > 0.0, "{hull:?} {p}: {d}");
            }
            if inside { solid += 1 } else { open += 1 }
        }
    }
    assert!(solid > 1000 && open > 1000, "{solid} {open}");
}

#[test]
fn a_hole_is_not_there_and_its_edge_is_a_wall() {
    let mut tile = Tile::flat([0, 0], 8192, 128, 0).unwrap();
    tile.set_hole(10, 10, true); // x and y from 1280 to 1408
    let g = one(tile);
    let at = |x: f32, z: f32| Vec3::new(x, 1344.0, z);
    // A point and a body fall through; a body over the edge rests on it.
    assert!(
        !g.trace(Hull::Point, at(1344.0, 100.0), at(1344.0, -100.0))
            .hit()
    );
    assert!(
        !g.trace(Hull::Player, at(1344.0, 100.0), at(1344.0, -100.0))
            .hit()
    );
    let edge = g.trace(Hull::Player, at(1290.0, 100.0), at(1290.0, -100.0));
    assert!(close(edge.end.z, 24.0 + DIST_EPSILON, 1e-4), "{edge:?}");
    assert_eq!(edge.plane_normal, Vec3::Z);
    // In the hole, under the ground: open, walled at x = 1280 by the cell beside it.
    assert_eq!(
        g.point_contents(Hull::Player, at(1344.0, -50.0)),
        Contents::Empty
    );
    assert_eq!(
        g.point_contents(Hull::Player, at(1200.0, -50.0)),
        Contents::Solid
    );
    let wall = g.trace(Hull::Player, at(1344.0, -50.0), at(1200.0, -50.0));
    assert!(
        (wall.end - at(1296.0 + DIST_EPSILON, -50.0)).length() < 1e-4,
        "{wall:?}"
    );
    assert_eq!(wall.plane_normal, Vec3::X);
    // A body walking into it drops in, and the far side walls it in.
    let mut st = PlayerState::new(at(1200.0, 24.0 + DIST_EPSILON));
    let walk = MoveInput {
        forward: 1.0,
        ..Default::default()
    };
    for _ in 0..64 {
        player_move(&g, &MoveVars::QUAKE, &mut st, &walk, DT);
    }
    assert!(st.origin.z < -20.0 && st.origin.x < 1392.0, "{st:?}");
}

#[test]
fn the_answer_does_not_depend_on_the_order_of_the_tiles() {
    let g = hills();
    let mut tiles = g.tiles().to_vec();
    tiles.reverse();
    let h = Ground::new(tiles).unwrap();
    let mut rng = Rng::new(6);
    for hull in HULLS {
        for _ in 0..500 {
            let (start, to) = sweep_over(&g, &mut rng, hull, 2000.0);
            assert_eq!(g.trace(hull, start, to), h.trace(hull, start, to));
        }
    }
}
