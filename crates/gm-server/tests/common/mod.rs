//! Shared turmoil harness: one zone host and N bot clients on a simulated network with
//! per-hop latency and independent datagram loss, everything in simulated time.
#![allow(dead_code)]

use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gm_bot::{Behaviour, BotConfig, BotReport, run_bot};
use gm_bsp::Bsp;
use gm_core::tick::TickRate;
use gm_net::sim::TurmoilSocket;
use gm_net::transport::{Identity, client_config, server_config};
use gm_server::{ZoneConfig, ZoneReport, ZoneWorld};
use quinn::rustls::pki_types::CertificateDer;
use quinn::{Endpoint, EndpointConfig, TokioRuntime};

pub const TEST_ROOM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/test_room.bsp"
);
pub const ARENA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/arena.bsp"
);
pub const DUNGEON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/dungeon.bsp"
);
pub const BUDGETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../budgets.toml");
pub const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const PORT: u16 = 4433;

/// `budgets.toml [net]` values without a TOML dependency: `key = value` lines after `[net]`.
pub fn net_budget(key: &str) -> f64 {
    let text = std::fs::read_to_string(BUDGETS).expect("budgets.toml");
    let mut in_net = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_net = line == "[net]";
            continue;
        }
        if in_net
            && let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            let v = v.split('#').next().unwrap().trim();
            return v.parse().expect("numeric budget");
        }
    }
    panic!("budgets.toml has no [net] {key}");
}

pub struct Match {
    pub map: &'static str,
    pub bots: usize,
    pub seconds: u64,
    pub loss: f64,
    pub one_way_ms: (u64, u64),
    pub behaviours: Vec<Behaviour>,
    pub seed: u64,
    /// Preset per bot (cycled); empty = the zone's default.
    pub builds: Vec<Option<String>>,
    /// Team per bot (cycled); empty = let the zone balance.
    pub teams: Vec<u8>,
    /// Teams whose bots counter-pick (empty: nobody).
    pub counter_pick_teams: Vec<u8>,
    pub report_every: Duration,
    /// The zone lets squads in and lends these builds as recruits (COMPANIONS.md 3.2).
    pub squads: bool,
    pub recruits: Vec<String>,
}

impl Match {
    pub fn simple(
        bots: usize,
        seconds: u64,
        loss: f64,
        one_way_ms: (u64, u64),
        seed: u64,
    ) -> Match {
        Match {
            map: TEST_ROOM,
            bots,
            seconds,
            loss,
            one_way_ms,
            behaviours: vec![Behaviour::Wander],
            seed,
            builds: Vec::new(),
            teams: Vec::new(),
            counter_pick_teams: Vec::new(),
            report_every: Duration::from_secs(5),
            squads: false,
            recruits: Vec::new(),
        }
    }
}

pub struct Outcome {
    pub server: ZoneReport,
    pub bots: Vec<BotReport>,
    /// One report per report window, in order.
    pub windows: Vec<ZoneReport>,
    /// What the zone's socket put on the simulated wire, and how much of it the wire lost:
    /// UDP datagrams, the snapshots and QUIC's own.
    pub wire_sent: u64,
    pub wire_lost: u64,
}

/// The zone's side of a simulated match, as the harness reads it afterwards.
pub struct ZoneSide {
    pub cert: CertificateDer<'static>,
    pub bsp: Arc<Bsp>,
    report: Arc<Mutex<Option<ZoneReport>>>,
    pub windows: Arc<Mutex<Vec<ZoneReport>>>,
    socket: Arc<Mutex<Option<Arc<TurmoilSocket>>>>,
}

/// The simulated network of a match.
pub fn network(m: &Match) -> turmoil::Sim<'static> {
    turmoil::Builder::new()
        .simulation_duration(Duration::from_secs(m.seconds + 30))
        .min_message_latency(Duration::from_millis(m.one_way_ms.0))
        .max_message_latency(Duration::from_millis(m.one_way_ms.1))
        .tick_duration(Duration::from_millis(1))
        .udp_capacity(1024)
        .rng_seed(m.seed)
        .build()
}

/// A zone on the host `server` of the simulated network, for the match's seconds and two.
pub fn zone(sim: &mut turmoil::Sim<'static>, m: &Match) -> ZoneSide {
    zone_of(sim, m, |_, _| {})
}

/// The same, but for what `change` does to its world and to how it is run.
pub fn zone_of(
    sim: &mut turmoil::Sim<'static>,
    m: &Match,
    change: impl Fn(&mut ZoneWorld, &mut ZoneConfig) + Clone + Send + 'static,
) -> ZoneSide {
    // `GM_TRACE=gm_net::client=debug` prints every unexplained correction.
    if let Ok(filter) = std::env::var("GM_TRACE") {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_test_writer()
            .try_init();
    }
    let identity = Identity::generate(&["server"]).unwrap();
    let bsp = Arc::new(Bsp::load(Path::new(m.map)).expect("map built"));
    let world_bytes = std::fs::read(m.map).unwrap();
    let name = Path::new(m.map)
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let hash = gm_net::transport::fnv1a64(&world_bytes);
    let geometry = bsp.clone();
    let side = ZoneSide {
        cert: identity.cert.clone(),
        bsp,
        report: Arc::default(),
        windows: Arc::default(),
        socket: Arc::default(),
    };
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let ticks = m.seconds * TickRate::COMBAT.hz() as u64 + TickRate::COMBAT.hz() as u64 * 2;
    let (report, windows, socket) = (
        side.report.clone(),
        side.windows.clone(),
        side.socket.clone(),
    );
    let (loss, seed, report_every, squads) = (m.loss, m.seed, m.report_every, m.squads);
    let recruits = m.recruits.clone();
    sim.host("server", move || {
        let identity = identity.clone();
        let mut world = ZoneWorld::from_bsp((*geometry).clone(), &name, hash);
        let change = change.clone();
        let (report, windows, socket) = (report.clone(), windows.clone(), socket.clone());
        let content = content.clone();
        let recruits = recruits.clone();
        async move {
            let wire = TurmoilSocket::bind(("0.0.0.0", PORT), loss, seed ^ 0x5eed).await?;
            *socket.lock().unwrap() = Some(wire.clone());
            let endpoint = Endpoint::new_with_abstract_socket(
                EndpointConfig::default(),
                Some(server_config(&identity)?),
                wire,
                Arc::new(TokioRuntime),
            )?;
            let (tx, mut rx) = tokio::sync::watch::channel(ZoneReport::default());
            let recorder = tokio::spawn(async move {
                while rx.changed().await.is_ok() {
                    windows.lock().unwrap().push(rx.borrow().clone());
                }
            });
            let mut cfg = ZoneConfig {
                friendly: false,
                rate: TickRate::COMBAT,
                open: true,
                seed,
                max_players: 64,
                report_every,
                max_ticks: Some(ticks),
                looks: Default::default(),
                report_tx: Some(tx),
                content,
                default_build: "blade".into(),
                hub: None,
                // A map that posts creatures is a wild zone, as the binary decides it.
                wild: !world.creature_posts.is_empty(),
                peace_for_unbound: false,
                squads,
                recruits,
                lend_in: Vec::new(),
                lend_after: Vec::new(),
                lend_most: None,
                arrive_at_entry: false,
                arrive_at: Vec::new(),
                sky: Default::default(),
                sky_probe: false,
                replay: None,
                gear_after_fight: gm_server::GEAR_AFTER_FIGHT,
                gm_names: Vec::new(),
                keeper_looks: Vec::new(),
                tuning_file: None,
                raid_empty: None,
                build_patience: gm_server::HUB_PATIENCE,
            };
            change(&mut world, &mut cfg);
            let world = Arc::new(world);
            let done = gm_server::run(cfg, world, endpoint, std::future::pending()).await?;
            recorder.abort();
            *report.lock().unwrap() = Some(done);
            Ok(())
        }
    });
    side
}

/// A client's endpoint on its own simulated host, which trusts the zone.
pub async fn client_endpoint(
    cert: CertificateDer<'static>,
    loss: f64,
    seed: u64,
) -> Result<Endpoint, Box<dyn std::error::Error>> {
    let socket = TurmoilSocket::bind(("0.0.0.0", 0), loss, seed ^ 0xb07).await?;
    let mut endpoint = Endpoint::new_with_abstract_socket(
        EndpointConfig::default(),
        None,
        socket,
        Arc::new(TokioRuntime),
    )?;
    endpoint.set_default_client_config(client_config(&[cert])?);
    Ok(endpoint)
}

/// Where the zone listens.
pub fn zone_addr(sim: &turmoil::Sim<'static>) -> SocketAddr {
    let ip: IpAddr = sim.lookup("server");
    SocketAddr::new(ip, PORT)
}

pub fn play(m: Match) -> Outcome {
    play_at(m, 1.0, |_, _| {}, |_, _| {})
}

/// The same in a zone at `pace` (GM.md 2): the match's seconds, and the time between two
/// joins, are the game's. `change` is `zone_of`'s; `also` puts others on the network.
pub fn play_at(
    m: Match,
    pace: f32,
    change: impl Fn(&mut ZoneWorld, &mut ZoneConfig) + Clone + Send + 'static,
    also: impl FnOnce(&mut turmoil::Sim<'static>, &ZoneSide),
) -> Outcome {
    let mut sim = network(&m);
    let side = zone_of(&mut sim, &m, change);
    also(&mut sim, &side);
    let wall = move |game: Duration| game.div_f64(pace as f64);
    let bot_reports: Arc<Mutex<Vec<BotReport>>> = Arc::new(Mutex::new(Vec::new()));
    let server_addr = zone_addr(&sim);
    for i in 0..m.bots {
        let name = format!("bot{i:02}");
        let cert = side.cert.clone();
        let world = side.bsp.clone();
        let reports = bot_reports.clone();
        let behaviour = m.behaviours[i % m.behaviours.len()];
        let build = if m.builds.is_empty() {
            None
        } else {
            m.builds[i % m.builds.len()].clone()
        };
        let team = if m.teams.is_empty() {
            0
        } else {
            m.teams[i % m.teams.len()]
        };
        let counter_pick = m.counter_pick_teams.contains(&team);
        let loss = m.loss;
        let seed = m.seed * 1000 + i as u64;
        let secs = m.seconds;
        sim.client(name.clone(), async move {
            // Stagger joins over the first second so the zone sees a realistic trickle.
            tokio::time::sleep(wall(Duration::from_millis(50 * i as u64))).await;
            let endpoint = client_endpoint(cert, loss, seed).await?;
            let cfg = BotConfig {
                name,
                seed,
                behaviour,
                rate: TickRate::COMBAT,
                run_ticks: 0,
                build,
                team,
                counter_pick,
                travel_to: None,
                travel_after_ticks: 0,
                stall_tile: None,
                aim: Default::default(),
                report_after_ticks: 0,
                say: None,
                social: Default::default(),
            };
            let report = run_bot(
                &endpoint,
                server_addr,
                cfg,
                world,
                tokio::time::sleep(wall(Duration::from_secs(secs))),
            )
            .await?;
            reports.lock().unwrap().push(report);
            Ok(())
        });
    }

    sim.run().expect("simulation completes");
    // Let the server host finish its last ticks.
    let server = loop {
        if let Some(r) = side.report.lock().unwrap().clone() {
            break r;
        }
        sim.step().expect("server finishes");
    };
    let bots = std::mem::take(&mut *bot_reports.lock().unwrap());
    let windows = std::mem::take(&mut *side.windows.lock().unwrap());
    let wire = side.socket.lock().unwrap().take();
    let wire = wire.expect("the zone's socket");
    Outcome {
        server,
        bots,
        windows,
        wire_sent: wire.sent.load(Ordering::Relaxed),
        wire_lost: wire.dropped.load(Ordering::Relaxed),
    }
}

pub fn summarize(o: &Outcome) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "server: ticks {} joins {} executed {} starved {} dropped {} oversize {} sendfail {} hits melee {} proj {} area {} dot {} parries {} kills {} team_kills {:?} tx/player/s {:.0} rx/player/s {:.0} (max {:.0}/{:.0})\n",
        o.server.tick, o.server.joins, o.server.executed_frames, o.server.starved_ticks,
        o.server.dropped_frames, o.server.oversize_drops, o.server.send_failures,
        o.server.hits_melee, o.server.hits_projectile, o.server.hits_area, o.server.hits_dot,
        o.server.parries, o.server.kills, o.server.team_kills,
        o.server.tx_bytes_per_player_s, o.server.rx_bytes_per_player_s,
        o.server.max_tx_bytes_per_player_s, o.server.max_rx_bytes_per_player_s
    ));
    let arrived: u64 = o.bots.iter().map(|b| b.snapshots_arrived).sum();
    s.push_str(&format!(
        "snapshots: built {} left {} arrived {} | the zone's wire: {} datagrams, {} lost\n",
        o.server.snapshots_built, o.server.snapshots_left, arrived, o.wire_sent, o.wire_lost
    ));
    for b in &o.bots {
        s.push_str(&format!(
            "{}: team {} build {} ticks {} secs {:.1} snaps {} (arrived {} late {}) gaps {} maxgap {} corrections {} (unexplained {}) maxcorr {:.1} unknown {} decode_err {} tx {:.0} B/s rx {:.0} B/s rtt {:.0} ms hp {} kills {} deaths {} respecs {} others_max {}\n",
            b.name, b.team, b.final_build, b.ticks, b.secs, b.client.snapshots, b.snapshots_arrived, b.client.stale_snapshots, b.client.gaps, b.client.max_gap,
            b.client.corrections, b.client.corrections_unexplained, b.client.max_correction, b.client.unknown_baseline,
            b.client.decode_errors, b.tx_bytes_per_s(), b.rx_bytes_per_s(), b.rtt_ms,
            b.final_health, b.own_kills, b.own_deaths, b.respecs, b.others_seen_max
        ));
    }
    s
}
