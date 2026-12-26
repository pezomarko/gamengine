//! The sound sets (CONTENT.md 3 and 5.1, SOUND.md 2.1, FEEL.md 4): `sounds.toml`, a set to a
//! key, a line to each beat the set is heard by. An ability's row names its set with `sound`;
//! a row without one is heard by the sets of its verbs, `verb/<verb>` (`gm_model::sound::
//! VERBS`), which the table must have, so that what is heard today is the table's and not a
//! special case in the client; a status's beats are its set's, `status/<name>`. Patches stay
//! code (`gm_model::sound`): a line names one, and the check refuses a name it does not know,
//! a set a row names, a beat, a field, a patch, a place, and a number the mixer would not
//! play as written. Every problem is listed, each in a sentence that names its row.

use std::path::Path;

use gm_model::manifest::{SoundLayer, SoundLine, SoundSetEntry};
use gm_model::sound::{Beat, Cue, KINDS, PLACES, VARY_BY, VERBS};

use crate::looks::{AbilityLook, valid_key};

/// The table, in the content directory.
pub const FILE: &str = "sounds.toml";
/// The playback steps a line may ask for: the mixer's own clamp (SOUND.md 4).
pub const PITCHES: (f32, f32) = (0.25, 4.0);
/// The most a pitch may vary by, either way (today's steps and blows vary by 0.08).
pub const MAX_VARY: f32 = 0.5;
/// The most of one line that may start in a frame: the voices (SOUND.md 4).
pub const MAX_MOST: u8 = 32;
/// The longest a line may wait after its beat (a reload's last click is 2.58 s in).
pub const MAX_AFTER_MS: u16 = 10_000;
/// The farthest a line may be heard: four times every sound's 2,048 (SOUND.md 3.1).
pub const MAX_FAR: f32 = 8192.0;

/// The fields of a line, and of its layer.
const FIELDS: [&str; 12] = [
    "patch", "pitch", "vary", "gain", "at", "stop", "most", "layer", "after_ms", "reach", "kind",
    "vary_by",
];
const LAYER_FIELDS: [&str; 3] = ["patch", "pitch", "gain"];

/// A line's pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pitch {
    /// The playback step: 2 is an octave up and half as long.
    Step(f32),
    /// The patch's length over the cast's (`pitch = "charge"`): a charge that ends on the
    /// release whatever the cast's time.
    Charge,
}

/// A second patch started with a line, from its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub patch: Cue,
    pub pitch: f32,
    pub gain: f32,
}

/// What a beat of a set plays.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub beat: Beat,
    pub patch: Cue,
    pub pitch: Pitch,
    /// Plus or minus this share of the pitch, by whose it is and how many have started.
    pub vary: f32,
    /// Times the distance's gain.
    pub gain: f32,
    /// Where it is heard from (`gm_model::sound::PLACES`); none: where its beat is.
    pub at: Option<String>,
    /// The beats that stop it; none: it runs out.
    pub stop: Vec<Beat>,
    /// At most this many of it start in one frame, the nearest; 0: no more than the frame's.
    pub most: u8,
    pub layer: Option<Layer>,
    /// Milliseconds after its beat it starts (`after_ms`); 0: with it.
    pub after_ms: u16,
    /// Its reach: the units at which it is at half its gain, and the farthest it is heard;
    /// none: every sound's (SOUND.md 3.1).
    pub reach: Option<(f32, f32)>,
    /// The kind of blow it is for (`gm_model::sound::KINDS`); none: every blow.
    pub kind: Option<String>,
    /// Its `vary` spreads by whose it is alone (`vary_by = "body"`).
    pub by_body: bool,
}

/// A set: its key and its lines, a beat once or as a list of lines (each played when its
/// blow's kind is its own, after its delay).
#[derive(Clone, Debug, PartialEq)]
pub struct SoundSet {
    pub key: String,
    pub lines: Vec<Line>,
}

impl SoundSet {
    /// A beat's first line.
    pub fn line(&self, beat: Beat) -> Option<&Line> {
        self.lines.iter().find(|l| l.beat == beat)
    }

    /// Every line of a beat, in the table's order.
    pub fn lines_of(&self, beat: Beat) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(move |l| l.beat == beat)
    }
}

/// Every set of the table, in its order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundSets {
    pub sets: Vec<SoundSet>,
}

/// The beats' names, for a sentence.
fn beat_names() -> String {
    Beat::ALL.map(Beat::name).join(", ")
}

/// A TOML number as an `f32`, an integer too.
fn number(v: &toml::Value) -> Option<f32> {
    v.as_float()
        .or_else(|| v.as_integer().map(|i| i as f64))
        .map(|f| f as f32)
        .filter(|f| f.is_finite())
}

/// The patch a line or a layer names: one of the synthesiser's, and no loop.
fn patch_of(owner: &str, v: Option<&toml::Value>, problems: &mut Vec<String>) -> Option<Cue> {
    let Some(v) = v else {
        problems.push(format!(
            "{owner}: no `patch`: a line names the patch it plays"
        ));
        return None;
    };
    let Some(name) = v.as_str() else {
        problems.push(format!("{owner}: `patch` is a patch's name"));
        return None;
    };
    match Cue::named(name) {
        None => {
            problems.push(format!(
                "{owner}: patch `{name}` is none of the synthesiser's (SOUND.md 2: {})",
                Cue::ALL.map(Cue::name).join(", ")
            ));
            None
        }
        Some(cue) if cue.is_loop() => {
            problems.push(format!(
                "{owner}: patch `{name}` is a loop, the air's, and no beat plays it"
            ));
            None
        }
        Some(cue) => Some(cue),
    }
}

/// A number field in `[lo, hi]` (or `(lo, hi]` when `open`), or its default when absent.
#[allow(clippy::too_many_arguments)]
fn ranged(
    owner: &str,
    t: &toml::Table,
    field: &str,
    default: f32,
    (lo, hi): (f32, f32),
    open: bool,
    problems: &mut Vec<String>,
) -> f32 {
    let Some(v) = t.get(field) else {
        return default;
    };
    match number(v) {
        Some(x) if (if open { x > lo } else { x >= lo }) && x <= hi => x,
        _ => {
            let from = if open { "over" } else { "from" };
            problems.push(format!(
                "{owner}: {field} {v} is not a number {from} {lo} to {hi}"
            ));
            default
        }
    }
}

fn layer_of(owner: &str, v: &toml::Value, problems: &mut Vec<String>) -> Option<Layer> {
    let owner = format!("{owner}, its layer");
    let Some(t) = v.as_table() else {
        problems.push(format!(
            "{owner}: a layer is a table: {{ patch = \"dash\", pitch = 0.8, gain = 0.45 }}"
        ));
        return None;
    };
    for k in t.keys() {
        if !LAYER_FIELDS.contains(&k.as_str()) {
            problems.push(format!(
                "{owner}: `{k}` is no field of a layer ({})",
                LAYER_FIELDS.join(", ")
            ));
        }
    }
    let patch = patch_of(&owner, t.get("patch"), problems);
    let pitch = ranged(&owner, t, "pitch", 1.0, PITCHES, false, problems);
    let gain = ranged(&owner, t, "gain", 1.0, (0.0, 1.0), true, problems);
    Some(Layer {
        patch: patch?,
        pitch,
        gain,
    })
}

/// One beat's line of a set.
fn line_of(set: &str, beat: &str, v: &toml::Value, problems: &mut Vec<String>) -> Option<Line> {
    let Some(b) = Beat::named(beat) else {
        problems.push(format!(
            "{FILE}: set {set}: `{beat}` is no beat (the beats: {})",
            beat_names()
        ));
        return None;
    };
    let owner = format!("{FILE}: set {set}, beat {beat}");
    let Some(t) = v.as_table() else {
        problems.push(format!(
            "{owner}: a line is a table: {{ patch = \"swing\", pitch = 1.0, gain = 1.0 }}"
        ));
        return None;
    };
    for k in t.keys() {
        if !FIELDS.contains(&k.as_str()) {
            problems.push(format!(
                "{owner}: `{k}` is no field of a line ({})",
                FIELDS.join(", ")
            ));
        }
    }
    let patch = patch_of(&owner, t.get("patch"), problems);
    let pitch = match t.get("pitch") {
        None => Pitch::Step(1.0),
        Some(toml::Value::String(s)) if s == "charge" => Pitch::Charge,
        Some(v) => match number(v) {
            Some(x) if (PITCHES.0..=PITCHES.1).contains(&x) => Pitch::Step(x),
            _ => {
                problems.push(format!(
                    "{owner}: pitch {v} is neither a number from {} to {} nor \"charge\"",
                    PITCHES.0, PITCHES.1
                ));
                Pitch::Step(1.0)
            }
        },
    };
    let vary = ranged(&owner, t, "vary", 0.0, (0.0, MAX_VARY), false, problems);
    let gain = ranged(&owner, t, "gain", 1.0, (0.0, 1.0), true, problems);
    let at = match t.get("at") {
        None => None,
        Some(v) => match v.as_str() {
            Some(a) if PLACES.contains(&a) => Some(a.to_string()),
            _ => {
                problems.push(format!(
                    "{owner}: at {v} is no place a sound is heard from ({})",
                    PLACES.join(", ")
                ));
                None
            }
        },
    };
    let mut stop = Vec::new();
    match t.get("stop") {
        None => {}
        Some(toml::Value::Array(beats)) => {
            for s in beats {
                match s.as_str().and_then(Beat::named) {
                    Some(b) => stop.push(b),
                    None => problems.push(format!(
                        "{owner}: stop names {s}, which is no beat ({})",
                        beat_names()
                    )),
                }
            }
        }
        Some(v) => problems.push(format!(
            "{owner}: stop is a list of the beats that stop it, not {v}"
        )),
    }
    let most = match t.get("most") {
        None => 0,
        Some(v) => match v.as_integer() {
            Some(n) if (1..=MAX_MOST as i64).contains(&n) => n as u8,
            _ => {
                problems.push(format!(
                    "{owner}: most {v} is not a whole number from 1 to {MAX_MOST}"
                ));
                0
            }
        },
    };
    let layer = t.get("layer").and_then(|v| layer_of(&owner, v, problems));
    let after_ms = match t.get("after_ms") {
        None => 0,
        Some(v) => match v.as_integer() {
            Some(n) if (0..=MAX_AFTER_MS as i64).contains(&n) => n as u16,
            _ => {
                problems.push(format!(
                    "{owner}: after_ms {v} is not a whole number of milliseconds from 0 to \
                     {MAX_AFTER_MS}"
                ));
                0
            }
        },
    };
    let reach = t.get("reach").and_then(|v| reach_of(&owner, v, problems));
    let kind = match t.get("kind") {
        None => None,
        Some(v) => match v.as_str() {
            Some(k) if KINDS.contains(&k) => Some(k.to_string()),
            _ => {
                problems.push(format!(
                    "{owner}: kind {v} is no kind of blow ({})",
                    KINDS.join(", ")
                ));
                None
            }
        },
    };
    let by_body = match t.get("vary_by") {
        None => false,
        Some(v) => match v.as_str() {
            Some(by) if VARY_BY.contains(&by) => by == "body",
            _ => {
                problems.push(format!(
                    "{owner}: vary_by {v} is neither of {}",
                    VARY_BY.join(", ")
                ));
                false
            }
        },
    };
    Some(Line {
        beat: b,
        patch: patch?,
        pitch,
        vary,
        gain,
        at,
        stop,
        most,
        layer,
        after_ms,
        reach,
        kind,
        by_body,
    })
}

/// A line's reach: `{ half = 768, far = 4096 }`, the units at which it is at half its gain
/// and the farthest it is heard, `half` over 0 and no more than `far`, `far` to `MAX_FAR`.
fn reach_of(owner: &str, v: &toml::Value, problems: &mut Vec<String>) -> Option<(f32, f32)> {
    let Some(t) = v.as_table() else {
        problems.push(format!(
            "{owner}: reach is a table: {{ half = 768, far = 4096 }} (units)"
        ));
        return None;
    };
    for k in t.keys() {
        if !["half", "far"].contains(&k.as_str()) {
            problems.push(format!("{owner}: `{k}` is no field of a reach (half, far)"));
        }
    }
    let (Some(half), Some(far)) = (
        t.get("half").and_then(number),
        t.get("far").and_then(number),
    ) else {
        problems.push(format!(
            "{owner}: a reach says both `half` and `far`, in units"
        ));
        return None;
    };
    if !(far > 0.0 && far <= MAX_FAR && half > 0.0 && half <= far) {
        problems.push(format!(
            "{owner}: reach half {half} far {far}: half over 0 and no more than far, far to \
             {MAX_FAR}"
        ));
        return None;
    }
    Some((half, far))
}

/// A beat's lines: one table, or a list of them (several timed lines, or a line a kind).
fn lines_of(set: &str, beat: &str, v: &toml::Value, problems: &mut Vec<String>) -> Vec<Line> {
    match v {
        toml::Value::Array(items) => {
            if items.is_empty() {
                problems.push(format!(
                    "{FILE}: set {set}, beat {beat}: an empty list: a beat's list holds its lines"
                ));
            }
            items
                .iter()
                .filter_map(|item| line_of(set, beat, item, problems))
                .collect()
        }
        _ => line_of(set, beat, v, problems).into_iter().collect(),
    }
}

impl SoundSets {
    /// `sounds.toml` of a content directory, read and checked against its abilities' rows.
    pub fn load_dir(dir: &Path, abilities: &[AbilityLook]) -> Result<SoundSets, Vec<String>> {
        let path = dir.join(FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| {
            vec![format!(
                "{}: {e} (the sound sets: a row without `sound` is heard by the set of its verb)",
                path.display()
            )]
        })?;
        SoundSets::load_str(&text, abilities)
    }

    /// The table read and checked: every set, beat, field, patch, place and number, the
    /// verbs' sets there, and every set a row of `abilities` names. Every problem is listed.
    pub fn load_str(text: &str, abilities: &[AbilityLook]) -> Result<SoundSets, Vec<String>> {
        let doc: toml::Table = toml::from_str(text).map_err(|e| vec![format!("{FILE}: {e}")])?;
        let mut problems = Vec::new();
        let mut sets = SoundSets::default();
        for (k, _) in doc.iter().filter(|(k, _)| k.as_str() != "set") {
            problems.push(format!(
                "{FILE}: `{k}` is no part of the table: its rows are `[[set]]`"
            ));
        }
        let rows = match doc.get("set") {
            None => &Vec::new(),
            Some(toml::Value::Array(rows)) => rows,
            Some(_) => {
                problems.push(format!("{FILE}: `set` is a list of rows: `[[set]]`"));
                &Vec::new()
            }
        };
        for (i, row) in rows.iter().enumerate() {
            let Some(row) = row.as_table() else {
                problems.push(format!("{FILE}: set {}: a row is a table", i + 1));
                continue;
            };
            let Some(key) = row.get("key").and_then(|k| k.as_str()) else {
                problems.push(format!(
                    "{FILE}: set {} has no `key`: an ability's row names its set by it",
                    i + 1
                ));
                continue;
            };
            if !valid_key(key) {
                problems.push(format!(
                    "{FILE}: set `{key}`: the key is not a key (lowercase letters, digits, `_`, \
                     one `/`)"
                ));
                continue;
            }
            if sets.get(key).is_some() {
                problems.push(format!(
                    "{FILE}: set {key}: two sets have this key; a key is one set's"
                ));
                continue;
            }
            if let Some(verb) = key.strip_prefix("verb/")
                && !VERBS.contains(&verb)
            {
                problems.push(format!(
                    "{FILE}: set {key}: `{verb}` is no verb ({}): a `verb/` set is one verb's",
                    VERBS.join(", ")
                ));
            }
            if let Some(status) = key.strip_prefix("status/")
                && !gm_core::vocab::Status::ALL
                    .iter()
                    .any(|s| s.name() == status)
            {
                problems.push(format!(
                    "{FILE}: set {key}: `{status}` is no status: a `status/` set is one \
                     status's"
                ));
            }
            let mut lines = Vec::new();
            for (beat, v) in row.iter().filter(|(k, _)| k.as_str() != "key") {
                lines.extend(lines_of(key, beat, v, &mut problems));
            }
            // (The table's own order of the beats, not TOML's: the contract's; a beat's
            // lines in their list's order.)
            lines.sort_by_key(|l| l.beat as u8);
            sets.sets.push(SoundSet {
                key: key.to_string(),
                lines,
            });
        }
        for verb in VERBS {
            let key = format!("verb/{verb}");
            if sets.get(&key).is_none() {
                problems.push(format!(
                    "{FILE}: no set {key}: an ability whose row names no `sound` is heard by \
                     the set of the verb that makes each beat"
                ));
            }
        }
        for a in abilities {
            if let Some(s) = &a.sound
                && sets.get(s).is_none()
            {
                problems.push(format!(
                    "ability {}: sound `{s}` is no set of {FILE}",
                    a.key
                ));
            }
        }
        if problems.is_empty() {
            Ok(sets)
        } else {
            Err(problems)
        }
    }

    pub fn get(&self, key: &str) -> Option<&SoundSet> {
        self.sets.iter().find(|s| s.key == key)
    }

    /// The sets as the manifest carries them (CONTENT.md 5.2): beats, patches and places by
    /// name.
    pub fn entries(&self) -> Vec<SoundSetEntry> {
        self.sets
            .iter()
            .map(|s| SoundSetEntry {
                key: s.key.clone(),
                lines: s
                    .lines
                    .iter()
                    .map(|l| SoundLine {
                        beat: l.beat.name().to_string(),
                        patch: l.patch.name().to_string(),
                        pitch: match l.pitch {
                            Pitch::Step(p) => p,
                            Pitch::Charge => 1.0,
                        },
                        charge: l.pitch == Pitch::Charge,
                        vary: l.vary,
                        gain: l.gain,
                        at: l.at.clone(),
                        stop: l.stop.iter().map(|b| b.name().to_string()).collect(),
                        most: l.most,
                        layer: l.layer.as_ref().map(|y| SoundLayer {
                            patch: y.patch.name().to_string(),
                            pitch: y.pitch,
                            gain: y.gain,
                        }),
                        after_ms: l.after_ms,
                        half: l.reach.map_or(0.0, |r| r.0),
                        far: l.reach.map_or(0.0, |r| r.1),
                        kind: l.kind.clone(),
                        by_body: l.by_body,
                    })
                    .collect(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The verbs' sets, today's sounds: what every table of a test begins with.
    const VERB_SETS: &str = r#"
[[set]]
key = "verb/melee_arc"
strike = { patch = "swing", vary = 0.08 }
hit = { patch = "hit", vary = 0.08 }
[[set]]
key = "verb/projectile"
cast = { patch = "cast" }
release = { patch = "launch" }
impact = { patch = "impact" }
impact_body = { patch = "impact" }
hit = { patch = "hit", vary = 0.08 }
[[set]]
key = "verb/area_effect"
cast = { patch = "cast" }
release = { patch = "burst" }
impact = { patch = "burst" }
hit = { patch = "hit", vary = 0.08 }
[[set]]
key = "verb/apply_status"
cast = { patch = "cast" }
hit = { patch = "hit", vary = 0.08 }
[[set]]
key = "verb/move_self"
cast = { patch = "cast" }
release = { patch = "dash" }
hit = { patch = "hit", vary = 0.08 }
[[set]]
key = "verb/guard"
parried = { patch = "parry" }
hit = { patch = "hit", vary = 0.08 }
"#;

    /// A row that names a set, beside one that names none.
    fn rows(sound: Option<&str>) -> Vec<AbilityLook> {
        vec![
            AbilityLook {
                key: "sword".into(),
                ..Default::default()
            },
            AbilityLook {
                key: "firebolt".into(),
                sound: sound.map(str::to_string),
                ..Default::default()
            },
        ]
    }

    /// The table of a test: the verbs' sets and `more`.
    fn load(more: &str, sound: Option<&str>) -> Result<SoundSets, Vec<String>> {
        SoundSets::load_str(&format!("{VERB_SETS}{more}"), &rows(sound))
    }

    /// What a refused table says: its one problem, which must name `row` and say `what`.
    fn refused(more: &str, sound: Option<&str>, row: &str, what: &str) {
        let problems = load(more, sound).expect_err(more);
        assert!(
            problems.iter().any(|p| p.contains(row) && p.contains(what)),
            "`{more}`: no problem names {row:?} with {what:?}: {problems:?}"
        );
    }

    /// CONTENT.md 3: the shipped table reads, has a set for every verb, and every row's
    /// `sound` names one of its sets.
    #[test]
    fn the_shipped_table_reads_and_has_every_verb_s_set() {
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
        let looks = crate::looks::Looks::load_dir(dir).unwrap();
        let sets = SoundSets::load_dir(dir, &looks.abilities).unwrap();
        for verb in VERBS {
            assert!(sets.get(&format!("verb/{verb}")).is_some(), "{verb}");
        }
        // Today's swing is the blow's strike, varied as before (SOUND.md 3.1).
        let strike = sets
            .get("verb/melee_arc")
            .and_then(|s| s.line(Beat::Strike))
            .unwrap();
        assert_eq!(
            (strike.patch, strike.pitch, strike.vary, strike.gain),
            (Cue::Swing, Pitch::Step(1.0), 0.08, 1.0)
        );
    }

    /// SOUND.md 2.1: every field of a line is read as written, and travels to the manifest.
    #[test]
    fn a_set_of_its_own_is_read_field_by_field() {
        let sets = load(
            r#"
[[set]]
key = "firebolt"
cast = { patch = "cast", pitch = "charge", gain = 0.7, at = "head", stop = ["release", "cut"] }
release = { patch = "launch", pitch = 1.15, gain = 0.8, at = "spawn", layer = { patch = "dash", pitch = 0.8, gain = 0.45 } }
caught = { patch = "impact", pitch = 1.2, vary = 0.05, gain = 0.6, most = 3 }
"#,
            Some("firebolt"),
        )
        .unwrap();
        let set = sets.get("firebolt").unwrap();
        assert_eq!(
            set.lines.iter().map(|l| l.beat).collect::<Vec<_>>(),
            [Beat::Cast, Beat::Release, Beat::Caught]
        );
        let cast = set.line(Beat::Cast).unwrap();
        assert_eq!(cast.pitch, Pitch::Charge);
        assert_eq!(cast.stop, [Beat::Release, Beat::Cut]);
        assert_eq!(cast.at.as_deref(), Some("head"));
        let release = set.line(Beat::Release).unwrap();
        assert_eq!(
            release.layer,
            Some(Layer {
                patch: Cue::Dash,
                pitch: 0.8,
                gain: 0.45
            })
        );
        let caught = set.line(Beat::Caught).unwrap();
        assert_eq!((caught.vary, caught.most, caught.gain), (0.05, 3, 0.6));
        // The manifest's entry says the same by name.
        let entry = sets
            .entries()
            .into_iter()
            .find(|e| e.key == "firebolt")
            .unwrap();
        assert_eq!(entry.lines[0].beat, "cast");
        assert!(entry.lines[0].charge);
        assert_eq!(entry.lines[0].stop, ["release", "cut"]);
        assert_eq!(entry.lines[1].layer.as_ref().unwrap().patch, "dash");
        assert_eq!(
            (entry.lines[2].patch.as_str(), entry.lines[2].most),
            ("impact", 3)
        );
    }

    /// SOUND.md 2.1 (AP6b, the Soldier's kit): a line's delay, its reach, the kind of blow
    /// it is for and its spread by the body are read as written; a beat may be a list of
    /// lines, kept in the list's order; all of it travels to the manifest.
    #[test]
    fn a_line_s_delay_reach_kind_and_spread_are_read() {
        let sets = load(
            r#"
[[set]]
key = "firebolt"
release = { patch = "gunshot", vary = 0.03, vary_by = "body", reach = { half = 768, far = 4096 } }
reload = [
  { patch = "click", pitch = 0.8, gain = 0.4, after_ms = 50, reach = { half = 128, far = 400 } },
  { patch = "ram", gain = 0.45, after_ms = 950 },
]
blocked = [
  { patch = "shield_wood", pitch = 1.1, gain = 0.7, kind = "slash", layer = { patch = "shield_iron", pitch = 1.0, gain = 0.55 } },
  { patch = "blunt_hit", pitch = 0.6, gain = 0.5, kind = "heavy" },
]
"#,
            Some("firebolt"),
        )
        .unwrap();
        let set = sets.get("firebolt").unwrap();
        let release = set.line(Beat::Release).unwrap();
        assert_eq!(
            (release.reach, release.by_body),
            (Some((768.0, 4096.0)), true)
        );
        type Timed = (Cue, u16, Option<(f32, f32)>);
        let reload: Vec<Timed> = set
            .lines_of(Beat::Reload)
            .map(|l| (l.patch, l.after_ms, l.reach))
            .collect();
        assert_eq!(
            reload,
            [
                (Cue::Click, 50, Some((128.0, 400.0))),
                (Cue::Ram, 950, None)
            ]
        );
        let kinds: Vec<Option<&str>> = set
            .lines_of(Beat::Blocked)
            .map(|l| l.kind.as_deref())
            .collect();
        assert_eq!(kinds, [Some("slash"), Some("heavy")]);
        let entry = sets
            .entries()
            .into_iter()
            .find(|e| e.key == "firebolt")
            .unwrap();
        let by_beat = |b: &str| {
            entry
                .lines
                .iter()
                .filter(|l| l.beat == b)
                .collect::<Vec<_>>()
        };
        assert_eq!(by_beat("reload").len(), 2);
        assert_eq!(
            (
                by_beat("reload")[0].after_ms,
                by_beat("reload")[0].half,
                by_beat("reload")[0].far
            ),
            (50, 128.0, 400.0)
        );
        assert_eq!(
            (by_beat("reload")[1].half, by_beat("reload")[1].far),
            (0.0, 0.0)
        );
        assert_eq!(by_beat("blocked")[1].kind.as_deref(), Some("heavy"));
        assert!(by_beat("release")[0].by_body);
    }

    /// CONTENT.md 5.1: a row that names a set the table does not have is refused, by the row.
    #[test]
    fn an_unknown_set_is_refused_by_its_row() {
        refused(
            "",
            Some("fire_bolt"),
            "ability firebolt",
            "`fire_bolt` is no set",
        );
    }

    #[test]
    fn an_unknown_patch_is_refused_by_its_set_and_beat() {
        // (`fire_charge` until it was made, AP7a: a name no patch will have.)
        refused(
            "[[set]]\nkey = \"firebolt\"\ncast = { patch = \"not_a_patch\" }\n",
            None,
            "set firebolt, beat cast",
            "patch `not_a_patch` is none of the synthesiser's",
        );
    }

    #[test]
    fn an_unknown_beat_is_refused_by_its_set() {
        refused(
            "[[set]]\nkey = \"firebolt\"\nwhoosh = { patch = \"cast\" }\n",
            None,
            "set firebolt",
            "`whoosh` is no beat",
        );
    }

    #[test]
    fn an_unknown_field_is_refused_by_its_set_and_beat() {
        refused(
            "[[set]]\nkey = \"firebolt\"\ncast = { patch = \"cast\", pich = 1.2 }\n",
            None,
            "set firebolt, beat cast",
            "`pich` is no field of a line",
        );
    }

    /// The rest of what the check refuses, each with the row it names.
    #[test]
    fn every_other_refusal_names_its_row() {
        let set = |line: &str| format!("[[set]]\nkey = \"firebolt\"\n{line}\n");
        for (more, row, what) in [
            (
                set("cast = { patch = \"wind\" }"),
                "set firebolt, beat cast",
                "is a loop",
            ),
            (
                set("cast = { pitch = 1.0 }"),
                "set firebolt, beat cast",
                "no `patch`",
            ),
            (
                set("cast = { patch = 3 }"),
                "set firebolt, beat cast",
                "a patch's name",
            ),
            (
                set("cast = \"cast\""),
                "set firebolt, beat cast",
                "a line is a table",
            ),
            (
                set("cast = { patch = \"cast\", pitch = 5.0 }"),
                "beat cast",
                "pitch 5.0 is neither",
            ),
            (
                set("cast = { patch = \"cast\", pitch = \"fast\" }"),
                "beat cast",
                "nor \"charge\"",
            ),
            (
                set("cast = { patch = \"cast\", vary = 0.9 }"),
                "beat cast",
                "vary 0.9",
            ),
            (
                set("cast = { patch = \"cast\", gain = 0 }"),
                "beat cast",
                "gain 0",
            ),
            (
                set("cast = { patch = \"cast\", gain = 1.5 }"),
                "beat cast",
                "gain 1.5",
            ),
            (
                set("cast = { patch = \"cast\", at = \"hand\" }"),
                "beat cast",
                "no place",
            ),
            (
                set("cast = { patch = \"cast\", stop = [\"end\"] }"),
                "beat cast",
                "no beat",
            ),
            (
                set("cast = { patch = \"cast\", stop = \"release\" }"),
                "beat cast",
                "a list of the beats",
            ),
            (
                set("cast = { patch = \"cast\", most = 0 }"),
                "beat cast",
                "most 0",
            ),
            (
                set("cast = { patch = \"cast\", most = 2.5 }"),
                "beat cast",
                "most 2.5",
            ),
            (
                set("cast = { patch = \"cast\", layer = { patch = \"drum\" } }"),
                "beat cast, its layer",
                "patch `drum`",
            ),
            (
                set("cast = { patch = \"cast\", layer = { patch = \"dash\", stop = [] } }"),
                "beat cast, its layer",
                "`stop` is no field of a layer",
            ),
            (
                set(
                    "cast = { patch = \"cast\", layer = { patch = \"dash\", pitch = \"charge\" } }",
                ),
                "beat cast, its layer",
                "pitch",
            ),
            (
                set("cast = { patch = \"cast\", layer = \"dash\" }"),
                "beat cast, its layer",
                "a layer is a table",
            ),
            (
                "[[set]]\nkey = \"Fire Bolt\"\n".to_string(),
                "set `Fire Bolt`",
                "not a key",
            ),
            (
                "[[set]]\ncast = { patch = \"cast\" }\n".to_string(),
                "set 7",
                "no `key`",
            ),
            (
                "[[set]]\nkey = \"verb/guard\"\n".to_string(),
                "set verb/guard",
                "two sets have this key",
            ),
            (
                "[[set]]\nkey = \"verb/swing\"\n".to_string(),
                "set verb/swing",
                "`swing` is no verb",
            ),
            (
                "[[set]]\nkey = \"status/burning\"\n".to_string(),
                "set status/burning",
                "`burning` is no status",
            ),
            (
                "[patches]\nfire = 1\n".to_string(),
                "sounds.toml",
                "`patches` is no part of the table",
            ),
            (
                set("cast = { patch = \"cast\", after_ms = 20000 }"),
                "beat cast",
                "after_ms 20000",
            ),
            (
                set("cast = { patch = \"cast\", after_ms = 1.5 }"),
                "beat cast",
                "after_ms 1.5",
            ),
            (
                set("cast = { patch = \"cast\", reach = 4096 }"),
                "beat cast",
                "reach is a table",
            ),
            (
                set("cast = { patch = \"cast\", reach = { half = 900, far = 400 } }"),
                "beat cast",
                "reach half 900 far 400",
            ),
            (
                set("cast = { patch = \"cast\", reach = { far = 400 } }"),
                "beat cast",
                "both `half` and `far`",
            ),
            (
                set("cast = { patch = \"cast\", reach = { half = 100, far = 9000 } }"),
                "beat cast",
                "far 9000",
            ),
            (
                set("cast = { patch = \"cast\", reach = { half = 100, far = 400, near = 2 } }"),
                "beat cast",
                "`near` is no field of a reach",
            ),
            (
                set("cast = { patch = \"cast\", kind = \"fire\" }"),
                "beat cast",
                "kind \"fire\" is no kind of blow",
            ),
            (
                set("cast = { patch = \"cast\", vary_by = \"tick\" }"),
                "beat cast",
                "vary_by \"tick\" is neither",
            ),
            (
                set("reload = []"),
                "set firebolt, beat reload",
                "an empty list",
            ),
            (
                set("reload = [ \"click\" ]"),
                "set firebolt, beat reload",
                "a line is a table",
            ),
        ] {
            refused(&more, None, row, what);
        }
        // A verb's set missing: every row without `sound` would be silent.
        let without = VERB_SETS.replace("key = \"verb/guard\"", "key = \"guarding\"");
        let problems = SoundSets::load_str(&without, &rows(None)).unwrap_err();
        assert!(
            problems.iter().any(|p| p.contains("no set verb/guard")),
            "{problems:?}"
        );
        // Two problems in one table: both are said.
        let problems = load(
            &set("cast = { patch = \"cast\", pich = 1.0, gain = 7 }"),
            Some("nothing"),
        )
        .unwrap_err();
        assert_eq!(problems.len(), 3, "{problems:?}");
    }

    /// By hand, on a table of a kit to come (`GM_SOUNDS_CHECK=FILE cargo test -p gm-content --
    /// --ignored a_kit_s_table_reads`): every problem the check finds in it is printed, and
    /// the test fails on any but a patch the synthesiser does not have yet (a kit's own
    /// patches come with its package, A1 10.2 P7a). The verbs' sets are added when the file
    /// has none.
    #[test]
    #[ignore = "a file of a kit to come, by hand"]
    fn a_kit_s_table_reads() {
        let Ok(path) = std::env::var("GM_SOUNDS_CHECK") else {
            return;
        };
        let text = std::fs::read_to_string(&path).unwrap();
        let text = if text.contains("verb/melee_arc") {
            text
        } else {
            format!("{VERB_SETS}{text}")
        };
        let problems = SoundSets::load_str(&text, &[]).err().unwrap_or_default();
        let (patches, other): (Vec<&String>, Vec<&String>) = problems
            .iter()
            .partition(|p| p.contains("is none of the synthesiser's"));
        for p in &problems {
            println!("{p}");
        }
        println!(
            "{path}: {} problem(s): {} a patch to come, {} other",
            problems.len(),
            patches.len(),
            other.len()
        );
        assert!(other.is_empty(), "{other:?}");
    }

    /// A status's set and a set no row names are fine; a set may hold no line (it is silent).
    #[test]
    fn a_status_s_set_and_a_silent_set_are_sets() {
        let sets = load(
            "[[set]]\nkey = \"status/burn\"\npulse = { patch = \"impact\", pitch = 1.7, gain = 0.25, most = 2 }\n\
             ends = { patch = \"hurt\", pitch = 1.2, gain = 0.4 }\n[[set]]\nkey = \"quiet\"\n",
            Some("quiet"),
        )
        .unwrap();
        assert_eq!(sets.get("status/burn").unwrap().lines.len(), 2);
        assert!(sets.get("quiet").unwrap().lines.is_empty());
    }
}
