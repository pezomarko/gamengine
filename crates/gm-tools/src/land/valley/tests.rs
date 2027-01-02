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
        build_first(
            &pair_dir(),
            &valley_dir(),
            table(),
            &maps_dir(),
            &maps_dir().join("../../content"),
        )
        .expect("the first build")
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
    // Two rows are the land's since the mountains' relief (G13, 2026-12-27), on the east
    // wall's face 16 and 20 m beyond the hollow fill under it, where the face rises 4 to 5 m a
    // metre and no body stands: (133632, 78464) 38978 to 38976 and (133760, 78464) 41606 to
    // 41590 quarter units (the relief growing in from nothing at the face's foot). Eight
    // more are the land's since the west wall's face took the relief (G14, 2026-12-27): the
    // valley's natural ground 1,660 to 1,740 m east, on the face between its border with
    // Quarry Hills and its floor, where no body walks (the test below that nothing walked on
    // moves keeps it), moved by -10.7 to +61.2 m. Eight more are the land's since the Old
    // Quarry's shape (G19, 2026-12-27, `[quarry_shape]`): six behind its back wall on the hill
    // raised there (+0.3 to +13.7 m), two at a step's foot where W5's toe is cut away (-2.3 m).
    // Twenty more since the door's way (G19, `[door_way]`): the Dungeon Road into the cutting,
    // whose crest of 255.5 m is cut down to a floor of 252.5 m (-1.0 to -2.9 m). Fourteen
    // more since the stream's flat bed was widened to a cell (TB-88, `[stream]
    // bed_half_min_m`): three across the stream at the monastery (-0.27 to +0.16 m) and eleven
    // through the Spring's hollow, on the wider channel's bed and banks (-0.06 to -0.57 m).
    // Nine more since the Spring's shelf stands over the Leap (TB-232, `[spring] shelf
    // over_flight_m`): through the Spring on the shelf beyond the line (+2.3 to +7.0 m).
    // Since the new ground (TB-194 to TB-196, 2026-12-30) and the strong hills (TB-198,
    // 2026-12-31) the table is the generator's own record where they moved it: 343 rows of
    // natural ground are the relief's (their heights and `v_relief` written from the first
    // build), and four by the training ground's terraces the moved road's and the court's.
    // Since the old training ground is cleared from the heart (TB-200, 2026-12-31) five more:
    // the road from the Narrows over its last 25 m, 0.08 to 0.14 m lower, now that it ends at
    // the heart's street's level of its own and not at the Yard's pad 3 m short of its end.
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
/// every node's quarter units and tag), in the directory `GM_VALLEY_REF` names. Retired on
/// 2026-12-30: since the new ground (`relief.rs`, TB-194 to TB-196) the valley's ground is no
/// longer the design study's, rule for rule.
#[test]
#[ignore = "retired 2026-12-30 (the new ground is not the design study's); needs the reference's dump of the first build (GM_VALLEY_REF)"]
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
    let mut kerb: Vec<f64> = Vec::new();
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
        } else if t[n] == tag::FISHPOND && got > q[n] {
            // The fishpond's ground raised at its kerb (docs/WORLD.md 16, "Water a body walks
            // out of"): the one difference of the valley's from the reference's.
            kerb.push(f64::from(got - q[n]) / 128.0);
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
    kerb.sort_by(f64::total_cmp);
    println!(
        "the valley's {nodes} nodes: {same} the reference's to the quarter unit, {} raised at \
         the fishpond's kerb (by {:.2} to {:.2} m), {} otherwise ({by:?}); {tags} of the same \
         tag\n{}",
        kerb.len(),
        kerb.first().copied().unwrap_or_default(),
        kerb.last().copied().unwrap_or_default(),
        nodes - same - kerb.len(),
        lines.join("\n")
    );
    assert_eq!(same + kerb.len(), nodes);
    assert!(kerb.len() < 100, "{} nodes at the fishpond", kerb.len());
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
    // Country's line as the first build has it (FIXED_IN_LAKE_COUNTRY). Two are the land's
    // since the stream's bed was widened to a cell (TB-88): the stream's bed under the
    // footbridge (289.32 m, under its reach's level now; it was 289.89, over it) and the
    // Captain's hollow 6 m off the stream's line, on its bank (329.66; it was 329.84). And the
    // Spring's shelf beyond the line since it stands over the Leap (TB-232): 363.12 m (360.0).
    // The Gateway, the Training Yard and the rings' ground are the training ground's in the
    // monastery's wall since the old site is cleared (TB-200): 285.0, 285.0 and 288.0 m.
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
    // 15 since 2026-12-30: the training ground's pads (`training_yard`, `training_rings`),
    // added to `[levels]` by TB-196; 13 since the heart's `yard` and `rings` went with the old
    // site (TB-200, 2026-12-31); 14 since the porter's lodge's pad (TB-298, 2027-01-02); 15
    // since the masters' shelter's (TB-299, the same day); 16 since the infirmary's (TB-301);
    // 17 since the barn's (TB-300).
    assert_eq!(keys.len(), 17, "{keys:?}");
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
    // On cells of 4 m a stream 4 to 6 m wide, its flat bed 1.3 to 3.3 m, was a chain of
    // pools: water stands where the ground's triangles dip under the level (611 nodes of
    // the reference's, one every 4.5 m of the stream). Since its flat bed is at least 1.5 m
    // each side of the line (TB-88) a reach is one piece but for slivers at weir ends (the
    // first three are whole); the tail race has none (the reference's levels hold two nodes
    // of the race, both of its head).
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
    for k in [
        "pool",
        "pond",
        "fishpond",
        "stream.00",
        "stream.01",
        "stream.02",
    ] {
        assert!(keys.contains(&k), "no {k}");
    }
}

#[test]
fn the_pieces_stand_where_their_tables_say_and_on_their_pads() {
    // W10 5.2: the church, the cloister, the smithy and (since TB-298) the porter's lodge at
    // their origins, bounds on the land's
    // 128 u grid; until a piece's map is built the land is whole there, its pad level ground
    // at the piece's floor.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let ps = super::piece_places(v).unwrap();
    let names: Vec<&str> = ps.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "church",
            "cloister",
            "smithy",
            "porter_lodge",
            "masters_shelter",
            "infirmary",
            "monastery_barn"
        ]
    );
    assert_eq!(ps[0].offset, [102912, 115008, 9408]);
    assert_eq!(
        (ps[0].mins, ps[0].maxs),
        ([-128, -704, -128], [2816, 704, 704])
    );
    assert_eq!(ps[1].offset, [96000, 115712, 9440]);
    assert_eq!(ps[2].offset, [75904, 74752, 6480]);
    // The porter's lodge (2027-01-02, TB-298) on its own pad, the outer court's level.
    assert_eq!(ps[3].offset, [92544, 106496, 8960]);
    assert_eq!((ps[3].mins, ps[3].maxs), ([0, 0, -128], [384, 384, 256]));
    // The masters' shelter (2027-01-02, TB-299) on its own pad, on the bank between the
    // Yard's terrace and the rings', after both: at the bounds' south edge's height.
    assert_eq!(ps[4].offset, [93184, 112640, 9162]);
    assert_eq!((ps[4].mins, ps[4].maxs), ([0, 0, -128], [384, 256, 768]));
    // The infirmary (2027-01-02, TB-301) on its own pad at the outer court's level.
    assert_eq!(ps[5].offset, [91648, 107776, 8960]);
    assert_eq!((ps[5].mins, ps[5].maxs), ([0, 0, -128], [512, 1408, 640]));
    // The monastery's barn (2027-01-02, TB-300) on its own pad at the model's floor.
    assert_eq!(ps[6].offset, [92032, 110336, 9112]);
    assert_eq!((ps[6].mins, ps[6].maxs), ([0, 0, -128], [512, 1408, 512]));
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
fn the_valley_s_trees_are_its_table_s_by_rule() {
    // `trees.csv`: every rule's count by model, the land's own (since the forest by default,
    // TB-207, 2026-12-31; until then the reference's, W13 4.1, trees13.mjs, at its table's
    // understorey of 40 a hectare, and the land's at 150). The count against the cap of 65,536
    // a zone. `GM_VALLEY_TREES` writes every tree (rule, x, y, model) to that file.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let (decided, _) = valley_trees();
    if let Ok(out) = std::env::var("GM_VALLEY_TREES") {
        let rows: Vec<String> = decided
            .trees
            .iter()
            .map(|t| {
                format!(
                    "{},{:.2},{:.2},{}",
                    t.rule, t.at[0], t.at[1], decided.models[t.model].key
                )
            })
            .collect();
        std::fs::write(out, rows.join("\n")).unwrap();
    }
    let got = super::trees::counts(&decided);
    let text = std::fs::read_to_string(v.dir.join("trees.csv")).unwrap();
    let mut off = Vec::new();
    let mut want_all = 0;
    let mut listed = std::collections::BTreeSet::new();
    for row in text.lines().skip(1) {
        let c = quoted(row);
        let want: usize = c[2].parse().unwrap();
        want_all += want;
        listed.insert((c[0].clone(), c[1].clone()));
        let have = got.get(&(c[0].clone(), c[1].clone())).copied().unwrap_or(0);
        if have != want {
            off.push(format!("{} {}: {have} against {want}", c[0], c[1]));
        }
    }
    for ((r, m), n) in &got {
        if !listed.contains(&(r.clone(), m.clone())) {
            off.push(format!("{r} {m}: {n}, not in the table"));
        }
    }
    let tall = decided
        .trees
        .iter()
        .map(|t| decided.models[t.model].height_m * t.scale)
        .fold(0.0f64, f64::max);
    println!(
        "{} trees against the table's {want_all}, the tallest {tall:.1} m; off: {off:?}\nthe table \
         as the land has it:\nrule,model,count\n{}",
        decided.trees.len(),
        got.iter()
            .map(|((r, m), n)| format!("\"{r}\",{m},{n}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(off.is_empty(), "{off:?}");
    assert!(decided.trees.len() < 65_536);
}

#[test]
fn the_precinct_orchard_keeps_its_way_and_its_sights() {
    // Board card TB-287 (2027-01-01): the orchard along the way from the court to the church,
    // `[scatter] precinct_orchard`: every tree an orchard tree, more than 9 m from the way's
    // centre line (its formation's 3 m and the trees' keep of 6 m), outside every sight it
    // keeps open (the court's to the church's west front, V12's to the front and the tower),
    // and most of them on the way's north-west side.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let (t, _) = valley_trees();
    let way = v.pts(&["roads", "precinct_church", "points_m"]).unwrap();
    let sights = super::trees::orchard_sights(v).unwrap();
    let orchard: Vec<&super::trees::Tree> = t
        .trees
        .iter()
        .filter(|r| r.rule == "precinct orchard")
        .collect();
    // And off the worn track to the cloister drawn after it (TB-338; the cure of 2027-01-02).
    let track = v.pts(&["court_ways", "track_m"]).unwrap();
    let track_off = v
        .f64(&["scatter", "precinct_orchard", "track_off_m"])
        .unwrap();
    let (mut left, mut near) = (0, f64::MAX);
    for r in &orchard {
        assert_eq!(t.models[r.model].key, "orchard_tree");
        let off = track
            .windows(2)
            .map(|w| super::trees::to_segment(r.at, w[0], w[1]))
            .fold(f64::MAX, f64::min);
        assert!(
            off > track_off,
            "an orchard tree {off:.2} m from the track to the cloister at {:?}",
            r.at
        );
        let (d, w) = way
            .windows(2)
            .map(|w| (super::trees::to_segment(r.at, w[0], w[1]), w))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        near = near.min(d);
        assert!(
            d > 9.0,
            "an orchard tree {d:.1} m from the way at {:?}",
            r.at
        );
        for [e, a, c] in &sights {
            assert!(
                !super::trees::in_sight(r.at, *e, *a, *c, 2.0),
                "an orchard tree in the sight from {e:?} at {:?}",
                r.at
            );
        }
        // On the way's left (the north-west): by the side of its nearest stretch.
        let (a, c) = (w[0], w[1]);
        if (c[0] - a[0]) * (r.at[1] - a[1]) - (c[1] - a[1]) * (r.at[0] - a[0]) > 0.0 {
            left += 1;
        }
    }
    println!(
        "the precinct's orchard: {} trees, {left} north-west of the way, the nearest {near:.1} m from it",
        orchard.len()
    );
    assert!(orchard.len() >= 60, "{} trees", orchard.len());
    assert!(left * 4 >= orchard.len() * 3);
}

#[test]
fn the_valley_s_strewn_things_are_its_table_s_by_rule() {
    // W14's rules (`dressing14.mjs`): every rule's count by model, the rules' own draws (before
    // the land's own facts: the sills, the water as the land holds it, a thing met by another)
    // with the land's trees, against `dressing-strewn.csv`; the valley's instances by rule
    // under the cap of 65,536 a zone. The table is the land's own since the forest by default
    // (TB-207, 2026-12-31): until then the designer's, drawn with the reference's trees (40 a
    // hectare of understorey), 4,421 things since the strong hills.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let vg = b.vground.as_ref().unwrap();
    let water = super::water::levels(&b.ground, v, vg).unwrap().level;
    let table0 = super::things::solids(v, &|_, _, z0, z1| Ok((z0, z1))).unwrap();
    let fps: Vec<_> = table0.iter().map(|(_, fp)| *fp).collect();
    let pieces = super::piece_places(v).unwrap();
    let kinds = super::kinds::ValleyKinds::new(&b.inputs, v, vg, water.clone()).unwrap();
    let rows = super::dressing::rows(v).unwrap();
    let waters = super::water::bodies(&b.ground, &b.heights, v, vg).unwrap();
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    let sills = super::water::sills(v, vg, &surf).unwrap();
    let land = super::strewn::Land {
        inp: &b.inputs,
        g: &b.ground,
        h: &b.heights,
        vg,
        water: &water,
        waters: &waters,
        sills: &sills,
        kinds: &kinds,
    };
    let (trees, _) = valley_trees();
    let spots: Vec<[f64; 2]> = super::trees::spots(&trees);
    let strewn = super::strewn::strew(v, &land, &fps, &pieces, &rows, &spots, table()).unwrap();
    let text = std::fs::read_to_string(v.dir.join("dressing-strewn.csv")).unwrap();
    let want: Vec<(String, String, usize)> = text
        .lines()
        .skip(1)
        .map(|r| {
            let c = quoted(r);
            (c[0].clone(), c[1].clone(), c[2].parse().unwrap())
        })
        .collect();
    let mut off = Vec::new();
    for (r, m, n) in &want {
        let have = strewn
            .drawn
            .get(&(r.clone(), m.clone()))
            .copied()
            .unwrap_or(0);
        if have != *n {
            off.push(format!("{r} {m}: {have} against {n}"));
        }
    }
    for ((r, m), n) in &strewn.drawn {
        if !want.iter().any(|w| &w.0 == r && &w.1 == m) {
            off.push(format!("{r} {m}: {n}, not in the table"));
        }
    }
    let drawn: usize = strewn.drawn.values().sum();
    println!(
        "with the land's {} trees: {drawn} drawn against the table's {}, {} kept; off: {off:?}; \
         left out: {:?}; the valley's instances {} of 65,536\nthe table as the land has it:\n\
         rule,model,count\n{}",
        trees.trees.len(),
        want.iter().map(|w| w.2).sum::<usize>(),
        strewn.things.len(),
        strewn.left,
        trees.trees.len() + strewn.things.len() + rows.len(),
        strewn
            .drawn
            .iter()
            .map(|((r, m), n)| format!("{r},{m},{n}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(off.is_empty(), "{off:?}");
    assert!(trees.trees.len() + strewn.things.len() + rows.len() < 65_536);
}

#[test]
fn the_forest_at_eye_height_by_its_trunks_bushes_and_ferns() {
    // The designer's test (W13 4.3, canopy13.mjs), restated for the forest (TB-207, docs/WORLD.md
    // 16): 300 level lines of sight at 1.44 m (a body's eye) from points of the forest inside
    // its edge band, in each of the five woods of before, stopped by the trunks (taller than the
    // eye) and the bushes (a disc of 0.8 of their crown), or by the ground. Until 2026-12-31 a
    // wood closed at eye height on the land (150 a hectare of understorey: a tenth of the lines
    // clear at 60 m, W13's 6 to 11 %); the forest's count places 44 trunks and 6 bushes a
    // hectare, and what closes it at eye height is the understorey that stops nobody, the
    // client's. So the land's share, `LAND_60`: the trunks stop most lines and leave a quarter
    // open at 60 m (measured on the first build of TB-207: 0.25 to 0.31, the median line 27 to
    // 36 m; since the clumps, TB-208, 61 living trees a hectare in stands: 0.17 to 0.24, the
    // median line 20.5 to 29 m). Since 2027-01-01 (TB-209) also with the ferns the client grows
    // on the woods' floor, `GROWN_60`: at their own size (0.7 to 1.1 m, 0.07 a square metre)
    // a fern stands over the eye only on ground that rises, and the cover grows to 40 m, so
    // the land's 0.17 to 0.24 becomes 0.15 to 0.22 (the median line 15 to 23 m).
    const LAND_60: [f64; 2] = [0.15, 0.45];
    const GROWN_60: [f64; 2] = [0.12, 0.40];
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
    let forest = super::forest::Forest::new(&b.inputs, v, vg).unwrap();
    let raster = super::forest::Raster::new(&forest, &b.ground, &b.heights, vg, &water);
    let edge_m = v.f64(&["forest", "edge", "width_m"]).unwrap();
    let inside = |x: f64, y: f64| {
        raster
            .at(&b.ground, x, y)
            .is_some_and(|k| raster.wood[k] && raster.to_edge[k] > edge_m)
    };
    // The client's ferns (TB-209, 2027-01-01): what it grows about the eye from the kind of
    // ground by the content's table (`land/cover.rs`, CONTENT.md 17), by the same hash of
    // the cell (`gm_content::cover::cell_hash`), its density at the distance and its rise
    // over the last 4 m. A fern stops a level line where its dome stands over the eye: its
    // height at its foot, falling as a paraboloid to its spread's edge. The client's eye is
    // the camera's, not the body's; on ground steeper than the table's, beside water and in
    // a solid's box it grows nothing, which the test does not ask (the lines' points are a
    // wood's floor).
    use gm_content::cover as cv;
    let cover = cv::Table::parse(
        &std::fs::read_to_string(valley_dir().join("../../content").join(cv::FILE)).unwrap(),
    )
    .unwrap();
    // The cover's models that may stand over the eye: those the land's models table knows
    // (their height and crown at scale 1), each with its shape: a bush stops a line within 0.8
    // of its crown as the land's bushes do, a fern within its dome.
    let tall: Vec<Option<(&super::trees::Model, bool)>> = cover
        .models
        .iter()
        .map(|c| {
            t.models
                .iter()
                .find(|m| m.key == c.key)
                .map(|m| (m, m.key.starts_with("bush")))
        })
        .collect();
    let tiles: std::collections::HashMap<[i32; 2], &[u8]> = b
        .source
        .tiles
        .iter()
        .map(|(t, d)| (t.at(), d.kinds.as_slice()))
        .collect();
    let row_at = |x: f64, y: f64| -> Option<usize> {
        let (tx, ty) = ((x / 256.0).floor() as i32, (y / 256.0).floor() as i32);
        let i = ((x - f64::from(tx) * 256.0) / 4.0).floor() as usize;
        let j = ((y - f64::from(ty) * 256.0) / 4.0).floor() as usize;
        let k = *tiles.get(&[tx, ty])?.get(j * 64 + i)?;
        let key = &b.source.palette.get(usize::from(k))?.key;
        cover.ground.iter().position(|g| &g.kind == key)
    };
    let cell = f64::from(cover.cell_m);
    let area = cover.cell_m * cover.cell_m;
    // Where along the line from (x, y, eye) toward (dx, dy) the first fern stops it.
    let fern_stop = |x: f64, y: f64, eye: f64, dx: f64, dy: f64| -> Option<f64> {
        let reach = cover.ground.iter().map(|g| g.gone_m).fold(0.0, f32::max) as f64;
        let rmax = tall
            .iter()
            .zip(&cover.models)
            .filter_map(|(m, c)| m.map(|(m, _)| m.crown_m / 2.0 * f64::from(c.scale[1])))
            .fold(0.0, f64::max);
        if rmax == 0.0 {
            return None;
        }
        let (ex, ey) = (x + dx * reach, y + dy * reach);
        let lo = |a: f64, b: f64| ((a.min(b) - rmax) / cell).floor() as i32;
        let hi = |a: f64, b: f64| ((a.max(b) + rmax) / cell).floor() as i32;
        let mut best: Option<f64> = None;
        for i in lo(x, ex)..=hi(x, ex) {
            for j in lo(y, ey)..=hi(y, ey) {
                let (cxm, cym) = (
                    (f64::from(i) + 0.5) * cell - x,
                    (f64::from(j) + 0.5) * cell - y,
                );
                if (cxm * dy - cym * dx).abs() > rmax + cell || cxm * dx + cym * dy < -rmax - cell {
                    continue;
                }
                let share = cv::cell_unit(cv::cell_hash(i, j, cv::SALT_SHARE));
                let fx = (f64::from(i) + f64::from(cv::cell_unit(cv::cell_hash(i, j, cv::SALT_X))))
                    * cell;
                let fy = (f64::from(j) + f64::from(cv::cell_unit(cv::cell_hash(i, j, cv::SALT_Y))))
                    * cell;
                let Some(row) = row_at(fx, fy) else { continue };
                let g = &cover.ground[row];
                if share >= g.feet * area {
                    continue;
                }
                let off = f64::from(cv::KEEP_OFF_M);
                if [(off, 0.0), (-off, 0.0), (0.0, off), (0.0, -off)]
                    .iter()
                    .any(|(ox, oy)| row_at(fx + ox, fy + oy).is_none())
                {
                    continue;
                }
                let whole: f32 = g.grows.iter().map(|(_, s)| s).sum();
                let pick = cv::cell_unit(cv::cell_hash(i, j, cv::SALT_PICK));
                let mut sum = 0.0;
                let model = g
                    .grows
                    .iter()
                    .find(|(_, s)| {
                        sum += s / whole.max(1e-6);
                        pick < sum
                    })
                    .or(g.grows.last())
                    .and_then(|(k, _)| cover.models.iter().position(|m| &m.key == k));
                let Some((mi, Some((tm, bush)))) = model.map(|mi| (mi, tall[mi])) else {
                    continue;
                };
                let range = cover.models[mi].scale;
                let scale = f64::from(
                    range[0]
                        + (range[1] - range[0])
                            * cv::cell_unit(cv::cell_hash(i, j, cv::SALT_SCALE)),
                );
                let fz = gz(fx, fy);
                let d = ((fx - x).powi(2) + (fy - y).powi(2) + (fz - eye).powi(2)).sqrt() as f32;
                let appears = cover.appears_m(g, share / area);
                if d >= appears {
                    continue;
                }
                let risen = f64::from(((appears - d) / cv::GROW_M).min(1.0));
                let hh = tm.height_m * scale * risen;
                let rr = tm.crown_m / 2.0 * scale * risen;
                let e = eye - fz;
                if hh <= e {
                    continue;
                }
                let r_eff = if bush {
                    rr * 0.8
                } else {
                    rr * (1.0 - e / hh).sqrt()
                };
                let (rx, ry) = (fx - x, fy - y);
                let along = rx * dx + ry * dy;
                let across = (rx * dy - ry * dx).abs();
                if along <= 0.0 || across >= r_eff {
                    continue;
                }
                let at = (along - (r_eff * r_eff - across * across).sqrt()).max(0.5);
                best = Some(best.map_or(at, |b2: f64| b2.min(at)));
            }
        }
        best
    };
    let (mut least, mut most): (f64, f64) = (1.0, 0.0);
    let (mut least_g, mut most_g): (f64, f64) = (1.0, 0.0);
    for w in ["wood.04", "wood.05", "wood.06", "wood.07", "wood.08"] {
        let pts = b.inputs.pts(w).unwrap();
        let bb = super::lines::bbox(&pts);
        let (mut d, mut dg) = (Vec::new(), Vec::new());
        let mut k = 0;
        while d.len() < 300 && k < 20_000 {
            let [a, bv, c, _] = super::super::surface::draw(0x5743, k, 7);
            k += 1;
            let (x, y) = (bb[0] + a * (bb[1] - bb[0]), bb[2] + bv * (bb[3] - bb[2]));
            if !super::super::geom::in_poly(&pts, x, y) || !inside(x, y) {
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
            dg.push(fern_stop(x, y, eye, dx, dy).map_or(free, |f| f.min(free)));
        }
        d.sort_by(f64::total_cmp);
        dg.sort_by(f64::total_cmp);
        let clear =
            |d: &[f64], m: f64| d.iter().filter(|v| **v >= m).count() as f64 / d.len() as f64;
        println!(
            "{w}: {} lines, median {:.1} m, clear at 40, 60, 100 m: {:.2}, {:.2}, {:.2}; with the \
             ferns median {:.1} m, {:.2}, {:.2}, {:.2}",
            d.len(),
            d[d.len() / 2],
            clear(&d, 40.0),
            clear(&d, 60.0),
            clear(&d, 100.0),
            dg[dg.len() / 2],
            clear(&dg, 40.0),
            clear(&dg, 60.0),
            clear(&dg, 100.0)
        );
        least = least.min(clear(&d, 60.0));
        most = most.max(clear(&d, 60.0));
        least_g = least_g.min(clear(&dg, 60.0));
        most_g = most_g.max(clear(&dg, 60.0));
    }
    assert!(
        least >= LAND_60[0] && most <= LAND_60[1],
        "the forest's lines clear at 60 m by the land: {least:.2} to {most:.2}, not within {LAND_60:?}"
    );
    assert!(
        least_g >= GROWN_60[0] && most_g <= GROWN_60[1],
        "the forest's lines clear at 60 m with the ferns: {least_g:.2} to {most_g:.2}, not within \
         {GROWN_60:?}"
    );
}

/// The valley's trees by rule at the decided understorey, and the forest's rule they stand by.
fn valley_trees() -> (super::trees::Trees, super::forest::Forest) {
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
    (t, super::forest::Forest::new(&b.inputs, v, vg).unwrap())
}

#[test]
fn the_forest_holds_its_count() {
    // docs/WORLD.md 16, "the forest's count" (TB-204) and the orchestrator's word of 2026-12-31
    // (TB-208: the living trees spend the count up to the valley's line): the forest's old,
    // ordinary and dead trees each within a tree of `[forest] trees`' so many a hectare of its
    // area, the ten giants, the edge band within its most; the valley's placed things by rule
    // (the trees, the strewn things, the dressing, the buildings) under the line of 44,000.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let vg = b.vground.as_ref().unwrap();
    let (t, forest) = valley_trees();
    let water = super::water::levels(&b.ground, v, vg).unwrap().level;
    let ha =
        super::forest::Raster::new(&forest, &b.ground, &b.heights, vg, &water).hectares(&b.ground);
    let n = |rule: &str| t.trees.iter().filter(|tr| tr.rule == rule).count();
    let per = |k: &str| v.f64(&["forest", "trees", k]).unwrap();
    let edge = v.f64(&["forest", "edge", "most_trees"]).unwrap()
        + v.f64(&["forest", "edge", "most_bushes"]).unwrap();
    let (old, ordinary, dead) = (n("forest old"), n("forest"), n("forest dead"));
    let band = n("forest edge") + n("edge bushes");
    let mut by_size = std::collections::BTreeMap::<&str, usize>::new();
    for tr in t.trees.iter().filter(|tr| tr.rule.starts_with("forest")) {
        let h = t.models[tr.model].height_m * tr.scale;
        let size = match h {
            h if h < 12.0 => "under 12 m",
            h if h <= 20.0 => "12 to 20 m",
            h if h < 25.0 => "20 to 25 m",
            _ => "25 m and over",
        };
        *by_size.entry(size).or_default() += 1;
    }
    let placed = b
        .source
        .instances
        .iter()
        .filter(|i| {
            let (x, y) = (f64::from(i.at[0]) / 128.0, f64::from(i.at[1]) / 128.0);
            super::super::geom::in_poly(b.inputs.zone("mv").unwrap(), x, y)
        })
        .count();
    println!(
        "the forest {ha:.1} ha: {old} old ({:.1} a hectare), {ordinary} ordinary ({:.1}), {dead} \
         dead ({:.2}), {} giants, the edge band {band} (at most {edge}); the forest's trees by \
         height {by_size:?}; the valley's placed things {placed} of the line's 44,000",
        old as f64 / ha,
        ordinary as f64 / ha,
        dead as f64 / ha,
        n("giant")
    );
    for (got, k) in [
        (old, "old_ha"),
        (ordinary, "ordinary_ha"),
        (dead, "dead_ha"),
    ] {
        assert!(
            (got as f64 - per(k) * ha).abs() <= 1.0,
            "{k}: {got} against {:.0}",
            per(k) * ha
        );
    }
    assert_eq!(n("giant"), 10);
    assert!(band as f64 <= edge);
    assert!(placed < 44_000, "{placed} placed things");
}

#[test]
fn the_forest_keeps_its_clearings_the_ways_the_rides_and_the_places() {
    // docs/WORLD.md 16, forest by default (TB-207): every tree and bush of the forest's own
    // rules stands in the forest (no clearing, no way's or the stream's margin, no ride) and
    // `[forest] place_m` clear of every place's point; no tree of any rule stands on a bare
    // clearing (a camp's ground, a pass's inner ground, a hilltop, a glade), in a way's margin
    // but the stream's alders, or in a ride.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let (t, forest) = valley_trees();
    let s = &b.ground.sheet;
    let gz = |x: f64, y: f64| {
        let i = ((x - s.x0) / s.step).round() as usize;
        let j = ((y - s.y0) / s.step).round() as usize;
        f64::from(b.heights.q[s.idx(i, j)]) / 128.0
    };
    let place_m = v.f64(&["forest", "place_m"]).unwrap();
    let points: Vec<[f64; 2]> = b
        .places
        .iter()
        .filter(|e| !["gm_area", "gm_sound"].contains(&e.classname()))
        .filter_map(|e| e.origin())
        .map(|o| [f64::from(o.x) / 32.0, f64::from(o.y) / 32.0])
        .collect();
    let own = [
        "forest",
        "forest old",
        "forest dead",
        "forest edge",
        "edge bushes",
        "understorey",
    ];
    let (mut off, mut bare, mut margin, mut ride) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for tr in &t.trees {
        let [x, y] = tr.at;
        let site = forest.site(x, y, gz(x, y));
        if own.contains(&tr.rule.as_str()) {
            if site != super::forest::Site::Forest {
                off.push(format!("{} at ({x:.1}, {y:.1}): {site:?}", tr.rule));
            }
            if let Some(p) = points
                .iter()
                .find(|p| super::super::geom::dist(**p, tr.at) < place_m)
            {
                off.push(format!(
                    "{} at ({x:.1}, {y:.1}): by a place at {p:?}",
                    tr.rule
                ));
            }
        }
        match site {
            // The stream's alders follow the water, through a glade and the Narrows' ground.
            // The giants stand by their table, two of them on bare hilltops.
            super::forest::Site::Clearing(k)
                if tr.rule != "stream"
                    && tr.rule != "giant"
                    && ["camp", "pass", "hilltop", "glade"]
                        .contains(&forest.clearings[k].kind.as_str()) =>
            {
                bare.push(format!(
                    "{} at ({x:.1}, {y:.1}) in {}",
                    tr.rule, forest.clearings[k].key
                ));
            }
            super::forest::Site::Margin if tr.rule != "stream" => {
                margin.push(format!("{} at ({x:.1}, {y:.1})", tr.rule))
            }
            _ => {}
        }
        if ["forest old", "giant"].contains(&tr.rule.as_str()) && forest.low_wood(x, y, gz(x, y)) {
            off.push(format!("{} at ({x:.1}, {y:.1}): in low wood", tr.rule));
        }
        let top = t.models[tr.model].height_m * tr.scale;
        if forest.blocks(x, y, gz(x, y), top) {
            ride.push(format!("{} at ({x:.1}, {y:.1}), {top:.1} m", tr.rule));
        }
    }
    println!(
        "{} trees; the forest's own off: {off:?}\non a bare clearing: {bare:?}\nin a margin: \
         {margin:?}\nin a ride's line: {ride:?}",
        t.trees.len()
    );
    assert!(off.is_empty(), "{off:?}");
    assert!(bare.is_empty(), "{bare:?}");
    assert!(margin.is_empty(), "{margin:?}");
    assert!(ride.is_empty(), "{ride:?}");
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

/// The first build as a check reads it, made once.
fn first_view() -> &'static super::super::check::View {
    static VIEW: OnceLock<super::super::check::View> = OnceLock::new();
    VIEW.get_or_init(|| {
        let (files, _) = first().source.files().expect("the first build's files");
        super::super::check::View::of_files(&files).unwrap()
    })
}

/// The first build's world with its solids changed by `f` (a solid it gives none for is
/// taken away).
fn first_world_with(f: impl Fn(&gm_land::Solid) -> Option<gm_land::Solid>) -> gm_land::LandWorld {
    let view = first_view();
    gm_land::LandWorld::from_parts(gm_land::Parts {
        tiles: view
            .tiles
            .iter()
            .map(|(t, d, _)| {
                let mut d = d.clone();
                let mut solids = Vec::new();
                let mut looks = Vec::new();
                for (k, s) in d.solids.iter().enumerate() {
                    if let Some(n) = f(s) {
                        solids.push(n);
                        if let Some(l) = d.looks.get(k) {
                            looks.push(*l);
                        }
                    }
                }
                d.solids = solids;
                d.looks = looks;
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
fn the_first_build_passes_its_own_checks() {
    // The hardened check on the first build (docs/WORLD.md 16): every tile, no seam, every
    // hole under a piece (the North Gate's and the valley's three), no way out of the three
    // zones for a body that walks, crouches, drops off a ledge, or runs, jumps and crouches at
    // a barrier (the Narrows shut among them) or walks into its joints, none into another
    // zone but through the North Gate or the open West Pass; every place a body stands; the
    // roads' grades; the first build's counts.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let gates = super::open_gateways(v).unwrap();
    assert_eq!(gates.len(), 1, "the West Pass open, the Narrows shut");
    let t0 = std::time::Instant::now();
    let report = super::super::check::check_gated(
        first_view(),
        &b.inputs,
        &super::super::check::FIRST,
        &gates,
    );
    for l in &report.lines {
        println!("land check: {l}");
    }
    println!("land check: {:.1} s", t0.elapsed().as_secs_f64());
    assert!(report.faults.is_empty(), "{:#?}", report.faults);
    let mut r = super::super::check::Report::default();
    super::super::check::dressing(first_view(), &b.inputs, v, table(), &mut r).unwrap();
    for l in &r.lines {
        println!("land check: {l}");
    }
    assert!(r.faults.is_empty(), "{:#?}", r.faults);
}

#[test]
fn the_dressing_stands_where_its_table_says() {
    // W14's table (docs/WORLD.md 16): every row an instance of its model at its place, yaw and
    // scale; every solid it replaces gone, but the Narrows' shut gate and the passes' wall
    // stretches under the crags of their unwalkable ends (2026-12-27), which close the valley
    // and stay as the things' colliders, unseen; every prop it replaces gone; the
    // shrines' and the beacons' flames and lights moved to the candles' wicks and the baskets'
    // tops, the lights as far over the flames as before.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let rows = super::dressing::rows(v).unwrap();
    // W14's 83, the 231 tufts and stones at the yards' wall feet (G10, 2026-12-27) and the
    // 56 things of the camps, the Spring and the passes' walls (G11, the same day); the 235
    // of the heart: the Yard, the Gateway, the rings, the arch, the Green and the arrival
    // framed (G12, the same day); the 6 of G18 (the same day): the two new rest places' log
    // seats and the Dungeon's two standards at its cutting; the bell tower's date stone
    // (2026-12-30, TB-214). Since the old training ground is cleared from the heart (TB-200,
    // 2026-12-31) 330 fewer: the Yard's, the rings', the Gateway's and the arrival's (the
    // arch's and the Green's stay). 324 more since the training ground is dressed in the
    // monastery's wall (TB-201, 2026-12-31): the old site's 311 rows of its own carried there
    // (the arrival's framing of the heart left out), the Gateway's two banners and the
    // arrival's 11 (a cart and its load, stores, two fires, a shrine). 483 more since the herb
    // garden is planted (TB-286, 2027-01-01): 449 lengths of rows on six beds, 32 reeds in the
    // fishpond's margins, two hives; 704 lengths since the beds are stepped, a row runs its
    // bed's whole length and all eight beds are planted (TB-285); 629 lengths and things
    // since beds 7 and 8 have beans and grain, the grain's stooks and scarecrow, and the walks a
    // barrow and two baskets (TB-285). 12 more since the builders' yard at the church (TB-290,
    // 2027-01-02): the scaffold, the crane, cut stone, timber, a bench, a cart, lime, a bucket;
    // 24 more since the outer court is dressed (TB-290): benches, a trough, firewood, stores;
    // 21 more since the church road and the way to the cloister are marked (TB-290): 18
    // lanterns, two wayside crosses, a bench. 9 more since the court's first view is alive
    // (TB-351, 2027-01-02): the salt cart, its load and goods, a pot over a fire (the fire's
    // logs a prop, as the camps' are) and a bucket.
    assert_eq!(rows.len(), 1339);
    let models = &b.source.models;
    for r in &rows {
        let found = b.source.instances.iter().any(|i| {
            models[usize::from(i.model)] == r.model
                && i.at == [r.at[0] as i32 * 4, r.at[1] as i32 * 4, r.at[2] as i32 * 4]
                && i32::from(i.yaw) == ((r.yaw * 10.0).round() as i32).rem_euclid(3600)
                && i32::from(i.scale) == (r.scale * 1000.0).round() as i32
        });
        assert!(found, "line {}: no {} at {:?}", r.line, r.model, r.at);
    }
    let table0 = super::things::solids(v, &|_, _, z0, z1| Ok((z0, z1))).unwrap();
    let rep = super::dressing::replacing(&rows, &table0).unwrap();
    let gone: Vec<&super::things::Made> = table0
        .iter()
        .zip(&rep.solids)
        .filter(|(_, r)| **r)
        .map(|(m, _)| &m.0)
        .collect();
    assert_eq!(gone.len(), 53);
    let unseen = b
        .source
        .palette
        .iter()
        .position(|p| p.key == super::super::things::UNSEEN)
        .unwrap() as u8;
    // A replaced solid is not drawn: no solid of its corners and foot is drawn where it
    // stood.
    let kept: Vec<_> = gone.iter().filter(|m| m.closing).collect();
    assert_eq!(
        kept.len(),
        15,
        "the Narrows' shut gate and 14 stretches on the walls' unwalkable ends"
    );
    for m in &gone {
        let c = super::things::Stand::of(&m.solid).fp.c;
        let here: Vec<_> = b
            .things
            .solids
            .iter()
            .filter(|p| super::super::geom::dist(middle_m(&p.solid), c) < 0.01)
            .filter(|p| p.solid.base == m.solid.base && p.solid.corners == m.solid.corners)
            .collect();
        if m.closing {
            assert!(
                here.iter().all(|p| p.look.walls == unseen) && !here.is_empty(),
                "{:?}",
                m.names
            );
        } else {
            // Gone, or the same box as its thing's own collider, unseen (the wheel's volume is
            // its model's box to the unit).
            assert!(
                here.iter().all(|p| p.look.walls == unseen),
                "{:?} still stands",
                m.names
            );
        }
    }
    // The props gone, the lights moved.
    for r in &rows {
        for rep in &r.replaces {
            if let super::dressing::Replaced::Prop { model, at } = rep {
                assert!(
                    !b.places
                        .iter()
                        .any(|e| e.get("model") == Some(model.as_str())
                            && e.origin()
                                .is_some_and(|o| o.x as i64 == at[0] && o.y as i64 == at[1])),
                    "line {}: the {model} still stands",
                    r.line
                );
            }
        }
        if let Some(l) = &r.light {
            let at = |c: &str| {
                b.places
                    .iter()
                    .filter(|e| e.classname() == c)
                    .filter_map(|e| e.origin())
                    .find(|o| f64::from(o.x) == l.at[0] && f64::from(o.y) == l.at[1])
            };
            let (f, li) = (at("gm_flame").unwrap(), at("light").unwrap());
            assert_eq!(f64::from(f.z), l.at[2], "line {}", r.line);
            assert_eq!(li.z - f.z, 16.0, "line {}", r.line);
        }
    }
}

#[test]
fn the_buildings_stand_over_their_boxes() {
    // The houses' table (`buildings.csv`, docs/WORLD.md 16): every row whose model the pack
    // has an instance of it at its place, yaw and scale, drawn within 256 m; every box it
    // hides still a solid with its paints, drawn only beyond 256 m; no other solid drawn
    // only far; a row whose model the pack does not have yet left out.
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let rows = super::dressing::buildings(v).unwrap();
    let models = &b.source.models;
    let mut placed = 0;
    for r in &rows {
        let k = b.source.instances.iter().position(|i| {
            models[usize::from(i.model)] == r.model
                && i.at
                    == [
                        (r.at[0] * 4.0).round() as i32,
                        (r.at[1] * 4.0).round() as i32,
                        (r.at[2] * 4.0).round() as i32,
                    ]
        });
        if super::dressing::model(table(), &r.model).is_err() {
            assert!(k.is_none(), "line {}: {} placed", r.line, r.model);
            continue;
        }
        let k = k.unwrap_or_else(|| panic!("line {}: no {}", r.line, r.model));
        assert_eq!(b.source.within_m[k], r.reach_m);
        placed += 1;
    }
    assert!(placed >= 18, "{placed}");
    let table0 = super::things::solids(v, &|_, _, z0, z1| Ok((z0, z1))).unwrap();
    let have: Vec<_> = rows
        .iter()
        .filter(|r| super::dressing::model(table(), &r.model).is_ok())
        .cloned()
        .collect();
    let hidden = super::dressing::hiding(&have, &table0).unwrap();
    let far: Vec<&super::super::things::Placed> =
        b.things.solids.iter().filter(|p| p.beyond_m > 0).collect();
    assert_eq!(far.len(), hidden.iter().filter(|h| **h).count());
    // A building's row may name its reach (the bell tower's 1,200 m): each hidden box is drawn
    // only beyond its own building's.
    let reaches = super::dressing::hidden_reaches(&have, &table0).unwrap();
    for (i, ((m, _), h)) in table0.iter().zip(&hidden).enumerate() {
        if !h {
            continue;
        }
        let c = super::things::Stand::of(&m.solid).fp.c;
        let p = far
            .iter()
            .find(|p| {
                super::super::geom::dist(middle_m(&p.solid), c) < 0.01
                    && p.solid.corners == m.solid.corners
            })
            .unwrap_or_else(|| panic!("{:?} is not drawn only far", m.names));
        assert_eq!(p.beyond_m, reaches[i]);
        assert_ne!(
            b.source.palette[usize::from(p.look.walls)].key,
            super::super::things::UNSEEN,
            "{:?} keeps its paints",
            m.names
        );
    }
}

#[test]
fn a_thing_in_a_solid_on_a_way_in_the_water_or_in_another_is_found() {
    // The dressing's check with four things planted, as the designer's own self-test plants
    // them: a boulder in the mill's house, one on the abbey path, one in the mill pond, and a
    // second shrine on the first row's.
    use super::super::check::{Report, View, dressing};
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let (files, _) = b.source.files().unwrap();
    let mut view = View::of_files(&files).unwrap();
    let boulder = b.source.models.iter().position(|m| m == "boulder").unwrap() as u8;
    let mill = b
        .things
        .solids
        .iter()
        .find(|p| p.kind == "mill" && p.solid.roof != gm_land::solid::Roof::Flat)
        .map(|p| {
            let c = middle_m(&p.solid);
            (
                [c[0].round(), c[1].round()],
                p.solid.at[2] + p.solid.base / 4 + 40,
            )
        })
        .expect("the mill's house");
    let vg = b.vground.as_ref().unwrap();
    let path = vg
        .ways
        .iter()
        .find(|w| w.id.contains("abbey"))
        .unwrap_or(&vg.ways[0]);
    let on_path = path.pts[path.pts.len() / 2].map(f64::round);
    let pond = view
        .manifest
        .waters
        .iter()
        .find(|w| w.key.starts_with("pond"))
        .expect("the mill pond");
    let n = pond.outline.len() as f64;
    let mid = [
        (pond.outline.iter().map(|p| f64::from(p[0])).sum::<f64>() / n / 32.0).round(),
        (pond.outline.iter().map(|p| f64::from(p[1])).sum::<f64>() / n / 32.0).round(),
    ];
    let shrine = b
        .source
        .instances
        .iter()
        .find(|i| b.source.models[usize::from(i.model)] == "shrine")
        .copied()
        .unwrap();
    let put = |at: [f64; 2], z: i32, model: u8| gm_land::file::Instance {
        model,
        at: [(at[0] * 128.0) as i32, (at[1] * 128.0) as i32, z * 4],
        yaw: 0,
        scale: 1000,
    };
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    let gz = |p: [f64; 2]| (surf.quarters(p[0], p[1]) / 4.0) as i32;
    let planted = [
        put(mill.0, mill.1, boulder),
        put(on_path, gz(on_path), boulder),
        put(mid, gz(mid) - 8, boulder),
        shrine,
    ];
    view.tiles[0].1.instances.extend(planted);
    let mut r = Report::default();
    dressing(&view, &b.inputs, v, table(), &mut r).unwrap();
    for f in &r.faults {
        println!("{f}");
    }
    let found = |what: &str, at: [f64; 2]| {
        r.faults
            .iter()
            .any(|f| f.contains(what) && f.contains(&format!("({:.1}, {:.1} m)", at[0], at[1])))
    };
    assert!(found("inside a solid", mill.0), "the mill's house");
    assert!(found("on the way", on_path), "the path");
    assert!(found("in the water", mid), "the pond");
    let s = [
        f64::from(shrine.at[0]) / 128.0,
        f64::from(shrine.at[1]) / 128.0,
    ];
    assert!(found("inside a shrine", s), "the second shrine");
}

/// The middle of a solid's footprint, metres.
fn middle_m(s: &gm_land::Solid) -> [f64; 2] {
    super::things::Stand::of(s).fp.c
}

#[test]
fn a_gateway_left_open_or_a_low_stretch_is_found() {
    // Planted faults of the first build's own kinds: the Narrows' shut block taken away (the
    // flood walks out into Lake Country, a zone the first build does not have), and a
    // stretch of the West Pass wall 130 m from its open gateway lowered to 40 units over the
    // ground (a jump takes a body over it into the valley, away from the gate).
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let gates = super::open_gateways(v).unwrap();
    let block = b
        .things
        .solids
        .iter()
        .find(|p| {
            p.kind == "watch post"
                && super::super::geom::dist(middle_m(&p.solid), [2608.5, 1527.1]) < 1.0
        })
        .map(|p| p.solid.clone())
        .expect("the Narrows' shut block");
    let world = first_world_with(|s| (s != &block).then(|| s.clone()));
    let mut r = super::super::check::Report::default();
    let flood = super::super::check::reach(first_view(), &world, &b.inputs, &mut r).unwrap();
    drop(flood);
    println!("the Narrows open: {:?}", r.faults);
    assert!(
        r.faults.iter().any(|f| f.contains("the way out")),
        "the Narrows open is not found"
    );
    // A stretch of the West Pass wall far from its gateway, lowered.
    let far = b
        .things
        .solids
        .iter()
        .filter(|p| p.kind == "pass wall")
        .map(|p| {
            (
                super::super::geom::dist(middle_m(&p.solid), [1576.5, 3000.1]),
                p,
            )
        })
        .filter(|(d, _)| *d > 120.0 && *d < 140.0)
        .map(|(_, p)| p.solid.clone())
        .next()
        .expect("a West Pass stretch 130 m from its gateway");
    let at = middle_m(&far);
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    let ground = surf.quarters(at[0], at[1]) / 4.0;
    let mut low = far.clone();
    low.top = ((ground + 40.0 - f64::from(low.at[2])) * 4.0) as i32;
    let world = first_world_with(|s| Some(if s == &far { low.clone() } else { s.clone() }));
    let mut r = super::super::check::Report::default();
    let flood = super::super::check::reach(first_view(), &world, &b.inputs, &mut r).unwrap();
    let mut rb = super::super::check::Report::default();
    super::super::check::barriers_gated(
        first_view(),
        &world,
        &flood,
        |f| {
            super::super::geom::dist([(f.a[0] + f.b[0]) / 64.0, (f.a[1] + f.b[1]) / 64.0], at)
                < 30.0
        },
        &gates,
        &mut rb,
    );
    for l in &rb.lines {
        println!("the low stretch at ({:.0}, {:.0} m): {l}", at[0], at[1]);
    }
    assert!(
        rb.faults.iter().any(|f| f.contains("barriers:")),
        "the low stretch is not found"
    );
}

#[test]
fn every_place_of_the_first_build_is_reached_on_foot_from_the_first_spawns() {
    // W10 9.4 in the first build: from the valley's first spawns (the arrival, `first "1"`),
    // walking, crouching and dropping off ledges, every spawn (the rest places' among them),
    // post, sign and goal of the three zones stands on ground a body reaches.
    let b = first();
    let view = first_view();
    let world = super::super::check::world(view).unwrap();
    let first_spawn = b
        .places
        .iter()
        .find(|e| e.classname() == "gm_spawn" && e.get("first") == Some("1"))
        .and_then(|e| e.origin())
        .expect("the valley's first spawn");
    let mut r = super::super::check::Report::default();
    let flood = super::super::check::reach_from(
        view,
        &world,
        &b.inputs,
        [first_spawn.x, first_spawn.y],
        &mut r,
    )
    .unwrap();
    super::super::check::places(&view.places, &world, &flood, &mut r);
    for l in &r.lines {
        println!("from the first spawn: {l}");
    }
    assert!(r.faults.is_empty(), "{:#?}", r.faults);
}

#[test]
fn the_walk_of_the_loop_through_the_valley() {
    // W10 9.11 (`walk-loop-valley.csv`, W8's loop through the valley: road.qhE from the West
    // Pass gateway to the Green, the heart's street, road.eastN down to the Narrows), with
    // gm-core's own movement on the land read back from its files, at 64 and 20 ticks a
    // second, the body steered 4 m ahead on the loop: every tick in nothing, never falling,
    // never stopping. The Narrows is shut in the first build: the walk ends 8 m before its
    // gateway's block.
    use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
    use gm_core::trace::{CollisionWorld, Contents, Hull};
    let view = first_view();
    let world = super::super::check::world(view).unwrap();
    let text = std::fs::read_to_string(valley_dir().join("walk-loop-valley.csv")).unwrap();
    let mut route: Vec<glam::Vec2> = text
        .lines()
        .skip(1)
        .map(|l| {
            let c: Vec<f32> = l.split(',').take(3).map(|v| v.parse().unwrap()).collect();
            glam::Vec2::new(c[1], c[2])
        })
        .collect();
    let block = glam::Vec2::new(2608.5 * 32.0, 1527.1 * 32.0);
    while route.last().is_some_and(|p| p.distance(block) < 8.0 * 32.0) {
        route.pop();
    }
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
        println!(
            "the loop at {hz} ticks a second: {:.0} m in {time:.1} s, {:.0} u/s along it; slowest \
             half second {slowest:.0} u/s; farthest from its line {:.1} m; the largest drop \
             between two times on the ground {drop:.1} u",
            total / 32.0,
            total / time,
            off / 32.0
        );
        assert!(
            progress >= total - 16.0,
            "{hz} Hz: did not arrive: {progress} of {total}"
        );
        assert!(slowest > 250.0, "{hz} Hz: a stop: {slowest} u/s");
        assert!(
            off < 4.0 * 32.0,
            "{hz} Hz: off the loop by {} m",
            off / 32.0
        );
    }
}

#[test]
fn the_first_build_is_its_pin() {
    // The land is not committed; its pin is (docs/WORLD.md 16): the same inputs give these
    // bytes, the land's hash and every file's. The pin is of the land with the pieces whose
    // maps are built (all three since #252): a piece's map that changes moves it.
    let (files, hash) = first().source.files().unwrap();
    let pinned = std::fs::read_to_string(valley_dir().join("pin.txt")).unwrap();
    let diff = super::super::pin::differences(&pinned, &files, hash, 12);
    assert!(
        diff.is_empty(),
        "the first build is not its pin:\n{}",
        diff.join("\n")
    );
}

#[test]
fn the_first_build_s_bytes_by_zone() {
    // WORLD.md 11: the land's bytes a zone, packed and raw: the tiles that touch each zone
    // (a node every 16 m in it), a tile that touches two counted with each.
    let b = first();
    let (files, _) = b.source.files().unwrap();
    let s = &b.ground.sheet;
    let per = s.per_tile();
    let names: Vec<&str> = b.source.zones.iter().map(|z| z.key.as_str()).collect();
    let index: Vec<i8> = ["qh", "city", "mv"]
        .iter()
        .map(|z| b.inputs.zone_index(z).unwrap() as i8)
        .collect();
    let mut by = [(0usize, 0u64, 0u64); 3];
    let mut bare = (0usize, 0u64);
    for (tile, data) in &b.source.tiles {
        let at = tile.at();
        let (i0, j0) = super::super::heights::tile_nodes(s, at);
        let mut touch = [false; 3];
        for jb in (0..=per).step_by(4) {
            for ia in (0..=per).step_by(4) {
                let z = b.ground.zone[s.idx(i0 + ia, j0 + jb)];
                for (k, zi) in index.iter().enumerate() {
                    touch[k] |= z == *zi;
                }
            }
        }
        let path = gm_land::land::tile_file(at);
        let packed = files
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(0, |(_, bytes)| bytes.len() as u64);
        let raw = super::super::check::raw_bytes(tile, data);
        if !touch.iter().any(|t| *t) {
            bare.0 += 1;
            bare.1 += packed;
        }
        for k in 0..3 {
            if touch[k] {
                by[k].0 += 1;
                by[k].1 += packed;
                by[k].2 += raw;
            }
        }
    }
    for (k, (n, packed, raw)) in by.iter().enumerate() {
        println!("{}: {n} tiles, {packed} bytes packed, {raw} raw", names[k]);
    }
    println!("bare land: {} tiles, {} bytes packed", bare.0, bare.1);
    // W10 2.16 counts 135 tiles that touch the valley by every node; a node every 16 m
    // (the pair's rule, WORLD.md 15) finds 134.
    assert_eq!(by[2].0, 134);
}

#[test]
fn every_wood_has_its_far_canopy_shell() {
    // W13 5.2's shells, from the woods' placed trees (not the understorey, not the bushes):
    // the cells of 8 m within reach of their crowns, the outline's edges, the trees' mean
    // height, against the designer's table; every shell's block in its tile's file, of the
    // shells' paint, its every covered cell's corners topped over the ground.
    let b = first();
    // wood.04's since the quarry's hill and steep faces (G19, 2026-12-27): 19 trees fewer
    // behind the back wall (was 1,950 trees, 3,465 cells, 1,196 edges). The other four's since
    // the strong hills (TB-198, 2026-12-31): no tree grows on the hills' rock sides in them
    // (were 2,138, 2,150, 2,902 and 2,040 trees). Since the forest by default (TB-207,
    // 2026-12-31) the five outlines' shells are of the forest's trees inside them (43 a
    // hectare, where the woods had 70; were 1,931, 2,096, 2,085, 2,861 and 1,955 trees), until
    // the forest's own shells (TB-209). Since the clumps (TB-208, 2026-12-31) of its trees of
    // the shells' seven models in the clumps (were 973, 1,135, 1,134, 1,339 and 988 trees;
    // 2,536, 2,966, 2,919, 3,565 and 2,617 cells): the old trees, the giants, the birches, the
    // firs and the edge trees are no shell's yet (TB-209). Since the hills' tops and views and
    // the giants' rings (TB-261) the counts move a little (were 1,169, 1,329, 1,186, 1,538 and
    // 1,216 trees). Since the forest's own shells (TB-209, 2027-01-01) the old trees, birches,
    // firs and edge trees are the shells' too (were 1,177, 1,330, 1,178, 1,552 and 1,200 trees;
    // 2,387, 2,631, 2,467, 3,105 and 2,324 cells), and the forest outside the five woods has a
    // shell of its own, of the cells no wood's shell has. Since the stands' ages (TB-261,
    // 2027-01-01) the young stands' low trees and the old groves move them (were 1,658, 1,765,
    // 1,709, 2,010, 1,533 and 21,426 trees, 16.1 to 16.8 m in the woods, 15.8 in the forest).
    let want = [
        ("wood.04", 1815, 2862, 1416, 13.0),
        ("wood.05", 1571, 3412, 1202, 18.5),
        ("wood.06", 1734, 3131, 1542, 13.8),
        ("wood.07", 1938, 3845, 1808, 15.3),
        ("wood.08", 1612, 2806, 1326, 13.3),
        ("forest", 21429, 35070, 18108, 14.0),
    ];
    let (mut blocks, mut corners, mut under) = (0, 0, 0);
    let surf = super::super::surface::Surface::new(&b.ground.sheet, &b.heights);
    let paint = b
        .source
        .palette
        .iter()
        .position(|p| p.key == super::trees::SHELL_PAINT)
        .unwrap() as u8;
    for (tile, data) in &b.source.tiles {
        let [cx, cy] = tile.corner();
        for sh in &data.shells {
            blocks += 1;
            assert_eq!(sh.paint, paint);
            for k in 0..64 {
                if sh.cells & (1 << k) == 0 {
                    continue;
                }
                let (a, c) = (k % 8, k / 8);
                for (da, dc) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let v = sh.top[(c + dc) * 9 + a + da];
                    corners += 1;
                    let x = (cx + i64::from(sh.block[0]) * 2048 + (a + da) as i64 * 256) as f64;
                    let y = (cy + i64::from(sh.block[1]) * 2048 + (c + dc) as i64 * 256) as f64;
                    if f64::from(v) <= surf.quarters(x / 32.0, y / 32.0) {
                        under += 1;
                    }
                }
            }
        }
    }
    println!("{blocks} blocks, {corners} corners of covered cells, {under} not over the ground");
    assert_eq!(under, 0);
    // The counts, as the build says them (the notes).
    let note = b
        .things
        .notes
        .iter()
        .find(|n| n.starts_with("the woods' far canopy shells"))
        .unwrap();
    println!("{note}");
    for (w, trees, cells, edges, mean) in want {
        let part = note
            .split("; ")
            .find(|p| p.starts_with(w) || p.contains(&format!(" {w} ")))
            .unwrap();
        let n: Vec<f64> = part
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .filter_map(|t| t.parse().ok())
            .collect();
        let (gt, gc, ge, gm) = (
            n[n.len() - 4],
            n[n.len() - 3],
            n[n.len() - 2],
            n[n.len() - 1],
        );
        // Within 0.2% of the designer's counts (two trees of the 21,433 differ, 1.2 m of
        // rounding in the reference's stored places), the mean height to the decimetre.
        assert!((gt - f64::from(trees)).abs() <= 2.0, "{w}: {gt} trees");
        assert!((gc - f64::from(cells)).abs() <= 10.0, "{w}: {gc} cells");
        assert!((ge - f64::from(edges)).abs() <= 10.0, "{w}: {ge} edges");
        assert!((gm - mean).abs() < 0.051, "{w}: {gm} m");
    }
}

#[test]
fn every_water_s_bed_is_walked_out_of() {
    // The architect's answer 4 of 2026-12-25 (after TW3): the order's water is waded, every
    // bank a body can get into walked up but where a table says a wall. From every reached
    // triangle of a water's bed of the first build (the pair's river among them), gm-core's
    // own movement walks a body out at 64 and 20 ticks a second, no jump; the fishpond along
    // a way of open steps (its kerb a step over its shelf), not only at its corners; the
    // banks' triangles that are no floor only the pool's cliff (the table's) and the
    // bridges' abutments (the mill bridge at the pond's head, the City's South Bridge).
    let b = first();
    let view = first_view();
    let world = super::super::check::world(view).unwrap();
    let flood = super::super::check::reached(view, &world, &b.inputs).unwrap();
    let mut r = super::super::check::Report::default();
    let by = super::super::check::waters(&world, &flood, &mut r);
    for l in &r.lines {
        println!("{l}");
    }
    assert!(r.faults.is_empty(), "{:#?}", r.faults);
    for w in ["fishpond", "pond", "pool", "race.head", "river", "stream"] {
        let e = &by[w];
        assert!(e.wet > 0, "{w}: no bed reached");
        assert_eq!(e.out, [e.wet, e.wet], "{w}");
    }
    assert_eq!(by["fishpond"].straight, 0, "the fishpond's kerb");
    let steep: Vec<(&str, usize)> = by
        .iter()
        .map(|(k, e)| (k.as_str(), e.steep_banks))
        .collect();
    assert_eq!(
        steep,
        [
            ("fishpond", 0),
            ("pond", 1),
            // 58 since the Spring's shelf stands over the Leap (TB-232): the cliff's top over
            // the pool's far bank higher (49 until then).
            ("pool", 58),
            ("race.head", 0),
            ("river", 13),
            ("stream", 0)
        ]
    );
}

#[test]
fn a_kerb_too_high_to_step_out_over_is_found() {
    // A planted fault of the water check's kind: the fishpond's kerb raised 1 m (to 1.3 m
    // over its level ground, corners and all). A body still gets in (the flood's body that
    // jumps); none walks out.
    let b = first();
    let rect = [3066.0, 3114.0, 3345.0, 3365.0];
    let kerb = |s: &gm_land::Solid| {
        let (lo, hi) = s.bounds_quarters();
        let (lo, hi) = (lo.map(|v| v as f64 / 128.0), hi.map(|v| v as f64 / 128.0));
        lo[0] >= rect[0] - 1.0
            && hi[0] <= rect[1] + 1.0
            && lo[1] >= rect[2] - 1.0
            && hi[1] <= rect[3] + 1.0
            && (hi[2] - 273.8).abs() < 0.05
    };
    let n = first_view()
        .tiles
        .iter()
        .flat_map(|(_, d, _)| &d.solids)
        .filter(|s| kerb(s))
        .count();
    assert!(n >= 4, "the fishpond's kerb: {n} solids");
    let world = first_world_with(|s| {
        let mut s = s.clone();
        if kerb(&s) {
            s.top += 128;
        }
        Some(s)
    });
    let mut r = super::super::check::Report::default();
    let flood = super::super::check::reach(first_view(), &world, &b.inputs, &mut r).unwrap();
    let by = super::super::check::waters(&world, &flood, &mut r);
    let e = &by["fishpond"];
    println!(
        "the kerb raised: the fishpond's {} bed triangles, out {} and {}; first {:?}",
        e.wet,
        e.out[0],
        e.out[1],
        e.stuck.first()
    );
    assert!(
        r.faults
            .iter()
            .any(|f| f.contains("waters:") && f.contains("fishpond")),
        "the high kerb is not found: {:#?}",
        r.faults
    );
    assert!(by["fishpond"].out[0] < by["fishpond"].wet);
}

#[test]
fn a_body_walks_across_the_pair_s_river_and_up_its_far_bank() {
    // TW3's walk into the river (its case `river-west-bank`: from the street at (-700,
    // -24300) south into the river, then on south), with gm-core's own movement, W held and
    // no jump, at 64 and 20 ticks a second: the body drops 2.3 m onto the bed (the quay 1.5 m
    // over the designed surface, the water 0.9 m deep), crosses the 20 m bed and walks up
    // the south bank onto the quay.
    use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
    let world = super::super::check::world(first_view()).unwrap();
    for hz in [64.0f32, 20.0] {
        let mut st = PlayerState::new(glam::Vec3::new(-700.0, -24300.0, 600.0));
        let (mut t, mut low) = (0.0f32, f32::MAX);
        while t < 9.0 {
            let input = MoveInput {
                yaw: 270.0,
                forward: 1.0,
                ..Default::default()
            };
            player_move(&world, &MoveVars::QUAKE, &mut st, &input, 1.0 / hz);
            t += 1.0 / hz;
            low = low.min(st.origin.z);
        }
        let ground = world.ground_at(st.origin.x, st.origin.y).unwrap().height;
        println!(
            "{hz} ticks a second: the bed at {:.2} m, after 9 s at ({:.1}, {:.1} m) on the ground at \
             {:.2} m",
            (low - 24.0) / 32.0,
            st.origin.x / 32.0,
            st.origin.y / 32.0,
            ground / 32.0
        );
        assert!((low - 24.0 - 355.25).abs() < 1.0, "{hz}: not on the bed");
        assert!(
            st.origin.y < -26300.0 && st.on_ground,
            "{hz}: not over the far bank"
        );
        assert!(ground > 420.0, "{hz}: not up on the quay");
    }
}

/// A point's distance from a way's line and its signed distance (left of the way positive).
fn way_distance(pts: &[[f64; 2]], p: [f64; 2]) -> (f64, f64) {
    let mut best = (f64::MAX, 0.0);
    for w in pts.windows(2) {
        let (a, c) = (w[0], w[1]);
        let d = [c[0] - a[0], c[1] - a[1]];
        let l2 = d[0] * d[0] + d[1] * d[1];
        if l2 == 0.0 {
            continue;
        }
        let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
        let e = (p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t);
        if e < best.0 {
            let cross = d[0] * (p[1] - a[1]) - d[1] * (p[0] - a[0]);
            best = (e, if cross >= 0.0 { e } else { -e });
        }
    }
    best
}

#[test]
#[ignore = "a measurement for docs/WORLD.md 16 (the ways' edges), not a check: --nocapture"]
fn the_ways_by_cells_and_by_a_distance_a_node() {
    // Each of the valley's ways as the first build's cells paint it (a kind a cell, by its
    // south-west node), by its cells' middles, and by a signed distance a node interpolated
    // across the triangles: how much of its line lies over its own paint, and the area painted
    // wrong (the way's where none runs, or none where it does), every 0.25 m within 6 m of
    // its edge.
    let b = first();
    let view = first_view();
    let vg = b.vground.as_ref().unwrap();
    let s = &b.ground.sheet;
    let roads: Vec<u8> = view
        .manifest
        .palette
        .iter()
        .enumerate()
        .filter(|(_, p)| p.key == "bo_road" || p.key == "bo_gravel")
        .map(|(k, _)| k as u8)
        .collect();
    let tiles: std::collections::HashMap<[i32; 2], &gm_land::file::TileData> =
        view.tiles.iter().map(|(t, d, _)| (t.at(), d)).collect();
    let painted = |x: f64, y: f64| {
        let (tx, ty) = ((x / 256.0).floor() as i32, (y / 256.0).floor() as i32);
        let i = ((x - f64::from(tx) * 256.0) / 4.0).floor() as usize;
        let j = ((y - f64::from(ty) * 256.0) / 4.0).floor() as usize;
        tiles
            .get(&[tx, ty])
            .and_then(|d| d.kinds.get(j * 64 + i))
            .is_some_and(|k| roads.contains(k))
    };
    println!(
        "way: width m, length m; line over its paint %, longest stretch off it m; cells, their \
         area / the way's, farthest past the edge m; wrong m² a 100 m: by cells, by middles, \
         by a distance a node"
    );
    for (k, w) in vg.ways.iter().enumerate() {
        let len: f64 = w
            .pts
            .windows(2)
            .map(|p| super::super::geom::dist(p[0], p[1]))
            .sum();
        if len < 20.0 {
            continue;
        }
        let (mut on, mut all, mut run, mut longest) = (0usize, 0usize, 0.0f64, 0.0f64);
        for p in w.pts.windows(2) {
            let l = super::super::geom::dist(p[0], p[1]);
            let n = (l / 0.25).ceil().max(1.0) as usize;
            for q in 0..n {
                let t = q as f64 / n as f64;
                all += 1;
                if painted(
                    p[0][0] + (p[1][0] - p[0][0]) * t,
                    p[0][1] + (p[1][1] - p[0][1]) * t,
                ) {
                    on += 1;
                    run = 0.0;
                } else {
                    run += l / n as f64;
                    longest = longest.max(run);
                }
            }
        }
        let (mut cells, mut far) = (0usize, 0.0f64);
        for n in 0..b.ground.z.len() {
            if usize::from(vg.road_of[n]) == k + 1 && f64::from(vg.road_at[n]) <= w.half {
                cells += 1;
                let (i, j) = (n % s.w, n / s.w);
                for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    far = far.max(way_distance(&w.pts, [s.x(i + di), s.y(j + dj)]).0 - w.half);
                }
            }
        }
        let bb = super::super::geom::bounds(&w.pts);
        let m = w.half + 6.0;
        let node = |i: i64, j: i64| way_distance(&w.pts, [i as f64 * 4.0, j as f64 * 4.0]).1;
        let mut wrong = [0.0f64; 3];
        for cj in ((bb[2] - m) / 4.0).floor() as i64..=((bb[3] + m) / 4.0).floor() as i64 {
            for ci in ((bb[0] - m) / 4.0).floor() as i64..=((bb[1] + m) / 4.0).floor() as i64 {
                let middle = [ci as f64 * 4.0 + 2.0, cj as f64 * 4.0 + 2.0];
                let dm = way_distance(&w.pts, middle).0;
                if dm > m + 3.0 {
                    continue;
                }
                let d = [
                    node(ci, cj),
                    node(ci + 1, cj),
                    node(ci, cj + 1),
                    node(ci + 1, cj + 1),
                ];
                for q in 0..256 {
                    let (u, v) = (
                        (q % 16) as f64 / 16.0 + 1.0 / 32.0,
                        (q / 16) as f64 / 16.0 + 1.0 / 32.0,
                    );
                    let (x, y) = (ci as f64 * 4.0 + u * 4.0, cj as f64 * 4.0 + v * 4.0);
                    let dt = way_distance(&w.pts, [x, y]).0;
                    if dt > m {
                        continue;
                    }
                    let truth = dt <= w.half;
                    let di = if u >= v {
                        d[0] + (d[1] - d[0]) * u + (d[3] - d[1]) * v
                    } else {
                        d[0] + (d[3] - d[2]) * u + (d[2] - d[0]) * v
                    };
                    for (slot, got) in [painted(x, y), dm <= w.half, di.abs() <= w.half]
                        .into_iter()
                        .enumerate()
                    {
                        if got != truth {
                            wrong[slot] += 0.0625;
                        }
                    }
                }
            }
        }
        println!(
            "{}: {:.1}, {:.0}; {:.0}, {:.1}; {cells}, {:.2}, {:.1}; {:.0}, {:.0}, {:.0}",
            w.id,
            2.0 * w.half,
            len,
            100.0 * on as f64 / all.max(1) as f64,
            longest,
            cells as f64 * 16.0 / (len * 2.0 * w.half),
            far,
            wrong[0] * 100.0 / len,
            wrong[1] * 100.0 / len,
            wrong[2] * 100.0 / len
        );
    }
}

/// The first build as it stood before the mountains round the valley were shaped (G13): the
/// valley's `[mountains]` table taken out of its parameters, the rest as committed. Without
/// that table it is the first build itself.
fn first_without_mountains() -> &'static Built {
    static BASE: OnceLock<Option<Built>> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut v = super::Valley::load(&valley_dir()).unwrap();
        v.params.remove("mountains")?;
        let creatures = super::super::creatures(&maps_dir().join("../../content")).unwrap();
        Some(
            super::super::assemble(
                super::super::inputs::Inputs::load(&pair_dir()).unwrap(),
                Some(v),
                None,
                table(),
                &maps_dir(),
                Some(&creatures),
            )
            .expect("the first build without the mountains"),
        )
    })
    .as_ref()
    .unwrap_or_else(first)
}

/// What the land check's flood reaches on a build (from the fork, walking and dropping off
/// ledges, as `land check` floods it): for every cell of the sheet, whether either of its
/// triangles is reached.
fn reached_cells(b: &Built) -> Vec<bool> {
    let (files, _) = b.source.files().unwrap();
    let view = super::super::check::View::of_files(&files).unwrap();
    let world = super::super::check::world(&view).unwrap();
    let flood = super::super::check::reached(&view, &world, &b.inputs).unwrap();
    let s = &b.ground.sheet;
    let (c0, r0) = (
        (s.x0 / s.step).round() as i64,
        (s.y0 / s.step).round() as i64,
    );
    let mut out = vec![false; s.w * s.h];
    for j in 0..s.h - 1 {
        for i in 0..s.w - 1 {
            let (ci, cj) = (c0 + i as i64, r0 + j as i64);
            out[s.idx(i, j)] = flood.seen(ci, cj, false) || flood.seen(ci, cj, true);
        }
    }
    out
}

/// The nodes a body walks on: the corners of every reached cell, and `margin` nodes round
/// them.
fn walked_nodes(s: &super::super::ground::Sheet, cells: &[bool], margin: usize) -> Vec<bool> {
    let mut out = vec![false; s.w * s.h];
    for j in 0..s.h - 1 {
        for i in 0..s.w - 1 {
            if !cells[s.idx(i, j)] {
                continue;
            }
            for jj in j.saturating_sub(margin)..=(j + 1 + margin).min(s.h - 1) {
                for ii in i.saturating_sub(margin)..=(i + 1 + margin).min(s.w - 1) {
                    out[s.idx(ii, jj)] = true;
                }
            }
        }
    }
    out
}

/// The nodes a body walks on and their margin: three nodes (the rule's own 12 m at the sheet's
/// 4 m step; two until review RV10, 2026-12-27).
const WALKED_MARGIN: usize = 3;

/// The base's flood and the nodes it keeps (`WALKED_MARGIN` round every reached cell).
fn base_walked() -> &'static (Vec<bool>, Vec<bool>) {
    static WALKED: OnceLock<(Vec<bool>, Vec<bool>)> = OnceLock::new();
    WALKED.get_or_init(|| {
        let base = first_without_mountains();
        let cells = reached_cells(base);
        let keep = walked_nodes(&base.ground.sheet, &cells, WALKED_MARGIN);
        (cells, keep)
    })
}

/// The kept nodes whose height (quarter units) differs between two builds of one sheet.
fn moved_nodes(keep: &[bool], base: &[i32], now: &[i32]) -> Vec<usize> {
    (0..keep.len())
        .filter(|&n| keep[n] && base[n] != now[n])
        .collect()
}

#[test]
fn nothing_a_body_walks_on_moves_with_the_mountains() {
    // G13 (docs/WORLD.md 16, "The mountains round the valley"): the mountains' shape moves
    // no ground a body walks on. On the first build without the valley's `[mountains]`, every
    // node of a cell the land check's flood reaches and three nodes round it keeps its height
    // to the quarter unit in the first build as committed, and the flood reaches the same
    // cells on both.
    let base = first_without_mountains();
    let b = first();
    let s = &b.ground.sheet;
    assert_eq!(base.ground.sheet, *s);
    let (cells, keep) = base_walked();
    let kept = keep.iter().filter(|k| **k).count();
    let moved = moved_nodes(keep, &base.heights.q, &b.heights.q);
    let changed: Vec<usize> = (0..s.w * s.h)
        .filter(|&n| base.heights.q[n] != b.heights.q[n])
        .collect();
    let most = changed
        .iter()
        .map(|&n| (b.heights.q[n] - base.heights.q[n]).abs())
        .max()
        .unwrap_or(0);
    println!(
        "the mountains: {} cells reached, {kept} nodes kept; {} nodes of the sheet moved, by \
         up to {:.1} m, {} of them kept",
        cells.iter().filter(|c| **c).count(),
        changed.len(),
        f64::from(most) / 128.0,
        moved.len()
    );
    let say: Vec<String> = moved
        .iter()
        .take(12)
        .map(|&n| {
            format!(
                "({:.0}, {:.0}) m: {} against {}",
                s.x(n % s.w),
                s.y(n / s.w),
                b.heights.q[n],
                base.heights.q[n]
            )
        })
        .collect();
    assert!(
        moved.is_empty(),
        "{} kept nodes moved: {say:?}",
        moved.len()
    );
    let m = &b.vground.as_ref().unwrap().mountains;
    let flipped: Vec<_> = base
        .heights
        .half
        .symmetric_difference(&b.heights.half)
        .collect();
    println!("the mountains' rule: {m:?}; tiles whose step changed: {flipped:?}");
    assert_eq!(m.grew, 0, "the walkable flood from the zones' ground grew");
    if changed.is_empty() {
        println!("the mountains: the two builds are one: the flood is the base's");
        return;
    }
    let now = reached_cells(b);
    let differ = (0..now.len()).filter(|&k| now[k] != cells[k]).count();
    println!("the mountains: the flood reaches {differ} cells otherwise than on the base");
    assert_eq!(differ, 0);
}

#[test]
fn a_moved_node_a_body_walks_on_is_found() {
    // The test above planted: one node of the valley's floor a body walks on (in the Yard,
    // by the Gateway), raised a quarter unit, is found; one node of the north wall's face, far up it,
    // raised by 50 m, is not a node it keeps.
    let base = first_without_mountains();
    let s = &base.ground.sheet;
    let (_, keep) = base_walked();
    let at = |x: f64, y: f64| {
        let (i, j) = s.node(x, y).expect("a node");
        s.idx(i, j)
    };
    let mut q = base.heights.q.clone();
    let floor = at(2432.0, 2180.0);
    let face = at(2800.0, 4300.0);
    q[floor] += 1;
    q[face] += 50 * 128;
    assert_eq!(moved_nodes(keep, &base.heights.q, &q), vec![floor]);
}

/// The key of the kind of the first build's cell whose middle is `(x, y)` metres.
fn kind_at(b: &Built, x: f64, y: f64) -> &str {
    let (tx, ty) = ((x / 256.0).floor() as i32, (y / 256.0).floor() as i32);
    let i = ((x - f64::from(tx) * 256.0) / 4.0).floor() as usize;
    let j = ((y - f64::from(ty) * 256.0) / 4.0).floor() as usize;
    b.source
        .tiles
        .iter()
        .find(|(t, _)| t.at() == [tx, ty])
        .and_then(|(_, d)| d.kinds.get(j * 64 + i))
        .and_then(|&k| b.source.palette.get(usize::from(k)))
        .map_or("?", |p| p.key.as_str())
}

#[test]
fn the_yard_s_ground_is_worn_where_people_tread() {
    // G14 (docs/WORLD.md 16, the valley's `[yard]`): the Yard's packed earth is hard-trodden
    // on the street from the Gateway through the north gap (a line that wanders across one or
    // two cells), thin turf in the Yard's corners away from the gaps and the crouch course,
    // the yard's own between; neither kind is a road's. Since TB-199 (2026-12-31) the Yard
    // stands inside the monastery's wall, its frame the heart's moved by (524, 1298) m: every
    // place below is the heart's moved so, but the Yard's south wall row, a cell nearer the
    // wall (the move is 324.5 cells north); neither kind lies outside its two terraces.
    let b = first();
    let v = super::Valley::load(&valley_dir()).unwrap();
    let (trodden, turf) = (
        v.str(&["yard", "trodden"]).unwrap(),
        v.str(&["yard", "turf"]).unwrap(),
    );
    for k in [trodden, turf] {
        assert!(
            !gm_nav::tiles::ROAD_KINDS.contains(&k),
            "{k} is a road's kind"
        );
    }
    let letter = |k: &str| match k {
        _ if k == trodden => 'T',
        _ if k == turf => 't',
        "bo_yard" => '.',
        "bo_flats" => 'S',
        "bo_road" | "bo_verge" => 'R',
        "bo_grass" => 'g',
        _ => '?',
    };
    let mut count = std::collections::BTreeMap::new();
    for y in (3416..=3588).rev().step_by(4) {
        let row: String = (2888..3024)
            .step_by(4)
            .map(|x| letter(kind_at(b, f64::from(x), f64::from(y))))
            .collect();
        println!("{y} {row}");
    }
    // The valley's cells of each kind (a cell is the valley's when its south-west node is).
    let s = &b.ground.sheet;
    let mv = b.inputs.zone_index("mv").unwrap() as i8;
    for j in 0..s.h - 1 {
        for i in 0..s.w - 1 {
            if b.ground.zone[s.idx(i, j)] == mv {
                let k = kind_at(b, s.x(i) + 2.0, s.y(j) + 2.0);
                *count.entry(k).or_insert(0usize) += 1;
            }
        }
    }
    println!(
        "the valley's packed earth: {} cells trodden, {} turf, {} yard",
        count.get(trodden).unwrap_or(&0),
        count.get(turf).unwrap_or(&0),
        count.get("bo_yard").unwrap_or(&0)
    );
    // Only the training ground's cells (its two terraces) wear them.
    for (t, d) in &b.source.tiles {
        let [cx, cy] = t.corner();
        for (n, &k) in d.kinds.iter().enumerate() {
            let key = b.source.palette[usize::from(k)].key.as_str();
            if key == trodden || key == turf {
                let (x, y) = (
                    cx as f64 / 32.0 + (n % 64) as f64 * 4.0 + 2.0,
                    cy as f64 / 32.0 + (n / 64) as f64 * 4.0 + 2.0,
                );
                assert!(
                    (2896.0..3012.0).contains(&x) && (3426.0..3566.0).contains(&y),
                    "{key} at ({x}, {y}), outside the training ground"
                );
            }
        }
    }
    // The street from the Gateway to the north wall: on every row of cells, its column or
    // one beside it is trodden.
    for y in (3430..3518).step_by(4) {
        let on = [2950.0, 2954.0, 2958.0]
            .iter()
            .any(|&x| kind_at(b, x, f64::from(y)) == trodden);
        assert!(on, "the street's row {y} is not trodden");
    }
    // The first cells inside the Yard's walls (their middles 3 m in; 1 m at the south wall): most are turf, the
    // rest broken by a thing standing there or a gap; none is turf in the Gateway or the
    // north gap, nor on the street.
    let (mut ring, mut green) = (0, 0);
    for k in 0..28 {
        let x = 2902.0 + 4.0 * f64::from(k);
        for (x, y) in [(x, 3430.0), (x, 3514.0)] {
            ring += 1;
            green += usize::from(kind_at(b, x, y) == turf);
        }
    }
    for k in 0..20 {
        let y = 3434.0 + 4.0 * f64::from(k);
        for (x, y) in [(2902.0, y), (3006.0, y)] {
            ring += 1;
            green += usize::from(kind_at(b, x, y) == turf);
        }
    }
    println!("the walls' first cells: {green} of {ring} turf");
    assert!(
        2 * green > ring,
        "{green} of {ring} of the walls' first cells are turf"
    );
    for x in (2946..=2962).step_by(4) {
        for y in [3430.0, 3434.0, 3514.0] {
            assert_ne!(kind_at(b, f64::from(x), y), turf, "({x}, {y}) in a gap");
        }
    }
}

#[test]
fn the_court_s_ways_are_drawn_under_the_feet() {
    // TB-338 (docs/WORLD.md 16, the valley's `[court_ways]`): the church road crosses the outer
    // court as gravel from the gate to its bend by the well, the Yard's street's foot joins it,
    // the well's packed earth touches it, the gate's passage is gravel and the abbey path reaches
    // it as earth road, the three cells at the road's bends beyond the court are gravel, a worn
    // track runs along TB-290's posts from the church to the cloister, and the court's grass
    // stays between the ways.
    let b = first();
    // Along the church road's line from inside the gate to the bend, a cell every 4 m: all
    // gravel (the cells whose middles lie on its centre line's way across the court).
    let (a, z) = ([2910.0, 3338.0], [2945.0, 3395.0]);
    for k in 1..16 {
        let t = f64::from(k) / 16.0;
        let (x, y) = (a[0] + t * (z[0] - a[0]), a[1] + t * (z[1] - a[1]));
        let (cx, cy) = ((x / 4.0).floor() * 4.0 + 2.0, (y / 4.0).floor() * 4.0 + 2.0);
        let near = [
            (cx, cy),
            (cx - 4.0, cy),
            (cx + 4.0, cy),
            (cx, cy - 4.0),
            (cx, cy + 4.0),
        ];
        assert!(
            near.iter().any(|&(x, y)| kind_at(b, x, y) == "bo_gravel"),
            "no gravel by the church road at ({x:.1}, {y:.1}) in the court"
        );
    }
    assert_eq!(
        kind_at(b, 2950.0, 3390.0),
        "bo_yard",
        "the well's packed earth"
    );
    assert_eq!(
        kind_at(b, 2954.0, 3402.0),
        "bo_gravel",
        "the Yard's street's foot"
    );
    // The road's three bends beyond the court, where its line crossed a grass cell's corner.
    for (x, y) in [(2986.0, 3406.0), (3034.0, 3494.0), (3110.0, 3542.0)] {
        assert_eq!(
            kind_at(b, x, y),
            "bo_gravel",
            "the road's bend at ({x}, {y})"
        );
    }
    // The gate's passage, and the abbey path's end in the forecourt before it.
    for y in [3322.0, 3326.0, 3330.0, 3334.0] {
        assert_eq!(
            kind_at(b, 2910.0, y),
            "bo_gravel",
            "the gate's passage at y {y}"
        );
    }
    assert_eq!(
        kind_at(b, 2906.0, 3318.0),
        "bo_road",
        "the abbey path at the gate"
    );
    // The worn track along the posts from the church's apron to the cloister's pad, up its
    // east bank, and the meadow either side of it.
    for (x, y) in [
        (3190.0, 3598.0),
        (3162.0, 3602.0),
        (3130.0, 3598.0),
        (3098.0, 3594.0),
        (3062.0, 3590.0),
        (3046.0, 3586.0),
        (3042.0, 3586.0),
    ] {
        assert_eq!(
            kind_at(b, x, y),
            "bo_yard",
            "the track to the cloister at ({x}, {y})"
        );
    }
    for (x, y) in [(3150.0, 3590.0), (3150.0, 3614.0)] {
        assert_eq!(
            kind_at(b, x, y),
            "bo_grass",
            "the meadow by the track at ({x}, {y})"
        );
    }
    // The court's grass between the ways: its south-east quarter and its west side.
    for (x, y) in [(2970.0, 3350.0), (2960.0, 3370.0), (2906.0, 3390.0)] {
        assert_eq!(
            kind_at(b, x, y),
            "bo_rough",
            "the court's grass at ({x}, {y})"
        );
    }
}

#[test]
fn the_house_s_fields_are_worked_land() {
    // TB-288 (docs/WORLD.md 16, the valley's `[fields]`): the precinct's north strip as the
    // house's fields. Each plot wears its kind (the meadows their mown swathes), the cart ways
    // are packed earth and a balk of grass parts the grain from the headland way; inside the
    // plots stands nothing but the fields' own things (no rock, no haystack of the fields'
    // rule), each drawn within the table's reach; the rows are there; nothing a body may stand
    // on (a cart, a haystack) within 40 m of the wall (its caps' reach).
    let b = first();
    for (x, y, want, what) in [
        (3002.0, 3730.0, "bo_field", "the grain field"),
        (3070.0, 3730.0, "bo_rough", "the reaped field's stubble"),
        (2890.0, 3762.0, "bo_soil", "the vineyard"),
        (3150.0, 3702.0, "bo_soil", "the ploughed field"),
        (3078.0, 3642.0, "bo_field", "the sown field"),
        (3318.0, 3702.0, "bo_grass", "the hay meadow's unmown part"),
        (
            3250.0,
            3654.0,
            "bo_grass",
            "the hay meadow between its swathes",
        ),
        (3250.0, 3650.0, "bo_rough", "a swathe of the hay meadow"),
        (2870.0, 3702.0, "bo_rough", "a swathe of the lower meadow"),
        (3114.0, 3702.0, "bo_yard", "the headland way"),
        (
            3002.0,
            3670.0,
            "bo_yard",
            "the cloister's way to the fields",
        ),
        (3202.0, 3646.0, "bo_yard", "the church's way to the fields"),
        (
            3110.0,
            3702.0,
            "bo_grass",
            "the balk between the grain and the headland way",
        ),
        (2970.0, 3278.0, "bo_field", "the gate's field"),
        (2970.0, 3230.0, "bo_soil", "the gate's ploughed field"),
        (2850.0, 3278.0, "bo_rough", "the gate's reaped field"),
        (2914.0, 3282.0, "bo_yard", "the way to the gate's field"),
    ] {
        assert_eq!(kind_at(b, x, y), want, "{what} at ({x}, {y})");
    }
    let v = b.valley.as_ref().unwrap();
    let fields = super::fields::Fields::of(v).unwrap().unwrap();
    let wall: Vec<f64> = v.f64s(&["things", "monastery", "wall", "rect_m"]).unwrap();
    let mut by: std::collections::BTreeMap<(String, String), usize> = Default::default();
    for (k, i) in b.source.instances.iter().enumerate() {
        let (x, y) = (f64::from(i.at[0]) / 128.0, f64::from(i.at[1]) / 128.0);
        let Some(plot) = fields.plot_at([x, y]) else {
            continue;
        };
        let model = b.source.models[usize::from(i.model)].as_str();
        let theirs = fields
            .rows
            .iter()
            .filter(|r| r.plot == plot.key)
            .map(|r| r.model.as_str())
            .chain(
                fields
                    .things
                    .iter()
                    .filter(|t| t.plot == plot.key)
                    .map(|t| t.model.as_str()),
            )
            .any(|m| m == model);
        assert!(theirs, "a {model} in the {} at ({x:.1}, {y:.1})", plot.key);
        assert_eq!(
            b.source.within_m.get(k).copied(),
            Some(fields.reach_m),
            "the {model} at ({x:.1}, {y:.1}) is drawn within the fields' reach"
        );
        if ["cart", "haystack"].contains(&model) {
            let off = (x - wall[0])
                .min(wall[2] - x)
                .min(y - wall[1])
                .min(wall[3] - y);
            assert!(
                off >= 40.0,
                "the {model} at ({x:.1}, {y:.1}) is {off:.1} m off the wall"
            );
        }
        *by.entry((plot.key.clone(), model.to_string())).or_default() += 1;
    }
    println!("the house's fields: {by:?}");
    for (plot, model, least) in [
        ("vineyard", "vine_row", 100),
        ("vineyard", "fence", 40),
        ("grain", "grain_stand", 180),
        ("grain", "grain_strip", 40),
        ("reaped", "sheaf", 60),
        ("reaped", "cart", 1),
        ("meadow", "haystack", 9),
        ("lower meadow", "haystack", 3),
        ("the gate's field", "grain_stand", 40),
        ("the gate's field", "grain_strip", 18),
        ("the gate's reaped field", "sheaf", 15),
    ] {
        let n = by
            .get(&(plot.to_string(), model.to_string()))
            .copied()
            .unwrap_or(0);
        assert!(
            n >= least,
            "{n} {model} in the {plot}, {least} or more wanted"
        );
    }
}

/// The country (the six outer zones open), with the valley's `[mountains]` or without it.
fn country_with(mountains: bool) -> Built {
    let mut v = super::Valley::load(&valley_dir()).unwrap();
    if !mountains {
        v.params.remove("mountains").unwrap();
    }
    let s = super::super::six::Six::load(
        &valley_dir().join("../six"),
        &["hm", "of", "lc", "sm", "rm", "sc"],
    )
    .unwrap();
    v.narrows_open = s.opens("lc");
    let creatures = super::super::creatures(&maps_dir().join("../../content")).unwrap();
    super::super::assemble(
        super::super::inputs::Inputs::load(&pair_dir()).unwrap(),
        Some(v),
        Some(s),
        table(),
        &maps_dir(),
        Some(&creatures),
    )
    .expect("the country")
}

#[test]
#[ignore = "builds the country twice (40 s in an optimised test build): the walked-ground test \
            on the land players get, run by hand when the mountains' rule changes"]
fn nothing_a_body_walks_on_moves_with_the_mountains_in_the_country() {
    // Review RV10 (2026-12-27): the test above on the country, where Lake Country's nodes
    // are seeds too: every node of a reached cell and three round it keep their quarter
    // units, no zone's node moves but the valley's west face, and the flood is the same.
    let (base, b) = (country_with(false), country_with(true));
    let s = &b.ground.sheet;
    assert_eq!(base.ground.sheet, *s);
    let cells = reached_cells(&base);
    let keep = walked_nodes(s, &cells, WALKED_MARGIN);
    let moved = moved_nodes(&keep, &base.heights.q, &b.heights.q);
    let mv = b.inputs.zone_index("mv").unwrap() as i8;
    let zones = (0..s.w * s.h)
        .filter(|&n| base.heights.q[n] != b.heights.q[n])
        .filter(|&n| b.ground.zone[n] >= 0 && b.ground.zone[n] != mv)
        .count();
    let now = reached_cells(&b);
    let differ = (0..now.len()).filter(|&k| now[k] != cells[k]).count();
    println!(
        "the country: {} cells reached; {} kept nodes moved, {zones} nodes of another zone; \
         the flood differs on {differ} cells; the rule {:?}",
        cells.iter().filter(|c| **c).count(),
        moved.len(),
        b.vground.as_ref().unwrap().mountains
    );
    assert_eq!((moved.len(), zones, differ), (0, 0, 0));
}

/// The country with or without the six zones' own `[mountains]` (G16), the valley's kept.
fn country_with_six_mountains(mountains: bool) -> Built {
    let mut v = super::Valley::load(&valley_dir()).unwrap();
    let mut s = super::super::six::Six::load(
        &valley_dir().join("../six"),
        &["hm", "of", "lc", "sm", "rm", "sc"],
    )
    .unwrap();
    if !mountains {
        s.params.remove("mountains").unwrap();
    }
    v.narrows_open = s.opens("lc");
    let creatures = super::super::creatures(&maps_dir().join("../../content")).unwrap();
    super::super::assemble(
        super::super::inputs::Inputs::load(&pair_dir()).unwrap(),
        Some(v),
        Some(s),
        table(),
        &maps_dir(),
        Some(&creatures),
    )
    .expect("the country")
}

#[test]
#[ignore = "builds the country twice: the walked-ground test of the six zones' mountains (G16), \
            run by hand when their rule changes"]
fn nothing_a_body_walks_on_moves_with_the_country_s_mountains() {
    // As the test above, for the stretches of the six zones' table: every node of a reached
    // cell and three round it keep their quarter units, no zone's node moves, and the land
    // check's flood is the same.
    let (base, b) = (
        country_with_six_mountains(false),
        country_with_six_mountains(true),
    );
    let s = &b.ground.sheet;
    let cells = reached_cells(&base);
    let keep = walked_nodes(s, &cells, WALKED_MARGIN);
    let moved = moved_nodes(&keep, &base.heights.q, &b.heights.q);
    let zones = (0..s.w * s.h)
        .filter(|&n| base.heights.q[n] != b.heights.q[n] && b.ground.zone[n] >= 0)
        .count();
    let now = reached_cells(&b);
    let differ: Vec<usize> = (0..now.len()).filter(|&k| now[k] != cells[k]).collect();
    println!(
        "the country: {} cells reached; {} kept nodes moved, {zones} nodes of a zone; the flood \
         differs on {} cells",
        cells.iter().filter(|c| **c).count(),
        moved.len(),
        differ.len()
    );
    for &n in moved.iter().take(12) {
        let (i, j) = (n % s.w, n / s.w);
        println!(
            "  kept node ({:.0}, {:.0}) m: {} to {} quarter units, zone {}, tag {}",
            s.x(i),
            s.y(j),
            base.heights.q[n],
            b.heights.q[n],
            b.ground.zone[n],
            b.ground.tag[n]
        );
    }
    for &k in differ.iter().take(12) {
        let (i, j) = (k % s.w, k / s.w);
        println!(
            "  cell ({:.0}, {:.0}) m: reached {} before, {} after, zone {}",
            s.x(i),
            s.y(j),
            cells[k],
            now[k],
            b.ground.zone[k]
        );
    }
    assert_eq!((moved.len(), zones, differ.len()), (0, 0, 0));
}

#[test]
fn the_barrier_moves_run_as_fast_as_the_content_s_fastest_bodies() {
    // G24 (the architect's decision): `[barrier_moves]` counts every legal body by gm-core, as
    // the land check's shots run (probe.rs): the content's bodies each with every free point in
    // agility, Quickening's haste and the Leap as the content has them. It fails when a body of
    // the content outruns a move of the rule.
    use super::super::probe::{LEAP_FORWARD, LEAP_UP, content_top_speeds};
    use gm_core::vocab::{Status, Verb};
    let v = super::Valley::load(&valley_dir()).unwrap();
    let rule = super::things::Rule::of(&v).unwrap();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
    let pack = gm_content::load_dir(&dir, gm_core::tick::TickRate::COMBAT).expect("content");
    let quickening: Vec<f32> = pack
        .abilities
        .iter()
        .find(|a| a.key == "haste")
        .expect("the content's haste")
        .ability
        .steps
        .iter()
        .filter_map(|s| match &s.verb {
            Verb::ApplyStatus(a) if a.status == Status::Haste => Some(a.magnitude),
            _ => None,
        })
        .collect();
    assert_eq!(quickening.len(), 1);
    let haste = v.f64(&["barrier_moves", "haste"]).unwrap();
    assert_eq!(haste, f64::from(1.0 + quickening[0]));
    let (fast, leaps) = content_top_speeds();
    let (fast, leaps) = (f64::from(fast), f64::from(leaps));
    let (forward, up) = (f64::from(LEAP_FORWARD), 270.0 + f64::from(LEAP_UP));
    let of = |k: &str| {
        rule.moves
            .iter()
            .find(|m| m.key == k)
            .unwrap_or_else(|| panic!("no move {k}"))
    };
    for (k, speed, ground, rise) in [
        ("a running jump", fast, fast, 270.0),
        ("a hasted running jump", fast * haste, fast * haste, 270.0),
        ("a jump and the Leap", leaps + forward, leaps, up),
        (
            "a hasted jump and the Leap",
            leaps * haste + forward,
            leaps * haste,
            up,
        ),
        ("the Dash", 900.0, fast, 270.0),
        ("the Bull Rush", 700.0, fast, 270.0),
    ] {
        let m = of(k);
        assert!(
            m.speed >= speed && m.ground >= ground && m.up >= rise,
            "{k}: the rule's {} / {} / {} u/s, the content's {speed} / {ground} / {rise}",
            m.speed,
            m.ground,
            m.up
        );
    }
}

#[test]
fn the_spring_s_shelf_stands_over_every_leap_from_the_valley_s_floors() {
    // TB-232 (2026-12-30): the Spring's shelf lies beyond the valley's line, and from the
    // walked west rim of the Captain's hollow a body leapt onto it (TB-125: land check's flood,
    // and gm-core's own mover). Every node of the shelf stands `[spring] shelf over_flight_m`
    // over every flight onto it from a floor of the valley within the flight's whole range
    // (the fastest body with the Leap, hasted: check::Flight). Recounted here on the land's
    // own heights, rounded as the tiles hold them: within half the margin.
    use super::super::check::Flight;
    let b = first();
    let (g, h) = (&b.ground, &b.heights);
    let s = g.sheet;
    let v = b.valley.as_ref().unwrap();
    let vg = b.vground.as_ref().unwrap();
    let over = v.f64(&["spring", "shelf", "over_flight_m"]).unwrap();
    let f = Flight::leap().whole();
    let range = f64::from(f.range_u()) / 32.0;
    let tuck = f64::from(gm_core::sim::CROUCH_TUCK) / 32.0;
    let z = |k: usize| f64::from(h.q[k]) / 128.0;
    let at = |k: usize| [s.x(k % s.w), s.y(k / s.w)];
    let shelf: Vec<usize> = (0..s.w * s.h).filter(|&k| g.tag[k] == tag::SHELF).collect();
    assert!(shelf.len() > 100, "{} nodes of the shelf", shelf.len());
    let mut floors = Vec::new();
    for j in 0..s.h - 1 {
        for i in 0..s.w - 1 {
            let k = |a: usize, c: usize| s.idx(i + a, j + c);
            let p = at(k(0, 0));
            if shelf.iter().all(|&e| {
                let q = at(e);
                (q[0] - p[0]).abs() > range + 4.0 || (q[1] - p[1]).abs() > range + 4.0
            }) {
                continue;
            }
            let (h00, h10, h01, h11) = (z(k(0, 0)), z(k(1, 0)), z(k(0, 1)), z(k(1, 1)));
            for (tri, (a, c)) in [
                ([k(0, 0), k(1, 0), k(1, 1)], (h00 - h10, h10 - h11)),
                ([k(0, 0), k(1, 1), k(0, 1)], (h01 - h11, h00 - h01)),
            ] {
                if s.step / (a * a + c * c + s.step * s.step).sqrt() >= 0.7 {
                    floors.extend(tri.into_iter().filter(|&n| g.zone[n] == vg.mv));
                }
            }
        }
    }
    floors.sort_unstable();
    floors.dedup();
    let mut least = (f64::MAX, 0usize, 0usize);
    for &e in &shelf {
        for &w in &floors {
            let (p, q) = (at(e), at(w));
            let d = (p[0] - q[0]).hypot(p[1] - q[1]);
            if d > range {
                continue;
            }
            let flight = z(w) + f64::from(f.height_at((d * 32.0) as f32)) / 32.0 + tuck;
            if z(e) - flight < least.0 {
                least = (z(e) - flight, e, w);
            }
        }
    }
    println!(
        "{}; the least: the shelf {:.2} m over a flight",
        vg.shelf, least.0
    );
    assert!(
        least.0 >= over / 2.0,
        "the shelf at {:?} stands {:.2} m over a flight from the floor at {:?}",
        at(least.1),
        least.0,
        at(least.2)
    );
}

#[test]
fn the_valley_rolls_and_its_named_hills_stand() {
    // TB-194 (2026-12-30): the rolling ground on the valley's open natural ground and the
    // named hills of `hills.csv`, raised by the rule of `relief.rs`; the rule raises more than
    // 150 ha. Since the strong hills (TB-198, 2026-12-31, the designer's second round) each hill
    // stands at nine tenths of its height or more at its top, and its walked side is walked to
    // the top: on the easiest way from its foot (the least, over the ways from the footprint's
    // edge to the top, of the steepest node on the way) no node is steeper than the slope
    // guard's 35 degrees and a half (a node takes the steepest of its four cells). The design's
    // measures are printed for the report: the top on the built ground, among the nodes the rule
    // raised by four fifths of its most on the hill, over the lowest tenth of the ground at the
    // relief's time on its footprint. And the land check's own flood (gm-core's floors, from the
    // land's fork) reaches every top on foot, or a node beside it.
    let b = first();
    let g = &b.ground;
    let s = g.sheet;
    let mv = b.vground.as_ref().unwrap().mv;
    let r = b
        .vground
        .as_ref()
        .unwrap()
        .relief
        .as_ref()
        .expect("the new ground");
    let ha = |n: usize| n as f64 * s.step * s.step / 1e4;
    println!(
        "the new ground: {} nodes raised ({:.1} ha), the most {:.2} m; the slope guard {} rounds, \
         more than 1 m off {} nodes; the walking guard {} rounds, {} nodes reached anew; the \
         foothills over 0.5 m on {} nodes ({:.1} ha)",
        r.raised,
        ha(r.raised),
        r.most,
        r.slope_rounds,
        r.slope_taken,
        r.guard_rounds,
        r.guard_new,
        r.foothills,
        ha(r.foothills)
    );
    assert!(ha(r.raised) > 150.0);
    let z = |k: usize| f64::from(b.heights.q[k]) / 128.0;
    let [wi, wj, ww, wh] = r.window;
    let at_win = |m: usize| {
        let (i, j) = (m % s.w, m / s.w);
        (i >= wi && j >= wj && i - wi < ww && j - wj < wh).then(|| (j - wj) * ww + (i - wi))
    };
    // A node's slope: the steepest of the cells it touches, on the built ground.
    let node_rise = |m: usize| -> f64 {
        let (i, j) = (m % s.w, m / s.w);
        let mut most = 0.0f64;
        for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            if i < di || j < dj || i - di + 1 >= s.w || j - dj + 1 >= s.h {
                continue;
            }
            let k = s.idx(i - di, j - dj);
            let (z00, z10, z01, z11) = (z(k), z(k + 1), z(k + s.w), z(k + s.w + 1));
            let (ax, ay) = ((z10 - z00) / s.step, (z11 - z10) / s.step);
            let (bx, by) = ((z11 - z01) / s.step, (z01 - z00) / s.step);
            most = most.max((ax * ax + ay * ay).sqrt().max((bx * bx + by * by).sqrt()));
        }
        most
    };
    let v = b.valley.as_ref().unwrap();
    let rows = super::super::things::table_in(&valley_dir(), "hills.csv").unwrap();
    let view = first_view();
    let world = super::super::check::world(view).unwrap();
    let flood = super::super::check::reached(view, &world, &b.inputs).unwrap();
    for (hill, row) in super::relief::Hill::table(v).unwrap().iter().zip(&rows) {
        let name = row.get("name").unwrap();
        let reach = hill.reach();
        let foot: Vec<usize> = (0..s.h)
            .filter(|&j| (s.y(j) - hill.c[1]).abs() <= reach)
            .flat_map(|j| {
                (0..s.w)
                    .filter(move |&i| (s.x(i) - hill.c[0]).abs() <= reach)
                    .map(move |i| s.idx(i, j))
            })
            .filter(|&m| {
                let (i, j) = (m % s.w, m / s.w);
                g.zone[m] == mv && hill.frame([s.x(i), s.y(j)]).0 < 1.0 && at_win(m).is_some()
            })
            .collect();
        let raise = |m: usize| f64::from(r.raise[at_win(m).unwrap()]);
        let most = foot.iter().map(|&m| raise(m)).fold(0.0, f64::max);
        let top = foot
            .iter()
            .copied()
            .filter(|&m| raise(m) >= 0.8 * most)
            .max_by(|&a, &b| z(a).total_cmp(&z(b)))
            .unwrap();
        let mut before: Vec<f64> = foot
            .iter()
            .map(|&m| f64::from(r.before[at_win(m).unwrap()]))
            .collect();
        before.sort_by(f64::total_cmp);
        let floor = before[before.len() / 10];
        // The easiest climb: a flood in order of the steepest node met, from the footprint's edge.
        let inside: std::collections::HashSet<usize> = foot.iter().copied().collect();
        let mut best: std::collections::HashMap<usize, f64> = Default::default();
        let mut heap = std::collections::BinaryHeap::new();
        let key = |v: f64| std::cmp::Reverse((v * 1e9) as u64);
        for &m in &foot {
            let (i, j) = (m % s.w, m / s.w);
            let edge = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(di, dj)| {
                    let (a, bb) = (i as i64 + di, j as i64 + dj);
                    a < 0 || bb < 0 || !inside.contains(&s.idx(a as usize, bb as usize))
                });
            if edge {
                let v0 = node_rise(m);
                best.insert(m, v0);
                heap.push((key(v0), m));
            }
        }
        let mut climb = f64::NAN;
        while let Some((std::cmp::Reverse(kv), m)) = heap.pop() {
            let v0 = kv as f64 / 1e9;
            if m == top {
                climb = v0;
                break;
            }
            if best.get(&m).is_some_and(|&b0| v0 > b0 + 1e-9) {
                continue;
            }
            let (i, j) = (m % s.w, m / s.w);
            for (di, dj) in [
                (1i64, 0i64),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let (a, bb) = (i as i64 + di, j as i64 + dj);
                if a < 0 || bb < 0 {
                    continue;
                }
                let q = s.idx(a as usize, bb as usize);
                if !inside.contains(&q) {
                    continue;
                }
                let w0 = v0.max(node_rise(q));
                if best.get(&q).is_none_or(|&b0| w0 < b0) {
                    best.insert(q, w0);
                    heap.push((key(w0), q));
                }
            }
        }
        let (ti, tj) = (top % s.w, top / s.w);
        // The top's node or one of the eight round it (a strewn rock may stand on the top).
        let walked = (0..9).any(|d| {
            let (dx, dy) = (f64::from(d % 3) - 1.0, f64::from(d / 3) - 1.0);
            flood.reached(
                ((s.x(ti) + dx * s.step) * 32.0) as f32,
                ((s.y(tj) + dy * s.step) * 32.0) as f32,
            )
        });
        println!(
            "{name}: its top {:.1} m at ({:.0}, {:.0}), raised {:.1} m of its {:.0}, {:.1} m over \
             its floor, {:.1} ha; the easiest climb {:.1} degrees; reached on foot: {walked}",
            z(top),
            s.x(ti),
            s.y(tj),
            raise(top),
            hill.h,
            z(top) - floor,
            ha(foot.len()),
            climb.atan().to_degrees()
        );
        assert!(walked, "{name}: its top is not reached on foot");
        assert!(
            raise(top) >= 0.9 * hill.h,
            "{name} raised {:.1} m",
            raise(top)
        );
        assert!(
            climb <= 35.5f64.to_radians().tan(),
            "{name}: the easiest climb {:.1} degrees",
            climb.atan().to_degrees()
        );
    }
}

/// The generator's own ground for the designer's model of the new ground (TB-236; written again
/// at every change of the rule, so that the model stands on the land as it is): on the design's
/// window of 833 by 833 nodes of 4 m from (1280, 1024) m, `gen-relieved.bin` gives each node's
/// natural ground (with the small relief) and its ground at the relief's time (both f32, little
/// endian) and a byte, 1 where another rule moved it (what the rule keeps as moved);
/// `gen-raise.bin` gives the relief's raise and the foothills' part of it before the guards (two
/// f32). Rows from the south, each from the west. Into the directory `GM_RELIEF_DUMP` names.
#[test]
#[ignore = "writes the generator's ground at the relief's time for the designer's model (TB-236) into the directory GM_RELIEF_DUMP names"]
fn the_ground_at_the_relief_s_time_is_written_for_the_design() {
    let dir = PathBuf::from(std::env::var("GM_RELIEF_DUMP").expect("GM_RELIEF_DUMP"));
    let b = first();
    let r = b.vground.as_ref().unwrap().relief.as_ref().unwrap();
    let s = b.ground.sheet;
    let [wi, wj, ww, wh] = r.window;
    let (mut relieved, mut raise) = (Vec::new(), Vec::new());
    let mut outside = 0usize;
    for j in 0..833 {
        for i in 0..833 {
            let (x, y) = (1280.0 + 4.0 * i as f64, 1024.0 + 4.0 * j as f64);
            let (si, sj) = s.node(x, y).expect("the design's window on the sheet");
            let m = s.idx(si, sj);
            let k = (si >= wi && sj >= wj && si - wi < ww && sj - wj < wh)
                .then(|| (sj - wj) * ww + (si - wi));
            outside += usize::from(k.is_none());
            let (z, moved, rz, fz) = k.map_or((b.ground.z[m] as f32, false, 0.0, 0.0), |k| {
                (r.before[k], r.moved[k], r.raise[k], r.foot[k])
            });
            relieved.extend_from_slice(&(b.ground.relieved[m] as f32).to_le_bytes());
            relieved.extend_from_slice(&z.to_le_bytes());
            relieved.push(u8::from(moved));
            raise.extend_from_slice(&rz.to_le_bytes());
            raise.extend_from_slice(&fz.to_le_bytes());
        }
    }
    std::fs::write(dir.join("gen-relieved.bin"), &relieved).unwrap();
    std::fs::write(dir.join("gen-raise.bin"), &raise).unwrap();
    println!(
        "written into {}: 833 x 833 nodes, {outside} outside the rule's window (their final ground)",
        dir.display()
    );
}

#[test]
fn the_training_ground_s_terraces_stand_level_and_are_walked_to() {
    // TB-196 (2026-12-30): the Yard's terrace at 285.0 m and the rings' at 288.0 m north of the
    // outer court (the designer's site A): each level to the quarter unit, reached on foot
    // from the land's fork as the court and the gate are (the land check's flood), and the
    // steepest cell of their banks printed for the report.
    let b = first();
    let s = b.ground.sheet;
    let v = b.valley.as_ref().unwrap();
    let pads: Vec<(String, [f64; 4], f64)> = v
        .list(&["levels", "monastery"])
        .unwrap()
        .iter()
        .filter_map(|e| {
            let key = e.get("key")?.as_str()?;
            key.starts_with("training_").then(|| {
                let r: Vec<f64> = e
                    .get("rect_m")?
                    .as_array()?
                    .iter()
                    .filter_map(super::num)
                    .collect();
                Some((
                    key.to_string(),
                    [r[0], r[1], r[2], r[3]],
                    super::num(e.get("level_m")?)?,
                ))
            })?
        })
        .collect();
    assert_eq!(pads.len(), 2, "{pads:?}");
    let view = first_view();
    let world = super::super::check::world(view).unwrap();
    let flood = super::super::check::reached(view, &world, &b.inputs).unwrap();
    let z = |i: usize, j: usize| f64::from(b.heights.q[s.idx(i, j)]) / 128.0;
    for (key, r, level) in &pads {
        let ([i0, i1], [j0, j1]) = s.nodes_in([r[0], r[2], r[1], r[3]]).unwrap();
        let mut off = 0;
        for j in j0..=j1 {
            for i in i0..=i1 {
                if (z(i, j) - level).abs() > 1.0 / 128.0 + 1e-9 {
                    off += 1;
                }
            }
        }
        let c = [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
        let walked = flood.reached((c[0] * 32.0) as f32, (c[1] * 32.0) as f32);
        // The steepest cell within 20 m round the pad, outside it.
        let (mut steep, mut at) = (0.0f64, [0.0, 0.0]);
        let ([a0, a1], [b0, b1]) = s
            .nodes_in([r[0] - 20.0, r[2] + 20.0, r[1] - 20.0, r[3] + 20.0])
            .unwrap();
        for j in b0..b1 {
            for i in a0..a1 {
                let (x, y) = (s.x(i), s.y(j));
                if x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3] {
                    continue;
                }
                let (h00, h10, h01, h11) = (z(i, j), z(i + 1, j), z(i, j + 1), z(i + 1, j + 1));
                let g = ((h10 - h00).powi(2) + (h11 - h10).powi(2))
                    .sqrt()
                    .max(((h11 - h01).powi(2) + (h01 - h00).powi(2)).sqrt())
                    / s.step;
                if g > steep {
                    (steep, at) = (g, [x, y]);
                }
            }
        }
        println!(
            "{key}: level {level} m, {off} nodes off it; walked to: {walked}; its banks' steepest cell \
             {:.1} deg at ({:.0}, {:.0})",
            steep.atan().to_degrees(),
            at[0],
            at[1]
        );
        assert_eq!(off, 0, "{key}");
        assert!(walked, "{key} is not reached on foot");
    }
    // The court's west half, on the way from the gate to the Yard's Gateway: since the giants
    // (TB-208, 2026-12-31) the Court Lime's bole stands at (2945, 3352), where this was asked.
    let court = flood.reached(2925.0 * 32.0, 3350.0 * 32.0);
    assert!(court, "the outer court is not reached on foot");
}

#[test]
fn the_huntress_leaps_out_over_the_spring_s_shelf_on_the_mover() {
    // TB-233 (the tester's cold read of TB-125, its proof `flyout mode=fly at=116864,130240
    // yaw=45 haste=1.0`): on the cliff top 11.1 m inside the line, a Huntress with nothing but
    // her Leap runs north-east up the slope, jumps and presses the Leap; the run up a floor
    // lifts the jump (631 u/s up after the Leap, where gm-core's jump and the Leap give 590),
    // and she comes to stand on the Spring's shelf 24.3 m past the line. The shut valley's
    // flights on the mover, with the kit read from the content, find it.
    use super::super::check;
    use super::super::flights::{Body, Ground, Line, OUT_U, ways_from};
    let view = first_view();
    let world = check::world(view).unwrap();
    let zone = view
        .manifest
        .zones
        .iter()
        .find(|z| z.key == "monastery_valley")
        .unwrap();
    let bars = check::shut_bars(&world, first().valley.as_ref().unwrap()).unwrap();
    let kits = super::super::kits::read(&maps_dir().join("../../content")).unwrap();
    let huntress = kits
        .all
        .iter()
        .find(|k| k.leap().is_some() && k.blink().is_none() && k.haste == 0.0)
        .expect("the Huntress with her Leap alone");
    let body = Body::of(huntress);
    let g = Ground {
        world: &world,
        line: Line::new(zone),
        bars: &bars,
    };
    let ways = ways_from(&g, &body, None, [116_864.0, 130_240.0], 45.0, 0.0);
    let way = ways
        .iter()
        .find(|w| !w.deep && !w.again && w.blink == 0)
        .unwrap_or_else(|| panic!("no way out: {ways:?}"));
    println!("{way:?}");
    assert!(way.past_u > OUT_U, "{way:?}");
    assert!(
        (way.stood.x / 32.0 - 3690.2).abs() < 2.0 && (way.stood.y / 32.0 - 4095.9).abs() < 2.0,
        "on the shelf: {way:?}"
    );
    assert!(way.vz_leap > 600.0, "the slope's lift: {way:?}");
    assert!(!zone.holds(way.crossed.x, way.crossed.y));
}

#[test]
fn the_forest_shows_young_stands_grown_wood_and_old_groves() {
    // Three sizes side by side (TB-261, `[forest] ages`): the tester found "one taller tree over
    // an even wood". By the stands' ages the old trees stand together in old groves, none in a
    // young stand, and a young stand's trees are low; the counts hold (the trees' table test).
    // Printed: each age's share of the forest and, along the ways a newcomer walks, the places
    // where a young stand, grown wood and an old grove all lie within 70 m of the way.
    use super::forest::Age;
    let b = first();
    let v = b.valley.as_ref().unwrap();
    let vg = b.vground.as_ref().unwrap();
    let water = super::water::levels(&b.ground, v, vg).unwrap().level;
    let (t, forest) = valley_trees();
    let raster = super::forest::Raster::new(&forest, &b.ground, &b.heights, vg, &water);
    let idx = |a: Age| match a {
        Age::Young => 0,
        Age::Grown => 1,
        Age::Old => 2,
    };
    // The forest's area by age, on a grid of 8 m.
    let sh = &b.ground.sheet;
    let bb = [
        sh.x0,
        sh.x0 + sh.step * (sh.w - 1) as f64,
        sh.y0,
        sh.y0 + sh.step * (sh.h - 1) as f64,
    ];
    let mut area = [0.0f64; 3];
    let mut y = bb[2];
    while y <= bb[3] {
        let mut x = bb[0];
        while x <= bb[1] {
            if raster.at(&b.ground, x, y).is_some_and(|k| raster.wood[k]) {
                area[idx(forest.age(x, y))] += 64.0 / 10_000.0;
            }
            x += 8.0;
        }
        y += 8.0;
    }
    let (mut old, mut ord_h, mut ord_n) = ([0usize; 3], [0.0f64; 3], [0usize; 3]);
    for tr in &t.trees {
        let a = idx(forest.age(tr.at[0], tr.at[1]));
        match tr.rule.as_str() {
            "forest old" => old[a] += 1,
            "forest" => {
                ord_h[a] += t.models[tr.model].height_m * tr.scale;
                ord_n[a] += 1;
            }
            _ => {}
        }
    }
    let whole: f64 = area.iter().sum();
    let dens = |a: usize| old[a] as f64 / area[a].max(1e-9);
    let mean = old.iter().sum::<usize>() as f64 / whole;
    let h = |a: usize| ord_h[a] / ord_n[a].max(1) as f64;
    println!(
        "the forest {whole:.1} ha: young {:.1} ha ({:.0}%), grown {:.1}, old groves {:.1} ({:.0}%); \
         old trees {old:?} ({:.1}, {:.1}, {:.1} a hectare, the forest's {mean:.1}); ordinary \
         trees {ord_n:?}, mean height {:.1}, {:.1}, {:.1} m",
        area[0],
        100.0 * area[0] / whole,
        area[1],
        area[2],
        100.0 * area[2] / whole,
        dens(0),
        dens(1),
        dens(2),
        h(0),
        h(1),
        h(2)
    );
    // Along the ways: every 20 m, the ages within 70 m of the way on either side.
    let params: toml::Table = std::fs::read_to_string(valley_dir().join("params.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let cart: Vec<[f64; 2]> = params["roads"]["cart_track"]["points_m"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let p = p.as_array().unwrap();
            [
                p[0].as_float()
                    .unwrap_or_else(|| p[0].as_integer().unwrap() as f64),
                p[1].as_float()
                    .unwrap_or_else(|| p[1].as_integer().unwrap() as f64),
            ]
        })
        .collect();
    let mut ways: Vec<(String, Vec<[f64; 2]>)> = vec![("cart_track".into(), cart)];
    for w in [
        "path.dungeon",
        "path.abbey",
        "path.upper",
        "path.lower",
        "road.qhE",
        "road.eastN",
    ] {
        if let Ok(p) = b.inputs.pts(w) {
            ways.push((w.to_string(), p.iter().map(|q| [q[0], q[1]]).collect()));
        }
    }
    let mut spots = Vec::new();
    for (w, pts) in &ways {
        for seg in pts.windows(2) {
            let (dx, dy) = (seg[1][0] - seg[0][0], seg[1][1] - seg[0][1]);
            let len = dx.hypot(dy);
            let n = (len / 20.0).ceil().max(1.0) as usize;
            for s in 0..n {
                let (x, y) = (
                    seg[0][0] + dx * s as f64 / n as f64,
                    seg[0][1] + dy * s as f64 / n as f64,
                );
                let mut seen = [false; 3];
                let mut toward = [0.0f64; 3];
                for r in [20.0, 40.0, 70.0] {
                    for k in 0..12 {
                        let ang = std::f64::consts::TAU * f64::from(k) / 12.0;
                        let (px, py) = (x + r * ang.cos(), y + r * ang.sin());
                        if raster.at(&b.ground, px, py).is_some_and(|c| raster.wood[c]) {
                            let a = idx(forest.age(px, py));
                            if !seen[a] {
                                toward[a] = ang.to_degrees();
                            }
                            seen[a] = true;
                        }
                    }
                }
                if seen.iter().all(|s| *s) {
                    spots.push(format!(
                        "{w} ({x:.0}, {y:.0}) young {:.0} grown {:.0} old {:.0}",
                        toward[0], toward[1], toward[2]
                    ));
                }
            }
        }
    }
    println!(
        "the three ages within 70 m of a way: {} places: {}",
        spots.len(),
        spots.join("; ")
    );
    assert_eq!(old[0], 0, "old trees in a young stand");
    assert!(h(0) < 12.0, "a young stand's trees {:.1} m", h(0));
    assert!(
        dens(2) > 2.5 * mean,
        "the old groves' old trees {:.1} a hectare",
        dens(2)
    );
}
