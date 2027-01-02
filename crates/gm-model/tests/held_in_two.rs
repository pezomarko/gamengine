//! A pose a play row holds in both hands (`two` of a `[[play]]` row, MODELS.md 9.1): Frost
//! Breath's, on every body of the bundle, by the bundle's own set. A row that takes the word
//! tomorrow is held to the same by `rows_held_in_two`.

use glam::{Quat, Vec3};
use gm_core::sim::anim;
use gm_model::anim::{Act, Animator, FADE_SECS, Held, Motion, RETURN_SECS};
use gm_model::clips::{ClipSet, NONE, Play, play};
use gm_model::grip::{Grip, Hull, Rig, SLIDE_LEAST, second_gap};
use gm_model::hand::Hands;
use gm_model::rig::{BONES, bone};
use gm_model::{Model, Pose, skin_matrices};

const DT: f32 = 1.0 / 60.0;

fn bundle(file: &str) -> Vec<u8> {
    let built = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/built/content/");
    std::fs::read(format!("{built}{file}")).expect(file)
}

fn set() -> ClipSet {
    ClipSet::decode(&bundle("clips.gmk")).expect("the set")
}

/// The generated creatures (CONTENT.md 7.10) hold what their rows give them, which is
/// nothing of a cast's in both hands.
fn generated(file: &str) -> bool {
    let home = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/gen3d/creatures");
    std::path::Path::new(home)
        .join(file.replace(".gmm", ".jpg"))
        .exists()
}

/// Every body of the bundle that has two arms (the straw dummy has none).
fn bodies() -> Vec<(String, Model)> {
    let built = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/built/content/avatars"
    );
    let mut keys: Vec<String> = std::fs::read_dir(built)
        .expect("avatars")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".gmm") && !n.ends_with(".etc.gmm"))
        .filter(|n| !generated(n))
        .collect();
    keys.sort();
    let arms = 1u64 << bone::HAND_L | 1 << bone::HAND_R | 1 << bone::PROP_L | 1 << bone::PROP_R;
    keys.into_iter()
        .map(|k| {
            let model = Model::decode(&bundle(&format!("avatars/{k}"))).expect("a body");
            (k.replace(".gmm", ""), model)
        })
        .filter(|(_, m)| m.bone_mask & arms == arms)
        .collect()
}

/// The rows of the set that hold what is held in both hands, each with its ability's key.
fn rows_held_in_two(set: &ClipSet) -> Vec<(&Play, &str)> {
    (set.plays.iter())
        .filter(|p| p.flags & play::TWO != 0 && p.ability != NONE)
        .map(|p| (p, set.abilities[p.ability as usize].as_str()))
        .collect()
}

/// Where the palms are on the haft in a pose: how far apart along it, how far the haft's
/// middle stands over each palm (of its radius: under −0.5 the palm is over the haft), and
/// the haft's way in the body's frame.
fn palms(body: &Model, rig: &Rig, grip: &Grip, pose: &Pose) -> (f32, f32, f32, Vec3) {
    let skin = skin_matrices(rig.pivots, body.bone_mask, pose);
    let attach = grip.attach(false, rig, &skin);
    let to = attach.inverse();
    let up = to.transform_vector3(Vec3::Z);
    let at = |b: usize| to.transform_point3(skin[b].transform_point3(rig.pivots[b]));
    let (rear, lead) = (at(bone::PROP_R), at(bone::PROP_L));
    let over = |p: Vec3| -Vec3::new(0.0, p.y, p.z).normalize_or_zero().dot(up);
    let haft = attach.transform_vector3(Vec3::X).normalize();
    (lead.x - rear.x, over(rear), over(lead), haft)
}

/// An arm's joints in a pose, in degrees: how far the elbow is bent forward (under zero it
/// is inside out), and how far the hand is twisted about the forearm and bent from it.
fn joints(rig: &Rig, pose: &Pose, left: bool) -> (f32, f32, f32) {
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let (upper, fore, hand) = if left {
        (bone::UPPER_ARM_L, bone::FOREARM_L, bone::HAND_L)
    } else {
        (bone::UPPER_ARM_R, bone::FOREARM_R, bone::HAND_R)
    };
    let turn = |b: usize| Quat::from_mat4(&skin[b]);
    // (In the T-pose the arm lies along the body's side axis and an elbow bends forward.)
    let along = (rig.pivots[hand] - rig.pivots[fore]).normalize();
    let v = (turn(upper).inverse() * turn(fore)) * along;
    let elbow = v.x.atan2(v.dot(along)).to_degrees();
    let wrist = turn(fore).inverse() * turn(hand);
    let about = Vec3::new(wrist.x, wrist.y, wrist.z).dot(along);
    let twist = (2.0 * about.atan2(wrist.w)).to_degrees();
    let twist = (twist + 180.0).rem_euclid(360.0) - 180.0;
    let bent = (wrist * along).angle_between(along).to_degrees();
    (elbow, twist.abs(), bent)
}

/// A body of the bundle with a staff in its right hand.
struct Caster<'a> {
    name: &'a str,
    staff: &'a str,
    body: &'a Model,
    rig: Rig<'a>,
    grip: &'a Grip,
    set: &'a ClipSet,
}

impl Caster<'_> {
    fn motion(&self, ability: Option<&'static str>, windup: f32) -> Motion<'_> {
        Motion {
            clips: Some(self.set),
            hold: self.set.hold_of("staff"),
            act: ability.map(|_| Act {
                windup,
                active: 0.0,
                recover: 0.0,
            }),
            ability,
            held: Some(Held {
                rig: self.rig,
                right: Some(self.grip),
                off: None,
            }),
            ..Motion::NONE
        }
    }

    /// From the strike on: the staff across and level, both palms over it a shoulder's
    /// breadth apart, no elbow inside out and no wrist wrung.
    fn held_out(&self, pose: &Pose, t: f32) {
        let Caster { name, staff, .. } = self;
        for left in [false, true] {
            let (elbow, twist, bent) = joints(&self.rig, pose, left);
            // (Measured 2026-12-27 over all bodies: elbows 18 to 86 degrees forward, a
            // wrist twisted 52 at most and bent 48.)
            assert!(
                elbow > 10.0 && twist < 60.0 && bent < 60.0,
                "{name}, {staff} at {t:.2} s, left {left}: the elbow {elbow:.0}, the wrist \
                 twisted {twist:.0} and bent {bent:.0} degrees"
            );
        }
        let p = self.rig.pivots;
        let broad = (p[bone::UPPER_ARM_L] - p[bone::UPPER_ARM_R]).length();
        let second = self.grip.second.expect("a staff is held in two");
        let (apart, rear, lead, haft) = palms(self.body, &self.rig, self.grip, pose);
        let wide = second.at.min(second.apart * broad);
        assert!(
            apart < wide + 0.5 && apart > wide * SLIDE_LEAST - 0.5,
            "{name}, {staff} at {t:.2} s: the hands {apart:.1} apart, of {wide:.1}"
        );
        assert!(
            rear < -0.5 && lead < -0.5,
            "{name}, {staff} at {t:.2} s: a palm is not over the haft ({rear:.2}, {lead:.2})"
        );
        assert!(
            haft.y > 0.9 && haft.z.abs() < 0.3,
            "{name}, {staff} at {t:.2} s: the haft lies {haft:.2}"
        );
    }

    /// The cast at a ground speed, then let go: how many frames were looked at and the
    /// second palm's worst distance from the haft.
    fn casts(&self, speed: f32) -> (usize, f32) {
        let Caster { name, staff, .. } = self;
        let hips = self.rig.pivots[bone::HIPS].z;
        let (breath, quiet) = (self.motion(Some("chill_wave"), 0.4), self.motion(None, 0.0));
        let mut a = Animator::new(anim::IDLE);
        let step = |a: &mut Animator, state: u8, m: &Motion<'_>| {
            a.advance_motion(state, false, DT, Vec3::X * speed * DT, 0.0, hips, 0.0, m)
        };
        let stands = if speed > 0.0 { anim::RUN } else { anim::IDLE };
        for _ in 0..30 {
            step(&mut a, stands, &quiet);
        }
        assert!(!a.second_on(), "{name}: a {staff} is carried in one hand");
        let (mut t, mut frames, mut worst) = (0.0, 0, 0.0f32);
        while t < 1.4 {
            let pose = step(&mut a, anim::CAST, &breath);
            t += DT;
            if t <= FADE_SECS + DT {
                continue;
            }
            let off = second_gap(&pose, &self.rig, self.grip, false).expect("a second hand");
            assert!(
                off < 0.96,
                "{name}, {staff}: {off:.2} units off at {t:.2} s"
            );
            assert!(a.second_on());
            (worst, frames) = (worst.max(off), frames + 1);
            if t >= 0.4 {
                self.held_out(&pose, t);
            }
        }
        // Let go: the second hand leaves within a fade; the staff is back at its carry
        // (upright) after the return, and not yet after a fade's length.
        let upright = |pose: &Pose| palms(self.body, &self.rig, self.grip, pose).3.z;
        let mut pose = Pose::REST;
        for _ in 0..(FADE_SECS / DT).ceil() as usize + 1 {
            pose = step(&mut a, stands, &quiet);
        }
        assert!(!a.second_on(), "{name}: the hand has left the {staff}");
        assert!(upright(&pose) < 0.96, "{name}: back in a fade's length");
        for _ in 0..((RETURN_SECS - FADE_SECS) / DT).ceil() as usize + 2 {
            pose = step(&mut a, stands, &quiet);
        }
        assert!(
            upright(&pose) > 0.98,
            "{name}: the {staff} is carried again"
        );
        (frames, worst)
    }
}

#[test]
fn frost_breath_is_held_in_both_hands_on_every_body() {
    let set = set();
    let rows = rows_held_in_two(&set);
    let breath = rows.iter().find(|(_, key)| *key == "chill_wave");
    let (row, _) = breath.expect("Frost Breath's row holds the staff in both hands");
    assert_eq!(
        set.clip_of(row).map(|c| c.key.as_str()),
        Some("staff_breath")
    );
    assert_eq!(
        row.flags & (play::TWO_OVER | play::TWO_UNDER),
        play::TWO_OVER
    );
    let (mut frames, mut worst) = (0, 0.0f32);
    for (name, body) in bodies() {
        let pivots: [Vec3; BONES] = std::array::from_fn(|b| body.pivot(b));
        let rig = Rig {
            pivots: &pivots,
            mask: body.bone_mask,
            hull: Hull::of_model(&body),
            hands: Some(Hands::of_model(&body)),
        };
        for staff in ["staff", "thorn_staff"] {
            let grip = set.grip_of(staff).expect("a staff's grip");
            // (No state of a staff's own casts brings the second hand: the row does.)
            assert!(grip.second.is_some() && !grip.two_handed(anim::CAST, false));
            let caster = Caster {
                name: &name,
                staff,
                body: &body,
                rig,
                grip,
                set: &set,
            };
            // Standing, and at the pace the row leaves a run.
            for speed in [0.0, 174.0] {
                let (looked, off) = caster.casts(speed);
                (frames, worst) = (frames + looked, worst.max(off));
            }
            // A staff's other casts stay one hand's.
            let bolt = caster.motion(Some("ice_shard"), 0.2);
            let hips = pivots[bone::HIPS].z;
            let mut a = Animator::new(anim::IDLE);
            for _ in 0..30 {
                a.advance_motion(anim::CAST, false, DT, Vec3::ZERO, 0.0, hips, 0.0, &bolt);
                assert!(
                    !a.second_on(),
                    "{name}: Ice Shard takes the {staff} in both hands"
                );
            }
        }
    }
    assert!(frames > 2_000, "{frames} frames looked at");
    assert!(worst < 0.96, "{worst}");
}

/// `play::SPIN` (MODELS.md 9.1; the director, 2026-12-28: "scythe whirlwind needs some
/// spinning"): in a wind-up the body faces its way, over the active part it turns once round
/// leftward and evenly with what it holds level and out before it, and in the recovery it
/// faces its way again; one that is stopped half way comes back by the shorter way.
#[test]
fn a_whirl_turns_the_whole_body_once_round() {
    let set = set();
    let (name, body) = bodies().swap_remove(0);
    let pivots: [Vec3; BONES] = std::array::from_fn(|b| body.pivot(b));
    let hands = Hands::of_model(&body);
    let rig = Rig {
        pivots: &pivots,
        mask: body.bone_mask,
        hull: Hull::of_model(&body),
        hands: Some(hands),
    };
    let act = Act {
        windup: 0.25,
        active: 0.24,
        recover: 0.3,
    };
    for weapon in ["scythe", "greatsword", "claymore"] {
        let grip = set.grip_of(weapon).expect(weapon);
        let motion = Motion {
            clips: Some(&set),
            hold: set.hold_of(weapon),
            act: Some(act),
            ability: Some("whirlwind"),
            held: Some(Held {
                rig,
                right: Some(grip),
                off: None,
            }),
            ..Motion::NONE
        };
        let hips = pivots[bone::HIPS].z;
        let faces = |p: &Pose| {
            let way = p.rot[bone::HIPS] * Vec3::X;
            way.y.atan2(way.x).to_degrees()
        };
        let mut a = Animator::new(anim::IDLE);
        let step = |a: &mut Animator, state| {
            a.advance_motion(state, false, DT, Vec3::ZERO, 0.0, hips, 0.0, &motion)
        };
        for _ in 0..15 {
            assert!(faces(&step(&mut a, anim::WINDUP)).abs() < 30.0);
        }
        let (mut turned, mut last, mut most) = (0.0_f32, None::<f32>, 0.0_f32);
        for n in 0..14 {
            let pose = step(&mut a, anim::SWING);
            let now = faces(&pose);
            if let Some(last) = last {
                let by = (now - last + 180.0_f32).rem_euclid(360.0) - 180.0;
                assert!(by > 0.0, "{name} {weapon}: back at {n}");
                (turned, most) = (turned + by, most.max(by));
            }
            last = Some(now);
            if n == 5 {
                // Stopped here, a quarter to a half round: it is home soon, and not all round.
                let mut stopped = a;
                let quiet = Motion {
                    ability: None,
                    act: None,
                    ..motion
                };
                for _ in 0..30 {
                    let hurt = anim::STAGGER;
                    let p =
                        stopped.advance_motion(hurt, false, DT, Vec3::ZERO, 0.0, hips, 0.0, &quiet);
                    let left = faces(&p);
                    assert!(left > -40.0, "{name} {weapon}: {left}");
                }
            }
        }
        assert!((290.0..=370.0).contains(&turned), "{weapon}: {turned}");
        assert!(most < 45.0, "{weapon}: a leap of {most}");
        for _ in 0..18 {
            assert!(faces(&step(&mut a, anim::RECOVER)).abs() < 35.0, "{weapon}");
        }
    }
}
