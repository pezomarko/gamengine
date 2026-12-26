//! The voices read ahead and not yet started, in the order they start (MUSIC.md 3.5): a
//! held voice starts its lead before its note, so a note read later may start sooner. A
//! fixed number of places, made once: a mixer's callback pushes and pops without allocating
//! (MUSIC.md 15, decided by package M2). A voice that finds the queue full is not played,
//! and counted.

use super::voice::VoiceSpec;

/// The queue's places: the fullest moment of the first set has 13 voices waiting at once
/// (the valley with its choir, the round and a trial's sting over them, read 150 ms and a
/// block ahead at 44,100 Hz; measured 2026-12-25, package M2).
pub const QUEUED: usize = 64;

/// A voice waiting to start, and what it is of (the player's bus, MUSIC.md 7 to 10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waiting {
    pub spec: VoiceSpec,
    pub bus: u8,
    /// Its track's place, in 64ths (a browser's panner takes it as it is: MUSIC.md 6.4).
    pub pan: i8,
}

/// The waiting voices, in the order of their start; of two that start on one sample, the one
/// read first.
pub struct Queue {
    slots: [Option<Waiting>; QUEUED],
    len: usize,
    /// Voices that found it full.
    pub dropped: u32,
    /// The most that waited at once.
    pub most: usize,
}

impl Default for Queue {
    fn default() -> Queue {
        Queue {
            slots: [None; QUEUED],
            len: 0,
            dropped: 0,
            most: 0,
        }
    }
}

impl Queue {
    /// Put a voice in its place; `false` (and counted) when every place is taken.
    pub fn push(&mut self, w: Waiting) -> bool {
        if self.len == QUEUED {
            self.dropped += 1;
            return false;
        }
        // After every voice that starts on or before it: its place among equals is the
        // order it was read in.
        let at = self.slots[..self.len].partition_point(|s| {
            s.as_ref()
                .is_some_and(|s: &Waiting| s.spec.start <= w.spec.start)
        });
        self.slots.copy_within(at..self.len, at + 1);
        self.slots[at] = Some(w);
        self.len += 1;
        self.most = self.most.max(self.len);
        true
    }

    /// The first voice, without taking it.
    pub fn first(&self) -> Option<&Waiting> {
        self.slots[..self.len].first().and_then(Option::as_ref)
    }

    /// Take the first voice when it starts at or before `sample`.
    pub fn pop_due(&mut self, sample: i64) -> Option<Waiting> {
        let first = *self.first()?;
        if first.spec.start > sample {
            return None;
        }
        self.slots.copy_within(1..self.len, 0);
        self.len -= 1;
        self.slots[self.len] = None;
        Some(first)
    }

    /// Forget every waiting voice of the buses `drop` says (a reader stopped: what it read
    /// ahead is not played).
    pub fn forget(&mut self, drop: impl Fn(u8) -> bool) {
        let mut kept = 0;
        for i in 0..self.len {
            if let Some(w) = self.slots[i]
                && !drop(w.bus)
            {
                self.slots[kept] = Some(w);
                kept += 1;
            }
        }
        for s in &mut self.slots[kept..self.len] {
            *s = None;
        }
        self.len = kept;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::super::Kind;
    use super::*;

    fn at(start: i64, bus: u8) -> Waiting {
        Waiting {
            spec: VoiceSpec {
                note: 0,
                kind: Kind::Rings,
                start,
                ratio: 1.0,
                step: 1.0,
                hold: None,
                release: 1,
                fall: 0.0,
                left: 0.0,
                right: 0.0,
            },
            bus,
            pan: 0,
        }
    }

    #[test]
    fn voices_come_out_in_the_order_they_start_and_a_full_queue_drops() {
        let mut q = Queue::default();
        for (s, b) in [(30, 0), (10, 1), (30, 2), (20, 3), (10, 4)] {
            assert!(q.push(at(s, b)));
        }
        assert_eq!(q.pop_due(5), None);
        let order: Vec<u8> = std::iter::from_fn(|| q.pop_due(100))
            .map(|w| w.bus)
            .collect();
        // Of two on one sample, the one read first.
        assert_eq!(order, [1, 4, 3, 0, 2]);
        for i in 0..QUEUED {
            assert!(q.push(at(i as i64, 0)));
        }
        assert!(!q.push(at(0, 0)));
        assert_eq!((q.dropped, q.most, q.len()), (1, QUEUED, QUEUED));
        q.forget(|b| b == 0);
        assert!(q.is_empty());
    }
}
