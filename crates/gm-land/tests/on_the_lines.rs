//! Sweeps placed exactly where rounding and ties decide (docs/WORLD.md 4): on the ground's
//! cell lines, tile edges, tile corners and diagonals; at the faces, edges and corners of
//! solids that span tiles, touch face to face and corner to corner; and gm-core's walking
//! past them. Judged by the oracle of tests/common, which knows no planes. Written by the
//! first review of the land (RW1, 2026-12-24) to attack the collider; they found no fault.
//! Each runs a share of the review's count in the suite and the whole of it when asked
//! (`cargo test --release -p gm-land --test on_the_lines -- --ignored`).

mod common;

use common::{HULLS, Hills, Shape, depth, highest_under, rolling, shape, world_depth};
use glam::Vec3;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::{Ground, LandWorld, Tile, make};

const TOUCH: f64 = 2e-3;

/// Rough land without holes: four tiles of 128-unit cells, faces too steep to stand on.
fn rough() -> Ground {
    rolling(
        &[[0, 0], [1, 0], [0, 1], [1, 1]],
        8192,
        128,
        Hills {
            seed: 77,
            period: 4096,
            octaves: 4,
            relief: 3000,
            middle: 3500,
        },
    )
}

// ---------------------------------------------------------------------------------------
// Boxes on unbroken ground at exact places: cell lines, tile edges, tile corners, diagonals.
// ---------------------------------------------------------------------------------------

/// A coordinate on or near a cell line of the 128-unit grid around the four tiles' shared
/// corner (8192): exactly on it, a hull's half width from it, and a hair either side.
fn special(rng: &mut Rng) -> f32 {
    let line = 8192.0 + 128.0 * (rng.below(9) as f32 - 4.0);
    let offsets = [
        0.0,
        1.0 / 64.0,
        -1.0 / 64.0,
        1.0 / 32.0,
        -1.0 / 32.0,
        16.0,
        -16.0,
        16.0 + 1.0 / 32.0,
        -16.0 - 1.0 / 32.0,
        16.0 - 1.0 / 32.0,
        -16.0 + 1.0 / 32.0,
        64.0,
        0.25,
        -0.25,
    ];
    line + offsets[rng.below(offsets.len() as u32) as usize]
}

#[test]
fn boxes_swept_along_cell_lines_tile_edges_corners_and_diagonals_are_judged_by_the_oracle() {
    boxes_on_the_lines(3_000);
}

#[test]
#[ignore = "the review's count, 120,000 sweeps: half a minute in a debug build"]
fn boxes_on_the_ground_s_lines_at_the_review_s_count() {
    boxes_on_the_lines(60_000);
}

/// `each` sweeps of the standing and of the crouched body from places on the ground's lines.
fn boxes_on_the_lines(each: u32) {
    let g = rough();
    let mut rng = Rng::new(7);
    let (mut sweeps, mut hits, mut upright) = (0u32, 0u32, 0u32);
    let mut deepest = f64::NEG_INFINITY;
    let mut first_upright = None;
    let (mut on_nothing, mut worst_clear, mut worst_case) = (0u32, 0.0f64, None);
    for hull in [Hull::Player, Hull::Crouch] {
        for n in 0..each {
            let (x, y) = (special(&mut rng), special(&mut rng));
            let (lo, hi) = (
                Vec3::new(x, y, 0.0) + hull.mins(),
                Vec3::new(x, y, 0.0) + hull.maxs(),
            );
            let top =
                highest_under(&g, lo.x.into(), lo.y.into(), hi.x.into(), hi.y.into()).unwrap();
            let lift = [1.0 / 32.0, 1.0 / 16.0, 0.5, 5.0, 40.0][(n % 5) as usize];
            let start = Vec3::new(x, y, top as f32 - hull.mins().z + lift);
            let step = [0.0, 1.0 / 64.0, 5.0, 16.0, 128.0, 181.0, 700.0][(n % 7) as usize];
            let dirs = [
                (1.0, 0.0),
                (-1.0, 0.0),
                (0.0, 1.0),
                (0.0, -1.0),
                (1.0, 1.0),
                (-1.0, -1.0),
                (1.0, -1.0),
                (-1.0, 1.0),
            ];
            let (dx, dy) = dirs[rng.below(8) as usize];
            let dz = [0.0, -1.0, -18.0, -300.0, 18.0][rng.below(5) as usize];
            let to = start + Vec3::new(dx * step, dy * step, dz);
            let t = g.trace(hull, start, to);
            sweeps += 1;
            assert!(
                !t.start_solid,
                "{hull:?} {start} -> {to}: start in solid, {lift} over the ground: {t:?}"
            );
            let d = depth(&g, hull, t.end, TOUCH);
            deepest = deepest.max(d);
            assert!(d <= TOUCH, "{hull:?} {start} -> {to}: end {d} deep: {t:?}");
            if t.hit() {
                hits += 1;
                if t.plane_normal.z == 0.0 {
                    upright += 1;
                    first_upright.get_or_insert((hull, start, to, t));
                }
                // Up to its stop the box is never in the ground.
                for k in 1..=24 {
                    let p = start + (t.end - start) * (k as f32 / 24.0);
                    let d = depth(&g, hull, p, TOUCH);
                    assert!(
                        d <= TOUCH,
                        "{hull:?} {start} -> {to}: {d} deep at {p}: {t:?}"
                    );
                }
                // And where it crosses the plane it names, the box touches the ground: it
                // was not stopped by nothing (TW1 left 507 such cases of its own unresolved).
                let d1 = t.plane_normal.dot(start) - t.plane_dist;
                let d2 = t.plane_normal.dot(to) - t.plane_dist;
                let pulled = d1 - gm_core::collide::DIST_EPSILON - (d1 - d2) * t.fraction;
                if pulled.abs() <= 1e-2 && d1 > d2 {
                    // The plane is given in the land's frame, where an f32 at these heights
                    // steps by 1/2048: the crossing is known to about half a unit along a
                    // grazing sweep, so the box is asked there and half a unit either side.
                    let at = (d1 / (d1 - d2)).clamp(0.0, 1.0);
                    let slack = 0.5 / (to - start).length().max(0.5);
                    let clear = [at - slack, at, at + slack]
                        .iter()
                        .map(|&f| -depth(&g, hull, start + (to - start) * f, -TOUCH))
                        .fold(f64::INFINITY, f64::min);
                    if clear > TOUCH {
                        on_nothing += 1;
                        if clear > worst_clear {
                            worst_clear = clear;
                            worst_case = Some((hull, start, to, t));
                        }
                    }
                }
            } else {
                for k in 1..=48 {
                    let p = start + (to - start) * (k as f32 / 48.0);
                    let d = depth(&g, hull, p, TOUCH);
                    assert!(
                        d <= 0.05,
                        "{hull:?} {start} -> {to}: passed {d} deep at {p} unstopped"
                    );
                }
            }
        }
    }
    println!("{sweeps} sweeps, {hits} stopped, {upright} upright; deepest end {deepest:.6}");
    println!(
        "{on_nothing} stopped more than {TOUCH} clear of the ground; the worst {worst_clear:.4}: {worst_case:?}"
    );
    if let Some(u) = first_upright {
        println!("first upright: {u:?}");
    }
    assert_eq!(upright, 0, "upright planes named on unbroken ground");
    assert_eq!(on_nothing, 0, "stopped by nothing");
}

/// Level ground at z = 0 on four tiles that meet at the origin.
fn level() -> Ground {
    Ground::new(
        [[-1, -1], [0, -1], [-1, 0], [0, 0]]
            .map(|at| Tile::flat(at, 2048, 128, 0).unwrap())
            .to_vec(),
    )
    .unwrap()
}

fn yard() -> (LandWorld, Vec<Shape>) {
    let solids = vec![
        // A: across the four tiles' corner.
        make::block([0.0, 0.0], [60.0, 40.0], 0.0, 0.0, 96.0).unwrap(),
        // B: face to face with A's east face, a kerb of 16.
        make::block([160.0, 0.0], [100.0, 40.0], 0.0, 0.0, 16.0).unwrap(),
        // C: face to face with B, a step of 18 over it.
        make::block([310.0, 0.0], [50.0, 40.0], 0.0, 0.0, 34.0).unwrap(),
        // D: corner to corner with A (its south-west corner is A's north-east one).
        make::block([110.0, 90.0], [50.0, 50.0], 0.0, 0.0, 96.0).unwrap(),
        // E: at a yaw.
        make::block([-400.0, 300.0], [80.0, 30.0], 30.0, 0.0, 64.0).unwrap(),
        // F: a house at a yaw.
        make::house([400.0, 400.0], [90.0, 50.0], 17.0, 0.0, 60.0, true, 40.0).unwrap(),
        // G: a wall whose top is as wide as the hull.
        make::block([-300.0, -300.0], [200.0, 16.0], 0.0, 0.0, 48.0).unwrap(),
        // H: a spire standing on the ground.
        make::spire([0.0, 500.0], [40.0, 40.0], 0.0, 0.0, 120.0).unwrap(),
    ];
    let w = LandWorld::new(level(), solids).unwrap();
    let shapes = w.solids().iter().map(shape).collect();
    (w, shapes)
}

/// How deep a point is in the ground or a solid, with every side of the solid moved in by
/// `m`: positive only where the point is properly inside (a point on a face is not).
fn point_depth(g: &Ground, shapes: &[Shape], p: Vec3, m: f64) -> f64 {
    let (x, y, z) = (f64::from(p.x), f64::from(p.y), f64::from(p.z));
    let mut deepest = match highest_under(g, x, y, x, y) {
        Some(h) => h - m - z,
        None => f64::NEG_INFINITY,
    };
    for s in shapes.iter().filter(|s| !s.clip) {
        // Inside the footprint by `m`: the top is over each of the four points about it.
        let mut top = f64::INFINITY;
        for (dx, dy) in [(-m, -m), (m, -m), (m, m), (-m, m)] {
            let over = s
                .tops
                .iter()
                .filter_map(|&t| common::highest_on(t, x + dx, y + dy, x + dx, y + dy))
                .reduce(f64::max);
            top = top.min(over.unwrap_or(f64::NEG_INFINITY));
        }
        deepest = deepest.max((top - m - z).min(z - (s.base + m)));
    }
    deepest
}

/// How deep the box of `hull` at `p` is in anything: a point by [`point_depth`], a box by
/// the oracle of tests/common with the box shrunk by `TOUCH`.
fn deep(w: &LandWorld, shapes: &[Shape], hull: Hull, p: Vec3) -> f64 {
    if hull == Hull::Point {
        point_depth(w.ground(), shapes, p, TOUCH)
    } else {
        world_depth(w.ground(), shapes, hull, p, TOUCH)
    }
}

#[test]
fn sweeps_at_the_faces_edges_and_corners_of_solids_are_judged_by_the_oracle() {
    sweeps_about_the_yard(3_000);
}

#[test]
#[ignore = "the review's count, 270,000 sweeps: a minute in a debug build"]
fn sweeps_about_the_solids_at_the_review_s_count() {
    sweeps_about_the_yard(90_000);
}

/// `each` sweeps of each hull from the corners of the yard's solids.
fn sweeps_about_the_yard(each: u32) {
    let (w, shapes) = yard();
    let offsets = [
        0.0f32,
        16.0,
        -16.0,
        16.0 + 1.0 / 32.0,
        -16.0 - 1.0 / 32.0,
        16.0 - 1.0 / 64.0,
        -16.0 + 1.0 / 64.0,
        1.0 / 32.0,
        -1.0 / 32.0,
        8.0,
        -8.0,
        40.0,
        -40.0,
    ];
    let mut rng = Rng::new(31);
    let (mut sweeps, mut hits, mut started, mut on_nothing) = (0u32, 0u32, 0u32, 0u32);
    let mut faults: Vec<String> = Vec::new();
    let mut deepest = f64::NEG_INFINITY;
    let solids = w.solids().to_vec();
    for hull in HULLS {
        for n in 0..each {
            let s = &solids[rng.below(solids.len() as u32) as usize];
            let c = s.corners[rng.below(s.corners.len() as u32) as usize];
            let pick = |rng: &mut Rng| offsets[rng.below(offsets.len() as u32) as usize];
            let x = s.at[0] as f32 + c[0] as f32 / 4.0 + pick(&mut rng);
            let y = s.at[1] as f32 + c[1] as f32 / 4.0 + pick(&mut rng);
            let top = s.at[2] as f32 + s.top as f32 / 4.0;
            let feet = -hull.mins().z;
            let z = match n % 6 {
                0 => feet + 1.0 / 32.0,       // standing on the ground
                1 => top + feet + 1.0 / 32.0, // standing on its top
                2 => top + feet,              // exactly on its top
                3 => top + feet - 10.0,       // beside it, under its top
                4 => feet,                    // exactly on the ground
                _ => top + feet + 30.0,       // over it
            };
            let start = Vec3::new(x, y, z);
            let step = [0.0f32, 1.0 / 64.0, 5.0, 40.0, 300.0][rng.below(5) as usize];
            let dirs = [
                (1.0f32, 0.0f32),
                (-1.0, 0.0),
                (0.0, 1.0),
                (0.0, -1.0),
                (1.0, 1.0),
                (-1.0, -1.0),
                (1.0, -1.0),
                (-1.0, 1.0),
                (0.0, 0.0),
            ];
            let (dx, dy) = dirs[rng.below(9) as usize];
            let dz = [0.0f32, -1.0, -18.0, -200.0, 18.0][rng.below(5) as usize];
            let to = start + Vec3::new(dx * step, dy * step, dz);
            let t = w.trace(hull, start, to);
            sweeps += 1;
            let margin = 0.0;
            let clear = world_depth(w.ground(), &shapes, hull, start, -TOUCH) <= 0.0;
            let inside = deep(&w, &shapes, hull, start) > 0.0;
            if t.start_solid {
                started += 1;
                if clear && faults.len() < 12 {
                    faults.push(format!(
                        "{hull:?} {start} -> {to}: start_solid where the oracle finds nothing \
                         within {TOUCH}"
                    ));
                }
                continue;
            }
            if inside {
                if faults.len() < 12 {
                    faults.push(format!(
                        "{hull:?} {start} -> {to}: not start_solid where the oracle finds the \
                         box in something by more than {TOUCH}"
                    ));
                }
                continue;
            }
            let d = deep(&w, &shapes, hull, t.end);
            deepest = deepest.max(d);
            if d > margin && faults.len() < 12 {
                faults.push(format!("{hull:?} {start} -> {to}: end {d} deep: {t:?}"));
            }
            let (last, tolerance) = if t.hit() {
                hits += 1;
                // Where it crosses the plane it names, the box touches something.
                let d1 = t.plane_normal.dot(start) - t.plane_dist;
                let d2 = t.plane_normal.dot(to) - t.plane_dist;
                let pulled = d1 - gm_core::collide::DIST_EPSILON - (d1 - d2) * t.fraction;
                if pulled.abs() <= 1e-2 && d1 > d2 {
                    let at = (d1 / (d1 - d2)).clamp(0.0, 1.0);
                    let p = start + (to - start) * at;
                    if world_depth(w.ground(), &shapes, hull, p, -TOUCH) <= 0.0 {
                        on_nothing += 1;
                        if faults.len() < 12 {
                            faults.push(format!(
                                "{hull:?} {start} -> {to}: stopped by nothing at {p}: {t:?}"
                            ));
                        }
                    }
                }
                (t.end, margin)
            } else {
                (to, 0.05)
            };
            for k in 1..=24 {
                let p = start + (last - start) * (k as f32 / 24.0);
                let d = deep(&w, &shapes, hull, p);
                if d > tolerance && faults.len() < 12 {
                    faults.push(format!(
                        "{hull:?} {start} -> {to}: {d} deep at {p} on the way: {t:?}"
                    ));
                    break;
                }
            }
        }
    }
    println!("{sweeps} sweeps, {hits} stopped, {started} started in solid; deepest end {deepest}");
    println!("{on_nothing} stopped by nothing");
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

const DT: [f32; 2] = [1.0 / 64.0, 1.0 / 20.0];

fn walk(
    (w, shapes): &(LandWorld, Vec<Shape>),
    st: &mut PlayerState,
    yaw: f32,
    secs: f32,
    dt: f32,
    faults: &mut Vec<String>,
    name: &str,
) -> f32 {
    let input = MoveInput {
        yaw,
        forward: 1.0,
        ..Default::default()
    };
    let from = st.origin;
    for k in 0..(secs / dt) as usize {
        player_move(w, &MoveVars::QUAKE, st, &input, dt);
        let d = world_depth(w.ground(), shapes, Hull::Player, st.origin, TOUCH);
        if d > 0.0 && faults.len() < 12 {
            faults.push(format!(
                "{name} dt {dt}: tick {k}: in something by {d}: {st:?}"
            ));
        }
    }
    (st.origin - from).truncate().length() / secs
}

fn drop_at(w: &LandWorld, p: Vec3, dt: f32) -> PlayerState {
    let mut st = PlayerState::new(p);
    for _ in 0..(1.0 / dt) as usize {
        player_move(w, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
    }
    st
}

#[test]
fn a_body_walks_a_top_as_wide_as_itself_past_touching_solids_and_up_their_steps() {
    let yard = yard();
    let w = &yard.0;
    let mut faults = Vec::new();
    for dt in DT {
        // On G's top, 32 wide as the hull is: along it, at the full speed, staying on it.
        let mut st = drop_at(w, Vec3::new(-480.0, -300.0, 48.0 + 24.0 + 2.0), dt);
        let speed = walk(&yard, &mut st, 0.0, 1.0, dt, &mut faults, "along G's top");
        println!("dt {dt}: along G's top: {speed:.1} u/s, z {}", st.origin.z);
        if speed < 290.0 || (st.origin.z - 72.03125).abs() > 0.05 {
            faults.push(format!(
                "dt {dt}: along G's top: {speed} u/s at z {}",
                st.origin.z
            ));
        }
        // Along A's south face across the four tiles' corner, pressing into it at 20 degrees.
        let mut st = drop_at(w, Vec3::new(-55.0, -57.0, 30.0), dt);
        let speed = walk(
            &yard,
            &mut st,
            20.0,
            0.25,
            dt,
            &mut faults,
            "past the corner",
        );
        println!(
            "dt {dt}: along A's south face: {speed:.1} u/s, at {}",
            st.origin
        );
        if speed < 200.0 {
            faults.push(format!("dt {dt}: along A's south face: {speed} u/s"));
        }
        // From the ground onto B (16), from B onto C (18 over B), eastward along y = 0.
        let mut st = drop_at(w, Vec3::new(100.0, -80.0, 30.0), dt);
        walk(&yard, &mut st, 90.0, 0.5, dt, &mut faults, "onto B");
        println!("dt {dt}: onto B from the south: z {}", st.origin.z);
        if (st.origin.z - 40.03125).abs() > 0.05 {
            faults.push(format!("dt {dt}: not on B: {:?}", st.origin));
        }
        let speed = walk(&yard, &mut st, 0.0, 1.0, dt, &mut faults, "onto C");
        println!(
            "dt {dt}: from B east onto C: {speed:.1} u/s, at {}",
            st.origin
        );
        // Into the pinch where A and D meet corner to corner, from the south-east: held, in
        // nothing; then out again.
        let mut st = drop_at(w, Vec3::new(120.0, 20.0, 60.0), dt);
        walk(
            &yard,
            &mut st,
            135.0,
            1.0,
            dt,
            &mut faults,
            "into the pinch",
        );
        let held = st.origin;
        let speed = walk(
            &yard,
            &mut st,
            -45.0,
            0.5,
            dt,
            &mut faults,
            "out of the pinch",
        );
        println!("dt {dt}: pinch of A and D: held at {held}, out at {speed:.1} u/s");
        if speed < 150.0 {
            faults.push(format!(
                "dt {dt}: out of the pinch at {speed} u/s from {held}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}
