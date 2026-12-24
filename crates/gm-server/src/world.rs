//! The zone's world: what it moves bodies on (a sealed BSP map; docs/WORLD.md 5 adds a land),
//! its places (spawns, areas, posts, forges, ...), and the hash clients must match.
//!
//! Everything the simulation, the minds and the arrivals ask of the world goes through
//! [`ZoneWorld::collision`], the `CollisionWorld` the simulation already takes; only who is
//! sent whom reads the map itself (its PVS, [`ZoneWorld::map`]).

use std::path::Path;

use glam::Vec3;
use gm_bsp::{Area, Bsp, CreaturePost, Entity, ForgePost, Goal, Rack, StallGrid};
use gm_core::sim::Spawn;
use gm_core::trace::CollisionWorld;
use gm_net::transport::fnv1a64;

/// What a zone moves bodies on.
pub enum Geometry {
    /// A sealed BSP map: its hull tracer, and its PVS for who is sent whom (PLAN.md 1.2).
    Map(Bsp),
}

pub struct ZoneWorld {
    pub geometry: Geometry,
    /// Map name sent in `Welcome` (the file stem).
    pub name: String,
    /// FNV-1a 64 of the `.bsp` bytes (PROTOCOL.md 8).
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
        }
    }

    /// The map, for its PVS; `None` where the world is no map.
    pub fn map(&self) -> Option<&Bsp> {
        match &self.geometry {
            Geometry::Map(bsp) => Some(bsp),
        }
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
