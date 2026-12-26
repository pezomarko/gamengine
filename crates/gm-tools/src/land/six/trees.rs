//! The six zones' woods by rule (W8 4.5 to 9.5, `[scatter]`; its reference `trees8.mjs`):
//! the Old Forest's wood on a jittered grid of 12 m, its fringe in High Moor and Salt Marsh
//! (16 m, six in ten), the woods of Lake Country, River Mouth and Sea Cliffs (11 m), the
//! wooded rise's belt (10 m, three in four within 30 m of its line), each the placeholder
//! broadleaf `bo_tree` (the orchestrator's decision of 2026-12-26), stood as the pair's trees
//! are. A tree keeps off a road's formation and 6 m (14 m off the West Road's in the forest),
//! 4.5 m off the lake path's line, off water and 4 m, off a level area, a cut or a channel (by
//! its node's tag), off a box of the table and 8 m, off a cell steeper than 35 degrees.

use anyhow::{Result, anyhow};

use super::super::geom::{Indexed, P, SegIndex, arcs, bounds, in_poly};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::Inputs;
use super::super::surface::draw;
use super::super::things::{Builder, table_in};
use super::Six;
use super::ground::{lake_path, tag};
use super::water::Levels;

/// A tree of a rule: its rule, zone, place, scale and yaw.
pub struct Tree {
    pub rule: &'static str,
    pub zone: &'static str,
    pub at: P,
    pub scale: f64,
    pub yaw: f64,
}

/// The trees the rules make in the zones `six` opens.
pub fn trees(
    inp: &Inputs,
    six: &Six,
    g: &Ground,
    h: &Heights,
    water: &Levels,
) -> Result<Vec<Tree>> {
    let s = &g.sheet;
    let (w, hh) = (s.w, s.h);
    let q = |n: usize| f64::from(h.q[n]) / 128.0;
    let roads = &g
        .six_roads
        .as_ref()
        .ok_or_else(|| anyhow!("the six zones' roads"))?
        .roads;
    let ridx = SegIndex::new(
        roads
            .iter()
            .map(|r| Indexed::new(r.pts.clone(), 30.0))
            .collect(),
    );
    let path = lake_path(six)?;
    let ps = arcs(&path);
    let pidx = SegIndex::new(vec![Indexed {
        pts: path,
        s: ps,
        reach: 6.0,
    }]);
    let ok = [
        0,
        tag::RIDGE,
        tag::LIP,
        tag::SCARP,
        tag::LAKE_SHORE,
        tag::TARN_SHORE,
        tag::SHORE,
        tag::MOUND,
    ];
    // The table's boxes grown 8 m, as a mask of cells (sampled every 2 m, the reference's).
    let mut boxed = vec![false; (w - 1) * (hh - 1)];
    for r in table_in(&six.dir, "boxes.csv")? {
        let ya = r.num("yaw")?.to_radians();
        let (c, sn) = (ya.cos(), ya.sin());
        let (cx, cy) = (r.num("cx")? / 32.0, r.num("cy")? / 32.0);
        let (hl, hw) = (r.num("len")? / 64.0 + 8.0, r.num("wid")? / 64.0 + 8.0);
        let rad = hl.hypot(hw);
        let mut y = cy - rad;
        while y <= cy + rad {
            let mut x = cx - rad;
            while x <= cx + rad {
                let (u, v) = ((x - cx) * c + (y - cy) * sn, -(x - cx) * sn + (y - cy) * c);
                if u.abs() <= hl && v.abs() <= hw {
                    let (i, j) = (((x - s.x0) / s.step).floor(), ((y - s.y0) / s.step).floor());
                    if i >= 0.0 && j >= 0.0 && (i as usize) < w - 1 && (j as usize) < hh - 1 {
                        boxed[j as usize * (w - 1) + i as usize] = true;
                    }
                }
                x += 2.0;
            }
            y += 2.0;
        }
    }
    let keep = |x: f64, y: f64, west: f64| -> bool {
        let (fi, fj) = (((x - s.x0) / s.step).floor(), ((y - s.y0) / s.step).floor());
        if fi < 1.0 || fj < 1.0 || fi >= (w - 2) as f64 || fj >= (hh - 2) as f64 {
            return false;
        }
        let (i, j) = (fi as usize, fj as usize);
        let n = s.idx(i, j);
        if !ok.contains(&g.tag[n]) || boxed[j * (w - 1) + i] {
            return false;
        }
        for (a, b) in [(0i64, 0i64), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
            let m = s.idx((i as i64 + a) as usize, (j as i64 + b) as usize);
            let l = water.level[m];
            if !l.is_nan() && f64::from(l) > q(m) - 4.0 {
                return false;
            }
        }
        for r in ridx.query(x, y) {
            let rd = &roads[r.line];
            if r.d <= rd.a + if rd.id == "road.west" { west } else { 6.0 } {
                return false;
            }
        }
        if pidx.query(x, y).iter().any(|r| r.d <= 1.5 + 3.0) {
            return false;
        }
        let (h00, h10, h01, h11) = (q(n), q(n + 1), q(n + w), q(n + w + 1));
        let a = (h00 - h10).hypot(h10 - h11) / s.step;
        let b = (h01 - h11).hypot(h00 - h01) / s.step;
        a.max(b).atan().to_degrees() <= 35.0
    };
    let zone_at = |x: f64, y: f64| -> &'static str {
        let (i, j) = (((x - s.x0) / s.step).round(), ((y - s.y0) / s.step).round());
        if i < 0.0 || j < 0.0 || i as usize >= w || j as usize >= hh {
            return "-";
        }
        let z = g.zone[s.idx(i as usize, j as usize)];
        if z < 0 {
            return "-";
        }
        let id = inp.zone_order[z as usize].0.as_str();
        super::ZONES
            .iter()
            .find(|(k, _)| *k == id)
            .map_or("-", |(k, _)| *k)
    };
    let seed = |rule: &str| -> Result<u64> {
        six.param(&["scatter", rule, "seed"])?
            .as_integer()
            .map(|v| v as u64)
            .ok_or_else(|| anyhow!("[scatter] {rule} has no seed"))
    };
    let grid = |poly: &[P], cell: f64| {
        let b = bounds(poly);
        let (i0, i1) = ((b[0] / cell).floor() as i64, (b[1] / cell).floor() as i64);
        let (j0, j1) = ((b[2] / cell).floor() as i64, (b[3] / cell).floor() as i64);
        (i0..=i1).flat_map(move |i| (j0..=j1).map(move |j| (i, j)))
    };
    let mut out = Vec::new();
    let mut push = |rule: &'static str, zone: &'static str, at: P, scale: f64, yaw: f64| {
        if six.opens(zone) {
            out.push(Tree {
                rule,
                zone,
                at,
                scale,
                yaw,
            });
        }
    };
    // The Old Forest's wood and its fringe.
    let w0 = inp.pts("wood.00")?;
    let cl_c = six.pt(&["clearing", "centre_m"])?;
    let cl_a = six.pt(&["clearing", "semi_axes_m"])?;
    let sd = seed("old_forest")?;
    for (i, j) in grid(&w0, 12.0) {
        let [a, b, c, d] = draw(sd, i, j);
        let (x, y) = (
            12.0 * i as f64 + 1.5 + 9.0 * a,
            12.0 * j as f64 + 1.5 + 9.0 * b,
        );
        let clearing = ((x - cl_c[0]) / cl_a[0]).powi(2) + ((y - cl_c[1]) / cl_a[1]).powi(2) <= 1.0;
        if !in_poly(&w0, x, y) || zone_at(x, y) != "of" || clearing || !keep(x, y, 14.0) {
            continue;
        }
        push("old_forest", "of", [x, y], 1.3 + 0.4 * c, 360.0 * d);
    }
    let sd = seed("forest_fringe")?;
    for (i, j) in grid(&w0, 16.0) {
        let [a, b, c, d] = draw(sd, i, j);
        if c >= 0.6 {
            continue;
        }
        let (x, y) = (
            16.0 * i as f64 + 2.0 + 12.0 * a,
            16.0 * j as f64 + 2.0 + 12.0 * b,
        );
        let z = zone_at(x, y);
        if !in_poly(&w0, x, y) || (z != "hm" && z != "sm") || !keep(x, y, 6.0) {
            continue;
        }
        push(
            "forest_fringe",
            z,
            [x, y],
            1.0 + 0.4 * d,
            360.0 * ((a + b) % 1.0),
        );
    }
    // The woods of Lake Country, River Mouth and Sea Cliffs.
    let sd = seed("woods")?;
    for id in ["wood.09", "wood.10", "wood.11", "wood.12"] {
        let wd = inp.pts(id)?;
        for (i, j) in grid(&wd, 11.0) {
            let [a, b, c, d] = draw(sd, i, j);
            let (x, y) = (
                11.0 * i as f64 + 1.5 + 8.0 * a,
                11.0 * j as f64 + 1.5 + 8.0 * b,
            );
            if !in_poly(&wd, x, y) || !keep(x, y, 6.0) {
                continue;
            }
            push("woods", zone_at(x, y), [x, y], 1.0 + 0.4 * c, 360.0 * d);
        }
    }
    // The wooded rise's belt.
    let rl = inp.pts("border.lc_sc")?;
    let ri = SegIndex::new(vec![Indexed::new(rl.clone(), 30.0)]);
    let b = bounds(&rl);
    let sd = seed("rise_belt")?;
    for i in ((b[0] - 30.0) / 10.0).floor() as i64..=((b[1] + 30.0) / 10.0).floor() as i64 {
        for j in ((b[2] - 30.0) / 10.0).floor() as i64..=((b[3] + 30.0) / 10.0).floor() as i64 {
            let [a, bb, c, d] = draw(sd, i, j);
            if c >= 0.75 {
                continue;
            }
            let (x, y) = (
                10.0 * i as f64 + 1.0 + 8.0 * a,
                10.0 * j as f64 + 1.0 + 8.0 * bb,
            );
            let Some(r) = ri.one(x, y) else { continue };
            if r.d > 30.0 || r.s < 40.0 || !keep(x, y, 6.0) {
                continue;
            }
            push(
                "rise_belt",
                zone_at(x, y),
                [x, y],
                1.0 + 0.3 * d,
                360.0 * ((a + c) % 1.0),
            );
        }
    }
    Ok(out)
}

/// Stand the trees on the land: each `bo_tree` (the land's second model), its trunk a solid.
pub fn stand(b: &mut Builder, table: &crate::scenery::Table, trees: &[Tree]) -> Result<()> {
    let broad = Builder::trunk_of(table, "bo_tree")?;
    let model = b
        .out
        .models
        .iter()
        .position(|m| m == "bo_tree")
        .ok_or_else(|| anyhow!("the land lists no bo_tree"))? as u8;
    for t in trees {
        b.stand_tree(&broad, model, t.at, t.scale, t.yaw)?;
    }
    Ok(())
}
