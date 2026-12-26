//! Phase 4 acceptance (PLAN.md 11.8, HUB.md 5): login → zone → handoff → logout over the real
//! protocol on loopback, with the character's location checked in the database at every step.
//! Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it the test is skipped.

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gm_bot::{Behaviour, BotConfig, HubFlowConfig, run_hub_flow};
use gm_core::tick::TickRate;
use gm_hub::protocol::LocationSummary;
use gm_hub::{Db, HubConfig, HubKey};
use gm_net::transport::{Identity, hub_server_config, server_config};
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneWorld};

const ARENA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/arena.bsp"
);
const MAPS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const BUDGETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../budgets.toml");
const SECRET: &str = "test-zone-secret";

fn hub_budget(key: &str) -> f64 {
    let text = std::fs::read_to_string(BUDGETS).expect("budgets.toml");
    let mut in_hub = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_hub = line == "[hub]";
            continue;
        }
        if in_hub
            && let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            return v
                .split('#')
                .next()
                .unwrap()
                .trim()
                .parse()
                .expect("numeric budget");
        }
    }
    panic!("budgets.toml has no [hub] {key}");
}

async fn start_zone(
    id: &str,
    hub_addr: std::net::SocketAddr,
    hub_cert: Vec<u8>,
    content: gm_core::build::ContentPack,
    web: bool,
) -> (
    std::net::SocketAddr,
    tokio::task::JoinHandle<anyhow::Result<gm_server::ZoneReport>>,
) {
    let identity = Identity::generate(&["localhost"]).unwrap();
    let world = Arc::new(ZoneWorld::load(Path::new(ARENA)).unwrap());
    let endpoint = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    // A WebTransport listener beside the QUIC endpoint (WEB.md 2): the hub is told of it.
    let web = if web {
        let (endpoint, addr) = gm_net::link::web_listener(
            "127.0.0.1:0".parse().unwrap(),
            None,
            None,
            gm_net::transport::web_transport_config(),
        )
        .await
        .expect("web listener");
        Some((
            gm_server::WebListener {
                endpoint,
                origins: Vec::new(),
            },
            addr,
        ))
    } else {
        None
    };
    let link = HubLink::connect(HubLinkConfig {
        addr: hub_addr,
        cert_der: hub_cert,
        zone: id.to_string(),
        secret: SECRET.into(),
        map: world.name.clone(),
        map_hash: world.hash,
        public_addr: addr,
        zone_cert_der: identity.cert_der().to_vec(),
        web: web.as_ref().map(|(_, addr)| addr.clone()),
        min_trust: 0,
        requires: Vec::new(),
        max_players: 64,
    })
    .await
    .expect("zone registers");
    let cfg = ZoneConfig {
        max_ticks: Some(64 * 40),
        report_every: Duration::from_secs(5),
        content,
        hub: Some(link),
        ..ZoneConfig::default()
    };
    let task = tokio::spawn(gm_server::run_with_web(
        cfg,
        world,
        endpoint,
        web.map(|(listener, _)| listener),
        std::future::pending(),
    ));
    (addr, task)
}

/// How much of the time the machine keeps from whoever asks for it: a thread that wants to
/// run once a millisecond, and how late it comes to it. Next to nothing on a quiet machine.
struct Kept {
    over: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<f64>,
}

impl Kept {
    fn watch() -> Kept {
        const NAP: Duration = Duration::from_millis(1);
        let over = Arc::new(AtomicBool::new(false));
        let seen = over.clone();
        let thread = std::thread::spawn(move || {
            let (began, mut late) = (Instant::now(), Duration::ZERO);
            while !seen.load(Ordering::Relaxed) {
                let asked = Instant::now();
                std::thread::sleep(NAP);
                late += asked.elapsed().saturating_sub(NAP);
            }
            late.as_secs_f64() / began.elapsed().as_secs_f64().max(1e-3)
        });
        Kept { over, thread }
    }

    /// The share of the time since the watch began, 0 to 1.
    fn share(self) -> f64 {
        self.over.store(true, Ordering::Relaxed);
        self.thread.join().expect("the watch")
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn login_zone_handoff_logout_round_trip() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");

    // The hub.
    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let hub_cert = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let hub_addr = endpoint.local_addr().unwrap();
    let hub_cfg = HubConfig {
        zone_secret: SECRET.into(),
        content: content.clone(),
        key: HubKey::generate(),
        session_secs: 3600,
        auth_per_minute: 100.0,
        accounts_per_day: 1000,
        econ_per_second: 1000.0,
        party_sweep: std::time::Duration::from_millis(300),
        party_away: std::time::Duration::from_secs(2),
        items: Default::default(),
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-models-{}", std::process::id())),
        ingest: gm_hub::IngestMode::InProcess(gm_ingest::in_process),
        ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
        start_zone: None,
        blurbs: Vec::new(),
    };
    // Browsers reach the hub through a WebTransport listener beside the QUIC endpoint.
    let (hub_web_endpoint, hub_web) = gm_net::link::web_listener(
        "127.0.0.1:0".parse().unwrap(),
        None,
        None,
        gm_net::transport::hub_transport_config(),
    )
    .await
    .expect("hub web listener");
    let hub_task = tokio::spawn(gm_hub::run_with_web(
        hub_cfg,
        db.clone(),
        endpoint,
        Some((hub_web_endpoint, Vec::new())),
        std::future::pending(),
    ));

    // Two zones on the same map.
    let (_a, zone_a) = start_zone(
        "arena-a",
        hub_addr,
        hub_cert.clone(),
        content.clone(),
        false,
    )
    .await;
    let (_b, zone_b) =
        start_zone("arena-b", hub_addr, hub_cert.clone(), content.clone(), true).await;

    // The trip: register, create a character, enter A, travel to B after 3 s, play 3 s more,
    // log out. Meanwhile the character's location is checked at the hub.
    bots::mark("pezo@example.com", "correct horse battery").await;
    let kept = Kept::watch();
    let started = Instant::now();
    let flow = tokio::spawn(run_hub_flow(HubFlowConfig {
        hub: hub_addr,
        hub_cert_der: hub_cert.clone(),
        email: "pezo@example.com".into(),
        password: "correct horse battery".into(),
        register: true,
        character: "Marko".into(),
        preset: "blade".into(),
        zone: "arena-a".into(),
        travel_after: Some(Duration::from_secs(3)),
        travel_to: Some("arena-b".into()),
        maps_dir: MAPS_DIR.into(),
        bot: BotConfig {
            name: String::new(),
            seed: 5,
            behaviour: Behaviour::Wander,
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
        play: Duration::from_secs(7),
        list_for_hire: None,
        sell_at: None,
        trade_for: None,
        hire: 0,
        land: None,
    }));

    // Poll the database for the expected locations (event-driven on the hub's side; the test
    // only reads).
    async fn wait_for(db: &Db, name: &str, want: &dyn Fn(&LocationSummary) -> bool, what: &str) {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let rows = db.characters_of(1).await.unwrap_or_default();
            if let Some(r) = rows.iter().find(|r| r.name == name)
                && want(&r.summary().location)
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}: {rows:?}"
            );
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
    wait_for(
        &db,
        "Marko",
        &|l| matches!(l, LocationSummary::Zone(z) if z == "arena-a"),
        "claim in A",
    )
    .await;
    let t_in_a = started.elapsed();
    wait_for(
        &db,
        "Marko",
        &|l| matches!(l, LocationSummary::Zone(z) if z == "arena-b"),
        "claim in B",
    )
    .await;
    let t_in_b = started.elapsed();
    wait_for(
        &db,
        "Marko",
        &|l| matches!(l, LocationSummary::Offline),
        "logout",
    )
    .await;
    let t_offline = started.elapsed();

    let report = flow.await.unwrap().expect("hub flow");
    println!(
        "round trip: in A after {:.0} ms, in B after {:.0} ms, offline after {:.0} ms; login {:.0} ms enter {:.0} ms travel {:.0} ms logout {:.0} ms; zones {:?}",
        t_in_a.as_secs_f64() * 1000.0,
        t_in_b.as_secs_f64() * 1000.0,
        t_offline.as_secs_f64() * 1000.0,
        report.login_ms,
        report.enter_ms,
        report.travel_ms,
        report.logout_ms,
        report.zones
    );
    assert_eq!(
        report.zones.len(),
        2,
        "played in two zones: {:?}",
        report.zones
    );
    assert!(report.zones[0].starts_with("arena-a:"));
    assert!(report.zones[1].starts_with("arena-b:"));
    for r in &report.reports {
        assert!(
            r.client.snapshots > 60,
            "{}: {} snapshots",
            r.name,
            r.client.snapshots
        );
        assert_eq!(r.client.decode_errors, 0);
        // A wandering bot covers ground: it was spawned somewhere it can stand, not at the
        // origin of a map its saved position does not belong to.
        assert!(
            r.travelled > 200.0,
            "{} moved {:.0} u in its zone",
            r.name,
            r.travelled
        );
    }
    // The position persisted in B is where the bot was, not the spawn's origin.
    let rows = db.characters_of(1).await.unwrap();
    let marko = rows.iter().find(|r| r.name == "Marko").unwrap();
    assert_eq!(marko.summary().location, LocationSummary::Offline);
    // What follows is asked of the hub and the zones, not of a machine that was elsewhere: a
    // dozen builds beside the test made four seconds of the hub's trip, and four of the
    // seven played.
    let kept = kept.share();
    assert!(
        marko.play_seconds as f64 >= 5.0 * (1.0 - kept),
        "play seconds {}, {:.0}% of the time the machine's",
        marko.play_seconds,
        kept * 100.0
    );
    // Budgets (HUB.md 5): the hub's part of the trip, excluding the seconds spent playing.
    let budget = hub_budget("round_trip_ms");
    let hub_ms = report.login_ms + report.enter_ms + report.travel_ms + report.logout_ms;
    assert!(
        hub_ms * (1.0 - kept) < budget,
        "hub round trip {hub_ms:.0} ms, {:.0}% of it the machine's, over {budget} ms",
        kept * 100.0
    );

    // A second login with the right password works, the wrong one does not, and a stolen
    // ticket cannot be used twice (the zone remembers the nonce).
    let hub = gm_hub::HubClient::connect_with_cert(hub_addr, hub_cert.clone())
        .await
        .unwrap();
    let wrong = hub
        .request(&gm_hub::protocol::HubRequest::Login {
            email: "pezo@example.com".into(),
            password: "wrong".into(),
        })
        .await;
    assert!(matches!(
        wrong,
        Err(gm_hub::HubClientError::Refused(
            gm_hub::protocol::HubError::Credentials
        ))
    ));
    let session = match hub
        .request(&gm_hub::protocol::HubRequest::Login {
            email: "PEZO@example.com ".into(),
            password: "correct horse battery".into(),
        })
        .await
        .unwrap()
    {
        gm_hub::protocol::HubResponse::Session { session, .. } => session,
        other => panic!("{other:?}"),
    };
    let ticket = match hub
        .request(&gm_hub::protocol::HubRequest::Enter {
            session,
            character: report.character,
            zone: "arena-a".into(),
        })
        .await
        .unwrap()
    {
        gm_hub::protocol::HubResponse::Ticket(t) => t,
        other => panic!("{other:?}"),
    };
    // Entering twice while the first ticket is unclaimed is refused (the character is in
    // transit), and the transit is recoverable after the abandon age.
    let again = hub
        .request(&gm_hub::protocol::HubRequest::Enter {
            session,
            character: report.character,
            zone: "arena-b".into(),
        })
        .await;
    assert!(matches!(
        again,
        Err(gm_hub::HubClientError::Refused(
            gm_hub::protocol::HubError::Busy
        ))
    ));
    assert_eq!(ticket.zone, "arena-a");
    hub.ok(&gm_hub::protocol::HubRequest::Logout { session })
        .await
        .unwrap();
    hub.close();

    // WEB.md 7: what a browser does, without a browser. The players' messages (HUB.md 3.8)
    // on the streams of a WebTransport session to the hub's web listener; the ticket names
    // the zone's web listener; the zone is entered through it; a zone without one is
    // refused to a browser.
    {
        use gm_hub::player::{self, PlayerRequest as HubRequest, PlayerResponse as HubResponse};
        use gm_net::control;
        let (_endpoint, hub) =
            gm_net::link::web_connect(&hub_web, gm_net::transport::hub_transport_config())
                .await
                .expect("WebTransport session to the hub");
        let ask = async |req: HubRequest| -> HubResponse {
            let (mut send, mut recv) = hub.open_bi().await.expect("stream");
            send.write_all(&player::PREAMBLE).await.expect("preamble");
            control::send_any(&mut send, &req).await.expect("request");
            let _ = send.finish();
            // The hub's version of the players' messages first, then its answer.
            let version = control::recv_frame(&mut recv).await.expect("version");
            assert_eq!(version.as_deref(), Some(&[player::PLAYER_VERSION][..]));
            control::recv_any(&mut recv)
                .await
                .expect("response")
                .expect("an answer")
        };
        let session = match ask(HubRequest::Register {
            email: "web@example.com".into(),
            password: "a browser's password".into(),
        })
        .await
        {
            HubResponse::Session { session, .. } => session,
            other => panic!("{other:?}"),
        };
        bots::mark("web@example.com", "a browser's password").await;
        let character = match ask(HubRequest::CreateCharacter {
            session,
            name: "Webby".into(),
            build: gm_hub::protocol::BuildChoice::Preset("blade".into()),
        })
        .await
        {
            HubResponse::Character(c) => c.id,
            other => panic!("{other:?}"),
        };
        // A zone without a web listener is not somewhere a browser is sent: the hub says
        // so, and no transit is left hanging.
        match ask(HubRequest::Enter {
            session,
            character,
            zone: "arena-a".into(),
        })
        .await
        {
            HubResponse::Err(gm_hub::protocol::HubError::Invalid(why)) => {
                assert!(why.contains("browser"), "{why}")
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            ask(HubRequest::Logout { session }).await,
            HubResponse::Ok
        ));
        let (session, account) = match ask(HubRequest::Login {
            email: "web@example.com".into(),
            password: "a browser's password".into(),
        })
        .await
        {
            HubResponse::Session { session, account } => (session, account),
            other => panic!("{other:?}"),
        };
        let ticket = match ask(HubRequest::Enter {
            session,
            character,
            zone: "arena-b".into(),
        })
        .await
        {
            HubResponse::Ticket(t) => t,
            other => panic!("{other:?}"),
        };
        let web = ticket
            .web
            .clone()
            .expect("arena-b advertises its web listener");
        let bsp = Arc::new(gm_bsp::Bsp::load(Path::new(ARENA)).unwrap());
        let (report, _, map) = gm_bot::run_bot_web(
            &web,
            BotConfig {
                name: String::new(),
                seed: 9,
                behaviour: Behaviour::Wander,
                rate: TickRate::COMBAT,
                run_ticks: 128,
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
            bitcode::encode(&ticket.token),
            move |_| Ok(bsp.clone()),
            std::future::pending(),
        )
        .await
        .expect("a WebTransport client plays in the zone");
        assert_eq!(map, "arena");
        assert!(report.client.snapshots > 60, "{}", report.client.snapshots);
        assert_eq!(report.client.decode_errors, 0);
        let rows = db.characters_of(account).await.unwrap();
        assert!(
            rows.iter().any(|r| r.name == "Webby"),
            "the web account's character is in the database: {rows:?}"
        );
        assert!(matches!(
            ask(HubRequest::Logout { session }).await,
            HubResponse::Ok
        ));
        hub.close(0, b"bye");
    }

    claimed_elsewhere_is_read(hub_addr, &hub_cert).await;
    played_here_instead(hub_addr, &hub_cert).await;

    hub_task.abort();
    zone_a.abort();
    zone_b.abort();
}

/// In the zone at `addr` by a ticket's token: the connection, and what the zone says.
async fn stand(
    addr: std::net::SocketAddr,
    cert_der: Vec<u8>,
    token: Vec<u8>,
) -> (quinn::Endpoint, quinn::SendStream, gm_net::control::Reader) {
    use gm_net::control::{self, FromClient, FromZone};
    use gm_net::transport::{SERVER_NAME, client_config};
    let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    endpoint.set_default_client_config(client_config(&[cert_der.into()]).unwrap());
    let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
    let (mut send, recv) = conn.open_bi().await.unwrap();
    let hello = FromClient::Hello {
        version: gm_net::PROTOCOL_VERSION as u16,
        name: String::new(),
        token,
        build: None,
        team: 0,
    };
    control::send(&mut send, &hello).await.unwrap();
    let mut recv = control::Reader::new(recv);
    let first: Option<FromZone> = recv.recv().await.unwrap();
    assert!(matches!(first, Some(FromZone::Welcome { .. })), "{first:?}");
    (endpoint, send, recv)
}

/// A character that another zone claims is gone from where it stood, and a client that is
/// still connected there has read why before its connection is closed. (The game's own client
/// hangs up as it takes the ticket; this one uses it and stays.)
async fn claimed_elsewhere_is_read(hub_addr: std::net::SocketAddr, hub_cert: &[u8]) {
    use gm_hub::protocol::{BuildChoice, HubRequest, HubResponse};
    use gm_net::control::{self, FromClient, FromZone};

    let hub = gm_hub::HubClient::connect_with_cert(hub_addr, hub_cert.to_vec())
        .await
        .unwrap();
    let register = HubRequest::Register {
        email: "stays@example.com".into(),
        password: "a long password".into(),
    };
    let Ok(HubResponse::Session { session, .. }) = hub.request(&register).await else {
        panic!("no account");
    };
    bots::mark("stays@example.com", "a long password").await;
    let create = HubRequest::CreateCharacter {
        session,
        name: "Stays".into(),
        build: BuildChoice::Preset("blade".into()),
    };
    let Ok(HubResponse::Character(c)) = hub.request(&create).await else {
        panic!("no character");
    };
    let enter = HubRequest::Enter {
        session,
        character: c.id,
        zone: "arena-a".into(),
    };
    let Ok(HubResponse::Ticket(ticket)) = hub.request(&enter).await else {
        panic!("no ticket");
    };
    let token = bitcode::encode(&ticket.token);
    let (_old, mut send, mut recv) = stand(ticket.addr, ticket.cert_der.clone(), token).await;
    control::send(&mut send, &FromClient::Travel("arena-b".into()))
        .await
        .unwrap();
    // The way to the other zone, taken with the old connection still up.
    let mut there = None;
    let why = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            match recv.recv().await {
                Ok(Some(FromZone::TravelTicket {
                    addr,
                    cert_der,
                    token,
                    ..
                })) => there = Some(stand(addr.parse().unwrap(), cert_der, token).await),
                Ok(Some(FromZone::Kick(why))) => return Ok(why),
                Ok(Some(_)) => {}
                Ok(None) => return Err("the stream ended".to_string()),
                Err(e) => return Err(e.to_string()),
            }
        }
    })
    .await
    .expect("the old zone lets go");
    assert!(there.is_some(), "it entered the other zone");
    assert_eq!(
        why.as_deref(),
        Ok(gm_words::w(gm_words::W::SaidKickedElsewhereText))
    );
    hub.ok(&HubRequest::Logout { session }).await.unwrap();
    hub.close();
}

/// The same character in two windows (HUB.md 3, `PlayHere`): the second is refused while the
/// first plays, asks for it to be played there instead, and is let in as soon as the zone has
/// saved it; the first has read why before its connection is closed. Another account's
/// character is nobody's to take.
async fn played_here_instead(hub_addr: std::net::SocketAddr, hub_cert: &[u8]) {
    use gm_hub::protocol::{BuildChoice, HubError, HubRequest, HubResponse};
    use gm_net::control::FromZone;

    let connect = || gm_hub::HubClient::connect_with_cert(hub_addr, hub_cert.to_vec());
    let (first, second) = (connect().await.unwrap(), connect().await.unwrap());
    let session = async |hub: &gm_hub::HubClient, name: &str, new: bool| {
        let (email, password) = (format!("{name}@example.com"), "a long password".to_string());
        let request = if new {
            HubRequest::Register { email, password }
        } else {
            HubRequest::Login { email, password }
        };
        match hub.request(&request).await {
            Ok(HubResponse::Session { session, .. }) => session,
            other => panic!("{other:?}"),
        }
    };
    let here = session(&first, "windows", true).await;
    bots::mark("windows@example.com", "a long password").await;
    let create = HubRequest::CreateCharacter {
        session: here,
        name: "Windowed".into(),
        build: BuildChoice::Preset("blade".into()),
    };
    let Ok(HubResponse::Character(c)) = first.request(&create).await else {
        panic!("no character");
    };
    let enter = |session| HubRequest::Enter {
        session,
        character: c.id,
        zone: "arena-a".into(),
    };
    let play_here = |session| HubRequest::PlayHere {
        session,
        character: c.id,
    };
    // With nobody playing it there is nobody to send away, and that is no fault.
    first.ok(&play_here(here)).await.unwrap();
    let Ok(HubResponse::Ticket(ticket)) = first.request(&enter(here)).await else {
        panic!("no ticket");
    };
    let token = bitcode::encode(&ticket.token);
    let (_old, _send, mut recv) = stand(ticket.addr, ticket.cert_der.clone(), token).await;

    let there = session(&second, "windows", false).await;
    let refused = second.request(&enter(there)).await;
    assert!(
        matches!(
            refused,
            Err(gm_hub::HubClientError::Refused(HubError::Busy))
        ),
        "{refused:?}"
    );
    let stranger = session(&second, "stranger", true).await;
    bots::mark("stranger@example.com", "a long password").await;
    let theirs = second.request(&play_here(stranger)).await;
    assert!(
        matches!(
            theirs,
            Err(gm_hub::HubClientError::Refused(HubError::NotFound))
        ),
        "{theirs:?}"
    );
    second.ok(&play_here(there)).await.unwrap();
    let why = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            match recv.recv().await {
                Ok(Some(FromZone::Kick(why))) => return Ok(why),
                Ok(Some(_)) => {}
                Ok(None) => return Err("the stream ended".to_string()),
                Err(e) => return Err(e.to_string()),
            }
        }
    })
    .await
    .expect("the zone lets go of the first window's");
    assert_eq!(
        why.as_deref(),
        Ok(gm_words::w(gm_words::W::SaidKickedTakenText))
    );
    // As a client asks: again a moment later, until the zone has saved it.
    let since = std::time::Instant::now();
    let ticket = loop {
        match second.request(&enter(there)).await {
            Ok(HubResponse::Ticket(t)) => break t,
            Err(gm_hub::HubClientError::Refused(HubError::Busy))
                if since.elapsed() < Duration::from_secs(20) =>
            {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            other => panic!("{other:?}"),
        }
    };
    let token = bitcode::encode(&ticket.token);
    let _new = stand(ticket.addr, ticket.cert_der.clone(), token).await;
    for (hub, session) in [(&second, there), (&second, stranger), (&first, here)] {
        hub.ok(&HubRequest::Logout { session }).await.unwrap();
    }
    first.close();
    second.close();
}
