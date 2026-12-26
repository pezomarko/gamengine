//! The fixtures' kinds and the raids' numbers (START.md 5, "Doors"): `fixtures.toml` and
//! `raid.toml`, read into the pack so that the zone and every client have one table.
//!
//! A kind says what a door or a chest is: its parts (each a rigid model of
//! `assets/fixtures`, where its origin stands when the fixture is shut, and the axis it
//! turns about or slides along), how far each part has moved in each state, what of it is
//! solid, and the scene `E` starts. Where a fixture stands is the map's (`gm_fixture`).

use std::collections::BTreeMap;

use gm_core::fixture::{
    Axis, Ease, FixtureIs, FixtureKind, FixturePart, FixtureStateDef, PartMove, RaidDef,
};
use serde::Deserialize;

use crate::ContentError;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct FixturesFile {
    #[serde(default)]
    kind: Vec<KindRow>,
}

fn reach() -> f32 {
    72.0
}

fn calm_s() -> f32 {
    2.0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KindRow {
    key: String,
    is: String,
    opening: Option<[f32; 2]>,
    #[serde(default = "reach")]
    reach: f32,
    #[serde(default = "calm_s")]
    calm_s: f32,
    #[serde(default)]
    body: String,
    #[serde(default)]
    key_model: String,
    #[serde(default)]
    key_ink: Option<[f32; 3]>,
    #[serde(default)]
    solid: Vec<[[f32; 3]; 2]>,
    #[serde(default)]
    parts: Vec<PartRow>,
    #[serde(default)]
    state: BTreeMap<String, StateRow>,
    #[serde(default)]
    press: BTreeMap<String, String>,
    #[serde(default)]
    points: BTreeMap<String, [f32; 3]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartRow {
    model: String,
    #[serde(default)]
    at: [f32; 3],
    #[serde(default)]
    yaw: f32,
    hinge: Option<String>,
    slide: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct StateRow {
    #[serde(default)]
    turn: Vec<f32>,
    #[serde(default)]
    secs: f32,
    ease: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RaidFile {
    #[serde(default)]
    raid: Vec<RaidRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RaidRow {
    map: String,
    ends: String,
    close_s: u16,
    #[serde(default)]
    tell_s: Vec<u16>,
    #[serde(default)]
    wait_s: u16,
    #[serde(default)]
    empty_s: u16,
    #[serde(default)]
    idle_s: u16,
    #[serde(default)]
    longest_s: u16,
    #[serde(default)]
    warn_s: u16,
    home: String,
}

fn invalid<T>(what: String) -> Result<T, ContentError> {
    Err(ContentError::Invalid(what))
}

/// A key as the models' table spells one: `[a-z][a-z0-9_]*`, at most 32 characters.
fn is_key(key: &str) -> bool {
    let rest = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    key.len() <= 32 && key.starts_with(|c: char| c.is_ascii_lowercase()) && key.chars().all(rest)
}

fn axis(word: &str) -> Option<Axis> {
    match word {
        "x" => Some(Axis::X),
        "y" => Some(Axis::Y),
        "z" => Some(Axis::Z),
        _ => None,
    }
}

fn ease(word: &str) -> Option<Ease> {
    match word {
        "linear" => Some(Ease::Linear),
        "smooth" => Some(Ease::Smooth),
        "out" => Some(Ease::Out),
        "back" => Some(Ease::Back),
        _ => None,
    }
}

fn part(kind: &str, row: &PartRow) -> Result<FixturePart, ContentError> {
    let moves = match (row.hinge.as_deref(), row.slide.as_deref()) {
        (Some(a), None) => axis(a).map(PartMove::Hinge),
        (None, Some(a)) => axis(a).map(PartMove::Slide),
        _ => None,
    };
    let Some(moves) = moves.filter(|_| is_key(&row.model)) else {
        return invalid(format!(
            "fixture kind {kind}: the part {:?} needs a model's key and one of `hinge` and \
             `slide`, an axis x, y or z",
            row.model
        ));
    };
    Ok(FixturePart {
        model: row.model.clone(),
        at: row.at,
        yaw: row.yaw,
        moves,
    })
}

fn kind(row: &KindRow) -> Result<FixtureKind, ContentError> {
    let key = &row.key;
    let Some(is) = FixtureIs::parse(&row.is).filter(|_| is_key(key)) else {
        return invalid(format!(
            "fixture kind {key:?}: a key of a to z, 0 to 9 and _, and `is` door or chest"
        ));
    };
    let opening = row.opening.unwrap_or_default();
    let wide = opening.iter().all(|v| *v > 0.0);
    if (is == FixtureIs::Door) != wide || row.opening.is_some() != wide {
        return invalid(format!(
            "fixture kind {key}: a door has an `opening` across and up, and nothing else has"
        ));
    }
    if !(row.reach > 0.0 && row.calm_s >= 0.0) || !(row.body.is_empty() || is_key(&row.body)) {
        return invalid(format!("fixture kind {key}: its reach, calm_s or body"));
    }
    let parts = row.parts.iter().map(|p| part(key, p));
    let parts = parts.collect::<Result<Vec<_>, _>>()?;
    let known = |name: &String| is.state(name).is_some();
    if let Some(odd) = row.state.keys().chain(row.press.keys()).find(|n| !known(n)) {
        return invalid(format!(
            "fixture kind {key}: {odd:?} is no state of a {} ({})",
            row.is,
            is.states().join(", ")
        ));
    }
    let mut states = Vec::new();
    for name in is.states() {
        let none = StateRow::default();
        let said = row.state.get(*name).unwrap_or(&none);
        let ease = said.ease.as_deref().map_or(Some(Ease::Linear), ease);
        let turn = match said.turn.len() {
            0 => vec![0.0; parts.len()],
            _ => said.turn.clone(),
        };
        let (Some(ease), true) = (ease, turn.len() == parts.len() && said.secs >= 0.0) else {
            return invalid(format!(
                "fixture kind {key}, state {name}: a `turn` for each of its {} parts, `secs` \
                 not under 0, and an `ease` linear, smooth, out or back",
                parts.len()
            ));
        };
        states.push(FixtureStateDef {
            parts: turn,
            secs: said.secs,
            ease,
            press: row.press.get(*name).cloned().unwrap_or_default(),
        });
    }
    Ok(FixtureKind {
        key: key.clone(),
        is,
        opening,
        reach: row.reach,
        calm_s: row.calm_s,
        body: row.body.clone(),
        key_model: row.key_model.clone(),
        key_ink: row.key_ink,
        solid: row.solid.clone(),
        parts,
        states,
        points: row.points.iter().map(|(k, v)| (k.clone(), *v)).collect(),
    })
}

/// The kinds of `fixtures.toml`; none for an empty text (a pack without the file).
pub fn load_fixtures(text: &str) -> Result<Vec<FixtureKind>, ContentError> {
    let file: FixturesFile = toml::from_str(text).map_err(|e| ContentError::Toml {
        path: "fixtures.toml".into(),
        source: e,
    })?;
    let mut kinds: Vec<FixtureKind> = Vec::new();
    for row in &file.kind {
        if kinds.iter().any(|k| k.key == row.key) {
            return invalid(format!(
                "fixture kind {} is in fixtures.toml twice",
                row.key
            ));
        }
        kinds.push(kind(row)?);
    }
    Ok(kinds)
}

/// The raids of `raid.toml`, a row a map; none for an empty text.
pub fn load_raids(text: &str) -> Result<Vec<RaidDef>, ContentError> {
    let file: RaidFile = toml::from_str(text).map_err(|e| ContentError::Toml {
        path: "raid.toml".into(),
        source: e,
    })?;
    let mut raids: Vec<RaidDef> = Vec::new();
    for r in &file.raid {
        let told = r.tell_s.iter().all(|s| *s > 0 && *s < r.close_s);
        let named = !r.map.is_empty() && !r.ends.is_empty() && !r.home.is_empty();
        if !(named && told && r.close_s > 0) {
            return invalid(format!(
                "raid of {:?}: it needs a map, the encounter it `ends` with, a `home`, a \
                 `close_s` over 0 and every `tell_s` under it",
                r.map
            ));
        }
        if raids.iter().any(|known| known.map == r.map) {
            return invalid(format!("raid.toml has two raids of the map {}", r.map));
        }
        raids.push(RaidDef {
            map: r.map.clone(),
            ends: r.ends.clone(),
            close_s: r.close_s,
            tell_s: r.tell_s.clone(),
            wait_s: r.wait_s,
            empty_s: r.empty_s,
            idle_s: r.idle_s,
            longest_s: r.longest_s,
            warn_s: r.warn_s,
            home: r.home.clone(),
        });
    }
    Ok(raids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::fixture::{chest, door};

    const DOOR: &str = r#"
[[kind]]
key = "door_dungeon"
is = "door"
opening = [192, 160]
parts = [
  { model = "door_dungeon_leaf", at = [4, -92, 0], hinge = "z" },
  { model = "door_dungeon_leaf", at = [4, 92, 0], yaw = 180, hinge = "z" },
]
state.open = { turn = [90, -90], secs = 1.2, ease = "smooth" }
press.shut = "door"

[[kind]]
key = "chest_plain"
is = "chest"
body = "chest_plain"
solid = [[[-13, -20, 0], [13, 20, 28]]]
parts = [{ model = "chest_plain_lid", at = [-11.4, 0, 16], hinge = "y" }]
state.open = { turn = [105], secs = 1.0, ease = "back" }
press.ready = "chest"
"#;

    #[test]
    fn a_kind_is_read_with_a_state_for_each_of_its_kinds_states() {
        let kinds = load_fixtures(DOOR).expect("the kinds are read");
        let (d, c) = (&kinds[0], &kinds[1]);
        assert_eq!(
            (d.is, d.opening, d.reach, d.calm_s),
            (FixtureIs::Door, [192.0, 160.0], 72.0, 2.0)
        );
        assert_eq!(d.parts[1].yaw, 180.0);
        assert_eq!(d.parts[0].moves, PartMove::Hinge(Axis::Z));
        assert_eq!(d.states.len(), 2);
        assert_eq!(d.states[door::SHUT as usize].parts, [0.0, 0.0]);
        assert_eq!(d.states[door::SHUT as usize].press, "door");
        let open = &d.states[door::OPEN as usize];
        assert_eq!(
            (open.parts.as_slice(), open.secs, open.ease),
            (&[90.0, -90.0][..], 1.2, Ease::Smooth)
        );
        assert_eq!(
            (c.is, c.body.as_str(), c.states.len()),
            (FixtureIs::Chest, "chest_plain", 3)
        );
        assert_eq!(c.parts[0].moves, PartMove::Hinge(Axis::Y));
        assert_eq!(c.states[chest::READY as usize].press, "chest");
        assert_eq!(c.states[chest::OPEN as usize].parts, [105.0]);
        assert_eq!(c.solid, [[[-13.0, -20.0, 0.0], [13.0, 20.0, 28.0]]]);
        assert!(load_fixtures("").unwrap().is_empty());
    }

    #[test]
    fn what_a_kind_cannot_be_is_refused_in_words() {
        let why = |text: &str| match load_fixtures(text) {
            Err(ContentError::Invalid(why)) => why,
            other => panic!("not refused: {:?}", other.map(|k| k.len())),
        };
        let with = |from: &str, to: &str| DOOR.replacen(from, to, 1);
        assert!(why(&with("is = \"door\"", "is = \"lever\"")).contains("door or chest"));
        assert!(why(&with("opening = [192, 160]\n", "")).contains("opening"));
        assert!(why(&with("body = \"chest_plain\"", "opening = [1, 1]")).contains("opening"));
        assert!(
            why(&with(
                "state.open = { turn = [90, -90]",
                "state.open = { turn = [90]"
            ))
            .contains("each of its 2 parts")
        );
        assert!(why(&with("press.shut", "press.ajar")).contains("no state of a door"));
        assert!(why(&with("hinge = \"z\"", "hinge = \"w\"")).contains("hinge"));
        assert!(why(&with("ease = \"smooth\"", "ease = \"bouncy\"")).contains("ease"));
        assert!(why(&with("key = \"chest_plain\"", "key = \"door_dungeon\"")).contains("twice"));
        assert!(load_fixtures(&with("press.shut = \"door\"", "colour = \"red\"")).is_err());
    }

    #[test]
    fn a_raid_is_a_row_a_map() {
        let text = "[[raid]]\nmap = \"dungeon\"\nends = \"warden\"\nclose_s = 180\ntell_s = [60, 10]\n\
                    wait_s = 15\nempty_s = 120\nidle_s = 300\nlongest_s = 3600\nwarn_s = 60\nhome = \"town\"\n";
        let raids = load_raids(text).expect("the raid is read");
        assert_eq!(raids.len(), 1);
        let r = &raids[0];
        assert_eq!(
            (r.map.as_str(), r.ends.as_str(), r.home.as_str()),
            ("dungeon", "warden", "town")
        );
        assert_eq!(
            (r.close_s, r.tell_s.as_slice(), r.wait_s, r.empty_s),
            (180, &[60, 10][..], 15, 120)
        );
        assert_eq!((r.idle_s, r.longest_s, r.warn_s), (300, 3600, 60));
        assert!(
            load_raids(&format!("{text}{text}")).is_err(),
            "two raids of one map"
        );
        assert!(load_raids(&text.replace("tell_s = [60, 10]", "tell_s = [600]")).is_err());
        assert!(load_raids(&text.replace("close_s = 180", "close_s = 0")).is_err());
        assert!(load_raids("").unwrap().is_empty());
    }
}
