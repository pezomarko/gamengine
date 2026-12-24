//! Strollers in the town as a zone plays them: the brain, the legs, the movement and the
//! bodies in each other's way. A townsman out for a walk keeps his feet on the ground.

use std::path::Path;

use glam::Vec3;
use gm_bot::stroll::Stroll;
use gm_bot::{Behaviour, Brain, View};
use gm_bsp::Bsp;
use gm_core::sim::{Zone, buttons};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

const MAP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/town.bsp"
);
const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
/// The highest a stroller's feet come: a kerb, the altar's step. (A body walks up 18
/// without a jump: a bench is 16, and from it a table 25.)
const STEP: f32 = 12.0;
/// A standing body's middle over its feet.
const FEET: f32 = 24.0;

/// Where `play.sh` stands its four, and two of the Yard's first spawns.
const HOMES: [(f32, f32); 6] = [
    (-220.0, 120.0),
    (200.0, 220.0),
    (-160.0, -300.0),
    (300.0, -160.0),
    (0.0, -1632.0),
    (-128.0, -1600.0),
];
/// People who stand where they are: one by the well, one inside the arch's mouth.
const STANDING: [(f32, f32); 2] = [(120.0, -200.0), (0.0, -400.0)];

/// What one stroller did: units walked, the highest its feet were, the times it jumped.
struct Walk {
    gone: f32,
    highest: f32,
    jumps: Vec<(u32, Vec3)>,
}

fn walk(seed: u64, secs: u32) -> Vec<Walk> {
    let rate = TickRate::new(20);
    let bsp = Bsp::load(Path::new(MAP)).expect("town built");
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let mut zone = Zone::new(rate, seed, Vec::new(), pack.clone());
    let blade = pack.build("blade").expect("blade").clone();
    let stand = |zone: &mut Zone, (x, y): (f32, f32)| {
        zone.add_player_at(blade.clone(), 1, Vec3::new(x, y, FEET + 1.0), 0.0)
    };
    for at in STANDING {
        stand(&mut zone, at);
    }
    let mut bots: Vec<(EntityId, Brain, Stroll, Vec3, Walk)> = HOMES
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let id = stand(&mut zone, *at);
            let seed = seed * 100 + i as u64;
            let mut brain = Brain::new(seed, Behaviour::Stroll);
            brain.hz = rate.hz();
            let walk = Walk {
                gone: 0.0,
                highest: 0.0,
                jumps: Vec::new(),
            };
            let home = Vec3::new(at.0, at.1, FEET);
            (id, brain, Stroll::new(&bsp, &pack, seed), home, walk)
        })
        .collect();
    for t in 1..=secs * rate.hz() {
        for (id, brain, stroll, last, walk) in &mut bots {
            let p = zone.player(*id).expect("player");
            let me = p.mover.mv.origin;
            walk.gone += (me - *last).truncate().length();
            walk.highest = walk.highest.max(me.z - FEET);
            *last = me;
            brain.stride = Some(stroll.step(&bsp, me, brain.yaw(), t, rate.hz()));
            let input = brain.think(&View {
                me: &p.mover,
                kit: &p.sheet.kit,
                frame: p.sheet.build.frame,
                team: 1,
                alive: p.alive,
                health: p.health,
                others: &[],
                tick: t,
            });
            if input.buttons & buttons::JUMP != 0 {
                walk.jumps.push((t, me));
            }
            zone.queue_input(*id, t, input, 0);
        }
        zone.step(&bsp);
        zone.events.clear();
    }
    bots.into_iter().map(|b| b.4).collect()
}

#[test]
fn a_stroller_keeps_its_feet_on_the_ground_and_gets_about() {
    let seeds = std::env::var("STROLL_SEEDS").map_or(6, |v| v.parse().expect("a number"));
    for seed in 1..=seeds {
        for (n, w) in walk(seed, 60).into_iter().enumerate() {
            println!(
                "seed {seed} from {:?}: {:.0} u, feet {:.1} up at most, jumps {:?}",
                HOMES[n], w.gone, w.highest, w.jumps
            );
            assert!(w.jumps.is_empty() && w.highest <= STEP, "a stroller hopped");
            assert!(w.gone > 600.0, "a stroller stood about: {:.0} u", w.gone);
        }
    }
}
