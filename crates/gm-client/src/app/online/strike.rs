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
//! 3, rules 1 to 3).

use super::*;
use glam::Quat;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Action, Input, anim, buttons, test_content};
use gm_model::anim::{Act, Animator, Motion};
use gm_model::clips::{Clip, ClipSet, DRIVEN, Play, hold, pack_frame};
use gm_model::pose::Pose;
use gm_model::rig::bone::UPPER_ARM_R;
use gm_net::bands::band_scheduled;
use gm_net::quant;
use gm_net::snapshot::{EntityState, OwnState, Snapshot, flags};

use crate::fx::{Effects, Fighter, FxMesh, Side};
use crate::sound::cues::{OwnNow, Scene};
use crate::sound::read_tracks;
use crate::sound::synth::Cue;

/// The frame rates the blow is drawn at.
const FPS: [f32; 3] = [30.0, 60.0, 144.0];
/// The update bands (PROTOCOL.md 5), by the body's distance from the eye: every tick to
/// 512 units, every second combat tick to 1,536, every sixth beyond.
const BANDS: [(&str, f32); 3] = [("near", 300.0), ("half", 1000.0), ("far", 2500.0)];
/// Where in a frame the first snapshot lands: so many offsets, a frame apart in all.
const PHASES: usize = 7;
/// A snapshot is this long on its way, every one alike (no jitter, no loss).
const LATENCY: f32 = 0.040;
/// The blows: the sword's swing is 4 ticks at 64 Hz and 2 at 20 Hz, the dagger's 3 and 1.
const BLOWS: [&str; 2] = ["sword", "dagger"];
/// The tick the other body's wind-up begins at; the own body presses at this local tick.
const WINDUP_AT: u32 = 40;
const OWN_ID: u32 = 1;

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

impl Moments {
    fn mark(at: &mut Option<usize>, frame: usize, now: bool) {
        if now && at.is_none() {
            *at = Some(frame);
        }
    }

    /// What is wrong: nothing when the three fall on the frame the tick reached.
    fn wrong(&self) -> Option<String> {
        let fine = self.reached.is_some()
            && self.clip == self.reached
            && self.slash == self.reached
            && self.cue == self.reached;
        (!fine).then(|| {
            let at = |m: Option<usize>| m.map_or("never".to_string(), |f| f.to_string());
            format!(
                "reached at frame {}, clip {}, slash {}, cue {}",
                at(self.reached),
                at(self.clip),
                at(self.slash),
                at(self.cue)
            )
        })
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

/// A full snapshot of `tick`: the own body and what else is listed.
fn snapshot(c: &ClientState, tick: u32, others: &[EntityState]) -> Vec<u8> {
    let mut s = Snapshot::new(tick);
    s.own = OwnState {
        stamina: c.sheet.derived.stamina as u16,
        focus: c.sheet.derived.focus as u16,
        ..OwnState::default()
    };
    s.entities = std::iter::once(record(OWN_ID, 1, 0.0, anim::IDLE, 0))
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

/// One case of another body: its blow sampled in `band` with the phase of `id`, drawn at
/// `fps` with the first snapshot `phase` of a frame in. Returns what fell when, and
/// whether no sample showed the swing itself (the blow is shorter than the band's
/// interval: the wind-up's next sample is the recovery's).
fn other_case(
    rate: TickRate,
    pack: &ContentPack,
    blow: &str,
    dist: f32,
    id: u32,
    fps: f32,
    phase: f32,
) -> (Moments, bool, u32) {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let index = pack.find(blow).expect("in the pack") as usize;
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
    let listed = |k: u32| k == 1 || band_scheduled(rate, k, id, dist);
    // The strike's sample: the first the band lists from the swing's tick on.
    let strike = (swing_at..).find(|&k| listed(k)).expect("listed some day");
    let unsampled = strike >= recover_at;
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::default();
    let mut scene = Scene::new(dt);
    let mut mesh = FxMesh::default();
    let mut moments = Moments::default();
    let mut carried = record(id, 2, dist, anim::IDLE, 0);
    let mut next = 1;
    let mut arrived = 0.0;
    let mut drawn = None;
    for frame in 0.. {
        let now = phase + frame as f32 * frame_dt;
        if now > end as f32 * dt + LATENCY + 0.5 {
            break;
        }
        while next <= end && next as f32 * dt + LATENCY <= now {
            if listed(next) {
                carried = record(id, 2, dist, stance(next), acting);
            }
            c.on_snapshot(&world, &snapshot(&c, next, &[carried]))
                .expect("a snapshot");
            arrived = next as f32 * dt + LATENCY;
            next += 1;
        }
        if c.newest_tick == 0 {
            continue;
        }
        // The frame, in the client's order (`online_frame`): the render tick from the
        // time since the newest snapshot came, the bodies and their effects, the sound.
        let t = c.render_tick((now - arrived) / dt);
        effects.begin(frame_dt);
        let others = c.others_at(t);
        let e = others.iter().find(|e| e.id == id).expect("in sight");
        let acted = (e.acting as usize)
            .checked_sub(1)
            .and_then(|i| pack.abilities.get(i));
        let was = drawn.replace(e.anim);
        effects.fighter(
            &Fighter {
                key: e.id,
                feet: e.pos + Vec3::Z * Hull::Player.mins().z,
                chest: crate::fx::chest_of(false),
                yaw: e.yaw,
                anim: struck_stance(was, e.anim),
                swing: acted.and_then(|d| swing_of(&d.ability, dt)),
                side: Side::Foe,
                health: e.health,
            },
            &mut mesh,
        );
        // Nothing but a slash lingers in the air here (no hits, bolts or areas).
        mesh.clear();
        effects.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        Moments::mark(&mut moments.slash, frame, !mesh.verts.is_empty());
        effects.end();
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: acted.map(|d| Act::of(&d.ability, dt)),
            ..Motion::NONE
        };
        let pose =
            animator.advance_motion(e.anim, false, frame_dt, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
        Moments::mark(&mut moments.clip, frame, past_strike(&pose));
        read_tracks(&mut scene, c.tracks(), t, &|_, _| false);
        let heard = scene.take(Vec3::ZERO);
        Moments::mark(
            &mut moments.cue,
            frame,
            heard.iter().any(|h| h.cue == Cue::Swing),
        );
        Moments::mark(&mut moments.reached, frame, t >= strike as f32);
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
    let shown = if unsampled {
        anim::RECOVER
    } else {
        anim::SWING
    };
    assert_eq!(ends, Some((strike, shown)), "{samples:?}");
    (moments, unsampled, strike)
}

/// One case of the own body: the primary (the sword) pressed at local tick `WINDUP_AT`,
/// predicted tick by tick as `App::predict` runs them, drawn at `fps` with the clock
/// `phase` of a tick in.
fn own_case(rate: TickRate, fps: f32, phase: f32) -> Moments {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    c.on_snapshot(&world, &snapshot(&c, 1, &[]))
        .expect("a snapshot");
    assert!(c.synced());
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::default();
    let mut scene = Scene::new(dt);
    let mut mesh = FxMesh::default();
    let mut moments = Moments::default();
    let mut accumulator = phase * dt;
    let mut strike: Option<u32> = None;
    let mut drawn = None;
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
        let was = drawn.replace(own_anim);
        effects.fighter(
            &Fighter {
                key: OWN,
                feet: c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z,
                chest: crate::fx::chest_of(false),
                yaw: c.mover.yaw,
                anim: struck_stance(was, own_anim),
                swing: script.and_then(|(ability, _)| swing_of(ability, dt)),
                side: Side::Own,
                health: Some(100),
            },
            &mut mesh,
        );
        mesh.clear();
        effects.draw(c.mover.eye(), &mut mesh);
        Moments::mark(&mut moments.slash, frame, !mesh.verts.is_empty());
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
        Moments::mark(&mut moments.clip, frame, past_strike(&pose));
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
        Moments::mark(
            &mut moments.cue,
            frame,
            heard.iter().any(|h| h.cue == Cue::Swing),
        );
        let reached = strike.is_some_and(|s| gm_core::sim::tick_delta(c.tick, s) >= 0);
        Moments::mark(&mut moments.reached, frame, reached);
    }
    assert!(strike.is_some(), "the press swung");
    moments
}

/// The cases that went wrong, said (`--nocapture` shows them all), and none allowed.
fn verdict(who: &str, counted: usize, wrong: &[String], more: &str) {
    println!(
        "strike test, {who}: {counted} cases, {} wrong{more}",
        wrong.len()
    );
    for w in wrong {
        println!("  {w}");
    }
    assert!(
        wrong.is_empty(),
        "{who}: {} of {counted} cases wrong",
        wrong.len()
    );
}

#[test]
fn another_body_s_strike_is_one_frame() {
    let mut wrong = Vec::new();
    let (mut counted, mut unsampled_cases) = (0, 0);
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
                            let (m, unsampled, strike) =
                                other_case(rate, &pack, blow, dist, id, fps, phase);
                            counted += 1;
                            unsampled_cases += unsampled as usize;
                            if let Some(why) = m.wrong() {
                                wrong.push(format!(
                                    "another body, {hz} Hz, {band} band (every {interval} \
                                     ticks, id {id}), {blow}, {fps} fps, phase {p}: strike \
                                     sample at tick {strike}{}; {why}",
                                    if unsampled { " (swing unsampled)" } else { "" }
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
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
