//! A skill's five numbers: how long its blow winds up, cuts and comes back, how long it cools
//! down and how hard it hits; what that is in a fight, roughly; and the table they are kept in
//! (`my-skills.toml`, beside his two others), which nothing reads but the bench. The game's own
//! are `abilities.toml`'s: they are not written here.

use std::collections::BTreeMap;

use gm_core::build::{script_commit, script_duration};
use gm_core::sim::script_stances;
use gm_core::tick::TickRate;
use gm_core::vocab::{MeleeArc, Verb};
use gm_model::anim::Act;

use super::desk::{Desk, Param};
use super::moves::Ability;
use super::own::Line;
use super::panel::words_of;
use super::plays::{Kind, Player, Who};
use super::toml::{self, Item};
use super::whose::listed;

const RATE: TickRate = TickRate::COMBAT;
/// The server's step, seconds.
pub const TICK: f32 = 1.0 / 64.0;

/// The numbers' places: the times and the cooldown in the server's steps, the damage of a hit.
pub const WINDUP: usize = 0;
pub const CUT: usize = 1;
pub const AFTER: usize = 2;
pub const COOLDOWN: usize = 3;
pub const DAMAGE: usize = 4;

/// What they are called in the table: as `abilities.toml` calls them.
const KEYS: [&str; 5] = [
    "windup_ms",
    "active_ms",
    "recovery_ms",
    "cooldown_ms",
    "damage",
];

/// The most of each.
pub const MOST: [u32; 5] = [128, 64, 128, 64 * 60, 999];

pub type Numbers = [u32; 5];

/// What was set of a skill: none where the game's own stands.
pub type Change = [Option<u32>; 5];

const HEAD: &str = "\
# What was set of the skills in the pose bench (docs/LOOK.md 6.9): of each skill, only what is not
# as in the game, under the names abilities.toml has. The game does not read this file.
";

/// The table's rows; and a sentence for each number that is not as it stands there.
pub fn read(text: &str) -> Result<(BTreeMap<String, Change>, Vec<String>), String> {
    let (mut out, mut mended) = (BTreeMap::new(), Vec::new());
    for s in toml::read(text)? {
        let [name] = s.path.as_slice() else {
            if s.path.is_empty() && s.entries.is_empty() {
                continue;
            }
            return Err(format!("[{}] is no row of this table", s.path.join(".")));
        };
        let mut row: Change = [None; 5];
        for (key, item) in &s.entries {
            let bad = || format!("[{name}]: {key} is none of a skill's numbers");
            let i = KEYS.iter().position(|k| k == key).ok_or_else(bad)?;
            let v = Item::num(item).filter(|v| v.is_finite());
            let v = v
                .ok_or_else(|| format!("[{name}]: {key} is a number"))?
                .max(0.0) as u32;
            let whole = if i == DAMAGE { v } else { RATE.ms_to_ticks(v) };
            let kept = whole.clamp(1, MOST[i]);
            if kept != whole {
                mended.push(format!(
                    "{}: {key} = {v} is more or less than the bench can set, and is taken as {}",
                    words_of(name),
                    written_as(i, kept)
                ));
            }
            row[i] = Some(kept);
        }
        if out.insert(name.clone(), row).is_some() {
            return Err(format!("[{name}] is written twice"));
        }
    }
    Ok((out, mended))
}

/// A number as the table has it: a time in the milliseconds that the server makes the same
/// steps of.
fn written_as(i: usize, v: u32) -> u32 {
    if i == DAMAGE { v } else { RATE.ticks_to_ms(v) }
}

pub fn written(rows: &BTreeMap<String, Change>) -> String {
    let mut out = HEAD.to_string();
    for (name, row) in rows {
        out += &format!("\n[{name}]\n");
        for (i, v) in row.iter().enumerate() {
            if let Some(v) = v {
                out += &format!("{} = {}\n", KEYS[i], written_as(i, *v));
            }
        }
    }
    out
}

impl Ability {
    fn arc(&self) -> Option<&MeleeArc> {
        match &self.script.as_ref()?.steps.first()?.verb {
            Verb::MeleeArc(arc) => Some(arc),
            _ => None,
        }
    }

    /// The five numbers of a blow; a cast has none here.
    pub fn numbers(&self) -> Option<Numbers> {
        let arc = self.arc()?;
        let cooldown = self.script.as_ref()?.cooldown.ticks;
        let t = arc.timing;
        let damage = u32::from(arc.damage.amount);
        Some([t.windup, t.active, t.recovery, cooldown, damage])
    }

    /// The same skill with other numbers: its script, and what the bench knows by it.
    fn with(&self, change: &Change) -> Ability {
        let mut out = self.clone();
        let Some(script) = &mut out.script else {
            return out;
        };
        let cooldown = change[COOLDOWN].unwrap_or(script.cooldown.ticks);
        let Some(Verb::MeleeArc(arc)) = script.steps.first_mut().map(|s| &mut s.verb) else {
            return out;
        };
        let t = &mut arc.timing;
        for (to, v) in [&mut t.windup, &mut t.active, &mut t.recovery]
            .into_iter()
            .zip(change)
        {
            *to = v.unwrap_or(*to);
        }
        if let Some(v) = change[DAMAGE] {
            arc.damage.amount = v as u16;
        }
        script.cooldown.ticks = cooldown;
        out.act = Act::of(script, RATE.dt());
        out.stances = script_stances(script);
        out
    }

    /// What a use of it does to one target whom all of it hits.
    fn hits_for(&self) -> u32 {
        let steps = self.script.iter().flat_map(|s| &s.steps);
        let of = |verb: &Verb| match verb {
            Verb::MeleeArc(arc) => u32::from(arc.damage.amount),
            Verb::Projectile(p) => u32::from(p.damage.amount) * u32::from(p.count.max(1)),
            _ => 0,
        };
        steps.map(|s| of(&s.verb)).sum()
    }
}

/// The game's skills with what was set of them.
pub fn laid(game: &[Ability], rows: &BTreeMap<String, Change>) -> Vec<Ability> {
    let of = |a: &Ability| {
        rows.get(&a.key)
            .map_or_else(|| a.clone(), |row| a.with(row))
    };
    game.iter().map(of).collect()
}

/// What a skill is in a fight, struck again as soon as the server lets it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fight {
    /// The skill it begins with and those of its chain, by their places.
    pub stages: Vec<usize>,
    /// The server's steps from its first blow to its first blow again.
    pub steps: u32,
    /// The damage of all of them.
    pub damage: u32,
}

impl Fight {
    /// The server's own rule (`gm_core::sim::mover`): the cooldown runs from the press. While a
    /// script runs nothing else begins, and a step takes the press before it ends the script, so
    /// the next blow begins one step after the last one's end at the soonest. A chain's next blow
    /// cuts the recovery short: it begins as soon as the cut is through.
    pub fn of(all: &[Ability], key: &str) -> Option<Fight> {
        let place = |key: &str| all.iter().position(|a| a.key == key);
        let mut first = place(key)?;
        for _ in 0..LINKS {
            let before = |a: &Ability| a.then.as_deref() == Some(&all[first].key);
            match all.iter().position(before) {
                Some(i) if i != first => first = i,
                _ => break,
            }
        }
        let mut stages = vec![first];
        while let Some(next) = all[stages[stages.len() - 1]]
            .then
            .as_deref()
            .and_then(place)
            && !stages.contains(&next)
            && stages.len() < LINKS
        {
            stages.push(next);
        }
        let (mut steps, mut waits, mut damage) = (0, 0, 0);
        for (n, i) in stages.iter().enumerate() {
            let script = all[*i].script.as_ref()?;
            steps += match n + 1 == stages.len() {
                true => script_duration(script) + 1,
                false => script_commit(script),
            };
            waits = waits.max(script.cooldown.ticks);
            damage += all[*i].hits_for();
        }
        Some(Fight {
            stages,
            steps: steps.max(waits),
            damage,
        })
    }

    pub fn blows_a_minute(&self) -> f32 {
        60.0 * self.stages.len() as f32 / (self.steps as f32 * TICK)
    }

    pub fn damage_a_second(&self) -> f32 {
        self.damage as f32 / (self.steps as f32 * TICK)
    }

    fn words(&self) -> String {
        format!(
            "{:.0} blows a minute, {:.1} damage a second",
            self.blows_a_minute(),
            self.damage_a_second()
        )
    }
}

/// The most blows a chain is followed for.
const LINKS: usize = 8;

/// A share of the way from the game's times to the film's, as it was set, and what it gave.
#[derive(Clone, Debug, PartialEq)]
pub struct Shared {
    key: String,
    percent: f32,
    gave: [u32; 3],
}

/// A weapon's own strike in the list of all: the game's, and as it is set where that is other.
pub struct Strike {
    pub player: Player,
    pub weapon: String,
    pub name: String,
    pub game: Fight,
    pub his: Option<Fight>,
}

fn times(n: Numbers) -> [u32; 3] {
    [n[WINDUP], n[CUT], n[AFTER]]
}

fn place_of(param: Param) -> Option<usize> {
    Some(match param {
        Param::Windup => WINDUP,
        Param::Cut => CUT,
        Param::After => AFTER,
        Param::Cooldown => COOLDOWN,
        Param::Damage => DAMAGE,
        _ => return None,
    })
}

/// The skill whose blow is on the screen, and its numbers.
impl Desk {
    /// What is looked at is a blow: it lasts as long as its skill says.
    pub fn is_a_blow(&self) -> bool {
        self.strikes().is_some_and(|m| m.player.kind == Kind::Blow)
    }

    /// Its speed is on the screen, and not its moments.
    pub fn sets_speed(&self) -> bool {
        self.tempo && self.is_a_blow()
    }

    pub fn show_speed(&mut self, on: bool) {
        self.tempo = on;
        if !self.params().contains(&self.param) {
            self.param = self.params().first().copied().unwrap_or(Param::Forward);
        }
    }

    /// The skill whose blow is looked at; none of a hold's plain blow, nor of a movement that
    /// nobody plays.
    pub(super) fn skill(&self) -> Option<&Ability> {
        let m = self.strikes().filter(|m| m.player.kind == Kind::Blow)?;
        let key = m.player.ability()?;
        let known = self.abilities.iter().find(|a| a.key == key);
        known.filter(|a| a.numbers().is_some())
    }

    /// The same as the game has it.
    fn skill_in_game(&self) -> Option<&Ability> {
        let key = &self.skill()?.key;
        self.game_abilities.iter().find(|a| a.key == *key)
    }

    /// His own three times of the film that is beside it, seconds.
    pub fn filmed_times(&self) -> Option<[f32; 3]> {
        self.skill()?;
        let take = &self.filmed()?.take;
        let [a, b, c, d] = take.moments.map(|m| m as f32 / take.fps);
        Some([b - a, c - b, d - c])
    }

    /// The same in the server's steps, as near as they go.
    fn filmed_steps(&self) -> Option<[u32; 3]> {
        let mut i = 0;
        Some(self.filmed_times()?.map(|secs| {
            i += 1;
            ((secs / TICK).round() as u32).clamp(1, MOST[i - 1])
        }))
    }

    /// The numbers of the skill that is looked at.
    pub fn speed_params(&self) -> &'static [Param] {
        const ALL: [Param; 6] = [
            Param::Windup,
            Param::Cut,
            Param::After,
            Param::Share,
            Param::Damage,
            Param::Cooldown,
        ];
        const ALONE: [Param; 5] = [
            Param::Windup,
            Param::Cut,
            Param::After,
            Param::Damage,
            Param::Cooldown,
        ];
        match (self.skill(), self.filmed_times()) {
            (None, _) => &[],
            (_, Some(_)) => &ALL,
            _ => &ALONE,
        }
    }

    /// A number of the skill as it is shown: seconds, damage, or the share in hundredths.
    pub(super) fn get_of_skill(&self, param: Param) -> Option<f32> {
        let now = self.skill()?.numbers()?;
        if param == Param::Share {
            return self.share(times(now));
        }
        Some(shown(place_of(param)?, now[place_of(param)?]))
    }

    /// How far the times are from the game's to the film's: as it was set, or by the whole blow.
    fn share(&self, now: [u32; 3]) -> Option<f32> {
        let (skill, film) = (self.skill_in_game()?, self.filmed_steps()?);
        let game = times(skill.numbers()?);
        let set = self.shared.as_ref();
        if let Some(set) = set.filter(|s| s.key == skill.key && s.gave == now) {
            return Some(set.percent);
        }
        let sum = |t: [u32; 3]| t.iter().sum::<u32>() as f32;
        let (from, to) = (sum(game), sum(film));
        let on = if to == from {
            0.0
        } else {
            (sum(now) - from) / (to - from)
        };
        Some((on * 100.0).round().clamp(0.0, 100.0))
    }

    /// The ends of a number's slider: with room for the game's own and for what is set.
    pub(super) fn whole_of_skill(&self, param: Param) -> (f32, f32) {
        let (lo, hi) = param.shown().range;
        let Some(i) = place_of(param) else {
            return (lo, hi);
        };
        let of = |a: Option<&Ability>| a.and_then(Ability::numbers).map_or(0, |n| n[i]);
        let game = of(self.skill_in_game());
        // (Past the game's own there is always room for as much again.)
        let most = (game * 2).max(of(self.skill())).min(MOST[i]);
        (lo, hi.max(shown(i, most)))
    }

    pub(super) fn set_of_skill(&mut self, param: Param, value: f32) {
        let Some(now) = self.skill().and_then(Ability::numbers) else {
            return;
        };
        if param == Param::Share {
            return self.set_share(value);
        }
        let Some(i) = place_of(param) else { return };
        let v = if i == DAMAGE { value } else { value / TICK };
        let mut next = now;
        next[i] = (v.round().max(1.0) as u32).min(MOST[i]);
        if next != now {
            self.remember(param);
            self.put_numbers(next);
        }
    }

    fn set_share(&mut self, percent: f32) {
        let game = self.skill_in_game().and_then(Ability::numbers);
        let now = self.skill().and_then(Ability::numbers);
        let (Some(game), Some(now), Some(film)) = (game, now, self.filmed_steps()) else {
            return;
        };
        let percent = percent.clamp(0.0, 100.0);
        let mut next = now;
        for (i, film) in film.iter().enumerate() {
            let (from, to) = (game[i] as f32, *film as f32);
            next[i] = (from + (to - from) * percent / 100.0).round().max(1.0) as u32;
        }
        let key = self.skill().map(|a| a.key.clone()).unwrap_or_default();
        if next != now {
            self.remember(Param::Share);
            self.put_numbers(next);
        }
        self.shared = Some(Shared {
            key,
            percent,
            gave: times(next),
        });
    }

    /// The skill has these numbers from here on; one that is the game's is not his.
    fn put_numbers(&mut self, next: Numbers) {
        let Some((key, game)) = self
            .skill_in_game()
            .and_then(|a| Some((a.key.clone(), a.numbers()?)))
        else {
            return;
        };
        let mut row: Change = next.map(Some);
        for (v, game) in row.iter_mut().zip(game) {
            v.take_if(|v| *v == game);
        }
        let rows = &mut self.table.rows.skills;
        match row == [None; 5] {
            true => _ = rows.remove(&key),
            false => _ = rows.insert(key, row),
        }
        self.changed();
    }

    /// His own times of the film for the skill.
    pub fn as_filmed(&mut self) {
        // (A press is a step of its own, whatever was pulled before it.)
        self.let_go();
        self.set_share(100.0);
        self.let_go();
    }

    /// All five numbers the game's again.
    pub fn as_in_the_game(&mut self) {
        let game = self.skill_in_game().and_then(Ability::numbers);
        if let Some(game) = game.filter(|_| self.is_set()) {
            self.keep();
            self.put_numbers(game);
        }
    }

    /// Whether anything of the skill is not the game's.
    pub fn is_set(&self) -> bool {
        let key = self.skill().map(|a| &a.key);
        key.is_some_and(|key| self.table.rows.skills.contains_key(key))
    }

    /// The damage that gives the game's damage a second at the times and the cooldown it has now.
    pub fn keep_the_second(&mut self) {
        let Some((mut next, damage)) = self.damage_to_keep() else {
            return;
        };
        let kept = damage.round().clamp(1.0, MOST[DAMAGE] as f32) as u32;
        if next[DAMAGE] != kept {
            next[DAMAGE] = kept;
            self.keep();
            self.put_numbers(next);
        }
        self.param = Param::Damage;
        let left = (damage - kept as f32).abs() > 0.5 + 1e-3;
        let words = match left {
            true => format!("It would take {damage:.0} damage a hit: {kept} is as near as it goes"),
            false => format!(
                "Damage is {kept} (it would be {damage:.1}, and the server has whole numbers)"
            ),
        };
        self.say(words, left);
    }

    /// The numbers as they are, and the damage a hit they would need.
    fn damage_to_keep(&self) -> Option<(Numbers, f32)> {
        let key = &self.skill()?.key;
        let now = self.skill()?.numbers()?;
        let game = Fight::of(&self.game_abilities, key)?;
        let his = Fight::of(&self.abilities, key)?;
        let others = (his.damage - now[DAMAGE]) as f32;
        let all = game.damage_a_second() * his.steps as f32 * TICK;
        Some((now, all - others))
    }
}

/// A number of a skill as it is shown.
pub fn shown(i: usize, v: u32) -> f32 {
    if i == DAMAGE {
        v as f32
    } else {
        v as f32 * TICK
    }
}

/// What the screen says of it.
impl Desk {
    /// Whose numbers they are: over them, and under that who has others.
    pub fn whose_speed(&self) -> (String, String) {
        let Some(skill) = self.skill() else {
            let words = "A plain blow has no speed of its own: each weapon's strike has. Pick one \
                         with For, over the bodies.";
            return ("No skill's".into(), words.into());
        };
        if skill.own.as_deref() != Some(&self.weapon) {
            let words = match skill.with.is_empty() {
                true => "The same in the hands of every weapon.",
                false => "Every skill has its own numbers: only this one's change.",
            };
            return (skill.name.clone(), words.into());
        }
        let strikes = |w: &String| {
            let own = |a: &Ability| a.own.as_ref() == Some(w) && !a.retired;
            *w != self.weapon && self.abilities.iter().any(own)
        };
        let others: Vec<String> = self.weapons().into_iter().filter(strikes).collect();
        let words = match others.len() {
            0 => "No other weapon has it.".into(),
            1 => format!("{} has its own.", super::whose::capital(&listed(&others))),
            2..=4 => format!("{} have theirs.", super::whose::capital(&listed(&others))),
            _ => format!("The other weapons of {} have theirs.", self.hold),
        };
        (format!("{}'s own strike", words_of(&self.weapon)), words)
    }

    /// Under a number: the game's, and the film's.
    pub fn beside_number(&self, param: Param) -> String {
        if param == Param::Share {
            return "0% as in the game, 100% as filmed".into();
        }
        let game = self.skill_in_game().and_then(Ability::numbers);
        let (Some(i), Some(game)) = (place_of(param), game) else {
            return String::new();
        };
        let said = |v: f32| match i {
            DAMAGE => format!("{v:.0}"),
            _ => format!("{v:.2} s"),
        };
        let film = self.filmed_times().and_then(|t| t.get(i).copied());
        let film = film.map_or(String::new(), |v| format!(", filmed {}", said(v)));
        format!("in the game {}{film}", said(shown(i, game[i])))
    }

    /// The fight in one line: as the game has it, and as it is set.
    pub fn says_the_fight(&self) -> String {
        let Some(key) = self.skill().map(|a| &a.key) else {
            return String::new();
        };
        let of = |all: &[Ability]| Fight::of(all, key);
        let (Some(game), Some(his)) = (of(&self.game_abilities), of(&self.abilities)) else {
            return String::new();
        };
        let name = &self.abilities[his.stages[0]].name;
        let chain = match his.stages.len() {
            1 => String::new(),
            2 => " and the blow after it".into(),
            n => format!(" and the {} blows after it", n - 1),
        };
        match his == game {
            true => format!("{name}{chain}: {}, as in the game", game.words()),
            false => format!("{name}{chain}: {} -> {}", game.words(), his.words()),
        }
    }

    /// A blow that is longer than its cooldown, said.
    pub fn says_it_waits(&self) -> Option<String> {
        let [a, b, c, cooldown, _] = self.skill()?.numbers()?;
        let blow = a + b + c;
        (cooldown < blow).then(|| {
            format!(
                "The cooldown ({:.2} s) is shorter than the blow ({:.2} s): the next one waits for \
                 its end.",
                cooldown as f32 * TICK,
                blow as f32 * TICK
            )
        })
    }

    /// Where the way back is longer than what was recorded of it: the game plays that no slower
    /// (`gm_model::anim::clip_seconds`), and the body stands for the rest.
    pub fn stands_still(&self) -> Option<String> {
        self.skill()?;
        let (m, clip) = self.clip()?;
        let back = clip.seconds() - clip.mark(clip.rest)?;
        let rest = m.act.recover - back;
        (rest > TICK).then(|| {
            let film = match self.filmed() {
                Some(_) => " The film keeps with it.",
                None => "",
            };
            format!(
                "The game plays this way back in {back:.2} s at the slowest, then the body stands \
                 still for {rest:.2} s.{film}"
            )
        })
    }

    /// The times of some skill are his, by which the build's count goes too.
    pub(super) fn has_his_times(&self) -> bool {
        let mut rows = self.table.rows.skills.values();
        rows.any(|row| row[..COOLDOWN].iter().any(Option::is_some))
    }

    /// Every weapon's own strike, the most damage a second first.
    pub fn every_strike(&self) -> Vec<Strike> {
        let mut out = Vec::new();
        for a in self.abilities.iter().filter(|a| a.primary && !a.retired) {
            let Some(weapon) = a.own.clone() else {
                continue;
            };
            let of = |all: &[Ability]| Fight::of(all, &a.key);
            let (Some(game), Some(his)) = (of(&self.game_abilities), of(&self.abilities)) else {
                continue;
            };
            out.push(Strike {
                player: Player {
                    who: Who::Ability(a.key.clone()),
                    kind: a.kind(),
                },
                weapon,
                name: a.name.clone(),
                his: (his != game).then_some(his),
                game,
            });
        }
        let second = |s: &Strike| s.his.as_ref().unwrap_or(&s.game).damage_a_second();
        out.sort_by(|a, b| second(b).total_cmp(&second(a)));
        out
    }

    /// The same as the list shows it: the strike and its weapon, then the game's blows a minute,
    /// damage a hit and damage a second, then his.
    pub fn strikes_listed(&self, narrowed: &str) -> Vec<Line<Player, 8>> {
        let three = |f: &Fight| {
            let hit = f.damage as f32 / f.stages.len() as f32;
            let hit = format!("{hit:.1}");
            [
                format!("{:.0}", f.blows_a_minute()),
                hit.trim_end_matches(".0").to_string(),
                format!("{:.1}", f.damage_a_second()),
            ]
        };
        let line = |s: Strike| {
            let [a, b, c] = three(&s.game);
            let [d, e, f] = s.his.as_ref().map_or(Default::default(), three);
            let chain = match s.game.stages.len() {
                1 => String::new(),
                n => format!(", {n} blows in a row"),
            };
            Line {
                cells: [
                    format!("{}{chain}", s.name),
                    words_of(&s.weapon),
                    a,
                    b,
                    c,
                    d,
                    e,
                    f,
                ],
                pick: s.player,
            }
        };
        let mut lines: Vec<_> = self.every_strike().into_iter().map(line).collect();
        lines.retain(|l| super::own::fits(narrowed, &l.cells));
        lines
    }
}
