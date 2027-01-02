//! gm-client: the gamengine client (PLAN.md 11.1).
//!
//! Phase 1: load a compiled map, render it with lightmaps through a wgpu forward renderer, and
//! walk around with Quake movement predicted locally at 64 Hz with interpolated rendering.
#![forbid(unsafe_code)]
// The browser build leaves the native-only flags and reports unused.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

mod app;
mod art;
mod avatars;
mod bag;
mod cache;
mod camera;
mod cards;
mod character;
mod characters;
mod content;
mod describe;
mod fixtures;
mod font;
mod front;
mod fx;
#[cfg(not(target_arch = "wasm32"))]
mod gm;
mod goods;
#[cfg(not(target_arch = "wasm32"))]
mod headless;
mod hub;
mod hud;
mod journey_map;
mod keys;
mod land;
mod marks;
mod menu;
mod net;
mod notice;
mod people;
#[cfg(not(target_arch = "wasm32"))]
mod pieces;
#[cfg(not(target_arch = "wasm32"))]
mod playback;
#[cfg(all(not(target_arch = "wasm32"), any(test, feature = "pose")))]
mod pose;
mod quests;
mod rack;
mod render;
mod rpg;
mod scene;
mod scenery;
mod script;
mod settings;
#[cfg(not(target_arch = "wasm32"))]
mod shot;
mod smithy;
mod sound;
mod stats;
mod teach;
mod touch;
mod trace;
mod ui;
#[cfg(target_arch = "wasm32")]
mod web;
mod words;
mod world;

use std::path::PathBuf;

pub type Error = Box<dyn std::error::Error>;

pub struct Options {
    pub map: PathBuf,
    /// `--land DIR` (WORLD.md 8): offline, a land's directory in place of a map.
    pub land: Option<PathBuf>,
    /// `--land-far UNITS` and `--land-cell PIXELS`: how far the land is drawn and how many
    /// pixels a cell of its ground covers before a coarser step is taken, in place of the
    /// adapter's own: what each costs is measured by difference.
    pub land_far: Option<f32>,
    pub land_cell: Option<f32>,
    /// `--land-trees MODEL,CROWN[,HEIGHTS]`: how far from the eye a tree is drawn as its
    /// model and how far as its crown, units, and how many of its own heights the model
    /// is drawn to at the most (without it: any), in place of the adapter's own
    /// (WORLD.md 8).
    pub land_trees: Option<[f32; 3]>,
    /// `--walk FILE`: headless on a land, the body walks the places the file names one
    /// after the other at a run, a frame a sixtieth of a second, and the run says its
    /// longest frames and the process's peak memory (WORLD.md 8, the land held by the eye).
    #[cfg(not(target_arch = "wasm32"))]
    pub walk: Option<PathBuf>,
    pub palette: PathBuf,
    /// Zone address; `None` plays offline against the local simulation.
    pub connect: Option<std::net::SocketAddr>,
    /// DER certificate of the zone (written by `gm-server --cert-out`).
    pub cert: PathBuf,
    pub name: String,
    /// `--map` (the page's `map`) named the map: the screens stand in front of it and not of
    /// the title scene.
    pub map_named: bool,
    /// The screens stand in front of the title scene: set at the start, for a person's run.
    pub title_scene: bool,
    /// Preset build to ask the zone for (`None`: the zone's default).
    pub build: Option<String>,
    /// Team to ask for (0 = let the zone balance).
    pub team: u8,
    /// Start in the third-person viewport.
    pub third_person: bool,
    /// Play through the hub: log in, pick a character, get a ticket (HUB.md).
    pub hub: Option<std::net::SocketAddr>,
    pub hub_cert: PathBuf,
    pub user: String,
    pub password: String,
    pub register: bool,
    pub character: String,
    pub zone: String,
    /// Where `<map>.bsp` files live for zone changes.
    pub maps_dir: PathBuf,
    /// `--lands-dir DIR`: where the lands' directories live, each under its name, for a
    /// zone that runs on one (WORLD.md 8): a land is found there as a map is found in
    /// `maps_dir`.
    pub lands_dir: PathBuf,
    pub bench_frames: Option<u32>,
    pub vsync: bool,
    /// Explicit present mode (overrides `vsync`): fifo, relaxed, mailbox, immediate.
    pub present: Option<wgpu::PresentMode>,
    /// CPU-side frame cap in normal play (0 = uncapped). Benchmarks are always uncapped.
    pub max_fps: u32,
    pub headless: bool,
    pub software: bool,
    /// `--no-scenery`: the map's props are not drawn (LOOK.md 16): what they cost is
    /// measured by difference.
    pub no_scenery: bool,
    /// A page's `route=X,Y X,Y ...` (offline): the body runs to each place in turn, as
    /// `--walk` does headless (WORLD.md 8, "The land in a browser": what a walk fetches).
    pub route: Vec<[f32; 2]>,
    /// `--grown-cover`: on land the client grows the ground cover round the eye
    /// (CONTENT.md 17) whatever the content's switch says, and the land's own instances
    /// of those models are not drawn.
    pub grown_cover: bool,
    /// `--texture-format auto|bc1|etc2|rgba` (MODELS.md 8): the atlas path, forced.
    pub texture_format: crate::render::TextureChoice,
    pub width: u32,
    pub height: u32,
    pub screenshot: Option<PathBuf>,
    /// `--pieces FILE`: headless, the pictures of loose models the file lists, and no
    /// other frame (`pieces.rs`, CONTENT.md 7.9).
    pub pieces: Option<PathBuf>,
    /// Exit after this many seconds (scripted runs); 0 = never.
    pub seconds: f32,
    pub walk_seconds: f32,
    /// An ingested model (`.gmm`) to wear offline (MODELS.md 12).
    pub avatar: Option<PathBuf>,
    /// `--prop KEY`: offline, the own body holds this prop of the bundle, and the crowd
    /// too (the fitting room of CONTENT.md 9; the armed town of LOOK.md 8).
    pub prop: Option<String>,
    /// `--off KEY`: offline, the own body holds this prop of the bundle in its left hand
    /// (LOOK.md 6.5: a shield), and the crowd too.
    pub off: Option<String>,
    /// `--worn KEY[,KEY...]`: offline, the own body and the crowd wear these armours'
    /// overlays (LOOK.md 6.6, EQUIPMENT.md 5.2: one a body place), on the striker's body.
    pub worn: Option<String>,
    /// `--sheathed`: offline, the own body and the crowd carry `--prop` on the back, as
    /// a body out of a fight does (LOOK.md 6.7): the fitting room of the sheath.
    pub sheathed: bool,
    /// Offline: this many bodies standing in front of the start.
    pub crowd: u32,
    /// `--stalls N`: headless and offline, this many stalls open on the first tiles of
    /// the map's market, as a zone would tell them: a market street to look at and to
    /// measure (LOOK.md 17). Without scenery they are the boxes a stall was before.
    pub stalls: u32,
    /// `--stall-boxes`: every stall as the boxes it was before the pack's model, online
    /// and with `--stalls`: what the models cost, by difference, and the picture before.
    pub stall_boxes: bool,
    /// Ingested models for the crowd to wear, cycled.
    pub crowd_dir: Option<PathBuf>,
    /// `--crowd-turn DEG`: offline, the crowd turned this far from facing the start (180:
    /// their backs to the camera, the fitting room of the sheath and the armour's back).
    pub crowd_turn: f32,
    /// `--crowd-at X,Y,Z,YAW`: offline, the crowd stands in front of this point of the map
    /// (facing it) in place of the map's start: people looked at where they are met.
    pub crowd_at: Option<(glam::Vec3, f32)>,
    /// `--crowd-props KEY,KEY,..` and `--crowd-offs KEY,KEY,..`: offline, what each member
    /// of the crowd holds in its right and its left hand, in the row's order (an empty
    /// entry: nothing; past the list: `--prop` and `--off`).
    pub crowd_props: Vec<String>,
    pub crowd_offs: Vec<String>,
    /// `--crowd-looks KEY,KEY,..` and `--crowd-scales S,S,..`: offline, the look each
    /// member of the crowd is (for a play row that goes by it: a smith's idle) and how
    /// large it is drawn (a boss's 1.3), in the row's order.
    pub crowd_looks: Vec<String>,
    pub crowd_scales: Vec<f32>,
    /// `--crowd-only I`: offline, member I of the crowd alone, at the middle of its row
    /// (the fitting room of one body: member 9 of ten is the striker in mail, the
    /// official avatar, LOOK.md 6.6).
    pub crowd_only: Option<u32>,
    /// `--crowd-state NAME[,LAG]`: offline, what the crowd plays instead of its round of
    /// stances (idle, walk, jog, run, air, blow, blow-running, cast, cast-walking, guard,
    /// parry, hit, dash, use, dead, sit), each
    /// member `LAG` seconds further into it than the one before: a motion laid out in a
    /// row, read left to right from where `--start` stands (CONTENT.md 9).
    pub crowd_state: Option<(String, f32)>,
    /// `--crowd-act W,A,R[,KEY]`: the wind-up, active and recovery seconds of the blow
    /// the shown crowd acts (for a cast: the seconds to the bolt, nothing, and how long
    /// the stance lasts after it), and the ability's key when a row of its own is to be
    /// seen (CONTENT.md 9).
    pub crowd_act: Option<(gm_model::anim::Act, Option<String>)>,
    /// `--crowd-fx KINDS`: offline, the crowd fights, each member on a round of its own by
    /// the frame's number, and draws these kinds of what a body in a fight draws, through
    /// the online frame's effects (LOOK.md 13.6): what they cost is measured by difference.
    #[cfg(not(target_arch = "wasm32"))]
    pub crowd_fx: Option<crate::fx::crowd::Kinds>,
    /// `--no-clips`: the procedural poses only, as a client without the bundle's clips
    /// draws (MODELS.md 9.1): the other half of a comparison.
    pub no_clips: bool,
    /// The model cache (MODELS.md 8): directory, disk cap and GPU cap in MiB.
    pub cache_dir: Option<PathBuf>,
    pub cache_mb: u64,
    pub vram_mb: u64,
    /// Offline: stand here instead of at the map's start: `(x, y, z, yaw)`.
    pub start: Option<[f32; 4]>,
    /// A scripted player instead of the keyboard (acceptance runs, WEB.md 8): `fight` walks
    /// at the nearest enemy and attacks.
    pub script: Option<String>,
    /// Print a line of statistics every second (`stats: ...`); the window's title has the
    /// frame rate and the prediction's numbers too, where a player's has the game's name.
    pub report: bool,
    /// Watch a replay (ANTICHEAT.md 3.4) instead of playing: the file, whose eyes to begin
    /// in, and where to begin, seconds from its start.
    pub replay: Option<PathBuf>,
    pub follow: Option<String>,
    pub from: f32,
    /// The zone `T` asks to travel to; with `travel_after` seconds, asked once by itself.
    pub travel_to: Option<String>,
    pub travel_after: f32,
    /// The browser: where the hub's and a zone's web listeners are (WEB.md 2.3, 5), and
    /// where the page keeps maps and textures.
    pub hub_web: Option<gm_net::control::WebAddr>,
    pub connect_web: Option<gm_net::control::WebAddr>,
    pub assets: String,
    /// The settings file (CLIENT.md 8); `None`: the user's own.
    pub settings: Option<PathBuf>,
    /// A script that plays the person (CLIENT.md 9): its text.
    pub ui_script: Option<String>,
    /// `--shots DIR`: where the script's `shot NAME` lines keep their pictures (CLIENT.md 9).
    #[cfg(not(target_arch = "wasm32"))]
    pub shots: Option<PathBuf>,
    /// Walk around the map offline without being asked (CLIENT.md 2).
    pub offline: bool,
    /// The screen is a touch screen (the page's coarse pointer, WEB.md 3.5): the HUD is a
    /// finger's and the UI at the touch scale from the first frame, not the first tap.
    pub touch: bool,
    /// Render the sound into this WAV from the frame clock instead of a device
    /// (SOUND.md 7).
    pub sound_dump: Option<PathBuf>,
    /// `--sound-trace FILE`: a line for every voice the mixer starts (CLIENT.md 9.1).
    #[cfg(not(target_arch = "wasm32"))]
    pub sound_trace: Option<PathBuf>,
    /// `--scene KEY --scene-pack FILE --film DIR ...`: headless and offline, a row of the
    /// scene table filmed with stand-ins for its cast (docs/SCENES.md 8.1, `scene::bench`).
    #[cfg(not(target_arch = "wasm32"))]
    pub scene: Option<scene::bench::Ask>,
    /// `--pose [--grips PATH] [--anims PATH]`: the pose bench (LOOK.md 6.9): how weapons are
    /// gripped, carried and struck with and who plays which movement, set by hand and written
    /// back into the two tables. The program `gm-pose` has it (`--features pose`).
    #[cfg(all(not(target_arch = "wasm32"), any(test, feature = "pose")))]
    pub pose: pose::Ask,
}

const USAGE: &str = "gm-client [--map PATH | --land DIR [--land-far UNITS] [--land-cell PIXELS] [--land-trees MODEL,CROWN[,HEIGHTS]] [--headless --walk FILE]] [--palette PATH] [--connect ADDR --cert PATH [--name NAME] [--build NAME] [--team N] [--maps-dir DIR] [--lands-dir DIR]] \
[--third-person] [--bench N] [--no-vsync] [--present fifo|relaxed|mailbox|immediate] [--max-fps N] [--headless] [--software] [--no-scenery] [--grown-cover] [--texture-tier base|hi] [--air auto|full|plain] [--texture-format auto|bc1|etc2|rgba] \
[--size WxH] [--screenshot out.ppm] [--pieces FILE] [--seconds N] [--avatar FILE.gmm] [--prop KEY] [--off KEY] [--worn KEY] [--sheathed] [--crowd N [--crowd-dir DIR] [--crowd-turn DEG] [--crowd-at X,Y,Z,YAW] [--crowd-props KEYS] [--crowd-offs KEYS] [--crowd-state NAME[,LAG]] [--crowd-act W,A,R[,KEY]] [--crowd-fx all|none|KIND,KIND,..]] [--no-clips] [--stalls N] [--stall-boxes] \
[--crowd-looks KEYS] [--crowd-scales S,S,..] \
[--cache-dir DIR] [--cache-mb N] [--vram-mb N] [--start X,Y,Z,YAW] [--script fight|walk] [--report] [--travel-to ZONE [--travel-after SECS]] \
[--sound-dump FILE.wav] [--sound-trace FILE.tsv]\n\
       gm-client --offline --headless --map PATH --scene KEY --scene-pack FILE [--scene-at X,Y,Z,YAW|altar|area:KEY[:YAW]] [--scene-cast N] [--scene-squads K] \
[--scene-set NAME] [--scene-style fp] [--scene-hands touch] [--scene-leave SECS] [--scene-points NAME=X,Y,Z;..] [--scene-words A|B] [--scene-thing MODEL] [--scene-given R,G,B] [--scene-ink N] --film DIR [--film-step SECS] [--film-fps N]\n\
       gm-client --replay FILE.gmr [--follow NAME] [--from SECS] [--maps-dir DIR] [--third-person] [--headless --screenshot out.ppm]\n\
       gm-client --hub ADDR --hub-cert PATH [--user EMAIL --password PW [--register] [--character NAME [--zone ID] [--build NAME]]] \
[--maps-dir DIR] [--lands-dir DIR] [--third-person] [--settings FILE] [--ui-script FILE [--shots DIR]] [--touch]\n\
       gm-pose --pose|--pose-check [--grips FILE.toml] [--anims FILE.toml] [--size WxH] [--ui-script FILE [--shots DIR]]\n\
       gm-client                         the screens, on the hub the settings name (docs/CLIENT.md); --offline walks the map instead";

impl Default for Options {
    fn default() -> Options {
        Options {
            map: PathBuf::from("assets/maps/built/test_room.bsp"),
            land: None,
            land_far: None,
            land_cell: None,
            land_trees: None,
            #[cfg(not(target_arch = "wasm32"))]
            walk: None,
            map_named: false,
            title_scene: false,
            palette: PathBuf::from("assets/textures/palette.lmp"),
            connect: None,
            cert: PathBuf::from("zone-cert.der"),
            name: std::env::var("USER").unwrap_or_else(|_| "player".into()),
            build: None,
            team: 0,
            third_person: false,
            hub: None,
            hub_cert: PathBuf::from("hub-cert.der"),
            user: String::new(),
            password: String::new(),
            register: false,
            character: String::new(),
            zone: String::new(),
            maps_dir: PathBuf::from("assets/maps/built"),
            lands_dir: PathBuf::from("target/land"),
            bench_frames: None,
            vsync: true,
            present: None,
            max_fps: 250,
            headless: false,
            software: false,
            no_scenery: false,
            route: Vec::new(),
            grown_cover: false,
            texture_format: Default::default(),
            width: 1280,
            height: 720,
            screenshot: None,
            pieces: None,
            seconds: 0.0,
            walk_seconds: 0.0,
            avatar: None,
            prop: None,
            off: None,
            worn: None,
            sheathed: false,
            crowd: 0,
            stalls: 0,
            stall_boxes: false,
            crowd_dir: None,
            crowd_turn: 0.0,
            crowd_at: None,
            crowd_props: Vec::new(),
            crowd_offs: Vec::new(),
            crowd_looks: Vec::new(),
            crowd_scales: Vec::new(),
            crowd_only: None,
            crowd_state: None,
            crowd_act: None,
            #[cfg(not(target_arch = "wasm32"))]
            crowd_fx: None,
            no_clips: false,
            cache_dir: None,
            cache_mb: 2048,
            vram_mb: 256,
            start: None,
            script: None,
            report: false,
            replay: None,
            follow: None,
            from: 0.0,
            travel_to: std::env::var("GM_TRAVEL_TO").ok(),
            travel_after: 0.0,
            hub_web: None,
            connect_web: None,
            assets: "assets".into(),
            settings: None,
            ui_script: None,
            #[cfg(not(target_arch = "wasm32"))]
            shots: None,
            offline: false,
            touch: false,
            sound_dump: None,
            #[cfg(not(target_arch = "wasm32"))]
            sound_trace: None,
            #[cfg(not(target_arch = "wasm32"))]
            scene: None,
            #[cfg(all(not(target_arch = "wasm32"), any(test, feature = "pose")))]
            pose: Default::default(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_args() -> Result<Options, String> {
    let mut o = Options::default();
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--map" => {
                o.map = PathBuf::from(value("--map")?);
                o.map_named = true;
            }
            "--land" => {
                o.land = Some(PathBuf::from(value("--land")?));
                o.offline = true;
            }
            "--land-far" => {
                o.land_far = Some(
                    value("--land-far")?
                        .parse()
                        .map_err(|e| format!("--land-far: {e}"))?,
                )
            }
            "--land-cell" => {
                o.land_cell = Some(
                    value("--land-cell")?
                        .parse()
                        .map_err(|e| format!("--land-cell: {e}"))?,
                )
            }
            "--land-trees" => {
                let text = value("--land-trees")?;
                let ends: Vec<f32> = text
                    .split(',')
                    .filter_map(|p| p.trim().parse().ok())
                    .collect();
                o.land_trees = Some(match ends[..] {
                    [model, crown] if model >= 0.0 && crown >= model => {
                        [model, crown, f32::INFINITY]
                    }
                    [model, crown, heights] if model >= 0.0 && crown >= model && heights > 0.0 => {
                        [model, crown, heights]
                    }
                    _ => {
                        return Err(format!(
                            "--land-trees {text}: the model's distance and the crown's in units, the second no less than the first, and after them, if at all, how many of its heights a model is drawn to"
                        ));
                    }
                });
            }
            "--palette" => o.palette = PathBuf::from(value("--palette")?),
            "--connect" => {
                o.connect = Some(
                    value("--connect")?
                        .parse()
                        .map_err(|e| format!("--connect: {e}"))?,
                )
            }
            "--cert" => o.cert = PathBuf::from(value("--cert")?),
            "--name" => o.name = value("--name")?,
            "--build" => o.build = Some(value("--build")?),
            "--team" => {
                o.team = value("--team")?
                    .parse()
                    .map_err(|e| format!("--team: {e}"))?
            }
            "--third-person" => o.third_person = true,
            "--hub" => o.hub = Some(value("--hub")?.parse().map_err(|e| format!("--hub: {e}"))?),
            "--hub-cert" => o.hub_cert = PathBuf::from(value("--hub-cert")?),
            "--user" => o.user = value("--user")?,
            "--password" => o.password = value("--password")?,
            "--register" => o.register = true,
            "--character" => o.character = value("--character")?,
            "--zone" => o.zone = value("--zone")?,
            "--maps-dir" => o.maps_dir = PathBuf::from(value("--maps-dir")?),
            "--lands-dir" => o.lands_dir = PathBuf::from(value("--lands-dir")?),
            "--walk" => o.walk = Some(PathBuf::from(value("--walk")?)),
            "--bench" => {
                o.bench_frames = Some(
                    value("--bench")?
                        .parse()
                        .map_err(|e| format!("--bench: {e}"))?,
                )
            }
            "--no-vsync" => o.vsync = false,
            "--present" => {
                o.present = Some(match value("--present")?.as_str() {
                    "fifo" => wgpu::PresentMode::Fifo,
                    "relaxed" => wgpu::PresentMode::FifoRelaxed,
                    "mailbox" => wgpu::PresentMode::Mailbox,
                    "immediate" => wgpu::PresentMode::Immediate,
                    other => return Err(format!("--present: unknown mode {other}")),
                })
            }
            "--max-fps" => {
                o.max_fps = value("--max-fps")?
                    .parse()
                    .map_err(|e| format!("--max-fps: {e}"))?
            }
            "--headless" => o.headless = true,
            "--software" => o.software = true,
            "--no-scenery" => o.no_scenery = true,
            "--grown-cover" => o.grown_cover = true,
            "--texture-format" => {
                let v = value("--texture-format")?;
                o.texture_format = crate::render::TextureChoice::parse(&v).ok_or_else(|| {
                    format!("--texture-format: {v} is not auto, bc1, etc2 or rgba")
                })?;
            }
            "--air" => {
                let v = value("--air")?;
                crate::render::AirChoice::parse(&v)
                    .ok_or_else(|| format!("--air: {v} is not auto, full or plain"))?
                    .force();
            }
            "--texture-tier" => {
                let v = value("--texture-tier")?;
                let tier = crate::art::Tier::parse(&v)
                    .ok_or_else(|| format!("--texture-tier: {v} is not base or hi"))?;
                crate::art::force_tier(Some(tier));
            }
            "--screenshot" => o.screenshot = Some(PathBuf::from(value("--screenshot")?)),
            "--pieces" => o.pieces = Some(PathBuf::from(value("--pieces")?)),
            "--seconds" => {
                o.seconds = value("--seconds")?
                    .parse()
                    .map_err(|e| format!("--seconds: {e}"))?
            }
            "--avatar" => o.avatar = Some(PathBuf::from(value("--avatar")?)),
            "--prop" => o.prop = Some(value("--prop")?.to_string()),
            "--off" => o.off = Some(value("--off")?.to_string()),
            "--worn" => o.worn = Some(value("--worn")?.to_string()),
            "--sheathed" => o.sheathed = true,
            "--crowd" => {
                o.crowd = value("--crowd")?
                    .parse()
                    .map_err(|e| format!("--crowd: {e}"))?
            }
            "--stall-boxes" => o.stall_boxes = true,
            "--stalls" => {
                o.stalls = value("--stalls")?
                    .parse()
                    .map_err(|e| format!("--stalls: {e}"))?
            }
            "--crowd-dir" => o.crowd_dir = Some(PathBuf::from(value("--crowd-dir")?)),
            "--crowd-only" => {
                o.crowd_only = Some(
                    value("--crowd-only")?
                        .parse()
                        .map_err(|_| "--crowd-only wants a member's index".to_string())?,
                )
            }
            "--crowd-state" => {
                let v = value("--crowd-state")?;
                let (name, lag) = v.split_once(',').unwrap_or((v.as_str(), "0"));
                let lag = lag
                    .parse()
                    .map_err(|e| format!("--crowd-state {v}: the lag: {e}"))?;
                o.crowd_state = Some((name.to_string(), lag));
            }
            "--crowd-act" => {
                let v = value("--crowd-act")?;
                let mut parts = v.split(',');
                let mut secs = || -> Result<f32, String> {
                    parts
                        .next()
                        .and_then(|p| p.parse().ok())
                        .ok_or(format!("--crowd-act {v}: wants W,A,R[,KEY] in seconds"))
                };
                let act = gm_model::anim::Act {
                    windup: secs()?,
                    active: secs()?,
                    recover: secs()?,
                };
                o.crowd_act = Some((act, parts.next().map(str::to_string)));
            }
            "--crowd-fx" => {
                let v = value("--crowd-fx")?;
                let kinds =
                    crate::fx::crowd::Kinds::parse(&v).map_err(|e| format!("--crowd-fx: {e}"))?;
                o.crowd_fx = Some(kinds);
            }
            "--no-clips" => o.no_clips = true,
            "--crowd-turn" => {
                o.crowd_turn = value("--crowd-turn")?
                    .parse()
                    .map_err(|e| format!("--crowd-turn: {e}"))?
            }
            "--crowd-at" => {
                let v = value("--crowd-at")?;
                let n: Vec<f32> = v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                let [x, y, z, yaw] = n[..] else {
                    return Err(format!("--crowd-at {v}: wants X,Y,Z,YAW"));
                };
                o.crowd_at = Some((glam::Vec3::new(x, y, z), yaw));
            }
            "--crowd-props" => {
                o.crowd_props = value("--crowd-props")?
                    .split(',')
                    .map(|k| k.trim().to_string())
                    .collect()
            }
            "--crowd-looks" => {
                o.crowd_looks = value("--crowd-looks")?
                    .split(',')
                    .map(|k| k.trim().to_string())
                    .collect()
            }
            "--crowd-scales" => {
                o.crowd_scales = value("--crowd-scales")?
                    .split(',')
                    .map(|k| k.trim().parse().unwrap_or(1.0))
                    .collect()
            }
            "--crowd-offs" => {
                o.crowd_offs = value("--crowd-offs")?
                    .split(',')
                    .map(|k| k.trim().to_string())
                    .collect()
            }
            "--cache-dir" => o.cache_dir = Some(PathBuf::from(value("--cache-dir")?)),
            "--cache-mb" => {
                o.cache_mb = value("--cache-mb")?
                    .parse()
                    .map_err(|e| format!("--cache-mb: {e}"))?
            }
            "--vram-mb" => {
                o.vram_mb = value("--vram-mb")?
                    .parse()
                    .map_err(|e| format!("--vram-mb: {e}"))?
            }
            "--script" => o.script = Some(value("--script")?),
            "--report" => o.report = true,
            "--replay" => o.replay = Some(PathBuf::from(value("--replay")?)),
            "--follow" => o.follow = Some(value("--follow")?),
            "--from" => {
                o.from = value("--from")?
                    .parse()
                    .map_err(|e| format!("--from: {e}"))?
            }
            "--settings" => o.settings = Some(PathBuf::from(value("--settings")?)),
            "--offline" => o.offline = true,
            "--sound-dump" => o.sound_dump = Some(PathBuf::from(value("--sound-dump")?)),
            "--sound-trace" => o.sound_trace = Some(PathBuf::from(value("--sound-trace")?)),
            #[cfg(not(any(test, feature = "pose")))]
            "--pose" | "--pose-check" | "--grips" | "--anims" => {
                return Err("the pose bench is a program of its own, gm-pose: \
                            cargo build --release -p gm-client --features pose --bin gm-pose"
                    .into());
            }
            #[cfg(any(test, feature = "pose"))]
            "--pose" => {
                o.pose.open = true;
                if (o.width, o.height) == (1280, 720) {
                    (o.width, o.height) = (1920, 1080);
                }
            }
            #[cfg(any(test, feature = "pose"))]
            "--pose-check" => (o.pose.open, o.pose.check) = (true, true),
            #[cfg(any(test, feature = "pose"))]
            "--grips" => o.pose.grips = Some(PathBuf::from(value("--grips")?)),
            #[cfg(any(test, feature = "pose"))]
            "--anims" => o.pose.anims = Some(PathBuf::from(value("--anims")?)),
            "--ui-script" => {
                let path = value("--ui-script")?;
                o.ui_script = Some(
                    std::fs::read_to_string(&path)
                        .map_err(|e| format!("--ui-script {path}: {e}"))?,
                );
            }
            "--shots" => o.shots = Some(PathBuf::from(value("--shots")?)),
            #[cfg(not(target_arch = "wasm32"))]
            "--words-log" => {
                let path = PathBuf::from(value("--words-log")?);
                words::log_to(&path).map_err(|e| format!("--words-log {}: {e}", path.display()))?;
            }
            "--travel-to" => o.travel_to = Some(value("--travel-to")?),
            "--travel-after" => {
                o.travel_after = value("--travel-after")?
                    .parse()
                    .map_err(|e| format!("--travel-after: {e}"))?
            }
            "--start" => {
                let v = value("--start")?;
                let n: Vec<f32> = v
                    .split(',')
                    .map(|p| p.trim().parse::<f32>())
                    .collect::<Result<_, _>>()
                    .map_err(|e| format!("--start: {e}"))?;
                o.start = Some(<[f32; 4]>::try_from(n).map_err(|_| "--start expects X,Y,Z,YAW")?);
            }
            "--size" => {
                let v = value("--size")?;
                let (w, h) = v.split_once('x').ok_or("--size expects WxH")?;
                o.width = w.parse().map_err(|e| format!("--size: {e}"))?;
                o.height = h.parse().map_err(|e| format!("--size: {e}"))?;
            }
            // A finger's screen on a desk (WEB.md 3.5): the HUD and the scale of a touch
            // device from the first frame, to look at and to capture.
            "--touch" => o.touch = true,
            // The scenes' bench (docs/SCENES.md 8.1): `--scene KEY` and what goes with it.
            flag if flag.starts_with("--scene") || flag.starts_with("--film") => {
                let v = value(flag)?;
                o.scene
                    .get_or_insert_with(Default::default)
                    .flag(flag, &v)?;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    if o.headless && o.bench_frames.is_none() {
        o.bench_frames = Some(120);
    }
    if let Some(flag) = dropped_headless(&o) {
        return Err(format!(
            "{flag} does nothing with --headless, which draws pictures and has no sound and \
             runs no script: run it in a window (a stage slot's, docs/BUILDING.md)"
        ));
    }
    // A land walked offline is named by its directory; a zone's land is found by the
    // name the zone says, as its map is (WORLD.md 8): the two are not one flag.
    if o.land.is_some() && (o.connect.is_some() || o.hub.is_some()) {
        return Err(
            "--land walks a land's directory offline; a zone's land is found by its name \
             under --lands-dir (target/land), as a map is found under --maps-dir"
                .into(),
        );
    }
    // Two ways of moving the crowd: a motion laid out to look at, or a fight to measure.
    if o.crowd_fx.is_some() && o.crowd_state.is_some() {
        return Err("--crowd-fx and --crowd-state both say what the crowd does: give one".into());
    }
    // Started from somewhere else than the build's directory (a menu entry, a file
    // manager): what the build ships is looked for beside the program (CLIENT.md 2).
    let root = install_root();
    for path in [
        &mut o.map,
        &mut o.palette,
        &mut o.maps_dir,
        &mut o.lands_dir,
    ] {
        if path.is_relative() && !path.exists() {
            *path = root.join(&*path);
        }
    }
    Ok(o)
}

/// The flag given that a headless run would drop without a word (CLIENT.md 9.1): it draws
/// pictures through no window, so it has no sound to dump or trace and no screens for a
/// script to play.
#[cfg(not(target_arch = "wasm32"))]
fn dropped_headless(o: &Options) -> Option<&'static str> {
    let given = [
        ("--ui-script", o.ui_script.is_some()),
        ("--sound-dump", o.sound_dump.is_some()),
        ("--sound-trace", o.sound_trace.is_some()),
    ];
    let dropped = given.into_iter().find_map(|(flag, is)| is.then_some(flag));
    dropped.filter(|_| o.headless)
}

/// Where the build's files are: the first of the working directory, the program's own
/// directory and the two above it (a `target/release` build) that holds `assets/maps`.
#[cfg(not(target_arch = "wasm32"))]
pub fn install_root() -> PathBuf {
    let exe = std::env::current_exe().ok();
    let exe_dir = exe.as_deref().and_then(|p| p.parent());
    let mut places = vec![PathBuf::from(".")];
    places.extend(
        exe_dir
            .into_iter()
            .flat_map(|d| d.ancestors().take(3))
            .map(PathBuf::from),
    );
    places
        .into_iter()
        .find(|p| p.join("assets").join("maps").is_dir())
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(not(target_arch = "wasm32"))]
/// Minimal stderr logger: our crates at `GM_LOG` level (default info), wgpu/naga at warn.
/// A client started with nobody's terminal behind it also writes the run to a file beside
/// its settings (`client.log`): that is where its last words are.
struct Logger;

#[cfg(not(target_arch = "wasm32"))]
static LOG_FILE: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
impl log::Log for Logger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        let noisy = m.target().starts_with("wgpu") || m.target().starts_with("naga");
        m.level()
            <= if noisy {
                log::Level::Warn
            } else {
                log::max_level().to_level().unwrap_or(log::Level::Info)
            }
    }

    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("[{}] {}: {}", r.level(), r.target(), r.args());
            if let Ok(mut file) = LOG_FILE.lock()
                && let Some(file) = file.as_mut()
            {
                use std::io::Write;
                let _ = writeln!(file, "[{}] {}: {}", r.level(), r.target(), r.args());
            }
        }
    }

    fn flush(&self) {}
}

#[cfg(not(target_arch = "wasm32"))]
static LOGGER: Logger = Logger;

/// The browser client (WEB.md 3): the loader put the options in `globalThis.gmOptions`;
/// everything else happens on the page's event loop.
#[cfg(target_arch = "wasm32")]
fn main() {
    static LOGGER: web::ConsoleLogger = web::ConsoleLogger;
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Info);
    web::install_panic_hook();
    // No words, no screens (WORDS.md 5.3): an old page beside this program says so in the
    // page's own line and draws nothing.
    if let Err(e) = words::install_from_page() {
        log::error!("words: {e}");
        web::tell_page("ended", words::NO_WORDS);
        return;
    }
    wasm_bindgen_futures::spawn_local(async {
        if let Err(e) = app::run_web().await {
            log::error!("{e}");
            web::tell_page("error", &e);
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn run(opts: Options) -> Result<(), Error> {
    #[cfg(any(test, feature = "pose"))]
    if opts.pose.open {
        return pose::run(opts);
    }
    match opts.headless {
        true => headless::run(&opts),
        false => app::run(opts),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let level = match std::env::var("GM_LOG").as_deref() {
        Ok("error") => log::LevelFilter::Error,
        Ok("warn") => log::LevelFilter::Warn,
        Ok("debug") => log::LevelFilter::Debug,
        Ok("trace") => log::LevelFilter::Trace,
        _ => log::LevelFilter::Info,
    };
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(level);

    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("gm-client: {e}");
            std::process::exit(2);
        }
    };
    // A person's run (no bench, no script) leaves a log beside the settings.
    let scripted = opts.headless
        || opts.bench_frames.is_some()
        || opts.seconds > 0.0
        || opts.script.is_some()
        || opts.ui_script.is_some();
    if !scripted
        && let Some(settings) = opts.settings.clone().or_else(settings::default_path)
        && let Some(dir) = settings.parent()
        && std::fs::create_dir_all(dir).is_ok()
        && let Ok(file) = std::fs::File::create(dir.join("client.log"))
    {
        *LOG_FILE.lock().unwrap() = Some(file);
    }
    if let Err(e) = run(opts) {
        log::error!("{e}");
        eprintln!("gm-client: {e}");
        std::process::exit(1);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// CLIENT.md 9.1 (the first review's R6): a headless run has no sound and runs no
    /// script, and says so of each flag that asks for one; in a window none is refused.
    #[test]
    fn a_headless_run_names_the_flag_it_would_drop() {
        let with = |headless: bool, set: fn(&mut Options)| {
            let mut o = Options {
                headless,
                ..Options::default()
            };
            set(&mut o);
            dropped_headless(&o)
        };
        let script: fn(&mut Options) = |o| o.ui_script = Some("quit".into());
        let dump: fn(&mut Options) = |o| o.sound_dump = Some("a.wav".into());
        let trace: fn(&mut Options) = |o| o.sound_trace = Some("a.tsv".into());
        assert_eq!(with(true, |_| ()), None);
        assert_eq!(with(true, script), Some("--ui-script"));
        assert_eq!(with(true, dump), Some("--sound-dump"));
        assert_eq!(with(true, trace), Some("--sound-trace"));
        for set in [script, dump, trace] {
            assert_eq!(with(false, set), None);
        }
    }
}
