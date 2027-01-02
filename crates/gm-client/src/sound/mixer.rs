//! The native mixer (SOUND.md 4): thirty-two voices over the rendered patches and the
//! recorded sounds' takes, sixteen air
//! voices for the air's loops (`air.rs`), a master gain and a soft clip, rendered into stereo blocks by
//! whoever asks (the device's callback, or the frame clock into a file). Commands come
//! from the frame thread through a queue the renderer only tries to take: the frame
//! thread never waits for the device, and the device never waits for the frame.
//!
//! Rendering allocates nothing: the voices are a fixed array, and the patches and the takes
//! (decoded before one may be named: `samples.rs`) are read through shared slices. The patches are held in 16 bits (SOUND.md 2, since 2026-12-24):
//! half the memory of the floats they are rendered to, converted back as they are mixed.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use super::synth::{Cue, RATE};

/// The steps of a sample held in 16 bits: 65,535 of them, from -32,767 to 32,767, the
/// float render's -1 to 1.
const STEPS: f32 = 32_767.0;
/// A held sample back to the float it stands for.
const UNSTEP: f32 = 1.0 / STEPS;

/// A patch's samples as the native mixer holds them (SOUND.md 2): each of the float render
/// rounded to the nearest of the 65,535 steps, clipped at the ends. (The pins hash the float
/// render, the same in every build; a browser keeps the floats.)
pub fn hold(render: &[f32]) -> Vec<i16> {
    render
        .iter()
        .map(|s| (s * STEPS).round().clamp(-STEPS, STEPS) as i16)
        .collect()
}

/// Every patch held, in `Cue`'s order.
pub fn hold_all(rendered: &[Vec<f32>]) -> Vec<Vec<i16>> {
    rendered.iter().map(|p| hold(p)).collect()
}

/// A held sample, as the mixer plays it at a whole cursor (`sample_of`).
#[cfg(test)]
pub fn unheld(s: i16) -> f32 {
    s as f32 * UNSTEP
}

pub const VOICES: usize = 32;

/// What the frame thread tells the mixer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Start a patch once, at a gain for each ear and a pitch (1.0: as rendered); `id`
    /// names the voice for a `Stop` (0: none will come).
    Cue {
        cue: Cue,
        left: f32,
        right: f32,
        pitch: f32,
        id: u32,
    },
    /// Start a take of the recorded sounds (SOUND.md 2.3), a number of the bank's, as a `Cue`
    /// starts a patch.
    Take {
        take: u16,
        left: f32,
        right: f32,
        pitch: f32,
        id: u32,
    },
    /// The recorded sounds have come, every take decoded: a `Take` may be told from now on.
    #[cfg(not(target_arch = "wasm32"))]
    Bank(super::samples::BankRef),
    /// Fade the voice `id` started out over `STOP_SECS` and end it (a cast's charge at its
    /// release, SOUND.md 4); nothing when no voice of that id plays.
    Stop { id: u32 },
    /// An air voice told (SOUND.md 4; `air.rs`): in place of v1's two loop slots.
    Air(super::air::Told),
    /// An air one-shot (SOUND.md 3.3): a cue that yields, never taking a voice and the first
    /// a cue takes.
    AirCue {
        cue: Cue,
        left: f32,
        right: f32,
        pitch: f32,
    },
    /// The master gain.
    Master(f32),
    /// Every voice and air voice out over `STOP_SECS` (a zone left): none of them sounds
    /// after it.
    Quiet,
    /// The music's own (MUSIC.md 7 to 11: `music.rs`).
    Music(super::music::Order),
}

impl Command {
    /// Whether every number of the command is one (SOUND.md 4). A pitch or a gain that is
    /// no number is dropped where it enters, natively (`Mixer::apply`) and in a browser
    /// (`web::Audio::apply`): `clamp` lets one through, a voice whose step is none never
    /// ends, and every sample of the sum is none from then on (review RV3's F6). (The
    /// music's own gain is held by its `max`.)
    pub fn finite(&self) -> bool {
        match *self {
            Command::Cue {
                left, right, pitch, ..
            }
            | Command::Take {
                left, right, pitch, ..
            }
            | Command::AirCue {
                left, right, pitch, ..
            } => left.is_finite() && right.is_finite() && pitch.is_finite(),
            Command::Air(t) => {
                t.pitch.is_finite()
                    && t.left.is_finite()
                    && t.right.is_finite()
                    && t.phase.is_finite()
            }
            Command::Master(g) => g.is_finite(),
            Command::Stop { .. } | Command::Quiet | Command::Music(_) => true,
            #[cfg(not(target_arch = "wasm32"))]
            Command::Bank(_) => true,
        }
    }
}

/// The most commands the queue holds, and how many the renderer takes at a time.
const QUEUE_MOST: usize = 1024;
const TAKEN: usize = 64;

/// The queue between the frame thread and the renderer.
#[derive(Clone, Default)]
pub struct Queue(Arc<Mutex<VecDeque<Command>>>);

impl Queue {
    /// The frame thread's side: never blocks for long (the renderer holds the lock for
    /// microseconds, and only when it has it).
    pub fn send(&self, c: Command) {
        if let Ok(mut q) = self.0.lock() {
            // A renderer that never comes (no device) must not let the queue grow for
            // ever: what nobody takes is dropped from the front.
            if q.len() >= QUEUE_MOST {
                q.pop_front();
            }
            q.push_back(c);
        }
    }

    /// The commands waiting now: what the frame thread sent and no block took.
    #[cfg(test)]
    pub fn waiting(&self) -> usize {
        self.0.lock().map_or(0, |q| q.len())
    }

    /// The renderer's side: everything that waits now, sixty-four at a time into a fixed
    /// array until none waits (at most the queue's 1,024 a block; since 2026-12-26, review
    /// RV3: one sixty-four a block fell behind the air's words on a device with a long block,
    /// and what the full queue then dropped was lost for good), or nothing if the frame thread
    /// holds the lock at this instant (the commands wait one block). The lock is let go of
    /// between the sixty-fours and before anything is rendered: the frame thread never waits
    /// long.
    fn take_into(&self, mixer: &mut Mixer) {
        for _ in 0..QUEUE_MOST / TAKEN {
            let mut taken: [Option<Command>; TAKEN] = [None; TAKEN];
            let mut n = 0;
            match self.0.try_lock() {
                Ok(mut q) => {
                    while n < taken.len()
                        && let Some(c) = q.pop_front()
                    {
                        taken[n] = Some(c);
                        n += 1;
                    }
                }
                // (A sender that panicked holding the lock: the queue is dead; the mixer
                // plays what it has.)
                Err(_) => return,
            }
            for c in taken.iter().take(n).flatten() {
                mixer.apply(*c);
            }
            if n < taken.len() {
                return;
            }
        }
    }
}

/// What a voice plays: a patch, or a take of the recorded sounds by its number.
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Patch(Cue),
    Take(u16),
}

#[derive(Clone, Copy)]
struct Voice {
    what: Option<What>,
    /// Where it is among the samples from `from` on: a patch's, all of them; a take's, those
    /// the blocks before this one left (a single holds a 256th of a sample only under 65,536,
    /// and a take is up to six seconds of 48,000).
    cursor: f32,
    from: usize,
    step: f32,
    left: f32,
    right: f32,
    /// Its name for a `Stop`, and while stopping, its gain falling to nothing by `fall` an
    /// output sample (1 and 0 otherwise: a voice never stopped is mixed as before, to the
    /// bit).
    id: u32,
    fade: f32,
    fall: f32,
    /// What a stolen voice was putting out as it was taken, carried on and dying away
    /// in half a millisecond, so that the take-over is no step in the waveform (a click).
    declick: (f32, f32),
    /// An air one-shot: taken before any other.
    air: bool,
}

const SILENT: Voice = Voice {
    what: None,
    cursor: 0.0,
    from: 0,
    step: 1.0,
    left: 0.0,
    right: 0.0,
    id: 0,
    fade: 1.0,
    fall: 0.0,
    declick: (0.0, 0.0),
    air: false,
};

/// The time constant of the declick, seconds.
const DECLICK_SECS: f32 = 0.0005;
/// How long a stopped voice takes to fall silent (SOUND.md 4): a stop is no click.
pub const STOP_SECS: f32 = 0.008;

pub struct Mixer {
    patches: Arc<Vec<Vec<i16>>>,
    /// The recorded sounds' takes, and a take's samples to an output sample (none until they
    /// have come: `Command::Bank`).
    takes: &'static [Vec<i16>],
    take_step: f32,
    voices: [Voice; VOICES],
    /// The air's sixteen voices (SOUND.md 4), beside the 32.
    pub air: super::air::Voices,
    /// The master now, and what it moves to over `MASTER_SECS` (review T5: a change of the
    /// volume or the mute was a step, a click on the speakers), a step a sample.
    master: f32,
    master_to: f32,
    /// The output rate: a patch's sample is this many output samples long.
    step: f32,
    out_rate: f32,
    /// What a declick is multiplied by each output sample.
    declick_fall: f32,
    /// The music: its own voices and gain, mixed before the master (MUSIC.md 10.2).
    pub music: super::music::Player,
}

/// A voice's sample now, interpolated between two held samples and converted back (at a
/// whole cursor, the held sample's own float); `None` when it is over.
fn sample_of(p: &[i16], cursor: f32) -> Option<f32> {
    let i = cursor as usize;
    if i + 1 >= p.len() {
        return None;
    }
    let frac = cursor - i as f32;
    Some((p[i] as f32 * (1.0 - frac) + p[i + 1] as f32 * frac) * UNSTEP)
}

/// A voice's own samples, from where its cursor counts.
fn samples_of<'a>(v: &Voice, patches: &'a [Vec<i16>], takes: &'static [Vec<i16>]) -> &'a [i16] {
    match v.what {
        Some(What::Patch(cue)) => &patches[cue as usize],
        Some(What::Take(t)) => takes
            .get(usize::from(t))
            .and_then(|t| t.get(v.from..))
            .unwrap_or(&[]),
        None => &[],
    }
}

/// A voice's part of a block, added to it: until the block or the voice ends.
fn mix(voice: &mut Voice, samples: &[i16], declick_fall: f32, out: &mut [f32]) {
    // (A copy while the block lasts: what moves every sample stays out of memory.)
    let mut v = *voice;
    for frame in out.chunks_exact_mut(2) {
        let Some(s) = sample_of(samples, v.cursor) else {
            v.what = None;
            break;
        };
        frame[0] += s * v.left * v.fade + v.declick.0;
        frame[1] += s * v.right * v.fade + v.declick.1;
        v.declick.0 *= declick_fall;
        v.declick.1 *= declick_fall;
        v.cursor += v.step;
        if v.fall > 0.0 {
            v.fade -= v.fall;
            if v.fade <= 0.0 {
                v.what = None;
                break;
            }
        }
    }
    *voice = v;
}

impl Mixer {
    /// `patches`: every patch rendered and held, in `Cue`'s order
    /// (`hold_all(&synth::render_all())`).
    pub fn new(patches: Arc<Vec<Vec<i16>>>, out_rate: u32) -> Mixer {
        Mixer {
            patches,
            takes: &[],
            take_step: 1.0,
            voices: [SILENT; VOICES],
            air: super::air::Voices::new(out_rate),
            master: 1.0,
            master_to: 1.0,
            step: RATE as f32 / out_rate as f32,
            out_rate: out_rate as f32,
            declick_fall: (-1.0 / (DECLICK_SECS * out_rate as f32)).exp(),
            music: super::music::Player::new(out_rate),
        }
    }

    pub fn apply(&mut self, c: Command) {
        if !c.finite() {
            return;
        }
        match c {
            Command::Cue {
                cue,
                left,
                right,
                pitch,
                id,
            } => self.start(What::Patch(cue), (left, right), pitch, id, false),
            Command::Take {
                take,
                left,
                right,
                pitch,
                id,
            } => self.start(What::Take(take), (left, right), pitch, id, false),
            #[cfg(not(target_arch = "wasm32"))]
            Command::Bank(b) => {
                self.takes = &b.0.takes;
                self.take_step = b.0.table.rate as f32 / self.out_rate;
            }
            Command::AirCue {
                cue,
                left,
                right,
                pitch,
            } => self.start(What::Patch(cue), (left, right), pitch, 0, true),
            Command::Air(t) => self.air.apply(t, &self.patches),
            Command::Stop { id } => {
                let fall = 1.0 / (STOP_SECS * self.out_rate).max(1.0);
                for v in self.voices.iter_mut() {
                    if id != 0 && v.what.is_some() && v.id == id && v.fall == 0.0 {
                        v.fall = fall;
                    }
                }
            }
            Command::Master(g) => {
                self.master_to = g.clamp(0.0, 1.0);
                // (A step while nothing sounds is no click: at once.)
                let sounding = self.voices.iter().any(|v| v.what.is_some())
                    || self.air.sounding() > 0
                    || self.music.sounding() > 0;
                if !sounding {
                    self.master = self.master_to;
                }
            }
            Command::Quiet => {
                // (Over a `Stop`'s few milliseconds: everything cut at once was a step of
                // the whole sum, a click at every zone left. Review RV3's F9.)
                let fall = 1.0 / (STOP_SECS * self.out_rate).max(1.0);
                for v in self.voices.iter_mut() {
                    if v.what.is_some() && v.fall == 0.0 {
                        v.fall = fall;
                    }
                }
                self.air.quiet((STOP_SECS * self.out_rate) as u32);
                self.music.apply(super::music::Order::Quiet);
            }
            Command::Music(o) => self.music.apply(o),
        }
    }

    /// A cue or a take into a free voice, or else the quietest, whose last output the new
    /// voice carries on from (every patch and take begins at nothing: the step would be a
    /// click). An air one-shot is taken before any other voice, and takes none itself
    /// (SOUND.md 3.3).
    fn start(&mut self, what: What, (left, right): (f32, f32), pitch: f32, id: u32, air: bool) {
        let step = match what {
            What::Patch(cue) if cue.is_loop() => return,
            // (A patch at a lower rate steps as many times slower: SOUND.md 2.2.)
            What::Patch(cue) => self.step / f32::from(cue.patch().div),
            What::Take(_) => self.take_step,
        };
        let mut voice = Voice {
            what: Some(what),
            cursor: 0.0,
            from: 0,
            step: step * pitch.clamp(0.25, 4.0),
            left,
            right,
            id,
            fade: 1.0,
            fall: 0.0,
            declick: (0.0, 0.0),
            air,
        };
        if samples_of(&voice, &self.patches, self.takes).is_empty() {
            return;
        }
        let slot = match self.voices.iter().position(|v| v.what.is_none()) {
            Some(i) => i,
            None if air => return,
            None => {
                // The air's first, then the quietest.
                let first = |v: &Voice, than: &Voice| {
                    (v.air && !than.air)
                        || (v.air == than.air && v.left + v.right < than.left + than.right)
                };
                let mut quietest = 0;
                for (i, v) in self.voices.iter().enumerate() {
                    if first(v, &self.voices[quietest]) {
                        quietest = i;
                    }
                }
                let old = self.voices[quietest];
                let s = sample_of(samples_of(&old, &self.patches, self.takes), old.cursor)
                    .unwrap_or(0.0);
                voice.declick = (
                    s * old.left * old.fade + old.declick.0,
                    s * old.right * old.fade + old.declick.1,
                );
                quietest
            }
        };
        self.voices[slot] = voice;
    }

    /// Render interleaved stereo into `out` (its length a whole number of frames),
    /// taking the queue's commands first.
    pub fn render(&mut self, queue: &Queue, out: &mut [f32]) {
        queue.take_into(self);
        self.render_block(out);
    }

    /// Render interleaved stereo into `out` from what the mixer holds now.
    pub fn render_block(&mut self, out: &mut [f32]) {
        // The music first, into `out`, and the air: the cues are added to them, and all of it
        // goes under the one master and the one soft clip (SOUND.md 3.3, 7; MUSIC.md 10.2).
        self.music.render(out);
        self.air.render(&self.patches, out);
        // A voice at a time over the whole block (2027-01-02; a frame at a time over every
        // voice until then): each output sample is the same sum in the same order, to the bit,
        // and a voice's samples are found once a block, not once a sample.
        for v in self.voices.iter_mut().filter(|v| v.what.is_some()) {
            if let Some(What::Take(_)) = v.what {
                let whole = v.cursor as usize;
                v.from += whole;
                v.cursor -= whole as f32;
            }
            let samples = samples_of(v, &self.patches, self.takes);
            mix(v, samples, self.declick_fall, out);
        }
        let master_step = 1.0 / (MASTER_SECS * self.out_rate).max(1.0);
        for frame in out.chunks_exact_mut(2) {
            if self.master < self.master_to {
                self.master = (self.master + master_step).min(self.master_to);
            } else if self.master > self.master_to {
                self.master = (self.master - master_step).max(self.master_to);
            }
            frame[0] = soft(frame[0] * self.master);
            frame[1] = soft(frame[1] * self.master);
        }
        super::air::note_free(self.voices.iter().filter(|v| v.what.is_none()).count());
    }

    /// Voices playing now (not loops).
    #[cfg(test)]
    pub fn playing(&self) -> usize {
        self.voices.iter().filter(|v| v.what.is_some()).count()
    }

    /// Air voices holding a loop now.
    #[cfg(test)]
    pub fn air_sounding(&self) -> usize {
        self.air.sounding()
    }

    /// Whether voice `i` is an air one-shot.
    #[cfg(test)]
    pub fn is_air(&self, i: usize) -> bool {
        self.voices[i].air && self.voices[i].what.is_some()
    }
}

/// Nothing clips however many voices there are: as it is up to a knee, and past the knee
/// bent toward 1 and never over it (a lone sound is not bent at all).
const KNEE: f32 = 0.7;

/// What the soft clip bends a sum toward and never reaches: -1.3 dBFS (review T5, the
/// architect's answer 2: SOUND.md 7's ceiling, no true peak over -1 dBTP; at full scale, a
/// stack of loud cues in the gate's random fight of sixteen read -0.67 dBTP, at this -1.35).
pub const CLIP: f32 = 0.86;

/// A change of the master (the volume, the mute) is ramped over this long, from silence to
/// full in it (review T5: a step clicked). The browser's master moves the same way.
pub const MASTER_SECS: f32 = 0.005;

fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= KNEE {
        return x;
    }
    let over = (a - KNEE) / (CLIP - KNEE);
    let y = KNEE + (CLIP - KNEE) * over / (1.0 + over);
    y.copysign(x)
}

/// Both ears as the one channel of a device that has one (SOUND.md 4; review RV3's F8): their
/// sum at 0.707, so that a sound in the middle (each ear at 0.707 of it) is what it was told,
/// through the soft clip again, so that two ears at the ceiling stay under it. (Until
/// 2026-12-27 such a device played the left ear alone: what was to the right was 16 dB down
/// or silent.)
#[cfg(not(target_arch = "wasm32"))]
pub fn one_ear(left: f32, right: f32) -> f32 {
    soft((left + right) * std::f32::consts::FRAC_1_SQRT_2)
}

/// A pair of ears as a browser's one gain and one pan (SOUND.md 5; AIR.md 9.8). Its panner
/// spreads a source of one channel by equal power, `(g cos x, g sin x)` with `x = (pan + 1)
/// pi / 4`, so `g = hypot(left, right)` and `pan = (4 / pi) atan2(right, left) - 1` give
/// back the two gains the native mixer plays, exactly. (Until 2026-12-26 a cue's gain was
/// its louder ear's and its pan `(right - left) / (right + left)`, the law said twice: a
/// cue in the middle was 3.01 dB quieter in a browser than natively. Review RV3's F2.)
#[cfg(any(target_arch = "wasm32", test))]
pub fn gain_pan(left: f32, right: f32) -> (f32, f32) {
    let gain = left.hypot(right);
    let pan = if gain > 0.0 {
        (4.0 / std::f32::consts::PI) * right.atan2(left) - 1.0
    } else {
        0.0
    };
    (gain, pan.clamp(-1.0, 1.0))
}

/// The soft clip as a browser's `WaveShaperNode` takes it (SOUND.md 5): the node reads its
/// input over -1 to 1, so the sum is brought into that by `1 / SOFT_SPAN` (a gain before
/// it) and the curve's points are `soft` of the sums they stand for, `SOFT_POINTS` of them
/// from `-SOFT_SPAN` to `SOFT_SPAN`. A sum past the span (32 voices at full gain could
/// reach it; no fight does) is held at the span's point, under `CLIP` like the rest.
#[cfg(any(target_arch = "wasm32", test))]
pub const SOFT_SPAN: f32 = 8.0;
#[cfg(any(target_arch = "wasm32", test))]
pub const SOFT_POINTS: usize = 8193;

#[cfg(any(target_arch = "wasm32", test))]
pub fn soft_curve() -> Vec<f32> {
    let last = (SOFT_POINTS - 1) as f32;
    (0..SOFT_POINTS)
        .map(|i| soft(SOFT_SPAN * (2.0 * i as f32 / last - 1.0)))
        .collect()
}

/// Write interleaved stereo `f32` samples as a 16-bit WAV.
pub fn wav_bytes(rate: u32, samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::synth::render_all;
    use web_time::Instant;

    // The renderer's promise of no allocation is asserted by an allocator that panics on
    // one inside `assert_no_alloc` (a dev-dependency; nothing of it is in the client).
    #[global_allocator]
    static GLOBAL: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

    fn mixer(rate: u32) -> (Mixer, Queue) {
        (
            Mixer::new(Arc::new(hold_all(&render_all())), rate),
            Queue::default(),
        )
    }

    fn rms(out: &[f32]) -> f32 {
        (out.iter().map(|v| v * v).sum::<f32>() / out.len().max(1) as f32).sqrt()
    }

    /// An air voice told to play `cue` at a gain in both ears.
    fn air(slot: u8, cue: Option<Cue>, gain: f32) -> Command {
        Command::Air(crate::sound::air::Told {
            slot,
            patch: cue,
            pitch: 1.0,
            left: gain,
            right: gain,
            phase: 0.0,
        })
    }

    #[test]
    fn a_cue_is_heard_where_it_was_put_and_ends() {
        let (mut m, q) = mixer(44_100);
        let mut out = vec![0.0_f32; 2 * 441]; // 10 ms
        m.render(&q, &mut out);
        assert_eq!(rms(&out), 0.0, "silence before anything");
        q.send(Command::Cue {
            cue: Cue::Blip,
            left: 0.0,
            right: 1.0,
            pitch: 1.0,
            id: 0,
        });
        m.render(&q, &mut out);
        let (l, r): (Vec<f32>, Vec<f32>) = out.chunks_exact(2).map(|f| (f[0], f[1])).unzip();
        assert_eq!(rms(&l), 0.0, "nothing in the left ear");
        assert!(rms(&r) > 0.05, "{}", rms(&r));
        assert_eq!(m.playing(), 1);
        // Blip is 50 ms: five more hundredths of a second and it is over.
        for _ in 0..5 {
            m.render(&q, &mut out);
        }
        assert_eq!(m.playing(), 0);
        assert_eq!(rms(&out), 0.0);
    }

    #[test]
    fn a_pitch_plays_a_patch_faster() {
        let (mut m, q) = mixer(22_050);
        let mut out = vec![0.0_f32; 2 * 2205]; // 0.1 s
        q.send(Command::Cue {
            cue: Cue::Death, // 600 ms
            left: 1.0,
            right: 1.0,
            pitch: 2.0,
            id: 0,
        });
        for _ in 0..3 {
            m.render(&q, &mut out);
        }
        assert_eq!(m.playing(), 1, "at double speed, 300 ms in: still going");
        m.render(&q, &mut out);
        assert_eq!(m.playing(), 0, "and over at 400 ms");
    }

    #[test]
    fn the_quietest_voice_is_stolen_and_loops_are_not() {
        let (mut m, q) = mixer(44_100);
        q.send(air(0, Some(Cue::Wind), 0.5));
        for i in 0..VOICES {
            q.send(Command::Cue {
                cue: Cue::Burst,
                left: 0.1 + i as f32 * 0.01,
                right: 0.1 + i as f32 * 0.01,
                pitch: 1.0,
                id: 0,
            });
        }
        let mut out = vec![0.0_f32; 2 * 441];
        m.render(&q, &mut out);
        assert!(m.playing() >= VOICES - 2, "{}", m.playing());
        // One more: the quietest (the first) is taken over.
        q.send(Command::Cue {
            cue: Cue::Burst,
            left: 0.9,
            right: 0.9,
            pitch: 1.0,
            id: 0,
        });
        m.render(&q, &mut out);
        assert!(m.playing() >= VOICES - 2, "{}", m.playing());
        assert!((m.voices[0].left - 0.9).abs() < 1e-6);
        assert_eq!(m.air_sounding(), 1, "the air's loop stays");
    }

    /// SOUND.md 3.3: an air one-shot is the first voice a cue takes, and takes none itself.
    #[test]
    fn the_air_s_one_shots_yield() {
        let (mut m, q) = mixer(44_100);
        for i in 0..VOICES - 1 {
            q.send(Command::Cue {
                cue: Cue::Burst,
                left: 0.01 + i as f32 * 0.01,
                right: 0.01 + i as f32 * 0.01,
                pitch: 1.0,
                id: 0,
            });
        }
        // The last free voice: an air one-shot, louder than the quietest game voice.
        q.send(Command::AirCue {
            cue: Cue::Bell,
            left: 0.2,
            right: 0.2,
            pitch: 1.0,
        });
        let mut out = vec![0.0_f32; 2 * 64];
        m.render(&q, &mut out);
        assert_eq!(m.playing(), VOICES);
        let air = (0..VOICES).find(|&i| m.is_air(i)).expect("the bell sounds");
        // Every voice busy: another air one-shot is not started...
        q.send(Command::AirCue {
            cue: Cue::Anvil,
            left: 0.9,
            right: 0.9,
            pitch: 1.0,
        });
        m.render(&q, &mut out);
        assert_eq!(m.voices[air].what, Some(What::Patch(Cue::Bell)));
        // ...and a game cue takes the air's voice, not the quietest game voice.
        q.send(Command::Cue {
            cue: Cue::Hit,
            left: 0.5,
            right: 0.5,
            pitch: 1.0,
            id: 0,
        });
        m.render(&q, &mut out);
        assert_eq!(m.voices[air].what, Some(What::Patch(Cue::Hit)));
        assert_eq!(
            m.voices[0].what,
            Some(What::Patch(Cue::Burst)),
            "the quietest game voice stays"
        );
    }

    #[test]
    fn a_stolen_voice_is_no_click() {
        // Thirty-two chimes at a quarter of their pitch (a 165 Hz tone, no noise) and, 600
        // output samples in (the tone near its peak, in its hold), one more: the quietest
        // (the first) is taken over mid-wave. The first output sample after the take-over
        // must sit on the wave; without the declick it would jump by what the stolen voice
        // was putting out.
        let (mut m, q) = mixer(44_100);
        for _ in 0..VOICES {
            q.send(Command::Cue {
                cue: Cue::Chime,
                left: 0.02,
                right: 0.02,
                pitch: 0.25,
                id: 0,
            });
        }
        let mut out = vec![0.0_f32; 2 * 600];
        m.render(&q, &mut out);
        let last_before = out[2 * 599];
        let old = sample_of(&m.patches[Cue::Chime as usize], m.voices[0].cursor).unwrap() * 0.02;
        assert!(old.abs() > 0.004, "the test must steal mid-wave: {old}");
        q.send(Command::Cue {
            cue: Cue::Blip,
            left: 0.9,
            right: 0.9,
            pitch: 1.0,
            id: 0,
        });
        let mut next = vec![0.0_f32; 2 * 441];
        m.render(&q, &mut next);
        assert_eq!(
            m.voices[0].what,
            Some(What::Patch(Cue::Blip)),
            "the first voice was taken"
        );
        let jump = (next[0] - last_before).abs();
        assert!(
            jump < old.abs() / 4.0,
            "the take-over stepped {jump}; the stolen voice was at {old}"
        );
        // And ten milliseconds on, nothing of the carried value remains.
        assert!(m.voices[0].declick.0.abs() < old.abs() * 1e-3);
    }

    #[test]
    fn a_loop_comes_in_and_goes_out_and_a_loop_is_no_cue() {
        let (mut m, q) = mixer(22_050);
        for cue in [Cue::Wind, Cue::Leaves] {
            q.send(Command::Cue {
                cue,
                left: 1.0,
                right: 1.0,
                pitch: 1.0,
                id: 0,
            });
        }
        let mut out = vec![0.0_f32; 2 * 2205];
        m.render(&q, &mut out);
        assert_eq!(m.playing(), 0, "a loop cannot be cued");
        q.send(air(1, Some(Cue::Drone), 1.0));
        m.render(&q, &mut out);
        assert!(rms(&out) > 0.05);
        assert_eq!(m.air_sounding(), 1);
        q.send(air(1, None, 0.0));
        m.render(&q, &mut out);
        assert_eq!(
            m.air_sounding(),
            0,
            "gone out over its tenth of a second: empty"
        );
        m.render(&q, &mut out);
        assert_eq!(rms(&out), 0.0);
    }

    #[test]
    fn nothing_clips_and_quiet_stops_everything() {
        let (mut m, q) = mixer(44_100);
        for _ in 0..VOICES {
            q.send(Command::Cue {
                cue: Cue::Burst,
                left: 1.0,
                right: 1.0,
                pitch: 1.0,
                id: 0,
            });
        }
        let mut out = vec![0.0_f32; 2 * 4410];
        m.render(&q, &mut out);
        assert!(out.iter().all(|v| v.abs() < CLIP));
        assert!(rms(&out) > 0.3);
        // The knee: a lone sound under it is as rendered, a sum over it is bent, not cut, and
        // nothing reaches the clip's ceiling (`CLIP`, SOUND.md 7's).
        assert_eq!(soft(0.5), 0.5);
        assert_eq!(soft(-0.7), -0.7);
        assert!(soft(1.0) > 0.75 && soft(1.0) < CLIP);
        assert!(soft(10.0) < CLIP && soft(10.0) > soft(1.0));
        // (A zone left: out over `STOP_SECS`, and nothing after.)
        q.send(Command::Quiet);
        m.render(&q, &mut out);
        assert_eq!(m.playing(), 0);
        m.render(&q, &mut out);
        assert_eq!(rms(&out), 0.0);
    }

    /// SOUND.md 5 against 3.1 and 4: a browser hears a cue's ears as the mixer plays them.
    /// `web.rs` is not compiled natively; its arithmetic is `gain_pan`, which is, and here
    /// the browser's panner (the Web Audio API's equal-power law for a source of one
    /// channel) is said beside it. With the louder ear for a gain and the ears' difference
    /// over their sum for a pan, a cue at the listener (the own hurt, the own blows, every
    /// screen's sound) and one straight ahead were 3.01 dB quieter in a browser, one half
    /// right 0.69 dB (review RV3's F2).
    #[test]
    fn a_browser_hears_a_cue_s_ears_as_the_mixer_plays_them() {
        let panned = |gain: f32, pan: f32| {
            let x = (pan + 1.0) / 2.0 * std::f32::consts::FRAC_PI_2;
            (gain * x.cos(), gain * x.sin())
        };
        for (name, (l, r)) in [
            ("at the listener", (1.0_f32, 1.0_f32)),
            ("ahead, 256 units", (0.353_553, 0.353_553)),
            ("hard right", (0.0, 0.5)),
            ("hard left", (0.5, 0.0)),
            ("half right", (0.191_342, 0.461_940)),
            ("out of hearing", (0.0, 0.0)),
        ] {
            let (gain, pan) = gain_pan(l, r);
            let (bl, br) = panned(gain, pan);
            assert!(
                (bl - l).abs() < 1e-6 && (br - r).abs() < 1e-6,
                "{name}: the mixer plays ({l}, {r}), a browser ({bl}, {br})"
            );
        }
    }

    /// SOUND.md 7's ceiling in a browser: its sum goes through the mixer's soft clip, as a
    /// `WaveShaperNode` reads the curve (its input over -1 to 1, a straight line between two
    /// points, an input past an end held at the end's point). Without it a browser cut a
    /// sum at full scale, and stayed under it only by the 3 dB its ears took off (review
    /// RV3's F2). Up to the span the browser's sample is the mixer's; past it, held under
    /// the clip's ceiling.
    #[test]
    fn a_browser_s_sum_goes_through_the_mixer_s_soft_clip() {
        let curve = soft_curve();
        let shaped = |sum: f32| {
            let x = (sum / SOFT_SPAN).clamp(-1.0, 1.0);
            let at = (x + 1.0) / 2.0 * (curve.len() - 1) as f32;
            let i = (at.floor() as usize).min(curve.len() - 2);
            let part = at - i as f32;
            curve[i] * (1.0 - part) + curve[i + 1] * part
        };
        assert_eq!(curve.len(), SOFT_POINTS);
        assert_eq!((shaped(0.0), shaped(0.5), shaped(-0.5)), (0.0, 0.5, -0.5));
        let mut worst = 0.0_f32;
        for k in -2_000..=2_000 {
            let sum = k as f32 / 100.0;
            let (browser, native) = (shaped(sum), soft(sum));
            assert!(browser.abs() < CLIP, "{sum}: {browser}");
            if sum.abs() <= SOFT_SPAN {
                worst = worst.max((browser - native).abs());
            } else {
                assert!(
                    (browser - native).abs() < 0.004,
                    "{sum}: {browser} {native}"
                );
            }
        }
        assert!(worst < 1e-5, "a browser's clip is {worst} off the mixer's");
    }

    /// SOUND.md 4: a zone left takes the air and the voices out over `STOP_SECS`, not at
    /// once. Cut at once, the sum stepped from where it stood to nothing: 1,556 of 32,767
    /// on a kept run's second zone change, a click at every travel (review RV3's F9).
    /// Here the drone (a tone, loud) and a long cue sound, and the zone is left at twenty
    /// different instants: across each, no step is larger than the sound's own before it
    /// and the fade's slope, and after the fade there is nothing.
    #[test]
    fn a_zone_left_fades_the_air_and_the_voices_over_a_few_milliseconds() {
        let rate = 44_100;
        let fade = (STOP_SECS * rate as f32).ceil() as usize;
        let step = |out: &[f32]| {
            out.chunks_exact(2)
                .zip(out.chunks_exact(2).skip(1))
                .map(|(a, b)| (b[0] - a[0]).abs().max((b[1] - a[1]).abs()))
                .fold(0.0_f32, f32::max)
        };
        let mut worst = 0.0_f32;
        for k in 0..20 {
            let (mut m, q) = mixer(rate);
            q.send(air(0, Some(Cue::Drone), 0.9));
            q.send(Command::Cue {
                cue: Cue::Burst,
                left: 0.6,
                right: 0.6,
                pitch: 0.5,
                id: 7,
            });
            // The air's line (0.1 s) is over and the cue still sounds.
            let mut before = vec![0.0_f32; 2 * (6_000 + 137 * k)];
            m.render(&q, &mut before);
            assert_eq!((m.playing(), m.air.sounding()), (1, 1));
            q.send(Command::Quiet);
            let mut after = vec![0.0_f32; 2 * (fade + 2)];
            m.render(&q, &mut after);
            let last = &before[before.len() - 2 * 2_205..];
            let peak = last.iter().fold(0.0_f32, |p, v| p.max(v.abs()));
            assert!(peak > 0.05, "something sounds before the zone is left");
            let joint = [&last[last.len() - 2..], &after[..]].concat();
            let across = step(&joint);
            worst = worst.max(across);
            assert!(
                across <= step(last) + 2.0 * peak / fade as f32,
                "left at {k}: a step of {across} across the quiet, {} before it, the sum at {peak}",
                step(last)
            );
            let mut then = vec![0.0_f32; 2 * 512];
            m.render(&q, &mut then);
            assert_eq!((m.playing(), m.air.sounding(), rms(&then)), (0, 0, 0.0));
        }
        println!("the largest step across a zone left: {worst}");
    }

    /// SOUND.md 4: nothing that is not a number reaches the sum. Nothing in the client makes
    /// one today (the content check refuses a line that is not finite), but `clamp` lets a
    /// NaN through: a cue of such a pitch never ended (its cursor no number, so never past
    /// its patch), and every sample of everything was no number from then on. Review RV3's
    /// F6: a command with a number that is none is dropped where it enters.
    #[test]
    fn a_pitch_or_a_gain_that_is_no_number_is_dropped_where_it_enters() {
        let (mut m, q) = mixer(44_100);
        let cue = |left: f32, pitch: f32| Command::Cue {
            cue: Cue::Blip,
            left,
            right: 0.5,
            pitch,
            id: 0,
        };
        q.send(cue(0.5, f32::NAN));
        q.send(cue(f32::NAN, 1.0));
        q.send(cue(0.5, f32::INFINITY));
        q.send(Command::AirCue {
            cue: Cue::Anvil,
            left: 0.5,
            right: f32::NAN,
            pitch: 1.0,
        });
        let mut told = air(0, Some(Cue::Wind), 0.5);
        if let Command::Air(t) = &mut told {
            t.pitch = f32::NAN;
        }
        q.send(told);
        q.send(Command::Master(f32::NAN));
        let mut out = vec![0.0_f32; 2 * 4_410];
        // Ten seconds on (a blip is 50 ms): another cue, and the air.
        for _ in 0..100 {
            m.render(&q, &mut out);
        }
        assert_eq!((m.playing(), m.air.sounding()), (0, 0));
        q.send(Command::Cue {
            cue: Cue::Chime,
            left: 0.5,
            right: 0.5,
            pitch: 1.0,
            id: 0,
        });
        q.send(air(0, Some(Cue::Wind), 0.5));
        m.render(&q, &mut out);
        let bad = out.iter().filter(|s| !s.is_finite()).count();
        assert_eq!(
            (bad, m.playing(), m.air.sounding()),
            (0, 1, 1),
            "after commands of numbers that are none: {bad} of {} samples are no number",
            out.len()
        );
        assert!(rms(&out) > 0.0, "the master is still a number");
    }

    /// Review T5 (from the code: a device's mute or volume change was a step, so a click on
    /// the speakers): the master moves to a new gain over `MASTER_SECS`, a step a sample, while
    /// anything sounds; in silence at once.
    #[test]
    fn a_change_of_the_master_is_ramped() {
        let rate = 44_100;
        let (mut m, q) = mixer(rate);
        // In silence: at once.
        q.send(Command::Master(0.5));
        let mut out = vec![0.0_f32; 2 * 64];
        m.render(&q, &mut out);
        assert_eq!(m.master, 0.5);
        q.send(Command::Master(1.0));
        m.render(&q, &mut out);
        assert_eq!(m.master, 1.0);
        // A voice sounding: muted, it falls to nothing over the ramp, no step on the way.
        q.send(Command::Cue {
            cue: Cue::Death,
            left: 0.5,
            right: 0.5,
            pitch: 1.0,
            id: 0,
        });
        m.render(&q, &mut out);
        q.send(Command::Master(0.0));
        let ramp = (MASTER_SECS * rate as f32).ceil() as usize;
        let mut out = vec![0.0_f32; 2 * (ramp + 8)];
        m.render(&q, &mut out);
        assert!(ramp > 200, "{ramp} samples of ramp at 44.1 kHz");
        assert!(
            out[0].abs() > 0.0 && out[2 * (ramp / 2)].abs() > 0.0,
            "not cut at once"
        );
        assert!(
            out[2 * (ramp + 2)..].iter().all(|v| *v == 0.0),
            "silent after the ramp"
        );
        assert_eq!(m.master, 0.0);
    }

    /// SOUND.md 4 (AP6a): a voice stopped by its id falls silent over `STOP_SECS` and is
    /// over; a voice beside it plays to the bit as it would alone, and a stop of an id no
    /// voice has touches nothing.
    #[test]
    fn a_stopped_voice_is_silent_after_its_fade_and_nothing_else_is_touched() {
        let rate = 44_100;
        let cue = |c: Cue, id: u32| Command::Cue {
            cue: c,
            left: 0.4,
            right: 0.3,
            pitch: 1.0,
            id,
        };
        let block = 441; // 10 ms
        let render = |cmds: &[(usize, Command)]| {
            let (mut m, q) = mixer(rate);
            let mut all = Vec::new();
            for b in 0..70 {
                for (at, c) in cmds {
                    if *at == b {
                        q.send(*c);
                    }
                }
                let mut out = vec![0.0_f32; 2 * block];
                m.render(&q, &mut out);
                all.extend(out);
            }
            (all, m.playing())
        };
        // The death's saw (600 ms) and the cast (300 ms) begin together; the death is stopped
        // 50 ms in.
        let (both, _) = render(&[
            (0, cue(Cue::Death, 7)),
            (0, cue(Cue::Cast, 8)),
            (5, Command::Stop { id: 7 }),
        ]);
        let (alone, _) = render(&[(0, cue(Cue::Cast, 8))]);
        let (unstopped, _) = render(&[(0, cue(Cue::Death, 7)), (0, cue(Cue::Cast, 8))]);
        let fade = (STOP_SECS * rate as f32).ceil() as usize;
        let from = 2 * (5 * block + fade + 1);
        assert_eq!(
            &both[from..],
            &alone[from..],
            "after its fade the stopped voice is gone, the other as alone"
        );
        assert_eq!(
            &both[..2 * 5 * block],
            &unstopped[..2 * 5 * block],
            "nothing before the stop"
        );
        // During the fade the stopped voice falls: its part of the sum shrinks to nothing.
        let part =
            |i: usize| (both[i] - alone[i]).abs() / (unstopped[i] - alone[i]).abs().max(1e-9);
        let (early, late) = (
            part(2 * (5 * block + 20)),
            part(2 * (5 * block + fade - 20)),
        );
        assert!(early > 0.9 && late < 0.1, "{early} {late}");
        // A stop of an id no voice has, and of 0, change nothing.
        let (stray, playing) = render(&[
            (0, cue(Cue::Death, 7)),
            (0, cue(Cue::Cast, 8)),
            (5, Command::Stop { id: 9 }),
            (6, Command::Stop { id: 0 }),
        ]);
        assert_eq!(stray, unstopped);
        assert_eq!(playing, 0, "both ran out");
    }

    /// Review RA3 (the stop of a voice, what the brief asks of it): a voice stopped twice
    /// fades once; a stop for a voice already stolen, or one that ran out, touches no other
    /// voice; a stop in the block of its start fades the voice from its first sample; a voice
    /// stolen while it fades is no click; and the renderer allocates nothing with stops in
    /// its queue. All of it holds on a35e4b3c: this test passes.
    #[test]
    fn ra3_a_stop_twice_of_a_stolen_voice_and_in_the_block_of_its_start() {
        let rate = 44_100;
        let cue = |c: Cue, id: u32, gain: f32| Command::Cue {
            cue: c,
            left: gain,
            right: gain,
            pitch: 1.0,
            id,
        };
        let block = 441; // 10 ms
        let render = |cmds: &[(usize, Command)], blocks: usize| {
            let (mut m, q) = mixer(rate);
            let mut all = Vec::new();
            let mut out = vec![0.0_f32; 2 * block];
            for b in 0..blocks {
                for (at, c) in cmds {
                    if *at == b {
                        q.send(*c);
                    }
                }
                assert_no_alloc::assert_no_alloc(|| m.render(&q, &mut out));
                all.extend_from_slice(&out);
            }
            (all, m.playing())
        };
        // Twice: the second stop, mid-fade, does not start the fade again or end it sooner.
        let once = render(
            &[(0, cue(Cue::Death, 7, 0.4)), (5, Command::Stop { id: 7 })],
            20,
        );
        let twice = render(
            &[
                (0, cue(Cue::Death, 7, 0.4)),
                (5, Command::Stop { id: 7 }),
                (5, Command::Stop { id: 7 }),
                (6, Command::Stop { id: 7 }),
            ],
            20,
        );
        assert_eq!(once, twice, "a second stop changes nothing");
        assert_eq!(once.1, 0, "stopped and over");
        // In the block of its start: it fades from its first sample and is over in 8 ms.
        let at_once = render(
            &[(0, cue(Cue::Death, 7, 0.4)), (0, Command::Stop { id: 7 })],
            3,
        );
        let fade = (STOP_SECS * rate as f32).ceil() as usize;
        assert_eq!(at_once.1, 0);
        assert!(at_once.0[2 * (fade + 1)..].iter().all(|v| *v == 0.0));
        let unstopped = render(&[(0, cue(Cue::Death, 7, 0.4))], 3);
        assert!(
            at_once
                .0
                .iter()
                .zip(&unstopped.0)
                .all(|(a, b)| a.abs() <= b.abs() + 1e-7),
            "never louder than the voice left to play"
        );
        // Stolen: thirty-two long voices named 1 to 32, the first the quietest; a thirty-third
        // takes its slot; a stop for the stolen voice's name then touches nobody.
        let mut full: Vec<(usize, Command)> = (0..VOICES)
            .map(|i| (0, cue(Cue::Death, i as u32 + 1, 0.02 + i as f32 * 0.001)))
            .collect();
        full.push((2, cue(Cue::Death, 33, 0.5)));
        let stolen = render(&full, 12);
        let mut and_stopped = full.clone();
        and_stopped.push((4, Command::Stop { id: 1 }));
        assert_eq!(
            render(&and_stopped, 12),
            stolen,
            "a stop for a voice already stolen"
        );
        // Run out: the blip (50 ms) is over; its name's stop, 100 ms on, touches nobody.
        let ended = render(
            &[(0, cue(Cue::Blip, 9, 0.5)), (0, cue(Cue::Death, 10, 0.3))],
            20,
        );
        let late = render(
            &[
                (0, cue(Cue::Blip, 9, 0.5)),
                (0, cue(Cue::Death, 10, 0.3)),
                (10, Command::Stop { id: 9 }),
            ],
            20,
        );
        assert_eq!(ended, late, "a stop for a voice that ran out");
        // Stolen while it fades: the newcomer carries the faded output on. Two mixers hear
        // the same thirty-two voices and the same stop of the first; one then gets a
        // thirty-third cue, which takes the fading voice. Its first sample after is what the
        // other mixer plays there (the newcomer begins at nothing, and carries what the
        // fading voice was putting out), not a step of the faded voice's level.
        let both = |steal: bool, after: usize| {
            let (mut m, q) = mixer(rate);
            for i in 0..VOICES {
                q.send(cue(Cue::Chime, i as u32 + 1, 0.02 + i as f32 * 0.001));
            }
            let mut out = vec![0.0_f32; 2 * 600];
            m.render(&q, &mut out);
            q.send(Command::Stop { id: 1 });
            let mut some = vec![0.0_f32; 2 * after];
            m.render(&q, &mut some);
            let fading = m.voices[0];
            let level = sample_of(&m.patches[Cue::Chime as usize], fading.cursor).unwrap()
                * fading.left
                * fading.fade;
            if steal {
                q.send(cue(Cue::Blip, 40, 0.9));
            }
            let mut next = vec![0.0_f32; 2 * 441];
            m.render(&q, &mut next);
            (next[0], level, fading.fade, m.voices[0].what)
        };
        let mut mid_wave = 0;
        for after in (60..200).step_by(4) {
            let (with, level, fade, taken) = both(true, after);
            let (without, ..) = both(false, after);
            let blip = Some(What::Patch(Cue::Blip));
            assert_eq!(taken, blip, "the fading voice was taken");
            assert!(fade > 0.4 && fade < 0.9, "mid-fade: {fade}");
            if level.abs() < 0.002 {
                continue;
            }
            mid_wave += 1;
            assert!(
                (with - without).abs() < level.abs() / 4.0,
                "the take-over of a fading voice stepped {}; the voice was at {level}",
                (with - without).abs()
            );
        }
        assert!(mid_wave >= 5, "the test must steal mid-wave: {mid_wave}");
    }

    #[test]
    fn the_renderer_allocates_nothing_and_its_block_is_cheap() {
        let (mut m, q) = mixer(44_100);
        let mut out = vec![0.0_f32; 2 * 512];
        q.send(air(0, Some(Cue::Murmur), 0.5));
        q.send(air(1, Some(Cue::Wind), 0.5));
        m.render(&q, &mut out);
        // (The sender may allocate when its queue grows; the renderer never, which the
        // allocator asserts for every block below.)
        let began = Instant::now();
        let blocks = 10_000;
        for _ in 0..blocks {
            // Keep every voice busy: a long cue every block.
            q.send(Command::Cue {
                cue: Cue::Death,
                left: 0.5,
                right: 0.5,
                pitch: 1.0,
                id: 0,
            });
            assert_no_alloc::assert_no_alloc(|| m.render(&q, &mut out));
        }
        let us = began.elapsed().as_secs_f64() * 1e6 / blocks as f64;
        // (An unoptimised build's number: the budget is checked on the release client's
        // own report, SOUND.md 7.)
        println!(
            "mixer bench (this build): {us:.1} us per 512-frame stereo block with {} voices playing",
            m.playing()
        );
        assert!(m.playing() >= VOICES - 2, "{}", m.playing());
    }

    /// The repository's recorded sounds, decoded (SOUND.md 2.3).
    fn bank() -> &'static crate::sound::samples::Bank {
        let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
        crate::sound::samples::load(std::path::Path::new(assets)).expect("the bank")
    }

    fn take(take: u16, gain: f32, pitch: f32, id: u32) -> Command {
        Command::Take {
            take,
            left: gain,
            right: 0.0,
            pitch,
            id,
        }
    }

    /// SOUND.md 2.3: a take at its own pitch on a device of its own rate is the recording,
    /// sample for sample, from its first to its last, whatever blocks it is rendered in; and
    /// one told before the bank has come, or that the bank has not, is nothing.
    #[test]
    fn a_take_is_the_recording_sample_for_sample() {
        let bank = bank();
        let (mut m, q) = mixer(48_000);
        q.send(take(0, 0.5, 1.0, 0));
        let mut out = vec![0.0_f32; 2 * 512];
        m.render(&q, &mut out);
        assert_eq!((m.playing(), rms(&out)), (0, 0.0), "no bank yet");
        q.send(Command::Bank(crate::sound::samples::BankRef(bank)));
        q.send(take(u16::MAX, 0.5, 1.0, 0));
        m.render(&q, &mut out);
        assert_eq!(m.playing(), 0, "a take the bank has not");
        let longest = (0..bank.takes.len()).max_by_key(|i| bank.takes[*i].len());
        let longest = longest.expect("a bank of some");
        let recording = &bank.takes[longest];
        q.send(take(longest as u16, 0.5, 1.0, 0));
        let mut heard = Vec::new();
        let mut block = [64, 512, 1, 8192, 333].iter().cycle();
        while heard.len() < recording.len() {
            let mut out = vec![0.0_f32; 2 * block.next().unwrap()];
            m.render(&q, &mut out);
            heard.extend(out.chunks_exact(2).map(|f| f[0]));
        }
        for (i, (h, r)) in heard
            .iter()
            .zip(&recording[..recording.len() - 1])
            .enumerate()
        {
            assert_eq!(*h, unheld(*r) * 0.5, "sample {i}");
        }
        assert_eq!(m.playing(), 0, "and it ends with it");
    }

    /// A take six seconds long keeps its pitch to its end: a single's cursor over all of it
    /// would hold a 32nd of a sample there. Played a twelfth up, its samples run out where a
    /// double says they do.
    #[test]
    fn a_long_take_keeps_its_pitch() {
        let bank = bank();
        let (mut m, q) = mixer(44_100);
        q.send(Command::Bank(crate::sound::samples::BankRef(bank)));
        let longest = (0..bank.takes.len()).max_by_key(|i| bank.takes[*i].len());
        let longest = longest.expect("a bank of some");
        q.send(take(longest as u16, 0.5, 1.03, 0));
        let mut frames = 0;
        let mut out = vec![0.0_f32; 2 * 512];
        m.render(&q, &mut out);
        while m.playing() > 0 {
            frames += 512;
            m.render(&q, &mut out);
        }
        let last = bank.takes[longest].len() as f64 - 1.0;
        let want = last / (48_000.0 / 44_100.0 * 1.03);
        assert!(
            (frames as f64 - want).abs() <= 512.0,
            "{frames} frames of {want}"
        );
    }

    /// A take is stopped as a patch is, and its voice stolen without a step.
    #[test]
    fn a_take_stops_and_is_stolen_as_a_patch_is() {
        let bank = bank();
        let (mut m, q) = mixer(48_000);
        q.send(Command::Bank(crate::sound::samples::BankRef(bank)));
        let t = bank.table.sounds.iter().find(|s| s.name == "fire_burst");
        let t = t.expect("the flame's burst").takes[0];
        q.send(take(t, 0.5, 1.0, 7));
        let mut out = vec![0.0_f32; 2 * 4800];
        m.render(&q, &mut out);
        q.send(Command::Stop { id: 7 });
        m.render(&q, &mut out);
        assert_eq!(m.playing(), 0);
        assert!(
            out[2 * 400..].iter().all(|s| *s == 0.0),
            "silent after 8 ms"
        );
        for _ in 0..VOICES {
            q.send(take(t, 0.5 / VOICES as f32, 1.0, 0));
        }
        m.render(&q, &mut out);
        let before = out[out.len() - 2];
        q.send(take(t, 0.9, 1.0, 0));
        m.render(&q, &mut out);
        let most = bank.takes[usize::from(t)]
            .windows(2)
            .map(|w| unheld(w[0]) - unheld(w[1]))
            .fold(0.0_f32, |a, d| a.max(d.abs()));
        let step = (out[0] - before).abs();
        assert!(
            step <= most,
            "{step}: the recording's own steps go to {most}"
        );
    }

    /// The gate of the recorded sounds (the director, 2027-01-02: "as fast as it was there"):
    /// 32 voices of them cost a block no more than the patches' do, and nothing is allocated
    /// when one is started, stolen for or ended.
    #[test]
    fn a_block_of_takes_allocates_nothing_and_costs_what_patches_do() {
        let bank = bank();
        let (mut m, q) = mixer(48_000);
        q.send(Command::Bank(crate::sound::samples::BankRef(bank)));
        let mut out = vec![0.0_f32; 2 * 512];
        m.render(&q, &mut out);
        let mut mean = |command: &dyn Fn(u32) -> Command| -> f64 {
            let blocks = 5_000;
            let began = Instant::now();
            for i in 0..blocks {
                q.send(command(i));
                assert_no_alloc::assert_no_alloc(|| m.render(&q, &mut out));
            }
            assert!(m.playing() >= VOICES - 2, "{}", m.playing());
            began.elapsed().as_secs_f64() * 1e6 / f64::from(blocks)
        };
        let patches = mean(&|_| Command::Cue {
            cue: Cue::Death,
            left: 0.5,
            right: 0.5,
            pitch: 1.03,
            id: 0,
        });
        // (Every take in turn, each from another part of the 19 MB.)
        let all = bank.takes.len() as u32;
        let takes = mean(&|i| take((i % all) as u16, 0.5, 1.03, 0));
        println!(
            "mixer bench (this build): {patches:.1} us per 512-frame block of 32 patches, \
             {takes:.1} of 32 takes"
        );
    }

    #[test]
    fn a_wav_has_its_header_right() {
        let w = wav_bytes(22_050, &[0.0, 0.5, -0.5, 1.0]);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), 22_050);
        assert_eq!(i16::from_le_bytes(w[46..48].try_into().unwrap()), 16383);
    }
}
