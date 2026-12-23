//! The journey over the real protocol (START.md 5): a hub, the town zone and a client
//! driven by hand. A joiner is told where its character stands, and again when the hub's
//! reading moves it; the content it is sent carries the stages; what is on the wire and
//! not built yet is answered in words. Needs `GM_TEST_DATABASE_URL` (a Postgres the test
//! may wipe); without it the database test is skipped.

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
use gm_server::zone::words;
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneWorld};
use quinn::rustls::pki_types::CertificateDer;

const TOWN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/town.bsp"
);
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "journey-zone-secret";

/// The zone's side of one client, read by hand: the control stream after the handshake.
struct Wire {
    _endpoint: quinn::Endpoint,
    _conn: quinn::Connection,
    send: quinn::SendStream,
    recv: quinn::RecvStream,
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
        let (mut send, mut recv) = conn.open_bi().await.unwrap();
        let hello = FromClient::Hello {
            version: PROTOCOL_VERSION as u16,
            name: name.to_string(),
            token: bitcode::encode(&ticket.token),
            build: None,
            team: 0,
        };
        control::send(&mut send, &hello).await.unwrap();
        match control::recv(&mut recv).await.unwrap() {
            Some(FromZone::Welcome { .. }) => {}
            other => panic!("{name}: no welcome: {other:?}"),
        }
        let (pack, worn) = match control::recv(&mut recv).await.unwrap() {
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
                match control::recv(&mut self.recv).await {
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_joiner_is_told_its_journey() {
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return;
    };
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
    let mut world = ZoneWorld::load(Path::new(TOWN)).expect("town.bsp is built");
    let first = world.spawns.remove(0);
    world.first_spawns = vec![first];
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
            tuning_file: None,
            wild: true,
            ..ZoneConfig::default()
        },
        world.clone(),
        zone_endpoint,
        std::future::pending(),
    ));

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
    wire.say(FromClient::Altar).await;
    let rite = |m| match m {
        FromZone::Rite(r) => Some(r),
        _ => None,
    };
    assert_eq!(
        wire.next("the altar's answer", rite).await,
        Err(words::NOT_BUILT.to_string())
    );
    wire.say(FromClient::Bind { item: None }).await;
    assert_eq!(
        wire.next("the bind's answer", rite).await,
        Err(words::NOT_BUILT.to_string())
    );
    wire.say(FromClient::Practice(PracticeAsk::Begin)).await;
    let practice = wire
        .next("the practice ground's answer", |m| match m {
            FromZone::Practice(r) => Some(r),
            _ => None,
        })
        .await;
    assert_eq!(practice, Err(words::NOT_BUILT.to_string()));
    // A change of build in the world is still refused as it was (MATRIX.md 20).
    wire.say(FromClient::Respec(BuildChoice::Body(choice)))
        .await;
    let respec = wire
        .next("the respec's answer", |m| match m {
            FromZone::RespecResult(r) => Some(r),
            _ => None,
        })
        .await;
    assert_eq!(respec, Err(words::BUILD_IS_SET.to_string()));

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
    assert_eq!(
        worn.locked,
        gm_core::build::locked::TRICK | gm_core::build::locked::SPELL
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
    let off = glam::Vec2::new(at[0], at[1]).distance(first.origin.truncate());
    assert!(off < 40.0, "arrived {off} units from the first spawn");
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
