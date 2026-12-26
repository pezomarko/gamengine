//! The music plays (MUSIC.md 7 to 11): the place's piece, the choir at holy places, the danger
//! round over a fight, the stings, a piece's life and the ducking, on the music's own voices
//! and gain. The rules are one [`Conductor`] both builds run, a block of 512 samples at a time
//! on the music's own clock: natively in the mixer's callback, which renders its voices
//! ([`Player`]); in a browser on the frame, ahead of the audio clock, the voices the browser's
//! own nodes (`music_web.rs`). Natively nothing here allocates once the bank has come.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use gm_model::music::bank::Bank;
use gm_model::music::clock::{Happening, NoteOn, READ_AHEAD_SECS, Reader};
use gm_model::music::num::{db, sin_cos};
use gm_model::music::queue::{Queue as Waits, Waiting};
use gm_model::music::stream::Stream;
use gm_model::music::voice::voice_for;
use gm_model::music::{Kind, Layer, StreamKind};

/// The streams of the set, in this order (MUSIC.md 11): what a map's or a zone's `gm_music`
/// and `gm_danger` name, the rounds and the stings; then the pieces written since the first
/// nine (MUSIC.md 17: the two lands between the valley and the City), after them so that no
/// number of the first nine moves.
pub const STREAMS: [&str; 11] = [
    "title",
    "valley",
    "city",
    "dungeon",
    "danger-6",
    "danger-8",
    "sting-unlock",
    "sting-trial",
    "sting-death",
    "quarry",
    "lake",
];
pub const UNLOCK: u8 = 6;
pub const TRIAL: u8 = 7;
pub const DEATH: u8 = 8;

/// The bank and the streams, read once and kept for the program's life.
pub struct Set {
    pub bank: Bank,
    /// In [`STREAMS`]' order.
    pub streams: Vec<Stream>,
}

impl Set {
    /// Read the bank and the set's streams (in [`STREAMS`]' order), or say what is wrong.
    pub fn read(bank: &[u8], streams: &[Vec<u8>]) -> Result<Set, String> {
        let bank = Bank::read(bank).map_err(|e| format!("the music's bank: {e}"))?;
        let mut read = Vec::with_capacity(STREAMS.len());
        for (name, bytes) in STREAMS.iter().zip(streams) {
            read.push(Stream::read(bytes).map_err(|e| format!("the music's {name}: {e}"))?);
        }
        if read.len() != STREAMS.len() {
            return Err(format!("the music has {} of its streams", read.len()));
        }
        Ok(Set {
            bank,
            streams: read,
        })
    }

    /// The number of a stream by its name.
    pub fn index(name: &str) -> Option<u8> {
        STREAMS.iter().position(|s| *s == name).map(|i| i as u8)
    }

    /// The round laid over a piece (MUSIC.md 8.2): the one whose units a bar are the piece's,
    /// when the piece names danger notes.
    pub fn round_for(&self, piece: u8) -> Option<u8> {
        let p = self.streams.get(usize::from(piece))?;
        p.danger?;
        (0..self.streams.len() as u8).find(|&r| {
            let s = &self.streams[usize::from(r)];
            s.kind == StreamKind::Layer
                && s.units_per_bar == p.units_per_bar
                && s.ticks_per_unit == p.ticks_per_unit
        })
    }
}

/// The set, once it has come: kept for the program's life, so that a reader in the mixer's
/// callback reads it without a lock.
static SET: OnceLock<Set> = OnceLock::new();

/// Keep the set for the program's life (the first one given; a second is the same files).
pub fn keep(set: Set) -> &'static Set {
    let _ = SET.set(set);
    SET.get().expect("just set")
}

/// The installation's set (MUSIC.md 4.3: natively the bank is read from the installation).
#[cfg(not(target_arch = "wasm32"))]
pub fn load(assets: &std::path::Path) -> Result<&'static Set, String> {
    if let Some(set) = SET.get() {
        return Ok(set);
    }
    let read =
        |p: std::path::PathBuf| std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()));
    let bank = read(assets.join("music/music.gmb"))?;
    let mut streams = Vec::with_capacity(STREAMS.len());
    for name in STREAMS {
        streams.push(read(assets.join(format!("built/music/{name}.gms")))?);
    }
    Ok(keep(Set::read(&bank, &streams)?))
}

/// The set, as an order carries it (compared by where it is).
#[derive(Clone, Copy)]
pub struct SetRef(pub &'static Set);

impl PartialEq for SetRef {
    fn eq(&self, other: &SetRef) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl std::fmt::Debug for SetRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Set")
    }
}

/// What the frame tells the music (natively one of the mixer's commands).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// The bank and the streams have come: the music may begin.
    Set(SetRef),
    /// The place's music (MUSIC.md 11): its piece and the round of its fights, numbers of
    /// [`STREAMS`]; a round without a piece plays alone (8.2).
    Place {
        piece: Option<u8>,
        round: Option<u8>,
    },
    /// The own eye is in a holy place, or not (8.1).
    Holy(bool),
    /// An encounter the client was told of is engaged, or none is (8.2, 7.4).
    Danger(bool),
    /// A sting: [`UNLOCK`] or [`TRIAL`] (9); the death's is [`Order::Died`].
    Sting(u8),
    /// The own body died (9): everything fades, its sting plays, nothing begins.
    Died,
    /// The own body stands again: the place's piece begins from its first tick.
    Stands,
    /// The music's gain (MUSIC.md 10.2: `(music / 100)^2`).
    Gain(f32),
    /// The "no music" box: nothing is read while it is ticked; unticked, the place's piece
    /// begins.
    Off(bool),
    /// A zone left (7.7): everything fades over a second and every reader stops.
    Quiet,
}

/// The music's block: a voice never takes another that started in the same one (MUSIC.md 6.3).
pub const BLOCK: usize = gm_model::music::render::BLOCK;
/// Pieces sounding at once: the place's and two fading out (7.6).
const SLOTS: usize = 3;
/// The buses: three a piece (its `base`, its `holy`, its round) and the sting's.
pub const BUSES: usize = 3 * SLOTS + 1;
const STING: u8 = (3 * SLOTS) as u8;
/// The holy notes kept while the layer is out, for its catch-up (8.1).
const RING: usize = 16;
/// Another place while a piece sounds (7.6: a land's border walked): the piece that is left
/// fades over the first, and the air is alone for the second before the next begins.
const LEAVE_SECS: f64 = 3.0;
const BREATH_SECS: f64 = 2.0;

/// A gain moving in a straight line from `from` at `t0` to `to` at `t1` (samples).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ramp {
    from: f32,
    to: f32,
    t0: i64,
    t1: i64,
}

impl Ramp {
    const fn flat(v: f32) -> Ramp {
        Ramp {
            from: v,
            to: v,
            t0: 0,
            t1: 0,
        }
    }

    fn at(&self, t: i64) -> f32 {
        if t >= self.t1 {
            self.to
        } else if t <= self.t0 {
            self.from
        } else {
            self.from + (self.to - self.from) * ((t - self.t0) as f32 / (self.t1 - self.t0) as f32)
        }
    }

    /// From where it stands at `t` to `to` over `len` samples.
    fn go(&mut self, t: i64, to: f32, len: i64) {
        *self = Ramp {
            from: self.at(t),
            to,
            t0: t,
            t1: t + len.max(0),
        };
    }
}

/// A piece's (or a sting's) way out: from 1 to nothing from `t0` over `len` samples, by `cos`
/// of a quarter turn at a change of place (7.6), in a straight line otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Out {
    t0: i64,
    len: i64,
    cos: bool,
    /// The level it begins at: 1, or what an earlier way out had come to (review RA4's S5:
    /// a second, sooner way out begun at 1 stepped the gain up).
    from: f32,
}

impl Out {
    fn at(&self, t: i64) -> f32 {
        if t <= self.t0 {
            return self.from;
        }
        if t >= self.t0 + self.len {
            return 0.0;
        }
        let u = (t - self.t0) as f64 / self.len as f64;
        self.from
            * if self.cos {
                sin_cos(u * std::f64::consts::FRAC_PI_2).1 as f32
            } else {
                (1.0 - u) as f32
            }
    }
}

/// A piece sounding: its reader (none once it stops), its layers' gains, its way out.
struct Slot {
    reader: Option<Reader<'static>>,
    stream: u8,
    /// A round alone (8.2, the last point): its notes are its round bus's.
    alone: bool,
    /// Sounding at all: from its start until its voices are freed.
    used: bool,
    holy: Ramp,
    round: Ramp,
    /// The piece's `base` and `holy` under an engaged encounter (10.4).
    duck: Ramp,
    out: Option<Out>,
    /// The stream's end was read and the rest has not ended (7.3).
    resting: Option<i64>,
    /// The held notes of the holy layer read while it was out (8.1).
    ring: [Option<NoteOn>; RING],
    ring_next: usize,
}

impl Slot {
    fn empty() -> Slot {
        Slot {
            reader: None,
            stream: 0,
            alone: false,
            used: false,
            holy: Ramp::flat(0.0),
            round: Ramp::flat(1.0),
            duck: Ramp::flat(1.0),
            out: None,
            resting: None,
            ring: [None; RING],
            ring_next: 0,
        }
    }
}

/// What the report says of the music (both builds count the same).
#[derive(Default)]
pub struct Heard {
    pub notes: AtomicU32,
    pub pieces: AtomicU32,
    pub rounds: AtomicU32,
    pub stings: AtomicU32,
    pub dropped: AtomicU32,
    /// Notes whose time had passed when they were read or came due (a browser's page that
    /// slept, a frame that came late: review RA4's M1).
    pub late: AtomicU32,
    pub taken: AtomicU32,
    pub most: AtomicU32,
}

/// The counts of the music this client played, for its report.
pub static HEARD: Heard = Heard {
    notes: AtomicU32::new(0),
    pieces: AtomicU32::new(0),
    rounds: AtomicU32::new(0),
    stings: AtomicU32::new(0),
    dropped: AtomicU32::new(0),
    late: AtomicU32::new(0),
    taken: AtomicU32::new(0),
    most: AtomicU32::new(0),
};

fn count(c: &AtomicU32) {
    c.fetch_add(1, Ordering::Relaxed);
}

/// A happening of the music, for `--sound-trace` (CLIENT.md 9.1): kept in a ring, made and
/// read without allocating.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    /// A voice started: its bus, the bank's note, its ratio, its gains (before the bus's).
    Voice {
        bus: u8,
        /// The stream it is of.
        stream: u8,
        note: u8,
        ratio: f32,
        left: f32,
        right: f32,
    },
    /// A stream began: a piece's first tick, a round alone, a sting.
    Began(u8),
    /// A piece's reader stopped and its voices fade (a change of place, a death, a zone left).
    Stopped(u8),
    /// The round comes in on this bar line, or goes out from here over two bars.
    RoundIn,
    RoundOut,
    HolyIn,
    HolyOut,
    /// A piece's stream ended (its rest begins) and its rest ended.
    Rests(u8),
    Again(u8),
}

const SAID: usize = 128;

/// The ring of [`Said`]: the newest overwrite the oldest nobody read.
pub struct Log {
    said: [(i64, Said); SAID],
    next: usize,
    read: usize,
}

impl Default for Log {
    fn default() -> Log {
        Log {
            said: [(0, Said::RoundIn); SAID],
            next: 0,
            read: 0,
        }
    }
}

impl Log {
    fn say(&mut self, at: i64, s: Said) {
        self.said[self.next % SAID] = (at, s);
        self.next += 1;
        self.read = self.read.max(self.next.saturating_sub(SAID));
    }

    /// (For a test of the trace's lines outside this module.)
    #[cfg(test)]
    pub fn say_for_a_test(&mut self, at: i64, s: Said) {
        self.say(at, s);
    }

    /// What was said since the last time, oldest first.
    pub fn take(&mut self) -> Option<(i64, Said)> {
        (self.read < self.next).then(|| {
            self.read += 1;
            self.said[(self.read - 1) % SAID]
        })
    }
}

/// The rules (MUSIC.md 7 to 10), run a block at a time on the music's own clock.
pub struct Conductor {
    set: Option<&'static Set>,
    rate: u32,
    /// The reading ahead (3.5), in samples.
    ahead: i64,
    /// The present block's first sample, and its number.
    pub pos: i64,
    pub block: u64,
    /// The sample an order takes hold at: the next to be rendered.
    pub now: i64,
    /// A voice that would start before this sample is not started (a browser's page that
    /// slept or a frame that came late, MUSIC.md 15.6: its notes are over), but a held one
    /// whose end is to come: it starts here and is held to its end, as the holy layer's
    /// catch-up does (8.1). Natively nothing is ever before it.
    pub late_before: i64,
    slots: [Slot; SLOTS],
    /// The slot of the place's piece (or its round alone).
    current: Option<usize>,
    sting: Option<Reader<'static>>,
    sting_kind: u8,
    sting_out: Option<Out>,
    sting_used: bool,
    /// Everything but the sting, under an `unlock` or a `trial` (10.4).
    sting_duck: Ramp,
    gain: Ramp,
    /// What the frame said, kept for a later start (a rest's end, a body standing again).
    place: (Option<u8>, Option<u8>),
    /// Nothing of the place begins before this sample (7.6: the piece that was left fades
    /// first, and a breath of the air alone follows it).
    not_before: i64,
    holy: bool,
    engaged: bool,
    dead: bool,
    off: bool,
    /// The voices read ahead and not yet started.
    pub waits: Waits,
    /// Buses to free once the time comes (their fades over), and to let go at the next block.
    frees: [Option<(i64, u32)>; 16],
    free_now: u32,
    lets_go: u32,
    pub log: Log,
}

/// 3 dB and 9 dB down (10.4).
fn down(half_db: i32) -> f32 {
    db(-f64::from(half_db) / 2.0) as f32
}

impl Conductor {
    pub fn new(rate: u32) -> Conductor {
        Conductor {
            set: None,
            rate,
            ahead: (READ_AHEAD_SECS * f64::from(rate)).ceil() as i64,
            pos: 0,
            block: 0,
            now: 0,
            late_before: i64::MIN,
            slots: std::array::from_fn(|_| Slot::empty()),
            current: None,
            sting: None,
            sting_kind: 0,
            sting_out: None,
            sting_used: false,
            sting_duck: Ramp::flat(1.0),
            gain: Ramp::flat(1.0),
            place: (None, None),
            not_before: i64::MIN,
            holy: false,
            engaged: false,
            dead: false,
            off: false,
            waits: Waits::default(),
            frees: [None; 16],
            free_now: 0,
            lets_go: 0,
            log: Log::default(),
        }
    }

    pub fn set(&self) -> Option<&'static Set> {
        self.set
    }

    fn secs(&self, s: f64) -> i64 {
        (s * f64::from(self.rate)).round() as i64
    }

    fn bus(slot: usize, layer: usize) -> u8 {
        (3 * slot + layer) as u8
    }

    fn free_at(&mut self, at: i64, buses: u32) {
        match self.frees.iter_mut().find(|f| f.is_none()) {
            Some(f) => *f = Some((at, buses)),
            // (Sixteen fades at once: the oldest is freed now.)
            None => {
                self.frees[0] = Some((self.now, buses));
            }
        }
    }

    /// A later start takes back a free that was waiting for these buses (a layer in again).
    fn keep_buses(&mut self, buses: u32) {
        for f in self.frees.iter_mut().flatten() {
            f.1 &= !buses;
        }
    }

    /// What the frame said, taken at the sample `now`.
    pub fn apply(&mut self, o: Order) {
        let now = self.now;
        match o {
            Order::Set(s) => {
                self.set = Some(s.0);
                // A place told before the bank came begins now, at its first tick (1.5).
                self.begin_place();
            }
            Order::Place { piece, round } => {
                if self.place == (piece, round) && self.current.is_some() {
                    return; // 7.5: the same piece is not restarted.
                }
                let same = self.current.is_some_and(|c| {
                    let s = &self.slots[c];
                    piece.is_some() && !s.alone && Some(s.stream) == piece
                });
                self.place = (piece, round);
                if !same {
                    let fade = Out {
                        t0: now,
                        len: self.secs(LEAVE_SECS),
                        cos: true,
                        from: 1.0,
                    };
                    // 7.6: two pieces never sound over each other. What the new place has
                    // begins once the piece that is left has faded and the air has been
                    // alone for a breath; with no piece to leave, at once.
                    if self.current.is_some() {
                        self.not_before = now + fade.len + self.secs(BREATH_SECS);
                    }
                    self.stop_current(fade);
                    self.begin_place();
                }
            }
            Order::Holy(on) => self.set_holy(on),
            Order::Danger(on) => self.set_danger(on),
            Order::Sting(k) => self.sting(k),
            Order::Died => {
                let fade = Out {
                    t0: now,
                    len: self.secs(2.0),
                    cos: false,
                    from: 1.0,
                };
                for i in 0..SLOTS {
                    self.stop_slot(i, fade);
                }
                self.current = None;
                self.dead = true;
                self.sting(DEATH);
            }
            Order::Stands => {
                if self.dead {
                    self.dead = false;
                    self.begin_place();
                }
            }
            Order::Gain(g) => {
                let len = self.secs(0.05);
                self.gain.go(now, g.max(0.0), len);
            }
            Order::Off(off) => {
                if off == self.off {
                    return;
                }
                self.off = off;
                if off {
                    self.quiet(self.secs(0.25));
                } else {
                    self.begin_place();
                }
            }
            Order::Quiet => {
                self.quiet(self.secs(1.0));
                self.place = (None, None);
                // (The next welcome's piece begins at once, as 7.7 has it.)
                self.not_before = i64::MIN;
                self.holy = false;
                self.engaged = false;
                self.dead = false;
            }
        }
    }

    /// Every reader stops and every voice fades over `len` samples (7.7).
    fn quiet(&mut self, len: i64) {
        let now = self.now;
        for i in 0..SLOTS {
            self.stop_slot(
                i,
                Out {
                    t0: now,
                    len,
                    cos: false,
                    from: 1.0,
                },
            );
        }
        self.current = None;
        // (A sting cut short gives back what it ducked: its end will not be read. Review
        // RA4's M3.)
        self.sting_duck.go(now, 1.0, len);
        if self.sting.take().is_some() || self.sting_used {
            self.sting_out = Some(Out {
                t0: now,
                len,
                cos: false,
                from: 1.0,
            });
            self.waits.forget(|b| b == STING);
            self.free_at(now + len, 1 << STING);
        }
    }

    fn stop_current(&mut self, out: Out) {
        if let Some(c) = self.current.take() {
            self.stop_slot(c, out);
        }
    }

    /// A slot's reader stops at once; what it read ahead is not played; its voices fade.
    fn stop_slot(&mut self, i: usize, out: Out) {
        let s = &mut self.slots[i];
        if !s.used {
            return;
        }
        if s.reader.take().is_some() {
            self.log.say(out.t0, Said::Stopped(s.stream));
        }
        let sooner = s.out.is_none_or(|o| o.t0 + o.len > out.t0 + out.len);
        if sooner {
            // (From where an earlier way out had come to: no step up to 1.)
            let from = s.out.map_or(1.0, |o| o.at(out.t0));
            s.out = Some(Out { from, ..out });
        }
        let buses = 0b111 << (3 * i);
        self.waits.forget(|b| (1 << b) & buses != 0);
        if sooner {
            self.free_at(out.t0 + out.len, buses);
        }
    }

    /// The place's piece begins at its first tick (7.1), or its round alone while engaged.
    fn begin_place(&mut self) {
        let Some(set) = self.set else { return };
        if self.dead || self.off || self.current.is_some() {
            return;
        }
        let (piece, round) = self.place;
        // (Not before a border's fade and breath are over: 7.6.)
        let at = (self.now + self.ahead).max(self.not_before);
        match piece {
            Some(p) if usize::from(p) < set.streams.len() => {
                self.start_slot(set, p, round, false, at);
                count(&HEARD.pieces);
            }
            _ => {
                if let (Some(r), true) = (round, self.engaged) {
                    self.start_slot(set, r, None, true, at);
                    count(&HEARD.rounds);
                }
            }
        }
    }

    /// A reader of a stream from its first tick at sample `at`, its round laid over it when
    /// the piece and the round agree (8.2), every holy note read (the conductor starts them
    /// while the layer is in, 8.1), and engaged when an encounter is.
    fn reader(&self, set: &'static Set, stream: u8, round: Option<u8>, at: i64) -> Reader<'static> {
        let piece = &set.streams[usize::from(stream)];
        let fresh = || Reader::new(piece, self.rate, at as f64);
        let round = round.or_else(|| set.round_for(stream));
        let mut reader = match round.and_then(|r| set.streams.get(usize::from(r))) {
            // (Over a piece only: a round alone is the place's own stream, and laid over itself
            // every note would start twice. Review RA4's S1.)
            Some(r)
                if piece.kind == StreamKind::Piece
                    && piece.danger.is_some()
                    && r.danger.is_some()
                    && r.units_per_bar == piece.units_per_bar
                    && r.ticks_per_unit == piece.ticks_per_unit
                    && r.kind == StreamKind::Layer =>
            {
                fresh().with_round(r).unwrap_or_else(|_| fresh())
            }
            _ => fresh(),
        };
        reader.set_holy(true);
        if self.engaged {
            reader.set_danger(true, self.now);
        }
        reader
    }

    /// A slot for a stream from its first tick at sample `at`.
    fn start_slot(
        &mut self,
        set: &'static Set,
        stream: u8,
        round: Option<u8>,
        alone: bool,
        at: i64,
    ) {
        // A free slot, else the one whose fade ends first (its voices freed at once).
        let i = match self.slots.iter().position(|s| !s.used) {
            Some(i) => i,
            None => {
                let i = (0..SLOTS)
                    .min_by_key(|&i| self.slots[i].out.map_or(i64::MAX, |o| o.t0 + o.len))
                    .expect("slots");
                let buses = 0b111 << (3 * i);
                self.waits.forget(|b| (1 << b) & buses != 0);
                self.keep_buses(buses);
                self.free_now |= buses;
                i
            }
        };
        let reader = self.reader(set, stream, round, at);
        self.keep_buses(0b111 << (3 * i));
        let mut slot = Slot::empty();
        slot.stream = stream;
        slot.alone = alone;
        slot.used = true;
        slot.holy = Ramp::flat(if self.holy { 1.0 } else { 0.0 });
        slot.round = Ramp::flat(if alone { 1.0 } else { 0.0 });
        slot.reader = Some(reader);
        self.slots[i] = slot;
        self.current = Some(i);
        self.log.say(at, Said::Began(stream));
        if self.engaged && !alone {
            self.round_in(i);
        }
    }

    /// The place's piece begins again from its first tick at `at` in its own slot: what still
    /// sounds of its close rings on (7.4).
    fn restart(&mut self, i: usize, at: i64) {
        let Some(set) = self.set else { return };
        let reader = self.reader(set, self.slots[i].stream, self.place.1, at);
        self.slots[i].reader = Some(reader);
        self.slots[i].resting = None;
        self.log.say(at, Said::Began(self.slots[i].stream));
        if self.engaged {
            self.round_in(i);
        }
    }

    /// The round of slot `i` comes in at the bar line its reader chose (8.2), the piece 3 dB
    /// down from it over half a second (10.4).
    fn round_in(&mut self, i: usize) {
        let Some((from, _)) = self.slots[i].reader.as_ref().map(Reader::round_window) else {
            return;
        };
        if !from.is_finite() {
            return;
        }
        let line = from.round() as i64;
        let half = self.secs(0.5);
        let now = self.now;
        let s = &mut self.slots[i];
        // (A ramp still moving, the round going out: on from where it stands, no step. Review
        // RA4's S5.)
        if s.round.t1 > now && line > now {
            s.round.go(now, 1.0, line - now);
        } else {
            s.round.go(line, 1.0, 0);
        }
        if s.duck.t1 > now && line > now {
            s.duck.go(now, down(6), line - now + half);
        } else {
            s.duck.go(line, down(6), half);
        }
        self.keep_buses(1 << Self::bus(i, 2));
        self.log.say(line, Said::RoundIn);
    }

    fn set_danger(&mut self, on: bool) {
        if on == self.engaged {
            return;
        }
        self.engaged = on;
        let now = self.now;
        let Some(c) = self.current else {
            if on {
                self.begin_place();
            }
            return;
        };
        if on {
            if let (Some(from), false) = (self.slots[c].resting, self.slots[c].alone) {
                // 7.4: engaged during the rest, the piece begins again at once, the round
                // with it (a close still sounding plays out first).
                self.restart(c, (now + self.ahead).max(from));
                return;
            }
            if let Some(r) = self.slots[c].reader.as_mut() {
                r.set_danger(true, now);
            }
            self.round_in(c);
        } else {
            let until = self.slots[c]
                .reader
                .as_mut()
                .map(|r| {
                    r.set_danger(false, now);
                    r.round_window().1
                })
                .unwrap_or(now as f64);
            let two_bars = ((until - now as f64).round() as i64).max(1);
            let s = &mut self.slots[c];
            s.round.go(now, 0.0, two_bars);
            s.duck.go(now, 1.0, two_bars);
            let alone = s.alone;
            self.log.say(now, Said::RoundOut);
            if alone {
                // The round alone goes out over two bars, starting notes in them (its reader
                // starts none after), and its slot with it.
                self.slots[c].out = Some(Out {
                    t0: now + two_bars,
                    len: 1,
                    cos: false,
                    from: 1.0,
                });
                self.free_at(now + two_bars + 1, 0b111 << (3 * c));
                self.current = None;
            } else {
                self.free_at(now + two_bars, 1 << Self::bus(c, 2));
            }
        }
    }

    fn set_holy(&mut self, on: bool) {
        if on == self.holy {
            return;
        }
        self.holy = on;
        let now = self.now;
        let two = self.secs(2.0);
        let Some(c) = self.current else { return };
        let bus = Self::bus(c, 1);
        self.slots[c].holy.go(now, if on { 1.0 } else { 0.0 }, two);
        if on {
            self.keep_buses(1 << bus);
            self.log.say(now, Said::HolyIn);
            // 8.1: its held notes whose time is past and whose end is not start now, from
            // their first sample, held to their end; those read ahead start at their time.
            let ring = std::mem::replace(&mut self.slots[c].ring, [None; RING]);
            for n in ring.into_iter().flatten() {
                if n.end <= now {
                    continue;
                }
                let start_now = (n.at < now).then_some(now);
                self.queue(&n, bus, start_now);
            }
        } else {
            self.log.say(now, Said::HolyOut);
            self.waits.forget(|b| b == bus);
            self.free_at(now + two, 1 << bus);
        }
    }

    fn sting(&mut self, kind: u8) {
        let Some(set) = self.set else { return };
        // 9: nothing plays after the death's sting until the body stands again.
        if self.off || (self.dead && kind != DEATH) {
            return;
        }
        let now = self.now;
        // 9: the older sting's reader stops and its held voices are let go.
        if self.sting.take().is_some() {
            self.waits.forget(|b| b == STING);
            self.lets_go |= 1 << STING;
        }
        self.keep_buses(1 << STING);
        let at = now + self.ahead;
        let Some(s) = set.streams.get(usize::from(kind)) else {
            return;
        };
        self.sting = Some(Reader::new(s, self.rate, at as f64));
        self.sting_kind = kind;
        self.sting_out = None;
        self.sting_used = true;
        if kind != DEATH {
            let tenth = self.secs(0.1);
            self.sting_duck.go(at, down(18), tenth);
        } else {
            // (The death's sting ducks nothing; an unlock or a trial it cut short gives back
            // what it ducked, for the piece that begins when the body stands: RA4's M3.)
            let second = self.secs(1.0);
            self.sting_duck.go(now, 1.0, second);
        }
        count(&HEARD.stings);
        self.log.say(at, Said::Began(kind));
    }

    /// A note read: queued on its bus, or kept for the holy layer's catch-up.
    fn note(&mut self, slot: usize, n: NoteOn) {
        let s = &mut self.slots[slot];
        let layer = if s.alone || n.of_round || n.track.layer == Layer::Danger {
            2
        } else if n.track.layer == Layer::Holy {
            1
        } else {
            0
        };
        if layer == 1 && !self.holy {
            s.ring[s.ring_next % RING] = Some(n);
            s.ring_next += 1;
            return;
        }
        self.queue(&n, Self::bus(slot, layer), None);
    }

    fn queue(&mut self, n: &NoteOn, bus: u8, start_now: Option<i64>) {
        let Some(set) = self.set else { return };
        let Some(mut spec) = voice_for(&set.bank, n, self.rate) else {
            return;
        };
        if let Some(t) = start_now {
            spec.start = t;
            spec.hold = spec.hold.map(|_| (n.end - t).max(1) as u64);
        } else if !self.in_time(&mut spec) {
            return;
        }
        let pan = n.track.pan;
        if !self.waits.push(Waiting { spec, bus, pan }) {
            count(&HEARD.dropped);
        }
    }

    /// Whether a voice may still start (`late_before`): one that is over is counted and not
    /// started; a held one whose end is to come starts at `late_before` and is held to its end.
    pub fn in_time(&self, spec: &mut gm_model::music::voice::VoiceSpec) -> bool {
        let t = self.late_before;
        if spec.start >= t {
            return true;
        }
        match spec.hold {
            Some(h) if spec.kind == Kind::Held && spec.start + h as i64 > t => {
                spec.hold = Some((spec.start + h as i64 - t) as u64);
                spec.start = t;
                true
            }
            _ => {
                count(&HEARD.late);
                false
            }
        }
    }

    /// Read what the block from `pos` needs (MUSIC.md 3.5): every happening up to its end and
    /// the reading ahead. Returns the buses to free and to let go as the block begins.
    pub fn step(&mut self) -> (u32, u32) {
        self.now = self.pos;
        let (lo, horizon) = (self.pos, self.pos + BLOCK as i64 + self.ahead);
        let mut free = std::mem::take(&mut self.free_now);
        for f in self.frees.iter_mut() {
            if let Some((at, buses)) = *f
                && at <= lo
            {
                free |= buses;
                *f = None;
            }
        }
        for i in 0..SLOTS {
            let all = 0b111 << (3 * i);
            if free & all == all && self.current != Some(i) {
                self.slots[i].used = false;
                self.slots[i].reader = None;
            }
        }
        if free & (1 << STING) != 0 && self.sting.is_none() {
            self.sting_used = false;
        }
        for i in 0..SLOTS {
            self.read_slot(i, horizon);
        }
        self.read_sting(horizon);
        (free, std::mem::take(&mut self.lets_go))
    }

    /// The block is rendered: on to the next.
    pub fn end_block(&mut self) {
        self.pos += BLOCK as i64;
        self.block += 1;
    }

    fn read_slot(&mut self, i: usize, horizon: i64) {
        loop {
            let Some(r) = self.slots[i].reader.as_mut() else {
                return;
            };
            let Some(h) = r.peek() else {
                self.slots[i].reader = None;
                return;
            };
            if h.at() > horizon {
                return;
            }
            r.next();
            match h {
                Happening::Note(n) => self.note(i, n),
                Happening::End { at } => self.ended(i, at),
                Happening::Again { at } => {
                    self.slots[i].resting = None;
                    self.log.say(at, Said::Again(self.slots[i].stream));
                }
                Happening::Tempo { .. } | Happening::Pass { .. } | Happening::Close { .. } => {}
            }
        }
    }

    /// A piece's stream ended: its rest (7.3), or while engaged its beginning again (7.4).
    fn ended(&mut self, i: usize, at: i64) {
        if self.slots[i].alone {
            return;
        }
        self.log.say(at, Said::Rests(self.slots[i].stream));
        if self.engaged && self.current == Some(i) {
            self.restart(i, at);
        } else {
            self.slots[i].resting = Some(at);
        }
    }

    fn read_sting(&mut self, horizon: i64) {
        loop {
            let Some(r) = self.sting.as_mut() else { return };
            let Some(h) = r.peek().filter(|h| h.at() <= horizon) else {
                return;
            };
            r.next();
            match h {
                Happening::Note(n) => self.queue(&n, STING, None),
                Happening::End { at } => {
                    // 9: the rest comes back over a second from the sting's end.
                    if self.sting_kind != DEATH {
                        let second = self.secs(1.0);
                        self.sting_duck.go(at, 1.0, second);
                    }
                    self.sting = None;
                }
                _ => {}
            }
        }
    }

    /// A bus's gain at sample `t`: its layer's, its piece's way out, the ducking and the
    /// music's own gain (MUSIC.md 5.4, 10).
    pub fn gain(&self, bus: u8, t: i64) -> f32 {
        let g = self.gain.at(t);
        if bus == STING {
            return g * self.sting_out.map_or(1.0, |o| o.at(t));
        }
        let s = &self.slots[usize::from(bus) / 3];
        if !s.used {
            return 0.0;
        }
        let g = g * s.out.map_or(1.0, |o| o.at(t)) * self.sting_duck.at(t);
        match bus % 3 {
            0 => g * s.duck.at(t),
            1 => g * s.duck.at(t) * s.holy.at(t),
            _ => g * s.round.at(t),
        }
    }
}

/// The music natively: the conductor and the music's own 32 voices, rendered in the mixer's
/// callback (or the dump's frame clock) into the block before the master and the soft clip
/// (MUSIC.md 10.2).
pub struct Player {
    pub conductor: Conductor,
    pool: gm_model::music::pool::Pool,
    /// Each bus's block, interleaved stereo (made once).
    buses: Vec<f32>,
    /// Frames of the present block already rendered.
    done: usize,
    /// Each bus's gain at frame `gains_from` of the present block and after its last: a line
    /// between them (an order inside a block draws it again from where it takes hold).
    gains: [(f32, f32); BUSES],
    gains_from: usize,
    sounded: u32,
}

impl Player {
    pub fn new(rate: u32) -> Player {
        Player {
            conductor: Conductor::new(rate),
            pool: gm_model::music::pool::Pool::new(gm_model::music::pool::VOICES, rate),
            buses: vec![0.0; BUSES * 2 * BLOCK],
            done: 0,
            gains: [(0.0, 0.0); BUSES],
            gains_from: 0,
            sounded: 0,
        }
    }

    /// An order, taken at the next sample to be rendered (a callback's buffer need not end
    /// on the music's blocks).
    pub fn apply(&mut self, o: Order) {
        self.conductor.now = self.now();
        self.conductor.apply(o);
        if self.done > 0 {
            self.gains_at(self.done);
        }
    }

    /// The next sample to be rendered.
    pub fn now(&self) -> i64 {
        self.conductor.pos + self.done as i64
    }

    fn gains_at(&mut self, from: usize) {
        let (a, b) = (
            self.conductor.pos + from as i64,
            self.conductor.pos + BLOCK as i64,
        );
        for (bus, g) in self.gains.iter_mut().enumerate() {
            *g = (
                self.conductor.gain(bus as u8, a),
                self.conductor.gain(bus as u8, b),
            );
        }
        self.gains_from = from;
    }

    /// Voices sounding now.
    pub fn sounding(&self) -> usize {
        self.pool.sounding()
    }

    /// Write the music's next frames into `out` (interleaved stereo), over what was there.
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let Some(set) = self.conductor.set() else {
            return;
        };
        let frames = out.len() / 2;
        let mut f = 0;
        while f < frames {
            if self.done == 0 {
                self.begin_block();
            }
            let n = (frames - f).min(BLOCK - self.done);
            self.render_part(&set.bank, &mut out[2 * f..2 * (f + n)]);
            f += n;
            self.done += n;
            if self.done == BLOCK {
                self.done = 0;
                self.conductor.end_block();
            }
        }
    }

    fn begin_block(&mut self) {
        let (free, let_go) = self.conductor.step();
        self.pool.free(free);
        self.pool.let_go(let_go);
        self.gains_at(0);
        self.buses.fill(0.0);
        self.sounded = 0;
    }

    /// The present block's frames `done..done + out.len() / 2`.
    fn render_part(&mut self, bank: &Bank, out: &mut [f32]) {
        let pos = self.conductor.pos;
        let (from, to) = (self.done, self.done + out.len() / 2);
        let mut cur = from;
        while cur < to {
            let t = pos + cur as i64;
            while let Some(w) = self.conductor.waits.pop_due(t) {
                count(&HEARD.notes);
                let block = self.conductor.block;
                match self.pool.start_tagged(bank, w.spec, block, w.bus) {
                    gm_model::music::pool::Given::Took(_) => count(&HEARD.taken),
                    gm_model::music::pool::Given::Dropped => count(&HEARD.dropped),
                    gm_model::music::pool::Given::Free => {}
                }
                let stream = match self.conductor.slots.get(usize::from(w.bus) / 3) {
                    Some(slot) => slot.stream,
                    None => self.conductor.sting_kind,
                };
                self.conductor.log.say(
                    t,
                    Said::Voice {
                        bus: w.bus,
                        stream,
                        note: w.spec.note as u8,
                        ratio: w.spec.ratio as f32,
                        left: w.spec.left,
                        right: w.spec.right,
                    },
                );
            }
            HEARD
                .most
                .fetch_max(self.pool.sounding() as u32, Ordering::Relaxed);
            let next = self
                .conductor
                .waits
                .first()
                .map_or(to, |w| ((w.spec.start - pos) as usize).clamp(cur + 1, to));
            self.sounded |= self
                .pool
                .render_tagged(bank, &mut self.buses, BLOCK, cur, next);
            cur = next;
        }
        for bus in 0..BUSES {
            if self.sounded & (1 << bus) == 0 {
                continue;
            }
            let (g0, g1) = self.gains[bus];
            let (at, span) = (self.gains_from, (BLOCK - self.gains_from) as f32);
            let src = &self.buses[2 * bus * BLOCK..2 * (bus + 1) * BLOCK];
            for (k, frame) in out.chunks_exact_mut(2).enumerate() {
                let i = from + k;
                let g = g0 + (g1 - g0) * ((i - at) as f32 / span);
                frame[0] += src[2 * i] * g;
                frame[1] += src[2 * i + 1] * g;
            }
        }
    }
}

/// A place's music (MUSIC.md 11): its piece, and the round of its fights when the piece's own
/// is not meant (a round alone).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub piece: Option<u8>,
    pub round: Option<u8>,
}

/// The music of a map: what its worldspawn says (`gm_music`, `gm_danger`), else by its name
/// as MUSIC.md 11's table has it until the map says it.
pub fn place_of(map: &str, said: &gm_bsp::MapMusic) -> Place {
    let name = map.rsplit('/').next().unwrap_or(map);
    let name = name.strip_suffix(".bsp").unwrap_or(name);
    let piece = match &said.piece {
        Some(p) => p.as_deref().and_then(Set::index),
        None => match name {
            "title" => Set::index("title"),
            "town" => Set::index("valley"),
            "dungeon" => Set::index("dungeon"),
            _ => None,
        },
    };
    Place {
        piece,
        round: said.danger.as_deref().and_then(Set::index),
    }
}

/// The music as the frame knows it: what the client already knows (the place, the holy
/// places, the fight, the own body), told to the player when it changes (MUSIC.md 1.3: nothing
/// on the wire).
pub struct Music {
    queue: super::mixer::Queue,
    /// The browser's half: the fetch, the conductor on the frame, the nodes.
    #[cfg(target_arch = "wasm32")]
    pub web: super::music_web::WebMusic,
    /// Where the installation's set is read from, once the music is on.
    #[cfg(not(target_arch = "wasm32"))]
    assets: Option<std::path::PathBuf>,
    loaded: bool,
    gain: Option<f32>,
    off: bool,
    zone_name: String,
    zone: Place,
    /// On the land: the land's zone whose music is the place's ([`Music::land_zone`]).
    #[cfg(not(target_arch = "wasm32"))]
    land: Option<String>,
    title: bool,
    told: Option<Place>,
    rooms: Vec<gm_bsp::HolyPlace>,
    holy: bool,
    danger: bool,
    alive: Option<bool>,
    /// When the last trial's sting began (seconds of the frame's clock).
    trial_at: Option<f32>,
}

impl Music {
    pub fn new(queue: super::mixer::Queue) -> Music {
        Music {
            queue,
            #[cfg(target_arch = "wasm32")]
            web: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            assets: None,
            loaded: false,
            gain: None,
            off: false,
            zone_name: String::new(),
            zone: Place::default(),
            #[cfg(not(target_arch = "wasm32"))]
            land: None,
            title: false,
            told: None,
            rooms: Vec::new(),
            holy: false,
            danger: false,
            alive: None,
            trial_at: None,
        }
    }

    fn send(&mut self, o: Order) {
        #[cfg(not(target_arch = "wasm32"))]
        self.queue.send(super::mixer::Command::Music(o));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = &self.queue;
            self.web.apply(o);
        }
    }

    /// The page's assets, where the bank and the streams are fetched from once the music is on
    /// and the person's gesture has made the sound's context (WEB.md 4), and the settings.
    #[cfg(target_arch = "wasm32")]
    pub fn start(&mut self, assets: &str, music: u8, off: bool) {
        self.web.start(assets);
        self.set_volume(music, off);
    }

    /// The installation's assets, where the bank and the streams are read from (natively, at
    /// start: MUSIC.md 4.3), and the music's settings.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start(&mut self, assets: std::path::PathBuf, music: u8, off: bool) {
        self.assets = Some(assets);
        self.set_volume(music, off);
    }

    /// The music's volume (0 to 100, its gain `(music / 100)^2`) and the "no music" box
    /// (MUSIC.md 10.2): with the box ticked nothing is read, and the bank is not read until it
    /// is not.
    pub fn set_volume(&mut self, music: u8, off: bool) {
        let v = f32::from(music.min(100)) / 100.0;
        if self.gain != Some(v * v) {
            self.gain = Some(v * v);
            self.send(Order::Gain(v * v));
        }
        if off != self.off {
            self.off = off;
            self.send(Order::Off(off));
        }
        #[cfg(target_arch = "wasm32")]
        self.web.want(!off);
        if !off && !self.loaded {
            self.fetch();
        }
    }

    /// The bank and the streams: natively read from the installation; without them the game
    /// plays without music, and says so.
    fn fetch(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            self.loaded = true;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(assets) = &self.assets {
            self.loaded = true;
            match load(assets) {
                Ok(set) => self.send(Order::Set(SetRef(set))),
                Err(e) => log::warn!("music: none ({e})"),
            }
        }
    }

    /// The zone's welcome named this map (MUSIC.md 11), and what it says when it is loaded.
    pub fn zone(&mut self, map: &str, bsp: Option<&gm_bsp::Bsp>) {
        self.zone_name = map.to_string();
        let said = bsp.map(gm_bsp::Bsp::music).unwrap_or_default();
        self.zone = place_of(map, &said);
        self.rooms = bsp.map(gm_bsp::Bsp::holy_places).unwrap_or_default();
        self.tell();
    }

    /// On the land the place is the land's zone the own body is in (MUSIC.md 11), taken
    /// when the body enters it, where its air's sound is (WORLD.md 2.4): what the zone's air
    /// says of its music, read as a map's worldspawn is (`gm_music`, `gm_danger`), and the
    /// land's holy places. A zone that names no piece has none: on the land nothing goes by
    /// a name. `read` is asked only when `key` is another zone than the last; the player
    /// makes the change of piece (7.6). (The land is the native client's.)
    #[cfg(not(target_arch = "wasm32"))]
    pub fn land_zone(
        &mut self,
        key: &str,
        read: impl FnOnce() -> (gm_bsp::MapMusic, Vec<gm_bsp::HolyPlace>),
    ) {
        if self.land.as_deref() == Some(key) {
            return;
        }
        self.land = Some(key.to_string());
        let (said, rooms) = read();
        self.zone = Place {
            piece: said.piece.flatten().as_deref().and_then(Set::index),
            round: said.danger.as_deref().and_then(Set::index),
        };
        self.rooms = rooms;
        self.tell();
    }

    /// The zone's map is loaded (another than the one there was): what it says of its music
    /// is believed over its name, as its air is (SOUND.md 3).
    pub fn map_loaded(&mut self, bsp: &gm_bsp::Bsp) {
        self.zone = place_of(&self.zone_name, &bsp.music());
        self.rooms = bsp.holy_places();
        self.tell();
    }

    /// The front screens stand (their scene is the map `title`), or not.
    pub fn title(&mut self, up: bool) {
        if up != self.title {
            self.title = up;
            self.tell();
        }
    }

    fn tell(&mut self) {
        // A zone's welcome comes while the front screens still stand: its place is the place
        // from then on (until the zone is left, the screens' is the title).
        let place = if self.title && self.zone_name.is_empty() {
            Place {
                piece: Set::index("title"),
                round: None,
            }
        } else {
            self.zone
        };
        if self.told != Some(place) {
            self.told = Some(place);
            self.send(Order::Place {
                piece: place.piece,
                round: place.round,
            });
        }
    }

    /// The frame: where the own eye is, whether an encounter it was told of is engaged (the
    /// lock the HUD's fight holds), whether the own body lives.
    pub fn frame(&mut self, eye: glam::Vec3, engaged: bool, alive: bool) {
        // (A browser asks the site for the bank from the first frame in a zone: WEB.md 4.2.)
        #[cfg(target_arch = "wasm32")]
        {
            self.web.in_zone = true;
        }
        let holy = !self.title && self.rooms.iter().any(|r| r.contains(eye));
        if holy != self.holy {
            self.holy = holy;
            self.send(Order::Holy(holy));
        }
        if engaged != self.danger {
            self.danger = engaged;
            self.send(Order::Danger(engaged));
        }
        match (self.alive, alive) {
            (Some(true), false) => self.send(Order::Died),
            (Some(false), true) => self.send(Order::Stands),
            _ => {}
        }
        self.alive = Some(alive);
    }

    /// A stage opened ([`UNLOCK`]) or a trial passed ([`TRIAL`]), at `now` seconds. An unlock
    /// a trial's pass brings with it is that trial's sting (decided by package M2: the two
    /// come together, and the newer would cut the older off).
    pub fn sting(&mut self, kind: u8, now: f32) {
        if kind == TRIAL {
            self.trial_at = Some(now);
        } else if self.trial_at.is_some_and(|t| now - t < 6.4) {
            return;
        }
        self.send(Order::Sting(kind));
    }

    /// A zone left (MUSIC.md 7.7): the player fades everything; what the frame knew of the
    /// zone is forgotten.
    pub fn quiet(&mut self) {
        // (A browser has no mixer to carry the `Quiet`, so the player is told here, in both
        // builds; natively the mixer's own `Quiet` says it once more, to no effect. Review
        // RA4's M2.)
        self.send(Order::Quiet);
        #[cfg(target_arch = "wasm32")]
        {
            self.web.in_zone = false;
        }
        self.zone = Place::default();
        self.zone_name.clear();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.land = None;
        }
        self.told = None;
        // (The front screens, if they stand, say their piece again at the next frame: after
        // a join that failed too. RA4's S2.)
        self.title = false;
        self.rooms.clear();
        self.holy = false;
        self.danger = false;
        self.alive = None;
    }
}

/// The music's happenings since the last frame into `--sound-trace` (CLIENT.md 9.1), a line
/// each as the cues' are: `music` its rule; a voice's bank note, ratio and gains in each ear
/// (before its bus's), whose (the stream and its layer); or what began, stopped or rested.
/// Its sample is the dump's: the music's clock is the dump's from the first frame.
#[cfg(not(target_arch = "wasm32"))]
pub fn traced(log: &mut Log, out: &mut impl std::io::Write, frame: (u64, f64), rate: u32) {
    let name = |s: u8| STREAMS.get(usize::from(s)).copied().unwrap_or("?");
    while let Some((at, said)) = log.take() {
        let (what, pitch, left, right, whose) = match said {
            Said::Voice {
                bus,
                stream,
                note,
                ratio,
                left,
                right,
            } => {
                let n = SET.get().and_then(|s| s.bank.notes.get(usize::from(note)));
                let family = n.map_or("?", |n| gm_model::music::FAMILIES[usize::from(n.family)]);
                let layer = match (bus == STING, bus % 3) {
                    (true, _) => "sting",
                    (_, 0) => "base",
                    (_, 1) => "holy",
                    _ => "round",
                };
                (
                    format!("{family}_{}", n.map_or(0, |n| n.stands_for)),
                    format!("{ratio}"),
                    format!("{left}"),
                    format!("{right}"),
                    format!("{}.{layer}", name(stream)),
                )
            }
            other => {
                let what = match other {
                    Said::Began(s) => format!("began:{}", name(s)),
                    Said::Stopped(s) => format!("stopped:{}", name(s)),
                    Said::Rests(s) => format!("rests:{}", name(s)),
                    Said::Again(s) => format!("again:{}", name(s)),
                    Said::RoundIn => "round-in".to_string(),
                    Said::RoundOut => "round-out".to_string(),
                    Said::HolyIn => "holy-in".to_string(),
                    Said::HolyOut => "holy-out".to_string(),
                    Said::Voice { .. } => unreachable!(),
                };
                let dash = || "-".to_string();
                (what, dash(), dash(), dash(), dash())
            }
        };
        let _ = writeln!(
            out,
            "{}\t{:.4}\t{at}\t{:.6}\tmusic\t{what}\t{pitch}\t{left}\t{right}\t{whose}\t-\t-\t-\t-",
            frame.0,
            frame.1,
            at as f64 / f64::from(rate)
        );
    }
}

/// What the report says of the music: the notes started, the pieces, rounds alone and stings
/// begun, the notes dropped and the voices taken, the most voices at once.
pub fn report() -> String {
    let n = |c: &AtomicU32| c.load(Ordering::Relaxed);
    format!(
        " music_set={} music_notes={} music_pieces={} music_rounds={} music_stings={} music_dropped={} music_late={} music_taken={} music_most={}",
        if SET.get().is_some() {
            "loaded"
        } else {
            "none"
        },
        n(&HEARD.notes),
        n(&HEARD.pieces),
        n(&HEARD.rounds),
        n(&HEARD.stings),
        n(&HEARD.dropped),
        n(&HEARD.late),
        n(&HEARD.taken),
        n(&HEARD.most)
    )
}

#[cfg(test)]
pub(crate) mod tests;
