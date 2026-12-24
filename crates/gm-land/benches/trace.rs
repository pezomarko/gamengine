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
//!
//! And the same in a land world with solids (package WL2): `street`, a street of a city of
//! 1,552 houses with gable roofs on level land, the body between the two rows (its `up` is
//! a step onto a kerb along the street's side); `wall`, beside a curved wall of 247 mitred
//! stretches, the body walking along it pressing into it.

use criterion::{Criterion, criterion_group, criterion_main};
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::noise::{ONE, ValueNoise};
use gm_land::{Ground, LandWorld, Solid, Tile, make};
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
    let city = street();
    let curve = wall();
    let lands = [
        Place {
            name: "street",
            world: &city,
            level: [8000.3, 2400.7, 40.0],
            slope: [8000.3, 2146.0, 40.0],
            uphill: Vec3::NEG_Y,
            walk_yaw: 0.0,
        },
        Place {
            name: "wall",
            world: &curve.0,
            level: [curve.1[0], curve.1[1], 40.0],
            slope: [curve.1[0], curve.1[1], 40.0],
            uphill: Vec3::new(curve.2[0], curve.2[1], 0.0),
            walk_yaw: curve.3,
        },
    ];
    for p in &lands {
        sweeps(c, p);
    }
}

/// Level land of 3 by 3 tiles with a city of 1,552 houses in rows along 16 streets running
/// east, 20 m (640 units) wide, every 1,600 units north: each house 200 to 700 units along
/// the street and 300 to 500 deep, turned up to 4 degrees, a gable roof over eaves 192 to
/// 480 high, gaps of 8 to 40 between them; and a kerb of 16 along the south side of the
/// street the body stands in (y 2,400: from 2,080 to 2,128).
fn street() -> LandWorld {
    let tiles = (0..3)
        .flat_map(|y| (0..3).map(move |x| Tile::flat([x, y], 8192, 128, 0).unwrap()))
        .collect();
    let ground = Ground::new(tiles).unwrap();
    let mut houses: Vec<Solid> = Vec::new();
    let mut k = 0u64;
    let mut unit = || {
        k += 1;
        let mut z = k.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 31)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    'rows: for street in 0..16 {
        let y = 800.0 + 1600.0 * street as f64;
        for side in [-1.0f64, 1.0] {
            let mut x = 100.0;
            while x < 24_000.0 {
                let (len, depth) = (200.0 + 500.0 * unit(), 300.0 + 200.0 * unit());
                let centre = [x + len / 2.0, y + side * (320.0 + depth / 2.0 + 8.0)];
                let yaw = 8.0 * unit() - 4.0;
                let eaves = 192.0 + 288.0 * unit();
                let house = make::house(
                    centre,
                    [len / 2.0, depth / 2.0],
                    yaw,
                    -32.0,
                    eaves,
                    len > depth,
                    128.0,
                );
                houses.push(house.unwrap());
                if houses.len() == 1552 {
                    break 'rows;
                }
                x += len + 8.0 + 32.0 * unit();
            }
        }
    }
    assert_eq!(houses.len(), 1552);
    houses.push(
        make::block(
            [8000.0, 2400.0 - 320.0 + 24.0],
            [4000.0, 24.0],
            0.0,
            -32.0,
            16.0,
        )
        .unwrap(),
    );
    LandWorld::new(ground, houses).unwrap()
}

/// A curved wall of 247 mitred stretches 192 to 576 units long on level land, turning 330
/// degrees in all; where the body stands beside it, which way along it is, and the yaw it
/// walks at, 20 degrees into it.
fn wall() -> (LandWorld, [f32; 2], [f32; 2], f32) {
    let mut p = [0.0f64, -15_000.0];
    let mut heading = 0.0f64;
    let mut points = vec![p];
    for k in 0..247 {
        let golden = (k as f64 * 0.618_033_988_75).fract();
        let len = 192.0 + 384.0 * golden;
        let (s, c) = heading.to_radians().sin_cos();
        p = [p[0] + len * c, p[1] + len * s];
        points.push(p);
        heading += 330.0 / 247.0 * (0.2 + 1.6 * ((k as f64 * 0.414_213_562_37).fract()));
    }
    let heights: Vec<(f64, f64)> = (0..247)
        .map(|k| (-32.0, 384.0 + 16.0 * (k % 3) as f64))
        .collect();
    let stretches = make::wall(&points, 64.0, &heights).unwrap();
    let tiles = (-3..3)
        .flat_map(|y| (-3..3).map(move |x| Tile::flat([x, y], 8192, 128, 0).unwrap()))
        .collect();
    let world = LandWorld::new(Ground::new(tiles).unwrap(), stretches).unwrap();
    // Beside stretch 40, on the inside of the turn, 100 units from its line.
    let (a, b) = (points[40], points[41]);
    let along = [(b[0] - a[0]) as f32, (b[1] - a[1]) as f32];
    let len = (along[0] * along[0] + along[1] * along[1]).sqrt();
    let along = [along[0] / len, along[1] / len];
    let at = [
        a[0] as f32 - along[1] * 100.0,
        a[1] as f32 + along[0] * 100.0,
    ];
    let yaw = along[1].atan2(along[0]).to_degrees() - 20.0;
    (world, at, along, yaw)
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2));
    targets = bench
}
criterion_main!(benches);
