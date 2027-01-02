//! Sound (SOUND.md): patches synthesized at start, cues inferred from what the client
//! draws, an ability's beats played as its sound set says (SOUND.md 2.1), a mixer of our own
//! on the native device, the browser's own nodes in the browser.

pub mod air;
#[cfg(target_arch = "wasm32")]
pub mod air_web;
pub mod cues;
#[cfg(not(target_arch = "wasm32"))]
pub mod device;
#[cfg(test)]
mod fight;
#[cfg(test)]
mod kit;
#[cfg(test)]
mod loudness;
pub mod mixer;
pub mod music;
#[cfg(target_arch = "wasm32")]
pub mod music_web;
#[cfg(test)]
mod ra3;
pub mod samples;
#[cfg(target_arch = "wasm32")]
pub mod samples_web;
pub mod sets;
#[cfg(test)]
mod soldier;
pub mod synth;
#[cfg(test)]
mod t5;
#[cfg(target_arch = "wasm32")]
pub mod web;

use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::Ordering;

use glam::Vec3;

use cues::{Heard, OwnNow, Sample, Scene};
use gm_core::sim::Action;
use mixer::{Command, Queue};
use synth::{CUES, Cue};

/// Nothing is heard from further than this (units).
pub const HEARING: f32 = 2048.0;
/// The distance at which a cue is at half its gain.
pub const REFERENCE: f32 = 256.0;

/// Where the cues are heard from: the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub pos: Vec3,
    /// Radians, the camera's yaw (forward is `(cos, sin, 0)`).
    pub yaw: f32,
}

/// Gain and pan of a cue at `at` for a listener (SOUND.md 3.1): `(left, right)`, or
/// nothing when it is too far to hear.
#[cfg(test)]
pub fn ears(listener: Listener, at: Option<Vec3>) -> Option<(f32, f32)> {
    ears_within(listener, at, (REFERENCE, HEARING))
}

/// `ears` for a cue of a reach of its own (SOUND.md 2.1's `reach`): at half its gain `half`
/// units away, heard to `far`.
pub fn ears_within(
    listener: Listener,
    at: Option<Vec3>,
    (half, far): (f32, f32),
) -> Option<(f32, f32)> {
    let Some(at) = at else {
        return Some((1.0, 1.0));
    };
    let to = at - listener.pos;
    let d = to.length();
    if d >= far {
        return None;
    }
    let gain = 1.0 / (1.0 + d / half);
    // Constant power between the ears from the direction's side of the listener's
    // forward; something at the listener itself is in the middle.
    let right = Vec3::new(listener.yaw.sin(), -listener.yaw.cos(), 0.0);
    let flat = to.truncate().length();
    let pan = if flat > 1.0 {
        (to.dot(right) / flat).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
    Some((gain * angle.cos(), gain * angle.sin()))
}

/// What `Sound::feed` does, without a device: every new sample of every entity, in tick
/// order, up to the render tick, read into the scene, and the removal of what the render
/// tick has passed. A sample is read once the render tick has reached its tick, as the
/// picture takes it (FEEL.md 3.1). Returns the entities first seen, by kind.
pub(crate) fn read_tracks(
    scene: &mut Scene,
    tracks: &std::collections::BTreeMap<u32, gm_net::client::Track>,
    (render_tick, newest): (u32, u32),
    hits_world: &dyn Fn(Vec3, Vec3) -> bool,
) -> [u32; 3] {
    use gm_net::quant::{dequantize_pos3, wire_to_pitch, wire_to_yaw};
    use gm_net::snapshot::{SpawnInfo, flags};
    let mut saw = [0; 3];
    for (&id, track) in tracks {
        if track.removed_at.is_some_and(|at| render_tick >= at) {
            // (Idempotent: an entity already let go of is not known.)
            scene.removed(id, hits_world);
            continue;
        }
        for &(tick, ref e) in &track.samples {
            // An area is drawn from the snapshot that brings it (`ClientState::others_at`
            // shows an entity from its first sample on, before the render tick reaches it),
            // so its first sample is heard as it comes, on the frame its ring is drawn
            // (review T5; FEEL.md 9's open item 2: it was a render delay after, 4 frames in
            // the tester's fight). Its other samples wait for the render tick, as all do.
            let early = tick > render_tick;
            let arrived = gm_core::sim::tick_delta(tick, newest) <= 0;
            if early && !(arrived && matches!(e.spawn, SpawnInfo::Area { .. }) && !scene.knows(id))
            {
                break;
            }
            let (kind, owner, harmful, shot, def, radius) = match e.spawn {
                SpawnInfo::Player { .. } => (cues::Kind::Body, 0, false, 0, 0, 0),
                SpawnInfo::Projectile {
                    owner,
                    input_tick,
                    def,
                    ..
                } => (cues::Kind::Projectile, owner, true, input_tick, def, 0),
                SpawnInfo::Area {
                    owner,
                    harmful,
                    def,
                    radius,
                    ..
                } => (cues::Kind::Area, owner, harmful, 0, def, radius),
            };
            // What its maker acted by its first tick, from the maker's own track.
            let acted = match kind {
                cues::Kind::Body => 0,
                _ => tracks.get(&owner).map_or(0, |t| {
                    t.samples
                        .iter()
                        .take_while(|(at, _)| gm_core::sim::tick_delta(*at, tick) <= 0)
                        .filter(|(_, m)| m.acting != 0)
                        .last()
                        .map_or(0, |(_, m)| m.acting)
                }),
            };
            let sample = Sample {
                id,
                kind,
                tick,
                pos: Vec3::from(dequantize_pos3(e.pos)),
                anim: e.anim,
                on_ground: e.flags & flags::ON_GROUND != 0,
                owner,
                harmful,
                dir: if kind == cues::Kind::Projectile {
                    gm_core::sim::view_dir(wire_to_yaw(e.yaw), wire_to_pitch(e.pitch))
                } else {
                    Vec3::ZERO
                },
                shot,
                acting: e.acting,
                def,
                status: e.status,
                radius: radius as f32,
                acted,
            };
            let first = if early {
                scene.arrived(sample)
            } else {
                scene.sample(sample)
            };
            if first {
                saw[e.spawn.kind() as usize] += 1;
            }
            if early {
                break;
            }
        }
    }
    // A track dropped before its removal was read (the tracks are pruned by the same
    // clock): the entity is gone all the same.
    let dropped: Vec<u32> = scene
        .known()
        .filter(|id| !tracks.contains_key(id))
        .collect();
    for id in dropped {
        scene.removed(id, hits_world);
    }
    saw
}

/// The master at full volume, before the soft clip (review T5's ceiling, SOUND.md 7): with a
/// death and the own hurt at `cues::LOUDEST_GAIN`'s 0.7 and today's `cast` and `burst` at 0.8
/// and 0.7 (the verbs' sets), the tester's six fights of sixteen at full gain read no
/// momentary loudness over -12.2 LUFS and no true peak over -1.5 dBTP, and the gate's own
/// fight -12.5 and -1.3. A dump renders at it (what the gate measures).
pub const FULL: f32 = 0.8;

/// What the client plays through.
#[cfg(not(target_arch = "wasm32"))]
enum Out {
    Device(device::Device),
    Dump(Box<device::Dump>),
    None,
}

/// Counts of what was started, in `Cue`'s order, for the report.
pub struct Counts(pub [u32; CUES]);

// (Written out: an array's `Default` stops at 32, and there are more patches.)
impl Default for Counts {
    fn default() -> Counts {
        Counts([0; CUES])
    }
}

impl Counts {
    pub fn total(&self) -> u32 {
        self.0.iter().sum()
    }

    pub fn of(&self, cue: Cue) -> u32 {
        self.0[cue as usize]
    }
}

/// The sound of the game: one of these in the app.
pub struct Sound {
    scene: Scene,
    queue: Queue,
    /// The music (MUSIC.md): what the client knows of it, told to its player.
    pub music: music::Music,
    /// The recorded sounds (SOUND.md 2.3).
    recorded: samples::Recorded,
    #[cfg(not(target_arch = "wasm32"))]
    out: Out,
    #[cfg(target_arch = "wasm32")]
    web: web::Audio,
    pub counts: Counts,
    /// What was started by beat (a line's or a layer's, `gm_model::sound::Beat`'s order):
    /// what a set chooses the patch of, counted as the events they are (review RA1, M3).
    pub beats: [u32; gm_model::sound::BEATS],
    /// What was started of a bolt or an area made or let go (its line, by the rules that
    /// make them: `bolt-made`, `area-made`, `own-shot`, `own-area`; not its flight): the
    /// gate's "bolts and areas heard let go" (review RA3's edge of RA1's M3: `b_release`
    /// counts a dash's `release` too). Native: the rule is the trace's.
    #[cfg(not(target_arch = "wasm32"))]
    pub let_go: u32,
    /// Cues that could not be started (no device, or the browser not yet allowed).
    pub dropped: u32,
    started: u32,
    /// The screen's sounds started since the last frame's end (`play`): the frame's cap
    /// holds them too.
    screen_started: usize,
    volume: u8,
    muted: bool,
    /// The air of the place (SOUND.md 3.3: `air.rs`).
    pub air: air::Air,
    /// The hash of every patch rendered, for the report (SOUND.md 2: both builds alike).
    patches_hash: u64,
    /// A dump renders the cues at full gain, and with them the music wherever a place
    /// names a piece (unless the settings say `no_music`) and the air only under
    /// `GM_DUMP_AIR`: the gate's has the cues alone, which is what it measures (SOUND.md 7).
    dumping: bool,
    /// Entities first seen, by kind (bodies, projectiles, areas): what there was to hear.
    saw: [u32; 3],
    /// The trace of every voice started (`--sound-trace FILE`, CLIENT.md 9.1).
    #[cfg(not(target_arch = "wasm32"))]
    trace: Option<std::io::BufWriter<std::fs::File>>,
    /// The frame being made (the frames presented before it) and when it began (seconds
    /// since the start); and where in the dump that frame's sound begins.
    #[cfg(not(target_arch = "wasm32"))]
    frame: (u64, f64),
    #[cfg(not(target_arch = "wasm32"))]
    block: Option<(u64, u64)>,
}

impl Sound {
    /// Synthesize the patches and open the output. `dump`: natively, render into this
    /// WAV from the frame clock instead of a device. The patches are hashed as rendered, in
    /// floats (both builds alike); the native mixer holds them in 16 bits, and the floats
    /// are let go; the browser keeps them as floats, its own audio buffers (SOUND.md 2).
    pub fn new(volume: u8, muted: bool, dump: Option<std::path::PathBuf>) -> Sound {
        let rendered = synth::render_all();
        let patches_hash = synth::fingerprint_all(&rendered);
        #[cfg(not(target_arch = "wasm32"))]
        let patches = Arc::new(mixer::hold_all(&rendered));
        #[cfg(not(target_arch = "wasm32"))]
        drop(rendered);
        let dumping = dump.is_some();
        let queue = Queue::default();
        #[cfg(not(target_arch = "wasm32"))]
        let out = match dump {
            Some(path) => Out::Dump(Box::new(device::Dump::new(
                patches.clone(),
                queue.clone(),
                path,
            ))),
            None => match device::Device::open(patches.clone(), queue.clone()) {
                Some(d) => Out::Device(d),
                None => {
                    log::info!("sound: no device; the game plays silently");
                    Out::None
                }
            },
        };
        #[cfg(target_arch = "wasm32")]
        let _ = dump;
        let mut sound = Sound {
            scene: Scene::new(1.0 / 64.0),
            music: music::Music::new(queue.clone()),
            recorded: Default::default(),
            queue,
            #[cfg(not(target_arch = "wasm32"))]
            out,
            #[cfg(target_arch = "wasm32")]
            web: web::Audio::new(Arc::new(rendered)),
            counts: Counts::default(),
            beats: [0; gm_model::sound::BEATS],
            #[cfg(not(target_arch = "wasm32"))]
            let_go: 0,
            dropped: 0,
            started: 0,
            screen_started: 0,
            volume,
            muted,
            // (A dump is of the cues: the gate reads silence between them. `GM_DUMP_AIR=1`
            // keeps the air in it, for the ear: SOUND.md 7.)
            air: air::Air::new(dumping && std::env::var_os("GM_DUMP_AIR").is_none()),
            patches_hash,
            dumping,
            saw: [0; 3],
            #[cfg(not(target_arch = "wasm32"))]
            trace: None,
            #[cfg(not(target_arch = "wasm32"))]
            frame: (0, 0.0),
            #[cfg(not(target_arch = "wasm32"))]
            block: None,
        };
        sound.send_master();
        sound
    }

    fn master(&self) -> f32 {
        if self.dumping {
            FULL
        } else if self.muted {
            0.0
        } else {
            let v = self.volume.min(100) as f32 / 100.0;
            FULL * v * v
        }
    }

    /// The samples' clock: seconds a tick of the zone played. (The sound sets stay.)
    pub fn set_rate(&mut self, dt: f32) {
        let book = std::mem::take(&mut self.scene.book);
        self.scene = Scene::new(dt);
        self.scene.book = book;
    }

    /// The sound sets for the zone's pack (SOUND.md 2.1): the bundle's, each of the pack's
    /// abilities resolved to its row's set by its key. Called when the pack comes.
    pub fn know(
        &mut self,
        manifest: Option<&gm_model::manifest::Manifest>,
        pack: Option<&gm_core::build::ContentPack>,
    ) {
        self.scene.book = sets::Book::new(manifest, pack);
        if let Some(table) = self.recorded.table() {
            self.scene.book.record(table);
        }
    }

    /// Where the recorded sounds are (SOUND.md 2.3): natively read and decoded on a thread of
    /// their own from now on, and for a dump here, so that a run's file is the same whatever
    /// the machine's load; in a browser fetched behind a session's first files.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn samples_from(&mut self, assets: std::path::PathBuf) {
        self.recorded.wanted = true;
        if !self.dumping {
            samples::fetch(assets);
        } else if let Err(e) = samples::load(&assets) {
            log::warn!("recorded sounds: none, the patches play ({e})");
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn samples_from(&mut self, assets: &str) {
        self.recorded.web.start(assets);
    }

    /// The recorded sounds told of, on the first frame that finds every take decoded.
    fn samples_come(&mut self) {
        if self.recorded.table().is_some() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let come = samples::bank().filter(|_| self.recorded.wanted).map(|b| {
            self.queue.send(Command::Bank(samples::BankRef(b)));
            b.table.clone()
        });
        #[cfg(target_arch = "wasm32")]
        let come = self.web.context_master().and_then(|(context, _)| {
            let (recorded, zone) = (&mut self.recorded.web, self.music.web.in_zone);
            recorded.frame(context, zone)
        });
        #[cfg(target_arch = "wasm32")]
        let come = come.map(|(table, takes)| {
            self.web.takes = takes;
            table
        });
        if let Some(table) = come {
            self.scene.book.record(&table);
            self.recorded.come(table);
        }
    }

    /// The own kit, by the pack's ids of its slots (cheap when it has not changed): what its
    /// predicted actions are heard by.
    pub fn kit(&mut self, kit: &gm_core::build::Kit) {
        self.scene.book.kit(kit);
    }

    fn send_master(&mut self) {
        let m = self.master();
        self.send(Command::Master(m));
    }

    pub fn set_volume(&mut self, volume: u8, muted: bool) {
        self.volume = volume;
        self.muted = muted;
        self.send_master();
    }

    /// The air's own volume, 0 to 100, under the master (SOUND.md 3.2's `ambience`). A dump
    /// that keeps the air has it at this volume, as it has the music at the music's.
    pub fn set_ambience(&mut self, ambience: u8) {
        self.air.set_volume(ambience);
    }

    fn send(&mut self, c: Command) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.queue.send(c);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = &self.queue;
            if !self.web.apply(c) {
                self.dropped += 1;
            }
        }
    }

    /// Start a cue at a place, as the listener hears it, at its line's pitch and gain.
    fn start(&mut self, listener: Listener, heard: Heard) {
        let Some((left, right)) = ears_within(listener, heard.at, heard.reach) else {
            return;
        };
        let (left, right) = if heard.gain == 1.0 {
            (left, right)
        } else {
            (left * heard.gain, right * heard.gain)
        };
        self.started = self.started.wrapping_add(1);
        let take = heard
            .recorded
            .and_then(|sound| self.recorded.take(sound, self.started));
        if take.is_none() {
            self.counts.0[heard.cue as usize] += 1;
        }
        // (A layer is its line's beat, not another event.)
        if let Some(n) = self
            .beats
            .get_mut(heard.beat as usize)
            .filter(|_| !heard.layer)
        {
            *n += 1;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !heard.layer
            && heard.beat != gm_model::sound::Beat::Travel as u8
            && matches!(
                heard.rule,
                cues::Rule::BoltMade
                    | cues::Rule::AreaMade
                    | cues::Rule::OwnShot
                    | cues::Rule::OwnArea
            )
        {
            self.let_go += 1;
        }
        // (The native mixer plays a step of 0.25 to 4 and the browser what it is given: a
        // set's charge over a cast of a tick or two is the same step in both.)
        // (A line spread by the body alone takes its body's one step: `vary_by = "body"`.)
        let count = if heard.by_body { 0 } else { self.started };
        let pitch = if heard.vary > 0.0 {
            heard.pitch * cues::spread(heard.key, count, heard.vary)
        } else {
            heard.pitch
        }
        .clamp(0.25, 4.0);
        let id = heard.voice;
        self.send(match take {
            Some(take) => Command::Take {
                take,
                left,
                right,
                pitch,
                id,
            },
            None => Command::Cue {
                cue: heard.cue,
                left,
                right,
                pitch,
                id,
            },
        });
        #[cfg(not(target_arch = "wasm32"))]
        self.traced(&heard, take, left, right, pitch);
    }

    /// Every new sample of every entity, in tick order, up to the render tick, and the
    /// removal of what the render tick has passed (SOUND.md 3); an area's first as it comes,
    /// its tick no later than the newest snapshot's (`newest`), on the frame it is drawn;
    /// the scene itself knows which samples it has read. `hits_world`: whether a segment
    /// hits the map.
    pub fn feed(
        &mut self,
        tracks: &std::collections::BTreeMap<u32, gm_net::client::Track>,
        (render_tick, newest): (u32, u32),
        hits_world: &dyn Fn(Vec3, Vec3) -> bool,
    ) {
        let saw = read_tracks(&mut self.scene, tracks, (render_tick, newest), hits_world);
        for (all, new) in self.saw.iter_mut().zip(saw) {
            *all += new;
        }
    }

    /// The own body this frame (SOUND.md 3): what the zone said of it since the last
    /// frame (each word with its tick), and what it did itself (each action with the
    /// predicted tick it was done on).
    pub fn own(&mut self, now: f32, o: OwnNow, anims: &[(u32, u8)], actions: &[(u32, Action)]) {
        self.scene.own(now, o, anims, actions);
    }

    /// The zone put the own body somewhere (`Scene::placed`).
    pub fn placed(&mut self) {
        self.scene.placed();
    }

    /// The own body's scripts begun and stopped this frame, each with its predicted tick
    /// (`App::predict`): a cast's first tick, a cast cut (`Scene::own_casts`).
    pub fn own_casts(&mut self, events: &[(u32, cues::OwnCast)]) {
        self.scene.own_casts(events);
    }

    /// The own body's statuses this frame, as its prediction has them (`Scene::own_status`).
    pub fn own_status(&mut self, mask: u32) {
        self.scene.own_status(mask);
    }

    /// The own body's prediction this frame: its tick, and the ability of the script it
    /// runs. Its blows are heard when that tick reaches their strike (`Scene::predicted`).
    pub fn predicted(&mut self, tick: u32, script: Option<u8>) {
        self.scene.predicted(tick, script);
    }

    /// The own body's hands this frame: its block raised, its reload running, the newest of
    /// its ticks the zone has run (`Scene::own_hands`).
    pub fn own_hands(&mut self, guarding: bool, reloading: bool, acked: u32) {
        self.scene.own_hands(guarding, reloading, acked);
    }

    /// What each body's off hand holds, by its look (`Scene::off_hands`).
    pub fn off_hands<'a>(&mut self, hands: impl Iterator<Item = (u32, Option<&'a str>)>) {
        self.scene.off_hands(hands);
    }

    /// A blow the zone told of, shown this frame (FEEL.md 3.5): `Scene::struck`.
    pub fn struck(&mut self, s: cues::Struck) {
        self.scene.struck(s);
    }

    /// An own bolt's drawn flight ended on the world or a body this frame (FEEL.md 3.4):
    /// where, and the client tick that let it go, as `fx::Effects::fly` hands them:
    /// `Scene::landed`.
    pub fn landed(&mut self, end: (Vec3, u32)) {
        self.scene.landed(end);
    }

    /// The end of a frame: the cues read this frame start, as the listener hears them,
    /// and what renders by the frame clock advances.
    pub fn end_frame(&mut self, frame_dt: f32, listener: Listener) {
        self.frame_ends(frame_dt, Some(listener));
    }

    /// The end of a frame with no body in the zone (a join's frames, a travel's, the front
    /// screens'): the screens' cues, the music and a dump's clock go on, and the air has no
    /// ear, so it sounds nothing (SOUND.md 3.3: a listener at the map's origin heard what
    /// stands about the origin, the town's anvil through the screens; review RV3's F4).
    pub fn end_frame_out(&mut self, frame_dt: f32) {
        self.frame_ends(frame_dt, None);
    }

    fn frame_ends(&mut self, frame_dt: f32, ear: Option<Listener>) {
        let listener = ear.unwrap_or(Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        });
        self.samples_come();
        self.scene.advance(frame_dt);
        // The cap of a frame holds the screen's sounds that started in it too (review T5: a
        // click made a ninth).
        let room = cues::CUES_PER_FRAME.saturating_sub(self.screen_started);
        self.screen_started = 0;
        let heard = self.scene.take_within(listener.pos, room);
        #[cfg(not(target_arch = "wasm32"))]
        for h in std::mem::take(&mut self.scene.cut) {
            self.traced_cut(&h);
        }
        for h in heard {
            self.start(listener, h);
        }
        // After the starts: a voice begun and stopped in one frame (a cast of a tick) is
        // started, then faded.
        for (voice, cue) in self.scene.stops() {
            self.send(Command::Stop { id: voice });
            #[cfg(not(target_arch = "wasm32"))]
            self.traced_stop(voice, cue);
            #[cfg(target_arch = "wasm32")]
            let _ = cue;
        }
        air::run(self, frame_dt, ear);
        #[cfg(not(target_arch = "wasm32"))]
        if let Out::Dump(d) = &mut self.out {
            self.block = Some((self.frame.0, d.meter.frames.load(Ordering::Relaxed)));
            d.advance(frame_dt);
            if let Some(t) = &mut self.trace {
                music::traced(d.music_log(), t, self.frame, synth::RATE);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(t) = &mut self.trace {
            use std::io::Write;
            let _ = t.flush();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = frame_dt;
            self.web.frame();
            self.music.web.frame(&self.web);
        }
    }

    /// A cue at the listener (a click, a line arriving, a chime).
    pub fn play(&mut self, cue: Cue) {
        self.screen_started += 1;
        let here = Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        self.start(
            here,
            Heard {
                cue,
                recorded: None,
                at: None,
                key: 0,
                pitch: 1.0,
                vary: 0.0,
                gain: 1.0,
                group: 0,
                most: 0,
                layer: false,
                voice: 0,
                beat: cues::NO_BEAT,
                after: 0.0,
                reach: (REFERENCE, HEARING),
                by_body: false,
                named: false,
                #[cfg(not(target_arch = "wasm32"))]
                rule: cues::Rule::Screen,
            },
        );
    }

    /// The air of a map (SOUND.md 3.3), by its name until a map says it itself.
    pub fn air(&mut self, map: &str) {
        self.air.by_name(map);
    }

    /// The air as a land's zone names it (its `gm_ambience`, WORLD.md 2.4), read as a map's
    /// worldspawn's word is (SOUND.md 3.3): a kind, `none`, or kinds with commas, each whole.
    /// `wind`, `murmur` and `drone`, the three loops' names until 2026-12-25, are the kinds of
    /// those names. Only the kinds change: the things and the boxes placed stay.
    pub fn air_named(&mut self, names: &str) {
        self.air.named(names);
    }

    /// A zone left: every voice stops, the air fades, nothing is read from the next
    /// frame.
    pub fn quiet(&mut self) {
        self.scene.clear();
        self.music.quiet();
        self.air.quiet();
        self.send(Command::Quiet);
        // (The trace says so: a voice sent before it and not yet rendered never sounds.)
        #[cfg(not(target_arch = "wasm32"))]
        self.traced_quiet();
    }

    /// Microseconds per 512 output frames (mean, max) of what rendered, when something
    /// did.
    pub fn block_us(&self) -> Option<(f64, u64)> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match &self.out {
                Out::Device(d) => Some(d.meter.per_512()),
                Out::Dump(d) => Some(d.meter.per_512()),
                Out::None => None,
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    /// One line for the log and the gates: what was started, by kind, and what it cost.
    pub fn report(&self) -> String {
        let mut line = format!(
            "sound: cues={} takes={} dropped={} steps={} swings={} hits={} staggers={} parries={} casts={} launches={} impacts={} bursts={} hurts={} deaths={} lands={} dashes={} clicks={} blips={} chimes={} patches=0x{:016x}",
            self.counts.total() + self.recorded.played,
            self.recorded.played,
            self.dropped,
            self.counts.of(Cue::StepA) + self.counts.of(Cue::StepB),
            self.counts.of(Cue::Swing),
            self.counts.of(Cue::Hit),
            self.counts.of(Cue::Stagger),
            self.counts.of(Cue::Parry),
            self.counts.of(Cue::Cast),
            self.counts.of(Cue::Launch),
            self.counts.of(Cue::Impact),
            self.counts.of(Cue::Burst),
            self.counts.of(Cue::Hurt),
            self.counts.of(Cue::Death),
            self.counts.of(Cue::Land),
            self.counts.of(Cue::Dash),
            self.counts.of(Cue::Click),
            self.counts.of(Cue::Blip),
            self.counts.of(Cue::Chime),
            self.patches_hash,
        );
        for (beat, n) in gm_model::sound::Beat::ALL.iter().zip(self.beats) {
            line.push_str(&format!(" b_{}={n}", beat.name()));
        }
        #[cfg(not(target_arch = "wasm32"))]
        line.push_str(&format!(" let_go={}", self.let_go));
        line.push_str(&format!(
            " saw_bodies={} saw_bolts={} saw_areas={} carried={} capped={}",
            self.saw[0], self.saw[1], self.saw[2], self.scene.carried, self.scene.capped
        ));
        if let Some((mean, max)) = self.block_us() {
            line.push_str(&format!(" block_us_mean={mean:.1} block_us_max={max}"));
        }
        line.push_str(&music::report());
        line.push_str(&air::report());
        #[cfg(not(target_arch = "wasm32"))]
        if let Out::Device(d) = &self.out {
            line.push_str(&format!(
                " device_rate={} device_buffer={}",
                d.rate, d.buffer
            ));
        }
        #[cfg(target_arch = "wasm32")]
        line.push_str(&self.web.report());
        line
    }

    /// The seconds rendered so far, when the run is rendered into a file: the file's clock,
    /// which a stalled frame does not carry along (`Dump::advance`).
    pub fn rendered_secs(&self) -> Option<f32> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Out::Dump(d) = &self.out {
            return Some(d.seconds());
        }
        None
    }

    /// Trace every voice started into this file (`--sound-trace`, CLIENT.md 9.1): a line
    /// each, tabs between: the frame (the frames presented before it), when it began
    /// (seconds since the start), where the voice begins in the dumped WAV (its first
    /// sample, and in seconds: `-` without `--sound-dump`), the rule that made it
    /// (`cues::Rule`), the patch, its pitch and its gain in each ear, whose it is and
    /// its id, and where (`-` at the listener).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn trace_into(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
        writeln!(
            out,
            "frame\trun_s\tsample\twav_s\trule\tpatch\tpitch\tleft\tright\twhose\tid\tx\ty\tz\tvoice"
        )?;
        self.trace = Some(out);
        Ok(())
    }

    /// A frame begins: its number (the frames presented before it) and when, in seconds
    /// since the start, for the trace and a burst's table.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn frame_begins(&mut self, frame: u64, secs: f64) {
        self.frame = (frame, secs);
    }

    /// Where in the dumped WAV the sound of frame `frame` begins (its cues' first sample),
    /// when that frame rendered some.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn frame_sample(&self, frame: u64) -> Option<u64> {
        self.block.filter(|b| b.0 == frame).map(|b| b.1)
    }

    /// A voice started, in the trace. Its first sample is the first the dump renders after
    /// it was sent: the dump takes the queue as it begins to render the frame's time.
    #[cfg(not(target_arch = "wasm32"))]
    fn traced(&mut self, heard: &Heard, take: Option<u16>, left: f32, right: f32, pitch: f32) {
        use std::io::Write;
        let Some(out) = &mut self.trace else { return };
        let (sample, wav) = match &self.out {
            Out::Dump(d) => {
                let s = d.meter.frames.load(Ordering::Relaxed);
                (
                    s.to_string(),
                    format!("{:.6}", s as f64 / synth::RATE as f64),
                )
            }
            _ => ("-".to_string(), "-".to_string()),
        };
        let at = heard.at.map_or_else(
            || "-\t-\t-".to_string(),
            |p| format!("{:.1}\t{:.1}\t{:.1}", p.x, p.y, p.z),
        );
        let voice = match heard.voice {
            0 => "-".to_string(),
            v => v.to_string(),
        };
        // (A take by its sound and its number in the bank, where a patch has its name.)
        let what = match heard.recorded.zip(take) {
            Some((sound, take)) => self.recorded.name(sound, take),
            None => heard.cue.patch().name.to_string(),
        };
        let _ = writeln!(
            out,
            "{}\t{:.4}\t{sample}\t{wav}\t{}\t{what}\t{pitch}\t{left}\t{right}\t{}\t{}\t{at}\t{voice}",
            self.frame.0,
            self.frame.1,
            heard.rule.name(),
            heard.rule.whose(),
            heard.key,
        );
    }

    /// A cue the frame's cap cut, in the trace (review T5: counted nowhere): `cut`, its
    /// patch and pitch, whose it was and where, no gains (it was not started).
    #[cfg(not(target_arch = "wasm32"))]
    fn traced_cut(&mut self, heard: &Heard) {
        use std::io::Write;
        let Some(out) = &mut self.trace else { return };
        let (sample, wav) = match &self.out {
            Out::Dump(d) => {
                let s = d.meter.frames.load(Ordering::Relaxed);
                (
                    s.to_string(),
                    format!("{:.6}", s as f64 / synth::RATE as f64),
                )
            }
            _ => ("-".to_string(), "-".to_string()),
        };
        let at = heard.at.map_or_else(
            || "-\t-\t-".to_string(),
            |p| format!("{:.1}\t{:.1}\t{:.1}", p.x, p.y, p.z),
        );
        let _ = writeln!(
            out,
            "{}\t{:.4}\t{sample}\t{wav}\tcut\t{}\t{}\t-\t-\t{}\t{}\t{at}\t-",
            self.frame.0,
            self.frame.1,
            heard.cue.patch().name,
            heard.pitch,
            heard.rule.whose(),
            heard.key,
        );
    }

    /// A voice stopped, in the trace: `stop`, its patch and its name, at the sample the
    /// fade begins at (SOUND.md 4: `mixer::STOP_SECS`).
    #[cfg(not(target_arch = "wasm32"))]
    fn traced_stop(&mut self, voice: u32, cue: Cue) {
        use std::io::Write;
        let Some(out) = &mut self.trace else { return };
        let (sample, wav) = match &self.out {
            Out::Dump(d) => {
                let s = d.meter.frames.load(Ordering::Relaxed);
                (
                    s.to_string(),
                    format!("{:.6}", s as f64 / synth::RATE as f64),
                )
            }
            _ => ("-".to_string(), "-".to_string()),
        };
        let _ = writeln!(
            out,
            "{}\t{:.4}\t{sample}\t{wav}\tstop\t{}\t-\t-\t-\t-\t-\t-\t-\t-\t{voice}",
            self.frame.0,
            self.frame.1,
            cue.patch().name,
        );
    }

    /// Every voice stopped (a zone entered or left), in the trace: `quiet`.
    #[cfg(not(target_arch = "wasm32"))]
    fn traced_quiet(&mut self) {
        use std::io::Write;
        // (Its place in the WAV in seconds too, as a voice's: report T3, 1.5.)
        let (sample, wav) = match &self.out {
            Out::Dump(d) => {
                let s = d.meter.frames.load(Ordering::Relaxed);
                (
                    s.to_string(),
                    format!("{:.6}", s as f64 / synth::RATE as f64),
                )
            }
            _ => ("-".to_string(), "-".to_string()),
        };
        if let Some(out) = &mut self.trace {
            let _ = writeln!(
                out,
                "{}\t{:.4}\t{sample}\t{wav}\tquiet\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-",
                self.frame.0, self.frame.1
            );
        }
    }

    /// The end of the run: a dump is written. Returns what to log.
    pub fn finish(&mut self) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(t) = &mut self.trace {
            use std::io::Write;
            let _ = t.flush();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Out::Dump(d) = &self.out {
            return Some(match d.finish() {
                Ok(secs) => format!("sound dump: {secs:.2} s written"),
                Err(e) => format!("sound dump: not written: {e}"),
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cue_is_louder_near_and_on_its_side() {
        let l = Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        assert_eq!(ears(l, None), Some((1.0, 1.0)));
        let ahead = ears(l, Some(Vec3::new(256.0, 0.0, 0.0))).unwrap();
        assert!(
            (ahead.0 - ahead.1).abs() < 1e-5,
            "{ahead:?}: ahead is in the middle"
        );
        assert!((ahead.0 - 0.5 * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        // Forward is +x at yaw 0; the right ear is toward -y.
        let right = ears(l, Some(Vec3::new(0.0, -100.0, 0.0))).unwrap();
        assert!(right.1 > right.0 * 10.0, "{right:?}");
        let left = ears(l, Some(Vec3::new(0.0, 100.0, 0.0))).unwrap();
        assert!(left.0 > left.1 * 10.0, "{left:?}");
        let behind = ears(l, Some(Vec3::new(-100.0, 0.0, 0.0))).unwrap();
        assert!(
            (behind.0 - behind.1).abs() < 1e-5,
            "behind is as loud as ahead"
        );
        let near = ears(l, Some(Vec3::new(10.0, 0.0, 0.0))).unwrap();
        assert!(near.0 > ahead.0);
        assert_eq!(ears(l, Some(Vec3::new(HEARING, 0.0, 0.0))), None);
        assert!(ears(l, Some(Vec3::new(1900.0, 0.0, 0.0))).is_some());
        // Turned around, the sides swap.
        let turned = Listener {
            pos: Vec3::ZERO,
            yaw: std::f32::consts::PI,
        };
        let now_left = ears(turned, Some(Vec3::new(0.0, -100.0, 0.0))).unwrap();
        assert!(now_left.0 > now_left.1 * 10.0, "{now_left:?}");
    }

    /// CLIENT.md 9.1: with `--sound-dump`, the trace says where each voice begins in the WAV,
    /// exactly: from that sample on the file holds the patch at the traced gains, and the
    /// sample before it is silence; through frames of every length, one that renders no
    /// sample at all among them (its cue waits for the next), and cues of the screens and
    /// of the scene.
    #[test]
    fn the_trace_says_the_sample_each_voice_begins_at_in_the_dump() {
        let dir = std::env::temp_dir().join(format!("gm-trace-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (wav, trace) = (dir.join("t.wav"), dir.join("t.tsv"));
        let mut sound = Sound::new(70, true, Some(wav.clone()));
        // (The bundle's sets, as a client has them: the own bolt's end is the verbs' impact.)
        sound.scene.book = sets::Book::shipped(None);
        sound.trace_into(&trace).unwrap();
        let listener = Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        // Frames of 16 ms, 0.1 ms, 400 ms (a quarter of a second rendered), 33 ms and 0.02
        // ms (less than a sample: nothing rendered), over and over; a cue every fortieth.
        let dts = [0.016, 0.0001, 0.4, 0.033, 0.00002];
        let cues = [Cue::Blip, Cue::Click, Cue::Chime, Cue::Blip, Cue::Click];
        let mut n = 0;
        for frame in 0..400u64 {
            sound.frame_begins(frame, frame as f64 / 60.0);
            if frame % 40 == 7 {
                sound.play(cues[n % cues.len()]);
                n += 1;
            }
            if frame == 225 {
                sound.landed((Vec3::new(300.0, 120.0, 0.0), 0));
            }
            sound.end_frame(dts[frame as usize % dts.len()], listener);
        }
        sound.finish().unwrap();
        let bytes = std::fs::read(&wav).unwrap();
        let pcm: Vec<i16> = bytes[44..]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        // (What the mixer holds: the patches in 16 bits, SOUND.md 2.)
        let patches = mixer::hold_all(&synth::render_all());
        let soft = |x: f32| {
            let a = x.abs();
            if a <= 0.7 {
                return x;
            }
            let (knee, clip) = (0.7, mixer::CLIP);
            let over = (a - knee) / (clip - knee);
            (knee + (clip - knee) * over / (1.0 + over)).copysign(x)
        };
        let q = |v: f32| (soft(v).clamp(-1.0, 1.0) * 32767.0) as i16;
        let text = std::fs::read_to_string(&trace).unwrap();
        let lines: Vec<Vec<&str>> = text
            .lines()
            .skip(1)
            .map(|l| l.split('\t').collect())
            .collect();
        assert_eq!(lines.len(), 11, "{text}");
        assert!(
            lines
                .iter()
                .any(|l| l[4] == "own-bolt-end" && l[9] == "own")
        );
        assert!(lines.iter().filter(|l| l[4] == "screen").count() == 10);
        for l in &lines {
            let sample: usize = l[2].parse().unwrap();
            let cue = Cue::ALL.into_iter().find(|c| c.name() == l[5]).unwrap();
            let (pitch, left, right): (f32, f32, f32) = (
                l[6].parse().unwrap(),
                l[7].parse().unwrap(),
                l[8].parse().unwrap(),
            );
            assert_eq!(pitch, 1.0, "{l:?}");
            assert_eq!(pcm[2 * sample - 2], 0, "silence before {l:?}");
            assert_eq!(pcm[2 * sample - 1], 0, "silence before {l:?}");
            let p = &patches[cue as usize];
            for (i, held) in p.iter().enumerate().take(p.len() - 1) {
                let v = mixer::unheld(*held);
                // (At the master a dump renders at: `FULL`.)
                assert_eq!(
                    pcm[2 * (sample + i)],
                    q(v * left * FULL),
                    "{l:?} sample {i}"
                );
                assert_eq!(
                    pcm[2 * (sample + i) + 1],
                    q(v * right * FULL),
                    "{l:?} sample {i}"
                );
            }
            let wav_s: f64 = l[3].parse().unwrap();
            assert!((wav_s - sample as f64 / synth::RATE as f64).abs() < 1e-6);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// SOUND.md 7's ceiling, by hand on a run's dump (`GM_CEILING_WAV=FILE.wav cargo test -p
    /// gm-client -- --ignored the_dump_holds_the_ceiling`; the sound's gate runs it on its
    /// fight): no momentary loudness over -10 LUFS and no true peak over -1 dBTP at full
    /// gain (review T5, the architect's answer 2). Says what it read on the terminal itself.
    #[test]
    #[ignore = "a run's files, by hand"]
    fn the_dump_holds_the_ceiling() {
        let wav = std::env::var("GM_CEILING_WAV").expect("GM_CEILING_WAV=FILE.wav names a dump");
        let bytes = std::fs::read(wav).unwrap();
        let samples: Vec<f32> = bytes[44..]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0)
            .collect();
        let momentary = loudness::loudest_momentary(&samples, synth::RATE).unwrap_or(f64::NAN);
        let peak = loudness::true_peak(&samples);
        let said = format!(
            "ceiling: {:.1} s: loudest momentary {momentary:.2} LUFS, true peak {peak:.2} dBTP\n",
            samples.len() as f64 / 2.0 / synth::RATE as f64
        );
        let _ = std::io::Write::write_all(&mut std::io::stderr(), said.as_bytes());
        assert!(
            momentary <= -10.0,
            "momentary loudness {momentary:.2} LUFS over -10"
        );
        assert!(peak <= -1.0, "true peak {peak:.2} dBTP over -1");
    }

    /// A line of a trace (CLIENT.md 9.1), as a check that renders the trace again takes it.
    #[derive(Debug, PartialEq)]
    enum Traced<'a> {
        /// A cue the mixer started: its patch or its take, pitch, gain in each ear and
        /// voice's name.
        Cue(Played, f32, [f32; 2], u32),
        Stop(u32),
        Quiet,
        /// A line that started nothing in the mixer's voices: a cue the frame's cap cut.
        Nothing,
        /// A line of the music or the air (`music`, `air`, `air-at`): their voices are in
        /// the dump and not the trace's to render again.
        NotACue(&'a str),
    }

    /// What a traced cue played: a patch, or a take of the recorded sounds (`fire_hit#12`).
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Played {
        Patch(Cue),
        Take(u16),
    }

    impl Played {
        /// Its command, as the run sent it.
        fn command(self, pitch: f32, [left, right]: [f32; 2], id: u32) -> Command {
            match self {
                Played::Patch(cue) => Command::Cue {
                    cue,
                    left,
                    right,
                    pitch,
                    id,
                },
                Played::Take(take) => Command::Take {
                    take,
                    left,
                    right,
                    pitch,
                    id,
                },
            }
        }
    }

    /// The repository's recorded sounds, told to a mixer before a trace is rendered by it.
    fn tell_bank(q: &Queue) {
        let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
        let bank = samples::load(std::path::Path::new(assets)).expect("the bank");
        q.send(Command::Bank(samples::BankRef(bank)));
    }

    /// The line's fields read, or the sentence that says what is wrong with it (review
    /// RV3's F5: a `music` line's bank note and an `air-at` line's kinds are no patches,
    /// and both checks by hand panicked on them in an `unwrap`).
    fn traced_line<'a>(f: &[&'a str]) -> Result<Traced<'a>, String> {
        let field = |i: usize| f.get(i).copied().unwrap_or("");
        let number = |i: usize, what: &str| {
            field(i)
                .parse::<f32>()
                .map_err(|_| format!("a `{}` line's {what} is `{}`", field(4), field(i)))
        };
        // (A trace before 2026-12-24 has no `voice` column: no voice of it is stopped.)
        let id = field(14).parse().unwrap_or(0);
        match field(4) {
            "cut" => Ok(Traced::Nothing),
            "quiet" => Ok(Traced::Quiet),
            "stop" => Ok(Traced::Stop(id)),
            rule @ ("music" | "air" | "air-at" | "air-peal") => Ok(Traced::NotACue(rule)),
            rule => {
                let patch = Cue::named(field(5)).map(Played::Patch);
                let take = field(5).split_once('#').and_then(|(_, n)| n.parse().ok());
                let cue = patch
                    .or(take.map(Played::Take))
                    .ok_or_else(|| format!("a `{rule}` line names no patch: `{}`", field(5)))?;
                Ok(Traced::Cue(
                    cue,
                    number(6, "pitch")?,
                    [number(7, "left gain")?, number(8, "right gain")?],
                    id,
                ))
            }
        }
    }

    /// Review RV3's F5: a run with the music or the air in it has lines that are no cues,
    /// and the two checks by hand say so in words. Here the lines are the writers' own: a
    /// cue's, a stop's and a quiet's from a dump's trace, the music's from `music::traced`,
    /// the air's as `air.rs` logs them.
    #[test]
    fn a_trace_s_music_and_air_lines_are_told_from_its_cues() {
        let fields = |line: &str| -> Vec<String> { line.split('\t').map(String::from).collect() };
        let read = |line: &str| {
            let f = fields(line);
            let f: Vec<&str> = f.iter().map(String::as_str).collect();
            traced_line(&f).map(|t| format!("{t:?}"))
        };
        let cue = "7\t0.1\t2205\t0.1\town-step\tstep_a\t1.25\t0.5\t0.25\town\t3\t-\t-\t-\t9";
        assert_eq!(
            read(cue).unwrap(),
            format!(
                "{:?}",
                Traced::Cue(Played::Patch(Cue::StepA), 1.25, [0.5, 0.25], 9)
            )
        );
        // (Another body's footstep: its rule is `step`, a cue like any other.)
        let step =
            "7\t0.1\t2205\t0.1\tstep\tstep_b\t0.9\t0.28\t0.14\tbody\t13\t-598.5\t-66.2\t24.0\t-";
        assert_eq!(
            read(step).unwrap(),
            format!(
                "{:?}",
                Traced::Cue(Played::Patch(Cue::StepB), 0.9, [0.28, 0.14], 0)
            )
        );
        let cut =
            "7\t0.1\t2205\t0.1\tcut\tstep_b\t0.9\t0.28\t0.14\tbody\t13\t-598.5\t-66.2\t24.0\t-";
        assert_eq!(read(cut).unwrap(), "Nothing");
        let stop = "8\t0.2\t4410\t0.2\tstop\tcharge\t-\t-\t-\t-\t-\t-\t-\t-\t9";
        assert_eq!(read(stop).unwrap(), "Stop(9)");
        let quiet = "9\t0.3\t6615\t0.3\tquiet\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-";
        assert_eq!(read(quiet).unwrap(), "Quiet");
        // The music's two kinds of line, as its own writer writes them.
        let mut log = music::Log::default();
        log.say_for_a_test(22_050, music::Said::Began(1));
        log.say_for_a_test(
            22_050,
            music::Said::Voice {
                bus: 0,
                stream: 1,
                note: 0,
                ratio: 1.5,
                left: 0.1,
                right: 0.2,
            },
        );
        let mut written = Vec::new();
        music::traced(&mut log, &mut written, (10, 1.0), synth::RATE);
        let written = String::from_utf8(written).unwrap();
        assert_eq!(written.lines().count(), 2);
        for line in written.lines() {
            assert_eq!(read(line).unwrap(), "NotACue(\"music\")", "{line}");
        }
        // The air's: a one-shot, and where the listener stands.
        let air = "11\t1.1\t24255\t1.1\tair\tanvil\t1\t0.2\t0.1\tforge\t0\t10.0\t20.0\t30.0";
        assert_eq!(read(air).unwrap(), "NotACue(\"air\")");
        let at =
            "12\t1.2\t26460\t1.2\tair-at\tmurmur:1.000,wind:1.000\t0\t-\t-\tair\t5\t1.0\t2.0\t3.0";
        assert_eq!(read(at).unwrap(), "NotACue(\"air-at\")");
        // A bell's peal begun (since 2026-12-27): its patch is one, its numbers are no gains.
        let peal = "13\t1.3\t28665\t1.3\tair-peal\tbell\t3\t2.8\tcoming\tbell\t-\t1.0\t2.0\t3.0";
        assert_eq!(read(peal).unwrap(), "NotACue(\"air-peal\")");
        // A line of a rule nobody knows with a patch nobody has is a sentence, not a panic.
        let odd = "13\t1.3\t28665\t1.3\tnew-rule\tharp_60\t1\t0.2\t0.1";
        assert_eq!(
            read(odd).unwrap_err(),
            "a `new-rule` line names no patch: `harp_60`"
        );
        let bad = "14\t1.4\t30870\t1.4\town-step\tstep_a\tfast\t0.2\t0.1";
        assert_eq!(
            read(bad).unwrap_err(),
            "a `own-step` line's pitch is `fast`"
        );
    }

    /// By hand (review T5's ceiling, the architect's answer 2): a run's trace rendered again
    /// with a policy, and how loud it is (`loudness`): `GM_CEILING=FILE.tsv` and, each
    /// optional, `GM_CEILING_MASTER=0.8` (the master before the soft clip; `FULL`, a dump's,
    /// when not said: a trace from before 2026-12-25 was rendered at 1),
    /// `GM_CEILING_GAIN=rule:patch=0.7,...` (a voice's gains times that), `GM_CEILING_MOST=
    /// patch=N/MS,...` (at most N starts of that patch in MS milliseconds, the later dropped),
    /// `GM_CEILING_REPEATS=1` (a body's same cue at the same place again with nothing of
    /// that body between dropped: the tester's F1, which the client no longer makes),
    /// `GM_CEILING_OUT=FILE.wav` (the rendering kept). Prints the loudest momentary loudness,
    /// the true peak, the samples at or past the soft clip's knee and what was dropped.
    #[test]
    #[ignore = "a run's files, by hand"]
    fn the_fight_s_ceiling_by_hand() {
        let tsv = std::env::var("GM_CEILING").expect("GM_CEILING=FILE.tsv names a run's trace");
        let master: f32 = std::env::var("GM_CEILING_MASTER")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(FULL);
        let list = |key: &str| -> Vec<(String, String)> {
            std::env::var(key)
                .unwrap_or_default()
                .split(',')
                .filter_map(|p| p.split_once('='))
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        let gains: Vec<(String, f32)> = list("GM_CEILING_GAIN")
            .into_iter()
            .map(|(k, v)| (k, v.parse().unwrap()))
            .collect();
        let most: Vec<(String, usize, usize)> = list("GM_CEILING_MOST")
            .into_iter()
            .map(|(k, v)| {
                let (n, ms) = v.split_once('/').unwrap();
                (k, n.parse().unwrap(), ms.parse().unwrap())
            })
            .collect();
        let repeats = std::env::var("GM_CEILING_REPEATS").is_ok();
        let text = std::fs::read_to_string(&tsv).unwrap();
        let rows: Vec<Vec<&str>> = text
            .lines()
            .skip(1)
            .map(|l| l.split('\t').collect())
            .collect();
        let frames = rows
            .iter()
            .filter_map(|f| f[2].parse::<usize>().ok())
            .max()
            .unwrap_or(0)
            + synth::RATE as usize;
        let held = mixer::hold_all(&synth::render_all());
        let mut m = mixer::Mixer::new(Arc::new(held), synth::RATE);
        let q = Queue::default();
        q.send(Command::Master(master));
        tell_bank(&q);
        let mut out = vec![0.0_f32; 2 * frames];
        let mut at = 0;
        let mut started: Vec<(String, usize)> = Vec::new();
        let mut last_of: std::collections::HashMap<String, String> = Default::default();
        let (mut voices, mut dropped_most, mut dropped_repeats, mut not_cues) = (0, 0, 0, 0);
        for f in &rows {
            let Ok(sample) = f[2].parse::<usize>() else {
                continue;
            };
            if sample > at {
                m.render(&q, &mut out[2 * at..2 * sample]);
                at = sample;
            }
            let (cue, pitch, ears, id) = match traced_line(f).unwrap_or_else(|e| panic!("{e}")) {
                // (A cue the cap cut was not started.)
                Traced::Nothing => continue,
                Traced::Quiet => {
                    q.send(Command::Quiet);
                    continue;
                }
                Traced::Stop(id) => {
                    q.send(Command::Stop { id });
                    continue;
                }
                // (The music's and the air's voices are not the trace's to render: counted,
                // and said with the result.)
                Traced::NotACue(_) => {
                    not_cues += 1;
                    continue;
                }
                Traced::Cue(cue, pitch, ears, id) => (cue, pitch, ears, id),
            };
            // (The tester's repeats: one body's same cue at the same place again, nothing of
            // that body's between; the own body's carry no place and are never one.)
            let body = f.get(10).copied().unwrap_or("0");
            let place = (f.get(9).copied() == Some("body") || f.get(9).copied() == Some("area"))
                && f.get(11).copied() != Some("-");
            let key = format!(
                "{}|{}|{}|{}|{}|{:?}",
                f[4],
                f[5],
                f[6],
                f[7],
                f[8],
                &f[11..14]
            );
            if repeats && place {
                if last_of.get(body) == Some(&key) {
                    dropped_repeats += 1;
                    continue;
                }
                last_of.insert(body.to_string(), key);
            }
            if let Some(&(_, n, ms)) = most.iter().find(|(p, _, _)| p == f[5]) {
                let since = sample.saturating_sub(ms * synth::RATE as usize / 1000);
                let near = started
                    .iter()
                    .filter(|(p, s)| p == f[5] && *s >= since)
                    .count();
                if near >= n {
                    dropped_most += 1;
                    continue;
                }
            }
            started.push((f[5].to_string(), sample));
            let rule_patch = format!("{}:{}", f[4], f[5]);
            let g = gains
                .iter()
                .filter(|(k, _)| *k == rule_patch || *k == f[5])
                .map(|(_, g)| *g)
                .product::<f32>();
            q.send(cue.command(pitch, ears.map(|e| e * g), id));
            voices += 1;
        }
        m.render(&q, &mut out[2 * at..]);
        let knee = out.iter().filter(|s| s.abs() >= 0.7).count();
        let left_out = if not_cues == 0 {
            String::new()
        } else {
            format!(
                "; {not_cues} lines of the music and the air are not rendered: this is the \
                 cues' ceiling alone, not the run's"
            )
        };
        let said = format!(
            "ceiling: {voices} voices ({dropped_repeats} repeats and {dropped_most} past `most` \
             dropped), master {master}: loudest momentary {:.2} LUFS, true peak {:.2} dBTP, \
             {knee} samples at or past the knee{left_out}\n",
            loudness::loudest_momentary(&out, synth::RATE).unwrap_or(f64::NAN),
            loudness::true_peak(&out),
        );
        let _ = std::io::Write::write_all(&mut std::io::stderr(), said.as_bytes());
        if let Ok(path) = std::env::var("GM_CEILING_OUT") {
            std::fs::write(path, mixer::wav_bytes(synth::RATE, &out)).unwrap();
        }
    }

    /// By hand, on a run's own files (`GM_TRACE_CHECK=FILE.wav,FILE.tsv cargo test -p
    /// gm-client -- --ignored the_trace_renders_its_dump_again --nocapture`): the trace
    /// rendered again through the mixer, each voice at its traced sample, pitch and gains and
    /// a `quiet` where it says, is the dump to the bit: every voice the trace names is in the
    /// WAV where it says, a voice under another's tail too. Without the variable it fails: a
    /// check that compared nothing must not pass (report T3, 1.2; review RA1, R4); and it says
    /// what it compared on the terminal itself, `--nocapture` or not.
    #[test]
    #[ignore = "a run's files, by hand"]
    fn the_trace_renders_its_dump_again() {
        let files = std::env::var("GM_TRACE_CHECK")
            .expect("GM_TRACE_CHECK=FILE.wav,FILE.tsv names the run's dump and its trace");
        let (wav, tsv) = files.split_once(',').expect("GM_TRACE_CHECK=WAV,TSV");
        let bytes = std::fs::read(wav).unwrap();
        let pcm: Vec<i16> = bytes[44..]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        let frames = pcm.len() / 2;
        let held = mixer::hold_all(&synth::render_all());
        let mut m = mixer::Mixer::new(Arc::new(held), synth::RATE);
        let q = Queue::default();
        q.send(Command::Master(FULL));
        tell_bank(&q);
        let mut out = vec![0.0_f32; 2 * frames];
        let (mut at, mut voices, mut quiets, mut stops) = (0, 0, 0, 0);
        for line in std::fs::read_to_string(tsv).unwrap().lines().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let Ok(sample) = f[2].parse::<usize>() else {
                continue;
            };
            if sample > at {
                m.render(&q, &mut out[2 * at..2 * sample]);
                at = sample;
            }
            match traced_line(&f).unwrap_or_else(|e| panic!("{e}")) {
                // (A cue the cap cut was not started.)
                Traced::Nothing => {}
                Traced::Quiet => {
                    q.send(Command::Quiet);
                    quiets += 1;
                }
                Traced::Stop(id) => {
                    q.send(Command::Stop { id });
                    stops += 1;
                }
                // The music's voices and the air's are not the trace's to render again: a
                // dump with them in it is no dump of the cues (the gate's has neither:
                // `no_music`, no `GM_DUMP_AIR`).
                Traced::NotACue(rule) => panic!(
                    "the trace has a `{rule}` line: a dump with the music or the air in it is \
                     not rendered again from its trace (run it with `no_music = true` in its \
                     settings and without GM_DUMP_AIR)"
                ),
                Traced::Cue(cue, pitch, ears, id) => {
                    q.send(cue.command(pitch, ears, id));
                    voices += 1;
                }
            }
        }
        m.render(&q, &mut out[2 * at..]);
        let again: Vec<i16> = out
            .iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16)
            .collect();
        let differ = again.iter().zip(&pcm).filter(|(a, b)| a != b).count();
        let said = format!(
            "trace check: {voices} voices, {stops} stopped, {quiets} quiet, {frames} samples, {differ} differ\n"
        );
        // (Past the test's capture of `println!`, so that the documented line shows it.)
        let _ = std::io::Write::write_all(&mut std::io::stderr(), said.as_bytes());
        let first = again.iter().zip(&pcm).position(|(a, b)| a != b);
        assert_eq!(differ, 0, "the first that differs: {first:?}");
    }
}
