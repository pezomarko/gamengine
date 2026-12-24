//! The starter kit over the hub protocol (START.md 4): what each body owns from its first
//! second in each control style, that it is given once however it is asked for, that the
//! books stay sound, who gets nothing, and the sweep at the hub's start. Needs
//! `GM_TEST_DATABASE_URL`; without it the tests are skipped.

use std::path::Path;

use gm_content::items::ItemContent;
use gm_core::build::{Build, ContentPack};
use gm_core::matrix::Aspects;
use gm_core::tick::TickRate;
use gm_core::vocab::Mode;
use gm_hub::economy::Economy;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, CharacterSummary, EconReply, GearReading, HubError,
    HubRequest, HubResponse, SessionId,
};
use gm_hub::starter::{Granted, Starter};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_net::control::RITE;
use gm_net::transport::{Identity, hub_server_config};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "starter-test-secret";

/// The tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Stand {
    addr: std::net::SocketAddr,
    cert: Vec<u8>,
}

/// A wiped database; `None` without `GM_TEST_DATABASE_URL`.
async fn wiped() -> Option<Db> {
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return None;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    Some(db)
}

fn config() -> HubConfig {
    HubConfig {
        zone_secret: SECRET.into(),
        content: gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content"),
        key: HubKey::generate(),
        session_secs: 3600,
        auth_per_minute: 1000.0,
        econ_per_second: 1000.0,
        party_sweep: std::time::Duration::from_millis(300),
        party_away: std::time::Duration::from_secs(2),
        items: gm_content::items::load_items(Path::new(CONTENT)).expect("items"),
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-starter-{}", std::process::id())),
        ingest: gm_hub::IngestMode::InProcess(gm_ingest::in_process),
        ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
        start_zone: None,
        blurbs: Vec::new(),
    }
}

/// A hub started on the database as it is, and answering.
async fn serve(db: &Db) -> Stand {
    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let cert = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    tokio::spawn(gm_hub::run(
        config(),
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    let stand = Stand { addr, cert };
    connect(&stand).await;
    stand
}

async fn connect(stand: &Stand) -> HubClient {
    HubClient::connect_with_cert(stand.addr, stand.cert.clone())
        .await
        .unwrap()
}

fn economy(db: &Db, items: &ItemContent) -> Economy {
    Economy::new(db.pool().clone()).with_stacks(items)
}

/// A zone of `map`, registered under its map's name.
async fn zone(stand: &Stand, map: &str) -> HubClient {
    let client = connect(stand).await;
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

/// An account and a session.
async fn account(stand: &Stand, name: &str) -> (HubClient, SessionId) {
    let client = connect(stand).await;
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
    (client, session)
}

/// The creation screen's choice: the body's own spread and element, in `mode`.
fn choice(pack: &ContentPack, body: &str, mode: Mode) -> BodyChoice {
    let def = pack.bodies.iter().find(|b| b.key == body).expect("a body");
    BodyChoice {
        body: body.into(),
        mode,
        attributes: def.suggested,
        aspects: def.element.map_or(Aspects::NONE, Aspects::one),
        actives: Vec::new(),
    }
}

async fn create(
    client: &HubClient,
    session: SessionId,
    name: &str,
    build: BuildChoice,
) -> CharacterSummary {
    match client
        .request(&HubRequest::CreateCharacter {
            session,
            name: name.into(),
            build,
        })
        .await
        .unwrap()
    {
        HubResponse::Character(c) => c,
        other => panic!("create: {other:?}"),
    }
}

/// Enter the town and be claimed by it: the reading the zone is given.
async fn enter(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
    town: &HubClient,
) -> GearReading {
    let HubResponse::Ticket(ticket) = client
        .request(&HubRequest::Enter {
            session,
            character,
            zone: "town".into(),
        })
        .await
        .unwrap()
    else {
        panic!("enter")
    };
    match town
        .request(&HubRequest::Claim {
            token: ticket.token,
        })
        .await
        .unwrap()
    {
        HubResponse::Claimed { gear, .. } => gear,
        other => panic!("claim: {other:?}"),
    }
}

async fn set_mode(
    town: &HubClient,
    character: CharacterId,
    build: &Build,
    mode: Mode,
) -> [String; 2] {
    let build = Build {
        mode,
        ..build.clone()
    };
    match town
        .request(&HubRequest::SetBuild { character, build })
        .await
        .unwrap()
    {
        HubResponse::Econ(EconReply::Gear(r)) => [r.templates[0].clone(), r.templates[1].clone()],
        other => panic!("set build: {other:?}"),
    }
}

/// A character of `body` as one from before the kit is: its row, and nothing given.
async fn from_before(
    db: &Db,
    pack: &ContentPack,
    name: &str,
    body: &str,
    mode: Mode,
) -> CharacterId {
    let account = db
        .create_account(&format!("{name}@example.test"), "x")
        .await
        .unwrap();
    let build = choice(pack, body, mode).build(pack).unwrap();
    let key = gm_hub::names::skeleton(name);
    db.create_character(account, name, &key, &build)
        .await
        .unwrap()
        .id
}

/// What a character owns: its coin and each thing as `template xN`, a worn one with its
/// place, in the order it was given.
async fn owns(econ: &Economy, character: CharacterId) -> (i64, Vec<String>) {
    let (coin, _) = econ.inventory(character).await.unwrap();
    let rows: Vec<(String, i32, Option<String>)> = sqlx::query_as(
        "select i.template, i.quantity, w.slot from items i join holders h on h.id = i.holder_id \
         left join worn w on w.item_id = i.id where h.character_id = $1 order by i.id",
    )
    .bind(character)
    .fetch_all(econ.pool())
    .await
    .unwrap();
    let things = rows
        .into_iter()
        .map(|(template, n, slot)| match (slot, n) {
            (Some(slot), _) => format!("{template} ({slot})"),
            (None, 1) => template,
            (None, n) => format!("{template} x{n}"),
        })
        .collect();
    (coin, things)
}

/// START.md 4's table: what each body holds, and in the FPS mode what its hands hold
/// then: its own weapon where that shoots, else the musket.
const TABLE: [(&str, &[&str], &[&str]); 8] = [
    (
        "brute",
        &["greataxe (weapon)"],
        &["greataxe", "musket (weapon)"],
    ),
    (
        "veteran",
        &["crossbow (weapon)"],
        &["crossbow (weapon)", "musket"],
    ),
    (
        "soldier",
        &["sword (weapon)", "shield (off)"],
        &["sword", "shield (off)", "musket (weapon)"],
    ),
    ("huntress", &["bow (weapon)"], &["bow (weapon)", "musket"]),
    (
        "sorceress",
        &["staff (weapon)"],
        &["staff (weapon)", "musket"],
    ),
    (
        "elder",
        &["wand (weapon)", "focus (off)"],
        &["wand (weapon)", "focus (off)", "musket"],
    ),
    ("whelp", &["spear (weapon)"], &["spear", "musket (weapon)"]),
    (
        "thief",
        &["dagger (weapon)"],
        &["dagger", "musket (weapon)"],
    ),
];

/// The whole of what is owned: the made things, the kits and, in FPS, the shot.
fn all(made: &[&str], fps: bool) -> Vec<String> {
    let mut out: Vec<String> = made.iter().map(|s| s.to_string()).collect();
    out.push("kit x3".into());
    if fps {
        out.push("ball x30".into());
    }
    out
}

/// START.md 4: a character of each of the eight bodies, made as the creation screen makes
/// it, owns its weapon, three kits and twenty silver from its first second, in the hands
/// the zone is told of; in the FPS mode a musket and thirty balls besides. No armour: a
/// body's clothes are its model's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_new_body_arrives_armed_dressed_and_with_a_purse() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    for mode in [Mode::Action, Mode::Rpg, Mode::Fps] {
        let (client, session) = account(&stand, mode.name()).await;
        for (i, (body, plain, fps)) in TABLE.iter().enumerate() {
            let gun = mode == Mode::Fps;
            let want = all(if gun { fps } else { plain }, gun);
            let name = format!(
                "{}{}",
                ["Ada", "Bea", "Cid"][mode as usize],
                ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'][i]
            );
            let c = create(
                &client,
                session,
                &name,
                BuildChoice::Body(choice(&cfg.content, body, mode)),
            )
            .await;
            assert_eq!(
                owns(&econ, c.id).await,
                (20, want.clone()),
                "{body} {mode:?}"
            );
            // The list the player sees and the reading the zone is given say the same.
            let hand = |place: &str| {
                let tail = format!(" ({place})");
                want.iter()
                    .find_map(|t| t.strip_suffix(&tail))
                    .unwrap_or_default()
                    .to_string()
            };
            let hands = [hand("weapon"), hand("off")];
            assert_eq!(c.worn[..2], hands, "{body} {mode:?}");
            assert!(c.worn[2..].iter().all(String::is_empty), "no armour");
            let gear = enter(&client, session, c.id, &town).await;
            assert_eq!(gear.templates[..2], hands, "{body} {mode:?}");
            // In that hand the weapon brings its own attack, whatever the body and style.
            let build = choice(&cfg.content, body, mode)
                .build(&cfg.content)
                .unwrap();
            let worn = gm_content::worn::worn_of(&cfg.looks, &cfg.content, &build, &gear.templates);
            assert!(
                worn.primary.is_some(),
                "{body} {mode:?}: {:?}",
                gear.templates
            );
            // The kits are on the item bar, ready for F.
            assert_eq!(gear.bar[0].as_deref(), Some("kit"));
        }
    }
    // Tin and oak, all of it.
    let made: Vec<String> =
        sqlx::query_scalar("select distinct material from item_components order by material")
            .fetch_all(db.pool())
            .await
            .unwrap();
    assert_eq!(made, ["core/tin", "frame/oak"]);
}

/// Asked eight times at once, and again at every entry, the kit is given once; and a
/// character whose grant failed at creation has it at its first entry.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_starter_is_granted_once() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let id = from_before(&db, &cfg.content, "Bran", "soldier", Mode::Fps).await;
    let mut asks = tokio::task::JoinSet::new();
    for _ in 0..8 {
        let econ = econ.clone();
        asks.spawn(async move {
            let cfg = config();
            econ.grant_starter(id, &Starter::of(&cfg)).await.unwrap()
        });
    }
    let given = asks.join_all().await;
    let both = Granted {
        kit: true,
        fps: true,
    };
    assert_eq!(given.iter().filter(|g| **g == both).count(), 1, "{given:?}");
    let rest = given.iter().filter(|g| **g == Granted::default()).count();
    assert_eq!(rest, 7, "{given:?}");
    let has = (20, all(TABLE[2].2, true));
    assert_eq!(owns(&econ, id).await, has);

    // Made through the hub, then entered again and again.
    let stand = serve(&db).await;
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "again").await;
    let pick = choice(&cfg.content, "whelp", Mode::Action);
    let c = create(&client, session, "Wren", BuildChoice::Body(pick)).await;
    let has = (20, all(TABLE[6].1, false));
    for _ in 0..3 {
        enter(&client, session, c.id, &town).await;
        assert_eq!(owns(&econ, c.id).await, has);
        assert!(db.release(c.id, &"town".to_string()).await.unwrap());
    }
    // As if the grant had failed after the insert: the next entry gives it.
    sqlx::query("insert into characters (account_id, name, name_key, build) select account_id, 'Late', 'late-key', build from characters where id = $1")
        .bind(c.id)
        .execute(db.pool())
        .await
        .unwrap();
    let late = db.character_by_name("Late").await.unwrap().unwrap();
    assert_eq!(owns(&econ, late).await, (0, vec![]));
    let gear = enter(&client, session, late, &town).await;
    assert_eq!(gear.templates[0], "spear");
    assert_eq!(owns(&econ, late).await, has);
}

/// ECONOMY.md 1.2: the coin of a kit leaves the source through the ledger, every thing
/// has its row in the item log, and what is worn is in its wearer's bag. A bag with no
/// room refuses the whole kit and marks nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_audit_is_sound_after_a_starter() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let starter = Starter::of(&cfg);
    assert_eq!(econ.audit().await.unwrap(), 0);
    let mut ids = Vec::new();
    for (i, (body, ..)) in TABLE.iter().enumerate() {
        let mode = Mode::ALL[i % 3];
        ids.push(from_before(&db, &cfg.content, body, body, mode).await);
        econ.grant_starter(ids[i], &starter).await.unwrap();
    }
    assert_eq!(econ.audit().await.unwrap(), 0);
    let supply = econ.supply().await.unwrap();
    assert_eq!(
        (supply.created, supply.circulating, supply.burned),
        (160, 160, 0)
    );
    let count = |sql: &'static str| {
        let pool = db.pool().clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let moves = "select count(*) from item_moves m join holders h on h.id = m.from_holder \
                 where h.kind = 'source' and m.reason = 'starter'";
    assert_eq!(
        count(moves).await,
        count("select count(*) from items").await
    );
    let ledger = "select count(*) from coin_ledger where reason = 'starter' and amount = 20";
    assert_eq!(count(ledger).await, 8);

    // A full bag: nothing, and still owed; with room, all of it.
    let id = from_before(&db, &cfg.content, "Full", "elder", Mode::Rpg).await;
    let mut held = Vec::new();
    for _ in 0..22 {
        let made = [String::from("core/tin"), String::from("frame/oak")];
        held.push(econ.grant_item(id, "sword", &made, None).await.unwrap());
    }
    assert!(econ.grant_starter(id, &starter).await.is_err());
    assert_eq!(econ.inventory(id).await.unwrap().0, 0);
    econ.storage_deposit(id, held[0]).await.unwrap();
    let given = econ.grant_starter(id, &starter).await.unwrap();
    assert!(given.kit && !given.fps);
    assert_eq!(econ.inventory(id).await.unwrap().0, 20);
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// A preset's character (every bot) starts as it always did, though a preset is a body too
/// (BODIES.md 7.5): not at creation, not at its entry, not by the sweep.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_preset_character_gets_nothing() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "bots").await;
    for (name, preset) in [("Blade", "blade"), ("Musk", "musketeer")] {
        let c = create(&client, session, name, BuildChoice::Preset(preset.into())).await;
        enter(&client, session, c.id, &town).await;
        assert_eq!(owns(&econ, c.id).await, (0, vec![]), "{preset}");
    }
    let given = econ.sweep_starters(&Starter::of(&cfg)).await.unwrap();
    assert_eq!(given, 0);
    assert_eq!(econ.supply().await.unwrap().created, 0);
}

/// Nothing is bought at creation, as nothing is by `SetBuild` (MATRIX.md 20): a whole
/// build of a body with an ability slotted on it is refused, in the players' encoding as
/// in the hub's, and so is a body asked for with one; neither leaves a character behind.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nothing_is_bought_at_creation() {
    use gm_hub::player::PlayerRequest;
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let pack = config().content;
    let (client, session) = account(&stand, "buyer").await;
    let with_one = BodyChoice {
        actives: vec![pack.find("haste").unwrap()],
        ..choice(&pack, "soldier", Mode::Action)
    };
    let whole = with_one.build(&pack).unwrap();
    whole.validate(&pack).expect("legal but for being bought");
    let plain = choice(&pack, "soldier", Mode::Action).build(&pack).unwrap();
    for build in [
        BuildChoice::Custom(whole),
        BuildChoice::Custom(plain),
        BuildChoice::Body(with_one),
    ] {
        let asked = PlayerRequest::CreateCharacter {
            session,
            name: "Bran".into(),
            build,
        };
        let refused = client.request(&HubRequest::from(asked)).await;
        assert!(
            matches!(&refused, Err(HubClientError::Refused(HubError::Invalid(why)))
                if why == gm_hub::words::NOTHING_BOUGHT),
            "{refused:?}"
        );
    }
    assert!(db.character_by_name("Bran").await.unwrap().is_none());
}

/// START.md 4: the first switch to the FPS mode brings the musket and its shot, in the
/// reading the switch is answered with; the second brings nothing, whatever became of the
/// first.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_first_switch_to_fps_brings_the_musket_and_shot_once() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "switch").await;
    for (name, body, before, after) in [
        // A sword is no weapon of that mode: the musket takes the hand, the shield stays.
        ("Bran", "soldier", ["sword", "shield"], ["musket", "shield"]),
        // A bow is one: it stays in hand and the musket is in the bag.
        ("Mira", "huntress", ["bow", ""], ["bow", ""]),
    ] {
        let pick = choice(&cfg.content, body, Mode::Action);
        let build = pick.build(&cfg.content).unwrap();
        let c = create(&client, session, name, BuildChoice::Body(pick)).await;
        let gear = enter(&client, session, c.id, &town).await;
        assert_eq!(gear.templates[..2], before);
        assert_eq!(set_mode(&town, c.id, &build, Mode::Rpg).await, before);
        let things = econ.inventory(c.id).await.unwrap().1.len();
        assert_eq!(set_mode(&town, c.id, &build, Mode::Fps).await, after);
        let (coin, has) = owns(&econ, c.id).await;
        assert_eq!((coin, has.len()), (20, things + 2), "{has:?}");
        assert!(has.contains(&"ball x30".to_string()), "{has:?}");
        // The shot gone and the style left and taken again: no more of it.
        let shot = "select i.id from items i join holders h on h.id = i.holder_id \
                    where h.character_id = $1 and i.template = 'ball'";
        let shot: i64 = sqlx::query_scalar(shot)
            .bind(c.id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        econ.consume(c.id, shot, 30).await.unwrap();
        set_mode(&town, c.id, &build, Mode::Action).await;
        assert_eq!(set_mode(&town, c.id, &build, Mode::Fps).await, after);
        assert_eq!(owns(&econ, c.id).await.1.len(), things + 1);
    }
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// START.md 4: at its start the hub gives the kit to every unbound character with a body
/// that has had none, over what it already owns; to a bound one, nothing; and a second
/// start gives nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hub_s_start_serves_the_characters_of_before_once() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let bare = from_before(&db, &cfg.content, "Bare", "brute", Mode::Action).await;
    let gun = from_before(&db, &cfg.content, "Gunner", "thief", Mode::Fps).await;
    let bound = from_before(&db, &cfg.content, "Bound", "elder", Mode::Fps).await;
    db.trial_pass(bound, RITE, &"dungeon".to_string(), 1)
        .await
        .unwrap();
    // One that has a sword in hand, four kits and some coin of its own.
    let rich = from_before(&db, &cfg.content, "Rich", "soldier", Mode::Action).await;
    let made = [String::from("core/iron"), String::from("frame/oak")];
    let sword = econ.grant_item(rich, "sword", &made, None).await.unwrap();
    sqlx::query("insert into worn (character_id, slot, item_id) values ($1, 'weapon', $2)")
        .bind(rich)
        .bind(sword)
        .execute(db.pool())
        .await
        .unwrap();
    econ.grant_stack(rich, "kit", 4).await.unwrap();
    econ.grant_coin_as(rich, 7, "grant", 0).await.unwrap();

    for start in 1..=2 {
        // (`serve` returns once the hub answers, which is after the sweep.)
        serve(&db).await;
        assert_eq!(
            owns(&econ, bare).await,
            (20, all(TABLE[0].1, false)),
            "start {start}"
        );
        assert_eq!(
            owns(&econ, gun).await,
            (20, all(TABLE[7].2, true)),
            "start {start}"
        );
        assert_eq!(owns(&econ, bound).await, (0, vec![]), "start {start}");
        // Its own sword stays in its hand, the kits stop at the stack's cap.
        let has = ["sword (weapon)", "kit x5", "sword", "shield (off)"];
        assert_eq!(
            owns(&econ, rich).await,
            (27, has.map(String::from).to_vec()),
            "start {start}"
        );
        assert_eq!(econ.audit().await.unwrap(), 0);
    }
}
