//! The people of a place at their posts (docs/WORLD.md 16, "A person who stands at his
//! post"): a still `npc` has no mind, and the director gives him a yaw a tick. He turns to
//! the player who stands before him, at a man's pace, and back to his post's way when that
//! player has gone (TB-293). The dummies, which are still and no persons, face their posts.
//!
//! What it costs: the players are collected once a tick from the view (`players`), and each
//! person looks at those alone, not at every body of the zone; a handful of persons and of
//! players make a handful of distances a tick.
//!
//! One who walks does not come to a stand where his body shuts a way to one more body
//! (TB-346): two walls facing each other across him under 120 units apart, or the mouth of such
//! a way (`body_shuts_a_way`), asked only while a player is within his reach, of the cell of the
//! grid he is in, and kept a cell (`Narrows`).

use glam::Vec3;
use gm_core::collide::Aabb;
use gm_core::movement::yaw_vectors;
use gm_core::rng::Rng;
use gm_core::tick::Tick;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::EntityId;

use crate::nav::CELL;
use crate::sense::Body;

/// A stop of a person who walks round his stops (TB-295, docs/WORLD.md 16, "A person who
/// walks"): where he goes, the way he faces there (his post's way where none is given) and
/// how long he stands there in seconds (drawn from the zone's seed where none is given).
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub at: Vec3,
    pub yaw: Option<f32>,
    pub secs: Option<u16>,
}

/// A stop of a person's round at which a body shuts a narrow way (TB-346): a fault of the
/// land's row, which the zone says once in its log; he stands there as written. `stop` is its
/// place in the round (0: his post).
#[derive(Clone, Debug, PartialEq)]
pub struct StopInAWay {
    pub person: String,
    pub stop: usize,
    pub at: Vec3,
}

/// How fast a person walks, in units a second: a man's walk, 1.5 m/s (the clips draw
/// anything from 31 to 172 as a walk).
pub(super) const WALK_SPEED: f32 = 48.0;

/// How near a stop he has come to it, in units.
pub(super) const AT_STOP: f32 = 24.0;

/// The share of his speed (`max_speed`) a walking person wishes for, by how fast he goes
/// (`speed`): twice a walk's below a walk, a walk's at it. A walk's wish alone never gets him
/// past 7 units a second on land: there the mover's friction is always the doubled one of a
/// leading edge over a drop (its probe starts in the ground, and gm-land's trace answers that
/// with a fraction of 1), and at so small a wish it takes more each tick than he gains.
pub(super) fn pace(speed: f32, max_speed: f32) -> f32 {
    let want = match speed < WALK_SPEED {
        true => 2.0 * WALK_SPEED,
        false => WALK_SPEED,
    };
    want / max_speed.max(1.0)
}

/// How long he stands at a stop with no time of its own: 20 to 40 seconds.
const STANDS_S: (f32, f32) = (20.0, 40.0);

/// How long he walks toward a stop he does not reach before he goes on to the next.
const GIVES_UP_S: u32 = 60;

/// How much ground beyond his farthest stop is held for a person's round on land, in units
/// (8 m: room to step round somebody in his way).
pub(super) const ROUND_MARGIN: f32 = 256.0;

/// Somebody this near before a walker, in units, stands in his way (two bodies of 32 touch at
/// 32).
pub(super) const IN_HIS_WAY: f32 = 64.0;

/// Slower than this, in units a second (a quarter of a walk), a walker does not get on.
const STALLED: f32 = 12.0;

/// How long a walker does not get on in a narrow way, somebody in his way there, before he
/// gives way: half a second.
const PRESSES_S: f32 = 0.5;

/// How far from where he gave way the one he gave way to goes for the way to be free, in
/// units (4 m: out of a door and its mouth).
const FREE: f32 = 128.0;

/// Half the width of a person's body (`Hull::Player`).
const HALF_BODY: f32 = 16.0;

/// Walls facing each other across a person who walks, nearer than this, make a way that he
/// shuts to one more body when he stands in it (TB-346): his 32 units anywhere between walls 120
/// apart leave at least 44 on one side, and a body of 32 gets by there. So a door of 2 m (64)
/// or 3 m (96) is shut by him, and the cloister's screens passage (4 m, 128) is not.
const ONE_SHUTS: f32 = 120.0;

/// How far before the mouth of such a way his middle shuts it, in units: with his middle 48
/// units before it, his body's edge is 32 before it, less than another body needs to come out
/// beside him.
const BEFORE_THE_MOUTH: [f32; 2] = [24.0, 48.0];

/// How far before the mouth of such a way a corner of his body shuts it, in units: up to 40 from
/// his body's edge, a body's width and a quarter (in the tester's R3 the cook's edge stood 34
/// units before the kitchen door's face, his body over its lowest 17 units). Steps of 20 and 40
/// from the corners, with 24 and 48 from the middle, leave no spot within 40 of his edge from
/// which a door in a wall 16 thick is passed over.
const FROM_THE_EDGE: [f32; 2] = [20.0, 40.0];

/// Whether `at` is in a way a person who walks shuts (TB-346): two walls FACING each other across
/// it less than [`ONE_SHUTS`] apart: along one of four axes, each trace ends on a wall that the
/// axis meets square on (within 25 degrees: every pair of walls has an axis so near its own)
/// and the two walls face each other. An inside corner is no way: its two walls meet at a right
/// angle, though the axis aslant through it ends on both (the cloister kitchen's hearth stands
/// 22 units from its wall, and the cook's stop before it is in that corner). Nor is the end of
/// a way, beyond it: the axis aslant from the cook's hearth ends on the work table's side and on
/// the wall, which face each other 83 units apart, but 65 units east of him.
fn in_a_way(world: &dyn CollisionWorld, at: Vec3) -> bool {
    (0..4).any(|i| {
        let dir = yaw_vectors(i as f32 * 45.0).0;
        let there = world.trace(Hull::Point, at, at + dir * ONE_SHUTS);
        let back = world.trace(Hull::Point, at, at - dir * ONE_SHUTS);
        there.fraction + back.fraction < 1.0
            && there.plane_normal.dot(back.plane_normal) < -0.5
            && there.plane_normal.dot(dir) < -SQUARE
            && back.plane_normal.dot(dir) > SQUARE
    })
}

/// How square on an axis meets a wall for the wall to be across it: the cosine of 25 degrees.
const SQUARE: f32 = 0.9;

/// Whether `at` is in such a way or before its mouth by `steps` (in eight ways, where nothing
/// stands between): his middle's [`BEFORE_THE_MOUTH`], a corner's [`FROM_THE_EDGE`].
fn in_or_before_a_way(world: &dyn CollisionWorld, at: Vec3, steps: &[f32]) -> bool {
    in_a_way(world, at)
        || (0..8).any(|i| {
            let dir = yaw_vectors(i as f32 * 45.0).0;
            steps.iter().any(|off| {
                let by = at + dir * *off;
                world.trace(Hull::Point, at, by).fraction >= 1.0 && in_a_way(world, by)
            })
        })
}

/// Whether the body of a person who walks, standing at `at`, shuts a way to one more body
/// (TB-346): his middle or one of his body's four corners that is not against a wall is in a
/// way or before its mouth ([`in_or_before_a_way`]): the reach before a mouth is what his body
/// leaves, measured from its edge ([`FROM_THE_EDGE`]). Of the middle alone it misses a body half in a door of a thin
/// wall: beyond the 2 m door of the cloister's kitchen, whose wall is 16 units thick, the steps
/// before the mouth (straight and aslant) pass over the door from a spot less than a unit
/// outside it, and a body there stands 15 units in the doorway. It is where a walker coming out
/// of the door first stands in the next cell of the grid (and asks, [`Narrows`]) when the wall's
/// face lies on a cell's edge, as the kitchen's does (x 95360, a multiple of 32). And it misses a
/// body of which only a part is in the door's line: the cook stood 65 units before the kitchen's
/// door for a player in it, his body over the lowest 17 of its 64 (the tester's R3), where his
/// middle's steps ended on the wall beside the door or 2 units short of it, and his corner's in
/// the door.
///
/// It is not the companions' question (`companion::shuts_a_way`, docs/COMPANIONS.md "At rest
/// nobody shuts a narrow way"), which is a squad's: a way under 132 (what three at rest shut),
/// before its mouth up to 72, and any two walls on an axis, a corner's too. Asked of the cook, it
/// made the 4 m screens passage a way, and his post, his hearth and his stop in the passage
/// (56 units before the 3 m south door) places that shut one: he would have stopped for nobody
/// in most of his kitchen.
fn body_shuts_a_way(world: &dyn CollisionWorld, at: Vec3) -> bool {
    let corner = |(x, y): (f32, f32)| at + Vec3::new(x, y, 0.0) * HALF_BODY;
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(corner);
    in_or_before_a_way(world, at, &BEFORE_THE_MOUTH)
        || corners.into_iter().any(|c| {
            world.trace(Hull::Point, at, c).fraction >= 1.0
                && in_or_before_a_way(world, c, &FROM_THE_EDGE)
        })
}

/// Where a body let down from `at` stands: its middle as he asks the question at, 24 units
/// over the floor. A land's places are written higher (the cook's stops at 40 over his
/// kitchen's floor), over the kitchen's work table (26 units high), which a body at the floor
/// walks into.
fn standing(world: &dyn CollisionWorld, at: Vec3) -> Vec3 {
    let down = world.trace(Hull::Player, at, at - Vec3::Z * 128.0);
    match down.start_solid || down.fraction >= 1.0 {
        true => at,
        false => down.end,
    }
}

/// What a walker has found out about the ground of his round (TB-346): whether his body
/// standing in a cell of the grid shuts a way ([`body_shuts_a_way`]: up to 764 sweeps beside a
/// wall). He asks it only while a player is within his reach, of the cell he is in (where he
/// first is in it), and the answer hangs on the walls alone: so it is kept a cell, for as long as
/// no door has opened or shut.
#[derive(Default)]
struct Narrows {
    fixtures: Vec<Aabb>,
    known: Vec<([i32; 3], bool)>,
}

impl Narrows {
    /// The most cells kept: a round of some tens of metres has a few hundred.
    const MOST: usize = 1024;

    fn shut(&mut self, world: &dyn CollisionWorld, at: Vec3) -> bool {
        if self.fixtures != world.fixture_boxes() {
            self.fixtures = world.fixture_boxes().to_vec();
            self.known.clear();
        }
        let cell = (at / CELL).floor().as_ivec3().to_array();
        if let Some(&(_, shuts)) = self.known.iter().find(|(c, _)| *c == cell) {
            return shuts;
        }
        if self.known.len() >= Self::MOST {
            self.known.clear();
        }
        let shuts = body_shuts_a_way(world, at);
        self.known.push((cell, shuts));
        shuts
    }
}

/// What a walker knows this tick: who he is, where he stands, the way he faces and how fast
/// he goes, the player he would turn to (`faces`), and the bodies of the zone.
pub(super) struct Sees<'a> {
    pub id: EntityId,
    pub at: Vec3,
    pub yaw: f32,
    pub speed: f32,
    pub faced: Option<(EntityId, Vec3)>,
    pub bodies: &'a [Body],
}

impl Sees<'_> {
    /// The nearest who stands in his way: right before him ([`IN_HIS_WAY`], ahead of the way
    /// he faces), a player or one of a squad (no creature: they are nobody he yields to).
    fn in_his_way(&self) -> Option<EntityId> {
        let ahead = yaw_vectors(self.yaw).0.truncate();
        let near = self.bodies.iter().filter(|b| {
            b.alive && b.id != self.id && b.creature.is_none() && (b.pos.z - self.at.z).abs() < 64.0
        });
        near.map(|b| (b.id, (b.pos - self.at).truncate()))
            .filter(|(_, to)| to.length() < IN_HIS_WAY && to.dot(ahead) > 0.0)
            .min_by(|a, b| a.1.length().total_cmp(&b.1.length()))
            .map(|(id, _)| id)
    }
}

/// A person going round his stops, from the first (his post) to the last and round again.
pub(super) struct Round {
    stops: Vec<Stop>,
    /// The stop he goes to, or stands at.
    at: usize,
    /// Standing there until this tick; `None` while he is on his way.
    until: Option<Tick>,
    /// The ticks he has walked toward `at`.
    walked: u32,
    rng: Rng,
    /// Whether a body in a cell of his round shuts a narrow way (TB-346).
    narrows: Narrows,
    /// The ticks he has not got on in a narrow way with somebody in his way there.
    pressed: u32,
    /// Whom he gave way to in a narrow way, and where he stood when he did: until the way is
    /// free he stands clear of it, back the way he came (TB-346).
    gave_way: Option<(EntityId, Vec3)>,
}

/// What a person going round does this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Doing {
    /// On his way to this place.
    Walk(Vec3),
    /// Standing at a stop, facing its way (his post's where it has none).
    Stand(Option<f32>),
    /// Standing where he is, turned to the one at this place (TB-293).
    Face(Vec3),
}

impl Round {
    /// A round over `stops` (at least two), for the body `id` of a zone seeded `seed`. He
    /// stands at his post, the first stop, first.
    pub(super) fn new(stops: Vec<Stop>, seed: u64, id: EntityId) -> Round {
        Round {
            stops,
            at: 0,
            until: None,
            walked: 0,
            rng: Rng::new(seed ^ u64::from(id).rotate_left(32) ^ 0x70e5),
            narrows: Narrows::default(),
            pressed: 0,
            gave_way: None,
        }
    }

    /// The stops of his round at which his body, standing there, shuts a way
    /// ([`body_shuts_a_way`] at [`standing`]): a fault of the land's row (TB-346). He stands
    /// there as written.
    pub(super) fn stops_in_a_way(&self, world: &dyn CollisionWorld) -> Vec<usize> {
        let shut =
            |(i, s): (usize, &Stop)| body_shuts_a_way(world, standing(world, s.at)).then_some(i);
        self.stops.iter().enumerate().filter_map(shut).collect()
    }

    /// The stop before the one he goes to: where he came from.
    fn came_from(&self) -> Vec3 {
        self.stops[(self.at + self.stops.len() - 1) % self.stops.len()].at
    }

    /// What he does this tick, at tick `now` of a zone of `hz` ticks a second, in `world`
    /// (TB-295, TB-346; docs/WORLD.md 16, "A person who walks"). With no player within his
    /// reach he goes round ([`Round::step`]). With one, he stands and turns to her: at a stop,
    /// wherever it is (the land put it there), and on his way where his body shuts no narrow
    /// way. Where it would, he walks on along his round until he is clear of it, and stands
    /// there; and when somebody stands in his way there and he does not get on for
    /// [`PRESSES_S`], he gives way: back toward the stop he came from until he is clear, and
    /// there he stands turned to her until the one he gave way to has gone [`FREE`] from where
    /// he gave way, or has gone. His round is not asked while he stands for her: his walking
    /// time stands still, his time at a stop runs on.
    pub(super) fn doing(
        &mut self,
        sees: &Sees<'_>,
        world: &dyn CollisionWorld,
        now: Tick,
        hz: u32,
    ) -> Doing {
        let me = sees.at;
        if let Some((who, spot)) = self.gave_way {
            let there = sees.bodies.iter().find(|b| b.id == who && b.alive);
            match there
                .map(|b| b.pos)
                .filter(|p| (*p - spot).truncate().length() <= FREE)
            {
                Some(them) => {
                    let back = self.came_from();
                    if (back - me).truncate().length() > AT_STOP && self.narrows.shut(world, me) {
                        return Doing::Walk(back);
                    }
                    return Doing::Face(sees.faced.map_or(them, |(_, at)| at));
                }
                None => (self.gave_way, self.pressed) = (None, 0),
            }
        }
        let Some((_, them)) = sees.faced else {
            self.pressed = 0;
            return self.step(me, now, hz);
        };
        if self.until.is_some() || !self.narrows.shut(world, me) {
            self.pressed = 0;
            return Doing::Face(them);
        }
        let ahead = sees.in_his_way();
        self.pressed = match ahead {
            Some(_) if sees.speed < STALLED => self.pressed + 1,
            _ => 0,
        };
        if let Some(who) = ahead.filter(|_| self.pressed as f32 >= PRESSES_S * hz as f32) {
            (self.gave_way, self.pressed) = (Some((who, me)), 0);
            return Doing::Walk(self.came_from());
        }
        match self.step(me, now, hz) {
            Doing::Stand(_) => Doing::Face(them),
            walk => walk,
        }
    }

    /// The farthest a stop is from `post`, in units.
    pub(super) fn reach(&self, post: Vec3) -> f32 {
        let far = self.stops.iter().map(|s| (s.at - post).truncate().length());
        far.fold(0.0, f32::max)
    }

    /// The stops, in order.
    pub(super) fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// What he does this tick, standing at `pos` at tick `now` of a zone of `hz` ticks a
    /// second: on his way until he is at the stop (or has walked toward it long enough to
    /// give it up), then standing his time there, then on to the next. Not asked while a
    /// player stops him: his standing time runs on, his walking time does not.
    pub(super) fn step(&mut self, pos: Vec3, now: Tick, hz: u32) -> Doing {
        let stop = &self.stops[self.at];
        if let Some(until) = self.until {
            if gm_core::sim::tick_delta(now, until) < 0 {
                return Doing::Stand(stop.yaw);
            }
            self.at = (self.at + 1) % self.stops.len();
            (self.until, self.walked) = (None, 0);
            return Doing::Walk(self.stops[self.at].at);
        }
        let there = (stop.at - pos).truncate().length() <= AT_STOP;
        if there || self.walked >= GIVES_UP_S * hz {
            let secs = match stop.secs {
                Some(secs) => f32::from(secs),
                None => self.rng.range_f32(STANDS_S.0, STANDS_S.1),
            };
            self.until = Some(now.wrapping_add((secs * hz as f32) as Tick));
            return Doing::Stand(stop.yaw);
        }
        self.walked += 1;
        Doing::Walk(stop.at)
    }
}

/// How near a player stands for a person to turn to him: the reach `E` speaks to a person
/// at (`gm_net::control::NPC_REACH`, 160 units; this crate does not see `gm-net`).
pub(super) const REACH: f32 = 160.0;

/// How fast a person turns, in degrees a second: half a turn (a mind turns at 720).
pub(super) const TURN_DEG_S: f32 = 180.0;

/// The players a person may turn to this tick, with where they stand: alive, and neither a
/// creature nor a companion.
pub(super) fn players(bodies: &[Body], into: &mut Vec<(EntityId, Vec3)>) {
    into.clear();
    let player = |b: &&Body| b.alive && b.creature.is_none() && b.commander == 0;
    into.extend(bodies.iter().filter(player).map(|b| (b.id, b.pos)));
}

/// Whom a person standing at `at` faces: the one he faced (`was`) for as long as that one is
/// within reach, so that two players as near as each other do not turn him to and fro, and
/// else the nearest within it. `None`: nobody is near.
pub(super) fn faces(
    players: &[(EntityId, Vec3)],
    at: Vec3,
    was: Option<EntityId>,
) -> Option<(EntityId, Vec3)> {
    let far = |p: &(EntityId, Vec3)| (p.1 - at).length();
    let near = players.iter().filter(|p| far(p) <= REACH);
    let mut nearest: Option<(EntityId, Vec3)> = None;
    for p in near {
        if Some(p.0) == was {
            return Some(*p);
        }
        if nearest.is_none_or(|n| far(p) < far(&n)) {
            nearest = Some(*p);
        }
    }
    nearest
}

/// The yaw of a person at `at` this tick, from `now`: toward `face` if somebody is faced,
/// else toward his post's `post`, by no more than `TURN_DEG_S` a second (`dt` a tick).
pub(super) fn turned(at: Vec3, now: f32, face: Option<Vec3>, post: f32, dt: f32) -> f32 {
    let to = face.map_or(Vec3::ZERO, |them| them - at);
    let want = match to.truncate().length() > 1.0 {
        true => to.y.atan2(to.x).to_degrees(),
        false => post,
    };
    let off = (want - now + 180.0).rem_euclid(360.0) - 180.0;
    let most = TURN_DEG_S * dt;
    (now + off.clamp(-most, most)).rem_euclid(360.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 64.0;

    /// He turns toward the one before him at half a turn a second, the short way round, and
    /// stops facing him; with nobody faced he turns back to his post's way.
    #[test]
    fn a_person_turns_at_a_man_s_pace_and_back() {
        let at = Vec3::ZERO;
        let north = Some(Vec3::new(0.0, 100.0, 0.0));
        let first = turned(at, 0.0, north, 0.0, DT);
        assert!((first - 180.0 * DT).abs() < 1e-3, "{first}");
        let mut yaw = 0.0;
        let mut ticks = 0;
        while (yaw - 90.0_f32).abs() > 1e-3 && ticks < 1000 {
            yaw = turned(at, yaw, north, 0.0, DT);
            ticks += 1;
        }
        assert_eq!(ticks, 32, "a quarter turn in half a second");
        // The short way round: from 350 to 10 is 20 degrees up, through 0.
        let west_of_north = turned(at, 350.0, Some(Vec3::new(100.0, 17.6, 0.0)), 0.0, DT);
        assert!(west_of_north < 360.0 && (west_of_north - 352.8125).abs() < 1e-2);
        // Nobody faced: back to the post, and there it stays.
        assert!((turned(at, 90.0, None, 0.0, DT) - (90.0 - 180.0 * DT)).abs() < 1e-3);
        assert_eq!(turned(at, 0.0, None, 0.0, DT), 0.0);
        // One standing where he stands gives no way to face: the post's.
        assert_eq!(turned(at, 0.0, Some(at), 0.0, DT), 0.0);
    }

    /// He faces the nearest player within reach; one as near as the one he faces does not
    /// take him away, until the first has left the reach.
    #[test]
    fn a_person_keeps_the_one_he_faces() {
        let at = Vec3::ZERO;
        let a = (1, Vec3::new(100.0, 0.0, 0.0));
        let b = (2, Vec3::new(0.0, 90.0, 0.0));
        let far = (3, Vec3::new(0.0, -REACH - 1.0, 0.0));
        assert_eq!(faces(&[far], at, None), None);
        assert_eq!(faces(&[a, b, far], at, None), Some(b), "the nearest");
        assert_eq!(faces(&[a, b], at, Some(1)), Some(a), "the one he faces");
        let gone = (1, Vec3::new(REACH + 1.0, 0.0, 0.0));
        assert_eq!(faces(&[gone, b], at, Some(1)), Some(b));
    }

    /// TB-295: he stands his time at his post, the first stop, then walks to the next,
    /// stands there, and so round again; a stop he does not reach is given up after a minute
    /// of walking; the times not given are drawn from the seed, 20 to 40 seconds.
    #[test]
    fn a_round_stands_at_each_stop_and_goes_on() {
        let hz = 64;
        let stop = |x: f32, secs: Option<u16>| Stop {
            at: Vec3::new(x, 0.0, 0.0),
            yaw: Some(90.0),
            secs,
        };
        let mut round = Round::new(vec![stop(0.0, Some(2)), stop(500.0, Some(1))], 7, 3);
        assert_eq!(round.reach(Vec3::ZERO), 500.0);
        let post = Vec3::ZERO;
        assert_eq!(round.step(post, 0, hz), Doing::Stand(Some(90.0)));
        assert_eq!(round.step(post, 2 * hz - 1, hz), Doing::Stand(Some(90.0)));
        let next = Vec3::new(500.0, 0.0, 0.0);
        assert_eq!(
            round.step(post, 2 * hz, hz),
            Doing::Walk(next),
            "his time is up"
        );
        assert_eq!(
            round.step(Vec3::new(300.0, 0.0, 0.0), 2 * hz + 1, hz),
            Doing::Walk(next)
        );
        let there = Vec3::new(490.0, 5.0, 0.0);
        assert_eq!(round.step(there, 3 * hz, hz), Doing::Stand(Some(90.0)));
        assert_eq!(
            round.step(there, 4 * hz, hz),
            Doing::Walk(post),
            "round again"
        );
        // A stop he never reaches: a minute of walking, then he stands there as if arrived.
        let mut stuck = Round::new(vec![stop(0.0, Some(1)), stop(9000.0, None)], 7, 3);
        stuck.step(post, 0, hz);
        let mut t = hz;
        while stuck.step(post, t, hz) != Doing::Stand(Some(90.0)) && t < 100 * hz {
            t += 1;
        }
        assert_eq!(t, hz + 60 * hz + 1, "given up after a minute of walking");
        // Drawn times: 20 to 40 s, the same for the same seed and body.
        let drawn = |seed: u64| {
            let mut r = Round::new(vec![stop(0.0, None), stop(500.0, None)], seed, 3);
            r.step(post, 0, hz);
            let mut t = 1;
            while r.step(post, t, hz) != Doing::Walk(next) {
                t += 1;
            }
            t
        };
        assert!((20 * hz..=40 * hz).contains(&drawn(7)), "{}", drawn(7));
        assert_eq!(drawn(7), drawn(7));
        assert_ne!(drawn(7), drawn(8));
    }

    /// A wall across x 400..416 (16 thick, as the cloister kitchen's) with a door 64 wide
    /// (2 m) in it, y -32..32; and with a leaf that shuts it when `shut`.
    fn door(shut: bool) -> gm_core::collide::BoxWorld {
        let mut world = gm_core::collide::BoxWorld::floor();
        world.push(
            Vec3::new(400.0, -800.0, 0.0),
            Vec3::new(416.0, -32.0, 256.0),
        );
        world.push(Vec3::new(400.0, 32.0, 0.0), Vec3::new(416.0, 800.0, 256.0));
        if shut {
            world.push(Vec3::new(404.0, -32.0, 0.0), Vec3::new(412.0, 32.0, 256.0));
        }
        world
    }

    /// TB-346: a door in a 16 unit wall is a way: a body in it, or just before either mouth,
    /// shuts it; so does a body half in it, standing half a unit outside the door with a side of
    /// it 15.5 units in, which his middle alone misses; and a body 49 units before a mouth of
    /// which only the edge (its upper or lower 17 units) is in the door's line, where the steps
    /// from his middle end on the wall or short of the door (the tester's R3: the cook at
    /// 95294 114881 before the kitchen's door). 4 m beyond it and 6 m before it nothing shuts,
    /// nor beside the wall away from the door.
    #[test]
    fn a_door_in_a_16_u_wall_is_a_way_also_for_a_body_half_in_it() {
        let world = door(false);
        let at = |x: f32, y: f32| Vec3::new(x, y, 24.0);
        assert!(body_shuts_a_way(&world, at(408.0, 10.0)), "in the door");
        assert!(
            body_shuts_a_way(&world, at(383.0, -10.0)),
            "before its mouth"
        );
        assert!(
            !in_or_before_a_way(&world, at(416.5, 10.0), &BEFORE_THE_MOUTH),
            "the middle alone: out of it"
        );
        assert!(
            body_shuts_a_way(&world, at(416.5, 10.0)),
            "but his side is in it"
        );
        for (x, y) in [(351.0, -31.0), (351.0, 31.0), (465.0, -31.0), (465.0, 31.0)] {
            assert!(
                !in_or_before_a_way(&world, at(x, y), &BEFORE_THE_MOUTH),
                "the middle alone at {x} {y}"
            );
            assert!(
                body_shuts_a_way(&world, at(x, y)),
                "his edge in its line at {x} {y}"
            );
        }
        assert!(!body_shuts_a_way(&world, at(600.0, 0.0)), "4 m beyond it");
        assert!(!body_shuts_a_way(&world, at(200.0, 0.0)), "6 m before it");
        assert!(
            !body_shuts_a_way(&world, at(384.0, 300.0)),
            "beside the wall"
        );
        assert!(
            !body_shuts_a_way(&world, at(432.0, -300.0)),
            "beside the wall"
        );
    }

    /// TB-346: an inside corner is no way. The cloister kitchen's hearth: a solid 22 units west
    /// of the cook's stop before it, the kitchen's south wall 16 units south of it (the aslant
    /// axis through the corner ends on both, 54 units apart). And a body at the corner, in it
    /// or a little out of it, shuts nothing.
    #[test]
    fn an_inside_corner_is_not_a_way() {
        let mut world = gm_core::collide::BoxWorld::floor();
        // The hearth (x under 128) and the south wall (y under 784), as the kitchen's, local.
        world.push(Vec3::new(0.0, 784.0, 0.0), Vec3::new(128.0, 1040.0, 256.0));
        world.push(Vec3::new(0.0, 700.0, 0.0), Vec3::new(500.0, 784.0, 256.0));
        for (x, y) in [
            (150.0, 800.0),
            (145.0, 801.0),
            (170.0, 820.0),
            (200.0, 830.0),
        ] {
            assert!(
                !body_shuts_a_way(&world, Vec3::new(x, y, 24.0)),
                "at {x} {y}"
            );
        }
        // The work table (34 by 90, its south end 83 units from the wall) 65 units east of the
        // hearth's stop: the aslant axis from the stop ends on it and on the wall, which face
        // each other; the stop is beyond the way between them, not in it. Between them is.
        world.push(Vec3::new(215.0, 867.0, 0.0), Vec3::new(249.0, 957.0, 26.0));
        assert!(
            !body_shuts_a_way(&world, Vec3::new(150.0, 800.0, 24.0)),
            "beyond its end"
        );
        assert!(
            body_shuts_a_way(&world, Vec3::new(232.0, 830.0, 24.0)),
            "between them"
        );
    }

    /// TB-346: the walker's width is his own (120). A passage of 4 m (128 units, the cloister's
    /// screens passage) is no way he shuts: he stands anywhere in it, at its middle too. A door
    /// of 3 m (96, its south door) is, and so is a way of 112.
    #[test]
    fn a_128_u_passage_is_not_a_way_and_a_96_u_door_is() {
        let between = |width: f32| {
            let mut world = gm_core::collide::BoxWorld::floor();
            world.push(Vec3::new(-800.0, -400.0, 0.0), Vec3::new(0.0, 400.0, 256.0));
            world.push(
                Vec3::new(width, -400.0, 0.0),
                Vec3::new(800.0 + width, 400.0, 256.0),
            );
            world
        };
        let (passage, door, narrower) = (between(128.0), between(96.0), between(112.0));
        for x in [17.0, 40.0, 64.0, 88.0, 111.0] {
            let at = Vec3::new(x, 0.0, 24.0);
            assert!(!body_shuts_a_way(&passage, at), "the passage at {x}");
        }
        for x in [17.0, 48.0, 79.0] {
            let at = Vec3::new(x, 0.0, 24.0);
            assert!(body_shuts_a_way(&door, at), "the door at {x}");
            assert!(body_shuts_a_way(&narrower, at), "112 at {x}");
        }
    }

    /// A world that counts what it is asked.
    struct Asked<'a> {
        world: gm_core::fixture::FixtureWorld<'a, gm_core::collide::BoxWorld>,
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

    /// TB-346: whether his body shuts a way is asked of the walls once a cell of the grid,
    /// wherever in it he stands, and again when a door opens or shuts.
    #[test]
    fn whether_a_walker_shuts_a_way_is_asked_once_a_cell() {
        let world = door(false);
        let leaf = [Aabb::new(
            Vec3::new(404.0, -32.0, 0.0),
            Vec3::new(412.0, 32.0, 256.0),
        )];
        let asked = |solids| Asked {
            world: gm_core::fixture::FixtureWorld {
                base: &world,
                solids,
            },
            sweeps: Default::default(),
        };
        let (open, shut) = (asked(&[]), asked(&leaf));
        let mut narrows = Narrows::default();
        // In the cell x 384..416, y 0..32.
        let at = Vec3::new(390.0, 10.0, 24.0);
        assert!(narrows.shut(&open, at));
        let first = open.sweeps.get();
        assert!(first > 0, "{first} sweeps");
        for k in 0..100 {
            let step = Vec3::new(k as f32 * 0.2, k as f32 * 0.1, 0.0);
            assert!(narrows.shut(&open, at + step));
        }
        assert_eq!(open.sweeps.get(), first, "it has the cell's answer");
        // The next cell is another question.
        narrows.shut(&open, at + Vec3::X * 32.0);
        assert!(open.sweeps.get() > first);
        // The leaf shuts the door: asked anew, once.
        narrows.shut(&shut, at);
        let once = shut.sweeps.get();
        assert!(once > 0);
        narrows.shut(&shut, at);
        assert_eq!(shut.sweeps.get(), once);
    }

    /// TB-346: a stop of a round at which his body shuts a way (a fault of the land's row) is
    /// found when the round is made; stops in the open are not.
    #[test]
    fn a_stop_in_a_door_is_found() {
        let world = door(false);
        let stop = |x: f32| Stop {
            at: Vec3::new(x, 0.0, 24.0),
            yaw: None,
            secs: None,
        };
        let round = Round::new(vec![stop(100.0), stop(408.0), stop(800.0)], 1, 1);
        assert_eq!(round.stops_in_a_way(&world), [1]);
    }

    /// TB-346 on a built land (`GM_LAND=DIR`): before the cloister kitchen's 2 m door, on both
    /// sides of its wall, every spot a body can stand on in the door's line within 48 units of
    /// its mouth shuts the way: also the tester's R3 spot (95294 114881), where the cook stood
    /// 145 s for a player in the door, his body over its lowest 17 units.
    #[test]
    #[ignore = "needs a built land in GM_LAND"]
    fn the_row_before_the_kitchen_door_shuts_it() {
        let dir = std::env::var("GM_LAND").expect("GM_LAND names a built land");
        let found = gm_land::LandDir::open(std::path::Path::new(&dir)).expect("the land");
        let world = found.world().expect("its world");
        let shuts =
            |x: f32, y: f32| body_shuts_a_way(&world, standing(&world, Vec3::new(x, y, 9480.0)));
        assert!(shuts(95294.0, 114881.0), "the tester's R3 spot");
        // The door: x 95344..95360, y 114880..114944; a body's middle stands 16 from the wall.
        for y in [114881.0, 114888.0, 114904.0, 114920.0, 114936.0, 114943.0] {
            for x in [
                95296.0, 95304.0, 95312.0, 95320.0, 95328.0, 95376.0, 95384.0, 95392.0, 95400.0,
                95408.0,
            ] {
                assert!(shuts(x, y), "before the door at {x} {y}");
            }
        }
    }

    /// TB-346, a look at a built land (`GM_LAND=DIR`, `gm-tools land build first --out DIR`):
    /// for every person with `stops`, which of his stops his body shuts a way at, and where on
    /// the straight lines between them (a step of 16 units, each let down to where a body
    /// stands; his real way bends round things).
    #[test]
    #[ignore = "a look: needs a built land in GM_LAND"]
    fn where_the_land_s_walkers_would_shut_a_way() {
        let dir = std::env::var("GM_LAND").expect("GM_LAND names a built land");
        let found = gm_land::LandDir::open(std::path::Path::new(&dir)).expect("the land");
        let world = found.world().expect("its world");
        let num = |t: &str| -> Vec<f32> {
            t.split_whitespace()
                .filter_map(|w| w.parse().ok())
                .collect()
        };
        for e in world
            .places()
            .iter()
            .filter(|e| e.classname() == "gm_creature")
        {
            let (Some(stops), Some(post)) = (e.get("stops"), e.origin()) else {
                continue;
            };
            let mut round = vec![post];
            round.extend(
                stops
                    .split(';')
                    .map(num)
                    .filter(|n| n.len() >= 3)
                    .map(|n| Vec3::new(n[0], n[1], n[2])),
            );
            // (As the zone asks it when it reads the land: `walk_rounds`.)
            let stops: Vec<Stop> = round
                .iter()
                .map(|&at| Stop {
                    at,
                    yaw: None,
                    secs: None,
                })
                .collect();
            let shut = Round::new(stops, 1, 1).stops_in_a_way(&world);
            let (mut steps, mut shuts, mut runs) = (0, 0, Vec::new());
            for i in 0..round.len() {
                let (a, b) = (round[i], round[(i + 1) % round.len()]);
                let n = ((b - a).truncate().length() / 16.0).ceil().max(1.0) as usize;
                for k in 0..n {
                    let p = standing(&world, a + (b - a) * (k as f32 / n as f32));
                    steps += 1;
                    if body_shuts_a_way(&world, p) {
                        shuts += 1;
                        runs.push(format!("{:.0} {:.0}", p.x, p.y));
                    }
                }
            }
            println!(
                "{}: stops {round:?}; at which he shuts a way: {shut:?}; on the lines between \
                 them {shuts} of {steps} steps of 16 u: {runs:?}",
                e.get("creature").unwrap_or("?")
            );
        }
    }

    /// Only a living player is one to turn to: not a creature, not a companion, not the dead.
    #[test]
    fn people_turn_to_players() {
        let body = |id: EntityId, creature: Option<u16>, commander: EntityId, alive: bool| Body {
            id,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            yaw: 0.0,
            frame: gm_core::vocab::ArchetypeFrame::Striker,
            team: 0,
            party: id,
            commander,
            alive,
            anim: 0,
            crouched: false,
            status: 0,
            health: None,
            creature,
            stealth: f32::INFINITY,
        };
        let bodies = [
            body(1, None, 0, true),
            body(2, Some(0), 0, true),
            body(3, None, 1, true),
            body(4, None, 0, false),
        ];
        let mut out = vec![(9, Vec3::ONE)];
        players(&bodies, &mut out);
        assert_eq!(out, [(1, Vec3::ZERO)]);
    }
}
