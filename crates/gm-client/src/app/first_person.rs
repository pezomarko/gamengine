//! What the First Person style adds to the frame (MODES.md 3.3, 3.8): the own shot drawn out
//! of the weapon to the point under the sight, and the closer look of a weapon that has no
//! sights of its own.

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
        let reach = |bodies: &[Capsule]| {
            sight_reach(&world, eye, Vec3::X, 2000.0, bodies.iter().copied())
        };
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
        assert!((level - Vec3::new(16.0, -4.0, -2.0)).length() < 1e-3, "{level}");
        // Straight down (a pitch of 90) it is under the eye, still to the right, and what was
        // below the look is behind it.
        let down = from_the_weapon(bow, (0.0, 90.0), 1000.0);
        assert!((down - Vec3::new(-2.0, -4.0, -16.0)).length() < 1e-3, "{down}");
        // Before a wall at arm's length it is on this side of it.
        let near = from_the_weapon(bow, (0.0, 0.0), 12.0);
        assert!(near.x < 7.0 && near.y < 0.0, "{near}");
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
        assert_eq!(looked_closer(2.0, None, 1.0 / 60.0), 1.0, "a scope let down");
    }
}
