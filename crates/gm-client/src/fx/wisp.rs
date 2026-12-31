//! A wisp drawn (LOOK.md 13.14, `each = "wisp"`): a streak of wind, a ribbon through where the
//! particle has itself been in the last moments, bent as it flew.

use glam::Vec3;
use gm_model::fx::{Layer, Row, WISP_PARTS, WISP_SECS};

use super::particles::From;
use super::{FxMesh, Rgba};

/// Where the particle `k` of the layer was at the beat's time `t`, and how old it was then.
fn stood(l: &Layer, k: u8, row: &Row, t: f32, from: &From) -> Option<(Vec3, f32)> {
    let p = l.particle(k, row, t)?;
    let out = |degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        from.fwd * cos + from.left * sin
    };
    let (sin_pitch, cos_pitch) = p.pitch.to_radians().sin_cos();
    let way = out(p.way) * cos_pitch + Vec3::Z * sin_pitch;
    let at = from.at + out(p.yaw) * p.base + way * p.out - Vec3::Z * p.fall;
    Some((at, p.age))
}

/// The wisp `k` at the beat's time `t`, `half` either side at its broadest: thin at its tail,
/// broad two thirds of the way to its head and thin again there.
pub fn draw(
    mesh: &mut FxMesh,
    (l, k): (&Layer, u8),
    row: &Row,
    t: f32,
    from: &From,
    half: f32,
    inks: [Rgba; 2],
) {
    let Some((head, age)) = stood(l, k, row, t, from) else {
        return;
    };
    // (One younger than it is long begins where it was born.)
    let long = WISP_SECS.min(age);
    let place = |i: u8| {
        let back = long * (1.0 - i as f32 / WISP_PARTS as f32);
        if back <= 0.0 {
            return head;
        }
        match stood(l, k, row, t - back, from) {
            // (Of another round of births: its own begins later.)
            Some((at, then)) if then <= age => at,
            _ => head,
        }
    };
    let places: [Vec3; WISP_PARTS as usize + 1] = std::array::from_fn(|i| place(i as u8));
    let rib = |i: usize| {
        let along = places[(i + 1).min(WISP_PARTS as usize)] - places[i.saturating_sub(1)];
        let u = i as f32 / WISP_PARTS as f32;
        let broad = (u / 0.66).min((1.0 - u) / 0.34).clamp(0.0, 1.0);
        let side = along.cross(from.eye - places[i]).normalize_or_zero() * (half * broad);
        let ink: Rgba = std::array::from_fn(|c| inks[0][c] + (inks[1][c] - inks[0][c]) * u);
        (places[i] - side, places[i] + side, ink)
    };
    let mut was = rib(0);
    for i in 1..places.len() {
        let now = rib(i);
        mesh.quad(
            (was.0, was.2),
            (was.1, was.2),
            (now.1, now.2),
            (now.0, now.2),
        );
        was = now;
    }
}
