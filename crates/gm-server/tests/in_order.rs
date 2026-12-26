//! The dungeon is walked in order (START.md 5, "In order"): the fault the owner found while
//! playing on 2026-12-24, over the real protocol, on a hub and a dungeon this test starts.
//! Somebody else had emptied two rooms; he ran through them from the Gate to the Warden, beat
//! him, and had the Warden's pass and his Essence while his journey still stood at the Hall.
//! Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it it is skipped.

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gm_bot::{Behaviour, BotConfig, HubFlowConfig, HubFlowReport, Newborn, run_newcomer_flow};
use gm_core::build::ContentPack;
use gm_core::tick::TickRate;
use gm_hub::{Db, HubConfig, HubKey, IngestMode};
use gm_net::control::TrialFailure;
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

/// A wiped database, a hub on it and the dungeon as the play stack runs it, but for what
/// `change` does to its map, and that every creature falls in a few blows (this is no test
/// of the fights). `squads`: it lends its three companions. `None` without
/// `GM_TEST_DATABASE_URL`.
async fn stand_up(squads: bool, change: impl Fn(&mut ZoneWorld)) -> Option<Stand> {
    stand_against(20, squads, change).await
}

/// The same, with creatures of a `weak`th part of their health.
async fn stand_against(weak: u16, squads: bool, change: impl Fn(&mut ZoneWorld)) -> Option<Stand> {
    let url = bots::database_url()?;
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let mut content: ContentPack =
        gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    for c in &mut content.creatures {
        c.health = (c.health / weak).max(5);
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
    change(&mut world);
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
            squads,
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
            land: None,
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

impl Stand {
    /// `name` with `trials` behind him: the state the owner was in, or a newcomer's.
    async fn made(&self, name: &str, trials: &[&str]) -> i64 {
        let character = self.play(name, Behaviour::Hold, 0).await.character;
        for trial in trials {
            let zone = "test".to_string();
            let passed = self.db.trial_pass(character, trial, &zone, 20);
            passed.await.unwrap();
        }
        character
    }
}

/// Every room before the Warden's has nobody on its posts: somebody else won them a moment
/// ago. Their chests stand ready (nobody guards them) and whoever comes opens them and the
/// doors behind them.
fn three_rooms_emptied(world: &mut ZoneWorld) {
    let gone = ["gate", "hall", "antechamber"];
    let posts = &mut world.creature_posts;
    posts.retain(|p| !gone.contains(&p.encounter.as_str()));
}

/// The owner's run of 2026-12-24, in a dungeon with doors (START.md 5, "Doors"): the Gate is
/// his, the rooms before the Warden were won by somebody else, and he goes straight for the
/// Warden. The doors do not hold him (they are everybody's, and a chest nobody guards is
/// ready): he reaches the Warden and fells him. Nothing of it may be ahead of his journey: no
/// Warden's pass, no Essence, and no share of what the Warden drops; and he was told so as
/// that fight began. (On main 7222bbe he had the pass, the Essence, two role trials and two
/// silver 24 s after entering.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_is_behind_reaches_the_warden_through_open_doors_and_has_nothing_of_him() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(true, three_rooms_emptied).await else {
        return;
    };
    let hasty = stand.made("Hasty", &["arrival", "yard", "gate"]).await;
    let ran = stand.play("Hasty", Behaviour::Dash, 120).await;
    let b = &ran.reports[0];
    println!(
        "{:.1} s, held at {:?}, cleared {:?}, results {:?}, trials {:?}, heard {:?}",
        b.secs, b.held_at, b.cleared, b.results, ran.trials, b.heard
    );
    assert!(b.held_at.is_empty(), "no line of his own holds him");
    assert!(b.cleared.iter().any(|(name, _)| name == "warden"));
    let essence = stand.essence(hasty).await;
    assert_eq!(
        (ran.trials, essence),
        (["arrival", "gate", "yard"].map(String::from).to_vec(), None),
        "something of the Warden's is his ahead of his journey"
    );
    assert_eq!(
        ran.coin, 0,
        "a fight that does not count for him pays him nothing"
    );
    let said = gm_words::fixture::not_yours("hall");
    let told = |(from, text): &(u32, String)| *from == 0 && *text == said;
    assert!(b.heard.iter().any(told), "{:?}", b.heard);
    let warden = b.results.iter().find(|r| r.key == "warden");
    let warden = warden.expect("a verdict on the Warden");
    assert!(!warden.passed, "{warden:?}");
    assert_eq!(warden.failure, Some(TrialFailure::OutOfTurn { first: 3 }));
}

/// The backstop: he came in with the whole way behind him, and the hub's books lost the Hall
/// and the Antechamber under him. He fells the Warden, the hub writes nothing of it, and he is told what comes
/// first, and that he has not passed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_before_its_turn_is_refused_and_said_so() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(true, three_rooms_emptied).await else {
        return;
    };
    let whole = ["arrival", "yard", "gate", "hall", "antechamber"];
    let hasty = stand.made("Hasty", &whole).await;
    let lost = async {
        // (Once the zone has read his journey: a second after the hub says he plays there.)
        while stand.db.zone_of(hasty).await.unwrap().is_none() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        let gone = "delete from trials where character_id = $1 and trial = any($2)";
        let two = ["hall", "antechamber"].map(String::from);
        let done = sqlx::query(gone).bind(hasty).bind(two);
        done.execute(stand.db.pool()).await.unwrap();
    };
    let (ran, ()) = tokio::join!(stand.play("Hasty", Behaviour::Dash, 120), lost);
    let b = &ran.reports[0];
    println!(
        "{:.1} s, cleared {:?}, results {:?}, heard {:?}",
        b.secs, b.cleared, b.results, b.heard
    );
    assert!(b.cleared.iter().any(|(name, _)| name == "warden"));
    let essence = stand.essence(hasty).await;
    assert_eq!(
        (ran.trials, essence),
        (["arrival", "gate", "yard"].map(String::from).to_vec(), None)
    );
    // One fight, no more: nothing stands up in a raid.
    let fights = b.cleared.iter().filter(|(name, _)| name == "warden");
    assert_eq!(fights.count(), 1, "{:?}", b.cleared);
    // The Warden's two silver are in his chest (worked out at the kill, when the zone still
    // read the whole way on his books), and his when he opens it; the pass that was not
    // written paid nothing.
    assert_eq!(ran.coin, 2);
    let warden = b.results.iter().find(|r| r.key == "warden");
    let warden = warden.expect("a verdict on the Warden");
    assert!(!warden.passed && !warden.first, "{warden:?}");
    let hall = 3;
    assert_eq!(
        warden.failure,
        Some(TrialFailure::OutOfTurn { first: hall }),
        "the pack's fourth stage comes first"
    );
    let said = gm_words::order::out_of_turn("hall");
    assert!(
        b.heard
            .iter()
            .any(|(from, text)| *from == 0 && *text == said)
    );
}

/// What a new player met on 2026-12-25 (B-18): he runs from the Warden to the altar's mouth
/// and waits. A door shuts it now (START.md 5, "Doors": its key is in the Warden's chest,
/// which he guards). The Warden comes after him as far as his own chamber goes and turns
/// there, his squad stays with him, and nobody of them all is ever seen beyond that door.
/// Then he walks back to the stairs he came in by, through the doors he opened on his way,
/// and the door there is one (B-20): it answers him, though no other zone is up to let him
/// in.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_runs_to_a_shut_door_has_his_whole_fight_on_his_side_of_it() {
    let _database = DATABASE.lock().await;
    // (The rooms before the Warden's are empty: this is about his, and the way back is long.)
    let only_the_warden = |world: &mut ZoneWorld| {
        let others = |e: &str| ["gate", "hall", "antechamber"].contains(&e);
        world.creature_posts.retain(|p| !others(&p.encounter));
    };
    let Some(stand) = stand_against(1, true, only_the_warden).await else {
        return;
    };
    let whole = ["arrival", "yard", "gate", "hall", "antechamber"];
    stand.made("Runner", &whole).await;
    // (Three chests and three doors on his way in, which nobody guards: a hundred seconds
    // more than the same walk took through open rooms.)
    let ran = stand.play("Runner", Behaviour::Lure, 300).await;
    let b = &ran.reports[0];
    let saw = b
        .lure
        .expect("the map gives it a fight, a line and a way out");
    println!(
        "{:.1} s, held at {:?}, {saw:?}, deaths {}, health {}, resets {}, heard {:?}",
        b.secs, b.held_at, b.own_deaths, b.final_health, b.resets, b.heard
    );
    assert!(
        b.held_at.is_empty(),
        "the door is everybody's wall, not his alone"
    );
    // (Fifteen seconds, unless what the Warden throws after him has him down before.)
    assert!(saw.stood > 5.0, "{} s at the line", saw.stood);
    assert!(saw.over <= 1.5, "{} units over the line", saw.over);
    // (A shove or a lunge may put him a step out of it.)
    assert!(saw.out <= 64.0, "he left his chamber by {} units", saw.out);
    assert!(saw.came > 100.0, "he came after him: {}", saw.came);
    assert!(saw.at_the_door);
    let town = gm_content::words::place("town");
    let args = [("place", town.as_str().into())];
    let closed = gm_words::say(gm_words::W::SaidTravelClosedText, &args);
    let answer = b
        .heard
        .iter()
        .any(|(from, text)| *from == 0 && *text == closed);
    assert!(answer, "the door answers: {:?}", b.heard);
}

/// A raid is fought once (START.md 5, "Doors"): the Gate falls to one who has the whole
/// journey behind him and stays in the dungeon; a newcomer comes in after him, is told that a
/// raid is under way and what was won, finds nobody at the Gate, and passes nothing: nothing
/// stands up while a raider is inside. (On main the Gate came back for him within twenty
/// seconds.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_newcomer_in_a_raid_under_way_is_told_so_and_nothing_stands_up_for_him() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(false, |_| {}).await else {
        return;
    };
    let whole = ["arrival", "yard", "gate", "hall", "antechamber", "warden"];
    stand.made("Before", &whole).await;
    stand.made("After", &["arrival", "yard"]).await;
    let before = stand.play("Before", Behaviour::First, 75).await;
    // (His session ends with his fight. He comes back into the raid that is kept for him, and
    // stays for as long as the second looks: in an empty dungeon the second would find a new
    // one, `tests/raid.rs`.)
    let stays = stand.play("Before", Behaviour::Hold, 35);
    let second = async {
        tokio::time::sleep(Duration::from_secs(5)).await;
        stand.play("After", Behaviour::First, 25).await
    };
    let (_, after) = tokio::join!(stays, second);
    let cleared = &before.reports[0].cleared;
    assert!(
        cleared.iter().any(|(name, _)| name == "gate"),
        "{cleared:?}"
    );
    let b = &after.reports[0];
    println!(
        "{:.1} s, returning {:?}, cleared {:?}, trials {:?}, heard {:?}",
        b.secs, b.returning, b.cleared, after.trials, b.heard
    );
    assert!(
        b.returning.is_empty(),
        "nothing is on its way back: {:?}",
        b.returning
    );
    let said = gm_words::fixture::under_way(&["gate"]);
    let told = |(from, text): &(u32, String)| *from == 0 && *text == said;
    assert!(b.heard.iter().any(told), "{:?}", b.heard);
    assert!(
        !after.trials.iter().any(|t| t == "gate"),
        "{:?}",
        after.trials
    );
}
