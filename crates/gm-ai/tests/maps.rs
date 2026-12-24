//! The navigation grid on the shipped maps (COMPANIONS.md 7, 14): built from collision alone,
//! inside the build-time budget, and connected the way the maps are.

use std::path::Path;
use std::time::Instant;

use glam::Vec3;
use gm_ai::nav::NavGrid;
use gm_bsp::Bsp;
use gm_core::collide::{Aabb, Composite};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Contents, Hull};

const MAPS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");

fn load(name: &str) -> (Bsp, Vec<Vec3>) {
    let bsp = Bsp::load(&Path::new(MAPS).join(format!("{name}.bsp"))).expect("map built");
    let seeds = bsp
        .entities
        .iter()
        .filter(|e| {
            matches!(
                e.classname(),
                "gm_spawn" | "info_player_start" | "gm_creature"
            )
        })
        .filter_map(|e| e.origin())
        .collect();
    (bsp, seeds)
}

fn length(path: &[Vec3]) -> f32 {
    path.windows(2).map(|w| (w[1] - w[0]).length()).sum()
}

#[test]
fn the_arena_is_one_connected_floor_with_walkways() {
    let (bsp, seeds) = load("arena");
    let t0 = Instant::now();
    let grid = NavGrid::build(&bsp, &seeds);
    let took = t0.elapsed();
    println!("arena: {} nodes in {took:?}", grid.len());
    assert!(grid.len() > 4000, "{} nodes", grid.len());
    // From a team 1 spawn to a team 2 spawn: around the base cover, not through it.
    let a = Vec3::new(-1216.0, -96.0, 24.0);
    let b = Vec3::new(1216.0, 96.0, 24.0);
    let path = grid.path_between(a, b).expect("the bases are connected");
    let len = length(&path);
    assert!((2400.0..3400.0).contains(&len), "path of {len} u");
    // Up onto the north walkway (96 u high) by a ramp.
    let ledge = Vec3::new(0.0, 880.0, 120.0);
    let up = grid
        .path_between(a, ledge)
        .expect("the walkway is reachable");
    assert!(up.last().unwrap().z > 100.0);
    assert!(
        up.iter()
            .any(|p| p.x.abs() > 640.0 && p.z > 40.0 && p.z < 110.0),
        "by a ramp"
    );
    // The centre platform by its ramps.
    let centre = Vec3::new(120.0, 120.0, 72.0);
    assert!(grid.reachable(a, centre));
    #[cfg(not(debug_assertions))]
    assert!(took.as_millis() < 500, "nav build took {took:?}");
}

#[test]
fn the_town_and_the_test_room_flood_too() {
    for (name, min_nodes) in [("town", 2500), ("test_room", 150)] {
        let (bsp, seeds) = load(name);
        let t0 = Instant::now();
        let grid = NavGrid::build(&bsp, &seeds);
        println!("{name}: {} nodes in {:?}", grid.len(), t0.elapsed());
        assert!(grid.len() >= min_nodes, "{name}: {} nodes", grid.len());
    }
}

/// The first hour of a journey, walked: from the Yard's gateway past the masters, through
/// the arch and by the well to each gate; and to the smith, the market and the altar.
#[test]
fn the_town_is_walkable_from_the_gateway_to_everything_in_it() {
    let (bsp, seeds) = load("town");
    let grid = NavGrid::build(&bsp, &seeds);
    let arrival = Vec3::new(0.0, -1632.0, 24.0);
    for (what, to, most) in [
        ("the first ring", Vec3::new(0.0, -1040.0, 24.0), 700.0),
        ("the firing line", Vec3::new(560.0, -1600.0, 24.0), 800.0),
        ("the well", Vec3::new(0.0, -96.0, 24.0), 1700.0),
        ("the smith", Vec3::new(-576.0, -32.0, 24.0), 2000.0),
        ("the altar", Vec3::new(-432.0, 320.0, 24.0), 2300.0),
        ("the market", Vec3::new(560.0, 336.0, 24.0), 2400.0),
        ("the Dungeon Gate", Vec3::new(0.0, 1152.0, 24.0), 3000.0),
        ("the Arena Gate", Vec3::new(1664.0, 0.0, 24.0), 3300.0),
    ] {
        let path = grid
            .path_between(arrival, to)
            .unwrap_or_else(|| panic!("{what}"));
        let len = length(&path);
        println!("the gateway to {what}: {len:.0} u");
        assert!(len < most, "{what}: {len:.0} u");
    }
    // At every tile of the market a keeper stands, and before each its buyers.
    let grid_of = &bsp.stall_grids()[0];
    let (sin, cos) = grid_of.yaw.to_radians().sin_cos();
    for (x, y) in (0..grid_of.cols).flat_map(|x| (0..grid_of.rows).map(move |y| (x, y))) {
        let tile = grid_of.centre(grid_of.base_x + x, grid_of.base_y + y);
        for ahead in [0.0, 52.0, 72.0, 100.0] {
            let at = tile.expect("a tile") + Vec3::new(cos * ahead, sin * ahead, 25.0);
            let there = bsp.point_contents(Hull::Player, at);
            assert_eq!(
                there,
                Contents::Empty,
                "tile {x} {y}, {ahead} before it: {at:?}"
            );
        }
    }
    // The sound gate's walk (scripts/check-sound.sh, `--start -480,180,40,0`): five seconds
    // of running, 1,600 units, against nothing.
    let (from, to) = (
        Vec3::new(-480.0, 180.0, 25.0),
        Vec3::new(1600.0, 180.0, 25.0),
    );
    let run = bsp.trace(Hull::Player, from, to);
    assert!(run.fraction >= 1.0, "the walk stops at {:?}", run.end);
    // Nobody walks into a gate's mouth, or out of the Yard's shut south gate.
    for shut in [
        Vec3::new(0.0, 1328.0, 24.0),
        Vec3::new(1840.0, 0.0, 24.0),
        Vec3::new(0.0, -1840.0, 24.0),
    ] {
        let near = grid.nearest(shut).map(|n| (grid.pos(n) - shut).length());
        assert!(
            near.is_none_or(|d| d > 40.0),
            "{shut:?} is walked: {near:?}"
        );
    }
}

#[test]
fn the_dungeon_goes_down_room_by_room_from_the_entry_to_the_altar() {
    let (bsp, seeds) = load("dungeon");
    let t0 = Instant::now();
    let grid = NavGrid::build(&bsp, &seeds);
    let took = t0.elapsed();
    println!("dungeon: {} nodes in {took:?}", grid.len());
    // The rooms in the order they are met (`gm-tools`' dungeon.rs): a body on each floor.
    let entry = Vec3::new(-1920.0, 0.0, 24.0);
    let gate = Vec3::new(-1152.0, 0.0, -40.0);
    let hall = Vec3::new(-128.0, 0.0, -136.0);
    let antechamber = Vec3::new(832.0, 256.0, -232.0);
    let warden = Vec3::new(1152.0, -960.0, -360.0);
    let altar = Vec3::new(1152.0, -2032.0, -424.0);
    let mut walked = 0.0;
    for (name, from, to) in [
        ("the gate", entry, gate),
        ("the hall", gate, hall),
        ("the antechamber", hall, antechamber),
        ("the Warden", antechamber, warden),
        ("the altar", warden, altar),
    ] {
        let path = grid.path_between(from, to).expect(name);
        // Down by the stairs, not over an edge, and there is a way back up them.
        let steps = path.windows(2).map(|w| w[0].z - w[1].z);
        let steepest = steps.fold(0.0, f32::max);
        assert!(steepest <= 18.0, "{name}: a drop of {steepest}");
        assert!(grid.path_between(to, from).is_some(), "{name}: no way back");
        walked += length(&path);
        println!("{name}: {:.0} u, {walked:.0} from the entry", length(&path));
    }
    let to_warden = grid.path_between(entry, warden).expect("the descent");
    println!("entry to the Warden: {:.0} u", length(&to_warden));
    assert!(
        (3800.0..5200.0).contains(&length(&to_warden)),
        "{}",
        length(&to_warden)
    );
    // The venomers' gallery is climbed by its steps.
    let gallery = Vec3::new(992.0, 64.0, -168.0);
    let up = grid
        .path_between(antechamber, gallery)
        .expect("the gallery's steps");
    assert!(up.last().unwrap().z > -180.0);

    // The PVS cuts: the entry does not see the Warden. (Straight down the axis it sees
    // through the portal into the Hall, and no farther.)
    let eye = Vec3::Z * 22.0;
    let row = bsp.decompress_pvs(bsp.leaf_for_point(entry + eye));
    let leaf = bsp.leaf_for_point(warden + eye);
    assert!(!Bsp::leaf_in_pvs(&row, leaf), "the entry sees the Warden");
    let sight = bsp.trace(Hull::Point, entry + eye, antechamber + eye);
    assert!(sight.fraction < 1.0, "the entry sees the Antechamber");
    // Whoever stands at the shrine is out of the sight of both venomers' posts: stepping
    // back to it is the Antechamber's lesson.
    let shrine = Vec3::new(832.0, 512.0, -232.0);
    let posts = bsp.creature_posts();
    let venomers: Vec<_> = posts
        .iter()
        .filter(|p| p.encounter == "antechamber")
        .collect();
    assert_eq!(venomers.len(), 2);
    for v in venomers {
        for body in [Vec3::ZERO, Vec3::X * 14.0, Vec3::X * -14.0, eye] {
            let sight = bsp.trace(Hull::Point, v.origin + eye, shrine + body);
            assert!(sight.fraction < 1.0, "{:?} sees the shrine", v.origin);
        }
    }
    // What the journey reads (`Bsp::areas`, `goals`, `points`): a place a room, none of them
    // practice ground; a marker for each stage passed here, the shrine and the way back.
    let areas = bsp.areas();
    assert!(areas.iter().all(|a| !a.practice), "{areas:?}");
    let in_area = |key: &str, at: Vec3| {
        let area = areas.iter().find(|a| a.key == key).expect(key);
        at.cmpge(area.min).all() && at.cmple(area.max).all()
    };
    let goals = bsp.goals();
    for (goal, place) in [
        ("to:town", "threshold"),
        ("gate", "gate"),
        ("hall", "hall"),
        ("antechamber", "antechamber"),
        ("shrine", "antechamber"),
        ("warden", "warden"),
        ("rite", "altar_room"),
    ] {
        let at = goals.iter().find(|g| g.key == goal).expect(goal).origin;
        assert!(in_area(place, at), "{goal} at {at:?} is not in {place}");
    }
    assert_eq!((areas.len(), goals.len()), (6, 7));
    let altars = bsp.points("gm_altar");
    assert_eq!(altars.len(), 1);
    assert!((altars[0] - altar).truncate().length() < 120.0, "in reach");
    #[cfg(not(debug_assertions))]
    assert!(took.as_millis() < 500, "nav build took {took:?}");
}

/// START.md 5, "In order": on every shipped map with fights of the journey, each fought stage
/// has a room (a `gm_area` with its key, or the one its `gm_goal` stands in) that holds its
/// creatures, no two rooms are in each other, and a room that is shut is shut: walked from the
/// spawns with the rooms from it on as walls, nobody gets into any of them, and still into
/// every one before. (A new map: docs/HANDOVER.md 1.3.)
#[test]
fn the_journey_s_rooms_can_be_shut() {
    let content = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let pack = gm_content::load_dir(Path::new(content), TickRate::COMBAT).expect("content");
    let mut walked = 0;
    for name in ["town", "dungeon"] {
        let (bsp, _) = load(name);
        let rooms = bsp.rooms(&pack, name);
        let fights = pack.stages.iter().enumerate().filter(|(_, s)| {
            let of_it = |t: &&gm_core::trial::TrialDef| t.key == s.trial && t.map == name;
            pack.fought(s) && pack.trials.iter().any(|t| of_it(&t))
        });
        let fights: Vec<usize> = fights.map(|(i, _)| i).collect();
        // One fight alone has nothing before it or after it to be held from.
        if fights.len() < 2 {
            continue;
        }
        walked += 1;
        let posts = bsp.creature_posts();
        for &stage in &fights {
            let key = &pack.stages[stage].key;
            let room = rooms.iter().find(|r| r.stage == stage);
            let room = room.unwrap_or_else(|| {
                panic!("{name}: the stage {key} has no gm_area of its key and no gm_goal in one")
            });
            let mut own = posts
                .iter()
                .filter(|p| gm_ai::encounter_base(&p.encounter) == room.encounter);
            assert!(
                own.all(|p| room.boxes.iter().any(|b| b.contains(p.origin))),
                "{name}: a creature of {key} is posted outside its room"
            );
            // A stage that asks for the wash has its shrine on this side of the next room,
            // which stays shut until he has washed.
            let washes = |t: &gm_core::trial::TrialDef| t.key == pack.stages[stage].trial && t.wash;
            let mut shrines = bsp
                .points("gm_shrine")
                .into_iter()
                .map(|p| p + Vec3::Z * 32.0);
            assert!(
                !pack.trials.iter().any(washes)
                    || shrines.any(|p| room.boxes.iter().any(|b| b.contains(p))),
                "{name}: {key} asks for the wash and has no shrine in its room"
            );
        }
        for (i, a) in rooms.iter().enumerate() {
            for b in &rooms[i + 1..] {
                let apart = |x: &Aabb| b.boxes.iter().all(|y| !x.overlaps(y));
                let places = (&a.place, &b.place);
                assert!(a.boxes.iter().all(apart), "{name}: {places:?} overlap");
            }
        }
        let spawns: Vec<Vec3> = bsp
            .entities
            .iter()
            .filter(|e| matches!(e.classname(), "gm_spawn" | "info_player_start"))
            .filter_map(|e| e.origin())
            .collect();
        let inside = |grid: &NavGrid, room: &gm_bsp::Room| {
            (0..grid.len() as u32).any(|n| room.boxes.iter().any(|b| b.contains(grid.pos(n))))
        };
        for shut in 0..rooms.len() {
            let wards: Vec<Aabb> = rooms[shut..].iter().flat_map(|r| r.boxes.clone()).collect();
            let world = Composite {
                world: &bsp,
                solids: &[],
                own: None,
                wards: &wards,
            };
            let grid = NavGrid::build(&world, &spawns);
            for (i, room) in rooms.iter().enumerate() {
                assert_eq!(
                    inside(&grid, room),
                    i < shut,
                    "{name}: with {} and what follows shut, {} is walked into, or not",
                    rooms[shut].place,
                    room.place
                );
            }
        }
    }
    assert!(walked > 0, "no shipped map has the journey's fights");
}
