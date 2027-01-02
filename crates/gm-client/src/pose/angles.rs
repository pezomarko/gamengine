//! A direction as a person sets it: how far up the point is and how far out, and how far
//! the weapon is rolled about its haft. The table keeps vectors, [forward, outward, up].
//!
//! Up goes all the way round in the plane before the body: 0 ahead, 90 straight up, 180
//! behind (a blow laid back over the head passes the upright without a leap). Out leaves
//! that plane: 90 is straight out to the side, -90 straight across the body.

use glam::Vec3;

use super::table::tidy;

/// `to` of a row from its two angles, degrees.
pub fn to_of(up: f32, out: f32) -> Vec3 {
    let ((su, cu), (so, co)) = (up.to_radians().sin_cos(), out.to_radians().sin_cos());
    Vec3::new(co * cu, so, co * su)
}

/// The two angles of a direction: up within 180, out within 90.
pub fn angles_of(to: Vec3) -> (f32, f32) {
    let to = to.normalize_or(Vec3::X);
    let flat = to.x.hypot(to.z);
    // (Straight out to the side has no up.)
    let up = if flat < 1e-5 { 0.0 } else { to.z.atan2(to.x) };
    (up.to_degrees(), to.y.atan2(flat).to_degrees())
}

/// The two directions across the haft that a roll is counted from: with a roll of 0 the
/// edge leads the way the point goes when it is raised.
fn across(up: f32, out: f32) -> (Vec3, Vec3) {
    let (su, cu) = up.to_radians().sin_cos();
    let raised = Vec3::new(-su, 0.0, cu);
    (raised, to_of(up, out).cross(raised))
}

/// `edge` of a row from the roll about the haft that points at `up`, `out`.
pub fn edge_of(up: f32, out: f32, roll: f32) -> Vec3 {
    let (a, b) = across(up, out);
    let (s, c) = roll.to_radians().sin_cos();
    a * c + b * s
}

/// The roll of an edge about that haft (what of the edge lies along it does not count).
pub fn roll_of(up: f32, out: f32, edge: Vec3) -> f32 {
    let (a, b) = across(up, out);
    let (x, y) = (edge.dot(a), edge.dot(b));
    if x.hypot(y) < 1e-6 {
        return 0.0;
    }
    y.atan2(x).to_degrees()
}

/// A direction as the table keeps it.
pub fn kept(v: Vec3) -> [f32; 3] {
    v.to_array().map(tidy)
}
