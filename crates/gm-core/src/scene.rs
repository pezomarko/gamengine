//! Scenes (docs/SCENES.md): a short staged moment the zone plays. A row of the scene table
//! ([`SceneDef`]: marks, the eye's stands, a timeline of beats), what a zone says when it
//! begins one ([`Start`]), and the arithmetic the zone's runner, the client's player, the
//! bench and the checks must agree on: the anchor's frame, the cast's seats, a role's
//! stance at a time, a point of a beat, the eye's choice of a stand, the dark and the bars.
//!
//! Nothing here plays a scene. The runner is `gm-server/src/zone/scenes.rs`, the player
//! `gm-client/src/scene/`.

use glam::Vec3;

use crate::movement::yaw_vectors;
use crate::sim::{anim, yaw_toward};
use crate::tick::{Tick, TickRate};
use crate::trace::Hull;
use crate::vocab::EntityId;

mod eye;
mod rules;
#[cfg(test)]
mod tests;

pub use eye::{Eye, LEAST, stand};
pub use rules::faults;

/// The players a scene seats at most (a party's size, `gm-hub`'s `PARTY_MAX`), and the
/// companions behind each (a squad's).
pub const MAX_PLAYERS: usize = 5;
pub const SQUAD: usize = 3;
/// The most marks a set has: one for every body a scene can seat.
pub const MAX_MARKS: usize = MAX_PLAYERS * (1 + SQUAD);
/// The longest a row may last, in seconds: nobody is held for longer.
pub const MAX_LASTS: f32 = 12.0;
/// Two places of one set are at least this far apart along one of the frame's two axes:
/// a body's box is this wide, and boxes that touch do not stand in each other.
pub const APART: f32 = 32.0;
/// A mark is on the anchor's floor or within this much of it: no ledge, no stair.
pub const FLOOR: f32 = 24.0;
/// A body that kept its own place is not drawn for the watchers within this far of the
/// anchor.
pub const KEPT_NEAR: f32 = 150.0;
/// The mark of a seat whose body kept its own place: no mark was left for it.
pub const NO_MARK: u8 = u8::MAX;
/// The most beats, points and named sets a row holds.
pub const MAX_BEATS: usize = 48;
pub const MAX_POINTS: usize = 8;
pub const MAX_SETS: usize = 4;
/// What a starter may hand a scene: so many words, each so long.
pub const MAX_WORDS: usize = 3;
pub const MAX_WORD_BYTES: usize = 48;
/// A room for an anchor that stands in no area: so far round it.
pub const OPEN_ROOM: f32 = 512.0;
/// The hands of a body are this far over its origin, its head this far.
const HANDS: f32 = 2.0;
const HEAD: f32 = 32.0;

/// What a scene's anchor is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum About {
    /// A `gm_fixture` of the map: its origin, yaw and scale.
    #[default]
    Fixture,
    /// A thing of the map that a point stands before (an altar's stone and its
    /// `gm_altar`): the frame is at the thing and looks to the point, its front.
    Post,
    /// Somebody: his feet and his facing. He is held and posed as the cast is.
    Body,
    /// A `gm_scene` point of the map, by key.
    Point,
}

/// Who is in a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum CastRule {
    /// The trigger and the members of his party.
    #[default]
    Party,
    /// The trigger.
    Alone,
}

/// Whether a scene stages its cast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Stage {
    /// The cast is held and put on the marks.
    #[default]
    Marks,
    /// Nobody is held, moved or posed, and the anchor is not busy: pictures for whoever
    /// the cast's rule names, where they stand (somebody who speaks to one in a crowd).
    None,
}

/// What a watcher is shown of the bodies that are not in the cast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Others {
    /// Not drawn while he watches: other parties' players and companions, the dead,
    /// creatures' bodies in the room. Living creatures stay as they are.
    #[default]
    Hidden,
    /// Drawn as they are: a scene before a crowd.
    Shown,
}

/// What a scene does with the companions of its players.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Squads {
    /// In the cast: held, and seated behind their commander.
    #[default]
    Seated,
    /// Not in the cast: they stand where they stand.
    Stay,
}

/// The bodies a beat names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Role {
    /// The trigger: mark 0.
    #[default]
    Opener,
    /// The other players.
    Others,
    /// Every companion.
    Squads,
    All,
    /// The body a scene `about = "body"` is about.
    Anchor,
}

/// What a body of the cast is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Part {
    /// The trigger.
    #[default]
    Opener,
    /// Another player.
    Player,
    Companion,
}

impl Role {
    /// Whether the role names a body of the cast. (`Anchor` names none of it.)
    pub fn holds(self, part: Part) -> bool {
        match self {
            Role::Opener => part == Part::Opener,
            Role::Others => part == Part::Player,
            Role::Squads => part == Part::Companion,
            Role::All => true,
            Role::Anchor => false,
        }
    }
}

/// The way a body on a mark faces.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Face {
    /// The anchor.
    Anchor,
    /// The frame's +X: at a door, the way on.
    On,
    /// So many degrees from the frame's +X.
    Degrees(f32),
}

/// A player's place in the anchor's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Mark {
    pub at: [f32; 2],
    pub face: Face,
}

/// The places of a row: the row's own (its name is empty) or a named set for an anchor
/// with little room.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct MarkSet {
    pub name: String,
    /// The trigger's first; then the other players'; what is left is for companions.
    pub marks: Vec<Mark>,
    /// Where a commander's companions stand when no mark is left for them, in HIS frame:
    /// x ahead of him, y to his left. Up to three; with none such a companion keeps his
    /// place.
    pub squad: Vec<[f32; 2]>,
}

/// One end of a place a beat names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Spot {
    /// The anchor's origin.
    #[default]
    Anchor,
    /// A named point of the anchor fixture's model (`keyhole`, `inside`).
    Of(String),
    /// The middle of the role's first body, its hands, its head.
    Body(Role),
    Hands(Role),
    Head(Role),
    /// A point of the row's own, by its place in [`SceneDef::points`].
    Named(u8),
}

/// A place a beat names: a spot, or so far along the line from one to another.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Place {
    pub a: Spot,
    pub b: Spot,
    /// 0: `a` itself.
    pub share: f32,
}

impl Place {
    pub fn at(a: Spot) -> Place {
        Place {
            a,
            b: Spot::Anchor,
            share: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Ease {
    Linear,
    #[default]
    Smooth,
    Out,
    /// A little past, and back.
    Back,
}

impl Ease {
    /// From 0 to 1 over `x` from 0 to 1.
    pub fn at(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Ease::Linear => x,
            Ease::Smooth => x * x * (3.0 - 2.0 * x),
            Ease::Out => 1.0 - (1.0 - x) * (1.0 - x),
            Ease::Back => {
                let k = 1.70158;
                1.0 + (k + 1.0) * (x - 1.0).powi(3) + k * (x - 1.0).powi(2)
            }
        }
    }

    pub fn from_u8(v: u8) -> Ease {
        match v {
            0 => Ease::Linear,
            2 => Ease::Out,
            3 => Ease::Back,
            _ => Ease::Smooth,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum FxKind {
    /// A light standing at a place.
    #[default]
    Glow,
    /// Threads of light from a place to a place.
    Sparks,
    /// The map's flames near the anchor rise.
    Fires,
    /// A round flash at a place.
    Flash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Ink {
    /// The opener's first element; candle light for a build without one.
    Element,
    #[default]
    Gold,
    Pale,
    /// The colour the starter hands the scene with its thing (a key's own); gold without.
    Given,
    Rgb([f32; 3]),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum WordStyle {
    /// Large and alone, as a Signature is named.
    Name,
    #[default]
    Line,
    /// A line with the anchor body's name before it.
    Says,
}

/// The eye of a scene from one beat to the next cut.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Shot {
    /// The stands to try, best first: degrees round the look point from straight behind
    /// `behind`, and the height over the anchor's floor.
    pub stands: Vec<[f32; 2]>,
    pub look: Place,
    /// What a stand must see beside the body it stands behind.
    pub see: Vec<Place>,
    /// The body it stands behind: the eye must see him, and nobody stands in its line
    /// to his head.
    pub behind: Role,
    /// The way a stand's turn is counted from, as seen from the look point: degrees
    /// from the frame's +X (0: before a chest; 180: behind a party at a door).
    pub back: f32,
    /// How far off the look point, and the share of that left at the end.
    pub off: f32,
    pub draw: f32,
    pub zoom: [f32; 2],
    pub secs: f32,
    /// Where no stand is clear the watcher may keep his own eyes (else the map's check
    /// refuses such an anchor).
    pub own_eyes: bool,
}

/// A model in the air.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Thing {
    /// A key of `assets/fixtures/models.toml`; empty: the model the starter names.
    pub model: String,
    pub from: Place,
    pub to: Place,
    pub secs: f32,
    /// How high over the straight line, in the middle of the way.
    pub arc: f32,
    /// Degrees its +X is raised from level, at the beat's start and at its end (90: a key
    /// upright, the bit down).
    pub up: [f32; 2],
    /// Degrees a second about the world's up, and degrees about its own +X over the beat.
    pub spin: f32,
    pub roll: f32,
    pub size: [f32; 2],
    /// It stays where it came to; else it is gone when the beat is over.
    pub stays: bool,
}

/// An effect.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Fx {
    pub kind: FxKind,
    /// Where it stands (`glow`, `flash`), or where it comes from (`sparks`).
    pub at: Place,
    /// Where `sparks` go.
    pub to: Place,
    pub ink: Ink,
    pub size: f32,
    pub secs: f32,
    /// How long it takes to come and to go.
    pub rise: f32,
    pub fall: f32,
    /// `sparks`: how many threads, and one thread's flight.
    pub count: u8,
    pub each: f32,
}

/// What a beat does. Ten kinds, and no others (docs/SCENES.md 3.3).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum BeatKind {
    /// The zone's: the role's bodies take a stance (`gm_core::sim::anim`) for `secs`
    /// (0: until another pose). `clip`, a clip of the bundle by key laid over it, is the
    /// picture's.
    Pose {
        who: Role,
        stance: u8,
        clip: String,
        secs: f32,
    },
    /// The zone's: the role's bodies turn to a place; `on`: to the frame's +X.
    Face {
        who: Role,
        to: Place,
        on: bool,
    },
    /// The zone's: the anchor fixture goes to a state of its kind, its parts moving
    /// there over `secs`.
    State {
        state: String,
        secs: f32,
        ease: Ease,
    },
    /// The zone's, and the cast's clients': what the scene gives is given, and shown.
    Gift,
    Shot(Shot),
    Thing(Thing),
    Fx(Fx),
    /// A sound cue by name (`gm_model::sound::Cue::named`), from a place.
    Cue {
        cue: String,
        from: Place,
    },
    /// A sentence of the words table by key. `high`: where its line stands, as a share of
    /// the screen's height from the top (`WORDS_HIGH` where the row says nothing: where a
    /// Signature is named; a door's name stands over its open mouth, not across the backs
    /// of the party before it).
    Words {
        key: String,
        style: WordStyle,
        secs: f32,
        high: f32,
    },
    /// A dip to black and back.
    Dark {
        secs: f32,
    },
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Beat {
    /// Seconds from the staging.
    pub at: f32,
    pub kind: BeatKind,
}

impl Beat {
    /// A beat of the zone's: it changes the world, and fires exactly once whatever ends
    /// the scene. The others are pictures.
    pub fn zones(&self) -> bool {
        matches!(
            self.kind,
            BeatKind::Pose { .. } | BeatKind::Face { .. } | BeatKind::State { .. } | BeatKind::Gift
        )
    }

    /// How long it runs from `at`; 0 for one that is a moment.
    pub fn secs(&self) -> f32 {
        match &self.kind {
            BeatKind::Pose { secs, .. }
            | BeatKind::State { secs, .. }
            | BeatKind::Words { secs, .. }
            | BeatKind::Dark { secs } => *secs,
            BeatKind::Shot(s) => s.secs,
            BeatKind::Thing(t) => t.secs,
            BeatKind::Fx(f) => f.secs,
            BeatKind::Face { .. } | BeatKind::Gift | BeatKind::Cue { .. } => 0.0,
        }
    }
}

/// A row of the scene table (`assets/content/scenes.toml`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct SceneDef {
    pub key: String,
    pub about: About,
    pub cast: CastRule,
    pub squads: Squads,
    pub stage: Stage,
    pub others: Others,
    /// Only who stands within so many units of the anchor is in the cast, beside being
    /// in its room; 0: the room alone.
    pub within: f32,
    /// The body a scene is about stays held so long after it is over: a boss who has
    /// spoken does not strike into the closing dark.
    pub anchor_after: f32,
    /// Its length from the staging, in seconds: the longest it can be.
    pub lasts: f32,
    /// The dark comes down for this long before the cast is put on the marks.
    pub lead: f32,
    /// The dark lifts over the first, and comes down over the last, so many seconds.
    pub opens: f32,
    pub closes: f32,
    /// It begins only if nobody of the cast dealt or took a blow within so many seconds.
    pub calm: f32,
    /// Leaving the watching is not offered before so many seconds from the call.
    pub leave_from: f32,
    /// The two black bars, and how long they take to come.
    pub bars: bool,
    pub bars_secs: f32,
    /// The row played instead for a trigger who has had this one in this visit.
    pub again: Option<u16>,
    /// The row's own places first, then its named sets.
    pub sets: Vec<MarkSet>,
    /// Named places of the row's own, in the anchor's frame.
    pub points: Vec<(String, [f32; 3])>,
    /// By `at`.
    pub beats: Vec<Beat>,
}

impl Default for SceneDef {
    fn default() -> SceneDef {
        SceneDef {
            key: String::new(),
            about: About::Fixture,
            cast: CastRule::Party,
            squads: Squads::Seated,
            stage: Stage::Marks,
            others: Others::Hidden,
            within: 0.0,
            anchor_after: 0.5,
            lasts: 3.0,
            lead: 0.25,
            opens: 0.22,
            closes: 0.22,
            calm: 2.0,
            leave_from: 0.6,
            bars: true,
            bars_secs: 0.35,
            again: None,
            sets: vec![MarkSet::default()],
            points: Vec::new(),
            beats: Vec::new(),
        }
    }
}

/// The anchor's frame in the world: x ahead of the anchor's front, y to its left, z up,
/// times the scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Frame {
    /// On the floor.
    pub origin: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
}

/// Where a scene's words stand when its row does not say: at this share of the screen's
/// height, under the middle of the picture (the rite's name, since the act).
pub const WORDS_HIGH: f32 = 0.73;
/// And the shares a row may ask for: clear of the two bars.
pub const WORDS_HIGH_LIMITS: (f32, f32) = (0.14, 0.8);

/// An altar's stone is this near the map's point of it (`gm_altar`, where one stands to use
/// it), along the ground.
pub const STONE_NEAR: f32 = 96.0;

/// The stone of the altar whose point is `point`, among the map's stones (its `altar*`
/// props): the nearest within `STONE_NEAR`. The zone, the bench and the maps' check ask
/// this one function, so that the three agree on which way an altar faces.
pub fn stone_at(point: Vec3, stones: impl Iterator<Item = Vec3>) -> Option<Vec3> {
    let far = |at: &Vec3| (*at - point).truncate().length();
    stones
        .filter(|at| far(at) <= STONE_NEAR)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

impl Frame {
    pub fn new(origin: Vec3, yaw: f32, scale: f32) -> Frame {
        Frame {
            origin: origin.into(),
            yaw,
            scale,
        }
    }

    /// The frame of a thing a point stands before (an altar's stone, the `gm_altar` where
    /// one stands to use it): at the thing, on the point's floor, looking to the point.
    pub fn of_post(thing: Vec3, front: Vec3) -> Frame {
        let flat = (front - thing).truncate();
        let yaw = if flat.length_squared() < 1.0 {
            0.0
        } else {
            yaw_toward(thing, front)
        };
        Frame::new(Vec3::new(thing.x, thing.y, front.z), yaw, 1.0)
    }

    pub fn origin(&self) -> Vec3 {
        Vec3::from(self.origin)
    }

    /// A place of the frame, in the world.
    pub fn at(&self, p: [f32; 3]) -> Vec3 {
        let (ahead, right) = yaw_vectors(self.yaw);
        self.origin() + (ahead * p[0] - right * p[1] + Vec3::Z * p[2]) * self.scale
    }
}

/// A body of the cast on its place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Seat {
    pub id: EntityId,
    pub part: Part,
    /// The mark it stands on, or behind: the trigger's is 0.
    pub mark: u8,
    /// 0: on the mark; 1 to 3: a companion on a squad place behind his commander's mark.
    pub slot: u8,
    /// Where the zone put it (the body's origin), and its facing.
    pub at: [f32; 3],
    pub yaw: f32,
}

/// What a zone says when a scene begins: everything a player needs beside the row.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Start {
    /// The zone's running number.
    pub id: u16,
    /// The row, by its place in the pack's scenes (the `again` row, when that is played),
    /// and the set of its marks.
    pub row: u16,
    pub set: u8,
    /// The server tick of the staging: second 0.
    pub t0: Tick,
    pub frame: Frame,
    /// The anchor fixture, by its place among the map's.
    pub fixture: Option<u8>,
    /// The anchor body (`about = "body"`).
    pub body: Option<EntityId>,
    pub cast: Vec<Seat>,
    /// What fills `{0}`, `{1}` of the row's sentences.
    pub words: Vec<String>,
    /// The model a `thing` without one shows; empty: none.
    pub thing: String,
    /// The opener's first element (`gm_core::vocab::Element` as a number), or 255.
    pub ink: u8,
    /// The colour of an `ink = "given"`.
    pub given: Option<[f32; 3]>,
}

/// Why a scene is over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Ending {
    /// Its time was up.
    #[default]
    Done,
    /// Nobody watched any more.
    AllLeft,
    /// Something would have hurt the cast, or a fight came into the room.
    Danger,
    /// The zone ended it.
    Cut,
    /// Nobody of the cast was left.
    Empty,
}

/// A body of a cast, what it is of it, and the mark and slot it is given: none for one who
/// keeps his own place.
pub type Seated = (EntityId, Part, Option<(u8, u8)>);

/// Who of a cast stands where: `players` are the trigger first, then the others, each
/// with his companions in his squad's order (none where the row's squads stay). The marks
/// go to the players, then to companions, the trigger's first, commander by commander; a
/// companion no mark is left for stands on a squad place behind his commander's mark.
/// `free(mark, slot)` says whether a place can be stood on here and now (a mark in a wall
/// at this anchor, a place a stranger stands on, are passed over). Whoever is left
/// without a place is not seated (`None`): he keeps his own.
pub fn seating(
    set: &MarkSet,
    players: &[(EntityId, Vec<EntityId>)],
    free: &dyn Fn(u8, u8) -> bool,
) -> Vec<Seated> {
    let mut marks = (0..set.marks.len() as u8).filter(|m| free(*m, 0));
    let mut out = Vec::new();
    let mut on: Vec<Option<u8>> = Vec::new();
    for (n, (id, _)) in players.iter().enumerate() {
        let part = if n == 0 { Part::Opener } else { Part::Player };
        let mark = marks.next();
        on.push(mark);
        out.push((*id, part, mark.map(|m| (m, 0))));
    }
    let behind = set.squad.len().min(SQUAD) as u8;
    for (n, (_, squad)) in players.iter().enumerate() {
        let mut places = (1..=behind).filter_map(|slot| {
            let mark = on[n]?;
            free(mark, slot).then_some((mark, slot))
        });
        for id in squad {
            let seat = marks.next().map(|m| (m, 0)).or_else(|| places.next());
            out.push((*id, Part::Companion, seat));
        }
    }
    out
}

/// `secs` in ticks: the first tick at or after it.
pub fn ticks(secs: f32, rate: TickRate) -> u32 {
    (secs.max(0.0) * rate.hz() as f32 - 1e-3).ceil().max(0.0) as u32
}

impl SceneDef {
    /// The set of marks called `name`, and its number; the row's own for a name it does
    /// not have.
    pub fn set(&self, name: &str) -> (u8, &MarkSet) {
        let n = self.sets.iter().position(|s| s.name == name).unwrap_or(0);
        (n as u8, self.set_at(n as u8))
    }

    /// The set a zone named; the row's own for a number it does not have.
    pub fn set_at(&self, n: u8) -> &MarkSet {
        static NONE: MarkSet = MarkSet {
            name: String::new(),
            marks: Vec::new(),
            squad: Vec::new(),
        };
        self.sets
            .get(n as usize)
            .or(self.sets.first())
            .unwrap_or(&NONE)
    }

    /// Where the body on `mark` and `slot` stands in the world, at the frame's own
    /// height, and how it faces. `None`: the set has no such mark.
    pub fn seat(&self, set: &MarkSet, frame: &Frame, mark: u8, slot: u8) -> Option<(Vec3, f32)> {
        let m = set.marks.get(mark as usize)?;
        let at = frame.at([m.at[0], m.at[1], 0.0]);
        let yaw = match m.face {
            Face::Anchor => yaw_toward(at, frame.origin()),
            Face::On => frame.yaw,
            Face::Degrees(d) => frame.yaw + d,
        };
        if slot == 0 {
            return Some((at, yaw));
        }
        let off = set.squad.get(slot as usize - 1)?;
        let (ahead, right) = yaw_vectors(yaw);
        Some((at + (ahead * off[0] - right * off[1]) * frame.scale, yaw))
    }

    /// The stance of a body of the cast `t` seconds in: the last pose that names it and
    /// has not run out; standing otherwise, and before and after the scene.
    pub fn stance(&self, part: Part, t: f32) -> u8 {
        self.stance_where(t, |who| who.holds(part))
    }

    /// The same for the body a scene is about.
    pub fn stance_of_anchor(&self, t: f32) -> u8 {
        self.stance_where(t, |who| matches!(who, Role::Anchor | Role::All))
    }

    fn stance_where(&self, t: f32, named: impl Fn(Role) -> bool) -> u8 {
        if !(0.0..self.lasts).contains(&t) {
            return anim::IDLE;
        }
        let mut stance = anim::IDLE;
        for b in self.beats.iter().take_while(|b| b.at <= t) {
            if let BeatKind::Pose {
                who,
                stance: s,
                secs,
                ..
            } = &b.kind
                && named(*who)
            {
                stance = if *secs > 0.0 && t >= b.at + secs {
                    anim::IDLE
                } else {
                    *s
                };
            }
        }
        stance
    }

    /// Where a body of the cast is and how it faces `t` seconds in: THE one function
    /// every placement is read through, in the zone and in every client. In this wave a
    /// body stands on its seat and turns where a `face` beat turns its role; a later beat
    /// that walks it changes this function and no caller.
    pub fn place_at(
        &self,
        start: &Start,
        seat: &Seat,
        t: f32,
        of: &dyn Fn(&str) -> Option<[f32; 3]>,
    ) -> (Vec3, f32) {
        let at = Vec3::from(seat.at);
        let mut yaw = seat.yaw;
        for b in self.beats.iter().take_while(|b| b.at <= t) {
            if let BeatKind::Face { who, to, on } = &b.kind
                && who.holds(seat.part)
            {
                yaw = if *on {
                    start.frame.yaw
                } else {
                    let to = self.place(start, to, of);
                    if (to - at).truncate().length_squared() < 1.0 {
                        yaw
                    } else {
                        yaw_toward(at, to)
                    }
                };
            }
        }
        (at, yaw)
    }

    /// The zone's beats, with their places in the row, in the order they fire.
    pub fn zone_beats(&self) -> impl Iterator<Item = (usize, &Beat)> {
        self.beats.iter().enumerate().filter(|(_, b)| b.zones())
    }

    /// Where a place of a beat is in the world. `of` gives a named point of the anchor
    /// fixture's model, in the anchor's frame; a point it does not know is the anchor.
    pub fn place(
        &self,
        start: &Start,
        place: &Place,
        of: &dyn Fn(&str) -> Option<[f32; 3]>,
    ) -> Vec3 {
        let a = self.spot(start, &place.a, of);
        if place.share == 0.0 {
            return a;
        }
        a.lerp(self.spot(start, &place.b, of), place.share)
    }

    fn spot(&self, start: &Start, spot: &Spot, of: &dyn Fn(&str) -> Option<[f32; 3]>) -> Vec3 {
        let frame = &start.frame;
        let body = |role: Role, up: f32| {
            let seat = start.cast.iter().find(|s| role.holds(s.part));
            let feet_up = -Hull::Player.mins().z;
            let at = match (role, seat) {
                (Role::Anchor, _) | (_, None) => frame.origin() + Vec3::Z * feet_up,
                (_, Some(seat)) => Vec3::from(seat.at),
            };
            at + Vec3::Z * up
        };
        match spot {
            Spot::Anchor => frame.origin(),
            Spot::Of(name) => of(name).map_or(frame.origin(), |p| frame.at(p)),
            Spot::Body(role) => body(*role, 0.0),
            Spot::Hands(role) => body(*role, HANDS),
            Spot::Head(role) => body(*role, HEAD),
            Spot::Named(n) => self
                .points
                .get(*n as usize)
                .map_or(frame.origin(), |(_, p)| frame.at(*p)),
        }
    }

    /// How dark the whole frame is `t` seconds in (the lead is before 0), 0 to 1: the
    /// staging and the cut back to the watcher's own eye are made in the dark, and so is
    /// whatever a `dark` beat hides.
    pub fn dark(&self, t: f32) -> f32 {
        let down = 1.0 + t / self.lead.max(0.01);
        let up = 1.0 - t / self.opens.max(0.01);
        let lead = if t < 0.0 { down } else { up };
        let end = 1.0 - (self.lasts - t) / self.closes.max(0.01);
        let dips = self.beats.iter().filter_map(|b| match b.kind {
            BeatKind::Dark { secs } => {
                Some(1.0 - ((t - b.at) / (secs * 0.5).max(0.01) - 1.0).abs())
            }
            _ => None,
        });
        dips.fold(lead.max(end), f32::max).clamp(0.0, 1.0)
    }

    /// How far in the bars are, 0 to 1: they come from the staging on, while the dark
    /// lifts (in the lead the dark comes down over the HUD's own picture).
    pub fn bars_in(&self, t: f32) -> f32 {
        if !self.bars {
            return 0.0;
        }
        Ease::Smooth.at(t / self.bars_secs.max(0.01))
    }

    /// The eye of a shot here: the first of its stands that sees the scene (see
    /// [`stand`]), or none. `bodies` are the middles of every living body the caller
    /// knows of, the cast's and anybody else's; the one the shot stands behind is left
    /// out of them here. `of` gives the anchor fixture's named points. One function for
    /// the client's player, the bench and the map's check.
    pub fn eye(
        &self,
        start: &Start,
        shot: &Shot,
        world: &dyn crate::trace::CollisionWorld,
        bodies: &[Vec3],
        of: &dyn Fn(&str) -> Option<[f32; 3]>,
    ) -> Option<Eye> {
        let look = self.place(start, &shot.look, of);
        let behind = self.place(start, &Place::at(Spot::Body(shot.behind)), of);
        let see: Vec<Vec3> = shot.see.iter().map(|p| self.place(start, p, of)).collect();
        let others: Vec<Vec3> = bodies
            .iter()
            .copied()
            .filter(|b| (*b - behind).length() > 1.0)
            .collect();
        let back = start.frame.yaw + shot.back;
        let floor = start.frame.origin[2];
        stand(world, shot, (look, behind, back), floor, &see, &others)
    }

    /// The shot that runs `t` seconds in, with its place in the row.
    pub fn shot_at(&self, t: f32) -> Option<(usize, f32, &Shot)> {
        let mut shots = self
            .beats
            .iter()
            .enumerate()
            .filter_map(|(n, b)| match &b.kind {
                BeatKind::Shot(s) if b.at <= t.max(0.0) => Some((n, b.at, s)),
                _ => None,
            });
        shots.next_back()
    }
}
