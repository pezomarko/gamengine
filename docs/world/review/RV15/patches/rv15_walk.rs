//! RV15 (review, 2026-12-27): probes of "on a land no face steeper than a floor is climbed"
//! (95a52a18, package K19 item 0). A file of the reviewer's, copied into
//! `crates/gm-land/tests/` for one command and taken out by the same command. It prints; it
//! judges nothing.
//!
//! "as a map": the same ground through a wrapper that does not answer `slide_steps_off`, so
//! the mover takes the old path on it (the old path but for the slide's step off a face).

use std::collections::HashSet;
use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::sim::test_content::{pack, phase2_build};
use gm_core::sim::{Company, Input, Mover, buttons, step_mover};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull, Trace};
use gm_land::{Ground, LandDir, LandWorld, Tile};

const RATE: TickRate = TickRate::COMBAT;

struct AsMap<'a>(&'a dyn CollisionWorld);

impl CollisionWorld for AsMap<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        self.0.trace(hull, start, end)
    }
}

fn land(spacing: u32, h: impl Fn(f64, f64) -> f64 + Copy) -> LandWorld {
    let q = move |x: i64, y: i64| {
        (4.0 * h(x as f64, y as f64).clamp(-8000.0, 8000.0)).round() as i32
    };
    let tiles = (-1..=0)
        .flat_map(|x| (-1..=0).map(move |y| [x, y]))
        .map(|at| Tile::from_fn(at, 4096, spacing, q).unwrap())
        .collect();
    LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
}

fn tan(deg: f32) -> f64 {
    f64::from(deg.to_radians().tan())
}

fn build(content: &ContentPack) -> Build {
    Build {
        actives: ["dash", "charge", "leap"]
            .map(|k| content.find(k).unwrap())
            .to_vec(),
        ..phase2_build(content)
    }
}

fn sheet(content: &ContentPack, speed: Option<f32>) -> Sheet {
    let mut s = Sheet::new(build(content), content, 0);
    if let Some(v) = speed {
        s.derived.max_speed = v;
    }
    s
}

fn input(yaw: f32, forward: f32, side: f32, jump: bool) -> Input {
    Input {
        buttons: if jump { buttons::JUMP } else { 0 },
        yaw,
        pitch: 0.0,
        forward,
        side,
        ability: 0,
        held: 0,
        target: 0,
        use_slot: 0,
    }
}

struct Body<'a> {
    world: &'a dyn CollisionWorld,
    sheet: &'a Sheet,
    m: Mover,
    tick: u32,
}

impl<'a> Body<'a> {
    fn new(world: &'a dyn CollisionWorld, sheet: &'a Sheet, at: Vec3, yaw: f32) -> Self {
        Body {
            world,
            sheet,
            m: Mover::spawn(at, yaw, sheet),
            tick: 0,
        }
    }
    fn step(&mut self, f: Input) {
        self.tick += 1;
        let mut sink = Vec::new();
        step_mover(
            self.world,
            self.sheet,
            &mut self.m,
            &f,
            self.tick,
            RATE.dt(),
            Company::NONE,
            &mut sink,
        );
    }
    fn at(&self) -> Vec3 {
        self.m.mv.origin
    }
    fn vel(&self) -> Vec3 {
        self.m.mv.velocity
    }
    fn grounded(&self) -> bool {
        self.m.mv.on_ground
    }
}

fn start(world: &dyn CollisionWorld, x: f32, y: f32, top: f32) -> Option<Vec3> {
    let high = Vec3::new(x, y, top);
    let down = world.trace(Hull::Player, high, high - Vec3::Z * 8000.0);
    (!down.start_solid && !down.all_solid && down.fraction < 1.0)
        .then_some(down.end + Vec3::Z * 0.03125)
}

fn worlds<'a>(w: &'a LandWorld, map: &'a AsMap<'a>) -> [(&'static str, &'a dyn CollisionWorld); 2] {
    [("now", w as &dyn CollisionWorld), ("as a map", map)]
}

/// 1. A body in the air against a face: does it slide down, hang, or go along it.
#[test]
fn rv15_1_a_body_in_the_air_against_a_face() {
    let content = pack(RATE);
    let sh = sheet(&content, None);
    println!("run speed {}", sh.derived.max_speed);
    for deg in [50.0f32, 56.0, 60.0, 67.0, 70.0] {
        let t = tan(deg);
        let w = land(128, move |x, _| if x <= 0.0 { 0.0 } else { t * x });
        let map = AsMap(&w);
        for (wname, world) in worlds(&w, &map) {
            for (what, yaw, fwd, side) in [
                ("nothing pressed", 0.0f32, 0.0f32, 0.0f32),
                ("forward into it", 0.0, 1.0, 0.0),
                ("forward at 60 deg to it", 60.0, 1.0, 0.0),
                ("forward at 80 deg to it", 80.0, 1.0, 0.0),
                ("facing along it, strafing into it", 90.0, 0.0, 1.0),
            ] {
                // Dropped from 150 over the face at x = 600.
                let at = Vec3::new(600.0, 0.0, 600.0 * t as f32 + 24.0 + 150.0);
                let mut b = Body::new(world, &sh, at, yaw);
                b.m.mv.on_ground = false;
                let mut line = String::new();
                for k in 1..=384 {
                    b.step(input(yaw, fwd, side, false));
                    if [32, 64, 128, 256, 384].contains(&k) {
                        let p = b.at();
                        line += &format!(
                            " | {:.1}s x {:.0} y {:.0} over foot {:.0} v {:.0},{:.0},{:.0}{}",
                            k as f32 / 64.0,
                            p.x,
                            p.y,
                            p.z - 24.0,
                            b.vel().x,
                            b.vel().y,
                            b.vel().z,
                            if b.grounded() { " G" } else { "" }
                        );
                    }
                }
                println!("{deg} deg, {wname}, {what}:{line}");
            }
        }
    }
}

/// 2. A walker at the foot of a face: a jump into it with forward held, then let go, then
/// along it.
#[test]
fn rv15_2_a_jump_into_a_face_then_along_it() {
    let content = pack(RATE);
    let sh = sheet(&content, None);
    for deg in [50.0f32, 60.0] {
        let t = tan(deg);
        let w = land(128, move |x, _| if x <= 0.0 { 0.0 } else { t * x });
        let map = AsMap(&w);
        for (wname, world) in worlds(&w, &map) {
            let at = start(world, -80.0, 0.0, 400.0).unwrap();
            let mut b = Body::new(world, &sh, at, 0.0);
            for _ in 0..8 {
                b.step(input(0.0, 0.0, 0.0, false));
            }
            let z0 = b.at().z;
            let mut line = String::new();
            // 3 s forward with a jump at frame 30 and every 40 after.
            for k in 0..192 {
                b.step(input(0.0, 1.0, 0.0, k >= 30 && (k - 30) % 40 == 0));
                if k % 32 == 31 {
                    line += &format!(" {:.1}{}", b.at().z - z0, if b.grounded() { "G" } else { "" });
                }
            }
            line += " | let go:";
            for k in 0..96 {
                b.step(input(0.0, 0.0, 0.0, false));
                if k % 32 == 31 {
                    line += &format!(" {:.1}{}", b.at().z - z0, if b.grounded() { "G" } else { "" });
                }
            }
            // Jump, then turned 75 degrees: along the face.
            line += " | jump, then forward at 75 deg to it:";
            let y0 = b.at().y;
            for k in 0..256 {
                let yaw = if k < 20 { 0.0 } else { 75.0 };
                b.step(input(yaw, 1.0, 0.0, k == 0));
                if k % 64 == 63 {
                    line += &format!(
                        " (y {:.0}, up {:.1}{})",
                        b.at().y - y0,
                        b.at().z - z0,
                        if b.grounded() { "G" } else { "" }
                    );
                }
            }
            println!("{deg} deg, {wname}: rise by half seconds:{line}");
        }
    }
}

/// 3. A pit and a gully between faces steeper than a floor: can a body get out.
#[test]
fn rv15_3_a_pit_and_a_gully() {
    let content = pack(RATE);
    let sh = sheet(&content, None);
    for deg in [50.0f32, 56.0, 62.0] {
        let t = tan(deg);
        let rim = 384.0 * t;
        let shapes: [(&str, LandWorld, [f32; 2]); 3] = [
            (
                "a pit (four faces to a point)",
                land(128, move |x, y| (t * x.abs().max(y.abs())).min(rim)),
                [40.0, 25.0],
            ),
            (
                "a gully, its bed level",
                land(128, move |x, _| (t * x.abs()).min(rim)),
                [40.0, 0.0],
            ),
            (
                "a gully, its bed falling 10 deg north to a floor",
                land(128, move |x, y| (t * x.abs()).min(rim) - 0.176 * y.min(1024.0)),
                [40.0, 0.0],
            ),
        ];
        for (what, w, at) in &shapes {
            let map = AsMap(w);
            for (wname, world) in worlds(w, &map) {
                let from = start(world, at[0], at[1], 4000.0).unwrap();
                let mut b = Body::new(world, &sh, from, 0.0);
                for _ in 0..256 {
                    b.step(input(0.0, 0.0, 0.0, false));
                }
                let rest = b.at();
                let rest_g = b.grounded();
                let mut line = format!(
                    "rests at {:.0},{:.0},{:.0}{} v {:.0}",
                    rest.x,
                    rest.y,
                    rest.z,
                    if rest_g { " on ground" } else { " in the air" },
                    b.vel().length()
                );
                let mut best = (0.0f32, 0.0f32, 0.0f32, false);
                for yaw in [0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                    for jump_every in [0usize, 20] {
                        let mut c = Body::new(world, &sh, rest, yaw);
                        c.m = b.m;
                        let (mut top, mut far, mut ground) = (0.0f32, 0.0f32, false);
                        for k in 0..640 {
                            c.step(input(yaw, 1.0, 0.0, jump_every > 0 && k % jump_every == 0));
                            top = top.max(c.at().z - rest.z);
                            far = far.max((c.at() - rest).truncate().length());
                            ground |= c.grounded();
                        }
                        if top > best.0 {
                            best = (top, far, yaw, ground);
                        }
                        if yaw == 90.0 && jump_every == 0 {
                            line += &format!(
                                "; north for 10 s: {:.0} u along, up {:.0}",
                                c.at().y - rest.y,
                                c.at().z - rest.z
                            );
                        }
                    }
                }
                line += &format!(
                    "; the best of 16 ways in 10 s: up {:.0}, {:.0} u away (yaw {}){}",
                    best.0,
                    best.1,
                    best.2,
                    if best.3 { ", stood on ground" } else { ", never on ground" }
                );
                println!("{deg} deg, {what}, {wname}: {line}");
            }
        }
    }
}

/// 6. A runner faster than LIFT_SPEED (main's speed: up to 379.5, 474 hasted).
#[test]
fn rv15_6_a_runner_over_the_lift_speed() {
    let content = pack(RATE);
    for speed in [330.0f32, 350.0, 379.5, 474.0] {
        let sh = sheet(&content, Some(speed));
        // (a) straight into a face, (b) along it at a small angle, (c) a jump up 37 degrees,
        // (d) over a crest.
        for deg in [50.0f32, 60.0] {
            let t = tan(deg);
            let w = land(128, move |x, _| if x <= 0.0 { 0.0 } else { t * x });
            let map = AsMap(&w);
            for (wname, world) in worlds(&w, &map) {
                let mut line = String::new();
                {
                    let at = start(world, -700.0, 0.0, 400.0).unwrap();
                    let mut b = Body::new(world, &sh, at, 0.0);
                    let (z0, mut top) = (at.z, 0.0f32);
                    for _ in 0..320 {
                        b.step(input(0.0, 1.0, 0.0, false));
                        top = top.max(b.at().z - z0);
                    }
                    line += &format!("straight in, 5 s: top {:.1}, ends {:.1}", top, b.at().z - z0);
                }
                for off in [3.0f32, 8.0, 15.0, 30.0] {
                    let at = start(world, -30.0, -3000.0, 400.0).unwrap();
                    let mut b = Body::new(world, &sh, at, 90.0);
                    let (z0, mut top, mut fast) = (at.z, 0.0f32, 0);
                    for k in 0..640 {
                        let yaw = if k < 96 { 90.0 } else { 90.0 - off };
                        b.step(input(yaw, 1.0, 0.0, false));
                        top = top.max(b.at().z - z0);
                        fast += u32::from(k >= 96 && b.vel().truncate().length() > 360.0);
                    }
                    line += &format!(
                        "; along it {off} deg in, 8.5 s: top {:.1}, ends {:.1} at y {:.0} ({} frames over 360)",
                        top,
                        b.at().z - z0,
                        b.at().y,
                        fast
                    );
                }
                println!("speed {speed}, {deg} deg, {wname}: {line}");
            }
        }
        for deg in [20.0f32, 30.0, 37.0, 44.0] {
            let t = tan(deg);
            let w = land(128, move |x, _| if x <= 0.0 { 0.0 } else { t * x });
            let map = AsMap(&w);
            let mut line = String::new();
            for (wname, world) in worlds(&w, &map) {
                let at = start(world, -400.0, 0.0, 4000.0).unwrap();
                let mut b = Body::new(world, &sh, at, 0.0);
                let (mut top_over, mut air) = (0.0f32, 0);
                // Run up it; a jump at frame 110 (on the slope).
                for k in 0..200 {
                    b.step(input(0.0, 1.0, 0.0, k == 110));
                    let ground = (b.at().x.max(0.0)) * t as f32 + 24.0;
                    top_over = top_over.max(b.at().z - ground);
                    air += u32::from(!b.grounded());
                }
                line += &format!(
                    " {wname}: highest over the slope {:.1}, {} frames in the air, ends x {:.0};",
                    top_over,
                    air,
                    b.at().x
                );
            }
            println!("speed {speed}, a run up {deg} deg with a jump:{line}");
        }
        for (up, down) in [(30.0f32, 30.0f32), (40.0, 10.0), (44.0, 44.0)] {
            let (tu, td) = (tan(up), tan(down));
            let w = land(32, move |x, _| {
                if x <= 0.0 {
                    tu * (x + 384.0).max(0.0)
                } else {
                    tu * 384.0 - td * x
                }
            });
            let map = AsMap(&w);
            let mut line = String::new();
            for (wname, world) in worlds(&w, &map) {
                let at = start(world, -900.0, 0.0, 4000.0).unwrap();
                let mut b = Body::new(world, &sh, at, 0.0);
                let (mut top_over, mut air) = (0.0f32, 0);
                for _ in 0..260 {
                    b.step(input(0.0, 1.0, 0.0, false));
                    let x = f64::from(b.at().x);
                    let g = if x <= 0.0 { tu * (x + 384.0).max(0.0) } else { tu * 384.0 - td * x };
                    top_over = top_over.max(b.at().z - 24.0 - g as f32);
                    air += u32::from(!b.grounded());
                }
                line += &format!(
                    " {wname}: highest over the ground {:.1}, {} frames in the air;",
                    top_over, air
                );
            }
            println!("speed {speed}, over a crest up {up} down {down}:{line}");
        }
    }
}

/// Frames between what the zone last said and the frame the client predicts.
const LAG: usize = 6;

/// How far an old client's prediction (the old path) is from the new zone's body: frames
/// over 4 u, the farthest.
fn old_client(
    w: &dyn CollisionWorld,
    sh: &Sheet,
    at: Vec3,
    frames: &[Input],
) -> (u32, f32, f32) {
    let old = AsMap(w);
    let mut b = Body::new(w, sh, at, frames[0].yaw);
    let mut ran = vec![b.m];
    for f in frames {
        b.step(*f);
        ran.push(b.m);
    }
    let (mut over4, mut far, mut up) = (0, 0.0f32, 0.0f32);
    for k in LAG..ran.len() {
        let mut m = ran[k - LAG];
        let mut sink = Vec::new();
        for t in k - LAG + 1..=k {
            step_mover(&old, sh, &mut m, &frames[t - 1], t as u32, RATE.dt(), Company::NONE, &mut sink);
        }
        let d = m.mv.origin - ran[k].mv.origin;
        over4 += u32::from(d.length() > 4.0);
        if d.length() > far {
            far = d.length();
            up = d.z;
        }
    }
    (over4, far, up)
}

/// 7. An old client against a new zone, a walker.
#[test]
fn rv15_7_an_old_client_walks() {
    let content = pack(RATE);
    let sh = sheet(&content, None);
    for deg in [0.0f32, 20.0, 30.0, 40.0, 45.0, 50.0, 60.0] {
        let t = tan(deg);
        let w = land(128, move |x, _| if x <= 0.0 { 0.0 } else { t * x });
        let at = start(&w, -80.0, 0.0, 4000.0).unwrap();
        for (what, yaw, jump_every) in [("walk", 0.0f32, 0usize), ("walk at 40 deg", 40.0, 0), ("walk and jump", 0.0, 40)] {
            let mut f = vec![input(yaw, 0.0, 0.0, false); 8];
            for k in 0..192 {
                f.push(input(yaw, 1.0, 0.0, jump_every > 0 && k % jump_every == 20));
            }
            let (over4, far, up) = old_client(&w, &sh, at, &f);
            println!("{deg} deg, {what}, 3 s: {over4} frames over 4 u, the farthest {far:.1} ({up:.1} of it up)");
        }
    }
}

// ---- the real land -------------------------------------------------------------------

fn real() -> LandWorld {
    let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND");
    LandDir::open(Path::new(&dir)).unwrap().world().unwrap()
}

fn env_i(name: &str, default: i32) -> i32 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// The valley's places on a grid: inside its zone, not under water.
fn places(w: &LandWorld, step: i32) -> Vec<[f32; 3]> {
    let zi = w.zones().iter().position(|z| z.key == "monastery_valley").unwrap();
    let o = &w.zones()[zi].outline;
    let (x0, x1) = (o.iter().map(|p| p[0]).min().unwrap(), o.iter().map(|p| p[0]).max().unwrap());
    let (y0, y1) = (o.iter().map(|p| p[1]).min().unwrap(), o.iter().map(|p| p[1]).max().unwrap());
    let mut out = Vec::new();
    let mut y = y0 + step / 2;
    while y < y1 {
        let mut x = x0 + step / 2;
        while x < x1 {
            let (fx, fy) = (x as f32, y as f32);
            x += step;
            if !w.zone_at(fx, fy).is_some_and(|z| z.zone == zi) {
                continue;
            }
            let Some(g) = w.ground_at(fx, fy) else { continue };
            if w.water_at(fx, fy).is_some_and(|wa| wa.level > g.height) {
                continue;
            }
            out.push([fx, fy, g.height]);
        }
        y += step;
    }
    out
}

fn settle(world: &dyn CollisionWorld, from: Vec3, reach: f32) -> Option<Vec3> {
    let tr = world.trace(Hull::Player, from, from - Vec3::Z * reach);
    if tr.start_solid || tr.fraction >= 1.0 || tr.plane_normal.z < 0.7 {
        return None;
    }
    Some(tr.end)
}

/// gm-nav's rule for a link from a node to the neighbouring cell (its `step_to`).
fn step_to(world: &dyn CollisionWorld, a: Vec3, d: (i32, i32)) -> Option<Vec3> {
    let lifted = world.trace(Hull::Player, a, a + Vec3::Z * 18.0).end;
    let across = Vec3::new(a.x + 32.0 * d.0 as f32, a.y + 32.0 * d.1 as f32, lifted.z);
    if world.trace(Hull::Player, lifted, across).fraction < 1.0 {
        return None;
    }
    settle(world, across, (lifted.z - a.z) + 18.0 + 256.0)
}

const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// Whether a walker that steers at `b` from `a` comes to stand in `b`'s cell within `frames`.
fn walks_to(world: &dyn CollisionWorld, sh: &Sheet, a: Vec3, b: Vec3, frames: usize) -> (bool, Vec3) {
    let yaw0 = (b.y - a.y).atan2(b.x - a.x).to_degrees();
    let mut body = Body::new(world, sh, a + Vec3::Z * 0.03125, yaw0);
    for _ in 0..4 {
        body.step(input(yaw0, 0.0, 0.0, false));
    }
    for _ in 0..frames {
        let p = body.at();
        let yaw = (b.y - p.y).atan2(b.x - p.x).to_degrees();
        body.step(input(yaw, 1.0, 0.0, false));
        let p = body.at();
        if (p.x - b.x).abs() <= 16.0 && (p.y - b.y).abs() <= 16.0 && (p.z - b.z).abs() <= 24.0 {
            return (true, p);
        }
    }
    (false, body.at())
}

/// 4. Minds and bodies: every link gm-nav's flood makes from a sample of the valley's ground
/// (not a drop), walked by the mover: now and as a map.
#[test]
#[ignore = "RV15: needs a built country in GM_TEST_LAND"]
fn rv15_4_the_links_of_the_nav_walked() {
    let w = real();
    let map = AsMap(&w);
    let content = pack(RATE);
    let sh = sheet(&content, None);
    let step = env_i("RV15_STEP", 600);
    println!(
        "the land's tiles: side {}, spacing {}; {} gates",
        w.ground().side(),
        w.ground().spacing(),
        w.gates().len()
    );
    let (mut nodes, mut links, mut up_links) = (0, 0, 0);
    let (mut fail_now, mut fail_map, mut fail_both) = (0, 0, 0);
    let mut lines = Vec::new();
    for [x, y, h] in places(&w, step) {
        let (cx, cy) = ((x / 32.0).floor() * 32.0 + 16.0, (y / 32.0).floor() * 32.0 + 16.0);
        let Some(a) = settle(&w, Vec3::new(cx, cy, h + 200.0), 600.0) else { continue };
        nodes += 1;
        for d in DIRS {
            let Some(b) = step_to(&w, a, d) else { continue };
            if a.z - b.z > 18.5 {
                continue;
            }
            links += 1;
            up_links += u32::from(b.z > a.z + 2.0);
            let (now, end) = walks_to(&w, &sh, a, b, 96);
            let (old, _) = walks_to(&map, &sh, a, b, 96);
            match (now, old) {
                (false, true) => {
                    fail_now += 1;
                    let mid = (a + b) * 0.5 + Vec3::Z * 40.0;
                    let n = w.trace(Hull::Player, mid, mid - Vec3::Z * 200.0).plane_normal;
                    lines.push(format!(
                        "  from {:.0},{:.0},{:.0} to {:.0},{:.0},{:.0} (up {:.1}): ended {:.0},{:.0},{:.0}; the ground between n ({:.2},{:.2},{:.2})",
                        a.x, a.y, a.z, b.x, b.y, b.z, b.z - a.z, end.x, end.y, end.z, n.x, n.y, n.z
                    ));
                }
                (true, false) => fail_map += 1,
                (false, false) => fail_both += 1,
                _ => {}
            }
        }
    }
    println!(
        "{nodes} nodes (grid {step} u), {links} links that are no drop ({up_links} upward): not walked in 1.5 s now but walked as a map {fail_now}; as a map but not now {fail_map}; by neither {fail_both}"
    );
    for l in lines.iter().take(40) {
        println!("{l}");
    }
}

/// 5. Where a body let down on the valley's ground comes to rest on no floor, and whether it
/// gets away: now and as a map.
#[test]
#[ignore = "RV15: needs a built country in GM_TEST_LAND"]
fn rv15_5_where_a_body_rests_on_no_floor() {
    let w = real();
    let map = AsMap(&w);
    let content = pack(RATE);
    let sh = sheet(&content, None);
    let step = env_i("RV15_STEP", 256);
    let (mut all, mut steep, mut slid_to_floor, mut resting) = (0, 0, 0, 0);
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    let (mut stuck_now, mut stuck_map) = (0, 0);
    let mut lines = Vec::new();
    for [x, y, h] in places(&w, step) {
        all += 1;
        let Some(at) = start(&w, x, y, h + 150.0) else { continue };
        let under = w.trace(Hull::Player, at, at - Vec3::Z * 2.0);
        if under.plane_normal.z >= 0.7 {
            continue;
        }
        steep += 1;
        let mut b = Body::new(&w, &sh, at, 0.0);
        let mut still = 0;
        let mut floor = false;
        for _ in 0..1280 {
            b.step(input(0.0, 0.0, 0.0, false));
            if b.grounded() {
                floor = true;
                break;
            }
            still = if b.vel().length() < 2.0 { still + 1 } else { 0 };
            if still >= 64 {
                break;
            }
        }
        if floor {
            slid_to_floor += 1;
            continue;
        }
        let rest = b.at();
        let key = ((rest.x / 48.0).round() as i32, (rest.y / 48.0).round() as i32);
        if !seen.insert(key) {
            continue;
        }
        resting += 1;
        let mut out = [false; 2];
        let mut best = [0.0f32; 2];
        for (wi, (_, world)) in worlds(&w, &map).into_iter().enumerate() {
            'ways: for yaw in [0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                for jump_every in [0usize, 20] {
                    let mut c = Body::new(world, &sh, rest, yaw);
                    c.m = b.m;
                    for k in 0..384 {
                        c.step(input(yaw, 1.0, 0.0, jump_every > 0 && k % jump_every == 0));
                        best[wi] = best[wi].max((c.at() - rest).length());
                        if c.grounded() {
                            out[wi] = true;
                            break 'ways;
                        }
                    }
                }
            }
        }
        stuck_now += u32::from(!out[0]);
        stuck_map += u32::from(!out[1]);
        if !out[0] {
            lines.push(format!(
                "  let down at {x:.0},{y:.0}: rests in the air at {:.0},{:.0},{:.0} (still {still} frames, v {:.1}); 16 ways of 6 s: never on a floor now (the farthest {:.0} u); as a map {}",
                rest.x,
                rest.y,
                rest.z,
                b.vel().length(),
                best[0],
                if out[1] { "it reaches a floor".to_string() } else { format!("neither ({:.0} u)", best[1]) }
            ));
        }
    }
    println!(
        "{all} places (grid {step} u): {steep} on a face; {slid_to_floor} slid to a floor in 20 s; {resting} places of rest on no floor: no floor reached in 16 ways now {stuck_now}, as a map {stuck_map}"
    );
    for l in lines.iter().take(40) {
        println!("{l}");
    }
}

/// 8. An old client on the valley's real ground: a walker, four ways from each place.
#[test]
#[ignore = "RV15: needs a built country in GM_TEST_LAND"]
fn rv15_8_an_old_client_on_real_ground() {
    let w = real();
    let content = pack(RATE);
    let sh = sheet(&content, None);
    let step = env_i("RV15_STEP", 2000);
    let (mut walks, mut with_any, mut frames_over, mut frames_all, mut far) = (0, 0, 0u64, 0u64, 0.0f32);
    for [x, y, h] in places(&w, step) {
        let Some(at) = start(&w, x, y, h + 150.0) else { continue };
        if w.trace(Hull::Player, at, at - Vec3::Z * 2.0).plane_normal.z < 0.7 {
            continue;
        }
        for yaw in [0.0f32, 90.0, 180.0, 270.0] {
            let mut f = vec![input(yaw, 0.0, 0.0, false); 8];
            for _ in 0..256 {
                f.push(input(yaw, 1.0, 0.0, false));
            }
            let (over4, d, _) = old_client(&w, &sh, at, &f);
            walks += 1;
            with_any += u32::from(over4 > 0);
            frames_over += u64::from(over4);
            frames_all += 264 - LAG as u64;
            far = far.max(d);
        }
    }
    println!(
        "{walks} walks of 4 s from floors of the valley (grid {step} u): {with_any} with a frame over 4 u; {frames_over} of {frames_all} frames; the farthest {far:.1} u"
    );
}
