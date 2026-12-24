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
const OWN_ID: u32 = 1;
/// The body a blow lands on, when it is not the own one; and what the blow takes.
const TARGET_ID: u32 = 90;
const AMOUNT: u16 = 20;

/// The made-up hold of the made-up clips.
const BLADE: u8 = 1;

/// A blow's clip that stands still to its strike mark (frame 10) and turns the right upper
/// arm nine degrees a frame after it (270 degrees a second of the clip: stretched over the
/// sword's active ticks, 1,440 a second drawn at 64 Hz and 900 at 20 Hz, a cut's speed), its
/// active part to frame 20 and its recovery to 40, and an idle that stands still: the first
/// frame whose drawn pose has turned by a degree (`past_strike`) is the frame the clip is
/// seen to have passed its strike, through the fades between stances.
fn made_up_set() -> ClipSet {
    let frames = |n: usize, still_to: usize| {
        let mut data = Vec::new();
        for f in 0..n {
            let mut rot = [Quat::IDENTITY; DRIVEN];
            let turned = f.saturating_sub(still_to) as f32 * 9.0;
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

/// Whether a pose of the made-up blow is seen to have passed its strike mark: the arm,
/// still until then, has turned by a degree or more. (Review RA1, F5: "any turn at all"
/// passed a fade's first frame of a few hundredths of a degree, so the clip could not be
/// seen to come a frame late.)
fn past_strike(p: &Pose) -> bool {
    let q = p.rot[UPPER_ARM_R];
    2.0 * q.w.abs().min(1.0).acos() >= 1.0_f32.to_radians()
}

/// Whether the frame's mesh draws a blade: a vertex at chest height at the reach of the
/// striker's arc (the slash's band and its light, `Effects::draw`), not only the floor's
/// wedge. (Review RA1, F5: the test counted the slashes made, `Effects::slashed`, and a
/// slash made at age 0 drew nothing of its blade in its first frame.)
fn blade_drawn(mesh: &FxMesh, feet: Vec3, reach: f32) -> bool {
    mesh.verts.iter().any(|v| {
        let p = Vec3::from(v.pos);
        let flat = (p - feet).truncate().length();
        p.z - feet.z > 20.0 && (reach * 0.7 - 0.5..=reach + 0.5).contains(&flat)
    })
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
    /// RA1: the blow staggers the body it lands on (the zone's word on the own body's
    /// stance, from the blow's tick, for `STAGGER_MS`).
    staggers: bool,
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
    snapshot_as(c, tick, own, anim::IDLE, others)
}

/// RA1: the same, the own body in the stance the zone says.
fn snapshot_as(
    c: &ClientState,
    tick: u32,
    own: Option<u16>,
    own_stance: u8,
    others: &[EntityState],
) -> Vec<u8> {
    let mut s = Snapshot::new(tick);
    s.own = OwnState {
        stamina: c.sheet.derived.stamina as u16,
        focus: c.sheet.derived.focus as u16,
        ..OwnState::default()
    };
    s.entities = own
        .map(|health| EntityState {
            health: Some(health),
            ..record(OWN_ID, 1, 0.0, own_stance, 0)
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
    t: f32,
    rate: TickRate,
    others: &[RenderEntity],
    own: OwnSpot,
    effects: &mut Effects,
    scene: &mut Scene,
    combo: &mut Combo,
) {
    let hold = gm_net::bands::band_interval(rate, f32::INFINITY);
    let stance = |id: u32| others.iter().find(|e| e.id == id).map(|e| e.anim);
    let due = told.due(t, OWN_ID, hold, stance, |at| effects.inbound(at));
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
    /// RA1: the first frame the own body is drawn staggered, its `stagger` is heard, and
    /// the own health the HUD's bar reads (`ClientState::own_health`) is down.
    own_staggered: Option<usize>,
    own_stagger_heard: Option<usize>,
    own_bar_down: Option<usize>,
    /// The frame the zone's word of the hit came in: a blow on the own body is shown then
    /// (FEEL.md 3.5, review RA1 F2).
    told_at: Option<usize>,
}

/// One case of another body: its blow sampled in its band with the phase of its id, drawn
/// at its frame rate with the first snapshot `phase` of a frame in; with a hit, the blow
/// lands on its target on the swing's tick and the zone says so then.
fn other_case(o: &Other) -> Found {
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
    let reach = swing_of(&pack.abilities[index].ability, dt)
        .expect("a blow")
        .reach;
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
    let (mut own_staggered, mut own_stagger_heard, mut own_bar_down) = (None, None, None);
    // The frame the zone's word of the hit came in.
    let mut told_at = None;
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
            if word_now.is_some() {
                told_at.get_or_insert(frame);
            }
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
            let stagger_ticks = rate.ms_to_ticks(gm_core::matrix::STAGGER_MS);
            let own_stance = if o.hit.is_some_and(|h| h.staggers && h.target == Target::Own)
                && (swing_at..swing_at + stagger_ticks).contains(&next)
            {
                anim::STAGGER
            } else {
                anim::IDLE
            };
            c.on_snapshot(
                &world,
                &snapshot_as(&c, next, Some(own), own_stance, &others),
            )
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
        let t = c.render_tick((now - arrived) / dt);
        effects.begin(frame_dt);
        let others = c.others_at(t);
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let own = OwnSpot::of(feet, false);
        told_step(
            &mut told,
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
        let striker_feet = e.pos + Vec3::Z * Hull::Player.mins().z;
        let acted = (e.acting as usize)
            .checked_sub(1)
            .and_then(|i| pack.abilities.get(i));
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
        mark(&mut own_stagger_heard, frame, heard.contains(&Cue::Stagger));
        mark(&mut own_staggered, frame, own_anim_of(&c) == anim::STAGGER);
        mark(&mut own_bar_down, frame, c.own_health < 100);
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
        mark(
            &mut moments.slash,
            frame,
            blade_drawn(&mesh, striker_feet, reach),
        );
        effects.end();
        if o.hit.is_some() {
            shown.mark(frame, &effects, key, &heard, cue);
        }
        mark(&mut moments.reached, frame, t >= strike as f32);
        c.prune(t);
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
    assert_eq!(ends, Some((strike, shown_as)), "{samples:?}");
    Found {
        moments,
        shown,
        unsampled,
        strike,
        counted: combo.0,
        own_staggered,
        own_stagger_heard,
        own_bar_down,
        told_at,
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
    // The blow's reach, once its script runs (the slash keeps it after).
    let mut reach = 0.0;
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
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let swing = script.and_then(|(ability, _)| swing_of(ability, dt));
        reach = swing.map_or(reach, |s| s.reach);
        effects.fighter(
            &Fighter {
                key: OWN,
                feet,
                chest: crate::fx::chest_of(false),
                yaw: c.mover.yaw,
                anim: own_anim,
                swing,
                side: Side::Own,
                health: Some(100),
            },
            &mut mesh,
        );
        mesh.clear();
        effects.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        mark(&mut moments.slash, frame, blade_drawn(&mesh, feet, reach));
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
        let t = c.render_tick((now - arrived) / dt);
        effects.begin(frame_dt);
        let others = c.others_at(t);
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        told_step(
            &mut told,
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
    /// Gone from the zone's snapshots where `Unseen` is, because its way on left what the own
    /// eye sees (review RA1, F3): no meeting, nothing to hear where it was last seen.
    LeftSight,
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
        End::Unseen | End::LeftSight => 500.0,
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
        let t = c.render_tick((now - arrived) / dt);
        effects.begin(frame_dt);
        let seen = c.others_at(t);
        // `App::own_bolts`, then `App::told`.
        if effects.flying() {
            // (A box world has no PVS: everything is in sight, but where the case says the
            // bolt left it.)
            let in_sight = |p: Vec3| end != End::LeftSight || p.x < 500.0;
            heard_own_bolts(&c, &mut effects, dt, &in_sight);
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
            zone = Some((spawned, t));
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
        c.prune(t);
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
fn every_other_case(hit: Option<Hit>, mut each: impl FnMut(String, &Found)) {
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

/// Review RA1, finding F5 (its test, here through the effects' own calls): FEEL.md 3.2 has
/// the slash made "on the first frame whose tick has reached" the strike, the frame its sound
/// starts in, and that frame draws the blade, at chest height; before 2026-12-24 (AP6a) a
/// slash was made at age 0 and swept by its age, so its first frame drew nothing of it and
/// its blade came a frame on.
#[test]
fn ra1_the_slash_is_drawn_in_the_frame_it_is_made_in() {
    let swing = crate::fx::Swing {
        reach: 72.0,
        arc_deg: 90.0,
        windup: 0.09,
        active: 0.045,
    };
    let body = |anim: u8| Fighter {
        key: 7,
        feet: Vec3::new(100.0, 50.0, 0.0),
        chest: 30.0,
        yaw: 90.0,
        anim,
        swing: Some(swing),
        side: Side::Foe,
        health: None,
    };
    let frame = |fx: &mut Effects, f: &Fighter, dt: f32| {
        let mut mesh = FxMesh::default();
        fx.begin(dt);
        fx.fighter(f, &mut mesh);
        mesh.clear();
        fx.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        fx.end();
        mesh
    };
    for dt in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 144.0] {
        let mut fx = Effects::default();
        frame(&mut fx, &body(anim::WINDUP), dt);
        let made = fx.slashed;
        let first = frame(&mut fx, &body(anim::SWING), dt);
        assert_eq!(
            fx.slashed,
            made + 1,
            "the slash is made in the swing's first frame"
        );
        let second = frame(&mut fx, &body(anim::SWING), dt);
        let feet = body(anim::SWING).feet;
        let at_chest = |m: &FxMesh| m.verts.iter().filter(|v| v.pos[2] > 20.0).count();
        println!(
            "at {:.0} fps: vertices at chest height in the frame the slash is made in: {}, in \
             the next: {}",
            1.0 / dt,
            at_chest(&first),
            at_chest(&second)
        );
        assert!(at_chest(&second) > 0, "the blade is drawn a frame on");
        assert!(
            blade_drawn(&first, feet, swing.reach),
            "the blade is drawn in the frame its slash is made and heard in"
        );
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
            let hit = Hit {
                target,
                before,
                staggers: false,
            };
            every_other_case(Some(hit), |which, found| {
                counted += 1;
                // A blow on the own body is shown as its word comes, with the stagger, the
                // bar and the knock-back the same snapshot brings (FEEL.md 3.5, RA1 F2);
                // another body's on its striker's drawn strike.
                let on = if target == Target::Own {
                    found.told_at
                } else {
                    found.moments.reached
                };
                let why = found.shown.wrong(target, on);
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
    for end in [End::Wall, End::Body, End::Unseen, End::Air, End::LeftSight] {
        for rate in [TickRate::COMBAT, TickRate::TOWN] {
            let hz = rate.hz();
            for fps in FPS {
                for p in 0..PHASES {
                    let found = own_bolt_case(rate, fps, p as f32 / PHASES as f32, end);
                    counted += 1;
                    let fine = match end {
                        End::Air | End::LeftSight => found.impacts == 0 && found.combo == 0,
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

/// RA1 (review, finding F2): a blow of another body that lands on the own body and
/// staggers it, as `a_hit_is_shown_on_the_drawn_strike_once` has it, with the zone's word on
/// the own body's stance and health in the same snapshots. The word's forms (the spark, the
/// number lost, the red edge, the `hurt`) fall on the striker's drawn strike (FEEL.md 3.5);
/// the own body is drawn staggered, its `stagger` is heard and its health bar is down as
/// the snapshot comes, a render delay before. One blow, two moments.
#[test]
fn ra1_a_blow_on_the_own_body_is_one_moment() {
    let mut apart = 0;
    let mut counted = 0;
    let mut spans: std::collections::BTreeMap<(u32, &str), (f32, f32)> = Default::default();
    let hit = Hit {
        target: Target::Own,
        before: true,
        staggers: true,
    };
    every_other_case(Some(hit), |which, found| {
        counted += 1;
        let fps: f32 = FPS
            .into_iter()
            .find(|f| which.contains(&format!("{f} fps")))
            .expect("a frame rate");
        let hz = if which.starts_with("64") { 64 } else { 20 };
        let band = BANDS
            .into_iter()
            .map(|b| b.0)
            .find(|b| which.contains(&format!("{b} band")))
            .expect("a band");
        let (Some(stagger), Some(heard), Some(bar), Some(hurt), Some(edge)) = (
            found.own_staggered,
            found.own_stagger_heard,
            found.own_bar_down,
            found.shown.sound,
            found.shown.edge,
        ) else {
            panic!("{which}: something never came: {:?}", found.shown);
        };
        assert_eq!(
            (stagger, bar),
            (heard, heard),
            "{which}: the own body's own moment"
        );
        assert_eq!(hurt, edge, "{which}: the word's moment");
        let ms = (hurt as f32 - heard as f32) * 1000.0 / fps;
        let span = spans
            .entry((hz, band))
            .or_insert((f32::INFINITY, f32::NEG_INFINITY));
        *span = (span.0.min(ms), span.1.max(ms));
        apart += (hurt != heard) as usize;
    });
    for ((hz, band), (lo, hi)) in &spans {
        println!(
            "a blow on the own body, {hz} Hz, striker in the {band} band: staggered, its \
             stagger heard and its health bar down {lo:.1} to {hi:.1} ms before the spark, \
             the number, the red edge and the hurt"
        );
    }
    assert_eq!(
        apart, 0,
        "{apart} of {counted} blows on the own body shown at two moments"
    );
}

/// RA1 (review, finding F6): the own blow pressed as a dash (a guard, a parry) ends. The
/// zone's word on the own body's stance is a round trip old, and `own_anim_of` draws that
/// word over the predicted script while it says `DASH` (`GUARD`, `PARRY`); the strike's
/// sound goes by the prediction alone (`Scene::predicted`). The primary is pressed at
/// local tick `WINDUP_AT`; every local tick the snapshot that acknowledges the tick `rtt`
/// ticks before comes, saying what the zone's body did on that tick: the dash until the
/// press, then the blow's own stances.
fn own_after_dash_case(rate: TickRate, fps: f32, phase: f32, rtt: u32) -> (Moments, u32, u32) {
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
    // The tick the blow's script began on, and its ability.
    let mut began: Option<(u32, u8)> = None;
    let mut cues = 0;
    let mut zone_tick = 1;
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
            for a in &c.actions {
                if let Action::Swing {
                    ability,
                    active_from,
                    ..
                } = a
                {
                    strike = strike.or(Some(*active_from));
                    began = began.or(Some((c.tick, *ability)));
                }
            }
            // The zone's word on the tick it has run by now: a round trip old.
            let acked = c.tick.saturating_sub(rtt);
            let script = began.and_then(|(at, ability)| {
                let elapsed = acked.checked_sub(at)?;
                let ab = &c.sheet.kit.abilities[ability as usize];
                let (to_swing, active, _) = blow_ticks(ab);
                // (To the end of its swing: the test asks nothing of what comes after.)
                (elapsed < to_swing + active).then(|| gm_core::sim::script_anim(ab, elapsed))
            });
            let over = began.is_some_and(|(at, _)| acked >= at) && script.is_none();
            if acked >= 1 && !over {
                zone_tick += 1;
                let mut s = Snapshot::new(zone_tick);
                s.last_input_tick = acked;
                // (The zone's body has paid for the blow from the tick it began on.)
                let paid = script.is_some();
                s.own = OwnState {
                    stamina: if paid {
                        c.mover.stamina
                    } else {
                        c.sheet.derived.stamina
                    } as u16,
                    focus: c.sheet.derived.focus as u16,
                    ..OwnState::default()
                };
                let mut own = EntityState {
                    health: Some(100),
                    ..record(OWN_ID, 1, 0.0, script.unwrap_or(anim::DASH), 0)
                };
                if script.is_some() {
                    own.flags |= flags::SCRIPT;
                }
                s.entities = vec![own];
                s.normalize(None);
                c.on_snapshot(&world, &s.encode(None)).expect("a snapshot");
            }
            accumulator -= dt;
            steps += 1;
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
        let _ = (&set, &mut animator);
    }
    assert!(strike.is_some(), "the press swung");
    (moments, effects.slashed, cues)
}

#[test]
fn ra1_the_own_blow_after_a_dash_is_drawn_as_it_is_heard() {
    let mut wrong = 0;
    let mut counted = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        let dt = rate.dt();
        let pack = test_content::pack(rate);
        let index = pack.find("sword").expect("in the pack") as usize;
        let (windup, _, _) = blow_ticks(&pack.abilities[index].ability);
        for rtt_ms in [40.0_f32, 80.0, 120.0, 160.0, 200.0, 250.0] {
            let rtt = (rtt_ms / 1000.0 / dt).round().max(1.0) as u32;
            let (mut cases, mut late, mut never, mut worst) = (0, 0, 0, 0.0_f32);
            for fps in FPS {
                for p in 0..PHASES {
                    let (m, slashes, cues) =
                        own_after_dash_case(rate, fps, p as f32 / PHASES as f32, rtt);
                    cases += 1;
                    assert_eq!(cues, 1, "the strike is heard once");
                    assert_eq!(m.cue, m.reached, "on the frame its tick is reached");
                    match (m.slash, m.cue) {
                        (Some(s), Some(c)) if s == c && slashes == 1 => {}
                        (Some(s), Some(c)) => {
                            late += 1;
                            worst = worst.max((s as f32 - c as f32) * 1000.0 / fps);
                        }
                        _ => never += 1,
                    }
                }
            }
            println!(
                "{hz} Hz, the sword (wind-up {windup} ticks, {:.0} ms), a round trip of {rtt} \
                 ticks ({:.0} ms): of {cases} blows heard at their strike, the slash a frame or \
                 more after its sound in {late} (up to {worst:.0} ms), never made in {never}",
                windup as f32 * dt * 1000.0,
                rtt as f32 * dt * 1000.0
            );
            counted += cases;
            wrong += late + never;
        }
    }
    assert_eq!(
        wrong, 0,
        "{wrong} of {counted} own blows heard without their slash on the frame"
    );
}
