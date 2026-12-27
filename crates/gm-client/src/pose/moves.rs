//! What a weapon does that the bench can set: which blows of the table it strikes, by the
//! content's own words (the abilities that name it, the rows of the clips that name a
//! path), and how long each part of them lasts in the game.

use std::path::Path;

use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_model::anim::{Act, Motion, clip_seconds, phase, row_of};
use gm_model::blow::PHASES;
use gm_model::clips::{Clip, ClipSet, NONE, hold};

use super::toml::{self, Item, Section};

/// An ability as the bench needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ability {
    pub key: String,
    /// The weapon it is the blow of.
    pub own: Option<String>,
    /// The props it is acted with: that one, and those it is the second move of.
    pub with: Vec<String>,
    pub act: Act,
    /// A blow (its three parts); else a cast, over so many seconds after its start.
    pub melee: bool,
    pub lasts: f32,
}

/// The abilities of `abilities.toml`, in its order.
pub fn abilities(text: &str) -> Result<Vec<Ability>, String> {
    let mut out: Vec<Ability> = Vec::new();
    let mut steps = 0;
    for s in toml::read(text)? {
        match s.path.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            ["ability"] => {
                steps = 0;
                out.push(ability(&s));
            }
            ["ability", "step"] => {
                if let Some(a) = out.last_mut() {
                    step(a, &s, steps == 0);
                }
                steps += 1;
            }
            _ => {}
        }
    }
    Ok(out)
}

fn ability(s: &Section) -> Ability {
    let own = s.get("prop").and_then(Item::text).map(str::to_string);
    let second = s.get("secondary_of").map(Item::texts).unwrap_or_default();
    let retired = s.get("retired").is_some_and(Item::yes);
    Ability {
        key: s.get("key").and_then(Item::text).unwrap_or("").to_string(),
        own: own.clone(),
        with: match retired {
            true => Vec::new(),
            false => own.into_iter().chain(second).collect(),
        },
        ..Ability::default()
    }
}

/// A step's times, as `Act::of` has them of the zone's script.
fn step(a: &mut Ability, s: &Section, first: bool) {
    let rate = TickRate::COMBAT;
    let ticks = |of: Option<&Item>| {
        let ms = of.and_then(Item::num).unwrap_or(0.0);
        rate.ms_to_ticks(ms.max(0.0) as u32)
    };
    let secs = |ticks: u32| ticks as f32 * rate.dt();
    let at = ticks(s.get("at_ms"));
    a.lasts = a.lasts.max(secs(at));
    if !first {
        return;
    }
    a.act.windup = secs(at);
    if let Some(arc) = s.get("melee_arc") {
        a.melee = true;
        a.act = Act {
            windup: secs(at + ticks(arc.get("windup_ms"))),
            active: secs(ticks(arc.get("active_ms"))),
            recover: secs(ticks(arc.get("recovery_ms"))),
        };
    }
}

pub fn read(content: &Path) -> Result<Vec<Ability>, String> {
    let path = content.join("abilities.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    abilities(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A blow of the table as one weapon strikes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    /// The path, by its place among the set's, and its name in the table.
    pub path: usize,
    pub name: String,
    /// The ability that strikes it; none: the hold's own row, at its clip's own times.
    pub ability: Option<String>,
    pub act: Act,
    pub melee: bool,
    /// Seconds from its start: where the clip is on the path's last moment, and where the
    /// game leaves it (a cast ends as it lands).
    pub end: f32,
    pub stop: f32,
}

/// How far a search for a moment's second goes, seconds, and in how many halvings.
const LONGEST: f32 = 8.0;
const HALVINGS: usize = 26;

impl Move {
    /// What the body is doing `t` seconds after the start, and since when.
    pub fn state(&self, t: f32) -> (u8, f32) {
        let a = self.act;
        match (self.melee, t) {
            (false, _) => (anim::CAST, t),
            (true, t) if t < a.windup => (anim::WINDUP, t),
            (true, t) if t < a.windup + a.active => (anim::SWING, t - a.windup),
            (true, t) => (anim::RECOVER, t - a.windup - a.active),
        }
    }

    /// The path's moment `t` seconds after the start, 0 to 3.
    pub fn moment(&self, clip: &Clip, t: f32) -> f32 {
        let (state, t) = self.state(t);
        phase(clip, clip_seconds(clip, state, t, Some(self.act)))
    }

    /// The second of a moment: the first at which it is reached.
    pub fn second(&self, clip: &Clip, moment: f32) -> f32 {
        let (mut before, mut there) = (0.0, LONGEST);
        for _ in 0..HALVINGS {
            let middle = (before + there) * 0.5;
            match self.moment(clip, middle) >= moment {
                true => there = middle,
                false => before = middle,
            }
        }
        if moment <= 0.0 { 0.0 } else { there }
    }

    pub fn clip<'a>(&self, set: &'a ClipSet, motion: &Motion<'_>) -> Option<&'a Clip> {
        let state = if self.melee { anim::WINDUP } else { anim::CAST };
        set.clip_of(row_of(set, state, motion)?)
    }
}

/// The blows of the table `weapon` strikes, its own first: each path once.
pub fn of(set: &ClipSet, names: &[String], abilities: &[Ability], weapon: &str) -> Vec<Move> {
    let mut out: Vec<Move> = Vec::new();
    let mine = (abilities.iter()).filter(|a| a.with.iter().any(|w| w == weapon));
    let mut mine: Vec<&Ability> = mine.collect();
    mine.sort_by_key(|a| a.own.as_deref() != Some(weapon));
    let plain = Ability {
        melee: true,
        ..Ability::default()
    };
    // (The hold's own row for a weapon that has no blow of its own.)
    let armed = (mine.iter()).any(|a| a.melee && a.own.as_deref() == Some(weapon));
    for a in mine.into_iter().chain((!armed).then_some(&plain)) {
        let own = !a.key.is_empty();
        let motion = Motion {
            clips: Some(set),
            hold: set.hold_of(weapon),
            off: hold::EMPTY,
            act: own.then_some(a.act),
            ability: own.then_some(a.key.as_str()),
            ..Motion::NONE
        };
        let state = if a.melee { anim::WINDUP } else { anim::CAST };
        let row = row_of(set, state, &motion);
        let Some((row, name)) = row.and_then(|r| Some((r, names.get(r.path as usize)?))) else {
            continue;
        };
        let known = out.iter().any(|m| m.path == row.path as usize);
        let (Some(clip), false) = (set.clip_of(row), known) else {
            continue;
        };
        let mut made = Move {
            path: row.path as usize,
            name: name.clone(),
            ability: (row.ability != NONE || own).then(|| a.key.clone()),
            act: if own { a.act } else { own_times(clip) },
            melee: a.melee,
            end: 0.0,
            stop: 0.0,
        };
        made.end = made.second(clip, PHASES - 1e-3);
        let lasts = match a.melee {
            true => made.act.windup + made.act.active + made.act.recover,
            false => a.lasts.max(made.act.windup) + TickRate::COMBAT.dt(),
        };
        made.stop = lasts.min(made.end);
        out.push(made);
    }
    out
}

/// A clip's own times, by its marks.
fn own_times(clip: &Clip) -> Act {
    let end = clip.seconds();
    let strike = clip.mark(clip.strike).unwrap_or(end);
    let rest = clip.mark(clip.rest).unwrap_or(strike).max(strike);
    Act {
        windup: strike,
        active: rest - strike,
        recover: end - rest,
    }
}
