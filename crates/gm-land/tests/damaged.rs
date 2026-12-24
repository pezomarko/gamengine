//! The readers against damaged files (docs/WORLD.md 14): every byte of the sections changed,
//! lengths and counts set to edge values, parts cut and repeated, a header changed, a length
//! that lies. A reader may refuse a file, with a sentence; it may not panic or hang. Written
//! by the first review of the land (RW1, 2026-12-24). Each runs a share of the review's count
//! in the suite and the whole of it when asked
//! (`cargo test --release -p gm-land --test damaged -- --ignored`).

use std::time::{Duration, Instant};

use gm_core::rng::Rng;
use gm_land::land::{FileEntry, Manifest, Paint, PieceEntry, TileEntry};
use gm_land::regions::{Water, Zone, water_at, zone_at};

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
