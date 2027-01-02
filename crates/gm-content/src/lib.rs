//! Content authoring format (MATRIX.md 10): abilities and preset builds written in TOML with
//! milliseconds and names, compiled against a tick rate into a validated
//! [`gm_core::build::ContentPack`]. Only zones and tools load content; clients receive the
//! compiled pack over the wire.
#![forbid(unsafe_code)]

pub mod cover;
pub mod fixtures;
pub mod fx;
pub mod grips;
pub mod held;
pub mod item_words;
pub mod items;
pub mod looks;
pub mod plays;
pub mod quests;
pub mod samples;
pub mod scenes;
pub mod sounds;
pub mod tuning;
pub mod wear;
pub mod words;
pub mod worn;

use std::path::Path;

use gm_core::build::{
    AbilityDef, AfterDef, BodyDef, BodyStart, Build, ContentPack, CreatureDef, Loot, NamedBuild,
    Reward, Slot, StageDef, StartDef,
};
use gm_core::matrix::{Aspects, Attributes, Element};
use gm_core::tick::{Tick, TickRate};
use gm_core::trial::{Lens, TrialDef};
use gm_core::vocab::{
    Ability, AbilityId, ApplyStatus, ArchetypeFrame, AreaEffect, Block, Bounce, Bypass, Chain,
    Cone, Cooldown, Cost, DamagePacket, DamageType, Falloff, FireMode, Firearm, Guard, Hurts,
    Interrupt, MeleeArc, Mode, MoveKind, MoveSelf, Origin, Parry, Projectile, Riposte, Shape,
    StackRule, Status, StatusTarget, Step, Timing, Trigger, Verb,
};
use serde::Deserialize;

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("reading {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("parsing {path}: {source}")]
    Toml {
        path: String,
        #[source]
        source: toml::de::Error,
    },
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    Validation(#[from] gm_core::build::ContentError),
}

/// The longest a preset's blurb may be, in characters (CLIENT.md 4.3).
pub const MAX_BLURB_CHARS: usize = 160;

/// What each preset build is, in a line or two of plain words, in the order of the pack's
/// builds: shown to a person choosing an archetype (CLIENT.md 4.3). Not part of the pack a
/// zone sends: the hub hands the blurbs out where a character is made.
pub fn load_blurbs(dir: &Path) -> Result<Vec<String>, ContentError> {
    let path = dir.join("builds.toml");
    let text = std::fs::read_to_string(&path).map_err(|source| ContentError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let file: BuildsFile = toml::from_str(&text).map_err(|source| ContentError::Toml {
        path: path.display().to_string(),
        source,
    })?;
    file.build
        .iter()
        .map(|b| {
            // Short, and nothing the client's font cannot draw.
            let blurb = b.blurb.trim();
            if blurb.is_empty()
                || blurb.chars().count() > MAX_BLURB_CHARS
                || !blurb.chars().all(|c| c == ' ' || c.is_ascii_graphic())
            {
                return Err(ContentError::Invalid(format!(
                    "build {:?}: its blurb must be 1 to {MAX_BLURB_CHARS} characters of ASCII",
                    b.name
                )));
            }
            Ok(blurb.to_string())
        })
        .collect()
}

// ---------- authoring types (TOML) ----------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AbilitiesFile {
    #[serde(default)]
    pub(crate) ability: Vec<AbilityToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildsFile {
    #[serde(default)]
    pub(crate) build: Vec<BuildToml>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreaturesFile {
    #[serde(default)]
    pub(crate) creature: Vec<CreatureToml>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrialsFile {
    #[serde(default)]
    trial: Vec<TrialToml>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct BodiesFile {
    #[serde(default)]
    body: Vec<BodyToml>,
}

/// A row of `bodies.toml` (BODIES.md 3.1).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BodyToml {
    key: String,
    name: String,
    frame: String,
    /// `melee`, `magic`, `ranged` or `by_mode` (BODIES.md 7).
    group: String,
    floors: AttributesToml,
    skill: String,
    /// The stamina pool, percent.
    #[serde(default = "hundred")]
    stamina: u8,
    blurb: String,
    /// The spread a new character starts with (START.md 3); none: the floors' own
    /// (`gm_core::build::suggested_spread`).
    suggest: Option<AttributesToml>,
    /// The element a new character starts with; none: no element.
    element: Option<String>,
    /// The control style offered first; none: action.
    mode: Option<String>,
    /// What a new character owns and wears (START.md 4): template keys of items.toml.
    #[serde(default)]
    start: BodyStartToml,
    /// The key of the body this row is the man of (BODIES.md 6.10): a row before it.
    man_of: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct BodyStartToml {
    #[serde(default)]
    weapon: String,
    #[serde(default)]
    off: String,
    #[serde(default)]
    chest: String,
    #[serde(default)]
    head: String,
    #[serde(default)]
    legs: String,
}

/// `journey.toml` (START.md 5): what a new character starts with, the stages in the
/// order they are walked, and what the world offers after them.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct JourneyFile {
    #[serde(default)]
    start: StartToml,
    #[serde(default)]
    stage: Vec<StageToml>,
    #[serde(default)]
    after: Vec<AfterToml>,
    #[serde(default)]
    essence: EssenceToml,
}

/// `[essence]`: what the smith takes to move an Essence, in silver (SKILLS.md 4).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct EssenceToml {
    #[serde(default)]
    fee: u32,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct StartToml {
    #[serde(default)]
    make: Vec<String>,
    #[serde(default)]
    purse: u32,
    #[serde(default)]
    kits: u8,
    #[serde(default)]
    fps: FpsStartToml,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FpsStartToml {
    #[serde(default)]
    weapon: String,
    #[serde(default)]
    ammo: String,
    #[serde(default)]
    rounds: u16,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StageToml {
    key: String,
    name: String,
    #[serde(default)]
    place: String,
    zone: String,
    task: String,
    #[serde(default)]
    lesson: String,
    trial: String,
    /// `second`, `spell`, `signature`, `arena`.
    #[serde(default)]
    opens: Vec<String>,
    #[serde(default)]
    reward: RewardToml,
    /// The part it is of (START.md 5, "Stages in parts"); none, or `journey`: the journey's.
    #[serde(default)]
    part: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RewardToml {
    #[serde(default)]
    coin: u32,
    #[serde(default)]
    kits: u8,
    #[serde(default)]
    ammo: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AfterToml {
    key: String,
    name: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    zone: String,
    #[serde(default)]
    needs: String,
}

fn hundred() -> u8 {
    100
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AbilityToml {
    pub(crate) key: String,
    name: String,
    slot: String,
    aspect: Option<String>,
    /// The look fields (CONTENT.md 3): a picture, the prop held while this is the primary
    /// and nothing is worn, the patch its cues use. Read by `looks`, not compiled.
    #[serde(default)]
    pub(crate) icon: Option<String>,
    #[serde(default)]
    pub(crate) prop: Option<String>,
    #[serde(default)]
    pub(crate) sound: Option<String>,
    /// Its effect recipe (CONTENT.md 3, FEEL.md 4): a key of `fx.toml`. Read by `looks`.
    #[serde(default)]
    pub(crate) fx: Option<String>,
    /// A secondary's weapons (BODIES.md 3.6): the props whose weapon brings it as its
    /// second move. Read by `looks`, not compiled.
    #[serde(default)]
    pub(crate) secondary_of: Vec<String>,
    /// An active's weapons (BODIES.md 7.2): the props whose weapon brings it as its spell.
    #[serde(default)]
    pub(crate) spell_of: Vec<String>,
    /// A form's weapons (SKILLS.md 4): the props whose weapon the Essence takes it in.
    #[serde(default)]
    pub(crate) essence_of: Vec<String>,
    /// Squad slots the ability adds while slotted (COMPANIONS.md 3.2).
    #[serde(default)]
    squad: u8,
    /// Only creatures may slot it (COMPANIONS.md 8.1).
    #[serde(default)]
    creature: bool,
    /// A melee primary a gun build may hold (MODES.md 2): the knife.
    #[serde(default)]
    gun_melee: bool,
    #[serde(default)]
    cooldown_ms: u32,
    cooldown_group: Option<u8>,
    #[serde(default)]
    stamina: u16,
    #[serde(default)]
    focus: u16,
    /// Per mille of the pool's maximum (SKILLS.md 3): the signatures' price.
    #[serde(default)]
    stamina_share: u16,
    #[serde(default)]
    focus_share: u16,
    /// Kept for its row (builds name abilities by position), offered by no weapon.
    #[serde(default)]
    pub(crate) retired: bool,
    #[serde(default = "one")]
    move_scale: f32,
    #[serde(default = "never")]
    interrupt: String,
    /// The next stage of a chain (MODES.md 4.3).
    chain: Option<ChainToml>,
    /// A firearm's numbers (MODES.md 3.2).
    firearm: Option<FirearmToml>,
    /// A heavy blow (GEAR.md 7): a blocker pays twice, a stagger does not stop it past its
    /// windup. The two-handers.
    #[serde(default)]
    heavy: bool,
    /// The stack a shot draws one of (GEAR.md 7): the bow's arrow.
    #[serde(default)]
    ammo: String,
    /// How far a target-action reaches (MODES.md 5.3); without it, a melee arc's reach,
    /// an aimed area's range, the length of a cone from the body, or 600 for a bolt.
    range: Option<f32>,
    /// How long the script goes on after its last step (VOCABULARY.md 6): the body held
    /// in the pose while what it let go is in the air. At most 2000.
    #[serde(default)]
    recovery_ms: u32,
    #[serde(default)]
    step: Vec<StepToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainToml {
    next: String,
    window_ms: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FirearmToml {
    magazine: u8,
    /// The stack the reserve is drawn from (MODES.md 11.2); none: the magazine once.
    #[serde(default)]
    ammo: String,
    reload_ms: u32,
    cycle_ms: u32,
    #[serde(default = "semi")]
    fire: String,
    #[serde(default = "one")]
    headshot: f32,
    #[serde(default)]
    scope: u8,
    #[serde(default)]
    recoil: Vec<[f32; 2]>,
    cone: FireConeToml,
}

fn semi() -> String {
    "semi".into()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FireConeToml {
    stand: f32,
    crouch: f32,
    /// The base while the scope is up; a quarter of `stand` when absent (MODES.md 3.4).
    scoped: Option<f32>,
    #[serde(rename = "move")]
    moving: f32,
    air: f32,
    shot: f32,
    recover_ms: u32,
}

/// The bolt's reach when content names none (MODES.md 5.3), and the bolt flies that far.
const DEFAULT_BOLT_RANGE: f32 = 600.0;

/// How far a bolt can fly, in units: its speed over the lifetime content gives it, less what
/// its drag takes. This is the length of its path. One that falls spends some of it on the
/// arc, so over level ground it reaches a little less: the bound is from above. (A zone
/// rounds the lifetime up to its own ticks, so at 20 Hz a bolt may fly a tick farther; the
/// reach is the same in every zone.)
fn flight_of(p: &ProjectileToml) -> f32 {
    let secs = p.lifetime_ms as f32 / 1000.0;
    if p.drag > 0.0 {
        p.speed * (1.0 - (-p.drag * secs).exp()) / p.drag
    } else {
        p.speed * secs
    }
}

fn one() -> f32 {
    1.0
}

fn never() -> String {
    "never".into()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StepToml {
    #[serde(default)]
    at_ms: u32,
    melee_arc: Option<MeleeToml>,
    projectile: Option<ProjectileToml>,
    area_effect: Option<AreaToml>,
    apply_status: Option<StatusToml>,
    move_self: Option<MoveToml>,
    guard: Option<GuardToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DamageToml {
    amount: u16,
    #[serde(rename = "type")]
    dtype: String,
    #[serde(default)]
    bypass: Vec<String>,
    #[serde(default)]
    knockback: f32,
    #[serde(default)]
    stagger: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeleeToml {
    reach: f32,
    arc: f32,
    #[serde(default = "forty")]
    half_height: f32,
    windup_ms: u32,
    active_ms: u32,
    recovery_ms: u32,
    damage: DamageToml,
    #[serde(default = "one_u8")]
    max_targets: u8,
    #[serde(default = "one")]
    cleave_falloff: f32,
    #[serde(default = "yes")]
    parryable: bool,
    #[serde(default)]
    hit_stop_ms: u32,
    /// The magnet's turn in degrees (MODES.md 4.2).
    #[serde(default)]
    assist: f32,
}

fn forty() -> f32 {
    40.0
}

fn one_u8() -> u8 {
    1
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BounceToml {
    count: u8,
    restitution: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectileToml {
    speed: f32,
    #[serde(default)]
    gravity: f32,
    radius: f32,
    lifetime_ms: u32,
    damage: DamageToml,
    #[serde(default)]
    pierce: u8,
    bounce: Option<BounceToml>,
    #[serde(default)]
    drag: f32,
    spawn: OriginToml,
    #[serde(default)]
    inherit_velocity: f32,
    #[serde(default)]
    spread: f32,
    #[serde(default = "one_u8")]
    count: u8,
    #[serde(default)]
    on_hit: Vec<TriggerToml>,
    #[serde(default)]
    on_expire: Vec<TriggerToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TriggerToml {
    status: Option<StatusToml>,
    area: Option<AreaToml>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum OriginToml {
    Named(String),
    Weapon {
        weapon: [f32; 3],
    },
    Point {
        point: [f32; 3],
    },
    /// Where the actor aims, within this range (VOCABULARY.md 4).
    Aim {
        aim: f32,
    },
    /// On the floor this far before the body.
    Ahead {
        ahead: f32,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShapeToml {
    sphere: Option<SphereToml>,
    cylinder: Option<CylinderToml>,
    cone: Option<ConeToml>,
    #[serde(rename = "box")]
    box_: Option<BoxToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SphereToml {
    radius: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CylinderToml {
    radius: f32,
    height: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConeToml {
    length: f32,
    half_angle: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoxToml {
    half_extents: [f32; 3],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AreaToml {
    shape: ShapeToml,
    origin: OriginToml,
    #[serde(default)]
    delay_ms: u32,
    #[serde(default)]
    duration_ms: u32,
    #[serde(default)]
    interval_ms: u32,
    damage: Option<DamageToml>,
    #[serde(default = "everyone_s")]
    hurts: String,
    #[serde(default)]
    effects: Vec<StatusToml>,
    #[serde(default = "none_s")]
    falloff: String,
    #[serde(default)]
    max_targets: u8,
    #[serde(default)]
    requires_los: bool,
    #[serde(default)]
    exclude_actor: bool,
}

fn everyone_s() -> String {
    "everyone".into()
}

fn none_s() -> String {
    "none".into()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StatusToml {
    status: String,
    duration_ms: u32,
    #[serde(default)]
    magnitude: f32,
    #[serde(default = "one_u8")]
    max_stacks: u8,
    #[serde(default = "refresh")]
    stacking: String,
    target: String,
    #[serde(default = "yes")]
    dispellable: bool,
}

fn refresh() -> String {
    "refresh".into()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoveToml {
    dash: Option<DashToml>,
    leap: Option<LeapToml>,
    charge: Option<ChargeToml>,
    blink: Option<BlinkToml>,
    #[serde(default)]
    cancelable: bool,
    #[serde(default)]
    keep_friction: bool,
    #[serde(default)]
    iframes_ms: u32,
    /// `"recovery"`: may cut another ability's recovery short (MODES.md 4.4).
    cancel: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DashToml {
    speed: f32,
    duration_ms: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LeapToml {
    forward: f32,
    up: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChargeToml {
    speed: f32,
    duration_ms: u32,
    #[serde(default = "yes")]
    stop_on_hit: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BlinkToml {
    distance: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GuardToml {
    block: Option<BlockToml>,
    parry: Option<ParryToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BlockToml {
    arc: f32,
    mitigation: f32,
    stamina_per_hit: u16,
    #[serde(default)]
    stops_projectiles: bool,
    #[serde(default = "one")]
    move_speed_scale: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParryToml {
    arc: f32,
    window_ms: u32,
    whiff_recovery_ms: u32,
    #[serde(default)]
    on_success: Vec<RiposteToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RiposteToml {
    status: Option<StatusToml>,
    swing: Option<MeleeToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildToml {
    pub(crate) name: String,
    blurb: String,
    /// The archetype's picture (CONTENT.md 3).
    #[serde(default)]
    pub(crate) icon: Option<String>,
    /// The game the archetype plays (MODES.md 2): `gun`, `action` or `rpg`.
    #[serde(default = "action")]
    pub(crate) mode: String,
    /// Who a companion or a bot of it is drawn as, and what its hands hold where no hub
    /// says it (CONTENT.md 3.2).
    #[serde(default)]
    pub(crate) model: Option<String>,
    #[serde(default)]
    pub(crate) holds: Option<String>,
    #[serde(default)]
    pub(crate) off: Option<String>,
    pub(crate) frame: String,
    /// The body the preset is (BODIES.md 7.5): the bots and the arena fight as bodies
    /// since 2026-10-20, so the groups and the affinity are measured. Optional: a
    /// fixture's preset may be bodiless.
    #[serde(default)]
    body: Option<String>,
    attributes: AttributesToml,
    aspects: Vec<String>,
    primary: String,
    secondary: String,
    guard: Option<String>,
    #[serde(default)]
    actives: Vec<String>,
}

fn action() -> String {
    "action".into()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AttributesToml {
    str: u8,
    agi: u8,
    con: u8,
    int: u8,
    spr: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreatureToml {
    pub(crate) key: String,
    name: String,
    /// The look fields (CONTENT.md 3.2): who it is drawn as, what its hands hold, how
    /// large, whether it is a thing; its portrait.
    #[serde(default)]
    pub(crate) model: Option<String>,
    #[serde(default)]
    pub(crate) holds: Option<String>,
    #[serde(default)]
    pub(crate) off: Option<String>,
    #[serde(default = "one")]
    pub(crate) scale: f32,
    #[serde(default)]
    pub(crate) rigid: bool,
    #[serde(default)]
    pub(crate) sheathes: bool,
    #[serde(default)]
    pub(crate) icon: Option<String>,
    pub(crate) frame: String,
    aspects: Vec<String>,
    attributes: AttributesToml,
    health: u16,
    #[serde(default)]
    stagger_threshold: u16,
    primary: String,
    secondary: String,
    guard: Option<String>,
    #[serde(default)]
    actives: Vec<String>,
    sight: f32,
    leash: f32,
    #[serde(default)]
    boss: bool,
    #[serde(default)]
    respawn_s: u16,
    loot: Option<LootToml>,
    #[serde(default)]
    still: bool,
    #[serde(default)]
    kneels: bool,
    #[serde(default)]
    npc: bool,
    #[serde(default)]
    role: String,
    #[serde(default)]
    wears: WearsToml,
    #[serde(default = "one")]
    might: f32,
    /// The share of a body's health its blows always leave (a teacher's); 0: they kill.
    #[serde(default)]
    spares: f32,
}

/// What an npc wears for its look (ITEMS.md 6.6), a template a body place.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct WearsToml {
    #[serde(default)]
    chest: String,
    #[serde(default)]
    head: String,
    #[serde(default)]
    legs: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LootToml {
    components: u8,
    standard: Vec<String>,
    top: Vec<String>,
    #[serde(default)]
    coin: u32,
    /// One of each to everybody the kill pays: stacks of items.toml.
    #[serde(default)]
    each: Vec<String>,
}

/// All of it, per mille.
fn whole() -> u16 {
    1000
}

/// `acts` of a `[[trial]]`: blows landed, blows taken while it held the fight, heals that were
/// needed.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct ActsToml {
    struck: u16,
    guarded: u16,
    mended: u16,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrialToml {
    key: String,
    name: String,
    map: String,
    /// Empty: an act (the first blow, the rite); no clear passes it.
    #[serde(default)]
    encounter: String,
    /// The candidate's own share of the damage, per mille, or the last blow (START.md 5).
    #[serde(default)]
    own: u16,
    /// The pass waits while venom is on the candidate (START.md 5, the Antechamber).
    #[serde(default)]
    wash: bool,
    /// Or so many of its own acts that told in it, of any one kind; 0: no number will do.
    #[serde(default)]
    acts: ActsToml,
    /// The same beside one of the party who has the stage already; none: not asked.
    #[serde(default)]
    beside: ActsToml,
    /// For how many seconds a lent squad holds back for a commander who has not taken part
    /// (START.md 5); 0: it does not.
    #[serde(default)]
    hold_s: u16,
    /// What its harm to the stage's creatures is while its commander has not passed the
    /// stage, per mille.
    #[serde(default = "whole")]
    squad_harm: u16,
    /// Beaten, its creatures stay down this many seconds and do not strike first at who
    /// beat them (START.md 5, the Yard); 0: the creature's own `respawn_s`.
    #[serde(default)]
    rest_s: u16,
    /// Every post of this creature on the map is this trial's, whatever its encounter is
    /// called (START.md 5, the Yard).
    #[serde(default)]
    creature: String,
    /// The creature is a teacher: his rounds (`strike`, `turn`, `skill`), how many blows the
    /// first asks for, and how long he stays on his knee between two.
    #[serde(default)]
    rounds: Vec<String>,
    #[serde(default)]
    blows: u8,
    #[serde(default)]
    knee_s: u16,
    #[serde(default)]
    time_limit_s: u32,
    max_party_deaths: Option<u8>,
    #[serde(default)]
    max_humans: u8,
    #[serde(default)]
    role: RoleToml,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleToml {
    #[serde(default)]
    damage: u16,
    #[serde(default)]
    tank: u16,
    #[serde(default)]
    healing: u16,
    #[serde(default)]
    command: u16,
}

// ---------- compilation ----------

struct Ctx {
    rate: TickRate,
    key: String,
}

impl Ctx {
    fn err<T>(&self, msg: impl Into<String>) -> Result<T, ContentError> {
        Err(ContentError::Invalid(format!(
            "{}: {}",
            self.key,
            msg.into()
        )))
    }

    fn ticks(&self, ms: u32) -> Tick {
        self.rate.ms_to_ticks(ms)
    }

    fn damage_type(&self, s: &str) -> Result<DamageType, ContentError> {
        DamageType::ALL
            .into_iter()
            .find(|t| t.name() == s)
            .map_or_else(|| self.err(format!("unknown damage type {s:?}")), Ok)
    }

    fn element(&self, s: &str) -> Result<Element, ContentError> {
        Element::ALL
            .into_iter()
            .find(|e| e.name() == s)
            .map_or_else(|| self.err(format!("unknown element {s:?}")), Ok)
    }

    fn status_name(&self, s: &str) -> Result<Status, ContentError> {
        Status::ALL
            .into_iter()
            .find(|st| st.name() == s)
            .map_or_else(|| self.err(format!("unknown status {s:?}")), Ok)
    }

    fn damage(&self, d: &DamageToml) -> Result<DamagePacket, ContentError> {
        let mut bypass = Bypass::NONE;
        for b in &d.bypass {
            bypass = bypass.union(match b.as_str() {
                "armor" | "armour" => Bypass::ARMOR,
                "magic_shield" => Bypass::MAGIC_SHIELD,
                "evasion" => Bypass::EVASION,
                other => return self.err(format!("unknown bypass {other:?}")),
            });
        }
        Ok(DamagePacket {
            amount: d.amount,
            dtype: self.damage_type(&d.dtype)?,
            bypass,
            knockback: d.knockback,
            stagger: d.stagger,
        })
    }

    fn melee(&self, m: &MeleeToml) -> Result<MeleeArc, ContentError> {
        Ok(MeleeArc {
            reach: m.reach,
            arc_deg: m.arc,
            half_height: m.half_height,
            timing: Timing {
                windup: self.ticks(m.windup_ms),
                active: self.ticks(m.active_ms),
                recovery: self.ticks(m.recovery_ms),
            },
            damage: self.damage(&m.damage)?,
            max_targets: m.max_targets,
            cleave_falloff: m.cleave_falloff,
            parryable: m.parryable,
            hit_stop: self.ticks(m.hit_stop_ms),
            assist_deg: m.assist,
        })
    }

    fn origin(&self, o: &OriginToml) -> Result<Origin, ContentError> {
        Ok(match o {
            OriginToml::Named(s) => match s.as_str() {
                "self_feet" => Origin::SelfFeet,
                "self_eyes" => Origin::SelfEyes,
                "impact" => Origin::Impact,
                other => return self.err(format!("unknown origin {other:?}")),
            },
            OriginToml::Weapon { weapon } => Origin::Weapon { offset: *weapon },
            OriginToml::Point { point } => Origin::Point(*point),
            OriginToml::Aim { aim } => Origin::Aim { range: *aim },
            OriginToml::Ahead { ahead } => Origin::Ahead { distance: *ahead },
        })
    }

    fn shape(&self, s: &ShapeToml) -> Result<Shape, ContentError> {
        let n = s.sphere.is_some() as u8
            + s.cylinder.is_some() as u8
            + s.cone.is_some() as u8
            + s.box_.is_some() as u8;
        if n != 1 {
            return self.err("a shape is exactly one of sphere, cylinder, cone, box");
        }
        Ok(if let Some(x) = &s.sphere {
            Shape::Sphere { radius: x.radius }
        } else if let Some(x) = &s.cylinder {
            Shape::Cylinder {
                radius: x.radius,
                height: x.height,
            }
        } else if let Some(x) = &s.cone {
            Shape::Cone {
                length: x.length,
                half_angle_deg: x.half_angle,
            }
        } else {
            let b = s.box_.as_ref().expect("counted");
            Shape::Box {
                half_extents: b.half_extents,
            }
        })
    }

    fn status(&self, s: &StatusToml) -> Result<ApplyStatus, ContentError> {
        Ok(ApplyStatus {
            status: self.status_name(&s.status)?,
            duration: self.ticks(s.duration_ms),
            magnitude: s.magnitude,
            max_stacks: s.max_stacks,
            stacking: match s.stacking.as_str() {
                "refresh" => StackRule::Refresh,
                "extend" => StackRule::Extend,
                "independent" => StackRule::Independent,
                other => return self.err(format!("unknown stacking {other:?}")),
            },
            target: match s.target.as_str() {
                "actor" => StatusTarget::Actor,
                "hit" => StatusTarget::Hit,
                "area" => StatusTarget::Area,
                "allies" => StatusTarget::Allies,
                other => return self.err(format!("unknown status target {other:?}")),
            },
            dispellable: s.dispellable,
        })
    }

    fn area(&self, a: &AreaToml) -> Result<AreaEffect, ContentError> {
        Ok(AreaEffect {
            shape: self.shape(&a.shape)?,
            origin: self.origin(&a.origin)?,
            delay: self.ticks(a.delay_ms),
            duration: self.ticks(a.duration_ms),
            interval: self.ticks(a.interval_ms),
            damage: a.damage.as_ref().map(|d| self.damage(d)).transpose()?,
            hurts: match a.hurts.as_str() {
                "everyone" => Hurts::Everyone,
                "foes" => Hurts::Foes,
                other => return self.err(format!("unknown side {other:?} for `hurts`")),
            },
            effects: a
                .effects
                .iter()
                .map(|s| self.status(s))
                .collect::<Result<_, _>>()?,
            falloff: match a.falloff.as_str() {
                "none" => Falloff::None,
                "linear" => Falloff::Linear,
                "inverse_square" => Falloff::InverseSquare,
                other => return self.err(format!("unknown falloff {other:?}")),
            },
            max_targets: a.max_targets,
            requires_los: a.requires_los,
            exclude_actor: a.exclude_actor,
        })
    }

    fn trigger(&self, t: &TriggerToml) -> Result<Trigger, ContentError> {
        match (&t.status, &t.area) {
            (Some(s), None) => Ok(Trigger::Status(self.status(s)?)),
            (None, Some(a)) => Ok(Trigger::Area(self.area(a)?)),
            _ => self.err("a trigger is exactly one of status, area"),
        }
    }

    fn projectile(&self, p: &ProjectileToml) -> Result<Projectile, ContentError> {
        let bolt = Projectile {
            speed: p.speed,
            gravity_scale: p.gravity,
            radius: p.radius,
            lifetime: self.ticks(p.lifetime_ms),
            damage: self.damage(&p.damage)?,
            pierce: p.pierce,
            bounce: p.bounce.as_ref().map_or(Bounce::default(), |b| Bounce {
                count: b.count,
                restitution: b.restitution,
            }),
            drag: p.drag,
            spawn: self.origin(&p.spawn)?,
            inherit_velocity: p.inherit_velocity,
            spread_deg: p.spread,
            count: p.count,
            on_hit: p
                .on_hit
                .iter()
                .map(|t| self.trigger(t))
                .collect::<Result<_, _>>()?,
            on_expire: p
                .on_expire
                .iter()
                .map(|t| self.trigger(t))
                .collect::<Result<_, _>>()?,
        };
        // (VOCABULARY.md 5.2: a bolt for the caster's side is that and nothing else.)
        let for_allies =
            |t: &Trigger| matches!(t, Trigger::Status(s) if s.target == StatusTarget::Allies);
        if bolt.on_hit.iter().any(for_allies) && !bolt.a_gift() {
            return self.err(
                "a bolt whose on_hit is for \"allies\" hurts nobody and carries nothing else",
            );
        }
        Ok(bolt)
    }

    fn move_self(&self, m: &MoveToml) -> Result<MoveSelf, ContentError> {
        let n = m.dash.is_some() as u8
            + m.leap.is_some() as u8
            + m.charge.is_some() as u8
            + m.blink.is_some() as u8;
        if n != 1 {
            return self.err("move_self is exactly one of dash, leap, charge, blink");
        }
        let kind = if let Some(d) = &m.dash {
            MoveKind::Dash {
                speed: d.speed,
                duration: self.ticks(d.duration_ms),
            }
        } else if let Some(l) = &m.leap {
            MoveKind::Leap {
                forward: l.forward,
                up: l.up,
            }
        } else if let Some(c) = &m.charge {
            MoveKind::Charge {
                speed: c.speed,
                duration: self.ticks(c.duration_ms),
                stop_on_hit: c.stop_on_hit,
            }
        } else {
            MoveKind::Blink {
                distance: m.blink.as_ref().expect("counted").distance,
            }
        };
        let cancel_recovery = match m.cancel.as_deref() {
            None => false,
            Some("recovery") => true,
            Some(other) => return self.err(format!("unknown cancel {other:?}")),
        };
        Ok(MoveSelf {
            kind,
            cancelable: m.cancelable,
            keep_friction: m.keep_friction,
            iframes: self.ticks(m.iframes_ms),
            cancel_recovery,
        })
    }

    fn guard(&self, g: &GuardToml) -> Result<Guard, ContentError> {
        match (&g.block, &g.parry) {
            (Some(b), None) => Ok(Guard::Block(Block {
                arc_deg: b.arc,
                mitigation: b.mitigation,
                stamina_per_hit: b.stamina_per_hit,
                stops_projectiles: b.stops_projectiles,
                move_speed_scale: b.move_speed_scale,
            })),
            (None, Some(p)) => Ok(Guard::Parry(Parry {
                arc_deg: p.arc,
                window: self.ticks(p.window_ms),
                whiff_recovery: self.ticks(p.whiff_recovery_ms),
                on_success: p
                    .on_success
                    .iter()
                    .map(|r| match (&r.status, &r.swing) {
                        (Some(s), None) => Ok(Riposte::Status(self.status(s)?)),
                        (None, Some(m)) => Ok(Riposte::Swing(self.melee(m)?)),
                        _ => self.err("a riposte is exactly one of status, swing"),
                    })
                    .collect::<Result<_, _>>()?,
            })),
            _ => self.err("guard is exactly one of block, parry"),
        }
    }

    fn step(&self, s: &StepToml) -> Result<Step, ContentError> {
        let n = s.melee_arc.is_some() as u8
            + s.projectile.is_some() as u8
            + s.area_effect.is_some() as u8
            + s.apply_status.is_some() as u8
            + s.move_self.is_some() as u8
            + s.guard.is_some() as u8;
        if n != 1 {
            return self.err("a step is exactly one verb");
        }
        let verb = if let Some(m) = &s.melee_arc {
            Verb::MeleeArc(self.melee(m)?)
        } else if let Some(p) = &s.projectile {
            Verb::Projectile(self.projectile(p)?)
        } else if let Some(a) = &s.area_effect {
            Verb::AreaEffect(self.area(a)?)
        } else if let Some(st) = &s.apply_status {
            Verb::ApplyStatus(self.status(st)?)
        } else if let Some(m) = &s.move_self {
            Verb::MoveSelf(self.move_self(m)?)
        } else {
            Verb::Guard(self.guard(s.guard.as_ref().expect("counted"))?)
        };
        Ok(Step {
            at: self.ticks(s.at_ms),
            verb,
        })
    }
}

fn compile_ability(
    a: &AbilityToml,
    index: usize,
    keys: &[String],
    rate: TickRate,
) -> Result<AbilityDef, ContentError> {
    let ctx = Ctx {
        rate,
        key: a.key.clone(),
    };
    let slot = match a.slot.as_str() {
        "primary" => Slot::Primary,
        "secondary" => Slot::Secondary,
        "guard" => Slot::Guard,
        "active" => Slot::Active,
        "extra" => Slot::Extra,
        other => return ctx.err(format!("unknown slot {other:?}")),
    };
    if a.stamina_share > 1000 || a.focus_share > 1000 {
        return ctx.err("a share is per mille of the pool: at most 1000");
    }
    let chain = a
        .chain
        .as_ref()
        .map(|c| {
            let next = keys.iter().position(|k| *k == c.next).ok_or_else(|| {
                ContentError::Invalid(format!(
                    "{}: chain names unknown ability {:?}",
                    a.key, c.next
                ))
            })?;
            Ok::<_, ContentError>(Chain {
                next: next as u16,
                window: ctx.ticks(c.window_ms),
            })
        })
        .transpose()?;
    let firearm = a
        .firearm
        .as_ref()
        .map(|f| {
            let fire = match f.fire.as_str() {
                "auto" => FireMode::Auto,
                "semi" => FireMode::Semi,
                "bolt" => FireMode::Bolt,
                other => return ctx.err(format!("unknown fire {other:?}")),
            };
            Ok(Firearm {
                magazine: f.magazine,
                ammo: f.ammo.clone(),
                reload: ctx.ticks(f.reload_ms),
                cycle: ctx.ticks(f.cycle_ms),
                fire,
                headshot: f.headshot,
                scope: f.scope,
                recoil: f.recoil.iter().map(|p| (p[0], p[1])).collect(),
                cone: Cone {
                    stand: f.cone.stand,
                    crouch: f.cone.crouch,
                    scoped: f
                        .cone
                        .scoped
                        .unwrap_or(f.cone.stand * gm_core::sim::SCOPED_CONE),
                    moving: f.cone.moving,
                    air: f.cone.air,
                    shot: f.cone.shot,
                    recover: ctx.ticks(f.cone.recover_ms),
                },
            })
        })
        .transpose()?;
    let interrupt = match a.interrupt.as_str() {
        "never" => Interrupt::Never,
        "on_damage" => Interrupt::OnDamage,
        "on_stagger" => Interrupt::OnStagger,
        other => return ctx.err(format!("unknown interrupt {other:?}")),
    };
    let aspect = a.aspect.as_deref().map(|s| ctx.element(s)).transpose()?;
    let steps = a
        .step
        .iter()
        .map(|s| ctx.step(s))
        .collect::<Result<Vec<_>, _>>()?;
    // The reach of a target-action (MODES.md 5.3), when content leaves it to the verbs. A
    // bolt is never aimed farther than it flies (Illusion Slash flew 450 and was aimed at
    // 600: it ended in the air before the master it was thrown at, 2026-12-24).
    let bolts = a.step.iter().filter_map(|s| s.projectile.as_ref());
    let flight = bolts.map(flight_of).fold(f32::INFINITY, f32::min);
    if let Some(range) = a.range
        && range > flight
    {
        return ctx.err(format!(
            "its range is {range} units and its bolt flies only {flight:.0}"
        ));
    }
    let range = a.range.unwrap_or_else(|| {
        steps
            .iter()
            .find_map(|s| match &s.verb {
                Verb::MeleeArc(m) => Some(m.reach),
                Verb::Projectile(_) => Some(DEFAULT_BOLT_RANGE.min(flight)),
                Verb::AreaEffect(ae) => ae.reach(),
                _ => None,
            })
            .unwrap_or(0.0)
    });
    // A firearm's cycle is its cooldown (MODES.md 3.2).
    let cooldown_ticks = match &firearm {
        Some(f) => f.cycle,
        None => ctx.ticks(a.cooldown_ms),
    };
    Ok(AbilityDef {
        key: a.key.clone(),
        ability: Ability {
            id: AbilityId(index as u16 + 1),
            name: a.name.clone(),
            cost: Cost {
                stamina: a.stamina,
                focus: a.focus,
                stamina_share: a.stamina_share,
                focus_share: a.focus_share,
            },
            cooldown: Cooldown {
                ticks: cooldown_ticks,
                group: a.cooldown_group,
            },
            steps,
            move_scale: a.move_scale,
            interrupt,
            chain,
            firearm,
            range,
            recovery: ctx.ticks(a.recovery_ms),
            heavy: a.heavy,
            ammo: a.ammo.clone(),
        },
        slot,
        aspect,
        squad: a.squad,
        creature: a.creature,
        gun_melee: a.gun_melee,
    })
}

/// What a build and a creature share: the frame, the attributes, the aspects and the
/// slotted abilities by key.
struct KitToml<'a> {
    what: &'a str,
    name: &'a str,
    /// The mode (MODES.md 2); a creature plays none.
    mode: Option<&'a str>,
    frame: &'a str,
    /// The body (BODIES.md 7.5), a preset's; a creature has none.
    body: Option<&'a str>,
    aspects: &'a [String],
    attributes: &'a AttributesToml,
    primary: &'a str,
    secondary: &'a str,
    guard: Option<&'a str>,
    actives: &'a [String],
}

fn frame_of(name: &str) -> Option<ArchetypeFrame> {
    match name {
        "colossus" => Some(ArchetypeFrame::Colossus),
        "striker" => Some(ArchetypeFrame::Striker),
        "caster" => Some(ArchetypeFrame::Caster),
        "infiltrator" => Some(ArchetypeFrame::Infiltrator),
        _ => None,
    }
}

/// A blurb short enough for its screen, and nothing the client's font cannot draw.
fn checked_blurb(what: &str, name: &str, blurb: &str) -> Result<String, ContentError> {
    let blurb = blurb.trim();
    if blurb.is_empty()
        || blurb.chars().count() > MAX_BLURB_CHARS
        || !blurb.chars().all(|c| c == ' ' || c.is_ascii_graphic())
    {
        return Err(ContentError::Invalid(format!(
            "{what} {name:?}: its blurb must be 1 to {MAX_BLURB_CHARS} characters of ASCII"
        )));
    }
    Ok(blurb.to_string())
}

fn compile_body_def(b: &BodyToml, pack: &ContentPack) -> Result<BodyDef, ContentError> {
    let err = |msg: String| ContentError::Invalid(format!("body {}: {msg}", b.key));
    if !looks::valid_key(&b.key) {
        return Err(err("the key is not a key".into()));
    }
    let floors = Attributes::new(
        b.floors.str,
        b.floors.agi,
        b.floors.con,
        b.floors.int,
        b.floors.spr,
    );
    Ok(BodyDef {
        key: b.key.clone(),
        name: b.name.clone(),
        frame: frame_of(&b.frame).ok_or_else(|| err(format!("unknown frame {:?}", b.frame)))?,
        group: gm_core::build::BodyGroup::from_name(&b.group).ok_or_else(|| {
            err(format!(
                "unknown group {:?} (melee, magic, ranged, by_mode)",
                b.group
            ))
        })?,
        floors,
        skill: pack
            .find(&b.skill)
            .ok_or_else(|| err(format!("unknown skill {:?}", b.skill)))?,
        stamina: b.stamina,
        blurb: checked_blurb("body", &b.key, &b.blurb)?,
        suggested: match &b.suggest {
            Some(s) => Attributes::new(s.str, s.agi, s.con, s.int, s.spr),
            None => gm_core::build::suggested_spread(floors),
        },
        element: match &b.element {
            None => None,
            Some(name) => Some(
                Element::ALL
                    .into_iter()
                    .find(|e| e.name() == name.as_str())
                    .ok_or_else(|| err(format!("unknown element {name:?}")))?,
            ),
        },
        mode: match &b.mode {
            None => Mode::Action,
            Some(m) => Mode::from_name(m).ok_or_else(|| err(format!("unknown mode {m:?}")))?,
        },
        start: BodyStart {
            weapon: b.start.weapon.clone(),
            off: b.start.off.clone(),
            chest: b.start.chest.clone(),
            head: b.start.head.clone(),
            legs: b.start.legs.clone(),
        },
        // (That she is before him, and that he is hers in all but who he is, is the
        // pack's own check: `ContentPack::validate`.)
        man_of: match &b.man_of {
            None => None,
            Some(woman) => Some(
                pack.body(woman)
                    .ok_or_else(|| err(format!("is the man of {woman:?}, no body before it")))?,
            ),
        },
    })
}

fn compile_body(b: &KitToml<'_>, pack: &ContentPack) -> Result<Build, ContentError> {
    let err = |msg: String| ContentError::Invalid(format!("{} {}: {msg}", b.what, b.name));
    let find = |key: &str| {
        pack.find(key)
            .ok_or_else(|| err(format!("unknown ability {key:?}")))
    };
    let frame = frame_of(b.frame).ok_or_else(|| err(format!("unknown frame {:?}", b.frame)))?;
    let mut aspects = Aspects::NONE;
    for a in b.aspects {
        let e = Element::ALL
            .into_iter()
            .find(|e| e.name() == a.as_str())
            .ok_or_else(|| err(format!("unknown aspect {a:?}")))?;
        aspects.0 |= Aspects::one(e).0;
    }
    let mode = match b.mode {
        None => Mode::Action,
        Some(m) => Mode::from_name(m).ok_or_else(|| err(format!("unknown mode {m:?}")))?,
    };
    let body = b
        .body
        .map(|key| {
            pack.body(key)
                .ok_or_else(|| err(format!("unknown body {key:?}")))
        })
        .transpose()?;
    Ok(Build {
        mode,
        body,
        frame,
        attributes: Attributes::new(
            b.attributes.str,
            b.attributes.agi,
            b.attributes.con,
            b.attributes.int,
            b.attributes.spr,
        ),
        aspects,
        primary: find(b.primary)?,
        secondary: find(b.secondary)?,
        guard: b.guard.map(find).transpose()?,
        actives: b
            .actives
            .iter()
            .map(|k| find(k))
            .collect::<Result<_, _>>()?,
    })
}

fn compile_build(b: &BuildToml, pack: &ContentPack) -> Result<NamedBuild, ContentError> {
    Ok(NamedBuild {
        name: b.name.clone(),
        build: compile_body(
            &KitToml {
                what: "build",
                name: &b.name,
                mode: Some(&b.mode),
                frame: &b.frame,
                body: b.body.as_deref(),
                aspects: &b.aspects,
                attributes: &b.attributes,
                primary: &b.primary,
                secondary: &b.secondary,
                guard: b.guard.as_deref(),
                actives: &b.actives,
            },
            pack,
        )?,
    })
}

fn compile_creature(c: &CreatureToml, pack: &ContentPack) -> Result<CreatureDef, ContentError> {
    Ok(CreatureDef {
        key: c.key.clone(),
        name: c.name.clone(),
        build: compile_body(
            &KitToml {
                what: "creature",
                name: &c.key,
                mode: None,
                frame: &c.frame,
                body: None,
                aspects: &c.aspects,
                attributes: &c.attributes,
                primary: &c.primary,
                secondary: &c.secondary,
                guard: c.guard.as_deref(),
                actives: &c.actives,
            },
            pack,
        )?,
        health: c.health,
        stagger_threshold: c.stagger_threshold,
        sight: c.sight,
        leash: c.leash,
        boss: c.boss,
        scale: c.scale,
        respawn_s: c.respawn_s,
        still: c.still,
        kneels: c.kneels,
        npc: c.npc,
        role: c.role.clone(),
        wears: [
            c.wears.chest.clone(),
            c.wears.head.clone(),
            c.wears.legs.clone(),
        ],
        might: c.might,
        spares: c.spares,
        loot: c.loot.as_ref().map(|l| Loot {
            components: l.components,
            standard: l.standard.clone(),
            top: l.top.clone(),
            coin: l.coin,
            each: l.each.clone(),
        }),
    })
}

fn compile_trial(t: &TrialToml) -> Result<TrialDef, ContentError> {
    let round = |name: &String| {
        gm_core::trial::Round::from_name(name).ok_or_else(|| {
            ContentError::Invalid(format!(
                "trial {}: no round {name:?} (strike, turn, skill)",
                t.key
            ))
        })
    };
    Ok(TrialDef {
        key: t.key.clone(),
        name: t.name.clone(),
        map: t.map.clone(),
        encounter: t.encounter.clone(),
        time_limit_s: t.time_limit_s,
        max_party_deaths: t.max_party_deaths,
        max_humans: t.max_humans,
        lens: Lens {
            damage: t.role.damage,
            tank: t.role.tank,
            healing: t.role.healing,
            command: t.role.command,
        },
        own: t.own,
        acts: gm_core::trial::Acts {
            struck: t.acts.struck,
            guarded: t.acts.guarded,
            mended: t.acts.mended,
        },
        beside: gm_core::trial::Acts {
            struck: t.beside.struck,
            guarded: t.beside.guarded,
            mended: t.beside.mended,
        },
        wash: t.wash,
        rest_s: t.rest_s,
        hold_s: t.hold_s,
        squad_harm: t.squad_harm,
        creature: t.creature.clone(),
        rounds: t.rounds.iter().map(round).collect::<Result<_, _>>()?,
        blows: t.blows,
        knee_s: t.knee_s,
    })
}

/// A line a player reads (START.md 2: no screen needs a wiki, and every glyph is one the
/// client's font has): printable ASCII, not empty, at most `max` characters.
fn checked_line(what: &str, key: &str, text: &str, max: usize) -> Result<String, ContentError> {
    if text.len() > max || !text.chars().all(|c| c == ' ' || c.is_ascii_graphic()) {
        return Err(ContentError::Invalid(format!(
            "{what} {key}: a line is at most {max} characters of printable ASCII"
        )));
    }
    Ok(text.to_string())
}

fn compile_stage(s: &StageToml) -> Result<StageDef, ContentError> {
    let err = |msg: String| ContentError::Invalid(format!("stage {}: {msg}", s.key));
    if !looks::valid_key(&s.key) {
        return Err(err("the key is not a key".into()));
    }
    let part = match s.part.as_str() {
        "" | "journey" => String::new(),
        part if looks::valid_key(part) => part.to_string(),
        _ => return Err(err("the part is not a key".into())),
    };
    let mut opens = 0u8;
    for name in &s.opens {
        opens |= gm_core::build::opens::from_name(name)
            .ok_or_else(|| err(format!("opens {name:?} (second, spell, signature, arena)")))?;
    }
    Ok(StageDef {
        key: s.key.clone(),
        name: checked_line("stage", &s.key, &s.name, 32)?,
        place: checked_line("stage", &s.key, &s.place, 48)?,
        task: checked_line("stage", &s.key, &s.task, 96)?,
        lesson: checked_line("stage", &s.key, &s.lesson, 96)?,
        zone: s.zone.clone(),
        trial: s.trial.clone(),
        opens,
        reward: Reward {
            coin: s.reward.coin,
            kits: s.reward.kits,
            ammo: s.reward.ammo,
        },
        part,
    })
}

fn compile_after(a: &AfterToml) -> Result<AfterDef, ContentError> {
    if !looks::valid_key(&a.key) {
        return Err(ContentError::Invalid(format!(
            "after {}: the key is not a key",
            a.key
        )));
    }
    Ok(AfterDef {
        key: a.key.clone(),
        name: checked_line("after", &a.key, &a.name, 32)?,
        text: checked_line("after", &a.key, &a.text, 96)?,
        zone: a.zone.clone(),
        needs: a.needs.clone(),
    })
}

/// Compile abilities and builds into a validated pack (no creatures, no trials, no
/// bodies).
pub fn load_str(
    abilities: &str,
    builds: &str,
    rate: TickRate,
) -> Result<ContentPack, ContentError> {
    load_all(abilities, builds, "", "", "", "", rate)
}

/// Compile the six TOML documents into a validated pack.
pub fn load_all(
    abilities: &str,
    builds: &str,
    creatures: &str,
    trials: &str,
    bodies: &str,
    journey: &str,
    rate: TickRate,
) -> Result<ContentPack, ContentError> {
    fn parse<T: serde::de::DeserializeOwned>(text: &str, path: &str) -> Result<T, ContentError> {
        toml::from_str(text).map_err(|e| ContentError::Toml {
            path: path.into(),
            source: e,
        })
    }
    let af: AbilitiesFile = parse(abilities, "abilities.toml")?;
    let bf: BuildsFile = parse(builds, "builds.toml")?;
    let cf: CreaturesFile = parse(creatures, "creatures.toml")?;
    let tf: TrialsFile = parse(trials, "trials.toml")?;
    let yf: BodiesFile = parse(bodies, "bodies.toml")?;
    let jf: JourneyFile = parse(journey, "journey.toml")?;
    let mut pack = ContentPack::default();
    let keys: Vec<String> = af.ability.iter().map(|a| a.key.clone()).collect();
    for (i, a) in af.ability.iter().enumerate() {
        pack.abilities.push(compile_ability(a, i, &keys, rate)?);
    }
    // The bodies before the presets: a preset is a body (BODIES.md 7.5).
    for b in &yf.body {
        let def = compile_body_def(b, &pack)?;
        pack.bodies.push(def);
    }
    for b in &bf.build {
        let nb = compile_build(b, &pack)?;
        pack.builds.push(nb);
    }
    for c in &cf.creature {
        let def = compile_creature(c, &pack)?;
        pack.creatures.push(def);
    }
    pack.trials = tf
        .trial
        .iter()
        .map(compile_trial)
        .collect::<Result<_, _>>()?;
    for s in &jf.stage {
        pack.stages.push(compile_stage(s)?);
    }
    for a in &jf.after {
        pack.after.push(compile_after(a)?);
    }
    pack.start = StartDef {
        make: jf.start.make.clone(),
        purse: jf.start.purse,
        kits: jf.start.kits,
        fps_weapon: jf.start.fps.weapon.clone(),
        fps_ammo: jf.start.fps.ammo.clone(),
        fps_rounds: jf.start.fps.rounds,
    };
    pack.essence_fee = jf.essence.fee;
    pack.validate(rate)?;
    Ok(pack)
}

/// What a new character is given exists (START.md 4): every body's starter things and
/// the FPS firearm are templates of `items`, the shot and the kit are stacks within
/// their caps, and the make is of materials it defines.
fn check_start(pack: &ContentPack, items: &items::ItemContent) -> Result<(), ContentError> {
    let bad = |msg: String| Err(ContentError::Invalid(msg));
    let known = |t: &str| t.is_empty() || items.template(t).is_some_and(|t| t.kind != "stack");
    for b in &pack.bodies {
        let s = &b.start;
        for t in [&s.weapon, &s.off, &s.chest, &s.head, &s.legs] {
            if !known(t) {
                return bad(format!(
                    "body {}: starts with {t:?}, which is no template of items.toml",
                    b.key
                ));
            }
        }
    }
    let start = &pack.start;
    for m in &start.make {
        if !items.materials.iter().any(|known| &known.id == m) {
            return bad(format!(
                "journey.toml: the starter make names {m:?}, which items.toml does not define"
            ));
        }
    }
    if !known(&start.fps_weapon) {
        return bad(format!(
            "journey.toml: the FPS starter {:?} is no template of items.toml",
            start.fps_weapon
        ));
    }
    if !start.fps_ammo.is_empty() || start.fps_rounds > 0 {
        match items.stack(&start.fps_ammo) {
            Some((cap, _)) if start.fps_rounds as u32 <= cap => {}
            _ => {
                return bad(format!(
                    "journey.toml: {} of {:?} is no stack of items.toml within its cap",
                    start.fps_rounds, start.fps_ammo
                ));
            }
        }
    }
    let kits = pack
        .stages
        .iter()
        .map(|s| s.reward.kits)
        .chain([start.kits])
        .max()
        .unwrap_or(0);
    if kits > 0
        && !items
            .stack("kit")
            .is_some_and(|(cap, _)| kits as u32 <= cap)
    {
        return bad("journey.toml: more kits at once than the kit's stack holds".into());
    }
    Ok(())
}

/// Load `<dir>/abilities.toml`, `builds.toml` and, when they exist, `creatures.toml`,
/// `trials.toml`, `bodies.toml` and `journey.toml`. With an `items.toml` beside them, every material a
/// creature drops must be one it defines (ECONOMY.md 4).
pub fn load_dir(dir: &Path, rate: TickRate) -> Result<ContentPack, ContentError> {
    let read = |name: &str, optional: bool| {
        let path = dir.join(name);
        match std::fs::read_to_string(&path) {
            Ok(text) => Ok(text),
            Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(ContentError::Io {
                path: path.display().to_string(),
                source: e,
            }),
        }
    };
    let mut pack = load_all(
        &read("abilities.toml", false)?,
        &read("builds.toml", false)?,
        &read("creatures.toml", true)?,
        &read("trials.toml", true)?,
        &read("bodies.toml", true)?,
        &read("journey.toml", true)?,
        rate,
    )?;
    pack.fixtures = fixtures::load_fixtures(&read("fixtures.toml", true)?)?;
    pack.raids = fixtures::load_raids(&read("raid.toml", true)?)?;
    // The scenes (docs/SCENES.md 3): a table of their own, read beside the six.
    pack.scenes = scenes::load(&read("scenes.toml", true)?)?;
    // The questions (CONTENT.md 3.5): read, carried as acts of the trials, and held to the
    // pack, which has the persons, the stages and the rounds they name.
    pack.quests = quests::load(&read("quests.toml", true)?)?;
    pack.carry_quests();
    pack.validate_quests()?;
    if dir.join("items.toml").exists() {
        let items = items::load_items(dir)?;
        check_start(&pack, &items)?;
        // A firearm's ammo is a stack of items.toml (MODES.md 11.2).
        for a in &pack.abilities {
            if let Some(f) = &a.ability.firearm
                && !f.ammo.is_empty()
                && items.stack(&f.ammo).is_none()
            {
                return Err(ContentError::Invalid(format!(
                    "ability {}: ammo {:?} is not a stack of items.toml",
                    a.key, f.ammo
                )));
            }
        }
        for c in &pack.creatures {
            for m in c.loot.iter().flat_map(|l| l.standard.iter().chain(&l.top)) {
                if !items.materials.iter().any(|known| &known.id == m) {
                    return Err(ContentError::Invalid(format!(
                        "creature {}: drops {m:?}, which items.toml does not define",
                        c.key
                    )));
                }
            }
            // What everybody a kill pays is given beside its share is a stack (a kit).
            for t in c.loot.iter().flat_map(|l| &l.each) {
                if items.stack(t).is_none() {
                    return Err(ContentError::Invalid(format!(
                        "creature {}: gives each {t:?}, which is no stack of items.toml",
                        c.key
                    )));
                }
            }
        }
    }
    Ok(pack)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::sim::test_content;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

    #[test]
    fn shipped_content_loads_and_mirrors_the_fixture_pack() {
        let pack = load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let fixture = test_content::pack(TickRate::COMBAT);
        assert_eq!(pack.abilities.len(), fixture.abilities.len());
        for (a, b) in pack.abilities.iter().zip(&fixture.abilities) {
            assert_eq!(a.key, b.key);
            assert_eq!(a.slot, b.slot, "{}", a.key);
            assert_eq!(a.aspect, b.aspect, "{}", a.key);
            assert_eq!(a.squad, b.squad, "{}", a.key);
            assert_eq!(a.creature, b.creature, "{}", a.key);
            assert_eq!(a.gun_melee, b.gun_melee, "{}", a.key);
            assert_eq!(a.ability.steps, b.ability.steps, "{}", a.key);
            assert_eq!(a.ability.cost, b.ability.cost, "{}", a.key);
            assert_eq!(a.ability.cooldown, b.ability.cooldown, "{}", a.key);
            assert_eq!(a.ability.move_scale, b.ability.move_scale, "{}", a.key);
            assert_eq!(a.ability.interrupt, b.ability.interrupt, "{}", a.key);
            assert_eq!(a.ability.recovery, b.ability.recovery, "{}", a.key);
            assert_eq!(a.ability.heavy, b.ability.heavy, "{}", a.key);
            assert_eq!(a.ability.ammo, b.ability.ammo, "{}", a.key);
            assert_eq!(a.ability.chain, b.ability.chain, "{}", a.key);
            assert_eq!(a.ability.firearm, b.ability.firearm, "{}", a.key);
            assert_eq!(a.ability.range, b.ability.range, "{}", a.key);
        }
        assert_eq!(pack.builds, fixture.builds);
        assert_eq!(pack.creatures, fixture.creatures);
        assert_eq!(pack.trials, fixture.trials);
        assert_eq!(pack.bodies, fixture.bodies);
        assert_eq!(pack.quests, fixture.quests);
    }

    /// MODES.md 5.3: no ability is aimed at a target farther than its bolt flies, in any
    /// zone; the two that were (450 and 300 units of flight, aimed at 600) say their flight.
    #[test]
    fn no_ability_reaches_farther_than_its_bolt_flies() {
        for rate in [TickRate::COMBAT, TickRate::TOWN] {
            let pack = load_dir(Path::new(DIR), rate).expect("content loads");
            let mut bolts = 0;
            for def in &pack.abilities {
                for step in &def.ability.steps {
                    let Verb::Projectile(p) = &step.verb else {
                        continue;
                    };
                    bolts += 1;
                    // As the zone steps it, a tick at a time, on level ground.
                    let mut speed = p.speed;
                    let mut flown = 0.0;
                    for _ in 0..p.lifetime {
                        speed *= 1.0 - p.drag * rate.dt();
                        flown += speed * rate.dt();
                    }
                    assert!(
                        def.ability.range <= flown + 0.01,
                        "{} reaches {} units and its bolt flies {flown}",
                        def.key,
                        def.ability.range
                    );
                }
            }
            assert!(bolts >= 28, "{bolts} bolts looked at");
            let range = |key: &str| {
                pack.abilities[pack.find(key).unwrap() as usize]
                    .ability
                    .range
            };
            assert_eq!(range("illusion_slash"), 450.0);
            assert_eq!(range("throwing_knife"), 300.0);
            // One that flies thousands keeps the reach a fight is seen at.
            assert_eq!(range("crossbow"), DEFAULT_BOLT_RANGE);
            assert_eq!(range("musket"), 1500.0);
        }
    }

    /// MODES.md 5.3 (2026-12-27): a cone from the body reaches a target as far as it is
    /// long, whatever its row is called; what goes off all round the body aims at nobody;
    /// a range the row names stands.
    #[test]
    fn a_cone_from_the_body_reaches_as_far_as_it_is_long() {
        let pack = load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let mut cones = 0;
        for def in &pack.abilities {
            for step in &def.ability.steps {
                if let Verb::AreaEffect(ae) = &step.verb
                    && let Shape::Cone { length, .. } = ae.shape
                {
                    cones += 1;
                    assert_eq!(def.ability.range, length, "{}", def.key);
                }
            }
        }
        assert!(cones >= 4, "{cones} cones looked at");
        let range = |key: &str| {
            let at = pack.find(key).unwrap() as usize;
            pack.abilities[at].ability.range
        };
        assert_eq!((range("chill_wave"), range("flame_burst")), (200.0, 220.0));
        assert_eq!((range("bellow"), range("briar_burst")), (0.0, 0.0));
        // (A round before the body: to its far edge.)
        assert_eq!(range("slam"), 44.0 + 56.0);
        assert_eq!(range("earthshaker"), 44.0 + 200.0);

        // (A range the row names stands.)
        let text = std::fs::read_to_string(Path::new(DIR).join("abilities.toml")).unwrap();
        let key = "key = \"chill_wave\"\n";
        assert!(text.contains(key));
        let text = text.replace(key, &format!("{key}range = 120\n"));
        let file: AbilitiesFile = toml::from_str(&text).unwrap();
        let keys: Vec<String> = file.ability.iter().map(|a| a.key.clone()).collect();
        let at = keys
            .iter()
            .position(|k| k == "chill_wave")
            .expect("the row");
        let named = compile_ability(&file.ability[at], at, &keys, TickRate::COMBAT).unwrap();
        assert_eq!(named.ability.range, 120.0);
    }

    /// VOCABULARY.md 6: a row's `recovery_ms` holds the body in its script so long after
    /// the last verb is done (the breath is out, the pose is held), and past 2 s it is
    /// refused. The finished rows that name one are listed here.
    #[test]
    fn a_row_s_recovery_is_time_after_its_last_step() {
        use gm_core::build::{script_commit, script_duration, script_release};
        let pack = load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let breath = &pack.abilities[pack.find("chill_wave").unwrap() as usize].ability;
        assert_eq!(breath.recovery, 32);
        assert_eq!(
            script_release(breath),
            26,
            "the 400 ms wind-up, and the breath"
        );
        assert_eq!(script_duration(breath), 26 + 32);
        assert_eq!(
            script_commit(breath),
            26,
            "what follows is cut as a recovery is"
        );
        let held: Vec<&str> = pack
            .abilities
            .iter()
            .filter(|d| d.ability.recovery > 0)
            .map(|d| d.key.as_str())
            .collect();
        let seconds = [
            "stomp",
            "frost_nova",
            "thunderclap",
            "poison_cloud",
            "war_standard",
            "bellow",
            "slam",
            "flame_burst",
            "briar_burst",
            "gust",
            "chill_wave",
            "static",
            "primal_rage",
            "tail_wind",
            "arrow_rain",
        ];
        // (The hammers' signature is held longer than the rest: 600 ms.)
        let (longer, rest): (Vec<&str>, Vec<&str>) =
            held.into_iter().partition(|key| *key == "earthshaker");
        assert_eq!((longer, rest), (vec!["earthshaker"], seconds.to_vec()));

        let text = std::fs::read_to_string(Path::new(DIR).join("abilities.toml")).unwrap();
        let row = "\nrecovery_ms = 500\n";
        // (All but Primal Rage, which comes down in 300; the staff's two spells round the body,
        // Frost Nova 400 and Thunderclap 350; Venom Cloud, War Standard and Tail Wind, which
        // hold what they do for 400, 400 and 350; and Bellow, in 350.)
        assert_eq!(text.matches(row).count(), seconds.len() - 7);
        let compiled = |ms: u32| {
            let text = text.replace(row, &format!("\nrecovery_ms = {ms}\n"));
            let file: AbilitiesFile = toml::from_str(&text).unwrap();
            let keys: Vec<String> = file.ability.iter().map(|a| a.key.clone()).collect();
            let at = keys.iter().position(|k| k == "chill_wave").unwrap();
            compile_ability(&file.ability[at], at, &keys, TickRate::COMBAT)
        };
        let longest = compiled(2000).unwrap().ability;
        assert_eq!(longest.recovery, 128);
        assert!(longest.validate(TickRate::COMBAT).is_ok());
        let refused = compiled(2100).unwrap().ability.validate(TickRate::COMBAT);
        let refused = refused.unwrap_err().to_string();
        assert!(refused.contains("recovery past 2 s"), "{refused}");
    }

    #[test]
    fn a_range_past_the_bolt_s_flight_is_refused_by_name() {
        let ability = |range: u32| {
            format!(
                r#"
[[ability]]
key = "long_throw"
name = "Long Throw"
slot = "primary"
range = {range}
[[ability.step]]
at_ms = 0
projectile = {{ speed = 1000, radius = 2, lifetime_ms = 500, damage = {{ amount = 1, type = "pierce" }}, spawn = "self_eyes" }}
"#
            )
        };
        let e = load_str(&ability(501), "", TickRate::COMBAT).unwrap_err();
        assert_eq!(
            e.to_string(),
            "long_throw: its range is 501 units and its bolt flies only 500"
        );
        // (What is wrong with the shorter one is only that no build is given.)
        let e = load_str(&ability(500), "", TickRate::COMBAT).err();
        assert!(e.is_none_or(|e| !e.to_string().contains("long_throw")));
    }

    /// START.md 5: the journey ships, in its order; every stage's trial is a trial of the
    /// stage's own map; the cells are opened where the director decided (2026-12-23).
    #[test]
    fn the_journey_s_stages_name_trials_of_their_own_maps() {
        use gm_core::build::opens;
        let pack = load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let keys: Vec<&str> = pack.stages.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "arrival",
                "yard",
                "gate",
                "hall",
                "antechamber",
                "warden",
                "rite"
            ]
        );
        for s in &pack.stages {
            let trial = pack.trials.iter().find(|t| t.key == s.trial).unwrap();
            assert_eq!(trial.map, s.zone, "{}", s.key);
            assert!(!s.name.is_empty() && !s.task.is_empty(), "{}", s.key);
        }
        let stage = |key: &str| pack.stages.iter().find(|s| s.key == key).unwrap();
        assert_eq!(stage("yard").opens, opens::SECOND);
        // The coin at the owner's scale of 2026-12-24 (ECONOMY.md 12.1): the Yard 1 and the
        // Hall 2 (30 and 20 before), no purse (20), the Warden's drop 2 (30).
        assert_eq!(stage("yard").reward.coin, 1);
        assert_eq!(stage("gate").opens, opens::SPELL);
        let hall = stage("hall");
        assert_eq!(
            (
                hall.opens,
                hall.reward.coin,
                hall.reward.kits,
                hall.reward.ammo
            ),
            (0, 2, 3, true)
        );
        assert_eq!(stage("rite").opens, opens::SIGNATURE | opens::ARENA);
        // The acts are passed by no encounter's clearing.
        for act in ["arrival", "rite"] {
            assert!(
                pack.trials
                    .iter()
                    .any(|t| t.key == act && t.encounter.is_empty())
            );
        }
        // Where a character stands: the first stage it has not passed.
        let passed = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        assert_eq!(pack.current_stage(&[]).unwrap().1.key, "arrival");
        assert_eq!(
            pack.current_stage(&passed(&["arrival", "yard", "hall"]))
                .unwrap()
                .1
                .key,
            "gate"
        );
        let all = passed(&keys);
        assert!(pack.current_stage(&all).is_none());
        assert_eq!(pack.stage_of("warden").unwrap().0, 5);
        // What the world offers after: the arena waits for the rite.
        assert!(
            pack.after
                .iter()
                .any(|a| a.key == "arena" && a.needs == "rite")
        );
        // A stage whose trial is of another map, and a cell opened twice, are refused.
        let read = |name: &str| std::fs::read_to_string(Path::new(DIR).join(name)).unwrap();
        let load = |journey: &str| {
            load_all(
                &read("abilities.toml"),
                &read("builds.toml"),
                &read("creatures.toml"),
                &read("trials.toml"),
                &read("bodies.toml"),
                journey,
                TickRate::COMBAT,
            )
        };
        let journey = read("journey.toml");
        assert!(load(&journey).is_ok());
        let astray = journey.replacen("zone = \"dungeon\"", "zone = \"town\"", 1);
        assert!(load(&astray).unwrap_err().to_string().contains("map"));
        let twice = journey.replacen("opens = [\"spell\"]", "opens = [\"second\"]", 1);
        assert!(
            load(&twice)
                .unwrap_err()
                .to_string()
                .contains("earlier stage")
        );
    }

    /// START.md 5, "Stages in parts" (W6 4.1): a second part after the Rite counts on its
    /// own, waits for no stage of the journey's, and is where a character stands once the
    /// journey's are passed.
    #[test]
    fn a_second_part_counts_and_waits_on_its_own() {
        let read = |name: &str| std::fs::read_to_string(Path::new(DIR).join(name)).unwrap();
        let mut trials = read("trials.toml");
        let mut journey = read("journey.toml");
        for key in ["orchard", "spring"] {
            trials += &format!(
                "\n[[trial]]\nkey = \"{key}\"\nname = \"{key}\"\nmap = \"town\"\nencounter = \"{key}\"\nown = 10\n"
            );
            journey += &format!(
                "\n[[stage]]\nkey = \"{key}\"\npart = \"valley\"\nname = \"{key}\"\nzone = \"town\"\ntask = \"Win.\"\ntrial = \"{key}\"\n"
            );
        }
        let load = |journey: &str| {
            load_all(
                &read("abilities.toml"),
                &read("builds.toml"),
                &read("creatures.toml"),
                &trials,
                &read("bodies.toml"),
                journey,
                TickRate::COMBAT,
            )
        };
        let pack = load(&journey).expect("content with a second part loads");
        let at = |key: &str| pack.stages.iter().position(|s| s.key == key).unwrap();
        assert_eq!(pack.stages[at("rite")].part, "", "the journey's own");
        assert_eq!(pack.stages[at("spring")].part, "valley");
        assert_eq!(pack.in_part(at("yard")), (2, 7));
        assert_eq!(pack.in_part(at("rite")), (7, 7));
        assert_eq!(pack.in_part(at("orchard")), (1, 2));
        assert_eq!(pack.in_part(at("spring")), (2, 2));
        // Free of order (W6 4): nothing of the journey's holds a valley's stage back, and
        // the valley's first holds back nothing.
        assert!(pack.shut_by(at("spring"), &[]).is_none());
        assert_eq!(pack.shut_by(at("hall"), &[]).unwrap().key, "yard");
        let walked: Vec<String> = pack.stages[..=at("rite")]
            .iter()
            .map(|s| s.trial.clone())
            .collect();
        assert_eq!(pack.current_stage(&walked).unwrap().1.key, "orchard");
        let bad = journey.replacen("part = \"valley\"", "part = \"The Valley\"", 1);
        assert!(load(&bad).unwrap_err().to_string().contains("part"));
    }

    /// START.md 3 and 4: every body starts with a spread of thirty points on its floors,
    /// with things that items.toml has, and an FPS character with a firearm and its shot.
    #[test]
    fn every_body_has_a_start_the_items_can_make() {
        let pack = load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let items = items::load_items(Path::new(DIR)).unwrap();
        // The eight, and after them the men of four (BODIES.md 6.10): a body a face of
        // the creation screen's row.
        assert_eq!(pack.bodies.len(), 12);
        assert_eq!(pack.bodies.iter().filter(|b| b.man_of.is_none()).count(), 8);
        let men: Vec<_> = pack.bodies[8..]
            .iter()
            .map(|b| {
                let hers = b.man_of.expect("a man");
                (pack.bodies[hers as usize].key.as_str(), b.key.as_str())
            })
            .collect();
        assert_eq!(
            men,
            [
                ("huntress", "hunter"),
                ("sorceress", "sorcerer"),
                ("elder", "elderman"),
                ("thief", "thiefman")
            ]
        );
        for b in &pack.bodies {
            assert_eq!(
                b.suggested.spent(b.floors),
                Attributes::FREE_POINTS,
                "{}",
                b.key
            );
            assert!(b.suggested.at_floors(b.floors), "{}", b.key);
            let weapon = items.template(&b.start.weapon).expect("a starter weapon");
            assert_eq!(weapon.kind, "weapon", "{}", b.key);
            // No armour: a body's clothes are its model's, and its numbers stay a bare body's.
            let s = &b.start;
            assert!(
                s.chest.is_empty() && s.head.is_empty() && s.legs.is_empty(),
                "{}",
                b.key
            );
            // The suggested build is one the hub takes.
            let aspects = b.element.map_or(Aspects::NONE, Aspects::one);
            let i = pack.body(&b.key).unwrap();
            let build = Build::of_body(&pack, i, b.mode, b.suggested, aspects, Vec::new()).unwrap();
            build
                .validate(&pack)
                .unwrap_or_else(|e| panic!("{}: {e}", b.key));
        }
        let start = &pack.start;
        // Nothing is given in coin for making a character (ECONOMY.md 12.1).
        assert_eq!((start.purse, start.kits), (0, 3));
        assert_eq!(start.make, ["core/tin", "frame/oak"]);
        assert_eq!(start.fps_weapon, "musket");
        assert_eq!(items.stack(&start.fps_ammo).map(|(cap, _)| cap), Some(30));
        assert_eq!(start.fps_rounds, 30);
        // A starter thing items.toml does not have is refused.
        let mut astray = pack.clone();
        astray.bodies[0].start.weapon = "halberd".into();
        assert!(check_start(&astray, &items).is_err());
        check_start(&pack, &items).unwrap();
    }

    #[test]
    fn creatures_follow_the_kit_rules_and_players_cannot_slot_their_abilities() {
        let pack = load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let (_, warden) = pack.creature("warden").expect("the Warden ships");
        assert!(warden.boss && warden.loot.as_ref().is_some_and(|l| l.components == 3));
        let sheet = gm_core::build::Sheet::creature(warden, &pack, 3);
        assert_eq!(sheet.derived.health, warden.health as i32);
        assert_eq!(sheet.derived.stagger_threshold, 400.0);
        // A player build with the Warden's maul is refused, whatever it costs.
        let mut stolen = pack.build("ironclad").unwrap().clone();
        stolen.primary = pack.find("maul").unwrap();
        assert!(matches!(
            stolen.validate(&pack),
            Err(gm_core::build::BuildError::CreatureOnly(_))
        ));
        // The leadership ability is what takes a squad from three to five.
        assert_eq!(pack.build("blade").unwrap().squad_capacity(&pack), 3);
        let mut leader = pack.build("blade").unwrap().clone();
        leader.actives[0] = pack.find("war_standard").unwrap();
        assert_eq!(leader.squad_capacity(&pack), 5);
        // A creature that drops what no item file defines is refused.
        let bad = std::fs::read_to_string(Path::new(DIR).join("creatures.toml"))
            .unwrap()
            .replace("core/iron", "core/unobtainium");
        let dir = std::env::temp_dir().join(format!("gm-content-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in [
            "abilities.toml",
            "bodies.toml",
            "builds.toml",
            "trials.toml",
            "items.toml",
        ] {
            std::fs::copy(Path::new(DIR).join(f), dir.join(f)).unwrap();
        }
        std::fs::write(dir.join("creatures.toml"), bad).unwrap();
        let err = load_dir(&dir, TickRate::COMBAT).unwrap_err().to_string();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(err.contains("unobtainium"), "{err}");
    }

    #[test]
    fn errors_name_the_ability() {
        let bad = r#"
[[ability]]
key = "x"
name = "X"
slot = "primary"
[[ability.step]]
melee_arc = { reach = 9999, arc = 90, windup_ms = 1, active_ms = 1, recovery_ms = 1, damage = { amount = 1, type = "slash" } }
"#;
        let e = load_str(bad, "", TickRate::COMBAT).unwrap_err();
        assert!(e.to_string().contains("x"), "{e}");
        // Whom an area's damage is for is one of two words (VOCABULARY.md 5.3).
        let area = |hurts: &str| {
            let row = format!(
                r#"
[[ability]]
key = "z"
name = "Z"
slot = "active"
[[ability.step]]
[ability.step.area_effect]
shape = {{ sphere = {{ radius = 50 }} }}
origin = "self_feet"
damage = {{ amount = 1, type = "blunt" }}
{hurts}
"#
            );
            load_str(&row, "", TickRate::COMBAT).map_err(|e| e.to_string())
        };
        assert_eq!(area("").err(), None);
        assert_eq!(area("hurts = \"foes\"").err(), None);
        let e = area("hurts = \"allies\"").unwrap_err();
        assert!(e.contains("allies") && e.contains("hurts"), "{e}");
        let unknown = r#"
[[ability]]
key = "y"
name = "Y"
slot = "primary"
[[ability.step]]
melee_arc = { reach = 10, arc = 90, windup_ms = 1, active_ms = 1, recovery_ms = 1, damage = { amount = 1, type = "plasma" } }
"#;
        assert!(load_str(unknown, "", TickRate::COMBAT).is_err());
        let typo = r#"
[[ability]]
key = "z"
name = "Z"
slot = "primary"
cooldwon_ms = 5
"#;
        assert!(matches!(
            load_str(typo, "", TickRate::COMBAT),
            Err(ContentError::Toml { .. })
        ));
    }
}
