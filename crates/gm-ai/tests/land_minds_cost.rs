//! What the minds of a camp on land cost a tick when the body they fight stands where no way
//! leads (a ledge: a floor of its own, a rise no body walks up), and what a body's tiles cost
//! when it comes back near a mind (review RV2, F2 and F4, 2026-12-26). All the minds' searches
//! of a tick share one budget (`MIND_EXPANSIONS`), and a search that gave up is not made
//! again from near there for the same goal for a while (`GAVE_UP_MS`).
//!
//! The ledge is a measurement: run it in a release build,
//! `cargo test --release -p gm-ai --test land_minds_cost -- --nocapture --ignored`.

use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use glam::{Vec2, Vec3};
use gm_ai::director::{CreatureSpawn, Director, DirectorEvent, LandGrid};
use gm_core::build::ContentPack;
use gm_core::sim::{Driver, Input, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_land::{Ground, LandWorld, Tile};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const RATE: TickRate = TickRate::COMBAT;
/// Two by two tiles of 4,096 units (128 cells) a side: 65,536 cells, a tile of the real
/// land's (8,192 units) in all.
const SIDE: u32 = 4096;
const SPACING: u32 = 64;
/// The ledge: level ground 160 units over the land's, its sides one spacing wide (68
/// degrees), its top 640 units a side, east of the camp.
const LEDGE: [i64; 4] = [4672, 3776, 5312, 4416];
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

/// One tick; how long the minds thought.
fn tick(zone: &mut Zone, director: &mut Director, body: EntityId, yaw: f32) -> Duration {
    zone.drive(
        body,
        Input {
            yaw,
            ..Input::default()
        },
    );
    let started = Instant::now();
    director.pre_step(zone, world());
    let thought = started.elapsed();
    zone.step(world());
    let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
    director.post_step(zone, world(), &events);
    thought
}

/// The camp pulled by a soldier 160 units east of its east cutthroat, who then stands for
/// ten seconds at `stand`: the minds' time a tick, their searches, those that gave up.
fn measure(label: &str, stand: Vec3) {
    let middle = Vec2::new(4096.0, 4096.0);
    let (mut zone, mut director) = {
        let mut zone = Zone::new(RATE, 1, vec![], content());
        let ground = |x: f32, y: f32| world().ground_at(x, y).map(|g| g.height);
        let grid = LandGrid::new(SIDE, Vec::new(), Box::new(ground)).unwrap();
        let director =
            Director::on_land(&mut zone, world(), "cost", grid, &camp("camp", middle), 7);
        (zone, director)
    };
    let (held, bytes) = director.land().unwrap().held();
    let ids: Vec<EntityId> = director
        .creatures_of(&zone, "camp")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let body = soldier(&mut zone, Vec2::new(4480.0, 4096.0), 180.0);
    let hz = RATE.hz();
    // Until all five have turned on him (a camp answers as one), two seconds at most.
    for _ in 0..hz * 2 {
        tick(&mut zone, &mut director, body, 180.0);
        if ids
            .iter()
            .all(|id| director.creature_target(*id) == Some(body))
        {
            break;
        }
    }
    let pulled = ids
        .iter()
        .filter(|id| director.creature_target(**id) == Some(body))
        .count();
    director.events.clear();
    let before = director.land().unwrap().stats;
    zone.put_at(body, stand, 180.0);
    let mut times: Vec<Duration> = Vec::new();
    let mut resets = 0;
    let mut busiest = (0u64, Duration::ZERO);
    for _ in 0..hz * 10 {
        let s0 = director.land().unwrap().stats.searches;
        let t = tick(&mut zone, &mut director, body, 180.0);
        let made = director.land().unwrap().stats.searches - s0;
        if t > busiest.1 {
            busiest = (made, t);
        }
        times.push(t);
        resets += director
            .events
            .drain(..)
            .filter(|e| matches!(e, DirectorEvent::Encounter { .. }))
            .count();
    }
    let after = director.land().unwrap().stats;
    let period = Duration::from_micros(1_000_000 / u64::from(hz));
    let total: Duration = times.iter().sum();
    let mut sorted = times.clone();
    sorted.sort();
    let over = times.iter().filter(|t| **t > period).count();
    let still = ids
        .iter()
        .filter(|id| director.creature_target(**id) == Some(body))
        .count();
    println!(
        "{label}: {held} tiles ({:.1} MB) held; {pulled} of 5 pulled; the body at {stand}; over \
         10 s ({} ticks): searches {}, gave up {}, held back {}, unheld {}; the minds' time a tick: median \
         {:.0} us, 99th {:.0} us, most {:.1} ms (a tick of {} searches), all {:.0} ms; {over} \
         ticks' minds alone took longer than the period ({:.1} ms); encounter events {resets}; \
         {still} of 5 still on him",
        bytes as f64 / 1048576.0,
        times.len(),
        after.searches - before.searches,
        after.gave_up - before.gave_up,
        after.held_back - before.held_back,
        after.unheld - before.unheld,
        sorted[sorted.len() / 2].as_secs_f64() * 1e6,
        sorted[sorted.len() * 99 / 100].as_secs_f64() * 1e6,
        busiest.1.as_secs_f64() * 1e3,
        busiest.0,
        total.as_secs_f64() * 1e3,
        period.as_secs_f64() * 1e3,
    );
}

#[test]
#[ignore = "a measurement: run in a release build"]
fn a_body_on_a_ledge_costs_the_minds_no_more_than_their_budget_a_tick() {
    // On the ground beside the ledge, 100 units from where it stood: a way leads there.
    measure(
        "on the ground",
        Vec3::new(4560.0, 4096.0, ground_z(Vec2::new(4560.0, 4096.0)) + 25.0),
    );
    // On the ledge, 48 units from its west edge: a floor, and no way up to it.
    let top = Vec2::new(4720.0, 4096.0);
    assert_eq!(ground_z(top), (64 + UP) as f32);
    measure("on the ledge", top.extend(ground_z(top) + 25.0));
}

/// A tile built for a body near a mind was dropped the second the body was no longer near, and
/// built again, inside a tick, when it came back (review RV2, F4): a traveller who paces at
/// the edge of a creature's sight made the zone flood the same tile over and over (a fifth of
/// a second each on the real land, for everybody). It is kept for a minute now.
#[test]
fn a_tile_built_for_a_body_is_not_built_again_when_the_body_comes_back() {
    // A sentinel (sight 700, leash 900) 1,200 units west of the land's east edge of tiles
    // (x = 8,192 is no edge here: the land is four tiles wide below).
    static WIDE: OnceLock<LandWorld> = OnceLock::new();
    let wide = WIDE.get_or_init(|| {
        let mut tiles = Vec::new();
        for row in 0..2 {
            for column in 0..4 {
                tiles.push(Tile::from_fn([column, row], SIDE, SPACING, |_, _| 4 * 64).unwrap());
            }
        }
        LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
    });
    let home = Vec2::new(6992.0, 2048.0);
    let mut zone = Zone::new(RATE, 1, vec![], content());
    let ground = |x: f32, y: f32| wide.ground_at(x, y).map(|g| g.height);
    let grid = LandGrid::new(SIDE, Vec::new(), Box::new(ground)).unwrap();
    let posts = [CreatureSpawn {
        creature: "sentinel".into(),
        encounter: "lone".into(),
        origin: home.extend(64.0 + 40.0),
        yaw: 0.0,
    }];
    let mut director = Director::on_land(&mut zone, wide, "cost", grid, &posts, 7);
    let at_start = director.land().unwrap().tiles().stats().built;
    // The traveller: 900 units east of the sentinel (out of its sight, within its sight and
    // the chase's margin), then 4,000 units away, five times, a little over a second each.
    let near = Vec3::new(home.x + 900.0, home.y, 64.0 + 25.0);
    let far = Vec3::new(home.x - 4000.0, home.y, 64.0 + 25.0);
    let build = zone.content.build("blade").unwrap().clone();
    let probe = zone.add_player_at(build, 0, far, 0.0);
    let sheet = zone.remove_player(probe).unwrap().sheet;
    let body = zone.add_body(sheet, far, 0.0, Driver::Mind);
    zone.set_unhurt(body, true);
    let mut built = Vec::new();
    for _ in 0..5 {
        for at in [near, far] {
            zone.put_at(body, at, 0.0);
            for _ in 0..RATE.hz() + 8 {
                zone.drive(body, Input::default());
                director.pre_step(&mut zone, wide);
                zone.step(wide);
                let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
                director.post_step(&mut zone, wide, &events);
            }
        }
        built.push(director.land().unwrap().tiles().stats().built - at_start);
    }
    let grid = director.land().unwrap();
    println!(
        "the posts' tiles: {at_start}; tiles built in renewals after each of five visits: \
         {built:?}; dropped {}; the longest renewal {:.0} ms (a tile of {SIDE} units; the real \
         land's are 8,192)",
        grid.tiles().stats().dropped,
        grid.stats.renew_max_ms
    );
    assert!(
        director
            .creature_target(director.creatures_of(&zone, "lone")[0].0)
            .is_none()
    );
    assert_eq!(
        built[4], built[0],
        "the same tile was built again at every visit: {built:?}"
    );
}

/// A renewal reads the bodies of its own tick (review RV6, 8): a body that comes near a camp in
/// the tick a renewal is due is held for in that renewal, not a second later.
#[test]
fn a_renewal_holds_for_a_body_that_came_in_its_own_tick() {
    let middle = Vec2::new(4096.0, 4096.0);
    let mut zone = Zone::new(RATE, 1, vec![], content());
    let ground = |x: f32, y: f32| world().ground_at(x, y).map(|g| g.height);
    let grid = LandGrid::new(SIDE, Vec::new(), Box::new(ground)).unwrap();
    let mut director =
        Director::on_land(&mut zone, world(), "cost", grid, &camp("camp", middle), 7);
    // Ticks with nobody near until the next renewal is due (the first is at the first tick).
    let mut ticks = 0;
    while ticks < 1 || !director.renewal_due(&zone) {
        director.pre_step(&mut zone, world());
        zone.step(world());
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        director.post_step(&mut zone, world(), &events);
        ticks += 1;
        assert!(ticks < 4 * RATE.hz(), "no renewal came due");
    }
    soldier(&mut zone, middle + Vec2::new(400.0, 0.0), 180.0);
    director.renew_tiles(&zone, world());
    let stats = director.land().unwrap().stats;
    println!(
        "after {ticks} ticks: renewals {}, bodies held {}",
        stats.renewals, stats.bodies_held
    );
    assert_eq!(stats.bodies_held, 1, "the body that came this tick");
    assert!(!director.renewal_due(&zone), "the renewal was made");
}
