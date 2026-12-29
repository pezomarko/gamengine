//! A pose set by hand over a clip (LOOK.md 6.9, "A guard by hand"): how each bone is turned away
//! from what the clip has it do, and how far the body is moved. The clip goes on under it: a body
//! that breathes still breathes. What is baked of the two is a clip like any other.

use glam::{Quat, Vec3};

use crate::clips::{Clip, DRIVEN, pack_frame};
use crate::pose::Pose;

/// A turn smaller than this is none, radians (half of the least that a bench writes down).
const LEAST: f32 = 1e-4;

/// The turns, each in its bone's own frame behind the clip's, and the body's offset beside the
/// clip's in hips' heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub offset: Vec3,
    pub turn: [Quat; DRIVEN],
}

impl Key {
    /// The clip as it is.
    pub const NOTHING: Key = Key {
        offset: Vec3::ZERO,
        turn: [Quat::IDENTITY; DRIVEN],
    };

    /// What makes `pose` of `base`, on a body whose hips stand `hips` high.
    pub fn between(base: &Pose, pose: &Pose, hips: f32) -> Key {
        let mut key = Key::NOTHING;
        for (b, turn) in key.turn.iter_mut().enumerate() {
            let q = (base.rot[b].inverse() * pose.rot[b]).normalize();
            let q = if q.w < 0.0 { -q } else { q };
            if q.to_scaled_axis().length() > LEAST {
                *turn = q;
            }
        }
        key.offset = (pose.offset - base.offset) / hips.max(1e-3);
        key
    }

    /// The clip's pose with this over it.
    pub fn over(&self, base: &Pose, hips: f32) -> Pose {
        let mut pose = *base;
        for (rot, turn) in pose.rot.iter_mut().zip(&self.turn) {
            if *turn != Quat::IDENTITY {
                *rot = (*rot * *turn).normalize();
            }
        }
        pose.offset += self.offset * hips;
        pose
    }
}

/// The clip with the key over every one of its frames. Without one it is the clip, to the byte.
pub fn bake(base: &Clip, key: Option<&Key>) -> Clip {
    let Some(key) = key.filter(|k| **k != Key::NOTHING) else {
        return base.clone();
    };
    let mut data = Vec::new();
    for i in 0..base.frames() {
        let (rot, offset) = base.frame(i);
        let mut pose = Pose::REST;
        pose.rot[..DRIVEN].copy_from_slice(&rot);
        pose.offset = offset;
        let pose = key.over(&pose, 1.0);
        let mut rot = [Quat::IDENTITY; DRIVEN];
        rot.copy_from_slice(&pose.rot[..DRIVEN]);
        data.extend_from_slice(&pack_frame(&rot, pose.offset));
    }
    let mut out = Clip::new(&base.key, base.fps, base.looped, base.stride, data);
    (out.strike, out.rest) = (base.strike, base.rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::bone;

    fn clip() -> Clip {
        let mut data = Vec::new();
        for i in 0..31 {
            let mut rot = [Quat::IDENTITY; DRIVEN];
            rot[bone::SPINE] = Quat::from_rotation_y(0.05 * (i as f32 * 0.2).sin());
            rot[bone::HEAD] = Quat::from_rotation_z(0.3);
            data.extend_from_slice(&pack_frame(&rot, Vec3::Z * (-0.01 * i as f32)));
        }
        let mut clip = Clip::new("breathes", 30, true, 0.0, data);
        (clip.strike, clip.rest) = (3, 9);
        clip
    }

    #[test]
    fn without_a_key_it_is_the_clip_exactly() {
        assert_eq!(bake(&clip(), None), clip());
        assert_eq!(bake(&clip(), Some(&Key::NOTHING)), clip());
    }

    #[test]
    fn a_key_is_the_pose_it_was_made_of_and_the_clip_goes_on_under_it() {
        let (clip, hips) = (clip(), 32.0);
        let base = clip.sample(0.0, hips);
        let mut want = base;
        want.rot[bone::CHEST] = Quat::from_rotation_y(-0.5);
        want.rot[bone::HEAD] = Quat::from_rotation_x(0.2);
        want.offset += Vec3::new(2.0, -1.0, -3.0);
        let key = Key::between(&base, &want, hips);
        // (What was not touched is not in it.)
        assert_eq!(key.turn[bone::SPINE], Quat::IDENTITY);
        let out = bake(&clip, Some(&key));
        assert_eq!(
            (out.frames(), out.strike, out.rest, out.looped),
            (31, 3, 9, true)
        );
        let near = |a: &Pose, b: &Pose| {
            let turned = (0..DRIVEN).map(|i| a.rot[i].angle_between(b.rot[i]));
            turned.fold(0.0f32, f32::max) < 2e-3 && a.offset.distance(b.offset) < 0.01
        };
        assert!(near(&out.sample(0.0, hips), &want));
        // The spine breathes as it did, and the body sinks as it did.
        let (a, b) = (clip.sample(0.5, hips), out.sample(0.5, hips));
        assert!(a.rot[bone::SPINE].angle_between(b.rot[bone::SPINE]) < 1e-3);
        assert!(((b.offset - a.offset) - Vec3::new(2.0, -1.0, -3.0)).length() < 0.01);
    }
}
