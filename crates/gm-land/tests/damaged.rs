//! The readers against damaged files (docs/WORLD.md 14): every byte of the sections changed,
//! lengths and counts set to edge values, parts cut and repeated, a header changed, a length
//! that lies. A reader may refuse a file, with a sentence; it may not panic or hang. Written
//! by the first review of the land (RW1, 2026-12-24). Each runs a share of the review's count
//! in the suite and the whole of it when asked
//! (`cargo test --release -p gm-land --test damaged -- --ignored`).

mod common;

use std::time::{Duration, Instant};

use common::HULLS;
use glam::Vec3;
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::file::{self, Instance, Look, TileData};
use gm_land::land::{FileEntry, Manifest, Paint, PieceEntry, TileEntry};
use gm_land::regions::{Water, Zone, water_at, zone_at};
use gm_land::world::Parts;
use gm_land::{Ground, LandWorld, Roof, Solid, SolidError, Tile, make};

/// Damage `body` in place, as a fuzzer would: bytes, whole numbers at edge values, a cut, a
/// repeat.
fn damage(rng: &mut Rng, body: &mut Vec<u8>) {
    let edge32 = [
        0u32,
        1,
        2,
        0xff,
        0x100,
        0xffff,
        0x1_0000,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
        0xffff_ffff,
        0xffff_fff8,
        0x00ff_ffff,
        0x0100_0000,
    ];
    for _ in 0..=rng.below(3) {
        if body.is_empty() {
            return;
        }
        let at = rng.below(body.len() as u32) as usize;
        match rng.below(8) {
            0 | 1 => body[at] = rng.below(256) as u8,
            2 => body[at] = [0x00, 0xff, 0x7f, 0x80][rng.below(4) as usize],
            3 | 4 => {
                let v = edge32[rng.below(edge32.len() as u32) as usize].to_le_bytes();
                for (k, b) in v.iter().enumerate() {
                    if at + k < body.len() {
                        body[at + k] = *b;
                    }
                }
            }
            5 => body.truncate(at),
            6 => {
                let n = (rng.below(64) as usize).min(body.len() - at);
                let chunk = body[at..at + n].to_vec();
                body.splice(at..at, chunk);
            }
            _ => {
                let v = (rng.next_u32()).to_le_bytes();
                for (k, b) in v.iter().enumerate() {
                    if at + k < body.len() {
                        body[at + k] = *b;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Finding: an apex far from its solid overflows i32 in Solid::check.
// ---------------------------------------------------------------------------------------

fn spire_tile() -> (Tile, Solid) {
    let tile = Tile::flat([0, 0], 512, 64, 0).unwrap();
    let spire = Solid {
        at: [100, 100, 0],
        corners: vec![[-40, -40], [40, -40], [40, 40], [-40, 40]],
        base: 0,
        top: 0,
        roof: Roof::Apex {
            at: [0, 0],
            rise: 80,
        },
        clip: false,
    };
    (tile, spire)
}

#[test]
fn a_tile_whose_spire_s_apex_is_far_away_is_refused_with_a_sentence() {
    let (tile, spire) = spire_tile();
    let bytes = file::write_with(
        &tile,
        &TileData {
            solids: vec![spire],
            ..TileData::default()
        },
    )
    .unwrap();
    // The sections, inflated; the apex's place is the two i32 after the solid's flags, corner
    // count, origin, base and top: SOLD's bytes are count (4), flags (1), corners (1),
    // origin (12), base and top (8), then the apex (8) and its rise (4).
    let mut body = miniz_oxide::inflate::decompress_to_vec_zlib(&bytes[file::HEADER_BYTES..])
        .expect("the tile's own sections");
    let sold = body
        .windows(4)
        .position(|w| w == file::SOLIDS)
        .expect("a SOLD section");
    let apex = sold + 8 + 4 + 1 + 1 + 12 + 8;
    for (name, value) in [("i32::MIN", i32::MIN), ("i32::MAX", i32::MAX)] {
        body[apex..apex + 4].copy_from_slice(&value.to_le_bytes());
        let mut damaged = bytes[..file::HEADER_BYTES].to_vec();
        damaged.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&body, 9));
        let read = std::panic::catch_unwind(|| file::read(&damaged));
        match read {
            Ok(Err(e)) => println!("apex x = {name}: refused: {e}"),
            Ok(Ok(_)) => panic!("apex x = {name}: the tile was read"),
            Err(_) => panic!(
                "apex x = {name}: file::read panicked (an i32 subtraction in Solid::check) \
                 where the contract says refused with a sentence"
            ),
        }
    }
}

/// Before the apex was held as the corners are, the apex test of `Solid::check` wrapped in a
/// release build (no overflow checks) and took this leaning footprint, its apex 536 million
/// units west of it, for a spire; a debug build panicked. Run it in both:
/// `cargo test [--release] -p gm-land --test damaged a_spire_whose_apex`.
#[test]
fn a_spire_whose_apex_is_half_a_billion_units_away_is_refused_in_a_debug_and_a_release_build() {
    let spire = Solid {
        at: [0, 0, 0],
        corners: vec![[0, 0], [100, 0], [300, 100], [200, 100]],
        base: 0,
        top: 0,
        roof: Roof::Apex {
            at: [i32::MIN + 150, 50],
            rise: 80,
        },
        clip: false,
    };
    let checked = spire.check();
    println!("Solid::check(): {checked:?}");
    let level = Ground::new(vec![Tile::flat([0, 0], 2048, 128, 0).unwrap()]).unwrap();
    let w = LandWorld::new(level, vec![spire]);
    println!("LandWorld::new: {:?}", w.as_ref().map(|w| w.solids().len()));
    if let Ok(w) = w {
        for (x, y) in [(40.0f32, 10.0f32), (-500.0, 10.0), (60.0, 60.0)] {
            let t = w.trace(Hull::Point, Vec3::new(x, y, 500.0), Vec3::new(x, y, 0.5));
            println!(
                "a point dropped at ({x}, {y}): fraction {} normal {}",
                t.fraction, t.plane_normal
            );
        }
    }
    assert_eq!(checked, Err(SolidError::Far(i64::from(i32::MIN) + 150)));
    let sentence = checked.unwrap_err().to_string();
    assert!(
        sentence.starts_with(char::is_uppercase) && sentence.ends_with('.'),
        "{sentence}"
    );
}

fn rich_tile() -> Vec<u8> {
    let noise = gm_land::noise::ValueNoise::new(3);
    let mut tile = Tile::from_fn([0, 0], 1024, 64, |x, y| {
        (noise.fractal(x, y, 512, 3) * 4 * 200 / gm_land::noise::ONE) as i32
    })
    .unwrap();
    tile.set_hole(3, 4, true);
    tile.set_hole(15, 15, true);
    let mut fence = make::block([300.0, 700.0], [100.0, 4.0], 12.0, 0.0, 40.0).unwrap();
    fence.clip = true;
    let solids = vec![
        make::block([200.0, 200.0], [60.0, 40.0], 30.0, -50.0, 96.0).unwrap(),
        make::house([600.0, 300.0], [90.0, 50.0], 17.0, -50.0, 60.0, true, 40.0).unwrap(),
        make::spire([500.0, 800.0], [40.0, 40.0], 5.0, 0.0, 120.0).unwrap(),
        make::prism([800.0, 800.0], 30.0, 8, 0.0, -20.0, 30.0).unwrap(),
        fence,
    ];
    let looks = (0..solids.len() as u8)
        .map(|k| Look {
            walls: k,
            roof: k + 1,
        })
        .collect();
    let data = TileData {
        solids,
        looks,
        kinds: (0..256).map(|k| (k % 7) as u8).collect(),
        instances: vec![
            Instance {
                model: 0,
                at: [400, 400, 80],
                yaw: 1234,
                scale: 2000,
            },
            Instance {
                model: 1,
                at: [4000, 100, -80],
                yaw: 0,
                scale: 1,
            },
        ],
        ..TileData::default()
    };
    file::write_with(&tile, &data).unwrap()
}

#[test]
fn a_damaged_tile_is_refused_or_read_and_never_panics_or_hangs() {
    damaged_tiles(20_000);
}

#[test]
#[ignore = "the review's count, 400,000 tiles: half a minute in a debug build"]
fn damaged_tiles_at_the_review_s_count() {
    damaged_tiles(400_000);
}

fn damaged_tiles(count: u32) {
    let good = rich_tile();
    let body = miniz_oxide::inflate::decompress_to_vec_zlib(&good[file::HEADER_BYTES..]).unwrap();
    let mut rng = Rng::new(0xf022);
    let (mut refused, mut read, mut panics, mut slow) = (0u32, 0u32, 0u32, 0u32);
    let mut shown = 0;
    let hook = std::panic::take_hook();
    static PLACES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    std::panic::set_hook(Box::new(|info| {
        // Only the crate's own code: the hook is the whole process's while this test
        // runs, and other tests of this file fail beside it (their messages are not
        // printed meanwhile: run a test alone to read its own).
        let place = info.location().map(|l| l.to_string()).unwrap_or_default();
        let mut places = PLACES.lock().unwrap();
        if place.contains("/src/") && !places.contains(&place) {
            places.push(place);
        }
    }));
    let mut messages: Vec<String> = Vec::new();
    for n in 0..count {
        let mut b = body.clone();
        let mut head = good[..file::HEADER_BYTES].to_vec();
        damage(&mut rng, &mut b);
        if n % 5 == 0 {
            // The header too: its flags, column, row, side, spacing.
            let at = 6 + rng.below(18) as usize;
            head[at] = rng.below(256) as u8;
        }
        if n % 9 != 0 {
            head[24..28].copy_from_slice(&(b.len() as u32).to_le_bytes());
        }
        head.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&b, 1));
        let begun = Instant::now();
        let outcome = std::panic::catch_unwind(|| {
            let r = file::read(&head)?;
            // What a client does next: the world of it, and a sweep through it.
            let w = LandWorld::from_parts(Parts {
                tiles: vec![(r.tile, r.data)],
                ..Parts::default()
            })
            .map_err(|e| e.to_string());
            if let Ok(w) = &w {
                for hull in HULLS {
                    let _ = w.trace(
                        hull,
                        Vec3::new(10.0, 10.0, 900.0),
                        Vec3::new(1000.0, 1000.0, -900.0),
                    );
                }
            }
            Ok::<_, file::FileError>(w.is_ok())
        });
        if begun.elapsed() > Duration::from_secs(2) {
            slow += 1;
        }
        match outcome {
            Ok(Ok(_)) => read += 1,
            Ok(Err(_)) => refused += 1,
            Err(payload) => {
                panics += 1;
                let text = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                if !messages.contains(&text) && shown < 8 {
                    shown += 1;
                    messages.push(text);
                }
            }
        }
    }
    std::panic::set_hook(hook);
    println!("tile: {read} read, {refused} refused, {panics} panicked, {slow} took over 2 s");
    println!("  panics at: {:?}", PLACES.lock().unwrap());
    for m in &messages {
        println!("  panic: {m}");
    }
    assert_eq!((panics, slow), (0, 0), "{messages:?}");
}

fn rich_manifest() -> Vec<u8> {
    let entry = |n: u32| FileEntry {
        bytes: 1000 + n,
        hash: 0x1234_5678_9abc_def0 ^ u64::from(n),
    };
    let m = Manifest {
        side: 8192,
        spacing: 128,
        tiles: (0..12)
            .map(|k| TileEntry {
                at: [k % 4 - 2, k / 4 - 1],
                file: entry(k as u32),
            })
            .collect(),
        pieces: vec![
            PieceEntry {
                name: "gate".into(),
                offset: [0, 47_552, 1088],
                mins: [-1024, -448, -128],
                maxs: [1024, 576, 800],
                bsp: entry(100),
                lit: Some(entry(101)),
            },
            PieceEntry {
                name: "well_2".into(),
                offset: [100, -200, 0],
                mins: [-64, -64, -16],
                maxs: [64, 64, 128],
                bsp: entry(102),
                lit: None,
            },
        ],
        zones: vec![
            Zone {
                key: "quarry_hills".into(),
                outline: vec![[-16_000, 0], [8000, 0], [8000, 8000], [-16_000, 8000]],
                air: vec![
                    ("gm_fog_density".into(), "0.00006".into()),
                    ("gm_sky_zenith".into(), "58 112 190".into()),
                ],
            },
            Zone {
                key: "city".into(),
                outline: vec![[-16_000, -8000], [8000, -8000], [8000, 0], [-16_000, 0]],
                air: Vec::new(),
            },
        ],
        waters: vec![Water {
            key: "river".into(),
            level: 400,
            outline: vec![[0, 0], [500, 0], [500, 300], [200, 500]],
        }],
        places: "{\n\"classname\" \"gm_spawn\"\n\"origin\" \"10 20 30\"\n}\n".into(),
        palette: vec![
            Paint {
                key: "bo_grass".into(),
                rgb: [10, 200, 30],
            },
            Paint {
                key: "unseen".into(),
                rgb: [255, 0, 255],
            },
        ],
        models: vec!["bo_pine".into(), "bo_tree".into()],
    };
    m.to_bytes().unwrap()
}

#[test]
fn a_damaged_manifest_is_refused_or_read_and_never_panics_or_hangs() {
    damaged_manifests(15_000);
}

#[test]
#[ignore = "the review's count, 150,000 manifests: five seconds in a debug build"]
fn damaged_manifests_at_the_review_s_count() {
    damaged_manifests(150_000);
}

fn damaged_manifests(count: u32) {
    let good = rich_manifest();
    let header = gm_land::land::HEADER_BYTES;
    let body = miniz_oxide::inflate::decompress_to_vec_zlib(&good[header..]).unwrap();
    let mut rng = Rng::new(0xf00d);
    let (mut refused, mut read, mut panics, mut slow) = (0u32, 0u32, 0u32, 0u32);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut messages: Vec<String> = Vec::new();
    for n in 0..count {
        let mut b = body.clone();
        let mut head = good[..header].to_vec();
        damage(&mut rng, &mut b);
        if n % 9 != 0 {
            head[8..12].copy_from_slice(&(b.len() as u32).to_le_bytes());
        }
        head.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&b, 1));
        let begun = Instant::now();
        let outcome = std::panic::catch_unwind(|| {
            let (m, _) = Manifest::from_bytes(&head)?;
            // What its readers do next: the places, a point's zone and water.
            let _ = m.entities();
            for (x, y) in [
                (0.0f32, 0.0f32),
                (-3.5e9, 7.0),
                (1e30, -1e30),
                (100.25, 250.0),
            ] {
                let _ = zone_at(&m.zones, x, y);
                let _ = water_at(&m.waters, x, y);
            }
            Ok::<_, gm_land::LandError>(())
        });
        if begun.elapsed() > Duration::from_secs(2) {
            slow += 1;
        }
        match outcome {
            Ok(Ok(())) => read += 1,
            Ok(Err(_)) => refused += 1,
            Err(payload) => {
                panics += 1;
                let text = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                if !messages.contains(&text) && messages.len() < 8 {
                    messages.push(text);
                }
            }
        }
    }
    std::panic::set_hook(hook);
    println!("manifest: {read} read, {refused} refused, {panics} panicked, {slow} over 2 s");
    for m in &messages {
        println!("  panic: {m}");
    }
    assert_eq!((panics, slow), (0, 0), "{messages:?}");
}
