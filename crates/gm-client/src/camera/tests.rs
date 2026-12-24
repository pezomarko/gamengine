//! The eye against scenes built here (MODES.md 14.4): no map is named.

use gm_core::collide::BoxWorld;
use gm_core::sim::CROUCH_DROP;
use gm_core::vocab::ArchetypeFrame;

use super::*;

#[path = "bodies.rs"]
mod bodies;

const FEET: f32 = 24.0;
const FAR: f32 = 2048.0;

/// A room of boxes about a body at the origin, its feet on the floor.
struct Scene {
    name: &'static str,
    world: BoxWorld,
    crouched: bool,
}

fn scene(name: &'static str, walls: &[(Vec3, Vec3)]) -> Scene {
    let mut world = BoxWorld::floor();
    for (lo, hi) in walls {
        world.push(*lo, *hi);
    }
    Scene {
        name,
        world,
        crouched: false,
    }
}

/// Everything on the far side of a plane `at` along an axis (0 x, 1 y, 2 z), towards `sign`.
fn beyond(axis: usize, at: f32) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (Vec3::splat(-FAR), Vec3::splat(FAR));
    if at < 0.0 {
        hi[axis] = at
    } else {
        lo[axis] = at
    }
    (lo, hi)
}

fn scenes() -> Vec<Scene> {
    let (back, side) = (beyond(0, -16.5), beyond(1, -16.5));
    let pillar = |x: f32, y: f32, half: f32| {
        (
            Vec3::new(x - half, y - half, 0.0),
            Vec3::new(x + half, y + half, 200.0),
        )
    };
    let mut all = vec![
        scene("open", &[]),
        scene("wall", &[back]),
        scene("corner", &[back, side]),
        scene("low", &[beyond(2, 58.0)]),
        scene("low corner", &[back, side, beyond(2, 58.0)]),
        scene("corner under 94", &[back, side, beyond(2, 94.0)]),
        scene("pillar", &[pillar(-48.0, 0.0, 16.0)]),
        scene("thin pillar", &[pillar(-40.0, -12.0, 3.0)]),
        scene("wall ahead", &[beyond(0, 16.5)]),
        scene(
            "passage",
            &[beyond(1, 20.0), beyond(1, -20.0), beyond(2, 64.0)],
        ),
        scene(
            "dead end",
            &[back, beyond(1, 20.0), beyond(1, -20.0), beyond(2, 64.0)],
        ),
    ];
    let mut crawl = scene(
        "crawl",
        &[beyond(1, 32.0), beyond(1, -32.0), beyond(2, 40.0)],
    );
    crawl.crouched = true;
    let mut crawl_end = scene(
        "crawl's end",
        &[back, beyond(1, 32.0), beyond(1, -32.0), beyond(2, 40.0)],
    );
    crawl_end.crouched = true;
    all.extend([crawl, crawl_end]);
    all
}

fn seat(frame: ArchetypeFrame, crouched: bool, yaw: f32, pitch: f32, follow: Follow) -> Seat {
    let centre = Vec3::new(0.0, 0.0, FEET + 0.03);
    let eye = if crouched { 22.0 - CROUCH_DROP } else { 22.0 };
    Seat {
        centre,
        head: centre + Vec3::Z * eye,
        crown: crown(frame),
        yaw,
        pitch,
        follow,
        lens: crate::render::near_half(16.0 / 9.0),
    }
}

const FRAMES: [ArchetypeFrame; 4] = [
    ArchetypeFrame::Colossus,
    ArchetypeFrame::Striker,
    ArchetypeFrame::Caster,
    ArchetypeFrame::Infiltrator,
];

/// What is wrong with an eye there.
fn wrong(world: &dyn CollisionWorld, seat: &Seat, shot: &Shot) -> Option<&'static str> {
    let eye = shot.eye;
    if seat.in_body(eye) {
        return Some("in the body");
    }
    if !clear(world, seat.head, eye) {
        return Some("no line to the head");
    }
    let ahead = view_dir(seat.yaw, seat.pitch);
    let (_, right) = yaw_vectors(seat.yaw);
    let up = right.cross(ahead);
    for (x, y) in [
        (1.0, 1.0),
        (-1.0, 1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
        (0.0, 0.0),
    ] {
        let p =
            eye + ahead * crate::render::NEAR + right * (seat.lens.x * x) + up * (seat.lens.y * y);
        if !clear(world, eye, p) {
            return Some("the near plane in a wall");
        }
    }
    None
}

#[test]
fn probe() {
    for s in scenes() {
        for follow in [Follow::Shoulder, Follow::Orbit(240.0), Follow::Orbit(120.0)] {
            let mut n = 0;
            let mut bad = std::collections::BTreeMap::new();
            let mut first = String::new();
            let mut worst = (0.0f32, String::new());
            let mut posts = std::collections::BTreeMap::new();
            let mut steps: Vec<f32> = Vec::new();
            let mut level = 0.0f32;
            for frame in FRAMES {
                let mut p = -89.0f32;
                while p <= 89.0 {
                    if matches!(follow, Follow::Orbit(_)) && !(5.0..=80.0).contains(&p) {
                        p += 8.9;
                        continue;
                    }
                    let mut rig = Rig::default();
                    let mut last: Option<Vec3> = None;
                    for i in 0..360 {
                        let k = seat(frame, s.crouched, i as f32 * 3.0, p, follow);
                        let shot = rig.frame(&s.world, &k, 1.0 / 60.0);
                        // In the view's own frame: how the picture moved.
                        let o = shot.eye - k.head;
                        let (f, r) = yaw_vectors(k.yaw);
                        let v = Vec3::new(o.dot(f), o.dot(r), o.z);
                        if let Some(l) = last.filter(|_| i > 30) {
                            let d: f32 = (v - l).length();
                            if d > worst.0 {
                                worst = (
                                    d,
                                    format!(
                                        "{frame:?} yaw {} pitch {p:.0} {l:.0} to {v:.0} post {:?} at {:.0} out {:.2}",
                                        k.yaw, rig.post, rig.at, rig.out
                                    ),
                                );
                            }
                            steps.push(d);
                            if (-46.0..61.0).contains(&p) {
                                level = level.max(d);
                            }
                        }
                        last = Some(v);
                        n += 1;
                        *posts.entry(format!("{:?}", rig.post)).or_insert(0) += 1;
                        for (what, shot) in [("turning", shot), ("still", Rig::still(&s.world, &k))]
                        {
                            if let Some(w) = wrong(&s.world, &k, &shot) {
                                *bad.entry((what, w)).or_insert(0) += 1;
                                if first.is_empty() {
                                    first = format!(
                                        "{what} {w} {frame:?} yaw {} pitch {p} eye {:?} head {:?}",
                                        k.yaw, shot.eye, k.head
                                    );
                                }
                            }
                        }
                    }
                    p += 8.9;
                }
            }
            steps.sort_by(f32::total_cmp);
            let q = |f: f32| steps[((steps.len() - 1) as f32 * f) as usize];
            println!(
                "{:16} {:?} n {n} bad {bad:?} {first}\n      posts {posts:?} step p50 {:.2} p99 {:.2} max {:.2} level {level:.2} {}",
                s.name,
                follow,
                q(0.5),
                q(0.99),
                q(1.0),
                worst.1
            );
        }
    }
}
