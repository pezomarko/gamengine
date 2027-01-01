//! Whose look another's bolt has for as long as it flies: that of the ability the zone says let it
//! go (`SpawnInfo::Projectile`, PROTOCOL.md 68). Where it says none the bolt is drawn by what its
//! owner last acted, asked once, when the bolt is first seen: an owner that has begun its next
//! ability while a slow stone is in the air does not turn the stone into the next thing it throws
//! (LOOK.md 13.14). Whose its blow is the zone says too (`FromZone::Hit`, `Effects::hit_by`).

use super::{By, Effects, Of, Side};

/// How long what is known of a bolt is kept when the frames have it no longer.
const KEPT_SECS: f32 = 0.35;
/// How long a bolt whose owner is not yet known to act anything is not drawn: the word of what
/// it acts is a few frames behind the first bolt of a body just come into sight.
const ASKED_SECS: f32 = 0.1;

/// A bolt of another body: what let it go, what it is drawn by, and when.
#[derive(Clone, Copy, Debug)]
pub(super) struct Owned {
    owner: u32,
    /// The ability its owner acted when it was first seen, whether its row names a recipe or
    /// none; the bolt of a row with none is drawn as the common one, and stays that.
    of: Of,
    radius: f32,
    by: By,
    frame: u64,
    gone: f32,
    /// For how long it has been in sight.
    seen: f32,
}

impl Effects {
    /// The ability of an area of the body `owner`: the one `said` to have made it
    /// (`SpawnInfo::Area`), or, where that is 0, what its owner last acted.
    pub fn area_from(&self, owner: u32, said: u16) -> Of {
        match said {
            0 => self.acted(owner),
            _ => Of::acting(said),
        }
    }

    /// What the bolt `id` of the body `owner` is drawn at and by: the ability `said` to have let
    /// it go (`SpawnInfo::Projectile`, a sample's `acting`). Where that is 0, what its owner acted
    /// when it was first seen (`bolt_of`), or, where that was nothing known, what it acts now;
    /// and None for the moment in which its owner's act is not known at all: it is not drawn as
    /// a bolt of nothing first and as itself after.
    pub fn bolt_from(
        &mut self,
        (id, owner): (u32, u32),
        said: u16,
        side: Side,
    ) -> Option<(f32, By)> {
        if said != 0 {
            return Some(self.bolt_as(Of::acting(said), side));
        }
        let old = self.owned.get(&id).filter(|o| o.owner == owner);
        // (An act that throws nothing did not let it go: asked again for a moment.)
        let throws = |of: Of| self.book.bolt(of).1 > 0.0;
        let told = old.filter(|o| o.of != Of::Unknown && (throws(o.of) || o.seen >= ASKED_SECS));
        let (of, (radius, by)) = match told {
            Some(o) => (o.of, (o.radius, By { side, ..o.by })),
            None => (self.acted(owner), self.bolt_of(owner, side)),
        };
        let frame = self.frame;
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
            frame,
            gone: 0.0,
            seen,
        };
        self.owned.insert(id, bolt);
        (of != Of::Unknown || seen >= ASKED_SECS).then_some((radius, by))
    }

    /// The frame ends: what has been gone too long is forgotten.
    pub(super) fn owned_end(&mut self) {
        let (frame, dt) = (self.frame, self.dt);
        self.owned.retain(|_, o| {
            if o.frame != frame {
                o.gone += dt;
            }
            o.gone < KEPT_SECS
        });
    }
}

#[cfg(test)]
mod tests {
    use gm_core::sim::anim;
    use gm_core::tick::TickRate;

    use super::super::recipes::shipped_manifest;
    use glam::Vec3;

    use super::super::{Beat, Fighter, FxMesh, MELEE, Maker};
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

    /// A bolt in the air stays what it was let go as when its owner begins the next thing; so too
    /// where the row of the first names no recipe: it stays the common bolt.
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
        for n in 0..12 {
            frame(&mut fx, if n < 3 { ball } else { next }, |fx| {
                let bolt = fx.bolt_from((5, THROWER), 0, Side::Foe);
                assert_eq!(bolt.expect("drawn").1.of, drawn_by, "frame {n}");
            });
        }
        // Another bolt of the same body is of what it acts now.
        frame(&mut fx, next, |fx| {
            let bolt = fx.bolt_from((6, THROWER), 0, Side::Foe);
            assert_eq!(bolt.expect("drawn").1.of, next);
        });
    }

    /// A bolt is drawn as the ability the zone says let it go, though its owner is first seen in
    /// its next one, or in none.
    #[test]
    fn a_bolt_is_what_the_zone_says_it_is() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("it");
        let id = |key: &str| pack.find(key).expect(key) + 1;
        let (ball, next) = (id("fireball"), id("venom_bolt"));
        for acts in [Of::acting(next), Of::Unknown] {
            let mut fx = Effects::default();
            fx.know(Some(&shipped_manifest()), Some(&pack));
            frame(&mut fx, acts, |fx| {
                let bolt = fx.bolt_from((5, THROWER), ball, Side::Foe);
                assert_eq!(bolt.expect("at once").1.of, Of::acting(ball));
            });
        }
    }

    /// And so is an area: first seen when its owner has begun another act, it has its own look
    /// from its first frame, and while it lies. One the zone names no ability of is its owner's
    /// last.
    #[test]
    fn an_area_is_what_the_zone_says_it_is() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("it");
        let id = |key: &str| pack.find(key).expect(key) + 1;
        let (ground, next) = (id("sanctuary"), id("fireball"));
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        for _ in 0..3 {
            frame(&mut fx, Of::acting(next), |fx| {
                let of = fx.area_from(THROWER, ground);
                let lies = (Vec3::ZERO, 0.0);
                fx.area(
                    8,
                    lies,
                    96.0,
                    None,
                    false,
                    (of, Some(THROWER)),
                    &mut FxMesh::default(),
                );
                assert_eq!(fx.areas[&8].of, Of::acting(ground));
                assert_eq!(fx.area_from(THROWER, 0), Of::acting(next));
            });
        }
    }

    /// A blow is drawn as the ability the zone says it is of, whatever its striker acts by now
    /// and whatever area of its pulses there; where the zone says none, as what it acts.
    #[test]
    fn a_blow_is_drawn_as_the_ability_the_zone_says() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("it");
        let id = |key: &str| pack.find(key).expect(key) + 1;
        let (stone, thorn) = (id("fireball"), id("venom_bolt"));
        for (said, drawn) in [(stone, stone), (thorn, thorn), (0, thorn)] {
            let mut fx = Effects::default();
            fx.know(Some(&shipped_manifest()), Some(&pack));
            for n in 0..3 {
                frame(&mut fx, Of::acting(thorn), |fx| {
                    if n == 2 {
                        fx.hit_by(THROWER, said);
                        fx.seen_hit(Vec3::new(90.0, 0.0, 44.0), 9, 5);
                        let made = fx.moments[1].last().expect("a spark").look;
                        let own = |of: u16| {
                            let found =
                                fx.book.find(Of::acting(of), Beat::Hit, Maker::First(MELEE));
                            found.expect("its own")
                        };
                        assert_eq!(made, own(drawn), "said {said}");
                    }
                });
            }
        }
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
                    let bolt = fx.bolt_from((5, THROWER), 0, Side::Foe);
                    first = first.or(bolt.map(|(_, by)| (n, by.of)));
                });
            }
            let of = if told_at.is_some() { ball } else { Of::Unknown };
            assert_eq!(first, Some((drawn_at, of)));
        }
    }
}
