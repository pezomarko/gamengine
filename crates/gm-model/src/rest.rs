//! The resting pose (LOOK.md 13.15; the owner, 2026-12-25: "the more relaxed pose, 1 foot
//! forward, other bent, opposite arm resting on bent knee and the other arm behind the back,
//! like leaning on it"; 2026-12-27: the right hand is the one behind the back, the left one
//! rests on the right knee). The left leg lies stretched out ahead, the right one is bent with
//! its knee up and the left arm comes across to it; the right arm stands behind the back, its
//! palm on the ground, and the body leans on it and is turned to it.
//!
//! What touches the ground has to touch it on a brute and on a boy, so the pose is no table
//! of angles: it is solved from the body's own joints ([`Fit`], measured once a model from its
//! mesh), the seat, the heel, the sole and the palm each put on the floor under it
//! ([`Ground`]) and the limbs bent to reach them. The same solve makes the way down and the
//! way up, so the feet stay where they stand while the body goes down over them.
//!
//! [`Rest`] keeps one body's way down and up from frame to frame and lays it over the pose its
//! [`crate::anim::Animator`] stands in; nothing of the simulation reads any of it.

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec3};
use gm_core::sim::anim;

use crate::pose::{Pose, SHEATH_LIFT, SHEATH_LIFT_LEFT, grip_back, grip_back_left, skin_matrices};
use crate::rig::bone::*;
use crate::rig::{BONES, NO_PARENT, PARENTS};

/// Going down takes this long (the mover seats a body at once and rests it after three
/// seconds, SKILLS.md 2: this is only how it looks), getting up exactly as long as the mover
/// takes for it (`STAND_MS`).
pub const DOWN_SECS: f32 = 0.7;
pub const UP_SECS: f32 = gm_core::sim::STAND_MS as f32 / 1000.0;
/// The first of the way down is mixed with the pose the body stood in, up to this much of it.
const BLENDS: f32 = 0.15;
/// Struck, knocked or gone out of it: the pose is let go as any stance is.
const LET_GO_SECS: f32 = crate::anim::FADE_SECS;

fn rx(deg: f32) -> Quat {
    Quat::from_rotation_x(deg.to_radians())
}

fn ry(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}

fn rz(deg: f32) -> Quat {
    Quat::from_rotation_z(deg.to_radians())
}

/// 0 to 1 while `t` goes from `from` to `to`, slow at both ends.
fn ease(t: f32, from: f32, to: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// What of a body rests on something, in units: how far the skin stands off the joint there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Skin {
    /// The hips' joint over the ground when the body sits.
    seat: f32,
    /// The ankle over the ground: of the foot that stands, and of the one that lies on its heel.
    sole: f32,
    heel: f32,
    /// The wrist over the ground when the palm is on it.
    palm: f32,
    /// The wrist over the knee's joint when the palm lies on the knee, and when the arm has a
    /// shield.
    lap: f32,
    cuff: f32,
}

/// How far the hand on the knee is over it, looked for from above in squares of the ground: the
/// leg's highest and the hand's lowest skin in each.
struct Lap {
    side: f32,
    leg: HashMap<(i32, i32), f32>,
    hand: HashMap<(i32, i32), f32>,
}

impl Lap {
    fn new(side: f32) -> Lap {
        Lap {
            side: side.max(0.1),
            leg: HashMap::new(),
            hand: HashMap::new(),
        }
    }

    /// A vertex of the skin of `bone`, where the pose has it.
    fn add(&mut self, bone: usize, at: Vec3) {
        let square = (at / self.side).floor();
        let square = (square.x as i32, square.y as i32);
        match bone {
            THIGH_R | SHIN_R => {
                let z = self.leg.entry(square).or_insert(f32::MIN);
                *z = z.max(at.z);
            }
            HAND_L => {
                let z = self.hand.entry(square).or_insert(f32::MAX);
                *z = z.min(at.z);
            }
            _ => {}
        }
    }

    /// Between the two where they are nearest; less than nought: the hand is in the knee.
    fn gap(&self) -> Option<f32> {
        let over = |(at, z): (&(i32, i32), &f32)| Some(z - self.leg.get(at)?);
        self.hand.iter().filter_map(over).min_by(f32::total_cmp)
    }
}

/// A body as the pose needs it: its joints, and what stands between them and the ground.
/// `mirrored` bodies stretch the right leg and lean on the left arm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pivots: [Vec3; BONES],
    mask: u64,
    skin: Skin,
}

/// Which way a body rests. A `bool` is whether it is mirrored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It leans on the right hand; the left one lies on the right knee.
    Bare,
    /// The same with a shield on the left arm.
    Shield,
    /// The other way round: it leans on the left hand.
    Mirrored,
}

impl Way {
    /// The way of a body that has a shield on its arm, or has not.
    pub fn with_shield(on_arm: bool) -> Way {
        if on_arm { Way::Shield } else { Way::Bare }
    }
}

impl From<bool> for Way {
    fn from(mirrored: bool) -> Way {
        if mirrored { Way::Mirrored } else { Way::Bare }
    }
}

/// The floor under the four things that touch it, over the floor the body stands on, in the
/// body's own axes, and its slope: all nought on level ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Under the seat, the standing sole, the stretched heel, the palm ([`Fit::marks`]).
    pub over: [f32; 4],
    /// The floor's normal, body axes.
    pub normal: Vec3,
}

impl Ground {
    pub const LEVEL: Ground = Ground {
        over: [0.0; 4],
        normal: Vec3::Z,
    };
}

/// A bone's side partner.
fn twin(b: usize) -> usize {
    match b {
        CLAVICLE_L..=HAND_L => b + (CLAVICLE_R - CLAVICLE_L),
        CLAVICLE_R..=HAND_R => b - (CLAVICLE_R - CLAVICLE_L),
        THIGH_L..=TOE_L => b + (THIGH_R - THIGH_L),
        THIGH_R..=TOE_R => b - (THIGH_R - THIGH_L),
        PROP_R => PROP_L,
        PROP_L => PROP_R,
        _ => b,
    }
}

/// A pose seen in the mirror of the body's middle.
fn mirror(p: &Pose) -> Pose {
    let mut out = *p;
    out.offset.y = -p.offset.y;
    for b in 0..BONES {
        let q = p.rot[twin(b)];
        out.rot[b] = Quat::from_xyzw(-q.x, q.y, -q.z, q.w);
    }
    out
}

/// The turn that takes the direction `from` with its side `from_side` to `to` with `to_side`.
fn turn(from: Vec3, from_side: Vec3, to: Vec3, to_side: Vec3) -> Quat {
    let axes = |along: Vec3, side: Vec3| {
        let x = along.normalize_or(Vec3::X);
        let y = (side - x * side.dot(x)).normalize_or(x.any_orthonormal_vector());
        glam::Mat3::from_cols(x, y, x.cross(y))
    };
    Quat::from_mat3(&(axes(to, to_side) * axes(from, from_side).transpose())).normalize()
}

/// The part of `q` that turns about `axis`, in degrees.
fn twist_about(q: Quat, axis: Vec3) -> f32 {
    let along = Vec3::new(q.x, q.y, q.z).dot(axis);
    let deg = 2.0 * along.atan2(q.w).to_degrees();
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

/// A pose while it is made: the joints' places and turns in the body's space.
struct Maker<'a> {
    fit: &'a Fit,
    pose: Pose,
    at: [Vec3; BONES],
    turned: [Quat; BONES],
}

impl Maker<'_> {
    fn new(fit: &Fit) -> Maker<'_> {
        Maker {
            fit,
            pose: Pose::REST,
            at: fit.pivots,
            turned: [Quat::IDENTITY; BONES],
        }
    }

    /// Bone `b` turned by `own` in its parent's space; its parent is placed already.
    fn set(&mut self, b: usize, own: Quat) {
        let (at, with) = match PARENTS[b] {
            NO_PARENT => (self.fit.pivots[b] + self.pose.offset, Quat::IDENTITY),
            p => {
                let p = p as usize;
                let arm = self.fit.pivots[b] - self.fit.pivots[p];
                // (A joint the model has not goes with its parent: `skin_matrices`.)
                if self.fit.mask & (1 << b) == 0 {
                    self.at[b] = self.at[p] + self.turned[p] * arm;
                    self.turned[b] = self.turned[p];
                    return;
                }
                (self.at[p] + self.turned[p] * arm, self.turned[p])
            }
        };
        self.pose.rot[b] = own.normalize();
        self.at[b] = at;
        self.turned[b] = (with * own).normalize();
    }

    /// Bone `b` turned so in the body's space, whatever its parent does.
    fn face(&mut self, b: usize, whole: Quat) {
        let with = match PARENTS[b] {
            NO_PARENT => Quat::IDENTITY,
            p => self.turned[p as usize],
        };
        self.set(b, with.inverse() * whole);
    }

    /// The limb `upper`, `lower`, `end` bent so that `end`'s joint is at `to`, its middle joint
    /// standing out toward `side`; `rest_side` is the way that joint bends in the T-pose. What
    /// is out of reach is reached for.
    fn reach(&mut self, [upper, lower, end]: [usize; 3], to: Vec3, side: Vec3, rest_side: Vec3) {
        self.set(upper, Quat::IDENTITY);
        let from = self.at[upper];
        let (a, b) = (
            self.fit.pivots[lower] - self.fit.pivots[upper],
            self.fit.pivots[end] - self.fit.pivots[lower],
        );
        let (la, lb) = (a.length().max(1e-3), b.length().max(1e-3));
        let way = to - from;
        let far = way
            .length()
            .clamp((la - lb).abs() + 0.01, (la + lb) * 0.9995);
        let way = way.normalize_or(Vec3::NEG_Z);
        let side = (side - way * side.dot(way)).normalize_or(way.any_orthonormal_vector());
        let along = (la * la - lb * lb + far * far) / (2.0 * far);
        let out = (la * la - along * along).max(0.0).sqrt();
        let middle = way * along + side * out;
        self.face(upper, turn(a, rest_side, middle, side));
        self.face(lower, turn(b, rest_side, way * far - middle, side));
    }
}

/// The numbers of the pose at one moment, those of three moments of the way down between
/// which the rest are mixed. Lengths are shares of the leg's or the arm's.
#[derive(Clone, Copy, Debug)]
struct Shape {
    /// The hips: how far down from where they stand to the seat (0 to 1), and back.
    down: f32,
    back: f32,
    /// Leans, positive forward: the hips', and what the spine and the chest add.
    lean: [f32; 3],
    /// The upper body turned to the arm it leans on, and tipped over it.
    twist: f32,
    tip: f32,
    /// The standing foot, ahead of the hips' place on the ground and out to its side; the
    /// knee over it, out.
    foot: [f32; 2],
    knee_out: f32,
    /// The other foot: ahead, out, and how far its toes are up, in degrees.
    other: [f32; 2],
    toes: f32,
    /// How far the leaning hand is on its place on the ground, the other on the knee.
    planted: f32,
    laid: f32,
}

const STANDING: Shape = Shape {
    down: 0.0,
    back: 0.0,
    lean: [0.0, 0.0, 0.0],
    twist: 0.0,
    tip: 0.0,
    foot: [0.0, 0.0],
    knee_out: 0.05,
    other: [0.0, 0.0],
    toes: 0.0,
    planted: 0.0,
    laid: 0.0,
};

/// Half way: a squat with the weight going back, the hand on its way to the ground.
const LOW: Shape = Shape {
    down: 0.66,
    back: 0.20,
    lean: [14.0, 8.0, 4.0],
    twist: 12.0,
    tip: 5.0,
    foot: [0.02, 0.02],
    knee_out: 0.30,
    other: [0.02, 0.04],
    toes: 0.0,
    planted: 0.6,
    laid: 0.45,
};

const RESTING: Shape = Shape {
    down: 1.0,
    back: 0.30,
    lean: [-24.0, 2.0, 8.0],
    twist: 24.0,
    tip: 6.0,
    foot: [0.38, 0.02],
    knee_out: 0.28,
    other: [0.675, 0.17],
    toes: 68.0,
    planted: 1.0,
    laid: 1.0,
};

impl Shape {
    fn mix(&self, to: &Shape, t: f32) -> Shape {
        let two = |a: [f32; 2], b: [f32; 2]| [mix(a[0], b[0], t), mix(a[1], b[1], t)];
        Shape {
            down: mix(self.down, to.down, t),
            back: mix(self.back, to.back, t),
            lean: [0, 1, 2].map(|k| mix(self.lean[k], to.lean[k], t)),
            twist: mix(self.twist, to.twist, t),
            tip: mix(self.tip, to.tip, t),
            foot: two(self.foot, to.foot),
            knee_out: mix(self.knee_out, to.knee_out, t),
            other: two(self.other, to.other),
            toes: mix(self.toes, to.toes, t),
            planted: mix(self.planted, to.planted, t),
            laid: mix(self.laid, to.laid, t),
        }
    }

    /// `u`: 0 standing, 1 at rest.
    fn at(u: f32) -> Shape {
        const HALF: f32 = 0.5;
        if u < HALF {
            STANDING.mix(&LOW, ease(u, 0.0, HALF))
        } else {
            LOW.mix(&RESTING, ease(u, HALF, 1.0))
        }
    }
}

/// What moves in a body at rest, `t` seconds after it sat down: `seed` sets one body apart from
/// the next, so that a squad that sat down together does not breathe as one.
#[derive(Clone, Copy, Debug, Default)]
struct Life {
    /// The breath, -1 to 1.
    breath: f32,
    /// The head's turn and nod, degrees.
    turn: f32,
    nod: f32,
    /// The stretched foot's roll, degrees.
    foot: f32,
}

impl Life {
    fn at(t: f32, seed: f32) -> Life {
        let t = t + seed;
        // Two slow waves of no common period, let through only past a sill: the head rests,
        // turns to something, stays on it a while and comes back.
        let look = |a: f32, b: f32, off: f32| {
            let w = 0.6 * (t * a + off).sin() + 0.4 * (t * b + off * 2.3).sin();
            w.signum() * ease(w.abs(), 0.32, 0.62)
        };
        Life {
            breath: (t * 1.45).sin(),
            turn: 21.0 * look(0.41, 0.263, 0.7) + 1.5 * (t * 0.31).sin(),
            nod: 5.0 * look(0.297, 0.173, 2.1),
            foot: 5.0 * look(0.53, 0.219, 4.0),
        }
    }
}

const ARM_L: [usize; 3] = [UPPER_ARM_L, FOREARM_L, HAND_L];
const ARM_R: [usize; 3] = [UPPER_ARM_R, FOREARM_R, HAND_R];
const LEG_L: [usize; 3] = [THIGH_L, SHIN_L, FOOT_L];
const LEG_R: [usize; 3] = [THIGH_R, SHIN_R, FOOT_R];

/// The leaning arm is this straight.
const STRAIGHT: f32 = 0.985;
/// The most the body leans further back, or less, to bring its hand to the ground.
const LEAN_MORE: f32 = 34.0;
/// The leaning hand's fingers point this far round from straight ahead: out and back.
const FINGERS_DEG: f32 = 128.0;
/// The middle of the palm is this far from the wrist, as a share of the arm.
const PALM: f32 = 0.15;

impl Fit {
    /// A body known by its joints alone: the skin is thought from its height.
    pub fn of_joints(pivots: [Vec3; BONES], mask: u64) -> Fit {
        let h = pivots[HIPS].z;
        Fit {
            pivots,
            mask,
            skin: Skin {
                seat: 0.17 * h,
                sole: pivots[FOOT_R].z,
                heel: 0.09 * h,
                palm: 0.04 * h,
                lap: 0.13 * h,
                cuff: 0.20 * h,
            },
        }
    }

    /// A body with its mesh: `vertices` gives each vertex's place in the T-pose, its bones and
    /// their weights. The pose is made, the mesh put into it, and what is in the ground or over
    /// it is brought to it.
    pub fn of_mesh<I>(pivots: [Vec3; BONES], mask: u64, vertices: impl Fn() -> I) -> Fit
    where
        I: Iterator<Item = (Vec3, [u8; 4], [f32; 4])>,
    {
        let mut fit = Fit::of_joints(pivots, mask);
        let main = |j: &[u8; 4], w: &[f32; 4]| {
            let k = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
            // (A finger is of its hand.)
            crate::rig::body_bone(j[k] as usize)
        };
        // The knee's front and the forearm's underside, in the T-pose.
        let (knee, wrist, fore) = (pivots[SHIN_R], pivots[HAND_L], pivots[FOREARM_L]);
        let (mut front, mut under) = (0.0f32, 0.0f32);
        for (p, j, w) in vertices() {
            let b = main(&j, &w);
            if (b == THIGH_R || b == SHIN_R) && (p.z - knee.z).abs() < 0.08 * pivots[HIPS].z {
                front = front.max(p.x - knee.x);
            }
            if b == FOREARM_L && (p.y - wrist.y).abs() < 0.35 * (fore.y - wrist.y).abs() {
                under = under.max(wrist.z - p.z);
            }
        }
        if front > 0.0 {
            fit.skin.lap = front + under;
            // (Half as much again: what is strapped to the arm needs its room over the knee.)
            fit.skin.cuff = 1.5 * (front + under);
        }
        for _ in 0..4 {
            let pose = fit.pose(1.0, 0.0, None, false, &Ground::LEVEL);
            let skin = skin_matrices(&pivots, mask, &pose);
            // The lowest of the seat, the standing foot, the stretched one, the palm.
            let mut low = [f32::MAX; 4];
            let mut lap = Lap::new(0.05 * pivots[HIPS].z);
            for (p, j, w) in vertices() {
                let bone = main(&j, &w);
                let at: Vec3 = (0..4)
                    .map(|i| skin[(j[i] as usize).min(BONES - 1)].transform_point3(p) * w[i])
                    .sum();
                lap.add(bone, at);
                let k = match bone {
                    // (The hips' own skin comes no lower, and a coat's tail hangs from them.)
                    THIGH_L | THIGH_R => 0,
                    FOOT_R | TOE_R => 1,
                    FOOT_L | TOE_L => 2,
                    HAND_R => 3,
                    _ => continue,
                };
                low[k] = low[k].min(at.z);
            }
            let s = &mut fit.skin;
            for (off, low) in [&mut s.seat, &mut s.sole, &mut s.heel, &mut s.palm]
                .into_iter()
                .zip(low)
            {
                if low < f32::MAX {
                    // (Bounded: a coat's hem is no reason to float.)
                    *off = (*off - low).clamp(-0.1 * pivots[HIPS].z, 0.5 * pivots[HIPS].z);
                }
            }
            if let Some(gap) = lap.gap() {
                // (A little into it: flesh gives, and a square's height is not its middle's.)
                let gap = gap + 0.015 * pivots[HIPS].z;
                s.lap = (s.lap - gap).clamp(0.02 * pivots[HIPS].z, 0.3 * pivots[HIPS].z);
            }
        }
        fit
    }

    /// `of_mesh`, of an ingested model.
    pub fn of_model(model: &crate::Model) -> Fit {
        Fit::of_mesh(model.pivots.map(Vec3::from), model.bone_mask, || {
            (0..model.vertices.len()).map(|i| {
                let v = &model.vertices[i];
                let weights = v.weights.map(|w| f32::from(w) / 255.0);
                (model.position(i), v.joints, weights)
            })
        })
    }

    /// The same body the other way round.
    fn mirrored(&self) -> Fit {
        let mut m = *self;
        for b in 0..BONES {
            m.pivots[b] = self.pivots[twin(b)] * Vec3::new(1.0, -1.0, 1.0);
        }
        m
    }

    /// Where on the level ground the seat, the standing sole, the stretched heel and the palm
    /// are, in the body's axes: where to look for the floor (`Ground::over`).
    pub fn marks(&self, mirrored: bool) -> [Vec3; 4] {
        let fit = if mirrored { self.mirrored() } else { *self };
        let at = fit.make(1.0, Life::default(), false, &Ground::LEVEL).at;
        [HIPS, FOOT_R, FOOT_L, HAND_R].map(|b| {
            let y = if mirrored { -at[b].y } else { at[b].y };
            Vec3::new(at[b].x, y, 0.0)
        })
    }

    /// The pose `u` of the way down (1: at rest), `t` seconds into the rest; `alive`: the
    /// body's seed, `None` for one that holds its breath.
    fn pose(&self, u: f32, t: f32, alive: Option<f32>, shield: bool, ground: &Ground) -> Pose {
        let life = alive.map_or(Life::default(), |seed| Life::at(t, seed));
        self.make(u, life, shield, ground).pose
    }

    /// `pose`, with a shield on the arm or either way round.
    pub fn resting(&self, u: f32, t: f32, seed: f32, way: impl Into<Way>, ground: &Ground) -> Pose {
        let way = way.into();
        if way != Way::Mirrored {
            return self.pose(u, t, Some(seed), way == Way::Shield, ground);
        }
        let mut g = *ground;
        g.normal.y = -g.normal.y;
        mirror(&self.mirrored().pose(u, t, Some(seed), false, &g))
    }

    fn make(&self, u: f32, life: Life, shield: bool, ground: &Ground) -> Maker<'_> {
        let shape = Shape::at(u);
        // How far more it leans so that its arm just reaches the ground: looked for between
        // too little and too much (the shoulder comes down and back all the way).
        let (mut less, mut more) = (-LEAN_MORE, LEAN_MORE);
        for _ in 0..10 {
            let lean = (less + more) * 0.5;
            let (m, to) = self.body(&shape, lean, &Life::default(), ground);
            let arm = (m.fit.pivots[HAND_R] - m.fit.pivots[UPPER_ARM_R]).length();
            if (to - m.at[UPPER_ARM_R]).length() > arm * STRAIGHT {
                less = lean;
            } else {
                more = lean;
            }
        }
        let lean = (less + more) * 0.5 * shape.planted * ease(u, 0.5, 1.0);
        let (mut m, plant) = self.body(&shape, lean, &life, ground);
        m.legs(&shape, &life, ground);
        m.lean_on(&shape, plant, ground);
        m.lay(&shape, &life, shield);
        m
    }

    /// The trunk, the head and the shoulders, and where the leaning hand goes.
    fn body(&self, s: &Shape, more: f32, life: &Life, ground: &Ground) -> (Maker<'_>, Vec3) {
        let mut m = Maker::new(self);
        let hips = self.pivots[HIPS];
        let leg = self.leg();
        let low = self.skin.seat + ground.over[0];
        m.pose.offset = Vec3::new(-s.back * leg, 0.0, (low - hips.z) * s.down);
        let [a, b, c] = s.lean;
        let calm = life.breath * s.laid;
        // The lean is shared out: a back that is no board.
        m.set(HIPS, rx(s.tip * 0.6) * ry(a - more * 0.5));
        m.set(SPINE, ry(b - more * 0.3) * rz(-s.twist * 0.35));
        m.set(
            CHEST,
            ry(c - more * 0.2 - 1.6 * calm) * rz(-s.twist * 0.65) * rx(s.tip * 0.4),
        );
        // The leaning side's shoulder is pushed up by the arm, the other hangs.
        m.set(CLAVICLE_R, rx(-7.0 * s.planted - 0.8 * calm));
        m.set(
            CLAVICLE_L,
            rz(-14.0 * s.laid) * rx(-3.0 * s.laid + 0.8 * calm),
        );
        // (Its place is asked for by whoever reaches from it.)
        m.set(UPPER_ARM_R, Quat::IDENTITY);
        // The head: near level whatever the back does, turned with the look.
        m.set(NECK, m.turned[CHEST].inverse().slerp(Quat::IDENTITY, 0.6));
        let look = rz((life.turn - 4.0) * s.laid) * rx(-3.0 * s.laid) * ry(4.0 + life.nod * s.laid);
        m.face(HEAD, Quat::IDENTITY.slerp(look, 1.0));
        // The palm behind the seat, out to its side.
        let arm = (self.pivots[HAND_R] - self.pivots[UPPER_ARM_R]).length();
        let plant = Vec3::new(
            m.at[HIPS].x - 0.97 * arm,
            self.pivots[UPPER_ARM_R].y - 0.40 * arm,
            self.skin.palm + ground.over[3],
        );
        (m, plant)
    }

    fn leg(&self) -> f32 {
        (self.pivots[SHIN_R] - self.pivots[THIGH_R]).length()
            + (self.pivots[FOOT_R] - self.pivots[SHIN_R]).length()
    }
}

impl Maker<'_> {
    fn legs(&mut self, s: &Shape, life: &Life, ground: &Ground) {
        let (fit, leg) = (self.fit, self.fit.leg());
        let skin = fit.skin;
        let tilt = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Z, ground.normal), s.down);
        // The one that stands: its sole on the ground, its knee over it and a little out.
        let foot = Vec3::new(
            fit.pivots[FOOT_R].x + s.foot[0] * leg,
            fit.pivots[FOOT_R].y - s.foot[1] * leg,
            mix(fit.pivots[FOOT_R].z, skin.sole, s.down) + ground.over[1] * s.down,
        );
        self.reach(LEG_R, foot, Vec3::new(1.0, -s.knee_out, 0.9), Vec3::X);
        self.face(FOOT_R, tilt * rz(-24.0 * s.knee_out / RESTING.knee_out));
        // The one that lies stretched: on its heel, the toes up and fallen a little out.
        let up = s.toes / RESTING.toes;
        let heel = Vec3::new(
            fit.pivots[FOOT_L].x + s.other[0] * leg,
            fit.pivots[FOOT_L].y + s.other[1] * leg,
            mix(fit.pivots[FOOT_L].z, skin.heel, up)
                + ground.over[2] * s.down
                + 0.05 * leg * (up * std::f32::consts::PI).sin(),
        );
        self.reach(LEG_L, heel, Vec3::new(0.35, 0.30, 1.0), Vec3::X);
        let out = 24.0 * up + life.foot;
        self.face(FOOT_L, tilt * rz(out) * ry(-s.toes));
        self.set(TOE_L, Quat::IDENTITY);
        self.set(TOE_R, Quat::IDENTITY);
    }

    /// The arm that is leaned on.
    fn lean_on(&mut self, s: &Shape, plant: Vec3, ground: &Ground) {
        self.set(UPPER_ARM_R, Quat::IDENTITY);
        let arm = (self.fit.pivots[HAND_R] - self.fit.pivots[UPPER_ARM_R]).length();
        let hang = self.at[UPPER_ARM_R] + Vec3::new(0.06, -0.16, -0.97) * arm;
        let to = hang.lerp(plant, s.planted);
        // The elbow points back and out, as an arm that props does.
        self.reach(ARM_R, to, Vec3::new(-1.0, -0.25, 0.0), Vec3::NEG_X);
        let tilt = Quat::from_rotation_arc(Vec3::Z, ground.normal);
        let flat = tilt * rz(90.0 - FINGERS_DEG);
        self.wrist(ARM_R, flat, s.planted);
    }

    /// The arm that lies on the knee: the wrist over it, the hand hanging past it.
    fn lay(&mut self, s: &Shape, life: &Life, shield: bool) {
        self.set(UPPER_ARM_L, Quat::IDENTITY);
        let arm = (self.fit.pivots[HAND_L] - self.fit.pivots[UPPER_ARM_L]).length();
        let hang = self.at[UPPER_ARM_L] + Vec3::new(0.06, 0.16, -0.97) * arm;
        let thigh = (self.at[SHIN_R] - self.at[THIGH_R]).normalize_or(Vec3::Z);
        let shin = (self.at[FOOT_R] - self.at[SHIN_R]).normalize_or(Vec3::NEG_Z);
        // Off the knee where it stands out most: between the two bones' lines.
        let top = (thigh - shin).normalize_or(Vec3::Z);
        let skin = self.fit.skin;
        // A palm lies on it, short of it by half a hand; an arm with a shield lies on it by its
        // wrist, the hand down past it: the shield stands outside the knee, off the face.
        let (off, palm, droop) = if shield {
            (skin.cuff, 0.0, 66.0)
        } else {
            (skin.lap, PALM, 40.0)
        };
        let knee = self.at[SHIN_R] + top * off;
        // (Never quite straight: an elbow that comes back from its end flies.)
        let across = (knee - self.at[UPPER_ARM_L]) * Vec3::new(1.0, 1.0, 0.0);
        let knee = knee - across.normalize_or(Vec3::X) * palm * arm;
        let way = hang.lerp(knee, s.laid) - self.at[UPPER_ARM_L];
        // (On its way there it goes round the legs, not through them.)
        let round = Vec3::new(0.4, 0.3, 0.3) * arm * (s.laid * std::f32::consts::PI).sin();
        let to = self.at[UPPER_ARM_L] + (way + round).clamp_length_max(0.96 * arm);
        // The elbow hangs out at the side, and comes before the chest as the hand goes across.
        let elbow = Vec3::new(-0.35, 1.0, -0.55).lerp(Vec3::new(0.9, 1.0, -0.5), s.laid);
        self.reach(ARM_L, to, elbow, Vec3::NEG_X);
        let ahead = (to - self.at[FOREARM_L]).truncate();
        let yaw = ahead.y.atan2(ahead.x).to_degrees();
        // The back of the hand up, the fingers forward and down over the knee.
        let droop = droop + 2.0 * life.breath;
        let limp = rz(yaw - 90.0) * rx(-droop);
        self.wrist(ARM_L, limp, s.laid);
    }

    /// The hand turned `whole` in the body's space, `share` of the way; what of that is a twist
    /// about the forearm the forearm takes half of, as an arm's two bones do.
    fn wrist(&mut self, [_, fore, hand]: [usize; 3], whole: Quat, share: f32) {
        let axis = (self.fit.pivots[hand] - self.fit.pivots[fore]).normalize_or(Vec3::Y);
        let bent = self.turned[fore].inverse() * whole;
        let twist = twist_about(bent, axis).clamp(-150.0, 150.0) * share;
        let own = self.pose.rot[fore] * Quat::from_axis_angle(axis, twist.to_radians() * 0.5);
        self.set(fore, own);
        let bent = self.turned[fore].inverse() * whole;
        self.set(hand, Quat::IDENTITY.slerp(bent, share));
    }
}

/// The pose at rest of a body known only by the height of its hips (the fitting room, a client
/// without the body's mesh): the striker's proportions.
pub fn standard(hips_z: f32, t: f32) -> Pose {
    let mut pivots = crate::rig::rest_pivots(gm_core::vocab::ArchetypeFrame::Striker);
    let by = hips_z / pivots[HIPS].z.max(1.0);
    pivots = pivots.map(|p| p * by);
    Fit::of_joints(pivots, crate::rig::ALL_BONES).resting(1.0, t, 0.0, false, &Ground::LEVEL)
}

/// A sheathed prop of a body on the ground (LOOK.md 6.7): `skin` is the matrix of `prop_back`,
/// `reach` the least and the greatest corner of the prop's own box, `left` the off hand's. What
/// hangs down a standing back would stand in the floor behind a sitting one: it is turned across
/// the back, about the middle of it, no further than brings its end clear of the ground.
pub fn attach_back(
    pivots: &[Vec3; BONES],
    skin: &[Mat4; BONES],
    reach: (Vec3, Vec3),
    left: bool,
    ground: &Ground,
) -> Mat4 {
    let (lift, grip, way) = if left {
        (SHEATH_LIFT_LEFT, grip_back_left(), -1.0)
    } else {
        (SHEATH_LIFT, grip_back(), 1.0)
    };
    let back = skin[PROP_BACK] * Mat4::from_translation(pivots[PROP_BACK]);
    let turned =
        |deg: f32| back * Mat4::from_quat(rx(way * deg)) * Mat4::from_translation(lift) * grip;
    let floor = Vec3::Z * ground.over[0];
    let low = |deg: f32| {
        let at = turned(deg);
        (0..8)
            .map(|k| {
                let pick = |bit: usize, a: f32, b: f32| if k & bit == 0 { a } else { b };
                let (lo, hi) = reach;
                let corner = Vec3::new(
                    pick(1, lo.x, hi.x),
                    pick(2, lo.y, hi.y),
                    pick(4, lo.z, hi.z),
                );
                (at.transform_point3(corner) - floor).dot(ground.normal)
            })
            .fold(f32::MAX, f32::min)
    };
    // The first turn that clears it, by steps and then within the step.
    const STEP: f32 = 4.0;
    const CLEAR: f32 = 0.4;
    let (mut best, mut before) = ((f32::MIN, 0.0), low(0.0));
    if before >= CLEAR {
        return turned(0.0);
    }
    for k in 1..=25 {
        let deg = k as f32 * STEP;
        let now = low(deg);
        if now >= CLEAR {
            return turned(deg - STEP * (now - CLEAR) / (now - before).max(1e-3));
        }
        if now > best.0 {
            best = (now, deg);
        }
        before = now;
    }
    turned(best.1)
}

/// One body's rest from frame to frame: how far down it is, and the pose it was last in.
#[derive(Clone, Copy, Debug)]
pub struct Rest {
    u: f32,
    t: f32,
    /// The stance last frame, and the pose drawn in it.
    was: u8,
    last: Pose,
    /// A pose left at a jump (a rest broken off by a blow, a kneel gone back to a rest), and
    /// how much of it is still drawn.
    from: Pose,
    left: f32,
}

impl Default for Rest {
    fn default() -> Self {
        Rest {
            u: 0.0,
            t: 0.0,
            was: anim::IDLE,
            last: Pose::REST,
            from: Pose::REST,
            left: 0.0,
        }
    }
}

impl Rest {
    /// First seen in the stance `state`: one that sits is sitting already.
    pub fn first(state: u8) -> Rest {
        Rest {
            u: f32::from(state == anim::SIT),
            was: state,
            ..Rest::default()
        }
    }

    /// The stance the body's animator is to stand in under this: what a rest lies over is a
    /// body that stands.
    pub fn under(state: u8) -> u8 {
        match state {
            anim::SIT | anim::RISE => anim::IDLE,
            other => other,
        }
    }

    /// Whether anything of a rest is drawn this frame in the stance `state`.
    pub fn drawn(&self, state: u8) -> bool {
        matches!(state, anim::SIT | anim::KNEEL) || self.u > 0.0 || self.left > 0.0
    }

    /// The body is more down than up: what it held is on its back, its hands are for the
    /// ground and the knee.
    pub fn down(&self) -> bool {
        self.u >= 0.5
    }

    /// `dt` seconds on, in the stance `state`, over `pose`, the one of the body's animator:
    /// `make` gives the resting pose so far down, so many seconds into it.
    pub fn lay(
        &mut self,
        state: u8,
        dt: f32,
        pose: &mut Pose,
        make: impl FnOnce(f32, f32) -> Pose,
    ) {
        let rests = matches!(state, anim::SIT | anim::RISE);
        if rests && self.was == anim::KNEEL {
            // It was down already.
            (self.u, self.from, self.left) = (1.0, self.last, 1.0);
        } else if !rests && self.u > 0.0 {
            (self.u, self.t, self.from, self.left) = (0.0, 0.0, self.last, 1.0);
        }
        self.was = state;
        if rests {
            let way = if state == anim::SIT {
                dt / DOWN_SECS
            } else {
                -dt / UP_SECS
            };
            self.u = (self.u + way).clamp(0.0, 1.0);
            self.t += dt;
            *pose = pose.blend(&make(self.u, self.t), ease(self.u, 0.0, BLENDS));
        }
        self.left = (self.left - dt / LET_GO_SECS).max(0.0);
        if self.left > 0.0 {
            *pose = pose.blend(&self.from, ease(self.left, 0.0, 1.0));
        }
        self.last = *pose;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mannequin::{self, Shape as Figure};
    use crate::rig::FRAMES;

    const FRAME: f32 = 1.0 / 60.0;

    /// The four frames' mannequins, each with its fit.
    fn bodies() -> Vec<(mannequin::MeshData, Fit)> {
        FRAMES
            .into_iter()
            .map(|frame| {
                let mesh = mannequin::build(frame, &Figure::MANNEQUIN);
                let fit = Fit::of_mesh(mesh.pivots, mesh.bone_mask, || {
                    let bones = mesh.joints.iter().zip(&mesh.weights);
                    let all = mesh.positions.iter().zip(bones);
                    all.map(|(p, (j, w))| (*p, *j, *w))
                });
                (mesh, fit)
            })
            .collect()
    }

    /// Where the joint `b` is in a pose.
    fn joint(fit: &Fit, pose: &Pose, b: usize) -> Vec3 {
        skin_matrices(&fit.pivots, fit.mask, pose)[b].transform_point3(fit.pivots[b])
    }

    /// The lowest of the skin that goes mostly with the bones `of`.
    fn lowest(mesh: &mannequin::MeshData, pose: &Pose, of: &[usize]) -> f32 {
        let skin = skin_matrices(&mesh.pivots, mesh.bone_mask, pose);
        let mut low = f32::MAX;
        for (p, (j, w)) in mesh
            .positions
            .iter()
            .zip(mesh.joints.iter().zip(&mesh.weights))
        {
            let main = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap();
            if of.contains(&(j[main] as usize)) {
                let z: f32 = (0..4)
                    .map(|i| skin[j[i] as usize].transform_point3(*p).z * w[i])
                    .sum();
                low = low.min(z);
            }
        }
        low
    }

    /// The owner's sentence, on every frame of body and every way: the left foot stretched
    /// ahead, the right leg bent with its knee up, the left hand on that knee, the right hand
    /// on the ground behind; and the body leans back. (Mirrored, the other of each.)
    #[test]
    fn the_right_hand_is_planted_behind_and_the_left_one_lies_on_the_right_knee() {
        for (mesh, fit) in bodies() {
            for way in [Way::Bare, Way::Shield, Way::Mirrored] {
                let mirrored = way == Way::Mirrored;
                let p = fit.resting(1.0, 0.0, 0.0, way, &Ground::LEVEL);
                let at = |b: usize| joint(&fit, &p, if mirrored { twin(b) } else { b });
                let leg = fit.leg();
                let bend = |up: usize, mid: usize, end: usize| {
                    (at(mid) - at(up))
                        .angle_between(at(end) - at(mid))
                        .to_degrees()
                };
                assert!(bend(THIGH_L, SHIN_L, FOOT_L) < 35.0, "stretched");
                assert!(at(FOOT_L).x - at(HIPS).x > 0.85 * leg, "ahead");
                let up = bend(THIGH_R, SHIN_R, FOOT_R);
                assert!(up > 80.0, "bent {up}");
                assert!(at(SHIN_R).z > 0.38 * leg, "the knee is up");
                let on_knee = (at(PROP_L) - at(SHIN_R)).length();
                assert!(on_knee < 0.36 * leg, "a hand on it: {on_knee} of {leg}");
                assert!(at(HAND_L).z > at(SHIN_R).z, "over it");
                assert!(at(HAND_R).x < at(HIPS).x - 0.3 * leg, "the other behind");
                let palm = if mirrored { HAND_L } else { HAND_R };
                let palm = lowest(&mesh, &p, &[palm]);
                assert!(palm.abs() < 0.9, "planted: {palm} over the ground");
                // The arm that comes across goes before the chest, not through it: its elbow is
                // ahead of the line from its shoulder to the other one.
                let (own, other) = (at(UPPER_ARM_L), at(UPPER_ARM_R));
                let side = if mirrored { own - other } else { other - own };
                let front = Vec3::Z.cross(side).normalize();
                let elbow = (at(FOREARM_L) - own).dot(front);
                assert!(elbow > 0.08 * leg, "the elbow is {elbow} before the chest");
                let back = at(NECK) - at(HIPS);
                let lean = (-back.x).atan2(back.z).to_degrees();
                assert!((6.0..45.0).contains(&lean), "it leans back {lean}");
            }
        }
    }

    #[test]
    fn what_touches_the_ground_is_on_it() {
        for (mesh, fit) in bodies() {
            for ground in [
                Ground::LEVEL,
                on_a_slope(&fit, 12.0),
                on_a_slope(&fit, -12.0),
            ] {
                let p = fit.resting(1.0, 0.0, 0.0, false, &ground);
                // (On a slope the skin is measured along it, by the marks' heights.)
                let give = if ground == Ground::LEVEL { 0.3 } else { 2.5 };
                for (k, of) in [
                    [THIGH_L, THIGH_R],
                    [FOOT_R, TOE_R],
                    [FOOT_L, TOE_L],
                    [HAND_R, HAND_R],
                ]
                .iter()
                .enumerate()
                {
                    let over = lowest(&mesh, &p, of) - ground.over[k];
                    assert!(over.abs() < give, "part {k} is {over} over the ground");
                }
            }
        }
    }

    /// A floor that falls ahead by `deg` degrees.
    fn on_a_slope(fit: &Fit, deg: f32) -> Ground {
        let (sin, cos) = deg.to_radians().sin_cos();
        Ground {
            over: fit.marks(false).map(|m| -m.x * sin / cos),
            normal: Vec3::new(sin, 0.0, cos),
        }
    }

    /// The standing body's own pose, as the animator has it.
    fn standing(fit: &Fit) -> Pose {
        crate::anim::pose(&crate::anim::AnimInput {
            hips_z: fit.pivots[HIPS].z,
            ..Default::default()
        })
    }

    /// `secs` seconds in the stance `state`, frame by frame.
    fn run(rest: &mut Rest, fit: &Fit, state: u8, secs: f32) -> Vec<Pose> {
        (0..(secs / FRAME).round() as usize)
            .map(|_| {
                let mut p = standing(fit);
                rest.lay(state, FRAME, &mut p, |u, t| {
                    fit.resting(u, t, 3.0, false, &Ground::LEVEL)
                });
                p
            })
            .collect()
    }

    #[test]
    fn it_goes_down_and_gets_up_without_a_jump_and_never_through_the_floor() {
        for (mesh, fit) in bodies() {
            let mut rest = Rest::first(anim::IDLE);
            let mut all = vec![standing(&fit)];
            all.extend(run(&mut rest, &fit, anim::SIT, 2.0));
            let sat = all.last().copied().unwrap();
            all.extend(run(&mut rest, &fit, anim::RISE, UP_SECS));
            assert!(!rest.drawn(anim::IDLE), "up when the mover is");
            all.extend(run(&mut rest, &fit, anim::IDLE, 0.2));
            let end = *all.last().unwrap();
            assert_eq!(end, standing(&fit));
            assert!(joint(&fit, &sat, HEAD).z < 0.75 * joint(&fit, &end, HEAD).z);
            for (i, two) in all.windows(2).enumerate() {
                for b in 0..BONES {
                    let turned = two[0].rot[b].angle_between(two[1].rot[b]).to_degrees();
                    assert!(turned < 24.0, "frame {i}: bone {b} turns {turned}");
                    let moved = joint(&fit, &two[0], b).distance(joint(&fit, &two[1], b));
                    assert!(moved < 4.0, "frame {i}: joint {b} goes {moved}");
                }
                let low = lowest(&mesh, &two[1], &[FOOT_L, TOE_L, FOOT_R, TOE_R, HAND_R]);
                assert!(low > -1.3, "frame {i}: {low} under the floor");
            }
        }
    }

    #[test]
    fn a_blow_and_a_kneel_let_go_of_it_smoothly() {
        let (_, fit) = bodies().remove(1);
        let mut rest = Rest::first(anim::SIT);
        let sat = *run(&mut rest, &fit, anim::SIT, 1.0).last().unwrap();
        let first = run(&mut rest, &fit, anim::STAGGER, FRAME)[0];
        assert!((first.offset - sat.offset).length() < 4.0, "no jump");
        run(&mut rest, &fit, anim::STAGGER, 0.2);
        assert!(!rest.drawn(anim::STAGGER));
        // Who knelt is down already: he does not get up to sit down.
        run(&mut rest, &fit, anim::KNEEL, 0.5);
        let back = run(&mut rest, &fit, anim::SIT, 0.3);
        assert!((back.last().unwrap().offset - sat.offset).length() < 0.5);
    }

    /// It lives: the chest breathes and the head turns now and then, the hand stays where it is
    /// planted, and two who sat down together do not do it together.
    #[test]
    fn a_body_at_rest_breathes_and_looks_about_on_a_planted_hand() {
        let (_, fit) = bodies().remove(1);
        let at = |t: f32, seed: f32| fit.resting(1.0, t, seed, false, &Ground::LEVEL);
        let palm = joint(&fit, &at(0.0, 0.0), HAND_R);
        let laid = joint(&fit, &at(0.0, 0.0), HAND_L);
        let yaw = |p: &Pose| {
            let skin = skin_matrices(&fit.pivots, fit.mask, p);
            let ahead = skin[HEAD].transform_vector3(Vec3::X);
            ahead.y.atan2(ahead.x).to_degrees()
        };
        let looks: Vec<f32> = (0..600).map(|k| yaw(&at(k as f32 * 0.1, 0.0))).collect();
        let (least, most) = looks
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(*y), b.max(*y)));
        assert!(most - least > 20.0 && most < 45.0 && least > -45.0);
        let still = looks
            .windows(2)
            .filter(|w| (w[1] - w[0]).abs() < 0.25)
            .count();
        assert!(still > 300, "the head is still for half the time: {still}");
        // Nothing comes round in ten seconds.
        let again = (0..500).map(|k| (looks[k] - looks[k + 100]).abs());
        assert!(again.fold(0.0f32, f32::max) > 10.0);
        for k in 0..600 {
            let p = at(k as f32 * 0.1, 0.0);
            let slid = joint(&fit, &p, HAND_R).distance(palm);
            assert!(slid < 0.35, "the planted hand slides {slid}");
            let slid = joint(&fit, &p, HAND_L).distance(laid);
            assert!(slid < 0.35, "the hand slides {slid} on the knee");
        }
        assert_ne!(at(5.0, 0.0), at(5.0, 7.3));
    }

    /// What hangs down a standing back is laid across a sitting one.
    #[test]
    fn a_long_blade_on_the_back_stays_out_of_the_ground() {
        let blade = (Vec3::new(-14.0, -1.0, -3.0), Vec3::new(46.0, 1.0, 3.0));
        let low = |m: &Mat4| {
            let ends = [blade.0, blade.1, Vec3::new(blade.1.x, 0.0, 0.0)];
            let ends = ends.map(|p| m.transform_point3(p).z);
            ends.into_iter().fold(f32::MAX, f32::min)
        };
        for (_, fit) in bodies() {
            let p = fit.resting(1.0, 0.0, 0.0, false, &Ground::LEVEL);
            let skin = skin_matrices(&fit.pivots, fit.mask, &p);
            let before = crate::pose::prop_attach_back(&fit.pivots, &skin);
            assert!(low(&before) < 0.0, "it would stand in the floor");
            for left in [false, true] {
                let at = attach_back(&fit.pivots, &skin, blade, left, &Ground::LEVEL);
                assert!(low(&at) > 0.0, "left {left}: {}", low(&at));
                assert!((at.determinant() - 1.0).abs() < 1e-3);
            }
            // A dagger needs no turn: it hangs as it does on a standing back.
            let dagger = (Vec3::new(-3.0, -1.0, -1.0), Vec3::new(8.0, 1.0, 1.0));
            let at = attach_back(&fit.pivots, &skin, dagger, false, &Ground::LEVEL);
            assert!(at.abs_diff_eq(before, 1e-4));
        }
    }

    /// The animator's own stances: SIT is this pose, KNEEL the one a sitting body had until
    /// 2026-12-25, to the degree.
    #[test]
    fn to_sit_is_to_rest_and_to_kneel_is_what_sitting_was() {
        let pose = |state: u8| {
            crate::anim::pose(&crate::anim::AnimInput {
                state,
                hips_z: 29.0,
                ..Default::default()
            })
        };
        let knee = |p: &Pose, b: usize| p.rot[b].angle_between(Quat::IDENTITY).to_degrees();
        let kneel = pose(anim::KNEEL);
        assert!((knee(&kneel, SHIN_L) - 120.0).abs() < 0.1);
        assert!((knee(&kneel, SHIN_R) - 115.0).abs() < 0.1);
        assert!((kneel.offset.z + 29.0 * 0.78).abs() < 1e-3);
        let sit = pose(anim::SIT);
        assert!(knee(&sit, SHIN_L) < 35.0 && knee(&sit, SHIN_R) > 80.0);
        assert_eq!(sit, pose(anim::RISE));
    }
}
