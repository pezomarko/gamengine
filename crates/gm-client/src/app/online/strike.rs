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
        grips: Vec::new(),
        blows: Vec::new(),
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

/// What the frame draws on its bodies' poses, as `App::marks` does between `fighter` and `draw`:
/// since 2027-01-01 a blow's strike is a `swath` through where the weapon's head has been
/// (LOOK.md 13.14), and a body nobody poses leaves none. The weapon of the body `striker` (its
/// key, feet and yaw) is made up: it reaches nine tenths of the blow's `reach` and goes round
/// with the clock (`crowd::swing_pose`), so that it has a way behind it whenever a blow begins;
/// any other body is at rest, as one the models do not reach.
fn posed(
    effects: &mut Effects,
    striker: (u32, Vec3, f32),
    (now, reach): (f32, f32),
    mesh: &mut FxMesh,
) {
    let (key, feet, yaw) = striker;
    let mut pose = crate::fx::crowd::swing_pose(&effects.points(), feet, yaw, now * 2.0);
    let tip = &mut pose[crate::fx::recipes::TIP];
    let out = (*tip - feet).truncate().normalize_or_zero() * (0.9 * reach);
    *tip = feet + out.extend(34.0);
    for body in effects.posing() {
        let points = (body == key).then_some(&pose[..]);
        effects.posed(body, points, Vec3::new(0.0, 0.0, 60.0), mesh);
    }
}

/// Whether the frame's mesh draws a blade: a vertex at chest height at the reach of the
/// striker's arc (the swath off its weapon, `Effects::posed`; the slash's band and its light
/// until 2027-01-01), not only what is at its feet. (Review RA1, F5: the test counted the
/// slashes made, `Effects::slashed`, and a slash made at age 0 drew nothing of its blade in
/// its first frame.)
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
/// tick `t`, shown in its forms (the combo counter among them) and handed to the sound; and
/// whose poses each holds (`held_by`, FEEL.md 3.6), by the avatars' keys, for the frame's
/// bodies to be held by.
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
    pack: Option<&ContentPack>,
) -> Vec<(u32, f32)> {
    let hold = gm_net::bands::band_interval(rate, f32::INFINITY);
    let stance = |id: u32| others.iter().find(|e| e.id == id).map(|e| e.anim);
    let coming = |id: u32| coming_of(c, id, stance(id), t);
    let due = told.due(t, OWN_ID, hold, coming, |at| effects.inbound(at));
    let mut holds = Vec::new();
    for w in due {
        // (The own body's part of a word about a blow on it is made as it comes, F2.)
        let mine = about_own(&w, OWN_ID);
        let held = held_by(&w, OWN_ID, others, pack, None, rate);
        holds.extend(held.into_iter().filter(|(key, _)| *key != OWN || !mine));
        *combo = combo_counted(*combo, &w, OWN_ID, Instant::now());
        if let Some(s) = show_hit(w, OWN_ID, own, others, effects, rate) {
            scene.struck(s);
        }
    }
    // The striker of a blow on the own body, at its drawn strike (`Told::strikers`).
    let coming = |id: u32| coming_of(c, id, stance(id), t);
    for w in told.strikers(t, hold, coming) {
        let held = held_by(&w, OWN_ID, others, pack, None, rate);
        holds.extend(held.into_iter().filter(|(key, _)| *key != OWN));
    }
    holds
}

/// The word of a hit as `App::on_hit` keeps it (FEEL.md 3 rule 5, since 2026-12-25): stamped
/// with the zone's tick as reckoned when it is taken, from the newest snapshot's tick and the
/// frame that took it (`taken`, as `Online::newest_came`) to the frame before this one's
/// (`before`, as `Online::polls`: `stamp_of`).
fn word_at(c: &ClientState, taken: (u32, f32), before: f32, by: u32, on: u32, at: Vec3) -> Word {
    Word {
        stamp: stamp_at(c, taken, before),
        ..word_of(c, by, on, at)
    }
}

/// The stamp `word_at` gives a word taken now.
fn stamp_at(c: &ClientState, taken: (u32, f32), before: f32) -> u32 {
    let since = if taken.0 == c.newest_tick {
        (before - taken.1).max(0.0)
    } else {
        0.0
    };
    super::reckoned_tick(c.newest_tick, since, c.rate.dt())
}

/// A word of a hit stamped with the newest snapshot's tick alone (`word_at` stamps it).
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
            ability: 0,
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
    /// RA1: the first frame the own body is drawn staggered, its `stagger` is heard, and
    /// the own health the HUD's bar reads (`ClientState::own_health`) is down.
    own_staggered: Option<usize>,
    own_stagger_heard: Option<usize>,
    own_bar_down: Option<usize>,
    /// The frame the zone's word of the hit came in: a blow on the own body is shown then
    /// (FEEL.md 3.5, review RA1 F2).
    told_at: Option<usize>,
    /// What is wrong with the holds of its word (FEEL.md 3.6), when it had one.
    holds: Option<String>,
}

/// The holds of a case of another body's blow, against what its word should hold (FEEL.md
/// 3.6, `held_by`): told on the frame the word is shown (`on`), once a key; the striker's
/// pose (unless its swing was never drawn) and the struck body's still for every frame
/// that ends inside the hold and moving after it. `poses`: each frame's striker and struck
/// body as drawn (the own body is not drawn in these cases: its hold is only told).
fn holds_wrong(
    told: &[(usize, u32, f32)],
    poses: &[Option<(Pose, Pose, u8)>],
    on: Option<usize>,
    who: (u32, u32),
    unsampled: bool,
    fps: f32,
) -> Option<String> {
    let (striker, struck) = who;
    let Some(on) = on else {
        return Some("no frame showed the word".into());
    };
    // (The own body struck holds as its word comes, F2: not here.)
    let struck_here = (struck != OWN).then_some(struck);
    let wanted: Vec<u32> = if unsampled {
        struck_here.into_iter().collect()
    } else {
        std::iter::once(striker).chain(struck_here).collect()
    };
    if wanted.is_empty() && told.is_empty() {
        return None;
    }
    let keys: Vec<u32> = told.iter().map(|(_, k, _)| *k).collect();
    if keys != wanted || told.iter().any(|(f, _, _)| *f != on) {
        return Some(format!("held {told:?}, wanted {wanted:?} on frame {on}"));
    }
    let span = told[0].2;
    let (still, after) = still_frames(span, fps);
    let pose = |f: usize, struck_one: bool| {
        let (a, b, _) = poses.get(f).copied().flatten().expect("a frame drawn");
        if struck_one { b } else { a }
    };
    // A hold ends where the striker's stance changes (its swing into its recovery).
    let stance = |f: usize| poses.get(f).copied().flatten().map(|(_, _, s)| s);
    for (key, struck_one) in [(striker, false), (struck, true)] {
        if !wanted.contains(&key) || key == OWN {
            continue;
        }
        let same = |j: usize| struck_one || stance(on + j) == stance(on);
        let stood = (1..=still)
            .take_while(|j| same(*j))
            .all(|j| pose(on + j, struck_one) == pose(on, struck_one));
        let moved = pose(on + after, struck_one) != pose(on, struck_one) || !same(after);
        if !stood || !moved {
            return Some(format!(
                "{} held {:.1} ms from frame {on}: stood {stood}, moved after {moved}",
                if struck_one {
                    "the struck body"
                } else {
                    "the striker"
                },
                span * 1000.0
            ));
        }
    }
    None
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
    let reach = swing_of(&pack.abilities[index].ability, dt)
        .expect("a blow")
        .reach;
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    // The body struck, standing and breathing in its procedural pose.
    let mut struck_animator = Animator::new(anim::IDLE);
    let mut holds: Vec<(usize, u32, f32)> = Vec::new();
    let mut poses: Vec<Option<(Pose, Pose, u8)>> = Vec::new();
    let mut effects = Effects::shipped();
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
    let (mut own_staggered, mut own_stagger_heard, mut own_bar_down) = (None, None, None);
    // The frame the zone's word of the hit came in.
    let mut told_at = None;
    let mut taken = (0, 0.0);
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
            let said = |c: &ClientState, told: &mut Told, taken| {
                told.push(word_at(c, taken, now - frame_dt, id, struck, at))
            };
            let word_now = o.hit.filter(|_| next == swing_at);
            if word_now.is_some() {
                told_at.get_or_insert(frame);
            }
            if word_now.is_some_and(|h| h.before) {
                said(&c, &mut told, taken);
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
                &snapshot_as(&c, base + next, Some(own), own_stance, &others),
            )
            .expect("a snapshot");
            if c.newest_tick != taken.0 {
                taken = (c.newest_tick, now);
            }
            if word_now.is_some_and(|h| !h.before) {
                said(&c, &mut told, taken);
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
        let held = told_step(
            &mut told,
            &c,
            t,
            rate,
            &others,
            own,
            &mut effects,
            &mut scene,
            &mut combo,
            Some(pack),
        );
        for (key, secs) in held {
            if key == id {
                animator.hold(secs);
            } else if key == TARGET_ID {
                struck_animator.hold(secs);
            }
            holds.push((frame, key, secs));
        }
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
        let struck_pose = struck_animator.advance_motion(
            anim::IDLE,
            false,
            frame_dt,
            Vec3::ZERO,
            0.0,
            29.0,
            0.0,
            &Motion::NONE,
        );
        poses.resize(frame, None);
        poses.push(Some((pose, struck_pose, animator.state())));
        mark(&mut moments.clip, frame, past_strike(&pose));
        read_tracks(&mut scene, c.tracks(), (t, c.newest_tick), &|_, _| false);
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
        posed(
            &mut effects,
            (id, striker_feet, e.yaw),
            (now, reach),
            &mut mesh,
        );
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
    let struck_key = if target == Some(Target::Own) {
        OWN
    } else {
        TARGET_ID
    };
    let holds = o.hit.and_then(|_| {
        // (A blow on the own body is shown as its word comes, F2; its striker is held at its
        // drawn strike, the frame its slash is made: `Told::strikers`.)
        let on = if struck_key == OWN {
            moments.slash
        } else {
            shown.spark
        };
        holds_wrong(&holds, &poses, on, (id, struck_key), unsampled, fps)
    });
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
        holds,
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
    let mut effects = Effects::shipped();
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
        posed(
            &mut effects,
            (OWN, feet, c.mover.yaw),
            (now, reach),
            &mut mesh,
        );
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

/// What a case of the own striker's hold found (FEEL.md 3.6): every frame's drawn pose and
/// stance, the frame the predicted tick reached the blow's first active tick, the hold asked
/// for, and every tick's bits of what the prediction ran and sent.
struct OwnHeld {
    poses: Vec<(Pose, u8)>,
    strike: Option<usize>,
    span: f32,
    /// Per tick: the tick, the mover's place and facing as bits, and the datagram sent.
    bits: Vec<(u32, [u32; 4], Vec<u8>)>,
}

/// One case of the own striker's hold: the primary (the sword) pressed as in `own_case` at
/// a body 50 units in front of it, the own blow tested as `App::predict` tests it
/// (`own_test` against `blow_bodies` at the view tick the frame went out with), and, with
/// `holds`, the own body's animator held from the frame whose ticks found the contact while
/// it is drawn in the swing (`App::own_held`).
fn own_hold_case(rate: TickRate, fps: f32, phase: f32, holds: bool) -> OwnHeld {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let target = EntityState {
        health: Some(100),
        ..record(TARGET_ID, 3, 50.0, anim::IDLE, 0)
    };
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[target]))
        .expect("a snapshot");
    assert!(c.synced());
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut blow: Option<OwnBlow> = None;
    let mut found = OwnHeld {
        poses: Vec::new(),
        strike: None,
        span: 0.0,
        bits: Vec::new(),
    };
    let mut accumulator = phase * dt;
    let mut next = 2;
    for frame in 0..(3.0 * fps) as usize {
        let now = frame as f32 * frame_dt;
        // The zone's snapshots of the body, every tick, `LATENCY` on their way (the own
        // record is not sent: nothing is reconciled).
        while next as f32 * dt + LATENCY <= now {
            c.on_snapshot(&world, &snapshot(&c, next, None, &[target]))
                .expect("a snapshot");
            next += 1;
        }
        accumulator += frame_dt.min(0.25);
        let mut steps = 0;
        let mut contact = None;
        while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let tick = c.tick + 1;
            let held = (WINDUP_AT..WINDUP_AT + 6).contains(&tick);
            let input = Input {
                buttons: if held { buttons::PRIMARY } else { 0 },
                ..Input::default()
            };
            let datagram = c.local_tick(&world, input);
            contact = contact.or(own_test(
                &c,
                datagram.view_tick,
                &world,
                &mut blow,
                |view| blow_bodies(&c, view, |_| false, |_| 1.0),
            ));
            let m = &c.mover;
            let place = [
                m.mv.origin.x.to_bits(),
                m.mv.origin.y.to_bits(),
                m.mv.origin.z.to_bits(),
                m.yaw.to_bits(),
            ];
            found.bits.push((c.tick, place, datagram.encode()));
            accumulator -= dt;
            steps += 1;
        }
        let own_anim = own_anim_of(&c);
        let script = own_script_of(&c);
        let reached = blow
            .as_ref()
            .is_some_and(|b| gm_core::sim::tick_delta(c.tick, b.from) >= 0);
        mark(&mut found.strike, frame, reached);
        // `App::own_held`: the contact's frame, the body drawn in its swing.
        if let (Some(_), Some(b)) = (contact, blow.as_ref())
            && own_anim == anim::SWING
        {
            let ability = &c.sheet.kit.abilities[b.ability as usize];
            found.span = hit_stop_of(ability, dt).expect("a blow's hold");
            if holds {
                animator.hold(found.span);
            }
        }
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
        found.poses.push((pose, animator.state()));
    }
    assert!(found.span > 0.0, "the blow found the body in front of it");
    found
}

/// The network the game is held to (PROTOCOL.md 573, PLAN.md 11.8: playable at 150 ms round
/// trip and 3% datagram loss): 75 ms each way with up to 10 ms of jitter either side, 3% of
/// the datagrams lost each way, each loss its own. A word of the zone's reliable stream that
/// is lost comes a round trip later (its resend).
const ONE_WAY: f32 = 0.075;
const JITTER: f32 = 0.010;
const LOSS: f32 = 0.03;

/// RA2: a link, each way: the seconds a datagram is on its way, the jitter either side, the
/// share lost. `Net::GAME` is the network the PR measured on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Net {
    one_way: f32,
    jitter: f32,
    loss: f32,
}

impl Net {
    const GAME: Net = Net {
        one_way: ONE_WAY,
        jitter: JITTER,
        loss: LOSS,
    };
}

/// How the body the own blows are aimed at moves in a scene of the zone's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Moves {
    /// It stands 50 units in front, as in the own hand's cases.
    Still,
    /// It fights on its feet: runs round the striker at the mover's full speed, now one way
    /// and now the other, now standing, closing in and backing off to a distance it changes,
    /// all at moments of its own.
    Fighter,
    /// RA2: it stands 50 units in front and dodges: so many seconds after it sees the
    /// striker begin a wind-up it presses its dash (the kit's dodge: untouchable for 150
    /// ms), sideways, and walks back to its place.
    Dodger(f32),
}

/// A blow of the own hand in a scene of the zone's own: when it was pressed (seconds), what
/// the own test found (`held`: a contact, so the own striker holds, FEEL.md 3.6) and what the
/// zone said (`hit`: a word of it on the body).
#[derive(Clone, Copy, Debug, Default)]
struct Swung {
    at: f32,
    held: bool,
    hit: bool,
}

/// A datagram on its way: when it arrives, or never.
fn sent(rng: &mut gm_core::rng::Rng, now: f32, net: Net) -> Option<f32> {
    (rng.next_f32() >= net.loss).then(|| now + net.one_way + rng.range_f32(-net.jitter, net.jitter))
}

/// The own blows of one scene (FEEL.md 3.6, the architect's measurement of 2026-12-24): a
/// zone of the game's own (`gm_core::sim::Zone`, the striker driven by this client's
/// datagrams, the other body by the zone's own frames), its snapshots and its words on the
/// network of `ONE_WAY`, `JITTER` and `LOSS`, and the client as `App::predict` runs it:
/// aiming at the body as it draws it, pressing `blow` when it draws it within the blow's
/// reach (at most once a second), and testing each blow itself (`own_test` against
/// `blow_bodies` at the view tick its frame went out with). `holds`: whether the own body's
/// animator is held on a contact, as `App::own_held` holds it; with it or without, what
/// the prediction ran and sent and what the zone did are handed back to be compared (the
/// zone's every player, every tick, as it printed itself).
fn zone_case(
    rate: TickRate,
    seed: u64,
    blow: &str,
    moves: Moves,
    secs: f32,
    holds: bool,
    net: Net,
) -> (Vec<Swung>, Vec<String>, f32) {
    use gm_core::rng::Rng;
    use gm_core::sim::{HitKind, Zone, ZoneEvent};
    let world = BoxWorld::floor();
    let pack = test_content::pack(rate);
    let dt = rate.dt();
    let mut zone = Zone::new(rate, seed, Vec::new(), pack.clone());
    let build = gm_core::build::Build {
        primary: pack.find(blow).expect(blow),
        ..test_content::phase2_build(&pack)
    };
    let me = zone.add_player_at(build.clone(), 0, Vec3::new(0.0, 0.0, 24.0), 0.0);
    assert_eq!(me, OWN_ID);
    let start = match moves {
        Moves::Still | Moves::Dodger(_) => Vec3::new(50.0, 0.0, 24.0),
        Moves::Fighter => Vec3::new(70.0, 0.0, 24.0),
    };
    // RA2: when the dodger saw the wind-up begin, and whether it has dodged it.
    let (mut wound_at, mut dodged) = (None::<f32>, false);
    let other = zone.add_player_at(test_content::phase2_build(&pack), 2, start, 180.0);
    // The striker's latency as the zone server tells it (`step.rs`: half the round trip).
    zone.set_half_rtt_ticks(me, (net.one_way / dt).ceil() as u32);
    let reach = match blow_arc(&pack.abilities[pack.find(blow).unwrap() as usize].ability) {
        Some((arc, _)) => arc.reach,
        None => panic!("{blow} is no blow"),
    };
    let sheet = gm_core::build::Sheet::new(build, &pack, 0);
    let mut c = ClientState::new(OWN_ID, rate, sheet);
    let mut rng = Rng::new(seed ^ 0x5eed);
    let mut moves_rng = Rng::new(seed.wrapping_mul(31) ^ 7);
    let record_of = |zone: &Zone, id: u32, own: bool| {
        let p = zone.player(id).expect("in the zone");
        let (team, health) = if own { (0, Some(100)) } else { (2, None) };
        EntityState {
            id,
            spawn: SpawnInfo::Player {
                frame: 1,
                team,
                aspects: 1,
            },
            pos: quant::quantize_pos3(p.mover.mv.origin.to_array()),
            yaw: quant::yaw_to_wire(p.mover.yaw),
            pitch: quant::pitch_to_wire(0.0),
            vel: own.then(|| quant::quantize_vel3(p.mover.mv.velocity.to_array())),
            anim: p.anim,
            acting: p.acting,
            health,
            flags: flags::ALIVE | flags::ON_GROUND,
            status: 0,
        }
    };
    // The first snapshot puts the own body where the zone has it; after it only the other
    // body is sent, so nothing of the prediction is reconciled away. (Every snapshot is of
    // the tick the zone has run to: tick 0 is none.)
    zone.step(&world);
    let first = {
        let mut s = Snapshot::new(zone.tick);
        s.own = OwnState {
            stamina: c.sheet.derived.stamina as u16,
            focus: c.sheet.derived.focus as u16,
            ..OwnState::default()
        };
        s.entities = vec![record_of(&zone, me, true), record_of(&zone, other, false)];
        s.normalize(None);
        s.encode(None)
    };
    c.on_snapshot(&world, &first).expect("a snapshot");
    assert!(c.synced());
    let frame_dt = 1.0 / 60.0;
    let mut to_client: Vec<(f32, Vec<u8>)> = Vec::new();
    let mut to_zone: Vec<(f32, gm_net::input::InputDatagram)> = Vec::new();
    let mut next_zone = dt;
    let mut next_frame = 0.5 * frame_dt;
    let mut arrived = 0.0;
    let mut accumulator = 0.0;
    let mut target_tick = 0u32;
    let mut blow_state: Option<OwnBlow> = None;
    let mut animator = Animator::new(anim::IDLE);
    // The camera's jolts, and the largest the view took (FEEL.md 3.6).
    let mut impulse = Impulse::default();
    let mut jolted = 0.0f32;
    let heavy = weight_of(
        &pack.abilities[pack.find(blow).unwrap() as usize].ability,
        dt,
    )
    .heavy;
    let mut swung: Vec<Swung> = Vec::new();
    // The zone's words of the own blows' hits on their way (the reliable stream: a word lost
    // comes a round trip later), by when they come and which blow (`App::told`).
    let mut words: Vec<(f32, usize)> = Vec::new();
    let mut felt: Option<usize> = None;
    let mut sent_bits: Vec<String> = Vec::new();
    let mut last_press = -10.0f32;
    let mut pressed = false;
    // The fighter's ways: which way it runs round, how close it keeps, until when.
    let (mut side, mut side_until) = (1.0f32, 0.0f32);
    let (mut keep, mut keep_until) = (60.0f32, 0.0f32);
    while next_zone.min(next_frame) < secs {
        if next_zone <= next_frame {
            let now = next_zone;
            next_zone += dt;
            // What came by now, in the order it came.
            to_zone.sort_by(|a, b| a.0.total_cmp(&b.0));
            let due = to_zone.iter().take_while(|(at, _)| *at <= now).count();
            for (_, d) in to_zone.drain(..due) {
                for (tick, frame) in d.frames() {
                    zone.queue_input(me, tick, frame.to_sim(), d.view_tick);
                }
            }
            // The other body's own frame.
            let input = match moves {
                Moves::Still => Input::default(),
                Moves::Dodger(react) => {
                    let (striker, from) = (
                        zone.player(me).unwrap(),
                        zone.player(other).unwrap().mover.mv.origin,
                    );
                    let winding = striker.anim == anim::WINDUP;
                    if winding && wound_at.is_none() {
                        (wound_at, dodged) = (Some(now), false);
                    } else if !winding && striker.anim != anim::SWING {
                        wound_at = None;
                    }
                    let facing = (striker.mover.mv.origin - from).truncate();
                    let facing = facing.y.atan2(facing.x).to_degrees().rem_euclid(360.0);
                    let home = (start - from).truncate();
                    if wound_at.is_some_and(|at| now >= at + react) && !dodged {
                        dodged = true;
                        Input {
                            yaw: facing,
                            side: 1.0,
                            ability: 1,
                            ..Input::default()
                        }
                    } else if home.length() > 4.0 && wound_at.is_none() {
                        Input {
                            yaw: home.y.atan2(home.x).to_degrees().rem_euclid(360.0),
                            forward: 1.0,
                            ..Input::default()
                        }
                    } else {
                        Input {
                            yaw: facing,
                            ..Input::default()
                        }
                    }
                }
                Moves::Fighter => {
                    if now >= side_until {
                        side = [1.0, -1.0, 0.0, 1.0, -1.0][moves_rng.below(5) as usize];
                        side_until = now + moves_rng.range_f32(0.25, 1.0);
                    }
                    if now >= keep_until {
                        keep = moves_rng.range_f32(40.0, 100.0);
                        keep_until = now + moves_rng.range_f32(0.8, 2.0);
                    }
                    let (at, from) = (
                        zone.player(me).unwrap().mover.mv.origin,
                        zone.player(other).unwrap().mover.mv.origin,
                    );
                    let to = (at - from).truncate();
                    Input {
                        yaw: to.y.atan2(to.x).to_degrees().rem_euclid(360.0),
                        forward: ((to.length() - keep) / 20.0).clamp(-1.0, 1.0),
                        side,
                        ..Input::default()
                    }
                }
            };
            target_tick += 1;
            zone.queue_input(other, target_tick, input, 0);
            zone.step(&world);
            // It never dies of the test's blows; standing, it is not pushed from its place
            // either (a training dummy's reset, every tick).
            if let Some(p) = zone.player_mut(other) {
                p.health = p.max_health();
                if moves == Moves::Still {
                    p.mover.mv.origin = start;
                    p.mover.mv.velocity = Vec3::ZERO;
                }
            }
            for e in std::mem::take(&mut zone.events) {
                if let ZoneEvent::Hit {
                    attacker,
                    target,
                    kind: HitKind::Melee,
                    ..
                } = e
                    && attacker == me
                    && target == other
                    && let Some(i) = swung.iter().rposition(|s| s.at <= now)
                {
                    let s = &mut swung[i];
                    s.hit = true;
                    let at = sent(&mut rng, now, net).unwrap_or(now + 3.0 * net.one_way);
                    words.push((at, i));
                }
            }
            sent_bits.push(format!("{:?}", zone.players().collect::<Vec<_>>()));
            let mut s = Snapshot::new(zone.tick);
            s.own = OwnState {
                stamina: c.sheet.derived.stamina as u16,
                focus: c.sheet.derived.focus as u16,
                ..OwnState::default()
            };
            s.entities = vec![record_of(&zone, other, false)];
            // The last of the own frames the zone ran, as every snapshot says it.
            s.last_input_tick = zone.player(me).map_or(0, |p| p.last_input_tick);
            s.normalize(None);
            if let Some(at) = sent(&mut rng, now, net) {
                to_client.push((at, s.encode(None)));
            }
        } else {
            let now = next_frame;
            next_frame += frame_dt;
            impulse.step(frame_dt);
            to_client.sort_by(|a, b| a.0.total_cmp(&b.0));
            let due = to_client.iter().take_while(|(at, _)| *at <= now).count();
            for (at, bytes) in to_client.drain(..due) {
                let before = c.newest_tick;
                c.on_snapshot(&world, &bytes).expect("a snapshot");
                if c.newest_tick != before {
                    arrived = at;
                }
            }
            let t = c.render_tick((now - arrived) / dt);
            let drawn = c.others_at(t).into_iter().find(|e| e.id == other);
            accumulator += frame_dt;
            let mut steps = 0;
            let mut contact = None;
            while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
                // Aimed at the body as it is drawn; pressed when it is drawn in reach.
                let origin = c.mover.mv.origin;
                let (yaw, near) = drawn.map_or((c.mover.yaw, false), |e| {
                    let to = (e.pos - origin).truncate();
                    (
                        to.y.atan2(to.x).to_degrees().rem_euclid(360.0),
                        to.length() - 14.0 <= reach,
                    )
                });
                let ready = c.mover.script.is_none() && now - last_press >= 1.0;
                let press = near && ready && !pressed;
                pressed = press;
                if press {
                    last_press = now;
                    swung.push(Swung {
                        at: now,
                        ..Swung::default()
                    });
                }
                let input = Input {
                    buttons: if press { buttons::PRIMARY } else { 0 },
                    yaw,
                    ..Input::default()
                };
                let datagram = c.local_tick(&world, input);
                contact = contact.or(own_test(
                    &c,
                    datagram.view_tick,
                    &world,
                    &mut blow_state,
                    |view| blow_bodies(&c, view, |_| false, |_| 1.0),
                ));
                sent_bits.push(format!(
                    "{} {:?} {:?}",
                    c.tick,
                    datagram.encode(),
                    (c.mover.mv.origin, c.mover.yaw, c.mover.script)
                ));
                if let Some(at) = sent(&mut rng, now, net) {
                    to_zone.push((at, datagram));
                }
                accumulator -= dt;
                steps += 1;
            }
            let own_anim = own_anim_of(&c);
            if OWN_HOLD_ON_TEST {
                if contact.is_some()
                    && let Some(s) = swung.last_mut()
                {
                    s.held = true;
                }
                // `App::own_held`, and the own body drawn.
                if holds && contact.is_some() && own_anim == anim::SWING {
                    animator.hold(0.05);
                    if heavy {
                        impulse.add(JOLT_GIVEN);
                    }
                }
            } else {
                // `App::told`: a heavy blow's word, once a blow, while the own body is drawn in
                // its swing or its recovery, holds it and nods the camera; a light one never.
                let due: Vec<usize> = words
                    .iter()
                    .filter(|(at, _)| *at <= now)
                    .map(|(_, i)| *i)
                    .collect();
                words.retain(|(at, _)| *at > now);
                for i in due {
                    let striking = matches!(own_anim, anim::SWING | anim::RECOVER);
                    if heavy && striking && felt != Some(i) && i + 1 == swung.len() {
                        felt = Some(i);
                        swung[i].held = true;
                        if holds {
                            animator.hold(0.05);
                            impulse.add(JOLT_GIVEN);
                        }
                    }
                }
            }
            // The camera of the frame: the aim turned by the jolt, after the frame's ticks
            // were sent with the aim alone (`App::own_view`).
            let (dy, dp) = impulse.angles();
            jolted = jolted.max((dy * dy + dp * dp).sqrt());
            animator.advance_motion(
                own_anim,
                false,
                frame_dt,
                Vec3::ZERO,
                0.0,
                29.0,
                0.0,
                &Motion::NONE,
            );
        }
    }
    // A blow pressed too late for the zone to have run it is not counted.
    swung.retain(|s| s.at + 1.0 < secs);
    (swung, sent_bits, jolted)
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
    let mut effects = Effects::shipped();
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
    let mut taken = (0, 0.0);
    let mut shown_tick = gm_net::client::Shown::default();
    let at = Vec3::new(target_x, 0.0, 32.0);
    for frame in 0..(4.0 * fps) as usize {
        let now = frame as f32 * frame_dt;
        // What the zone sent that has come by now, in its order.
        while next as f32 * dt + LATENCY <= now {
            if hit_tick == Some(next) {
                told.push(word_at(&c, taken, now - frame_dt, OWN_ID, TARGET_ID, at));
                mark(&mut found.word, frame, true);
            }
            let body = target_of(next, hit_tick);
            c.on_snapshot(&world, &snapshot(&c, next, None, &[body]))
                .expect("a snapshot");
            if c.newest_tick != taken.0 {
                taken = (c.newest_tick, now);
            }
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
            None,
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
        read_tracks(&mut scene, c.tracks(), (t, c.newest_tick), &|_, _| false);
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
        unhurt: false,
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
    let mut effects = Effects::shipped();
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
    let mut taken = (0, 0.0);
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
                        ability: 0,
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
                    told.push(word_at(&c, taken, now - frame_dt, OWN_ID, TARGET_ID, at));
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
            if c.newest_tick != taken.0 {
                taken = (c.newest_tick, now);
            }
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
            // (A box world has no PVS: everything is in sight, but where the case says the
            // bolt left it.)
            let in_sight = |p: Vec3| end != End::LeftSight || p.x < 500.0;
            heard_own_bolts(&c, &mut effects, dt, &in_sight);
            let bodies: Vec<_> = rpg_bodies_of(&c)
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
            None,
        );
        mark(&mut found.counted, frame, combo.0 > 0);
        // `App::hear`.
        read_tracks(&mut scene, c.tracks(), (t, c.newest_tick), &hits_world);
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
    let mut now = 0.0;
    let mut frame = |fx: &mut Effects, f: &Fighter, dt: f32| {
        let mut mesh = FxMesh::default();
        now += dt;
        fx.begin(dt);
        fx.fighter(f, &mut mesh);
        mesh.clear();
        posed(fx, (f.key, f.feet, f.yaw), (now, swing.reach), &mut mesh);
        fx.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        fx.end();
        mesh
    };
    for dt in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 144.0] {
        let mut fx = Effects::shipped();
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

/// The frames a hold of `span` seconds keeps still after the frame it is told in, at `fps`:
/// those that end before it does (one that ends with it moves by a rounding), and the first
/// frame that ends after it.
fn still_frames(span: f32, fps: f32) -> (usize, usize) {
    let frames = span * fps;
    (
        (frames - 1e-3).ceil() as usize - 1,
        (frames - 1e-3).ceil() as usize + 1,
    )
}

/// FEEL.md 3.6: the own striker's pose is held from the frame whose ticks found the blow's
/// contact (its drawn strike) for the row's `hit_stop`: the frames that end inside the hold
/// show that frame's pose, the next moves on; the recovery begins on the frame its tick does,
/// with the hold or without; and what the prediction ran and sent is the same bits with holds
/// and without them.
#[test]
fn the_own_striker_holds_from_its_drawn_strike() {
    let mut wrong = Vec::new();
    let mut counted = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        for fps in FPS {
            for p in 0..PHASES {
                let phase = p as f32 / PHASES as f32;
                let held = own_hold_case(rate, fps, phase, true);
                let free = own_hold_case(rate, fps, phase, false);
                counted += 1;
                let which = format!("own body, {hz} Hz, sword, {fps} fps, phase {p}");
                let strike = held.strike.expect("struck");
                let recover = |c: &OwnHeld| c.poses.iter().position(|(_, s)| *s == anim::RECOVER);
                let (still, after) = still_frames(held.span, fps);
                let stood = (1..=still).all(|j| held.poses[strike + j].0 == held.poses[strike].0);
                // The frame after the hold moves on (or is the recovery's).
                let after = &held.poses[strike + after];
                let moved = after.0 != held.poses[strike].0 || after.1 == anim::RECOVER;
                // Without the hold the same frames move, and by more.
                let turn = |c: &OwnHeld, j: usize| {
                    c.poses[strike + j].0.rot[UPPER_ARM_R]
                        .angle_between(c.poses[strike].0.rot[UPPER_ARM_R])
                };
                let slower =
                    turn(&held, 1) < turn(&free, 1) || held.poses[strike + 1].1 != anim::SWING;
                if !(stood && moved && slower) {
                    wrong.push(format!(
                        "{which}: held {} ms from frame {strike}: {still} still frames wanted, \
                         stood {stood}, moved after {moved}, slower {slower}",
                        held.span * 1000.0
                    ));
                }
                if recover(&held) != recover(&free) || recover(&held).is_none() {
                    wrong.push(format!(
                        "{which}: the recovery drawn from frame {:?} held, {:?} not",
                        recover(&held),
                        recover(&free)
                    ));
                }
                if held.bits != free.bits {
                    wrong.push(format!(
                        "{which}: the prediction's bits differ with the hold"
                    ));
                }
            }
        }
    }
    verdict("the own striker's hold", counted, &wrong, "");
}

/// The architect's measurement (FEEL.md 3.6 and 9, 2026-12-24): how often the own client
/// holds its striker on its own test of a blow and the zone's word never comes, and how often
/// the word comes with no hold, at 150 ms round trip and 3% loss, against a body standing in
/// front and against one that fights on its feet, a light blow (the sword) and a heavy one
/// (the overhead), at both rates. A hold without a hit in more than one blow in twenty would
/// put the own hold on the word (`OWN_HOLD_ON_TEST`); the test holds the constant to what
/// it measures. And the hold is of the picture alone: the same scene with holds and without
/// runs and sends the same bits, the zone's every player every tick the same.
#[test]
fn the_own_hold_and_the_zone_s_word() {
    let mut lines = Vec::new();
    let (mut blows, mut false_holds, mut worst) = (0usize, 0usize, 0.0f32);
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        for (blow, moves, seeds, secs) in [
            ("sword", Moves::Still, 1u64, 20.0f32),
            ("sword", Moves::Fighter, 6, 40.0),
            ("overhead", Moves::Fighter, 6, 40.0),
        ] {
            let mut all = Vec::new();
            for seed in 0..seeds {
                let (swung, _, _) = zone_case(rate, 11 + seed, blow, moves, secs, true, Net::GAME);
                all.extend(swung);
            }
            let n = all.len();
            let held = all.iter().filter(|s| s.held).count();
            let hit = all.iter().filter(|s| s.hit).count();
            let hold_no_hit = all.iter().filter(|s| s.held && !s.hit).count();
            let hit_no_hold = all.iter().filter(|s| s.hit && !s.held).count();
            lines.push(format!(
                "{} Hz, {blow}, {moves:?}: {n} blows, {held} held on the word, {hit} hit \
                 by the zone; held and no word {hold_no_hit} ({:.1}%), a word and no hold \
                 {hit_no_hold} ({:.1}%)",
                rate.hz(),
                100.0 * hold_no_hit as f32 / n.max(1) as f32,
                100.0 * hit_no_hold as f32 / n.max(1) as f32,
            ));
            assert!(n >= 15, "{blow} {moves:?}: only {n} blows");
            // On the word (the architect's O1): never a hold without it; a light blow holds
            // never, a heavy one on a body standing in front always.
            assert_eq!(hold_no_hit, 0, "{blow} {moves:?}: a hold with no word");
            if moves == Moves::Still {
                let light = blow == "sword";
                assert_eq!(hit, n, "a body standing in front: every blow hit");
                assert_eq!(held, if light { 0 } else { n }, "{blow}: held");
            }
            blows += n;
            false_holds += hold_no_hit;
            worst = worst.max(hold_no_hit as f32 / n as f32);
        }
    }
    for l in &lines {
        println!("own hold and word: {l}");
    }
    println!(
        "own hold and word: of {blows} blows {false_holds} held with no word ({:.1}%), at most \
         {:.1}% in a scene",
        100.0 * false_holds as f32 / blows as f32,
        worst * 100.0
    );
    // (The constant is the architect's since RA2's O1, not this measurement's: the own test
    // held with no hit in 44% of the blows on a body that dodges, `the_own_hold_comes_only_
    // with_the_word`.)
    assert!(!OWN_HOLD_ON_TEST && worst == 0.0, "{worst}");
    // The same bits with holds and the camera's jolts and without them: the frames carry
    // the aim made before the jolt (FEEL.md 3.6).
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        for (blow, moves) in [("sword", Moves::Fighter), ("overhead", Moves::Still)] {
            let (a, bits_held, jolted) = zone_case(rate, 3, blow, moves, 10.0, true, Net::GAME);
            let (b, bits_free, none) = zone_case(rate, 3, blow, moves, 10.0, false, Net::GAME);
            // (A light blow of the own hand holds never, on the word.)
            assert!(
                blow == "sword" || a.iter().any(|s| s.held),
                "{blow}: some blow held"
            );
            assert_eq!(a.len(), b.len());
            assert!(
                bits_held == bits_free,
                "{blow}: the bits differ at {} Hz",
                rate.hz()
            );
            if blow == "overhead" {
                assert!(
                    jolted > 1.0 && none == 0.0,
                    "the heavy blow jolted {jolted}"
                );
            }
        }
    }
}

/// FEEL.md 3.6: whom a word holds (`held_by`): another's blow, its striker drawn in its swing
/// and the body struck, for the blow's `hit_stop`; a blow a guard took part of, its striker
/// alone; a word whose striker is not drawn swinging (a bolt, a pulse, a body out of sight)
/// nobody; the own hand's blow, the body struck alone (the own striker holds on its own
/// test); the own parry, the parrier and the striker, 60 ms.
#[test]
fn a_word_holds_its_striker_and_the_body_struck() {
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let dt = rate.dt();
        let pack = test_content::pack(rate);
        let index = pack.find("sword").expect("in the pack") as usize;
        let sword = &pack.abilities[index].ability;
        let span = hit_stop_of(sword, dt).expect("a blow's hold");
        assert_eq!(span, sword_hold_ticks(rate) as f32 * dt);
        let drawn = |id: u32, stance: u8| RenderEntity {
            id,
            kind: EntityKind::Player,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: 2,
                aspects: 1,
            },
            pos: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            anim: stance,
            acting: index as u16 + 1,
            flags: flags::ALIVE,
            status: 0,
            health: None,
            vel: Vec3::ZERO,
        };
        let hit = |by: u32, on: u32, absorbed: u32| Word {
            stamp: 10,
            by,
            said: Said::Hit {
                on,
                at: Vec3::ZERO,
                amount: AMOUNT as u32,
                absorbed,
                matchup: None,
                killed: false,
                ability: 0,
            },
        };
        let swinging = [drawn(7, anim::SWING)];
        let held = |w: &Word, others: &[RenderEntity], own: Option<&gm_core::vocab::Ability>| {
            held_by(w, OWN_ID, others, Some(&pack), own, rate)
        };
        assert_eq!(
            held(&hit(7, TARGET_ID, 0), &swinging, None),
            vec![(7, span), (TARGET_ID, span)]
        );
        assert_eq!(
            held(&hit(7, OWN_ID, 0), &swinging, None),
            vec![(7, span), (OWN, span)],
            "the own body struck is held as `OWN` (as its word comes: `own_struck_of`)"
        );
        assert!(about_own(&hit(7, OWN_ID, 0), OWN_ID) && !about_own(&hit(OWN_ID, 7, 0), OWN_ID));
        assert_eq!(
            held(&hit(7, TARGET_ID, 5), &swinging, None),
            vec![(7, span)],
            "a guard took part of it: its blade is stopped, the body struck is not held"
        );
        assert_eq!(
            held(&hit(7, TARGET_ID, 0), &[drawn(7, anim::RECOVER)], None),
            vec![(TARGET_ID, span)],
            "a swing no frame drew: the body struck is held, the striker's recovery is not"
        );
        for stance in [anim::WINDUP, anim::CAST, anim::IDLE] {
            assert!(
                held(&hit(7, TARGET_ID, 0), &[drawn(7, stance)], None).is_empty(),
                "a striker drawn {stance} (a bolt's, a pulse's) holds nothing"
            );
        }
        assert!(
            held(&hit(7, TARGET_ID, 0), &[], None).is_empty(),
            "out of sight"
        );
        assert_eq!(
            held(&hit(OWN_ID, TARGET_ID, 0), &[], Some(sword)),
            vec![(TARGET_ID, span)],
            "the own hand's: the body struck"
        );
        assert!(held(&hit(OWN_ID, TARGET_ID, 0), &[], None).is_empty());
        let parry = Word {
            stamp: 10,
            by: 7,
            said: Said::Parried,
        };
        let parried = rate.ms_to_ticks(60) as f32 * dt;
        assert_eq!(
            held(&parry, &swinging, None),
            vec![(OWN, parried), (7, parried)]
        );
    }
}

/// FEEL.md 3.6: whom a word makes flinch, and how hard (`flinch_of`): the body a blow took
/// health from, hard under a heavy blow or a shove from in front of it, light from behind
/// and under a light blow; nobody for a blow a guard took part of, a death blow, or a word
/// whose striker is drawn in no blow. The own body struck flinches and holds as the word
/// comes (`own_struck_of`, F2), by its striker's newest record.
#[test]
fn a_word_makes_the_body_struck_flinch_by_its_weight() {
    let rate = TickRate::COMBAT;
    let dt = rate.dt();
    let pack = test_content::pack(rate);
    let find = |key: &str| pack.find(key).expect(key) as u16 + 1;
    let drawn = |id: u32, stance: u8, acting: u16, x: f32, yaw: f32| RenderEntity {
        id,
        kind: EntityKind::Player,
        spawn: SpawnInfo::Player {
            frame: 1,
            team: 2,
            aspects: 1,
        },
        pos: Vec3::new(x, 0.0, 24.0),
        yaw,
        pitch: 0.0,
        anim: stance,
        acting,
        flags: flags::ALIVE,
        status: 0,
        health: None,
        vel: Vec3::ZERO,
    };
    let hit = |absorbed: u32, killed: bool| Word {
        stamp: 10,
        by: 7,
        said: Said::Hit {
            on: TARGET_ID,
            at: Vec3::ZERO,
            amount: AMOUNT as u32,
            absorbed,
            matchup: None,
            killed,
            ability: 0,
        },
    };
    // The striker at x 0, the body struck at x 50 facing it (yaw 180) or away (yaw 0).
    let felt = |w: &Word, blow: &str, stance: u8, facing: f32| {
        let others = [
            drawn(7, stance, find(blow), 0.0, 0.0),
            drawn(TARGET_ID, anim::IDLE, 0, 50.0, facing),
        ];
        flinch_of(
            w,
            OWN_ID,
            &others,
            Some(&pack),
            None,
            (Vec3::ZERO, 0.0),
            rate,
        )
    };
    let sword = &pack.abilities[pack.find("sword").unwrap() as usize].ability;
    let overhead = &pack.abilities[pack.find("overhead").unwrap() as usize].ability;
    assert_eq!(weight_of(sword, dt), Weight::default());
    assert!(weight_of(overhead, dt).heavy, "a wind-up of 350 ms");
    assert_eq!(
        felt(&hit(0, false), "sword", anim::SWING, 180.0),
        Some((TARGET_ID, false))
    );
    assert_eq!(
        felt(&hit(0, false), "overhead", anim::SWING, 180.0),
        Some((TARGET_ID, true))
    );
    assert_eq!(
        felt(&hit(0, false), "overhead", anim::SWING, 0.0),
        Some((TARGET_ID, false)),
        "from behind: the light one"
    );
    assert_eq!(
        felt(&hit(0, false), "overhead", anim::RECOVER, 180.0),
        Some((TARGET_ID, true))
    );
    // A shove that is no heavy blow flinches hard from in front, where the pack has one.
    if let Some(d) = pack.abilities.iter().find(|d| {
        weight_of(&d.ability, dt)
            == Weight {
                heavy: false,
                shove: true,
            }
    }) {
        assert_eq!(
            felt(&hit(0, false), &d.key, anim::SWING, 180.0),
            Some((TARGET_ID, true))
        );
    }
    assert_eq!(
        felt(&hit(5, false), "overhead", anim::SWING, 180.0),
        None,
        "blocked"
    );
    assert_eq!(
        felt(&hit(0, true), "overhead", anim::SWING, 180.0),
        None,
        "a death blow"
    );
    assert_eq!(
        felt(&hit(0, false), "overhead", anim::WINDUP, 180.0),
        None,
        "a bolt's"
    );
    // The own body struck, as the word comes: by the striker's newest record.
    let mine = |acting: &str, stance: u8, absorbed: u32| {
        let w = Word {
            said: Said::Hit {
                on: OWN_ID,
                at: Vec3::ZERO,
                amount: AMOUNT as u32,
                absorbed,
                matchup: None,
                killed: false,
                ability: 0,
            },
            ..hit(0, false)
        };
        let striker = EntityState {
            acting: find(acting),
            ..record(7, 2, 50.0, stance, 0)
        };
        own_struck_of(&w, Some(&striker), Some(&pack), (Vec3::ZERO, 0.0), rate, 0)
    };
    let held = hit_stop_of(overhead, dt);
    assert_eq!(held, Some(rate.ms_to_ticks(60) as f32 * dt));
    assert_eq!(mine("overhead", anim::WINDUP, 0), (held, Some(true)));
    assert_eq!(mine("overhead", anim::SWING, 0), (held, Some(true)));
    assert_eq!(
        mine("sword", anim::SWING, 0),
        (hit_stop_of(sword, dt), Some(false))
    );
    assert_eq!(
        mine("overhead", anim::SWING, 5),
        (None, None),
        "blocked: no hold, no flinch"
    );
    assert_eq!(
        mine("overhead", anim::IDLE, 0),
        (None, None),
        "no blow's word"
    );
    let parry = Word {
        said: Said::Parried,
        ..hit(0, false)
    };
    assert_eq!(
        own_struck_of(&parry, None, Some(&pack), (Vec3::ZERO, 0.0), rate, 0),
        (Some(rate.ms_to_ticks(60) as f32 * dt), None)
    );
}

/// FEEL.md 3.6, SOLDIER-KIT.md 2.5: the camera's jolts are instant and fall to a third in
/// their own time, summed while they last and held to 1.5 degrees, one taken in a quarter of
/// a second at most (RA2's J1); a heavy blow taken jolts up and away from the side it came
/// from, a shove up a little, a light or blocked blow not.
#[test]
fn the_camera_jolts_for_heavy_blows_given_and_taken() {
    let mut i = Impulse::default();
    assert!(i.add(JOLT_GIVEN));
    assert_eq!(i.angles(), (0.0, 1.2), "whole in its frame");
    i.step(0.08);
    assert!(
        (i.angles().1 - 1.2 / std::f32::consts::E).abs() < 1e-4,
        "a third in 0.08 s"
    );
    assert!(!i.add(JOLT_DOWN), "none within a quarter of a second");
    i.step(0.2);
    assert!(i.add(JOLT_DOWN), "and one after it");
    let (y, p) = i.angles();
    assert!(
        ((y * y + p * p).sqrt() - 1.5).abs() < 1e-4,
        "held to 1.5 degrees"
    );
    for _ in 0..100 {
        i.step(0.05);
    }
    assert_eq!(i.angles(), (0.0, 0.0));
    assert!(i.jolts.is_empty(), "let go");
    let rate = TickRate::COMBAT;
    let pack = test_content::pack(rate);
    let word = |absorbed: u32| Word {
        stamp: 10,
        by: 7,
        said: Said::Hit {
            on: OWN_ID,
            at: Vec3::ZERO,
            amount: AMOUNT as u32,
            absorbed,
            matchup: None,
            killed: false,
            ability: 0,
        },
    };
    let striker = |key: &str, y: f32| EntityState {
        acting: pack.find(key).unwrap() as u16 + 1,
        pos: quant::quantize_pos3([50.0, y, 24.0]),
        ..record(7, 2, 50.0, anim::SWING, 0)
    };
    // Facing +X: a striker at -Y is on the right, and the view turns left, away from it.
    let taken = |w: &Word, s: &EntityState| {
        jolt_taken(
            w,
            Some(s),
            Some(&pack),
            (Vec3::new(0.0, 0.0, 24.0), 0.0),
            rate,
            0,
        )
    };
    assert_eq!(
        taken(&word(0), &striker("overhead", -30.0)),
        Some((0.8, -1.4, 0.09))
    );
    assert_eq!(
        taken(&word(0), &striker("overhead", 30.0)),
        Some((-0.8, -1.4, 0.09))
    );
    assert_eq!(
        taken(&word(0), &striker("sword", 30.0)),
        None,
        "a light blow"
    );
    assert_eq!(taken(&word(5), &striker("overhead", 30.0)), None, "blocked");
    let dt = rate.dt();
    if let Some(d) = pack.abilities.iter().find(|d| {
        weight_of(&d.ability, dt)
            == Weight {
                heavy: false,
                shove: true,
            }
    }) {
        assert_eq!(taken(&word(0), &striker(&d.key, 0.0)), Some(JOLT_SHOVED));
    }
}

/// The test pack's sword holds 30 ms: whole ticks of the rate.
fn sword_hold_ticks(rate: TickRate) -> u32 {
    rate.ms_to_ticks(30)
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
                // The hold is a form of the word too (FEEL.md 3.6).
                let why = why.or(found.holds.clone());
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

/// RA2 (review of PR 224), finding P1: what a scene of the zone's own found of the words of
/// a lasting harm's pulses (`HitKind::Dot`) against the words of blows.
#[derive(Clone, Copy, Debug, Default)]
struct Ra2Words {
    /// Words of the kind that were shown (another's view) or came (the struck body's own).
    words: usize,
    /// Another client's view (`App::told`: `held_by`, `flinch_of`): the struck body held,
    /// its striker's swing held, the struck body flinching, and flinching hard.
    held_struck: usize,
    held_striker: usize,
    flinched: usize,
    flinched_hard: usize,
    /// The struck body's own client, as the word comes (`App::own_struck`: `own_struck_of`,
    /// `jolt_taken`): its own pose and view model held, its flinch, hard, its camera jolted.
    own_held: usize,
    own_flinched: usize,
    own_flinched_hard: usize,
    own_jolted: usize,
    /// The striker's own client (`App::told`'s `own_blow`: an own blow became active within
    /// `OWN_WORD_SECS`), by the zone's own ticks and a round trip of two `LATENCY`.
    by_own_rule: usize,
}

impl Ra2Words {
    fn add(&mut self, o: &Ra2Words) {
        self.words += o.words;
        self.held_struck += o.held_struck;
        self.held_striker += o.held_striker;
        self.flinched += o.flinched;
        self.flinched_hard += o.flinched_hard;
        self.own_held += o.own_held;
        self.own_flinched += o.own_flinched;
        self.own_flinched_hard += o.own_flinched_hard;
        self.own_jolted += o.own_jolted;
        self.by_own_rule += o.by_own_rule;
    }
}

/// A scene of the zone's own (`gm_core::sim::Zone`, the test pack, which mirrors the shipped
/// rows): a striker 50 units from a body gives it a lasting harm with `first` (pressed
/// until `fight_at` seconds), then fights on at it with `then`, pressing whenever no script
/// of its runs; the body never dies and is not pushed from its place. The zone's snapshots
/// (every tick, full) and its words reach a client `LATENCY` later, the words just before
/// their tick's snapshot (`Run::tick`). With `own`, the client is the struck body's; else a
/// third body's, standing by. Each frame (60 a second) is `App::told`'s: the words due are
/// asked whom they hold and who flinches; a word about the own body is asked as it comes
/// what it does to the own body and the camera. Counted by the kind the zone gave each
/// word, which the wire does not carry.
/// What comes to the client in the pulse scene, and when: a word of the zone's with its kind,
/// a snapshot's bytes.
type Sent = (f32, Option<(Word, gm_core::sim::HitKind)>, Option<Vec<u8>>);

fn ra2_pulse_scene(
    rate: TickRate,
    kit: (&str, &str),
    first_is_primary: bool,
    fight_at: f32,
    secs: f32,
    own: bool,
) -> (Ra2Words, Ra2Words) {
    use gm_core::sim::{HitKind, Zone, ZoneEvent};
    let world = BoxWorld::floor();
    let pack = test_content::pack(rate);
    let dt = rate.dt();
    let mut zone = Zone::new(rate, 5, Vec::new(), pack.clone());
    // The client's body first, so that it is `OWN_ID`: the struck body, or a bystander.
    let plain = test_content::phase2_build(&pack);
    let struck_at = Vec3::new(50.0, 0.0, 24.0);
    let me_at = if own {
        struck_at
    } else {
        Vec3::new(0.0, -400.0, 24.0)
    };
    let me = zone.add_player_at(plain.clone(), 0, me_at, 180.0);
    assert_eq!(me, OWN_ID);
    let build = gm_core::build::Build {
        primary: pack.find(kit.0).expect(kit.0),
        secondary: pack.find(kit.1).expect(kit.1),
        ..test_content::phase2_build(&pack)
    };
    let striker = zone.add_player_at(build, 2, Vec3::new(0.0, 0.0, 24.0), 0.0);
    let struck = if own {
        me
    } else {
        zone.add_player_at(plain, 3, struck_at, 180.0)
    };
    let sheet = test_content::phase2_sheet(rate);
    let mut c = ClientState::new(OWN_ID, rate, sheet);
    let record_of = |zone: &Zone, id: u32| {
        let p = zone.player(id).expect("in the zone");
        let own = id == OWN_ID;
        EntityState {
            id,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: if own { 0 } else { 2 },
                aspects: 1,
            },
            pos: quant::quantize_pos3(p.mover.mv.origin.to_array()),
            yaw: quant::yaw_to_wire(p.mover.yaw),
            pitch: quant::pitch_to_wire(0.0),
            vel: own.then(|| quant::quantize_vel3([0.0; 3])),
            anim: p.anim,
            acting: p.acting,
            health: own.then_some(100),
            flags: flags::ALIVE | flags::ON_GROUND,
            // (Its statuses as the zone sends them: what the interim rule reads.)
            status: p.mover.statuses.mask(),
        }
    };
    let frame_dt = 1.0 / 60.0;
    let mut to_client: Vec<Sent> = Vec::new();
    let mut labels: Vec<(Word, HitKind)> = Vec::new();
    let mut told = Told::default();
    let (mut blows, mut pulses) = (Ra2Words::default(), Ra2Words::default());
    let (mut next_zone, mut next_frame) = (dt, 0.5 * frame_dt);
    let mut arrived = 0.0;
    let mut taken = (0, 0.0);
    let mut pressed = false;
    let mut tick = 0u32;
    let mut accumulator = 0.0;
    // The zone's tick the striker's last swing became active on.
    let (mut swing_at, mut was_swinging) = (None::<u32>, false);
    while next_zone.min(next_frame) < secs {
        if next_zone <= next_frame {
            let now = next_zone;
            next_zone += dt;
            tick += 1;
            let idle = zone
                .player(striker)
                .is_some_and(|p| p.mover.script.is_none());
            let press = idle && !pressed;
            pressed = press;
            let first = now < fight_at;
            let button = if first == first_is_primary {
                buttons::PRIMARY
            } else {
                buttons::SECONDARY
            };
            let input = Input {
                buttons: if press { button } else { 0 },
                yaw: 0.0,
                ..Input::default()
            };
            zone.queue_input(striker, tick, input, 0);
            let stand = Input {
                yaw: 180.0,
                ..Input::default()
            };
            zone.queue_input(struck, tick, stand, 0);
            if !own {
                zone.queue_input(me, tick, stand, 0);
            }
            zone.step(&world);
            if let Some(p) = zone.player_mut(struck) {
                p.health = p.max_health();
                p.mover.mv.origin = struck_at;
                p.mover.mv.velocity = Vec3::ZERO;
            }
            let swinging = zone.player(striker).is_some_and(|p| p.anim == anim::SWING);
            if swinging && !was_swinging {
                swing_at = Some(zone.tick);
            }
            was_swinging = swinging;
            for e in std::mem::take(&mut zone.events) {
                let ZoneEvent::Hit {
                    attacker,
                    target,
                    amount,
                    kind,
                    absorbed,
                    at,
                    matchup,
                    ability,
                } = e
                else {
                    continue;
                };
                if attacker != striker || target != struck || now < fight_at {
                    continue;
                }
                let word = Word {
                    stamp: 0,
                    by: attacker,
                    said: Said::Hit {
                        on: target,
                        at,
                        amount: amount.max(0) as u32,
                        absorbed: absorbed.max(0) as u32,
                        matchup,
                        killed: false,
                        ability,
                    },
                };
                // The striker's own client: a word of its hand within a second of its blow.
                let lag = (2.0 * LATENCY / dt).ceil() as i32;
                let lately = swing_at.is_some_and(|s| {
                    let ago = gm_core::sim::tick_delta(zone.tick, s) + lag;
                    ago >= 0 && ago as f32 * dt <= OWN_WORD_SECS
                });
                let count = if kind == HitKind::Dot {
                    &mut pulses
                } else {
                    &mut blows
                };
                count.by_own_rule += lately as usize;
                to_client.push((now + LATENCY, Some((word, kind)), None));
            }
            let mut s = Snapshot::new(zone.tick);
            s.own = OwnState {
                stamina: c.sheet.derived.stamina as u16,
                focus: c.sheet.derived.focus as u16,
                ..OwnState::default()
            };
            s.entities = if own {
                vec![record_of(&zone, me), record_of(&zone, striker)]
            } else {
                vec![
                    record_of(&zone, me),
                    record_of(&zone, striker),
                    record_of(&zone, struck),
                ]
            };
            s.normalize(None);
            to_client.push((now + LATENCY, None, Some(s.encode(None))));
        } else {
            let now = next_frame;
            next_frame += frame_dt;
            let due = to_client.iter().take_while(|(at, _, _)| *at <= now).count();
            for (at, word, snapshot) in to_client.drain(..due) {
                if let Some(bytes) = snapshot {
                    c.on_snapshot(&world, &bytes).expect("a snapshot");
                    arrived = at;
                    if c.newest_tick != taken.0 {
                        taken = (c.newest_tick, now);
                    }
                }
                let Some((word, kind)) = word else { continue };
                // `App::on_hit`: stamped as it comes, with the zone's tick as reckoned
                // (`stamp_at`), and, about the own body, felt as it comes (`App::own_struck`).
                let w = Word {
                    stamp: stamp_at(&c, taken, now - frame_dt),
                    ..word
                };
                let count = if kind == HitKind::Dot {
                    &mut pulses
                } else {
                    &mut blows
                };
                if about_own(&w, OWN_ID) {
                    let newest = c.tracks().get(&w.by).and_then(|t| t.samples.back());
                    let newest = newest.map(|(_, e)| e);
                    let at = (c.mover.mv.origin, c.mover.yaw);
                    // (The own statuses as the zone's own state carries them.)
                    let status = zone.player(OWN_ID).map_or(0, |p| p.mover.statuses.mask());
                    let (hold, flinch) = own_struck_of(&w, newest, Some(&pack), at, rate, status);
                    let jolt = jolt_taken(&w, newest, Some(&pack), at, rate, status);
                    count.words += 1;
                    count.own_held += hold.is_some() as usize;
                    count.own_flinched += flinch.is_some() as usize;
                    count.own_flinched_hard += (flinch == Some(true)) as usize;
                    count.own_jolted += jolt.is_some() as usize;
                }
                told.push(w);
                labels.push((w, kind));
            }
            if c.newest_tick == 0 {
                continue;
            }
            // The own body faces its striker, as the person turned it (`App::predict`).
            accumulator += frame_dt;
            while own && accumulator >= dt {
                let facing = Input {
                    yaw: 180.0,
                    ..Input::default()
                };
                c.local_tick(&world, facing);
                accumulator -= dt;
            }
            // `App::told`.
            let at_tick = c.render_tick((now - arrived) / dt) as f64;
            let t = at_tick.floor() as u32;
            let others = c.others_at(at_tick);
            let hold = gm_net::bands::band_interval(rate, f32::INFINITY);
            let stance = |id: u32| others.iter().find(|e| e.id == id).map(|e| e.anim);
            let coming = |id: u32| coming_of(&c, id, stance(id), t);
            for w in told.due(t, OWN_ID, hold, coming, |_| false) {
                let at = labels.iter().position(|(l, _)| *l == w).expect("labelled");
                let (_, kind) = labels.remove(at);
                let count = if kind == HitKind::Dot {
                    &mut pulses
                } else {
                    &mut blows
                };
                if about_own(&w, OWN_ID) {
                    continue;
                }
                count.words += 1;
                let held = held_by(&w, OWN_ID, &others, Some(&pack), None, rate);
                count.held_struck += held.iter().any(|(k, _)| *k == struck) as usize;
                count.held_striker += held.iter().any(|(k, _)| *k == striker) as usize;
                let me_at = (c.mover.mv.origin, c.mover.yaw);
                let felt = flinch_of(&w, OWN_ID, &others, Some(&pack), None, me_at, rate);
                count.flinched += felt.is_some() as usize;
                count.flinched_hard += felt.is_some_and(|(_, hard)| hard) as usize;
            }
        }
    }
    (blows, pulses)
}

/// RA2, finding P1. FEEL.md 9 (the flinch, decided 1): "A blow's word alone makes a body
/// flinch: a bolt's, an area's and a pulse's do not (their striker is drawn in no blow, and
/// a burn's flinch every second would read as a tic)"; 3.6 holds poses and jolts the camera
/// for blows. The wire's `Hit` carries no kind, and the client takes a word for a blow's
/// whenever its striker is drawn in a blow (`blow_of`), acts one in its newest record
/// (`newest_blow`) or, of the own hand, struck within a second (`OWN_WORD_SECS`). A body
/// that gives a lasting harm and fights on: its pulses are words of its hand.
#[test]
fn a_pulse_s_word_is_felt_by_nobody() {
    let mut wrong = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        // The dagger's essence, Shadow Slash (Bleed, 10 s), then the dagger's chain; the
        // Venomer (creatures.toml): Venom Thorn (Bleed, 12 s, three at once), then its Kick.
        for (name, kit, first_is_primary, fight_at, secs) in [
            (
                "a dagger: Shadow Slash, then stabs",
                ("dagger", "shadow_slash"),
                false,
                0.6,
                10.0,
            ),
            (
                "the Venomer: thorns, then kicks",
                ("venom_thorn", "kick"),
                true,
                5.5,
                16.0,
            ),
        ] {
            for own in [false, true] {
                // Eight fights, each begun an eighth of a second later against the zone's
                // pulses (which fall on its whole seconds), summed.
                let (mut blows, mut pulses) = (Ra2Words::default(), Ra2Words::default());
                for phase in 0..8 {
                    let later = phase as f32 * 0.125;
                    let (b, p) = ra2_pulse_scene(
                        rate,
                        kit,
                        first_is_primary,
                        fight_at + later,
                        secs + later,
                        own,
                    );
                    blows.add(&b);
                    pulses.add(&p);
                }
                let who = if own {
                    "the struck body's own client"
                } else {
                    "a third body's client"
                };
                println!("ra2 P1: {} Hz, {name}, {who}:", rate.hz());
                for (what, n) in [("blows", blows), ("pulses", pulses)] {
                    if own {
                        println!(
                            "ra2 P1:   {what}: {} words came; the own pose held by {}, the own \
                             body flinched by {} (hard by {}), the camera jolted by {}",
                            n.words, n.own_held, n.own_flinched, n.own_flinched_hard, n.own_jolted
                        );
                    } else {
                        println!(
                            "ra2 P1:   {what}: {} words shown; the struck body held by {}, the \
                             striker's swing held by {}, a flinch by {} (hard by {}); on the \
                             striker's own client {} would be its blow's",
                            n.words,
                            n.held_struck,
                            n.held_striker,
                            n.flinched,
                            n.flinched_hard,
                            n.by_own_rule
                        );
                    }
                }
                assert!(pulses.words >= 3, "{name}: {} pulses", pulses.words);
                wrong += pulses.held_struck
                    + pulses.held_striker
                    + pulses.flinched
                    + pulses.own_held
                    + pulses.own_flinched
                    + pulses.own_jolted;
            }
        }
    }
    assert_eq!(
        wrong, 0,
        "a pulse's word held a pose, made a body flinch or jolted the camera"
    );
}

/// RA2 (review of PR 224), J1: the camera's jolt under many blows, a measurement (no
/// assertion). `strikers` bodies each land a heavy blow on the own body once every `every`
/// seconds at moments of their own, from the right and from the left by turns
/// (`JOLT_TAKEN`); the own body lands one of its own every second (`JOLT_GIVEN`); with
/// `down`, it is knocked down every ten seconds (`JOLT_DOWN`). The view's turn each frame
/// is `Impulse::angles` after `Impulse::step`, as `App::online_frame` and `own_view` make it.
/// RA2's J1, held by the architect's bounds (FEEL.md 3.6): under one to fifteen heavy
/// strikers, a heavy blow of the own hand a second and a knockdown every ten, the view is
/// never more than 1.5 degrees off its aim and takes one jolt in a quarter of a second at
/// most.
#[test]
fn the_jolt_under_many_blows_is_bounded() {
    for fps in [60.0f32, 144.0] {
        for (strikers, every, down) in [
            (1usize, 1.0f32, false),
            (3, 1.0, false),
            (8, 1.0, false),
            (15, 1.0, true),
            (15, 0.5, true),
        ] {
            let dt = 1.0 / fps;
            let mut rng = gm_core::rng::Rng::new(7);
            let mut next: Vec<f32> = (0..strikers).map(|_| rng.range_f32(0.0, every)).collect();
            let (mut own_next, mut down_next) = (0.3f32, 2.0f32);
            let mut i = Impulse::default();
            let (mut last, mut path, mut step_most, mut over_one, mut most_kept) =
                ((0.0f32, 0.0f32), 0.0f32, 0.0f32, 0usize, 0usize);
            let mut turns = 0usize;
            let mut last_dir = 0.0f32;
            let (mut kept, mut taken) = (0usize, Vec::<f32>::new());
            let frames = (60.0 * fps) as usize;
            for f in 0..frames {
                let now = f as f32 * dt;
                i.step(dt);
                for (k, at) in next.iter_mut().enumerate() {
                    if now >= *at {
                        *at += every * rng.range_f32(0.8, 1.2);
                        let (yaw, pitch, third) = JOLT_TAKEN;
                        i.add((if k % 2 == 0 { yaw } else { -yaw }, pitch, third));
                    }
                }
                if now >= own_next {
                    own_next += 1.0;
                    i.add(JOLT_GIVEN);
                }
                if down && now >= down_next {
                    down_next += 10.0;
                    i.add(JOLT_DOWN);
                }
                let a = i.angles();
                assert!(
                    (a.0 * a.0 + a.1 * a.1).sqrt() <= JOLT_MOST + 1e-4,
                    "{fps} fps, {strikers} strikers: the view {a:?} off"
                );
                if i.jolts.len() > kept {
                    taken.retain(|t| now - *t < JOLT_EVERY - 1e-4);
                    assert!(
                        taken.is_empty(),
                        "{fps} fps: two jolts within a quarter second"
                    );
                    taken.push(now);
                }
                kept = i.jolts.len();
                let d = ((a.0 - last.0).powi(2) + (a.1 - last.1).powi(2)).sqrt();
                path += d;
                step_most = step_most.max(d);
                over_one += ((a.0 * a.0 + a.1 * a.1).sqrt() > 1.0) as usize;
                // A change of the pitch's way of going: half a shake.
                let dir = (a.1 - last.1).signum();
                if dir != 0.0 && dir != last_dir {
                    turns += 1;
                    last_dir = dir;
                }
                most_kept = most_kept.max(i.jolts.len());
                last = a;
            }
            println!(
                "jolt bound: {fps:.0} fps, {strikers:2} heavy striker(s) every {every:.1} s{}: the \
                 view travels {:.1} degrees a second, the largest step {:.2} degrees in one \
                 frame ({:.0} degrees a second), {:.1} shakes a second, {:.0}% of the time \
                 more than a degree off; at most {most_kept} jolts kept",
                if down { ", a knockdown every 10 s" } else { "" },
                path / 60.0,
                step_most,
                step_most * fps,
                turns as f32 / 2.0 / 60.0,
                100.0 * over_one as f32 / frames as f32
            );
        }
    }
}

/// RA2 (review of PR 224), finding O1: the PR's own measurement (`zone_case`, FEEL.md 9's
/// table: how often the own client holds its striker and the zone's word never comes, and
/// how often the word comes with no hold), run again where the PR did not run it: against a
/// body that dodges (the kit's dash: untouchable for 150 ms; the zone tests the blow where
/// the body stood at the press's view tick and then refuses it, `apply_damage`'s
/// `invulnerable`), and on links faster and slower than the game's 150 ms (the zone's clamp
/// of the rewind is `min(13, half_rtt + 8)` ticks, the client's test takes 13). The
/// architect's rule: a hold with no hit in more than one blow in twenty puts the own hold on
/// the word. No assertion: the numbers are for him.
#[test]
fn the_own_hold_comes_only_with_the_word() {
    let line = |what: &str, all: &[Swung]| {
        let n = all.len().max(1);
        let held = all.iter().filter(|s| s.held).count();
        let hit = all.iter().filter(|s| s.hit).count();
        let hold_no_hit = all.iter().filter(|s| s.held && !s.hit).count();
        let hit_no_hold = all.iter().filter(|s| s.hit && !s.held).count();
        println!(
            "own hold: {what}: {} blows, {held} held, {hit} hit; held and no word {hold_no_hit} \
             ({:.1}%), a word and no hold {hit_no_hold} ({:.1}%)",
            all.len(),
            100.0 * hold_no_hit as f32 / n as f32,
            100.0 * hit_no_hold as f32 / n as f32
        );
        assert_eq!(hold_no_hit, 0, "{what}: a hold with no word");
    };
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        // A body that dodges: a tenth of a second after the sword's wind-up begins (a bot's
        // answer, or a guess), a quarter of a second after Mighty Strike's (a person's).
        for (blow, react) in [("sword", 0.10f32), ("overhead", 0.25), ("overhead", 0.30)] {
            let mut all = Vec::new();
            for seed in 0..12 {
                let moves = Moves::Dodger(react);
                let (swung, _, _) = zone_case(rate, 11 + seed, blow, moves, 40.0, true, Net::GAME);
                all.extend(swung);
            }
            let what = format!(
                "{hz} Hz, 150 ms, {blow}, a body that dodges {:.0} ms into the wind-up",
                react * 1000.0
            );
            line(&what, &all);
        }
        // Other links, the scenes of the PR's table (a body fighting on its feet).
        for (ms, one_way) in [
            (20, 0.010f32),
            (60, 0.030),
            (100, 0.050),
            (150, 0.075),
            (250, 0.125),
        ] {
            for loss in [0.0f32, 0.03] {
                let net = Net {
                    one_way,
                    jitter: (one_way * 0.13).max(0.002),
                    loss,
                };
                for (blow, seeds) in [("sword", 24u64), ("overhead", 6)] {
                    let mut all = Vec::new();
                    for seed in 0..seeds {
                        let (swung, _, _) =
                            zone_case(rate, 11 + seed, blow, Moves::Fighter, 40.0, true, net);
                        all.extend(swung);
                    }
                    let what = format!(
                        "{hz} Hz, {ms} ms round trip, {:.0}% lost, {blow}, a body fighting",
                        loss * 100.0
                    );
                    line(&what, &all);
                }
            }
        }
    }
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
            staggers: false,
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
    /// RA2's W1: how often the hit's word held the body struck and its striker (`held_by`;
    /// the flinch is made by the same test of the striker's blow, `blow_of`).
    held_struck: u32,
    held_striker: u32,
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
    let mut effects = Effects::shipped();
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
    let mut taken = (0, 0.0);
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
                Comes::Word => told.push(word_at(&c, taken, now - frame_dt, id, TARGET_ID, at)),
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
                    if c.newest_tick != taken.0 {
                        taken = (c.newest_tick, now);
                    }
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
        let held = told_step(
            &mut told,
            &c,
            t,
            rate,
            &others,
            own,
            &mut effects,
            &mut scene,
            &mut combo,
            Some(pack),
        );
        for (key, _) in held {
            found.held_striker += u32::from(key == id);
            found.held_struck += u32::from(key == TARGET_ID);
        }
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
        read_tracks(&mut scene, c.tracks(), (t, c.newest_tick), &|_, _| false);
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
    // Hits shown with nobody held (RA2's W1), and of them those whose blow no frame drew.
    let (mut unheld, mut undrawn) = (0u32, 0u32);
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
                                staggers: false,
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
                            // RA2's W1: a hit shown while its striker's blow is drawn holds the
                            // body struck (and, by the same test, makes it flinch), in every
                            // weather where the rule above holds; one whose blow no frame drew
                            // (its swing and its recovery lost) holds nobody, and is counted.
                            if f.sparks == 1 && f.held_struck == 0 {
                                if never_early && f.struck.is_some() {
                                    why.push("the hit shown and the body struck not held");
                                }
                                unheld += 1;
                                undrawn += u32::from(f.struck.is_none());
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
        "weather \"{}\": {counted} cases, {} wrong; {unheld} hits shown with the body struck \
         not held, {undrawn} of them with no frame of the blow drawn",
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
    let mut effects = Effects::shipped();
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
/// ticks before comes, saying what the zone's body did on that tick: `said` (the dash; a
/// reload or an item's use, since review RA3's edge of F6) until the press, then the
/// blow's own stances.
fn own_after_dash_case(
    rate: TickRate,
    fps: f32,
    phase: f32,
    rtt: u32,
    said: u8,
) -> (Moments, u32, u32) {
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[]))
        .expect("a snapshot");
    let dt = rate.dt();
    let frame_dt = 1.0 / fps;
    let set = made_up_set();
    let mut animator = Animator::new(anim::IDLE);
    let mut effects = Effects::shipped();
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
                    ..record(OWN_ID, 1, 0.0, script.unwrap_or(said), 0)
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
        for (rtt_ms, said) in [40.0_f32, 80.0, 120.0, 160.0, 200.0, 250.0]
            .into_iter()
            .flat_map(|r| [anim::DASH, anim::RELOAD, anim::USE].map(|s| (r, s)))
        {
            let rtt = (rtt_ms / 1000.0 / dt).round().max(1.0) as u32;
            let (mut cases, mut late, mut never, mut worst) = (0, 0, 0, 0.0_f32);
            for fps in FPS {
                for p in 0..PHASES {
                    let (m, slashes, cues) =
                        own_after_dash_case(rate, fps, p as f32 / PHASES as f32, rtt, said);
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
                "{hz} Hz, the sword (wind-up {windup} ticks, {:.0} ms) after stance {said}, a \
                 round trip of {rtt} ticks ({:.0} ms): of {cases} blows heard at their strike, \
                 the slash a frame or more after its sound in {late} (up to {worst:.0} ms), \
                 never made in {never}",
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

fn off(a: f32, b: f32) -> f32 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

#[test]
fn the_own_classic_guard_let_go_stands_as_it_was_left_however_late_the_zone_is() {
    use gm_core::sim::GuardState;
    use gm_core::vocab::Mode;
    let rate = TickRate::COMBAT;
    let pack = test_content::pack(rate);
    let world = BoxWorld::floor();
    let (enemy, camera) = (90.0, 200.0);
    let foe = EntityState {
        pos: quant::quantize_pos3([0.0, 60.0, 24.0]),
        ..record(TARGET_ID, 3, 0.0, anim::IDLE, 0)
    };
    for (preset, pose) in [("ironclad", anim::GUARD), ("blade", anim::PARRY)] {
        for late in [1, 5, 20, 35] {
            for target in [0, TARGET_ID] {
                let build = gm_core::build::Build {
                    mode: Mode::Rpg,
                    ..pack.build(preset).unwrap().clone()
                };
                let sheet = gm_core::build::Sheet::new(build, &pack, 1);
                let mut c = ClientState::new(OWN_ID, rate, sheet);
                c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[foe]))
                    .unwrap();
                let mut drawn = Facing::placed(camera);
                let mut guarded = Vec::new();
                let mut tail = 0;
                for i in 0..160 {
                    let input = Input {
                        yaw: camera,
                        buttons: if i < 40 { buttons::GUARD } else { 0 },
                        target,
                        ..Input::default()
                    };
                    c.local_tick(&world, input);
                    guarded.push(c.mover.guard != GuardState::None);
                    c.own_anim = match i >= late && guarded[i - late] {
                        true => pose,
                        false => anim::IDLE,
                    };
                    let shown = own_anim_of(&c);
                    let (look, free) = facing::own_look(&c.mover, Mode::Rpg, camera);
                    let stance = drawn.stance(shown, Vec3::ZERO, rate.dt());
                    let yaw = drawn.turn(look, Vec3::ZERO, stance, free, rate.dt());
                    tail += u32::from(shown == pose && !guarded[i]);
                    assert!(
                        i < 10 || off(yaw, enemy) < 0.5,
                        "{preset}, {late} ticks late, tick {i}: drawn at {yaw}"
                    );
                }
                assert!(guarded[5] && !guarded[159]);
                assert_eq!(tail, late as u32, "the pose outlives the guard");
            }
        }
    }
}

#[test]
fn anothers_classic_guard_let_go_stands_as_it_was_left_however_late_the_word_is() {
    let rate = TickRate::COMBAT;
    let world = BoxWorld::floor();
    let (enemy, camera) = (90.0, 200.0);
    for pose in [anim::GUARD, anim::PARRY] {
        for gap in [1, 2, 6, 20] {
            for (mode, stays) in [(flags::RPG, true), (0, false)] {
                let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
                let told = |yaw: f32, stance: u8| EntityState {
                    yaw: quant::yaw_to_wire(yaw),
                    flags: flags::ALIVE | flags::ON_GROUND | mode,
                    ..record(TARGET_ID, 3, 50.0, stance, 0)
                };
                let ticks = (1..=30).chain(30 + gap..80);
                for tick in ticks {
                    let body = match tick <= 30 {
                        true => told(enemy, pose),
                        false => told(camera, anim::IDLE),
                    };
                    c.on_snapshot(&world, &snapshot(&c, tick, Some(100), &[body]))
                        .unwrap();
                }
                let mut drawn = Facing::placed(enemy);
                let mut most = 0.0f32;
                for step in 0..280 {
                    let at = 5.0 + step as f64 * 0.25;
                    let e = c.others_at(at)[0];
                    let (look, free) = facing::other_look(Some(&c), &e, at);
                    let dt = rate.dt() * 0.25;
                    let stance = drawn.stance(e.anim, Vec3::ZERO, dt);
                    let yaw = drawn.turn(look, Vec3::ZERO, stance, free, dt);
                    most = most.max(off(yaw, enemy));
                }
                assert_eq!(most < 0.5, stays, "{pose}, {gap} ticks apart: {most}");
            }
        }
    }
}

#[test]
fn a_body_that_nothing_hurts_is_known_to_the_classic_style() {
    let rate = TickRate::TOWN;
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let other = record(TARGET_ID, 3, 200.0, anim::IDLE, 0);
    c.on_snapshot(&BoxWorld::floor(), &snapshot(&c, 1, Some(100), &[other]))
        .expect("a snapshot");
    let seen = |c: &ClientState| {
        let bodies = rpg_bodies_of(c);
        let body = bodies.iter().find(|b| b.id == TARGET_ID).expect("in sight");
        (body.enemy, body.unhurt)
    };
    assert_eq!(seen(&c), (true, false));
    c.set_unhurt([TARGET_ID]);
    assert_eq!(seen(&c), (false, true));
}

struct Homed {
    ends: Vec<Vec3>,
    near: f32,
}

fn homing_case(
    rate: TickRate,
    fps: f32,
    phase: f32,
    latency: f32,
    (dist, runs): (f32, f32),
    known: bool,
) -> Result<Homed, String> {
    const SPEED: f32 = 2000.0;
    const RADIUS: f32 = 3.0;
    const SHOT: u32 = 700;
    const BOLT: u32 = 500;
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN_ID, rate, test_content::phase2_sheet(rate));
    let dt = rate.dt();
    let from = Vec3::new(0.0, 0.0, 40.0);
    let feet_at = |tick: f32| Vec3::new(dist, runs * (tick * dt - 0.3), 24.0);
    let body_at = |tick: f32| {
        let frame = crate::rpg::frame_of(1);
        gm_core::sim::capsule_at(feet_at(tick), Hull::Player, frame, false)
    };
    let man = |tick: u32| EntityState {
        pos: quant::quantize_pos3(feet_at(tick as f32).into()),
        health: Some(100),
        ..record(TARGET_ID, 3, dist, anim::IDLE, 0)
    };
    c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[man(1)]))
        .expect("a snapshot");
    let mut effects = Effects::shipped();
    let mut mesh = FxMesh::default();
    let mut shown_tick = gm_net::client::Shown::default();
    let mut zone: Vec<(u32, Vec3)> = Vec::new();
    let mut spawned = u32::MAX;
    let mut hit: Option<(u32, Vec3)> = None;
    let (mut next, mut arrived, mut fired) = (2, 0.0, false);
    let mut was: Option<Vec3> = None;
    let mut found = Homed {
        ends: Vec::new(),
        near: f32::INFINITY,
    };
    for frame in 0..(3.0 * fps) as usize {
        let now = phase / fps + frame as f32 / fps;
        while next as f32 * dt + latency <= now {
            let at = zone.iter().find(|(tick, _)| *tick == next).map(|z| z.1);
            let bolt = at.map(|at| EntityState {
                id: BOLT,
                spawn: SpawnInfo::Projectile {
                    owner: OWN_ID,
                    def: 0,
                    input_tick: SHOT,
                    ability: 0,
                },
                pos: quant::quantize_pos3(at.into()),
                vel: Some(quant::quantize_vel3([SPEED, 0.0, 0.0])),
                ..record(BOLT, 1, 0.0, 0, 0)
            });
            let mut s = Snapshot::new(next);
            s.entities = [man(next)].into_iter().chain(bolt).collect();
            s.normalize(None);
            if bolt.is_none() && spawned != u32::MAX && next > spawned {
                let last = zone.last().map_or(spawned, |z| z.0.max(spawned));
                if next == last + 1 {
                    s.removed = vec![BOLT];
                }
            }
            c.on_snapshot(&world, &s.encode(None)).expect("a snapshot");
            arrived = next as f32 * dt + latency;
            next += 1;
        }
        let want = c.wanted_tick((now - arrived) / dt);
        let at = if next > 2 {
            shown_tick.after(1.0 / fps, want, c.newest_tick, rate)
        } else {
            want
        };
        effects.begin(1.0 / fps);
        let mut ended = false;
        if effects.flying() {
            heard_own_bolts(&c, &mut effects, dt, &|_| true);
            let bodies: Vec<_> = rpg_bodies_of(&c)
                .iter()
                .map(|b| (b.id, b.capsule()))
                .collect();
            for (end, _) in effects.fly(&world, &bodies) {
                found.ends.push(end);
                found.near = found
                    .near
                    .min(bodies[0].1.distance_sq(end).sqrt() - bodies[0].1.radius);
                ended = true;
            }
        }
        let mut of_the_zone = 0;
        for e in c.others_at(at) {
            if let SpawnInfo::Projectile { input_tick, .. } = e.spawn {
                if effects.flies(input_tick) {
                    effects.ride(input_tick, e.id, e.pos, e.vel);
                } else {
                    of_the_zone += 1;
                }
            }
        }
        let launched = !fired && now >= 0.3;
        if launched {
            fired = true;
            let sight = Vec3::new(dist, runs * (at as f32 * dt - 0.3), 40.0);
            let vel = (sight - from).normalize() * SPEED;
            spawned = ((now + latency) / dt).ceil() as u32;
            let view = at as u32;
            let cap = (latency / dt).ceil() as u32 + gm_core::sim::REWIND_ALLOWANCE_TICKS;
            let cap = cap.min(gm_core::sim::MAX_REWIND_TICKS);
            let lag = spawned.saturating_sub(view).min(cap);
            let (mut pos, mut way) = (from, vel);
            for tick in spawned - lag..spawned + (2.0 / dt) as u32 {
                let there = body_at(tick as f32);
                way = gm_core::sim::home(way, there.center() - pos, dt);
                let to = pos + way * dt;
                if let Some(f) = gm_core::geom::sweep_sphere_capsule(pos, to, RADIUS, &there) {
                    hit = Some((tick.max(spawned), pos.lerp(to, f)));
                    break;
                }
                pos = to;
                if tick >= spawned {
                    zone.push((tick, pos));
                }
            }
            effects.launch(crate::fx::Shot {
                tick: SHOT,
                from,
                vel,
                fall: 0.0,
                radius: RADIUS,
                life: 2.0,
                pierce: 0,
                ink: crate::fx::BOLT,
            });
            effects.it_homes(known.then_some(TARGET_ID));
        }
        mesh.clear();
        effects.draw(Vec3::new(0.0, -300.0, 60.0), &mut mesh);
        effects.end();
        let drawn = effects.bolts_drawn() + of_the_zone;
        let over = !found.ends.is_empty() && !ended;
        if fired && drawn != usize::from(!over) {
            return Err(format!("{drawn} bolts {:.3} s after the hand", now - 0.3));
        }
        let head =
            (effects.bolts_drawn() > 0).then(|| Vec3::from(mesh.verts[mesh.verts.len() - 3].pos));
        if let (Some(was), Some(is)) = (was, head) {
            let step = (is - was).length() / (SPEED / fps);
            if step > 1.6 || (step < 0.4 && !ended) {
                return Err(format!("a step of {step:.2} {:.3} s on", now - 0.3));
            }
        }
        was = head;
        if let Some((_, place)) = hit.filter(|(tick, _)| known && *tick < next)
            && head.is_some_and(|head| (head - place).length() > 48.0)
            && !ended
            && !effects.inbound(place)
        {
            return Err(format!(
                "its number is there before it {:.3} s on",
                now - 0.3
            ));
        }
        c.prune(at);
    }
    Ok(found)
}

#[test]
fn a_homing_bolt_is_one_bolt_from_the_hand_to_its_end() {
    let known = [
        (200.0, 0.0),
        (440.0, 0.0),
        (440.0, 300.0),
        (900.0, 0.0),
        (900.0, 300.0),
        (1600.0, 300.0),
    ];
    let mut wrong = Vec::new();
    let mut counted = 0;
    let ways = known.into_iter().map(|way| (way, true));
    let ways: Vec<_> = ways.chain([((1600.0, 300.0), false)]).collect();
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        for latency in [0.005, 0.04, 0.1] {
            for &(way, known) in &ways {
                for fps in FPS {
                    for p in 0..PHASES {
                        counted += 1;
                        let phase = p as f32 / PHASES as f32;
                        let which = format!(
                            "{} Hz, {latency} s, {way:?}, known {known}, {fps} fps, phase {p}",
                            rate.hz()
                        );
                        match homing_case(rate, fps, phase, latency, way, known) {
                            Err(why) => wrong.push(format!("{which}: {why}")),
                            Ok(h) if h.ends.len() != 1 || h.near > 24.0 => {
                                wrong.push(format!("{which}: {:?} {}", h.ends, h.near));
                            }
                            Ok(_) => {}
                        }
                    }
                }
            }
        }
    }
    verdict("a homing bolt", counted, &wrong, "");
}
