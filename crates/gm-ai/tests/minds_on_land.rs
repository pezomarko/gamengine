//! Minds on land (docs/WORLD.md 7, "Minds on land"): the zone's director on the land's tiles,
//! as a zone on land runs it. A small land of hills, a wall and a piece (the test room); a
//! lone sentinel and a camp of five with its leader, from the real content. The creatures
//! stand at their posts with their posts' tiles held; they are pulled, chase over the tiles
//! and round the wall, keep their leash, and stand on their posts again when the fight is
//! over; the camp answers as one; a bolt crosses open ground and a hill stops one.

use std::path::Path;
use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use gm_ai::director::{CreatureSpawn, Director, DirectorEvent, EncounterState, LandGrid};
use gm_bsp::Bsp;
use gm_core::build::{ContentPack, Sheet};
use gm_core::sim::{Driver, HitKind, Input, TEAM_WILD, Zone, ZoneEvent, buttons};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Contents, Hull};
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

/// A body of the Soldier's kit (the build `blade`), nothing hurts it, driven a frame a tick
/// by the test as a mind drives its body.
fn soldier(zone: &mut Zone, at: Vec2, yaw: f32) -> EntityId {
    let build = zone.content.build("blade").unwrap().clone();
    let start = at.extend(ground_z(at) + 40.0);
    let probe = zone.add_player_at(build, 0, start, yaw);
    let sheet = zone.remove_player(probe).unwrap().sheet;
    let id = zone.add_body(sheet, start, yaw, Driver::Mind);
    zone.set_unhurt(id, true);
    id
}

/// A frame that runs towards `goal`, or stands facing it once there.
fn toward(zone: &Zone, id: EntityId, goal: Vec2) -> Input {
    let at = zone.player(id).unwrap().mover.mv.origin.truncate();
    let to = goal - at;
    Input {
        yaw: to.y.atan2(to.x).to_degrees(),
        forward: if to.length() > 24.0 { 1.0 } else { 0.0 },
        ..Input::default()
    }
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

/// What a fight on land came to, for one creature.
#[derive(Debug, Default)]
struct Chased {
    /// The tick it first had a target.
    pulled_at: Option<u32>,
    /// How far from its post it came, nearest it came to the body, and whether it was ever
    /// in something.
    farthest: f32,
    nearest: f32,
    in_solid: bool,
}

#[test]
fn a_creature_on_land_is_pulled_chases_round_a_wall_keeps_its_leash_and_stands_home_again() {
    // The sentinel (sight 700, leash 900: it chases to 644 from its post) west of the wall;
    // the soldier comes into its sight in the open south of the wall, walks round the wall's
    // end and stands behind it, then runs off east, far beyond the leash.
    let home = Vec2::new(2300.0, 3200.0);
    let (mut zone, mut director) = zone_with(&[post("sentinel", "lone", home, 0.0)]);
    let (me, _) = director.creatures_of(&zone, "lone")[0];
    let post_at = origin(&zone, me);
    let body = soldier(&mut zone, Vec2::new(2400.0, 2650.0), 90.0);
    let legs = [
        (Vec2::new(2720.0, 2650.0), 0.0),
        (Vec2::new(2720.0, 3200.0), 6.0),
        (Vec2::new(4300.0, 3200.0), 0.0),
    ];
    let hz = RATE.hz();
    let mut leg = 0;
    let mut wait_until = None;
    let mut c = Chased {
        nearest: f32::MAX,
        ..Chased::default()
    };
    let (mut behind_at, mut reset_at, mut beyond_wall) = (None, None, false);
    let mut chases = Vec::new();
    for t in 1..=hz * 40 {
        let (goal, wait) = legs[leg.min(legs.len() - 1)];
        let input = toward(&zone, body, goal);
        let there = input.forward == 0.0;
        if there && leg < legs.len() - 1 {
            let until = *wait_until.get_or_insert(t + (wait * hz as f32) as u32);
            if t >= until {
                leg += 1;
                wait_until = None;
            }
        }
        tick(&mut zone, &mut director, Some((body, input)));
        for ev in director.events.drain(..) {
            if let DirectorEvent::Encounter {
                state: EncounterState::Reset,
                ..
            } = ev
            {
                reset_at.get_or_insert(t);
            }
        }
        chases.extend(director.take_chases());
        let at = origin(&zone, me);
        let them = origin(&zone, body);
        if director.creature_target(me) == Some(body) {
            c.pulled_at.get_or_insert(t);
        }
        if world().point_contents(Hull::Player, at) != Contents::Empty {
            c.in_solid = true;
        }
        if reset_at.is_none() {
            c.farthest = c.farthest.max((at - post_at).truncate().length());
        }
        if leg == 1 && there {
            behind_at.get_or_insert(t);
        }
        if leg == 1 {
            c.nearest = c.nearest.min((at - them).truncate().length());
            beyond_wall |= at.x > WALL[0][0] as f32 + 16.0;
        }
        if reset_at.is_some_and(|r| t > r + hz) {
            break;
        }
    }
    let tether = 900.0 - 256.0;
    let grid = director.land().unwrap();
    println!(
        "{c:?}; behind the wall from tick {behind_at:?}, round it {beyond_wall}, reset at \
         {reset_at:?}; chases {chases:?}; tiles {:?}, {:?}",
        grid.held(),
        grid.stats
    );
    // Pulled by sight within a decision of the soldier's coming into view.
    assert!(c.pulled_at.is_some_and(|t| t < hz), "{c:?}");
    // It went round the wall's end to the soldier behind it and stood at its blade's reach.
    assert!(beyond_wall, "{c:?}");
    assert!(c.nearest < 120.0, "{c:?}");
    // It chased to its tether and no farther than a step past it.
    assert!(
        c.farthest > tether - 96.0 && c.farthest < tether + 64.0,
        "{c:?}"
    );
    assert!(!c.in_solid, "{c:?}");
    // The soldier's party went out of the fight: it was reset, and the sentinel stands on its
    // post again, whole.
    let reset = reset_at.expect("the fight was reset");
    assert!(reset > hz * 5, "{reset}");
    let now = origin(&zone, me);
    assert!(
        (now - post_at).truncate().length() < 24.0,
        "{now} {post_at}"
    );
    assert_eq!(chases.len(), 1, "{chases:?}");
    let ch = &chases[0];
    assert_eq!(ch.first, Some(body));
    assert_eq!(ch.state, EncounterState::Reset);
    assert!((ch.farthest - c.farthest).abs() < 1.0, "{ch:?} {c:?}");
    assert!(
        ch.at_end > tether - 96.0 && ch.at_end < tether + 64.0,
        "{ch:?}"
    );
    // Nothing but its post's tiles and the soldier's was ever built for it, and nothing in its
    // own search (the store builds only for the post and at a renewal). Beyond its sight and
    // the chase's margin the soldier's tiles were not held for it, and its searches towards
    // him there ended at once: none gave up.
    assert_eq!(
        grid.tiles().stats().built,
        grid.stats.built_for_posts + grid.stats.built_renewing,
        "{:?}",
        grid.stats
    );
    assert!(grid.stats.searches > 0, "{:?}", grid.stats);
    assert_eq!(grid.stats.gave_up, 0, "{:?}", grid.stats);
}

#[test]
fn on_land_a_camp_of_five_answers_as_one_each_keeps_its_leash_and_all_stand_home_again() {
    // The soldier comes from the east into the east cutthroat's sight (520) and stops short
    // of the leader's (700): pulled one, the five turn on him together; he runs off east
    // beyond the leash, and each chases as far as its own tether.
    let middle = Vec2::new(1500.0, 2000.0);
    let posts = camp(middle);
    let (mut zone, mut director) = zone_with(&posts);
    let ids: Vec<EntityId> = director
        .creatures_of(&zone, "camp")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(ids.len(), 5);
    let homes: Vec<Vec3> = ids.iter().map(|&id| origin(&zone, id)).collect();
    let body = soldier(&mut zone, middle + Vec2::new(1000.0, 0.0), 180.0);
    let legs = [
        (middle + Vec2::new(730.0, 0.0), 2.0),
        (middle + Vec2::new(2600.0, 0.0), 0.0),
    ];
    let hz = RATE.hz();
    let mut leg = 0;
    let mut wait_until = None;
    let mut seen: Vec<Chased> = ids.iter().map(|_| Chased::default()).collect();
    let mut reset_at = None;
    let mut chases = Vec::new();
    for t in 1..=hz * 40 {
        let (goal, wait) = legs[leg.min(legs.len() - 1)];
        let input = toward(&zone, body, goal);
        if input.forward == 0.0 && leg < legs.len() - 1 {
            let until = *wait_until.get_or_insert(t + (wait * hz as f32) as u32);
            if t >= until {
                leg += 1;
            }
        }
        tick(&mut zone, &mut director, Some((body, input)));
        for ev in director.events.drain(..) {
            if let DirectorEvent::Encounter {
                state: EncounterState::Reset,
                ..
            } = ev
            {
                reset_at.get_or_insert(t);
            }
        }
        chases.extend(director.take_chases());
        for (k, &id) in ids.iter().enumerate() {
            let at = origin(&zone, id);
            if director.creature_target(id) == Some(body) {
                seen[k].pulled_at.get_or_insert(t);
            }
            if world().point_contents(Hull::Player, at) != Contents::Empty {
                seen[k].in_solid = true;
            }
            if reset_at.is_none() {
                seen[k].farthest = seen[k].farthest.max((at - homes[k]).truncate().length());
            }
        }
        if reset_at.is_some_and(|r| t > r + hz) {
            break;
        }
    }
    for (p, s) in posts.iter().zip(&seen) {
        println!("{} at {}: {s:?}", p.creature, p.origin);
    }
    println!("reset at {reset_at:?}; chases {chases:?}");
    // The east cutthroat saw him first; the rest turned on him within a second of it.
    let first = seen
        .iter()
        .filter_map(|s| s.pulled_at)
        .min()
        .expect("pulled");
    assert_eq!(seen[1].pulled_at, Some(first), "{seen:?}");
    for s in &seen {
        let t = s.pulled_at.expect("every one of the camp turned on him");
        assert!(t <= first + hz, "{seen:?}");
    }
    // Each chased, never in anything, and kept its leash: a venomer as far as its tether (its
    // 640 leash less the chase's margin), the sentinel and the cutthroats a dash past theirs
    // (Dash is in both kits; a cutthroat's 400 leash is a tether of 200, half the leash). What
    // the land needs of the others is that they stay on the ground their post holds, the leash
    // and the chase's margin (review RV2, 2026-12-26): how far a dash slides past the tether
    // is the maps' fighter's, not the land's. (On main's fights of 2026-12-26 the east
    // cutthroat dashed twice a second apart and slid to 415.6 of its leash of 400.)
    for (p, s) in posts.iter().zip(&seen) {
        let leash = zone.content.creature(&p.creature).unwrap().1.leash;
        let tether = (leash - 256.0).max(leash * 0.5);
        let bound = if p.creature == "venomer" {
            tether + 64.0
        } else {
            leash + gm_ai::creature::CHASE_MARGIN
        };
        assert!(s.farthest > 96.0, "{}: {s:?}", p.creature);
        assert!(s.farthest < bound, "{}: {s:?}", p.creature);
        assert!(!s.in_solid, "{}: {s:?}", p.creature);
    }
    // He went out of the fight: it was reset once, and the five stand on their posts.
    assert!(reset_at.is_some());
    for (k, &id) in ids.iter().enumerate() {
        let now = origin(&zone, id);
        assert!((now - homes[k]).truncate().length() < 24.0, "{k}: {now}");
    }
    assert_eq!(chases.len(), 5, "{chases:?}");
    assert!(chases.iter().all(|c| c.first == Some(body)), "{chases:?}");
}

/// A sentinel's body, driven by the test: it shoots its crossbow (its second hand) at `to`
/// from `from`, and says whether the bolt struck the body standing there.
fn bolt(from: Vec2, to: Vec2) -> (bool, f32) {
    let mut zone = Zone::new(RATE, 1, vec![], content());
    let (_, def) = zone.content.creature("sentinel").unwrap();
    let sheet = Sheet::creature(&def.clone(), &zone.content, TEAM_WILD);
    let start = from.extend(ground_z(from) + 40.0);
    let shooter = zone.add_body(sheet, start, 0.0, Driver::Mind);
    let target = soldier(&mut zone, to, 180.0);
    zone.set_unhurt(target, false);
    // Stand both on the ground first.
    for _ in 0..RATE.hz() / 2 {
        zone.drive(shooter, Input::default());
        zone.drive(target, Input::default());
        zone.step(world());
        zone.events.clear();
    }
    let eye = zone.player(shooter).unwrap().mover.eye();
    let aim = origin(&zone, target) + Vec3::Z * 28.0 - eye;
    let (yaw, pitch) = (
        aim.y.atan2(aim.x).to_degrees(),
        (-aim.z).atan2(aim.truncate().length()).to_degrees(),
    );
    let blocked = world().trace(Hull::Point, eye, eye + aim).fraction;
    let mut struck = false;
    for t in 0..RATE.hz() * 2 {
        let fire = if t < 4 { buttons::SECONDARY } else { 0 };
        zone.drive(
            shooter,
            Input {
                yaw,
                pitch,
                buttons: fire,
                ..Input::default()
            },
        );
        zone.drive(target, Input::default());
        zone.step(world());
        struck |= zone.events.drain(..).any(|ev| {
            matches!(ev, ZoneEvent::Hit { attacker, target: t, kind: HitKind::Projectile, .. }
                if attacker == shooter && t == target)
        });
    }
    (struck, blocked)
}

#[test]
fn on_land_a_bolt_crosses_open_ground_and_a_hill_stops_one() {
    // Over the open ground west of the hill, 800 units: struck.
    let (open, open_line) = bolt(Vec2::new(2600.0, 1000.0), Vec2::new(3400.0, 1000.0));
    // The same 800 units across the hill's top, the two at its feet: the line of sight ends
    // in the hill, and so does the bolt.
    let (hill, hill_line) = bolt(Vec2::new(4000.0, 1400.0), Vec2::new(4800.0, 1400.0));
    println!(
        "open ground: struck {open}, the line clear to {open_line:.2}; over the hill: struck {hill}, the line clear to {hill_line:.2}"
    );
    assert!(open_line >= 1.0 && open, "the open shot");
    assert!(hill_line < 1.0 && !hill, "the shot into the hill");
}

/// Orders on land (docs/WORLD.md 7, "Orders on land"; COMPANIONS.md 3.4): a `MoveTo` is asked
/// of the land's held tiles. Before anything is held round the commander it is refused and
/// builds nothing; once the renewals hold the tiles round him it is taken, snapped to a floor of
/// them, and the companion walks there; a point in the air is refused; and the world-less
/// `order` refuses it on land, as every order was refused there before.
#[test]
fn a_move_to_on_land_is_checked_and_snapped_on_the_held_tiles() {
    use gm_ai::companion::Order;
    use gm_ai::director::CompanionSpec;
    let (mut zone, mut director) = zone_with(&[]);
    let commander = soldier(&mut zone, Vec2::new(1800.0, 1800.0), 0.0);
    let spec = CompanionSpec {
        name: "tank".into(),
        build: zone.content.build("ironclad").unwrap().clone(),
        recruit: true,
        hire: None,
    };
    let companion = director
        .add_companion(&mut zone, world(), commander, spec)
        .expect("a slot");
    let goal = Vec2::new(2300.0, 1500.0);
    let goal = goal.extend(ground_z(goal) + 24.0);
    let stance = Input {
        buttons: buttons::COMMAND,
        ..Input::default()
    };
    let tick = |zone: &mut Zone, director: &mut Director, input: Input| {
        zone.drive(commander, input);
        director.renew_tiles(zone, world());
        director.pre_step(zone, world());
        zone.step(world());
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        director.post_step(zone, world(), &events);
    };
    tick(&mut zone, &mut director, stance);
    let move_to = |director: &mut Director, zone: &Zone, at: Vec3| {
        director.order_on(zone, world(), commander, 1, Order::MoveTo(at), &|_| true)
    };
    let held_before = director.land().unwrap().held().0;
    // (The first renewal posted one tile, the commander's, which comes into use at the next
    // renewal (docs/WORLD.md 7, "As built: tiles built off the tick's thread"); the goal's is
    // another.)
    let refused = move_to(&mut director, &zone, goal);
    println!("before the goal's tile is held: {refused:?}, {held_before} held");
    assert_eq!(refused, Err("nobody can stand there".to_string()));
    assert_eq!(
        director.land().unwrap().held().0,
        held_before,
        "built nothing"
    );
    let worldless = director.order(&zone, commander, 1, Order::MoveTo(goal), &|_| true);
    assert_eq!(worldless, Err("nobody can stand there".to_string()));
    // A renewal a second, one tile each: until the goal's tile is held (36 tiles at most).
    let mut seconds = 0;
    let taken = loop {
        assert!(seconds < 40, "the goal's tile never held");
        for _ in 0..RATE.hz() {
            tick(&mut zone, &mut director, stance);
        }
        seconds += 1;
        if move_to(&mut director, &zone, goal).is_ok() {
            break zone.player(companion).unwrap().mover.mv.origin;
        }
    };
    let Order::MoveTo(spot) = director.squad(commander)[0].mind.order() else {
        panic!("no MoveTo: {:?}", director.squad(commander)[0].mind.order());
    };
    println!("taken after {seconds} s at {spot}, the companion at {taken}");
    assert!((spot - goal).truncate().length() <= 64.0, "snapped: {spot}");
    let air = goal + Vec3::Z * 400.0;
    assert_eq!(
        move_to(&mut director, &zone, air),
        Err("nobody can stand there".to_string())
    );
    for _ in 0..RATE.hz() * 8 {
        tick(&mut zone, &mut director, Input::default());
    }
    let at = zone.player(companion).unwrap().mover.mv.origin;
    let off = (at - spot).truncate().length();
    println!("walked to {at}: {off:.0} units off the spot");
    assert!(off <= 96.0, "the companion stands at the spot: {off} off");
}

/// What one run of `walked` came to: at each tick, the tiles held and the store's counts; at
/// the end, every body's place and the tiles to the byte.
struct Walked {
    ticks: Vec<(Vec<[i32; 2]>, gm_ai::nav::tiles::Stats)>,
    bodies: Vec<[u32; 3]>,
    tiles: Vec<std::sync::Arc<gm_ai::nav::tiles::NavTile>>,
    /// The renewals that waited for the worker (printed, never compared: it is the clock's).
    waits: u64,
}

impl std::fmt::Debug for Walked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let last = self.ticks.last().map(|t| (t.0.len(), t.1));
        write!(
            f,
            "{} ticks, at the end {last:?}, {} renewals waited",
            self.ticks.len(),
            self.waits
        )
    }
}

/// A commander lent a squad of three walks across the land past the camp for 14 seconds, with
/// the director's renewals built inline, by a worker, or by a worker made slow on purpose.
fn walked(worker: Option<std::time::Duration>) -> Walked {
    use gm_ai::director::{CompanionSpec, TileWorker};
    let mut zone = Zone::new(RATE, 1, vec![], content());
    let ground = |x: f32, y: f32| world().ground_at(x, y).map(|g| g.height);
    let mut grid = LandGrid::new(SIDE, Vec::new(), Box::new(ground)).unwrap();
    if let Some(delay) = worker {
        let collider: std::sync::Arc<gm_ai::director::Collider> = std::sync::Arc::new(world());
        grid = grid.with_worker(TileWorker::start(collider).slowed(delay));
    }
    let posts = camp(Vec2::new(4300.0, 2400.0));
    let mut director = Director::on_land(&mut zone, world(), "minds_on_land", grid, &posts, 7);
    let commander = soldier(&mut zone, Vec2::new(500.0, 500.0), 0.0);
    for name in ["ironclad", "mender", "frostweaver"] {
        let spec = CompanionSpec {
            name: name.into(),
            build: zone.content.build(name).unwrap().clone(),
            recruit: true,
            hire: None,
        };
        director
            .add_companion(&mut zone, world(), commander, spec)
            .expect("a slot");
    }
    let legs = [Vec2::new(5500.0, 600.0), Vec2::new(5500.0, 5500.0)];
    let mut ticks = Vec::new();
    for t in 0..RATE.hz() * 14 {
        let leg = legs[usize::from(t >= RATE.hz() * 7)];
        let input = toward(&zone, commander, leg);
        zone.drive(commander, input);
        director.renew_tiles(&zone, world());
        tick(&mut zone, &mut director, None);
        let tiles = director.land().unwrap().tiles();
        let held: Vec<[i32; 2]> = (-4..10)
            .flat_map(|r| (-4..10).map(move |c| [c, r]))
            .filter(|&at| tiles.held(at).is_some())
            .collect();
        ticks.push((held, tiles.stats()));
    }
    let tiles = director.land().unwrap().tiles();
    let (held, _) = ticks.last().cloned().unwrap();
    Walked {
        ticks,
        bodies: zone
            .players()
            .map(|p| p.mover.mv.origin.to_array().map(f32::to_bits))
            .collect(),
        tiles: held.iter().map(|&at| tiles.held(at).unwrap()).collect(),
        waits: director.land().unwrap().stats.waits,
    }
}

/// Tiles built off the tick's thread (docs/WORLD.md 7, "As built: tiles built off the tick's
/// thread"): a renewal's tiles come into use at the next renewal whoever builds them and however
/// slowly. The same seed run with the builds inline, on a worker, and on a worker that sleeps a
/// fifth of a second before each job holds the same tiles in the same ticks, builds them to the
/// byte, and moves every body the same to the bit. (No clock is asked: the slow worker's
/// renewals wait for it.)
#[test]
fn a_slow_worker_changes_no_tick_of_the_zone() {
    let inline = walked(None);
    let fast = walked(Some(std::time::Duration::ZERO));
    let slow = walked(Some(std::time::Duration::from_millis(200)));
    println!("inline {inline:?}; a worker {fast:?}; a slow worker {slow:?}");
    // The walk built tiles in its renewals, and took them in a renewal after it picked them.
    let built = |w: &Walked, t: usize| w.ticks[t].1.built;
    assert!(built(&inline, inline.ticks.len() - 1) > built(&inline, 0) + 5);
    let first = (0..inline.ticks.len())
        .find(|&t| built(&inline, t) > built(&inline, 0))
        .expect("a tile built in a renewal");
    assert!(first >= RATE.hz() as usize, "taken in at tick {first}");
    for (name, other) in [("a worker", &fast), ("a slow worker", &slow)] {
        for (t, (a, b)) in inline.ticks.iter().zip(&other.ticks).enumerate() {
            assert_eq!(a, b, "{name}: tick {t}");
        }
        assert_eq!(inline.bodies, other.bodies, "{name}: the bodies");
        assert_eq!(inline.tiles.len(), other.tiles.len());
        for (a, b) in inline.tiles.iter().zip(&other.tiles) {
            assert!(a.identical(b), "{name}: the tile at {:?}", a.at());
        }
    }
}

#[test]
fn on_land_a_blow_between_strangers_at_one_foe_is_answered() {
    use gm_ai::Doing;
    use gm_ai::director::CompanionSpec;
    let camp = Vec2::new(2400.0, 1800.0);
    let (mut zone, mut director) = zone_with(&[post("cutthroat", "orchard", camp, 180.0)]);
    let [a, b] = [1650.0, 1950.0].map(|y| soldier(&mut zone, Vec2::new(1800.0, y), 0.0));
    let [of_a, of_b] = [a, b].map(|commander| {
        let spec = CompanionSpec {
            name: "tank".into(),
            build: zone.content.build("ironclad").unwrap().clone(),
            recruit: true,
            hire: None,
        };
        director
            .add_companion(&mut zone, world(), commander, spec)
            .expect("a slot")
    });
    let foe = director.creatures_of(&zone, "orchard")[0].0;
    for id in [of_a, of_b, foe] {
        zone.player_mut(id).unwrap().health = 20_000;
    }
    for (attacker, target) in [(a, foe), (b, foe), (of_a, b)] {
        let blow = ZoneEvent::Hit {
            kind: HitKind::Melee,
            attacker,
            target,
            amount: 3,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
            ability: 0,
        };
        director.post_step(&mut zone, world(), &[blow]);
    }
    let fights = |director: &Director, id| {
        let ledger = director.ledger("orchard").expect("the fight is on");
        ledger.is_participant(id)
    };
    assert!(fights(&director, a) && fights(&director, b));
    for _ in 0..RATE.ms_to_ticks(400) {
        director.renew_tiles(&zone, world());
        director.pre_step(&mut zone, world());
        zone.step(world());
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        director.post_step(&mut zone, world(), &events);
    }
    assert_eq!(director.squad(b)[0].mind.doing(), Doing::Fight(of_a));
}
