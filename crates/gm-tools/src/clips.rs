//! The clips of the shared animation set (MODELS.md 9.1), as `gm-tools content` builds
//! them: `anims.toml` read and checked, each clip's source file
//! (`anims/<key>.gmk`, written by `scripts/art/clips.py`) given its key, loop and marks, the
//! play table and the holds resolved, and the whole packed as the bundle's `clips.gmk`.
//! Also how far each ability's own times stretch the clip it would play: a wind-up played
//! at a third of its speed, or at three times it, reads wrong, and the report says where.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use gm_content::looks::Looks;
use gm_core::build::ContentPack;
use gm_core::sim::anim;
use gm_model::anim::Act;
use gm_model::clips::{self, Clip, ClipSet, Play, hold};
use serde::Deserialize;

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

/// A part of a clip played slower than this share of its own speed, or faster than
/// `STRETCH_MOST` times it, is reported.
pub const STRETCH_LEAST: f32 = 1.0 / 3.0;
pub const STRETCH_MOST: f32 = 3.0;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnimsToml {
    #[serde(default)]
    clip: Vec<ClipToml>,
    #[serde(default)]
    play: Vec<PlayToml>,
    #[serde(default)]
    holds: BTreeMap<String, Vec<String>>,
}

/// A `[[clip]]` row. `source`, `cut`, `mirror`, `turn`, `point`, `pose`, `through`,
/// `left_hand` and `flip` are the
/// pipeline's (`scripts/art/clips.py`): where the motion is taken from and what is
/// changed in it; the build reads the file the pipeline wrote.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipToml {
    key: String,
    #[allow(dead_code)]
    source: toml::Value,
    #[allow(dead_code)]
    cut: Option<toml::Value>,
    #[allow(dead_code)]
    mirror: Option<bool>,
    #[allow(dead_code)]
    turn: Option<toml::Value>,
    #[allow(dead_code)]
    point: Option<toml::Value>,
    #[allow(dead_code)]
    pose: Option<toml::Value>,
    #[allow(dead_code)]
    through: Option<toml::Value>,
    #[allow(dead_code)]
    left_hand: Option<toml::Value>,
    #[allow(dead_code)]
    flip: Option<bool>,
    #[serde(default, rename = "loop")]
    looped: bool,
    strike: Option<f32>,
    rest: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayToml {
    state: String,
    #[serde(default = "any")]
    hold: String,
    clip: String,
    #[serde(default)]
    speed: u16,
    /// The clip whose hips and legs stand under this row's clip.
    legs: Option<String>,
    /// The ability whose own row this is.
    ability: Option<String>,
    /// The look whose own row this is (an official look's key, CONTENT.md 3.2).
    model: Option<String>,
    /// Laid over the stance's procedural pose.
    #[serde(default)]
    over: bool,
    /// On an idle row: the arms keep this clip's hold on the move.
    #[serde(default)]
    carry: bool,
    /// The second hand is on the haft through the row's clip, the hands apart as carried:
    /// "hold" (its palm as the hold's `second` lays it), "over" or "under".
    two: Option<String>,
    /// The path the weapon takes while the row plays: a `[blow.NAME]` of grips.toml.
    path: Option<String>,
    /// On a blow's row: the whole body turns once over the active part (`play::SPIN`).
    #[serde(default)]
    spin: bool,
}

fn any() -> String {
    "any".to_string()
}

pub fn state_name(state: u8) -> &'static str {
    STATES
        .iter()
        .find(|(_, s)| *s == state)
        .map_or("?", |(n, _)| n)
}

/// The set, and the names of its holds (a hold's id is its place in them, from 1).
pub struct Built {
    pub set: ClipSet,
    pub holds: Vec<String>,
    /// The names of the set's paths, in its `blows`' order.
    pub paths: Vec<String>,
}

impl Built {
    /// Each prop's outline measured from its built model (LOOK.md 6.8): what a held thing
    /// keeps out of its holder by. A row of grips.toml does not write it.
    pub fn outline(&mut self, props: &std::collections::BTreeMap<String, gm_model::Model>) {
        for ((key, _), grip) in self.set.holds.iter().zip(&mut self.set.grips) {
            if let Some(model) = props.get(key) {
                grip.outline = gm_model::blow::Outline::of_model(model);
            }
        }
    }
}

impl Built {
    pub fn hold_name(&self, h: u8) -> &str {
        match h {
            hold::ANY => "any",
            hold::EMPTY => "empty",
            hold::OTHER => "other",
            h => self.holds.get(h as usize - 1).map_or("?", String::as_str),
        }
    }

    /// A hold by the name a row gives it.
    fn hold(&self, name: &str) -> Option<u8> {
        match name {
            "any" => Some(hold::ANY),
            "empty" => Some(hold::EMPTY),
            "other" => Some(hold::OTHER),
            name => self
                .holds
                .iter()
                .position(|h| h == name)
                .map(|i| i as u8 + 1),
        }
    }
}

/// A mark in seconds as a frame of the clip.
fn mark(clip: &Clip, seconds: Option<f32>, what: &str, problems: &mut Vec<String>) -> u16 {
    let Some(s) = seconds else {
        return clips::NO_MARK;
    };
    let frame = (s * clip.fps as f32).round();
    if !(0.0..clip.frames() as f32).contains(&frame) {
        problems.push(format!(
            "clip {}: `{what}` at {s} s is outside its {:.2} s",
            clip.key,
            clip.seconds()
        ));
        return clips::NO_MARK;
    }
    frame as u16
}

fn clips_of(dir: &Path, table: &AnimsToml, problems: &mut Vec<String>) -> Result<Vec<Clip>> {
    let mut clips: Vec<Clip> = Vec::new();
    for row in &table.clip {
        if !gm_content::looks::valid_key(&row.key) || row.key.contains('/') {
            problems.push(format!("clip `{}`: not a key", row.key));
            continue;
        }
        if clips.iter().any(|c| c.key == row.key) {
            problems.push(format!("clip {}: two rows", row.key));
            continue;
        }
        let path = dir.join(format!("anims/{}.gmk", row.key));
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                problems.push(format!(
                    "clip {}: {}: {e} (scripts/art/clips.py writes it)",
                    row.key,
                    path.display()
                ));
                continue;
            }
        };
        let mut clip =
            Clip::from_source(&row.key, &bytes).map_err(|e| anyhow!("{}: {e}", path.display()))?;
        clip.looped = row.looped;
        clip.strike = mark(&clip, row.strike, "strike", problems);
        clip.rest = mark(&clip, row.rest, "rest", problems);
        if row.strike.is_some() && row.rest.is_some() && clip.rest <= clip.strike {
            problems.push(format!("clip {}: `rest` is not after `strike`", row.key));
            continue;
        }
        clips.push(clip);
    }
    Ok(clips)
}

/// The holds of `[holds]`: their names in the table's order (sorted, as TOML's tables
/// are read), and each prop's hold.
fn holds_of(table: &AnimsToml, props: &[&String], built: &mut Built, problems: &mut Vec<String>) {
    for (name, keys) in &table.holds {
        if matches!(name.as_str(), "any" | "empty" | "other") || built.holds.len() >= hold::MOST {
            problems.push(format!("holds: `{name}` is not a hold a prop can be"));
            continue;
        }
        built.holds.push(name.clone());
        let id = built.holds.len() as u8;
        for key in keys {
            if !props.contains(&key) {
                problems.push(format!("holds.{name}: no prop `{key}`"));
            } else if built.set.holds.iter().any(|(k, _)| k == key) {
                problems.push(format!("holds: `{key}` is in two lists"));
            } else {
                built.set.holds.push((key.clone(), id));
            }
        }
    }
}

/// The three stances of a swing, which a row's `state = "blow"` stands for.
const BLOW: [u8; 3] = [anim::WINDUP, anim::SWING, anim::RECOVER];

/// One `[[play]]` row resolved (a `blow` is three), or what is wrong with it.
fn play_of(
    row: &PlayToml,
    built: &mut Built,
    abilities: &[&str],
    models: &[&str],
) -> Result<Vec<Play>, String> {
    let clip = |key: &str| built.set.clips.iter().position(|c| c.key == key);
    let states: &[u8] = match STATES.iter().find(|(n, _)| *n == row.state) {
        Some((_, state)) => std::slice::from_ref(state),
        None if row.state == "blow" => &BLOW,
        None => return Err("no such state".into()),
    };
    let (Some(held), Some(at)) = (built.hold(&row.hold), clip(&row.clip)) else {
        return Err("no such hold or clip".into());
    };
    let legs = match &row.legs {
        Some(key) => clip(key).ok_or(format!("no clip `{key}` for its legs"))? as u16,
        None => clips::NONE,
    };
    let ability = match &row.ability {
        Some(key) if !abilities.contains(&key.as_str()) => {
            return Err(format!("no ability `{key}`"));
        }
        Some(key) => {
            let known = built.set.abilities.iter().position(|a| a == key);
            known.unwrap_or_else(|| {
                built.set.abilities.push(key.clone());
                built.set.abilities.len() - 1
            }) as u16
        }
        None => clips::NONE,
    };
    let model = match &row.model {
        Some(key) if !models.contains(&key.as_str()) => {
            return Err(format!(
                "no look `{key}` (a model of avatars.toml or of a creature)"
            ));
        }
        Some(key) => {
            let known = built.set.models.iter().position(|m| m == key);
            known.unwrap_or_else(|| {
                built.set.models.push(key.clone());
                built.set.models.len() - 1
            }) as u16
        }
        None => clips::NONE,
    };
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
    let flags = if row.over { clips::play::OVER } else { 0 }
        | if row.carry { clips::play::CARRY } else { 0 }
        | if row.spin { clips::play::SPIN } else { 0 }
        | two;
    let path = match &row.path {
        Some(name) => {
            let at = built.paths.iter().position(|p| p == name);
            at.ok_or(format!("no path `{name}` ([blow.{name}] of grips.toml)"))? as u8
        }
        None => clips::NO_PATH,
    };
    let play = |state: &u8| Play {
        state: *state,
        hold: held,
        clip: at as u16,
        speed: row.speed,
        legs,
        ability,
        model,
        flags,
        path,
    };
    Ok(states.iter().map(play).collect())
}

/// The keys of the official looks (CONTENT.md 3.2): the models of `avatars.toml`, and
/// those the creatures' and the presets' rows name. What a play row's `model` may be.
pub fn look_keys(looks: &Looks) -> Vec<String> {
    let mut keys: Vec<String> = looks.avatars.iter().map(|a| a.model.clone()).collect();
    let named = looks
        .creatures
        .iter()
        .map(|c| &c.worn)
        .chain(looks.builds.iter().map(|b| &b.worn));
    keys.extend(named.filter_map(|w| w.model.clone()));
    keys.extend(looks.named.iter().map(|l| l.model.clone()));
    keys.sort();
    keys.dedup();
    keys
}

/// The set `dir/anims.toml` describes, or nothing for a content directory without one.
/// `props` are the keys the bundle has props for (a hold may name no other), `abilities`
/// the pack's and `models` the official looks' keys (a row may be for no other).
pub fn build(
    dir: &Path,
    props: &[&String],
    abilities: &[&str],
    models: &[&str],
    problems: &mut Vec<String>,
) -> Result<Option<Built>> {
    let path = dir.join("anims.toml");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let table: AnimsToml = toml::from_str(&text).with_context(|| path.display().to_string())?;
    let mut built = Built {
        set: ClipSet {
            clips: clips_of(dir, &table, problems)?,
            ..Default::default()
        },
        holds: Vec::new(),
        paths: Vec::new(),
    };
    holds_of(&table, props, &mut built, problems);
    // Each prop's grip (LOOK.md 6.3): its row of grips.toml on its hold's, in the holds'
    // order. (What the table lacks, `Grips::problems` has said.)
    let grips = gm_content::grips::Grips::load(dir)?;
    let rows: Vec<_> = built
        .set
        .holds
        .iter()
        .map(|(key, _)| grips.grip(key))
        .collect();
    if rows.iter().all(|g| g.is_some()) {
        built.set.grips = rows.into_iter().flatten().collect();
    } else if grips.problems().is_empty() {
        problems.push("grips.toml: a prop of a hold has no grip".to_string());
    }
    // The blows' paths (LOOK.md 6.8), which a row names by `path`.
    (built.paths, built.set.blows) = grips.paths().into_iter().unzip();
    for row in &table.play {
        match play_of(row, &mut built, abilities, models) {
            Ok(plays) => built.set.plays.extend(plays),
            Err(why) => problems.push(format!(
                "play {} / {} / {}: {why}",
                row.state, row.hold, row.clip
            )),
        }
    }
    Ok(Some(built))
}

/// One ability against the clip it would play: how fast the clip's wind-up and its active
/// part are played against their own speed (1 = as authored).
pub struct Stretch {
    pub ability: String,
    pub hold: u8,
    pub clip: String,
    pub windup: f32,
    pub active: Option<f32>,
}

impl Stretch {
    pub fn fits(&self) -> bool {
        let ok = |r: f32| (STRETCH_LEAST..=STRETCH_MOST).contains(&r);
        ok(self.windup) && self.active.is_none_or(ok)
    }
}

/// Every ability of the pack whose stance the set has a clip for, against that clip: the
/// hold is the one of the ability's own prop (the weapon that swings it), empty hands
/// for an ability without one, and the clip the one the animator would pick (the
/// ability's own row, else of the hold's rows the one whose wind-up is nearest).
pub fn stretches(set: &ClipSet, pack: &ContentPack, looks: &Looks, dt: f32) -> Vec<Stretch> {
    let mut out = Vec::new();
    for def in &pack.abilities {
        let prop = looks
            .abilities
            .iter()
            .find(|a| a.key == def.key)
            .and_then(|a| a.prop.as_deref());
        let held = prop.map_or(hold::EMPTY, |p| set.hold_of(p));
        let melee = matches!(
            def.ability.steps.first(),
            Some(gm_core::vocab::Step {
                verb: gm_core::vocab::Verb::MeleeArc(_),
                ..
            })
        );
        let state = if melee { anim::WINDUP } else { anim::CAST };
        let act = Act::of(&def.ability, dt);
        if act.windup <= 0.0 {
            continue;
        }
        let Some(clip) = set
            .play(state, held, Some(&def.key), None, Some(act.windup))
            .and_then(|p| set.clip_of(p))
        else {
            continue;
        };
        let Some(strike) = clip.mark(clip.strike) else {
            continue;
        };
        let rest = clip.mark(clip.rest).unwrap_or(clip.seconds());
        out.push(Stretch {
            ability: def.key.clone(),
            hold: held,
            clip: clip.key.clone(),
            windup: strike / act.windup,
            active: (melee && act.active > 0.0).then(|| (rest - strike) / act.active),
        });
    }
    out
}

/// The clips' table of `content report`.
pub fn report(built: &Built, bytes: usize, all: &[Stretch]) {
    let set = &built.set;
    println!(
        "\n{:<14} {:>6} {:>7} {:>5} {:>7} {:>6} {:>7}",
        "clip", "frames", "seconds", "loop", "strike", "rest", "bytes"
    );
    for c in &set.clips {
        let m = |f: u16| c.mark(f).map_or("-".to_string(), |s| format!("{s:.2}"));
        println!(
            "{:<14} {:>6} {:>7.2} {:>5} {:>7} {:>6} {:>7}",
            c.key,
            c.frames(),
            c.seconds(),
            if c.looped { "yes" } else { "-" },
            m(c.strike),
            m(c.rest),
            c.frames() * clips::FRAME_BYTES
        );
    }
    println!(
        "clips.gmk: {} clips, {} plays, {} holds of {} props, {bytes} bytes",
        set.clips.len(),
        set.plays.len(),
        built.holds.len(),
        set.holds.len()
    );
    println!("\n{:<10} {:<10} {:<14}", "play", "hold", "clip");
    for p in &set.plays {
        let mut more = String::new();
        if p.speed > 0 {
            more += &format!("  at {} u/s", p.speed);
        }
        if let Some(legs) = set.clips.get(p.legs as usize) {
            more += &format!("  on the legs of {}", legs.key);
        }
        if let Some(ability) = set.abilities.get(p.ability as usize) {
            more += &format!("  for {ability}");
        }
        if let Some(model) = set.models.get(p.model as usize) {
            more += &format!("  for whoever is drawn as {model}");
        }
        if p.flags & clips::play::OVER != 0 {
            more += "  laid over the procedural pose";
        }
        if p.flags & clips::play::CARRY != 0 {
            more += "  and carried on the move";
        }
        println!(
            "{:<10} {:<10} {:<14}{more}",
            state_name(p.state),
            built.hold_name(p.hold),
            set.clips[p.clip as usize].key
        );
    }
    let odd: Vec<&Stretch> = all.iter().filter(|s| !s.fits()).collect();
    println!(
        "\nclips against the abilities' own times: {} abilities play a marked clip, {} outside x{:.2}..x{:.0}",
        all.len(),
        odd.len(),
        STRETCH_LEAST,
        STRETCH_MOST
    );
    for s in all {
        println!(
            "  {:<18} {:<8} {:<12} wind-up x{:.2}{}{}",
            s.ability,
            built.hold_name(s.hold),
            s.clip,
            s.windup,
            s.active
                .map_or(String::new(), |a| format!(", active x{a:.2}")),
            if s.fits() { "" } else { "   <-- outside" }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::tick::TickRate;
    use gm_core::vocab::ArchetypeFrame;
    use gm_model::anim::{Animator, Motion};
    use gm_model::rig::{self, ALL_BONES, bone};
    use gm_model::{Pose, skin_matrices};

    fn sources() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content")
    }

    /// The official set, with the pack and the looks it is read against.
    fn official() -> (ClipSet, ContentPack, Looks) {
        let dir = sources();
        let pack = gm_content::load_dir(&dir, TickRate::COMBAT).expect("the tables");
        let looks = Looks::load_dir(&dir).expect("the looks");
        let mut problems = Vec::new();
        let props: Vec<&String> = looks.props.iter().collect();
        let abilities: Vec<&str> = pack.abilities.iter().map(|a| a.key.as_str()).collect();
        let models = look_keys(&looks);
        let models: Vec<&str> = models.iter().map(String::as_str).collect();
        let built = build(&dir, &props, &abilities, &models, &mut problems)
            .expect("anims.toml reads")
            .expect("the official content has clips");
        assert_eq!(problems, Vec::<String>::new());
        (built.set, pack, looks)
    }

    /// Where a bone's pivot is in a pose of a frame's skeleton.
    fn at(frame: ArchetypeFrame, pose: &Pose, b: usize) -> glam::Vec3 {
        let pivots = rig::rest_pivots(frame);
        skin_matrices(&pivots, ALL_BONES, pose)[b].transform_point3(pivots[b])
    }

    /// The clip an ability plays when its owner holds a prop: the stance is the blow's
    /// wind-up for a melee ability and the cast for another, as the zone says it.
    fn played<'a>(
        set: &'a ClipSet,
        pack: &ContentPack,
        prop: Option<&str>,
        ability: &str,
    ) -> Option<&'a str> {
        let def = pack.abilities.iter().find(|a| a.key == ability)?;
        let melee = matches!(
            def.ability.steps.first().map(|s| &s.verb),
            Some(gm_core::vocab::Verb::MeleeArc(_))
        );
        let state = if melee { anim::WINDUP } else { anim::CAST };
        let act = Act::of(&def.ability, TickRate::COMBAT.dt());
        let held = prop.map_or(hold::EMPTY, |p| set.hold_of(p));
        let windup = (act.windup > 0.0).then_some(act.windup);
        set.play(state, held, Some(ability), None, windup)
            .and_then(|p| set.clip_of(p))
            .map(|c| c.key.as_str())
    }

    #[test]
    fn the_official_set_reads_back_and_the_starters_blows_have_clips() {
        let (set, pack, _) = official();
        let keys: Vec<&str> = set.clips.iter().map(|c| c.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "idle",
                "walk",
                "jog",
                "sprint",
                "air",
                "slash",
                "punch",
                "cast",
                "block",
                "block_two",
                "block_spear",
                "hit",
                "death",
                "smash",
                "smash_two",
                "cut",
                "thrust",
                "stab",
                "jab",
                "shoot",
                "bolt",
                "zap",
                "staff_bolt",
                "staff_burst",
                "staff_breath",
                "staff_cast",
                "bolt_r",
                "quicken",
                "sword_cut",
                "backcut",
                "round_cut",
                "wave_cut",
                "mighty",
                "lunge",
                "bash_drawn",
                "shield_jolt",
                "guard_broken",
                "punch_drawn",
                "hook",
                "hit_heavy",
                "fall",
                "get_up",
                "shot_kick",
                "reload_musket",
                "idle_focus",
                "wand_zap",
                "mend_lift",
                "purify_wash",
                "field_plant",
                "field_raise",
                "flick_focus",
                "ward",
                "ward_jolt",
                "shield_up",
                "bash",
                "throw",
                "drink",
                "kick",
                "draw",
                "draw_high",
                "whirl",
                "ground_slam",
                "leap_smash",
                "leap_smash_one",
                "rage",
                "rage_two",
                "low_sweep",
                "plant_spear",
                "arms_folded",
                "talk",
                "akimbo",
                "pommel_strike",
                "rise_cut",
                "bull_rush",
                "bellow",
                "rise_stab",
                "leap",
            ]
        );
        // Nobody in town stands in a fighting stance: the looks' own idles. The smith
        // whatever he holds; the sparring master while his sword rests on his back, and
        // in the stance of what he holds once it is drawn; the lent Ironclad as anybody;
        // anybody else as before; and a look's blow is everybody's.
        let idle = |held: u8, look: Option<&str>| {
            let p = set
                .play(anim::IDLE, held, None, look, None)
                .expect("an idle");
            set.clips[p.clip as usize].key.as_str()
        };
        let (sword, hammer) = (set.hold_of("practice_sword"), set.hold_of("hammer"));
        assert_eq!(idle(hammer, Some("smith")), "arms_folded");
        assert_eq!(idle(hold::EMPTY, Some("keeper")), "talk");
        assert_eq!(idle(hold::EMPTY, Some("yard_master")), "arms_folded");
        assert_eq!(idle(sword, Some("yard_master")), "idle");
        assert_eq!(idle(hold::EMPTY, Some("armourer")), "akimbo");
        assert_eq!(idle(hold::EMPTY, Some("ironclad")), "idle");
        assert_eq!(idle(hold::EMPTY, Some("warden")), "idle");
        assert_eq!(idle(hold::EMPTY, None), "idle");
        // (A drawn blade has no idle of its own: its hold's stance is laid over
        // everybody's, LOOK.md 6.3.)
        assert_eq!(idle(sword, None), "idle");
        let grip = set.grip_of("practice_sword").expect("a row");
        assert!(grip.carried(anim::IDLE) && grip.carried(anim::RUN));
        assert!(!grip.carried(anim::WINDUP));
        // Every prop of a hold has its row, in the holds' order.
        assert_eq!(set.grips.len(), set.holds.len());
        assert!(set.grip_of("greataxe").is_some_and(|g| g.second.is_some()));
        assert!(set.grip_of("bow").is_some_and(|g| g.left));
        assert_eq!(idle(set.hold_of("wand"), None), "idle_focus");
        let blow = |look| {
            set.play(anim::WINDUP, hammer, None, look, None)
                .map(|p| p.clip)
        };
        assert_eq!(blow(Some("smith")), blow(None));
        let bytes = set.encode().expect("a set the writer takes");
        assert_eq!(ClipSet::decode(&bytes).expect("and the reader"), set);
        // (167,343 on 2026-12-28, with the three blows' clips; the limit was 160 KiB.
        // 183,867 on 2026-12-31, with the six clips of the first half of the skills left; the
        // limit was 176 KiB. 186,539 on 2027-01-01, with the leap's.)
        assert!(bytes.len() < 200 * 1024, "{} bytes", bytes.len());
        // A sword is a blade, a shield a shield, and what no list names is `other`.
        assert_ne!(set.hold_of("sword"), hold::OTHER);
        assert_eq!(set.hold_of("sword"), set.hold_of("katana"));
        assert_ne!(set.hold_of("sword"), set.hold_of("greataxe"));
        assert_eq!(set.hold_of("shield"), set.hold_of("tower_shield"));
        assert_ne!(set.hold_of("focus"), hold::OTHER);
        // What a new character holds and throws in its first half hour (START.md 4): the
        // eight starter weapons' blows and shots, the musket of First Person, the second
        // moves (the kick of a weapon without one, the shield's bash, the thrown knife,
        // the staff's burst), the soldier's body skill, and the two blows a newcomer must
        // read: the sparring master's drill and the Warden's maul.
        for (prop, ability, clip) in [
            (Some("greataxe"), "greataxe", "smash_two"),
            (Some("crossbow"), "crossbow", "shoot"),
            (Some("sword"), "sword", "sword_cut"),
            (Some("sword"), "sword_2", "backcut"),
            (Some("sword"), "sword_3", "cut"),
            (Some("sword"), "thrust", "lunge"),
            (Some("sword"), "break_armor", "round_cut"),
            (Some("sword"), "illusion_slash", "wave_cut"),
            (Some("bow"), "bow", "draw"),
            (Some("staff"), "firebolt", "staff_bolt"),
            (Some("staff"), "flame_burst", "staff_breath"),
            (Some("staff"), "fireball", "staff_cast"),
            (Some("staff"), "seal_of_silence", "staff_cast"),
            (Some("staff"), "chill_wave", "staff_breath"),
            (Some("staff"), "gust", "staff_breath"),
            (Some("staff"), "static", "staff_breath"),
            (Some("staff"), "briar_burst", "staff_breath"),
            (Some("staff"), "stomp", "staff_breath"),
            (Some("staff"), "haste", "quicken"),
            (None, "fire_blow", "bolt_r"),
            (None, "fireball", "cast"),
            (Some("staff"), "staff", "slash"),
            (Some("wand"), "wand", "wand_zap"),
            (Some("wand"), "mend", "mend_lift"),
            (Some("wand"), "purify", "purify_wash"),
            (Some("wand"), "briar", "field_plant"),
            (Some("wand"), "sanctuary", "field_raise"),
            (None, "grass_blow", "flick_focus"),
            // (The spear's thrust is its weapon's path, on the side cut's lunging legs.)
            (Some("spear"), "spear", "slash"),
            (Some("scythe"), "scythe", "slash"),
            (Some("warhammer"), "slam", "smash"),
            (Some("hammer"), "slam", "ground_slam"),
            (Some("mace"), "slam", "ground_slam"),
            (Some("warhammer"), "earthshaker", "leap_smash"),
            (Some("hammer"), "earthshaker", "leap_smash_one"),
            (Some("mace"), "earthshaker", "leap_smash_one"),
            (Some("bow"), "arrow_rain", "draw_high"),
            (Some("axe"), "primal_rage", "rage"),
            (Some("greataxe"), "primal_rage", "rage_two"),
            (Some("staff"), "staff_sweep", "low_sweep"),
            (Some("spear"), "war_standard", "plant_spear"),
            (Some("spear"), "tail_wind", "rage"),
            (Some("scythe"), "whirlwind", "whirl"),
            (Some("greatsword"), "whirlwind", "whirl"),
            (Some("dagger"), "dagger", "jab"),
            (Some("dagger"), "dagger_2", "stab"),
            (Some("dagger"), "dagger_3", "rise_stab"),
            (Some("dagger"), "throwing_knife", "throw"),
            (Some("musket"), "musket", "shoot"),
            (Some("greataxe"), "kick", "kick"),
            (Some("bow"), "kick", "kick"),
            (Some("sword"), "shield_bash", "bash_drawn"),
            (Some("sword"), "overhead", "mighty"),
            (Some("sword"), "drill", "smash"),
            (None, "maul", "smash_two"),
            (None, "fists", "punch_drawn"),
            (None, "fists_2", "hook"),
            (None, "pommel", "pommel_strike"),
        ] {
            assert_eq!(
                played(&set, &pack, prop, ability),
                Some(clip),
                "{ability} with {prop:?}"
            );
        }
        // The guard and the parry stand on the idle's legs; a shield's are the shield
        // arm's; the hit is laid over the stagger.
        let idle = set.clips.iter().position(|c| c.key == "idle").unwrap() as u16;
        for state in [anim::GUARD, anim::PARRY] {
            let p = set
                .play(state, set.hold_of("sword"), None, None, None)
                .unwrap();
            assert_eq!(
                (set.clip_of(p).unwrap().key.as_str(), p.legs),
                ("block", idle)
            );
            let p = set
                .play(state, set.hold_of("shield"), None, None, None)
                .unwrap();
            assert_eq!(set.clip_of(p).unwrap().key, "shield_up");
        }
        // The Elder's book: a guard of its own; its parry (she has none) is the procedural one.
        let p = set
            .play(anim::GUARD, set.hold_of("focus"), None, None, None)
            .unwrap();
        assert_eq!(set.clip_of(p).unwrap().key, "ward");
        let p = set
            .play(anim::STAGGER, hold::EMPTY, None, None, None)
            .unwrap();
        assert_eq!(p.flags, clips::play::OVER);
    }

    /// The head band (MODES.md 3.5) is the top twelve units of the hull, wherever the
    /// model's head is drawn: a stance a body stays in (standing, striding, in the air,
    /// guarding) keeps its head, on the average, within half the band of where a
    /// standing body's is, so that what a gun aims at is where the band is. Measured on
    /// the pose the animator draws: the row's clip, its legs, the look. (A blow, a cast
    /// and a death pass through; they are not stood in.)
    #[test]
    fn a_stance_one_stays_in_keeps_the_head_in_the_head_band() {
        let (set, _, _) = official();
        let dt = 1.0 / 60.0;
        for frame in rig::FRAMES {
            let pivots = rig::rest_pivots(frame);
            let (hips, standing) = (pivots[bone::HIPS].z, pivots[bone::HEAD].z);
            let allowed = gm_core::sim::HEAD_BAND * 0.5 * frame.capsule().1 / 56.0;
            for p in &set.plays {
                if !matches!(p.state, anim::IDLE | anim::RUN | anim::AIR | anim::GUARD) {
                    continue;
                }
                // The row's hold in the hand its stance goes by.
                let held = if p.hold == hold::ANY {
                    hold::EMPTY
                } else {
                    p.hold
                };
                let shield = p.state == anim::GUARD && Some(held) == shield_of(&set);
                let motion = Motion {
                    clips: Some(&set),
                    hold: if shield { hold::EMPTY } else { held },
                    off: if shield { held } else { hold::EMPTY },
                    ..Motion::NONE
                };
                let moved = glam::Vec3::X * p.speed as f32 * dt;
                let mut a = Animator::new(p.state);
                let (mut sum, mut n) = (0.0, 0);
                for step in 0..240 {
                    let pose = a.advance_motion(p.state, false, dt, moved, 0.0, hips, 0.0, &motion);
                    if step >= 60 {
                        sum += at(frame, &pose, bone::HEAD).z;
                        n += 1;
                    }
                }
                let mean = sum / n as f32;
                assert!(
                    standing - mean <= allowed,
                    "{frame:?} {} of hold {}: the head is {:.1} under a standing body's; {allowed:.1} allowed",
                    set.clips[p.clip as usize].key,
                    p.hold,
                    standing - mean
                );
            }
        }
    }

    /// Nobody is ever seen in the bind pose (the director, 2026-12-24: "a body with no
    /// clip must never show the bind pose"): whatever stance the zone reports of a body
    /// that stands, strides or acts, with whatever in its hand, with the bundle's clips or
    /// without them, both its arms are somewhere other than out at its sides as the rig
    /// was bound. A stance without a row is the procedural pose, which is one too. (A
    /// body on the ground may lie with its arms spread.)
    #[test]
    fn no_stance_of_any_hold_is_the_bind_pose() {
        let (set, _, _) = official();
        let dt = 1.0 / 60.0;
        let mut holds = vec![hold::EMPTY, hold::OTHER];
        holds.extend(set.holds.iter().map(|(_, h)| *h));
        holds.sort_unstable();
        holds.dedup();
        for frame in rig::FRAMES {
            let hips = rig::rest_pivots(frame)[bone::HIPS].z;
            for state in anim::IDLE..=anim::SIT {
                if matches!(state, anim::DEAD | anim::DOWN) {
                    continue;
                }
                for &held in &holds {
                    for clips in [Some(&set), None] {
                        for off in [hold::EMPTY, set.hold_of("shield")] {
                            let motion = Motion {
                                clips,
                                hold: held,
                                off,
                                ..Motion::NONE
                            };
                            let mut a = Animator::new(state);
                            let mut pose = gm_model::Pose::REST;
                            for _ in 0..90 {
                                pose = a.advance_motion(
                                    state,
                                    false,
                                    dt,
                                    glam::Vec3::ZERO,
                                    0.0,
                                    hips,
                                    0.0,
                                    &motion,
                                );
                            }
                            for (clavicle, arm) in [
                                (bone::CLAVICLE_L, bone::UPPER_ARM_L),
                                (bone::CLAVICLE_R, bone::UPPER_ARM_R),
                            ] {
                                let turned = (pose.rot[clavicle] * pose.rot[arm])
                                    .angle_between(glam::Quat::IDENTITY)
                                    .to_degrees();
                                assert!(
                                    turned > 15.0,
                                    "{frame:?}, stance {state}, hold {held}, off {off}, clips {}: \
                                     an arm is {turned:.0} degrees from the bind pose",
                                    clips.is_some()
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    fn shield_of(set: &ClipSet) -> Option<u8> {
        Some(set.hold_of("shield")).filter(|h| *h != hold::OTHER)
    }

    /// A loop ends where it began (the library's last key is its first), and the three
    /// strides say how much ground a loop covers.
    #[test]
    fn a_loop_closes_and_a_stride_covers_ground() {
        let (set, _, _) = official();
        for c in set.clips.iter().filter(|c| c.looped) {
            let (first, last) = (c.sample(0.0, 30.0), c.sample(c.seconds() - 1e-4, 30.0));
            for b in 0..gm_model::clips::DRIVEN {
                let apart = first.rot[b].angle_between(last.rot[b]).to_degrees();
                assert!(
                    apart < 2.0,
                    "{}: {} is {apart} degrees apart",
                    c.key,
                    rig::NAMES[b]
                );
            }
            assert!((first.offset - last.offset).length() < 0.5, "{}", c.key);
        }
        let stride = |key: &str| set.clip(key).unwrap().stride;
        assert!(stride("walk") > 1.0 && stride("walk") < stride("jog"));
        assert!(stride("jog") < stride("sprint") && stride("sprint") < 8.0);
        assert_eq!(stride("idle"), 0.0);
    }

    /// Every body's skeleton stands on the ground in every clip, and lies on it dead.
    #[test]
    fn the_clips_keep_every_frame_of_body_on_the_ground() {
        let (set, _, _) = official();
        // The clips a body leaves the floor in, or goes down in: the rest keep a foot on it.
        // (The knockdown's `fall` throws the body up and back before it lands; Break Armor's
        // turn, `round_cut`, hops: 4.8 u on the striker, 8.6 on the colossus; Earthshaker's two
        // are a leap, and so is `leap`.)
        let off_the_floor = [
            "walk",
            "jog",
            "sprint",
            "air",
            "death",
            "hit",
            "punch",
            "fall",
            "round_cut",
            "leap_smash",
            "leap_smash_one",
            "leap",
        ];
        for frame in rig::FRAMES {
            let hips = rig::rest_pivots(frame)[bone::HIPS].z;
            let top = rig::rest_pivots(frame)[bone::HEAD].z;
            for c in &set.clips {
                for i in 0..c.frames() {
                    let p = c.sample(i as f32 / c.fps as f32, hips);
                    for b in [bone::FOOT_L, bone::FOOT_R, bone::HEAD, bone::HAND_R] {
                        let z = at(frame, &p, b).z;
                        assert!(
                            z > -6.0 && z < top + 30.0,
                            "{frame:?} {} frame {i}: {} at {z}",
                            c.key,
                            rig::NAMES[b]
                        );
                    }
                    if !off_the_floor.contains(&c.key.as_str()) {
                        let low = at(frame, &p, bone::FOOT_L)
                            .z
                            .min(at(frame, &p, bone::FOOT_R).z);
                        assert!(low < 8.0, "{frame:?} {} frame {i}: feet at {low}", c.key);
                    }
                }
            }
            let death = set.clip("death").unwrap();
            let end = death.sample(death.seconds(), hips);
            let (head, pelvis) = (at(frame, &end, bone::HEAD), at(frame, &end, bone::HIPS));
            assert!(
                head.z < 14.0 && pelvis.z < 14.0,
                "{frame:?}: head {head:?} hips {pelvis:?}"
            );
        }
    }

    /// The clips fit the abilities that play them: no ability plays a wind-up or an
    /// active part slower than a third or faster than three times the clip's own. The
    /// drill is slow on purpose and fits the smash's long rise; the quick bolts have a
    /// cast of their own.
    #[test]
    fn the_clips_fit_the_abilities_own_times() {
        let (set, pack, looks) = official();
        let all = stretches(&set, &pack, &looks, TickRate::COMBAT.dt());
        let blows = all.iter().filter(|s| s.active.is_some()).count();
        assert!(blows > 20, "{blows} melee abilities play a clip");
        assert!(
            all.len() - blows > 20,
            "{} casts play a clip",
            all.len() - blows
        );
        let odd: Vec<String> = all
            .iter()
            .filter(|s| !s.fits())
            .map(|s| format!("{} ({} x{:.2})", s.ability, s.clip, s.windup))
            .collect();
        assert_eq!(odd, Vec::<String>::new());
        let drill = all
            .iter()
            .find(|s| s.ability == "drill")
            .expect("the drill");
        assert!(
            drill.clip == "smash" && drill.windup < 1.0,
            "x{}",
            drill.windup
        );
    }

    /// The crouch is still the procedural squat over a clip: under the idle clips the head
    /// comes down by the crouched hitbox's drop and the feet stay on the floor.
    #[test]
    fn a_crouch_over_a_clip_keeps_the_head_at_the_crouched_hitbox() {
        use gm_core::sim::CROUCH_DROP;
        let (set, _, _) = official();
        for frame in rig::FRAMES {
            let hips = rig::rest_pivots(frame)[bone::HIPS].z;
            for held in [hold::EMPTY, set.hold_of("sword"), set.hold_of("crossbow")] {
                let motion = Motion {
                    clips: Some(&set),
                    hold: held,
                    ..Motion::NONE
                };
                let pose = |crouched: bool| {
                    let mut a = Animator::new(anim::IDLE);
                    let mut p = Pose::REST;
                    for _ in 0..30 {
                        p = a.advance_motion(
                            anim::IDLE,
                            crouched,
                            0.016,
                            glam::Vec3::ZERO,
                            0.0,
                            hips,
                            0.0,
                            &motion,
                        );
                    }
                    p
                };
                let (up, down) = (pose(false), pose(true));
                let drop = at(frame, &up, bone::HEAD).z - at(frame, &down, bone::HEAD).z;
                assert!(
                    (drop - CROUCH_DROP).abs() < 4.0,
                    "{frame:?} hold {held}: the head came down {drop} for a drop of {CROUCH_DROP}"
                );
                for foot in [bone::FOOT_L, bone::FOOT_R] {
                    let z = at(frame, &down, foot).z - at(frame, &up, foot).z;
                    assert!(z.abs() < 4.0, "{frame:?} hold {held}: a foot moved {z}");
                }
            }
        }
    }
}
