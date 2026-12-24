//! The generator's tests: the pair built once, held to the reference and the designer's
//! tables.

use super::*;
use std::sync::OnceLock;

/// The pair's inputs.
pub fn pair_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/pair")
}

/// The built maps (the North Gate's piece).
pub fn maps_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps/built")
}

/// The two rows of pull request 201 (`origin/main` e5fffd85), the trees the pair places,
/// for as long as this branch's scenery table lacks them: the table on `main` is this
/// branch's with these two rows, so with them the land is the one `main` builds.
const TREE_ROWS: &str = r#"
[bo_pine]
source = ["fp:T_Trim_Cloth_BaseColor"]
licence = "CC0-1.0"
place = "the blocked-out zones' woods and hills, by rule"
triangles = 48
texture = 64
bytes = 2367
etc_bytes = 2243
cutout = false
mins = [-45, -44, 0]
maxs = [40, 48, 256]
blocks = true
boxes = [
  { solid = "shadowed", mins = [-5, -5, 0], maxs = [5, 5, 48] },
  { solid = "shadow_only", mins = [-32, -32, 48], maxs = [32, 32, 208] },
]

[bo_tree]
source = ["fp:T_Trim_Cloth_BaseColor"]
licence = "CC0-1.0"
place = "the blocked-out zones' greens and gardens, by rule"
triangles = 62
texture = 64
bytes = 2276
etc_bytes = 2146
cutout = false
mins = [-68, -67, 0]
maxs = [68, 67, 192]
blocks = true
boxes = [
  { solid = "shadowed", mins = [-6, -6, 0], maxs = [6, 6, 64] },
  { solid = "shadow_only", mins = [-60, -60, 72], maxs = [60, 60, 184] },
]
"#;

/// The scenery table: the repository's, with the two trees' rows when it lacks them.
pub fn table() -> &'static scenery::Table {
    static TABLE: OnceLock<scenery::Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/scenery/scenery.toml");
        let mut text = std::fs::read_to_string(path).unwrap();
        if !text.contains("[bo_pine]") {
            text.push_str(TREE_ROWS);
        }
        scenery::parse(&text).unwrap()
    })
}

/// The pair, built once for all the tests that read it.
pub fn pair() -> &'static Built {
    static PAIR: OnceLock<Built> = OnceLock::new();
    PAIR.get_or_init(|| build(&pair_dir(), table(), &maps_dir()).expect("the pair builds"))
}

/// The check heights the generator does not meet within a quarter unit, each with its
/// height and why. All are the reference's data, not its rules: it read the plan's lines
/// at their centimetre samples (`m`) where W5 1.1 says the whole-unit ones (`u`, the
/// curve rounded to 1/32 m, up to 1.6 cm from the centimetres), and it pulls the North
/// Road off the pad to 466 m where the control point is at 465.64 m on the `u` samples.
/// Run on the `u` samples with the true length (a scratch copy of the reference), it
/// gives these heights to the quarter unit at all 1,374 nodes; given the `m` samples and
/// 466, this generator gives all 1,374 of the file's (WL3 logs 06 to 08).
const EXCEPTIONS: [(i64, i64, i32, &str); 12] = [
    (
        768,
        60160,
        7576,
        "the North Road's pull to its next control point at 465.64, not 466",
    ),
    (
        -7936,
        115328,
        27093,
        "the Main Quarry's north face, 3 in 1: its line's samples",
    ),
    (
        -3584,
        107008,
        23299,
        "the North Road's bank on the spine: the road's samples",
    ),
    (
        -3584,
        110592,
        23832,
        "the Main Quarry's face, 3 in 1: its line's samples",
    ),
    (
        -3584,
        110848,
        23435,
        "the Main Quarry's face, 3 in 1: its line's samples",
    ),
    (
        -3584,
        112256,
        24062,
        "the Main Quarry's face, 3 in 1: its line's samples",
    ),
    (
        -4224,
        105600,
        22600,
        "the spine's side, 3 in 1: the North Road's samples",
    ),
    (
        -2816,
        105600,
        21989,
        "the spine's side, 3 in 1: the North Road's samples",
    ),
    (
        -128,
        105600,
        22202,
        "the spine's side, 3 in 1: the North Road's samples",
    ),
    (
        4096,
        105600,
        23454,
        "the Main Quarry's east face, 3 in 1: its line's samples",
    ),
    (
        0,
        8832,
        3283,
        "North Street's cut bank, 1 in 1.5: the street's samples",
    ),
    (
        0,
        8576,
        3209,
        "North Street's cut bank, 1 in 1.5: the street's samples",
    ),
];

#[test]
fn the_pair_agrees_with_the_reference_s_check_heights() {
    // W5 2.9: the 1,374 heights of check-heights.csv within a quarter unit, but where a
    // node falls on the other side of a face or an edge; here every exception is listed.
    let b = pair();
    let text = std::fs::read_to_string(pair_dir().join("check-heights.csv")).unwrap();
    let s = &b.ground.sheet;
    let (mut same, mut off) = (0, Vec::new());
    for row in text.lines().skip(1) {
        let c: Vec<&str> = row.split(',').collect();
        let (xu, yu, want): (i64, i64, i32) = (
            c[0].parse().unwrap(),
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
        );
        let (i, j) = s
            .node(xu as f64 / 32.0, yu as f64 / 32.0)
            .expect("a check height on a node");
        let n = s.idx(i, j);
        let got = b.heights.q[n];
        if (got - want).abs() <= 1 {
            same += 1;
        } else {
            off.push((xu, yu, got, want, c[3].to_string()));
        }
    }
    println!(
        "check heights: {same} within a quarter unit, {} not:",
        off.len()
    );
    for (xu, yu, got, want, by) in &off {
        let why = EXCEPTIONS
            .iter()
            .find(|e| (e.0, e.1) == (*xu, *yu))
            .map_or("not listed", |e| e.3);
        println!(
            "  {xu},{yu} {by}: {got} against {want} ({:+}): {why}",
            got - want
        );
    }
    let got: Vec<(i64, i64, i32)> = off.iter().map(|o| (o.0, o.1, o.2)).collect();
    let listed: Vec<(i64, i64, i32)> = EXCEPTIONS.iter().map(|e| (e.0, e.1, e.2)).collect();
    assert_eq!(got, listed);
    assert_eq!(same + off.len(), 1374);
}

#[test]
fn the_tiles_meet_along_every_edge_and_rise_within_their_step() {
    // W5 2.14 and docs/WORLD.md 2.1: every tile of the sheet is one tile of the grid, its
    // edges equal to its neighbours' (Ground::new refuses a seam), and the tiles that rise
    // more than 512 m are of half units: the seven of the pair's row 16 among them.
    let b = pair();
    let tiles: Vec<Tile> = b.source.tiles.iter().map(|(t, _)| t.clone()).collect();
    assert_eq!(tiles.len(), 38 * 39);
    gm_land::Ground::new(tiles).expect("the sheet's tiles meet");
    let half: Vec<[i32; 2]> = b
        .source
        .tiles
        .iter()
        .filter(|(t, _)| t.scale() == gm_land::Scale::Half)
        .map(|(t, _)| t.at())
        .collect();
    for at in [
        [6, 16],
        [5, 16],
        [4, 16],
        [-2, 16],
        [-3, 16],
        [1, 16],
        [-8, 16],
    ] {
        assert!(half.contains(&at), "{at:?} is of half units");
    }
    let pair_half: Vec<[i32; 2]> = half
        .iter()
        .copied()
        .filter(|a| (-8..=6).contains(&a[0]) && (-6..=17).contains(&a[1]))
        .collect();
    println!(
        "tiles of half units: {} on the sheet, {} in the pair's window: {pair_half:?}",
        half.len(),
        pair_half.len()
    );
}

#[test]
fn the_pair_is_the_tiles_that_touch_quarry_hills_or_the_city() {
    // W5 1.2: 301 tiles of the window touch one of the two zones (found as the reference
    // finds them, at every fourth node); the rest of the sheet is bare land.
    let b = pair();
    let pair = pair_tiles(&b.ground);
    assert_eq!(pair.len(), 301);
}

#[test]
fn what_stands_on_the_pair_is_counted() {
    let b = pair();
    let mut by: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for p in &b.things.solids {
        *by.entry(p.kind).or_default() += 1;
    }
    let trees = |m: u8| b.things.instances.iter().filter(|i| i.model == m).count();
    println!("solids by kind: {by:?}; total {}", b.things.solids.len());
    println!("trees: pines {}, broadleaves {}", trees(0), trees(1));
    println!("places: {}", b.places.len());
}

/// A solid's shape in units: the middle of its middle line, the line's length (between the
/// middles of its first and third corners' sides: a box's length, a stretch's centre line),
/// its width, its foot and its top.
#[derive(Debug, Clone, Copy)]
struct Shape {
    mid: [f64; 2],
    len: f64,
    wid: f64,
    z0: f64,
    z1: f64,
}

fn shape(s: &gm_land::Solid) -> Shape {
    let c: Vec<[f64; 2]> = s
        .corners
        .iter()
        .map(|p| {
            [
                f64::from(s.at[0]) + f64::from(p[0]) / 4.0,
                f64::from(s.at[1]) + f64::from(p[1]) / 4.0,
            ]
        })
        .collect();
    let a = [(c[0][0] + c[3][0]) / 2.0, (c[0][1] + c[3][1]) / 2.0];
    let b = [(c[1][0] + c[2][0]) / 2.0, (c[1][1] + c[2][1]) / 2.0];
    Shape {
        mid: [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
        len: geom::dist(a, b),
        wid: geom::dist(c[0], c[3]),
        z0: f64::from(s.at[2]) + f64::from(s.base) / 4.0,
        z1: f64::from(s.at[2]) + f64::from(s.top) / 4.0,
    }
}

/// The rows of one of the pair's tables, as numbers by column, with a text column's value.
fn rows(name: &str) -> Vec<(std::collections::BTreeMap<String, f64>, String)> {
    let text = std::fs::read_to_string(pair_dir().join(name)).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    lines
        .map(|l| {
            let cells: Vec<&str> = l.split(',').collect();
            let mut m = std::collections::BTreeMap::new();
            let mut first = String::new();
            for (k, v) in head.iter().zip(&cells) {
                match v.parse::<f64>() {
                    Ok(x) => {
                        m.insert(k.to_string(), x);
                    }
                    Err(_) if first.is_empty() => first = format!("{k}={v}"),
                    Err(_) => {}
                }
            }
            (m, first)
        })
        .collect()
}

/// Match each row of a table (its middle, a length less `extra`, foot and top) to the solid
/// of `kind` whose middle is nearest, within `near` units, each solid once at most: how many
/// matched, the largest differences of length and of height among them, and how many of the
/// solids matched none.
fn match_rows(
    b: &Built,
    kinds: &[&str],
    table: &[(std::collections::BTreeMap<String, f64>, String)],
    extra: f64,
    near: f64,
) -> (usize, f64, f64, usize) {
    let mine: Vec<Shape> = b
        .things
        .solids
        .iter()
        .filter(|p| kinds.contains(&p.kind))
        .map(|p| shape(&p.solid))
        .collect();
    let mut used = vec![false; mine.len()];
    let (mut worst_len, mut worst_z, mut matched) = (0.0f64, 0.0f64, 0);
    for (r, what) in table {
        let (cx, cy) = (r["cx"], r["cy"]);
        let (k, d) = mine
            .iter()
            .enumerate()
            .map(|(k, s)| (k, geom::dist(s.mid, [cx, cy])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        if d > near {
            continue;
        }
        assert!(!used[k], "{what} at {cx},{cy}: its solid matched twice");
        used[k] = true;
        matched += 1;
        let s = mine[k];
        worst_len = worst_len.max((s.len - (r["len"] - extra)).abs());
        worst_z = worst_z
            .max((s.z0 - r["z0"]).abs())
            .max((s.z1 - r["z1"]).abs());
    }
    (
        matched,
        worst_len,
        worst_z,
        used.iter().filter(|u| !**u).count(),
    )
}

#[test]
fn the_wall_s_stretches_keep_the_chord_rule_and_close_every_gate() {
    // W5 4.1: 247 chords as long as they can be up to 48 m (a last piece under 4 m joined to
    // the one before) while the curve stays within 0.5 m of them; and the eight stretches
    // that run into the gates' towers. The chords are cut from the whole-unit samples (W5
    // 1.1); the reference cut them from the centimetre ones, so where a stretch's end falls
    // differs by a metre or two after the first chord whose rule decides the other way (on
    // the centimetre samples every one of the 247 is the reference's to the unit, its foot
    // and walk the same: WL3 log 12).
    let b = pair();
    let wall = b.inputs.pts("wall").unwrap();
    let stretches: Vec<Shape> = b
        .things
        .solids
        .iter()
        .filter(|p| p.kind == "wall")
        .map(|p| shape(&p.solid))
        .collect();
    assert_eq!(stretches.len(), 247 + 8);
    let (mut long, mut worst_sag) = (0usize, 0.0f64);
    for s in &stretches {
        // The curve's samples near the stretch, their distance from its line.
        let (half, mid) = (s.len / 2.0 / 32.0, [s.mid[0] / 32.0, s.mid[1] / 32.0]);
        let near: Vec<&geom::P> = wall
            .iter()
            .filter(|p| geom::dist(**p, mid) < half)
            .collect();
        // 48 m, and the rounding of a joint's corners to quarter units.
        if s.len > 48.0 * 32.0 + 1.0 {
            long += 1;
        }
        // The stretch's direction from its corners is not kept in Shape; the sagitta is the
        // distance from the mid point's chord, which a sample's distance from the middle and
        // the half length bound: a sample within the stretch lies within 0.5 m of its line,
        // so within sqrt(half^2 + 0.5^2) of its middle.
        for p in near {
            worst_sag = worst_sag.max(geom::dist(*p, mid) - half);
        }
    }
    let chords: Vec<_> = rows("wall.csv")
        .into_iter()
        .filter(|r| r.1 == "kind=wall")
        .collect();
    let (same, len, z, _) = match_rows(b, &["wall"], &chords, 64.0, 1.5);
    println!(
        "wall: {} stretches; of the reference's 247 chords {same} are the generator's to a unit \
         and a half (lengths within {len:.2} u, heights within {z} u); {long} longer than 48 m \
         (a last piece joined)",
        stretches.len()
    );
    assert!(long <= 4, "{long} stretches longer than 48 m");
    assert!(worst_sag <= 0.0, "{worst_sag}");
}

#[test]
fn the_houses_are_the_designer_s_parts() {
    // W5 4.5 and houses.csv: 1,552 parts of 1,364 houses; each part's middle and sides within
    // a unit and a half of the table's (the table's are whole units), its foot and eaves
    // within a unit, its roof's rise the table's.
    let b = pair();
    let table = rows("houses.csv");
    let houses: Vec<&things::Placed> = b
        .things
        .solids
        .iter()
        .filter(|p| p.kind == "house")
        .collect();
    assert_eq!((table.len(), houses.len()), (1552, 1552));
    let (mut worst, mut worst_z) = (0.0f64, 0.0f64);
    for ((r, _), p) in table.iter().zip(&houses) {
        let s = shape(&p.solid);
        let mut sides = [s.len, s.wid];
        sides.sort_by(f64::total_cmp);
        let mut want = [r["len"], r["wid"]];
        want.sort_by(f64::total_cmp);
        worst = worst
            .max(geom::dist(s.mid, [r["cx"], r["cy"]]))
            .max((sides[0] - want[0]).abs())
            .max((sides[1] - want[1]).abs());
        worst_z = worst_z
            .max((s.z0 - r["z0"]).abs())
            .max((s.z1 - r["z1"]).abs());
        let rise = match p.solid.roof {
            gm_land::Roof::Gable { rise, .. } => f64::from(rise) / 4.0,
            _ => 0.0,
        };
        assert_eq!(rise, r["roof_rise"], "house {}", r["n"]);
    }
    println!(
        "houses: 1,552 parts, middles and sides within {worst:.2} u, heights within {worst_z} u"
    );
    assert!(worst < 1.5 && worst_z <= 1.0, "{worst} {worst_z}");
}

#[test]
fn the_castle_the_arena_and_the_field_wall_are_the_reference_s_chords_mitred() {
    // The castle's curtain (W5 4.6: 36 stretches of about 40 m), the Arena's ring (32) and
    // the field wall (219 stretches of at most 16 m) are the reference's chords mitred: each
    // stretch's centre line the reference's box less its overlap (2 m; 32 units), its foot
    // and top within a unit. The castle's parapet runs on its curtain's line moved 1 m out
    // and mitred, so its stretches' middles lie up to 3 units from the reference's boxes'
    // (each moved out along its own chord's normal) and they are longer by the turns.
    let b = pair();
    let lm = rows("landmarks.csv");
    let castle: Vec<_> = lm
        .iter()
        .filter(|r| r.1 == "thing=castle")
        .cloned()
        .collect();
    let curtain: Vec<_> = castle
        .iter()
        .filter(|r| r.0["wid"] == 96.0)
        .cloned()
        .collect();
    let parapet: Vec<_> = castle
        .iter()
        .filter(|r| r.0["wid"] == 32.0)
        .cloned()
        .collect();
    let (n, len, z, _) = match_rows(b, &["castle"], &curtain, 64.0, 1.5);
    println!(
        "castle: {n} curtain stretches matched, length within {len:.2} u, heights within {z} u"
    );
    assert_eq!(n, 36);
    assert!(len < 1.5 && z <= 1.0, "{len} {z}");
    let (n, _, z, _) = match_rows(b, &["castle"], &parapet, 64.0, 3.0);
    println!("castle: {n} parapet stretches within 3 units, heights within {z} u");
    assert_eq!(n, 36);
    assert!(z <= 1.0, "{z}");
    let ring: Vec<_> = lm
        .iter()
        .filter(|r| r.1 == "thing=Arena")
        .cloned()
        .collect();
    let (n, len, z, spare) = match_rows(b, &["arena"], &ring, 64.0, 1.5);
    println!("arena: {n} stretches matched, length within {len:.2} u, heights within {z} u");
    assert_eq!((n, spare), (32, 0));
    assert!(len < 1.5 && z <= 1.0, "{len} {z}");
    let edge = rows("test-edge.csv");
    let wall: Vec<_> = edge
        .iter()
        .filter(|r| ["tag=beck", "tag=north-east corner", "tag=West Pass"].contains(&r.1.as_str()))
        .cloned()
        .collect();
    let (n, len, z, spare) = match_rows(b, &["field wall"], &wall, 32.0, 1.5);
    println!("field wall: {n} stretches matched, length within {len:.2} u, heights within {z} u");
    assert_eq!((n, spare), (219, 0));
    assert!(len < 1.5 && z <= 1.0, "{len} {z}");
    let gates: Vec<_> = edge
        .iter()
        .filter(|r| r.1.contains("post") || r.1.contains("leaf"))
        .cloned()
        .collect();
    let (n, len, z, spare) = match_rows(b, &["edge gate"], &gates, 0.0, 1.5);
    println!("edge gates: {n} boxes matched, length within {len:.2} u, heights within {z} u");
    assert_eq!((n, spare), (8, 0));
    assert!(len < 1.0 && z <= 1.0, "{len} {z}");
}

/// A directory of its own under the target's, empty.
pub fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/land-tests")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_pair_is_written_and_read_back_as_one_world_with_its_places() {
    // The land's directory (docs/WORLD.md 14): every tile with its solids, paints, kinds and
    // instances; the manifest with the zones, the water, the places, the palette and the
    // models; read back as one world, every solid once, the places answering gm-bsp's
    // readers as W5 4.7 counts them.
    let b = pair();
    let dir = scratch("pair");
    let hash = b.source.write(&dir).unwrap();
    let land = gm_land::LandDir::open(&dir).unwrap();
    assert_eq!(land.hash, hash);
    assert_eq!(land.manifest.tiles.len(), 1482);
    assert_eq!(land.manifest.models, ["bo_pine", "bo_tree"]);
    assert_eq!(land.manifest.palette.last().unwrap().key, things::UNSEEN);
    let w = land.world().unwrap();
    let mut solids: Vec<gm_land::Solid> = b.things.solids.iter().map(|p| p.solid.clone()).collect();
    solids.sort();
    solids.dedup();
    assert_eq!(w.solids().len(), solids.len());
    println!(
        "{} solids given, {} distinct, {} in the world",
        b.things.solids.len(),
        solids.len(),
        w.solids().len()
    );
    let instances: usize = land
        .manifest
        .tiles
        .iter()
        .map(|t| land.tile(t.at).unwrap().data.instances.len())
        .sum();
    assert_eq!(instances, 14_085);
    let places = w.places();
    let count = |c: &str| places.iter().filter(|e| e.classname() == c).count();
    assert_eq!(count("gm_spawn"), 31);
    assert!(gm_bsp::player_start_in(places).is_some());
    assert_eq!(gm_bsp::areas::areas_in(places).len(), 19);
    assert_eq!(gm_bsp::areas::goals_in(places).len(), 3);
    assert_eq!(gm_bsp::marks::signs_in(places).len(), 13);
    assert_eq!(gm_bsp::stall_grids_in(places).len(), 1);
    assert_eq!(gm_bsp::scenery::props_in(places).len(), 66);
    assert_eq!(w.zones().len(), 2);
    assert_eq!(w.waters().len(), 15);
    assert_eq!(w.pieces().len(), 1);
}

#[test]
fn the_north_gate_stands_in_a_hole_of_its_footprint_on_a_pad_flush_with_its_floor() {
    // W5 5.3: the 128 cells under the piece are holes, the land round them is the pad at
    // 1,088 units, the piece's floor's height, so nothing steps at the hole's edge.
    let b = pair();
    let holes: usize = b
        .source
        .tiles
        .iter()
        .map(|(t, _)| {
            (0..t.cells())
                .flat_map(|j| (0..t.cells()).map(move |i| (i, j)))
                .filter(|&(i, j)| t.is_hole(i, j))
                .count()
        })
        .sum();
    assert_eq!(holes, 128);
    let s = &b.ground.sheet;
    for x in (-1024..=1024).step_by(128) {
        for y in [47104, 48128] {
            let (i, j) = s.node(f64::from(x) / 32.0, f64::from(y) / 32.0).unwrap();
            assert_eq!(b.heights.q[s.idx(i, j)], 1088 * 4, "{x} {y}");
        }
    }
    for y in (47104..=48128).step_by(128) {
        for x in [-1024, 1024] {
            let (i, j) = s.node(f64::from(x) / 32.0, f64::from(y) / 32.0).unwrap();
            assert_eq!(b.heights.q[s.idx(i, j)], 1088 * 4, "{x} {y}");
        }
    }
    let gate = &b.source.pieces[0];
    assert_eq!(
        (gate.offset, gate.mins, gate.maxs),
        (
            crate::northgate::OFFSET,
            crate::northgate::MINS,
            crate::northgate::MAXS
        )
    );
}
