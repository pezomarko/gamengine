//! What a character wears, over the hub protocol (ITEMS.md 2 to 4): wearing and taking off
//! through the zone the character plays in, what the zone is answered, a worn item refused
//! by everything that moves or destroys items, the claim, the players' messages and the
//! limit on them. Needs `GM_TEST_DATABASE_URL`; without it the test is skipped.

mod bots;

use std::path::Path;
use std::time::Duration;

use gm_core::matrix::Gear;
use gm_core::tick::TickRate;
use gm_core::vocab::DamageType;
use gm_hub::economy::{EconError, Economy, INVENTORY_SLOTS, MAX_PARTS};
use gm_hub::protocol::{
    BuildChoice, CharacterId, CharacterState, EconOp, EconReply, GearReading, HubError, HubRequest,
    HubResponse, ItemSummary, ListingSummary, PLACE_ARMOUR, PLACE_NONE, PLACE_OFF, PLACE_WEAPON,
    PLACES, SessionId, ZoneEconOp,
};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_hub_proto::player::{PlayerEcon, PlayerEconReply, PlayerRequest, PlayerResponse};
use gm_net::transport::{Identity, hub_server_config};
use gm_words::{W, w};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "items-test-secret";
/// What the hub says of a stone in a jerkin, and of a request that is none.
const NO_STONE: &str = "No Element Stone fits into Jerkin.";
const NOT_POSSIBLE: &str = "That is not possible.";

async fn zone(addr: std::net::SocketAddr, cert: &[u8], id: &str) -> HubClient {
    let client = HubClient::connect_with_cert(addr, cert.to_vec())
        .await
        .unwrap();
    let r = client
        .request(&HubRequest::ZoneHello {
            secret: SECRET.into(),
            zone: id.into(),
            map: "test".into(),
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

/// Enter `zone_id` and have the zone claim the character: what the claim said.
async fn enter(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
    zone_conn: &HubClient,
    zone_id: &str,
) -> (CharacterState, Gear) {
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
        HubResponse::Claimed { state, gear, .. } => (state, gear.gear),
        other => panic!("claim: {other:?}"),
    }
}

/// Register, create a character, enter `zone_id` and have the zone claim it.
async fn player(
    addr: std::net::SocketAddr,
    cert: &[u8],
    zone_conn: &HubClient,
    zone_id: &str,
    name: &str,
) -> (HubClient, SessionId, CharacterId, CharacterState) {
    let client = HubClient::connect_with_cert(addr, cert.to_vec())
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
    bots::mark(&format!("{name}@example.test"), "correct horse battery").await;
    let HubResponse::Character(c) = client
        .request(&HubRequest::CreateCharacter {
            session,
            name: name.into(),
            build: BuildChoice::Preset("blade".into()),
        })
        .await
        .unwrap()
    else {
        panic!("create")
    };
    assert_eq!(c.worn, worn3("", "", ""));
    let (state, gear) = enter(&client, session, c.id, zone_conn, zone_id).await;
    assert_eq!(gear, Gear::NONE, "a new character wears nothing");
    (client, session, c.id, state)
}

async fn econ(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
    op: EconOp,
) -> Result<EconReply, HubError> {
    match client
        .request(&HubRequest::Econ {
            session,
            character,
            op,
        })
        .await
    {
        Ok(HubResponse::Econ(r)) => Ok(r),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

async fn zone_econ(client: &HubClient, op: ZoneEconOp) -> Result<EconReply, HubError> {
    match client.request(&HubRequest::ZoneEcon(op)).await {
        Ok(HubResponse::Econ(r)) => Ok(r),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("unexpected {other:?}"),
    }
}

async fn inventory(
    client: &HubClient,
    session: SessionId,
    character: CharacterId,
) -> Vec<ItemSummary> {
    match econ(client, session, character, EconOp::Inventory).await {
        Ok(EconReply::Holder { items, .. }) => items,
        other => panic!("inventory: {other:?}"),
    }
}

/// A zone puts an item on a character, or takes it off: the hub's reading of its gear
/// after that.
async fn change_gear(
    zone: &HubClient,
    character: CharacterId,
    item: i64,
    on: bool,
) -> Result<GearReading, HubError> {
    let op = if on {
        ZoneEconOp::Wear { character, item }
    } else {
        ZoneEconOp::TakeOff { character, item }
    };
    match zone_econ(zone, op).await? {
        EconReply::Gear(reading) => Ok(reading),
        other => panic!("wear: {other:?}"),
    }
}

/// A zone puts an item into a named place (ITEMS.md 2: `WearIn`).
async fn wear_in(
    zone: &HubClient,
    character: CharacterId,
    item: i64,
    place: u8,
) -> Result<GearReading, HubError> {
    match zone_econ(
        zone,
        ZoneEconOp::WearIn {
            character,
            item,
            place,
        },
    )
    .await?
    {
        EconReply::Gear(reading) => Ok(reading),
        other => panic!("wear in: {other:?}"),
    }
}

async fn wear(zone: &HubClient, character: CharacterId, item: i64) -> Result<Gear, HubError> {
    change_gear(zone, character, item, true)
        .await
        .map(|r| r.gear)
}

async fn take_off(zone: &HubClient, character: CharacterId, item: i64) -> Result<Gear, HubError> {
    change_gear(zone, character, item, false)
        .await
        .map(|r| r.gear)
}

/// The templates worn in the three first places (the right hand, the left hand, the
/// chest), nothing in the other nine (EQUIPMENT.md 5).
fn worn3(weapon: &str, off: &str, armour: &str) -> [String; PLACES] {
    let mut out: [String; PLACES] = Default::default();
    out[0] = weapon.to_string();
    out[1] = off.to_string();
    out[2] = armour.to_string();
    out
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| p.to_string()).collect()
}

fn config(
    content: gm_core::build::ContentPack,
    items: &gm_content::items::ItemContent,
) -> HubConfig {
    HubConfig {
        zone_secret: SECRET.into(),
        content,
        key: HubKey::generate(),
        session_secs: 3600,
        auth_per_minute: 100.0,
        accounts_per_day: 1000,
        econ_per_second: 1000.0,
        party_sweep: std::time::Duration::from_millis(300),
        party_away: std::time::Duration::from_secs(2),
        items: items.clone(),
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-items-{}", std::process::id())),
        ingest: gm_hub::IngestMode::InProcess(gm_ingest::in_process),
        ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
        start_zone: None,
        blurbs: Vec::new(),
    }
}

/// The two tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_worn_is_the_hub_s_and_changes_through_the_zone() {
    let _database = DATABASE.lock().await;
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return;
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
    let _hub = tokio::spawn(gm_hub::run(
        config(content.clone(), &items),
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    let direct = Economy::new(db.pool().clone());

    let town = zone(addr, &cert, "town").await;
    let arena = zone(addr, &cert, "arena").await;
    let (smith_conn, smith_s, smith, smith_state) =
        player(addr, &cert, &town, "town", "Smith").await;
    let (other_conn, other_s, other, _) = player(addr, &cert, &town, "town", "Other").await;
    // (Nothing leaves a character before the Yard, ECONOMY.md 9.2: both are past it.)
    for id in [smith, other] {
        let passed = db.trial_pass(id, "yard", &"town".to_string(), 1).await;
        assert!(passed.is_ok(), "{passed:?}");
    }

    // An operator's hand (ITEMS.md 4): the best sword and the best cuirass the content
    // allows, a plain sword, and a sword for somebody else. A grant obeys a craft's rule
    // and the template's room.
    let best = strings(&[
        "core/dragonbone",
        "catalyst/ember",
        "frame/whalebone",
        "gem/opal",
        "gem/opal",
    ]);
    let iron = strings(&["core/iron", "frame/oak"]);
    let room = |template: &str| items.layers(template).map(|l| l.to_vec());
    let sword = direct
        .grant_item(smith, "sword", &best, room("sword").as_deref())
        .await
        .unwrap();
    let plain = direct
        .grant_item(smith, "sword", &iron, room("sword").as_deref())
        .await
        .unwrap();
    let cuirass = direct
        .grant_item(
            smith,
            "cuirass",
            &strings(&["core/dragonbone", "frame/whalebone", "gem/opal", "gem/opal"]),
            room("cuirass").as_deref(),
        )
        .await
        .unwrap();
    let theirs = direct
        .grant_item(other, "sword", &iron, room("sword").as_deref())
        .await
        .unwrap();
    assert!(matches!(
        direct
            .grant_item(smith, "sword", &strings(&["core/iron"]), None)
            .await,
        Err(EconError::Invalid(_))
    ));
    assert_eq!(
        direct
            .grant_item(smith, "cuirass", &best, room("cuirass").as_deref())
            .await,
        Err(EconError::Invalid(NO_STONE.into()))
    );
    assert_eq!(
        direct.grant_item(smith + 99, "sword", &iron, None).await,
        Err(EconError::NotFound)
    );
    let EconReply::Ids(parts) = zone_econ(
        &town,
        ZoneEconOp::GrantComponents {
            grants: vec![
                (smith, "catalyst/ember".to_string()),
                (smith, "core/tin".to_string()),
                (smith, "frame/oak".to_string()),
            ],
            reference: 1,
        },
    )
    .await
    .unwrap() else {
        panic!("grant")
    };
    let ember = parts[0];
    // A craft over the wire (the forge's: a session has no other) obeys the template's
    // room too.
    let forge = |template: &str, components: Vec<i64>| {
        let op = ZoneEconOp::Forge {
            character: smith,
            template: template.into(),
            components,
            fee: 0,
        };
        zone_econ(&town, op)
    };
    assert_eq!(
        forge("cuirass", parts.clone()).await,
        Err(HubError::Invalid(NO_STONE.into()))
    );

    // More parts than an item has places for: refused before the hub looks at any of them
    // (each would cost it statements, and the ids need not even exist).
    let many = (1..=MAX_PARTS as i64 + 1).map(|i| 1_000_000 + i).collect();
    assert_eq!(
        forge("sword", many).await,
        Err(HubError::Invalid(NOT_POSSIBLE.into()))
    );

    // What an item is and does is the hub's to say (ITEMS.md 3.2), numbers and words: no
    // client works either out.
    let at = |t: DamageType| t as usize;
    let mut sword_edge = [0u16; 9];
    sword_edge[at(DamageType::Slash)] = 165;
    sword_edge[at(DamageType::Fire)] = 135;
    // The chest counts for 12 of the body's 20 (EQUIPMENT.md 10.8): 165 is 99 taken. (The
    // best craft is 195 since the shard layer went, GEAR.md 6: 60 + 30 + 45 + 60.)
    let cuirass_edge = [99u16, 99, 99, 0, 0, 0, 0, 0, 0];
    let plain_edge = [40u16, 0, 0, 0, 0, 0, 0, 0, 0];
    let have = inventory(&smith_conn, smith_s, smith).await;
    let find = |list: &[ItemSummary], id: i64| list.iter().find(|i| i.id == id).unwrap().clone();
    assert_eq!(have.len(), 6);
    let shown = find(&have, sword);
    assert_eq!((shown.place, shown.edge), (PLACE_WEAPON, sword_edge));
    assert_eq!(shown.what, "Weapon");
    assert_eq!(
        shown.does,
        [
            "Slash damage +15%",
            "Fire damage +12%",
            "One blow in 5 leaves the target Burning for 2 s",
            "Burning from your blows lasts 100% longer",
            "Blows cost \u{2212}25% stamina",
            "Quality 195 of 250",
        ]
    );
    // Whose hands it is for (EQUIPMENT.md 2): the presets whose kits hold a sword, by
    // their class names, whoever asks; an armour says nothing of the kind.
    assert_eq!(shown.hands, "Blade");
    let shown = find(&have, cuirass);
    assert_eq!(
        (shown.place, shown.edge),
        (PLACE_ARMOUR, [165, 165, 165, 0, 0, 0, 0, 0, 0])
    );
    assert_eq!(shown.what, "Armour");
    assert_eq!(
        shown.does,
        [
            "Weapon damage taken \u{2212}13%",
            "Blocks cost \u{2212}25% stamina",
            "Quality 165 of 250",
        ]
    );
    assert_eq!(shown.hands, "");
    assert_eq!(find(&have, plain).edge, plain_edge);
    let shown = find(&have, ember);
    assert_eq!((shown.place, shown.edge), (PLACE_NONE, [0; 9]));
    assert_eq!(shown.what, "Element Stone");
    // A part in the inventory says what it does, as the smith's ware does.
    assert_eq!(shown.does, items.material_words("catalyst/ember"));
    assert!(have.iter().all(|i| !i.worn));

    // Wearing is asked for by the zone the character plays in (ITEMS.md 2), and answered
    // with what its gear does from then on.
    let gear = wear(&town, smith, sword).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), (sword_edge, [0; 9]));
    let gear = wear(&town, smith, cuirass).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), (sword_edge, cuirass_edge));
    // Twice is once.
    assert_eq!(wear(&town, smith, cuirass).await, Ok(gear));
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert_eq!(have.len(), 6, "what is worn stays in the inventory");
    assert!(find(&have, sword).worn && find(&have, cuirass).worn);
    assert!(!find(&have, plain).worn && !find(&have, ember).worn);
    // The account's list says what is worn, by place (HUB.md 3.9: the selector draws it).
    let listed = match smith_conn
        .request(&HubRequest::Characters { session: smith_s })
        .await
        .unwrap()
    {
        HubResponse::Characters(list) => list.into_iter().find(|c| c.id == smith).unwrap().worn,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(listed, worn3("sword", "", "cuirass"));
    // Only that zone: another speaks for nobody here, and a session's connection is no zone.
    assert_eq!(
        wear(&arena, smith, plain).await,
        Err(HubError::Unauthorized)
    );
    assert_eq!(
        take_off(&arena, smith, sword).await,
        Err(HubError::Unauthorized)
    );
    assert_eq!(
        wear(&smith_conn, smith, plain).await,
        Err(HubError::Unauthorized)
    );

    // Worn is not for sale (ITEMS.md 1): everything that moves or destroys an item refuses.
    let worn = || Err(HubError::Invalid(w(W::UiInventoryWornFirst).into()));
    let smiths = |op: EconOp| econ(&smith_conn, smith_s, smith, op);
    assert_eq!(smiths(EconOp::StorageDeposit { item: sword }).await, worn());
    assert_eq!(
        direct.decompose(smith, sword).await,
        Err(EconError::State(w(W::UiInventoryWornFirst).into()))
    );
    let open = ZoneEconOp::TradeOpen { a: smith, b: other };
    let EconReply::Id(trade) = zone_econ(&town, open).await.unwrap() else {
        panic!("trade")
    };
    assert_eq!(
        smiths(EconOp::TradeOfferItem { trade, item: sword }).await,
        worn()
    );
    let EconReply::Stall(stall) = zone_econ(
        &town,
        ZoneEconOp::StallOpen {
            character: smith,
            tile_x: 1,
            tile_y: 1,
        },
    )
    .await
    .unwrap() else {
        panic!("stall")
    };
    assert_eq!(
        smiths(EconOp::StallList {
            item: cuirass,
            price: 5
        })
        .await,
        worn()
    );
    assert_eq!(
        zone_econ(
            &town,
            ZoneEconOp::Drop {
                character: smith,
                item: sword
            }
        )
        .await,
        worn()
    );
    assert!(matches!(
        forge("sword", vec![sword, ember]).await,
        Err(HubError::Invalid(_))
    ));
    // The database is the last line: whatever code moved or deleted it would be refused.
    let moved = sqlx::query(
        "update items set holder_id = (select id from holders where kind = 'sink') where id = $1",
    )
    .bind(sword)
    .execute(db.pool())
    .await;
    assert!(
        matches!(&moved, Err(sqlx::Error::Database(d)) if d.code().as_deref() == Some("GM001")),
        "{moved:?}"
    );
    let deleted = sqlx::query("delete from items where id = $1")
        .bind(sword)
        .execute(db.pool())
        .await;
    assert!(
        matches!(&deleted, Err(sqlx::Error::Database(d)) if d.is_foreign_key_violation()),
        "{deleted:?}"
    );

    // What cannot be worn, and whose.
    assert_eq!(
        wear(&town, smith, ember).await,
        Err(HubError::Invalid(w(W::UiInventoryWearPart).into()))
    );
    assert_eq!(
        wear(&town, smith, theirs).await,
        Err(HubError::Invalid(w(W::SaidWearNotThereText).into()))
    );
    assert_eq!(
        wear(&town, smith, sword + 1_000).await,
        Err(HubError::NotFound)
    );
    assert_eq!(
        wear(&town, other, sword).await,
        Err(HubError::Invalid(w(W::SaidWearNotThereText).into()))
    );

    // A weapon is the mode's business and nobody else's (GEAR.md 2 and 5): the blade may
    // wear a staff (it would bring the staff's blow), which says whose kits prefer it; a
    // musket is a firearm, for a gun build's hands only, refused in words, and the
    // inventory says so of it before anyone asks.
    let staff = direct
        .grant_item(smith, "staff", &iron, room("staff").as_deref())
        .await
        .unwrap();
    let musket = direct
        .grant_item(smith, "musket", &iron, room("musket").as_deref())
        .await
        .unwrap();
    let words = w(W::SaidBuildGunStyleText);
    assert_eq!(
        wear(&town, smith, musket).await,
        Err(HubError::Invalid(words.into()))
    );
    let have = inventory(&smith_conn, smith_s, smith).await;
    let shown = find(&have, musket);
    assert!(!shown.fits && !shown.worn, "{shown:?}");
    assert_eq!(shown.hands, "Musketeer");
    let shown = find(&have, staff);
    assert!(shown.fits && !shown.worn, "{shown:?}");
    assert_eq!(shown.hands, "Frostweaver, Mender");
    assert!(find(&have, plain).fits && find(&have, cuirass).fits);

    // A second one-hander goes into the empty left hand (EQUIPMENT.md 4.4): worn beside
    // the best one, adding under the cap and the left hand's half (EQUIPMENT.md 5.5:
    // 165 + 40 / 2 of slash is 185); taken off, the best one stands alone again.
    let gear = wear(&town, smith, plain).await.unwrap();
    let mut both = sword_edge;
    both[at(DamageType::Slash)] = 185;
    assert_eq!((gear.dealt, gear.taken), (both, cuirass_edge));
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert_eq!(
        (find(&have, plain).worn_in, find(&have, sword).worn_in),
        (PLACE_OFF, PLACE_WEAPON)
    );
    let gear = take_off(&town, smith, plain).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), (sword_edge, cuirass_edge));
    // One weapon, where the asker says: the plain sword into the right hand takes the
    // best one's place, and the best one is an item like any other again.
    let reading = wear_in(&town, smith, plain, PLACE_WEAPON).await.unwrap();
    assert_eq!(
        (reading.gear.dealt, reading.gear.taken),
        (plain_edge, cuirass_edge)
    );
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert!(find(&have, plain).worn && !find(&have, sword).worn);
    assert_eq!(
        smiths(EconOp::StorageDeposit { item: sword }).await,
        Ok(EconReply::Done)
    );
    assert_eq!(
        smiths(EconOp::StorageWithdraw { item: sword }).await,
        Ok(EconReply::Done)
    );

    // Offered and then worn: it leaves the offer, the offer says it changed, and an
    // accept of what was shown before is refused.
    assert_eq!(
        smiths(EconOp::TradeOfferItem { trade, item: sword }).await,
        Ok(EconReply::Done)
    );
    let view = || async {
        match smiths(EconOp::TradeView { trade }).await.unwrap() {
            EconReply::TradeView { version, mine, .. } => (version, mine.items.len()),
            other => panic!("{other:?}"),
        }
    };
    let (offered, n) = view().await;
    assert_eq!(n, 1);
    // (Into the right hand by name: a plain Wear would take the empty left hand beside
    // the plain sword, EQUIPMENT.md 4.4.)
    let gear = wear_in(&town, smith, sword, PLACE_WEAPON)
        .await
        .unwrap()
        .gear;
    assert_eq!(gear.dealt, sword_edge);
    let (now, n) = view().await;
    assert!(
        n == 0 && now > offered,
        "{n} items, version {offered} then {now}"
    );
    tokio::time::sleep(Duration::from_millis(3_100)).await;
    assert_eq!(
        econ(
            &other_conn,
            other_s,
            other,
            EconOp::TradeAccept {
                trade,
                version: offered
            }
        )
        .await,
        Err(HubError::Invalid(w(W::SaidTradeChangedText).into()))
    );

    // Taking off: by the item, and taking off what is not worn changes nothing.
    let gear = take_off(&town, smith, sword).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), ([0; 9], cuirass_edge));
    assert_eq!(take_off(&town, smith, sword).await, Ok(gear));
    assert_eq!(take_off(&town, smith, ember).await, Ok(gear));
    assert_eq!(take_off(&town, smith, theirs).await, Ok(gear));
    let gear = wear(&town, smith, sword).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), (sword_edge, cuirass_edge));

    // The off hand (ITEMS.md 2, 2026-10-13). The plain sword goes into the left hand
    // beside the best one when asked, and adds half of itself under the cap (EQUIPMENT.md
    // 5.5): 165 + 40 / 2 of slash is 185.
    let reading = wear_in(&town, smith, plain, PLACE_OFF).await.unwrap();
    let mut both = sword_edge;
    both[at(DamageType::Slash)] = 185;
    assert_eq!(
        (reading.gear.dealt, reading.gear.taken),
        (both, cuirass_edge)
    );
    assert_eq!(reading.templates, worn3("sword", "sword", "cuirass"));
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert_eq!(
        (find(&have, sword).worn_in, find(&have, plain).worn_in),
        (PLACE_WEAPON, PLACE_OFF)
    );
    assert!(
        find(&have, sword).off && find(&have, plain).off,
        "a sword goes either way"
    );
    assert!(!find(&have, cuirass).off);
    // Not an armour, not a two-handed staff (held right only); the words say why. A pistol
    // is held right and is a firearm: the mode's rule refuses it in the hand it goes in.
    // A dagger would go into the left: any one-hander beside the sword (GEAR.md 2).
    assert_eq!(
        wear_in(&town, smith, cuirass, PLACE_OFF).await,
        Err(HubError::Invalid(
            "That is not worn in the off hand. It goes on the chest.".into()
        ))
    );
    assert_eq!(
        wear_in(&town, smith, staff, PLACE_OFF).await,
        Err(HubError::Invalid(
            "That is not worn in the off hand. It goes in the main hand.".into()
        ))
    );
    let pistol = direct
        .grant_item(smith, "pistol", &iron, room("pistol").as_deref())
        .await
        .unwrap();
    assert_eq!(
        wear(&town, smith, pistol).await,
        Err(HubError::Invalid(words.into()))
    );
    let dagger = direct
        .grant_item(smith, "dagger", &iron, room("dagger").as_deref())
        .await
        .unwrap();
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert!(
        find(&have, dagger).fits && find(&have, dagger).off,
        "{:?}",
        find(&have, dagger)
    );
    assert_eq!(
        wear_in(&town, smith, plain, 99).await,
        Err(HubError::Invalid(NOT_POSSIBLE.into()))
    );
    // A shield goes into the left hand by nature, takes the plain sword's place there,
    // and guards beside the cuirass for half of itself: 99 + 40 / 2 of a blow is 119.
    let shield = direct
        .grant_item(smith, "shield", &iron, room("shield").as_deref())
        .await
        .unwrap();
    let gear = wear(&town, smith, shield).await.unwrap();
    assert_eq!(gear.dealt, sword_edge);
    assert_eq!(gear.taken, [119, 119, 119, 0, 0, 0, 0, 0, 0]);
    let have = inventory(&smith_conn, smith_s, smith).await;
    let shown = find(&have, shield);
    assert_eq!(
        (shown.place, shown.worn_in, shown.off),
        (PLACE_OFF, PLACE_OFF, false)
    );
    assert_eq!(shown.what, "Off hand");
    assert_eq!(
        shown.does,
        ["Weapon damage taken \u{2212}4%", "Quality 40 of 250"]
    );
    assert!(!find(&have, plain).worn, "the shield took the left hand");

    // The body's places and the accessory (EQUIPMENT.md 10.8): each counts for its share
    // under the one cap. A hood of iron and oak guards the elements (40 on each, 3 of 20:
    // 6); trousers the blows (40, 5 of 20: 10); a ring of ember and quartz deals fire 40
    // and the other elements 10, for half (20 and 5); a cape of rime and quartz takes
    // the same off water. The accessory is one place: the cape worn takes the ring's.
    let hood = direct
        .grant_item(smith, "hood", &iron, room("hood").as_deref())
        .await
        .unwrap();
    let trousers = direct
        .grant_item(smith, "trousers", &iron, room("trousers").as_deref())
        .await
        .unwrap();
    let ring = direct
        .grant_item(
            smith,
            "ring",
            &strings(&["catalyst/ember", "gem/quartz"]),
            room("ring").as_deref(),
        )
        .await
        .unwrap();
    let cape = direct
        .grant_item(
            smith,
            "cape",
            &strings(&["catalyst/rime", "gem/quartz"]),
            room("cape").as_deref(),
        )
        .await
        .unwrap();
    for item in [hood, trousers] {
        wear(&town, smith, item).await.unwrap();
    }
    let gear = wear(&town, smith, ring).await.unwrap();
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert_eq!(
        [hood, trousers, ring].map(|i| find(&have, i).worn_in),
        [
            gm_hub::protocol::PLACE_HEAD,
            gm_hub::protocol::PLACE_LEGS,
            gm_hub::protocol::PLACE_ACCESSORY
        ]
    );
    assert_eq!(find(&have, ring).what, "Accessory");
    assert_eq!(gear.dealt, [165, 0, 0, 155, 5, 5, 5, 5, 5]);
    assert_eq!(
        gear.taken,
        [129, 129, 129, 6, 6, 6, 6, 6, 6],
        "the shield still on"
    );
    let gear = wear(&town, smith, cape).await.unwrap();
    assert_eq!(gear.dealt, sword_edge, "the ring came off: one accessory");
    assert_eq!(gear.taken, [129, 129, 129, 11, 26, 11, 11, 11, 11]);
    assert!(!find(&inventory(&smith_conn, smith_s, smith).await, ring).worn);
    // A thing asked onto a place that is not its own is refused in words.
    assert_eq!(
        wear_in(&town, smith, trousers, gm_hub::protocol::PLACE_HEAD).await,
        Err(HubError::Invalid(
            "That is not worn on the head. It goes on the legs.".into()
        ))
    );
    let reading = wear_in(&town, smith, ring, gm_hub::protocol::PLACE_ACCESSORY)
        .await
        .unwrap();
    assert_eq!(reading.templates[3], "hood");
    assert_eq!(reading.templates[4], "trousers");
    assert_eq!(reading.templates[5], "ring", "the cape came off");
    for item in [hood, trousers, ring] {
        take_off(&town, smith, item).await.unwrap();
    }
    assert_eq!(
        wear_in(&town, smith, shield, PLACE_WEAPON).await,
        Err(HubError::Invalid(
            "That is not worn in the main hand. It goes in the off hand.".into()
        ))
    );
    // The one sword asked into the left hand moves there: the right hand is empty, and
    // the left hand counts for half of it (EQUIPMENT.md 5.5).
    let reading = wear_in(&town, smith, sword, PLACE_OFF).await.unwrap();
    let half = sword_edge.map(|e| e / 2);
    assert_eq!(
        (reading.gear.dealt, reading.gear.taken),
        (half, cuirass_edge)
    );
    assert_eq!(reading.templates, worn3("", "sword", "cuirass"));
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert_eq!(find(&have, sword).worn_in, PLACE_OFF);
    assert!(!find(&have, shield).worn);
    // And back into its own place by a plain Wear.
    let gear = wear(&town, smith, sword).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), (sword_edge, cuirass_edge));
    assert_eq!(
        find(&inventory(&smith_conn, smith_s, smith).await, sword).worn_in,
        PLACE_WEAPON
    );

    // The players' messages (HUB.md 3.8): what the screens ask, in the client's own
    // encoding. Wearing is not among them.
    let players = |op: PlayerEcon| {
        let conn = smith_conn.clone();
        async move {
            match conn
                .player(&PlayerRequest::Econ {
                    session: smith_s,
                    character: smith,
                    op,
                })
                .await
            {
                Ok(PlayerResponse::Econ(reply)) => Ok(reply),
                Err(HubClientError::Refused(e)) => Err(e),
                other => panic!("unexpected {other:?}"),
            }
        }
    };
    match players(PlayerEcon::Inventory).await.unwrap() {
        PlayerEconReply::Holder { coin, items } => {
            assert_eq!(coin, 0);
            assert!(find(&items, sword).worn && find(&items, cuirass).worn);
        }
        other => panic!("{other:?}"),
    }
    // A listing, seen from anywhere, and taken back.
    let listed = |listing: i64| PlayerEconReply::Listings {
        owner: "Smith".into(),
        mine: true,
        listings: vec![ListingSummary {
            id: listing,
            item: ItemSummary {
                worn: false,
                worn_in: PLACE_NONE,
                off: true,
                ..find(&have, plain)
            },
            price: 12_345,
        }],
    };
    let PlayerEconReply::Id(listing) = players(PlayerEcon::StallList {
        item: plain,
        price: 12_345,
    })
    .await
    .unwrap() else {
        panic!("list")
    };
    assert_eq!(
        players(PlayerEcon::StallView { stall: stall.id }).await,
        Ok(listed(listing))
    );
    assert_eq!(
        players(PlayerEcon::StallUnlist { listing }).await,
        Ok(PlayerEconReply::Done)
    );
    assert_eq!(
        players(PlayerEcon::StallUnlist { listing }).await,
        Err(HubError::NotFound)
    );
    let have = inventory(&smith_conn, smith_s, smith).await;
    assert!(have.iter().any(|i| i.id == plain), "back in the inventory");
    // The storage: in, seen there, and out again.
    assert_eq!(
        players(PlayerEcon::StorageDeposit { item: plain }).await,
        Ok(PlayerEconReply::Done)
    );
    match players(PlayerEcon::Storage).await.unwrap() {
        PlayerEconReply::Holder { items, .. } => {
            assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![plain])
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        players(PlayerEcon::StorageWithdraw { item: plain }).await,
        Ok(PlayerEconReply::Done)
    );
    let PlayerEconReply::Id(listing) = players(PlayerEcon::StallList {
        item: plain,
        price: 12_345,
    })
    .await
    .unwrap() else {
        panic!("list again")
    };

    // On its way to another zone a character is nobody's to change (ITEMS.md 3.3): the
    // zone it leaves is refused, so what its ghost fights in is what the hub holds; and
    // the zone it arrives in is told what it wears, read after it became that zone's.
    let HubResponse::Ticket(ticket) = town
        .request(&HubRequest::Handoff {
            character: smith,
            state: smith_state.clone(),
            to_zone: "arena".into(),
            web: false,
        })
        .await
        .unwrap()
    else {
        panic!("handoff")
    };
    assert_eq!(
        take_off(&town, smith, sword).await,
        Err(HubError::Unauthorized)
    );
    assert_eq!(
        take_off(&arena, smith, sword).await,
        Err(HubError::Unauthorized),
        "not there yet"
    );
    let claimed = match arena
        .request(&HubRequest::Claim {
            token: ticket.token,
        })
        .await
        .unwrap()
    {
        HubResponse::Claimed { gear, .. } => gear,
        other => panic!("claim: {other:?}"),
    };
    assert_eq!(
        (claimed.gear.dealt, claimed.gear.taken),
        (sword_edge, cuirass_edge)
    );
    assert_eq!(
        take_off(&town, smith, sword).await,
        Err(HubError::Unauthorized)
    );
    let gear = take_off(&arena, smith, cuirass).await.unwrap();
    assert_eq!((gear.dealt, gear.taken), (sword_edge, [0; 9]));
    // Its stall stands in the town: from the arena it neither lists nor unlists there.
    assert_eq!(
        players(PlayerEcon::StallList {
            item: cuirass,
            price: 5
        })
        .await,
        Err(HubError::NotFound)
    );
    assert_eq!(
        players(PlayerEcon::StallUnlist { listing }).await,
        Err(HubError::NotFound)
    );

    // Readings are numbered, and the largest number is the truth (ITEMS.md 3.3). The
    // character joins the arena again and again (a claim by the zone it is in already)
    // while that same zone puts the cuirass on and takes it off: whatever order the hub
    // does them in, the reading with the largest number says what the hub holds.
    let mut both = 0;
    for round in 0..32u64 {
        let saved = arena
            .request(&HubRequest::Save {
                character: smith,
                state: smith_state.clone(),
                leaving: true,
            })
            .await
            .unwrap();
        assert_eq!(saved, HubResponse::Ok);
        let HubResponse::Ticket(ticket) = smith_conn
            .request(&HubRequest::Enter {
                session: smith_s,
                character: smith,
                zone: "arena".into(),
            })
            .await
            .unwrap()
        else {
            panic!("enter")
        };
        let claim = {
            let arena = arena.clone();
            tokio::spawn(async move {
                match arena
                    .request(&HubRequest::Claim {
                        token: ticket.token,
                    })
                    .await
                {
                    Ok(HubResponse::Claimed { gear, .. }) => gear,
                    other => panic!("claim: {other:?}"),
                }
            })
        };
        let change = {
            let arena = arena.clone();
            tokio::spawn(async move {
                // Sometimes before the claim, sometimes after, sometimes across it.
                tokio::time::sleep(Duration::from_micros(200 * (round % 8))).await;
                change_gear(&arena, smith, cuirass, round % 2 == 0).await
            })
        };
        let mut readings = vec![claim.await.unwrap()];
        // The change is refused while the character is still on its way (the claim had
        // not happened yet): then only the claim's reading exists.
        if let Ok(reading) = change.await.unwrap() {
            readings.push(reading);
            both += 1;
        }
        let latest = readings.iter().max_by_key(|r| r.seq).unwrap();
        let held = direct.gear(smith, &items).await.unwrap().gear;
        assert_eq!(
            latest.gear, held,
            "round {round}: the readings {readings:?} against what the hub holds"
        );
    }
    assert!(both > 0, "no change ever went through beside a claim");

    // An operator's grant into a full inventory is refused: nothing goes to the ground.
    let have = inventory(&other_conn, other_s, other).await.len();
    for _ in have..INVENTORY_SLOTS as usize {
        direct
            .grant_item(other, "sword", &iron, None)
            .await
            .unwrap();
    }
    assert_eq!(
        direct.grant_item(other, "sword", &iron, None).await,
        Err(EconError::Full)
    );
    assert_eq!(
        inventory(&other_conn, other_s, other).await.len(),
        INVENTORY_SLOTS as usize
    );

    // The operator's coin is in the ledger as a grant, and the books are sound: every
    // balance, and everything worn in its wearer's own inventory and in no offer.
    direct.grant_coin_as(smith, 500, "grant", 0).await.unwrap();
    let grants: i64 = sqlx::query_scalar("select count(*) from coin_ledger where reason = 'grant'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    let made: i64 = sqlx::query_scalar("select count(*) from item_moves where reason = 'grant'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    // (Four made for the test, and the swords that filled the other inventory.)
    assert_eq!(grants, 1);
    assert!(made >= 4, "{made}");
    assert_eq!(direct.audit().await, Ok(0));
    // The audit is not blind: a worn item put elsewhere behind the hub's back counts.
    sqlx::query("alter table items disable trigger worn_stays")
        .execute(db.pool())
        .await
        .unwrap();
    sqlx::query(
        "update items set holder_id = (select id from holders where kind = 'storage' limit 1) where id = $1",
    )
    .bind(sword)
    .execute(db.pool())
    .await
    .unwrap();
    assert_eq!(direct.audit().await, Ok(1));
    sqlx::query(
        "update items set holder_id = (select id from holders where kind = 'character' and character_id = $2) where id = $1",
    )
    .bind(sword)
    .bind(smith)
    .execute(db.pool())
    .await
    .unwrap();
    sqlx::query("alter table items enable trigger worn_stays")
        .execute(db.pool())
        .await
        .unwrap();
    assert_eq!(direct.audit().await, Ok(0));

    // A session is all it takes to ask the economy something, so an account may ask only
    // so often (ITEMS.md 4): a hub that allows two a second lets eight through at once
    // and then says it is busy.
    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let cert2 = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr2 = endpoint.local_addr().unwrap();
    let _slow = tokio::spawn(gm_hub::run(
        HubConfig {
            econ_per_second: 2.0,
            party_sweep: std::time::Duration::from_millis(300),
            party_away: std::time::Duration::from_secs(2),
            ..config(content, &items)
        },
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    let client = HubClient::connect_with_cert(addr2, cert2).await.unwrap();
    let HubResponse::Session { session, .. } = client
        .request(&HubRequest::Login {
            email: "Other@example.test".into(),
            password: "correct horse battery".into(),
        })
        .await
        .unwrap()
    else {
        panic!("login")
    };
    let mut answers = Vec::new();
    for _ in 0..12 {
        answers.push(
            econ(&client, session, other, EconOp::Inventory)
                .await
                .is_ok(),
        );
    }
    assert!(answers[..8].iter().all(|ok| *ok), "{answers:?}");
    assert!(!answers[9] && !answers[11], "{answers:?}");
    assert_eq!(
        econ(&client, session, other, EconOp::Inventory).await,
        Err(HubError::Busy)
    );
}

/// Stacks (MODES.md 11): a grant lands on the stack carried and stops at the cap; the
/// inventory says how many; the hub's reading carries the stacks; a zone's `Consume` lowers
/// them and answers the reading; a stall sells a stack onto the buyer's, and past the
/// buyer's cap the sale is refused in words with nothing moved.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stacks_merge_to_the_cap_and_are_spent_through_the_zone() {
    let _database = DATABASE.lock().await;
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return;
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
    let _hub = tokio::spawn(gm_hub::run(
        config(content.clone(), &items),
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    let direct = Economy::new(db.pool().clone()).with_stacks(&items);

    let town = zone(addr, &cert, "town").await;
    let (smith_conn, smith_s, smith, _) = player(addr, &cert, &town, "town", "Smith").await;
    let (other_conn, other_s, other, _) = player(addr, &cert, &town, "town", "Other").await;
    // (Nothing leaves a character before the Yard, ECONOMY.md 9.2: both are past it.)
    for id in [smith, other] {
        let passed = db.trial_pass(id, "yard", &"town".to_string(), 1).await;
        assert!(passed.is_ok(), "{passed:?}");
    }

    // A grant lands on the stack carried, up to the cap of 30 balls.
    let balls = direct.grant_stack(smith, "ball", 10).await.unwrap();
    assert_eq!(direct.grant_stack(smith, "ball", 15).await.unwrap(), balls);
    assert_eq!(
        direct.grant_stack(smith, "ball", 10).await,
        Err(EconError::Invalid(
            "That is too many. The most one can carry is Musket Ball \u{d7}30.".into()
        ))
    );
    let kits = direct.grant_stack(smith, "kit", 2).await.unwrap();
    assert!(matches!(
        direct.grant_stack(smith, "sword", 1).await,
        Err(EconError::Malformed(_))
    ));
    let EconReply::Holder { items: carried, .. } =
        econ(&smith_conn, smith_s, smith, EconOp::Inventory)
            .await
            .unwrap()
    else {
        panic!("inventory")
    };
    assert_eq!(carried.len(), 2, "one row a stack: {carried:?}");
    let ball = carried.iter().find(|i| i.id == balls).unwrap();
    assert_eq!((ball.quantity, ball.cap), (25, 30));
    assert_eq!(ball.what, "Supplies");
    assert_eq!(ball.place, PLACE_NONE);
    let kit = carried.iter().find(|i| i.id == kits).unwrap();
    assert_eq!((kit.quantity, kit.cap), (2, 5));
    assert_eq!(kit.does, ["Heals 30 health"]);
    assert_eq!(
        ball.does,
        ["Goes into the Musket by itself from your inventory"],
        "a stack of rounds says which gun it loads (MODES.md 10.2)"
    );

    // The reading carries the stacks, as a zone takes them, and the item bar (LOOK.md
    // 3.2): never arranged, it is the kit on the first cell.
    let r = direct.gear(smith, &items).await.unwrap();
    let (stacks, bar) = (r.stacks, r.bar);
    let find = |stacks: &[gm_hub::economy::Stack], t: &str| {
        stacks
            .iter()
            .find(|s| s.template == t)
            .map(|s| (s.quantity, s.heals))
    };
    assert_eq!(find(&stacks, "ball"), Some((25, None)));
    assert_eq!(find(&stacks, "kit"), Some((2, Some(30))));
    let kit_first = vec![Some("kit".to_string()), None, None, None];
    assert_eq!(bar, kit_first);
    assert_eq!(
        econ(&smith_conn, smith_s, smith, EconOp::Bar).await,
        Ok(EconReply::Bar(kit_first.clone()))
    );
    let bar = direct.gear(other, &items).await.unwrap().bar;
    assert_eq!(bar, vec![None; 4], "nothing carried, nothing on the bar");
    // Arranged by the player: kept as set, even for a stack not carried; gear is refused,
    // and so is a bar of another size.
    let arranged = vec![
        None,
        Some("kit".to_string()),
        None,
        Some("ball".to_string()),
    ];
    assert_eq!(
        econ(
            &smith_conn,
            smith_s,
            smith,
            EconOp::SetBar {
                cells: arranged.clone()
            }
        )
        .await,
        Ok(EconReply::Done)
    );
    assert_eq!(
        econ(&smith_conn, smith_s, smith, EconOp::Bar).await,
        Ok(EconReply::Bar(arranged.clone()))
    );
    let bar = direct.gear(smith, &items).await.unwrap().bar;
    assert_eq!(bar, arranged);
    assert!(matches!(
        econ(
            &smith_conn,
            smith_s,
            smith,
            EconOp::SetBar {
                cells: vec![Some("sword".to_string()), None, None, None]
            }
        )
        .await,
        Err(HubError::Invalid(_))
    ));
    assert!(matches!(
        econ(
            &smith_conn,
            smith_s,
            smith,
            EconOp::SetBar {
                cells: vec![None, None, None]
            }
        )
        .await,
        Err(HubError::Invalid(_))
    ));
    assert!(
        matches!(
            econ(
                &smith_conn,
                smith_s,
                smith,
                EconOp::SetBar {
                    cells: vec![Some("kit".to_string()), Some("kit".to_string()), None, None]
                }
            )
            .await,
            Err(HubError::Invalid(_))
        ),
        "a kind sits on one cell"
    );
    let cleared = vec![None; 4];
    assert_eq!(
        econ(
            &smith_conn,
            smith_s,
            smith,
            EconOp::SetBar {
                cells: cleared.clone()
            }
        )
        .await,
        Ok(EconReply::Done)
    );
    assert_eq!(
        econ(&smith_conn, smith_s, smith, EconOp::Bar).await,
        Ok(EconReply::Bar(cleared)),
        "an emptied bar stays empty: the default is for a bar never arranged"
    );
    assert_eq!(
        econ(
            &smith_conn,
            smith_s,
            smith,
            EconOp::SetBar {
                cells: kit_first.clone()
            }
        )
        .await,
        Ok(EconReply::Done)
    );

    // The zone spent rounds: the hub follows and answers the reading after. More than is
    // carried: refused (logged), and the reading says what is.
    let consume = |item: i64, quantity: u32| {
        zone_econ(
            &town,
            ZoneEconOp::Consume {
                character: smith,
                item,
                quantity,
            },
        )
    };
    let EconReply::Gear(reading) = consume(balls, 5).await.unwrap() else {
        panic!("consume")
    };
    let read = |r: &GearReading, t: &str| {
        r.stacks
            .iter()
            .find(|s| s.template == t)
            .map(|s| s.quantity)
    };
    assert_eq!(read(&reading, "ball"), Some(20));
    let EconReply::Gear(reading) = consume(balls, 25).await.unwrap() else {
        panic!("consume")
    };
    assert_eq!(
        read(&reading, "ball"),
        Some(20),
        "nothing moved past what is carried"
    );
    let EconReply::Gear(reading) = consume(balls, 20).await.unwrap() else {
        panic!("consume")
    };
    assert_eq!(read(&reading, "ball"), None, "a stack spent is gone");
    assert_eq!(read(&reading, "kit"), Some(2));

    // The quartermaster: a stack listed at a stall goes onto the buyer's stack; past the
    // buyer's cap the sale is refused before any coin moves.
    let EconReply::Stall(stall) = zone_econ(
        &town,
        ZoneEconOp::StallOpen {
            character: other,
            tile_x: 1,
            tile_y: 1,
        },
    )
    .await
    .unwrap() else {
        panic!("stall")
    };
    let first = direct.grant_stack(other, "pistol_round", 16).await.unwrap();
    let EconReply::Id(listing) = econ(
        &other_conn,
        other_s,
        other,
        EconOp::StallList {
            item: first,
            price: 1,
        },
    )
    .await
    .unwrap() else {
        panic!("list")
    };
    // A second stack for the stall: the first is listed (its holder is the stall's), so
    // the grant makes a new row, which is then listed too.
    let second = direct.grant_stack(other, "pistol_round", 16).await.unwrap();
    assert_ne!(first, second);
    let EconReply::Id(listing2) = econ(
        &other_conn,
        other_s,
        other,
        EconOp::StallList {
            item: second,
            price: 1,
        },
    )
    .await
    .unwrap() else {
        panic!("list")
    };
    direct.grant_coin(smith, 100, 0).await.unwrap();
    direct.grant_stack(smith, "pistol_round", 40).await.unwrap();
    let buy = |listing: i64| {
        zone_econ(
            &town,
            ZoneEconOp::StallBuy {
                character: smith,
                stall: stall.id,
                listing,
                price: 1,
            },
        )
    };
    let EconReply::Gear(reading) = buy(listing).await.unwrap() else {
        panic!("buy")
    };
    assert_eq!(read(&reading, "pistol_round"), Some(56), "16 onto 40");
    assert_eq!(
        reading
            .stacks
            .iter()
            .filter(|s| s.template == "pistol_round")
            .count(),
        1,
        "one row"
    );
    assert_eq!(
        buy(listing2).await,
        Err(HubError::Invalid(gm_hub::economy::at_the_cap(
            "pistol_round",
            64
        ))),
        "56 + 16 is past 64"
    );
    let EconReply::Holder { coin, .. } = econ(&smith_conn, smith_s, smith, EconOp::Inventory)
        .await
        .unwrap()
    else {
        panic!("inventory")
    };
    assert_eq!(coin, 99, "one sale paid, the refused one not");
    let audit = direct.audit().await.unwrap();
    assert_eq!(audit, 0, "the books balance");
}

/// A session takes what a player has (ECONOMY.md 10), whichever encoding it speaks: the
/// requests of `EconOp` that no screen asks are refused, a craft with no forge and no fee
/// first of all, and a contract, which would move coin between two characters who never
/// met. The forge's own path, through the zone, makes the thing and burns its fee.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_asks_only_what_a_player_has() {
    let _database = DATABASE.lock().await;
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return;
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
    let _hub = tokio::spawn(gm_hub::run(
        config(content, &items),
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    let direct = Economy::new(db.pool().clone());
    let town = zone(addr, &cert, "town").await;
    let (smith_conn, smith_s, smith, _) = player(addr, &cert, &town, "town", "Smith").await;
    let (_, _, other, _) = player(addr, &cert, &town, "town", "Other").await;
    direct.grant_coin_as(smith, 500, "grant", 0).await.unwrap();
    direct.grant_coin_as(other, 500, "grant", 0).await.unwrap();
    let made = ["core/iron", "frame/oak"];
    let EconReply::Ids(parts) = zone_econ(
        &town,
        ZoneEconOp::GrantComponents {
            grants: made.iter().map(|m| (smith, m.to_string())).collect(),
            reference: 1,
        },
    )
    .await
    .unwrap() else {
        panic!("grant")
    };
    let asks = |op: EconOp| econ(&smith_conn, smith_s, smith, op);
    let refused = Err(HubError::Unauthorized);

    // The craft: the parts are the character's and make a sword; a session may not say so.
    let craft = EconOp::Craft {
        template: "sword".into(),
        components: parts.clone(),
    };
    assert_eq!(asks(craft).await, refused);
    assert_eq!(inventory(&smith_conn, smith_s, smith).await.len(), 2);

    // The contract: neither posted by a session nor accepted by one. One that is on the
    // books takes nobody's coin.
    let post = EconOp::ContractPost {
        instance: "nowhere".into(),
        price: 1,
        collateral: 400,
    };
    assert_eq!(asks(post).await, refused);
    let contract = direct
        .contract_post(other, "nowhere", 1, 400)
        .await
        .unwrap();
    let accept = EconOp::ContractAccept {
        contract,
        sellers: vec![smith],
    };
    assert_eq!(asks(accept).await, refused);
    assert_eq!(direct.inventory(smith).await.unwrap().0, 500);
    assert_eq!(direct.inventory(other).await.unwrap().0, 500);

    // And the rest that has no screen.
    for op in [
        EconOp::Decompose { item: parts[0] },
        EconOp::StallClose,
        EconOp::BuyOrderPost {
            material: "core/iron".into(),
            price: 1,
            quantity: 1,
        },
        EconOp::BuyOrderFill {
            order: 1,
            item: parts[0],
        },
        EconOp::BuyOrderCancel { order: 1 },
        EconOp::ContractCancel { contract },
        EconOp::ChestDeposit {
            chest: 1,
            item: parts[0],
        },
        EconOp::ChestWithdraw {
            chest: 1,
            item: parts[0],
        },
    ] {
        assert_eq!(asks(op.clone()).await, refused, "{op:?}");
    }

    // The forge: the zone saw the smith at one, the fee is the one it was shown, and it is
    // burned.
    let fee = items.craft_fee("sword", made).expect("a sword is forged");
    assert!(fee > 0);
    let burned = direct.supply().await.unwrap().burned;
    let forged = zone_econ(
        &town,
        ZoneEconOp::Forge {
            character: smith,
            template: "sword".into(),
            components: parts,
            fee,
        },
    )
    .await;
    assert!(matches!(forged, Ok(EconReply::Id(_))), "{forged:?}");
    assert_eq!(direct.supply().await.unwrap().burned, burned + fee);
    assert_eq!(direct.inventory(smith).await.unwrap().0, 500 - fee);
    assert_eq!(direct.audit().await, Ok(0));
}
