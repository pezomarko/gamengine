//! What a bot stands on (docs/WORLD.md 5): a map, as before, or a land with the ways its
//! walkers follow. Its prediction traces whichever it is, through the one `CollisionWorld`
//! the zone traces; what a map alone has (its creature posts, its market, its journey) is
//! asked of [`World::map`].

use std::sync::Arc;

use glam::Vec2;
use gm_bsp::Bsp;
use gm_core::trace::CollisionWorld;
use gm_land::LandWorld;

/// A land and what a bot does on it.
pub struct Land {
    pub world: LandWorld,
    /// The ways a walker follows (`Behaviour::Walk`), each a line of points of the land's
    /// frame: a walker takes the one that passes nearest to where it arrives, from the point
    /// of it nearest to that.
    pub ways: Vec<Vec<Vec2>>,
    /// A walker turns at a way's end and walks it back, for as long as it plays; else it
    /// stands at the end.
    pub patrol: bool,
    /// How far a wanderer (`Behaviour::Wander` on land) goes from where it arrived, and how
    /// hard it pushes forward (1 runs, 0.2 strolls).
    pub leash: f32,
    pub pace: f32,
    /// Seconds between two walkers setting out, in the order the zone put them down (their
    /// entities' ids, which a zone gives in that order from 1): walkers put down side by side
    /// set out one after the other, the first put down first, and nobody walks into the back
    /// of one still waiting.
    pub walk_gap: f32,
    /// How far right of a way's line its walkers keep (48 units: a body and a half), so
    /// that two who meet on it pass each other.
    pub lane: f32,
    /// The ground's kinds (its palette's indices) that are a road's
    /// (`gm_nav::tiles::ROAD_KINDS`): a newcomer's ways pay less along them, as the minds'.
    pub road_kinds: Vec<u8>,
    /// A walker walks its way from the way's first point (not from the point nearest to
    /// where it was put), and leaves two seconds after it reached the end: a leg of the
    /// world walk (scripts/check-world-walk.sh).
    pub leg: bool,
}

/// The grid a bot walks on a land as the zone's minds walk it (docs/WORLD.md 7): the land's
/// tiles, built when a way first asks for them, seeded at its spawns and posts, cheaper along
/// its roads. A bot builds its own: a tile takes a fifth of a second, and the bot stands while
/// a way is planned (`journey.rs`).
pub fn land_grid(land: &Arc<Land>) -> gm_ai::LandGrid {
    let places: Vec<glam::Vec3> = land
        .world
        .places()
        .iter()
        .filter(|e| {
            matches!(
                e.classname(),
                "gm_spawn" | "info_player_start" | "gm_creature"
            )
        })
        .filter_map(|e| e.origin())
        .collect();
    let on = Arc::clone(land);
    let ground = move |x: f32, y: f32| on.world.ground_at(x, y).map(|g| g.height);
    let grid = gm_ai::LandGrid::new(land.world.ground().side(), places, Box::new(ground))
        .expect("a land's tiles are a grid's: the zone refuses a land whose are not");
    if land.road_kinds.is_empty() {
        return grid;
    }
    let on = Arc::clone(land);
    grid.with_roads(Box::new(move |x: f32, y: f32| {
        on.world
            .ground_at(x, y)
            .and_then(|g| g.kind)
            .is_some_and(|k| on.road_kinds.contains(&k))
    }))
}

/// What a bot was told to do on the land; its world is too large to print.
impl std::fmt::Debug for Land {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Land")
            .field("ways", &self.ways.len())
            .field("patrol", &self.patrol)
            .field("leash", &self.leash)
            .field("pace", &self.pace)
            .field("walk_gap", &self.walk_gap)
            .field("lane", &self.lane)
            .field("road_kinds", &self.road_kinds)
            .field("leg", &self.leg)
            .finish_non_exhaustive()
    }
}

impl Land {
    /// A land with no ways, whose wanderers keep within 1,500 units of where they arrived.
    pub fn new(world: LandWorld) -> Land {
        Land {
            world,
            ways: Vec::new(),
            patrol: false,
            leash: 1500.0,
            pace: 1.0,
            walk_gap: 0.0,
            lane: 48.0,
            road_kinds: Vec::new(),
            leg: false,
        }
    }
}

/// A map or a land.
#[derive(Clone)]
pub enum World {
    Map(Arc<Bsp>),
    Land(Arc<Land>),
}

impl World {
    /// What the prediction, the aim and the strollers trace.
    pub fn collision(&self) -> &dyn CollisionWorld {
        match self {
            World::Map(bsp) => bsp.as_ref(),
            World::Land(land) => &land.world,
        }
    }

    /// The map, where the bot stands on one.
    pub fn map(&self) -> Option<&Bsp> {
        match self {
            World::Map(bsp) => Some(bsp),
            World::Land(_) => None,
        }
    }

    /// The land, where the bot stands on one.
    pub fn land(&self) -> Option<&Land> {
        match self {
            World::Map(_) => None,
            World::Land(land) => Some(land),
        }
    }
}

impl From<Arc<Bsp>> for World {
    fn from(bsp: Arc<Bsp>) -> World {
        World::Map(bsp)
    }
}

impl From<Arc<Land>> for World {
    fn from(land: Arc<Land>) -> World {
        World::Land(land)
    }
}
