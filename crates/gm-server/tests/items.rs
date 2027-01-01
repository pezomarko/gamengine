//! Phase 11 over the real protocol (ITEMS.md 5, 7): a hub, the town zone and clients driven
//! by hand. A stall is bought from only by a body standing at it; what is worn changes
//! through the zone, at once, and not in a fight; and the zone's hits show the edge, before
//! and after, to the point. Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe);
//! without it the test is skipped. The gun mode's hand (MODES.md 3.7) is pinned here too:
//! the weapon switched to is what everyone is told the body holds. And a change of build
//! (MATRIX.md 25): in the world an unbound character's own, out of a fight, held by the
//! hub and worn at once with the pools it had, the mode with it; in a team zone a costume
//! for the visit, of which nothing is saved. What the hub took is the body's build however
//! late its answer comes; a change is no reload and resets no cooldown; and a zone whose
//! hub is gone ends.
//!
//! The tests that stand at a place of the Town (a stall of its market, a dummy of its Yard)
//! have a form on a land beside the Town's (docs/WORLD.md 16, "The journey on land"): the
//! same body, the zone `town` on the tests' own court (`gm_bot::court`), a land with the
//! valley's keys, served as the land's journey stack serves the first build. Their names
//! begin `on_the_land_`.

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use glam::Vec3;
use gm_core::build::{Build, Sheet};
use gm_core::matrix::Aspects;
use gm_core::sim::{Input, buttons};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::Mode;
use gm_hub::economy::Economy;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, EconOp, EconReply, HubRequest, HubResponse, ItemSummary,
    SessionId, ZoneTicket,
};
use gm_hub::{Db, HubClient, HubConfig, HubKey, IngestMode};
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{self, BodyKind, FromClient, FromZone, StallEntry};
use gm_net::transport::{Identity, SERVER_NAME, client_config, hub_server_config, server_config};
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneReport, ZoneWorld};
use gm_words::{W, w};
use quinn::rustls::pki_types::CertificateDer;

const TOWN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/town.bsp"
);
const ARENA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/arena.bsp"
);
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "items-zone-secret";

/// What the zone `town` runs on: today's Town, a map; or a land, the tests' own court
/// (`gm_bot::court`: the valley's keys in a few hundred units).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    Town,
    Land,
}

/// What a client of these tests predicts its body in: the Town's map, or the land.
type Map = dyn CollisionWorld + Send + Sync;

/// The court as a zone's world, read from a directory called `town`: a land's map name is
/// its directory's, and the Town's trials are read against it (docs/WORLD.md 16).
fn court() -> ZoneWorld {
    static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("gm-items-court-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("town");
    gm_bot::court::write(&dir).expect("the court");
    let (world, _) = ZoneWorld::load_land(&dir).expect("the court is a land");
    let _ = std::fs::remove_dir_all(&root);
    world
}

/// A place on the ground as a body is put there. On a land: 40 over the land's ground under
/// it, as the land's places stand a body (its ground rises and falls: the height of a post
/// or of a grid's origin is not the ground's a few steps on). On the Town's level floors:
/// `at` as it is.
fn on_the_ground(world: &ZoneWorld, at: Vec3) -> Vec3 {
    match world.land().and_then(|land| land.ground_at(at.x, at.y)) {
        Some(ground) => Vec3::new(at.x, at.y, ground.height + 40.0),
        None => at,
    }
}
const PASSWORD: &str = "correct horse battery";
/// The fight lock of this test's zone: long enough to run into on a machine that is doing
/// other things, short enough to wait out.
const LOCK: Duration = Duration::from_secs(3);
/// The zone's "not during a fight" and "one thing at a time", as the words table has them.
fn fight() -> &'static str {
    w(W::SaidNotInFightText)
}
fn gate() -> &'static str {
    w(W::SaidOneAtATimeText)
}

/// What a body has that a change of build must leave as it was (MATRIX.md 25).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pools {
    health: i32,
    stamina: f32,
    focus: f32,
    bar: [u16; gm_core::sim::BAR_CELLS],
    /// The rounds in the gun of each hand and behind it (MODES.md 11.2).
    guns: [(u8, u16); 2],
}

impl Pools {
    fn of(client: &ClientState) -> Pools {
        Pools {
            health: client.own_health,
            stamina: client.mover.stamina,
            focus: client.mover.focus,
            bar: client.mover.bar,
            guns: client.mover.guns.map(|g| (g.magazine, g.reserve)),
        }
    }
}

/// What the test tells a client to do, and what the client has seen.
#[derive(Default)]
struct Shared {
    /// The body's own id in the zone, and the build the zone gave it on arrival.
    id: u32,
    own: Option<Build>,
    yaw: f32,
    buttons: u16,
    /// The gun mode's hand (MODES.md 3.7): 0 the gun, 1 the pistol, 2 the knife.
    held: u8,
    say: Vec<FromClient>,
    health: i32,
    /// The stamina and the focus as the prediction has them (the zone's, to a point),
    /// the rounds in the guns, and all of it as it was three snapshots after the zone
    /// last said `BuildApplied`: just after a change of build, before time gives
    /// anything back.
    stamina: f32,
    focus: f32,
    guns: [(u8, u16); 2],
    changed: Option<Pools>,
    /// The active the next frames press (1-based; 0: none), and how hard they walk the
    /// way the body looks (1: forward).
    ability: u8,
    forward: f32,
    alive: bool,
    /// The item bar the own block says it carries (LOOK.md 3.2), and the cell in use
    /// (MODES.md 11.3).
    bar: [u16; gm_core::sim::BAR_CELLS],
    using: Option<u8>,
    /// The rounds behind the gun in hand (MODES.md 11.2).
    reserve: u16,
    /// The cell the next frames' `USE` names (1-based).
    use_slot: u8,
    synced: bool,
    heard: Vec<FromZone>,
    stalls: Vec<StallEntry>,
}

/// A client driven by the test: it stands where it was put, looks where it is told,
/// holds the buttons it is told to and says to the zone what it is told to.
struct Hand {
    shared: Arc<Mutex<Shared>>,
    task: tokio::task::JoinHandle<()>,
}

impl Hand {
    async fn join(ticket: &ZoneTicket, name: &str, yaw: f32, world: Arc<Map>) -> Hand {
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
        control::send(
            &mut send,
            &FromClient::Hello {
                version: PROTOCOL_VERSION as u16,
                name: name.to_string(),
                token: bitcode::encode(&ticket.token),
                build: None,
                team: 0,
            },
        )
        .await
        .unwrap();
        let (entity, hz) = match recv.recv().await.unwrap() {
            Some(FromZone::Welcome { entity, hz, .. }) => (entity, hz),
            other => panic!("{name}: no welcome: {other:?}"),
        };
        let (pack, own, team) = match recv.recv().await.unwrap() {
            Some(FromZone::Content {
                pack, own, team, ..
            }) => (pack, own, team),
            other => panic!("{name}: no content: {other:?}"),
        };
        let rate = TickRate::new(hz as u32);
        let mut client = ClientState::new(entity, rate, Sheet::new(own.clone(), &pack, team));
        let shared = Arc::new(Mutex::new(Shared {
            id: entity,
            own: Some(own),
            yaw,
            ..Shared::default()
        }));
        let seen = shared.clone();
        let task = tokio::spawn(async move {
            let _endpoint = endpoint;
            let mut next = tokio::time::Instant::now();
            // Snapshots still to come before the pools after a change of build are read.
            let mut settle = 0u8;
            loop {
                tokio::select! {
                    _ = tokio::time::sleep_until(next) => {
                        next += rate.period();
                        let (input, say) = {
                            let mut s = seen.lock().unwrap();
                            s.health = client.own_health;
                            let now = Pools::of(&client);
                            (s.stamina, s.focus, s.guns) = (now.stamina, now.focus, now.guns);
                            s.alive = client.own_alive;
                            s.bar = client.mover.bar;
                            s.reserve = client.mover.guns[0].reserve;
                            s.using = client.mover.using_item(client.tick);
                            s.synced = client.synced();
                            let input = Input {
                                buttons: s.buttons,
                                yaw: s.yaw,
                                pitch: 0.0,
                                forward: s.forward,
                                side: 0.0,
                                ability: s.ability,
                                held: s.held,
                                target: 0,
                                use_slot: s.use_slot,
                            };
                            (input, std::mem::take(&mut s.say))
                        };
                        for msg in say {
                            if control::send(&mut send, &msg).await.is_err() {
                                return;
                            }
                        }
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
                            if settle > 0 {
                                settle -= 1;
                                if settle == 0 {
                                    seen.lock().unwrap().changed = Some(Pools::of(&client));
                                }
                            }
                        }
                        Err(_) => return,
                    },
                    msg = recv.recv() => match msg {
                        Ok(Some(msg)) => {
                            let mut s = seen.lock().unwrap();
                            if matches!(msg, FromZone::BuildApplied(_)) {
                                // (A snapshot on its way when the zone said so may still
                                // show the body as it was: the third after is of after.)
                                settle = 3;
                                s.changed = None;
                            }
                            match &msg {
                                FromZone::Stalls(list) => s.stalls = list.clone(),
                                FromZone::StallOpened(stall) => s.stalls.push(stall.clone()),
                                FromZone::StallClosed(id) => s.stalls.retain(|x| x.id != *id),
                                _ => {}
                            }
                            s.heard.push(msg);
                        }
                        _ => return,
                    },
                }
            }
        });
        let hand = Hand { shared, task };
        hand.until("its first snapshot", |s| s.synced && s.alive)
            .await;
        hand
    }

    /// Wait until what the client has seen satisfies `ready` (five seconds at most).
    async fn until<T>(&self, what: &str, ready: impl Fn(&mut Shared) -> T) -> T
    where
        T: Ready,
    {
        let started = Instant::now();
        loop {
            let got = ready(&mut self.shared.lock().unwrap());
            if got.is_ready() {
                return got;
            }
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "waited five seconds for {what}"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Say something to the zone and wait for its answer to it.
    async fn ask(&self, msg: FromClient) -> Result<(), String> {
        self.ask_all(vec![msg]).await.remove(0)
    }

    /// Say several things at once (they reach the zone within one of its ticks) and wait
    /// for an answer to each, in the order the zone gave them.
    async fn ask_all(&self, msgs: Vec<FromClient>) -> Vec<Result<(), String>> {
        let n = msgs.len();
        {
            let mut s = self.shared.lock().unwrap();
            s.heard.clear();
            s.say.extend(msgs);
        }
        self.until("the zone's answers", |s| {
            let answers: Vec<Result<(), String>> = s
                .heard
                .iter()
                .filter_map(|m| match m {
                    FromZone::BuyResult { result, .. }
                    | FromZone::WearResult { result, .. }
                    | FromZone::StallResult(result)
                    | FromZone::RespecResult(result) => Some(result.clone()),
                    _ => None,
                })
                .collect();
            (answers.len() >= n).then_some(answers)
        })
        .await
        .unwrap()
    }

    /// Ask until the zone no longer says "in a fight" (its own, or the encounter's it is
    /// part of, which is over fifteen seconds after its last blow), or that it is busy
    /// with the last asking: what a person does who is told to wait a moment. `Err`: it
    /// said something else.
    async fn ask_when_calm(&self, msg: FromClient) -> Result<(), String> {
        let started = Instant::now();
        loop {
            match self.ask(msg.clone()).await {
                Err(why)
                    if why == fight() || why == gate() || why == w(W::SaidBuildFightGoesOnText) =>
                {
                    assert!(
                        started.elapsed() < Duration::from_secs(30),
                        "still \"{why}\" after thirty seconds"
                    );
                    tokio::time::sleep(Duration::from_millis(400)).await;
                }
                other => return other,
            }
        }
    }

    fn health(&self) -> i32 {
        self.shared.lock().unwrap().health
    }

    /// The pools just after the last change of build the zone told of (`Shared::changed`).
    async fn pools_after_the_change(&self) -> Pools {
        self.until("the pools after the change", |s| s.changed)
            .await
            .unwrap()
    }

    /// One press of an active's key (1-based): held for a fifth of a second.
    async fn press_active(&self, slot: u8) {
        self.shared.lock().unwrap().ability = slot;
        tokio::time::sleep(Duration::from_millis(200)).await;
        self.shared.lock().unwrap().ability = 0;
    }

    /// One swing of the primary: held for a fifth of a second.
    async fn swing(&self) {
        self.shared.lock().unwrap().buttons = buttons::PRIMARY;
        tokio::time::sleep(Duration::from_millis(200)).await;
        self.shared.lock().unwrap().buttons = 0;
    }

    /// One press of an item cell's key (MODES.md 11.3, LOOK.md 3.2): `USE` naming the
    /// cell (1-based; `F` is 1), held for a tenth of a second.
    async fn press_item(&self, cell: u8) {
        {
            let mut s = self.shared.lock().unwrap();
            s.buttons = buttons::USE;
            s.use_slot = cell;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        let mut s = self.shared.lock().unwrap();
        s.buttons = 0;
        s.use_slot = 0;
    }

    /// Hang up without a goodbye: the zone saves the character and it goes offline.
    async fn leave(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

trait Ready {
    fn is_ready(&self) -> bool;
}

impl Ready for bool {
    fn is_ready(&self) -> bool {
        *self
    }
}

impl<T> Ready for Option<T> {
    fn is_ready(&self) -> bool {
        self.is_some()
    }
}

struct Someone {
    hub: HubClient,
    session: SessionId,
    character: CharacterId,
}

impl Someone {
    async fn new(addr: std::net::SocketAddr, cert: &[u8], name: &str, preset: &str) -> Someone {
        Someone::with(addr, cert, name, BuildChoice::Preset(preset.into())).await
    }

    /// An account and a character of that build: a preset's, or a body's as the creation
    /// screen sends it.
    async fn with(
        addr: std::net::SocketAddr,
        cert: &[u8],
        name: &str,
        build: BuildChoice,
    ) -> Someone {
        let hub = HubClient::connect_with_cert(addr, cert.to_vec())
            .await
            .unwrap();
        let HubResponse::Session { session, .. } = hub
            .request(&HubRequest::Register {
                email: format!("{name}@example.test"),
                password: PASSWORD.into(),
            })
            .await
            .unwrap()
        else {
            panic!("register")
        };
        if matches!(build, BuildChoice::Preset(_)) {
            bots::mark(&format!("{name}@example.test"), PASSWORD).await;
        }
        let HubResponse::Character(c) = hub
            .request(&HubRequest::CreateCharacter {
                session,
                name: name.into(),
                build,
            })
            .await
            .unwrap()
        else {
            panic!("create")
        };
        Someone {
            hub,
            session,
            character: c.id,
        }
    }

    async fn ticket(&self) -> ZoneTicket {
        self.ticket_for("town").await
    }

    async fn ticket_for(&self, zone: &str) -> ZoneTicket {
        // A character that just left is put away by its zone in a moment: asked again.
        for _ in 0..50 {
            match self
                .hub
                .request(&HubRequest::Enter {
                    session: self.session,
                    character: self.character,
                    zone: zone.into(),
                })
                .await
            {
                Ok(HubResponse::Ticket(t)) => return t,
                Ok(other) => panic!("{other:?}"),
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
        panic!("the hub never let the character in again")
    }

    async fn econ(&self, op: EconOp) -> EconReply {
        match self
            .hub
            .request(&HubRequest::Econ {
                session: self.session,
                character: self.character,
                op,
            })
            .await
            .unwrap()
        {
            HubResponse::Econ(reply) => reply,
            other => panic!("{other:?}"),
        }
    }

    async fn inventory(&self) -> (i64, Vec<ItemSummary>) {
        match self.econ(EconOp::Inventory).await {
            EconReply::Holder { coin, items } => (coin, items),
            other => panic!("{other:?}"),
        }
    }

    /// The build the hub holds for the character.
    async fn stored_build(&self, db: &Db) -> Build {
        db.character(self.character)
            .await
            .unwrap()
            .expect("the character is in the database")
            .build
    }
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| p.to_string()).collect()
}

/// The tests of this file share one database and wipe it: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A hub and the town zone, stood up on this machine for one test: what a test needs
/// of them by name. The tasks run until the test's runtime is dropped.
struct Town {
    db: Db,
    hub_addr: std::net::SocketAddr,
    hub_cert: Vec<u8>,
    world: Arc<ZoneWorld>,
    map: Arc<Map>,
    grid: gm_bsp::StallGrid,
}

/// Another zone under the same hub, with the map at `path`; wild or a team zone.
async fn add_zone(town: &Town, zone: &str, path: &str, wild: bool) -> Arc<ZoneWorld> {
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let identity = Identity::generate(&["localhost"]).unwrap();
    let world = Arc::new(ZoneWorld::load(Path::new(path)).expect("the map is built"));
    let endpoint = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let link = HubLink::connect(HubLinkConfig {
        addr: town.hub_addr,
        cert_der: town.hub_cert.clone(),
        zone: zone.into(),
        secret: SECRET.into(),
        map: world.name.clone(),
        map_hash: world.hash,
        public_addr: endpoint.local_addr().unwrap(),
        zone_cert_der: identity.cert_der().to_vec(),
        web: None,
        min_trust: 0,
        requires: Vec::new(),
        max_players: 64,
    })
    .await
    .expect("the zone registers");
    let _zone = tokio::spawn(gm_server::run(
        ZoneConfig {
            max_ticks: Some(64 * 120),
            content,
            looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
            hub: Some(link),
            gear_after_fight: LOCK,
            gm_names: Vec::new(),
            keeper_looks: Vec::new(),
            tuning_file: None,
            wild,
            ..ZoneConfig::default()
        },
        world.clone(),
        endpoint,
        std::future::pending(),
    ));
    world
}

/// The tasks of a `Town`, for a test that ends one of them: the hub stops when `hub_stop`
/// is sent to (not when it is dropped), and `zone` is the town zone's run.
struct Running {
    hub_stop: tokio::sync::oneshot::Sender<()>,
    zone: tokio::task::JoinHandle<anyhow::Result<ZoneReport>>,
}

/// `wild`: the town's creatures (the smith, the dummies) stand on their posts and every
/// human is team 1 (COMPANIONS.md 3.1); else a team zone on the town's map.
async fn stand_up(url: &str, wild: bool) -> Town {
    stand_up_with(url, wild, |_| {}).await.0
}

/// `stand_up`, the town zone's configuration touched by `tune` before it starts.
async fn stand_up_with(
    url: &str,
    wild: bool,
    tune: impl FnOnce(&mut ZoneConfig),
) -> (Town, Running) {
    stand_up_on(Ground::Town, url, wild, tune).await
}

/// `stand_up_with`, the zone `town` on `ground`: the Town's map, or the court.
async fn stand_up_on(
    ground: Ground,
    url: &str,
    wild: bool,
    tune: impl FnOnce(&mut ZoneConfig),
) -> (Town, Running) {
    let db = Db::connect(url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");

    // The hub.
    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let hub_cert = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let hub_addr = endpoint.local_addr().unwrap();
    let (hub_stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let _hub = tokio::spawn(gm_hub::run(
        HubConfig {
            zone_secret: SECRET.into(),
            content: content.clone(),
            key: HubKey::generate(),
            session_secs: 3600,
            auth_per_minute: 1000.0,
            accounts_per_day: 1000,
            econ_per_second: 1000.0,
            party_sweep: std::time::Duration::from_millis(300),
            party_away: std::time::Duration::from_secs(2),
            items: items.clone(),
            looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
            max_coin_grant: 500,
            models_dir: std::env::temp_dir()
                .join(format!("gm-items-models-{}", std::process::id())),
            ingest: IngestMode::InProcess(gm_ingest::in_process),
            ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
            start_zone: None,
            blurbs: Vec::new(),
        },
        db.clone(),
        endpoint,
        async move {
            // A test that does not keep the sender does not stop the hub by that.
            if stopped.await.is_err() {
                std::future::pending::<()>().await;
            }
        },
    ));

    // The town, whose fight lock is short enough to wait out.
    let zone_identity = Identity::generate(&["localhost"]).unwrap();
    let world = Arc::new(match ground {
        Ground::Town => ZoneWorld::load(Path::new(TOWN)).expect("town.bsp is built"),
        Ground::Land => court(),
    });
    let map: Arc<Map> = match world.land() {
        Some(land) => Arc::new(land.clone()),
        None => Arc::new(world.bsp().clone()),
    };
    let grid = world.stall_grids[0];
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
    let mut cfg = ZoneConfig {
        max_ticks: Some(64 * 120),
        content,
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        hub: Some(link),
        gear_after_fight: LOCK,
        gm_names: Vec::new(),
        keeper_looks: Vec::new(),
        tuning_file: None,
        wild,
        ..ZoneConfig::default()
    };
    tune(&mut cfg);
    let zone = tokio::spawn(gm_server::run(
        cfg,
        world.clone(),
        zone_endpoint,
        std::future::pending(),
    ));

    let town = Town {
        db,
        hub_addr,
        hub_cert,
        world,
        map,
        grid,
    };
    (town, Running { hub_stop, zone })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_weapon_is_bought_at_a_stall_worn_and_felt_in_the_zone_s_hits() {
    a_weapon_at_a_stall(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_weapon_is_bought_at_a_stall_worn_and_felt_in_the_zone_s_hits() {
    a_weapon_at_a_stall(Ground::Land).await;
}

async fn a_weapon_at_a_stall(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    if let Ok(filter) = std::env::var("GM_TRACE") {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_test_writer()
            .try_init();
    }
    let Town {
        db,
        hub_addr,
        hub_cert,
        world,
        map,
        grid,
    } = stand_up_on(ground, &url, false, |_| {}).await.0;
    // A keeper on a market tile, a buyer in front of the counter and facing it, and
    // somebody across the square. (An operator puts them there: `gm-hub --place`.)
    // (A wall of plate: each blow moves it a hair, and five of them leave it standing.)
    let smith = Someone::new(hub_addr, &hub_cert, "Smith", "ironclad").await;
    let buyer = Someone::new(hub_addr, &hub_cert, "Buyer", "blade").await;
    let far = Someone::new(hub_addr, &hub_cert, "Far", "blade").await;
    // (Nothing leaves a character before the Yard, ECONOMY.md 9.2: these are past it.)
    for id in [smith.character, buyer.character, far.character] {
        let passed = db.trial_pass(id, "yard", &"town".to_string(), 1).await;
        assert!(passed.is_ok(), "{passed:?}");
    }
    let tile = on_the_ground(
        &world,
        grid.centre(grid.base_x, grid.base_y).expect("a tile"),
    );
    // A hair above standing: a body exactly on the floor is in it, as far as a zone that
    // asks whether a saved place is still a place to stand can tell.
    let up = Vec3::Z * (1.0 - Hull::Player.mins().z);
    for at in [
        tile,
        tile + Vec3::new(
            grid.yaw.to_radians().cos(),
            grid.yaw.to_radians().sin(),
            0.0,
        ) * 52.0,
    ] {
        assert_eq!(
            map.point_contents(Hull::Player, at + up),
            gm_core::trace::Contents::Empty,
            "{at:?} is a place to stand"
        );
    }
    let (sin, cos) = grid.yaw.to_radians().sin_cos();
    let front = tile + Vec3::new(cos, sin, 0.0) * 52.0;
    assert!(
        db.place(smith.character, "town", (tile + up).into(), grid.yaw)
            .await
            .unwrap()
    );
    assert!(
        db.place(
            buyer.character,
            "town",
            (front + up).into(),
            grid.yaw + 180.0
        )
        .await
        .unwrap()
    );
    let smith_hand = Hand::join(&smith.ticket().await, "Smith", grid.yaw, map.clone()).await;
    let mut buyer_hand = Hand::join(
        &buyer.ticket().await,
        "Buyer",
        grid.yaw + 180.0,
        map.clone(),
    )
    .await;
    let far_hand = Hand::join(&far.ticket().await, "Far", 0.0, map.clone()).await;
    assert!(
        !db.place(buyer.character, "town", (front + up).into(), 0.0)
            .await
            .unwrap(),
        "a character that plays is not moved behind its zone's back"
    );

    // The keeper opens its stall where it stands and puts two swords up; it keeps a
    // cuirass. The buyer is given what the dearer sword costs, and a little.
    assert_eq!(smith_hand.ask(FromClient::StallOpen).await, Ok(()));
    let stall = buyer_hand
        .until("the stall", |s| {
            s.stalls.iter().find(|x| x.owner == "Smith").map(|x| x.id)
        })
        .await
        .unwrap();
    let direct = Economy::new(db.pool().clone());
    let best = strings(&[
        "core/dragonbone",
        "catalyst/ember",
        "frame/whalebone",
        "gem/opal",
        "gem/opal",
    ]);
    let sword = direct
        .grant_item(smith.character, "sword", &best, None)
        .await
        .unwrap();
    let plain = direct
        .grant_item(
            smith.character,
            "sword",
            &strings(&["core/iron", "frame/oak"]),
            None,
        )
        .await
        .unwrap();
    let cuirass = direct
        .grant_item(
            smith.character,
            "cuirass",
            &strings(&["core/dragonbone", "frame/whalebone", "gem/opal", "gem/opal"]),
            None,
        )
        .await
        .unwrap();
    direct
        .grant_coin_as(buyer.character, 12_500, "grant", 0)
        .await
        .unwrap();
    direct
        .grant_coin_as(far.character, 50_000, "grant", 0)
        .await
        .unwrap();
    let list = |item: i64, price: i64| smith.econ(EconOp::StallList { item, price });
    let EconReply::Id(listing) = list(sword, 12_000).await else {
        panic!("list")
    };
    let EconReply::Id(dear) = list(plain, 90_000).await else {
        panic!("list")
    };
    let buy = |listing: i64, price: i64| FromClient::StallBuy {
        stall,
        listing,
        price,
    };

    // Buying is done standing at the stall: across the square the zone says so, whatever
    // the purse holds. (A refusal of the zone's own costs nobody their second: asked
    // twice at once, it is told twice.)
    let walk = Err(w(W::SaidStallFarText).to_string());
    assert_eq!(
        far_hand
            .ask_all(vec![buy(listing, 12_000), buy(listing, 12_000)])
            .await,
        vec![walk.clone(), walk]
    );
    // At the counter. Two requests at once: the hub is asked the first (and refuses a
    // price that is not the listing's), the second is stopped by the gate, and both are
    // answered.
    let mut two = buyer_hand
        .ask_all(vec![buy(listing, 11_000), buy(listing, 12_000)])
        .await;
    two.sort();
    assert_eq!(
        two,
        vec![
            Err(w(W::SaidOneAtATimeText).to_string()),
            Err(w(W::SaidPriceChangedText).to_string())
        ]
    );
    // Then, a second later each time: the purchase; not twice; not more than the purse
    // holds; not from oneself; not from a stall that is not there.
    assert_eq!(buyer_hand.ask_when_calm(buy(listing, 12_000)).await, Ok(()));
    assert_eq!(
        buyer_hand.ask_when_calm(buy(listing, 12_000)).await,
        Err(w(W::SaidNotForSaleText).into())
    );
    assert_eq!(
        buyer_hand.ask_when_calm(buy(dear, 90_000)).await,
        Err(w(W::SaidNoCoinPlainText).into())
    );
    assert_eq!(
        smith_hand.ask_when_calm(buy(dear, 90_000)).await,
        Err(w(W::SaidOwnStallText).into())
    );
    let nowhere = FromClient::StallBuy {
        stall: stall + 7,
        listing: dear,
        price: 90_000,
    };
    assert_eq!(
        buyer_hand.ask_when_calm(nowhere).await,
        Err(w(W::SaidStallClosedText).into())
    );
    let (coin, has) = buyer.inventory().await;
    assert_eq!((coin, has.len(), has[0].id), (500, 1, sword));
    // A part, for what cannot be worn.
    let gem = direct
        .grant_components("town", &[(buyer.character, "gem/quartz".to_string())], 0)
        .await
        .unwrap()[0];
    assert_eq!(smith.inventory().await.0, 12_000, "no tax and no fee");

    // The zone's hits, before and after. A swing in nothing first: what the keeper loses
    // is the number everything else is measured against.
    let hit = async |buyer_hand: &Hand| -> i32 {
        let before = smith_hand.health();
        buyer_hand.swing().await;
        smith_hand
            .until(&format!("a blow to land on {before}"), |s| {
                s.health < before
            })
            .await;
        // The swing is over before the next thing is asked.
        tokio::time::sleep(Duration::from_millis(300)).await;
        before - smith_hand.health()
    };
    let bare = hit(&buyer_hand).await;
    assert!(bare >= 5, "a sword on plate: {bare}");
    // The unrounded number is within half a point of `bare`: what a factor does to it.
    let moved = |factor: f32| {
        let (lo, hi) = (
            ((bare as f32 - 0.5) * factor + 0.5).floor() as i32,
            ((bare as f32 + 0.5) * factor + 0.5).floor() as i32,
        );
        lo..=hi
    };

    // What a body wears does not change in a fight: the buyer has just dealt damage and
    // the keeper has just taken it.
    assert_eq!(
        buyer_hand.ask(FromClient::Wear { item: sword }).await,
        Err(fight().into())
    );
    assert_eq!(
        smith_hand.ask(FromClient::Wear { item: cuirass }).await,
        Err(fight().into())
    );
    // A moment later it does (asked again until the zone has stopped saying so), at once:
    // the sword's edge on its own kind is 220 per mille, and a place counts for half:
    // eleven per cent more.
    assert_eq!(
        buyer_hand
            .ask_when_calm(FromClient::Wear { item: sword })
            .await,
        Ok(())
    );
    // Out of a fight the sword rests on the back (LOOK.md 6.7, EQUIPMENT.md 5.3): the
    // fight lock that let the buyer wear it is the sheath's timer too, so everyone is
    // told it holds the sword sheathed; the next swing brings it into the fist the tick
    // it begins, and everyone is told that as well.
    let sword_prop = gm_content::looks::Looks::load_dir(Path::new(CONTENT))
        .expect("looks")
        .prop_index("sword");
    let buyer_id = buyer_hand.shared.lock().unwrap().id;
    smith_hand
        .until("the buyer's sword on its back", |s| {
            s.heard.iter().any(|m| {
                matches!(m, FromZone::Look { id, look }
                    if *id == buyer_id && look.held == sword_prop && look.sheathed)
            })
        })
        .await;
    smith_hand.shared.lock().unwrap().heard.clear();
    let armed = hit(&buyer_hand).await;
    // The best sword is 165 of slash since the shard layer went (GEAR.md 6): 1265 / 1100
    // (`Gear::SCALE` 1100 since MATRIX.md 19).
    assert!(
        moved(1265.0 / 1100.0).contains(&armed) && armed > bare,
        "{bare} in nothing, {armed} with the sword"
    );
    smith_hand
        .until("the buyer's sword in its fist", |s| {
            s.heard.iter().any(|m| {
                matches!(m, FromZone::Look { id, look }
                    if *id == buyer_id && look.held == sword_prop && !look.sheathed)
            })
        })
        .await;
    // What is not one's own is not put on, nor what cannot be worn at all; and of two
    // requests at once the gate stops one and answers both.
    assert_eq!(
        buyer_hand
            .ask_when_calm(FromClient::Wear { item: cuirass })
            .await,
        Err(w(W::SaidWearNotThereText).into())
    );
    assert_eq!(
        buyer_hand
            .ask_when_calm(FromClient::Wear { item: gem })
            .await,
        Err(w(W::UiInventoryWearPart).into())
    );
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let mut two = buyer_hand
        .ask_all(vec![
            FromClient::Wear { item: gem },
            FromClient::Wear { item: gem },
        ])
        .await;
    two.sort();
    assert_eq!(
        two,
        vec![
            Err(w(W::UiInventoryWearPart).to_string()),
            Err(gate().to_string()),
        ]
    );
    // The keeper's cuirass takes some of it off again: its edge on the chest (12 of the
    // body's 20, EQUIPMENT.md 10.8) and, since BODIES.md 3.7 (2026-10-19), its base
    // armour of 0.08 on the keeper's own. (Between GEAR.md 12, 2026-10-17, and then an
    // armour was its edge alone, and the sword against the cuirass landed between the
    // bare blow and the armed one; before that the cuirass made the body leather.)
    assert_eq!(
        smith_hand
            .ask_when_calm(FromClient::Wear { item: cuirass })
            .await,
        Ok(())
    );
    let both = hit(&buyer_hand).await;
    assert!(
        both < armed,
        "sword against cuirass: {both}, {bare} bare, {armed} armed"
    );

    // A claim carries what is worn: the buyer hangs up, is put away, comes back to where
    // it stood, and its sword still counts.
    buyer_hand.leave().await;
    buyer_hand = Hand::join(
        &buyer.ticket().await,
        "Buyer",
        grid.yaw + 180.0,
        map.clone(),
    )
    .await;
    let back = hit(&buyer_hand).await;
    assert_eq!(back, both, "the sword came back with its wearer");

    // Taken off, the cuirass alone is left: 1100 / 1199 of a blow (the chest counts 12
    // of the body's 20, 99 of a 165 edge, EQUIPMENT.md 10.8) and its base armour of 0.08
    // on the keeper's own (BODIES.md 3.7: at most a sixth more off, under the cap).
    assert_eq!(
        buyer_hand
            .ask_when_calm(FromClient::TakeOff { item: sword })
            .await,
        Ok(())
    );
    let warded = hit(&buyer_hand).await;
    let edge = moved(1100.0 / 1199.0);
    let floor = *moved(1100.0 / 1199.0 * 0.84).start();
    // (At a tenth of the numbers, MATRIX.md 22, a sword's edge and a cuirass's on a
    // 6-point swing can round to the same point: a tie is allowed, a loss is not.)
    assert!(
        warded <= *edge.end() && warded >= floor && warded < bare && both >= warded,
        "{bare} in nothing, {warded} against the cuirass, {both} with the sword too"
    );
    println!(
        "items: a sword swing on plate {bare}; with the best sword {armed}; against the best cuirass too {both}; the cuirass alone {warded}"
    );

    // What the hub holds is what the zone applied; and the books are sound.
    let (_, has) = buyer.inventory().await;
    assert!(has.iter().all(|i| !i.worn));
    let (_, has) = smith.inventory().await;
    assert!(has.iter().any(|i| i.id == cuirass && i.worn));
    assert_eq!(direct.audit().await, Ok(0));
}

/// The gun mode's hand (MODES.md 3.7, LOOK.md 6.2): a musketeer arrives holding its
/// musket; what it switches to, everyone is told it holds, once a switch; and the musket
/// again when it switches back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_weapon_switched_to_is_what_everyone_sees_in_the_hand() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up(&url, false).await;
    let looks = gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");
    let (musket, pistol, dagger) = (
        looks.prop_index("musket"),
        looks.prop_index("pistol"),
        looks.prop_index("dagger"),
    );
    assert!(musket != pistol && pistol != dagger && dagger != musket);

    let gunner = Someone::new(town.hub_addr, &town.hub_cert, "Gunner", "musketeer").await;
    let watcher = Someone::new(town.hub_addr, &town.hub_cert, "Watcher", "blade").await;
    // The pistol is the musketeer's second move, the ladder's to open (SKILLS.md 5).
    for step in ["yard", "gate"] {
        let zone = "town".to_string();
        town.db
            .trial_pass(gunner.character, step, &zone, 0)
            .await
            .unwrap();
    }
    let g = Hand::join(&gunner.ticket().await, "Gunner", 0.0, town.map.clone()).await;
    let w = Hand::join(&watcher.ticket().await, "Watcher", 0.0, town.map.clone()).await;
    let gunner_id = g.shared.lock().unwrap().id;

    // On arrival the watcher is told the musket, in the roster or the player's info.
    w.until("the gunner's musket on arrival", |s| {
        s.heard.iter().any(|m| match m {
            FromZone::Roster(list) => list
                .iter()
                .any(|e| e.id == gunner_id && e.look.held == musket),
            FromZone::PlayerInfo { id, look, .. } => *id == gunner_id && look.held == musket,
            _ => false,
        })
    })
    .await;

    for (hand, prop, what) in [
        (1u8, pistol, "the pistol"),
        (2, dagger, "the knife"),
        (0, musket, "the musket again"),
    ] {
        w.shared.lock().unwrap().heard.clear();
        g.shared.lock().unwrap().held = hand;
        w.until(what, |s| {
            s.heard.iter().any(
                |m| matches!(m, FromZone::Look { id, look } if *id == gunner_id && look.held == prop),
            )
        })
        .await;
    }
    // Said once a switch, not once a tick.
    tokio::time::sleep(Duration::from_millis(400)).await;
    let said = w
        .shared
        .lock()
        .unwrap()
        .heard
        .iter()
        .filter(|m| matches!(m, FromZone::Look { id, .. } if *id == gunner_id))
        .count();
    assert_eq!(said, 1, "one look for the switch back");
}

// ---------- bound and unbound (MATRIX.md 25, START.md 3.1) ----------

/// A new character of `body`, made as the creation screen makes it (the body's own
/// spread and element), in the action style, where a blow needs no target.
async fn newcomer(town: &Town, name: &str, body: &str) -> (Someone, BodyChoice) {
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let def = content
        .bodies
        .iter()
        .find(|b| b.key == body)
        .expect("the body ships");
    let choice = BodyChoice {
        body: body.into(),
        mode: Mode::Action,
        attributes: def.suggested,
        aspects: def.element.map_or(Aspects::NONE, Aspects::one),
        actives: Vec::new(),
    };
    let build = BuildChoice::Body(choice.clone());
    let someone = Someone::with(town.hub_addr, &town.hub_cert, name, build).await;
    (someone, choice)
}

/// What gives a body something of everything to keep through a change of build: kits, a
/// musket (its id; not worn yet) and balls for it, and the ladder's cells earned. Three
/// kits and thirty balls are handed to a character that carries none (one made with a
/// starter kit has its own: `carried` says how many there are in the end).
async fn carry_a_musket(town: &Town, who: &Someone) -> i64 {
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let direct = Economy::new(town.db.pool().clone()).with_stacks(&items);
    for (stack, quantity) in [("kit", 3), ("ball", 30)] {
        if carried(who, stack).await == 0 {
            direct
                .grant_stack(who.character, stack, quantity)
                .await
                .unwrap();
        }
    }
    for step in ["yard", "gate"] {
        let zone = "town".to_string();
        town.db
            .trial_pass(who.character, step, &zone, 0)
            .await
            .unwrap();
    }
    direct
        .grant_item(
            who.character,
            "musket",
            &strings(&["core/iron", "frame/oak"]),
            None,
        )
        .await
        .unwrap()
}

/// How many of a stack the hub holds for a character, over all its rows.
async fn carried(who: &Someone, template: &str) -> u32 {
    let (_, has) = who.inventory().await;
    has.iter()
        .filter(|i| i.template == template)
        .map(|i| i.quantity)
        .sum()
}

/// A place to stand 96 units before a training dummy, where it faces, and the way to
/// look at it from there: a bolt's way off. (The dummy furthest from anybody who would
/// come and join in: a sparring master sees 220 units, and a fight that never ends is no
/// test of a lock.)
fn before_the_lone_dummy(town: &Town) -> (Vec3, f32) {
    let posts = &town.world.creature_posts;
    let alone = |p: &gm_bsp::CreaturePost| {
        posts
            .iter()
            .filter(|o| o.creature != "dummy")
            .map(|o| o.origin.distance(p.origin))
            .fold(f32::MAX, f32::min)
    };
    let post = posts
        .iter()
        .filter(|p| p.creature == "dummy")
        .max_by(|a, b| alone(a).total_cmp(&alone(b)))
        .expect("the town posts a dummy");
    assert!(
        alone(post) > 300.0,
        "nobody near the dummy: {}",
        alone(post)
    );
    let (sin, cos) = post.yaw.to_radians().sin_cos();
    let at = on_the_ground(&town.world, post.origin + Vec3::new(cos, sin, 0.0) * 96.0);
    assert_eq!(
        town.map.point_contents(Hull::Player, at),
        gm_core::trace::Contents::Empty,
        "a place to stand before the dummy"
    );
    (at, post.yaw + 180.0)
}

/// The way to look from `from` with none of the town's creatures anywhere near the line:
/// a musket's ball flies until it finds something, six degrees off at worst, and a
/// creature it found would make a fight of a test that wants none.
fn a_clear_way(town: &Town, from: Vec3) -> f32 {
    let off = |yaw: f32| {
        town.world
            .creature_posts
            .iter()
            .map(|p| {
                let to = p.origin - from;
                let bearing = to.y.atan2(to.x).to_degrees();
                ((bearing - yaw + 540.0).rem_euclid(360.0) - 180.0).abs()
            })
            .fold(f32::MAX, f32::min)
    };
    let yaw = (0..72)
        .map(|i| i as f32 * 5.0)
        .max_by(|a, b| off(*a).total_cmp(&off(*b)))
        .unwrap();
    assert!(off(yaw) > 30.0, "{} degrees clear at best", off(yaw));
    yaw
}

/// An operator puts a character that is not playing into `zone` at `at` (`gm-hub
/// --place`). One that has only just hung up is put away by its zone in a moment: tried
/// again until then.
async fn put(town: &Town, who: &Someone, zone: &str, at: Vec3, yaw: f32) {
    for _ in 0..50 {
        if town
            .db
            .place(who.character, zone, at.into(), yaw)
            .await
            .unwrap()
        {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the character was never put away");
}

/// The build the zone applied after the last asking (`BuildApplied`).
async fn applied(hand: &Hand) -> Build {
    hand.until("the build applied", |s| {
        s.heard.iter().rev().find_map(|m| match m {
            FromZone::BuildApplied(build) => Some(build.clone()),
            _ => None,
        })
    })
    .await
    .unwrap()
}

/// Until the rite a character changes its own build in the world: its points, here, as
/// often as it wants, out of a fight; the hub holds what the zone applied; the body keeps
/// what it had, its health, its stamina, its focus, the kits on its bar, the rounds in its
/// gun and behind it; and what is not its own build to change is refused in words.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_is_changed_in_the_town_out_of_a_fight_and_pools_are_kept() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up(&url, true).await;
    let (mage, choice) = newcomer(&town, "Mage", "sorceress").await;
    // Something of everything to keep: three kits (the bar's first cell), a musket and
    // thirty balls, and the ladder's cells (the Quickening is the body's trick).
    let musket = carry_a_musket(&town, &mage).await;
    let hand = Hand::join(&mage.ticket().await, "Mage", 0.0, town.map.clone()).await;
    let was = hand.shared.lock().unwrap().own.clone().unwrap();
    assert_eq!(was, mage.stored_build(&town.db).await);
    let whole = hand.health();
    assert_eq!(whole, 50 + 4 * was.attributes.con as i32, "a whole body");
    let ask = |choice: &BodyChoice| FromClient::Respec(BuildChoice::Body(choice.clone()));

    // The first-person style, whose hands hold a musket: loaded, as a gun is issued,
    // and every ball it carries behind it (thirty, or more with a starter's own).
    let gunner = BodyChoice {
        mode: Mode::Fps,
        ..choice.clone()
    };
    assert_eq!(hand.ask(ask(&gunner)).await, Ok(()));
    assert_eq!(applied(&hand).await.mode, Mode::Fps);
    let had = hand.pools_after_the_change().await;
    let kits = carried(&mage, "kit").await as u16;
    assert!(kits >= 3);
    assert_eq!((had.health, had.bar), (whole, [kits, 0, 0, 0]));
    let wear = FromClient::Wear { item: musket };
    assert_eq!(hand.ask_when_calm(wear).await, Ok(()));
    let balls = carried(&mage, "ball").await as u16;
    assert!(balls >= 30);
    hand.until("the musket, loaded, and its balls", |s| {
        s.guns[0] == (1, balls)
    })
    .await;
    // The Quickening, for its three of focus: none comes back to a body on its feet.
    let rested = hand.shared.lock().unwrap().focus;
    hand.press_active(1).await;
    hand.until("the Quickening's cost", |s| s.focus <= rested - 2.5)
        .await;
    let spent = hand.shared.lock().unwrap().focus;

    // Six points from the spirit to the body: 24 more health to have, 1.8 more stamina.
    let mut wanted = gunner.clone();
    wanted.attributes.spr -= 6;
    wanted.attributes.con += 6;
    assert_eq!(hand.ask_when_calm(ask(&wanted)).await, Ok(()));
    let now = applied(&hand).await;
    assert_eq!(now.attributes, wanted.attributes);
    assert_eq!(
        (now.body, now.frame, now.mode),
        (was.body, was.frame, Mode::Fps)
    );
    assert_eq!(mage.stored_build(&town.db).await, now, "the hub holds it");
    // No heal, no rest, no reload and nothing lost: the body has what it had, to the
    // point (the prediction is the zone's to within one of stamina and of focus, and a
    // pool filled to its new maximum would be further off than that).
    let has = hand.pools_after_the_change().await;
    assert_eq!(has.health, whole);
    assert!(whole < 50 + 4 * now.attributes.con as i32);
    assert!(
        (has.stamina - had.stamina).abs() < 0.9,
        "stamina {} before, {} after",
        had.stamina,
        has.stamina
    );
    assert!(
        (has.focus - spent).abs() < 0.9 && has.focus < rested - 2.0,
        "focus {spent} of {rested} before, {} after",
        has.focus
    );
    assert_eq!((has.bar, has.guns[0]), ([kits, 0, 0, 0], (1, balls)));
    // And standing gives no health back.
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(hand.health(), whole);

    // What is not its own build to change, in words; and nothing of it reaches the hub.
    let say = |words: &str| Err::<(), String>(words.to_string());
    let preset = FromClient::Respec(BuildChoice::Preset("blade".into()));
    assert_eq!(hand.ask(preset).await, say(w(W::SaidBuildOwnOnlyText)));
    let whole_build = FromClient::Respec(BuildChoice::Custom(now.clone()));
    assert_eq!(hand.ask(whole_build).await, say(w(W::SaidBuildOwnOnlyText)));
    let other_body = BodyChoice {
        body: "elder".into(),
        ..wanted.clone()
    };
    // (The Elder's floors are others: its own spread, so that the body is what is refused.)
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let elder = content.bodies.iter().find(|b| b.key == "elder").unwrap();
    let other_body = BodyChoice {
        attributes: elder.suggested,
        ..other_body
    };
    assert_eq!(
        hand.ask(ask(&other_body)).await,
        say(w(W::SaidBuildBodyKeptText))
    );
    let bought = BodyChoice {
        actives: vec![content.find("blink").unwrap()],
        ..wanted.clone()
    };
    assert_eq!(
        hand.ask(ask(&bought)).await,
        say(w(W::SaidBuildNothingBoughtText))
    );
    let mut greedy = wanted.clone();
    greedy.attributes.con += 1;
    let refused = hand.ask(ask(&greedy)).await.unwrap_err();
    assert!(refused.contains("than you have"), "{refused}");
    assert_eq!(mage.stored_build(&town.db).await, now);

    // As often as it wants: back to what it was.
    assert_eq!(hand.ask_when_calm(ask(&choice)).await, Ok(()));
    assert_eq!(applied(&hand).await, was);
    assert_eq!(mage.stored_build(&town.db).await, was);

    // The rite binds (the hub's books say so before the zone hears of it): refused, and
    // the build stands.
    town.db
        .trial_pass(mage.character, "rite", &"town".to_string(), 1)
        .await
        .unwrap();
    assert_eq!(
        hand.ask_when_calm(ask(&wanted)).await,
        say(w(W::SaidBuildBoundText))
    );
    assert_eq!(mage.stored_build(&town.db).await, was);
    println!("build: changed in the town, the hub holds it, the pools kept; bound: refused");
}

/// A build is not changed in a fight (the fight lock of ITEMS.md 5, as wearing, and the
/// encounter the body is part of): refused in words while the body fights, taken when
/// the lock and the encounter are over.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_is_not_changed_in_a_fight() {
    no_build_in_a_fight(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_build_is_not_changed_in_a_fight() {
    no_build_in_a_fight(Ground::Land).await;
}

async fn no_build_in_a_fight(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up_on(ground, &url, true, |_| {}).await.0;
    let (mage, choice) = newcomer(&town, "Mage", "sorceress").await;
    let was = mage.stored_build(&town.db).await;
    // In front of a training dummy, where it faces, looking back at it.
    let (at, facing) = before_the_lone_dummy(&town);
    assert!(
        town.db
            .place(mage.character, "town", at.into(), facing)
            .await
            .unwrap()
    );
    let hand = Hand::join(&mage.ticket().await, "Mage", facing, town.map.clone()).await;
    let id = hand.shared.lock().unwrap().id;
    let struck = |s: &mut Shared| {
        s.heard
            .iter()
            .any(|m| matches!(m, FromZone::Hit { attacker, .. } if *attacker == id))
    };
    for _ in 0..12 {
        hand.swing().await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        if struck(&mut hand.shared.lock().unwrap()) {
            break;
        }
    }
    assert!(
        struck(&mut hand.shared.lock().unwrap()),
        "a blow landed on the dummy"
    );

    let mut wanted = choice.clone();
    wanted.attributes.int -= 4;
    wanted.attributes.spr += 4;
    let ask = FromClient::Respec(BuildChoice::Body(wanted.clone()));
    assert_eq!(hand.ask(ask.clone()).await, Err(fight().into()));
    assert_eq!(mage.stored_build(&town.db).await, was);
    // The lock passes (three seconds in this test's zone after the last damage) and so
    // does the dummy's encounter, which holds the change as well while it is engaged
    // (`a_build_is_not_changed_while_the_squad_fights` pins that refusal by itself):
    // the build is taken.
    assert_eq!(hand.ask_when_calm(ask).await, Ok(()));
    assert_eq!(applied(&hand).await.attributes, wanted.attributes);
    assert_eq!(
        mage.stored_build(&town.db).await.attributes,
        wanted.attributes
    );
}

/// The control style is the build's and changes with it, live: the zone tells the client
/// the build it runs on now, on the connection it has, and the hub holds it for the next
/// entry.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_mode_changes_live_and_the_client_is_told() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up(&url, true).await;
    let (bran, choice) = newcomer(&town, "Bran", "soldier").await;
    let hand = Hand::join(&bran.ticket().await, "Bran", 0.0, town.map.clone()).await;
    let was = hand.shared.lock().unwrap().own.clone().unwrap();
    assert_eq!((was.mode, was.guard.is_some()), (Mode::Action, true));
    let ask = |mode: Mode| {
        FromClient::Respec(BuildChoice::Body(BodyChoice {
            mode,
            ..choice.clone()
        }))
    };

    // First person: the Soldier's hands are a ranged body's there, and it has no guard.
    assert_eq!(hand.ask(ask(Mode::Fps)).await, Ok(()));
    let fps = applied(&hand).await;
    assert_eq!((fps.mode, fps.guard), (Mode::Fps, None));
    assert_ne!(fps.primary, was.primary);
    assert_eq!((fps.body, fps.attributes), (was.body, was.attributes));
    assert_eq!(bran.stored_build(&town.db).await, fps);
    // And the kit the zone compiled for it follows, as after any change of what is worn.
    assert!(hand.shared.lock().unwrap().alive, "where it stood, alive");
    // The musket the switch brought (START.md 4) has its thirty balls behind it, at once
    // and after an arrival: the stacks are counted for the gun in hand (it had none until
    // 2026-12-24, when they were counted before the gun was in it).
    hand.until("the shot", |s| s.reserve == 30).await;
    hand.leave().await;
    let hand = Hand::join(&bran.ticket().await, "Bran", 0.0, town.map.clone()).await;
    hand.until("the shot on arrival", |s| s.reserve == 30).await;

    // The classic style, on the same connection.
    assert_eq!(hand.ask_when_calm(ask(Mode::Rpg)).await, Ok(()));
    let rpg = applied(&hand).await;
    assert_eq!((rpg.mode, rpg.guard), (Mode::Rpg, was.guard));
    assert_eq!(bran.stored_build(&town.db).await, rpg);

    // It is the character's: what it arrives with the next time.
    hand.leave().await;
    let hand = Hand::join(&bran.ticket().await, "Bran", 0.0, town.map.clone()).await;
    assert_eq!(hand.shared.lock().unwrap().own.as_ref(), Some(&rpg));

    // It arrived with the musket in a hand that does not fire it, and thirty balls: the
    // switch back has all of them behind the gun.
    assert_eq!(hand.shared.lock().unwrap().reserve, 0);
    assert_eq!(hand.ask_when_calm(ask(Mode::Fps)).await, Ok(()));
    hand.until("the shot after the switch", |s| s.reserve == 30)
        .await;
}

/// A team zone's choice (the arena's keys, a bot's counter-pick), one of the content's
/// presets and nothing else, is worn there, at the next respawn, and is nobody's build: nothing of it is saved, for an unbound character
/// and for a bound one alike, and the character enters the town as itself. The respawn
/// is a real one: somebody of the other team stands before it and cuts it down.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_team_zone_s_choice_is_worn_there_and_not_kept() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    if let Ok(filter) = std::env::var("GM_TRACE") {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_test_writer()
            .try_init();
    }
    let town = stand_up(&url, true).await;
    let _arena = add_zone(&town, "arena", ARENA, false).await;
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let world = ZoneWorld::load(Path::new(ARENA)).expect("arena.bsp is built");
    let arena_map = Arc::new(world.bsp().clone());
    let (student, _) = newcomer(&town, "Student", "soldier").await;
    let own = student.stored_build(&town.db).await;
    let ironclad = FromClient::Respec(BuildChoice::Preset("ironclad".into()));
    assert_ne!(content.build("ironclad").unwrap().body, own.body);
    // Where the student stands in the arena, and a sword's reach before it, where the one
    // who cuts it down stands and looks back at it: a spawn of the map and the open floor
    // in front of it.
    let killer = Someone::new(town.hub_addr, &town.hub_cert, "Killer", "blade").await;
    let (stands, faces, before) = world
        .spawns
        .iter()
        .find_map(|spawn| {
            let (sin, cos) = spawn.yaw.to_radians().sin_cos();
            let before = spawn.origin + Vec3::new(cos, sin, 0.0) * 52.0;
            let open = |at: Vec3| {
                world.bsp().point_contents(Hull::Player, at) == gm_core::trace::Contents::Empty
            };
            (open(spawn.origin) && open(before)).then_some((spawn.origin, spawn.yaw, before))
        })
        .expect("a spawn of the arena with open floor before it");

    for bound in [false, true] {
        if bound {
            town.db
                .trial_pass(student.character, "rite", &"town".to_string(), 1)
                .await
                .unwrap();
        }
        put(&town, &student, "arena", stands, faces).await;
        put(&town, &killer, "arena", before, faces + 180.0).await;
        let ticket = student.ticket_for("arena").await;
        let hand = Hand::join(&ticket, "Student", faces, arena_map.clone()).await;
        assert_eq!(hand.shared.lock().unwrap().own.as_ref(), Some(&own));
        // Another body's preset, and then another: both taken for the next respawn here,
        // and the hub is told neither.
        let chosen = content.build("blade").unwrap().clone();
        let blade = FromClient::Respec(BuildChoice::Preset("blade".into()));
        assert_eq!(hand.ask(ironclad.clone()).await, Ok(()), "bound: {bound}");
        assert_eq!(student.stored_build(&town.db).await, own);
        assert_eq!(hand.ask(blade).await, Ok(()));
        // A build of one's own making is not (S-11): neither a whole one, which could be
        // any that adds up, nor a body's; and what was chosen before stands.
        let mut made = chosen.clone();
        made.attributes.str_ -= 1;
        made.attributes.con += 1;
        let elder = content.bodies.iter().find(|b| b.key == "elder").unwrap();
        let body = BodyChoice {
            body: "elder".into(),
            mode: elder.mode,
            attributes: elder.suggested,
            aspects: gm_core::matrix::Aspects::NONE,
            actives: vec![content.find("blink").unwrap()],
        };
        for making in [BuildChoice::Custom(made), BuildChoice::Body(body)] {
            assert_eq!(
                hand.ask(FromClient::Respec(making)).await,
                Err("In the Arena you can only switch to a ready-made build.".to_string())
            );
        }
        // Worn there: it stands as itself until it falls, and what it stands up in is
        // the build it chose last, on the connection it has.
        tokio::time::sleep(Duration::from_millis(300)).await;
        {
            let s = hand.shared.lock().unwrap();
            assert!(s.alive, "standing, as itself");
            let told = s
                .heard
                .iter()
                .any(|m| matches!(m, FromZone::BuildApplied(_)));
            assert!(!told, "nothing is worn before the respawn");
        }
        let ticket = killer.ticket_for("arena").await;
        let blade = Hand::join(&ticket, "Killer", faces + 180.0, arena_map.clone()).await;
        // (Walking into it: a blow moves a Soldier back, out of a standing sword's reach.)
        blade.shared.lock().unwrap().forward = 1.0;
        let started = Instant::now();
        while hand.shared.lock().unwrap().alive {
            assert!(
                started.elapsed() < Duration::from_secs(40),
                "the student still stands, with {} health",
                hand.health()
            );
            blade.swing().await;
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        hand.until("the student on its feet again", |s| s.alive)
            .await;
        assert_eq!(applied(&hand).await, chosen, "bound: {bound}");
        assert_eq!(student.stored_build(&town.db).await, own);
        blade.leave().await;
        // Leaving saves where it stood and how long it played: not what it had chosen.
        hand.leave().await;
        let hand = Hand::join(&student.ticket().await, "Student", 0.0, town.map.clone()).await;
        assert_eq!(hand.shared.lock().unwrap().own.as_ref(), Some(&own));
        assert_eq!(student.stored_build(&town.db).await, own);
        hand.leave().await;
    }
    println!("respec: a costume in the arena, bound or not; the town gets the character's own");
}

// ---------- the change made safe (the review of 2026-12-24: J-02, J-05, J-09) ----------

/// The hub is slow (J-02). The zone's patience ends and the player is told, once, that
/// the answer is late; nothing else is asked for the character while it is out, so no two
/// answers cross; and what the hub took in the end is the body's build, without the
/// player asking again: the zone and the hub hold one build. A refusal that comes late is
/// said in a line.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_late_answer_of_the_hub_is_the_body_s_build_all_the_same() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let (town, _running) = stand_up_with(&url, true, |cfg| {
        cfg.build_patience = Duration::from_millis(500);
    })
    .await;
    let (mage, choice) = newcomer(&town, "Mage", "sorceress").await;
    let hand = Hand::join(&mage.ticket().await, "Mage", 0.0, town.map.clone()).await;
    let was = hand.shared.lock().unwrap().own.clone().unwrap();
    let mut wanted = choice.clone();
    wanted.attributes.spr -= 4;
    wanted.attributes.con += 4;
    let ask = |choice: &BodyChoice| FromClient::Respec(BuildChoice::Body(choice.clone()));
    let hold = async || {
        let mut held = town.db.pool().begin().await.unwrap();
        sqlx::query("select id from characters where id = $1 for update")
            .bind(mage.character)
            .execute(&mut *held)
            .await
            .unwrap();
        held
    };

    // Somebody holds the character's row: the hub's write waits behind it, longer than
    // the zone waits for the hub.
    let held = hold().await;
    assert_eq!(
        hand.ask(ask(&wanted)).await,
        Err(w(W::SaidBuildLateText).into())
    );
    assert_eq!(mage.stored_build(&town.db).await, was);
    // The ask is still out, a second later too (the gate's own second is over by then):
    // nothing else is asked for the character, not its old build back and not a thing
    // to wear.
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert_eq!(hand.ask(ask(&choice)).await, Err(gate().into()));
    assert_eq!(
        hand.ask(FromClient::Wear { item: 1 }).await,
        Err(gate().into())
    );
    assert_eq!(mage.stored_build(&town.db).await, was);
    // The row is let go: the hub writes, and its answer, late as it is, is applied.
    held.rollback().await.unwrap();
    let now = applied(&hand).await;
    assert_eq!(now.attributes, wanted.attributes);
    assert_eq!(
        mage.stored_build(&town.db).await,
        now,
        "the zone and the hub hold one build"
    );
    // Told once: the late answer is the build itself, not a second `RespecResult`.
    tokio::time::sleep(Duration::from_millis(300)).await;
    let results = |s: &Shared| {
        s.heard
            .iter()
            .filter(|m| matches!(m, FromZone::RespecResult(_)))
            .count()
    };
    assert_eq!(results(&hand.shared.lock().unwrap()), 0);

    // A refusal that comes late. The hub's write waits again, and what it waited behind
    // took the row out of its reach (another body, as far as the write can tell): the
    // player, who was told the build would change, is told in a line that it did not.
    let mut held = hold().await;
    assert_eq!(
        hand.ask_when_calm(ask(&choice)).await,
        Err(w(W::SaidBuildLateText).into())
    );
    let body = now.body.expect("a body's build") as i32;
    sqlx::query("update characters set build = jsonb_set(build, '{body}', '250') where id = $1")
        .bind(mage.character)
        .execute(&mut *held)
        .await
        .unwrap();
    held.commit().await.unwrap();
    hand.until("the late refusal, in a line", |s| {
        s.heard.iter().any(|m| {
            matches!(m, FromZone::ChatFrom { from: 0, text }
                if text.starts_with(w(W::SaidBuildLateRefusedText)))
        })
    })
    .await;
    sqlx::query(
        "update characters set build = jsonb_set(build, '{body}', to_jsonb($2::int)) where id = $1",
    )
    .bind(mage.character)
    .bind(body)
    .execute(town.db.pool())
    .await
    .unwrap();
    assert_eq!(mage.stored_build(&town.db).await, now);
    // The answer is in, and the gate is open: as often as it wants, again.
    assert_eq!(hand.ask_when_calm(ask(&choice)).await, Ok(()));
    assert_eq!(applied(&hand).await, was);
    assert_eq!(mage.stored_build(&town.db).await, was);
}

/// A change of build resets no cooldown (J-09). The Quickening cools for twenty seconds:
/// asked for the build it has, the body is answered and nothing happens to it at all;
/// asked for other points, it has them, and the Quickening goes on cooling in the kit of
/// the new build. (Until 2026-12-24 either was a reset: cast, ask, cast again.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_of_build_resets_no_cooldown_and_the_same_build_changes_nothing() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up(&url, true).await;
    let (mage, choice) = newcomer(&town, "Mage", "sorceress").await;
    // (The Second move and the Weapon skill are the ladder's to open, SKILLS.md 5.)
    for step in ["yard", "gate"] {
        let zone = "town".to_string();
        town.db
            .trial_pass(mage.character, step, &zone, 0)
            .await
            .unwrap();
    }
    let hand = Hand::join(&mage.ticket().await, "Mage", 0.0, town.map.clone()).await;
    let was = hand.shared.lock().unwrap().own.clone().unwrap();
    let ask = |choice: &BodyChoice| FromClient::Respec(BuildChoice::Body(choice.clone()));
    let rested = hand.shared.lock().unwrap().focus;
    hand.press_active(1).await;
    hand.until("the Quickening's cost", |s| s.focus <= rested - 2.5)
        .await;
    // Cast again while it cools: nothing, and no focus goes. (What the rest is
    // measured against: three of focus a cast, none back to a body on its feet.)
    let cast_again = async || {
        hand.press_active(1).await;
        tokio::time::sleep(Duration::from_millis(600)).await;
        hand.shared.lock().unwrap().focus
    };
    let spent = cast_again().await;
    assert!(spent > rested - 4.0, "one cast: {spent} of {rested}");

    // The build it has: answered, nothing applied, nobody told, and it still cools.
    assert_eq!(hand.ask(ask(&choice)).await, Ok(()));
    let still = cast_again().await;
    {
        let s = hand.shared.lock().unwrap();
        let told = s
            .heard
            .iter()
            .any(|m| matches!(m, FromZone::BuildApplied(_)));
        assert!(!told, "the build it has is not applied again");
    }
    assert!(
        (still - spent).abs() < 0.9,
        "the same build let it cast again: {still} after {spent}"
    );
    assert_eq!(mage.stored_build(&town.db).await, was);

    // Other points (the mind's stay, so the focus has the room it had): the build is
    // the body's, and the Quickening cools on.
    let mut wanted = choice.clone();
    wanted.attributes.spr -= 4;
    wanted.attributes.con += 4;
    assert_eq!(hand.ask_when_calm(ask(&wanted)).await, Ok(()));
    assert_eq!(applied(&hand).await.attributes, wanted.attributes);
    let still = cast_again().await;
    assert!(
        (still - spent).abs() < 0.9,
        "a change of build let it cast again: {still} after {spent}"
    );
}

/// A commander whose squad fights is in the fight (J-09): it has dealt and taken nothing,
/// so the fight lock does not hold it, and its build does not change all the same while
/// the encounter its recruit struck is engaged.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_is_not_changed_while_the_squad_fights() {
    no_build_while_the_squad_fights(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_build_is_not_changed_while_the_squad_fights() {
    no_build_while_the_squad_fights(Ground::Land).await;
}

async fn no_build_while_the_squad_fights(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let (town, _running) = stand_up_on(ground, &url, true, |cfg| {
        cfg.squads = true;
        cfg.recruits = vec!["blade".into()];
    })
    .await;
    let (mage, choice) = newcomer(&town, "Mage", "sorceress").await;
    let was = mage.stored_build(&town.db).await;
    let (at, facing) = before_the_lone_dummy(&town);
    put(&town, &mage, "town", at, facing).await;
    let hand = Hand::join(&mage.ticket().await, "Mage", facing, town.map.clone()).await;
    let recruit = hand
        .until("the recruit the zone lends", |s| {
            s.heard.iter().find_map(|m| match m {
                FromZone::Squad(list) => list.first().map(|e| e.id),
                _ => None,
            })
        })
        .await
        .unwrap();
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let dummy = content
        .creatures
        .iter()
        .position(|c| c.key == "dummy")
        .expect("the dummy ships");
    let dummies: Vec<u32> = hand
        .until("the town's people", |s| {
            s.heard.iter().find_map(|m| {
                match m {
                FromZone::Roster(list) => Some(
                    list.iter()
                        .filter(|e| {
                            matches!(e.kind, BodyKind::Creature { def } if def as usize == dummy)
                        })
                        .map(|e| e.id)
                        .collect(),
                ),
                _ => None,
            }
            })
        })
        .await
        .unwrap();
    assert!(!dummies.is_empty(), "the zone told of its dummies");

    // From the command stance: the recruit is set on a dummy the commander sees (the one
    // before it, or another in sight; one it does not see is refused and the next named).
    let struck = |s: &mut Shared| {
        s.heard
            .iter()
            .any(|m| matches!(m, FromZone::Hit { attacker, .. } if *attacker == recruit))
    };
    hand.shared.lock().unwrap().buttons = buttons::COMMAND;
    tokio::time::sleep(Duration::from_millis(600)).await;
    let mut ordered = false;
    for dummy in dummies {
        let order = FromClient::Order {
            slots: 1,
            order: control::Order::Attack(dummy),
        };
        {
            let mut s = hand.shared.lock().unwrap();
            s.heard.retain(|m| !matches!(m, FromZone::OrderRefused(_)));
            s.say.push(order);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        let refused = hand
            .shared
            .lock()
            .unwrap()
            .heard
            .iter()
            .any(|m| matches!(m, FromZone::OrderRefused(_)));
        if !refused {
            ordered = true;
            break;
        }
    }
    assert!(ordered, "an order to attack a dummy was taken");
    hand.shared.lock().unwrap().buttons = 0;
    let started = Instant::now();
    while !struck(&mut hand.shared.lock().unwrap()) {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the recruit never struck the dummy"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // The commander stood back: no blow of its own, none taken. Refused, in the words of
    // the encounter and not of the lock, and the hub holds what it held.
    let mut wanted = choice.clone();
    wanted.attributes.spr -= 4;
    wanted.attributes.con += 4;
    let ask = FromClient::Respec(BuildChoice::Body(wanted));
    assert_eq!(
        hand.ask(ask).await,
        Err(w(W::SaidBuildFightGoesOnText).into())
    );
    assert_eq!(mage.stored_build(&town.db).await, was);
}

/// A change of the control style is no reload (J-05). A Soldier in the first-person
/// style puts on a musket, loaded as a gun is issued, with its balls behind it. Fired
/// and put away, switched to the action style and back: the musket is as empty as it was
/// left, the balls are as many as they were, and loading it takes one of them. And a body that
/// arrives in the action style with the musket in hands that do not fire it has its balls
/// behind the gun when it switches (none of them, while the stacks were counted before
/// the gun was in the hand).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_musket_fired_is_still_empty_after_a_switch_away_and_back() {
    a_musket_fired_stays_empty(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_musket_fired_is_still_empty_after_a_switch_away_and_back() {
    a_musket_fired_stays_empty(Ground::Land).await;
}

async fn a_musket_fired_stays_empty(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up_on(ground, &url, true, |_| {}).await.0;
    let (bran, choice) = newcomer(&town, "Bran", "soldier").await;
    let musket = carry_a_musket(&town, &bran).await;
    // Where no creature of the town is in the ball's way.
    let (at, _) = before_the_lone_dummy(&town);
    let away = a_clear_way(&town, at);
    put(&town, &bran, "town", at, away).await;
    let hand = Hand::join(&bran.ticket().await, "Bran", away, town.map.clone()).await;
    let ask = |mode: Mode| {
        FromClient::Respec(BuildChoice::Body(BodyChoice {
            mode,
            ..choice.clone()
        }))
    };
    // (A firearm is put on by a body whose hands hold one: the hub's rule.)
    assert_eq!(hand.ask(ask(Mode::Fps)).await, Ok(()));
    let wear = FromClient::Wear { item: musket };
    assert_eq!(hand.ask_when_calm(wear).await, Ok(()));
    // (Thirty balls, or more where a starter's own came with the switch.)
    let balls = carried(&bran, "ball").await as u16;
    assert!(balls >= 30);
    hand.until("the musket, loaded, and its balls", |s| {
        s.guns[0] == (1, balls)
    })
    .await;
    // One shot at nothing, and the knife in hand before the musket loads itself again
    // (2.8 s; a gun that is not in hand is not loaded).
    hand.shared.lock().unwrap().buttons = buttons::PRIMARY;
    hand.until("the shot", |s| s.guns[0].0 == 0).await;
    {
        let mut s = hand.shared.lock().unwrap();
        s.buttons = 0;
        s.held = 2;
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(hand.shared.lock().unwrap().guns[0], (0, balls));

    // Away and back.
    assert_eq!(hand.ask_when_calm(ask(Mode::Action)).await, Ok(()));
    assert_eq!(applied(&hand).await.mode, Mode::Action);
    assert_eq!(hand.ask_when_calm(ask(Mode::Fps)).await, Ok(()));
    assert_eq!(applied(&hand).await.mode, Mode::Fps);
    let back = hand.pools_after_the_change().await;
    assert_eq!(back.guns[0], (0, balls), "no free load, and no ball lost");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(hand.shared.lock().unwrap().guns[0], (0, balls));

    // The musket in hand again loads itself, from what is carried: the hub's books follow.
    hand.shared.lock().unwrap().held = 0;
    let started = Instant::now();
    while hand.shared.lock().unwrap().guns[0] != (1, balls - 1) {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the musket never loaded: {:?}",
            hand.shared.lock().unwrap().guns[0]
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let started = Instant::now();
    loop {
        let held = carried(&bran, "ball").await as u16;
        if held == balls - 1 {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the hub still holds {held} balls"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // Away again, and gone: it comes back in the action style, the musket worn in hands
    // that do not fire it, and the switch finds every ball it carries behind the gun.
    assert_eq!(hand.ask_when_calm(ask(Mode::Action)).await, Ok(()));
    hand.leave().await;
    let hand = Hand::join(&bran.ticket().await, "Bran", away, town.map.clone()).await;
    let arrived = hand.shared.lock().unwrap().own.clone().unwrap();
    assert_eq!(arrived.mode, Mode::Action);
    assert_eq!(hand.ask_when_calm(ask(Mode::Fps)).await, Ok(()));
    hand.until("the balls behind the gun after the switch", |s| {
        s.guns[0].1 == balls - 1
    })
    .await;
}

// ---------- the hands follow the style, and the build's number (MATRIX.md 25.2) ----------

/// What a client heard since its last asking, of the messages a change of build is made
/// of, in the order they came: `R` its `RespecResult`, `B` a `BuildApplied`, `W` a `Worn`,
/// `L` a `Look` of its own body.
fn told(hand: &Hand) -> String {
    let s = hand.shared.lock().unwrap();
    s.heard
        .iter()
        .filter_map(|m| match m {
            FromZone::RespecResult(_) => Some('R'),
            FromZone::BuildApplied(_) => Some('B'),
            FromZone::Worn(_) => Some('W'),
            FromZone::Look { id, .. } if *id == s.id => Some('L'),
            _ => None,
        })
        .collect()
}

/// What the zone last said the own body holds in its right hand and its left (`Look`).
fn holds(hand: &Hand) -> Option<(u16, u16)> {
    let s = hand.shared.lock().unwrap();
    s.heard.iter().rev().find_map(|m| match m {
        FromZone::Look { id, look } if *id == s.id => Some((look.held, look.off)),
        _ => None,
    })
}

/// The hands follow the style, through the zone and on the client's connection. A
/// Soldier with the starter's sword and shield changes to the first-person style: the
/// build is told first, then the kit of the hands it ends with, once, then what
/// everybody sees it hold, the musket, loaded as issued, its balls behind it. Fired
/// empty and back in the action style: the sword is in the hand again and swings. The
/// first-person style again: the same musket, as empty as it was left, and the balls
/// as many. And where the hub finds nothing to put into the hand (the sword is in
/// storage), the player is told in a line what to do.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hands_follow_the_style_and_the_musket_keeps_its_rounds() {
    the_hands_follow_the_style(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_the_hands_follow_the_style_and_the_musket_keeps_its_rounds() {
    the_hands_follow_the_style(Ground::Land).await;
}

async fn the_hands_follow_the_style(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up_on(ground, &url, true, |_| {}).await.0;
    let looks = gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");
    let (sword, musket, shield) = (
        looks.prop_index("sword"),
        looks.prop_index("musket"),
        looks.prop_index("shield"),
    );
    let (bran, choice) = newcomer(&town, "Bran", "soldier").await;
    let (at, _) = before_the_lone_dummy(&town);
    let away = a_clear_way(&town, at);
    put(&town, &bran, "town", at, away).await;
    let hand = Hand::join(&bran.ticket().await, "Bran", away, town.map.clone()).await;
    let ask = |mode: Mode| {
        FromClient::Respec(BuildChoice::Body(BodyChoice {
            mode,
            ..choice.clone()
        }))
    };
    let worn = async || -> Vec<String> {
        let (_, has) = bran.inventory().await;
        let mut worn: Vec<String> = has
            .iter()
            .filter(|i| i.worn)
            .map(|i| i.template.clone())
            .collect();
        worn.sort();
        worn
    };
    assert_eq!(worn().await, ["shield", "sword"], "the starter's own");

    // There. The build first, the kit of its new hands once, what it holds, the answer.
    assert_eq!(hand.ask(ask(Mode::Fps)).await, Ok(()));
    assert_eq!(applied(&hand).await.mode, Mode::Fps);
    let balls = carried(&bran, "ball").await as u16;
    assert_eq!(balls, 30, "the starter's shot");
    hand.until("the musket, loaded, and its balls", |s| {
        s.guns[0] == (1, balls)
    })
    .await;
    hand.pools_after_the_change().await;
    let order = told(&hand);
    assert!(
        order.starts_with("BWL") && order.matches('W').count() == 1 && order.contains('R'),
        "the build, then the kit once, then the look: {order}"
    );
    assert_eq!(holds(&hand).map(|h| h.0), Some(musket));
    assert_eq!(worn().await, ["musket", "shield"]);

    // One shot at nothing, and the knife in hand before the musket loads itself.
    hand.shared.lock().unwrap().buttons = buttons::PRIMARY;
    hand.until("the shot", |s| s.guns[0].0 == 0).await;
    {
        let mut s = hand.shared.lock().unwrap();
        s.buttons = 0;
        s.held = 2;
    }

    // And back: the sword and the shield, in the hands they were in.
    assert_eq!(hand.ask_when_calm(ask(Mode::Action)).await, Ok(()));
    assert_eq!(applied(&hand).await.mode, Mode::Action);
    hand.pools_after_the_change().await;
    assert_eq!(holds(&hand), Some((sword, shield)));
    assert_eq!(worn().await, ["shield", "sword"]);

    // There again: the same musket, as empty as it was left, its balls as many.
    assert_eq!(hand.ask_when_calm(ask(Mode::Fps)).await, Ok(()));
    assert_eq!(applied(&hand).await.mode, Mode::Fps);
    let back = hand.pools_after_the_change().await;
    assert_eq!(back.guns[0], (0, balls), "no free load, and no ball lost");
    // (The knife is still the weapon in hand, of the three a gun build switches between.)
    hand.shared.lock().unwrap().held = 0;
    hand.until("the musket in hand", |s| {
        let own = s.id;
        s.heard.iter().rev().find_map(|m| match m {
            FromZone::Look { id, look } if *id == own => Some(look.held == musket),
            _ => None,
        }) == Some(true)
    })
    .await;
    assert_eq!(worn().await, ["musket", "shield"]);
    assert_eq!(carried(&bran, "musket").await, 1, "no second musket");

    // The sword put away meanwhile: the hub finds nothing for the hand, and the zone
    // says what to do about it, after the change.
    let (_, has) = bran.inventory().await;
    let blade = has.iter().find(|i| i.template == "sword").unwrap().id;
    let direct = Economy::new(town.db.pool().clone());
    // (The starter's own stays with it for good, ECONOMY.md 9.2: here it stands for a sword
    // that was found, which can go.)
    sqlx::query("update items set starter = false where id = $1")
        .bind(blade)
        .execute(town.db.pool())
        .await
        .unwrap();
    direct.storage_deposit(bran.character, blade).await.unwrap();
    assert_eq!(hand.ask_when_calm(ask(Mode::Action)).await, Ok(()));
    hand.until("the line about empty hands", |s| {
        s.heard.iter().any(
            |m| matches!(m, FromZone::ChatFrom { from: 0, text } if text == w(W::SaidBuildHandsEmptyText)),
        )
    })
    .await;
    assert_eq!(worn().await, ["shield"]);
    assert_eq!(direct.audit().await, Ok(0));
}

/// The first switch to the first-person style brings two new things, and a bag with no
/// room for them refuses the whole change in a sentence: the body is what it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_full_bag_refuses_the_first_switch_in_a_sentence() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up(&url, true).await;
    let (bran, choice) = newcomer(&town, "Bran", "soldier").await;
    let was = bran.stored_build(&town.db).await;
    let direct = Economy::new(town.db.pool().clone());
    let room = gm_hub::economy::INVENTORY_SLOTS as usize - bran.inventory().await.1.len();
    let parts = vec![(bran.character, "gem/quartz".to_string()); room];
    direct.grant_components("town", &parts, 0).await.unwrap();
    let hand = Hand::join(&bran.ticket().await, "Bran", 0.0, town.map.clone()).await;
    let fps = FromClient::Respec(BuildChoice::Body(BodyChoice {
        mode: Mode::Fps,
        ..choice.clone()
    }));
    // The sentence names no number: how many places are wanted is one, two or more (a stack
    // that is carried already takes the new ones up), and the refusal does not say.
    let why = hand.ask(fps).await.unwrap_err();
    assert_eq!(why, w(W::SaidBuildNoRoomText));
    assert!(!why.contains("two"), "{why}");
    assert_eq!(bran.stored_build(&town.db).await, was);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(told(&hand), "R", "nothing was applied, worn or shown");
}

/// A build's number (MATRIX.md 25.2). The hub's build changes behind the zone's back (no
/// request of the zone's: an operator's statement here, a lost answer in life); the next
/// reading the zone is given names the newer number, the zone asks the hub for the
/// build, and the body wears it: the two hold one build again with no further claim.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_that_names_a_newer_build_brings_it() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let town = stand_up(&url, true).await;
    let (mage, _) = newcomer(&town, "Mage", "sorceress").await;
    let hand = Hand::join(&mage.ticket().await, "Mage", 0.0, town.map.clone()).await;
    let was = hand.shared.lock().unwrap().own.clone().unwrap();

    // Two points from the spirit to the body, written where the zone does not see it.
    let points = "update characters set build = jsonb_set(jsonb_set(build, \
         '{attributes,spr}', to_jsonb((build->'attributes'->>'spr')::int - 2)), \
         '{attributes,con}', to_jsonb((build->'attributes'->>'con')::int + 2)) where id = $1";
    sqlx::query(points)
        .bind(mage.character)
        .execute(town.db.pool())
        .await
        .unwrap();
    let hub_s = mage.stored_build(&town.db).await;
    assert_eq!(hub_s.attributes.con, was.attributes.con + 2);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!told(&hand).contains('B'), "nobody told the zone");

    // Any reading: the item bar arranged at the hub, of which the zone is told.
    hand.shared.lock().unwrap().heard.clear();
    assert_eq!(
        mage.econ(EconOp::SetBar {
            cells: vec![None, Some("kit".to_string()), None, None]
        })
        .await,
        EconReply::Done
    );
    assert_eq!(
        applied(&hand).await,
        hub_s,
        "the body wears the hub's build"
    );
    hand.until("the bar of that reading", |s| s.bar[1] > 0)
        .await;
}

/// A zone whose hub is gone ends, and not well: nothing it did from then on would be
/// saved or reported to anybody, and no hub that starts again knows it. Whoever played
/// there is sent away; what runs the stack starts it again whole.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_zone_whose_hub_is_gone_ends() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let (town, running) = stand_up_with(&url, true, |_| {}).await;
    let (mage, _) = newcomer(&town, "Mage", "sorceress").await;
    let hand = Hand::join(&mage.ticket().await, "Mage", 0.0, town.map.clone()).await;
    assert!(!running.zone.is_finished(), "the zone runs under its hub");

    running.hub_stop.send(()).expect("the hub runs");
    let stopped = Instant::now();
    let ended = tokio::time::timeout(Duration::from_secs(30), running.zone)
        .await
        .expect("the zone ends when its hub is gone")
        .expect("the zone's task");
    let why = ended
        .expect_err("a zone without its hub does not end well")
        .to_string();
    assert!(why.contains("the hub is lost"), "{why}");
    println!(
        "hub lost: the zone ended {:.1} s after the hub stopped: {why}",
        stopped.elapsed().as_secs_f32()
    );
    // And whoever played there is no longer held in a zone nobody hears.
    let started = Instant::now();
    while !hand.task.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "the player was left in the zone"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// The kit (MODES.md 11.3) over the real protocol: bought at a stall (the zone learns the
/// stack from the reading after the buy), used with a press of `USE` when hurt (a use of a
/// second and a half, the heal at its end, one kit fewer at the hub), and begun for nothing
/// at full health (cleared by the zone the same tick, the kit kept).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_kit_bought_at_a_stall_heals_on_a_press_and_is_kept_at_full_health() {
    a_kit_bought_at_a_stall(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_kit_bought_at_a_stall_heals_on_a_press_and_is_kept_at_full_health() {
    a_kit_bought_at_a_stall(Ground::Land).await;
}

async fn a_kit_bought_at_a_stall(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    if let Ok(filter) = std::env::var("GM_TRACE") {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_test_writer()
            .try_init();
    }
    let Town {
        db,
        hub_addr,
        hub_cert,
        world,
        map,
        grid,
    } = stand_up_on(ground, &url, false, |_| {}).await.0;
    let smith = Someone::new(hub_addr, &hub_cert, "Smith", "ironclad").await;
    let buyer = Someone::new(hub_addr, &hub_cert, "Buyer", "blade").await;
    // (Nothing leaves a character before the Yard, ECONOMY.md 9.2: these are past it.)
    for id in [smith.character, buyer.character] {
        let passed = db.trial_pass(id, "yard", &"town".to_string(), 1).await;
        assert!(passed.is_ok(), "{passed:?}");
    }
    let tile = on_the_ground(
        &world,
        grid.centre(grid.base_x, grid.base_y).expect("a tile"),
    );
    let up = Vec3::Z * (1.0 - Hull::Player.mins().z);
    let (sin, cos) = grid.yaw.to_radians().sin_cos();
    let front = tile + Vec3::new(cos, sin, 0.0) * 52.0;
    assert!(
        db.place(smith.character, "town", (tile + up).into(), grid.yaw)
            .await
            .unwrap()
    );
    assert!(
        db.place(
            buyer.character,
            "town",
            (front + up).into(),
            grid.yaw + 180.0
        )
        .await
        .unwrap()
    );
    let smith_hand = Hand::join(&smith.ticket().await, "Smith", grid.yaw, map.clone()).await;
    let buyer_hand = Hand::join(
        &buyer.ticket().await,
        "Buyer",
        grid.yaw + 180.0,
        map.clone(),
    )
    .await;
    let full = buyer_hand.health();
    assert!(full > 0);

    // Three kits on the keeper's stall; the buyer, who carries none, buys them.
    assert_eq!(smith_hand.ask(FromClient::StallOpen).await, Ok(()));
    let stall = buyer_hand
        .until("the stall", |s| {
            s.stalls.iter().find(|x| x.owner == "Smith").map(|x| x.id)
        })
        .await
        .unwrap();
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let direct = Economy::new(db.pool().clone()).with_stacks(&items);
    let kits = direct.grant_stack(smith.character, "kit", 3).await.unwrap();
    direct
        .grant_coin_as(buyer.character, 2_500, "grant", 0)
        .await
        .unwrap();
    let EconReply::Id(listing) = smith
        .econ(EconOp::StallList {
            item: kits,
            price: 600,
        })
        .await
    else {
        panic!("list")
    };
    assert_eq!(buyer_hand.shared.lock().unwrap().bar, [0; 4]);
    assert_eq!(
        buyer_hand
            .ask_when_calm(FromClient::StallBuy {
                stall,
                listing,
                price: 600
            })
            .await,
        Ok(())
    );
    // The zone read the stack after the buy, and the own block carries it on the first
    // cell: the bar's default for a character that never arranged it (MODES.md 11.7).
    buyer_hand
        .until("the zone to learn of the kits", |s| s.bar == [3, 0, 0, 0])
        .await;
    let heals = buyer
        .inventory()
        .await
        .1
        .iter()
        .find(|i| i.template == "kit")
        .map(|i| {
            assert_eq!((i.quantity, i.cap), (3, 5));
            i.does
                .iter()
                .find_map(|d| d.strip_prefix("Heals ")?.strip_suffix(" health"))
                .and_then(|n| n.parse::<i32>().ok())
                .expect("what a kit heals, in its words")
        })
        .expect("the kits in the inventory");

    // At full health a press begins nothing that lasts: the kit is kept.
    buyer_hand.press_item(1).await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    {
        let s = buyer_hand.shared.lock().unwrap();
        assert!(s.using.is_none(), "at full health the zone clears the use");
        assert_eq!(s.bar, [3, 0, 0, 0]);
    }

    // Hurt by the keeper's hammer, the press heals: a second and a half later, the kit's
    // worth (to full), one kit fewer.
    smith_hand.swing().await;
    let hurt = buyer_hand
        .until("the blow to land", |s| {
            (s.health < full).then_some(s.health)
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    buyer_hand.press_item(1).await;
    buyer_hand
        .until("the use to begin", |s| s.using == Some(0))
        .await;
    let began = Instant::now();
    let (healed_to, kits_left) = buyer_hand
        .until("the heal", |s| {
            (s.health > hurt).then_some((s.health, s.bar[0]))
        })
        .await
        .unwrap();
    let took = began.elapsed();
    assert!(
        took >= Duration::from_millis(1_200) && took <= Duration::from_millis(2_500),
        "a kit takes a second and a half, not {took:?}"
    );
    assert_eq!(healed_to, (hurt + heals).min(full));
    assert_eq!(kits_left, 2, "one kit fewer at the end");
    assert!(buyer_hand.shared.lock().unwrap().using.is_none());
    // The hub was told (Consume): the stack is two.
    let started = Instant::now();
    loop {
        let (_, has) = buyer.inventory().await;
        let kit = has.iter().find(|i| i.template == "kit").expect("the stack");
        if kit.quantity == 2 {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the hub still holds {} kits",
            kit.quantity
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    println!(
        "items: a kit bought for 6 s, pressed at {hurt} of {full}, healed {heals} to {healed_to} in {:.2} s, two left",
        took.as_secs_f32()
    );

    // The bar is the player's (LOOK.md 3.2): the kit moved to the third cell through the
    // hub, the zone is told with the gear; `F` finds nothing there now, and the third
    // cell's key uses one.
    assert_eq!(
        buyer
            .econ(EconOp::SetBar {
                cells: vec![None, None, Some("kit".to_string()), None]
            })
            .await,
        EconReply::Done
    );
    buyer_hand
        .until("the zone to learn of the bar", |s| s.bar == [0, 0, 2, 0])
        .await;
    smith_hand.swing().await;
    let hurt = buyer_hand
        .until("the second blow to land", |s| {
            (s.health < full).then_some(s.health)
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    buyer_hand.press_item(1).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    {
        let s = buyer_hand.shared.lock().unwrap();
        assert!(s.using.is_none(), "F: nothing on the first cell");
        assert_eq!(s.bar, [0, 0, 2, 0]);
    }
    buyer_hand.press_item(3).await;
    buyer_hand
        .until("the third cell's use to begin", |s| s.using == Some(2))
        .await;
    let (healed_to, left) = buyer_hand
        .until("the second heal", |s| {
            (s.health > hurt).then_some((s.health, s.bar))
        })
        .await
        .unwrap();
    assert_eq!(healed_to, (hurt + heals).min(full));
    assert_eq!(left, [0, 0, 1, 0]);
    assert_eq!(direct.audit().await, Ok(0));
}

/// A kit that was once in a trade is a kit (ECONOMY.md 6): put into the window, taken back
/// with the trade called off, and used up. The use heals, the cell is empty, and the hub's
/// next reading does not bring the kit back. (Until 2026-12-24 the trade's row kept the
/// last unit alive: a kit for ever.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_kit_once_offered_is_gone_after_its_use() {
    a_kit_once_offered(Ground::Town).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_the_land_a_kit_once_offered_is_gone_after_its_use() {
    a_kit_once_offered(Ground::Land).await;
}

async fn a_kit_once_offered(ground: Ground) {
    let Some(url) = bots::database_url() else {
        return;
    };
    let _one_at_a_time = DATABASE.lock().await;
    let Town {
        db,
        hub_addr,
        hub_cert,
        world,
        map,
        grid,
    } = stand_up_on(ground, &url, false, |_| {}).await.0;
    let smith = Someone::new(hub_addr, &hub_cert, "Smith", "ironclad").await;
    let owner = Someone::new(hub_addr, &hub_cert, "Owner", "blade").await;
    let tile = on_the_ground(
        &world,
        grid.centre(grid.base_x, grid.base_y).expect("a tile"),
    );
    let up = Vec3::Z * (1.0 - Hull::Player.mins().z);
    let (sin, cos) = grid.yaw.to_radians().sin_cos();
    let front = tile + Vec3::new(cos, sin, 0.0) * 52.0;
    let back = grid.yaw + 180.0;
    for (who, at, yaw) in [(&smith, tile, grid.yaw), (&owner, front, back)] {
        let placed = db.place(who.character, "town", (at + up).into(), yaw).await;
        assert!(placed.unwrap());
    }
    // One kit, offered in a trade that came to nothing.
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let direct = Economy::new(db.pool().clone()).with_stacks(&items);
    let kit = direct.grant_stack(owner.character, "kit", 1).await.unwrap();
    let trade = direct
        .trade_open(owner.character, smith.character)
        .await
        .unwrap();
    direct
        .trade_offer_item(trade, owner.character, kit)
        .await
        .unwrap();
    direct.trade_cancel(trade, owner.character).await.unwrap();

    let smith_hand = Hand::join(&smith.ticket().await, "Smith", grid.yaw, map.clone()).await;
    let owner_hand = Hand::join(&owner.ticket().await, "Owner", back, map.clone()).await;
    owner_hand
        .until("the kit on the first cell", |s| s.bar == [1, 0, 0, 0])
        .await;
    let full = owner_hand.health();
    smith_hand.swing().await;
    let hurt = owner_hand
        .until("the blow to land", |s| {
            (s.health < full).then_some(s.health)
        })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    owner_hand.press_item(1).await;
    let left = owner_hand
        .until("the heal", |s| (s.health > hurt).then_some(s.bar))
        .await
        .unwrap();
    assert_eq!(left, [0; 4], "the one kit is used");
    // The hub's answer to the use is a reading of what is carried: it has no kit either,
    // and the zone goes on having none.
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(owner_hand.shared.lock().unwrap().bar, [0; 4], "it is back");
    assert_eq!(carried(&owner, "kit").await, 0);
    assert_eq!(direct.audit().await, Ok(0));
}
