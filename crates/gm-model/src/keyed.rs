//! A pose set by hand over a clip (LOOK.md 6.9, "A guard by hand"): how each bone is turned away
//! from what the clip has it do, and how far the body is moved. The clip goes on under it: a body
//! that breathes still breathes. Several of them in time ([`Track`], "A movement by hand") are a
//! movement: the clip's own motion corrected from key to key, or the keys' poses alone where there
//! is no clip. What is baked of the two is a clip like any other.

use glam::{Quat, Vec3};

use crate::clips::{Clip, DRIVEN, NO_MARK, limits, pack_frame};
use crate::pose::Pose;
use crate::rig::NAMES;

/// A turn smaller than this is none, radians (half of the least that a bench writes down).
const LEAST: f32 = 1e-4;
/// What a movement of several keys is baked at, frames a second (more where its clip has more).
pub const RATE: u8 = 60;

/// The turns, each in its bone's own frame behind the clip's, and the body's offset beside the
/// clip's in hips' heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub offset: Vec3,
    pub turn: [Quat; DRIVEN],
    /// How far the weapon is rolled about itself in the fists, degrees, and not wrapped: from 0 to
    /// 360 is a whole turn. No bone has it: it is asked for beside the pose ([`Track::roll`]).
    pub roll: f32,
}

impl Key {
    /// The clip as it is.
    pub const NOTHING: Key = Key {
        offset: Vec3::ZERO,
        turn: [Quat::IDENTITY; DRIVEN],
        roll: 0.0,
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

    /// Both as one: this over the clip, and `other` over that.
    pub fn then(&self, other: &Key) -> Key {
        let mut out = *self;
        for (turn, by) in out.turn.iter_mut().zip(&other.turn) {
            if *by != Quat::IDENTITY {
                *turn = (*turn * *by).normalize();
            }
        }
        out.offset += other.offset;
        out.roll += other.roll;
        out
    }

    /// What is under `other` where the two together are this.
    pub fn without(&self, other: &Key) -> Key {
        let back = Key {
            offset: -other.offset,
            roll: -other.roll,
            turn: other
                .turn
                .map(|q| if q == Quat::IDENTITY { q } else { q.inverse() }),
        };
        self.then(&back)
    }
}

/// The clip with the key over every one of its frames. Without one it is the clip, to the byte.
pub fn bake(base: &Clip, key: Option<&Key>) -> Clip {
    // (The roll is no frame's.)
    let key = key.map(|k| Key { roll: 0.0, ..*k });
    let Some(key) = key.filter(|k| *k != Key::NOTHING) else {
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

/// How a movement goes on from a key to the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ease {
    /// Slowly off and slowly in, over a clip; without one it goes through the keys and rests at the
    /// first and the last alone.
    #[default]
    Smooth,
    /// At one pace.
    Straight,
    /// It stays, and is at the next at once.
    Hold,
}

/// A key at its second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timed {
    pub t: f32,
    pub ease: Ease,
    pub key: Key,
}

/// Keys in time, over a clip or over nothing.
#[derive(Clone, Copy, Debug)]
pub struct Track<'a> {
    /// The movement that is corrected; none: the keys are whole poses, from the body at rest.
    pub base: Option<&'a Clip>,
    /// In the order of their seconds, and at least one.
    pub keys: &'a [Timed],
    /// Corrections over all that, in the order of their seconds; none: nothing is laid over it.
    pub aside: &'a [Timed],
    pub secs: f32,
    /// It goes round: the last key goes on to the first, across the end.
    pub looped: bool,
}

/// One line of keys.
#[derive(Clone, Copy)]
struct Line<'a> {
    keys: &'a [Timed],
    secs: f32,
    looped: bool,
    /// It goes through its smooth keys, and does not rest at each.
    goes: bool,
}

/// A turn as the shortest vector there is of it.
fn vector(q: Quat) -> Vec3 {
    let q = if q.w < 0.0 { -q } else { q };
    q.to_scaled_axis()
}

/// The pace at a key between two stretches, a number at a time: nothing where it turns back there,
/// and never so much that it would swing beyond a key (the harmonic mean, after Fritsch and
/// Carlson).
fn pace(before: Vec3, after: Vec3) -> Vec3 {
    let one = |a: f32, b: f32| match a * b > 0.0 {
        true => 2.0 * a * b / (a + b),
        false => 0.0,
    };
    Vec3::new(
        one(before.x, after.x),
        one(before.y, after.y),
        one(before.z, after.z),
    )
}

/// How far the weapon rolls from a key to the first one of the next round: a whole turn between them
/// is none, since it lies there as it began.
fn round_to(from: f32, first: f32) -> f32 {
    let way = first - from;
    let turns = (way.abs() / 360.0 - 0.5).ceil().max(0.0);
    way - (turns * 360.0).copysign(way)
}

/// How fast a turn's vector grows at `at` while the body turns by `pace` in its own frame.
fn grows(at: Vec3, pace: Vec3) -> Vec3 {
    let angle = at.length();
    let share = match angle < 1e-2 {
        true => 1.0 / 12.0,
        false => 1.0 / (angle * angle) - 1.0 / (2.0 * angle * (angle * 0.5).tan()),
    };
    pace + at.cross(pace) * 0.5 + at.cross(at.cross(pace)) * share
}

/// From nothing to `to` in the share `u` of a stretch, that begins and ends at these paces (each
/// for the whole of the stretch).
fn cubic(to: Vec3, begins: Vec3, ends: Vec3, u: f32) -> Vec3 {
    let (u2, u3) = (u * u, u * u * u);
    to * (3.0 * u2 - 2.0 * u3) + begins * (u3 - 2.0 * u2 + u) + ends * (u3 - u2)
}

impl Line<'_> {
    /// The key whose stretch a second is in, the next one, and the share of the stretch that is over.
    fn stretch(&self, t: f32) -> (usize, usize, f32) {
        let n = self.keys.len();
        let t = match self.looped && self.secs > 0.0 {
            true => t.rem_euclid(self.secs),
            false => t,
        };
        let i = self.keys.iter().rposition(|k| k.t <= t + 1e-5);
        let (i, t) = match i {
            Some(i) => (i, t),
            None if self.looped => (n - 1, t + self.secs),
            None => return (0, 0, 0.0),
        };
        if i + 1 == n && !self.looped {
            return (i, i, 0.0);
        }
        let share = (t - self.keys[i].t) / self.long(i).max(1e-6);
        (i, (i + 1) % n, share.clamp(0.0, 1.0))
    }

    /// How long the stretch after a key is.
    fn long(&self, i: usize) -> f32 {
        let next = self.keys.get(i + 1).map(|k| k.t);
        next.unwrap_or(self.keys[0].t + self.secs) - self.keys[i].t
    }

    /// How fast it goes at a key without a clip: `from` gives the way of the stretch after a key.
    fn pace_at(&self, i: usize, way: &impl Fn(usize) -> Vec3) -> Vec3 {
        let n = self.keys.len();
        if !self.looped && (i == 0 || i + 1 == n) {
            return Vec3::ZERO;
        }
        let of = |i: usize| match self.keys[i].ease {
            Ease::Hold => Vec3::ZERO,
            _ => way(i) / self.long(i).max(1e-6),
        };
        pace(of((i + n - 1) % n), of(i))
    }

    fn key(&self, t: f32) -> Key {
        if self.keys.len() < 2 {
            return self.keys.first().map_or(Key::NOTHING, |k| k.key);
        }
        let n = self.keys.len();
        let (i, j, u) = self.stretch(t);
        let (a, b) = (&self.keys[i], &self.keys[j].key);
        if u <= 0.0 || a.ease == Ease::Hold || a.key == *b {
            return if u >= 1.0 { *b } else { a.key };
        }
        if u >= 1.0 && j == 0 && self.looped {
            // (The end of the round, where the weapon has the whole turns it made.)
            let roll = a.key.roll + round_to(a.key.roll, b.roll);
            return Key { roll, ..*b };
        }
        let goes = self.goes && a.ease == Ease::Smooth;
        let share = match a.ease {
            Ease::Straight => u,
            _ => u * u * (3.0 - 2.0 * u),
        };
        let mut out = a.key;
        for (bone, turn) in out.turn.iter_mut().enumerate() {
            let way = |i: usize| {
                let next = &self.keys[(i + 1) % n].key;
                vector(self.keys[i].key.turn[bone].inverse() * next.turn[bone])
            };
            let to = way(i);
            let by = match goes {
                true => {
                    let long = self.long(i);
                    let ends = grows(to, self.pace_at(j, &way) * long);
                    cubic(to, self.pace_at(i, &way) * long, ends, u)
                }
                false => to * share,
            };
            if by != Vec3::ZERO {
                *turn = (*turn * Quat::from_scaled_axis(by)).normalize();
            }
        }
        let way = |i: usize| self.keys[(i + 1) % n].key.offset - self.keys[i].key.offset;
        out.offset += match goes {
            true => {
                let long = self.long(i);
                let (begins, ends) = (self.pace_at(i, &way), self.pace_at(j, &way));
                cubic(way(i), begins * long, ends * long, u)
            }
            false => way(i) * share,
        };
        let way = |i: usize| match self.keys.get(i + 1) {
            Some(next) => Vec3::X * (next.key.roll - self.keys[i].key.roll),
            None => Vec3::X * round_to(self.keys[i].key.roll, self.keys[0].key.roll),
        };
        out.roll += match goes {
            true => {
                let long = self.long(i);
                let (begins, ends) = (self.pace_at(i, &way), self.pace_at(j, &way));
                cubic(way(i), begins * long, ends * long, u).x
            }
            false => way(i).x * share,
        };
        out
    }
}

impl Track<'_> {
    /// The correction (without a clip: the pose, from the body at rest) at a second, with what is
    /// laid over it.
    pub fn key(&self, t: f32) -> Key {
        let own = Line {
            keys: self.keys,
            secs: self.secs,
            looped: self.looped,
            goes: self.base.is_none(),
        };
        match self.aside.is_empty() {
            true => own.key(t),
            false => own.key(t).then(&self.aside_at(t)),
        }
    }

    /// What is laid over the keys at a second.
    pub fn aside_at(&self, t: f32) -> Key {
        let line = Line {
            keys: self.aside,
            secs: self.secs,
            looped: self.looped,
            goes: false,
        };
        line.key(t)
    }

    /// How far the weapon is rolled about itself at a second, degrees.
    pub fn roll(&self, t: f32) -> f32 {
        self.key(t).roll
    }

    /// The same for every frame of what [`Track::bake`] gives; nothing where it is never rolled. (The
    /// last frame of what goes round is its end, and not its start again.)
    pub fn rolls(&self, clip: &Clip) -> Vec<f32> {
        let all = self.keys.iter().chain(self.aside);
        if all.into_iter().all(|k| k.key.roll == 0.0) {
            return Vec::new();
        }
        let last = self.secs - 1e-4;
        let at = |i: usize| (i as f32 / f32::from(clip.fps)).min(last).max(0.0);
        (0..clip.frames()).map(|i| self.roll(at(i))).collect()
    }

    /// The body at a second, its hips `hips` high.
    pub fn pose(&self, t: f32, hips: f32) -> Pose {
        let base = self.base.map_or(Pose::REST, |b| b.sample(t, hips));
        self.key(t).over(&base, hips)
    }

    /// The whole of it as a clip, with the seconds where its wind-up and its active part end. One
    /// key, or none that changes anything, leaves the clip its own frames.
    pub fn bake(&self, name: &str, marks: Option<(f32, f32)>) -> Clip {
        let one = |keys: &[Timed]| keys.iter().all(|k| k.key == keys[0].key);
        let mut out = match self.base {
            Some(base) if one(self.keys) && one(self.aside) => bake(base, Some(&self.key(0.0))),
            _ => self.frames(name),
        };
        if let Some((strike, rest)) = marks {
            let last = out.frames().saturating_sub(1) as u16;
            let at = |t: f32| (t * f32::from(out.fps)).round().max(0.0) as u16;
            let strike = at(strike).min(last.saturating_sub(1));
            (out.strike, out.rest) = (strike, at(rest).clamp(strike + 1, last));
        } else if self.base.is_none() {
            (out.strike, out.rest) = (NO_MARK, NO_MARK);
        }
        out
    }

    fn frames(&self, name: &str) -> Clip {
        let own = self.base.map_or(RATE, |b| b.fps);
        // (A long film keeps its own rate: more frames than a clip may have help nobody.)
        let fits = self.secs * f32::from(RATE) + 1.0 <= limits::MAX_FRAMES as f32;
        let fps = if fits { RATE.max(own) } else { own };
        let last = ((self.secs * f32::from(fps)).round() as usize).clamp(1, limits::MAX_FRAMES - 1);
        let mut data = Vec::new();
        for i in 0..=last {
            let t = i as f32 / f32::from(fps);
            // (The end of what goes round is the clip's own last frame, not its first again.)
            let base = match self.base {
                Some(b) if i == last => b.last(),
                Some(b) => b.sample(t, 1.0),
                None => Pose::REST,
            };
            let pose = self.key(t).over(&base, 1.0);
            let mut rot = [Quat::IDENTITY; DRIVEN];
            rot.copy_from_slice(&pose.rot[..DRIVEN]);
            data.extend_from_slice(&pack_frame(&rot, pose.offset));
        }
        let (key, stride) = self.base.map_or((name, 0.0), |b| (&b.key, b.stride));
        Clip::new(key, fps, self.looped, stride, data)
    }
}

/// Where the end of a clip is not its beginning: the bone that is turned the most between its last
/// frame and its first, and by how much, degrees.
pub fn seam(clip: &Clip) -> (usize, f32) {
    let (first, last) = (clip.sample(0.0, 1.0), clip.last());
    let far = |b: usize| first.rot[b].angle_between(last.rot[b]).to_degrees();
    let all = (0..DRIVEN).map(|b| (b, far(b)));
    all.max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0))
}

/// The pose with left and right exchanged.
pub fn mirrored(pose: &Pose) -> Pose {
    let mut out = *pose;
    for (b, name) in NAMES.iter().enumerate() {
        let twin = match name.rsplit_once('_') {
            Some((of, "l")) => format!("{of}_r"),
            Some((of, "r")) => format!("{of}_l"),
            _ => name.to_string(),
        };
        let twin = NAMES.iter().position(|n| *n == twin).unwrap_or(b);
        let q = pose.rot[twin];
        out.rot[b] = Quat::from_xyzw(-q.x, q.y, -q.z, q.w);
    }
    out.offset.y = -pose.offset.y;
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

    fn turned(t: f32, ease: Ease, degrees: f32) -> Timed {
        let mut key = Key::NOTHING;
        key.turn[bone::CHEST] = Quat::from_rotation_y(degrees.to_radians());
        key.offset = Vec3::X * degrees * 0.001;
        Timed { t, ease, key }
    }

    fn off(a: &Pose, b: &Pose) -> f32 {
        let turned = (0..DRIVEN).map(|i| a.rot[i].angle_between(b.rot[i]));
        turned.fold(0.0f32, f32::max).to_degrees() + a.offset.distance(b.offset)
    }

    #[test]
    fn keys_that_change_nothing_are_the_clip_and_a_changed_one_stays_between_its_neighbours() {
        let mut base = clip();
        base.looped = false;
        let mut keys = [0.0, 0.2, 0.5, 0.8, 1.0].map(|t| turned(t, Ease::Smooth, 0.0));
        let track = |keys: &[Timed]| {
            let track = Track {
                base: Some(&base),
                keys,
                aside: &[],
                secs: 1.0,
                looped: false,
            };
            track.bake("own", None)
        };
        assert_eq!(track(&keys), base);
        keys[2] = turned(0.5, Ease::Smooth, 30.0);
        let out = track(&keys);
        assert_eq!((out.fps, out.frames()), (RATE, 61));
        for i in 0..=60 {
            let t = i as f32 / 60.0;
            let far = off(&out.sample(t, 32.0), &base.sample(t, 32.0));
            match (0.2..=0.8).contains(&t) {
                false => assert!(far < 0.02, "{t}: {far}"),
                true => assert!(far < 32.0, "{t}: {far}"),
            }
        }
        let far = off(&out.sample(0.5, 32.0), &base.sample(0.5, 32.0));
        assert!((far - 30.96).abs() < 0.1, "{far}");
        // Two that are changed alike are one change, and it does not come and go between them.
        keys[3].key = keys[2].key;
        let out = track(&keys);
        let far = off(&out.sample(0.65, 32.0), &base.sample(0.65, 32.0));
        assert!((far - 30.96).abs() < 0.1, "{far}");
    }

    /// Without a clip it goes through its keys, does not rest at one it goes through, and does not
    /// swing beyond one.
    #[test]
    fn plain_keys_go_through_and_never_beyond() {
        let keys = [(0.0, 0.0), (0.3, 20.0), (0.6, 80.0), (1.0, 80.0)];
        let mut keys = keys.map(|(t, by)| turned(t, Ease::Smooth, by));
        let at = |keys: &[Timed], t: f32| {
            let track = Track {
                base: None,
                keys,
                aside: &[],
                secs: 1.0,
                looped: false,
            };
            let q = track.pose(t, 32.0).rot[bone::CHEST];
            vector(q).y.to_degrees()
        };
        for k in &keys {
            assert!((at(&keys, k.t) - vector(k.key.turn[bone::CHEST]).y.to_degrees()).abs() < 0.01);
        }
        let mut was = -0.01;
        for i in 0..=100 {
            let now = at(&keys, i as f32 * 0.01);
            assert!(now >= was - 0.01 && now < 80.01, "{i}: {was} {now}");
            was = now;
        }
        let pace = (at(&keys, 0.31) - at(&keys, 0.29)) / 0.02;
        assert!(pace > 50.0, "{pace}");
        assert!((at(&keys, 0.05) - at(&keys, 0.0)) / 0.05 < 30.0);
        // Straight, and held until the next.
        keys[1].ease = Ease::Straight;
        assert!((at(&keys, 0.45) - 50.0).abs() < 0.01);
        keys[1].ease = Ease::Hold;
        assert!((at(&keys, 0.59) - 20.0).abs() < 0.01 && (at(&keys, 0.6) - 80.0).abs() < 0.01);
    }

    /// The weapon's roll goes from key to key as they are written, a whole turn over two of them; laid
    /// over them it is more of it; it changes no frame; and what goes round does not spin back.
    #[test]
    fn a_roll_is_not_wrapped_and_is_no_bone_s() {
        let rolled = |t: f32, ease: Ease, by: f32| {
            let mut one = turned(t, ease, 0.0);
            one.key = Key {
                roll: by,
                ..Key::NOTHING
            };
            one
        };
        let base = clip();
        for (under, ease) in [
            (Some(&base), Ease::Smooth),
            (None, Ease::Smooth),
            (None, Ease::Straight),
        ] {
            let keys = [rolled(0.0, ease, 0.0), rolled(1.0, ease, 360.0)];
            let aside = [rolled(0.0, Ease::Smooth, 10.0)];
            let mut track = Track {
                base: under,
                keys: &keys,
                aside: &[],
                secs: 1.0,
                looped: false,
            };
            assert!((track.roll(0.5) - 180.0).abs() < 0.01);
            assert_eq!((track.roll(0.0), track.roll(1.0)), (0.0, 360.0));
            let out = track.bake("own", None);
            let rolls = track.rolls(&out);
            assert_eq!(rolls.len(), out.frames());
            let steps = rolls.windows(2).map(|w| w[1] - w[0]);
            let (least, most) = steps.fold((f32::MAX, 0.0f32), |(a, b), s| (a.min(s), b.max(s)));
            assert!(least > -1e-3 && most < 10.0, "{least} {most}");
            let last = rolls.last().expect("frames");
            assert!((last - 360.0).abs() < 0.1, "{last}");
            for t in [0.0, 0.3, 1.0] {
                let was = under.map_or(Pose::REST, |b| b.sample(t, 1.0));
                assert_eq!(track.pose(t, 1.0), was);
            }
            track.aside = &aside;
            assert!((track.roll(0.5) - 190.0).abs() < 0.01);
        }
        // Round and round: half of it on, and it goes on to its beginning by the shorter way.
        for (at, end) in [
            (360.0, 360.0),
            (90.0, 0.0),
            (300.0, 360.0),
            (-360.0, -360.0),
        ] {
            let keys = [
                rolled(0.0, Ease::Smooth, 0.0),
                rolled(0.5, Ease::Smooth, at),
            ];
            let track = Track {
                base: Some(&base),
                keys: &keys,
                aside: &[],
                secs: 1.0,
                looped: true,
            };
            let rolls = track.rolls(&track.bake("own", None));
            let last = rolls.last().expect("frames");
            assert!((last - end).abs() < 0.1, "{at}: {last}");
            let most = rolls.windows(2).map(|w| (w[1] - w[0]).abs());
            assert!(most.fold(0.0, f32::max) < 25.0, "{at}");
        }
        // One that is held all through leaves the clip its frames, to the byte.
        let one = [rolled(0.0, Ease::Smooth, 40.0)];
        let held = Track {
            base: Some(&base),
            keys: &one,
            aside: &[],
            secs: 1.0,
            looped: true,
        };
        assert_eq!(held.bake("own", None), base);
        assert!(held.rolls(&base).iter().all(|r| *r == 40.0));
    }

    /// What is laid over the keys is over them all the way, and leaves them what they are.
    #[test]
    fn what_is_laid_over_the_keys_comes_and_goes_and_can_be_taken_from_them() {
        let base = clip();
        let keys = [
            turned(0.0, Ease::Smooth, 0.0),
            turned(1.0, Ease::Smooth, 30.0),
        ];
        let aside = [
            turned(0.3, Ease::Smooth, 0.0),
            turned(0.5, Ease::Smooth, 12.0),
            turned(0.7, Ease::Smooth, 0.0),
        ];
        let track = |aside| Track {
            base: Some(&base),
            keys: &keys,
            aside,
            secs: 1.0,
            looped: false,
        };
        let (own, both) = (track(&[]), track(&aside));
        for t in [0.0, 0.2, 0.75, 1.0] {
            assert!(off(&own.pose(t, 32.0), &both.pose(t, 32.0)) < 1e-3, "{t}");
        }
        assert!((off(&own.pose(0.5, 32.0), &both.pose(0.5, 32.0)) - 12.4).abs() < 0.1);
        let again = both.key(0.5).without(&both.aside_at(0.5));
        assert!(
            off(
                &again.over(&Pose::REST, 1.0),
                &own.key(0.5).over(&Pose::REST, 1.0)
            ) < 1e-2
        );
        // One of each is the clip's own frames, corrected.
        let one = [turned(0.2, Ease::Smooth, 5.0)];
        let held = Track {
            keys: &one,
            aside: &one,
            ..own
        };
        assert_eq!(held.bake("own", None).frames(), base.frames());
    }

    /// What goes round: the end is the beginning, over a clip and without one, and it goes across
    /// the end as it goes across any other moment.
    #[test]
    fn what_goes_round_has_no_seam() {
        let mut data = Vec::new();
        for i in 0..=30 {
            let mut rot = [Quat::IDENTITY; DRIVEN];
            let round = i as f32 / 30.0 * std::f32::consts::TAU;
            rot[bone::SPINE] = Quat::from_rotation_y(0.05 * round.sin());
            data.extend_from_slice(&pack_frame(&rot, Vec3::ZERO));
        }
        let base = Clip::new("round", 30, true, 0.0, data);
        for (base, first) in [(Some(&base), 0.0), (None, 0.0), (None, 0.2)] {
            let keys = [
                turned(first, Ease::Smooth, 10.0),
                turned(0.4, Ease::Smooth, -20.0),
                turned(0.8, Ease::Smooth, 0.0),
            ];
            let track = Track {
                base,
                keys: &keys,
                aside: &[],
                secs: 1.0,
                looped: true,
            };
            let out = track.bake("own", None);
            assert!(out.looped && seam(&out).1 < 0.05, "{:?}", seam(&out));
            let step = |t: f32| off(&out.sample(t, 32.0), &out.sample(t + 1.0 / 60.0, 32.0));
            let most = (0..60).map(|i| step(i as f32 / 60.0)).fold(0.0, f32::max);
            assert!(most < 4.0, "{most}");
        }
    }

    #[test]
    fn a_pose_mirrored_twice_is_itself() {
        let mut pose = Pose::REST;
        pose.rot[bone::UPPER_ARM_L] = Quat::from_euler(glam::EulerRot::XYZ, 0.3, -0.2, 0.9);
        pose.rot[bone::HEAD] = Quat::from_rotation_z(0.4);
        pose.offset = Vec3::new(1.0, 2.0, 3.0);
        let other = mirrored(&pose);
        assert_eq!(other.offset, Vec3::new(1.0, -2.0, 3.0));
        assert!(other.rot[bone::HEAD].angle_between(Quat::from_rotation_z(-0.4)) < 1e-3);
        assert!(other.rot[bone::UPPER_ARM_L].angle_between(Quat::IDENTITY) < 1e-3);
        assert_eq!(mirrored(&other), pose);
    }
}
