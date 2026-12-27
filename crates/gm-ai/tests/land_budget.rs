//! The one budget of search nodes a tick on land (review RV6, 7; the reviewer's test): a camp of
//! five and a foe who paces behind a wall that a way leads round. The minds think from another
//! one each tick, so that the same ones are not the last every tick; here nothing is starved,
//! nothing gives up, nothing is held back, and the camp stops at its tethers.
//! (The fixture is `land_minds_cost.rs`'s.)

use glam::{Vec2, Vec3};
use gm_ai::director::{CreatureSpawn, Director, LandGrid};
use gm_core::build::ContentPack;
use gm_core::sim::{Driver, Input, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_land::{Ground, LandWorld, Tile};
use std::path::Path;
use std::sync::OnceLock;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const RATE: TickRate = TickRate::COMBAT;
/// Two by two tiles of 4,096 units (128 cells) a side: 65,536 cells, a tile of the real
/// land's (8,192 units) in all.
const SIDE: u32 = 4096;
const SPACING: u32 = 64;
/// The ledge: level ground 160 units over the land's, its sides one spacing wide (68
/// degrees), its top 640 units a side, east of the camp.
const LEDGE: [i64; 4] = [4608, 3648, 4672, 4544];
const UP: i32 = 160;

fn height(x: i64, y: i64) -> i32 {
    let on = x >= LEDGE[0] && x <= LEDGE[2] && y >= LEDGE[1] && y <= LEDGE[3];
    4 * (64 + if on { UP } else { 0 })
}

fn world() -> &'static LandWorld {
    static WORLD: OnceLock<LandWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let mut tiles = Vec::new();
        for row in 0..2 {
            for column in 0..2 {
                tiles.push(Tile::from_fn([column, row], SIDE, SPACING, height).unwrap());
            }
        }
        LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
    })
}

fn ground_z(p: Vec2) -> f32 {
    world().ground_at(p.x, p.y).unwrap().height
}

fn content() -> ContentPack {
    gm_content::load_dir(Path::new(CONTENT), RATE).expect("content")
}

fn post(creature: &str, encounter: &str, at: Vec2, yaw: f32) -> CreatureSpawn {
    CreatureSpawn {
        creature: creature.into(),
        encounter: encounter.into(),
        origin: at.extend(ground_z(at) + 40.0),
        yaw,
    }
}

/// The camp of `minds_on_land.rs`: a sentinel, two cutthroats, two venomers.
fn camp(name: &str, middle: Vec2) -> Vec<CreatureSpawn> {
    vec![
        post("sentinel", name, middle, 0.0),
        post("cutthroat", name, middle + Vec2::new(224.0, 0.0), 0.0),
        post("cutthroat", name, middle + Vec2::new(-224.0, 0.0), 180.0),
        post("venomer", name, middle + Vec2::new(0.0, 224.0), 90.0),
        post("venomer", name, middle + Vec2::new(0.0, -224.0), 270.0),
    ]
}

fn soldier(zone: &mut Zone, at: Vec2, yaw: f32) -> EntityId {
    let build = zone.content.build("blade").unwrap().clone();
    let start = at.extend(ground_z(at) + 40.0);
    let probe = zone.add_player_at(build, 0, start, yaw);
    let sheet = zone.remove_player(probe).unwrap().sheet;
    let id = zone.add_body(sheet, start, yaw, Driver::Mind);
    zone.set_unhurt(id, true);
    id
}

fn tick(zone: &mut Zone, director: &mut Director, body: EntityId, yaw: f32) {
    zone.drive(
        body,
        Input {
            yaw,
            ..Input::default()
        },
    );
    director.pre_step(zone, world());
    zone.step(world());
    let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
    director.post_step(zone, world(), &events);
}

/// A wall 128 units thick and 896 long (the ledge's rise, no body walks up it) stands 500
/// units east of the camp's middle; a way leads round either end. The foe pulls the camp,
/// then paces north and south behind the wall at a run for ten seconds.
#[test]
fn a_camp_whose_foe_paces_behind_a_wall_is_never_starved() {
    let middle = Vec2::new(4096.0, 4096.0);
    let (mut zone, mut director) = {
        let mut zone = Zone::new(RATE, 1, vec![], content());
        let ground = |x: f32, y: f32| world().ground_at(x, y).map(|g| g.height);
        let grid = LandGrid::new(SIDE, Vec::new(), Box::new(ground)).unwrap();
        let director =
            Director::on_land(&mut zone, world(), "cost", grid, &camp("camp", middle), 7);
        (zone, director)
    };
    let ids: Vec<EntityId> = director
        .creatures_of(&zone, "camp")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let body = soldier(&mut zone, Vec2::new(4480.0, 4096.0), 180.0);
    let hz = RATE.hz();
    for _ in 0..hz * 2 {
        tick(&mut zone, &mut director, body, 180.0);
        if ids
            .iter()
            .all(|id| director.creature_target(*id) == Some(body))
        {
            break;
        }
    }
    let before = director.land().unwrap().stats;
    let x = 4900.0;
    let (mut y, mut dir) = (4096.0f32, 1.0f32);
    let mut nearest = vec![f32::MAX; ids.len()];
    let mut at_wall = vec![0u32; ids.len()];
    let mut busy = 0u32;
    for t in 0..hz * 10 {
        y += dir * 306.0 / hz as f32;
        if !(3900.0..=4300.0).contains(&y) {
            dir = -dir;
        }
        let at = Vec3::new(x, y, ground_z(Vec2::new(x, y)) + 25.0);
        zone.put_at(body, at, 180.0);
        let s0 = director.land().unwrap().stats;
        tick(&mut zone, &mut director, body, 180.0);
        let s1 = director.land().unwrap().stats;
        if s1.held_back > s0.held_back {
            busy += 1;
        }
        for (k, id) in ids.iter().enumerate() {
            let p = zone.player(*id).unwrap();
            let o = p.mover.mv.origin;
            nearest[k] = nearest[k].min((o - at).truncate().length());
            // Against the wall's west face (its foot is at x = 4,544), going nowhere.
            if p.alive
                && o.x > 4480.0
                && o.x < 4560.0
                && p.mover.mv.velocity.truncate().length() < 40.0
            {
                at_wall[k] += 1;
            }
        }
        if t % hz == hz - 1 {
            let places: Vec<String> = ids
                .iter()
                .map(|id| {
                    let o = zone.player(*id).unwrap().mover.mv.origin;
                    format!("{:.0},{:.0}", o.x, o.y)
                })
                .collect();
            println!(
                "  second {:>2}: the foe at {x:.0},{y:.0}; the five at {}",
                t / hz + 1,
                places.join("  ")
            );
        }
    }
    let after = director.land().unwrap().stats;
    let still = ids
        .iter()
        .filter(|id| director.creature_target(**id) == Some(body))
        .count();
    println!(
        "a foe pacing behind a wall, 10 s, budget {} a tick: searches {}, gave up {}, held back {} (in {busy} ticks); nearest each came to him {:?}; ticks each stood against the wall {:?}; {still} of 5 still on him",
        gm_ai::director::MIND_EXPANSIONS,
        after.searches - before.searches,
        after.gave_up - before.gave_up,
        after.held_back - before.held_back,
        nearest.iter().map(|d| d.round()).collect::<Vec<_>>(),
        at_wall,
    );
    assert_eq!(after.gave_up - before.gave_up, 0, "a search gave up");
    assert_eq!(
        after.held_back - before.held_back,
        0,
        "a search was held back"
    );
}
