//! The dungeon is walked in order (START.md 5, "In order"): the fault the owner found while
//! playing on 2026-12-24, over the real protocol, on a hub and a dungeon this test starts.
//! Somebody else had emptied two rooms; he ran through them from the Gate to the Warden, beat
//! him, and had the Warden's pass and his Essence while his journey still stood at the Hall.
//! Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it it is skipped.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gm_bot::{Behaviour, BotConfig, HubFlowConfig, HubFlowReport, Newborn, run_newcomer_flow};
use gm_core::build::ContentPack;
use gm_core::tick::TickRate;
use gm_hub::{Db, HubConfig, HubKey, IngestMode};
use gm_net::transport::{Identity, hub_server_config, server_config};
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneWorld};

const MAPS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "in-order-zone-secret";
const PASSWORD: &str = "correct horse battery";

/// The tests that wipe the database run one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Stand {
    db: Db,
    hub_addr: std::net::SocketAddr,
    hub_cert: Vec<u8>,
}

/// A wiped database, a hub on it and the dungeon as the play stack runs it, but for two
/// things: the encounters of `emptied` have nobody on their posts (somebody cleared them a
/// moment ago), and every creature falls in a few blows (this is no test of the fights).
/// `None` without `GM_TEST_DATABASE_URL`.
async fn stand_up(emptied: &[&str]) -> Option<Stand> {
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return None;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let mut content: ContentPack =
        gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    for c in &mut content.creatures {
        c.health = (c.health / 20).max(5);
        c.might *= 0.2;
    }
    let looks = || gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");

    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let hub_cert = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let hub_addr = endpoint.local_addr().unwrap();
    tokio::spawn(gm_hub::run(
        HubConfig {
            zone_secret: SECRET.into(),
            content: content.clone(),
            key: HubKey::generate(),
            session_secs: 3600,
            auth_per_minute: 1000.0,
            accounts_per_day: 1000,
            econ_per_second: 1000.0,
            party_sweep: Duration::from_millis(300),
            party_away: Duration::from_secs(2),
            items: gm_content::items::load_items(Path::new(CONTENT)).expect("items"),
            looks: looks(),
            max_coin_grant: 500,
            models_dir: std::env::temp_dir()
                .join(format!("gm-in-order-models-{}", std::process::id())),
            ingest: IngestMode::InProcess(gm_ingest::in_process),
            ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
            start_zone: None,
            blurbs: Vec::new(),
        },
        db.clone(),
        endpoint,
        std::future::pending(),
    ));

    let zone_identity = Identity::generate(&["localhost"]).unwrap();
    let mut world =
        ZoneWorld::load(&Path::new(MAPS_DIR).join("dungeon.bsp")).expect("dungeon.bsp is built");
    world
        .creature_posts
        .retain(|p| !emptied.contains(&p.encounter.as_str()));
    let world = Arc::new(world);
    let endpoint = quinn::Endpoint::server(
        server_config(&zone_identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let link = HubLink::connect(HubLinkConfig {
        addr: hub_addr,
        cert_der: hub_cert.clone(),
        zone: "dungeon".into(),
        secret: SECRET.into(),
        map: world.name.clone(),
        map_hash: world.hash,
        public_addr: endpoint.local_addr().unwrap(),
        zone_cert_der: zone_identity.cert_der().to_vec(),
        web: None,
        min_trust: 0,
        requires: Vec::new(),
        max_players: 64,
    })
    .await
    .expect("the zone registers");
    tokio::spawn(gm_server::run(
        ZoneConfig {
            max_ticks: Some(64 * 240),
            content,
            looks: looks(),
            hub: Some(link),
            wild: true,
            arrive_at_entry: true,
            squads: true,
            recruits: vec!["ironclad".into(), "mender".into(), "frostweaver".into()],
            ..ZoneConfig::default()
        },
        world,
        endpoint,
        std::future::pending(),
    ));
    Some(Stand {
        db,
        hub_addr,
        hub_cert,
    })
}

impl Stand {
    /// `name`, a Soldier with his starter sword in hand, made if he is not there, in the
    /// dungeon for `secs` seconds (0: made, and no more).
    async fn play(&self, name: &str, behaviour: Behaviour, secs: u64) -> HubFlowReport {
        let flow = HubFlowConfig {
            hub: self.hub_addr,
            hub_cert_der: self.hub_cert.clone(),
            email: format!("{}@example.test", name.to_lowercase()),
            password: PASSWORD.into(),
            register: true,
            character: name.into(),
            preset: String::new(),
            zone: "dungeon".into(),
            travel_after: None,
            travel_to: None,
            maps_dir: MAPS_DIR.into(),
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
        };
        let soldier = Newborn {
            body: "soldier".into(),
            mode: None,
        };
        run_newcomer_flow(flow, soldier).await.expect("it plays")
    }

    async fn essence(&self, character: i64) -> Option<String> {
        sqlx::query_scalar("select essence_form from characters where id = $1")
            .bind(character)
            .fetch_one(self.db.pool())
            .await
            .unwrap()
    }
}

/// The owner's run: the Gate is won, the two rooms after it are empty, and he goes straight
/// for the Warden. Nothing of it may be ahead of his journey: no Warden's pass, no Essence.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nobody_reaches_the_warden_through_rooms_somebody_else_emptied() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(&["hall", "antechamber"]).await else {
        return;
    };
    let made = stand.play("Hasty", Behaviour::Hold, 0).await;
    for trial in ["arrival", "yard", "gate"] {
        stand
            .db
            .trial_pass(made.character, trial, &"test".to_string(), 20)
            .await
            .unwrap();
    }
    let ran = stand.play("Hasty", Behaviour::Dash, 45).await;
    let b = &ran.reports[0];
    println!(
        "{:.1} s, cleared {:?}, results {:?}, unlocked {:?}, trials {:?}",
        b.secs, b.cleared, b.results, b.unlocked, ran.trials
    );
    let essence = stand.essence(made.character).await;
    assert_eq!(
        (ran.trials, essence),
        (["arrival", "gate", "yard"].map(String::from).to_vec(), None),
        "something of the Warden's is his ahead of his journey"
    );
}
