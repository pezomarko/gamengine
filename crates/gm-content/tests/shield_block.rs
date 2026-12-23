//! The three shields on the shipped content (GEAR.md 7): what a worn shield's block costs
//! the weakest arm that may lift one. The arena's presets fight in nothing and block with
//! the verb's own cost, so no gate there sees these numbers (MATRIX.md 24, 2026-12-23).

use std::path::Path;

use glam::Vec3;
use gm_content::looks::Looks;
use gm_content::worn::worn_of;
use gm_core::build::{Build, ContentPack};
use gm_core::collide::BoxWorld;
use gm_core::matrix::Aspects;
use gm_core::sim::{HitKind, Input, Spawn, Zone, ZoneEvent, buttons};
use gm_core::tick::TickRate;
use gm_core::vocab::{EntityId, Mode};

const RATE: TickRate = TickRate::COMBAT;
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
/// From one press of the sword to the next, ms: past the recovery (510) and the chain's
/// window (400), so that every blow is the first stage (the third knocks a blocker down).
const CADENCE_MS: u32 = 950;

/// What came of the blows, in order.
struct Told {
    /// The blows that reached it, blocked or not.
    landed: usize,
    /// Which of them first broke the guard.
    broke_at: Option<usize>,
    stamina: f32,
}

/// A Brute on its floors behind `shield`, its back to a wall; a sword and a greatsword
/// before it. Three blows of the sword at its cadence, then the heavy one, pressed
/// `heavy_after_ms` after the third press.
fn three_blows_and_a_heavy_one(shield: &str, heavy_after_ms: u32) -> Told {
    let dir = Path::new(DIR);
    let pack: ContentPack = gm_content::load_dir(dir, RATE).expect("content");
    let looks = Looks::load_dir(dir).expect("looks");
    let body = pack.body("brute").expect("the Brute");
    let floors = pack.bodies[body as usize].floors;
    let brute =
        Build::of_body(&pack, body, Mode::Action, floors, Aspects::NONE, Vec::new()).unwrap();
    brute.validate(&pack).expect("a player can be this");
    let mut templates = vec![String::new(); 6];
    templates[0] = "sword".into();
    templates[1] = shield.into();
    let worn = worn_of(&looks, &pack, &brute, &templates);
    assert!(worn.block.is_some(), "{shield} brings its own block");

    let mut world = BoxWorld::floor();
    world.push(Vec3::new(17.0, -200.0, 0.0), Vec3::new(60.0, 200.0, 200.0));
    let spawn = Spawn {
        origin: Vec3::new(0.0, 0.0, 24.0),
        yaw: 180.0,
        team: 0,
    };
    let mut zone = Zone::new(RATE, 7, vec![spawn], pack.clone());
    let preset = |name: &str| pack.build(name).expect(name).clone();
    let b = zone.add_player_at(brute, 2, spawn.origin, spawn.yaw);
    zone.set_worn(b, worn);
    let sword = zone.add_player_at(preset("blade"), 1, Vec3::new(-43.0, 25.0, 24.0), -30.0);
    let heavy = zone.add_player_at(preset("ironclad"), 1, Vec3::new(-43.0, -25.0, 24.0), 30.0);

    let raise = RATE.ms_to_ticks(250);
    let cadence = RATE.ms_to_ticks(CADENCE_MS);
    let presses = [raise, raise + cadence, raise + 2 * cadence];
    let press_heavy = presses[2] + RATE.ms_to_ticks(heavy_after_ms);
    let mut told = Told {
        landed: 0,
        broke_at: None,
        stamina: 0.0,
    };
    for t in 1..=press_heavy + RATE.ms_to_ticks(600) {
        let hold = |yaw: f32, buttons: u16| Input {
            yaw,
            buttons,
            ..Input::default()
        };
        let press = |on: bool| if on { buttons::PRIMARY } else { 0 };
        let inputs: [(EntityId, Input); 3] = [
            (b, hold(180.0, buttons::GUARD)),
            (sword, hold(-30.0, press(presses.contains(&t)))),
            (heavy, hold(30.0, press(t == press_heavy))),
        ];
        for (id, input) in inputs {
            zone.queue_input(id, t, input, 0);
        }
        zone.step(&world);
        for e in &zone.events {
            match e {
                ZoneEvent::Hit {
                    target,
                    kind: HitKind::Melee,
                    ..
                } if *target == b => told.landed += 1,
                ZoneEvent::GuardBroken { defender, .. } if *defender == b => {
                    told.broke_at.get_or_insert(told.landed);
                }
                _ => {}
            }
        }
        zone.events.clear();
    }
    told.stamina = zone.player(b).unwrap().mover.stamina;
    told
}

/// No guard breaks behind any of the three. The tower shield asks the breath the test below
/// is about before the heavy blow; the other two take it on the heels of the third.
#[test]
fn a_floor_body_blocks_three_blows_and_a_heavy_one_behind_each_shield() {
    for (shield, heavy_after_ms) in [("shield", 300), ("buckler", 300), ("tower_shield", 2000)] {
        let told = three_blows_and_a_heavy_one(shield, heavy_after_ms);
        assert_eq!(told.landed, 4, "{shield}: four blows reached it");
        assert_eq!(told.broke_at, None, "{shield}: broken by this blow");
        assert!(told.stamina > 0.0, "{shield}: {} ST left", told.stamina);
    }
}

/// The tower shield's price at the floor: three blows and a heavy one cost 3 x 2 + 4 = 10
/// ST and a Brute on its floors has 9.6 (the sheet rounds it to 10), so a heavy blow on the
/// heels of the third breaks it. One second and a half between the presses and it holds.
#[test]
fn a_tower_shield_on_a_floor_body_breaks_on_a_heavy_blow_without_a_breath() {
    let told = three_blows_and_a_heavy_one("tower_shield", 300);
    assert_eq!((told.landed, told.broke_at), (4, Some(4)));
}
