//! The coarse graph and the long way on the tests' small land (`testland`): blocks of eight
//! cells, sixteen a tile.

use super::*;
use crate::Search;
use crate::testland::{SIDE, land, row_by_row};
use crate::tiles::{Node, Tiles};

const BLOCK: u32 = 8;

fn graph() -> (Tiles, Coarse, Made) {
    let tiles = Tiles::new(SIDE).unwrap();
    let (g, made) = Coarse::build(
        &TiledNav {
            tiles: &tiles,
            land: land(),
            edges: 0.0,
        },
        &row_by_row(),
        BLOCK,
    );
    (tiles, g, made)
}

/// Every node of the land's nine tiles, by tile.
fn nodes(tiles: &Tiles) -> Vec<Node> {
    let mut out = Vec::new();
    for at in row_by_row() {
        let t = tiles.get(&land(), at);
        out.extend((0..t.len() as u32).map(|index| Node { tile: at, index }));
    }
    out
}

fn length(p: &[Vec3]) -> f32 {
    p.windows(2).map(|w| (w[1] - w[0]).length()).sum()
}

#[test]
fn the_areas_hold_every_node_and_lead_where_the_fine_grid_does() {
    let (tiles, g, made) = graph();
    println!("{made:?}; the graph {} bytes", g.bytes());
    assert_eq!((made.tiles, made.stale.len()), (9, 0));
    // Two rows of three tiles held at most while it was made, none after.
    assert!(made.most_held <= 6, "{made:?}");
    assert_eq!(tiles.in_use().0, 0);
    let nav = TiledNav {
        tiles: &tiles,
        land: land(),
        edges: 0.0,
    };
    let all = nodes(&tiles);
    let held: u32 = g.areas().iter().map(|a| a.nodes).sum();
    assert_eq!(held as usize, all.len(), "every node in one area");
    // Between nodes of the land, the coarse graph has a way exactly where the fine grid has.
    let (mut both, mut neither) = (0, 0);
    for k in 0..80usize {
        let (a, b) = (
            all[(k * 7919 + 3) % all.len()],
            all[(k * 104_729 + 1) % all.len()],
        );
        let (pa, pb) = (nav.pos(a), nav.pos(b));
        let fine = matches!(nav.search(a, b), Search::Way(_));
        let coarse = g
            .area_of(&nav, pa)
            .zip(g.area_of(&nav, pb))
            .and_then(|(x, y)| g.search(x, y));
        assert_eq!(fine, coarse.is_some(), "{pa:?} to {pb:?}");
        if fine {
            both += 1;
        } else {
            neither += 1;
        }
    }
    println!("80 pairs: {both} with a way on both, {neither} with none on either");
    assert!(both > 40, "{both}");
}

#[test]
fn a_long_way_is_walked_a_tile_at_a_time_and_is_nearly_the_shortest() {
    let (tiles, g, _) = graph();
    let nav = TiledNav {
        tiles: &tiles,
        land: land(),
        edges: 0.0,
    };
    // From the south-west to the north-east and back, through the wall's door, round the
    // house, past the platform; and from the hills to the room's floor.
    for (from, to) in [
        (Vec3::new(150.0, 150.0, 0.0), Vec3::new(2900.0, 2900.0, 0.0)),
        (Vec3::new(2900.0, 2900.0, 0.0), Vec3::new(150.0, 150.0, 0.0)),
        (
            Vec3::new(200.0, 1300.0, 0.0),
            Vec3::new(1536.0, 1000.0, 88.0),
        ),
        (
            Vec3::new(2600.0, 300.0, 0.0),
            Vec3::new(2150.0, 450.0, 184.0),
        ),
    ] {
        let ground = |p: Vec3| {
            if p.z > 0.0 {
                p
            } else {
                p.with_z((land().ground)(p.x, p.y).unwrap() + 24.0)
            }
        };
        let (from, to) = (ground(from), ground(to));
        let before = tiles.stats().built;
        let mut way = LongWay::find(&g, &nav, from, to).expect("a long way");
        // Leg by leg: a fine way from where the walker is to where the leg ends.
        let (mut at, mut walked, mut legs) = (from, 0.0f32, 0);
        while (at - to).length() > 1.0 {
            let goal = way.leg(nav.tiles.tile_of(at));
            let leg = nav.path_between(at, goal).expect("a leg");
            walked += length(&leg);
            at = *leg.last().unwrap();
            legs += 1;
            assert!(legs < 100, "{at:?}");
        }
        let best = length(&nav.path_between(from, to).expect("the fine way"));
        let built = tiles.stats().built - before;
        println!(
            "{from:?} to {to:?}: {} areas, {legs} legs, {walked:.0} u walked where the shortest \
             is {best:.0} ({:.3}); {built} tiles built",
            way.points().len() - 1,
            walked / best
        );
        assert!(walked <= best * 1.15, "{walked} against {best}");
        tiles.drop_unused();
    }
}

#[test]
fn a_navigator_walks_a_body_along_a_long_way_across_the_tiles() {
    // A mind's steering on the tiles, gm-core's movement under it: leg by leg, at 64 ticks a
    // second, from the south-west corner to the north-east, through the wall's door.
    use crate::Navigator;
    use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
    let (tiles, g, _) = graph();
    let nav = TiledNav {
        tiles: &tiles,
        land: land(),
        edges: 0.0,
    };
    let world = crate::testland::world();
    let on = |x: f32, y: f32| Vec3::new(x, y, (land().ground)(x, y).unwrap() + 24.0);
    let (from, to) = (on(150.0, 150.0), on(2900.0, 2900.0));
    let best = length(&nav.path_between(from, to).expect("the fine way"));
    let mut way = LongWay::find(&g, &nav, from, to).expect("a long way");
    let mut navigator = Navigator::default();
    // On its node's floor: the ground under the box, which a slope raises over its centre's.
    let mut st = PlayerState::new(nav.pos(nav.nearest(from).unwrap()) + Vec3::Z);
    let mut ticks = 0u32;
    loop {
        ticks += 1;
        let goal = way.leg(tiles.tile_of(st.origin));
        let s = navigator.steer(&nav, world, st.origin, goal, 24.0, ticks, 64);
        assert!(!s.blocked, "blocked at {:?}", st.origin);
        if s.arrived && way.on_last_leg() {
            break;
        }
        let to_go = s.toward - st.origin;
        let input = MoveInput {
            yaw: to_go.y.atan2(to_go.x).to_degrees(),
            forward: 1.0,
            side: 0.0,
            jump: false,
        };
        player_move(world, &MoveVars::QUAKE, &mut st, &input, 1.0 / 64.0);
        assert!(ticks < 64 * 30, "still walking at {:?}", st.origin);
    }
    let secs = ticks as f32 / 64.0;
    println!(
        "walked in {secs:.2} s; the fine grid's shortest way is {best:.0} u, {:.2} s at 320 u/s",
        best / 320.0
    );
    assert!(secs < best / 320.0 * 1.2, "{secs} s");
}

#[test]
fn a_walker_that_cuts_a_corner_into_a_third_tile_keeps_to_its_leg() {
    // A way from tile (1, 1) diagonally to (0, 0): the fine way between them may cut the corner
    // of (0, 1), which the way does not pass through. There the walker keeps to its leg.
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let mut way = LongWay {
        points: vec![
            p(1500.0, 1500.0),
            p(1100.0, 1100.0),
            p(900.0, 900.0),
            p(500.0, 500.0),
        ],
        tiles: vec![[1, 1], [1, 1], [0, 0], [0, 0]],
        next: 0,
        goal: 0,
    };
    assert_eq!(way.leg([1, 1]), p(900.0, 900.0));
    assert!(!way.on_last_leg());
    assert_eq!(
        way.leg([0, 1]),
        p(900.0, 900.0),
        "off the way: the same leg"
    );
    assert_eq!(way.leg([1, 1]), p(900.0, 900.0), "back on it: the same leg");
    assert_eq!(way.leg([0, 0]), p(500.0, 500.0));
    assert!(way.on_last_leg());
    assert_eq!(
        way.leg([1, 0]),
        p(500.0, 500.0),
        "off the way on the last leg"
    );
}
