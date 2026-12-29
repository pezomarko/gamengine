//! A body set by its joints (LOOK.md 6.9, "A guard by hand"): the points on it, and what of it
//! follows when one is dragged or turned. One thing leads and the rest follows in a fixed order:
//! the feet stay where they stand, the head goes on looking where it looks, the weapon goes along
//! with the shoulders and keeps its direction, and the left hand stays on it. Everything is solved
//! from the pose at the press, never from the last frame's: back where it began is where it was.

use glam::{EulerRot, Mat4, Quat, Vec3};
use gm_model::grip::{Grip, Rig};
use gm_model::reach::{Chain, Limb, PULLS, both_on, second_place};
use gm_model::rig::bone;
use gm_model::{BONES, Pose, skin_matrices};

use super::bodies::CM;

/// What can be taken hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    Hips,
    Spine,
    Chest,
    Neck,
    Head,
    /// Of the left side, or of the right.
    Shoulder(bool),
    Elbow(bool),
    Hand(bool),
    Knee(bool),
    Foot(bool),
    /// The weapon's far end.
    Tip,
}

/// How far a bone of the trunk turns against the one under it, degrees: a little more than a
/// back's own. A pose that begins beyond it may stay there and goes no farther.
const BENDS: f32 = 50.0;
/// And a shoulder.
const SHRUGS: f32 = 40.0;
/// Of a turn at the chest's point the spine takes this share.
const SPINE_S: f32 = 0.4;
/// So often a stretch is halved towards the last place that both arms reach.
const HALVINGS: usize = 8;
/// A foot let go of this near the floor stands on it, units (2 cm); one that is told to be lifted
/// is higher than twice that.
const LANDS: f32 = 0.64;
/// The least there is between the two hands on a weapon, units.
const HANDS: f32 = 1.8;

const REACHED: &str = "Both arms end here: the weapon goes no farther. Drag the chest or a \
                       shoulder that way first, or slide the left hand along it.";

impl Joint {
    pub const ALL: [Joint; 16] = [
        Joint::Hips,
        Joint::Spine,
        Joint::Chest,
        Joint::Neck,
        Joint::Head,
        Joint::Shoulder(true),
        Joint::Shoulder(false),
        Joint::Elbow(true),
        Joint::Elbow(false),
        Joint::Hand(true),
        Joint::Hand(false),
        Joint::Knee(true),
        Joint::Knee(false),
        Joint::Foot(true),
        Joint::Foot(false),
        Joint::Tip,
    ];

    /// Its key (a widget's id) and what it is called in a sentence.
    pub fn named(self) -> (&'static str, &'static str) {
        match self {
            Joint::Hips => ("hips", "hips"),
            Joint::Spine => ("spine", "lower back"),
            Joint::Chest => ("chest", "chest"),
            Joint::Neck => ("neck", "neck"),
            Joint::Head => ("head", "head"),
            Joint::Shoulder(true) => ("shoulder_l", "left shoulder"),
            Joint::Shoulder(false) => ("shoulder_r", "right shoulder"),
            Joint::Elbow(true) => ("elbow_l", "left elbow"),
            Joint::Elbow(false) => ("elbow_r", "right elbow"),
            Joint::Hand(true) => ("hand_l", "left hand"),
            Joint::Hand(false) => ("hand_r", "right hand"),
            Joint::Knee(true) => ("knee_l", "left knee"),
            Joint::Knee(false) => ("knee_r", "right knee"),
            Joint::Foot(true) => ("foot_l", "left foot"),
            Joint::Foot(false) => ("foot_r", "right foot"),
            Joint::Tip => ("tip", "weapon's end"),
        }
    }

    /// It is pulled to a place and its limb follows; the others turn where they are.
    pub fn pulls(self) -> bool {
        use Joint::{Foot, Hand, Hips, Tip};
        matches!(self, Hips | Hand(_) | Foot(_) | Tip)
    }

    /// The bone whose turn has numbers; a foot's are against the floor, not against its shin.
    fn turns(self) -> Option<usize> {
        Some(match self {
            Joint::Hips => bone::HIPS,
            Joint::Spine => bone::SPINE,
            Joint::Chest => bone::CHEST,
            Joint::Neck => bone::NECK,
            Joint::Head => bone::HEAD,
            Joint::Foot(true) => bone::FOOT_L,
            Joint::Foot(false) => bone::FOOT_R,
            _ => return None,
        })
    }

    fn is_the_trunk_s(self) -> bool {
        use Joint::{Chest, Head, Hips, Neck, Spine};
        matches!(self, Hips | Spine | Chest | Neck | Head)
    }
}

/// A body with its weapon as the hands have it.
#[derive(Clone, Copy)]
pub struct Tied<'a> {
    pub rig: Rig<'a>,
    pub grip: &'a Grip,
    /// The left hand is on the weapon, and where along it from the right one (none: the grip's).
    pub both: bool,
    pub along: Option<f32>,
}

/// A pose that came of a drag, and what is to be said of it at the point.
#[derive(Clone, Debug)]
pub struct Pulled {
    pub pose: Pose,
    pub along: Option<f32>,
    pub told: Option<String>,
}

/// What the hands do when the body under them moves.
#[derive(Clone, Copy, PartialEq)]
enum Hands {
    /// They go along with the shoulders, and the weapon keeps its direction.
    Go,
    /// They stay where they are.
    Stay,
}

fn turn_of(m: &Mat4) -> Quat {
    Quat::from_mat4(m).normalize()
}

fn arc(from: Vec3, to: Vec3) -> Quat {
    Quat::from_rotation_arc(from.normalize_or(Vec3::Z), to.normalize_or(Vec3::Z))
}

/// How far a turn is one, degrees.
fn size(q: Quat) -> f32 {
    2.0 * q.w.abs().min(1.0).acos().to_degrees()
}

impl<'a> Tied<'a> {
    fn skin(&self, pose: &Pose) -> [Mat4; BONES] {
        skin_matrices(self.rig.pivots, self.rig.mask, pose)
    }

    fn joint(&self, skin: &[Mat4; BONES], b: usize) -> Vec3 {
        skin[b].transform_point3(self.rig.pivots[b])
    }

    /// The hand the weapon is in.
    fn leads(&self) -> bool {
        self.grip.left
    }

    /// Whether the body has this point: a weapon's end only where there is one.
    pub fn has(&self, joint: Joint) -> bool {
        joint != Joint::Tip || self.grip.outline.hi > 4.0
    }

    /// Where a point is, in the body's space.
    pub fn place(&self, pose: &Pose, joint: Joint) -> Vec3 {
        let skin = self.skin(pose);
        let at = |b: usize| self.joint(&skin, b);
        match joint {
            Joint::Hips => at(bone::HIPS),
            Joint::Spine => at(bone::CHEST),
            Joint::Chest => at(bone::NECK),
            Joint::Neck => at(bone::HEAD),
            Joint::Head => {
                let up = Vec3::Z * (0.2 * self.rig.pivots[bone::HIPS].z);
                skin[bone::HEAD].transform_point3(self.rig.pivots[bone::HEAD] + up)
            }
            Joint::Shoulder(left) => at(Limb::arm(left).bones().1[0]),
            Joint::Elbow(left) => at(Limb::arm(left).bones().1[1]),
            Joint::Hand(true) => at(bone::PROP_L),
            Joint::Hand(false) => at(bone::PROP_R),
            Joint::Knee(left) => at(Limb::leg(left).bones().1[1]),
            Joint::Foot(left) => at(Limb::leg(left).bones().1[2]),
            Joint::Tip => {
                let to = self.grip.attach(self.leads(), &self.rig, &skin);
                to.transform_point3(Vec3::X * self.grip.outline.hi)
            }
        }
    }

    /// A bone turned by `by`, a turn in the body's space, no farther than a body bends; whether it
    /// was stopped.
    fn turn(&self, pose: &mut Pose, was: &Pose, b: usize, by: Quat) -> bool {
        let skin = self.skin(pose);
        let whole = turn_of(&skin[b]);
        let under = whole * pose.rot[b].inverse();
        let to = (under.inverse() * by * whole).normalize();
        let shoulder = matches!(b, bone::CLAVICLE_L | bone::CLAVICLE_R);
        let most = if shoulder { SHRUGS } else { BENDS }.max(size(was.rot[b]) + 0.01);
        pose.rot[b] = to;
        if b == bone::HIPS || size(to) <= most {
            return false;
        }
        // (The last of the way from where it was that is within it.)
        let (mut near, mut far) = (0.0, 1.0);
        for _ in 0..HALVINGS {
            let middle = (near + far) * 0.5;
            match size(was.rot[b].slerp(to, middle)) <= most {
                true => near = middle,
                false => far = middle,
            }
        }
        pose.rot[b] = was.rot[b].slerp(to, near).normalize();
        true
    }

    /// The rest of the body after what leads was moved: feet, head, hands. How far the left hand is
    /// left short of the weapon, units.
    fn follow(&self, was: &Pose, now: &mut Pose, joint: Joint, hands: Hands) -> f32 {
        let before = self.skin(was);
        if joint == Joint::Hips {
            for limb in [Limb::LegL, Limb::LegR] {
                let stood = Chain::of(&self.rig, &before, limb);
                let leg = Chain::of(&self.rig, &self.skin(now), limb);
                leg.bend(now, stood.at[2], stood.end());
            }
        }
        if joint.is_the_trunk_s() && joint != Joint::Head {
            // (The neck gives half of what it was carried round by, the head all of it.)
            for (b, share) in [(bone::NECK, 0.5), (bone::HEAD, 1.0)] {
                if (joint, b) != (Joint::Neck, bone::NECK) {
                    let skin = self.skin(now);
                    let (carried, looked) = (turn_of(&skin[b]), turn_of(&before[b]));
                    let under = carried * now.rot[b].inverse();
                    let to = carried.slerp(looked, share);
                    now.rot[b] = (under.inverse() * to).normalize();
                }
            }
        }
        let after = self.skin(now);
        let shoulders = |skin: &[Mat4; BONES]| {
            let [l, r] = [bone::UPPER_ARM_L, bone::UPPER_ARM_R].map(|b| self.joint(skin, b));
            ((l + r) * 0.5, (l - r).y.atan2((l - r).x))
        };
        let ((from, faced), (to, faces)) = (shoulders(&before), shoulders(&after));
        let round = Quat::from_rotation_z(faces - faced);
        for limb in [Limb::ArmL, Limb::ArmR] {
            let held = Chain::of(&self.rig, &before, limb);
            let arm = Chain::of(&self.rig, &self.skin(now), limb);
            let (at, end) = match hands {
                Hands::Go => (to + round * (held.at[2] - from), round * held.end()),
                Hands::Stay => (held.at[2], held.end()),
            };
            arm.bend(now, at, end.normalize());
        }
        match self.both {
            true => both_on(now, &self.rig, self.grip, self.along, 1.0, PULLS),
            false => 0.0,
        }
    }

    /// How far the arms are short of the weapon moved so, units; and the pose.
    fn weapon_to(&self, was: &Pose, by: Vec3, round: Quat, about: Vec3) -> (f32, Pose) {
        let (skin, mut now) = (self.skin(was), *was);
        let mut short = 0.0f32;
        for left in [self.leads(), !self.leads()] {
            if left != self.leads() && !self.both {
                break;
            }
            let arm = Chain::of(&self.rig, &skin, Limb::arm(left));
            let to = about + round * (arm.at[2] - about) + by;
            short = short.max(arm.short(to));
            arm.bend(&mut now, to, (round * arm.end()).normalize());
        }
        if self.both {
            short = short.max(both_on(&mut now, &self.rig, self.grip, self.along, 1.0, 0));
        }
        (short, now)
    }

    /// The weapon moved by what `way` says of a share of it, as far as both arms go with it.
    fn weapon(&self, was: &Pose, way: impl Fn(f32) -> (Vec3, Quat, Vec3)) -> Pulled {
        let at = |share: f32| {
            let (by, round, about) = way(share);
            self.weapon_to(was, by, round, about)
        };
        // (An arm that is short as it is may be so much.)
        let may = at(0.0).0 + 0.05;
        let whole = at(1.0);
        if whole.0 <= may {
            return self.said(whole.1, None);
        }
        let (mut near, mut far, mut best) = (0.0, 1.0, *was);
        for _ in 0..HALVINGS {
            let middle = (near + far) * 0.5;
            let (short, pose) = at(middle);
            match short <= may {
                true => (near, best) = (middle, pose),
                false => far = middle,
            }
        }
        self.said(best, Some(REACHED.into()))
    }

    fn said(&self, pose: Pose, told: Option<String>) -> Pulled {
        Pulled {
            pose,
            along: self.along,
            told,
        }
    }

    /// The hips let down until both legs reach the feet that stand, by how much; nothing where they
    /// are too far aside for that.
    fn sinks(&self, was: &Pose, now: &Pose) -> Option<f32> {
        let (before, after) = (self.skin(was), self.skin(now));
        let mut down = 0.0f32;
        for limb in [Limb::LegL, Limb::LegR] {
            let leg = Chain::of(&self.rig, &before, limb);
            let hip = self.joint(&after, limb.bones().1[0]);
            let (foot, most) = (leg.at[2], leg.most().max(leg.at[0].distance(leg.at[2])));
            let aside = (hip - foot).truncate().length_squared();
            let high = (most * most - aside).max(0.0).sqrt();
            if aside > most * most * 0.8 {
                return None;
            }
            down = down.max(hip.z - foot.z - high);
        }
        Some(down)
    }

    fn hips(&self, was: &Pose, by: Vec3, round: Quat) -> Pulled {
        let at = |share: f32| {
            let mut now = *was;
            now.offset += by * share;
            now.rot[bone::HIPS] = (round * was.rot[bone::HIPS]).normalize();
            self.sinks(was, &now).map(|down| {
                now.offset.z -= down;
                (now, down)
            })
        };
        let steps = (0..=16).rev().map(|i| i as f32 / 16.0);
        let Some((mut now, down)) = steps.filter_map(at).next() else {
            return self.said(*was, None);
        };
        let short = self.follow(was, &mut now, Joint::Hips, Hands::Go);
        let told = (down > 0.3).then(|| {
            "The legs are straight: the hips sink so that both feet stay down. Drag a foot nearer \
             first."
                .to_string()
        });
        self.said(now, told.or_else(|| short_of_it(short)))
    }

    /// A point dragged to `to`, and turned about its own length by `round`, radians.
    pub fn pull(&self, was: &Pose, joint: Joint, to: Vec3, round: f32) -> Pulled {
        let from = self.place(was, joint);
        let mut now = *was;
        let about = |axis: Vec3| Quat::from_axis_angle(axis.normalize_or(Vec3::Z), round);
        match joint {
            Joint::Hips => self.hips(was, to - from, about(Vec3::Z)),
            Joint::Spine | Joint::Chest | Joint::Neck | Joint::Head => {
                let mut stops = false;
                // (The chest turns about a place of its own: what is left of the way is gone again.)
                for step in 0..4 {
                    let skin = self.skin(&now);
                    let (b, share) = match joint {
                        Joint::Chest => (bone::SPINE, SPINE_S),
                        Joint::Spine => (bone::SPINE, 1.0),
                        Joint::Neck => (bone::NECK, 1.0),
                        _ => (bone::HEAD, 1.0),
                    };
                    let foot = self.joint(&skin, b);
                    let is = self.place(&now, joint) - foot;
                    let turned = arc(is, to - foot);
                    let turned = if step == 0 {
                        about(to - foot) * turned
                    } else {
                        turned
                    };
                    let part = |share: f32| Quat::IDENTITY.slerp(turned, share);
                    stops |= self.turn(&mut now, was, b, part(share));
                    if joint == Joint::Chest {
                        stops |= self.turn(&mut now, was, bone::CHEST, part(1.0 - share));
                    }
                }
                let short = self.follow(was, &mut now, joint, Hands::Go);
                let told = stops.then(|| stopped(joint));
                self.said(now, told.or_else(|| short_of_it(short)))
            }
            Joint::Shoulder(left) => {
                let b = Limb::arm(left).bones().0;
                let foot = self.joint(&self.skin(was), b);
                let by = about(to - foot) * arc(from - foot, to - foot);
                let stops = self.turn(&mut now, was, b, by);
                let short = self.follow(was, &mut now, joint, Hands::Stay);
                let told = stops.then(|| stopped(joint));
                self.said(now, told.or_else(|| short_of_it(short)))
            }
            Joint::Elbow(left) | Joint::Knee(left) => {
                let limb = match joint {
                    Joint::Elbow(_) => Limb::arm(left),
                    _ => Limb::leg(left),
                };
                Chain::of(&self.rig, &self.skin(was), limb).swing(&mut now, to);
                self.said(now, None)
            }
            Joint::Hand(left) if left == self.leads() => {
                let skin = self.skin(was);
                let arm = Chain::of(&self.rig, &skin, Limb::arm(left));
                let axis = arm.at[2] - arm.at[1];
                self.weapon(was, |share| {
                    let round = Quat::IDENTITY.slerp(about(axis), share);
                    ((to - from) * share, round, from)
                })
            }
            Joint::Hand(left) if self.both => self.slid(was, left, to),
            Joint::Hand(left) => {
                let arm = Chain::of(&self.rig, &self.skin(was), Limb::arm(left));
                let end = about(arm.at[2] - arm.at[1]) * arm.end();
                let wrist = arm.at[2] + (to - from);
                arm.bend(&mut now, wrist, end.normalize());
                let words = "The arm is straight: it goes no farther. Drag the chest or the \
                             shoulder that way.";
                let told = (arm.short(wrist) > 0.3).then(|| words.to_string());
                self.said(now, told)
            }
            Joint::Tip => {
                let fist = self.place(was, Joint::Hand(self.leads()));
                self.weapon(was, |share| {
                    let to = from.lerp(to, share);
                    let round = Quat::IDENTITY.slerp(about(to - fist), share);
                    (Vec3::ZERO, round * arc(from - fist, to - fist), fist)
                })
            }
            Joint::Foot(left) => {
                let limb = Limb::leg(left);
                let leg = Chain::of(&self.rig, &self.skin(was), limb);
                let floor = self.rig.pivots[limb.bones().1[2]].z;
                let mut to = to;
                if to.z < floor + LANDS {
                    to.z = floor;
                }
                let end = about(Vec3::Z) * leg.end();
                leg.bend(&mut now, to, end.normalize());
                let words = "The leg is straight: the foot goes no farther. Drag the hips lower or \
                             that way.";
                let told = (leg.short(to) > 0.3).then(|| words.to_string());
                self.said(now, told)
            }
        }
    }

    /// The second hand slid along the weapon to where it is nearest to `to`.
    fn slid(&self, was: &Pose, left: bool, to: Vec3) -> Pulled {
        let (skin, o) = (self.skin(was), self.grip.outline);
        let attach = self.grip.attach(self.leads(), &self.rig, &skin);
        let palm = self.grip.palm;
        let Some((_, now)) = second_place(&self.rig, &skin, self.grip, self.along) else {
            return self.said(*was, None);
        };
        let on = |p: Vec3| attach.inverse().transform_point3(p).x - palm;
        let (is, from) = (on(now), on(self.place(was, Joint::Hand(left))));
        // (On the side of the other hand that it is on, and not on that hand.)
        let wanted = (is + on(to) - from).clamp(o.lo - palm, o.hi - palm);
        let wanted = if wanted.abs() < HANDS {
            HANDS.copysign(if wanted == 0.0 { is } else { wanted })
        } else {
            wanted
        };
        let at = |along: f32| {
            let mut pose = *was;
            let short = both_on(&mut pose, &self.rig, self.grip, Some(along), 1.0, 0);
            (short, pose)
        };
        let may = at(is).0 + 0.05;
        let (mut near, mut far) = (is, wanted);
        let mut told = None;
        if at(wanted).0 > may {
            for _ in 0..HALVINGS {
                let middle = (near + far) * 0.5;
                match at(middle).0 <= may {
                    true => near = middle,
                    false => far = middle,
                }
            }
            told = Some(
                "The left arm is straight: the hand slides no farther. Bring the weapon nearer \
                 with the right hand first."
                    .to_string(),
            );
        } else {
            near = wanted;
        }
        Pulled {
            pose: at(near).1,
            along: Some(near),
            told,
        }
    }

    /// The numbers of a joint: bent forward, turned to its left, leaned to its right, degrees.
    pub fn angles(&self, pose: &Pose, joint: Joint) -> Option<[f32; 3]> {
        let b = joint.turns()?;
        let q = match joint {
            Joint::Foot(_) => turn_of(&self.skin(pose)[b]),
            _ => pose.rot[b],
        };
        let (turn, bend, lean) = q.to_euler(EulerRot::ZYX);
        Some([bend, turn, lean].map(f32::to_degrees))
    }

    /// A joint turned to such numbers.
    pub fn turned(&self, was: &Pose, joint: Joint, to: [f32; 3]) -> Pulled {
        let Some(b) = joint.turns() else {
            return self.said(*was, None);
        };
        let [bend, turn, lean] = to.map(f32::to_radians);
        let q = Quat::from_euler(EulerRot::ZYX, turn, bend, lean);
        if joint == Joint::Hips {
            return self.hips(was, Vec3::ZERO, q * was.rot[b].inverse());
        }
        let mut now = *was;
        let whole = turn_of(&self.skin(was)[b]);
        if let Joint::Foot(left) = joint {
            Chain::of(&self.rig, &self.skin(was), Limb::leg(left)).bend(
                &mut now,
                self.place(was, joint),
                q,
            );
            return self.said(now, None);
        }
        let under = whole * was.rot[b].inverse();
        let stops = self.turn(&mut now, was, b, under * q * whole.inverse());
        let short = self.follow(was, &mut now, joint, Hands::Go);
        let told = stops.then(|| stopped(joint));
        self.said(now, told.or_else(|| short_of_it(short)))
    }

    /// A joint as another pose has it, and the rest following it.
    pub fn as_in(&self, was: &Pose, other: &Pose, along: Option<f32>, joint: Joint) -> Pulled {
        let mut now = *was;
        let mut take = |bones: &[usize]| bones.iter().for_each(|b| now.rot[*b] = other.rot[*b]);
        let arms = [Limb::ArmL, Limb::ArmR].map(|l| l.bones().1);
        match joint {
            Joint::Hips => {
                let mut to = *was;
                to.offset = other.offset;
                let round = other.rot[bone::HIPS] * was.rot[bone::HIPS].inverse();
                return self.hips(was, to.offset - was.offset, round);
            }
            Joint::Chest => take(&[bone::SPINE, bone::CHEST]),
            Joint::Spine | Joint::Neck | Joint::Head => {
                take(&joint.turns().map_or(vec![], |b| vec![b]));
            }
            Joint::Shoulder(left) => take(&[Limb::arm(left).bones().0]),
            Joint::Elbow(left) => {
                let limb = Limb::arm(left);
                let place = Chain::of(&self.rig, &self.skin(other), limb).at[1];
                Chain::of(&self.rig, &self.skin(was), limb).swing(&mut now, place);
                return self.said(now, None);
            }
            Joint::Knee(left) | Joint::Foot(left) => {
                let limb = Limb::leg(left);
                let there = Chain::of(&self.rig, &self.skin(other), limb);
                Chain::of(&self.rig, &self.skin(was), limb).bend(
                    &mut now,
                    there.at[2],
                    there.end(),
                );
                Chain::of(&self.rig, &self.skin(&now), limb).swing(&mut now, there.at[1]);
                return self.said(now, None);
            }
            Joint::Hand(_) | Joint::Tip => {
                take(&arms.concat());
                let tied = Tied { along, ..*self };
                let short = match self.both {
                    true => both_on(&mut now, &self.rig, self.grip, along, 1.0, PULLS),
                    false => 0.0,
                };
                return tied.said(now, short_of_it(short));
            }
        }
        let hands = match joint {
            Joint::Shoulder(_) => Hands::Stay,
            _ => Hands::Go,
        };
        let short = self.follow(was, &mut now, joint, hands);
        self.said(now, short_of_it(short))
    }

    /// The trunk and the legs of another pose, the weapon before the shoulders as it was.
    pub fn standing_as(&self, was: &Pose, stands: &Pose) -> Pulled {
        let mut now = *was;
        now.offset = stands.offset;
        for b in 0..BONES {
            let arms = [Limb::ArmL, Limb::ArmR].iter();
            if arms.flat_map(|l| l.bones().1).all(|a| a != b) {
                now.rot[b] = stands.rot[b];
            }
        }
        let short = self.follow(was, &mut now, Joint::Head, Hands::Go);
        self.said(now, short_of_it(short))
    }

    /// What there is to say of a pose as it stands, at the point it is of.
    pub fn told(&self, pose: &Pose) -> Vec<(Joint, String)> {
        let (skin, mut out) = (self.skin(pose), Vec::new());
        if self.both
            && let Some((palm, place)) = second_place(&self.rig, &skin, self.grip, self.along)
        {
            let far = palm.distance(place);
            if far > 0.6 {
                let words = format!(
                    "The left hand is {:.0} cm short of the weapon. Drag the right hand nearer, or \
                     turn the chest to the right.",
                    far * CM
                );
                out.push((Joint::Hand(true), words));
            }
        }
        for left in [true, false] {
            let foot = Limb::leg(left).bones().1[2];
            let high = self.joint(&skin, foot).z - self.rig.pivots[foot].z;
            if high > LANDS * 3.0 {
                let words = format!(
                    "This foot is {:.0} cm off the floor. Drag it down: near the floor it lands by \
                     itself.",
                    high * CM
                );
                out.push((Joint::Foot(left), words));
            }
        }
        out
    }
}

fn stopped(joint: Joint) -> String {
    match joint {
        Joint::Shoulder(_) => "A shoulder goes no farther. Drag the chest that way.",
        Joint::Spine => "The lower back bends no farther. Drag the chest or the hips too.",
        Joint::Chest => "The back bends no farther. Drag the hips that way too.",
        _ => "It turns no farther. Drag the chest that way too.",
    }
    .into()
}

fn short_of_it(short: f32) -> Option<String> {
    (short > 0.6).then(|| {
        "The left arm is too short for this: its hand is off the weapon. Drag the right hand nearer."
            .to_string()
    })
}
