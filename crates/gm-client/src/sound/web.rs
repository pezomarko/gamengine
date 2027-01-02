//! The browser plays (SOUND.md 5): one `AudioContext`, every patch an `AudioBuffer`, a
//! pool of thirty-two chains (a gain into a panner into the master) made once, and a cue
//! a source node started into a free chain. The browser mixes on its own thread; the
//! page only makes source nodes (the one node the Web Audio API will not let a page
//! reuse). The recorded sounds' takes are buffers too, which the browser itself decodes
//! (`samples_web.rs`). Nothing of the native mixer is here.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AnalyserNode, AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioParam,
    AudioScheduledSourceNode, GainNode, StereoPannerNode, WaveShaperNode,
};

use super::mixer::{Command, VOICES};
use super::synth::Cue;

/// The rate a patch's buffer is made at and the speed it is played at for its own rate
/// (SOUND.md 5): a browser makes buffers of 8,000 Hz and over only, so a patch of 5,512.5 Hz
/// is made at 11,025 and played at half speed.
pub(super) fn buffer_rate(cue: Cue) -> (f32, f32) {
    let rate = cue.patch().rate();
    if rate < 8_000.0 {
        (2.0 * rate, 0.5)
    } else {
        (rate, 1.0)
    }
}

/// One chain of the pool: made once, a source started into it per cue.
struct Chain {
    gain: GainNode,
    panner: StereoPannerNode,
    /// The source playing through it (kept to be stopped when the chain is stolen).
    source: Option<AudioBufferSourceNode>,
    /// Its gain as its start set it: what the quietest is stolen by, and what a stop of its
    /// voice fades from (`ramp_from`).
    loud: f32,
    /// The voice's name its source plays for (`Command::Cue::id`, 0: none): what a `Stop`
    /// finds it by.
    voice: u32,
    /// Which start the source in it was; `ended` is the latest start whose source has
    /// ended (set by the source's own `ended` event, which fires on a stop as well). The
    /// chain is free when the two agree: an older source's late `ended` cannot free the
    /// chain under a newer one.
    serial: u32,
    ended: Rc<Cell<u32>>,
}

impl Chain {
    fn free(&self) -> bool {
        self.serial == self.ended.get()
    }
}

/// The nodes, once the browser allows sound.
struct Graph {
    context: AudioContext,
    buffers: Vec<AudioBuffer>,
    master: GainNode,
    /// The soft clip after the master (SOUND.md 7's ceiling): the gain that brings the sum
    /// into the shaper's span, and the shaper. Kept with the graph they are part of.
    _ceiling: (GainNode, WaveShaperNode),
    analyser: AnalyserNode,
    chains: Vec<Chain>,
}

pub struct Audio {
    /// The recorded sounds' takes, each decoded (none until they have come: SOUND.md 2.3).
    pub takes: Vec<AudioBuffer>,
    /// The rendered patches, until they are the browser's buffers.
    patches: Arc<Vec<Vec<f32>>>,
    graph: Option<Graph>,
    master: f32,
    /// The loudest RMS the analyser saw, and when it was last read.
    loudest: f32,
    last_read: f64,
    scratch: Vec<f32>,
    /// Cues the graph took, and how many took a chain from a sound still playing.
    started: u32,
    stolen: u32,
    /// The air's voices (SOUND.md 3.3: `air_web.rs`).
    air: super::air_web::Voices,
    /// The context, made by the handler of the first click or key on the page: the
    /// gesture a browser wants before it plays, and some browsers (Safari) want the
    /// context made or resumed on the gesture's own call stack, not at the next frame.
    context: Rc<RefCell<Option<AudioContext>>>,
}

/// Move a parameter from where it is now to `value` over `secs` (0: at once). A ramp
/// runs from the parameter's previous event, which may be long past: so the present
/// value is set first, as the anchor, and what was scheduled after now is cancelled.
pub(super) fn move_param(p: &AudioParam, now: f64, value: f32, secs: f64) {
    let _ = p.cancel_scheduled_values(now);
    let _ = p.set_value_at_time(p.value(), now);
    if secs > 0.0 {
        let _ = p.linear_ramp_to_value_at_time(value, now + secs);
    } else {
        let _ = p.set_value_at_time(value, now);
    }
}

/// Ramp a parameter from `from` to `value` over `secs` from `now`: a voice's stop, anchored
/// on the gain its start set (review RA3, S5: `move_param` anchors on `value()`, what the
/// graph last rendered, which for a voice begun in this same task is the chain's gain of the
/// voice before it, 0 after a stop, 1 on a chain never used; that start's own setting is
/// cancelled with the rest, and the voice faded from the wrong gain).
fn ramp_from(p: &AudioParam, now: f64, from: f32, value: f32, secs: f64) {
    let _ = p.cancel_scheduled_values(now);
    let _ = p.set_value_at_time(from, now);
    let _ = p.linear_ramp_to_value_at_time(value, now + secs);
}

/// Have `source` call `f` once when it ends (the closure frees itself then). The handler
/// first takes itself off its source (since 2026-12-26, review RV3): Chrome fires `ended`
/// twice when a scheduled stop falls beside the end of the source's buffer, and a closure of
/// one call, called again, throws ("closure invoked recursively or after being dropped").
pub(super) fn on_ended(source: &AudioBufferSourceNode, f: impl FnOnce() + 'static) {
    let own = source.clone();
    let f = Closure::once_into_js(move || {
        AudioScheduledSourceNode::set_onended(&own, None);
        f();
    });
    AudioScheduledSourceNode::set_onended(source, Some(f.unchecked_ref()));
}

impl Audio {
    pub fn new(patches: Arc<Vec<Vec<f32>>>) -> Audio {
        let context = Rc::new(RefCell::new(None));
        // The first click or key anywhere on the page is the gesture (the click that
        // takes the pointer, usually): its handler makes the context and resumes it,
        // there and then; the graph is made on it at the next frame. Every later gesture
        // resumes a context found suspended. (The listeners live as long as the page:
        // made once, never dropped.)
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            for kind in ["pointerdown", "keydown"] {
                let cell = context.clone();
                let on_gesture = Closure::<dyn FnMut()>::new(move || {
                    let Ok(mut slot) = cell.try_borrow_mut() else {
                        return;
                    };
                    match &*slot {
                        None => match AudioContext::new() {
                            Ok(c) => {
                                let _ = c.resume();
                                *slot = Some(c);
                            }
                            Err(e) => {
                                log::info!("sound: the browser gives no audio context: {e:?}")
                            }
                        },
                        Some(c) if c.state() == AudioContextState::Suspended => {
                            let _ = c.resume();
                        }
                        Some(_) => {}
                    }
                });
                let _ = document
                    .add_event_listener_with_callback(kind, on_gesture.as_ref().unchecked_ref());
                on_gesture.forget();
            }
        }
        Audio {
            takes: Vec::new(),
            patches,
            graph: None,
            master: 1.0,
            loudest: 0.0,
            last_read: 0.0,
            scratch: vec![0.0; 1024],
            started: 0,
            stolen: 0,
            air: Default::default(),
            context,
        }
    }

    /// Make the graph once the gesture has made the context, resume a suspended
    /// context, read the analyser once a second.
    pub fn frame(&mut self) {
        if self.graph.is_none() {
            let context = self.context.try_borrow().ok().and_then(|c| c.clone());
            let Some(context) = context else { return };
            self.graph = self.build(context);
            if let Some(g) = &self.graph {
                // The patches are the browser's buffers now; the air told before plays.
                self.patches = Arc::new(Vec::new());
                self.air.build((&g.context, &g.master, &g.buffers));
            }
        }
        let Some(g) = &self.graph else { return };
        if g.context.state() == AudioContextState::Suspended {
            let _ = g.context.resume();
        }
        let now = g.context.current_time();
        if now - self.last_read >= 1.0 {
            self.last_read = now;
            let n = (g.analyser.fft_size() as usize).min(self.scratch.len());
            g.analyser
                .get_float_time_domain_data(&mut self.scratch[..n]);
            let rms = (self.scratch[..n].iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt();
            if rms.is_finite() {
                self.loudest = self.loudest.max(rms);
            }
        }
    }

    fn build(&self, context: AudioContext) -> Option<Graph> {
        let mut buffers = Vec::with_capacity(self.patches.len());
        for (p, cue) in self.patches.iter().zip(Cue::ALL) {
            let buffer = context
                .create_buffer(1, p.len().max(1) as u32, buffer_rate(cue).0)
                .ok()?;
            if !p.is_empty() {
                buffer.copy_to_channel(p, 0).ok()?;
            }
            buffers.push(buffer);
        }
        let master = context.create_gain().ok()?;
        master.gain().set_value(self.master);
        // The ceiling (SOUND.md 7), as natively: the sum through the mixer's soft clip. A
        // shaper reads its input over -1 to 1, so the sum is brought into that first and the
        // curve's points are the clip of the sums they stand for (`mixer::soft_curve`).
        let into = context.create_gain().ok()?;
        into.gain().set_value(1.0 / super::mixer::SOFT_SPAN);
        let clip = context.create_wave_shaper().ok()?;
        clip.set_curve_opt_f32_slice(Some(&mut super::mixer::soft_curve()));
        let analyser = context.create_analyser().ok()?;
        analyser.set_fft_size(1024);
        master.connect_with_audio_node(&into).ok()?;
        into.connect_with_audio_node(&clip).ok()?;
        clip.connect_with_audio_node(&analyser).ok()?;
        analyser
            .connect_with_audio_node(&context.destination())
            .ok()?;
        let mut chains = Vec::with_capacity(VOICES);
        for _ in 0..VOICES {
            let gain = context.create_gain().ok()?;
            let panner = context.create_stereo_panner().ok()?;
            gain.connect_with_audio_node(&panner).ok()?;
            panner.connect_with_audio_node(&master).ok()?;
            chains.push(Chain {
                gain,
                panner,
                source: None,
                loud: 0.0,
                voice: 0,
                serial: 0,
                ended: Rc::new(Cell::new(0)),
            });
        }
        log::info!(
            "sound: the browser's audio context is made at {} Hz",
            context.sample_rate()
        );
        Some(Graph {
            context,
            buffers,
            master,
            _ceiling: (into, clip),
            analyser,
            chains,
        })
    }

    /// Apply a command; `false` when the browser does not play yet (the cue is lost; the
    /// air and the master are kept for when it does).
    pub fn apply(&mut self, c: Command) -> bool {
        // (A number that is none is dropped, as natively: a rate or a gain set to one
        // throws in a browser, through the frame. Review RV3's F6.)
        if !c.finite() {
            return true;
        }
        match c {
            Command::Master(m) => {
                self.master = m;
                if let Some(g) = &self.graph {
                    // (Ramped as natively: a step clicks. Review T5.)
                    let secs = super::mixer::MASTER_SECS as f64;
                    move_param(&g.master.gain(), g.context.current_time(), m, secs);
                }
                true
            }
            Command::Air(t) => {
                let g = self.graph.as_ref();
                self.air
                    .told(t, g.map(|g| (&g.context, &g.master, &g.buffers[..])));
                true
            }
            // Everything out over the mixer's `STOP_SECS`, as natively (review RV3's F9:
            // cut at once it was a step): each chain as a `Stop` takes it out, its `ended`
            // freeing it. (A chain a `Stop` is already taking out has no `loud` left.)
            Command::Quiet => {
                self.air.quiet(self.graph.as_ref().map(|g| &g.context));
                if let Some(g) = &mut self.graph {
                    let now = g.context.current_time();
                    let secs = super::mixer::STOP_SECS as f64;
                    for chain in g.chains.iter_mut() {
                        if let (Some(s), true) = (&chain.source, chain.loud > 0.0) {
                            ramp_from(&chain.gain.gain(), now, chain.loud, 0.0, secs);
                            let _ = AudioScheduledSourceNode::stop_with_when(s, now + secs);
                        }
                        chain.voice = 0;
                        chain.loud = 0.0;
                    }
                }
                true
            }
            Command::Cue {
                cue,
                left,
                right,
                pitch,
                id,
            } => self.play_cue(cue, left, right, pitch, id),
            Command::Take {
                take,
                left,
                right,
                pitch,
                id,
            } => {
                let Some(buffer) = self.takes.get(usize::from(take)).cloned() else {
                    return false;
                };
                self.play(&buffer, pitch, (left, right), id)
            }
            // The chain's gain ramped to nothing over the mixer's `STOP_SECS`, and its source
            // stopped there: its `ended` frees the chain (SOUND.md 5).
            Command::Stop { id } => {
                if let Some(g) = &mut self.graph {
                    let now = g.context.current_time();
                    let secs = super::mixer::STOP_SECS as f64;
                    for chain in g.chains.iter_mut().filter(|c| id != 0 && c.voice == id) {
                        if let Some(s) = &chain.source {
                            ramp_from(&chain.gain.gain(), now, chain.loud, 0.0, secs);
                            let _ = AudioScheduledSourceNode::stop_with_when(s, now + secs);
                            // (On its way out: the first to be taken, and a `Quiet` does
                            // not ramp it again from its start's gain.)
                            chain.loud = 0.0;
                        }
                        chain.voice = 0;
                    }
                }
                true
            }
            Command::AirCue {
                cue,
                left,
                right,
                pitch,
            } => self.play_cue(cue, left, right, pitch, 0),
            // (The browser's music is its own nodes: `music_web.rs`.)
            Command::Music(_) => true,
        }
    }

    fn play_cue(&mut self, cue: Cue, left: f32, right: f32, pitch: f32, id: u32) -> bool {
        let buffer = self.graph.as_ref().map(|g| g.buffers.get(cue as usize));
        let Some(buffer) = buffer.flatten().cloned() else {
            return false;
        };
        self.play(&buffer, pitch * buffer_rate(cue).1, (left, right), id)
    }

    /// A source of `buffer` at `rate` into a free chain, or into the quietest's.
    fn play(
        &mut self,
        buffer: &AudioBuffer,
        rate: f32,
        (left, right): (f32, f32),
        id: u32,
    ) -> bool {
        let Some(g) = &mut self.graph else {
            return false;
        };
        if g.context.state() != AudioContextState::Running {
            return false;
        }
        // A free chain, or else the quietest (its sound stops; a stop ends it, and that
        // `ended` carries the old serial, so it cannot free the chain under the new).
        let i = match g.chains.iter().position(Chain::free) {
            Some(i) => i,
            None => {
                self.stolen += 1;
                let mut quietest = 0;
                for (i, c) in g.chains.iter().enumerate() {
                    if c.loud < g.chains[quietest].loud {
                        quietest = i;
                    }
                }
                if let Some(s) = g.chains[quietest].source.take() {
                    let _ = AudioScheduledSourceNode::stop(&s);
                }
                quietest
            }
        };
        let Ok(source) = g.context.create_buffer_source() else {
            return false;
        };
        source.set_buffer(Some(buffer));
        source.playback_rate().set_value(rate);
        let chain = &mut g.chains[i];
        // The pair of ears as the mixer plays them, as one gain and one pan.
        let (loud, pan) = super::mixer::gain_pan(left.max(0.0), right.max(0.0));
        let loud = loud.max(1e-6);
        let now = g.context.current_time();
        move_param(&chain.gain.gain(), now, loud, 0.0);
        move_param(&chain.panner.pan(), now, pan, 0.0);
        if source.connect_with_audio_node(&chain.gain).is_err()
            || AudioScheduledSourceNode::start(&source).is_err()
        {
            return false;
        }
        // (The closure after the start: a source that never started never ends, and a
        // closure never called is never freed. `ended` is an event, never fired inside
        // `start`.)
        chain.serial = chain.serial.wrapping_add(1);
        let (serial, ended) = (chain.serial, chain.ended.clone());
        on_ended(&source, move || {
            // (Serials only grow; the latest end wins.)
            if serial.wrapping_sub(ended.get()) < u32::MAX / 2 {
                ended.set(serial);
            }
        });
        chain.source = Some(source);
        chain.loud = loud;
        chain.voice = id;
        self.started += 1;
        true
    }

    /// The chains free now: an air one-shot starts only while eight are (SOUND.md 3.3).
    pub fn free_chains(&self) -> usize {
        self.graph
            .as_ref()
            .map_or(0, |g| g.chains.iter().filter(|c| c.free()).count())
    }

    /// The context and the master once the browser plays: the music's nodes go into the
    /// master as the cues' do (MUSIC.md 15).
    pub fn context_master(&self) -> Option<(&AudioContext, &GainNode)> {
        let g = self.graph.as_ref()?;
        (g.context.state() == AudioContextState::Running).then_some((&g.context, &g.master))
    }

    /// For the report: whether the browser plays, what it took, how many chains are
    /// busy now, the loudest it got.
    pub fn report(&self) -> String {
        let (state, busy) = match &self.graph {
            None => ("none", 0),
            Some(g) => (
                match g.context.state() {
                    AudioContextState::Running => "running",
                    AudioContextState::Suspended => "suspended",
                    _ => "closed",
                },
                g.chains.iter().filter(|c| !c.free()).count(),
            ),
        };
        format!(
            " context={state} started={} stolen={} busy={busy} loudest_rms={:.4}",
            self.started, self.stolen, self.loudest
        )
    }
}
