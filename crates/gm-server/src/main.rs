//! gm-server binary: bind a QUIC endpoint, write the zone certificate for clients, run the zone.
#![forbid(unsafe_code)]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gm_core::tick::TickRate;
use gm_net::transport::{Identity, server_config, web_transport_config};
use gm_server::{ZoneConfig, ZoneWorld};
use tracing::info;

struct Args {
    map: PathBuf,
    /// A land's directory in place of a map (docs/WORLD.md 5, 14), and the places its
    /// arrivals are put at in turn.
    land: Option<PathBuf>,
    arrive_at: Vec<String>,
    /// On land, for development: creature posts (`gm_creature` entities) to stand beside the
    /// land's own, read from an entities file (docs/WORLD.md 7, "Minds on land").
    posts: Option<PathBuf>,
    map_given: bool,
    /// On land: the open sky's numbers (WORLD.md 6), and its probe of what a line of sight
    /// would hide.
    sky: gm_server::sky::OpenSky,
    sky_probe: bool,
    content: PathBuf,
    default_build: String,
    listen: SocketAddr,
    hub: Option<SocketAddr>,
    hub_cert: PathBuf,
    zone_id: String,
    zone_secret: String,
    public_addr: Option<SocketAddr>,
    cert_out: PathBuf,
    hz: u32,
    report_secs: u64,
    ticks: Option<u64>,
    max_players: usize,
    seed: u64,
    wild: bool,
    /// `--peace-for-unbound`: a wild map keeps peace for the unbound (WORLD.md 16).
    peace_for_unbound: bool,
    /// `--behind-a-door`: the hub gives the zone by name only to one whose place is in it.
    behind_a_door: bool,
    /// `--friendly`, `--no-friendly`: whether the whole zone is friendly ground; unsaid, a
    /// zone at the town's rate is.
    friendly: Option<bool>,
    arrive_at_entry: bool,
    squads: bool,
    recruits: Vec<String>,
    lend_in: Vec<String>,
    lend_after: Vec<String>,
    lend_most: Option<usize>,
    lend_idle: Option<u64>,
    requires: Vec<String>,
    /// A WebTransport listener for browsers beside the QUIC one (WEB.md 2).
    web_listen: Option<SocketAddr>,
    web_cert: Option<PathBuf>,
    web_key: Option<PathBuf>,
    web_url: Option<String>,
    web_origins: Vec<String>,
    web_info_out: Option<PathBuf>,
    /// Record fights between players and reports here (ANTICHEAT.md 3).
    replay_dir: Option<PathBuf>,
    replay_mb_per_hour: u64,
    /// The least trust tier the zone admits (ANTICHEAT.md 6).
    min_trust: i16,
    /// Characters that are game masters here whatever the hub says (GM.md 1).
    gm: Vec<String>,
    /// `--keeper-look NAME=LOOK` (repeatable): the stall of the character NAME is kept by
    /// somebody drawn in the official look LOOK (CONTENT.md 3.2: a trader's).
    keeper_looks: Vec<(String, String)>,
    /// Where the game masters' tuning is kept between runs (GM.md 3).
    tuning: Option<PathBuf>,
    /// How long a lost raider's place is kept (START.md 5, "Doors"), in place of the row's:
    /// for a gate whose bots end their sessions and come again for a new dungeon.
    raid_empty: Option<u16>,
}

const USAGE: &str = "gm-server [--map PATH | --land DIR [--arrive-at PLACE,PLACE,...] [--posts ENTITIES] [--sky-k N] [--sky-far UNITS] [--sky-full N] [--sky-probe]] [--content DIR] [--default-build NAME] [--listen ADDR] \
[--cert-out PATH] [--hz 64|20] [--report-secs N] [--ticks N] [--max-players N] [--seed N] \
[--wild] [--peace-for-unbound] [--friendly|--no-friendly] [--arrive-at-entry] [--squads] [--recruits BUILD,BUILD,... [--lend-in ZONE,ZONE,... [--lend-after TRIAL,TRIAL,...] [--lend-most N [--lend-idle SECS]]]] \
[--hub ADDR --hub-cert PATH --zone-id NAME --zone-secret S [--public-addr ADDR] \
[--requires TRIAL,TRIAL,...] [--behind-a-door]] \
[--web-listen ADDR [--web-cert PEM --web-key PEM] [--web-url https://HOST:PORT] [--web-origin ORIGIN]... \
[--web-info-out PATH]] [--replay-dir DIR [--replay-mb-per-hour N]] [--min-trust N] \
[--gm NAME,NAME,...] [--keeper-look NAME=LOOK]... [--tuning FILE] [--raid-empty-secs N]   (env: GM_ZONE_SECRET)";

/// A comma-separated list of names.
fn names(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        map: PathBuf::from("assets/maps/built/test_room.bsp"),
        land: None,
        arrive_at: Vec::new(),
        posts: None,
        map_given: false,
        sky: Default::default(),
        sky_probe: false,
        content: PathBuf::from("assets/content"),
        default_build: "blade".into(),
        listen: "127.0.0.1:4433".parse().unwrap(),
        hub: None,
        hub_cert: PathBuf::from("hub-cert.der"),
        zone_id: "arena".into(),
        zone_secret: std::env::var("GM_ZONE_SECRET").unwrap_or_default(),
        public_addr: None,
        cert_out: PathBuf::from("zone-cert.der"),
        hz: TickRate::COMBAT.hz(),
        report_secs: 5,
        ticks: None,
        max_players: 64,
        seed: 1,
        wild: false,
        peace_for_unbound: false,
        behind_a_door: false,
        friendly: None,
        arrive_at_entry: false,
        squads: false,
        recruits: Vec::new(),
        lend_in: Vec::new(),
        lend_after: Vec::new(),
        lend_most: None,
        lend_idle: None,
        requires: Vec::new(),
        web_listen: None,
        web_cert: None,
        web_key: None,
        web_url: None,
        web_origins: Vec::new(),
        web_info_out: None,
        replay_dir: None,
        replay_mb_per_hour: 512,
        min_trust: 0,
        gm: Vec::new(),
        keeper_looks: Vec::new(),
        tuning: None,
        raid_empty: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--map" => {
                args.map = PathBuf::from(value("--map")?);
                args.map_given = true;
            }
            "--land" => args.land = Some(PathBuf::from(value("--land")?)),
            "--arrive-at" => args.arrive_at = names(&value("--arrive-at")?),
            "--posts" => args.posts = Some(PathBuf::from(value("--posts")?)),
            "--sky-k" => {
                args.sky.k = value("--sky-k")?
                    .parse()
                    .map_err(|e| format!("--sky-k: {e}"))?
            }
            "--sky-full" => {
                args.sky.full = value("--sky-full")?
                    .parse()
                    .map_err(|e| format!("--sky-full: {e}"))?
            }
            "--sky-far" => {
                args.sky.far = value("--sky-far")?
                    .parse()
                    .map_err(|e| format!("--sky-far: {e}"))?
            }
            "--sky-probe" => args.sky_probe = true,
            "--content" => args.content = PathBuf::from(value("--content")?),
            "--default-build" => args.default_build = value("--default-build")?,
            "--hub" => args.hub = Some(value("--hub")?.parse().map_err(|e| format!("--hub: {e}"))?),
            "--hub-cert" => args.hub_cert = PathBuf::from(value("--hub-cert")?),
            "--zone-id" => args.zone_id = value("--zone-id")?,
            "--zone-secret" => args.zone_secret = value("--zone-secret")?,
            "--public-addr" => {
                args.public_addr = Some(
                    value("--public-addr")?
                        .parse()
                        .map_err(|e| format!("--public-addr: {e}"))?,
                )
            }
            "--listen" => {
                args.listen = value("--listen")?
                    .parse()
                    .map_err(|e| format!("--listen: {e}"))?
            }
            "--cert-out" => args.cert_out = PathBuf::from(value("--cert-out")?),
            "--hz" => args.hz = value("--hz")?.parse().map_err(|e| format!("--hz: {e}"))?,
            "--report-secs" => {
                args.report_secs = value("--report-secs")?
                    .parse()
                    .map_err(|e| format!("--report-secs: {e}"))?
            }
            "--ticks" => {
                args.ticks = Some(
                    value("--ticks")?
                        .parse()
                        .map_err(|e| format!("--ticks: {e}"))?,
                )
            }
            "--max-players" => {
                args.max_players = value("--max-players")?
                    .parse()
                    .map_err(|e| format!("--max-players: {e}"))?
            }
            "--seed" => {
                args.seed = value("--seed")?
                    .parse()
                    .map_err(|e| format!("--seed: {e}"))?
            }
            "--wild" => args.wild = true,
            "--peace-for-unbound" => args.peace_for_unbound = true,
            "--behind-a-door" => args.behind_a_door = true,
            "--friendly" => args.friendly = Some(true),
            "--no-friendly" => args.friendly = Some(false),
            "--arrive-at-entry" => args.arrive_at_entry = true,
            "--squads" => args.squads = true,
            "--recruits" => args.recruits = names(&value("--recruits")?),
            "--lend-in" => args.lend_in = names(&value("--lend-in")?),
            "--lend-after" => args.lend_after = names(&value("--lend-after")?),
            "--lend-most" => {
                args.lend_most = Some(
                    value("--lend-most")?
                        .parse()
                        .map_err(|e| format!("--lend-most: {e}"))?,
                )
            }
            "--lend-idle" => {
                args.lend_idle = Some(
                    value("--lend-idle")?
                        .parse()
                        .map_err(|e| format!("--lend-idle: {e}"))?,
                )
            }
            "--requires" => args.requires = names(&value("--requires")?),
            "--gm" => args.gm = names(&value("--gm")?),
            "--keeper-look" => {
                let v = value("--keeper-look")?;
                let (name, look) = v
                    .rsplit_once('=')
                    .ok_or(format!("--keeper-look {v}: wants NAME=LOOK"))?;
                args.keeper_looks.push((name.to_string(), look.to_string()));
            }
            "--raid-empty-secs" => {
                args.raid_empty = Some(
                    value("--raid-empty-secs")?
                        .parse()
                        .map_err(|e| format!("--raid-empty-secs: {e}"))?,
                )
            }
            "--tuning" => args.tuning = Some(PathBuf::from(value("--tuning")?)),
            "--web-listen" => {
                args.web_listen = Some(
                    value("--web-listen")?
                        .parse()
                        .map_err(|e| format!("--web-listen: {e}"))?,
                )
            }
            "--web-cert" => args.web_cert = Some(PathBuf::from(value("--web-cert")?)),
            "--web-key" => args.web_key = Some(PathBuf::from(value("--web-key")?)),
            "--web-url" => args.web_url = Some(value("--web-url")?),
            "--web-origin" => args.web_origins.push(value("--web-origin")?),
            "--web-info-out" => args.web_info_out = Some(PathBuf::from(value("--web-info-out")?)),
            "--replay-dir" => args.replay_dir = Some(PathBuf::from(value("--replay-dir")?)),
            "--replay-mb-per-hour" => {
                args.replay_mb_per_hour = value("--replay-mb-per-hour")?
                    .parse()
                    .map_err(|e| format!("--replay-mb-per-hour: {e}"))?
            }
            "--min-trust" => {
                args.min_trust = value("--min-trust")?
                    .parse()
                    .map_err(|e| format!("--min-trust: {e}"))?
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    if args.hz == 0 {
        return Err("--hz must be positive".into());
    }
    if args.land.is_some() && args.map_given {
        return Err("a zone runs on a map or on a land: --map or --land".into());
    }
    if args.land.is_none()
        && (!args.arrive_at.is_empty()
            || args.posts.is_some()
            || args.sky_probe
            || args.sky != gm_server::sky::OpenSky::default())
    {
        return Err("--arrive-at, --posts and --sky-* are a land's: they need --land".into());
    }
    if args.sky.far.is_nan() || args.sky.far <= 0.0 {
        return Err("--sky-far must be positive".into());
    }
    // Squads walk a land since 2026-12-27 (COMPANIONS.md 3.4): a land lends its recruits
    // only inside the zones of it that `--lend-in` names (Monastery Valley), a map everywhere.
    if args.land.is_some() && !args.recruits.is_empty() && args.lend_in.is_empty() {
        return Err(
            "--recruits on a land needs --lend-in ZONE: the zones of the land that lend".into(),
        );
    }
    if !args.lend_in.is_empty() && (args.land.is_none() || args.recruits.is_empty()) {
        return Err("--lend-in is a land's, with --recruits".into());
    }
    if !args.lend_after.is_empty() && args.lend_in.is_empty() {
        return Err("--lend-after goes with --lend-in".into());
    }
    if args.lend_most.is_some() && args.lend_in.is_empty() {
        return Err("--lend-most goes with --lend-in".into());
    }
    if args.lend_idle.is_some() && args.lend_most.is_none() {
        return Err("--lend-idle goes with --lend-most".into());
    }
    if args.web_cert.is_some() != args.web_key.is_some() {
        return Err("--web-cert and --web-key go together".into());
    }
    if args.web_listen.is_none()
        && (args.web_cert.is_some() || args.web_url.is_some() || !args.web_origins.is_empty())
    {
        return Err("--web-cert, --web-url and --web-origin need --web-listen".into());
    }
    Ok(args)
}

/// This process's resident memory now (Linux; 0 elsewhere).
fn rss_bytes() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            let line = s.lines().find(|l| l.starts_with("VmRSS:"))?;
            let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
            Some(kb * 1024)
        })
        .unwrap_or(0)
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
            eprintln!("gm-server: {e}");
            std::process::exit(2);
        }
    };
    let world = Arc::new(match &args.land {
        None => ZoneWorld::load(&args.map)?,
        Some(dir) => {
            let (mut world, secs) = ZoneWorld::load_land(dir)?;
            if let Some(path) = &args.posts {
                let added = world.add_posts(path)?;
                info!(file = %path.display(), posts = added, "development posts on the land");
            }
            let land = world.land().expect("a land");
            info!(
                dir = %dir.display(),
                tiles = land.ground().tiles().len(),
                solids = land.solids().len(),
                pieces = land.pieces().len(),
                places = land.places().len(),
                spawns = world.spawns.len(),
                load_s = format_args!("{secs:.2}"),
                rss_mb = format_args!("{:.1}", rss_bytes() as f64 / 1048576.0),
                "land loaded"
            );
            // (gm-core's arrival and respawn take a spawn of the world, and a world without
            // one would fail at its first arrival: review RW2, N7c.)
            if world.spawns.is_empty() {
                anyhow::bail!(
                    "the land in {} has no spawn (`info_player_start` or `gm_spawn`) to put a body at",
                    dir.display()
                );
            }
            for place in &args.arrive_at {
                if world.spawns_of(place).is_empty() {
                    anyhow::bail!(
                        "--arrive-at {place}: no zone or area of the land of that name has a spawn"
                    );
                }
            }
            for place in &args.lend_in {
                if !world
                    .land()
                    .is_some_and(|l| l.zones().iter().any(|z| &z.key == place))
                {
                    anyhow::bail!("--lend-in {place}: the land has no zone of that name");
                }
            }
            world
        }
    });
    let rate = TickRate::new(args.hz);
    let content = gm_content::words::load_named(&args.content, rate)?;
    let looks = gm_content::looks::Looks::load_dir(&args.content)?;
    if content.build(&args.default_build).is_none() {
        anyhow::bail!(
            "default build {:?} is not in {}",
            args.default_build,
            args.content.display()
        );
    }
    info!(
        abilities = content.abilities.len(),
        builds = content.builds.len(),
        creatures = content.creatures.len(),
        trials = content.trials.len(),
        dir = %args.content.display(),
        "content loaded"
    );
    // What the squads and the gate are made of has to exist before anybody joins.
    for name in &args.recruits {
        if content.build(name).is_none() {
            anyhow::bail!(
                "recruit build {name:?} is not in {}",
                args.content.display()
            );
        }
    }
    for key in args.requires.iter().chain(&args.lend_after) {
        if !content.trials.iter().any(|t| &t.key == key) {
            anyhow::bail!("trial {key:?} is not in {}", args.content.display());
        }
    }
    for post in &world.creature_posts {
        if content.creature(&post.creature).is_none() {
            anyhow::bail!(
                "the map posts a creature {:?} that is not in {}",
                post.creature,
                args.content.display()
            );
        }
    }
    if !args.recruits.is_empty() && !args.squads {
        anyhow::bail!("--recruits needs --squads");
    }
    if args.min_trust != 0 && args.hub.is_none() {
        anyhow::bail!("--min-trust needs --hub: the hub is what knows accounts");
    }
    if !args.requires.is_empty() && args.hub.is_none() {
        anyhow::bail!("--requires needs --hub: the hub is what remembers trials");
    }
    // A map that posts creatures is a wild zone (COMPANIONS.md 3.1).
    let wild = args.wild || !world.creature_posts.is_empty();
    let identity = Identity::generate(&["localhost"])?;
    std::fs::write(&args.cert_out, identity.cert_der())?;
    info!(cert = %args.cert_out.display(), "zone certificate written; clients pass it with --cert");
    let endpoint = quinn::Endpoint::server(server_config(&identity)?, args.listen)?;
    info!(listen = %endpoint.local_addr()?, map = %world.name, hash = format_args!("{:016x}", world.hash), "listening");
    let (web, web_addr) = match args.web_listen {
        Some(listen) => {
            let (endpoint, addr) = gm_net::link::web_listener(
                listen,
                args.web_cert.as_deref().zip(args.web_key.as_deref()),
                args.web_url.clone(),
                web_transport_config(),
            )
            .await?;
            if args.web_origins.is_empty() {
                tracing::warn!("the web listener accepts sessions from any origin (--web-origin)");
            }
            if let Some(path) = &args.web_info_out {
                std::fs::write(path, gm_net::link::web_info_json(&addr))?;
            }
            let listener = gm_server::WebListener {
                endpoint,
                origins: args.web_origins.clone(),
            };
            (Some(listener), Some(addr))
        }
        None => (None, None),
    };
    let hub = match args.hub {
        Some(addr) => {
            if args.zone_secret.is_empty() {
                anyhow::bail!("--zone-secret (or GM_ZONE_SECRET) is required with --hub");
            }
            let cert_der = std::fs::read(&args.hub_cert)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", args.hub_cert.display()))?;
            Some(
                gm_server::HubLink::connect(gm_server::HubLinkConfig {
                    addr,
                    cert_der,
                    zone: args.zone_id.clone(),
                    secret: args.zone_secret.clone(),
                    map: world.name.clone(),
                    map_hash: world.hash,
                    public_addr: args.public_addr.unwrap_or(endpoint.local_addr()?),
                    zone_cert_der: identity.cert_der().to_vec(),
                    web: web_addr.clone(),
                    min_trust: args.min_trust,
                    requires: args.requires.clone(),
                    max_players: args.max_players as u32,
                })
                .await?,
            )
        }
        None => None,
    };
    // A zone behind a door says so to the hub once (HUB.md 3.5).
    if args.behind_a_door {
        match &hub {
            Some(link) => link.behind_a_door().await?,
            None => anyhow::bail!("--behind-a-door needs --hub: the hub is what keeps the door"),
        }
    }

    let cfg = ZoneConfig {
        rate,
        open: true,
        seed: args.seed,
        max_players: args.max_players,
        report_every: Duration::from_secs(args.report_secs.max(1)),
        max_ticks: args.ticks,
        report_tx: None,
        content,
        looks,
        default_build: args.default_build,
        hub,
        wild,
        peace_for_unbound: args.peace_for_unbound,
        // A zone at the town's rate is a town (SKILLS.md 2.2), unless it is said otherwise.
        friendly: args.friendly.unwrap_or(rate == TickRate::TOWN),
        arrive_at_entry: args.arrive_at_entry,
        arrive_at: args.arrive_at,
        sky: args.sky,
        sky_probe: args.sky_probe,
        squads: args.squads,
        recruits: args.recruits,
        lend_in: args.lend_in,
        lend_after: args.lend_after,
        lend_most: args.lend_most,
        lend_idle: Duration::from_secs(args.lend_idle.unwrap_or(180)),
        replay: args.replay_dir.map(|dir| gm_server::ReplayConfig {
            dir,
            bytes_per_hour: args.replay_mb_per_hour * 1024 * 1024,
            zone: args.zone_id.clone(),
        }),
        gear_after_fight: gm_server::GEAR_AFTER_FIGHT,
        gm_names: args.gm,
        keeper_looks: args.keeper_looks,
        tuning_file: args.tuning,
        raid_empty: args.raid_empty,
        build_patience: gm_server::HUB_PATIENCE,
    };
    let shutdown = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    let report = gm_server::run_with_web(cfg, world, endpoint, web, shutdown).await?;
    info!(
        ticks = report.tick,
        joins = report.joins,
        executed_frames = report.executed_frames,
        starved_ticks = report.starved_ticks,
        hits = report.hits_melee + report.hits_projectile + report.hits_area,
        kills = report.kills,
        team_kills = ?report.team_kills,
        max_tx_bps = format_args!("{:.0}", report.max_tx_bytes_per_player_s),
        max_rx_bps = format_args!("{:.0}", report.max_rx_bytes_per_player_s),
        encounters_cleared = report.encounters_cleared,
        encounters_reset = report.encounters_reset,
        trials_passed = report.trials_passed,
        questions_answered = report.questions_answered,
        "final report"
    );
    Ok(())
}
