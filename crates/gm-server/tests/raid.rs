//! One life of a dungeon (START.md 5, "Doors"; `zone/raid.rs`), over the real protocol: it is
//! new when it is empty, a lost raider's place is kept, and three minutes after its last fight
//! everybody is taken home.
//!
//! In simulated time (`in_simulated_time`) with the shipped row of `raid.toml`, without a hub:
//! the minutes are the real ones and pass in seconds. With a hub, a dungeon and a town
//! (`with_a_hub`) in seconds of a row of the tests' own; those need `GM_TEST_DATABASE_URL` (a
//! Postgres the test may wipe) and are skipped without it.
//!
//! The dungeon is the test room by another name, so that nothing here hangs on the map: one
//! way in, a Warden before it who falls at a blow and hurts nobody, and his chest beside it.

mod common;

#[path = "../../gm-hub/tests/bots/mod.rs"]
mod bots;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use glam::{Vec2, Vec3};
use gm_bsp::{Bsp, CreaturePost, FixturePost};
use gm_core::build::{ContentPack, Sheet};
use gm_core::fixture::{RaidDef, chest};
use gm_core::movement::yaw_vectors;
use gm_core::sim::{Input, buttons};
use gm_core::tick::TickRate;
use gm_core::vocab::Status;
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{self, BodyKind, FromClient, FromZone, PlayerEntry};
use gm_net::transport::SERVER_NAME;
use gm_server::ZoneWorld;
use gm_words::raid as said;
use tokio::time::Instant;

/// What a client was told, and when (from its welcome).
#[derive(Default)]
struct Seen {
    heard: Vec<(Duration, FromZone)>,
    alive: bool,
    health: i32,
    at: Vec3,
    statuses: Vec<Status>,
    synced: bool,
    /// Why it is not here any more: the connection's end.
    gone: bool,
    say: Vec<FromClient>,
    /// What he does: where he looks.
    yaw: f32,
    /// He goes for the nearest enemy and strikes; and how far off that one is.
    hunts: bool,
    foe: Option<Vec2>,
    /// The active it strikes with as it hunts (1-based; 0: its Attack).
    skill: u8,
}

/// A client the test drives: it stands where it was put and does what it is told to.
struct Hand {
    name: String,
    seen: Arc<Mutex<Seen>>,
    task: tokio::task::JoinHandle<()>,
    conn: quinn::Connection,
    came: Instant,
}

impl Hand {
    /// `Err`: the zone's reason for not letting him in.
    async fn join(
        endpoint: quinn::Endpoint,
        addr: std::net::SocketAddr,
        name: &str,
        token: Vec<u8>,
        world: Arc<Bsp>,
        yaw: f32,
    ) -> Result<Hand, String> {
        let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await;
        let conn = conn.expect("the zone answers");
        let (mut send, recv) = conn.open_bi().await.unwrap();
        let mut recv = control::Reader::new(recv);
        let hello = FromClient::Hello {
            version: PROTOCOL_VERSION as u16,
            name: name.to_string(),
            token,
            build: None,
            team: 0,
        };
        control::send(&mut send, &hello).await.unwrap();
        let (entity, hz) = match recv.recv().await.unwrap() {
            Some(FromZone::Welcome { entity, hz, .. }) => (entity, hz),
            Some(FromZone::Reject(why)) => return Err(why),
            other => panic!("{name}: no welcome: {other:?}"),
        };
        let Some(FromZone::Content {
            pack, own, team, ..
        }) = recv.recv().await.unwrap()
        else {
            panic!("{name}: no content")
        };
        let rate = TickRate::new(hz as u32);
        let mut client = ClientState::new(entity, rate, Sheet::new(own, &pack, team));
        let seen = Arc::new(Mutex::new(Seen {
            yaw,
            ..Seen::default()
        }));
        let (shared, wire, came) = (seen.clone(), conn.clone(), Instant::now());
        let task = tokio::spawn(async move {
            let _endpoint = endpoint;
            let mut foes: Vec<u32> = Vec::new();
            let mut pressed = false;
            let mut next = Instant::now();
            loop {
                tokio::select! {
                    _ = tokio::time::sleep_until(next) => {
                        next += rate.period();
                        let (input, say) = {
                            let mut s = shared.lock().unwrap();
                            s.alive = client.own_alive;
                            s.health = client.own_health;
                            s.at = client.mover.mv.origin;
                            s.synced = client.synced();
                            let slots = client.mover.statuses.slots.iter();
                            s.statuses = slots.filter_map(|slot| slot.status).collect();
                            let mut input = Input {
                                yaw: s.yaw,
                                ..Input::default()
                            };
                            if s.hunts {
                                let all = client.others_at(client.render_tick(0.0));
                                let there = all.iter().filter(|e| foes.contains(&e.id) && e.alive());
                                let to = there.map(|e| (e.pos - s.at).truncate());
                                let to = to.min_by(|a, b| a.length().total_cmp(&b.length()));
                                s.foe = to;
                                if let Some(to) = to {
                                    s.yaw = to.y.atan2(to.x).to_degrees();
                                    input.yaw = s.yaw;
                                    input.forward = f32::from(u8::from(to.length() > 42.0));
                                    // (A blow a press: a button held down is one.)
                                    pressed = !pressed;
                                    if pressed && to.length() < 64.0 {
                                        match s.skill {
                                            0 => input.buttons = buttons::PRIMARY,
                                            skill => input.ability = skill,
                                        }
                                    }
                                }
                            }
                            (input, std::mem::take(&mut s.say))
                        };
                        for msg in say {
                            if control::send(&mut send, &msg).await.is_err() {
                                break;
                            }
                        }
                        let frame = client.local_tick(world.as_ref(), input);
                        if wire.send_datagram(Bytes::from(frame.encode())).is_err() {
                            break;
                        }
                        client.prune(client.render_tick(0.0));
                    }
                    dg = wire.read_datagram() => match dg {
                        Ok(bytes) => {
                            let _ = client.on_snapshot(world.as_ref(), &bytes);
                        }
                        Err(_) => break,
                    },
                    msg = recv.recv::<FromZone>() => match msg {
                        Ok(Some(msg)) => {
                            if let FromZone::Roster(all) = &msg {
                                let creature = |p: &&PlayerEntry| {
                                    matches!(p.kind, BodyKind::Creature { .. })
                                };
                                foes = all.iter().filter(creature).map(|p| p.id).collect();
                            }
                            shared.lock().unwrap().heard.push((came.elapsed(), msg));
                        }
                        _ => break,
                    },
                }
            }
            shared.lock().unwrap().gone = true;
        });
        let hand = Hand {
            name: name.to_string(),
            seen,
            task,
            conn,
            came,
        };
        hand.until(8, "its first snapshot", |s| s.synced.then_some(()))
            .await;
        Ok(hand)
    }

    async fn until<T>(&self, secs: u64, what: &str, ready: impl Fn(&mut Seen) -> Option<T>) -> T {
        let give_up = Instant::now() + Duration::from_secs(secs);
        loop {
            if let Some(got) = ready(&mut self.seen.lock().unwrap()) {
                return got;
            }
            if Instant::now() >= give_up {
                let s = self.seen.lock().unwrap();
                panic!(
                    "{}: waited {secs} s for {what}; gone {}, at {}, his foe {:?} off, {} health, {:?}, lines {:?}",
                    self.name,
                    s.gone,
                    s.at,
                    s.foe,
                    s.health,
                    s.statuses,
                    lines(&s)
                );
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// The first message `want` takes, and when it came.
    async fn hears<T>(
        &self,
        secs: u64,
        what: &str,
        want: impl Fn(&FromZone) -> Option<T>,
    ) -> (Duration, T) {
        let got = |s: &mut Seen| {
            let mut heard = s.heard.iter();
            heard.find_map(|(at, m)| want(m).map(|t| (*at, t)))
        };
        self.until(secs, what, got).await
    }

    async fn line(&self, secs: u64, text: &str) -> Duration {
        let is = |m: &FromZone| matches!(m, FromZone::ChatFrom { from: 0, text: t } if t == text);
        self.hears(secs, text, |m| is(m).then_some(())).await.0
    }

    fn lines(&self) -> Vec<String> {
        lines(&self.seen.lock().unwrap())
    }

    /// He strikes until who stands before him is down, and the chest is ready.
    async fn fells_the_warden(&self) -> Duration {
        self.hunts(true);
        let down = |s: &mut Seen| (state(s) == [chest::READY]).then_some(());
        self.until(20, "the Warden's fall", down).await;
        self.hunts(false);
        self.came.elapsed()
    }

    fn chest(&self) -> Vec<u8> {
        state(&self.seen.lock().unwrap())
    }

    /// What was left the last time he was told: `None`, no clock runs.
    fn clock(&self) -> Option<u32> {
        let s = self.seen.lock().unwrap();
        let told = |(_, m): &(Duration, FromZone)| match m {
            FromZone::Closing(left) => Some(*left),
            _ => None,
        };
        s.heard.iter().rev().find_map(told).flatten()
    }

    fn hunts(&self, on: bool) {
        self.seen.lock().unwrap().hunts = on;
    }

    /// Strike with the active `skill` (1-based) as it hunts, in place of its Attack.
    fn strikes_with(&self, skill: u8) {
        self.seen.lock().unwrap().skill = skill;
    }

    fn say(&self, msg: FromClient) {
        self.seen.lock().unwrap().say.push(msg);
    }

    /// The line drops: no goodbye.
    async fn drops(self) {
        self.conn.close(0u32.into(), b"");
        self.task.abort();
        let _ = self.task.await;
    }
}

/// The state of every fixture as he was told at the last.
fn state(s: &Seen) -> Vec<u8> {
    let mut all: Vec<u8> = Vec::new();
    for (_, m) in &s.heard {
        match m {
            FromZone::Fixtures(now) => all = now.iter().map(|f| f.state).collect(),
            FromZone::Fixture { index, now } => all[*index as usize] = now.state,
            _ => {}
        }
    }
    all
}

fn lines(s: &Seen) -> Vec<String> {
    let of = |(_, m): &(Duration, FromZone)| match m {
        FromZone::ChatFrom { from: 0, text } => Some(text.clone()),
        _ => None,
    };
    s.heard.iter().filter_map(of).collect()
}

/// One way in, a Warden before it who falls at a blow and hurts nobody, and his chest beside
/// it, in the test room by the name of `dungeon`.
fn one_fight(world: &mut ZoneWorld, content: &mut ContentPack) {
    world.name = "dungeon".into();
    world.spawns.truncate(1);
    let spawn = world.spawns[0];
    let (ahead, right) = yaw_vectors(spawn.yaw);
    world.creature_posts = vec![CreaturePost {
        creature: "warden".into(),
        encounter: "warden".into(),
        origin: spawn.origin + ahead * 70.0,
        yaw: spawn.yaw + 180.0,
    }];
    world.fixtures = vec![FixturePost {
        key: "chest_warden".into(),
        kind: "chest_warden".into(),
        // (In reach from the way in and from where he falls.)
        origin: spawn.origin + ahead * 25.0 + right * 50.0 - Vec3::Z * 24.0,
        yaw: 0.0,
        scale: 1.0,
        room: String::new(),
        encounter: "warden".into(),
        opens: String::new(),
        marks: String::new(),
    }];
    for c in &mut content.creatures {
        // (No quake and no stomp: they throw a body about, hurt it or not.)
        (c.health, c.might) = (1, 0.0);
        c.build.actives.clear();
    }
}

fn yaw_of(world: &ZoneWorld) -> f32 {
    world.spawns[0].yaw
}

/// The row of `raid.toml` for the dungeon.
fn row(content: &mut ContentPack) -> &mut RaidDef {
    let row = content.raids.iter_mut().find(|r| r.map == "dungeon");
    row.expect("the dungeon has a raid")
}

mod in_simulated_time {
    use super::*;
    use common::{Match, TEST_ROOM, ZoneSide, client_endpoint, network, zone_addr, zone_of};
    use std::future::Future;

    /// The dungeon with its row of `raid.toml` as `change` leaves it, for `secs`, and one host
    /// that does what `play` does.
    fn dungeon<F: Future<Output = ()> + 'static>(
        secs: u64,
        change: impl Fn(&mut RaidDef) + Clone + Send + 'static,
        empty: Option<u16>,
        play: impl FnOnce(Door) -> F + 'static,
    ) {
        let m = Match {
            map: TEST_ROOM,
            ..Match::simple(1, secs, 0.0, (10, 15), 5)
        };
        let mut sim = network(&m);
        let side = zone_of(&mut sim, &m, move |world, cfg| {
            one_fight(world, &mut cfg.content);
            change(row(&mut cfg.content));
            cfg.wild = true;
            cfg.raid_empty = empty;
        });
        let addr = zone_addr(&sim);
        let side_report = side.windows.clone();
        sim.client("players", async move {
            play(Door { side, addr }).await;
            Ok(())
        });
        sim.run().expect("simulation completes");
        // Every fight that began was won or thrown away, and nothing else was: a making new
        // counts no fight that was not on.
        let windows = side_report.lock().unwrap();
        if let Some(r) = windows.last() {
            let over = r.encounters_reset + r.encounters_cleared;
            assert!(
                over <= r.encounters_engaged,
                "{over} fights over of {} begun",
                r.encounters_engaged
            );
        }
    }

    struct Door {
        side: ZoneSide,
        addr: std::net::SocketAddr,
    }

    impl Door {
        async fn join(&self, name: &str) -> Hand {
            let endpoint = client_endpoint(self.side.cert.clone(), 0.0, 77).await;
            let endpoint = endpoint.expect("an endpoint");
            let world = self.side.bsp.clone();
            let mut looks = ZoneWorld::from_bsp((*world).clone(), "dungeon", 0);
            looks.spawns.truncate(1);
            let yaw = yaw_of(&looks);
            let joined = Hand::join(endpoint, self.addr, name, Vec::new(), world, yaw);
            joined.await.expect("let in")
        }
    }

    async fn wait(secs: u64) {
        tokio::time::sleep(Duration::from_secs(secs)).await;
    }

    fn near(is: Duration, want: f64) -> bool {
        (is.as_secs_f64() - want).abs() < 1.0
    }

    /// The owner's three minutes, by the shipped row: everybody is told as the Warden falls,
    /// at a minute and at ten seconds; at the end (a zone without a hub has nowhere to send
    /// him) the dungeon is new around him, he stands at its entry, and it can be won again.
    #[test]
    fn three_minutes_after_the_warden_the_dungeon_is_new() {
        dungeon(
            260,
            |_| {},
            None,
            |door| async move {
                let ana = door.join("Ana").await;
                assert_eq!(ana.chest(), [chest::GUARDED]);
                assert_eq!(ana.clock(), None);
                let entry = ana.seen.lock().unwrap().at;
                let fell = ana.fells_the_warden().await.as_secs_f64();
                let (d, t) = ("dungeon", "town");
                ana.line(1, &said::over("warden", d, t, 180_000)).await;
                assert!((179_000..=180_000).contains(&ana.clock().unwrap()));
                // Somebody who comes in meanwhile is told what is left.
                wait(5).await;
                let bo = door.join("Bo").await;
                assert!((170_000..179_000).contains(&bo.clock().unwrap()));
                assert_eq!(bo.chest(), [chest::READY]);
                let minute = ana.line(130, &said::closes(d, 60_000)).await;
                let ten = ana.line(60, &said::closes(d, 10_000)).await;
                assert!(near(minute, fell + 120.0) && near(ten, fell + 170.0));
                for hand in [&ana, &bo] {
                    hand.line(15, &said::new(d)).await;
                    assert_eq!(hand.clock(), None);
                    assert_eq!(hand.chest(), [chest::GUARDED]);
                }
                assert!(near(ana.came.elapsed(), fell + 180.0));
                wait(1).await;
                let at = ana.seen.lock().unwrap().at;
                assert!((at - entry).length() < 100.0, "{at} is not at {entry}");
                ana.fells_the_warden().await;
                assert!(ana.clock().unwrap() > 179_000, "the next raid's clock");
            },
        );
    }

    /// A dropped line does not end a raid of one: his place is kept two minutes, by his name
    /// where there is no hub; a stranger's coming makes it new, and so do the two minutes.
    #[test]
    fn a_lost_raiders_place_is_kept_two_minutes_and_never_against_a_stranger() {
        // (No clock: the raid ends with a fight this room does not have.)
        let endless = |r: &mut RaidDef| r.ends = "nobody".into();
        dungeon(420, endless, None, |door| async move {
            let ana = door.join("Ana").await;
            ana.fells_the_warden().await;
            ana.drops().await;
            wait(100).await;
            let ana = door.join("Ana").await;
            assert_eq!(ana.chest(), [chest::READY], "her raid");
            ana.drops().await;
            wait(125).await;
            let ana = door.join("Ana").await;
            assert_eq!(ana.chest(), [chest::GUARDED], "a new one");
            ana.fells_the_warden().await;
            ana.drops().await;
            wait(30).await;
            let bo = door.join("Bo").await;
            assert_eq!(bo.chest(), [chest::GUARDED], "not hers");
            // And she who comes after him finds his.
            bo.fells_the_warden().await;
            let ana = door.join("Ana").await;
            assert_eq!(ana.chest(), [chest::READY]);
        });
    }

    /// The clock runs on over an empty dungeon that is kept, and is the longest it is kept.
    #[test]
    fn a_kept_place_does_not_outlast_the_clock() {
        dungeon(
            260,
            |_| {},
            None,
            |door| async move {
                let ana = door.join("Ana").await;
                ana.fells_the_warden().await;
                wait(90).await;
                ana.drops().await;
                wait(60).await;
                let ana = door.join("Ana").await;
                assert_eq!(ana.chest(), [chest::READY]);
                assert!((24_000..31_000).contains(&ana.clock().unwrap()));
                ana.drops().await;
                wait(35).await;
                let ana = door.join("Ana").await;
                assert_eq!((ana.chest(), ana.clock()), (vec![chest::GUARDED], None));
            },
        );
    }

    /// A gate whose bots end their sessions: with `--raid-empty-secs 0` nobody's place is kept.
    #[test]
    fn a_zone_that_keeps_no_place_is_new_at_once() {
        dungeon(
            60,
            |_| {},
            Some(0),
            |door| async move {
                let ana = door.join("Ana").await;
                ana.fells_the_warden().await;
                ana.drops().await;
                wait(1).await;
                let ana = door.join("Ana").await;
                assert_eq!((ana.chest(), ana.clock()), (vec![chest::GUARDED], None));
            },
        );
    }

    /// A raid has a longest length: it is said a minute before, and then its clock runs as if
    /// the Warden had fallen.
    #[test]
    fn a_raid_that_is_too_old_begins_to_close() {
        let short = |r: &mut RaidDef| r.longest_s = 300;
        dungeon(400, short, None, |door| async move {
            let ana = door.join("Ana").await;
            let (d, t) = ("dungeon", "town");
            let ages = ana.line(250, &said::ages(d, 60_000)).await;
            let old = ana.line(70, &said::old(300_000, d, t, 180_000)).await;
            assert!(near(ages, 240.0) && near(old, 300.0));
            assert!(ana.clock().unwrap() > 179_000);
            // (His fall changes nothing of a clock that runs.)
            wait(20).await;
            ana.fells_the_warden().await;
            wait(1).await;
            let over = said::over("warden", d, t, 180_000);
            assert!(!ana.lines().contains(&over), "{:?}", ana.lines());
        });
    }
}

/// With a hub, a dungeon and a town: seconds of a row of the tests' own.
mod with_a_hub {
    use super::*;
    use gm_core::matrix::Aspects;
    use gm_hub::protocol::{
        BodyChoice, BuildChoice, CharacterId, HubError, HubRequest, HubResponse, SessionId,
    };
    use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey, IngestMode};
    use gm_net::transport::{Identity, client_config, hub_server_config, server_config};
    use gm_server::{HubLink, HubLinkConfig, ZoneConfig};
    use quinn::rustls::pki_types::CertificateDer;

    const SECRET: &str = "raid-zone-secret";
    const PASSWORD: &str = "correct horse battery";
    const JOURNEY: [&str; 5] = ["arrival", "yard", "gate", "hall", "antechamber"];

    /// What a character was paid for kills, by the hub's books.
    const COIN: &str = "select coalesce(sum(l.amount), 0)::bigint from coin_ledger l \
                        join holders h on h.id = l.to_holder \
                        where h.character_id = $1 and l.reason = 'drop'";

    /// The tests that wipe the database run one at a time.
    static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    struct Stand {
        db: Db,
        hub: std::net::SocketAddr,
        cert: Vec<u8>,
        map: Arc<Bsp>,
        yaw: f32,
        content: ContentPack,
        _alone: tokio::sync::MutexGuard<'static, ()>,
    }

    /// A row with nothing in it but a clock of eight seconds and a place kept for four.
    fn brisk(r: &mut RaidDef) {
        *r = RaidDef {
            close_s: 8,
            tell_s: vec![3],
            wait_s: 6,
            empty_s: 4,
            idle_s: 0,
            longest_s: 0,
            warn_s: 2,
            ..r.clone()
        };
    }

    async fn zone(
        name: &str,
        (hub, cert): (std::net::SocketAddr, &[u8]),
        world: ZoneWorld,
        cfg: ZoneConfig,
    ) {
        let identity = Identity::generate(&["localhost"]).unwrap();
        let listen = "127.0.0.1:0".parse().unwrap();
        let endpoint = quinn::Endpoint::server(server_config(&identity).unwrap(), listen).unwrap();
        let link = HubLink::connect(HubLinkConfig {
            addr: hub,
            cert_der: cert.to_vec(),
            zone: name.into(),
            secret: SECRET.into(),
            map: world.name.clone(),
            map_hash: world.hash,
            public_addr: endpoint.local_addr().unwrap(),
            zone_cert_der: identity.cert_der().to_vec(),
            web: None,
            min_trust: 0,
            requires: Vec::new(),
            max_players: 64,
        });
        let cfg = ZoneConfig {
            hub: Some(link.await.expect("the zone registers")),
            max_ticks: Some(64 * 120),
            wild: true,
            ..cfg
        };
        let (world, ever) = (Arc::new(world), std::future::pending());
        tokio::spawn(gm_server::run(cfg, world, endpoint, ever));
    }

    /// A wiped database, a hub on it, a town and the dungeon as `change` makes it. `None`
    /// without `GM_TEST_DATABASE_URL`.
    async fn stand_up(change: impl Fn(&mut ZoneWorld, &mut ZoneConfig)) -> Option<Stand> {
        let url = bots::database_url()?;
        let alone = DATABASE.lock().await;
        if let Ok(filter) = std::env::var("GM_TRACE") {
            let _ = tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_test_writer()
                .try_init();
        }
        let db = Db::connect(&url).await.expect("database");
        db.migrate().await.expect("migrations");
        db.wipe().await.expect("wipe");
        let dir = Path::new(common::CONTENT);
        let mut content = gm_content::load_dir(dir, TickRate::COMBAT).expect("content");
        let room = || ZoneWorld::load(Path::new(common::TEST_ROOM)).expect("the test room");
        let (mut dungeon, mut town) = (room(), room());
        one_fight(&mut dungeon, &mut content);
        town.name = "town".into();
        brisk(row(&mut content));
        let mut cfg = ZoneConfig {
            content: content.clone(),
            arrive_at_entry: true,
            ..ZoneConfig::default()
        };
        change(&mut dungeon, &mut cfg);

        let looks = || gm_content::looks::Looks::load_dir(dir).expect("looks");
        let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
        let cert = identity.cert_der().to_vec();
        let listen = "127.0.0.1:0".parse().unwrap();
        let hub_config = hub_server_config(&identity).unwrap();
        let endpoint = quinn::Endpoint::server(hub_config, listen).unwrap();
        let hub = endpoint.local_addr().unwrap();
        tokio::spawn(gm_hub::run(
            HubConfig {
                zone_secret: SECRET.into(),
                content: cfg.content.clone(),
                key: HubKey::generate(),
                session_secs: 3600,
                auth_per_minute: 1000.0,
                accounts_per_day: 1000,
                econ_per_second: 1000.0,
                party_sweep: Duration::from_millis(300),
                party_away: Duration::from_secs(30),
                items: gm_content::items::load_items(dir).expect("items"),
                looks: looks(),
                max_coin_grant: 500,
                models_dir: std::env::temp_dir()
                    .join(format!("gm-raid-models-{}", std::process::id())),
                ingest: IngestMode::InProcess(gm_ingest::in_process),
                ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
                start_zone: None,
                blurbs: Vec::new(),
            },
            db.clone(),
            endpoint,
            std::future::pending(),
        ));
        let (map, yaw) = (Arc::new(dungeon.bsp().clone()), yaw_of(&dungeon));
        let town_cfg = ZoneConfig {
            content: content.clone(),
            ..ZoneConfig::default()
        };
        zone("town", (hub, &cert), town, town_cfg).await;
        zone("dungeon", (hub, &cert), dungeon, cfg).await;
        Some(Stand {
            db,
            hub,
            cert,
            map,
            yaw,
            content,
            _alone: alone,
        })
    }

    struct Someone {
        name: String,
        hub: HubClient,
        session: SessionId,
        character: CharacterId,
    }

    type Way = (std::net::SocketAddr, Vec<u8>, Vec<u8>);

    impl Stand {
        /// A character with the stages before the Warden behind it, and `more`.
        async fn made(&self, name: &str, more: &[&str]) -> Someone {
            self.with(name, &[&JOURNEY[..], more].concat()).await
        }

        /// A character that has passed `trials`.
        async fn with(&self, name: &str, trials: &[&str]) -> Someone {
            let hub = HubClient::connect_with_cert(self.hub, self.cert.clone());
            let hub = hub.await.unwrap();
            let email = format!("{}@example.test", name.to_lowercase());
            let register = HubRequest::Register {
                email: email.clone(),
                password: PASSWORD.into(),
            };
            let Ok(HubResponse::Session { session, .. }) = hub.request(&register).await else {
                panic!("register")
            };
            let body = self.content.bodies.iter().find(|b| b.key == "soldier");
            let body = body.expect("a soldier");
            let create = HubRequest::CreateCharacter {
                session,
                name: name.into(),
                build: BuildChoice::Body(BodyChoice {
                    body: body.key.clone(),
                    mode: body.mode,
                    attributes: body.suggested,
                    aspects: body.element.map_or(Aspects::NONE, Aspects::one),
                    actives: Vec::new(),
                }),
            };
            let Ok(HubResponse::Character(c)) = hub.request(&create).await else {
                panic!("create")
            };
            for trial in trials {
                let zone = "test".to_string();
                self.db.trial_pass(c.id, trial, &zone, 20).await.unwrap();
            }
            Someone {
                name: name.into(),
                hub,
                session,
                character: c.id,
            }
        }

        async fn go(&self, who: &Someone, (addr, cert, token): Way) -> Result<Hand, String> {
            let listen = "127.0.0.1:0".parse().unwrap();
            let mut endpoint = quinn::Endpoint::client(listen).unwrap();
            let config = client_config(&[CertificateDer::from(cert)]).unwrap();
            endpoint.set_default_client_config(config);
            let world = self.map.clone();
            Hand::join(endpoint, addr, &who.name, token, world, self.yaw).await
        }

        /// The hub's word on an entry, asked again while his last body is being put away.
        async fn ask(&self, who: &Someone, zone: &str) -> Result<Way, HubError> {
            let enter = HubRequest::Enter {
                session: who.session,
                character: who.character,
                zone: zone.into(),
            };
            for _ in 0..200 {
                match who.hub.request(&enter).await {
                    Ok(HubResponse::Ticket(t)) => {
                        return Ok((t.addr, t.cert_der.clone(), bitcode::encode(&t.token)));
                    }
                    Err(HubClientError::Refused(HubError::Busy)) => {
                        tokio::time::sleep(Duration::from_millis(25)).await;
                    }
                    Err(HubClientError::Refused(e)) => return Err(e),
                    other => panic!("{other:?}"),
                }
            }
            panic!("{}: his old body was never put away", who.name)
        }

        async fn enter(&self, who: &Someone, zone: &str) -> Hand {
            let way = self.ask(who, zone).await.expect("a ticket");
            self.go(who, way).await.expect("let in")
        }

        /// He follows a ticket he has been given, as a client does.
        async fn follows(&self, who: &Someone, hand: Hand, secs: u64) -> (String, Hand) {
            let (_, (zone, way)) = hand.hears(secs, "a ticket", ticket).await;
            hand.say(FromClient::Bye);
            tokio::time::sleep(Duration::from_millis(50)).await;
            hand.task.abort();
            (zone, self.go(who, way).await.expect("let in"))
        }

        async fn coin(&self, who: &Someone) -> i64 {
            let paid = sqlx::query_scalar(COIN).bind(who.character);
            paid.fetch_one(self.db.pool()).await.unwrap()
        }

        async fn is_in(&self, who: &Someone) -> Option<String> {
            self.db.zone_of(who.character).await.unwrap()
        }
    }

    fn ticket(m: &FromZone) -> Option<(String, Way)> {
        match m {
            FromZone::TravelTicket {
                zone,
                addr,
                cert_der,
                token,
                ..
            } => Some((
                zone.clone(),
                (addr.parse().unwrap(), cert_der.clone(), token.clone()),
            )),
            _ => None,
        }
    }

    fn refused(m: &FromZone) -> Option<String> {
        match m {
            FromZone::TravelRefused(why) => Some(why.clone()),
            _ => None,
        }
    }

    async fn ms(ms: u64) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }

    /// The whole of it. The Warden falls; the Town's door is shut from then on, with a
    /// sentence; the last seconds are told; everybody is handed to the Town without asking,
    /// with what the Warden left them paid; and the door opens on a new dungeon.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn everybody_is_taken_to_the_town_and_the_dungeon_is_new() {
        let Some(stand) = stand_up(|_, _| {}).await else {
            return;
        };
        let (ana, bo) = (stand.made("Ana", &[]).await, stand.made("Bo", &[]).await);
        let (hers, his) = (
            stand.enter(&ana, "dungeon").await,
            stand.enter(&bo, "town").await,
        );
        assert_eq!(hers.chest(), [chest::GUARDED]);
        let fell = hers.fells_the_warden().await;
        let (d, t) = ("dungeon", "town");
        hers.line(2, &said::over("warden", d, t, 8_000)).await;
        // A stranger at the Town's door, and one who asks for the dungeon by name as he logs in.
        ms(300).await;
        his.say(FromClient::Travel("dungeon".into()));
        let (_, why) = his.hears(3, "why not", refused).await;
        assert!(why.starts_with("A raid has just ended in the Dungeon. It opens new in "));
        let cy = stand.made("Cy", &[]).await;
        let closing = stand.ask(&cy, "dungeon").await;
        assert!(
            matches!(closing, Err(HubError::Closing { secs: 1..=10 })),
            "{closing:?}"
        );
        hers.line(8, &said::closes(d, 3_000)).await;
        // (The Warden is behind her and the Rite is not: she is told where else it is held.)
        let home = hers.line(6, &said::home(d, t, true)).await;
        let took = (home - fell).as_secs_f64();
        assert!((7.0..10.0).contains(&took), "{took} s after his fall");
        let (zone, in_town) = stand.follows(&ana, hers, 5).await;
        assert_eq!(
            (zone.as_str(), stand.is_in(&ana).await.as_deref()),
            ("town", Some("town"))
        );
        assert!(in_town.seen.lock().unwrap().alive);
        // His chest was never opened: the two silver are hers all the same.
        assert_eq!(stand.coin(&ana).await, 2);
        // The door opens, and what is behind it is new.
        ms(1500).await;
        his.say(FromClient::Travel("dungeon".into()));
        let (zone, his) = stand.follows(&bo, his, 5).await;
        assert_eq!(
            (zone.as_str(), his.chest()),
            ("dungeon", vec![chest::GUARDED])
        );
        assert_eq!(his.clock(), None);
        his.fells_the_warden().await;
    }

    /// She opens the Warden's chest as the clock runs out: its scene is cut at the end, the
    /// chest is open and what it held is hers, once, before she is taken home.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_scene_that_plays_at_the_end_is_cut_and_gives_what_it_gives() {
        let Some(stand) = stand_up(|_, _| {}).await else {
            return;
        };
        let ana = stand.made("Ana", &[]).await;
        let hers = stand.enter(&ana, "dungeon").await;
        hers.fells_the_warden().await;
        // (The chest asks two quiet seconds; the clock has eight.)
        ms(6800).await;
        hers.say(FromClient::Use { fixture: 0 });
        let scene = |m: &FromZone| matches!(m, FromZone::Scene(_)).then_some(());
        let (began, ()) = hers.hears(2, "the chest's scene", scene).await;
        let over = |m: &FromZone| match m {
            FromZone::SceneEnd { why, .. } => Some(*why),
            _ => None,
        };
        let (cut, why) = hers.hears(3, "the scene's end", over).await;
        let (left, _) = hers.hears(5, "a ticket", ticket).await;
        println!("began {began:?}, {why:?} at {cut:?}, taken {left:?}");
        assert_eq!(why, gm_core::scene::Ending::Cut);
        assert!(began < cut && cut < left);
        assert_eq!(hers.chest(), [chest::OPEN]);
        let shares = |s: &Seen| {
            let all = s.heard.iter();
            all.filter(|(_, m)| matches!(m, FromZone::Loot { .. }))
                .count()
        };
        assert_eq!(shares(&hers.seen.lock().unwrap()), 1);
        assert_eq!(stand.coin(&ana).await, 2);
    }

    /// Somebody lies dead as the clock ends: he is taken home as anybody is, and stands in the
    /// Town whole.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn who_is_dead_at_the_end_stands_in_the_town_whole() {
        // Behind the Warden stands one who sees no further than his arm and kills at a blow.
        let killer = |world: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            let spawn = world.spawns[0];
            let ahead = yaw_vectors(spawn.yaw).0;
            world.creature_posts.push(CreaturePost {
                creature: "shieldbearer".into(),
                encounter: "gate".into(),
                origin: spawn.origin + ahead * 200.0,
                yaw: spawn.yaw + 180.0,
            });
            let c = cfg.content.creatures.iter_mut();
            let c = c.into_iter().find(|c| c.key == "shieldbearer").unwrap();
            (c.health, c.might, c.sight) = (5000, 60.0, 110.0);
        };
        let Some(stand) = stand_up(killer).await else {
            return;
        };
        let ana = stand.made("Ana", &[]).await;
        let hers = stand.enter(&ana, "dungeon").await;
        hers.fells_the_warden().await;
        ms(2000).await;
        hers.hunts(true);
        let dead = |s: &mut Seen| (!s.alive).then_some(());
        hers.until(6, "her death", dead).await;
        hers.hunts(false);
        hers.hears(8, "a ticket", ticket).await;
        assert!(!hers.seen.lock().unwrap().alive, "dead as she is taken");
        let (zone, in_town) = stand.follows(&ana, hers, 1).await;
        ms(300).await;
        let s = in_town.seen.lock().unwrap();
        println!("in {zone} with {} health", s.health);
        assert!(s.alive && s.health > 50, "{} health", s.health);
    }

    /// The bind is out at the hub when the clock ends (the character's row is held): nobody is
    /// asked for before it is answered, and she is bound before she goes.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_bind_that_is_out_is_waited_for() {
        let altar = |world: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            world.altars = vec![world.spawns[0].origin - Vec3::Z * 24.0];
            cfg.gear_after_fight = Duration::from_millis(500);
            // (Its patience is what a bind asks for before the end as well.)
            cfg.build_patience = Duration::from_secs(1);
        };
        let Some(stand) = stand_up(altar).await else {
            return;
        };
        let ana = stand.made("Ana", &["warden"]).await;
        let hers = stand.enter(&ana, "dungeon").await;
        let fell = hers.fells_the_warden().await;
        ms(1500).await;
        hers.say(FromClient::Altar);
        let card = |m: &FromZone| match m {
            FromZone::Rite(answer) => Some(answer.clone()),
            _ => None,
        };
        let (_, card) = hers.hears(3, "the card", card).await;
        assert!(card.expect("a card").ready);
        ms(4000).await;
        let mut held = stand.db.pool().begin().await.unwrap();
        sqlx::query("select id from characters where id = $1 for no key update")
            .bind(ana.character)
            .execute(&mut *held)
            .await
            .unwrap();
        hers.say(FromClient::Bind { item: None });
        // Four seconds past the clock's end she is still here, and nobody has asked for her.
        let past = (fell + Duration::from_secs(12)).saturating_sub(hers.came.elapsed());
        tokio::time::sleep(past).await;
        {
            let s = hers.seen.lock().unwrap();
            assert!(!s.heard.iter().any(|(_, m)| ticket(m).is_some()));
            assert!(s.heard.iter().any(|(_, m)| *m == FromZone::RiteLate));
        }
        held.commit().await.unwrap();
        let bound = |m: &FromZone| matches!(m, FromZone::Bound { .. }).then_some(());
        let (done, ()) = hers.hears(3, "the rite", bound).await;
        let (left, _) = hers.hears(3, "a ticket", ticket).await;
        assert!(done < left, "bound at {done:?}, taken at {left:?}");
        let row = stand.db.character(ana.character).await.unwrap().unwrap();
        assert!(row.bound());
        // (Bound: nobody sends her to the altar in the Town.)
        let told = hers.lines();
        assert!(
            told.contains(&said::home("dungeon", "town", false)),
            "{told:?}"
        );
    }

    /// A bind so near the end that its answer might not come is not asked.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn the_altar_takes_no_bind_in_the_last_seconds() {
        let altar = |world: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            world.altars = vec![world.spawns[0].origin - Vec3::Z * 24.0];
            cfg.gear_after_fight = Duration::from_millis(200);
            cfg.build_patience = Duration::from_secs(5);
        };
        let Some(stand) = stand_up(altar).await else {
            return;
        };
        let ana = stand.made("Ana", &["warden"]).await;
        let hers = stand.enter(&ana, "dungeon").await;
        hers.fells_the_warden().await;
        ms(500).await;
        hers.say(FromClient::Altar);
        let answer = |m: &FromZone| match m {
            FromZone::Rite(Ok(card)) => Some(card.ready),
            _ => None,
        };
        assert!(hers.hears(3, "the card", answer).await.1);
        ms(3500).await;
        hers.say(FromClient::Bind { item: None });
        let no = |m: &FromZone| match m {
            FromZone::Rite(Err(why)) => Some(why.clone()),
            _ => None,
        };
        let (_, why) = hers.hears(3, "why not", no).await;
        assert!(why.starts_with("The Dungeon closes in "), "{why}");
        let row = stand.db.character(ana.character).await.unwrap().unwrap();
        assert!(!row.bound());
    }

    /// Her line drops with two seconds left and she logs in again: not refused at the hub (the
    /// raid is hers), in the dungeon as it was, told what is left, and taken home with it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_login_just_before_the_end_is_let_in_and_taken_home() {
        let Some(stand) = stand_up(|_, cfg| row(&mut cfg.content).empty_s = 6).await else {
            return;
        };
        let (ana, bo) = (stand.made("Ana", &[]).await, stand.made("Bo", &[]).await);
        let hers = stand.enter(&ana, "dungeon").await;
        // (Somebody stays: the hub has the way in shut all the while.)
        let his = stand.enter(&bo, "dungeon").await;
        hers.fells_the_warden().await;
        ms(5500).await;
        hers.drops().await;
        let hers = stand.enter(&ana, "").await;
        assert_eq!(stand.is_in(&ana).await.as_deref(), Some("dungeon"));
        assert_eq!(hers.chest(), [chest::READY]);
        let left = hers.clock().expect("the clock");
        println!("back with {left} ms left");
        assert!(left < 2_600, "{left} ms");
        for (who, hand) in [(&ana, hers), (&bo, his)] {
            let (zone, _) = stand.follows(who, hand, 6).await;
            assert_eq!(zone, "town");
        }
    }

    /// A ticket from before the Warden fell, used as everybody is being taken home: the zone
    /// itself says no, and the character is where it was, to go again.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn who_comes_as_everybody_is_taken_home_is_told_so() {
        // (Nobody can be taken: the raid's home is no zone of this hub.)
        let nowhere = |_: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            let r = row(&mut cfg.content);
            (r.close_s, r.tell_s, r.home) = (2, Vec::new(), "nowhere".into());
        };
        let Some(stand) = stand_up(nowhere).await else {
            return;
        };
        let (ana, bo) = (stand.made("Ana", &[]).await, stand.made("Bo", &[]).await);
        let hers = stand.enter(&ana, "dungeon").await;
        let way = stand.ask(&bo, "dungeon").await.expect("a ticket");
        hers.fells_the_warden().await;
        hers.hears(5, "that the way is shut", refused).await;
        let Err(why) = stand.go(&bo, way).await else {
            panic!("he was let in")
        };
        assert_eq!(why, said::shut("dungeon"));
        // Nobody takes her home: after `wait_s` the dungeon is new around her, and she was
        // told once that the way is shut, not at every ask.
        hers.line(9, &said::new("dungeon")).await;
        assert_eq!((hers.chest(), hers.clock()), (vec![chest::GUARDED], None));
        let refusals = |s: &Seen| s.heard.iter().filter(|(_, m)| refused(m).is_some()).count();
        assert_eq!(refusals(&hers.seen.lock().unwrap()), 1);
        stand.enter(&bo, "dungeon").await;
    }

    /// The last one travels out: new at once. One of two lost his line and the other travels
    /// out: his place is kept, and he is back in his raid. A stranger is not kept waiting.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn who_travels_out_ends_the_raid_but_not_a_lost_mates() {
        let endless = |_: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            row(&mut cfg.content).ends = "nobody".into();
        };
        let Some(stand) = stand_up(endless).await else {
            return;
        };
        let (ana, bo) = (stand.made("Ana", &[]).await, stand.made("Bo", &[]).await);
        let hers = stand.enter(&ana, "dungeon").await;
        hers.fells_the_warden().await;
        hers.say(FromClient::Travel("town".into()));
        let (_, hers) = stand.follows(&ana, hers, 5).await;
        ms(500).await;
        hers.say(FromClient::Travel("dungeon".into()));
        let (_, hers) = stand.follows(&ana, hers, 5).await;
        assert_eq!(hers.chest(), [chest::GUARDED], "new at once");

        let his = stand.enter(&bo, "dungeon").await;
        hers.fells_the_warden().await;
        his.drops().await;
        ms(300).await;
        hers.say(FromClient::Travel("town".into()));
        let (_, hers) = stand.follows(&ana, hers, 5).await;
        ms(700).await;
        let his = stand.enter(&bo, "").await;
        assert_eq!(his.chest(), [chest::READY], "his raid was kept");

        his.drops().await;
        ms(500).await;
        hers.say(FromClient::Travel("dungeon".into()));
        let (_, hers) = stand.follows(&ana, hers, 5).await;
        assert_eq!(hers.chest(), [chest::GUARDED], "a stranger's is new");
    }

    /// Who presses nothing is told, and then taken to the Town alone; who only turns his head
    /// plays.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn who_does_nothing_is_taken_home() {
        let idle = |_: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            let r = row(&mut cfg.content);
            (r.idle_s, r.warn_s) = (5, 2);
        };
        let Some(stand) = stand_up(idle).await else {
            return;
        };
        let (ana, bo) = (stand.made("Ana", &[]).await, stand.made("Bo", &[]).await);
        let (hers, his) = (
            stand.enter(&ana, "dungeon").await,
            stand.enter(&bo, "dungeon").await,
        );
        for n in 0..7 {
            his.seen.lock().unwrap().yaw = 10.0 * n as f32;
            ms(1000).await;
        }
        let told = hers.lines();
        assert!(told.contains(&said::idle_soon("town", 2_000)), "{told:?}");
        assert!(told.contains(&said::idle("town", 5_000)), "{told:?}");
        let (zone, _) = stand.follows(&ana, hers, 2).await;
        assert_eq!(zone, "town");
        let told = his.lines();
        assert!(!told.iter().any(|l| l.contains("nothing")), "{told:?}");
        assert_eq!(stand.is_in(&bo).await.as_deref(), Some("dungeon"));
    }

    /// The room before him is another's: whoever stands there, his encounter and his chest.
    fn guarded_by(world: &mut ZoneWorld, creature: &str, encounter: &str) {
        let post = &mut world.creature_posts[0];
        (post.creature, post.encounter) = (creature.into(), encounter.into());
        world.fixtures[0].encounter = encounter.into();
        world.fixtures[0].kind = "chest_plain".into();
    }

    /// She has won the Antechamber, the venom is on her, and her line drops before the
    /// shrine: back in her raid she has the venom and owes the wash, the chest says so, and
    /// at the shrine the stage is hers.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn who_is_lost_before_the_shrine_owes_the_wash_when_she_is_back() {
        let venomer = |world: &mut ZoneWorld, cfg: &mut ZoneConfig| {
            guarded_by(world, "venomer", "antechamber");
            world.shrines = vec![world.spawns[0].origin - Vec3::Z * 24.0];
            row(&mut cfg.content).empty_s = 10;
            let c = cfg.content.creatures.iter_mut();
            let c = c.into_iter().find(|c| c.key == "venomer").unwrap();
            // (He throws, and has no kick: that brings no venom.)
            (c.might, c.build.secondary) = (0.5, c.build.primary);
        };
        let Some(stand) = stand_up(venomer).await else {
            return;
        };
        let ana = stand.with("Ana", &JOURNEY[..4]).await;
        let hers = stand.enter(&ana, "dungeon").await;
        let poisoned = |s: &mut Seen| s.statuses.contains(&Status::Venom).then_some(());
        hers.until(20, "the venom", poisoned).await;
        hers.fells_the_warden().await;
        hers.drops().await;
        let hers = stand.enter(&ana, "").await;
        hers.until(2, "the venom again", poisoned).await;
        assert_eq!(hers.chest(), [chest::READY]);
        let told = hers.lines();
        assert!(!told.iter().any(|l| l.contains("without you")), "{told:?}");
        // (The chest asks two quiet seconds; the wash is said first.)
        hers.say(FromClient::Use { fixture: 0 });
        hers.line(3, gm_words::fixture::wash()).await;
        hers.say(FromClient::Shrine);
        let verdict = |m: &FromZone| match m {
            FromZone::TrialResult(r) if r.key == "antechamber" => Some(r.passed),
            _ => None,
        };
        assert!(hers.hears(5, "the verdict", verdict).await.1);
        let passed = stand.db.trials_of(ana.character).await.unwrap();
        assert!(passed.iter().any(|(t, _)| t == "antechamber"), "{passed:?}");
    }

    /// Brother Toma's Weapon skill (START.md 5, "Toma's questions"; TB-220) is asked once the
    /// Gate has passed and answered in the Dungeon: a Soldier with the stages before the Warden
    /// behind him strikes the dungeon's creature with his sword's skill (the second of the
    /// skills), and the answer is on the hub's books; his Attack, used on nobody, answers
    /// nothing here (the Yard's questions are the town's).
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn the_weapon_skill_answers_in_the_dungeon_after_the_gate() {
        // (The weapon's look is what names its skill: the dungeon's zone reads the shipped
        // looks, as a real one does; the stand's others have none.)
        let Some(stand) = stand_up(|_, cfg| {
            let dir = Path::new(common::CONTENT);
            cfg.looks = gm_content::looks::Looks::load_dir(dir).expect("looks");
        })
        .await
        else {
            return;
        };
        let ana = stand.made("Ana", &[]).await;
        let hand = stand.enter(&ana, "dungeon").await;
        hand.strikes_with(2);
        hand.hunts(true);
        let started = Instant::now();
        let passed = loop {
            let passed = stand.db.trials_of(ana.character).await.unwrap();
            if passed.iter().any(|(t, _)| t == "toma_weapon") {
                break passed;
            }
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "no answer in half a minute: {passed:?}"
            );
            ms(100).await;
        };
        hand.hunts(false);
        let questions: Vec<&str> = passed
            .iter()
            .map(|(t, _)| t.as_str())
            .filter(|t| t.starts_with("toma_"))
            .collect();
        assert_eq!(questions, ["toma_weapon"]);
    }

    /// His line drops, his mate wins the room he still needs, and he comes back: he is told
    /// that nothing after it is his in this raid.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn who_missed_his_room_is_told_so_when_he_is_back() {
        let gate = |world: &mut ZoneWorld, _: &mut ZoneConfig| {
            guarded_by(world, "shieldbearer", "gate");
        };
        let Some(stand) = stand_up(gate).await else {
            return;
        };
        let (ana, bo) = (
            stand.with("Ana", &JOURNEY[..2]).await,
            stand.with("Bo", &JOURNEY[..2]).await,
        );
        let hers = stand.enter(&ana, "dungeon").await;
        let his = stand.enter(&bo, "dungeon").await;
        his.drops().await;
        ms(300).await;
        hers.fells_the_warden().await;
        let his = stand.enter(&bo, "").await;
        his.line(2, &said::missed("gate")).await;
        // (And she who won it, back the same way, is told nothing of the kind.)
        hers.drops().await;
        let hers = stand.enter(&ana, "").await;
        ms(500).await;
        let told = hers.lines();
        assert!(!told.iter().any(|l| l.contains("without you")), "{told:?}");
    }
}
