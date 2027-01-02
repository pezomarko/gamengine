use super::*;

/// What the command line (or the page) already said of the way in (CLIENT.md 2): with a
/// user and a password the screens are taken by themselves as far as it reaches.
pub(super) fn auto_of(opts: &Options) -> Option<Auto> {
    (!opts.user.is_empty()).then(|| Auto {
        email: opts.user.clone(),
        password: opts.password.clone(),
        register: opts.register,
        character: opts.character.clone(),
        preset: opts.build.clone(),
        zone: opts.zone.clone(),
    })
}

/// What a client is started with besides its map (CLIENT.md 2).
pub(super) struct Start {
    pub(super) online: Option<Online>,
    pub(super) hub: Option<Hub>,
    pub(super) front: Option<Front>,
    pub(super) settings: Settings,
    pub(super) map_hash: u64,
    pub(super) ui_script: Option<UiScript>,
    /// The content bundle (CONTENT.md 6), or a client without one.
    pub(super) content: Content,
}

pub(super) fn app(opts: Options, bsp: Bsp, palette: world::Palette, sim: Sim, start: Start) -> App {
    // What decides how fine the world is drawn (CONTENT.md 15.2), before its first map
    // goes on the GPU: a phone never takes the level above the base chain.
    crate::art::set_phone(opts.touch);
    crate::art::set_quality(crate::art::Quality::of(start.settings.world_detail));
    let mesh = world::build(&bsp, &palette);
    crate::marks::mark("mesh");
    let faces_total = mesh
        .face_ranges
        .iter()
        .filter(|r| r.index_count > 0)
        .count();
    let viewport = if opts.third_person {
        Viewport::Third
    } else {
        Viewport::First
    };
    let touch = opts.touch;
    let now = Instant::now();
    #[allow(unused_mut)]
    let mut sound = crate::sound::Sound::new(
        start.settings.volume,
        start.settings.mute,
        opts.sound_dump.clone(),
    );
    sound.set_ambience(start.settings.ambience);
    // The recorded sounds (SOUND.md 2.3): natively decoded beside the start, in a browser
    // fetched behind the first session's files.
    #[cfg(not(target_arch = "wasm32"))]
    sound.samples_from(crate::install_root().join(&opts.assets));
    #[cfg(target_arch = "wasm32")]
    sound.samples_from(&opts.assets);
    // The music's bank and streams, from the installation (MUSIC.md 4.3), unless "no music";
    // in a browser fetched behind the first session's files (WEB.md 4).
    #[cfg(not(target_arch = "wasm32"))]
    sound.music.start(
        crate::install_root().join(&opts.assets),
        start.settings.music,
        start.settings.no_music,
    );
    #[cfg(target_arch = "wasm32")]
    sound
        .music
        .start(&opts.assets, start.settings.music, start.settings.no_music);
    App {
        content: start.content,
        screens: Screens {
            front_up: start.front.is_some() && start.online.is_none(),
            title: None,
            walk: None,
            front: start.front,
            menu: None,
            chat: Chat::default(),
            notices: Default::default(),
            tally: Default::default(),
            cards: Default::default(),
            moments: Default::default(),
            lessons: Default::default(),
            bag: None,
            smithy: None,
            forge: None,
            rack: None,
            people: None,
            #[cfg(not(target_arch = "wasm32"))]
            gm_page: None,
            character_page: None,
            journey: None,
            ui: UiState::default(),
            ui_input: UiInput::default(),
            ui_script: start.ui_script,
            was_up: false,
            ui_drawn: false,
            #[cfg(not(target_arch = "wasm32"))]
            shot: None,
            #[cfg(not(target_arch = "wasm32"))]
            burst: None,
        },
        doll: DollSpin::default(),
        session: Session {
            hub: start.hub,
            account: None,
            character: None,
            hub_touched: now,
            leaving: Vec::new(),
            zone_ended: None,
        },
        sound,
        prefs: Prefs {
            kept: start.settings.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            path: None,
        },
        settings: start.settings,
        world: World {
            mesh: Some(mesh),
            palette,
            pending_map: None,
            pending_land: None,
            faces_total,
            map_hash: start.map_hash,
        },
        #[cfg(target_arch = "wasm32")]
        web: Web {
            pending_gpu: Default::default(),
            pending_fetch: Default::default(),
            land_wait: None,
            land_placed: false,
            land_at: None,
            land_wanted: None,
            pending_title: Default::default(),
            first_frame_ms: 0.0,
            was_locked: false,
            told: String::new(),
            told_field: None,
            told_fields: Vec::new(),
            asks_to_save: false,
        },
        opts,
        window: None,
        backdrop: Backdrop::of(&bsp),
        forges: bsp.forge_posts(),
        shrines: bsp.points("gm_shrine"),
        waters: super::shrine::Shrines::of(&bsp),
        campfires: bsp.points("gm_campfire"),
        doors: Default::default(),
        racks: rack_view::racks_of(&bsp),
        altars: bsp.points("gm_altar"),
        hud_kept: HudKept {
            marks: HudMarks::of(&bsp),
            ..HudKept::default()
        },
        bsp,
        land: None,
        active: None,
        view: View {
            kick: 0.0,
            swing: 0.0,
            stride: 0.0,
            model: None,
            viewport,
            aim: (0.0, 0.0),
            punch: (0.0, 0.0),
            eye_height: gm_core::trace::Hull::Player.eye_height(),
            lift: 0.0,
            rig: crate::camera::Rig::default(),
            own_drawn: 1.0,
            pitch: 0.0,
            tilt_to: None,
            lock: Default::default(),
            thinned: HashMap::new(),
            zoom: 1.0,
            bench_yaw0: sim.yaw,
            last_vp: None,
            facings: HashMap::new(),
            wish: Vec3::ZERO,
            course: Default::default(),
            edge: Default::default(),
        },
        sim,
        online: start.online,
        input: Input::default(),
        clock: Clock {
            stats: FrameStats::new(),
            last_frame: now,
            last_title: now,
            started: now,
            #[cfg(not(target_arch = "wasm32"))]
            title_frame: 0,
            last_report: now,
            report_frame: 0,
            acquire_timeouts: 0,
            adapter_info: None,
            exit_requested: false,
            #[cfg(not(target_arch = "wasm32"))]
            presented: 0,
        },
        scene: Scene {
            entities: Vec::new(),
            bodies: Vec::new(),
            revoked: Vec::new(),
            effects: Default::default(),
            fx: Default::default(),
            tags: Vec::new(),
            pops: Vec::new(),
            combo: (0, None),
            glides: Glides::default(),
            squad_view: Vec::new(),
            target_view: None,
            party_view: Vec::new(),
            falls_short: false,
            script_target: None,
            script_stuck: ScriptStuck::default(),
            #[cfg(not(target_arch = "wasm32"))]
            script_seen: Default::default(),
        },
        offline: Offline {
            #[cfg(not(target_arch = "wasm32"))]
            prop: None,
            #[cfg(not(target_arch = "wasm32"))]
            worn: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            patches: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            off: None,
            #[cfg(not(target_arch = "wasm32"))]
            sheathed: false,
            sound_from: None,
        },
        #[cfg(not(target_arch = "wasm32"))]
        playback: None,
        rpg: crate::rpg::Rpg::new(),
        pointer: Pointer {
            cursor: (0.0, 0.0),
            last_press: None,
            shift: false,
            command: false,
            #[cfg(not(target_arch = "wasm32"))]
            pasting: None,
            grabbed: false,
            grab_asked: None,
            cursor_icon: CursorIcon::Default,
            fingers: Fingers::expecting(touch),
            touch_buttons: Vec::new(),
            tap_fire: None,
            dragged: false,
            rpg_right: None,
            aimed: None,
            lifted: false,
        },
    }
}

/// Open the replay named on the command line and point the options at its map.
#[cfg(not(target_arch = "wasm32"))]
pub fn open_replay(opts: &mut Options) -> Result<Option<crate::playback::Playback>, Error> {
    let Some(path) = opts.replay.clone() else {
        return Ok(None);
    };
    let bytes = std::fs::read(&path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    let playback = crate::playback::Playback::open(&bytes, opts.follow.as_deref(), opts.from)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let header = &playback.replay.header;
    opts.map = opts.maps_dir.join(format!("{}.bsp", header.map));
    match std::fs::read(&opts.map) {
        Ok(map) if fnv1a64(&map) == header.map_hash => {}
        Ok(_) => log::warn!(
            "{} is not the build of the map the replay was recorded on: bodies may stand in walls",
            opts.map.display()
        ),
        Err(e) => return Err(format!("the replay's map {}: {e}", opts.map.display()).into()),
    }
    log::info!(
        "replay {}: {} on {}, {:.1} s, {} frames, following {}",
        path.display(),
        header.zone,
        header.map,
        playback.seconds(),
        playback.replay.frames.len(),
        playback.name(playback.follow)
    );
    Ok(Some(playback))
}

/// A run that somebody scripted (a benchmark, a replay, a crowd) is not a person's: the
/// person's settings do not send it to a login screen, and do not change what it
/// measures either (a ticked "fullscreen"). It reads settings only when it names them.
#[cfg(not(target_arch = "wasm32"))]
fn personal(opts: &Options) -> bool {
    opts.bench_frames.is_none()
        && opts.seconds == 0.0
        && opts.script.is_none()
        && opts.replay.is_none()
        && opts.crowd == 0
        && opts.start.is_none()
        && !opts.offline
        && opts.connect.is_none()
}

/// Where the hub is: the command line, else the person's settings, else what the build
/// ships beside the program (CLIENT.md 2). `--offline` and `--connect` ask for none. A
/// hub that is named and cannot be used is said on a screen (the inner `Err`), like one
/// that is not named at all: nobody started this from a terminal. A command line that
/// is wrong ends the program, with the reason (the outer `Err`).
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::type_complexity)]
fn hub_of(
    opts: &Options,
    personal: bool,
    settings: &Settings,
) -> Result<Result<Option<(std::net::SocketAddr, Vec<u8>)>, String>, Error> {
    let resolve = |hub: &str| {
        use std::net::ToSocketAddrs;
        hub.to_socket_addrs()
            .ok()
            .and_then(|mut found| found.next())
    };
    let read = |cert: &std::path::Path| {
        std::fs::read(cert).map_err(|e| {
            format!(
                "The hub's certificate ({}) cannot be read: {e}.",
                cert.display()
            )
        })
    };
    let named = |hub: &str, cert: std::path::PathBuf, by: &str| match resolve(hub) {
        Some(addr) => read(&cert).map(|der| Some((addr, der))),
        None => Err(format!("The hub {by} names ({hub}) cannot be found.")),
    };
    Ok(match opts.hub {
        Some(addr) => {
            let cert = std::fs::read(&opts.hub_cert)
                .map_err(|e| format!("reading hub certificate {}: {e}", opts.hub_cert.display()))?;
            Ok(Some((addr, cert)))
        }
        None if !personal => Ok(None),
        None if !settings.hub.is_empty() => named(
            &settings.hub,
            std::path::PathBuf::from(&settings.hub_cert),
            "the settings file",
        ),
        None => match crate::settings::site_hub(&crate::install_root()) {
            Some((hub, cert)) => named(&hub, cert, "this build"),
            None => Ok(None),
        },
    })
}

/// What the client starts with (CLIENT.md 2): through the hub the screens, or the
/// command line in their place; a zone joined directly; or nothing (the local walk).
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn start_of(
    opts: &Options,
    hub_at: Option<(std::net::SocketAddr, Vec<u8>)>,
    playing_live: bool,
    sim: &Sim,
    map_hash: u64,
    settings: Settings,
    ui_script: Option<UiScript>,
    content: Content,
    auto: Option<Auto>,
) -> Result<Start, Error> {
    Ok(match (hub_at, opts.connect) {
        // Through the hub: the screens, or the command line in their place.
        (Some((addr, cert_der)), _) if playing_live => {
            let hub = Hub::new(&ZoneAddr {
                addr: Some(addr),
                cert_der,
                web: None,
            })?;
            let front = Front::new(
                Box::new(hub.clone()),
                settings.email.clone(),
                settings.character.clone(),
                auto,
            );
            Start {
                online: None,
                hub: Some(hub),
                front: Some(front),
                settings,
                map_hash,
                ui_script,
                content,
            }
        }
        (_, Some(addr)) => {
            let cert = std::fs::read(&opts.cert)
                .map_err(|e| format!("reading zone certificate {}: {e}", opts.cert.display()))?;
            let entry = Entry {
                zone: ZoneAddr {
                    addr: Some(addr),
                    cert_der: cert,
                    web: None,
                },
                token: Vec::new(),
                zone_name: String::new(),
            };
            Start {
                online: Some(online(opts, sim, map_hash, entry)?),
                hub: None,
                front: None,
                settings,
                map_hash,
                ui_script,
                content,
            }
        }
        _ => Start {
            online: None,
            hub: None,
            front: None,
            settings,
            map_hash,
            ui_script,
            content,
        },
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run(mut opts: Options) -> Result<(), Error> {
    let playback = open_replay(&mut opts)?;
    let personal = personal(&opts);
    let settings_path = match &opts.settings {
        Some(path) => Some(path.clone()),
        None if personal => crate::settings::default_path(),
        None => None,
    };
    let settings = settings_path
        .as_deref()
        .map(Settings::load)
        .unwrap_or_default();
    let hub_at = hub_of(&opts, personal, &settings)?;
    // A person, and no hub to talk to: say so on a screen instead of walking off
    // (CLIENT.md 2).
    let title = match &hub_at {
        Ok(Some(_)) => None,
        _ if !personal => None,
        found => Some(crate::menu::Title {
            settings: settings_path
                .as_deref()
                .map_or_else(String::new, |p| p.display().to_string()),
            why: found.as_ref().err().cloned(),
        }),
    };
    let hub_at = hub_at.unwrap_or(None);
    // A person's screens stand in front of the title scene (BUILDING.md, "Maps"); a run that
    // is measured, or that named a map, keeps the one it has.
    if personal && !opts.map_named && (hub_at.is_some() || title.is_some()) {
        let scene = opts.maps_dir.join(format!("{TITLE_MAP}.bsp"));
        if scene.is_file() {
            opts.map = scene;
            opts.title_scene = true;
        }
    }
    // A land in place of a map (WORLD.md 8): a map of nothing stands where the client
    // expects one, with the land's places.
    let land = match &opts.land {
        Some(dir) => Some(crate::land::Land::open_for(dir, &opts, opts.software)?),
        None => None,
    };
    let (bsp, map_hash) = match &land {
        Some(land) => (land.bare_map(), land.hash),
        None => {
            let map_bytes = std::fs::read(&opts.map)
                .map_err(|e| format!("loading {}: {e}", opts.map.display()))?;
            let bsp =
                Bsp::load(&opts.map).map_err(|e| format!("loading {}: {e}", opts.map.display()))?;
            log::info!(
                "loaded {} ({} faces, {} leaves)",
                opts.map.display(),
                bsp.faces.len(),
                bsp.leaves.len()
            );
            (bsp, fnv1a64(&map_bytes))
        }
    };
    let palette = world::load_palette(&opts.palette);
    crate::art::set_root(&crate::install_root().join(&opts.assets));
    let mut sim = Sim::at(&bsp, opts.start);
    if let Some(land) = &land {
        sim.curr.origin = land.free_start(sim.curr.origin);
        sim.prev = sim.curr;
    }
    // The command line's password has done its work once the screens have it.
    let auto = auto_of(&opts);
    opts.password.clear();
    let ui_script = opts.ui_script.as_deref().map(UiScript::parse).transpose()?;
    let content = Content::load(&crate::install_root().join(&opts.assets));
    let start = start_of(
        &opts,
        hub_at,
        playback.is_none(),
        &sim,
        map_hash,
        settings,
        ui_script,
        content,
        auto,
    )?;

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = app(opts, bsp, palette, sim, start);
    if let Some(path) = &app.opts.sound_trace {
        app.sound
            .trace_into(path)
            .map_err(|e| format!("--sound-trace {}: {e}", path.display()))?;
    }
    app.playback = playback;
    app.land = land;
    // Offline no zone welcomes the body, so the client places the air of its map or land
    // itself, as an online one does at a welcome (SOUND.md 3.3, since 2026-12-27): a map's
    // kinds by its word or its name, its places' boxes and things; a land's kinds are its
    // zone's, said as the body walks (`notice_lanes`).
    if app.opts.offline {
        if app.land.is_none() {
            let map = app.opts.map.to_string_lossy().into_owned();
            app.sound.air(&map);
        }
        app.sound.air.place_map(&app.bsp);
    }
    app.screens.title = title;
    app.prefs.path = settings_path;
    run_loop(event_loop, &mut app)?;
    run_end(app)
}

/// A window's loop, the game's or the pose bench's: winit's whole loop is built once for
/// each kind of handler it is given (100 KB of the client), so both are handed to it as one.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_loop(
    event_loop: EventLoop<()>,
    window: &mut dyn ApplicationHandler,
) -> Result<(), Error> {
    struct Handed<'a>(&'a mut dyn ApplicationHandler);
    impl ApplicationHandler for Handed<'_> {
        fn resumed(&mut self, on: &ActiveEventLoop) {
            self.0.resumed(on);
        }
        fn window_event(&mut self, on: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
            self.0.window_event(on, id, event);
        }
        fn device_event(&mut self, on: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
            self.0.device_event(on, id, event);
        }
        fn about_to_wait(&mut self, on: &ActiveEventLoop) {
            self.0.about_to_wait(on);
        }
    }
    Ok(event_loop.run_app(&mut Handed(window))?)
}

/// The run is over: the goodbyes said, the settings kept, what was measured told.
#[cfg(not(target_arch = "wasm32"))]
fn run_end(mut app: App) -> Result<(), Error> {
    if let Some(o) = &mut app.online {
        o.net.close();
    }
    // Goodbyes still on their way are waited for: the zone frees the body now.
    for (mut net, _) in app.session.leaving.drain(..) {
        net.close();
    }
    if let Some(hub) = &app.session.hub {
        if app.session.account.is_some() {
            log::info!("logging out of the hub");
        }
        hub.logout();
    }
    app.keep_settings();

    let report = app.clock.stats.report();
    let scripted = app.opts.bench_frames.is_some() || app.opts.seconds > 0.0;
    if let (true, Some(info)) = (scripted, &app.clock.adapter_info) {
        let faces = app.active.as_ref().map_or(0, |a| a.renderer.faces_drawn);
        let draws = app.active.as_ref().map_or(1, |a| a.renderer.draw_calls);
        print_bench(
            &report,
            info,
            "windowed",
            faces,
            app.world.faces_total,
            draws,
        );
        if let Some(a) = &app.active {
            crate::stats::print_bench_scenery(&a.renderer);
        }
    } else if report.frames > 0 {
        let (_, peak) = crate::stats::rss_bytes();
        log::info!(
            "{} frames, {:.1} fps average, peak RSS {} bytes ({:.1} MiB)",
            report.frames,
            report.fps_avg,
            peak,
            peak as f64 / 1048576.0
        );
    }
    if let Some(a) = &app.active {
        print_bench_avatars(&report, &a.avatars, &a.renderer);
    }
    log::info!("{}", app.sound.report());
    if scripted || app.opts.sound_dump.is_some() {
        println!("{}", app.sound.report());
    }
    if let Some(said) = app.sound.finish() {
        log::info!("{said}");
    }
    if let Some(o) = &app.online
        && let Some(c) = &o.client
    {
        let s = c.stats;
        log::info!(
            "net: {} snapshots, {} gaps (max {}), {} corrections ({} unexplained, max {:.1} u), {} inputs sent, delay {} ticks",
            s.snapshots,
            s.gaps,
            s.max_gap,
            s.corrections,
            s.corrections_unexplained,
            s.max_correction,
            s.inputs_sent,
            c.delay_ticks
        );
    }
    if app.clock.exit_requested {
        return Err("exited on error".into());
    }
    Ok(())
}

/// A map and its coloured lightmaps from the page's assets, with the hash of the `.bsp`.
/// With `wanted` (the hash the zone told, WEB.md 5) the URLs carry it as a stamp: a browser
/// that kept last build's map in its cache has nothing under this name and asks the site
/// (found 2026-10-06: a map rebuilt on the site, the old one played from the LAN).
#[cfg(target_arch = "wasm32")]
pub(super) async fn fetch_map(
    assets: &str,
    name: &str,
    wanted: Option<u64>,
) -> Result<(Bsp, u64), String> {
    /// A map that has not arrived in this long is not coming (the zone waits 120 s for a
    /// client's first input, `FIRST_INPUT_SECS`).
    const FETCH_MS: u32 = 45_000;
    let stamp = wanted.map_or(String::new(), |h| format!("?v={h:016x}"));
    let fetch = async {
        match fetch_map_as(assets, name, &stamp).await {
            // A map nobody told the hash of, half of it kept from another build: both halves
            // again, under a name the browser cannot have.
            Err(why) if wanted.is_none() => {
                log::warn!("{why}; asking for it again");
                let now = js_sys::Date::now() as u64;
                fetch_map_as(assets, name, &format!("?v={now:x}")).await
            }
            fetched => fetched,
        }
    };
    crate::web::timeout_ms(FETCH_MS, fetch)
        .await
        .unwrap_or_else(|| Err(format!("{name}: the download took too long")))
}

/// The two files of a map, `stamp` on both names.
#[cfg(target_arch = "wasm32")]
async fn fetch_map_as(assets: &str, name: &str, stamp: &str) -> Result<(Bsp, u64), String> {
    let url = format!("{assets}/maps/{name}.bsp{stamp}");
    let bytes = crate::web::fetch_bytes(&url)
        .await?
        .ok_or_else(|| format!("{url}: no such map on this site"))?;
    let mut bsp = Bsp::parse(&bytes).map_err(|e| format!("{url}: {e}"))?;
    if let Some(lit) = crate::web::fetch_bytes(&format!("{assets}/maps/{name}.lit{stamp}")).await? {
        bsp.attach_lit(&lit).map_err(|e| format!("{url}: {e}"))?;
    }
    // The pack's index, once: which of the map's textures are tiles, and their colours
    // until their files come in behind the frames (WEB.md 4.1).
    crate::art::fetch_index(assets).await;
    Ok((bsp, fnv1a64(&bytes)))
}

/// The page's options (WEB.md 3): what the query and the form said, as the command
/// line would have said it.
#[cfg(target_arch = "wasm32")]
fn page_options(page: &crate::web::PageOptions) -> Result<Options, String> {
    use crate::web::parse_hash;
    use gm_net::control::WebAddr;
    let web_addr = |url: &str, hash: &str| -> Result<Option<WebAddr>, String> {
        let Some(url) = page.string(url) else {
            return Ok(None);
        };
        let cert_sha256 = match page.string(hash) {
            Some(h) => Some(parse_hash(&h).ok_or("a certificate hash must be 64 hex digits")?),
            None => None,
        };
        Ok(Some(WebAddr { url, cert_sha256 }))
    };
    if let Some(air) = page.string("air") {
        crate::render::AirChoice::parse(&air)
            .ok_or_else(|| format!("air: {air} is not auto, full or plain"))?
            .force();
    }
    if let Some(tier) = page.string("texture-tier") {
        let tier = crate::art::Tier::parse(&tier)
            .ok_or_else(|| format!("texture-tier: {tier} is not base or hi"))?;
        crate::art::force_tier(Some(tier));
    }
    let mut opts = Options {
        name: page.string("name").unwrap_or_else(|| "web".into()),
        build: page.string("build"),
        team: page.number("team").unwrap_or(0.0) as u8,
        third_person: page.flag("third-person"),
        user: page.string("user").unwrap_or_default(),
        password: page.take("password").unwrap_or_default(),
        register: page.flag("register"),
        character: page.string("character").unwrap_or_default(),
        seconds: page.number("seconds").unwrap_or(0.0) as f32,
        script: page.string("script"),
        report: page.flag("report"),
        travel_to: page.string("travel-to"),
        travel_after: page.number("travel-after").unwrap_or(0.0) as f32,
        cache_mb: page.number("cache-mb").unwrap_or(128.0) as u64,
        hub_web: web_addr("hub", "hub-cert")?,
        connect_web: web_addr("connect", "cert")?,
        assets: page.string("assets").unwrap_or_else(|| "assets".into()),
        ui_script: page.string("ui-script"),
        touch: page.flag("touch"),
        no_scenery: page.flag("no-scenery"),
        ..Options::default()
    };
    if let Some(zone) = page.string("zone") {
        opts.zone = zone;
    }
    if let Some(mb) = page.number("vram-mb") {
        opts.vram_mb = mb as u64;
    }
    // A land in place of a map (WORLD.md 8, "The land in a browser"): its name, where the
    // body starts (as `--start`) and how far it is drawn (`--land-far`).
    if let Some(start) = page.string("start") {
        let n: Vec<f32> = start
            .split(',')
            .map(|p| p.trim().parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|e| format!("start: {e}"))?;
        opts.start = Some(<[f32; 4]>::try_from(n).map_err(|_| "start expects X,Y,Z,YAW")?);
    }
    opts.land = page.string("land").map(std::path::PathBuf::from);
    if let Some(route) = page.string("route") {
        for place in route.split_whitespace() {
            let n: Vec<f32> = place
                .split(',')
                .map(|p| p.parse::<f32>())
                .collect::<Result<_, _>>()
                .map_err(|e| format!("route: {e}"))?;
            opts.route
                .push(<[f32; 2]>::try_from(n).map_err(|_| "route expects X,Y X,Y ...")?);
        }
    }
    opts.walk_seconds = page.number("walk-seconds").unwrap_or(0.0) as f32;
    opts.land_far = page.number("land-far").map(|v| v as f32);
    opts.grown_cover = page.flag("grown-cover");
    Ok(opts)
}

/// What the browser client starts with (WEB.md 5): through the hub the screens, or the
/// page's options in their place (the page's form gave the email and the password,
/// CLIENT.md 4.1); a zone joined directly; or nothing.
#[cfg(target_arch = "wasm32")]
fn web_start(
    opts: &mut Options,
    sim: &Sim,
    map_hash: u64,
    settings: Settings,
    ui_script: Option<UiScript>,
    content: Content,
) -> Result<Start, String> {
    use crate::web::tell_page;
    use gm_words::{W, w};
    let through_hub = opts.hub_web.is_some() && opts.connect_web.is_none();
    if through_hub {
        let hub = Hub::new(&ZoneAddr {
            addr: None,
            cert_der: Vec::new(),
            web: opts.hub_web.clone(),
        })
        .map_err(|e| e.to_string())?;
        let front = Front::new(
            Box::new(hub.clone()),
            settings.email.clone(),
            settings.character.clone(),
            auto_of(opts),
        );
        // The password has done its work; nothing keeps it (WEB.md 5).
        opts.password.clear();
        return Ok(Start {
            online: None,
            hub: Some(hub),
            front: Some(front),
            settings,
            map_hash,
            ui_script,
            content,
        });
    }
    let online = match opts.connect_web.clone() {
        Some(web) => {
            tell_page("status", w(W::UiWebLoading));
            let entry = Entry {
                zone: ZoneAddr {
                    addr: None,
                    cert_der: Vec::new(),
                    web: Some(web),
                },
                token: Vec::new(),
                zone_name: String::new(),
            };
            Some(online(opts, sim, map_hash, entry).map_err(|e| e.to_string())?)
        }
        None => None,
    };
    Ok(Start {
        online,
        hub: None,
        front: None,
        settings,
        map_hash,
        ui_script,
        content,
    })
}

/// The browser client (WEB.md 3, 5): options from the page, assets by `fetch`, the login
/// awaited, then the event loop on the page's own.
#[cfg(target_arch = "wasm32")]
pub async fn run_web() -> Result<(), String> {
    use crate::web::{PageOptions, tell_page};
    use gm_words::{W, w};
    use winit::platform::web::EventLoopExtWebSys;

    let page = PageOptions::read();
    let mut opts = page_options(&page)?;
    // As natively (`run`): a person's screens stand in front of the title scene, and who walks
    // around offline walks there.
    let measured = opts.report || opts.script.is_some() || opts.seconds > 0.0;
    let walks = opts.hub_web.is_none() && opts.connect_web.is_none() && !measured;
    opts.title_scene = page.string("map").is_none()
        && opts.hub_web.is_some()
        && opts.connect_web.is_none()
        && opts.seconds == 0.0;
    let default = if opts.title_scene || walks {
        TITLE_MAP
    } else {
        "test_room"
    };
    let map = page.string("map").unwrap_or_else(|| default.into());
    if !valid_map_name(&map) {
        return Err(format!("not a map name: {map:?}"));
    }
    let land_name = opts.land.as_ref().map(|p| p.to_string_lossy().into_owned());
    if let Some(name) = land_name.as_deref().filter(|n| !valid_map_name(n)) {
        return Err(format!("not a land's name: {name:?}"));
    }

    crate::marks::mark("wasm");
    tell_page("status", w(W::UiWebLoading));
    // A land in place of a map: a map of nothing with the land's places stands where the
    // client expects a map (as natively, `run`).
    // The land is opened before the GPU is known: `land-cpu` says it is a CPU (a software
    // page), and the land is held and drawn as near as on one natively.
    let land = match &land_name {
        Some(name) => Some(
            crate::land::Land::open_fetched(
                name,
                None,
                &crate::land::LandOpts::of(&opts),
                page.flag("land-cpu"),
                true,
            )
            .await
            .map_err(|e| e.to_string())?,
        ),
        None => None,
    };
    let (bsp, map_hash) = match &land {
        Some(land) => (land.bare_map(), land.hash),
        None => fetch_map(&opts.assets, &map, None).await?,
    };
    crate::marks::mark("map");
    let palette = world::palette_from_bytes(
        crate::web::fetch_bytes(&format!("{}/textures/palette.lmp", opts.assets))
            .await?
            .as_deref(),
    );
    let mut sim = Sim::at(&bsp, opts.start);
    if let Some(land) = &land {
        sim.curr.origin = land.free_start(sim.curr.origin);
        sim.prev = sim.curr;
    }
    let settings = Settings::load();
    let ui_script = opts.ui_script.as_deref().map(UiScript::parse).transpose()?;
    let content = Content::fetch(&opts.assets).await;
    crate::marks::mark("content");
    let start = web_start(&mut opts, &sim, map_hash, settings, ui_script, content)?;
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    // Frames come from `requestAnimationFrame`: each redraw asks for the next.
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = app(opts, bsp, palette, sim, start);
    app.screens.walk = walks.then_some(crate::menu::Walk(None));
    app.land = land;
    event_loop.spawn_app(app);
    Ok(())
}
