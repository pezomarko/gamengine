//! The zone's map: BSP for collision and PVS, spawn points, and the hash clients must match.

use std::path::Path;

use glam::Vec3;
use gm_bsp::{Area, Bsp, CreaturePost, ForgePost, Rack, StallGrid};
use gm_core::sim::Spawn;
use gm_net::transport::fnv1a64;

pub struct ZoneWorld {
    pub bsp: Bsp,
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
        let spawn = |e: &gm_bsp::Entity| {
            Some(Spawn {
                origin: e.origin()?,
                yaw: e.f32("angle").unwrap_or(0.0),
                team: e.f32("team").unwrap_or(0.0) as u8,
            })
        };
        let spawns = bsp
            .entities
            .iter()
            .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
            .filter_map(spawn)
            .collect();
        let first_spawns = bsp
            .entities
            .iter()
            .filter(|e| e.classname() == "gm_spawn" && e.f32("first").unwrap_or(0.0) != 0.0)
            .filter_map(spawn)
            .collect();
        ZoneWorld {
            areas: bsp.areas(),
            racks: bsp.racks(),
            altars: bsp.points("gm_altar"),
            first_spawns,
            stall_grids: bsp.stall_grids(),
            creature_posts: bsp.creature_posts(),
            forges: bsp.forge_posts(),
            shrines: bsp.points("gm_shrine"),
            bsp,
            name: name.to_string(),
            hash,
            spawns,
        }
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
        let goals: Vec<String> = world.bsp.goals().into_iter().map(|g| g.key).collect();
        assert_eq!(goals, ["arrival", "to:dungeon", "rite"]);
        assert_eq!(world.altars, [Vec3::new(528.0, -520.0, 120.0)]);
        assert_eq!(world.racks.len(), 1);
        assert_eq!(world.racks[0].family, "bow");
        // One of its spawns is a new character's; it is among the ordinary ones too.
        assert_eq!(world.first_spawns.len(), 1);
        assert_eq!(world.first_spawns[0].origin, Vec3::new(0.0, -560.0, 40.0));
        assert_eq!(world.spawns.len(), 3);
    }
}
