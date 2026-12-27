//! The stack on land (docs/WORLD.md 5, docs/HUB.md 3.11): a hub and a zone on a land under
//! it; a character that logs in through the hub as a player does arrives on the land, walks,
//! leaves, and is found where it stood when it comes back, facing as it faced; a character
//! whose place is no place to stand any more arrives at the rest place nearest to it.
//! Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it the test is skipped.

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use gm_bot::{Behaviour, BotConfig, HubFlowConfig, run_hub_flow};
use gm_core::tick::TickRate;
use gm_hub::db::CharacterRow;
use gm_hub::protocol::LocationSummary;
use gm_hub::{Db, HubConfig, HubKey};
use gm_land::file::TileData;
use gm_land::regions::Zone;
use gm_land::{Source, Tile};
use gm_net::transport::{Identity, hub_server_config, server_config};
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneWorld};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const MAPS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");
const SECRET: &str = "test-zone-secret";
/// The zone on land, as the land's stack names it (scripts/dev/land-stack.sh).
const COUNTRY: &str = "country";

/// A level land of four tiles of 4,096 units (8,192 a side) in two zones, `west` and `east`:
/// two first spawns (a newcomer's), two rest places of two spawns each, `r1` in the west and
/// `r2` in the east, and a door's arrivals that are no rest place.
fn rested_land(dir: &Path) -> u64 {
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
        .to_vec();
    let zone = |key: &str, x0: i32, x1: i32| Zone {
        key: key.into(),
        outline: vec![[x0, 0], [x1, 0], [x1, 8192], [x0, 8192]],
        air: Vec::new(),
    };
    let spawn = |at: [i32; 2], angle: i32, key: &str| {
        format!(
            "{{\n\"classname\" \"gm_spawn\"\n\"team\" \"0\"\n{key}\n\"origin\" \"{} {} 40\"\n\"angle\" \"{angle}\"\n}}\n",
            at[0], at[1]
        )
    };
    let places = [
        spawn([1000, 1000], 0, "\"first\" \"1\""),
        spawn([1000, 1100], 0, "\"first\" \"1\""),
        spawn([2000, 2000], 90, "\"rest\" \"r1\""),
        spawn([2100, 2000], 90, "\"rest\" \"r1\""),
        spawn([6000, 6000], 180, "\"rest\" \"r2\""),
        spawn([6100, 6000], 180, "\"rest\" \"r2\""),
        spawn([4000, 7000], 270, "\"rest\" \"from:door\""),
    ]
    .concat();
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        zones: vec![zone("west", 0, 4096), zone("east", 4096, 8192)],
        places,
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

/// The hub, on the test's database.
async fn hub(
    db: &Db,
    content: &gm_core::build::ContentPack,
) -> (
    std::net::SocketAddr,
    Vec<u8>,
    tokio::task::JoinHandle<anyhow::Result<()>>,
) {
    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let cert = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    let cfg = HubConfig {
        zone_secret: SECRET.into(),
        content: content.clone(),
        key: HubKey::generate(),
        session_secs: 3600,
        auth_per_minute: 100.0,
        accounts_per_day: 1000,
        econ_per_second: 1000.0,
        party_sweep: Duration::from_millis(300),
        party_away: Duration::from_secs(2),
        items: Default::default(),
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-models-land-{}", std::process::id())),
        ingest: gm_hub::IngestMode::InProcess(gm_ingest::in_process),
        ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
        // Where a character that has been nowhere enters: the land (scripts/dev/land-stack.sh).
        start_zone: Some(COUNTRY.into()),
        blurbs: Vec::new(),
    };
    let task = tokio::spawn(gm_hub::run(
        cfg,
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    (addr, cert, task)
}

/// The zone on the land in `dir`, under the hub, registered as [`COUNTRY`].
async fn zone(
    dir: &Path,
    hub: std::net::SocketAddr,
    hub_cert: Vec<u8>,
    content: gm_core::build::ContentPack,
) -> tokio::task::JoinHandle<anyhow::Result<gm_server::ZoneReport>> {
    let identity = Identity::generate(&["localhost"]).unwrap();
    let (world, _) = ZoneWorld::load_land(dir).unwrap();
    let world = Arc::new(world);
    let endpoint = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    let link = HubLink::connect(HubLinkConfig {
        addr: hub,
        cert_der: hub_cert,
        zone: COUNTRY.into(),
        secret: SECRET.into(),
        map: world.name.clone(),
        map_hash: world.hash,
        public_addr: addr,
        zone_cert_der: identity.cert_der().to_vec(),
        web: None,
        min_trust: 0,
        requires: Vec::new(),
        max_players: 64,
    })
    .await
    .expect("the zone on land registers");
    let cfg = ZoneConfig {
        max_ticks: Some(64 * 60),
        report_every: Duration::from_secs(5),
        content,
        hub: Some(link),
        wild: true,
        ..ZoneConfig::default()
    };
    tokio::spawn(gm_server::run(cfg, world, endpoint, std::future::pending()))
}

/// A trip through the hub: log in (the account made at the first), the character `Ana` made
/// if it is not there, enter wherever the hub sends it, play `secs` as `behaviour` on the
/// land, leave, log out.
fn trip(
    hub: std::net::SocketAddr,
    hub_cert: &[u8],
    land: &(String, Arc<gm_bot::Land>),
    behaviour: Behaviour,
    secs: u64,
) -> HubFlowConfig {
    HubFlowConfig {
        hub,
        hub_cert_der: hub_cert.to_vec(),
        email: "ana@bots.test".into(),
        password: "a test password".into(),
        register: true,
        character: "Ana".into(),
        preset: "blade".into(),
        // "": where it was, else the hub's start zone (HUB.md 3.8).
        zone: String::new(),
        travel_after: None,
        travel_to: None,
        maps_dir: MAPS_DIR.into(),
        land: Some(land.clone()),
        bot: BotConfig {
            name: String::new(),
            seed: 11,
            behaviour,
            rate: TickRate::COMBAT,
            run_ticks: 0,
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
        },
        play: Duration::from_secs(secs),
        list_for_hire: None,
        sell_at: None,
        trade_for: None,
        hire: 0,
    }
}

/// The hub's record of the character, once it is offline again (its leaving save is in).
async fn offline(db: &Db) -> CharacterRow {
    for _ in 0..400 {
        let rows = db.characters_of(1).await.unwrap_or_default();
        if let Some(r) = rows.iter().find(|r| r.name == "Ana")
            && r.summary().location == LocationSummary::Offline
            && r.pos_zone.is_some()
        {
            return r.clone();
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("Ana is not offline with a place of its own after 10 s");
}

fn said(row: &CharacterRow) -> String {
    format!(
        "location {:?} pos_zone {:?} position {:.2},{:.2},{:.2} yaw {:.2}",
        row.summary().location,
        row.pos_zone,
        row.position[0],
        row.position[1],
        row.position[2],
        row.yaw
    )
}

/// The smallest turn between two yaws in degrees.
fn turn(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_character_comes_back_to_the_land_where_it_left_facing_as_it_faced() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let dir = scratch("land-stack");
    rested_land(&dir);
    let (hub_addr, hub_cert, _hub) = hub(&db, &content).await;
    let zone = zone(&dir, hub_addr, hub_cert.clone(), content.clone()).await;
    // The bot stands on the land its zone names, and walks a way of 79 metres from the first
    // spawns: east, then north-east, so that it leaves facing neither axis.
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let mut land = gm_bot::Land::new(world.land().unwrap().clone());
    land.ways = vec![vec![
        glam::Vec2::new(1000.0, 1000.0),
        glam::Vec2::new(2400.0, 1000.0),
        glam::Vec2::new(3200.0, 1800.0),
    ]];
    let land = (world.name.clone(), Arc::new(land));
    bots::mark("ana@bots.test", "a test password").await;

    // The first arrival: a newcomer, on the land's first spawns; it walks, leaves.
    let first = run_hub_flow(trip(hub_addr, &hub_cert, &land, Behaviour::Walk, 10))
        .await
        .expect("the first trip");
    let went = &first.reports[0];
    let before = offline(&db).await;
    println!(
        "the first trip: zones {:?}; arrived {:?} left {:?} travelled {:.0} u",
        first.zones, went.arrived, went.left, went.travelled
    );
    println!("the hub's record after it left: {}", said(&before));
    assert_eq!(first.zones, [format!("{COUNTRY}:{}", world.name)]);
    let (arrived, _) = went.arrived.expect("an arrival");
    assert!(
        (arrived[0] - 1000.0).abs() < 80.0 && (arrived[1] - 1000.0).abs() < 180.0,
        "a newcomer arrives at the first spawns: {arrived:?}"
    );
    assert!(
        went.travelled > 1500.0,
        "it walked: {:.0} u",
        went.travelled
    );
    assert_eq!(
        before.pos_zone.as_deref(),
        Some(COUNTRY),
        "the place is the zone on land's"
    );
    assert!(
        before.position[0] > 2800.0 && before.position[1] > 1400.0,
        "saved where it walked to: {}",
        said(&before)
    );
    assert!(
        turn(before.yaw, 45.0) < 10.0,
        "it left facing the way it walked, north-east: {}",
        said(&before)
    );

    // It comes back and stands where it left, facing as it faced.
    let back = run_hub_flow(trip(hub_addr, &hub_cert, &land, Behaviour::Hold, 3))
        .await
        .expect("the return");
    let (at, yaw) = back.reports[0].arrived.expect("an arrival");
    let after = offline(&db).await;
    println!(
        "the return: zones {:?}; arrived at {at:?} facing {yaw:.2}",
        back.zones
    );
    println!("the hub's record after it left again: {}", said(&after));
    let off = glam::Vec3::from(at) - glam::Vec3::from(before.position);
    assert!(
        off.length() < 1.0,
        "{:.2} u from where it left ({at:?}, {})",
        off.length(),
        said(&before)
    );
    assert!(
        turn(yaw, before.yaw) <= 0.051,
        "facing {yaw} after {}",
        before.yaw
    );

    // A place of its own that is no place to stand (an operator put it under the ground):
    // it arrives at the rest place nearest to it, `r1`'s first spawn, facing as it faces.
    assert!(
        db.place(after.id, COUNTRY, [2600.0, 2400.0, -500.0], 10.0)
            .await
            .unwrap()
    );
    let rested = run_hub_flow(trip(hub_addr, &hub_cert, &land, Behaviour::Hold, 3))
        .await
        .expect("the return to a lost place");
    let (at, yaw) = rested.reports[0].arrived.expect("an arrival");
    println!("a lost place: arrived at {at:?} facing {yaw:.2}");
    assert!(
        (at[0] - 2000.0).abs() < 1.0 && (at[1] - 2000.0).abs() < 1.0,
        "at r1's first spawn: {at:?}"
    );
    assert!(turn(yaw, 90.0) <= 0.051, "facing as r1 faces: {yaw}");
    // A place saved on a map now retired, under the id the land is served by (the Town's
    // coordinates under `town` at the switch-over, HUB.md 3.11): on the land it is ground to
    // stand on, far from where its owner stood, and the body arrives there; once the zone's
    // places are retired it arrives where one that has been nowhere does, at the first
    // spawns, and a second retiring clears nothing.
    assert!(
        db.place(after.id, COUNTRY, [640.0, 520.0, 40.0], 90.0)
            .await
            .unwrap()
    );
    let stale = run_hub_flow(trip(hub_addr, &hub_cert, &land, Behaviour::Hold, 3))
        .await
        .expect("an entry on a map's place");
    let (at, _) = stale.reports[0].arrived.expect("an arrival");
    println!("a retired map's place, kept: arrived at {at:?}");
    assert!(
        (at[0] - 640.0).abs() < 1.0 && (at[1] - 520.0).abs() < 1.0,
        "{at:?}"
    );
    assert!(
        db.place(after.id, COUNTRY, [640.0, 520.0, 40.0], 90.0)
            .await
            .unwrap()
    );
    use gm_hub::db::Retired;
    assert_eq!(
        db.retire_places(COUNTRY).await.unwrap(),
        Retired::Cleared(1)
    );
    let fresh = run_hub_flow(trip(hub_addr, &hub_cert, &land, Behaviour::Hold, 3))
        .await
        .expect("an entry after the places were retired");
    let (at, _) = fresh.reports[0].arrived.expect("an arrival");
    println!("a retired map's place, retired: arrived at {at:?}");
    assert!(
        (at[0] - 1000.0).abs() < 80.0 && (at[1] - 1000.0).abs() < 180.0,
        "at the first spawns: {at:?}"
    );
    assert_eq!(db.retire_places(COUNTRY).await.unwrap(), Retired::Before);
    let last = offline(&db).await;
    println!("the hub's record at the end: {}", said(&last));
    zone.abort();
    let _ = std::fs::remove_dir_all(&dir);
}
