//! Whose look a bolt has for as long as it flies. The wire names no ability with another's bolt
//! (PROTOCOL.md 5): it is drawn by what its owner last acted. So it is asked once, when the bolt
//! is first seen: an owner that has begun its next ability while a slow stone is in the air does
//! not turn the stone into the next thing it throws, and the blow the stone lands is the
//! stone's (LOOK.md 13.14).

use glam::Vec3;

use super::{By, Effects, Of, Side};
use crate::avatars::OWN;

/// How long after a bolt is gone the word of its blow may come, and how far from where it was
/// last seen the blow may be: so many seconds of its flight, and a body's width.
const TOLD_SECS: f32 = 0.35;
const AHEAD_SECS: f32 = 0.12;
const BODY_ROOM: f32 = 40.0;

/// A bolt of another body: what it was first drawn by, and where it was last seen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Owned {
    owner: u32,
    radius: f32,
    by: By,
    at: Vec3,
    speed: f32,
    frame: u64,
    gone: f32,
}

impl Effects {
    /// What the bolt `id` of the body `owner`, now at `at` going `vel`, is drawn at and by: what
    /// its owner acted when it was first seen (`bolt_of`), or, where that was nothing known,
    /// what it acts now.
    pub fn bolt_from(
        &mut self,
        (id, owner): (u32, u32),
        side: Side,
        (at, vel): (Vec3, Vec3),
    ) -> (f32, By) {
        let known = self.owned.get(&id).filter(|o| o.owner == owner);
        let (radius, by) = match known.filter(|o| self.book.named(o.by.of)) {
            Some(o) => (o.radius, By { side, ..o.by }),
            None => self.bolt_of(owner, side),
        };
        let (speed, frame) = (vel.length(), self.frame);
        let seen = Owned {
            owner,
            radius,
            by,
            at,
            speed,
            frame,
            gone: 0.0,
        };
        self.owned.insert(id, seen);
        (radius, by)
    }

    /// What let the bolt go by which the body `by` can have landed a blow at `at`: one of its
    /// bolts that is there, or was a moment ago; the nearest.
    pub(super) fn struck_with(&self, by: u32, at: Vec3) -> Option<Of> {
        let near = |of: Of, pos: Vec3, speed: f32| {
            let far = (pos - at).length();
            let may = far < speed * AHEAD_SECS + BODY_ROOM && self.book.named(of);
            may.then_some((far, of))
        };
        let own = self.tracers.iter().filter(|_| by == OWN);
        let own = own.filter(|t| t.age < t.end + TOLD_SECS);
        let own = own.filter_map(|t| near(t.shot.ink.of, t.pos, t.shot.vel.length()));
        let his = self.owned.values().filter(|o| o.owner == by);
        let his = his.filter_map(|o| near(o.by.of, o.at, o.speed));
        let nearest = own.chain(his).min_by(|a, b| a.0.total_cmp(&b.0));
        nearest.map(|(_, of)| of)
    }

    /// The frame ends: what has been gone too long is forgotten.
    pub(super) fn owned_end(&mut self) {
        let (frame, dt) = (self.frame, self.dt);
        self.owned.retain(|_, o| {
            if o.frame != frame {
                o.gone += dt;
            }
            o.gone < TOLD_SECS
        });
    }
}

#[cfg(test)]
mod tests {
    use gm_core::sim::anim;
    use gm_core::tick::TickRate;

    use super::super::recipes::shipped_manifest;
    use super::super::{Fighter, FxMesh};
    use super::*;

    const THROWER: u32 = 7;
    const DT: f32 = 1.0 / 30.0;

    fn frame(fx: &mut Effects, of: Of, then: impl FnOnce(&mut Effects)) {
        fx.begin(DT);
        fx.acting(THROWER, of, 0.3);
        let thrower = Fighter {
            key: THROWER,
            feet: Vec3::ZERO,
            chest: 40.0,
            yaw: 0.0,
            anim: anim::CAST,
            swing: None,
            health: None,
            side: Side::Foe,
        };
        fx.fighter(&thrower, &mut FxMesh::default());
        then(fx);
        fx.end();
    }

    /// A bolt in the air stays what it was let go as when its owner begins the next thing, and
    /// its blow is its own; a blow elsewhere, or long after, is of what the owner does now.
    #[test]
    fn a_bolt_keeps_the_look_it_was_let_go_with() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("it");
        let id = |key: &str| Of::acting(pack.find(key).expect(key) + 1);
        let (ball, next) = (id("fireball"), id("venom_bolt"));
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        let vel = Vec3::X * 700.0;
        let at = |n: usize| Vec3::new(n as f32 * 700.0 * DT, 0.0, 44.0);
        for n in 0..12 {
            frame(&mut fx, if n < 3 { ball } else { next }, |fx| {
                let (_, by) = fx.bolt_from((5, THROWER), Side::Foe, (at(n), vel));
                assert_eq!(by.of, ball, "frame {n}");
            });
        }
        assert_eq!(fx.struck_with(THROWER, at(13)), Some(ball));
        assert_eq!(fx.struck_with(THROWER, Vec3::ZERO), None, "not that far");
        assert_eq!(fx.struck_with(8, at(13)), None, "nor another's");
        // Another bolt of the same body is of what it acts now.
        frame(&mut fx, next, |fx| {
            let (_, by) = fx.bolt_from((6, THROWER), Side::Foe, (Vec3::ZERO, vel));
            assert_eq!(by.of, next);
        });
        for _ in 0..12 {
            frame(&mut fx, next, |_| {});
        }
        assert_eq!(fx.struck_with(THROWER, at(13)), None, "long gone");
    }
}
