//! Windowed client: winit event loop, fixed 64 Hz simulation with interpolated rendering,
//! mouse look, PVS-culled drawing, optional benchmark mode. Offline it runs the local
//! simulation; with `--connect` it predicts the own entity, reconciles against the zone and
//! interpolates everyone else (PROTOCOL.md 7). Two viewports share the simulation
//! (VOCABULARY.md 9): first person aims from the eyes, third person aims the camera ray at a
//! world point and re-aims it from the eyes ("camera-to-muzzle re-aim").

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use web_time::Instant;

use glam::{Mat4, Vec2, Vec3};
use gm_bsp::Bsp;
use gm_core::build::{ContentPack, Sheet};
use gm_core::collide::{Aabb, sweep_boxes};
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::sim::{Input as SimInput, buttons, view_dir};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};
use gm_hub_proto::names;
use gm_hub_proto::player::PlayerRequest;
use gm_model::ModelId;
use gm_net::client::ClientState;
use gm_net::control::{
    BODY_PLACES, BodyKind, BuildChoice, Doing, EncounterState, FromClient, FromZone, Look,
    SquadEntry, StallEntry,
};
use gm_net::snapshot::{EntityKind, SpawnInfo};
use gm_net::transport::fnv1a64;
use winit::application::ApplicationHandler;
use winit::event::{
    DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(not(target_arch = "wasm32"))]
use winit::window::CursorGrabMode;
use winit::window::{CursorIcon, Window, WindowId};

use crate::avatars::{Avatars, Body, DOLL, OWN, stall_boxes, stall_keeper, stall_stand};
use crate::bag::{Bag, BagAction};
use crate::camera::{Follow, Seat};
use crate::character::{MyCharacter, SheetOut, Tab};
use crate::characters::CharacterDraw;
use crate::content::Content;
use crate::front::{Action, Auto, Front, PANEL_UNITS};
#[cfg(not(target_arch = "wasm32"))]
use crate::gm::{GmAction, GmPage, GmView};
use crate::hub::{Account, Hub, HubApi, ticket_addr};
use crate::hud::Hud;
use crate::journey_map::{JourneyMap, MapAction};
use crate::keys::{self, Platform, Style};
use crate::menu::{Chat, GameMenu, MenuAction, Offers, Said};
use crate::net::{NetClient, NetEvent, ZoneAddr};
use crate::people::{Here, People, PeopleAction, Social};
use crate::render::{EntityDraw, Gpu, Renderer};
use crate::script::UiScript;
use crate::settings::Settings;
use crate::smithy::{Forge, ForgeAction, Smithy, SmithyAction};
use crate::stats::FrameStats;
#[cfg(not(target_arch = "wasm32"))]
use crate::stats::{print_bench, print_bench_avatars};
use crate::touch::{self, Button as TouchButton, Event as TouchEvent, Fingers, Zone};
use crate::ui::{self, Key, Ui, UiInput, UiState};
use crate::world::{self, WorldMesh};
use crate::{Error, Options};
#[cfg(not(target_arch = "wasm32"))]
use gm_net::control::GmNews;
use gm_net::control::NPC_REACH;

/// The world itself without its doors and chests: the map, or the land that
/// stands in its place (WORLD.md 4). What the prediction is given: it puts the doors in
/// itself, at its own ticks. It borrows those fields alone.
macro_rules! ground {
    ($app:expr) => {{
        let world: &dyn CollisionWorld = match &$app.land {
            Some(land) => &land.world,
            None => &$app.bsp,
        };
        world
    }};
}

/// The world a body, a camera, a line of sight and a shadow meet: the map, or the
/// land that stands in its place (WORLD.md 4), with what is solid of its doors and chests
/// (START.md 5, "Doors"). It borrows those fields alone.
macro_rules! solid {
    ($app:expr) => {{
        let world: &dyn CollisionWorld = match &$app.land {
            Some(land) => &land.world,
            None => &$app.bsp,
        };
        gm_core::fixture::FixtureWorld {
            base: world,
            solids: &$app.doors.solids,
        }
    }};
}

mod backdrop;
mod doll;
mod doors;
mod faces;
mod facing;
mod first_person;
mod frame;
mod hud_view;
mod input;
mod journey_view;
#[cfg(test)]
pub(crate) mod keys_pin;
mod lessons;
mod lock;
mod looks;
mod moments;
mod online;
mod rack_view;
mod report;
mod screens;
mod sheet_view;
mod shrine;
mod start;
mod tally;
mod view;
mod window;

use backdrop::*;
use doll::*;
use faces::*;
use frame::*;
pub(crate) use hud_view::FINGER_COLUMN;
use hud_view::*;
pub(crate) use input::BAR_KEYS;
// (The pose bench reads its keyboard by the same table: `pose::window`.)
#[cfg(all(not(target_arch = "wasm32"), any(test, feature = "pose")))]
pub(crate) use input::toolkit_key;
use input::*;
use looks::*;
use moments::Moments;
use online::*;
#[cfg(target_arch = "wasm32")]
use start::fetch_map;
#[cfg(all(not(target_arch = "wasm32"), any(test, feature = "pose")))]
pub(crate) use start::run_loop;
#[cfg(target_arch = "wasm32")]
pub use start::run_web;
#[cfg(not(target_arch = "wasm32"))]
pub use start::{open_replay, run};
use view::*;
pub(crate) use view::{Sim, seat_of_eye};
use window::*;

const MAX_STEPS_PER_FRAME: u32 = 8;

/// Behind a screen with no zone being played, the camera turns this fast (CLIENT.md 2).
const BACKDROP_DEG_PER_S: f32 = 4.0;

/// While a zone is played the hub is asked something this often, so that the session is
/// still there when the zone is left (it ends after a day of silence).
const SESSION_TOUCH_SECS: u64 = 600;

/// Two presses this close in time and place are a double click.
const DOUBLE_CLICK_SECS: f32 = 0.4;

const DOUBLE_CLICK_PIXELS: f32 = 6.0;

const BENCH_YAW_DEG_PER_S: f32 = 20.0;

/// With a crowd the bench camera swings across it instead of turning away from it.
const BENCH_CROWD_SWING_DEG: f32 = 22.0;

/// A blow within this many seconds of the last keeps the combo counter going (MODES.md 4.6).
const COMBO_SECS: f32 = 2.0;

/// The recoil's punch on the view falls to a third in this long (MODES.md 3.3).
const PUNCH_DECAY_SECS: f32 = 0.06;

/// How far the camera ray is resolved for the re-aim.
const AIM_REACH: f32 = 4096.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viewport {
    First,
    Third,
}

/// The view (CLIENT.md 2): the viewport, the camera's aim, the view model's motion
/// (LOOK.md 6.4), the recoil's punch (MODES.md 3.3), the scope's zoom, the eye's height
/// and a crouch's lift in the air (MODES.md 3.5), and the yaw each body was drawn facing
/// (LOOK.md 13.9).
struct View {
    /// The view model's kick (1 at a launch, decaying) and stride phase (LOOK.md 6.4).
    kick: f32,
    swing: f32,
    stride: f32,
    model: Option<ViewModel>,
    viewport: Viewport,
    /// The aim resolved by the last third-person tick, for the HUD.
    aim: (f32, f32),
    /// The recoil's punch on the view (MODES.md 3.3), (yaw, pitch) degrees, decaying.
    punch: (f32, f32),
    /// The eye over the drawn origin (MODES.md 3.4, 3.5), units, eased: the mover's, 22
    /// standing, at the origin crouched, sinking over a crouch under way.
    eye_height: f32,
    /// A crouch or a rise in the air moved the origin by the tuck (MODES.md 3.5): the
    /// drawn origin takes the move back, and lets it go at the eye's pace.
    lift: f32,
    /// The third person's eye (MODES.md 14), and how much of the own body it shows.
    rig: crate::camera::Rig,
    own_drawn: f32,
    /// How far down that eye looks, degrees: the look's pitch, or steeper (the RPG style
    /// before a wall).
    pitch: f32,
    /// Another control style was taken: the look's pitch goes to that style's own, unless
    /// the player turns it himself.
    tilt_to: Option<f32>,
    /// The action style's lock (MODES.md 16): the enemy the view is held on.
    lock: lock::Lock,
    /// The other bodies that stand before the own one, and how much of each is drawn.
    thinned: HashMap<u32, f32>,
    /// The zoom of a scope or a closer look (1 without): the field of view is divided by it
    /// and so is the mouse.
    zoom: f32,
    bench_yaw0: f32,
    /// The last frame's view-projection and the window's size: what a click is
    /// unprojected through.
    last_vp: Option<(glam::Mat4, (f32, f32))>,
    /// The yaw each body was drawn facing last frame (LOOK.md 13.9), by its key.
    facings: HashMap<u32, facing::Facing>,
    /// The way the own body is steered, in the world, as the last tick was sent; and what
    /// its drawing makes of it.
    wish: Vec3,
    course: facing::Course,
    /// The other bodies of a zone on land as they come into what the zone sends and go
    /// out of it (WORLD.md 8): each as it was last drawn, and its way.
    edge: crate::land::Edge<(Body, Vec3)>,
}

/// The fitting rooms of the command line (CONTENT.md 9), and where the own body was at
/// the last offline frame (its ground travel for the steps).
struct Offline {
    /// `--prop FILE` or `--prop KEY` offline: the own body holds it, once it is on the GPU.
    /// (A browser has no command line and no fitting room: WEB.md 9.)
    #[cfg(not(target_arch = "wasm32"))]
    prop: Option<usize>,
    /// `--worn KEY`: the overlay the own body and the crowd wear offline, and its cover.
    #[cfg(not(target_arch = "wasm32"))]
    worn: Vec<(usize, u32)>,
    /// And the patches (LOOK.md 6.6), as ids of the avatars' registry.
    #[cfg(not(target_arch = "wasm32"))]
    patches: Vec<usize>,
    /// `--off KEY`: the prop in the own body's left hand, to look at.
    #[cfg(not(target_arch = "wasm32"))]
    off: Option<usize>,
    /// `--sheathed`: the own prop rests on the back (LOOK.md 6.7).
    #[cfg(not(target_arch = "wasm32"))]
    sheathed: bool,
    sound_from: Option<Vec3>,
}

/// What a frame draws of the zone: the entities and the bodies, the fight's effects
/// (LOOK.md 13), the names and the numbers over the bodies, and what the HUD shows of
/// the squad, the party and the creature fought.
struct Scene {
    entities: Vec<EntityDraw>,
    /// Bodies to draw this frame (players, the own body in third person).
    bodies: Vec<Body>,
    /// Models the zone revoked since the last frame.
    revoked: Vec<ModelId>,
    /// The fight's effects between frames, and the triangles they made this frame.
    effects: crate::fx::Effects,
    fx: crate::fx::FxMesh,
    /// The names over the bodies (LOOK.md 13).
    tags: Vec<Tag>,
    /// The numbers over the bodies this frame (LOOK.md 13.8).
    pops: Vec<crate::fx::Pop>,
    /// The combo counter (MODES.md 4.6): blows the own hand landed within two seconds of
    /// each other, and when the last landed.
    combo: (u32, Option<Instant>),
    /// The bars as they are drawn, between frames.
    glides: Glides,
    /// Per squad slot: the companion's health as drawn, and whether it lives.
    squad_view: Vec<MateSeen>,
    /// The one whose plate the HUD shows (LOOK.md 3.4): a target chosen, or the body
    /// last fought.
    target_view: Option<TargetSeen>,
    /// The party's other members: `None` when no body of that name is here, else the
    /// health the wire carries for it, when it does.
    party_view: Vec<(String, Option<Option<u16>>)>,
    /// The body under the sight is out of the reach of what the hand shoots.
    falls_short: bool,
    /// The script's aim (`--script fight`): the nearest living enemy as of the last frame,
    /// its id, position and velocity, and when it was seen.
    script_target: Option<(u32, Vec3, Vec3, Instant)>,
    /// The script's walk: where it last checked its progress, and the side-step on.
    script_stuck: ScriptStuck,
    /// What a UI script reads of the game this frame (CLIENT.md 9.1): filled in by the
    /// frame, read by the script's lines at the start of the next.
    #[cfg(not(target_arch = "wasm32"))]
    script_seen: crate::script::stage::Game,
}

/// The map besides its BSP: its mesh until the renderer takes it, its palette, a map to
/// switch to, and the hash a zone's `Welcome` is compared with.
struct World {
    mesh: Option<WorldMesh>,
    palette: world::Palette,
    /// A map to switch to before the next frame (a zone change), with its hash.
    pending_map: Option<(Bsp, u64)>,
    /// A land to switch to before the next frame (a zone that runs on one took the
    /// character: WORLD.md 8), opened whole and checked against the zone's hash.
    pending_land: Option<crate::land::Land>,
    faces_total: usize,
    /// The hash of the map that is loaded: what a zone's `Welcome` is compared with.
    map_hash: u64,
}

/// The screens (CLIENT.md 4 to 6) and the toolkit's memory.
struct Screens {
    /// The screens before the game (CLIENT.md 4.1 to 4.3), and whether one is up.
    front: Option<Front>,
    front_up: bool,
    /// A person started the client and there is no hub to talk to: the screen that says
    /// so is up (it names the settings file, and what is wrong if a hub was named).
    title: Option<crate::menu::Title>,
    /// A person walks around offline from there (CLIENT.md 2): the frame says so, and the
    /// menu leads back. No run of a script's or a command line's is one.
    walk: Option<crate::menu::Walk>,
    /// The game menu when it is open, and the chat (CLIENT.md 4.4, 5).
    menu: Option<GameMenu>,
    chat: Chat,
    /// What the game says while it is played (CLIENT.md 4.7): the five lanes.
    notices: crate::notice::Notices,
    /// What the own hand dealt and healed, in the fight and in the stay (CLIENT.md 4.7).
    tally: tally::Tally,
    /// The cards that have or wait for the card lane (CLIENT.md 4.8), and what is kept of
    /// the zone for them.
    cards: crate::cards::Cards,
    moments: Moments,
    /// What a newcomer is told once, in the teaching lane (CLIENT.md 4.10).
    lessons: crate::teach::Lessons,
    /// The inventory or a stall, when one is open (ITEMS.md 6).
    bag: Option<Bag>,
    /// The smith's shop and the forge (ITEMS.md 6.6), when one is open.
    smithy: Option<Smithy>,
    forge: Option<Forge>,
    /// The practice ground's weapon rack (START.md 3.3), when it is open.
    rack: Option<crate::rack::Rack>,
    /// The page of people, a trade or the tavern (PARTY.md 8).
    people: Option<People>,
    /// The game master's page (GM.md 4): the native client's alone (WEB.md 9).
    #[cfg(not(target_arch = "wasm32"))]
    gm_page: Option<GmPage>,
    /// My character's window (CLIENT.md 4.5): `C`, `O` or `K`, each on its tab.
    character_page: Option<MyCharacter>,
    /// The journey's map (CLIENT.md 4.5.2): `J`.
    journey: Option<JourneyMap>,
    /// The toolkit's memory, and what happened since the last frame for it.
    ui: UiState,
    ui_input: UiInput,
    /// Somebody plays the person (CLIENT.md 9).
    ui_script: Option<UiScript>,
    /// Whether a screen was up in the last frame: the pointer follows the change.
    was_up: bool,
    /// The last frame drew the screens: a UI script acts on what was drawn, so it waits
    /// through frames that drew nothing (a window that is covered, a surface being made).
    ui_drawn: bool,
    /// The picture the script asked for (CLIENT.md 9, `shot NAME`) and when: the next
    /// frame presented with nothing still loading is kept under that name.
    #[cfg(not(target_arch = "wasm32"))]
    shot: Option<(String, Instant)>,
    /// A burst the script asked for (CLIENT.md 9.1, `shots N NAME`): its frames being kept,
    /// or written; the script's lines wait for it.
    #[cfg(not(target_arch = "wasm32"))]
    burst: Option<crate::shot::Taking>,
}

/// The game master's page (GM.md 4), asked about by the other screens: a browser never has
/// it up.
impl Screens {
    #[cfg(not(target_arch = "wasm32"))]
    fn gm_up(&self) -> bool {
        self.gm_page.is_some()
    }

    #[cfg(target_arch = "wasm32")]
    fn gm_up(&self) -> bool {
        false
    }

    fn close_gm(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.gm_page = None;
        }
    }
}

/// The pointer, the modifiers, the fingers (MODES.md 5.6) and what they are doing.
struct Pointer {
    /// The pointer, in pixels, and the last press (for the double click).
    cursor: (f32, f32),
    last_press: Option<(Instant, (f32, f32))>,
    shift: bool,
    /// Ctrl (or the command key) is held and Alt is not: what a shortcut is made with. (Ctrl
    /// with Alt is how some keyboards type `@`.)
    command: bool,
    /// A paste on its way: the clipboard is read on a thread of its own (its owner may
    /// take seconds to answer), and what it held is typed by the frame that finds it here.
    #[cfg(not(target_arch = "wasm32"))]
    pasting: Option<std::sync::mpsc::Receiver<String>>,
    grabbed: bool,
    /// When the pointer was last asked for (a browser gives and takes it by itself,
    /// WEB.md 3.4).
    grab_asked: Option<Instant>,
    /// The cursor the window shows (MODES.md 5.5): set again only when it changes.
    cursor_icon: CursorIcon,
    /// The fingers on the screen (MODES.md 5.6), the controls drawn for them this frame
    /// (where a finger may land on one), and a tap's primary, held a moment.
    fingers: Fingers,
    touch_buttons: Vec<(TouchButton, ui::Rect)>,
    tap_fire: Option<Instant>,
    /// The finger on a screen: where it landed and where that counts (`touch::aimed`). It
    /// presses there until it has moved further than a tap does.
    aimed: Option<((f32, f32), (f32, f32))>,
    /// It lifted: from the next frame on nothing is under it (a tip stays for a mouse that
    /// rests; a finger is gone).
    lifted: bool,
    /// A finger dragged the look since the last frame, whether or not it is still down: a
    /// swipe shorter than a slow frame (a phone on a software GPU, 2026-10-16) lifts before
    /// the frame that applies it, and its turn must not be thrown away with it.
    dragged: bool,
    /// A right press in the RPG mode: when and where, and the camera's yaw and pitch
    /// then, to tell a tap on the target (the secondary) from a drag of the orbit.
    rpg_right: Option<(Instant, (f32, f32), f32, f32)>,
}

/// The hub this client talks to, if it talks to one (CLIENT.md 2), and the session.
struct Session {
    hub: Option<Hub>,
    account: Option<Account>,
    character: Option<gm_hub_proto::protocol::CharacterId>,
    /// When the hub last heard from this client while it plays: a session lives while it
    /// is used (HUB.md 3.1), and a zone is played without a word to the hub.
    hub_touched: Instant,
    /// Zones being left: each says its goodbye on its own thread while the frames go on;
    /// kept until it has, or for a second.
    leaving: Vec<(NetClient, Instant)>,
    /// The zone's connection ended and a person is at the client: the reason, for the
    /// characters screen.
    zone_ended: Option<String>,
}

/// The frames counted and timed, and the run's end.
struct Clock {
    stats: FrameStats,
    last_frame: Instant,
    last_title: Instant,
    started: Instant,
    #[cfg(not(target_arch = "wasm32"))]
    title_frame: usize,
    last_report: Instant,
    report_frame: usize,
    acquire_timeouts: u32,
    adapter_info: Option<wgpu::AdapterInfo>,
    exit_requested: bool,
    /// The frames presented so far: a frame's number, in a burst's table and in the
    /// sound's trace (CLIENT.md 9.1). (`FrameStats::frames` counts the gaps between them.)
    #[cfg(not(target_arch = "wasm32"))]
    presented: u64,
}

/// What the settings file holds (CLIENT.md 8): a change is written within a second.
struct Prefs {
    kept: Settings,
    #[cfg(not(target_arch = "wasm32"))]
    path: Option<std::path::PathBuf>,
}

/// What only a browser has (WEB.md 3): the device and the map its tasks deliver, the
/// first frame's time, and what the page was last told.
#[cfg(target_arch = "wasm32")]
struct Web {
    /// The GPU device and a fetched map arrive here from their tasks.
    pending_gpu: PendingSlot<(wgpu::Surface<'static>, Gpu)>,
    pending_fetch: PendingSlot<ZoneWorld>,
    /// Since when the own body, placed by the zone, waits for the world about it (a
    /// browser's arrival on land: it is neither predicted nor moved until then).
    land_wait: Option<Instant>,
    /// The zone placed the own body since the last frame (an arrival, a respawn), and where
    /// it stood at the last frame: what begins a wait (`waits_for_land`).
    land_placed: bool,
    land_at: Option<Vec3>,
    /// The zone's land, waiting for the body's place before it is opened.
    land_wanted: Option<LandWanted>,
    /// The title scene, fetched again once a zone was left (`back_to_title`).
    pending_title: std::rc::Rc<std::cell::RefCell<Option<(Bsp, u64)>>>,
    /// Milliseconds from navigation to the first frame presented (WEB.md 9).
    first_frame_ms: f64,
    /// Whether the browser had given the pointer as of the last frame.
    was_locked: bool,
    /// What the page was last told about the screens (CLIENT.md 4.1).
    told: String,
    /// What the page was last told of the text field with the keyboard (WEB.md 3.6): its
    /// value, or `None` for no field; and where the fields were, in CSS pixels.
    told_field: Option<String>,
    told_fields: Vec<f32>,
    /// The browser asks whether it may keep the password, over the picture's corner, and stays
    /// there until it is answered (WEB.md 3.9): the pointer is left free this once.
    asks_to_save: bool,
}

/// The client: what it was started with, the map, the window and the renderer on it,
/// the local walk or the zone, and the parts of a frame by concern.
struct App {
    opts: Options,
    /// What is behind the screens while no zone is played (`backdrop.rs`).
    backdrop: Backdrop,
    /// The content bundle: the manifest, the props by key (CONTENT.md 6).
    content: Content,
    /// The window, from its creation: the renderer on it (`active`) may come later.
    window: Option<Arc<Window>>,
    bsp: Bsp,
    /// The land that stands in the map's place (`--land DIR`, WORLD.md 8): the world a
    /// body walks on and the renderer draws. `bsp` is then a map of nothing that holds
    /// the land's places.
    land: Option<crate::land::Land>,
    /// The map's forges (ITEMS.md 6.6), shrines and campfires (SKILLS.md 5), read from the
    /// map whenever it changes.
    forges: Vec<gm_bsp::ForgePost>,
    shrines: Vec<Vec3>,
    /// What is seen at them.
    waters: shrine::Shrines,
    campfires: Vec<Vec3>,
    /// Its doors and chests (START.md 5, "Doors").
    doors: doors::Doors,
    /// The map's weapon racks and its practice grounds (START.md 3.3).
    racks: rack_view::Racks,
    /// The map's altars (START.md 3.2).
    altars: Vec<Vec3>,
    /// What the HUD keeps beside the zone's state (LOOK.md 3): its frame's memory, where
    /// the last frame put everything, and the map's goals and signs.
    hud_kept: HudKept,
    active: Option<Active>,
    sim: Sim,
    online: Option<Online>,
    input: Input,
    /// What is heard (SOUND.md).
    sound: crate::sound::Sound,
    /// The RPG mode's target, walk and waiting action (MODES.md 5).
    rpg: crate::rpg::Rpg,
    settings: Settings,
    /// A replay being watched instead of a game being played (ANTICHEAT.md 3.4).
    #[cfg(not(target_arch = "wasm32"))]
    playback: Option<crate::playback::Playback>,
    view: View,
    offline: Offline,
    scene: Scene,
    world: World,
    screens: Screens,
    doll: DollSpin,
    pointer: Pointer,
    session: Session,
    clock: Clock,
    prefs: Prefs,
    #[cfg(target_arch = "wasm32")]
    web: Web,
}

/// A value a browser task delivers to the frame that waits for it.
#[cfg(target_arch = "wasm32")]
type PendingSlot<T> = std::rc::Rc<std::cell::RefCell<Option<Result<T, String>>>>;

/// What a browser fetched for the zone it entered: the zone's map, or the land it runs on
/// (WORLD.md 8, "The land in a browser").
#[cfg(target_arch = "wasm32")]
enum ZoneWorld {
    Map(Box<Bsp>, u64),
    Land(Box<crate::land::Land>),
    /// No map of the name on the site, and why: it is a land's name (or nothing's), opened
    /// once the body's place is known (`await_zone_map`).
    NoMap(String, String),
    /// A map of the name on the site that is not the zone's: the zone may run a land of that
    /// name beside it (the journey's `town` on the first build, with the Town's map kept as
    /// a test map), so the land is tried as for `NoMap`, as the native client tries it.
    OtherMap(String),
}

/// A zone's land to open in a browser: its name, the zone's hash of it, why no map of the
/// name was found, since when it is wanted, whether it is being opened, and whether the
/// page was told it is taking long.
#[cfg(target_arch = "wasm32")]
struct LandWanted {
    name: String,
    hash: u64,
    no_map: String,
    /// A map of the name is on the site, of another build: with no land of the name either,
    /// the page is out of date.
    stale_map: bool,
    since: Instant,
    opened: bool,
    told: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.active.is_some() || self.window.is_some() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let attrs = Window::default_attributes()
            .with_title(gm_words::w(gm_words::W::GameName))
            .with_inner_size(winit::dpi::PhysicalSize::new(
                self.opts.width,
                self.opts.height,
            ))
            // The smallest frame the screens are made for (CLIENT.md 3).
            .with_min_inner_size(winit::dpi::PhysicalSize::new(640, 360));
        // The page owns the canvas and its size (WEB.md 5).
        #[cfg(target_arch = "wasm32")]
        let attrs = {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAttributesExtWebSys;
            let canvas = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("gm-canvas"))
                .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok());
            Window::default_attributes()
                .with_title(gm_words::w(gm_words::W::GameName))
                .with_canvas(canvas)
                .with_prevent_default(true)
                .with_focusable(true)
        };
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.fail(event_loop, &format!("window creation failed: {e}"));
                return;
            }
        };
        self.window = Some(window.clone());
        #[cfg(not(target_arch = "wasm32"))]
        {
            let instance = wgpu::Instance::new(
                wgpu::InstanceDescriptor::new_without_display_handle_from_env(),
            );
            let result = instance
                .create_surface(window.clone())
                .map_err(Error::from)
                .and_then(|surface| {
                    let gpu = Gpu::new(
                        &instance,
                        Some(&surface),
                        self.opts.software,
                        self.opts.texture_format,
                    )?;
                    self.activate(window.clone(), surface, gpu)
                });
            if let Err(e) = result {
                self.fail(event_loop, &format!("renderer setup failed: {e}"));
            }
        }
        // A browser hands out its GPU device asynchronously: the frame picks it up.
        #[cfg(target_arch = "wasm32")]
        {
            let slot = self.web.pending_gpu.clone();
            let software = self.opts.software;
            let choice = self.opts.texture_format;
            wasm_bindgen_futures::spawn_local(async move {
                let made = async {
                    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
                    // Each build draws through one API (WEB.md 3.2).
                    desc.backends = if cfg!(feature = "webgl") {
                        wgpu::Backends::GL
                    } else {
                        wgpu::Backends::BROWSER_WEBGPU
                    };
                    // WebGL2 signals a sync object only between tasks, and wgpu keeps every
                    // upload's staging copy in the module's memory until the submit's fence
                    // reads as signalled: a whole start's uploads were held at once. Nothing
                    // here reads back from the GPU, and WebGL takes the bytes at the submit,
                    // so a submission counts as done there (WEB.md 3.2).
                    #[cfg(feature = "webgl")]
                    {
                        desc.backend_options.gl.fence_behavior = wgpu::GlFenceBehavior::AutoFinish;
                    }
                    let instance = wgpu::Instance::new(desc);
                    let surface = instance
                        .create_surface(window.clone())
                        .map_err(|e| e.to_string())?;
                    let gpu = Gpu::request(&instance, Some(&surface), software, choice)
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok((surface, gpu))
                }
                .await;
                *slot.borrow_mut() = Some(made);
                window.request_redraw();
            });
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.window_event(event_loop, event);
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        self.device_event(event);
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(w) = &self.window
            && !self.clock.exit_requested
        {
            w.request_redraw();
        }
    }
}
