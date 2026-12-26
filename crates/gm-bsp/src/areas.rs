//! Areas, goals and racks (START.md 5): the places of a map the journey names. The zone,
//! the client and the tools read the same entities.
//!
//! - `gm_area`: an axis-aligned box. `origin` is its centre, `size` its full extents
//!   (`"X Y Z"`), `key` the place's key (`yard`, `square`: what a corner label names) and
//!   `practice "1"` marks a practice ground, where the zone lifts the ladder's locks;
//!   `friendly "1"` marks friendly ground (SKILLS.md 2.2), where a body regains what a rest
//!   gives on its feet too.
//! - `gm_goal`: a point with a `key`, the mark of a journey's stage (the stage's own key:
//!   `arrival`, `yard`, `gate`, `hall`, `antechamber`, `warden`, `rite`) or of the way to
//!   another zone (`to:<zone>`).
//! - `gm_rack`: a point where a practising body takes a weapon; `family` names what it
//!   lends (empty: every family).

use glam::Vec3;

use crate::{Bsp, Entity};

/// A `gm_area`, as a box between two corners.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    /// The place's key; empty when the entity names none.
    pub key: String,
    /// A practice ground (START.md 3.3).
    pub practice: bool,
    /// Friendly ground (SKILLS.md 2.2).
    pub friendly: bool,
    pub min: Vec3,
    pub max: Vec3,
}

impl Area {
    /// Whether `point` is inside the box, its faces included.
    pub fn contains(&self, point: Vec3) -> bool {
        point.cmpge(self.min).all() && point.cmple(self.max).all()
    }

    pub fn centre(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
}

/// A `gm_goal`: where a stage's marker stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub key: String,
    pub origin: Vec3,
}

/// A `gm_rack`: where a practising body takes a weapon.
#[derive(Clone, Debug, PartialEq)]
pub struct Rack {
    pub origin: Vec3,
    /// The weapon family it lends; empty: every family.
    pub family: String,
}

/// The most areas, goals and racks one map may post.
pub const MAX_AREAS: usize = 64;
pub const MAX_GOALS: usize = 64;
pub const MAX_RACKS: usize = 32;

/// Whether an entity's flag is set: any number but nought (`"1"`).
fn flag(e: &Entity, key: &str) -> bool {
    e.f32(key).is_some_and(|v| v != 0.0)
}

/// The `gm_area`s among `entities`, in entity order. One without an origin or a size of
/// three positive numbers is left out.
pub fn areas_in(entities: &[Entity]) -> Vec<Area> {
    entities
        .iter()
        .filter(|e| e.classname() == "gm_area")
        .filter_map(|e| {
            let half = e.vec3("size").filter(|s| s.min_element() > 0.0)? * 0.5;
            let origin = e.origin()?;
            Some(Area {
                key: e.get("key").unwrap_or("").to_string(),
                practice: flag(e, "practice"),
                friendly: flag(e, "friendly"),
                min: origin - half,
                max: origin + half,
            })
        })
        .take(MAX_AREAS)
        .collect()
}

/// The `gm_goal`s among `entities`, in entity order. One without a key or an origin is
/// left out.
pub fn goals_in(entities: &[Entity]) -> Vec<Goal> {
    entities
        .iter()
        .filter(|e| e.classname() == "gm_goal")
        .filter_map(|e| {
            Some(Goal {
                key: e.get("key").filter(|k| !k.is_empty())?.to_string(),
                origin: e.origin()?,
            })
        })
        .take(MAX_GOALS)
        .collect()
}

/// The `gm_rack`s among `entities`, in entity order; one without an origin is left out.
pub fn racks_in(entities: &[Entity]) -> Vec<Rack> {
    entities
        .iter()
        .filter(|e| e.classname() == "gm_rack")
        .filter_map(|e| {
            Some(Rack {
                origin: e.origin()?,
                family: e.get("family").unwrap_or("").to_string(),
            })
        })
        .take(MAX_RACKS)
        .collect()
}

impl Bsp {
    /// The `gm_area`s of the map.
    pub fn areas(&self) -> Vec<Area> {
        areas_in(&self.entities)
    }

    /// The `gm_goal`s of the map.
    pub fn goals(&self) -> Vec<Goal> {
        goals_in(&self.entities)
    }

    /// The `gm_rack`s of the map.
    pub fn racks(&self) -> Vec<Rack> {
        racks_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    #[test]
    fn an_area_holds_a_point() {
        let entities = parse_entities(
            r#"{ "classname" "worldspawn" }
            { "classname" "gm_area" "key" "yard" "practice" "1" "origin" "100 -200 64" "size" "400 200 128" }
            { "classname" "gm_area" "key" "square" "friendly" "1" "origin" "0 0 64" "size" "64 64 128" }
            { "classname" "gm_area" "key" "flat" "origin" "0 0 0" "size" "10 10 0" }
            { "classname" "gm_area" "key" "nowhere" "size" "10 10 10" }"#,
        )
        .unwrap();
        let areas = areas_in(&entities);
        // No origin, or a box of no height: left out.
        assert_eq!(areas.len(), 2);
        let yard = &areas[0];
        assert_eq!((yard.key.as_str(), yard.practice), ("yard", true));
        assert_eq!(yard.min, Vec3::new(-100.0, -300.0, 0.0));
        assert_eq!(yard.max, Vec3::new(300.0, -100.0, 128.0));
        assert_eq!(yard.centre(), Vec3::new(100.0, -200.0, 64.0));
        assert!(yard.contains(Vec3::new(100.0, -200.0, 64.0)));
        // The faces are inside; a step past them is not.
        assert!(yard.contains(Vec3::new(300.0, -100.0, 0.0)));
        assert!(!yard.contains(Vec3::new(300.5, -200.0, 64.0)));
        assert!(!yard.contains(Vec3::new(100.0, -99.0, 64.0)));
        assert!(!yard.contains(Vec3::new(100.0, -200.0, 129.0)));
        // A place that is no practice ground.
        assert_eq!(
            (areas[1].key.as_str(), areas[1].practice),
            ("square", false)
        );
        // Friendly ground is what says so (SKILLS.md 2.2).
        assert!(areas[1].friendly && !yard.friendly);
    }

    #[test]
    fn goals_and_racks_are_named_points() {
        let entities = parse_entities(
            r#"{ "classname" "gm_goal" "key" "yard" "origin" "0 -960 40" }
            { "classname" "gm_goal" "key" "to:dungeon" "origin" "512 0 40" }
            { "classname" "gm_goal" "origin" "1 2 3" }
            { "classname" "gm_rack" "origin" "64 -900 40" "family" "sword" }
            { "classname" "gm_rack" "origin" "128 -900 40" }
            { "classname" "gm_spawn" "origin" "1 2 3" }"#,
        )
        .unwrap();
        let goals = goals_in(&entities);
        assert_eq!(goals.len(), 2);
        assert_eq!(goals[0].key, "yard");
        assert_eq!(goals[1].origin, Vec3::new(512.0, 0.0, 40.0));
        let racks = racks_in(&entities);
        assert_eq!(racks.len(), 2);
        assert_eq!(racks[0].family, "sword");
        assert!(racks[1].family.is_empty());
    }
}
