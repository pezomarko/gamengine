//! Measurements, run by hand in a release build; each prints its numbers and judges nothing
//! unless it says so. Written by the first review of the land (RW1, 2026-12-24).
//!
//! ```sh
//! cargo run -q -p gm-tools --locked -- land build pair --out target/land/pair
//! GM_LAND_PAIR=$PWD/target/land/pair cargo test --release -p gm-land --locked --test measure -- \
//!     --ignored --nocapture --test-threads 1
//! ```

use std::path::Path;
use std::time::Instant;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::piece::Piece;
use gm_land::world::Parts;
use gm_land::{Ground, LandDir, LandWorld, Tile};

/// The directory of the built pair, from `GM_LAND_PAIR`.
fn pair() -> LandDir {
    let dir = std::env::var("GM_LAND_PAIR").expect("GM_LAND_PAIR=the built pair's directory");
    LandDir::open(Path::new(&dir)).unwrap()
}

fn rss_kb() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

/// Nanoseconds a call of `f`, the best of five rounds of `n` calls.
fn ns_each(n: usize, mut f: impl FnMut(usize)) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let begun = Instant::now();
        for k in 0..n {
            f(k);
        }
        best = best.min(begun.elapsed().as_nanos() as f64 / n as f64);
    }
    best
}

#[test]
#[ignore = "a measurement: needs GM_LAND_PAIR and a release build"]
fn measure_the_pair() {
    let (rss0, _) = rss_kb();
    let begun = Instant::now();
    let land = pair();
    println!(
        "manifest: {} tiles, {} pieces, {} zones, opened in {:.1} ms",
        land.manifest.tiles.len(),
        land.manifest.pieces.len(),
        land.manifest.zones.len(),
        begun.elapsed().as_secs_f64() * 1e3
    );
    for z in &land.manifest.zones {
        let o = &z.outline;
        let area2: i64 = (0..o.len())
            .map(|k| {
                let (p, q) = (o[k], o[(k + 1) % o.len()]);
                i64::from(p[0]) * i64::from(q[1]) - i64::from(q[0]) * i64::from(p[1])
            })
            .sum();
        println!(
            "zone {}: {} corners, turning {}",
            z.key,
            o.len(),
            if area2 > 0 {
                "counter-clockwise"
            } else {
                "clockwise"
            }
        );
    }
    // The whole land as one world.
    let begun = Instant::now();
    let w = land.world().unwrap();
    let whole = begun.elapsed().as_secs_f64();
    let (rss1, hwm1) = rss_kb();
    println!(
        "LandDir::world(): {:.2} s; {} tiles, {} solids; RSS {} MB before, {} MB after (peak {} MB)",
        whole,
        w.ground().tiles().len(),
        w.solids().len(),
        rss0 / 1024,
        rss1 / 1024,
        hwm1 / 1024
    );
    // The densest tile, by its file's solids.
    let mut counts: Vec<([i32; 2], usize)> = land
        .manifest
        .tiles
        .iter()
        .map(|t| (t.at, land.tile(t.at).unwrap().data.solids.len()))
        .collect();
    counts.sort_by_key(|c| std::cmp::Reverse(c.1));
    println!("densest tiles: {:?}", &counts[..5]);
    let with_solids = counts.iter().filter(|c| c.1 > 0).count();
    println!("{with_solids} tiles carry solids");
    for (name, at) in [("densest", counts[0].0), ("fifth densest", counts[4].0)] {
        let nine: Vec<[i32; 2]> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| [at[0] + dx, at[1] + dy]))
            .filter(|a| land.manifest.tiles.iter().any(|t| t.at == *a))
            .collect();
        let mut best = f64::MAX;
        let mut solids = 0;
        for _ in 0..3 {
            let begun = Instant::now();
            let near = land.world_of(&nine).unwrap();
            best = best.min(begun.elapsed().as_secs_f64());
            solids = near.solids().len();
        }
        println!(
            "world_of 3x3 about the {name} tile {at:?}: {:.1} ms, {solids} solids (with the \
             files' reading and every piece)",
            best * 1e3
        );
        // The same without the disk: the parts read once, the world made of them again.
        let parts = || Parts {
            tiles: nine
                .iter()
                .map(|&a| land.tile(a).map(|r| (r.tile, r.data)).unwrap())
                .collect(),
            ..Parts::default()
        };
        let p = parts();
        let begun = Instant::now();
        let again = LandWorld::from_parts(p).unwrap();
        println!(
            "  LandWorld::from_parts alone (tiles read before, no piece): {:.1} ms, {} solids",
            begun.elapsed().as_secs_f64() * 1e3,
            again.solids().len()
        );
    }
    // Sweeps where the solids are densest, and over bare land.
    let side = land.manifest.side as f32;
    let mut rng = Rng::new(99);
    for (name, at) in [
        ("densest tile", counts[0].0),
        ("fifth densest", counts[4].0),
        ("a tile without solids", counts[counts.len() - 1].0),
    ] {
        let corner = Vec3::new(at[0] as f32 * side, at[1] as f32 * side, 0.0);
        // Standing places on the tile: dropped onto whatever is there.
        let mut places = Vec::new();
        while places.len() < 256 {
            let (x, y) = (
                corner.x + rng.range_f32(100.0, side - 100.0),
                corner.y + rng.range_f32(100.0, side - 100.0),
            );
            let Some(g) = w.ground_at(x, y) else { continue };
            let from = Vec3::new(x, y, g.height + 3000.0);
            let t = w.trace(Hull::Player, from, Vec3::new(x, y, g.height - 100.0));
            if !t.start_solid && t.hit() {
                places.push(t.end);
            }
        }
        let step = ns_each(20_000, |k| {
            let p = places[k % places.len()];
            std::hint::black_box(w.trace(Hull::Player, p, p + Vec3::new(5.0, 0.0, 0.0)));
        });
        let down = ns_each(20_000, |k| {
            let p = places[k % places.len()];
            std::hint::black_box(w.trace(Hull::Player, p, p - Vec3::Z));
        });
        let mut lines = String::new();
        for reach in [512.0f32, 2048.0, 6144.0] {
            let n = 2000;
            let ns = ns_each(n, |k| {
                let p = places[k % places.len()] + Vec3::Z * 22.0;
                let q = places[(k * 7 + 3) % places.len()];
                let dir = (q - p).truncate().normalize_or_zero();
                let to = p + Vec3::new(dir.x * reach, dir.y * reach, 0.0);
                std::hint::black_box(w.trace(Hull::Point, p, to));
            });
            lines.push_str(&format!(" {reach} u: {ns:.0} ns;"));
        }
        println!(
            "{name} {at:?}: a tick's step {step:.0} ns, the ground check {down:.0} ns; a level \
             sight line from the eye:{lines}"
        );
    }
}

/// Review RW1, F4: what pieces far from a sweep cost it. Each piece's bounds are asked
/// before the piece is (`LandWorld` keeps them); before that every piece was, on every sweep.
#[test]
#[ignore = "a measurement: needs a release build"]
fn measure_what_far_pieces_cost_every_sweep() {
    let ground = || {
        Ground::new(
            [[-1, -1], [0, -1], [-1, 0], [0, 0]]
                .map(|at| Tile::flat(at, 8192, 128, 0).unwrap())
                .to_vec(),
        )
        .unwrap()
    };
    let map = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    let bsp = Bsp::load(Path::new(map)).expect("the committed test room");
    let place = Vec3::new(-3000.0, -3000.0, 24.03125);
    for count in [0usize, 1, 10, 50, 200] {
        let pieces: Vec<Piece> = (0..count)
            .map(|k| {
                // Far from where the sweeps are: 4,000 units east and beyond.
                let at = [4000 + 600 * (k as i32 % 6), 600 * (k as i32 / 6) - 3000, 16];
                Piece::new(
                    &format!("room_{k:03}"),
                    bsp.clone(),
                    at,
                    [-192, -128, -16],
                    [192, 128, 144],
                )
                .unwrap()
            })
            .collect();
        let w = LandWorld::with(ground(), Vec::new(), pieces).unwrap();
        let step = ns_each(200_000, |k| {
            let p = place + Vec3::new((k % 64) as f32, 0.0, 0.0);
            std::hint::black_box(w.trace(Hull::Player, p, p + Vec3::new(5.0, 0.0, 0.0)));
        });
        let down = ns_each(200_000, |k| {
            let p = place + Vec3::new((k % 64) as f32, 0.0, 0.0);
            std::hint::black_box(w.trace(Hull::Player, p, p - Vec3::Z));
        });
        println!("{count} far pieces: a tick's step {step:.1} ns, the ground check {down:.1} ns");
    }
}

/// Review RW1, F6: what the tiles a land lists and a world does not hold cost a sweep. A
/// window of 3 by 3 level tiles of a land that lists 38 by 39, as the pair's sheet does
/// (1,473 not held), against the same nine tiles told nothing: in the window's middle, and
/// a step and a half from the side of a tile that has not come.
#[test]
#[ignore = "a measurement: needs a release build"]
fn measure_what_tiles_that_have_not_come_cost_a_sweep() {
    let window = || {
        let tiles = (-1..=1)
            .flat_map(|y| (-1..=1).map(move |x| Tile::flat([x, y], 8192, 128, 0).unwrap()))
            .collect();
        LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
    };
    let sheet = (-20..19).flat_map(|y| (-19..19).map(move |x| [x, y]));
    let (untold, told) = (window(), window().with_listed(sheet));
    println!("{} tiles listed and not held", told.ground().unheld().len());
    for (name, place) in [
        ("the window's middle", Vec3::new(4000.0, 4000.0, 24.03125)),
        (
            "beside the side",
            Vec3::new(2.0 * 8192.0 - 90.0, 4000.0, 24.03125),
        ),
    ] {
        for (which, w) in [("told nothing", &untold), ("told", &told)] {
            let step = ns_each(200_000, |k| {
                let p = place + Vec3::new((k % 64) as f32, 0.0, 0.0);
                std::hint::black_box(w.trace(Hull::Player, p, p + Vec3::new(5.0, 0.0, 0.0)));
            });
            let down = ns_each(200_000, |k| {
                let p = place + Vec3::new((k % 64) as f32, 0.0, 0.0);
                std::hint::black_box(w.trace(Hull::Player, p, p - Vec3::Z));
            });
            let sight = ns_each(20_000, |k| {
                let p = place + Vec3::new((k % 64) as f32, 0.0, 22.0);
                std::hint::black_box(w.trace(Hull::Point, p, p + Vec3::new(1500.0, 900.0, 0.0)));
            });
            println!(
                "{name}, {which}: a tick's step {step:.1} ns, the ground check {down:.1} ns, a \
                 sight line of 1,750 u {sight:.1} ns"
            );
        }
    }
}

/// F1 on the generated pair: from the North Gate's bounds' faces outward, a sweep that
/// starts on the face against the same sweep started 1/64 outside it.
#[test]
#[ignore = "needs GM_LAND_PAIR"]
fn the_north_gate_s_bounds_faces_stop_nothing() {
    let land = pair();
    let gate = land.manifest.pieces[0].clone();
    // The gate and the tiles about it are all a sweep of 2,000 units needs.
    let side = land.manifest.side as i32;
    let (cx, cy) = (
        gate.offset[0].div_euclid(side),
        gate.offset[1].div_euclid(side),
    );
    let near: Vec<[i32; 2]> = (-1..=1)
        .flat_map(|dy| (-1..=1).map(move |dx| [cx + dx, cy + dy]))
        .collect();
    let w = land.world_of(&near).unwrap();
    let floor = gate.offset[2] as f32;
    println!(
        "piece {}: offset {:?}, bounds {:?} to {:?}",
        gate.name, gate.offset, gate.mins, gate.maxs
    );
    let (mut asked, mut differ) = (0, 0);
    for (name, y, out) in [
        ("south", (gate.offset[1] + gate.mins[1]) as f32, -1.0f32),
        ("north", (gate.offset[1] + gate.maxs[1]) as f32, 1.0f32),
    ] {
        for x in [-96.0f32, -48.0, 0.0, 48.0, 96.0] {
            for (hull, z) in [
                (Hull::Point, floor + 46.0),
                (Hull::Player, floor + 24.03125),
            ] {
                for reach in [5.0f32, 64.0, 200.0, 2000.0] {
                    let on = Vec3::new(gate.offset[0] as f32 + x, y, z);
                    let beyond = on + Vec3::new(0.0, out / 64.0, 0.0);
                    let step = Vec3::new(0.0, out * reach, 0.0);
                    let (a, b) = (
                        w.trace(hull, on, on + step),
                        w.trace(hull, beyond, beyond + step),
                    );
                    asked += 1;
                    if a.start_solid || b.start_solid {
                        continue;
                    }
                    let (far_a, far_b) = (a.fraction * reach, b.fraction * reach);
                    if (far_a - far_b).abs() > 0.1 {
                        differ += 1;
                        println!(
                            "{name} face, x {x}, {hull:?}, {reach} units outward: from the face \
                             it goes {far_a:.2} (normal {}), from 1/64 outside {far_b:.2}",
                            a.plane_normal
                        );
                    }
                }
            }
        }
    }
    println!("{differ} of {asked} sweeps go another way from the face than from beside it");
    assert_eq!(differ, 0, "a bounds' face stopped a sweep");
}
