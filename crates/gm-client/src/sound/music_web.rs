//! The music in a browser (MUSIC.md 6.4, 15): the conductor of `music.rs` run on the frame, a
//! block at a time up to 0.1 s ahead of the audio context's clock. Every voice is the
//! browser's own source node, started by that clock at its sample, into a gain (the note's, and
//! its letting go) and a panner (its track's place), into its bus's gain, into the sound's
//! master. Nothing of the native player's mixing is here; the voices given out are the same
//! (a ledger of the music's 32 stands for the pool).

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioScheduledSourceNode, GainNode,
};

use gm_model::music::num::exp;
use gm_model::music::queue::Waiting;
use gm_model::music::{Kind, bank::PARTS, pool::VOICES};

use super::music::{BLOCK, BUSES, Conductor, HEARD, Order, STREAMS, Set, SetRef, keep};

/// How far ahead of the audio clock the conductor runs (a frame that comes late does not make
/// a note late).
const MARGIN: f64 = 0.1;

/// A voice the browser plays, as the ledger knows it.
struct Voice {
    source: AudioBufferSourceNode,
    gain: GainNode,
    bus: u8,
    start: i64,
    /// The sample it ends on, as the native voice would.
    end: i64,
    block: u64,
    spec: gm_model::music::voice::VoiceSpec,
}

struct Graph {
    context: AudioContext,
    conductor: Conductor,
    set: &'static Set,
    rate: f64,
    buffers: Vec<AudioBuffer>,
    buses: Vec<GainNode>,
    /// Each bus's gain at the last block's end, and whether it was moving into it.
    last: [f32; BUSES],
    moving: [bool; BUSES],
    voices: Vec<Option<Voice>>,
}

/// The music on the page: the bank fetched once the person's gesture has made the sound's
/// context (behind what a first session fetched before its first frames, WEB.md 4), then the
/// conductor and the nodes.
#[derive(Default)]
pub struct WebMusic {
    assets: String,
    fetched: Rc<RefCell<Option<Result<Set, String>>>>,
    /// A fetch is on its way.
    asking: bool,
    /// The browser's own cache was asked: the front screens' only way (WEB.md 4.2).
    cache_asked: bool,
    /// Fetches from the site made, and when the next may be: a wait that grows after a
    /// failure (review RA4's S7).
    tries: u32,
    next_try: f64,
    /// The site has no music (404), or every try failed: no more fetches this visit.
    given_up: bool,
    /// The first frame in a zone has come: the session's files are in, and the site may be
    /// asked (WEB.md 4.2; set and cleared by `Music::frame` and `Music::quiet`).
    pub in_zone: bool,
    wanted: bool,
    orders: Vec<Order>,
    graph: Option<Graph>,
}

/// How many times the site is asked, the waits between doubling from two seconds.
const TRIES: u32 = 6;

impl WebMusic {
    /// Where the page's assets are; the music on or off (MUSIC.md 10.2: no fetch while off).
    pub fn start(&mut self, assets: &str) {
        self.assets = assets.to_string();
    }

    pub fn want(&mut self, on: bool) {
        self.wanted = on;
    }

    pub fn apply(&mut self, o: Order) {
        match &mut self.graph {
            Some(g) => {
                g.conductor.now = g.conductor.pos;
                g.conductor.apply(o);
            }
            // (A sting before the music could sound is a moment gone.)
            None if !matches!(o, Order::Sting(_)) => self.orders.push(o),
            None => {}
        }
    }

    /// The frame: the bank and the streams asked for once there is a context (the browser's
    /// cache first, the site only from the first frame in a zone, again after a failure), the
    /// graph made once both are there, and the blocks read up to the margin ahead of the
    /// audio clock.
    pub fn frame(&mut self, audio: &super::web::Audio) {
        let Some((context, master)) = audio.context_master() else {
            return;
        };
        if self.graph.is_none() {
            let now = js_sys::Date::now() / 1000.0;
            let got = self.fetched.borrow_mut().take();
            match got {
                Some(Ok(set)) => {
                    self.asking = false;
                    self.graph = Graph::new(context.clone(), master, set, &mut self.orders)
                }
                Some(Err(e)) => {
                    self.asking = false;
                    if e.contains("not on this site") || self.tries >= TRIES {
                        log::info!("music: none ({e})");
                        self.given_up = true;
                    } else if self.tries > 0 {
                        let wait = f64::from(1u32 << self.tries.min(6));
                        log::info!("music: not yet ({e}); asked again in {wait} s");
                        self.next_try = now + wait;
                    }
                }
                None => {}
            }
            if self.wanted && !self.asking && !self.given_up && self.graph.is_none() {
                if !self.cache_asked {
                    self.cache_asked = true;
                    self.asking = true;
                    self.fetch(true);
                } else if self.in_zone && now >= self.next_try {
                    self.tries += 1;
                    self.asking = true;
                    self.fetch(false);
                }
            }
        }
        if let Some(g) = &mut self.graph {
            g.run();
        }
    }

    /// The bank and the nine streams, under the build's stamp (review RA4's S6): from the
    /// browser's cache alone (`cache_only`: nothing goes to the network), or from the site.
    fn fetch(&self, cache_only: bool) {
        let (cell, assets) = (self.fetched.clone(), self.assets.clone());
        wasm_bindgen_futures::spawn_local(async move {
            let got = async {
                let get = |url: String| async move {
                    let url = crate::web::stamped(&url);
                    if cache_only {
                        return crate::web::cached_bytes(&url)
                            .await
                            .ok_or_else(|| format!("{url}: not in the browser's cache"));
                    }
                    crate::web::fetch_bytes(&url)
                        .await?
                        .ok_or_else(|| format!("{url}: not on this site"))
                };
                let bank = get(format!("{assets}/music/music.gmb")).await?;
                let mut streams = Vec::with_capacity(STREAMS.len());
                for name in STREAMS {
                    streams.push(get(format!("{assets}/built/music/{name}.gms")).await?);
                }
                Set::read(&bank, &streams)
            }
            .await;
            *cell.borrow_mut() = Some(got);
        });
    }
}

impl Graph {
    /// The bank's notes become the browser's buffers, and then its samples are let go (WEB.md
    /// 4.2): the ledger reads only what was measured of each note.
    fn new(
        context: AudioContext,
        master: &GainNode,
        mut set: Set,
        orders: &mut Vec<Order>,
    ) -> Option<Graph> {
        let mut buffers = Vec::with_capacity(set.bank.notes.len());
        let mut scratch = Vec::new();
        for (i, n) in set.bank.notes.iter().enumerate() {
            let b = context
                .create_buffer(1, n.len as u32, f32::from(n.rate))
                .ok()?;
            scratch.clear();
            scratch.extend(
                set.bank
                    .of(i)
                    .iter()
                    .map(|&s| gm_model::music::bank::sample_value(s)),
            );
            b.copy_to_channel(&scratch, 0).ok()?;
            buffers.push(b);
        }
        set.bank.let_go_samples();
        let set = keep(set);
        let mut buses = Vec::with_capacity(BUSES);
        for _ in 0..BUSES {
            let g = context.create_gain().ok()?;
            g.gain().set_value(0.0);
            g.connect_with_audio_node(master).ok()?;
            buses.push(g);
        }
        let rate = f64::from(context.sample_rate());
        let mut conductor = Conductor::new(rate as u32);
        let ahead = ((context.current_time() + MARGIN) * rate) as i64;
        conductor.pos = (ahead / BLOCK as i64 + 1) * BLOCK as i64;
        conductor.now = conductor.pos;
        for o in orders.drain(..) {
            conductor.apply(o);
        }
        conductor.apply(Order::Set(SetRef(set)));
        log::info!(
            "music: {} notes of the bank in the browser's buffers at {rate} Hz",
            buffers.len()
        );
        Some(Graph {
            context,
            conductor,
            set,
            rate,
            buffers,
            buses,
            last: [0.0; BUSES],
            moving: [false; BUSES],
            voices: (0..VOICES).map(|_| None).collect(),
        })
    }

    fn time(&self, sample: i64) -> f64 {
        sample as f64 / self.rate
    }

    fn run(&mut self) {
        let until = ((self.context.current_time() + MARGIN) * self.rate) as i64;
        // What should have begun before the audio clock's present is over (a page that slept,
        // a frame that came late): not started all at once now (review RA4's M1).
        self.conductor.late_before = until - (MARGIN * self.rate) as i64;
        // (A page that slept: its blocks are read from where the clock is, not caught up.)
        if until - self.conductor.pos > 64 * BLOCK as i64 {
            let gap = until - self.conductor.pos;
            self.conductor.pos += gap / BLOCK as i64 * BLOCK as i64;
        }
        while self.conductor.pos < until {
            self.block();
        }
    }

    fn block(&mut self) {
        let (pos, end) = (self.conductor.pos, self.conductor.pos + BLOCK as i64);
        let (free, let_go) = self.conductor.step();
        let t = self.time(pos);
        for slot in self.voices.iter_mut() {
            let Some(v) = slot else { continue };
            if free & (1 << v.bus) != 0 {
                let _ = AudioScheduledSourceNode::stop_with_when(&v.source, t);
                *slot = None;
            } else if let_go & (1 << v.bus) != 0
                && let Some(h) = v.spec.hold
                && pos < v.start + h as i64
            {
                let n = v.spec.release as f64;
                let _ = v
                    .gain
                    .gain()
                    .set_target_at_time(0.0, t, n / 6.9078 / self.rate);
                let _ = AudioScheduledSourceNode::stop_with_when(&v.source, t + n / self.rate);
                v.spec.hold = Some((pos - v.start).max(0) as u64);
                v.end = pos + v.spec.release as i64;
            }
        }
        for bus in 0..BUSES {
            let (a, b) = (
                self.conductor.gain(bus as u8, pos),
                self.conductor.gain(bus as u8, end),
            );
            let p = self.buses[bus].gain();
            if a != self.last[bus] || (!self.moving[bus] && a != b) {
                let _ = p.set_value_at_time(a, t);
            }
            if a != b {
                let _ = p.linear_ramp_to_value_at_time(b, self.time(end));
            }
            self.last[bus] = b;
            self.moving[bus] = a != b;
        }
        while let Some(mut w) = self.conductor.waits.pop_due(end - 1) {
            // (One that waited through a sleep: over, or held on from here.)
            if self.conductor.in_time(&mut w.spec) {
                self.voice(w, pos);
            }
        }
        self.conductor.end_block();
    }

    /// A voice's present level at sample `at`, as the native pool reckons it (MUSIC.md 6.3).
    fn level(&self, v: &Voice, at: i64) -> f32 {
        let note = &self.set.bank.notes[v.spec.note];
        let age = (at - v.start).max(0);
        let env = match v.spec.hold {
            Some(h) if age > h as i64 => {
                exp(-6.9078 * (age - h as i64) as f64 / v.spec.release as f64) as f32
            }
            _ => 1.0,
        };
        let part = if note.looped.is_some() {
            note.loop_level
        } else {
            let cursor = age as f64 * v.spec.step;
            note.parts[((cursor * PARTS as f64 / note.len as f64) as usize).min(PARTS - 1)]
        };
        (v.spec.left + v.spec.right) * env * part
    }

    fn voice(&mut self, w: Waiting, pos: i64) {
        let spec = w.spec;
        let at = spec.start.max(pos);
        count_note();
        // A free voice of the ledger, else the quietest not begun in this block.
        let block = self.conductor.block;
        let free = self
            .voices
            .iter()
            .position(|v| v.as_ref().is_none_or(|v| v.end <= at));
        let i = match free {
            Some(i) => i,
            None => {
                let quietest = (0..self.voices.len())
                    .filter(|&i| self.voices[i].as_ref().is_some_and(|v| v.block != block))
                    .min_by(|&a, &b| {
                        let la = self.level(self.voices[a].as_ref().expect("a voice"), at);
                        let lb = self.level(self.voices[b].as_ref().expect("a voice"), at);
                        la.total_cmp(&lb)
                    });
                let Some(i) = quietest else {
                    HEARD
                        .dropped
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    return;
                };
                HEARD
                    .taken
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if let Some(old) = self.voices[i].take() {
                    // Its last output dies away in half a millisecond, as the mixer's does.
                    let t = self.time(at);
                    let _ = old.gain.gain().set_target_at_time(0.0, t, 0.0005);
                    let _ = AudioScheduledSourceNode::stop_with_when(&old.source, t + 0.005);
                }
                i
            }
        };
        let Some(v) = self.start(w, at, block) else {
            return;
        };
        self.voices[i] = Some(v);
        let sounding = self.voices.iter().flatten().filter(|v| v.end > at).count() as u32;
        HEARD
            .most
            .fetch_max(sounding, std::sync::atomic::Ordering::Relaxed);
    }

    /// The nodes of a voice, started at sample `at` by the audio clock.
    fn start(&self, w: Waiting, at: i64, block: u64) -> Option<Voice> {
        let spec = w.spec;
        let note = &self.set.bank.notes[spec.note];
        let c = &self.context;
        let source = c.create_buffer_source().ok()?;
        source.set_buffer(Some(&self.buffers[spec.note]));
        source.playback_rate().set_value(spec.ratio as f32);
        if let (Some((a, b)), Kind::Held) = (note.looped, spec.kind) {
            source.set_loop(true);
            source.set_loop_start(f64::from(a) / f64::from(note.rate));
            source.set_loop_end(f64::from(b) / f64::from(note.rate));
        }
        let gain = c.create_gain().ok()?;
        let loud = (spec.left * spec.left + spec.right * spec.right).sqrt();
        gain.gain().set_value(loud);
        let panner = c.create_stereo_panner().ok()?;
        panner.pan().set_value(f32::from(w.pan) / 64.0);
        source.connect_with_audio_node(&gain).ok()?;
        gain.connect_with_audio_node(&panner).ok()?;
        panner
            .connect_with_audio_node(&self.buses[usize::from(w.bus)])
            .ok()?;
        // Where it begins in its note: a voice started late (the holy layer's catch-up, a page
        // that slept) plays from its first sample all the same, as natively.
        let t = self.time(at);
        AudioScheduledSourceNode::start_with_when(&source, t).ok()?;
        let rings = ((note.len - 1) as f64 / spec.step).ceil() as i64;
        let end = match spec.hold {
            Some(h) => {
                let let_go = self.time(at + h as i64);
                let n = spec.release as f64;
                let _ = gain
                    .gain()
                    .set_target_at_time(0.0, let_go, n / 6.9078 / self.rate);
                let stop = h as i64 + spec.release as i64;
                let _ = AudioScheduledSourceNode::stop_with_when(&source, self.time(at + stop));
                if note.looped.is_some() {
                    at + stop
                } else {
                    at + stop.min(rings)
                }
            }
            None => at + rings,
        };
        // Its nodes let go of each other when it has ended (the closure frees itself).
        let (g, p) = (gain.clone(), panner.clone());
        let ended = Closure::once_into_js(move || {
            let _ = g.disconnect();
            let _ = p.disconnect();
        });
        AudioScheduledSourceNode::set_onended(&source, Some(ended.unchecked_ref()));
        Some(Voice {
            source,
            gain,
            bus: w.bus,
            start: at,
            end,
            block,
            spec,
        })
    }
}

fn count_note() {
    HEARD
        .notes
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}
