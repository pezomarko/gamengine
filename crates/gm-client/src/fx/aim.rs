//! Where the area a body casts will land, as far as a client can know it (FEEL.md 1.1,
//! LOOK.md 13.15): the zone's own rules for placing an area (`Zone::spawn_area_from_step`,
//! `Zone::aim_point`, a bolt's flight), run in the client's picture of the world and of
//! the bodies. A telegraph is drawn there from the cast's first tick; the zone alone says
//! where the area truly lands.
//!
//! What a client cannot know: another body's chosen target (it is on no snapshot: its
//! area is traced along its facing, which the zone turns to the target), and bodies that
//! are not in its picture.

use glam::Vec3;
use gm_core::geom::{Capsule, ray_capsule, sweep_sphere_capsule};
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::{Ability, AreaEffect, Origin, Shape, Trigger, Verb};

/// A body that casts, as the frame has it: its feet, its eye, where it looks (degrees; a
/// positive pitch looks down).
#[derive(Clone, Copy, Debug)]
pub struct Caster {
    pub feet: Vec3,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

/// The body a cast is aimed at, where the client knows it (the own Classic target): its
/// capsule and how it moves.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub capsule: Capsule,
    pub vel: Vec3,
}

/// The area an ability's cast makes: its first step's own, or the one its bolt bursts in
/// where it meets something.
pub fn area_of(ability: &Ability) -> Option<&AreaEffect> {
    match &ability.steps.first()?.verb {
        Verb::AreaEffect(area) => Some(area),
        Verb::Projectile(p) => p.on_hit.iter().find_map(|t| match t {
            Trigger::Area(area) => Some(area),
            Trigger::Status(_) => None,
        }),
        _ => None,
    }
}

/// The numbers a telegraph is drawn from: a cone's length and its whole angle, or a
/// disc's radius (a sphere's, a cylinder's); nothing for a shape that has neither.
pub fn shape_of(area: &AreaEffect) -> (f32, f32, f32) {
    match area.shape {
        Shape::Cone {
            length,
            half_angle_deg,
        } => (length, half_angle_deg * 2.0, 0.0),
        Shape::Sphere { radius } | Shape::Cylinder { radius, .. } => (0.0, 0.0, radius),
        Shape::Box { .. } => (0.0, 0.0, 0.0),
    }
}

fn feet_of(cap: &Capsule) -> Vec3 {
    cap.a - Vec3::Z * cap.radius
}

/// A point dropped to the ground as the zone drops an aim: straight down, as far as 1,024
/// units.
fn dropped(world: &dyn CollisionWorld, from: Vec3) -> Vec3 {
    let down = world.trace(Hull::Point, from, from - Vec3::Z * 1024.0);
    if down.start_solid { from } else { down.end }
}

/// `Zone::aim_point` in the client's picture: the first body or surface along the view
/// within `range`, dropped to the ground; under a body, its feet.
fn aim_point(
    by: &Caster,
    range: f32,
    world: &dyn CollisionWorld,
    bodies: &[(u32, Capsule)],
) -> Vec3 {
    let dir = gm_core::sim::view_dir(by.yaw, by.pitch);
    let mut reach = range
        * world
            .trace(Hull::Point, by.eye, by.eye + dir * range)
            .fraction;
    let mut body = None;
    for (_, cap) in bodies {
        if let Some(t) = ray_capsule(by.eye, dir, reach, cap) {
            (reach, body) = (t, Some(feet_of(cap)));
        }
    }
    let from = match body {
        Some(feet) => feet + Vec3::Z * 8.0,
        None => by.eye + dir * (reach - 4.0).max(0.0),
    };
    dropped(world, from)
}

/// Where the bolt of `ability` would end if it were let go now, dropped to the ground: the
/// first surface or body on its way within its life. Nothing where it would meet nothing.
fn bolt_end(
    p: &gm_core::vocab::Projectile,
    by: &Caster,
    target: Option<&Target>,
    world: &dyn CollisionWorld,
    bodies: &[(u32, Capsule)],
    dt: f32,
) -> Option<Vec3> {
    let from = match p.spawn {
        Origin::Weapon { offset } => {
            let (fwd, right) = gm_core::movement::yaw_vectors(by.yaw);
            by.eye + fwd * offset[0] + right * offset[1] + Vec3::Z * offset[2]
        }
        _ => by.eye,
    };
    // Led at its target when that is in sight, as the zone leads it (MODES.md 5.3); else
    // along the look.
    let led = target
        .filter(|t| {
            world
                .trace(Hull::Point, by.eye, t.capsule.center())
                .fraction
                >= 1.0
        })
        .map(|t| {
            let point =
                gm_core::sim::aim::lead(from, t.capsule.center(), t.vel, p.speed, p.gravity_scale);
            (point - from).normalize_or_zero()
        })
        .filter(|d| d.length_squared() > 0.5);
    let dir = led.unwrap_or_else(|| gm_core::sim::view_dir(by.yaw, by.pitch));
    let fall = gm_core::movement::MoveVars::QUAKE.gravity * p.gravity_scale;
    let life = p.lifetime as f32 * dt;
    // Its way in pieces: straight when nothing pulls it down.
    let pieces = if fall > 0.0 { 24 } else { 1 };
    let at = |t: f32| from + dir * p.speed * t - Vec3::Z * (0.5 * fall * t * t);
    for i in 0..pieces {
        let (a, b) = (
            at(life * i as f32 / pieces as f32),
            at(life * (i + 1) as f32 / pieces as f32),
        );
        let wall = world.trace(Hull::Point, a, b).fraction;
        let body = bodies
            .iter()
            .filter_map(|(_, cap)| sweep_sphere_capsule(a, b, p.radius, cap))
            .fold(f32::INFINITY, f32::min);
        let stop = wall.min(body);
        if stop < 1.0 {
            let met = a.lerp(b, stop);
            // (From a little short of what it met, as the zone drops an aim.)
            let short = met - (b - a).normalize_or_zero() * 4.0;
            return Some(dropped(world, short));
        }
    }
    None
}

/// Where the area `ability` casts will land, for the body `by`, among `bodies` (the other
/// bodies of the picture) in `world`; `target` is the body it is aimed at where the client
/// knows one, `range` the ability's reach for a target-action, `dt` a tick's seconds.
/// `None`: the ability casts no area. `Some(None)`: its area would land nowhere now (a
/// bolt that meets nothing).
pub fn lands(
    ability: &Ability,
    by: &Caster,
    target: Option<&Target>,
    world: &dyn CollisionWorld,
    bodies: &[(u32, Capsule)],
    dt: f32,
) -> Option<Option<Vec3>> {
    let step = &ability.steps.first()?.verb;
    if let Verb::Projectile(p) = step {
        area_of(ability)?;
        return Some(bolt_end(p, by, target, world, bodies, dt));
    }
    let area = area_of(ability)?;
    Some(Some(match area.origin {
        Origin::SelfFeet => by.feet,
        Origin::SelfEyes => by.eye,
        Origin::Weapon { offset } => {
            let (fwd, right) = gm_core::movement::yaw_vectors(by.yaw);
            by.eye + fwd * offset[0] + right * offset[1] + Vec3::Z * offset[2]
        }
        Origin::Point(p) => Vec3::from(p),
        Origin::Aim { range } => {
            // Under its target when that is within the ability's range and in sight.
            let under = target.filter(|t| {
                let centre = t.capsule.center();
                (centre - by.feet).truncate().length() <= ability.range
                    && world.trace(Hull::Point, by.eye, centre).fraction >= 1.0
            });
            match under {
                Some(t) => dropped(world, feet_of(&t.capsule) + Vec3::Z * 8.0),
                None => aim_point(by, range, world, bodies),
            }
        }
        Origin::Impact => return Some(None),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::collide::BoxWorld;
    use gm_core::sim::test_content;
    use gm_core::tick::TickRate;

    const DT: f32 = 1.0 / 64.0;

    fn caster(yaw: f32, pitch: f32) -> Caster {
        let feet = Vec3::new(0.0, 0.0, 0.0);
        Caster {
            feet,
            eye: feet + Vec3::Z * 46.0,
            yaw,
            pitch,
        }
    }

    /// LOOK.md 13.15: the aim is the zone's. An area at the feet lands at the feet; an
    /// aimed one where the look meets the floor within its range, or under the first body
    /// on the look, or under the target a client knows; a bursting bolt's where its line
    /// meets a body or the world, dropped to the floor, and nowhere when it meets nothing.
    #[test]
    fn an_area_lands_where_the_zone_would_put_it() {
        let world = BoxWorld::floor();
        let pack = test_content::pack(TickRate::COMBAT);
        let ability = |key: &str| &pack.abilities[pack.find(key).expect(key) as usize].ability;
        let on_floor = |p: Option<Option<Vec3>>| p.flatten().expect("a place");
        // (The test pack's areas: what it has of each origin is asked by its shape.)
        let areas: Vec<&Ability> = pack
            .abilities
            .iter()
            .map(|d| &d.ability)
            .filter(|a| area_of(a).is_some())
            .collect();
        assert!(!areas.is_empty(), "the test pack casts an area");
        let by = caster(0.0, 20.0);
        for a in &areas {
            let area = area_of(a).unwrap();
            let at = lands(a, &by, None, &world, &[], DT);
            match (&a.steps[0].verb, area.origin) {
                (Verb::AreaEffect(_), Origin::SelfFeet) => assert_eq!(on_floor(at), by.feet),
                (Verb::AreaEffect(_), Origin::Aim { range }) => {
                    // Looking 20 degrees down from 46 up: the floor 126 units ahead (4 short
                    // of it along the look), or the range's end dropped.
                    let p = on_floor(at);
                    let ahead = (46.0 / 20f32.to_radians().tan()).min(range);
                    assert!((p.x - ahead).abs() < 5.0 && p.y.abs() < 0.01, "{p:?}");
                    assert!(p.z.abs() < 0.2, "on the floor: {p:?}");
                }
                _ => {}
            }
        }
        // A body on the look: under its feet. A target the client knows: under it.
        let aimed = areas
            .iter()
            .find(|a| matches!(area_of(a).unwrap().origin, Origin::Aim { .. }));
        if let Some(a) = aimed {
            let cap = Capsule::upright(Vec3::new(100.0, 0.0, 0.0), 14.0, 56.0);
            let level = caster(0.0, 0.0);
            let p = on_floor(lands(a, &level, None, &world, &[(7, cap)], DT));
            assert!((p - Vec3::new(100.0, 0.0, 0.0)).length() < 0.2, "{p:?}");
            let aside = Capsule::upright(Vec3::new(60.0, 80.0, 0.0), 14.0, 56.0);
            let target = Target {
                capsule: aside,
                vel: Vec3::ZERO,
            };
            let p = on_floor(lands(a, &level, Some(&target), &world, &[(7, cap)], DT));
            assert!((p - Vec3::new(60.0, 80.0, 0.0)).length() < 0.2, "{p:?}");
        }
        // The Firebolt bursts in nothing: no area, no place. A plain blow neither.
        assert_eq!(lands(ability("firebolt"), &by, None, &world, &[], DT), None);
        assert_eq!(lands(ability("sword"), &by, None, &world, &[], DT), None);
    }

    /// A bolt that bursts lands where its line ends: on a body in its way, on the floor it
    /// is aimed at, and nowhere when it flies out its life in the open.
    #[test]
    fn a_bursting_bolt_lands_where_its_line_ends() {
        let world = BoxWorld::floor();
        let p = gm_core::vocab::Projectile {
            speed: 900.0,
            gravity_scale: 0.0,
            radius: 6.0,
            lifetime: 192,
            spawn: Origin::Weapon {
                offset: [16.0, 4.0, -2.0],
            },
            ..test_bolt()
        };
        let down = caster(0.0, 10.0);
        let end = bolt_end(&p, &down, None, &world, &[], DT).expect("the floor");
        // From 44 up, 10 degrees down: 249.5 units on, and 16 more for the hand.
        assert!(
            (end.x - (16.0 + 44.0 / 10f32.to_radians().tan())).abs() < 6.0,
            "{end:?}"
        );
        assert!(end.z.abs() < 0.2 && (end.y + 4.0).abs() < 0.01, "{end:?}");
        let cap = Capsule::upright(Vec3::new(120.0, -4.0, 0.0), 14.0, 56.0);
        let end = bolt_end(&p, &down, None, &world, &[(3, cap)], DT).expect("the body");
        assert!(
            end.x > 90.0 && end.x < 110.0 && end.z.abs() < 0.2,
            "{end:?}"
        );
        let up = caster(0.0, -10.0);
        assert_eq!(bolt_end(&p, &up, None, &world, &[], DT), None);
    }

    fn test_bolt() -> gm_core::vocab::Projectile {
        let pack = test_content::pack(TickRate::COMBAT);
        let firebolt = &pack.abilities[pack.find("firebolt").unwrap() as usize].ability;
        match &firebolt.steps[0].verb {
            Verb::Projectile(p) => p.clone(),
            _ => unreachable!("the Firebolt is a bolt"),
        }
    }
}
