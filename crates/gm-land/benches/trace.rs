//! The land's collider beside the hull tracer (gm-bsp/benches/trace.rs), in one run: the
//! sweeps a mover makes most (gm-core/src/movement.rs) from a body at rest, for the three
//! hulls, in the test room, in the town, on level land and on rolling land; and a second of
//! gm-core's own walking in each.
//!
//! - `step`: one tick's move across at 320 u/s and 64 ticks a second, 5 units.
//! - `ground`: the check for ground under the body, 1 unit down.
//! - `up`: a step's move up a slope (the room's ramp, a slope of the town, of the hills).
//! - `across`: gm-bsp's own long sweep across the room, (376, -246) units, 16 over the rest.
//! - `walk/...`: 64 ticks of `player_move` running ahead from rest (divide by 64).

use criterion::{Criterion, criterion_group, criterion_main};
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::noise::{ONE, ValueNoise};
use gm_land::{Ground, Tile};
use std::hint::black_box;
use std::path::Path;
use std::time::Duration;

const MAPS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built/");

/// Where a body of `hull` comes to rest dropped at `(x, y)` from `z`.
fn rest(world: &dyn CollisionWorld, hull: Hull, at: [f32; 3]) -> Vec3 {
    let [x, y, z] = at;
    world
        .trace(hull, Vec3::new(x, y, z), Vec3::new(x, y, -10_000.0))
        .end
}

/// A world to sweep: where a body stands on the level, where on a slope and which way is up
/// it, and which way it walks.
struct Place<'a> {
    name: &'a str,
    world: &'a dyn CollisionWorld,
    level: [f32; 3],
    slope: [f32; 3],
    uphill: Vec3,
    walk_yaw: f32,
}

fn sweeps(c: &mut Criterion, p: &Place) {
    for (hull, label) in [
        (Hull::Point, "point"),
        (Hull::Player, "player"),
        (Hull::Crouch, "crouch"),
    ] {
        let at = rest(p.world, hull, p.level);
        let on = rest(p.world, hull, p.slope);
        let list = [
            ("step", at, at + Vec3::new(5.0, 0.0, 0.0)),
            ("ground", at, at - Vec3::Z),
            ("up", on, on + p.uphill * 5.0),
            (
                "across",
                at + Vec3::Z * 16.0,
                at + Vec3::new(376.0, -246.0, 16.0),
            ),
        ];
        for (sweep, start, end) in list {
            c.bench_function(&format!("{}/{label}/{sweep}", p.name), |b| {
                b.iter(|| black_box(p.world.trace(hull, black_box(start), black_box(end))))
            });
        }
    }
    let from = PlayerState::new(rest(p.world, Hull::Player, p.level));
    let input = MoveInput {
        yaw: p.walk_yaw,
        forward: 1.0,
        ..Default::default()
    };
    c.bench_function(&format!("walk/{}/64 ticks", p.name), |b| {
        b.iter(|| {
            let mut st = from;
            for _ in 0..64 {
                player_move(&p.world, &MoveVars::QUAKE, &mut st, &input, 1.0 / 64.0);
            }
            black_box(st)
        })
    });
}

fn bench(c: &mut Criterion) {
    let room = Bsp::load(Path::new(&format!("{MAPS}test_room.bsp"))).expect("the test room");
    let town = Bsp::load(Path::new(&format!("{MAPS}town.bsp"))).expect("the town");
    let level = Ground::new(vec![Tile::flat([0, 0], 8192, 128, 0).unwrap()]).unwrap();
    // Hills as steep as a floor allows, on four tiles; the slope where a hill rises east most.
    let noise = ValueNoise::new(21);
    let hills = Ground::new(
        [[0, 0], [1, 0], [0, 1], [1, 1]]
            .map(|at| {
                Tile::from_fn(at, 8192, 128, |x, y| {
                    (noise.fractal(x, y, 8192, 4) * 4 * 2000 / ONE) as i32 + 4 * 3000
                })
                .unwrap()
            })
            .to_vec(),
    )
    .unwrap();
    let rise = |x: f32, y: f32| {
        hills.height_at(x + 8.0, y).unwrap() - hills.height_at(x - 8.0, y).unwrap()
    };
    let uphill = (0..400)
        .map(|k| (2000.0 + k as f32 * 31.0, 6000.0 + k as f32 * 17.0))
        .max_by(|a, b| rise(a.0, a.1).total_cmp(&rise(b.0, b.1)))
        .unwrap();
    let places = [
        Place {
            name: "room",
            world: &room,
            level: [-176.0, 96.0, 40.0],
            slope: [32.0, -128.0, 100.0],
            uphill: Vec3::X,
            walk_yaw: 0.0,
        },
        Place {
            name: "town",
            world: &town,
            level: [-320.0, -256.0, 40.0],
            slope: [-800.0, -160.0, 400.0],
            uphill: Vec3::NEG_X,
            walk_yaw: 30.0,
        },
        Place {
            name: "level",
            world: &level,
            level: [1000.5, 1000.5, 40.0],
            slope: [3000.25, 5000.75, 40.0],
            uphill: Vec3::X,
            walk_yaw: 30.0,
        },
        Place {
            name: "hills",
            world: &hills,
            level: [5000.3, 3000.7, 9000.0],
            slope: [uphill.0, uphill.1, 9000.0],
            uphill: Vec3::X,
            walk_yaw: 30.0,
        },
    ];
    for p in &places {
        sweeps(c, p);
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2));
    targets = bench
}
criterion_main!(benches);
