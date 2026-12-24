//! gm-core's own movement among solids (docs/WORLD.md 2.2 and 4): along a wall at a slant,
//! into a corner, along a curved wall of many stretches, beside a house on a slope, up a kerb.
//! Every tick the body is checked against the oracle: never in the ground or a solid.

mod common;

use common::{Shape, highest_under, shape, world_depth};
use glam::Vec3;
use std::cell::Cell;

use gm_core::collide::DIST_EPSILON;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};
use gm_land::{Ground, LandWorld, Solid, Tile, make};

const TOUCH: f64 = 2e-3;
const RATES: [f32; 2] = [1.0 / 64.0, 1.0 / 20.0];

/// Level ground `z` units high, `n` tiles of 8,192 each way about the origin.
fn flat(z: i32, n: i32) -> Ground {
    let mut tiles = Vec::new();
    for y in -n..n {
        for x in -n..n {
            tiles.push(Tile::flat([x, y], 8192, 128, z * 4).unwrap());
        }
    }
    Ground::new(tiles).unwrap()
}

fn world(ground: Ground, solids: Vec<Solid>) -> (LandWorld, Vec<Shape>) {
    let w = LandWorld::new(ground, solids).unwrap();
    let shapes = w.solids().iter().map(shape).collect();
    (w, shapes)
}

fn unit(yaw_degrees: f64) -> Vec3 {
    let (s, c) = yaw_degrees.to_radians().sin_cos();
    Vec3::new(c as f32, s as f32, 0.0)
}

/// A body at rest on the ground or a solid under `(x, y)`, dropped from `z`.
fn settle(w: &LandWorld, x: f32, y: f32, z: f32, dt: f32) -> PlayerState {
    let mut st = PlayerState::new(Vec3::new(x, y, z));
    for _ in 0..(0.6 / dt) as usize {
        player_move(w, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
    }
    st
}

/// One tick, checked: the box is in nothing, by the collider and by the oracle.
fn tick(w: &LandWorld, s: &[Shape], st: &mut PlayerState, input: &MoveInput, dt: f32) {
    player_move(w, &MoveVars::QUAKE, st, input, dt);
    assert_eq!(
        w.point_contents(Hull::Player, st.origin),
        Contents::Empty,
        "{st:?}"
    );
    let d = world_depth(w.ground(), s, Hull::Player, st.origin, TOUCH);
    assert!(d <= 0.0, "in something by {d}: {st:?}");
}

fn go(yaw: f64) -> MoveInput {
    MoveInput {
        yaw: yaw as f32,
        forward: 1.0,
        ..Default::default()
    }
}

#[test]
fn a_body_walking_along_a_wall_at_a_slant_keeps_sliding() {
    for wall_yaw in [0.0f64, 1.0, 30.0, 45.0, 89.0, 90.0, 200.0] {
        let wall = make::block([0.0, 0.0], [3000.0, 64.0], wall_yaw, -32.0, 384.0).unwrap();
        let (w, s) = world(flat(0, 1), vec![wall]);
        let (u, v) = (unit(wall_yaw), unit(wall_yaw + 90.0));
        for (side, slant) in [(-1.0f32, 30.0f64), (1.0, -30.0), (-1.0, 60.0), (-1.0, 8.0)] {
            for dt in RATES {
                // From 200 units off the wall's face, toward it at `slant` degrees.
                let from = u * -2200.0 + v * (side * 300.0);
                let mut st = settle(&w, from.x, from.y, 40.0, dt);
                let input = go(wall_yaw + slant);
                let mut along = Vec::new();
                for _ in 0..(5.0 / dt) as usize {
                    tick(&w, &s, &mut st, &input, dt);
                    along.push(st.origin.dot(u));
                    // Never through: on its own side, its box outside the wall's face.
                    assert!(st.origin.dot(v) * side > 64.0, "{wall_yaw} {slant}: {st:?}");
                }
                // Once against the wall (after 2 s), it keeps sliding along it: every half
                // second at least 200 u/s along the wall (320 cos 30 is 277; at 60 degrees
                // into it, 160 is the most).
                let half = (0.5 / dt) as usize;
                let least = (2 * 2 * half..along.len())
                    .map(|k| (along[k] - along[k - half]) / 0.5)
                    .fold(f32::MAX, f32::min);
                let floor = if slant.abs() > 45.0 { 100.0 } else { 200.0 };
                assert!(least > floor, "{wall_yaw} {slant} {dt}: {least} u/s");
            }
        }
    }
}

#[test]
fn a_body_walking_into_a_corner_stops_there_and_walks_out_when_it_turns_away() {
    // Two walls meeting at a turn of 90, 60 and 120 degrees (an inside angle of 90, 120 and
    // 60), as one mitred wall, at three yaws.
    for turn in [90.0f64, 60.0, 120.0] {
        for yaw in [0.0f64, 17.0, 45.0] {
            let (u1, u2) = (unit(yaw), unit(yaw + turn));
            let line = [
                (u1 * -2000.0).truncate(),
                Vec3::ZERO.truncate(),
                (u2 * 2000.0).truncate(),
            ];
            let points: Vec<[f64; 2]> = line.iter().map(|p| [p.x as f64, p.y as f64]).collect();
            let solids = make::wall(&points, 64.0, &[(-32.0, 384.0), (-32.0, 384.0)]).unwrap();
            let (w, s) = world(flat(0, 1), solids);
            // The inside of the turn: the bisector between the two arms, on their left.
            let bisector = (unit(yaw + 90.0) + unit(yaw + turn + 90.0)).normalize();
            let into = -bisector;
            let into_yaw = f64::from(into.y.atan2(into.x).to_degrees());
            for dt in RATES {
                let from = bisector * 500.0;
                let mut st = settle(&w, from.x, from.y, 40.0, dt);
                for _ in 0..(3.0 / dt) as usize {
                    tick(&w, &s, &mut st, &go(into_yaw), dt);
                }
                // Stopped in the corner.
                let held = st.origin;
                for _ in 0..(0.5 / dt) as usize {
                    tick(&w, &s, &mut st, &go(into_yaw), dt);
                }
                assert!(
                    (st.origin - held).truncate().length() < 1.0,
                    "{turn} {yaw}: not stopped {held} {st:?}"
                );
                // Turned away, it walks out at the full speed.
                let mut out = Vec::new();
                for _ in 0..(1.0 / dt) as usize {
                    tick(&w, &s, &mut st, &go(into_yaw + 180.0), dt);
                    out.push(st.origin);
                }
                let gone = (out[out.len() - 1] - held).truncate().length();
                assert!(
                    gone > 250.0,
                    "{turn} {yaw} {dt}: stuck in the corner, {gone}"
                );
                // And along either wall, turned from the corner.
                for along in [-u1, u2] {
                    let mut st2 = st;
                    st2.origin = held;
                    st2.velocity = Vec3::ZERO;
                    let start = st2.origin;
                    for _ in 0..(1.0 / dt) as usize {
                        tick(
                            &w,
                            &s,
                            &mut st2,
                            &go(f64::from(along.y.atan2(along.x).to_degrees())),
                            dt,
                        );
                    }
                    let gone = (st2.origin - start).dot(along);
                    assert!(
                        gone > 250.0,
                        "{turn} {yaw} {dt}: held along {along}: {gone}"
                    );
                }
            }
        }
    }
}

/// A wall of `stretches` stretches along a curve that turns 330 degrees left in all: each
/// 192 to 576 units long, turning 0.3 to 2.4 degrees at each joint (more on some, less on
/// others, as the City's does), about a centre at the origin.
fn curve(stretches: usize) -> Vec<[f64; 2]> {
    let mut p = [0.0f64, -15_000.0];
    let mut heading = 0.0f64;
    let mut points = vec![p];
    let mean = 330.0 / stretches as f64;
    for k in 0..stretches {
        let golden = (k as f64 * 0.618_033_988_75).fract();
        let len = 192.0 + 384.0 * golden;
        let (s, c) = heading.to_radians().sin_cos();
        p = [p[0] + len * c, p[1] + len * s];
        points.push(p);
        heading += mean * (0.2 + 1.6 * ((k as f64 * 0.414_213_562_37).fract()));
    }
    points
}

/// The heights of a curve's stretches: the walk steps up and down by 16 a stretch, as it
/// steps with the ground on the City's.
fn heights(stretches: usize) -> Vec<(f64, f64)> {
    (0..stretches)
        .map(|k| (-32.0, 384.0 + 16.0 * (k % 3) as f64))
        .collect()
}

/// The stretches as W5 lays them: a box a stretch, as long as the stretch plus 64 units
/// (32 past each joint), on the stretch's middle, 128 thick.
fn overlapping_boxes(points: &[[f64; 2]], h: &[(f64, f64)]) -> Vec<Solid> {
    points
        .windows(2)
        .zip(h)
        .map(|(ab, &(base, top))| {
            let (a, b) = (ab[0], ab[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = (dx * dx + dy * dy).sqrt();
            let yaw = dy.atan2(dx).to_degrees();
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            make::block(mid, [len / 2.0 + 32.0, 64.0], yaw, base, top).unwrap()
        })
        .collect()
}

/// Where a point is along a line of `points`: its signed distance from the nearest stretch
/// (positive: left of it, the inside of the curve's turn), that stretch, and how far along
/// the line its foot is.
fn place_of(points: &[[f64; 2]], p: Vec3) -> (f64, usize, f64) {
    let (px, py) = (f64::from(p.x), f64::from(p.y));
    let (mut best, mut along) = ((f64::MAX, 0.0, 0usize, 0.0), 0.0);
    for (k, ab) in points.windows(2).enumerate() {
        let (a, b) = (ab[0], ab[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len2 = dx * dx + dy * dy;
        let t = (((px - a[0]) * dx + (py - a[1]) * dy) / len2).clamp(0.0, 1.0);
        let (qx, qy) = (a[0] + dx * t, a[1] + dy * t);
        let dist = ((px - qx).powi(2) + (py - qy).powi(2)).sqrt();
        if dist < best.0 {
            let cross = dx * (py - a[1]) - dy * (px - a[0]);
            best = (dist, dist * cross.signum(), k, along + t * len2.sqrt());
        }
        along += len2.sqrt();
    }
    (best.1, best.2, best.3)
}

/// How far along the line of `points` the middle of stretch `k` is.
fn middle_of(points: &[[f64; 2]], k: usize) -> f64 {
    let len = |j: usize| {
        let (a, b) = (points[j], points[j + 1]);
        ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
    };
    (0..k).map(len).sum::<f64>() + len(k) / 2.0
}

/// Where a walk got no farther for 3 s.
#[derive(Debug)]
struct Held {
    /// How far along the line.
    along: f64,
    state: PlayerState,
    /// The stretch it was beside.
    stretch: usize,
}

/// Walk a body along a wall on a line of `points`, on one side (`side` +1 on the left, the
/// inside of the turn, -1 outside), from the middle of stretch `from` to the middle of
/// stretch `to`, pressing into it at 20 degrees and following its stretches; never through
/// it. The slowest quarter second along it, or where it was held.
fn walk_past(
    w: &LandWorld,
    s: &[Shape],
    points: &[[f64; 2]],
    (from, to): (usize, usize),
    side: f64,
    dt: f32,
) -> Result<f32, Held> {
    let heading = |k: usize| {
        let (a, b) = (points[k], points[k + 1]);
        (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees()
    };
    let (a, b) = (points[from], points[from + 1]);
    let left = Vec3::new(-(b[1] - a[1]) as f32, (b[0] - a[0]) as f32, 0.0).normalize();
    let mid = Vec3::new(
        ((a[0] + b[0]) / 2.0) as f32,
        ((a[1] + b[1]) / 2.0) as f32,
        0.0,
    );
    let start = mid + left * (side as f32 * 100.0);
    let mut st = settle(w, start.x, start.y, 40.0, dt);
    let goal = middle_of(points, to);
    let (mut best, mut since, mut trail) = (f64::MIN, 0usize, vec![st.origin]);
    loop {
        let (now, k, along) = place_of(points, st.origin);
        assert!(
            now * side > 64.0,
            "through the wall at stretch {k}: {st:?} {now}"
        );
        if along >= goal {
            break;
        }
        since = if along > best + 1.0 { 0 } else { since + 1 };
        best = best.max(along);
        if since > (3.0 / dt) as usize {
            return Err(Held {
                along: best,
                state: st,
                stretch: k,
            });
        }
        // Into the wall: toward its right when on its left, its left when on its right.
        tick(w, s, &mut st, &go(heading(k) - side * 20.0), dt);
        trail.push(st.origin);
    }
    let quarter = (0.25 / dt).max(1.0) as usize;
    let slowest = (2 * quarter..trail.len())
        .map(|k| (trail[k] - trail[k - quarter]).truncate().length() / (quarter as f32 * dt))
        .fold(f32::MAX, f32::min);
    Ok(slowest)
}

/// The line about joint `k` of the curve, from two stretches before it to two after, moved so
/// that the joint is at the land's origin; and those stretches' heights. Near the origin an
/// f32 is fine enough that what holds a body there is the joint itself, not rounding.
fn about_joint(
    points: &[[f64; 2]],
    h: &[(f64, f64)],
    k: usize,
) -> (Vec<[f64; 2]>, Vec<(f64, f64)>) {
    let (lo, hi) = (k.saturating_sub(2), (k + 2).min(points.len() - 1));
    let o = points[k];
    (
        points[lo..=hi]
            .iter()
            .map(|p| [p[0] - o[0], p[1] - o[1]])
            .collect(),
        h[lo..hi].to_vec(),
    )
}

/// Whether a held body is held by the face it slides along and nothing else: the solid of
/// the stretch it is beside, alone, stops its move along its velocity at once, through that
/// stretch's own face along the line, which the move runs along. That is rounding (see
/// `far_from_the_origin_a_body_pressing_along_a_face_at_a_slant_is_held_sooner`), not a
/// joint: a joint holds a body by the face or the corner of the stretch beyond.
fn held_by_rounding(
    w: &LandWorld,
    solids: &[Solid],
    line: &[[f64; 2]],
    held: &Held,
    dt: f32,
) -> bool {
    let (a, b) = (line[held.stretch], line[held.stretch + 1]);
    let along = Vec3::new((b[0] - a[0]) as f32, (b[1] - a[1]) as f32, 0.0).normalize();
    let st = held.state;
    let one = |solid: &Solid| LandWorld::new(w.ground().clone(), vec![solid.clone()]).unwrap();
    let mine = &solids[held.stretch];
    let t = one(mine).trace(Hull::Player, st.origin, st.origin + st.velocity * dt);
    t.hit() && t.fraction == 0.0 && t.plane_normal.dot(along).abs() < 1e-3
}

#[test]
fn a_curved_wall_of_mitred_stretches_has_no_gap_and_no_joint_that_holds_a_body() {
    // 247 stretches, as the City's wall has, mitred at every joint (make::wall). Every joint
    // is walked past on both sides, pressing into the wall, at 64 and 20 ticks a second, near
    // the land's origin; at every joint a body walks straight into it and bolts cross it at
    // five heights. No joint holds a body. A body is held at times by the face it slides
    // along, by rounding, anywhere on a face at a slant (docs/WORLD.md 4): counted apart.
    let points = curve(247);
    let h = heights(247);
    assert_eq!(make::wall(&points, 64.0, &h).unwrap().len(), 247);
    let (mut slowest, mut walks, mut by_rounding) = (f32::MAX, 0, Vec::new());
    for k in 1..points.len() - 1 {
        let (line, hk) = about_joint(&points, &h, k);
        let joint = k - k.saturating_sub(2);
        let solids = make::wall(&line, 64.0, &hk).unwrap();
        let (w, s) = world(flat(0, 1), solids.clone());
        for side in [1.0, -1.0] {
            for dt in RATES {
                walks += 1;
                match walk_past(&w, &s, &line, (joint - 1, joint), side, dt) {
                    Ok(least) => {
                        assert!(least > 150.0, "joint {k}, side {side}, {dt}: {least} u/s");
                        slowest = slowest.min(least);
                    }
                    Err(held) => {
                        assert!(
                            held_by_rounding(&w, &solids, &line, &held, dt),
                            "joint {k}, side {side}, {dt}: held by the joint: {held:?}"
                        );
                        by_rounding.push((k, side, dt, held.along));
                    }
                }
            }
            let left = {
                let (a, b) = (line[joint - 1], line[joint + 1]);
                Vec3::new(-(b[1] - a[1]) as f32, (b[0] - a[0]) as f32, 0.0).normalize()
            };
            let side = side as f32;
            for z in [8.0f32, 60.0, 200.0, 300.0, 380.0] {
                let from = left * (side * 200.0) + Vec3::Z * z;
                let t = w.trace(Hull::Point, from, from - left * (side * 400.0));
                assert!(t.hit() && !t.start_solid, "a bolt through joint {k}: {t:?}");
            }
            let from = left * (side * 150.0);
            let mut st = settle(&w, from.x, from.y, 40.0, 1.0 / 64.0);
            let yaw = f64::from((-left * side).y.atan2((-left * side).x).to_degrees());
            for _ in 0..96 {
                tick(&w, &s, &mut st, &go(yaw), 1.0 / 64.0);
            }
            let (now, _, _) = place_of(&line, st.origin);
            assert!(
                now * f64::from(side) > 64.0,
                "a body through joint {k}: {st:?}"
            );
        }
    }
    println!(
        "{walks} walks past the 246 joints: none held by a joint; the slowest quarter second of \
         the others {slowest:.1} u/s; held mid-face by rounding: {by_rounding:?}"
    );
    assert!(by_rounding.is_empty(), "{by_rounding:?}");
}

#[test]
fn a_wall_of_overlapping_boxes_holds_a_body_at_the_outside_of_its_turns() {
    // The stretches as W5 lays them, boxes overlapping by 32 units past each joint: inside
    // the turn the boxes' ends are hidden in the wall; outside, each box's end stands out of
    // its neighbour's face by up to two units, and a body sliding along there can be caught
    // in the notch. This is why make::wall mitres (docs/WORLD.md 2.2).
    let points = curve(247);
    let h = heights(247);
    let (mut inside, mut outside, mut rounding) = (0, 0, 0);
    for k in 1..points.len() - 1 {
        let (line, hk) = about_joint(&points, &h, k);
        let joint = k - k.saturating_sub(2);
        let solids = overlapping_boxes(&line, &hk);
        let (w, s) = world(flat(0, 1), solids.clone());
        for side in [1.0, -1.0] {
            let dt = 1.0 / 64.0;
            if let Err(held) = walk_past(&w, &s, &line, (joint - 1, joint), side, dt) {
                if held_by_rounding(&w, &solids, &line, &held, dt) {
                    rounding += 1;
                } else if side > 0.0 {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
        }
    }
    println!(
        "overlapping boxes: of 246 joints, {inside} hold a body inside the turn and {outside} \
         outside; {rounding} more held mid-face by rounding"
    );
    assert_eq!(inside, 0);
    assert!(outside > 0, "{outside}");
}

#[test]
fn a_house_on_a_slope_meets_the_ground_without_a_gap_and_without_a_catch() {
    // Ground rising 1 in 3 to the east; a house at a yaw of 20 degrees sunk 32 units under the
    // lowest ground of its footprint, its eaves 288 over the ground at its middle (W5 4.5).
    let rise = 1.0 / 3.0;
    let slope = |x: i64, _: i64| (x as f64 * rise * 4.0) as i32;
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| Tile::from_fn(at, 8192, 128, slope).unwrap())
        .to_vec();
    let ground = Ground::new(tiles).unwrap();
    let (cx, cy, yaw) = (6000.0f64, 6000.0f64, 20.0f64);
    let half = [400.0, 250.0];
    let lowest = (cx - 500.0) * rise;
    let house = make::house(
        [cx, cy],
        half,
        yaw,
        lowest - 32.0,
        cx * rise + 288.0,
        true,
        160.0,
    )
    .unwrap();
    let (w, s) = world(ground, vec![house]);
    let (u, v) = (unit(yaw), unit(yaw + 90.0));
    let centre = Vec3::new(cx as f32, cy as f32, 0.0);
    for dt in RATES {
        // Straight up the slope into its downhill wall: held there, on the slope, in nothing.
        let from = centre - Vec3::X * 900.0;
        let mut st = settle(&w, from.x, from.y, (from.x as f64 * rise) as f32 + 60.0, dt);
        for _ in 0..(4.0 / dt) as usize {
            tick(&w, &s, &mut st, &go(0.0), dt);
        }
        let held = st.origin;
        let rel = held - centre;
        assert!(
            rel.dot(u).abs() < 400.0 + 40.0 && rel.dot(v).abs() < 250.0 + 40.0,
            "{held}"
        );
        let ground_z = highest_under(
            w.ground(),
            f64::from(held.x) - 16.0,
            f64::from(held.y) - 16.0,
            f64::from(held.x) + 16.0,
            f64::from(held.y) + 16.0,
        )
        .unwrap();
        assert!(
            (f64::from(held.z) - 24.0 - ground_z).abs() < 0.1,
            "{held} {ground_z}"
        );
        // Along its walls, pressing into them, round its corners: never caught where a wall
        // meets the slope.
        for (from, yaw_walk) in [
            (centre - v * 420.0 - u * 700.0, yaw + 15.0),
            (centre + v * 420.0 + u * 700.0, yaw + 180.0 + 15.0),
            (centre + u * 600.0 - v * 600.0, yaw + 90.0 + 15.0),
        ] {
            let z = (f64::from(from.x) * rise) as f32 + 60.0;
            let mut st = settle(&w, from.x, from.y, z, dt);
            let mut trail = Vec::new();
            for _ in 0..(5.0 / dt) as usize {
                tick(&w, &s, &mut st, &go(yaw_walk), dt);
                trail.push(st.origin);
            }
            let half_s = (0.5 / dt) as usize;
            let least = (half_s..trail.len())
                .map(|k| (trail[k] - trail[k - half_s]).truncate().length() / 0.5)
                .fold(f32::MAX, f32::min);
            assert!(least > 150.0, "{dt} {yaw_walk}: caught, {least} u/s");
        }
    }
}

#[test]
fn a_body_steps_onto_a_kerb_of_16_units_and_not_onto_one_of_20() {
    // A kerb is a solid, not ground (docs/WORLD.md 2.1 and 4.4): gm-core's step climbs its
    // riser as it climbs a map's, from wherever a tick ends, at 64 and 20 ticks a second.
    for yaw in [0.0f64, 1.0, 45.0] {
        for (height, climbs) in [(16.0f64, true), (20.0, false)] {
            let (u, v) = (unit(yaw), unit(yaw + 90.0));
            let kerb = make::block(
                [(u.x * 2500.0) as f64, (u.y * 2500.0) as f64],
                [1500.0, 2000.0],
                yaw,
                -32.0,
                height,
            )
            .unwrap();
            let (w, s) = world(flat(0, 1), vec![kerb]);
            for dt in RATES {
                let mut count = 0;
                for k in 0..40 {
                    let from = u * (600.0 + k as f32 * 0.4) + v * (k as f32 * 7.0);
                    let mut st = settle(&w, from.x, from.y, 40.0, dt);
                    for _ in 0..(2.0 / dt) as usize {
                        tick(&w, &s, &mut st, &go(yaw), dt);
                    }
                    let on = st.origin.dot(u) > 1100.0;
                    if on {
                        assert!((st.origin.z - (height as f32 + 24.0)).abs() < 0.1, "{st:?}");
                    } else {
                        assert!(st.origin.dot(u) < 1000.0 - 16.0 + 0.1, "{st:?}");
                    }
                    count += u32::from(on);
                }
                let want = if climbs { 40 } else { 0 };
                assert_eq!(
                    count, want,
                    "{yaw} {height} {dt}: {count} of 40 on the kerb"
                );
            }
        }
    }
}

/// The land as a world that does not ask for the slide's step off (as every map): every
/// sweep and contents forwarded, the answer left false. The mover then moves as it did before
/// land asked (the maps' pin, tests/map_movement.rs).
struct Plain<'a>(&'a LandWorld);

impl CollisionWorld for Plain<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        self.0.trace(hull, start, end)
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        self.0.point_contents(hull, point)
    }
}

#[test]
fn without_the_step_off_a_body_pressing_along_a_far_face_at_a_slant_is_held() {
    // What land asks the slide's step off for (docs/WORLD.md 4, "held by rounding"): the same
    // walks through the land as a world that does not ask are held by the face, 147,456 units
    // out, pressing at 20 degrees into a wall turned 30, at both rates (four walks of four
    // before the step existed, package WL2b's log 03); through the land itself none is.
    for dt in RATES {
        let (w, s) = far_wall(147_456.0, 30.0);
        let (mut held, mut slid) = (0, 0);
        for k in 0..4 {
            let plain = press_along(&Plain(&w), (&w, &s), (147_456.0, 30.0, 20.0), k, dt);
            held += usize::from(plain.0.is_some());
            let land = press_along(&w, (&w, &s), (147_456.0, 30.0, 20.0), k, dt);
            slid += usize::from(land.0.is_none());
        }
        println!("{dt}: without the step {held} of 4 held; with it {slid} of 4 slid");
        assert!(
            held > 0,
            "{dt}: nothing held without the step: is it still needed?"
        );
        assert_eq!(slid, 4, "{dt}");
    }
}

#[test]
fn a_land_world_wrapped_as_the_zone_and_the_client_wrap_it_still_asks_for_the_step() {
    use gm_core::collide::{Aabb, Composite, EntityWorld};
    let (w, _) = far_wall(0.0, 30.0);
    let bodies = [Aabb::around(Vec3::new(0.0, 500.0, 24.0), Hull::Player)];
    let tagged = [(7, bodies[0])];
    let dynamic: &dyn CollisionWorld = &w;
    let client = Composite {
        world: dynamic,
        solids: &bodies,
        own: None,
        wards: &[],
    };
    let zone = EntityWorld {
        world: dynamic,
        solids: &tagged,
        ignore: 7,
        passes: &[],
        own: None,
        wards: &[],
        grid: None,
    };
    // Through the trait's `&W` too, as `step_mover` passes its world on.
    fn asks(world: impl CollisionWorld) -> bool {
        world.slide_steps_off()
    }
    assert!(w.slide_steps_off() && asks(&w) && asks(dynamic));
    assert!(client.slide_steps_off() && asks(&client));
    assert!(zone.slide_steps_off() && asks(&zone));
    // A bare ground is a test's world and does not step off; nor does a world that does not
    // say it does.
    assert!(!w.ground().slide_steps_off() && !Plain(&w).slide_steps_off());
}

/// The speed in u/s a body settles at sliding along a wall it presses into at `angle` degrees,
/// `dt` a tick: gm-core's friction (4 a second, doubled by its edge friction, whose trace
/// starts in the floor: docs/WORLD.md 13) against its acceleration (10 times the 320 u/s
/// wished, a second) toward a wish the wall clips each tick. It is the lesser of two fixed
/// points: where a tick's acceleration is all the wish lacks, and where it is the most a tick
/// gives.
fn slide_speed(angle: f64, dt: f64) -> f64 {
    let (s, c) = angle.to_radians().sin_cos();
    let k = 2.0 * 4.0 * dt;
    let most = 10.0 * dt * 320.0;
    (320.0 * c / (1.0 - (1.0 - k) * s * s)).min(most * c / k)
}

/// The land, counted: every sweep forwarded unchanged; the slide's steps off a face counted
/// (a sweep from where the sweep before it stopped at once, `DIST_EPSILON` along that one's
/// normal), with those taken (it met nothing) and the least and most they moved the body.
struct Counted<'a> {
    w: &'a LandWorld,
    last: Cell<Option<(Vec3, Vec3)>>,
    asked: Cell<u32>,
    taken: Cell<u32>,
    moved: Cell<(f32, f32)>,
}

impl<'a> Counted<'a> {
    fn new(w: &'a LandWorld) -> Counted<'a> {
        Counted {
            w,
            last: Cell::new(None),
            asked: Cell::new(0),
            taken: Cell::new(0),
            moved: Cell::new((f32::MAX, 0.0)),
        }
    }
}

impl CollisionWorld for Counted<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let t = self.w.trace(hull, start, end);
        if let Some((from, normal)) = self.last.get()
            && start == from
            && end == from + normal * DIST_EPSILON
        {
            self.asked.set(self.asked.get() + 1);
            if !t.start_solid && !t.all_solid && !t.hit() {
                self.taken.set(self.taken.get() + 1);
                let (lo, hi) = self.moved.get();
                let d = (end - start).length();
                self.moved.set((lo.min(d), hi.max(d)));
            }
        }
        let stopped = t.hit() && t.fraction == 0.0 && !t.start_solid;
        self.last.set(stopped.then_some((start, t.plane_normal)));
        t
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        self.w.point_contents(hull, point)
    }

    fn slide_steps_off(&self) -> bool {
        self.w.slide_steps_off()
    }
}

/// Half the f32 grid's step at `p`, the most one rounding of its x or y moves it.
fn half_step(p: Vec3) -> f32 {
    let a = p.x.abs().max(p.y.abs());
    (f32::from_bits(a.to_bits() + 1) - a) / 2.0
}

/// A straight wall 11,000 units long and 128 thick, its middle `distance` units out along x,
/// turned `yaw` degrees, on level ground that holds it.
fn far_wall(distance: f64, yaw: f64) -> (LandWorld, Vec<Shape>) {
    let column = (distance / 8192.0).floor() as i32;
    let tiles = (column - 1..=column + 1)
        .flat_map(|x| (-1..=0).map(move |y| Tile::flat([x, y], 8192, 128, 0).unwrap()))
        .collect();
    let wall = make::block([distance, 0.0], [5500.0, 64.0], yaw, -32.0, 384.0).unwrap();
    world(Ground::new(tiles).unwrap(), vec![wall])
}

/// One tick of gm-core's movement through `mover` (the world `w`, or a wrapper of it),
/// checked against `w` as `tick` checks.
fn checked<W: CollisionWorld>(
    mover: &W,
    w: &LandWorld,
    s: &[Shape],
    st: &mut PlayerState,
    input: &MoveInput,
    dt: f32,
) {
    player_move(mover, &MoveVars::QUAKE, st, input, dt);
    assert_eq!(
        w.point_contents(Hull::Player, st.origin),
        Contents::Empty,
        "{st:?}"
    );
    let d = world_depth(w.ground(), s, Hull::Player, st.origin, TOUCH);
    assert!(d <= 0.0, "in something by {d}: {st:?}");
}

/// The face a body at `p` meets walking along `v` (the face's normal, near enough): its
/// normal, and where the sweep stopped, `DIST_EPSILON` in front of it.
fn face(w: &LandWorld, p: Vec3, v: Vec3) -> (Vec3, Vec3) {
    let t = w.trace(Hull::Player, p, p + v * 400.0);
    assert!(t.hit() && !t.start_solid, "{t:?}");
    (t.plane_normal, t.end)
}

/// A walk of up to 30 s along a far wall, pressing into it at `angle` degrees, from the
/// `k`th of four places: when it was held (no unit of progress for 2 s), the slowest half
/// second along the wall from 4 s on, and the nearest its box came to the wall's face (in
/// front of the plane the collider reports).
fn press_along<W: CollisionWorld>(
    mover: &W,
    (w, s): (&LandWorld, &[Shape]),
    (distance, yaw, angle): (f64, f64, f64),
    k: usize,
    dt: f32,
) -> (Option<f32>, f32, f32) {
    let (u, v) = (unit(yaw), unit(yaw + 90.0));
    let middle = Vec3::new(distance as f32, 0.0, 0.0);
    let from = middle - u * (5300.0 - 13.0 * k as f32) - v * (150.0 + 0.37 * k as f32);
    let mut st = settle(w, from.x, from.y, 40.0, dt);
    let (normal, stop) = face(w, st.origin, v);
    let input = go(yaw + angle);
    let (mut best, mut since, mut trail) = (f32::MIN, 0usize, Vec::new());
    let mut nearest = f32::MAX;
    for n in 0..(30.0 / dt).round() as usize {
        checked(mover, w, s, &mut st, &input, dt);
        let off = normal.dot(st.origin - stop) + DIST_EPSILON;
        assert!(
            off > -0.01,
            "{distance} {yaw} {angle}: through the wall: {st:?}"
        );
        nearest = nearest.min(off);
        let along = (st.origin - middle).dot(u);
        trail.push(along);
        since = if along > best + 1.0 { 0 } else { since + 1 };
        best = best.max(along);
        if since > (2.0 / dt) as usize {
            return (Some(n as f32 * dt - 2.0), 0.0, nearest);
        }
    }
    let half = (0.5 / dt).round() as usize;
    let first = (4.0 / dt).round() as usize;
    let slowest = (first..trail.len())
        .map(|n| (trail[n] - trail[n - half]) / (half as f32 * dt))
        .fold(f32::MAX, f32::min);
    (None, slowest, nearest)
}

/// A body pressing straight into a far wall for 60 s, from the `k`th of four places near
/// its middle: from 2 s on, the most it moved along the face and away from the face, how far
/// along it ended, and in how many ticks it moved at all.
fn press_straight<W: CollisionWorld>(
    mover: &W,
    (w, s): (&LandWorld, &[Shape]),
    (distance, yaw): (f64, f64),
    k: usize,
    dt: f32,
) -> (f32, f32, f32, usize, f32) {
    let (u, v) = (unit(yaw), unit(yaw + 90.0));
    let middle = Vec3::new(distance as f32, 0.0, 0.0);
    let from = middle + u * (13.0 * k as f32) - v * (150.0 + 0.37 * k as f32);
    let mut st = settle(w, from.x, from.y, 40.0, dt);
    let input = go(yaw + 90.0);
    let settled = (2.0 / dt).round() as usize;
    let (mut at, mut along, mut away, mut moved) = (Vec3::ZERO, 0.0f32, 0.0f32, 0usize);
    for n in 0..(60.0 / dt).round() as usize {
        let before = st.origin;
        checked(mover, w, s, &mut st, &input, dt);
        if n == settled {
            at = st.origin;
        } else if n > settled {
            along = along.max((st.origin - at).dot(u).abs());
            away = away.max(-(st.origin - at).dot(v));
            moved += usize::from(st.origin != before);
        }
    }
    (along, away, (st.origin - at).dot(u), moved, half_step(at))
}

#[test]
fn far_from_the_origin_a_body_slides_along_a_face_at_any_yaw_at_its_slide_s_speed() {
    // The brief's walks (package WL2b): walls turned 1 to 75 degrees and the axes, at the
    // origin, 49,152 and 147,456 units out, pressed into at 5, 20, 45 and 70 degrees, at 64
    // and 20 ticks a second, 30 s each from four places; every tick checked by the oracle.
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for distance in [0.0f64, 49_152.0, 147_456.0] {
        for yaw in [0.0f64, 1.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0] {
            let (w, s) = far_wall(distance, yaw);
            for angle in [5.0f64, 20.0, 45.0, 70.0] {
                for dt in RATES {
                    let want = slide_speed(angle, f64::from(dt)) as f32;
                    let (mut held, mut slowest, mut nearest) = (Vec::new(), f32::MAX, f32::MAX);
                    let c = Counted::new(&w);
                    for k in 0..4 {
                        let (h, least, near) =
                            press_along(&c, (&w, &s), (distance, yaw, angle), k, dt);
                        if let Some(t) = h {
                            held.push(t);
                        } else {
                            slowest = slowest.min(least);
                        }
                        nearest = nearest.min(near);
                    }
                    let (lo, hi) = c.moved.get();
                    let line = format!(
                        "{distance:>7} out, wall {yaw:>2}, pressed at {angle:>2}, {:>2}/s: \
                         held {} of 4 {held:.2?}; slowest half second {slowest:.1} u/s of \
                         {want:.1}; nearest {nearest:.4}; steps {:.1} a second, {:.5} to {:.5}",
                        (1.0 / dt).round(),
                        held.len(),
                        c.taken.get() as f32 / 120.0,
                        if c.taken.get() > 0 { lo } else { 0.0 },
                        hi
                    );
                    if !held.is_empty() || slowest < want * 0.99 {
                        failures.push(line.clone());
                    }
                    lines.push(line);
                }
            }
        }
    }
    println!("{}", lines.join("\n"));
    assert!(
        failures.is_empty(),
        "held or slow:\n{}",
        failures.join("\n")
    );
}

#[test]
fn a_body_pushed_straight_at_a_wall_at_a_slant_stands_still() {
    // Pressing straight into a wall for 60 s, at the origin and 147,456 units out, at 64 and
    // 20 ticks a second: from 2 s on it moves neither along the face nor away from it by more
    // than one rounding of its place (half a step of the f32 grid there).
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for distance in [0.0f64, 147_456.0] {
        for yaw in [0.0f64, 1.0, 15.0, 30.0, 45.0, 60.0, 75.0] {
            let (w, s) = far_wall(distance, yaw);
            for dt in RATES {
                let (mut along, mut away, mut drift, mut moved, mut half) =
                    (0.0f32, 0.0f32, 0.0f32, 0usize, 0.0f32);
                let counted = Counted::new(&w);
                for k in 0..4 {
                    let (a, b, c, m, h) =
                        press_straight(&counted, (&w, &s), (distance, yaw), k, dt);
                    along = along.max(a);
                    away = away.max(b);
                    drift = if c.abs() > drift.abs() { c } else { drift };
                    moved += m;
                    half = half.max(h);
                }
                let line = format!(
                    "{distance:>7} out, wall {yaw:>2}, {:>2}/s: along at most {along:.6}, away at \
                     most {away:.6}, ended {drift:+.6} along; moved in {moved} ticks of 4 walks; \
                     one rounding {half:.6}; steps {:.1} a second",
                    (1.0 / dt).round(),
                    counted.taken.get() as f32 / 240.0
                );
                if along > half || away > half {
                    failures.push(line.clone());
                }
                lines.push(line);
            }
        }
    }
    println!("{}", lines.join("\n"));
    assert!(failures.is_empty(), "moved:\n{}", failures.join("\n"));
}

/// The corners of a solid in quarter units of the land's frame.
fn absolute(s: &Solid) -> Vec<[i64; 2]> {
    s.corners
        .iter()
        .map(|c| {
            [
                i64::from(s.at[0]) * 4 + i64::from(c[0]),
                i64::from(s.at[1]) * 4 + i64::from(c[1]),
            ]
        })
        .collect()
}

#[test]
fn a_ring_of_mitred_stretches_is_closed_and_holds_nobody_at_its_turns() {
    // A curtain round a court (the castle's 36 stretches, the Arena's 32: make::ring), on an
    // oval turning 10 degrees a joint on average and up to 16: every joint, the last's with the
    // first too, shares its two corners exactly between the stretches either side, and is
    // walked past on both sides at both rates, pressing into it, without being held.
    let n = 36;
    let points: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let t = std::f64::consts::TAU * k as f64 / n as f64;
            [6400.0 * t.cos(), 4200.0 * t.sin()]
        })
        .collect();
    let h: Vec<(f64, f64)> = (0..n)
        .map(|k| (-32.0, 320.0 + 16.0 * (k % 2) as f64))
        .collect();
    let solids = make::ring(&points, 48.0, &h).unwrap();
    assert_eq!(solids.len(), n);
    for k in 0..n {
        let (a, b) = (absolute(&solids[k]), absolute(&solids[(k + 1) % n]));
        // A stretch's corners: right at its start, right at its end, left at its end, left at
        // its start; its end's two are the next one's start's.
        assert_eq!((a[1], a[2]), (b[0], b[3]), "joint {k}");
    }
    let (w, s) = world(flat(0, 2), solids.clone());
    let (mut walks, mut slowest) = (0, f32::MAX);
    for joint in 0..n {
        // The line about the joint, as an open line of five points: two stretches either side.
        let line: Vec<[f64; 2]> = (0..5).map(|j| points[(joint + n - 2 + j) % n]).collect();
        for side in [1.0, -1.0] {
            for dt in RATES {
                walks += 1;
                match walk_past(&w, &s, &line, (1, 2), side, dt) {
                    Ok(least) => {
                        assert!(least > 150.0, "joint {joint}, side {side}: {least} u/s");
                        slowest = slowest.min(least);
                    }
                    Err(held) => panic!("joint {joint}, side {side}, {dt}: held: {held:?}"),
                }
            }
        }
    }
    println!("{walks} walks past the ring's {n} joints: none held; slowest {slowest:.1} u/s");
}

#[test]
fn the_parts_of_a_house_share_their_corners_and_a_body_slides_past_where_they_meet() {
    // An L and a court house at yaws of no right angle (make::Lattice): where two parts meet
    // they have the same numbers, each part is a parallelogram whose gable is level along its
    // longer side, and a body walking along the L's outer faces, pressing into them, slides
    // past the joints between its parts.
    use make::{Lattice, Ridge};
    for yaw in [17.3f64, -146.62, 61.0] {
        let lat = Lattice::new([2000.0, -1500.0], 3000.0, 2000.0, yaw);
        let l = [[-0.5, 0.5, -0.5, 0.05], [-0.5, -0.08, 0.05, 0.5]];
        let court = [
            [-0.5, 0.5, -0.5, -0.225],
            [-0.5, 0.5, 0.225, 0.5],
            [-0.5, -0.25, -0.225, 0.225],
            [0.25, 0.5, -0.225, 0.225],
        ];
        for parts in [&l[..], &court[..]] {
            let solids: Vec<Solid> = parts
                .iter()
                .map(|p| {
                    let along = (p[1] - p[0]) * 3000.0 >= (p[3] - p[2]) * 2000.0;
                    let ridge = if along { Ridge::Along } else { Ridge::Across };
                    lat.part(
                        [p[0], p[1]],
                        [p[2], p[3]],
                        -32.0,
                        288.0,
                        Some((160.0, ridge)),
                    )
                    .unwrap()
                })
                .collect();
            // Every corner two parts name by the same fractions is the same point.
            let named: Vec<Vec<([f64; 2], [i64; 2])>> = parts
                .iter()
                .zip(&solids)
                .map(|(p, s)| {
                    let corners = absolute(s);
                    let fractions = [[p[0], p[2]], [p[1], p[2]], [p[1], p[3]], [p[0], p[3]]];
                    fractions
                        .iter()
                        .map(|f| {
                            let q = |v: f64| (v * 4.0).round() as i64;
                            let at = [0, 1].map(|k| {
                                q(lat.centre[k]) + q(f[0] * lat.along[k]) + q(f[1] * lat.across[k])
                            });
                            assert!(corners.contains(&at), "{yaw}: {f:?} not a corner");
                            (*f, at)
                        })
                        .collect()
                })
                .collect();
            for (i, a) in named.iter().enumerate() {
                for b in &named[i + 1..] {
                    for (fa, pa) in a {
                        for (fb, pb) in b {
                            if fa == fb {
                                assert_eq!(pa, pb);
                            }
                        }
                    }
                }
            }
            for s in &solids {
                s.check().unwrap();
            }
        }
        // Along the L's outer faces: its west side (a = -0.5, across both parts) and its
        // south side (b = -0.5), from one end to the other, pressing at 20 degrees.
        let solids: Vec<Solid> = l
            .iter()
            .map(|p| {
                lat.part([p[0], p[1]], [p[2], p[3]], -32.0, 288.0, None)
                    .unwrap()
            })
            .collect();
        let (w, s) = world(flat(0, 1), solids);
        let u = unit(yaw);
        let v = unit(yaw - 90.0);
        let c = Vec3::new(2000.0, -1500.0, 0.0);
        for dt in RATES {
            for (from, heading, into) in [
                // Along the west side (a = -0.5, both parts), from b = -0.45 across the joint at
                // b = 0.05 to past b = 0.45, its box a few units off the face (an upright box
                // at a yaw reaches 16 to 23 units towards it).
                (c - u * 1530.0 - v * 900.0, yaw - 90.0, 1.0),
                // And back.
                (c - u * 1530.0 + v * 900.0, yaw + 90.0, -1.0),
            ] {
                let mut st = settle(&w, from.x, from.y, 40.0, dt);
                let mut trail = Vec::new();
                for _ in 0..(6.0 / dt) as usize {
                    tick(&w, &s, &mut st, &go(heading + into * 20.0), dt);
                    trail.push(st.origin);
                    // Never into the wall's side while beside it (past its end it turns the
                    // corner, pressed into it).
                    let rel = st.origin - c;
                    if rel.dot(v).abs() < 960.0 {
                        assert!(rel.dot(u) < -1515.0, "{yaw} {dt}: {st:?}");
                    }
                }
                let half = (0.5 / dt) as usize;
                let along: Vec<usize> = (0..trail.len() - half)
                    .filter(|&k| (trail[k + half] - c).dot(v).abs() < 900.0)
                    .collect();
                assert!(along.len() > half, "{yaw} {dt}: never along the side");
                let least = along
                    .iter()
                    .map(|&k| (trail[k + half] - trail[k]).truncate().length() / 0.5)
                    .fold(f32::MAX, f32::min);
                assert!(least > 150.0, "{yaw} {dt} {heading}: caught, {least} u/s");
            }
        }
    }
}
