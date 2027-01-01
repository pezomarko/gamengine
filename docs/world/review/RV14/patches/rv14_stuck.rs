//! RV14 (review, 2026-12-27): the places of the valley's real ground where a held move ended
//! standing still with forward held while a walker went on (`rv14_held.rs`, the real ground).
//! Frame by frame, and whether the body gets away again. A file of the reviewer's, copied
//! into `crates/gm-land/tests/` for one command and taken out by the same command.

use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack};
use gm_core::sim::test_content::{pack, phase2_build};
use gm_core::sim::{Input, Zone, buttons};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull, Trace};
use gm_land::{LandDir, LandWorld};

const RATE: TickRate = TickRate::COMBAT;

struct AsMap<'a>(&'a dyn CollisionWorld);

impl CollisionWorld for AsMap<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        self.0.trace(hull, start, end)
    }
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

struct Body<'a> {
    zone: Zone,
    id: u32,
    world: &'a dyn CollisionWorld,
}

impl<'a> Body<'a> {
    fn new(world: &'a dyn CollisionWorld, content: &ContentPack, at: Vec3, yaw: f32) -> Self {
        let mut zone = Zone::new(RATE, 7, Vec::new(), content.clone());
        let id = zone.add_player_at(build(content), 0, at, yaw);
        Body { zone, id, world }
    }
    fn step(&mut self, f: Input) {
        let p = self.zone.player(self.id).unwrap();
        let t = p.last_input_tick + p.queued_frames() as u32 + 1;
        self.zone.queue_input(self.id, t, f, 0);
        self.zone.step(self.world);
    }
    fn at(&self) -> Vec3 {
        self.zone.player(self.id).unwrap().mover.mv.origin
    }
    fn vel(&self) -> Vec3 {
        self.zone.player(self.id).unwrap().mover.mv.velocity
    }
    fn grounded(&self) -> bool {
        self.zone.player(self.id).unwrap().mover.mv.on_ground
    }
}

fn start(world: &dyn CollisionWorld, x: f32, y: f32, top: f32) -> Vec3 {
    let high = Vec3::new(x, y, top);
    let down = world.trace(Hull::Player, high, high - Vec3::Z * 8000.0);
    assert!(!down.start_solid && down.fraction < 1.0);
    down.end + Vec3::Z * 0.03125
}

/// What is under and around a body: the plane a unit under it, and the planes 2 units off in
/// the four ways (fraction, normal).
fn around(world: &dyn CollisionWorld, p: Vec3) -> String {
    let mut s = String::new();
    for (name, d) in [
        ("down", Vec3::new(0.0, 0.0, -1.0)),
        ("+x", Vec3::new(2.0, 0.0, 0.0)),
        ("-x", Vec3::new(-2.0, 0.0, 0.0)),
        ("+y", Vec3::new(0.0, 2.0, 0.0)),
        ("-y", Vec3::new(0.0, -2.0, 0.0)),
        ("up", Vec3::new(0.0, 0.0, 2.0)),
    ] {
        let t = world.trace(Hull::Player, p, p + d);
        s += &format!(
            " {name}: f {:.2}{} n ({:.2},{:.2},{:.2});",
            t.fraction,
            if t.start_solid { " START SOLID" } else { "" },
            t.plane_normal.x,
            t.plane_normal.y,
            t.plane_normal.z
        );
    }
    s
}

#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_stuck_places() {
    let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND");
    let w: LandWorld = LandDir::open(Path::new(&dir)).unwrap().world().unwrap();
    let map = AsMap(&w);
    let content = pack(RATE);
    for (x, y, z, yaw) in [
        (131700.0f32, 87300.0f32, 8175.0f32, 90.0f32),
        (128700.0, 96300.0, 8721.0, 270.0),
        (101700.0, 123300.0, 9975.0, 270.0),
        (128700.0, 117300.0, 9874.0, 180.0),
    ] {
        let at = start(&w, x, y, z + 150.0);
        println!("\n## from {x},{y} yaw {yaw} (start {:.1},{:.1},{:.1})", at.x, at.y, at.z);
        for (name, slot) in [("walk", 0u8), ("Dash", 1), ("Charge", 2)] {
            for (wname, world) in [("now", &w as &dyn CollisionWorld), ("as a map", &map)] {
                let mut b = Body::new(world, &content, at, yaw);
                for _ in 0..8 {
                    b.step(input(yaw, 0.0, 0, false));
                }
                b.step(input(yaw, 1.0, slot, false));
                // The first frame it stands still with forward held, if any.
                let mut still: Option<(usize, Vec3)> = None;
                let mut trail = String::new();
                for k in 0..192usize {
                    b.step(input(yaw, 1.0, 0, false));
                    let (p, v) = (b.at(), b.vel());
                    if k < 40 && slot != 0 && wname == "now" {
                        trail += &format!(
                            "    {k:3}: {:.1},{:.1},{:.1} v {:.0},{:.0},{:.0} {}\n",
                            p.x, p.y, p.z, v.x, v.y, v.z,
                            if b.grounded() { "ground" } else { "air" }
                        );
                    }
                    if v.length() < 1.0 && k > 30 {
                        still.get_or_insert((k, p));
                    } else {
                        still = None;
                    }
                }
                let end = b.at();
                let (s, c) = yaw.to_radians().sin_cos();
                let along = (end - at).truncate().dot(glam::Vec2::new(c, s));
                println!(
                    "- {name}, {wname}: 3 s forward: along {along:.0} u, end {:.1},{:.1},{:.1}, {}",
                    end.x, end.y, end.z,
                    match still {
                        Some((k, _)) => format!("STILL since frame {k}"),
                        None => "moving".into(),
                    }
                );
                if still.is_none() {
                    continue;
                }
                if wname == "now" {
                    print!("{trail}");
                }
                println!("    there:{}", around(world, end));
                // Does it get away: each way for a second on foot, then with a jump first,
                // each from the place it stood still (a body of its own, set there).
                let mut ways = String::new();
                for turn in [0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                    for jump in [false, true] {
                        let mut c2 = Body::new(world, &content, end, turn);
                        for k in 0..64 {
                            c2.step(input(turn, 1.0, 0, jump && k == 2));
                        }
                        let went = (c2.at() - end).truncate().length();
                        ways += &format!(" {turn:.0}{}: {went:.0} u;", if jump { " jump" } else { "" });
                    }
                }
                println!("    away in a second (yaw: units):{ways}");
            }
        }
    }
}
