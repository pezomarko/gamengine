//! The outline of a body as it stood (LOOK.md 13.14, `shape = "ghost"`): what a quick body
//! leaves behind it. The joints of the pose it was made on are filled out to a body's
//! thickness, seen from the eye, and cut into rows; where two limbs cover one another the row
//! is drawn once, so the copy is one even see-through shape with one edge, whatever the pose.

use glam::Vec3;
use gm_model::rig::bone;

use super::{FxMesh, Rgba};

/// The joints a copy is made from (`Avatars::points` gives them after the table's points), and
/// how thick the body is round each.
pub const JOINTS: [(usize, f32); 19] = [
    (bone::HIPS, 6.6),
    (bone::SPINE, 6.4),
    (bone::CHEST, 7.6),
    (bone::NECK, 4.0),
    (bone::HEAD, 5.4),
    (bone::UPPER_ARM_L, 4.0),
    (bone::FOREARM_L, 2.9),
    (bone::HAND_L, 2.5),
    (bone::UPPER_ARM_R, 4.0),
    (bone::FOREARM_R, 2.9),
    (bone::HAND_R, 2.5),
    (bone::THIGH_L, 5.2),
    (bone::SHIN_L, 3.7),
    (bone::FOOT_L, 2.7),
    (bone::TOE_L, 2.0),
    (bone::THIGH_R, 5.2),
    (bone::SHIN_R, 3.7),
    (bone::FOOT_R, 2.7),
    (bone::TOE_R, 2.0),
];
/// Which two joints each part of the body lies between.
const PARTS: [(usize, usize); 18] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (2, 5),
    (5, 6),
    (6, 7),
    (2, 8),
    (8, 9),
    (9, 10),
    (0, 11),
    (11, 12),
    (12, 13),
    (13, 14),
    (0, 15),
    (15, 16),
    (16, 17),
    (17, 18),
];
/// How far over the head's joint the middle of the head is.
const HEAD_UP: f32 = 4.0;
/// The rounds a part is made of, the rows the whole is cut into, how wide its edge is.
const ROUNDS: usize = 7;
const ROWS: usize = 34;
const EDGE: f32 = 1.5;

/// The stretches of a row that the body covers, left to right, those that meet joined.
fn covered(rounds: &[(f32, f32, f32)], y: f32) -> Vec<(f32, f32)> {
    let mut found: Vec<(f32, f32)> = rounds
        .iter()
        .filter_map(|&(x, at, r)| {
            let half = (r * r - (y - at) * (y - at)).max(0.0).sqrt();
            (half > 0.0).then_some((x - half, x + half))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut joined: Vec<(f32, f32)> = Vec::new();
    for (from, to) in found {
        match joined.last_mut() {
            Some(last) if from <= last.1 + EDGE => last.1 = last.1.max(to),
            _ => joined.push((from, to)),
        }
    }
    joined
}

impl FxMesh {
    /// The outline of a body whose `joints` are where `JOINTS` names them, facing `eye`: its
    /// inside in the first colour and its edge in the second. Nothing without its joints.
    pub fn ghost(&mut self, joints: &[Vec3], eye: Vec3, [inside, edge]: [Rgba; 2]) {
        if joints.len() < JOINTS.len() {
            return;
        }
        let middle = joints[1];
        let to = (eye - middle).with_z(0.0).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
        let flat = |p: Vec3| ((p - middle).dot(right), p.z - middle.z);
        let head = (joints[4] - joints[3]).normalize_or(Vec3::Z) * HEAD_UP;
        let joint = |i: usize| joints[i] + if i == 4 { head } else { Vec3::ZERO };
        let mut rounds = Vec::with_capacity(PARTS.len() * ROUNDS);
        for (a, b) in PARTS {
            let ((x0, y0), (x1, y1)) = (flat(joint(a)), flat(joint(b)));
            let (r0, r1) = (JOINTS[a].1, JOINTS[b].1);
            for k in 0..ROUNDS {
                let u = k as f32 / (ROUNDS - 1) as f32;
                let mix = |p: f32, q: f32| p + (q - p) * u;
                rounds.push((mix(x0, x1), mix(y0, y1), mix(r0, r1)));
            }
        }
        let low = rounds.iter().map(|r| r.1 - r.2).fold(f32::MAX, f32::min);
        let top = rounds.iter().map(|r| r.1 + r.2).fold(f32::MIN, f32::max);
        let tall = (top - low) / ROWS as f32;
        let at = |x: f32, y: f32| middle + right * x + Vec3::Z * y;
        let rows: Vec<Vec<(f32, f32)>> = (0..=ROWS)
            .map(|i| covered(&rounds, (low + i as f32 * tall).clamp(low + 0.2, top - 0.2)))
            .collect();
        for (i, pair) in rows.windows(2).enumerate() {
            let (y0, y1) = (low + i as f32 * tall, low + (i + 1) as f32 * tall);
            let [below, above] = pair else { continue };
            // (Where the two rows are of as many stretches one runs into the other; where a
            // limb begins or ends the row stands straight.)
            let same = below.len() == above.len();
            for (k, &(a0, a1)) in below.iter().enumerate() {
                let (b0, b1) = if same { above[k] } else { (a0, a1) };
                self.quad(
                    (at(a0, y0), inside),
                    (at(a1, y0), inside),
                    (at(b1, y1), inside),
                    (at(b0, y1), inside),
                );
                for (from, to, way) in [(a0, b0, 1.0), (a1, b1, -1.0)] {
                    self.quad(
                        (at(from, y0), edge),
                        (at(to, y1), edge),
                        (at(to + way * EDGE, y1), edge),
                        (at(from + way * EDGE, y0), edge),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body standing at the origin, its arms down.
    fn standing() -> Vec<Vec3> {
        let at = |y: f32, z: f32| Vec3::new(0.0, y, z);
        let mut j = vec![at(0.0, 36.0), at(0.0, 42.0), at(0.0, 50.0), at(0.0, 57.0)];
        j.push(at(0.0, 60.0));
        for side in [8.0, -8.0] {
            j.extend([at(side, 54.0), at(side * 1.4, 42.0), at(side * 1.5, 32.0)]);
        }
        for side in [4.0, -4.0] {
            j.extend([at(side, 34.0), at(side, 18.0), at(side, 3.0), at(side, 2.0)]);
        }
        j
    }

    /// The copy is as tall as the body and no wider than its arms, it faces the eye, and no
    /// place of its inside is covered twice.
    #[test]
    fn a_copy_is_one_even_outline_of_the_body() {
        let mut mesh = FxMesh::default();
        let (inside, edge) = ([1.0, 1.0, 1.0, 0.5], [0.0, 0.0, 1.0, 0.9]);
        mesh.ghost(&standing(), Vec3::new(200.0, 0.0, 60.0), [inside, edge]);
        assert!(mesh.verts.len() < 2000, "{}", mesh.verts.len());
        let of = |i: usize| mesh.verts.iter().map(move |v| v.pos[i]);
        let (low, top) = (of(2).fold(f32::MAX, f32::min), of(2).fold(0.0, f32::max));
        assert!(low < 2.0 && (66.0..72.0).contains(&top), "{low} to {top}");
        assert!(of(1).all(|y| y.abs() < 16.0) && of(0).all(|x| x.abs() < 0.01));
        // What the inside covers comes to what its rows cover, once.
        let area: f32 = mesh
            .verts
            .chunks(3)
            .filter(|t| t[0].color == inside)
            .map(|t| {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i].pos));
                (b - a).cross(c - a).length() * 0.5
            })
            .sum();
        assert!((700.0..1700.0).contains(&area), "{area}");
        let mut none = FxMesh::default();
        none.ghost(&[], Vec3::X, [inside, edge]);
        assert!(none.verts.is_empty());
    }
}
