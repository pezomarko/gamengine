//! The shared animation set (MODELS.md 9): a function from the snapshot's `anim` state and time
//! to a pose, the same for every model and every mannequin. The contract is that it is
//! shared, so nobody's avatar can hide a windup. A stance is drawn from an authored clip of
//! the bundle's set when there is one for it ([`crate::clips`], MODELS.md 9.1), timed by the
//! server's ticks ([`Act`]); every stance has a procedural pose here as well, which is what
//! a client without the set, and a stance without a clip, draws.

use glam::{Quat, Vec3};
use gm_core::sim::anim;

use crate::clips::{Clip, ClipSet, hold};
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
/// Distance covered by one full run cycle (two steps).
pub const RUN_CYCLE_UNITS: f32 = 160.0;
/// The speed at which the run cycle is at full amplitude.
pub const FULL_SPEED: f32 = 300.0;
/// Time a body takes to fall when it dies.
const FALL_SECS: f32 = 0.45;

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
        anim::SIT => {
            // On the ground, knees up, hands on them: resting, and plainly not fighting
            // (SKILLS.md 2).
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

/// Whether the row a stance plays lays its clip over the procedural pose (`play::OVER`:
/// the stagger's flinch), by the hand `Animator::played` reads it with.
fn own_over(set: &ClipSet, i: &AnimInput, motion: &Motion<'_>) -> bool {
    let shielded = matches!(i.state, anim::GUARD | anim::PARRY) && motion.off != hold::EMPTY;
    let held = if shielded { motion.off } else { motion.hold };
    let windup = motion.act.map(|a| a.windup);
    set.play(i.state, held, motion.ability, motion.look, windup)
        .is_some_and(|p| p.flags & crate::clips::play::OVER != 0)
}

/// The clip a body's swing plays (the swing's row for its hold, ability and look).
fn swing_clip<'a>(motion: &Motion<'a>) -> Option<&'a Clip> {
    let set = motion.clips.filter(|_| !motion.rigid)?;
    let windup = motion.act.map(|a| a.windup);
    set.play(
        anim::SWING,
        motion.hold,
        motion.ability,
        motion.look,
        windup,
    )
    .and_then(|p| set.clip_of(p))
}

/// Where a body's blow bites (FEEL.md 3.6, MODELS.md 9.1): the share of the blow's active
/// part, 0 (its strike) to 1, at which the clip its swing plays has its `contact` mark, the
/// blade passing the reach. 0 without the set, a clip for the swing or the mark: such a
/// blow holds its striker at its strike.
pub fn contact_share(motion: &Motion<'_>) -> f32 {
    swing_clip(motion)
        .and_then(Clip::contact_share)
        .unwrap_or(0.0)
}

/// How far into its swing a body's blow bites, in the swing's own seconds (FEEL.md 3.6):
/// `contact_share` of the ability's active seconds, as the swing stretches its part of the
/// clip over them; of the clip's own active part when the times are not known. 0, the
/// swing's first frame, without a clip or the mark.
pub fn bite_secs(motion: &Motion<'_>) -> f32 {
    let Some(clip) = swing_clip(motion) else {
        return 0.0;
    };
    let share = clip.contact_share().unwrap_or(0.0);
    match motion.act {
        Some(a) => share * a.active,
        None => {
            let s = clip.mark(clip.strike).unwrap_or(0.0);
            share * (clip.mark(clip.rest).unwrap_or(clip.seconds()) - s)
        }
    }
}

/// Ground speeds (units a second) between which the stride takes over the legs of a
/// stance: none of it under the first, all of it over the second.
const STRIDE_UNDER: (f32, f32) = (40.0, 100.0);

/// The hips, the legs and the body's offset of `lower` under the spine, the arms and the
/// head of `upper`. The upper body keeps the lean and the turn it has in `upper` (its
/// hips' with its spine's), whichever way the hips under it now stand: a guard authored
/// in a crouch keeps its bladed chest on legs that stand, and a blow leans into its cut
/// over legs that run.
fn splice(upper: &Pose, lower: &Pose) -> Pose {
    let mut p = *lower;
    p.rot[SPINE..=HAND_R].copy_from_slice(&upper.rot[SPINE..=HAND_R]);
    p.rot[SPINE] = (lower.rot[HIPS].inverse() * upper.rot[HIPS] * upper.rot[SPINE]).normalize();
    p
}

/// Ground speeds (units a second) between which a stride is blended from two clips; a
/// speed read from one frame's travel is smoothed over this long before it picks them.
const SPEED_SMOOTH_SECS: f32 = 0.15;
/// A guard is held by drifting through the clip's held part at this share of its speed.
const HOLD_RATE: f32 = 0.5;
/// A recovery is played no faster than this against the clip's own speed: a short
/// recovery is cut off by the next stance's fade, not sped into a snap.
const RECOVER_MOST: f32 = 2.0;

/// Where in a clip a stance is, `t` seconds after it began: the wind-up, the active part
/// and the recovery stretched to the ability's own times when they are known.
fn clip_seconds(clip: &Clip, state: u8, t: f32, act: Option<Act>) -> f32 {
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
        _ => t.min(end),
    }
}

/// The clip a stance's row plays on after it (`Next`), begun on the frame the stance ended
/// in, `dt` after the frame before (MODELS.md 9.1): the row's own clip from where the stance
/// would have had it now, at its own speed from there; another clip from its start. None when
/// the stance ended before its clip's strike (a cast the zone stopped in its wind-up, struck
/// or refused: what never left shows no follow-through), or with nothing of the clip left.
fn played_after(set: &ClipSet, n: Next, dt: f32) -> Option<After> {
    let own = set.clips.get(n.clip as usize)?;
    let after = set.clips.get(n.after as usize)?;
    let at = clip_seconds(own, n.state, n.t + dt, n.act);
    if own.mark(own.strike).is_some_and(|s| at + 1e-5 < s) {
        return None;
    }
    let t = if n.after == n.clip { at } else { 0.0 };
    (t < after.seconds()).then_some(After {
        clip: Beside {
            clip: n.after,
            t,
            fresh: true,
        },
        from: t,
    })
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

    /// Hold for `secs` from the end of the frame being drawn, whose share of the hold was
    /// eaten already (a striker's bite, told as its frame is posed).
    fn begin(&mut self, secs: f32, stance: u8) {
        self.left = self.left.max(secs);
        self.stance = stance;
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

/// A clip played on past its stance (a row's `after`, MODELS.md 9.1) is laid on whole for
/// this share of what is left of it when the stance ends, then eased out into the stance's
/// own pose over the rest.
const AFTER_WHOLE: f32 = 0.6;

/// What a stance's row would play on after it (`Play::after`), as the frame before drew it:
/// the clip to play, the row's own clip and the stance's place in it, to go on from.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Next {
    after: u16,
    clip: u16,
    state: u8,
    t: f32,
    act: Option<Act>,
}

/// A clip played on past its stance: the clip, how far into it, and where it began.
#[derive(Clone, Copy, Debug, PartialEq)]
struct After {
    clip: Beside,
    from: f32,
}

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
    cycle: f32,
    from: Pose,
    fade: f32,
    /// Seconds the fade into the present state takes (`fade_secs`).
    fade_over: f32,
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
    /// A striker's hold waiting for its swing to bite (`bite`): its seconds.
    bite: Option<f32>,
    /// The flinch laid over the stance (FEEL.md 3.6), while it lasts.
    flinch: Option<Beside>,
    /// The getting up from a knockdown, played in place of the idle or the stride it ended
    /// in, while it lasts.
    rising: Option<Beside>,
    /// What the present stance's row plays on after it (the frame before's), and the clip
    /// played on past the stance before, while it lasts.
    next: Option<Next>,
    after: Option<After>,
}

impl Default for Animator {
    fn default() -> Self {
        Animator::new(anim::IDLE)
    }
}

impl Animator {
    pub fn new(state: u8) -> Animator {
        Animator {
            state,
            crouched: false,
            t: 0.0,
            cycle: 0.0,
            from: Pose::REST,
            // No fade on first sight: an entity appears in its pose.
            fade: 1.0,
            fade_over: fade_secs(state),
            current: Pose::REST,
            phase: 0.0,
            speed: 0.0,
            drawn_speed: 0.0,
            hold: Hold::default(),
            bite: None,
            flinch: None,
            rising: None,
            next: None,
            after: None,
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

    /// A striker's hold (FEEL.md 3.6): hold the pose for `secs` once its swing bites, from
    /// the end of the first frame drawn in the swing whose clock has reached its clip's
    /// `contact` (`bite_secs`: the swing's first frame without the mark), so that the pose
    /// held is the blade at the reach. Let go unbitten when the body is drawn in another
    /// stance than its wind-up and its swing: a hold never reaches into a recovery.
    pub fn bite(&mut self, secs: f32) {
        if secs.is_finite() && secs > 0.0 {
            self.bite = Some(self.bite.map_or(secs, |b| b.max(secs)));
        }
    }

    /// Whether a striker's hold waits for its swing to bite.
    pub fn biting(&self) -> bool {
        self.bite.is_some()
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
    fn played(
        &self,
        set: &ClipSet,
        i: &AnimInput,
        motion: &Motion<'_>,
    ) -> Option<(Pose, bool, crate::clips::Play)> {
        // A guard and a parry are the left hand's when it holds something: a row for its
        // hold, else the procedural shield arm.
        let shielded = matches!(i.state, anim::GUARD | anim::PARRY) && motion.off != hold::EMPTY;
        let held = if shielded { motion.off } else { motion.hold };
        let windup = motion.act.map(|a| a.windup);
        let play = set.play(i.state, held, motion.ability, motion.look, windup)?;
        if shielded && play.hold != held && play.ability == crate::clips::NONE {
            return None;
        }
        let clip = set.clip_of(play)?;
        let mut p = clip.sample(clip_seconds(clip, i.state, i.t, motion.act), i.hips_z);
        if let Some(legs) = set.clips.get(play.legs as usize) {
            p = splice(&p, &legs.sample(i.t, i.hips_z));
        }
        if play.flags & crate::clips::play::OVER == 0 {
            return Some((p, true, *play));
        }
        // Laid over: what the clip has moved since its first frame, on the stance's own
        // procedural pose.
        let first = clip.sample(0.0, i.hips_z);
        let mut over = stance(i);
        for b in 0..crate::clips::DRIVEN {
            over.rot[b] = (over.rot[b] * (first.rot[b].inverse() * p.rot[b])).normalize();
        }
        over.offset += p.offset - first.offset;
        Some((over, false, *play))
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
        self.next = None;
        let strides = i.state == anim::RUN || (walks_under(i.state) && self.speed > STRIDE_UNDER.0);
        let stride = match set {
            Some(set) if strides => self.stride(set, motion.hold, distance, i.hips_z),
            _ => None,
        };
        let (mut p, mut clipped) = match (i.state, stride) {
            (anim::RUN, Some(stride)) => (stride, true),
            (_, stride) => {
                let played = set.and_then(|set| self.played(set, i, motion));
                // What the row plays on after its stance, should it end now (MODELS.md 9.1).
                self.next = played
                    .filter(|(_, _, row)| row.after != crate::clips::NONE)
                    .map(|(_, _, row)| Next {
                        after: row.after,
                        clip: row.clip,
                        state: i.state,
                        t: i.t,
                        act: motion.act,
                    });
                let (base, clipped) = played
                    .map(|(p, clipped, _)| (p, clipped))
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
        // head off the crouched hitbox.
        if i.crouched && i.state != anim::COMMAND && std::mem::take(&mut clipped) {
            p.offset = Vec3::ZERO;
            p.rot[HIPS] = Quat::IDENTITY;
        }
        finish(&mut p, i);
        p
    }

    /// The clip played on past the stance before (a row's `after`, MODELS.md 9.1) over the
    /// stance's own pose `own` while it lasts: whole for `AFTER_WHOLE` of what was left of it,
    /// then eased out into `own` over the rest; on the stride's legs while the body covers
    /// ground, as a cast is; the crouch and the look over it as over any clip. Over with its
    /// clip, the pose the stance's own.
    fn played_on(&mut self, i: &AnimInput, motion: &Motion<'_>, own: Pose) -> Pose {
        let Some(a) = self.after else {
            return own;
        };
        let clip = motion
            .clips
            .and_then(|set| set.clips.get(a.clip.clip as usize));
        let Some(clip) = clip.filter(|c| a.clip.t < c.seconds() && !motion.rigid) else {
            self.after = None;
            return own;
        };
        let mut p = clip.sample(a.clip.t, i.hips_z);
        if i.crouched {
            p.offset = Vec3::ZERO;
            p.rot[HIPS] = Quat::IDENTITY;
        }
        finish(&mut p, i);
        if i.state == anim::RUN {
            let (from, to) = STRIDE_UNDER;
            let w = ((self.speed - from) / (to - from)).clamp(0.0, 1.0);
            p = p.blend(&splice(&p, &own), w);
        }
        let u = (a.clip.t - a.from) / (clip.seconds() - a.from).max(1e-3);
        let out = if u < AFTER_WHOLE {
            0.0
        } else {
            ease((u - AFTER_WHOLE) / (1.0 - AFTER_WHOLE))
        };
        p.blend(&own, out)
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
            // A stance whose row names a clip to play after it, ended into the idle or the
            // stride, plays that clip on (MODELS.md 9.1); any other stance cuts it.
            let next = self.next.take().filter(|_| !motion.rigid);
            self.after = match (motion.clips, next) {
                (Some(set), Some(n)) if matches!(state, anim::IDLE | anim::RUN) => {
                    played_after(set, n, dt.clamp(0.0, 0.25))
                }
                _ if matches!(state, anim::IDLE | anim::RUN) => self.after,
                _ => None,
            };
            self.from = self.current;
            self.fade = 0.0;
            self.fade_over = fade_secs(state);
            self.t = 0.0;
            self.state = state;
            self.crouched = crouched;
        } else if crouched != self.crouched {
            self.from = self.current;
            self.fade = 0.0;
            self.fade_over = FADE_SECS;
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
        // A striker's hold waits for its swing to bite (FEEL.md 3.6): told at the end of the
        // first frame whose clock has reached the clip's contact.
        match (self.bite, state) {
            (Some(secs), anim::SWING) if self.t + 1e-5 >= bite_secs(motion) => {
                self.hold.begin(secs, state);
                self.bite = None;
            }
            (Some(_), anim::WINDUP | anim::SWING) => {}
            (Some(_), _) => self.bite = None,
            (None, _) => {}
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
        if let Some(a) = self.after.as_mut() {
            let mut clip = Some(a.clip);
            Beside::run(&mut clip, dt);
            a.clip = clip.unwrap_or(a.clip);
        }
        target = self.played_on(&input, motion, target);
        Beside::run(&mut self.rising, dt);
        if let Some(rise) = self.risen(&input, motion) {
            target = rise;
        }
        Beside::run(&mut self.flinch, dt);
        self.lay_flinch(&mut target, &input, motion);
        self.current = if self.fade >= 1.0 {
            target
        } else {
            self.from.blend(&target, ease(self.fade))
        };
        self.current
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
        blow.contact = 14;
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
            // The contact (frame 14) is four tenths into the active part, so it is drawn four
            // tenths into the active ticks, whatever their length.
            let share = contact_share(&motion);
            assert!((share - 0.4).abs() < 1e-6, "{share}");
            let bite = clip_seconds(clip, anim::SWING, share * act.active, Some(act));
            assert!((bite * 30.0 - 14.0).abs() < 1e-3, "{}", bite * 30.0);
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
        // A swing without a clip, a clip without the mark, a thing: the strike.
        let mut unmarked = set.clone();
        unmarked.clips[0].contact = crate::clips::NO_MARK;
        for motion in [
            Motion::NONE,
            Motion {
                clips: Some(&unmarked),
                hold: BLADE,
                ..Motion::NONE
            },
            Motion {
                clips: Some(&set),
                hold: STAFF,
                ..Motion::NONE
            },
            Motion {
                clips: Some(&set),
                hold: BLADE,
                rigid: true,
                ..Motion::NONE
            },
        ] {
            assert_eq!(contact_share(&motion), 0.0);
        }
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

    /// FEEL.md 3.6: a striker's hold waits for its swing to bite. Told in the wind-up, it is
    /// told at the end of the first frame whose swing has reached the clip's contact (four
    /// tenths into the made-up blow's active part: 0.1 s of a 0.25 s swing) and the pose held
    /// is the blade at the contact; told past it, at the end of that frame; a swing that ends
    /// first holds nothing; without the mark, from the swing's first frame.
    #[test]
    fn a_striker_is_held_where_its_blow_bites() {
        let set = made_up_set();
        let mut unmarked = set.clone();
        unmarked.clips[0].contact = crate::clips::NO_MARK;
        let act = Act {
            windup: 0.1,
            active: 0.25,
            recover: 0.3,
        };
        let frame = 1.0 / 60.0;
        let swung = |set: &ClipSet, told_at: usize, swing: usize| {
            let motion = Motion {
                clips: Some(set),
                hold: BLADE,
                act: Some(act),
                ..Motion::NONE
            };
            assert!((bite_secs(&motion) - if set == &unmarked { 0.0 } else { 0.1 }).abs() < 1e-6);
            let mut a = Animator::new(anim::WINDUP);
            let mut poses = Vec::new();
            for n in 0..40 {
                let state = match n {
                    n if n < 6 => anim::WINDUP,
                    n if n < 6 + swing => anim::SWING,
                    _ => anim::RECOVER,
                };
                if n == told_at {
                    a.bite(0.05);
                }
                let p = a.advance_motion(state, false, frame, Vec3::ZERO, 0.0, 29.0, 0.0, &motion);
                poses.push((p, a.held()));
            }
            poses
        };
        let first_held = |poses: &[(Pose, bool)]| poses.iter().position(|(_, h)| *h);
        // Told in the wind-up: the sixth frame of the swing reaches 0.1 s (frame 11 of the
        // run); it is drawn at the contact, and the three whole frames after it stand.
        let poses = swung(&set, 3, 15);
        let bit = first_held(&poses).expect("bitten");
        assert_eq!(bit, 11);
        assert!(
            (blow_frame(&poses[bit].0) - 14.0).abs() < 0.05,
            "{}",
            blow_frame(&poses[bit].0)
        );
        for j in 1..=2 {
            assert_eq!(poses[bit + j].0, poses[bit].0, "held frame {j}");
        }
        assert_ne!(poses[bit + 4].0, poses[bit].0, "moves after it");
        // Told past the contact (the ninth frame of the swing): held from that frame's end.
        assert_eq!(first_held(&swung(&set, 14, 15)), Some(14));
        // A swing of three frames ends before it bites: nothing is held, in the recovery
        // either.
        assert_eq!(first_held(&swung(&set, 3, 3)), None);
        // Without the mark it bites on the swing's first frame.
        assert_eq!(first_held(&swung(&unmarked, 3, 15)), Some(6));
    }

    /// MODELS.md 9.1: a row's `after` plays its clip on once past its stance. An ability of one
    /// tick shows its gesture after the tick; a cast's release has its follow-through at the
    /// clip's own speed; either is whole for `AFTER_WHOLE` of what is left and ends on the
    /// stance's own pose. A stance but the idle and the stride cuts it, a cast ended before its
    /// strike has none, and the timeline is the same frame for frame with it and without it.
    #[test]
    fn a_clip_is_played_on_after_its_stance() {
        use crate::clips::{DRIVEN, NONE, Play, pack_frame};
        let mut set = made_up_set();
        // A gesture of fifteen frames, no marks: the head nods four degrees a frame.
        let mut data = Vec::new();
        for f in 0..16 {
            let mut rot = [Quat::IDENTITY; DRIVEN];
            rot[HEAD] = ry(f as f32 * 4.0);
            data.extend_from_slice(&pack_frame(&rot, Vec3::ZERO));
        }
        set.clips.push(Clip::new("gesture", 30, false, 0.0, data));
        set.abilities = vec!["quick".into()];
        // A cast plays the blow (its strike at frame 10) and goes on after it; the quick
        // ability plays the gesture, and goes on after it too.
        set.plays.push(Play {
            after: 0,
            ..Play::plain(anim::CAST, hold::ANY, 0, 0)
        });
        set.plays.push(Play {
            after: 4,
            ability: 0,
            ..Play::plain(anim::CAST, hold::ANY, 4, 0)
        });
        let mut plain = set.clone();
        for p in &mut plain.plays {
            p.after = NONE;
        }
        let frame = 1.0 / 60.0;
        // Each frame's pose, stance and stance's clock, for stances held so many frames each.
        let run = |set: &ClipSet, ability: Option<&str>, act: Act, script: &[(u8, usize)]| {
            let motion = Motion {
                clips: Some(set),
                act: Some(act),
                ability,
                ..Motion::NONE
            };
            let mut a = Animator::new(anim::IDLE);
            let mut out = Vec::new();
            for &(state, n) in script {
                for _ in 0..n {
                    let moved = if state == anim::RUN {
                        Vec3::X * 3.0
                    } else {
                        Vec3::ZERO
                    };
                    let p = a.advance_motion(state, false, frame, moved, 0.0, 29.0, 0.0, &motion);
                    out.push((p, a.state(), a.t));
                }
            }
            out
        };
        let nod = |p: &Pose| p.rot[HEAD].angle_between(Quat::IDENTITY).to_degrees() / 4.0;
        let tick = Act {
            windup: 0.0,
            active: 0.0,
            recover: 0.0,
        };
        // Quickening's one tick (50 ms, three frames), then the idle: the gesture goes on from
        // where its three frames left it, a sixtieth of a second a frame, whole (once the
        // idle's fade in is over) to 60% of what was left and over by its end; without the
        // row's `after`, nothing is seen.
        let script = [(anim::IDLE, 10), (anim::CAST, 3), (anim::IDLE, 40)];
        let with = run(&set, Some("quick"), tick, &script);
        let without = run(&plain, Some("quick"), tick, &script);
        for k in 8..14 {
            let f = 13 + k;
            let want = (4.0 + k as f32) * 0.5;
            assert!(
                (nod(&with[f].0) - want).abs() < 0.05,
                "idle frame {k}: the gesture at {} for {want}",
                nod(&with[f].0)
            );
        }
        assert!(nod(&without[20].0) < 0.05, "{}", nod(&without[20].0));
        assert_eq!(with[52].0, without[52].0, "over: the idle again");
        // A cast of 0.1 s, then the idle: the follow-through goes on from the strike.
        let cast = Act {
            windup: 0.1,
            active: 0.0,
            recover: 0.0,
        };
        let script = [(anim::IDLE, 10), (anim::CAST, 6), (anim::IDLE, 80)];
        let with = run(&set, None, cast, &script);
        let without = run(&plain, None, cast, &script);
        let f = 16 + 20;
        assert!(
            (blow_frame(&with[f].0) - (10.0 + 21.0 * 0.5)).abs() < 0.1,
            "{}",
            blow_frame(&with[f].0)
        );
        // (Without it the idle's own pose, its arm hanging.)
        let idle = pose(&AnimInput {
            state: anim::IDLE,
            t: without[f].2,
            hips_z: 29.0,
            ..AnimInput::default()
        });
        assert_eq!(without[f].0, idle);
        // The timeline is the same, frame for frame: the stances and their clocks.
        for (a, b) in with.iter().zip(&without) {
            assert_eq!((a.1, a.2), (b.1, b.2));
        }
        // Cut by a wind-up: its pose is the wind-up's as if no clip had played on.
        let cut = run(
            &set,
            None,
            cast,
            &[
                (anim::IDLE, 10),
                (anim::CAST, 6),
                (anim::IDLE, 8),
                (anim::WINDUP, 30),
            ],
        );
        let uncut = run(
            &plain,
            None,
            cast,
            &[
                (anim::IDLE, 10),
                (anim::CAST, 6),
                (anim::IDLE, 8),
                (anim::WINDUP, 30),
            ],
        );
        assert_eq!(cut.last().map(|p| p.0), uncut.last().map(|p| p.0));
        // The stride does not cut it: the arm goes on over the stride's legs.
        let strode = run(
            &set,
            None,
            cast,
            &[(anim::IDLE, 10), (anim::CAST, 6), (anim::RUN, 20)],
        );
        assert!(
            (blow_frame(&strode[35].0) - (10.0 + 20.0 * 0.5)).abs() < 0.1,
            "{}",
            blow_frame(&strode[35].0)
        );
        // A cast ended before its strike (the zone stopped it at 0.05 s of its 0.1): none.
        let script = [(anim::IDLE, 10), (anim::CAST, 3), (anim::IDLE, 40)];
        let stopped = run(&set, None, cast, &script);
        let plain_stopped = run(&plain, None, cast, &script);
        assert!(stopped.iter().zip(&plain_stopped).all(|(a, b)| a.0 == b.0));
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
