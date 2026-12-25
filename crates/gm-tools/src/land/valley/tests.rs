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

#[test]
fn every_place_of_the_valley_is_named_in_the_words_table() {
    // docs/WORDS.md: a place is named by its key: every area's key and every sign's text
    // (`place.<key>.name`) of the first build is a row of assets/words/en.toml.
    let b = first();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/words/en.toml");
    let words: toml::Table = std::fs::read_to_string(path).unwrap().parse().unwrap();
    let place = |k: &str| words["place"].get(k).and_then(|r| r.get("name")).is_some();
    let mut missing = Vec::new();
    let (mut areas, mut signs) = (0, 0);
    for e in &b.places {
        match e.classname() {
            "gm_area" => {
                areas += 1;
                let k = e.get("key").unwrap();
                if !place(k) {
                    missing.push(format!("area {k}"));
                }
            }
            "gm_sign" => {
                signs += 1;
                let t = e.get("text").unwrap();
                let k = t
                    .strip_prefix("place.")
                    .and_then(|r| r.strip_suffix(".name"))
                    .unwrap_or(t);
                if !place(k) {
                    missing.push(format!("sign {t}"));
                }
            }
            _ => {}
        }
    }
    println!("{areas} areas and {signs} signs named");
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn the_valley_s_trees_are_the_reference_s_by_rule() {
    // W13 4.1 (trees13.mjs, `trees.csv`): every rule's count by model at the table's
    // understorey (a 25 m grid, half the clumps: 40 a hectare); then the decided 150 a
    // hectare (a 17.7 m grid, every clump: the architect's of 2026-12-25), the count against
    // the cap of 65,536 a zone.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let vg = b.vground.as_ref().unwrap();
    let water = super::water::levels(&b.ground, v, vg).unwrap().level;
    let fps: Vec<_> = super::things::solids(v, &|_, _, z0, z1| Ok((z0, z1)))
        .unwrap()
        .into_iter()
        .map(|(_, fp)| fp)
        .collect();
    let pieces = super::piece_places(v).unwrap();
    let at = |cell: f64, chance: f64| {
        super::trees::trees(
            &b.inputs,
            v,
            &b.ground,
            &b.heights,
            vg,
            &water,
            &fps,
            &pieces,
            (cell, chance),
        )
        .unwrap()
    };
    let table = at(25.0, 0.5);
    if let Ok(out) = std::env::var("GM_VALLEY_TREES") {
        let rows: Vec<String> = table
            .trees
            .iter()
            .map(|t| {
                format!(
                    "{},{:.2},{:.2},{}",
                    t.rule, t.at[0], t.at[1], table.models[t.model].key
                )
            })
            .collect();
        std::fs::write(out, rows.join("\n")).unwrap();
    }
    let got = super::trees::counts(&table);
    let text = std::fs::read_to_string(v.dir.join("trees.csv")).unwrap();
    let mut off = Vec::new();
    let mut want_all = 0;
    for row in text.lines().skip(1) {
        let c = quoted(row);
        let want: usize = c[2].parse().unwrap();
        want_all += want;
        let have = got.get(&(c[0].clone(), c[1].clone())).copied().unwrap_or(0);
        if have != want {
            off.push(format!("{} {}: {have} against {want}", c[0], c[1]));
        }
    }
    println!(
        "at 40 a hectare: {} trees against the table's {want_all}; off: {off:?}",
        table.trees.len()
    );
    // Two trees stand in the first build that the table refuses: an oak at (2,656.6, 4,094.3
    // m) under the northern mountains, whose cell's north-east node lies on the south edge of
    // a tile of half units (column 10, row 16) and is rounded to them: the reference's cell
    // (quarter units everywhere) is 35.04 degrees steep, the land's as built 34.97, either
    // side of the rule's 35; and a bush of the understorey at (2,264.0, 4,043.0 m), 1.2 m off a
    // trunk by the trees' true places, which the reference measures from its trees' places
    // rounded to the centimetre and their yaws to a tenth of a degree.
    let by_half_units = [
        "woods wood.06 oak_b: 461 against 460",
        "understorey bush: 1334 against 1333",
    ];
    off.retain(|o| !by_half_units.contains(&o.as_str()));
    assert!(
        b.heights.half.contains(&[10, 16]),
        "tile 10, 16 is of half units"
    );
    let decided = at(super::trees::UNDER_CELL_M, super::trees::UNDER_CHANCE);
    let under = decided
        .trees
        .iter()
        .filter(|t| t.rule == "understorey")
        .count();
    let ha: f64 = ["wood.04", "wood.05", "wood.06", "wood.07", "wood.08"]
        .iter()
        .map(|w| super::super::contour::area(&b.inputs.pts(w).unwrap()).abs() / 10_000.0)
        .sum();
    let tall = decided
        .trees
        .iter()
        .map(|t| decided.models[t.model].height_m * t.scale)
        .fold(0.0f64, f64::max);
    let wide = decided
        .trees
        .iter()
        .map(|t| decided.models[t.model].crown_m * t.scale)
        .fold(0.0f64, f64::max);
    println!(
        "at 150 a hectare: {} trees, {under} of the understorey ({:.0} a hectare of the woods' \
         {ha:.1} ha), the tallest {tall:.1} m, the widest crown {wide:.1} m",
        decided.trees.len(),
        under as f64 / ha
    );
    assert!(off.is_empty(), "{off:?}");
    assert!(decided.trees.len() < 65_536);
}

#[test]
fn a_wood_closes_at_eye_height() {
    // The designer's test (W13 4.3, canopy13.mjs): 300 level lines of sight a wood at 1.44 m
    // from points inside it, stopped by the trunks (taller than the eye) and the bushes (a
    // disc of 0.8 of their crown), or by the ground; at the decided 150 a hectare about a
    // tenth stays clear at 60 m (W13: 6 to 11 %), where 40 a hectare left 16 to 19 %.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let vg = b.vground.as_ref().unwrap();
    let water = super::water::levels(&b.ground, v, vg).unwrap().level;
    let fps: Vec<_> = super::things::solids(v, &|_, _, z0, z1| Ok((z0, z1)))
        .unwrap()
        .into_iter()
        .map(|(_, fp)| fp)
        .collect();
    let pieces = super::piece_places(v).unwrap();
    let t = super::trees::trees(
        &b.inputs,
        v,
        &b.ground,
        &b.heights,
        vg,
        &water,
        &fps,
        &pieces,
        (super::trees::UNDER_CELL_M, super::trees::UNDER_CHANCE),
    )
    .unwrap();
    let s = &b.ground.sheet;
    let gz = |x: f64, y: f64| {
        let i = ((x - s.x0) / s.step).round() as usize;
        let j = ((y - s.y0) / s.step).round() as usize;
        f64::from(b.heights.q[s.idx(i, j)]) / 128.0
    };
    let mut blockers: std::collections::HashMap<(i64, i64), Vec<super::things::Footprint>> =
        Default::default();
    for tr in &t.trees {
        let m = &t.models[tr.model];
        let fp = match m.key.as_str() {
            "fern" => continue,
            "bush" | "bush_flowers" => {
                let r = m.crown_m / 2.0 * tr.scale * 0.8;
                super::things::Footprint {
                    c: tr.at,
                    hl: r,
                    hw: r,
                    cos: 1.0,
                    sin: 0.0,
                }
            }
            _ => match super::trees::trunk_box(m, tr) {
                Some((fp, top)) if top / 32.0 >= 1.44 => fp,
                _ => continue,
            },
        };
        blockers
            .entry((
                (fp.c[0] / 8.0).floor() as i64,
                (fp.c[1] / 8.0).floor() as i64,
            ))
            .or_default()
            .push(fp);
    }
    let mut worst: f64 = 0.0;
    for w in ["wood.04", "wood.05", "wood.06", "wood.07", "wood.08"] {
        let pts = b.inputs.pts(w).unwrap();
        let bb = super::lines::bbox(&pts);
        let mut d = Vec::new();
        let mut k = 0;
        while d.len() < 300 && k < 20_000 {
            let [a, bv, c, _] = super::super::surface::draw(0x5743, k, 7);
            k += 1;
            let (x, y) = (bb[0] + a * (bb[1] - bb[0]), bb[2] + bv * (bb[3] - bb[2]));
            if !super::super::geom::in_poly(&pts, x, y) {
                continue;
            }
            let ang = std::f64::consts::TAU * c;
            let (dx, dy) = (ang.cos(), ang.sin());
            let eye = gz(x, y) + 1.44;
            let mut free = 150.0;
            let mut r = 1.0;
            while r <= 150.0 {
                let (px, py) = (x + dx * r, y + dy * r);
                if gz(px, py) > eye + 0.3 {
                    free = r;
                    break;
                }
                let (bx, by) = ((px / 8.0).floor() as i64, (py / 8.0).floor() as i64);
                let hit = (-1..=1).any(|a2| {
                    (-1..=1).any(|b2| {
                        blockers.get(&(bx + a2, by + b2)).is_some_and(|l| {
                            l.iter().any(|o| {
                                let u = (px - o.c[0]) * o.cos + (py - o.c[1]) * o.sin;
                                let v = -(px - o.c[0]) * o.sin + (py - o.c[1]) * o.cos;
                                u.abs() <= o.hl && v.abs() <= o.hw
                            })
                        })
                    })
                });
                if hit {
                    free = r;
                    break;
                }
                r += 0.5;
            }
            d.push(free);
        }
        d.sort_by(f64::total_cmp);
        let clear = |m: f64| d.iter().filter(|v| **v >= m).count() as f64 / d.len() as f64;
        println!(
            "{w}: {} lines, median {} m, clear at 40, 60, 100 m: {:.2}, {:.2}, {:.2}",
            d.len(),
            d[d.len() / 2],
            clear(40.0),
            clear(60.0),
            clear(100.0)
        );
        worst = worst.max(clear(60.0));
    }
    assert!(
        worst <= 0.12,
        "a wood is seen through at 60 m: {worst:.2} of its lines clear"
    );
}

#[test]
fn the_valley_s_west_pass_wall_stands_in_place_of_the_test_edge_s() {
    // W10 1.2 and 4.5: in the first build the valley's West Pass wall and gateway replace the
    // test edge's 26 West Pass rows (22 stretches on border.qh_mv from s 1,084 to 1,437 m and
    // the shut gate's two posts and two leaves); the beck's, the moor road gate's and the
    // north-east corner's stay.
    let near_pass = |b: &Built, kind: &str| {
        b.things
            .solids
            .iter()
            .filter(|p| p.kind == kind)
            .filter(|p| {
                let s = super::things::Stand::of(&p.solid);
                super::super::geom::dist(s.fp.c, [1576.5, 3000.1]) < 250.0
            })
            .count()
    };
    let (pair, first) = (super::super::tests::pair(), first());
    assert!(near_pass(pair, "field wall") > 0 && near_pass(pair, "edge gate") == 4);
    assert_eq!(
        (
            near_pass(first, "field wall"),
            near_pass(first, "edge gate")
        ),
        (0, 0)
    );
    assert!(near_pass(first, "pass wall") > 0);
    let count = |b: &Built, kind: &str| b.things.solids.iter().filter(|p| p.kind == kind).count();
    // The valley's own two field walls (the south-west tip's 20 stretches, the south-east
    // slot's 9) are field walls too.
    assert_eq!(
        count(pair, "field wall") + 29 - count(first, "field wall"),
        22
    );
    assert_eq!(count(pair, "edge gate") - count(first, "edge gate"), 4);
}

#[test]
fn every_spawn_of_the_valley_stands_clear_of_every_solid() {
    // W10 6.6: a rest place's spawn that falls on a solid moves out along its ray to the first
    // clear place; on the land as built the props' colliders count (the benches by the
    // campfires): no spawn's body meets a solid.
    let b = first();
    let solids: Vec<gm_land::Solid> = b.things.solids.iter().map(|p| p.solid.clone()).collect();
    let mut caught = Vec::new();
    let mut n = 0;
    for e in b.places.iter().filter(|e| e.classname() == "gm_spawn") {
        let o = e.origin().unwrap();
        let o = [f64::from(o.x), f64::from(o.y), f64::from(o.z)];
        n += 1;
        if solids.iter().any(|s| super::body_meets(s, o)) {
            caught.push(o);
        }
    }
    println!("{n} spawns, {} in a solid", caught.len());
    assert!(caught.is_empty(), "{caught:?}");
}
