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
/// How long a bolt whose owner is not yet known to act anything is not drawn: the word of what
/// it acts is a few frames behind the first bolt of a body just come into sight.
const ASKED_SECS: f32 = 0.1;

/// A bolt of another body: what let it go, what it is drawn by, and where it was last seen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Owned {
    owner: u32,
    /// The ability its owner acted when it was first seen, whether its row names a recipe or
    /// none; the bolt of a row with none is drawn as the common one, and stays that.
    of: Of,
    radius: f32,
    by: By,
    at: Vec3,
    speed: f32,
    frame: u64,
    gone: f32,
    /// For how long it has been in sight.
    seen: f32,
}

impl Effects {
    /// What the bolt `id` of the body `owner`, now at `at` going `vel`, is drawn at and by: what
    /// its owner acted when it was first seen (`bolt_of`), or, where that was nothing known,
    /// what it acts now. None for the moment in which its owner's act is not known at all: it
    /// is not drawn as a bolt of nothing first and as itself after.
    pub fn bolt_from(
        &mut self,
        (id, owner): (u32, u32),
        side: Side,
        (at, vel): (Vec3, Vec3),
    ) -> Option<(f32, By)> {
        let old = self.owned.get(&id).filter(|o| o.owner == owner);
        // (An act that throws nothing did not let it go: asked again for a moment.)
        let throws = |of: Of| self.book.bolt(of).1 > 0.0;
        let told = old.filter(|o| o.of != Of::Unknown && (throws(o.of) || o.seen >= ASKED_SECS));
        let (of, (radius, by)) = match told {
            Some(o) => (o.of, (o.radius, By { side, ..o.by })),
            None => (self.acted(owner), self.bolt_of(owner, side)),
        };
        let (speed, frame) = (vel.length(), self.frame);
        let aged = if old.is_some_and(|o| o.frame != frame) {
            self.dt
        } else {
            0.0
        };
        let seen = old.map_or(0.0, |o| o.seen) + aged;
        let bolt = Owned {
            owner,
            of,
            radius,
            by,
            at,
            speed,
            frame,
            gone: 0.0,
            seen,
        };
        self.owned.insert(id, bolt);
        (of != Of::Unknown || seen >= ASKED_SECS).then_some((radius, by))
    }

    /// What let the bolt go by which the body `by` can have landed a blow at `at`: one of its
    /// bolts that is there, or was a moment ago; the nearest.
    pub(super) fn struck_with(&self, by: u32, at: Vec3) -> Option<Of> {
        let near = |of: Of, pos: Vec3, speed: f32| {
            let far = (pos - at).length();
            let may = far < speed * AHEAD_SECS + BODY_ROOM && of != Of::Unknown;
            may.then_some((far, of))
        };
        let own = self.tracers.iter().filter(|_| by == OWN);
        let own = own.filter(|t| t.age < t.end + TOLD_SECS);
        let own = own.filter_map(|t| near(t.shot.ink.of, t.pos, t.shot.vel.length()));
        let his = self.owned.values().filter(|o| o.owner == by);
        let his = his.filter_map(|o| near(o.of, o.at, o.speed));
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
    /// its blow is its own; a blow elsewhere, or long after, is of what the owner does now. So
    /// too where the row of the first names no recipe: it stays the common bolt, and its blow
    /// is not the next ability's.
    #[test]
    fn a_bolt_keeps_the_look_it_was_let_go_with() {
        keeps(true);
        keeps(false);
    }

    fn keeps(named: bool) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("it");
        let id = |key: &str| Of::acting(pack.find(key).expect(key) + 1);
        let (ball, next) = (id("fireball"), id("venom_bolt"));
        let mut m = shipped_manifest();
        if !named {
            let row = m.abilities.iter_mut().find(|a| a.key == "fireball");
            row.expect("a row of the content").fx = None;
        }
        let mut fx = Effects::default();
        fx.know(Some(&m), Some(&pack));
        let drawn_by = if named { ball } else { Of::Unknown };
        let vel = Vec3::X * 700.0;
        let at = |n: usize| Vec3::new(n as f32 * 700.0 * DT, 0.0, 44.0);
        for n in 0..12 {
            frame(&mut fx, if n < 3 { ball } else { next }, |fx| {
                let bolt = fx.bolt_from((5, THROWER), Side::Foe, (at(n), vel));
                assert_eq!(bolt.expect("drawn").1.of, drawn_by, "frame {n}");
            });
        }
        assert_eq!(fx.struck_with(THROWER, at(13)), Some(ball));
        assert_eq!(fx.struck_with(THROWER, Vec3::ZERO), None, "not that far");
        assert_eq!(fx.struck_with(8, at(13)), None, "nor another's");
        // Another bolt of the same body is of what it acts now.
        frame(&mut fx, next, |fx| {
            let bolt = fx.bolt_from((6, THROWER), Side::Foe, (Vec3::ZERO, vel));
            assert_eq!(bolt.expect("drawn").1.of, next);
        });
        for _ in 0..12 {
            frame(&mut fx, next, |_| {});
        }
        assert_eq!(fx.struck_with(THROWER, at(13)), None, "long gone");
    }

    /// A body just come into sight lets a bolt go before the frames know what it acts: nothing is
    /// drawn until they do, and then the bolt as it is; of a body that goes on telling
    /// nothing the plain bolt is drawn a moment later.
    #[test]
    fn a_bolt_of_nobody_known_waits_a_moment() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("it");
        let ball = Of::acting(pack.find("fireball").expect("it") + 1);
        for (told_at, drawn_at) in [(Some(2), 2), (None, 3)] {
            let mut fx = Effects::default();
            fx.know(Some(&shipped_manifest()), Some(&pack));
            let mut first = None;
            for n in 0..8 {
                let told = told_at.is_some_and(|at| n >= at);
                frame(&mut fx, if told { ball } else { Of::Unknown }, |fx| {
                    let at = Vec3::X * (n as f32 * 20.0);
                    let bolt = fx.bolt_from((5, THROWER), Side::Foe, (at, Vec3::X * 700.0));
                    first = first.or(bolt.map(|(_, by)| (n, by.of)));
                });
            }
            let of = if told_at.is_some() { ball } else { Of::Unknown };
            assert_eq!(first, Some((drawn_at, of)));
        }
    }
}
