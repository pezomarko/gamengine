//! The strike test (FEEL.md 8): one body's blow (idle, a wind-up, a swing, a recovery,
//! idle) sampled as the wire samples it in every update band, at 64 Hz and at 20 Hz, and
//! drawn at 30, 60 and 144 frames a second as the client draws a frame: the drawn state
//! of `ClientState::others_at` (or, for one's own body, of the prediction,
//! `own_anim_of`), the effects of `Effects::fighter`, the clip of an `Animator`, and the
//! sound of a scene the same samples are read into (`read_tracks`; for one's own body
//! `Scene::own` and `Scene::predicted`). No network, no window, no device. On every
//! frame each is asked what it does; the clip's strike, the slash and the strike's cue
//! must fall in one frame, and that frame must be the first whose tick has reached the
//! swing's: the render tick for another body, the predicted tick for one's own (FEEL.md
//! 3, rules 1 to 3). A blow the zone tells of is shown, in every form it takes, on that
//! frame, once; one's own hand's as its word comes (rule 5).

use super::*;
use glam::Quat;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Action, Input, anim, buttons, test_content};
use gm_model::anim::{Act, Animator, Motion};
use gm_model::clips::{Clip, ClipSet, DRIVEN, Play, hold, pack_frame};
use gm_model::pose::Pose;
use gm_model::rig::bone::UPPER_ARM_R;
use gm_net::bands::band_scheduled;
use gm_net::client::RenderEntity;
use gm_net::quant;
use gm_net::snapshot::{EntityState, OwnState, Snapshot, flags};

use crate::fx::{Effects, Fighter, FxMesh, Said, Side, Told, Word};
use crate::sound::cues::{OwnNow, Scene};
use crate::sound::read_tracks;
use crate::sound::synth::Cue;

/// A scene that hears as a client with the committed bundle does (SOUND.md 2.1): every
/// ability's beat by the verbs' sets.
fn heard_scene(dt: f32) -> Scene {
    let mut scene = Scene::new(dt);
    scene.book = crate::sound::sets::Book::shipped(None);
    scene
}

/// The frame rates the blow is drawn at.
const FPS: [f32; 3] = [30.0, 60.0, 144.0];
/// The update bands (PROTOCOL.md 5), by the body's distance from the eye: every tick to
/// 512 units, every second combat tick to 1,536, every sixth beyond.
const BANDS: [(&str, f32); 3] = [("near", 300.0), ("half", 1000.0), ("far", 2500.0)];
/// Where in a frame the first snapshot lands: so many offsets, a frame apart in all.
const PHASES: usize = 7;
/// A snapshot is this long on its way, every one alike (no jitter, no loss); so is a word
/// of the zone's on its reliable stream, and an input on its way to the zone.
const LATENCY: f32 = 0.040;
/// The blows: the sword's swing is 4 ticks at 64 Hz and 2 at 20 Hz, the dagger's 3 and 1.
const BLOWS: [&str; 2] = ["sword", "dagger"];
/// The tick the other body's wind-up begins at; the own body presses at this local tick.
const WINDUP_AT: u32 = 40;
/// How long the zone has been up when another body's blow begins, in ticks (a zone's ticks
/// count from its start, PROTOCOL.md 7.1): a new zone, and the ages from which a single
/// holds only every second whole tick, and only every fourth.
const AGES: [(u32, &str); 3] = [
    (0, "a new zone"),
    (1 << 24, "2^24 ticks (72.8 h at 64 Hz, 9.7 days at 20 Hz)"),
    (
        1 << 25,
        "2^25 ticks (6.1 days at 64 Hz, 19.4 days at 20 Hz)",
    ),
];
const OWN_ID: u32 = 1;
/// The body a blow lands on, when it is not the own one; and what the blow takes.
const TARGET_ID: u32 = 90;
const AMOUNT: u16 = 20;

/// The made-up hold of the made-up clips.
const BLADE: u8 = 1;

/// A blow's clip that stands still to its strike mark (frame 10) and turns the right upper
/// arm three degrees a frame after it, its active part to frame 20 and its recovery to 40,
/// and an idle that stands still: the first frame whose drawn pose has moved at all is the
/// frame the clip passed its strike, whatever the fades between stances.
fn made_up_set() -> ClipSet {
    let frames = |n: usize, still_to: usize| {
        let mut data = Vec::new();
        for f in 0..n {
            let mut rot = [Quat::IDENTITY; DRIVEN];
            let turned = f.saturating_sub(still_to) as f32 * 3.0;
            rot[UPPER_ARM_R] = Quat::from_rotation_y(turned.to_radians());
            data.extend_from_slice(&pack_frame(&rot, Vec3::ZERO));
        }
        data
    };
    let mut blow = Clip::new("blow", 30, false, 0.0, frames(41, 10));
    blow.strike = 10;
    blow.rest = 20;
    let still = Clip::new("still", 30, true, 0.0, frames(2, 2));
    ClipSet {
        clips: vec![blow, still],
        plays: vec![
            Play::plain(anim::IDLE, hold::ANY, 1, 0),
            Play::plain(anim::WINDUP, BLADE, 0, 0),
            Play::plain(anim::SWING, BLADE, 0, 0),
            Play::plain(anim::RECOVER, BLADE, 0, 0),
        ],
        holds: vec![("sword".into(), BLADE)],
        abilities: Vec::new(),
        models: Vec::new(),
    }
}

/// Whether a pose of the made-up blow has passed its strike mark: the arm, still until
/// then, has turned.
fn past_strike(p: &Pose) -> bool {
    p.rot[UPPER_ARM_R].y.abs() > 1e-5
}

/// The first frame of each thing the test asks about.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Moments {
    /// The first frame whose tick has reached the swing's.
    reached: Option<usize>,
    clip: Option<usize>,
    slash: Option<usize>,
    cue: Option<usize>,
}

fn mark(at: &mut Option<usize>, frame: usize, now: bool) {
    if now && at.is_none() {
        *at = Some(frame);
    }
}

fn frame_of(m: Option<usize>) -> String {
    m.map_or("never".to_string(), |f| f.to_string())
}

impl Moments {
    /// What is wrong: nothing when the three fall on the frame the tick reached.
    fn wrong(&self) -> Option<String> {
        let fine = self.reached.is_some()
            && self.clip == self.reached
            && self.slash == self.reached
            && self.cue == self.reached;
        (!fine).then(|| {
            format!(
                "reached at frame {}, clip {}, slash {}, cue {}",
                frame_of(self.reached),
                frame_of(self.clip),
                frame_of(self.slash),
                frame_of(self.cue)
            )
        })
    }
}

/// What a blow lands on, in the cases of a hit.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    /// Another body whose health the wire carries (a creature, the own party's).
    Known,
    /// Another body whose health it does not (a stranger).
    Unknown,
    /// The own body.
    Own,
}

/// A blow the zone tells of, in a case of another body's blow: what it lands on, and
/// whether its word comes just before the snapshot of its tick, as the zone sends them
/// (`Run::tick`: the outcomes, then the snapshots), or just after it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    target: Target,
    before: bool,
}

/// The first frame of each form a hit is shown in, and how many sparks and sounds it made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Shown {
    spark: Option<usize>,
    flash: Option<usize>,
    number: Option<usize>,
    /// The frame's red edge (the own body).
    edge: Option<usize>,
    sound: Option<usize>,
    sparks: u32,
    sounds: u32,
}

impl Shown {
    /// What is wrong, against the frame it must all fall on: every form there, one spark,
    /// the sound once where the body's health is on the wire and never where it is not.
    fn wrong(&self, target: Target, on: Option<usize>) -> Option<String> {
        let heard = target != Target::Unknown;
        let fine = on.is_some()
            && self.spark == on
            && self.flash == on
            && self.number == on
            && (target != Target::Own || self.edge == on)
            && self.sparks == 1
            && if heard {
                self.sound == on && self.sounds == 1
            } else {
                self.sounds == 0
            };
        (!fine).then(|| {
            format!(
                "due at frame {}: spark {}, flash {}, number {}, edge {}, sound {}; {} sparks, \
                 {} sounds",
                frame_of(on),
                frame_of(self.spark),
                frame_of(self.flash),
                frame_of(self.number),
                frame_of(self.edge),
                frame_of(self.sound),
                self.sparks,
                self.sounds
            )
        })
    }

    /// One frame of it: what the effects and the sound show and play.
    fn mark(&mut self, frame: usize, effects: &Effects, key: u32, heard: &[Cue], cue: Cue) {
        mark(&mut self.spark, frame, effects.sparked > 0);
        mark(&mut self.flash, frame, effects.flash(key) > 0.0);
        mark(&mut self.number, frame, !effects.numbers().is_empty());
        mark(&mut self.edge, frame, effects.own_hurt > 0.0);
        let n = heard.iter().filter(|c| **c == cue).count() as u32;
        mark(&mut self.sound, frame, n > 0);
        self.sparks = effects.sparked;
        self.sounds += n;
    }
}

/// A body's record as the zone sends it.
fn record(id: u32, team: u8, x: f32, stance: u8, acting: u16) -> EntityState {
    EntityState {
        id,
        spawn: SpawnInfo::Player {
            frame: 1,
            team,
            aspects: 1,
        },
        pos: quant::quantize_pos3([x, 0.0, 24.0]),
        yaw: quant::yaw_to_wire(if id == OWN_ID { 0.0 } else { 180.0 }),
        pitch: quant::pitch_to_wire(0.0),
        vel: (id == OWN_ID).then(|| quant::quantize_vel3([0.0; 3])),
        anim: stance,
        acting: if anim::acts(stance) { acting } else { 0 },
        health: (id == OWN_ID).then_some(100),
        flags: flags::ALIVE | flags::ON_GROUND,
        status: 0,
    }
}

/// A full snapshot of `tick`: the own body with its health, when the zone says it (without
/// it the client reconciles nothing), and what else is listed.
fn snapshot(c: &ClientState, tick: u32, own: Option<u16>, others: &[EntityState]) -> Vec<u8> {
    let mut s = Snapshot::new(tick);
    s.own = OwnState {
        stamina: c.sheet.derived.stamina as u16,
        focus: c.sheet.derived.focus as u16,
        ..OwnState::default()
    };
    s.entities = own
        .map(|health| EntityState {
            health: Some(health),
            ..record(OWN_ID, 1, 0.0, anim::IDLE, 0)
        })
        .into_iter()
        .chain(others.iter().copied())
        .collect();
    s.normalize(None);
    s.encode(None)
}

/// The ticks of a melee ability's blow at the pack's rate: to the end of the wind-up, the
/// active ticks, the recovery.
fn blow_ticks(ability: &gm_core::vocab::Ability) -> (u32, u32, u32) {
    match ability.steps.first() {
        Some(gm_core::vocab::Step {
            verb: gm_core::vocab::Verb::MeleeArc(arc),
            at,
        }) => (
            at + arc.timing.windup,
            arc.timing.active,
            arc.timing.recovery,
        ),
        _ => panic!("not a blow"),
    }
}

/// The combo counter as the HUD keeps it (`Scene::combo`): blows, and when the last was.
type Combo = (u32, Option<Instant>);

/// The client's frame step for the zone's words (`App::told`): what is due at the render
/// tick `t`, shown in its forms (the combo counter among them) and handed to the sound.
#[allow(clippy::too_many_arguments)]
fn told_step(
    told: &mut Told,
    c: &ClientState,
    t: u32,
    rate: TickRate,
    others: &[RenderEntity],
    own: OwnSpot,
    effects: &mut Effects,
    scene: &mut Scene,
    combo: &mut Combo,
) {
    let hold = gm_net::bands::band_interval(rate, f32::INFINITY);
    let stance = |id: u32| others.iter().find(|e| e.id == id).map(|e| e.anim);
    let coming = |id: u32| coming_of(c, id, stance(id), t);
    let due = told.due(t, OWN_ID, hold, coming, |at| effects.inbound(at));
    for w in due {
        *combo = combo_counted(*combo, &w, OWN_ID, Instant::now());
        if let Some(s) = show_hit(w, OWN_ID, own, others, effects) {
            scene.struck(s);
        }
    }
}

/// The word of a hit as `App::on_hit` keeps it, stamped with the newest snapshot tick.
fn word_of(c: &ClientState, by: u32, on: u32, at: Vec3) -> Word {
    Word {
        stamp: c.newest_tick,
        by,
        said: Said::Hit {
            on,
            at,
            amount: AMOUNT as u32,
            absorbed: 0,
            matchup: None,
            killed: false,
        },
    }
}

/// One case of another body: what it is drawn at and with.
struct Other<'a> {
    rate: TickRate,
    pack: &'a ContentPack,
    blow: &'a str,
    dist: f32,
    id: u32,
    fps: f32,
    phase: f32,
    hit: Option<Hit>,
    /// The zone's tick the case begins at (how long the zone has been up: `AGES`); the
    /// case's own ticks are counted from it.
    base: u32,
}

/// What a case of another body found: when its strike fell and its hit was shown, whether
/// no sample showed the swing itself (the blow is shorter than the band's interval: the
/// wind-up's next sample is the recovery's), and the strike sample's tick.
struct Found {
    moments: Moments,
    shown: Shown,
    unsampled: bool,
    strike: u32,
    /// The combo counter at the end: another's blow never counts.
    counted: u32,
}

/// One case of another body: its blow sampled in its band with the phase of its id, drawn
/// at its frame rate with the first snapshot `phase` of a frame in; with a hit, the blow
/// lands on its target on the swing's tick and the zone says so then.
fn other_case(o: &Other) -> Found {
    let (rate, pack, dist, id, fps) = (o.rate, o.pack, o.dist, o.id, o.fps);
    let base = o.base;
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let index = pack.find(o.blow).expect("in the pack") as usize;
    let acting = index as u16 + 1;
    let (windup, active, recovery) = blow_ticks(&pack.abilities[index].ability);
    let swing_at = WINDUP_AT + windup;
    let recover_at = swing_at + active;
    let idle_at = recover_at + recovery;
    let end = idle_at + 30;
    let stance = |k: u32| match k {
        k if k < WINDUP_AT => anim::IDLE,
        k if k < swing_at => anim::WINDUP,
        k if k < recover_at => anim::SWING,
        k if k < idle_at => anim::RECOVER,
        _ => anim::IDLE,
    };
    let listed = |k: u32, who: u32| k == 1 || band_scheduled(rate, base + k, who, dist);
    // The strike's sample: the first the band lists from the swing's tick on.
    let strike = (swing_at..)
        .find(|&k| listed(k, id))
        .expect("listed some day");
    let unsampled = strike >= recover_at;
    // The body it lands on, in front of it, and where; its health from the swing's tick.
    let target = o.hit.map(|h| h.target);
    let target_x = dist - 40.0;
    let health_at = |k: u32| if k >= swing_at { 100 - AMOUNT } else { 100 };
    let target_of = |k: u32| EntityState {
        health: (target == Some(Target::Known)).then(|| health_at(k)),
        ..record(TARGET_ID, 3, target_x, anim::IDLE, 0)
    };
    let (struck, key, cue) = match target {
        Some(Target::Own) => (OWN_ID, OWN, Cue::Hurt),
        _ => (TARGET_ID, TARGET_ID, Cue::Hit),
    };
    let at = match target {
        Some(Target::Own) => Vec3::new(0.0, 0.0, 32.0),
        _ => Vec3::new(target_x, 0.0, 32.0),
    };
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::default();
    let mut scene = heard_scene(dt);
    let mut told = Told::default();
    let mut mesh = FxMesh::default();
    let mut moments = Moments::default();
    let mut shown = Shown::default();
    let mut combo: Combo = (0, None);
    let mut carried = record(id, 2, dist, anim::IDLE, 0);
    let mut carried_target = target_of(1);
    let mut next = 1;
    let mut arrived = 0.0;
    let mut shown_tick = gm_net::client::Shown::default();
    for frame in 0.. {
        let now = o.phase + frame as f32 * frame_dt;
        if now > end as f32 * dt + LATENCY + 0.5 {
            break;
        }
        while next <= end && next as f32 * dt + LATENCY <= now {
            if listed(next, id) {
                carried = record(id, 2, dist, stance(next), acting);
            }
            if listed(next, TARGET_ID) {
                carried_target = target_of(next);
            }
            let said = |c: &ClientState, told: &mut Told| told.push(word_of(c, id, struck, at));
            let word_now = o.hit.filter(|_| next == swing_at);
            if word_now.is_some_and(|h| h.before) {
                said(&c, &mut told);
            }
            let others: Vec<EntityState> = std::iter::once(carried)
                .chain(target.filter(|t| *t != Target::Own).map(|_| carried_target))
                .collect();
            let own = if target == Some(Target::Own) {
                health_at(next)
            } else {
                100
            };
            c.on_snapshot(&world, &snapshot(&c, base + next, Some(own), &others))
                .expect("a snapshot");
            if word_now.is_some_and(|h| !h.before) {
                said(&c, &mut told);
            }
            arrived = next as f32 * dt + LATENCY;
            next += 1;
        }
        if c.newest_tick == 0 {
            continue;
        }
        // The frame, in the client's order (`online_frame`): the render tick from the
        // time since the newest snapshot came, the words due, the bodies and their
        // effects, the sound, the own body.
        // The tick is taken and handed on as `App::seen` does: through `Shown`, the
        // picture at the render tick, the words and the sound at the whole tick it has
        // reached.
        let want = c.wanted_tick((now - arrived) / dt);
        let at = shown_tick.after(frame_dt, want, c.newest_tick, rate);
        let t = at.floor() as u32;
        effects.begin(frame_dt);
        let others = c.others_at(at);
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let own = OwnSpot::of(feet, false);
        told_step(
            &mut told,
            &c,
            t,
            rate,
            &others,
            own,
            &mut effects,
            &mut scene,
            &mut combo,
        );
        for e in &others {
            let acted = (e.acting as usize)
                .checked_sub(1)
                .and_then(|i| pack.abilities.get(i));
            effects.fighter(
                &Fighter {
                    key: e.id,
                    feet: e.pos + Vec3::Z * Hull::Player.mins().z,
                    chest: crate::fx::chest_of(false),
                    yaw: e.yaw,
                    anim: e.anim,
                    swing: acted.and_then(|d| swing_of(&d.ability, dt)),
                    side: Side::Foe,
                    health: e.health,
                },
                &mut mesh,
            );
        }
        let e = others.iter().find(|e| e.id == id).expect("in sight");
        let acted = (e.acting as usize)
            .checked_sub(1)
            .and_then(|i| pack.abilities.get(i));
        mark(&mut moments.slash, frame, effects.slashed > 0);
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: acted.map(|d| Act::of(&d.ability, dt)),
            ..Motion::NONE
        };
        let pose =
            animator.advance_motion(e.anim, false, frame_dt, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
        mark(&mut moments.clip, frame, past_strike(&pose));
        read_tracks(&mut scene, c.tracks(), t, &|_, _| false);
        let anims = std::mem::take(&mut c.own_anims);
        let me = OwnNow {
            id: OWN_ID,
            pos: c.mover.mv.origin,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        scene.own(now, me, &anims, &[]);
        let heard: Vec<Cue> = scene.take(Vec3::ZERO).iter().map(|h| h.cue).collect();
        mark(&mut moments.cue, frame, heard.contains(&Cue::Swing));
        effects.fighter(
            &Fighter {
                key: OWN,
                feet,
                chest: crate::fx::chest_of(false),
                yaw: c.mover.yaw,
                anim: own_anim_of(&c),
                swing: None,
                side: Side::Own,
                health: Some(c.own_health.clamp(0, u16::MAX as i32) as u16),
            },
            &mut mesh,
        );
        mesh.clear();
        effects.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        effects.end();
        if o.hit.is_some() {
            shown.mark(frame, &effects, key, &heard, cue);
        }
        mark(&mut moments.reached, frame, at >= (base + strike) as f64);
        c.prune(at);
    }
    // The test's own model of the wire, checked against what the client kept: the
    // sample that ends the wind-up is the strike's.
    let samples: Vec<(u32, u8)> = c.tracks()[&id]
        .samples
        .iter()
        .map(|(k, e)| (*k, e.anim))
        .collect();
    let ends = samples
        .windows(2)
        .find(|w| w[0].1 == anim::WINDUP && w[1].1 != anim::WINDUP)
        .map(|w| w[1]);
    let shown_as = if unsampled {
        anim::RECOVER
    } else {
        anim::SWING
    };
    assert_eq!(ends, Some((base + strike, shown_as)), "{samples:?}");
    Found {
        moments,
        shown,
        unsampled,
        strike,
        counted: combo.0,
    }
}

/// One case of the own body: the primary (the sword) pressed at local tick `WINDUP_AT`,
/// predicted tick by tick as `App::predict` runs them, drawn at `fps` with the clock
/// `phase` of a tick in.
fn own_case(rate: TickRate, fps: f32, phase: f32) -> Moments {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[]))
        .expect("a snapshot");
    assert!(c.synced());
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::default();
    let mut scene = heard_scene(dt);
    let mut mesh = FxMesh::default();
    let mut moments = Moments::default();
    let mut accumulator = phase * dt;
    let mut strike: Option<u32> = None;
    for frame in 0..(4.0 * fps) as usize {
        let now = frame as f32 * frame_dt;
        // `App::predict`: the frame's ticks, each with what it did.
        accumulator += frame_dt.min(0.25);
        let mut steps = 0;
        let mut actions: Vec<(u32, Action)> = Vec::new();
        while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let tick = c.tick + 1;
            let held = (WINDUP_AT..WINDUP_AT + 6).contains(&tick);
            let input = Input {
                buttons: if held { buttons::PRIMARY } else { 0 },
                ..Input::default()
            };
            c.local_tick(&world, input);
            actions.extend(c.actions.iter().map(|a| (c.tick, *a)));
            accumulator -= dt;
            steps += 1;
        }
        for (_, a) in &actions {
            if let Action::Swing { active_from, .. } = a {
                strike = strike.or(Some(*active_from));
            }
        }
        effects.begin(frame_dt);
        let own_anim = own_anim_of(&c);
        let script = own_script_of(&c);
        effects.fighter(
            &Fighter {
                key: OWN,
                feet: c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z,
                chest: crate::fx::chest_of(false),
                yaw: c.mover.yaw,
                anim: own_anim,
                swing: script.and_then(|(ability, _)| swing_of(ability, dt)),
                side: Side::Own,
                health: Some(100),
            },
            &mut mesh,
        );
        mark(&mut moments.slash, frame, effects.slashed > 0);
        effects.end();
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: script.map(|(ability, _)| Act::of(ability, dt)),
            ..Motion::NONE
        };
        let pose = animator.advance_motion(
            own_anim,
            false,
            frame_dt,
            Vec3::ZERO,
            0.0,
            29.0,
            0.0,
            &motion,
        );
        mark(&mut moments.clip, frame, past_strike(&pose));
        let me = OwnNow {
            id: OWN_ID,
            pos: c.mover.mv.origin,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        // `App::hear`: what it did, then its blows at the predicted tick.
        scene.own(now, me, &[], &actions);
        scene.predicted(c.tick, c.mover.script.map(|s| s.ability));
        let heard = scene.take(Vec3::ZERO);
        mark(
            &mut moments.cue,
            frame,
            heard.iter().any(|h| h.cue == Cue::Swing),
        );
        let reached = strike.is_some_and(|s| gm_core::sim::tick_delta(c.tick, s) >= 0);
        mark(&mut moments.reached, frame, reached);
    }
    assert!(strike.is_some(), "the press swung");
    moments
}

/// What a case of the own hand's hit found: the frames of the own strike, of the word's
/// arrival and of the struck body's drawn reaction (its stagger, its health on the wire
/// falling), and when the hit was shown.
struct OwnHit {
    strike: Option<usize>,
    word: Option<usize>,
    reaction: Option<usize>,
    shown: Shown,
    /// The frame the combo counter counted the blow, and how many it counted.
    counted: Option<usize>,
    combo: u32,
}

/// One case of the own hand's blow landing (FEEL.md 3.5, 9): the primary pressed as in
/// `own_case`, at a body in front of the own one whose health the wire carries. The zone
/// is a clock of its own: its tick `k` is at `k` ticks of time, its snapshot (the struck
/// body's record; the own record is not sent, so nothing is reconciled) `LATENCY` later.
/// It runs the blow's first active tick when that client tick's input has come
/// (`LATENCY` on its way), says the hit on that tick, before its snapshot, and the body
/// staggers, its health down, from that tick.
fn own_hit_case(rate: TickRate, fps: f32, phase: f32) -> OwnHit {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let target_x = 50.0;
    let mut hit_tick: Option<u32> = None;
    let target_of = |k: u32, hit: Option<u32>| {
        let hurt = hit.is_some_and(|h| k >= h);
        EntityState {
            health: Some(if hurt { 100 - AMOUNT } else { 100 }),
            ..record(
                TARGET_ID,
                3,
                target_x,
                if hurt { anim::STAGGER } else { anim::IDLE },
                0,
            )
        }
    };
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[target_of(1, None)]))
        .expect("a snapshot");
    assert!(c.synced());
    let mut effects = Effects::default();
    let mut scene = heard_scene(dt);
    let mut told = Told::default();
    let mut mesh = FxMesh::default();
    let mut found = OwnHit {
        strike: None,
        word: None,
        reaction: None,
        shown: Shown::default(),
        counted: None,
        combo: 0,
    };
    let mut combo: Combo = (0, None);
    let mut accumulator = phase * dt;
    let mut active_from: Option<u32> = None;
    let mut next = 2;
    let mut arrived = 0.0;
    let mut shown_tick = gm_net::client::Shown::default();
    let at = Vec3::new(target_x, 0.0, 32.0);
    for frame in 0..(4.0 * fps) as usize {
        let now = frame as f32 * frame_dt;
        // What the zone sent that has come by now, in its order.
        while next as f32 * dt + LATENCY <= now {
            if hit_tick == Some(next) {
                told.push(word_of(&c, OWN_ID, TARGET_ID, at));
                mark(&mut found.word, frame, true);
            }
            let body = target_of(next, hit_tick);
            c.on_snapshot(&world, &snapshot(&c, next, None, &[body]))
                .expect("a snapshot");
            arrived = next as f32 * dt + LATENCY;
            next += 1;
        }
        // `App::predict`.
        accumulator += frame_dt.min(0.25);
        let mut steps = 0;
        let mut actions: Vec<(u32, Action)> = Vec::new();
        while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let tick = c.tick + 1;
            let held = (WINDUP_AT..WINDUP_AT + 6).contains(&tick);
            let input = Input {
                buttons: if held { buttons::PRIMARY } else { 0 },
                ..Input::default()
            };
            c.local_tick(&world, input);
            actions.extend(c.actions.iter().map(|a| (c.tick, *a)));
            for a in &c.actions {
                if let Action::Swing {
                    active_from: from, ..
                } = a
                {
                    active_from = active_from.or(Some(*from));
                }
            }
            // The tick the blow is active from is run now: its input is on its way, and
            // the zone runs it on its first tick after the input has come.
            if active_from == Some(c.tick) && hit_tick.is_none() {
                hit_tick = Some(((now + LATENCY) / dt).ceil() as u32);
            }
            accumulator -= dt;
            steps += 1;
        }
        // (The shown tick begins with the first snapshot that comes in the flow: the one
        // given before the clock started came at no time of its own, and a shown tick
        // begun there would be half a second catching up, as after a join.)
        let want = c.wanted_tick((now - arrived) / dt);
        let at = if next > 2 {
            shown_tick.after(frame_dt, want, c.newest_tick, rate)
        } else {
            want
        };
        let t = at.floor() as u32;
        effects.begin(frame_dt);
        let others = c.others_at(at);
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        told_step(
            &mut told,
            &c,
            t,
            rate,
            &others,
            OwnSpot::of(feet, false),
            &mut effects,
            &mut scene,
            &mut combo,
        );
        mark(&mut found.counted, frame, combo.0 > 0);
        for e in &others {
            effects.fighter(
                &Fighter {
                    key: e.id,
                    feet: e.pos + Vec3::Z * Hull::Player.mins().z,
                    chest: crate::fx::chest_of(false),
                    yaw: e.yaw,
                    anim: e.anim,
                    swing: None,
                    side: Side::Foe,
                    health: e.health,
                },
                &mut mesh,
            );
            let reacted = e.anim == anim::STAGGER || e.health == Some(100 - AMOUNT);
            mark(&mut found.reaction, frame, reacted);
        }
        read_tracks(&mut scene, c.tracks(), t, &|_, _| false);
        let me = OwnNow {
            id: OWN_ID,
            pos: c.mover.mv.origin,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        scene.own(now, me, &[], &actions);
        scene.predicted(c.tick, c.mover.script.map(|s| s.ability));
        let heard: Vec<Cue> = scene.take(Vec3::ZERO).iter().map(|h| h.cue).collect();
        let own_anim = own_anim_of(&c);
        let script = own_script_of(&c);
        effects.fighter(
            &Fighter {
                key: OWN,
                feet,
                chest: crate::fx::chest_of(false),
                yaw: c.mover.yaw,
                anim: own_anim,
                swing: script.and_then(|(ability, _)| swing_of(ability, dt)),
                side: Side::Own,
                health: Some(100),
            },
            &mut mesh,
        );
        mark(&mut found.strike, frame, effects.slashed > 0);
        mesh.clear();
        effects.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        effects.end();
        found
            .shown
            .mark(frame, &effects, TARGET_ID, &heard, Cue::Hit);
    }
    assert!(hit_tick.is_some(), "the blow became active");
    found.combo = combo.0;
    found
}

/// How the own bolt's flight ends, in its cases.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// On a wall, in the client's picture as in the zone.
    Wall,
    /// On a body, in both; and the zone says the hit.
    Body,
    /// Where the zone's bolt met something the client's picture does not have.
    Unseen,
    /// In the air, its time up: nothing to hear.
    Air,
}

/// What a case of the own bolt found: the last frame the bolt was drawn (its drawn flight
/// ended there), the frames its impact and its hit's spark were made, how many impacts.
struct Bolt {
    ended: Option<usize>,
    impact: Option<usize>,
    impacts: u32,
    hit: Option<usize>,
    /// The frame the zone's word of the hit came, the frame the combo counter counted it, and
    /// how many it counted.
    word: Option<usize>,
    counted: Option<usize>,
    combo: u32,
}

/// One case of the own bolt (FEEL.md 3.4): let go from the hand at 1,200 units a second,
/// drawn from there by this client (`Effects::launch`, `heard_own_bolts`, `Effects::fly`)
/// and heard as `App::own_bolts` hands what it met to the sound. The zone's copy of the
/// shot is spawned when the input comes and stepped forward by the shooter's lag
/// (PROTOCOL.md 7.4: to the tick the client was looking at), so it is ahead of the drawn
/// bolt; its samples end at the tick it meets what it meets, and it is gone from the next.
fn own_bolt_case(rate: TickRate, fps: f32, phase: f32, end: End) -> Bolt {
    const SPEED: f32 = 1200.0;
    const RADIUS: f32 = 3.0;
    const SHOT: u32 = 700;
    let mut world = BoxWorld::floor();
    if end == End::Wall {
        world.push(
            Vec3::new(600.0, -400.0, -10.0),
            Vec3::new(632.0, 400.0, 300.0),
        );
    }
    let hits_world = |from: Vec3, to: Vec3| {
        use gm_core::trace::CollisionWorld;
        world.trace(Hull::Point, from, to).fraction < 1.0
    };
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let from = Vec3::new(0.0, 0.0, 40.0);
    let life = if end == End::Air { 0.3 } else { 1.0 };
    // The body in its way, as both pictures have it (`rpg_bodies_of`'s capsule).
    let target = (end == End::Body).then(|| EntityState {
        health: Some(100),
        ..record(TARGET_ID, 3, 400.0, anim::IDLE, 0)
    });
    let capsule = crate::rpg::Body {
        id: TARGET_ID,
        origin: Vec3::new(400.0, 0.0, 24.0),
        frame: crate::rpg::frame_of(1),
        crouched: false,
        enemy: true,
    }
    .capsule();
    // Where the zone's bolt stops: what it meets, or its whole way (its time up).
    let far = from + Vec3::X * SPEED * 10.0;
    let stop_x = match end {
        End::Wall => 600.0,
        End::Body => {
            let t = gm_core::geom::sweep_sphere_capsule(from, far, RADIUS, &capsule)
                .expect("in its way");
            from.x + (far.x - from.x) * t
        }
        End::Unseen => 500.0,
        End::Air => f32::INFINITY,
    };
    let others = |bolt: Option<EntityState>| -> Vec<EntityState> {
        target.into_iter().chain(bolt).collect()
    };
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &others(None)))
        .expect("a snapshot");
    assert!(c.synced());
    let mut effects = Effects::default();
    let mut scene = heard_scene(dt);
    let mut told = Told::default();
    let mut mesh = FxMesh::default();
    let mut found = Bolt {
        ended: None,
        impact: None,
        impacts: 0,
        hit: None,
        word: None,
        counted: None,
        combo: 0,
    };
    let mut combo: Combo = (0, None);
    // The zone's copy: from the tick it spawns, where it is each tick, until it stops.
    let mut zone: Option<(u32, f32)> = None;
    let mut gone = false;
    let mut next = 2;
    let mut arrived = 0.0;
    let mut shown_tick = gm_net::client::Shown::default();
    let fired_at = 0.3;
    let mut fired = false;
    for frame in 0..(3.0 * fps) as usize {
        let now = phase / fps + frame as f32 * frame_dt;
        while next as f32 * dt + LATENCY <= now {
            // The zone's bolt at tick `next`: on its line, `view` ticks of time behind the
            // tick, from the tick it was spawned on, until it stops.
            let bolt = zone.and_then(|(spawned, view)| {
                // (Its forward step is taken out of its lifetime, as the zone's is.)
                let age = (next as f32 - view) * dt;
                let x = from.x + SPEED * age;
                let alive = x < stop_x && age < life;
                (next >= spawned && alive).then(|| EntityState {
                    id: 500,
                    spawn: SpawnInfo::Projectile {
                        owner: OWN_ID,
                        def: 0,
                        input_tick: SHOT,
                    },
                    pos: quant::quantize_pos3([x, from.y, from.z]),
                    yaw: quant::yaw_to_wire(0.0),
                    pitch: quant::pitch_to_wire(0.0),
                    vel: Some(quant::quantize_vel3([SPEED, 0.0, 0.0])),
                    anim: 0,
                    acting: 0,
                    health: None,
                    flags: 0,
                    status: 0,
                })
            });
            // The zone says the hit on the tick its bolt met the body, before its snapshot.
            if let (End::Body, Some((spawned, view))) = (end, zone) {
                let x = |k: u32| from.x + SPEED * (k as f32 - view) * dt;
                if next > spawned && x(next) >= stop_x && x(next - 1) < stop_x {
                    let at = Vec3::new(stop_x, from.y, from.z);
                    told.push(word_of(&c, OWN_ID, TARGET_ID, at));
                    mark(&mut found.word, frame, true);
                }
            }
            let mut s = Snapshot::new(next);
            s.own = OwnState {
                stamina: c.sheet.derived.stamina as u16,
                focus: c.sheet.derived.focus as u16,
                ..OwnState::default()
            };
            s.entities = others(bolt);
            s.normalize(None);
            // Gone once, on the tick after its last.
            if bolt.is_none() && !gone && zone.is_some_and(|(spawned, _)| next > spawned) {
                gone = true;
                s.removed = vec![500];
            }
            c.on_snapshot(&world, &s.encode(None)).expect("a snapshot");
            arrived = next as f32 * dt + LATENCY;
            next += 1;
        }
        // (The shown tick begins with the first snapshot that comes in the flow: the one
        // given before the clock started came at no time of its own, and a shown tick
        // begun there would be half a second catching up, as after a join.)
        let want = c.wanted_tick((now - arrived) / dt);
        let at = if next > 2 {
            shown_tick.after(frame_dt, want, c.newest_tick, rate)
        } else {
            want
        };
        let t = at.floor() as u32;
        effects.begin(frame_dt);
        let seen = c.others_at(at);
        // `App::own_bolts`, then `App::told`.
        if effects.flying() {
            heard_own_bolts(&c, &mut effects, dt);
            let bodies: Vec<_> = rpg_bodies_of(&c, 1)
                .iter()
                .map(|b| (b.id, b.capsule()))
                .collect();
            for at in effects.fly(&world, &bodies) {
                scene.landed(at);
            }
        }
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        told_step(
            &mut told,
            &c,
            t,
            rate,
            &seen,
            OwnSpot::of(feet, false),
            &mut effects,
            &mut scene,
            &mut combo,
        );
        mark(&mut found.counted, frame, combo.0 > 0);
        // `App::hear`.
        read_tracks(&mut scene, c.tracks(), t, &hits_world);
        let mut actions = Vec::new();
        if !fired && now >= fired_at {
            fired = true;
            actions.push((
                SHOT,
                Action::Fire {
                    ability: 1,
                    step: 0,
                    turn: (0.0, 0.0),
                    kick: (0.0, 0.0),
                    cone_deg: 0.0,
                    headshot: 1.0,
                    target: 0,
                },
            ));
            // The zone runs the shot when the input comes, and steps it forward to the
            // tick the client was looking at as it let go.
            let spawned = ((now + LATENCY) / dt).ceil() as u32;
            zone = Some((spawned, at as f32));
        }
        let me = OwnNow {
            id: OWN_ID,
            pos: c.mover.mv.origin,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        scene.own(now, me, &[], &actions);
        let heard: Vec<Cue> = scene.take(Vec3::ZERO).iter().map(|h| h.cue).collect();
        let n = heard.iter().filter(|c| **c == Cue::Impact).count() as u32;
        mark(&mut found.impact, frame, n > 0);
        found.impacts += n;
        // `App::own_launches`: the bolt flies from the hand the frame it is let go.
        if !actions.is_empty() {
            effects.launch(crate::fx::Shot {
                tick: SHOT,
                from,
                vel: Vec3::X * SPEED,
                fall: 0.0,
                radius: RADIUS,
                life,
                pierce: 0,
                ink: crate::fx::BOLT,
            });
        }
        // `App::marks`: what is drawn.
        mesh.clear();
        effects.draw(Vec3::new(0.0, -300.0, 60.0), &mut mesh);
        effects.end();
        mark(&mut found.hit, frame, effects.sparked > 0);
        if effects.bolts_drawn() > 0 {
            found.ended = Some(frame);
        }
        c.prune(at);
    }
    assert!(fired, "let go");
    found.combo = combo.0;
    found
}

/// The cases that went wrong, said (`--nocapture` shows them all).
fn say(who: &str, counted: usize, wrong: &[String], more: &str) {
    println!(
        "strike test, {who}: {counted} cases, {} wrong{more}",
        wrong.len()
    );
    for w in wrong {
        println!("  {w}");
    }
}

/// The cases that went wrong, said, and none allowed.
fn verdict(who: &str, counted: usize, wrong: &[String], more: &str) {
    say(who, counted, wrong, more);
    assert!(
        wrong.is_empty(),
        "{who}: {} of {counted} cases wrong",
        wrong.len()
    );
}

/// Every case of another body's blow: every band at both rates, every phase of the band's
/// schedule (one body each), both blows, every frame rate and offset; with `hit`, the
/// blow lands as it says.
fn every_other_case(hit: Option<Hit>, each: impl FnMut(String, &Found)) {
    every_other_case_from(0, hit, each)
}

/// The same cases in a zone that has been up for `base` ticks.
fn every_other_case_from(base: u32, hit: Option<Hit>, mut each: impl FnMut(String, &Found)) {
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        let pack = test_content::pack(rate);
        for (band, dist) in BANDS {
            let interval = gm_net::bands::band_interval(rate, dist);
            // One body for every phase of the band's schedule.
            for id in 2..2 + interval {
                for blow in BLOWS {
                    for fps in FPS {
                        for p in 0..PHASES {
                            let phase = p as f32 / (PHASES as f32 * fps);
                            let o = Other {
                                rate,
                                pack: &pack,
                                blow,
                                dist,
                                id,
                                fps,
                                phase,
                                hit,
                                base,
                            };
                            let found = other_case(&o);
                            let which = format!(
                                "{hz} Hz, {band} band (every {interval} ticks, id {id}), \
                                 {blow}, {fps} fps, phase {p}: strike sample at tick {}{}",
                                found.strike,
                                if found.unsampled {
                                    " (swing unsampled)"
                                } else {
                                    ""
                                }
                            );
                            each(which, &found);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn another_body_s_strike_is_one_frame() {
    let mut wrong = Vec::new();
    let (mut counted, mut unsampled_cases) = (0, 0);
    every_other_case(None, |which, found| {
        counted += 1;
        unsampled_cases += found.unsampled as usize;
        if let Some(why) = found.moments.wrong() {
            wrong.push(format!("another body, {which}; {why}"));
        }
    });
    let more = format!("; {unsampled_cases} with no sample of the swing itself");
    verdict("another body", counted, &wrong, &more);
}

#[test]
fn the_own_strike_is_one_frame() {
    let mut wrong = Vec::new();
    let mut counted = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        for fps in FPS {
            for p in 0..PHASES {
                let m = own_case(rate, fps, p as f32 / PHASES as f32);
                counted += 1;
                if let Some(why) = m.wrong() {
                    wrong.push(format!(
                        "own body, {hz} Hz, sword, {fps} fps, phase {p}: {why}"
                    ));
                }
            }
        }
    }
    verdict("own body", counted, &wrong, "");
}

/// FEEL.md 3.5: another body's blow, whose word comes before its strike is drawn (a render
/// delay before it), is shown on the frame of the drawn strike in every form it takes, once:
/// on a body whose health the wire carries (spark, flash, number, sound, one spark), on a
/// stranger (spark, flash, number: a stranger's hit is not heard, SOUND.md 6), and on the
/// own body (spark, flash, the number lost, the red edge, the hurt).
#[test]
fn a_hit_is_shown_on_the_drawn_strike_once() {
    let (mut all, mut all_wrong) = (0, 0);
    for target in [Target::Known, Target::Unknown, Target::Own] {
        let mut wrong = Vec::new();
        let mut counted = 0;
        for before in [true, false] {
            every_other_case(Some(Hit { target, before }), |which, found| {
                counted += 1;
                let why = found.shown.wrong(target, found.moments.reached);
                // (Another's blow is no link of the own hand's chain: MODES.md 4.6.)
                let combo = (found.counted != 0)
                    .then(|| format!("the combo counter counted {}", found.counted));
                if let Some(why) = why.or(found.moments.wrong()).or(combo) {
                    let word = if before { "before" } else { "after" };
                    wrong.push(format!(
                        "{which}, the word {word} its tick's snapshot; {why}"
                    ));
                }
            });
        }
        say(&format!("a hit on {target:?}"), counted, &wrong, "");
        (all, all_wrong) = (all + counted, all_wrong + wrong.len());
    }
    assert_eq!(all_wrong, 0, "{all_wrong} of {all} cases of a hit wrong");
}

/// FEEL.md 3.5, 9: the own hand's blow is shown as the zone's word of it comes, a round
/// trip after its drawn strike and before the struck body's drawn reaction (its stagger,
/// its health), in every form at once, once.
#[test]
fn the_own_hit_is_shown_as_its_word_comes() {
    let mut wrong = Vec::new();
    let mut counted = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        let (mut after_strike, mut before_reaction, mut whole) =
            (Vec::new(), Vec::new(), Vec::new());
        for fps in FPS {
            for p in 0..PHASES {
                let found = own_hit_case(rate, fps, p as f32 / PHASES as f32);
                counted += 1;
                let ms = |a: Option<usize>, b: Option<usize>| {
                    a.zip(b)
                        .map(|(a, b)| (b as f32 - a as f32) * 1000.0 / fps)
                        .unwrap_or(f32::NAN)
                };
                after_strike.push(ms(found.strike, found.word));
                before_reaction.push(ms(found.word, found.reaction));
                whole.push(ms(found.strike, found.reaction));
                let order = matches!(
                    (found.strike, found.word, found.reaction),
                    (Some(s), Some(w), Some(r)) if s < w && w < r
                );
                let why = found.shown.wrong(Target::Known, found.word);
                // The combo counter is one of the word's forms (FEEL.md 3.5): on its frame.
                let combo = (found.counted != found.word || found.combo != 1).then(|| {
                    format!(
                        "the combo counter counted {} on frame {}",
                        found.combo,
                        frame_of(found.counted)
                    )
                });
                let why = why.or(combo);
                if let Some(why) = why.or((!order).then(|| "out of order".to_string())) {
                    wrong.push(format!(
                        "own hand, {hz} Hz, sword, {fps} fps, phase {p}: strike at frame {}, \
                         word {}, reaction {}; {why}",
                        frame_of(found.strike),
                        frame_of(found.word),
                        frame_of(found.reaction)
                    ));
                }
            }
        }
        let span = |v: &[f32]| {
            let lo = v.iter().copied().fold(f32::INFINITY, f32::min);
            let hi = v.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            format!("{lo:.1} to {hi:.1} ms")
        };
        println!(
            "own hand at {hz} Hz: the word {} after the drawn strike, the struck body's \
             reaction {} after the word, {} after the strike",
            span(&after_strike),
            span(&before_reaction),
            span(&whole)
        );
    }
    verdict("the own hand's hit", counted, &wrong, "");
}

/// FEEL.md 3.4: the own bolt's impact is heard on the frame its drawn flight ends, where it
/// met the world or a body in this client's picture or where the zone's bolt stopped
/// before its time was up, and once: the zone's copy of a shot the prediction made is
/// silent as it goes, as it is when it comes. A flight that runs out in the air is not
/// heard. The own hand's hit on a body is shown on the same frame (rule 5), the HUD's combo
/// counter with it (AP5, 2026-12-24: it was counted as the word came, frames before).
#[test]
fn the_own_bolt_is_heard_where_its_drawn_flight_ends() {
    let mut wrong = Vec::new();
    let mut counted = 0;
    // How many frames (and milliseconds) the word of the hit came before the drawn bolt ended
    // on the body: what the combo counter was early by when it counted on the word's coming.
    let mut early: Vec<(i64, f32)> = Vec::new();
    for end in [End::Wall, End::Body, End::Unseen, End::Air] {
        for rate in [TickRate::COMBAT, TickRate::TOWN] {
            let hz = rate.hz();
            for fps in FPS {
                for p in 0..PHASES {
                    let found = own_bolt_case(rate, fps, p as f32 / PHASES as f32, end);
                    counted += 1;
                    let fine = match end {
                        End::Air => found.impacts == 0 && found.combo == 0,
                        End::Body => {
                            found.impacts == 1
                                && found.impact == found.ended
                                && found.hit == found.ended
                                && found.counted == found.ended
                                && found.combo == 1
                        }
                        End::Wall | End::Unseen => {
                            found.impacts == 1 && found.impact == found.ended && found.combo == 0
                        }
                    };
                    if let (End::Body, Some(w), Some(e)) = (end, found.word, found.ended) {
                        let frames = e as i64 - w as i64;
                        early.push((frames, frames as f32 * 1000.0 / fps));
                    }
                    if !fine {
                        wrong.push(format!(
                            "own bolt, {end:?}, {hz} Hz, {fps} fps, phase {p}: drawn to frame \
                             {}, impact {}, {} impacts, hit {}, the word came on {}, the combo \
                             counted {} on {}",
                            frame_of(found.ended),
                            frame_of(found.impact),
                            found.impacts,
                            frame_of(found.hit),
                            frame_of(found.word),
                            found.combo,
                            frame_of(found.counted)
                        ));
                    }
                }
            }
        }
    }
    let before = early.iter().filter(|(f, _)| *f > 0).count();
    let (lo, hi) = early.iter().fold((i64::MAX, i64::MIN), |(lo, hi), (f, _)| {
        (lo.min(*f), hi.max(*f))
    });
    let (lo_ms, hi_ms) = early
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), (_, ms)| {
            (lo.min(*ms), hi.max(*ms))
        });
    println!(
        "own bolt on a body: the word came {lo} to {hi} frames ({lo_ms:.1} to {hi_ms:.1} ms) before \
         the drawn bolt ended, in {before} of {} cases before it",
        early.len()
    );
    verdict("the own bolt", counted, &wrong, "");
}

/// FEEL.md 3.1, however long the zone has been up (the first review's F1, 2026-12-24):
/// the cases of another body's strike, and of its hit on a body whose health the wire
/// carries, in a zone of every age of `AGES`. The picture takes the render tick as a
/// double (`others_at(seen.at)`); the words and the sound took the whole tick as a single
/// (`Seen::t`, `Told::due`, `read_tracks`), which holds every whole tick only to 2^24:
/// from there the swing was heard and its hit shown a tick, then up to three, before the
/// frame that drew it.
#[test]
fn a_zone_days_old_strikes_in_one_frame() {
    let mut failed = 0;
    for (base, age) in AGES {
        let (mut counted, mut wrong) = (0, Vec::new());
        every_other_case_from(base, None, |which, found| {
            counted += 1;
            if let Some(why) = found.moments.wrong() {
                wrong.push(format!("{which}; {why}"));
            }
        });
        let shown = &wrong[..wrong.len().min(6)];
        say(&format!("another body's strike, {age}"), counted, shown, "");
        println!("  ({} of {counted} wrong)", wrong.len());
        failed += wrong.len();
        let (mut counted, mut wrong) = (0, Vec::new());
        let hit = Hit {
            target: Target::Known,
            before: true,
        };
        every_other_case_from(base, Some(hit), |which, found| {
            counted += 1;
            let why = found.shown.wrong(Target::Known, found.moments.reached);
            if let Some(why) = why.or(found.moments.wrong()) {
                wrong.push(format!("{which}; {why}"));
            }
        });
        let shown = &wrong[..wrong.len().min(6)];
        say(&format!("a hit on a known body, {age}"), counted, shown, "");
        println!("  ({} of {counted} wrong)", wrong.len());
        failed += wrong.len();
    }
    assert_eq!(
        failed, 0,
        "{failed} cases wrong in a zone that has been up for days"
    );
}

// The strike test in bad weather (the first review's F4, 2026-12-24). The cases of another
// body's blow and its hit, drawn as `App::seen` draws (through `Shown`, the picture at the
// render tick, the words and the sound at the whole tick it has reached), with snapshots
// lost, late and out of order and the word late. What is asked is what must hold in any
// weather: one slash and one strike's sound a blow at most, both or neither, in one frame
// with the clip's strike; the hit shown once; the render tick never going back. And in the
// eight weathers of `WEATHERS`, FEEL.md 3.5: the hit not shown before its striker's drawn
// strike. `WORSE` are weathers in which that gives way, and say by how much.

/// What the wire does to a case. `k` is the case's tick, `s` the swing's.
#[derive(Clone, Copy)]
struct Weather {
    name: &'static str,
    lost: fn(u32, u32) -> bool,
    /// Seconds more on its way, for the snapshot of tick `k`.
    late: fn(u32, u32) -> f32,
    /// Seconds more on its way, for the word.
    word_late: f32,
}

fn mixed(k: u32) -> u32 {
    let mut h = k.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 12)
}

const WEATHERS: [Weather; 8] = [
    Weather {
        name: "fair",
        lost: |_, _| false,
        late: |_, _| 0.0,
        word_late: 0.0,
    },
    Weather {
        name: "jitter to 30 ms",
        lost: |_, _| false,
        late: |k, _| (mixed(k) % 31) as f32 / 1000.0,
        word_late: 0.0,
    },
    Weather {
        name: "one snapshot in five lost",
        lost: |k, _| k > 1 && mixed(k).is_multiple_of(5),
        late: |_, _| 0.0,
        word_late: 0.0,
    },
    Weather {
        name: "the swing's snapshot lost",
        lost: |k, s| k == s,
        late: |_, _| 0.0,
        word_late: 0.0,
    },
    Weather {
        name: "three lost round the swing",
        lost: |k, s| (s - 1..=s + 1).contains(&k),
        late: |_, _| 0.0,
        word_late: 0.0,
    },
    Weather {
        name: "every fourth snapshot after the next",
        lost: |_, _| false,
        late: |k, _| if k.is_multiple_of(4) { 0.025 } else { 0.0 },
        word_late: 0.0,
    },
    Weather {
        name: "the word 150 ms late",
        lost: |_, _| false,
        late: |_, _| 0.0,
        word_late: 0.150,
    },
    Weather {
        name: "the snapshots 60 ms later from just before the swing",
        lost: |_, _| false,
        late: |k, s| if k + 2 >= s { 0.060 } else { 0.0 },
        word_late: 0.0,
    },
];

/// What a case in weather found.
#[derive(Default, Debug)]
struct Weathered {
    slashes: u32,
    slash: Option<usize>,
    cues: u32,
    cue: Option<usize>,
    clip: Option<usize>,
    sparks: u32,
    spark: Option<usize>,
    sounds: u32,
    /// The first frame the striker is drawn in its swing, or in its recovery.
    struck: Option<usize>,
    /// The frame the render tick went back, if it did, and by how much at most.
    back: f64,
}

fn weather_case(o: &Other, w: &Weather) -> Weathered {
    let (rate, pack, dist, id, fps) = (o.rate, o.pack, o.dist, o.id, o.fps);
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let index = pack.find(o.blow).expect("in the pack") as usize;
    let acting = index as u16 + 1;
    let (windup, active, recovery) = blow_ticks(&pack.abilities[index].ability);
    let swing_at = WINDUP_AT + windup;
    let recover_at = swing_at + active;
    let idle_at = recover_at + recovery;
    let end = idle_at + 30;
    let stance = |k: u32| match k {
        k if k < WINDUP_AT => anim::IDLE,
        k if k < swing_at => anim::WINDUP,
        k if k < recover_at => anim::SWING,
        k if k < idle_at => anim::RECOVER,
        _ => anim::IDLE,
    };
    let listed = |k: u32, who: u32| k == 1 || band_scheduled(rate, k, who, dist);
    let target_x = dist - 40.0;
    let health_at = |k: u32| if k >= swing_at { 100 - AMOUNT } else { 100 };
    let target_of = |k: u32| EntityState {
        health: Some(health_at(k)),
        ..record(TARGET_ID, 3, target_x, anim::IDLE, 0)
    };
    let at = Vec3::new(target_x, 0.0, 32.0);
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    // What comes, and when: the snapshots that are not lost, the word just before its
    // tick's snapshot would have come in fair weather.
    #[derive(Clone, Copy, PartialEq)]
    enum Comes {
        Snapshot(u32),
        Word,
    }
    let mut comes: Vec<(f32, Comes)> = (1..=end)
        .filter(|&k| !(w.lost)(k, swing_at))
        .map(|k| {
            (
                k as f32 * dt + LATENCY + (w.late)(k, swing_at),
                Comes::Snapshot(k),
            )
        })
        .collect();
    if o.hit.is_some() {
        comes.push((
            swing_at as f32 * dt + LATENCY - 0.0005 + w.word_late,
            Comes::Word,
        ));
    }
    comes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut comes = comes.into_iter().peekable();
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::default();
    let mut scene = heard_scene(dt);
    let mut told = Told::default();
    let mut mesh = FxMesh::default();
    let mut combo: Combo = (0, None);
    let mut shown_tick = gm_net::client::Shown::default();
    let mut found = Weathered::default();
    // The zone's record of each body as the last listed tick whose snapshot was not lost
    // had it: a tick the band does not list carries the baseline's record, and a lost
    // snapshot is never a baseline.
    let mut carried = record(id, 2, dist, anim::IDLE, 0);
    let mut carried_target = target_of(1);
    let mut sent = 1;
    let mut arrived = 0.0;
    let mut last_at = f64::NEG_INFINITY;
    let mut was = anim::IDLE;
    for frame in 0.. {
        let now = o.phase + frame as f32 * frame_dt;
        if now > end as f32 * dt + LATENCY + 0.8 {
            break;
        }
        while let Some(&(when, what)) = comes.peek() {
            if when > now {
                break;
            }
            comes.next();
            match what {
                Comes::Word => told.push(word_of(&c, id, TARGET_ID, at)),
                Comes::Snapshot(k) => {
                    // The zone's records up to this tick, in the zone's order.
                    while sent <= k {
                        if !(w.lost)(sent, swing_at) {
                            if listed(sent, id) {
                                carried = record(id, 2, dist, stance(sent), acting);
                            }
                            if listed(sent, TARGET_ID) {
                                carried_target = target_of(sent);
                            }
                        }
                        sent += 1;
                    }
                    // (One that comes after a newer one is stale: the client drops it.)
                    let (body, hurt) = if k + 1 == sent {
                        (carried, carried_target)
                    } else {
                        (record(id, 2, dist, stance(k), acting), target_of(k))
                    };
                    c.on_snapshot(&world, &snapshot(&c, k, Some(100), &[body, hurt]))
                        .expect("a snapshot");
                    arrived = when;
                }
            }
        }
        if c.newest_tick == 0 {
            continue;
        }
        // `App::seen`.
        let extra = (now - arrived) / dt;
        let at_tick = shown_tick.after(frame_dt, c.wanted_tick(extra), c.newest_tick, rate);
        found.back = found.back.max(last_at - at_tick);
        last_at = at_tick;
        let t = at_tick.floor() as u32;
        effects.begin(frame_dt);
        let others = c.others_at(at_tick);
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let own = OwnSpot::of(feet, false);
        told_step(
            &mut told,
            &c,
            t,
            rate,
            &others,
            own,
            &mut effects,
            &mut scene,
            &mut combo,
        );
        for e in &others {
            let acted = (e.acting as usize)
                .checked_sub(1)
                .and_then(|i| pack.abilities.get(i));
            effects.fighter(
                &Fighter {
                    key: e.id,
                    feet: e.pos + Vec3::Z * Hull::Player.mins().z,
                    chest: crate::fx::chest_of(false),
                    yaw: e.yaw,
                    anim: e.anim,
                    swing: acted.and_then(|d| swing_of(&d.ability, dt)),
                    side: Side::Foe,
                    health: e.health,
                },
                &mut mesh,
            );
        }
        let e = others.iter().find(|e| e.id == id).expect("in sight");
        let acted = (e.acting as usize)
            .checked_sub(1)
            .and_then(|i| pack.abilities.get(i));
        mark(&mut found.slash, frame, effects.slashed > 0);
        found.slashes = effects.slashed;
        let strikes = e.anim == anim::SWING || (was == anim::WINDUP && e.anim == anim::RECOVER);
        mark(&mut found.struck, frame, strikes && was != anim::SWING);
        was = e.anim;
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: acted.map(|d| Act::of(&d.ability, dt)),
            ..Motion::NONE
        };
        let pose =
            animator.advance_motion(e.anim, false, frame_dt, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
        mark(&mut found.clip, frame, past_strike(&pose));
        read_tracks(&mut scene, c.tracks(), t, &|_, _| false);
        let anims = std::mem::take(&mut c.own_anims);
        let me = OwnNow {
            id: OWN_ID,
            pos: c.mover.mv.origin,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        scene.own(now, me, &anims, &[]);
        let heard: Vec<Cue> = scene.take(Vec3::ZERO).iter().map(|h| h.cue).collect();
        let swings = heard.iter().filter(|c| **c == Cue::Swing).count() as u32;
        mark(&mut found.cue, frame, swings > 0);
        found.cues += swings;
        let hits = heard.iter().filter(|c| **c == Cue::Hit).count() as u32;
        found.sounds += hits;
        mesh.clear();
        effects.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        effects.end();
        mark(&mut found.spark, frame, effects.sparked > 0);
        found.sparks = effects.sparked;
        c.prune(at_tick);
    }
    found
}

/// Weathers in which a hit is shown before its striker's drawn strike (FEEL.md 3.5: where
/// the rule gives way): the client has no sign of the strike when the word is due. The
/// word's stamp, the newest snapshot tick as it came, is early by more than the hold's
/// count where the snapshots before it are late or lost; or the strike's sample comes
/// later than the count and the render delay together.
const WORSE: [Weather; 4] = [
    Weather {
        name: "the snapshots 120 ms later from just before the swing",
        lost: |_, _| false,
        late: |k, s| if k + 2 >= s { 0.120 } else { 0.0 },
        word_late: 0.0,
    },
    Weather {
        name: "every snapshot 120 ms late",
        lost: |_, _| false,
        late: |_, _| 0.120,
        word_late: 0.0,
    },
    Weather {
        name: "every snapshot of the wind-up lost",
        lost: |k, s| (WINDUP_AT..s).contains(&k),
        late: |_, _| 0.0,
        word_late: 0.0,
    },
    Weather {
        name: "nine lost from the swing's on",
        lost: |k, s| (s..s + 9).contains(&k),
        late: |_, _| 0.0,
        word_late: 0.0,
    },
];

/// FEEL.md 3.1 to 3.3 and 3.5 in the eight weathers: one strike moment, the hit shown
/// once, and never before its striker's drawn strike.
#[test]
fn the_strike_holds_in_bad_weather() {
    let failed: usize = WEATHERS.iter().map(|w| weather_wrong(w, true)).sum();
    assert_eq!(failed, 0, "{failed} cases wrong in bad weather");
}

/// What holds in any weather holds in the worse ones too; how often and by how much a hit
/// is shown before its striker's drawn strike there is said, not asked (FEEL.md 3.5, 9).
#[test]
fn the_strike_is_one_moment_in_worse_weather() {
    let failed: usize = WORSE.iter().map(|w| weather_wrong(w, false)).sum();
    assert_eq!(failed, 0, "{failed} cases wrong in worse weather");
}

/// How many of a weather's cases went wrong, each said by its kind; with `never_early`, a
/// hit shown before its striker's drawn strike is wrong too, else it is only counted.
fn weather_wrong(w: &Weather, never_early: bool) -> usize {
    let (mut counted, mut wrong) = (0, Vec::new());
    // What went wrong, by kind.
    let mut kinds: std::collections::BTreeMap<&str, u32> = Default::default();
    // The hit before the drawn strike: by rate and band, how many of how many, and by
    // how many milliseconds at most.
    let mut early: std::collections::BTreeMap<(u32, &str), (u32, u32, f32)> = Default::default();
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        let pack = test_content::pack(rate);
        for (band, dist) in BANDS {
            let interval = gm_net::bands::band_interval(rate, dist);
            for id in 2..2 + interval {
                for blow in BLOWS {
                    for fps in FPS {
                        for p in 0..PHASES {
                            let phase = p as f32 / (PHASES as f32 * fps);
                            let hit = Some(Hit {
                                target: Target::Known,
                                before: true,
                            });
                            let o = Other {
                                rate,
                                pack: &pack,
                                blow,
                                dist,
                                id,
                                fps,
                                phase,
                                hit,
                                base: 0,
                            };
                            let f = weather_case(&o, w);
                            counted += 1;
                            let mut why = Vec::new();
                            if f.slashes > 1 {
                                why.push("two slashes");
                            }
                            if f.cues > 1 {
                                why.push("two strike sounds");
                            }
                            if (f.slashes == 0) != (f.cues == 0) {
                                why.push("a slash without its sound or a sound without its slash");
                            }
                            if f.slashes == 1 && f.cues == 1 && f.slash != f.cue {
                                why.push("the slash and the sound in two frames");
                            }
                            if f.slashes == 1 && f.clip != f.slash {
                                why.push("the clip's strike off the slash's frame");
                            }
                            if f.sparks != 1 {
                                why.push(if f.sparks == 0 {
                                    "the hit never shown"
                                } else {
                                    "the hit shown twice"
                                });
                            }
                            if f.sounds > 1 {
                                why.push("the hit heard twice");
                            }
                            if f.back > 0.0 {
                                why.push("the render tick went back");
                            }
                            let of = early.entry((hz, band)).or_default();
                            of.1 += 1;
                            if let (Some(spark), Some(struck)) = (f.spark, f.struck)
                                && spark < struck
                            {
                                if never_early {
                                    why.push("the hit shown before the drawn strike");
                                }
                                of.0 += 1;
                                of.2 = of.2.max((struck - spark) as f32 * 1000.0 / fps);
                            }
                            for k in &why {
                                *kinds.entry(k).or_default() += 1;
                            }
                            if !why.is_empty() {
                                wrong.push(format!(
                                    "{hz} Hz, {band} band (id {id}), {blow}, {fps} fps, phase \
                                         {p}: {}; {f:?}",
                                    why.join(", ")
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    println!(
        "weather \"{}\": {counted} cases, {} wrong",
        w.name,
        wrong.len()
    );
    for (k, n) in &kinds {
        println!("    {n:4} x {k}");
    }
    for ((hz, band), (n, of, ms)) in &early {
        if *n > 0 {
            println!(
                "      {hz} Hz, {band} band: the hit shown before the drawn strike in {n} of \
                     {of}, up to {ms:.0} ms before"
            );
        }
    }
    for line in wrong.iter().take(1) {
        println!("    e.g. {line}");
    }
    wrong.len()
}

/// The own blow whose script the zone stops (FEEL.md 3.3; the first review). The primary is
/// pressed as in `own_case`; the zone's snapshot that acknowledges the press's tick comes
/// `after` client ticks after the press and says that no script runs (a refusal), or that
/// the body is staggered. Before the strike: no slash, no clip's strike, no sound. After
/// it: each once, in one frame.
fn own_stopped_case(
    rate: TickRate,
    fps: f32,
    phase: f32,
    after: u32,
    staggered: bool,
) -> (Moments, u32, u32) {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[]))
        .expect("a snapshot");
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::default();
    let mut scene = heard_scene(dt);
    let mut mesh = FxMesh::default();
    let mut moments = Moments::default();
    let mut accumulator = phase * dt;
    let mut strike: Option<u32> = None;
    let mut cues = 0;
    let mut said = false;
    for frame in 0..(4.0 * fps) as usize {
        let now = frame as f32 * frame_dt;
        accumulator += frame_dt.min(0.25);
        let mut steps = 0;
        let mut actions: Vec<(u32, Action)> = Vec::new();
        while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let tick = c.tick + 1;
            let held = (WINDUP_AT..WINDUP_AT + 6).contains(&tick);
            let input = Input {
                buttons: if held { buttons::PRIMARY } else { 0 },
                ..Input::default()
            };
            c.local_tick(&world, input);
            actions.extend(c.actions.iter().map(|a| (c.tick, *a)));
            accumulator -= dt;
            steps += 1;
        }
        for (_, a) in &actions {
            if let Action::Swing { active_from, .. } = a {
                strike = strike.or(Some(*active_from));
            }
        }
        // The zone's word, once: it ran the press's tick and no script runs.
        if !said && c.tick >= WINDUP_AT + after {
            said = true;
            let mut s = Snapshot::new(2);
            s.last_input_tick = WINDUP_AT + 1;
            s.own = OwnState {
                stamina: c.sheet.derived.stamina as u16,
                focus: c.sheet.derived.focus as u16,
                ..OwnState::default()
            };
            let stance = if staggered { anim::STAGGER } else { anim::IDLE };
            s.entities = vec![EntityState {
                health: Some(100),
                ..record(OWN_ID, 1, 0.0, stance, 0)
            }];
            s.normalize(None);
            c.on_snapshot(&world, &s.encode(None)).expect("a snapshot");
        }
        effects.begin(frame_dt);
        let own_anim = own_anim_of(&c);
        let script = own_script_of(&c);
        effects.fighter(
            &Fighter {
                key: OWN,
                feet: c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z,
                chest: crate::fx::chest_of(false),
                yaw: c.mover.yaw,
                anim: own_anim,
                swing: script.and_then(|(ability, _)| swing_of(ability, dt)),
                side: Side::Own,
                health: Some(100),
            },
            &mut mesh,
        );
        mark(&mut moments.slash, frame, effects.slashed > 0);
        effects.end();
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: script.map(|(ability, _)| Act::of(ability, dt)),
            ..Motion::NONE
        };
        let pose = animator.advance_motion(
            own_anim,
            false,
            frame_dt,
            Vec3::ZERO,
            0.0,
            29.0,
            0.0,
            &motion,
        );
        mark(&mut moments.clip, frame, past_strike(&pose));
        let me = OwnNow {
            id: OWN_ID,
            pos: c.mover.mv.origin,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        let anims = std::mem::take(&mut c.own_anims);
        scene.own(now, me, &anims, &actions);
        scene.predicted(c.tick, c.mover.script.map(|s| s.ability));
        let heard = scene.take(Vec3::ZERO);
        let swings = heard.iter().filter(|h| h.cue == Cue::Swing).count() as u32;
        mark(&mut moments.cue, frame, swings > 0);
        cues += swings;
        let reached = strike.is_some_and(|s| gm_core::sim::tick_delta(c.tick, s) >= 0);
        mark(&mut moments.reached, frame, reached);
    }
    assert!(strike.is_some(), "the press swung");
    (moments, effects.slashed, cues)
}

#[test]
fn the_own_blow_stopped_before_its_strike_never_struck() {
    let mut wrong = Vec::new();
    let mut counted = 0;
    let mut struck_cases = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        // The sword's wind-up, in ticks of the rate: the zone's word comes within it, on
        // the strike's tick and after it.
        let pack = test_content::pack(rate);
        let index = pack.find("sword").expect("in the pack") as usize;
        let (windup, active, _) = blow_ticks(&pack.abilities[index].ability);
        for staggered in [false, true] {
            for after in 2..windup + active + 4 {
                for fps in FPS {
                    for p in 0..PHASES {
                        let (m, slashes, cues) =
                            own_stopped_case(rate, fps, p as f32 / PHASES as f32, after, staggered);
                        counted += 1;
                        // (A staggered body's own pose turns the arm the made-up clip's
                        // strike is read from: the clip is asked only of a refusal.)
                        let clip = if staggered { m.slash } else { m.clip };
                        let struck = m.slash.is_some() || m.cue.is_some() || clip.is_some();
                        let fine = if struck {
                            slashes == 1 && cues == 1 && m.slash == m.cue && clip == m.slash
                        } else {
                            slashes == 0 && cues == 0
                        };
                        struck_cases += struck as usize;
                        if !fine {
                            wrong.push(format!(
                                "{hz} Hz, {fps} fps, phase {p}, the zone's word {after} ticks after \
                                 the press (wind-up {windup}), staggered {staggered}: {slashes} \
                                 slashes at {}, {cues} sounds at {}, the clip's strike at {}",
                                frame_of(m.slash),
                                frame_of(m.cue),
                                frame_of(m.clip)
                            ));
                        }
                    }
                }
            }
        }
    }
    let more = format!("; {struck_cases} struck before the zone's word came, the rest never");
    say(
        "the own blow stopped",
        counted,
        &wrong[..wrong.len().min(12)],
        &more,
    );
    assert!(wrong.is_empty(), "{} of {counted} cases wrong", wrong.len());
}
