//! What aiming with the middle of the frame adds to it (MODES.md 15): the own shot of the
//! First Person style drawn out of the weapon to the point under the sight, the closer look
//! of a weapon that has no sights of its own, and what the weapon in hand does not reach.

use super::*;

/// The closer look of a weapon with no sights of its own, held on the right button (MODES.md
/// 3.8): the frame half as near again, and the mouse as much slower. The picture's alone: the
/// shot is what it was.
const CLOSER: f32 = 1.5;
/// How long the frame takes to come nearer, and to go back.
const CLOSER_SECS: f32 = 0.12;

/// The frame's zoom `dt` seconds on from `zoom`, with the button held or not; none at once
/// with nothing in hand that has a closer look (`None`).
pub(super) fn looked_closer(zoom: f32, held: Option<bool>, dt: f32) -> f32 {
    let step = (CLOSER - 1.0) * dt / CLOSER_SECS;
    match held {
        Some(true) => (zoom + step).min(CLOSER),
        Some(false) => (zoom - step).clamp(1.0, CLOSER),
        None => 1.0,
    }
}

/// What the weapon in hand shoots, in a style that aims with the middle of the frame.
pub(super) fn sight_bolt(c: &ClientState) -> Option<&gm_core::vocab::Projectile> {
    let kit = &c.sheet.kit;
    if kit.mode == gm_core::vocab::Mode::Rpg {
        return None;
    }
    let hand = kit.abilities.get(c.mover.in_hand(kit)? as usize)?;
    hand.steps.iter().find_map(|s| match &s.verb {
        gm_core::vocab::Verb::Projectile(p) => Some(p),
        _ => None,
    })
}

/// How far a sight is asked about a body under it.
const SIGHT_FAR: f32 = 8192.0;

/// Whether the shot at the body under the sight does not get there: `sight` is where the frame
/// is seen from and the way it looks, `eye` the body's own, `bolt` what is shot and the seconds
/// it flies. It is over before it is there, or it has dropped under the body's feet by then.
/// `false` with no body under the sight.
pub(super) fn falls_short(
    world: &dyn CollisionWorld,
    sight: (Vec3, Vec3),
    eye: Vec3,
    (bolt, secs): (&gm_core::vocab::Projectile, f32),
    bodies: impl Iterator<Item = gm_core::geom::Capsule>,
) -> bool {
    let (from, look) = sight;
    let wall = SIGHT_FAR
        * world
            .trace(Hull::Point, from, from + look * SIGHT_FAR)
            .fraction;
    let under = bodies.fold(None, |near: Option<(f32, _)>, body| {
        let reach = near.map_or(wall, |(reach, _)| reach);
        let met = gm_core::geom::ray_capsule(from, look, reach, &body);
        met.map(|reach| (reach, body)).or(near)
    });
    under.is_some_and(|(reach, body)| {
        let at = from + look * reach;
        let there = (at - eye).length() / bolt.speed.max(1.0);
        let drop = 0.5 * MoveVars::QUAKE.gravity * bolt.gravity_scale * there * there;
        there > secs || at.z - drop < body.a.z.min(body.b.z) - body.radius
    })
}

/// How far the look from `eye` along `dir` goes to the first thing it meets within `range`:
/// the world or a body.
fn sight_reach(
    world: &dyn CollisionWorld,
    eye: Vec3,
    dir: Vec3,
    range: f32,
    bodies: impl Iterator<Item = gm_core::geom::Capsule>,
) -> f32 {
    let wall = range * world.trace(Hull::Point, eye, eye + dir * range).fraction;
    bodies.fold(wall, |reach, body| {
        gm_core::geom::ray_capsule(eye, dir, reach, &body).unwrap_or(reach)
    })
}

/// How the own shot of the kit's `ability` (its `step`, the bolt `p`) is drawn in the First
/// Person style, tested along `dir` from the eye (MODES.md 3.3): out of the weapon, as thick
/// as the pack's row has it (the kit's is a line, `Projectile::along_the_sight`), to the
/// point under the sight.
pub(super) fn from_hand(
    pack: Option<&ContentPack>,
    c: &ClientState,
    (ability, step): (u8, u8),
    p: &gm_core::vocab::Projectile,
    (world, eye, dir): (&dyn CollisionWorld, Vec3, Vec3),
    team: u8,
) -> crate::fx::FromHand {
    use gm_core::vocab::{Origin, Verb};
    let ability = &c.sheet.kit.abilities[ability as usize];
    let row = pack
        .zip((ability.id.0 as usize).checked_sub(1))
        .and_then(|(pack, i)| pack.abilities.get(i)?.ability.steps.get(step as usize))
        .and_then(|s| match &s.verb {
            Verb::Projectile(row) => Some(row),
            _ => None,
        })
        .unwrap_or(p);
    let offset = match row.spawn {
        Origin::Weapon { offset } => offset,
        _ => [0.0; 3],
    };
    let range = p.speed * p.lifetime as f32 * c.rate.dt();
    let bodies = rpg_bodies_of(c, team);
    let capsules = bodies.iter().map(crate::rpg::Body::capsule);
    let reach = sight_reach(world, eye, dir, range, capsules);
    crate::fx::FromHand {
        aside: from_the_weapon(offset, (c.mover.yaw, c.mover.pitch), reach),
        meets: reach / p.speed.max(1.0),
        radius: row.radius,
        powder: ability.firearm.is_some(),
    }
}

/// Where the weapon in the view lets its shot go, from the eye: `offset` ahead, right and up
/// of the look (yaw, pitch); short of a thing the look meets nearer than twice as far off.
fn from_the_weapon(offset: [f32; 3], (yaw, pitch): (f32, f32), reach: f32) -> Vec3 {
    let ahead = gm_core::sim::view_dir(yaw, pitch);
    let (_, right) = gm_core::movement::yaw_vectors(yaw);
    let aside = ahead * offset[0] + right * offset[1] + right.cross(ahead) * offset[2];
    aside * (reach / (2.0 * offset[0].max(1.0))).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::collide::BoxWorld;
    use gm_core::geom::Capsule;

    #[test]
    fn the_sight_reaches_the_first_thing_in_its_line() {
        let mut world = BoxWorld::floor();
        world.push(Vec3::new(500.0, -50.0, 0.0), Vec3::new(520.0, 50.0, 200.0));
        let eye = Vec3::new(0.0, 0.0, 46.0);
        let man = |x: f32, y: f32| Capsule::upright(Vec3::new(x, y, 0.0), 14.0, 56.0);
        let reach =
            |bodies: &[Capsule]| sight_reach(&world, eye, Vec3::X, 2000.0, bodies.iter().copied());
        assert!((reach(&[]) - 500.0).abs() < 0.1);
        // The nearest of two in the line; one beside it is no thing of the sight's.
        assert!((reach(&[man(300.0, 0.0), man(200.0, 0.0)]) - 186.0).abs() < 0.1);
        assert!((reach(&[man(48.0, 14.5)]) - 500.0).abs() < 0.1);
        // Nothing within its flight: as far as it flies.
        let short = sight_reach(&world, eye, Vec3::X, 300.0, std::iter::empty());
        assert!((short - 300.0).abs() < 0.1);
    }

    #[test]
    fn the_shot_leaves_the_weapon_in_the_view_whichever_way_one_looks() {
        let bow = [16.0, 4.0, -2.0];
        // Level along x, the right hand is at -y.
        let level = from_the_weapon(bow, (0.0, 0.0), 1000.0);
        assert!(
            (level - Vec3::new(16.0, -4.0, -2.0)).length() < 1e-3,
            "{level}"
        );
        // Straight down (a pitch of 90) it is under the eye, still to the right, and what was
        // below the look is behind it.
        let down = from_the_weapon(bow, (0.0, 90.0), 1000.0);
        assert!(
            (down - Vec3::new(-2.0, -4.0, -16.0)).length() < 1e-3,
            "{down}"
        );
        // Before a wall at arm's length it is on this side of it.
        let near = from_the_weapon(bow, (0.0, 0.0), 12.0);
        assert!(near.x < 7.0 && near.y < 0.0, "{near}");
    }

    #[test]
    fn a_shot_that_drops_falls_short_of_a_man_too_far_off() {
        let rate = TickRate::COMBAT;
        let pack = gm_core::sim::test_content::pack(rate);
        let bolt = |key: &str| {
            let steps = &pack.abilities[pack.find(key).unwrap() as usize]
                .ability
                .steps;
            let bolt = steps.iter().find_map(|s| match &s.verb {
                gm_core::vocab::Verb::Projectile(p) => Some(p.clone()),
                _ => None,
            });
            bolt.unwrap()
        };
        let world = BoxWorld::floor();
        let eye = Vec3::new(0.0, 0.0, 46.0);
        let short = |key: &str, metres: f32, look: Vec3| {
            let bolt = bolt(key);
            let secs = bolt.lifetime as f32 * rate.dt();
            let man = Capsule::upright(Vec3::new(metres * 32.0, 0.0, 0.0), 14.0, 56.0);
            falls_short(&world, (eye, look), eye, (&bolt, secs), [man].into_iter())
        };
        // Level at his face: the arrow is 6 units low at ten metres, 26 at twenty, 58 at thirty.
        assert!(!short("bow", 10.0, Vec3::X) && !short("bow", 20.0, Vec3::X));
        assert!(short("bow", 30.0, Vec3::X));
        // At his feet it falls short sooner (the playtest's B-47: a crossbow at 24 metres).
        let feet = |metres: f32| (Vec3::new(metres * 32.0 - 10.0, 0.0, 10.0) - eye).normalize();
        assert!(!short("crossbow", 10.0, feet(10.0)));
        assert!(short("crossbow", 24.0, feet(24.0)));
        assert!(!short("crossbow", 24.0, Vec3::X) && !short("musket", 100.0, Vec3::X));
        // A knife is thrown three hundred units. Nobody under the sight: nothing to say.
        assert!(short("throwing_knife", 12.0, Vec3::X));
        assert!(!short("bow", 30.0, Vec3::Y));
    }

    #[test]
    fn a_closer_look_comes_and_goes_and_a_firearm_has_none() {
        let mut zoom = 1.0;
        for _ in 0..8 {
            zoom = looked_closer(zoom, Some(true), 1.0 / 60.0);
        }
        assert_eq!(zoom, CLOSER);
        let back = looked_closer(zoom, Some(false), 1.0 / 60.0);
        assert!(back < CLOSER && back > 1.0, "it goes back in steps: {back}");
        for _ in 0..8 {
            zoom = looked_closer(zoom, Some(false), 1.0 / 60.0);
        }
        assert_eq!(zoom, 1.0);
        assert_eq!(
            looked_closer(2.0, None, 1.0 / 60.0),
            1.0,
            "a scope let down"
        );
    }
}
