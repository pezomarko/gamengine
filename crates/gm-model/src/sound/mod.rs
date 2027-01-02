//! Patches: every sound the game makes, rendered once at start from a few parts each
//! (SOUND.md 2). No file is read, no byte is downloaded, and the two builds make the same
//! samples: the arithmetic here is IEEE basics only (no `sin`, `exp` or `powf` of a
//! platform's libm, which differ in their last bit between the desktop and the browser),
//! so a test pins each patch by a hash of what it renders to (the client's
//! `sound::synth`), and the browser reports the hash of all of them.
//!
//! Here since 2026-12-24 (FEEL.md 4, package AP5), moved from the client unchanged, so that
//! the content check knows the patches' names: `gm-tools` links this crate and not the
//! client. The client renders them and mixes them (`gm-client/src/sound`).
//!
//! Since 2026-12-25 (SOUND.md 2.2, the composer's AIR.md 8) a patch has a rate of its own and
//! a loop a length of its own, and the air's thirteen patches and the kinds of air are
//! `air`'s.
//!
//! The recorded sounds (SOUND.md 2.3, since 2027-01-02) are files, packed in a bank: `bank`
//! reads it, and nothing above is said of them.

pub mod air;
pub mod bank;

/// The rate a patch is rendered at when it does not say a lower one (`Patch::div`), and the
/// rate the mixer's dump and a patch's length in samples are counted at.
pub const RATE: u32 = 22_050;

/// Deterministic arithmetic: the same bits on every platform.
use crate::det;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Sine,
    Triangle,
    /// Band-limited: its harmonics stop under 6 kHz (a wavetable made for the part's
    /// lowest frequency).
    Saw,
    Noise,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Low,
    Band,
    High,
}

/// A two-pole state-variable filter with a cutoff that may sweep over the part.
#[derive(Clone, Copy, Debug)]
pub struct Filter {
    pub mode: Mode,
    pub from: f32,
    pub to: f32,
    /// Resonance: 0.3 sharp, 1.4 none.
    pub q: f32,
}

/// One part of a patch: a source at a pitch (which may sweep and shake), shaped by an
/// envelope and a filter, from its start.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub source: Source,
    /// Hz; ignored by noise.
    pub freq: f32,
    /// Sweep to this frequency over the part's length (exponential).
    pub sweep_to: Option<f32>,
    /// Vibrato: (rate in Hz, depth as a fraction of the pitch).
    pub vibrato: Option<(f32, f32)>,
    /// When the part begins, after the patch does (SOUND.md 2, since 2026-12-24: a fire's
    /// crackle is short bursts laid over its roar). Everything of the part runs on its own
    /// clock from here: its envelope, sweeps and vibrato. A loop's parts begin with it.
    pub start_ms: f32,
    pub attack_ms: f32,
    pub hold_ms: f32,
    /// To -60 dB.
    pub decay_ms: f32,
    pub gain: f32,
    pub filter: Option<Filter>,
}

impl Part {
    const fn new(source: Source, freq: f32) -> Part {
        Part {
            source,
            freq,
            sweep_to: None,
            vibrato: None,
            start_ms: 0.0,
            attack_ms: 2.0,
            hold_ms: 0.0,
            decay_ms: 100.0,
            gain: 1.0,
            filter: None,
        }
    }

    const fn start(mut self, ms: f32) -> Part {
        self.start_ms = ms;
        self
    }

    const fn sweep(mut self, to: f32) -> Part {
        self.sweep_to = Some(to);
        self
    }

    const fn vibrato(mut self, hz: f32, depth: f32) -> Part {
        self.vibrato = Some((hz, depth));
        self
    }

    const fn env(mut self, attack_ms: f32, hold_ms: f32, decay_ms: f32) -> Part {
        self.attack_ms = attack_ms;
        self.hold_ms = hold_ms;
        self.decay_ms = decay_ms;
        self
    }

    const fn gain(mut self, gain: f32) -> Part {
        self.gain = gain;
        self
    }

    const fn filter(mut self, mode: Mode, from: f32, to: f32, q: f32) -> Part {
        self.filter = Some(Filter { mode, from, to, q });
        self
    }

    /// The envelope's length: attack, hold and decay.
    fn millis(&self) -> f32 {
        self.attack_ms + self.hold_ms + self.decay_ms
    }

    /// The sample of the patch the part begins on, at the patch's rate.
    fn begins(&self, rate: f32) -> usize {
        ((self.start_ms / 1000.0) * rate).round() as usize
    }

    /// How many samples it lasts from its start, at the patch's rate: its envelope.
    fn lasts(&self, rate: f32) -> usize {
        ((self.millis() / 1000.0) * rate).round() as usize
    }
}

/// How a loop's tail is folded over its beginning (SOUND.md 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    /// An equal-power crossfade: for noise, whose tail and head have nothing in common.
    Power,
    /// A straight one, the two weights adding up to one: for a loop whose parts all hold
    /// whole numbers of periods in it, whose tail is its head over again (the drone).
    Line,
}

/// A patch: its name (what a report calls it), its parts, its level under the master
/// (a mix: a step is quieter than a death), whether it is a loop, and (SOUND.md 2.2, since
/// 2026-12-25) its rate and a loop's length and fold.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub name: &'static str,
    pub parts: &'static [Part],
    pub level: f32,
    pub looped: bool,
    /// Rendered at `RATE / div` Hz: 1, 2 or 4.
    pub div: u8,
    /// A loop's length, in samples at its rate (0 for a one-shot).
    pub loop_len: u32,
    pub fold: Fold,
}

impl Patch {
    /// The rate it is rendered at, in Hz.
    pub fn rate(&self) -> f32 {
        RATE as f32 / f32::from(self.div)
    }
}

/// Every patch, in the order a cue names them (`Cue as usize`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Cue {
    StepA,
    StepB,
    Land,
    Dash,
    Swing,
    Hit,
    Stagger,
    Parry,
    Cast,
    Launch,
    Impact,
    Burst,
    Hurt,
    Death,
    Click,
    Blip,
    Chime,
    Wind,
    Murmur,
    Drone,
    // The first two kits' families (FEEL.md 9, AP7a): the Sorceress's nine...
    FireCharge,
    FireRelease,
    FireImpact,
    FireOut,
    BluntSwing,
    BluntHit,
    BoonLand,
    BoonEnd,
    SilenceLand,
    // ...and the Soldier's eight.
    SlashSwing,
    SlashHit,
    PierceHit,
    ShieldWood,
    ShieldIron,
    Gunshot,
    Ram,
    Crack,
    // The air's ten more (SOUND.md 2.2): `Wind`, `Murmur` and `Drone` above are the air's too.
    Leaves,
    Water,
    Howl,
    Bell,
    Anvil,
    Slosh,
    Creak,
    Chirp,
    Pipe,
    Ember,
}

pub const CUES: usize = 47;

impl Cue {
    /// Every patch, in its order (the client's tests and the content check read them all).
    pub const ALL: [Cue; CUES] = [
        Cue::StepA,
        Cue::StepB,
        Cue::Land,
        Cue::Dash,
        Cue::Swing,
        Cue::Hit,
        Cue::Stagger,
        Cue::Parry,
        Cue::Cast,
        Cue::Launch,
        Cue::Impact,
        Cue::Burst,
        Cue::Hurt,
        Cue::Death,
        Cue::Click,
        Cue::Blip,
        Cue::Chime,
        Cue::Wind,
        Cue::Murmur,
        Cue::Drone,
        Cue::FireCharge,
        Cue::FireRelease,
        Cue::FireImpact,
        Cue::FireOut,
        Cue::BluntSwing,
        Cue::BluntHit,
        Cue::BoonLand,
        Cue::BoonEnd,
        Cue::SilenceLand,
        Cue::SlashSwing,
        Cue::SlashHit,
        Cue::PierceHit,
        Cue::ShieldWood,
        Cue::ShieldIron,
        Cue::Gunshot,
        Cue::Ram,
        Cue::Crack,
        Cue::Leaves,
        Cue::Water,
        Cue::Howl,
        Cue::Bell,
        Cue::Anvil,
        Cue::Slosh,
        Cue::Creak,
        Cue::Chirp,
        Cue::Pipe,
        Cue::Ember,
    ];

    pub fn patch(self) -> Patch {
        PATCHES[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.patch().name
    }

    pub fn is_loop(self) -> bool {
        self.patch().looped
    }
}

const fn one(name: &'static str, level: f32, parts: &'static [Part]) -> Patch {
    Patch {
        name,
        parts,
        level,
        looped: false,
        div: 1,
        loop_len: 0,
        fold: Fold::Power,
    }
}

/// The patches of SOUND.md 2, in `Cue`'s order.
pub static PATCHES: [Patch; CUES] = [
    one(
        "step_a",
        0.4,
        &[Part::new(Source::Noise, 0.0)
            .env(2.0, 8.0, 50.0)
            .filter(Mode::Low, 1100.0, 700.0, 0.8)],
    ),
    one(
        "step_b",
        0.4,
        &[Part::new(Source::Noise, 0.0)
            .env(2.0, 8.0, 50.0)
            .filter(Mode::Low, 900.0, 600.0, 0.8)],
    ),
    one(
        "land",
        0.6,
        &[
            Part::new(Source::Sine, 140.0)
                .sweep(40.0)
                .env(2.0, 8.0, 110.0),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 4.0, 60.0)
                .gain(0.4)
                .filter(Mode::Low, 1800.0, 500.0, 1.0),
        ],
    ),
    one(
        "dash",
        0.5,
        &[Part::new(Source::Noise, 0.0).env(20.0, 60.0, 170.0).filter(
            Mode::Band,
            500.0,
            2500.0,
            0.5,
        )],
    ),
    one(
        "swing",
        0.5,
        &[Part::new(Source::Noise, 0.0).env(10.0, 30.0, 120.0).filter(
            Mode::Band,
            800.0,
            3000.0,
            0.4,
        )],
    ),
    one(
        "hit",
        0.8,
        &[
            Part::new(Source::Sine, 110.0)
                .sweep(70.0)
                .env(1.0, 10.0, 100.0),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 6.0, 50.0)
                .gain(0.7)
                .filter(Mode::Low, 2500.0, 800.0, 0.9),
        ],
    ),
    one(
        "stagger",
        1.0,
        &[
            Part::new(Source::Sine, 90.0)
                .sweep(50.0)
                .env(1.0, 20.0, 160.0),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 10.0, 90.0)
                .gain(0.8)
                .filter(Mode::Low, 3000.0, 600.0, 0.7),
        ],
    ),
    // A clang: inharmonic partials with fast decays of their own, and a click.
    one(
        "parry",
        0.7,
        &[
            Part::new(Source::Sine, 1320.0)
                .env(0.5, 2.0, 180.0)
                .gain(0.5),
            Part::new(Source::Sine, 1980.0)
                .env(0.5, 2.0, 140.0)
                .gain(0.35),
            Part::new(Source::Sine, 3564.0)
                .env(0.5, 1.0, 90.0)
                .gain(0.25),
            Part::new(Source::Sine, 5412.0)
                .env(0.5, 1.0, 50.0)
                .gain(0.15),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 2.0, 15.0)
                .gain(0.6)
                .filter(Mode::High, 3000.0, 3000.0, 1.0),
        ],
    ),
    one(
        "cast",
        0.5,
        &[Part::new(Source::Sine, 330.0)
            .sweep(1320.0)
            .vibrato(9.0, 0.03)
            .env(30.0, 100.0, 170.0)],
    ),
    one(
        "launch",
        0.4,
        &[Part::new(Source::Sine, 600.0)
            .sweep(2400.0)
            .env(2.0, 18.0, 80.0)],
    ),
    one(
        "impact",
        0.8,
        &[
            Part::new(Source::Noise, 0.0).env(1.0, 10.0, 90.0).filter(
                Mode::Low,
                3500.0,
                1200.0,
                0.8,
            ),
            Part::new(Source::Sine, 1000.0)
                .sweep(100.0)
                .env(1.0, 8.0, 120.0)
                .gain(0.8),
        ],
    ),
    one(
        "burst",
        1.0,
        &[
            Part::new(Source::Sine, 60.0).env(5.0, 60.0, 330.0),
            Part::new(Source::Noise, 0.0)
                .env(5.0, 40.0, 200.0)
                .gain(0.5)
                .filter(Mode::Low, 300.0, 150.0, 0.9),
        ],
    ),
    one(
        "hurt",
        0.7,
        &[Part::new(Source::Saw, 110.0)
            .vibrato(14.0, 0.06)
            .env(5.0, 25.0, 120.0)
            .filter(Mode::Low, 1500.0, 800.0, 0.8)],
    ),
    one(
        "death",
        1.0,
        &[
            Part::new(Source::Saw, 220.0)
                .sweep(55.0)
                .env(10.0, 90.0, 500.0)
                .filter(Mode::Low, 1800.0, 400.0, 0.8),
            Part::new(Source::Noise, 0.0)
                .env(10.0, 100.0, 300.0)
                .gain(0.3)
                .filter(Mode::Low, 800.0, 300.0, 1.0),
        ],
    ),
    // A tick: a short, high noise.
    one(
        "click",
        0.2,
        &[Part::new(Source::Noise, 0.0).env(0.5, 2.5, 12.0).filter(
            Mode::High,
            2500.0,
            2500.0,
            0.8,
        )],
    ),
    one(
        "blip",
        0.25,
        &[Part::new(Source::Triangle, 880.0).env(2.0, 8.0, 40.0)],
    ),
    one(
        "chime",
        0.4,
        &[
            Part::new(Source::Sine, 660.0).env(2.0, 30.0, 90.0),
            Part::new(Source::Sine, 990.0)
                .env(130.0, 30.0, 100.0)
                .gain(0.9),
        ],
    ),
    // The air's three of today's names (SOUND.md 2.2, the composer's AIR.md 7): the same
    // places, made anew, still, at rates and lengths of their own.
    air::WIND,
    air::MURMUR,
    air::DRONE,
    // The first two kits' patches (FEEL.md 9, AP7a), each part as its designer's table has
    // it (`drafts/abilities/sorceress/patches.toml`, SORCERESS-KIT.md 3; `soldier/
    // patches.toml`, SOLDIER-KIT.md 3), in their tables' order. The Sorceress's nine:
    // The cast's gathering roar, crackling; stretched to a cast by its charge's pitch.
    one(
        "fire_charge",
        0.6,
        &[
            Part::new(Source::Noise, 0.0).env(300.0, 20.0, 20.0).filter(
                Mode::Band,
                420.0,
                1500.0,
                0.55,
            ),
            Part::new(Source::Noise, 0.0)
                .env(240.0, 60.0, 40.0)
                .gain(0.7)
                .filter(Mode::Low, 260.0, 520.0, 0.8),
            Part::new(Source::Sine, 70.0)
                .sweep(110.0)
                .env(280.0, 30.0, 30.0)
                .gain(0.35),
            Part::new(Source::Noise, 0.0)
                .start(35.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.45)
                .filter(Mode::High, 2600.0, 2600.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(95.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.35)
                .filter(Mode::High, 2600.0, 2600.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(150.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.5)
                .filter(Mode::High, 2600.0, 2600.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(225.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.4)
                .filter(Mode::High, 2600.0, 2600.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(290.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.55)
                .filter(Mode::High, 2600.0, 2600.0, 0.7),
        ],
    ),
    // The whoomph of a release: a bolt leaves, a cone bursts.
    one(
        "fire_release",
        0.8,
        &[
            Part::new(Source::Sine, 150.0)
                .sweep(60.0)
                .env(3.0, 18.0, 150.0)
                .gain(0.55),
            Part::new(Source::Noise, 0.0)
                .env(3.0, 25.0, 190.0)
                .gain(2.6)
                .filter(Mode::Band, 1800.0, 450.0, 0.5),
            Part::new(Source::Noise, 0.0).env(2.0, 10.0, 120.0).filter(
                Mode::Low,
                1200.0,
                300.0,
                0.8,
            ),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 1.0, 10.0)
                .gain(0.4)
                .filter(Mode::High, 3000.0, 3000.0, 0.8),
            Part::new(Source::Noise, 0.0)
                .start(60.0)
                .env(0.5, 0.5, 9.0)
                .gain(0.35)
                .filter(Mode::High, 2400.0, 2400.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(120.0)
                .env(0.5, 0.5, 9.0)
                .gain(0.25)
                .filter(Mode::High, 2400.0, 2400.0, 0.7),
        ],
    ),
    // The burst where fire lands: a body, the world, the cone's catch, the fireball.
    one(
        "fire_impact",
        0.9,
        &[
            Part::new(Source::Sine, 160.0)
                .sweep(45.0)
                .env(2.0, 25.0, 260.0)
                .gain(0.6),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 20.0, 260.0)
                .gain(1.6)
                .filter(Mode::Low, 2400.0, 450.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .env(2.0, 15.0, 200.0)
                .gain(1.4)
                .filter(Mode::Band, 900.0, 300.0, 0.6),
            Part::new(Source::Noise, 0.0)
                .env(30.0, 0.0, 230.0)
                .gain(0.18)
                .filter(Mode::High, 2000.0, 2800.0, 1.0),
            Part::new(Source::Noise, 0.0)
                .start(25.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.45)
                .filter(Mode::High, 2800.0, 2800.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(70.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.38)
                .filter(Mode::High, 2800.0, 2800.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(130.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.3)
                .filter(Mode::High, 2800.0, 2800.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .start(200.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.22)
                .filter(Mode::High, 2800.0, 2800.0, 0.7),
        ],
    ),
    // A fire put out: the Burn's end, a cast snuffed, a bolt dying in the air, a refused
    // cast's fizzle.
    one(
        "fire_out",
        0.5,
        &[
            Part::new(Source::Noise, 0.0).env(12.0, 25.0, 160.0).filter(
                Mode::High,
                1800.0,
                700.0,
                0.9,
            ),
            Part::new(Source::Noise, 0.0)
                .env(6.0, 10.0, 110.0)
                .gain(1.1)
                .filter(Mode::Band, 1000.0, 350.0, 0.6),
        ],
    ),
    // A stick, a boot, a mace through the air (the blunt family).
    one(
        "blunt_swing",
        0.45,
        &[
            Part::new(Source::Noise, 0.0).env(18.0, 22.0, 95.0).filter(
                Mode::Band,
                380.0,
                1300.0,
                0.5,
            ),
            Part::new(Source::Sine, 92.0)
                .sweep(62.0)
                .env(12.0, 18.0, 85.0)
                .gain(0.3),
        ],
    ),
    // A blunt blow landing on a body (the blunt family).
    one(
        "blunt_hit",
        0.85,
        &[
            Part::new(Source::Sine, 165.0)
                .sweep(70.0)
                .env(1.0, 6.0, 100.0)
                .gain(0.6),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 4.0, 60.0)
                .gain(1.3)
                .filter(Mode::Low, 1400.0, 450.0, 0.8),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 1.0, 18.0)
                .gain(1.4)
                .filter(Mode::Band, 1100.0, 1100.0, 0.35),
            Part::new(Source::Triangle, 480.0)
                .sweep(320.0)
                .env(0.5, 2.0, 45.0)
                .gain(0.45),
        ],
    ),
    // A boon lands (Quickened at 1.2); at 1.5 and half its gain, a bane lifts.
    one(
        "boon_land",
        0.45,
        &[
            Part::new(Source::Triangle, 520.0)
                .sweep(1040.0)
                .vibrato(7.0, 0.015)
                .env(25.0, 60.0, 230.0),
            Part::new(Source::Sine, 1040.0)
                .sweep(2080.0)
                .env(40.0, 40.0, 200.0)
                .gain(0.4),
            Part::new(Source::Noise, 0.0)
                .env(60.0, 0.0, 220.0)
                .gain(0.12)
                .filter(Mode::High, 3500.0, 3500.0, 1.0),
        ],
    ),
    // A boon ends (Quickened at 1.2).
    one(
        "boon_end",
        0.35,
        &[
            Part::new(Source::Triangle, 1040.0)
                .sweep(620.0)
                .env(8.0, 25.0, 200.0),
            Part::new(Source::Sine, 2080.0)
                .sweep(1240.0)
                .env(8.0, 15.0, 150.0)
                .gain(0.3),
        ],
    ),
    // Silence lands: a bell with a hand over it (the Seal's strike, a body silenced).
    one(
        "silence_land",
        0.7,
        &[
            Part::new(Source::Sine, 233.0).env(1.0, 3.0, 260.0).filter(
                Mode::Low,
                2400.0,
                260.0,
                1.0,
            ),
            Part::new(Source::Sine, 597.0)
                .env(1.0, 3.0, 170.0)
                .gain(0.6)
                .filter(Mode::Low, 2400.0, 260.0, 1.0),
            Part::new(Source::Sine, 1071.0)
                .env(1.0, 2.0, 110.0)
                .gain(0.45)
                .filter(Mode::Low, 2400.0, 260.0, 1.0),
            Part::new(Source::Sine, 150.0)
                .sweep(75.0)
                .env(1.0, 6.0, 100.0)
                .gain(0.6),
            Part::new(Source::Noise, 0.0)
                .env(20.0, 30.0, 150.0)
                .gain(0.25)
                .filter(Mode::Low, 700.0, 200.0, 0.9),
        ],
    ),
    // The Soldier's eight. A blade through the air: every sword stroke, the knife, the
    // thrust pitched up. (Its band's sweep to 4,000 Hz passes the filter's top, 3,675, for
    // its last 6 ms, and stays there, as in the designer's port.)
    one(
        "slash_swing",
        0.5,
        &[
            Part::new(Source::Noise, 0.0).env(5.0, 15.0, 110.0).filter(
                Mode::Band,
                700.0,
                4000.0,
                0.5,
            ),
            Part::new(Source::Sine, 2200.0)
                .sweep(1400.0)
                .env(8.0, 10.0, 60.0)
                .gain(0.12),
            Part::new(Source::Noise, 0.0)
                .env(2.0, 6.0, 30.0)
                .gain(0.25)
                .filter(Mode::High, 3000.0, 3000.0, 0.8),
        ],
    ),
    // A blade into a body: a high bite, two steel partials, the thump of flesh.
    one(
        "slash_hit",
        0.85,
        &[
            Part::new(Source::Noise, 0.0)
                .env(0.5, 4.0, 30.0)
                .gain(0.9)
                .filter(Mode::High, 2500.0, 2500.0, 0.8),
            Part::new(Source::Sine, 2200.0)
                .env(0.5, 2.0, 120.0)
                .gain(0.18),
            Part::new(Source::Sine, 3400.0)
                .env(0.5, 1.0, 90.0)
                .gain(0.12),
            Part::new(Source::Sine, 140.0)
                .sweep(90.0)
                .env(1.0, 6.0, 60.0)
                .gain(0.7),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 3.0, 50.0)
                .gain(0.8)
                .filter(Mode::Low, 1800.0, 500.0, 0.8),
        ],
    ),
    // A point into a body: a click and a short falling tock (the thrust, every bullet,
    // later every arrow).
    one(
        "pierce_hit",
        0.8,
        &[
            Part::new(Source::Noise, 0.0).env(0.3, 1.0, 4.0).filter(
                Mode::High,
                1500.0,
                1500.0,
                0.7,
            ),
            Part::new(Source::Sine, 420.0)
                .sweep(260.0)
                .env(0.5, 3.0, 45.0)
                .gain(0.8),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 2.0, 30.0)
                .gain(0.5)
                .filter(Mode::Band, 900.0, 400.0, 0.6),
            Part::new(Source::Sine, 120.0)
                .sweep(80.0)
                .env(1.0, 4.0, 40.0)
                .gain(0.4),
        ],
    ),
    // A shield's planks struck: a hollow wooden knock (blocks, the bash's face).
    one(
        "shield_wood",
        0.8,
        &[
            Part::new(Source::Triangle, 180.0)
                .sweep(150.0)
                .env(0.5, 4.0, 110.0)
                .gain(0.6),
            Part::new(Source::Sine, 410.0)
                .sweep(380.0)
                .env(0.5, 2.0, 70.0)
                .gain(0.5),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 3.0, 40.0)
                .filter(Mode::Band, 900.0, 500.0, 0.4),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 5.0, 90.0)
                .gain(0.6)
                .filter(Mode::Low, 400.0, 300.0, 0.8),
        ],
    ),
    // A shield's boss and rim: a dull clank, lower and darker than the parry's clang.
    one(
        "shield_iron",
        0.6,
        &[
            Part::new(Source::Sine, 920.0)
                .env(0.5, 2.0, 140.0)
                .gain(0.5)
                .filter(Mode::Low, 3000.0, 1200.0, 1.0),
            Part::new(Source::Sine, 1475.0)
                .env(0.5, 1.0, 110.0)
                .gain(0.35)
                .filter(Mode::Low, 3000.0, 1200.0, 1.0),
            Part::new(Source::Sine, 2290.0)
                .env(0.5, 1.0, 70.0)
                .gain(0.25)
                .filter(Mode::Low, 3000.0, 1200.0, 1.0),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 1.0, 12.0)
                .gain(0.5)
                .filter(Mode::High, 2500.0, 2500.0, 0.9),
        ],
    ),
    // The musket: a crack, a falling boom, the powder's roar (the Carbine pitched up).
    one(
        "gunshot",
        1.0,
        &[
            Part::new(Source::Noise, 0.0)
                .env(0.3, 2.0, 25.0)
                .gain(1.4)
                .filter(Mode::High, 1800.0, 1800.0, 0.9),
            Part::new(Source::Noise, 0.0)
                .env(1.0, 15.0, 380.0)
                .gain(1.6)
                .filter(Mode::Low, 1200.0, 200.0, 0.7),
            Part::new(Source::Sine, 75.0)
                .sweep(38.0)
                .env(1.0, 10.0, 300.0)
                .gain(0.8),
            Part::new(Source::Noise, 0.0)
                .env(2.0, 20.0, 250.0)
                .gain(0.7)
                .filter(Mode::Band, 600.0, 250.0, 0.5),
        ],
    ),
    // A stroke of the ramrod: a scrape down the barrel, a tap and the iron's ring at the
    // bottom, 125 ms on.
    one(
        "ram",
        0.5,
        &[
            Part::new(Source::Noise, 0.0)
                .env(30.0, 40.0, 60.0)
                .gain(0.6)
                .filter(Mode::Band, 2500.0, 1800.0, 0.6),
            Part::new(Source::Noise, 0.0)
                .start(125.0)
                .env(0.3, 1.0, 8.0)
                .filter(Mode::High, 2800.0, 2800.0, 0.8),
            Part::new(Source::Sine, 1300.0)
                .start(125.0)
                .sweep(1100.0)
                .env(0.5, 2.0, 40.0)
                .gain(0.3),
        ],
    ),
    // A glassy fracture: armour broken (Exposed lands); later any shell or crust that cracks.
    one(
        "crack",
        0.55,
        &[
            Part::new(Source::Noise, 0.0).env(0.3, 1.0, 8.0).filter(
                Mode::High,
                3500.0,
                3500.0,
                0.6,
            ),
            Part::new(Source::Sine, 3150.0)
                .env(0.3, 1.0, 60.0)
                .gain(0.4),
            Part::new(Source::Sine, 4470.0)
                .env(0.3, 1.0, 45.0)
                .gain(0.3),
            Part::new(Source::Sine, 5800.0)
                .env(0.3, 0.5, 30.0)
                .gain(0.2),
            Part::new(Source::Sine, 2400.0)
                .sweep(900.0)
                .env(0.5, 2.0, 50.0)
                .gain(0.3),
        ],
    ),
    // The air's ten more (SOUND.md 2.2, AIR.md 7), in the composer's order: three loops and
    // seven one-shots.
    air::LEAVES,
    air::WATER,
    air::HOWL,
    air::BELL,
    air::ANVIL,
    air::SLOSH,
    air::CREAK,
    air::CHIRP,
    air::PIPE,
    air::EMBER,
];

/// A small, fast, seedable noise.
struct XorShift(u32);

impl XorShift {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// FNV-1a over a name: the seed of its noise, so that every build makes the same.
fn seed(name: &str, part: usize) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in name.bytes().chain([part as u8]) {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h | 1
}

/// Harmonics of a band-limited saw stop under this, and under 0.45 of a patch's rate where
/// that is lower (at 22,050 Hz it is not).
const SAW_TOP_HZ: f32 = 6000.0;
const TABLE: usize = 2048;

/// Where a saw's harmonics stop at a patch's rate.
fn saw_top(rate: f32) -> f32 {
    SAW_TOP_HZ.min(0.45 * rate)
}

/// One period of a saw whose harmonics stop under `top` at `lowest` Hz.
fn saw_table(lowest: f32, top: f32) -> Vec<f32> {
    let harmonics = ((top / lowest.max(20.0)).floor() as usize).clamp(1, 400);
    let mut table = vec![0.0_f32; TABLE];
    for (i, v) in table.iter_mut().enumerate() {
        let phase = i as f32 / TABLE as f32;
        let mut sum = 0.0;
        for n in 1..=harmonics {
            let sign = if n % 2 == 0 { -1.0 } else { 1.0 };
            sum += sign * det::sin(det::TAU * phase * n as f32) / n as f32;
        }
        *v = sum * (2.0 / det::PI);
    }
    table
}

/// How many samples of `RATE` a patch lasts: what a charge is timed by (SOUND.md 2.1: the
/// patch's length over the cast's). A one-shot is as long as its latest part's start and
/// envelope, each a whole number of samples at its own rate (with every start at 0, as long
/// as its longest envelope, the same number as before starts were); a loop as its length.
/// A patch at a lower rate lasts its samples times its `div`.
pub fn samples(patch: &Patch) -> usize {
    let own = if patch.looped {
        patch.loop_len as usize
    } else {
        rendered(patch)
    };
    own * usize::from(patch.div)
}

/// How many samples of its own rate a patch is rendered to, a loop before its fold: a ninth
/// more than its length (SOUND.md 2.2), the ninth that is folded over its beginning.
fn rendered(patch: &Patch) -> usize {
    if patch.looped {
        let n = patch.loop_len as usize;
        return n + n / 9;
    }
    let rate = patch.rate();
    patch
        .parts
        .iter()
        .map(|p| p.begins(rate) + p.lasts(rate))
        .max()
        .unwrap_or(0)
}

/// Render a patch to mono samples at its rate, its peak at 0.8 times its level. A loop is
/// as long as its `loop_len`, and still: whatever moves the air moves it in the mixer
/// (SOUND.md 2.2; until 2026-12-25 two slow waves were baked into every loop).
pub fn render(patch: &Patch) -> Vec<f32> {
    let mut out = vec![0.0_f32; rendered(patch)];
    for (i, part) in patch.parts.iter().enumerate() {
        render_part(patch, part, seed(patch.name, i), &mut out);
    }
    if patch.looped {
        let fade = patch.loop_len as usize / 9;
        fold_tail(&mut out, fade, patch.fold);
    }
    normalise(&mut out, 0.8 * patch.level);
    out
}

/// One part summed into `out`, from its start, on its own clock: the samples it writes are
/// those it writes at the patch's start, moved. A loop's part without a start sounds through
/// the whole loop with no envelope; one with a start is a grain: from its start, with its
/// envelope, and over after it (cut at the render's end).
fn render_part(patch: &Patch, part: &Part, seed: u32, out: &mut [f32]) {
    let rate = patch.rate();
    let whole = patch.looped && part.start_ms <= 0.0;
    let start = if whole { 0 } else { part.begins(rate) }.min(out.len());
    let out = &mut out[start..];
    let total = if whole { out.len() } else { part.lasts(rate) }.min(out.len());
    if total == 0 {
        return;
    }
    let mut noise = XorShift(seed);
    let table = (part.source == Source::Saw).then(|| {
        saw_table(
            part.freq.min(part.sweep_to.unwrap_or(part.freq)),
            saw_top(rate),
        )
    });
    let mut phase = 0.0_f32;
    let (mut low, mut band) = (0.0_f32, 0.0_f32);
    let attack = (part.attack_ms / 1000.0 * rate).max(1.0);
    let hold = part.hold_ms / 1000.0 * rate;
    let decay = (part.decay_ms / 1000.0 * rate).max(1.0);
    // -60 dB at the end of the decay: a multiply a sample.
    let fall = det::exp(-6.9078 / decay);
    let mut level = 1.0_f32;
    // A sweep is exponential: a multiply a sample too.
    let sweep = part
        .sweep_to
        .filter(|_| part.freq > 0.0)
        .map_or(1.0, |to| det::pow(to / part.freq, 1.0 / total as f32));
    let mut freq = part.freq;
    let cutoff_sweep = part
        .filter
        .map_or(1.0, |f| det::pow(f.to / f.from, 1.0 / total as f32));
    let mut cutoff = part.filter.map_or(0.0, |f| f.from);
    for (i, slot) in out.iter_mut().enumerate().take(total) {
        let mut f = freq;
        if let Some((hz, depth)) = part.vibrato {
            f *= 1.0 + depth * det::sin(i as f32 / rate * hz * det::TAU);
        }
        let v = match part.source {
            Source::Noise => noise.next(),
            Source::Sine => det::sin(phase * det::TAU),
            Source::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            Source::Saw => {
                let t = table.as_ref().expect("a saw has its table");
                let x = phase * TABLE as f32;
                let j = x as usize % TABLE;
                let frac = x - x.floor();
                t[j] * (1.0 - frac) + t[(j + 1) % TABLE] * frac
            }
        };
        phase += f / rate;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        freq *= sweep;
        // The envelope (a loop's whole part has none).
        let env = if whole {
            1.0
        } else {
            let i = i as f32;
            if i < attack {
                i / attack
            } else if i < attack + hold {
                1.0
            } else {
                level *= fall;
                level
            }
        };
        let mut s = v * env * part.gain;
        // The filter: two poles, a cutoff that sweeps, a resonance.
        if let Some(filter) = part.filter {
            let fc = cutoff.clamp(20.0, rate / 6.0);
            let fk = 2.0 * det::sin(det::PI * fc / rate);
            low += fk * band;
            let high = s - low - filter.q * band;
            band += fk * high;
            s = match filter.mode {
                Mode::Low => low,
                Mode::Band => band,
                Mode::High => high,
            };
            cutoff *= cutoff_sweep;
        }
        *slot += s;
    }
}

/// Fold the last `fade` samples of a loop over its first, so that its end joins its
/// beginning without a click; the loop ends where the fold began.
fn fold_tail(out: &mut Vec<f32>, fade: usize, fold: Fold) {
    let n = out.len();
    if fade == 0 || fade > n {
        return;
    }
    for i in 0..fade {
        let t = i as f32 / fade as f32;
        let (a, b) = match fold {
            Fold::Power => (det::sin(t * det::PI / 2.0), det::cos(t * det::PI / 2.0)),
            Fold::Line => (t, 1.0 - t),
        };
        let tail = out[n - fade + i];
        out[i] = out[i] * a + tail * b;
    }
    out.truncate(n - fade);
}

fn normalise(out: &mut [f32], peak: f32) {
    let max = out.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    if max > 0.0 {
        let k = peak / max;
        for v in out.iter_mut() {
            *v *= k;
        }
    }
}

/// Every patch rendered, in `Cue`'s order.
pub fn render_all() -> Vec<Vec<f32>> {
    PATCHES.iter().map(render).collect()
}

/// FNV-1a over the samples' bits: what a test pins a patch by, and what the browser
/// reports of all of them.
pub fn fingerprint(samples: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for s in samples {
        for b in s.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// One number for all the patches, in order.
pub fn fingerprint_all(patches: &[Vec<f32>]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in patches {
        let f = fingerprint(p);
        for b in f.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

impl Cue {
    /// The patch of this name, when the synthesiser has one (a sound set names patches by
    /// name: CONTENT.md 3).
    pub fn named(name: &str) -> Option<Cue> {
        Cue::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The patch of this number (`Cue as u8`: how the manifest names one).
    pub fn numbered(n: u8) -> Option<Cue> {
        Cue::ALL.get(usize::from(n)).copied()
    }
}

/// The beats a sound set names (FEEL.md 2 and 4, SOUND.md 2.1): what happens to an ability,
/// a guard or a status that can be heard, by the names `assets/content/sounds.toml` and the
/// manifest use. Which of them the client hears today, and from what, is SOUND.md 3's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Beat {
    /// A blow's wind-up begins.
    Windup,
    /// A blow strikes: the swing's first tick.
    Strike,
    /// A blow's recovery begins.
    Recovery,
    /// A spell's cast begins.
    Cast,
    /// A spell is let go: a bolt leaves, an area lands, a move goes.
    Release,
    /// A bolt in flight.
    Travel,
    /// A bolt or an area met the world (or ended, where what it met is not known).
    Impact,
    /// A bolt met a body, heard where it ended.
    ImpactBody,
    /// The zone's word that a blow took health, shown on the drawn blow.
    Hit,
    /// Each body an area caught, from its word.
    Caught,
    /// A status lands on a body.
    Mark,
    /// A lasting status's pulse (a Burn's).
    Pulse,
    /// A status ends.
    Ends,
    /// A cast cut off before its release.
    Cut,
    /// A press refused.
    Refused,
    /// A guard's window opens: a parry raised, a block begun.
    Open,
    /// A guard turned a blow.
    Parried,
    /// A guard's window closed on nothing.
    Whiff,
    /// A guard took a blow, or part of it (the zone's word of the hit with `absorbed`): the
    /// guard's set, its line chosen by the blow's kind.
    Blocked,
    /// A guard broken: the guarding body staggered out of its guard.
    Broken,
    /// A blow that struck nothing when its window closed.
    Miss,
    /// A firearm's reload begins (the `RELOAD` stance's first tick).
    Reload,
}

pub const BEATS: usize = 22;

impl Beat {
    pub const ALL: [Beat; BEATS] = [
        Beat::Windup,
        Beat::Strike,
        Beat::Recovery,
        Beat::Cast,
        Beat::Release,
        Beat::Travel,
        Beat::Impact,
        Beat::ImpactBody,
        Beat::Hit,
        Beat::Caught,
        Beat::Mark,
        Beat::Pulse,
        Beat::Ends,
        Beat::Cut,
        Beat::Refused,
        Beat::Open,
        Beat::Parried,
        Beat::Whiff,
        Beat::Blocked,
        Beat::Broken,
        Beat::Miss,
        Beat::Reload,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Beat::Windup => "windup",
            Beat::Strike => "strike",
            Beat::Recovery => "recovery",
            Beat::Cast => "cast",
            Beat::Release => "release",
            Beat::Travel => "travel",
            Beat::Impact => "impact",
            Beat::ImpactBody => "impact_body",
            Beat::Hit => "hit",
            Beat::Caught => "caught",
            Beat::Mark => "mark",
            Beat::Pulse => "pulse",
            Beat::Ends => "ends",
            Beat::Cut => "cut",
            Beat::Refused => "refused",
            Beat::Open => "open",
            Beat::Parried => "parried",
            Beat::Whiff => "whiff",
            Beat::Blocked => "blocked",
            Beat::Broken => "broken",
            Beat::Miss => "miss",
            Beat::Reload => "reload",
        }
    }

    pub fn named(name: &str) -> Option<Beat> {
        Beat::ALL.into_iter().find(|b| b.name() == name)
    }

    /// The beat of this number (`Beat as u8`: how the manifest names one).
    pub fn numbered(n: u8) -> Option<Beat> {
        Beat::ALL.get(usize::from(n)).copied()
    }
}

/// Where a line of a set says it is heard from (SOUND.md 2.1): the acting body, a point of
/// its pose (SORCERESS-KIT.md 0.3's anchors), where its thing ended or landed, the listener.
pub const PLACES: [&str; 14] = [
    "body", "head", "tip", "palm_l", "palm_r", "spawn", "feet", "chest", "over", "aim", "impact",
    "hit", "contact", "listener",
];

/// The kinds of blow a line may be for (`kind`, SOUND.md 2.1): a blow's damage by kind
/// (`slash`, `pierce`, `blunt`), a bolt of no element (`bolt`: a bullet, an arrow), a blow or
/// a bolt of an element (`element`), and a heavy blow of any kind (`heavy`: the row's flag,
/// or a wind-up of 250 ms or more). A line without one is for every blow.
pub const KINDS: [&str; 6] = ["slash", "pierce", "blunt", "bolt", "element", "heavy"];

/// A blow is heavy by its row's flag or by a wind-up of this long or more (the architect's
/// answer to the Soldier's kit, 2026-12-24).
pub const HEAVY_WINDUP_SECS: f32 = 0.25;

/// What `vary` spreads by (`vary_by`): the cue's count and whose it is (today's, the
/// default), or whose it is alone (`body`: the same body's line always at the same step).
pub const VARY_BY: [&str; 2] = ["count", "body"];

/// The six verbs (VOCABULARY.md, the step keys of `abilities.toml`): an ability whose row
/// names no set is heard by `verb/<verb>`, the set of the verb that makes each beat.
pub const VERBS: [&str; 6] = [
    "melee_arc",
    "projectile",
    "area_effect",
    "apply_status",
    "move_self",
    "guard",
];

/// The index in `VERBS` of a step's verb.
pub fn verb_index(verb: &gm_core::vocab::Verb) -> usize {
    use gm_core::vocab::Verb;
    match verb {
        Verb::MeleeArc(_) => 0,
        Verb::Projectile(_) => 1,
        Verb::AreaEffect(_) => 2,
        Verb::ApplyStatus(_) => 3,
        Verb::MoveSelf(_) => 4,
        Verb::Guard(_) => 5,
    }
}

/// The set a verb's beats are heard by when a row names none.
pub fn verb_set(verb: usize) -> String {
    format!("verb/{}", VERBS[verb.min(VERBS.len() - 1)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A patch of this one part, named `name` (its noise is seeded by the name and the part).
    fn alone(name: &'static str, part: Part) -> Patch {
        one(name, 0.5, Box::leak(Box::new([part])))
    }

    /// SOUND.md 2 (AP7a): a part with a start renders as the same part without one, moved:
    /// silence until its start, then the same samples to the bit, and the patch as long as
    /// the start and the envelope; for every source, with everything a part's own clock
    /// drives (a sweep, a vibrato, the envelope, a filter whose cutoff sweeps). (The pins of
    /// today's twenty, whose parts all start at 0, are the client's test: `sound::synth`.)
    #[test]
    fn a_part_with_a_start_renders_as_the_same_part_moved() {
        let parts = [
            Part::new(Source::Sine, 440.0)
                .sweep(220.0)
                .vibrato(6.0, 0.02)
                .env(3.0, 10.0, 80.0)
                .filter(Mode::Low, 3000.0, 400.0, 0.7),
            Part::new(Source::Noise, 0.0)
                .env(0.5, 0.5, 8.0)
                .gain(0.5)
                .filter(Mode::High, 2600.0, 2600.0, 0.7),
            Part::new(Source::Saw, 110.0)
                .sweep(55.0)
                .env(5.0, 20.0, 60.0)
                .filter(Mode::Band, 500.0, 2500.0, 0.5),
            Part::new(Source::Triangle, 880.0)
                .sweep(660.0)
                .env(1.0, 2.0, 30.0),
        ];
        for part in parts {
            let at_once = render(&alone("moved", part));
            for ms in [0.5, 35.0, 125.0, 290.0] {
                let late = render(&alone(
                    "moved",
                    Part {
                        start_ms: ms,
                        ..part
                    },
                ));
                let s = ((ms / 1000.0) * RATE as f32).round() as usize;
                assert_eq!(late.len(), s + at_once.len(), "{part:?} from {ms} ms");
                assert!(late[..s].iter().all(|v| v.to_bits() == 0), "{ms} ms");
                assert!(
                    late[s..]
                        .iter()
                        .zip(&at_once)
                        .all(|(a, b)| a.to_bits() == b.to_bits()),
                    "{part:?} from {ms} ms"
                );
            }
        }
    }

    /// A part that starts later is laid over the others: the patch's samples, before they are
    /// normalised together, are the first part's alone and the second's alone, moved, summed.
    #[test]
    fn a_late_part_is_laid_over_the_others() {
        let roar = Part::new(Source::Noise, 0.0).env(300.0, 20.0, 20.0).filter(
            Mode::Band,
            420.0,
            1500.0,
            0.55,
        );
        let tick = Part::new(Source::Noise, 0.0)
            .env(0.5, 0.5, 8.0)
            .gain(0.5)
            .filter(Mode::High, 2600.0, 2600.0, 0.7);
        let late = Part {
            start_ms: 150.0,
            ..tick
        };
        let patch = one("laid", 0.6, Box::leak(Box::new([roar, late])));
        let n = samples(&patch);
        assert_eq!(n, roar.lasts(RATE as f32), "the roar is the longest");
        let (mut both, mut first, mut second) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        render_part(&patch, &roar, 7, &mut both);
        render_part(&patch, &late, 9, &mut both);
        render_part(&patch, &roar, 7, &mut first);
        render_part(&patch, &tick, 9, &mut second);
        let rate = RATE as f32;
        let s = late.begins(rate);
        assert!(second[..tick.lasts(rate)].iter().any(|v| *v != 0.0));
        for i in 0..n {
            let want = first[i] + if i >= s { second[i - s] } else { 0.0 };
            assert_eq!(both[i], want, "sample {i}");
        }
        // A late part that is the latest makes the patch as long as its start and envelope.
        let ring = Part {
            start_ms: 125.0,
            ..Part::new(Source::Sine, 1300.0).env(0.5, 2.0, 40.0)
        };
        let rate = RATE as f32;
        let patch = one("laid", 0.5, Box::leak(Box::new([roar, ring])));
        assert_eq!(samples(&patch), roar.lasts(rate));
        let patch = one("laid", 0.5, Box::leak(Box::new([tick, ring])));
        assert_eq!(samples(&patch), ring.begins(rate) + ring.lasts(rate));
        assert_eq!(render(&patch).len(), 2756 + 937);
    }
}
