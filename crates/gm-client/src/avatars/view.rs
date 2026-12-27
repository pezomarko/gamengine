//! The first person's view model (LOOK.md 6.4): the own body's arms with what they hold.
//! The hold is the grip's row solved on this body (`gm_model::grip::in_view`): the same
//! seat on the palm, the same closed fingers and the same skin, sleeve and glove as the
//! others see. The view says only where the fist is in the frame and what moves it there.

use glam::{Mat4, Vec3};
use gm_model::Pose;
use gm_model::grip::in_view;
use gm_model::hand::{HandShape, shaped_with};
use gm_model::rig::{BODY_BONES, bone};

use super::{Avatars, Body, InHand, rig_of};
use crate::characters::{CharacterDraw, Characters, Veil};

/// Where the fist that holds rests, from the eye: along the look, to the right (to the left
/// for a weapon whose own hand is the left), up. Most of a metre out: a view model is seen,
/// the fight is looked at.
const FIST: Vec3 = Vec3::new(26.0, 11.0, -10.0);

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
fn place((eye, yaw, pitch): (Vec3, f32, f32), left: bool, m: ViewMotion) -> Mat4 {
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
        + forward * (FIST.x - m.kick * 4.0 + m.swing.max(0.0) * 4.0 - working * 3.0)
        + right * (FIST.y * side + bob.x - m.swing * 14.0 - working * 3.0)
        + up * (FIST.z + bob.z + m.swing.abs() * 2.0 - working * 4.5 + busy * 0.6);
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
    let arm = |upper: usize, fore: usize, hand: usize| 1u32 << upper | 1 << fore | 1 << hand;
    let mut seen = 0;
    if arms[0] {
        seen |= arm(bone::UPPER_ARM_R, bone::FOREARM_R, bone::HAND_R);
    }
    if arms[1] {
        seen |= arm(bone::UPPER_ARM_L, bone::FOREARM_L, bone::HAND_L);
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
        let Some(info) = characters.info(slot) else {
            return;
        };
        let grip = self.grip_of(Some(prop));
        let held = in_view(&rig_of(info), &grip.unwrap_or_default());
        let mut pose = held.pose;
        if let Some(hands) = info.hands.as_ref() {
            let main = [InHand::of(Some(prop), false, grip), InHand::Nothing];
            let shapes = InHand::both(main, grip, held.arms == [true; 2])
                .map(|h| h.shape(HandShape::Relaxed));
            pose = shaped_with(&mut self.closed, hands, shapes, pose);
        }
        let left = grip.is_some_and(|g| g.left);
        let world = place(eye, left, motion) * Mat4::from_translation(-held.palm);
        let hide = unseen(held.arms);
        let draw = |slot: usize, pose: Pose, tint: [f32; 3], attach: Option<Mat4>, hide: u32| {
            CharacterDraw {
                slot,
                world,
                pose,
                tint,
                light,
                attach,
                hide,
                veil: Veil::NONE,
            }
        };
        self.draws
            .push(draw(prop, Pose::default(), [1.0; 3], Some(held.prop), 0));
        self.draws
            .push(draw(slot, pose, tint, None, body.hide | hide));
        for overlay in body.worn.iter().flatten() {
            self.draws.push(draw(*overlay, pose, tint, None, hide));
        }
    }
}
