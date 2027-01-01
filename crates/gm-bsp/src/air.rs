//! The air of a map (SOUND.md 3.3, since 2026-12-25; the composer's AIR.md 10): what its
//! worldspawn and its places name of the air. The client reads them and plays them; the kinds
//! are `gm_model::sound::air`'s, by name.
//!
//! - `gm_ambience` on the worldspawn: a kind of air, `none`, or kinds with commas, each whole
//!   (today's `wind`, `murmur` and `drone` are kinds, at today's levels).
//! - `ambience` on a `gm_area`: the kind of air inside its box, coming in over
//!   `ambience_band` units of depth inside it (16 m when it says none: the client's).
//! - The things that sound by themselves are the map's own: every `gm_flame` of size 1.5 or
//!   more sounds as a fire (`Bsp::flames`), every `gm_forge` as a forge (`Bsp::forge_posts`).
//! - `gm_sound` (since 2026-12-27): a thing that sounds from its `origin` (`sound`: its name,
//!   the client's table; `reach` in metres, `gain` 0 to 1, `pitch`, each optional), or along
//!   an outline when it has a `line` (`x y x y ...`, units, at the origin's height): a land
//!   writes one for each body of running water.

use glam::Vec3;

use crate::{Bsp, Entity};

/// What a map names of its air.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapAir {
    /// The worldspawn's `gm_ambience`, as written; `None` when it says nothing (the client
    /// goes by the map's name).
    pub kinds: Option<String>,
    /// Its places with an air of their own, in entity order.
    pub areas: Vec<AirArea>,
    /// Its things that sound (`gm_sound`), in entity order.
    pub sounds: Vec<AirSound>,
}

/// A `gm_sound`: the thing it names, where, and what it says of itself.
#[derive(Clone, Debug, PartialEq)]
pub struct AirSound {
    pub thing: String,
    pub at: Vec3,
    /// `reach` (metres), `gain` and `pitch`, when it says them above nothing.
    pub reach: Option<f32>,
    pub gain: Option<f32>,
    pub pitch: Option<f32>,
    /// The outline it sounds along (units, at `at`'s height); empty for a point.
    pub line: Vec<[f32; 2]>,
}

/// A `gm_area` that names its air.
#[derive(Clone, Debug, PartialEq)]
pub struct AirArea {
    pub kind: String,
    /// `ambience_band`, units, when it says one above nothing.
    pub band: Option<f32>,
    pub min: Vec3,
    pub max: Vec3,
}

/// The air `entities` name: the worldspawn's word, and every `gm_area` with an `ambience`
/// (one without an origin or a size of three positive numbers is none).
pub fn air_in(entities: &[Entity]) -> MapAir {
    let kinds = entities
        .iter()
        .find(|e| e.classname() == "worldspawn")
        .and_then(|w| w.get("gm_ambience"))
        .map(|k| k.trim().to_string());
    let areas = entities
        .iter()
        .filter(|e| e.classname() == "gm_area")
        .filter_map(|e| {
            let kind = e.get("ambience").map(str::trim).filter(|k| !k.is_empty())?;
            let half = e.vec3("size").filter(|s| s.min_element() > 0.0)? * 0.5;
            let origin = e.origin()?;
            Some(AirArea {
                kind: kind.to_string(),
                band: e.f32("ambience_band").filter(|b| *b > 0.0 && b.is_finite()),
                min: origin - half,
                max: origin + half,
            })
        })
        .collect();
    let positive = |e: &Entity, key: &str| e.f32(key).filter(|v| *v > 0.0 && v.is_finite());
    let sounds = entities
        .iter()
        .filter(|e| e.classname() == "gm_sound")
        .filter_map(|e| {
            let thing = e.get("sound").map(str::trim).filter(|k| !k.is_empty())?;
            let numbers: Vec<f32> = e
                .get("line")
                .unwrap_or("")
                .split_whitespace()
                .map_while(|v| v.parse::<f32>().ok().filter(|v| v.is_finite()))
                .collect();
            Some(AirSound {
                thing: thing.to_string(),
                at: e.origin()?,
                reach: positive(e, "reach"),
                gain: e.f32("gain").filter(|g| (0.0..=1.0).contains(g)),
                pitch: positive(e, "pitch"),
                line: numbers.chunks_exact(2).map(|p| [p[0], p[1]]).collect(),
            })
        })
        .collect();
    MapAir {
        kinds,
        areas,
        sounds,
    }
}

impl Bsp {
    /// The map's air ([`air_in`]).
    pub fn air(&self) -> MapAir {
        air_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    #[test]
    fn a_map_names_its_air_and_its_places_theirs() {
        let e = parse_entities(
            r#"{ "classname" "worldspawn" "gm_ambience" "murmur,wind" }
               { "classname" "gm_area" "origin" "0 0 64" "size" "1024 512 256" "key" "smithy" "ambience" "hall" "ambience_band" "192" }
               { "classname" "gm_area" "origin" "900 0 64" "size" "64 64 64" "key" "yard" "ambience" "court" }
               { "classname" "gm_area" "origin" "0 900 64" "size" "64 64 64" "key" "square" }
               { "classname" "gm_area" "size" "64 64 64" "ambience" "hall" }"#,
        )
        .unwrap();
        let air = air_in(&e);
        assert_eq!(air.kinds.as_deref(), Some("murmur,wind"));
        assert_eq!(air.areas.len(), 2, "no air said, or no box: none");
        assert_eq!(
            air.areas[0],
            AirArea {
                kind: "hall".into(),
                band: Some(192.0),
                min: Vec3::new(-512.0, -256.0, -64.0),
                max: Vec3::new(512.0, 256.0, 192.0),
            }
        );
        assert_eq!(
            (air.areas[1].kind.as_str(), air.areas[1].band),
            ("court", None)
        );
        let silent = air_in(&parse_entities(r#"{ "classname" "worldspawn" }"#).unwrap());
        assert_eq!(silent, MapAir::default());
    }

    /// The valley's things that sound, as its places write them (a fall with its reach and
    /// gain, a bell), and running water along its outline; one with no `sound` or no
    /// origin is none, and a gain past one is not believed.
    #[test]
    fn a_map_names_the_things_that_sound_and_where() {
        let e = parse_entities(
            r#"{ "classname" "gm_sound" "origin" "95169 84486 6646" "sound" "falls" "reach" "8" "gain" "0.7" }
               { "classname" "gm_sound" "origin" "106320 114624 10310" "sound" "bell" "reach" "300" "gain" "3" }
               { "classname" "gm_sound" "origin" "0 0 6500" "sound" "stream" "line" "0 0 640 0 640 128 0 128" "gain" "0.63" }
               { "classname" "gm_sound" "origin" "0 0 0" }
               { "classname" "gm_sound" "sound" "wheel" }"#,
        )
        .unwrap();
        let s = air_in(&e).sounds;
        assert_eq!(s.len(), 3);
        assert_eq!(
            s[0],
            AirSound {
                thing: "falls".into(),
                at: Vec3::new(95169.0, 84486.0, 6646.0),
                reach: Some(8.0),
                gain: Some(0.7),
                pitch: None,
                line: Vec::new(),
            }
        );
        assert_eq!((s[1].reach, s[1].gain), (Some(300.0), None));
        assert_eq!(
            s[2].line,
            vec![[0.0, 0.0], [640.0, 0.0], [640.0, 128.0], [0.0, 128.0]]
        );
    }

    /// SOUND.md 3.3, as the built maps say it (2026-12-25): today's three places name today's
    /// three kinds, which sound as they did (the town `murmur,wind`, the dungeon `drone`, the
    /// arena `wind`); the test room says nothing and goes by its name.
    #[test]
    fn the_built_maps_name_their_air() {
        let said = |name: &str| {
            let path = format!(
                "{}/../../assets/maps/built/{name}.bsp",
                env!("CARGO_MANIFEST_DIR")
            );
            Bsp::load(std::path::Path::new(&path)).unwrap().air()
        };
        assert_eq!(said("town").kinds.as_deref(), Some("murmur,wind"));
        assert_eq!(said("dungeon").kinds.as_deref(), Some("drone"));
        assert_eq!(said("arena").kinds.as_deref(), Some("wind"));
        assert_eq!(said("test_room"), MapAir::default());
    }
}
