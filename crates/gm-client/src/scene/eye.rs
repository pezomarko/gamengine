//! The eye of a scene (docs/SCENES.md 6): a shot's stand, chosen once, by the function the
//! map's check runs (`gm_core::scene::stand`: a stand the check passed is the stand a
//! player gets). Here is only what the player hands it: what the shot looks at, whom it
//! stands behind, and who must not be in its line.

use glam::Vec3;
use gm_core::scene::{Eye, Place, SceneDef, Shot, Spot, Start, back_yaw, stand};
use gm_core::trace::CollisionWorld;

use super::Points;

/// The eye of `shot` in the scene `start` began: the first of its stands that sees what
/// it looks at, with nobody of the cast (as the zone placed it) nor of `others` (every
/// other living body that is drawn) in its line. `None`: no stand sees it from here, and
/// the watcher keeps his own eyes for this shot.
pub(crate) fn of(
    row: &SceneDef,
    start: &Start,
    shot: &Shot,
    world: &dyn CollisionWorld,
    others: &[Vec3],
    points: Points<'_>,
) -> Option<Eye> {
    let look = row.place(start, &shot.look, points);
    let behind = row.place(start, &Place::at(Spot::Body(shot.behind)), points);
    let back = back_yaw(look, behind, start.frame.yaw);
    // The body it stands behind is not in its own line.
    let apart = |b: &Vec3| (*b - behind).length_squared() > 1.0;
    let bodies: Vec<Vec3> = start
        .cast
        .iter()
        .map(|seat| Vec3::from(seat.at))
        .chain(others.iter().copied())
        .filter(apart)
        .collect();
    stand(
        world,
        shot,
        (look, behind, back),
        start.frame.origin[2],
        &[look],
        &bodies,
    )
}
