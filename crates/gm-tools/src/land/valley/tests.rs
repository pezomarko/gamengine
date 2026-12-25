//! The first build's tests: the valley built once beside the pair, held to its reference and
//! the designer's tables.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::super::tests::{maps_dir, pair_dir, table};
use super::super::{Built, build_first};
use super::ground::tag;

/// The valley's inputs.
pub fn valley_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley")
}

/// The first build, built once for all the tests that read it.
pub fn first() -> &'static Built {
    static FIRST: OnceLock<Built> = OnceLock::new();
    FIRST.get_or_init(|| {
        build_first(&pair_dir(), &valley_dir(), table(), &maps_dir()).expect("the first build")
    })
}

/// The valley's check heights the first build does not meet, each with its height and why:
/// four nodes of the Narrows' transect lie in Lake Country, on W8's `road.eastN` as the six
/// zones' rules form it (the table was written from the whole country's ground, W10's order
/// B). In the first build Lake Country is bare land, and the reference's own first build
/// (order A) gives these heights to the quarter unit.
const EXCEPTIONS: [(i64, i64, i32); 4] = [
    (83328, 48768, 22815),
    (83456, 48768, 22788),
    (83584, 48768, 22769),
    (83712, 48768, 22749),
];

#[test]
fn the_valley_agrees_with_the_reference_s_check_heights() {
    // W10 2.15: the 1,193 heights of the valley's check-heights.csv (on the whole-unit
    // samples) within a quarter unit, but within a cell of a face, a weir or a formation's
    // edge (W5's tolerance): all but the four of Lake Country (EXCEPTIONS) are met.
    let b = first();
    let text = std::fs::read_to_string(valley_dir().join("check-heights.csv")).unwrap();
    let s = &b.ground.sheet;
    let (mut same, mut off, mut listed) = (0, Vec::new(), 0);
    let mut rows = 0;
    for row in text.lines().skip(1) {
        let c: Vec<&str> = row.split(',').collect();
        let (xu, yu, want): (i64, i64, i32) = (
            c[0].parse().unwrap(),
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
        );
        rows += 1;
        let (i, j) = s
            .node(xu as f64 / 32.0, yu as f64 / 32.0)
            .expect("a check height on a node");
        let n = s.idx(i, j);
        let got = b.heights.q[n];
        if (got - want).abs() <= 1 {
            same += 1;
        } else if EXCEPTIONS.contains(&(xu, yu, got)) {
            listed += 1;
        } else {
            off.push(format!(
                "{xu},{yu} {} ({}): {got} against {want} ({:+}), shaped by {}",
                c[3],
                c[4],
                got - want,
                tag::name(b.ground.tag[n])
            ));
        }
    }
    println!(
        "the valley's check heights: {same} of {rows} within a quarter unit, {listed} listed \
         (Lake Country's, bare in the first build); {} not:\n{}",
        off.len(),
        off.join("\n")
    );
    assert_eq!(rows, 1193);
    assert_eq!(listed, EXCEPTIONS.len());
    assert!(off.is_empty(), "{} check heights off", off.len());
}

#[test]
fn the_pair_s_ground_is_the_same_in_the_first_build() {
    // W10 9.10: the valley's rules write the valley's nodes and the band by it, nothing of
    // another zone: every node of Quarry Hills and the City is the pair's own.
    let b = first();
    let p = super::super::tests::pair();
    assert_eq!(b.ground.sheet, p.ground.sheet);
    let (mv, mut other, mut band) = (b.vground.as_ref().unwrap().mv, 0, 0);
    for n in 0..p.heights.q.len() {
        if b.heights.q[n] != p.heights.q[n] {
            match b.ground.zone[n] {
                z if z == mv => {}
                z if z < 0 => band += 1,
                _ => other += 1,
            }
        }
    }
    println!("nodes the valley changed outside it: {band} in the band, {other} in another zone");
    assert_eq!(other, 0);
}

/// The reference's first build, dumped by a script beside the reference (`Q.bin`, `tag.bin`:
/// every node's quarter units and tag), in the directory `GM_VALLEY_REF` names.
#[test]
#[ignore = "needs the reference's dump of the first build (GM_VALLEY_REF)"]
fn the_valley_s_nodes_are_the_reference_s() {
    let dir = PathBuf::from(std::env::var("GM_VALLEY_REF").expect("GM_VALLEY_REF"));
    let q: Vec<i32> = std::fs::read(dir.join("Q.bin"))
        .unwrap()
        .chunks(4)
        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    let t = std::fs::read(dir.join("tag.bin")).unwrap();
    let b = first();
    let vg = b.vground.as_ref().unwrap();
    assert_eq!(q.len(), b.ground.z.len());
    let (mut nodes, mut same, mut tags) = (0usize, 0usize, 0usize);
    let mut worst: Vec<(i32, usize)> = Vec::new();
    let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
    for n in 0..q.len() {
        let z = b.ground.zone[n];
        let touched = z == vg.mv || (z < 0 && t[n] >= 40);
        if !touched {
            continue;
        }
        nodes += 1;
        let got = (b.ground.z[n] * 128.0).round() as i32;
        if got == q[n] {
            same += 1;
        } else {
            worst.push(((got - q[n]).abs(), n));
            *by.entry(tag::name(t[n])).or_default() += 1;
        }
        if b.ground.tag[n] == t[n] {
            tags += 1;
        }
    }
    worst.sort();
    worst.reverse();
    let s = &b.ground.sheet;
    let lines: Vec<String> = worst
        .iter()
        .take(12)
        .map(|&(d, n)| {
            let (i, j) = (n % s.w, n / s.w);
            format!(
                "({:.0}, {:.0}) {} against {} ({d}), ours {} theirs {}",
                s.x(i),
                s.y(j),
                (b.ground.z[n] * 128.0).round(),
                q[n],
                tag::name(b.ground.tag[n]),
                tag::name(t[n])
            )
        })
        .collect();
    println!(
        "the valley's {nodes} nodes: {same} the reference's to the quarter unit, {} not \
         ({by:?}); {tags} of the same tag\n{}",
        nodes - same,
        lines.join("\n")
    );
    assert_eq!(same, nodes);
    assert_eq!(tags, nodes);
}

/// A row of a designer's table whose text cells are quoted (they hold commas).
fn quoted(row: &str) -> Vec<String> {
    let (mut out, mut cur, mut q) = (Vec::new(), String::new(), false);
    for ch in row.chars() {
        match ch {
            '"' => q = !q,
            ',' if !q => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// The fixed points whose cell holds nodes of Lake Country (the table's are the whole
/// country's ground, W10's order B, where W8 forms the road and the stream there): the
/// first build's ground there, which the reference's own first build gives to the bit.
const FIXED_IN_LAKE_COUNTRY: [(&str, f64); 2] = [
    ("the Narrows gateway's sill", 5754.56),
    ("the stream at the Narrows' border", 5568.25),
];

#[test]
fn the_valley_s_fixed_points_are_met() {
    // W10 2.15: the 27 points the generator must agree with, the ground at each on the
    // land's triangles within a unit (the levels to the quarter unit); two of them by Lake
    // Country's line as the first build has it (FIXED_IN_LAKE_COUNTRY).
    let b = first();
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    let dir = &b.valley.as_ref().unwrap().dir;
    let text = std::fs::read_to_string(dir.join("fixed-points.csv")).unwrap();
    let mut off = Vec::new();
    let mut n = 0;
    for row in text.lines().skip(1) {
        let c = quoted(row);
        let (x, y, want): (f64, f64, f64) = (
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
            c[6].parse().unwrap(),
        );
        let got = surf.quarters(x / 32.0, y / 32.0) / 4.0;
        n += 1;
        println!("{}: {got:.2} u against {want} u", c[0]);
        if let Some(&(_, ours)) = FIXED_IN_LAKE_COUNTRY.iter().find(|f| f.0 == c[0]) {
            assert!((got - ours).abs() < 0.01, "{}: {got}", c[0]);
            continue;
        }
        if (got - want).abs() > 1.0 {
            off.push(format!("{}: {got:.2} against {want}", c[0]));
        }
    }
    assert_eq!(n, 27);
    assert!(off.is_empty(), "{off:?}");
}

#[test]
fn the_stream_s_reaches_and_the_bridges_are_w10_s() {
    // W10 2.3, 2.5, 2.7: 97 reaches from the pool's outlet (s 82) to s 2,830 and W8's first
    // beyond; the mill bridge's deck at 209.70 m over a reach at 208.18, the footbridge's at
    // 292.09 over 289.50; the tail race at the reach below the mill's weir, 206.27.
    let vg = first().vground.as_ref().unwrap();
    let st = &vg.stream;
    let ours = st
        .reaches
        .iter()
        .filter(|r| r.kind != super::ground::ReachKind::W8)
        .count();
    assert_eq!(ours, 97);
    assert_eq!(st.reaches[0].s0, 82.0);
    assert_eq!(st.reaches[ours - 1].s1, 2830.0);
    let deck = |key: &str| {
        vg.ways
            .iter()
            .find_map(|w| w.deck.as_ref().filter(|d| d.key == key))
            .unwrap()
    };
    let (mill, foot) = (deck("mill_bridge"), deck("footbridge"));
    println!(
        "the mill bridge: {:.2} m over {:.2}, {:.1} m long at {:.1} along {:?}, {:.1} deg; the \
         footbridge: {:.2} over {:.2}, {:.1} m long",
        mill.top,
        mill.level,
        2.0 * mill.half_len,
        mill.s,
        mill.mid,
        mill.yaw,
        foot.top,
        foot.level,
        2.0 * foot.half_len
    );
    assert!((mill.top - 209.70).abs() < 0.005 && (mill.level - 208.18).abs() < 0.005);
    assert!((foot.top - 292.09).abs() < 0.005 && (foot.level - 289.50).abs() < 0.005);
    assert!((vg.race.tail - 206.27).abs() < 0.005);
    let keys: Vec<&str> = vg.levels.iter().map(|l| l.key.as_str()).collect();
    assert_eq!(keys.len(), 13, "{keys:?}");
    let c = &vg.cutting;
    println!(
        "the door's cutting: {:.1} m from its mouth (s {:.1}) to the door",
        c.length - c.s0,
        c.s0
    );
    assert_eq!(c.ax.len(), c.s.len());
}

#[test]
fn the_valley_s_water_stands_on_its_level_s_contour() {
    // The architect's rule (2026-12-25): a body of water's outline is its level's contour
    // on the ground as built, so no outline stands over dry ground (the pair's lake stands
    // over the ground along 4.1 km of its outline, WL4b): every corner of every outline of
    // the valley's water is on the ground at its level (to the whole unit it is rounded to)
    // or under it (where a weir's cross line cuts the water).
    let b = first();
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    let pair = super::super::tests::pair().source.waters.len();
    let ours = &b.source.waters[pair..];
    let (mut corners, mut over, mut most) = (0usize, 0usize, 0.0f64);
    for w in ours {
        let level = f64::from(w.level) / 128.0;
        for p in &w.outline {
            corners += 1;
            let g = surf.metres(f64::from(p[0]) / 32.0, f64::from(p[1]) / 32.0);
            if g > level + 0.05 {
                over += 1;
                most = most.max(g - level);
            }
        }
    }
    let keys: Vec<&str> = ours.iter().map(|w| w.key.as_str()).collect();
    println!(
        "the valley's water: {} bodies ({}), {corners} corners, {over} over the ground by more \
         than 5 cm (the most {most:.2} m)",
        ours.len(),
        keys.join(" ")
    );
    assert_eq!(over, 0);
    // On cells of 4 m a stream 4 to 6 m wide, its flat bed 1.3 to 3.3 m, is a chain of
    // pools: water stands where the ground's triangles dip under the level (611 nodes of
    // the reference's, one every 4.5 m of the stream), so a reach may be in pieces; the tail
    // race has none (the reference's levels hold two nodes of the race, both of its head).
    let reaches = |p: &str| {
        let mut k: Vec<&str> = keys
            .iter()
            .filter(|k| k.starts_with(p))
            .map(|k| k.splitn(3, '.').take(2).last().unwrap_or(""))
            .collect();
        k.dedup();
        k.len()
    };
    println!(
        "reaches with water: {} of the stream's 97 and the pond; head reach in {} pieces",
        reaches("stream."),
        keys.iter().filter(|k| k.starts_with("head")).count()
    );
    for k in ["pool", "pond", "fishpond", "stream.00.1"] {
        assert!(keys.contains(&k), "no {k}");
    }
}

#[test]
fn the_pieces_stand_where_their_tables_say_and_on_their_pads() {
    // W10 5.2: the church, the cloister and the smithy at their origins, bounds on the land's
    // 128 u grid; until a piece's map is built the land is whole there, its pad level ground
    // at the piece's floor.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let ps = super::piece_places(v).unwrap();
    let names: Vec<&str> = ps.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["church", "cloister", "smithy"]);
    assert_eq!(ps[0].offset, [102912, 115008, 9408]);
    assert_eq!(
        (ps[0].mins, ps[0].maxs),
        ([-128, -704, -128], [2816, 704, 704])
    );
    assert_eq!(ps[1].offset, [96000, 115712, 9440]);
    assert_eq!(ps[2].offset, [75904, 74752, 6480]);
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    for p in &ps {
        for k in 0..2 {
            assert_eq!((p.offset[k] + p.mins[k]) % 128, 0, "{}", p.name);
            assert_eq!((p.offset[k] + p.maxs[k]) % 128, 0, "{}", p.name);
        }
        let built = b.source.pieces.iter().any(|q| q.name == p.name);
        let (x0, x1) = (p.offset[0] + p.mins[0], p.offset[0] + p.maxs[0]);
        let (y0, y1) = (p.offset[1] + p.mins[1], p.offset[1] + p.maxs[1]);
        let mut x = x0;
        while x <= x1 {
            let mut y = y0;
            while y <= y1 {
                let g = surf.quarters(f64::from(x) / 32.0, f64::from(y) / 32.0) / 4.0;
                assert!(
                    (g - f64::from(p.offset[2])).abs() < 0.5,
                    "{}'s pad at ({x}, {y}) u is at {g} u, its floor {}",
                    p.name,
                    p.offset[2]
                );
                y += 128;
            }
            x += 128;
        }
        println!(
            "{}: its pad level at {} u; its map built: {built}",
            p.name, p.offset[2]
        );
    }
}
