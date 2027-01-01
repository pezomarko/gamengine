//! One bot: connect, handshake, receive the content, then a fixed-step loop of predicted
//! inputs and snapshots.

use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use gm_core::build::Sheet;
use gm_core::sim::Input;
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_net::PROTOCOL_VERSION;
use gm_net::client::{ClientState, ClientStats, RenderEntity};
use gm_net::control::ControlError;
use gm_net::control::WebAddr;
use gm_net::control::{self, BodyKind, BuildChoice, EncounterState, FromClient, FromZone};
use gm_net::link::{Link, LinkError, SendHalf, web_connect};
use gm_net::transport::{SERVER_NAME, web_transport_config};
use gm_words::{W, w};
use tokio::time::Instant;
use tracing::{debug, info};

use crate::brain::{Behaviour, Brain, View, counter_pick, dominant_enemy_aspects};
use crate::journey::Newcomer;
use crate::lure::Lure;
use crate::raid::{Raid, flood};
use crate::stroll::Stroll;
use crate::walk::{Walker, Wanderer, Way};
use crate::world::{Grid, World, land_grid};

/// Counter-picking bots look at the enemy every this many seconds (after the first look).
pub const COUNTER_PICK_PERIOD_S: u32 = 10;

#[derive(Clone, Debug)]
pub struct BotConfig {
    pub name: String,
    pub seed: u64,
    pub behaviour: Behaviour,
    pub rate: TickRate,
    /// Stop after this many client ticks (0 = run until `shutdown`).
    pub run_ticks: u32,
    /// Preset build to ask for (`None`: the zone's default).
    pub build: Option<String>,
    /// Team to ask for (0 = let the zone balance).
    pub team: u8,
    /// Re-spec to the preset that counters the enemy's aspects (MATRIX.md 11).
    pub counter_pick: bool,
    /// Ask to travel to this zone after `travel_after_ticks` (hub flows only).
    pub travel_to: Option<String>,
    pub travel_after_ticks: u32,
    /// Walk to this tile of the map's market (counted across its grids) and open a stall
    /// there, or on the next free one (ECONOMY.md 7).
    pub stall_tile: Option<u32>,
    /// How the view moves (ANTICHEAT.md 10): the brain's wish at once, a hand, or a cheat.
    pub aim: crate::aim::AimModel,
    /// Report the first enemy seen after this many ticks (0 = never; ANTICHEAT.md 5).
    pub report_after_ticks: u32,
    /// Say this line in the zone's chat every so many seconds, at the zone's own tick
    /// rate (CLIENT.md 5).
    pub say: Option<(String, f32)>,
    /// What the bot does about other people (PARTY.md 9).
    pub social: Social,
}

/// A bot as a person among people: it can ask somebody into a party, join whoever asks
/// it, trade with whoever asks, and answer what is said to it.
#[derive(Clone, Debug, Default)]
pub struct Social {
    /// Ask the character of this name into a party, again every few seconds until the
    /// zone says the two are in one.
    pub invite: Option<String>,
    /// Join whoever invites, ask back whoever asks to trade, answer a party's line with
    /// a line and a whisper with a whisper.
    pub sociable: bool,
    /// Where the trades the zone says the hub opened are handed to (the bot's hub
    /// session sits elsewhere: `hub_flow`).
    pub trades: Option<tokio::sync::mpsc::UnboundedSender<i64>>,
}

/// Why the bot loop ended.
#[derive(Clone, Debug)]
pub enum BotExit {
    Done,
    /// The zone handed over a ticket for another zone.
    Travel(Box<gm_hub_proto::protocol::ZoneTicket>),
}

#[derive(Clone, Debug, Default)]
pub struct BotReport {
    pub name: String,
    pub entity: EntityId,
    pub team: u8,
    pub ticks: u32,
    pub secs: f64,
    pub client: ClientStats,
    pub udp_tx_bytes: u64,
    pub udp_rx_bytes: u64,
    /// Snapshots that reached this end, by QUIC's own count of frames: every one of them is
    /// in `client`'s counters, shown or overtaken by a newer one.
    pub snapshots_arrived: u64,
    pub rtt_ms: f64,
    pub kills_seen: u32,
    pub deaths_seen: u32,
    pub own_kills: u32,
    pub own_deaths: u32,
    pub final_health: i32,
    pub send_failures: u64,
    pub others_seen_max: usize,
    /// Re-specs requested and the build the bot ended with.
    pub respecs: u32,
    pub final_build: String,
    /// Avatar models the zone announced (MODELS.md 7): the most distinct ids worn at once,
    /// the own one at the end, the revocations heard, and whether anybody was still
    /// announced wearing a revoked model afterwards.
    pub models_seen: usize,
    pub own_model: Option<[u8; 32]>,
    pub revocations: u32,
    pub revoked_still_worn: bool,
    /// The most players the zone listed at once (roster and joins minus leaves).
    pub roster: usize,
    /// The bot opened a stall; and the stalls the zone showed when it left.
    pub stall_opened: bool,
    pub stalls_seen: usize,
    /// Ground covered, in world units (a bot that never moves is stuck).
    pub travelled: f32,
    /// Where the zone put the body down when it came (its first snapshot: the position and
    /// the yaw the client is placed with), and where it stood and faced when it left, as its
    /// prediction had it (docs/WORLD.md 5: a return to land stands where it left).
    pub arrived: Option<([f32; 3], f32)>,
    pub left: Option<([f32; 3], f32)>,
    /// A raid leader's run (COMPANIONS.md 14): the most companions it commanded at once,
    /// how many of them were hired rather than lent, the orders it gave and the ones the
    /// zone refused, the encounters it was told were cleared (name, seconds) and reset,
    /// what a kill gave it, the trials judged on it (key, passed, why not), and whether it
    /// finished the map.
    /// The party as the zone last said it (the hub's word), and the lines heard through
    /// the hub: channel, from whom, what.
    pub party: Vec<String>,
    pub lines: Vec<(u8, String, String)>,
    pub squad_max: usize,
    pub squad_hired: usize,
    pub orders: u32,
    pub orders_refused: u32,
    pub cleared: Vec<(String, u32)>,
    pub resets: u32,
    pub loot: Vec<String>,
    pub coin: u32,
    pub trials: Vec<(String, bool, String)>,
    /// Every verdict as the zone told it in facts (`FromZone::TrialResult`), and what
    /// its passes opened (`FromZone::Unlocked`: stage, cell, ability), in the order told.
    pub results: Vec<gm_net::control::TrialResult>,
    pub unlocked: Vec<(String, u8, Option<u16>)>,
    /// Every word of the zone's about the own part (`FromZone::Part`), in the order told:
    /// the live measure while a trial asks for one, `None` when the fight is over.
    pub parts: Vec<Option<gm_net::control::TakingPart>>,
    /// The shut rooms it stood at the edge of (START.md 5, "In order"), by place, each
    /// once; and every word of the zone's about creatures on their way back.
    pub held_at: Vec<String>,
    pub returning: Vec<Option<gm_net::control::Returning>>,
    /// What one that ran from its fight saw (`Behaviour::Lure`).
    pub lure: Option<crate::lure::LureReport>,
    pub raid_done: bool,
    /// The zone took this bot's report (ANTICHEAT.md 5).
    pub report_accepted: bool,
    /// Chat lines heard, the first 32 of them: the speaker's entity (0 = the zone) and
    /// the text.
    pub heard: Vec<(u32, String)>,
    /// The zone kicked the bot: why.
    pub kicked: Option<String>,
    /// Bodies the zone announced as creatures, and the most seen with their health.
    pub creatures_announced: usize,
    pub creature_health_seen: usize,
    /// The state of every door and chest of the map as it left (START.md 5, "Doors").
    pub fixtures: Vec<u8>,
    /// A newcomer's stages in this zone (`Behaviour::Journey`).
    pub journey: Option<crate::journey::JourneyReport>,
    /// A walk along a way of a land (`Behaviour::Walk`).
    pub walk: Option<WalkReport>,
    /// A wanderer on land: the headings it refused for their ground, and the turns it made
    /// for somebody in the way.
    pub wander_refused: u32,
    pub wander_stood: u32,
    /// What the zone handed it or asked of it that a walk across the land never brings: a
    /// travel ticket, a travel refused, a scene, a kick (scripts/check-world-walk.sh: no
    /// travel card, no handoff, no prompt), each in a few words, in the order it came.
    pub asked: Vec<String>,
}

/// How a walk along a way went (docs/WORLD.md 5).
#[derive(Clone, Debug, Default)]
pub struct WalkReport {
    /// Which of the land's ways (its place in their list), how long it is, and how far along
    /// it the body came on its first leg.
    pub way: usize,
    pub length: f32,
    pub progress: f32,
    /// It reached the way's end, and how many ends it reached.
    pub done: bool,
    pub ends: u32,
    /// Seconds from setting out to the first end; the slowest half second along the way
    /// before it, from the walk's second second on, in units a second.
    pub secs: f32,
    pub slowest: f32,
    /// The farthest it was from the way's line.
    pub off: f32,
    /// Where it stood when the run ended, and how far that is from the end of the way as it
    /// walked it last (a walk's end; a patrol's turning point).
    pub end: [f32; 3],
    pub to_end: f32,
    /// The least ground it covered in any five seconds on its first leg (its own steps, a
    /// correction not counted), units, and how far along the way that stretch began.
    pub ground_5s: f32,
    pub ground_5s_along: f32,
    /// The same in any one second: a stop of two seconds still covers half of five seconds'
    /// running (review RV16, finding 1).
    pub ground_1s: f32,
    pub ground_1s_along: f32,
    /// The longest it waited for a snapshot on its first leg, by the wall, in milliseconds:
    /// the prediction steps on the bot's own clock, so a zone that stands still shows
    /// here and not in the ground covered.
    pub snapshot_wait_ms: f32,
    /// The zone a player would be told he is in (`walk::zone_said`), read every quarter of
    /// a second of its first leg: each zone it was told, with the second it was told it.
    pub zones: Vec<(f32, String)>,
    /// How fast its body runs, units a second (its sheet's: (280 + 2 agility) times its
    /// frame's mobility, and what it wears): what a stall is measured against.
    pub run_speed: f32,
}

impl BotReport {
    pub fn tx_bytes_per_s(&self) -> f64 {
        self.udp_tx_bytes as f64 / self.secs.max(1e-3)
    }

    pub fn rx_bytes_per_s(&self) -> f64 {
        self.udp_rx_bytes as f64 / self.secs.max(1e-3)
    }
}

/// Connect to `server` through `endpoint` (which must trust the zone's certificate) and play.
pub async fn run_bot(
    endpoint: &quinn::Endpoint,
    server: SocketAddr,
    cfg: BotConfig,
    world: impl Into<World>,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<BotReport> {
    let world: World = world.into();
    let (report, _, _) = run_bot_with_token(
        endpoint,
        server,
        cfg,
        Vec::new(),
        move |_| Ok(world.clone()),
        shutdown,
    )
    .await?;
    Ok(report)
}

/// Like [`run_bot`] with a hub token; the map is loaded by name from `Welcome` through
/// `load_map`. Returns the report, why the loop ended and the map name.
pub async fn run_bot_with_token<W: Into<World>>(
    endpoint: &quinn::Endpoint,
    server: SocketAddr,
    cfg: BotConfig,
    token: Vec<u8>,
    load_map: impl Fn(&str) -> anyhow::Result<W>,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<(BotReport, BotExit, String)> {
    let conn = endpoint.connect(server, SERVER_NAME)?.await?;
    run_bot_on_link(Link::Quic(conn), cfg, token, load_map, shutdown).await
}

/// The same bot through a zone's WebTransport listener (WEB.md 7): what a browser's
/// session carries, without a browser.
pub async fn run_bot_web<W: Into<World>>(
    web: &WebAddr,
    cfg: BotConfig,
    token: Vec<u8>,
    load_map: impl Fn(&str) -> anyhow::Result<W>,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<(BotReport, BotExit, String)> {
    let (endpoint, conn) = web_connect(web, web_transport_config()).await?;
    let result = run_bot_on_link(conn, cfg, token, load_map, shutdown).await;
    endpoint.wait_idle().await;
    result
}

/// The bot on an established connection of either transport.
pub async fn run_bot_on_link<W: Into<World>>(
    conn: Link,
    cfg: BotConfig,
    token: Vec<u8>,
    load_map: impl Fn(&str) -> anyhow::Result<W>,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<(BotReport, BotExit, String)> {
    let mut run = BotRun::join(conn, cfg, token, load_map).await?;
    let mut shutdown = std::pin::pin!(shutdown);
    loop {
        let sleep = tokio::time::sleep_until(run.next);
        let wake = tokio::select! {
            _ = &mut shutdown => Wake::Stop,
            _ = sleep => Wake::Tick,
            dg = run.conn.read_datagram() => Wake::Datagram(dg),
            msg = run.recv.recv() => Wake::Message(msg),
        };
        let flow = match wake {
            Wake::Stop => Flow::Stop,
            Wake::Tick => run.tick().await,
            Wake::Datagram(dg) => run.on_datagram(dg),
            Wake::Message(msg) => run.on_message(msg).await,
        };
        if flow == Flow::Stop {
            break;
        }
    }
    Ok(run.finish().await)
}

/// What woke the loop. (`FromZone::Worn` carries the weapon's techniques since BODIES.md
/// 3.8: a few hundred bytes on a message a bot sees once a wear; not worth a box.)
#[allow(clippy::large_enum_variant)]
enum Wake {
    Stop,
    Tick,
    Datagram(Result<Bytes, LinkError>),
    Message(Result<Option<FromZone>, ControlError>),
}

/// Whether the loop goes on after what it handled.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Go,
    Stop,
}

/// A bot's run in one zone: everything the loop carries from one wake to the next.
struct BotRun {
    conn: Link,
    cfg: BotConfig,
    send: SendHalf,
    recv: control::Reader,
    entity: EntityId,
    rate: TickRate,
    map_name: String,
    world: World,
    exit: BotExit,
    pack: gm_core::build::ContentPack,
    team: u8,
    /// What the body wears, as its kit reads it (GEAR.md 2): the sheet is built from the
    /// build and this, as the zone's was.
    worn: gm_core::build::Worn,
    /// What it says and how often, in this zone's ticks.
    say: Option<(String, u32)>,
    current_build: String,
    client: ClientState,
    /// The zone has said the states of the map's doors and chests.
    fixtures_told: bool,
    brain: Brain,
    aimer: crate::aim::Aimer,
    reported: bool,
    /// A raid leader thinks with `gm_ai` instead: the nav grid is flooded here, once.
    raid: Option<Raid>,
    /// One that runs from its fight: beside the raid, from its first word of its journey on.
    lure: Option<Lure>,
    /// The places of the rooms shut to it, in the order of the prediction's walls; and the
    /// ticks it has stood before one of them on end.
    wards: Vec<String>,
    held: u32,
    /// The tick the raid was finished at: the loop runs two seconds more, for the last
    /// kill's loot and verdicts to arrive.
    raid_done_at: Option<u32>,
    /// A newcomer thinks for itself, a dungeon's raid in it (`journey.rs`).
    newcomer: Option<Newcomer>,
    /// The market's tiles; a vendor walks to its tile, a taken tile sends it to the next.
    tiles: Vec<glam::Vec3>,
    stall_tile: Option<u32>,
    /// A vendor's way to its tile: it may arrive with houses between (the town's Yard), by
    /// a map's grid or a land's tiles.
    way: Option<(Grid, gm_ai::Navigator)>,
    /// A stroller's legs.
    stroll: Option<Stroll>,
    /// On land: a walker's way (taken at its first place), and a wanderer's legs; the walk's
    /// progress every tick of its first leg.
    walker: Option<(usize, Walker)>,
    walk_trail: Vec<f32>,
    walk_secs: Option<f32>,
    /// The ground it had covered at each tick of its first leg (beside `walk_trail`); the
    /// zone it was told it is in, and each one with its second; the tick a leg was done.
    walk_ground: Vec<f32>,
    /// When the last snapshot came, and the longest wait between two while it walked.
    snapshot_at: Option<Instant>,
    snapshot_wait: Duration,
    zone_said: String,
    zone_trail: Vec<(f32, String)>,
    leg_done_at: Option<u32>,
    wanderer: Option<Wanderer>,
    /// Where the stalls of the market stand, by id (the roster at the join, then each one
    /// opened or closed): a vendor whose stall stands from before walks to it, and one
    /// without a stall yet walks to the first tile nobody stands on, not to the first tile
    /// (2026-10-14, the director: "merchants are all trying to get to first slot and not
    /// their own"). Two tiles are the same spot within half the grid's pitch (`near`).
    stall_spots: std::collections::HashMap<i64, glam::Vec3>,
    near: f32,
    /// The tick of the last stall request, and whether the zone has answered it.
    stall_asked: Option<u32>,
    stall_answered: bool,
    stalls_seen: std::collections::HashSet<i64>,
    /// Who is here and what they wear, as the zone announces it.
    wearing: std::collections::HashMap<u32, Option<[u8; 32]>>,
    revoked: Vec<[u8; 32]>,
    own_model: Option<[u8; 32]>,
    next_pick: u32,
    report: BotReport,
    start: Instant,
    period: Duration,
    next: Instant,
    ticks: u32,
}

impl BotRun {
    /// The handshake: `Hello`, `Welcome`, `Content`; the map loaded; the brain, the aim and
    /// the market's tiles made ready.
    async fn join<W: Into<World>>(
        conn: Link,
        cfg: BotConfig,
        token: Vec<u8>,
        load_map: impl Fn(&str) -> anyhow::Result<W>,
    ) -> anyhow::Result<BotRun> {
        let (mut send, recv) = conn.open_bi().await?;
        let mut recv = control::Reader::new(recv);
        control::send(
            &mut send,
            &FromClient::Hello {
                version: PROTOCOL_VERSION as u16,
                name: cfg.name.clone(),
                token,
                build: cfg.build.clone().map(BuildChoice::Preset),
                team: cfg.team,
            },
        )
        .await?;
        let welcome = recv
            .recv()
            .await?
            .ok_or_else(|| anyhow::anyhow!("server closed before Welcome"))?;
        let (entity, hz, map_name) = match welcome {
            FromZone::Welcome {
                entity, hz, map, ..
            } => (entity, hz, map),
            FromZone::Reject(reason) => anyhow::bail!("rejected: {reason}"),
            other => anyhow::bail!("unexpected handshake message {other:?}"),
        };
        let world: World = load_map(&map_name)?.into();
        // On land a bot walks, wanders, strolls, keeps a stall, plays a newcomer's journey or
        // fights where it stands: what thinks with a map's rooms needs a map (docs/WORLD.md 7:
        // minds on land are navigation's). A keeper of a stall (`stall_tile`) walks to the
        // land's market by its tiles as on a map, and does not stroll; a stroller walks legs
        // about where it arrived by the same tiles; a newcomer plays the land's places and
        // walks its tiles (docs/WORLD.md 16, "The journey on land").
        let on_map = matches!(world, World::Map(_));
        if !on_map
            && matches!(
                cfg.behaviour,
                Behaviour::Raid
                    | Behaviour::Dash
                    | Behaviour::First
                    | Behaviour::Stands
                    | Behaviour::Sips
                    | Behaviour::Lure
            )
        {
            anyhow::bail!(
                "{:?} needs a map: on land a bot walks or wanders",
                cfg.behaviour
            );
        }
        if on_map && cfg.behaviour == Behaviour::Walk {
            anyhow::bail!("a walk is along a land's ways: it needs --land");
        }
        let map = world.map();
        let content = recv
            .recv()
            .await?
            .ok_or_else(|| anyhow::anyhow!("server closed before Content"))?;
        let (pack, own, team, worn) = match content {
            FromZone::Content {
                pack,
                own,
                team,
                worn,
                ..
            } => (pack, own, team, worn),
            other => anyhow::bail!("expected Content, got {other:?}"),
        };
        let rate = TickRate::new(hz as u32);
        let new = matches!(
            cfg.behaviour,
            Behaviour::Journey | Behaviour::Home | Behaviour::Test | Behaviour::Yard
        );
        let newcomer = new.then(|| {
            let mut n = Newcomer::new(&world, &map_name, &pack, worn.locked, cfg.seed, rate.hz());
            if let Some(to) = &cfg.travel_to {
                n.walk_to_door(&world, to);
            }
            n.tester = (cfg.behaviour == Behaviour::Test).then(Default::default);
            if cfg.behaviour == Behaviour::Yard {
                n.pass_the_rack();
            }
            n.stays = cfg.behaviour == Behaviour::Home;
            // (One with nothing left to do here is gone before its first snapshot.)
            n.report.came_as = crate::tester::word_of(&own);
            n.report.left_as.clone_from(&n.report.came_as);
            n
        });
        info!(name = %cfg.name, entity, hz, team, "bot joined");
        let say = cfg
            .say
            .as_ref()
            .map(|(line, secs)| (line.clone(), ((secs * hz as f32).round() as u32).max(1)));
        let current_build = build_name(&pack, &own);
        let mut client =
            ClientState::new(entity, rate, Sheet::wearing(own, worn.clone(), &pack, team));
        // The map's doors and chests (START.md 5, "Doors"): the prediction's walls, and the
        // raider's errands; the zone says their states.
        if let Some(map) = map {
            let placed = gm_bsp::fixtures::placed(&map.fixtures(), &pack.fixtures);
            client.set_fixtures(gm_core::fixture::Fixtures::new(placed, &pack.fixtures));
        }
        let mut brain = Brain::new(cfg.seed, cfg.behaviour);
        brain.hz = rate.hz();
        let aimer = crate::aim::Aimer::new(cfg.aim, cfg.seed);
        let raid = match (cfg.behaviour, map) {
            (Behaviour::Raid | Behaviour::Lure, Some(map)) => {
                Some(Raid::new(map, &pack.fixtures, cfg.seed))
            }
            (
                Behaviour::Dash | Behaviour::First | Behaviour::Stands | Behaviour::Sips,
                Some(map),
            ) => {
                // The fights of this map's journey, by the pack's word.
                let mut fights = pack.stages.iter().filter_map(|s| {
                    let trial = pack.trials.iter().find(|t| t.key == s.trial)?;
                    let fought = trial.map == map_name && !trial.encounter.is_empty();
                    fought.then_some(trial.encounter.as_str())
                });
                let one = match cfg.behaviour {
                    Behaviour::Dash => fights.next_back(),
                    _ => fights.next(),
                };
                let mut raid = Raid::of(map, &pack.fixtures, cfg.seed, one);
                if matches!(cfg.behaviour, Behaviour::Stands | Behaviour::Sips) {
                    // (It orders its squad in: that is no part of a fight, and a squad left
                    // to itself waits for its commander's first blow, COMPANIONS.md 9.2.)
                    (raid.fights, raid.stands) = (false, true);
                    if cfg.behaviour == Behaviour::Sips {
                        // (But one who is to drink has to be hurt first: it goes in alone.)
                        (raid.manner, raid.silent) = (gm_ai::Manner::Sips, true);
                    }
                }
                Some(raid)
            }
            _ => None,
        };
        let tiles: Vec<glam::Vec3> = market_of(&world)
            .iter()
            .flat_map(|g| {
                (0..g.rows).flat_map(move |row| {
                    (0..g.cols).filter_map(move |col| g.centre(g.base_x + col, g.base_y + row))
                })
            })
            // (On a land a tile is where a body standing on its ground is: the City's grid
            // lies 40 units under the Great Market's paving, out of a way's reach.)
            .map(|t| match world.land() {
                Some(land) => land.world.ground_at(t.x, t.y).map_or(t, |g| {
                    t.with_z(g.height - gm_core::trace::Hull::Player.mins().z)
                }),
                None => t,
            })
            .collect();
        // (A land's market named by a point is counted from its tile nearest that point.)
        let from = world
            .land()
            .and_then(|land| land.market)
            .and_then(|at| nearest_tile(&tiles, at))
            .unwrap_or(0);
        let stall_tile = cfg
            .stall_tile
            .filter(|_| !tiles.is_empty())
            .map(|t| (from + t) % tiles.len() as u32);
        let strolls = cfg.behaviour == Behaviour::Stroll && stall_tile.is_none();
        let stroll = strolls.then(|| match &world {
            World::Map(map) => Stroll::new(map, &pack, cfg.seed),
            World::Land(land) => Stroll::on_land(land, &pack, cfg.seed),
        });
        let way = stall_tile.map(|_| {
            let grid = match &world {
                World::Map(map) => Grid::Map(flood(map, &pack.fixtures)),
                World::Land(land) => Grid::Land(Box::new(land_grid(land))),
            };
            (grid, Default::default())
        });
        let wanderer = world
            .land()
            .filter(|_| cfg.behaviour == Behaviour::Wander)
            .map(|land| Wanderer::new(cfg.seed, land.leash, land.pace));
        let near = tiles
            .get(1)
            .map_or(32.0, |t| (*t - tiles[0]).truncate().length() * 0.5);
        if let Some(t) = stall_tile {
            let tile = tiles[t as usize % tiles.len()];
            brain.goal = Some(tile);
            info!(name = %cfg.name, tile = t, x = tile.x, y = tile.y, "keeper's tile");
        }
        let report = BotReport {
            name: cfg.name.clone(),
            entity,
            team,
            ..Default::default()
        };
        let start = Instant::now();
        Ok(BotRun {
            conn,
            send,
            recv,
            entity,
            rate,
            map_name,
            world,
            exit: BotExit::Done,
            pack,
            team,
            worn,
            say,
            current_build,
            client,
            fixtures_told: false,
            brain,
            aimer,
            reported: false,
            raid,
            lure: None,
            wards: Vec::new(),
            held: 0,
            raid_done_at: None,
            newcomer,
            tiles,
            stall_tile,
            way,
            stroll,
            walker: None,
            walk_trail: Vec::new(),
            walk_secs: None,
            walk_ground: Vec::new(),
            snapshot_at: None,
            snapshot_wait: Duration::ZERO,
            zone_said: String::new(),
            zone_trail: Vec::new(),
            leg_done_at: None,
            wanderer,
            stall_spots: Default::default(),
            near,
            stall_asked: None,
            stall_answered: true,
            stalls_seen: Default::default(),
            wearing: Default::default(),
            revoked: Vec::new(),
            own_model: None,
            next_pick: COUNTER_PICK_PERIOD_S * rate.hz(),
            report,
            start,
            period: rate.period(),
            next: start,
            ticks: 0,
            cfg,
        })
    }

    /// One client tick: a thought, the view aimed, what it has to say and ask, the books,
    /// the step and its datagram.
    async fn tick(&mut self) -> Flow {
        self.ticks += 1;
        let t = self.client.render_tick(0.0);
        let others = self.client.others_at(t);
        self.report.others_seen_max = self.report.others_seen_max.max(
            others
                .iter()
                .filter(|e| e.kind == gm_net::snapshot::EntityKind::Player)
                .count(),
        );
        let input = self.think(&others).await;
        // The view goes where this bot's aim model takes it.
        let input = self.aimer.apply(
            input,
            &self.client,
            self.world.collision(),
            self.team,
            &others,
            self.client.tick.wrapping_add(1),
        );
        self.speak(&others).await;
        self.ask().await;
        self.account();
        self.step(t, input);
        if self.cfg.run_ticks != 0 && self.ticks >= self.cfg.run_ticks {
            return Flow::Stop;
        }
        if self
            .raid_done_at
            .is_some_and(|at| self.ticks >= at + 2 * self.rate.hz())
        {
            return Flow::Stop;
        }
        if self.cfg.behaviour == Behaviour::Dash && self.held >= 5 * self.rate.hz() {
            return Flow::Stop;
        }
        // A leg of the world walk leaves two seconds after its end, its last word in.
        if self
            .leg_done_at
            .is_some_and(|at| self.ticks >= at + 2 * self.rate.hz())
        {
            return Flow::Stop;
        }
        if self.newcomer.as_ref().is_some_and(Newcomer::leaves) {
            return self.move_on().await;
        }
        let arrived = self.ticks >= 3 * self.rate.hz();
        if self.cfg.behaviour == Behaviour::Lure && self.lure.is_none() && arrived {
            return Flow::Stop;
        }
        // At a door it asks as a player's `E` does; the ticket ends the run here.
        if let Some(to) = self.lure.as_ref().and_then(Lure::asks)
            && self.ticks.is_multiple_of(3 * self.rate.hz())
        {
            info!(name = %self.cfg.name, %to, "at the door, asking to travel");
            let _ = control::send(&mut self.send, &FromClient::Travel(to.to_string())).await;
        }
        Flow::Go
    }

    /// A newcomer with nothing left to do here asks to travel to where it was told to go
    /// (again every three seconds, should it be refused), or is done.
    async fn move_on(&mut self) -> Flow {
        let Some(to) = &self.cfg.travel_to else {
            return Flow::Stop;
        };
        if self.ticks.is_multiple_of(3 * self.rate.hz()) {
            info!(name = %self.cfg.name, %to, "asking to travel");
            let _ = control::send(&mut self.send, &FromClient::Travel(to.clone())).await;
        }
        Flow::Go
    }

    /// What the body does this tick: the raid leader's mind, or the brain's.
    async fn think(&mut self, others: &[RenderEntity]) -> Input {
        if let Some(newcomer) = self.newcomer.as_mut() {
            let (input, say) =
                newcomer.think(&self.client, others, &self.world, &self.pack, self.team);
            for msg in say {
                self.report.orders += matches!(msg, FromClient::Order { .. }) as u32;
                let _ = control::send(&mut self.send, &msg).await;
            }
            return input;
        }
        if let Some(input) = self.on_land(others) {
            return input;
        }
        let Some(raid) = self.raid.as_mut() else {
            if let (Some((grid, navigator)), Some(goal)) = (self.way.as_mut(), self.brain.goal) {
                let (me, tick) = (self.client.mover.mv.origin, self.client.tick);
                let hz = self.rate.hz();
                let shut = self.client.fixtures().solids_at(self.client.zone_tick());
                let walled = gm_core::fixture::FixtureWorld {
                    base: self.world.collision(),
                    solids: &shut,
                };
                // (A land's tiles are built of the land alone: it has no doors.)
                let steer = grid.walk(self.world.collision(), |nav, _| {
                    navigator.steer(nav, &walled, me, goal, 12.0, tick, hz)
                });
                self.brain.toward = Some(steer.toward);
            }
            // (Before the first snapshot the body is still at the origin.)
            if let Some(stroll) = self.stroll.as_mut()
                && self.client.own_alive
            {
                let (me, tick) = (self.client.mover.mv.origin, self.client.tick);
                let yaw = self.brain.yaw();
                let step = stroll.step(self.world.collision(), me, yaw, tick, self.rate.hz());
                self.brain.stride = Some(step);
            }
            return self.brain.think(&View {
                me: &self.client.mover,
                kit: &self.client.sheet.kit,
                frame: self.client.sheet.build.frame,
                team: self.team,
                alive: self.client.own_alive,
                health: self.client.own_health,
                others,
                tick: self.client.tick.wrapping_add(1),
            });
        };
        self.report.creature_health_seen = self.report.creature_health_seen.max(
            others
                .iter()
                .filter(|e| {
                    e.health.is_some()
                        && matches!(raid.kinds.get(&e.id), Some(BodyKind::Creature { .. }))
                })
                .count(),
        );
        let map = self.world.map().expect("a raid is on a map");
        if self.cfg.behaviour == Behaviour::Lure {
            // (Where nothing is shut to it, or nothing left to fight, it only stands.)
            let Some(lure) = self.lure.as_mut() else {
                return Input::default();
            };
            let own = lure.think(&self.client, others, map, raid);
            self.report.lure = Some(lure.report);
            if let Some(input) = own {
                return input;
            }
        }
        let (input, order) = raid.think(&self.client, others, map, &self.pack, self.team);
        if let Some(order) = order {
            // (A raid also washes: that is a word to the zone, and no order.)
            self.report.orders += matches!(order, FromClient::Order { .. }) as u32;
            let _ = control::send(&mut self.send, &order).await;
        }
        if raid.done() && self.raid_done_at.is_none() {
            info!(name = %self.cfg.name, ticks = self.ticks, "raid done");
            self.raid_done_at = Some(self.ticks);
            self.report.raid_done = true;
        }
        input
    }

    /// On land, a walker's or a wanderer's tick (`None` for anybody else, and before the
    /// body has been put somewhere): it faces the way it goes and runs.
    fn on_land(&mut self, others: &[RenderEntity]) -> Option<Input> {
        let land = self.world.land()?;
        if !matches!(self.cfg.behaviour, Behaviour::Walk | Behaviour::Wander) {
            return None;
        }
        // (Before the first snapshot the body is still at the origin: it stands.)
        if !self.client.own_alive || !self.client.synced() {
            return Some(Input::default());
        }
        let me = self.client.mover.mv.origin;
        let (yaw, forward) = match self.cfg.behaviour {
            Behaviour::Walk => {
                let number = self.entity.saturating_sub(1) as f32;
                if (self.ticks as f32) < number * land.walk_gap * self.rate.hz() as f32 {
                    return Some(Input::default());
                }
                if self.walker.is_none() {
                    // The way that passes nearest to where it was put, from the point of it
                    // nearest to that; a patrol sets out either way, by its seed.
                    let (k, way) = land
                        .ways
                        .iter()
                        .filter_map(|pts| Way::new(pts))
                        .enumerate()
                        .min_by(|a, b| {
                            let d = |w: &Way| w.nearest(me.truncate()).0;
                            d(&a.1).total_cmp(&d(&b.1))
                        })?;
                    let backward = land.patrol && self.cfg.seed % 2 == 1;
                    let mut walker = Walker::new(&way, me, backward, land.patrol, land.lane);
                    if land.leg {
                        walker.from_its_start();
                    }
                    self.walker = Some((k, walker));
                }
                let near: Vec<glam::Vec3> = others
                    .iter()
                    .filter(|e| e.kind == gm_net::snapshot::EntityKind::Player)
                    .map(|e| e.pos)
                    .collect();
                let (_, walker) = self.walker.as_mut()?;
                let step = walker.step(me, &near);
                let hz = self.rate.hz();
                if walker.ends == 0 {
                    // What a player walking here would be told, every quarter second.
                    if self
                        .walk_trail
                        .len()
                        .is_multiple_of((hz as usize / 4).max(1))
                        && let Some(zone) =
                            crate::walk::zone_said(land.world.zones(), me.x, me.y, &self.zone_said)
                        && zone != self.zone_said
                    {
                        self.zone_said = zone.to_string();
                        let secs = self.walk_trail.len() as f32 / hz as f32;
                        self.zone_trail.push((secs, zone.to_string()));
                    }
                    self.walk_trail.push(walker.progress().0);
                    self.walk_ground.push(self.report.travelled);
                } else if self.walk_secs.is_none() {
                    self.walk_secs = Some(self.walk_trail.len() as f32 / hz as f32);
                }
                if land.leg && walker.done() && self.leg_done_at.is_none() {
                    self.leg_done_at = Some(self.ticks);
                }
                step
            }
            Behaviour::Wander => {
                let near: Vec<glam::Vec3> = others
                    .iter()
                    .filter(|e| e.kind == gm_net::snapshot::EntityKind::Player)
                    .map(|e| e.pos)
                    .collect();
                let (tick, hz) = (self.client.tick, self.rate.hz());
                self.wanderer
                    .as_mut()?
                    .step(&land.world, me, &near, tick, hz)
            }
            _ => return None,
        };
        Some(Input {
            yaw,
            forward,
            ..Input::default()
        })
    }

    /// The walk as it went, for the report.
    fn walk_report(&self) -> Option<WalkReport> {
        let (way, walker) = self.walker.as_ref()?;
        let half = (self.rate.hz() / 2).max(1) as usize;
        let trail = &self.walk_trail;
        let slowest = (half * 2..trail.len())
            .map(|j| (trail[j] - trail[j - half]) * 2.0)
            .fold(f32::MAX, f32::min);
        let (progress, length) = walker.progress();
        let end = self.client.mover.mv.origin;
        let (ground_5s, from) =
            crate::walk::slowest_window(&self.walk_ground, 5 * self.rate.hz() as usize)
                .unwrap_or((0.0, 0));
        let (ground_1s, from_1s) =
            crate::walk::slowest_window(&self.walk_ground, self.rate.hz() as usize)
                .unwrap_or((0.0, 0));
        Some(WalkReport {
            way: *way,
            length,
            progress: if walker.ends > 0 { length } else { progress },
            done: walker.ends > 0,
            ends: walker.ends,
            secs: self.walk_secs.unwrap_or(0.0),
            slowest: if slowest == f32::MAX { 0.0 } else { slowest },
            off: walker.off,
            end: end.to_array(),
            to_end: end.truncate().distance(walker.end_point()),
            ground_5s,
            ground_5s_along: trail.get(from).copied().unwrap_or(0.0),
            ground_1s,
            ground_1s_along: trail.get(from_1s).copied().unwrap_or(0.0),
            snapshot_wait_ms: self.snapshot_wait.as_secs_f32() * 1000.0,
            zones: self.zone_trail.clone(),
            run_speed: self.client.sheet.derived.max_speed,
        })
    }

    /// What it says to the zone this tick: its line, a report of the first enemy seen, the
    /// travel it was told to ask for, a counter-pick.
    async fn speak(&mut self, others: &[RenderEntity]) {
        if let Some((line, every)) = &self.say
            && self.ticks.is_multiple_of(*every)
        {
            let _ = control::send(&mut self.send, &FromClient::Chat(line.clone())).await;
        }
        if self.cfg.report_after_ticks > 0
            && !self.reported
            && self.ticks >= self.cfg.report_after_ticks
            && let Some(enemy) = others.iter().find(|e| {
                e.kind == gm_net::snapshot::EntityKind::Player
                    && e.alive()
                    && (self.team == 0 || e.team() != self.team)
            })
        {
            self.reported = true;
            info!(name = %self.cfg.name, target = enemy.id, "reporting");
            let report = FromClient::Report {
                target: enemy.id,
                reason: gm_net::control::ReportReason::Aim,
            };
            let _ = control::send(&mut self.send, &report).await;
        }
        if let Some(to) = &self.cfg.travel_to
            && self.cfg.travel_after_ticks > 0
            && self.ticks == self.cfg.travel_after_ticks
        {
            info!(name = %self.cfg.name, %to, "asking to travel");
            let _ = control::send(&mut self.send, &FromClient::Travel(to.clone())).await;
        }
        if self.cfg.counter_pick && self.ticks >= self.next_pick {
            self.next_pick = self.ticks + COUNTER_PICK_PERIOD_S * self.rate.hz();
            let enemy = dominant_enemy_aspects(self.team, others);
            if let Some(name) = counter_pick(&self.pack, &self.current_build, enemy) {
                info!(name = %self.cfg.name, from = %self.current_build, to = %name, "counter-pick");
                let _ = control::send(
                    &mut self.send,
                    &FromClient::Respec(BuildChoice::Preset(name)),
                )
                .await;
                self.report.respecs += 1;
            }
        }
    }

    /// What it asks for: a stall on its tile (the zone drops a request that comes within a
    /// second of the last one: after a refusal the next one waits that second out, and a
    /// request that got no answer is repeated after three), and somebody into a party,
    /// every five seconds until the zone says the two are in one.
    async fn ask(&mut self) {
        let hz = self.rate.hz();
        let wait = if self.stall_answered {
            hz + hz / 8
        } else {
            3 * hz
        };
        // (Only once it stands: the zone reads where the body is when the ask arrives, and
        // the ask outruns the steps that brought it there by the input's delay; one asked on
        // the way in was refused, and sent the keeper on round the City's market.)
        if let Some(goal) = self.brain.goal
            && !self.report.stall_opened
            && self.stall_asked.is_none_or(|t| self.ticks - t > wait)
            && self.client.own_alive
            && (self.client.mover.mv.origin - goal)
                .truncate()
                .abs()
                .max_element()
                < 56.0
            && self.client.mover.mv.velocity.truncate().length() < 24.0
        {
            self.stall_asked = Some(self.ticks);
            self.stall_answered = false;
            let _ = control::send(&mut self.send, &FromClient::StallOpen).await;
        }
        if let Some(who) = &self.cfg.social.invite
            && self.ticks % (5 * hz) == hz
            && !self.report.party.iter().any(|m| m == who)
        {
            let ask = FromClient::PartyInvite { name: who.clone() };
            let _ = control::send(&mut self.send, &ask).await;
        }
    }

    /// The books of what the zone has announced so far.
    fn account(&mut self) {
        self.report.roster = self.report.roster.max(self.wearing.len());
        if self.ticks.is_multiple_of(16) {
            let distinct: std::collections::HashSet<&[u8; 32]> =
                self.wearing.values().flatten().collect();
            self.report.models_seen = self.report.models_seen.max(distinct.len());
            self.report.revoked_still_worn |= self
                .wearing
                .values()
                .flatten()
                .any(|m| self.revoked.contains(m));
            self.own_model = self.wearing.get(&self.entity).copied().flatten();
        }
    }

    /// The local tick and its datagram; the next deadline (never catching up more than a
    /// second: the timeline is reset instead).
    fn step(&mut self, t: f32, input: Input) {
        let before = self.client.mover.mv.origin;
        let datagram = self.client.local_tick(self.world.collision(), input);
        // At the edge of a room that is shut to it.
        let door = self
            .client
            .nearest_ward()
            .filter(|(_, gap)| *gap <= 1.5 && self.client.synced());
        self.held = if door.is_some() { self.held + 1 } else { 0 };
        if let Some(place) = door.and_then(|(i, _)| self.wards.get(i))
            && !self.report.held_at.contains(place)
        {
            self.report.held_at.push(place.clone());
        }
        let step = (self.client.mover.mv.origin - before).truncate().length();
        // A correction or a respawn is not walking.
        if step < 32.0 {
            self.report.travelled += step;
        }
        if self
            .conn
            .send_datagram(Bytes::from(datagram.encode()))
            .is_err()
        {
            self.report.send_failures += 1;
        }
        self.client.prune(t);
        // (And the ticks its clock is asked to wait, a fast one's: PROTOCOL.md 7.1.)
        self.next += self.period * (1 + self.client.take_slip());
        let now = Instant::now();
        if now.saturating_duration_since(self.next) > Duration::from_secs(1) {
            self.next = now;
        }
    }

    /// The raid it leads: its own, or the newcomer's.
    fn raid_mut(&mut self) -> Option<&mut Raid> {
        match self.newcomer.as_mut() {
            Some(newcomer) => newcomer.raid_mut(),
            None => self.raid.as_mut(),
        }
    }

    /// A snapshot, or the connection's end.
    fn on_datagram(&mut self, dg: Result<Bytes, LinkError>) -> Flow {
        match dg {
            Ok(bytes) => {
                // The wait for it, while a walker is on its first leg.
                let now = Instant::now();
                let walking = self.walker.as_ref().is_some_and(|(_, w)| w.ends == 0);
                if let Some(last) = self.snapshot_at.filter(|_| walking) {
                    self.snapshot_wait = self.snapshot_wait.max(now.duration_since(last));
                }
                self.snapshot_at = Some(now);
                if let Err(e) = self.client.on_snapshot(self.world.collision(), &bytes) {
                    debug!(name = %self.cfg.name, "snapshot dropped: {e}");
                }
                // The way the zone put the body down: at its first snapshot (and at a
                // respawn, which is not an arrival).
                if let Some(yaw) = self.client.take_placed_yaw()
                    && self.report.arrived.is_none()
                {
                    let at = self.client.mover.mv.origin.to_array();
                    info!(name = %self.cfg.name, x = at[0], y = at[1], z = at[2], yaw, "arrived");
                    self.report.arrived = Some((at, yaw));
                }
                Flow::Go
            }
            Err(e) => {
                info!(name = %self.cfg.name, "connection closed: {e}");
                Flow::Stop
            }
        }
    }

    /// A control message from the zone.
    async fn on_message(&mut self, msg: Result<Option<FromZone>, ControlError>) -> Flow {
        let msg = match msg {
            Ok(Some(msg)) => msg,
            Ok(None) | Err(_) => return Flow::Stop,
        };
        if let Some(newcomer) = self.newcomer.as_mut() {
            newcomer.hear(&msg, self.entity, &self.pack);
        }
        match msg {
            FromZone::Killed { victim, killer } => {
                self.report.kills_seen += 1;
                if victim == self.entity {
                    self.report.own_deaths += 1;
                }
                if killer == self.entity {
                    self.report.own_kills += 1;
                }
            }
            FromZone::BuildApplied(build) => {
                if build != self.client.sheet.build {
                    self.current_build = build_name(&self.pack, &build);
                    self.client.set_sheet(Sheet::wearing(
                        build,
                        self.worn.clone(),
                        &self.pack,
                        self.team,
                    ));
                }
            }
            // What the body wears changed (GEAR.md 2): the kit compiled again, the body
            // rearmed as the zone's was.
            FromZone::Worn(worn) => {
                if worn != self.worn {
                    self.worn = worn;
                    let build = self.client.sheet.build.clone();
                    self.client.rearm(Sheet::wearing(
                        build,
                        self.worn.clone(),
                        &self.pack,
                        self.team,
                    ));
                }
            }
            // Where the character stands on its journey (START.md 5): said in the log, so
            // that a stack's log shows the hub's reading reached a client.
            FromZone::Fixtures(all) => {
                let all: Vec<gm_core::fixture::Now> = all.iter().map(crate::raid::now).collect();
                self.client.on_fixtures(&all);
                self.fixtures_told = true;
                // (The runner's line is a door: known once the zone has said their states.)
                if self.cfg.behaviour == Behaviour::Lure
                    && self.lure.is_none()
                    && let (Some(raid), Some(map)) = (self.raid.as_mut(), self.world.map())
                {
                    let fixtures = self.client.fixtures();
                    self.lure = Lure::new(map, &self.map_name, &self.pack, raid, fixtures);
                }
            }
            FromZone::Fixture { index, now } => {
                self.client
                    .on_fixture(index as usize, crate::raid::now(&now));
            }
            FromZone::Journey(journey) => {
                info!(
                    entity = self.entity,
                    passed = ?journey.passed,
                    bound = journey.bound,
                    "journey"
                );
                // The rooms that are shut to it: walls to its prediction as to the zone (a
                // map's rooms; a land has none yet).
                let Some(map) = self.world.map() else {
                    return Flow::Go;
                };
                let order = crate::raid::Order::of(map, &self.map_name, &self.pack, &journey);
                self.client
                    .set_wards(order.wards.iter().map(|(b, _)| *b).collect());
                self.wards = order.wards.iter().map(|(_, place)| place.clone()).collect();
                if let Some(raid) = self.raid_mut() {
                    raid.order = order;
                }
                if self.cfg.behaviour == Behaviour::Lure
                    && self.lure.is_none()
                    && let (Some(raid), Some(map)) = (self.raid.as_mut(), self.world.map())
                {
                    let fixtures = self.client.fixtures();
                    if fixtures.is_empty() || self.fixtures_told {
                        self.lure = Lure::new(map, &self.map_name, &self.pack, raid, fixtures);
                    }
                }
            }
            FromZone::Returning(news) => {
                // For itself, or for one of its party: it stays and fights them again.
                let ours = news
                    .as_ref()
                    .filter(|r| r.who.is_empty() || self.report.party.contains(&r.who));
                let encounter = ours.and_then(|r| {
                    let stage = self.pack.stages.iter().find(|s| s.key == r.stage)?;
                    let trial = self.pack.trials.iter().find(|t| t.key == stage.trial)?;
                    Some(trial.encounter.clone())
                });
                let tick = self.client.tick;
                if (encounter.is_some() || news.is_none())
                    && let Some(raid) = self.raid_mut()
                {
                    raid.called(encounter, tick);
                }
                self.report.returning.push(news);
            }
            // Content tuned under the zone (GM.md 3): the same build on the new numbers;
            // the prediction goes on.
            FromZone::Content {
                pack, own, worn, ..
            } => {
                self.pack = pack;
                self.worn = worn;
                self.current_build = build_name(&self.pack, &own);
                self.client.set_sheet(Sheet::wearing(
                    own,
                    self.worn.clone(),
                    &self.pack,
                    self.team,
                ));
            }
            FromZone::TravelTicket {
                zone,
                addr,
                cert_der,
                token,
                web,
            } => {
                self.report.asked.push(format!("a travel ticket to {zone}"));
                return self.on_travel_ticket(zone, addr, cert_der, token, web);
            }
            FromZone::TravelRefused(reason) => {
                info!(name = %self.cfg.name, "travel refused: {reason}");
                self.report.asked.push(format!("travel refused: {reason}"));
                // (Who stood at a door has its answer.)
                if self.lure.is_some() {
                    self.raid_done_at.get_or_insert(self.ticks);
                }
                if self.report.heard.len() < 32 {
                    self.report.heard.push((0, reason));
                }
            }
            FromZone::Kick(reason) => {
                info!(name = %self.cfg.name, "kicked: {reason}");
                self.report.asked.push(format!("kicked: {reason}"));
                self.report.kicked = Some(reason);
                return Flow::Stop;
            }
            FromZone::StallResult(result) => self.on_stall_result(result),
            FromZone::Stalls(list) => self.on_stalls(list),
            FromZone::StallOpened(stall) => self.on_stall_opened(stall),
            FromZone::StallClosed(id) => {
                self.stalls_seen.remove(&id);
                self.stall_spots.remove(&id);
            }
            // People together (PARTY.md 4): the party as the hub has it, and what a
            // sociable bot does when it is asked something.
            FromZone::Party(names) => {
                info!(name = %self.cfg.name, party = %names.join(","), "party");
                self.report.party = names;
            }
            // A scene (docs/SCENES.md 4.6): a bot does not watch. It leaves the watching at
            // once, so that a scene with nobody but bots in it is over the next tick and a
            // gate's raid is not a scene longer for every chest and door. While one that
            // others watch holds its body, its prediction holds too (the own record's flag).
            FromZone::Scene(start) => {
                info!(name = %self.cfg.name, scene = start.id, "a scene: left at once");
                self.report.asked.push(format!("a scene {}", start.id));
                let leave = FromClient::SceneLeave { id: start.id };
                let _ = control::send(&mut self.send, &leave).await;
            }
            FromZone::Invited { from } => {
                info!(name = %self.cfg.name, %from, "invited");
                if self.cfg.social.sociable {
                    let join = FromClient::PartyAnswer { from, join: true };
                    let _ = control::send(&mut self.send, &join).await;
                }
            }
            FromZone::Heard {
                channel,
                from,
                text,
            } => self.on_heard(channel, from, text).await,
            FromZone::TradeAsked { from } => {
                info!(name = %self.cfg.name, from, "asked to trade");
                if self.cfg.social.sociable {
                    let back = FromClient::TradeAsk { with: from };
                    let _ = control::send(&mut self.send, &back).await;
                }
            }
            FromZone::TradeOpened { trade, with } => {
                info!(name = %self.cfg.name, trade, %with, "trade opened");
                if let Some(trades) = &self.cfg.social.trades {
                    let _ = trades.send(trade);
                }
            }
            FromZone::ReportResult(result) => {
                info!(name = %self.cfg.name, ?result, "report answered");
                self.report.report_accepted = result.is_ok();
            }
            FromZone::ChatFrom { from, text } => {
                if from != self.entity && self.report.heard.len() < 32 {
                    // Said as it is heard: whoever scripted the run need not wait for the
                    // bot's end to know.
                    info!(name = %self.cfg.name, from, %text, "heard");
                    self.report.heard.push((from, text));
                }
            }
            FromZone::Roster(players) => self.on_roster(players),
            FromZone::PlayerInfo {
                id, model, kind, ..
            } => {
                if matches!(kind, BodyKind::Creature { .. }) && !self.wearing.contains_key(&id) {
                    self.report.creatures_announced += 1;
                }
                if let Some(raid) = self.raid.as_mut() {
                    raid.kinds.insert(id, kind);
                }
                self.wearing.insert(id, model);
            }
            FromZone::PlayerLeft(id) => {
                if let Some(raid) = self.raid.as_mut() {
                    raid.kinds.remove(&id);
                }
                self.wearing.remove(&id);
            }
            FromZone::Squad(entries) => {
                self.report.squad_max = self.report.squad_max.max(entries.len());
                self.report.squad_hired = self
                    .report
                    .squad_hired
                    .max(entries.iter().filter(|e| !e.recruit).count());
                self.client.set_squad(entries.iter().map(|e| e.id));
                if let Some(raid) = self.raid.as_mut() {
                    raid.squad = entries;
                }
            }
            FromZone::OrderRefused(why) => {
                self.report.orders_refused += 1;
                debug!(name = %self.cfg.name, "order refused: {why}");
            }
            FromZone::Encounter { name, state } => {
                info!(name = %self.cfg.name, encounter = %name, ?state, "encounter");
                if let Some(raid) = self.raid_mut() {
                    raid.news(&name, state);
                }
                if let (Some(lure), EncounterState::Engaged) = (self.lure.as_mut(), state) {
                    lure.engaged(&name, self.client.tick);
                }
                match state {
                    EncounterState::Cleared { secs } => self.report.cleared.push((name, secs)),
                    EncounterState::Reset => self.report.resets += 1,
                    EncounterState::Engaged => {}
                }
            }
            FromZone::TrialResult(result) => {
                info!(
                    name = %self.cfg.name,
                    trial = %result.key,
                    passed = result.passed,
                    first = result.first,
                    own_part = result.own_part,
                    last_blow = result.last_blow,
                    "trial result"
                );
                // (Who came to do nothing has its answer.)
                if matches!(self.cfg.behaviour, Behaviour::Stands | Behaviour::Sips) {
                    self.raid_done_at.get_or_insert(self.ticks);
                }
                self.report.results.push(result);
            }
            FromZone::Part(part) => self.report.parts.push(part),
            FromZone::Unlocked {
                stage,
                cell,
                ability,
            } => {
                info!(name = %self.cfg.name, stage = %stage, cell, ?ability, "unlocked");
                self.report.unlocked.push((stage, cell, ability));
            }
            FromZone::Loot { items, coin, .. } => {
                info!(name = %self.cfg.name, ?items, coin, "loot");
                self.report.loot.extend(items);
                self.report.coin += coin;
            }
            FromZone::Trial {
                key,
                passed,
                detail,
                secs,
                ..
            } => {
                info!(name = %self.cfg.name, trial = %key, passed, secs, %detail, "trial");
                self.report.trials.push((key, passed, detail));
            }
            FromZone::ModelRevoked(model) => {
                self.report.revocations += 1;
                self.revoked.push(model);
                for m in self.wearing.values_mut() {
                    if *m == Some(model) {
                        *m = None;
                    }
                }
            }
            _ => {}
        }
        Flow::Go
    }

    /// A ticket to another zone: the run ends with it (`BotExit::Travel`); a ticket that
    /// cannot be read is ignored.
    fn on_travel_ticket(
        &mut self,
        zone: String,
        addr: String,
        cert_der: Vec<u8>,
        token: Vec<u8>,
        web: Option<WebAddr>,
    ) -> Flow {
        let addr: SocketAddr = match addr.parse() {
            Ok(a) => a,
            Err(e) => {
                info!(name = %self.cfg.name, "bad travel address {addr}: {e}");
                return Flow::Go;
            }
        };
        let Ok(token) = bitcode::decode(&token) else {
            info!(name = %self.cfg.name, "bad travel token");
            return Flow::Go;
        };
        info!(name = %self.cfg.name, %zone, %addr, "travel ticket");
        self.exit = BotExit::Travel(Box::new(gm_hub_proto::protocol::ZoneTicket {
            zone,
            addr,
            cert_der,
            token,
            web,
        }));
        Flow::Stop
    }

    /// The zone's answer to a stall request: opened, standing from before the restart (the
    /// bot keeps it rather than asking every second), or refused (somebody was faster: the
    /// next tile).
    fn on_stall_result(&mut self, result: Result<(), String>) {
        self.stall_answered = true;
        match result {
            Ok(()) => {
                self.report.stall_opened = true;
                info!(name = %self.cfg.name, "stall opened");
            }
            Err(why) if why == w(W::SaidStallHaveOneText) => {
                self.report.stall_opened = true;
                info!(name = %self.cfg.name, "stall stands from before");
            }
            Err(why) => {
                debug!(name = %self.cfg.name, "stall refused: {why}");
                if let Some(t) = self.stall_tile.as_mut() {
                    *t += 1;
                    self.brain.goal = Some(self.tiles[*t as usize % self.tiles.len()]);
                }
            }
        }
    }

    /// The market as it stands at the join: the bot's own stall if it has one, else the
    /// first free tile.
    fn on_stalls(&mut self, list: Vec<control::StallEntry>) {
        self.stalls_seen = list.iter().map(|s| s.id).collect();
        self.stall_spots = list
            .iter()
            .map(|s| (s.id, glam::Vec3::from(s.pos)))
            .collect();
        if let Some(own) = list.iter().find(|s| s.owner == self.cfg.name) {
            self.brain.goal = Some(glam::Vec3::from(own.pos));
            self.brain.goal_yaw = Some(own.yaw);
            self.report.stall_opened = true;
            info!(name = %self.cfg.name, stall = own.id, "stall stands from before");
        } else if let Some(t) = self.stall_tile.as_mut()
            && !self.report.stall_opened
            && let Some(free) = free_tile(&self.tiles, *t, &self.stall_spots, self.near)
        {
            *t = free;
            self.brain.goal = Some(self.tiles[free as usize]);
        }
    }

    /// A stall opened: somebody else's on the tile this bot was walking to sends it to the
    /// next free one; its own is where it stands, for whoever sends it a buyer.
    fn on_stall_opened(&mut self, stall: control::StallEntry) {
        self.stalls_seen.insert(stall.id);
        self.stall_spots
            .insert(stall.id, glam::Vec3::from(stall.pos));
        if stall.owner != self.cfg.name
            && !self.report.stall_opened
            && let Some(t) = self.stall_tile.as_mut()
            && self
                .brain
                .goal
                .is_some_and(|g| (g - glam::Vec3::from(stall.pos)).truncate().length() < self.near)
            && let Some(free) = free_tile(&self.tiles, *t, &self.stall_spots, self.near)
        {
            *t = free;
            self.brain.goal = Some(self.tiles[free as usize]);
        }
        if stall.owner == self.cfg.name {
            self.brain.goal = Some(glam::Vec3::from(stall.pos));
            // A keeper looks over its counter at whoever comes to buy.
            self.brain.goal_yaw = Some(stall.yaw);
            info!(
                name = %self.cfg.name,
                stall = stall.id,
                x = stall.pos[0],
                y = stall.pos[1],
                z = stall.pos[2],
                yaw = stall.yaw,
                "stall stands"
            );
        }
    }

    /// A line through the hub: a sociable bot answers its party and a whisperer (its own
    /// "aye" comes back to it and is not answered); the first lines are kept for the report.
    async fn on_heard(&mut self, channel: u8, from: String, text: String) {
        info!(name = %self.cfg.name, channel, %from, %text, "heard through the hub");
        let mine = from == self.cfg.name;
        if self.cfg.social.sociable && !mine {
            let answer = match channel {
                control::CHANNEL_PARTY => Some(FromClient::PartySay("aye".into())),
                control::CHANNEL_WHISPER => Some(FromClient::Whisper {
                    to: from.replace(' ', ""),
                    text: "psst yourself".into(),
                }),
                _ => None,
            };
            if let Some(answer) = answer.filter(|_| text != "aye") {
                let _ = control::send(&mut self.send, &answer).await;
            }
        }
        if self.report.lines.len() < 64 {
            self.report.lines.push((channel, from, text));
        }
    }

    /// Everyone here, in one message: the creatures counted, the raid's kinds, who wears
    /// what.
    fn on_roster(&mut self, players: Vec<control::PlayerEntry>) {
        self.report.creatures_announced = players
            .iter()
            .filter(|p| matches!(p.kind, BodyKind::Creature { .. }))
            .count();
        if let Some(raid) = self.raid.as_mut() {
            raid.kinds = players.iter().map(|p| (p.id, p.kind)).collect();
        }
        self.wearing = players.into_iter().map(|p| (p.id, p.model)).collect();
    }

    /// The report filled from the run, the `Bye`, the connection closed.
    async fn finish(mut self) -> (BotReport, BotExit, String) {
        self.report.walk = self.walk_report();
        if let Some(w) = &self.wanderer {
            self.report.wander_refused = w.refused;
            self.report.wander_stood = w.stood;
        }
        self.report.deaths_seen = self.report.kills_seen;
        let stats = self.conn.stats();
        self.report.ticks = self.ticks;
        self.report.secs = self.start.elapsed().as_secs_f64();
        self.report.client = self.client.stats;
        self.report.udp_tx_bytes = stats.udp_tx.bytes;
        self.report.udp_rx_bytes = stats.udp_rx.bytes;
        self.report.snapshots_arrived = stats.frame_rx.datagram;
        self.report.rtt_ms = self.conn.rtt().as_secs_f64() * 1000.0;
        self.report.final_health = self.client.own_health;
        let fixtures = self.client.fixtures().now().iter();
        self.report.fixtures = fixtures.map(|f| f.state).collect();
        self.report.final_build = self.current_build;
        self.report.stalls_seen = self.stalls_seen.len();
        self.report.own_model = self.own_model;
        self.report.journey = self.newcomer.take().map(Newcomer::finish);
        if self.client.synced() {
            let m = &self.client.mover;
            self.report.left = Some((m.mv.origin.to_array(), m.yaw));
        }
        let _ = control::send(&mut self.send, &FromClient::Bye).await;
        self.conn.close(0, b"done");
        // Give the Bye a moment to leave before the endpoint is dropped.
        tokio::time::sleep(Duration::from_millis(20)).await;
        (self.report, self.exit, self.map_name)
    }
}

/// The name of a preset build, or "custom".
fn build_name(pack: &gm_core::build::ContentPack, b: &gm_core::build::Build) -> String {
    pack.builds
        .iter()
        .find(|nb| &nb.build == b)
        .map_or_else(|| "custom".to_string(), |nb| nb.name.clone())
}

/// The market a keeper of a stall walks to: every stall grid of a map; on land the one grid
/// nearest to the point the land names for it (`--market X,Y`: the City's Great Market for
/// the Fine Goods seller), else nearest to where newcomers arrive (its first `first` spawn,
/// else its first spawn), so that a keeper of the first build keeps its stall on the
/// valley's Green and not 3 km off in the City (docs/WORLD.md 16, "The journey on land").
fn market_of(world: &World) -> Vec<gm_bsp::StallGrid> {
    let land = match world {
        World::Map(map) => return map.stall_grids(),
        World::Land(land) => land,
    };
    let places = land.world.places();
    let grids = gm_bsp::stall_grids_in(places);
    let spawns = || {
        places
            .iter()
            .filter(|e| matches!(e.classname(), "gm_spawn" | "info_player_start"))
    };
    let arrive = spawns()
        .find(|e| e.f32("first").unwrap_or(0.0) != 0.0)
        .or_else(|| spawns().next())
        .and_then(|e| e.origin())
        .map(|at| at.truncate());
    let Some(at) = land.market.or(arrive) else {
        return grids;
    };
    let far = |g: &gm_bsp::StallGrid| (g.origin.truncate() - at).length();
    grids
        .into_iter()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .into_iter()
        .collect()
}

/// The index of the tile of `tiles` nearest to `at`, on the floor.
fn nearest_tile(tiles: &[glam::Vec3], at: glam::Vec2) -> Option<u32> {
    let far = |t: &glam::Vec3| (t.truncate() - at).length();
    (0..tiles.len())
        .min_by(|a, b| far(&tiles[*a]).total_cmp(&far(&tiles[*b])))
        .map(|k| k as u32)
}

/// The first tile from `from` on (round the market) that no stall of `spots` stands on,
/// two spots being one within `near`; `None` when every tile is taken.
fn free_tile(
    tiles: &[glam::Vec3],
    from: u32,
    spots: &std::collections::HashMap<i64, glam::Vec3>,
    near: f32,
) -> Option<u32> {
    let n = tiles.len();
    (0..n)
        .map(|k| (from as usize + k) % n)
        .find(|&k| {
            !spots
                .values()
                .any(|s| (*s - tiles[k]).truncate().length() < near)
        })
        .map(|k| k as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::court;
    use glam::Vec2;
    use std::sync::Arc;

    /// On a land of two markets (the court's beside the Green, and another far from where
    /// newcomers arrive, as the City's Great Market is from the valley's Gateway): a keeper
    /// keeps its stall in the one nearest the first spawns, or in the one the land names
    /// (`--market X,Y`), from the tile nearest that point on.
    #[test]
    fn a_keeper_keeps_its_stall_in_the_market_its_land_names() {
        let far = Vec2::new(400.0, 3800.0);
        let mut source = court::source();
        source.places += &format!(
            "{{\n\"classname\" \"gm_stall_grid\"\n\"origin\" \"{} {} 100\"\n\"cols\" \"4\"\n\"rows\" \"4\"\n\"pitch\" \"64\"\n\"tile\" \"32\"\n\"angle\" \"0\"\n\"base_x\" \"0\"\n\"base_y\" \"0\"\n}}\n",
            far.x, far.y
        );
        let dir = court::scratch("markets");
        source.write(&dir).expect("the court of two markets");
        let world = gm_land::LandDir::open(&dir).unwrap().world().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mut land = crate::world::Land::new(world);
        let first = market_of(&World::Land(Arc::new(crate::world::Land::new(
            land.world.clone(),
        ))));
        assert_eq!(first.len(), 1);
        assert!((first[0].origin.truncate() - court::STALLS).length() < 1.0);
        let at = far + Vec2::new(64.0, 128.0);
        land.market = Some(at);
        let named = market_of(&World::Land(Arc::new(land)));
        assert_eq!(named.len(), 1);
        assert!((named[0].origin.truncate() - far).length() < 1.0);
        let g = &named[0];
        let tiles: Vec<glam::Vec3> = (0..g.rows)
            .flat_map(|row| {
                (0..g.cols).filter_map(move |col| g.centre(g.base_x + col, g.base_y + row))
            })
            .collect();
        // Row 2, column 1: the tile under the point named.
        assert_eq!(nearest_tile(&tiles, at), Some(9));
    }
}
