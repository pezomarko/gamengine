//! The left hand of a filmed body on its weapon. The clip has both hands where his were, on the
//! rig it was made for; another body's arms are a little longer or shorter, and its left hand
//! would hold air by so much. Nothing here is chosen anew in a frame: what goes in smoothly comes
//! out smoothly.

use glam::{Mat4, Quat, Vec3};
use gm_model::grip::{Grip, Rig};
use gm_model::rig::bone;
use gm_model::{BONES, Pose, skin_matrices};

use super::bodies::Body;

/// So often the weapon comes to a left arm that is too short for it.
const PULLS: usize = 3;
/// How much an elbow's hanging counts beside where it is, units.
const HANGS: f32 = 1.5;
/// An arm is never quite straight.
const STRAIGHT: f32 = 0.998;

fn turn_of(m: &Mat4) -> Quat {
    Quat::from_mat4(m).normalize()
}

/// Where the joints of an arm are, and how its bones lie.
struct Arm {
    bones: [usize; 3],
    root: Quat,
    /// Which way an elbow hangs that is on no side of its arm: down and out.
    hangs: Vec3,
    turns: [Quat; 3],
    at: [Vec3; 3],
}

impl Arm {
    fn of(rig: &Rig<'_>, skin: &[Mat4; BONES], left: bool) -> Arm {
        let out = if left { 1.0 } else { -1.0 };
        let (root, bones) = match left {
            true => (
                bone::CLAVICLE_L,
                [bone::UPPER_ARM_L, bone::FOREARM_L, bone::HAND_L],
            ),
            false => (
                bone::CLAVICLE_R,
                [bone::UPPER_ARM_R, bone::FOREARM_R, bone::HAND_R],
            ),
        };
        Arm {
            bones,
            root: turn_of(&skin[root]),
            hangs: skin[bone::CHEST].transform_vector3(Vec3::new(0.0, out * 0.5, -1.0)),
            turns: bones.map(|b| turn_of(&skin[b])),
            at: bones.map(|b| skin[b].transform_point3(rig.pivots[b])),
        }
    }

    fn lengths(&self) -> (f32, f32) {
        let [shoulder, elbow, wrist] = self.at;
        (shoulder.distance(elbow), elbow.distance(wrist))
    }

    /// The arm bent so that its wrist is at `to`, or as near as it reaches: the elbow on the side
    /// it is on, the hand turned as it is.
    fn bend(&self, pose: &mut Pose, to: Vec3) {
        let [shoulder, elbow, wrist] = self.at;
        let (upper, fore) = self.lengths();
        let way = (to - shoulder).normalize_or(Vec3::X);
        let far = shoulder.distance(to);
        let far = far.clamp((upper - fore).abs() + 0.1, (upper + fore) * STRAIGHT);
        // (An elbow on the line from the shoulder to the wrist is on no side of it, and would leap
        // from the one to the other.)
        let side = elbow - shoulder + self.hangs * HANGS;
        let side = (side - way * side.dot(way)).normalize_or(way.any_orthonormal_vector());
        let along = (upper * upper - fore * fore + far * far) / (2.0 * far);
        let bent = way * along + side * (upper * upper - along * along).max(0.0).sqrt();
        let turned = |from: Vec3, to: Vec3, q: Quat| {
            let (from, to) = (from.normalize_or(Vec3::X), to.normalize_or(Vec3::X));
            (Quat::from_rotation_arc(from, to) * q).normalize()
        };
        let first = turned(elbow - shoulder, bent, self.turns[0]);
        let second = turned(wrist - elbow, way * far - bent, self.turns[1]);
        let [a, b, c] = self.bones;
        pose.rot[a] = (self.root.inverse() * first).normalize();
        pose.rot[b] = (first.inverse() * second).normalize();
        pose.rot[c] = (second.inverse() * self.turns[2]).normalize();
    }
}

/// The left hand of a right-handed body brought to its place on the weapon by `weight`; where its
/// arm is too short, the right one brings the weapon nearer.
pub fn both_on(pose: &mut Pose, body: &Body, grip: &Grip, weight: f32) {
    let Some(second) = grip.second.filter(|_| !grip.left) else {
        return;
    };
    let rig = body.rig();
    for pull in 0..=PULLS {
        let skin = skin_matrices(rig.pivots, rig.mask, pose);
        let place = Vec3::new(grip.palm + second.at, second.off, 0.0);
        let place = grip.attach(false, &rig, &skin).transform_point3(place);
        // (The haft lies on the palm: its middle is so much out of it.)
        let palm = skin[bone::PROP_L].transform_point3(rig.pivots[bone::PROP_L])
            + skin[bone::HAND_L].transform_vector3(rig.seat(true, second.radius));
        let left = Arm::of(&rig, &skin, true);
        let to = left.at[2] + (place - palm) * weight;
        let (upper, fore) = left.lengths();
        let short = left.at[0].distance(to) - (upper + fore) * STRAIGHT;
        if short <= 0.01 || pull == PULLS {
            return left.bend(pose, to);
        }
        let right = Arm::of(&rig, &skin, false);
        let way = (left.at[0] - to).normalize_or(Vec3::ZERO);
        right.bend(pose, right.at[2] + way * short);
    }
}
