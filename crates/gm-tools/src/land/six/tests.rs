//! The six zones' ground against the reference's: its check heights, its fixed points, and
//! (with a dump of the reference) every node.

use std::path::PathBuf;
use std::sync::OnceLock;

use super::super::ground::Ground;
use super::super::inputs::Inputs;
use super::super::valley::Valley;
use super::Six;
use super::ground::{Edges, fill_hollows, tag};

fn dir(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/land")
        .join(name)
}

/// The whole country's ground (W8's order with the valley's rules at their places), before
/// it is rounded.
pub fn country_ground() -> &'static (Ground, Inputs) {
    static G: OnceLock<(Ground, Inputs)> = OnceLock::new();
    G.get_or_init(|| {
        let inp = Inputs::load(&dir("pair")).unwrap();
        let six = Six::load(&dir("six"), &["hm", "of", "lc", "sm", "rm", "sc"]).unwrap();
        let v = Valley::load(&dir("valley")).unwrap();
        let mut g = Ground::build_with(&inp, Some(&six)).unwrap();
        let ed = Edges::new(&inp).unwrap();
        super::super::valley::ground::apply_with(&mut g, &inp, &v, &mut |g| {
            fill_hollows(g, &inp, &six, &ed).map(|_| ())
        })
        .unwrap();
        super::ground::mountains(&mut g, &inp, &six).unwrap();
        (g, inp)
    })
}

/// A six zone's music (MUSIC.md 11 and 17): a zone names its piece and the round of its fights
/// in its `[air]` table, as Lake Country does; a zone whose table has no such line has no
/// piece and the round alone, which every one of the six had until 2026-12-26, and its air is
/// then key for key what it is with no zone's lines at all.
#[test]
fn a_six_zone_names_its_music_in_its_air_table_or_has_none() {
    type Air = Vec<(String, String)>;
    let inp = Inputs::load(&dir("pair")).unwrap();
    let all: Vec<&str> = super::ZONES.iter().map(|(id, _)| *id).collect();
    let six = Six::load(&dir("six"), &all).unwrap();
    // The same inputs with the music's lines taken out of every zone's table: the six as
    // they were.
    let mut bare = Six::load(&dir("six"), &all).unwrap();
    for (_, key) in super::ZONES {
        let air = bare
            .params
            .get_mut("air")
            .and_then(|a| a.get_mut(key))
            .and_then(|z| z.as_table_mut())
            .unwrap();
        air.remove("gm_music");
        air.remove("gm_danger");
    }
    let airs = |s: &Six| -> Vec<(String, Air)> {
        super::super::zones(&inp, None, Some(s))
            .unwrap()
            .into_iter()
            .map(|z| (z.key, z.air))
            .collect()
    };
    let said = |air: &Air, k: &str| air.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let music = |air: &Air| (said(air, "gm_music"), said(air, "gm_danger"));
    let none = (
        Some(super::MUSIC.to_string()),
        Some(super::DANGER.to_string()),
    );
    let (now, was) = (airs(&six), airs(&bare));
    assert_eq!(now.len(), was.len());
    let mut seen = 0;
    for ((key, air), (_, before)) in now.iter().zip(&was) {
        if !super::ZONES.iter().any(|(_, k)| k == key) {
            // (The pair's two zones: theirs is the pair's table.)
            assert_eq!(air, before, "{key}");
            continue;
        }
        seen += 1;
        assert_eq!(music(before), none, "{key} with no line");
        if key == "lake_country" {
            assert_eq!(
                music(air),
                (
                    Some("lake".to_string()),
                    Some("danger-6 F2 C2 D2".to_string())
                )
            );
            let rest = |a: &Air| -> Air {
                a.iter()
                    .filter(|(k, _)| k != "gm_music" && k != "gm_danger")
                    .cloned()
                    .collect()
            };
            assert_eq!(
                rest(air),
                rest(before),
                "nothing else of the lake's air moves"
            );
        } else {
            assert_eq!(air, before, "{key}: a zone without the lines is as it was");
        }
    }
    assert_eq!(seen, 6);
    // A line that is not text is refused in words.
    let mut odd = Six::load(&dir("six"), &all).unwrap();
    odd.params
        .get_mut("air")
        .and_then(|a| a.get_mut("high_moor"))
        .and_then(|z| z.as_table_mut())
        .unwrap()
        .insert("gm_music".into(), toml::Value::Integer(3));
    let refused = odd.music("high_moor").unwrap_err().to_string();
    assert!(refused.contains("air.high_moor.gm_music"), "{refused}");
}

/// The six zones' check heights (`check-heights.csv`: 1,575 nodes of the reference's whole
/// country), within a quarter unit.
#[test]
fn the_six_zones_check_heights_hold() {
    let (g, _) = country_ground();
    let text = std::fs::read_to_string(dir("six").join("check-heights.csv")).unwrap();
    let s = &g.sheet;
    let (mut same, mut off) = (0usize, Vec::new());
    for row in text.lines().skip(1) {
        let c: Vec<&str> = row.split(',').collect();
        let (x, y): (f64, f64) = (c[0].parse().unwrap(), c[1].parse().unwrap());
        let want: i32 = c[2].parse().unwrap();
        let i = ((x / 32.0 - s.x0) / s.step).round() as usize;
        let j = ((y / 32.0 - s.y0) / s.step).round() as usize;
        let n = s.idx(i, j);
        let got = (g.z[n] * 128.0).round() as i32;
        if (got - want).abs() <= 1 {
            same += 1;
        } else {
            off.push(format!(
                "({:.0}, {:.0}) {} {}: {} against {} ({})",
                x / 32.0,
                y / 32.0,
                c[4],
                c[3],
                got,
                want,
                tag::name(g.tag[n])
            ));
        }
    }
    println!("{same} of {} within a quarter unit", same + off.len());
    for o in off.iter().take(40) {
        println!("  {o}");
    }
    assert!(off.is_empty(), "{} check heights differ", off.len());
}

/// Every node of the reference's dump of its whole country (`Q.bin`, `tag.bin`, `zone.bin` in
/// the directory `GM_SIX_REF` names), outside Quarry Hills, the City and the valley.
#[test]
#[ignore = "needs the reference's dump of the whole country (GM_SIX_REF)"]
fn the_six_zones_nodes_are_the_reference_s() {
    let dir = PathBuf::from(std::env::var("GM_SIX_REF").expect("GM_SIX_REF"));
    let q: Vec<i32> = std::fs::read(dir.join("Q.bin"))
        .unwrap()
        .chunks(4)
        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    let t = std::fs::read(dir.join("tag.bin")).unwrap();
    let (g, inp) = country_ground();
    assert_eq!(q.len(), g.z.len());
    let keep: Vec<i8> = ["qh", "city", "mv"]
        .iter()
        .map(|z| inp.zone_index(z).unwrap() as i8)
        .collect();
    let s = &g.sheet;
    let (mut nodes, mut same, mut tags) = (0usize, 0usize, 0usize);
    let mut by: std::collections::BTreeMap<String, (usize, i32)> = Default::default();
    let mut worst: Vec<(i32, usize)> = Vec::new();
    for n in 0..q.len() {
        let zone = g.zone[n];
        let got = (g.z[n] * 128.0).round() as i32;
        let key = if keep.contains(&zone) {
            if got != q[n] {
                let e = by
                    .entry(format!("kept {}", inp.zone_order[zone as usize].0))
                    .or_default();
                e.0 += 1;
                e.1 = e.1.max((got - q[n]).abs());
            }
            continue;
        } else {
            format!(
                "{} {}",
                if zone >= 0 {
                    inp.zone_order[zone as usize].0.as_str()
                } else {
                    "out"
                },
                tag::name(t[n])
            )
        };
        nodes += 1;
        if (got - q[n]).abs() <= 1 {
            same += 1;
        } else {
            let e = by.entry(key).or_default();
            e.0 += 1;
            e.1 = e.1.max((got - q[n]).abs());
            worst.push(((got - q[n]).abs(), n));
        }
        if g.tag[n] == t[n] {
            tags += 1;
        }
    }
    worst.sort();
    worst.reverse();
    println!("{same} of {nodes} nodes within a quarter unit, {tags} of the same tag");
    for (k, (c, m)) in &by {
        println!("  {k}: {c} differ, the most by {m} quarter units");
    }
    for &(d, n) in worst.iter().take(30) {
        let (i, j) = (n % s.w, n / s.w);
        println!(
            "  ({:.0}, {:.0}): {} against {} ({} quarter units; ours {}, theirs {})",
            s.x(i),
            s.y(j),
            (g.z[n] * 128.0).round(),
            q[n],
            d,
            tag::name(g.tag[n]),
            tag::name(t[n])
        );
    }
    assert_eq!(same, nodes);
}

/// A road's shoulders wear the verge only on the open grass and by the fields (`[verge] on`,
/// G16): through the drawn moor and the marsh they wear the heather and the marsh, so that no
/// bright meadow lies in blobs along the roads there, while the grass zones keep their verge.
#[test]
fn a_road_s_shoulders_wear_the_ground_they_cross_off_the_grass() {
    let (g, _) = country_ground();
    let six = Six::load(&dir("six"), &["hm", "of", "lc", "sm", "rm", "sc"]).unwrap();
    let mut inp = Inputs::load(&dir("pair")).unwrap();
    for c in &six.palette {
        if !inp.palette.iter().any(|p| p.key == c.key) {
            inp.palette.push(c.clone());
        }
    }
    let h = super::super::heights::round(g).unwrap();
    let water = super::water::levels(g, &inp, &six).unwrap();
    let sk = super::kinds::SixKinds::new(&inp, &six, g, water).unwrap();
    let key = |k: &str| inp.palette.iter().position(|c| c.key == k).unwrap() as u8;
    let (verge, moor, marsh) = (key("bo_verge"), key("bo_moor"), key("bo_marsh"));
    let (moor_line, marsh_line) = (inp.pts("moor").unwrap(), inp.pts("marsh").unwrap());
    let rs = g.six_roads.as_ref().unwrap();
    let s = &g.sheet;
    // shoulders (formation beyond the width) in the moor, in the marsh, and verges anywhere
    let (mut in_moor, mut in_marsh, mut verges, mut wrong) = (0, 0, 0, Vec::new());
    for j in 0..s.h - 1 {
        for i in 0..s.w - 1 {
            let n = s.idx(i, j);
            let d = g.road_at[n];
            if g.tag[n] != tag::ROAD || d.is_nan() || !sk.decides(g.zone[n]) {
                continue;
            }
            if f64::from(d) <= rs.roads[usize::from(g.road_of[n]) - 1].half {
                continue;
            }
            let (x, y) = (s.x(i) + s.step / 2.0, s.y(j) + s.step / 2.0);
            let k = sk.of(g, &h, i, j);
            verges += usize::from(k == verge);
            if super::super::geom::in_poly(&moor_line, x, y) {
                in_moor += 1;
                if k != moor {
                    wrong.push(format!("({x:.0}, {y:.0}) in the moor wears {k}"));
                }
            } else if super::super::geom::in_poly(&marsh_line, x, y) {
                in_marsh += 1;
                if k != marsh {
                    wrong.push(format!("({x:.0}, {y:.0}) in the marsh wears {k}"));
                }
            }
        }
    }
    println!("shoulder cells: {in_moor} in the moor, {in_marsh} in the marsh, {verges} verges");
    for w in wrong.iter().take(20) {
        println!("  {w}");
    }
    assert!(
        in_moor > 100 && in_marsh > 20,
        "the roads cross the moor and the marsh"
    );
    assert!(verges > 100, "the grass zones keep their verges");
    assert!(
        wrong.is_empty(),
        "{} shoulders off their ground",
        wrong.len()
    );
}

/// The world's-edge mountains outside the valley's stretch (G16, `[mountains]`): the rule moves
/// the faces beyond the line and nothing of a zone, nothing another rule wrote, and grows no
/// walkable ground a flood from the zones reaches.
#[test]
fn the_country_s_mountains_move_no_ground_of_a_zone() {
    let inp = Inputs::load(&dir("pair")).unwrap();
    let six = Six::load(&dir("six"), &["hm", "of", "lc", "sm", "rm", "sc"]).unwrap();
    let v = Valley::load(&dir("valley")).unwrap();
    let mut g = Ground::build_with(&inp, Some(&six)).unwrap();
    let ed = Edges::new(&inp).unwrap();
    super::super::valley::ground::apply_with(&mut g, &inp, &v, &mut |g| {
        fill_hollows(g, &inp, &six, &ed).map(|_| ())
    })
    .unwrap();
    let before = g.z.clone();
    let out = super::ground::mountains(&mut g, &inp, &six).unwrap();
    for (k, m) in out.iter().enumerate() {
        println!(
            "stretch {k}: {} nodes looked at, {} kept, {} moved (up {:.1} m, down {:.1} m), {} cells newly walkable, the zones' flood grew by {}",
            m.ring, m.kept, m.moved, m.raised, m.lowered, m.newly_walkable, m.grew
        );
    }
    let moved: Vec<usize> = (0..g.z.len()).filter(|&n| g.z[n] != before[n]).collect();
    let wrong = moved
        .iter()
        .filter(|&&n| g.zone[n] >= 0 || g.tag[n] != super::super::ground::shaped::NATURAL)
        .count();
    println!(
        "{} nodes moved, {wrong} of a zone or another rule's",
        moved.len()
    );
    assert_eq!(out.len(), 2);
    assert!(
        out.iter().all(|m| m.moved > 10_000),
        "both stretches shaped"
    );
    assert_eq!(wrong, 0);
    assert!(out.iter().all(|m| m.grew == 0), "no walkable ground grew");
}

/// The gorge's far wall shaped (G16, `[gorge] far_wall_relief`): only the far wall's nodes
/// move, all of them more than its foot's distance west of the gorge's line (the floor, the
/// water and the Broken Bridge's piers keep theirs), and the mountains' natural ground beyond
/// its north end by what the mountains' rule makes of the wall's new heights; no zone's node.
#[test]
fn the_gorge_s_far_wall_alone_takes_its_relief() {
    let (g, inp) = country_ground();
    let mut six = Six::load(&dir("six"), &["hm", "of", "lc", "sm", "rm", "sc"]).unwrap();
    let from = six.f64(&["gorge", "far_wall", "from_m"]).unwrap();
    six.params
        .get_mut("gorge")
        .and_then(|t| t.as_table_mut())
        .unwrap()
        .remove("far_wall_relief")
        .unwrap();
    let v = Valley::load(&dir("valley")).unwrap();
    let mut plain = Ground::build_with(inp, Some(&six)).unwrap();
    let ed = Edges::new(inp).unwrap();
    super::super::valley::ground::apply_with(&mut plain, inp, &v, &mut |g| {
        fill_hollows(g, inp, &six, &ed).map(|_| ())
    })
    .unwrap();
    super::ground::mountains(&mut plain, inp, &six).unwrap();
    let s = &g.sheet;
    let (mut moved, mut most, mut wrong) = (0usize, 0.0f64, 0usize);
    for j in 0..s.h {
        for i in 0..s.w {
            let n = s.idx(i, j);
            let dz = (g.z[n] - plain.z[n]).abs();
            if dz == 0.0 {
                continue;
            }
            moved += 1;
            most = most.max(dz);
            let (x, y) = (s.x(i), s.y(j));
            // the far wall's own, or the mountains' beyond the gorge's north end, whose
            // relief grows from the height of the ground it keeps (the wall's among it)
            let wall = g.tag[n] == tag::GORGE && x <= ed.gorge_x(y) - from;
            let mountain = g.tag[n] == super::super::ground::shaped::NATURAL;
            if g.zone[n] >= 0 || !(wall || mountain) {
                wrong += 1;
            }
        }
    }
    println!("the far wall: {moved} nodes moved, the most {most:.1} m; {wrong} elsewhere");
    assert_eq!(wrong, 0);
    assert!(moved > 10_000 && most > 20.0, "{moved} {most}");
}

/// The lake's and the tarn's strand (G16, `[water] strand`): pale gravel along the water
/// outside each outline, under its height over the level, where no reed bed is.
#[test]
fn the_lake_and_the_tarn_have_a_strand() {
    let (g, _) = country_ground();
    let six = Six::load(&dir("six"), &["hm", "of", "lc", "sm", "rm", "sc"]).unwrap();
    let mut inp = Inputs::load(&dir("pair")).unwrap();
    for c in &six.palette {
        if !inp.palette.iter().any(|p| p.key == c.key) {
            inp.palette.push(c.clone());
        }
    }
    let h = super::super::heights::round(g).unwrap();
    let water = super::water::levels(g, &inp, &six).unwrap();
    let sk = super::kinds::SixKinds::new(&inp, &six, g, water).unwrap();
    let kind = six.str(&["water", "strand", "kind"]).unwrap();
    let strand = inp.palette.iter().position(|c| c.key == kind).unwrap() as u8;
    let over = six.f64(&["water", "strand", "over_level_m"]).unwrap();
    let s = &g.sheet;
    for key in ["lake", "tarn"] {
        let pl = inp.pts(six.str(&["water", key, "line"]).unwrap()).unwrap();
        let level = six.f64(&["water", key, "level_m"]).unwrap();
        let b = super::super::geom::bounds(&pl);
        let (mut cells, mut high) = (0, 0);
        for j in 0..s.h - 1 {
            for i in 0..s.w - 1 {
                let (x, y) = (s.x(i), s.y(j));
                if x < b[0] - 20.0 || x > b[1] + 20.0 || y < b[2] - 20.0 || y > b[3] + 20.0 {
                    continue;
                }
                if sk.of(g, &h, i, j) == strand {
                    cells += 1;
                    let z = f64::from(h.q[s.idx(i, j)]) / 128.0;
                    high += usize::from(z >= level + over);
                }
            }
        }
        println!("the {key}: {cells} cells of strand, {high} over its height");
        assert!(cells > 30, "the {key} has a strand");
        assert_eq!(high, 0);
    }
}

/// docs/WORLD.md 2.3, "Deep water carries a body back": the waist the zone carries a body
/// back by (`gm_land::regions::WAIST`) is the one the six zones' shelves are shaped by and
/// `land check` closes the deep by (`[water] waist_u`), and the valley's.
#[test]
fn the_zone_s_waist_is_the_generator_s() {
    let six = Six::load(&dir("six"), &["hm", "of", "lc", "sm", "rm", "sc"]).unwrap();
    let zone = f64::from(gm_land::regions::WAIST);
    assert_eq!(six.f64(&["water", "waist_u"]).unwrap(), zone);
    assert_eq!(super::super::valley::ground::WAIST_M * 32.0, zone);
}
