//! Fixtures (START.md 5, "Doors"; BUILDING.md, "The vocabulary"): a thing of the world that
//! has a state and parts that move, a door or a chest. A map places one with a `gm_fixture`
//! point entity; what it is (how it looks in each state, what of it is solid, what `E`
//! does at it) is its `kind`, a row of the content. The zone, the client, the bots and the
//! tools read the same entities in the same order, so a fixture is known to all of them by
//! its place in this list.
//!
//! The frame of a fixture: its `origin`, turned about Z by its `angle` and scaled by its
//! `scale`. A door's origin is the middle of its sill on the plane it shuts, +X the way on,
//! so its party stands at -X. A chest's is the middle of its footprint, +X its front.

use glam::Vec3;
use gm_core::fixture::{FixtureKind, Placed};

use crate::{Bsp, Entity};

#[derive(Clone, Debug, PartialEq)]
pub struct FixturePost {
    /// Its name in the map, unique there: what a chest's `opens` names, and what the words
    /// table calls it by.
    pub key: String,
    /// The row of the content's fixtures it is one of.
    pub kind: String,
    pub origin: Vec3,
    /// Degrees about Z; 0 looks along +X.
    pub yaw: f32,
    pub scale: f32,
    /// The key of the `gm_area` its party stands in. A door's origin lies on the edge of
    /// its room, so "the area that holds it" is no answer. Empty: none was named.
    pub room: String,
    /// A chest: the encounter that guards it, as a `gm_creature` names it. Empty: none.
    pub encounter: String,
    /// A chest: the `key` of the door its key is for. Empty: none.
    pub opens: String,
    /// The set of a scene's marks this place has room for (`narrow`). Empty: the scene's
    /// own.
    pub marks: String,
}

/// The most fixtures one map may place: a fixture is a bit of a `u32`.
pub const MAX_FIXTURE_POSTS: usize = 32;

/// The sine and cosine of an angle in degrees, exact at the multiples of 90: a door that
/// stands square to the map has a box that does too.
fn sin_cos_deg(deg: f32) -> (f32, f32) {
    let d = deg.rem_euclid(360.0);
    if d == 0.0 {
        (0.0, 1.0)
    } else if d == 90.0 {
        (1.0, 0.0)
    } else if d == 180.0 {
        (0.0, -1.0)
    } else if d == 270.0 {
        (-1.0, 0.0)
    } else {
        d.to_radians().sin_cos()
    }
}

impl FixturePost {
    /// A direction of the fixture's own frame in the map's: turned, not scaled or moved.
    pub fn turned(&self, local: Vec3) -> Vec3 {
        let (sin, cos) = sin_cos_deg(self.yaw);
        Vec3::new(
            local.x * cos - local.y * sin,
            local.x * sin + local.y * cos,
            local.z,
        )
    }

    /// A point of the fixture's own frame in the map's.
    pub fn to_map(&self, local: Vec3) -> Vec3 {
        self.origin + self.turned(local * self.scale)
    }

    /// A point of the map in the fixture's own frame.
    pub fn to_own(&self, at: Vec3) -> Vec3 {
        let (sin, cos) = sin_cos_deg(self.yaw);
        let d = at - self.origin;
        Vec3::new(d.x * cos + d.y * sin, -d.x * sin + d.y * cos, d.z) / self.scale
    }

    /// Whether it stands square to the map's axes.
    pub fn is_square(&self) -> bool {
        self.yaw.rem_euclid(90.0) == 0.0
    }
}

/// The `gm_fixture`s among `entities`, in entity order. One without a key, a kind, an
/// origin or a positive scale is left out: a fixture nobody can name is none.
pub fn fixture_posts_in(entities: &[Entity]) -> Vec<FixturePost> {
    let text = |e: &Entity, key: &str| e.get(key).map_or("", str::trim).to_string();
    entities
        .iter()
        .filter(|e| e.classname() == "gm_fixture")
        .filter_map(|e| {
            let (key, kind) = (text(e, "key"), text(e, "kind"));
            let scale = e.f32("scale").unwrap_or(1.0);
            if key.is_empty()
                || kind.is_empty()
                || scale.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
            {
                return None;
            }
            Some(FixturePost {
                key,
                kind,
                origin: e.origin()?,
                yaw: e.f32("angle").unwrap_or(0.0),
                scale,
                room: text(e, "room"),
                encounter: text(e, "encounter"),
                opens: text(e, "opens"),
                marks: text(e, "marks"),
            })
        })
        .take(MAX_FIXTURE_POSTS)
        .collect()
}

/// The fixtures of a map as the game keeps them (`gm_core::fixture::Fixtures`): each post
/// with its kind's place among `kinds` (the pack's) and the fixture a chest's key is for.
/// A post whose kind the pack does not have keeps its place, since a fixture's number is
/// its place among the map's, with a kind that is none: it is a name and nothing else, and
/// the content's check says so.
pub fn placed(posts: &[FixturePost], kinds: &[FixtureKind]) -> Vec<Placed> {
    let place = |p: &FixturePost| Placed {
        key: p.key.clone(),
        kind: kinds
            .iter()
            .position(|k| k.key == p.kind)
            .unwrap_or(usize::MAX),
        origin: p.origin,
        yaw: p.yaw,
        scale: p.scale,
        room: p.room.clone(),
        encounter: p.encounter.clone(),
        opens: posts.iter().position(|door| door.key == p.opens),
    };
    posts.iter().map(place).collect()
}

impl Bsp {
    /// The `gm_fixture`s of the map ([`fixture_posts_in`]): a fixture's place here is its
    /// number everywhere.
    pub fn fixtures(&self) -> Vec<FixturePost> {
        fixture_posts_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(props: &[(&str, &str)]) -> Entity {
        Entity {
            props: props
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn door(key: &str, angle: &str) -> Entity {
        entity(&[
            ("classname", "gm_fixture"),
            ("key", key),
            ("kind", "door_dungeon"),
            ("origin", "320 256 -160"),
            ("angle", angle),
            ("room", "hall"),
        ])
    }

    #[test]
    fn a_fixture_is_read_with_its_keys_and_one_nobody_can_name_is_left_out() {
        let chest = entity(&[
            ("classname", "gm_fixture"),
            ("key", "chest_hall"),
            ("kind", "chest_plain"),
            ("origin", "296 112 -160"),
            ("angle", "180"),
            ("room", "hall"),
            ("encounter", "hall"),
            ("opens", "door_antechamber"),
        ]);
        let nameless = entity(&[
            ("classname", "gm_fixture"),
            ("kind", "chest_plain"),
            ("origin", "0 0 0"),
        ]);
        let flat = entity(&[
            ("classname", "gm_fixture"),
            ("key", "flat"),
            ("kind", "chest_plain"),
            ("origin", "0 0 0"),
            ("scale", "0"),
        ]);
        let goal = entity(&[
            ("classname", "gm_goal"),
            ("key", "hall"),
            ("origin", "0 0 0"),
        ]);
        let all = [goal, door("door_antechamber", "0"), nameless, flat, chest];
        let posts = fixture_posts_in(&all);
        let keys: Vec<&str> = posts.iter().map(|p| p.key.as_str()).collect();
        assert_eq!(keys, ["door_antechamber", "chest_hall"]);
        let (d, c) = (&posts[0], &posts[1]);
        assert_eq!(
            (d.kind.as_str(), d.room.as_str(), d.scale),
            ("door_dungeon", "hall", 1.0)
        );
        assert_eq!(
            (d.encounter.as_str(), d.opens.as_str(), d.marks.as_str()),
            ("", "", "")
        );
        assert_eq!(c.origin, Vec3::new(296.0, 112.0, -160.0));
        assert_eq!(
            (c.yaw, c.encounter.as_str(), c.opens.as_str()),
            (180.0, "hall", "door_antechamber")
        );
    }

    #[test]
    fn a_post_is_placed_with_its_kind_and_the_door_its_key_is_for() {
        let kind = |key: &str| FixtureKind {
            key: key.into(),
            ..FixtureKind::default()
        };
        let chest = entity(&[
            ("classname", "gm_fixture"),
            ("key", "chest_hall"),
            ("kind", "chest_plain"),
            ("origin", "296 112 -160"),
            ("opens", "door_antechamber"),
            ("encounter", "hall"),
        ]);
        let posts = fixture_posts_in(&[chest, door("door_antechamber", "0"), door("odd", "0")]);
        let mut all = placed(&posts, &[kind("door_dungeon"), kind("chest_plain")]);
        assert_eq!((all[0].kind, all[0].opens), (1, Some(1)));
        assert_eq!(all[0].encounter, "hall");
        assert_eq!(
            (all[1].kind, all[1].opens, all[1].room.as_str()),
            (0, None, "hall")
        );
        assert_eq!(all[1].to_map(Vec3::X * 8.0), posts[1].to_map(Vec3::X * 8.0));
        all.truncate(1);
        assert_eq!(
            placed(&posts, &[]).iter().map(|p| p.kind).max(),
            Some(usize::MAX)
        );
    }

    #[test]
    fn its_frame_looks_the_way_on_and_is_exact_when_it_stands_square() {
        let at = |angle: &str, local: Vec3| fixture_posts_in(&[door("d", angle)])[0].to_map(local);
        let origin = Vec3::new(320.0, 256.0, -160.0);
        let ahead = Vec3::new(64.0, 0.0, 8.0);
        assert_eq!(at("0", ahead), origin + Vec3::new(64.0, 0.0, 8.0));
        assert_eq!(at("90", ahead), origin + Vec3::new(0.0, 64.0, 8.0));
        assert_eq!(at("180", ahead), origin + Vec3::new(-64.0, 0.0, 8.0));
        assert_eq!(at("270", ahead), origin + Vec3::new(0.0, -64.0, 8.0));
        // +Y is the left of who looks the way on.
        assert_eq!(
            at("270", Vec3::Y * 96.0),
            origin + Vec3::new(96.0, 0.0, 0.0)
        );
        let turned = fixture_posts_in(&[door("d", "270")]).remove(0);
        assert!(turned.is_square());
        assert_eq!(turned.to_own(turned.to_map(ahead)), ahead);
        let askew = fixture_posts_in(&[door("d", "30")]).remove(0);
        assert!(!askew.is_square());
        assert!((askew.to_own(askew.to_map(ahead)) - ahead).length() < 1e-3);
    }
}
