//! gm-core's own movement among solids (docs/WORLD.md 2.2 and 4): along a wall at a slant,
//! into a corner, along a curved wall of many stretches, beside a house on a slope, up a kerb.
//! Every tick the body is checked against the oracle: never in the ground or a solid.

mod common;

use common::{Shape, highest_under, shape, world_depth};
use glam::Vec3;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::trace::{CollisionWorld, Contents, Hull};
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
    assert!(by_rounding.len() <= walks / 200, "{by_rounding:?}");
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

#[test]
fn far_from_the_origin_a_body_pressing_along_a_face_at_a_slant_is_held_sooner() {
    // A measurement for docs/WORLD.md 3 and 4: a body pressing into a straight wall at 20
    // degrees and sliding along it, for up to 30 s, with the wall's middle at a distance
    // from the origin. Where the face is not along an axis, the rounding of each new position
    // moves the body to and from the face by up to half a step of the f32 there; the hull
    // tracer lets a sweep end anywhere in front of a face, and once a body is within that
    // step of it, its next move along the face rounds into it and every sweep stops at once:
    // it is held until it turns away. Along an axis the clipped velocity runs exactly along
    // the face and nothing rounds across it. Asserted: along the axes, never held at any
    // distance; the rest is printed, as the time to the first hold (s).
    let mut report = Vec::new();
    for distance in [0.0f64, 16_384.0, 49_152.0, 147_456.0] {
        let column = (distance / 8192.0).floor() as i32;
        let tiles = (column - 1..=column + 1)
            .flat_map(|x| (-1..=0).map(move |y| Tile::flat([x, y], 8192, 128, 0).unwrap()))
            .collect();
        let ground = Ground::new(tiles).unwrap();
        for yaw in [0.0f64, 90.0, 1.0, 30.0, 45.0] {
            let wall = make::block([distance, 0.0], [5000.0, 64.0], yaw, -32.0, 384.0).unwrap();
            let (w, s) = world(ground.clone(), vec![wall]);
            let (u, v) = (unit(yaw), unit(yaw + 90.0));
            let middle = Vec3::new(distance as f32, 0.0, 0.0);
            let dt = 1.0 / 64.0;
            // Four walks a case, from four places a tick can start.
            let mut held = Vec::new();
            for k in 0..4 {
                let from = middle - u * (4500.0 - 13.0 * k as f32) - v * (150.0 + 0.37 * k as f32);
                let mut st = settle(&w, from.x, from.y, 40.0, dt);
                let (mut best, mut since) = (f32::MIN, 0usize);
                for n in 0..(30.0 / dt) as usize {
                    tick(&w, &s, &mut st, &go(yaw + 20.0), dt);
                    let along = (st.origin - middle).dot(u);
                    since = if along > best + 1.0 { 0 } else { since + 1 };
                    best = best.max(along);
                    if since > (2.0 / dt) as usize {
                        held.push(n as f32 * dt - 2.0);
                        break;
                    }
                    if along > 4500.0 {
                        break;
                    }
                }
            }
            if yaw == 0.0 || yaw == 90.0 {
                assert!(
                    held.is_empty(),
                    "{distance} {yaw}: an axis held a body: {held:?}"
                );
            }
            report.push((distance, yaw, held));
        }
    }
    for (distance, yaw, held) in &report {
        let times: Vec<String> = held.iter().map(|t| format!("{t:.2}")).collect();
        println!(
            "{distance:>9} units out, yaw {yaw:>4}: {} of 4 walks held, after {} s",
            held.len(),
            times.join(", ")
        );
    }
}
