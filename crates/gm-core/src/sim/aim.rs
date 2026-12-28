//! Where to aim at a moving body: the lead a mind takes (COMPANIONS.md 5) and the one a
//! target-action is given (MODES.md 5.3), the same arithmetic on both.

use glam::Vec3;

use crate::trace::{CollisionWorld, Hull};

/// Where to aim a bolt of `speed` and `gravity` scale, launched from `from`, to meet a
/// body whose centre is `centre` moving at `velocity`: two rounds of the flight time, then
/// the drop over it added back.
pub fn lead(from: Vec3, centre: Vec3, velocity: Vec3, speed: f32, gravity: f32) -> Vec3 {
    let mut p = centre;
    let mut t = 0.0;
    for _ in 0..2 {
        t = (p - from).length() / speed.max(1.0);
        p = centre + velocity * t;
    }
    p.z += 0.5 * crate::movement::MoveVars::QUAKE.gravity * gravity * t * t;
    p
}

/// From this far off on a shot let go from the eye is as thick as its content says: ten metres.
pub const SIGHT_FULL: f32 = 320.0;

/// How thick a bolt of `radius` let go from the eye at `eye` is to the body `cap` (MODES.md
/// 15.1): nearer than `SIGHT_FULL` as much thinner as it is nearer, so that at every distance it
/// covers no more of the shooter's picture than there, and what stands close beside the line of
/// the sight does not catch it.
pub fn sight_radius(radius: f32, eye: Vec3, cap: &crate::geom::Capsule) -> f32 {
    radius * ((cap.center() - eye).length() / SIGHT_FULL).min(1.0)
}

/// How far under the feet a floor ahead is still the one a body strikes, in units: a stair, a
/// slope. Past it (a ledge's edge) the place is level with the feet.
const FLOOR_UNDER: f32 = 48.0;

/// `Origin::Ahead` (VOCABULARY.md 4): the point on the floor `distance` before the body that
/// stands with its feet at `feet`, the way `yaw` faces; short of a wall that is nearer. The
/// zone lays the area there and the client draws it there.
pub fn floor_ahead(world: &dyn CollisionWorld, feet: Vec3, yaw: f32, distance: f32) -> Vec3 {
    let (fwd, _) = crate::movement::yaw_vectors(yaw);
    // From over what a foot steps up on.
    let from = feet + Vec3::Z * 24.0;
    let wall = world.trace(Hull::Point, from, from + fwd * distance);
    let out = match wall.fraction < 1.0 {
        true => (distance * wall.fraction - 1.0).max(0.0),
        false => distance,
    };
    let over = from + fwd * out;
    let down = world.trace(Hull::Point, over, over - Vec3::Z * (24.0 + FLOOR_UNDER));
    if down.start_solid || down.fraction >= 1.0 {
        return over - Vec3::Z * 24.0;
    }
    down.end
}
