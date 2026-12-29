//! Where in a movement to look (LOOK.md 6.9, "From the film"): the poses that are the most unlike
//! what lies between their neighbours, the stretch in which the weapon is at its fastest, and the
//! frames in which a hand or the weapon turns over. Each is a proposal: nothing is changed by it.

use glam::{Quat, Vec3};
use gm_model::grip::Grip;
use gm_model::keyed::RATE;
use gm_model::rig::bone;
use gm_model::{Pose, skin_matrices};

use super::bodies::{Body, CM};

/// The points of a body that a pose is told by, and what each is called.
const POINTS: [(usize, &str); 10] = [
    (bone::HEAD, "head"),
    (bone::CHEST, "chest"),
    (bone::HAND_L, "left hand"),
    (bone::HAND_R, "right hand"),
    (bone::FOREARM_L, "left elbow"),
    (bone::FOREARM_R, "right elbow"),
    (bone::FOOT_L, "left foot"),
    (bone::FOOT_R, "right foot"),
    (bone::SHIN_L, "left knee"),
    (bone::SHIN_R, "right knee"),
];
/// The weapon's end goes farther than any point of the body: it counts for so much of its way.
const TIP: f32 = 0.5;
/// Of its greatest pace the weapon has so much all through a cut.
const CUTS: f32 = 0.5;
/// A turn within one frame that is seen as a jump, degrees.
pub const LEAPS: f32 = 30.0;

/// Where those points and the weapon's end are, units.
fn points(body: &Body, grip: &Grip, pose: &Pose) -> [Vec3; POINTS.len() + 1] {
    let skin = skin_matrices(&body.pivots, body.mask, pose);
    let mut out = [Vec3::ZERO; POINTS.len() + 1];
    for (to, (b, _)) in out.iter_mut().zip(POINTS) {
        *to = skin[b].transform_point3(body.pivots[b]);
    }
    let weapon = grip.attach(grip.left, &body.rig(), &skin);
    out[POINTS.len()] = weapon.transform_point3(Vec3::X * grip.outline.hi);
    out
}

/// How far two poses are apart where they are the farthest, centimetres, and what of the body it is.
pub fn apart(body: &Body, grip: &Grip, a: &Pose, b: &Pose) -> (f32, &'static str) {
    let (a, b) = (points(body, grip, a), points(body, grip, b));
    let names = POINTS.iter().map(|p| p.1).chain(["weapon's end"]);
    let far = a.iter().zip(&b).map(|(a, b)| a.distance(*b) * CM);
    let far = far.zip(names);
    far.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, ""))
}

/// The frames, in their order, whose poses are farthest from what lies between those that are taken
/// already: at the most `most`, none nearer to another than `gap`, and none once all of it is within
/// `near` centimetres. `fixed` are taken before; `may`: whether one can stand there.
pub fn extremes(
    (body, grip): (&Body, &Grip),
    poses: &[Pose],
    fixed: &[usize],
    may: impl Fn(usize) -> bool,
    (most, gap, near): (usize, usize, f32),
) -> Vec<usize> {
    let truth: Vec<_> = poses.iter().map(|p| points(body, grip, p)).collect();
    let mut keys: Vec<usize> = fixed.iter().copied().filter(|f| *f < poses.len()).collect();
    keys.extend([0, poses.len().saturating_sub(1)]);
    keys.sort_unstable();
    keys.dedup();
    let mut out = Vec::new();
    while out.len() < most {
        let mut worst = (near, None);
        for pair in keys.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let end = (to + 1).saturating_sub(gap);
            for (f, was) in truth.iter().enumerate().take(end).skip(from + gap) {
                if !may(f) {
                    continue;
                }
                let u = (f - from) as f32 / (to - from) as f32;
                let between = poses[from].blend(&poses[to], u * u * (3.0 - 2.0 * u));
                let now = points(body, grip, &between);
                let far = now.iter().zip(was).enumerate();
                let far = far.map(|(i, (a, b))| {
                    let share = if i < POINTS.len() { 1.0 } else { TIP };
                    a.distance(*b) * CM * share
                });
                let far = far.fold(0.0, f32::max);
                if far > worst.0 {
                    worst = (far, Some(f));
                }
            }
        }
        let Some(f) = worst.1 else { break };
        keys.insert(keys.partition_point(|k| *k < f), f);
        out.push(f);
    }
    out.sort_unstable();
    out
}

/// Between which frames a weapon whose end goes this way cuts: from where it comes to half its
/// greatest pace to where it falls under it again; and the frame of that greatest pace.
pub fn cut_of(tips: &[Vec3]) -> (usize, usize, usize) {
    let raw: Vec<f32> = tips.windows(2).map(|w| w[0].distance(w[1])).collect();
    // (Over three frames: a film's one frame can be a little too long.)
    let pace = |i: usize| {
        let (from, to) = (i.saturating_sub(1), (i + 2).min(raw.len()));
        raw[from..to].iter().sum::<f32>() / (to - from).max(1) as f32
    };
    let all: Vec<f32> = (0..raw.len()).map(pace).collect();
    let fastest = (0..all.len()).max_by(|a, b| all[*a].total_cmp(&all[*b]));
    let Some(fastest) = fastest else {
        return (0, 0, 0);
    };
    let slow = |i: &usize| all[*i] < all[fastest] * CUTS;
    let from = (0..fastest).rev().find(slow).map_or(0, |i| i + 1);
    let to = (fastest..all.len()).find(slow).unwrap_or(all.len());
    (from, to, fastest)
}

/// A place in a movement where something turns over within a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Leap {
    pub t: f32,
    /// What turns, and by how many degrees, the most first.
    pub what: Vec<(&'static str, f32)>,
}

impl Leap {
    /// `the left hand turns 112 degrees`.
    pub fn words(&self) -> String {
        let each = self.what.iter().enumerate().map(|(i, (what, by))| match i {
            0 => format!("the {what} turns {by:.0} degrees"),
            _ => format!("the {what} {by:.0}"),
        });
        each.collect::<Vec<_>>().join(", ")
    }
}

/// Where a hand turns by more than [`LEAPS`] from one frame to the next, in the poses of a body one
/// frame after the other. What goes on over several frames is one, at its worst. (The weapon lies in
/// the hand that leads it and turns with that.)
pub fn leaps(body: &Body, leads: bool, poses: impl Iterator<Item = Pose>) -> Vec<Leap> {
    let turns = |pose: Pose| {
        let skin = skin_matrices(&body.pivots, body.mask, &pose);
        [bone::HAND_R, bone::HAND_L].map(|b| Quat::from_mat4(&skin[b]).normalize())
    };
    let names = match leads {
        true => ["right hand", "left hand with the weapon"],
        false => ["right hand with the weapon", "left hand"],
    };
    let mut out: Vec<(usize, Leap)> = Vec::new();
    let mut was: Option<[Quat; 2]> = None;
    for (i, pose) in poses.enumerate() {
        let now = turns(pose);
        let before = was.replace(now).unwrap_or(now);
        let by = [0, 1].map(|h| before[h].angle_between(now[h]).to_degrees());
        let mut what: Vec<_> = names.into_iter().zip(by).filter(|w| w.1 > LEAPS).collect();
        if what.is_empty() {
            continue;
        }
        what.sort_by(|a, b| b.1.total_cmp(&a.1));
        let leap = Leap {
            t: i as f32 / f32::from(RATE),
            what,
        };
        match out.last_mut() {
            Some((last, one)) if *last + 1 == i => {
                *last = i;
                if leap.what[0].1 > one.what[0].1 {
                    *one = leap;
                }
            }
            _ => out.push((i, leap)),
        }
    }
    out.into_iter().map(|(_, leap)| leap).collect()
}
