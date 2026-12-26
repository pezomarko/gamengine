//! Fixtures (START.md 5, "Doors"): the things of a map that have a state and parts that
//! move, a door or a chest. Pure: what a kind is (content), where the fixtures of a map
//! stand, what state each is in and since when, and the boxes that are solid for it.
//!
//! - **One wall, asked by everybody.** [`FixtureWorld`] is a [`CollisionWorld`] over the
//!   map's own and the fixtures' solid boxes. The zone gives it to every mover, bolt, blow,
//!   sight line and mind; a client builds the same from what the zone told it and gives it
//!   to its prediction and its camera. So a shut door stops whatever a wall stops, and the
//!   two sides agree to the bit.
//! - **A state carries its motion.** [`Now`] is a state, the tick it was set at and how
//!   long its parts take to get there. A door is a wall until that motion is over; then it
//!   is none, for everybody. Nothing here knows who may press `E` or what a chest holds:
//!   those are the zone's (`gm-server/src/zone/fixtures.rs`).
//! - **A frame.** A fixture's own space is its origin, turned about Z by its yaw and
//!   scaled: +X the way on for a door (its party stands at -X), a chest's front.

use glam::Vec3;

use crate::collide::{Aabb, nearer, sweep_box, sweep_ward};
use crate::sim::tick_delta;
use crate::tick::Tick;
use crate::trace::{CollisionWorld, Hull, Trace};

/// The most fixtures a map may place: a fixture is a bit of a `u32`.
pub const MAX_FIXTURES: usize = 32;

/// How thick the wall of a shut door is, about the plane of its sill.
pub const DOOR_THICK: f32 = 16.0;

/// How far over or under the fixture's own floor the feet of whoever presses `E` may be.
pub const REACH_UP: f32 = 40.0;
/// How far a planned way keeps from what is solid of a fixture ([`Fixtures::solids_ways`]).
pub const WAY_CLEAR: f32 = 12.0;

/// What a kind of fixture is. The rules of `E` go by it, and so do its states, which are
/// numbers on the wire in this order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum FixtureIs {
    /// `shut`, `open`.
    #[default]
    Door,
    /// `guarded` (its room's fight is not won), `ready`, `open`.
    Chest,
}

/// A door's states.
pub mod door {
    pub const SHUT: u8 = 0;
    pub const OPEN: u8 = 1;
}

/// A chest's states.
pub mod chest {
    pub const GUARDED: u8 = 0;
    pub const READY: u8 = 1;
    pub const OPEN: u8 = 2;
}

impl FixtureIs {
    /// Its states' names, by their number.
    pub const fn states(self) -> &'static [&'static str] {
        match self {
            FixtureIs::Door => &["shut", "open"],
            FixtureIs::Chest => &["guarded", "ready", "open"],
        }
    }

    /// The number of the state called `name`.
    pub fn state(self, name: &str) -> Option<u8> {
        let at = self.states().iter().position(|s| *s == name)?;
        Some(at as u8)
    }

    /// The state it is in when it is open: its last.
    pub const fn open(self) -> u8 {
        self.states().len() as u8 - 1
    }

    pub fn parse(word: &str) -> Option<FixtureIs> {
        match word {
            "door" => Some(FixtureIs::Door),
            "chest" => Some(FixtureIs::Chest),
            _ => None,
        }
    }
}

/// How a part gets from one place to the next: the scenes' own (their `state` beat names
/// one), a number on the wire.
pub use crate::scene::Ease;

/// An axis of a part's own space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Axis {
    X,
    Y,
    #[default]
    Z,
}

/// What a part does between two states: it turns about an axis through its own origin
/// (degrees; opening is the turn that looks clockwise from the positive end of the axis),
/// or it slides along one (units).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PartMove {
    Hinge(Axis),
    Slide(Axis),
}

impl Default for PartMove {
    fn default() -> PartMove {
        PartMove::Hinge(Axis::Z)
    }
}

/// A part of a kind: a rigid model of its own (`assets/fixtures`), where its origin stands
/// in the fixture's frame when it is shut, turned about Z by `yaw`, and how it moves.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct FixturePart {
    pub model: String,
    pub at: [f32; 3],
    pub yaw: f32,
    pub moves: PartMove,
}

/// One state of a kind: how far each part has moved in it (degrees or units, a number a
/// part), the motion into it when nobody gives another, and the scene `E` starts while the
/// fixture is in it (empty: none, and what `E` does is done at once).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct FixtureStateDef {
    pub parts: Vec<f32>,
    pub secs: f32,
    pub ease: Ease,
    pub press: String,
}

/// A kind of fixture: a row of `assets/content/fixtures.toml`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct FixtureKind {
    pub key: String,
    pub is: FixtureIs,
    /// A door: its opening across and up, at scale 1. The wall of a shut door is this,
    /// [`DOOR_THICK`] thick about the plane of its sill.
    pub opening: [f32; 2],
    /// From its origin to the feet of whoever presses `E`, along the ground, at scale 1.
    pub reach: f32,
    /// How long after the last blow he gave or took `E` is answered, where the press
    /// starts no scene (a scene's own `calm` says it where one does).
    pub calm_s: f32,
    /// The model that never moves (a chest's box, a door's posts); empty: none.
    pub body: String,
    /// A door: the model of its key (`key_brass`), which a scene shows and the HUD's chip
    /// is baked from; empty: none.
    pub key_model: String,
    /// The colour its key hands a scene (`ink = "given"`: the light the key rises in, its
    /// threads); `None`: the scenes' own gold.
    pub key_ink: Option<[f32; 3]>,
    /// Boxes of its own frame that are solid in every state, `[mins, maxs]`.
    pub solid: Vec<[[f32; 3]; 2]>,
    pub parts: Vec<FixturePart>,
    /// By the state's number ([`FixtureIs::states`]).
    pub states: Vec<FixtureStateDef>,
    /// The places a scene aims at (`keyhole`, `inside`), in the fixture's own frame with
    /// everything shut.
    pub points: Vec<(String, [f32; 3])>,
}

/// A raid's numbers on one map (START.md 5, "Doors": the dungeon made new, and the three
/// minutes after its last fight): a row of `assets/content/raid.toml`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct RaidDef {
    pub map: String,
    /// The encounter whose clearing ends the raid and starts its clock.
    pub ends: String,
    /// Seconds from then until everybody is taken to `home`.
    pub close_s: u16,
    /// The seconds left at which everybody is told again.
    pub tell_s: Vec<u16>,
    /// At the end: how long the going waits for scenes to end and a rite's bind to be
    /// answered.
    pub wait_s: u16,
    /// How long a raid whose last raider was lost (no travel) is kept for him or his party.
    pub empty_s: u16,
    /// Whoever has pressed no key and turned no way for this long is taken to `home`
    /// (0: nobody is).
    pub idle_s: u16,
    /// A raid this old begins to close as if its last fight were won (0: never).
    pub longest_s: u16,
    /// How long before either of the two he is told.
    pub warn_s: u16,
    /// The zone everybody is taken to.
    pub home: String,
}

/// The sine and cosine of an angle in degrees, exact at the multiples of 90.
pub fn sin_cos_deg(deg: f32) -> (f32, f32) {
    let d = deg.rem_euclid(360.0);
    if d == 0.0 {
        (0.0, 1.0)
    } else if d == 90.0 {
        (1.0, 0.0)
    } else if d == 180.0 {
        (0.0, -1.0)
    } else if d == 270.0 {
        (-1.0, 0.0)
    } else {
        d.to_radians().sin_cos()
    }
}

/// A fixture as a map places it (`gm_fixture`; `gm_bsp::fixtures`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub key: String,
    /// Its kind's place in the pack's fixtures.
    pub kind: usize,
    pub origin: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// The `gm_area` its party stands in; empty: none was named.
    pub room: String,
    /// A chest: the encounter that guards it; empty: none.
    pub encounter: String,
    /// A chest: the fixture its key is for.
    pub opens: Option<usize>,
}

impl Placed {
    /// A direction of its own frame in the map's: turned, not scaled or moved.
    pub fn turned(&self, local: Vec3) -> Vec3 {
        let (sin, cos) = sin_cos_deg(self.yaw);
        Vec3::new(
            local.x * cos - local.y * sin,
            local.x * sin + local.y * cos,
            local.z,
        )
    }

    /// A point of its own frame in the map's.
    pub fn to_map(&self, local: Vec3) -> Vec3 {
        self.origin + self.turned(local * self.scale)
    }

    /// A point of the map in its own frame.
    pub fn to_own(&self, at: Vec3) -> Vec3 {
        let (sin, cos) = sin_cos_deg(self.yaw);
        let d = at - self.origin;
        Vec3::new(d.x * cos + d.y * sin, -d.x * sin + d.y * cos, d.z) / self.scale
    }

    /// A box of its own frame as a box of the map: exact where it stands square to the
    /// map's axes, the bounds of the turned box where it does not.
    pub fn boxed(&self, mins: [f32; 3], maxs: [f32; 3]) -> Aabb {
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for corner in 0..8 {
            let pick = |axis: usize| match (corner >> axis) & 1 {
                0 => mins[axis],
                _ => maxs[axis],
            };
            let p = self.to_map(Vec3::new(pick(0), pick(1), pick(2)));
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        Aabb::new(lo, hi)
    }
}

/// A fixture's state as everybody draws and collides with it: the state, the zone's tick
/// it was set at, how many ticks its parts take to get there, and how.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Now {
    pub state: u8,
    pub since: Tick,
    pub over: u16,
    pub ease: u8,
}

/// How a change of state is carried out: over so many ticks, eased so. None: at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Motion {
    pub ticks: u16,
    pub ease: Ease,
}

impl Motion {
    pub const NONE: Motion = Motion {
        ticks: 0,
        ease: Ease::Linear,
    };
}

/// What a kind comes to for one fixture where it stands.
#[derive(Clone, Debug)]
struct Stood {
    is: FixtureIs,
    /// Solid in every state.
    always: Vec<Aabb>,
    /// A door's wall, while it is one.
    wall: Option<Aabb>,
    reach: f32,
}

/// The fixtures of one map: where each stands, what state it is in, and what is solid.
#[derive(Clone, Debug, Default)]
pub struct Fixtures {
    placed: Vec<Placed>,
    stood: Vec<Stood>,
    now: Vec<Now>,
    /// The state each was in before the one it is in: where its parts come from.
    was: Vec<u8>,
    solids: Vec<Aabb>,
    /// Some motion is not over yet: what is solid may change by itself.
    moving: bool,
}

impl Fixtures {
    /// The fixtures `placed` of the kinds `kinds` (the pack's), each in its first state.
    /// One whose kind the pack does not have is left out of nothing: it stands there, is
    /// a door of no width, and the content's check names it.
    pub fn new(placed: Vec<Placed>, kinds: &[FixtureKind]) -> Fixtures {
        let placed: Vec<Placed> = placed.into_iter().take(MAX_FIXTURES).collect();
        let stood = placed.iter().map(|p| {
            let none = FixtureKind::default();
            let kind = kinds.get(p.kind).unwrap_or(&none);
            let [across, up] = kind.opening;
            let half = DOOR_THICK * 0.5;
            let wall = (kind.is == FixtureIs::Door && across > 0.0 && up > 0.0)
                .then(|| p.boxed([-half, -across * 0.5, 0.0], [half, across * 0.5, up]));
            Stood {
                is: kind.is,
                always: kind.solid.iter().map(|b| p.boxed(b[0], b[1])).collect(),
                wall,
                reach: kind.reach * p.scale,
            }
        });
        let mut all = Fixtures {
            stood: stood.collect(),
            now: vec![Now::default(); placed.len()],
            was: vec![0; placed.len()],
            placed,
            solids: Vec::new(),
            moving: false,
        };
        all.solids = all.solid_at(None);
        all
    }

    pub fn len(&self) -> usize {
        self.placed.len()
    }

    pub fn is_empty(&self) -> bool {
        self.placed.is_empty()
    }

    pub fn placed(&self) -> &[Placed] {
        &self.placed
    }

    /// The fixture called `key`.
    pub fn named(&self, key: &str) -> Option<usize> {
        self.placed.iter().position(|p| p.key == key)
    }

    pub fn is(&self, fixture: usize) -> Option<FixtureIs> {
        self.stood.get(fixture).map(|s| s.is)
    }

    /// Every fixture's state, in the map's order: what an arrival is told.
    pub fn now(&self) -> &[Now] {
        &self.now
    }

    pub fn state(&self, fixture: usize) -> Option<u8> {
        self.now.get(fixture).map(|n| n.state)
    }

    /// Whether its parts are where its state puts them: the motion into it is over.
    pub fn at_rest(&self, fixture: usize, tick: Tick) -> bool {
        self.now
            .get(fixture)
            .is_none_or(|n| tick_delta(tick, n.since) >= n.over as i32)
    }

    /// Whether a door is open and its motion over: it is no wall any more.
    fn passable(&self, fixture: usize, tick: Option<Tick>) -> bool {
        let (is, now) = (self.stood[fixture].is, self.now[fixture]);
        let open = is == FixtureIs::Door && now.state == door::OPEN;
        open && tick.is_none_or(|t| self.at_rest(fixture, t))
    }

    /// What is solid is worked out anew for `tick`, and whether anything is still moving.
    fn settle(&mut self, tick: Tick) {
        self.solids = self.solid_at(Some(tick));
        self.moving = (0..self.now.len()).any(|i| !self.at_rest(i, tick));
    }

    /// The solid boxes at `tick`; `None`: with every motion taken as over.
    fn solid_at(&self, tick: Option<Tick>) -> Vec<Aabb> {
        let mut solids = Vec::new();
        for (i, s) in self.stood.iter().enumerate() {
            solids.extend(s.always.iter().copied());
            solids.extend(s.wall.filter(|_| !self.passable(i, tick)));
        }
        solids
    }

    /// A fixture goes to `state` at `tick`, by `motion`. `false`: there is no such fixture
    /// or state, or it is in that state already; nothing changed.
    pub fn set(&mut self, fixture: usize, state: u8, motion: Motion, tick: Tick) -> bool {
        let Some(is) = self.is(fixture) else {
            return false;
        };
        if state as usize >= is.states().len() || self.now[fixture].state == state {
            return false;
        }
        self.was[fixture] = self.now[fixture].state;
        self.now[fixture] = Now {
            state,
            since: tick,
            over: motion.ticks,
            ease: motion.ease as u8,
        };
        self.settle(tick);
        true
    }

    /// What the zone said of one fixture (a client's side of [`Fixtures::set`]).
    pub fn put(&mut self, fixture: usize, now: Now, tick: Tick) {
        if fixture < self.now.len() {
            if self.now[fixture].state != now.state {
                self.was[fixture] = self.now[fixture].state;
            }
            self.now[fixture] = now;
            self.settle(tick);
        }
    }

    /// What the zone said of all of them (an arrival's, and a dungeon made new): nothing
    /// is on its way from anywhere.
    pub fn put_all(&mut self, all: &[Now], tick: Tick) {
        for (i, now) in all.iter().enumerate().take(self.now.len()) {
            (self.now[i], self.was[i]) = (*now, now.state);
        }
        self.settle(tick);
    }

    /// Everything back in its first state, at once (the dungeon made new).
    pub fn renew(&mut self, tick: Tick) {
        for (now, was) in self.now.iter_mut().zip(&mut self.was) {
            (*now, *was) = (
                Now {
                    since: tick,
                    ..Now::default()
                },
                0,
            );
        }
        self.settle(tick);
    }

    /// Once a tick, or as seldom as a frame: a door whose motion is over stops being a
    /// wall. `true`: what is solid changed. Costs nothing while nothing moves.
    pub fn step(&mut self, tick: Tick) -> bool {
        if !self.moving {
            return false;
        }
        let before = std::mem::take(&mut self.solids);
        self.settle(tick);
        before != self.solids
    }

    /// What is solid at `tick`, whatever tick was stepped last: a prediction that runs
    /// ahead of the newest snapshot, or back to a frame it replays, asks this for each of
    /// its frames (a door is a wall while `tick < since + over`, none from then on).
    pub fn solids_at(&self, tick: Tick) -> Vec<Aabb> {
        self.solid_at(Some(tick))
    }

    /// What is solid now.
    pub fn solids(&self) -> &[Aabb] {
        &self.solids
    }

    /// What is solid with every door open: what the minds' ways are planned over (a way
    /// through a shut door ends at the wall; none is planned round it).
    pub fn solids_open(&self) -> Vec<Aabb> {
        self.stood
            .iter()
            .flat_map(|s| s.always.iter().copied())
            .collect()
    }

    /// What the minds' ways are flooded over: [`Fixtures::solids_open`], each box
    /// [`WAY_CLEAR`] wider on every side along the ground. A way that brushes a chest or
    /// the post of a wide door is no way: a body a hand's breadth off that line stands
    /// against the corner, and whatever steers it there pushes it into it (a bot stood so
    /// at the Warden's door for four minutes, 2026-12-26).
    pub fn solids_ways(&self) -> Vec<Aabb> {
        let wider = Vec3::new(WAY_CLEAR, WAY_CLEAR, 0.0);
        let open = self.solids_open().into_iter();
        open.map(|b| Aabb {
            mins: b.mins - wider,
            maxs: b.maxs + wider,
        })
        .collect()
    }

    /// The map's world with what is solid now.
    pub fn world<'a, W: CollisionWorld + ?Sized>(&'a self, base: &'a W) -> FixtureWorld<'a, W> {
        FixtureWorld {
            base,
            solids: &self.solids,
        }
    }

    /// How far along its motion a fixture is at `tick` and `sub` of a tick more: 0 as it
    /// begins, 1 when it is over, eased; over 1 on the way for an ease that goes past.
    pub fn along(&self, fixture: usize, tick: Tick, sub: f32) -> f32 {
        let Some(n) = self.now.get(fixture).filter(|n| n.over > 0) else {
            return 1.0;
        };
        let gone = tick_delta(tick, n.since) as f32 + sub;
        Ease::from_u8(n.ease).at(gone / n.over as f32)
    }

    /// How far a part of a fixture has moved at `tick` (degrees or units): between where
    /// the state before put it and where this one does.
    pub fn part(
        &self,
        kind: &FixtureKind,
        fixture: usize,
        part: usize,
        tick: Tick,
        sub: f32,
    ) -> f32 {
        let of = |state: u8| {
            let def = kind.states.get(state as usize);
            def.and_then(|s| s.parts.get(part)).copied().unwrap_or(0.0)
        };
        let (Some(now), Some(was)) = (self.now.get(fixture), self.was.get(fixture)) else {
            return 0.0;
        };
        let (from, to) = (of(*was), of(now.state));
        from + (to - from) * self.along(fixture, tick, sub)
    }

    /// Whether feet at `feet` are in reach of a fixture: within its kind's reach along the
    /// ground, on its own floor's height, and for a door on its party's side of the sill.
    pub fn in_reach(&self, fixture: usize, feet: Vec3) -> bool {
        let (Some(p), Some(s)) = (self.placed.get(fixture), self.stood.get(fixture)) else {
            return false;
        };
        let d = feet - p.origin;
        let near = d.truncate().length() <= s.reach && d.z.abs() <= REACH_UP;
        near && (s.is != FixtureIs::Door || p.to_own(feet).x <= 0.0)
    }

    /// The nearest fixture in reach of feet at `feet`.
    pub fn nearest(&self, feet: Vec3) -> Option<usize> {
        let away = |i: &usize| (feet - self.placed[*i].origin).truncate().length();
        (0..self.len())
            .filter(|&i| self.in_reach(i, feet))
            .min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// The chest whose key is for a door.
    pub fn opened_by(&self, door: usize) -> Option<usize> {
        self.placed.iter().position(|p| p.opens == Some(door))
    }

    /// Whether the raid holds a door's key (START.md 5, "Doors": the key is no thing, it is
    /// "the chest is open and its door is shut"): the chest whose key is for it is open and
    /// at rest, and the door is shut. A door no chest opens has no key and needs none.
    pub fn key_held(&self, door: usize, tick: Tick) -> bool {
        let shut = self.is(door) == Some(FixtureIs::Door) && self.state(door) == Some(door::SHUT);
        let found = self.opened_by(door).is_none_or(|chest| {
            self.state(chest) == Some(chest::OPEN) && self.at_rest(chest, tick)
        });
        shut && found
    }
}

/// A map's world and the fixtures' solid boxes ([`Fixtures::world`]).
pub struct FixtureWorld<'a, W: CollisionWorld + ?Sized> {
    pub base: &'a W,
    pub solids: &'a [Aabb],
}

/// The nearer of a sweep through `base` and through `solids`. A hull that begins inside a
/// box is not held by it (it walks out and no further in, as with a ward): a fixture's box
/// only ever appears where nobody stands, and if somebody does all the same he is not
/// stuck for good. A point is stopped by a box as by a wall.
pub fn sweep_fixtures<W: CollisionWorld + ?Sized>(
    base: &W,
    solids: &[Aabb],
    hull: Hull,
    start: Vec3,
    end: Vec3,
) -> Trace {
    let mut best = base.trace(hull, start, end);
    let (lo, hi) = (start.min(end) + hull.mins(), start.max(end) + hull.maxs());
    for b in solids {
        if (0..3).any(|a| hi[a] < b.mins[a] || lo[a] > b.maxs[a]) {
            continue;
        }
        let hit = match hull {
            Hull::Point => sweep_box(hull, start, end, b),
            _ => sweep_ward(hull, start, end, b),
        };
        best = nearer(best, hit);
    }
    best
}

impl<W: CollisionWorld + ?Sized> CollisionWorld for FixtureWorld<'_, W> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        if self.solids.is_empty() {
            return self.base.trace(hull, start, end);
        }
        sweep_fixtures(self.base, self.solids, hull, start, end)
    }

    fn slide_steps_off(&self) -> bool {
        self.base.slide_steps_off()
    }

    fn fixture_boxes(&self) -> &[Aabb] {
        self.solids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing but air.
    struct Air;

    impl CollisionWorld for Air {
        fn trace(&self, _hull: Hull, start: Vec3, end: Vec3) -> Trace {
            Trace::clear(start, end)
        }
    }

    fn kinds() -> Vec<FixtureKind> {
        let state = |parts: &[f32], secs: f32| FixtureStateDef {
            parts: parts.to_vec(),
            secs,
            ..FixtureStateDef::default()
        };
        let door = FixtureKind {
            key: "door".into(),
            is: FixtureIs::Door,
            opening: [192.0, 160.0],
            reach: 72.0,
            states: vec![state(&[0.0, 0.0], 0.0), state(&[90.0, -90.0], 1.0)],
            ..FixtureKind::default()
        };
        let chest = FixtureKind {
            key: "chest".into(),
            is: FixtureIs::Chest,
            reach: 72.0,
            solid: vec![[[-12.0, -20.0, 0.0], [12.0, 20.0, 24.0]]],
            states: vec![state(&[0.0], 0.0), state(&[0.0], 0.0), state(&[105.0], 1.0)],
            ..FixtureKind::default()
        };
        vec![door, chest]
    }

    /// A chest beside the door its key is for; the door looks along -Y, as the Warden's.
    fn hall() -> Fixtures {
        let chest = Placed {
            key: "chest_hall".into(),
            kind: 1,
            origin: Vec3::new(168.0, 24.0, 0.0),
            yaw: 90.0,
            scale: 1.0,
            opens: Some(1),
            ..Placed::default()
        };
        let door = Placed {
            key: "door_next".into(),
            kind: 0,
            origin: Vec3::ZERO,
            yaw: 270.0,
            scale: 1.0,
            ..Placed::default()
        };
        Fixtures::new(vec![chest, door], &kinds())
    }

    #[test]
    fn a_frame_turns_scales_and_comes_back() {
        let p = Placed {
            origin: Vec3::new(10.0, 20.0, 30.0),
            yaw: 270.0,
            scale: 2.0,
            ..Placed::default()
        };
        // +X the way on: along -Y of the map; +Y its left: +X of the map.
        assert_eq!(p.to_map(Vec3::X * 8.0), Vec3::new(10.0, 4.0, 30.0));
        assert_eq!(p.to_map(Vec3::Y * 8.0), Vec3::new(26.0, 20.0, 30.0));
        assert_eq!(
            p.to_own(p.to_map(Vec3::new(3.0, -5.0, 7.0))),
            Vec3::new(3.0, -5.0, 7.0)
        );
        let b = p.boxed([-1.0, -4.0, 0.0], [1.0, 4.0, 5.0]);
        assert_eq!(
            (b.mins, b.maxs),
            (Vec3::new(2.0, 18.0, 30.0), Vec3::new(18.0, 22.0, 40.0))
        );
    }

    #[test]
    fn a_shut_door_is_a_wall_until_its_motion_is_over_and_a_chest_always() {
        let mut f = hall();
        assert_eq!(f.solids().len(), 2, "the chest's box and the door's wall");
        assert_eq!(
            f.world(&Air).fixture_boxes(),
            f.solids(),
            "and its world says so"
        );
        let (north, south) = (Vec3::new(0.0, 100.0, 24.0), Vec3::new(0.0, -100.0, 24.0));
        let through = |f: &Fixtures, hull: Hull| f.world(&Air).trace(hull, north, south);
        for hull in [Hull::Point, Hull::Player, Hull::Large] {
            let t = through(&f, hull);
            assert!(t.hit() && t.end.y > 8.0, "{hull:?}: {t:?}");
        }
        // Beside the opening there is no wall of the door's: that is the map's.
        let beside = f.world(&Air).trace(
            Hull::Point,
            Vec3::new(120.0, 100.0, 24.0),
            Vec3::new(120.0, -100.0, 24.0),
        );
        assert!(!beside.hit());
        assert!(f.set(
            1,
            door::OPEN,
            Motion {
                ticks: 64,
                ease: Ease::Smooth
            },
            1000
        ));
        assert!(
            !f.set(1, door::OPEN, Motion::NONE, 1001),
            "it is open already"
        );
        assert!(!f.set(1, 2, Motion::NONE, 1001), "a door has two states");
        assert!(
            through(&f, Hull::Player).hit(),
            "it is opening: still a wall"
        );
        assert!(!f.step(1063) && through(&f, Hull::Player).hit());
        assert!(
            f.step(1064),
            "its motion is over: the wall is gone this tick"
        );
        assert!(!through(&f, Hull::Player).hit() && !through(&f, Hull::Point).hit());
        assert!(!f.step(1065) && !f.step(5000));
        assert_eq!(f.solids().len(), 1, "the chest's box stays");
        f.renew(9000);
        assert!(through(&f, Hull::Point).hit(), "made new: shut at once");
        assert_eq!(f.state(1), Some(door::SHUT));
        assert_eq!(f.solids_open().len(), 1);
    }

    #[test]
    fn a_body_found_in_a_doors_wall_walks_out_and_not_in() {
        let f = hall();
        let world = f.world(&Air);
        let inside = Vec3::new(0.0, 2.0, 24.0);
        let out = world.trace(Hull::Player, inside, inside + Vec3::Y * 64.0);
        assert!(!out.hit() && !out.start_solid, "{out:?}");
        // Deep inside nothing holds it (the zone finds it); from the face it goes no
        // further in.
        let at_face = Vec3::new(0.0, 8.0 + 16.0 - 0.5, 24.0);
        let on = world.trace(Hull::Player, at_face, at_face - Vec3::Y * 64.0);
        assert_eq!(on.fraction, 0.0, "{on:?}");
    }

    #[test]
    fn a_part_is_between_its_old_place_and_its_new_by_the_zones_ticks() {
        let (mut f, kinds) = (hall(), kinds());
        assert_eq!(f.part(&kinds[0], 1, 1, 0, 0.0), 0.0);
        f.set(
            1,
            door::OPEN,
            Motion {
                ticks: 100,
                ease: Ease::Linear,
            },
            500,
        );
        assert_eq!(f.part(&kinds[0], 1, 0, 500, 0.0), 0.0);
        assert_eq!(f.part(&kinds[0], 1, 0, 550, 0.0), 45.0);
        assert_eq!(f.part(&kinds[0], 1, 1, 550, 0.0), -45.0);
        assert_eq!(f.part(&kinds[0], 1, 0, 700, 0.5), 90.0);
        // An arrival is told the state with a `since` long past, and draws it at rest.
        let mut late = hall();
        late.put_all(f.now(), 4000);
        assert_eq!(late.part(&kinds[0], 1, 0, 4000, 0.0), 90.0);
        assert!(late.at_rest(1, 4000) && late.solids().len() == 1);
        // One change told: the same motion on the client as in the zone.
        let mut seen = hall();
        seen.put(1, f.now()[1], 510);
        assert_eq!(seen.part(&kinds[0], 1, 0, 550, 0.0), 45.0);
        assert_eq!(seen.solids().len(), 2);
        assert!(seen.step(600) && seen.solids().len() == 1);
        for ease in [Ease::Linear, Ease::Smooth, Ease::Out, Ease::Back] {
            let (from, to) = (ease.at(0.0), ease.at(1.0));
            assert!(from.abs() < 1e-5 && (to - 1.0).abs() < 1e-5, "{ease:?}");
            assert_eq!(Ease::from_u8(ease as u8), ease);
        }
        assert!(Ease::Back.at(0.8) > 1.0);
    }

    #[test]
    fn reach_is_along_the_ground_and_a_door_is_pressed_from_its_partys_side() {
        let f = hall();
        // The door looks along -Y: its party stands at +Y.
        assert!(f.in_reach(1, Vec3::new(0.0, 40.0, 0.0)));
        assert!(!f.in_reach(1, Vec3::new(0.0, -40.0, 0.0)), "from beyond it");
        assert!(!f.in_reach(1, Vec3::new(0.0, 80.0, 0.0)), "too far");
        assert!(!f.in_reach(1, Vec3::new(0.0, 40.0, 64.0)), "a floor above");
        assert!(f.in_reach(0, Vec3::new(168.0, 60.0, 0.0)));
        assert_eq!(f.nearest(Vec3::new(100.0, 40.0, 0.0)), Some(0));
        assert_eq!(f.nearest(Vec3::new(40.0, 40.0, 0.0)), Some(1));
        assert_eq!(f.nearest(Vec3::new(400.0, 400.0, 0.0)), None);
    }

    #[test]
    fn the_key_is_the_chest_open_and_its_door_shut() {
        let mut f = hall();
        assert_eq!((f.named("door_next"), f.opened_by(1)), (Some(1), Some(0)));
        assert!(!f.key_held(1, 0), "the chest is guarded");
        f.set(0, chest::READY, Motion::NONE, 10);
        assert!(!f.key_held(1, 10));
        f.set(
            0,
            chest::OPEN,
            Motion {
                ticks: 32,
                ease: Ease::Back,
            },
            20,
        );
        assert!(!f.key_held(1, 30), "the lid is still on its way");
        assert!(f.key_held(1, 52));
        f.set(1, door::OPEN, Motion::NONE, 60);
        assert!(!f.key_held(1, 61), "the door is open: the key is spent");
        assert_eq!(FixtureIs::Chest.state("ready"), Some(chest::READY));
        assert_eq!(FixtureIs::Door.open(), door::OPEN);
        assert_eq!(FixtureIs::Chest.open(), chest::OPEN);
    }
}
