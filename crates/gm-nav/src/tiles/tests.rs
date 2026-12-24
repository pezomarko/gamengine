//! The grid in tiles against the whole map's grid, on a land small enough for both: three by
//! three tiles of 1,024 units (32 cells of the grid a side), rolling hills with a cliff, a
//! level ground in the middle and the east with the test room on it as a piece across the
//! edge of two rows of tiles, a house at a yaw across the edge of two columns, a wall with a
//! door across a row's edge, a wood of trunks, a kerb, and a platform across a column's edge
//! whose stairs are all in the western tile (so its eastern part is reached only through it).

use std::path::Path;
use std::sync::OnceLock;

use super::*;
use crate::NavGrid;
use gm_bsp::Bsp;
use gm_land::noise::{ONE, ValueNoise};
use gm_land::piece::Piece;
use gm_land::{Ground, LandWorld, Solid, Tile, make};

/// A tile of the land and of its grid.
const SIDE: u32 = 1024;
const SPACING: u32 = 64;
/// The test room's origin: its floor's surface, on the level ground.
const ROOM: [i32; 3] = [1536, 1024, 64];
/// Its inner bounds (gm-land's tests' own: 64 units inside its walls, 48 under its ceiling).
const ROOM_MINS: [i32; 3] = [-192, -128, -16];
const ROOM_MAXS: [i32; 3] = [192, 128, 144];
/// The level ground: the room's floor's height, over this rectangle (x0, y0, x1, y1).
const LEVEL: [i64; 4] = [1088, 0, 2752, 1408];

/// The ground's height at whole units `(x, y)`, in quarter units.
fn height(x: i64, y: i64) -> i32 {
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

fn ground() -> Ground {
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
fn solids(g: &Ground) -> Vec<Solid> {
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

fn room() -> Piece {
    let map = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    let bsp = Bsp::load(Path::new(map)).expect("the committed test room");
    Piece::new("test_room", bsp, ROOM, ROOM_MINS, ROOM_MAXS).unwrap()
}

fn world() -> &'static LandWorld {
    static WORLD: OnceLock<LandWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let g = ground();
        let s = solids(&g);
        LandWorld::with(g, s, vec![room()]).unwrap()
    })
}

fn ground_of(x: f32, y: f32) -> Option<f32> {
    world().ground_at(x, y).map(|g| g.height)
}

/// A place in the room, which no ground of the land is under.
const PLACES: [Vec3; 1] = [Vec3::new(1536.0, 1024.0, 88.0)];

fn land() -> Land<'static> {
    Land {
        world: world(),
        ground: &ground_of,
        places: &PLACES,
    }
}

/// Every tile of the small land, built in `order` into one store.
fn built(order: &[[i32; 2]]) -> Tiles {
    let tiles = Tiles::new(SIDE).unwrap();
    for &at in order {
        tiles.get(&land(), at);
    }
    tiles
}

fn row_by_row() -> Vec<[i32; 2]> {
    (0..3).flat_map(|r| (0..3).map(move |c| [c, r])).collect()
}

/// The whole map's flood of the small land, seeded as the tiles are: its places, then the
/// ground of every cell.
fn whole() -> &'static NavGrid {
    static WHOLE: OnceLock<NavGrid> = OnceLock::new();
    WHOLE.get_or_init(|| {
        let mut seeds = PLACES.to_vec();
        seeds.extend(whole_seeds());
        NavGrid::build(world(), &seeds)
    })
}

/// The ground of every cell of the small land, row by row, where a tile seeks it.
fn whole_seeds() -> Vec<Vec3> {
    let mut seeds = Vec::new();
    for cj in 0..96 {
        for ci in 0..96 {
            let xy = centre((ci, cj));
            if let Some(g) = ground_of(xy.x, xy.y) {
                seeds.push(Vec3::new(xy.x, xy.y, g + STAND));
            }
        }
    }
    seeds
}

#[test]
fn the_tiles_are_the_whole_flood_s_nodes_and_links() {
    let whole = whole();
    let tiles = built(&row_by_row());
    let nav = TiledNav {
        tiles: &tiles,
        land: land(),
    };
    let mut seen = nav.seen();
    // Every node of the whole flood is a node of its tile, over the same centre; and each tile
    // the whole flood reaches has as many. (They are the land's nine and a ring of cells round
    // it, where a body's box rests on the land's very edge, which the collider leaves open:
    // the tiles beyond the land have those from their entries alone.)
    let mut of = Vec::with_capacity(whole.len());
    let mut per: std::collections::BTreeMap<[i32; 2], usize> = Default::default();
    let mut most_dz = 0.0f32;
    let mut apart = 0;
    for (i, w) in whole.nodes.iter().enumerate() {
        let c = cell_of(w.pos);
        let n = seen
            .find(c, w.pos.z)
            .unwrap_or_else(|| panic!("the whole flood's node {i} at {:?} is in no tile", w.pos));
        let p = seen.pos(n);
        assert_eq!(
            (p.x.to_bits(), p.y.to_bits()),
            (w.pos.x.to_bits(), w.pos.y.to_bits())
        );
        let dz = (p.z - w.pos.z).abs();
        most_dz = most_dz.max(dz);
        apart += usize::from(dz > 0.0);
        *per.entry(n.tile).or_default() += 1;
        of.push(n);
    }
    for (&at, &count) in &per {
        assert_eq!(
            seen.tile(at).len(),
            count,
            "nodes in the tile at {at:?} and in the whole flood there"
        );
    }
    let outside: usize = per
        .iter()
        .filter(|(at, _)| !row_by_row().contains(at))
        .map(|(_, n)| n)
        .sum();
    // And every link the same, with its drop, across the tiles' edges too.
    let (mut links, mut across) = (0, 0);
    for (i, w) in whole.nodes.iter().enumerate() {
        for d in 0..8 {
            let want =
                (w.links[d] != NONE).then(|| (of[w.links[d] as usize], w.drops & (1 << d) != 0));
            let got = seen.next(of[i], d);
            assert_eq!(got, want, "node {i} at {:?}, link {d}", w.pos);
            if let Some((n, _)) = got {
                links += 1;
                across += usize::from(n.tile != of[i].tile);
            }
        }
    }
    let entered: u32 = row_by_row().iter().map(|&at| seen.tile(at).entered()).sum();
    println!(
        "{} nodes in {} tiles and in the whole flood ({outside} of them round the land's edge), \
         {links} links ({across} across an edge), {entered} nodes of the land's tiles from \
         entries; {apart} nodes' heights differ, by {most_dz} at most",
        whole.len(),
        per.len()
    );
    // Something of every kind is there: the room's floor, the platform's top on both sides of
    // the edge, a floor of the kerb.
    for (what, p) in [
        ("the room's floor", Vec3::new(1536.0, 1000.0, 88.0)),
        ("the platform, west", Vec3::new(2000.0, 450.0, 184.0)),
        ("the platform, east", Vec3::new(2150.0, 450.0, 184.0)),
        ("the kerb", Vec3::new(1550.0, 1320.0, 104.0)),
    ] {
        let n = nav.nearest(p).unwrap_or_else(|| panic!("{what}"));
        assert!((nav.pos(n).z - p.z).abs() < 8.0, "{what}: {:?}", nav.pos(n));
    }
    assert!(
        entered > 0,
        "the platform's east part is only reached through the west"
    );
    // The heights are the same floors: within a hair, where two floods came to a node from
    // different neighbours and the settle rounded its end differently.
    assert!(most_dz < 0.01, "{most_dz}");
}

#[test]
fn a_tile_built_before_or_after_its_neighbour_makes_the_same_joins() {
    let forward = row_by_row();
    let mut backward = forward.clone();
    backward.reverse();
    // Column by column from the east, so the platform's eastern tile comes before its stairs.
    let mut columns: Vec<[i32; 2]> = (0..3)
        .rev()
        .flat_map(|c| (0..3).map(move |r| [c, r]))
        .collect();
    columns.swap(0, 4);
    let stores = [built(&forward), built(&backward), built(&columns)];
    let navs: Vec<TiledNav> = stores
        .iter()
        .map(|tiles| TiledNav {
            tiles,
            land: land(),
        })
        .collect();
    let mut seens: Vec<Seen> = navs.iter().map(|n| n.seen()).collect();
    for at in forward {
        let t: Vec<Arc<NavTile>> = seens.iter_mut().map(|s| s.tile(at).clone()).collect();
        for other in &t[1..] {
            assert_eq!(t[0].len(), other.len(), "{at:?}");
            assert_eq!(t[0].first, other.first, "{at:?}: the cells' floors");
            assert_eq!(t[0].links, other.links, "{at:?}");
            assert_eq!(t[0].drops, other.drops, "{at:?}");
            assert_eq!(t[0].exits.len(), other.exits.len(), "{at:?}");
            // To the bit: the nodes found from the tile's places and ground are the world's
            // alone, and those from its entries are found from the same entries.
            for (k, (a, b)) in t[0].z.iter().zip(&other.z).enumerate() {
                assert_eq!(a.to_bits(), b.to_bits(), "{at:?} node {k}: {a} and {b}");
            }
        }
        // The joins: every exit of the tile resolves to the same node in each store.
        for k in 0..t[0].len() as u32 {
            for d in 0..8 {
                let n = Node { tile: at, index: k };
                let got: Vec<Option<(Node, bool)>> =
                    seens.iter_mut().map(|s| s.next(n, d)).collect();
                assert!(
                    got.iter().all(|g| *g == got[0]),
                    "{at:?} node {k} link {d}: {got:?}"
                );
            }
        }
    }
    for s in &stores {
        let st = s.stats();
        println!(
            "{} tiles built, {} of them again for an entry; {} entries",
            st.built,
            st.rebuilt,
            s.entries()
        );
    }
}

#[test]
fn a_way_across_the_tiles_is_as_long_as_the_whole_grid_s() {
    let whole = whole();
    let tiles = built(&row_by_row());
    let nav = TiledNav {
        tiles: &tiles,
        land: land(),
    };
    let n = whole.len() as u32;
    let (mut found, mut none) = (0, 0);
    for k in 0..60u32 {
        let (a, b) = ((k * 7919 + 11) % n, (k * 104_729 + 5) % n);
        let (pa, pb) = (whole.nodes[a as usize].pos, whole.nodes[b as usize].pos);
        let (ta, tb) = (nav.nearest(pa).unwrap(), nav.nearest(pb).unwrap());
        assert!((nav.pos(ta) - pa).length() < 0.01 && (nav.pos(tb) - pb).length() < 0.01);
        let length = |p: &[Vec3]| p.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>();
        match (whole.search(a, b), nav.search(ta, tb)) {
            (Search::Way(w), Search::Way(t)) => {
                let (lw, lt) = (length(&w), length(&t));
                assert!(
                    (lw - lt).abs() <= 1e-3 * lw.max(1.0),
                    "{pa:?} to {pb:?}: {lw} and {lt}"
                );
                found += 1;
            }
            (Search::NoWay, Search::NoWay) => none += 1,
            (w, t) => panic!("{pa:?} to {pb:?}: {w:?} and {t:?}"),
        }
    }
    println!("60 ways: {found} found in both as long, {none} with no way in both");
    assert!(found > 30, "{found}");
    // A straight line across a tile's edge is walkable on both, or on neither.
    for (a, b) in [
        (Vec3::new(900.0, 300.0, 0.0), Vec3::new(1200.0, 400.0, 0.0)),
        (
            Vec3::new(1300.0, 980.0, 0.0),
            Vec3::new(1300.0, 1100.0, 0.0),
        ),
        (Vec3::new(300.0, 1000.0, 0.0), Vec3::new(500.0, 1000.0, 0.0)),
    ] {
        let lift = |p: Vec3| p.with_z(world().ground_at(p.x, p.y).unwrap().height + STAND);
        let (a, b) = (lift(a), lift(b));
        assert_eq!(
            nav.walkable_line(world(), a, b),
            whole.walkable_line(world(), a, b),
            "{a:?} to {b:?}"
        );
    }
}

#[test]
fn a_tile_is_built_when_asked_for_kept_while_held_and_dropped_after() {
    let tiles = Tiles::new(SIDE).unwrap();
    let nav = TiledNav {
        tiles: &tiles,
        land: land(),
    };
    assert_eq!(tiles.in_use().0, 0);
    // A point well inside a tile asks for that tile alone.
    let p = Vec3::new(1900.0, 900.0, 88.0);
    assert!(nav.nearest(p).is_some());
    assert_eq!(tiles.in_use().0, 1);
    // Held around a post, 200 units: the four tiles it reaches.
    let hold = tiles.hold(&land(), p, 200.0);
    assert_eq!(hold.tiles().len(), 4, "{:?}", hold.tiles());
    assert_eq!(tiles.drop_unused(), 0, "all are held");
    drop(hold);
    assert_eq!(tiles.drop_unused(), 4);
    assert_eq!(tiles.in_use(), (0, 0));
    assert!(Tiles::new(1000).is_err() && Tiles::new(32 * 257).is_err());
    let st = tiles.stats();
    assert_eq!((st.dropped, st.built - st.rebuilt), (4, 4));
    println!("{st:?}");
}
