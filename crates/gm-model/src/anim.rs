//! The shared animation set (MODELS.md 9): a function from the snapshot's `anim` state and time
//! to a pose, the same for every model and every mannequin. The contract is that it is
//! shared, so nobody's avatar can hide a windup. A stance is drawn from an authored clip of
//! the bundle's set when there is one for it ([`crate::clips`], MODELS.md 9.1), timed by the
//! server's ticks ([`Act`]); every stance has a procedural pose here as well, which is what
//! a client without the set, and a stance without a clip, draws.

use glam::{Quat, Vec3};
use gm_core::sim::anim;

use crate::blow::Blow;
use crate::clips::{Clip, ClipSet, Play, hold};
use crate::grip::{Gives, Grip, Palm, Rig};
use crate::pose::Pose;
use crate::rig::bone::*;

/// Cross-fade between two states.
pub const FADE_SECS: f32 = 0.12;

/// How long a body takes to reach the pose of the state it enters. A blow is quick: a
/// sword's windup is 90 ms and its active window 45, and at the common 120 ms the arm
/// never reached either pose ("using a skill just moves the arm a bit", LOOK.md 13). The
/// weapon is drawn back within the shortest windup, comes across in three frames, and
/// the follow-through is let go slowly.
pub fn fade_secs(state: u8) -> f32 {
    match state {
        anim::WINDUP => 0.07,
        anim::SWING => 0.05,
        anim::RECOVER => 0.16,
        anim::PARRY | anim::STAGGER => 0.06,
        anim::DOWN => 0.09,
        _ => FADE_SECS,
    }
}
/// A pose a row holds in both hands (`play::TWO`) is let go over this long, into standing
/// or a stride: the weapon's return to its carry (the second hand leaves the haft over a
/// fade's length, as ever).
pub const RETURN_SECS: f32 = 0.26;
/// Distance covered by one full run cycle (two steps).
pub const RUN_CYCLE_UNITS: f32 = 160.0;
/// The speed at which the run cycle is at full amplitude.
pub const FULL_SPEED: f32 = 300.0;
/// Time a body takes to fall when it dies.
const FALL_SECS: f32 = 0.45;
/// How long a body that is dead when it is first seen has been so: longer than any fall, so
/// that it lies in the last pose of whatever its death is drawn by.
const LONG_DEAD: f32 = 3600.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimInput {
    /// `gm_core::sim::anim` state.
    pub state: u8,
    /// Seconds since the state began.
    pub t: f32,
    /// Run phase in radians.
    pub cycle: f32,
    /// Horizontal speed in u/s.
    pub speed: f32,
    /// View pitch in degrees, positive looking down.
    pub pitch: f32,
    /// Height of the model's hips pivot (to lay a body on the ground).
    pub hips_z: f32,
    /// Weight, 0 (light) to 1 (heavy): a heavier body takes longer strides and swings
    /// its arms less. (The armour class until GEAR.md 12, 2026-10-17; every body is light
    /// since, the knob kept for a frame's own gait.)
    pub weight: f32,
    /// Crouched (MODES.md 3.5): the squat is laid over the stance, the head `CROUCH_DROP`
    /// lower, so a crouch reads from across the arena as it does in the root, and the body
    /// stands where its shortened hitbox is.
    pub crouched: bool,
}

/// A heavier body takes longer strides.
fn cycle_units(weight: f32) -> f32 {
    RUN_CYCLE_UNITS * (1.0 + 0.25 * weight.clamp(0.0, 1.0))
}

fn rx(deg: f32) -> Quat {
    Quat::from_rotation_x(deg.to_radians())
}

fn ry(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}

fn rz(deg: f32) -> Quat {
    Quat::from_rotation_z(deg.to_radians())
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A blow's strike leaves its wind-up at once and settles (FEEL.md 3.2): the fade out of a
/// wind-up starts at its fastest, so the strike's frame shows the cut.
fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Arms hanging `down` degrees from the T-pose, swung about the shoulders (negative =
/// forward), elbows flexed forward.
fn arms(p: &mut Pose, down: f32, swing_l: f32, swing_r: f32, flex_l: f32, flex_r: f32) {
    p.rot[UPPER_ARM_L] = ry(swing_l) * rx(-down);
    p.rot[UPPER_ARM_R] = ry(swing_r) * rx(down);
    p.rot[FOREARM_L] = rz(-flex_l);
    p.rot[FOREARM_R] = rz(flex_r);
}

/// Thighs swung about the hips (negative = forward), knees flexed backward.
fn legs(p: &mut Pose, thigh_l: f32, knee_l: f32, thigh_r: f32, knee_r: f32) {
    p.rot[THIGH_L] = ry(thigh_l);
    p.rot[SHIN_L] = ry(knee_l);
    p.rot[THIGH_R] = ry(thigh_r);
    p.rot[SHIN_R] = ry(knee_r);
}

/// Lean of the torso: positive forward, `twist` positive to the left.
fn torso(p: &mut Pose, lean: f32, twist: f32) {
    p.rot[SPINE] = ry(lean * 0.6) * rz(twist * 0.4);
    p.rot[CHEST] = ry(lean * 0.4) * rz(twist * 0.6);
}

/// The pose of one state at one moment.
pub fn pose(i: &AnimInput) -> Pose {
    let mut p = stance(i);
    if !lies(i.state) {
        finish(&mut p, i);
    }
    p
}

/// A body on the ground: nothing is laid over it (no crouch, no look).
fn lies(state: u8) -> bool {
    matches!(state, anim::DEAD | anim::DOWN)
}

/// The procedural pose of a stance, before the crouch and the look are laid over it.
fn stance(i: &AnimInput) -> Pose {
    let mut p = Pose::REST;
    let t = i.t;
    match i.state {
        anim::RUN => {
            let s = (i.speed / FULL_SPEED).clamp(0.25, 1.15);
            let w = i.weight.clamp(0.0, 1.0);
            let (sin, cos) = i.cycle.sin_cos();
            let stride = 38.0 * s * (1.0 + 0.10 * w);
            legs(
                &mut p,
                -stride * sin,
                8.0 + 60.0 * s * cos.max(0.0),
                stride * sin,
                8.0 + 60.0 * s * (-cos).max(0.0),
            );
            // Light bodies pump their arms; plate carries them.
            let swing = 30.0 * s * (1.0 - 0.45 * w);
            let flex = 15.0 + 55.0 * s * (1.0 - 0.5 * w);
            arms(
                &mut p,
                80.0 - 6.0 * w,
                swing * sin,
                -swing * sin,
                flex,
                flex,
            );
            torso(&mut p, (10.0 + 4.0 * w) * s, 8.0 * s * sin);
            // A heavy body rolls from side to side and drops into every step.
            p.rot[HIPS] = rx(3.5 * w * s * sin) * rz(-5.0 * s * sin);
            p.offset.z = 1.2 * s * (1.0 + 0.9 * w) * (cos.abs() - 0.7);
        }
        anim::AIR => {
            legs(&mut p, -22.0, 40.0, 12.0, 35.0);
            arms(&mut p, 55.0, 10.0, 10.0, 30.0, 30.0);
            torso(&mut p, 5.0, 0.0);
        }
        anim::WINDUP => {
            arms(&mut p, 78.0, 0.0, 0.0, 25.0, 0.0);
            // The weapon arm is cocked: the elbow drawn back, the hand beside the right
            // shoulder, the fist turned so the blade stands up and back over it; the body
            // coils to the right.
            p.rot[UPPER_ARM_R] = rz(-40.0) * rx(20.0);
            p.rot[FOREARM_R] = rz(80.0);
            p.rot[HAND_R] = ry(-105.0);
            torso(&mut p, -4.0, -34.0);
            legs(&mut p, -14.0, 14.0, 12.0, 10.0);
        }
        anim::SWING => {
            arms(&mut p, 78.0, 15.0, 0.0, 30.0, 0.0);
            // The arm cuts across to the front left at chest height, nearly straight; the
            // wrist is bent outward so the blade carries on ahead of the hand (a fist's
            // blade stands across the forearm, and an arm swung forward would otherwise
            // hold it across the body, pointing left: "the hand turned inward"), dipping
            // a little at the end of the cut; the body uncoils and leans into it.
            p.rot[UPPER_ARM_R] = rz(60.0) * rx(8.0);
            p.rot[FOREARM_R] = rz(15.0);
            p.rot[HAND_R] = ry(8.0) * rz(-55.0);
            torso(&mut p, 16.0, 38.0);
            legs(&mut p, -24.0, 22.0, 16.0, 6.0);
        }
        anim::RECOVER => {
            arms(&mut p, 72.0, 8.0, -28.0, 22.0, 35.0);
            torso(&mut p, 7.0, 12.0);
            legs(&mut p, -12.0, 14.0, 8.0, 8.0);
        }
        anim::DASH => {
            arms(&mut p, 75.0, 50.0, 50.0, 20.0, 20.0);
            torso(&mut p, 30.0, 0.0);
            legs(&mut p, -36.0, 26.0, 30.0, 24.0);
            p.offset.z = -2.0;
        }
        anim::DEAD => {
            let e = ease(t / FALL_SECS);
            // Falls backward and lies on its back, arms out.
            p.rot[HIPS] = ry(-90.0 * e);
            p.offset.z = -(i.hips_z - 5.0).max(0.0) * e;
            arms(&mut p, 78.0 - 55.0 * e, 0.0, 0.0, 10.0, 10.0);
            legs(&mut p, -6.0 * e, 10.0 * e, 4.0 * e, 6.0 * e);
            return p;
        }
        anim::GUARD => {
            arms(&mut p, 75.0, 0.0, -10.0, 0.0, 40.0);
            // The shield arm comes up in front.
            p.rot[UPPER_ARM_L] = ry(-50.0) * rx(-60.0);
            p.rot[FOREARM_L] = rz(-85.0);
            torso(&mut p, 8.0, -10.0);
            legs(&mut p, -14.0, 20.0, 10.0, 18.0);
            p.offset.z = -1.5;
        }
        anim::PARRY => {
            arms(&mut p, 76.0, 0.0, 0.0, 25.0, 0.0);
            p.rot[UPPER_ARM_R] = rz(70.0) * rx(35.0);
            p.rot[FOREARM_R] = rz(55.0);
            torso(&mut p, 4.0, 18.0);
            legs(&mut p, -10.0, 14.0, 8.0, 12.0);
        }
        anim::CAST => {
            // Both hands forward and a little up, pulsing. The arms are raised from
            // where they hang, not swept round from the T-pose: what a fist holds across
            // the forearm then stands up (a staff raised), and what lies along it points
            // where the arm does (a crossbow levelled).
            let pulse = 4.0 * (t * 9.0).sin();
            p.rot[UPPER_ARM_L] = ry(-80.0 + pulse) * rx(-90.0);
            p.rot[UPPER_ARM_R] = ry(-80.0 + pulse) * rx(90.0);
            p.rot[FOREARM_L] = rz(-6.0);
            p.rot[FOREARM_R] = rz(6.0);
            torso(&mut p, -5.0, 0.0);
            legs(&mut p, -8.0, 10.0, 8.0, 10.0);
        }
        anim::COMMAND => {
            // Down on one knee, one arm stretched out ahead: giving orders, and plainly
            // not fighting (COMPANIONS.md 5.1).
            legs(&mut p, -85.0, 90.0, 5.0, 95.0);
            arms(&mut p, 80.0, 0.0, -78.0, 18.0, 6.0);
            torso(&mut p, 8.0, 0.0);
            p.rot[HEAD] = ry(-6.0);
            p.offset.z = -i.hips_z * 0.44;
        }
        anim::SIT | anim::RISE => return crate::rest::standard(i.hips_z, t),
        anim::KNEEL => {
            // On the ground, knees up, hands on them: before an altar (LOOK.md 13.14).
            legs(&mut p, -125.0, 120.0, -115.0, 115.0);
            arms(&mut p, 82.0, -50.0, -50.0, 30.0, 30.0);
            torso(&mut p, 8.0, 0.0);
            p.offset.z = -i.hips_z * 0.78;
        }
        anim::DOWN => {
            // Knocked down (MODES.md 4.5): on the back at once, arms up a little, as
            // though to rise; the fall is the fade.
            p.rot[HIPS] = ry(-84.0);
            p.offset.z = -(i.hips_z - 6.0).max(0.0);
            arms(&mut p, 40.0, -20.0, -20.0, 50.0, 50.0);
            legs(&mut p, -14.0, 30.0, 6.0, 12.0);
            p.rot[HEAD] = ry(18.0);
            return p;
        }
        anim::RELOAD => {
            // Working the reload (MODES.md 3.2): the weapon held low and looked at, the
            // off hand busy at it.
            let busy = 10.0 * (t * 7.0).sin();
            p.rot[UPPER_ARM_L] = ry(-55.0 + busy) * rx(-70.0);
            p.rot[UPPER_ARM_R] = ry(-45.0) * rx(72.0);
            p.rot[FOREARM_L] = rz(-70.0 + busy);
            p.rot[FOREARM_R] = rz(45.0);
            torso(&mut p, 10.0, -6.0);
            p.rot[HEAD] = ry(22.0);
            legs(&mut p, -6.0, 10.0, 6.0, 10.0);
        }
        anim::STAGGER => {
            let wobble = 5.0 * (t * 14.0).sin();
            arms(&mut p, 50.0, -15.0, -20.0, 30.0, 25.0);
            torso(&mut p, -22.0, wobble);
            p.rot[HEAD] = ry(-12.0);
            legs(&mut p, 8.0, 22.0, -6.0, 20.0);
            p.offset.z = -1.0;
        }
        // IDLE and anything unknown: stand and breathe.
        _ => {
            let breath = (t * 1.6).sin();
            arms(&mut p, 78.0 + breath, 0.0, 0.0, 12.0, 12.0);
            torso(&mut p, 1.5 * breath, 0.0);
            p.rot[HIPS] = rx(0.8 * (t * 0.8).sin());
        }
    }
    p
}

/// What is laid over a stance's pose, procedural or a clip's: the crouch, and where the
/// player looks (the chest and the head follow the pitch).
fn finish(p: &mut Pose, i: &AnimInput) {
    if i.crouched && i.state != anim::COMMAND {
        crouch(p, i);
    }
    look(p, i);
}

/// The chest and the head follow the pitch.
fn look(p: &mut Pose, i: &AnimInput) {
    let pitch = i.pitch.clamp(-60.0, 60.0);
    p.rot[CHEST] = ry(pitch * 0.2) * p.rot[CHEST];
    p.rot[HEAD] = ry(pitch * 0.45) * p.rot[HEAD];
}

/// The times of the ability a body is acting, in seconds, as the server's ticks give them
/// (`Player::acting`, `script_anim`): a clip's parts are stretched to these, so the blow
/// lands and the bolt leaves on the server's tick whatever the clip's own timing is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Act {
    /// To the end of the wind-up; for a cast, to its first step (the bolt leaves).
    pub windup: f32,
    pub active: f32,
    pub recover: f32,
}

impl Act {
    /// The times of an ability's script at a tick of `dt` seconds.
    pub fn of(ability: &gm_core::vocab::Ability, dt: f32) -> Act {
        match ability.steps.first() {
            Some(gm_core::vocab::Step {
                verb: gm_core::vocab::Verb::MeleeArc(arc),
                at,
            }) => Act {
                windup: (at + arc.timing.windup) as f32 * dt,
                active: arc.timing.active as f32 * dt,
                recover: arc.timing.recovery as f32 * dt,
            },
            Some(step) => Act {
                windup: step.at as f32 * dt,
                ..Act::default()
            },
            None => Act::default(),
        }
    }
}

/// What a stance needs beside the server's word for it to be drawn from a clip: the set,
/// what the hands hold, and the times of the ability being acted.
#[derive(Clone, Copy, Debug)]
pub struct Motion<'a> {
    pub clips: Option<&'a ClipSet>,
    /// What the right hand holds (`clips::hold`).
    pub hold: u8,
    /// What the left hand holds (a shield), `hold::EMPTY` for nothing: the guard and the
    /// parry are that hand's when it holds something (a row for its hold, else the
    /// procedural shield arm).
    pub off: u8,
    pub act: Option<Act>,
    /// The key of the ability being acted: a row of its own wins over the hold's.
    pub ability: Option<&'a str>,
    /// The key of the look the body is drawn in, when the zone names one (`Look.body`):
    /// a row of its own (a smith's idle, a keeper's) wins over the hold's.
    pub look: Option<&'a str>,
    /// A thing and no person (a creature's `rigid`, CONTENT.md 3.2: the straw dummy): it
    /// stands as it was made, neither breathing nor striding, and is moved only by what
    /// is done to it: a blow rocks it, and what kills a body lays it down.
    pub rigid: bool,
    /// What the hands hold, as rows of the grips' table, and the body they are solved on
    /// (LOOK.md 6.3): the hold's stance is laid over whatever the legs play, and the second
    /// hand is brought to a two-hander's haft. None: the arms are the clip's.
    pub held: Option<Held<'a>>,
}

/// The grips of what a body holds in its hands out of the sheath, and the body.
#[derive(Clone, Copy, Debug)]
pub struct Held<'a> {
    pub rig: Rig<'a>,
    /// The right hand's prop (drawn in the left when its row says so: a bow).
    pub right: Option<&'a Grip>,
    /// What is worn in the off hand: a shield, a second blade.
    pub off: Option<&'a Grip>,
}

impl Motion<'_> {
    /// No set: every stance is its procedural pose.
    pub const NONE: Motion<'static> = Motion {
        clips: None,
        hold: hold::EMPTY,
        off: hold::EMPTY,
        act: None,
        ability: None,
        look: None,
        rigid: false,
        held: None,
    };
}

/// The stances a body may cover ground in while its arms do something else: under them
/// the hips and the legs are the stride's (MODELS.md 9.1).
fn walks_under(state: u8) -> bool {
    matches!(
        state,
        anim::WINDUP
            | anim::SWING
            | anim::RECOVER
            | anim::CAST
            | anim::GUARD
            | anim::PARRY
            | anim::RELOAD
            | anim::USE
    )
}

/// The row a stance plays. By what the right hand holds; but a guard and a parry are the
/// left hand's when it holds something (a row for its hold or the ability's own, else none:
/// the procedural shield arm), and so is a cast when the left hand's hold has a cast of its
/// own (a shield is not waved overhead: the other hand casts).
pub fn row_of<'a>(set: &'a ClipSet, state: u8, motion: &Motion<'_>) -> Option<&'a Play> {
    let windup = motion.act.map(|a| a.windup);
    let by = |held: u8| set.play(state, held, motion.ability, motion.look, windup);
    let none = crate::clips::NONE;
    match state {
        _ if motion.off == hold::EMPTY => by(motion.hold),
        anim::GUARD | anim::PARRY => {
            by(motion.off).filter(|p| p.hold == motion.off || p.ability != none)
        }
        anim::CAST => by(motion.off)
            .filter(|p| p.hold == motion.off && p.ability == none && p.model == none)
            .or_else(|| by(motion.hold)),
        _ => by(motion.hold),
    }
}

/// Whether the row a stance plays lays its clip over the procedural pose (`play::OVER`:
/// the stagger's flinch).
fn own_over(set: &ClipSet, i: &AnimInput, motion: &Motion<'_>) -> bool {
    row_of(set, i.state, motion).is_some_and(|p| p.flags & crate::clips::play::OVER != 0)
}

/// Where in a blow's parts a clip is at `seconds` (LOOK.md 6.8): 0 to 1 over its wind-up,
/// 1 to 2 over its active part, 2 to 3 over what is left. A clip without the second mark
/// has no active part; one without either is all wind-up.
pub fn phase(clip: &Clip, seconds: f32) -> f32 {
    let end = clip.seconds();
    let strike = clip.mark(clip.strike).unwrap_or(end);
    let rest = clip.mark(clip.rest).unwrap_or(strike).max(strike);
    let share = |from: f32, to: f32| match to > from {
        true => ((seconds - from) / (to - from)).clamp(0.0, 1.0),
        false => 1.0,
    };
    if seconds < strike {
        share(0.0, strike)
    } else if seconds < rest {
        1.0 + share(strike, rest)
    } else {
        2.0 + share(rest, end)
    }
}

/// The path the weapon takes in a stance (LOOK.md 6.8), when the row the stance plays
/// names one, and where on it the body is.
fn path<'a>(set: &'a ClipSet, i: &AnimInput, motion: &Motion<'_>) -> Option<(&'a Blow, f32)> {
    let play = row_of(set, i.state, motion)?;
    let blow = set.blows.get(play.path as usize)?;
    let clip = set.clip_of(play)?;
    let at = phase(clip, clip_seconds(clip, i.state, i.t, motion.act));
    Some((blow, at))
}

/// Whether the stance is a guard or a parry of the off hand's (a shield, a book).
fn shielded(i: &AnimInput, motion: &Motion<'_>) -> bool {
    matches!(i.state, anim::GUARD | anim::PARRY) && motion.off != hold::EMPTY
}

/// Whether the stance plays a row that is a look's own or an ability's (a smith's folded
/// arms, a kick): the hold's stance is not laid over those.
fn own_row(i: &AnimInput, motion: &Motion<'_>) -> bool {
    let windup = motion.act.map(|a| a.windup);
    motion.clips.is_some_and(|set| {
        set.play(i.state, motion.hold, motion.ability, motion.look, windup)
            .is_some_and(|p| p.model != crate::clips::NONE || p.ability != crate::clips::NONE)
    })
}

/// What the row the stance plays says of the second hand (`play::TWO`): nothing, or that
/// it is on the haft through the row's clip, apart from the first as it is carried, its
/// palm as the hold lays it or as the row says. (One flat enum, not an option of an
/// option: the browser's build has mismatched those.)
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowTwo {
    No,
    AsHeld,
    Over,
    Under,
}

fn own_two(i: &AnimInput, motion: &Motion<'_>) -> RowTwo {
    use crate::clips::play::{TWO, TWO_OVER, TWO_UNDER};
    let row = motion.clips.and_then(|set| row_of(set, i.state, motion));
    match row.map(|r| r.flags) {
        Some(flags) if flags & TWO == 0 => RowTwo::No,
        Some(flags) if flags & TWO_OVER != 0 => RowTwo::Over,
        Some(flags) if flags & TWO_UNDER != 0 => RowTwo::Under,
        Some(_) => RowTwo::AsHeld,
        None => RowTwo::No,
    }
}

/// A pose with the whole body turned `by` degrees leftward about its upright axis.
fn turned(p: &Pose, by: f32) -> Pose {
    let about = rz(by);
    let mut p = *p;
    p.rot[HIPS] = (about * p.rot[HIPS]).normalize();
    p.offset = about * p.offset;
    p
}

/// Ground speeds (units a second) between which the stride takes over the legs of a
/// stance: none of it under the first, all of it over the second.
const STRIDE_UNDER: (f32, f32) = (40.0, 100.0);

/// The hips, the legs and the body's offset of `lower` under the spine, the arms and the
/// head of `upper`. The upper body keeps the lean and the turn it has in `upper` (its
/// hips' with its spine's), whichever way the hips under it now stand: a guard authored
/// in a crouch keeps its bladed chest on legs that stand, and a blow leans into its cut
/// over legs that run.
pub fn splice(upper: &Pose, lower: &Pose) -> Pose {
    let mut p = *lower;
    p.rot[SPINE..=HAND_R].copy_from_slice(&upper.rot[SPINE..=HAND_R]);
    p.rot[SPINE] = (lower.rot[HIPS].inverse() * upper.rot[HIPS] * upper.rot[SPINE]).normalize();
    p
}

/// Ground speeds (units a second) between which a stride is blended from two clips; a
/// speed read from one frame's travel is smoothed over this long before it picks them.
const SPEED_SMOOTH_SECS: f32 = 0.15;
/// A guard is held by drifting through the clip's held part at this share of its speed.
pub const HOLD_RATE: f32 = 0.5;
/// A recovery is played no faster than this against the clip's own speed: a short
/// recovery is cut off by the next stance's fade, not sped into a snap.
const RECOVER_MOST: f32 = 2.0;

/// Where in a clip a stance is, `t` seconds after it began: the wind-up, the active part
/// and the recovery stretched to the ability's own times when they are known.
pub fn clip_seconds(clip: &Clip, state: u8, t: f32, act: Option<Act>) -> f32 {
    let end = clip.seconds();
    let strike = clip.mark(clip.strike);
    let rest = clip.mark(clip.rest);
    let share = |of: f32| if of > 0.0 { (t / of).min(1.0) } else { 1.0 };
    match state {
        anim::WINDUP => match (strike, act) {
            (Some(s), Some(a)) => share(a.windup) * s,
            (Some(s), None) => t.min(s),
            (None, _) => t.min(end),
        },
        anim::SWING => {
            let (s, r) = (strike.unwrap_or(0.0), rest.unwrap_or(end));
            match act {
                Some(a) => s + share(a.active) * (r - s),
                None => (s + t).min(r),
            }
        }
        anim::RECOVER => {
            let r = rest.unwrap_or(0.0);
            let rate = match act {
                Some(a) if a.recover > 0.0 => ((end - r) / a.recover).clamp(1.0, RECOVER_MOST),
                _ => 1.0,
            };
            (r + t * rate).min(end)
        }
        anim::CAST => match (strike, act) {
            (Some(s), Some(a)) if t < a.windup => share(a.windup) * s,
            (Some(s), Some(a)) => (s + (t - a.windup)).min(end),
            _ => t.min(end),
        },
        anim::GUARD | anim::PARRY => {
            let (s, r) = (strike.unwrap_or(end), rest.unwrap_or(end));
            // A parry is up at once; a guard is raised at the clip's speed.
            let raise = if state == anim::PARRY { t * 3.0 } else { t };
            if raise < s || r <= s {
                raise.min(s)
            } else {
                let span = r - s;
                let u = ((raise - s) * HOLD_RATE).rem_euclid(2.0 * span);
                s + if u < span { u } else { 2.0 * span - u }
            }
        }
        _ if clip.looped => t,
        // (A leap's clip goes as far as its legs' reach for the ground, and waits there.)
        anim::AIR => t.min(strike.unwrap_or(end)),
        _ => t.min(end),
    }
}

/// How far the squat brings the hips down, in units: what the folded legs give up of a
/// striker's (`crouch`).
pub const SQUAT: f32 = 20.6;

/// The squat's hips tipped forward, and its heels raised off the floor, in degrees.
const HIPS_TILT: f32 = 6.0;
const HEELS_UP: f32 = 10.0;

/// The squat (MODES.md 3.5), over whatever the arms and the torso are doing: a full squat,
/// the thighs a little past level and the heels under the hips, so the hips come down
/// `SQUAT` with the feet where they were (the thigh and the shin are each 0.225 of the
/// frame's height: at 95° forward and 63° back from the upright they give up 1.63 of their
/// length, 20.6 u of a striker's 12.6), the back upright as the root's crouch is but for a
/// lean that brings the head the last of `CROUCH_DROP` down, where the crouched hitbox's top
/// is. A crouch that walks (the RUN stance) rocks the thighs a little with the cycle
/// instead of striding; the kneeling command stance is left alone. In the air it is the
/// tuck: the feet drawn up under the body.
fn crouch(p: &mut Pose, i: &AnimInput) {
    let rock = if i.state == anim::RUN {
        6.0 * i.cycle.sin()
    } else {
        0.0
    };
    // The knees stay folded through a creep's rock: a thigh swung forward lifts the hips
    // as much as its shin raked back lowers them, so the feet keep to the floor.
    let (thigh_l, knee_l) = (-95.0 - rock, 158.0);
    let (thigh_r, knee_r) = (-95.0 + rock, 158.0);
    legs(p, thigh_l, knee_l, thigh_r, knee_r);
    p.rot[HIPS] = ry(HIPS_TILT) * p.rot[HIPS];
    // The feet stay near level on the ground under shins raked back past 60°, the heels a
    // little up as in any deep squat (a foot left at the shin's angle stood on its toes,
    // its tip in the floor).
    for (foot, thigh, knee) in [(FOOT_L, thigh_l, knee_l), (FOOT_R, thigh_r, knee_r)] {
        p.rot[foot] = ry(HEELS_UP - (HIPS_TILT + thigh + knee));
    }
    p.rot[SPINE] = ry(10.0) * p.rot[SPINE];
    // Arms that hang would reach the floor, and a long gun into it: the forearms come up
    // level over the knees, what lies along a forearm pointing ahead and what stands across
    // a fist standing up, as a creep's swing holds them. Arms that do something (a creep's
    // swing, a cast, a reload) are left to it.
    if i.state == anim::IDLE {
        arms(p, 78.0, -15.0, -15.0, 80.0, 80.0);
    }
    p.offset.z -= SQUAT;
}

/// A hold of the pose (FEEL.md 3.6: the hit-stop, shown in the picture alone): while it
/// lasts, whatever keeps it is advanced by nothing. It begins once the frame it is told in
/// is drawn (that frame shows the pose the word or the blow found, and the frames after it
/// show the same), lasts its seconds of the frames to come, and ends at once when the stance
/// changes, so that the next stance begins on its own tick: a hold eats drawn motion, never
/// timing. Nothing of the simulation reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    /// Seconds still held.
    left: f32,
    /// Told since the last frame: begins when this frame is drawn.
    told: f32,
    /// The stance held: another ends the hold.
    stance: u8,
    /// The frames' seconds so far, and the holds of the last `HOLD_WINDOW` as they were eaten
    /// (each run of held frames: when it ended, how long it held), the last of them still
    /// running when `running`: a body is held at most `HOLD_MOST` in any `HOLD_WINDOW`.
    age: f32,
    runs: [(f32, f32); HOLD_RUNS],
    last: usize,
    running: bool,
}

/// A body is held at most this long in any half second (RA2's G2, the architect's bound of
/// 2026-12-25: under four strikers a struck body's wind-up lost a quarter of itself to holds,
/// under fifteen nine tenths).
pub const HOLD_MOST: f32 = 0.1;
pub const HOLD_WINDOW: f32 = 0.5;
/// The runs of held frames kept: more than fit in a window (a run holds a frame at least).
const HOLD_RUNS: usize = 8;

impl Hold {
    /// Hold for `secs` from the end of this frame (a longer hold under way stands).
    pub fn tell(&mut self, secs: f32) {
        if secs.is_finite() {
            self.told = self.told.max(secs);
        }
    }

    /// Whether this frame or the ones to come are held.
    pub fn holding(&self) -> bool {
        self.left > 0.0 || self.told > 0.0
    }

    /// What the holds took in the window that ends now: every run that ended inside it,
    /// whole (so never less than they took there).
    fn spent(&self) -> f32 {
        let from = self.age - HOLD_WINDOW;
        self.runs
            .iter()
            .filter(|(end, held)| *held > 0.0 && *end > from)
            .map(|(_, held)| held)
            .sum()
    }

    /// A frame of `dt` seconds in which the stance is `stance`: how many of its seconds the
    /// pose moves by (`dt` less what the hold took, no more than `HOLD_MOST` in any
    /// `HOLD_WINDOW`: a hold over its share is cut).
    pub fn eat(&mut self, dt: f32, stance: u8) -> f32 {
        let dt = dt.max(0.0);
        self.age += dt;
        if stance != self.stance {
            self.left = 0.0;
        }
        let want = self.left.clamp(0.0, dt);
        // (A hundred-thousandth of a second of room for the frames' sums.)
        let eaten = want.min((HOLD_MOST + 1e-5 - self.spent()).max(0.0));
        self.left = if eaten < want { 0.0 } else { self.left - eaten };
        if eaten > 0.0 {
            if !self.running {
                self.last = (self.last + 1) % HOLD_RUNS;
                self.runs[self.last] = (self.age, 0.0);
            }
            let run = &mut self.runs[self.last];
            *run = (self.age, run.1 + eaten);
        }
        self.running = eaten > 0.0;
        if self.told > 0.0 {
            self.left = self.left.max(self.told);
            self.told = 0.0;
            self.stance = stance;
        }
        dt - eaten
    }
}

/// The clips the animator plays by their keys (MODELS.md 9.1), not by a row of the play
/// table, since no stance chooses them: a struck body's flinch, light and heavy (FEEL.md 3.6),
/// and the getting up of a body whose knockdown has ended.
pub const FLINCH: &str = "hit";
pub const FLINCH_HEAVY: &str = "hit_heavy";
pub const GET_UP: &str = "get_up";
/// The getting up is played this many times as fast as its clip was made (SOLDIER-KIT.md 2.4:
/// lying to standing in 0.45 s).
pub const GET_UP_RATE: f32 = 2.5;
/// A flinch's motion is laid on whole for this share of its clip, then let go, so that it
/// ends where it began whatever the clip's last frame is (the library's hit ends bent).
const FLINCH_WHOLE: f32 = 0.6;

/// A clip the animator plays beside a stance (a flinch, a getting up): which of the set's,
/// and how far into it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Beside {
    clip: u16,
    t: f32,
    /// Begun this frame: its clock runs from the next (as a hold does, it begins once the
    /// frame it is told in is drawn).
    fresh: bool,
}

impl Beside {
    fn begun(clip: usize) -> Beside {
        Beside {
            clip: clip as u16,
            t: 0.0,
            fresh: true,
        }
    }

    /// A frame of `dt` seconds of the stance's clock.
    fn run(slot: &mut Option<Beside>, dt: f32) {
        if let Some(b) = slot {
            if b.fresh {
                b.fresh = false;
            } else {
                b.t += dt;
            }
        }
    }
}

/// Per-entity animation state: the running clock, the run phase and the cross-fade.
#[derive(Clone, Copy, Debug)]
pub struct Animator {
    state: u8,
    crouched: bool,
    t: f32,
    /// Seconds since what the body does began: a blow's three parts are one (the clock of
    /// the legs that another clip gives it).
    whole: f32,
    cycle: f32,
    from: Pose,
    fade: f32,
    /// Seconds the fade into the present state takes (`fade_secs`).
    fade_over: f32,
    /// The fade is a blow's strike (into its swing, or out of its wind-up straight into its
    /// recovery): it eases out (`ease_out`).
    struck: bool,
    current: Pose,
    /// Where in a stride's loop the body is, 0 to 1: advanced by the ground covered over
    /// the clips' strides (MODELS.md 9.1), as `cycle` is for the procedural run.
    phase: f32,
    /// The ground speed, smoothed: what picks the clips of a stride.
    speed: f32,
    /// The frame's own ground speed as the frame before drew it.
    drawn_speed: f32,
    /// The hold of the pose a blow's landing asked for (FEEL.md 3.6), if any.
    hold: Hold,
    /// The flinch laid over the stance (FEEL.md 3.6), while it lasts.
    flinch: Option<Beside>,
    /// The getting up from a knockdown, played in place of the idle or the stride it ended
    /// in, while it lasts.
    rising: Option<Beside>,
    /// How far the second hand is on the haft of what is held in two, 0 to 1; none before
    /// the first pose (a body appears with its hands where they belong).
    two: Option<f32>,
    /// Seconds since a shot left what is aimed (LOOK.md 6.8): its stance is kicked for its
    /// row's time. And whether the cast under way has had its shot.
    kick: Option<f32>,
    shot: bool,
    /// How far the leading hand of what is held in two has slid down the haft to the rear
    /// one, 0 (where it is carried) to 1 (in a blow); none before the first pose.
    slid: Option<f32>,
    /// The way a row laid the second hand's palm (`play::TWO_OVER`, `TWO_UNDER`), kept
    /// while the hand leaves the haft after it; none: its hold's way.
    palm: Option<Palm>,
    /// The pose last drawn was held in both hands by its row (`play::TWO`): what is let go
    /// over `RETURN_SECS`.
    row_two: bool,
    /// On a blow's path (LOOK.md 6.8): how far the path has the leading hand slid down.
    led: Option<f32>,
    /// How far a row turns the whole body about its upright axis (`play::SPIN`), degrees
    /// leftward: laid over the pose that is drawn, and in none that is faded from.
    spun: f32,
}

/// A part of a blow that ran this share of its time was played out: the next part goes on
/// along the weapon's path without a fade (a frame may fall on either side of its end).
const PLAYED_OUT: f32 = 0.85;
/// A kick is forgotten after so long, whatever its row's time.
const KICK_MOST: f32 = 1.0;
/// A cast that ends within this share of its time has had its shot (the stance of the
/// shot is a tick long, and a frame may fall on either side of its end).
const KICK_NEAR: f32 = 0.8;

impl Default for Animator {
    fn default() -> Self {
        Animator::new(anim::IDLE)
    }
}

impl Animator {
    /// A body first seen in `state`. One that is dead by then lies where it fell: only a
    /// death that comes over a body in sight is a fall.
    pub fn new(state: u8) -> Animator {
        Animator {
            state,
            crouched: false,
            t: if state == anim::DEAD { LONG_DEAD } else { 0.0 },
            whole: 0.0,
            cycle: 0.0,
            from: Pose::REST,
            // No fade on first sight: an entity appears in its pose.
            fade: 1.0,
            fade_over: fade_secs(state),
            struck: false,
            current: Pose::REST,
            phase: 0.0,
            speed: 0.0,
            drawn_speed: 0.0,
            hold: Hold::default(),
            flinch: None,
            rising: None,
            two: None,
            kick: None,
            shot: false,
            slid: None,
            palm: None,
            row_two: false,
            led: None,
            spun: 0.0,
        }
    }

    /// A blow's word is shown on this body (FEEL.md 3.6): it flinches with the set's
    /// `FLINCH_HEAVY` under a heavy blow when the set has that clip, else with `FLINCH`, laid
    /// over whatever it is doing for the clip's own length, again from its start when one is
    /// under way. Its clock is the stance's (a hold holds it: the flinch follows the hold).
    /// Nothing without the set or the clip; a thing, a body on the ground and a stance whose
    /// own row lays a clip over it (the stagger's) show none.
    pub fn flinch(&mut self, set: Option<&ClipSet>, heavy: bool) {
        let Some(set) = set else { return };
        let index = |key: &str| set.clips.iter().position(|c| c.key == key);
        let clip = heavy
            .then(|| index(FLINCH_HEAVY))
            .flatten()
            .or_else(|| index(FLINCH));
        if let Some(clip) = clip {
            self.flinch = Some(Beside::begun(clip));
        }
    }

    /// Whether a flinch is under way.
    pub fn flinching(&self) -> bool {
        self.flinch.is_some()
    }

    pub fn state(&self) -> u8 {
        self.state
    }

    /// Hold the pose for `secs` once this frame is drawn (FEEL.md 3.6): the stance's clock,
    /// its fade and the stride stop until the hold is over or the stance changes.
    pub fn hold(&mut self, secs: f32) {
        self.hold.tell(secs);
    }

    /// Whether the pose is held, or will be from this frame on.
    pub fn held(&self) -> bool {
        self.hold.holding()
    }

    /// Advance by `dt` seconds in which the entity moved `moved` (a vector in world space) and
    /// return the pose to draw.
    pub fn advance(
        &mut self,
        state: u8,
        dt: f32,
        moved: Vec3,
        pitch: f32,
        hips_z: f32,
        weight: f32,
    ) -> Pose {
        self.advance_posture(state, false, dt, moved, pitch, hips_z, weight)
    }

    /// `advance`, with the posture: a crouch going down or coming up is cross-faded like
    /// a change of stance, over `FADE_SECS`, without restarting the stance's clock.
    #[allow(clippy::too_many_arguments)]
    pub fn advance_posture(
        &mut self,
        state: u8,
        crouched: bool,
        dt: f32,
        moved: Vec3,
        pitch: f32,
        hips_z: f32,
        weight: f32,
    ) -> Pose {
        self.advance_motion(
            state,
            crouched,
            dt,
            moved,
            pitch,
            hips_z,
            weight,
            &Motion::NONE,
        )
    }

    /// The stride's pose from the set (MODELS.md 9.1): the two clips whose speeds lie
    /// round the body's, blended, at the phase the ground covered has brought it to.
    fn stride(&mut self, set: &ClipSet, held: u8, distance: f32, hips_z: f32) -> Option<Pose> {
        let clip = |p: &crate::clips::Play| set.clips.get(p.clip as usize).map(|c| (p.speed, c));
        let mut slower: Option<(u16, &Clip)> = None;
        let mut faster: Option<(u16, &Clip)> = None;
        for (speed, c) in set.plays(anim::RUN, held, None, None).filter_map(clip) {
            if (speed as f32) <= self.speed {
                if slower.is_none_or(|(s, _)| speed >= s) {
                    slower = Some((speed, c));
                }
            } else if faster.is_none_or(|(s, _)| speed < s) {
                faster = Some((speed, c));
            }
        }
        let (a, b, w) = match (slower, faster) {
            (Some((sa, a)), Some((sb, b))) => {
                let w = (self.speed - sa as f32) / (sb as f32 - sa as f32).max(1.0);
                (a, b, w.clamp(0.0, 1.0))
            }
            (Some((_, a)), None) | (None, Some((_, a))) => (a, a, 0.0),
            (None, None) => return None,
        };
        let stride = (a.stride + (b.stride - a.stride) * w) * hips_z;
        if stride > 1.0 {
            self.phase = (self.phase + distance / stride).rem_euclid(1.0);
        }
        let pose = a.sample(self.phase * a.seconds(), hips_z);
        Some(if w > 0.0 {
            pose.blend(&b.sample(self.phase * b.seconds(), hips_z), w)
        } else {
            pose
        })
    }

    /// The stance's pose from the row the set plays for it, when it has one, and whether
    /// the pose stands on the clip's own hips (a row laid over the procedural pose stands
    /// on that pose's).
    fn played(&self, set: &ClipSet, i: &AnimInput, motion: &Motion<'_>) -> Option<(Pose, bool)> {
        let play = row_of(set, i.state, motion)?;
        let clip = set.clip_of(play)?;
        let mut p = clip.sample(clip_seconds(clip, i.state, i.t, motion.act), i.hips_z);
        if let Some(legs) = set.clips.get(play.legs as usize) {
            // (A clip that strikes strikes with the ability; one that does not is played on
            // through all of a blow's parts.)
            let at = match legs.mark(legs.strike) {
                Some(_) => clip_seconds(legs, i.state, i.t, motion.act),
                None => self.whole,
            };
            p = splice(&p, &legs.sample(at, i.hips_z));
        }
        if play.flags & crate::clips::play::OVER == 0 {
            return Some((p, true));
        }
        // Laid over: what the clip has moved since its first frame, on the stance's own
        // procedural pose.
        let first = clip.sample(0.0, i.hips_z);
        let mut over = stance(i);
        for b in 0..crate::clips::DRIVEN {
            over.rot[b] = (over.rot[b] * (first.rot[b].inverse() * p.rot[b])).normalize();
        }
        over.offset += p.offset - first.offset;
        Some((over, false))
    }

    /// A stride's or a jump's pose with the arms of the hold's carry, when the hold's idle
    /// row is one (`play::CARRY`): what is held in two hands stays in them on the move.
    fn carried(&self, set: &ClipSet, i: &AnimInput, held: u8, mut p: Pose) -> Pose {
        let carry = set
            .plays(anim::IDLE, held, None, None)
            .find(|row| row.flags & crate::clips::play::CARRY != 0)
            .and_then(|row| set.clip_of(row));
        if let Some(clip) = carry {
            let arms = clip.sample(i.t, i.hips_z);
            p.rot[CLAVICLE_L..=HAND_R].copy_from_slice(&arms.rot[CLAVICLE_L..=HAND_R]);
        }
        p
    }

    /// The pose the body is on its way to: the stance's clip or, without one, its
    /// procedural pose; the stride's legs under it when the body covers ground in a
    /// stance of the arms; the crouch and the look over it.
    fn target(&mut self, i: &AnimInput, distance: f32, motion: &Motion<'_>) -> Pose {
        if motion.rigid {
            // No clip, no look, no crouch: the procedural reel and fall on what it is
            // bound to, and its rest otherwise.
            return match i.state {
                anim::STAGGER | anim::DEAD | anim::DOWN => stance(i),
                _ => Pose::REST,
            };
        }
        let set = motion.clips;
        let strides = i.state == anim::RUN || (walks_under(i.state) && self.speed > STRIDE_UNDER.0);
        let stride = match set {
            Some(set) if strides => self.stride(set, motion.hold, distance, i.hips_z),
            _ => None,
        };
        let (mut p, mut clipped) = match (i.state, stride) {
            (anim::RUN, Some(stride)) => (stride, true),
            (_, stride) => {
                let (base, clipped) = set
                    .and_then(|set| self.played(set, i, motion))
                    .unwrap_or_else(|| (stance(i), false));
                let (from, to) = STRIDE_UNDER;
                match stride {
                    Some(stride) => {
                        let w = ((self.speed - from) / (to - from)).clamp(0.0, 1.0);
                        (base.blend(&splice(&base, &stride), w), clipped || w > 0.0)
                    }
                    None => (base, clipped),
                }
            }
        };
        if lies(i.state) {
            return p;
        }
        if let (Some(set), true, anim::RUN | anim::AIR) = (set, clipped, i.state) {
            p = self.carried(set, i, motion.hold, p);
        }
        // The squat is measured from hips that stand level over the feet: a clip's own
        // sunk or turned hips under it would put the feet through the floor and the
        // head off the crouched hitbox. (It goes before what is held is laid: over it, its arms
        // that hang took the weapon out of the stance's hands.)
        if i.crouched && i.state != anim::COMMAND && std::mem::take(&mut clipped) {
            p.offset = Vec3::ZERO;
            p.rot[HIPS] = Quat::IDENTITY;
        }
        if i.crouched && i.state != anim::COMMAND {
            crouch(&mut p, i);
        }
        self.led = match motion.held {
            Some(held) => self.lay_held(&mut p, i, motion, &held),
            None => None,
        };
        look(&mut p, i);
        p
    }

    /// What the hands hold laid over the pose. The weapon's path, where the row the stance
    /// plays names one (LOOK.md 6.8): the arms are solved onto it, whatever the clip's arms
    /// do. Else the hold's stance over whatever the legs and the trunk play (LOOK.md 6.3),
    /// kicked by a shot just fired; not over a row that is a look's own or an ability's.
    /// On a path, how far the leading hand has slid down the haft.
    fn lay_held(
        &self,
        p: &mut Pose,
        i: &AnimInput,
        motion: &Motion<'_>,
        held: &Held<'_>,
    ) -> Option<f32> {
        let path = motion.clips.and_then(|set| path(set, i, motion));
        let path = path.zip(held.right).and_then(|((blow, at), grip)| {
            let (both, home) = (grip.second.is_some(), grip.stance.as_ref());
            Some((grip, blow.at(at, both, home, held.rig.shoulder())?))
        });
        if let Some((grip, led)) = path {
            let hand = grip.hand(false);
            crate::blow::lead(p, &held.rig, grip, &led, hand);
            // The other arm is not the clip's either (its trunk is gone from under it):
            // what it holds stays where it is carried, and an empty hand of a blow of one
            // hand is a fist before its own side.
            match held.off.and_then(|g| Some((g, g.stance?))) {
                Some((off, stance)) => {
                    crate::grip::carry(p, &held.rig, off, &stance, off.hand(true), 1.0)
                }
                None if !led.stance.two => crate::blow::free_hand(p, &held.rig, !hand),
                None => {}
            }
            return Some(led.slide);
        }
        if own_row(i, motion) {
            return None;
        }
        // (A guard with something in the off hand is that hand's: the other keeps the
        // clip's arm, beside the shield.)
        let right = held.right.filter(|_| !shielded(i, motion));
        for (grip, off) in [(right, false), (held.off, true)] {
            if let Some((grip, stance)) = grip.and_then(|g| Some((g, g.stance_in(i.state)?))) {
                let stance = match self.kick {
                    Some(t) if !off => grip.kick.laid(&stance, t),
                    _ => stance,
                };
                crate::grip::carry(p, &held.rig, grip, &stance, grip.hand(off), 1.0);
            }
        }
        None
    }

    /// The getting up's pose while it lasts (`GET_UP` at `GET_UP_RATE`); when it is over the
    /// stance's own pose comes in from where it left the body, as at a change of stance.
    fn risen(&mut self, i: &AnimInput, motion: &Motion<'_>) -> Option<Pose> {
        let r = self.rising?;
        let clip = motion.clips.and_then(|set| set.clips.get(r.clip as usize));
        let at = r.t * GET_UP_RATE;
        match clip {
            Some(clip) if at < clip.seconds() => Some(clip.sample(at, i.hips_z)),
            _ => {
                self.rising = None;
                self.from = self.current;
                self.fade = 0.0;
                self.fade_over = FADE_SECS;
                None
            }
        }
    }

    /// The flinch laid over the pose (FEEL.md 3.6): what its clip has moved since its first
    /// frame, bone by bone, whole for `FLINCH_WHOLE` of its length and let go over the rest;
    /// over with its clip. Not on a thing, a body on the ground or getting up, nor over a
    /// stance whose own row lays a clip over it (the stagger lays the flinch itself).
    fn lay_flinch(&mut self, p: &mut Pose, i: &AnimInput, motion: &Motion<'_>) {
        let Some(f) = self.flinch else { return };
        let clip = motion.clips.and_then(|set| set.clips.get(f.clip as usize));
        let Some(clip) = clip.filter(|c| f.t < c.seconds()) else {
            self.flinch = None;
            return;
        };
        let laid = motion.clips.is_some_and(|set| own_over(set, i, motion));
        // (Nothing has moved yet on the frame it is told in, nor while a hold holds it.)
        if f.t <= 0.0 || motion.rigid || lies(i.state) || self.rising.is_some() || laid {
            return;
        }
        let u = f.t / clip.seconds();
        let w = if u < FLINCH_WHOLE {
            1.0
        } else {
            ease((1.0 - u) / (1.0 - FLINCH_WHOLE))
        };
        let (first, now) = (clip.sample(0.0, i.hips_z), clip.sample(f.t, i.hips_z));
        for b in 0..crate::clips::DRIVEN {
            let moved = first.rot[b].inverse() * now.rot[b];
            p.rot[b] = (p.rot[b] * Quat::IDENTITY.slerp(moved, w)).normalize();
        }
        p.offset += (now.offset - first.offset) * w;
    }

    /// `advance_posture`, with what lets a stance be drawn from an authored clip
    /// (MODELS.md 9.1): the set, the hold, the acted ability's times. Without a set, or
    /// for a stance the set has no clip for, the procedural pose, as before.
    #[allow(clippy::too_many_arguments)]
    pub fn advance_motion(
        &mut self,
        state: u8,
        crouched: bool,
        dt: f32,
        moved: Vec3,
        pitch: f32,
        hips_z: f32,
        weight: f32,
        motion: &Motion<'_>,
    ) -> Pose {
        if state != self.state {
            self.change(state, crouched, motion);
        } else if crouched != self.crouched {
            self.from = self.current;
            self.fade = 0.0;
            self.fade_over = FADE_SECS;
            // (A posture's fade is no strike's, whatever stance it is taken in: review RA3, S6.)
            self.struck = false;
            self.crouched = crouched;
        }
        let dt = dt.clamp(0.0, 0.25);
        // A hold (FEEL.md 3.6) takes its share of the frame: the pose moves by the rest, and
        // the ground covered in the share it took is not strode.
        let moving = self.hold.eat(dt, state);
        let moved = if dt > 0.0 {
            moved * (moving / dt)
        } else {
            moved
        };
        let dt = moving;
        let distance = moved.truncate().length();
        self.t += dt;
        self.whole += dt;
        // The shot (LOOK.md 6.8): what is aimed kicks from the moment the bolt leaves.
        self.kick = self.kick.map(|t| t + dt).filter(|t| *t < KICK_MOST);
        let leaves = motion
            .act
            .filter(|a| state == anim::CAST && self.t >= a.windup);
        if leaves.is_some() && !std::mem::replace(&mut self.shot, true) {
            self.kick = Some(0.0);
        }
        self.cycle = (self.cycle + distance / cycle_units(weight) * std::f32::consts::TAU)
            .rem_euclid(std::f32::consts::TAU);
        self.fade = (self.fade + dt / self.fade_over).min(1.0);
        // (A frame the hold took whole keeps the speed the frame before drew: a stride drawn
        // without a clip takes its size from it, and stands still under the hold.)
        let speed = if dt > 0.0 {
            distance / dt
        } else {
            self.drawn_speed
        };
        self.drawn_speed = speed;
        self.speed += (speed - self.speed) * (dt / SPEED_SMOOTH_SECS).min(1.0);
        let input = AnimInput {
            state,
            t: self.t,
            cycle: self.cycle,
            speed,
            pitch,
            hips_z,
            weight,
            crouched,
        };
        let mut target = self.target(&input, distance, motion);
        Beside::run(&mut self.rising, dt);
        if let Some(rise) = self.risen(&input, motion) {
            target = rise;
        }
        Beside::run(&mut self.flinch, dt);
        self.lay_flinch(&mut target, &input, motion);
        self.current = if self.fade >= 1.0 {
            target
        } else {
            let eased = if self.struck { ease_out } else { ease };
            self.from.blend(&target, eased(self.fade))
        };
        self.keep_clear(&input, motion);
        self.second_hand(&input, dt, motion);
        self.spin(&input, dt, motion);
        match self.spun {
            0.0 => self.current,
            by => turned(&self.current, by),
        }
    }

    /// The turn of a row that spins the body (`play::SPIN`): once round over the blow's
    /// active part, evenly, as its trail runs. A body that is stopped in it (killed, thrown
    /// down) comes back to where it faces by the shorter way, over a fade's length.
    fn spin(&mut self, i: &AnimInput, dt: f32, motion: &Motion<'_>) {
        let row = motion.clips.and_then(|set| {
            let play = row_of(set, i.state, motion)?;
            let spins = play.flags & crate::clips::play::SPIN != 0;
            set.clip_of(play).filter(|_| spins)
        });
        self.spun = match (row, i.state) {
            (Some(clip), anim::SWING) => {
                let at = phase(clip, clip_seconds(clip, i.state, i.t, motion.act));
                360.0 * (at - 1.0).clamp(0.0, 1.0)
            }
            (Some(_), _) => 0.0,
            (None, _) => {
                let left = (self.spun + 180.0).rem_euclid(360.0) - 180.0;
                let step = 180.0 * dt / FADE_SECS;
                left.signum() * (left.abs() - step).max(0.0)
            }
        };
    }

    /// The stance changes: the fade from where the body is, the getting up after a
    /// knockdown, a shot's kick, the clock from nothing.
    fn change(&mut self, state: u8, crouched: bool, motion: &Motion<'_>) {
        // A knockdown that ends gets the body up (SOLDIER-KIT.md 2.4), when the set has
        // the clip; a stance but the idle and the stride cuts the getting up.
        let up = self.state == anim::DOWN && !motion.rigid;
        self.rising = match motion.clips {
            Some(set) if up && matches!(state, anim::IDLE | anim::RUN) => set
                .clips
                .iter()
                .position(|c| c.key == GET_UP)
                .map(Beside::begun),
            _ if matches!(state, anim::IDLE | anim::RUN) => self.rising,
            _ => None,
        };
        self.from = self.current;
        // A blow on its weapon's path goes on along it from its wind-up into its swing
        // and from its swing into its recovery (LOOK.md 6.8): the path is one, and a
        // fade from where the last part ended would hold the weapon back behind it.
        self.fade = match self.on_path(state, motion) {
            true => 1.0,
            false => 0.0,
        };
        self.fade_over = fade_secs(state);
        // What a row held out in both hands goes back to where it is carried: a longer
        // way than a stance's fade is for.
        if self.row_two && matches!(state, anim::IDLE | anim::RUN | anim::AIR) {
            self.fade_over = self.fade_over.max(RETURN_SECS);
        }
        // (Into a swing from whatever came before it, its wind-up's samples lost too.)
        self.struck =
            state == anim::SWING || (self.state == anim::WINDUP && state == anim::RECOVER);
        // A cast that reached its moment and is over the next frame still kicks.
        let cast = self.state == anim::CAST && !self.shot;
        if cast && motion.act.is_some_and(|a| self.t >= a.windup * KICK_NEAR) {
            self.kick = Some(0.0);
        }
        self.shot = false;
        self.t = 0.0;
        let goes_on = matches!(
            (self.state, state),
            (anim::WINDUP, anim::SWING | anim::RECOVER) | (anim::SWING, anim::RECOVER)
        );
        if !goes_on {
            self.whole = 0.0;
        }
        self.state = state;
        self.crouched = crouched;
    }

    /// Whether the stance `next` goes on along the path the present one is on: the swing
    /// after a wind-up that was played out, the recovery after such a swing.
    fn on_path(&self, next: u8, motion: &Motion<'_>) -> bool {
        let out = |of: f32| self.t >= of * PLAYED_OUT;
        let goes_on = match (self.state, next, motion.act) {
            (anim::WINDUP, anim::SWING, Some(act)) => out(act.windup),
            (anim::SWING, anim::RECOVER, Some(act)) => out(act.active),
            _ => false,
        };
        let led = |set: &ClipSet| {
            row_of(set, next, motion).is_some_and(|p| p.path != crate::clips::NO_PATH)
        };
        goes_on && self.led.is_some() && motion.clips.is_some_and(led)
    }

    /// What the hands hold kept out of the body's own head and trunk in the pose that is
    /// drawn (LOOK.md 6.8): whatever the clip, the path or the fade between two of them
    /// would take through. Not on the ground (the resting pose lays its own hands). A
    /// hold's own stance is not touched once the body stands in it (its numbers were set
    /// clear, close to the body, on every body): on the way into it, by as much as is
    /// left of the fade.
    fn keep_clear(&mut self, i: &AnimInput, motion: &Motion<'_>) {
        let Some(held) = motion.held.filter(|_| !motion.rigid && !lies(i.state)) else {
            return;
        };
        let own = own_row(i, motion) || self.led.is_some();
        for (grip, off) in [(held.right, false), (held.off, true)] {
            let Some(grip) = grip else { continue };
            let stands = grip.carried(i.state) && !own && (off || !shielded(i, motion));
            let weight = if stands { 1.0 - ease(self.fade) } else { 1.0 };
            crate::blow::keep_clear(&mut self.current, &held.rig, grip, grip.hand(off), weight);
        }
    }

    /// Whether the second hand is on a two-hander's haft in the pose last drawn: its
    /// fingers close round the haft then, at the haft's radius there.
    pub fn second_on(&self) -> bool {
        self.two.is_some_and(|two| two > 0.5)
    }

    /// The second hand on the haft of what is held in two (EQUIPMENT.md 5.3), solved on
    /// the pose that is drawn, after the fade: it comes to the haft and leaves it over
    /// `FADE_SECS`, and is on it in every frame between.
    fn second_hand(&mut self, i: &AnimInput, dt: f32, motion: &Motion<'_>) {
        let held = motion.held.and_then(|h| Some((h.rig, h.right?)));
        // (On a path, by the path's word: a thrust of two hands, a punch of one. And a row
        // may hold it in both hands through its own clip: `play::TWO`.)
        let path = motion.clips.and_then(|set| path(set, i, motion));
        let row = match shielded(i, motion) {
            true => RowTwo::No,
            false => own_two(i, motion),
        };
        let by_row = row != RowTwo::No;
        let stance = held.is_some_and(|(_, grip)| {
            grip.carried(i.state) && !own_row(i, motion) && !shielded(i, motion)
        });
        let on = held.is_some_and(|(_, grip)| {
            let both = match path {
                Some((blow, _)) => blow.two && grip.second.is_some(),
                None => grip.two_handed(i.state, stance) || (by_row && grip.second.is_some()),
            };
            !motion.rigid && !lies(i.state) && both
        });
        let step = dt / FADE_SECS;
        let two = match self.two {
            None => on as u8 as f32,
            Some(two) if on => (two + step).min(1.0),
            Some(two) => (two - step).max(0.0),
        };
        self.two = Some(two);
        // In its stance the leading hand is where it is carried, apart from the rear one by
        // the body's measure; in a clip's blow it has slid down the haft to it, and it
        // goes back up after (EQUIPMENT.md 3): over a fade's length either way. A row that
        // holds it in both hands holds it as it is carried.
        let carried = stance || by_row;
        // (On a path the path says how far, moment by moment.)
        let slid = match (self.slid, carried, self.led.filter(|_| path.is_some())) {
            (_, _, Some(led)) => led,
            (None, ..) => !carried as u8 as f32,
            (Some(slid), false, _) => (slid + step).min(1.0),
            (Some(slid), true, _) => (slid - step).max(0.0),
        };
        self.slid = Some(slid);
        // (The palm's way a row gave stays while the hand leaves the haft after it.)
        self.row_two = by_row && on;
        match row {
            RowTwo::Over => self.palm = Some(Palm::Over),
            RowTwo::Under => self.palm = Some(Palm::Under),
            RowTwo::AsHeld => self.palm = None,
            // (Off the haft, or on it again by its hold's own word: the hold's way.)
            RowTwo::No if on || two <= 0.0 => self.palm = None,
            RowTwo::No => {}
        }
        if let Some((rig, grip)) = held.filter(|_| two > 0.0) {
            let led = path.is_some();
            let (on, slid) = (ease(two), if led { slid } else { ease(slid) });
            let gives = if led { Gives::Weapon } else { Gives::Trunk };
            // (A row's own word for the second palm goes over its hold's.)
            let mut laid = *grip;
            if let (Some(second), Some(palm)) = (&mut laid.second, self.palm) {
                second.palm = palm;
            }
            let grip = &laid;
            crate::grip::second_hand(&mut self.current, &rig, grip, grip.left, on, slid, gives);
            // (What drawing it in took into the body is taken out again, and drawn in once
            // more by what is then short: a finger's breadth, within what it is kept clear
            // by. Not in a hold's own stance, which is left as it was placed.)
            let stands = stance && self.fade >= 1.0;
            if !stands && crate::blow::keep_clear(&mut self.current, &rig, grip, grip.left, 1.0) {
                crate::grip::second_hand(&mut self.current, &rig, grip, grip.left, on, slid, gives);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::skin_matrices;
    use crate::rig::{self, ALL_BONES};
    use gm_core::vocab::ArchetypeFrame;

    const STATES: [u8; 13] = [
        anim::IDLE,
        anim::RUN,
        anim::AIR,
        anim::WINDUP,
        anim::SWING,
        anim::RECOVER,
        anim::DASH,
        anim::DEAD,
        anim::GUARD,
        anim::PARRY,
        anim::CAST,
        anim::STAGGER,
        anim::COMMAND,
    ];

    /// Review RA3: FEEL.md 9 (AP6a, part 0) says of the fade out of a wind-up that it
    /// eases out and "every other fade eases in and out as before". `Animator::struck` is set
    /// where the stance changes and is not cleared where only the posture does
    /// (`advance_motion`'s `else if crouched != self.crouched`): a crouch taken, or left,
    /// while the body is still in the swing or the recovery it struck into is faded by
    /// `ease_out` too. Two bodies in the same recovery for the same time, one from its
    /// wind-up and one from standing, crouch on the same frame: the same fade, by the rule.
    #[test]
    fn ra3_a_crouch_after_a_strike_fades_as_any_crouch() {
        let frame = 1.0 / 144.0;
        let run = |from: u8| {
            let mut a = Animator::new(anim::IDLE);
            let step = |a: &mut Animator, state: u8, crouched: bool| {
                a.advance_posture(state, crouched, frame, Vec3::ZERO, 0.0, 29.0, 0.0)
            };
            for _ in 0..60 {
                step(&mut a, from, false);
            }
            // In the recovery until its own fade is over (0.16 s), then down.
            for _ in 0..40 {
                step(&mut a, anim::RECOVER, false);
            }
            let standing = step(&mut a, anim::RECOVER, false);
            let first = step(&mut a, anim::RECOVER, true);
            (standing, first)
        };
        let (struck_before, struck) = run(anim::WINDUP);
        let (plain_before, plain) = run(anim::IDLE);
        assert_eq!(
            struck_before.offset, plain_before.offset,
            "the same pose before the crouch"
        );
        let down = |before: &Pose, now: &Pose| before.offset.z - now.offset.z;
        let (a, b) = (down(&struck_before, &struck), down(&plain_before, &plain));
        assert!(
            (a - b).abs() < 1e-4,
            "the first frame of a crouch (144 frames a second) brings the body down {a:.3} \
             units after a strike and {b:.3} units otherwise"
        );
    }

    fn at(state: u8, t: f32, cycle: f32) -> Pose {
        pose(&AnimInput {
            state,
            t,
            cycle,
            speed: FULL_SPEED,
            pitch: 0.0,
            hips_z: 29.0,
            weight: 0.0,
            crouched: false,
        })
    }

    #[test]
    fn a_crouch_brings_the_head_down_by_the_drop_and_keeps_the_feet_on_the_ground() {
        use gm_core::sim::CROUCH_DROP;
        for frame in rig::FRAMES {
            let pivots = rig::rest_pivots(frame);
            let (standing, crouched) = {
                let mut i = AnimInput {
                    state: anim::IDLE,
                    t: 0.0,
                    cycle: 0.0,
                    speed: 0.0,
                    pitch: 0.0,
                    hips_z: pivots[HIPS].z,
                    weight: 0.0,
                    crouched: false,
                };
                let up = skin_matrices(&pivots, ALL_BONES, &pose(&i));
                i.crouched = true;
                (up, skin_matrices(&pivots, ALL_BONES, &pose(&i)))
            };
            let at = |m: &[glam::Mat4; rig::BONES], b: usize| m[b].transform_point3(pivots[b]);
            let drop = at(&standing, HEAD).z - at(&crouched, HEAD).z;
            assert!(
                (drop - CROUCH_DROP).abs() < 2.5,
                "{frame:?}: the head came down {drop} for a drop of {CROUCH_DROP}"
            );
            for foot in [FOOT_L, FOOT_R] {
                let f = at(&crouched, foot);
                assert!(
                    (f.z - at(&standing, foot).z).abs() < 3.0,
                    "{frame:?}: the foot is at {f:?}"
                );
            }
        }
        // The posture fades like a stance: the first frame down is still the standing pose.
        let mut a = Animator::new(anim::IDLE);
        a.advance(anim::IDLE, 0.016, Vec3::ZERO, 0.0, 29.0, 0.0);
        let first = a.advance_posture(anim::IDLE, true, 0.001, Vec3::ZERO, 0.0, 29.0, 0.0);
        assert!(first.offset.z > -1.0, "{}", first.offset.z);
        let mut last = first;
        for _ in 0..12 {
            last = a.advance_posture(anim::IDLE, true, 0.016, Vec3::ZERO, 0.0, 29.0, 0.0);
        }
        assert!((last.offset.z + SQUAT).abs() < 0.01, "{}", last.offset.z);
    }

    #[test]
    fn every_state_gives_unit_rotations_and_keeps_the_body_near_the_ground() {
        let pivots = rig::rest_pivots(ArchetypeFrame::Striker);
        for state in STATES {
            for step in 0..40 {
                let p = at(state, step as f32 * 0.05, step as f32 * 0.4);
                for q in p.rot {
                    assert!(q.is_normalized(), "state {state}");
                }
                let m = skin_matrices(&pivots, ALL_BONES, &p);
                for b in 0..rig::BONES {
                    let at = m[b].transform_point3(pivots[b]);
                    assert!(at.is_finite());
                    assert!(
                        at.z > -8.0 && at.z < 75.0 && at.truncate().length() < 70.0,
                        "state {state} puts {} at {at:?}",
                        rig::NAMES[b]
                    );
                }
            }
        }
    }

    #[test]
    fn idle_hangs_the_arms_and_the_run_alternates_the_legs() {
        let pivots = rig::rest_pivots(ArchetypeFrame::Striker);
        let m = skin_matrices(&pivots, ALL_BONES, &at(anim::IDLE, 0.0, 0.0));
        for (hand, shoulder) in [(HAND_L, UPPER_ARM_L), (HAND_R, UPPER_ARM_R)] {
            let h = m[hand].transform_point3(pivots[hand]);
            assert!(
                h.z < pivots[shoulder].z - 10.0,
                "hands hang below the shoulders: {h:?}"
            );
            assert!(h.x > -1.0, "elbows bend forward, not backward: {h:?}");
        }
        // A quarter into the cycle the left foot is ahead, half a cycle later the right.
        let foot = |cycle: f32, b: usize| {
            let m = skin_matrices(&pivots, ALL_BONES, &at(anim::RUN, 1.0, cycle));
            m[b].transform_point3(pivots[b]).x
        };
        let q = std::f32::consts::FRAC_PI_2;
        assert!(foot(q, FOOT_L) > 5.0 && foot(q, FOOT_R) < -2.0);
        assert!(foot(3.0 * q, FOOT_R) > 5.0 && foot(3.0 * q, FOOT_L) < -2.0);
    }

    #[test]
    fn a_dead_body_lies_on_the_ground() {
        let pivots = rig::rest_pivots(ArchetypeFrame::Striker);
        let m = skin_matrices(&pivots, ALL_BONES, &at(anim::DEAD, 2.0, 0.0));
        let head = m[HEAD].transform_point3(pivots[HEAD]);
        let hips = m[HIPS].transform_point3(pivots[HIPS]);
        assert!(
            head.z < 10.0 && hips.z < 10.0,
            "head {head:?} hips {hips:?}"
        );
        assert!(head.x < -10.0, "it fell backward: {head:?}");
    }

    /// TB-281: the Warden and his venomers died again each time one came back to them. A body
    /// first seen dead lies at the end of its fall on its first frame, by the set's clip and
    /// by the procedural pose alike; one that dies in sight falls, once.
    #[test]
    fn a_body_first_seen_dead_lies_and_one_that_dies_in_sight_falls() {
        let mut set = made_up_set();
        set.plays
            .push(crate::clips::Play::plain(anim::DEAD, hold::ANY, 0, 0));
        for clips in [None, Some(&set)] {
            let motion = Motion {
                clips,
                ..Motion::NONE
            };
            let step = |a: &mut Animator, state: u8| {
                a.advance_motion(
                    state,
                    false,
                    1.0 / 60.0,
                    Vec3::ZERO,
                    0.0,
                    29.0,
                    0.0,
                    &motion,
                )
            };
            let mut seen = Animator::new(anim::IDLE);
            step(&mut seen, anim::IDLE);
            let falls: Vec<Pose> = (0..600).map(|_| step(&mut seen, anim::DEAD)).collect();
            let lies = *falls.last().unwrap();
            assert_ne!(falls[0], lies, "it stood");
            assert_ne!(falls[12], lies, "and falls");
            assert_eq!(falls[500], lies, "and has fallen once");
            let mut found = Animator::new(anim::DEAD);
            for frame in 0..60 {
                assert_eq!(step(&mut found, anim::DEAD), lies, "frame {frame}");
            }
        }
    }

    #[test]
    fn a_swing_reads_differently_from_its_windup() {
        let pivots = rig::rest_pivots(ArchetypeFrame::Striker);
        let hand = |state: u8| {
            let m = skin_matrices(&pivots, ALL_BONES, &at(state, 0.2, 0.0));
            m[HAND_R].transform_point3(pivots[HAND_R])
        };
        let (windup, swing) = (hand(anim::WINDUP), hand(anim::SWING));
        assert!(
            windup.z > pivots[CHEST].z,
            "the weapon hand is raised: {windup:?}"
        );
        assert!(
            swing.x > windup.x + 8.0,
            "the swing comes forward: {swing:?}"
        );
        assert!((windup - swing).length() > 15.0);
    }

    #[test]
    fn the_animator_cross_fades_and_keeps_its_phase() {
        let mut a = Animator::new(anim::IDLE);
        let idle = a.advance(anim::IDLE, 0.016, Vec3::ZERO, 0.0, 29.0, 0.0);
        // The first frame of a new state is still the old pose; it arrives within the fade.
        let first = a.advance(anim::GUARD, 0.001, Vec3::ZERO, 0.0, 29.0, 0.0);
        assert!(first.rot[FOREARM_L].angle_between(idle.rot[FOREARM_L]) < 0.05);
        let mut last = first;
        for _ in 0..12 {
            last = a.advance(anim::GUARD, 0.016, Vec3::ZERO, 0.0, 29.0, 0.0);
        }
        let guard = at(anim::GUARD, 0.0, 0.0);
        assert!(last.rot[FOREARM_L].angle_between(guard.rot[FOREARM_L]) < 0.01);
        // Running advances the cycle with the distance covered, not with time.
        let mut r = Animator::new(anim::RUN);
        let quarter = Vec3::new(RUN_CYCLE_UNITS / 4.0, 0.0, 0.0);
        r.advance(anim::RUN, 0.016, quarter, 0.0, 29.0, 0.0);
        assert!((r.cycle - std::f32::consts::FRAC_PI_2).abs() < 1e-3);
        r.advance(anim::RUN, 0.016, Vec3::new(0.0, 0.0, 50.0), 0.0, 29.0, 0.0);
        assert!(
            (r.cycle - std::f32::consts::FRAC_PI_2).abs() < 1e-3,
            "falling is not running"
        );
    }

    /// A set of three made-up clips: a blow of forty frames whose right upper arm turns
    /// three degrees a frame (marks at 10 and 20), and two strides, a slow and a fast one,
    /// whose left thigh turns through a full circle in a loop.
    fn made_up_set() -> ClipSet {
        use crate::clips::{DRIVEN, Play, pack_frame};
        let frames = |n: usize, bone: usize, step: f32| {
            let mut data = Vec::new();
            for f in 0..n {
                let mut rot = [Quat::IDENTITY; DRIVEN];
                rot[bone] = ry(f as f32 * step);
                data.extend_from_slice(&pack_frame(&rot, Vec3::ZERO));
            }
            data
        };
        let mut blow = Clip::new("blow", 30, false, 0.0, frames(41, UPPER_ARM_R, 3.0));
        blow.strike = 10;
        blow.rest = 20;
        let slow = Clip::new("slow", 30, true, 2.0, frames(31, THIGH_L, 12.0));
        let fast = Clip::new("fast", 30, true, 6.0, frames(21, THIGH_L, 18.0));
        // A flinch: the head nods four degrees a frame for ten frames.
        let flinch = Clip::new("flinch", 30, false, 0.0, frames(11, HEAD, 4.0));
        ClipSet {
            clips: vec![blow, slow, fast, flinch],
            plays: vec![
                Play::plain(anim::WINDUP, BLADE, 0, 0),
                Play::plain(anim::SWING, BLADE, 0, 0),
                Play::plain(anim::RECOVER, BLADE, 0, 0),
                Play::plain(anim::RUN, hold::ANY, 1, 60),
                Play::plain(anim::RUN, hold::ANY, 2, 260),
                // The blow's arm over the slow stride's legs, for a staff's guard.
                Play {
                    legs: 1,
                    ..Play::plain(anim::GUARD, STAFF, 0, 0)
                },
                // The flinch laid over the procedural stagger.
                Play {
                    flags: crate::clips::play::OVER,
                    ..Play::plain(anim::STAGGER, hold::ANY, 3, 0)
                },
                // A staff's idle is the blow's arm, and it is carried on the move.
                Play {
                    flags: crate::clips::play::CARRY,
                    ..Play::plain(anim::IDLE, STAFF, 0, 0)
                },
            ],
            holds: vec![("sword".into(), BLADE), ("staff".into(), STAFF)],
            abilities: Vec::new(),
            models: Vec::new(),
            grips: Vec::new(),
            blows: Vec::new(),
        }
    }

    /// The named holds of the made-up set.
    const BLADE: u8 = 1;
    const STAFF: u8 = 2;

    /// The right upper arm's turn in a pose of the made-up blow, in frames of that clip.
    fn blow_frame(p: &Pose) -> f32 {
        p.rot[UPPER_ARM_R]
            .angle_between(Quat::IDENTITY)
            .to_degrees()
            / 3.0
    }

    #[test]
    fn a_blow_reaches_its_marks_on_the_servers_ticks_whatever_the_clips_own_timing() {
        let set = made_up_set();
        // Two abilities play the one clip: a quick one and a slow one. Each is at the
        // strike frame when its own wind-up ends and at the rest frame when its own
        // active ticks end.
        for act in [
            Act {
                windup: 0.09,
                active: 0.045,
                recover: 0.3,
            },
            Act {
                windup: 0.8,
                active: 0.2,
                recover: 0.5,
            },
        ] {
            let motion = Motion {
                clips: Some(&set),
                hold: BLADE,
                act: Some(act),
                ..Motion::NONE
            };
            let mut a = Animator::new(anim::IDLE);
            let step = 0.005;
            let run = |a: &mut Animator, state: u8, secs: f32| {
                let mut last = Pose::REST;
                for _ in 0..(secs / step).round() as usize {
                    last =
                        a.advance_motion(state, false, step, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
                }
                last
            };
            // (A wind-up shorter than its own fade has not arrived when it ends: the
            // clip's place is asked directly, and the animator's where the fade is over.)
            let clip = &set.clips[0];
            assert!(
                (clip_seconds(clip, anim::WINDUP, act.windup, Some(act)) * 30.0 - 10.0).abs()
                    < 1e-3
            );
            assert!(
                (clip_seconds(clip, anim::SWING, act.active, Some(act)) * 30.0 - 20.0).abs() < 1e-3
            );
            let wound = run(&mut a, anim::WINDUP, act.windup);
            if act.windup > 0.2 {
                assert!(
                    (blow_frame(&wound) - 10.0).abs() < 0.2,
                    "{}",
                    blow_frame(&wound)
                );
            }
            run(&mut a, anim::SWING, act.active);
            // The recovery is the clip's own, no faster than twice its speed, and ends at
            // the clip's end.
            let early = run(&mut a, anim::RECOVER, 0.25);
            assert!(
                blow_frame(&early) > 20.0 && blow_frame(&early) <= 20.0 + 0.25 * 30.0 * 2.0 + 0.2
            );
            let done = run(&mut a, anim::RECOVER, 2.0);
            assert!(
                (blow_frame(&done) - 40.0).abs() < 0.2,
                "{}",
                blow_frame(&done)
            );
        }
        // Without the ability's times a clip plays at its own speed and waits at its marks.
        let clip = &set.clips[0];
        assert!((clip_seconds(clip, anim::WINDUP, 5.0, None) * 30.0 - 10.0).abs() < 1e-3);
        assert!((clip_seconds(clip, anim::SWING, 5.0, None) * 30.0 - 20.0).abs() < 1e-3);
        // In the air it goes as far as its strike, the legs' reach for the ground, and waits.
        let air = |t| clip_seconds(clip, anim::AIR, t, None) * 30.0;
        assert!((air(0.2) - 6.0).abs() < 1e-3 && (air(5.0) - 10.0).abs() < 1e-3);
    }

    /// FEEL.md 3.6: a hold shows the pose of the frame it is told in for its seconds of the
    /// frames after it, then the motion goes on from there (it ate that much of it); a change
    /// of stance ends it at once, and the next stance's clock starts on its own frame.
    #[test]
    fn a_held_pose_does_not_advance_and_the_next_stance_begins_on_its_frame() {
        let set = made_up_set();
        let act = Act {
            windup: 0.1,
            active: 0.2,
            recover: 0.3,
        };
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: Some(act),
            ..Motion::NONE
        };
        let frame = 1.0 / 60.0;
        let mut a = Animator::new(anim::WINDUP);
        let step = |a: &mut Animator, state: u8| {
            a.advance_motion(state, false, frame, Vec3::ZERO, 0.0, 29.0, 0.0, &motion)
        };
        for _ in 0..6 {
            step(&mut a, anim::WINDUP);
        }
        // The strike's frame: the swing begins, and its landing asks for 62.5 ms.
        let struck = step(&mut a, anim::SWING);
        a.hold(0.0625);
        assert!(a.held());
        let shown = step(&mut a, anim::SWING);
        assert_ne!(
            shown, struck,
            "the frame the hold is told in moves as any frame"
        );
        // Three whole frames (50 ms) show that pose; the fourth moves by what is left of it.
        for n in 0..3 {
            assert_eq!(step(&mut a, anim::SWING), shown, "held frame {n}");
        }
        let after = step(&mut a, anim::SWING);
        assert_ne!(after, shown);
        assert!(!a.held());
        // The swing's clock lost the 62.5 ms: 0.1 s into the stance as drawn (six frames),
        // it is at 0.0375 s of it, where a body never held is at 0.1.
        assert!((a.t - (6.0 * frame - 0.0625)).abs() < 1e-5, "{}", a.t);
        // A hold is ended by a change of stance, at once: the recovery begins on the frame
        // its stance does, and is not held.
        let mut b = Animator::new(anim::SWING);
        step(&mut b, anim::SWING);
        b.hold(1.0);
        let held = step(&mut b, anim::SWING);
        assert_eq!(step(&mut b, anim::SWING), held);
        let first = step(&mut b, anim::RECOVER);
        assert_eq!(b.state(), anim::RECOVER);
        assert!(
            (b.t - frame).abs() < 1e-6,
            "the recovery's clock runs from its frame"
        );
        assert!(!b.held());
        assert_ne!(step(&mut b, anim::RECOVER), first);
        // A hold told on the frame its stance changes (another body's word on its drawn
        // strike) holds the new stance.
        let mut c = Animator::new(anim::WINDUP);
        step(&mut c, anim::WINDUP);
        c.hold(0.06);
        let swung = step(&mut c, anim::SWING);
        assert_eq!(step(&mut c, anim::SWING), swung);
        assert_eq!(step(&mut c, anim::SWING), swung);
        assert_eq!(step(&mut c, anim::SWING), swung);
        assert_ne!(step(&mut c, anim::SWING), swung);
        // The clock of the hold alone: a frame takes what is left of it, and no more.
        let mut h = Hold::default();
        h.tell(0.03);
        assert_eq!(h.eat(0.016, anim::IDLE), 0.016);
        assert_eq!(h.eat(0.016, anim::IDLE), 0.0);
        assert!((h.eat(0.016, anim::IDLE) - 0.002).abs() < 1e-6);
        assert!(!h.holding());
        h.tell(f32::NAN);
        assert!(!h.holding(), "nonsense holds nothing");
    }

    /// RA2's G2, the architect's bound (FEEL.md 3.6): however many blows hold a body, it is held
    /// at most `HOLD_MOST` in any `HOLD_WINDOW`; a single hold is whole.
    #[test]
    fn a_body_is_held_at_most_a_tenth_of_any_half_second() {
        for fps in [30.0f32, 60.0, 144.0] {
            for every in [1usize, 2, 7] {
                let dt = 1.0 / fps;
                let mut h = Hold::default();
                let mut eaten = Vec::new();
                for n in 0..(4.0 * fps) as usize {
                    if n % every == 0 {
                        h.tell(0.0625);
                    }
                    eaten.push(dt - h.eat(dt, anim::IDLE));
                }
                let window = (HOLD_WINDOW * fps).round() as usize;
                let most = eaten
                    .windows(window)
                    .map(|w| w.iter().sum::<f32>())
                    .fold(0.0f32, f32::max);
                assert!(most <= HOLD_MOST + 1e-4, "{fps} fps, every {every}: {most}");
                assert!(
                    most >= HOLD_MOST - dt,
                    "{fps} fps, every {every}: only {most}"
                );
            }
        }
        let mut one = Hold::default();
        one.tell(0.1);
        let held: f32 = (0..30).map(|_| 0.01 - one.eat(0.01, anim::IDLE)).sum();
        assert!((held - 0.1).abs() < 1e-5, "{held}");
    }

    /// The bundle's own clips (MODELS.md 9.1): the library's hit, the flinch, and its death,
    /// which ends lying on the ground as the knockdown's fall will.
    fn shipped(key: &str, bytes: &[u8]) -> Clip {
        Clip::from_source(key, bytes).expect("a clip of the bundle's sources")
    }

    /// The made-up set with the bundle's `hit` as the flinch, and with or without a heavy
    /// one (the chest thrown back eight degrees a frame for five frames), the knockdown's
    /// fall (the bundle's death) and a getting up (the hips from lying to standing).
    fn flinch_set(heavy: bool) -> ClipSet {
        use crate::clips::{DRIVEN, Play, pack_frame};
        let mut set = made_up_set();
        set.clips[3] = shipped(
            FLINCH,
            include_bytes!("../../../assets/content/anims/hit.gmk"),
        );
        let frames = |n: usize, f: &dyn Fn(usize) -> ([Quat; DRIVEN], Vec3)| {
            let mut data = Vec::new();
            for i in 0..n {
                let (rot, offset) = f(i);
                data.extend_from_slice(&pack_frame(&rot, offset));
            }
            data
        };
        if heavy {
            let back = frames(6, &|i| {
                let mut rot = [Quat::IDENTITY; DRIVEN];
                rot[CHEST] = ry(-8.0 * i as f32);
                (rot, Vec3::ZERO)
            });
            set.clips
                .push(Clip::new(FLINCH_HEAVY, 30, false, 0.0, back));
        }
        let fall = set.clips.len() as u16;
        set.clips.push(shipped(
            "fall",
            include_bytes!("../../../assets/content/anims/death.gmk"),
        ));
        set.plays.push(Play::plain(anim::DOWN, hold::ANY, fall, 0));
        let up = frames(31, &|i| {
            let lying = 1.0 - i as f32 / 30.0;
            ([Quat::IDENTITY; DRIVEN], Vec3::new(0.0, 0.0, -0.93 * lying))
        });
        set.clips.push(Clip::new(GET_UP, 30, false, 0.0, up));
        set
    }

    /// FEEL.md 3.6: a struck body flinches whatever it is doing, for the clip's own length,
    /// and ends where it began; harder under a heavy blow when the set has the heavy clip,
    /// with the light one when it has not; after a hold, never during it. A thing, a body on
    /// the ground and a stance whose own row lays the flinch (the stagger) show none of it.
    #[test]
    fn a_struck_body_flinches_over_every_stance_it_can_be_struck_in() {
        let frame = 1.0 / 60.0;
        let flinched = |state: u8, set: &ClipSet, heavy: bool, rigid: bool| {
            let motion = Motion {
                clips: Some(set),
                hold: BLADE,
                act: Some(Act {
                    windup: 0.5,
                    active: 0.5,
                    recover: 0.5,
                }),
                rigid,
                ..Motion::NONE
            };
            let (mut a, mut b) = (Animator::new(state), Animator::new(state));
            let mut poses = Vec::new();
            for n in 0..40 {
                if n == 2 {
                    a.flinch(Some(set), heavy);
                }
                let pa = a.advance_motion(state, false, frame, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
                let pb = b.advance_motion(state, false, frame, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
                poses.push((pa, pb, a.flinching()));
            }
            poses
        };
        let light = flinch_set(false);
        let heavy = flinch_set(true);
        let most = |poses: &[(Pose, Pose, bool)], bone: usize| {
            poses
                .iter()
                .map(|(a, b, _)| a.rot[bone].angle_between(b.rot[bone]).to_degrees())
                .fold(0.0f32, f32::max)
        };
        for state in [
            anim::IDLE,
            anim::RUN,
            anim::AIR,
            anim::WINDUP,
            anim::SWING,
            anim::RECOVER,
            anim::DASH,
            anim::GUARD,
            anim::PARRY,
            anim::CAST,
            anim::RELOAD,
            anim::USE,
            anim::SIT,
            anim::COMMAND,
        ] {
            let poses = flinched(state, &light, false, false);
            // The told frame is drawn as before; the library's hit nods the head nearly 20
            // degrees; over by its 0.367 s (22 frames), and the pose is the stance's again.
            assert_eq!(poses[2].0, poses[2].1, "state {state}: the told frame");
            let head = most(&poses, HEAD);
            assert!(head > 15.0, "state {state}: the head moved {head}");
            assert!(
                poses[30].0 == poses[30].1 && !poses[30].2,
                "state {state}: over"
            );
            // Heavy: the heavy clip, where the set has it (its chest thrown back); else the
            // light one.
            let thrown = flinched(state, &heavy, true, false);
            assert!(most(&thrown, CHEST) > 10.0, "state {state}: heavy");
            assert!(
                thrown != flinched(state, &heavy, false, false),
                "state {state}"
            );
            assert!(
                flinched(state, &light, true, false) == poses,
                "state {state}: no heavy clip, the light one"
            );
        }
        // None of it on the ground, in the stagger (whose row lays the made-up flinch), or
        // on a thing.
        for (state, rigid) in [
            (anim::DOWN, false),
            (anim::DEAD, false),
            (anim::STAGGER, false),
            (anim::IDLE, true),
            (anim::STAGGER, true),
        ] {
            let poses = flinched(state, &light, false, rigid);
            assert!(
                poses.iter().all(|(a, b, _)| a == b),
                "state {state}, rigid {rigid}"
            );
        }
        // A hold first: the flinch begins when the hold is over.
        let motion = Motion {
            clips: Some(&light),
            ..Motion::NONE
        };
        let (mut a, mut c) = (Animator::new(anim::IDLE), Animator::new(anim::IDLE));
        a.hold(0.1);
        c.hold(0.1);
        a.flinch(Some(&light), false);
        for n in 0..20 {
            let pa = a.advance_motion(
                anim::IDLE,
                false,
                frame,
                Vec3::ZERO,
                0.0,
                29.0,
                0.0,
                &motion,
            );
            let pc = c.advance_motion(
                anim::IDLE,
                false,
                frame,
                Vec3::ZERO,
                0.0,
                29.0,
                0.0,
                &motion,
            );
            // Six whole frames of the 100 ms hold, and the told one: the same.
            if n <= 6 {
                assert_eq!(pa, pc, "frame {n} of the hold");
            } else if n >= 9 {
                assert_ne!(pa, pc, "frame {n}: flinching");
            }
        }
    }

    /// A knockdown's fall is a row of the set (`state = "down"`) whose clip ends lying, held
    /// at its last frame; the getting up is its `GET_UP` clip at `GET_UP_RATE`, played when
    /// the knockdown ends into the idle or the stride, cut by any other stance. A thing lies in
    /// its procedural pose and gets up by the fade.
    #[test]
    fn a_fall_ends_lying_and_the_getting_up_comes_when_the_knockdown_ends() {
        let set = flinch_set(false);
        let motion = Motion {
            clips: Some(&set),
            ..Motion::NONE
        };
        let frame = 1.0 / 60.0;
        let hips = 29.0;
        let run = |a: &mut Animator, state: u8, n: usize| {
            let mut p = Pose::REST;
            for _ in 0..n {
                p = a.advance_motion(state, false, frame, Vec3::ZERO, 0.0, hips, 0.0, &motion);
            }
            p
        };
        let mut a = Animator::new(anim::IDLE);
        run(&mut a, anim::IDLE, 10);
        let lying = run(&mut a, anim::DOWN, 180);
        assert!(
            lying.offset.z < -0.9 * hips,
            "on the ground: {}",
            lying.offset.z
        );
        assert_eq!(run(&mut a, anim::DOWN, 30), lying, "held at its last frame");
        // Up: half way through the 0.4 s (1.0 s of clip at 2.5 times) the hips are half way.
        let rising = run(&mut a, anim::IDLE, 12);
        assert!(
            (rising.offset.z + 0.93 * hips * 0.5).abs() < 0.12 * hips,
            "{}",
            rising.offset.z
        );
        let stood = run(&mut a, anim::IDLE, 60);
        let idle = run(&mut Animator::new(anim::IDLE), anim::IDLE, 70);
        assert!(stood.offset.z.abs() < 1.0, "standing: {}", stood.offset.z);
        assert!(stood.rot[UPPER_ARM_R].angle_between(idle.rot[UPPER_ARM_R]) < 0.05);
        // A blow begun as it rises cuts the rise: the wind-up's own pose comes in.
        let mut b = Animator::new(anim::IDLE);
        run(&mut b, anim::DOWN, 60);
        run(&mut b, anim::IDLE, 3);
        let cut = run(&mut b, anim::WINDUP, 30);
        let mut plain = Animator::new(anim::WINDUP);
        assert_eq!(cut, run(&mut plain, anim::WINDUP, 30));
        // A thing lies as it is made to and has no getting up.
        let thing = Motion {
            clips: Some(&set),
            rigid: true,
            ..Motion::NONE
        };
        let mut d = Animator::new(anim::DOWN);
        d.advance_motion(anim::DOWN, false, 0.5, Vec3::ZERO, 0.0, hips, 0.0, &thing);
        d.advance_motion(anim::IDLE, false, frame, Vec3::ZERO, 0.0, hips, 0.0, &thing);
        assert!(d.rising.is_none());
    }

    #[test]
    fn without_the_set_or_a_clip_for_the_stance_the_pose_is_the_procedural_one() {
        let set = made_up_set();
        let walked = Vec3::ZERO;
        for (state, held) in [
            (anim::GUARD, BLADE),
            (anim::WINDUP, STAFF),
            (anim::IDLE, hold::EMPTY),
        ] {
            let (mut plain, mut with) = (Animator::new(state), Animator::new(state));
            let motion = Motion {
                clips: Some(&set),
                hold: held,
                ..Motion::NONE
            };
            for _ in 0..20 {
                let a = plain.advance_posture(state, false, 0.016, walked, 5.0, 29.0, 0.0);
                let b = with.advance_motion(state, false, 0.016, walked, 5.0, 29.0, 0.0, &motion);
                assert_eq!(a, b, "state {state}");
            }
        }
        // And a client without the set draws every stance as before.
        let walked = Vec3::new(3.0, 0.0, 0.0);
        let (mut plain, mut none) = (Animator::new(anim::RUN), Animator::new(anim::RUN));
        let a = plain.advance_posture(anim::RUN, false, 0.016, walked, 0.0, 29.0, 0.0);
        let b = none.advance_motion(
            anim::RUN,
            false,
            0.016,
            walked,
            0.0,
            29.0,
            0.0,
            &Motion::NONE,
        );
        assert_eq!(a, b);
    }

    #[test]
    fn a_stride_follows_the_ground_covered_and_blends_by_the_speed() {
        let set = made_up_set();
        let motion = Motion {
            clips: Some(&set),
            ..Motion::NONE
        };
        let hips = 30.0;
        let thigh = |p: &Pose| p.rot[THIGH_L].angle_between(Quat::IDENTITY).to_degrees();
        // At the fast clip's speed the stride is the fast clip's: 6 hips' heights a loop,
        // so 45 units are a quarter of a loop, a quarter of its 360 degrees.
        let mut a = Animator::new(anim::RUN);
        let dt = 45.0 / 260.0 / 30.0;
        let mut p = Pose::REST;
        // (Thirty frames at that speed: the smoothed speed is there before the count begins.)
        for _ in 0..600 {
            a.advance_motion(
                anim::RUN,
                false,
                dt,
                Vec3::X * 260.0 * dt,
                0.0,
                hips,
                0.0,
                &motion,
            );
        }
        let from = a.phase;
        for _ in 0..30 {
            p = a.advance_motion(
                anim::RUN,
                false,
                dt,
                Vec3::X * 260.0 * dt,
                0.0,
                hips,
                0.0,
                &motion,
            );
        }
        let turned = (a.phase - from).rem_euclid(1.0);
        assert!(
            (turned - 0.25).abs() < 0.01,
            "a quarter of a loop: {turned}"
        );
        // (The made-up clip's thigh turns the short way round past the half turn.)
        let want = a.phase * 360.0;
        let want = if want > 180.0 { 360.0 - want } else { want };
        assert!((thigh(&p) - want).abs() < 2.0, "{} for {want}", thigh(&p));
        // Standing still in the stance, the legs stay where they are.
        let still = a.phase;
        a.advance_motion(anim::RUN, false, 0.016, Vec3::ZERO, 0.0, hips, 0.0, &motion);
        assert_eq!(a.phase, still);
        // Between the two rows' speeds the stride is between the two clips' strides.
        let mut b = Animator::new(anim::RUN);
        let dt = 0.01;
        for _ in 0..300 {
            b.advance_motion(
                anim::RUN,
                false,
                dt,
                Vec3::X * 160.0 * dt,
                0.0,
                hips,
                0.0,
                &motion,
            );
        }
        let from = b.phase;
        b.advance_motion(
            anim::RUN,
            false,
            dt,
            Vec3::X * 160.0 * dt,
            0.0,
            hips,
            0.0,
            &motion,
        );
        let stride = 160.0 * dt / (b.phase - from).rem_euclid(1.0);
        assert!(
            (stride - 4.0 * hips).abs() < 2.0,
            "a stride of {stride} units"
        );
    }

    /// A blow on another clip's legs: a clip that does not strike is played on through the
    /// wind-up, the swing and the recovery (it does not begin again at each), and one that
    /// strikes strikes with the ability.
    #[test]
    fn legs_of_another_clip_go_on_through_a_blow() {
        let act = Act {
            windup: 0.4,
            active: 0.2,
            recover: 0.4,
        };
        let turning = |looped: bool| {
            let mut data = Vec::new();
            for f in 0..60 {
                let mut rot = [Quat::IDENTITY; crate::clips::DRIVEN];
                rot[THIGH_R] = ry(f as f32);
                data.extend(crate::clips::pack_frame(&rot, Vec3::ZERO));
            }
            Clip::new("legs", 60, looped, 0.0, data)
        };
        let mut set = made_up_set();
        let clip = set.clips.len() as u16;
        set.clips.push(turning(true));
        let mut strikes = turning(false);
        (strikes.key, strikes.strike, strikes.rest) = ("strikes".into(), 30, 40);
        set.clips.push(strikes);
        // The thigh's angle, degrees, `t` seconds into the blow.
        let thigh = |legs: u16, t: f32| {
            let mut set = set.clone();
            set.plays.retain(|p| !anim::acts(p.state));
            for state in [anim::WINDUP, anim::SWING, anim::RECOVER] {
                set.plays.push(Play {
                    legs,
                    ..Play::plain(state, hold::ANY, 0, 0)
                });
            }
            let motion = Motion {
                clips: Some(&set),
                act: Some(act),
                ..Motion::NONE
            };
            let mut a = Animator::new(anim::IDLE);
            let mut pose = Pose::REST;
            for i in 0..(t * 100.0).round() as usize {
                let state = match i {
                    0..40 => anim::WINDUP,
                    40..60 => anim::SWING,
                    _ => anim::RECOVER,
                };
                pose = a.advance_motion(state, false, 0.01, Vec3::ZERO, 0.0, 30.0, 0.0, &motion);
            }
            pose.rot[THIGH_R].angle_between(Quat::IDENTITY).to_degrees()
        };
        // (Where the fades between the parts are over.)
        for t in [0.3, 0.38, 0.95] {
            let of = thigh(clip, t);
            assert!((of - t * 60.0).abs() < 1.5, "{t}: {of}");
        }
        let lands = thigh(clip + 1, 0.4);
        assert!((lands - 30.0).abs() < 1.5, "{lands}");
    }

    /// A row may take its legs from another clip, be laid over the procedural pose, and a
    /// body that covers ground in a stance of the arms strides under it.
    #[test]
    fn legs_of_another_clip_a_clip_laid_over_and_the_stride_under_a_blow() {
        let set = made_up_set();
        let hips = 30.0;
        let settle = |state: u8, held: u8, moved: f32| {
            let motion = Motion {
                clips: Some(&set),
                hold: held,
                ..Motion::NONE
            };
            let mut a = Animator::new(state);
            let mut p = Pose::REST;
            for _ in 0..40 {
                p = a.advance_motion(state, false, 0.01, Vec3::X * moved, 0.0, hips, 0.0, &motion);
            }
            (p, a)
        };
        // The staff's guard: the blow's arm (raised to its strike mark, frame ten, and
        // drifting on from there), on the slow stride's legs, which turn on with the time.
        let (guard, _) = settle(anim::GUARD, STAFF, 0.0);
        assert!(
            (10.0..12.0).contains(&blow_frame(&guard)),
            "{}",
            blow_frame(&guard)
        );
        let thigh = guard.rot[THIGH_L]
            .angle_between(Quat::IDENTITY)
            .to_degrees();
        assert!(
            (thigh - 0.4 * 30.0 * 12.0).abs() < 1.0,
            "the legs clip's thigh: {thigh}"
        );
        // The flinch over the stagger: the procedural stagger's own pose everywhere but in
        // the head, which has the clip's forty degrees more.
        let (staggered, a) = settle(anim::STAGGER, hold::EMPTY, 0.0);
        let plain = stance(&AnimInput {
            state: anim::STAGGER,
            t: a.t,
            hips_z: hips,
            ..AnimInput::default()
        });
        assert!(staggered.rot[SPINE].angle_between(plain.rot[SPINE]) < 1e-3);
        let more = staggered.rot[HEAD]
            .angle_between(plain.rot[HEAD])
            .to_degrees();
        assert!((more - 40.0).abs() < 0.5, "{more}");
        // A wind-up standing still keeps the clip's (still) legs; at a run the left thigh
        // is the fast stride's, and the arm is still the blow's.
        let (still, _) = settle(anim::WINDUP, BLADE, 0.0);
        assert!(still.rot[THIGH_L].angle_between(Quat::IDENTITY) < 1e-3);
        let (running, a) = settle(anim::WINDUP, BLADE, 2.6);
        let want = a.phase * 360.0;
        let want = if want > 180.0 { 360.0 - want } else { want };
        let thigh = running.rot[THIGH_L]
            .angle_between(Quat::IDENTITY)
            .to_degrees();
        assert!(
            (thigh - want).abs() < 3.0,
            "the stride's thigh {thigh} for {want}"
        );
        assert!((blow_frame(&running) - blow_frame(&still)).abs() < 0.2);
        // A thing stands as it was made, whatever its stance, and reels when it is hit.
        let thing = Motion {
            clips: Some(&set),
            rigid: true,
            ..Motion::NONE
        };
        for state in [anim::IDLE, anim::RUN, anim::WINDUP, anim::GUARD] {
            let mut a = Animator::new(state);
            let p = a.advance_motion(state, false, 0.3, Vec3::X * 30.0, 20.0, hips, 0.0, &thing);
            assert_eq!(p, Pose::REST, "state {state}");
        }
        let mut a = Animator::new(anim::STAGGER);
        let reel = a.advance_motion(
            anim::STAGGER,
            false,
            0.2,
            Vec3::ZERO,
            0.0,
            hips,
            0.0,
            &thing,
        );
        assert_ne!(reel, Pose::REST);
        // A hold whose idle is carried keeps that idle's arms over the stride (0.4 s into
        // the made-up clip: frame twelve); another hold's arms are the stride's own.
        let (carried, _) = settle(anim::RUN, STAFF, 2.6);
        assert!(
            (blow_frame(&carried) - 12.0).abs() < 0.3,
            "{}",
            blow_frame(&carried)
        );
        assert!(
            carried.rot[THIGH_L]
                .angle_between(Quat::IDENTITY)
                .to_degrees()
                > 3.0
        );
        let (plain, _) = settle(anim::RUN, BLADE, 2.6);
        assert!(blow_frame(&plain).abs() < 0.1);
    }

    #[test]
    fn weight_is_in_the_gait() {
        // A heavy body takes longer strides than a light one over the same ground...
        let (mut cloth, mut plate) = (Animator::new(anim::RUN), Animator::new(anim::RUN));
        let step = Vec3::new(40.0, 0.0, 0.0);
        cloth.advance(anim::RUN, 0.125, step, 0.0, 29.0, 0.0);
        plate.advance(anim::RUN, 0.125, step, 0.0, 29.0, 1.0);
        assert!(
            plate.cycle < cloth.cycle * 0.85,
            "{} vs {}",
            plate.cycle,
            cloth.cycle
        );
        // ...and swings its arms less at the same point of the cycle.
        let swing = |weight: f32| {
            let p = pose(&AnimInput {
                state: anim::RUN,
                t: 1.0,
                cycle: std::f32::consts::FRAC_PI_2,
                speed: FULL_SPEED,
                pitch: 0.0,
                hips_z: 29.0,
                weight,
                crouched: false,
            });
            let hang = pose(&AnimInput {
                state: anim::RUN,
                t: 1.0,
                cycle: 0.0,
                speed: FULL_SPEED,
                pitch: 0.0,
                hips_z: 29.0,
                weight,
                crouched: false,
            });
            p.rot[UPPER_ARM_L].angle_between(hang.rot[UPPER_ARM_L])
        };
        assert!(swing(1.0) < swing(0.0) * 0.7);
    }
    /// RA2 (review of PR 224), finding G1. MODELS.md 9.1 and FEEL.md 9 say the getting up is
    /// played "when a knockdown ends into the idle or the stride, and cut by any other
    /// stance" (SOLDIER-KIT.md 2.4: "cut by any new stance but idle and run"). A body that
    /// is let go and strikes on its first free tick goes from DOWN straight to WINDUP: its
    /// wind-up and its swing must be drawn (nobody's picture may hide a wind-up).
    #[test]
    fn a_blow_begun_as_the_knockdown_ends_is_drawn() {
        let set = flinch_set(false);
        let motion = Motion {
            clips: Some(&set),
            hold: BLADE,
            act: Some(Act {
                windup: 0.15,
                active: 0.05,
                recover: 0.3,
            }),
            ..Motion::NONE
        };
        let frame = 1.0 / 60.0;
        let hips = 29.0;
        let step = |a: &mut Animator, state: u8| {
            a.advance_motion(state, false, frame, Vec3::ZERO, 0.0, hips, 0.0, &motion)
        };
        // The sword's ticks at 60 frames a second: 9 frames of wind-up, 3 of swing.
        let blow = |a: &mut Animator| {
            let mut drawn = Vec::new();
            for _ in 0..9 {
                let p = step(a, anim::WINDUP);
                drawn.push((anim::WINDUP, blow_frame(&p), p.offset.z));
            }
            for _ in 0..3 {
                let p = step(a, anim::SWING);
                drawn.push((anim::SWING, blow_frame(&p), p.offset.z));
            }
            for _ in 0..18 {
                let p = step(a, anim::RECOVER);
                drawn.push((anim::RECOVER, blow_frame(&p), p.offset.z));
            }
            drawn
        };
        let mut stood = Animator::new(anim::IDLE);
        for _ in 0..10 {
            step(&mut stood, anim::IDLE);
        }
        let plain = blow(&mut stood);
        let mut down = Animator::new(anim::IDLE);
        for _ in 0..10 {
            step(&mut down, anim::IDLE);
        }
        for _ in 0..120 {
            step(&mut down, anim::DOWN);
        }
        let risen = blow(&mut down);
        for (n, (a, b)) in plain.iter().zip(&risen).enumerate() {
            println!(
                "ra2 G1: frame {n:2} stance {}: the arm at clip frame {:5.2} standing, {:5.2} \
                 after a knockdown; hips {:6.2} and {:6.2}",
                a.0, a.1, b.1, a.2, b.2
            );
        }
        // The last frame of the wind-up and the frames of the swing: the arm is where the
        // blow has it (the made-up blow's strike mark is its frame 10), and the body stands.
        let (windup_end, swing_end) = (risen[8], risen[11]);
        assert!(
            windup_end.1 > 5.0 && swing_end.1 > 10.0 && swing_end.2 > -0.2 * hips,
            "a blow begun on the tick the knockdown ends is not drawn: at the wind-up's last \
             frame the arm is at clip frame {:.2} (standing: {:.2}), at the swing's last at \
             {:.2} (standing: {:.2}), the hips {:.1} under standing",
            windup_end.1,
            plain[8].1,
            swing_end.1,
            plain[11].1,
            -swing_end.2
        );
    }

    /// RA2, note G4. FEEL.md 3.6: "the animator is advanced by nothing" while a hold lasts.
    /// A stride drawn without a clip (a client without the bundle's set) is not held: on a
    /// wholly held frame the frame's speed is 0, and the procedural run takes its size
    /// from the frame's speed.
    #[test]
    fn a_held_stride_without_a_clip_stands_still() {
        let frame = 1.0 / 60.0;
        let moved = Vec3::new(300.0 * frame, 0.0, 0.0);
        let mut a = Animator::new(anim::RUN);
        let step = |a: &mut Animator| {
            a.advance_motion(
                anim::RUN,
                false,
                frame,
                moved,
                0.0,
                29.0,
                0.0,
                &Motion::NONE,
            )
        };
        for _ in 0..20 {
            step(&mut a);
        }
        a.hold(0.0625);
        let shown = step(&mut a);
        let held: Vec<Pose> = (0..3).map(|_| step(&mut a)).collect();
        for (n, p) in held.iter().enumerate() {
            println!(
                "ra2 G4: held frame {n}: the left thigh {:.1} degrees and the chest {:.1} \
                 degrees from the pose the hold found",
                p.rot[THIGH_L]
                    .angle_between(shown.rot[THIGH_L])
                    .to_degrees(),
                p.rot[CHEST].angle_between(shown.rot[CHEST]).to_degrees()
            );
        }
        assert!(
            held.iter().all(|p| *p == shown),
            "a held stride drawn without a clip moves"
        );
    }

    /// RA2, finding G2 (a measurement, no assertion): what a hold takes of a struck body's
    /// own wind-up. The hold stops the stance's clock (`self.t`), and a wind-up's clip is
    /// read at `t / windup` of its way to the strike mark: what the hold took is cut off the
    /// wind-up's end by the swing's tick. A body in a wind-up of `windup` seconds, struck by
    /// `strikers` bodies each landing `rate` blows a second at moments of their own, each
    /// blow holding `hold` seconds (`Hold`: the longer of two, not their sum): how far the
    /// drawn wind-up got when its swing began, against the strike mark (clip frame 10).
    #[test]
    fn what_holds_take_of_a_struck_body_s_wind_up() {
        let set = made_up_set();
        let frame = 1.0 / 60.0;
        for (name, windup) in [
            ("the sword's 156 ms", 0.15625),
            ("Mighty Strike's 359 ms", 0.359375),
            ("the drill's 703 ms", 0.703125),
        ] {
            let motion = Motion {
                clips: Some(&set),
                hold: BLADE,
                act: Some(Act {
                    windup,
                    active: 0.0625,
                    recover: 0.3,
                }),
                ..Motion::NONE
            };
            for (strikers, rate, hold) in [
                (1usize, 2.0f32, 0.03125f32),
                (1, 1.1, 0.0625),
                (4, 2.0, 0.03125),
                (4, 1.1, 0.0625),
                (15, 2.0, 0.03125),
                (15, 1.1, 0.0625),
            ] {
                // Deterministic moments: striker k lands at (k / strikers + n) / rate, the
                // wind-up beginning at 64 phases of that round.
                let (mut least, mut sum) = (f32::MAX, 0.0f32);
                let phases = 64;
                for ph in 0..phases {
                    let start = ph as f32 / phases as f32 / rate;
                    let mut a = Animator::new(anim::IDLE);
                    let mut last = Pose::REST;
                    let frames = (windup / frame).round() as usize;
                    for f in 0..frames {
                        let (t0, t1) = (start + f as f32 * frame, start + (f + 1) as f32 * frame);
                        for k in 0..strikers {
                            let phase = k as f32 / strikers as f32 / rate;
                            let n0 = ((t0 - phase) * rate).ceil();
                            if (n0 / rate + phase) < t1 {
                                a.hold(hold);
                            }
                        }
                        last = a.advance_motion(
                            anim::WINDUP,
                            false,
                            frame,
                            Vec3::ZERO,
                            0.0,
                            29.0,
                            0.0,
                            &motion,
                        );
                    }
                    let got = blow_frame(&last) / 10.0;
                    least = least.min(got);
                    sum += got;
                }
                println!(
                    "ra2 G2: {name}, {strikers:2} striker(s) at {rate:.1} blows/s holding \
                     {:.1} ms: the drawn wind-up reaches {:.0}% of its way on average, {:.0}% \
                     at worst",
                    hold * 1000.0,
                    100.0 * sum / phases as f32,
                    100.0 * least
                );
            }
        }
    }
}
