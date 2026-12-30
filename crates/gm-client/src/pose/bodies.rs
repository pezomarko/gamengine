//! The three bodies of the bench, solved as the game solves them: the same animator, clips
//! and grips, run anew from the start for every picture. A picture is therefore of the
//! numbers as they are now, at whatever moment is asked for, and nothing has to be played
//! up to it. (The animator's fades and reaches run evenly in time, so that a few long steps
//! come to the pose that many short ones do.)

use glam::{Mat4, Vec3};
use gm_core::sim::anim;
use gm_model::anim::{Animator, HOLD_RATE, Held, Motion, row_of, splice};
use gm_model::blow::{self, PHASES};
use gm_model::clips::{Clip, ClipSet, NONE, Play, hold};
use gm_model::grip::{self, Grip, Hull, Rig};
use gm_model::hand::{HAFT, HandShape, Hands, Solved, shaped_with};
use gm_model::reach::Places;
use gm_model::rig::bone;
use gm_model::{BONES, Pose, skin_matrices};

use super::joints::{Led, Tied};
use super::moves::Move;
use super::plays::Kind;
use crate::characters::ModelInfo;

/// A run, units a second, as the grip sheets have it.
const RUN: f32 = 290.0;
/// The longest step the animator takes in one, seconds, and how many bring a body to
/// stand (or stride) as it does after a while.
const STEP: f32 = 0.25;
const SETTLE: usize = 3;
/// How long before and after it holds it too a filmed left hand is on its way, seconds.
const COMES: f32 = 0.12;
/// Centimetres in a unit.
pub const CM: f32 = 100.0 / 32.0;
/// A weapon moved by less than this out of its holder was only grazing, centimetres.
pub const GRAZE: f32 = 0.5;

/// A body of the bundle on the GPU.
pub struct Body {
    pub key: String,
    pub slot: usize,
    pub(super) pivots: [Vec3; BONES],
    pub(super) mask: u64,
    hull: Hull,
    hands: Option<Hands>,
    solved: std::sync::Mutex<Solved>,
}

impl Body {
    pub fn new(key: &str, slot: usize, info: &ModelInfo) -> Body {
        Body {
            key: key.to_string(),
            slot,
            pivots: info.pivots,
            mask: info.mask,
            hull: info.hull,
            hands: info.hands,
            solved: Default::default(),
        }
    }

    /// The same of a model that is on no GPU.
    #[cfg(test)]
    pub fn of_model(key: &str, model: &gm_model::Model) -> Body {
        Body {
            key: key.to_string(),
            slot: 0,
            pivots: model.pivots.map(Vec3::from),
            mask: model.bone_mask,
            hull: Hull::of_model(model),
            hands: Some(Hands::of_model(model)),
            solved: Default::default(),
        }
    }

    pub(super) fn hips(&self) -> f32 {
        self.pivots[bone::HIPS].z
    }

    /// The length of its arm, shoulder to palm, units.
    pub fn arm(&self) -> f32 {
        self.pivots[bone::UPPER_ARM_R].y.abs() / self.rig().shoulder().max(1e-3)
    }

    /// How its trunk stands in a pose: turned to its left and leaned forward, degrees.
    pub fn trunk(&self, pose: &Pose) -> (f32, f32) {
        let ahead = skin_matrices(&self.pivots, self.mask, pose)[bone::CHEST];
        let ahead = ahead.transform_vector3(Vec3::X);
        let lean = (-ahead.z).atan2(ahead.truncate().length());
        (ahead.y.atan2(ahead.x).to_degrees(), lean.to_degrees())
    }

    /// A frame of the build's count, as the bench draws one; `arm`: something is on the left arm.
    pub fn as_counted(&self, f: &gm_content::held::Frame, arm: bool) -> Drawn {
        let palm = if arm { bone::PROP_L } else { bone::PROP_R };
        Drawn {
            pose: f.pose,
            right: f.right,
            off: arm.then_some(f.left),
            palm: f.skin[palm].transform_point3(self.pivots[palm]),
            edge: f.right.transform_vector3(Vec3::Y),
            second: f.both,
            held: Grip::PLAIN,
            roll: 0.0,
        }
    }

    pub fn rig(&self) -> Rig<'_> {
        Rig {
            pivots: &self.pivots,
            mask: self.mask,
            hull: self.hull,
            hands: self.hands,
        }
    }
}

/// What the hands hold: the weapon that is set, and what is carried beside it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arms {
    /// The key of the right hand's prop (a bow is drawn in the left by its own row).
    pub right: String,
    /// The off hand's.
    pub off: Option<String>,
}

/// Something the body does that is no blow, cast or guard: a state of the game's
/// (`gm_core::sim::anim`), and of a stride the speed its row is for, units a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Does {
    pub state: u8,
    pub speed: u16,
}

/// The states that have no clip and stand still: held poses, by a rule of the game's.
const STILL: [u8; 2] = [anim::DASH, anim::COMMAND];
/// What stands still goes round in this, seconds: it has to have some length.
const STILL_FOR: f32 = 1.0;

/// What the bodies are shown doing.
#[derive(Clone, Copy, Debug)]
pub enum Doing<'a> {
    /// Carrying it, or holding it to guard.
    Holds(u8),
    Does(Does),
    Strikes(&'a Move),
    /// A movement of the whole body: his, as it was filmed, or a pose that was set by hand.
    Acts(&'a Acts),
}

/// A movement of the whole body: a filmed one ([`super::acted`]), or a held pose set by hand
/// ([`super::posing`]).
#[derive(Clone, Debug)]
pub struct Acts {
    pub clip: Clip,
    /// From when to when the left hand is on the weapon too, seconds.
    pub both: Vec<(f32, f32)>,
    /// Where along the weapon the hands are, where it is not where its grip has them.
    pub places: Places,
    /// Where the movement under it has the left hand on the weapon, a frame of so many a second
    /// after the other: it may slide, come and go. None: it is where the grip has it.
    pub led: Vec<Led>,
    pub fps: f32,
    /// How far the weapon is rolled about itself in the fists, degrees, a frame of the clip after the
    /// other; none: it never is.
    pub rolls: Vec<f32>,
    /// The body on which the weapon stays where the clip has it, whatever the arms reach.
    pub stays_on: String,
}

/// How far a left hand is on a weapon at a second, 0 to 1, that is on it from and to: it is on its
/// way before and after.
pub fn share_of(both: &[(f32, f32)], t: f32) -> f32 {
    let near = |(from, to): &(f32, f32)| (from - t).max(t - to).max(0.0);
    let near = both.iter().map(near).fold(f32::MAX, f32::min);
    let on = 1.0 - (near / COMES).min(1.0);
    on * on * (3.0 - 2.0 * on)
}

impl Acts {
    /// How far the weapon is rolled at a second, degrees.
    pub fn rolled_at(&self, t: f32) -> f32 {
        let Some(last) = self.rolls.len().checked_sub(1) else {
            return 0.0;
        };
        let f = (t.max(0.0) * f32::from(self.clip.fps)).min(last as f32);
        let i = f as usize;
        let (a, b) = (self.rolls[i], self.rolls[(i + 1).min(last)]);
        a + (b - a) * (f - i as f32)
    }

    /// Where the movement under it has the left hand at a second.
    pub fn led_at(&self, t: f32) -> Option<Led> {
        let last = self.led.len().checked_sub(1)?;
        let f = (t.max(0.0) * self.fps).min(last as f32);
        let i = f as usize;
        let ((a, on), (b, goes)) = (self.led[i], self.led[(i + 1).min(last)]);
        let share = f - i as f32;
        Some((a.lerp(b, share), on + (goes - on) * share))
    }
}

/// Everything a picture is made of but the body and the moment.
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    /// The clips, with the table's rows as they are now.
    pub set: &'a ClipSet,
    pub arms: &'a Arms,
    pub doing: Doing<'a>,
    pub running: bool,
}

/// A body as it is drawn: its pose, and where the two things it holds are, in its own space.
#[derive(Clone)]
pub struct Drawn {
    pub pose: Pose,
    pub right: Mat4,
    pub off: Option<Mat4>,
    /// The palm of the hand that holds the weapon that is set.
    pub palm: Vec3,
    /// Where that weapon's edge points: forward, outward, up.
    pub edge: Vec3,
    /// The second hand is on it.
    pub second: bool,
    /// The weapon as it lies in that hand, and how much of that is its roll about itself, degrees.
    pub held: Grip,
    pub roll: f32,
}

impl Drawn {
    /// Where the right hand's weapon points and its edge does: forward, outward, up; `left`:
    /// it is the left hand's.
    pub fn lies(&self, left: bool) -> (Vec3, Vec3) {
        let out = Vec3::new(1.0, if left { 1.0 } else { -1.0 }, 1.0);
        let along = |axis: Vec3| self.right.transform_vector3(axis).normalize_or(axis) * out;
        (along(Vec3::X), along(Vec3::Y))
    }
}

impl Scene<'_> {
    fn grips(&self) -> (Option<&Grip>, Option<&Grip>) {
        let off = self.arms.off.as_deref();
        (
            self.set.grip_of(&self.arms.right),
            off.and_then(|k| self.set.grip_of(k)),
        )
    }

    fn motion<'a>(&'a self, body: &'a Body) -> Motion<'a> {
        let (right, off) = self.grips();
        let strikes = match self.doing {
            Doing::Strikes(m) => Some(m),
            _ => None,
        };
        Motion {
            clips: Some(self.set),
            hold: self.set.hold_of(&self.arms.right),
            off: (self.arms.off.as_deref()).map_or(hold::EMPTY, |k| self.set.hold_of(k)),
            act: strikes.and_then(Move::timed),
            ability: strikes.and_then(|m| m.ability.as_deref()),
            look: None,
            rigid: false,
            held: Some(Held {
                rig: body.rig(),
                right,
                off,
            }),
        }
    }

    /// How long a carry or a guard takes to be again what it was, seconds: the breath's round, a
    /// stride's at the length of these legs, a guard's drift up and down. Where two of them go on
    /// at once, the round of both. None of what does not go round.
    pub fn round(&self, body: &Body) -> Option<f32> {
        let state = match self.doing {
            Doing::Holds(state) => state,
            Doing::Does(does) => return self.round_of(does, body),
            _ => return None,
        };
        let motion = self.motion(body);
        let row = |state: u8| {
            let row = row_of(self.set, state, &motion)?;
            Some((row, self.set.clip_of(row)?))
        };
        let looped = |clip: &Clip| clip.looped.then(|| clip.seconds());
        let stride = self.running.then(|| {
            let rows = self.set.plays(anim::RUN, motion.hold, None, None);
            let row = rows.filter(|r| f32::from(r.speed) <= RUN);
            let clip = row
                .max_by_key(|r| r.speed)
                .and_then(|r| self.set.clip_of(r));
            clip.map(|c| c.stride * body.hips() / RUN)
        });
        let (legs, over) = match state {
            // (What has no clip to guard with stands still, by a rule.)
            anim::GUARD if row(anim::GUARD).is_none() => (stride.flatten(), None),
            anim::GUARD => {
                let (row, clip) = row(anim::GUARD)?;
                let held = clip.mark(clip.strike).zip(clip.mark(clip.rest));
                let drift = held.map(|(up, to)| 2.0 * (to - up) / HOLD_RATE);
                let legs = self.set.clips.get(usize::from(row.legs)).and_then(looped);
                (stride.unwrap_or(legs), drift)
            }
            _ => (stride.unwrap_or_else(|| looped(row(anim::IDLE)?.1)), None),
        };
        match (legs, over) {
            (Some(legs), Some(over)) => Some(common(legs, over)),
            (one, other) => one.or(other).filter(|secs| *secs > STEP * 0.25),
        }
    }

    /// The row a state of the body plays with what the hands hold.
    pub fn row(&self, does: Does, body: &Body) -> Option<&Play> {
        let motion = self.motion(body);
        if does.state != anim::RUN {
            return row_of(self.set, does.state, &motion);
        }
        let mut rows = self.set.plays(anim::RUN, motion.hold, None, None);
        rows.find(|r| r.speed == does.speed)
    }

    /// The same of what the body does beside blows, casts and guards: a stride at the length of
    /// these legs, a clip that goes round, a pose that stands still. None of what ends.
    fn round_of(&self, does: Does, body: &Body) -> Option<f32> {
        let clip = self.row(does, body).and_then(|r| self.set.clip_of(r));
        match (does.state, clip) {
            (anim::PARRY, _) => None,
            (anim::RUN, Some(clip)) => {
                Some(clip.stride * body.hips() / f32::from(does.speed.max(1)))
            }
            (_, Some(clip)) => clip.looped.then(|| clip.seconds()),
            (state, None) => STILL.contains(&state).then_some(STILL_FOR),
        }
    }

    /// The body `t` seconds into what it does; `after`: so long after a blow was let go.
    pub fn pose(&self, body: &Body, t: f32, after: f32) -> Drawn {
        self.pose_by(STEP, body, t, after)
    }

    /// The same by steps of so many seconds.
    pub fn pose_by(&self, step: f32, body: &Body, t: f32, after: f32) -> Drawn {
        if let Doing::Acts(acts) = self.doing {
            return self.acted(body, acts, t);
        }
        let motion = self.motion(body);
        let quiet = Motion {
            act: None,
            ability: None,
            ..motion
        };
        let speed = match self.doing {
            Doing::Does(does) => f32::from(does.speed),
            _ if self.running => RUN,
            _ => 0.0,
        };
        let stands = if speed > 0.0 { anim::RUN } else { anim::IDLE };
        let mut animator = Animator::new(stands);
        let mut pose = Pose::REST;
        let mut run = |state: u8, secs: f32, motion: &Motion<'_>| {
            let steps = (secs / step).ceil().max(1.0);
            let dt = secs / steps;
            for _ in 0..steps as usize {
                let moved = Vec3::X * (speed * dt);
                let hips = body.hips();
                pose = animator.advance_motion(state, false, dt, moved, 0.0, hips, 0.0, motion);
            }
        };
        run(stands, SETTLE as f32 * STEP, &quiet);
        match self.doing {
            Doing::Holds(anim::GUARD) => run(anim::GUARD, SETTLE as f32 * STEP + t, &quiet),
            Doing::Holds(_) | Doing::Acts(_) => run(stands, t, &quiet),
            Doing::Does(does) if does.state == anim::RUN => run(stands, t, &quiet),
            Doing::Does(does) => {
                // (What goes round is seen as it goes on; what ends is seen from standing.)
                let on = self.round_of(does, body).is_some();
                let on = if on { SETTLE as f32 * STEP } else { 0.0 };
                run(does.state, on + t, &quiet);
            }
            Doing::Strikes(m) => {
                let (now, into) = m.state(t);
                if m.player.kind == Kind::Blow {
                    let parts = [(anim::WINDUP, m.act.windup), (anim::SWING, m.act.active)];
                    for (state, whole) in parts.into_iter().take_while(|p| p.0 != now) {
                        run(state, whole, &motion);
                    }
                }
                run(now, into, &motion);
                if after > 0.0 {
                    run(stands, after, &quiet);
                }
            }
        }
        self.drawn(
            body,
            pose,
            animator.second_on(),
            self.grips().0.copied(),
            0.0,
        )
    }

    /// His own movement as it was filmed, and nothing done to it but that the left hand is brought
    /// to the weapon while his was on it: the clip has it there on the rig it was made on, and a
    /// body with other arms misses by a little. (Not by the game's animator. That chooses anew in
    /// every frame which way round the second hand lies on a haft, and moves a weapon out of its
    /// holder a frame at a time: over a filmed overhead the left hand turned over within a frame up
    /// to ten times, and the right one shook with the axe behind the back. 2026-12-28.)
    fn acted(&self, body: &Body, acts: &Acts, t: f32) -> Drawn {
        let pose = acts.clip.sample(t, body.hips());
        let roll = acts.rolled_at(t);
        let Some(grip) = self.grips().0 else {
            return self.drawn(body, pose, false, None, roll);
        };
        let on = share_of(&acts.both, t);
        let tied = Tied::new(body.rig(), grip, !acts.both.is_empty(), acts.places)
            .led(acts.led_at(t))
            .by(on)
            .rolled(roll)
            .gives(body.key != acts.stays_on);
        let (pose, tied) = tied.seen(&pose);
        self.drawn(body, pose, tied.firmly() > 0.5, Some(tied.drawn()), roll)
    }

    /// The hands closed round what they hold, as the client closes them (MODELS.md 9.2), and
    /// the things in them.
    fn drawn(&self, body: &Body, pose: Pose, second: bool, held: Option<Grip>, roll: f32) -> Drawn {
        let off = self.grips().1;
        let grip = held.unwrap_or_default();
        let round = |radius: f32| HandShape::Round { radius };
        let main = round(if grip.radius > 0.0 { grip.radius } else { HAFT });
        let other = match grip.second {
            _ if off.is_some() => {
                round(off.map_or(HAFT, |g| if g.radius > 0.0 { g.radius } else { HAFT }))
            }
            Some(point) if second => round(point.radius),
            _ => HandShape::Relaxed,
        };
        let shapes = if grip.left {
            [other, main]
        } else {
            [main, other]
        };
        let pose = match &body.hands {
            Some(hands) => {
                let mut solved = body.solved.lock().expect("no other thread panicked");
                shaped_with(&mut solved, hands, shapes, pose)
            }
            None => pose,
        };
        let rig = body.rig();
        let skin = skin_matrices(&body.pivots, body.mask, &pose);
        let right = grip.attach(grip.hand(false), &rig, &skin);
        let off = off.map(|g| g.attach(true, &rig, &skin));
        let left = off.is_some() || grip.left;
        let palm = if left { bone::PROP_L } else { bone::PROP_R };
        let edge = off.unwrap_or(right).transform_vector3(Vec3::Y);
        let out = if left { 1.0 } else { -1.0 };
        Drawn {
            palm: skin[palm].transform_point3(body.pivots[palm]),
            edge: Vec3::new(edge.x, edge.y * out, edge.z),
            pose,
            right,
            off,
            second,
            held: grip,
            roll,
        }
    }

    /// The recorded movement under what is played, at a moment of it, on the legs it has.
    fn under(&self, body: &Body, m: &Move, at: f32) -> Option<Pose> {
        let clip = self.set.clips.get(m.clip?)?;
        let pose = clip.sample(clip_at(clip, at), body.hips());
        let Some(legs) = m.legs.and_then(|i| self.set.clips.get(i)) else {
            return Some(pose);
        };
        let at = match legs.mark(legs.strike) {
            Some(_) => clip_at(legs, at),
            None => m.second(clip, at),
        };
        Some(splice(&pose, &legs.sample(at, body.hips())))
    }

    /// Whether the hold's stance is laid over a recorded movement: it is not the ability's own,
    /// and the stance is held in its state (what is aimed, through the shot).
    fn keeps_its_stance(&self, m: &Move, grip: &Grip) -> bool {
        let state = m.player.kind.state();
        let right = self.set.hold_of(&self.arms.right);
        let row = self
            .set
            .play(state, right, m.ability.as_deref(), None, None);
        let own = row.is_some_and(|r| r.ability != NONE);
        grip.carried(state) && !own
    }

    /// A recorded movement at a moment as it is played once its fade is over; none where the
    /// hold's stance is laid over it.
    pub fn recorded(&self, body: &Body, m: &Move, at: f32) -> Option<Drawn> {
        let grip = self.grips().0?;
        if self.keeps_its_stance(m, grip) {
            return None;
        }
        let mut pose = self.under(body, m, at)?;
        blow::keep_clear(&mut pose, &body.rig(), grip, grip.hand(false), 1.0);
        Some(self.drawn(body, pose, false, Some(*grip), 0.0))
    }

    /// How far the weapon must be moved out of this body's head or trunk, centimetres,
    /// where the numbers alone would have it: at a blow's moment (0 to 3), or `at` seconds
    /// into a carry or a guard (there the game moves nothing: the weapon is drawn in the
    /// body, and the numbers are what must change).
    pub fn pushed(&self, body: &Body, at: f32) -> f32 {
        let (off, right) = (self.grips().1, self.grips().0.copied());
        let mut acted = None;
        let right = match self.doing {
            // (A pose of its own can have the hands elsewhere on it.)
            Doing::Acts(_) => {
                let drawn = self.pose(body, at, 0.0);
                acted = Some(drawn.pose);
                right.map(|_| drawn.held)
            }
            _ => right,
        };
        let (grip, left) = match (off, right.as_ref()) {
            (Some(g), _) => (g, true),
            (None, Some(g)) => (g, g.hand(false)),
            (None, None) => return 0.0,
        };
        let rig = body.rig();
        let mut pose = match self.doing {
            Doing::Holds(_) | Doing::Does(_) | Doing::Acts(_) => {
                acted.unwrap_or_else(|| self.pose(body, at, 0.0).pose)
            }
            Doing::Strikes(m) => {
                let Some(mut pose) = self.under(body, m, at) else {
                    return 0.0;
                };
                match m.path.and_then(|p| self.set.blows.get(p)) {
                    Some(path) => {
                        let (both, home) = (grip.second.is_some(), grip.stance.as_ref());
                        let Some(led) = path.at(at, both, home, rig.shoulder()) else {
                            return 0.0;
                        };
                        blow::stand(&mut pose, led.lean);
                        grip::carry_unkept(&mut pose, &rig, grip, &led.stance, left, led.slide);
                    }
                    None if self.keeps_its_stance(m, grip) => return 0.0,
                    None => {}
                }
                pose
            }
        };
        self.out(body, &mut pose, grip, left)
    }

    /// How far the weapon is moved to take it out of a body in this pose, centimetres.
    fn out(&self, body: &Body, pose: &mut Pose, grip: &Grip, left: bool) -> f32 {
        let rig = body.rig();
        let ends = |pose: &Pose| {
            let skin = skin_matrices(&body.pivots, body.mask, pose);
            let m = grip.attach(left, &rig, &skin);
            [grip.outline.lo, 0.0, grip.outline.hi].map(|x| m.transform_point3(Vec3::X * x))
        };
        let before = ends(pose);
        if !blow::keep_clear(pose, &rig, grip, left, 1.0) {
            return 0.0;
        }
        let after = ends(pose);
        let far = before.iter().zip(&after).map(|(a, b)| a.distance(*b));
        far.fold(0.0, f32::max) * CM
    }
}

/// The clip's own second at a moment of the path (`anim::phase` the other way).
fn clip_at(clip: &gm_model::clips::Clip, moment: f32) -> f32 {
    let end = clip.seconds();
    let strike = clip.mark(clip.strike).unwrap_or(end);
    let rest = clip.mark(clip.rest).unwrap_or(strike).max(strike);
    let m = moment.clamp(0.0, PHASES);
    match m {
        m if m < 1.0 => strike * m,
        m if m < 2.0 => strike + (rest - strike) * (m - 1.0),
        m => rest + (end - rest) * (m - 2.0),
    }
}

/// The least time in which `one` goes round whole and `other` does too, or as nearly as it gets in
/// so many rounds.
fn common(one: f32, other: f32) -> f32 {
    const MOST: usize = 24;
    let off = |n: usize| {
        let rounds = n as f32 * one / other;
        (rounds - rounds.round()).abs() * other + if rounds < 0.5 { other } else { 0.0 }
    };
    let near = (1..=MOST).find(|n| off(*n) < 0.004);
    let best = || (1..=MOST).min_by(|a, b| off(*a).total_cmp(&off(*b)));
    near.or_else(best).unwrap_or(1) as f32 * one
}

/// So many places along the time line are looked at for a weapon in its holder.
pub const PLACES: usize = 61;

/// What the time line says of each place and body: how far the weapon was moved out.
/// Looked at a few places a frame: a slider that is dragged is not held up by them.
pub struct Marks {
    pub cm: Vec<[f32; 3]>,
    /// How often something changed.
    pub changes: u32,
    next: usize,
    left: usize,
}

impl Default for Marks {
    fn default() -> Marks {
        Marks {
            cm: vec![[0.0; 3]; PLACES],
            changes: 0,
            next: 0,
            left: 0,
        }
    }
}

impl Marks {
    /// Something changed: every place is to be looked at again.
    pub fn stale(&mut self) {
        self.left = PLACES;
        self.changes = self.changes.wrapping_add(1);
    }

    /// Whether every place was looked at since the last change.
    pub fn settled(&self) -> bool {
        self.left == 0
    }

    /// Look at places for `secs` seconds or until none is left; `long`: the time line's
    /// length, in what `Scene::pushed` counts.
    pub fn look(&mut self, scene: &Scene<'_>, bodies: [&Body; 3], long: f32, secs: f32) {
        self.look_by(secs, |at| {
            bodies.map(|b| scene.pushed(b, long * at as f32 / (PLACES - 1) as f32))
        });
    }

    /// The same with somebody else's word on each place, 0 to the last.
    pub fn look_by(&mut self, secs: f32, far: impl Fn(usize) -> [f32; 3]) {
        let began = std::time::Instant::now();
        while self.left > 0 && began.elapsed().as_secs_f32() < secs {
            self.cm[self.next] = far(self.next);
            self.next = (self.next + 1) % PLACES;
            self.left -= 1;
        }
    }
}
