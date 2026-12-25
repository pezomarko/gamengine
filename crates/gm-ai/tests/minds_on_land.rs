//! Minds on land (docs/WORLD.md 7, "Minds on land"): the zone's director on the land's tiles,
//! as a zone on land runs it. A small land of hills, a wall and a piece (the test room); a
//! lone sentinel and a camp of five with its leader, from the real content. The creatures
//! stand at their posts with their posts' tiles held.

use std::path::Path;
use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use gm_ai::director::{CreatureSpawn, Director, LandGrid};
use gm_bsp::Bsp;
use gm_core::build::ContentPack;
use gm_core::sim::{Input, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_land::noise::{ONE, ValueNoise};
use gm_land::piece::Piece;
use gm_land::{Ground, LandWorld, Tile, make};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const RATE: TickRate = TickRate::COMBAT;
/// The land's tiles and its grid's: 1,024 units (32 cells) a side, six by six.
const SIDE: u32 = 1024;
const SPACING: u32 = 64;
const TILES: i32 = 6;
/// The test room as a piece on a level ground of its own, and its inner bounds (gm-nav's
/// test land's numbers).
const ROOM: [i32; 3] = [1200, 4900, 64];
const ROOM_MINS: [i32; 3] = [-192, -128, -16];
const ROOM_MAXS: [i32; 3] = [192, 128, 144];
const LEVEL: [i64; 4] = [700, 4500, 1700, 5300];
/// A hill: a round mound 300 units high and 520 across its foot's radius.
const HILL: (f32, f32, f32, f32) = (4400.0, 1400.0, 520.0, 300.0);
/// A wall 230 units high, north from its south end.
const WALL: [[f64; 2]; 2] = [[2560.0, 2800.0], [2560.0, 3700.0]];

/// The ground's height at whole units `(x, y)`, in quarter units: rolling hills of 48 units,
/// the mound, and the room's level ground with banks of 1 in 2.
fn height(x: i64, y: i64) -> i32 {
    let noise = ValueNoise::new(0x5ca7);
    let mut h = 4 * 64 + noise.fractal(x, y, 1024, 3) * 4 * 48 / ONE;
    let (hx, hy, r, top) = HILL;
    let d = ((x as f32 - hx).hypot(y as f32 - hy) / r).min(1.0);
    h += (4.0 * top * 0.5 * (1.0 + (std::f32::consts::PI * d).cos())) as i64;
    let floor = i64::from(ROOM[2]) * 4;
    let out = (LEVEL[0] - x)
        .max(x - LEVEL[2])
        .max(LEVEL[1] - y)
        .max(y - LEVEL[3])
        .max(0);
    h.clamp(floor - out * 2, floor + out * 2) as i32
}

fn world() -> &'static LandWorld {
    static WORLD: OnceLock<LandWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let mut tiles = Vec::new();
        for row in 0..TILES {
            for column in 0..TILES {
                let mut t = Tile::from_fn([column, row], SIDE, SPACING, height).unwrap();
                // A hole under the room's bounds, cell for cell.
                let [cx, cy] = t.corner();
                let lo = [ROOM[0] + ROOM_MINS[0], ROOM[1] + ROOM_MINS[1]].map(i64::from);
                let hi = [ROOM[0] + ROOM_MAXS[0], ROOM[1] + ROOM_MAXS[1]].map(i64::from);
                let s = i64::from(SPACING);
                for j in 0..t.cells() {
                    for i in 0..t.cells() {
                        let (x, y) = (cx + i64::from(i) * s, cy + i64::from(j) * s);
                        if x >= lo[0] && x + s <= hi[0] && y >= lo[1] && y + s <= hi[1] {
                            t.set_hole(i, j, true);
                        }
                    }
                }
                tiles.push(t);
            }
        }
        let g = Ground::new(tiles).unwrap();
        let at = |x: f64, y: f64| f64::from(g.height_at(x as f32, y as f32).unwrap());
        let lowest = (0..=20)
            .map(|k| {
                let f = f64::from(k) / 20.0;
                at(
                    WALL[0][0] + (WALL[1][0] - WALL[0][0]) * f,
                    WALL[0][1] + (WALL[1][1] - WALL[0][1]) * f,
                )
            })
            .fold(f64::MAX, f64::min);
        let wall = make::wall(&WALL, 8.0, &[(lowest - 32.0, lowest + 230.0)]).unwrap();
        let map = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/test_room.bsp"
        );
        let bsp = Bsp::load(Path::new(map)).expect("the committed test room");
        let room = Piece::new("test_room", bsp, ROOM, ROOM_MINS, ROOM_MAXS).unwrap();
        LandWorld::with(g, wall, vec![room]).unwrap()
    })
}

fn ground_z(p: Vec2) -> f32 {
    world().ground_at(p.x, p.y).unwrap().height
}

fn content() -> ContentPack {
    gm_content::load_dir(Path::new(CONTENT), RATE).expect("content")
}

/// A post on the land: its entity a little over the ground (the director stands the
/// creature on the floor under it).
fn post(creature: &str, encounter: &str, at: Vec2, yaw: f32) -> CreatureSpawn {
    CreatureSpawn {
        creature: creature.into(),
        encounter: encounter.into(),
        origin: at.extend(ground_z(at) + 40.0),
        yaw,
    }
}

/// A zone on the land with `posts`, its director on the land's tiles.
fn zone_with(posts: &[CreatureSpawn]) -> (Zone, Director) {
    let mut zone = Zone::new(RATE, 1, vec![], content());
    let ground = |x: f32, y: f32| world().ground_at(x, y).map(|g| g.height);
    let grid = LandGrid::new(SIDE, Vec::new(), Box::new(ground)).unwrap();
    let director = Director::on_land(&mut zone, world(), "minds_on_land", grid, posts, 7);
    (zone, director)
}

/// One tick: the body's frame, the director's minds, the simulation, the director's books.
fn tick(zone: &mut Zone, director: &mut Director, body: Option<(EntityId, Input)>) {
    if let Some((id, input)) = body {
        zone.drive(id, input);
    }
    director.pre_step(zone, world());
    zone.step(world());
    let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
    director.post_step(zone, world(), &events);
}

fn origin(zone: &Zone, id: EntityId) -> Vec3 {
    zone.player(id).unwrap().mover.mv.origin
}

/// The camp: the leader (a sentinel: sword, crossbow) at its fire, two cutthroats 7 m to his
/// sides east and west, two venomers 7 m north and south.
fn camp(middle: Vec2) -> Vec<CreatureSpawn> {
    vec![
        post("sentinel", "camp", middle, 0.0),
        post("cutthroat", "camp", middle + Vec2::new(224.0, 0.0), 0.0),
        post("cutthroat", "camp", middle + Vec2::new(-224.0, 0.0), 180.0),
        post("venomer", "camp", middle + Vec2::new(0.0, 224.0), 90.0),
        post("venomer", "camp", middle + Vec2::new(0.0, -224.0), 270.0),
    ]
}

#[test]
fn on_land_the_creatures_stand_at_their_posts_and_the_zone_holds_their_tiles_alone() {
    let mut posts = camp(Vec2::new(2048.0, 2048.0));
    posts.push(post("sentinel", "lone", Vec2::new(4600.0, 4600.0), 90.0));
    let (mut zone, mut director) = zone_with(&posts);
    // No map's grid is flooded on land.
    assert_eq!(director.nav.len(), 0);
    let grid = director.land().expect("on land");
    let (held, bytes) = grid.held();
    let per_post = grid.post_tiles();
    println!(
        "{} posts hold {held} tiles of {SIDE} units, {bytes} bytes, built in {:.0} ms; by post \
         {per_post:?}",
        posts.len(),
        grid.stats.posts_ms
    );
    // Each post holds the tiles round it as far as its creature's leash and the chase's margin
    // (the camp's middle is a corner of four tiles: every post there holds all four, and more
    // as far as its leash reaches).
    assert_eq!(per_post.len(), 6);
    for (p, tiles) in posts.iter().zip(&per_post) {
        let at = [
            (p.origin.x / SIDE as f32).floor() as i32,
            (p.origin.y / SIDE as f32).floor() as i32,
        ];
        assert!(tiles.contains(&at), "{p:?}: {tiles:?}");
    }
    assert!(per_post[0].len() >= 4, "{:?}", per_post[0]);
    // Every creature stands on the floor under its post, and stays there while nobody comes.
    let ids: Vec<(EntityId, Vec3)> = director
        .creatures_of(&zone, "camp")
        .into_iter()
        .chain(director.creatures_of(&zone, "lone"))
        .map(|(id, _)| (id, origin(&zone, id)))
        .collect();
    assert_eq!(ids.len(), 6);
    for _ in 0..RATE.hz() * 5 {
        tick(&mut zone, &mut director, None);
    }
    for (id, start) in &ids {
        let now = origin(&zone, *id);
        let floor = ground_z(now.truncate());
        assert!(
            (now - *start).truncate().length() < 24.0,
            "{id} left its post: {start} to {now}"
        );
        assert!(
            (now.z - floor - 24.0).abs() < 4.0,
            "{id} is not on the ground: {now}, the ground at {floor}"
        );
    }
    // The renewals dropped nothing a post holds, built nothing, and no mind asked for a tile
    // nobody held.
    let grid = director.land().unwrap();
    assert!(grid.stats.renewals >= 5, "{:?}", grid.stats);
    assert_eq!(grid.held(), (held, bytes));
    assert_eq!(grid.tiles().stats().built, grid.stats.built_for_posts);
    assert_eq!(grid.stats.unheld, 0, "{:?}", grid.stats);
}
