//! What the game's build says of the table as it is now: not a guess at it, but its own count
//! (`gm_content::held`: every weapon on the twelve bodies, standing and running, in every stance;
//! `gm-tools content build` refuses a table by the same one). It takes seconds, so it runs beside
//! the frames, on half the cores, and begins once a change has settled; until it is back the
//! bench says that it is being asked, and nothing else. What a change does not touch is not
//! counted again. What the build does not act of his movements ([`super::beside`]) is counted
//! after it by the same code, and is a word of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use gm_content::held::count::{self, Row};
use gm_content::held::{Over, Weapon, World, ceilings, over};
use gm_core::tick::TickRate;
use gm_model::anim::Act;
use gm_model::blow::Blow;
use gm_model::clips::{ClipSet, NONE, Play, hold};
use gm_model::grip::Grip;

use super::beside::{self, Ways};
use super::bodies::GRAZE;
use super::desk::{Desk, What};
use super::moves::Ability;
use super::panel::words_of;
use super::plays::Player;
use super::watched;

/// So long after the last change the count begins, seconds: a slider that is pulled is one.
const SETTLED: f32 = 0.25;

/// The world the count is of, once it is read: the bodies, the weapons, the content's words.
type Read = Arc<OnceLock<Result<Arc<World>, String>>>;

/// What is counted together: a weapon as the build counts it (by its place), or with a player
/// of his movement that the build does not act.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Of {
    Build(usize),
    Beside(Player, usize),
}

/// Everything of a set that a count goes by: where this is the same, so is the count.
#[derive(Clone, Debug, PartialEq)]
struct GoesBy {
    grips: [Option<Grip>; 2],
    plays: Vec<(Play, Option<String>, Option<Blow>)>,
    /// What it acts, and how long each part of that lasts.
    acts: Vec<(String, Act)>,
    ways: Option<Ways>,
}

/// A weapon in its stances: all of the build's, or those of some ways alone.
struct Job {
    of: Of,
    weapon: Weapon,
    ways: Option<Ways>,
}

impl Job {
    fn goes_by(&self, set: &ClipSet) -> GoesBy {
        let w = &self.weapon;
        let off = w.off.as_deref();
        let held = [
            hold::ANY,
            hold::EMPTY,
            hold::OTHER,
            set.hold_of(&w.right),
            off.map_or(hold::EMPTY, |k| set.hold_of(k)),
        ];
        let plays = set.plays.iter().filter_map(|p| {
            let ability = set.abilities.get(usize::from(p.ability));
            let acts = ability.is_none_or(|key| w.acts.iter().any(|(k, _)| k == key));
            let mine = held.contains(&p.hold) && acts && p.model == NONE;
            // (A row's own places in the lists say nothing: what they lead to does.)
            let row = Play {
                ability: 0,
                path: 0,
                ..*p
            };
            let blow = set.blows.get(usize::from(p.path)).cloned();
            mine.then(|| (row, ability.cloned(), blow))
        });
        GoesBy {
            grips: [
                set.grip_of(&w.right).copied(),
                off.and_then(|k| set.grip_of(k)).copied(),
            ],
            plays: plays.collect(),
            acts: (w.acts.iter())
                .map(|(k, a)| (k.clone(), Act::of(a, TickRate::COMBAT.dt())))
                .collect(),
            ways: self.ways.clone(),
        }
    }

    /// How many stances it has on one body. (Which there are is the weapon's; how long they
    /// last is the body's.)
    fn stances(&self, world: &World) -> usize {
        beside::stances(world, &world.bodies[0], &self.weapon, self.ways.as_ref()).len()
    }
}

/// A frame count that is too high, where most of it is, and (beside the build's own) of whom.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub over: Over,
    pub body: String,
    pub stance: String,
    pub who: Option<Player>,
}

/// Something that is being counted: what it goes by, how many rows it has, and those that came.
struct Asked {
    of: Of,
    by: GoesBy,
    whole: usize,
    rows: Vec<Row>,
}

/// A count that runs: its jobs, by their places, and what has come back.
struct Run {
    stop: Arc<AtomicBool>,
    back: Receiver<Result<(usize, Row), String>>,
    asked: BTreeMap<usize, Asked>,
    /// Of the build's and of what is beside it: the rows that came, and all.
    came: [(usize, usize); 2],
    began: Instant,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Which of the two words a count belongs to.
fn part(of: &Of) -> usize {
    usize::from(matches!(of, Of::Beside(..)))
}

/// What the build says; and what the same count says of what the build does not act.
#[derive(Clone, Debug, PartialEq)]
pub enum Word {
    /// It is being asked: how much of the answer is there, of 1.
    Asked(f32),
    Takes,
    Refuses(Vec<Refused>),
    /// It cannot be asked here, and why.
    Nobody(String),
    /// It was asked and did not come to its end, and why.
    Broke(String),
}

/// The rows as they are, whose words they are in, and what is looked at.
pub struct Rows<'a> {
    pub set: &'a ClipSet,
    pub holds: &'a [String],
    pub abilities: &'a [Ability],
    /// The weapon whose answer is wanted first.
    pub first: &'a str,
}

/// The build, asked.
#[derive(Default)]
pub struct Build {
    world: Read,
    /// The last word on each count, and for what it was given.
    known: BTreeMap<Of, (GoesBy, Vec<Refused>)>,
    /// What of his the build does not act, as the rows were when it was last asked.
    beside: Vec<Of>,
    run: Option<Run>,
    /// What the rows are now has an answer in `known`: the build's, and all that is beside it.
    answered: [bool; 2],
    /// Since when nothing was changed; none: it was asked since.
    settles: Option<f32>,
    /// Why a count did not finish. (A thread of it may hold what the next one needs: there is
    /// none until the bench is started again.)
    broke: Option<String>,
    /// The abilities that were looked at with weapons the game does not have them with.
    looked: BTreeSet<(String, String)>,
}

impl Build {
    /// The world read from a content and its bundle, beside the frames.
    pub fn of(content: &Path, built: &Path) -> Build {
        let (content, built) = (content.to_path_buf(), built.to_path_buf());
        let build = Build::default();
        let (world, broke) = (build.world.clone(), build.world.clone());
        watched::spawn(
            move |why| _ = broke.set(Err(why)),
            move || _ = world.set(world_of(&content, &built).map(Arc::new)),
        );
        build
    }

    /// A world that is read already.
    #[cfg(test)]
    pub fn with(world: Arc<World>) -> Build {
        let build = Build::default();
        let _ = build.world.set(Ok(world));
        build
    }

    /// The rows changed: whatever is counted is of rows that are gone.
    pub fn stale(&mut self) {
        (self.run, self.answered) = (None, [false; 2]);
        self.settles = Some(0.0);
    }

    /// An ability that is looked at with these weapons, which the game does not have it with.
    fn looks(&mut self, ability: &str, weapons: &[String]) {
        let mut anew = false;
        for weapon in weapons {
            let pair = (ability.to_string(), weapon.clone());
            anew |= self.looked.insert(pair);
        }
        if anew {
            self.stale();
        }
    }

    #[cfg(test)]
    pub fn has_looked(&self, ability: &str, weapon: &str) -> bool {
        self.looked.contains(&(ability.into(), weapon.into()))
    }

    /// A frame of `dt` seconds later.
    fn on(&mut self, dt: f32, rows: &Rows<'_>) {
        self.take_what_came();
        if let Some(since) = &mut self.settles {
            *since += dt;
            if *since >= SETTLED {
                self.ask(rows);
            }
        }
    }

    fn take_what_came(&mut self) {
        let Some(run) = &mut self.run else { return };
        let broke = loop {
            match run.back.try_recv() {
                Ok(Ok((job, row))) => {
                    let Some(asked) = run.asked.get_mut(&job) else {
                        continue;
                    };
                    run.came[part(&asked.of)].0 += 1;
                    asked.rows.push(row);
                    if asked.rows.len() == asked.whole
                        && let Some(Asked { of, by, rows, .. }) = run.asked.remove(&job)
                    {
                        let refused = refused(&of, &rows);
                        self.known.insert(of, (by, refused));
                    }
                }
                Ok(Err(why)) => break Some(why),
                Err(TryRecvError::Empty) => break None,
                // (Whoever counted is gone. All is well where all of it came.)
                Err(TryRecvError::Disconnected) if run.asked.is_empty() => break None,
                Err(TryRecvError::Disconnected) => break Some("it ended before its end".into()),
            }
        };
        if let Some(why) = broke {
            log::error!("the check did not finish: {why}");
            (self.run, self.broke) = (None, Some(why));
            return;
        }
        for (i, answered) in self.answered.iter_mut().enumerate() {
            let (came, all) = run.came[i];
            if came == all && !std::mem::replace(answered, true) && all > 0 {
                let secs = run.began.elapsed().as_secs_f32();
                let whose = ["the game's build was asked", "what it does not act"][i];
                log::info!("{whose}: {all} stances, there after {secs:.2} s");
            }
        }
        if run.asked.is_empty() {
            self.run = None;
        }
    }

    /// Asked at once, without waiting for what else may be changed.
    fn ask(&mut self, rows: &Rows<'_>) {
        let Some(Ok(world)) = self.world.get() else {
            return;
        };
        if self.broke.is_some() || self.settles.take().is_none() {
            return;
        }
        let build = world.weapons.iter().enumerate().map(|(i, weapon)| Job {
            of: Of::Build(i),
            weapon: at_his_times(weapon, rows.abilities),
            ways: None,
        });
        let beside = beside::of(world, (rows.set, rows.holds), rows.abilities, &self.looked);
        let place = |key: &str| world.weapons.iter().position(|w| w.key == key);
        let beside = beside.into_iter().filter_map(|b| {
            Some(Job {
                of: Of::Beside(b.player, place(&b.weapon.key)?),
                weapon: b.weapon,
                ways: Some(b.ways),
            })
        });
        let mut jobs: Vec<Job> = build.chain(beside).collect();
        let beside = jobs.iter().map(|j| &j.of).filter(|of| part(of) == 1);
        self.beside = beside.cloned().collect();
        let known = &self.known;
        jobs.retain(|job| {
            let known = known.get(&job.of);
            known.is_none_or(|(was, _)| *was != job.goes_by(rows.set))
        });
        // (The build's before what is beside it, and the weapon that is looked at first.)
        jobs.sort_by_key(|job| (part(&job.of), job.weapon.key != rows.first));
        self.answered = [0, 1].map(|i| jobs.iter().all(|job| part(&job.of) != i));
        self.run = (!jobs.is_empty()).then(|| begin(world, rows.set, jobs));
    }

    /// Whether there will be an answer.
    pub fn answers(&self) -> bool {
        self.broke.is_none() && !matches!(self.world.get(), Some(Err(_)))
    }

    /// The build's bodies and weapons, once they are read.
    pub fn world(&self) -> Option<&Arc<World>> {
        self.world.get()?.as_ref().ok()
    }

    /// Whether an answer is still to come.
    pub fn asks(&self) -> bool {
        self.answered != [true; 2]
    }

    /// The build's own word.
    pub fn word(&self) -> Word {
        self.word_of(0)
    }

    /// The word on what of his the build does not act.
    pub fn beside(&self) -> Word {
        self.word_of(1)
    }

    /// Whether the build acts a player where it stands, with every weapon that is counted beside.
    fn acts_standing(&self, who: &Player) -> bool {
        let known = self.known.iter().filter(|(of, _)| self.beside.contains(of));
        let mut mine = known.filter(|(of, _)| matches!(of, Of::Beside(p, _) if p == who));
        mine.all(|(_, (by, _))| by.ways.as_ref().is_some_and(|w| !w.stands))
    }

    fn word_of(&self, i: usize) -> Word {
        if let Some(why) = &self.broke {
            return Word::Broke(why.clone());
        }
        match self.world.get() {
            Some(Err(why)) => return Word::Nobody(why.clone()),
            Some(Ok(_)) if self.answered[i] => {}
            _ => {
                let came = self.run.as_ref().map_or((0, 1), |r| r.came[i]);
                return Word::Asked(came.0 as f32 / came.1.max(1) as f32);
            }
        }
        let known = self.known.iter();
        let known = known.filter(|(of, _)| match i {
            0 => part(of) == 0,
            _ => self.beside.contains(of),
        });
        let all: Vec<Refused> = known.flat_map(|(_, (_, r))| r.clone()).collect();
        match all.is_empty() {
            true => Word::Takes,
            false => Word::Refuses(all),
        }
    }
}

/// A weapon that acts its abilities as they are set here: a blow that takes longer is in more
/// frames, and so is what of it is in a body.
pub(super) fn at_his_times(weapon: &Weapon, abilities: &[Ability]) -> Weapon {
    let mut out = weapon.clone();
    for (key, script) in &mut out.acts {
        let known = abilities.iter().find(|a| a.key == *key);
        if let Some(his) = known.and_then(|a| a.script.as_ref()) {
            script.clone_from(his);
        }
    }
    out
}

/// The bodies and the weapons that the build counts, out of its content and its bundle.
pub fn world_of(content: &Path, built: &Path) -> Result<World, String> {
    let read = |file: &str| {
        let path = built.join(file);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    World::of(content, &read, &[], &[])
}

/// Every body in every stance of each of these, in their order.
fn begin(world: &World, set: &ClipSet, jobs: Vec<Job>) -> Run {
    let world = Arc::new(world.with(set.clone()));
    let (mut items, mut asked, mut came) = (Vec::new(), BTreeMap::new(), [(0, 0); 2]);
    for (i, job) in jobs.iter().enumerate() {
        let stances = job.stances(&world);
        for body in 0..world.bodies.len() {
            items.extend((0..stances).map(|stance| (i, body, stance)));
        }
        let whole = world.bodies.len() * stances;
        came[part(&job.of)].1 += whole;
        let one = Asked {
            of: job.of.clone(),
            by: job.goes_by(set),
            whole,
            rows: Vec::new(),
        };
        asked.insert(i, one);
    }
    let (to, back) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let (items, jobs, next) = (
        Arc::new(items),
        Arc::new(jobs),
        Arc::new(AtomicUsize::new(0)),
    );
    // (Half the cores: the frames go on, and so does whatever else he has open.)
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    for _ in 0..(cores / 2).max(1) {
        let (world, items, jobs) = (world.clone(), items.clone(), jobs.clone());
        let (next, stop, to) = (next.clone(), stop.clone(), to.clone());
        let told = to.clone();
        watched::spawn(
            move |why| _ = told.send(Err(why)),
            move || count_on(&world, (&items, &jobs), (&next, &stop), &to),
        );
    }
    Run {
        stop,
        back,
        asked,
        came,
        began: Instant::now(),
    }
}

fn count_on(
    world: &World,
    (items, jobs): (&[(usize, usize, usize)], &[Job]),
    (next, stop): (&AtomicUsize, &AtomicBool),
    to: &Sender<Result<(usize, Row), String>>,
) {
    while !stop.load(Ordering::Relaxed) {
        let Some((at, body, stance)) = items.get(next.fetch_add(1, Ordering::Relaxed)) else {
            return;
        };
        let (job, body) = (&jobs[*at], &world.bodies[*body]);
        let stances = beside::stances(world, body, &job.weapon, job.ways.as_ref());
        let row = count::row(world, body, &job.weapon, &stances[*stance]);
        if to.send(Ok((*at, row))).is_err() {
            return;
        }
    }
}

/// What of a count's rows is too much, and the body and the stance with the most of it: by the
/// build's own ceilings, and beside it by none (a ceiling is one weapon's in the build's own
/// stances), but for the frames that it lets go of any.
fn refused(of: &Of, rows: &[Row]) -> Vec<Refused> {
    let totals = count::totals(rows);
    let (all, who) = match of {
        Of::Build(_) => (over(&totals), None),
        Of::Beside(who, _) => (over_nothing(&totals), Some(who)),
    };
    let all = all.into_iter().map(|over| {
        let of = |r: &&Row| match over.what {
            IN_THE_HEAD => r.head,
            IN_THE_TRUNK => r.trunk,
            RIGHT_OFF => r.right,
            _ => r.left,
        };
        let most = rows.iter().max_by_key(of);
        let (body, stance) =
            most.map_or(Default::default(), |r| (r.body.clone(), r.stance.clone()));
        Refused {
            over,
            body,
            stance,
            who: who.cloned(),
        }
    });
    all.collect()
}

const IN_THE_HEAD: &str = "in the head";
const IN_THE_TRUNK: &str = "in the trunk";
const RIGHT_OFF: &str = "right hand off";
const LEFT_OFF: &str = "left hand off";

fn over_nothing(totals: &[count::Total]) -> Vec<Over> {
    let mut out = Vec::new();
    for (weapon, found) in totals {
        let what = [IN_THE_HEAD, IN_THE_TRUNK, RIGHT_OFF, LEFT_OFF];
        for (what, frames) in what.into_iter().zip(&found[1..]) {
            if *frames > ceilings::GIVE {
                out.push(Over {
                    weapon: weapon.clone(),
                    what,
                    frames: *frames,
                    most: 0,
                });
            }
        }
    }
    out
}

/// A number with its thousands apart: 4,445.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A count in words: 4,445 frames in the trunk; and 70 in the head.
fn frames(over: &Over, first: bool) -> String {
    let what = match over.what {
        RIGHT_OFF => "with the right hand off it",
        LEFT_OFF => "with the left hand off it",
        what => what,
    };
    let word = if first { "frames " } else { "" };
    format!("{} {word}{what}", thousands(over.frames))
}

/// The build's word as the screen has it: whether it is good news, bad, or not there yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Good,
    Bad,
    Waits,
}

impl Desk {
    /// The rows as the build is asked of them.
    fn asks<T>(&mut self, ask: impl FnOnce(&mut Build, &Rows<'_>) -> T) -> T {
        let holds: Vec<String> = self.table.of().keys().cloned().collect();
        let rows = Rows {
            set: &self.set,
            holds: &holds,
            abilities: &self.abilities,
            first: &self.weapon,
        };
        ask(&mut self.build, &rows)
    }

    /// What is on the screen is counted too where the game has it not: his movement for an
    /// ability in the hands of a weapon that is not its, and of the others of that hold.
    fn is_looked_at(&mut self) {
        let Some(m) = self.strikes().filter(|m| m.path.is_some()) else {
            return;
        };
        let known = self.abilities.iter();
        let known = known
            .clone()
            .find(|a| Some(a.key.as_str()) == m.player.ability());
        let any = |a: &Ability| a.with.is_empty() && !a.creature;
        if let Some(a) = known.filter(|a| !any(a) && !a.with.contains(&self.weapon)) {
            let key = a.key.clone();
            self.build.looks(&key, &self.weapons());
        }
    }

    /// The build is heard, and asked again where something changed.
    pub(super) fn hear(&mut self, dt: f32) {
        self.is_looked_at();
        self.asks(|build, rows| build.on(dt, rows));
        self.saved_is_answered();
    }

    /// Whether the build is being asked just now.
    pub fn asks_the_build(&self) -> bool {
        self.build.run.is_some()
    }

    /// Asked at once: what is saved wants its answer.
    pub(super) fn ask_the_build(&mut self) {
        self.is_looked_at();
        self.asks(|build, rows| {
            build.ask(rows);
            build.on(0.0, rows);
        });
    }

    /// Wait for the build's word, and for that on what it does not act.
    #[cfg(test)]
    pub fn heard(&mut self) -> Word {
        let asked = |word: Word| matches!(word, Word::Asked(_));
        self.ask_the_build();
        while asked(self.build.word()) || asked(self.build.beside()) {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.ask_the_build();
        }
        self.saved_is_answered();
        self.build.word()
    }

    /// Counts that are too high in words, a weapon each: the one that is looked at first, then
    /// the worst; of each the most frames first.
    fn words_of_counts(&self, mut all: Vec<&Refused>) -> Vec<String> {
        all.sort_by_key(|r| std::cmp::Reverse(r.over.frames));
        let mut weapons: Vec<&str> = Vec::new();
        for r in &all {
            if !weapons.contains(&r.over.weapon.as_str()) {
                weapons.push(&r.over.weapon);
            }
        }
        // (`first_refused` goes by the same order.)
        weapons.sort_by_key(|w| *w != self.weapon);
        let words = weapons.into_iter().map(|weapon| {
            let of: Vec<&&Refused> = all.iter().filter(|r| r.over.weapon == weapon).collect();
            let counts = of.iter().enumerate().map(|(i, r)| frames(&r.over, i == 0));
            let counts: Vec<String> = counts.collect();
            let stance = match (&of[0].who, of[0].stance.starts_with("running ")) {
                (None, _) => self.words_of_stance(&of[0].stance),
                (_, true) => "running".into(),
                (_, false) => "standing".into(),
            };
            let (body, counts) = (words_of(&of[0].body), counts.join(" and "));
            format!(
                "{}, {counts} (most: the {body}, {stance})",
                words_of(weapon)
            )
        });
        words.collect()
    }

    /// The count that is named first of those that are too high: the build's own, else what
    /// is beside it.
    pub(super) fn first_refused(&self) -> Option<Refused> {
        let first = |word: Word, mine: Option<Player>| match word {
            Word::Refuses(mut all) => {
                all.sort_by_key(|r| std::cmp::Reverse(r.over.frames));
                all.sort_by_key(|r| {
                    (
                        mine.is_some() && r.who != mine,
                        r.over.weapon != self.weapon,
                    )
                });
                all.into_iter().next()
            }
            _ => None,
        };
        first(self.build.word(), None).or_else(|| first(self.build.beside(), self.player()))
    }

    /// Everything the build refuses the table for, in words; the weapon that is looked at first.
    fn refusals(&self) -> Vec<String> {
        // (A hand beside its weapon, and a row it cannot read, are refused before it counts.)
        let mut out: Vec<String> = self.wrong.clone();
        out.extend(self.refused_now());
        if let Word::Refuses(all) = self.build.word() {
            out.extend(self.words_of_counts(all.iter().collect()));
        }
        out
    }

    /// A stance of the count in words.
    pub(super) fn words_of_stance(&self, stance: &str) -> String {
        let (runs, key) = match stance.strip_prefix("running ") {
            Some(key) => ("running, ", key),
            None => ("", stance),
        };
        let known = match key {
            "idle" => "standing",
            "guard" => "on guard",
            "run" => "running",
            "walk" => "walking",
            "rest" => "sitting",
            "rise" => "getting up",
            "idle_back" => "standing, it on the back",
            "run_back" => "running, it on the back",
            "reload" => "reloading",
            _ => "",
        };
        match known {
            "" => {
                let ability = self.abilities.iter().find(|a| a.key == key);
                let name = ability.map_or(words_of(key), |a| a.name.clone());
                format!("{runs}{name}")
            }
            known => format!("{runs}{known}"),
        }
    }

    /// The build's word on the table as it is on the screen. Good news alone only where what it
    /// does not act is in nobody either.
    pub fn says_the_build(&self) -> (String, News) {
        let refusals = self.refusals();
        if !refusals.is_empty() {
            let words = refusals.join("; ");
            // (What is looked at is fine, and what is refused is another weapon that has the
            // same carry: said so, or the name of a weapon that is not on the screen is a riddle.)
            let with_it = self.refused_with_it();
            if !with_it.is_empty() {
                let what = if self.what == What::Guard {
                    "guard"
                } else {
                    "carry"
                };
                let has = if with_it.len() == 1 { "has" } else { "have" };
                let (this, others) = (words_of(&self.weapon), super::whose::listed(&with_it));
                let words = format!(
                    "The game's build would take the {this} like this, but not {others}, which {has} \
                     the same {what}: {words}"
                );
                return (words, News::Bad);
            }
            // (Nor is a trouble of another weapon this one's.)
            if self.refuses_others_alone() {
                let this = words_of(&self.weapon);
                let words = format!(
                    "This is not about the {this}. The game's build refuses another weapon of your \
                     table: {words}"
                );
                return (words, News::Bad);
            }
            let at = self.at_his_times();
            return (
                format!("The game's build refuses this{at}: {words}"),
                News::Bad,
            );
        }
        match self.build.word() {
            Word::Asked(share) => {
                let done = percent(share);
                (
                    format!("Checking with the game's build: {done}"),
                    News::Waits,
                )
            }
            Word::Nobody(why) => {
                let words = format!("The game's build cannot be asked here ({why})");
                (words, News::Waits)
            }
            Word::Broke(why) => {
                let words = format!(
                    "The check did not finish, nothing is known of this table: start the bench \
                     again, saving still works ({why})"
                );
                (words, News::Bad)
            }
            _ => {
                let clean = self.build.beside() == Word::Takes;
                let news = if clean { News::Good } else { News::Waits };
                let at = self.at_his_times();
                match self.too_near() {
                    // (No green over a weapon that is drawn in a body.)
                    Some((cm, body)) => (
                        format!(
                            "The game's build would take it{at}. But look: the weapon is up to {cm} cm \
                             too near the {body}, where the time line is coloured"
                        ),
                        News::Waits,
                    ),
                    None => (format!("The game's build would take it{at}"), news),
                }
            }
        }
    }

    /// What is refused is of other weapons, whatever is looked at.
    fn refuses_others_alone(&self) -> bool {
        let Word::Refuses(all) = self.build.word() else {
            return false;
        };
        let mine = all.iter().any(|r| r.over.weapon == self.weapon);
        !mine && self.wrong.is_empty() && self.refused_now().is_empty()
    }

    /// How far the weapon is in a body, or too near it, at the worst of what is looked at, and in
    /// whom: of a carry and a guard, which the game draws as they are set. (A blow's it moves out.)
    pub fn too_near(&self) -> Option<(u32, String)> {
        // (Nor of a fall or a death, which no number of the carry's holds.)
        let falls = self.done().is_some() && self.stood().is_none();
        if falls || self.strikes().is_some() || self.poses() || self.alone() {
            return None;
        }
        let places = self.marks.cm.iter();
        let each = places.flat_map(|cm| cm.iter().copied().enumerate());
        let (lane, cm) = each.max_by(|a, b| a.1.total_cmp(&b.1))?;
        let body = self.shown()[lane].key.clone();
        (cm >= GRAZE).then(|| (cm.round().max(1.0) as u32, words_of(&body)))
    }

    /// (The game has other times until they are put into its own table.)
    fn at_his_times(&self) -> &'static str {
        if self.has_his_times() {
            " at your times"
        } else {
            ""
        }
    }

    /// The word on what plays a movement of his and the build does not act, where there is any
    /// to say: a player each, the one that is looked at first.
    pub fn says_beside(&self) -> Option<(String, News)> {
        let mut all = match self.build.beside() {
            Word::Asked(share) if !matches!(self.build.word(), Word::Asked(_)) => {
                let words = format!("Checking what the build does not: {}", percent(share));
                return Some((words, News::Waits));
            }
            Word::Refuses(all) => all,
            _ => return None,
        };
        let mine = self.player();
        all.sort_by_key(|r| std::cmp::Reverse(r.over.frames));
        all.sort_by_key(|r| (r.who != mine, r.over.weapon != self.weapon));
        let mut players: Vec<&Player> = Vec::new();
        for who in all.iter().filter_map(|r| r.who.as_ref()) {
            if !players.contains(&who) {
                players.push(who);
            }
        }
        let words = players.into_iter().map(|who| {
            let of: Vec<&Refused> = all.iter().filter(|r| r.who.as_ref() == Some(who)).collect();
            // (Where it acts it standing, only the run is not looked at.)
            let runs = of.iter().all(|r| r.stance.starts_with("running "));
            let acts = runs && self.build.acts_standing(who);
            let on = if acts { " on the run" } else { "" };
            let mut counts = self.words_of_counts(of);
            let more = counts.len().saturating_sub(NAMED);
            counts.truncate(NAMED);
            let more = match more {
                0 => String::new(),
                1 => "; and one weapon more".into(),
                n => format!("; and {n} weapons more"),
            };
            let (who, counts) = (self.words_of_player(who), counts.join("; "));
            format!("The build does not check {who}{on}. {counts}{more}")
        });
        let words: Vec<String> = words.collect();
        Some((words.join(". "), News::Bad))
    }

    /// Whether what is looked at is in somebody: the weapon by the build's count, or in this
    /// player's hands by that of what the build does not act.
    pub fn refuses_this_weapon(&self) -> bool {
        let is = |word: Word, who: Option<Player>| match word {
            Word::Refuses(all) => all
                .iter()
                .any(|r| r.over.weapon == self.weapon && r.who == who),
            _ => false,
        };
        let mine = self.player();
        is(self.build.word(), None) || mine.is_some() && is(self.build.beside(), mine)
    }
}

/// So many weapons of a player are named, and the rest counted.
const NAMED: usize = 2;

fn percent(share: f32) -> String {
    format!("{:.0}%", (share * 100.0).floor())
}
