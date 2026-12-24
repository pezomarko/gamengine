//! The tile's height scale (docs/WORLD.md 2.1): quarter units, or half units on a tile that
//! rises more than 512 m, so that the mountain faces of the world keep their height.

mod common;

use common::{HULLS, depth, highest_under};
use glam::Vec3;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::noise::{ONE, ValueNoise};
use gm_land::tile::MAX_RISE;
use gm_land::{Ground, Scale, Tile, TileError, file};

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Tiles of quarter units, with the bytes WL1's writer gave them (commit 99d9e585, before
/// the height scale): rolling land, the highest a quarter-unit tile goes (65,535 quarter
/// units), a level tile of another grid, and a fine tile with holes.
fn quarter_tiles() -> Vec<(&'static str, Tile, (usize, u64))> {
    let noise = ValueNoise::new(11);
    let rolling = Tile::from_fn([0, 0], 8192, 128, |x, y| {
        (noise.fractal(x, y, 8192, 4) * 4 * 1200 / ONE) as i32 + 4 * 2000
    })
    .unwrap();
    let tallest = Tile::from_fn([-3, 16], 8192, 128, |x, _| {
        let k = (x + 3 * 8192) / 128;
        (k * 65_535 / 64) as i32 + 4 * 1000
    })
    .unwrap();
    let flat = Tile::flat([-1, 7], 4800, 96, -37).unwrap();
    let mut fine = Tile::from_fn([2, -5], 64, 1, |x, y| ((x * 7 + y * 13) % 100) as i32).unwrap();
    fine.set_hole(3, 4, true);
    fine.set_hole(63, 63, true);
    vec![
        ("rolling", rolling, (3200, 0x0e0d_9ed4_643f_92b6)),
        ("tallest", tallest, (83, 0xe52c_3643_e85e_9b3a)),
        ("flat", flat, (69, 0x1449_3d86_739d_e0f7)),
        ("fine", fine, (468, 0xea57_acac_b94a_0c5f)),
    ]
}

#[test]
fn a_tile_of_quarter_units_is_written_to_the_same_bytes_as_before() {
    for (name, tile, pinned) in quarter_tiles() {
        assert_eq!(tile.scale(), Scale::Quarter, "{name}");
        let bytes = file::write(&tile);
        assert_eq!((bytes.len(), fnv(&bytes)), pinned, "{name}");
        // The header's flags stay nought: nothing in the file says "quarter units".
        assert_eq!(&bytes[6..8], &[0, 0], "{name}");
        assert_eq!(file::read(&bytes).unwrap().tile, tile, "{name}");
    }
    let (_, tallest, _) = &quarter_tiles()[1];
    let q = tallest.to_quarters();
    let rise = q.iter().max().unwrap() - q.iter().min().unwrap();
    assert_eq!(
        rise, MAX_RISE,
        "the tallest tile rises as far as quarter units go"
    );
}

/// The mountain face north of a valley, as the world's mountain row has it: the tile at
/// column -3, row 16 holds a level valley floor in its south, at 30 m, and a face that rises
/// from 2,048 units north of its south edge to 853 m, 823 m over the floor. Its southern
/// neighbour is valley floor in quarter units. Heights on the face's tile are whole half
/// units, its south edge included, which the neighbour shares.
fn mountain() -> Ground {
    let noise = ValueNoise::new(0x6d74);
    let (x0, y0) = (-3 * 8192i64, 16 * 8192i64);
    // Integer arithmetic only, so the land and its pinned bytes are the same everywhere.
    let height = move |x: i64, y: i64| -> i32 {
        let v = y - y0;
        let floor = 30 * 32 * 4 + (noise.fractal(x, y, 2048, 3) * 4 * 24 / ONE);
        let q = if v <= 2048 {
            floor
        } else {
            // From the floor up 823 m to the north edge, as the square of the way up (a
            // walkable foot, then a face), with ribs of noise across it.
            let (w, run) = (v - 2048, 6144i64);
            let face = 823 * 32 * 4 * w * w / (run * run);
            let ribs = noise.fractal(x, y, 1024, 3) * 4 * 200 / ONE * w / run;
            floor + face + ribs
        };
        if v >= 0 && x >= x0 && x <= x0 + 8192 {
            (q & !1) as i32 // whole half units on the face's tile, its edges included
        } else {
            q as i32
        }
    };
    let face = Tile::from_fn([-3, 16], 8192, 128, height).unwrap();
    let valley = Tile::from_fn([-3, 15], 8192, 128, height).unwrap();
    Ground::new(vec![face, valley]).unwrap()
}

#[test]
fn a_tile_that_rises_823_metres_is_written_read_and_walked() {
    let g = mountain();
    let face = g.tile([-3, 16]).unwrap();
    assert_eq!(face.scale(), Scale::Half);
    assert_eq!(g.tile([-3, 15]).unwrap().scale(), Scale::Quarter);
    let q = face.to_quarters();
    let rise = (q.iter().max().unwrap() - q.iter().min().unwrap()) as f64 / 4.0 / 32.0;
    println!("the face's tile rises {rise:.2} m");
    assert!((823.0..1024.0).contains(&rise), "{rise} m");
    // Written, read back, the same tile; the bytes pinned as the format's.
    let bytes = file::write(face);
    assert_eq!(&bytes[6..8], &[1, 0], "the half-unit flag");
    let read = file::read(&bytes).unwrap();
    assert_eq!(&read.tile, face);
    assert_eq!(file::write(&read.tile), bytes);
    println!("823 m tile: {} bytes, {:#x}", bytes.len(), fnv(&bytes));
    assert_eq!((bytes.len(), fnv(&bytes)), PINNED_FACE);
    // Every height is exact: the highest is a whole number of half units in units.
    let top = (0..=64)
        .flat_map(|j| (0..=64).map(move |i| (i, j)))
        .map(|(i, j)| face.height(i, j))
        .fold(f32::MIN, f32::max);
    assert_eq!((top * 2.0).fract(), 0.0);

    // Dropped anywhere, from 300 units over the ground to 300 under it, a box stops where
    // the highest ground under it meets its bottom (the oracle's, which knows no planes).
    // Up to 27,000 units high an f32 is a multiple of 1/512 and the end is rounded there:
    // the difference is judged in steps of the f32 at the end's height (a drop from 40,000
    // units, tried first, rounds its fraction by up to 0.005 units, whatever the ground).
    let mut rng = Rng::new(823);
    let (mut worst, mut worst_steps) = (0.0f64, 0.0f64);
    for hull in HULLS {
        for _ in 0..1500 {
            let x = rng.range_f32(-3.0 * 8192.0 + 40.0, -2.0 * 8192.0 - 40.0);
            let y = rng.range_f32(15.0 * 8192.0 + 40.0, 17.0 * 8192.0 - 40.0);
            let (lo, hi) = (
                Vec3::new(x, y, 0.0) + hull.mins(),
                Vec3::new(x, y, 0.0) + hull.maxs(),
            );
            let under =
                highest_under(&g, lo.x.into(), lo.y.into(), hi.x.into(), hi.y.into()).unwrap();
            let z = under as f32 - hull.mins().z;
            let t = g.trace(hull, Vec3::new(x, y, z + 300.0), Vec3::new(x, y, z - 300.0));
            assert!(t.hit(), "{x} {y}");
            let touch = t.end.z - gm_core::collide::DIST_EPSILON / t.plane_normal.z + hull.mins().z;
            let apart = (f64::from(touch) - under).abs();
            let step = f64::from(t.end.z.next_up() - t.end.z);
            worst = worst.max(apart);
            worst_steps = worst_steps.max(apart / step);
        }
    }
    println!(
        "largest difference from the oracle on the face: {worst:.6} units, {worst_steps:.2} \
         steps of the f32 there"
    );
    assert!(worst_steps < 4.0, "{worst} units, {worst_steps} steps");

    // Walked: along the valley floor across the seam between the two tiles and back, and
    // up the floor into the foot of the face, at 64 and 20 ticks a second: never in the
    // ground, never stopped on the floor, and held by the face.
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        for (from, yaw, ticks) in [
            ([-23_000.0f32, 130_700.0f32], 90.0f32, 1.6),
            ([-21_000.0, 131_400.0], 270.0, 1.6),
            ([-20_000.0, 131_500.0], 0.0, 3.0),
            ([-22_500.0, 132_100.0], 80.0, 9.0),
        ] {
            let ticks = (ticks / dt) as usize;
            let w = walk(&g, from, yaw, dt, ticks);
            println!("{dt:.4} s ticks, from {from:?} facing {yaw}: {w:?}");
            assert!(w.deepest < 2e-3, "{from:?} {yaw}: in the ground {w:?}");
            if yaw != 80.0 {
                assert!(w.slowest > 280.0, "{from:?} {yaw}: slowed {w:?}");
            } else {
                // Up the floor and the walkable foot of the face, until the face is too steep
                // to stand on: there it holds the body, which goes no farther up.
                let foot = 131_072.0 + 2048.0;
                assert!(w.reached_y > foot + 400.0, "{w:?}");
                assert!(w.reached_y < foot + 1200.0, "climbed the face: {w:?}");
                assert!(w.last_second_up < 40.0, "not held by the face: {w:?}");
            }
        }
    }
}

const PINNED_FACE: (usize, u64) = (3514, 0x0b27_ac01_4877_9383);

#[derive(Debug)]
struct Walked {
    deepest: f64,
    slowest: f32,
    reached_y: f32,
    /// How far north the body got in the walk's last second, in units.
    last_second_up: f32,
}

fn walk(g: &Ground, from: [f32; 2], yaw: f32, dt: f32, ticks: usize) -> Walked {
    let [x, y] = from;
    let top = highest_under(
        g,
        f64::from(x) - 16.0,
        f64::from(y) - 16.0,
        f64::from(x) + 16.0,
        f64::from(y) + 16.0,
    )
    .unwrap();
    let mut st = PlayerState::new(Vec3::new(x, y, top as f32 + 25.0));
    for _ in 0..(0.5 / dt) as usize {
        player_move(g, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
    }
    let input = MoveInput {
        yaw,
        forward: 1.0,
        ..Default::default()
    };
    let mut out = Walked {
        deepest: f64::NEG_INFINITY,
        slowest: f32::MAX,
        reached_y: f32::MIN,
        last_second_up: 0.0,
    };
    let mut trail = Vec::new();
    for k in 0..ticks {
        player_move(g, &MoveVars::QUAKE, &mut st, &input, dt);
        assert_eq!(
            g.point_contents(Hull::Player, st.origin),
            Contents::Empty,
            "{k}: {st:?}"
        );
        out.deepest = out.deepest.max(depth(g, Hull::Player, st.origin, 1e-3));
        out.reached_y = out.reached_y.max(st.origin.y);
        trail.push(st.origin);
        let window = (0.5 / dt) as usize;
        if k >= window + (0.25 / dt) as usize {
            let across = (st.origin - trail[k - window]).truncate().length();
            out.slowest = out.slowest.min(across / (window as f32 * dt));
        }
    }
    let second = (1.0 / dt) as usize;
    out.last_second_up = trail[trail.len() - 1].y - trail[trail.len() - 1 - second].y;
    out
}

#[test]
fn a_tile_is_of_half_units_only_where_it_needs_the_range() {
    // Even heights that rise 512 m or less stay quarter units: the same bytes as before.
    let even = Tile::from_fn([0, 0], 512, 32, |x, _| (x * 64) as i32).unwrap();
    assert_eq!(even.scale(), Scale::Quarter);
    // Past 512 m (65,535 quarter units), half units, and every height must be one.
    let high = Tile::from_fn([0, 0], 512, 32, |x, _| (x * 200) as i32).unwrap();
    assert_eq!(high.scale(), Scale::Half);
    assert_eq!(high.height(16, 3), 512.0 * 200.0 / 4.0);
    let odd = Tile::from_fn([0, 0], 512, 32, |x, _| (x * 200) as i32 + 1);
    assert!(matches!(odd, Err(TileError::HalfUnits(_))), "{odd:?}");
    // Past 1,024 m (131,070 quarter units), refused.
    let higher = Tile::from_fn([0, 0], 512, 32, |x, _| (x * 300) as i32);
    assert!(matches!(higher, Err(TileError::Rise { .. })), "{higher:?}");
    for e in [odd.unwrap_err(), higher.unwrap_err()] {
        let s = e.to_string();
        assert!(s.starts_with(char::is_uppercase) && s.ends_with('.'), "{s}");
    }
    // A file of half units with a flag beyond the ones this build knows is refused.
    let mut bytes = file::write(&high);
    bytes[6] |= 4;
    let e = file::read(&bytes).unwrap_err();
    assert!(matches!(e, file::FileError::Flags(5)), "{e}");
}
