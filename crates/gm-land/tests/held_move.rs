//! A held move follows the ground on a land (docs/SKILLS.md 3.1, docs/WORLD.md 4): the Dash
//! and the Charge, run by the zone's own mover (`gm_core::sim::Zone`, the test pack's skills:
//! the Dash 900 u/s for 150 ms, the Charge 700 u/s for 400 ms), no longer turn a slope into
//! height, and on a map (a BSP) they move exactly as before.
//!
//! The slopes are lands: level west of x = 0, a slope rising east from it at one angle; a
//! body stands 80 units before its foot, facing up it, and presses the skill with forward
//! held. Until 2026-12-27 a dash there rose 454 units over the start at 20 degrees (a walker
//! in the same two seconds: 188), 1,003 at 45 (517) and 1,363 up a 60 degree face no body
//! can walk (36).

use std::path::Path;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::collide::Composite;
use gm_core::sim::test_content::{pack, phase2_build};
use gm_core::sim::{Company, Input, Mover, Zone, buttons, step_mover};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::{Ground, LandWorld, Roof, Solid, Tile};

const RATE: TickRate = TickRate::COMBAT;
/// The kit's actives: 1 the Dash, 2 the Charge (3 the Leap).
const DASH: u8 = 1;
const CHARGE: u8 = 2;
/// A step: what a body climbs without a jump (gm-core's movement).
const STEP: f32 = 18.0;
/// A jump's height on level ground (270 u/s against 800 u/s²: 45.6 units).
const JUMP: f32 = 46.0;
/// Frames the body settles before the press.
const SETTLE: usize = 8;

/// Ground of heights `h(x)` (units), the same for every y, and `solids` on it.
fn land(h: impl Fn(f64) -> f64 + Copy, solids: Vec<Solid>) -> LandWorld {
    let q = move |x: i64, _y: i64| (4.0 * h(x as f64).clamp(-8000.0, 8000.0)).round() as i32;
    let tiles = (-1..=0)
        .flat_map(|x| (-1..=0).map(move |y| [x, y]))
        .map(|at| Tile::from_fn(at, 4096, 128, q).unwrap())
        .collect();
    LandWorld::new(Ground::new(tiles).unwrap(), solids).unwrap()
}

fn tan(deg: f32) -> f32 {
    deg.to_radians().tan()
}

/// Level west of x = 0, rising east at `deg`.
fn slope(deg: f32) -> LandWorld {
    let t = f64::from(tan(deg));
    land(move |x| if x <= 0.0 { 0.0 } else { t * x }, Vec::new())
}

/// A box `half` units either side of (x, y), `high` units tall, on level ground.
fn block(x: i32, y: i32, half: i32, high: i32) -> Solid {
    let h = half * 4;
    Solid {
        at: [x, y, 0],
        corners: vec![[-h, -h], [h, -h], [h, h], [-h, h]],
        base: 0,
        top: high * 4,
        roof: Roof::Flat,
        clip: false,
    }
}

fn map(name: &str) -> Bsp {
    let path = format!(
        "{}/../../assets/maps/built/{name}.bsp",
        env!("CARGO_MANIFEST_DIR")
    );
    Bsp::load(Path::new(&path)).unwrap()
}

fn build() -> (ContentPack, Build) {
    let content = pack(RATE);
    let build = Build {
        actives: ["dash", "charge", "leap"]
            .map(|k| content.find(k).unwrap())
            .to_vec(),
        ..phase2_build(&content)
    };
    (content, build)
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

/// The frames a move holds after its press.
fn held(slot: u8) -> usize {
    if slot == CHARGE { 26 } else { 10 }
}

/// The frames: the body settles, presses `slot` (0: nothing) with forward held, holds
/// forward while the move lasts, then `after` forward for the rest of `secs`, with a jump on
/// the frame after the move if `jump`.
fn frames(yaw: f32, slot: u8, after: f32, secs: f32, jump: bool) -> Vec<Input> {
    let mut f = vec![input(yaw, 0.0, 0, false); SETTLE];
    f.push(input(yaw, 1.0, slot, false));
    for i in 0..(secs / RATE.dt()) as usize {
        let forward = if i < held(slot) { 1.0 } else { after };
        f.push(input(yaw, forward, 0, jump && i == held(slot)));
    }
    f
}

#[derive(Debug)]
struct Went {
    /// The highest the body's origin rose over where it stood before the press.
    top: f32,
    end: Vec3,
    /// Frames off the ground while the move held.
    air: u32,
    /// The body's run speed.
    run: f32,
}

fn start(world: &dyn CollisionWorld, from: [f32; 3]) -> Vec3 {
    let high = Vec3::from_array(from);
    let down = world.trace(Hull::Player, high, high - Vec3::Z * 8000.0);
    assert!(
        !down.start_solid && down.fraction < 1.0,
        "no ground under {from:?}"
    );
    down.end + Vec3::Z * 0.03125
}

/// A body set on the ground under `from` (x, y and the height to look down from), moved by
/// the zone through `frames`; `slot` is the skill they press.
fn run(world: &dyn CollisionWorld, from: [f32; 3], slot: u8, frames: &[Input]) -> Went {
    let (content, build) = build();
    let mut zone = Zone::new(RATE, 7, Vec::new(), content);
    let id = zone.add_player_at(build, 0, start(world, from), frames[0].yaw);
    let (mut z0, mut top, mut air) = (0.0, f32::MIN, 0);
    for (k, f) in frames.iter().enumerate() {
        let p = zone.player(id).unwrap();
        let t = p.last_input_tick + p.queued_frames() as u32 + 1;
        zone.queue_input(id, t, *f, 0);
        zone.step(world);
        let m = &zone.player(id).unwrap().mover.mv;
        if k + 1 == SETTLE {
            z0 = m.origin.z;
        } else if k >= SETTLE {
            top = top.max(m.origin.z - z0);
            air += u32::from(k > SETTLE && k <= SETTLE + held(slot) && !m.on_ground);
        }
    }
    let p = zone.player(id).unwrap();
    Went {
        top,
        end: p.mover.mv.origin,
        air,
        run: p.sheet.derived.max_speed,
    }
}

/// The most ground a held move puts a body ahead of a walker: its speed beyond the run for
/// its time, and the slide that friction (4 a second) takes the rest of in a quarter second.
fn lead(slot: u8, run: f32) -> f32 {
    let (speed, secs) = if slot == CHARGE {
        (700.0, 0.4)
    } else {
        (900.0, 0.15)
    };
    (speed - run) * (secs + 0.25)
}

/// The designer's table turned round: up a slope a body can walk, a held move rises no more
/// over its start than a walker does in the same two seconds, plus the ground the move puts
/// it ahead (`lead`) times the slope, plus a step; with nothing pressed after it, no more
/// than the ground it covers on level land times the slope, plus a step.
#[test]
fn up_a_slope_a_held_move_gives_no_more_height_than_walking_the_same_ground() {
    let mut failed = Vec::new();
    let level = land(|_| 0.0, Vec::new());
    let from = [-80.0, 0.0, 4000.0];
    let reach = |slot| {
        run(&level, from, slot, &frames(0.0, slot, 0.0, 2.0, false))
            .end
            .x
            - from[0]
    };
    let (dash_reach, charge_reach) = (reach(DASH), reach(CHARGE));
    println!("on level land a dash covers {dash_reach:.1} units, a charge {charge_reach:.1}");
    for deg in [5.0f32, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0] {
        let w = slope(deg);
        let walk = run(&w, from, 0, &frames(0.0, 0, 1.0, 2.0, false));
        let (t, ahead) = (tan(deg), |slot| lead(slot, walk.run));
        for (what, slot, after, jump, most) in [
            ("dash, then nothing", DASH, 0.0, false, dash_reach * t),
            ("charge, then nothing", CHARGE, 0.0, false, charge_reach * t),
            (
                "dash, then forward",
                DASH,
                1.0,
                false,
                walk.top + ahead(DASH) * t,
            ),
            (
                "charge, then forward",
                CHARGE,
                1.0,
                false,
                walk.top + ahead(CHARGE) * t,
            ),
            (
                "dash, a jump at its end",
                DASH,
                1.0,
                true,
                walk.top + JUMP + ahead(DASH) * t,
            ),
        ] {
            let went = run(&w, from, slot, &frames(0.0, slot, after, 2.0, jump));
            let most = most + STEP;
            println!(
                "{deg:4.1} deg, {what}: rose {:6.1} (most {most:6.1}; a walker {:6.1})",
                went.top, walk.top
            );
            if went.top > most {
                failed.push(format!(
                    "{deg} deg, {what}: rose {:.1} > {most:.1}",
                    went.top
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Up a face no body can walk (50 to 80 degrees) a held move rises no more than a step, and
/// with forward held after it no more than walking into the face gives; at an angle to the
/// face it slides along it.
#[test]
fn against_a_face_a_held_move_slides_and_does_not_climb() {
    let mut failed = Vec::new();
    for deg in [50.0f32, 55.0, 60.0, 65.0, 70.0, 80.0] {
        let w = slope(deg);
        let from = [-80.0, 0.0, 4000.0];
        let walk = run(&w, from, 0, &frames(0.0, 0, 1.0, 2.0, false));
        for (what, slot, after, jump, most) in [
            ("dash, then nothing", DASH, 0.0, false, STEP),
            ("charge, then nothing", CHARGE, 0.0, false, STEP),
            ("dash, then forward", DASH, 1.0, false, walk.top + STEP),
            ("charge, then forward", CHARGE, 1.0, false, walk.top + STEP),
            (
                "dash, a jump at its end",
                DASH,
                1.0,
                true,
                walk.top + JUMP + STEP,
            ),
        ] {
            let went = run(&w, from, slot, &frames(0.0, slot, after, 2.0, jump));
            println!(
                "{deg:4.1} deg, {what}: rose {:6.1} (most {most:6.1}; a walker {:6.1})",
                went.top, walk.top
            );
            if went.top > most {
                failed.push(format!(
                    "{deg} deg, {what}: rose {:.1} > {most:.1}",
                    went.top
                ));
            }
        }
        let along = run(&w, from, DASH, &frames(30.0, DASH, 0.0, 1.0, false));
        println!("{deg:4.1} deg, a dash at 30 degrees to it: {along:?}");
        if along.top > STEP || along.end.y < 100.0 {
            failed.push(format!("{deg} deg, at 30 degrees: {along:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Over a crest the move does not leave the slope it came up: it rises no higher than the
/// crest and a step, flies on level and comes down beyond.
#[test]
fn over_a_crest_a_held_move_flies_on_level_and_falls() {
    for (up, down) in [(20.0f32, 20.0f32), (30.0, 10.0), (10.0, 30.0)] {
        let (tu, td) = (f64::from(tan(up)), f64::from(tan(down)));
        let w = land(
            move |x| {
                if x <= 0.0 {
                    tu * (x + 400.0).max(0.0)
                } else {
                    tu * 400.0 - td * x
                }
            },
            Vec::new(),
        );
        let went = run(
            &w,
            [-80.0, 0.0, 4000.0],
            DASH,
            &frames(0.0, DASH, 1.0, 1.0, false),
        );
        // The crest stands 80 units of slope over the start.
        let crest = 80.0 * tan(up);
        println!(
            "up {up}, down {down}: rose {:.1}, the crest {crest:.1}: {went:?}",
            went.top
        );
        assert!(went.top <= crest + STEP, "up {up}, down {down}: {went:?}");
        assert!(went.end.x > 600.0, "up {up}, down {down}: {went:?}");
    }
}

/// A run recorded before the change: what it is, where it starts, which way it faces, the
/// skill it presses, a jump at the move's end, and where it ended, how high it rose (and
/// how many frames of the move were in the air).
type Level = (&'static str, [f32; 3], f32, u8, bool, [f32; 3], f32);
type Recorded = (&'static str, [f32; 3], f32, u8, bool, [f32; 3], f32, u32);

/// On level land the cure has nothing to do: a dash, a dash with a jump at its end, a
/// charge, a dash off a box and one up a kerb end where they ended before it, to the bit
/// (recorded on 2026-12-27 before the change).
#[test]
fn on_level_land_a_held_move_is_what_it_was() {
    let level = land(|_| 0.0, vec![block(0, 0, 128, 48), block(600, 0, 64, 16)]);
    #[rustfmt::skip]
    let cases: [Level; 5] = [
        ("dash", [-600.0, 300.0, 60.0], 20.0, DASH, false, [-63.5635, 495.2462, 24.03125], 0.0),
        ("dash, a jump at its end", [-600.0, 300.0, 60.0], 20.0, DASH, true, [237.06444, 604.66675, 24.03125], 43.476563),
        ("charge", [-600.0, 300.0, 60.0], 20.0, CHARGE, false, [-11.210218, 514.3012, 24.03125], 0.0),
        ("off a box 48 high", [64.0, 0.0, 100.0], 0.0, DASH, false, [803.6134, 0.0, 24.03125], 0.0),
        ("up a kerb 16 high", [450.0, 0.0, 60.0], 0.0, DASH, false, [1020.8634, 0.0, 24.03125], 16.0),
    ];
    for (what, from, yaw, slot, jump, end, top) in cases {
        let went = run(&level, from, slot, &frames(yaw, slot, 1.0, 1.5, jump));
        assert_eq!((went.end.to_array(), went.top), (end, top), "{what}");
    }
}

/// On a map the held moves are what they were, to the bit: the arena's flat floor, off its
/// platform, up its centre ramp (20.6 degrees: the dash still rises 112.8 units, three frames
/// of it in the air, the charge 91.3 and seventeen) and at an angle onto it, and the
/// Dungeon's stairs (recorded on 2026-12-27 before the change).
#[test]
fn on_a_map_a_held_move_is_what_it_was_to_the_bit() {
    let (arena, dungeon) = (map("arena"), map("dungeon"));
    #[rustfmt::skip]
    let cases: [(&Bsp, Recorded); 12] = [
        (&arena, ("arena, flat, dash", [-600.0, 450.0, 60.0], 200.0, DASH, false, [-1007.96875, 245.87743, 24.03125], 0.0, 0)),
        (&arena, ("arena, flat, a jump at its end", [-600.0, 450.0, 60.0], 200.0, DASH, true, [-1043.1376, 119.43019, 24.03125], 43.476563, 0)),
        (&arena, ("arena, off the platform", [100.0, 120.0, 100.0], 90.0, DASH, false, [100.0, 751.96875, 24.03125], 0.0, 4)),
        (&arena, ("arena, up the centre ramp, dash", [-440.0, 0.0, 60.0], 0.0, DASH, false, [-48.03125, 0.0, 72.03125], 112.79877, 3)),
        (&arena, ("arena, up the centre ramp, charge", [-440.0, 0.0, 60.0], 0.0, CHARGE, false, [-48.03125, 0.0, 72.03125], 91.30596, 17)),
        (&arena, ("arena, the ramp at 30 degrees", [-440.0, -60.0, 60.0], 30.0, DASH, false, [500.6658, 516.936, 24.03125], 93.756, 2)),
        (&dungeon, ("dungeon, up the way out, dash", [-1960.0, 0.0, 60.0], 180.0, DASH, false, [-2275.9688, -2.7622853e-5, 120.03125], 96.0, 0)),
        (&dungeon, ("dungeon, up the way out, a jump at its end", [-1960.0, 0.0, 60.0], 180.0, DASH, true, [-2275.9688, -2.7442253e-5, 120.03125], 96.0, 0)),
        (&dungeon, ("dungeon, up the way out, charge", [-1960.0, 0.0, 60.0], 180.0, CHARGE, false, [-2275.9688, -2.762287e-5, 120.03125], 96.0, 0)),
        (&dungeon, ("dungeon, down the way out", [-2272.0, 0.0, 150.0], 0.0, DASH, false, [-1448.0115, 0.0, 24.03125], 0.0, 5)),
        (&dungeon, ("dungeon, up the gate's stair", [-1250.0, 0.0, 0.0], 180.0, DASH, false, [-1820.8635, -4.990642e-5, 24.03125], 64.0, 0)),
        (&dungeon, ("dungeon, up the broad stair", [832.0, -420.0, -320.0], 90.0, DASH, false, [832.0, 150.86351, -231.96875], 128.0, 0)),
    ];
    for (bsp, (what, from, yaw, slot, jump, end, top, air)) in cases {
        let went = run(bsp, from, slot, &frames(yaw, slot, 1.0, 1.5, jump));
        assert_eq!(
            (went.end.to_array(), went.top, went.air),
            (end, top, air),
            "{what}"
        );
    }
}

/// The zone and a client's prediction take the same branch (a land's world says it is one
/// through every wrapper, a map's does not): the zone's run and `step_mover` through the
/// client's `Composite` give the same bits frame by frame, up a slope of land (the cure) and
/// up the arena's ramp (none).
#[test]
fn the_zone_and_the_prediction_move_a_held_body_alike() {
    let (arena, hill, face) = (map("arena"), slope(30.0), slope(56.0));
    for (what, world, from) in [
        (
            "land",
            &hill as &dyn CollisionWorld,
            [-80.0f32, 0.0, 4000.0],
        ),
        ("a face of the land", &face, [-80.0, 0.0, 4000.0]),
        ("arena", &arena, [-440.0, 0.0, 60.0]),
    ] {
        // (Nothing pressed, a jump at the end: a body that walks and jumps into the face.)
        for slot in [DASH, CHARGE, 0] {
            let inputs = frames(0.0, slot, 1.0, 1.0, slot == 0);
            let (content, b) = build();
            let at = start(world, from);
            let mut zone = Zone::new(RATE, 7, Vec::new(), content.clone());
            let id = zone.add_player_at(b.clone(), 0, at, 0.0);
            let mut by_zone = Vec::new();
            // (One frame more: the zone keeps one in reserve.)
            for f in inputs.iter().chain([input(0.0, 1.0, 0, false)].iter()) {
                let p = zone.player(id).unwrap();
                let t = p.last_input_tick + p.queued_frames() as u32 + 1;
                zone.queue_input(id, t, *f, 0);
                zone.step(world);
                let p = zone.player(id).unwrap();
                by_zone.push((p.last_input_tick, p.mover.mv.origin, p.mover.mv.velocity));
            }
            let sheet = Sheet::new(b, &content, 0);
            let mut m = Mover::spawn(at, 0.0, &sheet);
            let mut sink = Vec::new();
            let mut predicted = vec![(m.mv.origin, m.mv.velocity)];
            for (k, f) in inputs.iter().enumerate() {
                let client = Composite {
                    world,
                    solids: &[],
                    own: Some(m.aabb()),
                    wards: &[],
                };
                let tick = k as u32 + 1;
                step_mover(
                    &client,
                    &sheet,
                    &mut m,
                    f,
                    tick,
                    RATE.dt(),
                    Company::NONE,
                    &mut sink,
                );
                predicted.push((m.mv.origin, m.mv.velocity));
            }
            let mut compared = 0;
            for (tick, at, vel) in &by_zone {
                let (p, v) = predicted[*tick as usize];
                assert_eq!(
                    (at.to_array(), vel.to_array()),
                    (p.to_array(), v.to_array()),
                    "{what}, slot {slot}, frame {tick}"
                );
                compared += 1;
            }
            assert!(compared > 60, "{what}: {compared} frames compared");
        }
    }
}

/// A body that walks into a face of the land and holds forward against it (docs/WORLD.md 4,
/// 2026-12-27): `secs` of frames, forward held from the first, a jump every `jump_every`
/// frames (0: never).
fn into_face(deg: f32, yaw: f32, secs: f32, jump_every: usize) -> Went {
    let w = slope(deg);
    let mut f = vec![input(yaw, 0.0, 0, false); SETTLE];
    for i in 0..(secs / RATE.dt()) as usize {
        let jump = jump_every > 0 && i % jump_every == 0;
        f.push(input(yaw, 1.0, 0, jump));
    }
    run(&w, [-80.0, 0.0, 4000.0], 0, &f)
}

/// No air climb (docs/WORLD.md 4, 2026-12-27): a body that holds forward into a face steeper
/// than a floor for a minute, walking or jumping, gains no height over a step and a jump; the
/// steepest floor (45 degrees, a normal of 0.707 over the floor's 0.7) is walked up as before.
/// Until the cure the 30 u/s of air control clipped into the face lifted the body some 18 u/s
/// at 50 degrees, for every face under 67.4.
#[test]
fn against_a_face_a_body_in_the_air_does_not_climb() {
    let mut failed = Vec::new();
    for deg in [50.0f32, 56.0, 60.0, 67.0] {
        for (what, yaw, jump_every) in [
            ("walking straight into it", 0.0, 0),
            ("walking into it at 30 degrees", 30.0, 0),
            ("jumping into it", 0.0, 40),
        ] {
            let went = into_face(deg, yaw, 60.0, jump_every);
            let most = STEP + if jump_every > 0 { JUMP } else { 0.0 };
            println!(
                "{deg:4.1} deg, {what}: rose {:7.1} (most {most:5.1})",
                went.top
            );
            if went.top > most {
                failed.push(format!(
                    "{deg} deg, {what}: rose {:.1} > {most:.1}",
                    went.top
                ));
            }
        }
    }
    let floor = into_face(45.0, 0.0, 10.0, 0);
    println!(
        "45.0 deg, a floor, walked up for ten seconds: rose {:.1}",
        floor.top
    );
    if floor.top < 1000.0 {
        failed.push(format!(
            "45 deg is a floor and walked up: rose {:.1}",
            floor.top
        ));
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// What the cure leaves of a jump and a fall on a land (docs/WORLD.md 4, 2026-12-27): `(top,
/// end)` of a jump up a walkable slope of 37 degrees (on the ground until it leaves it), a
/// jump onto a ledge 40 units high, a fall from 200 units over a face of 60 degrees, and a
/// body thrown into that face at 300 u/s with nothing pressed.
fn jumps_and_falls() -> [(f32, Vec3); 4] {
    let on_slope = {
        let mut f = vec![input(0.0, 0.0, 0, false); SETTLE];
        for i in 0..90 {
            f.push(input(0.0, 1.0, 0, i == 40));
        }
        let went = run(&slope(37.0), [200.0, 0.0, 4000.0], 0, &f);
        (went.top, went.end)
    };
    let ledge = {
        let w = land(|_| 0.0, vec![block(200, 0, 64, 40)]);
        let mut f = vec![input(0.0, 0.0, 0, false); SETTLE];
        for i in 0..90 {
            f.push(input(0.0, 1.0, 0, i == 4));
        }
        let went = run(&w, [60.0, 0.0, 200.0], 0, &f);
        (went.top, went.end)
    };
    let (content, b) = build();
    let sheet = Sheet::new(b, &content, 0);
    let face = slope(60.0);
    let thrown = |velocity: Vec3, at: Vec3| {
        let mut m = Mover::spawn(at, 0.0, &sheet);
        m.mv.velocity = velocity;
        m.mv.on_ground = false;
        let (z0, mut top, mut sink) = (at.z, f32::MIN, Vec::new());
        for tick in 1..=128 {
            let f = input(0.0, 0.0, 0, false);
            step_mover(
                &face,
                &sheet,
                &mut m,
                &f,
                tick,
                RATE.dt(),
                Company::NONE,
                &mut sink,
            );
            top = top.max(m.mv.origin.z - z0);
        }
        (top, m.mv.origin)
    };
    let over = 300.0 * tan(60.0) + 24.0;
    let fall = thrown(
        Vec3::new(40.0, 0.0, 0.0),
        Vec3::new(260.0, 0.0, over + 200.0),
    );
    let push = thrown(Vec3::new(300.0, 0.0, 0.0), Vec3::new(-40.0, 0.0, 25.0));
    [on_slope, ledge, fall, push]
}

/// A jump up a walkable slope, a jump onto a ledge and a fall along a face end where they
/// ended before the cure, to the bit (recorded on 2026-12-27 with 4c665e91's mover); a body
/// thrown into a face rises over nothing (it rose 1.09 before).
#[test]
fn a_jump_a_ledge_a_fall_and_a_push_on_a_land() {
    let [slope, ledge, fall, push] = jumps_and_falls();
    println!(
        "a jump up 37 degrees: rose {:?}, ended {:?}",
        slope.0, slope.1
    );
    println!(
        "a jump onto a ledge of 40: rose {:?}, ended {:?}",
        ledge.0, ledge.1
    );
    println!(
        "a fall over a face of 60: rose {:?}, ended {:?}",
        fall.0, fall.1
    );
    println!(
        "thrown into a face of 60 at 300 u/s: rose {:.4}, ended {}",
        push.0, push.1
    );
    let was = |(top, end): (f32, Vec3)| (top, end.to_array());
    assert_eq!(
        was(slope),
        (299.71973, [597.8873, 0.0, 486.60263]),
        "the slope's jump"
    );
    assert_eq!(
        was(ledge),
        (43.476563, [393.5355, 0.0, 24.03125]),
        "the ledge's jump"
    );
    assert_eq!(
        was(fall),
        (-0.1953125, [-72.35375, 0.0, 24.03125]),
        "the fall"
    );
    assert!(push.0 <= 0.0, "thrown into the face it rose {}", push.0);
}

/// The fastest bodies' run up a walkable slope with a jump (docs/SKILLS.md 3.1, 2026-12-27):
/// agility 25 on the lightest body runs at 379.5 u/s since main's 7a47b676, hasted 474. `(top,
/// end)` for each, forward held up a 37 degree slope from on it, a jump after 40 frames.
fn fastest_runs() -> [(f32, Vec3); 2] {
    let (content, b) = build();
    let face = slope(37.0);
    [379.5f32, 474.0].map(|run| {
        let mut sheet = Sheet::new(b.clone(), &content, 0);
        sheet.derived.max_speed = run;
        let at = start(&face, [200.0, 0.0, 4000.0]);
        let mut m = Mover::spawn(at, 0.0, &sheet);
        let (mut top, mut sink) = (f32::MIN, Vec::new());
        for tick in 1..=90u32 {
            let f = input(0.0, 1.0, 0, tick == 40);
            step_mover(
                &face,
                &sheet,
                &mut m,
                &f,
                tick,
                RATE.dt(),
                Company::NONE,
                &mut sink,
            );
            top = top.max(m.mv.origin.z - at.z);
        }
        (top, m.mv.origin)
    })
}

/// They run and jump as every body does (the frame's own movement, its slope's lift kept): with
/// the rule's 360 u/s alone they were held to the ground as a held move's remainder is, and
/// rose 359.1 and 426.5 (where no slope slows a body) against a run's 306.2 and 306.8.
#[test]
fn the_fastest_run_and_its_jump_up_a_slope_are_a_run_s() {
    let [plain, hasted] = fastest_runs();
    println!("379.5 u/s: rose {:?}, ended {:?}", plain.0, plain.1);
    println!("474 u/s: rose {:?}, ended {:?}", hasted.0, hasted.1);
    let was = |(top, end): (f32, Vec3)| (top, end.to_array());
    assert_eq!(was(plain), (306.18964, [606.4587, 0.0, 493.1037]));
    assert_eq!(was(hasted), (306.7632, [607.2194, 0.0, 493.67728]));
}

/// The land's tools walk as the zone does (review RV15, finding 3): `keys_move`, by which
/// `land check`, `land nav` and the probes move their bodies, is the zone's own movement of a
/// body with nothing but its keys, frame for frame, up a floor and into faces steeper than
/// one; the bare `player_move` they called until 2026-12-27 still climbs those faces.
#[test]
fn the_tools_walker_moves_as_the_zone_moves_a_body() {
    use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
    use gm_core::sim::keys_move;
    let (content, build) = build();
    let sheet = Sheet::new(build, &content, 0);
    let vars = MoveVars {
        max_speed: sheet.derived.max_speed,
        ..MoveVars::QUAKE
    };
    for deg in [30.0f32, 50.0, 60.0] {
        let w = slope(deg);
        let at = start(&w, [-80.0, 0.0, 4000.0]);
        let mut zone = Mover::spawn(at, 0.0, &sheet);
        let (mut tool, mut bare) = (PlayerState::new(at), PlayerState::new(at));
        let keys = MoveInput {
            yaw: 0.0,
            forward: 1.0,
            side: 0.0,
            jump: false,
        };
        for k in 0..(10.0 / RATE.dt()) as u32 {
            let mut events = Vec::new();
            step_mover(
                &w,
                &sheet,
                &mut zone,
                &input(0.0, 1.0, 0, false),
                k + 1,
                RATE.dt(),
                Company::NONE,
                &mut events,
            );
            keys_move(&w, &vars, &mut tool, &keys, RATE.dt());
            player_move(&w, &vars, &mut bare, &keys, RATE.dt());
            assert_eq!(
                (tool.origin, tool.velocity, tool.on_ground),
                (zone.mv.origin, zone.mv.velocity, zone.mv.on_ground),
                "{deg} degrees, frame {k}"
            );
        }
        let (rose, bare_rose) = (tool.origin.z - at.z, bare.origin.z - at.z);
        println!("{deg:4.1} deg, ten seconds: rose {rose:7.1}; the bare movement {bare_rose:7.1}");
        if deg > 45.0 {
            assert!(rose <= STEP, "{deg} degrees: rose {rose}");
            assert!(
                bare_rose > 100.0,
                "{deg} degrees: the bare movement rose {bare_rose}"
            );
        } else {
            assert_eq!(tool.origin, bare.origin, "a floor is walked up as it was");
        }
    }
}
