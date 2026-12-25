//! A solid as it is drawn (docs/WORLD.md 8): its faces, each a convex polygon of its corners.
//!
//! The collider sweeps a solid's planes (`crate::solid`); a client draws its faces. Both are
//! made from the same whole numbers by the same rules (a gable's ridge over the middle of
//! its two gable ends, a pyramid's apex), so what is drawn is what stops a body: a test
//! holds every face on its plane of the collider's list and inside all the others. A corner
//! is a whole number of eighths of a unit from the solid's origin, exact in an f32.
//!
//! Nothing here is read by the collider.

use crate::solid::{Roof, Solid};

/// One face of a solid.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    /// Its corners in units from the solid's origin (`Solid::at`), counter-clockwise seen
    /// from outside the solid: three or more, on one plane.
    pub corners: Vec<[f32; 3]>,
    /// Whether it is of the roof (a roof's plane, a flat top) and wears the roof's paint;
    /// the walls, a gable's two ends and the underside wear the walls'.
    pub roof: bool,
}

/// The faces of a solid that [`checks`](Solid::check): its walls, its roof and its underside,
/// which together close it.
pub fn faces(solid: &Solid) -> Vec<Face> {
    let n = solid.corners.len();
    let (base, top) = (solid.base as f32 / 4.0, solid.top as f32 / 4.0);
    let at = |k: usize, z: f32| {
        let c = solid.corners[k % n];
        [c[0] as f32 / 4.0, c[1] as f32 / 4.0, z]
    };
    let mut out = Vec::with_capacity(n + 5);
    let mut face = |corners: Vec<[f32; 3]>, roof: bool| out.push(Face { corners, roof });
    // The walls: side k runs from corner k to corner k + 1, the outside on its right.
    if solid.top > solid.base {
        for k in 0..n {
            face(
                vec![at(k, base), at(k + 1, base), at(k + 1, top), at(k, top)],
                false,
            );
        }
    }
    match solid.roof {
        Roof::Flat => face((0..n).map(|k| at(k, top)).collect(), true),
        Roof::Gable { eaves, rise } => {
            let k = usize::from(eaves);
            let ridge = top + rise as f32 / 4.0;
            // The ridge's ends: over the middle of the two gable ends (halves of quarter
            // units are eighths).
            let mid = |a: usize, b: usize| {
                let (p, q) = (solid.corners[a % n], solid.corners[b % n]);
                [
                    (p[0] + q[0]) as f32 / 8.0,
                    (p[1] + q[1]) as f32 / 8.0,
                    ridge,
                ]
            };
            let (ra, rb) = (mid(k + 1, k + 2), mid(k + 3, k));
            face(vec![at(k, top), at(k + 1, top), ra, rb], true);
            face(vec![at(k + 2, top), at(k + 3, top), rb, ra], true);
            face(vec![at(k + 1, top), at(k + 2, top), ra], false);
            face(vec![at(k + 3, top), at(k, top), rb], false);
        }
        Roof::Apex { at: apex, rise } => {
            let tip = [
                apex[0] as f32 / 4.0,
                apex[1] as f32 / 4.0,
                top + rise as f32 / 4.0,
            ];
            for k in 0..n {
                face(vec![at(k, top), at(k + 1, top), tip], true);
            }
        }
    }
    // The underside, seen from below: a bridge's deck, a lintel, a jib.
    face((0..n).rev().map(|k| at(k, base)).collect(), false);
    out
}

/// The unit normal of a face, pointing out of the solid.
pub fn normal(face: &Face) -> [f32; 3] {
    // Newell's sum: exact enough for any convex polygon, whichever corner it starts at.
    let mut n = [0f32; 3];
    let c = &face.corners;
    for i in 0..c.len() {
        let (a, b) = (c[i], c[(i + 1) % c.len()]);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 0.0 {
        [n[0] / len, n[1] / len, n[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::make;

    fn solids() -> Vec<Solid> {
        let block = |corners: &[[i32; 2]], base, top, roof| Solid {
            at: [100, -40, 8],
            corners: corners.to_vec(),
            base,
            top,
            roof,
            clip: false,
        };
        let turned = [[-100, -60], [100, -20], [100, 60], [-100, 20]];
        let mut all = vec![
            block(
                &[[-40, -40], [40, -40], [40, 40], [-40, 40]],
                0,
                80,
                Roof::Flat,
            ),
            block(&turned, 0, 40, Roof::Gable { eaves: 0, rise: 24 }),
            block(&turned, 4, 40, Roof::Gable { eaves: 1, rise: 50 }),
            // A roof's wedge alone, and a spire alone: walls of no height.
            block(&turned, 40, 40, Roof::Gable { eaves: 3, rise: 9 }),
            block(
                &[[-30, -50], [50, -10], [20, 60], [-50, 10]],
                -8,
                -8,
                Roof::Apex {
                    at: [3, 4],
                    rise: 90,
                },
            ),
            // The well's curb: eight sides.
            block(
                &[
                    [40, 0],
                    [28, 28],
                    [0, 40],
                    [-28, 28],
                    [-40, 0],
                    [-28, -28],
                    [0, -40],
                    [28, -28],
                ],
                0,
                12,
                Roof::Apex {
                    at: [0, 0],
                    rise: 30,
                },
            ),
        ];
        // As a generator makes them, at yaws that are no axis.
        all.push(make::house([300.0, 200.0], [96.0, 64.0], 17.3, 16.0, 112.0, true, 48.0).unwrap());
        all.push(
            make::house([300.0, 200.0], [96.0, 64.0], 61.0, 16.0, 112.0, false, 48.0).unwrap(),
        );
        all.push(make::block([-50.0, 900.0], [40.0, 24.0], -146.62, 0.0, 200.0).unwrap());
        all
    }

    #[test]
    fn every_face_lies_on_a_plane_of_the_collider_and_inside_all_the_others() {
        for s in solids() {
            s.check().unwrap();
            let brush = s.brush();
            for f in faces(&s) {
                assert!(f.corners.len() >= 3);
                let n = normal(&f);
                // The collider's plane this face lies on: the one whose normal is the face's.
                let on = brush
                    .planes
                    .iter()
                    .find(|p| (0..3).all(|a| (p.n[a] - n[a]).abs() < 1e-4))
                    .unwrap_or_else(|| panic!("no plane of the collider faces {n:?} ({s:?})"));
                for v in &f.corners {
                    let d = on.n[0] * v[0] + on.n[1] * v[1] + on.n[2] * v[2];
                    assert!(
                        (d - on.d).abs() < 2e-3,
                        "{v:?} is {} off its plane",
                        d - on.d
                    );
                    for p in &brush.planes {
                        let d = p.n[0] * v[0] + p.n[1] * v[1] + p.n[2] * v[2];
                        assert!(d <= p.d + 2e-3, "{v:?} stands {} out of {:?}", d - p.d, p.n);
                    }
                }
            }
        }
    }

    #[test]
    fn the_faces_close_the_solid() {
        // Every edge is walked once each way: no hole, no face turned inside out.
        for s in solids() {
            let mut edges = std::collections::HashMap::new();
            let key = |v: [f32; 3]| v.map(|c| (c * 8.0).round() as i64);
            for f in faces(&s) {
                for i in 0..f.corners.len() {
                    let (a, b) = (key(f.corners[i]), key(f.corners[(i + 1) % f.corners.len()]));
                    *edges.entry((a, b)).or_insert(0) += 1;
                }
            }
            for (&(a, b), &count) in &edges {
                assert_eq!(count, 1, "the edge {a:?} to {b:?} is walked {count} times");
                assert_eq!(
                    edges.get(&(b, a)),
                    Some(&1),
                    "{a:?} to {b:?} has no way back"
                );
            }
        }
    }

    #[test]
    fn a_house_has_its_walls_two_roof_planes_two_gable_ends_and_an_underside() {
        let house = Solid {
            at: [0, 0, 0],
            corners: vec![[-200, -100], [200, -100], [200, 100], [-200, 100]],
            base: 0,
            top: 240,
            roof: Roof::Gable { eaves: 0, rise: 80 },
            clip: false,
        };
        let f = faces(&house);
        assert_eq!(f.len(), 4 + 2 + 2 + 1);
        assert_eq!(f.iter().filter(|f| f.roof).count(), 2);
        // The ridge is level, 20 units over the walls, over the middle of the short sides.
        assert_eq!(f[4].corners[2], [50.0, 0.0, 80.0]);
        assert_eq!(f[4].corners[3], [-50.0, 0.0, 80.0]);
        // The south roof plane faces south and up; the underside faces down.
        let n = normal(&f[4]);
        assert!(n[1] < -0.5 && n[2] > 0.5 && n[0].abs() < 1e-6, "{n:?}");
        assert_eq!(normal(f.last().unwrap()), [0.0, 0.0, -1.0]);
    }
}
