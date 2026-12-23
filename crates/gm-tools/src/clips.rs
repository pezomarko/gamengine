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
use gm_model::clips::{Clip, ClipSet, Play, hold};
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipToml {
    key: String,
    /// Where the pipeline takes it from; the build reads the file it wrote.
    #[allow(dead_code)]
    source: toml::Value,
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

pub fn hold_name(h: u8) -> &'static str {
    hold::NAMES
        .iter()
        .find(|(_, id)| *id == h)
        .map_or("other", |(n, _)| n)
}

/// A mark in seconds as a frame of the clip.
fn mark(clip: &Clip, seconds: Option<f32>, what: &str, problems: &mut Vec<String>) -> u16 {
    let Some(s) = seconds else {
        return gm_model::clips::NO_MARK;
    };
    let frame = (s * clip.fps as f32).round();
    if !(0.0..clip.frames() as f32).contains(&frame) {
        problems.push(format!(
            "clip {}: `{what}` at {s} s is outside its {:.2} s",
            clip.key,
            clip.seconds()
        ));
        return gm_model::clips::NO_MARK;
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

/// The set `dir/anims.toml` describes, or nothing for a content directory without one.
/// `props` are the keys the bundle has props for: a hold may name no other.
pub fn build(dir: &Path, props: &[&String], problems: &mut Vec<String>) -> Result<Option<ClipSet>> {
    let path = dir.join("anims.toml");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let table: AnimsToml = toml::from_str(&text).with_context(|| path.display().to_string())?;
    let clips = clips_of(dir, &table, problems)?;
    let mut set = ClipSet {
        clips,
        ..Default::default()
    };
    for row in &table.play {
        let state = STATES.iter().find(|(n, _)| *n == row.state);
        let held = hold::NAMES.iter().find(|(n, _)| *n == row.hold);
        let clip = set.clips.iter().position(|c| c.key == row.clip);
        match (state, held, clip) {
            (Some((_, state)), Some((_, held)), Some(clip)) => set.plays.push(Play {
                state: *state,
                hold: *held,
                clip: clip as u16,
                speed: row.speed,
            }),
            _ => problems.push(format!(
                "play {} / {} / {}: no such state, hold or clip",
                row.state, row.hold, row.clip
            )),
        }
    }
    for (name, keys) in &table.holds {
        let Some((_, id)) = hold::NAMES
            .iter()
            .find(|(n, id)| n == name && *id != hold::ANY && *id != hold::EMPTY)
        else {
            problems.push(format!("holds: `{name}` is not a hold a prop can be"));
            continue;
        };
        for key in keys {
            if !props.contains(&key) {
                problems.push(format!("holds.{name}: no prop `{key}`"));
            } else if set.holds.iter().any(|(k, _)| k == key) {
                problems.push(format!("holds: `{key}` is in two lists"));
            } else {
                set.holds.push((key.clone(), *id));
            }
        }
    }
    Ok(Some(set))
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
/// for an ability without one.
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
        let Some(clip) = set.play(state, held) else {
            continue;
        };
        let (Some(strike), act) = (clip.mark(clip.strike), Act::of(&def.ability, dt)) else {
            continue;
        };
        if act.windup <= 0.0 {
            continue;
        }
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
pub fn report(set: &ClipSet, bytes: usize, all: &[Stretch]) {
    println!(
        "\n{:<12} {:>6} {:>7} {:>5} {:>7} {:>6} {:>7}",
        "clip", "frames", "seconds", "loop", "strike", "rest", "bytes"
    );
    for c in &set.clips {
        let m = |f: u16| c.mark(f).map_or("-".to_string(), |s| format!("{s:.2}"));
        println!(
            "{:<12} {:>6} {:>7.2} {:>5} {:>7} {:>6} {:>7}",
            c.key,
            c.frames(),
            c.seconds(),
            if c.looped { "yes" } else { "-" },
            m(c.strike),
            m(c.rest),
            c.frames() * gm_model::clips::FRAME_BYTES
        );
    }
    println!(
        "clips.gmk: {} clips, {} plays, {} held props, {bytes} bytes",
        set.clips.len(),
        set.plays.len(),
        set.holds.len()
    );
    println!("\n{:<10} {:<8} {:<12}", "play", "hold", "clip");
    for p in &set.plays {
        let speed = if p.speed > 0 {
            format!("  at {} u/s", p.speed)
        } else {
            String::new()
        };
        println!(
            "{:<10} {:<8} {:<12}{speed}",
            state_name(p.state),
            hold_name(p.hold),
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
    for s in odd {
        println!(
            "  {:<18} {:<6} {:<8} wind-up x{:.2}{}",
            s.ability,
            hold_name(s.hold),
            s.clip,
            s.windup,
            s.active
                .map_or(String::new(), |a| format!(", active x{a:.2}"))
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::tick::TickRate;
    use gm_core::vocab::ArchetypeFrame;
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
        let set = build(&dir, &props, &mut problems)
            .expect("anims.toml reads")
            .expect("the official content has clips");
        assert_eq!(problems, Vec::<String>::new());
        (set, pack, looks)
    }

    /// Where a bone's pivot is in a pose of a frame's skeleton.
    fn at(frame: ArchetypeFrame, pose: &Pose, b: usize) -> glam::Vec3 {
        let pivots = rig::rest_pivots(frame);
        skin_matrices(&pivots, ALL_BONES, pose)[b].transform_point3(pivots[b])
    }

    #[test]
    fn the_official_set_is_twelve_clips_whose_bytes_read_back() {
        let (set, _, _) = official();
        let keys: Vec<&str> = set.clips.iter().map(|c| c.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "idle",
                "idle_sword",
                "walk",
                "jog",
                "sprint",
                "air",
                "slash",
                "punch",
                "cast",
                "block",
                "hit",
                "death"
            ]
        );
        let bytes = set.encode().expect("a set the writer takes");
        assert_eq!(ClipSet::decode(&bytes).expect("and the reader"), set);
        assert!(bytes.len() < 65536, "{} bytes", bytes.len());
        // A sword is a blade, a staff a staff, and what no list names is `other`.
        assert_eq!(set.hold_of("sword"), hold::BLADE);
        assert_eq!(set.hold_of("staff"), hold::STAFF);
        assert_eq!(set.hold_of("tower_shield"), hold::OTHER);
        // The blade's blow is one clip through its three stances, with both marks.
        for state in [anim::WINDUP, anim::SWING, anim::RECOVER] {
            let clip = set.play(state, hold::BLADE).expect("a blade's blow");
            assert_eq!(clip.key, "slash");
            assert!(clip.mark(clip.strike).is_some() && clip.mark(clip.rest).is_some());
        }
        // A heavy weapon's blow, a bow's and a gun's have no clip yet: procedural.
        for held in [hold::HEAVY, hold::BOW, hold::GUN, hold::OTHER] {
            assert!(set.play(anim::WINDUP, held).is_none());
        }
        // Three clips are in the set and played by nothing (anims.toml says why): the
        // armed idle, the block and the hit; their stances are the procedural ones.
        assert_eq!(
            set.play(anim::IDLE, hold::BLADE).map(|c| c.key.as_str()),
            Some("idle")
        );
        for state in [anim::GUARD, anim::PARRY, anim::STAGGER] {
            assert!(set.play(state, hold::BLADE).is_none());
        }
        let played: Vec<u16> = set.plays.iter().map(|p| p.clip).collect();
        for key in ["idle_sword", "block", "hit"] {
            let i = set.clips.iter().position(|c| c.key == key).unwrap() as u16;
            assert!(!played.contains(&i), "{key} is played");
        }
    }

    /// The head band (MODES.md 3.5) is the top twelve units of the hull, wherever the
    /// model's head is drawn: a stance a body stays in (standing, striding, in the air)
    /// keeps its head, on the average of the clip, within half the band of where a
    /// standing body's is, so that what a gun aims at is where the band is. (A blow, a
    /// cast and a death pass through; they are not stood in.)
    #[test]
    fn a_stance_one_stays_in_keeps_the_head_in_the_head_band() {
        let (set, _, _) = official();
        for frame in rig::FRAMES {
            let pivots = rig::rest_pivots(frame);
            let (hips, standing) = (pivots[bone::HIPS].z, pivots[bone::HEAD].z);
            let allowed = gm_core::sim::HEAD_BAND * 0.5 * frame.capsule().1 / 56.0;
            for p in &set.plays {
                if !matches!(p.state, anim::IDLE | anim::RUN | anim::AIR | anim::GUARD) {
                    continue;
                }
                let c = &set.clips[p.clip as usize];
                let n = c.frames() - 1;
                let mean = (0..n)
                    .map(|i| at(frame, &c.sample(i as f32 / c.fps as f32, hips), bone::HEAD).z)
                    .sum::<f32>()
                    / n as f32;
                assert!(
                    standing - mean <= allowed,
                    "{frame:?} {}: the head is {:.1} under a standing body's; {allowed:.1} allowed",
                    c.key,
                    standing - mean
                );
            }
        }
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
                    // A standing clip keeps a foot near the floor (the death's, the air's
                    // and a stride's flight leave it).
                    if matches!(
                        c.key.as_str(),
                        "idle" | "idle_sword" | "slash" | "block" | "cast"
                    ) {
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

    /// The blows the set has clips for fit the abilities that play them: no melee ability
    /// plays a wind-up or an active part slower than a third or faster than three times
    /// the clip's own, but the sparring master's drill, which is slow on purpose and is
    /// CH-13's to give a clip of its own. (The casts are quicker than the one cast clip's
    /// long raise: reported by `content report`, not gated here.)
    #[test]
    fn the_blows_fit_the_abilities_own_times() {
        let (set, pack, looks) = official();
        let all = stretches(&set, &pack, &looks, TickRate::COMBAT.dt());
        let blows: Vec<&Stretch> = all.iter().filter(|s| s.active.is_some()).collect();
        assert!(
            blows.len() > 20,
            "{} melee abilities play a clip",
            blows.len()
        );
        let odd: Vec<&str> = blows
            .iter()
            .filter(|s| !s.fits())
            .map(|s| s.ability.as_str())
            .collect();
        assert_eq!(odd, ["drill"]);
    }

    /// The crouch is still the procedural squat over a clip: under the idle clips the head
    /// comes down by the crouched hitbox's drop and the feet stay on the floor.
    #[test]
    fn a_crouch_over_a_clip_keeps_the_head_at_the_crouched_hitbox() {
        use gm_core::sim::CROUCH_DROP;
        use gm_model::anim::{Animator, Motion};
        let (set, _, _) = official();
        for frame in rig::FRAMES {
            let hips = rig::rest_pivots(frame)[bone::HIPS].z;
            for held in [hold::EMPTY, hold::BLADE] {
                let motion = Motion {
                    clips: Some(&set),
                    hold: held,
                    off: false,
                    act: None,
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
