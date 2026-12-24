//! A squad out of its commander's way, over the real protocol (COMPANIONS.md 4.1,
//! PROTOCOL.md 7.5): the dungeon's zone without a hub, and clients driven by hand that
//! predict their own bodies.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::build::{ContentPack, Sheet};
use gm_core::sim::{Input, Spawn, buttons};
use gm_core::tick::TickRate;
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{self, BuildChoice, Doing, FromClient, FromZone, Order, SquadEntry};
use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};
use gm_server::{ZoneConfig, ZoneWorld};
use quinn::rustls::pki_types::CertificateDer;

const DUNGEON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/dungeon.bsp"
);
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

/// What the test tells a client to do, and what the client has seen.
#[derive(Default)]
struct Shared {
    yaw: f32,
    forward: f32,
    buttons: u16,
    say: Vec<FromClient>,
    ready: bool,
    origin: Vec3,
    corrections: u64,
    max_correction: f32,
    squad: Vec<SquadEntry>,
    /// The living others as last seen, by id.
    others: Vec<(u32, Vec3)>,
    refused: Vec<String>,
}

struct Walker {
    shared: Arc<Mutex<Shared>>,
}

impl Walker {
    async fn join(
        addr: std::net::SocketAddr,
        cert: CertificateDer<'static>,
        bsp: Arc<Bsp>,
    ) -> Walker {
        let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
        endpoint.set_default_client_config(client_config(&[cert]).unwrap());
        let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
        let (mut send, recv) = conn.open_bi().await.unwrap();
        let mut recv = control::Reader::new(recv);
        let hello = FromClient::Hello {
            version: PROTOCOL_VERSION as u16,
            name: "walker".into(),
            token: Vec::new(),
            build: Some(BuildChoice::Preset("blade".into())),
            team: 0,
        };
        control::send(&mut send, &hello).await.unwrap();
        let (id, hz) = match recv.recv().await.unwrap() {
            Some(FromZone::Welcome { entity, hz, .. }) => (entity, hz),
            other => panic!("no welcome: {other:?}"),
        };
        let sheet = match recv.recv().await.unwrap() {
            Some(FromZone::Content {
                pack, own, team, ..
            }) => Sheet::new(own, &pack, team),
            other => panic!("no content: {other:?}"),
        };
        let rate = TickRate::new(hz as u32);
        let mut client = ClientState::new(id, rate, sheet);
        let shared = Arc::new(Mutex::new(Shared {
            yaw: 180.0,
            ..Shared::default()
        }));
        let seen = shared.clone();
        tokio::spawn(async move {
            let _endpoint = endpoint;
            let mut next = tokio::time::Instant::now();
            loop {
                tokio::select! {
                    _ = tokio::time::sleep_until(next) => {
                        next += rate.period();
                        let (input, say) = {
                            let mut s = seen.lock().unwrap();
                            s.ready = client.synced() && client.own_alive;
                            s.origin = client.mover.mv.origin;
                            s.corrections = client.stats.corrections;
                            s.max_correction = client.stats.max_correction;
                            s.others = client.latest_nearby().iter().map(|b| (b.id, b.centre)).collect();
                            let input = Input {
                                yaw: s.yaw,
                                forward: s.forward,
                                buttons: s.buttons,
                                ..Input::default()
                            };
                            (input, std::mem::take(&mut s.say))
                        };
                        for msg in say {
                            control::send(&mut send, &msg).await.unwrap();
                        }
                        let datagram = client.local_tick(bsp.as_ref(), input);
                        if conn.send_datagram(Bytes::from(datagram.encode())).is_err() {
                            return;
                        }
                        let t = client.render_tick(0.0);
                        client.prune(t);
                    }
                    dg = conn.read_datagram() => match dg {
                        Ok(bytes) => {
                            let _ = client.on_snapshot(bsp.as_ref(), &bytes);
                        }
                        Err(_) => return,
                    },
                    msg = recv.recv() => match msg {
                        Ok(Some(FromZone::Squad(entries))) => {
                            client.set_squad(entries.iter().map(|e| e.id));
                            seen.lock().unwrap().squad = entries;
                        }
                        Ok(Some(FromZone::OrderRefused(why))) => {
                            seen.lock().unwrap().refused.push(why);
                        }
                        Ok(Some(_)) => {}
                        _ => return,
                    },
                }
            }
        });
        let walker = Walker { shared };
        walker
            .until("a first snapshot and a squad", |s| {
                s.ready && s.squad.len() == 3
            })
            .await;
        walker
    }

    async fn until(&self, what: &str, ready: impl Fn(&Shared) -> bool) {
        let started = Instant::now();
        while !ready(&self.shared.lock().unwrap()) {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "waited ten seconds for {what}"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn with<T>(&self, f: impl FnOnce(&mut Shared) -> T) -> T {
        f(&mut self.shared.lock().unwrap())
    }

    /// From the command stance: the tank to `post`, the others stay where they are.
    async fn post_the_tank(&self, post: Vec3) -> u32 {
        self.with(|s| s.buttons = buttons::COMMAND);
        tokio::time::sleep(Duration::from_millis(400)).await;
        self.with(|s| {
            s.say.push(FromClient::Order {
                slots: 0b110,
                order: Order::Hold,
            });
            s.say.push(FromClient::Order {
                slots: 0b001,
                order: Order::MoveTo(post.into()),
            });
        });
        let tank = self.with(|s| s.squad[0].id);
        self.until("the tank at its post", |s| {
            assert!(s.refused.is_empty(), "{:?}", s.refused);
            s.others
                .iter()
                .any(|(id, at)| *id == tank && (*at - post).truncate().length() < 26.0)
        })
        .await;
        self.with(|s| s.buttons = 0);
        // Standing up, and the tank coming to rest.
        tokio::time::sleep(Duration::from_millis(900)).await;
        tank
    }
}

/// The camp's way out is a passage 128 wide: the tank is ordered into its mouth. Its
/// commander walks through it as if it were not there, by its own prediction as by the
/// zone; the next player's body is stopped.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_commander_walks_through_its_tank_in_a_doorway_without_a_correction() {
    let identity = Identity::generate(&["localhost"]).unwrap();
    let mut world = ZoneWorld::load(Path::new(DUNGEON)).expect("dungeon.bsp is built");
    world.spawns = [-1900.0, -1700.0]
        .map(|x| Spawn {
            origin: Vec3::new(x, 0.0, 40.0),
            yaw: 180.0,
            team: 0,
        })
        .to_vec();
    // Nobody to fight: this is about walking.
    world.creature_posts.clear();
    let content: ContentPack =
        gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("the content");
    let endpoint = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    tokio::spawn(gm_server::run(
        ZoneConfig {
            max_ticks: Some(64 * 60),
            content,
            wild: true,
            squads: true,
            recruits: ["ironclad", "mender", "frostweaver"]
                .map(String::from)
                .to_vec(),
            ..ZoneConfig::default()
        },
        Arc::new(world),
        endpoint,
        std::future::pending(),
    ));
    let bsp = Arc::new(Bsp::load(Path::new(DUNGEON)).unwrap());
    let door = Vec3::new(-2030.0, 0.0, 25.0);

    let commander = Walker::join(addr, identity.cert.clone(), bsp.clone()).await;
    // Whichever spawn it got: along the middle of the passage, the tank ahead of it.
    let tank = commander.post_the_tank(door).await;
    // Its commander is told what each does, though no order changed when the tank got there
    // (`SquadEntry::doing`): all three are at their posts.
    commander
        .until("the squad said to be at its posts", |s| {
            s.squad.iter().all(|m| m.doing == Doing::Hold)
        })
        .await;
    let (before, start) = commander.with(|s| (s.corrections, s.origin));
    assert!(start.y.abs() < 1.0 && start.x > door.x + 60.0, "{start}");
    commander.with(|s| s.forward = 1.0);
    commander
        .until("the commander beyond the tank", |s| {
            s.origin.x < door.x - 80.0
        })
        .await;
    commander.with(|s| s.forward = 0.0);
    tokio::time::sleep(Duration::from_millis(400)).await;
    commander.with(|s| {
        println!(
            "through the tank: {} corrections, the largest of the session {:.2} u",
            s.corrections - before,
            s.max_correction
        );
        assert_eq!(
            s.corrections, before,
            "corrected by {:.2} u",
            s.max_correction
        );
        let at = s.others.iter().find(|(id, _)| *id == tank).unwrap().1;
        assert!((at - door).truncate().length() < 40.0, "it moved: {at}");
    });

    // A stranger on the same line is stopped by it.
    let stranger = Walker::join(addr, identity.cert.clone(), bsp).await;
    let tank_at = commander.with(|s| s.others.iter().find(|(id, _)| *id == tank).unwrap().1);
    let y = stranger.with(|s| s.origin.y);
    assert!((y - tank_at.y).abs() < 28.0, "on its line: {y} {tank_at}");
    stranger.with(|s| s.forward = 1.0);
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let x = stranger.with(|s| s.origin.x);
    assert!(
        x > tank_at.x + 30.0,
        "the stranger at {x}, the tank at {tank_at}"
    );
}
