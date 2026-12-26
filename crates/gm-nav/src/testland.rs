//! The tests' small land: three by three tiles of 1,024 units (32 cells of the grid a side),
//! rolling hills with a cliff, a level ground in the middle and the east with the test room on
//! it as a piece across the edge of two rows of tiles, a house at a yaw across the edge of two
//! columns, a wall with a door across a row's edge, a wood of trunks, a kerb, and a platform
//! across a column's edge whose stairs are all in the western tile (so its eastern part is
//! reached only through it).

use std::path::Path;
use std::sync::OnceLock;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_land::noise::{ONE, ValueNoise};
use gm_land::piece::Piece;
use gm_land::{Ground, LandWorld, Solid, Tile, make};

use crate::tiles::{Land, Tiles};

/// A tile of the land and of its grid.
pub const SIDE: u32 = 1024;
pub const SPACING: u32 = 64;
/// The test room's origin: its floor's surface, on the level ground.
pub const ROOM: [i32; 3] = [1536, 1024, 64];
/// Its inner bounds (gm-land's tests' own: 64 units inside its walls, 48 under its ceiling).
pub const ROOM_MINS: [i32; 3] = [-192, -128, -16];
pub const ROOM_MAXS: [i32; 3] = [192, 128, 144];
/// The level ground: the room's floor's height, over this rectangle (x0, y0, x1, y1).
pub const LEVEL: [i64; 4] = [1088, 0, 2752, 1408];

/// The ground's height at whole units `(x, y)`, in quarter units.
pub fn height(x: i64, y: i64) -> i32 {
    let noise = ValueNoise::new(0x7173);
    let floor = i64::from(ROOM[2]) * 4;
    let mut hill = floor + noise.fractal(x, y, 1024, 3) * 4 * 72 / ONE;
    // A cliff: a plateau 160 units higher in the north-west, its edge 2.5 in 1.
    let edge = (2300 - y).max(x - 700);
    hill += 4 * 160 * (64 - edge.clamp(0, 64)) / 64;
    // The level ground, with banks of 1 in 2 to the hills.
    let out = (LEVEL[0] - x)
        .max(x - LEVEL[2])
        .max(LEVEL[1] - y)
        .max(y - LEVEL[3])
        .max(0);
    hill.clamp(floor - out * 2, floor + out * 2) as i32
}

pub fn ground() -> Ground {
    let mut tiles = Vec::new();
    for row in 0..3 {
        for column in 0..3 {
            let mut t = Tile::from_fn([column, row], SIDE, SPACING, height).unwrap();
            // A hole under the room's bounds, cell for cell.
            let [cx, cy] = t.corner();
            let lo = [ROOM[0] + ROOM_MINS[0], ROOM[1] + ROOM_MINS[1]].map(i64::from);
            let hi = [ROOM[0] + ROOM_MAXS[0], ROOM[1] + ROOM_MAXS[1]].map(i64::from);
            let s = i64::from(SPACING);
            for j in 0..t.cells() {
                for i in 0..t.cells() {
                    let (x, y) = (cx + i64::from(i) * s, cy + i64::from(j) * s);
                    if x >= lo[0] && x + s <= hi[0] && y >= lo[1] && y + s <= hi[1] {
                        t.set_hole(i, j, true);
                    }
                }
            }
            tiles.push(t);
        }
    }
    Ground::new(tiles).unwrap()
}

/// What stands on the small land.
pub fn solids(g: &Ground) -> Vec<Solid> {
    let at = |x: f64, y: f64| f64::from(g.height_at(x as f32, y as f32).unwrap());
    let level = f64::from(ROOM[2]);
    let mut out = Vec::new();
    // A house at a yaw across the edge between the first two columns.
    let base = at(1000.0, 1700.0) - 32.0;
    out.push(
        make::house(
            [1000.0, 1700.0],
            [140.0, 90.0],
            23.0,
            base,
            base + 190.0,
            true,
            72.0,
        )
        .unwrap(),
    );
    // A wall with a door 80 units wide across the edge between the first two rows.
    for (a, b) in [(600.0, 950.0), (1030.0, 1500.0)] {
        let lowest = (0..=10)
            .map(|k| at(400.0, a + (b - a) * f64::from(k) / 10.0))
            .fold(f64::MAX, f64::min);
        out.extend(
            make::wall(
                &[[400.0, a], [400.0, b]],
                8.0,
                &[(lowest - 32.0, lowest + 200.0)],
            )
            .unwrap(),
        );
    }
    // A wood: trunks 12 units across, 70 apart, in the south-east.
    for j in 0..6 {
        for i in 0..6 {
            let (x, y) = (
                2300.0 + 70.0 * f64::from(i) + f64::from((i * 7 + j * 3) % 5) * 6.0,
                1100.0 + 70.0 * f64::from(j),
            );
            let base = at(x, y) - 16.0;
            out.push(make::block([x, y], [6.0, 6.0], 0.0, base, base + 140.0).unwrap());
        }
    }
    // A kerb 16 high on the level ground.
    out.push(
        make::block(
            [1550.0, 1320.0],
            [250.0, 20.0],
            0.0,
            level - 32.0,
            level + 16.0,
        )
        .unwrap(),
    );
    // A platform 96 high across the edge between the second and third columns, and its six
    // steps of 16 from the west, all in the second column.
    out.push(
        make::block(
            [2088.0, 450.0],
            [150.0, 150.0],
            0.0,
            level - 32.0,
            level + 96.0,
        )
        .unwrap(),
    );
    for k in 0..6 {
        let x0 = 1938.0 - 48.0 * f64::from(6 - k);
        out.push(
            make::block(
                [(x0 + 1938.0) / 2.0, 450.0],
                [(1938.0 - x0) / 2.0, 50.0],
                0.0,
                level - 32.0,
                level + 16.0 * f64::from(k + 1),
            )
            .unwrap(),
        );
    }
    out
}

pub fn room() -> Piece {
    let map = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    let bsp = Bsp::load(Path::new(map)).expect("the committed test room");
    Piece::new("test_room", bsp, ROOM, ROOM_MINS, ROOM_MAXS).unwrap()
}

pub fn world() -> &'static LandWorld {
    static WORLD: OnceLock<LandWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let g = ground();
        let s = solids(&g);
        LandWorld::with(g, s, vec![room()]).unwrap()
    })
}

pub fn ground_of(x: f32, y: f32) -> Option<f32> {
    world().ground_at(x, y).map(|g| g.height)
}

/// A place in the room, which no ground of the land is under.
pub const PLACES: [Vec3; 1] = [Vec3::new(1536.0, 1024.0, 88.0)];

pub fn land() -> Land<'static> {
    Land {
        world: world(),
        ground: &ground_of,
        places: &PLACES,
        roads: None,
    }
}

/// Every tile of the small land, built in `order` into one store.
pub fn built(order: &[[i32; 2]]) -> Tiles {
    let tiles = Tiles::new(SIDE).unwrap();
    for &at in order {
        tiles.get(&land(), at);
    }
    tiles
}

pub fn row_by_row() -> Vec<[i32; 2]> {
    (0..3).flat_map(|r| (0..3).map(move |c| [c, r])).collect()
}
