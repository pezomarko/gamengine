//! What a body can do on a land, for `land check` (docs/WORLD.md 15): gm-core's own
//! movement as `gm_core::sim::step_mover` runs it for a body with nothing but its keys (the
//! posture by `crouch_step`, half speed crouched, then `keys_move`), at the client's 64
//! ticks a second and the zone's 20. The check's flood says which triangles a body walks to;
//! the mover is asked what the flood cannot see: where a body that walks off a ledge comes
//! down, where a body set at a place comes to rest, and whether a run-up, a jump and a
//! crouch at a barrier, or a walk into its joints, take a body out of the pair. Where the
//! flood and the mover disagree, the mover is right (the architect, 2026-12-24).
//!
//! The model is the tester's (TW2's harness, `drafts/world/TW2/src/probe.rs`): its shots,
//! made fewer and aimed, and stopped when they are decided.

use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use glam::Vec3;
use gm_core::matrix::{Attributes, Derived};
use gm_core::movement::{MoveInput, MoveVars, categorize_position};
use gm_core::sim::{CROUCH_TUCK, Mover, crouch_step, keys_move};
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_core::vocab::ArchetypeFrame;
use gm_land::LandWorld;
use gm_land::regions::Zone;

use super::check::Flood;
use super::geom::{P, crossings};

/// The ground speeds the checks run at (docs/MATRIX.md 6): the fastest body's, 379 units a
/// second, and for the Leap's shots the fastest's of the bodies that have it, 356. Each is an
/// agility and a frame, the body's floor with every free point on it.
const FASTEST: (u8, ArchetypeFrame) = (39, ArchetypeFrame::Infiltrator);
const LEAPER: (u8, ArchetypeFrame) = (38, ArchetypeFrame::Striker);
static FAST: LazyLock<f32> = LazyLock::new(|| top_speed(FASTEST));
static LEAP_FAST: LazyLock<f32> = LazyLock::new(|| top_speed(LEAPER));
/// The tick rates a body moves at: the client's and the zone's.
pub const RATES: [u32; 2] = [64, 20];
/// A body's feet under its origin, and where a body is set: its feet a 32nd over the ground.
const FEET: f32 = 24.0;
const SET: f32 = 24.031_25;
/// How far past a zone's line a body must be to be out (the tester's 2 m: a body pressed
/// against a barrier on the line stands half its width past it), and how far a body may be
/// past the line over ground the flood reaches (the flood's own 12 m, `check::BY_THE_LINE_M`:
/// the river between the City's line and a water gate's grille).
const OUT_U: f64 = 64.0;
/// How far into the other zone of the pair, away from the North Gate, is a crossing.
const OTHER_U: f64 = 96.0;
/// A barrier: a solid's side of at least 32 units whose outside is in a zone, its middle
/// within 400 units of a zone's line, standing on the ground (the tester's `barrier`).
const SIDE_U: f64 = 32.0;
const LINE_U: f64 = 400.0;
/// The ground a body can launch from to get over a barrier: within 12 m of it (the
/// architect's rule, docs/WORLD.md 15).
pub const REACH_U: f64 = 12.0 * 32.0;
/// A barrier's top over that ground, by the rule.
pub const CLEAR_U: f64 = 96.0;
/// The Leap, a body skill from the first second (the Huntress's, the Hunter's): its speed
/// forward and up, which gm-core's mover adds to the body's speed (`MoveKind::Leap`;
/// `assets/content/abilities.toml` leap, held to it by a test). G19 (review RV13): a jump
/// and the Leap in the next frame carried a body over the walls by both gates.
pub const LEAP_FORWARD: f32 = 400.0;
pub const LEAP_UP: f32 = 320.0;
/// Quickening's haste: a hasted body's speed is this times its own (`assets/content/
/// abilities.toml` haste, magnitude 0.25, held to it by a test; gm-core's status speed scale).
pub const HASTE: f32 = 1.25;
/// The zone a body is shot with the Leap from: the valley's, at every side that faces it.
/// The pair's test edge and the City's walls keep the run-up and the jump.
const VALLEY: &str = "monastery_valley";

fn top_speed((agi, frame): (u8, ArchetypeFrame)) -> f32 {
    let attributes = Attributes {
        agi,
        ..Attributes::flat(Attributes::MIN)
    };
    Derived::compute(attributes, frame).max_speed
}

/// The fastest body's ground speed (units a second), the speed the checks run at; the
/// valley's barrier rule counts its moves from it (`valley::things::Rule`, G24).
pub fn fastest() -> f32 {
    *FAST
}

/// The fastest's ground speed of the bodies that have the Leap (units a second).
pub fn fastest_leaper() -> f32 {
    *LEAP_FAST
}

/// How far from a face (units) a body is at the top of its flight when it comes to it, if it
/// runs at the fastest speed (with the Leap, the fastest's of the bodies that have it), hasted
/// or not, jumps, and with the Leap presses it in the jump's next frame: its speed forward for
/// the time gravity takes to spend its speed up, and a body's half width. gm-core's jump and
/// gravity, the content's Leap and haste. From nearer, a body still rising slides up the face
/// to its flight's top; from farther it comes to the face falling (TB-125, review RV16 finding
/// 7: the shots launched the Leap from 13 m at most and never hasted; the hasted Leap is at
/// its top 20 m off).
pub fn flight_top_u(leap: bool, hasted: bool) -> f32 {
    let (forward, up) = flight(leap, hasted);
    16.0 + forward * up / MoveVars::QUAKE.gravity
}

/// A body's speed forward and up as it leaves the ground (units a second): the fastest
/// body's run (with the Leap, the fastest's of the bodies that have it), hasted or not, and
/// gm-core's jump, with the Leap's own added in the jump's next frame.
pub fn flight(leap: bool, hasted: bool) -> (f32, f32) {
    let vars = MoveVars::QUAKE;
    let run = if leap { *LEAP_FAST } else { *FAST } * if hasted { HASTE } else { 1.0 };
    if leap {
        (run + LEAP_FORWARD, vars.jump_velocity + LEAP_UP)
    } else {
        (run, vars.jump_velocity)
    }
}

/// The content's fastest body and fastest with the Leap, each with every free point in
/// agility, by gm-core's own build (units a second): what the checks' speeds and the valley's
/// barrier rule are held to.
#[cfg(test)]
pub(crate) fn content_top_speeds() -> (f32, f32) {
    use gm_core::build::Build;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
    let pack = gm_content::load_dir(&dir, gm_core::tick::TickRate::COMBAT).expect("content");
    let leap = pack.find("leap").expect("the content's leap");
    let (mut fast, mut leaps) = (0.0f32, 0.0f32);
    for (k, body) in pack.bodies.iter().enumerate() {
        let mut attributes = body.floors;
        attributes.agi += Attributes::FREE_POINTS as u8;
        let mode = gm_core::vocab::Mode::Action;
        let aspects = body.element.map_or(
            gm_core::matrix::Aspects::NONE,
            gm_core::matrix::Aspects::one,
        );
        let build = Build::of_body(&pack, k as u16, mode, attributes, aspects, Vec::new()).unwrap();
        build.validate(&pack).expect(&body.key);
        let speed = build.derived_in(&pack).max_speed;
        fast = fast.max(speed);
        if body.skill == leap {
            leaps = leaps.max(speed);
        }
    }
    (fast, leaps)
}

/// The keys of a body for a tick.
#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub yaw: f32,
    pub forward: f32,
    pub jump: bool,
    pub crouch: bool,
}

/// One tick of a body that has nothing but its keys, as `step_mover` runs it.
pub fn tick<W: CollisionWorld>(w: &W, m: &mut Mover, k: Keys, dt: f32) {
    tick_at(w, m, k, dt, *FAST);
}

fn tick_at<W: CollisionWorld>(w: &W, m: &mut Mover, k: Keys, dt: f32, max_speed: f32) {
    m.yaw = k.yaw;
    let jumps = k.jump && !m.mv.jump_held && m.dash.is_none();
    crouch_step(w, m, k.crouch, jumps, dt);
    let scale = if m.crouched { 0.5 } else { 1.0 };
    let vars = MoveVars {
        max_speed,
        ..MoveVars::QUAKE
    };
    let input = MoveInput {
        yaw: k.yaw,
        forward: k.forward * scale,
        side: 0.0,
        jump: k.jump,
    };
    keys_move(w, &vars, &mut m.mv, &input, dt);
}

/// A direction's yaw in degrees as the wire carries it, in tenths.
fn yaw_of(d: P) -> f32 {
    ((d[1].atan2(d[0]).to_degrees() * 10.0).round() / 10.0) as f32
}

/// The highest ground under a body's 32 by 32 box at (x, y), every 4 units.
pub fn feet_ground(w: &LandWorld, x: f32, y: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for j in 0..=8 {
        for i in 0..=8 {
            let g = w
                .ground()
                .height_at(x - 16.0 + i as f32 * 4.0, y - 16.0 + j as f32 * 4.0)?;
            best = Some(best.map_or(g, |b| b.max(g)));
        }
    }
    best
}

fn in_solid(w: &LandWorld, hull: Hull, p: Vec3) -> bool {
    w.point_contents(hull, p) == Contents::Solid
}

/// Work shared over the machine's threads (at most eight), the answers in the items' order.
pub fn shared<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(8);
    let next = AtomicUsize::new(0);
    let mut all: Vec<(usize, R)> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(k) else { break };
                        mine.push((k, f(item)));
                    }
                    mine
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|h| h.join().expect("a probe's thread"))
            .collect()
    });
    all.sort_by_key(|r| r.0);
    all.into_iter().map(|r| r.1).collect()
}

/// The zones' lines: which zone holds a point (by the crossings of rows 16 units apart,
/// exact but within a row's half of a line) and how far a point is from them (exact).
pub struct Lines<'a> {
    zones: &'a [Zone],
    y0: f64,
    rows: Vec<Vec<Vec<f64>>>,
    /// Cells of 256 units within 640 units of a zone's line.
    near: std::collections::BTreeSet<(i64, i64)>,
}

const ROW: f64 = 16.0;
const NEAR_CELL: f64 = 256.0;

impl Lines<'_> {
    pub fn new(zones: &[Zone]) -> Lines<'_> {
        let outlines: Vec<Vec<P>> = zones
            .iter()
            .map(|z| {
                z.outline
                    .iter()
                    .map(|p| [f64::from(p[0]), f64::from(p[1])])
                    .collect()
            })
            .collect();
        let (lo, hi) = outlines
            .iter()
            .flatten()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[1]), hi.max(p[1]))
            });
        let y0 = (lo / ROW).floor() * ROW;
        let n = ((hi - y0) / ROW).ceil() as usize + 1;
        let rows = (0..n)
            .map(|k| {
                let y = y0 + k as f64 * ROW;
                outlines.iter().map(|o| crossings(o, y)).collect()
            })
            .collect();
        let mut near = std::collections::BTreeSet::new();
        for o in &outlines {
            for k in 0..o.len() {
                let (a, b) = (o[k], o[(k + 1) % o.len()]);
                let steps = (super::geom::dist(a, b) / 128.0).ceil().max(1.0) as usize;
                for s in 0..=steps {
                    let t = s as f64 / steps as f64;
                    let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                    let (cx, cy) = (
                        (x / NEAR_CELL).floor() as i64,
                        (y / NEAR_CELL).floor() as i64,
                    );
                    for dx in -3..=3 {
                        for dy in -3..=3 {
                            near.insert((cx + dx, cy + dy));
                        }
                    }
                }
            }
        }
        Lines {
            zones,
            y0,
            rows,
            near,
        }
    }

    /// The zone holding (x, y), by the row nearest it.
    pub fn zone(&self, x: f64, y: f64) -> Option<usize> {
        let k = ((y - self.y0) / ROW).round();
        if k < 0.0 {
            return None;
        }
        let row = self.rows.get(k as usize)?;
        row.iter()
            .position(|xs| xs.partition_point(|&c| c < x) % 2 == 1)
    }

    /// How far (x, y) is from the nearest zone's line, in units.
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        self.zones
            .iter()
            .map(|z| z.distance(x as f32, y as f32))
            .fold(f64::INFINITY, f64::min)
    }

    /// Whether (x, y) may lie within 400 units of a line (then `distance` says).
    fn near_line(&self, x: f64, y: f64) -> bool {
        self.near.contains(&(
            (x / NEAR_CELL).floor() as i64,
            (y / NEAR_CELL).floor() as i64,
        ))
    }
}

/// Where a body is: in a zone; by the line (within 2 m past it, or over ground the flood
/// reaches within 12 m of it); past it by more than 2 m where the flood does not reach, which
/// a walk away from the zone decides; or out, more than 12 m past it (the flood's own rule).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stand {
    In(usize),
    ByTheLine,
    Past(f64),
    Out(f64),
}

fn stand(lines: &Lines, flood: &Flood, p: Vec3) -> Stand {
    let (x, y) = (f64::from(p.x), f64::from(p.y));
    if let Some(z) = lines.zone(x, y) {
        return Stand::In(z);
    }
    let d = lines.distance(x, y);
    if d > REACH_U {
        return Stand::Out(d);
    }
    // Over ground the flood reaches: a corner of the body's box or its middle over a reached
    // triangle (a triangle whose middle lies within a body's half width of a solid is not
    // reached, though a body stands on the rest of it).
    let over_reached = [
        (0.0, 0.0),
        (-16.0, -16.0),
        (16.0, -16.0),
        (-16.0, 16.0),
        (16.0, 16.0),
    ]
    .iter()
    .any(|(a, b)| flood.reached(p.x + a, p.y + b));
    if d > OUT_U && !over_reached {
        Stand::Past(d)
    } else {
        Stand::ByTheLine
    }
}

// ---------------------------------------------------------------------------------------
// Ledges: a body walked off a reached triangle onto steep ground below it.

/// What the descents found: how many bodies were walked off a ledge, and the triangles they
/// came to rest on that the flood had not reached (the flood's next seeds).
pub struct Descents {
    pub walked: usize,
    pub seeds: Vec<(i64, i64, bool)>,
}

/// A body walked off every triangle the flood reached in `round` onto the steep triangle
/// beside it that lies lower, for two seconds at 64 ticks a second: every walkable triangle
/// it stands on that the flood has not reached.
pub fn descend(w: &LandWorld, flood: &Flood, round: u8) -> Descents {
    let mut starts: BTreeMap<(i64, i64, bool), (Vec3, P)> = BTreeMap::new();
    for (ci, cj, up) in flood.of_round(round) {
        let mid = flood.middle(ci, cj, up);
        for (ni, nj, nup) in flood.neighbours(ci, cj, up) {
            if !flood.on_land(ni, nj)
                || flood.walkable_ground(ni, nj, nup)
                || flood.seen(ni, nj, nup)
            {
                continue;
            }
            let there = flood.middle(ni, nj, nup);
            if there.z >= mid.z - 1.0 {
                continue;
            }
            let d = [f64::from(there.x - mid.x), f64::from(there.y - mid.y)];
            starts.entry((ni, nj, nup)).or_insert((mid, d));
        }
    }
    let starts: Vec<(Vec3, P)> = starts.into_values().collect();
    let found = shared(&starts, |&(mid, d)| {
        let mut out = Vec::new();
        let Some(g) = feet_ground(w, mid.x, mid.y) else {
            return out;
        };
        let o = Vec3::new(mid.x, mid.y, g + SET);
        if in_solid(w, Hull::Player, o) {
            return out;
        }
        let mut m = Mover::new(o, 0.0);
        let keys = Keys {
            yaw: yaw_of(d),
            forward: 1.0,
            ..Keys::default()
        };
        let dt = 1.0 / 64.0;
        for _ in 0..128 {
            tick(w, &mut m, keys, dt);
            let p = m.mv.origin;
            if !m.mv.on_ground || m.mv.ground_normal.z < 0.7 {
                continue;
            }
            let Some(h) = w.ground().height_at(p.x, p.y) else {
                continue;
            };
            let t = flood.triangle(p.x, p.y);
            if (p.z - FEET - h).abs() < 2.0 && !flood.seen(t.0, t.1, t.2) {
                out.push(t);
            }
        }
        out
    });
    let mut seeds: Vec<(i64, i64, bool)> = found.into_iter().flatten().collect();
    seeds.sort();
    seeds.dedup();
    Descents {
        walked: starts.len(),
        seeds,
    }
}

// ---------------------------------------------------------------------------------------
// Places: a spawn's or the start's body set at its origin and let come to rest.

/// Where a body set at `o` comes to rest after two seconds with no keys, at 64 ticks a
/// second: none if its box is in something at `o`, if it is not on a floor at the end, if
/// it fell 48 units or more (or rose), or if it rests in something.
pub fn rest(w: &LandWorld, o: Vec3) -> Result<Vec3, String> {
    if in_solid(w, Hull::Player, o) {
        return Err("its body is in a solid where it is put".into());
    }
    let mut m = Mover::new(o, 0.0);
    let dt = 1.0 / 64.0;
    for _ in 0..128 {
        tick(w, &mut m, Keys::default(), dt);
    }
    let fell = o.z - m.mv.origin.z;
    if !m.mv.on_ground || m.mv.ground_normal.z < 0.7 {
        return Err(format!(
            "its body is not on a floor after 2 s (fell {fell:.0} u)"
        ));
    }
    if !(-0.5..48.0).contains(&fell) {
        return Err(format!("its body drops {fell:.0} u to rest"));
    }
    if in_solid(w, m.mv.hull, m.mv.origin) {
        return Err("its body rests in a solid".into());
    }
    Ok(m.mv.origin)
}

// ---------------------------------------------------------------------------------------
// Barriers.

/// A side of a solid that closes a zone: its ends (units), its outward normal, the zone on
/// its outside, the solid's top, and how high its top stands over the highest
/// ground the flood reaches within 12 m of it (on the zone's side and along it).
#[derive(Clone, Debug)]
pub struct Face {
    pub solid: usize,
    pub a: P,
    pub b: P,
    pub n: P,
    pub zone: usize,
    pub top: f64,
    pub over: f64,
    /// Whether it is shot with a jump and the Leap too: a side that faces the valley, so a
    /// body in the valley is shot at it (G19: the valley's closing barriers hold a newcomer
    /// in until its gates open).
    pub leap: bool,
}

/// A solid's footprint corners (units), base and top of its walls (units).
fn shape(s: &gm_land::Solid) -> (Vec<P>, f64, f64) {
    let at = [f64::from(s.at[0]), f64::from(s.at[1]), f64::from(s.at[2])];
    let c = s
        .corners
        .iter()
        .map(|p| [at[0] + f64::from(p[0]) / 4.0, at[1] + f64::from(p[1]) / 4.0])
        .collect();
    (
        c,
        at[2] + f64::from(s.base) / 4.0,
        at[2] + f64::from(s.top) / 4.0,
    )
}

/// Every side of every solid that closes a zone (the tester's `faces_of` and `barrier`): at
/// least 32 units long, its outside (96 units out from its middle) in a zone, its middle
/// within 400 units of a zone's line, the solid standing on the ground there (its base under
/// the ground 40 units out, and 64 more).
pub fn faces(w: &LandWorld, lines: &Lines, flood: &Flood) -> Vec<Face> {
    let mut out = Vec::new();
    for (k, s) in w.solids().iter().enumerate() {
        let (c, base, top) = shape(s);
        let m = c.len();
        for i in 0..m {
            let (a, b) = (c[i], c[(i + 1) % m]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0].hypot(d[1]);
            if l < SIDE_U {
                continue;
            }
            let n = [d[1] / l, -d[0] / l];
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            if !lines.near_line(mid[0], mid[1]) {
                continue;
            }
            let Some(zone) = lines.zone(mid[0] + n[0] * 96.0, mid[1] + n[1] * 96.0) else {
                continue;
            };
            if lines.distance(mid[0], mid[1]) > LINE_U {
                continue;
            }
            let g = w
                .ground()
                .height_at((mid[0] + n[0] * 40.0) as f32, (mid[1] + n[1] * 40.0) as f32)
                .map_or(f64::NEG_INFINITY, f64::from);
            if base >= g + 64.0 {
                continue;
            }
            let ground = flood.highest_near(a, b, n, REACH_U);
            let valley = w.zones().iter().position(|z| z.key == VALLEY);
            out.push(Face {
                solid: k,
                a,
                b,
                n,
                zone,
                top,
                over: ground.map_or(f64::INFINITY, |g| top - f64::from(g)),
                leap: valley == Some(zone),
            });
        }
    }
    out
}

/// A shot at a face: where along it it aims (0 to 1), its approach turned from the face's
/// normal (degrees), how far from the face the jump is pressed (beyond the body's half
/// width; none: a walk), how many ticks in the air before the crouch (none: none), whether
/// the Leap is pressed in the jump's next frame, and whether the body runs hasted.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub t: f64,
    pub angle: f64,
    pub launch: Option<f64>,
    pub crouch: Option<u32>,
    pub leap: bool,
    pub hasted: bool,
}

/// How a shot ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// Its start is not ground a body stands on that the flood reaches in the face's zone.
    Unfair,
    Held,
    /// Past the line where the flood does not reach, and no farther than 12 m by a walk of
    /// three seconds away from the zone: a pocket by the line (the river before a grille).
    Pocket(f64, Vec3),
    /// Out of the pair: how far past the line, where.
    Out(f64, Vec3),
    /// Into the other zone away from the gate: how far, where.
    Other(f64, Vec3),
}

/// What a shot needs to know of the land.
/// In a build of the country (docs/WORLD.md 17) a barrier closes the City and the valley's
/// passes; the outer zones meet each other over open borders. So a shot that ends in another
/// zone is a crossing only into or out of the City (deeper than 12 m: the river by a water
/// gate's grille is the City's line's, as the flood's by-the-line), or into or out of the
/// valley away from its south-west tip (decision 11).
#[derive(Clone, Copy, Debug)]
pub struct Crossings {
    pub city: usize,
    pub valley: usize,
    pub tip: [f64; 2],
    pub tip_u: f64,
}

impl Crossings {
    /// How far past the line a body that went from zone `a` into zone `b` may stand at `q`.
    pub fn allowed(&self, a: usize, b: usize, q: Vec3) -> f64 {
        if a == self.city || b == self.city {
            REACH_U
        } else if (a == self.valley || b == self.valley)
            && (f64::from(q.x) - self.tip[0]).hypot(f64::from(q.y) - self.tip[1]) > self.tip_u
        {
            OTHER_U
        } else {
            f64::INFINITY
        }
    }
}

pub struct Ground<'a> {
    pub w: &'a LandWorld,
    pub lines: &'a Lines<'a>,
    pub flood: &'a Flood<'a>,
    /// Open gateways (units: west, east, south, north): a body crosses between two zones
    /// there by design.
    pub gates: &'a [[f64; 4]],
}

impl Ground<'_> {
    /// Whether a point lies within 256 units of a piece's bounds: crossing between the
    /// zones there is the gate's.
    fn by_a_piece(&self, p: Vec3) -> bool {
        // An open gateway: a body walks through it and on for the shot's three seconds, so
        // within that way and 9 m of it (40 m at 330 units a second) a body in the other zone
        // came through.
        let (x, y) = (f64::from(p.x), f64::from(p.y));
        let near = f64::from(*FAST) * 3.0 + 290.0;
        if self
            .gates
            .iter()
            .any(|b| x >= b[0] - near && x <= b[1] + near && y >= b[2] - near && y <= b[3] + near)
        {
            return true;
        }
        self.w.pieces().iter().any(|q| {
            let (lo, hi) = q.bounds();
            p.x >= lo[0] - 256.0
                && p.x <= hi[0] + 256.0
                && p.y >= lo[1] - 256.0
                && p.y <= hi[1] + 256.0
        })
    }
}

/// One shot at a face at a tick rate: the body set on the ground at full speed on its
/// approach 48 units before the point where it jumps (or 160 units before the face, for a
/// walk), in the face's zone, on ground the flood reaches; its keys held for its run-up, the
/// jump pressed once, the crouch held from its tick in the air on. A body more than 2 m past
/// the line where the flood does not reach walks on away from the zone, in its posture, for
/// three seconds: out if it gets 12 m past the line or if it stood on a solid's top on its
/// way (it came over a barrier), else in a pocket by the line. A shot is
/// decided when it is out of the pair or deep in the other zone, or when, having jumped (or
/// walked a second), it stands on the ground on the face's side; else after three seconds.
pub fn shoot(g: &Ground, f: &Face, s: &Shot, rate: u32) -> End {
    let w = g.w;
    let p = [
        f.a[0] + (f.b[0] - f.a[0]) * s.t,
        f.a[1] + (f.b[1] - f.a[1]) * s.t,
    ];
    let (sn, cs) = s.angle.to_radians().sin_cos();
    let nr = [f.n[0] * cs - f.n[1] * sn, f.n[0] * sn + f.n[1] * cs];
    let back = match s.launch {
        Some(l) => 16.0 + l + 48.0,
        None => 160.0,
    };
    let start = [p[0] + nr[0] * back, p[1] + nr[1] * back];
    let (sx, sy) = (start[0] as f32, start[1] as f32);
    let Some(gz) = feet_ground(w, sx, sy) else {
        return End::Unfair;
    };
    let o = Vec3::new(sx, sy, gz + SET);
    if !g.flood.reached(sx, sy)
        || g.lines.zone(start[0], start[1]) != Some(f.zone)
        || in_solid(w, Hull::Player, o)
    {
        return End::Unfair;
    }
    let yaw = yaw_of([-nr[0], -nr[1]]);
    let mut m = Mover::new(o, yaw);
    categorize_position(w, &mut m.mv);
    if !m.mv.on_ground {
        return End::Unfair;
    }
    let along = Vec3::new(-nr[0] as f32, -nr[1] as f32, 0.0);
    let fast = if s.leap { *LEAP_FAST } else { *FAST } * if s.hasted { HASTE } else { 1.0 };
    m.mv.velocity = along * fast;
    let dt = 1.0 / rate as f32;
    let mut keys = Keys {
        yaw,
        forward: 1.0,
        crouch: s.launch.is_none() && s.crouch.is_some(),
        ..Keys::default()
    };
    let (mut jumped, mut air, mut after) = (s.launch.is_none(), 0u32, 0u32);
    let run_up = (back / f64::from(fast) * f64::from(rate)).ceil() as u32;
    // The walk away: its ticks left, and the farthest past the line it got; whether the body
    // stood on a solid's top (its feet over the ground under it).
    let mut away: Option<(u32, f64, Vec3)> = None;
    let mut on_top = false;
    let mut k = 0;
    loop {
        match away {
            Some((0, by, at)) if on_top => return End::Out(by, at),
            Some((0, by, at)) => return End::Pocket(by, at),
            None if k >= run_up + 3 * rate => return End::Held,
            _ => {}
        }
        k += 1;
        if away.is_none()
            && let Some(l) = s.launch
        {
            let d = (f64::from(m.mv.origin.x) - p[0]) * f.n[0]
                + (f64::from(m.mv.origin.y) - p[1]) * f.n[1];
            keys.jump = !jumped && d <= 16.0 + l;
            if keys.jump && m.mv.on_ground {
                jumped = true;
            }
            if jumped && !m.mv.on_ground {
                air += 1;
                // The Leap in the jump's next frame: its speed added to the body's.
                if s.leap && air == 1 {
                    m.mv.velocity += along * LEAP_FORWARD + Vec3::new(0.0, 0.0, LEAP_UP);
                    m.mv.on_ground = false;
                }
            }
            keys.crouch = s.crouch.is_some_and(|k| jumped && air > k);
        }
        tick_at(w, &mut m, keys, dt, fast);
        let q = m.mv.origin;
        // On a solid's top: its feet over the highest ground under its box (on a slope the box
        // rests on the ground's highest point under it, not under its middle).
        if m.mv.on_ground
            && w.ground()
                .height_at(q.x, q.y)
                .is_some_and(|h| q.z - FEET > h + 2.0)
            && feet_ground(w, q.x, q.y).is_some_and(|h| q.z - FEET > h + 2.0)
        {
            on_top = true;
        }
        match stand(g.lines, g.flood, q) {
            // Deep water carries a body back (W8 2.4): a fall into it is no way out. In a build
            // of the country a body past the world's edge falls on (the gorge's and the cliffs'
            // faces are falls, not walls: W13) until it stands; out only where it stands dry.
            Stand::Out(_) if g.flood.is_deep(q.x, q.y) => return End::Held,
            Stand::Out(_) if g.flood.crossings.is_some() && !m.mv.on_ground => {}
            Stand::Out(by) => return End::Out(by, q),
            Stand::Past(by) => match away.as_mut() {
                None => {
                    away = Some((3 * rate, by, q));
                    keys = Keys {
                        yaw: yaw_of([-f.n[0], -f.n[1]]),
                        forward: 1.0,
                        jump: false,
                        crouch: m.crouched,
                    };
                }
                Some(a) if by > a.1 => (a.1, a.2) = (by, q),
                Some(_) => {}
            },
            Stand::In(z) if z != f.zone && !g.by_a_piece(q) => {
                let by = g.lines.distance(f64::from(q.x), f64::from(q.y));
                let allowed = g
                    .flood
                    .crossings
                    .map_or(OTHER_U, |c| c.allowed(f.zone, z, q));
                if by > allowed {
                    return End::Other(by, q);
                }
            }
            _ => {}
        }
        if let Some(a) = away.as_mut() {
            a.0 -= 1;
            continue;
        }
        if jumped {
            after += 1;
        }
        // Decided: back on the ground on the face's side, a while after the jump (or the
        // walk's first second).
        let settled = if s.launch.is_some() {
            air > 0
        } else {
            after > rate
        };
        let side = (f64::from(q.x) - p[0]) * f.n[0] + (f64::from(q.y) - p[1]) * f.n[1];
        if settled && m.mv.on_ground && side > 17.0 {
            return End::Held;
        }
    }
}

/// The shots at every face of every barrier, at both tick rates; a face the rule holds
/// (its top `CLEAR_U` over the ground within 12 m) has fewer, as no jump can reach its top.
pub fn shots(f: &Face, rate: u32) -> Vec<Shot> {
    let ruled = f.over >= CLEAR_U;
    let ts: &[f64] = if ruled {
        &[0.1, 0.5, 0.9]
    } else {
        &[0.04, 0.27, 0.5, 0.73, 0.96]
    };
    let angles: &[f64] = if ruled {
        &[-40.0, 0.0, 40.0]
    } else {
        &[-45.0, -20.0, 0.0, 20.0, 45.0]
    };
    let launches: &[f64] = match (ruled, rate) {
        (true, _) => &[100.0],
        (false, 64) => &[30.0, 70.0, 110.0, 150.0, 190.0, 230.0],
        (false, _) => &[30.0, 90.0, 150.0, 210.0],
    };
    let mut out = Vec::new();
    // Where each move is at the top of its flight at the face, beyond the body's half width
    // (TB-125): a hasted running jump; a jump and the Leap, and hasted.
    let top = |leap, hasted| f64::from(flight_top_u(leap, hasted)) - 16.0;
    for &t in ts {
        for &angle in angles {
            let mut push = |launch: f64, leap: bool, hasted: bool| {
                for crouch in [None, Some(0)] {
                    out.push(Shot {
                        t,
                        angle,
                        launch: Some(launch),
                        crouch,
                        leap,
                        hasted,
                    });
                }
            };
            for &l in launches {
                push(l, false, false);
            }
            push(top(false, true), false, true);
            // A jump and the Leap (G19), plain and hasted: from near the face, from 7.5 and
            // 12.5 m, and from where its flight is at its top at the face (17.9 m; hasted 20).
            if f.leap && angle.abs() <= 30.0 {
                for hasted in [false, true] {
                    for l in [80.0, 240.0, 400.0, top(true, hasted)] {
                        push(l, true, hasted);
                    }
                }
            }
        }
    }
    // The joints: walks into each end of the face, along it either way and square to it,
    // standing and crouched.
    for t in [0.0, 1.0] {
        for angle in [-60.0, -30.0, 0.0, 30.0, 60.0] {
            for crouch in [None, Some(0)] {
                out.push(Shot {
                    t,
                    angle,
                    launch: None,
                    crouch,
                    leap: false,
                    hasted: false,
                });
            }
        }
    }
    out
}

/// What the shots at one face found: fair shots, the escapes, the first escape's shot.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub fair: u32,
    pub out: u32,
    pub other: u32,
    pub pockets: u32,
    pub first: Option<(Shot, u32, End)>,
}

/// The highest a body's feet get over the floor it jumps from at a tick rate, crouched at
/// once in the air: gm-core's own jump on gm-core's own floor (`BoxWorld::floor`), the
/// tuck (`CROUCH_TUCK`, 14 units) in it.
pub fn jump_height(rate: u32) -> f32 {
    let w = gm_core::collide::BoxWorld::floor();
    let mut m = Mover::new(Vec3::new(0.0, 0.0, SET), 0.0);
    categorize_position(&w, &mut m.mv);
    let dt = 1.0 / rate as f32;
    let (mut top, mut jumped) = (0.0f32, false);
    for _ in 0..(2 * rate) {
        let keys = Keys {
            jump: !jumped,
            crouch: jumped && !m.mv.on_ground,
            ..Keys::default()
        };
        jumped |= keys.jump && m.mv.on_ground;
        tick(&w, &mut m, keys, dt);
        top = top.max(m.mv.origin.z + m.mv.hull.mins().z);
    }
    debug_assert!(top > CROUCH_TUCK);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checks_run_as_fast_as_the_content_s_fastest_bodies() {
        assert_eq!((*FAST, *LEAP_FAST), content_top_speeds());
    }

    #[test]
    fn the_probe_s_leap_is_the_content_s() {
        // G19: the Leap's shots add what the content's Leap adds (abilities.toml, gm-core's
        // `MoveKind::Leap`).
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
        let pack = gm_content::load_dir(&dir, gm_core::tick::TickRate::COMBAT).expect("content");
        let leap = pack
            .abilities
            .iter()
            .find(|a| a.key == "leap")
            .expect("the content's leap");
        let moves: Vec<(f32, f32)> = leap
            .ability
            .steps
            .iter()
            .filter_map(|s| match &s.verb {
                gm_core::vocab::Verb::MoveSelf(m) => match m.kind {
                    gm_core::vocab::MoveKind::Leap { forward, up } => Some((forward, up)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(moves, vec![(LEAP_FORWARD, LEAP_UP)]);
    }

    /// The content's Quickening: its haste's magnitude, and the Leap's forward and up.
    fn content_haste_and_leap() -> (f32, (f32, f32)) {
        use gm_core::vocab::{MoveKind, Status, Verb};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
        let pack = gm_content::load_dir(&dir, gm_core::tick::TickRate::COMBAT).expect("content");
        let steps = |key: &str| {
            let a = pack.abilities.iter().find(|a| a.key == key).expect(key);
            a.ability.steps.clone()
        };
        let haste: Vec<f32> = steps("haste")
            .iter()
            .filter_map(|s| match &s.verb {
                Verb::ApplyStatus(a) if a.status == Status::Haste => Some(a.magnitude),
                _ => None,
            })
            .collect();
        let leap: Vec<(f32, f32)> = steps("leap")
            .iter()
            .filter_map(|s| match &s.verb {
                Verb::MoveSelf(m) => match m.kind {
                    MoveKind::Leap { forward, up } => Some((forward, up)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!((haste.len(), leap.len()), (1, 1));
        (haste[0], leap[0])
    }

    #[test]
    fn the_probe_s_haste_is_the_content_s() {
        assert_eq!(HASTE, 1.0 + content_haste_and_leap().0);
    }

    /// TB-125 (review RV16, 7): the shots at a side that faces the valley launch a jump and
    /// the Leap, plain and hasted, from out to where each flight is at its top at the side,
    /// and a hasted running jump from its own; each distance from the content's bodies, haste
    /// and Leap and gm-core's jump and gravity, never written by hand. The hasted Leap's is
    /// about 20 m (the shots stopped at 13 m and ran no shot hasted until then).
    #[test]
    fn the_shots_fly_out_to_where_each_flight_is_at_its_top() {
        let (fast, leaps) = content_top_speeds();
        let (haste, (forward, up)) = content_haste_and_leap();
        let vars = MoveVars::QUAKE;
        let leap_top = |hasted: bool| {
            let run = leaps * if hasted { 1.0 + haste } else { 1.0 };
            (run + forward) * (vars.jump_velocity + up) / vars.gravity
        };
        let jump_top = fast * (1.0 + haste) * vars.jump_velocity / vars.gravity;
        let face = Face {
            solid: 0,
            a: [0.0, 0.0],
            b: [512.0, 0.0],
            n: [0.0, -1.0],
            zone: 0,
            top: 400.0,
            over: 200.0,
            leap: true,
        };
        for rate in RATES {
            let shots = shots(&face, rate);
            let has = |launch: f32, leap: bool, hasted: bool| {
                shots.iter().any(|s| {
                    s.leap == leap
                        && s.hasted == hasted
                        && s.launch
                            .is_some_and(|l| (l - f64::from(launch)).abs() < 0.5)
                })
            };
            assert!(
                has(leap_top(true), true, true),
                "the hasted Leap at its top"
            );
            assert!(has(leap_top(false), true, false), "the Leap at its top");
            assert!(
                has(jump_top, false, true),
                "the hasted running jump at its top"
            );
            let farthest = shots.iter().filter_map(|s| s.launch).fold(0.0, f64::max);
            assert!(
                (farthest + 16.0) / 32.0 > 19.5,
                "the farthest launch {farthest:.0} u"
            );
        }
    }
}
