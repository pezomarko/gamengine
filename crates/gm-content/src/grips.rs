//! The grips' table (`grips.toml`; LOOK.md 6.3, CONTENT.md 3.1): how each hold is held
//! and carried, and one row a prop with what is that prop's own: how its file is brought
//! into the props' convention, where the palm sits along its haft, how thick the haft is
//! there, and the second hand's point. Read with the holds of `anims.toml` (which prop is
//! of which hold) into [`gm_model::grip::Grip`] rows, which the bundle's `clips.gmk`
//! carries to every client.

use std::collections::BTreeMap;
use std::path::Path;

use glam::Vec3;
use gm_core::sim::anim;
use gm_model::blow::{Blow, Key, Kick, PHASES};
use gm_model::grip::{CARRIED, GUARDED, Grip, Palm, Second, Shape, Stance};
use gm_model::stow::{Lay, Station};
use serde::Deserialize;

use crate::ContentError;
use crate::items::Fit;

pub const FILE: &str = "grips.toml";

/// The moment a path of one key is held to.
pub const HELD_TO: f32 = 2.0;

/// The states a row may name.
const STATES: [(&str, u8); 12] = [
    ("idle", anim::IDLE),
    ("run", anim::RUN),
    ("air", anim::AIR),
    ("dash", anim::DASH),
    ("windup", anim::WINDUP),
    ("swing", anim::SWING),
    ("recover", anim::RECOVER),
    ("guard", anim::GUARD),
    ("parry", anim::PARRY),
    ("cast", anim::CAST),
    ("stagger", anim::STAGGER),
    ("reload", anim::RELOAD),
];

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct GripsToml {
    #[serde(default)]
    hold: BTreeMap<String, HoldRow>,
    #[serde(default)]
    prop: BTreeMap<String, PropRow>,
    #[serde(default)]
    blow: BTreeMap<String, BlowRow>,
}

/// `[blow.NAME]`: a kind of blow as the path its weapon takes (LOOK.md 6.8).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlowRow {
    /// What its maker calls it, where that is more than its key can say (a key has the letters
    /// a to z alone): the pose bench's (LOOK.md 6.9), and nothing the game reads.
    #[serde(default)]
    pub name: Option<String>,
    /// Both hands are on the weapon through it, when the weapon has a second point.
    #[serde(default)]
    pub two: bool,
    pub keys: Vec<KeyRow>,
}

/// A moment of a path: a stance's `at`, `to`, `edge` and `turn` at the time `t`, counted
/// in the blow's parts (0 its start, 1 where it lands, 2 the end of its active part, 3
/// its end).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyRow {
    pub t: f32,
    pub at: [f32; 3],
    pub to: [f32; 3],
    #[serde(default)]
    pub edge: Option<[f32; 3]>,
    #[serde(default)]
    pub turn: f32,
    /// The trunk leaned forward from the hips, degrees.
    #[serde(default)]
    pub lean: f32,
    /// How far the leading hand has slid down the haft to the rear one, 0 to 1.
    #[serde(default)]
    pub slide: f32,
}

/// A hold's `kick`: what a shot does to its stance.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KickRow {
    /// Back along the bore, lengths of the arm.
    pub back: f32,
    /// The muzzle tipped up, degrees.
    pub up: f32,
    /// Over so long, seconds.
    pub secs: f32,
}

/// `[hold.NAME]`: what every prop of the hold shares.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoldRow {
    /// `"left"`: the hold's own hand is the left (a bow).
    #[serde(default)]
    pub hand: Option<String>,
    /// How the convention's axes lie in the fist, degrees (`gm_model::grip::Grip`).
    #[serde(default)]
    pub turn: f32,
    #[serde(default)]
    pub roll: f32,
    /// What the hold's props are for the convention: `"haft"` (without), `"stock"` (what
    /// is aimed), `"plate"` (a shield, a book: no haft is asked of it).
    #[serde(default)]
    pub shape: Option<String>,
    /// The states of a clip in which the second hand is on the haft.
    #[serde(default)]
    pub two: Vec<String>,
    #[serde(default)]
    pub stance: Option<StanceRow>,
    /// Where the weapon is held to guard and to parry: a stance in the same terms.
    #[serde(default)]
    pub guard: Option<StanceRow>,
    /// How it is held up into the first person's view: a stance in the same terms, without
    /// states (`gm_model::grip::in_view`; `Stance::VIEW` without).
    #[serde(default)]
    pub view: Option<StanceRow>,
    /// What a shot does to the stance (what is aimed).
    #[serde(default)]
    pub kick: Option<KickRow>,
    /// How it lies when it is put away (LOOK.md 6.7).
    #[serde(default)]
    pub back: Option<BackRow>,
    /// How the second hand holds what the hold's props are (`gm_model::grip::Second`).
    #[serde(default)]
    pub second: Option<SecondRow>,
}

/// How a thing lies on the back: its station, and its turns there.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackRow {
    #[serde(default)]
    pub way: Laid,
    /// From the upright, degrees.
    #[serde(default)]
    pub lean: Option<f32>,
    /// About its own haft, degrees.
    #[serde(default)]
    pub roll: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Laid {
    #[default]
    Down,
    Up,
    Flat,
}

impl BackRow {
    fn lay(self) -> Lay {
        let (station, lean) = match self.way {
            Laid::Down => (Station::Down, Lay::SLUNG.lean),
            Laid::Up => (Station::Up, Lay::SLUNG.lean),
            Laid::Flat => (Station::Flat, 0.0),
        };
        Lay {
            station,
            lean: self.lean.unwrap_or(lean),
            roll: self.roll,
        }
    }
}

/// A hold's `second`: the second hand's way with a long haft.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecondRow {
    /// How far from the first hand it is carried, in breadths of the body's shoulders
    /// (and no further than the prop's own `second`).
    #[serde(default)]
    pub apart: f32,
    /// `"under"`: turned the other way than the first hand, its palm under the haft;
    /// `"over"`: as the first hand; without: as the arm reaches nearest.
    #[serde(default)]
    pub palm: Option<String>,
    /// The share of the spacing left when the hand has slid down to the first, in a blow.
    #[serde(default = "whole")]
    pub slide: f32,
}

fn whole() -> f32 {
    1.0
}

/// A hold's stance: `at` the palm from the shoulder in arm lengths, `to` the haft's and
/// `edge` the edge's direction, all as (forward, outward, up) in the body's own frame.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StanceRow {
    pub at: [f32; 3],
    pub to: [f32; 3],
    #[serde(default)]
    pub edge: Option<[f32; 3]>,
    /// The second hand is on the haft in it.
    #[serde(default)]
    pub two: bool,
    /// The trunk turned in it, degrees: the holding hand's shoulder drawn back.
    #[serde(default)]
    pub turn: f32,
    /// The states it is held in; standing, striding, in the air and dashing without.
    #[serde(default)]
    pub states: Option<Vec<String>>,
}

/// What is wrong with a stance's numbers, whoever's it is.
fn stance_problems(owner: &str, s: &StanceRow, problems: &mut Vec<String>) {
    let unit = |v: [f32; 3]| Vec3::from(v).length() > 0.1 && Vec3::from(v).length() < 10.0;
    let near = Vec3::from(s.at).length() <= 1.2 && s.turn.abs() <= 60.0;
    if !unit(s.to) || s.edge.is_some_and(|e| !unit(e)) || !near {
        problems.push(format!(
            "{FILE}: {owner}: a stance's `to` and `edge` are directions, its `at` within the \
             arm's reach (lengths of the arm), its `turn` within 60 degrees"
        ));
    }
    if let Some(names) = &s.states {
        states(names, &format!("{owner}: stance"), problems);
    }
}

/// `[prop.KEY]`: what is one prop's own.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropRow {
    /// How the model's file is brought into the convention (CONTENT.md 3.1): only where
    /// the file breaks it.
    #[serde(default)]
    pub fit: Option<Fit>,
    /// Where the palm sits: units along the haft from the origin, or that and how far off
    /// the axis towards the edge (a handle under a bore).
    #[serde(default)]
    pub palm: Option<Reach>,
    /// The haft's radius in the fist, units.
    pub radius: f32,
    /// The second hand's point: units along the haft from the palm, or that and how far
    /// off the axis towards the edge.
    #[serde(default)]
    pub second: Option<Reach>,
    /// The haft's radius there (the palm's without).
    #[serde(default)]
    pub radius2: Option<f32>,
    /// How it lies when it is put away, in place of its hold's.
    #[serde(default)]
    pub back: Option<BackRow>,
    /// Turned in the fist beside the hold's `turn` and `roll`, degrees.
    #[serde(default)]
    pub turn: f32,
    #[serde(default)]
    pub roll: f32,
    /// Where it is carried, in place of its hold's stance: a weapon that is not carried as
    /// the others of its hold are (a scythe's blade hangs down where an axe's bit is up).
    #[serde(default)]
    pub stance: Option<StanceRow>,
    /// Where it is held to guard and to parry, in place of its hold's.
    #[serde(default)]
    pub guard: Option<StanceRow>,
}

impl Reach {
    /// Along the haft, and off its axis towards the edge.
    pub fn pair(self) -> (f32, f32) {
        match self {
            Reach::Along(at) => (at, 0.0),
            Reach::Off([at, off]) => (at, off),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Reach {
    Along(f32),
    Off([f32; 2]),
}

/// The table as read.
#[derive(Clone, Debug, Default)]
pub struct Grips {
    pub holds: BTreeMap<String, HoldRow>,
    pub props: BTreeMap<String, PropRow>,
    /// The blows' paths, by name (a play row of `anims.toml` names one: `path`).
    pub blows: BTreeMap<String, BlowRow>,
    /// `anims.toml`'s `[holds]`: the props of each hold.
    pub of: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
struct HoldsOnly {
    #[serde(default)]
    holds: BTreeMap<String, Vec<String>>,
}

fn states(names: &[String], owner: &str, problems: &mut Vec<String>) -> u32 {
    let mut bits = 0;
    for n in names {
        match STATES.iter().find(|(name, _)| name == n) {
            Some((_, s)) => bits |= 1 << s,
            None => problems.push(format!(
                "{FILE}: {owner}: `{n}` is no state ({})",
                STATES.map(|(n, _)| n).join(", ")
            )),
        }
    }
    bits
}

fn read<T: serde::de::DeserializeOwned + Default>(path: &Path) -> Result<T, ContentError> {
    if !path.is_file() {
        return Ok(T::default());
    }
    let text = std::fs::read_to_string(path).map_err(|source| ContentError::Io {
        path: path.display().to_string(),
        source,
    })?;
    toml::from_str(&text).map_err(|source| ContentError::Toml {
        path: path.display().to_string(),
        source,
    })
}

/// What is wrong with a hold's second hand's way and its kick.
fn way_problems(hold: &str, row: &HoldRow) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some(second) = &row.second {
        let palm = matches!(
            second.palm.as_deref(),
            None | Some("under" | "over" | "beneath")
        );
        let sane =
            (0.0..=3.0).contains(&second.apart) && second.slide > 0.05 && second.slide <= 1.0;
        if !palm || !sane {
            problems.push(format!(
                "{FILE}: hold {hold}: `second` has `apart` within 3 breadths of the \
                 shoulders, `palm` \"under\", \"over\" or \"beneath\", `slide` within 0.05 to 1"
            ));
        }
    }
    let sane = |k: KickRow| {
        (0.0..=0.5).contains(&k.back) && k.up.abs() <= 45.0 && (0.0..=1.0).contains(&k.secs)
    };
    if row.kick.is_some_and(|k| !sane(k)) {
        problems.push(format!(
            "{FILE}: hold {hold}: a kick is at most half an arm back, 45 degrees up, a second long"
        ));
    }
    problems
}

impl Grips {
    /// `dir/grips.toml` with the holds of `dir/anims.toml`; an empty table for a content
    /// directory without the file.
    pub fn load(dir: &Path) -> Result<Grips, ContentError> {
        let table: GripsToml = read(&dir.join(FILE))?;
        let anims: HoldsOnly = read(&dir.join("anims.toml"))?;
        Ok(Grips {
            holds: table.hold,
            props: table.prop,
            blows: table.blow,
            of: anims.holds,
        })
    }

    /// How a prop's file is brought into the convention: as it is without a row.
    pub fn fit(&self, prop: &str) -> Fit {
        self.props.get(prop).and_then(|p| p.fit).unwrap_or_default()
    }

    /// The hold a prop is of.
    pub fn hold_of(&self, prop: &str) -> Option<&str> {
        self.of
            .iter()
            .find(|(_, props)| props.iter().any(|p| p == prop))
            .map(|(hold, _)| hold.as_str())
    }

    /// What a prop is for the convention (its hold's `shape`).
    pub fn shape(&self, prop: &str) -> Shape {
        let hold = self.hold_of(prop).and_then(|h| self.holds.get(h));
        match hold.and_then(|h| h.shape.as_deref()) {
            Some("plate") => Shape::Plate,
            Some("stock") => Shape::Stock,
            _ => Shape::Haft,
        }
    }

    /// What is wrong with the table: a prop of a hold without a row, a row for no prop,
    /// a hold without a row, numbers out of their ranges.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (hold, props) in &self.of {
            if !self.holds.contains_key(hold) {
                problems.push(format!(
                    "{FILE}: the hold `{hold}` has no row ([hold.{hold}])"
                ));
            }
            for prop in props {
                if !self.props.contains_key(prop) {
                    problems.push(format!(
                        "{FILE}: the prop `{prop}` (a {hold}) has no row ([prop.{prop}]): its \
                         radius, and its second hand's point when it is held in two"
                    ));
                }
            }
        }
        for hold in self.holds.keys().filter(|h| !self.of.contains_key(*h)) {
            problems.push(format!("{FILE}: [hold.{hold}] is no hold of anims.toml"));
        }
        for (key, row) in &self.props {
            let owner = format!("prop {key}");
            let ok = row.radius.is_finite() && row.radius > 0.05 && row.radius <= 8.0;
            let ok2 = row
                .radius2
                .is_none_or(|r| r.is_finite() && r > 0.05 && r <= 8.0);
            if !ok || !ok2 {
                problems.push(format!(
                    "{FILE}: {owner}: a radius is within 0.05 to 8 units"
                ));
            }
            let (palm, drop) = row.palm.map_or((0.0, 0.0), Reach::pair);
            let turns = row.roll.abs() <= 360.0 && row.turn.abs() <= 360.0;
            if !(palm.abs() <= 64.0 && drop.abs() <= 16.0 && turns) {
                problems.push(format!(
                    "{FILE}: {owner}: `palm` is within 64 units, `turn` and `roll` within a turn"
                ));
            }
            if let Some(fit) = row.fit {
                let finite = fit.mov.iter().chain(&fit.turn).all(|v| v.is_finite())
                    && fit.scale.is_finite()
                    && fit.scale > 0.0
                    && fit.scale <= 100.0;
                if !finite {
                    problems.push(format!(
                        "{FILE}: {owner}: a fit must be finite with a scale in (0, 100]"
                    ));
                }
            }
        }
        let props = self.props.iter().map(|(k, r)| (k, r.back));
        for (key, back) in props.chain(self.holds.iter().map(|(k, r)| (k, r.back))) {
            let lay = back.map_or(Lay::SLUNG, BackRow::lay);
            if !(0.0..=50.0).contains(&lay.lean) || lay.roll.abs() > 360.0 {
                problems.push(format!(
                    "{FILE}: {key}: on the back a thing leans 0 to 50 degrees and is rolled within a turn"
                ));
            }
        }
        for (hold, row) in &self.holds {
            if !matches!(row.hand.as_deref(), None | Some("left") | Some("right")) {
                problems.push(format!(
                    "{FILE}: hold {hold}: `hand` is \"left\" or \"right\""
                ));
            }
            if !matches!(
                row.shape.as_deref(),
                None | Some("haft" | "stock" | "plate")
            ) {
                problems.push(format!(
                    "{FILE}: hold {hold}: `shape` is \"haft\", \"stock\" or \"plate\""
                ));
            }
            states(&row.two, &format!("hold {hold}"), &mut problems);
            problems.extend(way_problems(hold, row));
            for s in [&row.stance, &row.guard, &row.view].into_iter().flatten() {
                stance_problems(&format!("hold {hold}"), s, &mut problems);
            }
        }
        // A prop's own carry and guard: stances as its hold's are, and in their place.
        for (key, row) in &self.props {
            let hold = self.hold_of(key).and_then(|h| self.holds.get(h));
            let own = [
                ("stance", &row.stance, hold.map(|h| h.stance.is_some())),
                ("guard", &row.guard, hold.map(|h| h.guard.is_some())),
            ];
            for (name, s, held) in own {
                let Some(s) = s else { continue };
                stance_problems(&format!("prop {key}"), s, &mut problems);
                if held == Some(false) {
                    problems.push(format!(
                        "{FILE}: prop {key}: a `{name}` of its own is in the place of its \
                         hold's, which has none"
                    ));
                }
            }
        }
        self.path_problems(&mut problems);
        problems
    }

    /// What is wrong with the blows' paths: their keys' count, order and numbers.
    fn path_problems(&self, problems: &mut Vec<String>) {
        let most = gm_model::clips::limits::MAX_PATHS;
        if self.blows.len() > most {
            problems.push(format!(
                "{FILE}: {} blows; at most {most}",
                self.blows.len()
            ));
        }
        for (name, row) in &self.blows {
            let unit = |v: [f32; 3]| Vec3::from(v).length() > 0.1 && Vec3::from(v).length() < 10.0;
            let timed = row.keys.windows(2).all(|w| w[0].t < w[1].t);
            let within = (row.keys.iter()).all(|k| (0.0..=PHASES).contains(&k.t));
            if row.keys.is_empty() || row.keys.len() > 32 || !timed || !within {
                problems.push(format!(
                    "{FILE}: blow {name}: a path is 1 to 32 keys in the order of their times, \
                     each `t` within 0 to {PHASES}"
                ));
            }
            let edged = row.keys.iter().filter(|k| k.edge.is_some()).count();
            if edged != 0 && edged != row.keys.len() {
                problems.push(format!(
                    "{FILE}: blow {name}: every key names its `edge`, or none does"
                ));
            }
            for k in &row.keys {
                let near = Vec3::from(k.at).length() <= 1.3
                    && k.turn.abs() <= 75.0
                    && k.lean.abs() <= 75.0
                    && (0.0..=1.0).contains(&k.slide);
                if !unit(k.to) || k.edge.is_some_and(|e| !unit(e)) || !near {
                    problems.push(format!(
                        "{FILE}: blow {name}, t = {}: `to` and `edge` are directions, `at` is \
                         within the arm's reach (lengths of the arm), `turn` and `lean` within \
                         75 degrees, `slide` within 0 to 1",
                        k.t
                    ));
                }
            }
        }
    }

    /// The paths for the bundle, in their names' order: what a play row's `path` indexes.
    /// A path of one key is a pose: come to at the key's time and held to the moment 2.
    pub fn paths(&self) -> Vec<(String, Blow)> {
        let key = |k: &KeyRow| Key {
            t: k.t,
            at: Vec3::from(k.at),
            to: Vec3::from(k.to),
            edge: k.edge.map_or(Vec3::ZERO, Vec3::from),
            turn: k.turn,
            lean: k.lean,
            slide: k.slide,
        };
        let blow = |row: &BlowRow| {
            let mut keys: Vec<Key> = row.keys.iter().map(key).collect();
            if let [pose] = keys[..]
                && pose.t < HELD_TO
            {
                keys.push(Key { t: HELD_TO, ..pose });
            }
            Blow { two: row.two, keys }
        };
        (self.blows.iter())
            .map(|(name, row)| (name.clone(), blow(row)))
            .collect()
    }

    /// A prop's row for the bundle: its own numbers on its hold's. None for a prop of no
    /// hold or without its rows (`problems` says which).
    pub fn grip(&self, prop: &str) -> Option<Grip> {
        let hold = self.holds.get(self.hold_of(prop)?)?;
        let row = self.props.get(prop)?;
        let mut unused = Vec::new();
        let second = row.second.map(|reach| {
            let (at, off) = reach.pair();
            let fixed = Second::fixed(
                at,
                off,
                row.radius2.unwrap_or(row.radius),
                states(&hold.two, "", &mut unused),
            );
            match &hold.second {
                Some(way) => Second {
                    apart: way.apart,
                    palm: match way.palm.as_deref() {
                        Some("under") => Palm::Under,
                        Some("over") => Palm::Over,
                        Some("beneath") => Palm::Beneath,
                        _ => Palm::Nearest,
                    },
                    slide: way.slide,
                    ..fixed
                },
                None => fixed,
            }
        });
        let mut stance = |row: Option<&StanceRow>, held: u32| {
            row.map(|s| Stance {
                at: Vec3::from(s.at),
                to: Vec3::from(s.to),
                edge: s.edge.map_or(Vec3::ZERO, Vec3::from),
                states: s
                    .states
                    .as_ref()
                    .map_or(held, |names| states(names, "", &mut unused)),
                two: s.two && second.is_some(),
                turn: s.turn,
            })
        };
        let view = stance(hold.view.as_ref(), 0);
        // (A prop's own carry and guard, where it has them, in the place of its hold's.)
        let carried = row.stance.as_ref().or(hold.stance.as_ref());
        let guarded = row.guard.as_ref().or(hold.guard.as_ref());
        let (stance, guard) = (stance(carried, CARRIED), stance(guarded, GUARDED));
        Some(Grip {
            left: hold.hand.as_deref() == Some("left"),
            turn: hold.turn + row.turn,
            roll: hold.roll + row.roll,
            palm: row.palm.map_or(0.0, |p| p.pair().0),
            drop: row.palm.map_or(0.0, |p| p.pair().1),
            // (What hangs from the arm by its straps has no haft to seat on the palm.)
            radius: match self.shape(prop) {
                Shape::Plate => 0.0,
                _ => row.radius,
            },
            second,
            stance,
            guard,
            view,
            kick: hold.kick.map_or(Kick::default(), |k| Kick {
                back: k.back,
                up: k.up,
                secs: k.secs,
            }),
            // (Measured from the built prop when the bundle is built.)
            outline: Default::default(),
            back: (row.back.or(hold.back)).map_or(Lay::SLUNG, BackRow::lay),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn committed() -> Grips {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
        Grips::load(&dir).expect("grips.toml")
    }

    /// LOOK.md 6.3: the table loads, every hold and every prop of `[holds]` has its row,
    /// and what is held in two hands has its second point.
    #[test]
    fn every_prop_of_a_hold_has_a_row() {
        let grips = committed();
        assert_eq!(grips.problems(), Vec::<String>::new());
        assert!(grips.of.len() >= 10, "the ten holds");
        let mut props = 0;
        for (hold, keys) in &grips.of {
            for key in keys {
                let grip = grips.grip(key).unwrap_or_else(|| panic!("{hold}: {key}"));
                assert!(
                    grip.radius > 0.0 || grips.shape(key) == Shape::Plate,
                    "{key}"
                );
                props += 1;
            }
        }
        assert!(props >= 25, "{props} props");
        for two in [
            "greataxe",
            "greatsword",
            "claymore",
            "warhammer",
            "scythe",
            "maul",
            "spear",
            "staff",
            "crossbow",
            "musket",
        ] {
            assert!(grips.grip(two).unwrap().second.is_some(), "{two}");
        }
        // The bow is the left hand's; the right draws its string, which no reach holds.
        assert!(grips.grip("bow").unwrap().left);
    }

    /// CONTENT.md 3.1: every built prop of a hold is in the props' convention and on its
    /// row: its haft along +X with the business end there, its flat across Z, and the
    /// palm's and the second hand's points on its mesh with the radius the row gives.
    #[test]
    fn every_built_prop_is_in_the_convention_and_on_its_row() {
        let grips = committed();
        let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/built/content/props");
        let mut looked = 0;
        for key in grips.of.values().flatten() {
            let bytes = std::fs::read(built.join(format!("{key}.gmm"))).expect(key);
            let model = gm_model::Model::decode(&bytes).expect(key);
            let grip = grips.grip(key).expect(key);
            let wrong = gm_model::grip::off_convention(key, &model, &grip, grips.shape(key));
            assert_eq!(wrong, Vec::<String>::new());
            looked += 1;
        }
        assert!(looked >= 25, "{looked} props");
        // A prop off the convention is told so: the sword laid along the edge's side.
        let bytes = std::fs::read(built.join("sword.gmm")).unwrap();
        let mut sword = gm_model::Model::decode(&bytes).unwrap();
        for v in &mut sword.vertices {
            v.pos = [v.pos[1], v.pos[0], v.pos[2], 0];
        }
        sword.scale = [sword.scale[1], sword.scale[0], sword.scale[2]];
        let grip = grips.grip("sword").unwrap();
        let wrong = gm_model::grip::off_convention("sword", &sword, &grip, Shape::Haft).join("\n");
        assert!(wrong.contains("its length is not along +X"), "{wrong}");
    }

    /// A weapon's own carry and guard stand in the place of its hold's, and are nobody
    /// else's: the scythe's blade turned over leaves the great axe as it was.
    #[test]
    fn a_prop_s_own_carry_is_in_the_place_of_its_hold_s() {
        let mut grips = committed();
        let (axe, scythe) = (
            grips.grip("greataxe").unwrap(),
            grips.grip("scythe").unwrap(),
        );
        assert_eq!(axe.stance, scythe.stance, "the hold's, both");
        let held = grips.holds["hafted"].stance.clone().expect("a carry");
        let own = StanceRow {
            edge: Some([0.0, -0.6, -0.8]),
            ..held
        };
        grips.props.get_mut("scythe").unwrap().stance = Some(own);
        assert_eq!(grips.problems(), Vec::<String>::new());
        let turned = grips.grip("scythe").unwrap();
        assert_eq!(turned.stance.unwrap().edge, Vec3::new(0.0, -0.6, -0.8));
        assert_eq!(turned.stance.unwrap().states, scythe.stance.unwrap().states);
        assert_eq!(turned.guard, scythe.guard, "its guard is the hold's still");
        assert_eq!(grips.grip("greataxe").unwrap(), axe, "and the axe's is");
        // Its numbers are held to what a hold's are.
        grips
            .props
            .get_mut("scythe")
            .unwrap()
            .stance
            .as_mut()
            .unwrap()
            .at = [3.0, 0.0, 0.0];
        let problems = grips.problems().join("\n");
        assert!(problems.contains("prop scythe: a stance's"), "{problems}");
        // And it is in the place of one: a hold that has no guard gives its props none.
        let mut grips = committed();
        let unguarded = grips.holds.iter().find(|(_, h)| h.guard.is_none());
        let (hold, _) = unguarded.expect("a hold without a guard");
        let prop = grips.of[hold].first().expect("a prop of it").clone();
        grips.props.get_mut(&prop).unwrap().guard = Some(held_of(&grips));
        let problems = grips.problems().join("\n");
        let said = format!("prop {prop}: a `guard` of its own is in the place of its hold's");
        assert!(problems.contains(&said), "{problems}");
    }

    fn held_of(grips: &Grips) -> StanceRow {
        grips.holds["hafted"].guard.clone().expect("a guard")
    }

    #[test]
    fn a_table_with_a_prop_without_a_row_is_refused() {
        let mut grips = committed();
        grips.props.remove("sword");
        grips.holds.remove("spear");
        let problems = grips.problems().join("\n");
        assert!(
            problems.contains("the prop `sword` (a blade) has no row"),
            "{problems}"
        );
        assert!(
            problems.contains("the hold `spear` has no row"),
            "{problems}"
        );
        assert!(grips.grip("sword").is_none());
    }

    /// A path of one key is a pose (LOOK.md 6.9): it is come to at its time and held to the
    /// moment 2; and none at all is refused.
    #[test]
    fn a_path_of_one_key_is_a_pose_that_is_held() {
        let mut grips = committed();
        let mut row = grips.blows["thrust"].clone();
        row.keys.truncate(1);
        row.keys[0].t = 1.0;
        grips.blows.insert("held".into(), row.clone());
        assert_eq!(grips.problems(), Vec::<String>::new());
        let path = |grips: &Grips| {
            let paths = grips.paths().into_iter();
            paths.into_iter().find(|(n, _)| n == "held").expect("it").1
        };
        let held = path(&grips);
        let times: Vec<f32> = held.keys.iter().map(|k| k.t).collect();
        assert_eq!(times, [1.0, HELD_TO]);
        assert_eq!(held.keys[0].at, held.keys[1].at);
        row.keys[0].t = 2.5;
        grips.blows.insert("held".into(), row.clone());
        assert_eq!(path(&grips).keys.len(), 1);
        row.keys.clear();
        grips.blows.insert("held".into(), row);
        assert!(grips.problems()[0].contains("a path is 1 to 32 keys"));
    }
}
