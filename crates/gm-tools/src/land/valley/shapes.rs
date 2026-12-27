//! Shapes of the valley that did not read (G19, 2026-12-27; docs/WORLD.md 16): each a rule of
//! its own beside the rule whose ground it reshapes, read from a table of its own in
//! `params.toml`, and skipped when that table is not there.
//!
//! - `[quarry_shape]`: the Old Quarry as a wound in a hill. A hill raised behind the arc of
//!   the rim that looks down the Dungeon Road to the Green (before the quarry's own cut), so
//!   that the quarry's back wall stands over the meadow in front of it; then every face of the
//!   quarry cut steep from where W5's toe ended (the toe cut away, so a face is one steep cell
//!   on the 4 m sheet and wears the quarry's pale rock all the way up), the back wall in two
//!   lifts with a bench between, and the top of every face wearing the quarry too.

use anyhow::{Result, anyhow};

use super::super::geom::{Indexed, P, SegIndex, in_poly};
use super::super::ground::Ground;
use super::super::inputs::Inputs;
use super::Valley;
use super::ground::tag;
use super::lines::{bbox, closed};

/// The table of the quarry's shape, as `params.toml`'s `[quarry_shape]` gives it.
struct QuarryShape {
    centre: P,
    /// Bearings from the centre (degrees, 0 east, 90 north): nothing, full, full, nothing.
    bearings: [f64; 4],
    crest: f64,
    top: f64,
    back_run: f64,
    reach: f64,
    rise: f64,
    foot: f64,
    bench: f64,
    bench_width: f64,
    lip: f64,
}

impl QuarryShape {
    fn of(v: &Valley) -> Result<Option<QuarryShape>> {
        if !v.params.contains_key("quarry_shape") {
            return Ok(None);
        }
        let f = |k: &str| v.f64(&["quarry_shape", k]);
        let b = v.f64s(&["quarry_shape", "bearings_deg"])?;
        let bearings: [f64; 4] = b
            .try_into()
            .map_err(|_| anyhow!("[quarry_shape] bearings_deg: four bearings"))?;
        Ok(Some(QuarryShape {
            centre: v.pt(&["quarry_shape", "centre_m"])?,
            bearings,
            crest: f("crest_m")?,
            top: f("top_m")?,
            back_run: f("back_run_per_rise")?,
            reach: f("reach_m")?,
            rise: f("face_rise_per_run")?,
            foot: f("foot_out_m")?,
            bench: v.f64(&["quarry_shape", "bench", "level_m"])?,
            bench_width: v.f64(&["quarry_shape", "bench", "width_m"])?,
            lip: f("lip_m")?,
        }))
    }

    /// How much of the back wall a point at `(x, y)` is: 1 on the arc that looks down the
    /// road, growing from nothing over the arc's two fades (smoothstep), nothing beyond.
    fn weight(&self, x: f64, y: f64) -> f64 {
        let a = (y - self.centre[1])
            .atan2(x - self.centre[0])
            .to_degrees()
            .rem_euclid(360.0);
        let [b0, b1, b2, b3] = self.bearings;
        let t = if a <= b0 || a >= b3 {
            0.0
        } else if a < b1 {
            (a - b0) / (b1 - b0)
        } else if a > b2 {
            (b3 - a) / (b3 - b2)
        } else {
            1.0
        };
        t * t * (3.0 - 2.0 * t)
    }

    /// A steep face's height over its tier `e` metres outside its drawn line: nothing to the
    /// foot, then `rise` a metre.
    fn face(&self, e: f64) -> f64 {
        self.rise * (e - self.foot).max(0.0)
    }

    /// The back wall's height over the rim's tier `e` metres outside the rim: the first lift
    /// to the bench, the bench, the second lift.
    fn back(&self, level: f64, e: f64) -> f64 {
        let lift = self.bench - level;
        let first = self.face(e);
        if first <= lift {
            return first;
        }
        let from = self.foot + lift / self.rise + self.bench_width;
        lift + self.rise * (e - from).max(0.0)
    }
}

/// The quarry's three drawn lines (`quarry.<k>`, its two steps) and their tiers' levels.
fn quarry_lines(inp: &Inputs, v: &Valley) -> Result<([Vec<P>; 3], Vec<f64>)> {
    let k = v.f64(&["quarry", "k"])? as i64;
    let curves = [
        inp.pts(&format!("quarry.{k}"))?,
        inp.pts(&format!("quarry.{k}.step1"))?,
        inp.pts(&format!("quarry.{k}.step2"))?,
    ];
    let level = v.f64s(&["quarry", "levels_m"])?;
    if level.len() != 3 {
        return Err(anyhow!("[quarry] levels_m: three levels"));
    }
    Ok((curves, level))
}

/// The nodes of the valley in a box (west, east, south, north), with their places.
fn nodes_in(g: &Ground, mv: i8, bb: [f64; 4]) -> Vec<(usize, f64, f64)> {
    let mut out = Vec::new();
    if let Some(([i0, i1], [j0, j1])) = g.sheet.nodes_in(bb) {
        for j in j0..=j1 {
            for i in i0..=i1 {
                let n = g.sheet.idx(i, j);
                if g.zone[n] == mv {
                    out.push((n, g.sheet.x(i), g.sheet.y(j)));
                }
            }
        }
    }
    out
}

/// The hill behind the quarry's back wall (`[quarry_shape]`, before the quarry's cut): raise
/// only, on the valley's nodes outside the rim. Its top is level at the crest out to `top_m`
/// from the rim, then falls `back_run_per_rise` to the ground; on the arc's fades the raise is
/// that much of the way (the weight), and nothing beyond them.
pub fn quarry_hill(g: &mut Ground, inp: &Inputs, v: &Valley, mv: i8) -> Result<()> {
    let Some(q) = QuarryShape::of(v)? else {
        return Ok(());
    };
    let (curves, _) = quarry_lines(inp, v)?;
    let rim = &curves[0];
    let idx = SegIndex::new(vec![Indexed::new(closed(rim), q.reach)]);
    let b = bbox(rim);
    let bb = [
        b[0] - q.reach,
        b[1] + q.reach,
        b[2] - q.reach,
        b[3] + q.reach,
    ];
    for (n, x, y) in nodes_in(g, mv, bb) {
        let w = q.weight(x, y);
        if w <= 0.0 || in_poly(rim, x, y) {
            continue;
        }
        let Some(near) = idx.one(x, y) else {
            continue;
        };
        let hill = q.crest - (near.d - q.top).max(0.0) / q.back_run;
        if hill > g.z[n] {
            g.z[n] += w * (hill - g.z[n]);
        }
    }
    Ok(())
}

/// The quarry's faces (`[quarry_shape]`, after the quarry's cut): cut only. Every face outside
/// its drawn line stands steep from `foot_out_m` (where W5's toe ended), at
/// `face_rise_per_run`; on the back wall's arc the rim's face goes up in two lifts with a bench
/// between. Every node it cuts is the quarry's, and so is every natural node at the top of a
/// face (more than `lip_m` over a neighbour of the quarry's): a face's cells wear the quarry
/// up to its brink.
pub fn quarry_faces(g: &mut Ground, inp: &Inputs, v: &Valley, mv: i8) -> Result<()> {
    let Some(q) = QuarryShape::of(v)? else {
        return Ok(());
    };
    let (curves, level) = quarry_lines(inp, v)?;
    let reach = 40.0;
    let idx: Vec<SegIndex> = curves
        .iter()
        .map(|c| SegIndex::new(vec![Indexed::new(closed(c), reach)]))
        .collect();
    let b = bbox(&curves[0]);
    let bb = [b[0] - reach, b[1] + reach, b[2] - reach, b[3] + reach];
    let nodes = nodes_in(g, mv, bb);
    for &(n, x, y) in &nodes {
        let mut p = f64::INFINITY;
        for t in 0..3 {
            if in_poly(&curves[t], x, y) {
                continue;
            }
            let Some(near) = idx[t].one(x, y) else {
                continue;
            };
            let over = if t == 0 && q.weight(x, y) > 0.0 {
                q.back(level[0], near.d)
            } else {
                q.face(near.d)
            };
            p = p.min(level[t] + over);
        }
        if p < g.z[n] {
            g.z[n] = p;
            g.tag[n] = tag::QUARRY;
        }
    }
    let s = g.sheet;
    let mut lip = Vec::new();
    for &(n, _, _) in &nodes {
        if g.tag[n] != 0 {
            continue;
        }
        let (i, j) = (n % s.w, n / s.w);
        let under = (j.saturating_sub(1)..=(j + 1).min(s.h - 1))
            .flat_map(|jj| (i.saturating_sub(1)..=(i + 1).min(s.w - 1)).map(move |ii| (ii, jj)))
            .any(|(ii, jj)| {
                let k = s.idx(ii, jj);
                g.tag[k] == tag::QUARRY && g.z[n] - g.z[k] > q.lip
            });
        if under {
            lip.push(n);
        }
    }
    for n in lip {
        g.tag[n] = tag::QUARRY;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape() -> QuarryShape {
        QuarryShape {
            centre: [0.0, 0.0],
            bearings: [55.0, 75.0, 140.0, 160.0],
            crest: 311.0,
            top: 30.0,
            back_run: 4.0,
            reach: 120.0,
            rise: 3.0,
            foot: 4.5,
            bench: 297.0,
            bench_width: 6.0,
            lip: 2.0,
        }
    }

    #[test]
    fn the_back_wall_goes_up_in_two_lifts_with_a_bench_between() {
        let q = shape();
        assert_eq!(q.back(283.0, 0.0), 0.0);
        assert_eq!(q.back(283.0, 4.5), 0.0);
        assert!((q.back(283.0, 4.5 + 14.0 / 3.0) - 14.0).abs() < 1e-9);
        assert_eq!(q.back(283.0, 12.0), 14.0);
        assert_eq!(q.back(283.0, 15.0), 14.0);
        assert!((q.back(283.0, 4.5 + 28.0 / 3.0 + 6.0) - 28.0).abs() < 1e-9);
        // An ordinary face: steep from its foot, never over W5's.
        for k in 0..400 {
            let e = f64::from(k) * 0.1;
            assert!(q.face(e) <= super::super::lines::pit_face(e) + 1e-9);
        }
    }

    #[test]
    fn the_back_wall_is_the_arc_that_looks_down_the_road() {
        let q = shape();
        let at = |deg: f64| {
            let r = deg.to_radians();
            q.weight(100.0 * r.cos(), 100.0 * r.sin())
        };
        assert_eq!(at(50.4), 0.0);
        assert_eq!(at(55.0), 0.0);
        assert_eq!(at(78.0), 1.0);
        assert_eq!(at(104.5), 1.0);
        assert!(at(65.0) > 0.0 && at(65.0) < 1.0);
        assert_eq!(at(160.0), 0.0);
        assert_eq!(at(-67.0), 0.0);
    }
}
