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
"origin" "2000 2000 40"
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
            [2000.0, 2000.0, 40.0],
            [6000.0, 6000.0, 40.0],
            [6200.0, 6000.0, 40.0]
        ]
    );
    assert_eq!(world.areas.len(), 1);
    // A place is a zone of the land or an area, by its name.
    let xs =
        |place: &str| -> Vec<f32> { world.spawns_of(place).iter().map(|s| s.origin.x).collect() };
    assert_eq!(xs("west"), [2000.0]);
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
        [2000.0; 4]
    );
    assert_eq!(
        (0..3).map(|n| arrive(&["square"], n)).collect::<Vec<_>>(),
        [6000.0, 6200.0, 6000.0]
    );
    assert_eq!(
        (0..4)
            .map(|n| arrive(&["west", "square"], n))
            .collect::<Vec<_>>(),
        [2000.0, 6000.0, 2000.0, 6200.0]
    );
    // What bodies move on is the land: open over the ground, solid under it.
    let land = world.collision();
    assert_eq!(
        land.point_contents(Hull::Player, Vec3::new(2000.0, 2000.0, 40.0)),
        Contents::Empty
    );
    assert_eq!(
        land.point_contents(Hull::Player, Vec3::new(2000.0, 2000.0, -40.0)),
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

/// A bot of the swarm, as `gm-bot` makes them: numbered by its seed's last digits.
fn bot(i: u64, behaviour: gm_bot::Behaviour, ticks: u32) -> gm_bot::BotConfig {
    gm_bot::BotConfig {
        name: format!("land{i}"),
        seed: 7000 + i,
        behaviour,
        rate: gm_core::tick::TickRate::COMBAT,
        run_ticks: ticks,
        build: None,
        team: 0,
        counter_pick: false,
        travel_to: None,
        travel_after_ticks: 0,
        stall_tile: None,
        aim: Default::default(),
        report_after_ticks: 0,
        say: None,
        social: Default::default(),
    }
}

/// A zone on the small land over real UDP on loopback, `n` bots of `behaviour` on it with
/// `land` as their world, for `secs` seconds: the bots' reports and the zone's.
async fn on_land(
    dir: &Path,
    cfg: gm_server::ZoneConfig,
    land: std::sync::Arc<gm_bot::Land>,
    n: u64,
    behaviour: gm_bot::Behaviour,
    secs: u32,
) -> (Vec<gm_bot::BotReport>, gm_server::ZoneReport) {
    use gm_net::transport::{Identity, client_config, server_config};
    let identity = Identity::generate(&["localhost"]).unwrap();
    let (world, _) = ZoneWorld::load_land(dir).unwrap();
    let endpoint = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    let cfg = gm_server::ZoneConfig {
        max_ticks: Some(64 * (secs as u64 + 3)),
        report_every: std::time::Duration::from_secs(1),
        wild: true,
        ..cfg
    };
    let server = tokio::spawn(gm_server::run(
        cfg,
        std::sync::Arc::new(world),
        endpoint,
        std::future::pending(),
    ));
    let mut client = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    client.set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let mut bots = Vec::new();
    for i in 0..n {
        let (client, world) = (client.clone(), gm_bot::World::Land(land.clone()));
        let cfg = bot(i, behaviour, 64 * secs);
        bots.push(tokio::spawn(async move {
            gm_bot::run_bot(&client, addr, cfg, world, std::future::pending()).await
        }));
    }
    let mut reports = Vec::new();
    for b in bots {
        reports.push(b.await.unwrap().unwrap());
    }
    (reports, server.await.unwrap().unwrap())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn walkers_walk_a_way_of_a_land_over_real_udp_and_no_position_is_corrected() {
    // Four walkers put down at the land's first spawn (the zone stands the later ones in a
    // ring round it, from due east on), setting out two seconds apart in the order they were
    // put down, along a way that leaves south, 3,100 units with two bends: each where the way
    // ends (the first stands on it, the others beside), at the run's pace the whole way,
    // its position never corrected.
    let dir = scratch("land-walk");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let mut land = gm_bot::Land::new(world.land().unwrap().clone());
    land.ways = vec![
        [
            [2000.0, 2000.0],
            [2000.0, 500.0],
            [3200.0, 500.0],
            [3500.0, 800.0],
        ]
        .map(glam::Vec2::from)
        .to_vec(),
    ];
    land.walk_gap = 2.0;
    let cfg = gm_server::ZoneConfig::default();
    let (bots, zone) = on_land(
        &dir,
        cfg,
        std::sync::Arc::new(land),
        4,
        gm_bot::Behaviour::Walk,
        20,
    )
    .await;
    for r in &bots {
        let w = r.walk.as_ref().expect("a walker's report");
        println!(
            "{}: entity {} done {} in {:.1} s, slowest half second {:.0} u/s, off the line \
             {:.1} u, {:.1} u from the end, corrections {} (unexplained {}, the largest {:.1} \
             u)",
            r.name,
            r.entity,
            w.done,
            w.secs,
            w.slowest,
            w.off,
            w.to_end,
            r.client.corrections,
            r.client.corrections_unexplained,
            r.client.max_correction
        );
        assert!(w.done, "{}: {:?}", r.name, w);
        // (The first to arrive stands on the end; the others stop beside it.)
        assert!(w.to_end < 192.0, "{}: {} from the end", r.name, w.to_end);
        assert!(w.slowest > 250.0, "{}: a stop: {:?}", r.name, w);
        // No position is ever put right; a correction of the velocity alone (a contact
        // resolved a frame apart, PROTOCOL.md 7.2) is counted and said, not failed.
        assert_eq!(
            r.client.corrections, r.client.corrections_velocity_only,
            "{}: a position corrected",
            r.name
        );
        assert_eq!(r.client.corrections_unexplained, 0, "{}", r.name);
    }
    println!(
        "zone: tick mean {:.0} us, p99 {:.0} us, starved {}",
        zone.tick_mean_us, zone.tick_p99_us, zone.starved_ticks
    );
    assert_eq!(zone.joins, 4);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_land_a_client_is_sent_nobody_beyond_the_far_radius() {
    // Three bodies stand at the west's start and three in the east's square, 7,000 units
    // apart: with a far radius of 3,000 each is sent its own group and nobody of the other
    // (a map's rule, the PVS of a land, would send all five).
    let dir = scratch("land-far");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let land = gm_bot::Land::new(world.land().unwrap().clone());
    let cfg = gm_server::ZoneConfig {
        arrive_at: vec!["west".into(), "square".into()],
        sky: gm_server::sky::OpenSky {
            k: 96,
            far: 3000.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let (bots, zone) = on_land(
        &dir,
        cfg,
        std::sync::Arc::new(land),
        6,
        gm_bot::Behaviour::Hold,
        4,
    )
    .await;
    for r in &bots {
        println!("{}: others seen at most {}", r.name, r.others_seen_max);
        assert_eq!(r.others_seen_max, 2, "{}", r.name);
    }
    assert_eq!(zone.joins, 6);
    let _ = std::fs::remove_dir_all(&dir);
}

/// docs/WORLD.md 2.3, "Deep water carries a body back", over real UDP: the small land with a
/// sea east of x 4,096, 100 units over its ground, and a way from the start into it. A walker
/// that holds to the way is set down on the strand again and again and told why (once in
/// five seconds at most); it never comes to the way's end, and when it leaves it stands no
/// farther into the sea than a body runs in the wade.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_walker_that_walks_into_the_sea_is_carried_back_over_real_udp() {
    let dir = scratch("land-sea");
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
        .to_vec();
    let places =
        "{\n\"classname\" \"info_player_start\"\n\"origin\" \"2000 2000 40\"\n\"angle\" \"0\"\n}\n";
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        waters: vec![gm_land::regions::Water {
            key: "sea".into(),
            level: 100 * 4,
            outline: vec![[4096, 0], [8192, 0], [8192, 8192], [4096, 8192]],
        }],
        places: places.into(),
        ..Source::default()
    }
    .write(&dir)
    .unwrap();
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let mut land = gm_bot::Land::new(world.land().unwrap().clone());
    land.ways = vec![
        [[2000.0, 2000.0], [6000.0, 2000.0]]
            .map(glam::Vec2::from)
            .to_vec(),
    ];
    let cfg = gm_server::ZoneConfig::default();
    let (bots, zone) = on_land(
        &dir,
        cfg,
        std::sync::Arc::new(land),
        1,
        gm_bot::Behaviour::Walk,
        20,
    )
    .await;
    let r = &bots[0];
    let w = r.walk.as_ref().expect("a walker's report");
    let told = gm_words::w(gm_words::W::SaidDeepWaterText);
    let times = r
        .heard
        .iter()
        .filter(|(from, text)| *from == 0 && text == told)
        .count();
    let left = r.left.expect("where it stood when it left").0;
    println!(
        "{}: {:.0} of {:.0} u along the way, told {times} times, left at {left:?}, corrections \
         {} (the largest {:.0} u)",
        r.name, w.progress, w.length, r.client.corrections, r.client.max_correction
    );
    assert!(
        (2..=4).contains(&times),
        "told {times} times: {:?}",
        r.heard
    );
    assert!(r.client.corrections >= 4, "{:?}", r.client);
    assert!(!w.done, "{w:?}");
    // The sea begins at 4,096; a body runs under 480 units in the wade and its looks.
    assert!(left[0] <= 4096.0 + 480.0, "{left:?}");
    assert!(r.client.max_correction >= 64.0, "{:?}", r.client);
    assert_eq!(zone.joins, 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// docs/WORLD.md 4 and 16 over real UDP: a client slow to send its first frame (a browser
/// fetching the land, a phone on a slow line) is not set down for having no footing. Its body
/// runs no step until a frame comes, so it rests where the zone put it, over the ground and
/// not yet on it; the zone's look for a body held on no floor counts the body's own frames,
/// and before the cure it set this one down at the nearest rest place after three seconds
/// (TB-240). The land: level, the start at (2000, 2000), a rest place 5,657 units off.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_that_sends_nothing_for_seconds_after_it_enters_is_not_set_down() {
    use std::time::Duration;

    use bytes::Bytes;
    use gm_core::build::Sheet;
    use gm_core::sim::Input;
    use gm_net::control::{self, FromClient, FromZone};
    use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};
    let dir = scratch("land-slow");
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
        .to_vec();
    let places = "{\n\"classname\" \"info_player_start\"\n\"origin\" \"2000 2000 40\"\n\"angle\" \"0\"\n}\n\
                  {\n\"classname\" \"gm_spawn\"\n\"rest\" \"r1\"\n\"origin\" \"6000 6000 40\"\n\"angle\" \"90\"\n}\n";
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        zones: vec![Zone {
            key: "monastery_valley".into(),
            outline: vec![[0, 0], [8192, 0], [8192, 8192], [0, 8192]],
            air: Vec::new(),
        }],
        places: places.into(),
        ..Source::default()
    }
    .write(&dir)
    .unwrap();
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let (walls, _) = ZoneWorld::load_land(&dir).unwrap();
    assert_eq!(world.rest_places.len(), 1);
    let identity = Identity::generate(&["localhost"]).unwrap();
    let listen = "127.0.0.1:0".parse().unwrap();
    let endpoint = quinn::Endpoint::server(server_config(&identity).unwrap(), listen).unwrap();
    let addr = endpoint.local_addr().unwrap();
    let cfg = gm_server::ZoneConfig {
        wild: true,
        ..Default::default()
    };
    let rate = cfg.rate;
    let zone = tokio::spawn(gm_server::run(
        cfg,
        std::sync::Arc::new(world),
        endpoint,
        std::future::pending(),
    ));
    let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    endpoint
        .set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
    let (mut send, recv) = conn.open_bi().await.unwrap();
    let mut recv = control::Reader::new(recv);
    let hello = FromClient::Hello {
        version: gm_net::PROTOCOL_VERSION as u16,
        name: "Slow".into(),
        token: Vec::new(),
        build: None,
        team: 0,
    };
    control::send(&mut send, &hello).await.unwrap();
    let Some(FromZone::Welcome { entity, .. }) = recv.recv().await.unwrap() else {
        panic!("no welcome");
    };
    let Some(FromZone::Content {
        pack, own, team, ..
    }) = recv.recv().await.unwrap()
    else {
        panic!("no content");
    };
    let mut client = gm_net::client::ClientState::new(entity, rate, Sheet::new(own, &pack, team));
    let told = gm_words::w(gm_words::W::SaidNoFootingText);
    let mut heard = Vec::new();
    // Six seconds of nothing sent (the zone's snapshots read all the while); then a second
    // and a half of frames that stand still, as a client's first are once it has the land.
    let start = tokio::time::Instant::now();
    let (quiet_until, end) = (
        start + Duration::from_secs(6),
        start + Duration::from_millis(7500),
    );
    let mut next = quiet_until;
    let mut frames = 0u32;
    while tokio::time::Instant::now() < end {
        tokio::select! {
            _ = tokio::time::sleep_until(next) => {
                next += rate.period();
                let input = Input { yaw: 0.0, ..Input::default() };
                let frame = client.local_tick(walls.collision(), input);
                conn.send_datagram(Bytes::from(frame.encode())).unwrap();
                client.prune(client.render_tick(0.0));
                frames += 1;
            }
            dg = conn.read_datagram() => {
                let _ = client.on_snapshot(walls.collision(), &dg.unwrap());
            }
            msg = recv.recv::<FromZone>() => {
                if let Some(FromZone::ChatFrom { from: 0, text }) = msg.unwrap() {
                    heard.push((start.elapsed().as_secs_f32(), text));
                }
            }
        }
    }
    zone.abort();
    let at = client.mover.mv.origin;
    println!(
        "after {frames} frames: at {at}, on the ground {}, corrections {} (the largest {:.0} u), \
         heard {heard:?}",
        client.mover.mv.on_ground, client.stats.corrections, client.stats.max_correction
    );
    assert!(client.synced() && frames > 64, "{frames}");
    assert!(
        !heard.iter().any(|(_, text)| text == told),
        "set down for no footing: {heard:?}"
    );
    let off = at.truncate().distance(glam::Vec2::new(2000.0, 2000.0));
    assert!(off < 32.0, "{off:.0} u from where it was put: {at}");
    assert!(client.mover.mv.on_ground, "{at}");
    let _ = std::fs::remove_dir_all(&dir);
}
