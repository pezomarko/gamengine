//! Who plays what: the `[[play]]` rows of `anims.toml` (MODELS.md 9.1, LOOK.md 6.8): which
//! clip, on whose legs, along which of the weapon's paths a stance is drawn, for a hold, an
//! ability or a look. Read here and resolved here, against the names of a set: by
//! `gm-tools content build` when the bundle is made, and by the pose bench (LOOK.md 6.9) as
//! the owner changes them, so that both mean the same by a row.

use gm_core::sim::anim;
use gm_model::clips::{self, Play, hold};
use serde::Deserialize;

pub const FILE: &str = "anims.toml";

/// The stances a `[[play]]` row may name (VOCABULARY.md 14).
pub const STATES: [(&str, u8); 17] = [
    ("idle", anim::IDLE),
    ("run", anim::RUN),
    ("air", anim::AIR),
    ("windup", anim::WINDUP),
    ("swing", anim::SWING),
    ("recover", anim::RECOVER),
    ("dash", anim::DASH),
    ("dead", anim::DEAD),
    ("guard", anim::GUARD),
    ("parry", anim::PARRY),
    ("cast", anim::CAST),
    ("stagger", anim::STAGGER),
    ("command", anim::COMMAND),
    ("down", anim::DOWN),
    ("reload", anim::RELOAD),
    ("use", anim::USE),
    ("sit", anim::SIT),
];

/// The three stances of a swing, which a row's `state = "blow"` stands for.
const BLOW: [u8; 3] = [anim::WINDUP, anim::SWING, anim::RECOVER];

/// A `[[play]]` row.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayRow {
    pub state: String,
    #[serde(default = "any")]
    pub hold: String,
    pub clip: String,
    #[serde(default)]
    pub speed: u16,
    /// The clip whose hips and legs stand under this row's clip.
    #[serde(default)]
    pub legs: Option<String>,
    /// The ability whose own row this is.
    #[serde(default)]
    pub ability: Option<String>,
    /// The look whose own row this is (an official look's key, CONTENT.md 3.2).
    #[serde(default)]
    pub model: Option<String>,
    /// Laid over the stance's procedural pose.
    #[serde(default)]
    pub over: bool,
    /// On an idle row: the arms keep this clip's hold on the move.
    #[serde(default)]
    pub carry: bool,
    /// The second hand is on the haft through the row's clip, the hands apart as carried:
    /// "hold" (its palm as the hold's `second` lays it), "over" or "under".
    #[serde(default)]
    pub two: Option<String>,
    /// The path the weapon takes while the row plays: a `[blow.NAME]` of grips.toml.
    #[serde(default)]
    pub path: Option<String>,
    /// On a blow's row: the whole body turns once over the active part (`play::SPIN`).
    #[serde(default)]
    pub spin: bool,
}

fn any() -> String {
    ANY.to_string()
}

/// The hold of a row that names none.
pub const ANY: &str = "any";

pub fn state_name(state: u8) -> &'static str {
    let known = STATES.iter().find(|(_, s)| *s == state);
    known.map_or("?", |(name, _)| name)
}

/// The rows of a table's text, as it is written.
pub fn read(text: &str) -> Result<Vec<PlayRow>, String> {
    #[derive(Deserialize)]
    struct Rows {
        #[serde(default)]
        play: Vec<PlayRow>,
    }
    let rows: Rows = toml::from_str(text).map_err(|e| e.to_string())?;
    Ok(rows.play)
}

/// What the names in the rows are looked up in, each by its place.
pub struct Names<'a> {
    pub clips: &'a [&'a str],
    /// The named holds, in their order (a hold's id is its place, from 1).
    pub holds: &'a [String],
    /// The paths of grips.toml.
    pub paths: &'a [String],
    pub abilities: &'a [&'a str],
    pub models: &'a [&'a str],
}

/// The place of a hold's id by the name a row gives it.
pub fn hold_id(holds: &[String], name: &str) -> Option<u8> {
    match name {
        ANY => Some(hold::ANY),
        "empty" => Some(hold::EMPTY),
        "other" => Some(hold::OTHER),
        name => (holds.iter().position(|h| h == name)).map(|i| i as u8 + 1),
    }
}

/// The rows of a set, with the abilities and the looks they name.
#[derive(Clone, Debug, Default)]
pub struct Resolved {
    pub plays: Vec<Play>,
    pub abilities: Vec<String>,
    pub models: Vec<String>,
}

/// A name's place in a list, put there if it is not.
fn placed(list: &mut Vec<String>, name: &str) -> u16 {
    let known = list.iter().position(|n| n == name);
    known.unwrap_or_else(|| {
        list.push(name.to_string());
        list.len() - 1
    }) as u16
}

impl Resolved {
    /// One row more (a `blow` is three), or what is wrong with it.
    pub fn add(&mut self, row: &PlayRow, names: &Names<'_>) -> Result<(), String> {
        let clip = |key: &str| names.clips.iter().position(|c| *c == key);
        let states: &[u8] = match STATES.iter().find(|(n, _)| *n == row.state) {
            Some((_, state)) => std::slice::from_ref(state),
            None if row.state == "blow" => &BLOW,
            None => return Err("no such state".into()),
        };
        let (Some(held), Some(at)) = (hold_id(names.holds, &row.hold), clip(&row.clip)) else {
            return Err("no such hold or clip".into());
        };
        let legs = match &row.legs {
            Some(key) => clip(key).ok_or(format!("no clip `{key}` for its legs"))? as u16,
            None => clips::NONE,
        };
        if let Some(key) = &row.ability
            && !names.abilities.contains(&key.as_str())
        {
            return Err(format!("no ability `{key}`"));
        }
        if let Some(key) = &row.model
            && !names.models.contains(&key.as_str())
        {
            return Err(format!(
                "no look `{key}` (a model of avatars.toml or of a creature)"
            ));
        }
        if row.carry && states != [anim::IDLE] {
            return Err("`carry` is an idle row's".into());
        }
        if row.spin && !states.contains(&anim::SWING) {
            return Err("`spin` is a blow's row's: it turns over the active part".into());
        }
        let two = match row.two.as_deref() {
            None => 0,
            Some("hold") => clips::play::TWO,
            Some("over") => clips::play::TWO | clips::play::TWO_OVER,
            Some("under") => clips::play::TWO | clips::play::TWO_UNDER,
            Some(_) => return Err("`two` is \"hold\", \"over\" or \"under\"".into()),
        };
        let path = match &row.path {
            Some(name) => {
                let at = names.paths.iter().position(|p| p == name);
                at.ok_or(format!("no path `{name}` ([blow.{name}] of grips.toml)"))? as u8
            }
            None => clips::NO_PATH,
        };
        let flags = if row.over { clips::play::OVER } else { 0 }
            | if row.carry { clips::play::CARRY } else { 0 }
            | if row.spin { clips::play::SPIN } else { 0 }
            | two;
        let own = |list: &mut Vec<String>, key: &Option<String>| {
            key.as_ref().map_or(clips::NONE, |key| placed(list, key))
        };
        let ability = own(&mut self.abilities, &row.ability);
        let model = own(&mut self.models, &row.model);
        self.plays.extend(states.iter().map(|state| Play {
            state: *state,
            hold: held,
            clip: at as u16,
            speed: row.speed,
            legs,
            ability,
            model,
            flags,
            path,
        }));
        Ok(())
    }
}
