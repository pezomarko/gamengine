//! A limb bent to a place: the two bones of an arm or of a leg, for whoever sets a body by hand or
//! brings a hand to a weapon (the pose bench, LOOK.md 6.9). An elbow and a knee stay on the side
//! they are on; nothing is chosen anew in a frame, so what goes in smoothly comes out smoothly.
//! (The game's own solver, `grip`, puts an elbow where a rule has it.)

use glam::{Mat4, Quat, Vec3};

use crate::grip::{Grip, Rig, turn_of};
use crate::pose::{Pose, grip_left, grip_right, skin_matrices};
use crate::rig::{BONES, bone};

/// How much an elbow's hanging counts beside where it is, units: whole where it is on the line
/// from the shoulder to the wrist, nothing where it stands `OUT` units off it.
const HANGS: f32 = 1.5;
const OUT: f32 = 3.0;
/// A limb is never quite straight.
const STRAIGHT: f32 = 0.998;
/// So often the weapon may come to a left arm that is too short for it.
pub const PULLS: usize = 3;
/// Off its place by less than the first it is left there, by more than the second it is brought
/// whole, units (a millimetre, a centimetre).
const NEAR: (f32, f32) = (0.03, 0.32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    ArmL,
    ArmR,
    LegL,
    LegR,
}

impl Limb {
    pub const fn arm(left: bool) -> Limb {
        if left { Limb::ArmL } else { Limb::ArmR }
    }

    pub const fn leg(left: bool) -> Limb {
        if left { Limb::LegL } else { Limb::LegR }
    }

    /// What it hangs on, and its three joints: where it begins, where it bends, its hand or foot.
    pub const fn bones(self) -> (usize, [usize; 3]) {
        match self {
            Limb::ArmL => (
                bone::CLAVICLE_L,
                [bone::UPPER_ARM_L, bone::FOREARM_L, bone::HAND_L],
            ),
            Limb::ArmR => (
                bone::CLAVICLE_R,
                [bone::UPPER_ARM_R, bone::FOREARM_R, bone::HAND_R],
            ),
            Limb::LegL => (bone::HIPS, [bone::THIGH_L, bone::SHIN_L, bone::FOOT_L]),
            Limb::LegR => (bone::HIPS, [bone::THIGH_R, bone::SHIN_R, bone::FOOT_R]),
        }
    }
}

/// Where the joints of a limb are in a pose, and how its bones lie, in the body's space.
pub struct Chain {
    bones: [usize; 3],
    root: Quat,
    /// Which way a joint goes that is on no side of its limb: an elbow down and out, a knee ahead.
    hangs: Vec3,
    turns: [Quat; 3],
    pub at: [Vec3; 3],
}

impl Chain {
    pub fn of(rig: &Rig<'_>, skin: &[Mat4; BONES], limb: Limb) -> Chain {
        let (root, bones) = limb.bones();
        let hangs = match limb {
            Limb::ArmL => skin[bone::CHEST].transform_vector3(Vec3::new(0.0, 0.5, -1.0)),
            Limb::ArmR => skin[bone::CHEST].transform_vector3(Vec3::new(0.0, -0.5, -1.0)),
            Limb::LegL | Limb::LegR => skin[bone::HIPS].transform_vector3(Vec3::X),
        };
        Chain {
            bones,
            root: turn_of(&skin[root]),
            hangs,
            turns: bones.map(|b| turn_of(&skin[b])),
            at: bones.map(|b| skin[b].transform_point3(rig.pivots[b])),
        }
    }

    fn lengths(&self) -> (f32, f32) {
        let [first, middle, last] = self.at;
        (first.distance(middle), middle.distance(last))
    }

    /// How its hand or its foot is turned.
    pub fn end(&self) -> Quat {
        self.turns[2]
    }

    /// The farthest it reaches.
    pub fn most(&self) -> f32 {
        let (upper, fore) = self.lengths();
        (upper + fore) * STRAIGHT
    }

    /// How far beyond its reach a place is.
    pub fn short(&self, to: Vec3) -> f32 {
        (self.at[0].distance(to) - self.most()).max(0.0)
    }

    /// Its hand's (its foot's) end at `end` may go so far along `way` from there, units, and still be
    /// reached: from and to. Where no place of that line is within reach, the nearest one twice.
    pub fn span(&self, end: Vec3, way: Vec3) -> (f32, f32) {
        let off = end - self.at[0];
        let middle = -off.dot(way);
        let aside = (off + way * middle).length_squared();
        let most = self.most();
        let half = (most * most - aside).max(0.0).sqrt();
        (middle - half, middle + half)
    }

    /// The limb bent so that its hand (its foot) is at `to`, or as near as it reaches, and turned
    /// `end` in the body's space.
    pub fn bend(&self, pose: &mut Pose, to: Vec3, end: Quat) {
        let [first, middle, last] = self.at;
        let (upper, fore) = self.lengths();
        let way = (to - first).normalize_or(Vec3::X);
        let far = first.distance(to);
        let far = far.clamp((upper - fore).abs() + 0.1, self.most());
        // (It is on the side it is on now, seen from the line between the two ends, and goes round
        // with that line. One on the line is on no side of it, and would leap from the one to the
        // other.)
        let out = middle - first;
        let line = (last - first).normalize_or(way);
        let off = out - line * out.dot(line);
        let side = off + self.hangs * (HANGS * (1.0 - off.length() / OUT).max(0.0));
        let side = Quat::from_rotation_arc(line, way) * (side - line * side.dot(line));
        let side = (side - way * side.dot(way)).normalize_or(way.any_orthonormal_vector());
        let along = (upper * upper - fore * fore + far * far) / (2.0 * far);
        let bent = way * along + side * (upper * upper - along * along).max(0.0).sqrt();
        let turned = |from: Vec3, to: Vec3, q: Quat| {
            let (from, to) = (from.normalize_or(Vec3::X), to.normalize_or(Vec3::X));
            (Quat::from_rotation_arc(from, to) * q).normalize()
        };
        self.put(
            pose,
            turned(middle - first, bent, self.turns[0]),
            turned(last - middle, way * far - bent, self.turns[1]),
            end,
        );
    }

    /// The elbow (the knee) swung to where `to` is, about the line from one end of the limb to the
    /// other: both ends stay.
    pub fn swing(&self, pose: &mut Pose, to: Vec3) {
        let [first, middle, last] = self.at;
        let axis = (last - first).normalize_or(Vec3::Z);
        let off = |p: Vec3| (p - first) - axis * (p - first).dot(axis);
        let (from, to) = (off(middle), off(to));
        if from.length() < 0.05 || to.length() < 0.05 {
            return;
        }
        let angle = axis.dot(from.cross(to)).atan2(from.dot(to));
        let by = Quat::from_axis_angle(axis, angle);
        self.put(pose, by * self.turns[0], by * self.turns[1], self.turns[2]);
    }

    fn put(&self, pose: &mut Pose, first: Quat, second: Quat, end: Quat) {
        let [a, b, c] = self.bones;
        pose.rot[a] = (self.root.inverse() * first).normalize();
        pose.rot[b] = (first.inverse() * second).normalize();
        pose.rot[c] = (second.inverse() * end).normalize();
    }
}

/// How one pose has its hands on a weapon. Places are units from its model's origin; none: where its
/// grip has that hand. (A guard with the staff across the body holds it wider than a blow does.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Places {
    pub left: Option<f32>,
    pub right: Option<f32>,
    /// Where the pose itself has the hand that leads, where that is not its place: the hand is slid
    /// from there along the weapon when the pose is drawn, and the weapon stays.
    pub taken: Option<f32>,
    /// How far the left hand and the right one are turned over on the haft, degrees: nothing, or half
    /// round about the fingers, the one way or the other ([`turn_over`]).
    pub over: [f32; 2],
    /// The weapon stays where the pose has it. A hand whose arm is too short for its place is as near
    /// to it along the weapon as it reaches, and brings the weapon nowhere.
    pub stays: bool,
}

impl Places {
    pub fn of(&self, left: bool) -> Option<f32> {
        if left { self.left } else { self.right }
    }

    pub fn put(&mut self, left: bool, place: Option<f32>) {
        *(if left {
            &mut self.left
        } else {
            &mut self.right
        }) = place;
    }

    /// How far that hand is turned over, degrees.
    pub fn over_of(&self, left: bool) -> f32 {
        self.over[usize::from(!left)]
    }

    /// The weapon in the fist that leads it, there.
    pub fn grip(&self, grip: &Grip) -> Grip {
        let palm = self.of(grip.left).unwrap_or(grip.palm);
        // (The fist turned over, and the weapon in it as it was: the other end is at its thumb.)
        let over = if self.over_of(grip.left) == 0.0 {
            0.0
        } else {
            180.0
        };
        Grip {
            palm,
            turn: grip.turn + over,
            roll: grip.roll + over,
            ..*grip
        }
    }

    /// The same as the pose itself has it, before the hand is slid and turned over.
    pub fn as_taken(&self, grip: &Grip) -> Grip {
        let place = self.taken.or(self.of(grip.left));
        Grip {
            palm: place.unwrap_or(grip.palm),
            ..*grip
        }
    }

    /// Where the second hand is from the one that leads; none: where the grip has it, which is
    /// so many units from a leading hand that is where the grip has that one.
    pub fn along(&self, grip: &Grip, rig: &Rig<'_>) -> Option<f32> {
        let palm = self.of(grip.left);
        let own = || Some(grip.palm + grip.second?.along(rig, 0.0));
        let place = self.of(!grip.left).or_else(|| palm.and_then(|_| own()));
        Some(place? - palm.unwrap_or(grip.palm))
    }
}

/// A hand turned over on the haft in it: half round about its fingers, so that its thumb points to
/// the haft's other end and its palm lies on the other side. The forearm takes half of that, as in
/// the game's own solver; wrist and elbow stay. Turned back by as much it is what it was. `lies`: how
/// the haft is turned in that fist, degrees ([`Grip::turn`]; none of a second hand).
pub fn turn_over(pose: &mut Pose, rig: &Rig<'_>, left: bool, lies: f32, degrees: f32) {
    if degrees == 0.0 {
        return;
    }
    let [_, fore, hand] = Limb::arm(left).bones().1;
    let fist = turn_of(&if left { grip_left() } else { grip_right() });
    let fingers = fist * Quat::from_rotation_z(lies.to_radians()) * Vec3::Y;
    let along = (rig.pivots[hand] - rig.pivots[fore]).normalize_or(Vec3::Y);
    let half = (degrees * 0.5).copysign(degrees * along.dot(fingers));
    let twist = Quat::from_axis_angle(along, half.to_radians());
    // (By the sine and the cosine of half a round exactly: there and back is nothing.)
    let (sin, cos) = (degrees * 0.5).to_radians().sin_cos();
    let over = Quat::from_vec4((fingers.normalize_or(Vec3::Y) * sin).extend(cos));
    // (Whole turned back: the hand gives first what the forearm took.)
    let was = pose.rot[hand];
    pose.rot[fore] = (pose.rot[fore] * twist).normalize();
    pose.rot[hand] = (twist.inverse() * was * over).normalize();
}

/// Where on the weapon the second hand belongs, in the weapon's own space: `along` the haft from
/// the right one, units, or where the grip has it on this body.
pub fn second_at(rig: &Rig<'_>, grip: &Grip, along: Option<f32>) -> Option<Vec3> {
    let second = grip.second.filter(|_| !grip.left)?;
    let along = along.unwrap_or_else(|| second.along(rig, 0.0));
    Some(Vec3::new(grip.palm + along, second.off, 0.0))
}

/// Where the left palm is, and where a place of the weapon's space is in the body's.
pub fn palm_and(
    rig: &Rig<'_>,
    skin: &[Mat4; BONES],
    grip: &Grip,
    place: Vec3,
) -> Option<(Vec3, Vec3)> {
    let second = grip.second.filter(|_| !grip.left)?;
    let place = grip.attach(false, rig, skin).transform_point3(place);
    // (The haft lies on the palm: its middle is so much out of it.)
    let palm = skin[bone::PROP_L].transform_point3(rig.pivots[bone::PROP_L])
        + skin[bone::HAND_L].transform_vector3(rig.seat(true, second.radius));
    Some((palm, place))
}

/// Where the left palm is, and where on the weapon it belongs ([`second_at`]).
pub fn second_place(
    rig: &Rig<'_>,
    skin: &[Mat4; BONES],
    grip: &Grip,
    along: Option<f32>,
) -> Option<(Vec3, Vec3)> {
    palm_and(rig, skin, grip, second_at(rig, grip, along)?)
}

/// Where the left palm is in the weapon's own space.
pub fn palm_on(rig: &Rig<'_>, pose: &Pose, grip: &Grip) -> Option<Vec3> {
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let (palm, _) = palm_and(rig, &skin, grip, Vec3::ZERO)?;
    let to = grip.attach(false, rig, &skin).inverse();
    Some(to.transform_point3(palm))
}

/// The left hand of a right-handed body brought to its place on the weapon by `weight`, turned as
/// it is; where its arm is too short, the right one brings the weapon nearer, at the most `pulls`
/// times. How far short of its place it is left, units.
pub fn both_on(
    pose: &mut Pose,
    rig: &Rig<'_>,
    grip: &Grip,
    along: Option<f32>,
    weight: f32,
    pulls: usize,
) -> f32 {
    second_at(rig, grip, along).map_or(0.0, |at| brought_to(pose, rig, grip, at, weight, pulls))
}

/// The same to a place of the weapon's own space.
pub fn brought_to(
    pose: &mut Pose,
    rig: &Rig<'_>,
    grip: &Grip,
    at: Vec3,
    weight: f32,
    pulls: usize,
) -> f32 {
    if weight <= 0.0 {
        return 0.0;
    }
    for pull in 0..=pulls {
        let skin = skin_matrices(rig.pivots, rig.mask, pose);
        let Some((palm, place)) = palm_and(rig, &skin, grip, at) else {
            return 0.0;
        };
        let left = Chain::of(rig, &skin, Limb::ArmL);
        let to = left.at[2] + (place - palm) * weight;
        let short = left.short(to);
        if short <= 0.01 || pull == pulls {
            left.bend(pose, to, left.end());
            return short;
        }
        let right = Chain::of(rig, &skin, Limb::ArmR);
        let way = (left.at[0] - to).normalize_or(Vec3::ZERO);
        right.bend(pose, right.at[2] + way * short, right.end());
    }
    0.0
}

/// The same where the hand is there already but for a hair, as a movement that is played has it:
/// that arm is left as it is, elbow and all, and the farther the hand is off, the more is solved.
pub fn brought_near(
    pose: &mut Pose,
    rig: &Rig<'_>,
    grip: &Grip,
    at: Vec3,
    weight: f32,
    pulls: usize,
) -> f32 {
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let Some((palm, place)) = palm_and(rig, &skin, grip, at) else {
        return 0.0;
    };
    let share = ((palm.distance(place) - NEAR.0) / (NEAR.1 - NEAR.0)).clamp(0.0, 1.0);
    if share <= 0.0 {
        return 0.0;
    }
    let was = *pose;
    let short = brought_to(pose, rig, grip, at, weight, pulls);
    for limb in [Limb::ArmL, Limb::ArmR] {
        for b in limb.bones().1 {
            pose.rot[b] = was.rot[b].slerp(pose.rot[b], share).normalize();
        }
    }
    short
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grip::Hull;
    use crate::rig::{ALL_BONES, rest_pivots};
    use gm_core::vocab::ArchetypeFrame;

    fn at(rig: &Rig<'_>, pose: &Pose, limb: Limb) -> Chain {
        Chain::of(rig, &skin_matrices(rig.pivots, rig.mask, pose), limb)
    }

    /// A hand turned over has its thumb at the other end, its wrist where it was, and the weapon that
    /// is in it lies as it did once the grip is turned over with it; turned back it is what it was.
    #[test]
    fn a_hand_turns_over_and_the_weapon_lies_as_it_did() {
        let pivots = rest_pivots(ArchetypeFrame::Striker);
        let rig = Rig {
            pivots: &pivots,
            mask: ALL_BONES,
            hull: Hull::default(),
            hands: None,
        };
        let own = Grip {
            turn: 13.0,
            roll: -155.0,
            palm: 4.0,
            ..Grip::PLAIN
        };
        let mut pose = Pose::REST;
        pose.rot[bone::UPPER_ARM_R] = Quat::from_rotation_z(-0.7);
        pose.rot[bone::FOREARM_R] = Quat::from_rotation_x(0.6);
        pose.rot[bone::HAND_R] = Quat::from_rotation_y(0.4);
        let lay = |pose: &Pose, places: Places| {
            let skin = skin_matrices(&pivots, ALL_BONES, pose);
            turn_of(&places.grip(&own).attach(false, &rig, &skin))
        };
        for by in [180.0, -180.0] {
            let over = Places {
                over: [0.0, by],
                ..Places::default()
            };
            let mut now = pose;
            turn_over(&mut now, &rig, false, own.turn, by);
            let (was, is) = (lay(&pose, Places::default()), lay(&now, over));
            assert!(was.angle_between(is) < 2e-3, "{}", was.angle_between(is));
            let [a, b] = [&pose, &now].map(|p| at(&rig, p, Limb::ArmR));
            assert!(a.at[1].distance(b.at[1]) < 1e-3 && a.at[2].distance(b.at[2]) < 1e-3);
            let thumb = |q: Quat| q * Vec3::X;
            assert!(thumb(a.end()).dot(thumb(b.end())) < -0.8);
            turn_over(&mut now, &rig, false, own.turn, -by);
            for b in [bone::FOREARM_R, bone::HAND_R] {
                assert!(now.rot[b].angle_between(pose.rot[b]) < 2e-3);
            }
        }
    }

    /// What is within a limb's reach along a line, and no more.
    #[test]
    fn a_span_ends_where_the_limb_does() {
        let pivots = rest_pivots(ArchetypeFrame::Striker);
        let rig = Rig {
            pivots: &pivots,
            mask: ALL_BONES,
            hull: Hull::default(),
            hands: None,
        };
        let arm = at(&rig, &Pose::REST, Limb::ArmL);
        let place = arm.at[0] + Vec3::X * 5.0;
        let (lo, hi) = arm.span(place, Vec3::Z);
        for (d, short) in [(lo, false), (hi, false), (lo - 0.5, true), (hi + 0.5, true)] {
            assert_eq!(arm.short(place + Vec3::Z * d) > 0.01, short, "{d}");
        }
        let (lo, hi) = arm.span(arm.at[0] + Vec3::X * 500.0 + Vec3::Z * 3.0, Vec3::Z);
        assert!(lo == hi && (lo + 3.0).abs() < 1e-3);
    }

    /// A limb goes where it is told, its end turned as it is told, and a joint that is bent does
    /// not creep when the same is asked again and again.
    #[test]
    fn a_limb_reaches_and_does_not_creep() {
        let pivots = rest_pivots(ArchetypeFrame::Striker);
        let rig = Rig {
            pivots: &pivots,
            mask: ALL_BONES,
            hull: Hull::default(),
            hands: None,
        };
        for limb in [Limb::ArmL, Limb::ArmR, Limb::LegL, Limb::LegR] {
            let mut pose = Pose::REST;
            let was = at(&rig, &pose, limb);
            let to = was.at[0] + (was.at[2] - was.at[0]) * 0.7 + Vec3::X * 4.0;
            let end = Quat::from_rotation_z(0.4);
            was.bend(&mut pose, to, end);
            let now = at(&rig, &pose, limb);
            assert!(now.at[2].distance(to) < 0.01, "{limb:?}");
            assert!(now.end().angle_between(end) < 1e-3, "{limb:?}");
            assert!(now.short(to) == 0.0);
            let elbow = now.at[1];
            for _ in 0..50 {
                at(&rig, &pose, limb).bend(&mut pose, to, end);
            }
            let after = at(&rig, &pose, limb);
            assert!(after.at[1].distance(elbow) < 0.02, "{limb:?}");
            // A leg's knee goes ahead of it.
            if matches!(limb, Limb::LegL | Limb::LegR) {
                let line = (now.at[0] + now.at[2]) * 0.5;
                assert!(elbow.x > line.x + 1.0, "{limb:?}");
            }
            // Swung to the other side: its ends stay.
            let mirrored = (after.at[0] + after.at[2]) - after.at[1];
            after.swing(&mut pose, mirrored);
            let swung = at(&rig, &pose, limb);
            assert!(swung.at[2].distance(to) < 0.02 && swung.at[0].distance(now.at[0]) < 0.01);
            assert!(swung.at[1].distance(elbow) > 2.0, "{limb:?}");
        }
    }
}
