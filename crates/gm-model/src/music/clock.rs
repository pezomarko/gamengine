//! The clock and the reading of a stream (MUSIC.md 3 and 7): the time of every event in
//! samples, kept as a fraction; the loop, its passes, the close and the rest; and the danger
//! round laid over a piece on the piece's own clock (MUSIC.md 8.2).
//!
//! The reader is pulled: [`Reader::next`] gives the next happening in the order of its time,
//! and a player reads every happening up to its read-ahead (MUSIC.md 3.5) before it renders a
//! block. Nothing here allocates.

use super::num::half_up;
use super::stream::{Event, Stream, Track};
use super::{DRUMS, Layer, MusicError, StreamKind, refuse};

/// How far ahead of the clock the reader reads, in seconds (MUSIC.md 3.5): a held voice
/// starts up to 120 ms before its note.
pub const READ_AHEAD_SECS: f64 = 0.150;

/// A note to be started, with the samples its time and its end fall on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteOn {
    /// The sample the note's time falls on (a held voice starts its lead before it).
    pub at: i64,
    /// The sample its length ends on.
    pub end: i64,
    /// The track it is of, in the stream it is of.
    pub track: Track,
    /// Its pitch as it is played: the round's moved onto the piece's notes (MUSIC.md 8.2).
    pub pitch: u8,
    pub level: u8,
    pub ticks: u32,
    /// The gain of the stream it is of, half decibels: the piece's, or the round's own.
    pub stream_gain: i8,
    /// A note of the danger round, not of the piece.
    pub of_round: bool,
}

/// What the reading comes to, in the order of its time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happening {
    Note(NoteOn),
    /// A change of tempo, units a minute from this sample on.
    Tempo {
        at: i64,
        tempo: u16,
    },
    /// A pass of the loop begins (the first is 1).
    Pass {
        at: i64,
        pass: u32,
    },
    /// The last pass is over: the close is read (it may be empty).
    Close {
        at: i64,
    },
    /// The stream's end: a piece's rest begins; a sting is over.
    End {
        at: i64,
    },
    /// The rest is over: the piece begins again from tick 0 at the tempo of its head.
    Again {
        at: i64,
    },
}

impl Happening {
    pub fn at(&self) -> i64 {
        match *self {
            Happening::Note(n) => n.at,
            Happening::Tempo { at, .. }
            | Happening::Pass { at, .. }
            | Happening::Close { at }
            | Happening::End { at }
            | Happening::Again { at } => at,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// What stands before the loop: once.
    Before,
    /// A pass of the loop.
    Loop,
    /// What stands after the loop.
    Close,
    /// After the stream's end, before the rest is over.
    Rest,
    Done,
}

/// The round over a piece: its stream, how its notes move, and where its reading stands.
struct Round<'a> {
    stream: &'a Stream,
    /// The round's own three notes, and the piece's they become.
    from: [u8; 3],
    to: [u8; 3],
    /// Every other pitch moves by the difference of the centres.
    shift: i16,
    /// The lap the next note is of (laps begin at the piece's loop start plus a whole number of
    /// rounds), and the next note's index in the round's events.
    lap: i64,
    next: usize,
    /// Whether `lap` has been put for the stretch being read.
    placed: bool,
}

impl Round<'_> {
    fn length(&self) -> i64 {
        i64::from(self.stream.length)
    }

    fn pitch(&self, track: Track, pitch: u8) -> u8 {
        if DRUMS.contains(&track.instrument) {
            return pitch;
        }
        match self.from.iter().position(|&p| p == pitch) {
            Some(i) => self.to[i],
            None => (i16::from(pitch) + self.shift).clamp(0, 127) as u8,
        }
    }
}

/// One sitting after another of a piece (or a sting once, or a round alone on its own clock),
/// at a mixer's rate.
pub struct Reader<'a> {
    piece: &'a Stream,
    round: Option<Round<'a>>,
    rate: f64,
    /// The time of `tick`, in samples since the reader began, a fraction kept.
    time: f64,
    tick: u32,
    tempo: u16,
    phase: Phase,
    /// The index of the next event of the piece to read.
    next: usize,
    pass: u32,
    passes: u32,
    /// An encounter is engaged: the piece does not come to rest (MUSIC.md 7.4).
    engaged: bool,
    holy: bool,
    /// The round starts notes whose time is at or after this (a bar line), and before
    /// `round_until`.
    round_from: f64,
    round_until: f64,
    /// Stop at the stream's end instead of resting: what a render of one sitting wants.
    once: bool,
    peeked: Option<Happening>,
}

impl<'a> Reader<'a> {
    /// A reader of `piece` at `rate` samples a second, its tick 0 at sample `start`. A piece
    /// plays its loop as often as its head says; a layer read by itself plays its round on its
    /// own clock (MUSIC.md 11), once a pass; a sting once.
    pub fn new(piece: &'a Stream, rate: u32, start: f64) -> Reader<'a> {
        Reader {
            piece,
            round: None,
            rate: f64::from(rate),
            time: start,
            tick: 0,
            tempo: piece.tempo,
            phase: Phase::Before,
            next: 0,
            pass: 0,
            passes: u32::from(piece.plays.max(1)),
            engaged: false,
            holy: false,
            // A layer read by itself is the round alone (MUSIC.md 8.2, 11): in at once.
            round_from: if piece.kind == StreamKind::Layer {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            },
            round_until: f64::INFINITY,
            once: false,
            peeked: None,
        }
    }

    /// The danger round laid over the piece (MUSIC.md 8.2): out until [`Reader::set_danger`].
    pub fn with_round(mut self, round: &'a Stream) -> Result<Reader<'a>, MusicError> {
        let Some(to) = self.piece.danger else {
            return refuse("the piece has no danger notes: no round is laid over it".to_string());
        };
        let Some(from) = round.danger else {
            return refuse("the round's head names no notes it is written on".to_string());
        };
        if round.kind != StreamKind::Layer
            || round.ticks_per_unit != self.piece.ticks_per_unit
            || round.units_per_bar != self.piece.units_per_bar
        {
            return refuse(format!(
                "a round of {} units a bar is not laid over a piece of {}",
                round.units_per_bar, self.piece.units_per_bar
            ));
        }
        self.round = Some(Round {
            stream: round,
            from,
            to,
            shift: i16::from(to[0]) - i16::from(from[0]),
            lap: 0,
            next: 0,
            placed: false,
        });
        Ok(self)
    }

    /// How many passes of the loop before the close (the head's `plays` by default).
    pub fn passes(mut self, passes: u32) -> Self {
        self.passes = passes.max(1);
        self
    }

    /// End at the stream's end: no rest, no beginning again.
    pub fn once(mut self) -> Self {
        self.once = true;
        self
    }

    /// The holy layer in or out (MUSIC.md 8.1): its notes are started only while it is in.
    pub fn set_holy(&mut self, holy: bool) {
        self.holy = holy;
    }

    /// An encounter engaged or cleared (MUSIC.md 8.2, 7.4), `now` the clock's sample. Engaged:
    /// the round's notes are started from the piece's first bar line at least the read-ahead
    /// after `now`, and the piece does not come to rest. Cleared: the round starts notes for
    /// two bars more (they are its fade's) and then none.
    pub fn set_danger(&mut self, engaged: bool, now: i64) {
        self.engaged = engaged;
        let ahead = now as f64 + READ_AHEAD_SECS * self.rate;
        if engaged {
            self.round_from = self.bar_line_at_or_after(ahead);
            self.round_until = f64::INFINITY;
        } else if self.round_until.is_infinite() {
            let two_bars = self.ticks_to_samples(2 * self.piece.bar_ticks(), self.tempo);
            self.round_until = now as f64 + two_bars;
        }
    }

    /// The times the round starts notes between (MUSIC.md 8.2): from the bar line it comes in
    /// on to two bars after the encounter cleared; infinite while it does not end.
    pub fn round_window(&self) -> (f64, f64) {
        (self.round_from, self.round_until)
    }

    /// The round in from the piece's first tick to the end of its last pass (a render's
    /// `--with danger`): the piece still closes when its passes are over.
    pub fn danger_from_start(&mut self) {
        self.round_from = f64::NEG_INFINITY;
        self.round_until = f64::INFINITY;
    }

    /// Ticks at a tempo, in samples: `ticks x rate x 60 / (tempo x ticks a unit)`.
    fn ticks_to_samples(&self, ticks: u32, tempo: u16) -> f64 {
        (f64::from(ticks) * self.rate * 60.0)
            / (f64::from(tempo) * f64::from(self.piece.ticks_per_unit))
    }

    /// The time of the first bar line of the piece at or after the time `t`, walking from where
    /// the reading stands through the changes of tempo of the stretch it is in; the stretch's
    /// end (a bar line) when none comes before it.
    fn bar_line_at_or_after(&self, t: f64) -> f64 {
        let (_, hi) = self.stretch();
        let bar = self.piece.bar_ticks();
        let (mut time, mut tick, mut tempo) = (self.time, self.tick, self.tempo);
        let mut changes = self.piece.events[self.next..]
            .iter()
            .take_while(|(at, _)| *at < hi)
            .filter_map(|&(at, e)| match e {
                Event::Tempo(v) => Some((at, v)),
                Event::Note { .. } => None,
            })
            .peekable();
        let mut line = tick.div_ceil(bar) * bar;
        loop {
            let to = line.min(hi);
            while let Some(&(at, v)) = changes.peek() {
                if at >= to {
                    break;
                }
                time += self.ticks_to_samples(at - tick, tempo);
                tick = at;
                tempo = v;
                changes.next();
            }
            time += self.ticks_to_samples(to - tick, tempo);
            tick = to;
            if time >= t || to >= hi {
                return time;
            }
            line += bar;
        }
    }

    /// The ticks the present phase reads, `lo..hi`.
    fn stretch(&self) -> (u32, u32) {
        let p = self.piece;
        match self.phase {
            Phase::Before if self.is_sting() => (0, p.length),
            Phase::Before => (0, p.loop_start),
            Phase::Loop => (p.loop_start, p.loop_end),
            Phase::Close => (p.loop_end, p.length),
            Phase::Rest | Phase::Done => (p.length, p.length),
        }
    }

    fn is_sting(&self) -> bool {
        self.piece.kind == StreamKind::Sting || self.piece.loop_end == 0
    }

    /// The next happening, without taking it.
    pub fn peek(&mut self) -> Option<Happening> {
        if self.peeked.is_none() {
            self.peeked = self.read();
        }
        self.peeked
    }

    /// The next happening of the reading, in the order of time; `None` once it is over.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Happening> {
        match self.peeked.take() {
            Some(h) => Some(h),
            None => self.read(),
        }
    }

    fn read(&mut self) -> Option<Happening> {
        loop {
            match self.phase {
                Phase::Done => return None,
                Phase::Rest => {
                    let p = self.piece;
                    let ticks = u32::from(p.rest_bars) * p.bar_ticks();
                    self.time += self.ticks_to_samples(ticks, p.tempo);
                    self.begin_again();
                    return Some(Happening::Again {
                        at: half_up(self.time),
                    });
                }
                _ => {}
            }
            if let Some(h) = self.read_in_stretch() {
                return Some(h);
            }
            if let Some(h) = self.end_of_stretch() {
                return Some(h);
            }
        }
    }

    fn begin_again(&mut self) {
        self.phase = Phase::Before;
        self.tick = 0;
        self.tempo = self.piece.tempo;
        self.next = 0;
        self.pass = 0;
        if let Some(r) = self.round.as_mut() {
            r.placed = false;
        }
    }

    /// The stretch is read: on to the next phase, saying so.
    fn end_of_stretch(&mut self) -> Option<Happening> {
        let (_, hi) = self.stretch();
        self.time += self.ticks_to_samples(hi - self.tick, self.tempo);
        self.tick = hi;
        let at = half_up(self.time);
        let p = self.piece;
        if self.is_sting() {
            self.phase = Phase::Done;
            return Some(Happening::End { at });
        }
        match self.phase {
            Phase::Before => self.begin_pass(1),
            Phase::Loop if self.pass < self.passes || self.engaged => {
                self.begin_pass(self.pass + 1)
            }
            Phase::Loop => {
                self.phase = Phase::Close;
                self.seek(p.loop_end);
                Some(Happening::Close { at })
            }
            _ => {
                self.phase = if self.once || p.kind == StreamKind::Layer {
                    Phase::Done
                } else {
                    Phase::Rest
                };
                Some(Happening::End { at })
            }
        }
    }

    fn begin_pass(&mut self, pass: u32) -> Option<Happening> {
        self.phase = Phase::Loop;
        self.pass = pass;
        self.seek(self.piece.loop_start);
        if let Some(r) = self.round.as_mut() {
            r.placed = false;
        }
        Some(Happening::Pass {
            at: half_up(self.time),
            pass,
        })
    }

    /// Read on from `tick` (the time does not jump: the loop's jump is a jump of the tick).
    fn seek(&mut self, tick: u32) {
        self.tick = tick;
        self.next = self.piece.events.partition_point(|&(t, _)| t < tick);
    }

    /// The next event of the stretch, the piece's or the round's, whichever comes first.
    fn read_in_stretch(&mut self) -> Option<Happening> {
        let (lo, hi) = self.stretch();
        loop {
            let piece_next = self
                .piece
                .events
                .get(self.next)
                .filter(|(t, _)| *t < hi)
                .copied();
            let round_next = self.round_next(lo, hi);
            let take_piece = match (piece_next, round_next) {
                (None, None) => return None,
                (Some((t, _)), Some((rt, _, _))) => i64::from(t) <= rt,
                (Some(_), None) => true,
                (None, Some(_)) => false,
            };
            if take_piece {
                let (t, e) = piece_next.expect("chosen");
                self.next += 1;
                self.advance_to(t);
                match e {
                    Event::Tempo(v) => {
                        self.tempo = v;
                        return Some(Happening::Tempo {
                            at: half_up(self.time),
                            tempo: v,
                        });
                    }
                    Event::Note {
                        track,
                        pitch,
                        ticks,
                        level,
                    } => {
                        let tr = self.piece.tracks[usize::from(track)];
                        let wanted = match tr.layer {
                            Layer::Base => true,
                            Layer::Holy => self.holy,
                            // (A piece's own danger tracks play while the round would.)
                            Layer::Danger => {
                                self.time >= self.round_from && self.time < self.round_until
                            }
                        };
                        if wanted {
                            return Some(Happening::Note(
                                self.note_on(tr, pitch, ticks, level, false, hi),
                            ));
                        }
                    }
                }
            } else {
                let (rt, ev, _) = round_next.expect("chosen");
                let r = self.round.as_mut().expect("a round");
                r.next += 1;
                if r.next == r.stream.events.len() {
                    r.next = 0;
                    r.lap += 1;
                }
                let tick = rt as u32;
                self.advance_to(tick);
                if let Event::Note {
                    track,
                    pitch,
                    ticks,
                    level,
                } = ev
                {
                    let r = self.round.as_ref().expect("a round");
                    let tr = r.stream.tracks[usize::from(track)];
                    let pitch = r.pitch(tr, pitch);
                    let on = self.note_on(tr, pitch, ticks, level, true, hi);
                    if self.time >= self.round_from && self.time < self.round_until {
                        return Some(Happening::Note(on));
                    }
                }
            }
        }
    }

    /// The round's next event in the stretch `lo..hi`, at its tick in the piece: `None` when the
    /// round is not laid or not in, or in the close and the rest (MUSIC.md 8.2).
    fn round_next(&mut self, lo: u32, hi: u32) -> Option<(i64, Event, ())> {
        if self.phase == Phase::Close || self.round_until <= self.time {
            return None;
        }
        let a = i64::from(self.piece.loop_start);
        let r = self.round.as_mut()?;
        if r.stream.events.is_empty() {
            return None;
        }
        // On entering a stretch the round's reading is put on its lap: the first whose notes
        // can fall at or after `lo` (the round's tick is the piece's less its loop start,
        // modulo the round's length).
        let length = r.length();
        if !r.placed {
            r.placed = true;
            r.lap = (i64::from(lo) - a).div_euclid(length);
            r.next = 0;
        }
        loop {
            let (t, e) = r.stream.events[r.next];
            let at = a + r.lap * length + i64::from(t);
            if at >= i64::from(hi) {
                return None;
            }
            if at >= i64::from(lo) && at >= i64::from(self.tick) {
                return Some((at, e, ()));
            }
            r.next += 1;
            if r.next == r.stream.events.len() {
                r.next = 0;
                r.lap += 1;
            }
        }
    }

    fn advance_to(&mut self, tick: u32) {
        if tick > self.tick {
            self.time += self.ticks_to_samples(tick - self.tick, self.tempo);
            self.tick = tick;
        }
    }

    /// A note at the reading's tick: its end through the changes of tempo inside it (MUSIC.md
    /// 3.3), those of the stretch it is read in; past the stretch's end at the tempo then.
    fn note_on(
        &self,
        track: Track,
        pitch: u8,
        ticks: u32,
        level: u8,
        round: bool,
        hi: u32,
    ) -> NoteOn {
        let start = self.tick;
        let stop = start.saturating_add(ticks);
        let (mut at, mut tempo, mut t) = (start, self.tempo, self.time);
        for &(tick, e) in &self.piece.events[self.next..] {
            if tick >= stop || tick >= hi {
                break;
            }
            if let Event::Tempo(v) = e
                && tick > start
            {
                t += self.ticks_to_samples(tick - at, tempo);
                at = tick;
                tempo = v;
            }
        }
        t += self.ticks_to_samples(stop - at, tempo);
        let stream = if round {
            self.round.as_ref().expect("a round").stream
        } else {
            self.piece
        };
        NoteOn {
            at: half_up(self.time),
            end: half_up(t),
            track,
            pitch,
            level,
            ticks,
            stream_gain: stream.gain,
            of_round: round,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::stream::tests::VECTOR;
    use super::*;

    fn sitting(rate: u32) -> Vec<(i64, String)> {
        let s = Stream::read(&VECTOR).unwrap();
        let mut r = Reader::new(&s, rate, 0.0);
        let mut out = Vec::new();
        while let Some(h) = r.next() {
            let line = match h {
                Happening::Note(n) => {
                    format!("note {} {} ends {}", n.track.instrument, n.pitch, n.end)
                }
                Happening::Tempo { tempo, .. } => format!("tempo {tempo}"),
                Happening::Pass { pass, .. } => format!("pass {pass}"),
                Happening::Close { .. } => "close".to_string(),
                Happening::End { .. } => "end".to_string(),
                Happening::Again { .. } => {
                    out.push((h.at(), "again".to_string()));
                    break;
                }
            };
            out.push((h.at(), line));
        }
        out
    }

    #[test]
    fn one_sitting_of_the_vector_at_22050_is_the_pages_table() {
        let want: Vec<(i64, &str)> = vec![
            (0, "note 0 50 ends 9188"),
            (9_188, "note 0 57 ends 18375"),
            (55_125, "pass 1"),
            (55_125, "tempo 144"),
            (55_125, "note 0 50 ends 82688"),
            (55_125, "note 0 57 ends 82688"),
            (55_125, "note 1 77 ends 91875"),
            (82_688, "note 0 62 ends 87281"),
            (91_875, "note 1 81 ends 154350"),
            (137_813, "tempo 120"),
            (170_888, "pass 2"),
            (170_888, "tempo 144"),
            (170_888, "note 0 50 ends 198450"),
            (170_888, "note 0 57 ends 198450"),
            (170_888, "note 1 77 ends 207638"),
            (198_450, "note 0 62 ends 203044"),
            (207_638, "note 1 81 ends 270113"),
            (253_575, "tempo 120"),
            (286_650, "close"),
            (286_650, "end"),
            (341_775, "again"),
        ];
        let got = sitting(22_050);
        let got: Vec<(i64, &str)> = got.iter().map(|(a, s)| (*a, s.as_str())).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn one_sitting_at_48000_falls_on_the_pages_samples() {
        let got = sitting(48_000);
        let at = |what: &str, nth: usize| {
            got.iter()
                .filter(|(_, s)| s.starts_with(what))
                .nth(nth)
                .map(|(a, _)| *a)
        };
        assert_eq!(at("note 0 50", 0), Some(0));
        assert_eq!(at("note 0 57", 0), Some(20_000));
        assert_eq!(at("pass 1", 0), Some(120_000));
        assert_eq!(at("note 0 62", 0), Some(180_000));
        assert_eq!(at("note 1 81", 0), Some(200_000));
        assert!(got.iter().any(|(_, s)| s == "note 1 81 ends 336000"));
        assert_eq!(at("tempo 120", 0), Some(300_000));
        assert_eq!(at("pass 2", 0), Some(372_000));
        assert_eq!(at("note 0 62", 1), Some(432_000));
        assert_eq!(at("note 1 81", 1), Some(452_000));
        assert_eq!(at("tempo 120", 1), Some(552_000));
        assert_eq!(at("end", 0), Some(624_000));
        assert_eq!(at("again", 0), Some(744_000));
    }

    #[test]
    fn a_round_read_by_itself_plays_its_notes_on_its_own_clock() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/built/music/danger-6.gms"
        );
        let s = Stream::read(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(s.kind, StreamKind::Layer);
        let mut r = Reader::new(&s, 22_050, 0.0).passes(2);
        let notes = std::iter::from_fn(|| r.next())
            .filter(|h| matches!(h, Happening::Note(_)))
            .count();
        assert_eq!(notes, 2 * s.notes());
    }

    #[test]
    fn an_engaged_encounter_holds_the_piece_in_its_loop() {
        let s = Stream::read(&VECTOR).unwrap();
        let mut r = Reader::new(&s, 22_050, 0.0);
        r.set_danger(true, 0);
        let passes = std::iter::from_fn(|| r.next())
            .take(60)
            .filter(|h| matches!(h, Happening::Pass { .. }))
            .count();
        assert!(passes > 2, "{passes} passes: it came to rest");
    }
}
