//! The music's voices (MUSIC.md 6): a pool of their own, apart from the game's 32, and who
//! loses a voice when none is free: the one whose present level is lowest.

use super::bank::Bank;
use super::voice::{Voice, VoiceSpec, declick_fall};

/// The pool's size (MUSIC.md 6.2): the fullest moment of the first set needs 29 on the bank.
pub const VOICES: usize = 32;

/// What became of a note that asked for a voice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Given {
    /// A free voice.
    Free,
    /// The quietest voice was taken from its note; its present level then.
    Took(f32),
    /// Every voice started in this block: the note is not played.
    Dropped,
}

/// The voices, a fixed number of them: nothing is allocated after [`Pool::new`]. Each has a
/// tag, what a player says it is of (a bus of MUSIC.md 7 to 10: a piece's layer, a sting),
/// by which it is rendered, let go and freed.
pub struct Pool {
    voices: Vec<Voice>,
    tags: Vec<u8>,
    declick_fall: f32,
}

impl Pool {
    pub fn new(size: usize, rate: u32) -> Pool {
        Pool {
            voices: vec![Voice::SILENT; size],
            tags: vec![0; size],
            declick_fall: declick_fall(rate),
        }
    }

    /// Give a note a voice in block `block` (MUSIC.md 6.3): a free one, or the one whose present
    /// level is lowest of those that did not start in this block; that one's last output is
    /// carried on by the new voice and dies away in half a millisecond.
    pub fn start(&mut self, bank: &Bank, spec: VoiceSpec, block: u64) -> Given {
        self.start_tagged(bank, spec, block, 0)
    }

    /// [`Pool::start`], the voice tagged.
    pub fn start_tagged(&mut self, bank: &Bank, spec: VoiceSpec, block: u64, tag: u8) -> Given {
        if let Some(i) = self.voices.iter().position(|v| !v.active) {
            self.voices[i] = Voice::new(spec, block);
            self.tags[i] = tag;
            return Given::Free;
        }
        let quietest = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.block != block)
            .map(|(i, v)| (i, v.level(bank)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, level)) = quietest else {
            return Given::Dropped;
        };
        let carried = self.voices[i].output(bank);
        let mut v = Voice::new(spec, block);
        v.declick = carried;
        self.voices[i] = v;
        self.tags[i] = tag;
        Given::Took(level)
    }

    /// Add every voice's next frames to `out` (interleaved stereo).
    pub fn render(&mut self, bank: &Bank, out: &mut [f32]) {
        for v in self.voices.iter_mut().filter(|v| v.active) {
            v.render(bank, out, self.declick_fall);
        }
    }

    /// Add every voice's frames `from..to` into its tag's stretch of `out`: tag `t`'s frames
    /// are `out[2 * (t * stride + from)..2 * (t * stride + to)]`. Returns the tags that
    /// sounded, a bit each.
    pub fn render_tagged(
        &mut self,
        bank: &Bank,
        out: &mut [f32],
        stride: usize,
        from: usize,
        to: usize,
    ) -> u32 {
        let mut sounded = 0;
        for (v, &t) in self.voices.iter_mut().zip(&self.tags) {
            if !v.active {
                continue;
            }
            let base = usize::from(t) * stride;
            v.render(
                bank,
                &mut out[2 * (base + from)..2 * (base + to)],
                self.declick_fall,
            );
            sounded |= 1 << t;
        }
        sounded
    }

    /// Free every voice whose tag is among `tags` (a bit each): at once, its fade over.
    pub fn free(&mut self, tags: u32) {
        for (v, &t) in self.voices.iter_mut().zip(&self.tags) {
            if tags & (1 << t) != 0 {
                v.active = false;
            }
        }
    }

    /// Let go every held voice whose tag is among `tags` (MUSIC.md 9).
    pub fn let_go(&mut self, tags: u32) {
        for (v, &t) in self.voices.iter_mut().zip(&self.tags) {
            if v.active && tags & (1 << t) != 0 {
                v.let_go();
            }
        }
    }

    /// Voices sounding now.
    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// Voices sounding now whose tag is among `tags` (a bit each).
    pub fn voices_tagged(&self, tags: u32) -> usize {
        self.voices
            .iter()
            .zip(&self.tags)
            .filter(|(v, t)| v.active && tags & (1 << **t) != 0)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::super::Kind;
    use super::super::bank::tests::small;
    use super::*;

    fn spec(note: usize, gain: f32, hold: Option<u64>) -> VoiceSpec {
        VoiceSpec {
            note,
            kind: if hold.is_some() {
                Kind::Held
            } else {
                Kind::Rings
            },
            start: 0,
            ratio: 1.0,
            step: 1.0,
            hold,
            release: 100,
            fall: 0.93,
            left: gain,
            right: gain,
        }
    }

    #[test]
    fn the_quietest_voice_is_taken_and_never_one_of_this_block() {
        let bank = Bank::read(&small()).unwrap();
        let mut pool = Pool::new(3, 22_050);
        assert_eq!(pool.start(&bank, spec(0, 0.5, None), 0), Given::Free);
        assert_eq!(pool.start(&bank, spec(0, 0.1, None), 0), Given::Free);
        assert_eq!(pool.start(&bank, spec(2, 0.3, Some(400)), 0), Given::Free);
        // All three started in this block: a fourth note is not played.
        assert_eq!(pool.start(&bank, spec(0, 0.9, None), 0), Given::Dropped);
        let mut out = vec![0.0; 2 * 64];
        pool.render(&bank, &mut out);
        // In the next block the quietest goes: the one at a gain of 0.1.
        let Given::Took(level) = pool.start(&bank, spec(1, 0.9, None), 1) else {
            panic!("a voice should have been taken");
        };
        // (64 frames into a note of 400 samples: its part 10 of 64.)
        let quiet = 0.2 * bank.notes[0].parts[10];
        assert!((level - quiet).abs() < 1e-6, "{level} against {quiet}");
        assert!(pool.voices.iter().any(|v| v.spec.left == 0.5));
        assert!(!pool.voices.iter().any(|v| v.spec.left == 0.1));
        // The taken voice's output is carried on by the new one and dies away.
        let taker = pool.voices.iter().find(|v| v.spec.left == 0.9).unwrap();
        assert!(taker.declick.0 != 0.0);
    }

    #[test]
    fn a_held_note_counts_at_its_loops_level_before_it_has_spoken() {
        let bank = Bank::read(&small()).unwrap();
        let held = Voice::new(spec(2, 0.5, Some(400)), 0);
        // At its first sample the held note counts at its loop's level, not its beginning's.
        assert_eq!(held.level(&bank), 1.0 * bank.notes[2].loop_level);
        assert!(bank.notes[2].loop_level > bank.notes[2].parts[0]);
    }
}
