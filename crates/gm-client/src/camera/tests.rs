//! The eye against scenes built here, and against every built map at places found by what
//! they are (MODES.md 14.4): no map's layout is named.

use std::collections::BTreeMap;

use gm_core::collide::BoxWorld;
use gm_core::sim::CROUCH_DROP;
use gm_core::vocab::ArchetypeFrame;

use super::*;

#[path = "bodies.rs"]
mod bodies;

const FEET: f32 = 24.0;
const FAR: f32 = 2048.0;
const DT: f32 = 1.0 / 60.0;
const FRAMES: [ArchetypeFrame; 4] = [
    ArchetypeFrame::Colossus,
    ArchetypeFrame::Striker,
    ArchetypeFrame::Caster,
    ArchetypeFrame::Infiltrator,
];

/// The pitches one plays at (more is a look at the sky or at one's feet).
const LEVEL: std::ops::RangeInclusive<f32> = -46.0..=61.0;

/// The RPG style's eye at this distance, the feet on the line a 1080p HUD gives them.
fn orbit(dist: f32) -> Follow {
    Follow::Orbit(Orbit {
        dist,
        feet: crate::rpg::FEET,
    })
}

/// Boxes about a body at the origin, its feet on the floor.
struct Scene {
    name: &'static str,
    world: BoxWorld,
    crouched: bool,
}

/// Everything on the far side of a plane `at` along an axis (0 x, 1 y, 2 z).
fn beyond(axis: usize, at: f32) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (Vec3::splat(-FAR), Vec3::splat(FAR));
    if at < 0.0 {
        hi[axis] = at;
    } else {
        lo[axis] = at;
    }
    (lo, hi)
}

fn pillar(x: f32, y: f32, half: f32) -> (Vec3, Vec3) {
    (
        Vec3::new(x - half, y - half, 0.0),
        Vec3::new(x + half, y + half, 200.0),
    )
}

fn scene(name: &'static str, crouched: bool, walls: &[(Vec3, Vec3)]) -> Scene {
    let mut world = BoxWorld::floor();
    for (lo, hi) in walls {
        world.push(*lo, *hi);
    }
    Scene {
        name,
        world,
        crouched,
    }
}

/// Rooms as the game has them: a wall at the back or before the face, corners, pillars.
fn rooms() -> Vec<Scene> {
    let (back, side) = (beyond(0, -16.5), beyond(1, -16.5));
    vec![
        scene("open", false, &[]),
        scene("a wall behind", false, &[back]),
        scene("a wall ahead", false, &[beyond(0, 16.5)]),
        scene("a corner", false, &[back, side]),
        scene("a corner, 94 high", false, &[back, side, beyond(2, 94.0)]),
        scene("a pillar", false, &[pillar(-48.0, 0.0, 16.0)]),
        scene("a thin pillar", false, &[pillar(-40.0, -12.0, 3.0)]),
        scene("a wall behind, crouched", true, &[back]),
    ]
}

/// Narrower than the game has: ceilings just over the crown, a passage hardly wider than
/// the body, a crawl hole and its dead end.
fn holes() -> Vec<Scene> {
    let (back, side) = (beyond(0, -16.5), beyond(1, -16.5));
    let passage = [beyond(1, 20.0), beyond(1, -20.0), beyond(2, 64.0)];
    let crawl = [beyond(1, 32.0), beyond(1, -32.0), beyond(2, 40.0)];
    vec![
        scene("58 high", false, &[beyond(2, 58.0)]),
        scene("a corner, 58 high", false, &[back, side, beyond(2, 58.0)]),
        scene("a passage", false, &passage),
        scene("its end", false, &[&passage[..], &[back]].concat()),
        scene("a crawl hole", true, &crawl),
        scene("its end, crouched", true, &[&crawl[..], &[back]].concat()),
    ]
}

fn seat(frame: ArchetypeFrame, crouched: bool, yaw: f32, pitch: f32, follow: Follow) -> Seat {
    let centre = Vec3::Z * (FEET + 0.03);
    let eye = Hull::Player.eye_height() - if crouched { CROUCH_DROP } else { 0.0 };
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

/// What is wrong with an eye there.
fn wrong(world: &dyn CollisionWorld, seat: &Seat, shot: Shot) -> Option<&'static str> {
    let (eye, pitch) = (shot.eye, shot.pitch);
    let seat = &Seat { pitch, ..*seat };
    if seat.in_body(eye) {
        return Some("in the body");
    }
    if !clear(world, seat.head, eye) {
        return Some("no line to the head");
    }
    let ahead = view_dir(seat.yaw, seat.pitch) * crate::render::NEAR;
    let (_, right) = yaw_vectors(seat.yaw);
    let up = right.cross(view_dir(seat.yaw, seat.pitch));
    let cut = [
        (1.0, 1.0),
        (-1.0, 1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
        (0.0, 0.0),
    ]
    .iter()
    .any(|(x, y)| {
        let at = ahead + right * (seat.lens.x * x) + up * (seat.lens.y * y);
        !clear(world, eye, eye + at)
    });
    cut.then_some("a wall cut by the near plane")
}

/// The eye from the body, as the view has it: how the picture stands.
fn in_view(seat: &Seat, eye: Vec3) -> Vec3 {
    let (ahead, right) = yaw_vectors(seat.yaw);
    let o = eye - seat.head;
    Vec3::new(o.dot(ahead), o.dot(right), o.z)
}

/// Where a point is in the frame, from its middle (0) to its right and lower edges (1).
fn in_frame(seat: &Seat, shot: Shot, p: Vec3) -> (f32, f32) {
    let ahead = view_dir(seat.yaw, shot.pitch);
    let (_, right) = yaw_vectors(seat.yaw);
    let by = p - shot.eye;
    let part = crate::render::NEAR / by.dot(ahead);
    (
        by.dot(right) * part / seat.lens.x,
        -by.dot(right.cross(ahead)) * part / seat.lens.y,
    )
}

/// Pitches a style allows, `step` degrees apart.
fn pitches(follow: Follow, step: usize) -> Vec<f32> {
    let (lo, hi) = match follow {
        Follow::Shoulder => (-89, 89),
        Follow::Orbit(_) => (5, 80),
    };
    let mut all: Vec<f32> = (lo..=hi).step_by(step).map(|p| p as f32).collect();
    all.push(hi as f32);
    all
}

/// What a sweep of one scene found.
#[derive(Default)]
struct Found {
    eyes: usize,
    wrong: BTreeMap<&'static str, usize>,
    first: Option<String>,
    /// The largest step of a turn, between two frames: at the pitches one plays at, and
    /// looking steeply up or down.
    step: f32,
    steep: f32,
}

/// Every yaw and pitch of a scene, the eye at rest and the eye of a view that turns at
/// `rate` degrees a second.
fn sweep_of(s: &Scene, follow: Follow, frames: &[ArchetypeFrame], step: usize, rate: f32) -> Found {
    let mut found = Found::default();
    for frame in frames {
        for pitch in pitches(follow, step) {
            let mut rig = Rig::default();
            let mut last: Option<Vec3> = None;
            let turn = rate * DT;
            for i in 0..(400.0 / turn) as usize {
                let k = seat(*frame, s.crouched, i as f32 * turn, pitch, follow);
                let turning = rig.frame(&s.world, &k, DT);
                let still = Rig::still(&s.world, &k);
                for (how, shot) in [("turning", turning), ("at rest", still)] {
                    found.eyes += 1;
                    if let Some(what) = wrong(&s.world, &k, shot) {
                        *found.wrong.entry(what).or_insert(0) += 1;
                        found.first.get_or_insert_with(|| {
                            format!("{how}, {frame:?}, yaw {}, pitch {pitch}: {shot:?}", k.yaw)
                        });
                    }
                }
                let now = in_view(&k, turning.eye);
                // The rig's first moments know nothing of the turn yet.
                if i > 20 {
                    let most = if LEVEL.contains(&pitch) {
                        &mut found.step
                    } else {
                        &mut found.steep
                    };
                    *most = most.max(last.map_or(0.0, |l| l.distance(now)));
                }
                last = Some(now);
            }
        }
    }
    found
}

/// The scenes side by side, a thread each.
fn each<T: Send>(scenes: &[Scene], job: impl Fn(&Scene) -> T + Sync) -> Vec<T> {
    std::thread::scope(|scope| {
        let job = &job;
        let all: Vec<_> = scenes.iter().map(|s| scope.spawn(move || job(s))).collect();
        all.into_iter()
            .map(|t| t.join().expect("a scene"))
            .collect()
    })
}

#[test]
fn in_the_open_the_eye_is_where_it_always_was() {
    let world = BoxWorld::floor();
    for frame in FRAMES {
        let k = seat(frame, false, 37.0, 10.0, Follow::Shoulder);
        let (_, right) = yaw_vectors(k.yaw);
        let shot = Rig::still(&world, &k);
        // 110 behind, 24 to the right, 12 up; two over the crown of the tall.
        let up = RISE.max(crown(frame) + 2.0);
        let was = k.head - view_dir(k.yaw, k.pitch) * BACK + right * SIDE + Vec3::Z * up;
        assert!(
            shot.eye.distance(was) < 0.01,
            "{frame:?}: {} {was}",
            shot.eye
        );
        assert_eq!(shot.body, 1.0);
        for dist in [120.0, 240.0, 400.0] {
            let k = seat(frame, false, 37.0, 20.0, orbit(dist));
            let shot = Rig::still(&world, &k);
            // `dist` before the body's middle, and its feet on their line of the frame.
            let ahead = view_dir(k.yaw, k.pitch);
            assert_eq!(shot.pitch, k.pitch);
            assert!(((k.centre - shot.eye).dot(ahead) - dist).abs() < 0.01);
            let (_, y) = in_frame(&k, shot, k.centre - Vec3::Z * FEET);
            assert!((y - crate::rpg::FEET).abs() < 1e-3, "{dist}: {y}");
            assert_eq!(shot.body, 1.0);
        }
    }
    // Twelve over the eye for all but the two large bodies.
    assert_eq!(
        FRAMES.map(|f| Post::Right.at(crown(f)).z),
        [16.0, 12.0, 12.0, 12.0]
    );
}

#[test]
fn the_eye_is_outside_the_body_with_a_clear_line_to_the_head() {
    let scenes: Vec<Scene> = rooms().into_iter().chain(holes()).collect();
    let frames = [ArchetypeFrame::Colossus, ArchetypeFrame::Infiltrator];
    let bad: Vec<String> = each(&scenes, |s| {
        [Follow::Shoulder, orbit(240.0)].map(|follow| {
            let f = sweep_of(s, follow, &frames, 25, 450.0);
            f.first
                .map(|e| format!("{} {follow:?}: {:?} of {}, {e}", s.name, f.wrong, f.eyes))
        })
    })
    .into_iter()
    .flatten()
    .flatten()
    .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A turn of 180 degrees a second in every room: the eye moves in the picture by no more
/// than an eighth of its boom between two frames. Until 2026-12-24 a pillar passing behind
/// the body moved it by 85 units of its 110 at once, and by 253 in the orbit.
#[test]
fn a_turn_moves_the_eye_without_a_jump() {
    let steps = each(&rooms(), |s| {
        [(Follow::Shoulder, BACK), (orbit(240.0), 246.0)].map(|(follow, boom)| {
            let most = pitches(follow, 15)
                .into_iter()
                .filter(|p| LEVEL.contains(p))
                .map(|p| turn_step(s, follow, p))
                .fold(0.0f32, f32::max);
            (s.name, follow, most, most / boom)
        })
    });
    for (name, follow, units, share) in steps.into_iter().flatten() {
        assert!(
            share < 1.0 / 8.0,
            "{name} {follow:?}: {units:.1} u in a frame"
        );
    }
}

fn turn_step(s: &Scene, follow: Follow, pitch: f32) -> f32 {
    let mut most = 0.0f32;
    for frame in [ArchetypeFrame::Colossus, ArchetypeFrame::Striker] {
        let mut rig = Rig::default();
        let mut last = None;
        for i in 0..150 {
            let k = seat(frame, s.crouched, i as f32 * 3.0, pitch, follow);
            let now = in_view(&k, rig.frame(&s.world, &k, DT).eye);
            if let Some(l) = last.filter(|_| i > 20) {
                most = most.max(now.distance(l));
            }
            last = Some(now);
        }
    }
    most
}

/// A body that runs backwards to a wall, stands there and runs away from it: the boom
/// comes in no faster than the wall and goes out again, a little at a time.
#[test]
fn the_boom_comes_in_before_a_wall_and_goes_out_after_it() {
    let mut world = BoxWorld::floor();
    let (lo, hi) = beyond(0, -16.5);
    world.push(lo, hi);
    for (follow, whole) in [(Follow::Shoulder, BACK), (orbit(240.0), 242.0)] {
        let mut rig = Rig::default();
        let mut x = 300.0f32;
        let mut long: Vec<f32> = Vec::new();
        for i in 0..240 {
            let speed = match i {
                0..60 => -320.0,
                60..90 => 0.0,
                _ => 320.0,
            };
            x = (x + speed * DT).max(0.0);
            let mut k = seat(ArchetypeFrame::Striker, false, 0.0, 10.0, follow);
            k.centre.x += x;
            k.head.x += x;
            let shot = rig.frame(&world, &k, DT);
            assert_eq!(wrong(&world, &k, shot), None, "frame {i}");
            long.push(shot.eye.distance(k.head));
        }
        let step = long
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        assert!(step < whole / 8.0, "{follow:?}: {step:.1} u in a frame");
        // (The orbit rises there, and comes nearer, but not into the neck.)
        let shoulder = follow == Follow::Shoulder;
        let at_wall = if shoulder { 0.0..35.0 } else { 50.0..260.0 };
        assert!(at_wall.contains(&long[80]), "{follow:?}: {:.1}", long[80]);
        // (Still sinking, the orbit is a little nearer to the head than when it is down.)
        let all = whole * if shoulder { 0.98 } else { 0.75 };
        assert!(long[239] > all, "{follow:?}: out again {:.1}", long[239]);
        // It never comes in again on its way out.
        let out = long[90..].windows(2).all(|w| w[1] >= w[0] - 0.01);
        assert!(out || !shoulder);
    }
}

/// The whole of the body in the frame, over the line `low`: its feet's and its crown's
/// edges.
fn whole(k: &Seat, shot: Shot, low: f32) -> Result<(), String> {
    let (_, right) = yaw_vectors(k.yaw);
    let crown = k.head + Vec3::Z * k.crown;
    let feet = k.centre - Vec3::Z * FEET;
    for (what, p) in [("feet", feet), ("crown", crown)] {
        for side in [-12.0, 12.0] {
            let (x, y) = in_frame(k, shot, p + right * side);
            if x.abs() > 0.5 || !(-0.95..low).contains(&y) {
                return Err(format!("the {what} at {x:.2}, {y:.2}: {shot:?}"));
            }
        }
    }
    Ok(())
}

/// The RPG style with its back to a wall (PLAY-A, A-25: the eye sat on her neck): it looks
/// from higher up, comes no nearer than to where the body is small, and the whole of the body
/// is in the frame.
#[test]
fn before_a_wall_the_orbit_rises_and_shows_the_whole_body() {
    for s in rooms() {
        for frame in FRAMES {
            for yaw in (0..24).map(|i| i as f32 * 15.0) {
                for dist in [120.0, 240.0, 400.0] {
                    let k = seat(frame, s.crouched, yaw, crate::rpg::PITCH_START, orbit(dist));
                    let shot = Rig::still(&s.world, &k);
                    let far = (k.centre - shot.eye).dot(view_dir(yaw, shot.pitch));
                    let what = format!("{}, {frame:?}, yaw {yaw}, {dist}", s.name);
                    assert_eq!(wrong(&s.world, &k, shot), None, "{what}");
                    // (In a corner under a low ceiling it can neither rise nor go back: 14.1.)
                    if s.name.contains("high") {
                        continue;
                    }
                    // (What hides a shoulder is come before all the same: 14.1.)
                    let beside = s.name.contains("pillar");
                    let (room, keeps) = if beside { (0.1, 0.6) } else { (0.03, 0.85) };
                    if let Err(why) = whole(&k, shot, crate::rpg::FEET + room) {
                        panic!("{what}: {why}");
                    }
                    let least = (dist * CLOSE_SHARE).max(CLOSE).min(dist);
                    assert!(far > least * keeps, "{what}: {far:.0} off, {shot:?}");
                }
            }
        }
    }
    // Where a new character arrives, two or three metres before the Yard's wall, the horizon
    // is in the frame.
    let mut k = seat(ArchetypeFrame::Striker, false, 0.0, 20.0, orbit(240.0));
    k.centre.x += 64.0;
    k.head.x += 64.0;
    let shot = Rig::still(&rooms()[1].world, &k);
    assert!((20.0..=STEEP).contains(&shot.pitch), "{shot:?}");
    let (_, y) = in_frame(&k, shot, shot.eye + Vec3::X * 1.0e5);
    assert!(y > -0.95, "{y}, {shot:?}");
}

fn hidden(world: &dyn CollisionWorld, k: &Seat, shot: Shot) -> usize {
    (0..=8)
        .filter(|i| !clear(world, shot.eye, k.shins().lerp(k.head, *i as f32 / 8.0)))
        .count()
}

#[test]
fn the_orbit_stays_on_the_body_s_side_of_a_wall_it_could_look_over() {
    for back in (40..=360).step_by(20).map(|b| b as f32) {
        for (high, thick) in [(96.0, 16.0), (160.0, 16.0), (256.0, 16.0), (256.0, 400.0)] {
            let mut world = BoxWorld::floor();
            world.push(
                Vec3::new(-back - thick, -FAR, 0.0),
                Vec3::new(-back, FAR, high),
            );
            for frame in FRAMES {
                for dist in [120.0, 240.0, 320.0, 400.0] {
                    let start = crate::rpg::PITCH_START;
                    let k = seat(frame, false, 0.0, start, orbit(dist));
                    let shot = Rig::still(&world, &k);
                    let what = format!("{high} high, {back} behind, {frame:?}, {dist}: {shot:?}");
                    assert_eq!(wrong(&world, &k, shot), None, "{what}");
                    assert_eq!(hidden(&world, &k, shot), 0, "{what}");
                    assert!(shot.eye.x > -back - 4.0, "{what}");
                    if let Err(why) = whole(&k, shot, crate::rpg::FEET + 0.03) {
                        panic!("{what}: {why}");
                    }
                }
            }
        }
    }
}

struct Hill(f32);

impl CollisionWorld for Hill {
    fn trace(&self, _: Hull, start: Vec3, end: Vec3) -> gm_core::trace::Trace {
        let (sin, cos) = self.0.to_radians().sin_cos();
        let face = Vec3::new(sin, 0.0, cos);
        let (from, to) = (start.dot(face), end.dot(face));
        let mut tr = gm_core::trace::Trace::clear(start, end);
        if from < 0.0 {
            tr.start_solid = true;
            tr.fraction = 0.0;
            tr.end = start;
        } else if to < 0.0 {
            tr.fraction = from / (from - to);
            tr.end = start.lerp(end, tr.fraction);
            tr.plane_normal = face;
        }
        tr
    }
}

#[test]
fn what_is_low_or_thin_or_a_hillside_does_not_move_the_orbit() {
    let start = crate::rpg::PITCH_START;
    let k = seat(ArchetypeFrame::Striker, false, 0.0, start, orbit(400.0));
    let open = Rig::still(&BoxWorld::floor(), &k);
    let across = |back: f32, half: f32, high: f32| {
        let mut world = BoxWorld::floor();
        world.push(
            Vec3::new(-back - 8.0, -half, 0.0),
            Vec3::new(-back, half, high),
        );
        world
    };
    for (what, world) in [
        ("a fence at the heels", across(17.0, FAR, 44.0)),
        ("a fence further off", across(200.0, FAR, 44.0)),
        ("a post", across(249.0, 4.0, 120.0)),
    ] {
        assert_eq!(Rig::still(&world, &k), open, "{what}");
    }
    for slope in [8.0, 15.0, 25.0] {
        assert_eq!(Rig::still(&Hill(slope), &k), open, "{slope} degrees");
    }
}

#[test]
fn on_the_first_steps_from_every_spawn_no_wall_hides_the_body() {
    let (mut views, mut behind) = (0, 0);
    for (_, bsp) in &built_maps() {
        for e in bsp.entities.iter().filter(|e| e.classname() == "gm_spawn") {
            let (Some(at), yaw) = (e.origin(), e.f32("angle").unwrap_or(0.0)) else {
                continue;
            };
            let (ahead, _) = yaw_vectors(yaw);
            let from = at + Vec3::Z * 16.0;
            let far = bsp.trace(Hull::Player, from, from + ahead * 320.0).end;
            for step in 0..=16 {
                let up = from.lerp(far, step as f32 / 16.0);
                let at = bsp.trace(Hull::Player, up, up - Vec3::Z * 256.0).end;
                let start = crate::rpg::PITCH_START;
                for dist in [crate::rpg::DIST_DEFAULT, crate::rpg::DIST_MAX] {
                    let mut k = seat(ArchetypeFrame::Striker, false, yaw, start, orbit(dist));
                    k.head += at - k.centre;
                    k.centre = at;
                    let shot = Rig::still(bsp, &k);
                    behind += usize::from(hidden(bsp, &k, shot) > 0);
                    views += 1;
                }
            }
        }
    }
    println!("{views} views from the spawns, something before the body in {behind}");
    assert!(views > 1000, "{views}");
    assert!(behind * 200 <= views, "{behind} of {views}");
}

/// The same at the places of the built maps, with their ceilings: how many views have the
/// whole body in the frame, and how many over the bar.
#[test]
fn on_every_map_the_orbit_shows_the_whole_body() {
    let (mut views, mut in_it, mut over, mut behind) = (0, 0, 0, 0);
    for (name, bsp) in &built_maps() {
        let (mut here, mut shown) = (0, 0);
        for (i, at) in standing(bsp).into_iter().enumerate() {
            for yaw in (0..8).map(|i| i as f32 * 45.0) {
                let start = crate::rpg::PITCH_START;
                let mut k = seat(FRAMES[i % 4], false, yaw, start, orbit(240.0));
                k.head += at - k.centre;
                k.centre = at;
                let shot = Rig::still(bsp, &k);
                here += 1;
                shown += usize::from(whole(&k, shot, 0.98).is_ok());
                over += usize::from(whole(&k, shot, crate::rpg::FEET + 0.03).is_ok());
                k.follow = orbit(crate::rpg::DIST_MAX);
                behind += usize::from(hidden(bsp, &k, Rig::still(bsp, &k)) >= 3);
            }
        }
        println!("{name}: {here} views, the whole body in {shown}");
        (views, in_it) = (views + here, in_it + shown);
    }
    println!("{views} views, the whole body in {in_it}, over the bar in {over}");
    println!("a third of the body behind something, all the way out: {behind}");
    assert!(in_it * 100 >= views * 97, "{in_it} of {views}");
    assert!(behind * 100 <= views * 4, "{behind} of {views}");
}

/// Away from the wall the eye goes back down, and a view that is turned past it has it up
/// in time.
#[test]
fn the_orbit_sinks_again_in_the_open() {
    let world = &rooms()[1].world;
    let mut rig = Rig::default();
    let mut k = seat(ArchetypeFrame::Striker, false, 0.0, 30.0, orbit(240.0));
    let mut last = rig.frame(world, &k, DT).pitch;
    assert!(last > STEEP);
    for i in 0..300 {
        k.centre.x += 320.0 * DT;
        k.head.x += 320.0 * DT;
        let shot = rig.frame(world, &k, DT);
        assert_eq!(wrong(world, &k, shot), None, "frame {i}");
        assert!((shot.pitch - last).abs() < 4.0, "frame {i}");
        last = shot.pitch;
    }
    assert!((last - 30.0).abs() < 3.0, "{last}");
}

/// Another control style takes the eye over (PLAY-A, A-17): it goes to its place, from the
/// other's or out of the head, and is not there at once.
#[test]
fn another_style_s_eye_is_gone_to_and_not_jumped_to() {
    let world = BoxWorld::floor();
    let of = |follow, pitch| seat(ArchetypeFrame::Striker, false, 0.0, pitch, follow);
    let styles = [(Follow::Shoulder, 0.0), (orbit(240.0), 30.0)];
    for (from, to) in [(0, 1), (1, 0)] {
        let mut rig = Rig::default();
        let (was, is) = (of(styles[from].0, 0.0), of(styles[to].0, 0.0));
        let mut last = Vec3::ZERO;
        for _ in 0..30 {
            last = rig.frame(&world, &was, DT).eye;
        }
        let mut most = 0.0f32;
        for _ in 0..30 {
            let shot = rig.frame(&world, &is, DT);
            assert_eq!(wrong(&world, &is, shot), None);
            most = most.max(shot.eye.distance(last));
            last = shot.eye;
        }
        assert!(most < 12.0, "{from} to {to}: {most} in a frame");
        assert!(last.distance(Rig::still(&world, &is).eye) < 0.5);
    }
    let mut rig = Rig::default();
    let k = of(orbit(240.0), 30.0);
    rig.forget();
    rig.leave_the_head();
    let first = rig.frame(&world, &k, DT);
    assert!(first.eye.distance(k.head) < 12.0, "{first:?}");
    assert_eq!(first.body, 0.0, "nothing of the body from within it");
    let there = (0..30).map(|_| rig.frame(&world, &k, DT)).last().unwrap();
    assert_eq!(there, Rig::still(&world, &k));
}

/// PLAY-B, B-30: who stands between the eye and the own body is thinned, in both styles;
/// who stands beside it, behind it or beyond it is not; and who is at the eye itself is
/// all but gone, as the own body would be.
#[test]
fn a_body_before_the_own_one_gives_way() {
    let world = BoxWorld::floor();
    let of = |x: f32, y: f32| {
        let at = Vec3::new(x, y, FEET);
        gm_core::sim::capsule_at(at, Hull::Player, ArchetypeFrame::Striker, false)
    };
    for (follow, pitch) in [(Follow::Shoulder, 5.0), (orbit(240.0), 30.0)] {
        let k = seat(ArchetypeFrame::Striker, false, 0.0, pitch, follow);
        let mut rig = Rig::default();
        let eye = rig.frame(&world, &k, DT).eye;
        assert_eq!(
            rig.shows(eye, &of(-45.0, 0.0)),
            THINNED,
            "{follow:?}: before it"
        );
        for (x, y) in [(60.0, 0.0), (0.0, 60.0), (-45.0, -70.0), (-600.0, 0.0)] {
            assert_eq!(rig.shows(eye, &of(x, y)), 1.0, "{follow:?}: {x}, {y}");
        }
    }
    let k = seat(ArchetypeFrame::Striker, false, 0.0, 0.0, Follow::Shoulder);
    let mut rig = Rig::default();
    let eye = rig.frame(&world, &k, DT).eye;
    assert!(rig.shows(eye, &of(eye.x, eye.y)) < 0.2);
}

/// A door's jamb behind the body and to its left: the eye comes in until it hides neither
/// shoulder (a clear line to the head alone leaves half of the body behind it).
#[test]
fn a_jamb_hides_no_half_of_the_body() {
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(-60.0, -2.0, 0.0), Vec3::new(-18.0, 200.0, 200.0));
    let k = seat(ArchetypeFrame::Striker, false, 0.0, 0.0, Follow::Shoulder);
    let left = k.head + Vec3::new(0.0, SHOULDER, -NECK);
    let open = k.head + Vec3::new(-BACK, -SIDE, RISE);
    assert!(clear(&world, k.head, open) && !clear(&world, left, open));
    let shot = Rig::still(&world, &k);
    let eye = shot.eye;
    assert!(clear(&world, left, eye), "{eye}");
    assert_eq!(wrong(&world, &k, shot), None);
    // No nearer than that asks for.
    assert!((-60.0..-30.0).contains(&eye.x), "{eye}");
}

#[test]
fn the_aim_is_taken_from_the_eye_of_the_frame() {
    for s in rooms() {
        let mut rig = Rig::default();
        for i in 0..40 {
            let k = seat(
                ArchetypeFrame::Striker,
                s.crouched,
                i as f32 * 9.0,
                5.0,
                Follow::Shoulder,
            );
            let shot = rig.frame(&s.world, &k, DT);
            assert_eq!(rig.eye(&s.world, &k), shot.eye, "{} frame {i}", s.name);
        }
    }
}

/// A body moved by the zone (an entry, a respawn) takes the eye with it at once.
#[test]
fn a_body_put_elsewhere_takes_the_eye_along() {
    let mut world = BoxWorld::floor();
    let (lo, hi) = beyond(0, -16.5);
    world.push(lo, hi);
    let mut rig = Rig::default();
    let mut k = seat(ArchetypeFrame::Striker, false, 0.0, 0.0, Follow::Shoulder);
    rig.frame(&world, &k, DT);
    k.centre.x += 900.0;
    k.head.x += 900.0;
    let shot = rig.frame(&world, &k, DT);
    assert_eq!(shot, Rig::still(&world, &k));
    assert_eq!(shot.body, 1.0);
}

/// Where a map lets a body stand, by what is there: its spawns, goals and shrines, and
/// from each the wall in every direction.
fn standing(bsp: &gm_bsp::Bsp) -> Vec<Vec3> {
    let mut out = Vec::new();
    for class in [
        "gm_spawn",
        "gm_goal",
        "gm_shrine",
        "gm_altar",
        "info_player_start",
    ] {
        for at in bsp.points(class) {
            let from = at + Vec3::Z * 40.0;
            if bsp.trace(Hull::Player, from, from).start_solid {
                continue;
            }
            let down = |p: Vec3| bsp.trace(Hull::Player, p, p - Vec3::Z * 256.0).end;
            let place = down(from);
            out.push(place);
            for i in 0..8 {
                let (ahead, _) = yaw_vectors(i as f32 * 45.0 + 7.0);
                let up = place + Vec3::Z * 8.0;
                out.push(down(bsp.trace(Hull::Player, up, up + ahead * 600.0).end));
            }
        }
    }
    out
}

/// The eye at every one of a map's places, all round: how many were looked from, and
/// what was wrong.
fn on_map(bsp: &gm_bsp::Bsp, yaws: usize) -> (usize, Vec<String>) {
    let (mut eyes, mut bad) = (0, Vec::new());
    for at in standing(bsp) {
        for (follow, pitches) in [
            (Follow::Shoulder, [-40.0, 0.0, 50.0]),
            (orbit(240.0), [5.0, 20.0, 80.0]),
        ] {
            for i in 0..yaws * pitches.len() {
                let yaw = (i / pitches.len()) as f32 * 360.0 / yaws as f32;
                let mut k = seat(
                    FRAMES[i % 4],
                    false,
                    yaw,
                    pitches[i % pitches.len()],
                    follow,
                );
                k.head += at - k.centre;
                k.centre = at;
                let shot = Rig::still(bsp, &k);
                eyes += 1;
                if let Some(what) = wrong(bsp, &k, shot) {
                    bad.push(format!("{what}: at {at}, yaw {yaw}, {follow:?}, {shot:?}"));
                }
            }
        }
    }
    (eyes, bad)
}

fn built_maps() -> Vec<(String, gm_bsp::Bsp)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");
    let mut all: Vec<_> = std::fs::read_dir(dir)
        .expect("the built maps")
        .map(|f| f.expect("a map").path())
        .filter(|p| p.extension().is_some_and(|e| e == "bsp"))
        .map(|p| {
            let name = p
                .file_stem()
                .expect("a name")
                .to_string_lossy()
                .into_owned();
            (name, gm_bsp::Bsp::load(&p).expect("a built map"))
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn on_every_map_the_eye_is_out_of_the_walls_and_the_body() {
    let maps = built_maps();
    let mut looked = 0;
    for (name, bsp) in &maps {
        let (eyes, bad) = on_map(bsp, 6);
        looked += eyes;
        assert!(
            bad.is_empty(),
            "{name}: {} of {eyes}\n{:#?}",
            bad.len(),
            &bad[..1]
        );
    }
    assert!(looked > 1000, "{looked} eyes on {} maps", maps.len());
}

/// The dense sweep, for the numbers of MODES.md 14.4, and what a frame costs:
/// `cargo test --release -p gm-client camera -- --ignored --nocapture`.
#[test]
#[ignore = "a minute of sweeping, by hand"]
fn the_dense_sweep() {
    let scenes: Vec<Scene> = rooms().into_iter().chain(holes()).collect();
    for follow in [Follow::Shoulder, orbit(240.0), orbit(120.0)] {
        for (s, f) in scenes
            .iter()
            .zip(each(&scenes, |s| sweep_of(s, follow, &FRAMES, 9, 180.0)))
        {
            println!(
                "{:26} {follow:?}: {} eyes, wrong {:?}, step {:.1} u, steep {:.1} u {:?}",
                s.name, f.eyes, f.wrong, f.step, f.steep, f.first
            );
        }
    }
    for (name, bsp) in &built_maps() {
        let from = web_time::Instant::now();
        let (eyes, bad) = on_map(bsp, 24);
        let each = from.elapsed().as_secs_f64() * 1e6 / eyes.max(1) as f64;
        println!(
            "{name}: {eyes} eyes, {} wrong, {each:.1} us an eye {:?}",
            bad.len(),
            bad.first()
        );
    }
}
