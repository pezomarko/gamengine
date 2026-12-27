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
//! - `[door_way]`: the Dungeon's door seen from its road and the road from its door. The
//!   crest at the door's cutting's head (0.6 m over the eye of a character at the door) cut
//!   down to a level floor, the cutting's sides laid back towards the road, and the cart track
//!   brought down to the new floor where it leaves the road (after the cutting's cut).

use anyhow::{Result, anyhow};

use super::super::geom::{Indexed, P, SegIndex, arcs, dist, in_poly};
use super::super::ground::Ground;
use super::super::inputs::Inputs;
use super::Valley;
use super::ground::{ValleyGround, tag};
use super::lines::{bbox, closed, nearest_s, pt_at};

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

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The Dungeon's door's way (`[door_way]`, after the door's cutting is cut): cut only.
///
/// Along the Dungeon Road and on to the door (the cutting's axis), the floor is at most
/// `hold_m` within the half width of the axis, and the sides rise from it: the cutting's 6 m
/// and 3 in 1 within `splay.from_m` of the door, splayed to `half_width_m.head` and
/// `rise_per_run.head` by `splay.to_m` from it (smoothstep). The rule grows from nothing to full over `fade_s_m` along the
/// road (so it meets the road's own banks without a step). Nothing beyond the door's plane
/// moves, and where the floor was under `hold_m` (the door's spawns) neither does it. A
/// node it lowers off a way's formation is the cutting's. The cart track then leaves the road
/// at `hold_m` and climbs at `cart_track.grade` to its own profile, W5's cut banks beside it
/// (cut only).
pub fn door_way(g: &mut Ground, v: &Valley, vg: &ValleyGround) -> Result<()> {
    if !v.params.contains_key("door_way") {
        return Ok(());
    }
    let f = |k: &[&str]| {
        let mut p = vec!["door_way"];
        p.extend_from_slice(k);
        v.f64(&p)
    };
    let hold = f(&["hold_m"])?;
    let fade = v.f64s(&["door_way", "fade_s_m"])?;
    let (h_door, h_head) = (f(&["half_width_m", "door"])?, f(&["half_width_m", "head"])?);
    let (r_door, r_head) = (f(&["rise_per_run", "door"])?, f(&["rise_per_run", "head"])?);
    let (sp_from, sp_to) = (f(&["splay", "from_m"])?, f(&["splay", "to_m"])?);
    let grade = f(&["cart_track", "grade"])?;
    let reach = f(&["reach_m"])?;
    let way = |id: &str| {
        vg.ways
            .iter()
            .find(|w| w.id == id)
            .ok_or_else(|| anyhow!("the valley has no way {id}"))
    };
    let road = way("path.dungeon")?;
    let door = v.pt(&["door_cutting", "door_m"])?;
    let cut_from = v.f64(&["door_cutting", "from_s_m"])?;
    let floor = v.f64s(&["door_cutting", "floor_m"])?;
    // The axis: the road from where the rule begins, then on to the door.
    let first = road
        .s
        .iter()
        .position(|&s| s >= fade[0])
        .ok_or_else(|| anyhow!("[door_way] fade_s_m begins past the road's end"))?;
    let s_first = road.s[first];
    let mut ax: Vec<P> = road.pts[first..].to_vec();
    ax.push(door);
    let axs = arcs(&ax);
    let l = axs[axs.len() - 1];
    let end = ax[ax.len() - 1];
    let prev = ax[ax.len() - 2];
    let de = dist(end, prev);
    let ed = [(end[0] - prev[0]) / de, (end[1] - prev[1]) / de];
    let c = &vg.cutting;
    // The floor as the cutting and the road left it, at a station of the axis.
    let old_floor = |sa: f64| {
        let sp = s_first + sa;
        if sp <= cut_from {
            return road.height(sp);
        }
        let sc = nearest_s(&c.ax, &c.s, pt_at(&ax, &axs, sa));
        if sc <= c.s0 {
            floor[0]
        } else {
            floor[0] + (floor[1] - floor[0]) * ((sc - c.s0) / (c.length - c.s0)).min(1.0)
        }
    };
    let idx = SegIndex::new(vec![Indexed::new(ax.clone(), reach)]);
    let b = bbox(&ax);
    let bb = [b[0] - reach, b[1] + reach, b[2] - reach, b[3] + reach];
    for (n, x, y) in nodes_in(g, vg.mv, bb) {
        let Some(near) = idx.one(x, y) else {
            continue;
        };
        // Nothing at or beyond the door's plane (its front, the end face behind it).
        if (x - end[0]) * ed[0] + (y - end[1]) * ed[1] >= 0.0 {
            continue;
        }
        let w = smooth((s_first + near.s - fade[0]) / (fade[1] - fade[0]));
        if w <= 0.0 {
            continue;
        }
        let t = smooth((l - near.s - sp_from) / (sp_to - sp_from));
        let half = h_door + (h_head - h_door) * t;
        let rise = r_door + (r_head - r_door) * t;
        let target = old_floor(near.s).min(hold) + rise * (near.d - half).max(0.0);
        if target >= g.z[n] {
            continue;
        }
        g.z[n] += w * (target - g.z[n]);
        let formation = g.tag[n] == tag::ROAD && !vg.road_at[n].is_nan();
        if !formation {
            g.tag[n] = tag::CUTTING;
        }
    }
    // The cart track down to the new floor where it leaves the road.
    let ct = way("cart_track")?;
    let mut ramp = 0.0;
    for k in 0..2000 {
        let s = f64::from(k) * 0.5;
        if hold + grade * s >= ct.height(s) {
            ramp = s;
            break;
        }
    }
    let bank_run = 1.5;
    let creach = ct.a + 20.0 * bank_run;
    let cidx = SegIndex::new(vec![Indexed::new(ct.pts.clone(), creach)]);
    let cb = bbox(&ct.pts);
    let cbb = [
        cb[0] - creach,
        cb[1] + creach,
        cb[2] - creach,
        cb[3] + creach,
    ];
    for (n, x, y) in nodes_in(g, vg.mv, cbb) {
        let Some(near) = cidx.one(x, y) else {
            continue;
        };
        if near.s > ramp {
            continue;
        }
        let h = ct.height(near.s).min(hold + grade * near.s);
        let target = h + (near.d - ct.a).max(0.0) / bank_run;
        if target < g.z[n] {
            g.z[n] = target;
            if g.tag[n] == 0 {
                g.tag[n] = tag::ROAD;
            }
        }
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
