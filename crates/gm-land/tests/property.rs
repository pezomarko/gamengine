//! Many sweeps (a fixed seed) over rough land with folds, ridges, faces too steep to stand on,
//! holes and the seams of four tiles, judged by the oracle, which knows nothing of planes or
//! bevels (docs/WORLD.md 4, points 1 and 5).

mod common;

use common::{HULLS, Hills, depth, highest_under, rolling};
use glam::Vec3;
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::Ground;

/// How near counts as touching, and how deep as in, for the oracle (units).
const TOUCH: f64 = 2e-3;

fn rough() -> Ground {
    // Up to 94 m either side, octaves from 128 m down to 16 m: faces far too steep to stand
    // on in places.
    let g = rolling(
        &[[0, 0], [1, 0], [0, 1], [1, 1]],
        8192,
        128,
        Hills {
            seed: 77,
            period: 4096,
            octaves: 4,
            relief: 3000,
            middle: 3500,
        },
    );
    let mut tiles = g.tiles().to_vec();
    for t in &mut tiles {
        for k in 0..40u32 {
            t.set_hole((k * 37 + 11) % 64, (k * 23 + 5) % 64, true);
        }
    }
    Ground::new(tiles).unwrap()
}

/// The box overlaps the ground by more than `TOUCH`.
fn sunk(g: &Ground, hull: Hull, p: Vec3) -> bool {
    depth(g, hull, p, TOUCH) > TOUCH
}

/// The box, grown by `TOUCH` on every side, meets the ground.
fn touching(g: &Ground, hull: Hull, p: Vec3) -> bool {
    depth(g, hull, p, -TOUCH) > -TOUCH
}

#[test]
fn no_sweep_ends_in_the_ground_and_none_stops_before_the_ground() {
    let g = rough();
    let least = common::steepest(&g);
    assert!(least < 0.5, "not rough enough to have faces: {least}");
    let mut rng = Rng::new(5);
    let (mut sweeps, mut hits, mut backed) = (0u32, 0u32, 0u32);
    let mut deepest = f64::NEG_INFINITY;
    for hull in HULLS {
        for n in 0..4000 {
            // Clear of the ground at the start, anywhere over the four tiles.
            let (x, y) = (rng.range_f32(64.0, 16_320.0), rng.range_f32(64.0, 16_320.0));
            let (lo, hi) = (
                Vec3::new(x, y, 0.0) + hull.mins(),
                Vec3::new(x, y, 0.0) + hull.maxs(),
            );
            let Some(top) = highest_under(&g, lo.x.into(), lo.y.into(), hi.x.into(), hi.y.into())
            else {
                continue;
            };
            let start = Vec3::new(
                x,
                y,
                top as f32 - hull.mins().z + rng.range_f32(0.05, 120.0),
            );
            let reach = [4.0, 40.0, 400.0, 2000.0][n % 4];
            let mut to = start
                + Vec3::new(
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach * 0.3),
                );
            if n % 7 == 0 {
                to.z = start.z; // level, as a walking step is
            }
            let t = g.trace(hull, start, to);
            sweeps += 1;
            assert!(!t.start_solid, "{hull:?} {start}: {t:?}");
            // The next trace starts open, and the box at the end is not in the ground.
            assert_eq!(
                g.point_contents(hull, t.end),
                Contents::Empty,
                "{hull:?} {start} {to}: {t:?}"
            );
            deepest = deepest.max(depth(&g, hull, t.end, TOUCH));
            assert!(!sunk(&g, hull, t.end), "{hull:?} {start} {to}: {t:?}");
            // Where the sweep would first touch, by its plane: before it, never in the ground.
            let contact = if t.hit() {
                hits += 1;
                let d1 = t.plane_normal.dot(start) - t.plane_dist;
                let d2 = t.plane_normal.dot(to) - t.plane_dist;
                let at = (d1 / (d1 - d2)).clamp(0.0, 1.0);
                if (d1 - gm_core::collide::DIST_EPSILON - (d1 - d2) * t.fraction).abs() > 1e-2 {
                    backed += 1; // backed up past the plane's own place: no contact to check
                    None
                } else {
                    Some(at)
                }
            } else {
                Some(1.0)
            };
            let Some(contact) = contact else { continue };
            for k in 0..32 {
                let p = start + (to - start) * (contact * k as f32 / 32.0);
                assert!(
                    !sunk(&g, hull, p),
                    "{hull:?} {start} {to}: in the ground at {p}: {t:?}"
                );
            }
            // And at the contact the box touches the ground: it did not stop on nothing.
            if t.hit() {
                let p = start + (to - start) * contact;
                assert!(
                    touching(&g, hull, p),
                    "{hull:?} {start} {to}: stopped clear at {p}: {t:?}"
                );
            }
        }
    }
    println!(
        "{sweeps} sweeps, {hits} stopped, {backed} backed up; deepest end {deepest:.6} units \
         (negative: clear)"
    );
    assert!(hits > 4000, "{hits}");
}
