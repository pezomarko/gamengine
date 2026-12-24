//! Creature posts (COMPANIONS.md 8.1): where a map stands its creatures. A `gm_creature`
//! entity names a creature definition of the content and the encounter it belongs to; the
//! zone, the bots and the tools read the same entity.

use glam::Vec3;

use crate::{Bsp, Entity};

#[derive(Clone, Debug, PartialEq)]
pub struct CreaturePost {
    /// Key of the creature definition (`assets/content/creatures.toml`).
    pub creature: String,
    /// Creatures that share an encounter name fight, reset and are cleared together.
    pub encounter: String,
    pub origin: Vec3,
    pub yaw: f32,
}

/// The most creatures one map may post.
pub const MAX_CREATURE_POSTS: usize = 256;

/// The `gm_creature`s among `entities`, in entity order. An entity without an origin or a
/// creature key is left out; one without an encounter is its own encounter.
pub fn creature_posts_in(entities: &[Entity]) -> Vec<CreaturePost> {
    entities
        .iter()
        .filter(|e| e.classname() == "gm_creature")
        .filter_map(|e| {
            let creature = e.get("creature").filter(|c| !c.is_empty())?.to_string();
            let origin = e.origin()?;
            let encounter = e
                .get("encounter")
                .filter(|n| !n.is_empty())
                .map_or_else(|| format!("{creature}@{}", origin.x as i32), str::to_string);
            Some(CreaturePost {
                creature,
                encounter,
                origin,
                yaw: e.f32("angle").unwrap_or(0.0),
            })
        })
        .take(MAX_CREATURE_POSTS)
        .collect()
}

/// The origins of the points of `class` among `entities`, in entity order: the
/// `gm_shrine`s and the `gm_campfire`s (SKILLS.md 5), the `gm_altar`s.
pub fn points_in(entities: &[Entity], class: &str) -> Vec<Vec3> {
    entities
        .iter()
        .filter(|e| e.classname() == class)
        .filter_map(|e| e.origin())
        .collect()
}

impl Bsp {
    /// The `gm_creature`s of the map ([`creature_posts_in`]).
    pub fn creature_posts(&self) -> Vec<CreaturePost> {
        creature_posts_in(&self.entities)
    }

    /// The origins of the map's points of `class` ([`points_in`]).
    pub fn points(&self, class: &str) -> Vec<Vec3> {
        points_in(&self.entities, class)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    #[test]
    fn posts_and_points_are_read_from_any_entity_list() {
        let e = parse_entities(
            r#"{ "classname" "gm_creature" "creature" "wolf" "origin" "10 20 30" "angle" "90" }
            { "classname" "gm_creature" "creature" "wolf" "encounter" "pack" "origin" "1 2 3" }
            { "classname" "gm_creature" "origin" "1 2 3" }
            { "classname" "gm_shrine" "origin" "5 6 7" }
            { "classname" "gm_shrine" }"#,
        )
        .unwrap();
        let posts = creature_posts_in(&e);
        assert_eq!(posts.len(), 2);
        assert_eq!(
            (posts[0].encounter.as_str(), posts[0].yaw),
            ("wolf@10", 90.0)
        );
        assert_eq!(posts[1].encounter, "pack");
        assert_eq!(points_in(&e, "gm_shrine"), [Vec3::new(5.0, 6.0, 7.0)]);
    }
}
