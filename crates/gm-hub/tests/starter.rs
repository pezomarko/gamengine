//! The starter kit over the hub protocol (START.md 4): what each body owns from its first
//! second in each control style, that it is given once however it is asked for, that the
//! books stay sound, who gets nothing, and the sweep at the hub's start; and the hands
//! that follow the style at a change of build, with the build's number (MATRIX.md 25.2).
//! Needs `GM_TEST_DATABASE_URL`; without it the tests are skipped.

mod bots;

use std::path::Path;

use gm_content::items::ItemContent;
use gm_core::build::{Build, ContentPack};
use gm_core::matrix::Aspects;
use gm_core::tick::TickRate;
use gm_core::vocab::Mode;
use gm_hub::economy::{EconError, Economy};
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, CharacterSummary, GearReading, HubError, HubRequest,
    HubResponse, SessionId,
};
use gm_hub::starter::{Granted, Starter};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_net::control::RITE;
use gm_net::transport::{Identity, hub_server_config};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "starter-test-secret";
/// The purse a new character arrives with, in silver (journey.toml `[start]`): none since
/// 2026-12-24 (ECONOMY.md 12.1: nothing is given for making a character; an account makes
/// ten for nothing, and a purse at creation is coin for clicking). It was 20.
const PURSE: i64 = 0;

/// The tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Stand {
    addr: std::net::SocketAddr,
    cert: Vec<u8>,
}

/// A wiped database; `None` without `GM_TEST_DATABASE_URL`.
async fn wiped() -> Option<Db> {
    let url = bots::database_url()?;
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
        accounts_per_day: 1000,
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
    bots::beats(&client);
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
        HubResponse::Build {
            reading: Some(r), ..
        } => [r.templates[0].clone(), r.templates[1].clone()],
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
const TABLE: [(&str, &[&str], &[&str]); 12] = [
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
    // The men of four (BODIES.md 6.10): what their women hold.
    ("hunter", &["bow (weapon)"], &["bow (weapon)", "musket"]),
    (
        "sorcerer",
        &["staff (weapon)"],
        &["staff (weapon)", "musket"],
    ),
    (
        "elderman",
        &["wand (weapon)", "focus (off)"],
        &["wand (weapon)", "focus (off)", "musket"],
    ),
    (
        "thiefman",
        &["dagger (weapon)"],
        &["dagger", "musket (weapon)"],
    ),
];

/// A name a control style, for the characters of one account.
fn mode_names(names: [&'static str; 3]) -> impl Fn(Mode) -> &'static str + Copy {
    move |mode| names[mode as usize]
}

/// The whole of what is owned: the made things, the kits and, in FPS, the shot.
fn all(made: &[&str], fps: bool) -> Vec<String> {
    let mut out: Vec<String> = made.iter().map(|s| s.to_string()).collect();
    out.push("kit x3".into());
    if fps {
        out.push("ball x30".into());
    }
    out
}

/// START.md 4: a character of each of the eight bodies and of the men of four (BODIES.md
/// 6.10), made as the creation screen makes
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
    // (An account has room for ten: the eight are one's, the four men another's.)
    let halves = [
        mode_names(["Ada", "Bea", "Cid"]),
        mode_names(["Dan", "Edo", "Fil"]),
    ];
    for (mode, (table, names)) in [Mode::Action, Mode::Rpg, Mode::Fps]
        .into_iter()
        .flat_map(|mode| TABLE.chunks(8).zip(halves).map(move |half| (mode, half)))
    {
        let (client, session) = account(&stand, &names(mode).to_lowercase()).await;
        for (i, (body, plain, fps)) in table.iter().enumerate() {
            let gun = mode == Mode::Fps;
            let want = all(if gun { fps } else { plain }, gun);
            let name = format!(
                "{}{}",
                names(mode),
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
                (PURSE, want.clone()),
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
    let has = (PURSE, all(TABLE[2].2, true));
    assert_eq!(owns(&econ, id).await, has);

    // Made through the hub, then entered again and again.
    let stand = serve(&db).await;
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "again").await;
    let pick = choice(&cfg.content, "whelp", Mode::Action);
    let c = create(&client, session, "Wren", BuildChoice::Body(pick)).await;
    let has = (PURSE, all(TABLE[6].1, false));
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
        (0, 0, 0),
        "a kit a body and not a silver made"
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
    // No coin with a kit: the ledger has no row of it, for any of the twelve.
    assert_eq!(i64::from(cfg.content.start.purse), PURSE);
    assert_eq!(count("select count(*) from coin_ledger").await, 0);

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
    assert_eq!(econ.inventory(id).await.unwrap().0, PURSE);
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
    bots::mark("bots@example.test", "correct horse battery").await;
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
/// in the hub's, and so is a body asked for with one, and a preset (S-04: its abilities
/// are bought, and the presets are the bots'); none leaves a character behind.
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
        BuildChoice::Preset("shade".into()),
        // (What is refused is the preset, not the name of one.)
        BuildChoice::Preset("no such preset".into()),
    ] {
        let asked = PlayerRequest::CreateCharacter {
            session,
            name: "Bran".into(),
            build,
        };
        let refused = client.request(&HubRequest::from(asked)).await;
        assert!(
            matches!(&refused, Err(HubClientError::Refused(HubError::Invalid(why)))
                if why == gm_words::w(gm_words::W::SaidBuildNothingBoughtText)),
            "{refused:?}"
        );
    }
    assert!(db.character_by_name("Bran").await.unwrap().is_none());
}

/// A bot is an account an operator marked (HUB.md 2.1): it is made a preset, and nothing
/// it makes is owed the starter kit, a body with nothing slotted included, which is a
/// player's build in every other way; not at creation, at its entry or by the sweep.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_marked_account_is_made_a_preset_and_is_owed_no_kit() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "bots").await;
    bots::mark("bots@example.test", "correct horse battery").await;
    let soldier = BuildChoice::Body(choice(&cfg.content, "soldier", Mode::Fps));
    for (name, build) in [
        ("Shade", BuildChoice::Preset("shade".into())),
        ("Recruit", soldier.clone()),
    ] {
        let c = create(&client, session, name, build).await;
        enter(&client, session, c.id, &town).await;
        assert_eq!(owns(&econ, c.id).await, (0, vec![]), "{name}");
    }
    let given = econ.sweep_starters(&Starter::of(&cfg)).await.unwrap();
    assert_eq!(given, 0);
    // The same body on an account nobody marked is a player's.
    let (client, session) = account(&stand, "person").await;
    let c = create(&client, session, "Player", soldier).await;
    assert!(!owns(&econ, c.id).await.1.is_empty());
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
        assert_eq!((coin, has.len()), (PURSE, things + 2), "{has:?}");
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

/// ECONOMY.md 6: the count of a stack is part of an offer. Balls bought and offered in a
/// trade the other side has accepted: the first switch to the first-person style lands its
/// shot on them, and the other side is asked again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn shot_given_onto_an_offered_stack_clears_the_accept() {
    use gm_hub::economy::{EconError, TradeStatus};
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let mut econ = economy(&db, &cfg.items);
    econ.trade_cooldown = std::time::Duration::ZERO;
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "offers").await;
    let mut two = Vec::new();
    for (name, body) in [("Bran", "soldier"), ("Mira", "huntress")] {
        let pick = choice(&cfg.content, body, Mode::Action);
        let build = pick.build(&cfg.content).unwrap();
        let c = create(&client, session, name, BuildChoice::Body(pick)).await;
        enter(&client, session, c.id, &town).await;
        two.push((c.id, build));
    }
    let ((seller, build), (buyer, _)) = (two[0].clone(), two[1].clone());
    let balls = econ.grant_stack(seller, "ball", 5).await.unwrap();
    let trade = econ.trade_open_in(seller, buyer, "town").await.unwrap();
    econ.trade_offer_item(trade, seller, balls).await.unwrap();
    let v = econ.trade_version(trade).await.unwrap();
    assert_eq!(
        econ.trade_accept(trade, buyer, v).await,
        Ok(TradeStatus::Waiting)
    );
    set_mode(&town, seller, &build, Mode::Fps).await;
    assert!(!econ.trade_view(trade, buyer).await.unwrap().mine.1);
    let accept = econ.trade_accept(trade, seller, v).await;
    assert!(matches!(accept, Err(EconError::State(_))), "{accept:?}");
    let has = owns(&econ, seller).await.1;
    assert!(has.contains(&"ball x30".to_string()), "{has:?}");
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
            (PURSE, all(TABLE[0].1, false)),
            "start {start}"
        );
        assert_eq!(
            owns(&econ, gun).await,
            (PURSE, all(TABLE[7].2, true)),
            "start {start}"
        );
        assert_eq!(owns(&econ, bound).await, (0, vec![]), "start {start}");
        // Its own sword stays in its hand, the kits stop at the stack's cap.
        let has = ["sword (weapon)", "kit x5", "sword", "shield (off)"];
        assert_eq!(
            owns(&econ, rich).await,
            (7, has.map(String::from).to_vec()),
            "start {start}"
        );
        assert_eq!(econ.audit().await.unwrap(), 0);
    }
}

// ---------- the hands follow the style, and the build's number (MATRIX.md 25.2) ----------

/// A change of style asked for by the town, and the hub's whole answer: the build's
/// number, the build as saved, the reading after.
async fn restyle(
    town: &HubClient,
    character: CharacterId,
    build: &Build,
    mode: Mode,
) -> Result<(u64, Build, GearReading), HubError> {
    let build = Build {
        mode,
        ..build.clone()
    };
    match town
        .request(&HubRequest::SetBuild { character, build })
        .await
    {
        Ok(HubResponse::Build {
            seq,
            build,
            reading: Some(reading),
        }) => Ok((seq, build, reading)),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("set build: {other:?}"),
    }
}

/// The items in a character's two hands, right and left, and what the hub remembers of
/// its hands by class and slot (`hands_kept`).
async fn hands(db: &Db, character: CharacterId) -> ([Option<i64>; 2], Vec<(String, String, i64)>) {
    let worn: Vec<(String, i64)> = sqlx::query_as(
        "select slot, item_id from worn where character_id = $1 and slot in ('weapon', 'off')",
    )
    .bind(character)
    .fetch_all(db.pool())
    .await
    .unwrap();
    let hand = |slot: &str| worn.iter().find(|(s, _)| s == slot).map(|(_, i)| *i);
    let kept = sqlx::query_as(
        "select class, slot, item_id from hands_kept where character_id = $1 order by class, slot",
    )
    .bind(character)
    .fetch_all(db.pool())
    .await
    .unwrap();
    ([hand("weapon"), hand("off")], kept)
}

/// The first of a character's items of `template`.
async fn item_of(db: &Db, character: CharacterId, template: &str) -> i64 {
    sqlx::query_scalar(
        "select i.id from items i join holders h on h.id = i.holder_id \
         where h.character_id = $1 and h.kind = 'character' and i.template = $2 order by i.id",
    )
    .bind(character)
    .bind(template)
    .fetch_one(db.pool())
    .await
    .unwrap()
}

/// A Soldier fights in the action style with a sword and a shield. The first-person
/// style takes the sword out of its hand (it stays in the bag) and puts the starter's
/// musket there; the shield stays on the arm, since a shield is nobody's weapon and the
/// musket is held in one hand. Back in the action style the same sword is in the hand
/// again and the musket in the bag; the first-person style again brings the same musket
/// and no second one; and a change within a class (action to classic) moves nothing.
/// Nothing is made, lost or moved between holders but the first grant: the books are
/// sound.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hands_follow_the_style_there_and_back() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "hands").await;
    let pick = choice(&cfg.content, "soldier", Mode::Action);
    let build = pick.build(&cfg.content).unwrap();
    let c = create(&client, session, "Bran", BuildChoice::Body(pick)).await;
    let claimed = enter(&client, session, c.id, &town).await;
    assert_eq!(claimed.templates[..2], ["sword", "shield"]);
    let (sword, shield) = (
        item_of(&db, c.id, "sword").await,
        item_of(&db, c.id, "shield").await,
    );
    assert_eq!(
        hands(&db, c.id).await,
        ([Some(sword), Some(shield)], vec![])
    );
    let things = owns(&econ, c.id).await.1.len();

    // There: the musket, with its shot, once.
    let (first, saved, r) = restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    assert_eq!(saved.mode, Mode::Fps);
    assert_eq!(
        (r.build_seq, first),
        (claimed.build_seq + 1, claimed.build_seq + 1)
    );
    assert_eq!(r.templates[..2], ["musket", "shield"]);
    let musket = item_of(&db, c.id, "musket").await;
    let kept = |class: &str, slot: &str, item: i64| (class.to_string(), slot.to_string(), item);
    assert_eq!(
        hands(&db, c.id).await,
        (
            [Some(musket), Some(shield)],
            vec![kept("other", "off", shield), kept("other", "weapon", sword)]
        )
    );
    let (_, has) = owns(&econ, c.id).await;
    assert_eq!(has.len(), things + 2, "{has:?}");
    assert!(has.contains(&"sword".to_string()), "in the bag: {has:?}");

    // And back: the sword it had, in the hand it had it in.
    let (second, _, r) = restyle(&town, c.id, &build, Mode::Action).await.unwrap();
    assert_eq!(second, first + 1);
    assert_eq!(r.templates[..2], ["sword", "shield"]);
    let (now, remembered) = hands(&db, c.id).await;
    assert_eq!(now, [Some(sword), Some(shield)]);
    assert!(remembered.contains(&kept("gun", "weapon", musket)));
    assert!(owns(&econ, c.id).await.1.contains(&"musket".to_string()));

    // Within a class nothing moves, and nothing is remembered anew.
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Rpg).await.unwrap();
    assert_eq!(r.templates[..2], ["sword", "shield"]);
    assert_eq!(hands(&db, c.id).await, (now, remembered));

    // There again: the same musket, and no second one.
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    assert_eq!(r.templates[..2], ["musket", "shield"]);
    assert_eq!(hands(&db, c.id).await.0, [Some(musket), Some(shield)]);
    assert_eq!(owns(&econ, c.id).await.1.len(), things + 2);
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// What was remembered and is no longer in the bag is passed by, and never worn: a sword
/// put into storage, and one dropped for good. The hand takes the body's own weapon when
/// the character carries one that is not the remembered one, and stays empty when it
/// carries none (the zone tells the player to put one on).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_remembered_weapon_that_is_gone_is_passed_by() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "gone").await;
    let pick = choice(&cfg.content, "soldier", Mode::Action);
    let build = pick.build(&cfg.content).unwrap();
    let c = create(&client, session, "Bran", BuildChoice::Body(pick)).await;
    enter(&client, session, c.id, &town).await;
    let (sword, shield) = (
        item_of(&db, c.id, "sword").await,
        item_of(&db, c.id, "shield").await,
    );
    // (The starter's own sword stays with it for good, ECONOMY.md 9.2: here it stands for
    // one that was found, which can go.)
    sqlx::query("update items set starter = false where id = $1")
        .bind(sword)
        .execute(db.pool())
        .await
        .unwrap();
    restyle(&town, c.id, &build, Mode::Fps).await.unwrap();

    // In storage: owned, and not carried. The right hand ends empty, the shield stays.
    econ.storage_deposit(c.id, sword).await.unwrap();
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Action).await.unwrap();
    assert_eq!(r.templates[..2], ["", "shield"]);
    assert_eq!(hands(&db, c.id).await.0, [None, Some(shield)]);

    // Another sword of its own in the bag (not the remembered one): the body's own
    // weapon for the style is what an empty hand takes.
    let other = econ
        .grant_item(
            c.id,
            "sword",
            &["core/iron".to_string(), "frame/oak".to_string()],
            None,
        )
        .await
        .unwrap();
    restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Action).await.unwrap();
    assert_eq!(r.templates[..2], ["sword", "shield"]);
    assert_eq!(hands(&db, c.id).await.0, [Some(other), Some(shield)]);

    // Dropped for good while it was remembered: nobody's hand gets it back.
    restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    econ.drop_item(c.id, other, "town").await.unwrap();
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Action).await.unwrap();
    assert_eq!(r.templates[..2], ["", "shield"]);
    let worn: i64 = sqlx::query_scalar("select count(*) from worn where item_id = any($1)")
        .bind(vec![sword, other])
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(worn, 0, "what is not in the bag is on nobody");
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// Taking off needs no room (a worn thing lies in the bag all along), so a full bag
/// stops one thing only: the first switch to the first-person style, whose musket and
/// shot are two new things. Then the whole change is refused and nothing is half done:
/// not the build, not its number, not the hands, not what is remembered. With room made,
/// it goes through; and with the bag full again the hands follow the style as ever.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_full_bag_refuses_the_first_switch_and_nothing_is_half_done() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "full").await;
    let pick = choice(&cfg.content, "soldier", Mode::Action);
    let build = pick.build(&cfg.content).unwrap();
    let c = create(&client, session, "Bran", BuildChoice::Body(pick)).await;
    let claimed = enter(&client, session, c.id, &town).await;
    let room = gm_hub::economy::INVENTORY_SLOTS as usize - owns(&econ, c.id).await.1.len();
    let parts: Vec<(CharacterId, String)> = vec![(c.id, "gem/quartz".to_string()); room];
    let filling = econ.grant_components("town", &parts, 0).await.unwrap();
    let before = (hands(&db, c.id).await, owns(&econ, c.id).await);

    assert_eq!(
        restyle(&town, c.id, &build, Mode::Fps).await.unwrap_err(),
        HubError::Full
    );
    assert_eq!((hands(&db, c.id).await, owns(&econ, c.id).await), before);
    let (stored, seq): (serde_json::Value, i64) =
        sqlx::query_as("select build, build_seq from characters where id = $1")
            .bind(c.id)
            .fetch_one(db.pool())
            .await
            .unwrap();
    assert_eq!(stored["mode"], serde_json::json!("action"));
    assert_eq!(seq as u64, claimed.build_seq);

    // Two places made: the switch goes through, and is the first grant.
    for part in &filling[..2] {
        econ.drop_item(c.id, *part, "town").await.unwrap();
    }
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    assert_eq!(r.templates[..2], ["musket", "shield"]);
    // The bag is full again, and the hands follow the style all the same.
    assert_eq!(
        owns(&econ, c.id).await.1.len(),
        gm_hub::economy::INVENTORY_SLOTS as usize
    );
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Action).await.unwrap();
    assert_eq!(r.templates[..2], ["sword", "shield"]);
    let (_, _, r) = restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    assert_eq!(r.templates[..2], ["musket", "shield"]);
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// A character that owns nothing for either style (one of before the kit that was
/// counted as served) changes its style all the same: nothing is put into its hands and
/// nothing is made for it. And a preset's character (every bot) is not touched at all:
/// it has no build of its own to change.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_has_no_starter_keeps_empty_hands_and_a_preset_is_untouched() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let cfg = config();
    let bare = from_before(&db, &cfg.content, "Bare", "soldier", Mode::Action).await;
    // (Counted as served before the hub starts and sweeps.)
    sqlx::query("update characters set starter_at = now(), starter_fps = true where id = $1")
        .bind(bare)
        .execute(db.pool())
        .await
        .unwrap();
    let stand = serve(&db).await;
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    // (Playing in the town by the test's own hand: its account has no password to enter by.)
    sqlx::query(
        "update characters set location_kind = 'zone', location_zone = 'town' where id = $1",
    )
    .bind(bare)
    .execute(db.pool())
    .await
    .unwrap();
    let build = choice(&cfg.content, "soldier", Mode::Action)
        .build(&cfg.content)
        .unwrap();
    for mode in [Mode::Fps, Mode::Action, Mode::Fps] {
        let (_, saved, r) = restyle(&town, bare, &build, mode).await.unwrap();
        assert_eq!(saved.mode, mode);
        assert_eq!(r.templates[..2], ["", ""]);
    }
    assert_eq!(owns(&econ, bare).await, (0, vec![]));
    assert_eq!(hands(&db, bare).await, ([None, None], vec![]));

    // A preset: refused in words, and what it wears and owns is as it was.
    let (client, session) = account(&stand, "preset").await;
    bots::mark("preset@example.test", "correct horse battery").await;
    let bot = create(
        &client,
        session,
        "Gunner",
        BuildChoice::Preset("musketeer".into()),
    )
    .await;
    enter(&client, session, bot.id, &town).await;
    let before = (hands(&db, bot.id).await, owns(&econ, bot.id).await);
    assert!(matches!(
        restyle(&town, bot.id, &bot.build, Mode::Action).await,
        Err(HubError::Invalid(_))
    ));
    assert_eq!(
        (hands(&db, bot.id).await, owns(&econ, bot.id).await),
        before
    );
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// The build's number: the claim and every reading carry it; a change raises it by one
/// and says so; the build a character has already raises nothing; any other write of the
/// build raises it too (the row's own trigger); and the zone the character plays in, and
/// no other, is told the build with its number when it asks.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_write_of_a_build_raises_its_number() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let town = zone(&stand, "town").await;
    let dungeon = zone(&stand, "dungeon").await;
    let (client, session) = account(&stand, "number").await;
    let pick = choice(&cfg.content, "huntress", Mode::Action);
    let build = pick.build(&cfg.content).unwrap();
    let c = create(&client, session, "Mira", BuildChoice::Body(pick)).await;
    let claimed = enter(&client, session, c.id, &town).await;
    let ask =
        async |zone: &HubClient| match zone.request(&HubRequest::Build { character: c.id }).await {
            Ok(HubResponse::Build {
                seq,
                build,
                reading: Some(reading),
            }) => Ok((seq, build, reading.build_seq)),
            Err(HubClientError::Refused(e)) => Err(e),
            other => panic!("build: {other:?}"),
        };
    assert_eq!(
        ask(&town).await,
        Ok((claimed.build_seq, build.clone(), claimed.build_seq))
    );
    assert_eq!(ask(&dungeon).await, Err(HubError::Unauthorized));

    let (seq, saved, r) = restyle(&town, c.id, &build, Mode::Rpg).await.unwrap();
    assert_eq!((seq, r.build_seq), (claimed.build_seq + 1, seq));
    assert_eq!(ask(&town).await, Ok((seq, saved.clone(), seq)));
    // The build it has: the same number, nothing written.
    let (again, _, r) = restyle(&town, c.id, &build, Mode::Rpg).await.unwrap();
    assert_eq!((again, r.build_seq), (seq, seq));
    // A write that is nobody's request (an operator's statement, a repair): counted.
    sqlx::query(
        "update characters set build = jsonb_set(build, '{mode}', '\"action\"') where id = $1",
    )
    .bind(c.id)
    .execute(db.pool())
    .await
    .unwrap();
    let told = ask(&town).await.unwrap();
    assert_eq!(
        (told.0, told.1.mode, told.2),
        (seq + 1, Mode::Action, seq + 1)
    );
    // And one that writes the build it has does not count.
    sqlx::query("update characters set build = build, updated = now() where id = $1")
        .bind(c.id)
        .execute(db.pool())
        .await
        .unwrap();
    assert_eq!(ask(&town).await.unwrap().0, seq + 1);
}

/// A stack that is carried already takes the new ones up and needs no place of its own: a
/// Soldier with one place free and some balls in the bag takes the first-person style, whose
/// first grant is one new thing (the musket) and shot onto the shot (E-11: it was counted as
/// two, and the change refused for a place that was there).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stack_that_is_carried_already_asks_for_no_place() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let stand = serve(&db).await;
    let cfg = config();
    let econ = economy(&db, &cfg.items);
    let town = zone(&stand, "town").await;
    let (client, session) = account(&stand, "balls").await;
    let pick = choice(&cfg.content, "soldier", Mode::Action);
    let build = pick.build(&cfg.content).unwrap();
    let c = create(&client, session, "Bran", BuildChoice::Body(pick)).await;
    enter(&client, session, c.id, &town).await;
    econ.grant_stack(c.id, "ball", 10).await.unwrap();
    let slots = gm_hub::economy::INVENTORY_SLOTS as usize;
    let parts = |n| vec![(c.id, "gem/quartz".to_string()); n];
    let room = slots - owns(&econ, c.id).await.1.len() - 1;
    econ.grant_components("town", &parts(room), 0)
        .await
        .unwrap();

    let (_, _, r) = restyle(&town, c.id, &build, Mode::Fps).await.unwrap();
    assert_eq!(r.templates[..2], ["musket", "shield"]);
    let has = owns(&econ, c.id).await.1;
    assert_eq!(has.len(), slots, "the bag is full, and no fuller");
    let balls: Vec<_> = has.iter().filter(|t| t.starts_with("ball")).collect();
    assert_eq!(balls, ["ball x30"], "to the stack's cap");
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// The made things of the starter stay with their character (ECONOMY.md 9.2): the weapon, the
/// off hand and the firearm are worn, taken off and carried, and every way out of the bag is
/// refused in a sentence, by the hub's own doors and by the database for one nobody thought
/// of. What it finds or makes afterwards, and its stacks, are marked by nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_starter_s_things_stay_with_their_character() {
    let _database = DATABASE.lock().await;
    let Some(db) = wiped().await else { return };
    let cfg = config();
    let mut econ = economy(&db, &cfg.items);
    econ.trades_need_a_zone = false;
    let id = from_before(&db, &cfg.content, "Bran", "soldier", Mode::Fps).await;
    let other = from_before(&db, &cfg.content, "Ana", "elder", Mode::Rpg).await;
    econ.grant_starter(id, &Starter::of(&cfg)).await.unwrap();
    let before = owns(&econ, id).await;
    assert_eq!(before.1, all(TABLE[2].2, true));

    // In hand in the town: off, on again, off.
    let playing =
        "update characters set location_kind = 'zone', location_zone = 'town' where id = $1";
    sqlx::query(playing)
        .bind(id)
        .execute(db.pool())
        .await
        .unwrap();
    let mut things = Vec::new();
    for template in ["sword", "shield", "musket"] {
        things.push(item_of(&db, id, template).await);
    }
    for item in &things[1..] {
        econ.take_off(id, "town", *item, &cfg.items).await.unwrap();
    }

    let stay = "That came with your character. It cannot be traded, sold or stored.";
    let salvage = "That came with your character. It cannot be taken apart.";
    let said = |text: &str| Err(EconError::State(text.into()));
    let trade = econ.trade_open(id, other).await.unwrap();
    econ.stall_open(id, "town", 0, 0).await.unwrap();
    econ.stall_open(other, "town", 9, 9).await.unwrap();
    econ.grant_coin(other, 5, 0).await.unwrap();
    let order = econ.buy_order_post(other, "core/tin", 1, 5).await.unwrap();
    let guild = econ.guild_create("Tin", id).await.unwrap();
    let chest = econ.chest_create(guild, 0, 8).await.unwrap();
    for item in things.iter().copied() {
        assert_eq!(econ.trade_offer_item(trade, id, item).await, said(stay));
        assert_eq!(
            econ.stall_list(id, "town", item, 1).await,
            Err(EconError::State(stay.into()))
        );
        assert_eq!(econ.storage_deposit(id, item).await, said(stay));
        assert_eq!(econ.chest_deposit(id, chest, item).await, said(stay));
        assert_eq!(econ.drop_item(id, item, "town").await, said(stay));
        assert!(econ.buy_order_fill(id, order, item).await.is_err());
        assert_eq!(
            econ.decompose(id, item).await,
            Err(EconError::State(salvage.into()))
        );
        // The database's own word, for a door nobody thought of.
        let by_hand = "update items set holder_id = (select id from holders where character_id = $2 \
                       and kind = 'character') where id = $1";
        let moved = sqlx::query(by_hand)
            .bind(item)
            .bind(other)
            .execute(db.pool())
            .await;
        let code = moved
            .unwrap_err()
            .into_database_error()
            .and_then(|e| e.code().map(String::from));
        assert_eq!(code.as_deref(), Some("GM002"));
    }
    assert_eq!(owns(&econ, id).await.1.len(), before.1.len());

    // A sword of its own finding goes where it likes; so does a stack.
    let made = ["core/iron".to_string(), "frame/oak".to_string()];
    let found = econ.grant_item(id, "sword", &made, None).await.unwrap();
    econ.storage_deposit(id, found).await.unwrap();
    let kits = item_of(&db, id, "kit").await;
    econ.trade_offer_item(trade, id, kits).await.unwrap();
    assert_eq!(econ.audit().await.unwrap(), 0);
}
