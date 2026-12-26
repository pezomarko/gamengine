//! The music of a map (MUSIC.md 11): what its worldspawn names, beside its air (`gm_ambience`),
//! and the holy places among its areas. The client reads them; nothing else does.
//!
//! - `gm_music`: the piece of the place, by its stream's name (`valley`, `dungeon`), or `none`.
//! - `gm_danger`: the round of the place's fights, its name and the three notes it is laid on
//!   (`"danger-8 D2 A2 C2"`); with `gm_music none` it plays alone (MUSIC.md 8.2).
//! - a `gm_area` with `music "holy"`: the holy layer is in while the own eye is inside it
//!   (MUSIC.md 8.1).

use glam::Vec3;

use crate::{Bsp, Entity};

/// What a map says of its music. `None`: it says nothing, and the client goes by its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapMusic {
    /// `gm_music`: `Some(None)` for `none`.
    pub piece: Option<Option<String>>,
    /// `gm_danger`'s round, by name.
    pub danger: Option<String>,
}

/// The music its worldspawn names (`gm_music`, `gm_danger`).
pub fn music_in(entities: &[Entity]) -> MapMusic {
    let Some(world) = entities.iter().find(|e| e.classname() == "worldspawn") else {
        return MapMusic::default();
    };
    let word = |key| {
        world
            .get(key)
            .and_then(|v| v.split_whitespace().next())
            .map(str::to_string)
    };
    MapMusic {
        piece: word("gm_music").map(|p| (p != "none").then_some(p)),
        danger: word("gm_danger").filter(|d| d != "none"),
    }
}

/// A holy place: the box of a `gm_area` that says `music "holy"`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HolyPlace {
    pub min: Vec3,
    pub max: Vec3,
}

impl HolyPlace {
    pub fn contains(&self, point: Vec3) -> bool {
        point.cmpge(self.min).all() && point.cmple(self.max).all()
    }
}

/// The holy places among `entities`, in entity order; an area without an origin or a size of
/// three positive numbers is none.
pub fn holy_places_in(entities: &[Entity]) -> Vec<HolyPlace> {
    entities
        .iter()
        .filter(|e| e.classname() == "gm_area" && e.get("music") == Some("holy"))
        .filter_map(|e| {
            let half = e.vec3("size").filter(|s| s.min_element() > 0.0)? * 0.5;
            let origin = e.origin()?;
            Some(HolyPlace {
                min: origin - half,
                max: origin + half,
            })
        })
        .collect()
}

impl Bsp {
    /// The map's music ([`music_in`]).
    pub fn music(&self) -> MapMusic {
        music_in(&self.entities)
    }

    /// Its holy places ([`holy_places_in`]).
    pub fn holy_places(&self) -> Vec<HolyPlace> {
        holy_places_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    #[test]
    fn a_map_names_its_music_and_its_holy_places() {
        let e = parse_entities(
            r#"{ "classname" "worldspawn" "gm_music" "valley" "gm_danger" "danger-6 D2 A2 C2" }
               { "classname" "gm_area" "origin" "0 0 64" "size" "256 128 128" "music" "holy" }
               { "classname" "gm_area" "origin" "900 0 64" "size" "64 64 64" "key" "yard" }"#,
        )
        .unwrap();
        let m = music_in(&e);
        assert_eq!(m.piece, Some(Some("valley".to_string())));
        assert_eq!(m.danger.as_deref(), Some("danger-6"));
        let holy = holy_places_in(&e);
        assert_eq!(holy.len(), 1);
        assert!(holy[0].contains(Vec3::new(100.0, -60.0, 10.0)));
        assert!(!holy[0].contains(Vec3::new(200.0, 0.0, 64.0)));
        let alone = music_in(
            &parse_entities(
                r#"{ "classname" "worldspawn" "gm_music" "none" "gm_danger" "danger-8 D2 A2 C2" }"#,
            )
            .unwrap(),
        );
        assert_eq!(alone.piece, Some(None));
        assert_eq!(alone.danger.as_deref(), Some("danger-8"));
        let silent = music_in(&parse_entities(r#"{ "classname" "worldspawn" }"#).unwrap());
        assert_eq!(silent, MapMusic::default());
    }

    /// MUSIC.md 11, as the built maps say it (2026-12-25): the town the valley's piece (the
    /// valley's first half hour is played there), the dungeon its own, the arena the round
    /// alone over a fight.
    #[test]
    fn the_built_maps_name_their_music() {
        let said = |name: &str| {
            let path = format!(
                "{}/../../assets/maps/built/{name}.bsp",
                env!("CARGO_MANIFEST_DIR")
            );
            Bsp::load(std::path::Path::new(&path)).unwrap().music()
        };
        let piece = |p: &str| Some(Some(p.to_string()));
        assert_eq!(said("town").piece, piece("valley"));
        assert_eq!(said("dungeon").piece, piece("dungeon"));
        let arena = said("arena");
        assert_eq!(
            (arena.piece, arena.danger.as_deref()),
            (Some(None), Some("danger-8"))
        );
        assert_eq!(said("test_room"), MapMusic::default());
    }
}
