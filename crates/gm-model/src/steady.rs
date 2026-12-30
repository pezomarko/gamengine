//! A movement whose hands do not turn over (LOOK.md 6.9, "On every body"). The game's solver finds
//! anew in every frame how the second hand lies on a haft, and so that hand can lie the other way
//! round one frame later; a cut can roll the weapon in the fist within a few. Here the whole of a
//! movement is looked at at once: which way the second hand's thumb points is chosen once for as
//! long as it is on the weapon, and the roll of a hand about the haft goes over in many frames where
//! it has to change. The weapon stays where it was, and so do both hands along it; what turned
//! slowly already is left to the byte.

use std::f32::consts::{PI, TAU};

use glam::{Mat3, Mat4, Quat, Vec3};

use crate::clips::{Clip, DRIVEN, pack_frame};
use crate::grip::{Grip, Rig, turn_of};
use crate::pose::{Pose, grip_left, skin_matrices};
use crate::reach::Limb;
use crate::rig::{BONES, bone};

/// A roll quicker than this is a hand that turns over; and what it is brought under. Radians in one
/// of sixty frames a second.
const LEAPS: f32 = 20.0 * PI / 180.0;
const MOST: f32 = 12.0 * PI / 180.0;
/// The same of the hand that leads the weapon: it rolls its edge into a cut by as much on purpose.
const LEADS: (f32, f32) = (28.0 * PI / 180.0, 21.0 * PI / 180.0);
/// So long before and after it the roll may change instead, seconds.
const ROOM: f32 = 0.4;
/// Half of the frames whose mean a loose hand takes at a leap, seconds.
const LOOSE: f32 = 0.2;
/// The roll goes in steps of so many to the round while the way is sought, and is smoothed over so
/// many of sixty frames a second on either side.
const STEPS: usize = 120;
const SMOOTH: f32 = 5.0;
/// How much a quick roll counts beside one that is not the movement's own.
const PACE: f32 = 10.0;
/// And how little it counts which end of the haft the thumb points to, beside turning it over.
const THUMB: f32 = 0.05;
/// How much the weapon's own roll counts while it cuts: there its edge is led.
const CUTS: f32 = 80.0;

/// Where a hand turned over, and turns slowly now: from and to, seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turned {
    pub left: bool,
    pub from: f32,
    pub to: f32,
}

/// What of a movement its hands' steadiness goes by.
#[derive(Clone, Copy, Debug)]
pub struct Held<'a> {
    pub rig: Rig<'a>,
    pub grip: &'a Grip,
    /// How far the left hand is on the weapon, 0 to 1, a frame after the other; empty: it never is.
    pub on: &'a [f32],
    /// From when to when the weapon cuts, seconds.
    pub cuts: Option<(f32, f32)>,
    /// Its end is its beginning.
    pub round: bool,
}

fn wrapped(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// The turn that takes the direction `from` with its side `from_side` to `to` with `to_side`.
fn turn(from: Vec3, from_side: Vec3, to: Vec3, to_side: Vec3) -> Quat {
    let axes = |along: Vec3, side: Vec3| {
        let x = along.normalize_or(Vec3::X);
        let y = (side - x * side.dot(x)).normalize_or(x.any_orthonormal_vector());
        Mat3::from_cols(x, y, x.cross(y))
    };
    Quat::from_mat3(&(axes(to, to_side) * axes(from, from_side).transpose())).normalize()
}

/// The part of `q` that turns about `axis`, in radians.
fn twist_about(q: Quat, axis: Vec3) -> f32 {
    let along = Vec3::new(q.x, q.y, q.z).dot(axis);
    wrapped(2.0 * along.atan2(q.w))
}

/// An arm of a frame: where it begins, what it hangs on, its joints and their turns in the body's
/// space, and how its two bones are twisted about themselves beyond what the elbow gives them.
#[derive(Clone, Copy)]
struct Arm {
    root: Quat,
    at: [Vec3; 3],
    side: Vec3,
    hand: Quat,
    twists: [f32; 2],
}

/// The two bones as the elbow alone turns them, and each one's own axis.
fn plain(rig: &Rig<'_>, bones: [usize; 3], at: [Vec3; 3], side: Vec3) -> [(Quat, Vec3); 2] {
    [0, 1].map(|i| {
        let rest = rig.pivots[bones[i + 1]] - rig.pivots[bones[i]];
        let way = at[i + 1] - at[i];
        // (In the T-pose an elbow stands out behind.)
        (
            turn(rest, Vec3::NEG_X, way, side),
            rest.normalize_or(Vec3::Y),
        )
    })
}

impl Arm {
    fn of(rig: &Rig<'_>, skin: &[Mat4; BONES], left: bool, before: Vec3) -> Arm {
        let (root, bones) = Limb::arm(left).bones();
        let at = bones.map(|b| skin[b].transform_point3(rig.pivots[b]));
        let along = (at[2] - at[0]).normalize_or(Vec3::X);
        let off = (at[1] - at[0]) - along * (at[1] - at[0]).dot(along);
        // (A straight arm has its elbow on the side it was on.)
        let kept = before - along * before.dot(along);
        let side = if off.length() > 0.05 { off } else { kept };
        let side = side.normalize_or(along.any_orthonormal_vector());
        let turns = bones.map(|b| turn_of(&skin[b]));
        let plain = plain(rig, bones, at, side);
        Arm {
            root: turn_of(&skin[root]),
            at,
            side,
            hand: turns[2],
            twists: [0, 1].map(|i| twist_about(plain[i].0.inverse() * turns[i], plain[i].1)),
        }
    }

    /// Its hand turned `hand` with the wrist at `wrist`, or as near as it reaches; the elbow stays on
    /// its side.
    fn moved(&self, wrist: Vec3, hand: Quat) -> Arm {
        let [first, middle, last] = self.at;
        let (upper, fore) = (first.distance(middle), middle.distance(last));
        let along = (wrist - first).normalize_or(Vec3::X);
        let far = first.distance(wrist);
        let far = far.clamp((upper - fore).abs() + 0.1, (upper + fore) * 0.998);
        let line = (last - first).normalize_or(along);
        let side = Quat::from_rotation_arc(line, along) * self.side;
        let side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
        let near = (upper * upper - fore * fore + far * far) / (2.0 * far);
        let out = (upper * upper - near * near).max(0.0).sqrt();
        Arm {
            at: [
                first,
                first + along * near + side * out,
                first + along * far,
            ],
            side,
            hand,
            ..*self
        }
    }

    /// How far the hand is twisted about the forearm as the elbow alone has that.
    fn twist(&self, rig: &Rig<'_>, left: bool) -> f32 {
        let bones = Limb::arm(left).bones().1;
        let (fore, axis) = plain(rig, bones, self.at, self.side)[1];
        twist_about(fore.inverse() * self.hand, axis)
    }

    fn put(&self, rig: &Rig<'_>, left: bool, pose: &mut Pose) {
        let turns = self.turns(rig, left);
        for (b, turn) in Limb::arm(left).bones().1.into_iter().zip(turns) {
            pose.rot[b] = turn;
        }
    }

    /// Its three bones, each against the one it hangs on.
    fn turns(&self, rig: &Rig<'_>, left: bool) -> [Quat; 3] {
        let bones = Limb::arm(left).bones().1;
        let plain = plain(rig, bones, self.at, self.side);
        let [upper, fore] = [0, 1].map(|i| {
            let (turn, axis) = plain[i];
            (turn * Quat::from_axis_angle(axis, self.twists[i])).normalize()
        });
        [
            (self.root.inverse() * upper).normalize(),
            (upper.inverse() * fore).normalize(),
            (fore.inverse() * self.hand).normalize(),
        ]
    }
}

/// What of a frame the rolls are found from.
struct Frame {
    pose: Pose,
    /// A frame about the haft that goes along with it and does not roll.
    haft: Quat,
    /// The same about each forearm.
    fores: [Quat; 2],
    arms: [Arm; 2],
}

/// A frame about a line that goes along with it from the one it had before, and does not roll.
fn along(line: Vec3, before: Option<Quat>) -> Quat {
    let line = line.normalize_or(Vec3::X);
    match before {
        Some(q) => (Quat::from_rotation_arc(q * Vec3::X, line) * q).normalize(),
        None => Quat::from_rotation_arc(Vec3::X, line),
    }
}

/// The hands, in the order of `Frame::arms`: the right one first.
const HANDS: [bool; 2] = [false, true];

fn frames(clip: &Clip, held: &Held<'_>) -> Vec<Frame> {
    let mut out: Vec<Frame> = Vec::with_capacity(clip.frames());
    for i in 0..clip.frames() {
        let (rot, offset) = clip.frame(i);
        let mut pose = Pose::REST;
        pose.rot[..DRIVEN].copy_from_slice(&rot);
        pose.offset = offset;
        // (Where the body is moves nothing of its arms.)
        let still = Pose {
            offset: Vec3::ZERO,
            ..pose
        };
        let skin = skin_matrices(held.rig.pivots, held.rig.mask, &still);
        let to = held.grip.attach(held.grip.left, &held.rig, &skin);
        let before = out.last();
        let haft = along(to.transform_vector3(Vec3::X), before.map(|f| f.haft));
        let side = |hand: usize| out.last().map_or(Vec3::NEG_Z, |f| f.arms[hand].side);
        let arms = [0, 1].map(|h| Arm::of(&held.rig, &skin, HANDS[h], side(h)));
        let fores = [0, 1].map(|h| {
            let [_, elbow, wrist] = arms[h].at;
            along(wrist - elbow, out.last().map(|f| f.fores[h]))
        });
        out.push(Frame {
            pose,
            haft,
            fores,
            arms,
        });
    }
    out
}

/// The stretches of `true`, from and to the last of each.
fn runs(all: &[bool]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (i, _) in all.iter().enumerate().filter(|(_, on)| **on) {
        match out.last_mut() {
            Some((_, to)) if *to + 1 == i => *to = i,
            _ => out.push((i, i)),
        }
    }
    out
}

/// Where a roll leaps (or something else of the hand was changed), with room on either side, within
/// what `may` be touched.
fn windows(angles: &[f32], other: &[bool], may: &[bool], leaps: f32, fps: f32) -> Vec<bool> {
    let room = (ROOM * fps).round() as usize;
    let mut out = vec![false; angles.len()];
    for i in 1..angles.len() {
        let by = wrapped(angles[i] - angles[i - 1]).abs() * fps / 60.0;
        if !(may[i] && may[i - 1]) || by <= leaps && other[i] == other[i - 1] && !other[i] {
            continue;
        }
        let from = (0..i).rev().take(room).take_while(|k| may[*k]).last();
        let to = (i..angles.len()).take(room).take_while(|k| may[*k]).last();
        out[from.unwrap_or(i)..=to.unwrap_or(i)].fill(true);
    }
    out
}

/// The angles with every window's gone over slowly: near the ones they are (`firm`: how much that
/// counts, a frame) and with no quick step. A window ends as the frames beside it are.
fn slowly(angles: &mut [f32], firm: &[f32], window: &[bool], most: f32, fps: f32) {
    let step = TAU / STEPS as f32;
    let pace = 60.0 / fps;
    for (from, to) in runs(window) {
        // (Its first frame and its last are what they are: it goes on from something and into
        // something.)
        let (from, to) = (from.max(1), to.min(angles.len().saturating_sub(2)));
        if from > to {
            continue;
        }
        let (before, after) = (from - 1, to + 1);
        let need =
            |i: usize, state: usize| firm[i] * (1.0 - (angles[i] - state as f32 * step).cos());
        let ends = |i: usize, state: usize| {
            let off = wrapped(angles[i] - state as f32 * step).abs();
            if off <= step { off } else { 1e6 + off * 1e3 }
        };
        let most = ((most * pace / step).floor() as isize).max(1);
        let goes: Vec<(isize, f32)> = (-most..=most)
            .map(|by| {
                let rate = by as f32 * step / pace;
                (by, PACE * rate * rate * pace)
            })
            .collect();
        let mut cost: Vec<f32> = (0..STEPS).map(|s| ends(before, s)).collect();
        let mut came: Vec<Vec<u8>> = Vec::new();
        for i in from..=after {
            let mut by = vec![0u8; STEPS];
            let mut now = vec![f32::MAX; STEPS];
            for s in 0..STEPS {
                for (way, (go, price)) in goes.iter().enumerate() {
                    let was = (s as isize - go).rem_euclid(STEPS as isize) as usize;
                    if cost[was] + price < now[s] {
                        (now[s], by[s]) = (cost[was] + price, way as u8);
                    }
                }
                now[s] += match i == after {
                    true => ends(i, s),
                    false => need(i, s) * pace,
                };
            }
            came.push(by);
            cost = now;
        }
        // (Back along the way that was the cheapest, as angles that go on without a wrap.)
        let mut state = (0..STEPS)
            .min_by(|a, b| cost[*a].total_cmp(&cost[*b]))
            .unwrap_or(0);
        let mut angle = state as f32 * step;
        let mut path = vec![angle];
        for by in came.iter().rev() {
            let go = goes[usize::from(by[state])].0;
            angle -= go as f32 * step;
            state = (state as isize - go).rem_euclid(STEPS as isize) as usize;
            path.push(angle);
        }
        path.reverse();
        // (The frames beside it are what they are, a hair off a step.)
        path[0] += wrapped(angles[before] - path[0]);
        if let Some(end) = path.last_mut() {
            *end += wrapped(angles[after] - *end);
        }
        for (at, angle) in (1..).zip(&mut angles[from..=to]) {
            let half = (SMOOTH / pace).round() as usize;
            let half = half.min(at).min(path.len() - 1 - at);
            let (mut sum, mut all) = (0.0, 0.0);
            for k in 0..=2 * half {
                let off = k as f32 - half as f32;
                let share = 0.5 + 0.5 * (PI * off / (half as f32 + 1.0)).cos();
                let k = (at + k).saturating_sub(half).min(path.len() - 1);
                sum += path[k] * share;
                all += share;
            }
            *angle = sum / all;
        }
    }
}

/// The left hand's thumb kept to one end of the haft for as long as it is on it: as it came to it
/// and as it leaves it, else as it is for the most of the time. (The game turns that hand over as it
/// slides along the haft, and over again.) In which frames the hand is another than it was.
fn one_way(all: &mut [Quat], on: &[bool], fps: f32, haft: impl Fn(usize) -> Vec3) -> Vec<bool> {
    let thumb = turn_of(&grip_left()) * Vec3::X;
    let across = |i: usize, q: Quat| {
        let (haft, fingers) = (haft(i), q * Vec3::Y);
        (fingers - haft * fingers.dot(haft)).normalize_or(haft.any_orthonormal_vector())
    };
    let was: Vec<f32> = (0..all.len())
        .map(|i| {
            let (haft, thumb) = (haft(i), all[i] * thumb);
            let up = across(i, all[i]).cross(haft);
            thumb.dot(up).atan2(thumb.dot(haft))
        })
        .collect();
    let mut window = vec![false; all.len()];
    for (from, to) in runs(on) {
        let leaps = (from..to).any(|i| wrapped(was[i] - was[i + 1]).abs() * fps / 60.0 > LEAPS);
        let far = |i: usize| wrapped(was[i] - was[from]).abs() > PI * 0.5;
        window[from..=to].fill(leaps || (from..=to).any(far));
    }
    let mut now = was.clone();
    slowly(&mut now, &vec![THUMB; all.len()], &window, MOST, fps);
    let mut out = vec![false; all.len()];
    for i in (0..all.len()).filter(|i| window[*i]) {
        let by = wrapped(now[i] - was[i]);
        all[i] = (Quat::from_axis_angle(across(i, all[i]), by) * all[i]).normalize();
        out[i] = by.abs() > LEAPS;
    }
    out
}

/// A hand that is on no weapon where it leaps against its own forearm: the mean of the frames about
/// it, of the more of them the nearer to the leap. In which frames.
fn loose(
    arms: &mut [Arm],
    fores: &[Quat],
    free: &[bool],
    (rig, left): (&Rig<'_>, bool),
    fps: f32,
) -> Vec<bool> {
    let n = arms.len();
    let mut out = vec![false; n];
    let mut hands: Vec<Quat> = Vec::with_capacity(n);
    for (arm, fore) in arms.iter().zip(fores) {
        let q = (fore.inverse() * arm.hand).normalize();
        let same = hands.last().is_none_or(|b: &Quat| b.dot(q) >= 0.0);
        hands.push(if same { q } else { -q });
    }
    let leaps: Vec<usize> = (1..n)
        .filter(|i| free[*i] && free[i - 1])
        .filter(|i| hands[*i].angle_between(hands[i - 1]) * fps / 60.0 > LEAPS)
        .collect();
    let wide = (LOOSE * fps).round();
    for i in (1..n.saturating_sub(1)).filter(|i| free[*i]) {
        let far = leaps.iter().map(|l| (*l as f32 - 0.5 - i as f32).abs());
        let far = far.fold(f32::MAX, f32::min);
        let half = (wide * (2.0 - far / wide).clamp(0.0, 1.0)) as usize;
        // (Up to where it is on the weapon, and to the ends, it is what it was.)
        let room = (1..=half).take_while(|k| i >= *k && i + k < n && free[i - k] && free[i + k]);
        let half = room.last().unwrap_or(0);
        if half == 0 {
            continue;
        }
        let mut sum = glam::Vec4::ZERO;
        for k in 0..=2 * half {
            let off = (k as f32 - half as f32) / (half as f32 + 1.0);
            sum += glam::Vec4::from(hands[i + k - half]) * (0.5 + 0.5 * (PI * off).cos());
        }
        let hand = (fores[i] * Quat::from_vec4(sum).normalize()).normalize();
        let was = arms[i].twist(rig, left);
        arms[i].hand = hand;
        let more = wrapped(arms[i].twist(rig, left) - was);
        arms[i].twists[1] = wrapped(arms[i].twists[1] + more * 0.5);
        out[i] = true;
    }
    out
}

/// The sides of an elbow as angles about the line from the shoulder to the wrist, from a direction
/// that goes along with that line and does not turn about it; and those directions.
fn swings(arms: &[Arm]) -> Vec<(f32, Vec3)> {
    let mut out: Vec<(f32, Vec3)> = Vec::with_capacity(arms.len());
    let along = |a: &Arm| (a.at[2] - a.at[0]).normalize_or(Vec3::X);
    for (i, arm) in arms.iter().enumerate() {
        let line = along(arm);
        let from = match i.checked_sub(1) {
            Some(b) => Quat::from_rotation_arc(along(&arms[b]), line) * out[b].1,
            None => arm.side,
        };
        let from = (from - line * from.dot(line)).normalize_or(arm.side);
        out.push((
            line.dot(from.cross(arm.side)).atan2(from.dot(arm.side)),
            from,
        ));
    }
    out
}

/// The elbow and the two bones of an arm where one of them leaps, and all through `rolled`: slowly
/// too. (An elbow that comes to the end of its reach goes over to its other side, and a forearm's
/// half of its hand's twist wraps.) Of each stretch what leaves the least of quick steps in the arm's
/// bones is taken, and that may be nothing. In which frames the arm is another now.
fn elbows(rig: &Rig<'_>, left: bool, arms: &mut [Arm], rolled: &[bool], fps: f32) -> Vec<bool> {
    let n = arms.len();
    let (none, may) = (vec![false; n], vec![true; n]);
    let swings = swings(arms);
    let was = [
        swings.iter().map(|s| s.0).collect::<Vec<f32>>(),
        arms.iter().map(|a| a.twists[0]).collect(),
        arms.iter().map(|a| a.twists[1]).collect(),
    ];
    let mut window = rolled.to_vec();
    for signal in &was {
        let more = windows(signal, &none, &may, LEAPS, fps);
        window.iter_mut().zip(more).for_each(|(w, m)| *w |= m);
    }
    // (A straight arm has its elbow on no side.)
    let out = |a: &Arm| {
        let [first, middle, last] = a.at;
        let line = (last - first).normalize_or(Vec3::X);
        ((middle - first).cross(line).length() / 3.0).clamp(0.05, 1.0)
    };
    let mut slow = was.clone();
    slowly(
        &mut slow[0],
        &arms.iter().map(out).collect::<Vec<f32>>(),
        &window,
        MOST,
        fps,
    );
    slowly(&mut slow[1], &vec![0.5; n], &window, MOST, fps);
    slowly(&mut slow[2], &vec![0.5; n], &window, MOST, fps);
    let with = |ways: usize, i: usize| {
        let of = |s: usize| {
            if ways >> s & 1 == 1 {
                slow[s][i]
            } else {
                was[s][i]
            }
        };
        let mut arm = arms[i];
        let line = (arm.at[2] - arm.at[0]).normalize_or(Vec3::X);
        if ways & 1 == 1 {
            arm.side = Quat::from_axis_angle(line, of(0)) * swings[i].1;
            arm = arm.moved(arm.at[2], arm.hand);
        }
        arm.twists = [of(1), of(2)];
        arm
    };
    let mut now = arms.to_vec();
    for (from, to) in runs(&window) {
        let around = from.saturating_sub(1)..=(to + 1).min(n - 1);
        let quick = |ways: usize| {
            let arm = |i: usize| match (from..=to).contains(&i) {
                true => with(ways, i),
                false => arms[i],
            };
            let turns: Vec<[Quat; 3]> = around.clone().map(|i| arm(i).turns(rig, left)).collect();
            let steps = turns
                .windows(2)
                .flat_map(|w| [0, 1, 2].map(|b| w[0][b].angle_between(w[1][b])));
            steps
                .map(|by| (by * fps / 60.0 - MOST).max(0.0).powi(2))
                .sum::<f32>()
        };
        let ways = (0..8).map(|w| (w, quick(w)));
        // (Nothing, where it is hardly better.)
        let best =
            ways.min_by(|a, b| (a.1 + 0.01 * a.0 as f32).total_cmp(&(b.1 + 0.01 * b.0 as f32)));
        let best = best.map_or(0, |b| b.0);
        for i in from..=to {
            now[i] = with(best, i);
            window[i] = best > 0 || rolled[i];
        }
    }
    arms.copy_from_slice(&now);
    window
}

/// The hand of an arm turned slowly about the haft, and the arm brought to it: the haft stays in the
/// middle of the palm. In which frames. (Nothing of a hand while it is not on the weapon.)
fn rolled(all: &[Frame], arms: &mut [Arm], held: &Held<'_>, left: bool, fps: f32) -> Vec<bool> {
    let n = all.len();
    let leads = left == held.grip.left;
    let on = |i: usize| leads || held.on.get(i).is_some_and(|on| *on > 0.0);
    let may: Vec<bool> = (0..n).map(on).collect();
    let mut hands: Vec<Quat> = arms.iter().map(|a| a.hand).collect();
    let over = match leads || !left {
        false => one_way(&mut hands, &may, fps, |i| all[i].haft * Vec3::X),
        true => vec![false; n],
    };
    // The roll of the hand about the haft: where its fingers point, across that.
    let roll = |i: usize| {
        let points = all[i].haft.inverse() * (hands[i] * Vec3::Y);
        points.z.atan2(points.y)
    };
    let mut rolls: Vec<f32> = (0..n).map(roll).collect();
    let (leaps, most) = if leads { LEADS } else { (LEAPS, MOST) };
    let window = windows(&rolls, &over, &may, leaps, fps);
    if !window.contains(&true) {
        return window;
    }
    // (A hand that runs on from its forearm wants a roll; where the forearm is along the haft any is
    // as good. The leading one has the weapon's edge with it.)
    let cuts = |i: usize| {
        let t = i as f32 / fps;
        held.cuts.is_some_and(|(from, to)| (from..=to).contains(&t))
    };
    let firm = |i: usize| match leads {
        true if cuts(i) => CUTS,
        true => 1.0,
        false => {
            let fore = (arms[i].at[2] - arms[i].at[1]).normalize_or(Vec3::Z);
            fore.cross(all[i].haft * Vec3::X).length().max(0.05)
        }
    };
    let firm: Vec<f32> = (0..n).map(firm).collect();
    let was = rolls.clone();
    slowly(&mut rolls, &firm, &window, most, fps);
    let radius = match leads {
        false => held.grip.second.map_or(held.grip.radius, |s| s.radius),
        true => held.grip.radius,
    };
    let (_, bones) = Limb::arm(left).bones();
    let prop = if left { bone::PROP_L } else { bone::PROP_R };
    let palm = held.rig.pivots[prop] - held.rig.pivots[bones[2]] + held.rig.seat(left, radius);
    for i in (0..n).filter(|i| window[*i]) {
        let axis = all[i].haft * Vec3::X;
        let hand = (Quat::from_axis_angle(axis, rolls[i] - was[i]) * hands[i]).normalize();
        let arm = arms[i];
        let there = arm.at[2] + arm.hand * palm;
        let mut moved = arm.moved(there - hand * palm, hand);
        let more = wrapped(moved.twist(&held.rig, left) - arm.twist(&held.rig, left));
        moved.twists[1] = wrapped(arm.twists[1] + more * 0.5);
        arms[i] = moved;
    }
    window
}

/// The movement with its hands turning slowly, and where they did not; the clip itself where they
/// did.
pub fn steady(clip: &Clip, held: &Held<'_>) -> (Clip, Vec<Turned>) {
    let n = clip.frames();
    if n < 4 {
        return (clip.clone(), Vec::new());
    }
    if held.round {
        return round(clip, held);
    }
    let fps = f32::from(clip.fps.max(1));
    let mut all = frames(clip, held);
    let mut told = Vec::new();
    let mut changed = vec![false; n];
    for (h, left) in HANDS.into_iter().enumerate() {
        let mut arms: Vec<Arm> = all.iter().map(|f| f.arms[h]).collect();
        let mut window = rolled(&all, &mut arms, held, left, fps);
        if left != held.grip.left {
            let free = |i: usize| held.on.get(i).is_none_or(|on| *on <= 0.0);
            let free: Vec<bool> = (0..n).map(free).collect();
            let fores: Vec<Quat> = all.iter().map(|f| f.fores[h]).collect();
            let more = loose(&mut arms, &fores, &free, (&held.rig, left), fps);
            window.iter_mut().zip(more).for_each(|(w, m)| *w |= m);
        }
        let window = elbows(&held.rig, left, &mut arms, &window, fps);
        told.extend(runs(&window).into_iter().map(|(from, to)| Turned {
            left,
            from: from as f32 / fps,
            to: to as f32 / fps,
        }));
        for i in (0..n).filter(|i| window[*i]) {
            arms[i].put(&held.rig, left, &mut all[i].pose);
            changed[i] = true;
        }
    }
    if told.is_empty() {
        return (clip.clone(), told);
    }
    let mut out = clip.clone();
    for (i, frame) in all.iter().enumerate().filter(|(i, _)| changed[*i]) {
        let mut rot = [Quat::IDENTITY; DRIVEN];
        rot.copy_from_slice(&frame.pose.rot[..DRIVEN]);
        out.put_frame(i, &pack_frame(&rot, frame.pose.offset));
    }
    told.sort_by(|a, b| a.from.total_cmp(&b.from));
    (out, told)
}

/// The same of what goes round: the middle one of three rounds.
fn round(clip: &Clip, held: &Held<'_>) -> (Clip, Vec<Turned>) {
    let last = clip.frames() - 1;
    let on: Vec<f32> = match held.on.len() == last + 1 {
        true => (0..=3 * last).map(|i| held.on[i % last]).collect(),
        false => Vec::new(),
    };
    let once = Held {
        on: &on,
        round: false,
        ..*held
    };
    let (three, told) = steady(&clip.rounds(3), &once);
    if told.is_empty() {
        return (clip.clone(), told);
    }
    let mut out = three.cut(last, 2 * last);
    (out.key, out.looped, out.stride) = (clip.key.clone(), clip.looped, clip.stride);
    (out.strike, out.rest) = (clip.strike, clip.rest);
    let long = clip.seconds();
    let told = told.into_iter().filter_map(|t| {
        let (from, to) = ((t.from - long).max(0.0), (t.to - long).min(long));
        (from < to).then_some(Turned { from, to, ..t })
    });
    (out, told.collect())
}

/// How far an arm is wrung in a pose, radians: its forearm about itself, beside how the elbow alone has
/// it, and its hand about the forearm.
pub fn wrung(rig: &Rig<'_>, pose: &Pose, left: bool) -> f32 {
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let arm = Arm::of(rig, &skin, left, Vec3::NEG_Z);
    let fore = arm.twists[1];
    fore.abs() + wrapped(arm.twist(rig, left) - fore).abs()
}

/// What a hand is twisted about its forearm shared with that one, half and half, as the game's own
/// solver has it: neither the wrist nor the elbow is wrung alone. Nothing moves by it.
pub fn shared(rig: &Rig<'_>, pose: &mut Pose, left: bool) {
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let mut arm = Arm::of(rig, &skin, left, Vec3::NEG_Z);
    arm.twists = [arm.twists[0], arm.twist(rig, left).clamp(-2.6, 2.6) * 0.5];
    arm.put(rig, left, pose);
}

/// How far each hand turns from one pose to the next beyond the swing of what it goes along with,
/// degrees, the right one first: a hand on the weapon beyond the weapon's, a free one beyond its own
/// forearm's. A weapon that is struck with turns its hands with it, and that is no hand that turns
/// over; a weapon that rolls in its place is. `on`: the second hand is on the weapon in both.
pub fn turns(rig: &Rig<'_>, grip: &Grip, before: &Pose, now: &Pose, on: bool) -> [f32; 2] {
    let of = |pose: &Pose| {
        let skin = skin_matrices(rig.pivots, rig.mask, pose);
        let haft = grip
            .attach(grip.left, rig, &skin)
            .transform_vector3(Vec3::X);
        HANDS.map(|left| {
            let [_, fore, hand] = Limb::arm(left).bones().1;
            let joint = |b: usize| skin[b].transform_point3(rig.pivots[b]);
            let goes = if on || left == grip.left {
                haft
            } else {
                joint(hand) - joint(fore)
            };
            (goes.normalize_or(Vec3::X), turn_of(&skin[hand]))
        })
    };
    let (was, is) = (of(before), of(now));
    [0, 1].map(|h| {
        let swing = Quat::from_rotation_arc(was[h].0, is[h].0);
        (swing * was[h].1).angle_between(is[h].1).to_degrees()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blow::Outline;
    use crate::grip::{Hull, Palm, Second};
    use crate::reach::{Chain, PULLS, both_on};
    use crate::rig::{ALL_BONES, rest_pivots};
    use gm_core::vocab::ArchetypeFrame;

    const FRAMES: usize = 91;

    fn grip() -> Grip {
        Grip {
            palm: 0.0,
            radius: 0.8,
            outline: Outline {
                lo: -10.0,
                hi: 40.0,
                ..Outline::default()
            },
            second: Some(Second {
                at: 9.0,
                apart: 0.0,
                off: 0.0,
                radius: 0.8,
                palm: Palm::Nearest,
                slide: 0.0,
                states: 0,
            }),
            ..Grip::default()
        }
    }

    /// A body that lifts a haft in both hands, a second and a half at 60 frames; in the frames of
    /// `over` its left hand lies the other way round it.
    fn lifts(pivots: &[Vec3; BONES], over: std::ops::Range<usize>) -> Clip {
        let (rig, grip) = (rig(pivots), grip());
        let mut data = Vec::new();
        for i in 0..FRAMES {
            let mut pose = Pose::REST;
            let up = i as f32 / FRAMES as f32;
            pose.rot[bone::SPINE] = Quat::from_rotation_y(0.2 * up);
            let skin = skin_matrices(pivots, ALL_BONES, &pose);
            let right = Chain::of(&rig, &skin, Limb::ArmR);
            let to = right.at[0] + Vec3::new(9.0, 6.0, -4.0 + 9.0 * up);
            right.bend(&mut pose, to, Quat::from_rotation_z(1.2) * right.end());
            both_on(&mut pose, &rig, &grip, None, 1.0, PULLS);
            if over.contains(&i) {
                let skin = skin_matrices(pivots, ALL_BONES, &pose);
                let haft = grip.attach(false, &rig, &skin).transform_vector3(Vec3::X);
                let left = Chain::of(&rig, &skin, Limb::ArmL);
                let hand = Quat::from_axis_angle(haft.normalize(), 2.6) * left.end();
                left.bend(&mut pose, left.at[2], hand);
                both_on(&mut pose, &rig, &grip, None, 1.0, PULLS);
            }
            let mut rot = [Quat::IDENTITY; DRIVEN];
            rot.copy_from_slice(&pose.rot[..DRIVEN]);
            data.extend_from_slice(&pack_frame(&rot, Vec3::ZERO));
        }
        Clip::new("lifts", 60, false, 0.0, data)
    }

    fn rig(pivots: &[Vec3; BONES]) -> Rig<'_> {
        Rig {
            pivots,
            mask: ALL_BONES,
            hull: Hull::default(),
            hands: None,
        }
    }

    /// The most a hand turns beyond the weapon in a frame, degrees, and how far the haft and the left
    /// palm on it are from another movement's, units.
    fn told(clip: &Clip, was: &Clip, pivots: &[Vec3; BONES]) -> (f32, f32) {
        let (rig, grip) = (rig(pivots), grip());
        let at = |clip: &Clip, i: usize| clip.sample(i as f32 / 60.0, 30.0);
        let steps = (1..FRAMES).map(|i| turns(&rig, &grip, &at(clip, i - 1), &at(clip, i), true));
        let most = steps.flatten().fold(0.0, f32::max);
        let off = (0..FRAMES).map(|i| {
            let on = |clip: &Clip| {
                let pose = at(clip, i);
                let skin = skin_matrices(pivots, ALL_BONES, &pose);
                let to = grip.attach(false, &rig, &skin);
                let palm = crate::reach::palm_on(&rig, &pose, &grip).expect("a palm");
                (to.transform_point3(Vec3::X * 40.0), palm)
            };
            let (a, b) = (on(clip), on(was));
            a.0.distance(b.0).max(a.1.distance(b.1))
        });
        (most, off.fold(0.0, f32::max))
    }

    #[test]
    fn a_hand_that_turns_over_turns_slowly_and_nothing_else_is_changed() {
        let pivots = rest_pivots(ArchetypeFrame::Striker);
        let (grip, on) = (grip(), vec![1.0; FRAMES]);
        let held = Held {
            rig: rig(&pivots),
            grip: &grip,
            on: &on,
            cuts: None,
            round: false,
        };
        let still = lifts(&pivots, 0..0);
        assert_eq!(steady(&still, &held), (still.clone(), Vec::new()));
        // Over from the middle on: it goes there in many frames, and is there in the end.
        let over = lifts(&pivots, 45..FRAMES);
        assert!(told(&over, &over, &pivots).0 > 100.0);
        let (slow, turned) = steady(&over, &held);
        let (most, off) = told(&slow, &over, &pivots);
        assert!(most < 25.0 && off < 0.15, "{most} {off}");
        assert!(
            turned
                .iter()
                .all(|t| t.left && t.from < 0.75 && t.to > 0.75),
            "{turned:?}"
        );
        for i in (0..10).chain(80..FRAMES) {
            assert_eq!(slow.frame(i), over.frame(i), "{i}");
        }
        // Over for a moment: that is no turn worth going round for, and it stays as it was.
        let (slow, _) = steady(&lifts(&pivots, 40..46), &held);
        let (most, _) = told(&slow, &still, &pivots);
        assert!(most < 6.0, "{most}");
        // Off the weapon it is not asked where the haft is.
        let free = Held { on: &[], ..held };
        let (loose, turned) = steady(&over, &free);
        assert!(!turned.is_empty() && loose.frame(0) == over.frame(0));
    }

    #[test]
    fn what_goes_round_is_steadied_across_its_end() {
        let pivots = rest_pivots(ArchetypeFrame::Striker);
        let (grip, on) = (grip(), vec![1.0; FRAMES]);
        let mut held = Held {
            rig: rig(&pivots),
            grip: &grip,
            on: &on,
            cuts: None,
            round: true,
        };
        // (One pose all the way, turned over from the fifth frame on: the leaps are at its start and
        // where it begins again.)
        let mut clip = lifts(&pivots, 0..0);
        let over = lifts(&pivots, 0..FRAMES);
        for i in 0..FRAMES {
            let (rot, offset) = if (5..FRAMES - 1).contains(&i) {
                over.frame(40)
            } else {
                clip.frame(40)
            };
            clip.put_frame(i, &pack_frame(&rot, offset));
        }
        let (slow, turned) = steady(&clip, &held);
        assert!(!turned.is_empty() && slow.frames() == clip.frames());
        let at = |i: usize| slow.sample((i % (FRAMES - 1)) as f32 / 60.0, 30.0);
        let steps = (1..2 * FRAMES).map(|i| turns(&held.rig, held.grip, &at(i - 1), &at(i), true));
        let most = steps.flatten().fold(0.0, f32::max);
        assert!(most < 25.0, "{most}");
        held.round = false;
        assert_ne!(steady(&clip, &held).0, slow);
    }
}
