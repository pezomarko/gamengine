//! The land's answers, to the bit (docs/WORLD.md 4): a digest of every number of the traces
//! of 54,000 sweeps over rough ground with holes, over a world of solids on rolling land and
//! through a piece, each from whole numbers alone (no yaw is turned, so no sine is asked).
//!
//! Pinned on `main` before the first review's fixes (package RWF1, 2026-12-25) and the same
//! after them: no fix moved an answer that was right. And a world told the tiles its land
//! lists, holding every one of them, answers as a world that was told nothing.

mod common;

use std::path::Path;

use common::{HULLS, Hills, rolling};
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents};
use gm_land::piece::Piece;
use gm_land::{Ground, LandWorld, Roof, Solid};

const TILES: [[i32; 2]; 4] = [[0, 0], [1, 0], [0, 1], [1, 1]];

/// Rough land with 40 holes a tile, as tests/property.rs has it.
fn rough() -> Ground {
    let hills = Hills {
        seed: 77,
        period: 4096,
        octaves: 4,
        relief: 3000,
        middle: 3500,
    };
    let mut tiles = rolling(&TILES, 8192, 128, hills).tiles().to_vec();
    for t in &mut tiles {
        for k in 0..40u32 {
            t.set_hole((k * 37 + 11) % 64, (k * 23 + 5) % 64, true);
        }
    }
    Ground::new(tiles).unwrap()
}

/// Rolling land a body can stand on, about 600 units up.
fn gentle() -> Ground {
    let hills = Hills {
        seed: 5,
        period: 8192,
        octaves: 3,
        relief: 300,
        middle: 600,
    };
    rolling(&TILES, 8192, 128, hills)
}

/// Solids of every kind from whole numbers: boxes along the axes and at a slant (the second
/// across the four tiles' corner), a gable, a spire, a low fence that bolts pass.
fn solids() -> Vec<Solid> {
    let solid = |at: [i32; 3], corners: &[[i32; 2]], top: i32, roof: Roof, clip: bool| Solid {
        at,
        corners: corners.to_vec(),
        base: -800,
        top,
        roof,
        clip,
    };
    let square = [[-400, -300], [400, -300], [400, 300], [-400, 300]];
    let slanted = [[-500, -100], [300, -400], [500, 100], [-300, 400]];
    let mut out = Vec::new();
    for k in 0..40i32 {
        let at = [4000 + 420 * (k % 8), 7300 + 430 * (k / 8), 600];
        out.push(match k % 5 {
            0 => solid(at, &square, 500, Roof::Flat, false),
            1 => solid(at, &slanted, 700, Roof::Flat, false),
            2 => solid(
                at,
                &slanted,
                400,
                Roof::Gable {
                    eaves: 0,
                    rise: 300,
                },
                false,
            ),
            3 => {
                let apex = Roof::Apex {
                    at: [20, -30],
                    rise: 900,
                };
                solid(at, &square, 100, apex, false)
            }
            _ => solid(at, &square, 60, Roof::Flat, true),
        });
    }
    out
}

/// The test room in the air over the land, so that only the piece answers about it.
fn room() -> Piece {
    let map = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    let bsp = Bsp::load(Path::new(map)).expect("the committed test room");
    Piece::new(
        "test_room",
        bsp,
        [12_000, 3000, 9000],
        [-192, -128, -16],
        [192, 128, 144],
    )
    .unwrap()
}

/// FNV-1a 64 of every number of the traces of `each` sweeps of each hull in `world`, from
/// places in the box `lo..hi` (its heights taken over `over`'s ground, where one is given), a
/// third of them short, a third long and a third downward.
fn digest(
    world: &dyn CollisionWorld,
    over: Option<&Ground>,
    seed: u64,
    each: u32,
    (lo, hi): (Vec3, Vec3),
) -> u64 {
    let mut rng = Rng::new(seed);
    let (mut stopped, mut started) = (0u32, 0u32);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut fold = |v: u32| {
        for b in v.to_le_bytes() {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for hull in HULLS {
        for n in 0..each {
            let (x, y) = (rng.range_f32(lo.x, hi.x), rng.range_f32(lo.y, hi.y));
            let ground = over.and_then(|g| g.height_at(x, y)).unwrap_or(0.0);
            let start = Vec3::new(x, y, ground + rng.range_f32(lo.z, hi.z));
            let reach = [8.0, 400.0, 120.0][(n % 3) as usize];
            let down = if n % 3 == 2 { 6.0 } else { 0.3 };
            let to = start
                + Vec3::new(
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach * down, reach * 0.3),
                );
            let t = world.trace(hull, start, to);
            stopped += u32::from(t.hit());
            started += u32::from(t.start_solid);
            for v in [t.fraction, t.end.x, t.end.y, t.end.z, t.plane_dist] {
                fold(v.to_bits());
            }
            for v in t.plane_normal.to_array() {
                fold(v.to_bits());
            }
            let solid = world.point_contents(hull, t.end) == Contents::Solid;
            fold(u32::from(t.start_solid) | u32::from(t.all_solid) << 1 | u32::from(solid) << 2);
        }
    }
    println!(
        "{} sweeps, {stopped} stopped, {started} started in solid: {hash:#018x}",
        3 * each
    );
    hash
}

/// The three digests: the bare ground, the world of solids, and about the piece.
fn digests(ground: &Ground, world: &LandWorld) -> [u64; 3] {
    let about = |lo: [f32; 3], hi: [f32; 3]| (Vec3::from_array(lo), Vec3::from_array(hi));
    [
        digest(
            ground,
            Some(ground),
            1,
            6000,
            about([100.0, 100.0, -10.0], [16_200.0, 16_200.0, 200.0]),
        ),
        digest(
            world,
            Some(world.ground()),
            2,
            6000,
            about([3500.0, 6800.0, -10.0], [7800.0, 9600.0, 300.0]),
        ),
        digest(
            world,
            None,
            3,
            6000,
            about([11_700.0, 2800.0, 8950.0], [12_300.0, 3200.0, 9200.0]),
        ),
    ]
}

/// As `main` answered at 12650a21, before the review's fixes.
const PINNED: [u64; 3] = [
    0xbdb6_0722_933b_8fd0,
    0x66fe_c8f5_7901_fb39,
    0x0bc1_5120_e6ab_3023,
];

#[test]
fn the_land_answers_to_the_bit_as_before_the_first_review_s_fixes() {
    let world = LandWorld::with(gentle(), solids(), vec![room()]).unwrap();
    let got = digests(&rough(), &world);
    assert_eq!(got, PINNED, "{got:#018x?}");
    // Told the tiles its land lists, and holding each of them: the same world, the same
    // answers (a zone's world, and `LandDir::world`'s).
    let (ground, world) = (rough().with_listed(TILES), world.with_listed(TILES));
    assert_eq!(digests(&ground, &world), PINNED);
}
