//! How a plain bolt breaks on the world (LOOK.md 13.14): a bolt whose recipe has an `impact` of
//! its own draws it where its flight ended on a wall or the ground, in place of the common breath
//! of dust. The own bolt's is made where its drawn flight met the world (`Effects::fly`);
//! another's, of which the zone says only that it is gone, where it was last seen, when no body
//! was in its way there (one that met a body is shown by that body's `hit`). A bolt that lays an
//! area is not asked: that area makes the `impact` (`Effects::released`). Nor is a bullet: the
//! zone tells of its mark.

use glam::Vec3;
use gm_model::fx::{Beat, Row};

use super::recipes::{Book, Ctx, Maker, Of, PROJECTILE, Place};
use super::{BULLET, By, Effects, Side};

/// How much farther another's bolt may have come than the frame last saw it, in seconds of its
/// flight over the frame's own length, and how wide and how tall a body is that may have stopped it there.
const UNSEEN_SECS: f32 = 0.06;
const BODY_WIDE: f32 = 32.0;
const BODY_TALL: (f32, f32) = (-20.0, 84.0);

/// Another's bolt in the air, as the last frame had it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Aloft {
    by: By,
    at: Vec3,
    vel: Vec3,
    radius: f32,
    frame: u64,
}

/// Whether a bolt at `at` that goes `on` may have met the body whose feet are at `feet`.
fn may_have_met(at: Vec3, on: Vec3, feet: Vec3) -> bool {
    let level = on.truncate();
    let along = (feet - at).truncate().dot(level) / level.length_squared().max(1e-6);
    let near = at + on * along.clamp(0.0, 1.0) - feet;
    near.truncate().length() < BODY_WIDE && (BODY_TALL.0..BODY_TALL.1).contains(&near.z)
}

impl Book {
    /// Whether a bolt of `of` that flew `vel` breaks by a look of its own on the world.
    pub fn breaks(&self, of: Of, vel: Vec3) -> bool {
        let look = self.find(of, Beat::Impact, Maker::Verb(PROJECTILE));
        look.is_some() && vel.length() < BULLET && !self.bursts(of) && !self.gift(of)
    }
}

impl Effects {
    /// Whether a bolt of `of` is drawn by its recipe from its flight to where it breaks: no solid
    /// core is put in it.
    pub fn whole(&self, of: Of, vel: Vec3) -> bool {
        self.book.breaks(of, vel)
    }

    /// A bolt drawn by `by` that flew `vel` met the world at `at`: its `impact`. What is drawn
    /// there knows the way it came (`Place::vel`), and its frame looks back along it: forward
    /// is off the wall.
    pub(super) fn breaks(&mut self, by: By, at: Vec3, vel: Vec3, radius: f32) {
        if !self.book.breaks(by.of, vel) {
            return;
        }
        let place = Place {
            at,
            vel,
            yaw: (-vel.y).atan2(-vel.x).to_degrees(),
            ..Place::default()
        };
        let row = Row {
            radius,
            speed: vel.length(),
            ..Row::default()
        };
        let ctx = Ctx {
            side: by.side,
            harmful: true,
            damage: by.damage,
        };
        let maker = Maker::Verb(PROJECTILE);
        self.moment(Beat::Impact, by.of, maker, place, row, ctx, None);
    }

    /// Another's bolt `id` is in this frame (`projectile`).
    pub(super) fn aloft(&mut self, id: u32, (at, vel): (Vec3, Vec3), radius: f32, by: By) {
        if by.side != Side::Own && self.book.breaks(by.of, vel) {
            let frame = self.frame;
            self.aloft.insert(
                id,
                Aloft {
                    by,
                    at,
                    vel,
                    radius,
                    frame,
                },
            );
        }
    }

    /// The frame ends: the others' bolts that are gone since the last one broke where they
    /// were, unless a body (or the eye, which the First Person style has no body for) was there.
    pub(super) fn aloft_end(&mut self) {
        // (Longer in a slow frame: the bolt flew on through all of it.)
        let (frame, unseen) = (self.frame, UNSEEN_SECS + self.dt);
        let gone = self.aloft.extract_if(|_, a| a.frame != frame);
        for (_, a) in gone.collect::<Vec<_>>() {
            let eye = self.eye.get() - Vec3::Z * gm_model::fx::EYE_UP;
            let mut feet = self.seen.values().map(|s| s.feet).chain([eye]);
            if !feet.any(|feet| may_have_met(a.at, a.vel * unseen, feet)) {
                self.breaks(a.by, a.at, a.vel, a.radius);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gm_core::geom::Capsule;
    use gm_core::tick::TickRate;
    use gm_core::vocab::DamageType;
    use gm_model::manifest::{FxBeatEntry, FxEntry, FxField};

    use super::super::recipes::shipped_manifest;
    use super::super::{Fighter, FxMesh, Shot};
    use super::*;

    const EYE: Vec3 = Vec3::new(0.0, -600.0, 60.0);

    /// A client whose Force Bolt breaks by a look of its own and whose Wand has none, and the
    /// row `key`.
    fn content(key: &str) -> (Effects, Of) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let rate = TickRate::TOWN;
        let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
        let mut m = shipped_manifest();
        let field = |(name, value): (&str, &str)| FxField {
            name: name.into(),
            value: value.into(),
        };
        let layer = [("shape", "glint"), ("at", "impact"), ("r", "9")];
        let layer = layer.into_iter().chain([("ink", "fire")]).map(field);
        m.fx.push(FxEntry {
            key: "test/breaks".into(),
            like: Some("verb/projectile".into()),
            beats: vec![FxBeatEntry {
                beat: "impact".into(),
                lasts: Some("0.2".into()),
                layers: vec![layer.collect()],
            }],
        });
        for (row, recipe) in [("force_blow", Some("test/breaks".into())), ("wand", None)] {
            let row = m.abilities.iter_mut().find(|a| a.key == row);
            row.expect("a row of the content").fx = recipe;
        }
        let mut fx = Effects::default();
        fx.know(Some(&m), Some(&pack));
        fx.paced(rate);
        let of = Of::acting(pack.find(key).expect(key) + 1);
        (fx, of)
    }

    fn by(of: Of, side: Side) -> By {
        By {
            of,
            damage: Some(DamageType::Blunt),
            side,
        }
    }

    /// Where the bolts of `content` broke, the ways they came and the ways their frames look.
    fn impacts(fx: &Effects) -> Vec<(Vec3, Vec3, f32)> {
        let looks = |m: &&super::super::Moment| fx.book.lasts(m.look, &m.row) == 0.2;
        let made = fx.moments[2].iter().filter(looks);
        made.map(|m| (m.place.at, m.place.vel, m.place.yaw))
            .collect()
    }

    /// LOOK.md 13.14: an own bolt with an `impact` draws it where it met the wall, by the way
    /// it came and looking back along it, and no dust; an arrow with one stands there besides;
    /// one that met a body draws none; one without keeps the dust; a bullet draws neither.
    #[test]
    fn an_own_bolt_breaks_on_the_wall_it_met() {
        let mut world = gm_core::collide::BoxWorld::floor();
        world.push(Vec3::new(300.0, -99.0, 0.0), Vec3::new(320.0, 99.0, 99.0));
        let man = Capsule::upright(Vec3::new(200.0, 0.0, 0.0), 14.0, 56.0);
        let flown = |key: &str, arrow: bool, speed: f32, bodies: &[(u32, Capsule)]| {
            let (mut fx, of) = content(key);
            fx.launch(Shot {
                tick: 7,
                from: Vec3::new(0.0, 0.0, 40.0),
                vel: Vec3::X * speed,
                fall: 0.0,
                radius: 3.0,
                life: 3.0,
                pierce: 0,
                ink: by(of, Side::Own),
            });
            if arrow {
                fx.it_sticks();
            }
            for _ in 0..18 {
                fx.begin(1.0 / 60.0);
                fx.fly(&world, bodies);
                fx.end();
            }
            let dust = fx.struck.iter().filter(|s| s.age < super::super::DUST_SECS);
            (impacts(&fx), dust.count(), fx.struck.len())
        };
        let (at, dust, stands) = flown("force_blow", false, 1200.0, &[]);
        let [(at, vel, yaw)] = at[..] else {
            panic!("one: {at:?}")
        };
        assert!((at.x - 300.0).abs() < 1.0, "{at:?}");
        assert_eq!((dust, stands), (0, 0), "in place of the dust");
        assert!(vel.x > 1000.0 && (yaw.abs() - 180.0).abs() < 1e-3);
        let (at, dust, stands) = flown("force_blow", true, 1200.0, &[]);
        assert_eq!((at.len(), dust, stands), (1, 0, 1), "the arrow stands");
        let (at, dust, _) = flown("force_blow", false, 1200.0, &[(9, man)]);
        assert!(at.is_empty() && dust == 0, "its `hit` shows it");
        let (at, dust, _) = flown("wand", false, 1200.0, &[]);
        assert!(at.is_empty() && dust == 1, "the common dust");
        let (at, dust, _) = flown("force_blow", false, 20_000.0, &[]);
        assert!(at.is_empty() && dust == 0, "the zone tells of a bullet's");
    }

    /// Another's bolt breaks where it was last seen; not on a body, and not of a row whose
    /// bolt lays an area (that area says where it struck).
    #[test]
    fn anothers_bolt_breaks_where_it_was_last_seen() {
        let gone_at = |key: &str, body: Option<Vec3>, dt: f32| {
            let (mut fx, of) = content(key);
            for n in 0..6 {
                let mut mesh = FxMesh::default();
                fx.begin(dt);
                if let Some(feet) = body {
                    let f = Fighter {
                        key: 9,
                        feet,
                        chest: 32.0,
                        yaw: 0.0,
                        anim: gm_core::sim::anim::IDLE,
                        swing: None,
                        side: Side::Friend,
                        health: None,
                    };
                    fx.fighter(&f, &mut mesh);
                }
                if n < 4 {
                    let at = Vec3::new(20.0 * n as f32, 0.0, 40.0);
                    let vel = Vec3::X * 1280.0;
                    fx.projectile(3, at, vel, 3.0, by(of, Side::Foe), EYE, &mut mesh);
                }
                fx.draw(EYE, &mut mesh);
                fx.end();
            }
            impacts(&fx)
        };
        let gone = |key: &str, body: Option<Vec3>| gone_at(key, body, 1.0 / 64.0);
        let open = gone("force_blow", None);
        assert!(open.len() == 1 && open[0].0 == Vec3::new(60.0, 0.0, 40.0));
        let far = Vec3::new(60.0, 200.0, 0.0);
        assert_eq!(gone("force_blow", Some(far)).len(), 1);
        assert!(gone("force_blow", Some(Vec3::new(120.0, 0.0, 0.0))).is_empty());
        // (At eight frames a second it may have flown on to a body a fifth of a second off.)
        let off = Some(Vec3::new(280.0, 0.0, 0.0));
        assert_eq!(gone("force_blow", off).len(), 1);
        assert!(gone_at("force_blow", off, 0.125).is_empty());
        assert!(gone("fireball", None).is_empty());
    }
}
