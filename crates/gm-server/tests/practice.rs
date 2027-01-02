//! The Yard's practice over the real protocol (START.md 3.3): a hub, the town zone and
//! clients driven by hand. Inside the practice ground a body has every cell of its kit,
//! takes a weapon from the rack in place of its own and tries that weapon's form; nothing
//! of it exists at the hub, everybody sees it, and it is over the moment the body steps
//! out. Shot is free there and the hub's stack is never touched. A practising body passes
//! no trial, though its first blow counts. Needs `GM_TEST_DATABASE_URL` (a Postgres the
//! test may wipe); without it the tests are skipped.

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::build::{ContentPack, Sheet, Worn, locked};
use gm_core::matrix::Aspects;
use gm_core::sim::{Input, anim, buttons};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_core::vocab::Mode;
use gm_hub::economy::Economy;
use gm_hub::protocol::{
    BodyChoice, BuildChoice, CharacterId, EconOp, EconReply, HubRequest, HubResponse, ItemSummary,
    SessionId, ZoneTicket,
};
use gm_hub::{Db, HubClient, HubConfig, HubKey, IngestMode};
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{
    self, ARRIVAL, FromClient, FromZone, Lesson, Look, PracticeAsk, PracticeState, RackNo,
    TrialFailure, TrialResult,
};
use gm_net::transport::{Identity, SERVER_NAME, client_config, hub_server_config, server_config};
use gm_server::{HubLink, HubLinkConfig, ZoneConfig, ZoneWorld};
use gm_words::{W, w};
use quinn::rustls::pki_types::CertificateDer;

const TOWN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/town.bsp"
);
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const SECRET: &str = "practice-zone-secret";
const PASSWORD: &str = "correct horse battery";
/// The fight lock of this test's zone.
const LOCK: Duration = Duration::from_secs(3);

/// Before the rack, in its reach (the map's `gm_goal` `rack` is a step further south).
const AT_THE_RACK: Vec3 = Vec3::new(288.0, -1380.0, 40.0);
/// The way out of the practice ground from the rack: west past the rack's stand, then
/// north over the ground's edge at y -1216, short of the masters' sight.
const WAY_OUT: [Vec3; 2] = [
    Vec3::new(100.0, -1380.0, 40.0),
    Vec3::new(100.0, -1170.0, 40.0),
];
/// In the middle of the practice ground, away from the rack and from everybody.
const INSIDE: Vec3 = Vec3::new(0.0, -1400.0, 40.0);
/// In the range's lane, which is practice ground too, at its fence, between two of its
/// posts: the third master's ring is on the other side, his post 150 units west.
const IN_THE_LANE: Vec3 = Vec3::new(470.0, -928.0, 40.0);
const WEST: f32 = 180.0;
/// North of the practice ground, before the masters' rings.
const OUTSIDE: Vec3 = Vec3::new(160.0, -1150.0, 40.0);
const NORTH: f32 = 90.0;

/// What the test tells a client to do, and what the client has seen.
#[derive(Default)]
struct Shared {
    id: u32,
    yaw: f32,
    buttons: u16,
    /// The gun mode's hand (MODES.md 3.7): 0 the gun, 1 the pistol, 2 the knife.
    held: u8,
    /// The active the next frames press (1-based; 0: none), and how hard they walk the
    /// way the body looks (1: forward).
    ability: u8,
    forward: f32,
    /// And to its right.
    side: f32,
    /// The item cell the next frames' `USE` names (1-based).
    use_slot: u8,
    health: i32,
    say: Vec<FromClient>,
    origin: Vec3,
    alive: bool,
    synced: bool,
    /// The rounds in the gun of each hand and behind it (MODES.md 11.2).
    guns: [(u8, u16); 2],
    /// The kit the zone last told (`Content`, then every `Worn`).
    kit: Worn,
    /// Where the other bodies in sight are, as the last snapshots put them, and the pose each
    /// is in.
    others: Vec<(u32, Vec3)>,
    poses: Vec<(u32, u8)>,
    /// Everything the zone said, in order.
    heard: Vec<FromZone>,
}

/// A client driven by the test.
struct Hand {
    id: u32,
    shared: Arc<Mutex<Shared>>,
    pack: ContentPack,
    task: tokio::task::JoinHandle<()>,
}

impl Hand {
    async fn join(ticket: &ZoneTicket, name: &str, yaw: f32, world: Arc<Bsp>) -> Hand {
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
        let (entity, hz) = match recv.recv().await.unwrap() {
            Some(FromZone::Welcome { entity, hz, .. }) => (entity, hz),
            other => panic!("{name}: no welcome: {other:?}"),
        };
        let (pack, own, team, kit) = match recv.recv().await.unwrap() {
            Some(FromZone::Content {
                pack,
                own,
                team,
                worn,
                ..
            }) => (pack, own, team, worn),
            other => panic!("{name}: no content: {other:?}"),
        };
        let rate = TickRate::new(hz as u32);
        let mut client = ClientState::new(entity, rate, Sheet::new(own, &pack, team));
        let shared = Arc::new(Mutex::new(Shared {
            id: entity,
            yaw,
            kit,
            ..Shared::default()
        }));
        let seen = shared.clone();
        let task = tokio::spawn(async move {
            let _endpoint = endpoint;
            let mut next = tokio::time::Instant::now();
            loop {
                tokio::select! {
                    _ = tokio::time::sleep_until(next) => {
                        next += rate.period();
                        let (input, say) = {
                            let mut s = seen.lock().unwrap();
                            s.alive = client.own_alive;
                            s.health = client.own_health;
                            s.synced = client.synced();
                            s.origin = client.mover.mv.origin;
                            s.guns = client.mover.guns.map(|g| (g.magazine, g.reserve));
                            let input = Input {
                                buttons: s.buttons,
                                yaw: s.yaw,
                                pitch: 0.0,
                                forward: s.forward,
                                side: s.side,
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
                        let others = client.others_at(t);
                        {
                            let mut s = seen.lock().unwrap();
                            s.poses = others.iter().map(|e| (e.id, e.anim)).collect();
                            s.others = others.iter().map(|e| (e.id, e.pos)).collect();
                        }
                        client.prune(t);
                    }
                    dg = conn.read_datagram() => match dg {
                        Ok(bytes) => {
                            let _ = client.on_snapshot(world.as_ref(), &bytes);
                        }
                        Err(_) => return,
                    },
                    msg = recv.recv() => match msg {
                        Ok(Some(msg)) => {
                            let mut s = seen.lock().unwrap();
                            if let FromZone::Worn(worn) = &msg {
                                s.kit = worn.clone();
                            }
                            s.heard.push(msg);
                        }
                        _ => return,
                    },
                }
            }
        });
        let hand = Hand {
            id: entity,
            shared,
            pack,
            task,
        };
        hand.until("its first snapshot", |s| {
            (s.synced && s.alive).then_some(())
        })
        .await;
        hand
    }

    fn id(&self) -> u32 {
        self.id
    }

    /// Wait until what the client has seen gives `pick` something (ten seconds at most).
    async fn until<T>(&self, what: &str, pick: impl Fn(&Shared) -> Option<T>) -> T {
        self.within(Duration::from_secs(10), what, pick).await
    }

    async fn within<T>(
        &self,
        patience: Duration,
        what: &str,
        pick: impl Fn(&Shared) -> Option<T>,
    ) -> T {
        let started = Instant::now();
        loop {
            if let Some(got) = pick(&self.shared.lock().unwrap()) {
                return got;
            }
            assert!(
                started.elapsed() < patience,
                "waited {patience:?} for {what}"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// How much the zone has said so far: what is heard after this is of after.
    fn mark(&self) -> usize {
        self.shared.lock().unwrap().heard.len()
    }

    /// The first thing heard from `mark` on that `pick` takes.
    async fn heard_since<T>(
        &self,
        mark: usize,
        what: &str,
        pick: impl Fn(&FromZone) -> Option<T>,
    ) -> T {
        self.until(what, |s| s.heard[mark..].iter().find_map(&pick))
            .await
    }

    /// Whether anything heard from `mark` on is `is`.
    fn heard(&self, mark: usize, is: impl Fn(&FromZone) -> bool) -> bool {
        self.shared.lock().unwrap().heard[mark..].iter().any(is)
    }

    async fn say(&self, msg: FromClient) {
        self.shared.lock().unwrap().say.push(msg);
    }

    /// A practice ask and the zone's answer to it. (At a person's pace: a connection
    /// hands on four asks a second and drops the rest unread.)
    async fn practise(&self, ask: PracticeAsk) -> Result<Option<PracticeState>, String> {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let mark = self.mark();
        self.say(FromClient::Practice(ask)).await;
        self.heard_since(mark, "the practice ground's answer", |m| match m {
            FromZone::Practice(answer) => Some(answer.clone()),
            _ => None,
        })
        .await
    }

    /// `practise`, for an ask the zone takes: the state after it.
    async fn practising(&self, ask: PracticeAsk) -> PracticeState {
        match self.practise(ask.clone()).await {
            Ok(Some(state)) => state,
            other => panic!("{ask:?}: {other:?}"),
        }
    }

    /// A change of build asked for until the zone no longer says to wait a moment.
    async fn respec(&self, choice: &BodyChoice) -> Result<(), String> {
        let started = Instant::now();
        loop {
            let mark = self.mark();
            self.say(FromClient::Respec(BuildChoice::Body(choice.clone())))
                .await;
            let answer = self
                .heard_since(mark, "the answer to a change of build", |m| match m {
                    FromZone::RespecResult(r) => Some(r.clone()),
                    _ => None,
                })
                .await;
            match answer {
                Err(why) if why == w(W::SaidOneAtATimeText) => {
                    assert!(started.elapsed() < Duration::from_secs(20), "{why}");
                    tokio::time::sleep(Duration::from_millis(400)).await;
                }
                other => return other,
            }
        }
    }

    async fn wear(&self, item: i64) -> Result<(), String> {
        let mark = self.mark();
        self.say(FromClient::Wear { item }).await;
        self.heard_since(mark, "the answer to a wear", |m| match m {
            FromZone::WearResult { result, .. } => Some(result.clone()),
            _ => None,
        })
        .await
    }

    fn kit(&self) -> Worn {
        self.shared.lock().unwrap().kit.clone()
    }

    fn guns(&self) -> [(u8, u16); 2] {
        self.shared.lock().unwrap().guns
    }

    /// The index of an ability of the pack.
    fn ability(&self, key: &str) -> Option<u16> {
        Some(self.pack.find(key).unwrap_or_else(|| panic!("no {key}")))
    }

    /// What the zone last said the body `id` holds (`Look`).
    fn look_of(&self, id: u32) -> Option<Look> {
        let s = self.shared.lock().unwrap();
        s.heard.iter().rev().find_map(|m| match m {
            FromZone::Look { id: whose, look } if *whose == id => Some(*look),
            FromZone::PlayerInfo {
                id: whose, look, ..
            } if *whose == id => Some(*look),
            FromZone::Roster(list) => list.iter().find(|p| p.id == id).map(|p| p.look),
            _ => None,
        })
    }

    fn origin(&self) -> Vec3 {
        self.shared.lock().unwrap().origin
    }

    /// The body in sight that stands nearest to `at`.
    async fn nearest_to(&self, at: Vec3) -> u32 {
        self.until("somebody in sight", |s| {
            let nearest = s
                .others
                .iter()
                .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)));
            nearest
                .filter(|(_, pos)| pos.distance(at) < 64.0)
                .map(|(id, _)| *id)
        })
        .await
    }

    /// Turn to the body `id`, where it is now; nothing when it is not in sight.
    fn face(&self, id: u32) {
        let mut s = self.shared.lock().unwrap();
        if let Some((_, pos)) = s.others.iter().find(|(other, _)| *other == id) {
            let way = *pos - s.origin;
            s.yaw = way.y.atan2(way.x).to_degrees();
        }
    }

    /// Walk to `to` (within fourteen units, along the ground), looking where it goes.
    async fn go(&self, to: Vec3) {
        let started = Instant::now();
        loop {
            let at = self.origin();
            let way = (to - at).truncate();
            if way.length() < 14.0 {
                break;
            }
            {
                let mut s = self.shared.lock().unwrap();
                (s.yaw, s.forward) = (way.y.atan2(way.x).to_degrees(), 1.0);
            }
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "walked twenty seconds to {to} and stand at {at}"
            );
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        self.shared.lock().unwrap().forward = 0.0;
    }

    /// Walk up to the body `id` and stay at arm's length of it, wherever it goes, until
    /// something heard from `mark` on gives `pick` what it looks for; half a minute at most.
    async fn stay_by<T>(
        &self,
        id: u32,
        mark: usize,
        what: &str,
        pick: impl Fn(&FromZone) -> Option<T>,
    ) -> T {
        let started = Instant::now();
        loop {
            self.face(id);
            {
                let mut s = self.shared.lock().unwrap();
                let at = s.origin;
                if let Some(got) = s.heard[mark..].iter().find_map(&pick) {
                    s.forward = 0.0;
                    return got;
                }
                let near = |(other, pos): &(u32, Vec3)| *other == id && pos.distance(at) < 56.0;
                s.forward = if s.others.iter().any(near) { 0.0 } else { 1.0 };
                assert!(
                    started.elapsed() < Duration::from_secs(30),
                    "half a minute by the body {id} for {what}, at {at}"
                );
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
    }

    /// Walk the way `yaw` looks until `there` says the body has arrived.
    async fn walk(&self, yaw: f32, what: &str, there: impl Fn(Vec3) -> bool) {
        {
            let mut s = self.shared.lock().unwrap();
            (s.yaw, s.forward) = (yaw, 1.0);
        }
        self.until(what, |s| there(s.origin).then_some(())).await;
        self.shared.lock().unwrap().forward = 0.0;
    }

    /// Attack until a blow of this body lands on another: whom, and how hard.
    async fn strike(&self) -> (u32, u16) {
        let (mark, id) = (self.mark(), self.id());
        self.attack_until(mark, "a blow landing", |m| match m {
            FromZone::Hit {
                attacker,
                target,
                amount,
                ..
            } if *attacker == id && *target != id => Some((*target, *amount)),
            _ => None,
        })
        .await
    }

    /// One shot of the gun in hand: the trigger pulled (and pulled again: a pull in the
    /// frame a weapon comes to the hand fires nothing) until the round is gone.
    async fn fire(&self, which: &str) {
        let started = Instant::now();
        while self.guns()[0].0 != 0 {
            let pull = started.elapsed().as_millis() % 500 < 350;
            self.shared.lock().unwrap().buttons = if pull { buttons::PRIMARY } else { 0 };
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "{which} was not fired in ten seconds: {:?}",
                self.guns()
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        self.shared.lock().unwrap().buttons = 0;
    }

    /// Attack again and again (a press, a pause) until something heard from `mark` on
    /// gives `pick` what it looks for; a minute at most.
    async fn attack_until<T>(
        &self,
        mark: usize,
        what: &str,
        pick: impl Fn(&FromZone) -> Option<T>,
    ) -> T {
        let started = Instant::now();
        loop {
            for buttons in [buttons::PRIMARY, 0] {
                self.shared.lock().unwrap().buttons = buttons;
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            let s = self.shared.lock().unwrap();
            if let Some(got) = s.heard[mark..].iter().find_map(&pick) {
                return got;
            }
            let mine = s.id;
            let hits: Vec<(u32, u16)> = s.heard[mark..]
                .iter()
                .filter_map(|m| match m {
                    FromZone::Hit {
                        attacker,
                        target,
                        amount,
                        ..
                    } if *attacker == mine || *target == mine => Some((*target, *amount)),
                    _ => None,
                })
                .collect();
            let said: Vec<String> = s.heard[mark..]
                .iter()
                .filter(|m| !matches!(m, FromZone::Hit { .. } | FromZone::Look { .. }))
                .map(|m| format!("{m:?}").chars().take(90).collect())
                .collect();
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "attacked for a minute for {what}, at {}; blows of and on {mine}: {hits:?}; \
                 the zone said {said:#?}",
                s.origin
            );
        }
    }

    fn health(&self) -> i32 {
        self.shared.lock().unwrap().health
    }

    /// A kit of the bar's first cell, used once health is missing: the key pressed, and
    /// pressed again, until the body has more health than it had. What it had before.
    ///
    /// `USE` is a press, not a wish (`item_step`): a blow that staggers the body in the
    /// second and a half a kit takes drops the use with the kit kept, and a key held down
    /// asks for nothing more. The one who fights back here strikes about that often, so a
    /// single press was lost in two CI runs of three; a player presses again, and so does
    /// this. A use that ends heals at once, so no second kit is ever begun.
    async fn use_a_kit(&self, whole: i32) -> i32 {
        self.within(Duration::from_secs(30), "a blow to mend", |s| {
            (s.health < whole).then_some(())
        })
        .await;
        let hurt = self.health();
        let started = Instant::now();
        loop {
            {
                let mut s = self.shared.lock().unwrap();
                (s.buttons, s.use_slot) = (buttons::USE, 1);
            }
            // Longer than the use itself: a press that took is healed inside this.
            let pressed = Instant::now();
            let mut healed = false;
            while pressed.elapsed() < Duration::from_millis(2500) {
                if self.shared.lock().unwrap().health > hurt {
                    healed = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            {
                let mut s = self.shared.lock().unwrap();
                (s.buttons, s.use_slot) = (0, 0);
            }
            if healed {
                return hurt;
            }
            assert!(
                started.elapsed() < Duration::from_secs(45),
                "pressed the kit's key for 45 s and was never healed above {hurt}"
            );
            // Let go long enough for the zone to see the key up, so the next is a press.
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    /// Hang up without a goodbye.
    async fn leave(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

struct Someone {
    hub: HubClient,
    session: SessionId,
    character: CharacterId,
    /// The body's suggestion, as the creation screen sent it.
    choice: BodyChoice,
}

impl Someone {
    async fn ticket(&self) -> ZoneTicket {
        for _ in 0..50 {
            match self
                .hub
                .request(&HubRequest::Enter {
                    session: self.session,
                    character: self.character,
                    zone: "town".into(),
                })
                .await
            {
                Ok(HubResponse::Ticket(t)) => return t,
                Ok(other) => panic!("{other:?}"),
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
        panic!("the hub never let the character in")
    }

    /// What the hub holds for the character: its purse, and every item, by id.
    async fn holds(&self) -> (i64, Vec<ItemSummary>) {
        let asked = HubRequest::Econ {
            session: self.session,
            character: self.character,
            op: EconOp::Inventory,
        };
        match self.hub.request(&asked).await.unwrap() {
            HubResponse::Econ(EconReply::Holder { coin, mut items }) => {
                items.sort_by_key(|i| i.id);
                (coin, items)
            }
            other => panic!("{other:?}"),
        }
    }

    async fn inventory(&self) -> Vec<ItemSummary> {
        self.holds().await.1
    }

    async fn coin(&self) -> i64 {
        self.holds().await.0
    }

    /// The templates the hub says are worn, sorted.
    async fn worn(&self) -> Vec<String> {
        let mut worn: Vec<String> = self
            .inventory()
            .await
            .iter()
            .filter(|i| i.worn)
            .map(|i| i.template.clone())
            .collect();
        worn.sort();
        worn
    }

    async fn carried(&self, template: &str) -> u32 {
        self.inventory()
            .await
            .iter()
            .filter(|i| i.template == template)
            .map(|i| i.quantity)
            .sum()
    }
}

/// The tests of this file share one database and wipe it: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A hub and the town zone as the play stack runs it, stood up for one test.
struct Town {
    db: Db,
    hub_addr: std::net::SocketAddr,
    hub_cert: Vec<u8>,
    world: Arc<ZoneWorld>,
    map: Arc<Bsp>,
    content: ContentPack,
    looks: gm_content::looks::Looks,
    _one_at_a_time: tokio::sync::MutexGuard<'static, ()>,
}

/// `None` without `GM_TEST_DATABASE_URL`.
async fn stand_up() -> Option<Town> {
    let url = bots::database_url()?;
    let one_at_a_time = DATABASE.lock().await;
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let looks = || gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");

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
                .join(format!("gm-practice-models-{}", std::process::id())),
            ingest: IngestMode::InProcess(gm_ingest::in_process),
            ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
            start_zone: None,
            blurbs: Vec::new(),
        },
        db.clone(),
        endpoint,
        std::future::pending(),
    ));

    let zone_identity = Identity::generate(&["localhost"]).unwrap();
    let world = Arc::new(ZoneWorld::load(Path::new(TOWN)).expect("town.bsp is built"));
    let map = Arc::new(world.bsp().clone());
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
            max_ticks: Some(64 * 300),
            content: content.clone(),
            looks: looks(),
            hub: Some(link),
            gear_after_fight: LOCK,
            gm_names: Vec::new(),
            tuning_file: None,
            wild: true,
            ..ZoneConfig::default()
        },
        world.clone(),
        zone_endpoint,
        std::future::pending(),
    ));
    Some(Town {
        db,
        hub_addr,
        hub_cert,
        world,
        map,
        content,
        looks: looks(),
        _one_at_a_time: one_at_a_time,
    })
}

impl Town {
    /// An account and a new character of `body`, as the creation screen makes it (the
    /// body's suggested spread and element, the action style), put at `at`.
    async fn newcomer(&self, name: &str, body: &str, at: Vec3, yaw: f32) -> Someone {
        let def = self.content.bodies.iter().find(|b| b.key == body).unwrap();
        let choice = BodyChoice {
            body: body.into(),
            mode: Mode::Action,
            attributes: def.suggested,
            aspects: def.element.map_or(Aspects::NONE, Aspects::one),
            actives: Vec::new(),
        };
        let hub = HubClient::connect_with_cert(self.hub_addr, self.hub_cert.clone())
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
        let HubResponse::Character(c) = hub
            .request(&HubRequest::CreateCharacter {
                session,
                name: name.into(),
                build: BuildChoice::Body(choice.clone()),
            })
            .await
            .unwrap()
        else {
            panic!("create")
        };
        assert_eq!(
            self.map.point_contents(Hull::Player, at),
            Contents::Empty,
            "a place to stand at {at}"
        );
        assert!(self.db.place(c.id, "town", at.into(), yaw).await.unwrap());
        Someone {
            hub,
            session,
            character: c.id,
            choice,
        }
    }

    /// A newcomer whose first blow on a dummy is on the hub's books: a sparring master takes
    /// nobody before that (START.md 5).
    async fn arrived(&self, name: &str, body: &str, at: Vec3, yaw: f32) -> Someone {
        let who = self.newcomer(name, body, at, yaw).await;
        let economy = Economy::new(self.db.pool().clone()).with_ladder(&self.content);
        let pass = economy.pass_trial(who.character, ARRIVAL, "town", 0, |_| None);
        assert!(pass.await.expect("the first blow is written").first);
        who
    }

    async fn join(&self, who: &Someone, name: &str, yaw: f32) -> Hand {
        Hand::join(&who.ticket().await, name, yaw, self.map.clone()).await
    }

    /// The trials the hub has on its books for a character.
    async fn passed(&self, who: &Someone) -> Vec<String> {
        let rows = self.db.trials_of(who.character).await.unwrap();
        rows.into_iter().map(|(trial, _)| trial).collect()
    }

    /// The books apart: the trials that are no question's, and the answers to brother Toma's
    /// questions (START.md 5), which the character's own deeds put there.
    async fn books(&self, who: &Someone) -> (Vec<String>, Vec<String>) {
        let all = self.passed(who).await;
        let question = |t: &String| self.content.quests.iter().any(|q| q.key == *t);
        all.into_iter().partition(|t| !question(t))
    }

    /// What a new character has in its purse, and what the Yard pays, in silver: the
    /// content's numbers (ECONOMY.md 12.1).
    fn purse(&self) -> i64 {
        i64::from(self.content.start.purse)
    }

    fn yard_pays(&self) -> u32 {
        let yard = self.content.stages.iter().find(|s| s.key == "yard");
        yard.expect("the Yard is a stage").reward.coin
    }

    fn prop(&self, key: &str) -> u16 {
        self.looks.prop_index(key)
    }

    /// Whether `at` is inside a practice ground of the town.
    fn practice_ground(&self, at: Vec3) -> bool {
        self.world
            .areas
            .iter()
            .any(|a| a.practice && a.contains(at))
    }
}

fn take(weapon: &str, off: &str) -> PracticeAsk {
    PracticeAsk::Take {
        weapon: weapon.into(),
        off: off.into(),
    }
}

/// `hand` does what the sparring master `at` asks for (START.md 5), wherever he goes, until it
/// is told a verdict on `key`; two minutes and a half at most. It strikes him; it steps back from
/// a blow of his that is shown, which any body can, or aside with a wall behind it; it uses its
/// body's skill.
async fn verdict(hand: &Hand, at: u32, mark: usize, key: &str) -> TrialResult {
    let started = Instant::now();
    let (mut walled, mut aside) = (false, 1.0);
    loop {
        hand.face(at);
        let stood = hand.origin();
        let asks = {
            let s = hand.shared.lock().unwrap();
            let said = s.heard[mark..].iter().rev().find_map(|m| match m {
                FromZone::Teaches { by, lesson } if *by == at => Some(*lesson),
                _ => None,
            });
            let swings = |(id, pose): &(u32, u8)| *id == at && *pose == anim::WINDUP;
            (said, s.poses.iter().any(swings))
        };
        let (press, ability, back) = match asks {
            (Some(Lesson::Turn), swings) => (0, 0, swings),
            (Some(Lesson::Skill { .. }), _) => (0, 1, false),
            _ => (buttons::PRIMARY, 0, false),
        };
        for on in [true, false] {
            {
                let mut s = hand.shared.lock().unwrap();
                s.buttons = if on { press } else { 0 };
                s.ability = if on { ability } else { 0 };
                (s.forward, s.side) = match (back && on, walled) {
                    (false, _) => (0.0, 0.0),
                    (true, false) => (-1.0, 0.0),
                    (true, true) => (0.0, aside),
                };
            }
            let ms = if back && on { 600 } else { 100 };
            tokio::time::sleep(Duration::from_millis(ms)).await;
        }
        if back {
            // (To the one side, then to the other: it stays about where it is.)
            aside = if walled { -aside } else { aside };
            walled = !walled && (hand.origin() - stood).length() < 32.0;
        }
        let s = hand.shared.lock().unwrap();
        let told = s.heard[mark..].iter().find_map(|m| match m {
            FromZone::TrialResult(r) if r.key == key => Some(r.clone()),
            _ => None,
        });
        if let Some(result) = told {
            return result;
        }
        let said: Vec<String> = s.heard[mark..]
            .iter()
            .filter(|m| !matches!(m, FromZone::Look { .. }))
            .map(|m| format!("{m:?}").chars().take(100).collect())
            .collect();
        assert!(
            started.elapsed() < Duration::from_secs(150),
            "no verdict on {key} in two minutes and a half; it stands at {}, looks {:.0}, alive {}, \
             health {}, he ({at}) is at {:?}; the zone said {said:#?}",
            s.origin,
            s.yaw,
            s.alive,
            s.health,
            s.others.iter().find(|o| o.0 == at)
        );
    }
}

/// START.md 3.3: inside the practice ground a new character has every cell its weapon and
/// body would have after the ladder; the ask is answered with the state; the end, asked
/// for or walked into, puts the ladder's locks back; and outside there is no beginning.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_kit_is_open_inside_the_box_and_locked_outside() {
    let Some(town) = stand_up().await else {
        return;
    };
    assert!(town.practice_ground(INSIDE) && !town.practice_ground(OUTSIDE));
    let hana = town.newcomer("Hana", "huntress", INSIDE, NORTH).await;
    let hand = town.join(&hana, "Hana", NORTH).await;
    // A new character has earned nothing of the ladder: the second move and the weapon
    // skill are shut.
    let earned = hand.kit();
    assert_eq!(earned.locked, locked::SECOND | locked::SPELL);

    // Begun: nothing lent, no rack near, and the kit open.
    let mark = hand.mark();
    let state = hand.practising(PracticeAsk::Begin).await;
    assert_eq!(state, PracticeState::default());
    assert!(hand.heard(mark, |m| matches!(m, FromZone::Worn(_))));
    let open = hand.kit();
    assert_eq!(open.locked, 0);
    assert_eq!(
        (open.primary, open.secondary, open.spell),
        (earned.primary, earned.secondary, earned.spell),
        "the same weapon, every cell of it"
    );
    assert!(open.spell.is_some(), "a bow has a weapon skill");
    // Asked again: the same state, and nothing else is said.
    let mark = hand.mark();
    assert_eq!(hand.practising(PracticeAsk::Begin).await, state);
    assert!(!hand.heard(mark, |m| matches!(m, FromZone::Worn(_))));

    // The end, asked for: the ladder's locks again.
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    assert_eq!(hand.kit(), earned);
    // Asked of a body that is not practising: answered all the same.
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));

    // And the end by walking out: told unasked, the locks back that moment.
    hand.practising(PracticeAsk::Begin).await;
    assert_eq!(hand.kit().locked, 0);
    let mark = hand.mark();
    hand.walk(NORTH, "the way out of the practice ground", |at| {
        at.y > -1180.0
    })
    .await;
    let told = hand
        .heard_since(mark, "the end of the practice", |m| match m {
            FromZone::Practice(answer) => Some(answer.clone()),
            _ => None,
        })
        .await;
    assert_eq!(told, Ok(None));
    assert_eq!(hand.kit(), earned);
    // Out there nothing begins, and the zone says where to go.
    for ask in [
        PracticeAsk::Begin,
        take("greatsword", ""),
        PracticeAsk::Form(true),
    ] {
        assert_eq!(
            hand.practise(ask).await,
            Err(w(W::SaidPracticeOutsideText).to_string())
        );
    }
    assert_eq!(hand.kit(), earned);
}

/// The director's picture of it (START.md 3.3): a new Huntress takes a greatsword from the
/// rack and has Whirlwind on the bar, and Will of Steel when she asks for the form. What
/// the rack lends is told with the state. Nothing of it exists at the hub: its inventory
/// is, item for item, what it was. And what does not fit the hands is refused in words.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rack_weapon_brings_its_kit_and_its_form_and_no_item_exists() {
    let Some(town) = stand_up().await else {
        return;
    };
    let hana = town.newcomer("Hana", "huntress", AT_THE_RACK, NORTH).await;
    let before = hana.inventory().await;
    assert_eq!(hana.worn().await, ["bow"]);
    let hand = town.join(&hana, "Hana", NORTH).await;
    let own = hand.kit();
    assert_eq!(own.primary, hand.ability("bow"));

    // A look at it: everything that hangs there, and nothing has begun.
    let mark = hand.mark();
    hand.say(FromClient::Practice(PracticeAsk::Look)).await;
    let shelf = hand
        .heard_since(mark, "what hangs on the rack", |m| match m {
            FromZone::Rack(answer) => Some(answer.clone()),
            _ => None,
        })
        .await
        .expect("she stands at it");
    let hangs = |key: &str| shelf.iter().find(|t| t.template == key).expect(key);
    let greatsword = hangs("greatsword");
    assert_eq!(greatsword.brings.attack, hand.ability("greatsword"));
    assert_eq!(greatsword.brings.skill, hand.ability("whirlwind"));
    assert_eq!(greatsword.no, None);
    assert!(hangs("greataxe").both && !hangs("sword").both);
    assert_eq!(hangs("musket").no, Some(RackNo::Style));
    assert_eq!(hangs("shield").no, Some(RackNo::BothHands), "beside a bow");
    assert!(!hand.heard(mark, |m| matches!(m, FromZone::Practice(_))));
    assert_eq!(hand.kit(), own);

    // The rack's weapon: taking it begins the practice. Its attack, its weapon skill,
    // every cell open, and no make (the stamina of its blows as written).
    let state = hand.practising(take("greatsword", "")).await;
    assert_eq!(
        (state.weapon.as_str(), state.off.as_str()),
        ("greatsword", "")
    );
    assert_eq!(state.form, None);
    let kit = hand.kit();
    assert_eq!(kit.primary, hand.ability("greatsword"));
    assert_eq!(kit.spell, hand.ability("whirlwind"));
    assert_eq!((kit.locked, kit.signature), (0, None));
    assert_eq!(kit.stamina_blows, 100);
    // What the rack lends an action body: every weapon with a model and an attack but
    // the firearms, then the pieces for the left hand.
    for lent in [
        "sword",
        "greatsword",
        "greataxe",
        "bow",
        "staff",
        "wand",
        "shield",
        "focus",
    ] {
        assert!(
            state.rack.iter().any(|t| t == lent),
            "{lent}: {:?}",
            state.rack
        );
    }
    for kept in ["musket", "pistol", "cuirass", "ball"] {
        assert!(
            !state.rack.iter().any(|t| t == kept),
            "{kept}: {:?}",
            state.rack
        );
    }
    // Everyone is told what it holds, the body itself too.
    hand.until("the greatsword in its hand", |s| {
        let own = s.id;
        s.heard.iter().rev().find_map(|m| match m {
            FromZone::Look { id, look } if *id == own => Some(look.held),
            _ => None,
        })
    })
    .await;
    assert_eq!(
        hand.look_of(hand.id()).map(|l| l.held),
        Some(town.prop("greatsword"))
    );

    // Its form as the signature, whatever the character's own Essence is (it has none).
    let state = hand.practising(PracticeAsk::Form(true)).await;
    assert_eq!(state.form, hand.ability("will_of_steel"));
    assert_eq!(hand.kit().signature, hand.ability("will_of_steel"));
    let state = hand.practising(PracticeAsk::Form(false)).await;
    assert_eq!((state.form, hand.kit().signature), (None, None));

    // A one-handed weapon and a shield beside it: the shield's wall is the guard.
    hand.practising(PracticeAsk::Form(true)).await;
    let state = hand.practising(take("sword", "shield")).await;
    assert_eq!(
        (state.weapon.as_str(), state.off.as_str()),
        ("sword", "shield")
    );
    let kit = hand.kit();
    assert_eq!(kit.primary, hand.ability("sword"));
    assert_eq!(kit.guard, hand.ability("shield_wall"));
    // (The form asked for follows the weapon in hand.)
    assert_eq!(state.form, kit.signature);
    assert!(kit.signature.is_some() && kit.signature != hand.ability("will_of_steel"));

    // What the hands do not hold, in words; the state stands.
    let refused = |words: W| Err::<Option<PracticeState>, String>(w(words).to_string());
    assert_eq!(
        hand.practise(take("musket", "")).await,
        refused(W::SaidBuildGunStyleText)
    );
    assert_eq!(
        hand.practise(take("cuirass", "")).await,
        refused(W::SaidPracticeNotOnRackText)
    );
    assert_eq!(
        hand.practise(take("no_such_thing", "")).await,
        refused(W::SaidPracticeNotOnRackText)
    );
    assert_eq!(
        hand.practise(take("shield", "sword")).await,
        refused(W::SaidPracticeNotOnRackText)
    );
    assert_eq!(
        hand.practise(take("greataxe", "shield")).await,
        refused(W::SaidPracticeTwoHandsText)
    );
    // (Her own bow takes both hands too.)
    assert_eq!(
        hand.practise(take("", "shield")).await,
        refused(W::SaidPracticeTwoHandsText)
    );
    assert_eq!(hand.kit().primary, hand.ability("sword"));

    // Put back: her own bow, and still practising, every cell open.
    let state = hand.practising(take("", "")).await;
    assert_eq!((state.weapon.as_str(), state.off.as_str()), ("", ""));
    let kit = hand.kit();
    assert_eq!((kit.primary, kit.locked), (own.primary, 0));
    assert_eq!(kit.stamina_blows, own.stamina_blows);

    // Nothing was made, moved or changed at the hub.
    hand.practising(take("greataxe", "")).await;
    assert_eq!(hana.inventory().await, before);
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    assert_eq!(hand.kit(), own);
    assert_eq!(hana.inventory().await, before);
    let economy = Economy::new(town.db.pool().clone());
    assert_eq!(economy.audit().await, Ok(0));
}

/// Leaving the practice ground ends it: the own weapon is in the hand again, the ladder's
/// locks hold, and the practice weapon went nowhere. (Dying and travelling end it by the
/// same look once a tick: `zone::practice::tests`.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn leaving_the_box_puts_the_own_weapon_back() {
    let Some(town) = stand_up().await else {
        return;
    };
    let hana = town.newcomer("Hana", "huntress", AT_THE_RACK, NORTH).await;
    let hand = town.join(&hana, "Hana", NORTH).await;
    let own = hand.kit();
    hand.practising(take("greatsword", "")).await;
    hand.practising(PracticeAsk::Form(true)).await;
    assert_eq!(hand.kit().signature, hand.ability("will_of_steel"));

    let mark = hand.mark();
    for to in WAY_OUT {
        hand.go(to).await;
    }
    let told = hand
        .heard_since(mark, "the end of the practice", |m| match m {
            FromZone::Practice(answer) => Some(answer.clone()),
            _ => None,
        })
        .await;
    assert_eq!(told, Ok(None));
    // Her bow and two cells again, and everybody is told what she holds.
    assert_eq!(hand.kit(), own);
    assert_eq!(hand.kit().locked, locked::SECOND | locked::SPELL);
    let held = hand
        .heard_since(mark, "what she holds now", |m| match m {
            FromZone::Look { id, look } if *id == hand.id() => Some(look.held),
            _ => None,
        })
        .await;
    assert_eq!(held, town.prop("bow"));
    // Nothing to carry out: the hub holds her bow and nothing of the rack.
    assert_eq!(hana.worn().await, ["bow"]);
    assert_eq!(hana.carried("greatsword").await, 0);
    let at = hand.origin();
    assert!(!town.practice_ground(at), "{at}");
}

/// A practising body passes no trial (START.md 3.3). A Huntress stands in the practice
/// ground, in the range's lane at its fence, and shoots the sparring master in his ring
/// on the other side: he says that it does not count, comes round to her and teaches her all
/// the same; he yields, the verdict is `Practised`, the hub has no pass and paid nothing. Then
/// for real, with what she has earned: the pass, the Yard's pay, the second move.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_practising_body_passes_no_trial() {
    let Some(town) = stand_up().await else {
        return;
    };
    assert!(town.practice_ground(IN_THE_LANE));
    let post = town
        .world
        .creature_posts
        .iter()
        .find(|p| p.encounter == "yard#3")
        .expect("the third master's post");
    assert!(!town.practice_ground(post.origin));
    let hana = town.arrived("Hana", "huntress", IN_THE_LANE, WEST).await;
    let hand = town.join(&hana, "Hana", WEST).await;
    let master = hand.nearest_to(post.origin).await;
    hand.practising(PracticeAsk::Begin).await;

    let mark = hand.mark();
    let result = verdict(&hand, master, mark, "yard").await;
    let practice = Lesson::Strike { practice: true };
    let said = |m: &FromZone| matches!(m, FromZone::Teaches { lesson, .. } if *lesson == practice);
    assert!(
        hand.heard(mark, said),
        "he does not say that it does not count"
    );
    assert!(!result.passed && !result.first, "{result:?}");
    assert_eq!(result.failure, Some(TrialFailure::Practised));
    assert_eq!(result.reward, Default::default());
    // The sentence of before the facts says the same, from the table.
    let detail = hand
        .heard_since(mark, "the verdict's sentence", |m| match m {
            FromZone::Trial {
                key,
                passed,
                detail,
                ..
            } if key == "yard" => Some((*passed, detail.clone())),
            _ => None,
        })
        .await;
    assert_eq!(
        detail,
        (false, w(W::SaidPracticeProvesNothingText).to_string())
    );
    // On the books: her first blow, which counts wherever it lands, and no Yard; in the
    // purse what she came with and no pay. Nor any of brother Toma's questions, though her
    // arrows landed on the master: a practising body answers nothing (START.md 5).
    tokio::time::sleep(Duration::from_millis(500)).await;
    let left = hand.heard(mark, |m| matches!(m, FromZone::Practice(Ok(None))));
    let (stages, answers) = town.books(&hana).await;
    assert_eq!(stages, [ARRIVAL]);
    assert!(left || answers.is_empty(), "{answers:?}");
    assert!(town.yard_pays() > 0);
    assert_eq!(hana.coin().await, town.purse());
    // (Whether she practises still is his doing: he comes to her, and a blow of his may put her
    // over the ground's edge. `the_first_blow_counts_while_practising` holds that rule.)

    // For real: the practice over, the master up from his knee (five seconds), the same bow,
    // from the same place. (His blows had moved her, over the fence's end at times: she leaves,
    // and comes back to where she stood.) The mark went with the fight it was of.
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    assert_eq!(hand.kit().locked, locked::SECOND | locked::SPELL);
    hand.leave().await;
    tokio::time::sleep(LOCK + Duration::from_secs(5)).await;
    let back = (hana.character, "town", IN_THE_LANE.into(), WEST);
    assert!(town.db.place(back.0, back.1, back.2, back.3).await.unwrap());
    let hand = town.join(&hana, "Hana", WEST).await;
    let mark = hand.mark();
    let result = verdict(&hand, master, mark, "yard").await;
    assert!(result.passed && result.first, "{result:?}");
    assert_eq!(
        (result.failure, result.reward.coin),
        (None, town.yard_pays())
    );
    // Beside them, what her own deeds answered of brother Toma's questions (START.md 5): her
    // arrows landed on him; the blows she stepped out of, which did his round of turning,
    // answer no Guard.
    let (stages, answers) = town.books(&hana).await;
    assert_eq!(stages, [ARRIVAL, "yard"]);
    assert!(answers.iter().any(|a| a == "toma_attack"), "{answers:?}");
    assert!(!answers.iter().any(|a| a == "toma_guard"), "{answers:?}");
    assert_eq!(
        hana.coin().await,
        town.purse() + i64::from(town.yard_pays())
    );
    hand.until("the second move, earned", |s| {
        (s.kit.locked == locked::SPELL).then_some(())
    })
    .await;
}

/// A lesson is its pupil's alone (START.md 5; the review of 2026-12-24, S-13, was of a stranger
/// whose practice bow felled the third master for the one who stood before him, and then spoiled
/// it for him). One newcomer is taught; another practises in the range's lane and shoots the same
/// master with all the practice ground lends: her arrows do nothing to him, and the pupil passes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stranger_who_practises_neither_helps_nor_spoils_a_lesson() {
    let Some(town) = stand_up().await else {
        return;
    };
    let post = town
        .world
        .creature_posts
        .iter()
        .find(|p| p.encounter == "yard#3")
        .expect("the third master's post");
    // The pupil, west of the master, and his first blow.
    let before_him = post.origin - Vec3::X * 60.0;
    let bran = town.arrived("Bran", "soldier", before_him, 0.0).await;
    let swordsman = town.join(&bran, "Bran", 0.0).await;
    let mark = swordsman.mark();
    let (master, _) = swordsman.strike().await;
    let hana = town.arrived("Hana", "huntress", IN_THE_LANE, WEST).await;
    let archer = town.join(&hana, "Hana", WEST).await;
    assert_eq!(archer.nearest_to(post.origin).await, master);
    archer.practising(PracticeAsk::Begin).await;
    let shot = archer.mark();
    archer.face(master);
    archer
        .attack_until(shot, "his word for a stranger", |m| match m {
            FromZone::Teaches { by, lesson } if *by == master => {
                assert_eq!(*lesson, Lesson::Busy);
                Some(())
            }
            _ => None,
        })
        .await;
    let hers = |m: &FromZone| {
        matches!(m, FromZone::Hit { attacker, target, .. }
            if *attacker == archer.id() && *target == master)
    };
    assert!(!archer.heard(shot, hers), "a stranger's arrow landed");

    let result = verdict(&swordsman, master, mark, "yard").await;
    assert!(result.passed && result.first, "{result:?}");
    assert_eq!(result.own_part, 1000);
    tokio::time::sleep(Duration::from_millis(500)).await;
    // The pupil's own deeds answered brother Toma's Attack (START.md 5); the stranger, who
    // practised, answered nothing, though she shot the same master beside him.
    let (stages, answers) = town.books(&bran).await;
    assert_eq!(stages, [ARRIVAL, "yard"]);
    assert!(answers.iter().any(|a| a == "toma_attack"), "{answers:?}");
    assert!(!answers.iter().any(|a| a == "toma_guard"), "{answers:?}");
    assert_eq!(town.passed(&hana).await, [ARRIVAL]);
    assert_eq!(hana.coin().await, town.purse());
}

/// `arrival` is exempt (START.md 5): the first blow counts wherever and however it lands,
/// also a practising body's with a weapon of the rack on a dummy of the practice ground.
/// And a blow at what only stands locks nothing there: the next ask is taken at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_first_blow_counts_while_practising() {
    let Some(town) = stand_up().await else {
        return;
    };
    let hana = town.newcomer("Hana", "huntress", AT_THE_RACK, NORTH).await;
    let hand = town.join(&hana, "Hana", NORTH).await;
    assert_eq!(town.passed(&hana).await, [""; 0]);
    hand.practising(take("greatsword", "")).await;
    // To the nearest of the first dummies, a greatsword's reach before it.
    let dummy = Vec3::new(-96.0, -1312.0, 40.0);
    hand.go(dummy + Vec3::new(40.0, -50.0, 0.0)).await;
    let at = hand.origin();
    hand.shared.lock().unwrap().yaw = (dummy.y - at.y).atan2(dummy.x - at.x).to_degrees();
    let mark = hand.mark();
    let (struck, amount) = hand.strike().await;
    assert!(amount > 0);
    // The hub has the first blow, and the journey moves.
    let journey = hand
        .heard_since(mark, "the journey, moved", |m| match m {
            FromZone::Journey(j) => Some(j.clone()),
            _ => None,
        })
        .await;
    assert_eq!(journey.passed, [ARRIVAL]);
    assert_eq!(town.passed(&hana).await, [ARRIVAL]);
    // The practice stands through the reading the pass brought: the greatsword, every cell.
    let kit = hand.kit();
    assert_eq!((kit.primary, kit.locked), (hand.ability("greatsword"), 0));

    // With the blow still warm: the form is taken, and a weapon skill lands on the dummy.
    let state = hand.practising(PracticeAsk::Form(true)).await;
    assert!(state.form.is_some());
    let mark = hand.mark();
    // (The body skill is the first of the skills, the weapon skill the second.)
    hand.shared.lock().unwrap().ability = 2;
    let again = hand
        .heard_since(mark, "the weapon skill landing", |m| match m {
            FromZone::Hit {
                attacker, target, ..
            } if *attacker == hand.id() => Some(*target),
            _ => None,
        })
        .await;
    hand.shared.lock().unwrap().ability = 0;
    // (It swings all round: the dummy struck before, or its neighbour first.)
    assert_ne!(again, hand.id());
    assert!(struck != hand.id());
    // And a change of build between two blows, as the Yard promises: a spread tried.
    let mut spread = hana.choice.clone();
    spread.attributes.agi -= 2;
    spread.attributes.str_ += 2;
    assert_eq!(hand.respec(&spread).await, Ok(()));
    let kit = hand.kit();
    assert_eq!((kit.primary, kit.locked), (hand.ability("greatsword"), 0));
    // No trial was judged: a dummy proves nothing either way.
    assert!(!hand.heard(0, |m| matches!(m, FromZone::TrialResult(_))));
}

/// Shot is free in the practice ground, the rack's gun's and the body's own: a reload
/// takes nothing from the hub's stack, the reserve reads the stack's cap, and at the end
/// the own gun holds what it held and the hub what it had.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn reloads_in_the_box_take_no_shot_from_the_stack() {
    let Some(town) = stand_up().await else {
        return;
    };
    // (Looking south, at the Yard's wall: nobody stands that way.)
    let bran = town.newcomer("Bran", "soldier", AT_THE_RACK, 270.0).await;
    let hand = town.join(&bran, "Bran", 270.0).await;
    let gunner = BodyChoice {
        mode: Mode::Fps,
        ..bran.choice.clone()
    };
    // The first-person style brings the starter's musket and thirty balls. One shot and
    // one load are paid for, as anywhere: 29 at the hub.
    assert_eq!(hand.respec(&gunner).await, Ok(()));
    hand.until("the musket, loaded", |s| {
        (s.guns[0] == (1, 30)).then_some(())
    })
    .await;
    hand.fire("shot 1").await;
    hand.within(Duration::from_secs(15), "a load paid for", |s| {
        (s.guns[0] == (1, 29)).then_some(())
    })
    .await;
    // The next shot, and the knife in hand before the musket loads itself: empty.
    hand.fire("shot 2").await;
    hand.shared.lock().unwrap().held = 2;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(hand.guns()[0], (0, 29));
    assert_eq!(bran.carried("ball").await, 29);

    // Practice: loaded, and the stack's cap behind it whatever is carried.
    hand.practising(PracticeAsk::Begin).await;
    hand.shared.lock().unwrap().held = 0;
    hand.within(Duration::from_secs(15), "a full reserve", |s| {
        (s.guns[0] == (1, 30)).then_some(())
    })
    .await;
    // Three shots, each loaded again from nothing.
    for shot in 0..3 {
        hand.fire("shot 3").await;
        hand.within(Duration::from_secs(15), "the free load", |s| {
            (s.guns[0] == (1, 30)).then_some(())
        })
        .await;
        assert_eq!(bran.carried("ball").await, 29, "after shot {shot}");
    }
    // The rack's own musket: the same.
    let state = hand.practising(take("musket", "")).await;
    assert_eq!(state.weapon, "musket");
    assert!(
        state.rack.iter().any(|t| t == "bow") && !state.rack.iter().any(|t| t == "greatsword"),
        "the first-person hands hold what shoots: {:?}",
        state.rack
    );
    assert!(
        !state.rack.iter().any(|t| t == "shield"),
        "{:?}",
        state.rack
    );
    hand.within(Duration::from_secs(15), "the rack's musket, loaded", |s| {
        (s.guns[0] == (1, 30)).then_some(())
    })
    .await;
    hand.fire("shot 4").await;
    hand.shared.lock().unwrap().held = 2;
    // A sword is not for these hands, in words.
    assert_eq!(
        hand.practise(take("greatsword", "")).await,
        Err(w(W::SaidPracticeNeedsShotText).to_string())
    );

    // The end: his own musket as empty as the practice found it, 29 behind it, and 29
    // at the hub, where no ball was taken or given.
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    hand.until("the own musket as it was", |s| {
        (s.guns[0] == (0, 29)).then_some(())
    })
    .await;
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(hand.guns()[0], (0, 29));
    assert_eq!(bran.carried("ball").await, 29);
    assert_eq!(bran.carried("musket").await, 1);
    let economy = Economy::new(town.db.pool().clone());
    assert_eq!(economy.audit().await, Ok(0));
}

/// What a practising body holds is what everybody sees it hold (`Look`): the rack's
/// weapon when it is taken, the own again when the practice ends.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn everyone_sees_the_practice_weapon() {
    let Some(town) = stand_up().await else {
        return;
    };
    let hana = town.newcomer("Hana", "huntress", AT_THE_RACK, NORTH).await;
    let mira = town.newcomer("Mira", "elder", INSIDE, 0.0).await;
    let hand = town.join(&hana, "Hana", NORTH).await;
    let other = town.join(&mira, "Mira", 0.0).await;
    let who = hand.id();
    other
        .until("the Huntress", |s| {
            s.heard.iter().find_map(|m| match m {
                FromZone::PlayerInfo { id, .. } if *id == who => Some(()),
                FromZone::Roster(list) => list.iter().any(|p| p.id == who).then_some(()),
                _ => None,
            })
        })
        .await;
    assert_eq!(other.look_of(who).map(|l| l.held), Some(town.prop("bow")));

    let mark = other.mark();
    hand.practising(take("sword", "shield")).await;
    let look = other
        .heard_since(mark, "the sword and the shield", |m| match m {
            FromZone::Look { id, look } if *id == who => Some(*look),
            _ => None,
        })
        .await;
    assert_eq!(
        (look.held, look.off),
        (town.prop("sword"), town.prop("shield"))
    );
    // Somebody who arrives later sees the same.
    let zora = town
        .newcomer("Zora", "soldier", INSIDE + Vec3::X * 80.0, 0.0)
        .await;
    let late = town.join(&zora, "Zora", 0.0).await;
    let seen = late
        .until("the Huntress as she is", |s| {
            s.heard.iter().find_map(|m| match m {
                FromZone::PlayerInfo { id, look, .. } if *id == who => Some(*look),
                FromZone::Roster(list) => list.iter().find(|p| p.id == who).map(|p| p.look),
                _ => None,
            })
        })
        .await;
    assert_eq!(
        (seen.held, seen.off),
        (town.prop("sword"), town.prop("shield"))
    );

    let mark = other.mark();
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    let look = other
        .heard_since(mark, "her bow again", |m| match m {
            FromZone::Look { id, look } if *id == who => Some(*look),
            _ => None,
        })
        .await;
    assert_eq!((look.held, look.off), (town.prop("bow"), Look::NONE));
    // The onlooker was told nothing of her practice itself: the state is her own.
    assert!(!other.heard(0, |m| matches!(m, FromZone::Practice(_))));
    late.leave().await;
}

/// A hand that holds a weapon of the rack takes nothing else: a wear is refused in
/// words, and nothing changes at the hub. With the rack's weapon put back, what is worn
/// changes as anywhere, and the practice goes on in the new own weapon.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_wear_is_refused_while_practising() {
    let Some(town) = stand_up().await else {
        return;
    };
    let hana = town.newcomer("Hana", "huntress", AT_THE_RACK, NORTH).await;
    let parts = ["core/iron", "frame/oak"].map(String::from);
    let economy = Economy::new(town.db.pool().clone());
    let sword = economy
        .grant_item(hana.character, "sword", &parts, None)
        .await
        .unwrap();
    let hand = town.join(&hana, "Hana", NORTH).await;
    hand.practising(take("greatsword", "")).await;
    assert_eq!(
        hand.wear(sword).await,
        Err(w(W::SaidPracticeWearText).to_string())
    );
    assert_eq!(hana.worn().await, ["bow"]);
    assert_eq!(hand.kit().primary, hand.ability("greatsword"));

    // Put back: worn, and the kit is the sword's with every cell open.
    hand.practising(take("", "")).await;
    assert_eq!(hand.wear(sword).await, Ok(()));
    assert_eq!(hana.worn().await, ["sword"]);
    hand.until("the own sword in the open kit", |s| {
        (s.kit.primary == hand.ability("sword") && s.kit.locked == 0).then_some(())
    })
    .await;
    // And a weapon of the rack over it: the made sword's edge is not the rack's.
    hand.practising(take("greataxe", "")).await;
    assert_eq!(hand.kit().primary, hand.ability("greataxe"));
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    assert_eq!(hand.kit().primary, hand.ability("sword"));
    assert_eq!(hana.worn().await, ["sword"]);
}

/// Practice is for a practice ground and for a body that nothing fights: outside, the
/// zone says where to go; with the sparring partner's blows landing, what to do first.
/// The end is never refused. When the fight is over the practice begins again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn practice_is_refused_outside_a_box_and_in_a_fight() {
    let Some(town) = stand_up().await else {
        return;
    };
    // Outside.
    let mira = town.newcomer("Mira", "soldier", OUTSIDE, 0.0).await;
    let outside = town.join(&mira, "Mira", 0.0).await;
    assert_eq!(
        outside.practise(PracticeAsk::Begin).await,
        Err(w(W::SaidPracticeOutsideText).to_string())
    );
    outside.leave().await;

    // Before the sparring partner, who stands in the practice ground and fights back.
    let partner = town
        .world
        .creature_posts
        .iter()
        .find(|p| p.encounter == "spar")
        .expect("the town posts a sparring partner");
    assert!(town.practice_ground(partner.origin));
    let at = partner.origin + Vec3::X * 60.0;
    let round = Vec3::new(-300.0, -1460.0, 40.0);
    let away = Vec3::new(250.0, -1460.0, 40.0);
    let bran = town.arrived("Bran", "soldier", away, 180.0).await;
    let hand = town.join(&bran, "Bran", 180.0).await;
    let whole = hand.health();
    assert_eq!(bran.carried("kit").await, 3, "the starter's kits");
    hand.practising(PracticeAsk::Begin).await;
    hand.go(round).await;
    let him = hand.nearest_to(partner.origin).await;
    // The fight is begun by Bran's blow (he strikes nobody first), and then he strikes back.
    let (mark, me) = (hand.mark(), hand.id());
    let his =
        |m: &FromZone| matches!(m, FromZone::Hit { target, .. } if *target == me).then_some(());
    let near = |s: &Shared| {
        let him = s.others.iter().find(|(id, _)| *id == him)?;
        (him.1.distance(s.origin) < 70.0).then_some(())
    };
    hand.shared.lock().unwrap().forward = 1.0;
    hand.face(him);
    hand.until("him within arm's length", near).await;
    hand.shared.lock().unwrap().forward = 0.0;
    assert_eq!(hand.strike().await.0, him);
    hand.stay_by(him, mark, "his first blow", his).await;
    let fight = Err::<Option<PracticeState>, String>(w(W::SaidPracticeFightText).to_string());
    assert_eq!(hand.practise(PracticeAsk::Form(true)).await, fight);
    assert_eq!(hand.practise(take("", "")).await, fight);
    assert_eq!(hand.practise(PracticeAsk::Begin).await, fight);
    assert_eq!(hand.kit().locked, 0, "the practice it had stands");
    // A kit used while practising heals and costs nothing: the hub holds its three.
    hand.use_a_kit(whole).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(bran.carried("kit").await, 3);
    // The end is taken, and with it the open kit; a new beginning waits for the fight.
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    assert_ne!(hand.kit().locked, 0);
    assert_eq!(hand.practise(PracticeAsk::Begin).await, fight);
    // And a kit used now is spent, as anywhere.
    hand.use_a_kit(whole).await;
    let started = Instant::now();
    while bran.carried("kit").await != 2 {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the hub still holds three kits"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // Away from him, south of the dummies and east along the practice ground. He comes after,
    // and lets go of one who does nothing for twenty seconds: the practice begins again.
    hand.go(round).await;
    hand.go(away).await;
    assert!(town.practice_ground(hand.origin()));
    assert!(hand.origin().distance(at) > 650.0);
    let started = Instant::now();
    loop {
        match hand.practise(PracticeAsk::Begin).await {
            Ok(Some(_)) => break,
            Err(why) if why == w(W::SaidPracticeFightText) => {
                assert!(
                    started.elapsed() < Duration::from_secs(45),
                    "still in the fight after forty-five seconds"
                );
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(hand.kit().locked, 0);
}

/// A change of control style while practising (MATRIX.md 25.2 meets START.md 3.3): the
/// hub changes the hands with the style and remembers the others; a weapon of the rack
/// that the new hands do not hold goes back by itself, one kit is told, and the state
/// after it with what the rack lends the new hands. The hub's memory is untouched by
/// what the rack lent: back in the old style the own weapon is in the hand again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_of_style_in_practice_keeps_what_fits_and_the_hub_s_memory() {
    let Some(town) = stand_up().await else {
        return;
    };
    let bran = town.newcomer("Bran", "soldier", AT_THE_RACK, 270.0).await;
    let hand = town.join(&bran, "Bran", 270.0).await;
    assert_eq!(bran.worn().await, ["shield", "sword"]);
    let own = hand.kit();
    hand.practising(take("greataxe", "")).await;
    let kit = hand.kit();
    assert_eq!(kit.primary, hand.ability("greataxe"));
    assert_eq!(
        kit.guard, None,
        "both hands on the greataxe: no shield's wall"
    );

    // First Person. The greataxe goes back; the musket the hub put on is in the hand.
    let gunner = BodyChoice {
        mode: Mode::Fps,
        ..bran.choice.clone()
    };
    let mark = hand.mark();
    assert_eq!(hand.respec(&gunner).await, Ok(()));
    let state = hand
        .heard_since(mark, "the practice after the change", |m| match m {
            FromZone::Practice(Ok(Some(state))) => Some(state.clone()),
            _ => None,
        })
        .await;
    assert_eq!((state.weapon.as_str(), state.off.as_str()), ("", ""));
    assert!(
        state.rack.iter().any(|t| t == "musket") && !state.rack.iter().any(|t| t == "greataxe"),
        "{:?}",
        state.rack
    );
    let kit = hand.kit();
    assert_eq!((kit.primary, kit.locked), (hand.ability("musket"), 0));
    // The build first, then the kit of the hands it ends with, once.
    let order: String = {
        let s = hand.shared.lock().unwrap();
        s.heard[mark..]
            .iter()
            .filter_map(|m| match m {
                FromZone::BuildApplied(_) => Some('B'),
                FromZone::Worn(_) => Some('W'),
                FromZone::Practice(_) => Some('P'),
                _ => None,
            })
            .collect()
    };
    assert!(
        order.starts_with("BW") && order.matches('W').count() == 1 && order.ends_with('P'),
        "{order}"
    );
    assert_eq!(bran.worn().await, ["musket", "shield"]);
    hand.until("the shot behind the musket", |s| {
        (s.guns[0] == (1, 30)).then_some(())
    })
    .await;

    // The rack's crossbow in those hands, and back to the action style with it: a
    // crossbow is held there too, so it stays; the hub puts the sword back under it.
    let state = hand.practising(take("crossbow", "")).await;
    assert_eq!(state.weapon, "crossbow");
    assert_eq!(hand.kit().primary, hand.ability("crossbow"));
    let mark = hand.mark();
    assert_eq!(hand.respec(&bran.choice).await, Ok(()));
    let state = hand
        .heard_since(mark, "the practice after the change back", |m| match m {
            FromZone::Practice(Ok(Some(state))) => Some(state.clone()),
            _ => None,
        })
        .await;
    assert_eq!(state.weapon, "crossbow");
    assert!(
        state.rack.iter().any(|t| t == "greataxe"),
        "{:?}",
        state.rack
    );
    assert_eq!(hand.kit().primary, hand.ability("crossbow"));
    assert_eq!(bran.worn().await, ["shield", "sword"], "the hub's memory");

    // The end: his sword and his shield, and the ladder's locks.
    assert_eq!(hand.practise(PracticeAsk::End).await, Ok(None));
    assert_eq!(hand.kit(), own);
    assert_eq!(bran.carried("musket").await, 1);
    assert_eq!(bran.carried("ball").await, 30);
    let economy = Economy::new(town.db.pool().clone());
    assert_eq!(economy.audit().await, Ok(0));
}

/// A bound character practises weapons and forms; its build no longer changes, here as
/// anywhere (START.md 3.1, 3.3).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_bound_character_practises_weapons_and_forms_only() {
    let Some(town) = stand_up().await else {
        return;
    };
    let hana = town.newcomer("Hana", "huntress", AT_THE_RACK, NORTH).await;
    town.db
        .trial_pass(hana.character, "rite", &"town".to_string(), 1)
        .await
        .unwrap();
    let hand = town.join(&hana, "Hana", NORTH).await;
    let state = hand.practising(take("greatsword", "")).await;
    assert_eq!(state.weapon, "greatsword");
    assert!(
        hand.practising(PracticeAsk::Form(true))
            .await
            .form
            .is_some()
    );
    let mut spread = hana.choice.clone();
    spread.attributes.agi -= 2;
    spread.attributes.str_ += 2;
    assert_eq!(
        hand.respec(&spread).await,
        Err(w(W::SaidBuildBoundText).to_string())
    );
    assert_eq!(hand.kit().primary, hand.ability("greatsword"));
}

// ---------- brother Toma's questions (START.md 5, "Toma's questions, the contract"; TB-220) ----------

/// The first of the Yard's dummies, and where a newcomer stands a sword's reach before it.
const DUMMY: Vec3 = Vec3::new(-96.0, -1312.0, 40.0);
const BY_THE_DUMMY: Vec3 = Vec3::new(-56.0, -1362.0, 40.0);

impl Town {
    /// The answers to brother Toma's questions on a character's books, asked until `want`
    /// are all there; ten seconds at most (the zone reports, the hub writes).
    async fn answered(&self, who: &Someone, want: &[&str]) -> Vec<String> {
        let started = Instant::now();
        loop {
            let answers = self.books(who).await.1;
            if want.iter().all(|w| answers.iter().any(|a| a == w)) {
                return answers;
            }
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "no {want:?} on the books in ten seconds: {answers:?}"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Up to the stage before the rite, on the hub's books in their order, as the zones would
    /// have reported them.
    async fn passed_to_the_warden(&self, who: &Someone) {
        let economy = Economy::new(self.db.pool().clone()).with_ladder(&self.content);
        for trial in ["yard", "gate", "hall", "antechamber", "warden"] {
            let pass = economy.pass_trial(who.character, trial, "town", 20, |_| None);
            assert!(pass.await.expect("written").first, "{trial}");
        }
    }
}

impl Hand {
    /// Face the dummy.
    fn face_the_dummy(&self) {
        let mut s = self.shared.lock().unwrap();
        s.yaw = (DUMMY.y - s.origin.y)
            .atan2(DUMMY.x - s.origin.x)
            .to_degrees();
    }

    /// Press `press` (buttons) and the active `ability` (1-based; 0 none), a press and a
    /// pause, until a blow of this body lands on another; half a minute at most.
    async fn lands_with(&self, press: u16, ability: u8) -> u32 {
        let (mark, me, started) = (self.mark(), self.id(), Instant::now());
        loop {
            for on in [true, false] {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.buttons = if on { press } else { 0 };
                    s.ability = if on { ability } else { 0 };
                }
                tokio::time::sleep(Duration::from_millis(if on { 120 } else { 380 })).await;
            }
            let landed = |m: &FromZone| match m {
                FromZone::Hit {
                    attacker, target, ..
                } if *attacker == me && *target != me => Some(*target),
                _ => None,
            };
            if let Some(on) = self.shared.lock().unwrap().heard[mark..]
                .iter()
                .find_map(landed)
            {
                return on;
            }
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "no blow landed in half a minute"
            );
        }
    }

    /// The journeys the zone told, in order, from `mark` on.
    fn journeys(&self, mark: usize) -> Vec<control::Journey> {
        self.shared.lock().unwrap().heard[mark..]
            .iter()
            .filter_map(|m| match m {
                FromZone::Journey(j) => Some(j.clone()),
                _ => None,
            })
            .collect()
    }
}

/// `hand` fights the sparring master `at` as he asks (START.md 5): it holds its guard up through
/// a shown blow of his when he asks for a turn (a shield holds the blow, where `verdict` steps
/// out of it), strikes him, and uses its body's skill when he asks for that (his third round: he
/// yields at the skill's start, which is where the Body skill is answered). Until `town` has
/// `want` on `who`'s books or a verdict on the Yard is told; two minutes at most.
async fn fight_him(town: &Town, who: &Someone, hand: &Hand, at: u32, want: &[&str]) {
    let (mark, started) = (hand.mark(), Instant::now());
    loop {
        hand.face(at);
        let asks = {
            let s = hand.shared.lock().unwrap();
            // (What he says of a guard, early, late, while striking or aside, leaves the round
            // as it was, as the bot reads it: a guard late in the turn round is held again.)
            let remark = |l: &Lesson| {
                matches!(
                    l,
                    Lesson::Early | Lesson::Late | Lesson::Striking | Lesson::Aside
                )
            };
            let said = s.heard[mark..].iter().rev().find_map(|m| match m {
                FromZone::Teaches { by, lesson } if *by == at && !remark(lesson) => Some(*lesson),
                _ => None,
            });
            let swings = |(id, pose): &(u32, u8)| *id == at && *pose == anim::WINDUP;
            (said, s.poses.iter().any(swings))
        };
        let (press, ability, ms) = match asks {
            // Held up for the whole of his swing, and a little after.
            (Some(Lesson::Turn), true) => (buttons::GUARD, 0, 700),
            (Some(Lesson::Turn), false) => (buttons::GUARD, 0, 100),
            (Some(Lesson::Skill { .. }), _) => (0, 1, 100),
            _ => (buttons::PRIMARY, 0, 100),
        };
        for on in [true, false] {
            {
                let mut s = hand.shared.lock().unwrap();
                // (The guard is held: it is let go only between his swings.)
                let held = press == buttons::GUARD && asks.1;
                s.buttons = if on || held { press } else { 0 };
                s.ability = if on { ability } else { 0 };
            }
            tokio::time::sleep(Duration::from_millis(if on { ms } else { 100 })).await;
        }
        let answers = town.books(who).await.1;
        let yard = |m: &FromZone| matches!(m, FromZone::TrialResult(r) if r.key == "yard");
        if want.iter().all(|w| answers.iter().any(|a| a == w)) || hand.heard(mark, yard) {
            hand.shared.lock().unwrap().buttons = 0;
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "two minutes against the master; on the books {answers:?}"
        );
    }
}

/// The Attack struck on a training dummy answers nothing. Against a Sparring Master the
/// Attack that lands, the Guard that holds one of his blows and the body's own skill begun in
/// his third round answer the first three questions (a soldier: a sword, a shield, the overhead
/// blow, which lands on nobody: he yields at its start), each on the hub's books once, and the
/// client is told each by its journey, once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_first_three_questions_are_answered_against_a_master_and_not_on_a_dummy() {
    let Some(town) = stand_up().await else {
        return;
    };
    let ana = town.arrived("Ana", "soldier", BY_THE_DUMMY, NORTH).await;
    let hand = town.join(&ana, "Ana", NORTH).await;
    hand.face_the_dummy();
    let struck = hand.lands_with(buttons::PRIMARY, 0).await;
    assert_ne!(struck, hand.id());
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(town.books(&ana).await.1, [""; 0], "a dummy is no master");
    hand.leave().await;

    let post = town
        .world
        .creature_posts
        .iter()
        .find(|p| p.encounter == "yard#3")
        .expect("the third master's post");
    let before_him = post.origin - Vec3::X * 60.0;
    let bran = town.arrived("Bran", "soldier", before_him, 0.0).await;
    let hand = town.join(&bran, "Bran", 0.0).await;
    let master = hand.nearest_to(post.origin).await;
    let mark = hand.mark();
    let three = ["toma_attack", "toma_guard", "toma_body"];
    fight_him(&town, &bran, &hand, master, &three).await;
    let answers = town.answered(&bran, &three).await;
    assert!(answers.len() == 3, "{answers:?}");
    // Told, each once: the journey that first carries it, and no other that adds it again.
    let journeys = hand.journeys(mark);
    for key in three {
        let first = journeys.iter().position(|j| j.has(key));
        let first = first.unwrap_or_else(|| panic!("{key} was never told: {journeys:?}"));
        assert!(journeys[first..].iter().all(|j| j.has(key)));
        let carried = journeys[first].passed.iter().filter(|p| *p == key).count();
        assert_eq!(carried, 1, "{key} twice in one journey");
    }
}

/// The Second move is asked once the Yard has passed, and a training dummy answers it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_second_move_answers_after_the_yard_on_a_dummy() {
    let Some(town) = stand_up().await else {
        return;
    };
    let ana = town.arrived("Ana", "soldier", BY_THE_DUMMY, NORTH).await;
    let economy = Economy::new(town.db.pool().clone()).with_ladder(&town.content);
    let yard = economy.pass_trial(ana.character, "yard", "town", 20, |_| None);
    assert!(yard.await.expect("written").first);
    let hand = town.join(&ana, "Ana", NORTH).await;
    hand.until("the second move, earned", |s| {
        (s.kit.locked == locked::SPELL).then_some(())
    })
    .await;
    hand.face_the_dummy();
    hand.lands_with(buttons::SECONDARY, 0).await;
    let answers = town.answered(&ana, &["toma_second"]).await;
    assert_eq!(answers, ["toma_second"]);
}

/// A Body skill that opens the lesson (a soldier's Mighty Strike lands on the master and begins
/// it) answers at the lesson's first step: its script still runs while he has the soldier as
/// his pupil, which he takes for his third round too (START.md 5, as amended in 086880ba0; the
/// tester's case of TB-220's third read).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_skill_that_opens_the_lesson_answers_as_it_begins() {
    let Some(town) = stand_up().await else {
        return;
    };
    let post = town
        .world
        .creature_posts
        .iter()
        .find(|p| p.encounter == "yard#3")
        .expect("the third master's post");
    let before_him = post.origin - Vec3::X * 60.0;
    let bran = town.arrived("Bran", "soldier", before_him, 0.0).await;
    let hand = town.join(&bran, "Bran", 0.0).await;
    let master = hand.nearest_to(post.origin).await;
    hand.face(master);
    let mark = hand.mark();
    assert_eq!(
        hand.lands_with(0, 1).await,
        master,
        "the skill landed on him"
    );
    let answers = town.answered(&bran, &["toma_body"]).await;
    assert!(answers.iter().any(|a| a == "toma_body"), "{answers:?}");
    let began = |m: &FromZone| matches!(m, FromZone::Teaches { by, .. } if *by == master);
    assert!(hand.heard(mark, began), "the blow began his lesson");
}

/// A Second move that deals no damage of its own (the elder's mend, from her focus) answers
/// once it has been carried through, whoever it reached: cast once into the empty air after
/// the Yard, it answers, and nothing else of hers is answered by it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_move_that_harms_nobody_answers_once_carried_through() {
    let Some(town) = stand_up().await else {
        return;
    };
    let ines = town.arrived("Ines", "elder", BY_THE_DUMMY, NORTH).await;
    let economy = Economy::new(town.db.pool().clone()).with_ladder(&town.content);
    let yard = economy.pass_trial(ines.character, "yard", "town", 20, |_| None);
    assert!(yard.await.expect("written").first);
    let hand = town.join(&ines, "Ines", NORTH).await;
    hand.until("the second move, earned", |s| {
        (s.kit.locked == locked::SPELL).then_some(())
    })
    .await;
    // Away from the dummy, into nothing: one press, and the time its one step takes.
    hand.shared.lock().unwrap().yaw = NORTH + 180.0;
    for on in [true, false] {
        hand.shared.lock().unwrap().buttons = if on { buttons::SECONDARY } else { 0 };
        tokio::time::sleep(Duration::from_millis(if on { 120 } else { 600 })).await;
    }
    let answers = town.answered(&ines, &["toma_second"]).await;
    assert_eq!(answers, ["toma_second"]);
}

/// A body skill that deals no damage (the sorceress's haste) answers at its start while a
/// Sparring Master has her as his pupil: her staff's bolt on him begins the lesson (and answers
/// the Attack), then the haste.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_skill_that_harms_nobody_answers_at_its_start_as_the_master_s_pupil() {
    let Some(town) = stand_up().await else {
        return;
    };
    let post = town
        .world
        .creature_posts
        .iter()
        .find(|p| p.encounter == "yard#3")
        .expect("the third master's post");
    let before_him = post.origin - Vec3::X * 120.0;
    let mira = town.arrived("Mira", "sorceress", before_him, 0.0).await;
    let hand = town.join(&mira, "Mira", 0.0).await;
    let master = hand.nearest_to(post.origin).await;
    hand.face(master);
    assert_eq!(hand.lands_with(buttons::PRIMARY, 0).await, master);
    town.answered(&mira, &["toma_attack"]).await;
    // The haste, once: a press.
    for on in [true, false] {
        hand.shared.lock().unwrap().ability = u8::from(on);
        tokio::time::sleep(Duration::from_millis(if on { 120 } else { 400 })).await;
    }
    let answers = town.answered(&mira, &["toma_body"]).await;
    assert!(answers.iter().any(|a| a == "toma_body"), "{answers:?}");
}

/// The Signature is asked once the Rite is done: a Soldier bound at the town's altar, the
/// sword's form woken, strikes a training dummy with it, and that answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_signature_answers_after_the_rite() {
    let Some(town) = stand_up().await else {
        return;
    };
    let altar = *town.world.altars.first().expect("the town has an altar");
    let near = (0..8)
        .map(|i| {
            let (sin, cos) = (i as f32 * 45.0).to_radians().sin_cos();
            altar + Vec3::new(cos * 72.0, sin * 72.0, 40.0)
        })
        .find(|at| town.map.point_contents(Hull::Player, *at) == Contents::Empty)
        .expect("room to stand by the altar");
    let bran = town.arrived("Bran", "soldier", near, NORTH).await;
    town.passed_to_the_warden(&bran).await;
    let hand = town.join(&bran, "Bran", NORTH).await;
    let card = loop {
        tokio::time::sleep(Duration::from_millis(400)).await;
        let mark = hand.mark();
        hand.say(FromClient::Altar).await;
        let answer = hand
            .heard_since(mark, "the altar's card", |m| match m {
                FromZone::Rite(r) => Some(r.clone()),
                _ => None,
            })
            .await;
        if let Ok(card) = answer {
            break card;
        }
    };
    assert!(card.ready, "{card:?}");
    let sword = card.forms.first().expect("the sword's form");
    tokio::time::sleep(Duration::from_millis(400)).await;
    let mark = hand.mark();
    hand.say(FromClient::Bind {
        item: Some(sword.item),
    })
    .await;
    let scene = hand
        .heard_since(mark, "the rite's scene", |m| match m {
            FromZone::Scene(start) => Some(start.id),
            _ => None,
        })
        .await;
    hand.say(FromClient::SceneLeave { id: scene }).await;
    hand.heard_since(mark, "bound", |m| {
        matches!(m, FromZone::Bound { .. }).then_some(())
    })
    .await;
    hand.until("the signature in the kit", |s| s.kit.signature)
        .await;
    hand.leave().await;
    // To a dummy, and the Signature on it (the body skill is the first of the skills, the
    // weapon's the second, the Signature the third).
    tokio::time::sleep(LOCK + Duration::from_secs(1)).await;
    assert!(
        town.db
            .place(bran.character, "town", BY_THE_DUMMY.into(), NORTH)
            .await
            .unwrap()
    );
    let hand = town.join(&bran, "Bran", NORTH).await;
    hand.until("the signature in the kit", |s| s.kit.signature)
        .await;
    hand.face_the_dummy();
    hand.lands_with(0, 3).await;
    let answers = town.answered(&bran, &["toma_signature"]).await;
    assert!(answers.iter().any(|a| a == "toma_signature"), "{answers:?}");
}
