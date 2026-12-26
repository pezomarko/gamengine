//! The air in a browser (SOUND.md 5 and 3.3, since 2026-12-25; the composer's AIR.md 9.8): an
//! air voice is a looping source node into a gain into a panner into the master, its values
//! moved over the native voice's 0.1 s line by the same ramps as everything here. What the
//! frame tells it is the native mixer's (`air.rs`).

use std::f32::consts::PI;

use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioScheduledSourceNode, GainNode,
    StereoPannerNode,
};

use gm_model::sound::air::{RAMP_SECS, SLOTS};

use super::air::{HAIR, Told, moved};
use super::synth::Cue;
use super::web::{buffer_rate, move_param, on_ended};

/// What a browser needs to make a voice: the context, the master, the patches' buffers.
pub type Graph<'a> = (&'a AudioContext, &'a GainNode, &'a [AudioBuffer]);

/// One air voice's nodes, for the loop it plays.
struct Nodes {
    patch: Cue,
    source: AudioBufferSourceNode,
    gain: GainNode,
    panner: StereoPannerNode,
    /// What its gain, its pan and its rate were last moved toward.
    aim: [f32; 3],
}

impl Nodes {
    /// Out over the line, then stopped, and its nodes let go of each other.
    fn go(self, context: &AudioContext) {
        self.out(context, f64::from(RAMP_SECS));
    }

    /// Out over `secs`, then stopped, and its nodes let go of each other.
    fn out(self, context: &AudioContext, secs: f64) {
        let now = context.current_time();
        move_param(&self.gain.gain(), now, 0.0, secs);
        let _ = AudioScheduledSourceNode::stop_with_when(&self.source, now + secs + 0.05);
        self.let_go_when_ended();
    }

    /// (Called once though the event may come twice: `web::on_ended`.)
    fn let_go_when_ended(&self) {
        let (source, gain, panner) = (self.source.clone(), self.gain.clone(), self.panner.clone());
        on_ended(&self.source, move || {
            let _ = source.disconnect();
            let _ = gain.disconnect();
            let _ = panner.disconnect();
        });
    }
}

/// The air's voices on the page: what each was last told (kept until the graph exists), and
/// its nodes.
#[derive(Default)]
pub struct Voices {
    told: [Option<Told>; SLOTS],
    nodes: [Option<Nodes>; SLOTS],
}

/// A pair of ears as one gain and one pan (AIR.md 9.8): exact for one voice.
fn gain_pan(left: f32, right: f32) -> (f32, f32) {
    let gain = left.hypot(right);
    let pan = if gain > 0.0 {
        (4.0 / PI) * right.atan2(left) - 1.0
    } else {
        0.0
    };
    (gain, pan.clamp(-1.0, 1.0))
}

impl Voices {
    /// A voice told; played now when the graph exists, else when it is made.
    pub fn told(&mut self, t: Told, graph: Option<Graph>) {
        let slot = usize::from(t.slot);
        if slot >= SLOTS {
            return;
        }
        self.told[slot] = Some(t).filter(|t| t.patch.is_some());
        if let Some(g) = graph {
            self.play(slot, t, g);
        }
    }

    /// The graph is made: every voice told before it plays.
    pub fn build(&mut self, g: Graph) {
        for slot in 0..SLOTS {
            if let Some(t) = self.told[slot] {
                self.play(slot, t, g);
            }
        }
    }

    /// A zone left: every voice out over the mixer's `STOP_SECS` (at once without a
    /// context to time it by), as natively.
    pub fn quiet(&mut self, context: Option<&AudioContext>) {
        self.told = [None; SLOTS];
        for n in self.nodes.iter_mut().filter_map(Option::take) {
            match context {
                Some(c) => n.out(c, f64::from(super::mixer::STOP_SECS)),
                None => {
                    let _ = AudioScheduledSourceNode::stop(&n.source);
                    n.let_go_when_ended();
                }
            }
        }
    }

    fn play(&mut self, slot: usize, t: Told, (context, master, buffers): Graph) {
        let now = context.current_time();
        let ramp = f64::from(RAMP_SECS);
        let (gain, pan) = gain_pan(t.left.max(0.0), t.right.max(0.0));
        match t.patch {
            Some(patch) if self.nodes[slot].as_ref().is_some_and(|n| n.patch == patch) => {
                let n = self.nodes[slot].as_mut().expect("its nodes");
                let rate = t.pitch.clamp(0.25, 4.0) * buffer_rate(patch).1;
                // Only what moved by more than a hair is moved (since 2026-12-26, review RV3:
                // three calls a parameter, nine a word): one left alone goes on along its line.
                if moved(n.aim[0], gain) {
                    move_param(&n.gain.gain(), now, gain, ramp);
                    n.aim[0] = gain;
                }
                if (n.aim[1] - pan).abs() > HAIR {
                    move_param(&n.panner.pan(), now, pan, ramp);
                    n.aim[1] = pan;
                }
                if moved(n.aim[2], rate) {
                    move_param(&n.source.playback_rate(), now, rate, ramp);
                    n.aim[2] = rate;
                }
            }
            Some(patch) => {
                if let Some(old) = self.nodes[slot].take() {
                    old.go(context);
                }
                self.nodes[slot] = Self::make(context, master, buffers, patch, t, gain, pan);
            }
            None => {
                if let Some(old) = self.nodes[slot].take() {
                    old.go(context);
                }
            }
        }
    }

    /// A loop's nodes, begun at its phase, its gain coming in over the line.
    fn make(
        context: &AudioContext,
        master: &GainNode,
        buffers: &[AudioBuffer],
        patch: Cue,
        t: Told,
        gain: f32,
        pan: f32,
    ) -> Option<Nodes> {
        let buffer = buffers.get(patch as usize)?;
        let source = context.create_buffer_source().ok()?;
        source.set_buffer(Some(buffer));
        source.set_loop(true);
        let rate = t.pitch.clamp(0.25, 4.0) * buffer_rate(patch).1;
        source.playback_rate().set_value(rate);
        let node = context.create_gain().ok()?;
        node.gain().set_value(0.0);
        let panner = context.create_stereo_panner().ok()?;
        panner.pan().set_value(pan);
        source.connect_with_audio_node(&node).ok()?;
        node.connect_with_audio_node(&panner).ok()?;
        panner.connect_with_audio_node(master).ok()?;
        let now = context.current_time();
        let offset = f64::from(t.phase.clamp(0.0, 1.0)) * buffer.duration();
        AudioBufferSourceNode::start_with_when_and_grain_offset(&source, now, offset).ok()?;
        move_param(&node.gain(), now, gain, f64::from(RAMP_SECS));
        Some(Nodes {
            patch,
            source,
            gain: node,
            panner,
            aim: [gain, pan, rate],
        })
    }
}
