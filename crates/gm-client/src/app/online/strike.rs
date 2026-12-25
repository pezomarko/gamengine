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
    // It bites four tenths into its active part (FEEL.md 3.6): a striker is held there.
    blow.contact = 14;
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
    /// The own body in the first person (FEEL.md 6): the first frame the view model is
    /// carried toward the cut, the first that nods the view (a blow struck with the hand
    /// empty), and the view model's dip on the frame the tick reached the swing and its
    /// largest swing over the case.
    view: Option<usize>,
    nod: Option<usize>,
    dip: f32,
    swung: f32,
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
/// tick `t`, shown in its forms (the combo counter among them) and handed to the sound; and
/// whose poses each holds (`held_by`, FEEL.md 3.6), by the avatars' keys, for the frame's
/// bodies to be held by: `true` for another striker's, which waits for its swing to bite
/// (`Avatars::bite`).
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
) -> Vec<(u32, f32, bool)> {
    let hold = gm_net::bands::band_interval(rate, f32::INFINITY);
    let stance = |id: u32| others.iter().find(|e| e.id == id).map(|e| e.anim);
    let coming = |id: u32| coming_of(c, id, stance(id), t);
    let due = told.due(t, OWN_ID, hold, coming, |at| effects.inbound(at));
    let mut holds = Vec::new();
    for w in due {
        // (The own body's part of a word about a blow on it is made as it comes, F2.)
        let mine = about_own(&w, OWN_ID);
        let ended = ended_blow(c, w.by, t, hold, pack);
        let held = held_by(&w, OWN_ID, others, pack, None, ended, rate);
        holds.extend(
            held.into_iter()
                .filter(|(key, _)| *key != OWN || !mine)
                .map(|(key, secs)| (key, secs, key == w.by && w.by != OWN_ID)),
        );
        *combo = combo_counted(*combo, &w, OWN_ID, Instant::now());
        if let Some(s) = show_hit(w, OWN_ID, own, others, effects) {
            scene.struck(s);
        }
    }
    holds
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
    /// The clips the striker plays: the made-up set by the made-up blade (`None`), or a
    /// bundle's set, by the sword's hold and the blow's own rows (the Soldier's own clips).
    clips: Option<&'a ClipSet>,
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
    /// What is wrong with the holds of its word (FEEL.md 3.6), when it had one; and the frame
    /// its striker's hold began after, once its swing bit.
    holds: Option<String>,
    bit: Option<usize>,
}

/// The holds of a case of another body's blow, against what its word should hold (FEEL.md
/// 3.6, `held_by`): once a key, the struck body's told on the frame the word is shown
/// (`on`), the striker's on the first frame from it whose render tick has reached its blow's
/// bite (`bite`: that frame, when the striker is drawn in its swing there; `None`, no hold:
/// its swing was never drawn, or it is drawn in its recovery by then); each pose still for
/// every frame that ends inside its hold and moving after it. `poses`: each frame's striker
/// and struck body as drawn (the own body is not drawn in these cases: its hold is only told).
fn holds_wrong(
    told: &[(usize, u32, f32)],
    poses: &[Option<(Pose, Pose, u8)>],
    on: Option<usize>,
    bite: Option<usize>,
    who: (u32, u32),
    fps: f32,
) -> Option<String> {
    let (striker, struck) = who;
    let Some(on) = on else {
        return Some("no frame showed the word".into());
    };
    // (The own body struck holds as its word comes, F2: not here.)
    let mut wanted: Vec<(usize, u32)> = (struck != OWN)
        .then_some((on, struck))
        .into_iter()
        .collect();
    wanted.extend(bite.map(|f| (f, striker)));
    let mut got: Vec<(usize, u32)> = told.iter().map(|(f, k, _)| (*f, *k)).collect();
    wanted.sort_unstable();
    got.sort_unstable();
    if got != wanted {
        return Some(format!(
            "held {told:?}, wanted {wanted:?} (the word on frame {on})"
        ));
    }
    let span = told.first().map(|t| t.2)?;
    let (still, after) = still_frames(span, fps);
    let pose = |f: usize, struck_one: bool| {
        let (a, b, _) = poses.get(f).copied().flatten().expect("a frame drawn");
        if struck_one { b } else { a }
    };
    // A hold ends where the striker's stance changes (its swing into its recovery).
    let stance = |f: usize| poses.get(f).copied().flatten().map(|(_, _, s)| s);
    for (from, key) in wanted {
        let struck_one = key == struck;
        let same = |j: usize| struck_one || stance(from + j) == stance(from);
        let stood = (1..=still)
            .take_while(|j| same(*j))
            .all(|j| pose(from + j, struck_one) == pose(from, struck_one));
        let moved = pose(from + after, struck_one) != pose(from, struck_one) || !same(after);
        if !stood || !moved {
            return Some(format!(
                "{} held {:.1} ms from frame {from}: stood {stood}, moved after {moved}",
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
    let frame_dt = 1.0 / fps;
    let made_up = made_up_set();
    let (set, hold, ability) = match o.clips {
        Some(set) => (set, set.hold_of("sword"), Some(o.blow)),
        None => (&made_up, BLADE, None),
    };
    let mut animator = Animator::new(anim::IDLE);
    // The body struck, standing and breathing in its procedural pose.
    let mut struck_animator = Animator::new(anim::IDLE);
    let mut holds: Vec<(usize, u32, f32)> = Vec::new();
    let mut poses: Vec<Option<(Pose, Pose, u8)>> = Vec::new();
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
    // Where the striker's blow bites (FEEL.md 3.6): the made-up clip's contact, so far into
    // its swing as drawn (its stance's clock, from the frame its strike is drawn on); the
    // first frame whose swing has reached it, and the hold its word asked for.
    let mut swing_clock = 0.0f32;
    let mut bitten_on = None;
    let mut bite: Option<f32> = None;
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
        for (key, secs, bites) in held {
            if key == id && bites {
                animator.bite(secs);
                bite = Some(secs);
                continue;
            }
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
        let acted = (e.acting as usize)
            .checked_sub(1)
            .and_then(|i| pack.abilities.get(i));
        mark(&mut moments.slash, frame, effects.slashed > 0);
        let motion = Motion {
            clips: Some(set),
            hold,
            act: acted.map(|d| Act::of(&d.ability, dt)),
            ability,
            ..Motion::NONE
        };
        let biting = animator.biting();
        let pose =
            animator.advance_motion(e.anim, false, frame_dt, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
        // The striker's hold, told by its animator on the frame its swing bit.
        if let (Some(secs), true, false) = (bite, biting, animator.biting())
            && animator.held()
        {
            holds.push((frame, id, secs));
        }
        swing_clock = if e.anim == anim::SWING {
            swing_clock + frame_dt
        } else {
            0.0
        };
        let bites_at = gm_model::anim::bite_secs(&motion);
        mark(
            &mut bitten_on,
            frame,
            e.anim == anim::SWING && swing_clock + 1e-5 >= bites_at,
        );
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
    let struck_key = if target == Some(Target::Own) {
        OWN
    } else {
        TARGET_ID
    };
    let bit = holds.iter().find(|(_, k, _)| *k == id).map(|(f, _, _)| *f);
    let holds = o.hit.and_then(|_| {
        let on = shown.spark;
        // The striker is held on the first frame from the word's that has reached its bite,
        // when it is drawn in its swing there.
        let from = on.zip(bitten_on).map(|(a, b)| a.max(b));
        let swinging = |f: usize| matches!(poses.get(f), Some(Some((_, _, anim::SWING))));
        let bite = from.filter(|f| !unsampled && swinging(*f));
        holds_wrong(&holds, &poses, on, bite, (id, struck_key), fps)
    });
    Found {
        moments,
        shown,
        unsampled,
        strike,
        counted: combo.0,
        holds,
        bit,
    }
}

/// One case of the own body: the primary (the sword) pressed at local tick `WINDUP_AT`,
/// predicted tick by tick as `App::predict` runs them, drawn at `fps` with the clock
/// `phase` of a tick in; and in the first person, its view model stepped as `App::own_view`
/// steps it, the blow struck with what the hand holds or, `bare`, with the hand empty.
fn own_case(rate: TickRate, fps: f32, phase: f32, bare: bool) -> Moments {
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
    let mut sway = crate::avatars::Sway::default();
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
        // `App::own_view` in the first person: the view model's motion, stepped by the stance
        // the frame draws, the whole frame moving (no hold in this case).
        let moves = crate::avatars::Moves {
            anim: own_anim,
            bare,
            released: actions
                .iter()
                .any(|(_, a)| matches!(a, Action::Fire { .. } | Action::Area { .. })),
            cast: cast_progress(&c, (accumulator / dt).clamp(0.0, 1.0)),
        };
        let swing_was = sway.swing;
        let nod = sway.step(&moves, frame_dt, frame_dt);
        mark(&mut moments.nod, frame, nod);
        mark(&mut moments.view, frame, sway.swing > swing_was + 1e-6);
        if moments.reached == Some(frame) {
            moments.dip = sway.dip;
        }
        moments.swung = moments.swung.max(sway.swing.abs());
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
    /// The first frame whose predicted tick has reached the blow's bite (FEEL.md 3.6), and the
    /// frame the hold was told on.
    due: Option<usize>,
    told: Option<usize>,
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
        due: None,
        told: None,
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
        while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let tick = c.tick + 1;
            let held = (WINDUP_AT..WINDUP_AT + 6).contains(&tick);
            let input = Input {
                buttons: if held { buttons::PRIMARY } else { 0 },
                ..Input::default()
            };
            let datagram = c.local_tick(&world, input);
            // (What it finds is kept in the blow, as `App::predict` keeps it.)
            own_test(&c, datagram.view_tick, &world, &mut blow, |view| {
                blow_bodies(&c, view, |_| false, |_| 1.0)
            });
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
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: script.map(|(ability, _)| Act::of(ability, dt)),
            ..Motion::NONE
        };
        // The made-up clip's bite, so far into the swing as drawn (`Avatars::bite_secs`).
        let bite = gm_model::anim::bite_secs(&motion);
        // `App::own_held`: the first frame that has reached the contact the test found and
        // whose swing as drawn has reached the clip's bite, the body drawn in its swing.
        let bit = own_anim == anim::SWING
            && blow.as_mut().is_some_and(|b| {
                b.drawn += frame_dt;
                own_bitten(b, c.tick, bite)
            });
        let due = own_anim == anim::SWING && blow.as_ref().is_some_and(|b| b.drawn + 1e-5 >= bite);
        mark(&mut found.due, frame, due);
        if bit {
            let b = blow.as_ref().expect("the blow");
            let ability = &c.sheet.kit.abilities[b.ability as usize];
            found.span = hit_stop_of(ability, dt).expect("a blow's hold");
            mark(&mut found.told, frame, true);
            if holds {
                animator.hold(found.span);
            }
        }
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
            None,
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
fn every_other_case_from(base: u32, hit: Option<Hit>, each: impl FnMut(String, &Found)) {
    every_case_of(&BLOWS, test_content::pack, None, base, hit, each)
}

/// Every case of these blows of a pack (`pack_at` makes it at a rate), the striker playing
/// `clips` (`Other::clips`), in a zone up for `base` ticks.
fn every_case_of(
    blows: &[&str],
    pack_at: impl Fn(TickRate) -> ContentPack,
    clips: Option<&ClipSet>,
    base: u32,
    hit: Option<Hit>,
    mut each: impl FnMut(String, &Found),
) {
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        let pack = pack_at(rate);
        for (band, dist) in BANDS {
            let interval = gm_net::bands::band_interval(rate, dist);
            // One body for every phase of the band's schedule.
            for id in 2..2 + interval {
                for &blow in blows {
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
                                clips,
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
                let m = own_case(rate, fps, p as f32 / PHASES as f32, false);
                counted += 1;
                // And in the first person (FEEL.md 6): the view model is carried toward the
                // cut from the strike's frame, and no view nods for a blow of what is held.
                let first = (m.view != m.reached || m.nod.is_some()).then(|| {
                    format!(
                        "first person: carried to the cut at frame {}, nodded at {}",
                        frame_of(m.view),
                        frame_of(m.nod)
                    )
                });
                if let Some(why) = m.wrong().or(first) {
                    wrong.push(format!(
                        "own body, {hz} Hz, sword, {fps} fps, phase {p}: {why}"
                    ));
                }
            }
        }
    }
    verdict("own body", counted, &wrong, "");
}

/// FEEL.md 6: a blow struck with the hand empty in the first person (the Kick, a blow of the
/// legs) is not carried across the view: what is drawn dips through the wind-up, and the view
/// nods once, on the strike's frame (the frame whose predicted tick reached the blow's first
/// active tick, where the clip, the slash and the sound are).
#[test]
fn a_bare_blow_nods_the_first_person_on_its_strike() {
    let mut wrong = Vec::new();
    let mut counted = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        for fps in FPS {
            for p in 0..PHASES {
                let m = own_case(rate, fps, p as f32 / PHASES as f32, true);
                counted += 1;
                let fine =
                    m.wrong().is_none() && m.nod == m.reached && m.swung == 0.0 && m.dip > 0.9;
                if !fine {
                    wrong.push(format!(
                        "own body, {hz} Hz, a bare blow, {fps} fps, phase {p}: reached at frame \
                         {}, nodded at {}, dipped {:.2} there, swung {:.2}",
                        frame_of(m.reached),
                        frame_of(m.nod),
                        m.dip,
                        m.swung
                    ));
                }
            }
        }
    }
    verdict("own body's bare blow", counted, &wrong, "");
}

/// FEEL.md 6, LOOK.md 6.4 (2026-12-25): the Sorceress's Kick in the first person, her kit
/// as the content builds it (Firebolt on 1, the Kick on 2), is struck with her staff still
/// in her hand (`gun_hand_prop`, what the view model draws) and by no weapon (`bare_blow`,
/// the Kick naming no prop of its own): the staff dips through the wind-up and is never
/// carried across the view, and the view nods once, as the blow's first swing frame comes.
#[test]
fn the_kick_in_the_first_person_dips_the_staff() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let content = crate::content::Content::load(&assets);
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        let pack = gm_content::load_dir(&assets.join("content"), rate).expect("the pack");
        let mut build = pack.build("musketeer").expect("the gun's preset").clone();
        build.primary = pack.find("firebolt").expect("in the pack");
        build.secondary = pack.find("kick").expect("in the pack");
        let world = BoxWorld::floor();
        let mut c = ClientState::new(OWN_ID, rate, Sheet::new(build, &pack, 1));
        c.on_snapshot(&world, &snapshot(&c, 1, Some(100), &[]))
            .expect("a snapshot");
        let dt = rate.dt();
        let mut sway = crate::avatars::Sway::default();
        let (mut struck, mut nods, mut dipped) = (0, 0, 0.0f32);
        for tick in 1..(2.0 / dt) as u32 {
            let pressed = (10..16).contains(&tick);
            // Key 2, the Kick in the hand, and the hand's button.
            let input = Input {
                held: 1,
                buttons: if pressed { buttons::PRIMARY } else { 0 },
                ..Input::default()
            };
            c.local_tick(&world, input);
            let own_anim = own_anim_of(&c);
            let bare = bare_blow(&content, Some(&pack), &c, own_anim);
            let hand = gun_hand_prop(&content, Some(&pack), &c);
            assert_eq!(hand.as_deref(), Some("staff"), "{hz} Hz, tick {tick}");
            if matches!(own_anim, anim::WINDUP | anim::SWING) {
                struck += 1;
                assert!(
                    bare,
                    "{hz} Hz, tick {tick}: the Kick is struck by no weapon"
                );
            }
            let moves = crate::avatars::Moves {
                anim: own_anim,
                bare,
                ..Default::default()
            };
            nods += usize::from(sway.step(&moves, dt, dt));
            dipped = dipped.max(sway.dip);
            assert_eq!(
                sway.swing, 0.0,
                "{hz} Hz, tick {tick}: carried across the view"
            );
        }
        assert!(struck > 0, "{hz} Hz: the press kicked");
        assert_eq!(nods, 1, "{hz} Hz");
        assert!(dipped > 0.9, "{hz} Hz: dipped {dipped}");
    }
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

/// FEEL.md 3.6: the own striker's pose is held from its blow's bite, the first frame whose
/// predicted tick has reached both the tick the own test found the body on (its first active
/// tick here) and the clip's contact (four tenths into the active ticks, after the drawn
/// strike), for the row's `hit_stop`: the frames that end inside the hold show that frame's
/// pose, the next moves on; the recovery begins on the frame its tick does, with the hold or
/// without; and what the prediction ran and sent is the same bits with holds and without them.
#[test]
fn the_own_striker_holds_from_its_blow_s_bite() {
    let mut wrong = Vec::new();
    let (mut counted, mut later) = (0, 0);
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let hz = rate.hz();
        for fps in FPS {
            for p in 0..PHASES {
                let phase = p as f32 / PHASES as f32;
                let held = own_hold_case(rate, fps, phase, true);
                let free = own_hold_case(rate, fps, phase, false);
                counted += 1;
                let which = format!("own body, {hz} Hz, sword, {fps} fps, phase {p}");
                let drawn = held.strike.expect("struck");
                let strike = held.told.expect("held");
                later += usize::from(strike > drawn);
                if held.due != Some(strike) || strike < drawn {
                    wrong.push(format!(
                        "{which}: held on frame {strike}, the bite reached on {:?}, the strike on \
                         {drawn}",
                        held.due
                    ));
                }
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
    // (The bite comes after the drawn strike in most of the cases: at 30 frames a second a
    // swing's first frame may be past it already.)
    assert!(
        later * 2 > counted,
        "held after the strike in {later} of {counted}"
    );
    verdict(
        "the own striker's hold",
        counted,
        &wrong,
        &format!(", {later} of them after the frame of the strike"),
    );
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
            },
        };
        let swinging = [drawn(7, anim::SWING)];
        let held = |w: &Word, others: &[RenderEntity], own: Option<&gm_core::vocab::Ability>| {
            held_by(w, OWN_ID, others, Some(&pack), own, None, rate)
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
        // RA2's W1 (AP14): a word shown while its striker is drawn winding up its blow (rule 5
        // gave way, or a bolt's landing then) holds the body struck by that blow; the striker
        // is not held in its wind-up.
        assert_eq!(
            held(&hit(7, TARGET_ID, 0), &[drawn(7, anim::WINDUP)], None),
            vec![(TARGET_ID, span)],
            "a striker drawn winding up its blow: the body struck is held, the striker is not"
        );
        for stance in [anim::CAST, anim::IDLE] {
            assert!(
                held(&hit(7, TARGET_ID, 0), &[drawn(7, stance)], None).is_empty(),
                "a striker drawn {stance} (a bolt's, a pulse's) holds nothing"
            );
        }
        // And one drawn idle whose track ended a wind-up undrawn, or holds its blow ahead
        // (`ended_blow`): the body struck by that blow.
        assert_eq!(
            held_by(
                &hit(7, TARGET_ID, 0),
                OWN_ID,
                &[drawn(7, anim::IDLE)],
                Some(&pack),
                None,
                Some(sword),
                rate
            ),
            vec![(TARGET_ID, span)]
        );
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
    // RA2's W1 (AP14): a word shown while its striker winds up its blow makes the body
    // struck flinch by that blow, as a word about the own body does (`newest_blow`).
    assert_eq!(
        felt(&hit(0, false), "overhead", anim::WINDUP, 180.0),
        Some((TARGET_ID, true)),
        "shown in the wind-up"
    );
    assert_eq!(
        felt(&hit(0, false), "overhead", anim::CAST, 180.0),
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

/// The bundle's own clip set (MODELS.md 9.1), as a client reads it.
fn shipped_set() -> ClipSet {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/built/content/clips.gmk");
    ClipSet::decode(&std::fs::read(&path).expect("the bundle's clips")).expect("a clip set")
}

/// FEEL.md 3.6 with the Soldier's own clips (2026-12-25, package AP15): his Sword
/// (`sword_cut`), Downcut (`cut`), Mighty Strike (`mighty`) and Thrust (`lunge`), each at the
/// content's own times, struck by another body as the wire samples it in every band at both
/// rates, drawn at every frame rate and phase, the word before and after its tick's snapshot:
/// every hit is shown on the drawn strike once and holds the striker on the first frame from
/// the word's whose drawn swing has reached its clip's `contact` mark (where his designer's
/// sweep has the blade farthest out), still for the blow's hold. A swing drawn too briefly to
/// reach its contact holds no striker: those are counted (`none`), with the frames from the
/// drawn strike to the hold of the others.
#[test]
fn the_soldier_s_blows_hold_their_striker_at_the_contact() {
    let set = shipped_set();
    let blows = [
        ("sword", "sword_cut", 0.5),
        ("sword_3", "cut", 1.0 / 3.0),
        ("overhead", "mighty", 2.0 / 3.0),
        ("thrust", "lunge", 2.0 / 3.0),
    ];
    for (blow, clip, share) in blows {
        let motion = Motion {
            clips: Some(&set),
            hold: set.hold_of("sword"),
            ability: Some(blow),
            ..Motion::NONE
        };
        let bites = gm_model::anim::contact_share(&motion);
        assert!(
            (bites - share).abs() < 1e-5,
            "{blow} swings {clip}, biting {bites} into its cut"
        );
    }
    let content = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
    let pack_at = |rate| gm_content::load_dir(&content, rate).expect("the pack");
    let keys: Vec<&str> = blows.iter().map(|b| b.0).collect();
    let (mut counted, mut wrong) = (0, Vec::new());
    let mut bites: std::collections::BTreeMap<String, usize> = Default::default();
    for before in [true, false] {
        let hit = Some(Hit {
            target: Target::Known,
            before,
        });
        every_case_of(&keys, pack_at, Some(&set), 0, hit, |which, found| {
            counted += 1;
            let why = found
                .shown
                .wrong(Target::Known, found.moments.reached)
                .or(found.holds.clone());
            if let Some(why) = why {
                let word = if before { "before" } else { "after" };
                wrong.push(format!(
                    "{which}, the word {word} its tick's snapshot; {why}"
                ));
            }
            if !found.unsampled {
                let parts: Vec<&str> = which.split(", ").collect();
                let after = match (found.bit, found.moments.reached) {
                    (Some(b), Some(r)) => format!("{} after", b.saturating_sub(r)),
                    _ => "none".into(),
                };
                let (hz, blow, fps) = (parts[0], parts[3], parts[4]);
                *bites
                    .entry(format!("{hz} {blow} {fps}: {after}"))
                    .or_default() += 1;
            }
        });
    }
    for (place, n) in &bites {
        println!("strike test, the Soldier's striker held, frames from the strike's: {place}: {n}");
    }
    say("the Soldier's own blows", counted, &wrong, "");
    assert!(wrong.is_empty(), "{} of {counted} cases wrong", wrong.len());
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
    // Where the striker's hold fell (FEEL.md 3.6): on the strike's frame, so many frames
    // after it, or nowhere though its swing was drawn (it ended before it bit).
    let mut bites: std::collections::BTreeMap<String, usize> = Default::default();
    for target in [Target::Known, Target::Unknown, Target::Own] {
        let mut wrong = Vec::new();
        let mut counted = 0;
        for before in [true, false] {
            every_other_case(Some(Hit { target, before }), |which, found| {
                counted += 1;
                if !found.unsampled {
                    let fps = which
                        .split(", ")
                        .find(|p| p.ends_with("fps"))
                        .unwrap_or("?");
                    let hz = which.split(", ").next().unwrap_or("?");
                    let blow = which.split(", ").nth(3).unwrap_or("?");
                    let after = match (found.bit, found.moments.reached) {
                        (Some(b), Some(r)) => format!("{} after", b.saturating_sub(r)),
                        _ => "none".into(),
                    };
                    *bites
                        .entry(format!("{hz} {blow} {fps}: {after}"))
                        .or_default() += 1;
                }
                let why = found.shown.wrong(target, found.moments.reached);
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
    for (place, n) in &bites {
        println!("strike test, the striker's hold frames from the strike's: {place}: {n}");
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
                }
                let Some((word, kind)) = word else { continue };
                // `App::on_hit`: stamped as it comes, and, about the own body, felt as it
                // comes (`App::own_struck`).
                let w = Word {
                    stamp: c.newest_tick,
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
                let ended = ended_blow(&c, w.by, t, hold, Some(&pack));
                let held = held_by(&w, OWN_ID, &others, Some(&pack), None, ended, rate);
                count.held_struck += held.iter().any(|(k, _)| *k == struck) as usize;
                count.held_striker += held.iter().any(|(k, _)| *k == striker) as usize;
                let me_at = (c.mover.mv.origin, c.mover.yaw);
                let felt = flinch_of(&w, OWN_ID, &others, Some(&pack), None, ended, me_at, rate);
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
    /// AP14 (W1's rest): on the frame the hit was shown, the striker's track held no sample of
    /// its blow (a wind-up, a swing or a recovery), behind the render tick or ahead of it.
    unknown: bool,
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
        for (key, _, _) in held {
            found.held_striker += u32::from(key == id);
            found.held_struck += u32::from(key == TARGET_ID);
        }
        if effects.sparked > 0 && found.spark.is_none() {
            let blow = |a: u8| matches!(a, anim::WINDUP | anim::SWING | anim::RECOVER);
            found.unknown = !c
                .tracks()
                .get(&id)
                .is_some_and(|tr| tr.samples.iter().any(|(_, e)| blow(e.anim)));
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
    // Hits shown with nobody held (RA2's W1), and of them those whose blow no frame drew and
    // those whose striker's track held no sample of the blow as the hit was shown.
    let (mut unheld, mut undrawn, mut unknown) = (0u32, 0u32, 0u32);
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
                                clips: None,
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
                                // AP14: in every weather, the body struck is held whenever the
                                // striker's track holds a sample of the blow as the hit is
                                // shown (`struck_by`, `ended_blow`).
                                if !f.unknown {
                                    why.push("the body struck not held, its blow in the track");
                                }
                                unheld += 1;
                                undrawn += u32::from(f.struck.is_none());
                                unknown += u32::from(f.unknown);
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
         not held, {undrawn} of them with no frame of the blow drawn, {unknown} with no sample of \
         it in the striker's track",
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

/// FEEL.md 6, MODES.md 5.3 (AP14): a cast placed on a point is drawn facing the point while its
/// script runs (the frames carry that aim, and the zone shows it so to everybody else), as a
/// target's lock turns the body; a lock wins over a placed point; between its actions an RPG
/// body is free of the camera; in the Action style it looks along the camera. And the free body
/// acting turns to its look within a few frames.
#[test]
fn a_placed_cast_is_drawn_facing_its_point() {
    let view = (10.0, 20.0);
    let placed = Some((95.0, 8.0));
    assert_eq!(own_look(true, false, placed, 95.0, view), (95.0, 8.0, true));
    assert_eq!(
        own_look(true, true, placed, 120.0, view),
        (120.0, 20.0, false)
    );
    assert_eq!(
        own_look(true, true, None, 120.0, view),
        (120.0, 20.0, false)
    );
    assert_eq!(own_look(true, false, None, 120.0, view), (10.0, 20.0, true));
    assert_eq!(
        own_look(false, false, None, 120.0, view),
        (10.0, 20.0, false)
    );
    let mut facing = Facing::first(10.0, Vec3::ZERO, anim::IDLE, true);
    let mut yaw = 10.0;
    for _ in 0..12 {
        yaw = facing.turn(95.0, Vec3::ZERO, anim::CAST, true, 1.0 / 60.0);
    }
    assert!(
        (yaw - 95.0).abs() < 2.0,
        "turned to the point in a fifth of a second: {yaw}"
    );
}
