//! A court of the tests' own (docs/WORLD.md 16, "The journey on land"): a small land that
//! carries the valley's keys as the valley's places table names them, in a few hundred units
//! instead of kilometres, so that a test of a bot, a zone or a mind on land runs without the
//! first build (`gm-tools land build first`). Its places: the Gateway's first spawns, the
//! Yard's dummies, rack and masters, the Green's well and rest place, the market's stall
//! grid, the smith at his forge, the altar and its goal, the Dungeon's door; houses about the
//! Green, and ground that rises and falls by some sixty units over a tile, as the Green's does.
//! It is one zone, `monastery_valley`, served under any id a test gives it.

use std::path::Path;

use glam::{Vec2, Vec3};
use gm_land::file::TileData;
use gm_land::noise::{ONE, ValueNoise};
use gm_land::regions::Zone;
use gm_land::{LandDir, LandError, LandWorld, Solid, Source, Tile, make};

/// Its tiles: four by four of 1,024 units, a grid point every 64.
pub const SIDE: u32 = 1024;
const TILES: i32 = 4;
const SPACING: u32 = 64;

/// The Gateway's first spawns, where a new character arrives (facing north, into the Yard).
pub const GATEWAY: [Vec2; 2] = [Vec2::new(2048.0, 400.0), Vec2::new(2112.0, 400.0)];
/// The Yard's three dummies, and the goal of the arrival 64 before the middle one.
pub const DUMMIES: [Vec2; 3] = [
    Vec2::new(1648.0, 1000.0),
    Vec2::new(2048.0, 1000.0),
    Vec2::new(2448.0, 1000.0),
];
/// The rack and its goal (the valley's goal stands 64 before its rack too).
pub const RACK: Vec2 = Vec2::new(2900.0, 800.0);
/// The sparring masters' posts: `yard`, `yard#2`, `yard#3` and the partner post `spar`.
pub const MASTERS: [(Vec2, &str); 4] = [
    (Vec2::new(2048.0, 1600.0), "yard"),
    (Vec2::new(1648.0, 1600.0), "yard#2"),
    (Vec2::new(2448.0, 1600.0), "yard#3"),
    (Vec2::new(1048.0, 1600.0), "spar"),
];
/// The well's goal on the Green, and the Green's rest place `r1` about it.
pub const WELL: Vec2 = Vec2::new(2048.0, 2600.0);
pub const REST: [Vec2; 4] = [
    Vec2::new(1888.0, 2480.0),
    Vec2::new(2208.0, 2480.0),
    Vec2::new(1888.0, 2720.0),
    Vec2::new(2208.0, 2720.0),
];
/// The market's stall grid (the valley's own numbers: four by two tiles 320 apart, the
/// keepers facing 180, tiles numbered from row 16) and its goal.
pub const STALLS: Vec2 = Vec2::new(2848.0, 2400.0);
/// The smith, facing east, and his forge behind him.
pub const SMITH: Vec2 = Vec2::new(1200.0, 2600.0);
pub const FORGE: Vec2 = Vec2::new(1060.0, 2600.0);
/// The altar, facing west down its nave, and the Rite's goal before it.
pub const ALTAR: Vec2 = Vec2::new(3500.0, 3600.0);
/// The Dungeon's door (`gm_travel to=dungeon`) and its goal.
pub const DOOR: Vec2 = Vec2::new(600.0, 3600.0);
/// The houses about the Green: their middles and half sizes (none stands on a place or
/// between two places a test walks).
pub const HOUSES: [(Vec2, Vec2); 4] = [
    (Vec2::new(1500.0, 3250.0), Vec2::new(160.0, 100.0)),
    (Vec2::new(2600.0, 3250.0), Vec2::new(160.0, 100.0)),
    (Vec2::new(1450.0, 2150.0), Vec2::new(110.0, 90.0)),
    (Vec2::new(940.0, 2600.0), Vec2::new(24.0, 160.0)),
];

/// The ground's height at `x`, `y` in quarter units (the tiles' own).
fn quarters(noise: &ValueNoise, x: i64, y: i64) -> i32 {
    (4 * 100 + noise.fractal(x, y, SIDE, 3) * 4 * 30 / ONE) as i32
}

/// The ground's height at a point, in units: the grid's, between its points as the land's
/// triangles have it, near enough for where a solid's foot goes (it is sunk 32 under it).
fn height(noise: &ValueNoise, at: Vec2) -> f64 {
    let (x, y) = (at.x as i64, at.y as i64);
    let s = i64::from(SPACING);
    let (x0, y0) = (x - x.rem_euclid(s), y - y.rem_euclid(s));
    let corners = [(x0, y0), (x0 + s, y0), (x0, y0 + s), (x0 + s, y0 + s)];
    let lowest = corners
        .iter()
        .map(|&(cx, cy)| quarters(noise, cx, cy))
        .min()
        .unwrap_or(0);
    f64::from(lowest) / 4.0
}

/// One place of the court's table, as entity text.
fn place(class: &str, at: Vec3, keys: &[(&str, &str)]) -> String {
    let mut text = format!("{{\n\"classname\" \"{class}\"\n");
    for (k, v) in keys {
        text += &format!("\"{k}\" \"{v}\"\n");
    }
    text += &format!("\"origin\" \"{} {} {}\"\n}}\n", at.x, at.y, at.z);
    text
}

/// The court as a land's inputs.
pub fn source() -> Source {
    let noise = ValueNoise::new(0xc0de);
    let tiles = (0..TILES * TILES)
        .map(|k| {
            let at = [k % TILES, k / TILES];
            let tile = Tile::from_fn(at, SIDE, SPACING, |x, y| quarters(&noise, x, y));
            (tile.expect("the court's tiles"), TileData::default())
        })
        .collect();
    // Places stand on the ground (a body's middle 40 over it, a post 25, a mark on it).
    let on = |p: Vec2, up: f32| p.extend(height(&noise, p) as f32 + up);
    let mut places = String::new();
    for p in GATEWAY {
        places += &place(
            "gm_spawn",
            on(p, 40.0),
            &[("team", "0"), ("first", "1"), ("angle", "90")],
        );
    }
    for p in REST {
        places += &place(
            "gm_spawn",
            on(p, 40.0),
            &[("team", "0"), ("rest", "r1"), ("angle", "0")],
        );
    }
    for p in DUMMIES {
        let keys = [
            ("creature", "dummy"),
            ("encounter", "dummy"),
            ("angle", "270"),
        ];
        places += &place("gm_creature", on(p, 25.0), &keys);
    }
    places += &place(
        "gm_goal",
        on(DUMMIES[1] - Vec2::Y * 64.0, 0.0),
        &[("key", "arrival")],
    );
    places += &place("gm_rack", on(RACK, 0.0), &[]);
    places += &place(
        "gm_goal",
        on(RACK - Vec2::Y * 64.0, 0.0),
        &[("key", "rack")],
    );
    for (p, encounter) in MASTERS {
        let keys = [
            ("creature", "yard_master"),
            ("encounter", encounter),
            ("angle", "270"),
        ];
        places += &place("gm_creature", on(p, 25.0), &keys);
    }
    places += &place(
        "gm_goal",
        on(MASTERS[0].0 - Vec2::Y * 220.0, 0.0),
        &[("key", "yard")],
    );
    places += &place("gm_goal", on(WELL, 0.0), &[("key", "well")]);
    let grid = [
        ("cols", "4"),
        ("rows", "2"),
        ("pitch", "320"),
        ("tile", "128"),
        ("angle", "180"),
        ("base_x", "0"),
        ("base_y", "16"),
    ];
    places += &place("gm_stall_grid", on(STALLS, 0.0), &grid);
    places += &place(
        "gm_goal",
        on(STALLS - Vec2::X * 96.0, 0.0),
        &[("key", "market")],
    );
    let smith = [
        ("creature", "smith"),
        ("encounter", "smith"),
        ("angle", "0"),
    ];
    places += &place("gm_creature", on(SMITH, 25.0), &smith);
    places += &place("gm_forge", on(FORGE, 0.0), &[("angle", "0")]);
    places += &place(
        "gm_goal",
        on(SMITH + Vec2::X * 100.0, 0.0),
        &[("key", "smith")],
    );
    places += &place("gm_altar", on(ALTAR, 0.0), &[("angle", "180")]);
    places += &place(
        "gm_goal",
        on(ALTAR - Vec2::X * 48.0, 0.0),
        &[("key", "rite")],
    );
    places += &place(
        "gm_travel",
        on(DOOR, 0.0),
        &[("to", "dungeon"), ("radius", "96")],
    );
    places += &place(
        "gm_goal",
        on(DOOR - Vec2::Y * 64.0, 0.0),
        &[("key", "to:dungeon")],
    );
    let yard = [
        ("key", "yard"),
        ("size", "2400 1600 1280"),
        ("practice", "1"),
    ];
    places += &place("gm_area", on(Vec2::new(2048.0, 1100.0), 0.0), &yard);
    let solids: Vec<Solid> = HOUSES
        .iter()
        .map(|(at, half)| {
            let foot = height(&noise, *at) - 32.0;
            let (c, h) = (
                [f64::from(at.x), f64::from(at.y)],
                [f64::from(half.x), f64::from(half.y)],
            );
            make::block(c, h, 0.0, foot, foot + 192.0).expect("a house")
        })
        .collect();
    let edge = SIDE as i32 * TILES;
    Source {
        side: SIDE,
        spacing: SPACING,
        tiles,
        solids,
        zones: vec![Zone {
            key: "monastery_valley".into(),
            outline: vec![[0, 0], [edge, 0], [edge, edge], [0, edge]],
            air: Vec::new(),
        }],
        places,
        ..Source::default()
    }
}

/// The court written into `dir` (made if need be) and read back as a land's world.
pub fn write(dir: &Path) -> Result<LandWorld, LandError> {
    std::fs::create_dir_all(dir).map_err(|e| LandError::Write {
        path: dir.display().to_string(),
        error: e.to_string(),
    })?;
    source().write(dir)?;
    LandDir::open(dir)?.world()
}

/// A directory of a test's own under the system's temporary one, empty, named for the test
/// and the process.
pub fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-court-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::trace::{CollisionWorld, Contents, Hull};

    #[test]
    fn the_court_is_a_land_with_the_valley_s_keys_and_room_at_every_place() {
        let dir = scratch("keys");
        let world = write(&dir).expect("the court");
        let places = world.places();
        let posts = gm_bsp::creature_posts_in(places);
        assert_eq!(
            posts.iter().filter(|p| p.creature == "yard_master").count(),
            4
        );
        assert_eq!(posts.iter().filter(|p| p.creature == "dummy").count(), 3);
        let goals = gm_bsp::areas::goals_in(places);
        for key in [
            "arrival",
            "rack",
            "yard",
            "well",
            "market",
            "smith",
            "rite",
            "to:dungeon",
        ] {
            assert!(goals.iter().any(|g| g.key == key), "no goal {key}");
        }
        assert_eq!(gm_bsp::stall_grids_in(places).len(), 1);
        assert_eq!(gm_bsp::marks::travels_in(places).len(), 1);
        // Every spawn has room for a body, on the ground.
        for e in places.iter().filter(|e| e.classname() == "gm_spawn") {
            let at = e.origin().expect("an origin");
            let g = world.ground_at(at.x, at.y).expect("ground").height;
            assert!((at.z - g - 40.0).abs() < 24.0, "{at} over {g}");
            assert_eq!(
                world.point_contents(Hull::Player, at),
                Contents::Empty,
                "{at}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
