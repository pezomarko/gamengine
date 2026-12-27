//! The lock (MODES.md 16): `Tab` holds the view on the enemy in front until `Tab` lets it
//! go, and the body looks where the view does. The third person's two styles have it, for
//! who switched it on (`Settings::target_lock`); First Person has none.

use glam::Vec3;
use gm_core::vocab::Mode;

use super::*;
use crate::rpg::Body;
use gm_words::{W, w};

/// An enemy further than this from the middle of the view is not in front, degrees.
const CONE_DEG: f32 = 45.0;
/// How far the lock reaches (30 m), and how far whoever is locked on may go before it is
/// let go (40 m), units.
const REACH: f32 = 960.0;
const LEASH: f32 = 1280.0;
/// Out of sight for this long, it is let go: the Classic target's own five seconds
/// (MODES.md 5.2).
const UNSEEN_SECS: f32 = 5.0;
/// The view comes round to it at this pace (a time constant), seconds.
const TURN_SECS: f32 = 0.08;

/// The action style's lock: whom the view is held on, and for how long it was not seen.
/// (The Classic style's is its target, `Rpg::target`.)
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Lock {
    pub(super) on: Option<u32>,
    unseen: f32,
    /// The view was turned to an enemy this frame, in either style.
    pub(super) holds: bool,
}

/// The short way round from `from` to `to`, in degrees.
fn between(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// The yaw and the pitch (down is more) of the way from `eye` to `at`, in degrees.
pub(super) fn toward(eye: Vec3, at: Vec3) -> (f32, f32) {
    let d = at - eye;
    let flat = d.truncate().length();
    (d.y.atan2(d.x).to_degrees(), (-d.z).atan2(flat).to_degrees())
}

/// The enemy in front of an eye that looks along `yaw`: of those within reach, in the cone
/// and in sight, the one nearest the middle of the view; of two as near it, the nearer.
pub(super) fn in_front(
    bodies: &[Body],
    seen: impl Fn(&Body) -> bool,
    eye: Vec3,
    yaw: f32,
) -> Option<u32> {
    bodies
        .iter()
        .filter(|b| b.enemy)
        .filter_map(|b| {
            let centre = b.centre();
            let far = (centre - eye).truncate().length();
            let off = between(yaw, toward(eye, centre).0).abs();
            (far <= REACH && off <= CONE_DEG).then_some((b, off, far))
        })
        .filter(|(b, ..)| seen(b))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)))
        .map(|(b, ..)| b.id)
}

/// A look of `from` degrees brought toward `to` the short way round, as far as `dt` takes it.
pub(super) fn steer(from: f32, to: f32, dt: f32) -> f32 {
    from + between(from, to) * (1.0 - (-dt / TURN_SECS).exp())
}

impl App {
    /// The style played, when a body of the zone's is: the lock is of a fight.
    fn lock_style(&self) -> Option<Mode> {
        let c = self.online.as_ref()?.client.as_ref()?;
        Some(c.sheet.kit.mode)
    }

    /// Whom the view is held on this frame: the action style's lock or the Classic style's
    /// target, for who switched the lock on.
    pub(super) fn locked_on(&self) -> Option<u32> {
        if !self.settings.target_lock {
            return None;
        }
        match self.lock_style()? {
            Mode::Action => self.view.lock.on,
            Mode::Rpg => self.rpg.target,
            Mode::Fps => None,
        }
    }

    /// `Tab` in the action style (MODES.md 16): the enemy in front is locked on, and the
    /// one locked on is let go. With nobody in front that is said over the bar.
    pub(super) fn lock_toggle(&mut self) {
        if !self.settings.target_lock || self.lock_style() != Some(Mode::Action) {
            return;
        }
        if self.view.lock.on.take().is_some() {
            return;
        }
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let eye = c.mover.eye();
        let bodies = self.rpg_bodies();
        let world = &solid!(self);
        let found = in_front(&bodies, |b| b.seen_from(world, eye), eye, self.sim.yaw);
        self.view.lock = Lock {
            on: found,
            ..Lock::default()
        };
        if found.is_none() {
            self.screens.notices.answer_press(w(W::UiHudLockNone));
        }
    }

    /// The frame's turn of a locked view (`look_frame`): toward whom it is locked on, from
    /// where the frame is seen, so that the middle of the frame is on it. The action style
    /// tilts too; the Classic camera's height stays the player's. Whoever died, left, went
    /// too far or was not seen for too long is let go. Whether the view is held (the
    /// action style's: the mouse does not turn it then).
    pub(super) fn lock_frame(&mut self, frame_dt: f32) -> bool {
        let style = self.lock_style();
        self.view.lock.holds = false;
        if style != Some(Mode::Action) {
            self.view.lock = Lock::default();
        }
        let Some(id) = self.locked_on() else {
            return false;
        };
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return false;
        };
        let (eye, alive) = (c.mover.eye(), c.own_alive);
        let action = style == Some(Mode::Action);
        let bodies = self.rpg_bodies();
        // (A Classic target may be of the own side, which nobody is locked on; and it is
        // lost by its own rule, MODES.md 5.2.)
        let found = bodies.iter().find(|b| b.id == id);
        let Some(b) = found.filter(|b| alive && b.enemy) else {
            self.view.lock = Lock::default();
            return false;
        };
        let centre = b.centre();
        if action {
            let seen = b.seen_from(&solid!(self), eye);
            let unseen = if seen {
                0.0
            } else {
                self.view.lock.unseen + frame_dt
            };
            self.view.lock.unseen = unseen;
            if unseen > UNSEEN_SECS || (centre - eye).length() > LEASH {
                self.view.lock = Lock::default();
                return false;
            }
        }
        // From the third person's eye, as the last frame had it: the frame's middle is the
        // sight, and it stands beside the head.
        let seat = self.view.last_vp.filter(|_| action);
        let camera = seat.map_or(eye, |(vp, _)| crate::render::eye_of(vp));
        let (yaw, pitch) = toward(camera, centre);
        self.sim.yaw = steer(self.sim.yaw, yaw, frame_dt);
        self.view.lock.holds = true;
        if action {
            self.sim.pitch = steer(self.sim.pitch, pitch, frame_dt).clamp(-89.0, 89.0);
            self.view.tilt_to = None;
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(id: u32, x: f32, y: f32, enemy: bool) -> Body {
        Body {
            id,
            origin: Vec3::new(x, y, 0.0),
            frame: crate::rpg::frame_of(0),
            crouched: false,
            enemy,
            unhurt: false,
        }
    }

    /// MODES.md 16: the lock takes the enemy nearest the middle of the view, never one
    /// behind, beside the cone, out of reach, out of sight or of the own side.
    #[test]
    fn the_lock_takes_the_enemy_in_front() {
        let eye = Vec3::new(0.0, 0.0, 22.0);
        let all = |_: &Body| true;
        // Looking along +x: one a little to the left, one further to the right.
        let two = [body(1, 300.0, 60.0, true), body(2, 200.0, -150.0, true)];
        assert_eq!(in_front(&two, all, eye, 0.0), Some(1));
        // Turned toward the second, it is the one.
        assert_eq!(in_front(&two, all, eye, -35.0), Some(2));
        // Of two on one line the nearer.
        let line = [body(1, 600.0, 0.0, true), body(2, 300.0, 0.0, true)];
        assert_eq!(in_front(&line, all, eye, 0.0), Some(2));
        // Behind, beside the cone, too far, a friend, unseen: nobody.
        assert_eq!(in_front(&[body(1, -200.0, 0.0, true)], all, eye, 0.0), None);
        assert_eq!(
            in_front(&[body(1, 100.0, 200.0, true)], all, eye, 0.0),
            None
        );
        assert_eq!(in_front(&[body(1, 1000.0, 0.0, true)], all, eye, 0.0), None);
        assert_eq!(in_front(&[body(1, 300.0, 0.0, false)], all, eye, 0.0), None);
        assert_eq!(in_front(&line, |b| b.id == 1, eye, 0.0), Some(1));
        assert_eq!(in_front(&line, |_| false, eye, 0.0), None);
    }

    /// The view comes round the short way, most of it in a quarter of a second, and never
    /// past where it is going.
    #[test]
    fn a_locked_view_comes_round_the_short_way() {
        let mut yaw = 170.0;
        let mut last = between(yaw, -170.0).abs();
        for _ in 0..15 {
            yaw = steer(yaw, -170.0, 1.0 / 60.0);
            let left = between(yaw, -170.0).abs();
            assert!(left < last && left <= 20.0, "{yaw}");
            last = left;
        }
        assert!(last < 1.0, "{last}");
        let (yaw, pitch) = toward(Vec3::new(0.0, 0.0, 50.0), Vec3::new(0.0, 100.0, -50.0));
        assert!((yaw - 90.0).abs() < 1e-3 && (pitch - 45.0).abs() < 1e-3);
    }
}
