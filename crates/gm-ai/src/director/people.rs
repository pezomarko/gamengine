//! The people of a place at their posts (docs/WORLD.md 16, "A person who stands at his
//! post"): a still `npc` has no mind, and the director gives him a yaw a tick. He turns to
//! the player who stands before him, at a man's pace, and back to his post's way when that
//! player has gone (TB-293). The dummies, which are still and no persons, face their posts.
//!
//! What it costs: the players are collected once a tick from the view (`players`), and each
//! person looks at those alone, not at every body of the zone; a handful of persons and of
//! players make a handful of distances a tick.

use glam::Vec3;
use gm_core::vocab::EntityId;

use crate::sense::Body;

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
