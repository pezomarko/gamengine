//! What a map says to the client alone (docs/BUILDING.md, "Maps"): signs, the ways to other
//! zones, the cameras and the stage of the front screens, and flames. None of them is
//! solid and the zone reads none of them; the tools check them.

use glam::Vec3;

use crate::areas::Area;
use crate::{Bsp, Entity};

/// A `gm_sign`: words shown at a signpost. `text` is a key of the words.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub text: String,
    pub origin: Vec3,
    /// The way the sign faces.
    pub yaw: f32,
}

/// A `gm_travel`: within `radius` of it the client offers the way to zone `to`. The
/// travel itself is the request it always was; the gate behind it is a wall.
#[derive(Clone, Debug, PartialEq)]
pub struct Travel {
    pub to: String,
    pub origin: Vec3,
    pub radius: f32,
}

/// The reach of a `gm_travel` that does not say.
pub const TRAVEL_RADIUS: f32 = 96.0;

/// A `gm_camera`: a view of the front screens (`title`, `creation`). With `drift` it
/// eases to that point and back, there in `secs` seconds; it never spins.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub name: String,
    pub origin: Vec3,
    pub yaw: f32,
    /// Positive looks down, as a view's pitch.
    pub pitch: f32,
    /// The lens: the game's field of view divided by this. 1 is the game's own.
    pub zoom: f32,
    pub drift: Option<(Vec3, f32)>,
}

/// A `gm_stage`: where the client stands a body it shows (`creation`).
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub name: String,
    pub origin: Vec3,
    pub yaw: f32,
}

/// A `gm_flame`: a fire the client draws (a torch's is size 1). Its glow on the walls is a
/// `light` entity beside it, baked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    pub origin: Vec3,
    pub size: f32,
}

/// The most of each one map may hold.
pub const MAX_MARKS: usize = 256;

fn named<'a>(e: &'a Entity, key: &str) -> Option<&'a str> {
    e.get(key).map(str::trim).filter(|v| !v.is_empty())
}

fn of_class<'a, T>(
    entities: &'a [Entity],
    class: &'a str,
    read: impl Fn(&'a Entity) -> Option<T> + 'a,
) -> Vec<T> {
    entities
        .iter()
        .filter(move |e| e.classname() == class)
        .filter_map(read)
        .take(MAX_MARKS)
        .collect()
}

/// The `gm_sign`s, in entity order; one without a text or an origin is left out.
pub fn signs_in(entities: &[Entity]) -> Vec<Sign> {
    of_class(entities, "gm_sign", |e| {
        Some(Sign {
            text: named(e, "text")?.to_string(),
            origin: e.origin()?,
            yaw: e.f32("angle").unwrap_or(0.0),
        })
    })
}

/// The `gm_travel`s; one without a zone or an origin is left out.
pub fn travels_in(entities: &[Entity]) -> Vec<Travel> {
    of_class(entities, "gm_travel", |e| {
        Some(Travel {
            to: named(e, "to")?.to_string(),
            origin: e.origin()?,
            radius: e
                .f32("radius")
                .filter(|r| *r > 0.0)
                .unwrap_or(TRAVEL_RADIUS),
        })
    })
}

/// The way out behind a mark: up the stairs that lead to it, say. A body in none of the
/// map's places and this near to the mark is on it.
const BEHIND_THE_MARK: f32 = 320.0;

/// The doors of a map, where `E` takes one straight to another zone: its `gm_travel`s, and a
/// way out that is only marked (a `gm_goal` `to:<zone>`) where no `gm_travel` leads to that
/// zone. (The dungeon's way back to the town was a mark for the arrow on the ground and
/// nothing else: a player stood at the barred door and it did not answer, B-20.)
pub fn doors_in(entities: &[Entity]) -> Vec<Travel> {
    let mut doors = travels_in(entities);
    let marked = of_class(entities, "gm_goal", |e| {
        Some(Travel {
            to: named(e, "key")?.strip_prefix("to:")?.trim().to_string(),
            origin: e.origin()?,
            radius: TRAVEL_RADIUS,
        })
    });
    for way in marked {
        if !way.to.is_empty() && doors.iter().all(|d| d.to != way.to) {
            doors.push(way);
        }
    }
    doors
}

/// The `gm_camera`s; one without a name or an origin is left out, and a drift needs both
/// its point and a time above zero.
pub fn cameras_in(entities: &[Entity]) -> Vec<Camera> {
    of_class(entities, "gm_camera", |e| {
        Some(Camera {
            name: named(e, "name")?.to_string(),
            origin: e.origin()?,
            yaw: e.f32("angle").unwrap_or(0.0),
            pitch: e.f32("pitch").unwrap_or(0.0),
            zoom: e.f32("zoom").filter(|z| *z >= 1.0).unwrap_or(1.0),
            drift: e.vec3("to").zip(e.f32("secs").filter(|s| *s > 0.0)),
        })
    })
}

/// The `gm_stage`s; one without a name or an origin is left out.
pub fn stages_in(entities: &[Entity]) -> Vec<Stage> {
    of_class(entities, "gm_stage", |e| {
        Some(Stage {
            name: named(e, "name")?.to_string(),
            origin: e.origin()?,
            yaw: e.f32("angle").unwrap_or(0.0),
        })
    })
}

/// The `gm_flame`s; one without an origin is left out.
pub fn flames_in(entities: &[Entity]) -> Vec<Flame> {
    of_class(entities, "gm_flame", |e| {
        Some(Flame {
            origin: e.origin()?,
            size: e.f32("size").filter(|s| *s > 0.0).unwrap_or(1.0),
        })
    })
}

/// The door a body with its feet here stands at: within its radius, or on the way that
/// leads out behind one that is only marked. (The Dungeon's mark stands at the foot of the
/// stairs, and who wants to go out goes up them, to the bars at the top.)
pub fn door_among<'a>(
    doors: &'a [Travel],
    ways: &[Travel],
    areas: &[Area],
    feet: Vec3,
) -> Option<&'a Travel> {
    let off = |d: &Travel| (d.origin - feet).truncate().length();
    if let Some(near) = doors.iter().find(|d| off(d) <= d.radius) {
        return Some(near);
    }
    let body = feet + Vec3::Z * 8.0;
    let behind = |d: &&Travel| off(d) <= BEHIND_THE_MARK && !ways.contains(d);
    doors
        .iter()
        .find(behind)
        .filter(|_| !areas.iter().any(|a| a.contains(body)))
}

impl Bsp {
    /// The map's `gm_sign`s ([`signs_in`]).
    pub fn signs(&self) -> Vec<Sign> {
        signs_in(&self.entities)
    }

    /// The map's `gm_travel`s ([`travels_in`]).
    pub fn travels(&self) -> Vec<Travel> {
        travels_in(&self.entities)
    }

    /// The map's doors to other zones ([`doors_in`]).
    pub fn doors(&self) -> Vec<Travel> {
        doors_in(&self.entities)
    }

    /// The door a body with its feet here stands at ([`door_among`]).
    pub fn door_at(&self, feet: Vec3) -> Option<Travel> {
        door_among(&self.doors(), &self.travels(), &self.areas(), feet).cloned()
    }

    /// The map's `gm_camera`s ([`cameras_in`]).
    pub fn cameras(&self) -> Vec<Camera> {
        cameras_in(&self.entities)
    }

    /// The camera called `name`, if the map has one.
    pub fn camera(&self, name: &str) -> Option<Camera> {
        self.cameras().into_iter().find(|c| c.name == name)
    }

    /// The map's `gm_stage`s ([`stages_in`]).
    pub fn stages(&self) -> Vec<Stage> {
        stages_in(&self.entities)
    }

    /// The stage called `name`, if the map has one.
    pub fn stage(&self, name: &str) -> Option<Stage> {
        self.stages().into_iter().find(|s| s.name == name)
    }

    /// The map's `gm_flame`s ([`flames_in`]).
    pub fn flames(&self) -> Vec<Flame> {
        flames_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    #[test]
    fn the_marks_are_read_with_their_defaults() {
        let e = parse_entities(
            r#"{ "classname" "worldspawn" }
            { "classname" "gm_sign" "origin" "64 -64 0" "text" "sign.dungeon" "angle" "90" }
            { "classname" "gm_travel" "origin" "0 1184 24" "to" "dungeon" }
            { "classname" "gm_travel" "origin" "1696 0 24" "to" "arena" "radius" "128" }
            { "classname" "gm_camera" "origin" "40 -1100 60" "name" "title" "angle" "92" "pitch" "-4"
              "to" "0 -420 70" "secs" "40" }
            { "classname" "gm_camera" "origin" "-40 -260 60" "name" "creation" "angle" "150" }
            { "classname" "gm_stage" "origin" "-200 -140 0" "name" "creation" "angle" "330" }
            { "classname" "gm_flame" "origin" "0 0 96" }
            { "classname" "gm_flame" "origin" "0 0 32" "size" "2.5" }"#,
        )
        .unwrap();
        assert_eq!(
            signs_in(&e),
            [Sign {
                text: "sign.dungeon".into(),
                origin: Vec3::new(64.0, -64.0, 0.0),
                yaw: 90.0
            }]
        );
        let travels = travels_in(&e);
        assert_eq!(
            (travels[0].to.as_str(), travels[0].radius),
            ("dungeon", TRAVEL_RADIUS)
        );
        assert_eq!(
            (travels[1].to.as_str(), travels[1].radius),
            ("arena", 128.0)
        );
        let cameras = cameras_in(&e);
        let title = &cameras[0];
        assert_eq!((title.yaw, title.pitch), (92.0, -4.0));
        assert_eq!(title.drift, Some((Vec3::new(0.0, -420.0, 70.0), 40.0)));
        assert_eq!(
            (cameras[1].name.as_str(), cameras[1].drift),
            ("creation", None)
        );
        assert_eq!(stages_in(&e)[0].yaw, 330.0);
        assert_eq!(
            flames_in(&e).iter().map(|f| f.size).collect::<Vec<_>>(),
            [1.0, 2.5]
        );
    }

    #[test]
    fn a_way_out_that_is_only_marked_is_a_door_too() {
        let e = parse_entities(
            r#"{ "classname" "gm_goal" "origin" "1 0 0" "key" "to:dungeon" }
            { "classname" "gm_travel" "origin" "0 32 0" "to" "dungeon" "radius" "80" }
            { "classname" "gm_goal" "origin" "2 0 0" "key" "to:town" }
            { "classname" "gm_goal" "origin" "3 0 0" "key" "to: " }
            { "classname" "gm_goal" "origin" "4 0 0" "key" "yard" }"#,
        )
        .unwrap();
        let doors: Vec<(String, f32, f32)> = doors_in(&e)
            .into_iter()
            .map(|d| (d.to, d.origin.x, d.radius))
            .collect();
        // The one that is a door already is not moved or widened by its mark.
        assert_eq!(
            doors,
            [
                ("dungeon".to_string(), 0.0, 80.0),
                ("town".to_string(), 2.0, TRAVEL_RADIUS)
            ]
        );
    }

    #[test]
    fn a_mark_without_what_it_needs_is_left_out() {
        let e = parse_entities(
            r#"{ "classname" "gm_sign" "origin" "0 0 0" }
            { "classname" "gm_sign" "text" "sign.yard" }
            { "classname" "gm_travel" "origin" "0 0 0" "to" " " }
            { "classname" "gm_camera" "origin" "0 0 0" }
            { "classname" "gm_camera" "origin" "0 0 0" "name" "title" "to" "1 2 3" }
            { "classname" "gm_stage" "name" "creation" }
            { "classname" "gm_flame" "size" "1" }"#,
        )
        .unwrap();
        assert!(signs_in(&e).is_empty() && travels_in(&e).is_empty());
        assert!(stages_in(&e).is_empty() && flames_in(&e).is_empty());
        // A point to drift to with no time is no drift.
        assert_eq!(cameras_in(&e).len(), 1);
        assert_eq!(cameras_in(&e)[0].drift, None);
    }
}
