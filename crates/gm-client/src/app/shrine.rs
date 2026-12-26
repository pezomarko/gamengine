//! The shrine at work, as the body it is for sees it (START.md 5, the Antechamber): while there
//! is venom on the own body the water in the bowl shines, and motes rise from it; when the
//! venom goes, at the shrine or by a cleanse, it is seen to leave him for a second, which is as
//! long as the zone holds back the stage's verdict (`Director::washed`). Of what `fx` draws for
//! a fire and a blast; nothing is asked of the effects' own recipes.

use super::*;
use gm_core::vocab::Status;

/// How long the venom is seen to go, in seconds.
const WASH_SECS: f32 = 1.2;
/// From how far off the bowl is drawn at work.
const SEEN: f32 = 1600.0;
/// The bowl stands within this of the point one washes at.
const BOWL_NEAR: f32 = 96.0;
/// Where the water is without a bowl to hold it: over the stone behind the point.
const STONE: f32 = 40.0;
const WATER: [f32; 3] = [0.62, 0.90, 1.0];
const VENOM: [f32; 3] = [0.45, 0.95, 0.30];

/// The map's bowls, and what the own body's venom did last.
#[derive(Default)]
pub(super) struct Shrines {
    bowls: Vec<Vec3>,
    venom: bool,
    /// When it went off him, on the client's clock.
    washed: Option<f32>,
}

impl Shrines {
    pub(super) fn of(bsp: &Bsp) -> Shrines {
        let props = bsp.props();
        let bowl = |at: Vec3| {
            props
                .iter()
                .filter(|p| p.model == "shrine_bowl")
                .map(|p| p.origin + Vec3::Z * 8.0)
                .find(|p| (*p - at).truncate().length() < BOWL_NEAR)
                .unwrap_or(at + Vec3::Z * STONE)
        };
        Shrines {
            bowls: bsp.points("gm_shrine").into_iter().map(bowl).collect(),
            ..Shrines::default()
        }
    }

    /// The own body's venom this frame, `now` on the clock: how far the washing is, 0 to 1,
    /// while it is seen.
    fn step(&mut self, venom: bool, alive: bool, now: f32) -> Option<f32> {
        if std::mem::replace(&mut self.venom, venom) && !venom && alive {
            self.washed = Some(now);
        }
        let done = self.washed.map(|at| (now - at) / WASH_SECS);
        self.washed = self.washed.filter(|_| done.is_some_and(|d| d < 1.0));
        done.filter(|d| *d < 1.0)
    }
}

/// `ink` at `alpha`.
fn at_alpha([r, g, b]: [f32; 3], alpha: f32) -> [f32; 4] {
    [r, g, b, alpha]
}

/// A drop of light on its way up: a bright head and a thin tail of `long` under it. (Wider
/// than this it is a plank to an eye an arm's length off.)
fn mote(fx: &mut crate::fx::FxMesh, at: Vec3, long: f32, eye: Vec3, ink: [f32; 3], alpha: f32) {
    let tail = at - Vec3::Z * long;
    fx.streak(
        tail,
        at,
        0.35,
        eye,
        at_alpha(ink, 0.0),
        at_alpha(ink, alpha),
    );
    fx.glint(at, 1.8, eye, at_alpha(ink, alpha));
}

impl App {
    /// The bowls and the washing of this frame.
    pub(super) fn waters(&mut self, eye: Vec3) {
        let now = self.clock.started.elapsed().as_secs_f32();
        let Some((venom, alive, feet)) =
            self.online
                .as_ref()
                .and_then(|o| o.client.as_ref())
                .map(|c| {
                    let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
                    let venom = c.mover.statuses.has(Status::Venom);
                    (venom, c.own_health > 0, feet)
                })
        else {
            return;
        };
        let washing = self.waters.step(venom, alive, now);
        if !venom && washing.is_none() {
            return;
        }
        let fx = &mut self.scene.fx;
        let flash = washing.map_or(0.0, |d| 1.0 - d);
        for (n, &bowl) in self.waters.bowls.iter().enumerate() {
            if (bowl - eye).length() > SEEN {
                continue;
            }
            let breath = 0.7 + 0.3 * (now * 2.6 + n as f32).sin();
            let lit = (0.55 * breath + 0.45 * flash).min(1.0);
            for k in 0..5 {
                let turn = k as f32 * 1.257;
                let off = Vec3::new(turn.cos(), turn.sin(), 0.0) * 7.0;
                fx.glint(
                    bowl + off,
                    13.0 + 8.0 * lit,
                    eye,
                    at_alpha(WATER, 0.5 * lit),
                );
            }
            // The water's light on the stone round it, and motes going up out of it.
            fx.wall(
                bowl,
                12.0,
                16.0 + 30.0 * flash,
                at_alpha(WATER, 0.3 * lit),
                at_alpha(WATER, 0.0),
            );
            for k in 0..8 {
                let kf = k as f32;
                let up = (now * 0.45 + kf * 0.125).fract();
                let turn = kf * 2.4 + now * 0.6;
                let at = bowl
                    + Vec3::new(turn.cos(), turn.sin(), 0.0) * (3.0 + 6.0 * up)
                    + Vec3::Z * (52.0 * up);
                mote(fx, at, 7.0, eye, WATER, 0.8 * (1.0 - up));
            }
        }
        let Some(done) = washing else {
            return;
        };
        // It leaves him from the feet up: a ring of the water's light climbs the body, and what
        // was in him goes up off him, green and then clear.
        let left = 1.0 - done;
        fx.wall(
            feet + Vec3::Z * (56.0 * done),
            20.0,
            14.0,
            at_alpha(WATER, 0.75 * left),
            at_alpha(WATER, 0.0),
        );
        fx.wall(
            feet,
            18.0 + 34.0 * done,
            8.0,
            at_alpha(WATER, 0.6 * left),
            at_alpha(WATER, 0.0),
        );
        let ink: [f32; 3] = std::array::from_fn(|i| VENOM[i] * left + WATER[i] * done);
        for k in 0..14 {
            let kf = k as f32;
            let turn = kf * 2.4;
            let rise = 16.0 + 6.0 * (kf % 5.0) + 60.0 * done * (0.6 + 0.4 * (kf * 1.7).sin());
            let at = feet
                + Vec3::new(turn.cos(), turn.sin(), 0.0) * (14.0 + 6.0 * done)
                + Vec3::Z * rise;
            mote(fx, at, 14.0, eye, ink, 0.9 * left);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wash_is_seen_once_when_the_venom_goes_and_not_when_he_dies_of_it() {
        let mut s = Shrines::default();
        assert_eq!(s.step(false, true, 1.0), None);
        assert_eq!(s.step(true, true, 2.0), None);
        assert_eq!(s.step(false, true, 3.0), Some(0.0));
        assert!(s.step(false, true, 3.6).is_some_and(|d| d > 0.4));
        assert_eq!(s.step(false, true, 3.1 + WASH_SECS), None);
        assert_eq!(s.step(true, true, 5.0), None);
        assert_eq!(s.step(false, false, 6.0), None, "he fell");
    }
}
