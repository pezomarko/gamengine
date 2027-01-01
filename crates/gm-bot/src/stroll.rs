//! A stroller's walk: legs from place to place near where it first stood, by the nav grid,
//! and never into the sight of a creature that fights. (Blind legs, turned at a wall by a
//! sidestep, did for a town that was one open square. In the new one, 2026-12-23, strollers
//! leaned on the Yard's wall for minutes and woke the sparring masters over a newcomer.)
//!
//! It walks as a person does (2026-12-24, the owner: "erratic micro turning of character"):
//! a leg is drawn as few straight lines with their corners rounded, the eye is on a point of
//! them a step or two ahead, and the body turns no faster than somebody with time on his
//! hands.
//! Until then it aimed at the next node of the grid every tick, and turned to it at once.

use std::sync::Arc;

use glam::{Vec2, Vec3};
use gm_ai::nav::Nav;
use gm_bsp::{Bsp, CreaturePost};
use gm_core::build::ContentPack;
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Hull};

use crate::raid::flood;
use crate::world::{Grid, GroundAt, Land, land_grid};

/// How far a stroller goes from where it first stood.
const LEASH: f32 = 420.0;
/// The least a leg is long, and the most of its way that is detour.
const LEG: f32 = 120.0;
const DETOUR: f32 = 1.6;
/// How much farther than its sight a stroller keeps from a creature: the corners are cut
/// on the way.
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
/// The most a stroller's way rises: a kerb or the altar's step, not a bench or a table.
const RISE: f32 = 12.0;
/// In half a second a stroller goes 30 units; one that went less than this has somebody
/// before it (the nav grid knows of walls, not of people), and turns to go elsewhere.
const HELD: f32 = 4.0;
/// The room a stroller leaves between itself and a wall, where there is any.
const ROOM: f32 = 10.0;
/// So far a leg begun on the way leads straight on, if it can.
const STRAIGHT_ON: f32 = 40.0;
/// Having turned one way it does not turn the other within this long: that is a twitch, and
/// it walks on straight meanwhile.
const TURNS_BACK_SECS: f32 = 0.35;
/// Whoever stands turns on the spot, and sets off once it is off its way by less than this.
const SETS_OFF: f32 = 12.0;
/// How far ahead on its way a stroller looks: about half a second's walk.
const AHEAD: f32 = 32.0;
/// How far before a corner its way begins to bend, where there is room for that, and into
/// how many pieces the bend is laid.
const BEND: f32 = 48.0;
const BENDS: usize = 6;
/// The most a stroller turns, in degrees a second, and how long it takes over a turn: the
/// curve it walks at that is 23 units wide.
const TURN: f32 = 150.0;
const TURN_SECS: f32 = 0.25;
/// Its way wanders by less than this without turning it.
const ALONG: f32 = 3.0;
/// While it has so far to turn it goes at this much of its pace: the bend is tighter by as
/// much and keeps off the walls. (Not less: of a push of under forty units a second the
/// floor's friction leaves half.)
const WIDE_TURN: f32 = 45.0;
const WIDE_PACE: f32 = 0.7;
/// A new leg is one that begins no further round than this from the way it goes, when
/// there is one: people do not turn on their heel at every corner.
const ROUND: f32 = 100.0;

pub struct Stroll {
    /// The grid it walks: a map's, or a land's tiles (shared with the tick that walks it).
    grid: Arc<Grid>,
    /// Whom to keep away from, and how far.
    wary: Vec<(Vec3, f32)>,
    home: Option<Vec3>,
    /// The leg: its corners from where it set out to its end, the one walked to, and the
    /// tick it gives up at. No corners: it stands.
    way: Vec<Vec3>,
    next: usize,
    until: u32,
    rest_until: u32,
    /// The way it last turned (left is more than nothing), and when.
    bent: (f32, u32),
    /// It stood when this leg began, and turns to it before it sets off.
    on_the_spot: bool,
    /// When it next looks at how far it came, and where it was the last time.
    watch: (u32, Vec3),
    rng: Rng,
}

/// The yaw of a direction on the floor, in degrees.
pub fn heading(to: Vec3) -> f32 {
    to.y.atan2(to.x).to_degrees().rem_euclid(360.0)
}

/// `yaw` turned for one tick toward `want`: the nearer it is the slower (`secs` is the time
/// a turn takes), and never faster than `most` degrees a second. Also how far it was off, in
/// degrees. It never goes past `want`, so it never has to come back; and what is off by less
/// than `ALONG` is the way it goes.
pub fn turned(yaw: f32, want: f32, most: f32, secs: f32, hz: u32) -> (f32, f32) {
    let off = (want - yaw + 180.0).rem_euclid(360.0) - 180.0;
    let dt = 1.0 / hz.max(1) as f32;
    let turn = off.signum() * (off.abs() - ALONG).max(0.0);
    let step = (turn * (dt / secs).min(1.0)).clamp(-most * dt, most * dt);
    ((yaw + step).rem_euclid(360.0), off.abs())
}

/// What a leg is planned on: the grid, and on a land its ground's height (a place picked
/// near home is looked for on the ground there, not at home's height).
struct On<'a> {
    nav: &'a dyn Nav,
    ground: Option<GroundAt<'a>>,
}

/// The creatures that fight, of `posts`, with how far a stroller keeps from each.
fn wary_of(posts: Vec<CreaturePost>, pack: &ContentPack) -> Vec<(Vec3, f32)> {
    posts
        .into_iter()
        .filter_map(|p| {
            let def = pack.creatures.iter().find(|c| c.key == p.creature)?;
            let fights = !def.npc && !def.still && def.sight > 0.0;
            fights.then_some((p.origin, def.sight + MARGIN))
        })
        .collect()
}

impl Stroll {
    pub fn new(world: &Bsp, pack: &ContentPack, seed: u64) -> Stroll {
        let wary = wary_of(world.creature_posts(), pack);
        Stroll::among(flood(world, &pack.fixtures), wary, seed)
    }

    /// On a land (docs/WORLD.md 16): by its tiles as the zone's minds walk them, wary of
    /// the land's creature posts.
    pub fn on_land(land: &Arc<Land>, pack: &ContentPack, seed: u64) -> Stroll {
        let wary = wary_of(gm_bsp::creature_posts_in(land.world.places()), pack);
        Stroll::on(Grid::Land(Box::new(land_grid(land))), wary, seed)
    }

    /// On any floor there is a grid of, wary of the places given.
    pub fn among(nav: gm_ai::NavGrid, wary: Vec<(Vec3, f32)>, seed: u64) -> Stroll {
        Stroll::on(Grid::Map(nav), wary, seed)
    }

    /// By a map's grid or a land's tiles, wary of the places given.
    pub fn on(grid: Grid, wary: Vec<(Vec3, f32)>, seed: u64) -> Stroll {
        Stroll {
            grid: Arc::new(grid),
            wary,
            home: None,
            way: Vec::new(),
            next: 0,
            until: 0,
            rest_until: 0,
            bent: (0.0, 0),
            on_the_spot: false,
            watch: (0, Vec3::INFINITY),
            rng: Rng::new(seed ^ 0x57_0a11),
        }
    }

    /// One tick of a body at `me` that faces `yaw`: the way it faces now, and how hard it
    /// pushes forward.
    pub fn step(
        &mut self,
        world: &dyn CollisionWorld,
        me: Vec3,
        yaw: f32,
        tick: u32,
        hz: u32,
    ) -> (f32, f32) {
        let grid = Arc::clone(&self.grid);
        let to = grid.walk(world, |nav, ground| {
            self.toward(&On { nav, ground }, world, me, yaw, tick, hz)
        });
        match to {
            Some(to) => {
                let (mut faces, off) = turned(yaw, heading(to - me), TURN, TURN_SECS, hz);
                let bend = (faces - yaw + 180.0).rem_euclid(360.0) - 180.0;
                if bend.abs() > 0.01 {
                    let since = tick.wrapping_sub(self.bent.1) as f32 / hz.max(1) as f32;
                    if bend * self.bent.0 < 0.0 && since < TURNS_BACK_SECS {
                        faces = yaw;
                    } else {
                        self.bent = (bend, tick);
                    }
                }
                self.on_the_spot &= off > SETS_OFF;
                let push = match off {
                    _ if self.on_the_spot => 0.0,
                    WIDE_TURN.. => PACE * WIDE_PACE,
                    _ => PACE,
                };
                (faces, push)
            }
            None => (yaw, 0.0),
        }
    }

    /// The point of the way to walk at, or `None` to stand.
    fn toward(
        &mut self,
        on: &On,
        world: &dyn CollisionWorld,
        me: Vec3,
        yaw: f32,
        tick: u32,
        hz: u32,
    ) -> Option<Vec3> {
        let home = *self.home.get_or_insert(me);
        let (faces, _) = gm_core::movement::yaw_vectors(yaw);
        let mut from = me;
        self.on_the_spot |= self.way.is_empty();
        if !self.way.is_empty() {
            let mut held = false;
            if tick >= self.watch.0 {
                held = (me - self.watch.1).truncate().length() < HELD;
                self.watch = (tick + hz / 2, me);
            }
            match self.ahead(me).filter(|_| tick < self.until) {
                Some(to) if !held => return Some(to),
                // Somebody stands there: away from it, whichever way that is.
                Some(to) => {
                    self.on_the_spot = true;
                    let away = |go: Vec3| go.dot(to - me) < 0.0;
                    return self.set_out(on, world, me, me, home, tick, hz, away);
                }
                None => self.way.clear(),
            }
            // One leg in three ends in a pause.
            if self.rng.below(3) == 0 {
                self.rest_until = tick + hz * 2 + self.rng.below(hz * 5);
            } else {
                // The next begins on the way, straight on: no tick is lost between the two
                // (a body that stands for one is seen to).
                let ahead = me + faces * STRAIGHT_ON;
                if on.nav.walkable_line(world, me, ahead) && low(world, me, ahead) {
                    from = ahead;
                }
            }
        }
        if tick < self.rest_until {
            return None;
        }
        let round = ROUND.to_radians().cos();
        let ahead = |go: Vec3| go.dot(faces) >= round;
        self.set_out(on, world, me, from, home, tick, hz, ahead)
    }

    /// Set out on another leg, `from` where it stands or from a step ahead of it; one that
    /// begins the way `likes` says, if there is one; or stand a while.
    #[allow(clippy::too_many_arguments)]
    fn set_out(
        &mut self,
        on: &On,
        world: &dyn CollisionWorld,
        me: Vec3,
        from: Vec3,
        home: Vec3,
        tick: u32,
        hz: u32,
        likes: impl Fn(Vec3) -> bool,
    ) -> Option<Vec3> {
        let mut found = Vec::new();
        for _ in 0..12 {
            let Some(way) = self.pick(on, world, from, home) else {
                continue;
            };
            let liked = likes((way[1] - from).with_z(0.0).normalize_or_zero());
            if liked || found.is_empty() {
                found = way;
            }
            if liked {
                break;
            }
        }
        if from != me && !found.is_empty() {
            found.insert(0, me);
        }
        self.way = self.rounded(on, world, from, &found);
        self.next = 1;
        self.until = tick + LEG_SECS * hz;
        // (Time to turn round in, before it is asked how far it came.)
        self.watch = (tick + hz * 2, me);
        if self.way.is_empty() {
            self.rest_until = tick + hz * 2;
            return None;
        }
        self.ahead(me)
    }

    /// The point `AHEAD` of a body at `me` on its way; `None` once it is there.
    fn ahead(&mut self, me: Vec3) -> Option<Vec3> {
        let end = *self.way.last()?;
        if (end - me).truncate().length() < ARRIVE {
            return None;
        }
        let from = |way: &[Vec3], i: usize| {
            let p = near(way[i - 1], way[i], me);
            (p, (p - me).truncate().length())
        };
        // It is on the line that is nearest to it of the next few, and never on one it has
        // left.
        let last = (self.next + BENDS).min(self.way.len() - 1);
        let nearest = (self.next..=last).rev().min_by(|a, b| {
            let far = |i: usize| from(&self.way, i).1;
            far(*a).total_cmp(&far(*b))
        });
        self.next = nearest.unwrap_or(self.next);
        let (mut at, _) = from(&self.way, self.next);
        let (mut left, mut i) = (AHEAD, self.next);
        while i + 1 < self.way.len() && (self.way[i] - at).length() < left {
            left -= (self.way[i] - at).length();
            at = self.way[i];
            i += 1;
        }
        Some(at + (self.way[i] - at).clamp_length_max(left))
    }

    /// The corners of a short way to some place near home that no creature sees.
    fn pick(
        &mut self,
        on: &On,
        world: &dyn CollisionWorld,
        me: Vec3,
        home: Vec3,
    ) -> Option<Vec<Vec3>> {
        let turn = self.rng.range_f32(0.0, std::f32::consts::TAU);
        let out = Vec2::from_angle(turn) * self.rng.range_f32(0.0, LEASH);
        let mut there = home + out.extend(0.0);
        // (On a land, on its ground there: a slope of the Green is more than a body's height
        // over 420 units.)
        if let Some(ground) = on.ground {
            there.z = ground(there.x, there.y)? - Hull::Player.mins().z;
        }
        let goal = on.nav.floor_near(there)?;
        let straight = (goal - me).truncate().length();
        if straight < LEG || (goal - home).truncate().length() > LEASH {
            return None;
        }
        let mut nodes = on.nav.path_between(me, goal)?;
        nodes.insert(0, me);
        // From each corner straight to the farthest node that can be walked to so, with room
        // to the walls if it can be had.
        let mut way = vec![me];
        let mut i = 0;
        while i + 1 < nodes.len() {
            let open = |j: &usize| {
                let (a, b) = (nodes[i], nodes[*j]);
                low(world, a, b)
                    && self.unseen(me, a, b)
                    && (*j == i + 1 || on.nav.walkable_line(world, a, b))
            };
            let far = || (i + 1..nodes.len()).rev();
            i = far()
                .find(|j| roomy(world, nodes[i], nodes[*j]) && open(j))
                .or_else(|| far().find(open))?;
            way.push(nodes[i]);
        }
        let long: f32 = way.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        (long <= straight * DETOUR).then_some(way)
    }

    /// `way` with every corner a bend, as wide as there is room for: a wall inside it, or
    /// somebody's sight, makes it a narrower one, and where even that does not fit the
    /// corner stays.
    fn rounded(&self, on: &On, world: &dyn CollisionWorld, me: Vec3, way: &[Vec3]) -> Vec<Vec3> {
        let mut round: Vec<Vec3> = way.first().copied().into_iter().collect();
        for w in way.windows(3) {
            let (a, corner, b) = (w[0], w[1], w[2]);
            let room = (corner - a).length().min((b - corner).length()) * 0.5;
            let bend = |cut: f32| {
                let from = corner + (a - corner).clamp_length_max(cut);
                let to = corner + (b - corner).clamp_length_max(cut);
                (0..=BENDS)
                    .map(|i| i as f32 / BENDS as f32)
                    .map(|t| from.lerp(corner, t).lerp(corner.lerp(to, t), t))
                    .collect::<Vec<Vec3>>()
            };
            let fits = |bend: &Vec<Vec3>| {
                bend.windows(2).all(|w| {
                    on.nav.walkable_line(world, w[0], w[1])
                        && low(world, w[0], w[1])
                        && roomy(world, w[0], w[1])
                        && self.unseen(me, w[0], w[1])
                })
            };
            let cuts = [BEND, BEND * 0.5, BEND * 0.25];
            match cuts.map(|c| bend(c.min(room))).into_iter().find(fits) {
                Some(bend) => round.extend(bend),
                None => round.push(corner),
            }
        }
        round.extend(way.iter().skip(1).last());
        round
    }

    /// Whether the line from `a` to `b` keeps out of every creature's sight, or, for a body
    /// at `me` inside it, leads away.
    fn unseen(&self, me: Vec3, a: Vec3, b: Vec3) -> bool {
        self.wary.iter().all(|(post, far)| {
            let far = far.min((me - *post).length());
            (near(a, b, *post) - *post).length() >= far - 1.0
        })
    }
}

/// The point of the line from `a` to `b` nearest to `p`, as the floor has them.
fn near(a: Vec3, b: Vec3, p: Vec3) -> Vec3 {
    let along = (b - a).truncate();
    let t = (p - a).truncate().dot(along) / along.length_squared().max(1e-6);
    a.lerp(b, t.clamp(0.0, 1.0))
}

/// Whether a body that goes from `a` to `b` a little to either side of the line meets no
/// wall: nobody strolls along with a shoulder to a house, and one that touches it is turned.
fn roomy(world: &dyn CollisionWorld, a: Vec3, b: Vec3) -> bool {
    let along = (b - a).truncate().normalize_or_zero();
    let aside = along.perp().extend(0.0) * ROOM;
    [aside, -aside].into_iter().all(|aside| {
        let up = aside + Vec3::Z * RISE;
        world.trace(Hull::Player, a + up, b + up).fraction >= 1.0
    })
}

/// Whether a body goes from `a` to `b` over nothing higher than a kerb: swept level at that
/// height over `a`, it meets whatever it would have to climb, `b`'s own height too.
fn low(world: &dyn CollisionWorld, a: Vec3, b: Vec3) -> bool {
    let level = a.z + RISE;
    world
        .trace(Hull::Player, a.with_z(level), b.with_z(level))
        .fraction
        >= 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::trace::Contents;
    use std::path::Path;

    const HZ: u32 = 20;

    /// Three minutes' walk at a stroller's pace from `home` on `world`, by `grid`, wary of
    /// `masters`; every place it was. On a land its feet keep to the ground, and it stops
    /// where a wall or a post is in its way (a body would slide; this one stands).
    fn walk_on(
        world: &dyn CollisionWorld,
        grid: Grid,
        masters: Vec<(Vec3, f32)>,
        home: Vec3,
        seed: u64,
        ground: Option<&dyn Fn(f32, f32) -> Option<f32>>,
    ) -> Vec<Vec3> {
        let mut s = Stroll::on(grid, masters, seed);
        let (mut at, mut yaw) = (home, 0.0);
        let mut been = vec![at];
        for tick in 0..180 * HZ {
            let (faces, push) = s.step(world, at, yaw, tick, HZ);
            yaw = faces;
            let step = gm_core::movement::yaw_vectors(yaw).0 * (push * 300.0 / HZ as f32);
            match ground {
                None => at += step,
                Some(ground) => {
                    // Over a kerb's rise, then down onto whatever is under it.
                    let up = Vec3::Z * RISE;
                    let to = world.trace(Hull::Player, at + up, at + step + up).end;
                    let floor = ground(to.x, to.y).unwrap_or(to.z) - Hull::Player.mins().z;
                    let down = world.trace(Hull::Player, to, to.with_z(floor - 64.0));
                    at = down.end;
                }
            }
            been.push(at);
        }
        been
    }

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
        let grid = Grid::Map(flood(&world, &[]));
        walk_on(&world, grid, masters, home, seed, None)
    }

    /// That a walk from `home` went 600 units and more in its three minutes, kept to its
    /// leash, stood in nothing solid and came into no master's sight (220 units).
    fn walked_well(world: &dyn CollisionWorld, home: Vec3, been: &[Vec3], masters: &[Vec2]) {
        let gone = been.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>();
        assert!(gone > 600.0, "from {home}: {gone:.0} u in three minutes");
        for p in been {
            assert!(
                (*p - home).truncate().length() < LEASH + 200.0,
                "{p} from {home}"
            );
            for m in masters {
                let far = (p.truncate() - *m).length();
                assert!(far > 220.0, "{p} is seen from {m}: {far:.0}");
            }
            let inside = world.point_contents(Hull::Player, *p + Vec3::Z * 2.0);
            assert_ne!(inside, Contents::Solid, "{p} from {home} is in a wall");
        }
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

    /// The same walks on a land (docs/WORLD.md 16): by its tiles, wary of its masters'
    /// posts, from a rest place's spawns and from where a newcomer arrives, its feet on
    /// ground that rises and falls.
    fn strolls_on_land(land: &Arc<Land>, homes: &[Vec3]) {
        let world = &land.world;
        let posts = gm_bsp::creature_posts_in(world.places());
        let masters: Vec<Vec3> = posts
            .iter()
            .filter(|p| p.creature == "yard_master")
            .map(|p| p.origin)
            .collect();
        assert_eq!(masters.len(), 4, "the Yard's four masters");
        let wary: Vec<(Vec3, f32)> = masters.iter().map(|m| (*m, 220.0 + MARGIN)).collect();
        let seen: Vec<Vec2> = masters.iter().map(|m| m.truncate()).collect();
        let ground = |x: f32, y: f32| world.ground_at(x, y).map(|g| g.height);
        for (n, home) in homes.iter().enumerate() {
            let grid = Grid::Land(Box::new(land_grid(land)));
            let been = walk_on(world, grid, wary.clone(), *home, n as u64, Some(&ground));
            walked_well(world, *home, &been, &seen);
        }
    }

    #[test]
    fn a_stroller_walks_a_land_s_green_and_no_master_ever_sees_one() {
        let dir = crate::court::scratch("stroll");
        let land = Arc::new(Land::new(crate::court::write(&dir).expect("the court")));
        let homes: Vec<Vec3> = land
            .world
            .places()
            .iter()
            .filter(|e| e.classname() == "gm_spawn")
            .filter_map(|e| e.origin())
            .collect();
        assert_eq!(
            homes.len(),
            6,
            "the rest place's four and the Gateway's two"
        );
        strolls_on_land(&land, &homes);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// On the first build (`GM_LAND`): from the four spots of the walkers and Bojan's on the
    /// Green (spawns of its rest place `r1`, the switch-over's people) and from the first two
    /// of the Gateway's first spawns, as the land's places put them (inside the monastery's
    /// wall since 2026-12-31: docs/WORLD.md 16).
    #[test]
    #[ignore = "needs the first build: GM_LAND=DIR (gm-tools land build first --out DIR)"]
    fn a_stroller_walks_the_valley_s_green_and_no_master_ever_sees_one() {
        let dir = std::env::var("GM_LAND").expect("GM_LAND names the first build's directory");
        let found = gm_land::LandDir::open(Path::new(&dir)).expect("the first build");
        let land = Arc::new(Land::new(found.world().expect("its world")));
        let mut homes = vec![
            Vec3::new(77540.0, 74509.0, 6520.0),
            Vec3::new(77966.0, 74554.0, 6520.0),
            Vec3::new(77688.0, 74289.0, 6520.0),
            Vec3::new(77721.0, 74655.0, 6520.0),
            Vec3::new(77920.0, 74310.0, 6520.0),
        ];
        let first = land
            .world
            .places()
            .iter()
            .filter(|e| e.classname() == "gm_spawn" && e.get("first") == Some("1"))
            .filter_map(|e| e.origin());
        homes.extend(first.take(2));
        assert_eq!(homes.len(), 7, "the land has two first spawns");
        let on_ground: Vec<Vec3> = homes
            .iter()
            .map(|h| {
                let g = land.world.ground_at(h.x, h.y).expect("ground").height;
                h.with_z(g - Hull::Player.mins().z)
            })
            .collect();
        strolls_on_land(&land, &on_ground);
    }
}
