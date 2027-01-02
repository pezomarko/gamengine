//! The air of a place (SOUND.md 3.3 and 4, since 2026-12-25; the composer's AIR.md 9): on the
//! frame, the kinds of air where the listener stands made into one bed and moved by the gust,
//! and the things that sound from where they stand (a fire, a forge, and since 2026-12-27 a
//! place's `gm_sound`: a fall, a mill's wheel, a bell, running water along its banks); in the
//! mixer, sixteen
//! air voices of its own that play the loops, beside its 32 voices and never taken by a cue.
//! The things' one-shots are cues of the 32 that yield. In a browser the voices are
//! `air_web.rs`'s; what the frame tells them is the same.
//!
//! Nothing here is on the wire: the place is the map's (its word, `gm_ambience`, or its
//! name), the gust is the client's clock, the things are the map's flames, forges and
//! `gm_sound`s (a land's include its running water), and a bell rings by the world's clock.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use glam::Vec3;
use gm_model::sound::air::{
    self as table, AREA_BAND, BED, CUE_RESERVE, CUES_A_FRAME, FIRE_SIZE, KIND, RAMP_SECS, SLOTS,
    Shots, Thing, UNITS_PER_M,
};

use super::Listener;
use super::mixer::Command;
use super::synth::{Cue, RATE};

/// What the frame tells an air voice (SOUND.md 4): the loop it plays (`None`: its gains go to
/// nothing, and a voice at nothing is empty), its pitch (0.25 to 4), its gain in each ear, and
/// where in the loop (0 to 1) a patch it did not hold begins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub slot: u8,
    pub patch: Option<Cue>,
    pub pitch: f32,
    pub left: f32,
    pub right: f32,
    pub phase: f32,
}

/// A held sample back to the float it stands for (the mixer's `UNSTEP`).
const UNSTEP: f32 = 1.0 / 32_767.0;

/// One air voice of the mixer: a loop, a cursor, and its pitch and two gains, each moving in a
/// straight line to what it was last told. The cursor is a double, as the music's voices'
/// (MUSIC.md 5.1) and a browser's: a loop is tens of thousands of samples long, and past
/// 32,768 a single holds a 256th of a sample, which rounded every step and put a loop up to
/// 6 cents off its pitch at 48,000 Hz (review RV3's F7).
#[derive(Clone, Copy)]
struct Voice {
    patch: Option<Cue>,
    cursor: f64,
    /// Pitch, left, right: where they are, where they go, their step a sample, and how many
    /// samples are left of the line.
    now: [f32; 3],
    to: [f32; 3],
    step: [f32; 3],
    left: u32,
}

const EMPTY: Voice = Voice {
    patch: None,
    cursor: 0.0,
    now: [1.0, 0.0, 0.0],
    to: [1.0, 0.0, 0.0],
    step: [0.0; 3],
    left: 0,
};

impl Voice {
    fn aim(&mut self, to: [f32; 3], ramp: u32) {
        self.to = to;
        for ((step, to), now) in self.step.iter_mut().zip(to).zip(self.now) {
            *step = (to - now) / ramp as f32;
        }
        self.left = ramp;
    }
}

/// The mixer's air voices (SOUND.md 4): a fixed array, nothing allocated.
pub struct Voices {
    slots: [Voice; SLOTS],
    /// The line's length in output samples (0.1 s).
    ramp: u32,
    /// A sample of 22,050 Hz is this many output samples; a patch of a lower rate steps as
    /// many times slower.
    step: f64,
}

impl Voices {
    pub fn new(out_rate: u32) -> Voices {
        Voices {
            slots: [EMPTY; SLOTS],
            ramp: ((RAMP_SECS * out_rate as f32).round() as u32).max(1),
            step: f64::from(RATE) / f64::from(out_rate),
        }
    }

    /// A slot told (AIR.md 9.1): a patch it does not hold is put there at its phase, its gains
    /// at nothing and its pitch at once; then each value moves to what was told.
    pub fn apply(&mut self, t: Told, patches: &[Vec<i16>]) {
        let ramp = self.ramp;
        let Some(v) = self.slots.get_mut(usize::from(t.slot)) else {
            return;
        };
        let pitch = t.pitch.clamp(0.25, 4.0);
        match t.patch {
            Some(p) if p.is_loop() && patches.get(p as usize).is_some_and(|s| s.len() > 1) => {
                if v.patch != Some(p) {
                    let n = patches[p as usize].len() as f32;
                    *v = Voice {
                        patch: Some(p),
                        cursor: f64::from((t.phase.clamp(0.0, 1.0) * n).min(n - 1.0)),
                        now: [pitch, 0.0, 0.0],
                        ..EMPTY
                    };
                }
                v.aim([pitch, t.left.max(0.0), t.right.max(0.0)], ramp);
            }
            _ if v.patch.is_some() => {
                let pitch = v.now[0];
                v.aim([pitch, 0.0, 0.0], ramp);
            }
            _ => {}
        }
    }

    /// A zone left: every air voice out over `ramp` samples (the mixer's `STOP_SECS`), then
    /// empty.
    pub fn quiet(&mut self, ramp: u32) {
        for v in self.slots.iter_mut().filter(|v| v.patch.is_some()) {
            let pitch = v.now[0];
            v.aim([pitch, 0.0, 0.0], ramp.max(1));
        }
    }

    /// Add the air into interleaved stereo `out`, a voice at a time.
    pub fn render(&mut self, patches: &[Vec<i16>], out: &mut [f32]) {
        for v in self.slots.iter_mut() {
            let Some(cue) = v.patch else { continue };
            let p = &patches[cue as usize];
            let n = p.len();
            let base = self.step / f64::from(cue.patch().div);
            for frame in out.chunks_exact_mut(2) {
                if v.left > 0 {
                    v.left -= 1;
                    if v.left == 0 {
                        v.now = v.to;
                    } else {
                        for (now, step) in v.now.iter_mut().zip(v.step) {
                            *now += step;
                        }
                    }
                }
                let i = (v.cursor as usize).min(n - 1);
                let j = if i + 1 == n { 0 } else { i + 1 };
                let frac = (v.cursor - i as f64) as f32;
                let s = (f32::from(p[i]) * (1.0 - frac) + f32::from(p[j]) * frac) * UNSTEP;
                frame[0] += s * v.now[1];
                frame[1] += s * v.now[2];
                v.cursor += base * f64::from(v.now[0]);
                if v.cursor >= n as f64 {
                    v.cursor -= n as f64;
                }
            }
            if v.left == 0 && v.to[1] <= 0.0 && v.to[2] <= 0.0 {
                *v = EMPTY;
            }
        }
    }

    /// The voices that hold a loop now.
    pub fn sounding(&self) -> usize {
        self.slots.iter().filter(|v| v.patch.is_some()).count()
    }
}

/// The mixer's free voices of its 32 after its last block: an air one-shot starts only while
/// eight are free (natively; a browser counts its free chains).
static FREE: AtomicU32 = AtomicU32::new(32);

/// The mixer says how many of its voices are free (each block).
pub fn note_free(n: usize) {
    FREE.store(n as u32, Ordering::Relaxed);
}

/// What the report says of the air.
struct Counts {
    cues: AtomicU32,
    held_back: AtomicU32,
    most: AtomicU32,
}

static HEARD: Counts = Counts {
    cues: AtomicU32::new(0),
    held_back: AtomicU32::new(0),
    most: AtomicU32::new(0),
};

/// The report's air: one-shots started, those not started for want of free voices, the most
/// air voices the frame used at once.
pub fn report() -> String {
    let n = |c: &AtomicU32| c.load(Ordering::Relaxed);
    format!(
        " air_cues={} air_held_back={} air_voices_most={}",
        n(&HEARD.cues),
        n(&HEARD.held_back),
        n(&HEARD.most)
    )
}

/// What holds an air voice: a bed loop's voice, or a thing's loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Bed(u8, u8),
    Thing(u16, u8),
}

/// A thing placed on the map, and its one-shots' own clock.
#[derive(Clone, Copy, Debug)]
struct Placed {
    thing: &'static Thing,
    /// Where it sounds from: its place, or for a line the loudest point of it this frame.
    at: Vec3,
    /// Its reach (metres), gain and pitch: the thing's, or what its place says. A line's gain
    /// is its loudest point's this frame, nothing when none is within hearing.
    reach: f32,
    gain: f32,
    pitch: f32,
    /// The line it sounds along (its place in `Air::lines`), if any.
    line: Option<usize>,
    /// When its next blow (a paddle, a stroke) is due, and how many are left of the bout (a
    /// wheel: its paddles' count round a turn); `None` out of hearing.
    next: Option<f64>,
    blows: u8,
    /// A wheel's axle due after its paddle.
    due: Option<f64>,
    /// A bell: when the listener was last within its reach and when its last peal began
    /// (the air's clock), and the world clock's period it last heard.
    seen: f64,
    rang: f64,
    mark: Option<i64>,
}

impl Placed {
    fn of(thing: &'static Thing, at: Vec3) -> Placed {
        Placed {
            thing,
            at,
            reach: thing.reach_m,
            gain: 1.0,
            pitch: 1.0,
            line: None,
            next: None,
            blows: 0,
            due: None,
            seen: f64::NEG_INFINITY,
            rang: f64::NEG_INFINITY,
            mark: None,
        }
    }

    /// Its gain at `from` (SOUND.md 3.3): half its own at its reach, nothing beyond eight
    /// times it.
    fn heard(&self, from: Vec3) -> f32 {
        table::falloff(self.at.distance(from) / UNITS_PER_M, self.reach) * self.gain
    }
}

/// A stretch of a line a thing sounds along: from `p` to `q` at height `z`, at `gain`.
#[derive(Clone, Copy, Debug)]
struct Seg {
    p: [f32; 2],
    q: [f32; 2],
    z: f32,
    gain: f32,
}

/// The lines one thing sounds along (all the land's running water is one stream: AIR.md
/// 6.1), in square bins as wide as its hearing, so that a frame looks at the stretches of the
/// nine bins about the listener and no others (SOUND.md 3.3). The loudest point is looked
/// for again only when the listener has moved by `MOVED` units.
#[derive(Debug, Default)]
struct Lines {
    side: f32,
    segs: Vec<Seg>,
    bins: HashMap<[i32; 2], Vec<u32>>,
    /// Where the listener was when last looked for, and what was found there.
    found: Option<(Vec3, Option<(Vec3, f32)>)>,
}

/// A listener this much further on than a frame ago (units: 16 m) did not walk there: a
/// travel, a respawn, a teleport.
const PUT: f32 = 512.0;

/// A line's loudest point is looked for again once the listener has moved this far (units:
/// a quarter of a metre).
const MOVED: f32 = 8.0;

impl Lines {
    fn bin(&self, x: f32, y: f32) -> [i32; 2] {
        [
            (x / self.side).floor() as i32,
            (y / self.side).floor() as i32,
        ]
    }

    /// A closed outline, at height `z` and `gain`.
    fn add(&mut self, line: &[[f32; 2]], z: f32, gain: f32) {
        let n = line.len();
        if n < 2 {
            return;
        }
        for k in 0..n {
            let (p, q) = (line[k], line[(k + 1) % n]);
            if p == q {
                continue;
            }
            let i = self.segs.len() as u32;
            self.segs.push(Seg { p, q, z, gain });
            let lo = self.bin(p[0].min(q[0]), p[1].min(q[1]));
            let hi = self.bin(p[0].max(q[0]), p[1].max(q[1]));
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    self.bins.entry([x, y]).or_default().push(i);
                }
            }
        }
        self.found = None;
    }

    /// The loudest point of the lines heard from `from` for a thing of `reach` metres, and
    /// its stretch's own gain (before the distance's); `None` when none is within hearing.
    fn loudest(&mut self, from: Vec3, reach: f32) -> Option<(Vec3, f32)> {
        if let Some((was, found)) = self.found
            && was.distance(from) < MOVED
        {
            return found;
        }
        let at = self.bin(from.x, from.y);
        let mut best: Option<(Vec3, f32, f32)> = None;
        for y in at[1] - 1..=at[1] + 1 {
            for x in at[0] - 1..=at[0] + 1 {
                for &i in self.bins.get(&[x, y]).into_iter().flatten() {
                    let s = self.segs[i as usize];
                    let point = nearest(s, from);
                    let g = table::falloff(point.distance(from) / UNITS_PER_M, reach) * s.gain;
                    if g > 0.0 && best.is_none_or(|b| g > b.1) {
                        best = Some((point, g, s.gain));
                    }
                }
            }
        }
        let best = best.map(|(point, _, gain)| (point, gain));
        self.found = Some((from, best));
        best
    }
}

/// The point of a stretch nearest `from`, at the stretch's height.
fn nearest(s: Seg, from: Vec3) -> Vec3 {
    let (dx, dy) = (s.q[0] - s.p[0], s.q[1] - s.p[1]);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 {
        (((from.x - s.p[0]) * dx + (from.y - s.p[1]) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Vec3::new(s.p[0] + t * dx, s.p[1] + t * dy, s.z)
}

/// A place's box with an air of its own (SOUND.md 3.3): its kind, its band (units of depth
/// inside it over which its air comes in) and its corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub kind: usize,
    pub band: f32,
    pub min: Vec3,
    pub max: Vec3,
}

/// A voice that holds its loop is told again only when a gain or its pitch has moved by more
/// than a hair from what it was last told, and no sooner than `TELL_SECS` after that word
/// (SOUND.md 3.3, since 2026-12-26, review RV3): the gust moves every bed voice a little every
/// frame, and a word a voice a frame outran the device's callback. The line a voice moves
/// along is `RAMP_SECS` long, five of these.
pub const TELL_SECS: f64 = 0.02;
/// The hair: a thousandth of the value (0.009 dB of a gain, 1.7 cents of a pitch).
pub const HAIR: f32 = 0.001;

/// Whether a value moved by more than a hair (to nothing or from nothing is always more).
pub(super) fn moved(was: f32, is: f32) -> bool {
    (was - is).abs() > HAIR * was.abs().max(is.abs())
}

/// Whether a voice's word differs from its last by more than a hair, or in its loop.
fn differs(was: &Told, is: &Told) -> bool {
    was.patch != is.patch
        || moved(was.pitch, is.pitch)
        || moved(was.left, is.left)
        || moved(was.right, is.right)
}

/// The air as the frame knows it: the place, the gust's clock, which air voice holds what and
/// what each was told.
pub struct Air {
    /// A dump without the air (what the gate measures: SOUND.md 7) tells nothing.
    off: bool,
    /// The player's own gain over all of it, the bed, the things' loops and their one-shots
    /// (SOUND.md 3.2's `ambience`): 1 is the composer's levels, 0 no air at all.
    volume: f32,
    /// The kinds the map names, each whole (`murmur,wind`: both at 1), and the word that
    /// named them (the same word again changes nothing: an offline land says its zone's
    /// every frame).
    kinds: Vec<(usize, f32)>,
    said: String,
    rooms: Vec<Room>,
    things: Vec<Placed>,
    lines: Vec<Lines>,
    /// The client's clock, seconds: the gust's.
    clock: f64,
    /// Where the listener was the frame before; `None` when nobody listened.
    ear: Option<Vec3>,
    /// The world's clock, seconds since 1970 (UTC), told each frame (`run`): a bell's peal
    /// is due at its whole multiples of the bell's period, on every client at once.
    pub(super) wall: f64,
    holds: [Option<Key>; SLOTS],
    told: [Option<Told>; SLOTS],
    /// When each voice was last told (the clock's seconds).
    told_at: [f64; SLOTS],
    /// A voice let go is taken again only once it has gone quiet.
    free_at: [f64; SLOTS],
    /// The thing voices begun (each begins its loop further on).
    begun: u32,
    seed: u32,
    /// This frame's: what is wanted, and the commands for the mixer.
    wants: Vec<(Key, Told)>,
    pub(super) out: Vec<Command>,
    /// Lines for `--sound-trace` (rule onwards), and when the place was last traced.
    pub(super) log: Vec<String>,
    traced_at: f64,
}

impl Air {
    pub fn new(off: bool) -> Air {
        Air {
            off,
            volume: 1.0,
            kinds: Vec::new(),
            said: String::new(),
            rooms: Vec::new(),
            things: Vec::new(),
            lines: Vec::new(),
            clock: 0.0,
            ear: None,
            wall: 0.0,
            holds: [None; SLOTS],
            told: [None; SLOTS],
            told_at: [0.0; SLOTS],
            free_at: [0.0; SLOTS],
            begun: 0,
            seed: 0x2545_f491,
            wants: Vec::with_capacity(SLOTS),
            out: Vec::with_capacity(2 * SLOTS),
            log: Vec::new(),
            traced_at: f64::NEG_INFINITY,
        }
    }

    /// The air's own volume (SOUND.md 3.2): 0 to 100, its gain `(ambience / 100)^2`. The
    /// loops that sound go to it over their voices' line (`RAMP_SECS`), from the next frame.
    pub fn set_volume(&mut self, ambience: u8) {
        let v = f32::from(ambience.min(100)) / 100.0;
        self.volume = v * v;
    }

    /// The air of a map by its name, until the map says it (SOUND.md 3.3): today's three
    /// places' kinds.
    pub fn by_name(&mut self, map: &str) {
        let name = map.rsplit('/').next().unwrap_or(map);
        let name = name.strip_suffix(".bsp").unwrap_or(name);
        self.named(match name {
            "town" => "town",
            "dungeon" => "drone",
            "" => "none",
            _ => "wind",
        });
    }

    /// The map's word: a kind, `none`, or kinds with commas, each whole. A name no kind has is
    /// silent (the map check refuses it).
    pub fn named(&mut self, names: &str) {
        if self.said == names && !self.said.is_empty() {
            return;
        }
        self.said = names.to_string();
        log::info!("sound: the air is {names}");
        self.kinds = names
            .split(',')
            .map(str::trim)
            .filter_map(|n| {
                let k = table::kind_named(n);
                if k.is_none() && n != "none" && !n.is_empty() {
                    log::warn!("sound: the air knows no kind {n:?}");
                }
                k.map(|k| (k, 1.0))
            })
            .collect();
    }

    /// The map's things (SOUND.md 3.3): every flame of size 1.5 or more is a fire, every forge
    /// a forge; and its places' boxes with an air of their own.
    pub fn place(&mut self, fires: &[Vec3], forges: &[Vec3], rooms: Vec<Room>) {
        self.things = fires
            .iter()
            .map(|&p| Placed::of(&table::FIRE, p))
            .chain(forges.iter().map(|&p| Placed::of(&table::FORGE, p)))
            .collect();
        self.lines.clear();
        // The larger box first, so that a smaller one inside it is laid over it.
        let mut rooms = rooms;
        rooms.sort_by(|a, b| {
            let v = |r: &Room| (r.max - r.min).x * (r.max - r.min).y;
            v(b).total_cmp(&v(a))
        });
        self.rooms = rooms;
    }

    /// The map's `gm_sound`s (SOUND.md 3.3, since 2026-12-27), after its flames and forges:
    /// each a thing of the table by its name at its place, with the reach, gain and pitch it
    /// says; those with a line sound along it, all the lines of one thing as one (heard from
    /// the loudest point of them). A name no thing has is silent and logged.
    pub fn place_sounds(&mut self, sounds: &[gm_bsp::air::AirSound]) {
        for s in sounds {
            let Some(thing) = table::thing_named(&s.thing) else {
                log::warn!("sound: the air knows no thing {:?} (a gm_sound's)", s.thing);
                continue;
            };
            let mut placed = Placed::of(thing, s.at);
            placed.reach = s.reach.unwrap_or(thing.reach_m);
            placed.pitch = s.pitch.unwrap_or(1.0);
            let gain = s.gain.unwrap_or(1.0);
            if s.line.len() < 2 {
                placed.gain = gain;
                self.things.push(placed);
                continue;
            }
            let held = self.things.iter().position(|t| {
                t.line.is_some() && std::ptr::eq(t.thing, thing) && t.reach == placed.reach
            });
            let k = match held {
                Some(i) => self.things[i].line.unwrap_or(0),
                None => {
                    self.lines.push(Lines {
                        side: 8.0 * placed.reach * UNITS_PER_M,
                        ..Lines::default()
                    });
                    placed.line = Some(self.lines.len() - 1);
                    placed.gain = 0.0;
                    self.things.push(placed);
                    self.lines.len() - 1
                }
            };
            self.lines[k].add(&s.line, s.at.z, gain);
        }
        if !sounds.is_empty() {
            let stretches: usize = self.lines.iter().map(|l| l.segs.len()).sum();
            log::info!(
                "sound: {} gm_sound placed ({} lines of {stretches} stretches)",
                sounds.len(),
                sounds.iter().filter(|s| s.line.len() >= 2).count()
            );
        }
    }

    /// The air of a map as it says it (SOUND.md 3.3): its worldspawn's kinds, believed over its
    /// name; its places' boxes with an air of their own; its flames of size 1.5 and over and
    /// its forges.
    pub fn place_map(&mut self, bsp: &gm_bsp::Bsp) {
        let said = bsp.air();
        if let Some(kinds) = &said.kinds {
            self.named(kinds);
        }
        let rooms = said
            .areas
            .iter()
            .filter_map(|a| {
                let r = room(&a.kind, a.band, a.min, a.max);
                if r.is_none() {
                    log::warn!("sound: the air knows no kind {:?} (a place's)", a.kind);
                }
                r
            })
            .collect();
        let fires: Vec<Vec3> = bsp
            .flames()
            .iter()
            .filter(|f| f.size >= FIRE_SIZE)
            .map(|f| f.origin)
            .collect();
        let forges: Vec<Vec3> = bsp.forge_posts().iter().map(|f| f.origin).collect();
        self.place(&fires, &forges, rooms);
        self.place_sounds(&said.sounds);
    }

    pub fn join(&mut self, came: &[gm_bsp::Entity]) {
        let fires = gm_bsp::marks::flames_in(came)
            .into_iter()
            .filter(|f| f.size >= FIRE_SIZE);
        self.things
            .extend(fires.map(|f| Placed::of(&table::FIRE, f.origin)));
    }

    /// A zone left: the place is forgotten; the mixer's `Quiet` takes the voices out over
    /// its `STOP_SECS`, and a voice is taken again only once it is quiet.
    pub fn quiet(&mut self) {
        self.kinds.clear();
        self.said.clear();
        self.rooms.clear();
        self.things.clear();
        self.lines.clear();
        self.holds = [None; SLOTS];
        self.told = [None; SLOTS];
        self.ear = None;
        self.free_at = [self.clock + f64::from(super::mixer::STOP_SECS) + 0.05; SLOTS];
    }

    /// The kinds of air where `at` is, with their weights (AIR.md 5): the map's, each whole;
    /// then every box that holds it, the larger first, laid over what is under it by its depth
    /// inside it over its band.
    pub fn here(&self, at: Vec3) -> Vec<(usize, f32)> {
        let mut here = self.kinds.clone();
        for r in &self.rooms {
            if !(at.cmpge(r.min).all() && at.cmple(r.max).all()) {
                continue;
            }
            // Its depth: to the nearest of its four sides (its floor and ceiling bound it and
            // do not fade it).
            let depth = (at.x - r.min.x)
                .min(r.max.x - at.x)
                .min(at.y - r.min.y)
                .min(r.max.y - at.y);
            let w = (depth / r.band.max(1.0)).clamp(0.0, 1.0);
            for k in here.iter_mut() {
                k.1 *= 1.0 - w;
            }
            here.retain(|k| k.1 > 0.0);
            here.push((r.kind, w));
        }
        here
    }

    /// A draw of 0 to 1 (a xorshift of the air's own: what a fire pops and a smith strikes by).
    fn draw(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn between(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.draw()
    }

    /// The frame (AIR.md 9.2 to 9.5): the bed where the listener stands, moved by the gust; the
    /// things' loops in the voices the bed leaves, the loudest first; their one-shots while
    /// `free` of the 32 voices are free. What changed is put in `out` for the mixer.
    pub fn frame(&mut self, dt: f32, l: Listener, free: usize) {
        self.clock += f64::from(dt.max(0.0));
        self.out.clear();
        if self.off {
            return;
        }
        let here = self.here(l.pos);
        self.hear_lines(l.pos);
        self.wants.clear();
        self.bed(&here);
        let bed = self.wants.len();
        self.things_loops(l, SLOTS - bed);
        self.turned_down();
        self.assign();
        let was = self.ear.replace(l.pos);
        let put = was.is_none_or(|was| was.distance(l.pos) > PUT);
        self.shots(l, dt, free, put);
        let used = self.holds.iter().filter(|h| h.is_some()).count() as u32;
        HEARD.most.fetch_max(used, Ordering::Relaxed);
        if self.clock - self.traced_at >= 0.25 {
            self.traced_at = self.clock;
            let kinds: Vec<String> = here
                .iter()
                .map(|(k, w)| format!("{}:{w:.3}", KIND[*k].name))
                .collect();
            let kinds = if kinds.is_empty() {
                "none".to_string()
            } else {
                kinds.join(",")
            };
            self.log.push(format!(
                "air-at\t{kinds}\t{}\t-\t-\tair\t{used}\t{:.1}\t{:.1}\t{:.1}",
                l.yaw, l.pos.x, l.pos.y, l.pos.z
            ));
        }
    }

    /// The player's own volume over what is wanted of the loops. At nothing none is wanted:
    /// what was held goes out over its line, and the voices are free.
    fn turned_down(&mut self) {
        if self.volume <= 0.0 {
            self.wants.clear();
        }
        for (_, told) in self.wants.iter_mut() {
            told.left *= self.volume;
            told.right *= self.volume;
        }
    }

    /// Each line's thing sounds this frame from the loudest point of its lines.
    fn hear_lines(&mut self, from: Vec3) {
        for t in self.things.iter_mut() {
            let Some(k) = t.line else { continue };
            match self.lines[k].loudest(from, t.reach) {
                Some((at, gain)) => {
                    t.at = at;
                    t.gain = gain;
                }
                None => t.gain = 0.0,
            }
        }
    }

    /// A frame with no body in the zone (a join's, a travel's): nobody listens, so nothing is
    /// wanted. What was held goes out over its line, no thing is heard and no one-shot
    /// starts; the things' waits do not run, so a forge does not strike the instant the body
    /// comes in.
    pub fn frame_out(&mut self, dt: f32) {
        self.clock += f64::from(dt.max(0.0));
        self.out.clear();
        if self.off {
            return;
        }
        self.ear = None;
        self.wants.clear();
        self.assign();
    }

    /// The bed (AIR.md 9.2): for each bed loop over the kinds that use it, its power, and the
    /// power-weighed pitch and swing; the gust on its own clock; its voices.
    fn bed(&mut self, here: &[(usize, f32)]) {
        for (row, bed) in BED.iter().enumerate() {
            let (mut power, mut ln_pitch, mut swing) = (0.0_f64, 0.0_f64, 0.0_f64);
            for &(k, w) in here {
                if let Some([g, p, s]) = KIND[k].beds[row] {
                    let q = f64::from(w) * f64::from(g) * f64::from(g);
                    power += q;
                    ln_pitch += q * f64::from(p).ln();
                    swing += q * f64::from(s);
                }
            }
            if power <= 1e-12 {
                continue;
            }
            let swing = swing / power;
            let g = table::gust(self.clock - f64::from(bed.lag));
            let gain = power.sqrt() * 10_f64.powf(swing * g / 20.0);
            let pitch = (ln_pitch / power).exp() * 2_f64.powf(f64::from(bed.bend) * swing * g);
            for (v, [left, right, factor, phase]) in bed.voices.iter().enumerate() {
                self.wants.push((
                    Key::Bed(row as u8, v as u8),
                    Told {
                        slot: 0,
                        patch: Some(bed.patch),
                        pitch: (pitch * f64::from(*factor)) as f32,
                        left: (gain * f64::from(*left)) as f32,
                        right: (gain * f64::from(*right)) as f32,
                        phase: *phase,
                    },
                ));
            }
        }
    }

    /// The things' loops (AIR.md 9.4): each thing within hearing, by its loudness (one that
    /// holds voices counts 3 dB louder, so that two do not swap back and forth), takes a voice a
    /// layer while `room` remain.
    fn things_loops(&mut self, l: Listener, mut room: usize) {
        let mut heard: Vec<(f32, usize, f32)> = Vec::new();
        for (i, t) in self.things.iter().enumerate() {
            if t.thing.layers.is_empty() {
                continue;
            }
            let g = t.heard(l.pos);
            if g <= 0.0 {
                continue;
            }
            let held = self.holds.contains(&Some(Key::Thing(i as u16, 0)));
            let most = t.thing.layers.iter().fold(0.0_f32, |m, x| m.max(x.1));
            heard.push((g * most * if held { 1.41 } else { 1.0 }, i, g));
        }
        heard.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, i, g) in heard {
            let t = self.things[i];
            if t.thing.layers.len() > room {
                continue;
            }
            room -= t.thing.layers.len();
            let (left, right) = pan(l, t.at);
            for (n, (patch, gain, pitch)) in t.thing.layers.iter().enumerate() {
                self.wants.push((
                    Key::Thing(i as u16, n as u8),
                    Told {
                        slot: 0,
                        patch: Some(*patch),
                        pitch: *pitch * t.pitch,
                        left: g * gain * left,
                        right: g * gain * right,
                        phase: 0.0,
                    },
                ));
            }
        }
    }

    /// Which voice holds what (AIR.md 9.4): a voice no longer wanted goes out over its line and
    /// is taken again only once quiet; a want keeps its voice, or takes a free one, or waits.
    /// A voice's first word and its word to go out are said at once; a voice that holds its
    /// loop is told again by `TELL_SECS` and the hair.
    fn assign(&mut self) {
        for s in 0..SLOTS {
            let Some(k) = self.holds[s] else { continue };
            if self.wants.iter().any(|(w, _)| *w == k) {
                continue;
            }
            self.holds[s] = None;
            self.free_at[s] = self.clock + f64::from(RAMP_SECS) + 0.05;
            if let Some(t) = self.told[s] {
                let t = Told { patch: None, ..t };
                self.out.push(Command::Air(t));
                self.told[s] = None;
            }
        }
        for w in 0..self.wants.len() {
            let (key, mut t) = self.wants[w];
            let s = match self.holds.iter().position(|h| *h == Some(key)) {
                Some(s) => s,
                None => {
                    let Some(s) = (0..SLOTS)
                        .find(|&s| self.holds[s].is_none() && self.clock >= self.free_at[s])
                    else {
                        continue;
                    };
                    self.holds[s] = Some(key);
                    if let Key::Thing(..) = key {
                        self.begun += 1;
                        t.phase = (self.begun as f32 * 0.381_966).fract();
                    }
                    s
                }
            };
            // (A held voice keeps the phase it began at: it is read only when a patch is new.)
            t.slot = s as u8;
            let tell = match self.told[s] {
                // Its first word, or another loop: at once.
                None => true,
                Some(old) if old.patch != t.patch => true,
                Some(old) => {
                    t.phase = old.phase;
                    differs(&old, &t) && self.clock - self.told_at[s] >= TELL_SECS
                }
            };
            if tell {
                self.told[s] = Some(t);
                self.told_at[s] = self.clock;
                self.out.push(Command::Air(t));
            }
        }
    }

    /// The things' one-shots (AIR.md 6.8, 9.5): cues of the 32 that yield, started only while
    /// eight voices are free and two in a frame at most, after the game's own. A blow held back
    /// by the two a frame comes the next frame; one held back for want of voices is not heard.
    /// `put`: the listener was put here this frame, among things already at their work.
    fn shots(&mut self, l: Listener, dt: f32, free: usize, put: bool) {
        let mut started = 0;
        for i in 0..self.things.len() {
            let t = self.things[i];
            let Some(shots) = t.thing.shots else { continue };
            let g = t.heard(l.pos);
            let room = free >= CUE_RESERVE && started < CUES_A_FRAME;
            // A cue due now waits for the next frame only for the two a frame.
            let wait = started >= CUES_A_FRAME && free >= CUE_RESERVE;
            if let Shots::Peal { .. } = shots {
                started += self.peal(i, l, g, room, wait);
                continue;
            }
            if g <= 0.0 {
                self.things[i].next = None;
                self.things[i].due = None;
                continue;
            }
            let (left, right) = pan(l, t.at);
            match shots {
                Shots::Bouts {
                    patch,
                    gain,
                    blows,
                    apart_s,
                    pause_s,
                } => {
                    let Some(next) = t.next else {
                        // Walked up to, it strikes soon (at its hearing's edge, where it is
                        // next to nothing); arrived beside, its next bout is anywhere in
                        // its pause, not at the arrival.
                        let soon = if put { pause_s.1 } else { 1.5 };
                        let wait = f64::from(self.between((0.2, soon)));
                        let n = self.blows(blows);
                        self.things[i].next = Some(self.clock + wait);
                        self.things[i].blows = n;
                        continue;
                    };
                    if self.clock < next || wait {
                        continue;
                    }
                    if room {
                        let pitch = self.between((0.97, 1.03)) * t.pitch;
                        let g = g * gain * self.between((0.7, 1.0));
                        self.cue(patch, pitch, g * left, g * right, &t);
                        started += 1;
                    } else {
                        HEARD.held_back.fetch_add(1, Ordering::Relaxed);
                    }
                    let left_in_bout = self.things[i].blows.saturating_sub(1);
                    let wait = if left_in_bout > 0 {
                        self.things[i].blows = left_in_bout;
                        self.between(apart_s)
                    } else {
                        self.things[i].blows = self.blows(blows);
                        self.between(pause_s)
                    };
                    self.things[i].next = Some(self.clock + f64::from(wait));
                }
                Shots::Pops {
                    patch,
                    gain,
                    pitch,
                    per_s,
                } => {
                    if self.draw() >= per_s * dt {
                        continue;
                    }
                    if room {
                        let pitch = self.between(pitch) * t.pitch;
                        let d = self.between((0.3, 1.0));
                        let g = g * gain * d * d;
                        self.cue(patch, pitch, g * left, g * right, &t);
                        started += 1;
                    } else {
                        HEARD.held_back.fetch_add(1, Ordering::Relaxed);
                    }
                }
                Shots::Turn {
                    patch,
                    gain,
                    apart_s,
                    paddles,
                    turn_patch,
                    turn_gain,
                } => {
                    // The axle, 0.12 s after the turn's first paddle.
                    if let Some(due) = t.due
                        && self.clock >= due
                        && !wait
                    {
                        if room {
                            let pitch = self.between((0.92, 1.08)) * t.pitch;
                            let g = g * turn_gain * self.between((0.8, 1.0));
                            self.cue(turn_patch, pitch, g * left, g * right, &t);
                            started += 1;
                        } else {
                            HEARD.held_back.fetch_add(1, Ordering::Relaxed);
                        }
                        self.things[i].due = None;
                    }
                    // The first paddle at once on coming into hearing; a wheel heard again
                    // after a frame of more than a second does not catch up.
                    let next = t.next.unwrap_or(self.clock).max(self.clock - 1.0);
                    self.things[i].next = Some(next);
                    if self.clock < next || wait {
                        continue;
                    }
                    let room = free >= CUE_RESERVE && started < CUES_A_FRAME;
                    if room {
                        let pitch = self.between((0.94, 1.06)) * t.pitch;
                        let g = g * gain * self.between((0.8, 1.0));
                        self.cue(patch, pitch, g * left, g * right, &t);
                        started += 1;
                    } else {
                        HEARD.held_back.fetch_add(1, Ordering::Relaxed);
                    }
                    if self.things[i].blows == 0 {
                        self.things[i].due = Some(next + 0.12);
                    }
                    self.things[i].blows = (self.things[i].blows + 1) % paddles.max(1);
                    let apart = apart_s * self.between((0.96, 1.04));
                    self.things[i].next = Some(next + f64::from(apart));
                }
                Shots::Peal { .. } => {}
            }
        }
    }

    /// A bell (SOUND.md 3.3, "When a bell rings"): a peal begins at every whole period of the
    /// world's clock while the bell is heard, and on coming within its reach when the
    /// listener was outside it, and the bell silent, for its `away_s` or more (the first time
    /// since the place was placed too); its strokes come `apart_s` apart, the first at once
    /// by the clock and a second after coming in. A stroke while the bell is not heard, or
    /// with too few voices free, is not heard. The cues it started.
    fn peal(&mut self, i: usize, l: Listener, g: f32, room: bool, wait: bool) -> usize {
        let t = self.things[i];
        let Some(Shots::Peal {
            patch,
            gain,
            pitch,
            apart_s,
            strokes,
            every_s,
            away_s,
        }) = t.thing.shots
        else {
            return 0;
        };
        let away = f64::from(away_s);
        let mark = (self.wall / f64::from(every_s.max(1))).floor() as i64;
        let by_clock = t.mark.is_some_and(|m| m != mark) && g > 0.0;
        let within = t.at.distance(l.pos) / UNITS_PER_M <= t.reach;
        let coming = within && self.clock - t.seen >= away && self.clock - t.rang >= away;
        let p = &mut self.things[i];
        p.mark = Some(mark);
        if within {
            p.seen = self.clock;
        }
        if p.blows == 0 && (by_clock || coming) {
            p.blows = strokes;
            p.next = Some(self.clock + if by_clock { 0.0 } else { 1.0 });
            p.rang = self.clock;
            self.log.push(format!(
                "air-peal\t{}\t{strokes}\t{apart_s}\t{}\t{}\t-\t{:.1}\t{:.1}\t{:.1}",
                patch.name(),
                if by_clock { "clock" } else { "coming" },
                t.thing.name,
                t.at.x,
                t.at.y,
                t.at.z
            ));
        }
        let p = self.things[i];
        let Some(next) = p.next.filter(|_| p.blows > 0) else {
            return 0;
        };
        if self.clock < next || wait {
            return 0;
        }
        let mut started = 0;
        if g > 0.0 && room {
            let (left, right) = pan(l, t.at);
            let g = g * gain;
            self.cue(patch, pitch * t.pitch, g * left, g * right, &t);
            started = 1;
        } else if g > 0.0 {
            HEARD.held_back.fetch_add(1, Ordering::Relaxed);
        }
        let p = &mut self.things[i];
        p.blows -= 1;
        p.next = (p.blows > 0).then_some(next + f64::from(apart_s));
        started
    }

    fn blows(&mut self, (lo, hi): (u8, u8)) -> u8 {
        let n = f32::from(hi - lo + 1);
        lo + ((self.draw() * n) as u8).min(hi - lo)
    }

    /// A thing's one-shot, at the player's own volume of the air. (With the air at nothing the
    /// things' clocks still run, so that turning it up does not ring every bell at once.)
    fn cue(&mut self, cue: Cue, pitch: f32, left: f32, right: f32, t: &Placed) {
        if self.volume <= 0.0 {
            return;
        }
        let (left, right) = (left * self.volume, right * self.volume);
        HEARD.cues.fetch_add(1, Ordering::Relaxed);
        self.out.push(Command::AirCue {
            cue,
            left,
            right,
            pitch,
        });
        self.log.push(format!(
            "air\t{}\t{pitch}\t{left}\t{right}\t{}\t-\t{:.1}\t{:.1}\t{:.1}",
            cue.name(),
            t.thing.name,
            t.at.x,
            t.at.y,
            t.at.z
        ));
    }
}

/// Where a thing lies between the ears, as a cue does (SOUND.md 3.1's pan, constant power),
/// whatever its distance.
fn pan(l: Listener, at: Vec3) -> (f32, f32) {
    let to = at - l.pos;
    let flat = to.truncate().length();
    let right = Vec3::new(l.yaw.sin(), -l.yaw.cos(), 0.0);
    let pan = if flat > 1.0 {
        (to.dot(right) / flat).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
    (angle.cos(), angle.sin())
}

/// A place's box with an air of its own, as the map says it: its kind by name (`None` when no
/// kind has that name), its band in units (16 m when it says none).
pub fn room(kind: &str, band: Option<f32>, min: Vec3, max: Vec3) -> Option<Room> {
    Some(Room {
        kind: table::kind_named(kind)?,
        band: band.filter(|b| *b > 0.0).unwrap_or(AREA_BAND),
        min,
        max,
    })
}

/// The frame of the air in the sound (`Sound::end_frame`): told the listener (none while no
/// body is in the zone) and the free voices, its commands sent, its lines traced.
pub(super) fn run(sound: &mut super::Sound, frame_dt: f32, ear: Option<Listener>) {
    #[cfg(not(target_arch = "wasm32"))]
    let free = FREE.load(Ordering::Relaxed) as usize;
    #[cfg(target_arch = "wasm32")]
    let free = sound.web.free_chains();
    sound.air.wall = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    match ear {
        Some(listener) => sound.air.frame(frame_dt, listener, free),
        None => sound.air.frame_out(frame_dt),
    }
    for i in 0..sound.air.out.len() {
        let c = sound.air.out[i];
        sound.send(c);
    }
    sound.air.out.clear();
    #[cfg(not(target_arch = "wasm32"))]
    sound.traced_air();
    #[cfg(target_arch = "wasm32")]
    sound.air.log.clear();
}

#[cfg(test)]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
impl super::Sound {
    /// The air's lines of this frame into `--sound-trace` (CLIENT.md 9.1), after the cues':
    /// each one-shot it started (`air`, its patch, pitch, gains, the thing and where it
    /// stands), and four times a second where the listener is (`air-at`: the kinds and
    /// weights there, the yaw in the pitch's column, the air voices in use, the place).
    fn traced_air(&mut self) {
        use std::io::Write;
        let Some(out) = &mut self.trace else {
            self.air.log.clear();
            return;
        };
        let (sample, wav) = match &self.out {
            super::Out::Dump(d) => {
                let s = d.meter.frames.load(Ordering::Relaxed);
                (s.to_string(), format!("{:.6}", s as f64 / f64::from(RATE)))
            }
            _ => ("-".to_string(), "-".to_string()),
        };
        for line in self.air.log.drain(..) {
            let _ = writeln!(
                out,
                "{}\t{:.4}\t{sample}\t{wav}\t{line}",
                self.frame.0, self.frame.1
            );
        }
    }
}
