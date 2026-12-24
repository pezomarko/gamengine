//! The bodies themselves before the eye (MODES.md 14.4): the bundle's models, posed and
//! holding what they start with, drawn on the processor as small frames.

use gm_core::sim::anim;
use gm_model::anim::{Animator, Motion};
use gm_model::{Model, Pose};

use glam::Mat4;

use super::*;

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/built/content");
/// The frame looked at, in pixels.
const W: usize = 96;
const H: usize = 54;

struct Drawn {
    key: &'static str,
    /// In model space, three corners a triangle.
    corners: Vec<Vec3>,
}

fn model(path: &str) -> Model {
    let file = format!("{ASSETS}/{path}.gmm");
    Model::decode(&std::fs::read(&file).unwrap_or_else(|e| panic!("{file}: {e}"))).expect(path)
}

fn skinned(m: &Model, bones: &[Mat4], out: &mut Vec<Vec3>) {
    for i in &m.indices {
        let v = &m.vertices[*i as usize];
        let p = m.position(*i as usize);
        out.push((0..4).fold(Vec3::ZERO, |a, k| {
            let w = f32::from(v.weights[k]) / 255.0;
            a + bones[v.joints[k] as usize].transform_point3(p) * w
        }));
    }
}

/// A body of the bundle with its weapon, on its back or in its hand.
fn body(key: &'static str, avatar: &str, prop: &str, sheathed: bool, crouched: bool) -> Drawn {
    let m = model(&format!("avatars/{avatar}"));
    let pivots = m.pivots.map(Vec3::from);
    let mut animator = Animator::new(anim::IDLE);
    let hips = pivots[gm_model::rig::bone::HIPS].z;
    let mut pose = Pose::REST;
    for _ in 0..30 {
        pose = animator.advance_motion(
            anim::IDLE,
            crouched,
            0.05,
            Vec3::ZERO,
            0.0,
            hips,
            0.0,
            &Motion::NONE,
        );
    }
    let bones = gm_model::skin_matrices(&pivots, m.bone_mask, &pose);
    let mut corners = Vec::new();
    skinned(&m, &bones, &mut corners);
    let held = model(&format!("props/{prop}"));
    let at = if sheathed {
        gm_model::pose::prop_attach_back(&pivots, &bones)
    } else {
        gm_model::pose::prop_attach(&pivots, &bones)
    };
    corners.extend(
        held.indices
            .iter()
            .map(|i| at.transform_point3(held.position(*i as usize))),
    );
    Drawn { key, corners }
}

/// The share of the frame the body takes, counting a pixel by the share the veil draws of
/// it, and the pixels where the near plane cuts it open.
fn frame(d: &Drawn, seat: &Seat, eye: Vec3, veil: (f32, f32)) -> (f32, usize) {
    let ahead = view_dir(seat.yaw, seat.pitch);
    let (_, right) = yaw_vectors(seat.yaw);
    let up = right.cross(ahead);
    let near = crate::render::NEAR;
    let feet = Mat4::from_translation(seat.centre - Vec3::Z * FEET)
        * Mat4::from_rotation_z(seat.yaw.to_radians());
    let mut depth = vec![f32::INFINITY; W * H];
    for tri in d.corners.chunks_exact(3) {
        let v: Vec<Vec3> = tri
            .iter()
            .map(|p| {
                let o = feet.transform_point3(*p) - eye;
                Vec3::new(o.dot(right), o.dot(up), o.dot(ahead))
            })
            .collect();
        // Cut at the near plane, then a fan.
        let mut poly: Vec<Vec3> = Vec::with_capacity(4);
        for i in 0..3 {
            let (a, b) = (v[i], v[(i + 1) % 3]);
            if a.z >= near {
                poly.push(a);
            }
            if (a.z >= near) != (b.z >= near) {
                poly.push(a + (b - a) * ((near - a.z) / (b.z - a.z)));
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let px: Vec<(f32, f32, f32)> = poly
            .iter()
            .map(|p| {
                let k = near / p.z;
                (
                    (p.x * k / seat.lens.x * 0.5 + 0.5) * W as f32,
                    (0.5 - p.y * k / seat.lens.y * 0.5) * H as f32,
                    1.0 / p.z,
                )
            })
            .collect();
        for i in 1..px.len() - 1 {
            raster(px[0], px[i], px[i + 1], &mut depth);
        }
    }
    let (mut taken, mut cut) = (0.0, 0);
    for z in depth {
        if z.is_finite() {
            let seen = veil.0.min(if veil.1 > 0.0 {
                (z / veil.1 - 1.0).clamp(0.0, 1.0)
            } else {
                1.0
            });
            taken += seen;
            if z < near * 1.1 && seen > 0.0 {
                cut += 1;
            }
        }
    }
    (taken / (W * H) as f32, cut)
}

fn raster(a: (f32, f32, f32), b: (f32, f32, f32), c: (f32, f32, f32), depth: &mut [f32]) {
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if area.abs() < 1e-6 {
        return;
    }
    let lo = |p: f32, q: f32, r: f32| p.min(q).min(r).max(0.0) as usize;
    let hi = |p: f32, q: f32, r: f32, m: usize| (p.max(q).max(r).max(0.0).ceil() as usize).min(m);
    for y in lo(a.1, b.1, c.1)..hi(a.1, b.1, c.1, H) {
        for x in lo(a.0, b.0, c.0)..hi(a.0, b.0, c.0, W) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let u = ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) / area;
            let v = ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) / area;
            let w = 1.0 - u - v;
            if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                let z = 1.0 / (u * a.2 + v * b.2 + w * c.2);
                let d = &mut depth[y * W + x];
                *d = d.min(z);
            }
        }
    }
}

const BODIES: [(&str, &str, ArchetypeFrame, &str); 8] = [
    ("brute", "brute", ArchetypeFrame::Colossus, "greataxe"),
    ("veteran", "veteran", ArchetypeFrame::Colossus, "crossbow"),
    ("soldier", "striker", ArchetypeFrame::Striker, "sword"),
    ("huntress", "huntress", ArchetypeFrame::Striker, "bow"),
    ("sorceress", "sorceress", ArchetypeFrame::Caster, "staff"),
    ("elder", "elder", ArchetypeFrame::Caster, "wand"),
    ("whelp", "whelp", ArchetypeFrame::Infiltrator, "spear"),
    ("thief", "thief", ArchetypeFrame::Infiltrator, "dagger"),
];

/// The camera until 2026-12-24: one line from the eye (the middle in the orbit), 6 back.
fn old(world: &dyn CollisionWorld, k: &Seat) -> Vec3 {
    let fwd = view_dir(k.yaw, k.pitch);
    let (_, right) = yaw_vectors(k.yaw);
    let (from, to) = match k.follow {
        Follow::Shoulder => (k.head, k.head - fwd * BACK + right * SIDE + Vec3::Z * RISE),
        Follow::Orbit(d) => (k.centre, k.centre - fwd * d + Vec3::Z * 90.0 * (d / 240.0)),
    };
    let tr = world.trace(Hull::Point, from, to);
    if tr.fraction < 1.0 {
        tr.end + (from - tr.end).normalize_or_zero() * 6.0
    } else {
        to
    }
}

#[test]
fn probe_bodies() {
    for (key, avatar, fr, prop) in BODIES {
        let b = body(key, avatar, prop, true, false);
        let r = |lo: f32, hi: f32| {
            b.corners
                .iter()
                .filter(|p| (lo..hi).contains(&p.z))
                .map(|p| p.truncate().length())
                .fold(0.0f32, f32::max)
        };
        let top = b.corners.iter().map(|p| p.z).fold(0.0f32, f32::max);
        let m = model(&format!("avatars/{avatar}"));
        let n = m.indices.len();
        let bare = &b.corners[..n];
        let q = |f: f32, g: &dyn Fn(&Vec3) -> f32| {
            let mut v: Vec<f32> = bare.iter().map(g).collect();
            v.sort_by(f32::total_cmp);
            v[((v.len() - 1) as f32 * f) as usize]
        };
        println!(
            "{key:10} capsule {:?} top {top:.1} bare top {:.1} radius p90 {:.1} p99 {:.1} max {:.1}; with the weapon {:.1}; x {:.1}..{:.1} y {:.1}..{:.1}",
            fr.capsule(),
            q(1.0, &|p| p.z),
            q(0.9, &|p| p.truncate().length()),
            q(0.99, &|p| p.truncate().length()),
            q(1.0, &|p| p.truncate().length()),
            r(0.0, 200.0),
            q(0.0, &|p| p.x),
            q(1.0, &|p| p.x),
            q(0.0, &|p| p.y),
            q(1.0, &|p| p.y)
        );
    }
    for follow in [Follow::Shoulder, Follow::Orbit(240.0)] {
        for s in scenes() {
            let mut line = format!("{:16} {follow:?}", s.name);
            let (mut a, mut b) = (Vec::new(), Vec::new());
            let (mut ca, mut cb, mut raw) = (0, 0, 0);
            let mut worst = (0.0, String::new());
            for (key, avatar, fr, prop) in BODIES {
                let d = body(key, avatar, prop, true, s.crouched);
                for yaw in 0..24 {
                    for pitch in if matches!(follow, Follow::Shoulder) {
                        [-45.0, 0.0, 45.0]
                    } else {
                        [5.0, 20.0, 60.0]
                    } {
                        let k = seat(fr, s.crouched, yaw as f32 * 15.0, pitch, follow);
                        let (x, c) = frame(&d, &k, old(&s.world, &k), (1.0, 0.0));
                        a.push(x);
                        ca += usize::from(c > 0);
                        let shot = Rig::still(&s.world, &k);
                        let (x, c) = frame(&d, &k, shot.eye, (shot.body, DISSOLVE));
                        b.push(x);
                        cb += usize::from(c > 0);
                        raw += usize::from(frame(&d, &k, shot.eye, (1.0, 0.0)).1 > 0);
                        if x > worst.0 {
                            worst = (
                                x,
                                format!(
                                    "{} yaw {} pitch {pitch} body {:.2} at {:?}",
                                    d.key,
                                    k.yaw,
                                    shot.body,
                                    shot.eye - k.head
                                ),
                            );
                        }
                    }
                }
            }
            a.sort_by(f32::total_cmp);
            b.sort_by(f32::total_cmp);
            let q = |v: &[f32], f: f32| v[((v.len() - 1) as f32 * f) as usize] * 100.0;
            line += &format!(
                " old p50 {:.0} p90 {:.0} max {:.0} cut {ca} | new p50 {:.0} p90 {:.0} max {:.0} cut {cb} (bare {raw}) of {} worst {}",
                q(&a, 0.5),
                q(&a, 0.9),
                q(&a, 1.0),
                q(&b, 0.5),
                q(&b, 0.9),
                q(&b, 1.0),
                a.len(),
                worst.1
            );
            println!("{line}");
        }
    }
}
