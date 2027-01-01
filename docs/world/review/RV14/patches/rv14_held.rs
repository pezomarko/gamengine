//! RV14 (review, 2026-12-27): probes of the held move on a land (package K18, `867f02f8`).
//! A file of the reviewer's, copied into `crates/gm-land/tests/` for one command and taken
//! out by the same command. It prints and judges nothing.
//!
//! "now": the land as the zone has it. "as a map": the same ground through a wrapper that
//! does not answer `slide_steps_off`, so the mover takes the old path on it (the old path
//! but for the slide's step off a face, WORLD.md 4): the comparison of before and after on
//! the same ground in one build.

use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::sim::test_content::{pack, phase2_build};
use gm_core::sim::{Company, Input, Mover, Zone, buttons, step_mover};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull, Trace};
use gm_land::{Ground, LandDir, LandWorld, Tile};

const RATE: TickRate = TickRate::COMBAT;
const DASH: u8 = 1;
const CHARGE: u8 = 2;
const LEAP: u8 = 3;
const SETTLE: usize = 8;

/// The same ground, answering as a map does.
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

fn held(slot: u8) -> usize {
    match slot {
        CHARGE => 26,
        DASH => 10,
        _ => 0,
    }
}

/// Settle, press `slot` with forward, forward for `secs`.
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

#[derive(Clone, Copy, Debug)]
struct Went {
    from: Vec3,
    end: Vec3,
    /// Highest over the start, lowest under it.
    top: f32,
    /// Frames off the ground while the move held, and in all after the press.
    air_held: u32,
    air: u32,
    /// Horizontal speed at the end.
    speed: f32,
    /// The frame (after the press) the body first stood on the ground again after the move.
    landed: Option<usize>,
}

impl Went {
    fn along(&self, yaw: f32) -> f32 {
        let (s, c) = yaw.to_radians().sin_cos();
        (self.end - self.from).truncate().dot(glam::Vec2::new(c, s))
    }
}

fn run(
    world: &dyn CollisionWorld,
    content: &ContentPack,
    at: Vec3,
    slot: u8,
    frames: &[Input],
) -> Went {
    let mut zone = Zone::new(RATE, 7, Vec::new(), content.clone());
    let id = zone.add_player_at(build(content), 0, at, frames[0].yaw);
    let (mut from, mut top, mut air_held, mut air) = (at, f32::MIN, 0, 0);
    let mut landed = None;
    for (k, f) in frames.iter().enumerate() {
        let p = zone.player(id).unwrap();
        let t = p.last_input_tick + p.queued_frames() as u32 + 1;
        zone.queue_input(id, t, *f, 0);
        zone.step(world);
        let m = &zone.player(id).unwrap().mover.mv;
        if k + 1 == SETTLE {
            from = m.origin;
        } else if k >= SETTLE {
            top = top.max(m.origin.z - from.z);
            let after = k - SETTLE;
            air_held += u32::from(after >= 1 && after <= held(slot) && !m.on_ground);
            air += u32::from(!m.on_ground);
            if after > held(slot) && m.on_ground && landed.is_none() {
                landed = Some(after);
            }
        }
    }
    let m = &zone.player(id).unwrap().mover.mv;
    Went {
        from,
        end: m.origin,
        top,
        air_held,
        air,
        speed: m.velocity.truncate().length(),
        landed,
    }
}

fn row(what: &str, w: &dyn CollisionWorld, content: &ContentPack, at: Vec3, yaw: f32, secs: f32) {
    let map = AsMap(w);
    for (name, slot) in [("walk", 0u8), ("Dash", DASH), ("Charge", CHARGE), ("Leap", LEAP)] {
        let f = frames(yaw, slot, secs);
        let now = run(w, content, at, slot, &f);
        let was = run(&map, content, at, slot, &f);
        println!(
            "| {what} | {name} | {:.0} | {:.0} | {} / {} | {:?} | {:.0} | {:.0} | {} / {} | {:?} |",
            now.along(yaw),
            now.end.z - now.from.z,
            now.air_held,
            now.air,
            now.landed,
            was.along(yaw),
            was.end.z - was.from.z,
            was.air_held,
            was.air,
            was.landed,
        );
    }
}

const HEAD: &str = "| ground | move | now: along (u) | end z | air frames held / all | landed at frame | as a map: along | end z | air held / all | landed |\n|---|---|---|---|---|---|---|---|---|---|";

/// Down a slope, into a ditch, over a crest, up rough ground: where a held move ends, now
/// and as a map (the old path), 2 s with forward held.
#[test]
fn rv14_shapes() {
    let content = pack(RATE);
    println!("{HEAD}");
    for deg in [10.0f32, 20.0, 30.0, 40.0] {
        let t = tan(deg);
        let w = land(move |x| if x <= 0.0 { 0.0 } else { -t * x });
        let at = start(&w, -80.0, 0.0, 400.0).unwrap();
        row(&format!("down {deg} deg"), &w, &content, at, 0.0, 2.0);
    }
    // A ditch one cell (32 u) each side, `deep` units deep, 200 units ahead.
    for deep in [24.0f64, 40.0, 64.0] {
        let w = land(move |x| if (224.0..=288.0).contains(&x) { -deep * (1.0 - ((x - 256.0).abs() / 32.0)) } else { 0.0 });
        let at = start(&w, -80.0, 0.0, 400.0).unwrap();
        row(&format!("a ditch {deep} deep, 64 wide"), &w, &content, at, 0.0, 2.0);
    }
    // A brook: banks one cell wide down `deep`, a bed 96 wide.
    for deep in [24.0f64, 40.0, 64.0] {
        let w = land(move |x| {
            if x <= 192.0 || x >= 352.0 {
                0.0
            } else if x < 224.0 {
                -deep * (x - 192.0) / 32.0
            } else if x > 320.0 {
                -deep * (352.0 - x) / 32.0
            } else {
                -deep
            }
        });
        let at = start(&w, -80.0, 0.0, 400.0).unwrap();
        row(&format!("a brook {deep} deep, bed 96"), &w, &content, at, 0.0, 2.0);
    }
    // A bank up: one cell wide, `high` units.
    for high in [16.0f64, 24.0, 40.0] {
        let w = land(move |x| (high * (x - 192.0) / 32.0).clamp(0.0, high));
        let at = start(&w, -80.0, 0.0, 400.0).unwrap();
        row(&format!("a bank up {high}"), &w, &content, at, 0.0, 2.0);
    }
    // A crest: up 30 degrees for 320 units, then down 30.
    {
        let t = tan(30.0);
        let w = land(move |x| if x <= 0.0 { 0.0 } else if x <= 320.0 { t * x } else { t * (640.0 - x) });
        let at = start(&w, -80.0, 0.0, 800.0).unwrap();
        row("a crest 30/30 deg, 185 high", &w, &content, at, 0.0, 2.0);
    }
    // Rough ground rising: cells of 20 and 52 degrees in turn.
    {
        let (a, b) = (tan(20.0) * 32.0, tan(52.0) * 32.0);
        let w = land(move |x| {
            if x <= 0.0 {
                return 0.0;
            }
            let (cell, rest) = ((x / 32.0).floor() as i64, x.rem_euclid(32.0));
            let (pairs, odd) = (cell / 2, cell % 2 == 1);
            let base = pairs as f64 * (a + b) + if odd { a } else { 0.0 };
            base + rest / 32.0 * if odd { b } else { a }
        });
        let at = start(&w, -80.0, 0.0, 3000.0).unwrap();
        row("rough: 20 and 52 deg cells in turn", &w, &content, at, 0.0, 2.0);
    }
}

/// A blow's knock on a slope: a body standing on a 30 degree slope takes `knock` u/s across
/// the ground (up the slope, down it), nothing pressed: how far it goes, how high, frames in
/// the air; on the land and as a map.
#[test]
fn rv14_knock_on_a_slope() {
    let content = pack(RATE);
    let sheet = Sheet::new(build(&content), &content, 0);
    println!("| slope | knock (u/s) | now: along | top | air frames | as a map: along | top | air frames |\n|---|---|---|---|---|---|---|---|");
    for deg in [0.0f32, 15.0, 30.0, 45.0] {
        let t = tan(deg);
        let w = land(move |x| if x <= 0.0 { 0.0 } else { t * x });
        let map = AsMap(&w);
        for knock in [320.0f32, 500.0, 640.0, -500.0] {
            let mut out = Vec::new();
            for world in [&w as &dyn CollisionWorld, &map] {
                let at = start(world, 1200.0, 0.0, 3000.0).unwrap();
                let mut m = Mover::spawn(at, 0.0, &sheet);
                let mut sink = Vec::new();
                let idle = input(0.0, 0.0, 0, false);
                for k in 0..SETTLE {
                    step_mover(world, &sheet, &mut m, &idle, k as u32 + 1, RATE.dt(), Company::NONE, &mut sink);
                }
                let from = m.mv.origin;
                m.mv.velocity += Vec3::new(knock, 0.0, 0.0);
                let (mut top, mut air) = (0.0f32, 0);
                for k in 0..96 {
                    step_mover(world, &sheet, &mut m, &idle, (SETTLE + k) as u32 + 1, RATE.dt(), Company::NONE, &mut sink);
                    top = top.max(m.mv.origin.z - from.z);
                    air += u32::from(!m.mv.on_ground);
                }
                out.push((m.mv.origin.x - from.x, top, air));
            }
            println!(
                "| {deg} | {knock} | {:.0} | {:.0} | {} | {:.0} | {:.0} | {} |",
                out[0].0, out[0].1, out[0].2, out[1].0, out[1].1, out[1].2
            );
        }
    }
}

/// The valley's real ground (`GM_TEST_LAND`): from a grid of places, four ways each, a
/// walker, a Dash and a Charge with forward held for 2 s: how often the held move ends
/// behind the walker, now and as a map.
#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_real_ground() {
    let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND");
    let w = LandDir::open(Path::new(&dir)).unwrap().world().unwrap();
    let map = AsMap(&w);
    let content = pack(RATE);
    let zi = w.zones().iter().position(|z| z.key == "monastery_valley").unwrap();
    let o = &w.zones()[zi].outline;
    let (x0, x1) = (o.iter().map(|p| p[0]).min().unwrap(), o.iter().map(|p| p[0]).max().unwrap());
    let (y0, y1) = (o.iter().map(|p| p[1]).min().unwrap(), o.iter().map(|p| p[1]).max().unwrap());
    let step: i32 = std::env::var("RV14_STEP").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let (mut places, mut ways) = (0, 0);
    // [dash, charge] x [now, as a map]: behind the walker by more than 60 u; and by more
    // than half the walker's way.
    let mut behind = [[0u32; 2]; 2];
    let mut far_behind = [[0u32; 2]; 2];
    let mut higher = [[0u32; 2]; 2];
    let mut worst: Vec<(f32, String)> = Vec::new();
    let mut y = y0 + step / 2;
    while y < y1 {
        let mut x = x0 + step / 2;
        while x < x1 {
            let (fx, fy) = (x as f32, y as f32);
            x += step;
            let inside = w.zone_at(fx, fy).is_some_and(|z| z.zone == zi && z.distance > 400.0);
            let Some(g) = w.ground_at(fx, fy) else { continue };
            if !inside || w.water_at(fx, fy).is_some_and(|wa| wa.level > g.height) {
                continue;
            }
            let Some(at) = start(&w, fx, fy, g.height + 150.0) else { continue };
            places += 1;
            for yaw in [0.0f32, 90.0, 180.0, 270.0] {
                let walk = run(&w, &content, at, 0, &frames(yaw, 0, 2.0));
                if walk.along(yaw) < 300.0 {
                    continue;
                }
                ways += 1;
                for (si, slot) in [DASH, CHARGE].into_iter().enumerate() {
                    let f = frames(yaw, slot, 2.0);
                    for (wi, world) in [&w as &dyn CollisionWorld, &map].into_iter().enumerate() {
                        let went = run(world, &content, at, slot, &f);
                        let lost = walk.along(yaw) - went.along(yaw);
                        behind[si][wi] += u32::from(lost > 60.0);
                        far_behind[si][wi] += u32::from(lost > walk.along(yaw) * 0.5);
                        higher[si][wi] += u32::from(went.top > walk.top + 100.0);
                        if wi == 0 && lost > 60.0 {
                            worst.push((
                                lost,
                                format!(
                                    "{} from {:.0},{:.0},{:.0} yaw {yaw}: walker {:.0} u, the move {:.0} u (end {:.0},{:.0},{:.0}, speed {:.0}, air {} frames)",
                                    if slot == DASH { "Dash" } else { "Charge" },
                                    at.x, at.y, at.z,
                                    walk.along(yaw), went.along(yaw),
                                    went.end.x, went.end.y, went.end.z, went.speed, went.air
                                ),
                            ));
                        }
                    }
                }
            }
        }
        y += step;
    }
    println!("{places} places on the valley's ground (grid {step} u), {ways} ways a walker makes 300 u in 2 s");
    for (si, name) in ["Dash", "Charge"].into_iter().enumerate() {
        println!(
            "{name}: behind the walker by 60 u: now {} / as a map {}; by half the walker's way: now {} / as a map {}; 100 u higher than the walker: now {} / as a map {}",
            behind[si][0], behind[si][1], far_behind[si][0], far_behind[si][1], higher[si][0], higher[si][1]
        );
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (lost, line) in worst.iter().take(14) {
        println!("  behind by {lost:.0}: {line}");
    }
}
