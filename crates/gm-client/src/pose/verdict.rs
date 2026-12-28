//! What the game's build says of the table as it is now: not a guess at it, but its own count
//! (`gm_content::held`: every weapon on the twelve bodies, standing and running, in every stance;
//! `gm-tools content build` refuses a table by the same one). It takes seconds, so it runs beside
//! the frames, on half the cores, and begins once a change has settled; until it is back the
//! bench says that it is being asked, and nothing else. What a change does not touch is not
//! counted again.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use gm_content::held::count::{self, Row};
use gm_content::held::{Over, World, over};
use gm_model::blow::Blow;
use gm_model::clips::{ClipSet, NONE, Play, hold};
use gm_model::grip::Grip;

use super::desk::Desk;
use super::panel::words_of;

/// So long after the last change the count begins, seconds: a slider that is pulled is one.
const SETTLED: f32 = 0.25;

/// The world the count is of, once it is read: the bodies, the weapons, the content's words.
type Read = Arc<OnceLock<Result<Arc<World>, String>>>;

/// Everything of a set that a weapon's count goes by: where this is the same, so is the count.
#[derive(Clone, Debug, PartialEq)]
struct GoesBy {
    grips: [Option<Grip>; 2],
    plays: Vec<(Play, Option<String>, Option<Blow>)>,
}

impl GoesBy {
    fn of(set: &ClipSet, world: &World, weapon: usize) -> GoesBy {
        let w = &world.weapons[weapon];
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
        }
    }
}

/// A frame count that the build refuses, and where most of it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub over: Over,
    pub body: String,
    pub stance: String,
}

/// A count that runs: the weapons it is of, by their places, and what has come back.
struct Run {
    stop: Arc<AtomicBool>,
    back: Receiver<(usize, Row)>,
    asked: BTreeMap<usize, (GoesBy, usize, Vec<Row>)>,
    came: usize,
    all: usize,
    began: Instant,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// What the build says.
#[derive(Clone, Debug, PartialEq)]
pub enum Word {
    /// It is being asked: how much of the answer is there, of 1.
    Asked(f32),
    Takes,
    Refuses(Vec<Refused>),
    /// It cannot be asked here, and why.
    Nobody(String),
}

/// The build, asked.
#[derive(Default)]
pub struct Build {
    world: Read,
    /// The last word on each weapon, and for what it was given.
    known: BTreeMap<usize, (GoesBy, Vec<Refused>)>,
    run: Option<Run>,
    /// What the rows are now has an answer in `known` for every weapon.
    answered: bool,
    /// Since when nothing was changed; none: it was asked since.
    settles: Option<f32>,
}

impl Build {
    /// The world read from a content and its bundle, beside the frames.
    pub fn of(content: &Path, built: &Path) -> Build {
        let (content, built) = (content.to_path_buf(), built.to_path_buf());
        let build = Build::default();
        let world = build.world.clone();
        std::thread::spawn(move || {
            let _ = world.set(world_of(&content, &built).map(Arc::new));
        });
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
        (self.run, self.answered) = (None, false);
        self.settles = Some(0.0);
    }

    /// A frame of `dt` seconds later; `set`: the rows as they are; `first`: the weapon that is
    /// looked at, whose answer is wanted first.
    fn on(&mut self, dt: f32, set: &ClipSet, first: &str) {
        if let Some(run) = &mut self.run {
            while let Ok((weapon, row)) = run.back.try_recv() {
                run.came += 1;
                let Some((_, of, rows)) = run.asked.get_mut(&weapon) else {
                    continue;
                };
                rows.push(row);
                if rows.len() == *of
                    && let Some((by, _, rows)) = run.asked.remove(&weapon)
                {
                    self.known.insert(weapon, (by, refused(&rows)));
                }
            }
            if run.asked.is_empty() {
                let secs = run.began.elapsed().as_secs_f32();
                log::info!(
                    "the game's build was asked: {} stances in {secs:.2} s",
                    run.all
                );
                (self.run, self.answered) = (None, true);
            }
        }
        if let Some(since) = &mut self.settles {
            *since += dt;
            if *since >= SETTLED {
                self.ask(set, first);
            }
        }
    }

    /// Asked at once, without waiting for what else may be changed.
    fn ask(&mut self, set: &ClipSet, first: &str) {
        let Some(Ok(world)) = self.world.get() else {
            return;
        };
        if self.settles.take().is_none() {
            return;
        }
        let mut asked = BTreeMap::new();
        for weapon in 0..world.weapons.len() {
            let by = GoesBy::of(set, world, weapon);
            if self.known.get(&weapon).is_none_or(|(was, _)| *was != by) {
                asked.insert(weapon, by);
            }
        }
        self.answered = asked.is_empty();
        self.run = (!asked.is_empty()).then(|| begin(world, set, asked, first));
    }

    /// Whether there will be an answer.
    pub fn answers(&self) -> bool {
        !matches!(self.world.get(), Some(Err(_)))
    }

    pub fn word(&self) -> Word {
        match self.world.get() {
            Some(Err(why)) => return Word::Nobody(why.clone()),
            Some(Ok(_)) if self.answered => {}
            _ => {
                let run = self.run.as_ref();
                return Word::Asked(run.map_or(0.0, |r| r.came as f32 / r.all.max(1) as f32));
            }
        }
        let all = self.known.values().flat_map(|(_, refused)| refused);
        let all: Vec<Refused> = all.cloned().collect();
        match all.is_empty() {
            true => Word::Takes,
            false => Word::Refuses(all),
        }
    }
}

/// The bodies and the weapons that the build counts, out of its content and its bundle.
pub fn world_of(content: &Path, built: &Path) -> Result<World, String> {
    let read = |file: &str| {
        let path = built.join(file);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    World::of(content, &read, &[], &[])
}

/// Every body in every stance with each of these weapons, the first one's before the others'.
fn begin(world: &World, set: &ClipSet, asked: BTreeMap<usize, GoesBy>, first: &str) -> Run {
    let world = Arc::new(world.with(set.clone()));
    let mut weapons: Vec<usize> = asked.keys().copied().collect();
    weapons.sort_by_key(|w| world.weapons[*w].key != first);
    // (Which stances there are is the weapon's; how long they last is the body's.)
    let stances = |w: usize| world.stances(&world.bodies[0], &world.weapons[w]).len();
    let of = |w: &usize| world.bodies.len() * stances(*w);
    let mut items = Vec::new();
    for w in &weapons {
        for body in 0..world.bodies.len() {
            items.extend((0..stances(*w)).map(|stance| (*w, body, stance)));
        }
    }
    let asked = asked
        .into_iter()
        .map(|(w, by)| (w, (by, of(&w), Vec::new())))
        .collect();
    let (to, back) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let all = items.len();
    let (items, next) = (Arc::new(items), Arc::new(AtomicUsize::new(0)));
    // (Half the cores: the frames go on, and so does whatever else he has open.)
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    for _ in 0..(cores / 2).max(1) {
        let (world, items) = (world.clone(), items.clone());
        let (next, stop, to) = (next.clone(), stop.clone(), to.clone());
        std::thread::spawn(move || count_on(&world, &items, (&next, &stop), &to));
    }
    Run {
        stop,
        back,
        asked,
        came: 0,
        all,
        began: Instant::now(),
    }
}

fn count_on(
    world: &World,
    items: &[(usize, usize, usize)],
    (next, stop): (&AtomicUsize, &AtomicBool),
    to: &Sender<(usize, Row)>,
) {
    while !stop.load(Ordering::Relaxed) {
        let Some((w, body, stance)) = items.get(next.fetch_add(1, Ordering::Relaxed)) else {
            return;
        };
        let (weapon, body) = (&world.weapons[*w], &world.bodies[*body]);
        let stances = world.stances(body, weapon);
        let row = count::row(world, body, weapon, &stances[*stance]);
        if to.send((*w, row)).is_err() {
            return;
        }
    }
}

/// What of a weapon's rows the build refuses, and the body and the stance with the most of it.
fn refused(rows: &[Row]) -> Vec<Refused> {
    let all = over(&count::totals(rows)).into_iter();
    all.map(|over| {
        let of = |r: &&Row| match over.what {
            "in the head" => r.head,
            "in the trunk" => r.trunk,
            "right hand off" => r.right,
            _ => r.left,
        };
        let most = rows.iter().max_by_key(of);
        let (body, stance) =
            most.map_or(Default::default(), |r| (r.body.clone(), r.stance.clone()));
        Refused { over, body, stance }
    })
    .collect()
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
        "right hand off" => "with the right hand off it",
        "left hand off" => "with the left hand off it",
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
    /// The build is heard, and asked again where something changed.
    pub(super) fn hear(&mut self, dt: f32) {
        self.build.on(dt, &self.set, &self.weapon);
        self.saved_is_answered();
    }

    /// Whether the build is being asked just now.
    pub fn asks_the_build(&self) -> bool {
        self.build.run.is_some()
    }

    /// Asked at once: what is saved wants its answer.
    pub(super) fn ask_the_build(&mut self) {
        self.build.ask(&self.set, &self.weapon);
        self.build.on(0.0, &self.set, &self.weapon);
    }

    /// Wait for the build's word.
    #[cfg(test)]
    pub fn heard(&mut self) -> Word {
        self.ask_the_build();
        while let Word::Asked(_) = self.build.word() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.ask_the_build();
        }
        self.saved_is_answered();
        self.build.word()
    }

    /// Everything the build refuses the table for, in words; the weapon that is looked at first.
    fn refusals(&self) -> Vec<String> {
        // (A hand beside its weapon, and a row it cannot read, are refused before it counts.)
        let mut out: Vec<String> = self.wrong.clone();
        out.extend(self.refused_now());
        if let Word::Refuses(mut all) = self.build.word() {
            // (The weapon that is looked at, then the worst; of each the most frames first.)
            all.sort_by_key(|r| std::cmp::Reverse(r.over.frames));
            let mut weapons: Vec<&str> = Vec::new();
            for r in &all {
                if !weapons.contains(&r.over.weapon.as_str()) {
                    weapons.push(&r.over.weapon);
                }
            }
            weapons.sort_by_key(|w| *w != self.weapon);
            out.extend(weapons.into_iter().map(|weapon| {
                let of: Vec<&Refused> = all.iter().filter(|r| r.over.weapon == weapon).collect();
                let counts = of.iter().enumerate().map(|(i, r)| frames(&r.over, i == 0));
                let counts: Vec<String> = counts.collect();
                let (body, stance) = (words_of(&of[0].body), self.words_of_stance(&of[0].stance));
                let counts = counts.join(" and ");
                format!(
                    "{}, {counts} (most: the {body}, {stance})",
                    words_of(weapon)
                )
            }));
        }
        out
    }

    /// A stance of the count in words.
    fn words_of_stance(&self, stance: &str) -> String {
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
            known => known.into(),
        }
    }

    /// The build's word on the table as it is on the screen.
    pub fn says_the_build(&self) -> (String, News) {
        let refusals = self.refusals();
        if !refusals.is_empty() {
            let words = refusals.join("; ");
            return (format!("The game's build refuses this: {words}"), News::Bad);
        }
        match self.build.word() {
            Word::Asked(share) => {
                let done = (share * 100.0).floor();
                (
                    format!("Checking with the game's build: {done:.0}%"),
                    News::Waits,
                )
            }
            Word::Nobody(why) => {
                let words = format!("The game's build cannot be asked here ({why})");
                (words, News::Waits)
            }
            _ => ("The game's build takes it".into(), News::Good),
        }
    }

    /// Whether the build refuses the weapon that is looked at.
    pub fn refuses_this_weapon(&self) -> bool {
        let Word::Refuses(all) = self.build.word() else {
            return false;
        };
        all.iter().any(|r| r.over.weapon == self.weapon)
    }
}
