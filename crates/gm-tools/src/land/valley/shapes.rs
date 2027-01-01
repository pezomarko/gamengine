//! Shapes of the valley that did not read (G19, 2026-12-27; docs/WORLD.md 16): each a rule of
//! its own beside the rule whose ground it reshapes, read from a table of its own in
//! `params.toml`, and skipped when that table is not there.
//!
//! - `[quarry_shape]`: the Old Quarry as a wound in a hill. A hill raised behind the arc of
//!   the rim that looks down the Dungeon Road to the Green (before the quarry's own cut), so
//!   that the quarry's back wall stands over the meadow in front of it; then every face of the
//!   quarry cut steep from where W5's toe ended (the toe cut away, so a face is one steep cell
//!   on the 4 m sheet and wears the quarry's pale rock all the way up), the back wall in two
//!   lifts with a bench between, and the top of every face wearing the quarry too. Since G25
//!   (2026-12-27) the hill's top line is broken (`crest_wave`: humps along the brink from the
//!   land's own integer noise, raise only) and spoil lies against the feet of the steep faces
//!   (`talus`: fans on the tiers' floors, their height and run from the same noise).
//! - `[door_way]`: the Dungeon's door seen from its road and the road from its door. The
//!   crest at the door's cutting's head (0.6 m over the eye of a character at the door) cut
//!   down to a level floor, the cutting's sides laid back towards the road, and the cart track
//!   brought down to the new floor where it leaves the road (after the cutting's cut).

use anyhow::{Result, anyhow};
use gm_land::noise::{ONE, ValueNoise};

use super::super::geom::{Indexed, P, SegIndex, arcs, dist, in_poly};
use super::super::ground::{Ground, shaped};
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
        self.arc(self.bearings, x, y)
    }

    /// How much of an arc of bearings from the pit's middle (nothing, full, full, nothing) a
    /// point at `(x, y)` is.
    fn arc(&self, [b0, b1, b2, b3]: [f64; 4], x: f64, y: f64) -> f64 {
        let a = (y - self.centre[1])
            .atan2(x - self.centre[0])
            .to_degrees()
            .rem_euclid(360.0);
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

/// A noise along a closed line `total` metres round: its value in 0..1 at `s` metres along
/// it, lattice points `period` metres apart (the land's own integer noise on whole units: the
/// same on every machine); over the line's last period it runs into its first, so that it
/// has no step where the line closes.
fn along(noise: &ValueNoise, s: f64, total: f64, period: f64) -> f64 {
    let p = (period * 32.0).round() as u32;
    let at =
        |s: f64| (noise.value((s * 32.0).round() as i64, 0, p) + ONE) as f64 / (2 * ONE) as f64;
    let k = smooth((s - (total - period)) / period);
    at(s) * (1.0 - k) + at(s - total) * k
}

/// A table's four bearings.
fn four(v: &Valley, path: &[&str]) -> Result<[f64; 4]> {
    v.f64s(path)?
        .try_into()
        .map_err(|_| anyhow!("{}: four bearings", path.join(".")))
}

/// A table's two numbers (from, to).
fn two(v: &Valley, path: &[&str]) -> Result<[f64; 2]> {
    v.f64s(path)?
        .try_into()
        .map_err(|_| anyhow!("{}: two numbers", path.join(".")))
}

fn seed(v: &Valley, path: &[&str]) -> Result<u64> {
    v.param(path)?
        .as_integer()
        .map(|i| i as u64)
        .ok_or_else(|| anyhow!("{}: a seed", path.join(".")))
}

/// The hill's top line (`[quarry_shape] crest_wave`, G25): humps along the brink, a slow
/// wave and a little roughness by the length along the rim, nothing where the crane stands.
struct CrestWave {
    bearings: [f64; 4],
    slow: (ValueNoise, f64, f64),
    rough: (ValueNoise, f64, f64),
    level_out: f64,
    back: f64,
    /// Where along the rim the crane stands, and how far along it from the crane the wave
    /// is nothing and full.
    crane: f64,
    crane_clear: [f64; 2],
    /// The rim's length round.
    round: f64,
}

impl CrestWave {
    fn of(v: &Valley, rim: &SegIndex) -> Result<Option<CrestWave>> {
        const T: [&str; 2] = ["quarry_shape", "crest_wave"];
        if v.param(&T).is_err() {
            return Ok(None);
        }
        let f = |a: &str, b: &str| v.f64(&[T[0], T[1], a, b]);
        let s = seed(v, &[T[0], T[1], "seed"])?;
        let crane = v.pt(&["things", "quarry", "crane", "at_m"])?;
        let crane = rim
            .one(crane[0], crane[1])
            .ok_or_else(|| anyhow!("[quarry_shape] crest_wave: the crane stands off the rim"))?
            .s;
        Ok(Some(CrestWave {
            bearings: four(v, &[T[0], T[1], "bearings_deg"])?,
            slow: (
                ValueNoise::new(s),
                f("slow", "amplitude_m")?,
                f("slow", "period_m")?,
            ),
            rough: (
                ValueNoise::new(s ^ 0x524f_5547),
                f("rough", "amplitude_m")?,
                f("rough", "period_m")?,
            ),
            level_out: v.f64(&[T[0], T[1], "level_out_m"])?,
            back: v.f64(&[T[0], T[1], "back_rise_per_run"])?,
            crane,
            crane_clear: two(v, &[T[0], T[1], "crane_clear_m"])?,
            round: rim.lines[0].s.last().copied().unwrap_or_default(),
        }))
    }

    /// The hump's top against the crest `d` metres outside the rim, `s` metres along it, at
    /// `(x, y)`: its height to `level_out_m` from the rim, then down `back_rise_per_run`
    /// (under the crest from where it has come down: the hill's own top and back are what
    /// stands there, the higher of the two).
    fn over(&self, q: &QuarryShape, x: f64, y: f64, d: f64, s: f64) -> f64 {
        let [c0, c1] = self.crane_clear;
        let clear = smooth(((s - self.crane).abs() - c0) / (c1 - c0));
        let hump = self.slow.1 * along(&self.slow.0, s, self.round, self.slow.2)
            + self.rough.1 * along(&self.rough.0, s, self.round, self.rough.2);
        q.arc(self.bearings, x, y) * clear * hump - self.back * (d - self.level_out).max(0.0)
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
/// that much of the way (the weight), and nothing beyond them. With `crest_wave` the top
/// line is broken: humps over the crest along the brink (`CrestWave::over`), raise only.
pub fn quarry_hill(g: &mut Ground, inp: &Inputs, v: &Valley, mv: i8) -> Result<()> {
    let Some(q) = QuarryShape::of(v)? else {
        return Ok(());
    };
    let (curves, _) = quarry_lines(inp, v)?;
    let rim = &curves[0];
    let idx = SegIndex::new(vec![Indexed::new(closed(rim), q.reach)]);
    let wave = CrestWave::of(v, &idx)?;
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
        let mut hill = q.crest - (near.d - q.top).max(0.0) / q.back_run;
        if let Some(wv) = &wave {
            hill = hill.max(q.crest + wv.over(&q, x, y, near.d, near.s));
        }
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

/// Spoil at the feet of the quarry's steep faces (`[quarry_shape] talus`, G25; after the
/// faces, before the ways): raise only, on the quarry's own nodes. Against the foot of each
/// drawn line's face (`foot_out_m` outside the line) an apron lies on that line's floor: as
/// high at the foot as the noise along the line says (`height_m`), running out over the floor
/// as far as a second noise says (`run_m`: two cells of the sheet or more, so that it is a
/// slope and no row of single raised nodes), so its outer edge is no line; none
/// where the face behind it is lower than `face_m` (the pit's open side, where the lines
/// have no face), none within `clear_m`'s circles, and no corner of a natural cell. With
/// `spoil_kind` a node it raises is the heap's (the spoil's kind); without, it stays the
/// quarry's rock.
pub fn quarry_talus(g: &mut Ground, inp: &Inputs, v: &Valley, mv: i8) -> Result<()> {
    const T: [&str; 2] = ["quarry_shape", "talus"];
    if v.param(&T).is_err() {
        return Ok(());
    }
    let Some(q) = QuarryShape::of(v)? else {
        return Ok(());
    };
    let f = |k: &str| v.f64(&[T[0], T[1], k]);
    let s0 = seed(v, &[T[0], T[1], "seed"])?;
    let height = two(v, &[T[0], T[1], "height_m"])?;
    let run = two(v, &[T[0], T[1], "run_m"])?;
    let period = two(v, &[T[0], T[1], "period_m"])?;
    let face = two(v, &[T[0], T[1], "face_m"])?;
    let (face_out, up, fade) = (f("face_out_m")?, f("up_face_m")?, f("clear_fade_m")?);
    let hollow = f("toe_hollow")?;
    let spoil = v
        .param(&[T[0], T[1], "spoil_kind"])?
        .as_bool()
        .ok_or_else(|| anyhow!("[quarry_shape] talus spoil_kind: true or false"))?;
    let clear: Vec<[f64; 3]> = v
        .list(&[T[0], T[1], "clear_m"])?
        .iter()
        .map(|c| {
            let n = |k: usize| c.get(k).and_then(super::num);
            Some([n(0)?, n(1)?, n(2)?])
        })
        .collect::<Option<_>>()
        .ok_or_else(|| anyhow!("[quarry_shape] talus clear_m: rows of x, y, r"))?;
    let (curves, level) = quarry_lines(inp, v)?;
    let sheet = g.sheet;
    // The ground as the faces left it, between its nodes.
    let z0 = g.z.clone();
    let at = |x: f64, y: f64| -> Option<f64> {
        let (fx, fy) = ((x - sheet.x0) / sheet.step, (y - sheet.y0) / sheet.step);
        let (i, j) = (fx.floor(), fy.floor());
        if i < 0.0 || j < 0.0 || i as usize + 1 >= sheet.w || j as usize + 1 >= sheet.h {
            return None;
        }
        let (a, b) = (fx - i, fy - j);
        let n = sheet.idx(i as usize, j as usize);
        let south = z0[n] + (z0[n + 1] - z0[n]) * a;
        let north = z0[n + sheet.w] + (z0[n + sheet.w + 1] - z0[n + sheet.w]) * a;
        Some(south + (north - south) * b)
    };
    let widest = run[1];
    // A node is a corner of four cells, and a cell is its south-west node's: the node itself
    // and the three to its west and south.
    let own: Vec<bool> = (0..z0.len())
        .map(|n| {
            let (i, j) = (n % sheet.w, n / sheet.w);
            g.tag[n] == tag::QUARRY
                && [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|&(a, b)| {
                    i < a || j < b || g.tag[sheet.idx(i - a, j - b)] != shaped::NATURAL
                })
        })
        .collect();
    for t in 0..3 {
        let ring = closed(&curves[t]);
        // Which side of the line is outside: by the way it runs round.
        let turn: f64 = ring
            .windows(2)
            .map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1])
            .sum();
        let idx = SegIndex::new(vec![Indexed::new(ring.clone(), widest + q.foot)]);
        let round = idx.lines[0].s.last().copied().unwrap_or_default();
        let (high, wide) = (
            ValueNoise::new(s0.wrapping_add(t as u64)),
            ValueNoise::new((s0 ^ 0x5749_4445).wrapping_add(t as u64)),
        );
        let b = bbox(&curves[t]);
        let r = q.foot + up;
        for (n, x, y) in nodes_in(g, mv, [b[0] - r, b[1] + r, b[2] - r, b[3] + r]) {
            // The quarry's own nodes of this line's floor or of its face over it, but the
            // corners of a cell of natural ground (a cell of the meadow or of a wood keeps
            // its slope, and with it its trees and rocks).
            if !own[n] || z0[n] < level[t] - 1e-6 {
                continue;
            }
            let Some(near) = idx.one(x, y) else {
                continue;
            };
            let e = if in_poly(&curves[t], x, y) {
                -near.d
            } else {
                near.d
            };
            // How far in from the face's foot over the floor.
            let u = q.foot - e;
            if u < -up || u > widest {
                continue;
            }
            // The face behind: how high it stands `face_out_m` beyond its foot.
            let (a, c) = (ring[near.k], ring[near.k + 1]);
            let l = dist(a, c);
            if l == 0.0 {
                continue;
            }
            let (tx, ty) = ((c[0] - a[0]) / l, (c[1] - a[1]) / l);
            let (ox, oy) = if turn > 0.0 { (ty, -tx) } else { (-ty, tx) };
            let out = q.foot + face_out;
            let Some(behind) = at(
                a[0] + (c[0] - a[0]) * near.t + ox * out,
                a[1] + (c[1] - a[1]) * near.t + oy * out,
            ) else {
                continue;
            };
            let stands = smooth((behind - level[t] - face[0]) / (face[1] - face[0]));
            let kept = clear
                .iter()
                .map(|c| smooth((dist([x, y], [c[0], c[1]]) - c[2]) / fade))
                .fold(1.0, f64::min);
            let h = stands
                * kept
                * (height[0] + (height[1] - height[0]) * along(&high, near.s, round, period[0]));
            if h <= 0.0 {
                continue;
            }
            let w = run[0] + (run[1] - run[0]) * along(&wide, near.s, round, period[1]);
            // Hollow towards its toe (`toe_hollow`: 0 a straight slope, 1 its square).
            let k = (1.0 - u / w).max(0.0);
            let top = level[t] + h * k * (1.0 - hollow + hollow * k.min(1.0));
            if top > g.z[n] {
                g.z[n] = top;
                if spoil {
                    g.tag[n] = tag::HEAP;
                }
            }
        }
    }
    Ok(())
}

/// The hill's top for what grows on it (`[scatter] quarry_top`): where a place lies on it.
pub struct HillTop {
    q: QuarryShape,
    rim: Vec<P>,
    idx: SegIndex,
}

impl HillTop {
    pub fn of(inp: &Inputs, v: &Valley) -> Result<Option<HillTop>> {
        let Some(q) = QuarryShape::of(v)? else {
            return Ok(None);
        };
        let (curves, _) = quarry_lines(inp, v)?;
        let [rim, _, _] = curves;
        let idx = SegIndex::new(vec![Indexed::new(closed(&rim), q.reach)]);
        Ok(Some(HillTop { q, rim, idx }))
    }

    /// The rim's bounds and the hill's reach beyond them.
    pub fn bounds(&self) -> [f64; 4] {
        let b = bbox(&self.rim);
        let r = self.q.reach;
        [b[0] - r, b[1] + r, b[2] - r, b[3] + r]
    }

    /// How far outside the rim a place on the hill is (metres) and how much of the back
    /// wall's arc it is (0 to 1): none inside the rim, off the arc or beyond the hill's reach.
    pub fn out(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let w = self.q.weight(x, y);
        if w <= 0.0 || in_poly(&self.rim, x, y) {
            return None;
        }
        self.idx.one(x, y).map(|n| (n.d, w))
    }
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

    /// The first build without G25's tables: the hill's top level, no talus, no stand on it.
    fn first_without_the_top() -> super::super::super::Built {
        use super::super::super::tests::{maps_dir, pair_dir, table};
        let mut v = Valley::load(&super::super::tests::valley_dir()).unwrap();
        let take = |v: &mut Valley, table: &str, key: &str| {
            let t = v.params.get_mut(table).and_then(|t| t.as_table_mut());
            t.and_then(|t| t.remove(key))
                .unwrap_or_else(|| panic!("the valley has no [{table}] {key}"));
        };
        take(&mut v, "quarry_shape", "crest_wave");
        take(&mut v, "quarry_shape", "talus");
        if v.param(&["scatter", "quarry_top"]).is_ok() {
            take(&mut v, "scatter", "quarry_top");
        }
        let creatures = super::super::super::creatures(&maps_dir().join("../../content")).unwrap();
        super::super::super::assemble(
            Inputs::load(&pair_dir()).unwrap(),
            Some(v),
            None,
            table(),
            &maps_dir(),
            Some(&creatures),
        )
        .expect("the first build without the quarry's top")
    }

    #[test]
    fn the_quarry_s_top_and_talus_raise_only_and_move_nothing_else() {
        // G25 (docs/WORLD.md 16): against the first build without its three tables, the
        // hill's humps and the talus only raise; the humps on the hill outside the rim (no
        // cell of theirs too steep for a tree), the talus on the pit's floors (low, and down
        // to the floor at a slope a body walks); the crane's stance and the ground about the
        // things on the floor stay; every tree and thing that stood stands as it stood, and
        // the stand is what the land gained.
        let with = super::super::tests::first();
        let without = &first_without_the_top();
        let v = with.valley.as_ref().unwrap();
        let s = &with.ground.sheet;
        let rim = quarry_lines(&with.inputs, v).unwrap().0[0].clone();
        let bench = v.f64(&["quarry_shape", "bench", "level_m"]).unwrap();
        let stand = v.param(&["scatter", "quarry_top"]).is_ok();
        let (mut hill, mut talus) = ((0usize, 0i32, [0.0; 2]), (0usize, 0i32, [0.0; 2]));
        let mut steepest = 0.0f64;
        let q = |b: &super::super::super::Built, n: usize| f64::from(b.heights.q[n]) / 128.0;
        for n in 0..with.heights.q.len() {
            let by = with.heights.q[n] - without.heights.q[n];
            assert!(by >= 0, "node {n} went down by {by}");
            if by == 0 {
                continue;
            }
            let (i, j) = (n % s.w, n / s.w);
            let at = [s.x(i), s.y(j)];
            // The talus: on the floors inside the rim, and at the back wall's foot under its
            // bench; the hill: everything else outside the rim.
            let part = if in_poly(&rim, at[0], at[1]) || q(without, n) < bench {
                // Over what was one level floor, down to every node beside it at 40 degrees
                // at the most.
                for (a, b) in [
                    (-1i64, -1i64),
                    (0, -1),
                    (1, -1),
                    (-1, 0),
                    (1, 0),
                    (-1, 1),
                    (0, 1),
                    (1, 1),
                ] {
                    let m = s.idx((i as i64 + a) as usize, (j as i64 + b) as usize);
                    if without.heights.q[m] != without.heights.q[n] {
                        continue;
                    }
                    let run = s.step * ((a * a + b * b) as f64).sqrt();
                    let fall = q(with, n) - q(with, m);
                    assert!(
                        fall <= 0.84 * run,
                        "the talus at {at:?} falls {fall:.2} m in {run:.1} m"
                    );
                }
                &mut talus
            } else {
                for (a, b) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
                    // A cell of natural ground at its four corners (not one at a brink).
                    let c = s.idx(i - a, j - b);
                    let corners = [c, c + 1, c + s.w, c + s.w + 1];
                    if corners.iter().any(|&k| with.ground.tag[k] != 0) {
                        continue;
                    }
                    let h = corners.map(|k| q(with, k));
                    let rise = (h[0] - h[1])
                        .hypot(h[1] - h[3])
                        .max((h[2] - h[3]).hypot(h[0] - h[2]));
                    steepest = steepest.max((rise / s.step).atan().to_degrees());
                }
                &mut hill
            };
            part.0 += 1;
            if by > part.1 {
                (part.1, part.2) = (by, at);
            }
        }
        let crane = v.pt(&["things", "quarry", "crane", "at_m"]).unwrap();
        let mut kept = vec![crane];
        kept.extend(v.pts(&["things", "quarry", "blocks", "at_m"]).unwrap());
        kept.push(v.pt(&["things", "quarry", "shelter", "at_m"]).unwrap());
        kept.push(v.pt(&["door_cutting", "door_m"]).unwrap());
        for p in &kept {
            let ([i0, i1], [j0, j1]) = s
                .nodes_in([p[0] - 6.0, p[0] + 6.0, p[1] - 6.0, p[1] + 6.0])
                .unwrap();
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let n = s.idx(i, j);
                    assert_eq!(with.heights.q[n], without.heights.q[n], "by {p:?}");
                }
            }
        }
        // Each instance that stood, where it stood (its foot's height apart: a thing on the
        // hill rises with its ground).
        let key = |i: &gm_land::file::Instance| (i.model, i.at[0], i.at[1], i.yaw, i.scale);
        let now: std::collections::HashMap<_, _> = with
            .things
            .instances
            .iter()
            .map(|i| (key(i), i.at[2]))
            .collect();
        let (mut gone, mut rose) = (0, 0);
        for i in &without.things.instances {
            match now.get(&key(i)) {
                None => gone += 1,
                Some(z) if *z > i.at[2] => rose += 1,
                Some(z) => assert_eq!(*z, i.at[2], "an instance went down"),
            }
        }
        let added = with.things.instances.len() - without.things.instances.len();
        println!(
            "the quarry's top: {} nodes of the hill raised, the most {:.2} m at {:?}, its \
             steepest natural cell {steepest:.1} degrees; {} nodes of the talus raised, the most \
             {:.2} m at {:?}; {added} instances added, {gone} of the others moved, {rose} of them up with their ground",
            hill.0,
            f64::from(hill.1) / 128.0,
            hill.2,
            talus.0,
            f64::from(talus.1) / 128.0,
            talus.2
        );
        assert!(hill.0 > 0 && talus.0 > 0);
        assert_eq!(added > 0, stand, "the stand's instances");
        assert_eq!(gone, 0);
        assert!(steepest <= 35.0, "{steepest}");
        let most = |path: &[&str]| v.f64(path).unwrap();
        let wave = most(&["quarry_shape", "crest_wave", "slow", "amplitude_m"])
            + most(&["quarry_shape", "crest_wave", "rough", "amplitude_m"]);
        assert!(f64::from(hill.1) / 128.0 <= wave + 0.01);
        let high = v.f64s(&["quarry_shape", "talus", "height_m"]).unwrap()[1];
        assert!(f64::from(talus.1) / 128.0 <= 1.2 * high + 0.01);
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
