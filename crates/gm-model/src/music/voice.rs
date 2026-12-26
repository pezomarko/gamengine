//! How a note becomes a voice (MUSIC.md 5): which note of the bank at what pitch, the five
//! kinds, the lead, the gain and the place between the ears; and the voice that plays it,
//! sample by sample, as a native mixer runs it. A browser builds its source node from the
//! same [`VoiceSpec`] (MUSIC.md 6.4).

use super::Kind;
use super::bank::{Bank, sample_value};
use super::clock::NoteOn;
use super::num::{db, exp, exp2, half_up, ms_to_samples, sin_cos};

/// Everything a note asks of a voice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceSpec {
    /// The note of the bank it plays.
    pub note: usize,
    pub kind: Kind,
    /// The sample it starts on: a held voice its lead before the note's time.
    pub start: i64,
    /// The note's pitch over the bank note's rate: `2^((pitch - root) / 12)`, held to 0.25..4.
    pub ratio: f64,
    /// Bank samples a sample of the mixer: the ratio times the note's rate over the mixer's.
    pub step: f64,
    /// Samples it sounds before it is let go (held from its start, or rung for its length);
    /// `None` when it plays its note out.
    pub hold: Option<u64>,
    /// Samples of its letting go, and the multiplier a sample that takes it to -60 dB in them.
    pub release: u64,
    pub fall: f32,
    /// Its gain in each ear.
    pub left: f32,
    pub right: f32,
}

/// The voice a note asks for at a mixer's `rate`, or `None` when the bank has no note for it.
pub fn voice_for(bank: &Bank, on: &NoteOn, rate: u32) -> Option<VoiceSpec> {
    let inst = *bank.instruments.get(usize::from(on.track.instrument))?;
    let note = bank.pick(inst.family, on.pitch)?;
    let n = &bank.notes[note];
    let ratio = match inst.kind {
        Kind::AsItIs => 1.0,
        Kind::Tuned => exp2((f64::from(on.pitch) - 60.0) / 12.0),
        Kind::Rings | Kind::Held | Kind::Stopped => {
            exp2((f64::from(on.pitch) * 100.0 - f64::from(n.root)) / 1200.0)
        }
    }
    .clamp(0.25, 4.0);
    let lead = if inst.kind == Kind::Held {
        ms_to_samples(u32::from(inst.lead_ms), rate) as i64
    } else {
        0
    };
    let start = on.at - lead;
    let hold = match inst.kind {
        Kind::Held | Kind::Stopped => Some((on.end - start).max(1) as u64),
        _ => None,
    };
    let release = ms_to_samples(u32::from(inst.release_ms), rate).max(1);
    let level = f64::from(on.level) / 127.0;
    let half_db = i32::from(on.track.gain) + i32::from(inst.level) + i32::from(on.stream_gain);
    let gain = level * level * db(f64::from(half_db) / 2.0);
    // Constant power: left cos, right sin of (pan / 64 + 1) x 45 degrees.
    let (s, c) = sin_cos((f64::from(on.track.pan) / 64.0 + 1.0) * std::f64::consts::FRAC_PI_4);
    Some(VoiceSpec {
        note,
        kind: inst.kind,
        start,
        ratio,
        step: ratio * f64::from(n.rate) / f64::from(rate),
        hold,
        release,
        fall: exp(-6.9078 / release as f64) as f32,
        left: (gain * c) as f32,
        right: (gain * s) as f32,
    })
}

/// The time constant a taken voice's last output dies away with, seconds (as the mixer's).
pub const DECLICK_SECS: f64 = 0.0005;

/// What a taken voice's carried output is multiplied by a sample, at `rate`.
pub fn declick_fall(rate: u32) -> f32 {
    exp(-1.0 / (DECLICK_SECS * f64::from(rate))) as f32
}

/// A voice that plays: its spec, its cursor in the bank's note, and how far it is.
#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub spec: VoiceSpec,
    /// Bank samples from the note's first; finer than an `f32` (MUSIC.md 5.1).
    cursor: f64,
    /// Samples it has put out.
    age: u64,
    /// 1 until it is let go, then times `fall` a sample.
    env: f32,
    /// A taken voice's last output, dying away (MUSIC.md 6.3).
    pub declick: (f32, f32),
    pub active: bool,
    /// The block it started in: a note never takes a voice that started in the same block.
    pub block: u64,
}

impl Voice {
    pub const SILENT: Voice = Voice {
        spec: VoiceSpec {
            note: 0,
            kind: Kind::Rings,
            start: 0,
            ratio: 1.0,
            step: 1.0,
            hold: None,
            release: 1,
            fall: 0.0,
            left: 0.0,
            right: 0.0,
        },
        cursor: 0.0,
        age: 0,
        env: 1.0,
        declick: (0.0, 0.0),
        active: false,
        block: 0,
    };

    pub fn new(spec: VoiceSpec, block: u64) -> Voice {
        Voice {
            spec,
            active: true,
            block,
            ..Voice::SILENT
        }
    }

    /// Its note's sample where the cursor is, interpolated; `None` past the note's end. A loop's
    /// last sample has its first for a neighbour.
    pub fn sample(&self, bank: &Bank) -> Option<f32> {
        let note = &bank.notes[self.spec.note];
        let x = bank.of(self.spec.note);
        let i = self.cursor as usize;
        let j = match note.looped {
            Some((a, b)) if i + 1 == b as usize => a as usize,
            _ => i + 1,
        };
        if j >= x.len() {
            return None;
        }
        let frac = (self.cursor - i as f64) as f32;
        Some(sample_value(x[i]) * (1.0 - frac) + sample_value(x[j]) * frac)
    }

    /// Whether it has been let go.
    pub fn released(&self) -> bool {
        self.spec.hold.is_some_and(|h| self.age > h)
    }

    /// Its present level: its gain in both ears times its note's level where its cursor is; a
    /// held note at its loop's level until it is let go, and times its release after
    /// (MUSIC.md 6.3).
    pub fn level(&self, bank: &Bank) -> f32 {
        let note = &bank.notes[self.spec.note];
        let at = if note.looped.is_some() {
            note.loop_level
        } else {
            let part = (self.cursor * super::bank::PARTS as f64 / note.len as f64) as usize;
            note.parts[part.min(super::bank::PARTS - 1)]
        };
        (self.spec.left + self.spec.right) * self.env * at
    }

    /// What it puts out now, both ears (the take-over carries it on).
    pub fn output(&self, bank: &Bank) -> (f32, f32) {
        let s = if self.active {
            self.sample(bank).unwrap_or(0.0) * self.env
        } else {
            0.0
        };
        (
            s * self.spec.left + self.declick.0,
            s * self.spec.right + self.declick.1,
        )
    }

    /// Add its next frames to `out` (interleaved stereo); it goes quiet when it is over.
    pub fn render(&mut self, bank: &Bank, out: &mut [f32], declick_fall: f32) {
        let note = &bank.notes[self.spec.note];
        let wrap = note.looped.map(|(a, b)| (f64::from(b), f64::from(b - a)));
        // (`sample`'s arithmetic, the note's samples and its loop looked up once a block: the
        // same bits, `gm-tools music render`'s fingerprint unchanged.)
        let x = bank.of(self.spec.note);
        let join = note.looped.map(|(a, b)| (b as usize - 1, a as usize));
        for frame in out.chunks_exact_mut(2) {
            if !self.active {
                return;
            }
            let i = self.cursor as usize;
            let j = match join {
                Some((last, first)) if i == last => first,
                _ => i + 1,
            };
            if j >= x.len() {
                self.active = false;
                return;
            }
            let frac = (self.cursor - i as f64) as f32;
            let s = sample_value(x[i]) * (1.0 - frac) + sample_value(x[j]) * frac;
            if let Some(h) = self.spec.hold
                && self.age >= h
            {
                self.env *= self.spec.fall;
                if self.age >= h + self.spec.release - 1 {
                    self.active = false;
                }
            }
            let s = s * self.env;
            frame[0] += s * self.spec.left + self.declick.0;
            frame[1] += s * self.spec.right + self.declick.1;
            self.declick.0 *= declick_fall;
            self.declick.1 *= declick_fall;
            self.age += 1;
            self.cursor += self.spec.step;
            if let Some((end, len)) = wrap
                && self.cursor >= end
            {
                self.cursor -= len;
            }
        }
    }

    /// Samples it has put out.
    pub fn age(&self) -> u64 {
        self.age
    }

    /// Let it go now, if it is held and not let go yet (MUSIC.md 9: an older sting's held
    /// voices); a ringing voice rings on.
    pub fn let_go(&mut self) {
        if let Some(h) = self.spec.hold
            && self.age < h
        {
            self.spec.hold = Some(self.age);
        }
    }
}

/// A note's time, rounded as the clock rounds it: for a caller that has a time and no reader.
pub fn sample_of(time: f64) -> i64 {
    half_up(time)
}

#[cfg(test)]
mod tests {
    use super::super::clock::{Happening, Reader};
    use super::super::stream::Stream;
    use super::super::stream::tests::VECTOR;
    use super::*;

    fn bank() -> Bank {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/music/music.gmb");
        Bank::read(&std::fs::read(path).expect("the bank is committed")).expect("it reads")
    }

    /// MUSIC.md 5.5: the voices of the vector's first pass on the bank at 22,050 Hz.
    #[test]
    fn the_first_pass_of_the_vector_gives_the_pages_voices() {
        let bank = bank();
        let s = Stream::read(&VECTOR).unwrap();
        let mut r = Reader::new(&s, 22_050, 0.0);
        let mut got = Vec::new();
        while let Some(h) = r.next() {
            match h {
                Happening::Note(n) => got.push((n, voice_for(&bank, &n, 22_050).unwrap())),
                Happening::Pass { pass: 2, .. } => break,
                _ => {}
            }
        }
        // (time, bank note, ratio, start, held, left, right)
        let want = [
            (0, 0, 1.000000, 0, None, 0.10894, 0.06712),
            (9_188, 1, 0.749154, 9_188, None, 0.08607, 0.05304),
            (55_125, 0, 1.000000, 55_125, None, 0.05682, 0.03501),
            (55_125, 1, 0.749154, 55_125, None, 0.05682, 0.03501),
            (55_125, 4, 0.889356, 54_463, Some(37_412), 0.10562, 0.15808),
            (82_688, 1, 1.000000, 82_688, None, 0.05682, 0.03501),
            (91_875, 4, 1.120519, 91_213, Some(63_137), 0.10562, 0.15808),
        ];
        assert_eq!(got.len(), want.len());
        for ((on, v), w) in got.iter().zip(want) {
            assert_eq!(on.at, w.0);
            assert_eq!(v.note, w.1, "the bank's note at {}", w.0);
            assert!((v.ratio - w.2).abs() < 5e-7, "ratio {} at {}", v.ratio, w.0);
            assert_eq!(v.start, w.3);
            assert_eq!(v.hold, w.4);
            // The page prints five places; the sixth is rounding.
            assert!(
                (f64::from(v.left) - w.5).abs() <= 6e-6,
                "left {} at {}",
                v.left,
                w.0
            );
            assert!(
                (f64::from(v.right) - w.6).abs() <= 6e-6,
                "right {} at {}",
                v.right,
                w.0
            );
        }
        let flute = got[4].1;
        assert_eq!(flute.release, 3_528);
        assert!((f64::from(flute.fall) - 0.998044).abs() < 5e-7);
    }

    #[test]
    fn a_ringing_voice_plays_its_note_out_and_a_held_one_is_let_go() {
        let bank = bank();
        let s = Stream::read(&VECTOR).unwrap();
        let mut r = Reader::new(&s, 22_050, 0.0);
        let mut specs = Vec::new();
        while let Some(h) = r.next() {
            if let Happening::Note(n) = h {
                specs.push(voice_for(&bank, &n, 22_050).unwrap());
            }
            if specs.len() == 5 {
                break;
            }
        }
        let fall = declick_fall(22_050);
        let count = |spec: VoiceSpec| {
            let mut v = Voice::new(spec, 0);
            let mut buf = vec![0.0f32; 2 * 200_000];
            v.render(&bank, &mut buf, fall);
            assert!(!v.active);
            v.age()
        };
        // harp_50 at a ratio of 1: every sample but the last is a cursor's place (52,919).
        assert_eq!(count(specs[0]), 52_919);
        // harp_62 at 0.749154: the page's 64,751 steps from its first sample.
        assert_eq!(count(specs[1]), 64_752);
        // The flute: held 37,412 samples, then 3,528 of letting go.
        assert_eq!(count(specs[4]), 37_412 + 3_528);
    }
}
