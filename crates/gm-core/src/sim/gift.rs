//! A bolt that is for its caster's side alone (VOCABULARY.md 5.2, `Projectile::a_gift`): it
//! hits nobody on its way. It goes to one of the side, whoever stands between, and what it
//! carries is that one's; with nobody of the side to go to it is the caster's own. Whom it
//! goes to and how it flies, the same on both sides of the wire.

use glam::Vec3;

use crate::trace::{CollisionWorld, Hull};

/// One of the caster's side, for `whom`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mate {
    pub id: u32,
    pub centre: Vec3,
}

/// How far beside the look one of the side may stand and still be who is meant, in degrees.
const BESIDE_DEG: f32 = 9.0;
/// A target picked at the reach's edge took a stride since: the zone gives it that much more.
const STRIDE: f32 = 48.0;
/// The way over: it is aimed over whom it goes to by this share of the way that is left, and
/// by no more than so many units.
const OVER: f32 = 0.6;
const OVER_MOST: f32 = 110.0;
/// It has come when it is this near the middle of the body.
const COME: f32 = 14.0;

/// Whom a gift let go from the eye at `eye` goes to: the `target` picked, when that is one of
/// `mates` within `range` and in sight; with nobody picked (0) and a `look` that aims, the
/// one of them nearest to it; else nobody (the caster keeps it).
pub fn whom(
    world: &dyn CollisionWorld,
    eye: Vec3,
    look: Option<Vec3>,
    range: f32,
    target: u32,
    mates: impl IntoIterator<Item = Mate>,
) -> Option<u32> {
    let seen = |m: &Mate| {
        (m.centre - eye).truncate().length() <= range + STRIDE
            && world.trace(Hull::Point, eye, m.centre).fraction >= 1.0
    };
    let mut mates = mates.into_iter();
    if target != 0 {
        return mates.find(|m| m.id == target).filter(seen).map(|m| m.id);
    }
    let look = look?.normalize_or_zero();
    let off = |m: &Mate| look.dot((m.centre - eye).normalize_or_zero());
    mates
        .filter(|m| off(m) >= BESIDE_DEG.to_radians().cos() && seen(m))
        .max_by(|a, b| off(a).total_cmp(&off(b)))
        .map(|m| m.id)
}

/// A gift at `pos` on its way to a body whose middle is `to`: its velocity for the next `dt`
/// at `speed`, over an arc that is highest past the half of the way; `None` once it has come.
pub fn flight(pos: Vec3, to: Vec3, speed: f32, dt: f32) -> Option<Vec3> {
    let way = to - pos;
    let left = way.length();
    if left <= COME.max(speed * dt) {
        return None;
    }
    let over = (way.truncate().length() * OVER).min(OVER_MOST);
    Some((way + Vec3::Z * over).normalize_or_zero() * speed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::BoxWorld;

    const EYE: Vec3 = Vec3::new(0.0, 0.0, 50.0);

    fn mate(id: u32, x: f32, y: f32) -> Mate {
        let centre = Vec3::new(x, y, 30.0);
        Mate { id, centre }
    }

    #[test]
    fn it_goes_to_the_one_picked_in_reach_and_sight_and_to_nobody_else() {
        let mut world = BoxWorld::floor();
        world.push(Vec3::new(90.0, -20.0, 0.0), Vec3::new(100.0, 20.0, 200.0));
        let mates = [
            mate(1, 0.0, 200.0),
            mate(2, 300.0, 0.0),
            mate(3, 0.0, 900.0),
        ];
        let picked = |target| whom(&world, EYE, None, 600.0, target, mates);
        assert_eq!(picked(1), Some(1));
        assert_eq!(picked(2), None, "a wall between");
        assert_eq!(picked(3), None, "out of reach");
        assert_eq!(picked(9), None, "a foe: not among the mates");
        assert_eq!(picked(0), None, "nobody picked and no look that aims");
    }

    #[test]
    fn a_look_finds_the_one_nearest_to_it() {
        let world = BoxWorld::floor();
        let mates = [
            mate(1, 300.0, 30.0),
            mate(2, 300.0, -10.0),
            mate(3, 0.0, 200.0),
        ];
        let aimed = |look| whom(&world, EYE, Some(look), 600.0, 0, mates);
        assert_eq!(aimed(Vec3::X), Some(2));
        assert_eq!(aimed(Vec3::Y), Some(3));
        assert_eq!(aimed(-Vec3::X), None);
    }

    #[test]
    fn it_comes_over_an_arc_and_always_comes() {
        for dt in [1.0 / 64.0, 1.0 / 30.0, 1.0 / 144.0] {
            for far in [30.0, 120.0, 300.0, 600.0] {
                let (mut pos, mut to) = (EYE, Vec3::new(far, 0.0, 30.0));
                let (mut high, mut t) = (0.0_f32, 0.0);
                while let Some(vel) = flight(pos, to, 800.0, dt) {
                    pos += vel * dt;
                    // (Whom it goes to runs from it.)
                    to += Vec3::new(200.0, 0.0, 0.0) * dt;
                    high = high.max(pos.z);
                    t += dt;
                    assert!(t < 2.0, "{far} units, {dt}: still at {pos}");
                }
                assert!(high < EYE.z + 100.0, "{far}: {high}");
                assert!(far < 300.0 || high > EYE.z + 25.0, "{far}: {high}");
            }
        }
    }
}
