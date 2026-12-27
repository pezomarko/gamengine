//! Where a land's arrivals are put when many arrive at one place (docs/WORLD.md 5: spread over
//! its spawns and the ground round them; review RW2, F3, whose test this is), and what a body
//! put inside another could do. The zone's own rule, by its own calls
//! (`ZoneWorld::land_arrival_spot`, `Zone::add_player_at`: zone/arrivals.rs).

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_core::sim::{Input, Zone};
use gm_core::tick::TickRate;
use gm_land::file::TileData;
use gm_land::{Source, Tile};
use gm_server::ZoneWorld;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

/// Four level tiles, one zone, one place `square` with two spawns 400 units apart.
fn small_land(dir: &Path) {
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
        .to_vec();
    let places = r#"
{
"classname" "gm_spawn"
"origin" "6000 6000 40"
"angle" "0"
}
{
"classname" "gm_spawn"
"origin" "6400 6000 40"
"angle" "0"
}
{
"classname" "gm_area"
"key" "square"
"origin" "6200 6000 64"
"size" "2048 2048 256"
}
"#;
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        zones: vec![gm_land::regions::Zone {
            key: "all".into(),
            outline: vec![[0, 0], [8192, 0], [8192, 8192], [0, 8192]],
            air: Vec::new(),
        }],
        places: places.into(),
        ..Source::default()
    }
    .write(dir)
    .unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-server-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn many_arrivals_at_a_place_of_a_land_each_get_a_spot_of_their_own() {
    let dir = scratch("land-arrivals");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let build = pack.build("blade").expect("the blade").clone();
    let mut zone = Zone::new(rate, 1, world.spawns.clone(), pack);
    // 76 arrivals in one tick at a place with two spawns (WORLD.md 11's square case puts 600
    // at 16 spawns, 37.5 a spawn, and they join within a second), as zone/arrivals.rs puts
    // them: the place's spawns in turn, the first free spot near the spawn.
    let places = vec!["square".to_string()];
    let mut at: Vec<Vec3> = Vec::new();
    for n in 0..76 {
        let (spot, yaw) = world
            .land_arrival_spot(&zone, world.collision(), &places, n)
            .unwrap();
        zone.add_player_at(build.clone(), 0, spot, yaw);
        at.push(spot);
    }
    let inside_another = (0..at.len())
        .filter(|&i| (0..i).any(|j| (at[i] - at[j]).truncate().length() < 1.0))
        .count();
    println!(
        "76 arrivals at 2 spawns: {inside_another} were put on the very spot of an earlier one \
         (the first at arrival {:?})",
        (0..at.len()).find(|&i| (0..i).any(|j| (at[i] - at[j]).truncate().length() < 1.0))
    );
    // What one of the stacked can do: it pushes east for two seconds.
    let stacked = zone.players().map(|p| p.id).max().unwrap();
    let before = zone.player(stacked).unwrap().mover.mv.origin;
    for tick in 1..=128u32 {
        let go = Input {
            yaw: 0.0,
            forward: 1.0,
            ..Input::default()
        };
        zone.queue_input(stacked, tick, go, 0);
        zone.step(world.collision());
    }
    let after = zone.player(stacked).unwrap().mover.mv.origin;
    println!(
        "the last arrival, pushing east for 2 s: from {before:?} to {after:?} ({:.0} units)",
        (after - before).length()
    );
    assert_eq!(
        inside_another, 0,
        "{inside_another} of 76 arrivals were put inside a body that stood there"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The built pair (`gm-tools land build pair --out target/land/pair`), or `GM_PAIR_LAND`.
fn pair() -> Option<PathBuf> {
    let dir = std::env::var_os("GM_PAIR_LAND")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/land/pair"));
    dir.join("land.gmlm").exists().then_some(dir)
}

/// WORLD.md 11's square case as the zone puts it down: `n` arrivals in one tick at the Great
/// Square's spawns (the bots of a run join within a second), then every body runs for ten
/// seconds. How many were put inside another, and how many are still where they were put.
fn square_case(n: usize) -> (usize, usize, usize) {
    let Some(dir) = pair() else {
        println!("the pair is not built: skipped");
        return (0, 0, 0);
    };
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let build = pack.build("blade").expect("the blade").clone();
    let mut zone = Zone::new(rate, 1, world.spawns.clone(), pack);
    let places = vec!["great_square".to_string()];
    let spawns = world.spawns_of("great_square").len();
    let mut at: Vec<(u32, Vec3)> = Vec::new();
    for k in 0..n {
        let (spot, yaw) = world
            .land_arrival_spot(&zone, world.collision(), &places, k)
            .unwrap();
        let id = zone.add_player_at(build.clone(), 0, spot, yaw);
        at.push((id, spot));
    }
    let inside_another = (0..at.len())
        .filter(|&i| (0..i).any(|j| (at[i].1 - at[j].1).truncate().length() < 1.0))
        .count();
    // Every body runs a heading of its own (the golden angle apart) and takes another
    // whenever a second brought it less than 32 units on, as a wanderer turns from what is
    // in its way.
    let mut yaw: Vec<f32> = (0..n)
        .map(|k| (k as f32 * 137.5).rem_euclid(360.0))
        .collect();
    let mut last: Vec<Vec3> = at.iter().map(|(_, p)| *p).collect();
    for tick in 1..=640u32 {
        for (k, (id, _)) in at.iter().enumerate() {
            let go = Input {
                yaw: yaw[k],
                forward: 1.0,
                ..Input::default()
            };
            zone.queue_input(*id, tick, go, 0);
        }
        zone.step(world.collision());
        if tick % 64 == 0 {
            for (k, (id, _)) in at.iter().enumerate() {
                let now = zone.player(*id).unwrap().mover.mv.origin;
                if (now - last[k]).truncate().length() < 32.0 {
                    yaw[k] = (yaw[k] + 97.0).rem_euclid(360.0);
                }
                last[k] = now;
            }
        }
    }
    let moved = |id: u32, from: Vec3| {
        (zone.player(id).unwrap().mover.mv.origin - from)
            .truncate()
            .length()
    };
    let held = at
        .iter()
        .filter(|(id, from)| moved(*id, *from) < 64.0)
        .count();
    let slow = at
        .iter()
        .filter(|(id, from)| moved(*id, *from) < 640.0)
        .count();
    println!(
        "{n} arrivals at the Great Square's {spawns} spawns in one tick: {inside_another} put \
         on the spot of an earlier one; after 10 s of running, {held} have come \
         less than 64 units from where they were put, {slow} less than 640 (a free body runs \
         3,060)"
    );
    (inside_another, held, slow)
}

#[test]
fn the_square_case_of_the_measurement_puts_nobody_inside_another() {
    // Nobody is put inside another. (Who has not come 64 units in ten seconds is told, not
    // failed: since gm-core lets two bodies a hair in each other go, a stacked body is not held
    // by the one it stands in, and one of 600 running about the square can be held by the crowd
    // at a spot of its own.)
    let mut failed = Vec::new();
    for n in [64usize, 200, 400, 600] {
        let (inside, held, _) = square_case(n);
        if inside > 0 || held * 100 > n {
            failed.push(format!(
                "{n}: {inside} put inside another, {held} held after 10 s"
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("; "));
}
