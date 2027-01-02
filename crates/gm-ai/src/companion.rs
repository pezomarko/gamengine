//! A companion's mind (COMPANIONS.md 4, 5.3): a role read from its build, a standing order
//! from its commander, and the shared fighter underneath.

use glam::{Vec2, Vec3};
use gm_core::build::Sheet;
use gm_core::collide::Aabb;
use gm_core::movement::yaw_vectors;
use gm_core::sim::{Input, anim, tick_delta};
use gm_core::tick::Tick;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::EntityId;

use crate::fighter::{Engage, Fighter};
use crate::kit::{KitPlan, Role};
use crate::nav::{CELL, Nav};
// The tests below build a map's whole grid (they reach it through `use super::*`).
#[cfg(test)]
use crate::nav::NavGrid;
use crate::sense::{Body, Senses};

/// How far a companion perceives.
pub const SIGHT: f32 = 1400.0;
/// A `Hold` keeps the companion this close to its post.
pub const HOLD_RADIUS: f32 = 96.0;
/// An `Attack` target unseen for this long is given up.
pub const LOST_MS: u32 = 5000;
/// Targets are chosen again this often, in ticks, and so is a follower's place.
pub(crate) const PICK_EVERY: Tick = 8;
/// The distance a shooting kit keeps.
pub(crate) const RANGE: f32 = 380.0;
/// How long the others wait for the squad's heavy to get onto a target before they go in
/// anyway.
const WAIT_FOR_HEAVY_MS: u32 = 8000;
/// How far a body that is not a creature is taken to see.
const STRANGER_SIGHT: f32 = 800.0;

/// A standing order (COMPANIONS.md 5.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Follow,
    Hold,
    MoveTo(Vec3),
    Attack(EntityId),
}

/// What a companion does at this moment: what the row its commander's client draws of it
/// says in words (LOOK.md 3.1). A down one does nothing; that it is down is seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Doing {
    /// Beside its commander, or on its way there.
    #[default]
    Follow,
    /// At its post (a `Hold`, or a `MoveTo` that arrived).
    Hold,
    /// On the way to where it was sent.
    Move,
    /// It fights this body, or goes for it.
    Fight(EntityId),
    /// It heals this body, or goes to.
    Heal(EntityId),
    /// It holds back from this body until its commander has opened the fight.
    Wait(EntityId),
    /// The fight with this body is on, and it holds the line in it for its commander: it
    /// guards and heals and does no harm until he has taken part.
    Holds(EntityId),
    /// Somebody of its party is hurt and it has no MP left to mend with, in a fight.
    Spent,
    /// The same with the fight over: it sits until it can.
    Rests,
}

/// A companion is said to hold back from a body this near it, in units (20 m): one across
/// the hall is no fight it waits to begin.
const HELD_NEAR: f32 = 640.0;
/// A healer is said to heal for this long after it last did: between two wounds of one
/// fight it does not turn from the one to the other a few times a second.
const HEALS_FOR_MS: u32 = 1500;

/// What the zone tells a companion about its squad each frame.
pub struct Squad<'a> {
    /// The commander's body while it is alive and in the zone.
    pub commander: Option<&'a Body>,
    /// Bodies the party is fighting: they hurt it lately, or belong to an encounter it is
    /// engaged in. A companion does not start fights; it finishes them.
    pub foes: &'a [EntityId],
    /// Bodies the squad would fight and holds back from: their fight is the commander's
    /// to open ([`Doing::Wait`]).
    pub held: &'a [EntityId],
    /// Those of them that are in a fight with its commander already ([`Doing::Holds`]).
    pub on_him: &'a [EntityId],
    /// The places by the commander the others of the squad have taken ([`Companion::place`]).
    pub taken: &'a [u8],
    /// It may look for its place in this frame, if it is time to: so many of a zone's
    /// companions do in one tick (`director::LOOKS`), and the others in the next.
    pub may_look: bool,
}

/// The places by a commander, `(ahead, right)` of him in units, by the way he faces: the
/// cameras' way (COMPANIONS.md 4.1). In the open one ahead to the side and the others behind
/// to the sides; then, for where there is no room for those, close along the walls of a
/// passage, all but the first behind the furthest usual camera.
pub const PLACES: [(f32, f32); 10] = [
    (60.0, -130.0),
    (-80.0, -120.0),
    (-80.0, 120.0),
    (-150.0, -170.0),
    (-150.0, 170.0),
    (-70.0, -64.0),
    (-290.0, -50.0),
    (-290.0, 50.0),
    (-360.0, -50.0),
    (-360.0, 50.0),
];
/// How many of [`PLACES`] are the open's.
const IN_THE_OPEN: usize = 5;
/// Where a squad appears: nobody ahead of the commander.
pub const ARRIVALS: [(f32, f32); 10] = {
    let mut places = PLACES;
    places[0] = (0.0, -150.0);
    places
};
/// A follower that stands well stays while it is within this of its commander.
const STAY: f32 = 220.0;
/// Behind a commander on the march a follower sets out for its place once it is this much off
/// it (40 units while he stands), and goes on until it is there: with one line for both it
/// stopped and set out again at every step of one who walked slower than it runs.
const SETS_OUT: f32 = 64.0;
/// A commander is on the march while his way over the last while is faster than this: who
/// turns about in a room, half a second this way and half a second that, goes nowhere, and
/// whoever stands well by him goes on standing.
const MARCH_SPEED: f32 = 60.0;
const LEAD_SECS: f32 = 0.5;
/// He stands once he has not moved for so long: who is in his way then steps out of it.
const STOOD_SECS: f32 = 0.5;
/// A follower on the march falls out when it is this far off its place with something between.
const FALLS_OUT: f32 = 128.0;
/// One that is called back to him comes to so far past him.
const PAST_HIM: f32 = 72.0;
/// How much faster than its commander a follower goes for each unit it is behind, a second.
const CATCH_UP: f32 = 3.0;
/// One ahead of its place goes at this part of his speed until he is up with it, and one to
/// the side of it goes across at a slant: a third of its way on (18 degrees), and up to a half
/// (27) the farther it is.
const LAGS: f32 = 0.4;
const SLANT: (f32, f32) = (0.33, 0.5);
/// With nothing between it and its place it goes beside him from this far off it; it runs
/// straight there only from farther. The two took turns at every corner he turned, and the
/// follower swung 40 to 70 degrees from the one to the other (2026-12-25).
const OPEN_OUT: f32 = 256.0;
/// How long the squad's places take to turn after a commander on the march, and the most they
/// turn in a second; and after one who stands (out of the way of his camera, and yet not in
/// a jump: he turns before he sets off).
const MARCH_TURN: (f32, f32) = (0.8, 90.0);
const STILL_TURN: (f32, f32) = (0.25, 360.0);
/// The least of its speed it walks at: the last steps to its place.
const LEAST_PACE: f32 = 0.3;
/// A follower at its place looks the way its commander does, and turns after him once he has
/// turned this far: not at every glance.
const GLANCE_DEG: f32 = 40.0;
/// Walls nearer than this to each other, on opposite sides of a body, make a doorway or a
/// passage. (The dungeon's are 160 and 192 wide, its narrowest room 512.)
const DOORWAY: f32 = 224.0;
/// A way narrower than this is shut by two bodies side by side, and one in its middle
/// leaves less than another needs on either side of it when it is under 98: a follower does
/// not rest in one, nor before its mouth. (The way in to the Antechamber's shrine is 92 or 96
/// wide.) One with no place left by its commander goes this far at most to be out of it.
const NARROW: f32 = 132.0;
const BEFORE_IT: [f32; 3] = [24.0, 48.0, 72.0];
const OUT_OF_IT: f32 = 240.0;
/// The client's cameras behind the body, `(back, right)`: the action mode's and the RPG
/// mode's (gm-client `camera::BACK`, `rpg::DIST_DEFAULT`).
const CAMERAS: [(f32, f32); 2] = [(110.0, 24.0), (240.0, 0.0)];
/// Half the width of the picture at a distance of one (75 degrees high, 16 to 9).
const HALF_VIEW: f32 = 1.365;

/// The spot `(ahead, right)` of a body at `pos` that faces `yaw`.
pub fn beside(pos: Vec3, yaw: f32, (ahead, right): (f32, f32)) -> Vec3 {
    let (f, r) = yaw_vectors(yaw);
    pos + f * ahead + r * right
}

/// The way and the speed of a follower that goes beside a commander who goes `lead`, `off`
/// from its place: on as he does, faster or slower by what it is behind or ahead, and across
/// to its place at a slant. Never back, nor square across: one a step ahead of its place in
/// a turn hung about there, and turned to every side its place lay on by a hand's breadth.
fn abreast(lead: Vec2, off: Vec2) -> Vec2 {
    let speed = lead.length().max(1.0);
    let way = lead / speed;
    let on = (speed + off.dot(way) * CATCH_UP).max(speed * LAGS);
    let slant = (off.length() / OPEN_OUT).clamp(SLANT.0, SLANT.1);
    let across = (off.dot(way.perp()) * CATCH_UP).clamp(-on * slant, on * slant);
    way * on + way.perp() * across
}

/// A place on the floor there is: his own height, or a flight of stairs up or down.
fn place_of(nav: &dyn Nav, c: &Body, i: u8) -> Option<Vec3> {
    let at = beside(c.pos, c.yaw, PLACES[i as usize % PLACES.len()]);
    [0.0, 48.0, -48.0, 96.0, -96.0].into_iter().find_map(|up| {
        let floor = nav.floor_near(at + Vec3::Z * up)?;
        ((floor - at).truncate().length() <= CELL).then_some(at.with_z(floor.z))
    })
}

/// Whether a follower may come from `at` to its commander about straight: a line on the
/// level, or a way down a flight of stairs he can be seen along.
fn straight_to(s: &Senses<'_>, c: &Body, at: Vec3) -> bool {
    s.nav.walkable_line(s.world, c.pos, at)
        || ((at.z - c.pos.z).abs() > 16.0
            && in_sight(s.world, c, at)
            && s.nav.path_between(at, c.pos).is_some_and(|way| {
                let length: f32 = way.windows(2).map(|w| (w[1] - w[0]).length()).sum();
                length < (c.pos - at).length() * 1.3
            }))
}

/// Whether a body at `at` is in the sight of `c`: nothing solid on the line from his eye to
/// its. (A wall between them is; a commander in the air, or a ledge, is not.)
fn in_sight(world: &dyn CollisionWorld, c: &Body, at: Vec3) -> bool {
    world
        .trace(Hull::Point, c.pos + Vec3::Z * 24.0, at + Vec3::Z * 24.0)
        .fraction
        >= 1.0
}

/// How far ahead and to the right of `c` a point is.
pub(crate) fn seen_from(c: &Body, at: Vec3) -> (f32, f32) {
    let (f, r) = yaw_vectors(c.yaw);
    let to = at - c.pos;
    (to.dot(f), to.dot(r))
}

/// Whether somebody standing `ahead` and `right` of a commander is in him, between him and
/// a camera, on the way right ahead of him, or so near a camera's side that it fills the
/// picture.
pub fn in_the_way(ahead: f32, right: f32) -> bool {
    let lane = if ahead < 0.0 { 56.0 } else { 48.0 };
    ahead.hypot(right) < 56.0
        || ((-260.0..200.0).contains(&ahead) && right.abs() < lane)
        || CAMERAS.iter().any(|(back, side)| {
            let depth = ahead + back;
            (-20.0..90.0).contains(&depth)
                && (right - side).abs() < depth.max(0.0) * HALF_VIEW + 20.0
        })
}

/// Whether a body at `at` stands in a doorway or a passage ([`DOORWAY`]).
fn in_a_doorway(world: &dyn CollisionWorld, at: Vec3) -> bool {
    between_walls(world, at, DOORWAY)
}

/// Whether `at` has walls on opposite sides less than `width` apart.
pub(crate) fn between_walls(world: &dyn CollisionWorld, at: Vec3, width: f32) -> bool {
    (0..4).any(|i| {
        let (dir, _) = yaw_vectors(i as f32 * 45.0);
        let free = |to: Vec3| world.trace(Hull::Point, at, at + to * width).fraction;
        // (All of the width free on the one side: whatever is on the other is far enough.)
        let there = free(dir);
        there < 1.0 && there + free(-dir) < 1.0
    })
}

/// A healer without MP sits for it no farther from her commander than this.
const RESTS_BY: f32 = 400.0;
/// A commander faces a foe that is this near the middle of his picture (the cosine: 18
/// degrees either way): his line is the way to the nearest of those.
const FACES: f32 = 0.95;

/// Whether a body that rests at `at` shuts a narrow way ([`NARROW`]) to others: it is in it,
/// or before its mouth.
fn shuts_a_way(world: &dyn CollisionWorld, at: Vec3) -> bool {
    shuts_a_way_of(world, at, NARROW)
}

/// [`shuts_a_way`] of a way narrower than `width`: a squad's is [`NARROW`]; a person who
/// walks asks it of his own (TB-346, `director/people.rs`).
pub(crate) fn shuts_a_way_of(world: &dyn CollisionWorld, at: Vec3, width: f32) -> bool {
    between_walls(world, at, width)
        || (0..8).any(|i| {
            let dir = yaw_vectors(i as f32 * 45.0).0;
            BEFORE_IT.iter().any(|off| {
                let by = at + dir * *off;
                world.trace(Hull::Point, at, by).fraction >= 1.0 && between_walls(world, by, width)
            })
        })
}

/// What a follower has found out about the places by a commander who stands: whether a body
/// that rests there [`shuts_a_way`]. It is the dearest question it has (up to 224 sweeps
/// beside a wall), it is asked eight times a second, and the answer hangs on the spot and the
/// walls alone. So it is kept a place, for as long as the place is on the same spot to the bit
/// (he has not moved, and his squad has turned after him) and no door has opened or shut.
#[derive(Default)]
struct Ways {
    fixtures: Vec<Aabb>,
    known: [Option<(Vec3, bool)>; PLACES.len()],
}

impl Ways {
    /// [`shuts_a_way`] of place `i`, which is at `at`.
    fn shut(&mut self, world: &dyn CollisionWorld, i: u8, at: Vec3) -> bool {
        if self.fixtures != world.fixture_boxes() {
            self.fixtures = world.fixture_boxes().to_vec();
            self.known = Default::default();
        }
        let known = &mut self.known[i as usize];
        match *known {
            Some((spot, shuts)) if spot == at => shuts,
            _ => known.insert((at, shuts_a_way(world, at))).1,
        }
    }
}

/// The nearest living body of `ids`, within a companion's sight.
fn nearest<'a>(s: &Senses<'a>, ids: &[EntityId]) -> Option<&'a Body> {
    let known = s.bodies.iter().filter(|b| b.alive && ids.contains(&b.id));
    known
        .filter(|b| s.dist(b) <= SIGHT)
        .min_by(|a, b| s.dist(a).total_cmp(&s.dist(b)))
}

pub struct Companion {
    pub role: Role,
    order: Order,
    /// What an `Attack` order returns to.
    standing: Order,
    /// Where `Hold`, and `MoveTo` once arrived, keep the companion.
    post: Option<Vec3>,
    /// Its place by the commander ([`PLACES`]); `None`: it stands well where it is.
    place: Option<u8>,
    /// Where it rests out of a narrow way it would shut to others ([`shuts_a_way`]), when no
    /// place by its commander is left; until he moves.
    aside: Option<Vec3>,
    /// Where it stood when it last asked whether it shuts a way, and whether it does and
    /// there is a spot to go to: a squad at rest asks once, and looks for a spot once.
    shuts: Option<(Vec3, bool)>,
    /// It has no place by him, he cannot see it, and the grid has a way to him: it comes to
    /// him, instead of standing within reach of him through a wall (TB-342).
    walled: bool,
    next_place: Tick,
    /// It looked for its place in the last frame ([`Companion::looked`]).
    looked: bool,
    ways: Ways,
    /// On its way there, or going beside him; and, once there, the way it looks.
    going: bool,
    beside: bool,
    /// Nothing stands between it and its place.
    clear: bool,
    looks: f32,
    /// The way the squad's places lie round its commander, and when it was last so.
    faces: Option<(Tick, f32)>,
    /// Where he is really going, and how fast: his way over the last while (`LEAD_SECS`).
    lead: Vec2,
    /// When he last moved.
    stood: Tick,
    fighter: Fighter,
    target: Option<EntityId>,
    target_seen: Tick,
    next_pick: Tick,
    /// Ticks spent waiting for the squad's heavy to engage first.
    waited: Tick,
    /// What the last frame did ([`Companion::doing`]), and whom it last healed and when.
    doing: Doing,
    healed: Option<(EntityId, Tick)>,
    /// It ran out of MP and has not half of it back.
    spent: bool,
    /// Whom it waited for when that fight was opened, until it next chooses its target.
    opened: Option<EntityId>,
}

impl Companion {
    pub fn new(seed: u64, sheet: &Sheet, yaw: f32) -> Companion {
        Companion {
            role: Role::of(sheet),
            order: Order::Follow,
            standing: Order::Follow,
            post: None,
            place: None,
            aside: None,
            shuts: None,
            walled: false,
            next_place: 0,
            looked: false,
            ways: Ways::default(),
            going: false,
            beside: false,
            clear: false,
            looks: yaw,
            faces: None,
            lead: Vec2::ZERO,
            stood: 0,
            fighter: {
                let mut fighter = Fighter::new(seed, KitPlan::of(&sheet.kit), yaw);
                // One that shoots finds a clear line past its commander in the fray, rather
                // than wait behind him for one.
                fighter.lanes = true;
                fighter.careful = true;
                fighter
            },
            target: None,
            target_seen: 0,
            next_pick: 0,
            waited: 0,
            doing: Doing::Follow,
            healed: None,
            spent: false,
            opened: None,
        }
    }

    pub fn order(&self) -> Order {
        self.order
    }

    /// What it does, as its last frame ([`Companion::think`]) decided.
    pub fn doing(&self) -> Doing {
        self.doing
    }

    /// What the frame does but for a patient: its target, else whom it waits to be led
    /// against, else what its order says. The one it waited for is the one it fights from
    /// the frame that fight is open, though it chooses its target a few frames later.
    fn doing_now(&mut self, s: &Senses<'_>, squad: &Squad<'_>) -> Doing {
        if let Doing::Wait(id) = self.doing
            && squad.foes.contains(&id)
        {
            self.opened = Some(id);
        }
        let up = |id: &EntityId| s.body(*id).is_some_and(|b| b.alive);
        if let Some(id) = self.target.or(self.opened).filter(up) {
            return Doing::Fight(id);
        }
        let held = squad.held;
        if let Some(b) = nearest(s, squad.on_him) {
            return Doing::Holds(b.id);
        }
        match (self.order, self.post) {
            (Order::MoveTo(_), None) => Doing::Move,
            (Order::Hold | Order::MoveTo(_), _) => Doing::Hold,
            _ => s
                .bodies
                .iter()
                .filter(|b| b.alive && held.contains(&b.id) && s.dist(b) <= HELD_NEAR && s.sees(b))
                .min_by(|a, b| s.dist(a).total_cmp(&s.dist(b)))
                .map_or(Doing::Follow, |b| Doing::Wait(b.id)),
        }
    }

    /// Take an order; `here` is where the companion stands (a `Hold` holds there).
    pub fn set_order(&mut self, order: Order, here: Vec3, now: Tick) {
        match order {
            Order::Follow => {
                self.standing = order;
                self.post = None;
            }
            Order::Hold => {
                self.standing = order;
                self.post = Some(here);
            }
            Order::MoveTo(_) => {
                self.standing = order;
                self.post = None;
            }
            Order::Attack(id) => {
                self.target = Some(id);
                self.target_seen = now;
            }
        }
        self.order = order;
        self.fighter.nav.clear();
    }

    /// The creature (or anybody) this companion is under an `Attack` order for.
    pub fn attack_order(&self) -> Option<EntityId> {
        match self.order {
            Order::Attack(id) => Some(id),
            _ => None,
        }
    }

    pub fn target(&self) -> Option<EntityId> {
        self.target
    }

    /// The place it is on its way to, or stands at (an index of [`PLACES`]).
    pub fn place(&self) -> Option<u8> {
        self.place
    }

    /// Whether its last frame was one in which it looked for its place: the dearest a follower
    /// has ([`Squad::may_look`]).
    pub fn looked(&self) -> bool {
        self.looked
    }

    /// Where to stand by the commander: where it is, while that is near enough and in
    /// nobody's way; else the nearest of [`PLACES`] that can be stood on, out of the
    /// doorways if any is. A tank takes the one ahead.
    fn choose_place(&mut self, s: &Senses<'_>, c: &Body, taken: &[u8]) -> Option<u8> {
        let me = s.pos();
        let marches = self.marches();
        let (ahead, right) = seen_from(c, me);
        // (While he is about in a room, one who is in his way this moment is not the next:
        // it is asked once he has stood for a moment.)
        let stood = self.he_stands(s);
        if (self.place.is_none() || !marches)
            && ahead.hypot(right) <= STAY
            && straight_to(s, c, me)
            && !(stood && (in_the_way(ahead, right) || in_a_doorway(s.world, me)))
        {
            return None;
        }
        let (place, tank, ways) = (self.place, self.role == Role::Tank, &mut self.ways);
        let mut cost = |i: u8| -> Option<f32> {
            let at = place_of(s.nav, c, i)?;
            // (Its own place stays its own when one of the squad crosses it, and on the march
            // whoever does: they walk too.)
            let own = place == Some(i);
            let free = !taken.contains(&i)
                && !s.bodies.iter().any(|b| {
                    b.alive
                        && !(own && (marches || b.party == s.party))
                        && b.id != s.id
                        && b.id != c.id
                        && (b.pos - at).truncate().length() < 40.0
                });
            if !free || !straight_to(s, c, at) || stood && ways.shut(s.world, i, at) {
                return None;
            }
            let mut cost = (at - me).truncate().length();
            if in_a_doorway(s.world, at) {
                cost += 10_000.0;
            }
            if i as usize >= IN_THE_OPEN {
                cost += 1_000.0;
            }
            cost += match (tank, i == 0) {
                (true, false) => 200.0,
                (false, true) => 60.0,
                _ => 0.0,
            };
            // No dithering between two as good.
            if own {
                cost -= 60.0;
            }
            Some(cost)
        };
        (0..PLACES.len() as u8)
            .filter_map(|i| Some((cost(i)?, i)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
            // Nowhere (he is in the air, or on a ledge): on to where it was going, while he
            // can see it there. Not beyond a wall: in a room too small for any place the one
            // it had fell outside, once beyond the precinct wall, and it walked out round by
            // the gate to it (TB-342).
            .or(place.filter(|&i| place_of(s.nav, c, i).is_some_and(|at| in_sight(s.world, c, at))))
    }

    /// Where to rest when it would shut a narrow way where it is and no place by its
    /// commander `c` is left (he sits in an alcove): the nearest spot it can walk to that
    /// shuts none, and nobody stands on, within reach of him.
    fn step_aside(&mut self, s: &Senses<'_>, c: &Body) -> Option<Vec3> {
        let me = s.pos();
        let taken = |at: Vec3| {
            let other = |b: &&Body| b.alive && b.id != s.id;
            let mut others = s.bodies.iter().filter(other);
            others.any(|b| (b.pos - at).truncate().length() < 40.0)
        };
        if let Some(at) = self.aside.filter(|at| !taken(*at)) {
            return Some(at);
        }
        let same = |&(at, _): &(Vec3, bool)| (at - me).length() < 1.0;
        let known = self.shuts.filter(same);
        let (_, shuts) = *self
            .shuts
            .insert(known.unwrap_or_else(|| (me, shuts_a_way(s.world, me))));
        if !shuts {
            return None;
        }
        // (Within reach of him: from a passage it was still coming along, the nearest such
        // spot was a room off it, 12 m from him; TB-342.)
        let by_him = |at: &Vec3| (*at - c.pos).truncate().length() <= STAY;
        let good = |at: &Vec3| by_him(at) && !taken(*at) && !shuts_a_way(s.world, *at);
        let rings =
            (1..=(OUT_OF_IT / CELL) as i32).flat_map(|ring| (0..16).map(move |i| (ring, i)));
        let spots = rings.filter_map(|(ring, i)| {
            let at = me + yaw_vectors(i as f32 * 22.5).0 * (ring as f32 * CELL);
            let floor = s.nav.floor_near(at)?;
            ((floor - at).truncate().length() <= CELL).then_some(floor)
        });
        let walk = |at: &Vec3| {
            s.nav.path_between(me, *at).is_some_and(|way| {
                let length: f32 = way.windows(2).map(|w| (w[1] - w[0]).length()).sum();
                length < OUT_OF_IT * 1.5
            })
        };
        let spot = spots.filter(good).find(walk);
        self.shuts = Some((me, spot.is_some()));
        spot
    }

    /// Whether its commander has stood where he is for a moment.
    fn he_stands(&self, s: &Senses<'_>) -> bool {
        tick_delta(s.tick, self.stood) as f32 * s.dt() > STOOD_SECS
    }

    /// Whether its commander is going somewhere, and not only about where he is.
    fn marches(&self) -> bool {
        self.lead.length() > MARCH_SPEED
    }

    /// The way the squad's places lie round their commander `c`: turned after him, not with
    /// him. He turns a corner, or looks aside, at once; places that did so too swung round
    /// him, and each follower was sent past its way and back.
    fn squad_faces(&mut self, s: &Senses<'_>, c: &Body) -> f32 {
        let (seen, was) = self.faces.unwrap_or((s.tick, c.yaw));
        let off = (c.yaw - was + 180.0).rem_euclid(360.0) - 180.0;
        let stands = c.vel.truncate().length() < 10.0;
        let (secs, rate) = if stands { STILL_TURN } else { MARCH_TURN };
        let now = if tick_delta(s.tick, seen) as f32 * s.dt() > 0.5 {
            c.yaw
        } else {
            let most = rate * s.dt();
            was + (off * (1.0 - (-s.dt() / secs).exp())).clamp(-most, most)
        };
        self.faces = Some((s.tick, now.rem_euclid(360.0)));
        now.rem_euclid(360.0)
    }

    /// One frame of following with nobody to fight.
    fn follow(&mut self, s: &Senses<'_>, commander: &Body, squad: &Squad<'_>) -> Input {
        // Its place is by the way the squad has turned, what it looks at by the way he has.
        let c = &Body {
            yaw: self.squad_faces(s, commander),
            ..*commander
        };
        if c.vel.truncate().length() > 10.0 {
            self.stood = s.tick;
        } else if anim::sits(c.anim) {
            self.stood = s.tick.wrapping_sub(s.hz); // (who sits has stopped)
        }
        self.lead += (c.vel.truncate() - self.lead) * (1.0 - (-s.dt() / LEAD_SECS).exp());
        if squad.may_look && tick_delta(s.tick, self.next_place) >= 0 {
            self.looked = true;
            self.next_place = s.tick.wrapping_add(PICK_EVERY);
            self.place = self.choose_place(s, c, squad.taken);
            // (One trace, and a search only out of his sight: in the open it stands in it.)
            self.walled = self.place.is_none()
                && !in_sight(s.world, c, s.pos())
                && s.nav.reachable(s.pos(), c.pos);
            let rests = c.vel.truncate().length() < 10.0 && self.place.is_none();
            self.aside = rests.then(|| self.step_aside(s, c)).flatten();
            self.clear = self
                .place
                .and_then(|i| place_of(s.nav, c, i))
                .is_some_and(|at| s.nav.walkable_line(s.world, s.pos(), at));
        }
        let me = s.pos();
        let place = self
            .place
            .and_then(|i| place_of(s.nav, c, i))
            .or(self.aside);
        let marches = self.marches();
        let (goal, near, arrive) = match place {
            Some(at) if self.aside == Some(at) => (at, 12.0, 6.0),
            Some(at) if marches => (at, SETS_OUT, 24.0),
            Some(at) => (at, 40.0, 24.0),
            // It stands well, or there is no place at all and it keeps within reach; out of
            // his sight (he went into a small room), as near as one who comes to him.
            None if self.walled => (c.pos, 100.0, 100.0),
            None => (c.pos, STAY, 100.0),
        };
        let off = (goal - me).truncate();
        let far = off.length();
        let own = (s.sheet.derived.max_speed * s.me.statuses.speed_scale()).max(1.0);
        // Beside him on the march it goes as he goes, and mends what it is off its place on
        // the way: it falls in instead of running up and standing still by turns.
        let falls_out = match (self.beside, self.clear) {
            (_, true) => OPEN_OUT,
            (true, false) => FALLS_OUT,
            (false, false) => near,
        };
        self.beside = marches && place.is_some() && far < falls_out;
        // (Told on its way that it stands well where it is, it stands.)
        let on_the_way = self.going && place.is_some();
        self.going = self.beside || far > if on_the_way { arrive } else { near };
        if self.beside {
            self.looks = commander.yaw;
            self.fighter
                .march(s, (abreast(self.lead, off) / own).extend(0.0))
        } else if self.going {
            self.looks = commander.yaw;
            let speed = c.vel.truncate().length() + (far - arrive) * CATCH_UP;
            let pace = (speed / own).clamp(LEAST_PACE, 1.0);
            self.fighter.amble(s, goal, arrive * 0.5, pace)
        } else if anim::sits(c.anim) {
            // The commander rests, and its squad with it (SKILLS.md 2).
            self.fighter.sit(s)
        } else {
            let turned = (commander.yaw - self.looks + 180.0).rem_euclid(360.0) - 180.0;
            if turned.abs() > GLANCE_DEG && self.he_stands(s) {
                self.looks = commander.yaw;
            }
            self.fighter.stand(s, self.looks)
        }
    }

    fn heals(&mut self, id: EntityId, now: Tick) {
        self.healed = Some((id, now));
        self.doing = Doing::Heal(id);
    }

    #[cfg(test)]
    pub(crate) fn fighter_minds(&mut self, him: EntityId) {
        self.fighter.courtesy.to = Some(him);
    }

    /// One frame of coming straight back to its commander, whatever it was at.
    pub fn come_back(&mut self, s: &Senses<'_>, c: &Body) -> Input {
        if self.order != Order::Follow {
            self.set_order(Order::Follow, s.pos(), s.tick);
        }
        (self.target, self.place, self.doing) = (None, None, Doing::Follow);
        // To a spot just past him, round him: it stops on his side of a line he may not cross,
        // however near it he stands, and neither in him nor short of him.
        let past = (c.pos - s.pos()).truncate().normalize_or_zero().extend(0.0) * PAST_HIM;
        let goal = s.nav.floor_near(c.pos + past).unwrap_or(c.pos);
        self.fighter.go(s, goal, 16.0).0
    }

    /// One frame.
    pub fn think(&mut self, s: &Senses<'_>, squad: &Squad<'_>) -> Input {
        self.looked = false;
        self.fighter.courtesy.to = squad.commander.map(|c| c.id);
        let me = s.pos();
        let party = s.party;
        let my_id = s.id;
        let ordered = self.attack_order();
        let team = s.team;
        let ally = move |b: &Body| b.party == party && b.id != my_id;
        let foes = squad.foes;
        let hostile = move |b: &Body| {
            b.party != party
                && (foes.contains(&b.id)
                    || ordered == Some(b.id)
                    || (team != 0 && b.team != 0 && b.team != team && b.creature.is_none()))
        };

        // An Attack order ends with its target, or when the target has been lost too long.
        if let Order::Attack(id) = self.order {
            let alive = s.body(id).is_some_and(|b| b.alive);
            let lost = tick_delta(s.tick, self.target_seen) > s.ticks(LOST_MS) as i32;
            if !alive || lost {
                self.order = self.standing;
                self.target = None;
                self.next_pick = s.tick;
            }
        }

        // A MoveTo in progress: walk, do not fight.
        if let Order::MoveTo(point) = self.order
            && self.post.is_none()
        {
            let (input, arrived) = self.fighter.go(s, point, 24.0);
            if arrived || s.nav.floor_near(point).is_none() {
                self.post = Some(me);
            }
            self.doing = Doing::Move;
            return input;
        }

        // Choose what to fight (and for a healer, whom to mend), a few times a second.
        if tick_delta(s.tick, self.next_pick) >= 0 {
            self.next_pick = s.tick.wrapping_add(PICK_EVERY);
            self.opened = None;
            if let Some(id) = ordered {
                self.target = Some(id);
            } else {
                let near_post = |b: &Body| match (self.order, self.post) {
                    (Order::Hold | Order::MoveTo(_), Some(post)) => {
                        (b.pos - post).truncate().length() <= HOLD_RADIUS + 520.0
                    }
                    _ => true,
                };
                // Nearest to the commander for a tank (it peels), nearest to itself otherwise.
                let anchor = match (self.role, squad.commander) {
                    (Role::Tank, Some(c)) => c.pos,
                    _ => me,
                };
                let mut candidates: Vec<(f32, &Body)> = s
                    .bodies
                    .iter()
                    .filter(|b| b.alive && hostile(b) && s.dist(b) <= SIGHT && near_post(b))
                    .map(|b| ((b.pos - anchor).length() + s.dist(b) * 0.25, b))
                    .collect();
                candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
                // Keep the current target while it is still a candidate and seen: no dithering.
                let keep = self
                    .target
                    .and_then(|id| candidates.iter().find(|(_, b)| b.id == id))
                    .filter(|(_, b)| s.sees(b))
                    .map(|(_, b)| b.id);
                self.target = keep.or_else(|| {
                    candidates
                        .iter()
                        .take(3)
                        .find(|(_, b)| s.sees(b))
                        .map(|(_, b)| b.id)
                        // Unseen but known: go and look.
                        .or(candidates.first().map(|(_, b)| b.id))
                });
            }
        }
        // Taunted (MATRIX.md 8): the taunter is the one to fight while it lasts.
        if let Some(by) = s.taunted_by() {
            self.target = Some(by);
        }
        let target = self.target.and_then(|id| s.body(id)).filter(|b| b.alive);
        if let Some(t) = target
            && self.fighter.sees(s, t)
        {
            self.target_seen = s.tick;
        }
        self.doing = match self.healed {
            Some((id, at)) if tick_delta(s.tick, at) < s.ticks(HEALS_FOR_MS) as i32 => {
                Doing::Heal(id)
            }
            _ => self.doing_now(s, squad),
        };

        // The healer's first duty, while anyone of the party is hurt and in reach; its own
        // wounds it can only answer with a circle at its feet (a dart cannot hit its shooter).
        if self.role == Role::Heal {
            let patient = s
                .bodies
                .iter()
                .filter(|b| b.alive && b.party == party && b.id != my_id)
                .filter(|b| s.dist(b) < SIGHT)
                .filter_map(|b| Some((b.health_for(party)?, b)))
                .filter(|(h, _)| *h < 800)
                .min_by_key(|(h, _)| *h);
            let own = (s.health_frac() * 1000.0) as u16;
            if own < 500
                && patient.is_none_or(|(h, _)| own < h)
                && let Some(input) = self.fighter.circle_self(s)
            {
                self.heals(my_id, s.tick);
                return input;
            }
            // It heals while it can, and says so while it does (B-12: "heals Frostweaver", with
            // no MP left, for a minute and a half). Without MP it sits as soon as no fight is
            // on, and gets up with enough for the rest of them.
            let able = self.fighter.can_mend(s);
            self.spent = !able || self.spent && s.me.focus < s.sheet.derived.focus * 0.5;
            // (And only while he stays: who follows him does not sit down behind him.)
            let stays = |c: &Body| (c.pos - me).truncate().length() < RESTS_BY;
            let peace = squad.foes.is_empty()
                && squad.on_him.is_empty()
                && squad.commander.is_none_or(stays);
            if let Some((_, patient)) = patient {
                if self.spent && peace {
                    self.doing = Doing::Rests;
                    return self.fighter.sit(s);
                }
                if able {
                    self.heals(patient.id, s.tick);
                    return self.fighter.mend(s, patient, &hostile);
                }
                self.doing = Doing::Spent;
            }
        }

        // The squad's heavy goes in first: while a heavy ally is on its way to a target that
        // nobody of the party is fighting at arm's length yet, the others stay where the
        // target cannot see them (how far a creature sees is in the content), and open
        // only once the heavy is on it.
        if self.role != Role::Tank
            && let Some(t) = target
        {
            let engaged = s
                .bodies
                .iter()
                .any(|b| b.alive && b.party == party && (b.pos - t.pos).length() < 150.0);
            let heavy_coming = s.bodies.iter().any(|b| {
                b.alive
                    && b.party == party
                    && b.id != my_id
                    && b.heavy()
                    && (b.pos - t.pos).length() < 1600.0
            });
            if engaged || !heavy_coming {
                self.waited = 0;
            } else if self.waited < s.ticks(WAIT_FOR_HEAVY_MS) {
                let sight = t
                    .creature
                    .and_then(|c| s.pack.creatures.get(c as usize))
                    .map_or(STRANGER_SIGHT, |d| d.sight);
                let keep = sight + 60.0;
                let d = s.dist(t);
                // Keeping out of its sight on purpose is not losing it: the order stands.
                if d > keep + 80.0 {
                    self.target_seen = s.tick;
                    return self.fighter.go(s, t.pos, keep + 40.0).0;
                }
                // At the edge of its sight, or nearer but with a wall between: wait there,
                // not for ever (a heavy that never arrives is no reason to stand around).
                // Seen in the open, waiting is over.
                if d >= keep || !self.fighter.sees(s, t) {
                    self.target_seen = s.tick;
                    self.waited = self.waited.saturating_add(1);
                    return self.fighter.idle(s, Some(t.centre()));
                }
            }
        }

        // A healer whose kit cannot hurt at range does not wade in with a staff: with nobody
        // to mend it keeps its distance, near its place in the formation.
        if self.role == Role::Heal
            && !self.fighter.plan.shoots()
            && let Some(t) = target
        {
            // Behind the fight, not behind the commander: where its darts reach the squad
            // and the target's swings do not reach it.
            let place = match self.post {
                Some(post) => post,
                None => t.pos + (me - t.pos).truncate().extend(0.0).normalize_or_zero() * 380.0,
            };
            return self.fighter.stay_back(s, &hostile, place, 300.0);
        }

        // The fight is on and is its commander's to win: a tank goes up to the foe with its
        // guard up, beside the way between the two, and the others stay by him.
        if target.is_none()
            && self.role == Role::Tank
            && let (Order::Follow, Some(c)) = (self.order, squad.commander)
            && let Some(foe) = nearest(s, squad.on_him)
        {
            self.place = None;
            return self.fighter.hold_the_line(s, foe, c);
        }

        match (target, self.order, self.post) {
            (Some(t), order, post) => {
                self.place = None;
                let tether = match (order, post) {
                    (Order::Hold | Order::MoveTo(_), Some(p)) => Some((p, HOLD_RADIUS)),
                    _ => None,
                };
                let shoots = self.fighter.plan.shoots();
                let range = match self.role {
                    Role::Tank => 0.0,
                    Role::Heal => RANGE,
                    _ if shoots && self.fighter.plan.reach() < 70.0 => RANGE,
                    Role::Scout if shoots => RANGE * 0.85,
                    _ => 0.0,
                };
                // The foe he faces, and the way to it.
                let lane = squad.commander.filter(|c| c.alive).and_then(|c| {
                    let faced = |b: &&Body| {
                        let to = (b.pos - c.pos).truncate().normalize_or_zero();
                        c.facing().truncate().dot(to) > FACES
                    };
                    let foes = s.bodies.iter().filter(|b| b.alive && hostile(b));
                    let foe = foes.filter(faced).min_by(|a, b| {
                        (a.pos - c.pos)
                            .length()
                            .total_cmp(&(b.pos - c.pos).length())
                    });
                    foe.map(|foe| (c.pos, foe.pos))
                });
                let spared =
                    |b: &Body| ally(b) || (b.id != my_id && b.creature.is_none() && !hostile(b));
                self.fighter.fight(
                    s,
                    &Engage {
                        target: t,
                        tether,
                        within: &[],
                        flank: self.role != Role::Tank,
                        range,
                        artillery: None,
                        lane,
                        ally: &spared,
                        hostile: &hostile,
                    },
                )
            }
            (None, Order::Hold | Order::MoveTo(_), Some(post)) => {
                if (me - post).truncate().length() > 40.0 {
                    self.fighter.go(s, post, 24.0).0
                } else {
                    self.fighter.idle(s, None)
                }
            }
            (None, _, _) => match squad.commander {
                Some(c) => self.follow(s, c, squad),
                None => self.fighter.idle(s, None),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::ZoneView;
    use gm_core::collide::BoxWorld;
    use gm_core::fixture::FixtureWorld;
    use gm_core::sim::{Zone, buttons, test_content};
    use gm_core::tick::TickRate;

    #[test]
    fn no_place_is_in_the_commander_s_way() {
        for (ahead, right) in PLACES.into_iter().chain(ARRIVALS) {
            assert!(!in_the_way(ahead, right), "({ahead}, {right})");
        }
        // Nobody appears ahead of him.
        assert!(ARRIVALS.iter().all(|(ahead, _)| *ahead <= 0.0));
        // What the players saw (2026-12-24): the tank before the body, the caster by the
        // camera, somebody between the two.
        assert!(in_the_way(90.0, 0.0));
        assert!(in_the_way(-50.0, 70.0));
        assert!(in_the_way(-140.0, 0.0));
        assert!(in_the_way(0.0, 20.0), "inside him");
        // No two of a squad's places are in each other.
        for (i, a) in PLACES.iter().enumerate() {
            for b in &PLACES[..i] {
                assert!((a.0 - b.0).hypot(a.1 - b.1) > 40.0, "{a:?} {b:?}");
            }
        }
    }

    /// A squad of three round a commander who stands at `at` facing +x, after four seconds:
    /// where each stands, as he sees it.
    fn squad_round(world: &BoxWorld, at: Vec3, starts: [Vec3; 3]) -> Vec<(Vec3, (f32, f32))> {
        squad_round_facing(world, at, 0.0, starts)
    }

    /// The same round one who faces `yaw`.
    fn squad_round_facing(
        world: &BoxWorld,
        at: Vec3,
        yaw: f32,
        starts: [Vec3; 3],
    ) -> Vec<(Vec3, (f32, f32))> {
        squad_round_told(world, at, yaw, starts, &|_| ())
    }

    /// The same, and `told` of every tick when it is over.
    fn squad_round_told(
        world: &dyn CollisionWorld,
        at: Vec3,
        yaw: f32,
        starts: [Vec3; 3],
        told: &dyn Fn(u32),
    ) -> Vec<(Vec3, (f32, f32))> {
        let rate = TickRate::COMBAT;
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let leader = zone.add_player_at(build.clone(), 0, at, yaw);
        let sheet = zone.player(leader).unwrap().sheet.clone();
        let nav = NavGrid::build(world, &[at]);
        let mut squad: Vec<_> = (0..3)
            .map(|i| {
                let id = zone.add_player_at(build.clone(), 0, starts[i], 0.0);
                zone.set_commander(id, leader);
                (id, Companion::new(i as u64, &sheet, 0.0))
            })
            .collect();
        for t in 1..=256 {
            let looks = Input {
                yaw,
                ..Input::default()
            };
            zone.queue_input(leader, t, looks, 0);
            let view = ZoneView::of(&zone, &|_| None);
            for i in 0..squad.len() {
                let taken: Vec<u8> = (0..squad.len())
                    .filter(|j| *j != i)
                    .filter_map(|j| squad[j].1.place())
                    .collect();
                let (id, mind) = &mut squad[i];
                let s = view.senses(&zone, *id, world, &nav).unwrap();
                let commander = s.body(leader).copied();
                let input = mind.think(
                    &s,
                    &Squad {
                        commander: commander.as_ref(),
                        foes: &[],
                        held: &[],
                        on_him: &[],
                        taken: &taken,
                        may_look: true,
                    },
                );
                zone.queue_input(*id, t, input, 0);
            }
            zone.step(world);
            told(t);
        }
        let view = ZoneView::of(&zone, &|_| None);
        let c = view.bodies.iter().find(|b| b.id == leader).unwrap();
        squad
            .iter()
            .map(|(id, _)| zone.player(*id).unwrap().mover.mv.origin)
            .map(|p| (p, seen_from(c, p)))
            .collect()
    }

    #[test]
    fn followers_clear_the_way_and_the_view() {
        let at = Vec3::new(0.0, 0.0, 24.0);
        // The tank before him, one behind him and one by the camera.
        let starts = [
            at + Vec3::X * 90.0,
            at - Vec3::X * 90.0,
            at + Vec3::new(-110.0, -40.0, 0.0),
        ];
        for (_, (ahead, right)) in squad_round(&BoxWorld::floor(), at, starts) {
            assert!(!in_the_way(ahead, right), "({ahead}, {right})");
            assert!(ahead.hypot(right) < STAY, "({ahead}, {right})");
        }
    }

    #[test]
    fn followers_leave_a_doorway_free() {
        // A wall at x = 0 with an opening 60 wide, under two bodies; he stands in the room
        // before it, close enough that places of his are in the opening and beyond.
        let mut world = BoxWorld::floor();
        world.push(
            Vec3::new(-16.0, -2000.0, 0.0),
            Vec3::new(16.0, -30.0, 200.0),
        );
        world.push(Vec3::new(-16.0, 30.0, 0.0), Vec3::new(16.0, 2000.0, 200.0));
        let door = Vec3::new(0.0, 0.0, 24.0);
        for at in [Vec3::new(-60.0, 130.0, 24.0), Vec3::new(-100.0, 0.0, 24.0)] {
            // The first of them stands in the doorway.
            let starts = [door, at - Vec3::X * 90.0, at - Vec3::X * 180.0];
            for (p, (ahead, right)) in squad_round(&world, at, starts) {
                assert!(!in_a_doorway(&world, p), "from {at}: {p}");
                assert!(!in_the_way(ahead, right), "from {at}: ({ahead}, {right})");
            }
        }
    }

    /// Whether somebody else can walk from `from` to `to` between the walls and the bodies
    /// that stand at `bodies`: over the places a hull fits, four units apart.
    fn stands_clear(world: &BoxWorld, bodies: &[Vec3], from: Vec3, to: Vec3) -> bool {
        let fits = |at: Vec3| {
            !world.trace(Hull::Player, at, at).start_solid
                && bodies
                    .iter()
                    .all(|b| (*b - at).truncate().abs().max_element() >= 32.0)
        };
        let step = |(x, y): (i32, i32)| from + Vec3::new(x as f32, y as f32, 0.0) * 4.0;
        let (mut seen, mut open) = (std::collections::HashSet::new(), vec![(0_i32, 0_i32)]);
        while let Some((x, y)) = open.pop() {
            if x.abs().max(y.abs()) > 200 || !seen.insert((x, y)) || !fits(step((x, y))) {
                continue;
            }
            if (step((x, y)) - to).truncate().length() < 16.0 {
                return true;
            }
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        false
    }

    /// Where every spot in its reach shuts the way (a passage 100 wide), it stays, and does not
    /// look for another every eighth of a second: a hundred spots, each asked a hundred traces.
    #[test]
    fn a_squad_that_finds_no_better_spot_looks_once() {
        let mut world = BoxWorld::floor();
        for y in [[-600.0, -50.0], [50.0, 600.0]] {
            world.push(
                Vec3::new(-2000.0, y[0], 0.0),
                Vec3::new(2000.0, y[1], 200.0),
            );
        }
        let rate = TickRate::COMBAT;
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let at = |x: f32| Vec3::new(x, 0.0, 24.0);
        let leader = zone.add_player_at(build.clone(), 0, at(0.0), 0.0);
        let me = zone.add_player_at(build, 0, at(-60.0), 0.0);
        let sheet = zone.player(me).unwrap().sheet.clone();
        let mut mind = Companion::new(1, &sheet, 0.0);
        let nav = NavGrid::build(&world, &[at(0.0)]);
        let view = ZoneView::of(&zone, &|_| None);
        let s = view.senses(&zone, me, &world, &nav).unwrap();
        assert!(s.body(leader).is_some() && shuts_a_way(&world, s.pos()));
        assert_eq!(mind.step_aside(&s, s.body(leader).unwrap()), None);
        assert_eq!(mind.shuts, Some((s.pos(), false)), "it has its answer");
        assert_eq!(mind.step_aside(&s, s.body(leader).unwrap()), None);
    }

    /// A world that counts what it is asked.
    struct Asked<'a> {
        world: FixtureWorld<'a, BoxWorld>,
        sweeps: std::cell::Cell<usize>,
    }

    impl CollisionWorld for Asked<'_> {
        fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> gm_core::trace::Trace {
            self.sweeps.set(self.sweeps.get() + 1);
            self.world.trace(hull, start, end)
        }

        fn fixture_boxes(&self) -> &[Aabb] {
            self.world.fixture_boxes()
        }
    }

    /// Whether a place by a commander who stands shuts a way is asked of the walls once, and
    /// again when the place moves or a door opens or shuts (2026-12-26: a raid that stood at a
    /// door asked it of every place eight times a second).
    #[test]
    fn whether_a_place_shuts_a_way_is_asked_once() {
        // A wall along y = 0, and a door's leaf that stands out from it, 100 from the next.
        let mut world = BoxWorld::floor();
        world.push(Vec3::new(-2000.0, 0.0, 0.0), Vec3::new(2000.0, 32.0, 200.0));
        let leaf = [Aabb::new(
            Vec3::new(-200.0, -132.0, 0.0),
            Vec3::new(200.0, -100.0, 200.0),
        )];
        let round = |solids| Asked {
            world: FixtureWorld {
                base: &world,
                solids,
            },
            sweeps: Default::default(),
        };
        let (open, shut) = (round(&[]), round(&leaf));
        let at = Vec3::new(0.0, -50.0, 24.0);
        let mut ways = Ways::default();
        assert!(!ways.shut(&open, 3, at));
        let first = open.sweeps.get();
        assert!(first > 50, "{first} sweeps");
        for _ in 0..100 {
            assert!(!ways.shut(&open, 3, at));
        }
        assert_eq!(open.sweeps.get(), first, "it has its answer");
        // Another place is another question, and so is the same one a hair further on.
        assert!(!ways.shut(&open, 4, at) && open.sweeps.get() == 2 * first);
        assert!(!ways.shut(&open, 3, at + Vec3::X * 0.01) && open.sweeps.get() > 2 * first);
        // The leaf is there: it is asked anew, once, and so when it is gone again.
        assert!(ways.shut(&shut, 3, at));
        let once = shut.sweeps.get();
        assert!(once > 0 && ways.shut(&shut, 3, at) && shut.sweeps.get() == once);
        assert!(!ways.shut(&open, 3, at));
    }

    /// A squad at rest beside a wall costs next to nothing: what each of the three asks of the
    /// walls in a second in which nobody moves.
    #[test]
    fn a_squad_round_one_who_stands_asks_little() {
        let mut world = BoxWorld::floor();
        world.push(
            Vec3::new(-2000.0, 60.0, 0.0),
            Vec3::new(2000.0, 92.0, 200.0),
        );
        let asked = Asked {
            world: FixtureWorld {
                base: &world,
                solids: &[],
            },
            sweeps: Default::default(),
        };
        let at = Vec3::new(0.0, 0.0, 24.0);
        let per_second = std::cell::RefCell::new(Vec::new());
        let starts = [90.0, -90.0, -140.0].map(|x| at + Vec3::X * x);
        squad_round_told(&asked, at, 0.0, starts, &|t| {
            if t % 64 == 0 {
                per_second.borrow_mut().push(asked.sweeps.replace(0));
            }
        });
        // (6256 with every place asked of the walls each time; what is left is the four bodies'
        // own steps and the lines to the places.)
        let last = per_second.into_inner().pop().unwrap();
        assert!(last < 1000, "{last} sweeps in the last second");
    }

    /// The Antechamber's shrine stands in an alcove, 224 by 128, with a way in 92 wide, and
    /// a player who sat down at it had his squad in the way in: nobody else came to the
    /// shrine (2026-12-24, the gates' bots). A squad at rest leaves a way by.
    #[test]
    fn a_squad_at_rest_leaves_a_way_in_open_to_others() {
        let mut world = BoxWorld::floor();
        let mut wall = |x: [f32; 2], y: [f32; 2]| {
            world.push(Vec3::new(x[0], y[0], 0.0), Vec3::new(x[1], y[1], 200.0));
        };
        // The room (y < 0), the wall with the way in (x 0 to 92), the alcove behind it.
        wall([92.0, 700.0], [0.0, 32.0]);
        wall([-600.0, 0.0], [0.0, 160.0]);
        wall([224.0, 700.0], [0.0, 160.0]);
        wall([-600.0, 700.0], [160.0, 200.0]);
        let (room, shrine) = (Vec3::new(46.0, -140.0, 24.0), Vec3::new(128.0, 112.0, 24.0));
        // (The shrine is in reach from 120 units off: as far as another has to come.)
        let there = Vec3::new(46.0, 60.0, 24.0);
        assert!(stands_clear(&world, &[], room, there), "the scene is open");
        let mut shut = Vec::new();
        for at in [
            shrine,
            Vec3::new(190.0, 90.0, 24.0),
            Vec3::new(170.0, 60.0, 24.0),
        ] {
            for yaw in [0.0, 90.0, 180.0, 270.0] {
                let starts = [-20.0, 16.0, 60.0].map(|y| Vec3::new(46.0, y - 40.0, 24.0));
                let round = squad_round_facing(&world, at, yaw, starts);
                let mut bodies: Vec<Vec3> = round.iter().map(|(p, _)| *p).collect();
                bodies.push(at);
                if !stands_clear(&world, &bodies, room, there) {
                    shut.push(format!("he at {at} facing {yaw}: {bodies:?}"));
                }
            }
        }
        assert!(shut.is_empty(), "nobody comes by:\n{}", shut.join("\n"));
    }

    #[test]
    fn followers_wait_above_a_stair_and_not_on_it() {
        // A room 64 up, a flight of steps out of it down a passage 192 wide; he stands at
        // its foot (the dungeon's Gate and the stair to the Hall).
        let mut world = BoxWorld::floor();
        world.push(
            Vec3::new(-2000.0, -2000.0, 0.0),
            Vec3::new(0.0, 2000.0, 64.0),
        );
        for (x, top) in [(0.0, 48.0), (48.0, 32.0), (96.0, 16.0)] {
            world.push(Vec3::new(x, -96.0, 0.0), Vec3::new(x + 48.0, 96.0, top));
        }
        world.push(Vec3::new(0.0, 96.0, 0.0), Vec3::new(600.0, 2000.0, 400.0));
        world.push(Vec3::new(0.0, -2000.0, 0.0), Vec3::new(600.0, -96.0, 400.0));
        let at = Vec3::new(210.0, 0.0, 24.0);
        let starts = [-40.0, -90.0, -140.0].map(|x| Vec3::new(x, 0.0, 88.0));
        for (p, _) in squad_round(&world, at, starts) {
            assert!(p.x < 0.0 && !in_a_doorway(&world, p), "{p}");
        }
    }

    /// Three followers of a commander who walks as `lead` says (his yaw and his push, a
    /// tick), begun behind him: a tick at a time, the way each faced and how fast it went,
    /// from two seconds on (they fall in till then).
    fn following(ticks: u32, lead: impl Fn(u32) -> (f32, f32)) -> Vec<Vec<(f32, f32)>> {
        let rate = TickRate::COMBAT;
        let world = BoxWorld::floor();
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let at = |i: usize| Vec3::new(-80.0 * i as f32, 0.0, 24.0);
        let leader = zone.add_player_at(build.clone(), 0, at(0), 0.0);
        let sheet = zone.player(leader).unwrap().sheet.clone();
        let nav = NavGrid::build(&world, &[at(0)]);
        let mut squad: Vec<_> = (1..4)
            .map(|i| {
                let id = zone.add_player_at(build.clone(), 0, at(i), 0.0);
                zone.set_commander(id, leader);
                (id, Companion::new(i as u64, &sheet, 0.0), Vec::new())
            })
            .collect();
        for t in 1..=ticks {
            let (yaw, forward) = lead(t);
            let input = Input {
                yaw,
                forward,
                ..Input::default()
            };
            zone.queue_input(leader, t, input, 0);
            let view = ZoneView::of(&zone, &|_| None);
            for i in 0..squad.len() {
                let taken: Vec<u8> = (0..squad.len())
                    .filter(|j| *j != i)
                    .filter_map(|j| squad[j].1.place())
                    .collect();
                let (id, mind, _) = &mut squad[i];
                let s = view.senses(&zone, *id, &world, &nav).unwrap();
                let commander = s.body(leader).copied();
                let squad = Squad {
                    commander: commander.as_ref(),
                    foes: &[],
                    held: &[],
                    on_him: &[],
                    taken: &taken,
                    may_look: true,
                };
                let input = mind.think(&s, &squad);
                zone.queue_input(*id, t, input, 0);
            }
            zone.step(&world);
            for (id, _, told) in &mut squad {
                let m = &zone.player(*id).unwrap().mover;
                if t > 2 * rate.hz() {
                    told.push((m.yaw, m.mv.velocity.truncate().length()));
                }
            }
        }
        squad.into_iter().map(|s| s.2).collect()
    }

    #[test]
    fn a_follower_neither_twitches_nor_stops_and_starts() {
        // How often a body turned more than half a degree and back within 300 ms, and how
        // often it stopped for less than a third of a second or set off for as little.
        let faults = |told: &[(f32, f32)]| {
            let mut line = vec![told[0].0];
            for (yaw, _) in told {
                let last = *line.last().unwrap();
                line.push(last + (yaw - last + 180.0).rem_euclid(360.0) - 180.0);
            }
            let (mut twitches, mut at) = (0, 1);
            while at + 1 < line.len() {
                let back = (at.saturating_sub(19)..at).any(|a| {
                    (at + 1..(a + 20).min(line.len())).any(|c| {
                        let (there, back) = (line[at] - line[a], line[at] - line[c]);
                        there * back > 0.0 && there.abs().min(back.abs()) > 0.5
                    })
                });
                twitches += back as u32;
                // (The ticks round a twitch are the same one.)
                at += if back { 20 } else { 1 };
            }
            let mut blips = 0;
            let mut since = (told[0].1 > 10.0, 0);
            for (t, (_, speed)) in told.iter().enumerate() {
                let going = *speed > 10.0;
                if going != since.0 {
                    blips += (since.1 > 0 && t - since.1 < 21) as u32;
                    since = (going, t);
                }
            }
            (twitches, blips)
        };
        let secs = |t: u32| t as f32 / 64.0;
        // (Before 2026-12-24 straight on, at a walk, in a circle, there and back: 1, 2, 39 and
        // 16 twitches at most; round corners, the box and aside till the 25th: 9, 24 and 6.
        // There and back the places round him change sides, and a follower turns to its new
        // one and back with him.)
        type Lead = fn(f32) -> (f32, f32);
        let walks: [(&str, u32, Lead); 8] = [
            // (As somebody looks about a room: half a second this way, half a second that.)
            ("about in a room", 6, |s| match s % 4.6 {
                t if t < 0.75 => (180.0, 1.0),
                t if t < 1.45 => (90.0, 1.0),
                t if t < 2.0 => (0.0, 1.0),
                t if t < 2.4 => (270.0, 0.0),
                t if t < 3.0 => (270.0, 1.0),
                _ => (270.0, 0.0),
            }),
            ("round corners", 2, |s| {
                ((s / 2.0) as u32 as f32 * 90.0 % 360.0, 1.0)
            }),
            ("round a small box", 4, |s| {
                ((s / 0.7) as u32 as f32 * 90.0 % 360.0, 1.0)
            }),
            ("a look aside on the way", 4, |s| {
                (if s % 3.0 < 0.5 { 60.0 } else { 0.0 }, 1.0)
            }),
            ("straight on", 0, |_| (0.0, 1.0)),
            ("at a walk", 0, |_| (0.0, 0.5)),
            ("in a circle", 0, |s| (s * 40.0 % 360.0, 1.0)),
            ("on and off, there and back", 8, |s| {
                let leg = (s / 2.0) as u32;
                (
                    if leg % 4 < 2 { 0.0 } else { 180.0 },
                    if s % 2.0 < 1.5 { 1.0 } else { 0.0 },
                )
            }),
        ];
        for (how, most, lead) in walks {
            let all = following(14 * 64, |t| lead(secs(t)));
            for (i, told) in all.iter().enumerate() {
                let (twitches, blips) = faults(told);
                let what = format!("{how}, follower {i}: {twitches} twitches, {blips} blips");
                assert!(twitches <= most && blips <= 2, "{what}");
            }
        }
    }

    #[test]
    fn a_squad_sits_when_its_commander_does() {
        let rate = TickRate::COMBAT;
        let world = BoxWorld::floor();
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let at = |x: f32| Vec3::new(x, 0.0, 24.0);
        let leader = zone.add_player_at(build.clone(), 0, at(0.0), 0.0);
        let me = zone.add_player_at(build, 0, at(-50.0), 0.0);
        let sheet = zone.player(me).unwrap().sheet.clone();
        let mut mind = Companion::new(1, &sheet, 0.0);
        let nav = NavGrid::build(&world, &[at(0.0)]);
        for t in 1..=96 {
            let sit = Input {
                buttons: if t == 8 { buttons::SIT } else { 0 },
                ..Input::default()
            };
            zone.queue_input(leader, t, sit, 0);
            let view = ZoneView::of(&zone, &|_| None);
            let s = view.senses(&zone, me, &world, &nav).unwrap();
            let commander = s.body(leader).copied();
            let squad = Squad {
                commander: commander.as_ref(),
                foes: &[],
                held: &[],
                on_him: &[],
                taken: &[],
                may_look: true,
            };
            let input = mind.think(&s, &squad);
            zone.queue_input(me, t, input, 0);
            zone.step(&world);
        }
        assert!(zone.player(leader).unwrap().mover.seated());
        assert!(
            zone.player(me).unwrap().mover.seated(),
            "it sat with its commander"
        );
    }

    /// A body that cannot sit at the first press (it still falls) presses again: held, the
    /// button is one press, and a companion or a raider stood through a whole rest.
    #[test]
    fn who_cannot_sit_yet_sits_as_soon_as_it_can() {
        let rate = TickRate::COMBAT;
        let world = BoxWorld::floor();
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let me = zone.add_player_at(build, 0, Vec3::new(0.0, 0.0, 200.0), 0.0);
        let sheet = zone.player(me).unwrap().sheet.clone();
        let mut fighter = Fighter::new(1, KitPlan::of(&sheet.kit), 0.0);
        let nav = NavGrid::build(&world, &[Vec3::new(0.0, 0.0, 24.0)]);
        for t in 1..=96 {
            let view = ZoneView::of(&zone, &|_| None);
            let s = view.senses(&zone, me, &world, &nav).unwrap();
            let input = fighter.sit(&s);
            zone.queue_input(me, t, input, 0);
            zone.step(&world);
        }
        assert!(zone.player(me).unwrap().mover.seated());
    }

    /// LOOK.md 3.1: what a companion says it does is what it does: it fights whom it goes
    /// for, holds back from whom its commander is to open the fight on, heals a wounded
    /// one, keeps a post; it is with its commander only when none of these is so.
    /// A room as small as the porter's lodge (216 by 120 inside, walls 20 thick, x 0..216, y
    /// 0..120) with one door in its north wall one cell of the grid wide (x 152..200: a body
    /// fits there only on the cell centre at 176), the court north of it and open ground
    /// south of it too, round either end (TB-342).
    fn small_room() -> BoxWorld {
        let mut world = BoxWorld::floor();
        let wall = |world: &mut BoxWorld, x: (f32, f32), y: (f32, f32)| {
            world.push(Vec3::new(x.0, y.0, 0.0), Vec3::new(x.1, y.1, 160.0));
        };
        wall(&mut world, (-20.0, 236.0), (-20.0, 0.0));
        wall(&mut world, (-20.0, 0.0), (0.0, 120.0));
        wall(&mut world, (216.0, 236.0), (0.0, 120.0));
        wall(&mut world, (-20.0, 152.0), (120.0, 140.0));
        wall(&mut world, (200.0, 236.0), (120.0, 140.0));
        world
    }

    /// Where a commander stood, and for each of his squad where it was while he stood and
    /// the spot it rests at out of a narrow way ([`walked_after`]).
    type Walked = (Vec3, Vec<(Vec<Vec3>, Option<Vec3>)>);

    /// Three followers, begun behind a commander who walks `route` (turned to each point in
    /// turn) and then stands facing `faces` for `stands` ticks: where he stood, and for each
    /// where it was while he stood and the spot it rests at out of a narrow way, if any.
    fn walked_after(
        world: &BoxWorld,
        route: &[Vec3],
        faces: f32,
        starts: [Vec3; 3],
        stands: u32,
    ) -> Walked {
        let rate = TickRate::COMBAT;
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let leader = zone.add_player_at(build.clone(), 0, route[0], faces);
        let sheet = zone.player(leader).unwrap().sheet.clone();
        let nav = NavGrid::build(world, &[route[0]]);
        let mut squad: Vec<_> = (0..3)
            .map(|i| {
                let id = zone.add_player_at(build.clone(), 0, starts[i], faces);
                zone.set_commander(id, leader);
                (id, Companion::new(i as u64, &sheet, faces), Vec::new())
            })
            .collect();
        let (mut next, mut stood) = (1, 0);
        for t in 1..=64 * 60 {
            let me = zone.player(leader).unwrap().mover.mv.origin;
            while next < route.len() && (route[next] - me).truncate().length() < 12.0 {
                next += 1;
            }
            let input = match route.get(next) {
                Some(to) => Input {
                    yaw: (to.y - me.y).atan2(to.x - me.x).to_degrees(),
                    forward: 1.0,
                    ..Input::default()
                },
                None => Input {
                    yaw: faces,
                    ..Input::default()
                },
            };
            zone.queue_input(leader, t, input, 0);
            let view = ZoneView::of(&zone, &|_| None);
            for i in 0..squad.len() {
                let taken: Vec<u8> = (0..squad.len())
                    .filter(|j| *j != i)
                    .filter_map(|j| squad[j].1.place())
                    .collect();
                let (id, mind, _) = &mut squad[i];
                let s = view.senses(&zone, *id, world, &nav).unwrap();
                let commander = s.body(leader).copied();
                let input = mind.think(
                    &s,
                    &Squad {
                        commander: commander.as_ref(),
                        foes: &[],
                        held: &[],
                        on_him: &[],
                        taken: &taken,
                        may_look: true,
                    },
                );
                zone.queue_input(*id, t, input, 0);
            }
            zone.step(world);
            if next >= route.len() {
                for (id, _, were) in &mut squad {
                    were.push(zone.player(*id).unwrap().mover.mv.origin);
                }
                stood += 1;
                if stood == stands {
                    break;
                }
            }
        }
        assert_eq!(stood, stands, "he never got to the end of his way");
        let him = zone.player(leader).unwrap().mover.mv.origin;
        let were = squad.into_iter().map(|(_, m, were)| (were, m.aside));
        (him, were.collect())
    }

    #[test]
    fn by_a_small_room_the_squad_waits_in_his_sight_and_leaves_with_him() {
        // The porter's lodge (TB-342): from the court in at the door and to the room's back,
        // facing the back wall. The room is a narrow way (120 across, under NARROW): nobody
        // rests in it, and the squad waits by its door. They kept places of his beyond its
        // walls, up to 380 off in the court, and once one walked round to a place beyond the
        // back wall.
        let world = small_room();
        let route = [
            Vec3::new(176.0, 420.0, 24.0),
            Vec3::new(176.0, 170.0, 24.0),
            Vec3::new(176.0, 80.0, 24.0),
            Vec3::new(110.0, 40.0, 24.0),
        ];
        let starts = [
            Vec3::new(176.0, 520.0, 24.0),
            Vec3::new(100.0, 520.0, 24.0),
            Vec3::new(250.0, 520.0, 24.0),
        ];
        let eye = |p: Vec3| p + Vec3::Z * 24.0;
        let (him, were) = walked_after(&world, &route, 270.0, starts, 64 * 8);
        let seen = |p: Vec3| world.trace(Hull::Point, eye(him), eye(p)).fraction >= 1.0;
        for (i, (at, aside)) in were.iter().enumerate() {
            let last = *at.last().unwrap();
            // In his sight by the door, or at (or by) the spot the rule sends one with no
            // place at rest to: out of every narrow way, as near as it can walk to.
            let rests =
                aside.is_some_and(|a| !shuts_a_way(&world, a) && (a - last).length() < 48.0);
            assert!(
                (seen(last) || rests) && (last - him).length() < STAY,
                "follower {i} ended at {last} (resting at {aside:?}), not by the door"
            );
            let out = at.iter().find(|p| p.y < -20.0);
            assert!(
                out.is_none(),
                "follower {i} went beyond the back wall: {out:?}"
            );
        }
        // And out again with him, back to the court: nobody stays behind in the room.
        let back = [
            him,
            Vec3::new(176.0, 80.0, 24.0),
            Vec3::new(176.0, 380.0, 24.0),
        ];
        let starts = [0, 1, 2].map(|i| *were[i].0.last().unwrap());
        for (i, (at, _)) in walked_after(&world, &back, 90.0, starts, 64 * 6)
            .1
            .iter()
            .enumerate()
        {
            let last = *at.last().unwrap();
            assert!(last.y > 160.0, "follower {i} stayed in the room: {last}");
        }
    }

    /// The place a follower at `me` that held `had` chooses by a commander at `at` facing
    /// `yaw`, the rest of its squad holding `taken`.
    fn place_chosen(
        world: &BoxWorld,
        at: Vec3,
        yaw: f32,
        me: Vec3,
        had: u8,
        taken: &[u8],
    ) -> Option<u8> {
        let rate = TickRate::COMBAT;
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let leader = zone.add_player_at(build.clone(), 0, at, yaw);
        let sheet = zone.player(leader).unwrap().sheet.clone();
        let id = zone.add_player_at(build, 0, me, 0.0);
        zone.set_commander(id, leader);
        let nav = NavGrid::build(world, &[me]);
        let view = ZoneView::of(&zone, &|_| None);
        let s = view.senses(&zone, id, world, &nav).unwrap();
        let c = *s.body(leader).unwrap();
        let mut mind = Companion::new(0, &sheet, 0.0);
        mind.place = Some(had);
        mind.choose_place(&s, &c, taken)
    }

    #[test]
    fn a_place_beyond_a_wall_is_not_kept() {
        // He stands in the small room by its back wall, facing it, and the rest of the squad
        // holds the places in the room: the tank's place ahead of him lies beyond the wall, on
        // open ground a long way round. The tank held it in the court; it does not keep it
        // (it walked round by the gate to it, TB-342).
        let world = small_room();
        let at = Vec3::new(60.0, 30.0, 24.0);
        let me = Vec3::new(176.0, 300.0, 24.0);
        let beyond = beside(at, 270.0, PLACES[0]);
        assert!(beyond.y < -20.0, "{beyond}");
        let all: Vec<u8> = (1..PLACES.len() as u8).collect();
        assert_eq!(place_chosen(&world, at, 270.0, me, 0, &all), None);
        // In the open, in the air (a jump), no place can be stood on by him and the one it
        // had is kept, as before.
        let open = BoxWorld::floor();
        let jump = Vec3::new(0.0, 0.0, 24.0 + 60.0);
        let kept = place_chosen(&open, jump, 0.0, Vec3::new(-200.0, 0.0, 24.0), 0, &all);
        assert_eq!(kept, Some(0));
    }

    #[test]
    fn a_companion_says_what_it_does() {
        let world = BoxWorld::floor();
        let rate = TickRate::COMBAT;
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let at = |x: f32| Vec3::new(x, 0.0, 24.0);
        let build = zone.content.build("blade").unwrap().clone();
        let leader = zone.add_player_at(build.clone(), 0, at(0.0), 0.0);
        let me = zone.add_player_at(build.clone(), 0, at(-90.0), 0.0);
        zone.set_commander(me, leader);
        for id in [leader, me] {
            zone.set_party(id, leader);
        }
        let foe = zone.add_player_at(build, 0, at(500.0), 180.0);
        let sheet = zone.player(me).unwrap().sheet.clone();
        let nav = NavGrid::build(&world, &[at(0.0)]);
        let looked = std::cell::Cell::new(true);
        let doing = |mind: &mut Companion, foes: &[EntityId], held: &[EntityId]| {
            let view = ZoneView::of(&zone, &|_| None);
            let s = view.senses(&zone, me, &world, &nav).unwrap();
            let commander = s.body(leader).copied();
            // (Whom it fights is chosen again every few ticks: now, or not in this frame.)
            mind.next_pick = s.tick + if looked.get() { 0 } else { PICK_EVERY };
            let taken = &[];
            let squad = Squad {
                commander: commander.as_ref(),
                foes,
                held,
                on_him: &[],
                taken,
                may_look: true,
            };
            mind.think(&s, &squad);
            mind.doing()
        };
        let mut mind = Companion::new(1, &sheet, 0.0);
        assert_eq!(doing(&mut mind, &[], &[]), Doing::Follow);
        assert_eq!(doing(&mut mind, &[], &[foe]), Doing::Wait(foe));
        // (The fight is open, and it chooses whom to fight a few frames later.)
        looked.set(false);
        assert_eq!(doing(&mut mind, &[foe], &[]), Doing::Fight(foe));
        assert_eq!(doing(&mut mind, &[foe], &[]), Doing::Fight(foe));
        looked.set(true);
        assert_eq!(doing(&mut mind, &[foe], &[]), Doing::Fight(foe));
        assert_eq!(doing(&mut mind, &[], &[]), Doing::Follow);
        mind.set_order(Order::Hold, at(-90.0), 0);
        assert_eq!(doing(&mut mind, &[], &[foe]), Doing::Hold);
        assert_eq!(doing(&mut mind, &[foe], &[]), Doing::Fight(foe));
        mind.set_order(Order::MoveTo(at(-600.0)), at(-90.0), 0);
        assert_eq!(doing(&mut mind, &[foe], &[]), Doing::Move);
        // A healer beside a wounded commander, whatever else is about; and for a moment
        // after he is whole again.
        zone.player_mut(leader).unwrap().health = 10;
        let build = zone.content.build("mender").unwrap().clone();
        let me = zone.add_player_at(build, 0, at(-90.0), 0.0);
        zone.set_commander(me, leader);
        zone.set_party(me, leader);
        let sheet = zone.player(me).unwrap().sheet.clone();
        let mut mind = Companion::new(1, &sheet, 0.0);
        assert_eq!(mind.role, Role::Heal);
        let healer = |zone: &Zone, mind: &mut Companion, foes: &[EntityId]| {
            let view = ZoneView::of(zone, &|_| None);
            let s = view.senses(zone, me, &world, &nav).unwrap();
            let squad = Squad {
                commander: None,
                foes,
                held: &[],
                on_him: &[],
                taken: &[],
                may_look: true,
            };
            mind.think(&s, &squad);
            mind.doing()
        };
        assert_eq!(healer(&zone, &mut mind, &[foe]), Doing::Heal(leader));
        // With no MP left for it nothing heals, and she does not say so (B-12): she fights,
        // or sits for it once the fight is over.
        zone.player_mut(me).unwrap().mover.focus = 0.0;
        assert_eq!(healer(&zone, &mut mind, &[foe]), Doing::Spent);
        assert_eq!(healer(&zone, &mut mind, &[]), Doing::Rests);
    }
}
