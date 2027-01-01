//! The journey over the hub protocol (START.md 5): what a summary and a zone's reading say
//! of where a character stands, the rite as a trial no zone reports, the Warden's fall
//! that binds nobody, and what migrations 0022 and 0023 made of the characters of before
//! (the rite itself: `tests/rite.rs`). Needs
//! `GM_TEST_DATABASE_URL`; without it the tests are skipped.

mod bots;

use std::path::Path;

use gm_core::build::{Build, ContentPack};
use gm_core::matrix::{Aspects, Element};
use gm_core::tick::TickRate;
use gm_core::vocab::Mode;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, CharacterState, CharacterSummary, EconOp, GearReading,
    HubError, HubRequest, HubResponse, Journey, SessionId, TrialPass, ZoneEconOp,
};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_net::control::{ARRIVAL, RITE, WARDEN};
use gm_net::transport::{Identity, hub_server_config};
use gm_words::{W, w};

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
    let url = bots::database_url()?;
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
        accounts_per_day: 1000,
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
    zone_asking(stand, map, &[]).await
}

/// The same, open to who passed any one of `requires` (COMPANIONS.md 11).
async fn zone_asking(stand: &Stand, map: &str, requires: &[&str]) -> HubClient {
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
            requires: requires.iter().map(|r| r.to_string()).collect(),
            max_players: 64,
        })
        .await
        .unwrap();
    assert!(matches!(r, HubResponse::Registered { .. }), "{r:?}");
    bots::beats(&client);
    client
}

/// What the hub answers a character that asks to enter `zone_id`: a ticket, or why not.
async fn knock(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
    zone_id: &str,
) -> Result<(), HubError> {
    let enter = HubRequest::Enter {
        session,
        character,
        zone: zone_id.into(),
    };
    match client.request(&enter).await {
        Ok(HubResponse::Ticket(_)) => Ok(()),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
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

/// A zone reports a pass: what the hub made of it.
async fn pass(
    zone_conn: &HubClient,
    character: CharacterId,
    trial: &str,
) -> Result<TrialPass, HubError> {
    match zone_conn
        .request(&HubRequest::Trial {
            character,
            trial: trial.into(),
            secs: 42,
        })
        .await
    {
        Ok(HubResponse::Passed(pass)) => Ok(pass),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

/// The silver a character carries.
async fn silver(stand: &Stand, character: CharacterId) -> i64 {
    sqlx::query_scalar(
        "select coalesce(sum(coin), 0)::bigint from holders \
         where kind = 'character' and character_id = $1",
    )
    .bind(character)
    .fetch_one(stand.db.pool())
    .await
    .unwrap()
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

/// START.md 5, "Toma's questions, the contract" (CONTENT.md 3.5, TB-219): a question's
/// answer is a zone's report of its key, which the pack carries as an act of its map, and the
/// hub writes it as it writes a trial's pass, with the code that was there: a zone of the
/// question's map is heard and another map's is not; it waits for no stage, pays nothing and
/// moves no step of the journey; reported twice it is written once. (What opens a question,
/// and whether a deed was one, is the zone's to judge: the hub takes the Second move's answer
/// before the Yard as it takes any act.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_question_s_answer_is_written_as_a_trial_s_pass_and_pays_nothing() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let (client, session, ana) = newcomer(&stand, "Ana", "soldier").await;
    enter(&client, session, ana.id, &town, "town").await;
    let coin = silver(&stand, ana.id).await;
    // The Weapon skill's question is answered in the Dungeon, not in the town.
    assert!(matches!(
        pass(&town, ana.id, "toma_weapon").await,
        Err(HubError::Invalid(_))
    ));
    // The Attack's, before even the first blow: on the books, first, nothing paid.
    let first = pass(&town, ana.id, "toma_attack").await.unwrap();
    assert!(first.first);
    assert_eq!(first.waits_for, None);
    assert_eq!(first.paid, gm_core::build::Reward::default());
    assert_eq!(first.coin_went_to, None);
    let again = pass(&town, ana.id, "toma_attack").await.unwrap();
    assert!(!again.first);
    assert_eq!(again.paid, gm_core::build::Reward::default());
    pass(&town, ana.id, "toma_second").await.unwrap();
    assert_eq!(silver(&stand, ana.id).await, coin);
    let now = summary(&client, session, ana.id).await;
    assert_eq!(now.journey.passed, keys(&["toma_attack", "toma_second"]));
    // The journey's steps are where they were: the first stage is still the Arrival.
    assert_eq!(
        stand
            .content
            .current_stage(&now.journey.passed)
            .unwrap()
            .1
            .key,
        "arrival"
    );
    pass(&town, ana.id, ARRIVAL).await.unwrap();
    let after = summary(&client, session, ana.id).await;
    assert_eq!(
        stand
            .content
            .current_stage(&after.journey.passed)
            .unwrap()
            .1
            .key,
        "yard"
    );
}

/// START.md 5: the reading a zone is given carries the journey. START.md 3.2: the
/// Warden's fall binds nobody (it did for a day, unasked): the character that felled him
/// is not bound, the rite is pending, its build is still its own to change, and the
/// arena, which asks for the rite alone, stays shut to it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_carries_the_journey() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    // The arena as the stack runs it (play.sh): for the bound.
    let _arena = zone_asking(&stand, "arena", &[RITE]).await;
    let (client, session, c) = newcomer(&stand, "Bran", "soldier").await;
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    let purse = silver(&stand, c.id).await;
    // The Yard pays its silver at the first pass, and at no other (START.md 5: one, at the
    // owner's scale of 2026-12-24, ECONOMY.md 12; it was 30). The
    // answer says so, and carries the reading after it to the zone that reported:
    // the second move open, the journey moved, in that order behind the verdict.
    let yard = pass(&town, c.id, "yard").await.unwrap();
    assert!(yard.first);
    assert_eq!(yard.paid.coin, 1);
    let after = yard.gear.expect("the reading after a stage's pass");
    assert_eq!(after.journey.passed, keys(&["yard"]));
    assert_eq!(after.locked, gm_core::build::locked::SPELL);
    assert_eq!(silver(&stand, c.id).await, purse + 1);
    // The same report again (an answer that was lost on its way): nothing more, and the
    // hub says what the first one paid and that it was a moment ago.
    let again = pass(&town, c.id, "yard").await.unwrap();
    assert!(!again.first);
    assert_eq!((yard.age_ms, again.paid), (0, yard.paid));
    assert!((1..60_000).contains(&again.age_ms), "{} ms", again.age_ms);
    assert_eq!(silver(&stand, c.id).await, purse + 1);
    leave(&town, c.id, &state).await;
    // It left in the moment of a pass: the town's report is still taken (it was there
    // last), another zone's is not, and nobody is told a reading.
    let late = pass(&town, c.id, ARRIVAL).await.unwrap();
    assert!(late.first && late.gear.is_none());
    assert_eq!(
        pass(&dungeon, c.id, "gate").await,
        Err(HubError::Unauthorized)
    );
    assert_eq!(
        knock(&client, session, c.id, "arena").await,
        Err(HubError::Locked(RITE.into()))
    );
    let (state, reading) = enter(&client, session, c.id, &dungeon, "dungeon").await;
    assert_eq!(reading.journey.passed, keys(&[ARRIVAL, "yard"]));
    assert!(!reading.journey.bound && !reading.journey.rite_pending());
    // The second move is earned; the weapon's spell is the Gate's (SKILLS.md 5).
    assert_eq!(reading.locked, gm_core::build::locked::SPELL);
    for step in ["gate", "hall", "antechamber"] {
        pass(&dungeon, c.id, step).await.unwrap();
    }
    pass(&dungeon, c.id, WARDEN).await.unwrap();
    // Still its own to change, there and then (MATRIX.md 25).
    let mut wanted = state.build.clone();
    wanted.attributes.str_ -= 1;
    wanted.attributes.spr += 1;
    let after = set_build(&dungeon, c.id, &wanted).await.unwrap();
    assert!(!after.journey.bound && after.journey.rite_pending());
    let state = CharacterState {
        build: wanted.clone(),
        ..state
    };
    leave(&dungeon, c.id, &state).await;
    let (state, reading) = enter(&client, session, c.id, &dungeon, "dungeon").await;
    assert_eq!(
        reading.journey.passed,
        keys(&["antechamber", ARRIVAL, "gate", "hall", WARDEN, "yard"])
    );
    assert!(!reading.journey.bound, "the Warden's fall binds nobody");
    assert!(reading.journey.rite_pending());
    assert_eq!(reading.locked, 0);
    assert_eq!(state.build.attributes, wanted.attributes);
    let listed = summary(&client, session, c.id).await;
    assert!(!listed.journey.bound && listed.journey.rite_pending());
    // The Warden's fall does not open the arena: the rite does (tests/rite.rs), and the
    // refusal names the one trial as before.
    leave(&dungeon, c.id, &state).await;
    assert_eq!(
        knock(&client, session, c.id, "arena").await,
        Err(HubError::Locked(RITE.into()))
    );
    assert_eq!(
        HubError::Locked(RITE.into()).to_string(),
        "locked: pass one of rite first"
    );
}

/// E-01 of the review of 2026-12-24, over the wire: a character made a moment ago hires
/// another account's avatar at everything it owns. Refused in words, the purse whole, and
/// nothing hired; past the Yard the same request goes through.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_character_just_made_sends_its_coin_to_nobody() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let (owner, owners, avatar) = newcomer(&stand, "Ana", "elder").await;
    let ask = |session, character, op| HubRequest::Econ {
        session,
        character,
        op,
    };
    let list = ask(owners, avatar.id, EconOp::HireList { price: 2 });
    assert!(
        owner.request(&list).await.is_ok(),
        "to be hired is no giving"
    );
    let (client, session, c) = newcomer(&stand, "Bran", "soldier").await;
    gm_hub::economy::Economy::new(stand.db.pool().clone())
        .grant_coin(c.id, 2, 0)
        .await
        .unwrap();
    let (purse, earned) = (silver(&stand, c.id).await, silver(&stand, avatar.id).await);
    let hire = ask(
        session,
        c.id,
        EconOp::Hire {
            avatar: avatar.id,
            price: 2,
        },
    );
    match client.request(&hire).await {
        Err(HubClientError::Refused(HubError::Invalid(why))) => assert_eq!(
            why,
            "That opens after the Yard. Beat the Sparring Master there first."
        ),
        other => panic!("a purse left its character: {other:?}"),
    }
    assert_eq!(silver(&stand, c.id).await, purse);
    assert_eq!(silver(&stand, avatar.id).await, earned);

    enter(&client, session, c.id, &town, "town").await;
    pass(&town, c.id, "yard").await.unwrap();
    assert!(client.request(&hire).await.is_ok());
}

/// ECONOMY.md 12.1, the owner's scale of 2026-12-24 ("20 silver should be a lot in game,
/// rewards should be more like 1-2 silver"): what a newcomer's purse holds after each
/// stage of a first journey walked alone, over the hub's protocol and from the shipped
/// content: nothing at creation, 1 after the Yard, 3 after the Hall, 5 once the Warden's
/// drop is paid; no single payment above 2; and nothing made that the books do not name.
/// **Nothing is given for making a character**: its ledger shows no coin before its
/// first pass that pays (an account makes ten characters for nothing; a purse at
/// creation is coin for clicking).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_first_journey_leaves_five_silver_and_none_of_it_before_a_fight() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session, c) = newcomer(&stand, "Mira", "huntress").await;
    // Every payment the character was ever made, by the ledger.
    let paid_so_far = || async {
        sqlx::query_scalar::<_, i64>(
            "select count(*) from coin_ledger l join holders h on h.id = l.to_holder \
             where h.character_id = $1",
        )
        .bind(c.id)
        .fetch_one(stand.db.pool())
        .await
        .unwrap()
    };
    let mut purse = vec![("creation", silver(&stand, c.id).await)];
    assert_eq!(paid_so_far().await, 0, "coin for making a character");
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    assert_eq!(paid_so_far().await, 0, "coin for entering the town");
    pass(&town, c.id, ARRIVAL).await.unwrap();
    purse.push((ARRIVAL, silver(&stand, c.id).await));
    assert_eq!(paid_so_far().await, 0, "coin before the first fight won");
    pass(&town, c.id, "yard").await.unwrap();
    purse.push(("yard", silver(&stand, c.id).await));
    leave(&town, c.id, &state).await;
    enter(&client, session, c.id, &dungeon, "dungeon").await;
    for step in ["gate", "hall", "antechamber", WARDEN] {
        pass(&dungeon, c.id, step).await.unwrap();
        purse.push((step, silver(&stand, c.id).await));
    }
    // The Warden's drop, as the dungeon reports the kill of one who felled him with the
    // lent squad: the creature's whole coin to the one person (COMPANIONS.md 10).
    let warden = &stand.content.creature("warden").expect("the Warden").1;
    let coin = i64::from(warden.loot.as_ref().expect("his loot").coin);
    let kill = ZoneEconOp::GrantKill {
        reference: 1,
        components: Vec::new(),
        coin: vec![(c.id, coin)],
    };
    let paid = dungeon.request(&HubRequest::ZoneEcon(kill)).await;
    assert!(matches!(paid, Ok(HubResponse::Econ(_))), "{paid:?}");
    purse.push(("the Warden's drop", silver(&stand, c.id).await));
    assert_eq!(
        purse,
        [
            ("creation", 0),
            (ARRIVAL, 0),
            ("yard", 1),
            ("gate", 1),
            ("hall", 3),
            ("antechamber", 3),
            (WARDEN, 3),
            ("the Warden's drop", 5),
        ]
    );
    // On the books: three payments out of the source and their reasons, none above two
    // silver, five made in all and nothing burned.
    let ledger: Vec<(String, i64)> = sqlx::query_as(
        "select l.reason, l.amount from coin_ledger l join holders h on h.id = l.from_holder \
         where h.kind = 'source' order by l.id",
    )
    .fetch_all(stand.db.pool())
    .await
    .unwrap();
    let ledger: Vec<(&str, i64)> = ledger.iter().map(|(r, a)| (r.as_str(), *a)).collect();
    assert_eq!(ledger, [("journey", 1), ("journey", 2), ("drop", 2)]);
    let econ = gm_hub::economy::Economy::new(stand.db.pool().clone());
    assert_eq!(econ.audit().await.unwrap(), 0);
    let supply = econ.supply().await.unwrap();
    assert_eq!((supply.created, supply.burned), (5, 0));
}

/// ECONOMY.md 12.2, the price ladder (the owner, 2026-12-25: "2-5s for a run + health kit
/// sounds ok"): what a run of the dungeon gives beside its coin, and what a first
/// journey's five silver are for. Over the hub's protocol, from the shipped content, the
/// kill reported as a dungeon reports it: his three parts, a bandage for everybody he
/// pays, his coin. The five silver are the forging of those three parts; the bandage is
/// one a kill, onto the stack carried, never past its cap and never onto the ground; and
/// a kill reported twice gives nothing twice.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_pays_a_bandage_and_the_first_five_silver_forge_what_the_warden_left() {
    use gm_hub::protocol::{EconReply, ItemSummary};
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session, c) = newcomer(&stand, "Vesna", "soldier").await;
    let bag = || async {
        let asked = HubRequest::Econ {
            session,
            character: c.id,
            op: EconOp::Inventory,
        };
        match client.request(&asked).await {
            Ok(HubResponse::Econ(EconReply::Holder { coin, items })) => (coin, items),
            other => panic!("the inventory: {other:?}"),
        }
    };
    let kits = |bag: &[ItemSummary]| bag.iter().find(|i| i.template == "kit").map(|i| i.quantity);
    let loose = |bag: &[ItemSummary]| -> Vec<(i64, String)> {
        let parts = bag.iter().filter(|i| i.template == "component");
        parts.map(|i| (i.id, i.components[0].1.clone())).collect()
    };
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    pass(&town, c.id, ARRIVAL).await.unwrap();
    pass(&town, c.id, "yard").await.unwrap();
    leave(&town, c.id, &state).await;
    enter(&client, session, c.id, &dungeon, "dungeon").await;
    for step in ["gate", "hall", "antechamber", WARDEN] {
        pass(&dungeon, c.id, step).await.unwrap();
    }
    let start = u32::from(stand.content.start.kits);
    let (coin, carried) = bag().await;
    assert_eq!((coin, kits(&carried)), (3, Some(start)), "before the drop");

    // The kill, as the dungeon reports it for one who felled him with the lent squad.
    let loot = stand.content.creature("warden").expect("the Warden").1;
    let loot = loot.loot.as_ref().expect("his loot");
    assert_eq!(loot.each, ["kit"], "a run pays a bandage: creatures.toml");
    let kill = |reference: i64| {
        let dropped = loot.standard.iter().chain(&loot.each);
        HubRequest::ZoneEcon(ZoneEconOp::GrantKill {
            reference,
            components: dropped.map(|m| (c.id, m.clone())).collect(),
            coin: vec![(c.id, i64::from(loot.coin))],
        })
    };
    match dungeon.request(&kill(1)).await {
        Ok(HubResponse::Econ(EconReply::Ids(ids))) => assert_eq!(ids.len(), 3, "the parts"),
        other => panic!("the kill: {other:?}"),
    }
    let (coin, carried) = bag().await;
    assert_eq!(coin, 5, "a first journey's purse");
    assert_eq!(kits(&carried), Some(start + 1), "one bandage a kill");
    let parts = loose(&carried);
    let named: Vec<&str> = parts.iter().map(|(_, m)| m.as_str()).collect();
    assert_eq!(named, ["core/iron", "frame/ash", "catalyst/basalt"]);
    // Reported again (the answer was lost): paid once.
    let again = dungeon.request(&kill(1)).await;
    assert!(
        matches!(again, Ok(HubResponse::Econ(EconReply::Done))),
        "{again:?}"
    );
    let (coin, carried) = bag().await;
    assert_eq!((coin, kits(&carried)), (5, Some(start + 1)));

    // What the five silver are for: the forging of what he left, 85 of 250.
    let fee = items
        .craft_fee("sword", named.iter().copied())
        .expect("a craft");
    assert_eq!(
        fee, coin,
        "the forging of the Warden's parts is a first journey's purse"
    );
    let forge = HubRequest::ZoneEcon(ZoneEconOp::Forge {
        character: c.id,
        template: "sword".into(),
        components: parts.iter().map(|(id, _)| *id).collect(),
        fee,
    });
    let forged = dungeon.request(&forge).await;
    assert!(
        matches!(forged, Ok(HubResponse::Econ(EconReply::Id(_)))),
        "{forged:?}"
    );
    let (coin, carried) = bag().await;
    assert_eq!(coin, 0);
    let made = carried.iter().filter(|i| i.template == "sword");
    let best = made.map(|i| i.edge.iter().sum::<u16>()).max();
    assert!(
        best.is_some_and(|edge| edge > 60),
        "the new sword: {best:?}"
    );

    // Every later run: two silver and a bandage, up to the five one carries and no
    // further; none of it lies on the ground.
    let cap = items.stack("kit").expect("a stack").0;
    for run in 2..=4 {
        let paid = dungeon.request(&kill(run)).await;
        assert!(
            matches!(paid, Ok(HubResponse::Econ(EconReply::Ids(_)))),
            "{paid:?}"
        );
        let (coin, carried) = bag().await;
        assert_eq!(coin, 2 * (run - 1), "run {run}");
        let want = (start + run as u32).min(cap);
        assert_eq!(kits(&carried), Some(want), "run {run}");
    }
    let on_the_ground: i64 = sqlx::query_scalar(
        "select count(*) from items i join holders h on h.id = i.holder_id \
         where h.kind = 'ground' and i.template = 'kit'",
    )
    .fetch_one(stand.db.pool())
    .await
    .unwrap();
    assert_eq!(on_the_ground, 0);
    let econ = gm_hub::economy::Economy::new(stand.db.pool().clone());
    assert_eq!(econ.audit().await.unwrap(), 0);
    let supply = econ.supply().await.unwrap();
    assert_eq!(
        (supply.created, supply.burned, supply.circulating),
        (11, 5, 6)
    );
}

/// Migration 0023 (HUB.md 3.9): a `rite` the interim rule of 2026-12-23 wrote beside a
/// zone's `warden` goes, and its character is unbound; the rite of before 0022 (whose
/// `warden` is the migration's own row), the stack's bots' and an operator's stay. The
/// rows the migrations gave have no time, so a real one can be recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_migration_unbinds_who_the_warden_s_fall_bound() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let (client, session, old) = newcomer(&stand, "Oldtimer", "brute").await;
    let (_, _, caught) = newcomer(&stand, "Caught", "soldier").await;
    let (_, _, bot) = newcomer(&stand, "Duelist", "thief").await;
    let (_, _, tried) = newcomer(&stand, "Tried", "elder").await;
    let pool = stand.db.pool();
    let rows: [(CharacterId, &str, &str, i32); 14] = [
        // The rite of before 0022, taken in the dungeon; 0021's and 0022's own rows.
        (old.id, RITE, "dungeon", 131),
        (old.id, WARDEN, "journey", 0),
        (old.id, "antechamber", "journey", 0),
        (old.id, ARRIVAL, "journey", 0),
        (old.id, "yard", "ladder", 0),
        // The interim pair: the Warden reported by a zone, and the `rite` beside it.
        (caught.id, "yard", "town", 12),
        (caught.id, WARDEN, "dungeon", 140),
        (caught.id, RITE, "dungeon", 140),
        // A bot of the stack: the ladder and the rite by play.sh, no Warden.
        (bot.id, "yard", "play.sh", 0),
        (bot.id, RITE, "play.sh", 0),
        // An operator's `play.sh rite NAME FORM`, and the Warden felled afterwards; and
        // one more zone's report that is not the rite's.
        (tried.id, RITE, "play.sh", 0),
        (tried.id, WARDEN, "dungeon", 99),
        (tried.id, "gate", "dungeon", 30),
        (tried.id, "yard", "ladder", 0),
    ];
    for (character, trial, zone, secs) in rows {
        sqlx::query("insert into trials (character_id, trial, zone, secs) values ($1, $2, $3, $4)")
            .bind(character)
            .bind(trial)
            .bind(zone)
            .bind(secs)
            .execute(pool)
            .await
            .unwrap();
    }
    // The migration's statements again (all of them can be run twice).
    let sql = include_str!("../migrations/0023_no_silent_bind.sql");
    let statements: Vec<String> = sql
        .split(';')
        .map(|s| {
            s.lines()
                .filter(|l| !l.trim_start().starts_with("--"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|s| !s.trim().is_empty())
        .collect();
    assert_eq!(statements.len(), 3, "{statements:?}");
    for s in &statements {
        sqlx::query(sqlx::AssertSqlSafe(s.clone()))
            .execute(pool)
            .await
            .unwrap();
    }
    let trials = |id: CharacterId| {
        let db = stand.db.clone();
        async move { db.trials_of(id).await.unwrap() }
    };
    let times = |rows: &[(&str, u32)]| -> Vec<(String, u32)> {
        rows.iter().map(|(t, s)| (t.to_string(), *s)).collect()
    };
    // Only the interim row went.
    assert_eq!(
        trials(caught.id).await,
        times(&[(WARDEN, 140), ("yard", 12)])
    );
    assert_eq!(
        trials(old.id).await,
        times(&[
            ("antechamber", 0),
            (ARRIVAL, 0),
            (RITE, 131),
            (WARDEN, 0),
            ("yard", 0)
        ])
    );
    assert_eq!(trials(bot.id).await, times(&[(RITE, 0), ("yard", 0)]));
    assert_eq!(
        trials(tried.id).await,
        times(&[("gate", 30), (RITE, 0), (WARDEN, 99), ("yard", 0)])
    );
    assert!(summary(&client, session, old.id).await.journey.bound);
    // A row a migration gave takes a real time now; one a zone timed keeps the faster.
    let dungeon = "dungeon".to_string();
    stand
        .db
        .trial_pass(old.id, WARDEN, &dungeon, 88)
        .await
        .unwrap();
    stand
        .db
        .trial_pass(old.id, RITE, &dungeon, 500)
        .await
        .unwrap();
    let old_times = trials(old.id).await;
    assert!(
        old_times.contains(&(WARDEN.to_string(), 88)),
        "{old_times:?}"
    );
    assert!(
        old_times.contains(&(RITE.to_string(), 131)),
        "{old_times:?}"
    );
}

// ---------- bound and unbound (MATRIX.md 25, START.md 3.1) ----------

/// A zone asks the hub to change the build of a character playing in it.
async fn set_build(
    zone_conn: &HubClient,
    character: CharacterId,
    build: &Build,
) -> Result<GearReading, HubError> {
    let req = HubRequest::SetBuild {
        character,
        build: build.clone(),
    };
    match zone_conn.request(&req).await {
        Ok(HubResponse::Build {
            reading: Some(reading),
            ..
        }) => Ok(reading),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

/// Until the rite a character's points, elements and mode are its own to change, through
/// the zone it plays in and no other; from the rite on, nothing is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unbound_character_s_build_is_set_and_a_bound_one_s_is_not() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session, c) = newcomer(&stand, "Bran", "soldier").await;
    let (state, first) = enter(&client, session, c.id, &town, "town").await;
    let was = state.build.clone();
    assert_eq!(was.mode, Mode::Action);

    // Two points from strength to spirit, another element, another control style.
    let mut wanted = was.clone();
    wanted.attributes.str_ -= 2;
    wanted.attributes.spr += 2;
    wanted.aspects = Aspects::one(Element::Fire);
    wanted.mode = Mode::Rpg;
    let reading = set_build(&town, c.id, &wanted).await.unwrap();
    assert!(reading.seq > first.seq, "the reading after the change");
    let now = summary(&client, session, c.id).await.build;
    assert_eq!(
        (now.attributes, now.aspects, now.mode),
        (wanted.attributes, wanted.aspects, wanted.mode)
    );
    assert_eq!((now.body, now.frame), (was.body, was.frame));
    now.validate(&stand.content).unwrap();
    // As often as wanted: again, and to the first-person style.
    wanted.mode = Mode::Fps;
    set_build(&town, c.id, &wanted).await.unwrap();
    let fps = summary(&client, session, c.id).await.build;
    assert_eq!(fps.mode, Mode::Fps);
    // The Soldier's hands are its group's in that style (BODIES.md 7): no guard there.
    assert_eq!(fps.guard, None);
    assert_ne!(fps.primary, now.primary);

    // Only the zone it plays in asks; a build the content refuses is refused in words.
    assert_eq!(
        set_build(&dungeon, c.id, &wanted).await.unwrap_err(),
        HubError::Unauthorized
    );
    let mut greedy = wanted.clone();
    greedy.attributes.con += 1;
    assert_eq!(
        set_build(&town, c.id, &greedy).await.unwrap_err(),
        HubError::Invalid("That is 1 point more than you have. Take one back first.".into())
    );
    assert_eq!(summary(&client, session, c.id).await.build, fps);

    // The rite binds: from then on nothing is redone.
    stand
        .db
        .trial_pass(c.id, RITE, &"town".to_string(), 1)
        .await
        .unwrap();
    assert_eq!(
        set_build(&town, c.id, &was).await.unwrap_err(),
        HubError::Bound
    );
    assert_eq!(summary(&client, session, c.id).await.build, fps);
    assert_eq!(HubError::Bound.to_string(), gm_hub::words::BOUND);
}

/// The body is for keeps and nothing is bought: of what a zone sends, the hub takes the
/// mode, the points and the elements, and makes the build of the character's own body.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_set_build_keeps_the_body() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let (client, session, c) = newcomer(&stand, "Mira", "huntress").await;
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    let was = state.build.clone();
    let invalid = |words: &str| HubError::Invalid(words.to_string());

    // Another body, by its own rules a fine build: refused.
    let brute = stand
        .content
        .bodies
        .iter()
        .find(|b| b.key == "brute")
        .unwrap();
    let other = Build::of_body(
        &stand.content,
        stand.content.body("brute").unwrap(),
        brute.mode,
        brute.suggested,
        Aspects::NONE,
        Vec::new(),
    )
    .unwrap();
    assert_eq!(
        set_build(&town, c.id, &other).await.unwrap_err(),
        invalid(w(W::SaidBuildBodyKeptText))
    );
    // An ability slotted by hand: refused (MATRIX.md 20).
    let mut bought = was.clone();
    bought.actives = vec![stand.content.find("blink").unwrap()];
    assert_eq!(
        set_build(&town, c.id, &bought).await.unwrap_err(),
        invalid(w(W::SaidBuildNothingBoughtText))
    );
    assert_eq!(summary(&client, session, c.id).await.build, was);

    // The own body named, with a big frame and a greatsword for hands: the points are
    // taken; the frame and the hands stay the body's.
    let mut forged = was.clone();
    forged.frame = gm_core::vocab::ArchetypeFrame::Colossus;
    forged.primary = stand.content.find("greatsword").unwrap();
    forged.guard = stand.content.find("shield_wall");
    forged.attributes.agi -= 1;
    forged.attributes.con += 1;
    set_build(&town, c.id, &forged).await.unwrap();
    let now = summary(&client, session, c.id).await.build;
    assert_eq!(now.attributes, forged.attributes);
    assert_eq!(
        (now.frame, now.primary, now.secondary, now.guard, now.body),
        (was.frame, was.primary, was.secondary, was.guard, was.body)
    );
}

/// What the hub saved it answers as saved (the review's J-02): a reading that fails after
/// the build is written does not make an error of it, or the zone would tell its player
/// "refused" of a build the character now has. And the build a character has already is
/// taken without a write (J-09).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_that_was_saved_is_answered_as_saved() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let (client, session, c) = newcomer(&stand, "Bran", "soldier").await;
    let (state, _) = enter(&client, session, c.id, &town, "town").await;
    let was = state.build.clone();
    let pool = stand.db.pool();
    let written = async || -> String {
        sqlx::query_scalar("select updated::text from characters where id = $1")
            .bind(c.id)
            .fetch_one(pool)
            .await
            .unwrap()
    };

    // The build it has: answered with a reading, and the row is not touched.
    let before = written().await;
    set_build(&town, c.id, &was).await.unwrap();
    assert_eq!(written().await, before, "nothing was written");

    // Another build, and no reading to be had after it: the readings' numbers have run
    // out. (Put right again before anything is asserted: the database is shared.)
    let mut wanted = was.clone();
    wanted.attributes.str_ -= 2;
    wanted.attributes.spr += 2;
    sqlx::query("select setval('gear_seq', nextval('gear_seq'))")
        .execute(pool)
        .await
        .unwrap();
    let last: i64 = sqlx::query_scalar("select last_value from gear_seq")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "alter sequence gear_seq maxvalue {last}"
    )))
    .execute(pool)
    .await
    .unwrap();
    let req = HubRequest::SetBuild {
        character: c.id,
        build: wanted.clone(),
    };
    let answer = town.request(&req).await;
    let same = town.request(&req).await;
    sqlx::query("alter sequence gear_seq no maxvalue")
        .execute(pool)
        .await
        .unwrap();
    let unread = |answer: Result<HubResponse, HubClientError>| match answer {
        Ok(HubResponse::Build {
            build,
            reading: None,
            ..
        }) => build,
        other => panic!("saved, and said so, with nothing read: {other:?}"),
    };
    assert_eq!(unread(answer).attributes, wanted.attributes);
    let now = summary(&client, session, c.id).await.build;
    assert_eq!(now.attributes, wanted.attributes, "the hub holds it");
    assert_ne!(written().await, before);
    // Asked again for what it has now, the reading failing still: saved all the same.
    assert_eq!(unread(same), now);
    // With the readings back, the answer is the reading.
    set_build(&town, c.id, &now).await.unwrap();
}

/// A save and a handoff write where a character stands and how long it has played, and
/// not its build: what a body wore in a team zone is never the character's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_save_no_longer_carries_the_build() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let arena = zone(&stand, "arena").await;
    let town = zone(&stand, "town").await;
    let (client, session, c) = newcomer(&stand, "Vesna", "elder").await;
    let (state, _) = enter(&client, session, c.id, &arena, "arena").await;
    let own = state.build.clone();
    // The arena's costume: another body's preset, as its F-keys put on.
    let costume = CharacterState {
        build: stand.content.build("ironclad").unwrap().clone(),
        position: [10.0, 20.0, 30.0],
        play_seconds: 77,
        ..state.clone()
    };
    assert_ne!(costume.build.body, own.body);
    let saved = arena
        .request(&HubRequest::Save {
            character: c.id,
            state: costume.clone(),
            leaving: false,
        })
        .await
        .unwrap();
    assert!(matches!(saved, HubResponse::Saved { .. }), "{saved:?}");
    let now = summary(&client, session, c.id).await;
    assert_eq!(now.build, own);
    assert_eq!(now.play_seconds, 77, "the rest of a save is taken");
    // A handoff carries no build either; the next zone is given the character's own.
    let ticket = match arena
        .request(&HubRequest::Handoff {
            character: c.id,
            state: costume.clone(),
            to_zone: "town".into(),
            web: false,
        })
        .await
        .unwrap()
    {
        HubResponse::Ticket(t) => t,
        other => panic!("handoff: {other:?}"),
    };
    let claimed = match town
        .request(&HubRequest::Claim {
            token: ticket.token,
        })
        .await
        .unwrap()
    {
        HubResponse::Claimed { state, .. } => state,
        other => panic!("claim: {other:?}"),
    };
    assert_eq!(claimed.build, own);
    // And the save a character leaves with.
    leave(&town, c.id, &costume).await;
    assert_eq!(summary(&client, session, c.id).await.build, own);
}

/// A claim carries the state as saved, its zone too (HUB.md 3.2, 2026-12-27): the zone a body
/// comes from is named with its position there, which the claiming zone does not place it at
/// (`gm-server` `net.rs` `placed_in`) and a zone on land reads as the door it came through.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_claim_names_the_zone_a_body_comes_from() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let arena = zone(&stand, "arena").await;
    let town = zone(&stand, "town").await;
    let (client, session, c) = newcomer(&stand, "Dora", "elder").await;
    let (state, _) = enter(&client, session, c.id, &arena, "arena").await;
    let there = CharacterState {
        position: [10.0, 20.0, 30.0],
        ..state.clone()
    };
    let ticket = match arena
        .request(&HubRequest::Handoff {
            character: c.id,
            state: there.clone(),
            to_zone: "town".into(),
            web: false,
        })
        .await
        .unwrap()
    {
        HubResponse::Ticket(t) => t,
        other => panic!("handoff: {other:?}"),
    };
    let claimed = match town
        .request(&HubRequest::Claim {
            token: ticket.token,
        })
        .await
        .unwrap()
    {
        HubResponse::Claimed { state, .. } => state,
        other => panic!("claim: {other:?}"),
    };
    assert_eq!(claimed.zone.as_deref(), Some("arena"));
    assert_eq!(claimed.position, [10.0, 20.0, 30.0]);
    leave(&town, c.id, &there).await;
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
    // (Made by today's hub, all three have the kit; of before, nobody had.)
    sqlx::query("update characters set starter_at = null")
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
    bots::mark("Željko@example.test", "correct horse battery").await;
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

/// HUB.md 3.5, 2026-12-27 (review RV8, finding 3): a zone that says it stands behind a door
/// is given by name only to a character whose saved place is in it; another walks up to its
/// door, and a zone with no door is given as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_zone_behind_a_door_is_given_by_name_only_to_who_is_in_it() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session, inside) = newcomer(&stand, "Mira", "soldier").await;
    let (state, _) = enter(&client, session, inside.id, &dungeon, "dungeon").await;
    leave(&dungeon, inside.id, &state).await;
    let (other, others, outside) = newcomer(&stand, "Tomo", "soldier").await;
    let (state, _) = enter(&other, others, outside.id, &town, "town").await;
    leave(&town, outside.id, &state).await;
    assert_eq!(
        dungeon.request(&HubRequest::ZoneBehindADoor).await.unwrap(),
        HubResponse::Ok
    );
    let refused = knock(&other, others, outside.id, "dungeon").await;
    assert!(
        matches!(&refused, Err(HubError::Invalid(s)) if s.contains("door of")),
        "{refused:?}"
    );
    assert_eq!(knock(&client, session, inside.id, "dungeon").await, Ok(()));
    assert_eq!(knock(&other, others, outside.id, "town").await, Ok(()));
}

/// A zone that plays `map` under an id of its own (HUB.md 3.12).
async fn zone_under(stand: &Stand, id: &str, map: &str) -> HubClient {
    let client = HubClient::connect_with_cert(stand.addr, stand.cert.clone())
        .await
        .unwrap();
    let r = client
        .request(&HubRequest::ZoneHello {
            secret: SECRET.into(),
            zone: id.into(),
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
    bots::beats(&client);
    client
}

/// The zone a handoff from `from` to `to_zone` is given a ticket for, claimed there.
async fn sent(
    from: &HubClient,
    character: CharacterId,
    state: &CharacterState,
    to_zone: &str,
    zones: &[(&str, &HubClient)],
) -> String {
    let ticket = match from
        .request(&HubRequest::Handoff {
            character,
            state: state.clone(),
            to_zone: to_zone.into(),
            web: false,
        })
        .await
        .unwrap()
    {
        HubResponse::Ticket(t) => t,
        other => panic!("handoff: {other:?}"),
    };
    let (_, there) = zones
        .iter()
        .find(|(id, _)| *id == ticket.zone)
        .unwrap_or_else(|| panic!("a ticket for {}", ticket.zone));
    let claim = HubRequest::Claim {
        token: ticket.token,
    };
    match there.request(&claim).await.unwrap() {
        HubResponse::Claimed { .. } => ticket.zone,
        other => panic!("claim: {other:?}"),
    }
}

/// HUB.md 3.12, 2026-12-27: two zones play the map `town` (today's Town, and the valley on
/// the land under an id of its own). Each is entered by its name. A traveller sent to `town`
/// from another map (the Dungeon takes its people home to `town`) goes to the one of the two
/// it came from; from one of the two to the other the name asked for stands; an entry that
/// names no zone leads back to where the character stood.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_two_zones_that_play_one_map_a_traveller_is_sent_home() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town").await;
    let valley = zone_under(&stand, "monastery_valley", "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    assert_eq!(
        dungeon.request(&HubRequest::ZoneBehindADoor).await.unwrap(),
        HubResponse::Ok
    );
    let zones = [
        ("town", &town),
        ("monastery_valley", &valley),
        ("dungeon", &dungeon),
    ];
    // One begins in the valley and one in the Town, each by name.
    let (ana, anas, a) = newcomer(&stand, "Ana", "soldier").await;
    let (in_valley, _) = enter(&ana, anas, a.id, &valley, "monastery_valley").await;
    let (ivo, ivos, i) = newcomer(&stand, "Ivo", "soldier").await;
    let (in_town, _) = enter(&ivo, ivos, i.id, &town, "town").await;
    // Both go down into the Dungeon and are taken home to `town`: each to its own.
    assert_eq!(
        sent(&valley, a.id, &in_valley, "dungeon", &zones).await,
        "dungeon"
    );
    assert_eq!(
        sent(&town, i.id, &in_town, "dungeon", &zones).await,
        "dungeon"
    );
    assert_eq!(
        sent(&dungeon, a.id, &in_valley, "town", &zones).await,
        "monastery_valley",
        "who came from the valley goes home to the valley"
    );
    assert_eq!(sent(&dungeon, i.id, &in_town, "town", &zones).await, "town");
    // From the valley to the Town by its name (the Travel card): the name stands, and the
    // Town is home from then on.
    assert_eq!(
        sent(&valley, a.id, &in_valley, "town", &zones).await,
        "town"
    );
    assert_eq!(
        sent(&town, a.id, &in_town, "dungeon", &zones).await,
        "dungeon"
    );
    assert_eq!(sent(&dungeon, a.id, &in_town, "town", &zones).await, "town");
    // An entry that names no zone: where the character stood.
    leave(&town, a.id, &in_town).await;
    let HubResponse::Ticket(ticket) = ana
        .request(&HubRequest::Enter {
            session: anas,
            character: a.id,
            zone: String::new(),
        })
        .await
        .unwrap()
    else {
        panic!("enter")
    };
    assert_eq!(ticket.zone, "town");
}
