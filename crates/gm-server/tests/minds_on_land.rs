//! Minds on land over the wire (docs/WORLD.md 7, "Minds on land"): a zone on a land whose
//! places hold a camp's posts runs the camp's minds on the land's tiles, and a bot of the
//! Soldier's kit (the build `blade`) that arrives in sight of it pulls it and fights it over
//! real UDP.

use std::path::{Path, PathBuf};

use gm_land::file::TileData;
use gm_land::noise::{ONE, ValueNoise};
use gm_land::regions::Zone;
use gm_land::{Source, Tile, make};
use gm_server::ZoneWorld;

const SIDE: u32 = 4096;
const SPACING: u32 = 64;

/// The ground's height at whole units, in quarter units: hills of 64 units over 2,048.
fn height(x: i64, y: i64) -> i32 {
    let noise = ValueNoise::new(0x1a4d);
    (4 * 200 + noise.fractal(x, y, 2048, 3) * 4 * 64 / ONE) as i32
}

fn ground(x: f32, y: f32) -> f32 {
    height(x as i64, y as i64) as f32 / 4.0
}

/// A small land: three by three tiles of 4,096 units of hills in one zone, a wall west of the
/// camp, the start in the south and a camp of five 900 units north of it (its leader at its
/// fire, two cutthroats east and west of him, two venomers north and south), all of them the
/// land's places.
fn hills(dir: &Path) -> u64 {
    let tiles = (0..9)
        .map(|k| {
            let t = Tile::from_fn([k % 3, k / 3], SIDE, SPACING, height).unwrap();
            (t, TileData::default())
        })
        .collect();
    let wall = make::wall(
        &[[5400.0, 5000.0], [5400.0, 7400.0]],
        8.0,
        &[(f64::from(ground(5400.0, 6200.0)) - 200.0, 600.0)],
    )
    .unwrap();
    let at = |x: f32, y: f32| format!("{x} {y} {}", ground(x, y) + 40.0);
    let post = |creature: &str, x: f32, y: f32, angle: f32| {
        format!(
            "{{\n\"classname\" \"gm_creature\"\n\"creature\" \"{creature}\"\n\"encounter\" \
             \"hill_camp\"\n\"origin\" \"{}\"\n\"angle\" \"{angle}\"\n}}\n",
            at(x, y)
        )
    };
    let (mx, my) = (6000.0, 6100.0);
    let mut places = format!(
        "{{\n\"classname\" \"info_player_start\"\n\"origin\" \"{}\"\n\"angle\" \"90\"\n}}\n",
        at(mx, my - 900.0)
    );
    places += &post("sentinel", mx, my, 270.0);
    places += &post("cutthroat", mx + 224.0, my, 270.0);
    places += &post("cutthroat", mx - 224.0, my, 270.0);
    places += &post("venomer", mx, my + 224.0, 270.0);
    places += &post("venomer", mx, my - 224.0, 270.0);
    let zone = Zone {
        key: "hills".into(),
        outline: vec![[0, 0], [12288, 0], [12288, 12288], [0, 12288]],
        air: Vec::new(),
    };
    Source {
        side: SIDE,
        spacing: SPACING,
        tiles,
        solids: wall,
        zones: vec![zone],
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_land_a_bot_of_the_soldier_s_kit_pulls_a_camp_and_fights_it_over_real_udp() {
    use gm_net::transport::{Identity, client_config, server_config};
    let dir = scratch("land-camp");
    hills(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    assert_eq!(world.creature_posts.len(), 5);
    let land = std::sync::Arc::new(gm_bot::Land::new(world.land().unwrap().clone()));
    let secs = 40;
    let identity = Identity::generate(&["localhost"]).unwrap();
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
        ..gm_server::ZoneConfig::default()
    };
    let server = tokio::spawn(gm_server::run(
        cfg,
        std::sync::Arc::new(world),
        endpoint,
        std::future::pending(),
    ));
    let mut client = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    client.set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let bot = gm_bot::BotConfig {
        name: "soldier".into(),
        seed: 7100,
        behaviour: gm_bot::Behaviour::Duelist,
        rate: gm_core::tick::TickRate::COMBAT,
        run_ticks: 64 * secs,
        build: Some("blade".into()),
        team: 0,
        counter_pick: false,
        travel_to: None,
        travel_after_ticks: 0,
        stall_tile: None,
        aim: Default::default(),
        report_after_ticks: 0,
        say: None,
        social: Default::default(),
    };
    let r = gm_bot::run_bot(
        &client,
        addr,
        bot,
        gm_bot::World::Land(land),
        std::future::pending(),
    )
    .await
    .unwrap();
    let zone = server.await.unwrap().unwrap();
    println!(
        "bot: {} creatures announced, travelled {:.0} u, kills {}, deaths {}, health at the end \
         {}, resets {}, corrections {} (unexplained {})",
        r.creatures_announced,
        r.travelled,
        r.own_kills,
        r.own_deaths,
        r.final_health,
        r.resets,
        r.client.corrections,
        r.client.corrections_unexplained
    );
    println!(
        "zone: encounters engaged {}, reset {}, cleared {}; hits melee {}, projectile {}; kills \
         {}; minds {} at {:.0} us a tick; tick mean {:.0} us, p50 {:.0}, p99 {:.0}; tiles held \
         {} ({} bytes), built {}, unheld {}, longest renewal {:.1} ms",
        zone.encounters_engaged,
        zone.encounters_reset,
        zone.encounters_cleared,
        zone.hits_melee,
        zone.hits_projectile,
        zone.kills,
        zone.minds,
        zone.minds_us_mean,
        zone.tick_mean_us,
        zone.tick_p50_us,
        zone.tick_p99_us,
        zone.tiles_held,
        zone.tiles_bytes,
        zone.tiles_built,
        zone.tiles_unheld,
        zone.tiles_renew_max_ms
    );
    // The zone ran the camp's five minds on the land's tiles, and the bot saw the five.
    assert_eq!(zone.minds, 5);
    assert_eq!(r.creatures_announced, 5);
    assert!(zone.tiles_held >= 1 && zone.tiles_built >= zone.tiles_held);
    // The bot walked up to the camp and the camp fought it: blows both ways, and somebody fell.
    assert!(r.travelled > 400.0, "{}", r.travelled);
    assert!(zone.encounters_engaged >= 1);
    assert!(zone.hits_melee + zone.hits_projectile >= 10, "{zone:?}");
    assert!(r.own_kills + r.own_deaths >= 1, "{r:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
