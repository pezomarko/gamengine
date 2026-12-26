//! The journey's rooms on a map (START.md 5, "In order"): which part of it each stage is
//! played in, and which of them are shut to a character. The zone, the client and the bots
//! read the same entities with the same rule, so the wall a body meets at the edge of a
//! room that is shut to it is the wall its client drew and predicted.
//!
//! A stage's room is every `gm_area` whose key is the stage's own; a stage no area is named
//! after has the areas its `gm_goal` stands in (the altar's room: the goal is `rite`). A
//! map that has neither for a stage cannot hold anybody there. Nothing is found by a
//! coordinate: a new map keeps the rule by placing the same entities.

use gm_core::build::{ContentPack, StageDef};
use gm_core::collide::Aabb;

use crate::Bsp;
use crate::areas::{Area, Goal};

/// The most rooms a map may have: a body's shut rooms are the bits of a `u32`.
pub const MAX_ROOMS: usize = 32;

/// Where a stage of the journey is played on a map.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// The stage, an index into the pack's.
    pub stage: usize,
    /// The key of the area it is (`hall`; `altar_room` for the rite's): what the words
    /// table calls the place by.
    pub place: String,
    /// The encounter that is fought in it; empty for an act's (the rite's).
    pub encounter: String,
    pub boxes: Vec<Aabb>,
}

/// The rooms of the map called `map`, in the journey's order.
pub fn rooms_in(areas: &[Area], goals: &[Goal], pack: &ContentPack, map: &str) -> Vec<Room> {
    let mut rooms = Vec::new();
    for (stage, def) in pack.stages.iter().enumerate() {
        let trial = pack.trials.iter().find(|t| t.key == def.trial);
        let Some(trial) = trial.filter(|t| t.map == map) else {
            continue;
        };
        let marked = |a: &Area| {
            let here = |g: &Goal| g.key == def.key && a.contains(g.origin);
            goals.iter().any(here)
        };
        let mut own: Vec<&Area> = areas.iter().filter(|a| a.key == def.key).collect();
        if own.is_empty() {
            own = areas.iter().filter(|a| marked(a)).collect();
        }
        if let Some(first) = own.first() {
            rooms.push(Room {
                stage,
                place: first.key.clone(),
                encounter: trial.encounter.clone(),
                boxes: own.iter().map(|a| Aabb::new(a.min, a.max)).collect(),
            });
        }
    }
    rooms.truncate(MAX_ROOMS);
    rooms
}

/// The rooms shut to a character that has passed `passed`: each one's place in `rooms`, and
/// the stage that comes first. None of them to one the rite has bound: its journey is
/// walked.
pub fn shut_rooms<'p>(
    rooms: &[Room],
    pack: &'p ContentPack,
    passed: &[String],
    bound: bool,
) -> Vec<(usize, &'p StageDef)> {
    if bound {
        return Vec::new();
    }
    let shut = |(i, r): (usize, &Room)| Some((i, pack.shut_by(r.stage, passed)?));
    rooms.iter().enumerate().filter_map(shut).collect()
}

/// The room of the fought stage the character has to pass next, when it is on this map.
pub fn needed_room(rooms: &[Room], pack: &ContentPack, passed: &[String]) -> Option<usize> {
    let next = pack
        .stages
        .iter()
        .position(|s| pack.fought(s) && !passed.contains(&s.trial))?;
    rooms.iter().position(|r| r.stage == next)
}

impl Bsp {
    /// The journey's rooms on this map ([`rooms_in`]); `map` is its name.
    pub fn rooms(&self, pack: &ContentPack, map: &str) -> Vec<Room> {
        rooms_in(&self.areas(), &self.goals(), pack, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use gm_core::trial::TrialDef;

    fn pack() -> ContentPack {
        let stage = |key: &str| StageDef {
            key: key.into(),
            trial: key.into(),
            ..StageDef::default()
        };
        let trial = |key: &str, map: &str, encounter: &str| TrialDef {
            key: key.into(),
            map: map.into(),
            encounter: encounter.into(),
            ..TrialDef::default()
        };
        ContentPack {
            stages: ["arrival", "yard", "gate", "hall", "rite"]
                .map(stage)
                .to_vec(),
            trials: vec![
                trial("arrival", "town", ""),
                trial("yard", "town", "yard"),
                trial("gate", "keep", "gate"),
                trial("hall", "keep", "hall"),
                trial("rite", "keep", ""),
            ],
            ..ContentPack::default()
        }
    }

    fn area(key: &str, x: f32) -> Area {
        Area {
            key: key.into(),
            practice: false,
            friendly: false,
            min: Vec3::new(x, 0.0, 0.0),
            max: Vec3::new(x + 100.0, 100.0, 100.0),
        }
    }

    /// The camp is no stage's; the hall is two boxes; the altar's room bears another name
    /// and is known by the goal in it.
    fn keep() -> Vec<Room> {
        let areas = [
            area("camp", 0.0),
            area("gate", 100.0),
            area("hall", 200.0),
            area("hall", 300.0),
            area("crypt", 400.0),
        ];
        let goals = [Goal {
            key: "rite".into(),
            origin: Vec3::new(450.0, 50.0, 24.0),
        }];
        rooms_in(&areas, &goals, &pack(), "keep")
    }

    #[test]
    fn a_stage_s_room_is_found_by_its_key_or_by_its_goal() {
        let rooms = keep();
        let seen: Vec<(usize, &str, &str, usize)> = rooms
            .iter()
            .map(|r| {
                let (place, encounter) = (r.place.as_str(), r.encounter.as_str());
                (r.stage, place, encounter, r.boxes.len())
            })
            .collect();
        let want = [
            (2, "gate", "gate", 1),
            (3, "hall", "hall", 2),
            (4, "crypt", "", 1),
        ];
        assert_eq!(seen, want);
        assert!(rooms_in(&[], &[], &pack(), "keep").is_empty());
        assert!(rooms_in(&[area("gate", 0.0)], &[], &pack(), "town").is_empty());
    }

    /// START.md 5, "In order": a room is open once every fought stage before it is passed.
    #[test]
    fn the_rooms_open_one_after_the_other() {
        let (rooms, pack) = (keep(), pack());
        let shut = |passed: &[&str], bound: bool| -> Vec<(usize, String)> {
            let passed: Vec<String> = passed.iter().map(|s| s.to_string()).collect();
            shut_rooms(&rooms, &pack, &passed, bound)
                .into_iter()
                .map(|(room, by)| (room, by.key.clone()))
                .collect()
        };
        let by = |list: &[(usize, &str)]| -> Vec<(usize, String)> {
            list.iter().map(|(r, k)| (*r, k.to_string())).collect()
        };
        assert_eq!(
            shut(&[], false),
            by(&[(0, "yard"), (1, "yard"), (2, "yard")])
        );
        // The first blow is an act: it holds nobody back.
        assert_eq!(shut(&["yard"], false), by(&[(1, "gate"), (2, "gate")]));
        assert_eq!(shut(&["yard", "gate"], false), by(&[(2, "hall")]));
        // A pass out of its turn (an operator's hand) opens no room behind it.
        assert_eq!(
            shut(&["yard", "hall"], false),
            by(&[(1, "gate"), (2, "gate")])
        );
        assert_eq!(shut(&["yard", "gate", "hall"], false), by(&[]));
        assert_eq!(shut(&[], true), by(&[]));
        let needed = |passed: &[&str]| {
            let passed: Vec<String> = passed.iter().map(|s| s.to_string()).collect();
            needed_room(&rooms, &pack, &passed)
        };
        assert_eq!(needed(&[]), None, "the Yard is on another map");
        assert_eq!(needed(&["yard"]), Some(0));
        assert_eq!(needed(&["yard", "gate"]), Some(1));
        assert_eq!(needed(&["yard", "gate", "hall"]), None);
    }
}
