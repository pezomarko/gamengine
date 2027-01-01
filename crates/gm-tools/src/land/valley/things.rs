//! What stands on the valley (study W10 sections 4 and 5, its corrected table `boxes.csv`):
//! the passes' walls, gateways and towers, the field walls, the heart, the monastery, the
//! mill, the farms, the quarry's works, the bridges, the shrines, the camps, read box for box.
//! A closed building's walls and its roof (a gable or a pyramid on the same footprint) are one
//! solid with two paints; a wall's stretches are mitred where one ends where the next begins
//! (`make::wall`). The closing barriers (the passes' walls, piers, shut block and grille, the
//! two field walls, the precinct's wall, its gate's towers and beam, the east gate's piers)
//! stand by the barrier's rule as the generator's floor, whatever the table says (the
//! architect's decision of 2026-12-25, docs/WORLD.md 16): at least 96 units over the highest
//! ground a body can walk within 12 m of them, the tops of solids a body can get onto there
//! counting as ground, and over every running jump at 320 units a second from ground within
//! 40 m; and since G19 (2026-12-27, review RV13) over a jump with every body skill that moves
//! a body (`[barrier_moves]`: the Leap, the Dash, the Bull Rush), a walked slope before the
//! barrier turning the move's speed into height.

use anyhow::{Context, Result, anyhow, bail};
use gm_land::make;
use gm_land::solid::Roof;
use gm_land::{Solid, SolidError};

use super::super::geom::P;
use super::super::ground::Sheet;
use super::super::heights::Heights;
use super::super::probe;
use super::super::things::Row;
use super::Valley;

/// The barrier's rule (`[barrier]`): its top over the highest walkable ground within its
/// reach; the running jump's speed and reach; a crouch-jump's rise (what a body gets onto).
pub struct Rule {
    pub over_u: f64,
    pub reach_m: f64,
    pub run_u_s: f64,
    pub jump_from_m: f64,
    pub crouch_jump_u: f64,
    /// A jump with each body skill that moves a body (`[barrier_moves]`; none without it).
    pub moves: Vec<Move>,
    /// The moves hold a barrier on a way out whose table's top stands no more than this over
    /// the ground at its middle (units; `[barrier_moves] where_over_u`).
    pub moves_where_over_u: f64,
    /// The floors the moves are counted from: within this of the barrier (metres;
    /// `[barrier_moves] reach_m`).
    pub moves_reach_m: f64,
    /// The moves' margin over their highest arrival (units; `[barrier_moves] margin_u`).
    pub moves_margin_u: f64,
    /// Each pass's rows' bounds (metres: west, east, south, north, grown by 20 m) and the
    /// way into the valley there (`[passes] <pass> inside`): a way out's barrier counts the
    /// floors on the valley's side of it (`[barrier_moves] side`).
    pub insides: Vec<([f64; 4], P)>,
    /// A pass's barrier's own height over the ground at its middle (units; `[passes] wall
    /// height_m`), in place of its table's top (G22, with `[pass_glacis]`).
    pub way_out_over_u: Option<f64>,
}

/// A way a body leaves the ground at a barrier (`[barrier_moves] moves`): its speed towards
/// the barrier and its speed up as it leaves the ground (units a second), and the speed it
/// runs at on the ground before it: since G24 the fastest body's run or the fastest's with
/// the Leap by gm-core (`probe::fastest`, the checks' own), times the haste if hasted; the
/// move's speed is that run and what the move adds (the Leap's 400), or its own (the Dash's
/// 900, the Bull Rush's 700). A walked slope towards the barrier gives
/// a jump the lift of gm-core's walk (G22, measured on the mover by K18): on the ground the
/// walk's speed is clipped into the floor's plane, `v sin cos` of its angle up, and the jump
/// adds its own up to that (`movement::check_jump`): a ramp jump. The Dash and the Bull Rush
/// follow the ground since K18 (docs/SKILLS.md 3.1): they rise no more than the jump before
/// them.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub key: String,
    pub speed: f64,
    pub up: f64,
    pub ground: f64,
}

impl Move {
    /// The speed up (units a second) a body leaves a floor with that rises `slope` (rise per
    /// run) towards the barrier: its own up and the walk's lift up the slope.
    pub fn up_from(&self, slope: f64) -> f64 {
        let s = slope.max(0.0);
        self.up + self.ground * s / (1.0 + s * s)
    }

    /// How high (units) the feet get over the floor a body leaves at `slope`, when it comes
    /// to a barrier `d` units off: while still rising it slides up the barrier's face to the
    /// top of its flight; after, it comes to it as high as its flight then is (gravity 800).
    pub fn rise(&self, d: f64, slope: f64) -> f64 {
        let up = self.up_from(slope);
        let t = d.max(0.0) / self.speed;
        if t <= up / 800.0 {
            up * up / 1600.0
        } else {
            up * t - 400.0 * t * t
        }
    }
}

impl Rule {
    pub fn of(v: &Valley) -> Result<Rule> {
        let mut moves = Vec::new();
        let (mut moves_where_over_u, mut moves_reach_m, mut moves_margin_u) = (0.0, 0.0, 0.0);
        if v.params.contains_key("barrier_moves") {
            moves_where_over_u = v.f64(&["barrier_moves", "where_over_u"])?;
            moves_reach_m = v.f64(&["barrier_moves", "reach_m"])?;
            moves_margin_u = v.f64(&["barrier_moves", "margin_u"])?;
            let haste = v.f64(&["barrier_moves", "haste"])?;
            for m in v.list(&["barrier_moves", "moves"])? {
                let key = m
                    .get("key")
                    .and_then(|k| k.as_str())
                    .ok_or_else(|| anyhow!("[barrier_moves] a move without its key"))?;
                let num = |k: &str| match m.get(k) {
                    None => Ok(None),
                    Some(n) => super::num(n)
                        .map(Some)
                        .ok_or_else(|| anyhow!("[barrier_moves] {key}: {k} is not a number")),
                };
                // G24: the body's run is gm-core's, as the checks run it (`probe::fastest`),
                // never a number written by hand.
                let run = match m.get("run").and_then(|r| r.as_str()) {
                    Some("fastest") => probe::fastest(),
                    Some("fastest with the Leap") => probe::fastest_leaper(),
                    other => bail!("[barrier_moves] {key}: run {other:?}"),
                };
                let hasted = m
                    .get("hasted")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(false);
                let ground = f64::from(run) * if hasted { haste } else { 1.0 };
                let speed = match num("speed_u_s")? {
                    Some(s) => s,
                    None => ground + num("add_u_s")?.unwrap_or(0.0),
                };
                moves.push(Move {
                    key: key.to_string(),
                    speed,
                    up: num("up_u_s")?
                        .ok_or_else(|| anyhow!("[barrier_moves] {key}: no up_u_s"))?,
                    ground,
                });
            }
        }
        let mut insides = Vec::new();
        if v.params.contains_key("barrier_moves") {
            let rows = v.boxes()?;
            for (key, post) in [
                ("west", "West Pass watch post"),
                ("narrows", "Narrows watch post"),
            ] {
                let dir = match v.str(&["passes", key, "inside"])? {
                    "east" => [1.0, 0.0],
                    "west" => [-1.0, 0.0],
                    "north" => [0.0, 1.0],
                    "south" => [0.0, -1.0],
                    other => bail!("[passes] {key} inside {other:?}"),
                };
                let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
                for r in rows.iter().filter(|r| r.get("thing").ok() == Some(post)) {
                    let e = Footprint::of_row(r)?.bbox(20.0);
                    b = [
                        b[0].min(e[0]),
                        b[1].max(e[1]),
                        b[2].min(e[2]),
                        b[3].max(e[3]),
                    ];
                }
                if b[0] < b[1] {
                    insides.push((b, dir));
                }
            }
        }
        Ok(Rule {
            over_u: v.f64(&["barrier", "over_u"])?,
            reach_m: v.f64(&["barrier", "reach_m"])?,
            run_u_s: v.f64(&["barrier", "jump", "run_u_s"])?,
            jump_from_m: v.f64(&["barrier", "jump", "from_m"])?,
            crouch_jump_u: v.f64(&["barrier", "body", "crouch_jump_u"])?,
            moves,
            moves_where_over_u,
            moves_reach_m,
            moves_margin_u,
            insides,
            way_out_over_u: if v.params.contains_key("pass_glacis") {
                Some(v.f64(&["passes", "wall", "height_m"])? * 32.0)
            } else {
                None
            },
        })
    }

    /// The valley's side of a barrier on a pass: the footprint's own normal (square to its
    /// length) turned into the valley, if the footprint lies at a pass.
    pub fn inside_of(&self, fp: &Footprint) -> Option<P> {
        let (b, dir) = self
            .insides
            .iter()
            .find(|(b, _)| (b[0]..=b[1]).contains(&fp.c[0]) && (b[2]..=b[3]).contains(&fp.c[1]))?;
        let _ = b;
        let n = [-fp.sin, fp.cos];
        Some(if n[0] * dir[0] + n[1] * dir[1] < 0.0 {
            [-n[0], -n[1]]
        } else {
            n
        })
    }
}

/// The ground (metres) at a point, on the sheet's triangles.
fn ground_at(sheet: &Sheet, h: &Heights, p: P) -> f64 {
    let s = sheet;
    let (fx, fy) = ((p[0] - s.x0) / s.step, (p[1] - s.y0) / s.step);
    let (i, j) = (fx.floor().max(0.0) as usize, fy.floor().max(0.0) as usize);
    let (i, j) = (i.min(s.w - 2), j.min(s.h - 2));
    let (u, v) = (fx - i as f64, fy - j as f64);
    let q = |a: usize, b: usize| f64::from(h.q[s.idx(i + a, j + b)]) / 128.0;
    let (h00, h10, h01, h11) = (q(0, 0), q(1, 0), q(0, 1), q(1, 1));
    if u >= v {
        h00 + (h10 - h00) * u + (h11 - h10) * v
    } else {
        h00 + (h11 - h01) * u + (h01 - h00) * v
    }
}

/// The highest point of a floor on the valley's side of a pass's barrier (G22, the
/// architect's decision (A): its ways out hold a body leaving the valley): of its corners
/// beyond the barrier's inner face (`n` into the valley) and the points where its edges
/// cross that face, the ground under the barrier's line and beyond it left out; none if the
/// floor lies wholly there. Without a side: its highest corner.
fn side_top(pts: &[P; 3], hs: &[f64; 3], fp: &Footprint, n: Option<P>) -> Option<f64> {
    let Some(n) = n else {
        return Some(hs[0].max(hs[1]).max(hs[2]));
    };
    let off = (n[0] * fp.cos + n[1] * fp.sin).abs() * fp.hl
        + (-n[0] * fp.sin + n[1] * fp.cos).abs() * fp.hw;
    let sd: Vec<f64> = pts
        .iter()
        .map(|p| (p[0] - fp.c[0]) * n[0] + (p[1] - fp.c[1]) * n[1] - off)
        .collect();
    let mut top: Option<f64> = None;
    let mut keep = |z: f64| top = Some(top.map_or(z, |t: f64| t.max(z)));
    for k in 0..3 {
        if sd[k] >= 0.0 {
            keep(hs[k]);
        }
        let l = (k + 1) % 3;
        if sd[k] * sd[l] < 0.0 {
            let t = sd[k] / (sd[k] - sd[l]);
            keep(hs[k] + t * (hs[l] - hs[k]));
        }
    }
    top
}

/// A turned box's footprint in metres: its middle, half length and width, its yaw.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub c: P,
    pub hl: f64,
    pub hw: f64,
    pub cos: f64,
    pub sin: f64,
}

impl Footprint {
    pub fn of_row(r: &Row) -> Result<Footprint> {
        let yaw = r.num("yaw")?.to_radians();
        Ok(Footprint {
            c: [r.num("cx")? / 32.0, r.num("cy")? / 32.0],
            hl: r.num("len")? / 64.0,
            hw: r.num("wid")? / 64.0,
            cos: yaw.cos(),
            sin: yaw.sin(),
        })
    }

    /// The distance of a point from the footprint, 0 inside (`rule13.mjs` `distTo`).
    pub fn dist(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.c[0], y - self.c[1]);
        let u = dx * self.cos + dy * self.sin;
        let v = -dx * self.sin + dy * self.cos;
        let du = (u.abs() - self.hl).max(0.0);
        let dv = (v.abs() - self.hw).max(0.0);
        (du * du + dv * dv).sqrt()
    }

    /// The point of the footprint nearest to a point.
    pub fn nearest(&self, x: f64, y: f64) -> P {
        let (dx, dy) = (x - self.c[0], y - self.c[1]);
        let u = (dx * self.cos + dy * self.sin).clamp(-self.hl, self.hl);
        let v = (-dx * self.sin + dy * self.cos).clamp(-self.hw, self.hw);
        [
            self.c[0] + u * self.cos - v * self.sin,
            self.c[1] + u * self.sin + v * self.cos,
        ]
    }

    /// Its bounds grown by `grow` metres: west, east, south, north.
    pub fn bbox(&self, grow: f64) -> [f64; 4] {
        let ex = self.cos.abs() * self.hl + self.sin.abs() * self.hw + grow;
        let ey = self.sin.abs() * self.hl + self.cos.abs() * self.hw + grow;
        [
            self.c[0] - ex,
            self.c[0] + ex,
            self.c[1] - ey,
            self.c[1] + ey,
        ]
    }
}

/// The walkable triangles of the rounded ground in a box: each triangle's middle, its
/// corners and their heights, its highest corner (metres), and its plane's rise per run east
/// and north; the floors only (a normal's z of 0.7 or more, gm-core's).
fn floors_sloped(
    sheet: &Sheet,
    h: &Heights,
    bb: [f64; 4],
    mut f: impl FnMut(P, [P; 3], [f64; 3], f64, P),
) {
    let s = sheet;
    let i0 = ((bb[0] - s.x0) / s.step).floor().max(0.0) as usize;
    let i1 = (((bb[1] - s.x0) / s.step).floor() as usize).min(s.w - 2);
    let j0 = ((bb[2] - s.y0) / s.step).floor().max(0.0) as usize;
    let j1 = (((bb[3] - s.y0) / s.step).floor() as usize).min(s.h - 2);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let (x, y) = (s.x(i), s.y(j));
            let q = |a: usize, b: usize| f64::from(h.q[s.idx(i + a, j + b)]) / 128.0;
            let (h00, h10, h01, h11) = (q(0, 0), q(1, 0), q(0, 1), q(1, 1));
            let st = s.step;
            for up in [false, true] {
                let (a, b) = if up {
                    (h01 - h11, h00 - h01)
                } else {
                    (h00 - h10, h10 - h11)
                };
                if st / (a * a + b * b + st * st).sqrt() < 0.7 {
                    continue;
                }
                let (pts, hs) = if up {
                    ([[x, y], [x + st, y + st], [x, y + st]], [h00, h11, h01])
                } else {
                    ([[x, y], [x + st, y], [x + st, y + st]], [h00, h10, h11])
                };
                let top = hs[0].max(hs[1]).max(hs[2]);
                let m = [
                    (pts[0][0] + pts[1][0] + pts[2][0]) / 3.0,
                    (pts[0][1] + pts[1][1] + pts[2][1]) / 3.0,
                ];
                let grad = if up {
                    [(h11 - h01) / st, (h01 - h00) / st]
                } else {
                    [(h10 - h00) / st, (h11 - h10) / st]
                };
                f(m, pts, hs, top, grad);
            }
        }
    }
}

/// The highest walkable ground (units) within `reach` metres of a footprint, not under it:
/// a floor any of whose corners or middle lies within reach counts by its highest corner
/// (`rule13.mjs` `highestFloorNear`).
pub fn highest_floor(sheet: &Sheet, h: &Heights, fp: &Footprint, reach: f64) -> Option<f64> {
    highest_floor_side(sheet, h, fp, reach, None)
}

/// `highest_floor`, of the floors on the valley's side of the footprint (`side_top`).
fn highest_floor_side(
    sheet: &Sheet,
    h: &Heights,
    fp: &Footprint,
    reach: f64,
    side: Option<P>,
) -> Option<f64> {
    let mut best: Option<f64> = None;
    floors_sloped(sheet, h, fp.bbox(reach + sheet.step), |m, pts, hs, _, _| {
        if fp.dist(m[0], m[1]) <= 0.5 {
            return;
        }
        let near = fp.dist(m[0], m[1]) <= reach || pts.iter().any(|p| fp.dist(p[0], p[1]) <= reach);
        if let (true, Some(top)) = (near, side_top(&pts, &hs, fp, side)) {
            best = Some(best.map_or(top, |b: f64| b.max(top)));
        }
    });
    best.map(|b| b * 32.0)
}

/// The highest a running jump arrives over a footprint (units): from every floor within
/// `reach` metres, a body running at `v` units a second and jumping (270 up, gravity 800,
/// the tuck's 14) reaches z + 14 + 270 t - 400 t^2 at t = (d - 16) / v, d its distance to
/// the footprint in units (`rule13.mjs` `jumpArrival`).
pub fn jump_arrival(
    sheet: &Sheet,
    h: &Heights,
    fp: &Footprint,
    reach: f64,
    v: f64,
    side: Option<P>,
) -> f64 {
    let mut best = f64::NEG_INFINITY;
    floors_sloped(sheet, h, fp.bbox(reach + sheet.step), |m, pts, hs, _, _| {
        let dm = fp.dist(m[0], m[1]);
        if dm <= 0.5 || dm > reach {
            return;
        }
        let Some(top) = side_top(&pts, &hs, fp, side) else {
            return;
        };
        let t = (dm * 32.0 - 16.0).max(0.0) / v;
        best = best.max(top * 32.0 + 14.0 + 270.0 * t - 400.0 * t * t);
    });
    best
}

/// The highest a body arrives over a footprint (units) with any of the rule's moves: from
/// every floor within `reach` metres, its highest corner, the tuck's 14 and the move's rise
/// (`Move::rise`) at the floor's distance from the footprint less a body's half width, the
/// floor's slope taken towards the footprint's nearest point. With the move: which.
pub fn move_arrival(
    sheet: &Sheet,
    h: &Heights,
    fp: &Footprint,
    reach: f64,
    moves: &[Move],
    side: Option<P>,
) -> (f64, Option<usize>) {
    let mut best = (f64::NEG_INFINITY, None);
    if moves.is_empty() {
        return best;
    }
    floors_sloped(
        sheet,
        h,
        fp.bbox(reach + sheet.step),
        |m, pts, hs, _, grad| {
            let dm = fp.dist(m[0], m[1]);
            if dm <= 0.5 || dm > reach {
                return;
            }
            let Some(top) = side_top(&pts, &hs, fp, side) else {
                return;
            };
            let q = fp.nearest(m[0], m[1]);
            let slope = (grad[0] * (q[0] - m[0]) + grad[1] * (q[1] - m[1])) / dm;
            for (k, mv) in moves.iter().enumerate() {
                let a = top * 32.0 + 14.0 + mv.rise(dm * 32.0 - 16.0, slope);
                if a > best.0 {
                    best = (a, Some(k));
                }
            }
        },
    );
    best
}

/// The highest a body's feet get over a footprint (units) when it can carry the top of its
/// flight anywhere within `reach` metres (a hopped Leap, a Blink at its top: TB-242): from
/// every floor within reach, its highest corner, the tuck's 14 and the top of each move's
/// flight with the walk's lift up the floor's slope towards the footprint (`Move::rise` at
/// no distance), whatever the floor's distance.
pub fn top_arrival(sheet: &Sheet, h: &Heights, fp: &Footprint, reach: f64, moves: &[Move]) -> f64 {
    let mut best = f64::NEG_INFINITY;
    floors_sloped(
        sheet,
        h,
        fp.bbox(reach + sheet.step),
        |m, pts, hs, _, grad| {
            let dm = fp.dist(m[0], m[1]);
            if dm <= 0.5 || dm > reach {
                return;
            }
            let Some(top) = side_top(&pts, &hs, fp, None) else {
                return;
            };
            let q = fp.nearest(m[0], m[1]);
            let slope = (grad[0] * (q[0] - m[0]) + grad[1] * (q[1] - m[1])) / dm;
            for mv in moves {
                best = best.max(top * 32.0 + 14.0 + mv.rise(0.0, slope));
            }
        },
    );
    best
}

/// A solid's footprint, base and top for the rule: its corners' bounds as a box.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub fp: Footprint,
    pub top: f64,
    /// Whether a body stands on its top (a flat top).
    pub flat: bool,
}

impl Stand {
    pub fn of(s: &Solid) -> Stand {
        let at = [f64::from(s.at[0]), f64::from(s.at[1])];
        let pts: Vec<P> = s
            .corners
            .iter()
            .map(|c| {
                [
                    (at[0] + f64::from(c[0]) / 4.0) / 32.0,
                    (at[1] + f64::from(c[1]) / 4.0) / 32.0,
                ]
            })
            .collect();
        let b = super::lines::bbox(&pts);
        Stand {
            fp: Footprint {
                c: [(b[0] + b[1]) / 2.0, (b[2] + b[3]) / 2.0],
                hl: (b[1] - b[0]) / 2.0,
                hw: (b[3] - b[2]) / 2.0,
                cos: 1.0,
                sin: 0.0,
            },
            top: f64::from(s.at[2]) + f64::from(s.top) / 4.0,
            flat: matches!(s.roof, Roof::Flat) && !s.clip,
        }
    }
}

/// The tops a body can get onto near the closing barriers (`barrier13.mjs`'s platforms, on
/// the walkable ground as the generator has it): a flat top within a crouch-jump of the
/// ground beside it (within 1 m), or of such a top beside it, twice over.
pub fn platforms(sheet: &Sheet, h: &Heights, rule: &Rule, solids: &[Stand]) -> Vec<Option<f64>> {
    let mut plat: Vec<Option<f64>> = vec![None; solids.len()];
    for round in 0..2 {
        for k in 0..solids.len() {
            let b = &solids[k];
            if plat[k].is_some() || !b.flat || (b.fp.hl < 0.05 && b.fp.hw < 0.05) {
                continue;
            }
            let mut base = highest_floor(sheet, h, &b.fp, 1.0).unwrap_or(f64::NEG_INFINITY);
            if round == 1 {
                for (o, other) in solids.iter().enumerate() {
                    let Some(top) = plat[o] else { continue };
                    if o == k {
                        continue;
                    }
                    if other.fp.dist(b.fp.c[0], b.fp.c[1]) > b.fp.hl.hypot(b.fp.hw) + 1.0 {
                        continue;
                    }
                    base = base.max(top);
                }
            }
            if base > f64::NEG_INFINITY
                && b.top <= base + rule.crouch_jump_u
                && b.top > base - 512.0
            {
                plat[k] = Some(b.top);
            }
        }
    }
    plat
}

/// The closing barrier's top by the rule (units, a whole unit): the highest of `floor` (its
/// own rule's), the walkable ground or a platform's top within reach + 96, every running
/// jump's arrival + 1, and, for a barrier on a way out of the valley (`way_out`), every move's
/// arrival + 1.
pub fn closing_top(
    sheet: &Sheet,
    h: &Heights,
    rule: &Rule,
    fp: &Footprint,
    floor: f64,
    tops: &[(Footprint, f64)],
    way_out: bool,
) -> f64 {
    // A pass's barrier: the floors on the valley's side (G22, decision (A)).
    let side = if way_out { rule.inside_of(fp) } else { None };
    let mut high =
        highest_floor_side(sheet, h, fp, rule.reach_m, side).unwrap_or(f64::NEG_INFINITY);
    for (o, top) in tops {
        let d = fp.dist(o.c[0], o.c[1]) - o.hl.hypot(o.hw);
        if d <= rule.reach_m {
            high = high.max(*top);
        }
    }
    let by_rule = (high + rule.over_u).ceil();
    let by_jump = (jump_arrival(sheet, h, fp, rule.jump_from_m, rule.run_u_s, side) + 1.0).ceil();
    let moves: &[Move] = if way_out { &rule.moves } else { &[] };
    let arrival = move_arrival(sheet, h, fp, rule.moves_reach_m, moves, side).0;
    let by_moves = (arrival + rule.moves_margin_u).ceil();
    // A pass's barrier on a way out stands by the rule over the ground as it is now; the
    // table's own top (W13's, over the ground of its day) counts as its height over the
    // ground at its middle (G22: a glacis lowers the ground beside a climbing wall).
    let floor = match (side, rule.way_out_over_u) {
        (Some(_), Some(over)) => floor.min((ground_at(sheet, h, fp.c) * 32.0 + over).ceil()),
        _ => floor,
    };
    floor.max(by_rule).max(by_jump).max(by_moves)
}

/// A solid of the table, its paints, what it is.
pub struct Made {
    pub solid: Solid,
    pub walls: String,
    pub roof: String,
    pub kind: &'static str,
    /// Whether it closes the valley (a closing barrier).
    pub closing: bool,
    /// The rows it is made of, each as `dressing.csv`'s `replaces` names a solid: "thing:
    /// part at cx cy" (a walls box and its roof are one solid of two rows).
    pub names: Vec<String>,
}

/// A row of `boxes.csv` by name, as `dressing.csv` names the solids a thing replaces.
fn name_of(r: &Row) -> Result<String> {
    Ok(format!(
        "{}: {} at {} {}",
        r.get("thing")?,
        r.get("part")?,
        r.get("cx")?.trim(),
        r.get("cy")?.trim()
    ))
}

/// What a row of the table is, for the counts.
fn kind_of(thing: &str, part: &str) -> &'static str {
    let t = thing;
    if part == "wall stretch" {
        return if t.starts_with("terrace wall") {
            "terrace wall"
        } else if t.contains("watch post") {
            "pass wall"
        } else if t.starts_with("field wall") {
            "field wall"
        } else if t == "the precinct wall" {
            "precinct wall"
        } else {
            "low wall"
        };
    }
    if t.contains("watch post") {
        return "watch post";
    }
    match t {
        "the bell tower" => "bell tower",
        "the graveyard" => "gravestone",
        "the herb garden" => "herb garden",
        "the Captain's hollow" => "boulder",
        "the Old Quarry" => "quarry block",
        "the mill bridge" | "the footbridge" => "bridge",
        "the mill" => "mill",
        "the Dungeon's door" => "door",
        _ if t.starts_with("shrine") => "shrine",
        _ if t.starts_with("house") => "cottage",
        _ if t.starts_with("Upper Farm") || t.starts_with("Lower Farm") || t == "haystack" => {
            "farm"
        }
        _ if t.contains("tent") => "tent",
        _ if t.starts_with("the monastery")
            || t.starts_with("the porter")
            || t == "the east gate" =>
        {
            "monastery"
        }
        _ if t == "the guest hall" || t == "the infirmary" || t == "the barn" => "monastery",
        _ => "heart",
    }
}

/// Whether a closing barrier stands on a way out of the valley (G19: the passes' walls,
/// piers, shut block and grille, the two field walls that close the falls out of it), which
/// the rule holds against every move (`[barrier_moves]`), not only a running jump: the
/// precinct's wall and gates close nothing to the outside.
pub fn way_out(thing: &str) -> bool {
    thing.contains("watch post") || thing.starts_with("field wall")
}

/// Whether a row closes the valley (`[passes] wall closing`, `[edge_walls] closing`,
/// `[things.monastery] wall closing`, W13 1.3's list).
fn closing(thing: &str, part: &str) -> bool {
    (thing.contains("watch post")
        && matches!(
            part,
            "wall stretch" | "gate pier" | "gate; shut (its two leaves)" | "water gap grille"
        ))
        || thing.starts_with("field wall")
        || thing == "the precinct wall"
        || (thing == "the monastery's gate" && matches!(part, "tower" | "beam over the opening"))
        || (thing == "the east gate" && part == "pier")
}

/// A point of a table's `from_u` or `to_u`: two whole numbers, units.
pub fn upoint(r: &Row, k: &str) -> Result<[f64; 2]> {
    let v: Vec<f64> = r
        .get(k)?
        .split_whitespace()
        .map(|p| p.parse::<f64>())
        .collect::<Result<_, _>>()
        .with_context(|| format!("column {k}"))?;
    match v.as_slice() {
        [x, y] => Ok([*x, *y]),
        _ => bail!("column {k} is not two numbers"),
    }
}

/// A walls box with a pyramid on its footprint: walls from `base` to `eaves`, the apex at
/// `apex` (units) over its middle.
fn towered(r: &Row, base: f64, eaves: f64, apex: f64) -> Result<Solid, SolidError> {
    let mut s = make::block(
        [r.num("cx").unwrap_or(0.0), r.num("cy").unwrap_or(0.0)],
        [
            r.num("len").unwrap_or(0.0) / 2.0,
            r.num("wid").unwrap_or(0.0) / 2.0,
        ],
        r.num("yaw").unwrap_or(0.0),
        base,
        eaves,
    )?;
    let middle = [
        (s.corners[0][0] + s.corners[2][0]) / 2,
        (s.corners[0][1] + s.corners[2][1]) / 2,
    ];
    s.roof = Roof::Apex {
        at: middle,
        rise: ((apex - eaves) * 4.0).round() as i32,
    };
    s.check()?;
    Ok(s)
}

/// The heights a closing barrier's row is given: its foot and top (units) from the table's.
pub type Adjust<'a> = &'a dyn Fn(&Row, Footprint, f64, f64) -> Result<(f64, f64)>;

/// The rows of `boxes.csv` as solids, in the table's order, each with its footprint; a closing
/// barrier's foot and top as `adjust` gives them.
pub fn solids(v: &Valley, adjust: Adjust) -> Result<Vec<(Made, Footprint)>> {
    solids_of(&v.boxes()?, &kind_of, &closing, adjust)
}

/// A table of boxes as solids (the valley's `boxes.csv`, the six zones'), each row's kind and
/// whether it closes a zone by the table's own rules.
pub fn solids_of(
    rows: &[Row],
    kind_of: &dyn Fn(&str, &str) -> &'static str,
    closing: &dyn Fn(&str, &str) -> bool,
    adjust: Adjust,
) -> Result<Vec<(Made, Footprint)>> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < rows.len() {
        let r = &rows[k];
        let (thing, part, solid) = (r.get("thing")?, r.get("part")?, r.get("solid")?);
        let colour = r.get("colour")?.to_string();
        let kind = kind_of(thing, part);
        let close = closing(thing, part);
        if solid == "wall stretch" {
            // A chain of stretches: each ends where the next begins.
            let mut chain = vec![r];
            while let Some(n) = rows.get(k + chain.len()) {
                let last = chain[chain.len() - 1];
                if n.get("solid")? == "wall stretch"
                    && n.get("thing")? == thing
                    && upoint(n, "from_u")? == upoint(last, "to_u")?
                {
                    chain.push(n);
                } else {
                    break;
                }
            }
            k += chain.len();
            let mut pts = vec![upoint(chain[0], "from_u")?];
            for c in &chain {
                pts.push(upoint(c, "to_u")?);
            }
            let heights: Vec<(f64, f64)> = chain
                .iter()
                .map(|c| {
                    let (z0, z1) = (c.num("z0")?, c.num("z1")?);
                    if close {
                        adjust(c, Footprint::of_row(c)?, z0, z1)
                    } else {
                        Ok((z0, z1))
                    }
                })
                .collect::<Result<_>>()?;
            let half = chain[0].num("wid")? / 2.0;
            let made =
                make::wall(&pts, half, &heights).with_context(|| format!("{thing}'s wall"))?;
            for (s, c) in made.into_iter().zip(&chain) {
                out.push((
                    Made {
                        solid: s,
                        walls: colour.clone(),
                        roof: colour.clone(),
                        kind,
                        closing: close,
                        names: vec![name_of(c)?],
                    },
                    Footprint::of_row(c)?,
                ));
            }
            continue;
        }
        k += 1;
        let half = [r.num("len")? / 2.0, r.num("wid")? / 2.0];
        let centre = [r.num("cx")?, r.num("cy")?];
        let (yaw, z0, z1) = (r.num("yaw")?, r.num("z0")?, r.num("z1")?);
        let fp = Footprint::of_row(r)?;
        let (z0, z1) = if close {
            adjust(r, fp, z0, z1)?
        } else {
            (z0, z1)
        };
        // A walls box and its roof on the same footprint: one solid.
        let roof = rows.get(k).filter(|_| solid == "box").filter(|n| {
            n.get("thing").ok() == Some(thing)
                && matches!(n.get("solid").ok(), Some("gable along len" | "pyramid"))
                && ["cx", "cy", "len", "wid", "yaw"]
                    .iter()
                    .all(|c| n.num(c).ok() == r.num(c).ok())
                && n.num("z0").ok() == r.num("z1").ok()
        });
        let mut names = vec![name_of(r)?];
        if let Some(n) = roof {
            names.push(name_of(n)?);
        }
        let (s, roof_colour) = match (solid, roof) {
            ("box", Some(n)) if n.get("solid")? == "gable along len" => {
                k += 1;
                let rise = n.num("z1")? - n.num("z0")?;
                (
                    make::house(centre, half, yaw, z0, z1, true, rise)?,
                    n.get("colour")?.to_string(),
                )
            }
            ("box", Some(n)) => {
                k += 1;
                let apex = n.num("z1")? + z1 - r.num("z1")?;
                (towered(r, z0, z1, apex)?, n.get("colour")?.to_string())
            }
            ("box", None) => (make::block(centre, half, yaw, z0, z1)?, colour.clone()),
            ("clip box", None) => {
                let mut s = make::block(centre, half, yaw, z0, z1)?;
                s.clip = true;
                (s, colour.clone())
            }
            ("gable along len", None) => {
                // A roof wider than what holds it (a shrine's): a gable a unit over its eaves.
                (
                    make::house(centre, half, yaw, z0, z0 + 1.0, true, z1 - z0 - 1.0)?,
                    colour.clone(),
                )
            }
            ("pyramid", None) => (make::spire(centre, half, yaw, z0, z1)?, colour.clone()),
            ("prism8", None) => (
                make::prism(centre, half[0], 8, yaw, z0, z1)?,
                colour.clone(),
            ),
            (other, _) => return Err(anyhow!("boxes.csv: a solid {other:?} of {thing}")),
        };
        out.push((
            Made {
                solid: s,
                walls: colour,
                roof: roof_colour,
                kind,
                closing: close,
                names,
            },
            fp,
        ));
    }
    Ok(out)
}
