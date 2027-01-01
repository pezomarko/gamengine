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

/// What one body did on a land: units walked, the highest its feet came over the ground
/// under it, the times it jumped, and where it ended.
struct OnLand {
    gone: f32,
    highest: f32,
    jumps: u32,
    end: Vec3,
}

/// On the court (`gm_bot::court`, a land of the tests' own with the valley's keys), as a
/// zone plays it: strollers from the rest place's spawns and the Gateway's, each by the
/// land's tiles (`Stroll::on_land`), and, when `keeper` names a tile, one keeper of a stall
/// walking from the Gateway to that tile by the same tiles (`world::Grid`, the brain's goal
/// walk). `secs` of the zone's time.
fn on_court(seed: u64, secs: u32, keeper: Option<Vec3>) -> (Vec<OnLand>, Option<OnLand>) {
    use gm_bot::court;
    use gm_bot::world::{Grid, Land, land_grid};
    use gm_core::trace::{CollisionWorld, Hull};
    use std::sync::Arc;

    let rate = TickRate::new(20);
    let dir = court::scratch(&format!("strollers-{seed}-{}", keeper.is_some()));
    let land = Arc::new(Land::new(court::write(&dir).expect("the court")));
    let world = &land.world;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let mut zone = Zone::new(rate, seed, Vec::new(), pack.clone());
    let blade = pack.build("blade").expect("blade").clone();
    let spawns: Vec<Vec3> = world
        .places()
        .iter()
        .filter(|e| e.classname() == "gm_spawn")
        .filter_map(|e| e.origin())
        .collect();
    // The feet's height over the floor under the body; a body put down a unit over it.
    let over = |me: Vec3| {
        let down = world.trace(Hull::Player, me, me - Vec3::Z * 256.0);
        (me - down.end).z
    };
    let floor = |at: Vec3| world.trace(Hull::Player, at, at - Vec3::Z * 256.0).end + Vec3::Z;
    let mut bots: Vec<(EntityId, Brain, Stroll, Vec3, OnLand)> = spawns
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let at = floor(*at);
            let id = zone.add_player_at(blade.clone(), 1, at, 0.0);
            let seed = seed * 100 + i as u64;
            let mut brain = Brain::new(seed, Behaviour::Stroll);
            brain.hz = rate.hz();
            let walk = OnLand {
                gone: 0.0,
                highest: 0.0,
                jumps: 0,
                end: at,
            };
            (id, brain, Stroll::on_land(&land, &pack, seed), at, walk)
        })
        .collect();
    let mut kept = keeper.map(|tile| {
        let from = court::GATEWAY[1];
        let at = from.extend(world.ground_at(from.x, from.y).unwrap().height + 40.0);
        let at = floor(at + Vec3::X * 96.0);
        let id = zone.add_player_at(blade.clone(), 1, at, 0.0);
        let mut brain = Brain::new(seed, Behaviour::Stroll);
        brain.hz = rate.hz();
        brain.goal = Some(tile);
        let grid = Grid::Land(Box::new(land_grid(&land)));
        let walk = OnLand {
            gone: 0.0,
            highest: 0.0,
            jumps: 0,
            end: at,
        };
        (id, brain, grid, gm_ai::Navigator::default(), at, walk)
    });
    for t in 1..=secs * rate.hz() {
        for (id, brain, stroll, last, walk) in &mut bots {
            let p = zone.player(*id).expect("player");
            let me = p.mover.mv.origin;
            walk.gone += (me - *last).truncate().length();
            walk.highest = walk.highest.max(over(me));
            walk.end = me;
            *last = me;
            brain.stride = Some(stroll.step(world, me, brain.yaw(), t, rate.hz()));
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
            walk.jumps += (input.buttons & buttons::JUMP != 0) as u32;
            zone.queue_input(*id, t, input, 0);
        }
        if let Some((id, brain, grid, navigator, last, walk)) = &mut kept {
            let p = zone.player(*id).expect("player");
            let me = p.mover.mv.origin;
            walk.gone += (me - *last).truncate().length();
            walk.highest = walk.highest.max(over(me));
            walk.end = me;
            *last = me;
            let goal = brain.goal.expect("its tile");
            let steer = grid.walk(world, |nav, _| {
                navigator.steer(nav, world, me, goal, 12.0, t, rate.hz())
            });
            brain.toward = Some(steer.toward);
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
            walk.jumps += (input.buttons & buttons::JUMP != 0) as u32;
            zone.queue_input(*id, t, input, 0);
        }
        zone.step(world);
        zone.events.clear();
    }
    let _ = std::fs::remove_dir_all(&dir);
    (bots.into_iter().map(|b| b.4).collect(), kept.map(|k| k.5))
}

#[test]
fn a_stroller_keeps_its_feet_on_a_land_s_ground_and_gets_about() {
    for seed in 1..=2 {
        let (walks, _) = on_court(seed, 60, None);
        assert_eq!(walks.len(), 6);
        for (n, w) in walks.iter().enumerate() {
            println!(
                "seed {seed} stroller {n}: {:.0} u, feet {:.1} over the ground at most, {} jumps",
                w.gone, w.highest, w.jumps
            );
            assert!(w.jumps == 0 && w.highest <= STEP, "a stroller hopped");
            assert!(w.gone > 600.0, "a stroller stood about: {:.0} u", w.gone);
        }
    }
}

/// A keeper of a stall on open ground (brain.rs's goal walk, re-checked off the Town's
/// streets): from the Gateway to its tile in the court's market, some 2,500 units away
/// round a house, by the land's tiles; it gets there in 45 s of the zone's time and never
/// hops.
#[test]
fn a_keeper_walks_a_land_to_its_stall_by_its_tiles() {
    use gm_bot::court;
    let tile = court::STALLS + glam::Vec2::new(320.0, 320.0);
    let dir = court::scratch("keeper-tile");
    let world = court::write(&dir).expect("the court");
    let tile = tile.extend(world.ground_at(tile.x, tile.y).unwrap().height + 24.0);
    let _ = std::fs::remove_dir_all(&dir);
    let (_, kept) = on_court(3, 45, Some(tile));
    let k = kept.expect("the keeper");
    let left = (k.end - tile).truncate().length();
    println!(
        "keeper: {:.0} u walked, {left:.0} u from its tile, feet {:.1} up at most, {} jumps",
        k.gone, k.highest, k.jumps
    );
    assert!(left < 24.0, "it is {left:.0} u from its tile");
    assert!(k.jumps == 0 && k.highest <= STEP, "it hopped");
}
