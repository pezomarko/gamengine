//! The bodies themselves before the eye (MODES.md 14.4): the bundle's models, standing and
//! with the weapon they start with on their backs, drawn on the processor as small frames.

use glam::Mat4;
use gm_core::sim::anim;
use gm_model::anim::{Animator, Motion};
use gm_model::rest::Ground;
use gm_model::{Model, Pose, stow};

use super::*;

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/built/content");
/// The frame looked at, in pixels.
const W: usize = 96;
const H: usize = 54;

const BODIES: [(&str, ArchetypeFrame, &str); 12] = [
    ("brute", ArchetypeFrame::Colossus, "greataxe"),
    ("veteran", ArchetypeFrame::Colossus, "crossbow"),
    // The soldier.
    ("striker", ArchetypeFrame::Striker, "sword"),
    ("huntress", ArchetypeFrame::Striker, "bow"),
    ("sorceress", ArchetypeFrame::Caster, "staff"),
    ("elder", ArchetypeFrame::Caster, "wand"),
    ("whelp", ArchetypeFrame::Infiltrator, "spear"),
    ("thief", ArchetypeFrame::Infiltrator, "dagger"),
    // The men of four (BODIES.md 6.10).
    ("hunter", ArchetypeFrame::Striker, "bow"),
    ("sorcerer", ArchetypeFrame::Caster, "staff"),
    ("elderman", ArchetypeFrame::Caster, "wand"),
    ("thiefman", ArchetypeFrame::Infiltrator, "dagger"),
];

/// Points in model space, and three of them a triangle.
#[derive(Default)]
struct Drawn {
    points: Vec<Vec3>,
    corners: Vec<u32>,
    /// How many of the points are the body's own.
    bare: usize,
}

impl Drawn {
    fn add(&mut self, m: &Model, place: impl Fn(usize) -> Vec3) {
        let first = self.points.len() as u32;
        self.points.extend((0..m.vertices.len()).map(place));
        self.corners
            .extend(m.indices.iter().map(|i| first + u32::from(*i)));
    }
}

fn model(path: &str) -> Model {
    let file = format!("{ASSETS}/{path}.gmm");
    Model::decode(&std::fs::read(&file).unwrap_or_else(|e| panic!("{file}: {e}"))).expect(path)
}

/// A body of the bundle at ease, its weapon on its back.
fn body(avatar: &str, prop: &str, crouched: bool) -> Drawn {
    let m = model(&format!("avatars/{avatar}"));
    let pivots = m.pivots.map(Vec3::from);
    let hips = pivots[gm_model::rig::bone::HIPS].z;
    let mut animator = Animator::new(anim::IDLE);
    let mut pose = Pose::REST;
    for _ in 0..30 {
        let (still, none) = (Vec3::ZERO, Motion::NONE);
        pose = animator.advance_motion(anim::IDLE, crouched, 0.05, still, 0.0, hips, 0.0, &none);
    }
    let bones = gm_model::skin_matrices(&pivots, m.bone_mask, &pose);
    let mut out = Drawn::default();
    out.add(&m, |i| {
        let v = &m.vertices[i];
        (0..4).fold(Vec3::ZERO, |a, k| {
            let share = f32::from(v.weights[k]) / 255.0;
            a + bones[v.joints[k] as usize].transform_point3(m.position(i)) * share
        })
    });
    out.bare = out.points.len();
    let held = model(&format!("props/{prop}"));
    // (As a sword lies, whatever its row says: LOOK.md 6.7.)
    let on = stow::Bearer {
        pivots: &pivots,
        skin: &bones,
        backs: &[&stow::Back::of_model(&m)],
        ground: &Ground::LEVEL,
        down: 0.0,
    };
    let thing = stow::Thing {
        lay: stow::Lay::SLUNG,
        outline: &stow::Outline::of_model(&held),
        left: false,
    };
    let [back, _] = stow::stations(&on, [Some(thing), None]);
    out.add(&held, |i| back.transform_point3(held.position(i)));
    out
}

/// The depth of the body at every pixel of a frame, infinite where it is not.
fn depths(d: &Drawn, seat: &Seat, eye: Vec3) -> Vec<f32> {
    let ahead = view_dir(seat.yaw, seat.pitch);
    let (_, right) = yaw_vectors(seat.yaw);
    let up = right.cross(ahead);
    let near = crate::render::NEAR;
    let feet = Mat4::from_translation(seat.centre - Vec3::Z * FEET)
        * Mat4::from_rotation_z(seat.yaw.to_radians());
    let seen: Vec<Vec3> = d
        .points
        .iter()
        .map(|p| {
            let o = feet.transform_point3(*p) - eye;
            Vec3::new(o.dot(right), o.dot(up), o.dot(ahead))
        })
        .collect();
    let pixel = |p: Vec3| {
        let k = near / p.z;
        Vec3::new(
            (p.x * k / seat.lens.x * 0.5 + 0.5) * W as f32,
            (0.5 - p.y * k / seat.lens.y * 0.5) * H as f32,
            1.0 / p.z,
        )
    };
    let mut depth = vec![f32::INFINITY; W * H];
    let mut cut: Vec<Vec3> = Vec::with_capacity(4);
    for tri in d.corners.chunks_exact(3) {
        // What is before the near plane, as the GPU cuts it, then a fan.
        cut.clear();
        for i in 0..3 {
            let (a, b) = (seen[tri[i] as usize], seen[tri[(i + 1) % 3] as usize]);
            if a.z >= near {
                cut.push(pixel(a));
            }
            if (a.z >= near) != (b.z >= near) {
                cut.push(pixel(a + (b - a) * ((near - a.z) / (b.z - a.z))));
            }
        }
        for i in 2..cut.len() {
            fill(cut[0], cut[i - 1], cut[i], &mut depth);
        }
    }
    depth
}

fn fill(a: Vec3, b: Vec3, c: Vec3, depth: &mut [f32]) {
    let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if area.abs() < 1e-6 {
        return;
    }
    let (lo, hi) = (
        a.min(b).min(c).max(Vec3::ZERO),
        a.max(b).max(c).max(Vec3::ZERO),
    );
    for y in lo.y as usize..(hi.y.ceil() as usize).min(H) {
        for x in lo.x as usize..(hi.x.ceil() as usize).min(W) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let u = ((b.x - px) * (c.y - py) - (b.y - py) * (c.x - px)) / area;
            let v = ((c.x - px) * (a.y - py) - (c.y - py) * (a.x - px)) / area;
            let w = 1.0 - u - v;
            if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                let at = &mut depth[y * W + x];
                *at = at.min(1.0 / (u * a.z + v * b.z + w * c.z));
            }
        }
    }
}

/// What a view shows of the own body.
#[derive(Default)]
struct Taken {
    /// The share of the frame, a pixel counted by the share of it that is drawn.
    frame: Vec<f32>,
    /// Frames in which the near plane cuts the body open.
    cut: usize,
}

impl Taken {
    /// A view with `drawn` of the body, thinned from twice `dissolve` to nothing there.
    fn look(&mut self, depth: &[f32], drawn: f32, dissolve: f32) {
        let share = |z: f32| match dissolve {
            0.0 => drawn,
            d => drawn.min((z / d - 1.0).clamp(0.0, 1.0)),
        };
        let shown = |z: &&f32| z.is_finite() && share(**z) > 0.0;
        let sum: f32 = depth.iter().filter(shown).map(|z| share(*z)).sum();
        self.frame.push(sum / depth.len() as f32);
        // A surface that begins at the near plane was cut there.
        let near = crate::render::NEAR * 1.05;
        self.cut += usize::from(depth.iter().filter(shown).any(|z| *z < near));
    }

    /// The share of the frame that one in ten views is over, and the largest.
    fn says(&mut self) -> (f32, f32) {
        self.frame.sort_by(f32::total_cmp);
        let n = self.frame.len() - 1;
        (self.frame[n * 9 / 10], self.frame[n])
    }
}

/// The camera until 2026-12-24, for the numbers: one line from the eye (in the orbit from
/// the body's middle), and 6 back along it.
fn until_then(world: &dyn CollisionWorld, k: &Seat) -> Vec3 {
    let back = -view_dir(k.yaw, k.pitch);
    let (_, right) = yaw_vectors(k.yaw);
    let (from, to) = match k.follow {
        Follow::Shoulder => (k.head, k.head + back * BACK + right * SIDE + Vec3::Z * RISE),
        Follow::Orbit(Orbit { dist: d, .. }) => {
            (k.centre, k.centre + back * d + Vec3::Z * 90.0 * (d / 240.0))
        }
    };
    let tr = world.trace(Hull::Point, from, to);
    if tr.fraction < 1.0 {
        tr.end + (from - tr.end).normalize_or_zero() * 6.0
    } else {
        to
    }
}

/// The views of a scene, `yaws` round for each of three pitches: before and now.
fn views(
    s: &Scene,
    follow: Follow,
    bodies: &[(&str, ArchetypeFrame, &str)],
    yaws: usize,
) -> (Taken, Taken) {
    let (mut was, mut is) = (Taken::default(), Taken::default());
    for (avatar, frame, prop) in bodies {
        let d = body(avatar, prop, s.crouched);
        for yaw in 0..yaws {
            for pitch in match follow {
                Follow::Shoulder => [-45.0, 0.0, 45.0],
                Follow::Orbit(_) => [5.0, 20.0, 60.0],
            } {
                let k = seat(
                    *frame,
                    s.crouched,
                    yaw as f32 * 360.0 / yaws as f32,
                    pitch,
                    follow,
                );
                was.look(&depths(&d, &k, until_then(&s.world, &k)), 1.0, 0.0);
                let shot = Rig::still(&s.world, &k);
                let k = Seat {
                    pitch: shot.pitch,
                    ..k
                };
                is.look(&depths(&d, &k, shot.eye), shot.body, DISSOLVE);
            }
        }
    }
    (was, is)
}

/// The largest and the smallest body in the narrow places: never cut open, and never more
/// than a fifth of the frame. The camera until 2026-12-24 fails both, or this measures
/// nothing.
#[test]
fn the_own_body_is_never_cut_open_and_never_fills_the_frame() {
    let bodies = [BODIES[0], BODIES[6]];
    let narrow =
        |s: &Scene| ["a wall behind", "a corner", "58 high", "a corner, 58 high"].contains(&s.name);
    let scenes: Vec<Scene> = rooms().into_iter().chain(holes()).filter(narrow).collect();
    assert_eq!(scenes.len(), 4);
    let follows = [Follow::Shoulder, orbit(240.0)];
    for (s, all) in scenes
        .iter()
        .zip(each(&scenes, |s| follows.map(|f| views(s, f, &bodies, 8))))
    {
        for (follow, (mut was, mut is)) in follows.into_iter().zip(all) {
            let (_, most) = is.says();
            assert_eq!(is.cut, 0, "{} {follow:?}: cut open", s.name);
            assert!(
                most < 0.2,
                "{} {follow:?}: {:.0}% of the frame",
                s.name,
                most * 100.0
            );
            assert!(was.says().1 > 0.4, "{} {follow:?}: the old camera", s.name);
        }
    }
}

/// The body's box is the body's: what stands out of it is hair and weapons.
#[test]
fn the_bodies_stand_inside_the_box_the_eye_keeps_out_of() {
    for (avatar, frame, prop) in BODIES {
        let d = body(avatar, prop, false);
        let wide = d.points[..d.bare]
            .iter()
            .map(|p| p.truncate().length())
            .fold(0.0f32, f32::max);
        let tall = d.points[..d.bare]
            .iter()
            .map(|p| p.z)
            .fold(0.0f32, f32::max);
        let top = Hull::Player.eye_height() + FEET + crown(frame);
        assert!(
            wide < Hull::Player.maxs().x,
            "{avatar}: {wide:.1} from its middle"
        );
        assert!(
            tall < top + CLEAR_TOP,
            "{avatar}: {tall:.1} tall, the box {top}"
        );
    }
}

/// Every body in every scene, before and now, for the numbers of MODES.md 14.4.
#[test]
#[ignore = "minutes of drawing, by hand"]
fn the_share_of_the_frame() {
    let scenes: Vec<Scene> = rooms().into_iter().chain(holes()).collect();
    for follow in [Follow::Shoulder, orbit(240.0)] {
        for (s, (mut was, mut is)) in scenes
            .iter()
            .zip(each(&scenes, |s| views(s, follow, &BODIES, 24)))
        {
            let (n, (a, b), (c, d)) = (was.frame.len(), was.says(), is.says());
            println!(
                "{:26} {follow:?}: of {n} views, was {:.0}% at the 90th, {:.0}% at most, {} cut; is {:.0}%, {:.0}%, {}",
                s.name,
                a * 100.0,
                b * 100.0,
                was.cut,
                c * 100.0,
                d * 100.0,
                is.cut
            );
        }
    }
}
