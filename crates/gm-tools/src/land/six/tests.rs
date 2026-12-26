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
        (g, inp)
    })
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
