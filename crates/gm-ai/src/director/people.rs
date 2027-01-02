//! The people of a place at their posts (docs/WORLD.md 16, "A person who stands at his
//! post"): a still `npc` has no mind, and the director gives him a yaw a tick. He turns to
//! the player who stands before him, at a man's pace, and back to his post's way when that
//! player has gone (TB-293). The dummies, which are still and no persons, face their posts.
//!
//! What it costs: the players are collected once a tick from the view (`players`), and each
//! person looks at those alone, not at every body of the zone; a handful of persons and of
//! players make a handful of distances a tick.

use glam::Vec3;
use gm_core::rng::Rng;
use gm_core::tick::Tick;
use gm_core::vocab::EntityId;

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
}

/// What a person going round does this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Doing {
    /// On his way to this place.
    Walk(Vec3),
    /// Standing at a stop, facing its way (his post's where it has none).
    Stand(Option<f32>),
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
