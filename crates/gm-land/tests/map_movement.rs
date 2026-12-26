//! gm-core's movement on every committed map, pinned to the bit (docs/WORLD.md 4, "held by
//! rounding"). Land may ask gm-core's movement for something maps do not ask for; whatever
//! it asks, on a map the mover must give the same bits as before, because the arena's
//! balance gates, the bots' walks and the dungeon's tests rest on them.
//!
//! Scripted walks through each map with gm-bsp's world, at 64 and 20 ticks a second:
//! running and strafing into walls and corners at many angles, along faces at a slant (the
//! town's well and posts), jumping, stepping up (the town's sand rings, the room's ramp),
//! falling (off the room's platform), crouching (the town's crawl hole and crates), among
//! other bodies (gm-core's `Composite` and `EntityWorld`), and a long seeded wander from
//! each map's start. Each tick moves the body as `step_mover` does (the posture, then the
//! movement through a reference to the world, half pace crouched), and its position,
//! velocity, ground and hull are hashed (FNV-1a 64).
//!
//! When a pin fails: if the map's bytes changed (each pin holds its map's hash), the map was
//! rebuilt and its pin moves with it, in the same commit. If they did not, the mover's
//! results on a map changed, which is what this test is here to catch.

use std::cell::Cell;
use std::path::Path;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::collide::{Aabb, Composite, EntityWorld};
use gm_core::movement::{MoveInput, MoveVars, player_move};
use gm_core::sim::{Mover, crouch_step};
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};

const RATES: [f32; 2] = [1.0 / 64.0, 1.0 / 20.0];

/// Each committed map: the FNV-1a 64 of its `.bsp`, and of every tick of its walks.
const PINS: [(&str, u64, u64); 6] = [
    // The arena, the dungeon and the town were rebuilt on 2026-12-26 with their music's and
    // their air's keys (the entity lump alone): the maps' pins moved, the walks' did not.
    ("arena", 0xfd70_a7c4_160d_80c9, 0xaf2d_3921_c95d_cc5c),
    ("dungeon", 0x01b5_26f6_00ac_9e7d, 0x3e22_982e_34cb_826f),
    // The walks among bodies were pinned again on 2026-12-25: gm-core's `sweep_bodies` now
    // lets a body go that starts a hair inside another (it was a start in a solid).
    ("test_room", 0xb74c_ed8d_a694_f0c8, 0xaacc_ba4b_e876_2c32),
    ("title", 0x758f_e4d9_137b_bbb5, 0x2f73_eb8c_0b49_9cbd),
    ("town", 0x8196_69e8_31b3_b983, 0x7cde_a3a8_c8f6_c0f0),
    ("vocab", 0x77a2_d979_3242_65bd, 0x4327_b7d8_6de6_cb0b),
];

struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn state(&mut self, m: &Mover) {
        for v in [m.mv.origin, m.mv.velocity] {
            for c in v.to_array() {
                self.bytes(&c.to_bits().to_le_bytes());
            }
        }
        self.bytes(&[
            u8::from(m.mv.on_ground),
            m.mv.hull as u8,
            u8::from(m.crouched),
        ]);
    }
}

/// An input held for a while: the yaw, the movement axes, a jump pressed for one tick every
/// `jump` seconds (0: never), the crouch button held or not.
#[derive(Clone, Copy, Debug)]
struct Leg {
    yaw: f32,
    forward: f32,
    side: f32,
    jump: f32,
    crouch: bool,
    secs: f32,
}

const fn run(yaw: f32, secs: f32) -> Leg {
    Leg {
        yaw,
        forward: 1.0,
        side: 0.0,
        jump: 0.0,
        crouch: false,
        secs,
    }
}

const fn still(secs: f32) -> Leg {
    Leg {
        forward: 0.0,
        ..run(0.0, secs)
    }
}

impl Leg {
    const fn strafe(self, side: f32) -> Leg {
        Leg { side, ..self }
    }

    const fn only_strafe(self, side: f32) -> Leg {
        Leg {
            forward: 0.0,
            side,
            ..self
        }
    }

    const fn back(self) -> Leg {
        Leg {
            forward: -1.0,
            ..self
        }
    }

    const fn jumping(self, every: f32) -> Leg {
        Leg {
            jump: every,
            ..self
        }
    }

    const fn crouched(self) -> Leg {
        Leg {
            crouch: true,
            ..self
        }
    }
}

/// A walk: where the body starts, facing which way, and its legs.
struct Walk {
    name: &'static str,
    from: [f32; 3],
    legs: Vec<Leg>,
}

/// A long wander of `legs` legs, from a seed: every yaw to a tenth of a degree, forward,
/// still or back, strafing or not, a quarter of the legs jumping, a sixth crouched, each
/// a quarter of a second to a second and a half.
fn wander(seed: u64, legs: usize) -> Vec<Leg> {
    let mut s = seed;
    let mut next = move || {
        s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    (0..legs)
        .map(|_| {
            let r = next();
            Leg {
                yaw: (r % 3600) as f32 / 10.0,
                forward: [1.0, 1.0, 1.0, 0.0, -1.0][((r >> 12) % 5) as usize],
                side: [0.0, 0.0, 1.0, -1.0][((r >> 16) % 4) as usize],
                jump: if (r >> 20).is_multiple_of(4) {
                    0.4
                } else {
                    0.0
                },
                crouch: (r >> 24).is_multiple_of(6),
                secs: 0.25 + ((r >> 28) % 6) as f32 * 0.25,
            }
        })
        .collect()
}

/// What the walks did, so that a pin is known to hold something: the sweeps that stopped
/// at once (fraction 0) against a wall along an axis, a wall at a slant, a floor or a
/// ceiling; and the ticks that ended in the air, crouched, or on the ground higher than
/// they began on it by more than a unit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Cover {
    axis_walls: u32,
    slanted_walls: u32,
    floors: u32,
    air: u32,
    crouched: u32,
    rose: u32,
    ticks: u32,
}

impl Cover {
    fn tick(&mut self, before: &Mover, after: &Mover) {
        self.ticks += 1;
        self.air += u32::from(!after.mv.on_ground);
        self.crouched += u32::from(after.crouched);
        self.rose += u32::from(
            before.mv.on_ground
                && after.mv.on_ground
                && after.mv.origin.z > before.mv.origin.z + 1.0,
        );
    }

    fn add(&mut self, o: &Cover) {
        self.axis_walls += o.axis_walls;
        self.slanted_walls += o.slanted_walls;
        self.floors += o.floors;
        self.air += o.air;
        self.crouched += o.crouched;
        self.rose += o.rose;
        self.ticks += o.ticks;
    }
}

/// The map, watched: every sweep forwarded unchanged; those that stop at once counted.
struct Watched<'a> {
    world: &'a dyn CollisionWorld,
    seen: Cell<Cover>,
}

impl CollisionWorld for Watched<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let t = self.world.trace(hull, start, end);
        if t.hit() && t.fraction == 0.0 && !t.start_solid && !t.all_solid {
            let n = t.plane_normal;
            let mut c = self.seen.get();
            if n.z.abs() >= 0.7 {
                c.floors += 1;
            } else if n.x.abs() == 1.0 || n.y.abs() == 1.0 {
                c.axis_walls += 1;
            } else {
                c.slanted_walls += 1;
            }
            self.seen.set(c);
        }
        t
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        self.world.point_contents(hull, point)
    }
}

/// What else a walk's body moves among: nothing but the map, other bodies as the client's
/// prediction holds them (`Composite`), or as the zone does (`EntityWorld`).
#[derive(Clone, Copy)]
enum Among<'a> {
    Map,
    Bodies(&'a [Aabb]),
    Entities(&'a [(u32, Aabb)]),
}

/// Which of those a walk is for.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Map,
    Bodies,
    Entities,
}

/// One frame of a body as `step_mover` moves it: the posture first, then the movement
/// through a reference to the world, at half pace crouched.
fn frame(world: &dyn CollisionWorld, m: &mut Mover, leg: &Leg, k: usize, dt: f32) {
    let every = (leg.jump / dt).round() as usize;
    let jump = every > 0 && k.is_multiple_of(every);
    let jumps = jump && !m.mv.jump_held;
    crouch_step(world, m, leg.crouch, jumps, dt);
    let pace = if m.crouched { 0.5 } else { 1.0 };
    let input = MoveInput {
        yaw: leg.yaw,
        forward: leg.forward * pace,
        side: leg.side * pace,
        jump,
    };
    player_move(&world, &MoveVars::QUAKE, &mut m.mv, &input, dt);
}

/// Walk `walk` through `world` at `dt`, among `among`, hashing every tick into `h`.
fn walk(world: &dyn CollisionWorld, among: Among, w: &Walk, dt: f32, h: &mut Fnv) -> Cover {
    let mut m = Mover::new(Vec3::from(w.from), w.legs.first().map_or(0.0, |l| l.yaw));
    let mut cover = Cover::default();
    for leg in &w.legs {
        for k in 0..(leg.secs / dt).round() as usize {
            let before = m;
            match among {
                Among::Map => frame(world, &mut m, leg, k, dt),
                Among::Bodies(solids) => {
                    let c = Composite {
                        world,
                        solids,
                        own: Some(m.aabb()),
                        wards: &[],
                    };
                    frame(&c, &mut m, leg, k, dt);
                }
                Among::Entities(solids) => {
                    let e = EntityWorld {
                        world,
                        solids,
                        ignore: 0,
                        passes: &[],
                        own: Some(m.aabb()),
                        wards: &[],
                        grid: None,
                    };
                    frame(&e, &mut m, leg, k, dt);
                }
            }
            h.state(&m);
            cover.tick(&before, &m);
        }
    }
    cover
}

fn load(name: &str) -> (Bsp, u64) {
    let path = format!(
        "{}/../../assets/maps/built/{name}.bsp",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).expect("a committed map");
    let mut h = Fnv::new();
    h.bytes(&bytes);
    (Bsp::load(Path::new(&path)).expect("a committed map"), h.0)
}

/// Other bodies standing in the test room, for the walks among them.
fn bodies() -> Vec<Aabb> {
    [
        (0.0, 100.0),
        (-60.0, -20.0),
        (150.0, 150.0),
        (-200.0, -150.0),
    ]
    .map(|(x, y)| Aabb::around(Vec3::new(x, y, 24.03125), Hull::Player))
    .to_vec()
}

/// The walks of a map: a wander from its start, and its own, if it has any.
fn walks(name: &str, bsp: &Bsp) -> Vec<(Walk, Kind)> {
    let start = bsp.player_start().expect("every map has a start").0;
    let seed = name
        .bytes()
        .fold(7u64, |s, b| s.wrapping_mul(31) ^ u64::from(b));
    let mut list = vec![(
        Walk {
            name: "wander",
            from: start.to_array(),
            legs: wander(seed, 48),
        },
        Kind::Map,
    )];
    let own: Vec<Walk> = match name {
        "test_room" => test_room_walks(),
        "town" => town_walks(),
        _ => Vec::new(),
    };
    list.extend(own.into_iter().map(|w| (w, Kind::Map)));
    if name == "test_room" {
        // Among other bodies, as the client's prediction and as the zone hold them.
        for (kind, label) in [
            (Kind::Bodies, "among bodies"),
            (Kind::Entities, "among entities"),
        ] {
            list.push((
                Walk {
                    name: label,
                    from: [-176.0, 96.0, 40.0],
                    legs: wander(seed ^ 0x5bd1_e995, 24),
                },
                kind,
            ));
        }
    }
    list
}

/// The test room (assets/maps/src/test_room.map): walls at x ±256 and y ±192, two pillars,
/// a low wall 40 high, a ramp up to a platform 64 high in its south-east.
fn test_room_walks() -> Vec<Walk> {
    vec![
        Walk {
            // From the start east into the pillar, strafing off it, into the east wall and
            // along it into the north-east corner, and out.
            name: "pillar and corner",
            from: [-176.0, 96.0, 40.0],
            legs: vec![
                still(1.0),
                run(0.0, 2.0),
                run(0.0, 1.0).strafe(1.0),
                run(90.0, 1.5),
                run(45.0, 1.0),
                run(225.0, 1.5),
            ],
        },
        Walk {
            // Into the walls at 10, 20, 45, 60 and 80 degrees from along them.
            name: "walls at angles",
            from: [-200.0, -100.0, 40.0],
            legs: vec![
                still(0.5),
                run(80.0, 1.5),
                run(100.0, 1.5),
                run(170.0, 2.0),
                run(200.0, 1.0),
                run(260.0, 1.5),
                run(340.0, 2.0),
                run(20.0, 1.5),
                run(135.0, 1.0),
                run(150.0, 1.5),
                run(315.0, 1.0),
                run(300.0, 1.5),
            ],
        },
        Walk {
            // Into each corner of the room, and out.
            name: "corners",
            from: [0.0, 100.0, 40.0],
            legs: vec![
                still(0.5),
                run(45.0, 2.5),
                run(225.0, 1.0),
                run(135.0, 2.5),
                run(315.0, 1.0),
                run(225.0, 3.0),
                run(45.0, 1.0),
                run(315.0, 3.0),
                run(135.0, 1.0),
            ],
        },
        Walk {
            // Up the ramp onto the platform, along the east wall, off the platform's edge
            // (a fall of 64), back and up again, strafing.
            name: "ramp and fall",
            from: [-100.0, -128.0, 40.0],
            legs: vec![
                still(0.5),
                run(0.0, 3.0),
                run(90.0, 1.0),
                run(180.0, 2.0),
                run(270.0, 1.5),
                run(0.0, 2.0).strafe(-1.0),
                run(180.0, 1.0).only_strafe(1.0),
            ],
        },
        Walk {
            // Jumping: into the pillar, into the north wall at a slant, at the low wall.
            name: "jumps",
            from: [-176.0, 96.0, 40.0],
            legs: vec![
                still(0.5),
                run(0.0, 1.5).jumping(0.3),
                run(60.0, 2.0).jumping(0.35),
                run(270.0, 2.0).jumping(0.4),
                run(90.0, 1.0).jumping(0.25),
                run(200.0, 1.0).back().jumping(0.5),
            ],
        },
        Walk {
            // Crouched: into the low wall, crouch-jumping at it, along it, and up.
            name: "crouch",
            from: [-16.0, -120.0, 40.0],
            legs: vec![
                still(0.5),
                run(90.0, 1.0).crouched(),
                run(90.0, 1.5).crouched().jumping(0.5),
                run(0.0, 1.0).crouched(),
                run(0.0, 0.5),
                run(200.0, 1.5).crouched().strafe(1.0),
                still(0.5),
            ],
        },
    ]
}

/// The town (assets/maps/src/town.map): the well at its middle (posts with faces at 45
/// degrees), posts turned at many angles in the Square, the Yard's sand rings (5 and 6
/// units: steps), its crawl hole and crates (MODES.md 12), the Square's walls.
fn town_walks() -> Vec<Walk> {
    vec![
        Walk {
            name: "the well",
            from: [-200.0, -200.0, 40.0],
            legs: vec![
                still(0.5),
                run(45.0, 2.0),
                run(65.0, 2.0),
                run(25.0, 2.0),
                run(135.0, 1.5).strafe(-1.0),
                run(90.0, 1.5).only_strafe(1.0),
                run(225.0, 1.0),
                run(20.0, 2.0),
            ],
        },
        Walk {
            name: "posts",
            from: [300.0, -420.0, 40.0],
            legs: vec![
                still(0.5),
                run(0.0, 1.5),
                run(10.0, 2.0),
                run(350.0, 2.0),
                run(90.0, 3.0),
                run(355.0, 1.5),
                run(270.0, 2.0),
            ],
        },
        Walk {
            name: "rings",
            from: [-650.0, -930.0, 40.0],
            legs: vec![still(0.5), run(0.0, 4.0), run(180.0, 4.0).jumping(0.6)],
        },
        Walk {
            name: "crawl hole",
            from: [-480.0, -1568.0, 32.0],
            legs: vec![
                still(0.5),
                run(180.0, 2.0),
                run(180.0, 3.0).crouched(),
                still(0.2),
                run(0.0, 1.0),
            ],
        },
        Walk {
            name: "crates",
            from: [-130.0, -1672.0, 32.0],
            legs: vec![
                still(0.5),
                run(180.0, 0.6),
                run(180.0, 1.0).jumping(1.0).crouched(),
                run(180.0, 0.5),
                run(90.0, 1.0).jumping(0.3),
            ],
        },
        Walk {
            name: "square walls",
            from: [1000.0, 700.0, 40.0],
            legs: vec![
                still(0.5),
                run(70.0, 3.0),
                run(110.0, 3.0),
                run(10.0, 3.0),
                run(45.0, 2.0),
                run(190.0, 2.0),
            ],
        },
    ]
}

#[test]
fn every_committed_map_moves_a_body_to_the_same_bits() {
    let mut failed = Vec::new();
    let mut total = Cover::default();
    for (name, map_pin, walk_pin) in PINS {
        let (bsp, map_hash) = load(name);
        let solids = bodies();
        let tagged: Vec<(u32, Aabb)> = solids
            .iter()
            .enumerate()
            .map(|(i, b)| (i as u32 + 1, *b))
            .collect();
        let mut h = Fnv::new();
        let mut map_cover = Cover::default();
        for (w, kind) in walks(name, &bsp) {
            let among = match kind {
                Kind::Map => Among::Map,
                Kind::Bodies => Among::Bodies(&solids),
                Kind::Entities => Among::Entities(&tagged),
            };
            for dt in RATES {
                // Once through the map itself; once watched, which must answer the same.
                let mut mine = Fnv::new();
                walk(&bsp, among, &w, dt, &mut mine);
                let watched = Watched {
                    world: &bsp,
                    seen: Cell::new(Cover::default()),
                };
                let mut again = Fnv::new();
                let ticks = walk(&watched, among, &w, dt, &mut again);
                assert_eq!(
                    mine.0, again.0,
                    "{name} {}: watched, it moved otherwise",
                    w.name
                );
                let mut cover = watched.seen.get();
                cover.add(&ticks);
                println!(
                    "{name:>9} {:<18} {dt:.4}: {:016x} {cover:?}",
                    w.name, mine.0
                );
                h.bytes(&mine.0.to_le_bytes());
                map_cover.add(&cover);
            }
        }
        println!(
            "{name:>9}: map {map_hash:#018x}, walks {:#018x}, {map_cover:?}",
            h.0
        );
        total.add(&map_cover);
        if (map_hash, h.0) != (map_pin, walk_pin) {
            failed.push(format!(
                "(\"{name}\", {map_hash:#018x}, {:#018x}){}",
                h.0,
                if map_hash == map_pin {
                    " -- the map is the same: its movement changed"
                } else {
                    " -- the map was rebuilt: pin it again with the rebuild"
                }
            ));
        }
    }
    println!("all maps: {total:?}");
    // The walks press on what the pins are for: faces along the axes and at a slant,
    // floors, in the air, crouched, stepping up.
    assert!(
        total.axis_walls > 1000 && total.slanted_walls > 50,
        "{total:?}"
    );
    assert!(
        total.air > 1000 && total.crouched > 500 && total.rose > 100,
        "{total:?}"
    );
    assert!(failed.is_empty(), "pins:\n{}", failed.join("\n"));
}

/// A map that asks for the slide's step off, as land does (docs/WORLD.md 4): every sweep
/// forwarded unchanged, the steps the slide takes counted (a sweep from where the sweep
/// before it stopped at once, `DIST_EPSILON` along that one's normal, that meets nothing).
struct Asking<'a> {
    world: &'a dyn CollisionWorld,
    last: Cell<Option<(Vec3, Vec3)>>,
    steps: Cell<u32>,
}

impl CollisionWorld for Asking<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let t = self.world.trace(hull, start, end);
        if let Some((from, normal)) = self.last.get()
            && start == from
            && end == from + normal * gm_core::collide::DIST_EPSILON
            && !t.start_solid
            && !t.hit()
        {
            self.steps.set(self.steps.get() + 1);
        }
        let stopped = t.hit() && t.fraction == 0.0 && !t.start_solid;
        self.last.set(stopped.then_some((start, t.plane_normal)));
        t
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        self.world.point_contents(hull, point)
    }

    fn slide_steps_off(&self) -> bool {
        true
    }
}

#[test]
fn the_same_walks_through_a_map_that_asks_for_the_step_off_move_otherwise() {
    // The pins are not blind to the step: were a map to ask for it, every map's walks would
    // hash to another value (the step is taken there, through `Composite` and `EntityWorld`
    // too, which pass the map's answer on).
    for (name, _, walk_pin) in PINS {
        let (bsp, _) = load(name);
        let solids = bodies();
        let tagged: Vec<(u32, Aabb)> = solids
            .iter()
            .enumerate()
            .map(|(i, b)| (i as u32 + 1, *b))
            .collect();
        let asking = Asking {
            world: &bsp,
            last: Cell::new(None),
            steps: Cell::new(0),
        };
        let mut h = Fnv::new();
        let mut ticks = 0;
        for (w, kind) in walks(name, &bsp) {
            let among = match kind {
                Kind::Map => Among::Map,
                Kind::Bodies => Among::Bodies(&solids),
                Kind::Entities => Among::Entities(&tagged),
            };
            for dt in RATES {
                let mut mine = Fnv::new();
                ticks += walk(&asking, among, &w, dt, &mut mine).ticks;
                h.bytes(&mine.0.to_le_bytes());
            }
        }
        println!(
            "{name:>9}: asking, walks {:#018x} (pinned {walk_pin:#018x}); {} steps off in {ticks} ticks",
            h.0,
            asking.steps.get()
        );
        assert!(asking.steps.get() > 0, "{name}: no step taken");
        assert_ne!(h.0, walk_pin, "{name}: the step changed nothing");
    }
}
