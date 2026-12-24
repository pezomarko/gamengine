//! A zone on land (docs/WORLD.md 5): the land read from its directory as a zone reads it,
//! its places as the zone's, and where its arrivals are put.

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_core::trace::{Contents, Hull};
use gm_land::file::TileData;
use gm_land::regions::Zone;
use gm_land::{Source, Tile};
use gm_server::ZoneWorld;

/// A small land: four level tiles of 4,096 units in two zones, `west` (x under 4,096) and
/// `east`; the start in the west, two spawns in the east's `square`, a sign that is no spawn.
fn small_land(dir: &Path) -> u64 {
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
        .to_vec();
    let zone = |key: &str, x0: i32, x1: i32| Zone {
        key: key.into(),
        outline: vec![[x0, 0], [x1, 0], [x1, 8192], [x0, 8192]],
        air: Vec::new(),
    };
    let places = r#"
{
"classname" "info_player_start"
"origin" "1000 1000 40"
"angle" "90"
}
{
"classname" "gm_spawn"
"origin" "6000 6000 40"
"angle" "180"
"team" "0"
}
{
"classname" "gm_spawn"
"origin" "6200 6000 40"
"angle" "180"
"team" "0"
}
{
"classname" "gm_area"
"key" "square"
"origin" "6100 6000 64"
"size" "1024 1024 256"
}
{
"classname" "gm_sign"
"text" "place.square.name"
"origin" "6100 6200 40"
"angle" "0"
}
"#;
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        zones: vec![zone("west", 0, 4096), zone("east", 4096, 8192)],
        places: places.into(),
        ..Source::default()
    }
    .write(dir)
    .unwrap()
}

/// A directory of this test's own, empty.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-server-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_zone_on_land_reads_its_places_and_puts_arrivals_at_its_spawns() {
    let dir = scratch("land-places");
    let hash = small_land(&dir);
    let (world, secs) = ZoneWorld::load_land(&dir).unwrap();
    println!("the small land read in {secs:.3} s");
    // The zone's name is the directory's, its hash the land's (WORLD.md 14).
    assert_eq!(world.name, dir.file_name().unwrap().to_string_lossy());
    assert_eq!(world.hash, hash);
    assert!(world.map().is_none() && world.land().is_some());
    // The places are the zone's: three spawns, the start first; an area; no sign spawns.
    let at: Vec<[f32; 3]> = world.spawns.iter().map(|s| s.origin.to_array()).collect();
    assert_eq!(
        at,
        [
            [1000.0, 1000.0, 40.0],
            [6000.0, 6000.0, 40.0],
            [6200.0, 6000.0, 40.0]
        ]
    );
    assert_eq!(world.areas.len(), 1);
    // A place is a zone of the land or an area, by its name.
    let xs =
        |place: &str| -> Vec<f32> { world.spawns_of(place).iter().map(|s| s.origin.x).collect() };
    assert_eq!(xs("west"), [1000.0]);
    assert_eq!(xs("east"), [6000.0, 6200.0]);
    assert_eq!(xs("square"), [6000.0, 6200.0]);
    assert!(xs("nowhere").is_empty());
    // Arrivals: the first spawn when nothing is named; else the places in turn, each
    // place's spawns in turn.
    let arrive = |places: &[&str], n: usize| -> f32 {
        let places: Vec<String> = places.iter().map(|p| p.to_string()).collect();
        world.land_arrival(&places, n).unwrap().origin.x
    };
    assert_eq!(
        (0..4).map(|n| arrive(&[], n)).collect::<Vec<_>>(),
        [1000.0; 4]
    );
    assert_eq!(
        (0..3).map(|n| arrive(&["square"], n)).collect::<Vec<_>>(),
        [6000.0, 6200.0, 6000.0]
    );
    assert_eq!(
        (0..4)
            .map(|n| arrive(&["west", "square"], n))
            .collect::<Vec<_>>(),
        [1000.0, 6000.0, 1000.0, 6200.0]
    );
    // What bodies move on is the land: open over the ground, solid under it.
    let land = world.collision();
    assert_eq!(
        land.point_contents(Hull::Player, Vec3::new(1000.0, 1000.0, 40.0)),
        Contents::Empty
    );
    assert_eq!(
        land.point_contents(Hull::Player, Vec3::new(1000.0, 1000.0, -40.0)),
        Contents::Solid
    );
    assert!(
        land.slide_steps_off(),
        "land's slide steps off (WORLD.md 4)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_map_s_arrivals_are_no_land_s() {
    // On a map nothing changes: no land, no arrival of the land's rule, no place by name.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/vocab.bsp"
    );
    let world = ZoneWorld::load(Path::new(path)).unwrap();
    assert!(world.land().is_none() && world.map().is_some());
    assert!(world.land_arrival(&[], 0).is_none());
    assert!(world.spawns_of("yard").is_empty());
    assert!(!world.collision().slide_steps_off());
}
