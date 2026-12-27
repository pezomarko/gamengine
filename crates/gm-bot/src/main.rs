//! gm-bot binary: a swarm of bots against a running zone, with a bandwidth and feel summary.
#![forbid(unsafe_code)]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gm_bot::{Behaviour, BotConfig, Land, World, run_bot};
use gm_bsp::Bsp;
use gm_core::tick::TickRate;
use gm_net::transport::client_config;
use rustls_pki::CertificateDer;

mod rustls_pki {
    pub use quinn::rustls::pki_types::CertificateDer;
}

struct Args {
    connect: SocketAddr,
    cert: PathBuf,
    /// Connect through the zone's WebTransport listener instead (WEB.md 7): its URL and the
    /// SHA-256 of its certificate in hex (none: a publicly trusted certificate).
    web: Option<String>,
    web_cert: Option<String>,
    map: PathBuf,
    /// A land's directory in place of a map (docs/WORLD.md 5); the ways its walkers follow
    /// (files of `x y` lines, in units), whether they walk them back, and how far its
    /// wanderers go from where they arrive.
    land: Option<PathBuf>,
    ways: Vec<PathBuf>,
    patrol: bool,
    leash: f32,
    pace: f32,
    walk_gap: f32,
    /// A walker walks its way from its first point and leaves at its end (a leg of
    /// scripts/check-world-walk.sh).
    leg: bool,
    /// The point of the land whose nearest stall grid a keeper keeps its stall in, from the
    /// tile nearest it on (`--market X,Y`; none: the grid nearest where newcomers arrive).
    market: Option<glam::Vec2>,
    bots: usize,
    secs: u64,
    /// How each bot plays, cycled like the builds (empty: wander).
    behaviours: Vec<Behaviour>,
    seed: u64,
    /// Preset builds, cycled over the bots (empty: the zone's default).
    builds: Vec<String>,
    /// Teams, cycled over the bots (empty: let the zone balance).
    teams: Vec<u8>,
    counter_pick: bool,
    /// How each bot's view moves, cycled like the builds (ANTICHEAT.md 10).
    aims: Vec<gm_bot::AimModel>,
    /// The first bot reports the first enemy it sees after this many seconds (0 = never).
    report_after: u64,
    /// The first bot says this line in the zone's chat, every `say_every` seconds.
    say: Option<String>,
    say_every: u64,
    /// Play through the hub instead of connecting to a zone directly.
    hub: Option<SocketAddr>,
    hub_cert: PathBuf,
    user: String,
    password: String,
    register: bool,
    character: String,
    /// The swarm's characters by name, in the bots' order; a bot past the list takes
    /// `character` with its number (docs/WORDS.md: nobody a player meets is `Walker000`).
    names: Vec<String>,
    zone: String,
    travel_to: Option<String>,
    /// Seconds before it asks (10); of a newcomer, which asks when it is done: the most it
    /// may take in the first zone (as long as it plays).
    travel_after: Option<u64>,
    maps_dir: PathBuf,
    /// The first N bots of a hub swarm walk to the market and open a stall.
    stalls: usize,
    list_for_hire: Option<i64>,
    hire: usize,
    /// Keepers of a stall put what they carry up for sale at this price, or each thing
    /// at what the content says it is worth (`ladder`).
    sell_at: Option<Price>,
    /// The content the ladder is read from (items.toml).
    content: PathBuf,
    /// The first bot invites the character of this name into a party, and asks again
    /// until it is in one with it (PARTY.md 9).
    invite: Option<String>,
    /// Join whoever invites, trade with whoever asks, answer a party's line and a
    /// whisper.
    sociable: bool,
    /// In a trade: offer one thing it carries and accept when the other offers at least
    /// this much coin, or what the content says the thing is worth (`ladder`).
    trade_for: Option<Price>,
    /// Characters that do not exist yet are made of these bodies, as the creation screen
    /// makes them (START.md 3), cycled over the bots; empty: of `builds`.
    bodies: Vec<String>,
    /// Their control style (none: what each body is offered first).
    mode: Option<gm_core::vocab::Mode>,
}

/// A price as it is said on the command line: silver, or the word `ladder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Price {
    Silver(i64),
    Ladder,
}

impl Price {
    fn parse(flag: &str, word: &str) -> Result<Price, String> {
        if word == "ladder" {
            return Ok(Price::Ladder);
        }
        match word.parse::<i64>() {
            Ok(silver) if silver > 0 => Ok(Price::Silver(silver)),
            Ok(_) => Err(format!("{flag}: a price is more than nothing")),
            Err(e) => Err(format!("{flag}: silver, or the word ladder: {e}")),
        }
    }

    /// The ask a bot goes by; the ladder is the content's (`items`, read once).
    fn ask(
        self,
        items: &mut Option<std::sync::Arc<gm_content::items::ItemContent>>,
        dir: &std::path::Path,
    ) -> anyhow::Result<gm_bot::hub_flow::Ask> {
        Ok(match self {
            Price::Silver(silver) => gm_bot::hub_flow::Ask::Silver(silver),
            Price::Ladder => {
                if items.is_none() {
                    *items = Some(std::sync::Arc::new(gm_content::items::load_items(dir)?));
                }
                gm_bot::hub_flow::Ask::Ladder(items.clone().expect("just loaded"))
            }
        })
    }
}

/// The character of bot `i` of a swarm: its name of the list, else the template with the
/// bot's number for `{i}`.
fn character_of(names: &[String], template: &str, i: usize) -> String {
    match names.get(i) {
        Some(name) => name.clone(),
        None => template.replace("{i}", &format!("{i:03}")),
    }
}

const USAGE: &str = "gm-bot (--connect ADDR --cert PATH | --web https://HOST:PORT [--web-cert SHA256HEX]) [--map PATH | --land DIR [--ways FILE,FILE,...] [--patrol | --leg: from the way's first point, leaving at its end] [--walk-gap SECS] [--leash UNITS] [--pace 0..1] [--market X,Y: a keeper's stall in the grid nearest this point, from its tile nearest it]] [--bots N] [--secs N] \
[--behaviour wander|hunter|hold|duelist|skirmisher|stroll|raid|yard|spar|journey|home|test|dash|first|stands|sips|lure|walk,...] [--seed N] [--builds a,b,...] [--teams 1,2,...] [--counter-pick] [--aim brain|hand|lock|flick,...] [--report-after SECS] [--say TEXT [--say-every SECS]]\n\
       gm-bot --hub ADDR --hub-cert PATH --user EMAIL --password PW (or GM_BOT_PASSWORD in the environment) [--register] --character NAME --zone ID \
[--travel-to ZONE --travel-after SECS] [--maps-dir DIR] [--secs N] [--behaviour ...] \
[--bots N: one account each, {i} in --user and --character is the bot's number] [--names A,B,...: the bots' characters by name, in order; --character names the rest] [--stalls N: the first N open a stall] \
[--list-for-hire SILVER: list the character in the tavern; with --secs 0 it then stays offline] \
[--hire N: hire up to N avatars from the tavern before entering] \
[--sell-at SILVER|ladder: a bot that keeps a stall lists whatever it carries that can be worn, and every stack, at this price; ladder: each at what the content says it is worth, the cheapest first] [--content DIR: the content the ladder is read from (assets/content)] \
[--invite NAME: the first bot asks that character into a party] [--sociable: join whoever invites, trade with whoever asks, answer lines] \
[--trade-for SILVER|ladder: in a trade, offer one thing carried and accept for that much coin; ladder: for what the thing is worth] \
[--body KEY,...: a new character is a player's, of this body with what the content suggests for it, instead of a preset of --builds] [--mode action|rpg|fps: its control style] \
(--behaviour journey: in the town the first blow, the rack and a sparring master, then --travel-to when that is done, --travel-after being the most it may take; in a dungeon the posts and the altar; one line a stage at the end)";

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        connect: "127.0.0.1:4433".parse().unwrap(),
        cert: PathBuf::from("zone-cert.der"),
        web: None,
        web_cert: None,
        map: PathBuf::from("assets/maps/built/test_room.bsp"),
        land: None,
        ways: Vec::new(),
        patrol: false,
        leash: 1500.0,
        pace: 1.0,
        walk_gap: 0.0,
        leg: false,
        market: None,
        bots: 16,
        secs: 30,
        behaviours: Vec::new(),
        seed: 1,
        builds: Vec::new(),
        teams: Vec::new(),
        counter_pick: false,
        aims: Vec::new(),
        report_after: 0,
        say: None,
        say_every: 5,
        hub: None,
        hub_cert: PathBuf::from("hub-cert.der"),
        user: String::new(),
        password: std::env::var("GM_BOT_PASSWORD").unwrap_or_default(),
        register: false,
        character: String::new(),
        names: Vec::new(),
        zone: "arena".into(),
        travel_to: None,
        travel_after: None,
        maps_dir: PathBuf::from("assets/maps/built"),
        stalls: 0,
        list_for_hire: None,
        hire: 0,
        sell_at: None,
        content: PathBuf::from("assets/content"),
        invite: None,
        sociable: false,
        trade_for: None,
        bodies: Vec::new(),
        mode: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--connect" => {
                a.connect = value("--connect")?
                    .parse()
                    .map_err(|e| format!("--connect: {e}"))?
            }
            "--cert" => a.cert = PathBuf::from(value("--cert")?),
            "--web" => a.web = Some(value("--web")?),
            "--web-cert" => a.web_cert = Some(value("--web-cert")?),
            "--map" => a.map = PathBuf::from(value("--map")?),
            "--land" => a.land = Some(PathBuf::from(value("--land")?)),
            "--ways" => {
                a.ways = value("--ways")?
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
                    .collect()
            }
            "--patrol" => a.patrol = true,
            "--leg" => a.leg = true,
            "--pace" => {
                a.pace = value("--pace")?
                    .parse()
                    .map_err(|e| format!("--pace: {e}"))?
            }
            "--walk-gap" => {
                a.walk_gap = value("--walk-gap")?
                    .parse()
                    .map_err(|e| format!("--walk-gap: {e}"))?
            }
            "--market" => {
                let v = value("--market")?;
                let xy: Vec<f32> = v
                    .split(',')
                    .map(|n| n.trim().parse::<f32>())
                    .collect::<Result<_, _>>()
                    .map_err(|e| format!("--market X,Y: {e}"))?;
                let [x, y] = xy[..] else {
                    return Err(format!("--market X,Y: {v}"));
                };
                a.market = Some(glam::Vec2::new(x, y));
            }
            "--leash" => {
                a.leash = value("--leash")?
                    .parse()
                    .map_err(|e| format!("--leash: {e}"))?
            }
            "--bots" => {
                a.bots = value("--bots")?
                    .parse()
                    .map_err(|e| format!("--bots: {e}"))?
            }
            "--secs" => {
                a.secs = value("--secs")?
                    .parse()
                    .map_err(|e| format!("--secs: {e}"))?
            }
            "--seed" => {
                a.seed = value("--seed")?
                    .parse()
                    .map_err(|e| format!("--seed: {e}"))?
            }
            "--behaviour" => {
                a.behaviours = value("--behaviour")?
                    .split(',')
                    .map(|b| {
                        Behaviour::parse(b.trim())
                            .ok_or_else(|| format!("--behaviour: unknown {b}"))
                    })
                    .collect::<Result<_, _>>()?
            }
            "--builds" => {
                a.builds = value("--builds")?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "--body" => {
                a.bodies = value("--body")?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "--mode" => {
                let name = value("--mode")?;
                let mode = gm_core::vocab::Mode::from_name(&name);
                a.mode = Some(mode.ok_or(format!("--mode: {name} is not action, rpg or fps"))?);
            }
            "--counter-pick" => a.counter_pick = true,
            "--aim" => {
                a.aims = value("--aim")?
                    .split(',')
                    .map(|m| {
                        gm_bot::AimModel::parse(m.trim())
                            .ok_or_else(|| format!("--aim: {m} is not brain, hand, lock or flick"))
                    })
                    .collect::<Result<_, _>>()?
            }
            "--say" => a.say = Some(value("--say")?),
            "--say-every" => {
                a.say_every = value("--say-every")?
                    .parse()
                    .map_err(|e| format!("--say-every: {e}"))?
            }
            "--report-after" => {
                a.report_after = value("--report-after")?
                    .parse()
                    .map_err(|e| format!("--report-after: {e}"))?
            }
            "--hub" => a.hub = Some(value("--hub")?.parse().map_err(|e| format!("--hub: {e}"))?),
            "--hub-cert" => a.hub_cert = PathBuf::from(value("--hub-cert")?),
            "--user" => a.user = value("--user")?,
            "--password" => a.password = value("--password")?,
            "--register" => a.register = true,
            "--character" => a.character = value("--character")?,
            "--names" => {
                a.names = value("--names")?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "--zone" => a.zone = value("--zone")?,
            "--travel-to" => a.travel_to = Some(value("--travel-to")?),
            "--travel-after" => {
                a.travel_after = Some(
                    value("--travel-after")?
                        .parse()
                        .map_err(|e| format!("--travel-after: {e}"))?,
                )
            }
            "--maps-dir" => a.maps_dir = PathBuf::from(value("--maps-dir")?),
            "--stalls" => {
                a.stalls = value("--stalls")?
                    .parse()
                    .map_err(|e| format!("--stalls: {e}"))?
            }
            "--list-for-hire" => {
                a.list_for_hire = Some(
                    value("--list-for-hire")?
                        .parse()
                        .map_err(|e| format!("--list-for-hire: {e}"))?,
                )
            }
            "--hire" => {
                a.hire = value("--hire")?
                    .parse()
                    .map_err(|e| format!("--hire: {e}"))?
            }
            "--sell-at" => a.sell_at = Some(Price::parse("--sell-at", &value("--sell-at")?)?),
            "--content" => a.content = PathBuf::from(value("--content")?),
            "--invite" => a.invite = Some(value("--invite")?),
            "--sociable" => a.sociable = true,
            "--trade-for" => {
                a.trade_for = Some(Price::parse("--trade-for", &value("--trade-for")?)?)
            }
            "--teams" => {
                a.teams = value("--teams")?
                    .split(',')
                    .map(|s| s.trim().parse().map_err(|e| format!("--teams: {e}")))
                    .collect::<Result<_, _>>()?
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    if a.market.is_some() && a.land.is_none() {
        return Err("--market names a point of a land: it needs --land".into());
    }
    Ok(a)
}

/// A raid leader's run in one line (`scripts/check-dungeon.sh` reads it).
fn raid_line(r: &gm_bot::BotReport) -> String {
    let passed: Vec<&str> = r
        .trials
        .iter()
        .filter(|t| t.1)
        .map(|t| t.0.as_str())
        .collect();
    // The rooms whose creatures were called back for itself (START.md 5, "In order").
    let mut called_back: Vec<&str> = r
        .returning
        .iter()
        .flatten()
        .filter(|b| b.who.is_empty())
        .map(|b| b.stage.as_str())
        .collect();
    called_back.dedup();
    let cleared: Vec<String> = r.cleared.iter().map(|(n, s)| format!("{n}:{s}s")).collect();
    format!(
        "raid {}: done={} secs={:.1} squad={} hired={} orders={} refused={} cleared=[{}] resets={} deaths={} loot=[{}] coin={} trials_passed=[{}] held_at=[{}] called_back=[{}] creatures={} creature_health_seen={} rx_bytes_per_s={:.0} tx_bytes_per_s={:.0} corrections={} unexplained={}",
        r.name,
        r.raid_done,
        r.secs,
        r.squad_max,
        r.squad_hired,
        r.orders,
        r.orders_refused,
        cleared.join(","),
        r.resets,
        r.own_deaths,
        r.loot.join(","),
        r.coin,
        passed.join(","),
        r.held_at.join(","),
        called_back.join(","),
        r.creatures_announced,
        r.creature_health_seen,
        r.rx_bytes_per_s(),
        r.tx_bytes_per_s(),
        r.client.corrections,
        r.client.corrections_unexplained,
    )
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("gm-bot: {e}");
            std::process::exit(2);
        }
    };
    // A land, read once: what the bots stand on (docs/WORLD.md 5), directly or in the zone
    // a hub sends them to that runs on it.
    let land: Option<Arc<Land>> = match &args.land {
        None => None,
        Some(dir) => {
            let fail =
                |e: gm_land::LandError| anyhow::anyhow!("the land in {}: {e}", dir.display());
            let found = gm_land::LandDir::open(dir).map_err(fail)?;
            let mut land = Land::new(found.world().map_err(fail)?);
            // (Its roads, by their kinds' keys, as the zone reads them for its minds.)
            land.road_kinds = (0..)
                .zip(&found.manifest.palette)
                .filter(|(_, p)| gm_ai::nav::tiles::ROAD_KINDS.contains(&p.key.as_str()))
                .map(|(k, _)| k)
                .collect();
            land.ways = args
                .ways
                .iter()
                .map(|path| read_way(path))
                .collect::<anyhow::Result<_>>()?;
            land.patrol = args.patrol;
            land.leash = args.leash;
            land.pace = args.pace;
            land.walk_gap = args.walk_gap;
            land.leg = args.leg;
            land.market = args.market;
            Some(Arc::new(land))
        }
    };
    if let Some(hub) = args.hub {
        if args.user.is_empty() || args.password.is_empty() || args.character.is_empty() {
            anyhow::bail!("--hub needs --user, --password (or GM_BOT_PASSWORD) and --character");
        }
        // One bot, or a swarm with an account each: `{i}` in the user and the character.
        let swarm = args.user.contains("{i}");
        let count = if swarm { args.bots } else { 1 };
        let hub_cert_der = std::fs::read(&args.hub_cert)?;
        // What the bots ask for their things: a number, or the content's ladder.
        let mut ladder = None;
        let sell_at = match args.sell_at {
            Some(price) => Some(price.ask(&mut ladder, &args.content)?),
            None => None,
        };
        let trade_for = match args.trade_for {
            Some(price) => Some(price.ask(&mut ladder, &args.content)?),
            None => None,
        };
        let mut set = tokio::task::JoinSet::new();
        for i in 0..count {
            let number = format!("{i:03}");
            let cfg = gm_bot::HubFlowConfig {
                hub,
                hub_cert_der: hub_cert_der.clone(),
                email: args.user.replace("{i}", &number),
                password: args.password.clone(),
                register: args.register,
                character: character_of(&args.names, &args.character, i),
                preset: if args.builds.is_empty() {
                    "blade".into()
                } else {
                    args.builds[i % args.builds.len()].clone()
                },
                zone: args.zone.clone(),
                travel_after: args
                    .travel_to
                    .as_ref()
                    .and_then(|_| match behaviour_of(&args.behaviours, i) {
                        Behaviour::Journey | Behaviour::Home => args.travel_after,
                        _ => args.travel_after.or(Some(10)),
                    })
                    .map(Duration::from_secs),
                travel_to: args.travel_to.clone(),
                maps_dir: args.maps_dir.clone(),
                // (A zone names its land by its directory's name: WORLD.md 5.)
                land: land.clone().zip(args.land.as_ref()).map(|(land, dir)| {
                    let name = dir.file_name().map(|n| n.to_string_lossy().into_owned());
                    (name.unwrap_or_default(), land)
                }),
                bot: BotConfig {
                    name: String::new(),
                    seed: args.seed * 1000 + i as u64,
                    behaviour: behaviour_of(&args.behaviours, i),
                    rate: TickRate::COMBAT,
                    run_ticks: 0,
                    build: None,
                    team: 0,
                    counter_pick: args.counter_pick,
                    travel_to: None,
                    travel_after_ticks: 0,
                    // Every other tile, so the market fills evenly.
                    stall_tile: (i < args.stalls).then_some(i as u32 * 2),
                    aim: aim_of(&args.aims, i),
                    report_after_ticks: if i == 0 {
                        (args.report_after * 64) as u32
                    } else {
                        0
                    },
                    say: say_of(&args, i),
                    social: gm_bot::bot::Social {
                        invite: args.invite.clone().filter(|_| i == 0),
                        sociable: args.sociable,
                        trades: None,
                    },
                },
                play: Duration::from_secs(args.secs),
                list_for_hire: args.list_for_hire,
                sell_at: sell_at.clone(),
                trade_for: trade_for.clone(),
                hire: args.hire,
            };
            let newborn = (!args.bodies.is_empty()).then(|| gm_bot::Newborn {
                body: args.bodies[i % args.bodies.len()].clone(),
                mode: args.mode,
            });
            set.spawn(async move {
                // Arrive over a few seconds, like people do.
                tokio::time::sleep(Duration::from_millis(i as u64 * 25)).await;
                match newborn {
                    Some(newborn) => gm_bot::run_newcomer_flow(cfg, newborn).await,
                    None => gm_bot::run_hub_flow(cfg).await,
                }
            });
        }
        let mut flows = Vec::new();
        while let Some(r) = set.join_next().await {
            match r? {
                Ok(flow) => flows.push(flow),
                Err(e) => eprintln!("bot failed: {e:#}"),
            }
        }
        if flows.is_empty() {
            anyhow::bail!("no bot completed");
        }
        if !swarm {
            let r = &flows[0];
            println!(
                "hub flow: character {} zones {:?} login {:.0} ms enter {:.0} ms travel {:.0} ms logout {:.0} ms",
                r.character, r.zones, r.login_ms, r.enter_ms, r.travel_ms, r.logout_ms
            );
        }
        let reports: Vec<&gm_bot::BotReport> = flows.iter().flat_map(|f| &f.reports).collect();
        for rep in reports.iter().take(if swarm { 0 } else { usize::MAX }) {
            println!(
                "  {}: {} snapshots, {} corrections, kills {} deaths {}",
                rep.name,
                rep.client.snapshots,
                rep.client.corrections,
                rep.own_kills,
                rep.own_deaths
            );
        }
        print_heard(&reports);
        // Where each was put down and where it left (a return to land: WORLD.md 5).
        let xyz = |p: &Option<([f32; 3], f32)>| match p {
            Some((at, yaw)) => format!("{:.2},{:.2},{:.2} yaw={yaw:.2}", at[0], at[1], at[2]),
            None => "- yaw=-".into(),
        };
        for rep in reports.iter().filter(|_| args.land.is_some()) {
            println!(
                "place {}: arrived={} left={} travelled={:.0}",
                rep.name,
                xyz(&rep.arrived),
                xyz(&rep.left),
                rep.travelled
            );
        }
        // A walk's leg through the hub, as scripts/check-world-walk.sh reads it.
        for (f, rep) in flows
            .iter()
            .flat_map(|f| f.reports.iter().map(move |r| (f, r)))
        {
            let Some(w) = &rep.walk else { continue };
            let zones: Vec<String> = w
                .zones
                .iter()
                .map(|(secs, key)| format!("{key}@{secs:.1}"))
                .collect();
            println!(
                "walked {}: done={} secs={:.1} run={:.1} along={:.0} of={:.0} travelled={:.0} ground_5s={:.0} ground_5s_along={:.0} ground_1s={:.0} ground_1s_along={:.0} snapshot_wait_ms={:.0} corrections={} unexplained={} max_correction={:.1} max_gap_ticks={} snapshots={} zones={} sessions={} asked=[{}]",
                rep.name,
                w.done as u8,
                w.secs,
                w.run_speed,
                w.progress,
                w.length,
                rep.travelled,
                w.ground_5s,
                w.ground_5s_along,
                w.ground_1s,
                w.ground_1s_along,
                w.snapshot_wait_ms,
                rep.client.corrections,
                rep.client.corrections_unexplained,
                rep.client.max_correction,
                rep.client.max_gap,
                rep.client.snapshots,
                zones.join(","),
                f.zones.join(","),
                rep.asked.join("; ")
            );
        }
        for rep in &reports {
            for line in rep.journey.iter().flat_map(|j| j.lines(&rep.name)) {
                println!("{line}");
            }
            if !rep.fixtures.is_empty() {
                let states: Vec<String> = rep.fixtures.iter().map(u8::to_string).collect();
                println!("doors {}: {}", rep.name, states.join(","));
            }
        }
        for rep in reports
            .iter()
            .filter(|r| r.squad_max > 0 || !r.cleared.is_empty())
        {
            println!("{}", raid_line(rep));
        }
        for (rep, l) in reports.iter().filter_map(|r| r.lure.map(|l| (r, l))) {
            println!(
                "lure {}: held_at=[{}] stood={:.1} came={:.0} out={:.0} over={:.0} at_the_door={} deaths={}",
                rep.name,
                rep.held_at.join(","),
                l.stood,
                l.came,
                l.out,
                l.over,
                l.at_the_door,
                rep.own_deaths
            );
        }
        for f in flows.iter().filter(|_| !swarm || args.hire > 0) {
            println!(
                "character {}: squad=[{}] coin={} items=[{}] trials=[{}]",
                f.character,
                f.squad.join(","),
                f.coin,
                f.items.join(","),
                f.trials.join(",")
            );
        }
        if reports.is_empty() {
            // Nobody entered a zone (--secs 0): the listing or the hiring was the trip.
            println!("hub bots={} completed={}", count, flows.len());
            return Ok(());
        }
        let n = reports.len().max(1) as f64;
        println!(
            "hub bots={} completed={} stalls_opened={} stalls_seen_max={} wearing_a_model={} models_seen_max={} roster_max={} revocations_max={} rx_bytes_per_s_avg={:.0} tx_bytes_per_s_avg={:.0} corrections_avg={:.2} unexplained_max={}",
            count,
            flows.len(),
            reports.iter().filter(|r| r.stall_opened).count(),
            reports.iter().map(|r| r.stalls_seen).max().unwrap_or(0),
            reports.iter().filter(|r| r.own_model.is_some()).count(),
            reports.iter().map(|r| r.models_seen).max().unwrap_or(0),
            reports.iter().map(|r| r.roster).max().unwrap_or(0),
            reports.iter().map(|r| r.revocations).max().unwrap_or(0),
            reports.iter().map(|r| r.rx_bytes_per_s()).sum::<f64>() / n,
            reports.iter().map(|r| r.tx_bytes_per_s()).sum::<f64>() / n,
            reports
                .iter()
                .map(|r| r.client.corrections as f64)
                .sum::<f64>()
                / n,
            reports
                .iter()
                .map(|r| r.client.corrections_unexplained)
                .max()
                .unwrap_or(0),
        );
        return Ok(());
    }
    let web = match &args.web {
        Some(url) => {
            let cert_sha256 = match &args.web_cert {
                Some(hex) => Some(
                    gm_model_hex(hex)
                        .ok_or_else(|| anyhow::anyhow!("--web-cert: 64 hex digits"))?,
                ),
                None => None,
            };
            Some(gm_net::control::WebAddr {
                url: url.clone(),
                cert_sha256,
            })
        }
        None => None,
    };
    // Bots on the web listener need no QUIC certificate.
    let cert = match &web {
        Some(_) => None,
        None => Some(CertificateDer::from(std::fs::read(&args.cert)?)),
    };
    let world: World = match land {
        None => World::Map(Arc::new(Bsp::load(&args.map)?)),
        Some(land) => World::Land(land),
    };
    let bind: SocketAddr = if args.connect.is_ipv4() {
        "0.0.0.0:0".parse().unwrap()
    } else {
        "[::]:0".parse().unwrap()
    };
    let mut endpoint = quinn::Endpoint::client(bind)?;
    if let Some(cert) = cert {
        endpoint.set_default_client_config(client_config(&[cert])?);
    }

    let mut set = tokio::task::JoinSet::new();
    for i in 0..args.bots {
        let endpoint = endpoint.clone();
        let world = world.clone();
        let cfg = BotConfig {
            name: match aim_of(&args.aims, i) {
                gm_bot::AimModel::Brain => format!("bot{i:02}"),
                model => format!("{model:?}{i:02}").to_lowercase(),
            },
            seed: args.seed * 1000 + i as u64,
            behaviour: behaviour_of(&args.behaviours, i),
            rate: TickRate::COMBAT,
            run_ticks: 0,
            build: (!args.builds.is_empty()).then(|| args.builds[i % args.builds.len()].clone()),
            team: if args.teams.is_empty() {
                0
            } else {
                args.teams[i % args.teams.len()]
            },
            counter_pick: args.counter_pick,
            travel_to: None,
            travel_after_ticks: 0,
            stall_tile: None,
            aim: aim_of(&args.aims, i),
            report_after_ticks: if i == 0 {
                (args.report_after * 64) as u32
            } else {
                0
            },
            say: say_of(&args, i),
            social: Default::default(),
        };
        let secs = args.secs;
        let web = web.clone();
        set.spawn(async move {
            let stop = tokio::time::sleep(Duration::from_secs(secs));
            match web {
                Some(web) => {
                    gm_bot::run_bot_web(&web, cfg, Vec::new(), move |_| Ok(world.clone()), stop)
                        .await
                        .map(|(report, _, _)| report)
                }
                None => run_bot(&endpoint, args.connect, cfg, world, stop).await,
            }
        });
    }
    let mut reports = Vec::new();
    while let Some(r) = set.join_next().await {
        match r? {
            Ok(rep) => reports.push(rep),
            Err(e) => eprintln!("bot failed: {e:#}"),
        }
    }
    endpoint.wait_idle().await;

    if reports.is_empty() {
        anyhow::bail!("no bot completed");
    }
    let n = reports.len() as f64;
    let avg = |f: &dyn Fn(&gm_bot::BotReport) -> f64| reports.iter().map(f).sum::<f64>() / n;
    let max = |f: &dyn Fn(&gm_bot::BotReport) -> f64| reports.iter().map(f).fold(0.0, f64::max);
    println!("bots={} secs={:.1}", reports.len(), avg(&|r| r.secs));
    println!(
        "bytes/s per bot: tx avg {:.0} max {:.0} | rx avg {:.0} max {:.0}",
        avg(&|r| r.tx_bytes_per_s()),
        max(&|r| r.tx_bytes_per_s()),
        avg(&|r| r.rx_bytes_per_s()),
        max(&|r| r.rx_bytes_per_s())
    );
    println!(
        "rtt ms avg {:.1} | snapshots avg {:.0} | gaps avg {:.1} max_gap {} | corrections avg {:.2} max_corr {:.1} u",
        avg(&|r| r.rtt_ms),
        avg(&|r| r.client.snapshots as f64),
        avg(&|r| r.client.gaps as f64),
        reports.iter().map(|r| r.client.max_gap).max().unwrap_or(0),
        avg(&|r| r.client.corrections as f64),
        max(&|r| r.client.max_correction as f64)
    );
    println!(
        "unknown_baseline {} decode_errors {} send_failures {} kills_seen {} own_kills {} own_deaths {}",
        reports
            .iter()
            .map(|r| r.client.unknown_baseline)
            .sum::<u64>(),
        reports.iter().map(|r| r.client.decode_errors).sum::<u64>(),
        reports.iter().map(|r| r.send_failures).sum::<u64>(),
        reports.iter().map(|r| r.kills_seen).max().unwrap_or(0),
        reports.iter().map(|r| r.own_kills).sum::<u32>(),
        reports.iter().map(|r| r.own_deaths).sum::<u32>()
    );
    print_heard(&reports.iter().collect::<Vec<_>>());
    for r in reports
        .iter()
        .filter(|r| r.squad_max > 0 || !r.cleared.is_empty())
    {
        println!("{}", raid_line(r));
    }
    // On land: each walk, and the wanderers' turns.
    let mut walks: Vec<&gm_bot::BotReport> = reports.iter().filter(|r| r.walk.is_some()).collect();
    walks.sort_by(|a, b| a.name.cmp(&b.name));
    for r in walks
        .iter()
        .take(if walks.len() > 8 { 0 } else { usize::MAX })
    {
        let w = r.walk.as_ref().unwrap();
        println!(
            "walk {}: way={} done={} ends={} secs={:.1} along={:.0} of {:.0} u slowest_half_s={:.0} u/s off={:.1} u end={:.0},{:.0},{:.0} to_end={:.1} u corrections={} unexplained={} travelled={:.0} u",
            r.name,
            w.way,
            w.done,
            w.ends,
            w.secs,
            w.progress,
            w.length,
            w.slowest,
            w.off,
            w.end[0],
            w.end[1],
            w.end[2],
            w.to_end,
            r.client.corrections,
            r.client.corrections_unexplained,
            r.travelled
        );
    }
    if args.land.is_some() {
        let mins = avg(&|r| r.secs) / 60.0;
        println!(
            "land: walkers {} done {} | corrections a bot a minute {:.3} unexplained {:.3} (max {}) | travelled avg {:.0} u | wander refused {} stood {} | others seen max {}",
            walks.len(),
            walks
                .iter()
                .filter(|r| r.walk.as_ref().is_some_and(|w| w.done))
                .count(),
            avg(&|r| r.client.corrections as f64) / mins.max(1e-6),
            avg(&|r| r.client.corrections_unexplained as f64) / mins.max(1e-6),
            reports
                .iter()
                .map(|r| r.client.corrections_unexplained)
                .max()
                .unwrap_or(0),
            avg(&|r| r.travelled as f64),
            reports.iter().map(|r| r.wander_refused).sum::<u32>(),
            reports.iter().map(|r| r.wander_stood).sum::<u32>(),
            reports.iter().map(|r| r.others_seen_max).max().unwrap_or(0),
        );
    }
    let respecs: u32 = reports.iter().map(|r| r.respecs).sum();
    if respecs > 0 {
        let mut finals: Vec<&str> = reports.iter().map(|r| r.final_build.as_str()).collect();
        finals.sort_unstable();
        println!("respecs {respecs}; final builds {finals:?}");
    }
    Ok(())
}

/// A way's points: a line `x y` each (units of the land's frame); `#` begins a comment.
fn read_way(path: &std::path::Path) -> anyhow::Result<Vec<glam::Vec2>> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
    let mut pts = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let xy: Vec<f32> = line
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|e| anyhow::anyhow!("{} line {}: {e}", path.display(), n + 1))?;
        match xy[..] {
            [x, y] => pts.push(glam::Vec2::new(x, y)),
            _ => anyhow::bail!("{} line {}: wants `x y`", path.display(), n + 1),
        }
    }
    if pts.len() < 2 {
        anyhow::bail!("{}: a way is two points or more", path.display());
    }
    Ok(pts)
}

/// What bot `i` says in the chat, and every how many seconds: the first bot only.
fn say_of(args: &Args, i: usize) -> Option<(String, f32)> {
    match (&args.say, i) {
        (Some(line), 0) => Some((line.clone(), args.say_every.max(1) as f32)),
        _ => None,
    }
}

/// What the bots heard in the chat: one line each, for whoever scripted the run.
fn print_heard(reports: &[&gm_bot::BotReport]) {
    for r in reports {
        for (from, text) in &r.heard {
            println!("heard: {} from {from}: {text}", r.name);
        }
    }
}

/// The behaviour of bot `i`: the list cycled, a wanderer without one.
fn behaviour_of(behaviours: &[Behaviour], i: usize) -> Behaviour {
    if behaviours.is_empty() {
        Behaviour::Wander
    } else {
        behaviours[i % behaviours.len()]
    }
}

/// The aim model of bot `i`: the list cycled, the brain's own view without one.
fn aim_of(aims: &[gm_bot::AimModel], i: usize) -> gm_bot::AimModel {
    if aims.is_empty() {
        gm_bot::AimModel::Brain
    } else {
        aims[i % aims.len()]
    }
}

/// 64 hex digits as 32 bytes.
fn gm_model_hex(hex: &str) -> Option<[u8; 32]> {
    let hex = hex.as_bytes();
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, pair) in hex.chunks_exact(2).enumerate() {
        let s = std::str::from_utf8(pair).ok()?;
        out[i] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::character_of;

    #[test]
    fn a_swarm_s_bots_are_named_from_the_list_and_numbered_past_it() {
        let names = vec!["Dario".to_string(), "Iva".to_string()];
        assert_eq!(character_of(&names, "Walker{i}", 0), "Dario");
        assert_eq!(character_of(&names, "Walker{i}", 1), "Iva");
        assert_eq!(character_of(&names, "Walker{i}", 2), "Walker002");
        assert_eq!(character_of(&[], "Keeper", 0), "Keeper");
    }
}
