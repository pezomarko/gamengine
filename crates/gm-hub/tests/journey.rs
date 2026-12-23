//! The journey over the hub protocol (START.md 5): what a summary and a zone's reading say
//! of where a character stands, the rite as a trial no zone reports, the Warden's fall
//! that is still the rite until the bind is built, the requests that are not built yet,
//! and what migration 0022 made of the characters of before. Needs
//! `GM_TEST_DATABASE_URL`; without it the tests are skipped.

use std::path::Path;

use gm_core::build::ContentPack;
use gm_core::tick::TickRate;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, CharacterState, CharacterSummary, GearReading, HubError,
    HubRequest, HubResponse, Journey, SessionId, ZoneEconOp,
};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_net::control::{ARRIVAL, RITE, WARDEN};
use gm_net::transport::{Identity, hub_server_config};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "journey-test-secret";

/// The tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Stand {
    db: Db,
    addr: std::net::SocketAddr,
    cert: Vec<u8>,
    content: ContentPack,
}

/// A wiped database and a hub on it; `None` without `GM_TEST_DATABASE_URL`.
async fn stand_up() -> Option<Stand> {
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return None;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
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
        econ_per_second: 1000.0,
        party_sweep: std::time::Duration::from_millis(300),
        party_away: std::time::Duration::from_secs(2),
        items,
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-journey-{}", std::process::id())),
        ingest: gm_hub::IngestMode::InProcess(gm_ingest::in_process),
        ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
        start_zone: None,
        blurbs: Vec::new(),
    };
    tokio::spawn(gm_hub::run(
        cfg,
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    Some(Stand {
        db,
        addr,
        cert,
        content,
    })
}

/// A zone of `map`, registered under its map's name.
async fn zone(stand: &Stand, map: &str) -> HubClient {
    let client = HubClient::connect_with_cert(stand.addr, stand.cert.clone())
        .await
        .unwrap();
    let r = client
        .request(&HubRequest::ZoneHello {
            secret: SECRET.into(),
            zone: map.into(),
            map: map.into(),
            map_hash: 0,
            addr: "127.0.0.1:9".parse().unwrap(),
            cert_der: vec![1, 2, 3],
            web: None,
            min_trust: 0,
            requires: Vec::new(),
            max_players: 64,
        })
        .await
        .unwrap();
    assert!(matches!(r, HubResponse::Registered { .. }), "{r:?}");
    client
}

/// An account and a character of the body `body`, made as the creation screen will make
/// it (START.md 3): the body's suggested spread, element and mode.
async fn newcomer(
    stand: &Stand,
    name: &str,
    body: &str,
) -> (HubClient, SessionId, CharacterSummary) {
    let client = HubClient::connect_with_cert(stand.addr, stand.cert.clone())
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
    let def = stand
        .content
        .bodies
        .iter()
        .find(|b| b.key == body)
        .expect("the body ships");
    let HubResponse::Character(c) = client
        .request(&HubRequest::CreateCharacter {
            session,
            name: name.into(),
            build: BuildChoice::Body(BodyChoice {
                body: body.into(),
                mode: def.mode,
                attributes: def.suggested,
                aspects: def.element.map_or(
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
    (client, session, c)
}

/// Enter `zone_id` and have the zone claim the character: the claim's state and reading.
async fn enter(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
    zone_conn: &HubClient,
    zone_id: &str,
) -> (CharacterState, GearReading) {
    let HubResponse::Ticket(ticket) = client
        .request(&HubRequest::Enter {
            session,
            character,
            zone: zone_id.into(),
        })
        .await
        .unwrap()
    else {
        panic!("enter")
    };
    match zone_conn
        .request(&HubRequest::Claim {
            token: ticket.token,
        })
        .await
        .unwrap()
    {
        HubResponse::Claimed { state, gear, .. } => (state, gear),
        other => panic!("claim: {other:?}"),
    }
}

async fn leave(zone_conn: &HubClient, character: CharacterId, state: &CharacterState) {
    let saved = zone_conn
        .request(&HubRequest::Save {
            character,
            state: state.clone(),
            leaving: true,
        })
        .await
        .unwrap();
    assert_eq!(saved, HubResponse::Ok);
}

async fn pass(zone_conn: &HubClient, character: CharacterId, trial: &str) -> Result<(), HubError> {
    match zone_conn
        .request(&HubRequest::Trial {
            character,
            trial: trial.into(),
            secs: 42,
        })
        .await
    {
        Ok(HubResponse::Ok) => Ok(()),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

async fn summary(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
) -> CharacterSummary {
    match client
        .request(&HubRequest::Characters { session })
        .await
        .unwrap()
    {
        HubResponse::Characters(list) => list.into_iter().find(|c| c.id == character).unwrap(),
        other => panic!("characters: {other:?}"),
    }
}

fn keys(passed: &[&str]) -> Vec<String> {
    passed.iter().map(|k| k.to_string()).collect()
}

/// START.md 5: the hub's summary of a character says where it stands, and a zone's
/// report of a step moves it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_summary_carries_the_journey() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let (client, session, vesna) = newcomer(&stand, "Vesna", "elder").await;
    // A new character has passed nothing and is unbound: it stands at the Arrival.
    assert_eq!(vesna.journey, Journey::default());
    assert_eq!(
        stand
            .content
            .current_stage(&vesna.journey.passed)
            .unwrap()
            .1
            .key,
        "arrival"
    );
    let (_, reading) = enter(&client, session, vesna.id, &town, "town").await;
    assert_eq!(reading.journey, Journey::default());
    // Its first blow and the sparring master, as the town reports them.
    pass(&town, vesna.id, ARRIVAL).await.unwrap();
    pass(&town, vesna.id, "yard").await.unwrap();
    let now = summary(&client, session, vesna.id).await;
    assert_eq!(now.journey.passed, keys(&[ARRIVAL, "yard"]));
    assert!(!now.journey.bound);
    assert_eq!(
        stand
            .content
            .current_stage(&now.journey.passed)
            .unwrap()
            .1
            .key,
        "gate"
    );
    // A step of another map is not the town's to report; the rite is nobody's.
    assert!(matches!(
        pass(&town, vesna.id, "gate").await,
        Err(HubError::Invalid(_))
    ));
    assert_eq!(
        pass(&town, vesna.id, RITE).await,
        Err(HubError::Invalid(gm_hub::words::RITE_IS_AN_ACT.into()))
    );
    assert!(!summary(&client, session, vesna.id).await.journey.bound);
}

/// START.md 5: the reading a zone is given carries the journey; and, until the bind is
/// built, the Warden's fall is the rite: the character is bound by it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_carries_the_journey() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session, c) = newcomer(&stand, "Bran", "soldier").await;
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    pass(&town, c.id, "yard").await.unwrap();
    leave(&town, c.id, &state).await;
    let (state, reading) = enter(&client, session, c.id, &dungeon, "dungeon").await;
    assert_eq!(reading.journey.passed, keys(&["yard"]));
    assert!(!reading.journey.bound && !reading.journey.rite_pending());
    // The second move is earned; the rest of the ladder is not (SKILLS.md 5).
    assert_eq!(
        reading.locked,
        gm_core::build::locked::TRICK | gm_core::build::locked::SPELL
    );
    for step in ["gate", "hall", "antechamber"] {
        pass(&dungeon, c.id, step).await.unwrap();
    }
    pass(&dungeon, c.id, WARDEN).await.unwrap();
    leave(&dungeon, c.id, &state).await;
    let (_, reading) = enter(&client, session, c.id, &dungeon, "dungeon").await;
    assert_eq!(
        reading.journey.passed,
        keys(&["antechamber", "gate", "hall", RITE, WARDEN, "yard"])
    );
    assert!(reading.journey.bound, "the Warden's fall is still the rite");
    assert_eq!(reading.locked, 0);
    assert!(summary(&client, session, c.id).await.journey.bound);
}

/// The requests of the journey that are on the wire and not built yet are refused in
/// words, to the zone that holds the character and to no other.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_not_built_yet_is_refused_in_words() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session, c) = newcomer(&stand, "Mira", "huntress").await;
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    let not_built = HubError::Invalid(gm_hub::words::NOT_BUILT.into());
    let refused = |r: Result<HubResponse, HubClientError>| match r {
        Err(HubClientError::Refused(e)) => e,
        other => panic!("unexpected {other:?}"),
    };
    let set = HubRequest::SetBuild {
        character: c.id,
        build: state.build.clone(),
    };
    assert_eq!(refused(town.request(&set).await), not_built);
    assert_eq!(refused(dungeon.request(&set).await), HubError::Unauthorized);
    for op in [
        ZoneEconOp::RiteView { character: c.id },
        ZoneEconOp::Bind {
            character: c.id,
            item: None,
        },
    ] {
        assert_eq!(
            refused(town.request(&HubRequest::ZoneEcon(op.clone())).await),
            not_built
        );
        assert_eq!(
            refused(dungeon.request(&HubRequest::ZoneEcon(op)).await),
            HubError::Unauthorized
        );
    }
    // The build a zone saves is still the character's, as before the journey.
    assert_eq!(summary(&client, session, c.id).await.build, state.build);
}

/// Migration 0022 on the characters of before: whoever passed the rite of before (the
/// Warden's fall) is bound and has the steps behind it; whoever has played has landed
/// its first blow; a bound character is marked as past the starter kit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_migration_binds_who_passed_the_rite_of_before() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let (client, session, old) = newcomer(&stand, "Oldtimer", "brute").await;
    let (_, _, played) = newcomer(&stand, "Played", "thief").await;
    let (_, _, fresh) = newcomer(&stand, "Fresh", "whelp").await;
    let pool = stand.db.pool();
    // The world of before: the ladder's steps and the rite on one, play time on two.
    for trial in ["yard", "gate", "hall", RITE] {
        sqlx::query(
            "insert into trials (character_id, trial, zone, secs) values ($1, $2, 'dungeon', 7)",
        )
        .bind(old.id)
        .bind(trial)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query("update characters set play_seconds = 600 where id = any($1)")
        .bind(vec![old.id, played.id])
        .execute(pool)
        .await
        .unwrap();
    // The migration's statements again, but for the columns it added (they are there).
    let sql = include_str!("../migrations/0022_journey.sql");
    let statements: Vec<String> = sql
        .split(';')
        .map(|s| {
            s.lines()
                .filter(|l| !l.trim_start().starts_with("--"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|s| !s.trim().is_empty() && !s.trim_start().starts_with("alter"))
        .collect();
    assert_eq!(statements.len(), 3, "{statements:?}");
    for s in &statements {
        sqlx::query(sqlx::AssertSqlSafe(s.clone()))
            .execute(pool)
            .await
            .unwrap();
    }
    let old = summary(&client, session, old.id).await;
    assert!(old.journey.bound);
    assert_eq!(
        old.journey.passed,
        keys(&["antechamber", ARRIVAL, "gate", "hall", RITE, WARDEN, "yard"])
    );
    assert!(stand.content.current_stage(&old.journey.passed).is_none());
    assert!(
        row(&stand.db, old.id).await.2,
        "a bound character is past the starter kit"
    );
    assert_eq!(
        row(&stand.db, played.id).await,
        (keys(&[ARRIVAL]), false, false)
    );
    assert_eq!(row(&stand.db, fresh.id).await, (Vec::new(), false, false));
}

/// CLIENT.md 7: the creation screen asks whether a name is free before it creates, in
/// the players' messages; the answer is what `CreateCharacter` would say, as a fact; and
/// an account asks about a name a second, not about a dictionary.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_name_is_asked_about_before_it_is_taken() {
    use gm_hub::names::NameFault;
    use gm_hub::player::{PlayerRequest, PlayerResponse};
    use gm_hub::protocol::NameAnswer;
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let (client, session, _) = newcomer(&stand, "Željko", "soldier").await;
    let ask = |name: &str| {
        let req = PlayerRequest::NameFree {
            session,
            name: name.to_string(),
        };
        let client = &client;
        async move {
            match client.player(&req).await {
                Ok(PlayerResponse::Name(answer)) => Ok(answer),
                Err(HubClientError::Refused(e)) => Err(e),
                other => panic!("unexpected {other:?}"),
            }
        }
    };
    assert_eq!(
        ask("  Aldric ").await,
        Ok(NameAnswer::Free),
        "trimmed, as at creation"
    );
    // The name itself, another case of it, and one that reads as it at a glance.
    for taken in ["Željko", "željko", "Zeljko", "ZELJK0"] {
        assert_eq!(ask(taken).await, Ok(NameAnswer::Taken), "{taken}");
    }
    assert_eq!(ask("A").await, Ok(NameAnswer::Invalid(NameFault::TooShort)));
    assert_eq!(
        ask("9lives").await,
        Ok(NameAnswer::Invalid(NameFault::FirstLetter))
    );
    // Seven asked; one more is in hand, and then the account waits.
    assert_eq!(
        ask("GM Bob").await,
        Ok(NameAnswer::Invalid(NameFault::Reserved))
    );
    assert_eq!(ask("Aldric").await, Err(HubError::Busy));
    assert_eq!(ask("Aldric").await, Err(HubError::Busy));
    // What it says is what creation does: the taken name is refused, the free one made.
    let create = |name: &str| HubRequest::CreateCharacter {
        session,
        name: name.into(),
        build: BuildChoice::Preset("blade".into()),
    };
    assert!(matches!(
        client.request(&create("Zeljko")).await,
        Err(HubClientError::Refused(HubError::Taken))
    ));
    assert!(matches!(
        client.request(&create("Aldric")).await,
        Ok(HubResponse::Character(_))
    ));
    // A second later the account may ask again, and the name is gone.
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    assert_eq!(ask("aldric").await, Ok(NameAnswer::Taken));
    // Nobody asks without a session.
    let stranger = PlayerRequest::NameFree {
        session: SessionId([7; 16]),
        name: "Aldric".into(),
    };
    assert!(matches!(
        client.player(&stranger).await,
        Err(HubClientError::Refused(HubError::Unauthorized))
    ));
}

/// A character's row: the trials it passed, whether it is bound, and whether the
/// starter kit is marked as given.
async fn row(db: &Db, id: CharacterId) -> (Vec<String>, bool, bool) {
    let r = db.character(id).await.unwrap().unwrap();
    let served: bool =
        sqlx::query_scalar("select starter_at is not null from characters where id = $1")
            .bind(id)
            .fetch_one(db.pool())
            .await
            .unwrap();
    let bound = r.bound();
    (r.passed, bound, served)
}
