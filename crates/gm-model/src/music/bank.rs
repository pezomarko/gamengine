//! The bank of recorded notes, `GMB1` (MUSIC.md 4): read, refused with a sentence when
//! damaged, and measured once (every note's level in 64 equal parts, MUSIC.md 6.3).

use super::{FAMILIES, INSTRUMENTS, Kind, MusicError, refuse};

/// How an instrument plays its family's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instrument {
    /// A number of [`FAMILIES`].
    pub family: u8,
    pub kind: Kind,
    pub release_ms: u16,
    pub lead_ms: u8,
    /// Half decibels.
    pub level: i8,
}

/// How many equal parts a note's level is measured in.
pub const PARTS: usize = 64;

/// One recorded note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub family: u8,
    /// The note it stands for: a pitch takes the nearest of its family.
    pub stands_for: u8,
    /// Its samples a second.
    pub rate: u16,
    /// Its pitch as measured, in cents (100 times a MIDI number).
    pub root: u16,
    /// Where its samples begin in [`Bank::samples`], and how many.
    pub offset: usize,
    pub len: usize,
    /// The loop's first sample and the sample after its last; `None` for a note without one.
    pub looped: Option<(u32, u32)>,
    /// Its level in [`PARTS`] equal parts of its length (the RMS of each, full scale 1).
    pub parts: [f32; PARTS],
    /// The level of its loop (the RMS over it), or of the whole note without one.
    pub loop_level: f32,
}

/// The bank: fourteen instruments in the stream's order, its notes and their samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Bank {
    pub instruments: Vec<Instrument>,
    pub notes: Vec<Note>,
    pub samples: Vec<i16>,
}

/// One sample as the voices read it: full scale is 32,768.
pub fn sample_value(s: i16) -> f32 {
    f32::from(s) / 32_768.0
}

fn rms(x: &[i16]) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    let sum: f64 = x
        .iter()
        .map(|&s| f64::from(sample_value(s)) * f64::from(sample_value(s)))
        .sum();
    (sum / x.len() as f64).sqrt() as f32
}

impl Bank {
    /// Read a bank, or say in a sentence why it is not one.
    pub fn read(data: &[u8]) -> Result<Bank, MusicError> {
        if data.len() < 6 || &data[..4] != b"GMB1" {
            return refuse("the bank does not begin with GMB1".to_string());
        }
        let (ni, nn) = (usize::from(data[4]), usize::from(data[5]));
        if ni != INSTRUMENTS.len() {
            return refuse(format!(
                "the bank has {ni} instruments: a stream names {}",
                INSTRUMENTS.len()
            ));
        }
        let tables = 6 + 6 * ni + 18 * nn;
        if data.len() < tables {
            return refuse(format!(
                "the bank ends at byte {} inside its tables ({tables} bytes)",
                data.len()
            ));
        }
        let u16_at = |p: usize| u16::from_le_bytes([data[p], data[p + 1]]);
        let u32_at =
            |p: usize| u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
        let mut instruments = Vec::with_capacity(ni);
        for (i, name) in INSTRUMENTS.iter().enumerate() {
            let p = 6 + 6 * i;
            let (family, kind) = (data[p], data[p + 1]);
            let Some(kind) = Kind::from_byte(kind).filter(|_| usize::from(family) < FAMILIES.len())
            else {
                return refuse(format!(
                    "instrument {i} ({}) has family {family} and kind {kind}: there are {} families \
                     and five kinds",
                    name,
                    FAMILIES.len()
                ));
            };
            instruments.push(Instrument {
                family,
                kind,
                release_ms: u16_at(p + 2),
                lead_ms: data[p + 4],
                level: data[p + 5] as i8,
            });
        }
        let mut notes = Vec::with_capacity(nn);
        let mut offset = 0usize;
        for n in 0..nn {
            let p = 6 + 6 * ni + 18 * n;
            let (family, stands_for, rate, root) =
                (data[p], data[p + 1], u16_at(p + 2), u16_at(p + 4));
            let (len, a, b) = (u32_at(p + 6) as usize, u32_at(p + 10), u32_at(p + 14));
            if usize::from(family) >= FAMILIES.len() || rate == 0 || len < 2 {
                return refuse(format!(
                    "note {n} has family {family}, {rate} samples a second and {len} samples"
                ));
            }
            let looped = match (a, b) {
                (0, 0) => None,
                (a, b) if a < b && b as usize <= len => Some((a, b)),
                _ => {
                    return refuse(format!(
                        "note {n}'s loop {a} to {b} is not a stretch of its {len} samples"
                    ));
                }
            };
            notes.push(Note {
                family,
                stands_for,
                rate,
                root,
                offset,
                len,
                looped,
                parts: [0.0; PARTS],
                loop_level: 0.0,
            });
            offset += len;
        }
        if data.len() != tables + 2 * offset {
            return refuse(format!(
                "the bank is {} bytes: its tables say {}",
                data.len(),
                tables + 2 * offset
            ));
        }
        let samples: Vec<i16> = data[tables..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();
        let mut bank = Bank {
            instruments,
            notes,
            samples,
        };
        bank.measure();
        bank.check_families()?;
        Ok(bank)
    }

    /// Every note's level in 64 equal parts, and its loop's: what a voice's present level is
    /// read from when a voice must be taken (MUSIC.md 6.3).
    fn measure(&mut self) {
        for i in 0..self.notes.len() {
            let x = self.of(i);
            let n = x.len();
            let mut parts = [0.0; PARTS];
            for (k, part) in parts.iter_mut().enumerate() {
                *part = rms(&x[k * n / PARTS..(k + 1) * n / PARTS]);
            }
            let loop_level = match self.notes[i].looped {
                Some((a, b)) => rms(&x[a as usize..b as usize]),
                None => rms(x),
            };
            let note = &mut self.notes[i];
            note.parts = parts;
            note.loop_level = loop_level;
        }
    }

    /// Every instrument's family has a note, and a held instrument's notes have loops.
    fn check_families(&self) -> Result<(), MusicError> {
        for (i, inst) in self.instruments.iter().enumerate() {
            let mut of = self
                .notes
                .iter()
                .filter(|n| n.family == inst.family)
                .peekable();
            if of.peek().is_none() {
                return refuse(format!(
                    "instrument {i} ({}) plays the family {} and the bank has no note of it",
                    INSTRUMENTS[i],
                    FAMILIES[usize::from(inst.family)]
                ));
            }
            if inst.kind == Kind::Held && of.any(|n| n.looped.is_none()) {
                return refuse(format!(
                    "instrument {i} ({}) is held and a note of its family has no loop",
                    INSTRUMENTS[i]
                ));
            }
        }
        Ok(())
    }

    /// The samples of note `i`: none once they are let go ([`Bank::let_go_samples`]).
    pub fn of(&self, i: usize) -> &[i16] {
        let n = &self.notes[i];
        self.samples.get(n.offset..n.offset + n.len).unwrap_or(&[])
    }

    /// Let the samples go, once a browser has made them its own audio buffers (WEB.md 4.2):
    /// what the ledger that takes voices reads of a note (its rate, length, loop, its level in
    /// parts and its loop's) stays, and [`Bank::of`] is empty from then on.
    pub fn let_go_samples(&mut self) {
        self.samples = Vec::new();
    }

    /// The note of a family a pitch takes: the one whose "note it stands for" is nearest, of two
    /// equally near the lower (MUSIC.md 5.1).
    pub fn pick(&self, family: u8, pitch: u8) -> Option<usize> {
        self.notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.family == family)
            .min_by_key(|(_, n)| (n.stands_for.abs_diff(pitch), n.stands_for))
            .map(|(i, _)| i)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small bank of the GMB1 form: every family a note or two, the held ones looped.
    pub fn small() -> Vec<u8> {
        let mut out = b"GMB1".to_vec();
        // The fourteen instruments as the composer's bank has them.
        let rows: [(u8, u8, u16, u8, i8); 14] = [
            (0, 0, 0, 0, -9),
            (1, 1, 160, 30, -8),
            (2, 1, 550, 100, -10),
            (2, 1, 550, 100, -8),
            (2, 1, 550, 100, -7),
            (2, 1, 550, 100, -14),
            (3, 1, 650, 120, -5),
            (3, 1, 650, 120, -3),
            (4, 0, 0, 0, -7),
            (5, 3, 0, 0, 8),
            (6, 1, 140, 30, -11),
            (7, 0, 0, 0, 2),
            (0, 2, 250, 0, -7),
            (8, 4, 0, 0, 8),
        ];
        let notes: [(u8, u8, u16, u32, u32, u32); 10] = [
            (0, 50, 5000, 400, 0, 0),
            (0, 62, 6200, 400, 0, 0),
            (1, 79, 7903, 600, 100, 600),
            (2, 57, 5701, 600, 100, 600),
            (3, 57, 5702, 600, 100, 600),
            (4, 38, 3799, 200, 0, 0),
            (5, 36, 3600, 200, 0, 0),
            (6, 70, 7000, 600, 100, 600),
            (7, 60, 6000, 300, 0, 0),
            (8, 60, 6000, 200, 0, 0),
        ];
        out.extend([14, notes.len() as u8]);
        for (f, k, r, l, v) in rows {
            out.extend([f, k]);
            out.extend(r.to_le_bytes());
            out.extend([l, v as u8]);
        }
        for (f, s, root, n, a, b) in notes {
            out.extend([f, s]);
            out.extend(22_050u16.to_le_bytes());
            out.extend(root.to_le_bytes());
            out.extend(n.to_le_bytes());
            out.extend(a.to_le_bytes());
            out.extend(b.to_le_bytes());
        }
        for (i, &(_, _, _, n, _, _)) in notes.iter().enumerate() {
            for k in 0..n {
                // A ramp up and a tone: something whose level changes along the note.
                let v = (k as i32 * 37 + i as i32 * 101) % 2000 - 1000;
                out.extend((v as i16 * (1 + (k as i16 / 50))).to_le_bytes());
            }
        }
        out
    }

    #[test]
    fn a_bank_reads_and_is_measured() {
        let b = Bank::read(&small()).expect("reads");
        assert_eq!(b.instruments.len(), 14);
        assert_eq!(b.notes.len(), 10);
        assert_eq!(b.notes[2].looped, Some((100, 600)));
        assert!(
            b.notes
                .iter()
                .all(|n| n.loop_level > 0.0 && n.parts[63] > 0.0)
        );
        // The nearest note of the family; of two equally near, the lower (56 is 6 from 50 and
        // from 62).
        assert_eq!(b.pick(0, 56), Some(0));
        assert_eq!(b.pick(0, 57), Some(1));
        assert_eq!(b.pick(0, 20), Some(0));
    }

    /// WEB.md 4.2: a browser lets the samples go once they are its buffers; what the ledger
    /// reads of each note stays as it was measured, and a note's samples are then none.
    #[test]
    fn the_samples_let_go_leave_what_the_ledger_reads() {
        let mut b = Bank::read(&small()).expect("reads");
        let notes = b.notes.clone();
        assert!(!b.samples.is_empty() && !b.of(2).is_empty());
        b.let_go_samples();
        assert_eq!(b.samples.capacity(), 0, "the memory itself is let go");
        assert_eq!(b.notes, notes);
        assert!((0..b.notes.len()).all(|i| b.of(i).is_empty()));
        assert_eq!(b.pick(0, 56), Some(0));
    }

    #[test]
    fn a_damaged_bank_is_refused_with_a_sentence() {
        let good = small();
        let mut bad = good.clone();
        bad[0] = b'X';
        assert_eq!(
            Bank::read(&bad).unwrap_err().0,
            "the bank does not begin with GMB1"
        );
        let e = Bank::read(&good[..good.len() - 1]).unwrap_err().0;
        assert!(e.contains("its tables say"), "{e}");
        for n in [0, 5, 10, 100, 200] {
            assert!(Bank::read(&good[..n]).is_err());
        }
        // A held instrument (the flute) whose note has lost its loop.
        let mut bad = good.clone();
        let p = 6 + 6 * 14 + 18 * 2 + 10;
        bad[p..p + 8].fill(0);
        let e = Bank::read(&bad).unwrap_err().0;
        assert!(
            e.contains("is held and a note of its family has no loop"),
            "{e}"
        );
    }
}
