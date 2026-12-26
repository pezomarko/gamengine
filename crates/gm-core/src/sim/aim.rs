//! Where to aim at a moving body: the lead a mind takes (COMPANIONS.md 5) and the one a
//! target-action is given (MODES.md 5.3), the same arithmetic on both.

use glam::Vec3;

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
