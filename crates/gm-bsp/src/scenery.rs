//! Props (docs/BUILDING.md, "Props"): the static models a map stands in itself. A `gm_prop`
//! entity names a model of `assets/scenery/scenery.toml` and where it stands; what makes it
//! solid and shadows the ground under it are brushes beside it in the map's source, compiled
//! into the world, so the mover, the nav grid and the baked light need not know of props.
//! The client draws them; the tools check them.

use glam::Vec3;

use crate::{Bsp, Entity};

/// When a prop is drawn: always, or by whether the character may travel to a zone (the
/// chained gate and the open one stand in the same place).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    /// `open:<zone>`: only while the way to that zone is open to the character.
    Open(String),
    /// `locked:<zone>`: only while it is not.
    Locked(String),
}

impl When {
    /// `open:<zone>` or `locked:<zone>`; anything else is not a condition.
    pub fn parse(text: &str) -> Option<When> {
        let (kind, zone) = text.split_once(':')?;
        let zone = zone.trim();
        if zone.is_empty() {
            return None;
        }
        match kind {
            "open" => Some(When::Open(zone.to_string())),
            "locked" => Some(When::Locked(zone.to_string())),
            _ => None,
        }
    }

    /// Whether the prop is drawn, given whether the way to the zone it names is open.
    pub fn shows(&self, open: impl Fn(&str) -> bool) -> bool {
        match self {
            When::Open(zone) => open(zone),
            When::Locked(zone) => !open(zone),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropPost {
    /// Key of the model (`assets/scenery/scenery.toml`).
    pub model: String,
    /// The model's foot on the ground.
    pub origin: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// `tier "detail"`: a lighter client may leave it out.
    pub detail: bool,
    pub when: Option<When>,
}

/// The most props one map may stand (budgets.toml `[art]` caps a zone's lower).
pub const MAX_PROP_POSTS: usize = 1024;

/// The `gm_prop`s among `entities`, in entity order. One without a model, an origin or a
/// positive scale is left out, and so is one whose `when` is not a condition: a prop that
/// should be hidden is never shown by a typing mistake.
pub fn props_in(entities: &[Entity]) -> Vec<PropPost> {
    entities
        .iter()
        .filter(|e| e.classname() == "gm_prop")
        .filter_map(|e| {
            let when = match e.get("when").filter(|w| !w.is_empty()) {
                Some(text) => Some(When::parse(text)?),
                None => None,
            };
            let scale = match e.get("scale") {
                Some(_) => e.f32("scale").filter(|s| *s > 0.0)?,
                None => 1.0,
            };
            Some(PropPost {
                model: e.get("model").filter(|m| !m.is_empty())?.to_string(),
                origin: e.origin()?,
                yaw: e.f32("angle").unwrap_or(0.0),
                scale,
                detail: e.get("tier") == Some("detail"),
                when,
            })
        })
        .take(MAX_PROP_POSTS)
        .collect()
}

impl Bsp {
    /// The `gm_prop`s of the map ([`props_in`]).
    pub fn props(&self) -> Vec<PropPost> {
        props_in(&self.entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::parse_entities;

    fn bsp_of(text: &str) -> Vec<PropPost> {
        props_in(&parse_entities(text).unwrap())
    }

    #[test]
    fn props_are_read_with_their_defaults_and_their_conditions() {
        let props = bsp_of(
            r#"{ "classname" "worldspawn" }
            { "classname" "gm_prop" "origin" "288 -1328 0" "model" "weapon_stand" }
            { "classname" "gm_prop" "origin" "1792 0 0" "model" "portcullis_chained" "angle" "90"
              "scale" "1.5" "tier" "detail" "when" "locked:arena" }
            { "classname" "gm_prop" "origin" "1792 0 0" "model" "portcullis" "when" "open:arena" }"#,
        );
        assert_eq!(props.len(), 3);
        assert_eq!(
            props[0],
            PropPost {
                model: "weapon_stand".into(),
                origin: Vec3::new(288.0, -1328.0, 0.0),
                yaw: 0.0,
                scale: 1.0,
                detail: false,
                when: None,
            }
        );
        assert_eq!(
            (props[1].yaw, props[1].scale, props[1].detail),
            (90.0, 1.5, true)
        );
        // The chained gate and the open one: exactly one of the two is drawn.
        for open in [false, true] {
            let shown: Vec<&str> = props[1..]
                .iter()
                .filter(|p| p.when.as_ref().is_none_or(|w| w.shows(|_| open)))
                .map(|p| p.model.as_str())
                .collect();
            assert_eq!(
                shown,
                [if open {
                    "portcullis"
                } else {
                    "portcullis_chained"
                }]
            );
        }
    }

    #[test]
    fn a_prop_that_cannot_be_placed_or_whose_condition_is_misspelt_is_left_out() {
        let props = bsp_of(
            r#"{ "classname" "gm_prop" "origin" "0 0 0" }
            { "classname" "gm_prop" "model" "barrel" }
            { "classname" "gm_prop" "origin" "0 0 0" "model" "barrel" "scale" "0" }
            { "classname" "gm_prop" "origin" "0 0 0" "model" "barrel" "when" "opened:arena" }
            { "classname" "gm_prop" "origin" "0 0 0" "model" "barrel" "when" "open:" }
            { "classname" "gm_prop" "origin" "8 0 0" "model" "barrel" "when" "" }"#,
        );
        assert_eq!(props.len(), 1);
        assert_eq!(props[0].origin.x, 8.0);
        assert_eq!(
            When::parse("locked: town"),
            Some(When::Locked("town".into()))
        );
    }
}
