//! A skill of the Classic style pressed at a target its bolt cannot reach from where the
//! body stands (MODES.md 5.3): the client's keys (`Rpg`), the zone and the content as they
//! ship, on a bare floor. The owner's bug of 2026-12-24: Illusion Slash flies 450 units and
//! was aimed at whoever stood within 600, so it ended in the air before its target.

use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::collide::BoxWorld;
use gm_core::matrix::Aspects;
use gm_core::sim::{Driver, Input, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::{Mode, Verb};

use super::{Act, Body, Hands, Rpg, Word};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
/// The camera's yaw: beside the target, as a player's is.
const CAMERA: f32 = 10.0;

/// What came of one press.
struct Cast {
    /// From the body to the target when the bolt left, and how far the bolt can fly.
    thrown_at: Option<f32>,
    flight: f32,
    /// The bolt after every tick of its flight.
    path: Vec<Vec3>,
    /// What it took off the target.
    dealt: i32,
    /// The client said that no way leads near enough.
    refused: bool,
}

/// A soldier of the Classic style with `weapon` in his hand.
fn soldier(pack: &ContentPack, weapon: &str) -> Sheet {
    let looks = gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("the looks");
    let body = pack.body("soldier").expect("the soldier");
    let def = &pack.bodies[body as usize];
    let aspects = def.element.map_or(Aspects::NONE, Aspects::one);
    let build = Build::of_body(pack, body, Mode::Rpg, def.suggested, aspects, Vec::new())
        .expect("a soldier's build");
    let mut templates = vec![String::new(); 6];
    templates[0] = weapon.into();
    let worn = gm_content::worn::worn_of(&looks, pack, &build, &templates);
    Sheet::wearing(build, worn, pack, 1)
}

/// `skill` pressed once at a target `past` units beyond (or, below nothing, inside) its
/// bolt's flight, and ten seconds of standing by.
fn cast_at(
    world: &dyn CollisionWorld,
    rate: TickRate,
    weapon: &str,
    skill: &str,
    past: f32,
) -> Cast {
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("the content");
    let sheet = soldier(&pack, weapon);
    let ability = &pack.abilities[pack.find(skill).expect(skill) as usize].ability;
    let of =
        |slot: Option<u8>| slot.is_some_and(|s| sheet.kit.abilities[s as usize].id == ability.id);
    let act = if of(sheet.kit.secondary) {
        Act::Secondary
    } else {
        let n = sheet.kit.actives.iter().position(|s| of(*s)).expect(skill);
        Act::Active(n as u8 + 1)
    };
    let bolt = ability.steps.iter().find_map(|s| match &s.verb {
        Verb::Projectile(p) => Some(p),
        _ => None,
    });
    let bolt = bolt.expect("a bolt");
    let flight = bolt.speed * bolt.lifetime as f32 * rate.dt();
    let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
    let me = zone.add_body(sheet, Vec3::new(0.0, 0.0, 24.0), CAMERA, Driver::Mind);
    // On the floor, or on whatever stands there.
    let there = Vec3::new(flight + past, 0.0, 400.0);
    let there = world
        .trace(Hull::Player, there, there - Vec3::Z * 600.0)
        .end;
    let foe = Sheet::new(pack.build("ironclad").unwrap().clone(), &pack, 2);
    let foe = zone.add_body(foe, there, 180.0, Driver::Mind);
    let mut rpg = Rpg::new();
    rpg.target = Some(foe);
    rpg.ask(act);
    let mut cast = Cast {
        thrown_at: None,
        flight,
        path: Vec::new(),
        dealt: 0,
        refused: false,
    };
    for tick in 1..=10 * rate.hz() {
        let p = zone.player(foe).unwrap();
        let bodies = [Body {
            id: foe,
            origin: p.mover.mv.origin,
            frame: p.frame(),
            crouched: false,
            enemy: true,
            unhurt: false,
        }];
        let p = zone.player(me).unwrap();
        let (mover, sheet) = (p.mover, p.sheet.clone());
        let still = Hands::default();
        let f = rpg.frame(
            world,
            &sheet,
            &mover,
            &bodies,
            still,
            CAMERA,
            tick,
            rate.hz(),
        );
        cast.refused |= matches!(f.word, Some(Word::NoWay(_)));
        let input = Input {
            buttons: f.buttons,
            yaw: CAMERA,
            forward: f.forward,
            side: f.side,
            ability: f.ability,
            target: f.target,
            ..Input::default()
        };
        zone.drive(me, input);
        zone.step(world);
        for e in std::mem::take(&mut zone.events) {
            match e {
                ZoneEvent::ProjectileSpawned { owner, origin, .. } if owner == me => {
                    let from = zone.player(me).unwrap().mover.mv.origin;
                    cast.thrown_at = Some((there - from).truncate().length());
                    cast.path.push(origin);
                }
                ZoneEvent::Hit {
                    attacker,
                    target,
                    amount,
                    ..
                } if attacker == me && target == foe => cast.dealt += amount,
                _ => {}
            }
        }
        cast.path.extend(zone.projectiles().iter().map(|p| p.pos));
    }
    cast
}

/// Just inside its flight and just beyond it, in the town's rate and in the dungeon's: what
/// is let fly arrives and hurts. (Beyond it the body walks closer first.)
#[test]
fn a_skill_at_a_target_beyond_its_flight_still_lands() {
    let floor = BoxWorld::floor();
    for rate in [TickRate::TOWN, TickRate::COMBAT] {
        for (weapon, skill) in [("sword", "illusion_slash"), ("dagger", "throwing_knife")] {
            for past in [-40.0, 60.0] {
                let cast = cast_at(&floor, rate, weapon, skill, past);
                let what = format!("{skill} at {} Hz, {past} past its flight", rate.hz());
                let from = cast
                    .thrown_at
                    .unwrap_or_else(|| panic!("{what}: not thrown"));
                let flown = cast
                    .path
                    .last()
                    .map_or(0.0, |end| (*end - cast.path[0]).length());
                assert!(
                    cast.dealt > 0,
                    "{what}: thrown from {from:.0} units, flew {flown:.0} of {:.0} and hit nothing",
                    cast.flight
                );
                assert!(from <= cast.flight, "{what}: thrown from {from}");
                assert!(!cast.refused, "{what}");
            }
        }
    }
}

/// Nobody can walk to him: the skill is let go, and the client has a word to say of it.
#[test]
fn a_skill_with_no_way_to_its_target_is_let_go_and_said() {
    let mut ledge = BoxWorld::floor();
    let at = 480.0 + 300.0;
    ledge.push(
        Vec3::new(at - 64.0, -64.0, 0.0),
        Vec3::new(at + 64.0, 64.0, 100.0),
    );
    let cast = cast_at(&ledge, TickRate::TOWN, "sword", "illusion_slash", 300.0);
    assert!(cast.refused, "the player is told");
    assert!(cast.thrown_at.is_none(), "and nothing is thrown short");
    assert_eq!(cast.dealt, 0);
}

/// On a land the Classic style's walk floods no grid (it would be the whole land's:
/// WORLD.md 7 makes a land's navigation tile by tile) and goes straight at its goal: a
/// click on the ground 600 units off is walked to and no grid was made on the way. On a
/// map the same click makes the map's grid and ends where the walk on land ends.
#[test]
fn on_a_land_a_walk_goes_straight_at_its_goal_and_floods_no_grid() {
    let rate = TickRate::COMBAT;
    let world = BoxWorld::floor();
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("the content");
    let walk = |on_land: bool| {
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let sheet = soldier(&pack, "sword");
        let me = zone.add_body(sheet, Vec3::new(0.0, 0.0, 24.0), CAMERA, Driver::Mind);
        let goal = Vec3::new(600.0, 200.0, 24.0);
        let mut rpg = Rpg::new();
        rpg.on_land = on_land;
        rpg.walk = Some(goal);
        for tick in 1..=4 * rate.hz() {
            let p = zone.player(me).unwrap();
            let (mover, sheet) = (p.mover, p.sheet.clone());
            let f = rpg.frame(
                &world,
                &sheet,
                &mover,
                &[],
                Hands::default(),
                CAMERA,
                tick,
                rate.hz(),
            );
            let input = Input {
                yaw: CAMERA,
                forward: f.forward,
                side: f.side,
                ..Input::default()
            };
            zone.drive(me, input);
            zone.step(&world);
        }
        let at = zone.player(me).unwrap().mover.mv.origin;
        ((at - goal).truncate().length(), rpg.walk, rpg.nav.is_some())
    };
    // (The body is let go within 24 units of the goal and slides to a stand past it.)
    let (left, still_walking, grid) = walk(true);
    assert!(left <= 48.0, "{left} units from the goal");
    assert_eq!((still_walking, grid), (None, false));
    let (on_a_map, still_walking, grid) = walk(false);
    assert!((on_a_map - left).abs() <= 8.0, "{on_a_map} and {left}");
    assert_eq!((still_walking, grid), (None, true));
}

/// Review RV1, finding 4: a click on the ground behind a wall. On a map the walk ends: the
/// body goes round the wall, or the walk is given up. On a land, where the walk goes
/// straight at its goal, the body pressed on the wall for as long as nobody clicked again;
/// now the walk is given up once the body has stood a second short of its goal.
#[test]
fn a_walk_at_a_wall_ends_on_a_land_as_it_ends_on_a_map() {
    let rate = TickRate::COMBAT;
    // A wall 1,200 units long across the way, 300 units ahead; the goal 300 behind it.
    let mut world = BoxWorld::floor();
    world.push(
        Vec3::new(300.0, -600.0, 0.0),
        Vec3::new(332.0, 600.0, 200.0),
    );
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("the content");
    let walk = |on_land: bool| {
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let sheet = soldier(&pack, "sword");
        let me = zone.add_body(sheet, Vec3::new(0.0, 0.0, 24.0), CAMERA, Driver::Mind);
        let goal = Vec3::new(600.0, 0.0, 24.0);
        let mut rpg = Rpg::new();
        rpg.on_land = on_land;
        rpg.walk = Some(goal);
        let mut pressed = 0;
        for tick in 1..=20 * rate.hz() {
            let p = zone.player(me).unwrap();
            let (mover, sheet) = (p.mover, p.sheet.clone());
            let f = rpg.frame(
                &world,
                &sheet,
                &mover,
                &[],
                Hands::default(),
                CAMERA,
                tick,
                rate.hz(),
            );
            pressed += (f.forward != 0.0 || f.side != 0.0) as u32;
            let input = Input {
                yaw: CAMERA,
                forward: f.forward,
                side: f.side,
                ..Input::default()
            };
            zone.drive(me, input);
            zone.step(&world);
        }
        (rpg.walk, pressed as f32 / rate.hz() as f32)
    };
    let (still, _) = walk(false);
    assert_eq!(still, None, "on a map the walk ends");
    let (still, secs) = walk(true);
    assert_eq!(still, None, "on a land the walk ends");
    // About a second to the wall and one standing at it.
    assert!(secs < 3.0, "the keys were pressed for {secs:.1} s of 20");
}

#[test]
fn blows_land_from_wherever_the_walk_up_ended() {
    let mut world = BoxWorld { solids: Vec::new() };
    world.push(
        Vec3::new(-300.0, -300.0, -64.0),
        Vec3::new(300.0, 300.0, 0.0),
    );
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("the content");
    const BLOWS: u32 = 4;
    let mut beside = Vec::new();
    for (weapon, off) in [("sword", 200.0), ("dagger", 200.0), ("dagger", 50.0)] {
        for deg in (0..360).step_by(3) {
            let way = Vec3::from((glam::Vec2::from_angle((deg as f32).to_radians()), 0.0));
            let camera = deg as f32 + 170.0;
            let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
            let start = Vec3::new(0.0, 0.0, 24.0);
            let me = zone.add_body(soldier(&pack, weapon), start, camera, Driver::Mind);
            let foe = Sheet::new(pack.build("ironclad").unwrap().clone(), &pack, 2);
            let foe = zone.add_body(foe, start + way * off, 0.0, Driver::Mind);
            let mut rpg = Rpg::new();
            rpg.target = Some(foe);
            let (mut pressed, mut landed, mut idle) = (0, 0, 0);
            for tick in 1..=12 * rate.hz() {
                let p = zone.player(foe).unwrap();
                let bodies = [Body {
                    id: foe,
                    origin: p.mover.mv.origin,
                    frame: p.frame(),
                    crouched: false,
                    enemy: true,
                    unhurt: false,
                }];
                let p = zone.player(me).unwrap();
                let (mover, sheet) = (p.mover, p.sheet.clone());
                let busy = mover.script.is_some() || rpg.act.is_some();
                idle = if busy { 0 } else { idle + 1 };
                if pressed < BLOWS && (pressed == 0 || idle > 20) {
                    rpg.ask(Act::Primary);
                    pressed += 1;
                    idle = 0;
                }
                let still = Hands::default();
                let f = rpg.frame(
                    &world,
                    &sheet,
                    &mover,
                    &bodies,
                    still,
                    camera,
                    tick,
                    rate.hz(),
                );
                let input = Input {
                    buttons: f.buttons,
                    yaw: camera,
                    forward: f.forward,
                    side: f.side,
                    ability: f.ability,
                    target: f.target,
                    ..Input::default()
                };
                zone.drive(me, input);
                zone.step(&world);
                for e in std::mem::take(&mut zone.events) {
                    if let ZoneEvent::Hit { attacker, .. } = e {
                        landed += u32::from(attacker == me);
                    }
                }
            }
            if landed != BLOWS {
                beside.push((weapon, off, deg, landed));
            }
        }
    }
    assert!(beside.is_empty(), "{} of 360: {beside:?}", beside.len());
}
