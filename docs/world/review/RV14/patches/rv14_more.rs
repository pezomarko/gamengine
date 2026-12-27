//! RV14 (review, 2026-12-27): more probes of the held move on a land (package K18).
//! A file of the reviewer's, copied into `crates/gm-land/tests/` for one command and taken
//! out by the same command. It prints; the one thing it judges is said where it does.
//!
//! 1. An old client against a new zone: the client's prediction with the old path (the same
//!    ground through a wrapper that does not answer `slide_steps_off`), started `LAG` frames
//!    back from the zone's own mover and run forward over the frames since, as a client does
//!    after each word of the zone: how far its body is from the zone's, and for how long.
//! 2. The zone and a new client's prediction on the valley's real ground and through its
//!    pieces (the church, the cloister, the gates): frame by frame to the bit.
//! 3. A held move at each piece: now and as a map.

use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::collide::Composite;
use gm_core::fixture::FixtureWorld;
use gm_core::sim::test_content::{pack, phase2_build};
use gm_core::sim::{Company, Input, Mover, Zone, buttons, step_mover};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull, Trace};
use gm_land::{Ground, LandDir, LandWorld, Tile};

const RATE: TickRate = TickRate::COMBAT;
const SETTLE: usize = 8;
/// Frames between what the zone last said and the frame the client predicts: 6 (94 ms).
const LAG: usize = 6;

struct AsMap<'a>(&'a dyn CollisionWorld);

impl CollisionWorld for AsMap<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        self.0.trace(hull, start, end)
    }
}

fn land(h: impl Fn(f64) -> f64 + Copy) -> LandWorld {
    let q = move |x: i64, _y: i64| (4.0 * h(x as f64).clamp(-8000.0, 8000.0)).round() as i32;
    let tiles = (-1..=0)
        .flat_map(|x| (-1..=0).map(move |y| [x, y]))
        .map(|at| Tile::from_fn(at, 4096, 128, q).unwrap())
        .collect();
    LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
}

fn build(content: &ContentPack) -> Build {
    Build {
        actives: ["dash", "charge", "leap"]
            .map(|k| content.find(k).unwrap())
            .to_vec(),
        ..phase2_build(content)
    }
}

fn input(yaw: f32, forward: f32, ability: u8, jump: bool) -> Input {
    Input {
        buttons: if jump { buttons::JUMP } else { 0 },
        yaw,
        pitch: 0.0,
        forward,
        side: 0.0,
        ability,
        held: 0,
        target: 0,
        use_slot: 0,
    }
}

fn frames(yaw: f32, slot: u8, secs: f32) -> Vec<Input> {
    let mut f = vec![input(yaw, 0.0, 0, false); SETTLE];
    f.push(input(yaw, 1.0, slot, false));
    for _ in 0..(secs / RATE.dt()) as usize {
        f.push(input(yaw, 1.0, 0, false));
    }
    f
}

fn start(world: &dyn CollisionWorld, x: f32, y: f32, top: f32) -> Option<Vec3> {
    let high = Vec3::new(x, y, top);
    let down = world.trace(Hull::Player, high, high - Vec3::Z * 8000.0);
    (!down.start_solid && !down.all_solid && down.fraction < 1.0)
        .then_some(down.end + Vec3::Z * 0.03125)
}

/// The zone's run: after each frame, its tick, the frame and the zone's mover.
fn by_zone(
    world: &dyn CollisionWorld,
    content: &ContentPack,
    at: Vec3,
    frames: &[Input],
) -> (Sheet, Vec<(u32, Input, Mover)>) {
    let mut zone = Zone::new(RATE, 7, Vec::new(), content.clone());
    let id = zone.add_player_at(build(content), 0, at, frames[0].yaw);
    let mut out = Vec::new();
    for f in frames {
        let p = zone.player(id).unwrap();
        let t = p.last_input_tick + p.queued_frames() as u32 + 1;
        zone.queue_input(id, t, *f, 0);
        zone.step(world);
        let p = zone.player(id).unwrap();
        // The zone keeps a frame in reserve: what it ran is the frame of its last tick.
        out.push((p.last_input_tick, *f, p.mover));
    }
    (zone.player(id).unwrap().sheet.clone(), out)
}

/// 1. An old client against a new zone.
#[test]
fn rv14_an_old_client_against_a_new_zone() {
    let content = pack(RATE);
    println!("| ground | move | frames the old client's body is over 4 u from the zone's | over 16 u | the farthest (u) | of it upward (u) |");
    println!("|---|---|---|---|---|---|");
    for deg in [0.0f32, 10.0, 20.0, 30.0, 45.0, 60.0] {
        let t = f64::from(deg.to_radians().tan());
        let w = land(move |x| if x <= 0.0 { 0.0 } else { t * x });
        let old = AsMap(&w);
        let at = start(&w, -80.0, 0.0, 4000.0).unwrap();
        for (name, slot) in [("walk", 0u8), ("Dash", 1), ("Charge", 2), ("Leap", 3)] {
            let f = frames(0.0, slot, 2.0);
            let (sheet, ran) = by_zone(&w, &content, at, &f);
            // The frames by the tick the zone ran them at.
            let (mut over4, mut over16, mut far, mut up) = (0, 0, 0.0f32, 0.0f32);
            for k in LAG..ran.len() {
                let (tick_k, _, zone_now) = ran[k];
                let (tick_0, _, mut m) = ran[k - LAG];
                if tick_k == tick_0 {
                    continue;
                }
                let mut sink = Vec::new();
                // The frames the zone ran after `tick_0`, up to `tick_k`: the frame of tick
                // `t` is the one queued for it, `f[t - 1]`.
                for t in tick_0 + 1..=tick_k {
                    let sent = f[(t as usize - 1).min(f.len() - 1)];
                    step_mover(&old, &sheet, &mut m, &sent, t, RATE.dt(), Company::NONE, &mut sink);
                }
                let d = m.mv.origin - zone_now.mv.origin;
                over4 += u32::from(d.length() > 4.0);
                over16 += u32::from(d.length() > 16.0);
                if d.length() > far {
                    far = d.length();
                    up = d.z;
                }
            }
            println!("| {deg} deg | {name} | {over4} | {over16} | {far:.0} | {up:.0} |");
        }
    }
}

/// 2. The zone and a new client's prediction on real ground, to the bit. This one judges:
/// it fails on the first frame that differs.
#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_zone_and_prediction_on_real_ground() {
    let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND");
    let w: LandWorld = LandDir::open(Path::new(&dir)).unwrap().world().unwrap();
    let content = pack(RATE);
    let mut places: Vec<(String, f32, f32)> = Vec::new();
    for p in w.pieces() {
        let (lo, hi) = p.bounds();
        // Outside each side of the piece, 200 units off, and its middle.
        let (cx, cy) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
        places.push((format!("{} west", p.name), lo[0] - 200.0, cy));
        places.push((format!("{} east", p.name), hi[0] + 200.0, cy));
        places.push((format!("{} south", p.name), cx, lo[1] - 200.0));
        places.push((format!("{} north", p.name), cx, hi[1] + 200.0));
    }
    for (x, y) in [
        (131700.0f32, 87300.0f32),
        (128700.0, 96300.0),
        (101700.0, 123300.0),
        (128700.0, 117300.0),
        (83185.0, 49058.0),
        (50860.0, 95725.0),
        (79546.0, 49402.0),
    ] {
        places.push((format!("{x},{y}"), x, y));
    }
    let (mut runs, mut compared, mut skipped) = (0, 0, 0);
    for (name, x, y) in &places {
        let Some(g) = w.ground_at(*x, *y) else {
            skipped += 1;
            continue;
        };
        let Some(at) = start(&w, *x, *y, g.height + 300.0) else {
            skipped += 1;
            continue;
        };
        for yaw in [0.0f32, 90.0, 180.0, 270.0, 45.0, 225.0] {
            for slot in [1u8, 2, 3] {
                let f = frames(yaw, slot, 1.5);
                let (sheet, ran) = by_zone(&w, &content, at, &f);
                let mut m = Mover::spawn(at, yaw, &sheet);
                let mut sink = Vec::new();
                let mut predicted = vec![m];
                for (k, fr) in f.iter().enumerate() {
                    let fixed = FixtureWorld {
                        base: &w,
                        solids: &[],
                    };
                    let client = Composite {
                        world: &fixed,
                        solids: &[],
                        own: Some(m.aabb()),
                        wards: &[],
                    };
                    step_mover(&client, &sheet, &mut m, fr, k as u32 + 1, RATE.dt(), Company::NONE, &mut sink);
                    predicted.push(m);
                }
                for (tick, _, zm) in &ran {
                    let p = predicted[*tick as usize];
                    assert_eq!(
                        (zm.mv.origin.to_array(), zm.mv.velocity.to_array(), zm.mv.on_ground),
                        (p.mv.origin.to_array(), p.mv.velocity.to_array(), p.mv.on_ground),
                        "{name}, yaw {yaw}, slot {slot}, frame {tick}"
                    );
                    compared += 1;
                }
                runs += 1;
            }
        }
    }
    println!(
        "{} places ({skipped} with no ground to stand on), {runs} runs, {compared} frames: the zone and the prediction the same to the bit",
        places.len()
    );
}

/// 3. A held move at each piece, now and as a map: from 200 units outside each side toward
/// its middle, 2 s with forward held.
#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_a_held_move_at_the_pieces() {
    let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND");
    let w: LandWorld = LandDir::open(Path::new(&dir)).unwrap().world().unwrap();
    let map = AsMap(&w);
    let content = pack(RATE);
    println!("| piece, from | move | now: along (u) | rose (u) | end z | air frames | as a map: along | rose | end z | air frames |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for p in w.pieces() {
        let (lo, hi) = p.bounds();
        let (cx, cy) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
        println!(
            "piece {}: {:.0},{:.0},{:.0} to {:.0},{:.0},{:.0}",
            p.name, lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
        );
        for (side, x, y, yaw) in [
            ("west", lo[0] - 200.0, cy, 0.0f32),
            ("east", hi[0] + 200.0, cy, 180.0),
            ("south", cx, lo[1] - 200.0, 90.0),
            ("north", cx, hi[1] + 200.0, 270.0),
        ] {
            let Some(g) = w.ground_at(x, y) else { continue };
            let Some(at) = start(&w, x, y, g.height + 300.0) else {
                println!("| {} {side} | no ground to stand on |", p.name);
                continue;
            };
            for (name, slot) in [("walk", 0u8), ("Dash", 1), ("Charge", 2)] {
                let f = frames(yaw, slot, 2.0);
                let mut row = format!("| {} {side} | {name} |", p.name);
                for world in [&w as &dyn CollisionWorld, &map] {
                    let (_, ran) = by_zone(world, &content, at, &f);
                    let from = ran[SETTLE - 1].2.mv.origin;
                    let end = ran.last().unwrap().2.mv.origin;
                    let (s, c) = yaw.to_radians().sin_cos();
                    let along = (end - from).truncate().dot(glam::Vec2::new(c, s));
                    let top = ran[SETTLE..]
                        .iter()
                        .map(|r| r.2.mv.origin.z - from.z)
                        .fold(f32::MIN, f32::max);
                    let air = ran[SETTLE..].iter().filter(|r| !r.2.mv.on_ground).count();
                    row += &format!(" {along:.0} | {top:.0} | {:.0} | {air} |", end.z - from.z);
                }
                println!("{row}");
            }
        }
    }
}
