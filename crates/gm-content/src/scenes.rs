//! The scene table (docs/SCENES.md 3): `assets/content/scenes.toml`, a `[[scene]]` a row,
//! compiled into `ContentPack::scenes`. What a row may be is `gm_core::scene::faults`;
//! what its beats may name of other tables (a clip, a cue, a sentence, a model, a
//! fixture's state) is `gm-tools scenes check`.

use std::collections::BTreeMap;

use gm_core::scene::{
    About, Beat, BeatKind, CastRule, Ease, Face, Fx, FxKind, Ink, Mark, MarkSet, Others, Place,
    Role, SceneDef, Shot, Spot, Squads, Stage, Thing, WordStyle,
};
use gm_core::sim::anim;
use serde::Deserialize;

use crate::ContentError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenesFile {
    #[serde(default)]
    scene: Vec<SceneRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneRow {
    key: String,
    about: String,
    cast: Option<String>,
    squads: Option<String>,
    stage: Option<String>,
    others: Option<String>,
    within: Option<f32>,
    anchor_after: Option<f32>,
    lasts: f32,
    lead: Option<f32>,
    opens: Option<f32>,
    closes: Option<f32>,
    calm: Option<f32>,
    leave_from: Option<f32>,
    bars: Option<bool>,
    bars_secs: Option<f32>,
    again: Option<String>,
    #[serde(default)]
    marks: Vec<MarkRow>,
    squad: Option<Vec<[f32; 2]>>,
    #[serde(default)]
    set: BTreeMap<String, SetRow>,
    #[serde(default)]
    points: BTreeMap<String, [f32; 3]>,
    #[serde(default)]
    beat: Vec<BeatRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetRow {
    marks: Vec<MarkRow>,
    squad: Option<Vec<[f32; 2]>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkRow {
    at: [f32; 2],
    face: Option<FaceRow>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum FaceRow {
    Named(String),
    Degrees(f32),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SizeRow {
    One(f32),
    Two([f32; 2]),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum InkRow {
    Named(String),
    Rgb([f32; 3]),
}

/// A beat as it is written: `at`, one key that says its kind, and that kind's fields.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct BeatRow {
    at: f32,
    // The kinds.
    pose: Option<String>,
    face: Option<String>,
    state: Option<String>,
    gift: Option<bool>,
    shot: Option<Vec<[f32; 2]>>,
    thing: Option<String>,
    fx: Option<String>,
    cue: Option<String>,
    words: Option<String>,
    dark: Option<f32>,
    // Their fields.
    stance: Option<String>,
    clip: Option<String>,
    #[serde(rename = "for")]
    lasts: Option<f32>,
    to: Option<String>,
    from: Option<String>,
    secs: Option<f32>,
    ease: Option<String>,
    look: Option<String>,
    see: Option<Vec<String>>,
    behind: Option<String>,
    back: Option<f32>,
    off: Option<f32>,
    draw: Option<f32>,
    zoom: Option<[f32; 2]>,
    own_eyes: Option<bool>,
    arc: Option<f32>,
    up: Option<SizeRow>,
    spin: Option<f32>,
    roll: Option<f32>,
    size: Option<SizeRow>,
    then: Option<String>,
    at_point: Option<String>,
    ink: Option<InkRow>,
    rise: Option<f32>,
    fall: Option<f32>,
    count: Option<u8>,
    each: Option<f32>,
    style: Option<String>,
    high: Option<f32>,
}

fn bad<T>(what: String) -> Result<T, ContentError> {
    Err(ContentError::Invalid(format!("scenes.toml: {what}")))
}

fn role(name: &str) -> Result<Role, ContentError> {
    Ok(match name {
        "opener" => Role::Opener,
        "others" => Role::Others,
        "squads" => Role::Squads,
        "all" => Role::All,
        "anchor" => Role::Anchor,
        other => return bad(format!("an unknown role {other:?}")),
    })
}

/// The stances a scene may name, by the names of `gm_core::sim::anim`.
pub const STANCES: [(&str, u8); 7] = [
    ("idle", anim::IDLE),
    ("use", anim::USE),
    ("kneel", anim::KNEEL),
    ("sit", anim::SIT),
    ("command", anim::COMMAND),
    ("cast", anim::CAST),
    ("guard", anim::GUARD),
];

fn stance(name: &str) -> Result<u8, ContentError> {
    match STANCES.iter().find(|(n, _)| *n == name) {
        Some((_, s)) => Ok(*s),
        None => bad(format!("an unknown stance {name:?}")),
    }
}

/// One end of a place from its words, `None` when they are no spot.
fn spot(words: &[&str], points: &[(String, [f32; 3])]) -> Option<Spot> {
    match words {
        ["anchor"] => Some(Spot::Anchor),
        ["anchor", name] => Some(Spot::Of((*name).to_string())),
        ["body", who] => role(who).ok().map(Spot::Body),
        ["hands", who] => role(who).ok().map(Spot::Hands),
        ["head", who] => role(who).ok().map(Spot::Head),
        [name] => points
            .iter()
            .position(|(n, _)| n == name)
            .map(|n| Spot::Named(n as u8)),
        _ => None,
    }
}

/// A place: `anchor`, `anchor:NAME`, `body:ROLE`, `hands:ROLE`, `head:ROLE`, a point of the
/// row's own, or `mid:A:B:SHARE`.
fn place(text: &str, points: &[(String, [f32; 3])]) -> Result<Place, ContentError> {
    let words: Vec<&str> = text.split(':').collect();
    if words.first() != Some(&"mid") {
        return match spot(&words, points) {
            Some(a) => Ok(Place::at(a)),
            None => bad(format!("{text:?} is no place")),
        };
    }
    let (Some(share), true) = (
        words.last().and_then(|s| s.parse::<f32>().ok()),
        words.len() >= 4,
    ) else {
        return bad(format!("{text:?}: a `mid` is mid:A:B:SHARE"));
    };
    let ends = &words[1..words.len() - 1];
    let ways: Vec<Place> = (1..ends.len())
        .filter_map(|k| {
            Some(Place {
                a: spot(&ends[..k], points)?,
                b: spot(&ends[k..], points)?,
                share,
            })
        })
        .collect();
    match ways.as_slice() {
        [one] => Ok(one.clone()),
        [] => bad(format!("{text:?}: its two ends are no places")),
        _ => bad(format!("{text:?} can be read two ways")),
    }
}

fn mark(row: &MarkRow) -> Result<Mark, ContentError> {
    let face = match &row.face {
        None => Face::Anchor,
        Some(FaceRow::Degrees(d)) => Face::Degrees(*d),
        Some(FaceRow::Named(n)) if n == "anchor" => Face::Anchor,
        Some(FaceRow::Named(n)) if n == "on" => Face::On,
        Some(FaceRow::Named(n)) => return bad(format!("a mark faces {n:?}")),
    };
    Ok(Mark { at: row.at, face })
}

fn mark_set(
    name: &str,
    marks: &[MarkRow],
    squad: Option<&Vec<[f32; 2]>>,
) -> Result<MarkSet, ContentError> {
    Ok(MarkSet {
        name: name.to_string(),
        marks: marks.iter().map(mark).collect::<Result<_, _>>()?,
        squad: squad.cloned().unwrap_or_default(),
    })
}

/// The fields a kind may carry beside `at` and its own key.
fn fields(kind: &str) -> &'static [&'static str] {
    match kind {
        "pose" => &["stance", "clip", "for"],
        "face" => &["to"],
        "state" => &["secs", "ease"],
        "shot" => &[
            "look", "see", "behind", "back", "off", "draw", "zoom", "secs", "own_eyes",
        ],
        "thing" => &[
            "from", "to", "secs", "arc", "up", "spin", "roll", "size", "then",
        ],
        "fx" => &[
            "at_point", "from", "to", "ink", "size", "secs", "rise", "fall", "count", "each",
        ],
        "cue" => &["from"],
        "words" => &["style", "secs", "high"],
        _ => &[],
    }
}

impl BeatRow {
    /// The kinds and the fields that are written, by name.
    fn written(&self) -> (Vec<&'static str>, Vec<&'static str>) {
        let kinds = [
            ("pose", self.pose.is_some()),
            ("face", self.face.is_some()),
            ("state", self.state.is_some()),
            ("gift", self.gift.is_some()),
            ("shot", self.shot.is_some()),
            ("thing", self.thing.is_some()),
            ("fx", self.fx.is_some()),
            ("cue", self.cue.is_some()),
            ("words", self.words.is_some()),
            ("dark", self.dark.is_some()),
        ];
        let fields = [
            ("stance", self.stance.is_some()),
            ("clip", self.clip.is_some()),
            ("for", self.lasts.is_some()),
            ("to", self.to.is_some()),
            ("from", self.from.is_some()),
            ("secs", self.secs.is_some()),
            ("ease", self.ease.is_some()),
            ("look", self.look.is_some()),
            ("see", self.see.is_some()),
            ("behind", self.behind.is_some()),
            ("back", self.back.is_some()),
            ("off", self.off.is_some()),
            ("draw", self.draw.is_some()),
            ("zoom", self.zoom.is_some()),
            ("own_eyes", self.own_eyes.is_some()),
            ("arc", self.arc.is_some()),
            ("up", self.up.is_some()),
            ("spin", self.spin.is_some()),
            ("roll", self.roll.is_some()),
            ("size", self.size.is_some()),
            ("then", self.then.is_some()),
            ("at_point", self.at_point.is_some()),
            ("ink", self.ink.is_some()),
            ("rise", self.rise.is_some()),
            ("fall", self.fall.is_some()),
            ("count", self.count.is_some()),
            ("each", self.each.is_some()),
            ("style", self.style.is_some()),
            ("high", self.high.is_some()),
        ];
        let named = |list: &[(&'static str, bool)]| -> Vec<&'static str> {
            list.iter().filter(|(_, on)| *on).map(|(n, _)| *n).collect()
        };
        (named(&kinds), named(&fields))
    }

    fn place(
        &self,
        text: Option<&String>,
        points: &[(String, [f32; 3])],
    ) -> Result<Place, ContentError> {
        match text {
            Some(text) => place(text, points),
            None => Ok(Place::default()),
        }
    }

    fn shot(&self, points: &[(String, [f32; 3])]) -> Result<Shot, ContentError> {
        Ok(Shot {
            stands: self.shot.clone().unwrap_or_default(),
            look: self.place(self.look.as_ref(), points)?,
            see: self
                .see
                .iter()
                .flatten()
                .map(|text| place(text, points))
                .collect::<Result<_, _>>()?,
            behind: self.behind.as_deref().map_or(Ok(Role::Opener), role)?,
            back: self.back.unwrap_or(0.0),
            off: self.off.unwrap_or(0.0),
            draw: self.draw.unwrap_or(1.0),
            zoom: self.zoom.unwrap_or([1.0, 1.0]),
            secs: self.secs.unwrap_or(0.0),
            own_eyes: self.own_eyes.unwrap_or(false),
        })
    }

    fn thing(&self, points: &[(String, [f32; 3])]) -> Result<Thing, ContentError> {
        let model = self.thing.clone().unwrap_or_default();
        let size = match self.size {
            None => [1.0, 1.0],
            Some(SizeRow::One(s)) => [s, s],
            Some(SizeRow::Two(s)) => s,
        };
        let stays = match self.then.as_deref() {
            None | Some("gone") => false,
            Some("stays") => true,
            Some(other) => return bad(format!("a thing is then `gone` or `stays`, not {other:?}")),
        };
        Ok(Thing {
            model: if model == "given" {
                String::new()
            } else {
                model
            },
            from: self.place(self.from.as_ref(), points)?,
            to: self.place(self.to.as_ref(), points)?,
            secs: self.secs.unwrap_or(0.0),
            arc: self.arc.unwrap_or(0.0),
            up: match self.up {
                None => [0.0, 0.0],
                Some(SizeRow::One(up)) => [up, up],
                Some(SizeRow::Two(up)) => up,
            },
            spin: self.spin.unwrap_or(0.0),
            roll: self.roll.unwrap_or(0.0),
            size,
            stays,
        })
    }

    fn fx(&self, points: &[(String, [f32; 3])]) -> Result<Fx, ContentError> {
        let kind = match self.fx.as_deref() {
            Some("glow") => FxKind::Glow,
            Some("sparks") => FxKind::Sparks,
            Some("fires") => FxKind::Fires,
            Some("flash") => FxKind::Flash,
            other => return bad(format!("an unknown fx {other:?}")),
        };
        let ink = match &self.ink {
            None => Ink::Gold,
            Some(InkRow::Rgb(c)) => Ink::Rgb(*c),
            Some(InkRow::Named(n)) => match n.as_str() {
                "element" => Ink::Element,
                "gold" => Ink::Gold,
                "pale" => Ink::Pale,
                "given" => Ink::Given,
                other => return bad(format!("an unknown ink {other:?}")),
            },
        };
        let size = match self.size {
            None => 0.0,
            Some(SizeRow::One(s)) => s,
            Some(SizeRow::Two(_)) => return bad("an fx has one `size`".into()),
        };
        // Where it stands, or where it comes from: one field each, never both.
        let at = match (kind, &self.at_point, &self.from) {
            (FxKind::Sparks, None, from) => self.place(from.as_ref(), points)?,
            (FxKind::Sparks, Some(_), _) => {
                return bad("sparks go `from` a place `to` a place".into());
            }
            (_, at, None) => self.place(at.as_ref(), points)?,
            (_, _, Some(_)) => return bad("only sparks have a `from`".into()),
        };
        Ok(Fx {
            kind,
            at,
            to: self.place(self.to.as_ref(), points)?,
            ink,
            size,
            secs: self.secs.unwrap_or(0.0),
            rise: self.rise.unwrap_or(0.15),
            fall: self.fall.unwrap_or(0.15),
            count: self.count.unwrap_or(0),
            each: self.each.unwrap_or(0.0),
        })
    }

    fn kind(&self, kind: &str, points: &[(String, [f32; 3])]) -> Result<BeatKind, ContentError> {
        Ok(match kind {
            "pose" => BeatKind::Pose {
                who: role(self.pose.as_deref().unwrap_or_default())?,
                stance: stance(self.stance.as_deref().unwrap_or_default())?,
                clip: self.clip.clone().unwrap_or_default(),
                secs: self.lasts.unwrap_or(0.0),
            },
            "face" => {
                let on = self.to.as_deref() == Some("on");
                BeatKind::Face {
                    who: role(self.face.as_deref().unwrap_or_default())?,
                    to: self.place(self.to.as_ref().filter(|_| !on), points)?,
                    on,
                }
            }
            "state" => BeatKind::State {
                state: self.state.clone().unwrap_or_default(),
                secs: self.secs.unwrap_or(0.0),
                ease: match self.ease.as_deref() {
                    Some("linear") => Ease::Linear,
                    None | Some("smooth") => Ease::Smooth,
                    Some("out") => Ease::Out,
                    Some("back") => Ease::Back,
                    Some(other) => return bad(format!("an unknown ease {other:?}")),
                },
            },
            "gift" if self.gift == Some(true) => BeatKind::Gift,
            "gift" => return bad("a gift is `gift = true`".into()),
            "shot" => BeatKind::Shot(self.shot(points)?),
            "thing" => BeatKind::Thing(self.thing(points)?),
            "fx" => BeatKind::Fx(self.fx(points)?),
            "cue" => BeatKind::Cue {
                cue: self.cue.clone().unwrap_or_default(),
                from: self.place(self.from.as_ref(), points)?,
            },
            "words" => BeatKind::Words {
                key: self.words.clone().unwrap_or_default(),
                style: match self.style.as_deref() {
                    Some("name") => WordStyle::Name,
                    None | Some("line") => WordStyle::Line,
                    Some("says") => WordStyle::Says,
                    Some(other) => return bad(format!("an unknown style {other:?}")),
                },
                secs: self.secs.unwrap_or(0.0),
                high: self.high.unwrap_or(gm_core::scene::WORDS_HIGH),
            },
            "dark" => BeatKind::Dark {
                secs: self.dark.unwrap_or(0.0),
            },
            other => return bad(format!("an unknown kind {other:?}")),
        })
    }

    fn compile(&self, points: &[(String, [f32; 3])]) -> Result<Beat, ContentError> {
        let (kinds, written) = self.written();
        let [kind] = kinds.as_slice() else {
            return bad(format!(
                "a beat at {} has {} kinds ({}); it has exactly one",
                self.at,
                kinds.len(),
                kinds.join(", ")
            ));
        };
        if let Some(stray) = written.iter().find(|f| !fields(kind).contains(f)) {
            return bad(format!("a `{kind}` at {} has no field `{stray}`", self.at));
        }
        Ok(Beat {
            at: self.at,
            kind: self.kind(kind, points)?,
        })
    }
}

fn compile(row: &SceneRow, keys: &[&str]) -> Result<SceneDef, ContentError> {
    let d = SceneDef::default();
    let about = match row.about.as_str() {
        "fixture" => About::Fixture,
        "post" => About::Post,
        "body" => About::Body,
        "point" => About::Point,
        other => return bad(format!("scene {}: about {other:?}", row.key)),
    };
    let cast = match row.cast.as_deref() {
        None | Some("party") => CastRule::Party,
        Some("alone") => CastRule::Alone,
        Some(other) => return bad(format!("scene {}: cast {other:?}", row.key)),
    };
    let squads = match row.squads.as_deref() {
        None | Some("seated") => Squads::Seated,
        Some("stay") => Squads::Stay,
        Some(other) => return bad(format!("scene {}: squads {other:?}", row.key)),
    };
    let stage = match row.stage.as_deref() {
        None | Some("marks") => Stage::Marks,
        Some("none") => Stage::None,
        Some(other) => return bad(format!("scene {}: stage {other:?}", row.key)),
    };
    let others = match row.others.as_deref() {
        None | Some("hidden") => Others::Hidden,
        Some("shown") => Others::Shown,
        Some(other) => return bad(format!("scene {}: others {other:?}", row.key)),
    };
    // A scene that seats no companion needs no places for them.
    let squads = match (stage, squads) {
        (Stage::None, _) => Squads::Stay,
        (_, squads) => squads,
    };
    let again = match &row.again {
        None => None,
        Some(key) => match keys.iter().position(|k| k == key) {
            Some(n) => Some(n as u16),
            None => return bad(format!("scene {}: `again` names no row ({key:?})", row.key)),
        },
    };
    let points: Vec<(String, [f32; 3])> = row.points.iter().map(|(k, v)| (k.clone(), *v)).collect();
    let mut sets = vec![mark_set("", &row.marks, row.squad.as_ref())?];
    for (name, set) in &row.set {
        sets.push(mark_set(name, &set.marks, set.squad.as_ref())?);
    }
    let mut beats = Vec::new();
    for b in &row.beat {
        beats.push(b.compile(&points).map_err(|e| match e {
            ContentError::Invalid(why) => {
                ContentError::Invalid(format!("{why} (scene {})", row.key))
            }
            other => other,
        })?);
    }
    // In the order of their times; beats of one time stay in the order they are written.
    beats.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(SceneDef {
        key: row.key.clone(),
        about,
        cast,
        squads,
        stage,
        others,
        within: row.within.unwrap_or(d.within),
        anchor_after: row.anchor_after.unwrap_or(d.anchor_after),
        lasts: row.lasts,
        lead: row.lead.unwrap_or(d.lead),
        opens: row.opens.unwrap_or(d.opens),
        closes: row.closes.unwrap_or(d.closes),
        calm: row.calm.unwrap_or(d.calm),
        leave_from: row.leave_from.unwrap_or(d.leave_from),
        bars: row.bars.unwrap_or(d.bars),
        bars_secs: row.bars_secs.unwrap_or(d.bars_secs),
        again,
        sets,
        points,
        beats,
    })
}

/// The rows of a `scenes.toml`, sound by `gm_core::scene::faults`. An empty text is no
/// rows.
pub fn load(text: &str) -> Result<Vec<SceneDef>, ContentError> {
    let file: ScenesFile = toml::from_str(text).map_err(|e| ContentError::Toml {
        path: "scenes.toml".into(),
        source: e,
    })?;
    let keys: Vec<&str> = file.scene.iter().map(|s| s.key.as_str()).collect();
    let rows = file
        .scene
        .iter()
        .map(|row| compile(row, &keys))
        .collect::<Result<Vec<_>, _>>()?;
    match gm_core::scene::faults(&rows).first() {
        Some(fault) => bad(fault.clone()),
        None => Ok(rows),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::scene::Part;

    /// A row with one of every kind of beat, as docs/SCENES.md 3.3 writes them.
    pub(crate) const ROW: &str = r#"
[[scene]]
key = "chest"
about = "fixture"
lasts = 4.4
again = "chest_again"
marks = [
  { at = [56, 0] },
  { at = [56, -40], face = "anchor" }, { at = [56, 40], face = "on" },
  { at = [56, -80], face = 180 }, { at = [56, 80] },
  { at = [96, -100] },
]
squad = [[-40, 0], [-80, 0], [-120, 0]]
points = { above = [0, 0, 46] }

[scene.set.narrow]
marks = [
  { at = [56, 0], face = 180 }, { at = [56, -36], face = 180 }, { at = [56, 36], face = 180 },
  { at = [56, -72], face = 180 }, { at = [56, 72], face = 180 },
]
squad = [[-36, 0], [-72, 0], [-108, 0]]

[[scene.beat]]
at = 0.0
shot = [[150, 58], [-150, 58]]
look = "mid:body:opener:anchor:0.5"
off = 150
draw = 0.78
zoom = [1.10, 1.25]
secs = 4.4
[[scene.beat]]
at = 0.0
pose = "opener"
stance = "use"
for = 3.9
[[scene.beat]]
at = 0.2
face = "others"
to = "anchor:keyhole"
[[scene.beat]]
at = 0.5
cue = "click"
from = "anchor:keyhole"
[[scene.beat]]
at = 0.6
state = "open"
secs = 0.9
ease = "back"
[[scene.beat]]
at = 0.7
fx = "glow"
at_point = "anchor:inside"
ink = "gold"
size = 10
secs = 2.4
[[scene.beat]]
at = 1.3
thing = "given"
from = "anchor:inside"
to = "above"
secs = 0.8
spin = 180
size = [0.6, 1.6]
then = "stays"
[[scene.beat]]
at = 2.1
fx = "sparks"
from = "above"
to = "hands:opener"
ink = [1.0, 0.9, 0.5]
size = 3
count = 10
each = 0.5
secs = 0.7
[[scene.beat]]
at = 2.0
dark = 0.3
[[scene.beat]]
at = 2.8
gift = true
[[scene.beat]]
at = 2.8
words = "scene.chest.key"
style = "name"
secs = 1.4

[[scene]]
key = "chest_again"
about = "fixture"
squads = "stay"
lasts = 2.4
marks = [{ at = [56, 0] }, { at = [56, -40] }, { at = [56, 40] }, { at = [56, -80] }, { at = [56, 80] }]
"#;

    #[test]
    fn a_row_with_every_kind_of_beat_is_read() {
        let rows = load(ROW).unwrap();
        let chest = &rows[0];
        assert_eq!((chest.key.as_str(), chest.again), ("chest", Some(1)));
        assert_eq!(chest.sets.len(), 2);
        assert_eq!(chest.set("narrow").0, 1);
        assert_eq!(chest.set("no such set").0, 0, "the row's own");
        assert_eq!(chest.sets[0].marks[3].face, Face::Degrees(180.0));
        // In the order of their times.
        let at: Vec<f32> = chest.beats.iter().map(|b| b.at).collect();
        assert!(at.windows(2).all(|w| w[0] <= w[1]), "{at:?}");
        assert_eq!(chest.beats.iter().filter(|b| b.zones()).count(), 4);
        let look = chest.beats.iter().find_map(|b| match &b.kind {
            BeatKind::Shot(s) => Some(s.look.clone()),
            _ => None,
        });
        assert_eq!(
            look,
            Some(Place {
                a: Spot::Body(Role::Opener),
                b: Spot::Anchor,
                share: 0.5
            })
        );
        // He works the lock until 3.9 s and stands again; the others stand throughout.
        assert_eq!(chest.stance(Part::Opener, 1.0), anim::USE);
        assert_eq!(chest.stance(Part::Opener, 4.0), anim::IDLE);
        assert_eq!(chest.stance(Part::Player, 1.0), anim::IDLE);
        assert_eq!(rows[1].squads, Squads::Stay);
        assert!(load("").unwrap().is_empty());
    }

    /// One bad row for every refusal of docs/SCENES.md 3.6 that needs no other table.
    #[test]
    fn what_a_row_may_not_be() {
        let with = |from: &str, to: &str| {
            assert!(ROW.contains(from), "the row has no {from:?}");
            load(&ROW.replacen(from, to, 1))
                .map(|_| ())
                .map_err(|e| e.to_string())
        };
        let refused = |from: &str, to: &str, why: &str| {
            let said = with(from, to).expect_err(to);
            assert!(
                said.contains(why),
                "{to:?} was refused with {said:?}, not {why:?}"
            );
        };
        refused("lasts = 4.4", "lasts = 13.0", "`lasts` is 13");
        refused("key = \"chest\"", "key = \"Chest!\"", "not plain");
        refused(
            "again = \"chest_again\"",
            "again = \"nobody\"",
            "names no row",
        );
        refused(
            ", { at = [56, 80] },\n  { at = [96, -100] },",
            ",",
            "marks: 4",
        );
        refused(
            "{ at = [56, -40], face = \"anchor\" }",
            "{ at = [56, -20] }",
            "stand in each other",
        );
        refused(
            "squad = [[-40, 0], [-80, 0], [-120, 0]]",
            "squad = [[-40, 0], [-80, 0], [-120, 0], [-160, 0]]",
            "at most 3",
        );
        refused(
            "squad = [[-40, 0], [-80, 0], [-120, 0]]",
            "squad = [[-20, 0]]",
            "stand in each other",
        );
        refused(
            "pose = \"opener\"",
            "pose = \"opener\"\ncue = \"click\"",
            "exactly one",
        );
        refused("stance = \"use\"", "stance = \"dance\"", "unknown stance");
        refused("for = 3.9", "for = 9.0", "past the end");
        refused("at = 2.8\nwords", "at = 4.3\nwords", "past the end");
        refused(
            "ease = \"back\"",
            "ease = \"back\"\nspin = 3",
            "no field `spin`",
        );
        refused("to = \"anchor:keyhole\"", "to = \"nowhere\"", "is no place");
        refused(
            "from = \"anchor:inside\"\nto = \"above\"",
            "from = \"body:anchor\"\nto = \"above\"",
            "only of a scene about a body",
        );
        refused("dark = 0.3", "dark = 0.1", "under 0.2");
        refused(
            "at = 2.8\ngift = true",
            "at = 2.8\ngift = true\n[[scene.beat]]\nat = 3.0\ngift = true",
            "2 gifts",
        );
        let late = ROW
            .replacen("at = 0.0\nshot", "at = 0.5\nshot", 1)
            .replacen("secs = 4.4", "secs = 3.0", 1);
        assert!(
            load(&late)
                .unwrap_err()
                .to_string()
                .contains("first shot is not at 0")
        );
        let post = ROW.replace("about = \"fixture\"", "about = \"post\"");
        assert!(
            load(&post)
                .unwrap_err()
                .to_string()
                .contains("not about a fixture")
        );
        refused("fx = \"glow\"", "fx = \"smoke\"", "unknown fx");
        refused(
            "words = \"scene.chest.key\"",
            "words = \"scene.chest.key\"\nwalk = 1",
            "walk",
        );
        // And a scene that stages nobody poses nobody and names no body of its cast.
        refused(
            "about = \"fixture\"\nlasts = 4.4",
            "about = \"fixture\"\nstage = \"none\"\nlasts = 4.4",
            "stages nobody",
        );
    }
}

#[cfg(test)]
mod shipped {
    use super::*;

    /// The game's own rows (`assets/content/scenes.toml`) are sound, name cues that exist
    /// and stances a scene may name, and say only what the starter hands them: a zone
    /// that could not read them would not start.
    #[test]
    fn the_game_s_rows_are_sound() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/content/scenes.toml"
        );
        let rows = load(&std::fs::read_to_string(path).unwrap()).unwrap();
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "chest",
                "chest_again",
                "chest_warden",
                "door",
                "door_again",
                "rite"
            ]
        );
        for row in &rows {
            for beat in &row.beats {
                match &beat.kind {
                    BeatKind::Cue { cue, .. } => {
                        assert!(
                            gm_model::sound::Cue::named(cue).is_some(),
                            "{}: cue {cue}",
                            row.key
                        );
                    }
                    BeatKind::Words { key, .. } => {
                        assert!(
                            ["{0}", "{1}", "{2}"].contains(&key.as_str()),
                            "{}: {key}",
                            row.key
                        );
                    }
                    _ => {}
                }
            }
            // Every set seats five players; the first row's own sixteen, the door's fifteen.
            assert!(row.sets.iter().all(|s| s.marks.len() >= 5), "{}", row.key);
        }
        assert_eq!(rows[0].again, Some(1));
        assert_eq!(
            rows[2].again, None,
            "the Warden's chest is whole every raid"
        );
        assert_eq!((rows[5].about, rows[5].within), (About::Post, 256.0));
        assert_eq!(
            rows[5].stance(gm_core::scene::Part::Opener, 1.0),
            anim::KNEEL
        );
        assert_eq!(
            rows[5].stance(gm_core::scene::Part::Player, 1.0),
            anim::IDLE
        );
    }
}
