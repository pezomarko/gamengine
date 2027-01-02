//! The zone's world: what it moves bodies on (a sealed BSP map, or a land: docs/WORLD.md 5),
//! its places (spawns, areas, posts, forges, ...), and the hash clients must match.
//!
//! Everything the simulation, the minds and the arrivals ask of the world goes through
//! [`ZoneWorld::collision`], the `CollisionWorld` the simulation already takes; only who is
//! sent whom reads the map itself (its PVS, [`ZoneWorld::map`]).

use std::path::Path;
use std::time::Instant;

use glam::{Vec2, Vec3};
use gm_bsp::{Area, Bsp, CreaturePost, Entity, ForgePost, Goal, Rack, StallGrid};
use gm_core::collide::Aabb;
use gm_core::sim::{Spawn, Zone};
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::{LandDir, LandWorld};
use gm_net::transport::fnv1a64;

/// What a zone moves bodies on.
pub enum Geometry {
    /// A sealed BSP map: its hull tracer, and its PVS for who is sent whom (PLAN.md 1.2).
    Map(Bsp),
    /// A land (docs/WORLD.md 14): its ground, solids and pieces as one collider, and its
    /// zones; who is sent whom is the open sky's rule (WORLD.md 6).
    Land(LandWorld),
}

pub struct ZoneWorld {
    pub geometry: Geometry,
    /// Map name sent in `Welcome` (the file stem; a land's directory's name).
    pub name: String,
    /// FNV-1a 64 of the `.bsp` bytes (PROTOCOL.md 8); a land's is its manifest's
    /// (WORLD.md 14), which holds every file's.
    pub hash: u64,
    /// Every `info_player_start` (team 0) and `gm_spawn` (its `team` key, 0 = any).
    pub spawns: Vec<Spawn>,
    /// The market: where stalls may stand (ECONOMY.md 7).
    pub stall_grids: Vec<StallGrid>,
    /// Where the map stands its creatures (COMPANIONS.md 8.1).
    pub creature_posts: Vec<CreaturePost>,
    /// The rounds of the persons who walk (docs/WORLD.md 16, "A person who walks"): each by
    /// its post's place in `creature_posts`, its stops in order, the post the first.
    pub rounds: Vec<(usize, Vec<gm_ai::director::Stop>)>,
    /// The persons posted seated or on their knees (docs/WORLD.md 16, "A person who sits"):
    /// each by its post's place in `creature_posts`, with the stance the zone holds him in.
    pub poses: Vec<(usize, u8)>,
    /// The forges (ITEMS.md 6.6): where a craft is made.
    pub forges: Vec<ForgePost>,
    /// Where `E` washes a body clean (SKILLS.md 5).
    pub shrines: Vec<Vec3>,
    /// The `gm_area`s (START.md 3.3): the places of the map; a practice ground is one
    /// with `practice` set.
    pub areas: Vec<Area>,
    /// The `gm_goal`s (START.md 3.3): what the journey's rooms are cut by.
    pub goals: Vec<Goal>,
    /// The `gm_fixture`s (START.md 5, "Doors"): the doors and chests the map places, in
    /// its order; a fixture's place here is its number on the wire.
    pub fixtures: Vec<gm_bsp::FixturePost>,
    /// Where a practising body takes a weapon: the `gm_rack`s, and every weapon rack one
    /// sees (`control::is_rack`).
    pub racks: Vec<Rack>,
    /// The `gm_altar`s (START.md 3.2): where the rite is performed.
    pub altars: Vec<Vec3>,
    /// The altars of stone (the map's `altar*` props): what the rite's scene is played
    /// before (`gm_core::scene::stone_at`).
    pub stones: Vec<Vec3>,
    /// The `gm_spawn`s keyed `first` (START.md 4): where a character that has never
    /// landed a blow arrives when it has no place of its own here.
    pub first_spawns: Vec<Spawn>,
    /// On land, the ground's kinds (its palette's indices) that are a road's
    /// (`gm_nav::tiles::ROAD_KINDS`): its minds' ways pay less along them (docs/WORLD.md 7).
    pub road_kinds: Vec<u8>,
    /// On land: where a body gets up (docs/WORLD.md 5, [`rest_places_in`]); none on a map,
    /// whose bodies get up at a free spawn of their team.
    pub rest_places: Vec<RestPlace>,
}

/// A rest place of a land (docs/WORLD.md 5): where a body that fell nearby gets up, and a
/// character whose place of its own is no place to stand any more arrives.
#[derive(Clone, Debug, PartialEq)]
pub struct RestPlace {
    /// Its `rest` key (the valley's `r1` to `r11`); empty on a land that names none, where
    /// every spawn is a rest place of its own.
    pub key: String,
    /// Its spawns, in the places' order.
    pub spawns: Vec<Spawn>,
    /// The mean of its spawns on the ground's plane: what a distance is measured to.
    pub middle: Vec2,
}

/// A land's rest places (docs/WORLD.md 5): its spawns grouped by their `rest` key, in the
/// order each key first comes. A key that begins `from:` names the arrivals at a door (W6's
/// `from:dungeon`), not a rest place, and a spawn keyed `first` is a newcomer's alone. A land
/// none of whose spawns names a rest place (the test pair) has every other spawn as a rest
/// place of its own.
pub fn rest_places_in(places: &[Entity]) -> Vec<RestPlace> {
    let spawns: Vec<(&str, Spawn)> = places
        .iter()
        .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
        .filter(|e| e.f32("first").unwrap_or(0.0) == 0.0)
        .filter_map(|e| Some((e.get("rest").unwrap_or("").trim(), spawn_of(e)?)))
        .collect();
    let mut out: Vec<RestPlace> = Vec::new();
    for (key, s) in spawns
        .iter()
        .filter(|(key, _)| !key.is_empty() && !key.starts_with("from:"))
    {
        match out.iter_mut().find(|r| r.key == *key) {
            Some(r) => r.spawns.push(*s),
            None => out.push(RestPlace {
                key: key.to_string(),
                spawns: vec![*s],
                middle: Vec2::ZERO,
            }),
        }
    }
    if out.is_empty() {
        out = spawns
            .iter()
            .filter(|(key, _)| key.is_empty())
            .map(|(_, s)| RestPlace {
                key: String::new(),
                spawns: vec![*s],
                middle: Vec2::ZERO,
            })
            .collect();
    }
    for r in &mut out {
        let sum: Vec2 = r.spawns.iter().map(|s| s.origin.truncate()).sum();
        r.middle = sum / r.spawns.len() as f32;
    }
    out
}

/// A spawn entity as the zone stands bodies at it: its origin, its `angle`, its `team`.
fn spawn_of(e: &Entity) -> Option<Spawn> {
    Some(Spawn {
        origin: e.origin()?,
        yaw: e.f32("angle").unwrap_or(0.0),
        team: e.f32("team").unwrap_or(0.0) as u8,
    })
}

/// How far under a spot the ground may be for a body to stand there (gm-core's `spot_near`
/// asks the same).
pub const GROUND_BELOW: f32 = 96.0;

/// The rings a free spot is looked for on, round a spawn: gm-core's `spot_near`'s first (the
/// point, then 48 to 160 units out, eight a ring), round every spawn in turn; then farther,
/// every 48 units to 640, sixteen a ring, round every spawn in turn.
const NEAR_RINGS: [f32; 5] = [0.0, 48.0, 80.0, 112.0, 160.0];
const FAR_RINGS: usize = 10;

/// A spot among `spawns`, from the `start`th on, where a body can stand, and the way it faces
/// there (as the spawn it was found at faces): the first free spot near each spawn in turn,
/// then farther out round each (docs/WORLD.md 5; review RW2, F3: an arrival looked round one
/// spawn only and, its 33 spots taken, was put inside whoever stood there). Free: open space,
/// reached from the spawn in a straight line, ground within 96 units under it, no living body
/// in it. `None` when every spot to 640 units round every spawn is taken.
pub fn free_spot(
    zone: &Zone,
    world: &dyn CollisionWorld,
    spawns: &[Spawn],
    start: usize,
) -> Option<(Vec3, f32)> {
    let n = spawns.len();
    if n == 0 {
        return None;
    }
    let hull = Hull::Player;
    // The bodies that can be in the way: those near the spawns (a land holds hundreds).
    let reach = NEAR_RINGS[4] + 48.0 * FAR_RINGS as f32 + 64.0;
    let near: Vec<Aabb> = zone
        .players()
        .filter(|p| p.alive)
        .filter(|p| {
            let at = p.mover.mv.origin.truncate();
            spawns
                .iter()
                .any(|s| s.origin.truncate().distance(at) <= reach)
        })
        .map(|p| p.aabb())
        .collect();
    let free = |from: Vec3, p: Vec3| -> Option<Vec3> {
        if world.point_contents(hull, p) != Contents::Empty
            || world.trace(Hull::Point, from, p).fraction < 1.0
        {
            return None;
        }
        let down = world.trace(hull, p, p - Vec3::Z * GROUND_BELOW);
        if down.start_solid || down.fraction >= 1.0 {
            return None;
        }
        let bb = Aabb::around(down.end, hull);
        (!near.iter().any(|b| b.overlaps(&bb))).then_some(down.end)
    };
    let ring = |r: f32, k: usize| {
        let k = if r == 0.0 { 1 } else { k };
        (0..k).map(move |i| {
            let a = i as f32 * std::f32::consts::TAU / k as f32;
            Vec3::new(a.cos(), a.sin(), 0.0) * r
        })
    };
    let turn = || (0..n).map(|i| spawns[(start + i) % n]);
    for s in turn() {
        for r in NEAR_RINGS {
            if let Some(at) = ring(r, 8).find_map(|off| free(s.origin, s.origin + off)) {
                return Some((at, s.yaw));
            }
        }
    }
    for k in 1..=FAR_RINGS {
        let r = NEAR_RINGS[4] + 48.0 * k as f32;
        for s in turn() {
            if let Some(at) = ring(r, 16).find_map(|off| free(s.origin, s.origin + off)) {
                return Some((at, s.yaw));
            }
        }
    }
    None
}

impl ZoneWorld {
    /// Whether a body at `at` stands on friendly ground by the map's own word (SKILLS.md
    /// 2.2): inside a `gm_area` with `friendly`, or, on land, in a zone whose air says
    /// `gm_friendly`. (A whole zone is, by `ZoneConfig::friendly`.)
    pub fn friendly_at(&self, at: Vec3) -> bool {
        if self.areas.iter().any(|a| a.friendly && a.contains(at)) {
            return true;
        }
        let Geometry::Land(land) = &self.geometry else {
            return false;
        };
        let said = |zone: &gm_land::regions::Zone| {
            zone.air
                .iter()
                .any(|(key, value)| key == "gm_friendly" && value.trim() != "0")
        };
        land.zone_at(at.x, at.y)
            .and_then(|at| land.zones().get(at.zone))
            .is_some_and(said)
    }

    /// Where the `n`th arrival on a land is put when nothing else says (WORLD.md 5): a free
    /// spot of the places named, in turn (arrival `n` at the place `n` modulo their number,
    /// from its spawn after the last one's), else of the spawns round the first spawn (within
    /// 1,024 units of it: on the pair, the West Pass's three); see [`free_spot`]. When the
    /// place is full, its spawn (as before: the body stands inside another). `None` on a map.
    /// `walls` is the land with the zone's fixtures standing in it (`zone::fixtures::walled`).
    pub fn land_arrival_spot(
        &self,
        zone: &Zone,
        walls: &dyn CollisionWorld,
        places: &[String],
        n: usize,
    ) -> Option<(Vec3, f32)> {
        self.land()?;
        let (spawns, start) = if places.is_empty() {
            let first = self.spawns.first()?;
            let round: Vec<Spawn> = self
                .spawns
                .iter()
                .filter(|s| s.origin.truncate().distance(first.origin.truncate()) <= 1024.0)
                .copied()
                .collect();
            (round, 0)
        } else {
            let spawns = self.spawns_of(&places[n % places.len()]);
            let start = (n / places.len()) % spawns.len().max(1);
            (spawns, start)
        };
        let s = *spawns.get(start)?;
        Some(free_spot(zone, walls, &spawns, start).unwrap_or((s.origin, s.yaw)))
    }
}

/// The racks among a world's places, in their order: a `gm_rack` with the family it names, and
/// the scenery that is a weapon rack to whoever sees it, which lends everything.
fn racks_of(places: &[Entity]) -> Vec<Rack> {
    places
        .iter()
        .filter(|e| gm_net::control::is_rack(e.classname(), e.get("model")))
        .filter_map(|e| {
            Some(Rack {
                origin: e.origin()?,
                family: e.get("family").unwrap_or_default().to_string(),
            })
        })
        .collect()
}

/// The rounds of the `gm_creature`s of `places` that walk (docs/WORLD.md 16, "A person who
/// walks"): each by its post's place among `gm_bsp::creature_posts_in`'s (the same entities,
/// in the same order), and its stops, the post (its origin and angle) the first. The key
/// `stops` holds the others, apart by `;`, each `x y z`, `x y z yaw` or `x y z yaw secs`;
/// a stop that reads as none of them is left out.
fn rounds_of(places: &[Entity]) -> Vec<(usize, Vec<gm_ai::director::Stop>)> {
    use gm_ai::director::Stop;
    let stop_of = |text: &str| -> Option<Stop> {
        let n: Vec<f32> = text
            .split_whitespace()
            .map(|w| w.parse().ok())
            .collect::<Option<_>>()?;
        let (&[x, y, z], rest) = n.split_first_chunk::<3>()?;
        (rest.len() <= 2).then(|| Stop {
            at: Vec3::new(x, y, z),
            yaw: rest.first().copied(),
            secs: rest.get(1).map(|s| s.clamp(0.0, 600.0) as u16),
        })
    };
    let posts = places.iter().filter(|e| {
        e.classname() == "gm_creature"
            && e.get("creature").is_some_and(|c| !c.is_empty())
            && e.origin().is_some()
    });
    let posts = posts.take(gm_bsp::MAX_CREATURE_POSTS).enumerate();
    posts
        .filter_map(|(i, e)| {
            let post = Stop {
                at: e.origin()?,
                yaw: e.f32("angle"),
                secs: None,
            };
            let mut stops = vec![post];
            stops.extend(e.get("stops")?.split(';').filter_map(stop_of));
            (stops.len() > 1).then_some((i, stops))
        })
        .collect()
}

/// The `gm_creature`s of `places` posted in a stance (docs/WORLD.md 16, "A person who
/// sits"): each by its post's place among `gm_bsp::creature_posts_in`'s, and the stance its
/// key `pose` names, `sit` or `kneel`; another word is no pose.
fn poses_of(places: &[Entity]) -> Vec<(usize, u8)> {
    use gm_core::sim::anim;
    let posts = places.iter().filter(|e| {
        e.classname() == "gm_creature"
            && e.get("creature").is_some_and(|c| !c.is_empty())
            && e.origin().is_some()
    });
    let posts = posts.take(gm_bsp::MAX_CREATURE_POSTS).enumerate();
    posts
        .filter_map(|(i, e)| match e.get("pose")?.trim() {
            "sit" => Some((i, anim::SIT)),
            "kneel" => Some((i, anim::KNEEL)),
            _ => None,
        })
        .collect()
}

impl ZoneWorld {
    pub fn load(path: &Path) -> anyhow::Result<ZoneWorld> {
        let bytes =
            std::fs::read(path).map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
        let bsp =
            Bsp::load(path).map_err(|e| anyhow::anyhow!("parsing {}: {e}", path.display()))?;
        // A crouch is a hull of its own (MODES.md 3.5): without it a crouch in the air
        // would lift a standing-sized box into the ceiling.
        if !bsp.has_crouch_hull() {
            anyhow::bail!(
                "{} has no crouched hull: build it with `gm-tools map build`, or add it with \
                 `gm-tools map crouch SOURCE.map {}`",
                path.display(),
                path.display()
            );
        }
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "map".into());
        Ok(ZoneWorld::from_bsp(bsp, &name, fnv1a64(&bytes)))
    }

    /// The land in the directory `dir`, read once, whole (WORLD.md 5: one process holds the
    /// land it is given), and how long that took. Its places are the manifest's (`PLAC`); a
    /// piece's own entities (the North Gate's `gm_spawn`, there for `map check`) are not
    /// read: the land's spawns are its places' (WORLD.md 15).
    pub fn load_land(dir: &Path) -> anyhow::Result<(ZoneWorld, f64)> {
        let started = Instant::now();
        let fail = |e: gm_land::LandError| anyhow::anyhow!("the land in {}: {e}", dir.display());
        let land = LandDir::open(dir).map_err(fail)?;
        // The minds' grid takes the land's tiles for its own (WORLD.md 7): a side it cannot
        // take is refused here, not a panic at the zone's start (review RV2, F8).
        let side = land.manifest.side;
        gm_ai::nav::tiles::Tiles::new(side).map_err(|e| {
            anyhow::anyhow!(
                "the land in {}: its tiles of {side} units are no navigation grid's. {e}",
                dir.display()
            )
        })?;
        let world = land.world().map_err(fail)?;
        let secs = started.elapsed().as_secs_f64();
        let name = dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "land".into());
        let mut zone = ZoneWorld::from_land(world, &name, land.hash);
        zone.road_kinds = (0..)
            .zip(&land.manifest.palette)
            .filter(|(_, p)| gm_ai::nav::tiles::ROAD_KINDS.contains(&p.key.as_str()))
            .map(|(k, _)| k)
            .collect();
        Ok((zone, secs))
    }

    pub fn from_land(land: LandWorld, name: &str, hash: u64) -> ZoneWorld {
        let places = land.places().to_vec();
        ZoneWorld::of_places(Geometry::Land(land), &places, name, hash)
    }

    pub fn from_bsp(bsp: Bsp, name: &str, hash: u64) -> ZoneWorld {
        let places = bsp.entities.clone();
        ZoneWorld::of_places(Geometry::Map(bsp), &places, name, hash)
    }

    /// The world's places, read by gm-bsp's readers from its entities (a map's entity lump).
    fn of_places(geometry: Geometry, places: &[Entity], name: &str, hash: u64) -> ZoneWorld {
        let spawns = places
            .iter()
            .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
            .filter_map(spawn_of)
            .collect();
        let first_spawns = places
            .iter()
            .filter(|e| e.classname() == "gm_spawn" && e.f32("first").unwrap_or(0.0) != 0.0)
            .filter_map(spawn_of)
            .collect();
        // (A map's bodies get up at a free spawn of their team, as they always did.)
        let rest_places = match geometry {
            Geometry::Land(_) => rest_places_in(places),
            Geometry::Map(_) => Vec::new(),
        };
        ZoneWorld {
            rest_places,
            areas: gm_bsp::areas::areas_in(places),
            goals: gm_bsp::areas::goals_in(places),
            fixtures: gm_bsp::fixture_posts_in(places),
            racks: racks_of(places),
            altars: gm_bsp::points_in(places, "gm_altar"),
            stones: gm_bsp::scenery::props_in(places)
                .into_iter()
                .filter(|p| p.model.starts_with("altar"))
                .map(|p| p.origin)
                .collect(),
            first_spawns,
            stall_grids: gm_bsp::stall_grids_in(places),
            creature_posts: gm_bsp::creature_posts_in(places),
            rounds: rounds_of(places),
            poses: poses_of(places),
            forges: gm_bsp::forge_posts_in(places),
            shrines: gm_bsp::points_in(places, "gm_shrine"),
            road_kinds: Vec::new(),
            geometry,
            name: name.to_string(),
            hash,
            spawns,
        }
    }

    /// What every body, bolt, sight line and mind is traced against.
    pub fn collision(&self) -> &dyn CollisionWorld {
        match &self.geometry {
            Geometry::Map(bsp) => bsp,
            Geometry::Land(land) => land,
        }
    }

    /// The map, for its PVS; `None` where the world is no map.
    pub fn map(&self) -> Option<&Bsp> {
        match &self.geometry {
            Geometry::Map(bsp) => Some(bsp),
            Geometry::Land(_) => None,
        }
    }

    /// The land, where the zone runs on one.
    pub fn land(&self) -> Option<&LandWorld> {
        match &self.geometry {
            Geometry::Map(_) => None,
            Geometry::Land(land) => Some(land),
        }
    }

    /// The spawns of a place of a land, by its name: a zone of the land (its outline holds
    /// them) or a `gm_area` (its box does); in the places' order. Empty on a map, or for a
    /// name that is no place.
    pub fn spawns_of(&self, place: &str) -> Vec<Spawn> {
        let Some(land) = self.land() else {
            return Vec::new();
        };
        let zone = land.zones().iter().find(|z| z.key == place);
        let area = self.areas.iter().find(|a| a.key == place);
        self.spawns
            .iter()
            .filter(|s| {
                zone.is_some_and(|z| z.holds(s.origin.x, s.origin.y))
                    || area.is_some_and(|a| a.contains(s.origin))
            })
            .copied()
            .collect()
    }

    /// Where the `n`th arrival on a land is put when nothing else says (WORLD.md 5): a
    /// spawn of the places named, in turn (arrival `n` at the place `n` modulo their
    /// number, the place's spawns in turn), or the first spawn. `None` on a map, whose
    /// arrivals take a free spawn of their team as before.
    pub fn land_arrival(&self, places: &[String], n: usize) -> Option<Spawn> {
        self.land()?;
        if places.is_empty() {
            return self.spawns.first().copied();
        }
        let spawns = self.spawns_of(&places[n % places.len()]);
        spawns
            .get((n / places.len()) % spawns.len().max(1))
            .copied()
    }

    /// Creature posts for development on a land (docs/WORLD.md 7, "Minds on land"): the
    /// `gm_creature` entities of an entities file (a map's entity text), stood beside the
    /// land's own posts; how many. Each stands on the land's ground under its `x` and `y` (40
    /// units over it: its `z` is not read), and one whose body would stand in something is
    /// refused. A land's shipped posts are its places; a file with any other entity is
    /// refused, so that nothing else of a land is changed this way.
    pub fn add_posts(&mut self, path: &Path) -> anyhow::Result<usize> {
        let Some(land) = self.land() else {
            anyhow::bail!("development posts are a land's");
        };
        let text = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
        let entities = gm_bsp::entity::parse_entities(&text)
            .map_err(|e| anyhow::anyhow!("parsing {}: {e}", path.display()))?;
        if let Some(other) = entities.iter().find(|e| e.classname() != "gm_creature") {
            anyhow::bail!(
                "{}: a development posts file holds only `gm_creature` entities, not `{}`",
                path.display(),
                other.classname()
            );
        }
        let mut posts = gm_bsp::creature_posts_in(&entities);
        if posts.len() != entities.len() {
            anyhow::bail!(
                "{}: {} of its {} posts name no creature or no origin",
                path.display(),
                entities.len() - posts.len(),
                entities.len()
            );
        }
        for p in &mut posts {
            let Some(ground) = land.ground_at(p.origin.x, p.origin.y) else {
                anyhow::bail!("{}: a post off the land at {}", path.display(), p.origin);
            };
            p.origin.z = ground.height + 40.0;
            if land.point_contents(Hull::Player, p.origin) != Contents::Empty {
                anyhow::bail!(
                    "{}: the post of {} at {} stands in something",
                    path.display(),
                    p.creature,
                    p.origin
                );
            }
        }
        let n = posts.len();
        self.creature_posts.extend(posts);
        Ok(n)
    }

    /// The map of a zone that is known to run on one (tests, tools). Panics otherwise.
    pub fn bsp(&self) -> &Bsp {
        self.map().expect("the zone runs on a map")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land whose tile side the minds' grid cannot take (gm-land takes any side to 65,536,
    /// the grid multiples of 32 to 8,192) is refused with a sentence when it is loaded, not a
    /// panic at the zone's start (review RV2, F8).
    #[test]
    fn a_land_whose_tiles_are_no_grid_s_is_refused_when_loaded() {
        let dir = std::env::temp_dir().join(format!("gm-world-side-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let tile = gm_land::Tile::flat([0, 0], 16384, 64, 0).unwrap();
        gm_land::Source {
            side: 16384,
            spacing: 64,
            tiles: vec![(tile, gm_land::file::TileData::default())],
            ..gm_land::Source::default()
        }
        .write(&dir)
        .unwrap();
        let refused = ZoneWorld::load_land(&dir).err().expect("refused");
        let _ = std::fs::remove_dir_all(&dir);
        let said = refused.to_string();
        println!("{said}");
        assert!(
            said.contains("16384 units are no navigation grid's"),
            "{said}"
        );
    }

    /// A weapon rack one sees lends, whether or not a `gm_rack` marks it; a smith's tools do
    /// not.
    #[test]
    fn a_rack_is_found_by_what_it_is() {
        let places = gm_bsp::entity::parse_entities(
            r#"{ "classname" "gm_prop" "model" "weapon_stand" "origin" "160 -1304 0" }
            { "classname" "gm_prop" "model" "tool_rack" "origin" "900 0 56" }
            { "classname" "gm_rack" "origin" "288 -1328 0" "family" "bow" }
            { "classname" "gm_prop" "model" "rack_long" "origin" "284 -1300 0" }
            { "classname" "gm_prop" "model" "barrel" "origin" "0 0 0" }"#,
        )
        .expect("the entities");
        let racks: Vec<(f32, String)> = racks_of(&places)
            .into_iter()
            .map(|r| (r.origin.x, r.family))
            .collect();
        let of = |x: f32, family: &str| (x, family.to_string());
        assert_eq!(racks, [of(160.0, ""), of(288.0, "bow"), of(284.0, "")]);
    }

    /// SKILLS.md 2.2: a map says where its friendly ground is with a `gm_area`; today's maps
    /// say it of none, and a town is friendly as a whole by its zone's word.
    #[test]
    fn friendly_ground_is_the_area_that_says_so() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/vocab.bsp"
        );
        let mut world = ZoneWorld::load(Path::new(path)).expect("vocab.bsp is built");
        let (yard, square) = (Vec3::new(-560.0, 160.0, 24.0), Vec3::new(0.0, -288.0, 24.0));
        assert!(!world.friendly_at(yard) && !world.friendly_at(square));
        world.areas[0].friendly = true;
        assert!(world.friendly_at(yard) && !world.friendly_at(square));
    }

    /// The vocabulary's proving ground (docs/BUILDING.md, "Maps"), as its generator writes
    /// it and the zone reads it: the two sides of one table.
    #[test]
    fn the_vocabulary_map_is_read_as_it_was_written() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/vocab.bsp"
        );
        let world = ZoneWorld::load(Path::new(path)).expect("vocab.bsp is built");
        let areas: Vec<(&str, bool)> = world
            .areas
            .iter()
            .map(|a| (a.key.as_str(), a.practice))
            .collect();
        assert_eq!(areas, [("yard", true), ("square", false)]);
        assert!(world.areas[0].contains(Vec3::new(-560.0, 160.0, 24.0)));
        assert!(!world.areas[0].contains(Vec3::new(0.0, -288.0, 24.0)));
        let goals: Vec<String> = world.bsp().goals().into_iter().map(|g| g.key).collect();
        assert_eq!(goals, ["arrival", "to:dungeon", "rite"]);
        // The zone's own list is the map's.
        let read: Vec<String> = world.goals.iter().map(|g| g.key.clone()).collect();
        assert_eq!(read, goals);
        assert_eq!(world.altars, [Vec3::new(528.0, -520.0, 120.0)]);
        assert_eq!(world.racks.len(), 1);
        assert_eq!(world.racks[0].family, "bow");
        // One of its spawns is a new character's; it is among the ordinary ones too.
        assert_eq!(world.first_spawns.len(), 1);
        assert_eq!(world.first_spawns[0].origin, Vec3::new(0.0, -560.0, 40.0));
        assert_eq!(world.spawns.len(), 3);
        // A map has no rest place: its bodies get up at a free spawn of their team.
        assert!(world.rest_places.is_empty());
    }

    fn spawns(text: &str) -> Vec<RestPlace> {
        rest_places_in(&gm_bsp::entity::parse_entities(text).unwrap())
    }

    /// TB-339: a `gm_creature`'s `pose` says the stance he is held in, `sit` or `kneel`; another
    /// word is no pose, and the post is told by its place among the map's posts.
    #[test]
    fn a_person_s_pose_is_read_from_his_block() {
        use gm_core::sim::anim;
        let places = gm_bsp::entity::parse_entities(
            r#"
{ "classname" "gm_creature" "creature" "pilgrim" "origin" "0 0 60" "pose" "sit" }
{ "classname" "gm_creature" "creature" "pilgrim" "origin" "90 0 40" "pose" "lie" }
{ "classname" "gm_spawn" "origin" "9 9 40" }
{ "classname" "gm_creature" "creature" "monk" "origin" "200 0 40" "pose" " kneel " }
{ "classname" "gm_creature" "creature" "porter" "origin" "300 0 40" }
"#,
        )
        .unwrap();
        assert_eq!(poses_of(&places), [(0, anim::SIT), (2, anim::KNEEL)]);
    }

    /// TB-295: a `gm_creature` with `stops` walks them, his post the first; each stop is
    /// `x y z`, `x y z yaw` or `x y z yaw secs`, apart by `;`, and one that reads as none of
    /// them is left out. The round is told by its post's place among the map's posts (a block
    /// that is no post is not counted), and a block without stops has none.
    #[test]
    fn a_person_s_stops_are_read_from_his_block() {
        let places = gm_bsp::entity::parse_entities(
            r#"
{ "classname" "gm_creature" "creature" "porter" "origin" "0 0 40" "angle" "90" }
{ "classname" "gm_creature" "origin" "5 5 40" }
{ "classname" "gm_spawn" "origin" "9 9 40" }
{ "classname" "gm_creature" "creature" "cook" "origin" "100 0 40" "angle" "180" "stops" "200 0 40; 300 50 40 90; 300 100 40 270 30; a b c; 1 2" }
"#,
        )
        .unwrap();
        let posts = gm_bsp::creature_posts_in(&places);
        assert_eq!(posts[1].creature, "cook");
        let rounds = rounds_of(&places);
        assert_eq!(rounds.len(), 1);
        let (i, stops) = &rounds[0];
        assert_eq!(*i, 1, "the cook's place among the posts");
        let said: Vec<(Vec3, Option<f32>, Option<u16>)> =
            stops.iter().map(|s| (s.at, s.yaw, s.secs)).collect();
        assert_eq!(
            said,
            [
                (Vec3::new(100.0, 0.0, 40.0), Some(180.0), None),
                (Vec3::new(200.0, 0.0, 40.0), None, None),
                (Vec3::new(300.0, 50.0, 40.0), Some(90.0), None),
                (Vec3::new(300.0, 100.0, 40.0), Some(270.0), Some(30)),
            ]
        );
    }

    #[test]
    fn a_land_s_rest_places_are_its_spawns_by_their_rest_key() {
        let places = spawns(
            r#"
{ "classname" "gm_spawn" "first" "1" "rest" "r1" "origin" "0 0 40" }
{ "classname" "gm_spawn" "rest" "r1" "origin" "100 0 40" "angle" "90" }
{ "classname" "gm_spawn" "rest" "r2" "origin" "5000 0 40" }
{ "classname" "gm_spawn" "rest" " r1 " "origin" "300 0 40" }
{ "classname" "gm_spawn" "rest" "from:dungeon" "origin" "9000 0 40" }
{ "classname" "gm_spawn" "origin" "7000 0 40" }
{ "classname" "info_player_start" "origin" "8000 0 40" }
"#,
        );
        // In the order each key first comes; a newcomer's spawn, a door's, and a spawn of
        // no rest place are none.
        let keys: Vec<(&str, usize, Vec2)> = places
            .iter()
            .map(|r| (r.key.as_str(), r.spawns.len(), r.middle))
            .collect();
        assert_eq!(
            keys,
            [
                ("r1", 2, Vec2::new(200.0, 0.0)),
                ("r2", 1, Vec2::new(5000.0, 0.0))
            ]
        );
        assert_eq!(places[0].spawns[0].yaw, 90.0);
    }

    #[test]
    fn a_land_that_names_no_rest_place_has_every_spawn_as_one_but_a_newcomer_s() {
        let places = spawns(
            r#"
{ "classname" "info_player_start" "origin" "8000 0 40" "angle" "180" }
{ "classname" "gm_spawn" "first" "1" "origin" "0 0 40" }
{ "classname" "gm_spawn" "origin" "7000 0 40" }
{ "classname" "gm_spawn" "rest" "from:dungeon" "origin" "9000 0 40" }
"#,
        );
        let at: Vec<(&str, Vec2, f32)> = places
            .iter()
            .map(|r| (r.key.as_str(), r.middle, r.spawns[0].yaw))
            .collect();
        assert_eq!(
            at,
            [
                ("", Vec2::new(8000.0, 0.0), 180.0),
                ("", Vec2::new(7000.0, 0.0), 0.0)
            ]
        );
    }
}
