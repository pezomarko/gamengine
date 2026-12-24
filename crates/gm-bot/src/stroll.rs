//! A stroller's walk: legs from place to place near where it first stood, by the nav grid,
//! and never into the sight of a creature that fights. (Blind legs, turned at a wall by a
//! sidestep, did for a town that was one open square. In the new one, 2026-12-23, strollers
//! leaned on the Yard's wall for minutes and woke the sparring masters over a newcomer.)

use glam::{Vec2, Vec3};
use gm_ai::{NavGrid, Navigator};
use gm_bsp::Bsp;
use gm_core::build::ContentPack;
use gm_core::rng::Rng;

use crate::raid::flood;

/// How far a stroller goes from where it first stood.
const LEASH: f32 = 420.0;
/// The least a leg is long, and the most of its way that is detour.
const LEG: f32 = 120.0;
const DETOUR: f32 = 1.6;
/// How much farther than its sight a stroller keeps from a creature: the nav grid's
/// corners are cut on the way.
const MARGIN: f32 = 64.0;
/// Near enough to a leg's end.
const ARRIVE: f32 = 24.0;
/// A leg that takes longer than this is dropped: somebody stands in the way. (Three times
/// what it was while strollers jogged, as the pace is a third.)
const LEG_SECS: u32 = 36;
/// How hard a stroller pushes forward: a fifth of its speed, some 60 units a second, which
/// the stride draws as a walk (MODELS.md 9.1: the walk's clip is pure at 31, the jog's at
/// 172). It was 0.6 until 2026-12-24, and a town of joggers.
pub const PACE: f32 = 0.2;

pub struct Stroll {
    nav: NavGrid,
    navigator: Navigator,
    /// Whom to keep away from, and how far.
    wary: Vec<(Vec3, f32)>,
    home: Option<Vec3>,
    /// Where it is going, and the tick it gives up at.
    leg: Option<(Vec3, u32)>,
    rest_until: u32,
    rng: Rng,
}

impl Stroll {
    pub fn new(world: &Bsp, pack: &ContentPack, seed: u64) -> Stroll {
        let wary = world
            .creature_posts()
            .into_iter()
            .filter_map(|p| {
                let def = pack.creatures.iter().find(|c| c.key == p.creature)?;
                let fights = !def.npc && !def.still && def.sight > 0.0;
                fights.then_some((p.origin, def.sight + MARGIN))
            })
            .collect();
        Stroll::among(flood(world), wary, seed)
    }

    fn among(nav: NavGrid, wary: Vec<(Vec3, f32)>, seed: u64) -> Stroll {
        Stroll {
            nav,
            navigator: Navigator::default(),
            wary,
            home: None,
            leg: None,
            rest_until: 0,
            rng: Rng::new(seed ^ 0x57_0a11),
        }
    }

    /// Where to walk at `tick`, or `None` to stand.
    pub fn toward(&mut self, world: &Bsp, me: Vec3, tick: u32, hz: u32) -> Option<Vec3> {
        let home = *self.home.get_or_insert(me);
        if let Some((goal, until)) = self.leg {
            let steer = self
                .navigator
                .steer(&self.nav, world, me, goal, ARRIVE, tick, hz);
            if !steer.arrived && !steer.blocked && tick < until {
                return Some(steer.toward);
            }
            self.leg = None;
            // One leg in three ends in a pause.
            if self.rng.below(3) == 0 {
                self.rest_until = tick + hz * 2 + self.rng.below(hz * 5);
            }
        }
        if tick < self.rest_until {
            return None;
        }
        match (0..8).find_map(|_| self.pick(me, home)) {
            Some(goal) => {
                self.navigator.clear();
                self.leg = Some((goal, tick + LEG_SECS * hz));
            }
            None => self.rest_until = tick + hz * 2,
        }
        None
    }

    /// A place near home with a short way there that no creature sees.
    fn pick(&mut self, me: Vec3, home: Vec3) -> Option<Vec3> {
        let turn = self.rng.range_f32(0.0, std::f32::consts::TAU);
        let out = Vec2::from_angle(turn) * self.rng.range_f32(0.0, LEASH);
        let goal = self.nav.pos(self.nav.nearest(home + out.extend(0.0))?);
        let straight = (goal - me).truncate().length();
        if straight < LEG || (goal - home).truncate().length() > LEASH {
            return None;
        }
        let way = self.nav.path_between(me, goal)?;
        let long: f32 = way.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        (long <= straight * DETOUR && self.unseen(me, &way)).then_some(goal)
    }

    /// Whether `way` keeps out of every creature's sight, or, from inside it, leads away.
    fn unseen(&self, me: Vec3, way: &[Vec3]) -> bool {
        self.wary.iter().all(|(post, far)| {
            let far = far.min((me - *post).length());
            way.iter().all(|p| (*p - *post).length() >= far - 1.0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const HZ: u32 = 20;

    /// Three minutes' walk at a stroller's pace from `home` in the town; every place it was.
    fn walk(home: Vec3, seed: u64) -> Vec<Vec3> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/town.bsp"
        );
        let world = Bsp::load(Path::new(path)).expect("town.bsp is built");
        let masters: Vec<(Vec3, f32)> = world
            .creature_posts()
            .into_iter()
            .filter(|p| p.creature == "yard_master")
            .map(|p| (p.origin, 220.0 + MARGIN))
            .collect();
        assert_eq!(masters.len(), 4);
        let mut s = Stroll::among(flood(&world), masters, seed);
        let mut at = home;
        let mut been = vec![at];
        for tick in 0..180 * HZ {
            if let Some(to) = s.toward(&world, at, tick, HZ) {
                let step = (to - at).truncate();
                at += step.clamp_length_max(60.0 / HZ as f32).extend(0.0);
                been.push(at);
            }
        }
        been
    }

    #[test]
    fn a_stroller_walks_the_square_and_no_master_ever_sees_one() {
        // From the places play.sh stands them at, and from the Yard's gateway, where a
        // character that was not placed arrives.
        for (n, (x, y)) in [
            (-220.0, 120.0),
            (200.0, 220.0),
            (-160.0, -300.0),
            (300.0, -160.0),
            (0.0, -1632.0),
            (-128.0, -1600.0),
        ]
        .into_iter()
        .enumerate()
        {
            let home = Vec3::new(x, y, 24.0);
            let been = walk(home, n as u64);
            let gone = been.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>();
            assert!(gone > 600.0, "from {home}: {gone:.0} u in three minutes");
            for p in been {
                assert!(
                    (p - home).truncate().length() < LEASH + 200.0,
                    "{p} from {home}"
                );
                for (mx, my) in [
                    (0.0, -896.0),
                    (-336.0, -896.0),
                    (320.0, -896.0),
                    (-512.0, -1344.0),
                ] {
                    let far = (p.truncate() - Vec2::new(mx, my)).length();
                    assert!(far > 220.0, "{p} is seen from {mx} {my}: {far:.0}");
                }
            }
        }
    }
}
