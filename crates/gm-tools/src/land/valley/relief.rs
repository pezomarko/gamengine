//! The valley's new ground (2026-12-30, the owner's decision; the designer's numbers, docs/WORLD.md
//! 16): rolling ground everywhere, named hills (`hills.csv`) and foothills at the mountains'
//! feet, raised on the valley's natural ground after the hollow fill and before the decks and
//! the mountains (`ground::apply_with`). Raise only, held by banks in absolute height from every
//! node it keeps, by the kept sight lines' corridors, by the foothills' walking guard and, last,
//! by a slope guard. Every height is exact on every machine: the land's integer noise, IEEE
//! square roots, smoothstep and a polynomial smooth minimum; no sine, exponent or arc tangent
//! (a slope is compared by its tangent).
//!
//! The rule as the designer modelled it (the design page's sections 2 to 4):
//! `R = smin(smin(rolling, cap_all) + hills, cap_hill) + smin(foothills, cap_foot)`, then the
//! corridors, the walking guard, the slope guard, a 128th of a metre.

use anyhow::{Context, Result, anyhow, bail};
use gm_land::noise::{ONE, ValueNoise};

use super::super::geom::P;
use super::super::ground::Ground;
use super::super::inputs::Inputs;
use super::Valley;
use super::ground::tag;
use super::things::Footprint;

/// A node's floor at its steepest (rise per run): a normal's z of 0.7 (45.57 degrees).
const FLOOR_RISE: f64 = 1.0202;
/// The slope guard's tolerance, as a tangent's growth for a twentieth of a degree.
const GUARD_TOL: f64 = 0.000_873;
/// The most rounds the slope guard may take before the build fails (at 2% a round a cut of a
/// raise to its half takes 35 rounds; with the strong hills it took 32, 2026-12-31).
const SLOPE_ROUNDS: usize = 4000;

/// What the rule did, for the valley's tests (the land's build prints no line of it).
#[derive(Clone, Debug, Default)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Relief {
    /// The nodes raised and the most a node rose (metres).
    pub raised: usize,
    pub most: f64,
    /// Rounds of the slope guard, and the nodes it took more than a metre off.
    pub slope_rounds: usize,
    pub slope_taken: usize,
    /// Rounds of the walking guard and the nodes that sent the foothills back.
    pub guard_rounds: usize,
    pub guard_new: usize,
    /// The foothills' nodes raised by more than half a metre.
    pub foothills: usize,
    /// For the design's model (TB-236, the ignored test that writes them): the rule's window
    /// of the sheet (its first column and row, its width and height), and on its nodes the
    /// ground at the relief's time, whether another rule moved the node (what the rule keeps
    /// as moved), the raise and the foothills' part of it before the guards.
    #[cfg(test)]
    pub window: [usize; 4],
    #[cfg(test)]
    pub before: Vec<f32>,
    #[cfg(test)]
    pub moved: Vec<bool>,
    #[cfg(test)]
    pub raise: Vec<f32>,
    #[cfg(test)]
    pub foot: Vec<f32>,
}

/// The rule's box of the sheet's nodes: the valley's outline grown by `MARGIN_M`.
struct Win {
    i0: usize,
    j0: usize,
    w: usize,
    h: usize,
    x0: f64,
    y0: f64,
    step: f64,
}

/// How far round the valley's outline the rule looks (metres): the foothills' floor within
/// 200 m of a face just outside the line, and some.
const MARGIN_M: f64 = 320.0;

impl Win {
    fn xy(&self, k: usize) -> P {
        [
            self.x0 + (k % self.w) as f64 * self.step,
            self.y0 + (k / self.w) as f64 * self.step,
        ]
    }

    fn sheet(&self, g: &Ground, k: usize) -> usize {
        g.sheet.idx(self.i0 + k % self.w, self.j0 + k / self.w)
    }

    fn len(&self) -> usize {
        self.w * self.h
    }

    /// The window's node nearest a point, if it is inside.
    fn near(&self, p: P) -> Option<usize> {
        let (i, j) = (
            ((p[0] - self.x0) / self.step).round(),
            ((p[1] - self.y0) / self.step).round(),
        );
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.w && (j as usize) < self.h)
            .then(|| j as usize * self.w + i as usize)
    }
}

/// The exact Euclidean distance (metres, at most `cap`) from each node to the nearest node of
/// `src` (Felzenszwalb and Huttenlocher's lower envelope, rows then columns).
pub(super) fn edt(src: &[bool], w: usize, h: usize, step: f64, cap: f64) -> Vec<f64> {
    const INF: f64 = 1e12;
    let mut f: Vec<f64> = src.iter().map(|&s| if s { 0.0 } else { INF }).collect();
    let n = w.max(h);
    let (mut v, mut z, mut out) = (vec![0usize; n], vec![0f64; n + 1], vec![0f64; n]);
    let mut line = vec![0f64; n];
    let mut pass = |a: &mut [f64]| {
        let n = a.len();
        let mut k = 0usize;
        v[0] = 0;
        z[0] = -INF;
        z[1] = INF;
        for q in 1..n {
            let fq = a[q] + (q * q) as f64;
            loop {
                let p = v[k];
                let s = (fq - (a[p] + (p * p) as f64)) / (2.0 * (q as f64 - p as f64));
                if s <= z[k] && k > 0 {
                    k -= 1;
                    continue;
                }
                if s <= z[k] {
                    break;
                }
                k += 1;
                v[k] = q;
                z[k] = s;
                z[k + 1] = INF;
                break;
            }
        }
        k = 0;
        for (q, o) in out.iter_mut().enumerate().take(n) {
            while z[k + 1] < q as f64 {
                k += 1;
            }
            let d = q as f64 - v[k] as f64;
            *o = d * d + a[v[k]];
        }
        a.copy_from_slice(&out[..n]);
    };
    for j in 0..h {
        pass(&mut f[j * w..(j + 1) * w]);
    }
    for i in 0..w {
        for j in 0..h {
            line[j] = f[j * w + i];
        }
        pass(&mut line[..h]);
        for j in 0..h {
            f[j * w + i] = line[j];
        }
    }
    f.iter().map(|&d| (d.sqrt() * step).min(cap)).collect()
}

/// The highest of `hgt(y) - grade |x - y|` over the nodes `y` of `src` (a chamfer sweep on the
/// nodes, eight neighbours: an octagon within 8% of round), `-inf` where none reaches; two
/// sweeps each way, as the designer's model has them.
fn cone_envelope(hgt: &[f64], src: &[bool], w: usize, h: usize, step: f64, grade: f64) -> Vec<f64> {
    let mut t: Vec<f64> = hgt
        .iter()
        .zip(src)
        .map(|(&z, &s)| if s { z } else { f64::NEG_INFINITY })
        .collect();
    let a = grade * step;
    let d = grade * step * 2f64.sqrt();
    let row_pass = |t: &mut [f64], j: usize| {
        let r = j * w;
        for i in 1..w {
            if t[r + i - 1] - a > t[r + i] {
                t[r + i] = t[r + i - 1] - a;
            }
        }
        for i in (0..w - 1).rev() {
            if t[r + i + 1] - a > t[r + i] {
                t[r + i] = t[r + i + 1] - a;
            }
        }
    };
    let from = |t: &mut [f64], j: usize, o: usize| {
        let (r, p) = (j * w, o * w);
        let prev: Vec<f64> = t[p..p + w].to_vec();
        for i in 0..w {
            let mut v = t[r + i].max(prev[i] - a);
            if i > 0 {
                v = v.max(prev[i - 1] - d);
            }
            if i + 1 < w {
                v = v.max(prev[i + 1] - d);
            }
            t[r + i] = v;
        }
    };
    for _ in 0..2 {
        for j in 0..h {
            if j > 0 {
                from(&mut t, j, j - 1);
            }
            row_pass(&mut t, j);
        }
        for j in (0..h).rev() {
            if j + 1 < h {
                from(&mut t, j, j + 1);
            }
            row_pass(&mut t, j);
        }
    }
    t
}

/// The lowest of `hgt(y) + grade |x - y|` over the nodes of `src`: a bank of `grade` rising
/// from them, `+inf` where none reaches.
fn cone_low(hgt: &[f64], src: &[bool], w: usize, h: usize, step: f64, grade: f64) -> Vec<f64> {
    let neg: Vec<f64> = hgt.iter().map(|z| -z).collect();
    cone_envelope(&neg, src, w, h, step, grade)
        .into_iter()
        .map(|z| -z)
        .collect()
}

/// `3t^2 - 2t^3` of `x` from `e0` to `e1`, clamped.
pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A smooth minimum over `k` (polynomial, no exponent): `min(a, b) - h^2 k / 4`,
/// `h = max(k - |a - b|, 0) / k`.
pub fn smin(a: f64, b: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k / 4.0
}

/// The most the ground may rise at `d` from a line kept for `big` metres: nothing within, then
/// a bank of `grade` beyond, its first `ease` metres eased in.
fn ramp(d: f64, big: f64, grade: f64, ease: f64) -> f64 {
    let t = (d - big).max(0.0);
    if t < ease {
        grade * t * t / (2.0 * ease)
    } else {
        grade * (t - ease / 2.0)
    }
}

/// The steepest rise per run at each node: the larger of its forward and backward
/// differences' gradients (the designer's `slope_deg`, as a tangent).
fn node_rise(hgt: &[f64], w: usize, h: usize, step: f64) -> Vec<f64> {
    let mut out = vec![0.0; w * h];
    for j in 0..h {
        for i in 0..w {
            let k = j * w + i;
            let fx = if i + 1 < w {
                (hgt[k + 1] - hgt[k]) / step
            } else {
                0.0
            };
            let fy = if j + 1 < h {
                (hgt[k + w] - hgt[k]) / step
            } else {
                0.0
            };
            let bx = if i > 0 {
                (hgt[k] - hgt[k - 1]) / step
            } else {
                0.0
            };
            let by = if j > 0 {
                (hgt[k] - hgt[k - w]) / step
            } else {
                0.0
            };
            out[k] = (fx * fx + fy * fy).sqrt().max((bx * bx + by * by).sqrt());
        }
    }
    out
}

/// Each cell's steeper triangle (rise per run), the cells `w - 1` by `h - 1`.
fn cell_rise(hgt: &[f64], w: usize, h: usize, step: f64) -> Vec<f64> {
    let mut out = vec![0.0; (w - 1) * (h - 1)];
    for j in 0..h - 1 {
        for i in 0..w - 1 {
            out[j * (w - 1) + i] = rise_at(hgt, w, step, j * w + i);
        }
    }
    out
}

/// The steeper triangle's rise per run of the cell whose south-west node is `k`.
fn rise_at(hgt: &[f64], w: usize, step: f64, k: usize) -> f64 {
    let (z00, z10, z01, z11) = (hgt[k], hgt[k + 1], hgt[k + w], hgt[k + w + 1]);
    let (ax, ay) = ((z10 - z00) / step, (z11 - z10) / step);
    let (bx, by) = ((z11 - z01) / step, (z01 - z00) / step);
    (ax * ax + ay * ay).sqrt().max((bx * bx + by * by).sqrt())
}

/// The distance (metres) from a point to a polyline.
fn polyline_dist(pts: &[P], p: P) -> f64 {
    pts.windows(2)
        .map(|s| {
            let (a, b) = (s[0], s[1]);
            let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
            let len2 = vx * vx + vy * vy;
            let t = if len2 > 0.0 {
                (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (dx, dy) = (p[0] - a[0] - t * vx, p[1] - a[1] - t * vy);
            (dx * dx + dy * dy).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}

/// The least value within a square of `2r + 1` nodes a side (its edges clamped).
fn min_filter(a: &[f64], w: usize, h: usize, r: usize) -> Vec<f64> {
    let mut rows = vec![0.0; w * h];
    for j in 0..h {
        for i in 0..w {
            let (lo, hi) = (i.saturating_sub(r), (i + r).min(w - 1));
            rows[j * w + i] = a[j * w + lo..=j * w + hi]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
        }
    }
    let mut out = vec![0.0; w * h];
    for j in 0..h {
        let (lo, hi) = (j.saturating_sub(r), (j + r).min(h - 1));
        for i in 0..w {
            out[j * w + i] = (lo..=hi)
                .map(|q| rows[q * w + i])
                .fold(f64::INFINITY, f64::min);
        }
    }
    out
}

/// The designer's walker on the nodes (not the land check's: no hull, no triangles): from
/// `start`, to each of the eight nodes round one, up a step of 18 units or a floor's rise
/// across, down any height, not into `blocked`.
fn walk(hgt: &[f64], start: usize, blocked: &[bool], w: usize, h: usize, step: f64) -> Vec<bool> {
    let mut seen = vec![false; w * h];
    if blocked[start] {
        return seen;
    }
    seen[start] = true;
    let mut queue = std::collections::VecDeque::from([start]);
    let diag = step * 2f64.sqrt();
    while let Some(k) = queue.pop_front() {
        let (i, j) = ((k % w) as i64, (k / w) as i64);
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (a, b) = (i + di, j + dj);
            if a < 0 || b < 0 || a >= w as i64 || b >= h as i64 {
                continue;
            }
            let q = b as usize * w + a as usize;
            if seen[q] || blocked[q] {
                continue;
            }
            let run = if di != 0 && dj != 0 { diag } else { step };
            if hgt[q] - hgt[k] <= (18.0 / 32.0f64).max(run * FLOOR_RISE) {
                seen[q] = true;
                queue.push_back(q);
            }
        }
    }
    seen
}

/// The nodes inside a footprint, and the node nearest its middle (a thin solid may fall
/// between nodes).
fn mark_footprint(win: &Win, fp: &Footprint, out: &mut [bool]) {
    let b = fp.bbox(0.0);
    let lo = |v: f64, o: f64| (((v - o) / win.step).floor() - 1.0).max(0.0) as usize;
    let (i0, j0) = (lo(b[0], win.x0), lo(b[2], win.y0));
    let i1 = ((((b[1] - win.x0) / win.step).ceil() + 1.0).max(0.0) as usize).min(win.w);
    let j1 = ((((b[3] - win.y0) / win.step).ceil() + 1.0).max(0.0) as usize).min(win.h);
    for j in j0..j1 {
        for i in i0..i1 {
            let k = j * win.w + i;
            if fp.dist(win.xy(k)[0], win.xy(k)[1]) <= 0.0 {
                out[k] = true;
            }
        }
    }
    if let Some(k) = win.near(fp.c) {
        out[k] = true;
    }
}

/// A kept sight line (`[relief] lines`): its eye and target (metres), how wide it is kept, the
/// room over the ground it keeps, and how far short of its target it stops.
struct Line {
    e: [f64; 3],
    t: [f64; 3],
    half: f64,
    room: f64,
    stop: f64,
}

/// A named hill of `hills.csv` (the strong hills, TB-236 part 2, the owner's word of
/// 2026-12-31): its radius changes with the bearing from its middle, `r_walk` within
/// `sector` degrees of the bearing its walked side faces, `r_rock` beyond `sector + fade`, a
/// smoothstep between.
pub(super) struct Hill {
    pub c: P,
    pub h: f64,
    /// The unit vector of the bearing its walked side faces (`walk_deg`, from east towards
    /// north).
    walk: P,
    r_walk: f64,
    r_rock: f64,
    sector: f64,
    fade: f64,
}

impl Hill {
    /// The hills of `hills.csv`, in its order.
    pub(super) fn table(v: &Valley) -> Result<Vec<Hill>> {
        super::super::things::table_in(&v.dir, "hills.csv")?
            .iter()
            .map(|r| {
                let (s, c) = sin_cos_deg(r.num("walk_deg")?);
                Ok(Hill {
                    c: [r.num("x_m")?, r.num("y_m")?],
                    h: r.num("height_m")?,
                    walk: [c, s],
                    r_walk: r.num("r_walk_m")?,
                    r_rock: r.num("r_rock_m")?,
                    sector: r.num("walk_sector_deg")?,
                    fade: r.num("walk_fade_deg")?,
                })
            })
            .collect()
    }

    /// At `p`: its distance from the middle over the hill's radius on that bearing (rho, not
    /// yet bent), and the angle (degrees, 0 to 180) between that bearing and the walked side's.
    pub(super) fn frame(&self, p: P) -> (f64, f64) {
        let (dx, dy) = (p[0] - self.c[0], p[1] - self.c[1]);
        let dist = (dx * dx + dy * dy).sqrt();
        let along = dx * self.walk[0] + dy * self.walk[1];
        let across = (dx * self.walk[1] - dy * self.walk[0]).abs();
        let phi = angle_deg(across, along);
        let r = self.r_walk
            + (self.r_rock - self.r_walk) * smoothstep(self.sector, self.sector + self.fade, phi);
        (dist / r, phi)
    }

    /// The widest the hill reaches (metres).
    pub(super) fn reach(&self) -> f64 {
        self.r_walk.max(self.r_rock)
    }
}

/// The sine and cosine of an angle in degrees, exact on every machine (IEEE arithmetic alone:
/// the angle brought to an octant, then Taylor series to the 19th power, under 1e-18 there).
fn sin_cos_deg(deg: f64) -> (f64, f64) {
    let d = deg.rem_euclid(360.0);
    let q = (d / 90.0).floor();
    let r = d - 90.0 * q;
    let (flip, r) = if r > 45.0 {
        (true, 90.0 - r)
    } else {
        (false, r)
    };
    let x = r * (std::f64::consts::PI / 180.0);
    let x2 = x * x;
    let (mut s, mut c) = (0.0, 0.0);
    // sin x = x (1 - x^2/(2 3) (1 - x^2/(4 5) (...))), cos x = 1 - x^2/(1 2) (1 - x^2/(3 4) (...))
    for k in (1..=9).rev() {
        let k = f64::from(k);
        s = 1.0 - x2 / ((2.0 * k) * (2.0 * k + 1.0)) * s;
        c = 1.0 - x2 / ((2.0 * k - 1.0) * (2.0 * k)) * c;
    }
    let (s, c) = (x * s, c);
    let (s, c) = if flip { (c, s) } else { (s, c) };
    match (q as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// The angle (degrees, 0 to 180) of the vector (`x`, `y`) with `y` at least 0, from the x axis,
/// exact on every machine: an arc tangent by IEEE arithmetic alone (brought under tan 15 deg by
/// two exact identities, then its series to the 29th power, under 1e-17 there).
fn angle_deg(y: f64, x: f64) -> f64 {
    use std::f64::consts::PI;
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let atan01 = |t: f64| -> f64 {
        // t in [0, 1]
        let s3 = 3f64.sqrt();
        let (base, u) = if t > 2.0 - s3 {
            (PI / 6.0, (t * s3 - 1.0) / (t + s3))
        } else {
            (0.0, t)
        };
        let u2 = u * u;
        let mut acc = 0.0;
        for k in (0..15).rev() {
            acc = 1.0 / f64::from(2 * k + 1) - u2 * acc;
        }
        base + u * acc
    };
    let ax = x.abs();
    let a = if y <= ax {
        atan01(y / ax)
    } else {
        PI / 2.0 - atan01(ax / y)
    };
    let a = if x < 0.0 { PI - a } else { a };
    a * (180.0 / PI)
}

/// The rule on the valley's ground (`ground::apply_with`, after the hollow fill). A node
/// another rule moved is kept: one with a rule's tag, and one more than 0.02 m off its
/// natural ground with the small relief (`Ground::relieved`, as the designer's model reads
/// it). The mountains come after and keep what it raised (its tag is another rule's), so
/// their faces are not carved where it makes ground a body walks. `pool` is the Spring's
/// pool's middle. Nothing without `[relief]`.
pub fn apply(g: &mut Ground, inp: &Inputs, v: &Valley, mv: i8, pool: P) -> Result<Option<Relief>> {
    if !v.params.contains_key("relief") {
        return Ok(None);
    }
    let f = |path: &[&str]| -> Result<f64> {
        let mut p = vec!["relief"];
        p.extend_from_slice(path);
        v.f64(&p)
    };
    // The window: the valley's outline grown.
    let outline = inp.zone(v.str(&["frame", "zone"])?)?.to_vec();
    let bb = outline
        .iter()
        .fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |b, p| {
            [
                b[0].min(p[0]),
                b[1].max(p[0]),
                b[2].min(p[1]),
                b[3].max(p[1]),
            ]
        });
    let s = g.sheet;
    let Some(([i0, i1], [j0, j1])) = s.nodes_in([
        bb[0] - MARGIN_M,
        bb[1] + MARGIN_M,
        bb[2] - MARGIN_M,
        bb[3] + MARGIN_M,
    ]) else {
        bail!("[relief]: the valley lies off the sheet");
    };
    let win = Win {
        i0,
        j0,
        w: i1 - i0 + 1,
        h: j1 - j0 + 1,
        x0: s.x(i0),
        y0: s.y(j0),
        step: s.step,
    };
    let (w, h, n, step) = (win.w, win.h, win.len(), win.step);
    let hgt: Vec<f64> = (0..n).map(|k| g.z[win.sheet(g, k)]).collect();
    let inzone: Vec<bool> = (0..n).map(|k| g.zone[win.sheet(g, k)] == mv).collect();
    // What it keeps (the design page 2.2): every node of the valley another rule moved, every
    // solid, placed thing and place, the precinct's wall and gates, the ways out's barriers,
    // the outline, the Spring's shelf, the precinct's grounds and today's steep faces.
    let shaped: Vec<bool> = (0..n)
        .map(|k| {
            let m = win.sheet(g, k);
            inzone[k] && (g.tag[m] != 0 || (g.z[m] - g.relieved[m]).abs() > 0.02)
        })
        .collect();
    let rows = v.boxes()?;
    let (mut solid, mut precinct_wall, mut ways_out) =
        (vec![false; n], vec![false; n], vec![false; n]);
    for r in &rows {
        let fp = Footprint::of_row(r)?;
        let (thing, part) = (r.get("thing")?, r.get("part")?);
        mark_footprint(&win, &fp, &mut solid);
        if ["the precinct wall", "the monastery's gate", "the east gate"].contains(&thing) {
            mark_footprint(&win, &fp, &mut precinct_wall);
        }
        let post = thing == "West Pass watch post" || thing == "Narrows watch post";
        if (post && !part.starts_with("tower") && !part.starts_with("beacon"))
            || thing.starts_with("field wall")
        {
            mark_footprint(&win, &fp, &mut ways_out);
        }
    }
    let mut thing = vec![false; n];
    let placed = super::dressing::rows(v)?
        .into_iter()
        .chain(super::dressing::buildings(v)?);
    for r in placed {
        if let Some(k) = win.near([r.at[0] / 32.0, r.at[1] / 32.0]) {
            thing[k] = true;
        }
    }
    let path = v.dir.join("entities.map.txt");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    for e in gm_bsp::entity::parse_entities(&text).map_err(|e| anyhow!("{e}"))? {
        if let Some(o) = e.origin()
            && let Some(k) = win.near([f64::from(o.x) / 32.0, f64::from(o.y) / 32.0])
        {
            thing[k] = true;
        }
    }
    let within = v.f64(&["spring", "shelf", "within_m"])?;
    let shelf: Vec<bool> = (0..n)
        .map(|k| !inzone[k] && super::super::geom::dist(win.xy(k), pool) <= within)
        .collect();
    let outside: Vec<bool> = inzone.iter().map(|z| !z).collect();
    let d_shaped = edt(&shaped, w, h, step, 400.0);
    let d_solid = edt(&solid, w, h, step, 400.0);
    let d_thing = edt(&thing, w, h, step, 400.0);
    let d_precinct = edt(&precinct_wall, w, h, step, 400.0);
    let d_ways_out = edt(&ways_out, w, h, step, 1000.0);
    let d_edge = edt(&outside, w, h, step, 400.0);
    let d_shelf = edt(&shelf, w, h, step, 1000.0);
    let rise = node_rise(&hgt, w, h, step);
    let rect = v.f64s(&["relief", "mask", "precinct_rect_m"])?;
    let in_rect = |p: P| p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3];
    let m = |k: &str| f(&["mask", k]);
    let (shaped_m, solid_m, thing_m) = (m("shaped_m")?, m("solid_m")?, m("thing_m")?);
    let (wall_m, ways_out_m, outline_m) =
        (m("precinct_wall_m")?, m("ways_out_m")?, m("outline_m")?);
    let (shelf_m, steep_rise) = (m("shelf_m")?, m("steep_kept_rise")?);
    let keep: Vec<bool> = (0..n)
        .map(|k| {
            (inzone[k]
                && (d_shaped[k] <= shaped_m
                    || d_solid[k] <= solid_m
                    || d_thing[k] <= thing_m
                    || d_precinct[k] <= wall_m
                    || d_ways_out[k] <= ways_out_m
                    || d_shelf[k] <= shelf_m))
                || in_rect(win.xy(k))
        })
        .collect();
    let keep_all: Vec<bool> = (0..n)
        .map(|k| keep[k] || (inzone[k] && (d_edge[k] <= outline_m || rise[k] > steep_rise)))
        .collect();
    let (grade, hill_grade, ks) = (m("grade")?, m("hill_grade")?, m("smooth_m")?);
    let cap = |src: &[bool], gr: f64| -> Vec<f64> {
        let low = cone_low(&hgt, src, w, h, step, gr);
        (0..n)
            .map(|k| {
                if src[k] || !inzone[k] {
                    0.0
                } else {
                    (low[k] - hgt[k]).max(0.0)
                }
            })
            .collect()
    };
    let cap_all = cap(&keep_all, grade);
    // The hills' own bank (TB-236's strong hills, 2026-12-31): 1 in 2 where `[relief] hills`
    // has a grade, the foothills keeping the mask's 1 in 3.3.
    let hills_grade = if v.param(&["relief", "hills", "grade"]).is_ok() {
        f(&["hills", "grade"])?
    } else {
        hill_grade
    };
    let cap_hill = cap(&keep_all, hills_grade);
    // The rolling ground (design page 2.1): the land's noise read on a lattice turned 36.87
    // degrees (exact numbers), smoothstepped.
    let noise_at = |seed: u64, period_m: f64, octaves: u32, turn: P, p: P| -> f64 {
        let (xr, yr) = (
            turn[0] * p[0] - turn[1] * p[1],
            turn[1] * p[0] + turn[0] * p[1],
        );
        let (xu, yu) = ((xr * 32.0).round() as i64, (yr * 32.0).round() as i64);
        ValueNoise::new(seed).fractal(xu, yu, (period_m * 32.0) as u32, octaves) as f64 / ONE as f64
    };
    let seed_of = |path: &[&str]| -> Result<u64> {
        let mut p = vec!["relief"];
        p.extend_from_slice(path);
        v.param(&p)?
            .as_integer()
            .map(|s| s as u64)
            .ok_or_else(|| anyhow!("[relief] {}: no seed", path.join(".")))
    };
    let turn = {
        let t = v.f64s(&["relief", "rolling", "turn"])?;
        [t[0], t[1]]
    };
    let (r_seed, r_period, r_oct) = (
        seed_of(&["rolling", "seed"])?,
        f(&["rolling", "period_m"])?,
        f(&["rolling", "octaves"])? as u32,
    );
    let (r_height, r_from, r_full) = (
        f(&["rolling", "height_m"])?,
        f(&["rolling", "from_n"])?,
        f(&["rolling", "full_n"])?,
    );
    let roll: Vec<f64> = (0..n)
        .map(|k| {
            if !inzone[k] {
                return 0.0;
            }
            let nz = noise_at(r_seed, r_period, r_oct, turn, win.xy(k));
            r_height * smoothstep(r_from, r_full, nz)
        })
        .collect();
    // The named hills (design page 3; TB-236's strong hills, 2026-12-31): `h (1 - rho^2)^2`,
    // rho the distance over the hill's radius on that bearing (`Hill::frame`), bent by the
    // land's noise. A node is on a rock side where it lies more than `walk_sector_deg` off the
    // walked side's bearing, between the top (`walk_top`) and a twentieth past the hill's foot.
    let hills = Hill::table(v)?;
    let (h_seed, bend, bend_period) = (
        seed_of(&["hills", "seed"])?,
        f(&["hills", "bend"])?,
        f(&["hills", "bend_period_m"])?,
    );
    let walk_top = f(&["hills", "walk_top"])?;
    let mut hl = vec![0.0; n];
    let mut rock = vec![false; n];
    for (kh, hill) in hills.iter().enumerate() {
        let noise = ValueNoise::new(h_seed.wrapping_add(kh as u64));
        let reach = hill.reach() * 1.5;
        for (k, z) in hl.iter_mut().enumerate() {
            let p = win.xy(k);
            if (p[0] - hill.c[0]).abs() > reach || (p[1] - hill.c[1]).abs() > reach {
                continue;
            }
            let (rho0, phi) = hill.frame(p);
            if rho0 * rho0 >= 2.0 {
                continue;
            }
            let mut rho = rho0;
            if bend > 0.0 {
                let (xu, yu) = ((p[0] * 32.0).round() as i64, (p[1] * 32.0).round() as i64);
                let nn = noise.fractal(xu, yu, (bend_period * 32.0) as u32, 2) as f64 / ONE as f64;
                rho *= 1.0 + bend * nn;
            }
            let r2 = rho * rho;
            if r2 < 1.0 {
                *z += hill.h * (1.0 - r2) * (1.0 - r2);
            }
            if phi >= hill.sector && rho >= walk_top && rho < 1.05 {
                rock[k] = true;
            }
        }
    }
    // The foothills (TB-195, design page 4), if the valley has them: an apron against the
    // faces, the cone envelope at a fall of `grade` of the ring of nodes just outside the line
    // and of the valley's own steep faces near it, each counted no higher than its floor and
    // a top by the spur noise, and `face_drop_m` lower again; times the spur factor, fading out
    // inside `reach_m` and by the border with Lake Country, held by its own bank.
    let has_foot = v.param(&["relief", "foothills"]).is_ok();
    let fo = |k: &str| f(&["foothills", k]);
    let d_outside = edt(&inzone, w, h, step, 1000.0);
    let (zf, cap_foot) = if has_foot {
        let foot_outline_m = m("foothills_outline_m")?;
        let keep_foot: Vec<bool> = (0..n)
            .map(|k| {
                inzone[k]
                    && (d_shaped[k] <= shaped_m
                        || d_solid[k] <= solid_m
                        || d_thing[k] <= thing_m
                        || d_precinct[k] <= wall_m
                        || d_ways_out[k] <= ways_out_m
                        || in_rect(win.xy(k))
                        || d_shelf[k] <= shelf_m
                        || d_edge[k] <= foot_outline_m)
            })
            .collect();
        let mut cap_foot = cap(&keep_foot, hill_grade);
        // The west wall's face (TB-236 r2, 2026-12-30): the foothills raise nothing within
        // `west_face_keep_m` of it, rising from there at the hills' grade, so that the mountains'
        // rule carves it as it did before the foothills. The face is the valley's nodes within
        // `west_face_within_m` of its border with Quarry Hills whose four cells are all steeper
        // than `west_face_rise` on the ground at the relief's time (`[mountains] west`'s 45 deg).
        if v.param(&["relief", "foothills", "west_face_keep_m"])
            .is_ok()
        {
            let (keep_m, within, face_rise) = (
                fo("west_face_keep_m")?,
                fo("west_face_within_m")?,
                fo("west_face_rise")?,
            );
            let cells = cell_rise(&hgt, w, h, step);
            let qh = inp.pts("border.qh_mv")?;
            let face: Vec<bool> = (0..n)
                .map(|k| {
                    let (i, j) = (k % w, k / w);
                    if !inzone[k] || i == 0 || j == 0 || i + 1 >= w || j + 1 >= h {
                        return false;
                    }
                    let c = (j - 1) * (w - 1) + (i - 1);
                    [c, c + 1, c + w - 1, c + w]
                        .iter()
                        .all(|&q| cells[q] > face_rise)
                        && polyline_dist(&qh, win.xy(k)) < within
                })
                .collect();
            let d_face = edt(&face, w, h, step, keep_m + 50.0);
            let kept: Vec<bool> = (0..n).map(|k| inzone[k] && d_face[k] <= keep_m).collect();
            for (c, k) in cap_foot.iter_mut().zip(cap(&kept, hill_grade)) {
                *c = c.min(k);
            }
        }
        let spur_seed = seed_of(&["foothills", "spur_seed"])?;
        let (spur_period, spur_low) = (fo("spur_period_m")?, fo("spur_low")?);
        let n_spur: Vec<f64> = (0..n)
            .map(|k| noise_at(spur_seed, spur_period, 2, turn, win.xy(k)))
            .collect();
        let (outside_within, face_within, face_rise) = (
            fo("outside_within_m")?,
            fo("face_within_m")?,
            fo("face_rise")?,
        );
        let src: Vec<bool> = (0..n)
            .map(|k| {
                (!inzone[k] && d_outside[k] <= outside_within)
                    || (inzone[k] && d_edge[k] <= face_within && rise[k] >= face_rise)
            })
            .collect();
        let low = min_filter(&hgt, w, h, (fo("floor_within_m")? / step) as usize);
        let (top, top_low, face_drop) = (fo("top_m")?, fo("top_low_m")?, fo("face_drop_m")?);
        let hs: Vec<f64> = (0..n)
            .map(|k| {
                let t = top_low + (top - top_low) * smoothstep(-0.45, 0.45, n_spur[k]);
                hgt[k].min(low[k] + t) - face_drop
            })
            .collect();
        let tt = cone_envelope(&hs, &src, w, h, step, fo("grade")?);
        let reach = fo("reach_m")?;
        let ring: Vec<P> = outline
            .iter()
            .copied()
            .chain(outline.first().copied())
            .collect();
        let border = inp.pts("border.mv_lc")?;
        let (cap_m, scale) = (fo("cap_m")?, fo("scale")?);
        let (south_none, south_full) = (fo("south_none_m")?, fo("south_full_m")?);
        let zf: Vec<f64> = (0..n)
            .map(|k| {
                if !inzone[k] {
                    return 0.0;
                }
                let p = win.xy(k);
                let d_at = polyline_dist(&ring, p);
                let d_lc = polyline_dist(&border, p).min(2000.0);
                let spur = spur_low + (1.0 - spur_low) * smoothstep(-0.45, 0.45, n_spur[k]);
                let r = (tt[k] - hgt[k]).clamp(0.0, cap_m)
                    * (1.0 - smoothstep(reach - 150.0, reach, d_at));
                r * spur * scale * smoothstep(south_none, south_full, d_lc)
            })
            .collect();
        (zf, cap_foot)
    } else {
        (vec![0.0; n], vec![0.0; n])
    };
    // The foothills' smooth minimum is held at nothing: of a nothing and a small bank it is
    // under nothing, and took up to a quarter of the smoothing off the ground near a kept node.
    let mut raise: Vec<f64> = (0..n)
        .map(|k| {
            if !inzone[k] {
                return 0.0;
            }
            (smin(smin(roll[k], cap_all[k], ks) + hl[k], cap_hill[k], ks)
                + smin(zf[k], cap_foot[k], ks).max(0.0))
            .max(0.0)
        })
        .collect();
    // The kept sight lines' corridors (design page 2.3). Beyond a line's `half_m` its corridor
    // opens at `[relief] corridors.grade` (TB-236 r2, 2026-12-30: the hills' grade; it was the
    // rolling ground's, which notched every hill near a line), and behind the eye at the larger
    // of that and the hills' grade.
    let ease = f(&["corridors", "ease_m"])?;
    let side_grade = if v.param(&["relief", "corridors", "grade"]).is_ok() {
        f(&["corridors", "grade"])?
    } else {
        grade
    };
    let behind_grade = side_grade.max(hill_grade);
    let lines: Vec<Line> = v
        .list(&["relief", "lines"])?
        .iter()
        .map(|t| {
            let g = |k: &str| {
                t.get(k)
                    .and_then(super::num)
                    .ok_or_else(|| anyhow!("[relief] lines: a line without {k}"))
            };
            Ok(Line {
                e: [g("x")?, g("y")?, g("z")?],
                t: [g("tx")?, g("ty")?, g("tz")?],
                half: g("half_m")?,
                room: g("room_m")?,
                stop: g("stop_m")?,
            })
        })
        .collect::<Result<_>>()?;
    let mut corridor = vec![f64::INFINITY; n];
    for ln in &lines {
        let (ddx, ddy) = (ln.t[0] - ln.e[0], ln.t[1] - ln.e[1]);
        let total = (ddx * ddx + ddy * ddy).sqrt();
        let seg = total - ln.stop;
        let (vx, vy) = (ddx / total, ddy / total);
        let reach = ln.half + 400.0;
        let (lo_x, hi_x) = (ln.e[0].min(ln.t[0]) - reach, ln.e[0].max(ln.t[0]) + reach);
        let (lo_y, hi_y) = (ln.e[1].min(ln.t[1]) - reach, ln.e[1].max(ln.t[1]) + reach);
        for (k, c) in corridor.iter_mut().enumerate() {
            let p = win.xy(k);
            if p[0] < lo_x || p[0] >= hi_x || p[1] < lo_y || p[1] >= hi_y {
                continue;
            }
            let along = (p[0] - ln.e[0]) * vx + (p[1] - ln.e[1]) * vy;
            let across = -(p[0] - ln.e[0]) * vy + (p[1] - ln.e[1]) * vx;
            let t = along.clamp(0.0, seg);
            let dseg = ((along - t) * (along - t) + across * across).sqrt();
            let lz = ln.e[2] + (ln.t[2] - ln.e[2]) * t / total;
            let cv = (lz - hgt[k] - ln.room).max(0.0)
                + ramp(dseg, ln.half, side_grade, ease)
                + behind_grade * (-along).max(0.0);
            *c = c.min(cv);
        }
    }
    for k in 0..n {
        raise[k] = smin(raise[k], corridor[k], ks).max(0.0);
    }
    // The foothills' walking guard (design page 2.4 point 2): a walking flood from the Green,
    // the passes' walls, the field walls, the precinct's wall and both gates barred, may reach
    // no node outside the valley, or within `guard_near_m` of its outline, that it does not
    // reach today unless the node was raised itself; where it does, the foothills go back to
    // nothing within `guard_back_m` of the place and rise from there at `guard_grade`, and the
    // flood runs again.
    let (mut guard_rounds, mut guard_new) = (0usize, 0usize);
    if has_foot && v.param(&["relief", "foothills", "guard_rounds"]).is_ok() {
        let rfoot: Vec<f64> = (0..n).map(|k| zf[k].min(cap_foot[k]).max(0.0)).collect();
        let mut blocked = vec![false; n];
        let mut piers: std::collections::BTreeMap<&str, Vec<P>> = Default::default();
        for r in &rows {
            let thing = r.get("thing")?;
            let post = thing == "West Pass watch post" || thing == "Narrows watch post";
            if post || thing == "the precinct wall" || thing.starts_with("field wall") {
                mark_footprint(&win, &Footprint::of_row(r)?, &mut blocked);
            }
            if post && r.get("part")? == "gate pier" {
                piers
                    .entry(if thing.starts_with("West") {
                        "west"
                    } else {
                        "narrows"
                    })
                    .or_default()
                    .push(Footprint::of_row(r)?.c);
            }
        }
        for ends in piers.values().filter(|e| e.len() >= 2) {
            let (a, b) = (ends[0], ends[1]);
            for t in 0..60 {
                let s = f64::from(t) / 59.0;
                if let Some(k) = win.near([a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]) {
                    blocked[k] = true;
                }
            }
        }
        let outside_m = fo("guard_outside_m")?;
        let grown: Vec<bool> = (0..n)
            .map(|k| {
                let (i, j) = (k % w, k / w);
                blocked[k]
                    || (i > 0 && blocked[k - 1])
                    || (i + 1 < w && blocked[k + 1])
                    || (j > 0 && blocked[k - w])
                    || (j + 1 < h && blocked[k + w])
                    || d_outside[k] > outside_m
            })
            .collect();
        let start = win
            .near({
                let s = v.f64s(&["relief", "foothills", "guard_from_m"])?;
                [s[0], s[1]]
            })
            .ok_or_else(|| anyhow!("[relief] foothills guard_from_m lies off the rule's window"))?;
        let today = walk(&hgt, start, &grown, w, h, step);
        let (near_m, back_m, back_grade) =
            (fo("guard_near_m")?, fo("guard_back_m")?, fo("guard_grade")?);
        let near: Vec<bool> = (0..n).map(|k| !inzone[k] || d_edge[k] <= near_m).collect();
        let mut trig = vec![false; n];
        let mut tried = raise.clone();
        for round in 0..fo("guard_rounds")? as usize {
            if trig.iter().any(|&t| t) {
                let dt = edt(&trig, w, h, step, 600.0);
                tried = (0..n)
                    .map(|k| {
                        (raise[k] - rfoot[k] + rfoot[k].min(ramp(dt[k], back_m, back_grade, 20.0)))
                            .max(0.0)
                    })
                    .collect();
            }
            let now: Vec<f64> = (0..n).map(|k| hgt[k] + tried[k]).collect();
            let then = walk(&now, start, &grown, w, h, step);
            let new: Vec<usize> = (0..n)
                .filter(|&k| then[k] && !today[k] && tried[k] < 0.01 && near[k])
                .collect();
            guard_rounds = round + 1;
            if new.is_empty() {
                break;
            }
            guard_new += new.len();
            for k in new {
                trig[k] = true;
            }
        }
        raise = tried;
    }
    // The slope guard, last (design page 2.4 point 3): while a cell with a raised corner that a
    // body walks today is steeper than the guard's slope, or than it is today if steeper, its
    // highest raised corner gives up a share of its raise.
    let (guard_rise, guard_step) = (m("slope_guard_rise")?, m("slope_guard_step")?);
    let rock_rise = f(&["hills", "rock_rise"])?;
    let today = cell_rise(&hgt, w, h, step);
    let cw = w - 1;
    // Each cell's limit (TB-236's strong hills): the rock's where any corner lies on a rock
    // side, else the guard's slope (the walked sector, the top, and all ground off the hills).
    let lim_of: Vec<f64> = (0..cw * (h - 1))
        .map(|c| {
            let k = (c / cw) * w + c % cw;
            if rock[k] || rock[k + 1] || rock[k + w] || rock[k + w + 1] {
                rock_rise
            } else {
                guard_rise
            }
        })
        .collect();
    let first = raise.clone();
    let mut now: Vec<f64> = (0..n).map(|k| hgt[k] + raise[k]).collect();
    // A round looks only at the cells round the nodes the last round cut: no other cell changed.
    let mut cand: Vec<usize> = (0..cw * (h - 1)).collect();
    let mut seen = vec![false; cw * (h - 1)];
    let mut rounds = 0;
    loop {
        let mut cuts: Vec<usize> = Vec::new();
        for &c in &cand {
            let k = (c / cw) * w + c % cw;
            let corners = [k, k + 1, k + w, k + w + 1];
            if !corners.iter().any(|&q| raise[q] > 0.01) || today[c] > FLOOR_RISE {
                continue;
            }
            let lim = lim_of[c].max(today[c]);
            if rise_at(&now, w, step, k) <= lim + GUARD_TOL * (1.0 + lim * lim) {
                continue;
            }
            let top = corners.iter().filter(|&&q| raise[q] > 0.01).copied().fold(
                None,
                |b: Option<usize>, q| match b {
                    Some(o) if now[o] >= now[q] => Some(o),
                    _ => Some(q),
                },
            );
            if let Some(q) = top {
                cuts.push(q);
            }
        }
        if cuts.is_empty() {
            break;
        }
        if rounds == SLOPE_ROUNDS {
            bail!("[relief]: the slope guard did not settle in {SLOPE_ROUNDS} rounds");
        }
        cuts.sort_unstable();
        cuts.dedup();
        cand.clear();
        for &q in &cuts {
            raise[q] *= 1.0 - guard_step;
            now[q] = hgt[q] + raise[q];
            let (i, j) = (q % w, q / w);
            for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                if i >= di && j >= dj && i - di < cw && j - dj < h - 1 {
                    let c = (j - dj) * cw + (i - di);
                    if !seen[c] {
                        seen[c] = true;
                        cand.push(c);
                    }
                }
            }
        }
        for &c in &cand {
            seen[c] = false;
        }
        rounds += 1;
    }
    let mut out = Relief {
        guard_rounds,
        guard_new,
        foothills: (0..n).filter(|&k| zf[k].min(cap_foot[k]) > 0.5).count(),
        slope_rounds: rounds,
        slope_taken: (0..n).filter(|&k| first[k] - raise[k] > 1.0).count(),
        #[cfg(test)]
        window: [win.i0, win.j0, w, h],
        #[cfg(test)]
        before: hgt.iter().map(|&z| z as f32).collect(),
        #[cfg(test)]
        moved: shaped.clone(),
        #[cfg(test)]
        raise: raise
            .iter()
            .map(|&r| ((r * 128.0).round() / 128.0).max(0.0) as f32)
            .collect(),
        #[cfg(test)]
        foot: (0..n)
            .map(|k| zf[k].min(cap_foot[k]).max(0.0) as f32)
            .collect(),
        ..Relief::default()
    };
    for (k, r) in raise.iter().enumerate() {
        let r = (r * 128.0).round() / 128.0;
        if r <= 0.0 {
            continue;
        }
        let m = win.sheet(g, k);
        g.z[m] += r;
        g.tag[m] = tag::RELIEF;
        out.raised += 1;
        out.most = out.most.max(r);
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The distance field is the exact Euclidean one.
    #[test]
    fn the_distance_field_is_exact() {
        let (w, h) = (7, 5);
        let mut src = vec![false; w * h];
        src[2 * w + 1] = true;
        let d = edt(&src, w, h, 4.0, 1000.0);
        for j in 0..h {
            for i in 0..w {
                let want = 4.0 * (((i as f64) - 1.0).powi(2) + ((j as f64) - 2.0).powi(2)).sqrt();
                assert!((d[j * w + i] - want).abs() < 1e-9, "{i} {j}");
            }
        }
    }

    /// A bank rises from its sources at its grade (along the axes exactly).
    #[test]
    fn a_bank_rises_at_its_grade() {
        let (w, h) = (9, 3);
        let mut src = vec![false; w * h];
        src[w] = true;
        let low = cone_low(&vec![10.0; w * h], &src, w, h, 4.0, 0.25);
        for i in 0..w {
            assert!((low[w + i] - (10.0 + i as f64)).abs() < 1e-9, "{i}");
        }
    }

    #[test]
    fn the_smooth_minimum_meets_the_minimum_away_from_its_crease() {
        assert_eq!(smin(1.0, 9.0, 6.0), 1.0);
        assert!((smin(5.0, 5.0, 6.0) - 3.5).abs() < 1e-12);
        assert!(smin(4.0, 5.0, 6.0) < 4.0);
    }

    /// The hills' own sine, cosine and angle (IEEE arithmetic alone) agree with the
    /// platform's to well under what a node's height can show.
    #[test]
    fn the_exact_angles_agree_with_the_platform_s() {
        for k in -720..=1440 {
            let d = f64::from(k) * 0.5;
            let (s, c) = sin_cos_deg(d);
            let r = d.to_radians();
            assert!(
                (s - r.sin()).abs() < 1e-14 && (c - r.cos()).abs() < 1e-14,
                "{d}"
            );
        }
        for k in 0..=360 {
            let a = f64::from(k) * 0.5;
            let (y, x) = (a.to_radians().sin() * 3.0, a.to_radians().cos() * 3.0);
            assert!(
                (angle_deg(y.abs(), x) - y.abs().atan2(x).to_degrees()).abs() < 1e-11,
                "{a}"
            );
        }
        assert_eq!(angle_deg(0.0, 0.0), 0.0);
    }

    /// A strong hill's radius is its walked side's within the sector, its rock's beyond the
    /// fade, and between the two by the smoothstep.
    #[test]
    fn a_strong_hill_s_radius_turns_with_the_bearing() {
        let (s, c) = sin_cos_deg(90.0);
        let hill = Hill {
            c: [0.0, 0.0],
            h: 50.0,
            walk: [c, s],
            r_walk: 160.0,
            r_rock: 55.0,
            sector: 25.0,
            fade: 90.0,
        };
        let (rho, phi) = hill.frame([0.0, 80.0]);
        assert!((rho - 0.5).abs() < 1e-12 && phi.abs() < 1e-9);
        let (rho, phi) = hill.frame([55.0, 0.0]);
        assert!((phi - 90.0).abs() < 1e-9);
        let t = (90.0 - 25.0) / 90.0;
        let r = 160.0 + (55.0 - 160.0) * t * t * (3.0 - 2.0 * t);
        assert!((rho - 55.0 / r).abs() < 1e-12);
        let (rho, phi) = hill.frame([0.0, -55.0]);
        assert!((rho - 1.0).abs() < 1e-12 && (phi - 180.0).abs() < 1e-9);
    }
}
