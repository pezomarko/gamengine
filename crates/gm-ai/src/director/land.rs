//! The director on land (docs/WORLD.md 7, "Minds on land"): the grid its minds walk is the
//! land's in tiles, not a map's flooded whole. The minds, their orders and their numbers are a
//! map's; what changes is where the grid comes from.
//!
//! - **One store.** The zone holds one [`Tiles`] store, and its minds walk it through a
//!   [`TiledNav`] that pays the land's cost of an edge ([`EDGE_COST`]).
//! - **What it holds.** The tiles round every creature post, as far as the creature's leash
//!   and a chase's margin past it (a creature never chases farther), for as long as the zone
//!   runs; and, renewed each second, the tiles round every body a mind is near (a creature
//!   sees it, or has it on its threat table), so that a creature that turns on somebody
//!   beyond its post's tiles finds that body's floor held. The rest is dropped each second.
//! - **Where a tile is built.** A post's tiles at the zone's start, and a body's when a mind
//!   comes near it (each second, at most [`BUILDS_A_RENEWAL`] new tiles a renewal). Never in
//!   a mind's own search: the minds think while the store does not build
//!   ([`Tiles::set_builds`]), and a tile nobody holds is one without a floor to them until a
//!   renewal holds it (counted: [`LandStats::unheld`]). A tile of the pair takes a fifth of a
//!   second to flood: one built inside a tick would stall the zone for everybody.

use std::time::Instant;

use glam::Vec3;
use gm_core::tick::Tick;
use gm_core::trace::CollisionWorld;
use gm_nav::tiles::{EDGE_COST, Hold, Land, TiledNav, Tiles, TilesError};

/// The ground's height under a point of the land (`gm_land::LandWorld::ground_at`): every
/// cell of a tile is sought there for a floor.
pub type Ground = dyn Fn(f32, f32) -> Option<f32> + Send + Sync;

/// How far round a body a mind is near its tiles are held: the two rings of cells a search
/// snaps its end to, and the ground a body covers in the second until the next renewal.
pub const BODY_HOLD: f32 = 512.0;
/// The most tiles one renewal builds (about a fifth of a second each on the pair, WORLD.md
/// 7): a crowd that arrives at once is held over a few seconds, not in one long tick.
pub const BUILDS_A_RENEWAL: usize = 1;

/// What the director's tiles have cost, since the zone started.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LandStats {
    /// Tiles built for the posts at the start, and how long that took.
    pub built_for_posts: usize,
    pub posts_ms: f64,
    /// Renewals, the tiles they built, and the longest one.
    pub renewals: u64,
    pub built_renewing: usize,
    pub renew_max_ms: f64,
    /// Tiles a mind's search asked for that nobody held, read as without a floor: what a
    /// renewal had not held yet (each search counts each such tile once).
    pub unheld: usize,
    /// Bodies held for at the last renewal, and bodies left for the next one.
    pub bodies_held: usize,
    pub bodies_waiting: usize,
}

/// The land's grid as the director holds it.
pub struct LandGrid {
    tiles: Tiles,
    /// The places that seed the tiles they stand in: the spawns and the creatures' posts.
    places: Vec<Vec3>,
    ground: Box<Ground>,
    /// One hold a creature post (by creature), for as long as the zone runs.
    posts: Vec<Hold>,
    /// The holds of the bodies its minds are near, renewed each second.
    near: Vec<Hold>,
    renewed: Option<Tick>,
    pub stats: LandStats,
}

impl LandGrid {
    /// A grid of tiles `side` units a side (the land's tiles'), over the ground `ground`,
    /// seeded at `places` (the land's spawns; the creature posts are added by the director).
    pub fn new(side: u32, places: Vec<Vec3>, ground: Box<Ground>) -> Result<LandGrid, TilesError> {
        Ok(LandGrid {
            tiles: Tiles::new(side)?,
            places,
            ground,
            posts: Vec::new(),
            near: Vec::new(),
            renewed: None,
            stats: LandStats::default(),
        })
    }

    /// What the tiles are built from, in `world` (the land's collider).
    pub fn land<'a>(&'a self, world: &'a dyn CollisionWorld) -> Land<'a> {
        Land {
            world,
            ground: &*self.ground,
            places: &self.places,
        }
    }

    /// The grid as a mind walks it: the store, at the land's cost of an edge.
    pub fn nav<'a>(&'a self, world: &'a dyn CollisionWorld) -> TiledNav<'a> {
        TiledNav {
            tiles: &self.tiles,
            land: self.land(world),
            edges: EDGE_COST,
        }
    }

    pub fn tiles(&self) -> &Tiles {
        &self.tiles
    }

    /// How many tiles are held, and their bytes.
    pub fn held(&self) -> (usize, usize) {
        self.tiles.in_use()
    }

    /// The tiles each post holds, by creature, in the order the posts were given.
    pub fn post_tiles(&self) -> Vec<Vec<[i32; 2]>> {
        self.posts.iter().map(Hold::tiles).collect()
    }

    pub(super) fn add_place(&mut self, at: Vec3) {
        self.places.push(at);
    }

    /// Hold the tiles round every post (`(post, radius)`), built now.
    pub(super) fn hold_posts(&mut self, world: &dyn CollisionWorld, posts: &[(Vec3, f32)]) {
        let started = Instant::now();
        let before = self.tiles.stats().built;
        let holds: Vec<Hold> = {
            let land = self.land(world);
            posts
                .iter()
                .map(|&(at, radius)| self.tiles.hold(&land, at, radius))
                .collect()
        };
        self.posts.extend(holds);
        self.stats.built_for_posts += self.tiles.stats().built - before;
        self.stats.posts_ms += started.elapsed().as_secs_f64() * 1000.0;
    }

    /// Whether a second has gone by since the last renewal.
    pub(super) fn due(&self, now: Tick, hz: u32) -> bool {
        self.renewed
            .is_none_or(|at| gm_core::sim::tick_delta(now, at) >= hz.max(1) as i32)
    }

    /// The tiles round `bodies` (`(where, radius)`, nearest to a mind first) held anew, and
    /// every tile nothing holds any more dropped. A renewal builds at most
    /// [`BUILDS_A_RENEWAL`] tiles, for the bodies nearest to a mind first; a body whose tiles
    /// are not all held yet keeps those that are and has the rest built at the next renewals.
    pub(super) fn renew(&mut self, world: &dyn CollisionWorld, now: Tick, bodies: &[(Vec3, f32)]) {
        let started = Instant::now();
        self.renewed = Some(now);
        let mut holds = Vec::with_capacity(bodies.len());
        let (mut budget, mut waiting) = (BUILDS_A_RENEWAL, 0);
        {
            let land = self.land(world);
            for &(at, radius) in bodies {
                let (hold, built, left) = self.tiles.hold_some(&land, at, radius, budget);
                budget -= built;
                if left > 0 {
                    waiting += 1;
                }
                holds.push(hold);
            }
        }
        self.near = holds;
        self.stats.built_renewing += BUILDS_A_RENEWAL - budget;
        self.tiles.drop_unused();
        self.stats.renewals += 1;
        self.stats.bodies_held = bodies.len() - waiting;
        self.stats.bodies_waiting = waiting;
        self.stats.renew_max_ms = self
            .stats
            .renew_max_ms
            .max(started.elapsed().as_secs_f64() * 1000.0);
    }

    /// The minds think now: the store builds nothing until [`LandGrid::thought`].
    pub(super) fn thinking(&self) -> usize {
        self.tiles.set_builds(false);
        self.tiles.stats().unheld
    }

    /// The minds have thought: the store builds again, and what they asked for that nobody
    /// held since `before` (the store's count at [`LandGrid::thinking`]) is counted.
    pub(super) fn thought(&mut self, before: usize) {
        self.tiles.set_builds(true);
        self.stats.unheld += self.tiles.stats().unheld - before;
    }
}
