//! The native output (SOUND.md 4): the default device through `cpal`, whose callback
//! renders the mixer (on the PS4 the console's own output, fed by a thread of ours: `console`);
//! or, for a run that must be measured on a machine without a device, the frame clock
//! rendering the mixer into a WAV (`--sound-dump FILE`).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

#[cfg(target_vendor = "sony")]
pub use console::Device;
#[cfg(not(target_vendor = "sony"))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use super::mixer::{Mixer, Queue, one_ear, wav_bytes};
use super::synth::RATE;

/// What the callback measured of itself: microseconds per block, the largest and the sum
/// (the mean is the sum over the count), and how many blocks and output frames.
#[derive(Default)]
pub struct Meter {
    pub max_us: AtomicU64,
    pub sum_us: AtomicU64,
    pub blocks: AtomicU64,
    pub frames: AtomicU64,
}

impl Meter {
    fn note(&self, us: u64, frames: u64) {
        self.max_us.fetch_max(us, Ordering::Relaxed);
        self.sum_us.fetch_add(us, Ordering::Relaxed);
        self.blocks.fetch_add(1, Ordering::Relaxed);
        self.frames.fetch_add(frames, Ordering::Relaxed);
    }

    /// Microseconds per 512 output frames, the mean and the largest block as it was.
    pub fn per_512(&self) -> (f64, u64) {
        let frames = self.frames.load(Ordering::Relaxed).max(1) as f64;
        let sum = self.sum_us.load(Ordering::Relaxed) as f64;
        (sum * 512.0 / frames, self.max_us.load(Ordering::Relaxed))
    }
}

/// The device, playing for as long as it is held.
#[cfg(not(target_vendor = "sony"))]
pub struct Device {
    _stream: cpal::Stream,
    pub meter: Arc<Meter>,
    pub rate: u32,
    /// Frames a block, when the device took the asking; 0 when it chose itself.
    pub buffer: u32,
}

#[cfg(not(target_vendor = "sony"))]
impl Device {
    /// Open the default output device. `None` when there is none, or it cannot be opened:
    /// the game plays silently.
    pub fn open(patches: Arc<Vec<Vec<i16>>>, queue: Queue) -> Option<Device> {
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            log::info!("sound device: none is offered by {:?}", host.id());
            return None;
        };
        let supported = match device.default_output_config() {
            Ok(c) => c,
            Err(e) => {
                log::info!("sound device: no output configuration: {e}");
                return None;
            }
        };
        let format = supported.sample_format();
        let mut config: cpal::StreamConfig = supported.into();
        let rate = config.sample_rate;
        let channels = config.channels as usize;
        if channels == 0 {
            return None;
        }
        // A short buffer, so that a sound follows what it is the sound of (SOUND.md 4):
        // 512 frames are 11.6 ms at 44.1 kHz. A device that will not is opened as it
        // likes.
        config.buffer_size = cpal::BufferSize::Fixed(512);
        let meter = Arc::new(Meter::default());
        let mut buffer = 512;
        let mut stream = Self::stream(
            &device,
            &config,
            format,
            patches.clone(),
            queue.clone(),
            meter.clone(),
            channels,
        );
        if stream.is_none() {
            config.buffer_size = cpal::BufferSize::Default;
            buffer = 0;
            stream = Self::stream(
                &device,
                &config,
                format,
                patches,
                queue,
                meter.clone(),
                channels,
            );
        }
        let stream = stream?;
        if let Err(e) = stream.play() {
            log::info!("sound device: cannot play: {e}");
            return None;
        }
        log::info!(
            "sound device: {rate} Hz, {channels} channels, {format}, buffer {}",
            if buffer == 0 {
                "the device's own".to_string()
            } else {
                format!("{buffer} frames")
            }
        );
        Some(Device {
            _stream: stream,
            meter,
            rate,
            buffer,
        })
    }

    fn stream(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        format: cpal::SampleFormat,
        patches: Arc<Vec<Vec<i16>>>,
        queue: Queue,
        m: Arc<Meter>,
        channels: usize,
    ) -> Option<cpal::Stream> {
        let mut mixer = Mixer::new(patches, config.sample_rate);
        // Stereo is rendered into this and spread over the device's channels: made once,
        // never grown in the callback.
        let mut stereo = vec![0.0_f32; 2 * 8192];
        let err = |e: cpal::Error| log::warn!("sound device: {e}");
        let config = *config;
        let stream = match format {
            cpal::SampleFormat::F32 => device
                .build_output_stream(
                    config,
                    move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                        let began = Instant::now();
                        render_into(&mut mixer, &queue, &mut stereo, channels, out, |v| v);
                        m.note(
                            began.elapsed().as_micros() as u64,
                            (out.len() / channels) as u64,
                        );
                    },
                    err,
                    None,
                )
                .map_err(|e| {
                    log::info!("sound device: cannot open ({:?}): {e}", config.buffer_size)
                })
                .ok()?,
            cpal::SampleFormat::I16 => device
                .build_output_stream(
                    config,
                    move |out: &mut [i16], _: &cpal::OutputCallbackInfo| {
                        let began = Instant::now();
                        render_into(&mut mixer, &queue, &mut stereo, channels, out, |v| {
                            (v * 32767.0) as i16
                        });
                        m.note(
                            began.elapsed().as_micros() as u64,
                            (out.len() / channels) as u64,
                        );
                    },
                    err,
                    None,
                )
                .map_err(|e| {
                    log::info!("sound device: cannot open ({:?}): {e}", config.buffer_size)
                })
                .ok()?,
            other => {
                log::info!("sound device: {other} samples are not played; the game is silent");
                return None;
            }
        };
        Some(stream)
    }
}

/// Render as many stereo frames as `out` holds (in blocks that fit the scratch), and
/// spread them over the device's channels: the first two get left and right, the rest
/// get nothing (a surround device plays the pair in front); a device of one channel gets
/// both ears as one (`mixer::one_ear`).
fn render_into<T: Copy + Default>(
    mixer: &mut Mixer,
    queue: &Queue,
    stereo: &mut [f32],
    channels: usize,
    out: &mut [T],
    convert: impl Fn(f32) -> T,
) {
    let frames = out.len() / channels;
    let per_block = stereo.len() / 2;
    let mut done = 0;
    let mut first = true;
    while done < frames {
        let n = (frames - done).min(per_block);
        let block = &mut stereo[..2 * n];
        if first {
            mixer.render(queue, block);
            first = false;
        } else {
            mixer.render_block(block);
        }
        for (i, frame) in out[done * channels..(done + n) * channels]
            .chunks_exact_mut(channels)
            .enumerate()
        {
            let (left, right) = (block[2 * i], block[2 * i + 1]);
            if channels == 1 {
                frame[0] = convert(one_ear(left, right));
                continue;
            }
            frame[0] = convert(left);
            frame[1] = convert(right);
            for extra in frame.iter_mut().skip(2) {
                *extra = T::default();
            }
        }
        done += n;
    }
}

/// The PS4's output (SOUND.md 4, docs/PS4.md 9): the console's main port (libSceAudioOut,
/// through `gm-ps4`), 16-bit stereo at 48 kHz, a grain of 512 frames (10.7 ms, the desktop's
/// block). A thread of its own renders the mixer a grain at a time and hands it to the port,
/// which takes it when it has room: the port's clock paces the thread, as a device's callback
/// is paced on the desktop.
#[cfg(target_vendor = "sony")]
mod console {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    use super::super::mixer::{Mixer, Queue};
    use super::{Meter, render_into};

    /// Frames a grain.
    const GRAIN: u32 = 512;

    /// The port, playing for as long as this is held.
    pub struct Device {
        stop: Arc<AtomicBool>,
        pub meter: Arc<Meter>,
        pub rate: u32,
        pub buffer: u32,
    }

    impl Device {
        /// Open the console's main output. `None` when it cannot be opened: the game plays
        /// silently.
        pub fn open(patches: Arc<Vec<Vec<i16>>>, queue: Queue) -> Option<Device> {
            let port = match gm_ps4::audio::Port::open(GRAIN) {
                Ok(p) => p,
                Err(e) => {
                    log::info!("sound device: the console's output: {e}; the game is silent");
                    return None;
                }
            };
            let rate = gm_ps4::audio::Port::RATE;
            let meter = Arc::new(Meter::default());
            let stop = Arc::new(AtomicBool::new(false));
            let (m, halt) = (meter.clone(), stop.clone());
            let started = std::thread::Builder::new()
                .name("gm-sound".into())
                .spawn(move || {
                    let mut mixer = Mixer::new(patches, rate);
                    let frames = port.frames();
                    let mut stereo = vec![0.0_f32; 2 * frames];
                    let mut out = vec![0_i16; 2 * frames];
                    let mut said = false;
                    while !halt.load(Ordering::Relaxed) {
                        let began = Instant::now();
                        render_into(&mut mixer, &queue, &mut stereo, 2, &mut out, |v| {
                            (v * 32767.0) as i16
                        });
                        m.note(began.elapsed().as_micros() as u64, frames as u64);
                        // (Waits for the port's room: a grain's time at most.)
                        if let Err(e) = port.output(&out) {
                            if !std::mem::replace(&mut said, true) {
                                log::warn!("sound device: {e}");
                            }
                            // A port that refuses is not spun on.
                            std::thread::sleep(std::time::Duration::from_millis(10));
                        }
                    }
                });
            if let Err(e) = started {
                log::info!("sound device: no thread for it ({e}); the game is silent");
                return None;
            }
            log::info!(
                "sound device: the console's main output, {rate} Hz, 2 channels, i16, buffer {GRAIN} frames"
            );
            Some(Device {
                stop,
                meter,
                rate,
                buffer: GRAIN,
            })
        }
    }

    impl Drop for Device {
        /// The thread ends after the grain it is at (it is not waited for: it holds the port,
        /// which plays out and closes as the thread ends).
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }
}

/// The mixer rendered by the frame clock at the patches' own rate, kept, and written as
/// a WAV at the end: a run that can be measured on a machine without a device.
pub struct Dump {
    mixer: Mixer,
    queue: Queue,
    samples: Vec<f32>,
    carry: f32,
    pub meter: Meter,
    path: std::path::PathBuf,
}

impl Dump {
    pub fn new(patches: Arc<Vec<Vec<i16>>>, queue: Queue, path: std::path::PathBuf) -> Dump {
        Dump {
            mixer: Mixer::new(patches, RATE),
            queue,
            samples: Vec::new(),
            carry: 0.0,
            meter: Meter::default(),
            path,
        }
    }

    /// Render the frame's worth of time (at most a quarter of a second: a stalled frame
    /// is not an hour of silence).
    pub fn advance(&mut self, secs: f32) {
        let want = secs.clamp(0.0, 0.25) * RATE as f32 + self.carry;
        let frames = want.floor() as usize;
        self.carry = want - frames as f32;
        if frames == 0 {
            return;
        }
        let began = Instant::now();
        let start = self.samples.len();
        self.samples.resize(start + 2 * frames, 0.0);
        self.mixer.render(&self.queue, &mut self.samples[start..]);
        self.meter
            .note(began.elapsed().as_micros() as u64, frames as u64);
    }

    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / 2.0 / RATE as f32
    }

    /// What the music did since it was last asked, for the trace (`music::traced`).
    pub fn music_log(&mut self) -> &mut super::music::Log {
        &mut self.mixer.music.conductor.log
    }

    /// Write the WAV; how many seconds it holds.
    pub fn finish(&self) -> std::io::Result<f32> {
        std::fs::write(&self.path, wav_bytes(RATE, &self.samples))?;
        Ok(self.seconds())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::mixer::{CLIP, Command, hold_all};
    use crate::sound::synth::{Cue, render_all};

    /// SOUND.md 4 (review RV3's F8): a device of one channel (a headset in call mode, a
    /// speakerphone) plays both ears. A cue hard to the right, which is nothing in the left
    /// ear, is heard there: each frame is the two ears' sum at 0.707 through the soft clip,
    /// so that a sound in the middle is as loud as it was told and two ears at the ceiling
    /// stay under it.
    #[test]
    fn a_device_of_one_channel_plays_both_ears() {
        let patches = Arc::new(hold_all(&render_all()));
        let play = |channels: usize| -> Vec<f32> {
            let mut mixer = Mixer::new(patches.clone(), 44_100);
            let queue = Queue::default();
            queue.send(Command::Cue {
                cue: Cue::Chime,
                left: 0.0,
                right: 1.0,
                pitch: 1.0,
                id: 0,
            });
            let mut stereo = vec![0.0_f32; 2 * 8192];
            let mut out = vec![0.0_f32; channels * 4096];
            render_into(&mut mixer, &queue, &mut stereo, channels, &mut out, |v| v);
            out
        };
        let (two, one) = (play(2), play(1));
        let loudest = |ear: usize| {
            two.chunks_exact(2)
                .fold(0.0_f32, |most, f| most.max(f[ear].abs()))
        };
        assert_eq!(loudest(0), 0.0, "hard right: nothing in the left ear");
        assert!(loudest(1) > 0.05, "and a chime in the right");
        let heard = one.iter().fold(0.0_f32, |most, s| most.max(s.abs()));
        assert!(
            heard > 0.7 * loudest(1) * 0.99,
            "one channel hears what is to the right: {heard} of {}",
            loudest(1)
        );
        for (i, (mono, ears)) in one.iter().zip(two.chunks_exact(2)).enumerate() {
            assert_eq!(*mono, one_ear(ears[0], ears[1]), "frame {i}");
        }
        // In the middle (each ear at 0.707 of it) a sound is what it was; two ears at the
        // ceiling stay under it.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        assert!((one_ear(0.5 * half, 0.5 * half) - 0.5).abs() < 1e-6);
        assert!(one_ear(CLIP, CLIP) < CLIP && one_ear(-CLIP, -CLIP) > -CLIP);
    }
}
