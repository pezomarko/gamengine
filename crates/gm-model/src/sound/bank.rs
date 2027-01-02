//! The bank of recorded sounds, `GSB1` (SOUND.md 2.3): each sound's takes, every take an Ogg
//! Vorbis stream of one channel. The takes are encoded alike, so they begin with the same
//! bytes (the codec's tables, some 3.9 KB): the bank holds that head once, and a take is the
//! head and its own rest. Written by `gm-tools samples bank`, read by both builds of the
//! client; nothing here decodes.
//!
//! ```text
//! "GSB1"  u32 rate  u16 takes  u16 sounds  u32 head's bytes
//! a take:   u32 its own bytes  u32 samples
//! a sound:  u8 name's bytes, the name, u8 takes, u16 each (a number of the table above)
//! the head, then the takes' own bytes, in their order
//! ```

use std::ops::Range;

/// What a bank must be, in a sentence, when it is not one.
pub type Refused = String;

/// The most takes a sound may have: what a byte of the table holds.
pub const MAX_TAKES: usize = 255;
/// The most samples a take may have at the bank's rate: thirty seconds of it at 48,000 Hz. A
/// bound on what a damaged table can ask a client to hold.
pub const MAX_SAMPLES: u32 = 30 * 48_000;

/// A take's place in the file, and how long it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    own: Range<usize>,
    pub samples: u32,
}

/// A sound: its name and its takes, by their numbers in [`Table::takes`].
#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub name: String,
    pub takes: Vec<u16>,
}

/// What a bank says of itself: everything but the sounds' bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Samples a second, of every take.
    pub rate: u32,
    pub takes: Vec<Take>,
    pub sounds: Vec<Sound>,
    head: Range<usize>,
}

/// A take to write: its whole stream, and how many samples it holds.
pub struct Written<'a> {
    pub stream: &'a [u8],
    pub samples: u32,
}

/// The bytes read one field after another, each refused past the end.
struct Fields<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Fields<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], Refused> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.data.len());
        let Some(end) = end else {
            return Err(format!(
                "the bank ends at byte {} inside its tables",
                self.data.len()
            ));
        };
        let got = &self.data[self.at..end];
        self.at = end;
        Ok(got)
    }

    fn u8(&mut self) -> Result<usize, Refused> {
        Ok(usize::from(self.bytes(1)?[0]))
    }

    fn u16(&mut self) -> Result<u16, Refused> {
        let b = self.bytes(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, Refused> {
        let b = self.bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

impl Table {
    /// Read a bank's tables, or say in a sentence why it is not one.
    pub fn read(data: &[u8]) -> Result<Table, Refused> {
        let mut f = Fields { data, at: 0 };
        if f.bytes(4).ok() != Some(b"GSB1") {
            return Err("the bank does not begin with GSB1".to_string());
        }
        let rate = f.u32()?;
        if !(8_000..=192_000).contains(&rate) {
            return Err(format!("the bank says {rate} samples a second"));
        }
        let (takes_n, sounds_n) = (usize::from(f.u16()?), usize::from(f.u16()?));
        let head_bytes = f.u32()? as usize;
        let mut lengths = Vec::new();
        for i in 0..takes_n {
            let (own, samples) = (f.u32()? as usize, f.u32()?);
            if samples == 0 || samples > MAX_SAMPLES {
                return Err(format!("take {i} has {samples} samples"));
            }
            lengths.push((own, samples));
        }
        let mut sounds: Vec<Sound> = Vec::new();
        for i in 0..sounds_n {
            let n = f.u8()?;
            let name = std::str::from_utf8(f.bytes(n)?)
                .map_err(|_| format!("sound {i} has a name that is no text"))?
                .to_string();
            let of = f.u8()?;
            let mut takes = Vec::with_capacity(of);
            for _ in 0..of {
                let t = f.u16()?;
                if usize::from(t) >= takes_n {
                    return Err(format!("{name} has take {t} of {takes_n}"));
                }
                takes.push(t);
            }
            if name.is_empty() || takes.is_empty() || sounds.iter().any(|s| s.name == name) {
                return Err(format!(
                    "sound {i} ({name}) has no name, no take or another sound's name"
                ));
            }
            sounds.push(Sound { name, takes });
        }
        let mut at = f.at;
        let mut next = |n: usize| -> Result<Range<usize>, Refused> {
            let end = at.checked_add(n).filter(|e| *e <= data.len());
            let end = end
                .ok_or_else(|| format!("the bank is {} bytes: its tables say more", data.len()))?;
            let r = at..end;
            at = end;
            Ok(r)
        };
        let head = next(head_bytes)?;
        let mut takes = Vec::with_capacity(takes_n);
        for (own, samples) in lengths {
            takes.push(Take {
                own: next(own)?,
                samples,
            });
        }
        if at != data.len() {
            return Err(format!(
                "the bank is {} bytes: its tables say {at}",
                data.len()
            ));
        }
        Ok(Table {
            rate,
            takes,
            sounds,
            head,
        })
    }

    /// A take's stream whole: the head and its own bytes, out of the bank it was read from.
    pub fn stream(&self, data: &[u8], take: usize) -> Vec<u8> {
        let (head, own) = (
            &data[self.head.clone()],
            &data[self.takes[take].own.clone()],
        );
        let mut out = Vec::with_capacity(head.len() + own.len());
        out.extend_from_slice(head);
        out.extend_from_slice(own);
        out
    }

    /// The number of a sound by its name.
    pub fn find(&self, name: &str) -> Option<u16> {
        self.sounds
            .iter()
            .position(|s| s.name == name)
            .map(|i| i as u16)
    }

    /// Every take decoded, in samples.
    pub fn samples(&self) -> usize {
        self.takes.iter().map(|t| t.samples as usize).sum()
    }
}

/// How many bytes every stream begins with alike.
fn common(streams: &[Written]) -> usize {
    let Some(first) = streams.first() else {
        return 0;
    };
    streams.iter().fold(first.stream.len(), |n, t| {
        let same = first.stream.iter().zip(t.stream);
        n.min(same.take_while(|(a, b)| a == b).count())
    })
}

/// Write a bank: its takes (each encoded alike) and its sounds, by name and the takes'
/// numbers.
pub fn write(rate: u32, takes: &[Written], sounds: &[Sound]) -> Result<Vec<u8>, Refused> {
    let small = |n: usize, what: &str| -> Result<u16, Refused> {
        u16::try_from(n).map_err(|_| format!("{n} {what}: a bank holds 65,535"))
    };
    let (takes_n, sounds_n) = (small(takes.len(), "takes")?, small(sounds.len(), "sounds")?);
    let head = common(takes);
    let mut out = b"GSB1".to_vec();
    out.extend(rate.to_le_bytes());
    out.extend(takes_n.to_le_bytes());
    out.extend(sounds_n.to_le_bytes());
    out.extend((head as u32).to_le_bytes());
    for t in takes {
        out.extend(((t.stream.len() - head) as u32).to_le_bytes());
        out.extend(t.samples.to_le_bytes());
    }
    for s in sounds {
        if s.name.len() > 255 || s.takes.len() > MAX_TAKES {
            return Err(format!("{}: a name or a list of takes past 255", s.name));
        }
        out.push(s.name.len() as u8);
        out.extend(s.name.as_bytes());
        out.push(s.takes.len() as u8);
        for t in &s.takes {
            out.extend(t.to_le_bytes());
        }
    }
    if let Some(first) = takes.first() {
        out.extend(&first.stream[..head]);
    }
    for t in takes {
        out.extend(&t.stream[head..]);
    }
    // (What is written reads back: the tables' own rules are the reader's.)
    Table::read(&out)?;
    Ok(out)
}

/// The next of a sound's takes, never the one before it again (SOUND.md 2.3): `last` is the
/// place of the one before among its `takes` (none yet: `u8::MAX`), `turn` a number that is
/// another at every sound started. With three takes or more the order is no fixed round.
pub fn next_take(takes: usize, last: u8, turn: u32) -> u8 {
    let n = takes.min(MAX_TAKES) as u32;
    if n < 2 {
        return 0;
    }
    let h = turn.wrapping_mul(0x9e37_79b9);
    let h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d) >> 16;
    if u32::from(last) >= n {
        return (h % n) as u8;
    }
    ((u32::from(last) + 1 + h % (n - 1)) % n) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Vec<u8> {
        let (a, b) = (b"headers, then a".to_vec(), b"headers, then bb".to_vec());
        let takes = [(&a, 10), (&b, 20)].map(|(s, samples)| Written { stream: s, samples });
        let sound = |name: &str, takes: &[u16]| Sound {
            name: name.to_string(),
            takes: takes.to_vec(),
        };
        write(
            48_000,
            &takes,
            &[sound("one", &[0]), sound("both", &[1, 0])],
        )
        .expect("writes")
    }

    #[test]
    fn a_bank_gives_back_each_take_whole_and_holds_their_head_once() {
        let bank = small();
        let t = Table::read(&bank).expect("reads");
        assert_eq!((t.rate, t.takes.len(), t.samples()), (48_000, 2, 30));
        assert_eq!(t.stream(&bank, 0), b"headers, then a");
        assert_eq!(t.stream(&bank, 1), b"headers, then bb");
        assert_eq!(t.find("both"), Some(1));
        assert_eq!(t.sounds[1].takes, [1, 0]);
        assert_eq!(t.find("none"), None);
        let heads = bank.windows(8).filter(|w| *w == b"headers,").count();
        assert_eq!(heads, 1);
    }

    /// Cut at any byte, or with a byte more, it is refused, and never read past its end.
    #[test]
    fn a_damaged_bank_is_refused() {
        let good = small();
        for n in 0..good.len() {
            assert!(Table::read(&good[..n]).is_err(), "cut at {n}");
        }
        let mut long = good.clone();
        long.push(0);
        assert!(Table::read(&long).is_err());
        // Any one byte of the tables wrong: read or refused, never a panic.
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] ^= 0xff;
            if let Ok(t) = Table::read(&bad) {
                (0..t.takes.len()).for_each(|k| drop(t.stream(&bad, k)));
            }
        }
    }

    /// The director's "several takes should rotate": no take twice running, every take heard,
    /// and three takes not in one fixed round.
    #[test]
    fn no_take_is_played_twice_running_and_every_one_is() {
        for takes in 2..=6usize {
            let (mut last, mut heard, mut steps) = (u8::MAX, vec![0; takes], [0; 6]);
            for turn in 0..600 {
                let next = next_take(takes, last, turn);
                assert!(usize::from(next) < takes && next != last, "{takes} takes");
                if last != u8::MAX {
                    steps[(usize::from(next) + takes - usize::from(last)) % takes] += 1;
                }
                heard[usize::from(next)] += 1;
                last = next;
            }
            assert!(heard.iter().all(|n| *n > 600 / takes / 2), "{heard:?}");
            assert!(takes < 3 || steps[1..takes].iter().all(|n| *n > 50));
        }
        assert_eq!(next_take(1, 0, 7), 0);
    }
}
