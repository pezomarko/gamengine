//! The rite as an act, over the hub protocol (START.md 3.2): what the card shows, what
//! the bind asks for and refuses in words, the one transaction that binds, wakes the
//! Essence in the weapon chosen and opens the arena, how the card and the bind are tied
//! by the build's number, and what the bind and a change of build do when they meet.
//! Needs `GM_TEST_DATABASE_URL`; without it the tests are skipped.

mod bots;

use std::path::Path;
use std::time::Duration;

use gm_core::build::{Build, ContentPack};
use gm_core::tick::TickRate;
use gm_core::vocab::Mode;
use gm_hub::economy::Economy;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, CharacterState, CharacterSummary, EconReply, Essence,
    GearReading, HubError, HubRequest, HubResponse, RiteCard, SessionId, ZoneEconOp,
};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_net::control::{RITE, WARDEN};
use gm_net::transport::{Identity, hub_server_config};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "rite-test-secret";

/// The six stages before the rite, as the pack lists them (the tests name them to pass
/// them; the hub reads them from the pack).
const SIX: [&str; 6] = ["arrival", "yard", "gate", "hall", "antechamber", WARDEN];

// The sentences a player reads, as the words table has them (`assets/words/en.toml`,
// `said.rite_*`): pinned here so that a refusal is known to arrive whole.
const WARDEN_STANDS: &str = "The Warden still lives. The Rite is for those who killed it.";
const BUILD_CHANGED: &str =
    "Your build changed since the altar showed it. Look at the altar again.";
const BOUGHT: &str = "This build holds skills nobody may choose. It cannot be bound.";
const DONE: &str = "You are bound already.";
const AWAKE: &str = "Your Essence is awake already. Bind without choosing a weapon.";
const GONE: &str = "That weapon is no longer with you.";
const FOR_SALE: &str = "That weapon is up for sale at your stall. Take it back first.";
const OFFERED: &str = "That weapon is offered in a trade. Take it back first.";
const NO_FORM: &str = "That weapon holds no Essence. Bind without one, or choose one that does.";
const NOT_HELD: &str = "First Person has no use for Sword. It takes bows and guns.";

/// The tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Stand {
    db: Db,
    econ: Economy,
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
    let econ = Economy::new(db.pool().clone()).with_stacks(&items);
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
        items,
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-rite-{}", std::process::id())),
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
        econ,
        addr,
        cert,
        content,
    })
}

/// A zone of `map`, registered under its map's name, open to who passed any one of
/// `requires` (none: to all).
async fn zone(stand: &Stand, map: &str, requires: &[&str]) -> HubClient {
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

/// One who plays: its connection, its session, its character.
struct Player {
    client: HubClient,
    session: SessionId,
    id: CharacterId,
}

/// An account and a character of the body `body`, as the creation screen makes it: the
/// body's suggested spread, element and control style, and its starter things.
async fn newcomer(stand: &Stand, name: &str, body: &str) -> Player {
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
    Player {
        client,
        session,
        id: c.id,
    }
}

/// What the hub answers a character that asks to enter `zone_id`: a ticket, or why not.
async fn knock(p: &Player, zone_id: &str) -> Result<gm_hub::protocol::ZoneTicket, HubError> {
    let enter = HubRequest::Enter {
        session: p.session,
        character: p.id,
        zone: zone_id.into(),
    };
    match p.client.request(&enter).await {
        Ok(HubResponse::Ticket(t)) => Ok(t),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

/// Enter `zone_id` and have the zone claim the character: the claim's state and reading.
async fn enter(p: &Player, zone_conn: &HubClient, zone_id: &str) -> (CharacterState, GearReading) {
    let ticket = knock(p, zone_id).await.expect("a ticket");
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

async fn summary(p: &Player) -> CharacterSummary {
    match p
        .client
        .request(&HubRequest::Characters { session: p.session })
        .await
        .unwrap()
    {
        HubResponse::Characters(list) => list.into_iter().find(|c| c.id == p.id).unwrap(),
        other => panic!("characters: {other:?}"),
    }
}

/// The trials of `passed` on the books, as their zones would have reported them, and no
/// others (the rite aside: it is never taken away here).
async fn passes(stand: &Stand, character: CharacterId, passed: &[&str]) {
    sqlx::query("delete from trials where character_id = $1 and trial <> $2")
        .bind(character)
        .bind(RITE)
        .execute(stand.db.pool())
        .await
        .unwrap();
    for trial in passed {
        let zone = if matches!(*trial, "arrival" | "yard") {
            "town"
        } else {
            "dungeon"
        };
        stand
            .db
            .trial_pass(character, trial, &zone.to_string(), 30)
            .await
            .unwrap();
    }
}

/// A zone asks for the rite's card: the card and the number of the build it shows.
async fn card(zone_conn: &HubClient, character: CharacterId) -> Result<(RiteCard, u64), HubError> {
    let op = ZoneEconOp::RiteView { character };
    match zone_conn.request(&HubRequest::ZoneEcon(op)).await {
        Ok(HubResponse::Econ(EconReply::Rite { card, build_seq })) => Ok((card, build_seq)),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

/// A zone asks for the rite itself: the form of the Essence after it and the reading.
async fn bind(
    zone_conn: &HubClient,
    character: CharacterId,
    item: Option<i64>,
    build_seq: u64,
) -> Result<(Option<String>, GearReading), HubError> {
    let op = ZoneEconOp::Bind {
        character,
        item,
        build_seq,
    };
    match zone_conn.request(&HubRequest::ZoneEcon(op)).await {
        Ok(HubResponse::Econ(EconReply::Bound {
            form,
            reading: Some(reading),
        })) => Ok((form, reading)),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

/// The words of a refusal of the rite.
fn said<T: std::fmt::Debug>(r: Result<T, HubError>) -> String {
    match r {
        Err(HubError::Invalid(sentence)) => sentence,
        other => panic!("not refused in words: {other:?}"),
    }
}

/// A zone asks the hub to change the build of a character playing in it.
async fn set_build(
    zone_conn: &HubClient,
    character: CharacterId,
    build: &Build,
) -> Result<(u64, Build), HubError> {
    let req = HubRequest::SetBuild {
        character,
        build: build.clone(),
    };
    match zone_conn.request(&req).await {
        Ok(HubResponse::Build { seq, build, .. }) => Ok((seq, build)),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

/// Another spread of the same thirty points.
fn respread(build: &Build) -> Build {
    let mut other = build.clone();
    other.attributes.str_ -= 1;
    other.attributes.spr += 1;
    other
}

/// The first of a character's items of `template`.
async fn item_of(stand: &Stand, character: CharacterId, template: &str) -> i64 {
    sqlx::query_scalar(
        "select i.id from items i join holders h on h.id = i.holder_id \
         where h.character_id = $1 and h.kind = 'character' and i.template = $2 order by i.id",
    )
    .bind(character)
    .bind(template)
    .fetch_one(stand.db.pool())
    .await
    .unwrap()
}

/// A new thing of `template` in the character's inventory.
async fn given(stand: &Stand, character: CharacterId, template: &str) -> i64 {
    let parts = ["core/iron".to_string(), "frame/oak".to_string()];
    stand
        .econ
        .grant_item(character, template, &parts, None)
        .await
        .unwrap()
}

/// What the books say of the rite: whether the `rite` is passed (and in which zone),
/// the Essence's form and the item it sits in, and the build's number.
async fn books(
    stand: &Stand,
    character: CharacterId,
) -> (Option<String>, Option<String>, Option<i64>, i64) {
    sqlx::query_as(
        "select (select zone from trials t where t.character_id = c.id and t.trial = 'rite'), \
         c.essence_form, c.essence_item, c.build_seq from characters c where c.id = $1",
    )
    .bind(character)
    .fetch_one(stand.db.pool())
    .await
    .unwrap()
}

/// The zone log's lines of `event`.
async fn logged(stand: &Stand, event: &str) -> Vec<String> {
    sqlx::query_scalar("select detail from zones_log where event = $1 order by id")
        .bind(event)
        .fetch_all(stand.db.pool())
        .await
        .unwrap()
}

/// START.md 5: the rite is for a character that has passed the six stages before it.
/// With any one missing the card says "not ready", the bind refuses in words that name
/// the first stage missing, and nothing is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_rite_needs_the_six_stages() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    let (state, _) = enter(&p, &town, "town").await;
    let sword = item_of(&stand, p.id, "sword").await;
    // A newcomer at the town's altar: the card shows its build and its sword, and that
    // it is not ready. The first stage it lacks is the first of the journey.
    let (shown, seq) = card(&town, p.id).await.unwrap();
    assert!(!shown.ready && !shown.bound);
    assert_eq!(shown.build, state.build);
    assert_eq!(shown.essence, None);
    assert!(!shown.in_hand_takes_none);
    assert_eq!(shown.forms.len(), 1, "{:?}", shown.forms);
    let form = &shown.forms[0];
    assert_eq!((form.item, form.template.as_str()), (sword, "sword"));
    assert!(form.in_hand);
    assert_eq!(form.form, "break_armor");
    // And what the weapons it does not carry would wake (B-33): the other nine forms, each once,
    // with a weapon of the content it wakes in.
    let mut others: Vec<(&str, &str)> = (shown.others.iter())
        .map(|o| (o.template.as_str(), o.form.as_str()))
        .collect();
    others.sort();
    assert_eq!(
        others,
        [
            ("axe", "primal_rage"),
            ("bow", "arrow_rain"),
            ("crossbow", "venom_bolt"),
            ("dagger", "shadow_slash"),
            ("greatsword", "will_of_steel"),
            ("hammer", "earthshaker"),
            ("spear", "tail_wind"),
            ("staff", "seal_of_silence"),
            ("wand", "sanctuary"),
        ]
    );
    assert_eq!(
        said(bind(&town, p.id, None, seq).await),
        "The Rite is the end of the journey. Finish Arrival first."
    );
    // Each of the six missing in its turn, the others passed: the missing one is named.
    for (at, missing) in SIX.iter().enumerate() {
        let rest: Vec<&str> = SIX.iter().copied().filter(|t| t != missing).collect();
        passes(&stand, p.id, &rest).await;
        let (shown, seq) = card(&town, p.id).await.unwrap();
        assert!(!shown.ready, "without {missing}");
        let why = said(bind(&town, p.id, Some(sword), seq).await);
        if *missing == WARDEN {
            assert_eq!(why, WARDEN_STANDS);
        } else {
            let stage = &stand.content.stages[at].key;
            assert_eq!(why, gm_words::order::rite_waits(stage));
        }
        assert_eq!(why, said(bind(&town, p.id, None, seq).await));
    }
    // Of two missing, the earlier.
    passes(&stand, p.id, &["arrival", "yard", "hall", WARDEN]).await;
    assert_eq!(
        said(bind(&town, p.id, None, seq).await),
        "The Rite is the end of the journey. Finish the Gate first."
    );
    assert_eq!(books(&stand, p.id).await, (None, None, None, 0));
    assert!(logged(&stand, "rite").await.is_empty());
    // All six, in whatever order they were passed: ready.
    passes(
        &stand,
        p.id,
        &[WARDEN, "hall", "gate", "antechamber", "yard", "arrival"],
    )
    .await;
    assert!(card(&town, p.id).await.unwrap().0.ready);
    assert!(!summary(&p).await.journey.bound);
}

/// START.md 3.2: performing the rite is one transaction: the build is bound, the
/// Essence wakes in the weapon chosen (a sword in the bag, not the staff in hand), and
/// the arena opens: its zone asks for `rite`, and the Warden's fall alone no longer
/// opens it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_rite_binds_wakes_the_chosen_form_and_opens_the_arena() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let _arena = zone(&stand, "arena", &[RITE]).await;
    let p = newcomer(&stand, "Sara", "sorceress").await;
    let staff = item_of(&stand, p.id, "staff").await;
    let sword = given(&stand, p.id, "sword").await;
    passes(&stand, p.id, &SIX).await;
    // The Warden has fallen to it: the arena stays shut all the same.
    assert_eq!(
        knock(&p, "arena").await.unwrap_err(),
        HubError::Locked(RITE.into())
    );
    let (state, before) = enter(&p, &town, "town").await;
    assert!(before.journey.rite_pending() && before.essence.is_none());
    // The card: ready, the build as the hub holds it, the staff in hand first, then the
    // sword, each with the form it would wake.
    let (shown, seq) = card(&town, p.id).await.unwrap();
    assert!(shown.ready && !shown.bound && !shown.in_hand_takes_none);
    assert_eq!(shown.build, state.build);
    let offered: Vec<(i64, &str, bool)> = shown
        .forms
        .iter()
        .map(|f| (f.item, f.template.as_str(), f.in_hand))
        .collect();
    assert_eq!(
        offered,
        [(staff, "staff", true), (sword, "sword", false)],
        "{:?}",
        shown.forms
    );
    assert_ne!(shown.forms[0].form, "break_armor");
    // The bind, with the sword.
    let (form, after) = bind(&town, p.id, Some(sword), seq).await.unwrap();
    assert_eq!(form.as_deref(), Some("break_armor"));
    assert!(after.seq > before.seq, "the reading after the rite");
    assert!(after.journey.bound && after.journey.has(RITE));
    assert_eq!(
        after.essence,
        Some(Essence {
            form: "break_armor".into(),
            in_hand: false
        })
    );
    assert_eq!(
        books(&stand, p.id).await,
        (
            Some("town".into()),
            Some("break_armor".into()),
            Some(sword),
            seq as i64
        )
    );
    assert_eq!(
        logged(&stand, "rite").await,
        [format!("{} build {seq}", p.id)]
    );
    assert_eq!(
        logged(&stand, "essence").await,
        [format!("{} break_armor", p.id)]
    );
    // Bound: nothing is redone.
    assert_eq!(
        set_build(&town, p.id, &respread(&state.build))
            .await
            .unwrap_err(),
        HubError::Bound
    );
    let listed = summary(&p).await;
    assert!(listed.journey.bound);
    assert_eq!(listed.build, state.build);
    // The signature is the weapon's that holds the Essence: there once it is in hand.
    let wear = ZoneEconOp::Wear {
        character: p.id,
        item: sword,
    };
    match town.request(&HubRequest::ZoneEcon(wear)).await.unwrap() {
        HubResponse::Econ(EconReply::Gear(reading)) => {
            assert!(reading.essence.is_some_and(|e| e.in_hand));
        }
        other => panic!("wear: {other:?}"),
    }
    // The card of the bound: nothing left to choose.
    let (shown, _) = card(&town, p.id).await.unwrap();
    assert!(shown.bound && shown.ready && shown.forms.is_empty());
    assert!(shown.others.is_empty(), "{:?}", shown.others);
    assert_eq!(shown.essence.as_deref(), Some("break_armor"));
    // And the arena lets it in.
    leave(&town, p.id, &state).await;
    assert!(knock(&p, "arena").await.is_ok());
    assert_eq!(stand.econ.audit().await.unwrap(), 0);
}

/// The card and the bind are tied by the build's number: a build that changed after
/// the card was shown is not bound (the card would have shown one build and the rite
/// fixed another); the next card shows the new build, and its bind fixes that.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_card_shows_the_build_it_fixes() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    let (state, _) = enter(&p, &town, "town").await;
    let (first, seq) = card(&town, p.id).await.unwrap();
    assert_eq!(first.build, state.build);
    // The build changes between the card and the bind.
    let wanted = respread(&state.build);
    let (changed, saved) = set_build(&town, p.id, &wanted).await.unwrap();
    assert!(changed > seq);
    assert_eq!(said(bind(&town, p.id, None, seq).await), BUILD_CHANGED);
    assert!(!summary(&p).await.journey.bound);
    assert_eq!(books(&stand, p.id).await.0, None);
    // A number the hub never gave is as stale.
    assert_eq!(
        said(bind(&town, p.id, None, changed + 1).await),
        BUILD_CHANGED
    );
    // The new card shows what will be fixed, and binds it.
    let (second, seq) = card(&town, p.id).await.unwrap();
    assert_eq!(seq, changed);
    assert_eq!(second.build, saved);
    assert_eq!(second.build.attributes, wanted.attributes);
    bind(&town, p.id, None, seq).await.unwrap();
    let bound = summary(&p).await;
    assert!(bound.journey.bound);
    assert_eq!(bound.build, saved);
}

/// The second lock on the one act that cannot be undone: a build with abilities slotted
/// by hand (a preset's, which no change of build would take) is not bound, whatever
/// door it came in by.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_with_abilities_is_not_bound() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    enter(&p, &town, "town").await;
    // As a preset has them (the shade's): written into the row behind the hub's back.
    let slotted = |actives: &str| {
        sqlx::query(
            "update characters set build = jsonb_set(build, '{actives}', $2::jsonb) where id = $1",
        )
        .bind(p.id)
        .bind(actives.to_string())
    };
    let blink = stand.content.find("blink").expect("blink ships");
    slotted(&format!("[{blink}]"))
        .execute(stand.db.pool())
        .await
        .unwrap();
    let (shown, seq) = card(&town, p.id).await.unwrap();
    assert_eq!(shown.build.actives, [blink]);
    assert_eq!(said(bind(&town, p.id, None, seq).await), BOUGHT);
    let sword = item_of(&stand, p.id, "sword").await;
    assert_eq!(said(bind(&town, p.id, Some(sword), seq).await), BOUGHT);
    assert_eq!(books(&stand, p.id).await, (None, None, None, seq as i64));
    // Without them it binds.
    slotted("[]").execute(stand.db.pool()).await.unwrap();
    let (_, seq) = card(&town, p.id).await.unwrap();
    bind(&town, p.id, None, seq).await.unwrap();
    assert!(summary(&p).await.journey.bound);
}

/// The bind and a change of build each hold the character's row. One that waits for
/// the other reads what the other wrote: a bind that waited for a change of build
/// refuses the card it was given, and a change of build that waited for the rite finds
/// the character bound. (Each is held open here by a transaction of the test's own
/// that does what the other does.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_bind_and_a_change_of_build_never_cross() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = std::sync::Arc::new(zone(&stand, "town", &[]).await);
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    let (state, _) = enter(&p, &town, "town").await;
    let (_, seq) = card(&town, p.id).await.unwrap();
    let wanted = respread(&state.build);
    let lock = "select id from characters where id = $1 for no key update";

    // A change of build is in flight: it holds the row and has written the build.
    let mut change = stand.db.pool().begin().await.unwrap();
    sqlx::query(lock)
        .bind(p.id)
        .execute(&mut *change)
        .await
        .unwrap();
    sqlx::query("update characters set build = $2 where id = $1")
        .bind(p.id)
        .bind(serde_json::to_value(&wanted).unwrap())
        .execute(&mut *change)
        .await
        .unwrap();
    let (zone_conn, who) = (town.clone(), p.id);
    let waiting = tokio::spawn(async move { bind(&zone_conn, who, None, seq).await });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(!waiting.is_finished(), "the bind waits for the row");
    change.commit().await.unwrap();
    assert_eq!(said(waiting.await.unwrap()), BUILD_CHANGED);
    assert!(!summary(&p).await.journey.bound);

    // The rite is in flight: it holds the row and has written the `rite`.
    let (shown, seq) = card(&town, p.id).await.unwrap();
    assert_eq!(shown.build.attributes, wanted.attributes);
    let mut rite = stand.db.pool().begin().await.unwrap();
    sqlx::query(lock)
        .bind(p.id)
        .execute(&mut *rite)
        .await
        .unwrap();
    sqlx::query(
        "insert into trials (character_id, trial, zone, secs) values ($1, $2, 'town', null)",
    )
    .bind(p.id)
    .bind(RITE)
    .execute(&mut *rite)
    .await
    .unwrap();
    let (zone_conn, who, back) = (town.clone(), p.id, state.build.clone());
    let waiting = tokio::spawn(async move { set_build(&zone_conn, who, &back).await });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(
        !waiting.is_finished(),
        "the change of build waits for the row"
    );
    rite.commit().await.unwrap();
    assert_eq!(waiting.await.unwrap().unwrap_err(), HubError::Bound);
    let bound = summary(&p).await;
    assert!(bound.journey.bound);
    assert_eq!(bound.build.attributes, wanted.attributes, "as it was bound");
    assert_eq!(books(&stand, p.id).await.3, seq as i64);
}

/// The Essence wakes in a weapon the character carries: one at its stall, one offered
/// in an open trade, one that is not its own are refused in words, and the card does
/// not offer them. Taken back, it is chosen.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_weapon_in_a_stall_or_a_trade_is_no_form() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    let other = newcomer(&stand, "Dara", "thief").await;
    passes(&stand, p.id, &SIX).await;
    enter(&p, &town, "town").await;
    enter(&other, &town, "town").await;
    let own = item_of(&stand, p.id, "sword").await;
    let spear = given(&stand, p.id, "spear").await;
    let axe = given(&stand, p.id, "axe").await;
    let theirs = item_of(&stand, other.id, "dagger").await;
    // The spear goes up for sale, the axe is offered to Dara.
    stand.econ.stall_open(p.id, "town", 3, 4).await.unwrap();
    let listing = stand
        .econ
        .stall_list(p.id, "town", spear, 25)
        .await
        .unwrap();
    let trade = stand
        .econ
        .trade_open_in(p.id, other.id, "town")
        .await
        .unwrap();
    stand.econ.trade_offer_item(trade, p.id, axe).await.unwrap();
    let (shown, seq) = card(&town, p.id).await.unwrap();
    let offered: Vec<i64> = shown.forms.iter().map(|f| f.item).collect();
    assert_eq!(offered, [own], "{:?}", shown.forms);
    assert_eq!(said(bind(&town, p.id, Some(spear), seq).await), FOR_SALE);
    assert_eq!(said(bind(&town, p.id, Some(axe), seq).await), OFFERED);
    assert_eq!(said(bind(&town, p.id, Some(theirs), seq).await), GONE);
    assert_eq!(said(bind(&town, p.id, Some(i64::MAX), seq).await), GONE);
    assert_eq!(books(&stand, p.id).await, (None, None, None, seq as i64));
    // Taken back, both are offered again, and the axe is chosen.
    stand
        .econ
        .stall_unlist(p.id, "town", listing)
        .await
        .unwrap();
    stand.econ.trade_cancel(trade, p.id).await.unwrap();
    let (shown, seq) = card(&town, p.id).await.unwrap();
    let mut offered: Vec<i64> = shown.forms.iter().map(|f| f.item).collect();
    assert_eq!(offered.remove(0), own, "the one in hand first");
    offered.sort_unstable();
    assert_eq!(offered, [spear, axe]);
    let (form, _) = bind(&town, p.id, Some(axe), seq).await.unwrap();
    let axes = shown.forms.iter().find(|f| f.item == axe).unwrap();
    assert_eq!(form.as_deref(), Some(axes.form.as_str()));
    assert_eq!(books(&stand, p.id).await.2, Some(axe));
    assert_eq!(stand.econ.audit().await.unwrap(), 0);
}

/// START.md 3.2: a firearm takes no form. Its owner may bind without an Essence and
/// wake it once later, at an altar, with a weapon that takes one and that its hands take;
/// after that nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_firearm_binds_without_an_essence_and_wakes_once_later() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    let (state, _) = enter(&p, &town, "town").await;
    // The first-person style: the musket in hand, the sword in the bag. The rite fixes that
    // style, whose hands never take a sword: the Essence is not offered a weapon in which
    // nobody could ever use it.
    let fps = Build {
        mode: Mode::Fps,
        ..state.build.clone()
    };
    set_build(&town, p.id, &fps).await.unwrap();
    let musket = item_of(&stand, p.id, "musket").await;
    let sword = item_of(&stand, p.id, "sword").await;
    let (shown, seq) = card(&town, p.id).await.unwrap();
    assert!(shown.ready && shown.in_hand_takes_none);
    assert!(shown.forms.is_empty(), "{:?}", shown.forms);
    // Of the others only what those hands take: what shoots, and is no firearm.
    let others: Vec<&str> = shown.others.iter().map(|o| o.form.as_str()).collect();
    assert!(others.contains(&"arrow_rain") && others.contains(&"venom_bolt"));
    assert!(!others.contains(&"break_armor") && !others.contains(&"shadow_slash"));
    assert_eq!(said(bind(&town, p.id, Some(musket), seq).await), NO_FORM);
    assert_eq!(said(bind(&town, p.id, Some(sword), seq).await), NOT_HELD);
    assert_eq!(books(&stand, p.id).await, (None, None, None, seq as i64));
    // Bound without one.
    let (form, after) = bind(&town, p.id, None, seq).await.unwrap();
    assert_eq!(form, None);
    assert!(after.journey.bound && after.essence.is_none());
    assert_eq!(
        books(&stand, p.id).await,
        (Some("town".into()), None, None, seq as i64)
    );
    // Later, at an altar, with a bow, which those hands take: the card of a bound
    // character without an Essence offers it, and the bind wakes it. Its build is fixed:
    // no number is asked.
    let (shown, _) = card(&town, p.id).await.unwrap();
    assert!(shown.bound && shown.essence.is_none() && shown.forms.is_empty());
    let bow = given(&stand, p.id, "bow").await;
    let (shown, _) = card(&town, p.id).await.unwrap();
    let offered: Vec<(i64, bool)> = shown.forms.iter().map(|f| (f.item, f.in_hand)).collect();
    assert_eq!(offered, [(bow, false)], "{:?}", shown.forms);
    assert_eq!(said(bind(&town, p.id, None, seq).await), DONE);
    assert_eq!(said(bind(&town, p.id, Some(musket), seq).await), NO_FORM);
    assert_eq!(said(bind(&town, p.id, Some(sword), seq).await), NOT_HELD);
    let (form, after) = bind(&town, p.id, Some(bow), 0).await.unwrap();
    assert_eq!(form.as_deref(), Some("arrow_rain"));
    assert_eq!(after.essence.map(|e| e.form).as_deref(), Some("arrow_rain"));
    // Once.
    let crossbow = given(&stand, p.id, "crossbow").await;
    assert_eq!(said(bind(&town, p.id, Some(crossbow), seq).await), DONE);
    assert_eq!(said(bind(&town, p.id, Some(bow), seq).await), DONE);
    assert_eq!(books(&stand, p.id).await.2, Some(bow));
    assert_eq!(logged(&stand, "rite").await.len(), 1);
    assert_eq!(logged(&stand, "essence").await.len(), 1);
    let (shown, _) = card(&town, p.id).await.unwrap();
    assert!(shown.forms.is_empty());
    assert_eq!(shown.essence.as_deref(), Some("arrow_rain"));
}

/// Nothing is redone: a second bind, with or without a weapon, is refused in words and
/// changes nothing; the `rite` is one row, with no time (an act is not timed).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_rite_is_done_once() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    enter(&p, &town, "town").await;
    let sword = item_of(&stand, p.id, "sword").await;
    let spear = given(&stand, p.id, "spear").await;
    let (_, seq) = card(&town, p.id).await.unwrap();
    bind(&town, p.id, Some(sword), seq).await.unwrap();
    let after = books(&stand, p.id).await;
    assert_eq!(said(bind(&town, p.id, Some(spear), seq).await), DONE);
    assert_eq!(said(bind(&town, p.id, Some(sword), seq).await), DONE);
    assert_eq!(said(bind(&town, p.id, None, seq).await), DONE);
    assert_eq!(books(&stand, p.id).await, after);
    let rows: Vec<(Option<i32>,)> =
        sqlx::query_as("select secs from trials where character_id = $1 and trial = 'rite'")
            .bind(p.id)
            .fetch_all(stand.db.pool())
            .await
            .unwrap();
    assert_eq!(rows, [(None,)]);
    assert_eq!(logged(&stand, "rite").await.len(), 1);
    assert_eq!(logged(&stand, "essence").await.len(), 1);
}

/// START.md 3.2: "Walking away changes nothing." Looking at the card writes nothing,
/// however often; the build is still its owner's to change; and only the zone the
/// character plays in may ask for either.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn walking_away_from_the_card_changes_nothing() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let dungeon = zone(&stand, "dungeon", &[]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    let (state, _) = enter(&p, &town, "town").await;
    let before = books(&stand, p.id).await;
    let (first, seq) = card(&town, p.id).await.unwrap();
    for _ in 0..3 {
        assert_eq!(card(&town, p.id).await.unwrap(), (first.clone(), seq));
    }
    assert_eq!(books(&stand, p.id).await, before);
    assert!(logged(&stand, "rite").await.is_empty());
    assert!(!summary(&p).await.journey.bound);
    // Another zone asks for nothing of it.
    assert_eq!(
        card(&dungeon, p.id).await.unwrap_err(),
        HubError::Unauthorized
    );
    assert_eq!(
        bind(&dungeon, p.id, None, seq).await.unwrap_err(),
        HubError::Unauthorized
    );
    // It walks away and rebuilds, as often as it wants, and comes back to a new card.
    let wanted = respread(&state.build);
    set_build(&town, p.id, &wanted).await.unwrap();
    set_build(&town, p.id, &state.build).await.unwrap();
    let (again, later) = card(&town, p.id).await.unwrap();
    assert_eq!(again, first, "the same build, shown again");
    assert_eq!(later, seq + 2, "under a newer number");
    // And once it has left the zone, the zone it left binds nothing.
    leave(&town, p.id, &state).await;
    assert_eq!(
        bind(&town, p.id, None, later).await.unwrap_err(),
        HubError::Unauthorized
    );
    assert_eq!(books(&stand, p.id).await.0, None);
}

/// The Essence left the Warden's fall (SKILLS.md 4): a pass of `warden` writes
/// `warden`, wakes nothing whatever is in hand, binds nobody and opens no arena.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_warden_s_fall_wakes_nothing() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let dungeon = zone(&stand, "dungeon", &[]).await;
    let _arena = zone(&stand, "arena", &[RITE]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    // (He is the last of them: a pass out of its turn would not be written at all.)
    passes(&stand, p.id, &SIX[..5]).await;
    let (state, _) = enter(&p, &dungeon, "dungeon").await;
    let fall = HubRequest::Trial {
        character: p.id,
        trial: WARDEN.into(),
        secs: 140,
    };
    let HubResponse::Passed(pass) = dungeon.request(&fall).await.unwrap() else {
        panic!("the Warden's fall is a pass")
    };
    assert!(pass.first);
    let reading = pass.gear.expect("the reading after a stage's pass");
    assert!(reading.essence.is_none(), "{:?}", reading.essence);
    assert!(!reading.journey.bound && reading.journey.rite_pending());
    assert_eq!(books(&stand, p.id).await, (None, None, None, 0));
    assert!(logged(&stand, "essence").await.is_empty());
    leave(&dungeon, p.id, &state).await;
    assert_eq!(
        knock(&p, "arena").await.unwrap_err(),
        HubError::Locked(RITE.into())
    );
}

/// The interim case (2026-12-24, between the ladder's deploy and the bind's): a
/// character whose Essence woke at the Warden's fall, in the weapon it held, and that
/// has no `rite`. It keeps its Essence: its card shows it and offers no weapon, a bind
/// that names one is refused in words, and the bind binds, the Essence where it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_who_woke_at_the_warden_keeps_its_essence() {
    let _database = DATABASE.lock().await;
    let Some(stand) = stand_up().await else {
        return;
    };
    let town = zone(&stand, "town", &[]).await;
    let _arena = zone(&stand, "arena", &[RITE]).await;
    let p = newcomer(&stand, "Bran", "soldier").await;
    passes(&stand, p.id, &SIX).await;
    let sword = item_of(&stand, p.id, "sword").await;
    let spear = given(&stand, p.id, "spear").await;
    // As `pass_trial` wrote it at the Warden's fall, for those hours.
    sqlx::query(
        "update characters c set essence_form = 'break_armor', essence_item = \
         (select item_id from worn w where w.character_id = c.id and w.slot = 'weapon') \
         where c.id = $1",
    )
    .bind(p.id)
    .execute(stand.db.pool())
    .await
    .unwrap();
    // After the bind's deploy it is unbound with the rite pending, and the arena it
    // could enter for those hours asks for the rite.
    assert_eq!(
        knock(&p, "arena").await.unwrap_err(),
        HubError::Locked(RITE.into())
    );
    let (state, reading) = enter(&p, &town, "town").await;
    assert!(reading.journey.rite_pending());
    assert!(reading.essence.is_some_and(|e| e.in_hand));
    let (shown, _) = card(&town, p.id).await.unwrap();
    assert!(shown.ready && !shown.bound);
    assert_eq!(shown.essence.as_deref(), Some("break_armor"));
    assert!(shown.forms.is_empty(), "{:?}", shown.forms);
    // Its build is still its own until it binds.
    let (changed, _) = set_build(&town, p.id, &respread(&state.build))
        .await
        .unwrap();
    assert_eq!(said(bind(&town, p.id, Some(spear), changed).await), AWAKE);
    assert!(!summary(&p).await.journey.bound);
    let (form, after) = bind(&town, p.id, None, changed).await.unwrap();
    assert_eq!(form.as_deref(), Some("break_armor"));
    assert!(after.journey.bound);
    assert!(after.essence.is_some_and(|e| e.in_hand));
    assert_eq!(
        books(&stand, p.id).await,
        (
            Some("town".into()),
            Some("break_armor".into()),
            Some(sword),
            changed as i64
        )
    );
    // The bind woke nothing: no line of an Essence.
    assert!(logged(&stand, "essence").await.is_empty());
    leave(&town, p.id, &state).await;
    assert!(knock(&p, "arena").await.is_ok());
}
