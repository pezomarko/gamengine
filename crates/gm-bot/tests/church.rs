//! The ways into the first build's pieces as a newcomer bot plans them (docs/WORLD.md 16, "The
//! journey on land"): the bot's own grid of the land's tiles (`world::land_grid`, the minds'
//! rule, roads at half, the land's cost of an edge), on the first build that `GM_LAND` names
//! (`gm-tools land build first --out DIR`). From the court before the church's west door to
//! the Rite's goal at the altar, from the Gateway where a newcomer arrives to the same goal and
//! to the Dungeon's door, and through every other piece's way in: each a way, within a count of nodes looked at.

use std::sync::Arc;

use glam::Vec3;
use gm_ai::nav::Search;
use gm_ai::nav::tiles::{EDGE_COST, ROAD_KINDS, TiledNav};
use gm_bot::journey::LONG_EXPANSIONS;
use gm_bot::world::{Land, land_grid};

/// The first build, read as `gm-bot --land` reads a land.
fn land() -> Arc<Land> {
    let dir = std::env::var("GM_LAND").expect("GM_LAND names the first build's directory");
    let found = gm_land::LandDir::open(std::path::Path::new(&dir)).unwrap();
    let mut land = Land::new(found.world().unwrap());
    land.road_kinds = (0..)
        .zip(&found.manifest.palette)
        .filter(|(_, p)| ROAD_KINDS.contains(&p.key.as_str()))
        .map(|(k, _)| k)
        .collect();
    Arc::new(land)
}

/// The Rite's goal (`gm_goal rite`, before the altar on its dais) and the court before the
/// church's west door, 3 m out of the church's piece on the land's own ground.
const ALTAR: Vec3 = Vec3::new(105376.0, 115008.0, 9432.0);
const COURT: [f32; 2] = [102700.0, 115008.0];

/// The Gateway's first `first` spawn, where a new character arrives, as the land's places put
/// it (inside the monastery's wall since 2026-12-31: docs/WORLD.md 16).
fn gateway(land: &Land) -> Vec3 {
    land.world
        .places()
        .iter()
        .find(|e| e.classname() == "gm_spawn" && e.get("first") == Some("1"))
        .and_then(|e| e.origin())
        .expect("the land's first spawn")
}

/// The count of nodes a short way here is found within, measured under it (a bound for this
/// test, not a mind's: all the minds of a zone on land share 4,096 a tick, `MIND_EXPANSIONS`;
/// a bot's own searches are its own).
const SHORT: usize = 20_000;

/// A way from `from` to `to` within `budget` nodes looked at: its nodes, its length in units
/// and the nodes it looked at.
fn way(nav: &TiledNav, what: &str, from: Vec3, to: Vec3, budget: usize) -> (usize, f32, usize) {
    let (found, looked) = nav.path_between_counted(from, to, budget);
    let Search::Way(points) = found else {
        panic!("{what}: {found:?} after {looked} nodes looked at (budget {budget})");
    };
    let length = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    println!(
        "{what}: a way of {} nodes, {:.0} m, {looked} nodes looked at (budget {budget})",
        points.len(),
        length / 32.0
    );
    (points.len(), length, looked)
}

#[test]
#[ignore = "needs the first build: GM_LAND=DIR (gm-tools land build first --out DIR)"]
fn a_newcomer_finds_its_way_into_the_church_and_through_every_piece() {
    let land = land();
    let gateway = gateway(&land);
    let grid = land_grid(&land);
    let nav = TiledNav {
        tiles: grid.tiles(),
        land: grid.land(&land.world),
        edges: EDGE_COST,
    };
    let on = |x: f32, y: f32| {
        let g = land
            .world
            .ground_at(x, y)
            .expect("the land's ground")
            .height;
        Vec3::new(x, y, g + 24.0)
    };
    // Through the west door, down the nave and up the dais.
    way(
        &nav,
        "the court to the altar",
        on(COURT[0], COURT[1]),
        ALTAR,
        SHORT,
    );
    // The long way a newcomer bot plans once (`journey::LONG_EXPANSIONS`). Before the search's
    // estimate was a norm (COMPANIONS.md 7, 2026-12-27) it gave up at the cap inside fourteen
    // tiles.
    way(
        &nav,
        "the Gateway to the altar",
        gateway,
        ALTAR,
        LONG_EXPANSIONS,
    );
    // The newcomer's other long walk (`--travel-to dungeon`, docs/WORLD.md 16): from the
    // Gateway to the Dungeon's door, the land's `gm_travel to=dungeon`: 873 m from the Gateway
    // in the monastery's wall (2026-12-31), 1.3 km from the heart before.
    let door = gm_bsp::marks::travels_in(land.world.places())
        .into_iter()
        .find(|t| t.to == "dungeon")
        .expect("the Dungeon's door");
    way(
        &nav,
        "the Gateway to the Dungeon's door",
        gateway,
        on(door.origin.x, door.origin.y),
        LONG_EXPANSIONS,
    );
    // The other pieces' ways in, from outside each piece's bounds on the land's ground: the
    // cloister by its slype to its garth, the smithy by its open front to its floor, and the
    // pair's North Gate from the south road to the north.
    way(
        &nav,
        "the cloister's slype to its garth",
        on(94800.0, 115712.0),
        Vec3::new(96200.0, 115912.0, 9466.0),
        SHORT,
    );
    way(
        &nav,
        "the smithy's front to its floor",
        on(76400.0, 74944.0),
        Vec3::new(76064.0, 75012.0, 6504.0),
        SHORT,
    );
    way(
        &nav,
        "through the North Gate",
        on(0.0, 46900.0),
        on(0.0, 48400.0),
        SHORT,
    );
}
