//! What is heard, inferred from the stream of states the zone sends (SOUND.md 3): every
//! sample of every entity is read once, in tick order, so that a transition is heard
//! exactly once whatever the frame rate, the render time's jitter or a frame drawn twice.
//! The own body's swings, casts and shots come from its own predicted actions (they would
//! be a round trip late from the zone), each at the predicted tick it is drawn at: a swing
//! at its strike (FEEL.md 3.2, 3.3); its staggers and death from the zone. A blow the
//! zone tells of (a hit, a hurt, the own parry) is heard when it is shown (FEEL.md 3.5:
//! `Scene::struck`). What an ability's beat plays is its sound set's line (SOUND.md 2.1:
//! `Book`): the set of the ability the body is acting, by `acting` on the wire or by the
//! own body's predicted action; a body's own sounds (its steps, landings, staggers, death,
//! hurt) and the screens' are the patches named here.

use std::collections::HashMap;

use glam::Vec3;
use gm_core::sim::Action;
use gm_core::sim::anim;
use gm_model::sound::Beat;

use super::sets::{AREA, Book, GUARD, MELEE, MOVE, Maker, Of, PROJECTILE};
use super::synth::Cue;

/// A step every so many units of ground travelled.
pub const STRIDE: f32 = 64.0;
/// And no oftener than this, per body.
pub const STEP_GAP_SECS: f32 = 0.15;
/// A body that moved further than this between two samples was put somewhere (a respawn,
/// a zone change, a correction): not a step's worth of travel.
const TELEPORT: f32 = 200.0;
/// A landing is heard after a fall of this much, or this long in the air.
const FALL_UNITS: f32 = 48.0;
const AIR_SECS: f32 = 0.15;
/// A body the zone put down stands once it was on the ground this long: two ticks of the
/// town's. (The frames before its first predicted tick have the zone's word of it, which may
/// say the ground though it is about to drop.)
const PUT_SECS: f32 = 0.1;
/// A parry that ended within this time landed (the zone closes a window that met a blow
/// at once); one that ran its course was an attempt, and is silent.
const PARRY_LANDED_SECS: f32 = 0.25;
/// A body hit is heard no oftener than this (a bleed pulses four times a second).
const HURT_GAP_SECS: f32 = 0.3;
/// A projectile whose first sample has its owner's body behind it on its own line of
/// flight, this close to the line and no further back than this, was launched here
/// (PROTOCOL.md 7.4: a projectile is stepped its shooter's lag forward at its spawn, so
/// its first sample is hundreds of units ahead of the muzzle); one that merely came into
/// sight is not.
const LAUNCH_OFF_LINE: f32 = 96.0;
const LAUNCH_BEHIND: f32 = 1500.0;
/// A projectile that vanished within this of a body hit it.
const BODY_REACH: f32 = 48.0;
/// At most this many cues begin in one frame: the nearest.
pub const CUES_PER_FRAME: usize = 8;
/// A body's own sounds vary their pitch by this much either way (SOUND.md 3.1).
const SPREAD: f32 = 0.08;
/// No beat: a body's own sound or a screen's (`Heard::beat`).
pub const NO_BEAT: u8 = u8::MAX;
/// A death's and the own body's hurt's gain (review T5's ceiling, SOUND.md 7: the loudest
/// voices of a fight of sixteen, a 600 ms falling saw and the own body's at the listener,
/// stacked past the soft clip's knee; the master's `FULL` says what holds the ceiling).
const LOUDEST_GAIN: f32 = 0.7;
/// A stagger heard in the frame of a hit of a row's own set on the same body is at this gain
/// (the architect's answer 7 to the Soldier's kit: a heavy bite, its thump and the stagger
/// stacked past the mixer's soft clip in its designer's mock, 0.81 to 0.90).
const STAGGER_BESIDE_A_HIT: f32 = 0.6;
/// A word of a hit is a body an area caught when the zone told it on the area's own tick: it
/// tells an area's blows on the tick the area is made (a Fireball's on the tick its bolt lands,
/// `gm_core::sim::zone`'s `spawn_area` and `pulse_areas`), and a word is waited for no longer
/// than this many seconds' worth of the zone's ticks after the area's first sample (a far
/// band's interval: a far body's sample can come that late), stamped as early before it (review
/// RA3, M2 and S1; the architect, 2026-12-25: the 0.4 s of AP6a stood on a Burn's pulse read as
/// an area's blow, and is withdrawn). A lasting harm's pulse is never a catch: it comes on the
/// zone's whole seconds, and is a catch only by chance of its time (13 phases of 64 with the
/// window alone), so a catch is also a body within the area's reach (`CAUGHT_REACH`), once.
const CAUGHT_SECS: f32 = 0.1;
/// Past an area's largest extent, a body's centre may be this far and be in it (a body's
/// radius, and its sample's place a band old).
const CAUGHT_REACH: f32 = 64.0;
/// A word whose place is this near where a bolt burst is that bolt's own hit (the zone's `at`
/// of a bolt's hit is its point on the body; of an area's blow, the body's middle).
const BOLT_POINT: f32 = 8.0;
/// The own area's copy is the ability of an own drawn bolt that ended this near where it is
/// made (the zone's bolt and the drawn one end apart by a band's travel at most).
const OWN_END_REACH: f32 = 160.0;
/// Another body's bolt that bursts is the one an area of its maker's is made by when its
/// last place is within the area's extent and this much more (a tick of its flight, and its
/// last sample a band old).
const BURST_REACH: f32 = 64.0;
/// The own body's words wait for a bursting shot's area this long after it was let go at
/// most (a Fireball flies up to 3 s).
const OWN_BURST_SECS: f32 = 4.0;
/// An own area cast is waited for as the zone's copy this long at most (it comes a round
/// trip and a render delay after the cast): one the zone never made is forgotten then, and
/// silences no later copy the prediction did not cast (review RA3, N5).
const OWN_AREA_SECS: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Body,
    Projectile,
    Area,
}

/// One sample of one entity, as the zone sent it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub id: u32,
    pub kind: Kind,
    pub tick: u32,
    pub pos: Vec3,
    pub anim: u8,
    pub on_ground: bool,
    /// A projectile's or an area's maker.
    pub owner: u32,
    pub harmful: bool,
    /// A projectile's direction of flight (unit; zero for anything else).
    pub dir: Vec3,
    /// A projectile's shot: its owner's client tick that fired it (PROTOCOL.md 5
    /// `input_tick`), by which the own body's prediction of it is known; 0 otherwise.
    pub shot: u32,
    /// A body's acted ability (`acting`: the pack's id with a script's stance, else 0).
    pub acting: u16,
    /// A projectile's or an area's ability, as an index into its owner's kit (`def`): known
    /// to this client only for its own body's things.
    pub def: u32,
    /// A body's statuses, a bit each (`EntityState::status`, `Status::index`).
    pub status: u32,
    /// An area's largest extent, in units (0 for anything else).
    pub radius: f32,
    /// A bolt's or an area's maker's acted ability on the thing's first tick, as the client's
    /// track of the maker holds it (its last non-zero `acting` by then; 0: not known): what
    /// made it, whatever order a frame reads the tracks in (review T5, M3).
    pub acted: u16,
}

/// The own body this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnNow {
    pub id: u32,
    pub pos: Vec3,
    pub on_ground: bool,
    /// Ground travelled by its own ticks since the last frame (never by a replay).
    pub travel: f32,
    /// The zone's word on its health. Nothing reads it since 2026-12-24 (a blow on the own
    /// body is heard from the zone's word of the blow: `Scene::struck`, FEEL.md 3.5); it
    /// goes when the offline sound (`App::offline_sound`) no longer fills it.
    #[allow(dead_code)]
    pub health: i32,
    pub alive: bool,
}

/// What the zone's word says of a blow, for how it is heard (`Scene::struck`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// The health it took, and what a guard took of it (the word's `absorbed`).
    pub amount: u32,
    pub absorbed: u32,
    /// It was the struck body's death blow: heard as the death.
    pub killed: bool,
    /// The wire carries the struck body's health (the own party, creatures, the target).
    pub known: bool,
    /// It is a lasting harm's pulse as this client can tell one (FEEL.md 3.6's `a_pulse`: on
    /// the zone's pulse tick or the one before it, about a body that carries Bleed or Burn).
    pub pulse: bool,
}

#[cfg(test)]
impl Blow {
    /// A blow that took health from a body whose health the wire carries, its striker drawn
    /// acting: every word heard before the sets was one.
    pub const HIT: Blow = Blow {
        amount: 1,
        absorbed: 0,
        killed: false,
        known: true,
        pulse: false,
    };
}

/// A blow the zone told of, as it is heard when it is shown (FEEL.md 3.5), each with its
/// word's stamp (the zone's clock, as the samples are timed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Struck {
    /// On another body, where it landed, by whom: its `hit` (or its guard's `blocked`).
    Body {
        id: u32,
        by: u32,
        at: Vec3,
        tick: u32,
        blow: Blow,
    },
    /// On the own body, by whom: a `hurt` (or its guard's `blocked`).
    Own { tick: u32, by: u32, blow: Blow },
    /// The own parry turned a blow: a `parry`.
    Parried,
}

/// What the own body's prediction did with a script this frame, each with the predicted
/// tick (`App::predict` sees every tick's script): one began (a cast's first tick, SOUND.md
/// 3), or one stopped before its end (the zone's stagger, a refusal, a death: a cast not
/// yet let go is cut).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnCast {
    Began(u8),
    Stopped(u8),
    /// A press of this slot the prediction refused while the body was Silenced.
    Refused(u8),
}

/// One sound to start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub cue: Cue,
    /// The recorded sound it plays in the patch's place, by its number in the bank (SOUND.md
    /// 2.3): `cue` is then what it stands for, in the counts of nothing.
    pub recorded: Option<u16>,
    /// Where; `None` is the listener itself (unpanned, full gain).
    pub at: Option<Vec3>,
    /// Whose: the pitch varies by it.
    pub key: u32,
    /// The playback step, and plus or minus how much of it may vary by `key` and how many
    /// cues have started (SOUND.md 3.1); the gain over the distance's.
    pub pitch: f32,
    pub vary: f32,
    pub gain: f32,
    /// A set's line it plays (`Line::group`; 0: none), at most `most` of it in a frame (0:
    /// no bound of its own); a layer goes with the line before it.
    pub group: u16,
    pub most: u8,
    pub layer: bool,
    /// The voice's name, when a later beat may stop it (its line's `stop`, SOUND.md 2.1):
    /// what `Sound` starts it by; 0: it runs out.
    pub voice: u32,
    /// The beat it is a line of (`Beat as u8`; `NO_BEAT` for a body's own sound or a
    /// screen's): what the report counts beside the patches (review RA1, M3).
    pub beat: u8,
    /// Seconds after the frame that made it that it starts (its line's `after_ms`).
    pub after: f32,
    /// The units at which it is at half its gain, and the farthest it is heard (SOUND.md 3.1).
    pub reach: (f32, f32),
    /// Its spread is by `key` alone (its line's `vary_by = "body"`), not by the count too.
    pub by_body: bool,
    /// A line of a row's own set (not a verb's or a status's, nor a body's own sound).
    pub named: bool,
    /// Which rule made it, for the trace (`--sound-trace`, CLIENT.md 9.1).
    #[cfg(not(target_arch = "wasm32"))]
    pub rule: Rule,
}

/// Which rule of SOUND.md 3 made a cue, as the trace names it (`--sound-trace`, CLIENT.md
/// 9.1), and so whose its key is. Nothing of it changes when or what a cue plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Another body's stance turned: to a swing (or its wind-up to its recovery), a
    /// stagger, a cast, a dash, a death.
    Stance,
    /// Another body's parry ended at once: it met a blow.
    ParryMet,
    /// Another body landed; another body's step.
    Landing,
    Step,
    /// A bolt's first sample with its maker behind it on its line, or an own shot the
    /// prediction did not make.
    BoltMade,
    /// A bolt gone where the world or a body was.
    BoltGone,
    /// A harmful area's first sample, its maker in sight.
    AreaMade,
    /// The own body let a shot go, or cast an area, as it predicted.
    OwnShot,
    OwnArea,
    /// The own blow at its strike: the predicted tick reached its first active tick.
    OwnStrike,
    /// The own cast's first tick, and a cast of its cut before it was let go.
    OwnCast,
    OwnCut,
    /// Another body's cast cut: its stance left the cast before it could have let it go.
    CastCut,
    /// A status landed or ended on a body (its bit), on the own body (its prediction's).
    Status,
    OwnStatus,
    /// A guard's window opened, or closed on nothing: another body's, the own body's.
    Guard,
    OwnGuard,
    /// The own press refused by a status (a cast while Silenced).
    OwnRefused,
    /// The own bolt's drawn flight ended on the world or a body.
    OwnBoltEnd,
    /// The own blow's wind-up from its first tick (its `windup`), and one cut before its
    /// strike (its `cut`, which stops the wind-up).
    OwnWindup,
    OwnBlowCut,
    /// A blow that struck nothing as its window closed: another body's, the own body's.
    Miss,
    OwnMiss,
    /// A firearm's reload begins: another body's, the own body's.
    Reload,
    OwnReload,
    /// The zone's word on the own body: a stagger, a death.
    OwnStagger,
    OwnDeath,
    /// The own body landed; its step.
    OwnLanding,
    OwnStep,
    /// The zone's word of a blow, shown: a hit on a body, a hit on the own body, the own
    /// parry that met a blow.
    WordHit,
    WordHurt,
    WordParried,
    /// The zone's word of a blow a guard took (`absorbed`): on another body, on the own one.
    WordBlocked,
    WordOwnBlocked,
    /// A screen's click, a line of chat, an invitation (`Sound::play`).
    Screen,
}

impl Rule {
    pub fn name(self) -> &'static str {
        match self {
            Rule::Stance => "stance",
            Rule::ParryMet => "parry-met",
            Rule::Landing => "landing",
            Rule::Step => "step",
            Rule::BoltMade => "bolt-made",
            Rule::BoltGone => "bolt-gone",
            Rule::AreaMade => "area-made",
            Rule::OwnShot => "own-shot",
            Rule::OwnArea => "own-area",
            Rule::OwnStrike => "own-strike",
            Rule::OwnCast => "own-cast",
            Rule::OwnCut => "own-cut",
            Rule::CastCut => "cast-cut",
            Rule::Status => "status",
            Rule::OwnStatus => "own-status",
            Rule::Guard => "guard",
            Rule::OwnGuard => "own-guard",
            Rule::OwnRefused => "own-refused",
            Rule::OwnBoltEnd => "own-bolt-end",
            Rule::OwnWindup => "own-windup",
            Rule::OwnBlowCut => "own-blow-cut",
            Rule::Miss => "miss",
            Rule::OwnMiss => "own-miss",
            Rule::Reload => "reload",
            Rule::OwnReload => "own-reload",
            Rule::OwnStagger => "own-stagger",
            Rule::OwnDeath => "own-death",
            Rule::OwnLanding => "own-landing",
            Rule::OwnStep => "own-step",
            Rule::WordHit => "word-hit",
            Rule::WordHurt => "word-hurt",
            Rule::WordParried => "word-parried",
            Rule::WordBlocked => "word-blocked",
            Rule::WordOwnBlocked => "word-own-blocked",
            Rule::Screen => "screen",
        }
    }

    /// Whose a cue's key is: the own body's, another body's, a bolt's, an area's, nobody's.
    pub fn whose(self) -> &'static str {
        match self {
            Rule::Stance
            | Rule::ParryMet
            | Rule::Landing
            | Rule::Step
            | Rule::WordHit
            | Rule::CastCut
            | Rule::Status
            | Rule::Guard
            | Rule::Miss
            | Rule::Reload
            | Rule::WordBlocked => "body",
            Rule::BoltMade | Rule::BoltGone => "bolt",
            Rule::AreaMade => "area",
            Rule::Screen => "screen",
            _ => "own",
        }
    }
}

/// What a body's sample says, for telling a record the client carried forward from one it
/// read (review T5, F1): its place, stance, acting, statuses and footing.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Was {
    pos: Vec3,
    anim: u8,
    acting: u16,
    status: u32,
    on_ground: bool,
}

impl Was {
    fn of(s: &Sample) -> Was {
        Was {
            pos: s.pos,
            anim: s.anim,
            acting: s.acting,
            status: s.status,
            on_ground: s.on_ground,
        }
    }
}

/// A body's records remembered before its newest: what a carried record is told by.
const PRIOR: usize = 4;

/// A body's sample that says what one of its earlier records said, word for word, from a
/// place more than this far across the ground from where its newest sample put it, is a
/// record carried forward that the client took for new, not the body (review T5, F1). (A
/// body standing still while a status lands and ends, or landing from a jump in place, says
/// an earlier record again from where it was: that is read. A body that walked away is not
/// back on an earlier record's very place, to a quarter of a unit, with its very facing.)
const CARRIED_APART: f32 = 32.0;

#[derive(Clone, Copy, Debug)]
struct Seen {
    /// The tick of the last sample read: an older or the same one is not read again.
    tick: u32,
    anim: u8,
    pos: Vec3,
    /// Of the sample before, for a projectile's way.
    prev_pos: Option<Vec3>,
    travel: f32,
    last_step: f64,
    steps: u32,
    /// Since when in the air, and the highest it was there.
    air_since: Option<f64>,
    peak_z: f32,
    parry_since: Option<f64>,
    /// The tick its last parry opened (its stance turned to `PARRY`): a hit of its within its
    /// parry's riposte is the riposte's.
    parry_began: Option<u32>,
    /// A body's cast: the tick of its first `CAST` sample, and its ability.
    cast_since: Option<(u32, Of)>,
    /// Its statuses, a bit each; whether its parry was heard to close on nothing.
    status: u32,
    whiffed: bool,
    kind: Kind,
    /// A projectile that is the zone's copy of a shot the own prediction made: heard as it
    /// was let go and where its drawn flight ended (FEEL.md 3.4), so silent itself.
    predicted: bool,
    /// A body's ability last acted (its last non-zero `acting`): what its bolts, its areas
    /// and its blows' words are heard by. A projectile's or an area's ability.
    acting: u16,
    /// A body's last two acted abilities with the tick each began on, the older first: what
    /// it acted on a tick of its past (an area of its made on a tick its next cast has passed
    /// by the time the area's sample is read: review RA3, M3).
    acted_at: [(u32, u16); 2],
    of: Of,
    /// A projectile's or an area's maker: whose its beats are.
    owner: u32,
    /// A body's newest record read, and the ones before it, newest first (`Was`).
    last: Was,
    prior: [Option<Was>; PRIOR],
    /// The tick of its newest sample not read as carried (each counted once).
    carried_tick: u32,
    /// A bolt whose area was heard as its burst before its own end was read (review T5,
    /// M3): its end leaves no burst behind for another area of its maker's.
    burst: bool,
}

impl Seen {
    fn new(s: &Sample, at: f64, predicted: bool, of: Of) -> Seen {
        Seen {
            tick: s.tick,
            anim: s.anim,
            pos: s.pos,
            prev_pos: None,
            travel: 0.0,
            last_step: at - secs(STEP_GAP_SECS),
            steps: 0,
            air_since: (!s.on_ground).then_some(at),
            peak_z: s.pos.z,
            parry_since: (s.anim == anim::PARRY).then_some(at),
            parry_began: (s.anim == anim::PARRY).then_some(s.tick),
            cast_since: None,
            status: s.status,
            whiffed: false,
            kind: s.kind,
            predicted,
            acting: s.acting,
            acted_at: [(0, 0), (s.tick, s.acting)],
            of,
            owner: s.owner,
            last: Was::of(s),
            prior: [None; PRIOR],
            carried_tick: 0,
            burst: false,
        }
    }

    /// Whether a body's sample says what an earlier record of its said, from another place
    /// than its newest (`CARRIED_APART`): a record the client carried forward and took for a
    /// new sample (review T5, F1: a far body's record from before it died and came back,
    /// listed by the place it died at, between its new ones; its death and its cut cast were
    /// heard again at each). Such a sample is not read: a death is keyed by the record it
    /// died in, heard once whatever the samples say after, and so is every beat.
    fn carried_back(&self, w: &Was) -> bool {
        w.pos.truncate().distance(self.last.pos.truncate()) > CARRIED_APART
            && self.prior.iter().flatten().any(|p| p == w)
    }

    /// The ability this body acted on `tick` (its last non-zero `acting` then).
    fn acting_at(&self, tick: u32) -> u16 {
        if gm_core::sim::tick_delta(tick, self.acted_at[1].0) >= 0 {
            self.acted_at[1].1
        } else {
            self.acted_at[0].1
        }
    }
}

/// The own body between frames.
#[derive(Clone, Copy, Debug)]
struct OwnSeen {
    anim: u8,
    /// The zone's tick its word on the own body turned to `PARRY`, and whether that window
    /// was heard to close on nothing; its statuses as its prediction has them.
    parry_since: Option<u32>,
    whiffed: bool,
    air_since: Option<f32>,
    /// When it was last in the air or put down (`Scene::placed`).
    stood_since: f32,
    peak_z: f32,
    travel: f32,
    last_step: f32,
    steps: u32,
}

/// What the scene remembers between frames.
pub struct Scene {
    dt: f32,
    /// A tick's seconds as a double, from the zone's rate (a sixty-fourth, a twentieth): the
    /// zone's clock in seconds (review RA3, S4: a single's twentieth made six ticks less than
    /// the 0.3 s of a body's hits, and a hit exactly 0.3 s on was never heard at 20 Hz).
    dt64: f64,
    seen: HashMap<u32, Seen>,
    own: Option<OwnSeen>,
    /// When each body's hit was last heard, the own body's under its id, by the zone's
    /// clock (the words' stamps): a body hit is heard no oftener than `HURT_GAP_SECS`.
    hit_at: HashMap<u32, f64>,
    /// The own body's id (it is not among the samples: the zone's word on it is read
    /// through `own`), for what it makes.
    own_id: Option<u32>,
    /// The own body's blows predicted and not struck yet: the script's ability (its slot
    /// in the kit), the predicted tick the blow becomes active on and its window's last.
    strikes: Vec<(u8, u32, u32)>,
    /// The own body's latest shots as it predicted them, by the client tick that fired
    /// each, with the ability (its kit's slot) it fired: heard as they were let go, so their
    /// copies from the zone are not heard again; a drawn bolt's end is its shot's.
    shots: Vec<(u32, u8)>,
    /// The own body's ability (its kit's slot) last acted, and last shot: what its words of
    /// hits and an area a bolt made are heard by.
    acted: Option<u8>,
    shot: Option<u8>,
    /// The own cast under way (its kit's slot) and whether it was let go; the own areas cast
    /// whose copies from the zone are not heard again (a row that names a set: SOUND.md 3).
    own_cast: Option<(u8, bool)>,
    own_areas: Vec<(f32, u8)>,
    /// The frame clock (`own`'s `now`).
    now: f32,
    /// The own body's statuses, as its prediction had them last frame.
    own_mask: Option<u32>,
    /// Each body's area last landed (its first sample; the own body's copy too, which is not
    /// heard again): a word of a hit on its own tick, on a body in its reach, is a body the
    /// area caught (`CAUGHT_SECS`); later, a pulse of what it left (a Burn's, which is P12's:
    /// heard by the row's `hit`, and none of her sets has one).
    areas: HashMap<u32, Landed>,
    /// Each body's bolt last gone that bursts into an area (its ability, its last sample's
    /// tick): the area of its maker made within a far band's interval of it is that bolt's
    /// (review RA3, M3: by what its maker last acted it was a Firebolt cast while it flew).
    burst_bolts: HashMap<u32, (Of, u32)>,
    /// The own drawn bolts' ends lately (where, the ability of the shot), and the own shots
    /// of a row that names a set and bursts whose area has not come yet: the own area's copy
    /// is the ability of the end it is made at, and a word of the own hand is held for it.
    own_ends: Vec<(Vec3, u8)>,
    own_bursts: Vec<(f32, u8)>,
    /// Another body's words of a catching ability's hits that came before its area was read
    /// (a word is stamped a tick or a band before its tick's sample): held until the area
    /// lands within `CAUGHT_SECS` (`caught`) or that time is past (`hit`); and the newest
    /// sample's tick, what passes it.
    held_words: Vec<(u32, Of, u32, Option<Vec3>, u32)>,
    newest: u32,
    /// Another body's casts of a row that names a set whose stance left the cast before they
    /// could have been let go, heard as cut at the frame's end unless a bolt or an area of
    /// theirs came since the cast began (review RA3, S2): the body, the cast's first tick,
    /// its ability, where it stood; and each body's newest bolt or area (its first sample's
    /// tick, its ability).
    cuts: Vec<(u32, u32, Of, Vec3)>,
    made: HashMap<u32, (u32, Of)>,
    /// Another body's kit's slots as its bolts let go from its hand named them (`thing_of`):
    /// a bolt's `def` is its owner's slot, its ability what the owner acted then.
    slots: HashMap<(u32, u32), Of>,
    /// The bodies' samples not read as carried records (`Seen::carried_back`), all told.
    pub carried: u32,
    /// The cues the frame's cap cut (`take_within`), all told, and the last frame's.
    pub capped: u32,
    pub cut: Vec<Heard>,
    /// The predicted tick the own parry last opened: a hit of the own hand within its
    /// riposte is the riposte's (review RA3, N1).
    own_parry_at: Option<u32>,
    heard: Vec<Heard>,
    /// Voices a later beat may stop (SOUND.md 2.1's `stop`): those started (`kept`), those
    /// asked for this frame (`asked`, kept once `take` starts them), and those to stop now.
    kept: Vec<Kept>,
    asked: Vec<Kept>,
    stopping: Vec<(u32, Cue, bool)>,
    voices: u32,
    /// The lines waiting for their delays, and the frames' clock they wait by (seconds, the
    /// sum of the frames' times: `advance`).
    later: Vec<Later>,
    clock: f64,
    /// Each body's block, by what its off hand holds (`off_hands`): what its guard's beats
    /// are heard by (no ability goes with a guard on the wire).
    guards: HashMap<u32, Of>,
    /// Each striker's newest word of a hit shown, by its stamp: another body's blow that
    /// struck nothing when its window closed is its `miss`.
    worded: HashMap<u32, u32>,
    /// Another body's blow struck and its window open: the strike's tick and its ability.
    swinging: HashMap<u32, (u32, Of)>,
    /// The own blows struck whose word is not known yet: the ability, its window's last tick
    /// (the client's), and whether a word of the own hand came since its strike.
    own_swings: Vec<(u8, u32, bool)>,
    /// The own guard raised and the own reload running, as the prediction had them last frame.
    own_guarding: bool,
    /// The zone put the own body down and it has not stood since (`placed`).
    own_placed: bool,
    own_reloading: bool,
    /// What each ability's beats play (SOUND.md 2.1).
    pub(crate) book: Book,
}

/// A voice a later beat of the same body's same ability may stop: whose and of what
/// ability it is, the beats that stop it (a bit each), its name and its patch.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kept {
    whose: u32,
    of: Of,
    beat: u8,
    stops: u32,
    voice: u32,
    cue: Cue,
}

/// A body's area as it landed (its first sample): its tick, where, how far it reaches, and
/// the bodies heard caught by it; whether its bolt's own hit (of a bolt that bursts into it)
/// was let pass.
#[derive(Clone, Debug)]
struct Landed {
    tick: u32,
    pos: Vec3,
    radius: f32,
    /// Its ability (`area_of`): what its words are heard by.
    of: Of,
    caught: Vec<u32>,
    bolt_hit: bool,
}

/// A line that waits for its delay (`after_ms`): when it is due by the scene's frame clock
/// (set the frame it was asked in), with its layer and the voice its stops are kept by.
#[derive(Clone, Copy, Debug)]
struct Later {
    due: Option<f64>,
    line: Heard,
    layer: Option<Heard>,
    kept: Option<Kept>,
}

/// The lines waiting at once: far more than a fight's reloads and falls.
const LATER: usize = 64;

/// The voices remembered for a stop: far more than are in the air at once.
const KEPT: usize = 64;

/// The own shots remembered: far more than are in the air in a round trip.
const SHOTS_KEPT: usize = 32;

impl Scene {
    /// `dt`: seconds a tick (the samples' clock).
    pub fn new(dt: f32) -> Scene {
        Scene {
            dt: dt.max(1e-3),
            dt64: 1.0 / (1.0 / dt.max(1e-3) as f64).round().max(1.0),
            seen: HashMap::new(),
            own: None,
            hit_at: HashMap::new(),
            own_id: None,
            strikes: Vec::new(),
            shots: Vec::new(),
            acted: None,
            shot: None,
            own_cast: None,
            own_areas: Vec::new(),
            now: 0.0,
            own_mask: None,
            areas: HashMap::new(),
            burst_bolts: HashMap::new(),
            own_ends: Vec::new(),
            own_bursts: Vec::new(),
            held_words: Vec::new(),
            newest: 0,
            cuts: Vec::new(),
            made: HashMap::new(),
            slots: HashMap::new(),
            carried: 0,
            capped: 0,
            cut: Vec::new(),
            own_parry_at: None,
            heard: Vec::new(),
            kept: Vec::new(),
            asked: Vec::new(),
            stopping: Vec::new(),
            voices: 0,
            later: Vec::new(),
            clock: 0.0,
            guards: HashMap::new(),
            worded: HashMap::new(),
            swinging: HashMap::new(),
            own_swings: Vec::new(),
            own_guarding: false,
            own_placed: false,
            own_reloading: false,
            book: Book::default(),
        }
    }

    /// A frame's time has passed (`Sound::end_frame`, before `take`): what the lines waiting
    /// for their delays wait by.
    pub fn advance(&mut self, secs: f32) {
        self.clock += secs.max(0.0) as f64;
    }

    /// Forget everything (a zone left): nothing is read across it. (The sets stay: they are
    /// the content's, not the zone's.)
    pub fn clear(&mut self) {
        self.seen.clear();
        self.own = None;
        self.hit_at.clear();
        self.own_id = None;
        self.strikes.clear();
        self.shots.clear();
        self.acted = None;
        self.shot = None;
        self.own_cast = None;
        self.own_areas.clear();
        self.own_mask = None;
        self.areas.clear();
        self.burst_bolts.clear();
        self.own_ends.clear();
        self.own_bursts.clear();
        self.held_words.clear();
        self.cuts.clear();
        self.made.clear();
        self.slots.clear();
        self.own_parry_at = None;
        self.heard.clear();
        self.kept.clear();
        self.asked.clear();
        self.stopping.clear();
        self.later.clear();
        self.guards.clear();
        self.worded.clear();
        self.swinging.clear();
        self.own_swings.clear();
        (self.own_guarding, self.own_reloading) = (false, false);
        self.own_placed = false;
    }

    /// The zone put the own body somewhere (an entry, a travel, a respawn): it is put half a
    /// metre over the ground, and that drop is no fall of its own (SOUND.md 3). Until it has
    /// come down, only a fall of `FALL_UNITS` lands.
    pub fn placed(&mut self) {
        self.own_placed = true;
        if let Some(own) = &mut self.own {
            // (From the next frame's time, which `own` brings.)
            own.stood_since = f32::INFINITY;
        }
    }

    /// A body's own sound or a screen's: the patch named, its pitch spread as SOUND.md 3.1
    /// says for steps, landings, staggers, swings and hits.
    fn cue(&mut self, rule: Rule, cue: Cue, at: Option<Vec3>, key: u32) {
        #[cfg(target_arch = "wasm32")]
        let _ = rule;
        let spread = matches!(
            cue,
            Cue::StepA | Cue::StepB | Cue::Hit | Cue::Stagger | Cue::Swing | Cue::Land
        );
        self.heard.push(Heard {
            cue,
            recorded: None,
            at,
            key,
            pitch: 1.0,
            vary: if spread { SPREAD } else { 0.0 },
            gain: if matches!(cue, Cue::Death | Cue::Hurt) {
                LOUDEST_GAIN
            } else {
                1.0
            },
            group: 0,
            most: 0,
            layer: false,
            voice: 0,
            beat: NO_BEAT,
            after: 0.0,
            reach: (super::REFERENCE, super::HEARING),
            by_body: false,
            named: false,
            #[cfg(not(target_arch = "wasm32"))]
            rule,
        });
    }

    /// An ability's beat: the lines of its set (SOUND.md 2.1) for the blow's own kind (`beat_of`).
    #[allow(clippy::too_many_arguments)]
    fn beat(
        &mut self,
        rule: Rule,
        beat: Beat,
        of: Of,
        maker: Maker,
        at: Option<Vec3>,
        key: u32,
        whose: u32,
    ) {
        let kind = self.book.kind(of, self.dt);
        self.beat_of(rule, beat, (of, kind), maker, at, key, whose);
    }

    /// An ability's beat: the lines of its set (SOUND.md 2.1) for a blow of `kind`
    /// (`sets::kind_bit`s: a guard's `blocked` is chosen by the blow's), each with its layer,
    /// each after its delay; nothing when
    /// the set has no line for the beat. `whose`: the body whose ability it is (a bolt's and
    /// an area's maker): the beat first stops what that body's same ability started that
    /// it stops (its line's `stop`), whether or not it plays anything itself.
    #[allow(clippy::too_many_arguments)]
    fn beat_of(
        &mut self,
        rule: Rule,
        beat: Beat,
        (of, kind): (Of, u8),
        maker: Maker,
        at: Option<Vec3>,
        key: u32,
        whose: u32,
    ) {
        #[cfg(target_arch = "wasm32")]
        let _ = rule;
        let bit = 1 << beat as u32;
        for (k, started) in
            (self.kept.iter().map(|k| (k, true))).chain(self.asked.iter().map(|k| (k, false)))
        {
            if k.whose == whose && k.of == of && k.stops & bit != 0 {
                self.stopping.push((k.voice, k.cue, started));
            }
        }
        let stops = |k: &Kept| !(k.whose == whose && k.of == of && k.stops & bit != 0);
        self.kept.retain(stops);
        self.asked.retain(stops);
        for line in self.book.lines(of, beat, maker, kind, self.dt) {
            // (A recorded reload is one voice as long as the reload, where a patch's is its
            // timed lines: cut short, it is stopped as they are let go: `drop_later`.)
            let reload = beat == Beat::Reload && line.recorded.is_some();
            let stops = line.stop | u32::from(reload) << Beat::Cut as u32;
            let voice = if stops != 0 {
                self.voices = self.voices.wrapping_add(1).max(1);
                let kept = Kept {
                    whose,
                    of,
                    beat: beat as u8,
                    stops,
                    voice: self.voices,
                    cue: line.cue,
                };
                // (A line that waits is kept for its stops once it starts: `take`.)
                if line.after <= 0.0 {
                    self.asked.push(kept);
                }
                self.voices
            } else {
                0
            };
            let heard = Heard {
                cue: line.cue,
                recorded: line.recorded,
                at,
                key,
                pitch: line.pitch,
                vary: line.vary,
                gain: line.gain,
                group: line.group,
                most: line.most,
                layer: false,
                voice,
                beat: beat as u8,
                after: line.after,
                reach: line.reach,
                by_body: line.by_body,
                named: line.named,
                #[cfg(not(target_arch = "wasm32"))]
                rule,
            };
            let layer = line.layer.map(|(cue, pitch, gain)| Heard {
                cue,
                recorded: None,
                pitch,
                vary: 0.0,
                gain,
                layer: true,
                voice: 0,
                ..heard
            });
            if line.after > 0.0 {
                let kept = (voice != 0).then_some(Kept {
                    whose,
                    of,
                    beat: beat as u8,
                    stops,
                    voice,
                    cue: line.cue,
                });
                self.later.push(Later {
                    due: None,
                    line: heard,
                    layer,
                    kept,
                });
                continue;
            }
            self.heard.push(heard);
            self.heard.extend(layer);
        }
    }

    /// Review RA3's measurement: the cues asked for so far this frame (before `take`).
    #[cfg(test)]
    pub fn asked_this_frame(&self) -> usize {
        self.heard.len()
    }

    /// The voices to stop this frame, with their patches (for the trace): those a beat of
    /// their own stopped, of the voices started.
    pub fn stops(&mut self) -> Vec<(u32, Cue)> {
        let stopping = std::mem::take(&mut self.stopping);
        stopping.into_iter().map(|(v, c, _)| (v, c)).collect()
    }

    /// The lines of `whose`'s `beat` still waiting for their delays let go (a reload cut
    /// short), and the voices of it that a cut stops (a recorded reload's) stopped.
    fn drop_later(&mut self, whose: u32, beat: Beat) {
        self.later.retain(|w| {
            !(w.line.beat == beat as u8 && w.kept.map_or(w.line.key, |k| k.whose) == whose)
        });
        let cut = |k: &Kept| {
            k.whose == whose && k.beat == beat as u8 && k.stops & (1 << Beat::Cut as u32) != 0
        };
        let sounding = self.kept.iter().filter(|k| cut(k));
        self.stopping
            .extend(sounding.map(|k| (k.voice, k.cue, true)));
        self.kept.retain(|k| !cut(k));
    }

    /// What each body's off hand holds (`App::hear`, from the bodies' looks: a prop's key, or
    /// nothing): the block it raises (`Book::block`), its guard's beats' ability.
    pub fn off_hands<'a>(&mut self, hands: impl Iterator<Item = (u32, Option<&'a str>)>) {
        self.guards.clear();
        for (id, prop) in hands {
            let block = self.book.block(prop);
            self.guards.insert(id, block);
        }
    }

    /// Whose ability a bolt is: the own body's by its kit's slot; another body's by what its
    /// owner acted on the bolt's first tick, when it is seen
    /// let go from its owner's hand: and that ability is learnt for the owner's kit's slot
    /// the bolt names (`def`). One that came into sight in flight (its owner acting anew by
    /// then: a Fireball flies three seconds) is its slot's learnt ability, else what its
    /// owner acted on its tick (review T5, M3: by the owner's last `acting` a Fireball seen
    /// late was the Firebolt cast after it, and so was its burst).
    fn thing_of(&mut self, s: &Sample, launched: bool) -> Of {
        if self.own_id == Some(s.owner) {
            return Of::Kit(s.def.min(u8::MAX as u32) as u8);
        }
        let acted = if s.acted != 0 {
            Of::Pack(s.acted)
        } else {
            self.seen
                .get(&s.owner)
                .map_or(Of::Unknown, |o| Of::acting(o.acting_at(s.tick)))
        };
        if launched {
            if acted != Of::Unknown {
                self.slots.insert((s.owner, s.def), acted);
            }
            return acted;
        }
        self.slots.get(&(s.owner, s.def)).copied().unwrap_or(acted)
    }

    /// Whether a body stands within reach of where a thing ended: it met that body.
    fn beside_a_body(&self, at: Vec3) -> bool {
        self.seen
            .values()
            .any(|o| o.kind == Kind::Body && o.pos.distance(at) <= BODY_REACH)
    }

    /// One sample of an entity; one not newer than its last is not read again. The first
    /// sample of an entity reads no transition: nothing is inferred about what was not
    /// seen. Whether this was the first.
    pub fn sample(&mut self, s: Sample) -> bool {
        let at = s.tick as f64 * self.dt64;
        self.newest = self.newest.max(s.tick);
        let Some(mut seen) = self.seen.get(&s.id).copied() else {
            let predicted = s.kind == Kind::Projectile
                && self.own_id == Some(s.owner)
                && self.shot_of(s.shot).is_some();
            let of = match s.kind {
                Kind::Body => Of::Unknown,
                Kind::Projectile => {
                    let launched = matches!(self.launched_by(&s), Some(Some(_)));
                    self.thing_of(&s, launched)
                }
                Kind::Area => self.area_of(&s),
            };
            self.seen.insert(s.id, Seen::new(&s, at, predicted, of));
            if s.kind != Kind::Body {
                self.made.insert(s.owner, (s.tick, of));
            }
            let copy = s.kind == Kind::Area && self.own_copy(&s, of);
            if s.kind == Kind::Area && s.harmful {
                let landed = Landed {
                    tick: s.tick,
                    pos: s.pos,
                    radius: s.radius,
                    of,
                    caught: Vec::new(),
                    bolt_hit: false,
                };
                self.areas.insert(s.owner, landed);
                self.caught_by(s.owner);
            }
            match s.kind {
                // Made here, by somebody in sight: heard where it began (the muzzle: the
                // own body is the listener), as its ability's release.
                // (A firearm's shot of a row that names a set is heard at its shooter's one-tick
                // cast, as its `release`: a bullet's first sample may never come.)
                Kind::Projectile if self.book.named(of) && self.book.gun(of) => {}
                Kind::Projectile => {
                    if let Some(from) = self.launched_by(&s) {
                        let maker = Maker::Verb(PROJECTILE);
                        self.beat(
                            Rule::BoltMade,
                            Beat::Release,
                            of,
                            maker,
                            from,
                            s.id,
                            s.owner,
                        );
                        // Its flight, heard from where it left (a voice does not follow its
                        // source), stopped where it ends (its line's `stop`).
                        self.beat(Rule::BoltMade, Beat::Travel, of, maker, from, s.id, s.owner);
                    }
                }
                // An area is a spell's release where it lands; one a bolt makes where it
                // meets something (the Fireball's) is that bolt's impact.
                Kind::Area if s.harmful && self.owner_in_sight(s.owner) && !copy => {
                    let beat = if self.book.verb(of) == Some(PROJECTILE) {
                        Beat::Impact
                    } else {
                        Beat::Release
                    };
                    let maker = Maker::Verb(AREA);
                    self.beat(Rule::AreaMade, beat, of, maker, Some(s.pos), s.id, s.owner);
                }
                _ => {}
            }
            return true;
        };
        if s.tick <= seen.tick {
            return false;
        }
        let was = Was::of(&s);
        if s.kind == Kind::Body && seen.carried_back(&was) {
            if gm_core::sim::tick_delta(s.tick, seen.carried_tick) > 0 {
                seen.carried_tick = s.tick;
                self.carried += 1;
                self.seen.insert(s.id, seen);
            }
            return false;
        }
        if s.kind == Kind::Body {
            self.body_sample(&mut seen, &s, at);
            if was != seen.last {
                seen.prior.rotate_right(1);
                seen.prior[0] = Some(seen.last);
                seen.last = was;
            }
        }
        seen.tick = s.tick;
        seen.prev_pos = Some(seen.pos);
        seen.pos = s.pos;
        seen.anim = s.anim;
        if s.acting != 0 {
            if s.acting != seen.acting {
                seen.acted_at = [seen.acted_at[1], (s.tick, s.acting)];
            }
            seen.acting = s.acting;
        }
        self.seen.insert(s.id, seen);
        false
    }

    /// Whose ability an area is (review RA3, M3; AP5's decision 4 taken back for areas, by
    /// the architect: what its maker last acted names a cast begun while its bolt flew). The
    /// own body's by its kit's slot when that slot's ability is an area, else (an area a bolt
    /// made names slot 0, PROTOCOL.md 5) the ability of the own drawn bolt that ended where it
    /// is made, else the own last shot's; another body's the bursting bolt of its maker gone
    /// within two far bands' intervals of it, else what its maker acted on the area's own tick.
    fn area_of(&mut self, s: &Sample) -> Of {
        let (owner, def) = (s.owner, s.def);
        if self.own_id == Some(owner) {
            let slot = Of::Kit(def.min(u8::MAX as u32) as u8);
            if self.book.verb(slot) == Some(AREA) {
                return slot;
            }
            let end = self
                .own_ends
                .iter()
                .filter(|(at, a)| {
                    self.book.bursts(Of::Kit(*a)) && at.distance(s.pos) <= OWN_END_REACH
                })
                .min_by(|a, b| a.0.distance(s.pos).total_cmp(&b.0.distance(s.pos)));
            if let Some(&(_, a)) = end {
                if let Some(i) = self.own_bursts.iter().position(|&(_, b)| b == a) {
                    self.own_bursts.remove(i);
                }
                return Of::Kit(a);
            }
            return self.shot.map_or(Of::Unknown, Of::Kit);
        }
        let window = 2 * (CAUGHT_SECS / self.dt) as i32;
        if let Some(&(of, gone)) = self.burst_bolts.get(&owner)
            && gm_core::sim::tick_delta(s.tick, gone).abs() <= window
        {
            self.burst_bolts.remove(&owner);
            return of;
        }
        // A bolt of its maker's that bursts, its end not read yet (review T5, M3): the zone
        // lists a thing gone only against the snapshot this client acked last, and lists it so
        // again on every snapshot until a newer one is acked, so that its end is read up to a
        // round trip after the area it made; and an area is read as it comes, when it is
        // drawn, a render delay before its bolt is drawn there. An area a bolt made names its
        // maker's slot 0 (PROTOCOL.md 5): any bolt of its maker's that bursts and flies (a
        // Fireball is cast once in eight seconds and flies three), the nearest; another area
        // the one whose last place is within its extent and `BURST_REACH`.
        let bursting = self
            .seen
            .iter()
            .filter(|(_, o)| {
                o.kind == Kind::Projectile
                    && o.owner == owner
                    && !o.burst
                    && self.book.bursts(o.of)
                    && (s.def == 0 || o.pos.distance(s.pos) <= s.radius + BURST_REACH)
            })
            .min_by(|a, b| a.1.pos.distance(s.pos).total_cmp(&b.1.pos.distance(s.pos)))
            .map(|(&id, o)| (id, o.of));
        if let Some((id, of)) = bursting {
            if let Some(bolt) = self.seen.get_mut(&id) {
                bolt.burst = true;
            }
            return of;
        }
        if s.acted != 0 {
            return Of::Pack(s.acted);
        }
        self.seen
            .get(&owner)
            .map_or(Of::Unknown, |o| Of::acting(o.acting_at(s.tick)))
    }

    /// Whether this scene has read an entity (its first sample).
    pub fn knows(&self, id: u32) -> bool {
        self.seen.contains_key(&id)
    }

    /// A sample read as it came, before the render tick reaches it (an area's first, as it
    /// is drawn: `read_tracks`): read as any, without moving the scene's newest tick, which
    /// the words held for an area are let go by.
    pub fn arrived(&mut self, s: Sample) -> bool {
        let newest = self.newest;
        let first = self.sample(s);
        self.newest = newest;
        first
    }

    /// Whether a word of `by`'s is held for an area to come though its ability catches nothing
    /// (review RA3, M3): another body with a bolt in flight of a row that names a set and
    /// bursts, the own body with such a shot let go whose area has not come.
    fn bursting(&self, by: u32) -> bool {
        if self.own_id == Some(by) {
            return !self.own_bursts.is_empty();
        }
        self.seen.values().any(|o| {
            o.kind == Kind::Projectile
                && o.owner == by
                && !o.burst
                && self.book.named(o.of)
                && self.book.bursts(o.of)
        })
    }

    /// The zone's copy of an own area whose row names a set (SOUND.md 3, FEEL.md 3.4): heard
    /// as it was let go (`own`), or where its bolt's drawn flight ended (a Fireball's burst,
    /// `landed`), and not again; one the prediction did not cast is heard as it comes.
    fn own_copy(&mut self, s: &Sample, of: Of) -> bool {
        if self.own_id != Some(s.owner) || !self.book.named(of) {
            return false;
        }
        if self.book.verb(of) == Some(PROJECTILE) {
            return true;
        }
        let Of::Kit(slot) = of else { return false };
        match self.own_areas.iter().position(|&(_, a)| a == slot) {
            Some(i) => {
                self.own_areas.remove(i);
                true
            }
            None => false,
        }
    }

    /// The ids known, for whoever checks them against what still exists.
    pub fn known(&self) -> impl Iterator<Item = u32> + '_ {
        self.seen.keys().copied()
    }

    /// Whether `owner` is the own body (which is not among the samples, and is always
    /// here) or a body in the samples.
    fn owner_in_sight(&self, owner: u32) -> bool {
        self.own_id == Some(owner) || self.seen.get(&owner).is_some_and(|o| o.kind == Kind::Body)
    }

    /// Where a projectile's first sample was launched from, if here: the listener for the
    /// own body's; its owner's body, when that body is behind it on its line of flight
    /// (`LAUNCH_OFF_LINE`, `LAUNCH_BEHIND`); nothing for one that came into sight. An own
    /// shot the prediction made was heard as it was let go (`own`), a round trip and a
    /// render delay before this copy of it: it is heard once (FEEL.md 3.4), and this copy
    /// is silent, as it is not drawn either. One the prediction did not make is heard here.
    fn launched_by(&self, s: &Sample) -> Option<Option<Vec3>> {
        if self.own_id == Some(s.owner) {
            return self.shot_of(s.shot).is_none().then_some(None);
        }
        let o = self.seen.get(&s.owner).filter(|o| o.kind == Kind::Body)?;
        let to_owner = o.pos - s.pos;
        let back = -s.dir;
        let along = to_owner.dot(back);
        let off = (to_owner - back * along).length();
        (s.dir.length_squared() > 0.5
            && (-LAUNCH_OFF_LINE..=LAUNCH_BEHIND).contains(&along)
            && off <= LAUNCH_OFF_LINE)
            .then_some(Some(o.pos))
    }

    fn body_sample(&mut self, seen: &mut Seen, s: &Sample, at: f64) {
        let here = Some(s.pos);
        let acted = Of::acting(s.acting);
        // A cast whose stance ended before it could have been let go was cut (the zone's
        // stagger, a refusal, a death: FEEL.md 3 rule 3). A set without a `cut` line hears
        // nothing of it.
        if seen.anim == anim::CAST
            && s.anim != anim::CAST
            && let Some((since, of)) = seen.cast_since.take()
        {
            let (cast, slack) = (self.book.cast_ticks(of), (0.1 / self.dt) as u32);
            if self.book.named(of) && self.book.makes(of) {
                // A row that names a set and is let go as a bolt or an area (review RA3, S2):
                // left before its first sample's tick and its cast, it was cut unless a thing
                // of its came since the cast began; the zone lists a bolt and an area every
                // tick from its first and a caster by its band, so that thing is read by this
                // frame's end (`take` decides). A clock alone heard a cut late in the cast as
                // none, and a cast whose first sample was lost as cut when it was let go.
                if cast > 0 && gm_core::sim::tick_delta(s.tick, since.wrapping_add(cast)) < 0 {
                    self.cuts.push((s.id, since, of, s.pos));
                }
            } else if cast > 0 && s.tick + slack < since + cast {
                // Else by its first sample's tick and its ability's cast, with a far band's
                // interval of slack for a late first sample (6 ticks at 64 Hz, 2 at 20 Hz).
                let maker = Maker::First(PROJECTILE);
                self.beat(Rule::CastCut, Beat::Cut, of, maker, here, s.id, s.id);
            }
        }
        if s.anim == anim::CAST && seen.anim != anim::CAST {
            seen.cast_since = Some((s.tick, acted));
        }
        // A status heard by its bit (SOUND.md 2.1): its set's `mark` as it lands, `ends` as it
        // goes, whatever laid it.
        if s.status != seen.status {
            self.statuses(Rule::Status, seen.status, s.status, here, s.id);
            seen.status = s.status;
        }
        // A parry's window: it opens (`open`), and one not closed at once by a blow it met
        // (`parried`, below) closed on nothing (`whiff`), heard once it has run so long.
        let guard = self.book.parry();
        if s.anim == anim::PARRY && seen.anim != anim::PARRY {
            seen.whiffed = false;
            let maker = Maker::Verb(GUARD);
            self.beat(Rule::Guard, Beat::Open, guard, maker, here, s.id, s.id);
        }
        if seen.anim == anim::PARRY
            && !seen.whiffed
            && seen
                .parry_since
                .is_some_and(|since| at - since >= secs(PARRY_LANDED_SECS))
        {
            seen.whiffed = true;
            let maker = Maker::Verb(GUARD);
            self.beat(Rule::Guard, Beat::Whiff, guard, maker, here, s.id, s.id);
        }
        if s.anim != seen.anim {
            // The blow's window closed (its swing ended, or a wind-up went straight to its
            // recovery): a blow no word of whose hit was shown since its strike struck
            // nothing, its `miss` (a word comes before its tick's snapshot, and is shown no
            // later than the striker's drawn strike; a far band's interval of slack).
            let closes =
                seen.anim == anim::SWING || (seen.anim, s.anim) == (anim::WINDUP, anim::RECOVER);
            // A heavy blow's wind-up from its first sample (its `windup`), stopped at its
            // strike or when it is cut (its `cut`: the wind-up gone to anything but the blow).
            if s.anim == anim::WINDUP {
                let maker = Maker::Verb(MELEE);
                self.beat(Rule::Stance, Beat::Windup, acted, maker, here, s.id, s.id);
            }
            if seen.anim == anim::WINDUP && !matches!(s.anim, anim::SWING | anim::RECOVER) {
                let of = Of::acting(seen.acting);
                self.beat(
                    Rule::Stance,
                    Beat::Cut,
                    of,
                    Maker::Verb(MELEE),
                    here,
                    s.id,
                    s.id,
                );
            }
            match (seen.anim, s.anim) {
                // A swing is heard as the blow begins, from whatever came before it (the
                // windup, or anything when the windup's samples were lost), or as the
                // windup ends in its recovery when the blow's own state was too short to
                // be sampled: the blow's strike.
                (_, anim::SWING) | (anim::WINDUP, anim::RECOVER) => {
                    let maker = Maker::Verb(MELEE);
                    self.beat(Rule::Stance, Beat::Strike, acted, maker, here, s.id, s.id);
                    self.swinging.insert(s.id, (s.tick, acted));
                }
                // A guard broken: the guarding body staggered out of its guard (a blow that
                // cost more than its stamina, or its stagger filled), then its stagger.
                (anim::GUARD, anim::STAGGER) => {
                    let guard = self.guards.get(&s.id).copied().unwrap_or(Of::Unknown);
                    let maker = Maker::Verb(GUARD);
                    self.beat(Rule::Guard, Beat::Broken, guard, maker, here, s.id, s.id);
                    self.cue(Rule::Stance, Cue::Stagger, here, s.id);
                }
                (_, anim::STAGGER) => self.cue(Rule::Stance, Cue::Stagger, here, s.id),
                // A firearm's shot of a row that names a set is its one-tick cast: its
                // `release` (its bullet's first sample is not heard again).
                (_, anim::CAST) if self.book.named(acted) && self.book.gun(acted) => {
                    let maker = Maker::Verb(PROJECTILE);
                    self.beat(Rule::Stance, Beat::Release, acted, maker, here, s.id, s.id)
                }
                (_, anim::CAST) => {
                    let maker = Maker::First(PROJECTILE);
                    self.beat(Rule::Stance, Beat::Cast, acted, maker, here, s.id, s.id)
                }
                // A block raised: its block's `open`.
                (_, anim::GUARD) => {
                    let guard = self.guards.get(&s.id).copied().unwrap_or(Of::Unknown);
                    let maker = Maker::Verb(GUARD);
                    self.beat(Rule::Guard, Beat::Open, guard, maker, here, s.id, s.id)
                }
                // A firearm's reload: its timed lines, of the gun last acted.
                (_, anim::RELOAD) => {
                    let gun = Of::acting(seen.acting);
                    let maker = Maker::Verb(PROJECTILE);
                    self.beat(Rule::Reload, Beat::Reload, gun, maker, here, s.id, s.id)
                }
                // (No ability goes with a dash on the wire: the move's set.)
                (_, anim::DASH) => {
                    let maker = Maker::Verb(MOVE);
                    self.beat(
                        Rule::Stance,
                        Beat::Release,
                        Of::Unknown,
                        maker,
                        here,
                        s.id,
                        s.id,
                    )
                }
                (_, anim::DEAD) => self.cue(Rule::Stance, Cue::Death, here, s.id),
                _ => {}
            }
            // A reload cut short (a stagger, a death) is silent from there.
            if seen.anim == anim::RELOAD {
                self.drop_later(s.id, Beat::Reload);
            }
            if closes && let Some((from, of)) = self.swinging.remove(&s.id) {
                let slack = (0.1 / self.dt) as u32 + 1;
                let hit = self
                    .worded
                    .get(&s.id)
                    .is_some_and(|&w| gm_core::sim::tick_delta(w, from.wrapping_sub(slack)) >= 0);
                if !hit {
                    self.beat(
                        Rule::Miss,
                        Beat::Miss,
                        of,
                        Maker::Verb(MELEE),
                        here,
                        s.id,
                        s.id,
                    );
                }
            }
            // A parry that ended at once met a blow. (No ability goes with a parry on the
            // wire: the guard's set.)
            if seen.anim == anim::PARRY
                && let Some(since) = seen.parry_since.take()
                && at - since < secs(PARRY_LANDED_SECS)
            {
                let maker = Maker::Verb(GUARD);
                self.beat(
                    Rule::ParryMet,
                    Beat::Parried,
                    guard,
                    maker,
                    here,
                    s.id,
                    s.id,
                );
            }
            if s.anim == anim::PARRY {
                seen.parry_since = Some(at);
                seen.parry_began = Some(s.tick);
            }
        }
        // (A hit is the zone's word of it, heard as it is shown: `struck`.)
        // In the air, and down again: a fall of some height, or some time, lands.
        if !s.on_ground {
            if seen.air_since.is_none() {
                seen.air_since = Some(at);
                seen.peak_z = seen.pos.z;
            }
            seen.peak_z = seen.peak_z.max(s.pos.z);
        } else if let Some(since) = seen.air_since.take()
            && s.anim != anim::DEAD
            && (seen.peak_z - s.pos.z >= FALL_UNITS || at - since >= secs(AIR_SECS))
        {
            self.cue(Rule::Landing, Cue::Land, here, s.id);
        }
        // Steps: ground travelled in any state that walks.
        let moved = (s.pos - seen.pos).truncate().length();
        let walks = s.on_ground && !matches!(s.anim, anim::DEAD | anim::AIR | anim::DASH);
        if moved > TELEPORT {
            seen.travel = 0.0;
        } else if walks {
            seen.travel += moved;
            if seen.travel >= STRIDE && at - seen.last_step >= secs(STEP_GAP_SECS) {
                seen.travel -= STRIDE;
                seen.last_step = at;
                seen.steps += 1;
                let step = if seen.steps % 2 == 1 {
                    Cue::StepA
                } else {
                    Cue::StepB
                };
                self.cue(Rule::Step, step, here, s.id);
            }
        } else {
            seen.travel = 0.0;
        }
    }

    /// An entity is gone. A projectile that was going somewhere lands where it was: on the
    /// world, if its way on from its last sample hits it (`hits_world`), or on a body it
    /// vanished beside; one that merely went out of sight is silent, and so is the zone's
    /// copy of an own shot the prediction made, whose impact was heard where its drawn
    /// flight ended (`landed`, FEEL.md 3.4).
    pub fn removed(&mut self, id: u32, hits_world: &dyn Fn(Vec3, Vec3) -> bool) {
        self.hit_at.remove(&id);
        self.made.remove(&id);
        let Some(seen) = self.seen.remove(&id) else {
            return;
        };
        if seen.kind != Kind::Projectile || seen.predicted {
            return;
        }
        // (A bolt whose area was already heard as its burst leaves no burst behind.)
        if self.book.bursts(seen.of) && !seen.burst {
            self.burst_bolts.insert(seen.owner, (seen.of, seen.tick));
        }
        // A bolt that bursts into an area is heard once, by its area's beat, where its row
        // names a set (the verbs' sets hear the bolt and its area each, as before).
        if self.book.named(seen.of) && self.book.bursts(seen.of) {
            return;
        }
        let way = seen.prev_pos.map_or(Vec3::ZERO, |p| seen.pos - p);
        let on_world = way.length_squared() > 0.0 && hits_world(seen.pos, seen.pos + way * 2.0);
        let on_body = self.beside_a_body(seen.pos);
        if on_world || on_body {
            let beat = if on_body {
                Beat::ImpactBody
            } else {
                Beat::Impact
            };
            let maker = Maker::Verb(PROJECTILE);
            self.beat(
                Rule::BoltGone,
                beat,
                seen.of,
                maker,
                Some(seen.pos),
                id,
                seen.owner,
            );
        }
    }

    /// The own body, once a frame: `anims` the zone's words on it since the last frame,
    /// in order, each with the tick it was said at; `actions` its own predicted actions
    /// since the last frame, each with the predicted tick it was done on.
    pub fn own(&mut self, now: f32, o: OwnNow, anims: &[(u32, u8)], actions: &[(u32, Action)]) {
        self.own_id = Some(o.id);
        self.now = now;
        self.own_bursts.retain(|&(t, _)| now - t < OWN_BURST_SECS);
        self.own_areas.retain(|&(t, _)| now - t < OWN_AREA_SECS);
        let Some(mut own) = self.own else {
            let anim = anims.last().map_or(anim::IDLE, |&(_, a)| a);
            self.own = Some(OwnSeen {
                anim,
                parry_since: None,
                whiffed: false,
                air_since: (!o.on_ground).then_some(now),
                stood_since: now,
                peak_z: o.pos.z,
                travel: 0.0,
                last_step: now - STEP_GAP_SECS,
                steps: 0,
            });
            return;
        };
        // What it did, as it predicted it: a cast and a shot are heard as they are let
        // go (a shot only then: `launched_by`); a blow waits for its strike
        // (`predicted`), as its slash and its clip do. A cast is its ability's `cast`
        // beat, heard as it is let go: nothing marks the own cast's first tick yet.
        for &(tick, a) in actions {
            match a {
                Action::Swing {
                    ability,
                    active_from,
                    active_until,
                    ..
                } => {
                    self.acted = Some(ability);
                    self.strikes.push((ability, active_from, active_until));
                    // Its wind-up from its first tick, the press (its `windup`), stopped at
                    // its strike or when its script stops first (`predicted`).
                    let (of, maker) = (Of::Kit(ability), Maker::Verb(MELEE));
                    self.beat(Rule::OwnWindup, Beat::Windup, of, maker, None, o.id, o.id);
                }
                Action::ParryOpened => {
                    self.own_parry_at = Some(tick);
                    let of = self.book.guard().map_or(Of::Unknown, Of::Kit);
                    let maker = Maker::Verb(GUARD);
                    self.beat(Rule::OwnGuard, Beat::Open, of, maker, None, o.id, o.id);
                }
                Action::Fire { ability, .. } => {
                    if self.shots.len() == SHOTS_KEPT {
                        self.shots.remove(0);
                    }
                    self.shots.push((tick, ability));
                    // A bolt of a row that names a set and bursts: its area's words are held
                    // for it (`bursting`), until its area comes or `OWN_BURST_SECS` pass.
                    if self.book.named(Of::Kit(ability)) && self.book.bursts(Of::Kit(ability)) {
                        if self.own_bursts.len() == SHOTS_KEPT {
                            self.own_bursts.remove(0);
                        }
                        self.own_bursts.push((now, ability));
                    }
                    (self.acted, self.shot) = (Some(ability), Some(ability));
                    let beat = self.own_release(ability);
                    let maker = Maker::Verb(PROJECTILE);
                    let of = Of::Kit(ability);
                    self.beat(Rule::OwnShot, beat, of, maker, None, o.id, o.id);
                    self.beat(Rule::OwnShot, Beat::Travel, of, maker, None, o.id, o.id);
                }
                Action::Area { ability, .. } => {
                    self.acted = Some(ability);
                    let beat = self.own_release(ability);
                    if beat == Beat::Release {
                        if self.own_areas.len() == SHOTS_KEPT {
                            self.own_areas.remove(0);
                        }
                        self.own_areas.push((now, ability));
                    }
                    let maker = Maker::Verb(AREA);
                    let of = Of::Kit(ability);
                    self.beat(Rule::OwnArea, beat, of, maker, None, o.id, o.id);
                }
            }
        }
        // What the zone said of it: a stagger, a death. (Its hurts and a parry that met a
        // blow are the zone's words of them, heard on the drawn blow: `struck`.)
        for &(tick, a) in anims {
            // The own parry's window by the zone's word: one that ran so long met nothing
            // (one that met a blow is the zone's word of it, `struck`).
            if own.anim == anim::PARRY
                && !own.whiffed
                && own.parry_since.is_some_and(|since| {
                    gm_core::sim::tick_delta(tick, since) as f32 * self.dt >= PARRY_LANDED_SECS
                })
            {
                own.whiffed = true;
                let of = self.book.guard().map_or(Of::Unknown, Of::Kit);
                let maker = Maker::Verb(GUARD);
                self.beat(Rule::OwnGuard, Beat::Whiff, of, maker, None, o.id, o.id);
            }
            if a != own.anim {
                // The own guard broken: staggered out of it (its guard's `broken`).
                if (own.anim, a) == (anim::GUARD, anim::STAGGER) {
                    let of = self.book.guard().map_or(Of::Unknown, Of::Kit);
                    let maker = Maker::Verb(GUARD);
                    self.beat(Rule::OwnGuard, Beat::Broken, of, maker, None, o.id, o.id);
                }
                match a {
                    anim::STAGGER => self.cue(Rule::OwnStagger, Cue::Stagger, None, o.id),
                    anim::DEAD => self.cue(Rule::OwnDeath, Cue::Death, None, o.id),
                    _ => {}
                }
                if a == anim::PARRY {
                    (own.parry_since, own.whiffed) = (Some(tick), false);
                }
                own.anim = a;
            }
        }
        // Landing: by the fall, or the time in the air.
        own.stood_since = own.stood_since.min(now);
        if !o.on_ground {
            if own.air_since.is_none() {
                own.air_since = Some(now);
                own.peak_z = o.pos.z;
            }
            own.peak_z = own.peak_z.max(o.pos.z);
        } else if let Some(since) = own.air_since.take() {
            let put = std::mem::take(&mut self.own_placed);
            let fell = own.peak_z - o.pos.z >= FALL_UNITS;
            if o.alive && (fell || (!put && now - since >= AIR_SECS)) {
                self.cue(Rule::OwnLanding, Cue::Land, None, o.id);
            }
        } else if self.own_placed && now - own.stood_since >= PUT_SECS {
            self.own_placed = false;
        }
        if !o.on_ground {
            own.stood_since = now;
        }
        // Steps, from its own ticks' travel.
        if o.on_ground && o.alive && o.travel < TELEPORT {
            own.travel += o.travel;
            if own.travel >= STRIDE && now - own.last_step >= STEP_GAP_SECS {
                own.travel -= STRIDE;
                own.last_step = now;
                own.steps += 1;
                let step = if own.steps % 2 == 1 {
                    Cue::StepA
                } else {
                    Cue::StepB
                };
                self.cue(Rule::OwnStep, step, None, o.id);
            }
        } else if !o.on_ground {
            own.travel = 0.0;
        }
        self.own = Some(own);
    }

    /// The own body's statuses this frame, as its prediction has them: each bit that came is
    /// its status's `mark`, each that went its `ends`, at the listener (SOUND.md 2.1).
    pub fn own_status(&mut self, mask: u32) {
        let me = self.own_id.unwrap_or(0);
        if let Some(was) = self.own_mask.replace(mask)
            && was != mask
        {
            self.statuses(Rule::OwnStatus, was, mask, None, me);
        }
    }

    /// The beats of the statuses whose bits changed from `was` to `now` on `whose`.
    fn statuses(&mut self, rule: Rule, was: u32, now: u32, at: Option<Vec3>, whose: u32) {
        for i in 0..gm_core::vocab::Status::ALL.len() as u8 {
            let bit = 1u32 << i;
            let beat = match (was & bit != 0, now & bit != 0) {
                (false, true) => Beat::Mark,
                (true, false) => Beat::Ends,
                _ => continue,
            };
            let maker = Maker::Verb(MELEE);
            self.beat(rule, beat, Of::Status(i), maker, at, whose, whose);
        }
    }

    /// The beat the own body lets a cast go by: its `release` where its row names a set
    /// (SOUND.md 3: its `cast` was its first tick), and the cast let go; else its `cast`,
    /// heard as it is let go, as the verbs' sets have always been heard.
    fn own_release(&mut self, ability: u8) -> Beat {
        if !self.book.named(Of::Kit(ability)) {
            return Beat::Cast;
        }
        if let Some((slot, released)) = &mut self.own_cast
            && *slot == ability
        {
            *released = true;
        }
        Beat::Release
    }

    /// The own body's scripts this frame, as its prediction ran them (`OwnCast`): a cast
    /// whose row names a set is heard from its first tick (its `cast`), and one stopped
    /// before it was let go is cut (its `cut`, which stops its charge). Blows are heard at
    /// their strike (`predicted`); a row heard by the verbs' sets is heard as it is let go
    /// (`own`), as before.
    pub fn own_casts(&mut self, events: &[(u32, OwnCast)]) {
        let me = self.own_id.unwrap_or(0);
        for &(_, e) in events {
            match e {
                OwnCast::Began(slot) => {
                    let of = Of::Kit(slot);
                    // The own move (a dash) of a row that names a set goes with its first tick:
                    // its `release`.
                    if self.book.named(of) && self.book.moves(of) {
                        let maker = Maker::Verb(MOVE);
                        self.beat(Rule::OwnCast, Beat::Release, of, maker, None, me, me);
                        continue;
                    }
                    if !self.book.named(of) || self.book.cast_ticks(of) == 0 {
                        continue;
                    }
                    self.own_cast = Some((slot, false));
                    let maker = Maker::First(PROJECTILE);
                    self.beat(Rule::OwnCast, Beat::Cast, of, maker, None, me, me);
                }
                OwnCast::Refused(_) => {
                    let of = Of::Status(gm_core::vocab::Status::Silence.index());
                    let maker = Maker::Verb(MELEE);
                    self.beat(Rule::OwnRefused, Beat::Refused, of, maker, None, me, me);
                }
                OwnCast::Stopped(slot) => {
                    if self.own_cast == Some((slot, false)) {
                        let maker = Maker::First(PROJECTILE);
                        self.beat(Rule::OwnCut, Beat::Cut, Of::Kit(slot), maker, None, me, me);
                    }
                    if self.own_cast.is_some_and(|(s, _)| s == slot) {
                        self.own_cast = None;
                    }
                }
            }
        }
    }

    /// The own body's prediction this frame: the tick the mover last ran, and the ability
    /// (its slot in the kit) of the script it runs, if any. A blow is heard on the first
    /// frame whose predicted tick has reached the tick it becomes active on: the frame its
    /// swing is drawn, its slash made and its clip at its strike (FEEL.md 3.2, 3.3), not as
    /// its wind-up begins. One whose script stopped running first (the zone's stagger, a
    /// refusal, a death) never struck, is not drawn, and is not heard.
    pub fn predicted(&mut self, tick: u32, script: Option<u8>) {
        let (mut struck, mut cut) = (None, Vec::new());
        self.strikes.retain(|&(ability, from, until)| {
            let running = script == Some(ability);
            let reached = gm_core::sim::tick_delta(tick, from) >= 0;
            if running && reached {
                struck = struck.or(Some((ability, until)));
            }
            if !running && !reached {
                cut.push(ability);
            }
            running && !reached
        });
        let me = self.own_id.unwrap_or(0);
        // A blow whose script stopped before its strike never struck: its `cut`, which stops
        // its wind-up (FEEL.md 3 rule 3).
        for ability in cut {
            let (of, maker) = (Of::Kit(ability), Maker::Verb(MELEE));
            self.beat(Rule::OwnBlowCut, Beat::Cut, of, maker, None, me, me);
        }
        if let Some((ability, until)) = struck {
            let (of, maker) = (Of::Kit(ability), Maker::Verb(MELEE));
            self.beat(Rule::OwnStrike, Beat::Strike, of, maker, None, me, me);
            if self.own_swings.len() == SHOTS_KEPT {
                self.own_swings.remove(0);
            }
            self.own_swings.push((ability, until, false));
        }
    }

    /// The own body's hands this frame, as its prediction has them: its block raised (its
    /// guard's `open`), its firearm's reload begun (its gun's `reload`, timed lines; cut
    /// short, silent from there), and the newest of its ticks the zone has run (`acked`): an
    /// own blow whose window the zone has run with no word of a hit of the own hand since its
    /// strike struck nothing (its `miss`), heard a round trip after its window closed.
    pub fn own_hands(&mut self, guarding: bool, reloading: bool, acked: u32) {
        let me = self.own_id.unwrap_or(0);
        if guarding && !self.own_guarding {
            let of = self.book.guard().map_or(Of::Unknown, Of::Kit);
            self.beat(
                Rule::OwnGuard,
                Beat::Open,
                of,
                Maker::Verb(GUARD),
                None,
                me,
                me,
            );
        }
        if reloading && !self.own_reloading {
            let gun = self.shot.or(self.acted).map_or(Of::Unknown, Of::Kit);
            let maker = Maker::Verb(PROJECTILE);
            self.beat(Rule::OwnReload, Beat::Reload, gun, maker, None, me, me);
        }
        if !reloading && self.own_reloading {
            self.drop_later(me, Beat::Reload);
        }
        (self.own_guarding, self.own_reloading) = (guarding, reloading);
        let mut missed = Vec::new();
        self.own_swings.retain(|&(ability, until, hit)| {
            let run = gm_core::sim::tick_delta(acked, until) >= 0;
            if run && !hit {
                missed.push(ability);
            }
            !run
        });
        for ability in missed {
            let (of, maker) = (Of::Kit(ability), Maker::Verb(MELEE));
            self.beat(Rule::OwnMiss, Beat::Miss, of, maker, None, me, me);
        }
    }

    /// The ability (its kit's slot) of the own shot the client tick `tick` fired, while it
    /// is remembered.
    fn shot_of(&self, tick: u32) -> Option<u8> {
        self.shots
            .iter()
            .rev()
            .find(|&&(t, _)| t == tick)
            .map(|&(_, slot)| slot)
    }

    /// An own bolt's drawn flight ended on the world or on a body this frame, at `at`
    /// (FEEL.md 3.4): its impact, on a body when one stands within reach of where it ended,
    /// heard by the ability of its shot, the client tick that let it go (`fx::Shot::tick`,
    /// which `Effects::fly` hands with each end); by the last shot's when that tick is no
    /// longer remembered.
    pub fn landed(&mut self, (at, shot): (Vec3, u32)) {
        if let Some(slot) = self.shot_of(shot).or(self.shot) {
            if self.own_ends.len() == SHOTS_KEPT {
                self.own_ends.remove(0);
            }
            self.own_ends.push((at, slot));
        }
        let beat = if self.beside_a_body(at) {
            Beat::ImpactBody
        } else {
            Beat::Impact
        };
        let of = self
            .shot_of(shot)
            .or(self.shot)
            .map_or(Of::Unknown, Of::Kit);
        let maker = Maker::Verb(PROJECTILE);
        self.beat(
            Rule::OwnBoltEnd,
            beat,
            of,
            maker,
            Some(at),
            self.own_id.unwrap_or(0),
            self.own_id.unwrap_or(0),
        );
    }

    /// A blow the zone told of, shown this frame (FEEL.md 3.5). A guard of a row that names
    /// a set took it, or part of it (the word's `absorbed`): that guard's `blocked`, its lines
    /// chosen by the blow's kind, and no hit (since 2026-12-25, AP6b). Else a death blow is
    /// heard as the death and a blow all blocked not at all; a hit of a row that names a set is
    /// heard on every body it struck, every word of it (a chain's quick second cut, a Hook) but
    /// a lasting harm's pulse (`Blow::pulse`), which is heard no oftener than `HURT_GAP_SECS` a
    /// body by the zone's clock; a hit of a row heard by the verbs' sets
    /// as before: where the wire carries the struck body's health, as often. On the own body
    /// a hurt, as often; a parry of the own that met a blow clangs.
    pub fn struck(&mut self, s: Struck) {
        let own = self.own_id.unwrap_or(0);
        let (at, key, tick, by, blow) = match s {
            Struck::Body {
                id,
                by,
                at,
                tick,
                blow,
            } => (Some(at), id, tick, by, blow),
            Struck::Own { tick, by, blow } => (None, own, tick, by, blow),
            Struck::Parried => {
                let of = self.book.guard().map_or(Of::Unknown, Of::Kit);
                let maker = Maker::Verb(GUARD);
                return self.beat(Rule::WordParried, Beat::Parried, of, maker, None, own, own);
            }
        };
        // The blow's ability: the own hand's last action, another's last `acting`; a riposte
        // its parry's (`riposte_of`).
        let of = match self.riposte_of(by, tick) {
            Some(parry) => parry,
            None if self.own_id == Some(by) => self.acted.map_or(Of::Unknown, Of::Kit),
            None => self
                .seen
                .get(&by)
                .map_or(Of::Unknown, |o| Of::acting(o.acting)),
        };
        // Its striker's blow struck something: no `miss` for it.
        let newest = self.worded.entry(by).or_insert(tick);
        if gm_core::sim::tick_delta(tick, *newest) > 0 {
            *newest = tick;
        }
        if self.own_id == Some(by) {
            for swing in &mut self.own_swings {
                swing.2 = true;
            }
        }
        let guard = if key == own {
            self.book.guard().map_or(Of::Unknown, Of::Kit)
        } else {
            self.guards.get(&key).copied().unwrap_or(Of::Unknown)
        };
        if blow.absorbed > 0 && self.book.named(guard) {
            let rule = if key == own {
                Rule::WordOwnBlocked
            } else {
                Rule::WordBlocked
            };
            let kind = self.book.kind(of, self.dt);
            let maker = Maker::Verb(GUARD);
            return self.beat_of(rule, Beat::Blocked, (guard, kind), maker, at, key, key);
        }
        if blow.amount == 0 || blow.killed {
            return;
        }
        let named = key != own && self.book.named(of);
        // (A stranger's hit by a row heard by the verbs' sets is heard by its stagger, as before.)
        if key != own && !named && !blow.known {
            return;
        }
        // Every word of a row that names a set is heard but a lasting harm's pulse, which keeps
        // a body's gap (the architect's answer 7 to the Soldier's kit); a row heard by the verbs'
        // sets keeps it for every word, as before.
        let when = tick as f64 * self.dt64;
        let gapped = self
            .hit_at
            .get(&key)
            .is_some_and(|&last| when - last < secs(HURT_GAP_SECS));
        if gapped && !(named && !blow.pulse) {
            return;
        }
        if key == own {
            self.hit_at.insert(key, when);
            return self.cue(Rule::WordHurt, Cue::Hurt, None, key);
        }
        let rule = Rule::WordHit;
        // A body an area caught (a row that names a set): its `caught`, at most as many as its
        // line says, the nearest (SOUND.md 3).
        let catches = self.book.named(of) && self.book.catches(of);
        if catches || self.bursting(by) {
            // Held until its area's sample is read (a word is stamped a tick or a band before
            // its tick's sample; the own hand's comes as it comes, its area's copy a render
            // delay later): `caught_by`, or a `hit` once that time is past.
            // (It takes the body's gap when it is let go as something heard.)
            self.held_words.push((by, of, key, at, tick));
            if self.areas.contains_key(&by) {
                self.caught_by(by);
            }
            return;
        }
        // The gap is a heard hit's (review RA3, M1): a word its set plays nothing for (a Burn's
        // pulse of her Firebolt, whose set has no `hit`) leaves the body's gap as it was.
        self.gap_taken(of, Beat::Hit, key, tick);
        self.beat(rule, Beat::Hit, of, Maker::First(MELEE), at, key, by);
    }

    /// The parry a word of `by`'s hit on `tick` is the riposte of (review RA3, N1: the
    /// `parry` set's `hit` could never play, a riposte names no ability on the wire and was
    /// heard by what its parrier acted last): a parry of a row that names a set, opened at
    /// most its riposte's ticks before the word (`Book::riposte_ticks`), a far band's
    /// interval of slack for the stamp; a parrier swings nothing else so soon.
    fn riposte_of(&self, by: u32, tick: u32) -> Option<Of> {
        let (parry, opened) = if self.own_id == Some(by) {
            (Of::Kit(self.book.guard()?), self.own_parry_at?)
        } else {
            (self.book.parry(), self.seen.get(&by)?.parry_began?)
        };
        let (span, slack) = (
            self.book.riposte_ticks(parry) as i32,
            (0.1 / self.dt) as i32,
        );
        let after = gm_core::sim::tick_delta(tick, opened);
        (self.book.named(parry) && span > 0 && (-slack..=span + slack).contains(&after))
            .then_some(parry)
    }

    /// A word heard as `beat` of `of` on body `key` takes that body's gap (`HURT_GAP_SECS`),
    /// when its set plays a line for it.
    fn gap_taken(&mut self, of: Of, beat: Beat, key: u32, tick: u32) {
        if self
            .book
            .line(of, beat, Maker::First(MELEE), self.dt)
            .is_some()
        {
            self.hit_at.insert(key, tick as f64 * self.dt64);
        }
    }

    /// A body's area landed (`areas`): the words of its maker held for it, told on its own
    /// tick (within `CAUGHT_SECS` either way) on a body within its reach (`CAUGHT_REACH`), are
    /// the bodies it caught, each once. Of a bolt that bursts into it, the bolt's own hit on
    /// the body it met (the zone tells it on the same tick) is heard as its impact, none of
    /// its own: the word nearest the point it burst at (the zone's `at` of a bolt's hit is the
    /// bolt's point on the body, of an area's blow the body's middle), once (review RA3, M2:
    /// every word near the landing was taken for it, and no catch of a Fireball was heard).
    fn caught_by(&mut self, by: u32) {
        let Some(mut area) = self.areas.remove(&by) else {
            return;
        };
        let window = (CAUGHT_SECS / self.dt) as i32;
        let words = std::mem::take(&mut self.held_words);
        let near = |w: &(u32, Of, u32, Option<Vec3>, u32)| {
            w.0 == by
                && gm_core::sim::tick_delta(w.4, area.tick).abs() <= window
                && w.3
                    .is_some_and(|at| at.distance(area.pos) <= area.radius + CAUGHT_REACH)
        };
        // The bolt's own hit (the zone tells it first, then the area's blow on the same
        // body): of the words near, one at the point it burst at (a bolt's `at`), else the
        // first of a body told twice.
        let bolt = (!area.bolt_hit && self.book.bursts(area.of))
            .then(|| {
                let at_point = words.iter().position(|w| {
                    near(w) && w.3.is_some_and(|at| at.distance(area.pos) <= BOLT_POINT)
                });
                at_point.or_else(|| {
                    words.iter().enumerate().position(|(i, w)| {
                        near(w) && words[i + 1..].iter().any(|o| near(o) && o.2 == w.2)
                    })
                })
            })
            .flatten();
        let mut kept = Vec::new();
        for (i, w) in words.into_iter().enumerate() {
            if !near(&w) {
                kept.push(w);
                continue;
            }
            if Some(i) == bolt {
                area.bolt_hit = true;
                continue;
            }
            if area.caught.contains(&w.2) {
                continue;
            }
            // (Heard by the area's ability, not by what its maker acted as the word came.)
            area.caught.push(w.2);
            self.gap_taken(area.of, Beat::Caught, w.2, w.4);
            self.beat(
                Rule::WordHit,
                Beat::Caught,
                area.of,
                Maker::First(MELEE),
                w.3,
                w.2,
                by,
            );
        }
        self.held_words = kept;
        self.areas.insert(by, area);
    }

    /// The words held for an area that did not land within `CAUGHT_SECS`, or not in its reach:
    /// hits after all
    /// (of a pulse, a Burn's: P12's), heard by the row's `hit`.
    fn let_go_words(&mut self) {
        let window = (CAUGHT_SECS / self.dt) as i32;
        let newest = self.newest;
        let words = std::mem::take(&mut self.held_words);
        for w in words {
            if gm_core::sim::tick_delta(newest, w.4) > window {
                self.gap_taken(w.1, Beat::Hit, w.2, w.4);
                self.beat(
                    Rule::WordHit,
                    Beat::Hit,
                    w.1,
                    Maker::First(MELEE),
                    w.3,
                    w.2,
                    w.0,
                );
            } else {
                self.held_words.push(w);
            }
        }
    }

    /// The frame's cues, a whole frame's worth (`take_within`).
    #[cfg(test)]
    pub fn take(&mut self, listener: Vec3) -> Vec<Heard> {
        self.take_within(listener, CUES_PER_FRAME)
    }

    /// The frame's cues, no more than `room` (`CUES_PER_FRAME` less the screen's sounds that
    /// started this frame: review T5, a screen's click made a ninth): the nearest, by
    /// selection (a sort would cost the browser build kilobytes for eight picks). A set's
    /// line that says how many of it at most (`most`) keeps that many of it, the nearest, with
    /// their layers. The ones the cap cut are kept for the trace (`cut`) and counted
    /// (`capped`).
    pub fn take_within(&mut self, listener: Vec3, room: usize) -> Vec<Heard> {
        self.let_go_words();
        // Another body's casts left before they could be let go (`body_sample`): cut, unless a
        // bolt or an area of theirs, of that ability, came since the cast began.
        for (id, since, of, at) in std::mem::take(&mut self.cuts) {
            let made = self.made.get(&id).is_some_and(|&(tick, thing)| {
                gm_core::sim::tick_delta(tick, since) >= 0 && (thing == of || thing == Of::Unknown)
            });
            if !made {
                let maker = Maker::First(PROJECTILE);
                self.beat(Rule::CastCut, Beat::Cut, of, maker, Some(at), id, id);
            }
        }
        // The lines that waited for their delays and are due now join the frame's; those
        // asked this frame are due their delay after it.
        let clock = self.clock;
        let mut waiting = std::mem::take(&mut self.later);
        for w in &mut waiting {
            w.due.get_or_insert(clock + w.line.after as f64);
        }
        for w in waiting {
            if w.due.is_some_and(|due| due <= clock + 1e-9) {
                self.heard.push(w.line);
                self.heard.extend(w.layer);
                self.asked.extend(w.kept);
            } else if self.later.len() < LATER {
                self.later.push(w);
            }
        }
        let mut heard = std::mem::take(&mut self.heard);
        // A stagger beside a hit of a row's own set on the same body, in this frame, is quieter.
        let beside: Vec<u32> = heard
            .iter()
            .filter(|h| {
                h.named
                    && [Beat::Hit, Beat::Caught, Beat::Blocked]
                        .iter()
                        .any(|b| *b as u8 == h.beat)
            })
            .map(|h| h.key)
            .collect();
        for h in &mut heard {
            if h.cue == Cue::Stagger && h.beat == NO_BEAT && beside.contains(&h.key) {
                h.gain = STAGGER_BESIDE_A_HIT;
            }
        }
        let d = |h: &Heard| h.at.map_or(0.0, |p| p.distance_squared(listener));
        if heard.iter().any(|h| h.most > 0) {
            let mut keep = vec![true; heard.len()];
            for (i, h) in heard.iter().enumerate() {
                if h.most == 0 || h.layer {
                    continue;
                }
                let nearer = heard
                    .iter()
                    .enumerate()
                    .filter(|&(j, o)| {
                        !o.layer && o.group == h.group && (d(o) < d(h) || (d(o) == d(h) && j < i))
                    })
                    .count();
                if nearer >= h.most as usize {
                    keep[i] = false;
                    if heard.get(i + 1).is_some_and(|l| l.layer) {
                        keep[i + 1] = false;
                    }
                }
            }
            let mut kept = keep.into_iter();
            heard.retain(|_| kept.next().unwrap_or(true));
        }
        // A line and the layer under it go together: chosen by the line, and a layer is
        // never heard without it (review RA1, M1: the cut of eight fell between them and kept
        // the layer). A line that takes the eighth place keeps its place, not its layer.
        let mut units: Vec<(Heard, Option<Heard>)> = Vec::with_capacity(heard.len());
        for h in heard {
            match units.last_mut() {
                Some((_, under @ None)) if h.layer => *under = Some(h),
                _ if h.layer => {}
                _ => units.push((h, None)),
            }
        }
        let (mut n, mut cues) = (0, 0);
        while cues < room && n < units.len() {
            let mut nearest = n;
            for i in n + 1..units.len() {
                if d(&units[i].0) < d(&units[nearest].0) {
                    nearest = i;
                }
            }
            units.swap(n, nearest);
            cues += 1 + units[n].1.is_some() as usize;
            n += 1;
        }
        // What the cap cuts (review T5: counted nowhere): the farther units, and a layer the
        // last place left no room for.
        self.cut.clear();
        for (line, layer) in units.drain(n..) {
            self.cut.push(line);
            self.cut.extend(layer);
        }
        let mut taken = Vec::with_capacity(CUES_PER_FRAME);
        for (line, layer) in units {
            taken.push(line);
            match layer {
                Some(layer) if taken.len() < room => taken.push(layer),
                Some(layer) => self.cut.push(layer),
                None => {}
            }
        }
        self.capped += self.cut.len() as u32;
        // The voices asked for that start are kept for their stops; a stop of one that does
        // not start stops nothing.
        let starts = |v: u32| taken.iter().any(|h| h.voice == v);
        self.stopping
            .retain(|&(v, _, started)| started || starts(v));
        for k in std::mem::take(&mut self.asked) {
            if starts(k.voice) {
                if self.kept.len() == KEPT {
                    self.kept.remove(0);
                }
                self.kept.push(k);
            }
        }
        taken
    }
}

/// A gap written in seconds as the decimal it is (`0.15`, not the single nearest it), less a
/// nanosecond, against the zone's clock in doubles: a step 150 ms on and a hit 0.3 s on are
/// heard whatever the last bit of two ticks' times (review RA3, S4); no time apart of two
/// ticks at 64 Hz or 20 Hz lies within that nanosecond of a gap.
fn secs(gap: f32) -> f64 {
    (gap as f64 * 1e6).round() / 1e6 - 1e-9
}

/// A pitch of its own for a cue: within ±`vary` of 1, from whose it is and how many so far
/// (SOUND.md 3.1: a body's own sounds and today's blows and hits by 0.08).
pub fn spread(key: u32, count: u32, vary: f32) -> f32 {
    let mut h = key.wrapping_mul(0x9e37_79b9) ^ count.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    1.0 + ((h & 0xffff) as f32 / 65_535.0 - 0.5) * (2.0 * vary)
}

/// Within ±8% of 1, as every spread cue was before the sound sets (SOUND.md 3.1).
#[cfg(test)]
pub fn pitch_of(key: u32, count: u32) -> f32 {
    let mut h = key.wrapping_mul(0x9e37_79b9) ^ count.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    1.0 + ((h & 0xffff) as f32 / 65_535.0 - 0.5) * 0.16
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 64.0;

    /// A scene that hears as a client with the committed bundle does: every ability's beat by
    /// the verbs' sets (SOUND.md 2.1), the pack not known.
    fn scene() -> Scene {
        let mut s = Scene::new(DT);
        s.book = Book::shipped(None);
        s
    }

    fn body(id: u32, tick: u32, x: f32, anim: u8, on_ground: bool) -> Sample {
        Sample {
            id,
            kind: Kind::Body,
            tick,
            pos: Vec3::new(x, 0.0, 24.0),
            anim,
            on_ground,
            owner: 0,
            harmful: false,
            dir: Vec3::ZERO,
            shot: 0,
            acting: 0,
            def: 0,
            status: 0,
            radius: 0.0,
            acted: 0,
        }
    }

    fn cues(heard: &[Heard]) -> Vec<Cue> {
        heard.iter().map(|h| h.cue).collect()
    }

    fn no_world(_: Vec3, _: Vec3) -> bool {
        false
    }

    #[test]
    fn a_transition_sounds_once_from_the_samples_whatever_the_frames() {
        let mut s = scene();
        let o = Vec3::ZERO;
        s.sample(body(5, 1, 100.0, anim::IDLE, true));
        for t in 2..10 {
            s.sample(body(5, t, 100.0, anim::IDLE, true));
        }
        assert!(s.take(o).is_empty(), "a state is nothing");
        // Windup, blow, recovery: one swing, as the windup ends.
        s.sample(body(5, 10, 100.0, anim::WINDUP, true));
        s.sample(body(5, 11, 100.0, anim::WINDUP, true));
        assert!(s.take(o).is_empty());
        s.sample(body(5, 12, 100.0, anim::SWING, true));
        s.sample(body(5, 13, 100.0, anim::RECOVER, true));
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Swing]);
        assert_eq!(h[0].at, Some(Vec3::new(100.0, 0.0, 24.0)));
        // A blow too short to be sampled: windup straight to recovery is a swing too.
        s.sample(body(5, 14, 100.0, anim::WINDUP, true));
        s.sample(body(5, 15, 100.0, anim::RECOVER, true));
        assert_eq!(cues(&s.take(o)), [Cue::Swing]);
        // A windup cut short by a stagger is no swing.
        s.sample(body(5, 16, 100.0, anim::WINDUP, true));
        s.sample(body(5, 17, 100.0, anim::STAGGER, true));
        assert_eq!(cues(&s.take(o)), [Cue::Stagger]);
        for (i, (a, c)) in [
            (anim::CAST, Cue::Cast),
            (anim::DASH, Cue::Dash),
            (anim::DEAD, Cue::Death),
        ]
        .into_iter()
        .enumerate()
        {
            let t = 18 + 2 * i as u32;
            s.sample(body(5, t, 100.0, anim::IDLE, true));
            s.sample(body(5, t + 1, 100.0, a, true));
            assert_eq!(cues(&s.take(o)), [c]);
        }
        // A sample not newer than the last is not read again (a frame that fed it twice).
        s.sample(body(5, 23, 100.0, anim::IDLE, true));
        assert!(s.take(o).is_empty());
        // The windup's samples lost (or none: a weapon without one): the blow is a swing
        // from whatever came before it; its recovery alone from idle is not.
        s.sample(body(5, 24, 100.0, anim::RUN, true));
        s.sample(body(5, 25, 100.0, anim::SWING, true));
        s.sample(body(5, 26, 100.0, anim::RECOVER, true));
        s.sample(body(5, 27, 100.0, anim::IDLE, true));
        s.sample(body(5, 28, 100.0, anim::RECOVER, true));
        assert_eq!(cues(&s.take(o)), [Cue::Swing]);
        // Taking no frame between two samples loses nothing: both read in order.
        s.sample(body(5, 30, 100.0, anim::IDLE, true));
        s.sample(body(5, 31, 100.0, anim::WINDUP, true));
        s.sample(body(5, 32, 100.0, anim::SWING, true));
        s.sample(body(5, 33, 100.0, anim::WINDUP, true));
        s.sample(body(5, 34, 100.0, anim::SWING, true));
        assert_eq!(cues(&s.take(o)), [Cue::Swing, Cue::Swing]);
    }

    #[test]
    fn a_parry_that_met_a_blow_clangs_and_an_attempt_is_silent() {
        let mut s = scene();
        let o = Vec3::ZERO;
        s.sample(body(2, 1, 0.0, anim::IDLE, true));
        // Opened and closed at once by the zone: it met a blow.
        s.sample(body(2, 2, 0.0, anim::PARRY, true));
        s.sample(body(2, 5, 0.0, anim::IDLE, true));
        assert_eq!(cues(&s.take(o)), [Cue::Parry]);
        // Opened and left to run its window and recovery: nothing.
        s.sample(body(2, 10, 0.0, anim::PARRY, true));
        s.sample(body(2, 50, 0.0, anim::IDLE, true));
        assert!(s.take(o).is_empty());
    }

    #[test]
    fn steps_come_every_stride_in_any_walking_state_and_not_too_fast() {
        let mut s = scene();
        let o = Vec3::ZERO;
        // 300 units a second, sampled every tick, taken every sixteen (a frame's worth):
        // 4.69 units a tick.
        let mut steps = Vec::new();
        for t in 0..=128 {
            let a = if t % 2 == 0 { anim::RUN } else { anim::GUARD };
            s.sample(body(1, t, t as f32 * DT * 300.0, a, true));
            if t % 16 == 0 {
                steps.extend(cues(&s.take(o)));
            }
        }
        steps.extend(cues(&s.take(o)));
        assert_eq!(steps.len(), 9, "{steps:?}");
        for (i, c) in steps.iter().enumerate() {
            assert_eq!(*c, if i % 2 == 0 { Cue::StepA } else { Cue::StepB });
        }
        // Standing: nothing. In the air: nothing. Dashing: the dash, and no step.
        for t in 129..140 {
            s.sample(body(1, t, 600.0, anim::IDLE, true));
        }
        s.sample(body(1, 140, 700.0, anim::AIR, false));
        s.sample(body(1, 141, 800.0, anim::DASH, true));
        assert_eq!(cues(&s.take(o)), [Cue::Dash]);
        // Fast travel is still at most a step every 150 ms.
        let mut s = scene();
        for t in 0..=64 {
            s.sample(body(1, t, t as f32 * DT * 2000.0, anim::RUN, true));
        }
        let n = s.take(o).len();
        assert!(n <= 7, "{n} steps in a second");
        // Put somewhere else between two samples: no step for the jump.
        let mut s = scene();
        s.sample(body(1, 0, 0.0, anim::RUN, true));
        s.sample(body(1, 1, 500.0, anim::RUN, true));
        assert!(s.take(o).is_empty());
    }

    #[test]
    fn a_fall_lands_and_a_step_off_a_kerb_does_not() {
        let mut s = scene();
        let o = Vec3::ZERO;
        s.sample(body(1, 1, 0.0, anim::IDLE, true));
        // A tick off the ground on a stair's edge, no height lost: nothing.
        s.sample(body(1, 2, 0.0, anim::AIR, false));
        s.sample(body(1, 3, 0.0, anim::IDLE, true));
        assert!(s.take(o).is_empty());
        // A jump: 60 units up, back down over 40 ticks.
        s.sample(body(1, 4, 0.0, anim::AIR, false));
        let mut up = body(1, 20, 0.0, anim::AIR, false);
        up.pos.z += 60.0;
        s.sample(up);
        s.sample(body(1, 44, 0.0, anim::IDLE, true));
        assert_eq!(cues(&s.take(o)), [Cue::Land]);
        // A long drop with no height sampled on the way: time in the air lands it.
        s.sample(body(1, 50, 0.0, anim::AIR, false));
        s.sample(body(1, 70, 0.0, anim::IDLE, true));
        assert_eq!(cues(&s.take(o)), [Cue::Land]);
    }

    /// FEEL.md 3.5: a hit is the zone's word of a blow, heard as it is shown (the caller
    /// says which are heard: a body whose health the wire carries, not a death blow), no
    /// oftener than every 0.3 s a body by the words' own clock, so that a bleed told four
    /// times a second is one hit, not four; on the own body it is a hurt, and the own
    /// parry that met a blow clangs.
    /// TB-281: a body that is dead when it is first here, or when it comes back into sight
    /// (it was let go of when it left), is silent; one that dies here is heard once.
    #[test]
    fn a_body_found_dead_is_silent() {
        let mut s = scene();
        s.sample(body(9, 1, 300.0, anim::DEAD, true));
        s.sample(body(9, 2, 300.0, anim::DEAD, true));
        assert!(s.take(Vec3::ZERO).is_empty(), "found dead");
        s.sample(body(7, 2, 300.0, anim::IDLE, true));
        s.removed(7, &|_, _| false);
        s.sample(body(7, 90, 300.0, anim::DEAD, true));
        assert!(s.take(Vec3::ZERO).is_empty(), "it died out of sight");
        s.sample(body(8, 90, 300.0, anim::IDLE, true));
        for tick in 91..95 {
            s.sample(body(8, tick, 300.0, anim::DEAD, true));
        }
        assert_eq!(cues(&s.take(Vec3::ZERO)), [Cue::Death]);
    }

    #[test]
    fn a_hit_is_the_zone_s_word_shown_and_not_a_bleed_s_every_pulse() {
        let mut s = scene();
        let o = Vec3::ZERO;
        let at = Vec3::new(300.0, 0.0, 32.0);
        s.sample(body(9, 1, 300.0, anim::IDLE, true));
        s.struck(Struck::Body {
            id: 9,
            by: 5,
            at,
            tick: 2,
            blow: Blow::HIT,
        });
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Hit]);
        assert_eq!(h[0].at, Some(at), "where it landed");
        // Four pulses in a second: one more hit, not four.
        for t in 0..4 {
            s.struck(Struck::Body {
                id: 9,
                by: 5,
                at,
                tick: 3 + t * 16,
                blow: Blow::HIT,
            });
        }
        assert_eq!(cues(&s.take(o)), [Cue::Hit]);
        // Another body's is its own.
        s.struck(Struck::Body {
            id: 7,
            by: 5,
            at,
            tick: 52,
            blow: Blow::HIT,
        });
        assert_eq!(cues(&s.take(o)), [Cue::Hit]);
        // Dying is the death, from its stance, not a hit.
        s.sample(body(9, 81, 300.0, anim::DEAD, true));
        assert_eq!(cues(&s.take(o)), [Cue::Death]);
        // The own body: hurt, at the listener, and by the same clock; its parry's clang.
        let me = OwnNow {
            id: 42,
            pos: Vec3::ZERO,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        s.own(1.0, me, &[], &[]);
        s.struck(Struck::Own {
            tick: 90,
            by: 5,
            blow: Blow::HIT,
        });
        s.struck(Struck::Own {
            tick: 95,
            by: 5,
            blow: Blow::HIT,
        });
        s.struck(Struck::Parried);
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Hurt, Cue::Parry]);
        assert!(h.iter().all(|x| x.at.is_none() && x.key == 42));
    }

    #[test]
    fn projectiles_and_areas_are_heard_from_their_makers_and_where_they_land() {
        let mut s = scene();
        let o = Vec3::ZERO;
        s.sample(body(1, 1, 0.0, anim::CAST, true));
        // A bolt flying along +x from the body at the origin (its first sample already
        // ahead by the shooter's lag).
        let bolt = |tick: u32, x: f32| Sample {
            id: 90,
            kind: Kind::Projectile,
            tick,
            pos: Vec3::new(x, 0.0, 30.0),
            anim: 0,
            on_ground: false,
            owner: 1,
            harmful: true,
            dir: Vec3::X,
            shot: 0,
            acting: 0,
            def: 0,
            status: 0,
            radius: 0.0,
            acted: 0,
        };
        s.sample(bolt(2, 300.0));
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Launch]);
        assert_eq!(
            h[0].at,
            Some(Vec3::new(0.0, 0.0, 24.0)),
            "heard at the muzzle"
        );
        s.sample(bolt(3, 340.0));
        s.sample(bolt(4, 380.0));
        // Gone, with the world in its way: it hit.
        let wall = |from: Vec3, to: Vec3| from.x < 390.0 && to.x >= 390.0;
        s.removed(90, &wall);
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Impact]);
        assert_eq!(h[0].at, Some(Vec3::new(380.0, 0.0, 30.0)));
        // Gone with nothing in its way and nobody near: out of sight, silent.
        s.sample(bolt(10, 300.0));
        s.sample(bolt(11, 340.0));
        s.take(o);
        s.removed(90, &no_world);
        assert!(s.take(o).is_empty());
        // Gone beside a body: it hit the body.
        s.sample(body(7, 12, 500.0, anim::IDLE, true));
        s.sample(bolt(12, 470.0));
        s.take(o);
        s.removed(90, &no_world);
        assert_eq!(cues(&s.take(o)), [Cue::Impact]);
        // A bolt whose maker is not in sight (it came into sight): silent. One whose maker
        // is in sight but not behind it on its line (it is somebody else's, or it came
        // round a corner): silent too.
        s.sample(Sample {
            owner: 99,
            ..bolt(20, 900.0)
        });
        s.sample(Sample {
            id: 91,
            pos: Vec3::new(300.0, 400.0, 30.0),
            ..bolt(20, 300.0)
        });
        s.sample(Sample {
            id: 92,
            dir: Vec3::Y,
            ..bolt(20, 300.0)
        });
        assert!(s.take(o).is_empty());
        // The own body's bolt: the own body is not among the samples, and is always here.
        // A shot the prediction made is heard as it is let go, and the zone's copy of it
        // (named by the client tick that fired it) is not heard again (FEEL.md 3.4); a
        // shot the prediction did not make is heard when its copy comes, at the listener.
        let me = OwnNow {
            id: 42,
            pos: Vec3::new(1000.0, 0.0, 24.0),
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        s.own(0.5, me, &[(32, anim::CAST)], &[]);
        let fire = Action::Fire {
            ability: 1,
            step: 0,
            turn: (0.0, 0.0),
            kick: (0.0, 0.0),
            cone_deg: 0.0,
            headshot: 1.0,
            target: 0,
        };
        s.own(0.6, me, &[], &[(700, fire)]);
        assert_eq!(cues(&s.take(o)), [Cue::Cast], "at its release");
        s.sample(Sample {
            id: 95,
            owner: 42,
            shot: 700,
            ..bolt(21, 1900.0)
        });
        assert!(s.take(o).is_empty(), "once: not again from the zone's copy");
        s.sample(Sample {
            id: 96,
            owner: 42,
            shot: 705,
            ..bolt(21, 1900.0)
        });
        assert_eq!(
            cues(&s.take(o)),
            [Cue::Launch],
            "not predicted: heard as it comes"
        );
        // Their ends, both on a wall: the predicted shot's impact was heard where its drawn
        // flight ended (`landed`, FEEL.md 3.4), so its copy goes silently; the other one
        // lands as any bolt does.
        s.sample(Sample {
            id: 95,
            owner: 42,
            shot: 700,
            ..bolt(22, 1940.0)
        });
        s.sample(Sample {
            id: 96,
            owner: 42,
            shot: 705,
            ..bolt(22, 1940.0)
        });
        let far_wall = |from: Vec3, to: Vec3| from.x < 1960.0 && to.x >= 1960.0;
        s.removed(95, &far_wall);
        assert!(s.take(o).is_empty(), "heard where it was drawn to end");
        s.removed(96, &far_wall);
        assert_eq!(cues(&s.take(o)), [Cue::Impact]);
        s.landed((Vec3::new(1950.0, 0.0, 30.0), 700));
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Impact]);
        assert_eq!(h[0].at, Some(Vec3::new(1950.0, 0.0, 30.0)));
        // A harmful area by somebody in sight bursts; a helpful one, or a stranger's, is
        // silent.
        let area = |id: u32, owner: u32, harmful: bool| Sample {
            id,
            kind: Kind::Area,
            tick: 30,
            pos: Vec3::new(50.0, 50.0, 0.0),
            anim: 0,
            on_ground: true,
            owner,
            harmful,
            dir: Vec3::ZERO,
            shot: 0,
            acting: 0,
            def: 0,
            status: 0,
            radius: 0.0,
            acted: 0,
        };
        s.sample(area(191, 1, true));
        s.sample(area(192, 1, false));
        s.sample(area(193, 99, true));
        assert_eq!(cues(&s.take(o)), [Cue::Burst]);
    }

    #[test]
    fn the_own_body_is_heard_from_its_own_actions_and_the_zone_s_word() {
        let mut s = scene();
        let o = Vec3::ZERO;
        let me = |pos_z: f32, on_ground: bool, travel: f32| OwnNow {
            id: 1,
            pos: Vec3::new(0.0, 0.0, pos_z),
            on_ground,
            travel,
            health: 100,
            alive: true,
        };
        s.own(0.0, me(24.0, true, 0.0), &[(0, anim::IDLE)], &[]);
        assert!(s.take(o).is_empty(), "the first frame reads nothing");
        // A predicted swing is heard at its strike (FEEL.md 3.2, 3.3): on the first frame
        // whose predicted tick has reached the tick it becomes active on, the frame its
        // slash and its clip strike; not as its wind-up begins, and not again from the
        // zone's word.
        let swing = |at: u32| Action::Swing {
            ability: 1,
            step: 0,
            active_from: at,
            active_until: at + 2,
        };
        s.own(
            0.1,
            me(24.0, true, 0.0),
            &[(6, anim::WINDUP), (7, anim::SWING)],
            &[(4, swing(10))],
        );
        s.predicted(4, Some(1));
        assert!(s.take(o).is_empty(), "the wind-up is not the strike");
        s.predicted(9, Some(1));
        assert!(s.take(o).is_empty());
        // (A frame that ran past the tick hears it then.)
        s.predicted(11, Some(1));
        assert_eq!(cues(&s.take(o)), [Cue::Swing], "at the strike");
        s.predicted(12, Some(1));
        assert!(s.take(o).is_empty(), "once");
        // A blow whose script stopped running before its strike (the zone's stagger, a
        // refusal) never struck: it is not drawn, and not heard.
        s.own(0.15, me(24.0, true, 0.0), &[], &[(20, swing(30))]);
        s.predicted(25, Some(1));
        s.predicted(26, None);
        s.predicted(31, Some(1));
        assert!(s.take(o).is_empty(), "cut short: silent");
        // A shot is heard as it is let go; the zone's stagger as it comes.
        s.own(
            0.2,
            me(24.0, true, 0.0),
            &[(13, anim::RECOVER)],
            &[(
                32,
                Action::Fire {
                    ability: 2,
                    step: 0,
                    turn: (0.0, 0.0),
                    kick: (0.0, 0.0),
                    cone_deg: 0.0,
                    headshot: 1.0,
                    target: 0,
                },
            )],
        );
        assert_eq!(cues(&s.take(o)), [Cue::Cast]);
        // The zone's stagger as it comes. (Its hurt is the zone's word of the blow, heard
        // on the drawn blow: `struck`.)
        s.own(0.3, me(24.0, true, 0.0), &[(19, anim::STAGGER)], &[]);
        let h = s.take(o);
        assert_eq!(cues(&h), [Cue::Stagger]);
        assert!(h.iter().all(|x| x.at.is_none()));
        // Steps from its own travel, a stride at a time.
        for i in 0..10 {
            s.own(
                0.5 + i as f32 * 0.1,
                me(24.0, true, 30.0),
                &[(32 + i * 6, anim::RUN)],
                &[],
            );
        }
        let steps = cues(&s.take(o));
        assert_eq!(steps.len(), 4, "300 units: four strides, {steps:?}");
        // A jump lands; a kerb does not.
        s.own(2.0, me(24.0, false, 0.0), &[(128, anim::AIR)], &[]);
        s.own(2.3, me(84.0, false, 0.0), &[(147, anim::AIR)], &[]);
        s.own(2.6, me(24.0, true, 0.0), &[(166, anim::IDLE)], &[]);
        assert_eq!(cues(&s.take(o)), [Cue::Land]);
        s.own(3.0, me(24.0, false, 0.0), &[(192, anim::AIR)], &[]);
        s.own(3.05, me(24.0, true, 0.0), &[(195, anim::IDLE)], &[]);
        assert!(s.take(o).is_empty());
        // A parry window the zone closed at once is silent of itself: the parry that met a
        // blow is the zone's word of it (`Moment::Parried`), heard on the drawn blow it
        // turned (`struck`, FEEL.md 3.5); until 2026-12-24 it was heard here, a render
        // delay before that blow was drawn.
        s.own(
            3.5,
            me(24.0, true, 0.0),
            &[(224, anim::PARRY), (225, anim::IDLE)],
            &[(224, Action::ParryOpened)],
        );
        assert!(s.take(o).is_empty(), "the word, not the window");
        // Death is a death.
        let mut dead = me(24.0, true, 0.0);
        dead.alive = false;
        s.own(4.5, dead, &[(288, anim::DEAD)], &[]);
        assert_eq!(cues(&s.take(o)), [Cue::Death]);
    }

    /// Review RA1, N3 (with RAF1's ticks): the scene's times by the zone's clock hold a
    /// zone's age. Six days at 64 Hz (2^25 ticks), two words on one body 19 ticks apart
    /// (0.297 s) are one hit, and a third 0.609 s after the first is heard, as on the zone's
    /// first day; in singles the first pair was 0.3125 s apart, and heard twice.
    #[test]
    fn a_zone_days_old_spaces_its_hits_by_its_own_clock() {
        for base in [0u32, 1 << 25] {
            let mut s = scene();
            let o = Vec3::ZERO;
            let at = Vec3::new(300.0, 0.0, 32.0);
            s.sample(body(9, base + 1, 300.0, anim::IDLE, true));
            let word = |tick: u32| Struck::Body {
                id: 9,
                by: 5,
                at,
                tick,
                blow: Blow::HIT,
            };
            s.struck(word(base));
            s.struck(word(base + 19));
            assert_eq!(cues(&s.take(o)), [Cue::Hit], "base {base}: 0.297 s apart");
            s.struck(word(base + 39));
            assert_eq!(cues(&s.take(o)), [Cue::Hit], "base {base}: 0.3125 s on");
        }
    }

    /// The director, 2027-01-02: "when I first enter town I hear weird sounds, especially
    /// when I travel to town". The zone puts a body 16 units over the ground; at the town's 20
    /// Hz that drop took over 0.15 s, so every travel there ended in the own landing at the
    /// listener, at full gain in both ears. The places and times are a travel's as the client
    /// traced it (quiet + 0.05 s: 62 units up; + 0.23 s: down).
    #[test]
    fn a_body_the_zone_puts_down_does_not_land_and_its_own_jump_does() {
        let o = Vec3::ZERO;
        let me = |z: f32, on_ground: bool| OwnNow {
            id: 1,
            pos: Vec3::new(0.0, 0.0, z),
            on_ground,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        let drop = |s: &mut Scene, t: f32, from: f32| {
            s.placed();
            for (after, z, ground) in [
                (0.05, from, false),
                (0.15, 30.0, false),
                (0.24, 24.0, true),
                (0.30, 24.0, true),
            ] {
                s.own(t + after, me(z, ground), &[], &[]);
            }
            cues(&s.take(o))
        };
        let mut s = scene();
        assert_eq!(drop(&mut s, 0.0, 40.0), [], "a travel");
        // A jump of its own, half a second long, lands as ever.
        for (t, z, ground) in [(1.0, 50.0, false), (1.3, 60.0, false), (1.5, 24.0, true)] {
            s.own(t, me(z, ground), &[], &[]);
        }
        assert_eq!(cues(&s.take(o)), [Cue::Land]);
        assert_eq!(drop(&mut s, 5.0, 40.0), [], "a respawn");
        // Said to stand for the frames before its first tick, on a travel and on a respawn.
        for fresh in [true, false] {
            if fresh {
                s.clear();
            }
            let t = if fresh { 6.0 } else { 7.0 };
            s.placed();
            for (after, z, ground) in [
                (0.00, 40.0, true),
                (0.02, 40.0, true),
                (0.04, 40.0, true),
                (0.06, 39.0, false),
                (0.25, 24.0, true),
            ] {
                s.own(t + after, me(z, ground), &[], &[]);
            }
            assert_eq!(cues(&s.take(o)), [], "fresh: {fresh}");
        }
        // Put down on the ground itself, then a jump.
        s.placed();
        s.own(7.8, me(24.0, true), &[], &[]);
        s.own(8.0, me(24.0, true), &[], &[]);
        s.own(8.1, me(50.0, false), &[], &[]);
        s.own(8.5, me(24.0, true), &[], &[]);
        assert_eq!(cues(&s.take(o)), [Cue::Land]);
        // Put down high over the ground: a fall.
        assert_eq!(drop(&mut s, 10.0, 24.0 + FALL_UNITS), [Cue::Land]);
    }

    #[test]
    fn a_crowd_is_cut_to_the_nearest_and_a_clear_forgets() {
        let mut s = scene();
        let o = Vec3::ZERO;
        for i in 1..=20 {
            s.sample(body(i, 1, i as f32 * 50.0, anim::IDLE, true));
        }
        for i in 1..=20 {
            s.sample(body(i, 2, i as f32 * 50.0, anim::STAGGER, true));
        }
        let h = s.take(o);
        assert_eq!(h.len(), CUES_PER_FRAME);
        assert!(h.iter().all(|x| x.cue == Cue::Stagger && x.key <= 8));
        s.clear();
        for i in 1..=20 {
            s.sample(body(i, 3, i as f32 * 50.0, anim::IDLE, true));
        }
        assert!(s.take(o).is_empty(), "nothing read across a clear");
    }

    #[test]
    fn a_pitch_varies_a_little_and_is_the_same_for_the_same_key() {
        for key in [1u32, 7, 500, 70_000] {
            for count in 0..20 {
                let p = pitch_of(key, count);
                assert!((0.92..=1.08).contains(&p), "{p}");
                assert_eq!(p, pitch_of(key, count));
            }
        }
        let spread_of: Vec<f32> = (0..20).map(|c| pitch_of(3, c)).collect();
        assert!(spread_of.iter().any(|p| *p > 1.03) && spread_of.iter().any(|p| *p < 0.97));
        // A set's spread at 0.08 is the 8% every spread cue had before the sets, to the bit.
        for key in 0..300u32 {
            for count in 0..40u32 {
                let (k, c) = (key.wrapping_mul(7919), count.wrapping_mul(104_729));
                assert_eq!(spread(k, c, 0.08).to_bits(), pitch_of(k, c).to_bits());
            }
        }
    }
}
