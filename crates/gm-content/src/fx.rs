//! The effect recipes (CONTENT.md 3 and 5.1, LOOK.md 13.14, FEEL.md 4): `fx.toml`, the inks
//! and a recipe to a key, a sub-table to each beat the recipe dresses. An ability's row
//! names its recipe with `fx`; a row without one is drawn by the recipes of its verbs,
//! `verb/<verb>` (`gm_model::sound::VERBS`), which the table must have, so that what is
//! drawn today is the table's and not a special case in the client. A layer is read by the
//! reader the client draws with (`gm_model::fx::Layer::parse`); this check adds what only
//! the table knows: that every recipe a row names, every ink a layer names and every
//! recipe another is `like` is there. Every problem is listed, each in a sentence that
//! names its row.

use std::path::Path;

use gm_model::fx::{Anchor, Beat, Chosen, Layer, Term, linear};
use gm_model::manifest::{FxBeatEntry, FxEntry, FxField, InkEntry, PointEntry};
use gm_model::sound::VERBS;

use crate::looks::{AbilityLook, valid_key};

/// The table, in the content directory.
pub const FILE: &str = "fx.toml";
/// How many recipes one may be `like`, one after another.
pub const MAX_LIKES: usize = 4;

/// An ink: its key and its three tones in linear light, as a vertex takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct InkRow {
    pub key: String,
    pub core: [f32; 3],
    pub main: [f32; 3],
    pub edge: [f32; 3],
}

/// A layer as the table has it (its fields in text, lists joined by ` | `) and as read.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerRow {
    pub fields: Vec<(String, String)>,
    pub layer: Layer,
}

/// What a beat of a recipe draws: its layers in order; a moment's time.
#[derive(Clone, Debug, PartialEq)]
pub struct BeatRow {
    pub beat: Beat,
    pub lasts: Option<(String, Term)>,
    pub layers: Vec<LayerRow>,
}

/// A recipe: its key, the recipe whose beats it has where it names none of its own, and
/// its beats.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub key: String,
    pub like: Option<String>,
    pub beats: Vec<BeatRow>,
}

/// The table: its inks, its points and its recipes, in its order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FxTable {
    pub inks: Vec<InkRow>,
    pub points: Vec<PointEntry>,
    pub recipes: Vec<Recipe>,
}

/// A point of what a hand holds: `[[point]]` with its key, `on` (`right` or `left`: the
/// hand), `at` (where it is in the prop's own space) and `rest` (where it is in the body's
/// frame, forward, left and up from the feet, when no pose is drawn).
fn point_of(i: usize, row: &toml::Value, problems: &mut Vec<String>) -> Option<PointEntry> {
    let Some(row) = row.as_table() else {
        problems.push(format!("{FILE}: point {}: a row is a table", i + 1));
        return None;
    };
    let Some(key) = row.get("key").and_then(|k| k.as_str()) else {
        problems.push(format!(
            "{FILE}: point {} has no `key`: a layer stands on it by it (`at`)",
            i + 1
        ));
        return None;
    };
    let owner = format!("{FILE}: point {key}");
    if !valid_key(key) || !matches!(Anchor::named(key), Some(Anchor::Point(_))) {
        problems.push(format!(
            "{FILE}: point `{key}`: the key is not a key (lowercase letters, digits, `_`, one \
             `/`), or is an anchor's own name ({})",
            Anchor::NAMED.map(|a| a.name().to_string()).join(", ")
        ));
        return None;
    }
    for k in row.keys() {
        if !["key", "on", "at", "rest"].contains(&k.as_str()) {
            problems.push(format!(
                "{owner}: `{k}` is no field of a point (key, on, at, rest)"
            ));
        }
    }
    let left = match row.get("on").map(|v| v.as_str()) {
        Some(Some("right")) => false,
        Some(Some("left")) => true,
        _ => {
            problems.push(format!(
                "{owner}: `on` is \"right\" or \"left\": the hand that holds it"
            ));
            false
        }
    };
    let mut place = |name: &str| -> Option<[f32; 3]> {
        let xyz: Option<Vec<f32>> = row
            .get(name)
            .and_then(|v| v.as_array())
            .filter(|a| a.len() == 3)
            .and_then(|a| {
                a.iter()
                    .map(|c| {
                        text_of(c)
                            .and_then(|t| t.parse::<f32>().ok())
                            .filter(|c| c.abs() <= 256.0)
                    })
                    .collect()
            });
        if xyz.is_none() {
            problems.push(format!(
                "{owner}: {name} is three numbers within 256 units (forward, left, up)"
            ));
        }
        xyz.map(|c| [c[0], c[1], c[2]])
    };
    let (at, rest) = (place("at"), place("rest"));
    Some(PointEntry {
        key: key.to_string(),
        left,
        at: at?,
        rest: rest?,
    })
}

/// A TOML value as a field's text: a string as it is, a number in its shortest form, a
/// list's values joined by ` | `.
fn text_of(v: &toml::Value) -> Option<String> {
    match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Integer(i) => Some(i.to_string()),
        toml::Value::Float(f) if f.is_finite() => Some(f.to_string()),
        toml::Value::Array(values) => values
            .iter()
            .map(|v| match v {
                toml::Value::Array(_) => None,
                v => text_of(v),
            })
            .collect::<Option<Vec<String>>>()
            .map(|v| v.join(" | ")),
        _ => None,
    }
}

/// An ink's tone: three numbers, sRGB 0 to 255 or linear 0 to 1.
fn tone_of(
    owner: &str,
    name: &str,
    v: &toml::Value,
    lin: bool,
    problems: &mut Vec<String>,
) -> Option<[f32; 3]> {
    let most = if lin { 1.0 } else { 255.0 };
    let rgb: Option<Vec<f32>> = v.as_array().filter(|a| a.len() == 3).and_then(|a| {
        a.iter()
            .map(|c| {
                text_of(c)
                    .and_then(|t| t.parse::<f32>().ok())
                    .filter(|c| (0.0..=most).contains(c))
            })
            .collect()
    });
    match rgb {
        Some(c) => {
            let c = [c[0], c[1], c[2]];
            Some(if lin { c } else { linear(c) })
        }
        None => {
            problems.push(format!(
                "{owner}: {name} {v} is not three numbers from 0 to {most} (red, green, blue{})",
                if lin { ", in linear light" } else { ", sRGB" }
            ));
            None
        }
    }
}

fn ink_of(i: usize, row: &toml::Value, problems: &mut Vec<String>) -> Option<InkRow> {
    let Some(row) = row.as_table() else {
        problems.push(format!("{FILE}: ink {}: a row is a table", i + 1));
        return None;
    };
    let Some(key) = row.get("key").and_then(|k| k.as_str()) else {
        problems.push(format!(
            "{FILE}: ink {} has no `key`: a layer names its ink by it",
            i + 1
        ));
        return None;
    };
    let owner = format!("{FILE}: ink {key}");
    if !valid_key(key) {
        problems.push(format!(
            "{FILE}: ink `{key}`: the key is not a key (lowercase letters, digits, `_`, one `/`)"
        ));
        return None;
    }
    if Chosen::named(key).is_some() {
        problems.push(format!(
            "{owner}: `{key}` is what chooses an ink (its inks are `{key}/...`), not an ink's key"
        ));
        return None;
    }
    for k in row.keys() {
        if !["key", "light", "core", "main", "edge"].contains(&k.as_str()) {
            problems.push(format!(
                "{owner}: `{k}` is no field of an ink (key, light, core, main, edge)"
            ));
        }
    }
    let lin = match row.get("light").map(|l| l.as_str()) {
        None | Some(Some("srgb")) => false,
        Some(Some("linear")) => true,
        Some(_) => {
            problems.push(format!(
                "{owner}: light {} is neither \"srgb\" (0 to 255, converted once to linear \
                 light) nor \"linear\" (as a vertex takes it)",
                row["light"]
            ));
            false
        }
    };
    let Some(main) = row.get("main") else {
        problems.push(format!("{owner}: no `main`: an ink has its main tone"));
        return None;
    };
    let main = tone_of(&owner, "main", main, lin, problems);
    let mut tone = |name: &str| match row.get(name) {
        None => main,
        Some(v) => tone_of(&owner, name, v, lin, problems),
    };
    let (core, edge) = (tone("core"), tone("edge"));
    Some(InkRow {
        key: key.to_string(),
        core: core?,
        main: main?,
        edge: edge?,
    })
}

/// One beat of a recipe: its sub-table.
fn beat_of(
    recipe: &str,
    name: &str,
    v: &toml::Value,
    problems: &mut Vec<String>,
) -> Option<BeatRow> {
    let Some(beat) = Beat::named(name) else {
        problems.push(format!(
            "{FILE}: recipe {recipe}: `{name}` is no beat (the beats: {}) and no field of a \
             recipe (key, like)",
            Beat::ALL.map(Beat::name).join(", ")
        ));
        return None;
    };
    let owner = format!("{FILE}: recipe {recipe}, beat {name}");
    let Some(t) = v.as_table() else {
        problems.push(format!(
            "{owner}: a beat is a table: [fx.{name}] with its `layers` (and a moment's `lasts`)"
        ));
        return None;
    };
    for k in t.keys() {
        if !["lasts", "layers"].contains(&k.as_str()) {
            problems.push(format!(
                "{owner}: `{k}` is no field of a beat (lasts, layers)"
            ));
        }
    }
    let lasts = match (t.get("lasts"), beat.lasting()) {
        (None, true) => None,
        (None, false) => {
            problems.push(format!(
                "{owner}: no `lasts`: a moment says how long what it draws stays, in seconds"
            ));
            None
        }
        (Some(_), true) => {
            problems.push(format!(
                "{owner}: `lasts` is a moment's: this beat's look lasts as long as what it dresses"
            ));
            None
        }
        (Some(v), false) => match text_of(v) {
            Some(text) => match gm_model::fx::lasts(&text, beat) {
                Ok(term) => Some((text, term)),
                Err(p) => {
                    problems.push(format!("{owner}: {p}"));
                    None
                }
            },
            None => {
                problems.push(format!("{owner}: lasts {v} is not seconds or a term"));
                None
            }
        },
    };
    let mut layers = Vec::new();
    match t.get("layers") {
        Some(toml::Value::Array(rows)) => {
            for (i, row) in rows.iter().enumerate() {
                let Some(row) = row.as_table() else {
                    problems.push(format!("{owner}, layer {}: a layer is a table", i + 1));
                    continue;
                };
                let shape = row.get("shape").and_then(|s| s.as_str()).unwrap_or("?");
                let owner = format!("{owner}, layer {} ({shape})", i + 1);
                let mut fields = Vec::new();
                for (k, v) in row {
                    // (A layer's field may be a yes or no, `again = true`: as its word.)
                    let text = match v {
                        toml::Value::Boolean(b) => Some(b.to_string()),
                        v => text_of(v),
                    };
                    match text {
                        Some(text) => fields.push((k.clone(), text)),
                        None => problems.push(format!(
                            "{owner}: {k} {v} is not a word, a number or a list of them"
                        )),
                    }
                }
                if fields.len() != row.len() {
                    continue;
                }
                let pairs: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                // (A moment whose `lasts` is wrong is said once, above.)
                let spanned = lasts.is_some() || !beat.lasting();
                match Layer::parse(&pairs, beat, spanned) {
                    Ok(layer) => layers.push(LayerRow { fields, layer }),
                    Err(p) => problems.push(format!("{owner}: {p}")),
                }
            }
        }
        Some(v) => problems.push(format!(
            "{owner}: layers is a list of layers, each a table, not {v}"
        )),
        None => problems.push(format!(
            "{owner}: no `layers`: a beat says what it draws (a beat that draws nothing is left out)"
        )),
    }
    Some(BeatRow {
        beat,
        lasts,
        layers,
    })
}

impl FxTable {
    /// `fx.toml` of a content directory, read and checked against its abilities' rows.
    pub fn load_dir(dir: &Path, abilities: &[AbilityLook]) -> Result<FxTable, Vec<String>> {
        let path = dir.join(FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| {
            vec![format!(
                "{}: {e} (the effect recipes: a row without `fx` is drawn by the recipe of its verb)",
                path.display()
            )]
        })?;
        FxTable::load_str(&text, abilities)
    }

    /// The table read and checked: every ink, recipe, beat, layer, field and number, the
    /// verbs' recipes there, every recipe a row of `abilities` names. Every problem is
    /// listed.
    pub fn load_str(text: &str, abilities: &[AbilityLook]) -> Result<FxTable, Vec<String>> {
        let doc: toml::Table = toml::from_str(text).map_err(|e| vec![format!("{FILE}: {e}")])?;
        let mut problems = Vec::new();
        let mut table = FxTable::default();
        for (k, _) in doc
            .iter()
            .filter(|(k, _)| !["ink", "point", "fx"].contains(&k.as_str()))
        {
            problems.push(format!(
                "{FILE}: `{k}` is no part of the table: its rows are `[[ink]]`, `[[point]]` and \
                 `[[fx]]`"
            ));
        }
        let rows = |name: &str, problems: &mut Vec<String>| -> Vec<toml::Value> {
            match doc.get(name) {
                None => Vec::new(),
                Some(toml::Value::Array(rows)) => rows.clone(),
                Some(_) => {
                    problems.push(format!("{FILE}: `{name}` is a list of rows: `[[{name}]]`"));
                    Vec::new()
                }
            }
        };
        for (i, row) in rows("ink", &mut problems).iter().enumerate() {
            if let Some(ink) = ink_of(i, row, &mut problems) {
                if table.ink(&ink.key).is_some() {
                    problems.push(format!(
                        "{FILE}: ink {}: two inks have this key; a key is one ink's",
                        ink.key
                    ));
                } else {
                    table.inks.push(ink);
                }
            }
        }
        for (i, row) in rows("point", &mut problems).iter().enumerate() {
            if let Some(point) = point_of(i, row, &mut problems) {
                if table.points.iter().any(|p| p.key == point.key) {
                    problems.push(format!(
                        "{FILE}: point {}: two points have this key; a key is one point's",
                        point.key
                    ));
                } else {
                    table.points.push(point);
                }
            }
        }
        for (i, row) in rows("fx", &mut problems).iter().enumerate() {
            let Some(row) = row.as_table() else {
                problems.push(format!("{FILE}: recipe {}: a row is a table", i + 1));
                continue;
            };
            let Some(key) = row.get("key").and_then(|k| k.as_str()) else {
                problems.push(format!(
                    "{FILE}: recipe {} has no `key`: an ability's row names its recipe by it",
                    i + 1
                ));
                continue;
            };
            if !valid_key(key) {
                problems.push(format!(
                    "{FILE}: recipe `{key}`: the key is not a key (lowercase letters, digits, \
                     `_`, one `/`)"
                ));
                continue;
            }
            if table.get(key).is_some() {
                problems.push(format!(
                    "{FILE}: recipe {key}: two recipes have this key; a key is one recipe's"
                ));
                continue;
            }
            if let Some(verb) = key.strip_prefix("verb/")
                && !VERBS.contains(&verb)
            {
                problems.push(format!(
                    "{FILE}: recipe {key}: `{verb}` is no verb ({}): a `verb/` recipe is one verb's",
                    VERBS.join(", ")
                ));
            }
            if let Some(status) = key.strip_prefix("status/")
                && gm_core::vocab::Status::parse(status).is_none()
            {
                problems.push(format!(
                    "{FILE}: recipe {key}: `{status}` is no status: a `status/` recipe is what a \
                     body that carries one status looks like"
                ));
            }
            let like = match row.get("like") {
                None => None,
                Some(toml::Value::String(like)) => Some(like.clone()),
                Some(v) => {
                    problems.push(format!(
                        "{FILE}: recipe {key}: like {v} is not a recipe's key"
                    ));
                    None
                }
            };
            let mut beats: Vec<BeatRow> = Vec::new();
            for (name, v) in row
                .iter()
                .filter(|(k, _)| !["key", "like"].contains(&k.as_str()))
            {
                if let Some(beat) = beat_of(key, name, v, &mut problems) {
                    beats.push(beat);
                }
            }
            // (The contract's order of the beats, not TOML's.)
            beats.sort_by_key(|b| b.beat as u8);
            table.recipes.push(Recipe {
                key: key.to_string(),
                like,
                beats,
            });
        }
        table.check(abilities, &mut problems);
        if problems.is_empty() {
            Ok(table)
        } else {
            Err(problems)
        }
    }

    /// What only the whole table can say: every `like` leads somewhere and ends, every ink
    /// a layer names is there (all of a chooser's), the verbs have their recipes, every
    /// row's `fx` is one.
    fn check(&self, abilities: &[AbilityLook], problems: &mut Vec<String>) {
        for r in &self.recipes {
            let mut seen = vec![r.key.as_str()];
            let mut at = r;
            while let Some(like) = &at.like {
                let Some(next) = self.get(like) else {
                    problems.push(format!(
                        "{FILE}: recipe {}: like `{like}` is no recipe of the table",
                        at.key
                    ));
                    break;
                };
                if seen.contains(&next.key.as_str()) || seen.len() > MAX_LIKES {
                    problems.push(format!(
                        "{FILE}: recipe {}: its `like` comes back to itself, or goes through more \
                         than {MAX_LIKES} recipes ({} then {like})",
                        r.key,
                        seen.join(", then ")
                    ));
                    break;
                }
                seen.push(&next.key);
                at = next;
            }
            for b in &r.beats {
                for (i, l) in b.layers.iter().enumerate() {
                    for at in [Some(&l.layer.at), l.layer.root.as_ref()] {
                        let Some(Anchor::Point(key)) = at else {
                            continue;
                        };
                        if self.points.iter().any(|p| &p.key == key) {
                            continue;
                        }
                        problems.push(format!(
                            "{FILE}: recipe {}, beat {}, layer {} ({}): at `{key}` is no anchor \
                             and no point of the table (`[[point]]`)",
                            r.key,
                            b.beat.name(),
                            i + 1,
                            l.layer.shape.name()
                        ));
                    }
                    for ink in &l.layer.ink {
                        let missing: Vec<String> = match ink.chosen {
                            None => vec![ink.key.clone()],
                            Some(chosen) => chosen.inks(),
                        }
                        .into_iter()
                        .filter(|k| self.ink(k).is_none())
                        .collect();
                        if let Some(first) = missing.first() {
                            let why = match ink.chosen {
                                None => String::new(),
                                Some(c) => format!(
                                    " (`{}` chooses among {})",
                                    c.name(),
                                    c.inks().join(", ")
                                ),
                            };
                            let p = format!(
                                "{FILE}: recipe {}, beat {}, layer {} ({}): ink `{first}` is no ink of \
                                 the table{why}",
                                r.key,
                                b.beat.name(),
                                i + 1,
                                l.layer.shape.name()
                            );
                            if !problems.contains(&p) {
                                problems.push(p);
                            }
                        }
                    }
                }
            }
        }
        for verb in VERBS {
            let key = format!("verb/{verb}");
            if self.get(&key).is_none() {
                problems.push(format!(
                    "{FILE}: no recipe {key}: an ability whose row names no `fx` is drawn by the \
                     recipe of the verb that makes each beat"
                ));
            }
        }
        for a in abilities {
            if let Some(fx) = &a.fx
                && self.get(fx).is_none()
            {
                problems.push(format!(
                    "ability {}: fx `{fx}` is no recipe of {FILE}",
                    a.key
                ));
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.key == key)
    }

    pub fn ink(&self, key: &str) -> Option<&InkRow> {
        self.inks.iter().find(|i| i.key == key)
    }

    /// The beat a recipe draws: its own, or the one of the recipe it is like.
    pub fn beat(&self, key: &str, beat: Beat) -> Option<&BeatRow> {
        let mut at = self.get(key)?;
        for _ in 0..=MAX_LIKES {
            if let Some(b) = at.beats.iter().find(|b| b.beat == beat) {
                return Some(b);
            }
            at = self.get(at.like.as_deref()?)?;
        }
        None
    }

    /// The inks as the manifest carries them (CONTENT.md 5.2): in linear light.
    pub fn ink_entries(&self) -> Vec<InkEntry> {
        self.inks
            .iter()
            .map(|i| InkEntry {
                key: i.key.clone(),
                core: i.core,
                main: i.main,
                edge: i.edge,
            })
            .collect()
    }

    /// The recipes as the manifest carries them: beats by name, layers as their fields in
    /// text, as the table has them.
    pub fn entries(&self) -> Vec<FxEntry> {
        self.recipes
            .iter()
            .map(|r| FxEntry {
                key: r.key.clone(),
                like: r.like.clone(),
                beats: r
                    .beats
                    .iter()
                    .map(|b| FxBeatEntry {
                        beat: b.beat.name().to_string(),
                        lasts: b.lasts.as_ref().map(|(text, _)| text.clone()),
                        layers: b
                            .layers
                            .iter()
                            .map(|l| {
                                l.fields
                                    .iter()
                                    .map(|(name, value)| FxField {
                                        name: name.clone(),
                                        value: value.clone(),
                                    })
                                    .collect()
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::fx::{Anchor, Row, Shape};

    /// The least a table of a test begins with: the inks today's recipes are drawn in and
    /// a recipe for every verb.
    const LEAST: &str = r#"
[[ink]]
key = "spark"
light = "linear"
core = [1.0, 1.0, 0.9]
main = [1.0, 0.95, 0.7]
edge = [1.0, 0.8, 0.3]
[[ink]]
key = "fire"
core = [255, 220, 140]
main = [240, 105, 25]
edge = [140, 30, 10]
[[fx]]
key = "base"
[fx.hit]
lasts = 0.22
layers = [{ shape = "glint", at = "hit", r = "3 + 9 -> 0", ink = "spark.C", fade = "1 -> 0" }]
[[fx]]
key = "verb/melee_arc"
like = "base"
[[fx]]
key = "verb/projectile"
like = "base"
[[fx]]
key = "verb/area_effect"
like = "base"
[[fx]]
key = "verb/apply_status"
like = "base"
[[fx]]
key = "verb/move_self"
like = "base"
[[fx]]
key = "verb/guard"
like = "base"
"#;

    fn rows(fx: Option<&str>) -> Vec<AbilityLook> {
        vec![
            AbilityLook {
                key: "sword".into(),
                ..Default::default()
            },
            AbilityLook {
                key: "firebolt".into(),
                fx: fx.map(str::to_string),
                ..Default::default()
            },
        ]
    }

    fn load(more: &str, fx: Option<&str>) -> Result<FxTable, Vec<String>> {
        FxTable::load_str(&format!("{LEAST}{more}"), &rows(fx))
    }

    /// What a refused table says: a problem that names `row` and says `what`.
    fn refused(more: &str, fx: Option<&str>, row: &str, what: &str) {
        let problems = load(more, fx).expect_err(more);
        assert!(
            problems.iter().any(|p| p.contains(row) && p.contains(what)),
            "`{more}`: no problem names {row:?} with {what:?}: {problems:?}"
        );
    }

    /// CONTENT.md 3: the shipped table reads, has a recipe for every verb, and every row's
    /// `fx` names one of its recipes; a verb's recipe has the beats the client drew before
    /// the table (a blow's wind-up and strike, a bolt's flight, an area lying and landing,
    /// a hit).
    #[test]
    fn the_shipped_table_reads_and_has_every_verb_s_recipe() {
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
        let looks = crate::looks::Looks::load_dir(dir).unwrap();
        let table = FxTable::load_dir(dir, &looks.abilities).unwrap_or_else(|p| panic!("{p:#?}"));
        for verb in VERBS {
            let key = format!("verb/{verb}");
            assert!(table.get(&key).is_some(), "{verb}");
            assert!(table.beat(&key, Beat::Hit).is_some(), "{verb}'s hit");
        }
        for (verb, beats) in [
            ("melee_arc", vec![Beat::Strike]),
            ("projectile", vec![Beat::Travel]),
            (
                "area_effect",
                vec![Beat::Stands, Beat::Release, Beat::Impact],
            ),
        ] {
            for beat in beats {
                assert!(
                    table.beat(&format!("verb/{verb}"), beat).is_some(),
                    "{verb} {beat:?}"
                );
            }
        }
        // No verb's recipe draws a cast, and ninety-eight rows name a recipe of their own (every
        // row but the retired `backstab`, since the eight packages of the second half were
        // joined, 2027-01-01): the dagger's three, the knives, the spear and the fists, the sword's three and its
        // thrust (2027-01-01); the staff's second moves, the axes' two, Will of Steel, the three blows, the
        // hammers' leap and vines, Quickening, Briar Patch and Healing Spring, and the first
        // half of the skills that were left (2026-12-31): the staff's five spells; Mend, Purify,
        // Dispel and Seal of Silence (below); the blades' seven; the bows', the spear's and the
        // plain staff's six; the body's own moves and the guards, ten.
        // And the bolts of fire, water and ground, seven (2027-01-01).
        assert!(table.beat("verb/projectile", Beat::Cast).is_none());
        let own: Vec<(&str, &str)> = looks
            .abilities
            .iter()
            .filter_map(|a| Some((a.key.as_str(), a.fx.as_deref()?)))
            .collect();
        let seconds = [
            "sword",
            "hammer",
            "staff",
            "dagger",
            "crossbow",
            "firebolt",
            "ice_shard",
            "stone_throw",
            "shadow_dart",
            "spark",
            "shield_wall",
            "parry",
            "brace",
            "dash",
            "leap",
            "charge",
            "blink",
            "overhead",
            "stomp",
            "fortify",
            "frost_nova",
            "haste",
            "thunderclap",
            "vanish",
            "slip",
            "poison_cloud",
            "fireball",
            "mend",
            "sanctuary",
            "war_standard",
            "maul",
            "quake",
            "musket",
            "kick",
            "shield_bash",
            "throwing_knife",
            "sword_2",
            "sword_3",
            "dagger_2",
            "dagger_3",
            "knife",
            "pistol",
            "carbine",
            "greatsword",
            "bellow",
            "slam",
            "briar",
            "entangle",
            "axe",
            "spear",
            "bow",
            "wand",
            "mace",
            "katana",
            "claymore",
            "greataxe",
            "warhammer",
            "scythe",
            "thorn",
            "flame_burst",
            "briar_burst",
            "gust",
            "staff_sweep",
            "pommel",
            "thrust",
            "hammer_sweep",
            "volley",
            "fists",
            "fists_2",
            "knife_hands",
            "force_blow",
            "fire_blow",
            "water_blow",
            "grass_blow",
            "electric_blow",
            "ground_blow",
            "air_blow",
            "chill_wave",
            "static",
            "illusion_slash",
            "tiger_roar",
            "whirlwind",
            "deadeye",
            "dispel",
            "purify",
            "break_armor",
            "primal_rage",
            "will_of_steel",
            "earthshaker",
            "tail_wind",
            "shadow_slash",
            "arrow_rain",
            "venom_bolt",
            "seal_of_silence",
            "drill",
            "venom_thorn",
            "tremor",
            "hurled_stone",
        ];
        assert_eq!(own, seconds.map(|key| (key, key)));
        // A blow's strike stays as long as its sweep and a tenth of a second at most, and its hit
        // no more than the 0.35 s a blow may be seen (LOOK.md 13.14, the blows).
        let sword = Row {
            active: 0.06,
            ..Row::default()
        };
        for key in ["verb/melee_arc", "blow/slash", "blow/pierce", "blow/blunt"] {
            let lasts = |beat: Beat| {
                let beat = table.beat(key, beat).expect(key);
                beat.lasts.as_ref().expect(key).1.at(&sword, 0.0, 0.0)
            };
            assert!(lasts(Beat::Strike) <= 0.1 + 0.1, "{key}");
            assert!(lasts(Beat::Hit) <= 0.35, "{key}");
        }
    }

    /// LOOK.md 13.14, Frost Breath (the director, 2026-12-27: "real particles and
    /// animation", and the floor's circle and pie "needs to be removed, any skill that we
    /// take and finish, will end up with proper vfx instead of ground trigonometry"): the
    /// shipped row's recipe gathers at the hands, breathes a cone and bursts on a body, in
    /// particles and glints alone, in the water's ink; it has no beat that lies on the
    /// floor; its cone is the row's (every layer of the release flies inside the row's
    /// arc, and to a share of the row's reach); and a frame of it is no more than
    /// `BREATH_VERTICES`. Flame Burst (2026-12-28) is held to the same in the fire's ink and
    /// its smoke's, and what falls in the ice rises in the fire. The staff's four others
    /// (the same day) likewise; the two that go off round the body lie at its feet and
    /// reach as far as the row's radius says.
    #[test]
    fn a_finished_cone_is_particles_in_the_row_s_cone() {
        finished_cone("chill_wave", &["water"], [0.75, 0.45]);
        finished_cone("flame_burst", &["fire", "smoke"], [0.85, 0.5]);
        finished_cone("gust", &["air", "dust", "leaf"], [0.6, 0.35]);
        finished_cone("static", &["lightning"], [0.5, 0.35]);
        let thorns = ["briar", "grass", "earth", "leaf"];
        finished("briar_burst", &thorns, [0.7, 0.45], "radius");
        finished("stomp", &["rock", "earth", "dust"], [0.7, 0.45], "radius");
    }

    /// LOOK.md 13.14, Will of Steel (the director, 2026-12-28): one emblem out of the chest,
    /// half see-through, that grows from a hand's size to a body height and a half in 0.6 s,
    /// flashes twice and is gone by a second; what else it has are motes, and nothing lies on
    /// the floor.
    #[test]
    fn will_of_steel_shows_its_shield() {
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
        let looks = crate::looks::Looks::load_dir(dir).unwrap();
        let table = FxTable::load_dir(dir, &looks.abilities).unwrap_or_else(|p| panic!("{p:#?}"));
        let recipe = table.get("will_of_steel").expect("the row's recipe");
        let beats: Vec<Beat> = recipe.beats.iter().map(|b| b.beat).collect();
        assert_eq!(beats, [Beat::Release]);
        let beat = &recipe.beats[0];
        let row = Row::default();
        assert_eq!(beat.lasts.as_ref().unwrap().1.at(&row, 0.0, 0.0), 1.0);
        let layers: Vec<&Layer> = beat.layers.iter().map(|l| &l.layer).collect();
        let is = |s: Shape| layers.iter().filter(move |l| l.shape == s);
        assert_eq!(is(Shape::Particles).count() + 1, layers.len());
        let emblem = is(Shape::Emblem).next().expect("an emblem");
        let high = |t: f32| 2.0 * emblem.r.at(&row, t, 1.0);
        assert!(high(0.0) <= 10.0 && (80.0..=95.0).contains(&high(0.6)));
        assert_eq!(emblem.flash, [0.35, 0.6]);
        assert!(emblem.alpha.iter().all(|a| (0.4..=0.7).contains(a)));
        let fade = emblem.fade.expect("it fades");
        assert!(fade.at(&row, 0.6, 1.0) == 1.0 && fade.at(&row, 0.99, 1.0) < 0.05);
    }

    /// LOOK.md 13.14, Quickening (the director, 2026-12-29: "those shoes with wings icon,
    /// similar will of steel"): the boot comes out as the shield does, to its size, flashes
    /// twice as it does and is gone by a second.
    #[test]
    fn quickening_shows_its_boot() {
        let emblem = |key: &str| {
            let (beats, _) = shipped(key);
            assert_eq!(beats.len(), 1, "{key}");
            assert_eq!(beats[0].beat, Beat::Release, "{key}");
            let layers = beats[0].layers.iter().map(|l| l.layer.clone());
            let (emblems, rest): (Vec<Layer>, Vec<Layer>) =
                layers.partition(|l| l.shape == Shape::Emblem);
            assert_eq!(emblems.len(), 1, "{key}");
            assert!(rest.iter().all(|l| l.shape == Shape::Particles), "{key}");
            emblems.into_iter().next().unwrap()
        };
        let (boot, shield) = (emblem("haste"), emblem("will_of_steel"));
        assert_eq!(boot.picture, gm_model::fx::Picture::Boot);
        assert_eq!(boot.flash, shield.flash);
        let row = Row::default();
        for t in [0.0, 0.3, 0.6, 0.9] {
            let (b, s) = (boot.r.at(&row, t, 1.0), shield.r.at(&row, t, 1.0));
            assert!((0.8..=1.0).contains(&(b / s)), "{t}: {b} of {s}");
            let fades = [&boot, &shield].map(|l| l.fade.expect("it fades").at(&row, t, 1.0));
            assert_eq!(fades[0], fades[1], "{t}");
        }
    }

    /// LOOK.md 13.14, Briar Patch and Healing Spring (the director, 2026-12-29: "similar to the
    /// entangle"): particles and glints alone, in their own inks; what stands does so without a
    /// time of its own (the row's is the area's); all of it over the row's radius; a sign of
    /// life at each pulse, and 0.4 s of going when it is over.
    #[test]
    fn a_patch_and_a_spring_stand_on_their_rows_time() {
        for (key, inks) in [
            (
                "briar",
                &["briar", "bramble", "thicket", "grass", "earth", "leaf"][..],
            ),
            ("sanctuary", &["spring", "grass", "water"][..]),
        ] {
            let (beats, pack) = shipped(key);
            let names: Vec<Beat> = beats.iter().map(|b| b.beat).collect();
            for beat in [
                Beat::Cast,
                Beat::Release,
                Beat::Stands,
                Beat::Pulse,
                Beat::Ends,
            ] {
                assert!(names.contains(&beat), "{key}: {beat:?}");
            }
            assert_eq!(names.contains(&Beat::Hit), key == "briar");
            for beat in &beats {
                let mut vertices = 0;
                for row in &beat.layers {
                    let l = &row.layer;
                    assert!(matches!(l.shape, Shape::Particles | Shape::Glint), "{key}");
                    let own = |i: &str| inks.contains(&i);
                    assert!(l.ink.iter().all(|i| own(&i.key)), "{key}: {:?}", l.ink);
                    vertices += l.particles_vertices().max(12);
                }
                assert!(vertices <= 4800, "{key} {:?}: {vertices}", beat.beat);
                let lasts = beat
                    .lasts
                    .as_ref()
                    .map(|l| l.1.at(&Row::default(), 0.0, 0.0));
                match beat.beat {
                    Beat::Stands => assert_eq!(lasts, None, "{key}"),
                    Beat::Ends => assert_eq!(lasts, Some(0.4), "{key}"),
                    // (Over before the next.)
                    Beat::Pulse => assert!(lasts.is_some_and(|s| s < 1.0), "{key}"),
                    _ => {}
                }
            }
            let row = &pack.abilities[pack.find(key).expect(key) as usize].ability;
            let lies = row.steps.iter().any(|s| match &s.verb {
                gm_core::vocab::Verb::AreaEffect(a) => a.duration > a.interval && a.interval > 0,
                _ => false,
            });
            assert!(lies, "{key} lies a while");
        }
    }

    /// LOOK.md 13.14, Tiger Roar and Primal Rage (the director, 2026-12-28): the tiger's head
    /// comes out as the shield does and is gone by a second, its ring reaches the row's edge
    /// in 0.3 s, and nothing of the two lies on the floor; what Fury looks like is the
    /// status's own, lasts as long as it does and colours the body.
    #[test]
    fn the_roar_and_the_rage() {
        let row = Row {
            radius: 200.0,
            ..Row::default()
        };
        for key in ["tiger_roar", "primal_rage", "status/fury"] {
            for layer in shipped(key).0.iter().flat_map(|b| &b.layers) {
                let flat = matches!(
                    layer.layer.shape,
                    Shape::Particles | Shape::Glint | Shape::Emblem | Shape::Tint
                );
                assert!(flat, "{key}: {:?}", layer.layer.shape);
            }
        }
        let (roar, _) = shipped("tiger_roar");
        assert_eq!(roar[0].beat, Beat::Release);
        let layers = || roar[0].layers.iter().map(|l| &l.layer);
        let head = layers().find(|l| l.shape == Shape::Emblem).expect("a head");
        assert_eq!(head.picture, gm_model::fx::Picture::Tiger);
        assert!(head.alpha.iter().all(|a| (0.4..=0.7).contains(a)));
        assert!(head.fade.expect("it fades").at(&row, 0.99, 1.0) < 0.1);
        for ring in layers().filter(|l| l.shape == Shape::Particles) {
            assert!((185.0..=200.0).contains(&ring.out.at(&row, 0.3, 1.0)));
            assert!(ring.lift[0] > 20.0);
        }
        let (fury, _) = shipped("status/fury");
        let beats: Vec<Beat> = fury.iter().map(|b| b.beat).collect();
        assert_eq!(beats, [Beat::Mark, Beat::Ends]);
        assert!(fury[0].lasts.is_none());
        for beat in &fury {
            assert_eq!(beat.layers[0].layer.shape, Shape::Tint);
        }
    }

    /// LOOK.md 13.14, the staff's spells and what they leave (2026-12-31): nothing of them is
    /// a shape of the floor, their beats are the row's, and no beat has more vertices, all of
    /// its particles alive at once, than Briar Patch's fullest frame. The nova's crystals stand
    /// up to the row's edge and no further.
    #[test]
    fn the_staff_s_spells_draw_no_ground() {
        use Beat::{Cast, Ends, Hit, Impact, Mark, Release, Travel};
        let mut heaviest = Vec::new();
        for (key, beats) in [
            ("fireball", &[Cast, Travel, Impact, Hit][..]),
            ("frost_nova", &[Cast, Release, Hit]),
            ("thunderclap", &[Cast, Release, Hit]),
            ("fortify", &[Release]),
            ("blink", &[Release]),
            ("status/burn", &[Mark]),
            ("status/chill", &[Mark, Ends]),
            ("status/shock", &[Ends]),
            ("status/fortify", &[Mark]),
        ] {
            let (recipe, _) = shipped(key);
            let has: Vec<Beat> = recipe.iter().map(|b| b.beat).collect();
            assert_eq!(has, beats, "{key}");
            for beat in &recipe {
                let mut vertices = 0;
                for l in beat.layers.iter().map(|l| &l.layer) {
                    let shown = [Shape::Particles, Shape::Glint, Shape::Link, Shape::Tint];
                    assert!(shown.contains(&l.shape), "{key}: {:?}", l.shape);
                    vertices += l.particles_vertices().max(12);
                }
                assert!(vertices <= 5514, "{key} {:?}: {vertices}", beat.beat);
                heaviest.push((vertices, key, beat.beat));
            }
        }
        heaviest.sort_by_key(|h| std::cmp::Reverse(h.0));
        println!("{heaviest:?}");
        let row = Row {
            radius: 160.0,
            ..Row::default()
        };
        let (nova, _) = shipped("frost_nova");
        let release = nova.iter().find(|b| b.beat == Release).unwrap();
        let far = release.layers.iter().map(|l| &l.layer);
        let far = far.filter(|l| l.each == gm_model::fx::Each::Crystal);
        let far = far.map(|l| l.base.at(&row, 1.0, 1.0));
        let far = far.fold(0.0, f32::max);
        assert!((130.0..=160.0).contains(&far), "{far}");
    }

    /// LOOK.md 13.14, the body's skills and the guards (2026-12-31): no shape of the ground at
    /// any beat (a shape that is one stands over the knee), a guard and a taunt draw nothing
    /// but what their moment is, every row names its own recipe, and none is heavier than
    /// Briar Patch.
    #[test]
    fn the_bodys_skills_and_the_guards_draw_no_ground() {
        for (key, beats) in [
            (
                "dash",
                &[Beat::Release, Beat::Mark, Beat::Pulse, Beat::Ends][..],
            ),
            ("leap", &[Beat::Release, Beat::Ends]),
            (
                "charge",
                &[
                    Beat::Release,
                    Beat::Mark,
                    Beat::Pulse,
                    Beat::Ends,
                    Beat::Hit,
                ],
            ),
            ("overhead", &[Beat::Windup, Beat::Strike, Beat::Hit]),
            ("kick", &[Beat::Strike, Beat::Hit]),
            ("shield_bash", &[Beat::Strike, Beat::Hit]),
            ("bellow", &[Beat::Cast, Beat::Release, Beat::Caught]),
            ("shield_wall", &[Beat::Caught, Beat::Hit]),
            ("brace", &[Beat::Caught]),
            ("parry", &[Beat::Parried]),
            ("status/taunt", &[Beat::Mark, Beat::Ends]),
        ] {
            let (recipe, pack) = shipped(key);
            let has: Vec<Beat> = recipe.iter().map(|b| b.beat).collect();
            assert_eq!(has.len(), beats.len(), "{key}: {has:?}");
            assert!(beats.iter().all(|b| has.contains(b)), "{key}: {has:?}");
            let mut weight = 0;
            for layer in recipe.iter().flat_map(|b| &b.layers).map(|l| &l.layer) {
                let flat = matches!(layer.shape, Shape::Sector | Shape::Band | Shape::Wall);
                let over = layer.at == Anchor::Chest || layer.lift[0] > 30.0;
                assert!(!flat || over, "{key}: {:?} on the floor", layer.shape);
                weight += layer.particles_vertices();
            }
            assert!(weight <= 5514, "{key}: {weight}");
            if !key.starts_with("status/") {
                assert!(pack.find(key).is_some(), "{key}");
            } else {
                assert!(weight < 200, "eight may wear it: {weight}");
            }
        }
    }

    /// The beats of the shipped recipe `key`, with its whole pack.
    fn shipped(key: &str) -> (Vec<BeatRow>, gm_core::build::ContentPack) {
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
        let looks = crate::looks::Looks::load_dir(dir).unwrap();
        let table = FxTable::load_dir(dir, &looks.abilities).unwrap_or_else(|p| panic!("{p:#?}"));
        let recipe = table.get(key).expect("the row's recipe");
        let pack = crate::load_dir(dir, gm_core::tick::TickRate::COMBAT).expect("content loads");
        (recipe.beats.clone(), pack)
    }

    /// LOOK.md 13.14, the three blows (the director, 2026-12-28): nothing of them lies on the
    /// floor as a shape of the ground, and Ground Slam names no element: its inks are its own
    /// pale one and the spark's.
    #[test]
    fn the_three_blows_draw_no_ground() {
        for (key, beats, inks) in [
            ("slam", [Beat::Release, Beat::Hit], &["chalk", "spark"][..]),
            (
                "whirlwind",
                [Beat::Strike, Beat::Hit],
                &["steel", "spark", "dust"],
            ),
            ("arrow_rain", [Beat::Release, Beat::Hit], &["shaft", "dust"]),
        ] {
            let (recipe, _) = shipped(key);
            let has: Vec<Beat> = recipe.iter().map(|b| b.beat).collect();
            assert_eq!(has, beats, "{key}");
            for layer in recipe.iter().flat_map(|b| &b.layers).map(|l| &l.layer) {
                assert!(
                    matches!(layer.shape, Shape::Particles | Shape::Glint) || layer.lift[0] > 30.0,
                    "{key}: {:?} on the floor",
                    layer.shape
                );
                for ink in &layer.ink {
                    assert!(inks.contains(&ink.key.as_str()), "{key}: {}", ink.key);
                }
            }
        }
    }

    /// LOOK.md 13.14, Arrow Rain ("shoot an arrow into the air and like a second later rain of
    /// arrows hit the ground"): the recipe keeps the row's times. No arrow is down before the
    /// row's `delay_ms`, the first are as it ends, one is landing in every quarter of a second
    /// from there to its last tick, and more land within a tenth of each tick than in any
    /// quarter between; all of them on the row's round, out of the sky, and gone by the end.
    #[test]
    fn arrow_rain_falls_when_the_row_strikes() {
        use gm_core::vocab::{Shape as Area, Verb};
        let (recipe, pack) = shipped("arrow_rain");
        let ability = &pack.abilities[pack.find("arrow_rain").unwrap() as usize].ability;
        let Verb::AreaEffect(area) = &ability.steps[0].verb else {
            panic!("an area");
        };
        let secs = |ticks: u32| ticks as f32 / 64.0;
        let (delay, every) = (secs(area.delay), secs(area.interval));
        let last = delay + secs(area.duration);
        let Area::Cylinder { radius, .. } = area.shape else {
            panic!("a round");
        };
        let row = Row {
            radius,
            ..Row::default()
        };
        let beat = &recipe[0];
        let lasts = beat.lasts.as_ref().unwrap().1.at(&row, 0.0, 0.0);
        let falling: Vec<&Layer> = beat
            .layers
            .iter()
            .map(|l| &l.layer)
            .filter(|l| l.each == gm_model::fx::Each::Arrow && l.at == Anchor::Impact)
            .collect();
        // When each came down: the frame its way out has run to nothing.
        let mut landed = vec![];
        for layer in &falling {
            for k in 0..layer.n {
                let mut up = false;
                for frame in 0..(lasts * 240.0) as u32 {
                    let t = frame as f32 / 240.0;
                    match layer.particle(k, &row, t) {
                        Some(p) if p.out > 1.0 => {
                            assert!(p.base <= radius && (60.0..90.0).contains(&p.pitch));
                            assert!((p.way - 180.0).abs() < 15.0, "from the caster's side");
                            up = true;
                        }
                        Some(_) if up => {
                            landed.push(t);
                            up = false;
                        }
                        _ => {}
                    }
                }
                assert!(
                    layer.particle(k, &row, lasts).is_none(),
                    "cut off at its end"
                );
            }
        }
        let within = |from: f32, to: f32| landed.iter().filter(|t| (from..to).contains(*t)).count();
        assert_eq!(within(0.0, delay - 0.06), 0, "{landed:?}");
        let mut most_between = 0;
        for tick in 0..5 {
            let at = delay + tick as f32 * every;
            assert!(within(at - 0.06, at + 0.14) >= 12, "tick {tick}");
            if at < last {
                for quarter in 1..4 {
                    let from = at + quarter as f32 * 0.25 - 0.05;
                    let some = within(from, from + 0.25);
                    assert!(some >= 1 || quarter == 3, "none after {from}");
                    most_between = most_between.max(within(from, from + 0.2));
                }
            }
        }
        assert!(most_between < 12, "{most_between}");
        assert_eq!(within(last + 0.3, 30.0), 0);
        assert!((80..=140).contains(&landed.len()), "{}", landed.len());
    }

    fn finished_cone(key: &str, inks: &[&str], lasts: [f32; 2]) {
        finished(key, inks, lasts, "reach");
    }

    /// `size`: the row's number that its release goes by, a cone's reach or a round's radius.
    fn finished(key: &str, inks: &[&str], [release, hit]: [f32; 2], size: &str) {
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
        let looks = crate::looks::Looks::load_dir(dir).unwrap();
        let table = FxTable::load_dir(dir, &looks.abilities).unwrap_or_else(|p| panic!("{p:#?}"));
        let recipe = table.get(key).expect("the row's recipe");
        let beats: Vec<Beat> = recipe.beats.iter().map(|b| b.beat).collect();
        assert_eq!(beats, [Beat::Cast, Beat::Release, Beat::Hit]);
        for beat in [Beat::Stands, Beat::Impact, Beat::Windup] {
            assert!(table.beat(key, beat).is_none(), "{key}: {beat:?}");
        }
        let mut most = 0;
        for beat in &recipe.beats {
            let mut vertices = 0;
            for row in &beat.layers {
                let l = &row.layer;
                assert!(
                    matches!(l.shape, Shape::Particles | Shape::Glint),
                    "{:?}: {:?}",
                    beat.beat,
                    l.shape
                );
                assert!(
                    (l.ink.iter()).all(|i| inks.contains(&i.key.as_str()) && i.chosen.is_none())
                );
                let written = |field: &str| {
                    let found = row.fields.iter().find(|(name, _)| name == field);
                    found.map_or("", |(_, text)| text.as_str())
                };
                if beat.beat == Beat::Release && l.shape == Shape::Particles {
                    let round = size == "radius";
                    let arc = [gm_model::fx::Arc::Row, gm_model::fx::Arc::Round];
                    assert_eq!(l.arc, arc[round as usize]);
                    assert_eq!(l.at == gm_model::fx::Anchor::Impact, round);
                    let far = [written("out"), written("base")];
                    assert!(far.iter().any(|t| t.contains(size)), "{key}: {far:?}");
                    let rises = written("fall").contains("-> -");
                    assert_eq!(rises, key == "flame_burst", "{}", written("fall"));
                }
                // (A glint is two triangles, or four with its core: twelve at most.)
                vertices += l.particles_vertices().max(12);
            }
            most = most.max(vertices);
        }
        assert!(
            (2000..=BREATH_VERTICES).contains(&most),
            "{key}: {most} vertices at most"
        );
        let lasts = |beat| table.beat(key, beat).unwrap().lasts.as_ref().unwrap();
        let row = Row::default();
        assert_eq!(lasts(Beat::Release).1.at(&row, 0.0, 0.0), release);
        assert_eq!(lasts(Beat::Hit).1.at(&row, 0.0, 0.0), hit);
    }

    /// The most vertices a frame of a finished skill's release has (LOOK.md 13.14: Frost
    /// Breath's 3,432 of particles and the glint is the most there is).
    const BREATH_VERTICES: usize = 3600;

    /// LOOK.md 13.14: a layer of particles is read from the table as the reader reads it,
    /// its lists as they are written and its yes or no as a word (a stream is born
    /// `again`); and what the reader refuses of it is refused by its layer.
    #[test]
    fn a_layer_of_particles_is_read_and_refused_by_its_layer() {
        let stream = |n: u32, more: &str| {
            format!(
                r#"
[[fx]]
key = "frost"
like = "base"
[fx.cast]
layers = [{{ shape = "particles", at = "chest", ink = ["fire.C", "fire"], n = {n}, each = "mote", pitch = [-30, 60], born = "0.1 + 0.5 x cast", life = 0.2, out = "20 -> 0", r = 1.5, vary = [0.3, 0.2, 0.1], seed = 9{more} }}]
"#
            )
        };
        let table = load(&stream(12, ", again = true"), Some("frost")).unwrap();
        let row = &table.beat("frost", Beat::Cast).unwrap().layers[0];
        let l = &row.layer;
        assert_eq!(
            (l.shape, l.n, l.again, l.seed),
            (Shape::Particles, 12, true, 9)
        );
        assert_eq!((l.pitch, l.vary), ([-30.0, 60.0], [0.3, 0.2, 0.1]));
        let written = |name: &str| row.fields.iter().find(|(n, _)| n == name).map(|f| &*f.1);
        assert_eq!(written("again"), Some("true"));
        assert_eq!(written("vary"), Some("0.3 | 0.2 | 0.1"));
        let layer = "recipe frost, beat cast, layer 1 (particles)";
        refused(&stream(97, ""), Some("frost"), layer, "from 1 to 96");
        refused(&stream(12, r#", arc = "row""#), Some("frost"), layer, "arc");
        refused(
            &stream(12, r#", length = "reach""#),
            Some("frost"),
            layer,
            "reach",
        );
    }

    /// LOOK.md 13.14: a recipe of its own is read layer by layer, each field as written,
    /// and travels to the manifest as its fields in text.
    #[test]
    fn a_recipe_of_its_own_is_read_layer_by_layer() {
        let table = load(
            r#"
[[fx]]
key = "firebolt"
like = "verb/projectile"
[fx.travel]
layers = [
  { shape = "glint", at = "bolt", r = "5 x radius least 2.5", ink = "fire", alpha = 0.35 },
  { shape = "trail", at = "bolt", length = "0.07 x speed limit 14 96", half = 4.8, ink = ["fire", "fire.C"], alpha = [0, 0.9] },
]
[fx.impact]
lasts = 0.3
layers = [{ shape = "glint", at = "impact", r = 12, ink = "fire.C", alpha = 0.8, fade = "1 -> 0 out over 0.1" }]
"#,
            Some("firebolt"),
        )
        .unwrap();
        let recipe = table.get("firebolt").unwrap();
        assert_eq!(
            recipe.beats.iter().map(|b| b.beat).collect::<Vec<_>>(),
            [Beat::Travel, Beat::Impact]
        );
        let travel = table.beat("firebolt", Beat::Travel).unwrap();
        assert_eq!(travel.layers.len(), 2);
        let trail = &travel.layers[1].layer;
        assert_eq!((trail.shape, &trail.at), (Shape::Trail, &Anchor::Bolt));
        assert_eq!(trail.alpha, [0.0, 0.9]);
        // Its own beats, and through `like` its verb's hit (and no cast: nobody has one).
        assert!(table.beat("firebolt", Beat::Hit).is_some());
        assert!(table.beat("firebolt", Beat::Cast).is_none());
        // sRGB in the table, linear light in the manifest.
        let fire = table.ink("fire").unwrap();
        assert!((fire.main[0] - 0.871).abs() < 0.001 && (fire.main[2] - 0.010).abs() < 0.001);
        assert_eq!(table.ink("spark").unwrap().edge, [1.0, 0.8, 0.3]);
        let entry = table
            .entries()
            .into_iter()
            .find(|e| e.key == "firebolt")
            .unwrap();
        assert_eq!(entry.like.as_deref(), Some("verb/projectile"));
        assert_eq!(entry.beats[1].beat, "impact");
        assert_eq!(entry.beats[1].lasts.as_deref(), Some("0.3"));
        let field = |name: &str| {
            let f = entry.beats[0].layers[1].iter().find(|f| f.name == name);
            f.map(|f| f.value.as_str())
        };
        assert_eq!(field("ink"), Some("fire | fire.C"));
        assert_eq!(field("alpha"), Some("0 | 0.9"));
        assert_eq!(field("half"), Some("4.8"));
        assert_eq!(table.ink_entries().len(), 2);
    }

    /// CONTENT.md 5.1: a row that names a recipe the table does not have is refused, by the
    /// row.
    #[test]
    fn an_unknown_recipe_is_refused_by_its_row() {
        refused(
            "",
            Some("fire_bolt"),
            "ability firebolt",
            "fx `fire_bolt` is no recipe",
        );
    }

    const GLINT: &str = "[[fx]]\nkey = \"firebolt\"\n[fx.impact]\nlasts = 0.3\nlayers = [{ shape = \"glint\", at = \"impact\", r = 12, ink = \"fire\"";

    /// A recipe with one glint of an impact, and `more` among its fields.
    fn glint(more: &str) -> String {
        format!("{GLINT}{more} }}]\n")
    }

    #[test]
    fn an_unknown_primitive_is_refused_by_its_layer() {
        refused(
            &glint("").replace("glint", "sphere"),
            None,
            "recipe firebolt, beat impact, layer 1 (sphere)",
            "shape `sphere` is not a shape",
        );
    }

    #[test]
    fn an_unknown_ink_is_refused_by_its_layer() {
        refused(
            &glint("").replace("\"fire\"", "\"flame.C\""),
            None,
            "recipe firebolt, beat impact, layer 1 (glint)",
            "ink `flame` is no ink of the table",
        );
        // An ink that is chosen needs every ink it chooses among.
        refused(
            &glint("").replace("\"fire\"", "\"side\""),
            None,
            "layer 1 (glint)",
            "ink `side/own` is no ink of the table (`side` chooses among side/own, side/ally, side/foe)",
        );
    }

    #[test]
    fn an_unknown_anchor_is_refused_by_its_layer() {
        refused(
            &glint("").replace("\"impact\", r", "\"Hand\", r"),
            None,
            "recipe firebolt, beat impact, layer 1 (glint)",
            "at `Hand` is not an anchor this beat has",
        );
        refused(
            &glint("").replace("\"impact\", r", "\"staff_head\", r"),
            None,
            "recipe firebolt, beat impact, layer 1 (glint)",
            "at `staff_head` is not an anchor this beat has",
        );
    }

    #[test]
    fn an_unknown_curve_is_refused_by_its_layer() {
        refused(
            &glint(", fade = \"1 -> 0 ease\""),
            None,
            "recipe firebolt, beat impact, layer 1 (glint)",
            "fade `ease` is not a word of a term there",
        );
    }

    #[test]
    fn an_unknown_field_is_refused_by_its_layer() {
        refused(
            &glint(", radius = 4"),
            None,
            "recipe firebolt, beat impact, layer 1 (glint)",
            "`radius` is no field of this shape",
        );
    }

    #[test]
    fn a_number_out_of_its_range_is_refused_by_its_layer() {
        for (more, what) in [
            (", alpha = 1.2", "alpha 1.2 is not from 0 to 1"),
            (", lift = 999", "lift 999 is not within 256 units"),
            (", fade = \"3 -> 0\"", "fade 3 is not from 0 to 1"),
        ] {
            refused(&glint(more), None, "layer 1 (glint)", what);
        }
        refused(
            &glint("").replace("r = 12", "r = 9000"),
            None,
            "layer 1 (glint)",
            "r 9000 is not from 0 to 4096 units",
        );
        refused(
            &glint("").replace("lasts = 0.3", "lasts = 99"),
            None,
            "recipe firebolt, beat impact",
            "lasts 99 is not over 0 and at most 30 seconds",
        );
    }

    /// The rest of what the check refuses, each with the row it names.
    #[test]
    fn every_other_refusal_names_its_row() {
        let fx = |body: &str| format!("[[fx]]\nkey = \"firebolt\"\n{body}\n");
        for (more, row, what) in [
            (
                fx("[fx.whoosh]\nlayers = []"),
                "recipe firebolt",
                "`whoosh` is no beat",
            ),
            (
                fx("travel = \"glint\""),
                "recipe firebolt, beat travel",
                "a beat is a table",
            ),
            (
                fx("[fx.travel]\nlayers = []\nloops = 2"),
                "recipe firebolt, beat travel",
                "`loops` is no field of a beat",
            ),
            (
                fx("[fx.travel]\nlasts = 1\nlayers = []"),
                "recipe firebolt, beat travel",
                "`lasts` is a moment's",
            ),
            (
                fx("[fx.impact]\nlayers = []"),
                "recipe firebolt, beat impact",
                "no `lasts`",
            ),
            (
                fx("[fx.impact]\nlasts = \"0.2 + sweep\"\nlayers = []"),
                "recipe firebolt, beat impact",
                "lasts `0.2 + sweep` is not seconds",
            ),
            (
                fx("[fx.impact]\nlasts = true\nlayers = []"),
                "recipe firebolt, beat impact",
                "lasts true is not seconds or a term",
            ),
            (
                fx("[fx.impact]\nlasts = 0.3"),
                "recipe firebolt, beat impact",
                "no `layers`",
            ),
            (
                fx("[fx.impact]\nlasts = 0.3\nlayers = \"glint\""),
                "recipe firebolt, beat impact",
                "layers is a list of layers",
            ),
            (
                fx("[fx.impact]\nlasts = 0.3\nlayers = [\"glint\"]"),
                "beat impact, layer 1",
                "a layer is a table",
            ),
            (
                glint(", fade = { from = 1 }"),
                "layer 1 (glint)",
                "is not a word, a number or a list of them",
            ),
            (
                glint(", ink2 = [[1]]"),
                "layer 1 (glint)",
                "is not a word, a number or a list of them",
            ),
            (
                fx("like = \"verb/bolt\""),
                "recipe firebolt",
                "like `verb/bolt` is no recipe of the table",
            ),
            (
                fx("like = 3"),
                "recipe firebolt",
                "like 3 is not a recipe's key",
            ),
            (
                fx("like = \"firebolt\""),
                "recipe firebolt",
                "its `like` comes back to itself",
            ),
            (
                "[[fx]]\nkey = \"a\"\nlike = \"b\"\n[[fx]]\nkey = \"b\"\nlike = \"a\"\n"
                    .to_string(),
                "recipe a",
                "its `like` comes back to itself",
            ),
            (
                "[[fx]]\nkey = \"Fire Bolt\"\n".to_string(),
                "recipe `Fire Bolt`",
                "not a key",
            ),
            (
                "[[fx]]\nlike = \"base\"\n".to_string(),
                "recipe 8",
                "no `key`",
            ),
            (
                "[[fx]]\nkey = \"verb/guard\"\n".to_string(),
                "recipe verb/guard",
                "two recipes have this key",
            ),
            (
                "[[fx]]\nkey = \"verb/swing\"\n".to_string(),
                "recipe verb/swing",
                "`swing` is no verb",
            ),
            (
                "[[ink]]\nkey = \"fire\"\nmain = [1, 2, 3]\n".to_string(),
                "ink fire",
                "two inks have this key",
            ),
            (
                "[[ink]]\nmain = [1, 2, 3]\n".to_string(),
                "ink 3",
                "no `key`",
            ),
            (
                "[[ink]]\nkey = \"Water\"\nmain = [1, 2, 3]\n".to_string(),
                "ink `Water`",
                "not a key",
            ),
            (
                "[[ink]]\nkey = \"side\"\nmain = [1, 2, 3]\n".to_string(),
                "ink side",
                "is what chooses an ink",
            ),
            (
                "[[ink]]\nkey = \"water\"\n".to_string(),
                "ink water",
                "no `main`",
            ),
            (
                "[[ink]]\nkey = \"water\"\nmain = [70, 145, 300]\n".to_string(),
                "ink water",
                "main [70, 145, 300] is not three numbers from 0 to 255",
            ),
            (
                "[[ink]]\nkey = \"water\"\nlight = \"linear\"\nmain = [0.3, 0.5, 1.5]\n"
                    .to_string(),
                "ink water",
                "is not three numbers from 0 to 1",
            ),
            (
                "[[ink]]\nkey = \"water\"\nmain = [70, 145]\n".to_string(),
                "ink water",
                "is not three numbers",
            ),
            (
                "[[ink]]\nkey = \"water\"\nmain = [1, 2, 3]\nlight = \"hsl\"\n".to_string(),
                "ink water",
                "is neither \"srgb\"",
            ),
            (
                "[[ink]]\nkey = \"water\"\nmain = [1, 2, 3]\nglow = 2\n".to_string(),
                "ink water",
                "`glow` is no field of an ink",
            ),
            (
                "[colours]\nfire = 1\n".to_string(),
                "fx.toml",
                "`colours` is no part of the table",
            ),
        ] {
            refused(&more, None, row, what);
        }
        // A verb's recipe missing: every row without `fx` would draw nothing of that verb.
        let without = LEAST.replace("key = \"verb/guard\"", "key = \"guarding\"");
        let problems = FxTable::load_str(&without, &rows(None)).unwrap_err();
        assert!(
            problems.iter().any(|p| p.contains("no recipe verb/guard")),
            "{problems:?}"
        );
        // Three problems in one table: all are said.
        let problems = load(&glint(", radius = 4, alpha = 7"), Some("nothing")).unwrap_err();
        assert_eq!(problems.len(), 2, "{problems:?}");
        let problems = load(
            &format!(
                "{}[fx.travel]\nlayers = [{{ shape = \"glint\" }}]\n",
                glint(", alpha = 7")
            ),
            Some("nothing"),
        )
        .unwrap_err();
        assert_eq!(problems.len(), 3, "{problems:?}");
    }

    /// By hand, on a table of a kit to come (`GM_FX_CHECK=FILE cargo test -p gm-content --
    /// --ignored a_kit_s_recipes_read`): every problem the check finds in it is printed,
    /// with how many recipes, beats and layers it holds and what they come to in the
    /// manifest. The shipped table (the verbs' recipes and their inks) goes before it when
    /// the file has none.
    #[test]
    #[ignore = "a file of a kit to come, by hand"]
    fn a_kit_s_recipes_read() {
        let Ok(path) = std::env::var("GM_FX_CHECK") else {
            return;
        };
        let text = std::fs::read_to_string(&path).unwrap();
        let shipped = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content/fx.toml");
        let shipped = std::fs::read_to_string(shipped).unwrap();
        let alone = text.contains("key = \"verb/melee_arc\"");
        let text = if alone {
            text
        } else {
            format!("{shipped}\n{text}")
        };
        match FxTable::load_str(&text, &[]) {
            Ok(table) => {
                let beats: usize = table.recipes.iter().map(|r| r.beats.len()).sum();
                let layers: usize = table
                    .recipes
                    .iter()
                    .flat_map(|r| &r.beats)
                    .map(|b| b.layers.len())
                    .sum();
                println!(
                    "{path}: reads: {} inks, {} points, {} recipes, {beats} beats, {layers} layers \
                     (with the shipped table's: {})",
                    table.inks.len(),
                    table.points.len(),
                    table.recipes.len(),
                    !alone
                );
                // What it comes to in the manifest, and packed as a file of its own.
                let base = FxTable::load_str(&shipped, &[]).unwrap();
                let bytes = |t: &FxTable, name: &str| {
                    let m = gm_model::manifest::Manifest {
                        inks: t.ink_entries(),
                        fx: t.entries(),
                        points: t.points.clone(),
                        ..Default::default()
                    };
                    let encoded = m.encode();
                    // (GM_FX_OUT=DIR keeps the records, to pack them and see.)
                    if let Ok(dir) = std::env::var("GM_FX_OUT") {
                        std::fs::write(std::path::Path::new(&dir).join(name), &encoded).unwrap();
                    }
                    encoded.len()
                };
                let (all, verbs) = (bytes(&table, "all.gmc"), bytes(&base, "verbs.gmc"));
                println!(
                    "{path}: in the manifest: {} bytes ({} with the verbs' recipes, which are {})",
                    all.saturating_sub(if alone { 0 } else { verbs }),
                    all,
                    verbs
                );
            }
            Err(problems) => {
                for p in &problems {
                    println!("{p}");
                }
                panic!("{path}: {} problem(s)", problems.len());
            }
        }
    }
}
