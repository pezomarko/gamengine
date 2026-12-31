//! The journey over the real protocol (START.md 5): a hub, the town zone and a client
//! driven by hand. A joiner is told where its character stands, and again when the hub's
//! reading moves it; the content it is sent carries the stages; what is on the wire and
//! not built yet is answered in words; and the rite at the town's altar (START.md 3.2):
//! the card, the bind and what follows it, in order, and a bind whose answer is late.
//! Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it the database
//! tests are skipped.
//!
//! The tests that stand at a place of the Town (its first spawn, its Yard, its altar) have a
//! form on a land beside the Town's (docs/WORLD.md 16, "The journey on land"): the same body,
//! the zone `town` on the tests' own court (`gm_bot::court`), a land with the valley's keys,
//! served as the land's journey stack serves the first build. Their names begin
//! `on_the_land_`.

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gm_core::build::{ContentPack, Worn};
use gm_core::tick::TickRate;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, EconOp, HubRequest, HubResponse, Journey, ZoneTicket,
};
use gm_hub::{Db, HubClient, HubConfig, HubKey, IngestMode};
use gm_net::PROTOCOL_VERSION;
use gm_net::control::{self, ARRIVAL, FromClient, FromZone, PracticeAsk};
use gm_net::transport::{Identity, SERVER_NAME, client_config, hub_server_config, server_config};
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneWorld};
use quinn::rustls::pki_types::CertificateDer;

const TOWN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/town.bsp"
);
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "journey-zone-secret";

/// What the zone `town` runs on: today's Town, a map; or a land, the tests' own court
/// (`gm_bot::court`: the valley's keys in a few hundred units).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    Town,
    Land,
}

/// The court as a zone's world and as a bot's, read from a directory called `town`: a land's
/// map name is its directory's, and the Town's trials are read against it (docs/WORLD.md 16).
fn court() -> (ZoneWorld, Arc<gm_bot::Land>) {
    static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("gm-journey-court-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("town");
    let land = gm_bot::court::write(&dir).expect("the court");
    let (world, _) = ZoneWorld::load_land(&dir).expect("the court is a land");
    let _ = std::fs::remove_dir_all(&root);
    (world, Arc::new(gm_bot::Land::new(land)))
}

/// How far `at` is from where the journey begins: from the nearest of the zone's `first`
/// spawns (the Town has the one that was made it; a land spreads its newcomers over its own).
fn off_the_first(world: &ZoneWorld, at: glam::Vec3) -> f32 {
    let off = |s: &gm_core::sim::Spawn| s.origin.truncate().distance(at.truncate());
    world.first_spawns.iter().map(off).fold(f32::MAX, f32::min)
}

/// The zone's side of one client, read by hand: the control stream after the handshake.
struct Wire {
    _endpoint: quinn::Endpoint,
    _conn: quinn::Connection,
    send: quinn::SendStream,
    recv: control::Reader,
    pack: ContentPack,
    worn: Worn,
}

impl Wire {
    async fn join(ticket: &ZoneTicket, name: &str) -> Wire {
        let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
        endpoint.set_default_client_config(
            client_config(&[CertificateDer::from(ticket.cert_der.clone())]).unwrap(),
        );
        let conn = endpoint
            .connect(ticket.addr, SERVER_NAME)
            .unwrap()
            .await
            .expect("the zone answers");
        let (mut send, recv) = conn.open_bi().await.unwrap();
        let mut recv = control::Reader::new(recv);
        let hello = FromClient::Hello {
            version: PROTOCOL_VERSION as u16,
            name: name.to_string(),
            token: bitcode::encode(&ticket.token),
            build: None,
            team: 0,
        };
        control::send(&mut send, &hello).await.unwrap();
        match recv.recv().await.unwrap() {
            Some(FromZone::Welcome { .. }) => {}
            other => panic!("{name}: no welcome: {other:?}"),
        }
        let (pack, worn) = match recv.recv().await.unwrap() {
            Some(FromZone::Content { pack, worn, .. }) => (pack, worn),
            other => panic!("{name}: no content: {other:?}"),
        };
        Wire {
            _endpoint: endpoint,
            _conn: conn,
            send,
            recv,
            pack,
            worn,
        }
    }

    /// The next message `pick` takes, within five seconds; what it leaves is passed over.
    async fn next<T>(&mut self, what: &str, pick: impl Fn(FromZone) -> Option<T>) -> T {
        let wait = async {
            loop {
                match self.recv.recv().await {
                    Ok(Some(msg)) => {
                        if let Some(got) = pick(msg) {
                            return got;
                        }
                    }
                    other => panic!("the zone hung up while {what} was awaited: {other:?}"),
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(5), wait)
            .await
            .unwrap_or_else(|_| panic!("waited five seconds for {what}"))
    }

    async fn say(&mut self, msg: FromClient) {
        control::send(&mut self.send, &msg).await.unwrap();
    }
}

/// The tests that wipe the database run one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A wiped database, a hub on it and the town as the play stack runs it, registered as
/// the zone `town`.
struct Stand {
    db: Db,
    hub_addr: std::net::SocketAddr,
    hub_cert: Vec<u8>,
    content: ContentPack,
    /// The town as the zone runs it: one of the Town's spawns was made the journey's first,
    /// and no one else's; a land has its own.
    world: Arc<ZoneWorld>,
    /// On a land, what a bot stands on in the zone: the land by its map name.
    land: Option<(String, Arc<gm_bot::Land>)>,
}

/// `None` without `GM_TEST_DATABASE_URL`. The zone `town` runs on `ground` (the Town's map,
/// or the court) and waits `patience` (`gm_server::HUB_PATIENCE` as the play stack runs it)
/// for the hub's answer to a change of build or a bind before it tells its player that the
/// answer is late.
async fn stand_up_on(ground: Ground, patience: Duration) -> Option<Stand> {
    let url = bots::database_url()?;
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let looks = || gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");

    // The hub.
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
            items,
            looks: looks(),
            max_coin_grant: 500,
            models_dir: std::env::temp_dir()
                .join(format!("gm-journey-models-{}", std::process::id())),
            ingest: IngestMode::InProcess(gm_ingest::in_process),
            ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
            start_zone: None,
            blurbs: Vec::new(),
        },
        db.clone(),
        endpoint,
        std::future::pending(),
    ));

    // The town, as the play stack runs it: wild, the map's own creatures on their posts.
    let zone_identity = Identity::generate(&["localhost"]).unwrap();
    // One of its spawns is made the journey's first (START.md 4) and no one else's.
    let (world, land) = match ground {
        Ground::Town => {
            let mut world = ZoneWorld::load(Path::new(TOWN)).expect("town.bsp is built");
            let first = world.spawns.remove(0);
            world.first_spawns = vec![first];
            (world, None)
        }
        // (The court's first spawns are its Gateway's, as the valley's.)
        Ground::Land => {
            let (world, land) = court();
            let land = (world.name.clone(), land);
            (world, Some(land))
        }
    };
    let world = Arc::new(world);
    let zone_endpoint = quinn::Endpoint::server(
        server_config(&zone_identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let link = HubLink::connect(HubLinkConfig {
        addr: hub_addr,
        cert_der: hub_cert.clone(),
        zone: "town".into(),
        secret: SECRET.into(),
        map: world.name.clone(),
        map_hash: world.hash,
        public_addr: zone_endpoint.local_addr().unwrap(),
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
            max_ticks: Some(64 * 120),
            content: content.clone(),
            looks: looks(),
            hub: Some(link),
            gm_names: Vec::new(),
            keeper_looks: Vec::new(),
            tuning_file: None,
            wild: true,
            build_patience: patience,
            ..ZoneConfig::default()
        },
        world.clone(),
        zone_endpoint,
        std::future::pending(),
    ));

    Some(Stand {
        db,
        hub_addr,
        hub_cert,
        content,
        world,
        land,
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_joiner_is_told_its_journey() {
    a_joiner_s_journey(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_joiner_is_told_its_journey() {
    a_joiner_s_journey(Ground::Land).await;
}

async fn a_joiner_s_journey(ground: Ground) {
    let _database = DATABASE.lock().await;
    let Some(Stand {
        db,
        hub_addr,
        hub_cert,
        content,
        world,
        ..
    }) = stand_up_on(ground, gm_server::HUB_PATIENCE).await
    else {
        return;
    };
    // A new character, made as the creation screen will make it: the body's suggestion.
    let client = HubClient::connect_with_cert(hub_addr, hub_cert)
        .await
        .unwrap();
    let HubResponse::Session { session, .. } = client
        .request(&HubRequest::Register {
            email: "vesna@example.test".into(),
            password: "correct horse battery".into(),
        })
        .await
        .unwrap()
    else {
        panic!("register")
    };
    let elder = content.bodies.iter().find(|b| b.key == "elder").unwrap();
    let choice = BodyChoice {
        body: "elder".into(),
        mode: elder.mode,
        attributes: elder.suggested,
        aspects: elder.element.map_or(
            gm_core::matrix::Aspects::NONE,
            gm_core::matrix::Aspects::one,
        ),
        actives: Vec::new(),
    };
    let HubResponse::Character(c) = client
        .request(&HubRequest::CreateCharacter {
            session,
            name: "Vesna".into(),
            build: BuildChoice::Body(choice.clone()),
        })
        .await
        .unwrap()
    else {
        panic!("create")
    };
    let HubResponse::Ticket(ticket) = client
        .request(&HubRequest::Enter {
            session,
            character: c.id,
            zone: "town".into(),
        })
        .await
        .unwrap()
    else {
        panic!("enter")
    };

    let mut wire = Wire::join(&ticket, "Vesna").await;
    // The content a client is sent carries the journey, in its order.
    let stages: Vec<&str> = wire.pack.stages.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(
        stages,
        [
            "arrival",
            "yard",
            "gate",
            "hall",
            "antechamber",
            "warden",
            "rite"
        ]
    );
    // A new character has earned nothing of the ladder (SKILLS.md 5).
    assert_ne!(wire.worn.locked, 0);
    // Where it stands, after the content: at the Arrival, unbound.
    let journey = wire
        .next("the journey", |m| match m {
            FromZone::Journey(j) => Some(j),
            _ => None,
        })
        .await;
    assert_eq!(journey, Journey::default());
    assert_eq!(
        wire.pack.current_stage(&journey.passed).unwrap().1.key,
        "arrival"
    );

    // What is on the wire and not built yet is answered, in words.
    wire.say(FromClient::Practice(PracticeAsk::Begin)).await;
    let practice = wire
        .next("the practice ground's answer", |m| match m {
            FromZone::Practice(r) => Some(r),
            _ => None,
        })
        .await;
    // (The practice ground is built, START.md 3.3, and the journey's first spawn is in
    // it: the practice begins, nothing lent and no rack near, and ends when asked;
    // `tests/practice.rs` has the rest.)
    assert_eq!(practice, Ok(Some(Default::default())));
    wire.say(FromClient::Practice(PracticeAsk::End)).await;
    let ended = wire
        .next("the practice's end", |m| match m {
            FromZone::Practice(r) => Some(r),
            _ => None,
        })
        .await;
    assert_eq!(ended, Ok(None));
    // The hub's books move (its first blow and the sparring master, as a zone would have
    // reported them), and the next reading the zone is told carries it to the client.
    for trial in [ARRIVAL, "yard"] {
        db.trial_pass(c.id, trial, &"town".to_string(), 12)
            .await
            .unwrap();
    }
    let set_bar = HubRequest::Econ {
        session,
        character: c.id,
        op: EconOp::SetBar {
            cells: vec![None; gm_core::sim::BAR_CELLS],
        },
    };
    assert!(matches!(
        client.request(&set_bar).await,
        Ok(HubResponse::Econ(_))
    ));
    let journey = wire
        .next("the journey, moved", |m| match m {
            FromZone::Journey(j) => Some(j),
            _ => None,
        })
        .await;
    assert_eq!(journey.passed, [ARRIVAL.to_string(), "yard".to_string()]);
    assert!(!journey.bound && !journey.rite_pending());
    assert_eq!(
        wire.pack.current_stage(&journey.passed).unwrap().1.key,
        "gate"
    );
    // And the kit follows, as before: the second move is earned.
    let worn = wire
        .next("the kit", |m| match m {
            FromZone::Worn(w) => Some(w),
            _ => None,
        })
        .await;
    assert_eq!(worn.locked, gm_core::build::locked::SPELL);
    // And what the reading opened is told as a fact, after the kit that holds it
    // (START.md 5): the Yard's cell, with the ability that sits in it now (an Elder's
    // second move is her focus's mend).
    let (stage, cell, ability) = wire
        .next("what the Yard opened", |m| match m {
            FromZone::Unlocked {
                stage,
                cell,
                ability,
            } => Some((stage, cell, ability)),
            _ => None,
        })
        .await;
    assert_eq!(
        (stage.as_str(), cell),
        ("yard", gm_core::build::opens::SECOND)
    );
    let second = ability.expect("the second move of a wand and a focus");
    assert_eq!(
        wire.pack.abilities[second as usize].slot,
        gm_core::build::Slot::Secondary
    );

    // It arrived at the journey's first spawn and has not walked: where it is saved on
    // leaving. (The nearest ordinary spawn is 80 units off.)
    drop(wire);
    let mut saved = None;
    for _ in 0..100 {
        let row = db.character(c.id).await.unwrap().unwrap();
        if row.location_kind == "offline" && row.pos_zone.as_deref() == Some("town") {
            saved = Some(row.position);
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let at = saved.expect("the zone saves a leaver's place");
    let off = off_the_first(&world, at.into());
    assert!(off < 40.0, "arrived {off} units from the first spawn");

    // The first spawn is for who has passed nothing at all. A character with the Yard
    // behind it and no place of its own in the town (it comes back from another zone,
    // or was carried: its first blow is not on the books) arrives at an ordinary spawn.
    // (Until 2026-12-24 the rule was "has not passed `arrival`", which nothing reports
    // yet: every return to the town landed at the Yard's gateway.)
    let HubResponse::Character(back) = client
        .request(&HubRequest::CreateCharacter {
            session,
            name: "Mira".into(),
            build: BuildChoice::Body(choice),
        })
        .await
        .unwrap()
    else {
        panic!("create")
    };
    db.trial_pass(back.id, "yard", &"town".to_string(), 12)
        .await
        .unwrap();
    let HubResponse::Ticket(ticket) = client
        .request(&HubRequest::Enter {
            session,
            character: back.id,
            zone: "town".into(),
        })
        .await
        .unwrap()
    else {
        panic!("enter")
    };
    let mut wire = Wire::join(&ticket, "Mira").await;
    let journey = wire
        .next("the journey", |m| match m {
            FromZone::Journey(j) => Some(j),
            _ => None,
        })
        .await;
    assert_eq!(journey.passed, ["yard".to_string()]);
    drop(wire);
    let mut saved = None;
    for _ in 0..100 {
        let row = db.character(back.id).await.unwrap().unwrap();
        if row.location_kind == "offline" && row.pos_zone.as_deref() == Some("town") {
            saved = Some(row.position);
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let at = saved.expect("the zone saves a leaver's place");
    let off = off_the_first(&world, at.into());
    match ground {
        Ground::Town => assert!(off > 60.0, "arrived {off} units from the first spawn"),
        // On a land one with no place of its own that comes from no door arrives where
        // newcomers do, at the `first` spawns: the land's own rule (docs/WORLD.md 16, "Where
        // a character arrives on the land"), since its ordinary spawns are rest places.
        Ground::Land => assert!(off < 40.0, "arrived {off} units from the first spawns"),
    }
}

/// START.md 5, end to end over the real protocol: a new character walks from the Yard's
/// gateway to a sparring master and beats him with its own hand. Its first blow is the
/// trial `arrival`; the master's fall is the trial `yard`, told once the hub has it, as
/// facts (`TrialResult`: the first pass, all of the work its own, the silver the hub
/// paid: one, at the owner's scale of 2026-12-24, ECONOMY.md 12; it was 30), and then what it opened (`Unlocked`: the second move). The other masters are
/// the same trial again: passed, not the first, nothing paid.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_newcomer_s_first_blow_and_the_yard_are_on_the_books_and_told() {
    a_newcomer_s_first_blow_and_the_yard(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_newcomer_s_first_blow_and_the_yard_are_on_the_books_and_told() {
    a_newcomer_s_first_blow_and_the_yard(Ground::Land).await;
}

/// A character's books apart: the trials that are no question's, and the answers to brother
/// Toma's questions (START.md 5, TB-220), which its own deeds put there.
fn stages_and_answers<'a>(
    content: &ContentPack,
    trials: &'a [String],
) -> (Vec<&'a str>, Vec<&'a str>) {
    let question = |t: &&str| content.quests.iter().any(|q| q.key == *t);
    trials
        .iter()
        .map(String::as_str)
        .partition(|t| !question(t))
}

async fn a_newcomer_s_first_blow_and_the_yard(ground: Ground) {
    use gm_bot::{Behaviour, BotConfig, HubFlowConfig, run_hub_flow};
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up_on(ground, gm_server::HUB_PATIENCE).await else {
        return;
    };
    let flow = HubFlowConfig {
        hub: stand.hub_addr,
        hub_cert_der: stand.hub_cert.clone(),
        email: "newcomer@example.test".into(),
        password: "correct horse battery".into(),
        register: true,
        character: "Novak".into(),
        preset: "blade".into(),
        zone: "town".into(),
        travel_after: None,
        travel_to: None,
        maps_dir: Path::new(TOWN).parent().unwrap().into(),
        bot: BotConfig {
            name: String::new(),
            seed: 7,
            behaviour: Behaviour::Yard,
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
        play: Duration::from_secs(150),
        list_for_hire: None,
        sell_at: None,
        trade_for: None,
        hire: 0,
        land: stand.land.clone(),
    };
    bots::mark(&flow.email, &flow.password).await;
    let report = run_hub_flow(flow).await.expect("the newcomer plays");
    let b = &report.reports[0];
    println!(
        "newcomer: {:.1} s, cleared {:?}, results {:?}, unlocked {:?}; left with {} silver, trials {:?}",
        b.secs, b.cleared, b.results, b.unlocked, report.coin, report.trials
    );
    let lesson = b.journey.as_ref().expect("a newcomer's report");
    lesson
        .lines("Novak")
        .iter()
        .for_each(|line| println!("{line}"));
    // On the hub's books: the first blow and the Yard, and the Yard's pay, once; beside them
    // what its own deeds answered of brother Toma's questions (START.md 5): its Attack landed
    // on the master. Never the Dungeon's question or the Signature's here.
    let (stages, answers) = stages_and_answers(&stand.content, &report.trials);
    assert_eq!(stages, [ARRIVAL, "yard"]);
    assert!(answers.contains(&"toma_attack"), "{:?}", report.trials);
    let town_s = ["toma_attack", "toma_guard", "toma_body", "toma_second"];
    assert!(
        answers.iter().all(|a| town_s.contains(a)),
        "{:?}",
        report.trials
    );
    assert_eq!(report.coin, 1);
    // Told as facts, the first pass first.
    let yards: Vec<_> = b.results.iter().filter(|r| r.key == "yard").collect();
    let first = yards.first().expect("a verdict on the Yard");
    assert!(first.passed && first.first, "{first:?}");
    assert_eq!(first.reward.coin, 1);
    assert_eq!((first.own_part, first.last_blow), (1000, true));
    assert!(first.side.len() == 1 && first.failure.is_none());
    // The master rests, beaten, and says so (START.md 5, 2026-12-24: he was up again after
    // five seconds and struck the winner while he read).
    assert_eq!(
        (first.back, first.wash),
        (Some(30), control::Wash::NotAsked)
    );
    let rests = "The Sparring Master rests for 30 s. Then he waits for your first blow.";
    assert!(
        b.heard
            .iter()
            .any(|(from, text)| *from == 0 && text == rests),
        "{:?}",
        b.heard
    );
    for again in &yards[1..] {
        assert!(again.passed && !again.first, "{again:?}");
        assert_eq!(again.reward, Default::default());
    }
    // All of it blows, landed and turned (one that staggers him is a little help too).
    assert!(first.mix.fought + first.mix.guarded >= 900, "{first:?}");
    let mix = first.mix;
    assert_eq!(mix.fought + mix.guarded + mix.mended + mix.helped, 1000);
    // While it fought the master it was told its own part, by the zone's measure: the
    // trial that asks, what is asked, and all of the work its own; and when the master
    // fell, that no rule applies any more.
    let told: Vec<_> = b.parts.iter().flatten().collect();
    assert!(!told.is_empty(), "the own part, told while a rule applied");
    assert!(
        told.iter().all(|p| p.key == "yard" && p.need == 100),
        "{told:?}"
    );
    assert!(
        told.iter().any(|p| p.part == 1000 && p.mix.fought > 0),
        "{told:?}"
    );
    // His three rounds, each asked for once, and which of them it is told with the part.
    assert_eq!(lesson.rounds, ["strike", "turn", "skill"]);
    assert!(lesson.yielded && lesson.struck_first == 0, "{lesson:?}");
    let rounds: Vec<u8> = told.iter().filter_map(|p| p.round).map(|r| r.n).collect();
    assert!(
        rounds.is_sorted() && rounds.first() == Some(&1),
        "{rounds:?}"
    );
    assert_eq!(rounds.last(), Some(&3), "{rounds:?}");
    // (What counts for him is said by what his kit makes him; no wash is asked here.)
    assert!(
        told.iter()
            .all(|p| p.role == first.role && p.wash == control::Wash::NotAsked && !p.over),
        "{told:?}"
    );
    let first_told = b.parts.iter().position(Option::is_some).unwrap();
    assert!(
        b.parts[first_told..].iter().any(Option::is_none),
        "{:?}",
        b.parts
    );
    // And what it opened, once, after the verdict: the second move.
    assert_eq!(b.unlocked.len(), 1, "{:?}", b.unlocked);
    let (stage, cell, ability) = &b.unlocked[0];
    assert_eq!(
        (stage.as_str(), *cell),
        ("yard", gm_core::build::opens::SECOND)
    );
    assert!(ability.is_some());
    // A client is never told a post's number or its name in the map (every master is the
    // Yard's), and never of the dummies' encounters.
    let yard = |(name, _): &(String, _)| name == "yard";
    assert!(b.cleared.iter().all(yard), "{:?}", b.cleared);
    assert!(b.cleared.iter().any(|(name, _)| name == "yard"));
}

// ---------- the rite at the town's altar (START.md 3.2) ----------

// The sentences a player reads at the altar, as the words table has them.
const FAR: &str = "Walk up to the altar first.";
const NO_CARD: &str = "Look at the altar before you bind.";
const ONE_AT_A_TIME: &str = "One thing at a time. Try again in a moment.";
const DONE: &str = "You are bound already.";

/// A Soldier that has passed the six stages before the rite (as their zones would have
/// reported them), and the session that plays it.
struct Candidate {
    client: HubClient,
    session: gm_hub::protocol::SessionId,
    character: gm_hub::protocol::CharacterId,
    build: gm_core::build::Build,
}

async fn candidate(stand: &Stand, name: &str) -> Candidate {
    let client = HubClient::connect_with_cert(stand.hub_addr, stand.hub_cert.clone())
        .await
        .unwrap();
    let HubResponse::Session { session, .. } = client
        .request(&HubRequest::Register {
            email: format!("{name}@example.test"),
            password: "correct horse battery".into(),
        })
        .await
        .unwrap()
    else {
        panic!("register")
    };
    let body = stand.content.bodies.iter().find(|b| b.key == "soldier");
    let body = body.expect("the Soldier ships");
    let HubResponse::Character(c) = client
        .request(&HubRequest::CreateCharacter {
            session,
            name: name.into(),
            build: BuildChoice::Body(BodyChoice {
                body: "soldier".into(),
                mode: body.mode,
                attributes: body.suggested,
                aspects: body.element.map_or(
                    gm_core::matrix::Aspects::NONE,
                    gm_core::matrix::Aspects::one,
                ),
                actives: Vec::new(),
            }),
        })
        .await
        .unwrap()
    else {
        panic!("create")
    };
    for (trial, zone) in [
        (ARRIVAL, "town"),
        ("yard", "town"),
        ("gate", "dungeon"),
        ("hall", "dungeon"),
        ("antechamber", "dungeon"),
        (control::WARDEN, "dungeon"),
    ] {
        stand
            .db
            .trial_pass(c.id, trial, &zone.to_string(), 30)
            .await
            .unwrap();
    }
    Candidate {
        client,
        session,
        character: c.id,
        build: c.build,
    }
}

impl Candidate {
    /// An operator puts the character, which is not playing, at `at` in the town (one
    /// that has only just hung up is put away by its zone in a moment), and it enters.
    async fn enter_at(&self, stand: &Stand, name: &str, at: glam::Vec3) -> Wire {
        let mut placed = false;
        for _ in 0..100 {
            if stand
                .db
                .place(self.character, "town", at.into(), 0.0)
                .await
                .unwrap()
            {
                placed = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(placed, "the character was never put away");
        let HubResponse::Ticket(ticket) = self
            .client
            .request(&HubRequest::Enter {
                session: self.session,
                character: self.character,
                zone: "town".into(),
            })
            .await
            .unwrap()
        else {
            panic!("enter")
        };
        Wire::join(&ticket, name).await
    }
}

/// A place to stand within reach of the town's altar, and a spawn far from it. (On a land
/// the place is 40 over the land's ground under it, which rises and falls round an altar.)
fn by_the_altar(world: &ZoneWorld) -> (glam::Vec3, glam::Vec3) {
    use gm_core::trace::{Contents, Hull};
    let altar = *world.altars.first().expect("the town has an altar");
    let near = (0..8)
        .map(|i| {
            let (sin, cos) = (i as f32 * 45.0).to_radians().sin_cos();
            let at = altar + glam::Vec3::new(cos * 72.0, sin * 72.0, 40.0);
            match world.land().and_then(|land| land.ground_at(at.x, at.y)) {
                Some(ground) => glam::Vec3::new(at.x, at.y, ground.height + 40.0),
                None => at,
            }
        })
        .find(|at| world.collision().point_contents(Hull::Player, *at) == Contents::Empty)
        .expect("room to stand by the altar");
    let far = world
        .spawns
        .iter()
        .map(|s| s.origin)
        .find(|at| at.truncate().distance(altar.truncate()) > 400.0)
        .expect("a spawn away from the altar");
    (near, far)
}

/// What the zone says at an altar: the card, a refusal, and what a bind is followed by.
fn of_the_rite(m: FromZone) -> Option<FromZone> {
    matches!(
        m,
        FromZone::Rite(_)
            | FromZone::RiteLate
            | FromZone::Scene(_)
            | FromZone::Bound { .. }
            | FromZone::Journey(_)
            | FromZone::Worn(_)
            | FromZone::Unlocked { .. }
    )
    .then_some(m)
}

/// The rite is shown by a scene, and its word comes before `Bound` (docs/SCENES.md 3.7):
/// the row `rite`, with what is named in it. The test's player looks away at once, as a
/// bot does, so that his body is his again a tick later for what is asked next.
async fn the_rite_s_scene(wire: &mut Wire, named: &str) {
    let FromZone::Scene(start) = wire.next("the rite's scene", of_the_rite).await else {
        panic!("the rite's scene comes before `Bound`")
    };
    assert_eq!(wire.pack.scenes[start.row as usize].key, "rite");
    assert_eq!(start.words, [named]);
    // He alone, on the first mark, and it is his body that is put there.
    assert_eq!(start.cast.len(), 1);
    assert_eq!(start.cast[0].mark, 0);
    let id = start.id;
    wire.say(FromClient::SceneLeave { id }).await;
}

/// The zone asks one thing at a time of the hub for a player, and after an act (a bind
/// that was performed, a thing put on) the next a second later at least.
async fn a_moment() {
    tokio::time::sleep(gm_server::session::STALL_REQUEST_GAP + Duration::from_millis(150)).await;
}

/// START.md 3.2 over the real protocol: `Altar` away from an altar is refused in words,
/// and at one it is answered with the card; `Bind` without a card is refused; `Bind`
/// with the sword in hand is answered `Bound` with the form, and then, in this order,
/// `Journey` (bound), `Worn` with the signature, `Unlocked` for the signature and
/// `Unlocked` for the arena. After it the card says bound and a second bind is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_rite_at_the_town_s_altar() {
    the_rite_at_the_altar(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_the_rite_at_the_altar() {
    the_rite_at_the_altar(Ground::Land).await;
}

async fn the_rite_at_the_altar(ground: Ground) {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up_on(ground, gm_server::HUB_PATIENCE).await else {
        return;
    };
    let (near, far) = by_the_altar(&stand.world);
    let bran = candidate(&stand, "Bran").await;
    // Away from the altar: neither the card nor the rite.
    let mut wire = bran.enter_at(&stand, "Bran", far).await;
    let journey = wire.next("the journey", of_the_rite).await;
    assert!(matches!(&journey, FromZone::Journey(j) if j.rite_pending()));
    wire.say(FromClient::Altar).await;
    assert_eq!(
        wire.next("the altar's answer", of_the_rite).await,
        FromZone::Rite(Err(FAR.into()))
    );
    wire.say(FromClient::Bind { item: None }).await;
    assert_eq!(
        wire.next("the bind's answer", of_the_rite).await,
        FromZone::Rite(Err(FAR.into()))
    );
    drop(wire);

    // At the altar. A bind no card came before is refused.
    let mut wire = bran.enter_at(&stand, "Bran", near).await;
    let journey = wire.next("the journey", of_the_rite).await;
    assert!(matches!(&journey, FromZone::Journey(j) if j.rite_pending()));
    assert_eq!(wire.worn.signature, None);
    wire.say(FromClient::Bind { item: None }).await;
    assert_eq!(
        wire.next("the bind's answer", of_the_rite).await,
        FromZone::Rite(Err(NO_CARD.into()))
    );
    // The card: ready, the build that will be fixed, the sword in hand and its form.
    wire.say(FromClient::Altar).await;
    let FromZone::Rite(Ok(card)) = wire.next("the card", of_the_rite).await else {
        panic!("no card")
    };
    assert!(card.ready && !card.bound && !card.in_hand_takes_none);
    assert_eq!(card.build, bran.build);
    assert_eq!(card.essence, None);
    let sword = &card.forms[0];
    assert_eq!(
        (sword.template.as_str(), sword.form.as_str(), sword.in_hand),
        ("sword", "break_armor", true)
    );
    let form = wire.pack.find("break_armor");
    assert!(form.is_some());
    // The bind, as fast as a client may send it after its card (looking is no act, and
    // does not hold the bind back), and what follows it, in order.
    wire.say(FromClient::Bind {
        item: Some(sword.item),
    })
    .await;
    the_rite_s_scene(&mut wire, "Break Armor").await;
    assert_eq!(
        wire.next("the rite's answer", of_the_rite).await,
        FromZone::Bound { form }
    );
    let journey = wire.next("the journey after the rite", of_the_rite).await;
    assert!(
        matches!(&journey, FromZone::Journey(j) if j.bound && j.has(control::RITE)),
        "{journey:?}"
    );
    let worn = wire.next("the kit after the rite", of_the_rite).await;
    assert!(
        matches!(&worn, FromZone::Worn(w) if w.signature == form),
        "{worn:?}"
    );
    use gm_core::build::opens;
    assert_eq!(
        wire.next("the signature", of_the_rite).await,
        FromZone::Unlocked {
            stage: "rite".into(),
            cell: opens::SIGNATURE,
            ability: form
        }
    );
    assert_eq!(
        wire.next("the arena", of_the_rite).await,
        FromZone::Unlocked {
            stage: "rite".into(),
            cell: opens::ARENA,
            ability: None
        }
    );
    // On the hub's books.
    let row = stand.db.character(bran.character).await.unwrap().unwrap();
    assert!(row.bound());
    // The card of the bound, and nothing redone.
    a_moment().await;
    wire.say(FromClient::Altar).await;
    let FromZone::Rite(Ok(card)) = wire.next("the card of the bound", of_the_rite).await else {
        panic!("no card")
    };
    assert!(card.bound && card.forms.is_empty());
    assert_eq!(card.essence.as_deref(), Some("break_armor"));
    a_moment().await;
    wire.say(FromClient::Bind { item: None }).await;
    assert_eq!(
        wire.next("the second bind's answer", of_the_rite).await,
        FromZone::Rite(Err(DONE.into()))
    );
}

/// A bind the hub answers late (the character's row is held, as a change of build or a
/// save would hold it) is still the rite: the player is told once that no answer came
/// yet, nothing else is asked for it meanwhile, and when the answer comes it is `Bound`
/// and what follows, as in time.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_bind_whose_answer_is_late_is_still_the_rite() {
    a_late_bind_is_still_the_rite(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_bind_whose_answer_is_late_is_still_the_rite() {
    a_late_bind_is_still_the_rite(Ground::Land).await;
}

async fn a_late_bind_is_still_the_rite(ground: Ground) {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up_on(ground, Duration::from_millis(400)).await else {
        return;
    };
    let (near, _) = by_the_altar(&stand.world);
    let bran = candidate(&stand, "Bran").await;
    let mut wire = bran.enter_at(&stand, "Bran", near).await;
    let journey = wire.next("the journey", of_the_rite).await;
    assert!(matches!(&journey, FromZone::Journey(j) if j.rite_pending()));
    wire.say(FromClient::Altar).await;
    let FromZone::Rite(Ok(card)) = wire.next("the card", of_the_rite).await else {
        panic!("no card")
    };
    assert!(card.ready);
    // Somebody holds the character's row.
    let mut held = stand.db.pool().begin().await.unwrap();
    sqlx::query("select id from characters where id = $1 for no key update")
        .bind(bran.character)
        .execute(&mut *held)
        .await
        .unwrap();
    wire.say(FromClient::Bind { item: None }).await;
    assert_eq!(
        wire.next("the word that it is late", of_the_rite).await,
        FromZone::RiteLate
    );
    // Nothing else is asked for the character until the answer is in.
    wire.say(FromClient::Altar).await;
    assert_eq!(
        wire.next("the altar, while the bind is out", of_the_rite)
            .await,
        FromZone::Rite(Err(ONE_AT_A_TIME.into()))
    );
    assert!(
        !stand
            .db
            .character(bran.character)
            .await
            .unwrap()
            .unwrap()
            .bound()
    );
    held.commit().await.unwrap();
    // (Late, and he stands at the altar still: it is shown all the same.)
    the_rite_s_scene(&mut wire, "You are bound").await;
    assert_eq!(
        wire.next("the rite, late", of_the_rite).await,
        FromZone::Bound { form: None }
    );
    let journey = wire.next("the journey after the rite", of_the_rite).await;
    assert!(
        matches!(&journey, FromZone::Journey(j) if j.bound),
        "{journey:?}"
    );
    // Bound without an Essence: the arena opens, and no signature.
    assert_eq!(
        wire.next("the arena", of_the_rite).await,
        FromZone::Unlocked {
            stage: "rite".into(),
            cell: gm_core::build::opens::ARENA,
            ability: None
        }
    );
}

/// ECONOMY.md 9.2, end to end: the account's first character was paid the Yard's coin; its
/// second beats the master, passes for the first time, has the second move, is paid no coin,
/// and the verdict's sentence names the one who was.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_character_passes_the_yard_and_is_told_who_had_its_coin() {
    a_second_character_passes_the_yard(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_second_character_passes_the_yard_and_is_told_who_had_its_coin() {
    a_second_character_passes_the_yard(Ground::Land).await;
}

async fn a_second_character_passes_the_yard(ground: Ground) {
    use gm_bot::{Behaviour, BotConfig, HubFlowConfig, run_hub_flow};
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up_on(ground, gm_server::HUB_PATIENCE).await else {
        return;
    };
    let flow = |name: &str, register: bool, play: u64| HubFlowConfig {
        hub: stand.hub_addr,
        hub_cert_der: stand.hub_cert.clone(),
        email: "two@example.test".into(),
        password: "correct horse battery".into(),
        register,
        character: name.into(),
        preset: "blade".into(),
        zone: "town".into(),
        travel_after: None,
        travel_to: None,
        maps_dir: Path::new(TOWN).parent().unwrap().into(),
        bot: BotConfig {
            name: String::new(),
            seed: 7,
            behaviour: Behaviour::Yard,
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
        play: Duration::from_secs(play),
        list_for_hire: None,
        sell_at: None,
        trade_for: None,
        hire: 0,
        land: stand.land.clone(),
    };
    // (Presets, so a bot's account: HUB.md 2.1.)
    bots::mark("two@example.test", "correct horse battery").await;
    // The first passed as the hub's own books have it: the Yard, and its pay.
    let first = run_hub_flow(flow("Novak", true, 0))
        .await
        .expect("it is made");
    let econ = gm_hub::economy::Economy::new(stand.db.pool().clone()).with_ladder(&stand.content);
    let paid = econ
        .pass_trial(first.character, "yard", "town", 30, |_| None)
        .await
        .unwrap();
    assert!(paid.first && paid.paid.coin > 0, "{paid:?}");

    let report = run_hub_flow(flow("Vesna", false, 150))
        .await
        .expect("it plays");
    let b = &report.reports[0];
    println!("{:.1} s, {:?}, {:?}", b.secs, b.results, b.trials);
    let (stages, answers) = stages_and_answers(&stand.content, &report.trials);
    assert_eq!(stages, [ARRIVAL, "yard"]);
    assert!(answers.contains(&"toma_attack"), "{:?}", report.trials);
    assert_eq!(report.coin, 0);
    let verdict = b
        .results
        .iter()
        .find(|r| r.key == "yard")
        .expect("a verdict");
    assert!(verdict.passed && verdict.first, "{verdict:?}");
    assert_eq!(verdict.reward, Default::default());
    let said: Vec<&str> = b
        .trials
        .iter()
        .filter(|(key, passed, _)| key == "yard" && *passed)
        .map(|(_, _, detail)| detail.as_str())
        .collect();
    let named = "The coin for this went to Novak: a stage pays an account once.";
    assert_eq!(said[0], named);
    // There and nowhere else: the client says it where the pay would stand, and a line of
    // the zone beside it said it twice (UI-07, 2026-12-24).
    assert!(
        !b.heard.iter().any(|(_, text)| text == named),
        "{:?}",
        b.heard
    );
    // A master beaten again is no first pass, and says nothing of coin.
    assert!(!said[1..].contains(&named), "{said:?}");
    assert_eq!(b.unlocked.len(), 1, "what the stage opens is its own");
}

/// The whole shipped content, the journey in it, is one control message with room to
/// spare (`MAX_MESSAGE_BYTES`): a pack that outgrew it could be sent to nobody.
#[test]
fn the_shipped_content_fits_one_message() {
    let pack = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let own = pack.build("blade").unwrap().clone();
    let msg = FromZone::Content {
        pack,
        own,
        team: 1,
        props: Vec::new(),
        worn: Worn::NONE,
    };
    let bytes = control::encode_framed(&msg).unwrap();
    println!("the shipped content on the wire: {} bytes", bytes.len());
    assert!(
        bytes.len() < control::MAX_MESSAGE_BYTES / 2,
        "{} bytes",
        bytes.len()
    );
}

/// Deaths and moments told as facts (START.md 5, PROTOCOL.md 44): an open zone without a
/// hub and three clients driven by hand, two in reach of each other and one looking on.
/// The pack's numbers are bent so that one blow, one pulse or one press decides.
mod moments {
    use std::sync::Mutex;
    use std::time::Instant;

    use bytes::Bytes;
    use glam::Vec3;
    use gm_bsp::Bsp;
    use gm_core::build::Sheet;
    use gm_core::sim::{Input, Spawn, buttons, test_content};
    use gm_core::vocab::{
        ApplyStatus, DamageType, Guard, MeleeArc, StackRule, Status, StatusTarget, Step, Verb,
    };
    use gm_net::client::ClientState;
    use gm_net::control::{Advice, BuildChoice, Death, Delivery, MomentKind};

    use super::*;

    const ROOM: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );

    /// What the test tells a client to do, and what the client has seen.
    #[derive(Default)]
    struct Shared {
        yaw: f32,
        buttons: u16,
        ready: bool,
        origin: Vec3,
        heard: Vec<FromZone>,
    }

    struct Fighter {
        id: u32,
        shared: Arc<Mutex<Shared>>,
    }

    impl Fighter {
        async fn join(
            addr: std::net::SocketAddr,
            cert: CertificateDer<'static>,
            name: &str,
            build: &str,
            world: Arc<Bsp>,
        ) -> Fighter {
            let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
            endpoint.set_default_client_config(client_config(&[cert]).unwrap());
            let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
            let (mut send, recv) = conn.open_bi().await.unwrap();
            let mut recv = control::Reader::new(recv);
            let hello = FromClient::Hello {
                version: PROTOCOL_VERSION as u16,
                name: name.to_string(),
                token: Vec::new(),
                build: Some(BuildChoice::Preset(build.into())),
                team: 0,
            };
            control::send(&mut send, &hello).await.unwrap();
            let (id, hz) = match recv.recv().await.unwrap() {
                Some(FromZone::Welcome { entity, hz, .. }) => (entity, hz),
                other => panic!("{name}: no welcome: {other:?}"),
            };
            let sheet = match recv.recv().await.unwrap() {
                Some(FromZone::Content {
                    pack, own, team, ..
                }) => Sheet::new(own, &pack, team),
                other => panic!("{name}: no content: {other:?}"),
            };
            let rate = TickRate::new(hz as u32);
            let mut client = ClientState::new(id, rate, sheet);
            let shared = Arc::new(Mutex::new(Shared::default()));
            let seen = shared.clone();
            tokio::spawn(async move {
                let (_endpoint, _send) = (endpoint, send);
                let mut next = tokio::time::Instant::now();
                loop {
                    tokio::select! {
                        _ = tokio::time::sleep_until(next) => {
                            next += rate.period();
                            let input = {
                                let mut s = seen.lock().unwrap();
                                s.ready = client.synced() && client.own_alive;
                                s.origin = client.mover.mv.origin;
                                Input { yaw: s.yaw, buttons: s.buttons, ..Input::default() }
                            };
                            let datagram = client.local_tick(world.as_ref(), input);
                            if conn.send_datagram(Bytes::from(datagram.encode())).is_err() {
                                return;
                            }
                            let t = client.render_tick(0.0);
                            client.prune(t);
                        }
                        dg = conn.read_datagram() => match dg {
                            Ok(bytes) => {
                                let _ = client.on_snapshot(world.as_ref(), &bytes);
                            }
                            Err(_) => return,
                        },
                        msg = recv.recv() => match msg {
                            Ok(Some(msg)) => seen.lock().unwrap().heard.push(msg),
                            _ => return,
                        },
                    }
                }
            });
            let fighter = Fighter { id, shared };
            fighter
                .until("a first snapshot", |s| s.ready.then_some(()))
                .await;
            fighter
        }

        /// Wait until what the client has seen gives `pick` something (ten seconds at most).
        async fn until<T>(&self, what: &str, pick: impl Fn(&Shared) -> Option<T>) -> T {
            let started = Instant::now();
            loop {
                if let Some(got) = pick(&self.shared.lock().unwrap()) {
                    return got;
                }
                assert!(
                    started.elapsed() < Duration::from_secs(10),
                    "waited ten seconds for {what}"
                );
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }

        fn hold(&self, buttons: u16) {
            self.shared.lock().unwrap().buttons = buttons;
        }

        async fn killed(&self) -> (u32, u32) {
            self.until("Killed", |s| {
                s.heard.iter().find_map(|m| match m {
                    FromZone::Killed { victim, killer } => Some((*victim, *killer)),
                    _ => None,
                })
            })
            .await
        }

        async fn death(&self) -> Death {
            self.until("Death", |s| s.deaths().first().copied()).await
        }

        async fn moment(&self, kind: MomentKind) -> u32 {
            self.until(&format!("{kind:?}"), |s| {
                s.moments()
                    .iter()
                    .find_map(|(k, other)| (*k == kind).then_some(*other))
            })
            .await
        }

        fn moments(&self) -> Vec<(MomentKind, u32)> {
            self.shared.lock().unwrap().moments()
        }

        fn deaths(&self) -> Vec<Death> {
            self.shared.lock().unwrap().deaths()
        }
    }

    impl Shared {
        fn moments(&self) -> Vec<(MomentKind, u32)> {
            let moment = |m: &FromZone| match m {
                FromZone::Moment { kind, other } => Some((*kind, *other)),
                _ => None,
            };
            self.heard.iter().filter_map(moment).collect()
        }

        fn deaths(&self) -> Vec<Death> {
            let death = |m: &FromZone| match m {
                FromZone::Death(d) => Some(*d),
                _ => None,
            };
            self.heard.iter().filter_map(death).collect()
        }
    }

    /// The steps of an ability of the pack.
    fn steps<'a>(pack: &'a mut ContentPack, key: &str) -> &'a mut Vec<Step> {
        let at = pack.find(key).expect(key) as usize;
        &mut pack.abilities[at].ability.steps
    }

    fn arc<'a>(pack: &'a mut ContentPack, key: &str) -> &'a mut MeleeArc {
        let arc = steps(pack, key).iter_mut().find_map(|s| match &mut s.verb {
            Verb::MeleeArc(arc) => Some(arc),
            _ => None,
        });
        arc.expect("a melee ability")
    }

    /// The attacker, the one it faces fifty units away, and the one looking on, all of
    /// one build.
    async fn three(pack: ContentPack, build: &str) -> [Fighter; 3] {
        let identity = Identity::generate(&["localhost"]).unwrap();
        let mut world = ZoneWorld::load(Path::new(ROOM)).expect("test_room.bsp is built");
        let first = world.spawns[0];
        world.spawns = [0.0, 50.0, 250.0]
            .map(|x| Spawn {
                origin: first.origin + Vec3::X * x,
                team: 0,
                ..first
            })
            .to_vec();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let addr = endpoint.local_addr().unwrap();
        tokio::spawn(gm_server::run(
            ZoneConfig {
                max_ticks: Some(64 * 60),
                content: pack,
                ..ZoneConfig::default()
            },
            Arc::new(world),
            endpoint,
            std::future::pending(),
        ));
        let bsp = Arc::new(Bsp::load(Path::new(ROOM)).unwrap());
        let mut all = Vec::new();
        for name in ["one", "two", "three"] {
            let cert = identity.cert.clone();
            all.push(Fighter::join(addr, cert, name, build, bsp.clone()).await);
        }
        // Which spawn each got is the zone's: told apart by where they stand.
        let x = |f: &Fighter| f.shared.lock().unwrap().origin.x;
        all.sort_by(|a, b| x(a).total_cmp(&x(b)));
        let [attacker, defender, onlooker] = all.try_into().ok().expect("three");
        assert!((x(&defender) - x(&attacker) - 50.0).abs() < 5.0);
        defender.shared.lock().unwrap().yaw = 180.0;
        [attacker, defender, onlooker]
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_death_names_its_killer_its_kind_and_an_advice() {
        let mut pack = test_content::pack(TickRate::COMBAT);
        arc(&mut pack, "sword").damage.amount = 5_000;
        let [attacker, victim, onlooker] = three(pack, "blade").await;
        attacker.hold(buttons::PRIMARY);
        assert_eq!(
            victim.death().await,
            Death {
                killer: attacker.id,
                by: Delivery::Melee,
                dtype: DamageType::Slash,
                heavy: false,
                advice: Advice::Guard,
                kits_left: 0,
                bandages: false,
            }
        );
        attacker.hold(0);
        // Everyone is still told who killed whom, and only the dead how.
        for who in [&attacker, &victim, &onlooker] {
            assert_eq!(who.killed().await, (victim.id, attacker.id));
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn only_the_dead_is_told_how_it_died() {
        let mut pack = test_content::pack(TickRate::COMBAT);
        arc(&mut pack, "sword").damage.amount = 5_000;
        let at = pack.find("sword").unwrap() as usize;
        pack.abilities[at].ability.heavy = true;
        let [attacker, victim, onlooker] = three(pack, "blade").await;
        attacker.hold(buttons::PRIMARY);
        let death = victim.death().await;
        attacker.hold(0);
        assert_eq!((death.heavy, death.advice), (true, Advice::DodgeHeavy));
        for who in [&attacker, &onlooker] {
            assert_eq!(who.killed().await, (victim.id, attacker.id));
        }
        // Time for anything sent in the same tick to have come.
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(attacker.deaths(), []);
        assert_eq!(onlooker.deaths(), []);
        assert_eq!(victim.deaths().len(), 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_bleed_death_advises_the_cleanse() {
        let mut pack = test_content::pack(TickRate::COMBAT);
        arc(&mut pack, "sword").damage.amount = 1;
        let bleed = ApplyStatus {
            status: Status::Bleed,
            duration: 64 * 8,
            magnitude: 5_000.0,
            max_stacks: 1,
            stacking: StackRule::Refresh,
            target: StatusTarget::Hit,
            dispellable: true,
        };
        steps(&mut pack, "sword").push(Step {
            at: 0,
            verb: Verb::ApplyStatus(bleed),
        });
        let [attacker, victim, _onlooker] = three(pack, "blade").await;
        attacker.hold(buttons::PRIMARY);
        let death = victim.death().await;
        assert_eq!(
            (death.killer, death.by, death.dtype, death.advice),
            (
                attacker.id,
                Delivery::Dot,
                DamageType::Pierce,
                Advice::Cleanse
            )
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_parry_is_told_to_both() {
        let mut pack = test_content::pack(TickRate::COMBAT);
        // Three seconds of parry: the test's hands are slower than a player's.
        for step in steps(&mut pack, "parry") {
            if let Verb::Guard(Guard::Parry(p)) = &mut step.verb {
                p.window = 64 * 3;
            }
        }
        let [attacker, defender, onlooker] = three(pack, "blade").await;
        defender.hold(buttons::GUARD);
        tokio::time::sleep(Duration::from_millis(300)).await;
        attacker.hold(buttons::PRIMARY);
        assert_eq!(defender.moment(MomentKind::Parried).await, attacker.id);
        assert_eq!(attacker.moment(MomentKind::WasParried).await, defender.id);
        // The riposte staggered the attacker, and it is told so.
        assert_eq!(attacker.moment(MomentKind::Staggered).await, defender.id);
        assert_eq!(onlooker.moments(), []);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_guard_break_is_told_to_both_and_the_stagger_to_the_staggered() {
        let mut pack = test_content::pack(TickRate::COMBAT);
        for step in steps(&mut pack, "shield_wall") {
            if let Verb::Guard(Guard::Block(b)) = &mut step.verb {
                b.stamina_per_hit = 10_000;
            }
        }
        let [attacker, defender, onlooker] = three(pack, "ironclad").await;
        defender.hold(buttons::GUARD);
        tokio::time::sleep(Duration::from_millis(300)).await;
        attacker.hold(buttons::PRIMARY);
        assert_eq!(defender.moment(MomentKind::GuardBroke).await, attacker.id);
        assert_eq!(attacker.moment(MomentKind::BrokeGuard).await, defender.id);
        assert_eq!(defender.moment(MomentKind::Staggered).await, attacker.id);
        assert_eq!(onlooker.moments(), []);
    }

    /// What they add to a fight's stream: a few bytes each, length prefix included.
    #[test]
    fn a_death_and_a_moment_are_a_few_bytes() {
        let moment = control::encode_framed(&FromZone::Moment {
            kind: MomentKind::BrokeGuard,
            other: u32::MAX,
        })
        .unwrap()
        .len();
        let death = control::encode_framed(&FromZone::Death(Death {
            killer: u32::MAX,
            by: Delivery::Dot,
            dtype: DamageType::Fire,
            heavy: true,
            advice: Advice::Cleanse,
            kits_left: 255,
            bandages: true,
        }))
        .unwrap()
        .len();
        println!("on the wire: Moment {moment} bytes, Death {death} bytes");
        assert!(moment <= 16 && death <= 20, "{moment} {death}");
    }
}

/// `gm-bot --body elder --behaviour journey`: the character is made as the creation screen
/// makes one (the body's suggestion, no actives), arrives at the journey's first spawn,
/// strikes a dummy, finds the rack not built, and beats one master; its report says what
/// the stage was, paid and opened, as `scripts/check-journey.sh` reads it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_newborn_bot_is_the_body_s_suggestion_and_walks_the_town_s_stages() {
    a_newborn_bot_walks_the_stages(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_newborn_bot_is_the_body_s_suggestion_and_walks_its_stages() {
    a_newborn_bot_walks_the_stages(Ground::Land).await;
}

async fn a_newborn_bot_walks_the_stages(ground: Ground) {
    use gm_bot::{Behaviour, BotConfig, HubFlowConfig, Newborn, run_newcomer_flow};
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up_on(ground, gm_server::HUB_PATIENCE).await else {
        return;
    };
    let flow = HubFlowConfig {
        hub: stand.hub_addr,
        hub_cert_der: stand.hub_cert.clone(),
        email: "newborn@example.test".into(),
        password: "correct horse battery".into(),
        register: true,
        character: "Novena".into(),
        preset: "blade".into(),
        zone: "town".into(),
        travel_after: None,
        travel_to: None,
        maps_dir: Path::new(TOWN).parent().unwrap().into(),
        bot: BotConfig {
            name: String::new(),
            seed: 7,
            behaviour: Behaviour::Journey,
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
        play: Duration::from_secs(180),
        list_for_hire: None,
        sell_at: None,
        trade_for: None,
        hire: 0,
        land: stand.land.clone(),
    };
    let newborn = Newborn {
        body: "elder".into(),
        mode: None,
    };
    let report = run_newcomer_flow(flow, newborn).await.expect("it plays");
    let journey = report.reports[0].journey.as_ref().expect("its journey");
    for line in journey.lines("Novena") {
        println!("{line}");
    }

    let def = stand.content.bodies.iter().find(|b| b.key == "elder");
    let def = def.expect("the elder ships");
    let made = BodyChoice {
        body: "elder".into(),
        mode: def.mode,
        attributes: def.suggested,
        aspects: def.element.map_or(
            gm_core::matrix::Aspects::NONE,
            gm_core::matrix::Aspects::one,
        ),
        actives: Vec::new(),
    };
    let row = stand.db.character(report.character).await.unwrap();
    let build = row.expect("it is on the books").build;
    assert_eq!(build, made.build(&stand.content).unwrap());

    let off = off_the_first(&stand.world, journey.arrived);
    assert!(off <= 128.0, "arrived {off} units from the first spawn");
    assert!(journey.blow_s.is_some() && journey.done, "{journey:?}");
    // At the rack (START.md 3.3): a weapon lent, every cell open with it in hand, and
    // put back before the master (the Yard below is passed with its own).
    assert_eq!(journey.practice, gm_bot::journey::Asked::Done);
    assert!(!journey.lent.is_empty(), "{journey:?}");
    assert_eq!(journey.locked_there, Some(0));
    let stage = |key: &str| journey.stages.iter().find(|s| s.stage == key);
    assert!(stage(ARRIVAL).is_some_and(|s| s.booked), "{journey:?}");
    let yard = stage("yard").expect("the Yard");
    assert!(yard.passed && yard.booked, "{yard:?}");
    assert_eq!(yard.opened, gm_core::build::opens::SECOND);
    assert_eq!(yard.unlocked.len(), 1, "{yard:?}");
    // (The owner's scale of 2026-12-24, ECONOMY.md 12.1: the Yard pays 1 silver and a new
    // character has no purse; they were 30 and 20.)
    assert_eq!(yard.paid, Some((1, 0, false)));
    assert_eq!(report.coin, 1, "the Yard's pay, a newcomer's first silver");
}

/// A pass's report (START.md 5), to a hub that says what the test tells it to: what the
/// zone makes of an error, of a lost answer and of a pass that really was the second.
mod reports {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use gm_core::build::Reward;
    use gm_hub::protocol::{HUB_PREAMBLE, HubError, TrialPass};

    use super::*;

    /// What the hub does with a `Trial`: the answer, or none (the stream breaks off).
    type Script = Vec<Option<HubResponse>>;

    fn passed(first: bool, age_ms: u64) -> Option<HubResponse> {
        Some(HubResponse::Passed(TrialPass {
            first,
            paid: PAID,
            age_ms,
            coin_went_to: None,
            gear: None,
            waits_for: None,
        }))
    }

    const PAID: Reward = Reward {
        coin: 2,
        kits: 3,
        ammo: false,
    };

    /// A zone's link to a hub that follows `script`, and how many reports it has had.
    async fn link(script: Script) -> (Arc<HubLink>, Arc<Mutex<u32>>) {
        let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
        let cert = identity.cert_der().to_vec();
        let endpoint = quinn::Endpoint::server(
            hub_server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let addr = endpoint.local_addr().unwrap();
        let had = Arc::new(Mutex::new(0));
        let count = had.clone();
        tokio::spawn(async move {
            let mut script = VecDeque::from(script);
            let conn = endpoint.accept().await.unwrap().await.unwrap();
            while let Ok((mut send, mut recv)) = conn.accept_bi().await {
                control::recv_frame(&mut recv).await.unwrap();
                let asked = control::recv_any(&mut recv).await.unwrap().unwrap();
                let answer = match asked {
                    HubRequest::ZoneHello { .. } => Some(HubResponse::Registered {
                        public_key: HubKey::generate().public_key(),
                    }),
                    HubRequest::Trial { .. } => {
                        *count.lock().unwrap() += 1;
                        script.pop_front().expect("no report was expected")
                    }
                    other => panic!("{other:?}"),
                };
                let Some(answer) = answer else {
                    send.reset(0u32.into()).unwrap();
                    continue;
                };
                send.write_all(&HUB_PREAMBLE).await.unwrap();
                control::send_any(&mut send, &answer).await.unwrap();
                send.finish().unwrap();
            }
        });
        let link = HubLink::connect(HubLinkConfig {
            addr,
            cert_der: cert,
            zone: "dungeon".into(),
            secret: SECRET.into(),
            map: "dungeon".into(),
            map_hash: 0,
            public_addr: "127.0.0.1:9".parse().unwrap(),
            zone_cert_der: vec![1],
            web: None,
            min_trust: 0,
            requires: Vec::new(),
            max_players: 1,
        })
        .await
        .expect("the zone registers");
        (link, had)
    }

    async fn report(link: &HubLink) -> Result<(bool, Reward), String> {
        let pass = link.trial(1, "hall".into(), 90).await?;
        Ok((pass.first, pass.paid))
    }

    /// One error of the hub's database, and one moment without a free connection, do not
    /// lose a pass: the report is made again, as it is to a hub that was busy.
    #[tokio::test]
    async fn a_pass_is_reported_again_after_the_hub_s_own_error() {
        let broke = || Some(HubResponse::Err(HubError::Internal));
        let (link, had) = link(vec![broke(), broke(), passed(true, 0)]).await;
        assert_eq!(report(&link).await, Ok((true, PAID)));
        assert_eq!(*had.lock().unwrap(), 3);
    }

    /// What will not change by asking again is not asked again.
    #[tokio::test]
    async fn a_refused_pass_is_reported_once() {
        let (link, had) = link(vec![Some(HubResponse::Err(HubError::Unauthorized))]).await;
        assert!(report(&link).await.is_err());
        assert_eq!(*had.lock().unwrap(), 1);
    }

    /// The hub wrote the pass and its answer was lost: the report made again finds the row
    /// it wrote itself a moment ago, and the card says the first pass and what it paid. A
    /// row older than the report is another pass's: not the first, and nothing paid.
    #[tokio::test]
    async fn a_report_whose_answer_was_lost_is_still_the_first_pass() {
        let hour = 3_600_000;
        let (link, had) = link(vec![None, passed(false, 200), passed(false, hour)]).await;
        assert_eq!(report(&link).await, Ok((true, PAID)));
        assert_eq!(*had.lock().unwrap(), 2);
        assert_eq!(report(&link).await, Ok((false, Reward::default())));
    }
}
