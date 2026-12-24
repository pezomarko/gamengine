//! gm-core's own movement walking land for thousands of ticks (docs/WORLD.md 4).
//!
//! "Stops nowhere the hull tracer would not stop it" is judged so: the ground here is a floor
//! everywhere (every triangle's normal z at least 0.7) and has no hole and no face steeper,
//! so a map of the same ground would stop a walker nowhere: any stop is the collider's.

mod common;

use common::{Hills, depth, highest_under, rolling, steepest};
use glam::Vec3;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::{Ground, Tile};

/// Nine tiles around the land's origin, so walks cross tile edges and corners.
fn nine() -> Vec<[i32; 2]> {
    (-1..=1)
        .flat_map(|y| (-1..=1).map(move |x| [x, y]))
        .collect()
}

/// What a walk found.
#[derive(Debug, Default)]
struct Walked {
    ticks: usize,
    /// The slowest stretch of 32 ticks, u/s across the ground.
    slowest: f32,
    /// The deepest the box got into the ground (the oracle's), units.
    deepest: f64,
    /// Ticks off the ground.
    airborne: usize,
    distance: f32,
}

/// Put a body on the ground at `from`, then walk it facing `yaw` for `ticks` ticks.
fn walk(g: &Ground, from: [f32; 2], yaw: f32, dt: f32, ticks: usize) -> Walked {
    let [x, y] = from;
    let top = highest_under(
        g,
        f64::from(x) - 16.0,
        f64::from(y) - 16.0,
        f64::from(x) + 16.0,
        f64::from(y) + 16.0,
    )
    .expect("ground under the start");
    let mut st = PlayerState::new(Vec3::new(x, y, top as f32 + 25.0));
    let vars = MoveVars::QUAKE;
    for _ in 0..(0.5 / dt) as usize {
        player_move(g, &vars, &mut st, &MoveInput::default(), dt);
    }
    let input = MoveInput {
        yaw,
        forward: 1.0,
        ..Default::default()
    };
    let window = 32;
    let mut trail = Vec::with_capacity(ticks);
    let mut out = Walked {
        ticks,
        slowest: f32::MAX,
        deepest: f64::NEG_INFINITY,
        ..Default::default()
    };
    let start = st.origin;
    for k in 0..ticks {
        player_move(g, &vars, &mut st, &input, dt);
        trail.push(st.origin);
        out.deepest = out.deepest.max(depth(g, Hull::Player, st.origin, 1e-3));
        assert_eq!(
            g.point_contents(Hull::Player, st.origin),
            Contents::Empty,
            "{k}: {st:?}"
        );
        out.airborne += usize::from(!st.on_ground);
        // Past the start's acceleration, every stretch of 32 ticks.
        if k >= window + 16 {
            let across = (st.origin - trail[k - window]).truncate().length();
            out.slowest = out.slowest.min(across / (window as f32 * dt));
        }
    }
    out.distance = (st.origin - start).truncate().length();
    out
}

fn rolling_nine(side: u32, spacing: u32) -> Ground {
    // Hills of up to 62 m either side of the middle, four octaves from 256 m down, as steep
    // as a floor allows (normal z 0.75 at the steepest when this was written, 41 degrees):
    // a floor everywhere, as the test checks first.
    let hills = Hills {
        seed: 21,
        period: 8192,
        octaves: 4,
        relief: 2000,
        middle: 3000,
    };
    let g = rolling(&nine(), side, spacing, hills);
    let least = steepest(&g);
    assert!(
        (0.7..0.8).contains(&least),
        "not as steep as a floor allows: normal z {least}"
    );
    g
}

/// The walks on the nine tiles of side `s` (the land from -s to 2s each way): along the
/// cells' sides; along their diagonals and across them, each through two corners where four
/// tiles meet; at odd angles; along the edge between two rows of tiles and between two
/// columns.
fn walks(s: f32) -> Vec<([f32; 2], f32)> {
    vec![
        ([-0.9 * s, 0.3 * s], 0.0),
        ([0.3 * s, -0.9 * s], 90.0),
        ([1.9 * s, 0.6 * s], 180.0),
        ([0.6 * s, 1.9 * s], 270.0),
        ([-0.9 * s, -0.9 * s], 45.0),
        ([1.9 * s, 1.9 * s], 225.0),
        ([1.9 * s, -0.9 * s], 135.0),
        ([-0.9 * s, 1.9 * s], 315.0),
        ([-0.9 * s, -0.2 * s], 17.0),
        ([1.6 * s, 1.9 * s], 251.5),
        ([-0.9 * s, 0.0], 0.0),
        ([s, -0.9 * s], 90.0),
    ]
}

fn check(name: &str, g: &Ground, side: f32, dt: f32, ticks: usize) {
    let mut worst = Walked {
        slowest: f32::MAX,
        deepest: f64::NEG_INFINITY,
        ..Default::default()
    };
    let mut total = 0;
    for (from, yaw) in walks(side) {
        let w = walk(g, from, yaw, dt, ticks);
        assert!(
            w.deepest < 2e-3,
            "{name}: fell into the ground: {from:?} {yaw}: {w:?}"
        );
        assert!(
            w.slowest > 150.0,
            "{name}: stuck or slowed: {from:?} {yaw}: {w:?}"
        );
        worst.slowest = worst.slowest.min(w.slowest);
        worst.deepest = worst.deepest.max(w.deepest);
        worst.airborne += w.airborne;
        worst.distance += w.distance;
        total += w.ticks;
    }
    println!(
        "{name}: {total} ticks; slowest 32 ticks {:.1} u/s; deepest {:.6}; airborne {} ticks; \
         {:.0} units walked",
        worst.slowest, worst.deepest, worst.airborne, worst.distance
    );
}

#[test]
fn a_body_walks_rolling_land_without_falling_through_or_sticking() {
    let g = rolling_nine(8192, 128);
    check("rolling, 64 a second", &g, 8192.0, 1.0 / 64.0, 3000);
    check("rolling, 20 a second", &g, 8192.0, 1.0 / 20.0, 1000);
}

#[test]
fn a_tile_of_another_side_and_spacing_walks_the_same() {
    // 4,800 units a side with heights 96 apart: neither a power of two.
    let g = rolling_nine(4800, 96);
    check("4800 by 96, 64 a second", &g, 4800.0, 1.0 / 64.0, 1800);
    check("4800 by 96, 20 a second", &g, 4800.0, 1.0 / 20.0, 560);
}

#[test]
fn a_body_keeps_its_speed_on_level_land() {
    for (side, spacing) in [(8192, 128), (4800, 96)] {
        let tiles = nine()
            .into_iter()
            .map(|at| Tile::flat(at, side, spacing, 4 * 300).unwrap())
            .collect();
        let g = Ground::new(tiles).unwrap();
        for dt in [1.0 / 64.0, 1.0 / 20.0] {
            for (from, yaw) in walks(side as f32) {
                let [x, y] = from;
                let mut st = PlayerState::new(Vec3::new(x, y, 330.0));
                let input = MoveInput {
                    yaw,
                    forward: 1.0,
                    ..Default::default()
                };
                let ticks = (side as f32 * 1.8 / 320.0 / dt) as usize;
                let mut rest = None;
                for k in 0..ticks {
                    player_move(&g, &MoveVars::QUAKE, &mut st, &input, dt);
                    if k as f32 * dt > 0.5 {
                        assert!(st.on_ground, "{st:?}");
                        assert!(
                            (st.ground_speed() - 320.0).abs() < 1e-3,
                            "{k} {yaw}: {st:?}"
                        );
                        // At rest DIST_EPSILON over the plane, or on it where a fall ended
                        // exactly there (an end on a plane is open): and so for good.
                        let z = *rest.get_or_insert(st.origin.z);
                        assert!((324.0..=324.031_25).contains(&z), "{st:?}");
                        assert_eq!(st.origin.z, z, "{st:?}");
                    }
                }
            }
        }
    }
}
