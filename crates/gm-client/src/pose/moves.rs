//! What a weapon does: which abilities are acted with it and what they and the hold's plain
//! blow, cast and guard play, by the content's own words and the game's own choice
//! (`gm_model::anim::row_of`), and how long each part of it lasts in the game.

use std::path::Path;

use gm_core::sim::{anim, script_stances};
use gm_core::tick::TickRate;
use gm_core::vocab;
use gm_model::anim::{Act, FADE_SECS, HOLD_RATE, Motion, clip_seconds, phase, row_of};
use gm_model::blow::PHASES;
use gm_model::clips::{Clip, ClipSet, Play, hold};

use super::plays::{Kind, Player, Who, nobody};

use super::toml::{self, Item, Section};

/// An ability as the bench needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ability {
    pub key: String,
    /// What the game calls it.
    pub name: String,
    /// The weapon it is the blow of.
    pub own: Option<String>,
    /// The props it is acted with: that one, and those it is the second move, the spell or
    /// the essence of. None: whatever is held.
    pub with: Vec<String>,
    /// Nobody has it any more; a creature's alone; what the off hand or a parry does.
    pub retired: bool,
    pub creature: bool,
    pub guards: bool,
    pub act: Act,
    /// A blow (its three parts); else a cast, over so many seconds after its start.
    pub melee: bool,
    pub lasts: f32,
    /// The stance the game gives a body in each tick of it (`gm_core::sim::script_stances`).
    pub stances: Vec<u8>,
    /// What the hand that holds the weapon strikes with.
    pub primary: bool,
    /// The zone's own script of it, and the ability its chain goes on with.
    pub script: Option<vocab::Ability>,
    pub then: Option<String>,
}

/// What the two hands can hold at once, by the content's own words (`held` of items.toml).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hands {
    /// The props of what is held in one hand, beside which the other can hold something.
    pub one: Vec<String>,
    /// The props of what the left arm wears.
    pub left: Vec<String>,
}

/// What the hands can hold; nothing is known of it where the content is not whole.
pub fn hands(content: &Path) -> Hands {
    let looks = gm_content::looks::Looks::load_dir(content).unwrap_or_default();
    let of = |held: &str| {
        let all = looks.templates.iter().filter(|t| t.held == held);
        let mut keys: Vec<String> = all.filter_map(|t| t.model.clone()).collect();
        keys.sort();
        keys.dedup();
        keys
    };
    Hands {
        one: of("either"),
        left: of("left"),
    }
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
    let of = |key: &str| s.get(key).map(Item::texts).unwrap_or_default();
    let word = |key: &str| s.get(key).and_then(Item::text).unwrap_or("").to_string();
    let others = ["secondary_of", "spell_of", "essence_of"].map(of).concat();
    let yes = |key: &str| s.get(key).is_some_and(Item::yes);
    Ability {
        key: word("key"),
        name: word("name"),
        own: own.clone(),
        with: own.into_iter().chain(others).collect(),
        retired: yes("retired"),
        creature: yes("creature"),
        guards: word("slot") == "guard",
        primary: word("slot") == "primary",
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
    let mut all = abilities(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    // (What the game shows of each is told by the game: of a content that is not whole nothing.)
    match gm_content::load_dir(content, TickRate::COMBAT) {
        Ok(pack) => {
            for a in &mut all {
                let known = pack.abilities.iter().find(|d| d.key == a.key);
                a.stances = known.map_or(Vec::new(), |d| script_stances(&d.ability));
                a.script = known.map(|d| d.ability.clone());
                let then = a.script.as_ref().and_then(|s| s.chain);
                let then = then.and_then(|c| pack.abilities.get(usize::from(c.next)));
                a.then = then.map(|d| d.key.clone());
            }
        }
        Err(e) => log::warn!("what the game shows of an ability is not told: {e}"),
    }
    Ok(all)
}

impl Ability {
    pub fn kind(&self) -> Kind {
        if self.melee { Kind::Blow } else { Kind::Cast }
    }

    /// From when to when the game draws its blow or its cast, seconds; none: all of it.
    fn seen(&self) -> Option<Vec<(f32, f32)>> {
        if self.stances.is_empty() {
            return None;
        }
        let dt = TickRate::COMBAT.dt();
        let mut out: Vec<(f32, f32)> = Vec::new();
        for (tick, stance) in self.stances.iter().enumerate() {
            if !anim::acts(*stance) {
                continue;
            }
            let from = tick as f32 * dt;
            match out.last_mut() {
                Some(last) if (last.1 - from).abs() < dt * 0.5 => last.1 = from + dt,
                _ => out.push((from, from + dt)),
            }
        }
        Some(out)
    }

    /// Whether its blow or its cast is to be counted at all: not where the game draws the body's
    /// dash instead. (The count acts all of it.)
    pub fn is_shown(&self) -> bool {
        !self.stances.contains(&anim::DASH) || self.longest() >= FADE_SECS * 0.6
    }

    /// The longest that the game draws it for at once, seconds.
    fn longest(&self) -> f32 {
        let seen = self.seen().unwrap_or_default();
        seen.iter().fold(0.0f32, |most, (a, b)| most.max(b - a))
    }

    pub fn is_of(&self, weapon: &str) -> bool {
        !self.retired && !self.guards && self.with.iter().any(|w| w == weapon)
    }
}

/// What a weapon does as one player of it plays it: a movement of the table or a recorded one.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub player: Player,
    /// The movement, by its place among the set's, and its name in the table; none and
    /// nothing: a recorded one.
    pub path: Option<usize>,
    pub name: String,
    /// The recorded movement under it, that gives the legs and the times, by its place among
    /// the set's; none: the body's own pose (a guard without a row).
    pub clip: Option<usize>,
    /// The one that gives the hips and the legs instead.
    pub legs: Option<usize>,
    /// The ability the set is asked by (one of nobody's for a movement nobody plays).
    pub ability: Option<String>,
    pub act: Act,
    /// Seconds from its start: where the clip is on the path's last moment, and where the
    /// game leaves it (a cast ends as it lands).
    pub end: f32,
    pub stop: f32,
    /// From when to when the game shows it, seconds.
    pub seen: Vec<(f32, f32)>,
    /// What the game shows of the ability instead, where that is nothing of this movement.
    pub hidden: Option<Hidden>,
}

/// Why a movement is not seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hidden {
    /// The body dashes while the ability goes on, and the game draws the dash; for so many
    /// seconds beside it, it draws this.
    Dash(f32),
    /// It is shown for so many seconds, and over before a body has come to it from what it did.
    Short(f32),
}

impl Hidden {
    pub fn words(self) -> String {
        match self {
            Hidden::Dash(0.0) => "the game never shows it: the body dashes meanwhile".into(),
            Hidden::Dash(secs) => format!(
                "the body dashes meanwhile, and the game shows this for {secs:.2} s: too short to \
                 be seen"
            ),
            Hidden::Short(secs) => {
                format!("the game shows it for {secs:.2} s: too short to be seen")
            }
        }
    }
}

/// How far a search for a moment's second goes at the least, seconds, and in how many halvings.
/// (A clip that is longer is searched to its end: a filmed one lasts up to twenty.)
const LONGEST: f32 = 8.0;
const HALVINGS: usize = 26;

impl Move {
    /// What the body is doing `t` seconds after the start, and since when.
    pub fn state(&self, t: f32) -> (u8, f32) {
        let a = self.act;
        match (self.player.kind, t) {
            (Kind::Cast, _) => (anim::CAST, t),
            (Kind::Guard, _) => (anim::GUARD, t),
            (Kind::Blow, t) if t < a.windup => (anim::WINDUP, t),
            (Kind::Blow, t) if t < a.windup + a.active => (anim::SWING, t - a.windup),
            (Kind::Blow, t) => (anim::RECOVER, t - a.windup - a.active),
        }
    }

    /// The times the game knows of it: a guard has none.
    pub fn timed(&self) -> Option<Act> {
        (self.player.kind != Kind::Guard).then_some(self.act)
    }

    /// The path's moment `t` seconds after the start, 0 to 3.
    pub fn moment(&self, clip: &Clip, t: f32) -> f32 {
        let (state, t) = self.state(t);
        phase(clip, clip_seconds(clip, state, t, self.timed()))
    }

    /// The second of a moment: the first at which it is reached.
    pub fn second(&self, clip: &Clip, moment: f32) -> f32 {
        if self.player.kind == Kind::Guard {
            // (It is raised, and then drifts between the moments 1 and 2 as long as it lasts.)
            let up = clip.mark(clip.strike).unwrap_or(clip.seconds());
            let to = clip.mark(clip.rest).unwrap_or(up).max(up);
            let held = (moment.min(LAST_OF_A_GUARD) - 1.0).max(0.0);
            return up * moment.clamp(0.0, 1.0) + (to - up) * held / HOLD_RATE;
        }
        let whole = self.act.windup + self.act.active + self.act.recover + clip.seconds();
        let (mut before, mut there) = (0.0, LONGEST.max(whole));
        for _ in 0..HALVINGS {
            let middle = (before + there) * 0.5;
            match self.moment(clip, middle) >= moment {
                true => there = middle,
                false => before = middle,
            }
        }
        if moment <= 0.0 { 0.0 } else { there }
    }
}

/// The moment a guard comes to and turns back from.
pub const LAST_OF_A_GUARD: f32 = 2.0;

/// What a weapon's players are found by.
pub struct Asked<'a> {
    pub set: &'a ClipSet,
    /// The paths' names, by their place in the set.
    pub names: &'a [String],
    pub abilities: &'a [Ability],
    pub weapon: &'a str,
    pub hold: &'a str,
    /// What the two hands hold (`gm_model::clips::hold`).
    pub hands: (u8, u8),
}

impl Asked<'_> {
    /// How the set is asked for what a player plays.
    pub fn motion<'m>(&'m self, ability: Option<&'m str>, act: Option<Act>) -> Motion<'m> {
        Motion {
            clips: Some(self.set),
            hold: self.hands.0,
            off: self.hands.1,
            act,
            ability,
            ..Motion::NONE
        }
    }

    pub fn known(&self, key: &str) -> Option<&Ability> {
        self.abilities.iter().find(|a| a.key == key)
    }

    /// The row a player plays today.
    pub fn row(&self, player: &Player) -> Option<&Play> {
        let own = player.ability().and_then(|key| self.known(key));
        let loose = match &player.who {
            Who::Nobody(path) => Some(nobody(path)),
            _ => None,
        };
        let key = own.map(|a| a.key.as_str()).or(loose.as_deref());
        let act = own.filter(|a| !a.guards).map(|a| a.act);
        row_of(self.set, player.kind.state(), &self.motion(key, act))
    }

    pub fn played(&self, player: &Player) -> Move {
        let row = self.row(player);
        let of = |i: Option<u16>| i.map(usize::from).filter(|i| *i < self.set.clips.len());
        let clip = of(row.map(|r| r.clip));
        let path = (row.map(|r| usize::from(r.path))).filter(|p| *p < self.set.blows.len());
        let own = player.ability().and_then(|key| self.known(key));
        let recorded = clip.map(|i| &self.set.clips[i]);
        let mut made = Move {
            path,
            name: path.map_or(String::new(), |p| self.names[p].clone()),
            clip,
            legs: of(row.map(|r| r.legs)),
            ability: match &player.who {
                Who::Ability(key) => Some(key.clone()),
                Who::Hold(_) => None,
                Who::Nobody(path) => Some(nobody(path)),
            },
            act: own.map_or_else(|| recorded.map_or(Act::default(), own_times), |a| a.act),
            player: player.clone(),
            end: super::desk::HELD,
            stop: super::desk::HELD,
            seen: vec![(0.0, super::desk::HELD)],
            hidden: None,
        };
        let Some(clip) = recorded else { return made };
        let act = made.act;
        (made.end, made.stop) = match (player.kind, own) {
            (Kind::Guard, _) => {
                let up = made.second(clip, LAST_OF_A_GUARD);
                (up, up)
            }
            (Kind::Blow, _) => {
                // (A way back that is longer than it was recorded: the body has come to its end
                // and stands there until the skill is over.)
                let whole = act.windup + act.active + act.recover;
                (made.second(clip, PHASES - 1e-3).max(whole), whole)
            }
            (Kind::Cast, Some(a)) => {
                let end = made.second(clip, PHASES - 1e-3);
                let lasts = a.lasts.max(act.windup) + TickRate::COMBAT.dt();
                (end, end.min(lasts))
            }
            (Kind::Cast, None) => {
                let end = made.second(clip, PHASES - 1e-3);
                (end, end)
            }
        };
        made.seen = vec![(0.0, made.stop)];
        let own = own.filter(|_| player.kind != Kind::Guard);
        if let Some(mut seen) = own.and_then(Ability::seen) {
            seen.retain(|(from, _)| *from < made.end);
            seen.iter_mut().for_each(|(_, to)| *to = to.min(made.end));
            // (A stance is faded to: what is over about when a body is half on its way to it was
            // never on the screen.)
            let longest = seen.iter().fold(0.0f32, |most, (a, b)| most.max(b - a));
            if longest < FADE_SECS * 0.6 {
                let dashes = own.is_some_and(|a| a.stances.contains(&anim::DASH));
                made.hidden = Some(match dashes {
                    true => Hidden::Dash(longest),
                    false => Hidden::Short(longest),
                });
                // (Here it can be looked at all the same, from its start to its end.)
                (made.seen, made.stop) = (Vec::new(), made.end);
            } else {
                made.stop = seen.last().map_or(made.stop, |(_, to)| *to);
                made.seen = seen;
            }
        }
        made
    }

    /// Everything the weapon does: its own abilities first, then those it is the second move or
    /// the spell of, then what its hold plays for the rest.
    pub fn all(&self) -> Vec<Player> {
        let of = |a: &&Ability| a.is_of(self.weapon);
        let mut mine: Vec<&Ability> = self.abilities.iter().filter(of).collect();
        mine.sort_by_key(|a| a.own.as_deref() != Some(self.weapon));
        let abilities = mine.iter().map(|a| Player {
            who: Who::Ability(a.key.clone()),
            kind: a.kind(),
        });
        let plain = [Kind::Blow, Kind::Cast, Kind::Guard].map(|kind| Player {
            who: Who::Hold(self.hold.to_string()),
            kind,
        });
        // (No plain blow of what the left arm wears, nor of a hold that never strikes one.)
        let worn = self.hands.1 != hold::EMPTY;
        let strikes = |p: &Player| !worn && self.row(p).is_some();
        let plain = plain
            .into_iter()
            .filter(|p| p.kind != Kind::Blow || strikes(p));
        abilities.chain(plain).collect()
    }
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
