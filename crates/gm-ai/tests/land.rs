//! A mind on the land's tiles (docs/WORLD.md 7): a creature leashed at a post in a wood, among
//! the trees' trunks, chasing a body that hurt it to the end of its tether and walking back to
//! its post when the body is gone; its post's tiles held for it, and no other built. On a small
//! land of the test's own, and on a built land when `GM_LAND` names its directory (the pair:
//! `gm-tools land build pair --out DIR`), in the densest wood there.

use glam::{Vec2, Vec3};
use gm_ai::Creature;
use gm_ai::creature::CHASE_MARGIN;
use gm_ai::view::ZoneView;
use gm_core::sim::{Driver, Input, Zone, test_content};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::noise::{ONE, ValueNoise};
use gm_land::{Ground, LandWorld, Tile, make};
use gm_nav::tiles::{EDGE_COST, Land, TiledNav, Tiles};

/// What a chase and a return came to.
#[derive(Debug)]
struct Outcome {
    /// How far from its post the creature came, and the tether it keeps to.
    farthest: f32,
    tether: f32,
    /// Seconds from the body's leaving to the creature's standing at its post again.
    back_after: f32,
    /// Its slowest second while it had somewhere to go and was not yet there.
    slowest: f32,
    /// Tiles held for its post, and built besides.
    held: usize,
    built_besides: usize,
}

/// The creature at `post` (a blade of the test content, sight 1,000, leash `leash`) and a body
/// that hurt it standing `start` away: the body runs `away` from its first second to its
/// fifth, waits, and is gone at the seventh.
fn chase(world: &LandWorld, side: u32, post: Vec3, start: Vec2, away: Vec2, leash: f32) -> Outcome {
    let rate = TickRate::COMBAT;
    let hz = rate.hz() as f32;
    let tiles = Tiles::new(side).unwrap();
    let ground = |x: f32, y: f32| world.ground_at(x, y).map(|g| g.height);
    let places = [post];
    let land = Land {
        world,
        ground: &ground,
        places: &places,
        roads: None,
    };
    // A mind on land walks by the land's cost of an edge.
    let nav = TiledNav {
        tiles: &tiles,
        land,
        edges: EDGE_COST,
    };
    // The post's tiles: as far as the leash, and a chase's margin past it.
    let hold = tiles.hold(&land, post, leash + CHASE_MARGIN);
    let built_for_post = tiles.stats().built;
    let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
    let build = zone.content.build("blade").unwrap().clone();
    // Over the ground, clear of a slope under the box's corners; it settles in a tick.
    let floor = |p: Vec2| {
        let g = world.ground_at(p.x, p.y).unwrap().height;
        p.extend(g + 40.0)
    };
    // Both bodies driven a frame a tick, as the director drives its minds.
    let mut sheet_of = |team: u8| {
        let probe = zone.add_player_at(build.clone(), team, post, 0.0);
        zone.remove_player(probe).unwrap().sheet
    };
    let (creature, body) = (sheet_of(1), sheet_of(0));
    let mut mind = Creature::new(7, &creature, post, 0.0, 1000.0, leash);
    let me = zone.add_body(creature, post, 0.0, Driver::Mind);
    let start = floor(post.truncate() + start);
    assert_eq!(
        world.point_contents(Hull::Player, start),
        Contents::Empty,
        "the body would start in something at {start:?}"
    );
    let them = zone.add_body(body, start, 180.0, Driver::Mind);
    zone.set_unhurt(them, true);
    zone.set_unhurt(me, true);
    mind.hurt_by(them, 10.0);
    let creature_of = |id| (id == me).then_some(0u16);
    let tether = (leash - CHASE_MARGIN).max(leash * 0.5);
    let (mut farthest, mut gone_at, mut back_at) = (0.0f32, None, None);
    let mut trail: Vec<Vec3> = Vec::new();
    for t in 1..=(hz as u32 * 40) {
        let secs = t as f32 / hz;
        if gone_at.is_none() && secs > 7.0 {
            zone.remove_player(them);
            mind.forget(them);
            gone_at = Some(secs);
        }
        if gone_at.is_none() {
            let run = if (1.0..5.0).contains(&secs) {
                away
            } else {
                Vec2::ZERO
            };
            zone.drive(
                them,
                Input {
                    yaw: run.y.atan2(run.x).to_degrees(),
                    forward: run.length().min(1.0),
                    ..Input::default()
                },
            );
        }
        let view = ZoneView::of(&zone, &creature_of);
        let senses = view.senses(&zone, me, world, &nav).unwrap();
        let input = mind.think(&senses);
        zone.drive(me, input);
        zone.step(world);
        let at = zone.player(me).unwrap().mover.mv.origin;
        assert_eq!(
            world.point_contents(Hull::Player, at),
            Contents::Empty,
            "in something at {at:?}"
        );
        farthest = farthest.max((at - post).truncate().length());
        trail.push(at);
        if std::env::var("GM_TRACE").is_ok() && t % (hz as u32 / 2) == 0 {
            let other = zone.player(them).map(|p| {
                (
                    p.mover.mv.origin,
                    p.mover.mv.velocity,
                    p.last_input_tick,
                    p.alive,
                    p.stagger,
                )
            });
            println!(
                "{secs:.1} s: creature {at:?} ({:.0} from post), body {other:?}, target {:?}",
                (at - post).truncate().length(),
                mind.target()
            );
        }
        if gone_at.is_some() && back_at.is_none() && (at - post).truncate().length() <= 24.0 {
            back_at = Some(secs);
            break;
        }
    }
    let gone = gone_at.expect("the body left");
    let back = back_at.unwrap_or_else(|| panic!("not back at its post: {:?}", trail.last()));
    // Its slowest second on the way back, and while it chased (the first second it stands).
    let per = hz as usize;
    let from = (gone * hz) as usize;
    let slowest = (from + per..trail.len().saturating_sub(per / 2))
        .map(|k| (trail[k] - trail[k - per]).truncate().length())
        .fold(f32::MAX, f32::min);
    let built_besides = tiles.stats().built - built_for_post;
    let held = hold.tiles().len();
    drop(hold);
    Outcome {
        farthest,
        tether,
        back_after: back - gone,
        slowest,
        held,
        built_besides,
    }
}

/// A small land: four by four tiles of 1,024 units of gentle hills, and a wood of trunks 12
/// units across, about 64 apart, 420 units round a post in its middle.
fn small_wood() -> (LandWorld, Vec3) {
    let noise = ValueNoise::new(0x600d);
    let height = |x: i64, y: i64| (4 * 100 + noise.fractal(x, y, 1024, 3) * 4 * 40 / ONE) as i32;
    let tiles: Vec<Tile> = (0..16)
        .map(|k| Tile::from_fn([k % 4, k / 4], 1024, 64, height).unwrap())
        .collect();
    let ground = Ground::new(tiles).unwrap();
    let post = Vec2::new(2048.0, 2048.0);
    let mut trunks = Vec::new();
    for j in -6..=6 {
        for i in -6..=6 {
            let jitter =
                Vec2::new(((i * 7 + j * 13) % 9) as f32, ((i * 5 - j * 3) % 7) as f32) * 3.0;
            let p = post + Vec2::new(i as f32, j as f32) * 64.0 + Vec2::splat(32.0) + jitter;
            if (p - post).length() > 420.0 {
                continue;
            }
            let base = f64::from(ground.height_at(p.x, p.y).unwrap()) - 16.0;
            trunks.push(
                make::block(
                    [f64::from(p.x), f64::from(p.y)],
                    [6.0, 6.0],
                    0.0,
                    base,
                    base + 140.0,
                )
                .unwrap(),
            );
        }
    }
    let world = LandWorld::new(ground, trunks).unwrap();
    let z = world.ground_at(post.x, post.y).unwrap().height + 25.0;
    (world, post.extend(z))
}

#[test]
fn a_creature_leashed_in_a_wood_chases_to_its_tether_and_walks_back() {
    let (world, post) = small_wood();
    let o = chase(
        &world,
        1024,
        post,
        Vec2::new(480.0, 60.0),
        Vec2::new(1.0, 0.2),
        900.0,
    );
    println!("{o:?}");
    // It chased out to its tether and no farther than a step past it.
    assert!(o.farthest > o.tether - 96.0, "{o:?}");
    assert!(o.farthest < o.tether + 64.0, "{o:?}");
    // It came back through the trunks, never a whole second without coming on (a trunk can
    // hold it a moment, until the navigator steps it aside: as on a map), and needed no tile
    // but its post's.
    assert!(o.back_after < 6.0, "{o:?}");
    assert!(o.slowest > 20.0, "{o:?}");
    assert_eq!(o.built_besides, 0, "{o:?}");
    assert!(o.held >= 1, "{o:?}");
}

/// On the built land `GM_LAND` names: a post in its densest wood (the trunk with the most
/// trunks within 600 units, and the floor beside it), the body running out east.
#[test]
#[ignore = "needs a built land: GM_LAND=DIR (gm-tools land build pair --out DIR)"]
fn a_creature_leashed_in_the_pair_s_densest_wood_chases_and_walks_back() {
    let dir = std::env::var("GM_LAND").expect("GM_LAND names a built land");
    let land = gm_land::LandDir::open(std::path::Path::new(&dir)).unwrap();
    let side = land.manifest.side;
    let world = land.world().unwrap();
    let trunks: Vec<Vec2> = world
        .solids()
        .iter()
        .filter_map(|s| {
            let (lo, hi) = s.bounds_quarters();
            let wide = (hi[0] - lo[0]).max(hi[1] - lo[1]) / 4;
            (wide < 40)
                .then(|| Vec2::new((lo[0] + hi[0]) as f32 / 8.0, (lo[1] + hi[1]) as f32 / 8.0))
        })
        .collect();
    let cell = 600.0;
    let mut count: std::collections::HashMap<(i32, i32), usize> = Default::default();
    for t in &trunks {
        *count
            .entry(((t.x / cell).floor() as i32, (t.y / cell).floor() as i32))
            .or_default() += 1;
    }
    let (&(cx, cy), &n) = count
        .iter()
        .max_by_key(|(k, n)| (**n, std::cmp::Reverse(**k)))
        .unwrap();
    let middle = Vec2::new((cx as f32 + 0.5) * cell, (cy as f32 + 0.5) * cell);
    // A floor near the middle that no trunk stands on.
    let post = (0..64)
        .map(|k| middle + Vec2::new((k % 8) as f32 - 3.5, (k / 8) as f32 - 3.5) * 24.0)
        .filter_map(|p| {
            let z = world.ground_at(p.x, p.y)?.height + 25.0;
            let at = p.extend(z);
            (world.point_contents(Hull::Player, at) == Contents::Empty
                && world.trace(Hull::Player, at, at - Vec3::Z * 8.0).fraction < 1.0)
                .then_some(at)
        })
        .next()
        .expect("a floor in the wood");
    println!("the post: {post:?}, {n} trunks within the 600 units square round it");
    let o = chase(
        &world,
        side,
        post,
        Vec2::new(300.0, 0.0),
        Vec2::new(1.0, 0.1),
        1100.0,
    );
    println!("{o:?}");
    assert!(
        o.farthest > o.tether - 96.0 && o.farthest < o.tether + 64.0,
        "{o:?}"
    );
    assert!(o.back_after < 8.0 && o.slowest > 20.0, "{o:?}");
    assert_eq!(o.built_besides, 0, "{o:?}");
}
