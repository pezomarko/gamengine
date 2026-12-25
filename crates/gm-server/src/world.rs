//! The zone's world: what it moves bodies on (a sealed BSP map, or a land: docs/WORLD.md 5),
//! its places (spawns, areas, posts, forges, ...), and the hash clients must match.
//!
//! Everything the simulation, the minds and the arrivals ask of the world goes through
//! [`ZoneWorld::collision`], the `CollisionWorld` the simulation already takes; only who is
//! sent whom reads the map itself (its PVS, [`ZoneWorld::map`]).

use std::path::Path;
use std::time::Instant;

use glam::Vec3;
use gm_bsp::{Area, Bsp, CreaturePost, Entity, ForgePost, Goal, Rack, StallGrid};
use gm_core::sim::Spawn;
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
    /// The forges (ITEMS.md 6.6): where a craft is made.
    pub forges: Vec<ForgePost>,
    /// Where `E` washes a body clean (SKILLS.md 5).
    pub shrines: Vec<Vec3>,
    /// The `gm_area`s (START.md 3.3): the places of the map; a practice ground is one
    /// with `practice` set.
    pub areas: Vec<Area>,
    /// The `gm_goal`s (START.md 3.3): what the journey's rooms are cut by.
    pub goals: Vec<Goal>,
    /// The `gm_rack`s: where a practising body takes a weapon.
    pub racks: Vec<Rack>,
    /// The `gm_altar`s (START.md 3.2): where the rite is performed.
    pub altars: Vec<Vec3>,
    /// The `gm_spawn`s keyed `first` (START.md 4): where a character that has never
    /// landed a blow arrives when it has no place of its own here.
    pub first_spawns: Vec<Spawn>,
    /// On land, the ground's kinds (its palette's indices) that are a road's
    /// (`gm_nav::tiles::ROAD_KINDS`): its minds' ways pay less along them (docs/WORLD.md 7).
    pub road_kinds: Vec<u8>,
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
        let spawn = |e: &Entity| {
            Some(Spawn {
                origin: e.origin()?,
                yaw: e.f32("angle").unwrap_or(0.0),
                team: e.f32("team").unwrap_or(0.0) as u8,
            })
        };
        let spawns = places
            .iter()
            .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
            .filter_map(spawn)
            .collect();
        let first_spawns = places
            .iter()
            .filter(|e| e.classname() == "gm_spawn" && e.f32("first").unwrap_or(0.0) != 0.0)
            .filter_map(spawn)
            .collect();
        ZoneWorld {
            areas: gm_bsp::areas::areas_in(places),
            goals: gm_bsp::areas::goals_in(places),
            racks: gm_bsp::areas::racks_in(places),
            altars: gm_bsp::points_in(places, "gm_altar"),
            first_spawns,
            stall_grids: gm_bsp::stall_grids_in(places),
            creature_posts: gm_bsp::creature_posts_in(places),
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
    }
}
