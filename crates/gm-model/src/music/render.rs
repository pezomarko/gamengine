//! A piece rendered to samples by the code a client runs (MUSIC.md 14): the reader, the
//! voices and the pool, and a plain sum of the voices (no fade, no ducking, no master: those
//! are the mixer's). What `gm-tools music render` writes, and what the native and the wasm32
//! builds are compared by.

use super::MusicError;
use super::bank::Bank;
use super::clock::{Happening, READ_AHEAD_SECS, Reader};
use super::pool::{Given, Pool};
use super::queue::{Queue, Waiting};
use super::stream::Stream;
use super::voice::{VoiceSpec, voice_for};

/// What a render plays.
#[derive(Clone, Debug)]
pub struct Options {
    /// The mixer's samples a second.
    pub rate: u32,
    /// Passes of the loop before the close; the head's `plays` when `None`.
    pub passes: Option<u32>,
    /// The holy layer in throughout.
    pub holy: bool,
    /// The round laid over the piece and in from its first tick: an encounter engaged
    /// throughout, which the render clears when its passes are over.
    pub danger: bool,
    /// Seconds of silence before the piece's first tick (a held voice starts before it).
    pub pre_secs: f64,
    /// Voices in the pool.
    pub voices: usize,
    /// Keep every voice's spec (for a trace).
    pub trace: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            rate: 44_100,
            passes: None,
            holy: false,
            danger: false,
            pre_secs: 0.25,
            voices: super::pool::VOICES,
            trace: false,
        }
    }
}

/// A rendered piece and what was counted on the way.
#[derive(Clone, Debug, Default)]
pub struct Rendered {
    /// Interleaved stereo, from the render's first sample to the last voice's end.
    pub samples: Vec<f32>,
    /// The sample each pass of the loop began on.
    pub passes: Vec<i64>,
    /// The sample the close began on, and the stream's end.
    pub close: Option<i64>,
    pub end: Option<i64>,
    /// Notes started, voices taken (with their level), notes dropped (no voice, or no place
    /// in the queue of those read ahead), the most voices at once and the most waiting.
    pub notes: u32,
    pub taken: Vec<(i64, f32)>,
    pub dropped: u32,
    pub most: usize,
    pub most_waiting: usize,
    /// Every voice started, when `trace` was asked.
    pub voices: Vec<VoiceSpec>,
}

/// The block a mixer renders: a voice never takes another that started in the same one.
pub const BLOCK: usize = 512;

/// Render one sitting of `piece` (a sting once; a layer alone on its own clock) on `bank`, with
/// the `round` laid over it when asked, up to the end of the last voice after its close.
pub fn render(
    piece: &Stream,
    round: Option<&Stream>,
    bank: &Bank,
    o: &Options,
) -> Result<Rendered, MusicError> {
    let pre = (o.pre_secs * f64::from(o.rate)).round();
    let mut reader = Reader::new(piece, o.rate, pre).once();
    if let Some(p) = o.passes {
        reader = reader.passes(p);
    }
    if o.danger {
        let round = round.ok_or_else(|| MusicError("no round to lay over the piece".into()))?;
        reader = reader.with_round(round)?;
        reader.danger_from_start();
    }
    reader.set_holy(o.holy);
    let ahead = (READ_AHEAD_SECS * f64::from(o.rate)).ceil() as i64;
    let mut pool = Pool::new(o.voices, o.rate);
    let mut out = Rendered::default();
    let mut pending = Queue::default();
    let mut buf = vec![0.0f32; 2 * BLOCK];
    let (mut pos, mut block, mut read_all) = (0i64, 0u64, false);
    loop {
        let horizon = pos + BLOCK as i64 + ahead;
        while let Some(h) = reader.peek().filter(|h| h.at() <= horizon) {
            reader.next();
            match h {
                Happening::Note(n) => {
                    if let Some(spec) = voice_for(bank, &n, o.rate) {
                        pending.push(Waiting {
                            spec,
                            bus: 0,
                            pan: n.track.pan,
                        });
                    }
                }
                Happening::Pass { at, .. } => out.passes.push(at),
                Happening::Close { at } => out.close = Some(at),
                Happening::End { at } => out.end = Some(at),
                Happening::Tempo { .. } | Happening::Again { .. } => {}
            }
        }
        read_all |= reader.peek().is_none();
        buf.fill(0.0);
        let mut cur = pos;
        let stop = pos + BLOCK as i64;
        while cur < stop {
            while let Some(Waiting { spec, .. }) = pending.pop_due(cur) {
                out.notes += 1;
                if o.trace {
                    out.voices.push(spec);
                }
                match pool.start(bank, spec, block) {
                    Given::Free => {}
                    Given::Took(level) => out.taken.push((cur, level)),
                    Given::Dropped => out.dropped += 1,
                }
            }
            out.most = out.most.max(pool.sounding());
            let to = pending
                .first()
                .map_or(stop, |w| w.spec.start.clamp(cur + 1, stop));
            let (a, b) = ((cur - pos) as usize * 2, (to - pos) as usize * 2);
            pool.render(bank, &mut buf[a..b]);
            cur = to;
        }
        out.samples.extend_from_slice(&buf);
        pos = stop;
        block += 1;
        if read_all && pending.is_empty() && pool.sounding() == 0 {
            break;
        }
    }
    out.dropped += pending.dropped;
    out.most_waiting = pending.most;
    Ok(out)
}

/// FNV-1a over the samples' bits: what the native and the wasm32 renders are compared by.
pub fn fingerprint(samples: &[f32]) -> u64 {
    crate::sound::fingerprint(samples)
}

#[cfg(test)]
mod tests {
    use super::super::stream::tests::VECTOR;
    use super::*;

    #[test]
    fn the_vector_renders_and_its_passes_fall_where_the_clock_says() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/music/music.gmb");
        let bank = Bank::read(&std::fs::read(path).unwrap()).unwrap();
        let s = Stream::read(&VECTOR).unwrap();
        let o = Options {
            rate: 22_050,
            pre_secs: 0.0,
            ..Options::default()
        };
        let r = render(&s, None, &bank, &o).unwrap();
        assert_eq!(r.passes, [55_125, 170_888]);
        assert_eq!((r.close, r.end), (Some(286_650), Some(286_650)));
        assert_eq!((r.notes, r.dropped, r.taken.len()), (12, 0, 0));
        assert!(r.most >= 3);
        let peak = r.samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.05 && peak < 1.0, "{peak}");
        // The same render twice is the same bits.
        assert_eq!(
            fingerprint(&r.samples),
            fingerprint(&render(&s, None, &bank, &o).unwrap().samples)
        );
    }
}
