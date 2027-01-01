//! The shut valley's flights on gm-core's own mover (TB-233, docs/WORLD.md 16).
//!
//! From the cells inside the valley's line that the shut valley's held flood reaches (walking
//! and the held flights), within the scan's band of the line (`Scan`: everyday 30 m, the long
//! scan `--band M`), in the 16 headings that point outward (cosine with the way to the
//! nearest point of the line 0.3 or more), a body with a kit's speed runs and jumps and
//! presses the kit's moves in the air as gm-core's `resolve_step` applies them: the Leap in
//! the jump's next frame (and, in half the flights, again each time its cooldown has run),
//! Blink at half the flight's rise or at its top (or not at all); it tucks from the second air
//! frame and holds forward until it has stood for half a second. A kit flown also flies the
//! plain jump's press sets (no move, its Blink) for the kits of them it covers
//! (`kits::covers`). Four ways of leaving: running from 2 m back at full speed, and the held
//! flight's aimed one (from rest, the run and the Leap's forward set to all, 0.6 or 0.3 of the
//! most); and a fifth for a body that leaves without a rush, where the scan says: coming into
//! the jump at the cell at the speed hopping gives it (`hop_speed`). The frame is gm-core's
//! `crouch_step` and `keys_move` at 64 ticks a second, as the probe ticks its bodies; a kit
//! with a Dash or a Bull Rush is flown on `step_mover` itself, its abilities pressed by their
//! slots, its stamina and focus full (they are not the check's). A flight
//! is a way out when the body stands more than 2 m past the line, not in deep water; where it
//! crossed the line is kept beside where it stood. A gate's bar the body comes into throws
//! the flight out, as the flood bars it.
//!
//! The model is the tester's harness of TB-125 and TB-233 (kept outside the repository), on
//! the kits read from the content (`kits`).

use glam::Vec3;
use gm_core::build::Sheet;
use gm_core::movement::{MoveInput, MoveVars, categorize_position, nudge_position, yaw_vectors};
use gm_core::sim::{Company, Input, Mover, crouch_step, keys_move, step_mover};
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_core::vocab::{ApplyStatus, StackRule, Status, StatusTarget};
use gm_land::LandWorld;
use gm_land::regions::Zone;

use super::check::Bar;
use super::kits::{Family, Kit};

/// The flights' tick rate: the client's.
pub const RATE: u32 = 64;
/// The grid of the cells a flight leaves from (units): `STEP_U` near the line, `COARSE_U`
/// farther (`Scan`).
pub const STEP_U: f32 = 64.0;
pub const COARSE_U: f32 = 128.0;

/// What `land check` asks of the shut valley's flights on the mover: the content's kits, the
/// scan, and where to write every way out (`--ways`).
pub struct Asked<'a> {
    pub kits: &'a super::kits::Kits,
    pub scan: Scan,
    pub ways: Option<&'a std::path::Path>,
}

/// Where the flights leave from: the cells within `band_u` of the line inside it, one every
/// `STEP_U` within `fine_u` of the line and one every `COARSE_U` beyond.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scan {
    pub band_u: f32,
    pub fine_u: f32,
    /// Whether the hopped flights are flown (`hop_speed`).
    pub hop: bool,
    /// Every kit flown, none left out as covered (`land check --every-kit`).
    pub every_kit: bool,
}

impl Scan {
    /// The everyday scan (the orchestrator's decision, 2026-12-31): a cell every 2 m within
    /// 20 m of the line, every 4 m from 20 to 30 m. The 150 m scan finds the south-west corner
    /// besides, from two cells 88 m inside, and with the hopped launches a place beside the
    /// West Pass from a cell off the 4 m grid (docs/WORLD.md 16), so a change at the valley's
    /// edge runs it.
    pub const EVERYDAY: Scan = Scan {
        band_u: 960.0,
        fine_u: 640.0,
        hop: true,
        every_kit: false,
    };

    /// The long scan (`land check --band M`): a cell every 2 m within `m` metres.
    pub fn long(m: f64) -> Scan {
        let u = (m * 32.0) as f32;
        Scan {
            band_u: u,
            fine_u: u,
            hop: true,
            every_kit: false,
        }
    }

    /// The scan in words, with what it leaves out.
    pub fn words(&self) -> String {
        let (band, fine) = (self.band_u / 32.0, self.fine_u / 32.0);
        let grid = if fine >= band {
            format!("a cell every {:.0} m", STEP_U / 32.0)
        } else {
            format!(
                "a cell every {:.0} m to {fine:.0} m and every {:.0} m beyond",
                STEP_U / 32.0,
                COARSE_U / 32.0
            )
        };
        format!(
            "flown from within {band:.0} m inside the line ({grid}), from the cells the held \
             flood reaches; from farther in nothing is flown: the long scan is land check \
             --band M{}",
            if self.every_kit {
                "; every kit flown, none left out as covered (--every-kit)"
            } else {
                ""
            }
        )
    }
}
/// The ways of leaving: 0 runs from `BACK_U` back at full speed; a share is the held flight's
/// aimed one (`check::flown_out`), from rest; `HOP` (a body with `Body::hop`) comes into the
/// jump at the cell itself at the speed hopping gave it.
pub const AIMS: [f32; 4] = [0.0, 1.0, 0.6, 0.3];
pub const HOP: f32 = -1.0;
const AIMS_HOP: [f32; 5] = [0.0, 1.0, 0.6, 0.3, HOP];
/// How long a body hops before it comes to a flight (`hop_speed`; seconds): the flight's own
/// limit (the orchestrator's decision of 2026-12-31).
pub const HOP_SECONDS: u32 = SECONDS;
const BACK_U: f32 = 64.0;
/// The air frame from which the body tucks.
const TUCK: u32 = 2;
/// How long a flight may last before it is given up (seconds).
const SECONDS: u32 = 8;
/// Where a body is set: its feet a 32nd over the ground.
const SET: f32 = 24.031_25;
/// Out: past the line by more than half a body pressed against a wall on it (2 m).
pub const OUT_U: f32 = 64.0;
/// Deep water: its level over the ground by more than a waist (the flood's rule).
const WAIST_U: f32 = 30.0;
/// Stamina and focus set before each frame on `step_mover`, more than any press takes (its
/// regeneration brings them back to the sheet's pools after the frame).
const FULL_POOL: f32 = 1.0e9;

/// What a kit's flights press (`Body::of`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// The speed it runs at, the haste on it (units a second), and the haste.
    pub run: f32,
    pub haste: f32,
    /// The Leap: forward and up (units a second) and its cooldown (ticks).
    pub leap: Option<(f32, f32, u32)>,
    /// Blink: how far (units), and the air ticks it is pressed at (one of them a flight).
    pub blink: Option<(f32, [u32; 2])>,
    /// A Dash or a Bull Rush (a kit without a Leap): its speed and cooldown. A kit with one
    /// is flown on gm-core's `step_mover` itself, its moves pressed by their slots (`slots`:
    /// the Leap's, Blink's, the rush's), since the dash's frame is gm-core's alone.
    pub rush: Option<(f32, u32)>,
    pub slots: [u8; 3],
    /// The air tick the move it leaves with (the Leap, else the rush) is pressed again (its
    /// cooldown run), and then again at every cooldown after (`every`), or that once.
    pub again: u32,
    pub every: bool,
    /// The speed across the ground its hopped flights leave at (`hop_speed`), running into
    /// the jump from the cell itself; 0: none flown.
    pub hop: f32,
}

impl Body {
    /// The flights of a kit: its run; the Leap pressed in the jump's next frame (else the
    /// Dash or the Bull Rush), and again at each cooldown; Blink at half the rise and at the
    /// top (the first air ticks at or after them: 24 and 48 for the Leap, 11 and 22 for the
    /// plain jump).
    pub fn of(kit: &Kit) -> Body {
        Body::flying(kit, kit.family())
    }

    /// A kit's run and Blink with the plain jump's press sets (`Family::Plain`): what a kit
    /// flown flies besides its own for the kits of the plain jump it covers (`kits::covers`).
    pub fn plain(kit: &Kit) -> Body {
        Body::flying(kit, Family::Plain)
    }

    fn flying(kit: &Kit, family: Family) -> Body {
        let leap = kit.leap().filter(|_| family == Family::Leap);
        let rush = kit.rush_cooldown().filter(|_| family == Family::Rush);
        let g = MoveVars::QUAKE.gravity;
        let up = MoveVars::QUAKE.jump_velocity + leap.map_or(0.0, |l| l.1);
        let rise = up / g * RATE as f32;
        let first = leap.map(|l| l.2).or(rush.map(|r| r.1));
        Body {
            run: kit.run(),
            haste: kit.haste,
            leap,
            blink: kit
                .blink()
                .map(|(d, _)| (d, [(rise / 2.0).ceil() as u32, rise.ceil() as u32])),
            rush,
            slots: [
                if leap.is_some() {
                    kit.slot(true, false).unwrap_or(0)
                } else {
                    0
                },
                kit.slot(false, true).unwrap_or(0),
                if rush.is_some() {
                    kit.slot(false, false).unwrap_or(0)
                } else {
                    0
                },
            ],
            again: first.map_or(0, |c| 1 + c),
            every: true,
            hop: 0.0,
        }
    }

    /// Its press sets.
    pub fn family(&self) -> Family {
        if self.leap.is_some() {
            Family::Leap
        } else if self.rush.is_some() {
            Family::Rush
        } else {
            Family::Plain
        }
    }

    /// How many ways a flight presses Blink (none, or at one of its ticks) and the move it
    /// leaves with again (no, yes).
    pub fn variants(&self) -> (usize, usize) {
        (
            if self.blink.is_some() { 3 } else { 1 },
            if self.first().is_some() { 2 } else { 1 },
        )
    }

    /// Whether its flights are `o`'s: the same in all but the slots, which only a kit flown
    /// on `step_mover` (with a rush) presses by.
    fn flies_as(&self, o: &Body) -> bool {
        let bare = |b: &Body| Body {
            slots: if b.rush.is_some() { b.slots } else { [0; 3] },
            ..*b
        };
        bare(self) == bare(o)
    }

    /// The cooldown of the move it leaves with: the Leap's, else the rush's.
    fn first(&self) -> Option<u32> {
        self.leap.map(|l| l.2).or(self.rush.map(|r| r.1))
    }
}

/// A flight that ended standing past the valley's line.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub from: [f32; 2],
    pub yaw: f32,
    pub aim: f32,
    /// The air tick it blinked at (0: none), and whether it pressed the Leap again.
    pub blink: u32,
    pub again: bool,
    /// Its press sets (`Body::family`).
    pub family: Family,
    /// Where it last crossed the line outward (its origin, the first frame outside).
    pub crossed: Vec3,
    pub stood: Vec3,
    /// How far past the line it stands (units).
    pub past_u: f32,
    /// In deep water: no way out.
    pub deep: bool,
    /// Its speed up in the frame after the Leap: gm-core's jump and the Leap's up, more when
    /// a run up a slope lifted it.
    pub vz_leap: f32,
}

/// What a kit's flights found.
#[derive(Clone, Debug, Default)]
pub struct Flown {
    /// The cells left from, the flights flown and of them those that left the ground's
    /// first stand (a start in a solid, off the ground or in a bar is none).
    pub cells: usize,
    pub flights: usize,
    pub started: usize,
    /// Every flight that ended past the line by more than `OUT_U` (in deep water among them).
    pub ways: Vec<Way>,
}

/// The cells a flight leaves from (`reached`: the held flood's), with the way out: inside
/// the zone, on the scan's grid, within its band of the line; the unit direction to the
/// nearest point of the line.
pub fn launches(
    line: &Line,
    reached: impl Iterator<Item = (f32, f32)>,
    scan: Scan,
) -> Vec<([f32; 2], [f32; 2])> {
    let band = scan.band_u;
    let on = |v: f32, step: f32| {
        ((v / 32.0).round() as i64).rem_euclid((step / 32.0).round() as i64) == 0
    };
    let o: Vec<[f32; 2]> = line
        .zone
        .outline
        .iter()
        .map(|p| [p[0] as f32, p[1] as f32])
        .collect();
    let near: Vec<(f32, f32)> = reached
        .filter(|&(x, y)| on(x, STEP_U) && on(y, STEP_U) && line.distance(x, y) <= band + 1.0)
        .collect();
    super::probe::shared(&near, |&(x, y)| {
        let d = line.zone.distance(x, y);
        let kept = d <= f64::from(scan.fine_u) || (on(x, COARSE_U) && on(y, COARSE_U));
        (kept && line.zone.holds(x, y) && d <= f64::from(band)).then(|| ([x, y], outward(&o, x, y)))
    })
    .into_iter()
    .flatten()
    .collect()
}

/// The unit direction from a point to the nearest point of a closed outline.
fn outward(o: &[[f32; 2]], x: f32, y: f32) -> [f32; 2] {
    let n = o.len();
    let mut best = (f32::MAX, [0.0f32, 0.0]);
    for i in 0..n {
        let (a, b) = (o[i], o[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 {
            (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (px, py) = (a[0] + t * dx, a[1] + t * dy);
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        if d < best.0 {
            best = (d, [(px - x) / d.max(1e-3), (py - y) / d.max(1e-3)]);
        }
    }
    best.1
}

/// The valley's line for the flights: its segments by squares of `CELL_U`, for the distance
/// to it, so that a flight asks whether it is inside the zone (`Zone::holds`, every corner of
/// the outline) only when it may have crossed the line.
pub struct Line<'a> {
    pub zone: &'a Zone,
    segs: Vec<[f32; 4]>,
    x0: f32,
    y0: f32,
    nx: usize,
    ny: usize,
    buckets: Vec<Vec<u32>>,
}

const CELL_U: f32 = 1024.0;

impl<'a> Line<'a> {
    pub fn new(zone: &'a Zone) -> Line<'a> {
        let o = &zone.outline;
        let n = o.len();
        let segs: Vec<[f32; 4]> = (0..n)
            .map(|k| {
                let (a, b) = (o[k], o[(k + 1) % n]);
                [a[0] as f32, a[1] as f32, b[0] as f32, b[1] as f32]
            })
            .collect();
        let x0 = o.iter().map(|p| p[0]).min().unwrap_or(0) as f32 - CELL_U;
        let y0 = o.iter().map(|p| p[1]).min().unwrap_or(0) as f32 - CELL_U;
        let nx = ((o.iter().map(|p| p[0]).max().unwrap_or(0) as f32 + CELL_U - x0) / CELL_U)
            as usize
            + 1;
        let ny = ((o.iter().map(|p| p[1]).max().unwrap_or(0) as f32 + CELL_U - y0) / CELL_U)
            as usize
            + 1;
        let mut buckets = vec![Vec::new(); nx * ny];
        for (k, s) in segs.iter().enumerate() {
            let (i0, i1) = (
                ((s[0].min(s[2]) - x0) / CELL_U) as usize,
                ((s[0].max(s[2]) - x0) / CELL_U) as usize,
            );
            let (j0, j1) = (
                ((s[1].min(s[3]) - y0) / CELL_U) as usize,
                ((s[1].max(s[3]) - y0) / CELL_U) as usize,
            );
            for j in j0..=j1.min(ny - 1) {
                for i in i0..=i1.min(nx - 1) {
                    buckets[j * nx + i].push(k as u32);
                }
            }
        }
        Line {
            zone,
            segs,
            x0,
            y0,
            nx,
            ny,
            buckets,
        }
    }

    /// The distance from a point to the line (units, to within a 32nd): the squares round it
    /// ring by ring until the nearest segment found is nearer than the next ring.
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let ci = (((x - self.x0) / CELL_U).floor() as i64).clamp(0, self.nx as i64 - 1);
        let cj = (((y - self.y0) / CELL_U).floor() as i64).clamp(0, self.ny as i64 - 1);
        let mut best = f32::MAX;
        let rings = self.nx.max(self.ny) as i64;
        for r in 0..=rings {
            // A segment not yet looked at is nowhere nearer than the ring before this one.
            if best.sqrt() <= (r - 1).max(0) as f32 * CELL_U {
                break;
            }
            for j in (cj - r)..=(cj + r) {
                for i in (ci - r)..=(ci + r) {
                    if (j - cj).abs() != r && (i - ci).abs() != r {
                        continue;
                    }
                    if i < 0 || j < 0 || i >= self.nx as i64 || j >= self.ny as i64 {
                        continue;
                    }
                    for &k in &self.buckets[j as usize * self.nx + i as usize] {
                        let s = self.segs[k as usize];
                        let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
                        let l2 = dx * dx + dy * dy;
                        let t = if l2 > 0.0 {
                            (((x - s[0]) * dx + (y - s[1]) * dy) / l2).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let (qx, qy) = (s[0] + dx * t - x, s[1] + dy * t - y);
                        best = best.min(qx * qx + qy * qy);
                    }
                }
            }
        }
        best.sqrt()
    }
}

/// The world a flight is flown in and the valley it leaves.
pub struct Ground<'a> {
    pub world: &'a LandWorld,
    pub line: Line<'a>,
    pub bars: &'a [Bar],
}

/// A flight under way: the mover, the frame, the air frames, how long it has stood, what it
/// has pressed and what it may still press, and where it last crossed the line outward.
#[derive(Clone, Copy)]
struct Path {
    m: Mover,
    k: u32,
    /// The frame's tick for `step_mover` (cooldowns and statuses run by it).
    now: u32,
    jumped: bool,
    air: u32,
    stood_for: u32,
    /// The Blink tick pressed; else the first of the Blink ticks not yet passed.
    blinked: Option<u32>,
    blink_next: usize,
    /// Whether the move it leaves with is pressed again: undecided until its first tick.
    again: Option<bool>,
    inside: bool,
    crossed: Vec3,
    vz_leap: f32,
    /// Where the origin was in the last frame, and how far from the line.
    was: Vec3,
    was_d: f32,
}

/// How a flight ended: `None` when it never stood to leave or came into a bar.
#[derive(Clone, Copy)]
struct End {
    stood: Vec3,
    standing: bool,
    crossed: Vec3,
    vz_leap: f32,
}

/// Every flight of `body` from `cells` (`launches`), over the machine's threads; a kit with a
/// Dash or a Bull Rush on its `sheet` through `step_mover`.
pub fn fly(
    g: &Ground,
    cells: &[([f32; 2], [f32; 2])],
    body: &Body,
    sheet: Option<&Sheet>,
) -> Flown {
    let chunks: Vec<&[([f32; 2], [f32; 2])]> = cells.chunks(16).collect();
    let parts = super::probe::shared(&chunks, |chunk| {
        let mut f = Flown::default();
        for &(at, out) in *chunk {
            f.cells += 1;
            for h in 0..16 {
                let yaw = h as f32 * 22.5;
                let (dir, _) = yaw_vectors(yaw);
                if dir.x * out[0] + dir.y * out[1] < 0.3 {
                    continue;
                }
                let aims: &[f32] = if body.hop > 0.0 { &AIMS_HOP } else { &AIMS };
                for &aim in aims {
                    one(g, body, sheet, at, yaw, aim, &mut f);
                }
            }
        }
        f
    });
    let mut all = Flown::default();
    for p in parts {
        all.cells += p.cells;
        all.flights += p.flights;
        all.started += p.started;
        all.ways.extend(p.ways);
    }
    all
}

/// The ways out of the flights from one place in one heading (degrees) and one way of
/// leaving (`AIMS`), every press of the kit's (a test's look at one flight).
#[cfg_attr(not(test), allow(dead_code))]
pub fn ways_from(
    g: &Ground,
    body: &Body,
    sheet: Option<&Sheet>,
    at: [f32; 2],
    yaw: f32,
    aim: f32,
) -> Vec<Way> {
    let mut f = Flown::default();
    one(g, body, sheet, at, yaw, aim, &mut f);
    f.ways
}

/// The flights from one cell in one heading and one way of leaving, every press of the
/// kit's: one path, forked where a press is made or not (a flight that ends before a press's
/// tick is the same whether it would have pressed or not, and is counted for both).
fn one(
    g: &Ground,
    body: &Body,
    sheet: Option<&Sheet>,
    at: [f32; 2],
    yaw: f32,
    aim: f32,
    f: &mut Flown,
) {
    let (nb, na) = body.variants();
    f.flights += nb * na;
    let Some((start, run_ticks)) = start(g, body, sheet, at, yaw, aim) else {
        return;
    };
    f.started += nb * na;
    let blinks: Vec<u32> = body.blink.map_or(Vec::new(), |b| {
        let mut t = b.1.to_vec();
        t.dedup();
        t
    });
    let mut stack = vec![start];
    while let Some(p) = stack.pop() {
        let (p, end) = path(g, body, sheet, &blinks, yaw, aim, run_ticks, p, &mut stack);
        // The presses this path stands for: what it pressed, and what it would have pressed
        // after it ended.
        let blink_ticks: Vec<u32> = match p.blinked {
            Some(t) => vec![t],
            None => std::iter::once(0)
                .chain(blinks[p.blink_next..].iter().copied())
                .collect(),
        };
        let agains: Vec<bool> = match (body.first(), p.again) {
            (None, _) => vec![false],
            (Some(_), Some(a)) => vec![a],
            (Some(_), None) => vec![false, true],
        };
        let Some(end) = end else {
            // Into a bar: thrown out, as the flood bars it.
            f.started -= blink_ticks.len() * agains.len();
            continue;
        };
        if !end.standing {
            continue;
        }
        let q = end.stood;
        let past = if g.line.zone.holds(q.x, q.y) {
            -(g.line.zone.distance(q.x, q.y) as f32)
        } else {
            g.line.zone.distance(q.x, q.y) as f32
        };
        if past <= OUT_U {
            continue;
        }
        let deep = match (g.world.water_at(q.x, q.y), g.world.ground_at(q.x, q.y)) {
            (Some(w), Some(gr)) => w.level - gr.height > WAIST_U,
            _ => false,
        };
        for &blink in &blink_ticks {
            for &again in &agains {
                f.ways.push(Way {
                    from: at,
                    yaw,
                    aim,
                    blink,
                    again,
                    family: body.family(),
                    crossed: end.crossed,
                    stood: q,
                    past_u: past,
                    deep,
                    vz_leap: end.vz_leap,
                });
            }
        }
    }
}

/// The body set on the ground where a flight starts (2 m back of the cell for a running
/// one), on the highest ground under its box, at rest or already at full speed (a hopped one
/// on the cell at its hopped speed, jumping at once), the haste on it; and the frame it jumps
/// in. `None` where it stands in a solid or on no ground.
fn start(
    g: &Ground,
    body: &Body,
    sheet: Option<&Sheet>,
    at: [f32; 2],
    yaw: f32,
    aim: f32,
) -> Option<(Path, u32)> {
    let (dir, _) = yaw_vectors(yaw);
    let back = if aim == 0.0 { BACK_U } else { 0.0 };
    let s = [at[0] - dir.x * back, at[1] - dir.y * back];
    let mut h = f32::MIN;
    for j in 0..=8 {
        for i in 0..=8 {
            let gr = g
                .world
                .ground_at(s[0] - 16.0 + i as f32 * 4.0, s[1] - 16.0 + j as f32 * 4.0)?;
            h = h.max(gr.height);
        }
    }
    let o = Vec3::new(s[0], s[1], h + SET);
    if g.world.point_contents(Hull::Player, o) == Contents::Solid {
        return None;
    }
    let now = RATE;
    let mut m = match sheet {
        Some(sheet) => {
            let mut m = Mover::spawn(o, yaw, sheet);
            if body.haste > 0.0 {
                let ticks = SECONDS * 4 * RATE;
                let haste = ApplyStatus {
                    status: Status::Haste,
                    duration: ticks,
                    magnitude: body.haste,
                    max_stacks: 1,
                    stacking: StackRule::Refresh,
                    target: StatusTarget::Actor,
                    dispellable: false,
                };
                m.statuses.apply(&haste, ticks, now, 0, 1.0 / RATE as f32);
            }
            m
        }
        None => Mover::new(o, yaw),
    };
    categorize_position(g.world, &mut m.mv);
    if !m.mv.on_ground {
        return None;
    }
    if aim == 0.0 {
        m.mv.velocity = dir * body.run;
    } else if aim == HOP {
        m.mv.velocity = dir * body.hop;
    }
    let run_ticks = (back / body.run * RATE as f32).ceil() as u32;
    Some((
        Path {
            m,
            k: 0,
            now,
            jumped: false,
            air: 0,
            stood_for: 0,
            blinked: None,
            blink_next: 0,
            again: None,
            inside: true,
            crossed: o,
            vz_leap: 0.0,
            was: o,
            was_d: g.line.distance(o.x, o.y),
        },
        run_ticks,
    ))
}

/// A path flown to its end; where a press may be made or not, the path that makes it is
/// pushed on `stack` to be flown from that frame, and this one goes on without it.
#[allow(clippy::too_many_arguments)]
fn path(
    g: &Ground,
    body: &Body,
    sheet: Option<&Sheet>,
    blinks: &[u32],
    yaw: f32,
    aim: f32,
    run_ticks: u32,
    mut p: Path,
    stack: &mut Vec<Path>,
) -> (Path, Option<End>) {
    let dt = 1.0 / RATE as f32;
    let (dir, _) = yaw_vectors(yaw);
    let vars = MoveVars {
        max_speed: body.run,
        ..MoveVars::QUAKE
    };
    let last = run_ticks + SECONDS * RATE;
    let mut actions = Vec::new();
    while p.k < last {
        // A frame in the air: the presses of its air tick. (`jumped` changes only on the
        // ground, so a fork made here starts this same frame.)
        if p.jumped && !p.m.mv.on_ground {
            let a = p.air + 1;
            if body.first().is_some() && p.again.is_none() && a == body.again {
                let mut c = p;
                c.again = Some(true);
                stack.push(c);
                p.again = Some(false);
            }
            if p.blinked.is_none() && p.blink_next < blinks.len() && a == blinks[p.blink_next] {
                let mut c = p;
                c.blinked = Some(a);
                stack.push(c);
                p.blink_next += 1;
            }
        }
        let jump = p.k >= run_ticks && !p.jumped;
        if jump && p.m.mv.on_ground {
            p.jumped = true;
        }
        // What this frame presses: the move it leaves with in the jump's next frame, that
        // move again when its cooldown has run, Blink at its tick.
        let (mut first, mut blink) = (false, false);
        if p.jumped && !p.m.mv.on_ground {
            p.air += 1;
            let a = p.air;
            first = a == 1
                || (p.again == Some(true)
                    && body.first().is_some_and(|cd| {
                        a == body.again
                            || (body.every
                                && cd > 0
                                && a > body.again
                                && (a - body.again).is_multiple_of(cd))
                    }));
            blink = p.blinked == Some(a);
        }
        let crouch = p.jumped && p.air >= TUCK && !p.m.mv.on_ground;
        let before = p.m;
        match sheet {
            None => {
                // The moves as gm-core's `resolve_step` applies them (`MoveKind::Leap` adds
                // its speed along the keys' way, here the facing; `MoveKind::Blink` sweeps the
                // hull along the facing, never through the world, and stops the body).
                if first {
                    let (f, u) = body.leap.map_or((0.0, 0.0), |l| (l.0, l.1));
                    if p.air == 1 && aim > 0.0 {
                        p.m.mv.velocity = dir * (aim * (body.run + f))
                            + Vec3::new(0.0, 0.0, p.m.mv.velocity.z + u);
                    } else if body.leap.is_some() {
                        p.m.mv.velocity += dir * f + Vec3::new(0.0, 0.0, u);
                    }
                    p.m.mv.on_ground = false;
                }
                if blink && let Some((d, _)) = body.blink {
                    let s = p.m.mv.origin;
                    let tr = g.world.trace(p.m.mv.hull, s, s + dir * d);
                    if !tr.start_solid && !tr.all_solid {
                        p.m.mv.origin = nudge_position(g.world, p.m.mv.hull, tr.end);
                    }
                    p.m.mv.velocity = Vec3::ZERO;
                }
                p.m.yaw = yaw;
                let jumps = jump && !p.m.mv.jump_held && p.m.dash.is_none();
                crouch_step(g.world, &mut p.m, crouch, jumps, dt);
                let scale = if p.m.crouched { 0.5 } else { 1.0 };
                let input = MoveInput {
                    yaw,
                    forward: if aim > 0.0 { 0.0 } else { scale },
                    side: 0.0,
                    jump,
                };
                keys_move(g.world, &vars, &mut p.m.mv, &input, dt);
            }
            Some(sheet) => {
                // gm-core's whole frame: the kit's own abilities pressed by their slots (a
                // press the mover refuses is refused); the aimed flight's speed set before
                // the frame that leaves.
                if first && p.air == 1 && aim > 0.0 {
                    let f = body.leap.map_or(0.0, |l| l.0);
                    let v = dir * (aim * (body.run + f) - f);
                    (p.m.mv.velocity.x, p.m.mv.velocity.y) = (v.x, v.y);
                }
                let ability = if first {
                    if body.leap.is_some() {
                        body.slots[0]
                    } else {
                        body.slots[2]
                    }
                } else if blink {
                    body.slots[1]
                } else {
                    0
                };
                let mut buttons = 0;
                if jump {
                    buttons |= gm_core::sim::buttons::JUMP;
                }
                if crouch {
                    buttons |= gm_core::sim::buttons::CROUCH;
                }
                let input = Input {
                    buttons,
                    yaw,
                    forward: if aim > 0.0 { 0.0 } else { 1.0 },
                    ability,
                    ..Input::default()
                };
                // Stamina and focus are not the check's (docs/WORLD.md 16: a body may come to
                // the line rested and fed): the pools are full for every press, as the flights
                // on `keys_move` take them.
                (p.m.stamina, p.m.focus) = (FULL_POOL, FULL_POOL);
                actions.clear();
                step_mover(
                    g.world,
                    sheet,
                    &mut p.m,
                    &input,
                    p.now,
                    dt,
                    Company::NONE,
                    &mut actions,
                );
                p.now += 1;
            }
        }
        if p.jumped && p.air == 1 {
            p.vz_leap = p.m.mv.velocity.z;
        }
        let o = p.m.mv.origin;
        if g.bars.iter().any(|b| b.bars(o.x, o.y, o.z)) {
            return (p, None);
        }
        // Inside the zone as before unless the frame's move may have crossed the line.
        let d = g.line.distance(o.x, o.y);
        let moved = (o - p.was).truncate().length();
        let inside = if p.was_d + d > moved + 1.0 {
            p.inside
        } else {
            g.line.zone.holds(o.x, o.y)
        };
        if p.inside && !inside {
            p.crossed = o;
        }
        (p.inside, p.was, p.was_d) = (inside, o, d);
        p.k += 1;
        if p.jumped && p.air > 0 && p.m.mv.on_ground {
            p.stood_for += 1;
            if p.stood_for >= RATE / 2 {
                break;
            }
        } else {
            p.stood_for = 0;
        }
        // Held still in the air (on a face) with nothing more to press: every frame after is
        // this one, to the end. With only the move again to come, the frames up to it are.
        if sheet.is_none() && p.jumped && !p.m.mv.on_ground && p.m == before {
            let blinks_left = p.blinked.is_none() && p.blink_next < blinks.len();
            if !blinks_left
                && p.again != Some(true)
                && !(body.first().is_some() && p.again.is_none())
            {
                p.k = last;
                break;
            }
            if !blinks_left
                && p.again == Some(true)
                && let Some(cd) = body.first()
                && cd > 0
                && body.every
                && p.air >= body.again
            {
                // The next press: the first air tick after this one that it falls on.
                let next = p.air + 1 + (cd - 1 - (p.air - body.again) % cd);
                let skip = (next - 1 - p.air).min(last.saturating_sub(p.k));
                p.air += skip;
                p.k += skip;
            }
        }
    }
    let standing = p.m.mv.on_ground && p.stood_for >= RATE / 2;
    let end = End {
        stood: p.m.mv.origin,
        standing,
        crossed: p.crossed,
        vz_leap: p.vz_leap,
    };
    (p, Some(end))
}

/// Whether a way out on the mover that crosses the line within the held flights' reach of
/// where it leaves is a fault (TB-233, the orchestrator's decision of 2026-12-31: what is a
/// fault does not change in that card): until a card turns it, it is said, in a line that
/// names this switch.
pub const MOVER_FAULTS: bool = false;

/// A body a kit flown flies (its own press sets, or the plain jump's for the kits it covers),
/// and the set of flights it is counted from: its own, or a set as fast with the same presses
/// and a Blink, counting only the flights that do not blink.
struct Flying<'a> {
    kit: &'a Kit,
    with: &'static str,
    /// The kit's number in the report (from 1).
    n: usize,
    body: Body,
    sheet: Option<&'a Sheet>,
    set: usize,
    no_blink: bool,
}

/// The highest speed across the ground (units a second) a body that runs at `run` carries
/// into a jump after hopping in circles for `seconds` on level ground, on gm-core's own frame
/// (`keys_move`, in a world that holds to the ground as a land's does): from a run, it jumps
/// whenever it stands and, every frame, turns to the facing of 72 round its heading that
/// leaves it fastest (in the air, square to its way: QuakeWorld's air wish cap gives speed
/// along a facing apart from the way it goes). Measured, not written in the tool: a change of
/// the mover moves it (TB-233, the tester's 356 to 537 u/s in 8 s; card TB-241 asks whether a
/// body should gain speed so).
pub fn hop_speed(run: f32, seconds: u32) -> f32 {
    struct Level(gm_core::collide::BoxWorld);
    impl CollisionWorld for Level {
        fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> gm_core::trace::Trace {
            self.0.trace(hull, start, end)
        }
        fn slide_steps_off(&self) -> bool {
            true
        }
    }
    let world = Level(gm_core::collide::BoxWorld::floor());
    let vars = MoveVars {
        max_speed: run,
        ..MoveVars::QUAKE
    };
    let dt = 1.0 / RATE as f32;
    let mut st = gm_core::movement::PlayerState::new(Vec3::new(0.0, 0.0, SET));
    categorize_position(&world, &mut st);
    st.velocity = Vec3::new(run, 0.0, 0.0);
    let mut best = run;
    for _ in 0..seconds * RATE {
        let v = st.velocity.truncate();
        if st.on_ground {
            best = best.max(v.length());
        }
        let heading = v.y.atan2(v.x).to_degrees();
        let jump = st.on_ground;
        let mut pick: Option<(f32, gm_core::movement::PlayerState)> = None;
        for k in 0..72 {
            let mut s = st;
            let input = MoveInput {
                yaw: heading + k as f32 * 5.0,
                forward: 1.0,
                side: 0.0,
                jump,
            };
            keys_move(&world, &vars, &mut s, &input, dt);
            let speed = s.velocity.truncate().length();
            if pick.is_none_or(|p| speed > p.0) {
                pick = Some((speed, s));
            }
        }
        if let Some((_, s)) = pick {
            st = s;
        }
        // The floor is level: where on it the body hops does not matter.
        if st.origin.truncate().length() > 2048.0 {
            (st.origin.x, st.origin.y) = (0.0, 0.0);
        }
    }
    best
}

/// What the shut valley's flights on the mover say: the lines of the report, and the ways
/// out that cross within the held reach (`MOVER_FAULTS`).
#[derive(Debug, Default)]
pub struct Said {
    pub lines: Vec<String>,
    pub held: Vec<String>,
    /// Every way out of every kit flown, a row a flight.
    pub csv: String,
}

/// How many places of 64 m.
fn places(points: impl Iterator<Item = [f32; 2]>) -> usize {
    let mut by: Vec<(i64, i64)> = points
        .map(|p| {
            (
                (p[0] / 2048.0).floor() as i64,
                (p[1] / 2048.0).floor() as i64,
            )
        })
        .collect();
    by.sort_unstable();
    by.dedup();
    by.len()
}

/// Places of 64 m in words, by count.
fn squares(points: impl Iterator<Item = [f32; 2]>) -> String {
    let mut by: std::collections::BTreeMap<(i64, i64), usize> = std::collections::BTreeMap::new();
    for p in points {
        *by.entry((
            (p[0] / 2048.0).floor() as i64,
            (p[1] / 2048.0).floor() as i64,
        ))
        .or_default() += 1;
    }
    by.iter()
        .map(|((x, y), n)| format!("({}, {} m) {n}", x * 64 + 32, y * 64 + 32))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The shut valley's flights on the mover (TB-233): the kits of the content that the check
/// flies (the strongest one character holds alone, and with an ally's haste: `kits::front`),
/// each with its own press sets and the plain jump's when it covers a kit of them, hopped as
/// well where the scan says (`hop_speed`, for every body that leaves without a rush, which
/// sets its own speed); each kit's flights from `reached` (the held flood's cells), and its ways
/// out by where they cross the line and where they stand. A way out that crosses within
/// `reach_u` of where it leaves (the held flights' reach) would be a fault under
/// `MOVER_FAULTS`.
pub fn shut_on_mover(
    g: &Ground,
    reached: impl Iterator<Item = (f32, f32)>,
    kits: &super::kits::Kits,
    reach_u: f32,
    scan: Scan,
) -> Said {
    let t0 = std::time::Instant::now();
    let mut said = Said::default();
    let cover = !scan.every_kit;
    let (alone, left_alone) = super::kits::front(&kits.all, cover);
    let hasted = super::kits::hasted(kits);
    let (ally, left_ally) = super::kits::front(&hasted, cover);
    let cells = launches(&g.line, reached, scan);
    // The hopped speed of each run flown hopped, measured once.
    let mut hops: Vec<(f32, f32)> = Vec::new();
    let mut flying: Vec<Flying> = Vec::new();
    type List<'k> = (&'k [Kit], &'k [(Kit, usize)], &'static str);
    let lists: [List; 2] = [
        (&alone, &left_alone, "alone"),
        (&ally, &left_ally, "with an ally"),
    ];
    let mut n = 0;
    for (list, left, with) in lists {
        for (i, kit) in list.iter().enumerate() {
            n += 1;
            let mut bodies = vec![Body::of(kit)];
            if super::kits::flies_plain(list, left, i) {
                bodies.push(Body::plain(kit));
            }
            for mut body in bodies {
                if scan.hop && body.rush.is_none() {
                    body.hop = match hops.iter().find(|h| h.0 == body.run) {
                        Some(h) => h.1,
                        None => {
                            let h = hop_speed(body.run, HOP_SECONDS);
                            hops.push((body.run, h));
                            h
                        }
                    };
                }
                flying.push(Flying {
                    kit,
                    with,
                    n,
                    sheet: body.rush.is_some().then_some(&kit.sheet),
                    body,
                    set: 0,
                    no_blink: false,
                });
            }
        }
    }
    // The sets of flights: the bodies with a Blink first, so that one without flies with
    // theirs where it can.
    let mut order: Vec<usize> = (0..flying.len()).collect();
    order.sort_by_key(|&i| flying[i].body.blink.is_none());
    let mut sets: Vec<Body> = Vec::new();
    let mut sheets: Vec<Option<&Sheet>> = Vec::new();
    for i in order {
        let b = flying[i].body;
        let (set, no_blink) = if let Some(k) = sets.iter().position(|s| s.flies_as(&b)) {
            (k, false)
        } else if let Some(k) = sets.iter().position(|s| {
            b.blink.is_none() && s.blink.is_some() && Body { blink: None, ..*s }.flies_as(&b)
        }) {
            (k, true)
        } else {
            sets.push(b);
            sheets.push(flying[i].sheet);
            (sets.len() - 1, false)
        };
        (flying[i].set, flying[i].no_blink) = (set, no_blink);
    }
    let mut times = Vec::new();
    let results: Vec<Flown> = sets
        .iter()
        .zip(&sheets)
        .map(|(b, s)| {
            let t = std::time::Instant::now();
            let f = fly(g, &cells, b, *s);
            times.push(format!("{:.1}", t.elapsed().as_secs_f64()));
            f
        })
        .collect();
    said.csv = "kit,from_x,from_y,yaw,aim,blink,again,crossed_x,crossed_y,stood_x,stood_y,\
                stood_z,past_m,crossed_from_m,vz_leap,family\n"
        .to_string();
    // The kits left out, by the kit flown that flies their flights.
    let mut left_by: Vec<Vec<String>> = vec![Vec::new(); n];
    for (k, j) in &left_alone {
        left_by[*j].push(k.who.clone());
    }
    for (k, j) in &left_ally {
        left_by[alone.len() + *j].push(k.who.clone());
    }
    said.lines.push(format!(
        "the valley shut on gm-core's mover (TB-233): {} characters of the content read, {} \
         different kits; flown: {} alone and {} with an ally's haste ({}), as {} sets of \
         flights from {} cells, {}; {}; in {:.1} s (the sets {} s); kits not flown ({} alone, {} with an \
         ally), each run no faster than one flown that flies all its press sets: {}",
        kits.characters,
        kits.all.len(),
        alone.len(),
        ally.len(),
        kits.ally
            .as_ref()
            .map_or("none".to_string(), |(h, k)| format!("{k} {h:.2}")),
        sets.len(),
        cells.len(),
        scan.words(),
        if hops.is_empty() {
            "no hopped flights: they are the long scan's (land check --band M)".to_string()
        } else {
            format!(
                "hopped flights for every kit flown that leaves without a rush: a body hopping \
                 in circles on level ground for {HOP_SECONDS} s on gm-core's mover comes into \
                 a jump at {}",
                hops.iter()
                    .map(|h| format!("{:.1} u/s from a run of {:.1}", h.1, h.0))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
        t0.elapsed().as_secs_f64(),
        times.join(", "),
        left_alone.len(),
        left_ally.len(),
        left_by
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.is_empty())
            .map(|(j, l)| format!("in kit {}: {}", j + 1, l.join(", ")))
            .collect::<Vec<_>>()
            .join("; ")
    ));
    for kn in 1..=n {
        let mine: Vec<&Flying> = flying.iter().filter(|f| f.n == kn).collect();
        let Some(first) = mine.first() else {
            continue;
        };
        let (kit, with) = (first.kit, first.with);
        let (mut flights, mut started) = (0, 0);
        let mut out: Vec<&Way> = Vec::new();
        let mut deep = 0;
        let mut by = Vec::new();
        for f in &mine {
            let r = &results[f.set];
            let (nb, na) = sets[f.set].variants();
            let per = if f.no_blink { na } else { nb * na };
            flights += r.flights / (nb * na) * per;
            started += r.started / (nb * na) * per;
            let ways: Vec<&Way> = r
                .ways
                .iter()
                .filter(|w| !f.no_blink || w.blink == 0)
                .collect();
            deep += ways.iter().filter(|w| w.deep).count();
            let o: Vec<&Way> = ways.into_iter().filter(|w| !w.deep).collect();
            let blinks: Vec<u32> = std::iter::once(0)
                .chain(
                    f.body
                        .blink
                        .filter(|_| !f.no_blink)
                        .map_or(Vec::new(), |b| b.1.to_vec()),
                )
                .collect();
            let mut part = String::new();
            for &bl in &blinks {
                let count = |again: bool| {
                    o.iter()
                        .filter(|w| w.blink == bl && w.again == again)
                        .count()
                };
                part += &format!(
                    "{}{}: {}{}",
                    if part.is_empty() { "" } else { ", " },
                    if bl == 0 {
                        "no Blink".to_string()
                    } else {
                        format!("Blink at air tick {bl}")
                    },
                    count(false),
                    if f.body.variants().1 == 2 {
                        format!(" (and {} more pressing it again)", count(true))
                    } else {
                        String::new()
                    }
                );
            }
            by.push(format!(
                "{} press sets{}: {part}{}",
                f.body.family().name(),
                if f.body.family() == kit.family() {
                    ""
                } else {
                    " (for the kits it covers)"
                },
                if f.body.hop > 0.0 {
                    format!(
                        "; of them hopped (in at {:.1} u/s): {}",
                        f.body.hop,
                        o.iter().filter(|w| w.aim == HOP).count()
                    )
                } else {
                    String::new()
                }
            ));
            out.extend(o);
        }
        for w in &out {
            said.csv += &format!(
                "{}{},{:.0},{:.0},{},{},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.1},{:.1},{:.0},{}\n",
                if with == "alone" { "alone" } else { "ally" },
                kn,
                w.from[0],
                w.from[1],
                w.yaw,
                w.aim,
                w.blink,
                u8::from(w.again),
                w.crossed.x,
                w.crossed.y,
                w.stood.x,
                w.stood.y,
                w.stood.z,
                w.past_u / 32.0,
                (w.crossed.x - w.from[0]).hypot(w.crossed.y - w.from[1]) / 32.0,
                w.vz_leap,
                w.family.name()
            );
        }
        let near: Vec<&Way> = out
            .iter()
            .copied()
            .filter(|w| (w.crossed.x - w.from[0]).hypot(w.crossed.y - w.from[1]) <= reach_u)
            .collect();
        let far = out.iter().map(|w| w.past_u).fold(0.0f32, f32::max);
        let lift = out.iter().map(|w| w.vz_leap).fold(0.0f32, f32::max);
        said.lines.push(format!(
            "the valley shut on gm-core's mover, kit {kn} ({with}): {} and {} characters more \
             ({}): {flights} flights ({started} started), {} end standing more than 2 m past \
             the line ({deep} more in deep water), the farthest {:.1} m past, rising at up to \
             {lift:.0} u/s in the frame after the jump (more than the jump and the Leap give \
             where a run up a slope lifted it); {}; by where they cross the line, in {} places \
             of 64 m: {}; by where they stand: {}; {} of them cross within {:.1} m of where \
             they leave",
            kit.who,
            kit.holders - 1,
            kit.words(),
            out.len(),
            far / 32.0,
            by.join("; "),
            places(out.iter().map(|w| [w.crossed.x, w.crossed.y])),
            squares(out.iter().map(|w| [w.crossed.x, w.crossed.y])),
            squares(out.iter().map(|w| [w.stood.x, w.stood.y])),
            near.len(),
            reach_u / 32.0,
        ));
        if !near.is_empty() {
            said.held.push(format!(
                "the valley shut on gm-core's mover, {with}: {} ways out with both gates shut \
                 cross the line within {:.1} m of where they leave ({}), in places of 64 m: {}",
                near.len(),
                reach_u / 32.0,
                kit.who,
                squares(near.iter().map(|w| [w.crossed.x, w.crossed.y]))
            ));
        }
    }
    for k in alone
        .iter()
        .chain(&ally)
        .filter(|k| !k.unpressed.is_empty())
    {
        said.lines.push(format!(
            "the valley shut on gm-core's mover: NOT FLOWN: {} moves a body with {}, which is \
             no active and which the flights do not press",
            k.who,
            k.unpressed.join(", ")
        ));
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_land::regions::Zone;
    use gm_land::{Ground as Tiles, LandWorld, Tile};

    /// A small land: level ground cut by a ditch 6 m deep with faces too steep to be floors
    /// (x = 1280 to 1664), the valley's line on its far face at x = 1600: a Leap flies over
    /// it, a plain jump crosses it only with Blink.
    fn land() -> (LandWorld, Zone) {
        let h = |x: i64, _: i64| {
            if (1408..=1536).contains(&x) {
                -4 * 200
            } else {
                0
            }
        };
        let tiles = (-1..=0)
            .flat_map(|x| (-1..=0).map(move |y| [x, y]))
            .map(|at| Tile::from_fn(at, 4096, 128, h).unwrap())
            .collect();
        let world = LandWorld::new(Tiles::new(tiles).unwrap(), Vec::new()).unwrap();
        let zone = Zone {
            key: "valley".to_string(),
            outline: vec![[-3000, -3000], [1600, -3000], [1600, 3000], [-3000, 3000]],
            air: Vec::new(),
        };
        (world, zone)
    }

    /// A flight: cell, heading and way of leaving (tenths), Blink tick, again.
    type Key = (i64, i64, i64, i64, u32, bool);

    /// The ways out of a body's flights from three cells in three headings, every way of
    /// leaving and every press, by (cell, heading, way of leaving, Blink, again).
    fn flown(g: &Ground, body: &Body, sheet: Option<&Sheet>) -> Vec<(Key, Vec3)> {
        let mut ways = Vec::new();
        for x in [1088.0, 1152.0, 1216.0] {
            for yaw in [-22.5, 0.0, 22.5] {
                for &aim in &AIMS_HOP {
                    for w in ways_from(g, body, sheet, [x, 0.0], yaw, aim) {
                        let key = (
                            x as i64,
                            0,
                            (yaw * 10.0) as i64,
                            (aim * 10.0) as i64,
                            w.blink,
                            w.again,
                        );
                        ways.push((key, w.stood));
                    }
                }
            }
        }
        ways.sort_by_key(|w| w.0);
        ways
    }

    /// TB-233 after the tester's read: the Leap kits fly on `keys_move` with the moves as
    /// gm-core's `resolve_step` applies them, copied here (`path`); the same flights on
    /// gm-core's whole frame, `step_mover`, with the kit's own sheet pressing its abilities,
    /// find the same ways out and stand where they do, so a change of the mover's moves
    /// turns this red. The Huntress with a staff of air (Leap and Blink) alone, hasted by an
    /// ally, and with the plain jump's press sets; hopped too.
    #[test]
    fn the_flights_copy_of_the_mover_s_moves_flies_as_step_mover_does() {
        let (world, zone) = land();
        let g = Ground {
            world: &world,
            line: Line::new(&zone),
            bars: &[],
        };
        let content = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
        let kits = super::super::kits::read(&content).unwrap();
        let huntress = kits
            .all
            .iter()
            .find(|k| k.leap().is_some() && k.blink().is_some() && k.haste == 0.0)
            .expect("the Huntress with a staff of air");
        let hasted = super::super::kits::hasted(&kits);
        let ally = hasted.iter().find(|k| k.who == huntress.who).unwrap();
        let mut found = 0;
        for (kit, mut body) in [
            (huntress, Body::of(huntress)),
            (ally, Body::of(ally)),
            (huntress, Body::plain(huntress)),
        ] {
            body.hop = body.run * 1.4;
            let copy = flown(&g, &body, None);
            let mover = flown(&g, &body, Some(&kit.sheet));
            let keys = |w: &[(_, Vec3)]| w.iter().map(|w| w.0).collect::<Vec<_>>();
            assert_eq!(keys(&copy), keys(&mover), "{:?}", body.family());
            for (a, b) in copy.iter().zip(&mover) {
                assert!(
                    (a.1 - b.1).length() <= 1.0,
                    "{:?}: {:?} and {:?}",
                    a.0,
                    a.1,
                    b.1
                );
            }
            println!(
                "{:?} at {:.1} u/s: {} ways out both ways",
                body.family(),
                body.run,
                copy.len()
            );
            found += copy.len();
        }
        assert!(found > 0, "the far side is reached");
    }

    /// TB-233: a body hopping in circles on level ground gains speed on gm-core's mover, up
    /// to where the friction of each landing's frame takes back what the air gave (the
    /// tester's turn square to the way: 451 u/s after 2 s, 537 after 8 s, from 356; the
    /// check's turn, the fastest of 72 each frame, is there within 2 s); the check measures
    /// it rather than writing it down.
    #[test]
    fn a_body_hopping_gains_speed_on_the_mover() {
        let (two, eight) = (hop_speed(356.0, 2), hop_speed(356.0, 8));
        println!("hopping from 356 u/s: {two:.1} after 2 s, {eight:.1} after 8 s");
        assert!(two > 451.0 && eight >= two && eight > 537.0);
        assert!(
            hop_speed(498.4, 8) > 566.0,
            "hasted: the tester's 566 after 4 s"
        );
    }
}
