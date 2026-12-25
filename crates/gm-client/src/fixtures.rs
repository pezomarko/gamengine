//! The fixtures drawn (START.md 5, "Doors"; CONTENT.md 14.8): a door, a chest: a body that
//! never moves and parts that turn about their hinges.

use glam::{Affine3A, Quat, Vec3};

/// A part hung on a fixture that stands at `stand`: its origin at `at` in the fixture's
/// space, turned by `yaw` there, and opened by `turn` degrees about its hinge `axis`.
/// Opening is clockwise seen from the axis's positive end: a left-handed turn (CONTENT.md
/// 14.8).
pub fn hang(stand: Affine3A, at: Vec3, yaw: f32, axis: Vec3, turn: f32) -> Affine3A {
    let hung =
        Quat::from_rotation_z(yaw.to_radians()) * Quat::from_axis_angle(axis, -turn.to_radians());
    stand * Affine3A::from_rotation_translation(hung, at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) {
        assert!((a - b).length() < 1e-3, "{a} is not {b}");
    }

    #[test]
    fn a_lid_goes_up_and_back_and_a_pair_of_leaves_goes_the_way_on() {
        let stand = Affine3A::IDENTITY;
        // A lid's front edge, 24 before its hinge: up at a quarter turn, back past it.
        let lid = |turn| hang(stand, Vec3::new(-11.4, 0.0, 16.0), 0.0, Vec3::Y, turn);
        let edge = Vec3::X * 24.0;
        near(lid(0.0).transform_point3(edge), Vec3::new(12.6, 0.0, 16.0));
        near(
            lid(90.0).transform_point3(edge),
            Vec3::new(-11.4, 0.0, 40.0),
        );
        assert!(lid(105.0).transform_point3(edge).x < -17.0);
        // The free edges of a pair meet in the middle, and swing to +X, the way on.
        let free = Vec3::Y * 92.0;
        let one = |turn| hang(stand, Vec3::new(4.0, -92.0, 0.0), 0.0, Vec3::Z, turn);
        let two = |turn: f32| hang(stand, Vec3::new(4.0, 92.0, 0.0), 180.0, Vec3::Z, -turn);
        near(one(0.0).transform_point3(free), Vec3::new(4.0, 0.0, 0.0));
        near(two(0.0).transform_point3(free), Vec3::new(4.0, 0.0, 0.0));
        near(
            one(90.0).transform_point3(free),
            Vec3::new(96.0, -92.0, 0.0),
        );
        near(two(90.0).transform_point3(free), Vec3::new(96.0, 92.0, 0.0));
    }
}
