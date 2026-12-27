//! The land on disk (docs/WORLD.md 14): a manifest, the tiles with their solids, the pieces,
//! the zones, the water, the places and one hash of the whole; and the lookups.

mod common;

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::file::{self, FileError, Look, TileData};
use gm_land::land::{self, LandError, Paint, PieceSource, places_text};
use gm_land::noise::{ONE, ValueNoise};
use gm_land::regions::{Water, Zone};
use gm_land::{LandDir, Manifest, Solid, Source, Tile, make};

const MAPS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built/");

fn bytes_of(name: &str) -> Vec<u8> {
    std::fs::read(format!("{MAPS}{name}")).unwrap()
}

fn is_sentence(e: &impl std::fmt::Display) -> bool {
    let s = e.to_string();
    s.starts_with(char::is_uppercase) && s.ends_with('.')
}

/// A directory of its own for a test, empty.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("land")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The test room's place on the land, and its bounds (as tests/pieces.rs puts it, nearer).
const ROOM: [i32; 3] = [4096, 4096, 800];

/// A small land: four tiles of rolling ground about a pad where the test room stands holed,
/// houses at a yaw on one tile, a wall that crosses the edge between two tiles, a fence that
/// bolts pass, two zones whose line runs between the tiles, a lake and the sea, the vocabulary
/// map's places, kinds on two tiles and paints on one, and a palette.
fn source() -> Source {
    let noise = ValueNoise::new(77);
    let height = |x: i64, y: i64| {
        let pad = (x - 4096).abs().max((y - 4096).abs()) < 900;
        if pad {
            800 * 4
        } else {
            (noise.fractal(x, y, 4096, 3) * 4 * 200 / ONE) as i32 + 800 * 4
        }
    };
    let mut tiles: Vec<Tile> = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| Tile::from_fn(at, 4096, 64, height).unwrap())
        .to_vec();
    // The room's bounds, x and y 4,096 ± (192, 128): cells 61 to 66 and 62 to 65 of the
    // 64-unit grid, across the four tiles' corner.
    for t in &mut tiles {
        let [cx, cy] = t.corner();
        for j in 0..64 {
            for i in 0..64 {
                let (x, y) = (cx + i64::from(i) * 64, cy + i64::from(j) * 64);
                if (3904..4288).contains(&x) && (3968..4224).contains(&y) {
                    t.set_hole(i as u32, j as u32, true);
                }
            }
        }
    }
    let mut solids = vec![
        make::house(
            [1000.0, 1200.0],
            [300.0, 200.0],
            17.0,
            760.0,
            1100.0,
            true,
            160.0,
        )
        .unwrap(),
        make::house(
            [1600.0, 900.0],
            [250.0, 250.0],
            -40.0,
            760.0,
            1000.0,
            false,
            128.0,
        )
        .unwrap(),
        make::spire([2200.0, 2200.0], [100.0, 100.0], 5.0, 760.0, 1500.0).unwrap(),
    ];
    // A wall along y = 3,000 from x 3,000 to 5,200: across the edge x = 4,096.
    solids.extend(
        make::wall(
            &[[3000.0, 3000.0], [4096.0 + 300.0, 3010.0], [5200.0, 3060.0]],
            64.0,
            &[(700.0, 1300.0), (700.0, 1320.0)],
        )
        .unwrap(),
    );
    let mut fence = make::block([6000.0, 6000.0], [200.0, 6.0], 30.0, 760.0, 860.0).unwrap();
    fence.clip = true;
    solids.push(fence);
    let tiles = tiles
        .into_iter()
        .map(|t| {
            let mine: Vec<Solid> = solids
                .iter()
                .filter(|s| s.touches(t.corner(), t.side()))
                .cloned()
                .collect();
            let cells = (t.cells() * t.cells()) as usize;
            let kinds = if t.at()[1] == 0 {
                (0..cells).map(|k| (k % 7) as u8).collect()
            } else {
                Vec::new()
            };
            let looks = if t.at() == [0, 0] {
                (0..mine.len())
                    .map(|k| Look {
                        walls: 3,
                        roof: 4 + (k % 2) as u8,
                    })
                    .collect()
            } else {
                Vec::new()
            };
            (
                t,
                TileData {
                    solids: mine,
                    looks,
                    kinds,
                    ..TileData::default()
                },
            )
        })
        .collect();
    let vocab = Bsp::load(Path::new(&format!("{MAPS}vocab.bsp"))).unwrap();
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        pieces: vec![PieceSource {
            name: "test_room".into(),
            offset: ROOM,
            mins: [-192, -128, -16],
            maxs: [192, 128, 144],
            bsp: bytes_of("test_room.bsp"),
            lit: Some(bytes_of("test_room.lit")),
        }],
        zones: vec![
            Zone {
                key: "south".into(),
                outline: vec![[0, 0], [8192, 0], [8192, 4000], [4000, 4500], [0, 4000]],
                air: vec![
                    ("gm_sky_zenith".into(), "58 112 190".into()),
                    ("gm_sky_horizon".into(), "232 200 160".into()),
                    ("gm_fog_density".into(), "0.00006".into()),
                    ("gm_ambience".into(), "wind".into()),
                ],
            },
            Zone {
                key: "north".into(),
                outline: vec![
                    [0, 4000],
                    [4000, 4500],
                    [8192, 4000],
                    [8192, 8192],
                    [0, 8192],
                ],
                air: vec![("gm_fog_density".into(), "0.0002".into())],
            },
        ],
        waters: vec![
            Water {
                key: "sea".into(),
                level: 0,
                outline: vec![
                    [-50_000, -50_000],
                    [50_000, -50_000],
                    [50_000, 50_000],
                    [-50_000, 50_000],
                ],
            },
            Water {
                key: "lake".into(),
                level: 790 * 4,
                outline: vec![[5000, 6500], [7000, 6500], [7000, 7800], [5000, 7800]],
            },
        ],
        places: places_text(&vocab.entities).unwrap(),
        palette: (0..8)
            .map(|k| Paint {
                key: format!("bo_paint_{k}"),
                rgb: [k * 20, 100, 200 - k * 10],
            })
            .collect(),
        ..Source::default()
    }
}

#[test]
fn a_land_written_and_read_back_is_the_same() {
    let src = source();
    let dir = scratch("same");
    let hash = src.write(&dir).unwrap();
    let land = LandDir::open(&dir).unwrap();
    assert_eq!(land.hash, hash);
    assert!(land.skipped.is_empty());
    let m = &land.manifest;
    assert_eq!((m.side, m.spacing), (4096, 64));
    assert_eq!(m.tiles.len(), 4);
    assert_eq!(m.zones, src.zones);
    assert_eq!(m.waters, src.waters);
    assert_eq!(m.places, src.places);
    assert_eq!(m.palette, src.palette);
    for (tile, data) in &src.tiles {
        let read = land.tile(tile.at()).unwrap();
        assert_eq!(&read.tile, tile);
        assert_eq!(&read.data, data);
    }
    let piece = land.piece("test_room").unwrap();
    assert_eq!(
        (piece.offset, piece.mins, piece.maxs),
        (ROOM, [-192, -128, -16], [192, 128, 144])
    );
    assert!(piece.bsp.lit.is_some());
    // As one world: the solids once each, the room, the zones, the water, the places.
    let w = land.world().unwrap();
    let mut solids: Vec<Solid> = src
        .tiles
        .iter()
        .flat_map(|(_, d)| d.solids.clone())
        .collect();
    solids.sort();
    solids.dedup();
    assert_eq!(w.solids(), solids);
    assert_eq!(w.pieces().len(), 1);
    assert_eq!(w.zones().len(), 2);
    assert_eq!(w.places().len(), m.entities().unwrap().len());
    // The room answers inside its bounds, through the land's hole.
    let o = Vec3::new(ROOM[0] as f32, ROOM[1] as f32, ROOM[2] as f32);
    let t = w.trace(
        Hull::Player,
        o + Vec3::new(0.0, 0.0, 100.0),
        o - Vec3::Z * 50.0,
    );
    assert!(
        t.hit() && (t.end.z - (o.z + 24.0 + 0.03125)).abs() < 1e-3,
        "{t:?}"
    );
}

#[test]
fn the_same_land_written_twice_is_the_same_bytes() {
    let (a, ha) = source().files().unwrap();
    let (b, hb) = source().files().unwrap();
    assert_eq!(a, b);
    assert_eq!(ha, hb);
    let names: Vec<&str> = a.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "tiles/c0_r0.gmlt",
            "tiles/c1_r0.gmlt",
            "tiles/c0_r1.gmlt",
            "tiles/c1_r1.gmlt",
            "pieces/test_room.bsp",
            "pieces/test_room.lit",
            "land.gmlm"
        ]
    );
    // The order the parts are given in does not change a byte.
    let mut shuffled = source();
    shuffled.tiles.reverse();
    assert_eq!(shuffled.files().unwrap().0, a);
    // Pinned: a change here is a change of the format or of the land.
    let manifest = &a.last().unwrap().1;
    println!("manifest {} bytes, land hash {ha:#018x}", manifest.len());
    for (name, bytes) in &a[..4] {
        println!("{name}: {} bytes", bytes.len());
    }
    assert_eq!((manifest.len(), ha), PINNED);
}

// The solids' corners come from `make`, which turns yaws with the machine's sine: on
// another platform's libm a corner could round the other way, and this pin with it.
const PINNED: (usize, u64) = (1160, 0x68e5_18fa_7146_f2d9);

#[test]
fn a_wrong_or_cut_manifest_is_refused_with_a_sentence() {
    let (files, _) = source().files().unwrap();
    let manifest = files.last().unwrap().1.clone();
    for len in 0..manifest.len() {
        let e = Manifest::from_bytes(&manifest[..len]).expect_err("a cut manifest is refused");
        assert!(is_sentence(&e), "{len}: {e}");
    }
    let with = |k: usize, v: u8| {
        let mut f = manifest.clone();
        f[k] = v;
        Manifest::from_bytes(&f)
    };
    assert_eq!(with(0, b'X').unwrap_err(), LandError::Magic);
    assert_eq!(with(4, 2).unwrap_err(), LandError::Version(2));
    assert_eq!(with(6, 1).unwrap_err(), LandError::Flags(1));
    for k in [
        land::HEADER_BYTES + 3,
        manifest.len() / 2,
        manifest.len() - 1,
    ] {
        let mut f = manifest.clone();
        f[k] ^= 0x5a;
        let e = Manifest::from_bytes(&f).expect_err("a damaged manifest is refused");
        assert!(is_sentence(&e), "{e}");
    }
    // A section it does not know: in capitals refused, in small letters skipped and said.
    let (m, _) = Manifest::from_bytes(&manifest).unwrap();
    let body = |extra: &[u8]| {
        let mut f = m.to_bytes().unwrap();
        let mut inner =
            miniz_oxide::inflate::decompress_to_vec_zlib(&f[land::HEADER_BYTES..]).unwrap();
        inner.extend_from_slice(extra);
        f.truncate(land::HEADER_BYTES);
        f[8..12].copy_from_slice(&(inner.len() as u32).to_le_bytes());
        f.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&inner, 9));
        f
    };
    let small = body(b"note\x03\0\0\0abc");
    let (again, skipped) = Manifest::from_bytes(&small).unwrap();
    assert_eq!((again, skipped), (m.clone(), vec![*b"note"]));
    let capital = body(b"ROAD\x03\0\0\0abc");
    let e = Manifest::from_bytes(&capital).unwrap_err();
    assert_eq!(e, LandError::Needed("ROAD".into()));
    assert!(is_sentence(&e));
    // What breaks a rule is refused when written as when read.
    let mut bad = m.clone();
    bad.places = "{ \"classname\" ".into();
    assert!(matches!(bad.to_bytes(), Err(LandError::Places(_))));
    let mut bad = m.clone();
    bad.pieces[0].name = "Test Room".into();
    assert!(matches!(bad.to_bytes(), Err(LandError::PieceName(_))));
    let mut bad = m.clone();
    bad.tiles.swap(0, 1);
    assert!(matches!(bad.to_bytes(), Err(LandError::TileTwice(..))));
    let mut bad = m;
    bad.zones[0].outline.truncate(2);
    let e = bad.to_bytes().unwrap_err();
    assert!(matches!(e, LandError::Zone(_)) && is_sentence(&e), "{e}");
}

#[test]
fn a_wrong_or_cut_tile_or_piece_is_refused_with_a_sentence() {
    let src = source();
    let dir = scratch("wrong");
    src.write(&dir).unwrap();
    let land = LandDir::open(&dir).unwrap();
    // A tile's file changed after the manifest was made: its hash says so.
    let path = dir.join("tiles/c1_r0.gmlt");
    let good = std::fs::read(&path).unwrap();
    let mut changed = good.clone();
    let last = changed.len() - 1;
    changed[last] ^= 1;
    std::fs::write(&path, &changed).unwrap();
    let e = land.tile([1, 0]).unwrap_err();
    assert!(
        matches!(e, LandError::TileFile { .. }) && is_sentence(&e),
        "{e}"
    );
    std::fs::write(&path, &good[..good.len() / 2]).unwrap();
    assert!(matches!(
        land.tile([1, 0]).unwrap_err(),
        LandError::TileFile { .. }
    ));
    std::fs::remove_file(&path).unwrap();
    let e = land.tile([1, 0]).unwrap_err();
    assert!(
        matches!(e, LandError::Read { .. }) && is_sentence(&e),
        "{e}"
    );
    std::fs::write(&path, &good).unwrap();
    assert!(land.tile([1, 0]).is_ok());
    assert!(matches!(land.tile([5, 5]), Err(LandError::NoTile(5, 5))));
    // A piece's map changed: refused.
    let bsp = dir.join("pieces/test_room.bsp");
    let mut map = std::fs::read(&bsp).unwrap();
    map[100] ^= 1;
    std::fs::write(&bsp, &map).unwrap();
    let e = land.piece("test_room").unwrap_err();
    assert!(
        matches!(e, LandError::PieceFile { .. }) && is_sentence(&e),
        "{e}"
    );
    // A tile's file with solids, cut at every length or with a solid's bytes damaged:
    // refused with a sentence, never misread.
    let (tile, data) = src.tiles.iter().find(|(t, _)| t.at() == [0, 0]).unwrap();
    let bytes = file::write_with(tile, data).unwrap();
    for len in 0..bytes.len() {
        let e = file::read(&bytes[..len]).expect_err("a cut tile is refused");
        assert!(is_sentence(&e), "{len}: {e}");
    }
    let sections = |data: &TileData| file::write_with(tile, data);
    let mut far = data.clone();
    far.solids[0].at[0] += 30_000;
    let e = sections(&far).unwrap_err();
    assert_eq!(e, FileError::SolidOutside(0));
    let mut broken = data.clone();
    broken.solids[1].corners.swap(0, 2);
    let e = sections(&broken).unwrap_err();
    assert!(
        matches!(e, FileError::Solid { index: 1, .. }) && is_sentence(&e),
        "{e}"
    );
    let mut paints = data.clone();
    paints.looks.pop();
    assert!(matches!(
        sections(&paints).unwrap_err(),
        FileError::Looks { .. }
    ));
    let mut kinds = data.clone();
    kinds.kinds.pop();
    assert!(matches!(
        sections(&kinds).unwrap_err(),
        FileError::SectionSize { .. }
    ));
}

/// The land's hash, built from `source()` changed by `change`.
fn hash_with(change: impl FnOnce(&mut Source)) -> u64 {
    let mut src = source();
    change(&mut src);
    src.files().unwrap().1
}

#[test]
fn the_land_s_hash_changes_when_anything_a_collider_or_a_reader_of_places_would_see_does() {
    let base = hash_with(|_| {});
    let tile = |s: &mut Source, at: [i32; 2]| -> usize {
        s.tiles.iter().position(|(t, _)| t.at() == at).unwrap()
    };
    let changes: Vec<(&str, u64)> = vec![
        (
            "a height",
            hash_with(|s| {
                let k = tile(s, [1, 1]);
                let mut q = s.tiles[k].0.to_quarters();
                q[300] += 1;
                let holes = s.tiles[k].0.clone();
                let mut t = Tile::new([1, 1], 4096, 64, &q).unwrap();
                for j in 0..64 {
                    for i in 0..64 {
                        t.set_hole(i, j, holes.is_hole(i, j));
                    }
                }
                s.tiles[k].0 = t;
            }),
        ),
        (
            "a hole",
            hash_with(|s| {
                let k = tile(s, [1, 1]);
                s.tiles[k].0.set_hole(40, 40, true);
            }),
        ),
        (
            "a solid moved a quarter unit",
            hash_with(|s| {
                let k = tile(s, [0, 0]);
                for c in &mut s.tiles[k].1.solids[0].corners {
                    c[0] += 1;
                }
            }),
        ),
        (
            "a solid made clip",
            hash_with(|s| {
                let k = tile(s, [0, 0]);
                s.tiles[k].1.solids[0].clip = true;
            }),
        ),
        (
            "a roof's rise",
            hash_with(|s| {
                let k = tile(s, [0, 0]);
                if let gm_land::Roof::Gable { rise, .. } = &mut s.tiles[k].1.solids[0].roof {
                    *rise += 1;
                }
            }),
        ),
        ("the piece moved", hash_with(|s| s.pieces[0].offset[0] += 1)),
        (
            "the piece's bounds",
            hash_with(|s| s.pieces[0].maxs[2] -= 1),
        ),
        ("the piece's map", hash_with(|s| s.pieces[0].bsp[200] ^= 1)),
        (
            "the piece's light",
            hash_with(|s| s.pieces[0].lit.as_mut().unwrap()[300] ^= 1),
        ),
        (
            "a zone's line",
            hash_with(|s| s.zones[0].outline[3][1] += 1),
        ),
        (
            "a zone's air",
            hash_with(|s| s.zones[1].air[0].1 = "0.0003".into()),
        ),
        ("a lake's level", hash_with(|s| s.waters[1].level += 1)),
        (
            "a place",
            hash_with(|s| s.places = s.places.replacen("\"origin\" \"", "\"origin\" \"1", 1)),
        ),
        (
            "a ground kind",
            hash_with(|s| {
                let k = tile(s, [1, 0]);
                s.tiles[k].1.kinds[17] = 7;
            }),
        ),
        (
            "a paint",
            hash_with(|s| {
                let k = tile(s, [0, 0]);
                s.tiles[k].1.looks[0].roof = 7;
            }),
        ),
        ("the palette", hash_with(|s| s.palette[2].rgb[0] = 1)),
    ];
    let mut seen = vec![base];
    for (what, h) in changes {
        assert!(!seen.contains(&h), "{what}: the hash did not change");
        seen.push(h);
    }
}

#[test]
fn the_land_s_places_answer_the_same_readers_as_a_map_s() {
    // The vocabulary map's entities, as the land's places: every reader of a map's entities
    // gives the same answer from the land's.
    let vocab = Bsp::load(Path::new(&format!("{MAPS}vocab.bsp"))).unwrap();
    let dir = scratch("places");
    source().write(&dir).unwrap();
    let w = LandDir::open(&dir).unwrap().world().unwrap();
    let e = w.places();
    assert_eq!(e, vocab.entities.as_slice());
    use gm_bsp::{areas, atmosphere, marks, scenery};
    assert_eq!(areas::areas_in(e), vocab.areas());
    assert_eq!(areas::goals_in(e), vocab.goals());
    assert_eq!(areas::racks_in(e), vocab.racks());
    assert_eq!(marks::signs_in(e), vocab.signs());
    assert_eq!(marks::travels_in(e), vocab.travels());
    assert_eq!(marks::cameras_in(e), vocab.cameras());
    assert_eq!(marks::stages_in(e), vocab.stages());
    assert_eq!(marks::flames_in(e), vocab.flames());
    assert_eq!(scenery::props_in(e), vocab.props());
    assert_eq!(atmosphere::atmosphere_in(e), vocab.atmosphere());
    assert_eq!(atmosphere::room_fogs_in(e), vocab.room_fogs());
    assert_eq!(gm_bsp::creature_posts_in(e), vocab.creature_posts());
    assert_eq!(gm_bsp::forge_posts_in(e), vocab.forge_posts());
    assert_eq!(gm_bsp::stall_grids_in(e), vocab.stall_grids());
    assert_eq!(gm_bsp::player_start_in(e), vocab.player_start());
    for class in ["gm_shrine", "gm_campfire", "gm_altar"] {
        assert_eq!(gm_bsp::points_in(e, class), vocab.points(class));
    }
    // And the zones' air is read as a map's worldspawn is.
    let air = atmosphere::atmosphere_in(&[w.zones()[0].worldspawn()]);
    assert!(air.sky.is_some() && air.fog.unwrap().density == 0.00006);
}

#[test]
fn a_point_s_zone_and_its_distance_from_the_zone_s_line() {
    let dir = scratch("zones");
    source().write(&dir).unwrap();
    let w = LandDir::open(&dir).unwrap().world().unwrap();
    let at = w.zone_at(1000.0, 1000.0).unwrap();
    assert_eq!(
        (w.zones()[at.zone].key.as_str(), at.distance),
        ("south", 1000.0)
    );
    let at = w.zone_at(4000.0, 4400.0).unwrap();
    assert_eq!(w.zones()[at.zone].key, "south");
    assert!((at.distance - 100.0 * 4000.0 / f64::hypot(4000.0, 500.0)).abs() < 1e-9);
    let at = w.zone_at(4000.0, 4600.0).unwrap();
    assert_eq!(w.zones()[at.zone].key, "north");
    // On the shared line, exactly one of the two.
    for x in [0.0f32, 1000.0, 3999.75, 4000.0, 6000.5, 8191.0] {
        let y = if x <= 4000.0 {
            4000.0 + 500.0 * x / 4000.0
        } else {
            4500.0 - 500.0 * (x - 4000.0) / 4192.0
        };
        let holders = w.zones().iter().filter(|z| z.holds(x, y)).count();
        assert!(holders <= 1, "{x} {y}");
    }
    assert_eq!(w.zone_at(-10.0, 100.0), None);
    // The water over a point: the lake's where it is, else the sea's.
    let lake = w.water_at(6000.0, 7000.0).unwrap();
    assert_eq!((lake.water, lake.level), (1, 790.0));
    assert_eq!(w.water_at(100.0, 100.0).unwrap().level, 0.0);
    assert_eq!(w.water_at(60_000.0, 0.0), None);
}

#[test]
fn the_ground_s_height_and_kind_under_a_point() {
    let src = source();
    let dir = scratch("ground");
    src.write(&dir).unwrap();
    let w = LandDir::open(&dir).unwrap().world().unwrap();
    for (x, y) in [
        (100.5f32, 200.25f32),
        (5000.0, 1000.0),
        (1000.0, 6000.0),
        (8191.5, 7000.0),
    ] {
        let g = w.ground_at(x, y).unwrap();
        assert_eq!(Some(g.height), w.ground().height_at(x, y));
        let row = (y / 4096.0).floor() as i32;
        let cell = |v: f32| ((v.rem_euclid(4096.0)) / 64.0).floor() as usize;
        let want = (row == 0).then(|| ((cell(y) * 64 + cell(x)) % 7) as u8);
        assert_eq!(g.kind, want, "{x} {y}");
    }
    // Over the room's hole, no ground.
    assert_eq!(w.ground_at(4096.0, 4096.0), None);
}

#[test]
fn a_solid_that_crosses_a_tile_s_edge_is_one_solid_with_both_tiles_and_whole_with_one() {
    let src = source();
    let dir = scratch("edge");
    src.write(&dir).unwrap();
    let land = LandDir::open(&dir).unwrap();
    // The wall's first stretch, from x 3,000 to 4,396, across the edge x = 4,096: in the
    // files of both tiles.
    let (a, b) = (land.tile([0, 0]).unwrap(), land.tile([1, 0]).unwrap());
    let shared: Vec<&Solid> = a
        .data
        .solids
        .iter()
        .filter(|s| b.data.solids.contains(s))
        .collect();
    assert_eq!(shared.len(), 1, "one stretch touches both tiles");
    let both = land.world_of(&[[0, 0], [1, 0]]).unwrap();
    let count = |w: &gm_land::LandWorld| w.solids().iter().filter(|s| shared.contains(s)).count();
    assert_eq!(count(&both), 1);
    // With either tile alone the stretch is whole: a bolt across the wall over the tile
    // held stops at it as with both tiles. Over the tile that has not come nothing flies:
    // the land lists it, so it stands solid until it comes (WORLD.md 4, review RW1, F6).
    for (tiles, name, held, other) in [
        ([[0, 0]], "west", 3900.0f32, 4290.0f32),
        ([[1, 0]], "east", 4290.0, 3900.0),
    ] {
        let one = land.world_of(&tiles).unwrap();
        assert_eq!(count(&one), 1, "{name}");
        assert_eq!(one.ground().unheld().len(), 3, "{name}");
        let from = Vec3::new(held, 2800.0, 1000.0);
        let t = one.trace(Hull::Point, from, from + Vec3::Y * 400.0);
        assert!(t.hit(), "{name}: {t:?}");
        assert_eq!((t.fraction, t.plane_normal), {
            let t2 = both.trace(Hull::Point, from, from + Vec3::Y * 400.0);
            (t2.fraction, t2.plane_normal)
        });
        let from = Vec3::new(other, 2800.0, 1000.0);
        let t = one.trace(Hull::Point, from, from + Vec3::Y * 400.0);
        assert!(t.start_solid && t.all_solid, "{name}: {t:?}");
        // A bolt from over the held tile toward the other stops at the tiles' edge.
        let from = Vec3::new(held, 2800.0, 1000.0);
        let t = one.trace(Hull::Point, from, Vec3::new(other, 2800.0, 1000.0));
        assert!(t.hit() && (t.end.x - 4096.0).abs() < 0.04, "{name}: {t:?}");
        assert_eq!(
            one.point_contents(Hull::Player, Vec3::new(4300.0, 3010.0, 1000.0)),
            Contents::Solid
        );
    }
    // The whole land as one world holds every tile it lists: told, and nothing unheld.
    assert!(land.world().unwrap().ground().unheld().is_empty());
    assert!(both.ground().unheld().len() == 2);
}

#[test]
fn a_tile_that_holds_a_street_of_houses_is_small() {
    // A street 20 m wide across a tile of 8,192 units, a row of houses at small yaws with gable
    // roofs on each side, as the City's (study W5 4.5): what its file costs.
    let tile = Tile::flat([0, 0], 8192, 128, 4 * 800).unwrap();
    let mut solids = Vec::new();
    let mut k = 0u64;
    let mut unit = || {
        k += 1;
        let z =
            (k.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (k >> 3)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    for side in [-1.0f64, 1.0] {
        let mut x = 60.0;
        while x < 8000.0 {
            let (len, depth) = (200.0 + 500.0 * unit(), 300.0 + 200.0 * unit());
            let y = 4096.0 + side * (320.0 + depth / 2.0 + 8.0);
            let eaves = 800.0 + 192.0 + 288.0 * unit();
            let yaw = 8.0 * unit() - 4.0;
            solids.push(
                make::house(
                    [x + len / 2.0, y],
                    [len / 2.0, depth / 2.0],
                    yaw,
                    768.0,
                    eaves,
                    len > depth,
                    128.0,
                )
                .unwrap(),
            );
            x += len + 8.0 + 32.0 * unit();
        }
    }
    let looks: Vec<Look> = (0..solids.len())
        .map(|k| Look {
            walls: 1,
            roof: 2 + (k % 3) as u8,
        })
        .collect();
    let bare = file::write(&tile).len();
    let with = |data: &TileData| file::write_with(&tile, data).unwrap().len();
    let houses = with(&TileData {
        solids: solids.clone(),
        ..TileData::default()
    });
    let painted = with(&TileData {
        solids: solids.clone(),
        looks,
        ..TileData::default()
    });
    println!(
        "a street of {} houses: the tile's file is {houses} bytes ({bare} bare, {:.1} a house), \
         {painted} with their paints",
        solids.len(),
        (houses - bare) as f64 / solids.len() as f64
    );
    assert!(houses - bare < 40 * solids.len(), "{houses} {bare}");
}

#[test]
fn the_land_s_own_solids_and_instances_go_to_the_tiles_they_stand_on_and_none_is_dropped() {
    // A generator gives solids and scenery for the land as a whole (WORLD.md 14): each solid
    // is written into every tile it touches, each instance into the tile its origin stands on;
    // one that no tile would carry is refused with a sentence, never dropped (TW1).
    let mut src = source();
    let before = src.files().unwrap();
    let across = make::block([4096.0, 4096.0], [300.0, 300.0], 30.0, 760.0, 1000.0).unwrap();
    let inside = make::block([1500.0, 6500.0], [40.0, 40.0], 0.0, 760.0, 900.0).unwrap();
    src.solids = vec![across.clone(), inside.clone()];
    src.looks = vec![Look { walls: 1, roof: 1 }, Look { walls: 2, roof: 2 }];
    // Every tile already has paints, or none: the land's own may only be given with paints
    // where the tile's own are.
    for (t, d) in &mut src.tiles {
        if d.looks.is_empty() {
            d.looks = vec![Look::default(); d.solids.len()];
        }
        let _ = t;
    }
    src.models = vec!["bo_pine".into(), "bo_tree".into()];
    src.instances = vec![
        // On the edge x = 4,096: the east tile's.
        file::Instance {
            model: 0,
            at: [4096 * 4, 1000 * 4, 800 * 4],
            yaw: 450,
            scale: 2000,
        },
        file::Instance {
            model: 1,
            at: [100 * 4, 8191 * 4, 790 * 4],
            yaw: 0,
            scale: 1800,
        },
    ];
    let dir = scratch("spread");
    let hash = src.write(&dir).unwrap();
    assert_ne!(hash, before.1);
    let land = LandDir::open(&dir).unwrap();
    assert_eq!(land.manifest.models, src.models);
    let mut carried = 0;
    for at in [[0, 0], [1, 0], [0, 1], [1, 1]] {
        let read = land.tile(at).unwrap();
        let has = |s: &Solid| read.data.solids.contains(s);
        assert!(has(&across), "{at:?}: the solid across the corner");
        assert_eq!(has(&inside), at == [0, 1], "{at:?}");
        assert_eq!(read.data.looks.len(), read.data.solids.len());
        carried += read.data.instances.len();
        for i in &read.data.instances {
            let want = if i.model == 0 { [1, 0] } else { [0, 1] };
            assert_eq!(at, want, "{i:?}");
        }
    }
    assert_eq!(carried, 2);
    // As one world: the solid across four files is one solid.
    let w = land.world().unwrap();
    assert_eq!(w.solids().iter().filter(|s| **s == across).count(), 1);
    // Off every tile: refused, with a sentence.
    let mut off = src.clone();
    off.solids
        .push(make::block([-9000.0, 3000.0], [100.0, 100.0], 0.0, 0.0, 100.0).unwrap());
    off.looks.push(Look::default());
    let e = off.files().unwrap_err();
    assert_eq!(e, LandError::SolidOff(2));
    assert!(is_sentence(&e), "{e}");
    let mut off = src.clone();
    off.instances.push(file::Instance {
        at: [8192 * 4, 100, 0],
        ..src.instances[0]
    });
    let e = off.files().unwrap_err();
    assert_eq!(e, LandError::InstanceOff(2));
    assert!(is_sentence(&e), "{e}");
    let mut unpainted = src.clone();
    unpainted.looks.pop();
    let e = unpainted.files().unwrap_err();
    assert!(
        matches!(
            e,
            LandError::Looks {
                solids: 2,
                looks: 1
            }
        ),
        "{e}"
    );
    assert!(is_sentence(&e), "{e}");
}

#[test]
fn a_tile_s_or_a_piece_s_bytes_pass_the_manifest_s_checks_however_they_came() {
    // Review RW1, F7: the checks between a fetched file and the world were only in the
    // reader from a path. They are the manifest's now, on bytes; the directory's reader
    // calls them, and so will a reader from a fetch.
    let src = source();
    let (files, hash) = src.files().unwrap();
    let get = |path: &str| &files.iter().find(|(p, _)| p == path).unwrap().1;
    let (m, _) = Manifest::from_bytes(get(land::MANIFEST)).unwrap();
    assert_eq!(land::fnv1a64(get(land::MANIFEST)), hash);
    let dir = scratch("bytes");
    src.write(&dir).unwrap();
    let on_disk = LandDir::open(&dir).unwrap();
    // From bytes, with no directory: the same tiles and the same piece as from the path.
    for t in &m.tiles {
        let read = m.tile_from(t.at, get(&land::tile_file(t.at))).unwrap();
        assert_eq!(read, on_disk.tile(t.at).unwrap());
    }
    let [bsp, lit] = land::piece_files("test_room");
    let piece = m
        .piece_from("test_room", get(&bsp), Some(get(&lit)))
        .unwrap();
    let same = on_disk.piece("test_room").unwrap();
    assert_eq!(
        (piece.offset, piece.mins, piece.maxs, &piece.name),
        (same.offset, same.mins, same.maxs, &same.name)
    );
    // The bytes of another tile, or bytes changed or cut: their hash says so, before
    // anything is read of them.
    let other = get(&land::tile_file([0, 0]));
    let e = m.tile_from([1, 0], other).unwrap_err();
    assert!(
        matches!(e, LandError::TileFile { .. }) && is_sentence(&e),
        "{e}"
    );
    let mut changed = get(&land::tile_file([1, 0])).clone();
    changed[40] ^= 1;
    for bytes in [&changed[..], &changed[..30], &[]] {
        let e = m.tile_from([1, 0], bytes).unwrap_err();
        assert!(matches!(e, LandError::TileFile { .. }), "{e}");
    }
    assert_eq!(
        m.tile_from([5, 5], other).unwrap_err(),
        LandError::NoTile(5, 5)
    );
    // A manifest that lists another tile's file for a place: the file read is not the tile
    // asked for. And one of another grid.
    let mut swapped = m.clone();
    swapped.tiles[1].file = swapped.tiles[0].file;
    let (first, second) = (swapped.tiles[0].at, swapped.tiles[1].at);
    let e = swapped
        .tile_from(second, get(&land::tile_file(first)))
        .unwrap_err();
    assert_eq!(e, LandError::TileGrid(second[0], second[1]));
    assert!(is_sentence(&e), "{e}");
    let mut wider = m.clone();
    wider.side *= 2;
    assert_eq!(
        wider.tile_from(first, get(&land::tile_file(first))),
        Err(LandError::TileGrid(first[0], first[1]))
    );
    // A piece: its map changed, its light changed, not given, given where none is listed,
    // or a piece the land does not list.
    let mut map = get(&bsp).clone();
    map[100] ^= 1;
    let listed = Some(get(&lit).as_slice());
    let mut no_light = m.clone();
    no_light.pieces[0].lit = None;
    for (name, result) in [
        ("the map changed", m.piece_from("test_room", &map, listed)),
        (
            "the light changed",
            m.piece_from("test_room", get(&bsp), Some(&map)),
        ),
        (
            "the light not given",
            m.piece_from("test_room", get(&bsp), None),
        ),
        (
            "a light not listed",
            no_light.piece_from("test_room", get(&bsp), listed),
        ),
    ] {
        let e = result.expect_err(name);
        assert!(
            matches!(e, LandError::PieceFile { .. }) && is_sentence(&e),
            "{name}: {e}"
        );
    }
    assert!(no_light.piece_from("test_room", get(&bsp), None).is_ok());
    assert_eq!(
        m.piece_from("well", get(&bsp), None).unwrap_err(),
        LandError::NoPiece("well".into())
    );
}

#[test]
fn a_tile_names_only_paints_and_models_the_land_has() {
    // Review RW1, F9: a tile's ground kinds and its solids' paints index the manifest's
    // palette, its instances the manifest's models, and no reader checked them: whoever
    // drew had to. A land that names what it does not have is not written, and a tile that
    // does is refused when it is read against the manifest.
    let mut src = source();
    src.models = vec!["bo_pine".into(), "bo_tree".into()];
    src.instances = vec![file::Instance {
        model: 1,
        at: [1000 * 4, 1000 * 4, 800 * 4],
        yaw: 0,
        scale: 1000,
    }];
    let (files, _) = src.files().unwrap();
    let get = |path: &str| &files.iter().find(|(p, _)| p == path).unwrap().1;
    let (m, _) = Manifest::from_bytes(get(land::MANIFEST)).unwrap();
    // The tile at (0, 0) has kinds 0 to 6, paints 3 to 5 and an instance of model 1.
    let tile = get(&land::tile_file([0, 0]));
    assert!(m.tile_from([0, 0], tile).is_ok());
    let with = |paints: usize, models: usize| {
        let mut m = m.clone();
        m.palette.truncate(paints);
        m.models.truncate(models);
        m.tile_from([0, 0], tile).map(|_| ())
    };
    assert_eq!(with(7, 2), Ok(()));
    let e = with(6, 2).unwrap_err();
    assert_eq!(
        e,
        LandError::TileKind {
            column: 0,
            row: 0,
            cell: 6,
            kind: 6,
            paints: 6
        }
    );
    assert!(is_sentence(&e), "{e}");
    let e = with(8, 1).unwrap_err();
    assert_eq!(
        e,
        LandError::TileModel {
            column: 0,
            row: 0,
            instance: 0,
            model: 1,
            models: 1
        }
    );
    assert!(is_sentence(&e), "{e}");
    // A paint past the palette, on a tile without kinds: read and written alike.
    let k = src
        .tiles
        .iter()
        .position(|(t, _)| t.at() == [0, 0])
        .unwrap();
    src.tiles[k].1.kinds.clear();
    src.tiles[k].1.looks[1].roof = 8;
    let e = src.files().unwrap_err();
    assert_eq!(
        e,
        LandError::TilePaint {
            column: 0,
            row: 0,
            solid: 1,
            paint: 8,
            paints: 8
        }
    );
    assert!(is_sentence(&e), "{e}");
    src.tiles[k].1.looks[1].roof = 7;
    let (files, _) = src.files().unwrap();
    let get = |path: &str| &files.iter().find(|(p, _)| p == path).unwrap().1;
    let (mut m, _) = Manifest::from_bytes(get(land::MANIFEST)).unwrap();
    m.palette.truncate(7);
    let e = m.tile_from([0, 0], get(&land::tile_file([0, 0])));
    assert!(
        matches!(e, Err(LandError::TilePaint { paint: 7, .. })),
        "{e:?}"
    );
    // The writer says the same of a kind and of a model.
    let mut kind = source();
    kind.tiles[0].1.kinds[17] = 8;
    assert!(matches!(
        kind.files(),
        Err(LandError::TileKind { kind: 8, .. })
    ));
    let mut model = source();
    model.instances = vec![file::Instance {
        model: 0,
        at: [1000 * 4, 1000 * 4, 800 * 4],
        yaw: 0,
        scale: 1000,
    }];
    assert!(matches!(
        model.files(),
        Err(LandError::TileModel {
            model: 0,
            models: 0,
            ..
        })
    ));
}

#[test]
fn a_file_s_sections_may_inflate_to_a_small_multiple_of_what_is_real() {
    // Review RW1, F9: a manifest's sections could inflate to 64 MiB and a tile's to 16, a
    // browser's whole memory for one damaged file. The caps are near what is real now: 4 MiB
    // for a manifest; for a tile what its grid's own sections are and 1 MiB for what stands
    // on it. A file that says more is refused before it is inflated, and none is written.
    assert_eq!(land::MAX_BODY_BYTES, 4 << 20);
    assert_eq!(file::max_body_bytes(64), 13_062 + (1 << 20));
    assert_eq!(file::max_body_bytes(1024), 3_280_902 + (1 << 20));
    let src = source();
    let (files, _) = src.files().unwrap();
    let get = |path: &str| &files.iter().find(|(p, _)| p == path).unwrap().1;
    // The header's length is in the clear: a file that only says it is too long.
    let mut manifest = get(land::MANIFEST).clone();
    manifest[8..12].copy_from_slice(&(land::MAX_BODY_BYTES + 1).to_le_bytes());
    let e = Manifest::from_bytes(&manifest).unwrap_err();
    assert_eq!(e, LandError::BodyLength(land::MAX_BODY_BYTES + 1));
    assert!(is_sentence(&e), "{e}");
    let mut tile = get(&land::tile_file([0, 0])).clone();
    let most = file::max_body_bytes(64);
    tile[24..28].copy_from_slice(&(most + 1).to_le_bytes());
    let e = file::read(&tile).unwrap_err();
    assert_eq!(
        e,
        FileError::BodyLength {
            said: most + 1,
            cells: 64,
            most
        }
    );
    assert!(is_sentence(&e), "{e}");
    // A megabyte of zeros that deflates to a kilobyte, under a header that says the cap
    // itself: inflated, and refused with a sentence, having held no more than the cap.
    let zeros = miniz_oxide::deflate::compress_to_vec_zlib(&vec![0u8; most as usize], 9);
    assert!(zeros.len() < 2000, "{}", zeros.len());
    let mut bomb = tile[..file::HEADER_BYTES].to_vec();
    bomb[24..28].copy_from_slice(&most.to_le_bytes());
    bomb.extend_from_slice(&zeros);
    let e = file::read(&bomb).unwrap_err();
    assert!(is_sentence(&e), "{e}");
    // What is real is far inside: this land's manifest and its fullest tile.
    let inflated = |file: &[u8], header: usize| {
        miniz_oxide::inflate::decompress_to_vec_zlib(&file[header..])
            .unwrap()
            .len()
    };
    assert!(inflated(get(land::MANIFEST), land::HEADER_BYTES) < 10_000);
    assert!(inflated(get(&land::tile_file([0, 0])), file::HEADER_BYTES) < 20_000);
    // A writer does not write what a reader would refuse: a tile under 23,000 small solids
    // (46 bytes each), a manifest with an outline of 600,000 corners (8 bytes each).
    let flat = Tile::flat([0, 0], 4096, 64, 0).unwrap();
    let post = |k: i32| Solid {
        at: [8 + (k % 500) * 8, 8 + (k / 500) * 8, 0],
        corners: vec![[0, 0], [8, 0], [0, 8]],
        base: 0,
        top: 40,
        roof: gm_land::Roof::Flat,
        clip: false,
    };
    let crowd = |n: i32| TileData {
        solids: (0..n).map(post).collect(),
        ..TileData::default()
    };
    assert!(file::write_with(&flat, &crowd(22_000)).is_ok());
    let e = file::write_with(&flat, &crowd(23_000)).unwrap_err();
    assert!(
        matches!(e, FileError::BodyLength { cells: 64, .. }) && is_sentence(&e),
        "{e}"
    );
    let mut long = Manifest::from_bytes(get(land::MANIFEST)).unwrap().0;
    long.zones[0].outline = (0..600_000).map(|k| [k, k % 7]).collect();
    assert!(matches!(long.to_bytes(), Err(LandError::BodyLength(_))));
}

#[test]
fn a_land_s_own_distances_and_reaches_reach_the_files_of_its_tiles() {
    // `away` and `near` (docs/WORLD.md 14, 2026-12-26) through the writer: a box the land
    // gives drawn only beyond 256 m and an instance within 256 m reach the files of the
    // tiles that carry them, after the tile's own solids (drawn at every distance), even on a
    // tile with no instance of its own; an instance whose reach is 0 writes none; a land
    // that gives none is written to the bytes it always was.
    let plain = source().files().unwrap();
    let mut src = source();
    src.models = vec!["house".into()];
    let at = |x: i32, y: i32| file::Instance {
        model: 0,
        at: [x * 4, y * 4, 800 * 4],
        yaw: 0,
        scale: 1000,
    };
    src.instances = vec![at(1000, 1000), at(5000, 5000)];
    src.within_m = vec![256, 0];
    src.solids = vec![make::block([1000.0, 1000.0], [40.0, 40.0], 0.0, 790.0, 900.0).unwrap()];
    src.looks = vec![Look { walls: 1, roof: 2 }];
    src.beyond_m = vec![256];
    let dir = scratch("drawn-far");
    src.write(&dir).unwrap();
    let land = LandDir::open(&dir).unwrap();
    let t = land.tile([0, 0]).unwrap().data;
    assert_eq!(t.within_m, vec![256]);
    assert_eq!(t.beyond_m.len(), t.solids.len());
    assert!(t.beyond_m[..t.solids.len() - 1].iter().all(|&m| m == 0));
    assert_eq!(t.beyond(t.solids.len() - 1), 256);
    let far = land.tile([1, 1]).unwrap().data;
    assert_eq!(far.instances.len(), 1);
    assert!(far.within_m.is_empty(), "a reach of 0 writes none");
    let none = Source {
        beyond_m: Vec::new(),
        within_m: Vec::new(),
        ..source()
    };
    assert_eq!(none.files().unwrap(), plain);
}
