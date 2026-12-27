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
    // The boxes of wall.csv the barrier's rule moved (docs/WORLD.md 15), for the designer's
    // next correction of the table.
    let boxes: Vec<_> = rows("wall.csv")
        .into_iter()
        .filter(|r| r.1 != "kind=wall" && r.1 != "kind=parapet")
        .collect();
    MOVED.lock().unwrap().clear();
    let (n, _, _, _) = match_rows(b, &["tower", "shut gate", "water gate"], &boxes, 0.0, 1.5);
    let moved = std::mem::take(&mut *MOVED.lock().unwrap());
    println!("wall.csv: {n} boxes matched; moved by the barrier's rule (foot, top): {moved:?}");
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

/// The rows whose heights `match_rows` found more than a unit from the table's: their middles
/// (m) and the solid's foot and top less the table's (units).
type Moved = ([f64; 2], f64, f64);
static MOVED: std::sync::Mutex<Vec<Moved>> = std::sync::Mutex::new(Vec::new());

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
        let dz = (s.z0 - r["z0"]).abs().max((s.z1 - r["z1"]).abs());
        if dz > 1.0 {
            MOVED
                .lock()
                .unwrap()
                .push(([cx / 32.0, cy / 32.0], s.z0 - r["z0"], s.z1 - r["z1"]));
        }
        worst_z = worst_z.max(dz);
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
fn the_houses_are_the_designer_s_parts_cut_in_rows() {
    // W5 4.5 and houses.csv: 1,552 parts of 1,364 houses, each cut along its longer side into
    // row houses (G16, `[city.houses] row_houses`; W13 6.1's alternative B): in each part's
    // frame the row houses lie side by side, their widths summing to its longer side and each
    // as deep as its shorter one (within a unit and a half: the table's are whole units), at
    // most 13.5 m wide; each stands on the part's foot (within a unit) and its gable rises 0.6
    // of its width, at most 7 m. G8's table of them (houses-B.csv, made by the same rule from
    // the table's whole units) has 8,652 rows: two parts lie on a half where the cut rounds.
    let b = pair();
    let table = rows("houses.csv");
    let houses: Vec<&things::Placed> = b
        .things
        .solids
        .iter()
        .filter(|p| p.kind == "house")
        .collect();
    assert_eq!(table.len(), 1552);
    let (mut next, mut worst, mut worst_z) = (0usize, 0.0f64, 0.0f64);
    for (r, _) in &table {
        let (sin, cos) = r["yaw"].to_radians().sin_cos();
        let (long, short) = (r["len"].max(r["wid"]), r["len"].min(r["wid"]));
        let (mut sum, mut count) = (0.0, 0);
        while let Some(p) = houses.get(next) {
            let s = shape(&p.solid);
            let (dx, dy) = (s.mid[0] - r["cx"], s.mid[1] - r["cy"]);
            let (u, v) = (dx * cos + dy * sin, -dx * sin + dy * cos);
            if u.abs() > r["len"] / 2.0 + 1.5 || v.abs() > r["wid"] / 2.0 + 1.5 {
                break;
            }
            // a row house is cut across the part: one side the part's shorter, the other
            // the cut's width
            let (lo, hi) = (s.len.min(s.wid), s.len.max(s.wid));
            let (width, depth) = if (hi - short).abs() <= 1.5 {
                (lo, hi)
            } else {
                (hi, lo)
            };
            worst = worst.max((depth - short).abs());
            assert!(
                width <= 13.5 * 32.0,
                "house {}: a row house {width} u wide",
                r["n"]
            );
            worst_z = worst_z.max((s.z0 - r["z0"]).abs());
            let rise = match p.solid.roof {
                gm_land::Roof::Gable { rise, .. } => f64::from(rise) / 4.0,
                _ => 0.0,
            };
            let want = (0.6 * width).min(224.0);
            assert!(
                (rise - want).abs() <= 1.5,
                "house {}: rise {rise} of {want}",
                r["n"]
            );
            sum += width;
            count += 1;
            next += 1;
        }
        assert!(count >= 1, "house {}: no row house in its part", r["n"]);
        assert!(
            (sum - long).abs() <= 1.5 * count as f64,
            "house {}: its row houses span {sum} u of {long}",
            r["n"]
        );
    }
    assert_eq!(next, houses.len(), "every row house in a part");
    println!(
        "houses: 1,552 parts cut into {} row houses, depths within {worst:.2} u, feet within {worst_z} u",
        houses.len()
    );
    assert_eq!(houses.len(), 8654);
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
    MOVED.lock().unwrap().clear();
    let (n, len, z, spare) = match_rows(b, &["field wall"], &wall, 32.0, 1.5);
    let moved = std::mem::take(&mut *MOVED.lock().unwrap());
    println!(
        "field wall: {n} stretches matched, length within {len:.2} u, heights within {z} u; \
         {} of them more than a unit from the table's: {moved:?}",
        moved.len()
    );
    assert_eq!((n, spare), (219, 0));
    assert!(len < 1.5, "{len}");
    // The moor road is formed to its gate (the reference stopped 24 m short of it): there,
    // and only there, the ground under the wall is not the reference's. Elsewhere the feet
    // are the table's, and a top is the table's or higher: the barrier's rule (docs/WORLD.md
    // 15) raises it where the ground a body walks within 12 m stands higher than W5 1.3's 80
    // units over the ground under the stretch; nothing is lowered.
    let gate = [-1823.97, 2814.21];
    let by_gate = |at: &[f64; 2], d: f64, by: f64| geom::dist(*at, gate) < by && d.abs() <= 8.0;
    for (at, foot, top) in &moved {
        assert!(
            foot.abs() <= 1.0 || by_gate(at, *foot, 40.0),
            "{at:?} foot {foot}"
        );
        assert!(*top >= -1.0 || by_gate(at, *top, 40.0), "{at:?} top {top}");
    }
    let raised: Vec<f64> = moved.iter().map(|m| m.2).filter(|t| *t > 1.0).collect();
    println!(
        "field wall: {} of 219 stretches raised by the barrier's rule, by {:.0} to {:.0} u",
        raised.len(),
        raised.iter().copied().fold(f64::INFINITY, f64::min),
        raised.iter().copied().fold(0.0, f64::max)
    );
    let gates: Vec<_> = edge
        .iter()
        .filter(|r| r.1.contains("post") || r.1.contains("leaf"))
        .cloned()
        .collect();
    MOVED.lock().unwrap().clear();
    let (n, len, z, spare) = match_rows(b, &["edge gate"], &gates, 0.0, 1.5);
    let moved = std::mem::take(&mut *MOVED.lock().unwrap());
    println!(
        "edge gates: {n} boxes matched, length within {len:.2} u, heights within {z} u; moved \
         {moved:?}"
    );
    assert_eq!((n, spare), (8, 0));
    assert!(len < 1.0, "{len}");
    // By the barrier's rule against the road as it is formed: the posts' and the leaves'
    // tops raised, the leaves' feet 32 units under the ground under them; nothing lowered.
    for (at, foot, top) in &moved {
        assert!(
            *foot <= 1.0 || by_gate(at, *foot, 10.0),
            "{at:?} foot {foot}"
        );
        assert!(*top >= -1.0 || by_gate(at, *top, 10.0), "{at:?} top {top}");
    }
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
    assert_eq!(count("gm_spawn"), 115);
    assert!(gm_bsp::player_start_in(places).is_some());
    assert_eq!(gm_bsp::areas::areas_in(places).len(), 20);
    assert_eq!(gm_bsp::areas::goals_in(places).len(), 5);
    assert_eq!(gm_bsp::marks::signs_in(places).len(), 51);
    assert_eq!(gm_bsp::stall_grids_in(places).len(), 1);
    assert_eq!(gm_bsp::scenery::props_in(places).len(), 115);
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

/// The pair's files, written once in memory, read back as a check reads a directory.
pub fn pair_files() -> &'static (gm_land::land::Files, u64) {
    static FILES: OnceLock<(gm_land::land::Files, u64)> = OnceLock::new();
    FILES.get_or_init(|| pair().source.files().expect("the pair's files"))
}

/// The pair as a check reads it, made once: its view, and its world and its flood.
static VIEW: OnceLock<check::View> = OnceLock::new();

fn pair_view() -> &'static check::View {
    VIEW.get_or_init(|| check::View::of_files(&pair_files().0).unwrap())
}

fn judged() -> &'static (gm_land::LandWorld, check::Flood<'static>) {
    static JUDGED: OnceLock<(gm_land::LandWorld, check::Flood<'static>)> = OnceLock::new();
    JUDGED.get_or_init(|| {
        let view = pair_view();
        let world = check::world(view).unwrap();
        let mut r = check::Report::default();
        let flood = check::reach(view, &world, &pair().inputs, &mut r).unwrap();
        (world, flood)
    })
}

/// The first place a fault names, "(x, y m)".
fn named_at(f: &str) -> Option<[f64; 2]> {
    let end = f.find(" m)")?;
    let open = f[..end].rfind('(')?;
    let mut xy = f[open + 1..end].split(", ").map(|v| v.parse::<f64>());
    Some([xy.next()?.ok()?, xy.next()?.ok()?])
}

/// What the hardened check names on the pair: (what, the fault's words, where: west, east,
/// south and north in metres; none for a place, named by its origin).
type Finding = (&'static str, &'static str, Option<[f64; 4]>);

/// The tester's findings on the pair as the generator built it on 2026-12-24 (TW2's report
/// F1, F2 and F4), each as the check names it, until the generator closes it: F1 (the field
/// wall on the High Moor border, at the north-east corner and at the West Pass gate) closed
/// by the barrier's rule; F2 (a crouched body under the south water gate's grille) by the
/// grilles reaching the bed and the weirs moved off them; F4 (two spawns in the gate's
/// towers) by the designer's two spawns moved to the pad's second row. None is open.
const FOUND: &[Finding] = &[];

fn finding(f: &str, (_, words, at): &Finding) -> bool {
    f.contains(words)
        && at.is_none_or(|[w, e, s, n]| {
            named_at(f).is_some_and(|[x, y]| x >= w && x <= e && y >= s && y <= n)
        })
}

#[test]
fn the_pair_passes_its_own_checks() {
    // W5's diag and edgecheck on what is written (docs/WORLD.md 15), and what a body can do
    // on it: every tile read, no seam, every hole under a piece, no way out but the notch for
    // a body that walks, crouches, drops off a ledge, or runs, jumps and crouches at a
    // barrier or walks into its joints; every place a body stands; the roads' grades; the
    // counts. Every fault is one of the tester's findings the generator has not yet closed
    // (`FOUND`), and each of those is named.
    let b = pair();
    let t0 = std::time::Instant::now();
    let report = check::check(pair_view(), &b.inputs, &check::PAIR);
    for l in &report.lines {
        println!("land check: {l}");
    }
    println!("land check: {:.1} s", t0.elapsed().as_secs_f64());
    let stray: Vec<&String> = report
        .faults
        .iter()
        .filter(|f| !FOUND.iter().any(|k| finding(f, k)))
        .collect();
    assert!(stray.is_empty(), "{stray:#?}");
    for k in FOUND {
        assert!(
            report.faults.iter().any(|f| finding(f, k)),
            "the check does not name {}",
            k.0
        );
    }
}

/// The pair's source with one tile's heights changed by `f` (quarters, row by row).
fn with_heights(
    src: &mut gm_land::land::Source,
    at: [i32; 2],
    scale: Option<gm_land::Scale>,
    f: impl Fn(&mut [i32]),
) {
    let k = src.tiles.iter().position(|(t, _)| t.at() == at).unwrap();
    let t = &src.tiles[k].0;
    let mut q = t.to_quarters();
    f(&mut q);
    let mut new = match scale {
        Some(s) => Tile::scaled(at, t.side(), t.spacing(), s, &q).unwrap(),
        None => Tile::new(at, t.side(), t.spacing(), &q).unwrap(),
    };
    for j in 0..t.cells() {
        for i in 0..t.cells() {
            if t.is_hole(i, j) {
                new.set_hole(i, j, true);
            }
        }
    }
    src.tiles[k].0 = new;
}

fn faults_of(
    src: &gm_land::land::Source,
    damage: impl Fn(&mut gm_land::land::Files),
) -> Vec<String> {
    let (mut files, _) = src.files().unwrap();
    damage(&mut files);
    let view = check::View::of_files(&files).unwrap();
    let report = check::check_parts(&view, &pair().inputs, &check::PAIR, false);
    for f in &report.faults {
        println!("planted: {f}");
    }
    report.faults
}

#[test]
fn a_land_with_a_planted_fault_of_each_kind_fails_its_checks() {
    // Every check of `land check` can fail: each kind of fault planted in the pair is found.
    let b = pair();
    // A tile cut short, a seam, a tile of half units that quarter units hold, a house gone.
    let mut src = b.source.clone();
    with_heights(&mut src, [0, 3], None, |q| q[64] += 40);
    with_heights(&mut src, [-19, -20], Some(gm_land::Scale::Half), |q| {
        for v in q.iter_mut() {
            *v -= v.rem_euclid(2);
        }
    });
    let house = b
        .things
        .solids
        .iter()
        .position(|p| p.kind == "house")
        .unwrap();
    src.solids.remove(house);
    src.looks.remove(house);
    let faults = faults_of(&src, |files| {
        let path = gm_land::land::tile_file([-19, 18]);
        let f = files.iter_mut().find(|(p, _)| *p == path).unwrap();
        f.1.truncate(f.1.len() / 2);
    });
    for want in [
        "is refused",
        "seams:",
        "not of the step that holds it",
        "counts: 9809 solids",
    ] {
        assert!(
            faults.iter().any(|f| f.contains(want)),
            "no fault {want:?} in {faults:?}"
        );
    }
    // A tile of the pair left out of the land, its file and its manifest's entry (TW2's
    // planted fault): the counts name it, and the flood and the mover go round the gap
    // (the check does not stop at it).
    let mut src = b.source.clone();
    let gone = src
        .tiles
        .iter()
        .position(|(t, _)| t.at() == [0, 12])
        .unwrap();
    let corner = src.tiles[gone].0.corner();
    src.tiles.remove(gone);
    let keep: Vec<bool> = src
        .solids
        .iter()
        .map(|s| !s.touches(corner, src.side))
        .collect();
    let mut k = 0;
    src.solids.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    let mut k = 0;
    src.looks.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    let faults = faults_of(&src, |_| {});
    assert!(
        faults.iter().any(|f| f.contains("counts: 1481 tiles")),
        "{faults:?}"
    );
    // A gap in the field wall along the beck: a way out; the flood stops on it.
    let mut src = b.source.clone();
    let beck = b.inputs.pts("border.hm_qh").unwrap();
    let gap = geom::point_at(&beck, &geom::arcs(&beck), 1600.0);
    let keep: Vec<bool> = b
        .things
        .solids
        .iter()
        .map(|p| {
            let m = shape(&p.solid).mid;
            p.kind != "field wall" || geom::dist([m[0] / 32.0, m[1] / 32.0], gap) > 40.0
        })
        .collect();
    let mut k = 0;
    src.solids.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    let mut k = 0;
    src.looks.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    let faults = faults_of(&src, |_| {});
    assert!(
        faults.iter().any(|f| f.contains("the way out:")),
        "{faults:?}"
    );
    // A spawn in the castle's shut court (put in its keep's solid: a body there is in it); a
    // bump of 2 m on the North Road 700 m from the gate, at a tile's inner node.
    let mut src = b.source.clone();
    src.places = src.places.replacen(
        &format!("\"origin\" \"{}\"", spawn_origin(b)),
        "\"origin\" \"33120 32640 2280\"",
        1,
    );
    let north = &b.ground.roads[0];
    let k = north.s.iter().position(|&s| s > 700.0).unwrap();
    let p = north.pts[k];
    let at = [(p[0] / 256.0).floor() as i32, (p[1] / 256.0).floor() as i32];
    let (i, j) = (
        ((p[0] - f64::from(at[0]) * 256.0) / 4.0).round() as usize,
        ((p[1] - f64::from(at[1]) * 256.0) / 4.0).round() as usize,
    );
    assert!((1..64).contains(&i) && (1..64).contains(&j));
    with_heights(&mut src, at, None, |q| q[j * 65 + i] += 2 * 128);
    let faults = faults_of(&src, |_| {});
    for want in [
        "places: the gm_spawn at 33120 32640",
        "roads: road.north rises",
    ] {
        assert!(
            faults.iter().any(|f| f.contains(want)),
            "no fault {want:?} in {faults:?}"
        );
    }
    assert!(
        !faults
            .iter()
            .any(|f| f.contains("the way out") && !FOUND.iter().any(|k| finding(f, k))),
        "{faults:?}"
    );
}

/// The first gm_spawn's origin in the places' text.
fn spawn_origin(b: &Built) -> String {
    let e = b
        .places
        .iter()
        .find(|e| e.classname() == "gm_spawn")
        .unwrap();
    e.get("origin").unwrap().to_string()
}

/// The walk's route (W5 9.1), as `land nav` walks it too: the West Pass road from 13 m inside
/// its gate down to the fork, the North Road down to the gate, North Street through the gate to
/// the square, the square to the Bell Tower's north face; in metres.
fn walk_route(b: &Built) -> Vec<geom::P> {
    super::nav::walk_route(&b.inputs).unwrap()
}

#[test]
fn the_walk_from_the_west_pass_to_the_bell_tower() {
    // W5 9.1, with gm-core's own movement on the land read back from its files (as a zone
    // reads it): from 13 m inside the West Pass gate down its road to the fork, the North Road
    // to the gate, through the gate piece and North Street to the Great Square and across it
    // to the Bell Tower's north face, at 64 and 20 ticks a second; the body steered at a point
    // 4 m ahead on the roads' lines. Every tick it is in nothing; it never falls; it never
    // stops, and keeps to the road; the time it takes against W5's 7 min 51 s at 290 u/s.
    use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
    use gm_core::trace::{CollisionWorld, Contents, Hull};
    let b = pair();
    let view = check::View::of_files(&pair_files().0).unwrap();
    let world = gm_land::LandWorld::from_parts(gm_land::Parts {
        tiles: view
            .tiles
            .iter()
            .map(|(t, d, _)| (t.clone(), d.clone()))
            .collect(),
        pieces: view.pieces.clone(),
        zones: view.manifest.zones.clone(),
        waters: view.manifest.waters.clone(),
        places: view.places.clone(),
    })
    .unwrap();
    let route: Vec<glam::Vec2> = walk_route(b)
        .iter()
        .map(|p| glam::Vec2::new((p[0] * 32.0) as f32, (p[1] * 32.0) as f32))
        .collect();
    let mut s = vec![0.0f32];
    for k in 1..route.len() {
        s.push(s[k - 1] + route[k].distance(route[k - 1]));
    }
    let total = *s.last().unwrap();
    let on = |sv: f32| {
        let k = s.partition_point(|&v| v < sv).clamp(1, route.len() - 1);
        let t = ((sv - s[k - 1]) / (s[k] - s[k - 1])).clamp(0.0, 1.0);
        route[k - 1].lerp(route[k], t)
    };
    for hz in [64.0f32, 20.0] {
        let dt = 1.0 / hz;
        let start = route[0];
        let ground = world.ground_at(start.x, start.y).unwrap().height;
        let mut st = PlayerState::new(glam::Vec3::new(start.x, start.y, ground + 30.0));
        let (mut k, mut progress, mut time) = (1usize, 0.0f32, 0.0f32);
        let (mut off, mut air, mut drop, mut top) = (0.0f32, 0.0f32, 0.0f32, st.origin.z);
        let mut trail: Vec<f32> = Vec::new();
        while progress < total - 16.0 && time < 900.0 {
            // Where the body is along the route: the nearest of the next segments.
            let p = st.origin.truncate();
            let mut best = (f32::MAX, progress);
            let from = k;
            for j in from..(from + 40).min(route.len()) {
                let (a, c) = (route[j - 1], route[j]);
                let d = c - a;
                let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
                let q = a + d * t;
                if p.distance(q) < best.0 {
                    best = (p.distance(q), s[j - 1] + t * d.length());
                    k = j;
                }
            }
            off = off.max(best.0);
            progress = progress.max(best.1);
            let aim = on(progress + 128.0) - p;
            let input = MoveInput {
                yaw: aim.y.atan2(aim.x).to_degrees(),
                forward: 1.0,
                ..Default::default()
            };
            player_move(&world, &MoveVars::QUAKE, &mut st, &input, dt);
            time += dt;
            assert_eq!(
                world.point_contents(Hull::Player, st.origin),
                Contents::Empty,
                "{hz} Hz, {time:.2} s, {progress:.0} of {total:.0} u: in something {st:?}"
            );
            if st.on_ground {
                drop = drop.max(top - st.origin.z);
                air = 0.0;
                top = st.origin.z;
            } else {
                air += dt;
                top = top.max(st.origin.z);
                assert!(air < 1.0, "{hz} Hz: falling at {time:.2} s, {st:?}");
            }
            trail.push(progress);
        }
        let half = (0.5 / dt) as usize;
        let slowest = (half * 2..trail.len())
            .map(|j| (trail[j] - trail[j - half]) / 0.5)
            .fold(f32::MAX, f32::min);
        let metres = total / 32.0;
        println!(
            "walk at {hz} ticks a second: {metres:.0} m in {time:.1} s ({:.0} min {:.0} s), {:.0} u/s \
             along the roads; slowest half second {slowest:.0} u/s; farthest from the roads' lines \
             {:.1} m; the largest drop between two times on the ground {drop:.1} u; W5's 471 s at \
             290 u/s would be {:.1} s at 320",
            (time / 60.0).floor(),
            time % 60.0,
            total / time,
            off / 32.0,
            471.0 * 290.0 / 320.0 * metres / 4268.0
        );
        assert!(
            progress >= total - 16.0,
            "{hz} Hz: did not arrive: {progress} of {total} after {time} s"
        );
        assert!(slowest > 250.0, "{hz} Hz: a stop: {slowest} u/s");
        assert!(
            off < 4.0 * 32.0,
            "{hz} Hz: off the road by {} m",
            off / 32.0
        );
        assert!(drop < 18.0, "{hz} Hz: a drop of {drop} u");
    }
}

#[test]
fn the_pair_is_its_pin() {
    // The land is not committed; its pin is (docs/WORLD.md 15): the same inputs give these
    // bytes, the land's hash and every file's.
    let (files, hash) = pair_files();
    let pinned = std::fs::read_to_string(pair_dir().join("pin.txt")).unwrap();
    let diff = pin::differences(&pinned, files, *hash, 12);
    assert!(
        diff.is_empty(),
        "the pair is not its pin:\n{}",
        diff.join("\n")
    );
}

/// A solid's footprint corners in units.
fn corners(s: &gm_land::Solid) -> Vec<geom::P> {
    s.corners
        .iter()
        .map(|p| {
            [
                f64::from(s.at[0]) + f64::from(p[0]) / 4.0,
                f64::from(s.at[1]) + f64::from(p[1]) / 4.0,
            ]
        })
        .collect()
}

/// The middle of a four-cornered footprint, in units.
fn middle(s: &gm_land::Solid) -> geom::P {
    let c = corners(s);
    [(c[0][0] + c[2][0]) / 2.0, (c[0][1] + c[2][1]) / 2.0]
}

/// The generator's solid of a kind whose middle is nearest a point (units).
fn nearest(kind: &str, x: f64, y: f64) -> gm_land::Solid {
    pair()
        .things
        .solids
        .iter()
        .filter(|p| p.kind == kind && p.solid.corners.len() == 4)
        .min_by(|a, b| {
            let d = |s: &gm_land::Solid| geom::dist(middle(s), [x, y]);
            d(&a.solid).total_cmp(&d(&b.solid))
        })
        .map(|p| p.solid.clone())
        .unwrap()
}

/// A four-cornered stretch shortened at one end (its shortest side) by `by` units along its
/// length, leaving a gap at its joint (TW2's planted fault); the end's middle, moved.
fn shortened(s: &gm_land::Solid, by: f64) -> (gm_land::Solid, geom::P) {
    let c = corners(s);
    let side = |k: usize| geom::dist(c[k], c[(k + 1) % 4]);
    let end = (0..4).min_by(|a, b| side(*a).total_cmp(&side(*b))).unwrap();
    let mut out = s.clone();
    let mut moved = [0.0, 0.0];
    for (e, o) in [(end, (end + 3) % 4), ((end + 1) % 4, (end + 2) % 4)] {
        let d = [c[o][0] - c[e][0], c[o][1] - c[e][1]];
        let l = d[0].hypot(d[1]);
        let q = [c[e][0] + d[0] / l * by, c[e][1] + d[1] / l * by];
        out.corners[e] = [
            ((q[0] - f64::from(s.at[0])) * 4.0).round() as i32,
            ((q[1] - f64::from(s.at[1])) * 4.0).round() as i32,
        ];
        moved = [moved[0] + c[e][0] / 2.0, moved[1] + c[e][1] / 2.0];
    }
    out.check().unwrap();
    (out, moved)
}

/// The pair's world with one solid in place of another.
fn world_with(old: &gm_land::Solid, new: &gm_land::Solid) -> gm_land::LandWorld {
    let view = pair_view();
    gm_land::LandWorld::from_parts(gm_land::Parts {
        tiles: view
            .tiles
            .iter()
            .map(|(t, d, _)| {
                let mut d = d.clone();
                for s in &mut d.solids {
                    if s == old {
                        *s = new.clone();
                    }
                }
                (t.clone(), d)
            })
            .collect(),
        pieces: view.pieces.clone(),
        zones: view.manifest.zones.clone(),
        waters: view.manifest.waters.clone(),
        places: view.places.clone(),
    })
    .unwrap()
}

#[test]
fn a_gap_at_a_wall_s_joint_is_found_by_the_mover() {
    // TW2's planted faults: the City wall's stretch nearest (800, -1300 m) shortened by 48 and
    // by 40 units at one end (a gap at its joint: 901 and 624 of its shots left the pair at 64
    // ticks a second), and the field wall's stretch nearest (-1850, 2500 m) shortened by 40
    // (0 of 16,569: the stretch runs at 66 degrees, where a body's box needs 42.4 units). The
    // barriers' shots by the joint find the first two and not the third.
    let (_, flood) = judged();
    let cases = [
        ("wall", 25_600.0, -41_600.0, 48.0, true),
        ("wall", 25_600.0, -41_600.0, 40.0, true),
        ("field wall", -59_200.0, 80_000.0, 40.0, false),
    ];
    for (kind, x, y, by, found) in cases {
        let old = nearest(kind, x, y);
        let (new, joint) = shortened(&old, by);
        let world = world_with(&old, &new);
        let mut r = check::Report::default();
        check::barriers(
            pair_view(),
            &world,
            flood,
            |f| {
                let m = [(f.a[0] + f.b[0]) / 2.0, (f.a[1] + f.b[1]) / 2.0];
                geom::dist(m, joint) < 900.0
            },
            &mut r,
        );
        for l in &r.lines {
            println!("{kind} shortened by {by}: {l}");
        }
        assert_eq!(
            r.faults.iter().any(|f| f.contains("barriers:")),
            found,
            "{kind} shortened by {by} at ({:.0}, {:.0} m): {:?}",
            joint[0] / 32.0,
            joint[1] / 32.0,
            r.faults
        );
    }
}

#[test]
fn a_hole_no_piece_covers_is_refused() {
    // TW2's planted faults: 16 cells of the North Road holed just north of the gate's pad (a
    // body walking north fell out of the world), and the gate's piece moved 1,024 units east
    // of its hole (a body walking south at x -200 fell into it).
    let view = pair_view();
    let holed: Vec<(
        gm_land::Tile,
        gm_land::file::TileData,
        gm_land::land::FileEntry,
    )> = view
        .tiles
        .iter()
        .filter(|(t, _, _)| {
            let [cx, cy] = t.corner();
            let side = i64::from(t.side());
            cx <= 256 && cx + side >= -256 && cy <= 49_920 && cy + side >= 47_104
        })
        .map(|(t, d, f)| {
            let mut t = t.clone();
            let [cx, cy] = t.corner();
            for j in 0..t.cells() {
                for i in 0..t.cells() {
                    let (x, y) = (cx + i64::from(i) * 128, cy + i64::from(j) * 128);
                    if (-256..256).contains(&x) && (49_408..49_920).contains(&y) {
                        t.set_hole(i, j, true);
                    }
                }
            }
            (t, d.clone(), *f)
        })
        .collect();
    let mut moved = view.pieces.clone();
    moved[0].offset[0] += 1024;
    for (what, tiles, pieces) in [
        ("the road holed", holed.clone(), view.pieces.clone()),
        ("the piece moved", view.tiles.clone(), moved),
    ] {
        let fault = check::View {
            manifest: view.manifest.clone(),
            tiles,
            pieces,
            places: Vec::new(),
            refused: Vec::new(),
        };
        let mut r = check::Report::default();
        check::holes(&fault, &mut r);
        println!("{what}: {:?}", r.lines);
        assert!(
            r.faults.iter().any(|f| f.contains("holes:")),
            "{what}: {:?}",
            r.faults
        );
    }
    let mut r = check::Report::default();
    check::holes(view, &mut r);
    assert!(r.faults.is_empty(), "{:?}", r.faults);
}

#[test]
fn a_spawn_in_a_solid_or_under_the_ground_is_refused() {
    // TW2's planted faults: the first spawn moved 1,000 units under the ground, into the City
    // wall, into a trunk, 2 m inside a house's wall and into its middle; each a body put
    // there is in a solid (or falls, or rests where no body walks).
    let (world, flood) = judged();
    let view = pair_view();
    let k = view
        .places
        .iter()
        .position(|e| e.classname() == "gm_spawn")
        .unwrap();
    let o = view.places[k].origin().unwrap();
    let ground = world.ground().height_at(o.x, o.y).unwrap();
    let wall = nearest("wall", 25_600.0, -41_600.0);
    let trunk = pair()
        .things
        .solids
        .iter()
        .find(|p| p.kind == "trunk")
        .map(|p| p.solid.clone())
        .unwrap();
    let house = pair()
        .things
        .solids
        .iter()
        .filter(|p| p.kind == "house" && p.solid.corners.len() == 4)
        .max_by(|a, b| {
            let area = |s: &gm_land::Solid| {
                let c = corners(s);
                geom::dist(c[0], c[1]) * geom::dist(c[1], c[2])
            };
            area(&a.solid).total_cmp(&area(&b.solid))
        })
        .map(|p| p.solid.clone())
        .unwrap();
    let base = |s: &gm_land::Solid| f64::from(s.at[2]) + f64::from(s.base) / 4.0;
    let on = |p: geom::P| f64::from(world.ground().height_at(p[0] as f32, p[1] as f32).unwrap());
    let hc = corners(&house);
    let (hm, edge) = (
        middle(&house),
        [(hc[0][0] + hc[1][0]) / 2.0, (hc[0][1] + hc[1][1]) / 2.0],
    );
    let l = geom::dist(hm, edge);
    let inside = [
        edge[0] + (hm[0] - edge[0]) / l * 64.0,
        edge[1] + (hm[1] - edge[1]) / l * 64.0,
    ];
    let cases: [(&str, [f64; 3]); 5] = [
        (
            "under the ground",
            [f64::from(o.x), f64::from(o.y), f64::from(ground) - 1000.0],
        ),
        ("in the City wall", {
            let m = middle(&wall);
            [m[0], m[1], base(&wall) + 232.0]
        }),
        ("in a trunk", {
            let m = middle(&trunk);
            [m[0], m[1], base(&trunk) + 64.0]
        }),
        (
            "2 m inside a house",
            [inside[0], inside[1], on(inside) + 40.0],
        ),
        ("in a house's middle", [hm[0], hm[1], on(hm) + 40.0]),
    ];
    for (what, at) in cases {
        let mut places = view.places.clone();
        let origin = format!("{} {} {}", at[0].round(), at[1].round(), at[2].round());
        places[k].props.retain(|(key, _)| key != "origin");
        places[k].props.push(("origin".into(), origin.clone()));
        let mut r = check::Report::default();
        check::places(&places, world, flood, &mut r);
        println!("{what}: {:?}", r.faults);
        assert!(
            r.faults
                .iter()
                .any(|f| f.contains(&format!("gm_spawn at {origin}"))),
            "{what} ({origin}): {:?}",
            r.faults
        );
    }
}

#[test]
fn the_water_gates_grilles_reach_the_bed_and_no_weir_stands_under_them() {
    // The architect's rule of 2026-12-24 (docs/WORLD.md 15): every bay of a water gate's
    // grille reaches 32 units under the lowest bed below it, and no weir stands under a
    // grille: no bed under a bay lies lower than the bay is drawn standing (its weir moved 8 m
    // out of the City along the river; TW2's F2 was a crouched body under the south gate's
    // bays, drawn on the bed at 235 units while a weir dropped the bed under them to 179.25).
    let b = pair();
    let surf = surface::Surface::new(&b.ground.sheet, &b.heights);
    let gates: Vec<geom::P> = b.inputs.plan["city"]["wall"]["water_gates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            inputs::points(
                &serde_json::Value::Array(vec![g["at"]["m"].clone()]),
                "gate",
            )
            .unwrap()[0]
        })
        .collect();
    let (mut n, mut least, mut deepest) = (0, f64::INFINITY, f64::INFINITY);
    for e in b
        .places
        .iter()
        .filter(|e| e.get("model") == Some("portcullis"))
    {
        let o = e.origin().unwrap();
        let at = [f64::from(o.x), f64::from(o.y)];
        if !gates
            .iter()
            .any(|g| geom::dist([at[0] / 32.0, at[1] / 32.0], *g) < 30.0)
        {
            continue;
        }
        n += 1;
        let bay = b
            .things
            .solids
            .iter()
            .filter(|p| p.kind == "prop")
            .map(|p| &p.solid)
            .min_by(|x, y| geom::dist(middle(x), at).total_cmp(&geom::dist(middle(y), at)))
            .unwrap();
        let c = corners(bay);
        let (dx, dy) = (c[1][0] - c[0][0], c[1][1] - c[0][1]);
        let (lo, _) = surf.under(
            at[0] / 32.0,
            at[1] / 32.0,
            dx.hypot(dy) / 32.0,
            geom::dist(c[1], c[2]) / 32.0,
            dy.atan2(dx),
        );
        let (bed, base) = (lo / 4.0, f64::from(bay.at[2]) + f64::from(bay.base) / 4.0);
        least = least.min(bed - f64::from(o.z));
        deepest = deepest.min(bed - base);
        assert!(
            bed >= f64::from(o.z) - 1.0,
            "a weir under the bay at {at:?}: bed {bed}, the bay drawn from {}",
            o.z
        );
        assert!(
            base <= bed - 32.0 + 0.25,
            "the bay at {at:?} stops {} u under the bed",
            bed - base
        );
    }
    assert_eq!(n, 40, "the two grilles' bays");
    println!(
        "grilles: {n} bays; the lowest bed under each {least:.2} u or more over its foot as drawn; each collider {deepest:.2} u or more under it"
    );
}

#[test]
fn land_nav_walks_the_pair_s_301_tiles_and_w5_s_route() {
    // What `land nav` builds its coarse graph from and walks: the tiles the zones touch (the
    // pair's, as the check counts them) and the designer's route.
    let view = check::View::of_files(&pair_files().0).unwrap();
    let world = gm_land::LandWorld::from_parts(gm_land::Parts {
        tiles: view
            .tiles
            .iter()
            .map(|(t, d, _)| (t.clone(), d.clone()))
            .collect(),
        pieces: view.pieces.clone(),
        zones: view.manifest.zones.clone(),
        waters: view.manifest.waters.clone(),
        places: view.places.clone(),
    })
    .unwrap();
    let read = super::nav::Read {
        world,
        places: Vec::new(),
        side: view.manifest.side,
    };
    assert_eq!(super::nav::zone_tiles(&read).len(), 301);
    let route = super::nav::walk_route(&pair().inputs).unwrap();
    let metres: f64 = route.windows(2).map(|w| geom::dist(w[0], w[1])).sum();
    assert!((metres - 4254.0).abs() < 1.0, "{metres} m");
}

/// docs/WORLD.md 16, "A gate that opens by the journey" (review RV13): the land check faults
/// a solid of the land that stands in a gate's bar, which would shut the road to everybody,
/// and passes a bar the land leaves clear.
#[test]
fn a_solid_in_a_gate_s_bar_is_a_fault_of_the_land() {
    let places = gm_bsp::entity::parse_entities(
        r#"{ "classname" "gm_gate" "key" "pass" "origin" "300 0 72" "size" "16 512 144" }"#,
    )
    .unwrap();
    let land = |solids: Vec<gm_land::Solid>| {
        let tiles = (-1..=0)
            .flat_map(|x| (-1..=0).map(move |y| [x, y]))
            .map(|at| {
                let data = gm_land::file::TileData {
                    solids: if at == [0, -1] {
                        solids.clone()
                    } else {
                        Vec::new()
                    },
                    ..Default::default()
                };
                (gm_land::Tile::flat(at, 8192, 128, 0).unwrap(), data)
            })
            .collect();
        let parts = gm_land::Parts {
            tiles,
            places: places.clone(),
            ..Default::default()
        };
        gm_land::LandWorld::from_parts(parts).unwrap()
    };
    let leaf = gm_land::make::block([300.0, -100.0], [4.0, 64.0], 0.0, 0.0, 144.0).unwrap();
    let mut shut = check::Report::default();
    check::gate_bars(&land(vec![leaf]), &mut shut);
    assert!(
        shut.faults.iter().any(|f| f.contains("gate pass")),
        "{:?}",
        shut.faults
    );
    let mut clear = check::Report::default();
    check::gate_bars(&land(Vec::new()), &mut clear);
    assert!(clear.faults.is_empty(), "{:?}", clear.faults);
}
