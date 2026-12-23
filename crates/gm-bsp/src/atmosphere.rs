//! The air of a map (docs/BUILDING.md, "Maps": the worldspawn's `gm_*` keys): the sky's
//! colours, the sun and the fog. The sun's direction is the one `light` baked the shadows
//! with (`_sunlight_mangle`), so a drawn sun and a drawn highlight agree with the lightmap.
//! The client reads this; a map without the keys is drawn as maps always were.

use glam::Vec3;

use crate::{Bsp, Entity};

/// Colours are sRGB, 0 to 1 a channel, as the map's `"r g b"` bytes divided by 255.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// Straight up.
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// The unit vector towards the sun.
    pub towards: Vec3,
    pub color: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
    /// Per world unit: the share of fog at a distance is `1 - exp(-density * distance)`.
    pub density: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Atmosphere {
    /// `gm_sky_zenith` and `gm_sky_horizon`, both or neither.
    pub sky: Option<Sky>,
    /// A map with `_sunlight` above zero has a sun; `gm_sun_color` colours what is drawn
    /// (the baked light's own colour is `_sunlight_color`, the fallback).
    pub sun: Option<Sun>,
    /// `gm_fog_density` above zero, with `gm_fog_color`.
    pub fog: Option<Fog>,
}

/// An `"r g b"` of bytes as sRGB 0 to 1.
fn rgb(e: &Entity, key: &str) -> Option<[f32; 3]> {
    let v = e.vec3(key)?;
    let ok = |c: f32| (0.0..=255.0).contains(&c);
    (ok(v.x) && ok(v.y) && ok(v.z)).then_some([v.x / 255.0, v.y / 255.0, v.z / 255.0])
}

/// The unit vector towards a sun that shines along a `mangle` (`"yaw pitch roll"`; the
/// pitch is negative for a sun above, as ericw-tools' `light` reads it).
pub fn towards_sun(yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    let (yaw, pitch) = (yaw_deg.to_radians(), pitch_deg.to_radians());
    // The way the light travels, turned about.
    -Vec3::new(
        pitch.cos() * yaw.cos(),
        pitch.cos() * yaw.sin(),
        pitch.sin(),
    )
}

/// The air the worldspawn among `entities` asks for.
pub fn atmosphere_in(entities: &[Entity]) -> Atmosphere {
    let Some(world) = entities.iter().find(|e| e.classname() == "worldspawn") else {
        return Atmosphere::default();
    };
    let sky = rgb(world, "gm_sky_zenith")
        .zip(rgb(world, "gm_sky_horizon"))
        .map(|(zenith, horizon)| Sky { zenith, horizon });
    let sun = world
        .f32("_sunlight")
        .filter(|light| *light > 0.0)
        .map(|_| {
            // `light`'s default mangle is straight down.
            let mangle = world
                .vec3("_sunlight_mangle")
                .unwrap_or(Vec3::new(0.0, -90.0, 0.0));
            Sun {
                towards: towards_sun(mangle.x, mangle.y),
                color: rgb(world, "gm_sun_color")
                    .or_else(|| rgb(world, "_sunlight_color"))
                    .unwrap_or([1.0; 3]),
            }
        });
    let fog = world
        .f32("gm_fog_density")
        .filter(|d| *d > 0.0 && d.is_finite())
        .map(|density| Fog {
            density,
            color: rgb(world, "gm_fog_color").unwrap_or([0.5; 3]),
        });
    Atmosphere { sky, sun, fog }
}

impl Bsp {
    /// The map's air, from its worldspawn ([`atmosphere_in`]).
    pub fn atmosphere(&self) -> Atmosphere {
        atmosphere_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    fn air_of(text: &str) -> Atmosphere {
        atmosphere_in(&parse_entities(text).unwrap())
    }

    #[test]
    fn the_town_has_a_sky_a_sun_where_the_bake_put_it_and_a_haze() {
        let air = air_of(
            r#"{ "classname" "worldspawn" "_sunlight" "230" "_sunlight_mangle" "38 -52 0"
              "_sunlight_color" "255 242 214" "gm_sky_zenith" "58 112 190"
              "gm_sky_horizon" "232 200 160" "gm_sun_color" "255 226 178"
              "gm_fog_density" "0.00012" "gm_fog_color" "232 200 160" }"#,
        );
        let sky = air.sky.unwrap();
        assert_eq!(sky.zenith, [58.0 / 255.0, 112.0 / 255.0, 190.0 / 255.0]);
        let sun = air.sun.unwrap();
        // The light travels north-east and down: the sun stands in the south-west, 52 up.
        assert!(sun.towards.x < 0.0 && sun.towards.y < 0.0);
        assert!((sun.towards.z - 52f32.to_radians().sin()).abs() < 1e-5);
        assert!((sun.towards.length() - 1.0).abs() < 1e-5);
        assert_eq!(sun.color, [1.0, 226.0 / 255.0, 178.0 / 255.0]);
        let fog = air.fog.unwrap();
        assert_eq!(fog.density, 0.00012);
        assert_eq!(fog.color, sky.horizon);
    }

    #[test]
    fn a_map_without_the_keys_has_no_air_and_half_a_sky_is_none() {
        assert_eq!(
            air_of(r#"{ "classname" "worldspawn" "light" "8" }"#),
            Atmosphere::default()
        );
        assert_eq!(air_of(r#"{ "classname" "light" }"#), Atmosphere::default());
        let air = air_of(
            r#"{ "classname" "worldspawn" "gm_sky_zenith" "58 112 190" "_sunlight" "0"
              "gm_fog_density" "0" "gm_fog_color" "1 2 3" }"#,
        );
        assert_eq!(air, Atmosphere::default());
        // A dungeon: fog and nothing else; a sun with only the bake's keys takes its colour.
        let air = air_of(
            r#"{ "classname" "worldspawn" "gm_fog_density" "0.0011" "gm_fog_color" "5 5 8" }"#,
        );
        assert!(air.sky.is_none() && air.sun.is_none());
        assert_eq!(
            air.fog.unwrap().color,
            [5.0 / 255.0, 5.0 / 255.0, 8.0 / 255.0]
        );
        let sun =
            air_of(r#"{ "classname" "worldspawn" "_sunlight" "200" "_sunlight_color" "255 0 0" }"#)
                .sun
                .unwrap();
        assert!((sun.towards - Vec3::Z).length() < 1e-6);
        assert_eq!(sun.color, [1.0, 0.0, 0.0]);
        // A colour outside a byte is no colour.
        let air = air_of(
            r#"{ "classname" "worldspawn" "gm_sky_zenith" "58 112 999" "gm_sky_horizon" "1 2 3" }"#,
        );
        assert!(air.sky.is_none());
    }
}
