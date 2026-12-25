//! The eye of a scene (docs/SCENES.md 6): the choice of a stand for a shot, by sight
//! through the map and past the cast. One function for the client's player, the bench and
//! the map's check, so that a stand the check passed is the stand a player gets.

use glam::Vec3;

use super::Shot;
use crate::movement::yaw_vectors;
use crate::sim::yaw_toward;
use crate::trace::{CollisionWorld, Hull};

/// An eye nearer than this to what it stands behind shows nothing of the scene.
pub const LEAST: f32 = 70.0;
/// The eye keeps this far from a wall behind it, and another body this far from its line.
const SKIN: f32 = 10.0;
const BODY: f32 = 26.0;
/// The line from the eye is traced to this far over the middle of the body it stands behind.
const OVER: f32 = 12.0;

/// A shot's eye as it was chosen: it draws in from `from` to `to`, looking at `look`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub from: Vec3,
    pub to: Vec3,
    pub look: Vec3,
    /// Which of the shot's stands it is.
    pub stand: usize,
}

impl Eye {
    /// The eye, its yaw and pitch (a view's: positive looks down) and its lens `since`
    /// seconds into the shot.
    pub fn at(&self, shot: &Shot, since: f32) -> (Vec3, f32, f32, f32) {
        let x = super::Ease::Smooth.at(since / shot.secs.max(0.01));
        let eye = self.from.lerp(self.to, x);
        let d = (self.look - eye).normalize_or(Vec3::X);
        let zoom = shot.zoom[0] + (shot.zoom[1] - shot.zoom[0]) * x;
        (
            eye,
            d.y.atan2(d.x).to_degrees(),
            -d.z.asin().to_degrees(),
            zoom,
        )
    }
}

/// The way that is straight behind `behind` as seen from `look`: where a stand's turn is
/// counted from. Where the two are one place, the frame's back.
pub fn back_yaw(look: Vec3, behind: Vec3, frame_yaw: f32) -> f32 {
    if (behind - look).truncate().length_squared() < 1.0 {
        frame_yaw + 180.0
    } else {
        yaw_toward(look, behind)
    }
}

/// The first of the shot's stands with a clear sight of the body it stands behind and of
/// everything in `see`, as far out as the walls let it and not nearer than [`LEAST`]:
/// one that has nearly its whole length and nobody of `bodies` in its line, else one with
/// nobody in its line, else any. `None`: no stand sees the scene from here.
///
/// `look` is what the eye looks at, `behind` the middle of the body (or the place) it
/// stands behind, `back` the yaw of [`back_yaw`], `floor` the anchor's floor.
pub fn stand(
    world: &dyn CollisionWorld,
    shot: &Shot,
    (look, behind, back): (Vec3, Vec3, f32),
    floor: f32,
    see: &[Vec3],
    bodies: &[Vec3],
) -> Option<Eye> {
    let head = behind + Vec3::Z * OVER;
    let clear = |from: Vec3, to: Vec3| {
        let tr = world.trace(Hull::Point, from, to);
        !tr.start_solid && tr.fraction >= 0.96
    };
    let hidden = |eye: Vec3| {
        let line = head - eye;
        bodies.iter().any(|b| {
            let t = ((*b - eye).dot(line) / line.length_squared().max(1.0)).clamp(0.0, 1.0);
            (eye + line * t - *b).length() < BODY && t < 0.85
        })
    };
    let try_one = |&[turn, high]: &[f32; 2]| {
        let (dir, _) = yaw_vectors(back + turn);
        let mut eye = look + dir * shot.off;
        eye.z = floor + high;
        let tr = world.trace(Hull::Point, head, eye);
        let whole = (eye - head).length().max(1.0);
        let free = (whole * tr.fraction - SKIN * f32::from(tr.fraction < 1.0)).max(0.0);
        let eye = head + (eye - head) * (free / whole);
        let sees = !tr.start_solid && clear(eye, head) && see.iter().all(|s| clear(eye, *s));
        (eye, free, whole, sees && free >= LEAST)
    };
    let stands: Vec<(usize, Vec3, f32, f32)> = shot
        .stands
        .iter()
        .map(try_one)
        .enumerate()
        .filter(|(_, s)| s.3)
        .map(|(n, s)| (n, s.0, s.1, s.2))
        .collect();
    let (n, eye, _, _) = stands
        .iter()
        .find(|s| s.2 >= s.3 * 0.8 && !hidden(s.1))
        .or_else(|| stands.iter().find(|s| !hidden(s.1)))
        .or_else(|| stands.first())?;
    Some(Eye {
        from: *eye,
        to: look + (*eye - look) * shot.draw,
        look,
        stand: *n,
    })
}
