//! The music's player, the part without a mixer (MUSIC.md): a piece is a stream of notes
//! (`GMS2`, [`stream`]), read against a clock of its own ([`clock`]) and played on a bank of
//! recorded single notes (`GMB1`, [`bank`]); a note becomes a voice ([`voice`]) and the voices
//! are given out from a pool of their own ([`pool`]). [`render`] sums the voices of a piece
//! into samples, as `gm-tools music render` writes them and as the tests prove them.
//!
//! Everything here is the same bits in every build (MUSIC.md 3.6): the arithmetic is IEEE's
//! four operations, `sqrt` and `floor`, and the few curves are this module's own series
//! ([`num`]), never a platform's maths library. Nothing here allocates once a piece is
//! loaded, but the render's own buffer.

pub mod bank;
pub mod clock;
pub mod num;
pub mod pool;
pub mod queue;
pub mod render;
pub mod stream;
pub mod voice;

use std::fmt;

/// A stream or a bank refused, in a sentence that says what is wrong and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MusicError(pub String);

impl fmt::Display for MusicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MusicError {}

pub(crate) fn refuse<T>(sentence: String) -> Result<T, MusicError> {
    Err(MusicError(sentence))
}

/// The instruments a stream names, by their number (MUSIC.md 2.2): a track's first byte, and
/// the order of the bank's instrument rows.
pub const INSTRUMENTS: [&str; 14] = [
    "harp",
    "flute",
    "violins",
    "violas",
    "celli",
    "basses",
    "choir_women",
    "choir_men",
    "lowstrings",
    "drum",
    "oboe",
    "bell",
    "lute",
    "handdrum",
];

/// The instrument numbers of the two drums, whose pitch the danger round never moves
/// (MUSIC.md 8.2).
pub const DRUMS: [u8; 2] = [9, 13];

/// The families of the bank: whose notes an instrument plays (MUSIC.md 4).
pub const FAMILIES: [&str; 9] = [
    "harp",
    "flute",
    "strings",
    "choir",
    "lowstrings",
    "drum",
    "oboe",
    "bell",
    "handdrum",
];

/// What a stream is (its head's kind byte).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamKind {
    /// Loops, closes and rests (MUSIC.md 7).
    Piece,
    /// Has no clock of its own: it rides a piece's (MUSIC.md 8.2).
    Layer,
    /// Plays once (MUSIC.md 9).
    Sting,
}

/// When a track's notes are started (MUSIC.md 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Always.
    Base,
    /// While an encounter is engaged.
    Danger,
    /// While the own body stands in a holy place.
    Holy,
}

impl Layer {
    pub fn name(self) -> &'static str {
        match self {
            Layer::Base => "base",
            Layer::Danger => "danger",
            Layer::Holy => "holy",
        }
    }
}

/// How an instrument's voice treats its note (MUSIC.md 5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Plays the bank's note from its first sample to its last: the length is ignored.
    Rings,
    /// Starts its lead early, loops, and is let go when the note's length is over.
    Held,
    /// As `Rings`, but let go when the note's length is over.
    Stopped,
    /// Plays its note at a ratio of 1 whatever the pitch.
    AsItIs,
    /// Plays its note at `2^((pitch - 60) / 12)`.
    Tuned,
}

impl Kind {
    pub fn from_byte(b: u8) -> Option<Kind> {
        Some(match b {
            0 => Kind::Rings,
            1 => Kind::Held,
            2 => Kind::Stopped,
            3 => Kind::AsItIs,
            4 => Kind::Tuned,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Rings => "rings",
            Kind::Held => "held",
            Kind::Stopped => "stopped",
            Kind::AsItIs => "as it is",
            Kind::Tuned => "tuned",
        }
    }
}

/// A pitch's name: 60 is `C4`, 69 is `A4`.
pub fn note_name(midi: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(midi % 12)],
        i32::from(midi / 12) - 1
    )
}
