//! What the minds of a camp on land cost a tick when the body they fight stands where no way
//! leads (a ledge: a floor of its own, a rise no body walks up), and what a body's tiles cost
//! when it comes back near a mind (review RV2, F2 and F4, 2026-12-26). All the minds' searches
//! of a tick share one budget (`MIND_EXPANSIONS`), and a search that gave up is not made
//! again from near there for the same goal for a while (`GAVE_UP_MS`).
//!
//! The ledge is a measurement: run it in a release build,
//! `cargo test --release -p gm-ai --test land_minds_cost -- --nocapture --ignored`.
//!
//! So is the valley with sixteen lent squads (COMPANIONS.md 3.4 and 14, 2026-12-27, package
//! K15): `GM_LAND=DIR` (the first build, `gm-tools land build first --out DIR`), `GM_SECS`
//! (120), `cargo test --release -p gm-ai --test land_minds_cost sixteen -- --nocapture
//! --ignored`; and with sixty-four (`sixty_four`, package K16). Since K16 the director's
//! renewals build their tiles on a worker, as a zone's do; `GM_TILES_INLINE=1` builds them on
//! the tick's thread instead, as every renewal did before K16 (a renewal later, the same
//! tiles: docs/WORLD.md 7, "As built: tiles built off the tick's thread").

mod common;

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

/// Sixteen bound commanders with the lent squad in Monastery Valley, as a zone on the first
/// build would hold them (COMPANIONS.md 3.4; the numbers in COMPANIONS.md 14, "Sixteen lent
/// squads in the valley"): six at Orchard Wood's goal, five at Ridge Wood's, five at the
/// Spring's, each a bound Soldier with the Dungeon's three, played by the raider brain from its
/// own fight's goal (its own tiles, as a bot walks them), against every post of the valley's
/// zone of the land. Counted a tick: the director (the renewal of its tiles, the minds' pre-
/// and post-step) and the zone's step; the commanders' brains are not counted (a zone's
/// commanders are clients). Against budgets.toml `[companions]`: `max_mind_us` 25 a mind, the
/// worst five seconds, and `max_tick_p99_us` 4,000. It prints and judges nothing.
#[test]
#[ignore = "a measurement: needs the first build in GM_LAND; run in a release build"]
fn sixteen_lent_squads_in_the_valley() {
    lent_squads("sixteen", [("orchard", 6), ("ridge", 5), ("spring", 5)]);
}

/// The same with sixty-four commanders (package K16): 22 at Orchard Wood's goal, 21 at Ridge
/// Wood's, 21 at the Spring's, in rings round each goal.
#[test]
#[ignore = "a measurement: needs the first build in GM_LAND; run in a release build"]
fn sixty_four_lent_squads_in_the_valley() {
    lent_squads(
        "sixty-four",
        [("orchard", 22), ("ridge", 21), ("spring", 21)],
    );
}

/// The same with thirty-two, the most the journey's stack lends at once (`--lend-most 32`,
/// COMPANIONS.md 3.4): 11 at Orchard Wood's goal, 11 at Ridge Wood's, 10 at the Spring's.
#[test]
#[ignore = "a measurement: needs the first build in GM_LAND; run in a release build"]
fn thirty_two_lent_squads_in_the_valley() {
    lent_squads(
        "thirty-two",
        [("orchard", 11), ("ridge", 11), ("spring", 10)],
    );
}

/// `fights`' commanders (the fight's goal, how many) with the lent squad in the valley: above.
fn lent_squads(label: &str, fights: [(&str, usize); 3]) {
    use gm_ai::director::{CompanionSpec, EncounterState, TileWorker};
    use gm_ai::nav::Nav;
    use gm_ai::nav::tiles::{EDGE_COST, Land, TiledNav, Tiles};
    use gm_ai::view::ZoneView;
    use gm_ai::{BodyKind, Mate, Raider, Request, encounter_base, objectives};
    use gm_core::build::Sheet;
    use gm_core::trace::Hull;

    let dir = std::env::var("GM_LAND").expect("GM_LAND names the first build's directory");
    let secs: u32 = std::env::var("GM_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(120);
    let found = gm_land::LandDir::open(Path::new(&dir)).expect("the land");
    let side = found.manifest.side;
    let world: &'static LandWorld = Box::leak(Box::new(found.world().expect("its world")));
    let pack = content();
    let places = world.places();
    let in_valley = |p: Vec3| {
        world
            .zone_at(p.x, p.y)
            .is_some_and(|z| world.zones()[z.zone].key == "monastery_valley")
    };
    let posts: Vec<CreatureSpawn> = gm_bsp::creature_posts_in(places)
        .into_iter()
        .filter(|p| in_valley(p.origin) && pack.creature(&p.creature).is_some())
        .map(|p| CreatureSpawn {
            creature: p.creature,
            encounter: p.encounter,
            origin: p.origin,
            yaw: p.yaw,
        })
        .collect();
    let goals = gm_bsp::areas::goals_in(places);
    let goal = |key: &str| goals.iter().find(|g| g.key == key).expect(key).origin;
    let seeds: Vec<Vec3> = fights.iter().map(|(f, _)| goal(f)).collect();
    let mut zone = Zone::new(RATE, 1, vec![], pack.clone());
    let ground = move |x: f32, y: f32| world.ground_at(x, y).map(|g| g.height);
    let mut grid = LandGrid::new(side, seeds.clone(), Box::new(ground)).unwrap();
    let inline = std::env::var("GM_TILES_INLINE").is_ok_and(|v| v == "1");
    if !inline {
        let collider: std::sync::Arc<gm_ai::director::Collider> = std::sync::Arc::new(world);
        grid = grid.with_worker(TileWorker::start(collider));
    }
    let started = Instant::now();
    let mut director = Director::on_land(&mut zone, world, "valley", grid, &posts, 7);
    // TB-295: `GM_WALKERS=1` sends three of the brethren (the gardener, the cook, the
    // carpenter) round a square of stops of their own, 12 m a side from the post: a walker's
    // cost, beside the same run without them.
    let walk = std::env::var("GM_WALKERS").unwrap_or_default();
    if walk == "1" || walk == "land" {
        let before = director.land().unwrap().held();
        let on = |p: Vec2| p.extend(world.ground_at(p.x, p.y).map_or(0.0, |g| g.height) + 40.0);
        let square = |post: Vec3| {
            let corners = [(0.0, 0.0), (384.0, 0.0), (384.0, 384.0), (0.0, 384.0)];
            let stop = |(x, y)| gm_ai::director::Stop {
                at: on(post.truncate() + Vec2::new(x, y)),
                yaw: None,
                secs: Some(10),
            };
            corners.map(stop).to_vec()
        };
        let walkers = ["gardener", "cook", "carpenter"];
        // (`GM_WALKERS=land`: the rounds the land's own `stops` give, read as the zone reads
        // them, gm-server's `rounds_of`.)
        let land_stops = |p: &CreatureSpawn| -> Option<Vec<gm_ai::director::Stop>> {
            let e = places.iter().find(|e| {
                e.classname() == "gm_creature"
                    && e.get("creature") == Some(p.creature.as_str())
                    && e.origin() == Some(p.origin)
            })?;
            let post = gm_ai::director::Stop {
                at: p.origin,
                yaw: Some(p.yaw),
                secs: None,
            };
            let more = e.get("stops")?.split(';').filter_map(|t| {
                let n: Vec<f32> = t
                    .split_whitespace()
                    .filter_map(|w| w.parse().ok())
                    .collect();
                (n.len() >= 3).then(|| gm_ai::director::Stop {
                    at: Vec3::new(n[0], n[1], n[2]),
                    yaw: n.get(3).copied(),
                    secs: n.get(4).map(|s| *s as u16),
                })
            });
            Some(std::iter::once(post).chain(more).collect())
        };
        let rounds: Vec<(usize, Vec<gm_ai::director::Stop>)> = posts
            .iter()
            .enumerate()
            .filter_map(|(i, p)| match walk.as_str() {
                "land" => Some((i, land_stops(p)?)),
                _ => walkers
                    .contains(&p.creature.as_str())
                    .then(|| (i, square(p.origin))),
            })
            .collect();
        let n = rounds.len();
        director.walk_rounds(&zone, world, rounds);
        let after = director.land().unwrap().held();
        println!(
            "walkers: {n} rounds; tiles held {before:?} before, {after:?} after (tiles, bytes)"
        );
    }
    let posts_s = started.elapsed().as_secs_f64();
    let (post_tiles, post_bytes) = director.land().unwrap().held();
    let post_built = director.land().unwrap().tiles().stats().built;
    // The commanders' own tiles, as a bot walks them (the harness's rule).
    let own_tiles = Tiles::new(side).unwrap();
    let own_ground = |x: f32, y: f32| world.ground_at(x, y).map(|g| g.height);
    let own = TiledNav {
        tiles: &own_tiles,
        land: Land {
            world,
            ground: &own_ground,
            places: &seeds,
            roads: None,
        },
        edges: EDGE_COST,
    };
    let (build, worn, passed) = common::bound_starter(&pack, "soldier");
    // TB-346: `GM_BY_THE_COOK=1` (with `GM_WALKERS=land`) stands a player in the cloister's
    // screens passage by the kitchen's door for the whole run: the cook walks through the door
    // within her reach, which is when a walker asks whether his body shuts a narrow way.
    if std::env::var("GM_BY_THE_COOK").is_ok_and(|v| v == "1") {
        let sheet = Sheet::wearing(build.clone(), worn.clone(), &pack, 1);
        let by_the_door = Vec3::new(95440.0, 114960.0, 9470.0);
        let spot = zone.spot_near(world, by_the_door, Hull::Player);
        zone.add_body(sheet, spot, 180.0, Driver::Mind);
        println!("a player by the cook's door at {spot}");
    }
    let mut leaders: Vec<(EntityId, Raider)> = Vec::new();
    for (fight, n) in fights {
        let at = goal(fight);
        let fight_posts: Vec<(String, Vec3)> = posts
            .iter()
            .filter(|p| encounter_base(&p.encounter) == fight)
            .map(|p| (p.encounter.clone(), p.origin))
            .collect();
        let middle =
            fight_posts.iter().map(|(_, p)| *p).sum::<Vec3>() / fight_posts.len().max(1) as f32;
        // Eight to a ring round the goal at most (sixteen's are one ring each, as in K15).
        let per_ring = n.min(8);
        for k in 0..n {
            let (ring, place) = (k / per_ring, k % per_ring);
            let turn = std::f32::consts::TAU * (place as f32 + 0.5 * ring as f32) / per_ring as f32;
            let p =
                at.truncate() + Vec2::new(turn.cos(), turn.sin()) * (160.0 + 112.0 * ring as f32);
            let z = world.ground_at(p.x, p.y).map_or(at.z, |g| g.height) + 40.0;
            let spot = zone.spot_near(world, p.extend(z), Hull::Player);
            let to = middle - spot;
            let yaw = to.y.atan2(to.x).to_degrees();
            let sheet = Sheet::wearing(build.clone(), worn.clone(), &pack, 1);
            let id = zone.add_body(sheet.clone(), spot, yaw, Driver::Mind);
            zone.set_worn(id, worn.clone());
            director.set_passed(id, &passed);
            for (i, name) in ["ironclad", "mender", "frostweaver"].iter().enumerate() {
                let spec = CompanionSpec {
                    name: format!("{name}-{i}"),
                    build: pack.build(name).expect(name).clone(),
                    recruit: true,
                    hire: None,
                };
                assert!(director.add_companion(&mut zone, world, id, spec).is_some());
            }
            let mut raider = Raider::new(
                7 ^ u64::from(id),
                &sheet,
                yaw,
                objectives(&own, spot, &fight_posts),
            );
            raider.fights = true;
            leaders.push((id, raider));
        }
    }
    let minds = director.minds();
    let hz = RATE.hz();
    let mut view = ZoneView::default();
    let (mut ticks_minds, mut ticks_step) = (Vec::new(), Vec::new());
    // The ticks a renewal ran in (with `GM_TILES_INLINE=1` those that posted a job built it
    // inside the tick, as every renewal did before K16: WORLD.md 7).
    let mut renewing: Vec<bool> = Vec::new();
    let (mut cleared, mut resets, mut orders) = (Vec::new(), 0, 0);
    // At a zone's pace, a tick every 1/64 s (a tick that runs late is not made up for), so that
    // the worker has the second a renewal gives it, as in a zone; `GM_PACE=0` runs the ticks
    // back to back, as K15's measure did (a second of the zone is then some 60 ms of the
    // clock, shorter than a tile's build, and every renewal waits for the worker).
    let paced = std::env::var("GM_PACE").map_or(true, |v| v != "0");
    let period = Duration::from_micros(1_000_000 / u64::from(hz));
    let mut due = Instant::now();
    for _ in 0..secs * hz {
        if paced {
            due += period;
            let now = Instant::now();
            if due > now {
                std::thread::sleep(due - now);
            } else {
                due = now;
            }
        }
        let kind = |id: EntityId| match director.kind_of(id) {
            BodyKind::Creature { def } => Some(def),
            _ => None,
        };
        view.refresh(&zone, &kind);
        for (leader, raider) in leaders.iter_mut() {
            let leader = *leader;
            let input = match zone.player(leader).filter(|p| p.alive) {
                None => Input::default(),
                Some(_) => {
                    let mates: Vec<Mate> = director
                        .squad(leader)
                        .iter()
                        .enumerate()
                        .map(|(slot, m)| Mate {
                            id: m.id,
                            slot: slot as u8,
                            role: m.role(),
                            attacking: m.mind.attack_order(),
                        })
                        .collect();
                    let nav: &dyn Nav = &own;
                    let s = view.senses(&zone, leader, world, nav).unwrap();
                    let (input, request) = raider.think(&s, &mates);
                    if let Some(Request::Order { slots, order }) = request {
                        let r = director.order_on(&zone, world, leader, slots, order, &|_| true);
                        orders += r.is_ok() as u32;
                    }
                    input
                }
            };
            zone.drive(leader, input);
        }
        let renewals_before = director.land().unwrap().stats.renewals;
        let t0 = Instant::now();
        director.renew_tiles(&zone, world);
        director.pre_step(&mut zone, world);
        let mut thought = t0.elapsed();
        let t1 = Instant::now();
        zone.step(world);
        ticks_step.push(t1.elapsed());
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        let t2 = Instant::now();
        director.post_step(&mut zone, world, &events);
        thought += t2.elapsed();
        ticks_minds.push(thought);
        renewing.push(director.land().unwrap().stats.renewals > renewals_before);
        for e in director.events.drain(..) {
            if let DirectorEvent::Encounter { name, state, .. } = e {
                match state {
                    EncounterState::Cleared { secs } => cleared.push((name, secs)),
                    EncounterState::Reset => resets += 1,
                    EncounterState::Engaged => {}
                }
            }
        }
    }
    let us = |d: &Duration| d.as_secs_f64() * 1e6;
    let stats = |v: &[Duration]| {
        let mut s: Vec<f64> = v.iter().map(us).collect();
        s.sort_by(f64::total_cmp);
        let mean = s.iter().sum::<f64>() / s.len() as f64;
        (mean, s[s.len() / 2], s[s.len() * 99 / 100], s[s.len() - 1])
    };
    let both: Vec<Duration> = ticks_minds
        .iter()
        .zip(&ticks_step)
        .map(|(a, b)| *a + *b)
        .collect();
    let window = (5 * hz) as usize;
    let worst = ticks_minds
        .chunks(window)
        .filter(|c| c.len() == window)
        .map(|c| c.iter().map(us).sum::<f64>() / c.len() as f64)
        .fold(0.0, f64::max);
    // The same with the renewals' ticks left out (counted apart).
    let quiet: Vec<Duration> = ticks_minds
        .iter()
        .zip(&renewing)
        .filter(|(_, b)| !**b)
        .map(|(t, _)| *t)
        .collect();
    let worst_quiet = quiet
        .chunks(window)
        .filter(|c| c.len() == window)
        .map(|c| c.iter().map(us).sum::<f64>() / c.len() as f64)
        .fold(0.0, f64::max);
    let renewals: Vec<f64> = ticks_minds
        .iter()
        .zip(&renewing)
        .filter(|(_, b)| **b)
        .map(|(t, _)| us(t) / 1000.0)
        .collect();
    let stalls: Vec<String> = renewals
        .iter()
        .filter(|ms| **ms > 5.0)
        .map(|ms| format!("{ms:.0}"))
        .collect();
    let renewal_most = renewals.iter().copied().fold(0.0, f64::max);
    let (m, s, b) = (stats(&ticks_minds), stats(&ticks_step), stats(&both));
    let q = stats(&quiet);
    let grid = director.land().unwrap();
    let (held, bytes) = grid.held();
    let l = grid.stats;
    println!(
        "{label} lent squads in the valley, the renewals' tiles built {}, {}: {} posts of the \
         valley, {minds} minds, {} bodies; the posts' tiles {post_tiles} ({:.1} MB) in \
         {posts_s:.1} s",
        if inline {
            "on the tick's thread"
        } else {
            "on a worker"
        },
        if paced {
            "at a zone's pace"
        } else {
            "the ticks back to back"
        },
        posts.len(),
        zone.players().count(),
        post_bytes as f64 / 1048576.0
    );
    println!(
        "over {secs} s ({} ticks): the director a tick mean {:.0} us, median {:.0}, p99 {:.0}, most \
         {:.0}; a mind {:.1} us mean, {:.1} the worst 5 s (max_mind_us 25); the zone's step mean \
         {:.0} us, p99 {:.0}, most {:.0}; both a tick mean {:.0} us, p99 {:.0} (max_tick_p99_us \
         4000), most {:.0}",
        ticks_minds.len(),
        m.0,
        m.1,
        m.2,
        m.3,
        m.0 / minds as f64,
        worst / minds as f64,
        s.0,
        s.2,
        s.3,
        b.0,
        b.2,
        b.3
    );
    println!(
        "the {} renewals' ticks: the director's most {renewal_most:.1} ms, over 5 ms in {} of them \
         ({stalls:?} ms); the others: a tick mean {:.0} us, p99 {:.0}, most {:.0}; a mind {:.1} us \
         mean, {:.1} the worst 5 s",
        renewals.len(),
        stalls.len(),
        q.0,
        q.2,
        q.3,
        q.0 / minds as f64,
        worst_quiet / minds as f64
    );
    println!(
        "tiles held {held} ({:.1} MB); renewals {}, built in them {} (with rebuilds: the store \
         built {}), the longest {:.0} ms; waits for the worker {}, the longest {:.1} ms; searches \
         {}, gave up {}, held back {}, unheld asks {}; orders taken {orders}; cleared {cleared:?}; \
         resets {resets}",
        bytes as f64 / 1048576.0,
        l.renewals,
        l.built_renewing,
        grid.tiles().stats().built - post_built,
        l.renew_max_ms,
        l.waits,
        l.wait_max_ms,
        l.searches,
        l.gave_up,
        l.held_back,
        l.unheld
    );
}
