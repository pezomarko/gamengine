//! The six zones' water (W8 2.4): a level a node, for the kinds (`waterLevels`), and the
//! bodies of the land's `WATR` section (W8 1.5): the tarn at its level and outline, the
//! stream's and Forest Brook's reaches as the band of their channel's half width between their
//! weirs, squared at both ends, the six pans' brine. The sea, the lake and the river's reaches
//! are the pair's (`land/mod.rs` `waters`).

use anyhow::Result;
use gm_land::regions::Water;

use super::super::geom::{Indexed, SegIndex, bounds, in_poly};
use super::super::ground::Ground;
use super::super::inputs::Inputs;
use super::super::valley::lines::pt_at;
use super::Six;
use super::ground::{Channel, brook_model, pans, river_model, stream_model};

/// What water a node is under.
pub mod body {
    pub const SEA: u8 = 1;
    pub const LAKE: u8 = 2;
    pub const TARN: u8 = 3;
    pub const RIVER: u8 = 4;
    pub const STREAM: u8 = 5;
    pub const BROOK: u8 = 6;
    pub const PAN: u8 = 7;
}

/// Each node's water level (NaN: dry) and which water it is (`waterLevels`).
pub struct Levels {
    pub level: Vec<f32>,
    pub body: Vec<u8>,
}

fn channel_sub(m: &Channel) -> (Vec<[f64; 2]>, Vec<f64>) {
    let (mut sub, mut s) = (Vec::new(), Vec::new());
    for (k, p) in m.pts.iter().enumerate() {
        if m.s[k] >= m.s0 - 6.0 {
            sub.push(*p);
            s.push(m.s[k]);
        }
    }
    (sub, s)
}

pub fn levels(g: &Ground, inp: &Inputs, six: &Six) -> Result<Levels> {
    let n = g.z.len();
    let mut level = vec![f32::NAN; n];
    let mut kind = vec![0u8; n];
    let sea = six.f64(&["water", "sea", "level_m"])?;
    for k in 0..n {
        if g.z[k] < sea {
            level[k] = sea as f32;
            kind[k] = body::SEA;
        }
    }
    let s = &g.sheet;
    let each = |bb: [f64; 4], f: &mut dyn FnMut(usize, f64, f64)| {
        if let Some(([i0, i1], [j0, j1])) = s.nodes_in(bb) {
            for j in j0..=j1 {
                for i in i0..=i1 {
                    f(s.idx(i, j), s.x(i), s.y(j));
                }
            }
        }
    };
    for (key, b) in [("lake", body::LAKE), ("tarn", body::TARN)] {
        let pl = inp.pts(six.str(&["water", key, "line"])?)?;
        let lv = six.f64(&["water", key, "level_m"])? as f32;
        each(bounds(&pl), &mut |k, x, y| {
            if in_poly(&pl, x, y) {
                level[k] = lv;
                kind[k] = b;
            }
        });
    }
    for (m, b) in [
        (river_model(inp, six)?, body::RIVER),
        (stream_model(inp, six)?, body::STREAM),
        (brook_model(inp, six)?, body::BROOK),
    ] {
        let (sub, sub_s) = channel_sub(&m);
        let idx = SegIndex::new(vec![Indexed {
            pts: sub.clone(),
            s: sub_s,
            reach: m.hw,
        }]);
        let bb = bounds(&sub);
        each(
            [bb[0] - m.hw, bb[1] + m.hw, bb[2] - m.hw, bb[3] + m.hw],
            &mut |k, x, y| {
                let Some(q) = idx.one(x, y) else { return };
                if q.s < m.s0 {
                    return;
                }
                let lv = m.level_at(q.s);
                if lv > g.z[k] {
                    level[k] = if level[k].is_nan() {
                        lv as f32
                    } else {
                        level[k].max(lv as f32)
                    };
                    kind[k] = b;
                }
            },
        );
    }
    let size = six.f64s(&["pans", "size_m"])?;
    let (hx, hy) = (size[0] / 2.0, size[1] / 2.0);
    let brine = six.f64(&["pans", "brine_m"])?;
    for [cx, cy] in pans(inp)? {
        each([cx - hx, cx + hx, cy - hy, cy + hy], &mut |k, _, _| {
            if brine > g.z[k] {
                level[k] = brine as f32;
                kind[k] = body::PAN;
            }
        });
    }
    Ok(Levels { level, body: kind })
}

/// A point in whole units.
fn units(p: [f64; 2]) -> [i32; 2] {
    [(p[0] * 32.0).round() as i32, (p[1] * 32.0).round() as i32]
}

/// A reach as a body: the band of the channel's half width from `s0` to `s1` along its line,
/// a point every sample between, squared at both ends.
fn band(m: &Channel, s0: f64, s1: f64) -> Vec<[i32; 2]> {
    let mut at: Vec<f64> = vec![s0];
    at.extend(m.s.iter().copied().filter(|&v| v > s0 && v < s1));
    at.push(s1);
    let side = |v: f64| {
        let a = pt_at(&m.pts, &m.s, v - 1.0);
        let b = pt_at(&m.pts, &m.s, v + 1.0);
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2))
            .sqrt()
            .max(1e-9);
        [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
    };
    let mut left = Vec::with_capacity(at.len());
    let mut right = Vec::with_capacity(at.len());
    for &v in &at {
        let p = pt_at(&m.pts, &m.s, v);
        let nv = side(v);
        left.push(units([p[0] + nv[0] * m.hw, p[1] + nv[1] * m.hw]));
        right.push(units([p[0] - nv[0] * m.hw, p[1] - nv[1] * m.hw]));
    }
    right.reverse();
    left.extend(right);
    left.dedup();
    left
}

/// The six zones' bodies of water but the sea, the lake and the river (the pair's): the tarn,
/// the stream's reaches below the Narrows, Forest Brook's reaches, the pans.
pub fn bodies(inp: &Inputs, six: &Six) -> Result<Vec<Water>> {
    let mut out = Vec::new();
    let tarn = inp.pts(six.str(&["water", "tarn", "line"])?)?;
    let mut outline: Vec<[i32; 2]> = tarn.iter().map(|p| units(*p)).collect();
    if outline.first() == outline.last() {
        outline.pop();
    }
    out.push(Water {
        key: "tarn".into(),
        level: (six.f64(&["water", "tarn", "level_m"])? * 128.0).round() as i32,
        outline,
    });
    for (m, key) in [
        (stream_model(inp, six)?, "stream"),
        (brook_model(inp, six)?, "brook"),
    ] {
        for (k, &(s0, s1, level)) in m.reaches.iter().enumerate() {
            if s1 - s0 < 0.5 {
                continue;
            }
            out.push(Water {
                key: format!("{key}.{:02}", k + 1),
                level: (level * 128.0).round() as i32,
                outline: band(&m, s0, s1),
            });
        }
    }
    let size = six.f64s(&["pans", "size_m"])?;
    let (hx, hy) = (size[0] / 2.0, size[1] / 2.0);
    let brine = (six.f64(&["pans", "brine_m"])? * 128.0).round() as i32;
    for (k, [cx, cy]) in pans(inp)?.into_iter().enumerate() {
        out.push(Water {
            key: format!("pan.{}", k + 1),
            level: brine,
            outline: [
                [cx - hx, cy - hy],
                [cx + hx, cy - hy],
                [cx + hx, cy + hy],
                [cx - hx, cy + hy],
            ]
            .into_iter()
            .map(units)
            .collect(),
        });
    }
    Ok(out)
}
