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
