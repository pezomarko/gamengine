//! The same sweeps on the same ground moved far from the frame's origin (docs/WORLD.md 3).
//! There f32 rounds to 1/64 unit; the collider works in the cell's own coordinates after a
//! subtraction that is exact, so only the end's last rounding should differ.

mod common;

use common::{HULLS, steepest};
use glam::Vec3;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::Ground;

/// Hills on 2 by 2 tiles of `side` whose south-west corner is `at` tiles from the origin.
fn hills(side: u32, spacing: u32, at: [i32; 2]) -> Ground {
    shaped(side, spacing, at, 4096, 1800)
}

/// The same, of octaves from `period` down and `relief` units either side.
fn shaped(side: u32, spacing: u32, at: [i32; 2], period: u32, relief: i64) -> Ground {
    let tiles: Vec<[i32; 2]> = (0..2)
        .flat_map(|y| (0..2).map(move |x| [at[0] + x, at[1] + y]))
        .collect();
    // The same hills wherever they are: the noise is taken in the tiles' own frame.
    let shift = [
        i64::from(at[0]) * i64::from(side),
        i64::from(at[1]) * i64::from(side),
    ];
    let noise = gm_land::noise::ValueNoise::new(31);
    let height = |x: i64, y: i64| {
        let n = noise.fractal(x - shift[0], y - shift[1], period, 4);
        (n * 4 * relief / gm_land::noise::ONE) as i32 + 4 * 2500
    };
    Ground::new(
        tiles
            .into_iter()
            .map(|t| gm_land::Tile::from_fn(t, side, spacing, height).unwrap())
            .collect(),
    )
    .unwrap()
}

/// Rounded to 1/64: a point that is the same point at the origin and 147,456 units away.
fn grid(v: f32) -> f32 {
    (v * 64.0).round() / 64.0
}

struct Far {
    sweeps: u32,
    hits: u32,
    /// The largest distance between the two ends, the far one moved back, in units.
    largest: f32,
    over_a_64th: u32,
}

fn compare(near: &Ground, far: &Ground, by: Vec3, on_grid: bool, seed: u64) -> Far {
    let mut rng = Rng::new(seed);
    let side = near.side() as f32;
    let mut out = Far {
        sweeps: 0,
        hits: 0,
        largest: 0.0,
        over_a_64th: 0,
    };
    for hull in HULLS {
        for _ in 0..4000 {
            let pick = |rng: &mut Rng| {
                let (x, y) = (
                    rng.range_f32(100.0, 2.0 * side - 100.0),
                    rng.range_f32(100.0, 2.0 * side - 100.0),
                );
                let z = near.height_at(x, y).unwrap() + rng.range_f32(-40.0, 200.0);
                let p = Vec3::new(x, y, z);
                if on_grid { p.map(grid) } else { p }
            };
            let (start, end) = (pick(&mut rng), pick(&mut rng));
            let end = start + (end - start) * rng.range_f32(0.01, 0.3);
            let end = if on_grid { end.map(grid) } else { end };
            let a = near.trace(hull, start, end);
            let b = far.trace(hull, start + by, end + by);
            out.sweeps += 1;
            assert_eq!(a.start_solid, b.start_solid, "{hull:?} {start} {end}");
            if a.start_solid {
                continue;
            }
            out.hits += u32::from(a.hit());
            let apart = (b.end - by - a.end).abs().max_element();
            out.largest = out.largest.max(apart);
            out.over_a_64th += u32::from(apart > 1.0 / 64.0);
            if on_grid {
                // The same sweep in the cell's coordinates: the same plane, to the bit.
                assert_eq!(
                    (a.hit(), a.plane_normal, a.fraction),
                    (b.hit(), b.plane_normal, b.fraction)
                );
            }
            assert_eq!(far.point_contents(hull, b.end), Contents::Empty, "{b:?}");
        }
    }
    out
}

#[test]
fn the_same_sweeps_far_from_the_origin_end_within_a_64th() {
    // 18 tiles of 8,192 is 147,456 units: past 144,000, in the same binade (131,072 to
    // 262,144), where an f32 is a multiple of 1/64. And tiles of 4,800 moved 30 of them,
    // which is 144,000 itself.
    let cases = [
        (8192, 128, [18, 0]),
        (8192, 128, [0, 18]),
        (8192, 128, [18, 18]),
        (4800, 96, [30, 0]),
        (4800, 96, [0, 30]),
        (4800, 96, [30, 30]),
    ];
    for (side, spacing, at) in cases {
        let near = hills(side, spacing, [0, 0]);
        let far = hills(side, spacing, at);
        let by = Vec3::new(
            (at[0] * side as i32) as f32,
            (at[1] * side as i32) as f32,
            0.0,
        );
        for on_grid in [true, false] {
            let r = compare(&near, &far, by, on_grid, 40 + at[0] as u64);
            println!(
                "{side} by {spacing}, moved {by}, {}: {} sweeps, {} hits; largest difference \
                 {:.6} units ({:.2} of a 64th), {} over a 64th",
                if on_grid {
                    "on a 64th's grid"
                } else {
                    "anywhere"
                },
                r.sweeps,
                r.hits,
                r.largest,
                r.largest * 64.0,
                r.over_a_64th
            );
            if on_grid {
                assert!(r.largest <= 1.0 / 128.0, "{}", r.largest);
            }
        }
    }
}

#[test]
fn a_walk_far_from_the_origin_is_the_walk_at_the_origin_within_rounding() {
    // gm-core's movement itself rounds far away (a position there is a multiple of 1/64),
    // so the walk drifts from the same walk at the origin. On hills as steep as a floor
    // allows, far away it must still never be in the ground nor slowed, and go as far.
    let near = shaped(8192, 128, [0, 0], 8192, 2000);
    let far = shaped(8192, 128, [18, 18], 8192, 2000);
    assert!(steepest(&far) >= 0.7, "{}", steepest(&far));
    let by = Vec3::new(147_456.0, 147_456.0, 0.0);
    let mut drift: f32 = 0.0;
    for yaw in [0.0f32, 45.0, 100.0, 200.0, 290.0] {
        let from = Vec3::new(
            8192.0,
            8192.0,
            near.height_at(8192.0, 8192.0).unwrap() + 80.0,
        );
        let (mut a, mut b) = (PlayerState::new(from), PlayerState::new(from + by));
        let input = MoveInput {
            yaw,
            forward: 1.0,
            ..Default::default()
        };
        let (mut went_near, mut went_far) = (0.0f32, 0.0f32);
        let mut trail = Vec::new();
        for k in 0..1500 {
            let (was_a, was_b) = (a.origin, b.origin);
            player_move(&near, &MoveVars::QUAKE, &mut a, &input, 1.0 / 64.0);
            player_move(&far, &MoveVars::QUAKE, &mut b, &input, 1.0 / 64.0);
            went_near += (a.origin - was_a).truncate().length();
            went_far += (b.origin - was_b).truncate().length();
            drift = drift.max((b.origin - by - a.origin).length());
            assert_eq!(
                far.point_contents(Hull::Player, b.origin),
                Contents::Empty,
                "{k}"
            );
            trail.push(b.origin);
            if k >= 64 {
                let across = (b.origin - trail[k - 32]).truncate().length() * 2.0;
                assert!(across > 150.0, "{k} {yaw}: {across} u/s, {b:?}");
            }
        }
        assert!(
            (went_far - went_near).abs() < 0.02 * went_near,
            "{yaw}: {went_near} {went_far}"
        );
    }
    println!("largest drift from the same walk at the origin: {drift:.4} units");
}

/// What `f` gives, if it returns within `limit`.
fn within<T: Send + 'static>(
    limit: std::time::Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(limit).ok()
}

#[test]
fn a_sweep_to_a_place_far_outside_the_land_returns() {
    // Review RW1, F3: the tiles a sweep's box reaches were walked whether the land has them
    // or not, 2^31 columns of them for a coordinate that is not finite, so the sweep never
    // returned. Whatever the answer for such a place, it comes at once.
    for (name, far) in [
        ("4,194,304 units (the land's reach)", 4_194_304.0f32),
        ("1e9 units", 1e9),
        ("1e12 units", 1e12),
        ("the largest f32", f32::MAX),
        ("infinity", f32::INFINITY),
        ("not a number", f32::NAN),
    ] {
        for to in [
            Vec3::new(far, 100.0, 60.0),
            Vec3::new(-far, far, 60.0),
            Vec3::new(100.0, -far, -far),
        ] {
            let begun = std::time::Instant::now();
            let done = within(std::time::Duration::from_secs(20), move || {
                let g =
                    Ground::new(vec![gm_land::Tile::flat([0, 0], 8192, 128, 0).unwrap()]).unwrap();
                // The same ground with a box on it, as a world: its solids' buckets too.
                let block = gm_land::make::block([900.0, 100.0], [40.0, 40.0], 30.0, 0.0, 96.0);
                let w = gm_land::LandWorld::new(g.clone(), vec![block.unwrap()]).unwrap();
                let start = Vec3::new(100.0, 100.0, 60.0);
                let mut answers = Vec::new();
                for hull in HULLS {
                    answers.push(g.trace(hull, start, to).fraction);
                    // And from there, and a point there: the same loop.
                    answers.push(g.trace(hull, to, start).fraction);
                    let _ = g.point_contents(hull, to);
                    let _ = (w.trace(hull, start, to), w.trace(hull, to, start));
                    let _ = w.point_contents(hull, to);
                }
                answers
            });
            match done {
                Some(fractions) => println!(
                    "{name}, to {to}: fractions {fractions:?} in {:.3} s",
                    begun.elapsed().as_secs_f64()
                ),
                None => panic!("{name}, to {to}: the sweeps had not returned after 20 s"),
            }
        }
    }
}
