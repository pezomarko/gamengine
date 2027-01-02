//! The first person's view model (LOOK.md 6.4): the own body's arms with what they hold.
//! The hold is the grip's row solved on this body (`gm_model::grip::in_view`): the same
//! seat on the palm, the same closed fingers and the same skin, sleeve and glove as the
//! others see. The view says only where the fist is in the frame and what moves it there.

use glam::{Mat4, Vec3, Vec4};
use gm_model::Pose;
use gm_model::grip::{in_view, in_view_at};
use gm_model::hand::{HandShape, shaped_with};
use gm_model::rig::{BODY_BONES, BONES, bone};

use super::{Avatars, Body, InHand, rig_of};
use crate::characters::{CharacterDraw, Characters, Veil};

/// Where the fist that holds rests, from the eye: along the look, to the right (to the left
/// for a weapon whose own hand is the left), up; in lengths of the body's own arm, shoulder
/// to palm, so that every body has its fist in the same place of the frame and the ends of
/// its arms out of it. Most of a metre out: a view model is seen, the fight is looked at.
const FIST: Vec3 = Vec3::new(1.37, 0.58, -0.53);

/// The length of a body's arm, shoulder to palm.
fn arm(pivots: &[Vec3; BONES]) -> f32 {
    let to = |a: usize, b: usize| pivots[a].distance(pivots[b]);
    to(bone::UPPER_ARM_R, bone::FOREARM_R)
        + to(bone::FOREARM_R, bone::HAND_R)
        + to(bone::HAND_R, bone::PROP_R)
}

/// What moves the view model this frame, each in its own measure.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewMotion {
    /// The stride's phase, in strides: the bob, a figure of eight a stride long.
    pub stride: f32,
    /// A launch's kick: 1 at the release, falling to 0.
    pub kick: f32,
    /// −1 drawn back in a wind-up, +1 across at the end of a cut, 0 at rest.
    pub swing: f32,
    /// How far along a reload is (MODES.md 3.2), 0 when none.
    pub reload: f32,
}

/// The view model's frame: from axes along the look (+X), to the left (+Y) and up (+Z),
/// with the fist at the origin, to the world.
fn place((eye, yaw, pitch): (Vec3, f32, f32), left: bool, arm: f32, m: ViewMotion) -> Mat4 {
    let fist = FIST * arm;
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    let forward = Vec3::new(cp * cy, cp * sy, -sp);
    let right = Vec3::new(sy, -cy, 0.0);
    let up = right.cross(forward).normalize_or(Vec3::Z);
    let bob = Vec3::new(
        (m.stride * std::f32::consts::TAU).sin() * 0.6,
        0.0,
        (m.stride * 2.0 * std::f32::consts::TAU).sin() * 0.4,
    );
    // A swing carries it across the view (LOOK.md 13): drawn back to the right in the
    // windup (`swing` under 0), cut across to the left (over 0).
    // The reload (MODES.md 3.2): the weapon is brought down and rolled over to the left to
    // be worked, with the off hand's bob at it, and raised again at the end.
    let working = if m.reload > 0.0 {
        let ease = |x: f32| x * x * (3.0 - 2.0 * x);
        ease((m.reload / 0.22).min(1.0)) * ease(((1.0 - m.reload) / 0.22).min(1.0))
    } else {
        0.0
    };
    let busy = working * (m.reload * 9.0 * std::f32::consts::TAU).sin();
    let side = if left { -1.0 } else { 1.0 };
    let at = eye
        + forward * (fist.x - m.kick * 4.0 + m.swing.max(0.0) * 4.0 - working * 3.0)
        + right * (fist.y * side + bob.x - m.swing * 14.0 - working * 3.0)
        + up * (fist.z + bob.z + m.swing.abs() * 2.0 - working * 4.5 + busy * 0.6);
    let basis = Mat4::from_cols(
        forward.extend(0.0),
        (-right).extend(0.0),
        up.extend(0.0),
        at.extend(1.0),
    );
    // Tipped up by the kick and turned a little inward.
    let tip = Mat4::from_rotation_y((-(4.0 + m.kick * 14.0f32) + working * 24.0).to_radians());
    let inward =
        Mat4::from_rotation_z((8.0f32 * side + m.swing * 62.0 + working * 18.0).to_radians())
            * Mat4::from_rotation_x(
                (m.swing * -35.0f32 - working * 40.0 + busy * 3.0).to_radians(),
            );
    basis * inward * tip
}

/// The bones whose parts the view leaves out: all but the arms that hold (right, left).
fn unseen(arms: [bool; 2]) -> u32 {
    // (With the shoulder's cap: a sleeve is shut by it.)
    let arm = |bones: [usize; 4]| bones.iter().fold(0u32, |mask, b| mask | 1 << b);
    let mut seen = 0;
    if arms[0] {
        seen |= arm([
            bone::CLAVICLE_R,
            bone::UPPER_ARM_R,
            bone::FOREARM_R,
            bone::HAND_R,
        ]);
    }
    if arms[1] {
        seen |= arm([
            bone::CLAVICLE_L,
            bone::UPPER_ARM_L,
            bone::FOREARM_L,
            bone::HAND_L,
        ]);
    }
    ((1 << BODY_BONES) - 1) & !seen
}

impl Avatars {
    /// The view model (LOOK.md 6.4) of the own `body`: what it holds in `prop`, at the
    /// bottom of the frame seen from `eye` (its place, yaw and pitch), in the hand or the
    /// two hands that hold it.
    pub fn view_model(
        &mut self,
        body: &Body,
        characters: &Characters,
        eye: (Vec3, f32, f32),
        motion: ViewMotion,
        light: [f32; 3],
    ) {
        let Some(prop) = body.prop else { return };
        let (slot, tint) = self.model_of(body);
        let tint = [0, 1, 2].map(|i| tint[i] * body.tint[i]);
        let Some(info) = characters.info(slot) else {
            return;
        };
        let grip = self.grip_of(Some(prop));
        let row = grip.unwrap_or_default();
        let held = in_view(&rig_of(info), &row);
        // Where the weapon is this frame, and where the body stands to it: what the stride
        // and the kick move they move whole; a blow and a reload move the weapon, and the
        // arm goes after it.
        let still = ViewMotion {
            swing: 0.0,
            reload: 0.0,
            ..motion
        };
        let on_palm = Mat4::from_translation(-held.palm);
        let arm = arm(&info.pivots);
        let weapon = place(eye, row.left, arm, motion) * on_palm * held.prop;
        let look = gm_core::sim::view_dir(eye.1, eye.2);
        // (What is the left hand's is a bow: it shoots past its grip, not off its upper limb.)
        let end = if row.left { 0.0 } else { row.outline.hi };
        self.view_tip = Some((weapon.transform_point3(Vec3::X * end), look));
        let stands = place(eye, row.left, arm, still) * on_palm;
        let (mut pose, attach) = in_view_at(&rig_of(info), &row, &held, stands.inverse() * weapon);
        let world = weapon * attach.inverse();
        self.in_view = Some((weapon, row.outline.hi));
        if let Some(hands) = info.hands.as_ref() {
            let main = [InHand::of(Some(prop), false, grip), InHand::Nothing];
            let shapes = InHand::both(main, grip, held.arms == [true; 2])
                .map(|h| h.shape(HandShape::Relaxed));
            pose = shaped_with(&mut self.closed, hands, shapes, pose);
        }
        let hide = unseen(held.arms);
        let draw = |slot: usize, pose: Pose, tint: [f32; 3], attach: Option<Mat4>, hide: u32| {
            CharacterDraw {
                slot,
                world,
                pose,
                tint,
                glow: if attach.is_some() {
                    [0.0; 3]
                } else {
                    body.glow()
                },
                light,
                attach,
                hide,
                veil: Veil::NONE,
                ground: Vec4::ZERO,
            }
        };
        self.draws
            .push(draw(prop, Pose::default(), [1.0; 3], Some(attach), 0));
        self.draws
            .push(draw(slot, pose, tint, None, body.hide | hide));
        for overlay in body.worn.iter().flatten() {
            self.draws.push(draw(*overlay, pose, tint, None, hide));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::Model;
    use gm_model::clips::ClipSet;
    use gm_model::grip::{Grip, Hull, Rig, second_gap};
    use gm_model::hand::Hands;
    use gm_model::{rig, skin_matrices};

    fn bundle(what: &str) -> Vec<u8> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/built/content/");
        std::fs::read(format!("{dir}{what}")).expect(what)
    }

    /// The generated creatures (CONTENT.md 7.10): nobody looks out of their eyes.
    fn generated(file: &str) -> bool {
        let home = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/gen3d/creatures");
        std::path::Path::new(home)
            .join(file.replace(".gmm", ".jpg"))
            .exists()
    }

    /// Every body of the bundle that has two arms.
    fn bodies() -> Vec<(String, Model)> {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/built/content/avatars"
        );
        let mut keys: Vec<String> = std::fs::read_dir(dir)
            .expect("avatars")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".gmm") && !n.ends_with(".etc.gmm"))
            .filter(|n| !generated(n))
            .collect();
        keys.sort();
        let arms = 1u64 << bone::PROP_L | 1 << bone::PROP_R;
        keys.into_iter()
            .map(|k| {
                let m = Model::decode(&bundle(&format!("avatars/{k}"))).expect(&k);
                (k, m)
            })
            .filter(|(_, m)| m.bone_mask & arms == arms)
            .collect()
    }

    /// LOOK.md 6.4: in the first person every body of the bundle holds every weapon in its
    /// closed hand, the second on the haft where the hold has it there; the shoulders, where
    /// the arms end, are under the frame at rest; and through a blow the weapon is where the
    /// view has it while the hand stays on it.
    #[test]
    fn every_body_holds_every_weapon_in_the_view_and_shows_no_arm_s_end() {
        let set = ClipSet::decode(&bundle("clips.gmk")).expect("a set");
        let eye = (Vec3::ZERO, 0.0, 0.0);
        let mut wrong = Vec::new();
        let mut looked = 0;
        for (who, body) in bodies() {
            let pivots: [Vec3; rig::BONES] = std::array::from_fn(|b| body.pivot(b));
            let rig = Rig {
                pivots: &pivots,
                mask: body.bone_mask,
                hull: Hull::of_model(&body),
                hands: Some(Hands::of_model(&body)),
            };
            let bare = Rig {
                hull: Hull::default(),
                ..rig
            };
            let held = set
                .holds
                .iter()
                .filter_map(|(k, _)| set.grip_of(k).map(|g| (k, g)));
            // (What hangs from the arm is no view's: the off hand's.)
            for (key, grip) in held.filter(|(_, g)| g.radius > 0.0) {
                let rest = in_view(&rig, grip);
                let at_rest = place(eye, grip.left, arm(&pivots), ViewMotion::default())
                    * Mat4::from_translation(-rest.palm);
                for swing in [0.0f32, -1.0, 0.5, 1.0] {
                    let motion = ViewMotion {
                        swing,
                        ..ViewMotion::default()
                    };
                    let weapon = place(eye, grip.left, arm(&pivots), motion)
                        * Mat4::from_translation(-rest.palm)
                        * rest.prop;
                    let (pose, attach) = in_view_at(&rig, grip, &rest, at_rest.inverse() * weapon);
                    let world = weapon * attach.inverse();
                    if rest.arms == [true; 2] {
                        let gap = second_gap(&pose, &bare, grip, grip.left).expect("two");
                        if gap > 1.0 {
                            wrong
                                .push(format!("{who} {key} {swing}: the second hand {gap:.1} off"));
                        }
                    }
                    let skin = skin_matrices(&pivots, body.bone_mask, &pose);
                    for (shown, joint) in
                        rest.arms.iter().zip([bone::UPPER_ARM_R, bone::UPPER_ARM_L])
                    {
                        let s = (world * skin[joint]).transform_point3(pivots[joint]);
                        // (The frame's lower edge is 37.5 degrees under its middle, a slope of 0.77;
                        // a sleeve is cut a hand's breadth out from the joint.)
                        let under = -s.z / s.x.max(0.1);
                        if *shown && swing == 0.0 && under < 0.92 {
                            wrong.push(format!(
                                "{who} {key}: a shoulder at {under:.2}, in the frame"
                            ));
                        }
                    }
                    looked += 1;
                }
            }
        }
        assert!(looked > 1000, "{looked}");
        assert!(
            wrong.is_empty(),
            "{} of {looked}:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// What a hand holds that no row names is held by the plain grip and the view's own lay.
    #[test]
    fn a_weapon_without_a_row_is_held_too() {
        let (_, body) = bodies().swap_remove(0);
        let pivots: [Vec3; rig::BONES] = std::array::from_fn(|b| body.pivot(b));
        let rig = Rig {
            pivots: &pivots,
            mask: body.bone_mask,
            hull: Hull::default(),
            hands: Some(Hands::of_model(&body)),
        };
        let held = in_view(&rig, &Grip::PLAIN);
        assert_eq!(held.arms, [true, false]);
        let haft = held.prop.transform_vector3(Vec3::X);
        assert!(haft.x > 0.9 && haft.z > 0.1, "{haft}");
        assert_eq!(unseen(held.arms) & (1 << bone::HAND_R), 0);
        assert_ne!(unseen(held.arms) & (1 << bone::HAND_L), 0);
    }
}
