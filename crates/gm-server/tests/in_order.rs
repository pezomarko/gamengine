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

/// The Hall and the Antechamber have nobody on their posts: somebody else cleared them a
/// moment ago.
fn two_rooms_emptied(world: &mut ZoneWorld) {
    let gone = ["hall", "antechamber"];
    let posts = &mut world.creature_posts;
    posts.retain(|p| !gone.contains(&p.encounter.as_str()));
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

/// The owner's run: the Gate is won, the two rooms after it are empty, and he goes straight
/// for the Warden. Nothing of it may be ahead of his journey: no Warden's pass, no Essence.
/// (On main 7222bbe he had both 24 s after entering, two role trials and two silver.) He is
/// stopped at the door of the room after his own stage's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nobody_reaches_the_warden_through_rooms_somebody_else_emptied() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(true, two_rooms_emptied).await else {
        return;
    };
    let hasty = stand.made("Hasty", &["arrival", "yard", "gate"]).await;
    let ran = stand.play("Hasty", Behaviour::Dash, 60).await;
    let b = &ran.reports[0];
    println!(
        "{:.1} s, held at {:?}, cleared {:?}, results {:?}, trials {:?}",
        b.secs, b.held_at, b.cleared, b.results, ran.trials
    );
    let essence = stand.essence(hasty).await;
    assert_eq!(
        (ran.trials, essence),
        (["arrival", "gate", "yard"].map(String::from).to_vec(), None),
        "something of the Warden's is his ahead of his journey"
    );
    assert_eq!(b.held_at, ["antechamber"]);
    assert!(!b.cleared.iter().any(|(name, _)| name == "warden"));
    assert_eq!(ran.coin, 0);
}

/// The backstop: he came in with the whole way behind him, and the hub's books lost the Hall
/// and the Antechamber under him (nobody honest gets there: the zone holds him before the
/// room). He fells the Warden, the hub writes nothing of it, and he is told what comes
/// first, and that he has not passed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_before_its_turn_is_refused_and_said_so() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(true, two_rooms_emptied).await else {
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
    let (ran, ()) = tokio::join!(stand.play("Hasty", Behaviour::Dash, 90), lost);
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
    // The zone has read the books again: his stage is the Hall, and he is out of the
    // Warden's room for good (one fight, no more).
    let fights = b.cleared.iter().filter(|(name, _)| name == "warden");
    assert_eq!(fights.count(), 1, "{:?}", b.cleared);
    // The Warden drops his own two silver; the pass that was not written paid nothing.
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

/// What a new player met on 2026-12-25 (B-18): he runs from the Warden to the altar's mouth,
/// which is shut to him, and waits. The Warden comes after him as far as his own chamber
/// goes and turns there, his squad stays with him, and nobody of them all is ever seen in
/// the room he may not enter. Then he walks back to the stairs he came in by, and the door
/// there is one (B-20): it answers him, though no other zone is up to let him in.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_runs_to_a_shut_line_has_his_whole_fight_on_his_side_of_it() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_against(1, true, |_| {}).await else {
        return;
    };
    let whole = ["arrival", "yard", "gate", "hall", "antechamber"];
    stand.made("Runner", &whole).await;
    let ran = stand.play("Runner", Behaviour::Lure, 120).await;
    let b = &ran.reports[0];
    let saw = b
        .lure
        .expect("the map gives it a fight, a line and a way out");
    println!(
        "{:.1} s, held at {:?}, {saw:?}, deaths {}, health {}, resets {}, heard {:?}",
        b.secs, b.held_at, b.own_deaths, b.final_health, b.resets, b.heard
    );
    assert_eq!(b.held_at, ["altar_room"]);
    assert!(saw.stood > 14.0);
    assert!(saw.over <= 1.5, "{} units over the line", saw.over);
    assert!(saw.out <= 1.5, "he left his chamber by {} units", saw.out);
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

/// B-29: whoever has beaten the Warden comes back to the dungeon, whether he died or left, and
/// finds him standing. He walks past him to the altar behind him and binds there, while
/// somebody who still needs the Warden fights him: the Warden has no eyes for him, his squad
/// keeps out of it, and that others fight is no reason to refuse him the rite. (Until
/// 2026-12-25 his squad fell upon the Warden, the altar refused him for it, and the Warden
/// killed him before it.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_has_beaten_the_warden_binds_while_another_fights_him() {
    let _database = DATABASE.lock().await;
    let others = ["gate", "hall", "antechamber"];
    let only_the_warden = |world: &mut ZoneWorld| {
        let posts = &mut world.creature_posts;
        posts.retain(|p| !others.contains(&p.encounter.as_str()));
    };
    let Some(stand) = stand_against(1, true, only_the_warden).await else {
        return;
    };
    let whole = ["arrival", "yard", "gate", "hall", "antechamber", "warden"];
    let winner = stand.made("Winner", &whole).await;
    stand.made("Needy", &whole[..5]).await;
    // (She is in her fight before he comes by.)
    let late = async {
        tokio::time::sleep(Duration::from_secs(20)).await;
        stand.play("Winner", Behaviour::Journey, 70).await
    };
    let (needy, won) = tokio::join!(stand.play("Needy", Behaviour::Dash, 100), late);
    let (n, b) = (&needy.reports[0], &won.reports[0]);
    let j = b.journey.as_ref().expect("a newcomer's report");
    println!(
        "she: {:.1} s, cleared {:?}, resets {}, deaths {}; he: {:.1} s, rite {:?}, deaths {}, health {}, squad {}, cleared {:?}, heard {:?}",
        n.secs,
        n.cleared,
        n.resets,
        n.own_deaths,
        b.secs,
        j.rite,
        b.own_deaths,
        b.final_health,
        b.squad_max,
        b.cleared,
        b.heard
    );
    assert!(won.trials.contains(&"rite".to_string()), "{:?}", won.trials);
    assert!(stand.essence(winner).await.is_some());
    assert_eq!((b.own_deaths, b.squad_max), (0, 3));
    // Nothing of her fight was his: he was told of none, and no verdict.
    assert!(
        b.results.iter().all(|r| r.key != "warden"),
        "{:?}",
        b.results
    );
}

/// A room somebody else has cleared stands again for one who needs it, and he is told: the
/// Gate falls to one who has the whole journey behind him; a newcomer comes in after him,
/// finds nobody there, and passes the Gate all the same. (Alone, both: what falls falls to
/// him.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_newcomer_does_not_wait_for_a_room_somebody_else_cleared() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up(false, |_| {}).await else {
        return;
    };
    let whole = ["arrival", "yard", "gate", "hall", "antechamber", "warden"];
    stand.made("Before", &whole).await;
    let before = stand.play("Before", Behaviour::First, 60).await;
    let cleared = &before.reports[0].cleared;
    assert!(
        cleared.iter().any(|(name, _)| name == "gate"),
        "{cleared:?}"
    );
    stand.made("After", &["arrival", "yard"]).await;
    let after = stand.play("After", Behaviour::First, 60).await;
    let b = &after.reports[0];
    println!(
        "{:.1} s, returning {:?}, cleared {:?}, trials {:?}",
        b.secs, b.returning, b.cleared, after.trials
    );
    let first = b.returning.first().cloned().flatten();
    let first = first.expect("he is told that they come back");
    assert_eq!((first.stage.as_str(), first.who.as_str()), ("gate", ""));
    // (Up to twenty seconds, when the first one has only just cleared it.)
    assert!((1..=20_000).contains(&first.in_ms), "{first:?}");
    assert!(!first.bare, "the Gate drops nothing anyway");
    assert!(
        after.trials.iter().any(|t| t == "gate"),
        "{:?}",
        after.trials
    );
}
