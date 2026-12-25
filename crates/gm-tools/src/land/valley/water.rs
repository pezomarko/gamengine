//! The valley's water (study W10 2.3 to 2.5, 2.9): each node's level where water stands over
//! it (the reference's `waterLevels`: the head reach, the pool, the stream's reaches and the
//! mill's pond, the race, the fishpond), for the kinds.

use anyhow::Result;

use super::super::geom::{Indexed, P, SegIndex, dist};
use super::super::ground::Ground;
use super::Valley;
use super::ground::{ReachKind, ValleyGround};
use super::lines::bbox;

/// Which water a node's level is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Stream,
    Pool,
    Pond,
    Race,
    Head,
    Fishpond,
}

/// Each node's water level (NaN where it is dry) and which water it is, as the reference
/// keeps them (single precision).
pub struct Levels {
    pub level: Vec<f32>,
    pub body: Vec<Option<Body>>,
}

impl Levels {
    fn put(&mut self, g: &Ground, n: usize, lv: f64, b: Body) {
        if lv > g.z[n] {
            let cur = self.level[n];
            self.level[n] = if cur.is_nan() {
                lv as f32
            } else {
                f64::from(cur).max(lv) as f32
            };
            self.body[n] = Some(b);
        }
    }
}

fn each(g: &Ground, bb: [f64; 4]) -> Vec<(usize, f64, f64)> {
    let mut out = Vec::new();
    if let Some(([i0, i1], [j0, j1])) = g.sheet.nodes_in(bb) {
        for j in j0..=j1 {
            for i in i0..=i1 {
                out.push((g.sheet.idx(i, j), g.sheet.x(i), g.sheet.y(j)));
            }
        }
    }
    out
}

/// The valley's water levels on the ground as built.
pub fn levels(g: &Ground, v: &Valley, vg: &ValleyGround) -> Result<Levels> {
    let n = g.sheet.w * g.sheet.h;
    let mut w = Levels {
        level: vec![f32::NAN; n],
        body: vec![None; n],
    };
    let st = &vg.stream;
    {
        let level = v.f64(&["spring", "head_reach", "level_m"])?;
        let half = v.f64(&["spring", "head_reach", "half_width_m"])?;
        let lip = v.f64(&["spring", "fall", "lip_s_m"])?;
        let sub: Vec<P> = st
            .pts
            .iter()
            .zip(&st.s)
            .filter(|(_, s)| **s <= lip + 1.0)
            .map(|(p, _)| *p)
            .collect();
        let idx = SegIndex::new(vec![Indexed::new(sub, half)]);
        for (k, x, y) in each(g, [3700.0, 3800.0, 4040.0, 4130.0]) {
            if idx.query(x, y).first().is_some_and(|q| q.s <= lip) {
                w.put(g, k, level, Body::Head);
            }
        }
    }
    {
        let r = v.f64(&["spring", "pool", "radius_m"])?;
        let level = v.f64(&["spring", "pool", "level_m"])?;
        let pc = vg.pool;
        for (k, x, y) in each(g, [pc[0] - r, pc[0] + r, pc[1] - r, pc[1] + r]) {
            if dist([x, y], pc) <= r {
                w.put(g, k, level, Body::Pool);
            }
        }
    }
    {
        let (mut sub, mut sub_s) = (Vec::new(), Vec::new());
        for (p, s) in st.pts.iter().zip(&st.s) {
            if *s >= st.s_out - 8.0 {
                sub.push(*p);
                sub_s.push(*s);
            }
        }
        let b = bbox(&sub);
        let idx = SegIndex::new(vec![Indexed {
            pts: sub,
            s: sub_s,
            reach: 8.0,
        }]);
        for (k, x, y) in each(g, [b[0] - 8.0, b[1] + 8.0, b[2] - 8.0, b[3] + 8.0]) {
            if g.zone[k] != vg.mv {
                continue;
            }
            let Some(r) = idx.query(x, y).first().copied() else {
                continue;
            };
            if r.s < st.s_out {
                continue;
            }
            let rc = st.level_at(r.s);
            if r.d <= rc.hw {
                let b = if rc.kind == ReachKind::Pond {
                    Body::Pond
                } else {
                    Body::Stream
                };
                w.put(g, k, rc.level, b);
            }
        }
    }
    {
        let rc = &vg.race;
        let half = v.f64(&["mill", "race", "half_width_m"])?;
        let idx = SegIndex::new(vec![Indexed {
            pts: rc.pl.clone(),
            s: rc.ps.clone(),
            reach: half,
        }]);
        let b = bbox(&rc.pl);
        for (k, x, y) in each(g, [b[0] - 2.0, b[1] + 2.0, b[2] - 2.0, b[3] + 2.0]) {
            if let Some(q) = idx.query(x, y).first() {
                let lv = if q.s <= rc.sw { rc.head } else { rc.tail };
                w.put(g, k, lv, Body::Race);
            }
        }
    }
    {
        let r = v.f64s(&["water_bodies", "fishpond", "rect_m"])?;
        let level = v.f64(&["water_bodies", "fishpond", "level_m"])?;
        for (k, _, _) in each(g, [r[0], r[2], r[1], r[3]]) {
            w.put(g, k, level, Body::Fishpond);
        }
    }
    Ok(w)
}

/// A body's water as the land's region: its level in quarter units, its outline in whole
/// units.
fn region(key: String, level: f64, ring: &[P]) -> Option<gm_land::regions::Water> {
    let mut outline: Vec<[i32; 2]> = ring
        .iter()
        .map(|p| [(p[0] * 32.0).round() as i32, (p[1] * 32.0).round() as i32])
        .collect();
    outline.dedup();
    while outline.len() > 1 && outline[0] == outline[outline.len() - 1] {
        outline.pop();
    }
    (outline.len() >= 3).then(|| gm_land::regions::Water {
        key,
        level: (level * 128.0).round() as i32,
        outline,
    })
}

/// The cells of a box (west, east, south, north), widened by a cell, on the sheet.
fn cells_of(g: &Ground, bb: [f64; 4]) -> [usize; 4] {
    let s = &g.sheet;
    let c =
        |v: f64, o: f64, n: usize| ((v - o) / s.step).floor().clamp(0.0, n as f64 - 2.0) as usize;
    [
        c(bb[0] - s.step, s.x0, s.w),
        c(bb[1] + s.step, s.x0, s.w),
        c(bb[2] - s.step, s.y0, s.h),
        c(bb[3] + s.step, s.y0, s.h),
    ]
}

/// The valley's bodies of water (W10 2.3 to 2.5, 2.9), each its level's contour on the ground
/// as built (the architect's rule, docs/WORLD.md 16): the head reach on the shelf to the
/// lip, the pool to its outlet, each reach of the stream between its weirs (the mill's pond
/// among them, and W8's first reach in the valley's last metres), the head race to the
/// wheel and the tail race from it (both off the stream's channel), the fishpond. A body
/// whose water is in two pieces is two regions (`.1`, `.2`).
pub fn bodies(
    g: &Ground,
    h: &super::super::heights::Heights,
    v: &Valley,
    vg: &ValleyGround,
) -> Result<Vec<gm_land::regions::Water>> {
    use super::super::contour::{Half, Tri, outlines};
    let s = &g.sheet;
    let st = &vg.stream;
    let mut out = Vec::new();
    let mut push = |key: &str, level: f64, rings: Vec<Vec<P>>| {
        let n = rings.len();
        for (k, r) in rings.iter().enumerate() {
            let name = if n == 1 {
                key.to_string()
            } else {
                format!("{key}.{}", k + 1)
            };
            if let Some(w) = region(name, level, r) {
                out.push(w);
            }
        }
    };
    let cross = |pl: &[P], ps: &[f64], at: f64| {
        (
            super::lines::pt_at(pl, ps, at),
            super::lines::tangent_at(pl, ps, at, 3.0),
        )
    };
    // The head reach: from the head to the lip, cut at the lip.
    let lip = v.f64(&["spring", "fall", "lip_s_m"])?;
    {
        let level = v.f64(&["spring", "head_reach", "level_m"])?;
        let half = v.f64(&["spring", "head_reach", "half_width_m"])?;
        let sub: Vec<P> = st
            .pts
            .iter()
            .zip(&st.s)
            .filter(|(_, s)| **s <= lip + 1.0)
            .map(|(p, _)| *p)
            .collect();
        let idx = SegIndex::new(vec![Indexed::new(sub.clone(), half + 2.0)]);
        let (at, along) = cross(&st.pts, &st.s, lip);
        let cells = cells_of(g, bbox(&sub));
        let rings = outlines(s, &h.q, level, cells, |t: &Tri| {
            let m = t.middle(s);
            idx.query(m[0], m[1])
                .first()
                .map(|_| vec![Half::before(at, along)])
        });
        push("head", level, rings);
    }
    // The pool: its circle, cut at its outlet.
    {
        let r = v.f64(&["spring", "pool", "radius_m"])?;
        let level = v.f64(&["spring", "pool", "level_m"])?;
        let pc = vg.pool;
        let (at, along) = cross(&st.pts, &st.s, st.s_out);
        let cells = cells_of(g, [pc[0] - r, pc[0] + r, pc[1] - r, pc[1] + r]);
        let rings = outlines(s, &h.q, level, cells, |t: &Tri| {
            (dist(t.middle(s), pc) <= r + 1.0).then(|| vec![Half::before(at, along)])
        });
        push("pool", level, rings);
    }
    // The stream's reaches, each between the cross lines at its two weirs.
    {
        let (mut sub, mut sub_s) = (Vec::new(), Vec::new());
        for (p, s) in st.pts.iter().zip(&st.s) {
            if *s >= st.s_out - 8.0 {
                sub.push(*p);
                sub_s.push(*s);
            }
        }
        let idx = SegIndex::new(vec![Indexed {
            pts: sub,
            s: sub_s,
            reach: 12.0,
        }]);
        let mut stream_no = 0;
        for r in &st.reaches {
            let (a, along_a) = cross(&st.pts, &st.s, r.s0);
            let (b, along_b) = cross(&st.pts, &st.s, r.s1);
            let lo = super::lines::pt_at(&st.pts, &st.s, r.s0);
            let hi = super::lines::pt_at(&st.pts, &st.s, r.s1);
            // The reach's cells: its line's points between its ends.
            let mut pts: Vec<P> = st
                .pts
                .iter()
                .zip(&st.s)
                .filter(|(_, s)| **s >= r.s0 && **s <= r.s1)
                .map(|(p, _)| *p)
                .collect();
            pts.push(lo);
            pts.push(hi);
            let bb = bbox(&pts);
            let cells = cells_of(
                g,
                [
                    bb[0] - r.hw - 4.0,
                    bb[1] + r.hw + 4.0,
                    bb[2] - r.hw - 4.0,
                    bb[3] + r.hw + 4.0,
                ],
            );
            let rings = outlines(s, &h.q, r.level, cells, |t: &Tri| {
                let m = t.middle(s);
                let near = idx.query(m[0], m[1]);
                let q = near.first()?;
                if q.d > r.hw + 3.0 {
                    return None;
                }
                let ss: Vec<f64> = t
                    .corners(s)
                    .iter()
                    .map(|(p, _)| idx.query(p[0], p[1]).first().map_or(q.s, |n| n.s))
                    .collect();
                let (smin, smax) = ss
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| {
                        (lo.min(v), hi.max(v))
                    });
                if smax < r.s0 - 2.0 || smin > r.s1 + 2.0 {
                    return None;
                }
                let mut halves = Vec::new();
                if smin <= r.s0 + 2.0 {
                    halves.push(Half::after(a, along_a));
                }
                if smax >= r.s1 - 2.0 {
                    halves.push(Half::before(b, along_b));
                }
                Some(halves)
            });
            let key = match r.kind {
                super::ground::ReachKind::Pond => "pond".to_string(),
                _ => {
                    let k = format!("stream.{stream_no:02}");
                    stream_no += 1;
                    k
                }
            };
            push(&key, r.level, rings);
        }
    }
    // The race: the head race at the pond's level to the wheel, the tail race from it, off
    // the stream's channel.
    {
        let rc = &vg.race;
        let half = v.f64(&["mill", "race", "half_width_m"])?;
        let ridx = SegIndex::new(vec![Indexed {
            pts: rc.pl.clone(),
            s: rc.ps.clone(),
            reach: half + 2.0,
        }]);
        let sidx = SegIndex::new(vec![Indexed {
            pts: st.pts.clone(),
            s: st.s.clone(),
            reach: 12.0,
        }]);
        let (w, along) = cross(&rc.pl, &rc.ps, rc.sw);
        let cells = cells_of(g, bbox(&rc.pl));
        for (key, level, side) in [
            ("race.head", rc.head, Half::before(w, along)),
            ("race.tail", rc.tail, Half::after(w, along)),
        ] {
            let rings = outlines(s, &h.q, level, cells, |t: &Tri| {
                let m = t.middle(s);
                ridx.query(m[0], m[1]).first()?;
                if let Some(q) = sidx.query(m[0], m[1]).first()
                    && q.d <= st.level_at(q.s).hw
                {
                    return None;
                }
                Some(vec![side])
            });
            push(key, level, rings);
        }
    }
    // The fishpond.
    {
        let r = v.f64s(&["water_bodies", "fishpond", "rect_m"])?;
        let level = v.f64(&["water_bodies", "fishpond", "level_m"])?;
        let bb = [r[0], r[2], r[1], r[3]];
        let cells = cells_of(g, bb);
        let rings = outlines(s, &h.q, level, cells, |t: &Tri| {
            let m = t.middle(s);
            (m[0] >= bb[0] - 1.0
                && m[0] <= bb[1] + 1.0
                && m[1] >= bb[2] - 1.0
                && m[1] <= bb[3] + 1.0)
                .then(Vec::new)
        });
        push("fishpond", level, rings);
    }
    Ok(out)
}

/// A weir's sill (the architect's rule of 2026-12-25: a weir's sill is a solid, not the bed's
/// ramp cut by the 4 m cells): at every weir of the stream but the mill's (a row of the
/// designer's table), a stone sill across the channel by the mill weir's rule (`[mill]
/// weir`): 1 m thick, 2 m into each bank, its top 0.1 m over the reach above it, its foot 32
/// units under the lowest ground under it.
pub fn sills(
    v: &Valley,
    vg: &ValleyGround,
    surf: &super::super::surface::Surface,
) -> Result<Vec<gm_land::Solid>> {
    let st = &vg.stream;
    let over = v.f64(&["mill", "weir", "top_over_pond_m"])?;
    let thick = v.f64(&["mill", "weir", "thickness_m"])?;
    let into = v.f64(&["mill", "weir", "into_banks_m"])?;
    let mill = v.f64(&["mill", "weir", "at_s_m"])?;
    let mut out = Vec::new();
    for w in st.reaches.windows(2) {
        let (up, down) = (&w[0], &w[1]);
        if (up.s1 - mill).abs() < 1e-6 {
            continue;
        }
        let at = super::lines::pt_at(&st.pts, &st.s, up.s1);
        let t = super::lines::tangent_at(&st.pts, &st.s, up.s1, 3.0);
        let across = up.hw.max(down.hw) + into;
        let yaw = t[1].atan2(t[0]) + std::f64::consts::FRAC_PI_2;
        let (lo, _) = surf.under(at[0], at[1], 2.0 * across, thick, yaw);
        let top = (up.level + over) * 32.0;
        out.push(gm_land::make::block(
            [at[0] * 32.0, at[1] * 32.0],
            [across * 32.0, thick * 16.0],
            yaw.to_degrees(),
            (lo / 4.0).floor() - 32.0,
            top.round(),
        )?);
    }
    Ok(out)
}
