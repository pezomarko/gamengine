//! The grid in tiles against the whole map's grid, on the tests' small land (`testland`):
//! small enough to flood whole.

use std::sync::OnceLock;

use super::*;
use crate::NavGrid;
use crate::testland::{PLACES, SIDE, built, ground_of, land, row_by_row, world};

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
        edges: 0.0,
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
            edges: 0.0,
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
        edges: 0.0,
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
        edges: 0.0,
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

/// A road 100 units wide along the north of the tests' land, 200 units north of two points in
/// its hills: with the road's cost a way between them goes up to the road and along it (a
/// longer way that costs less); without, it goes straight; on a land with no roads nothing
/// changes (`roads: None` is every test's above).
#[test]
fn a_way_keeps_to_a_road_where_one_goes_its_way() {
    let road = |_: f32, y: f32| (2050.0..=2150.0).contains(&y);
    let (a, b) = (
        Vec3::new(1300.0, 1900.0, 0.0),
        Vec3::new(2800.0, 1900.0, 0.0),
    );
    let way = |roads: Option<&dyn Fn(f32, f32) -> bool>| {
        let tiles = Tiles::new(SIDE).unwrap();
        let nav = TiledNav {
            tiles: &tiles,
            land: Land { roads, ..land() },
            edges: EDGE_COST,
        };
        let on = |p: Vec3| {
            let g = ground_of(p.x, p.y).unwrap();
            Vec3::new(p.x, p.y, g + STAND)
        };
        nav.path_between(on(a), on(b)).expect("a way")
    };
    let length = |w: &[Vec3]| w.windows(2).map(|p| (p[1] - p[0]).length()).sum::<f32>();
    let along = |w: &[Vec3]| w.iter().filter(|p| road(p.x, p.y)).count();
    let (straight, kept) = (way(None), way(Some(&road)));
    println!(
        "without the road: {} nodes, {:.0} units, {} on the road; with it: {} nodes, {:.0} units, \
         {} on the road",
        straight.len(),
        length(&straight),
        along(&straight),
        kept.len(),
        length(&kept),
        along(&kept)
    );
    assert_eq!(along(&straight), 0);
    assert!(straight.iter().all(|p| (p.y - 1900.0).abs() < 100.0));
    // Most of the way with the road is on it, and it is longer than the straight one, by less
    // than the road saves.
    assert!(
        along(&kept) * 2 > kept.len(),
        "{} of {}",
        along(&kept),
        kept.len()
    );
    assert!(length(&kept) > length(&straight));
    assert!(length(&kept) < length(&straight) / ROAD_COST);
}

/// A tile somebody holds that the store builds again for a late entry (a neighbour built after
/// it leads onto a floor it lacked) stays held (review RV2, F3). The director holds its posts'
/// tiles once, at the zone's start (`LandGrid::hold_posts`), one post after the other, and each
/// renewal ends with `drop_idle`: this is that, tile by tile, with nothing kept unheld.
#[test]
fn a_held_tile_built_again_for_an_entry_stays_held() {
    let forward = row_by_row();
    let mut backward = forward.clone();
    backward.reverse();
    let mut columns: Vec<[i32; 2]> = (0..3)
        .rev()
        .flat_map(|c| (0..3).map(move |r| [c, r]))
        .collect();
    columns.swap(0, 4);
    let mut lost_in_all = 0;
    for (name, order) in [
        ("rows", forward),
        ("rows back", backward),
        ("columns", columns),
    ] {
        let tiles = Tiles::new(SIDE).unwrap();
        // One hold a tile (a post in its middle, a unit round it), in the order given.
        let holds: Vec<Hold> = order
            .iter()
            .map(|at| {
                let mid = Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, 0.0) * SIDE as f32;
                tiles.hold(&land(), mid, 1.0)
            })
            .collect();
        let st = tiles.stats();
        let dropped = tiles.drop_idle(0, 0);
        let lost: Vec<[i32; 2]> = holds
            .iter()
            .flat_map(Hold::tiles)
            .filter(|at| tiles.held(*at).is_none())
            .collect();
        println!(
            "{name}: {} built, {} of them again for an entry; drop_idle dropped {dropped}; \
             held by a post and gone from the store: {lost:?}",
            st.built, st.rebuilt
        );
        lost_in_all += lost.len();
    }
    assert_eq!(lost_in_all, 0, "tiles their posts hold were dropped");
}

/// What a hold keeps is not counted against the bytes kept unheld (review RV6, 6): with the
/// held tiles alone past the line, a tile nobody holds is still kept its `keep` renewals,
/// and dropped once it is past them.
#[test]
fn held_tiles_do_not_count_against_the_unheld_kept() {
    let tiles = Tiles::new(SIDE).unwrap();
    let mid = |at: [i32; 2]| Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, 0.0) * SIDE as f32;
    let posts: Vec<Hold> = [[0, 0], [1, 0], [2, 0]]
        .into_iter()
        .map(|at| tiles.hold(&land(), mid(at), 1.0))
        .collect();
    let body = tiles.hold(&land(), mid([1, 2]), 1.0);
    let (_, held_bytes) = tiles.in_use();
    let one = tiles.held([1, 2]).expect("the body's tile").bytes();
    drop(body);
    // The line: less than the posts' tiles hold, more than the one tile nobody holds.
    let line = one + 1;
    assert!(held_bytes > line, "the posts alone are past the line");
    for renewal in 1..=3 {
        tiles.drop_idle(3, line);
        assert!(tiles.held([1, 2]).is_some(), "dropped at renewal {renewal}");
    }
    tiles.drop_idle(3, line);
    assert!(tiles.held([1, 2]).is_none(), "kept past its renewals");
    assert!(
        posts
            .iter()
            .flat_map(Hold::tiles)
            .all(|at| tiles.held(at).is_some())
    );
}

/// Every node a walk reaches from `from` by the links.
fn region(nav: &TiledNav, from: Node) -> std::collections::HashSet<Node> {
    let mut seen = nav.seen();
    let mut out: std::collections::HashSet<Node> = [from].into();
    let mut queue = vec![from];
    while let Some(n) = queue.pop() {
        for d in 0..8 {
            if let Some((m, _)) = seen.next(n, d)
                && out.insert(m)
            {
                queue.push(m);
            }
        }
    }
    out
}

/// A search from the hills to the plateau in the north-west (its cliff too steep to stand on,
/// no way up it) finds no way after looking at each node it reaches about once, at a land's
/// cost of an edge or without, and on a land whose every step is a road's (half its length, the
/// estimate at half) or with none: its estimate never drops by more than a step costs
/// (COMPANIONS.md 7, 2026-12-27). With the height added to the distance across, as before,
/// the first of these looked at 8,880 nodes of the 8,675 it could reach (8,874 on the land of
/// roads), and on the valley's hills the way from the Gateway to the church gave up after
/// 60,000,000.
#[test]
fn a_search_that_finds_no_way_on_the_hills_looks_at_each_node_once() {
    let road = |_: f32, _: f32| true;
    let on = |x: f32, y: f32| Vec3::new(x, y, ground_of(x, y).unwrap() + STAND);
    for roads in [None, Some(&road as &dyn Fn(f32, f32) -> bool)] {
        // (A tile marks its road nodes when it is built: a store of its own for each land.)
        let tiles = Tiles::new(SIDE).unwrap();
        for edges in [0.0, EDGE_COST] {
            let nav = TiledNav {
                tiles: &tiles,
                land: Land { roads, ..land() },
                edges,
            };
            for (low, high) in [
                ((2000.0, 1900.0), (300.0, 2800.0)),
                ((2900.0, 200.0), (200.0, 3000.0)),
                ((100.0, 100.0), (500.0, 2700.0)),
            ] {
                let a = nav.nearest(on(low.0, low.1)).unwrap();
                let b = nav.nearest(on(high.0, high.1)).unwrap();
                assert_eq!(
                    nav.seen().is_road(a),
                    roads.is_some(),
                    "a road under the way"
                );
                let reached = region(&nav, a).len();
                let (found, looked) = nav.search_counted(a, b, 10 * reached);
                assert_eq!(found, Search::NoWay, "{low:?} to {high:?}");
                println!(
                    "roads {} edges {edges}: {looked} of {reached}",
                    roads.is_some()
                );
                // (A few more than the region: two ways of one length summed in another order
                // differ by more than the search's thousandth of a unit.)
                assert!(
                    looked <= reached + reached / 100,
                    "{low:?} to {high:?}, roads {}, edges {edges}: {looked} looked at, {reached} \
                     reached",
                    roads.is_some()
                );
            }
        }
    }
}

/// Whether two stores are the same: the same tiles held, each to the byte, the same entries
/// (by tile, in their order, to the bit) and the same counts.
fn same_store(a: &Tiles, b: &Tiles) -> Result<(), String> {
    let (sa, sb) = (a.state(), b.state());
    let keys = |s: &State| {
        let mut k: Vec<[i32; 2]> = s.held.keys().copied().collect();
        k.sort();
        k
    };
    if keys(&sa) != keys(&sb) {
        return Err(format!("held {:?} and {:?}", keys(&sa), keys(&sb)));
    }
    for k in keys(&sa) {
        if !sa.held[&k].identical(&sb.held[&k]) {
            return Err(format!("the tile at {k:?} differs"));
        }
    }
    let entries = |s: &State| {
        let mut e: Vec<([i32; 2], Vec<[u32; 3]>)> = s
            .entries
            .iter()
            .filter(|(_, e)| !e.is_empty())
            .map(|(k, e)| {
                (
                    *k,
                    e.iter().map(|p| p.to_array().map(f32::to_bits)).collect(),
                )
            })
            .collect();
        e.sort_by_key(|x| x.0);
        e
    };
    if entries(&sa) != entries(&sb) {
        return Err("the entries differ".into());
    }
    if sa.stats != sb.stats {
        return Err(format!("counts {:?} and {:?}", sa.stats, sb.stats));
    }
    Ok(())
}

/// A build as a job (docs/WORLD.md 7, "As built: tiles built off the tick's thread") puts into
/// its store what `Tiles::get` puts, to the byte: on the tests' land in the three orders above
/// (the last builds the platform's eastern tile before its stairs, and again for its entries),
/// one job a tile, and one job for all nine run on another thread.
#[test]
fn tiles_built_as_jobs_are_the_tiles_get_builds_to_the_byte() {
    fn send<T: Send>() {}
    send::<TileJob>();
    send::<TileBuilt>();
    let forward = row_by_row();
    let mut backward = forward.clone();
    backward.reverse();
    let mut columns: Vec<[i32; 2]> = (0..3)
        .rev()
        .flat_map(|c| (0..3).map(move |r| [c, r]))
        .collect();
    columns.swap(0, 4);
    let mut rebuilt = 0;
    for order in [forward, backward, columns] {
        let inline = built(&order);
        let each = Tiles::new(SIDE).unwrap();
        for &at in &order {
            each.take(each.job(vec![at]).run(&land()));
        }
        let all = Tiles::new(SIDE).unwrap();
        let job = all.job(order.clone());
        let done = std::thread::spawn(move || job.run(&land()))
            .join()
            .expect("the job");
        assert_eq!(done.built().0, inline.stats().built);
        all.take(done);
        same_store(&inline, &each).unwrap_or_else(|e| panic!("{order:?}, a job a tile: {e}"));
        same_store(&inline, &all).unwrap_or_else(|e| panic!("{order:?}, one job: {e}"));
        // A tile asked again is held: its job builds nothing.
        let again = all.job(vec![order[0]]).run(&land());
        assert_eq!(again.built(), (0, 0));
        println!("{order:?}: {:?}", inline.stats());
        rebuilt += inline.stats().rebuilt;
    }
    assert!(rebuilt > 0, "an order built a held tile again for an entry");
}

/// The same on the first build (`GM_LAND`, `gm-tools land build first --out DIR`): Monastery
/// Valley's tiles (those whose middle is in its zone), row by row, seeded at the valley's
/// posts, one job a tile against `Tiles::get`, to the byte (`GM_TILES` keeps the first so
/// many). A tile of the land takes a fifth of a second: run in a release build.
#[test]
#[ignore = "a measurement: needs the first build in GM_LAND; run in a release build"]
fn the_valley_s_tiles_built_as_jobs_are_get_s_to_the_byte() {
    let dir = std::env::var("GM_LAND").expect("GM_LAND names the first build's directory");
    let found = gm_land::LandDir::open(std::path::Path::new(&dir)).expect("the land");
    let side = found.manifest.side;
    let world = found.world().expect("its world");
    let valley = world
        .zones()
        .iter()
        .position(|z| z.key == "monastery_valley")
        .expect("Monastery Valley's zone");
    let s = side as f32;
    let mut asks: Vec<[i32; 2]> = world
        .ground()
        .tiles()
        .iter()
        .map(|t| t.at())
        .filter(|at| {
            let (x, y) = ((at[0] as f32 + 0.5) * s, (at[1] as f32 + 0.5) * s);
            world.zone_at(x, y).is_some_and(|z| z.zone == valley)
        })
        .collect();
    asks.sort_by_key(|at| [at[1], at[0]]);
    if let Some(n) = std::env::var("GM_TILES").ok().and_then(|v| v.parse().ok()) {
        asks.truncate(n);
    }
    let places: Vec<Vec3> = gm_bsp::creature_posts_in(world.places())
        .into_iter()
        .map(|p| p.origin)
        .collect();
    let ground = |x: f32, y: f32| world.ground_at(x, y).map(|g| g.height);
    let land = Land {
        world: &world,
        ground: &ground,
        places: &places,
        roads: None,
    };
    let started = std::time::Instant::now();
    let inline = Tiles::new(side).unwrap();
    for &at in &asks {
        inline.get(&land, at);
    }
    let inline_s = started.elapsed().as_secs_f64();
    let started = std::time::Instant::now();
    let jobs = Tiles::new(side).unwrap();
    for &at in &asks {
        jobs.take(jobs.job(vec![at]).run(&land));
    }
    let jobs_s = started.elapsed().as_secs_f64();
    println!(
        "{} tiles of the valley ({} posts): inline {inline_s:.1} s, as jobs {jobs_s:.1} s; {:?}",
        asks.len(),
        places.len(),
        inline.stats()
    );
    same_store(&inline, &jobs).unwrap_or_else(|e| panic!("{e}"));
}
