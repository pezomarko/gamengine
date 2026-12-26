//! A stream of notes, `GMS2` (MUSIC.md 2): read, and refused with a sentence when damaged.

use super::{INSTRUMENTS, Layer, MusicError, StreamKind, refuse};

/// One track: which instrument plays it, when its notes are started, its gain and its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    /// A number of [`INSTRUMENTS`].
    pub instrument: u8,
    pub layer: Layer,
    /// Half decibels.
    pub gain: i8,
    /// Sixty-fourths: -64 left, 64 right.
    pub pan: i8,
}

/// One event of a stream, at its tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A note of a track: its pitch (a MIDI number), its length in ticks, its level (1 to 127).
    Note {
        track: u8,
        pitch: u8,
        ticks: u32,
        level: u8,
    },
    /// The tempo from this tick on, in units a minute.
    Tempo(u16),
}

/// A stream read whole: its head, its tracks and its events with their ticks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub kind: StreamKind,
    pub ticks_per_unit: u8,
    pub units_per_bar: u8,
    /// Units a minute at tick 0.
    pub tempo: u16,
    /// The stream's own gain, half decibels.
    pub gain: i8,
    /// The centre, the fifth and the note under the centre; `None` when the head says 0 0 0.
    pub danger: Option<[u8; 3]>,
    pub plays: u8,
    pub rest_bars: u8,
    /// Ticks.
    pub length: u32,
    /// The ticks the loop begins and ends at (both 0 in a sting).
    pub loop_start: u32,
    pub loop_end: u32,
    pub tracks: Vec<Track>,
    /// In the order of their ticks, as the stream holds them.
    pub events: Vec<(u32, Event)>,
}

struct Bytes<'a> {
    data: &'a [u8],
    at: usize,
}

impl Bytes<'_> {
    fn byte(&mut self, what: &str) -> Result<u8, MusicError> {
        match self.data.get(self.at) {
            Some(&b) => {
                self.at += 1;
                Ok(b)
            }
            None => refuse(format!(
                "the stream ends at byte {} inside {what}",
                self.data.len()
            )),
        }
    }

    fn u16(&mut self, what: &str) -> Result<u16, MusicError> {
        let lo = self.byte(what)?;
        let hi = self.byte(what)?;
        Ok(u16::from_le_bytes([lo, hi]))
    }

    /// Seven bits a byte, low bits first; at most five bytes (32 bits).
    fn varint(&mut self, what: &str) -> Result<u32, MusicError> {
        let start = self.at;
        let mut n: u64 = 0;
        for i in 0..5 {
            let b = self.byte(what)?;
            n |= u64::from(b & 0x7f) << (7 * i);
            if b & 0x80 == 0 {
                return u32::try_from(n)
                    .or_else(|_| refuse(format!("{what} at byte {start} is more than 32 bits")));
            }
        }
        refuse(format!("{what} at byte {start} goes on past five bytes"))
    }
}

impl Stream {
    /// Read a stream, or say in a sentence why it is not one.
    pub fn read(data: &[u8]) -> Result<Stream, MusicError> {
        if data.len() < 4 || &data[..4] != b"GMS2" {
            return refuse("the stream does not begin with GMS2".to_string());
        }
        let mut b = Bytes { data, at: 4 };
        let kind = match b.byte("its head")? {
            0 => StreamKind::Piece,
            1 => StreamKind::Layer,
            2 => StreamKind::Sting,
            k => {
                return refuse(format!(
                    "the stream's kind is {k}: 0 a piece, 1 a layer, 2 a sting"
                ));
            }
        };
        let ticks_per_unit = b.byte("its head")?;
        let units_per_bar = b.byte("its head")?;
        let tempo = b.u16("its head")?;
        let gain = b.byte("its head")? as i8;
        let danger = [
            b.byte("its head")?,
            b.byte("its head")?,
            b.byte("its head")?,
        ];
        let plays = b.byte("its head")?;
        let rest_bars = b.byte("its head")?;
        if ticks_per_unit == 0 || units_per_bar == 0 || tempo == 0 {
            return refuse(format!(
                "the stream's head says {ticks_per_unit} ticks a unit, {units_per_bar} units a bar \
                 and a tempo of {tempo}: none of them may be 0"
            ));
        }
        let danger = match danger {
            [0, 0, 0] => None,
            [a, f, u] if a > 0 && f > 0 && u > 0 && a < 128 && f < 128 && u < 128 => Some(danger),
            _ => {
                return refuse(format!(
                    "the stream's danger notes are {danger:?}: three pitches, or 0 0 0"
                ));
            }
        };
        let length = b.varint("its length")?;
        let loop_start = b.varint("its loop")?;
        let loop_end = b.varint("its loop")?;
        if loop_start > loop_end || loop_end > length {
            return refuse(format!(
                "the loop {loop_start} to {loop_end} is not a stretch of the stream's {length} ticks"
            ));
        }
        if kind != StreamKind::Sting && loop_end == 0 {
            return refuse("a piece or a layer needs a loop: its head says 0 to 0".to_string());
        }
        // (Its reader would go round an empty loop for ever without its time moving: natively
        // in the device's callback. Review RA4's N1.)
        if kind != StreamKind::Sting && loop_start == loop_end {
            return refuse(format!(
                "the loop {loop_start} to {loop_end} has no ticks: a piece or a layer goes round it"
            ));
        }
        let tracks = Self::read_tracks(&mut b)?;
        let events = Self::read_events(&mut b, &tracks, length)?;
        if b.at != data.len() {
            return refuse(format!(
                "the stream goes on {} bytes past where its last event ends (byte {})",
                data.len() - b.at,
                b.at
            ));
        }
        Ok(Stream {
            kind,
            ticks_per_unit,
            units_per_bar,
            tempo,
            gain,
            danger,
            plays,
            rest_bars,
            length,
            loop_start,
            loop_end,
            tracks,
            events,
        })
    }

    fn read_tracks(b: &mut Bytes) -> Result<Vec<Track>, MusicError> {
        let count = b.byte("its tracks")?;
        let mut tracks = Vec::with_capacity(usize::from(count));
        for t in 0..count {
            let instrument = b.byte("its tracks")?;
            let layer = b.byte("its tracks")?;
            let gain = b.byte("its tracks")? as i8;
            let pan = b.byte("its tracks")? as i8;
            if usize::from(instrument) >= INSTRUMENTS.len() {
                return refuse(format!(
                    "track {t} names instrument {instrument}: there are {}",
                    INSTRUMENTS.len()
                ));
            }
            let layer = match layer {
                0 => Layer::Base,
                1 => Layer::Danger,
                2 => Layer::Holy,
                l => return refuse(format!("track {t} has layer {l}: 0 base, 1 danger, 2 holy")),
            };
            if !(-64..=64).contains(&pan) {
                return refuse(format!("track {t} has its place at {pan}/64: -64 to 64"));
            }
            tracks.push(Track {
                instrument,
                layer,
                gain,
                pan,
            });
        }
        Ok(tracks)
    }

    fn read_events(
        b: &mut Bytes,
        tracks: &[Track],
        length: u32,
    ) -> Result<Vec<(u32, Event)>, MusicError> {
        let count = b.varint("its count of events")?;
        // (A note is five bytes at the least: a count the bytes left cannot hold is damage.)
        if count as usize > (b.data.len() - b.at) / 2 {
            return refuse(format!(
                "the stream says {count} events and has {} bytes left",
                b.data.len() - b.at
            ));
        }
        let mut events = Vec::with_capacity(count as usize);
        let mut tick: u32 = 0;
        for e in 0..count {
            let delta = b.varint("an event")?;
            tick = tick
                .checked_add(delta)
                .filter(|t| *t <= length)
                .map_or_else(
                    || {
                        refuse(format!(
                            "event {e} falls past the stream's length of {length} ticks"
                        ))
                    },
                    Ok,
                )?;
            let head = b.byte("an event")?;
            let event = match head {
                128 => {
                    let tempo = b.u16("a change of tempo")?;
                    if tempo == 0 {
                        return refuse(format!("event {e} at tick {tick} sets a tempo of 0"));
                    }
                    Event::Tempo(tempo)
                }
                129.. => {
                    return refuse(format!(
                        "event {e} at tick {tick} begins with the byte {head}: a note is under 128, \
                         a change of tempo 128"
                    ));
                }
                track => {
                    let pitch = b.byte("a note")?;
                    let ticks = b.varint("a note")?;
                    let level = b.byte("a note")?;
                    if usize::from(track) >= tracks.len() {
                        return refuse(format!(
                            "event {e} at tick {tick} is a note of track {track}: the stream has {}",
                            tracks.len()
                        ));
                    }
                    if pitch > 127 || level == 0 || level > 127 || ticks == 0 {
                        return refuse(format!(
                            "event {e} at tick {tick} is a note of pitch {pitch}, {ticks} ticks, \
                             level {level}: a pitch is under 128, a length at least a tick, a level \
                             1 to 127"
                        ));
                    }
                    Event::Note {
                        track,
                        pitch,
                        ticks,
                        level,
                    }
                }
            };
            events.push((tick, event));
        }
        Ok(events)
    }

    /// Ticks a bar.
    pub fn bar_ticks(&self) -> u32 {
        u32::from(self.ticks_per_unit) * u32::from(self.units_per_bar)
    }

    /// How many notes the stream holds.
    pub fn notes(&self) -> usize {
        self.events
            .iter()
            .filter(|(_, e)| matches!(e, Event::Note { .. }))
            .count()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// `scores/test-vector.gms` as the page prints it (MUSIC.md 2.3; 81 bytes).
    pub const VECTOR: [u8; 81] = [
        0x47, 0x4d, 0x53, 0x32, 0x00, 0x30, 0x06, 0x90, 0x00, 0xfd, 0x00, 0x00, 0x00, 0x02, 0x01,
        0xe0, 0x06, 0xa0, 0x02, 0xe0, 0x06, 0x02, 0x00, 0x00, 0xfc, 0xed, 0x01, 0x00, 0x00, 0x10,
        0x09, 0x00, 0x00, 0x32, 0x30, 0x48, 0x30, 0x00, 0x39, 0x30, 0x40, 0xf0, 0x01, 0x80, 0x90,
        0x00, 0x00, 0x00, 0x32, 0x90, 0x01, 0x34, 0x00, 0x00, 0x39, 0x90, 0x01, 0x34, 0x00, 0x01,
        0x4d, 0xc0, 0x01, 0x4c, 0x90, 0x01, 0x00, 0x3e, 0x18, 0x34, 0x30, 0x01, 0x51, 0xb8, 0x02,
        0x4c, 0xf0, 0x01, 0x80, 0x78, 0x00,
    ];

    fn note(track: u8, pitch: u8, ticks: u32, level: u8) -> Event {
        Event::Note {
            track,
            pitch,
            ticks,
            level,
        }
    }

    #[test]
    fn the_test_vector_reads_as_the_page_says() {
        let s = Stream::read(&VECTOR).expect("the vector reads");
        assert_eq!(s.kind, StreamKind::Piece);
        assert_eq!((s.ticks_per_unit, s.units_per_bar, s.tempo), (48, 6, 144));
        assert_eq!(s.gain, -3, "-1.5 dB");
        assert_eq!(s.danger, None);
        assert_eq!((s.plays, s.rest_bars), (2, 1));
        assert_eq!((s.length, s.loop_start, s.loop_end), (864, 288, 864));
        assert_eq!(
            s.tracks,
            [
                Track {
                    instrument: 0,
                    layer: Layer::Base,
                    gain: -4,
                    pan: -19
                },
                Track {
                    instrument: 1,
                    layer: Layer::Base,
                    gain: 0,
                    pan: 16
                },
            ]
        );
        assert_eq!(
            s.events,
            [
                (0, note(0, 50, 48, 72)),
                (48, note(0, 57, 48, 64)),
                (288, Event::Tempo(144)),
                (288, note(0, 50, 144, 52)),
                (288, note(0, 57, 144, 52)),
                (288, note(1, 77, 192, 76)),
                (432, note(0, 62, 24, 52)),
                (480, note(1, 81, 312, 76)),
                (720, Event::Tempo(120)),
            ]
        );
    }

    #[test]
    fn a_damaged_stream_is_refused_with_a_sentence() {
        let mut bad = VECTOR;
        bad[3] = b'1';
        assert_eq!(
            Stream::read(&bad).unwrap_err().0,
            "the stream does not begin with GMS2"
        );
        // The first event's byte (the harp's track number) made 0x85.
        let mut bad = VECTOR;
        bad[32] = 0x85;
        let e = Stream::read(&bad).unwrap_err().0;
        assert!(
            e.contains("event 0 at tick 0 begins with the byte 133"),
            "{e}"
        );
        // One byte too many, and one too few.
        let mut long = VECTOR.to_vec();
        long.push(0);
        let e = Stream::read(&long).unwrap_err().0;
        assert!(e.contains("goes on 1 bytes past"), "{e}");
        let e = Stream::read(&VECTOR[..80]).unwrap_err().0;
        assert!(e.contains("ends at byte 80"), "{e}");
        // Every cut of the vector is refused, and none panics.
        for n in 0..VECTOR.len() {
            assert!(Stream::read(&VECTOR[..n]).is_err(), "{n} bytes");
        }
        // A note of a track the stream has not.
        let mut bad = VECTOR;
        bad[32] = 0x05;
        let e = Stream::read(&bad).unwrap_err().0;
        assert!(e.contains("track 5: the stream has 2"), "{e}");
    }
}
