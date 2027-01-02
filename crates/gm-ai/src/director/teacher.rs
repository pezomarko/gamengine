//! The Yard's teacher (START.md 5, "The Sparring Master teaches"): the creature of a trial that
//! has rounds (`TrialDef::rounds`).
//!
//! - **He strikes nobody first.** He fights who strikes him, or raises a guard at him, one pupil
//!   at a time: his blows touch nobody else, and nobody else's do anything to him. Somebody who
//!   has the stage before his to pass is sent to it, and no fight begins.
//! - **Rounds, not health.** Each round asks for one thing: land so many blows on him
//!   (`TrialDef::blows`; one of his turned counts as two, so that a body made for guarding deals
//!   no damage to pass); turn one of his shown blows (block it, parry it, or be out of its shape when it lands); use the
//!   body's own skill (once in the fight is enough, whenever it was). When it is done he goes
//!   down on a knee, says so and what he wants next, and gets up whole. After the last he
//!   yields, and that clears the encounter. No blow kills him, and none of his kills.
//! - **A guard that failed is told why**: too early, too late, in the middle of an own swing, or
//!   turned another way.
//! - **His ground is the Yard** (`Director::set_grounds`): he comes to whoever fights him,
//!   anywhere on it, and a fight whose pupil leaves it, or does nothing for long, he breaks off
//!   and says so.
//!
//! The simulation keeps his manners (`gm_core::sim::Sparring`); this says them before every step
//! and reads what came of it after.

use glam::Vec3;
use gm_core::build::{ContentPack, Slot};
use gm_core::collide::Aabb;
use gm_core::movement::yaw_vectors;
use gm_core::sim::{GuardState, Player, Sparring, Zone, buttons, tick_delta};
use gm_core::tick::Tick;
use gm_core::trial::{Round, TrialDef};
use gm_core::vocab::{EntityId, Guard, Verb};

use super::{Director, DirectorEvent, Phase, encounter_base};

/// He says the same thing to the same body no sooner than this after the last time.
const AGAIN_MS: u32 = 5_000;
/// A guard that was let go, or a parry that was over, this long before the blow was early; one
/// that is raised this long after it was late.
const EARLY_MS: u32 = 1_000;
const LATE_MS: u32 = 600;
/// A guard raised at him from this near, looking at him, held for so long (a parry: pressed) is
/// a challenge, and he takes it.
const DARES_NEAR: f32 = 120.0;
const DARES_DEG: f32 = 40.0;
const DARES_MS: u32 = 500;
/// A blow of his turned is worth so many landed on him, in the round of striking.
const TURNED_COUNTS: u8 = 2;
/// A pupil who neither strikes, guards nor walks for so long is not there; it walks when it has
/// gone so far, and not by a blow that threw it so lately.
const IDLE_MS: u32 = 20_000;
const WALKS: f32 = 16.0;
const THROWN_MS: u32 = 600;

/// How a shown blow was turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turned {
    Blocked,
    Parried,
    /// Out of its shape when it landed, or in the untouchable part of a dodge.
    Left,
}

/// Why a guard did not turn it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missed {
    Early,
    Late,
    /// The own swing was running: no guard comes up in one.
    Striking,
    /// The guard was up, and looked another way.
    Aside,
}

/// What the teacher has to say to one body (`DirectorEvent::Teaches`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    /// The stage before his comes first.
    NotYet,
    /// He has another pupil.
    Busy,
    /// He is on his knee after a lesson, until his `rest_s` are over.
    Rests,
    /// That body stands off his ground.
    Outside,
    /// The round's thing is asked for: the first as the fight begins, the others as he goes
    /// down on his knee; `after`: how the blow was turned that ended the round before.
    Asks {
        round: Round,
        after: Option<Turned>,
    },
    Missed(Missed),
    /// The last round is done.
    Yields,
    /// The pupil left his ground, or stopped: the fight is off.
    BreaksOff,
}

/// The round that is on, or comes when he gets up: which, of how many, what it asks for, and
/// how many blows of how many the round of striking has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundNow {
    pub n: usize,
    pub of: usize,
    pub asks: Round,
    pub blows: (u8, u8),
}

/// Where the lesson stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stand {
    /// Nobody fights him.
    #[default]
    Waits,
    /// The round of this place in `Teacher::rounds` is on.
    Fights(usize),
    /// On his knee until the tick; then that round begins.
    Kneels(usize, Tick),
    /// The last round is done: he is on his knee until he stands on his post again.
    Yielded,
}

/// The swing that is on: the shape as it was shown when it began.
#[derive(Clone, Copy, Debug)]
struct Swing {
    started: Tick,
    /// Where he stood, and the way to where his pupil did.
    from: Vec3,
    way: Vec3,
    reach: f32,
    arc_deg: f32,
}

impl Swing {
    fn of(script: gm_core::sim::Script, master: &Player, pupil: Vec3) -> Option<Swing> {
        let ability = master.sheet.kit.abilities.get(script.ability as usize)?;
        let arc = ability.steps.iter().find_map(|s| match &s.verb {
            Verb::MeleeArc(arc) => Some(arc),
            _ => None,
        })?;
        let from = master.mover.mv.origin;
        Some(Swing {
            started: script.started,
            from,
            way: (pupil - from).truncate().extend(0.0).normalize_or_zero(),
            reach: arc.reach,
            arc_deg: arc.arc_deg,
        })
    }

    /// Whether `p` is out of the shape that was shown. (Not whether the blow missed it: one that
    /// was knocked away from his pupil misses, and nobody has learned anything.)
    fn left_by(&self, p: &Player) -> bool {
        let to = (p.mover.mv.origin - self.from).truncate();
        let aside = to.normalize_or_zero().dot(self.way.truncate());
        to.length() - p.frame().capsule().0 > self.reach
            || aside < (self.arc_deg * 0.5).to_radians().cos()
    }
}

/// Who fights him, and what of it he has seen.
#[derive(Clone, Copy, Debug)]
struct Pupil {
    id: EntityId,
    /// Its guard as last seen, and since when it is so; the last press of the guard.
    up: bool,
    since: Tick,
    pressed: Option<Tick>,
    held: bool,
    /// A blow landed on it and no guard was tried: one that comes now is late.
    struck: Option<Tick>,
    /// It has used its body's skill in this fight.
    skilled: bool,
    /// When it last did anything, where it stood then, and where it looked.
    acted: Tick,
    at: Vec3,
    looks: (f32, f32),
}

impl Pupil {
    fn new(id: EntityId, at: Vec3, now: Tick) -> Pupil {
        Pupil {
            id,
            up: false,
            since: now,
            pressed: None,
            held: false,
            struck: None,
            skilled: false,
            acted: now,
            at,
            looks: (0.0, 0.0),
        }
    }
}

/// The teacher of an encounter.
#[derive(Clone, Debug, Default)]
pub(super) struct Teacher {
    /// The trial of the stage before his; `None`: there is none.
    after: Option<String>,
    rounds: Vec<Round>,
    blows: u8,
    knee: Tick,
    /// The boxes he fights in; empty: his leash alone says.
    ground: Vec<Aabb>,
    stand: Stand,
    pupil: Option<Pupil>,
    swing: Option<Swing>,
    /// Blows landed on him and turned, in the round of striking.
    count: u8,
    /// Whose guard is up before him, since when, while he has no pupil.
    dare: Option<(EntityId, Tick)>,
    /// Since when his pupil is off his ground.
    gone: Option<Tick>,
    /// Whom he told something that he does not say again at once, and when.
    told: Vec<(EntityId, Lesson, Tick)>,
}

impl Teacher {
    /// The fight is over, or its pupil has left: he waits for the next.
    pub(super) fn over(&mut self) {
        (self.stand, self.pupil) = (Stand::Waits, None);
        (self.swing, self.count, self.dare, self.gone) = (None, 0, None, None);
    }

    /// He has yielded and is judged by: he stays on his knee and has no pupil.
    pub(super) fn rests(&mut self) {
        self.over();
        self.stand = Stand::Yielded;
    }

    /// Whom he teaches.
    pub(super) fn pupil(&self) -> Option<EntityId> {
        self.pupil.map(|p| p.id)
    }

    /// His pupil has walked off his ground: he does not follow.
    pub(super) fn stays(&self) -> bool {
        self.gone.is_some()
    }

    pub(super) fn forget(&mut self, id: EntityId) {
        self.told.retain(|(who, _, _)| *who != id);
        self.dare = self.dare.filter(|(who, _)| *who != id);
        if self.pupil.is_some_and(|p| p.id == id) {
            self.pupil = None;
        }
    }

    /// The round that is on or comes next.
    fn round(&self) -> Option<(usize, Round)> {
        let at = match self.stand {
            Stand::Fights(at) | Stand::Kneels(at, _) => at,
            Stand::Waits | Stand::Yielded => return None,
        };
        self.rounds.get(at).map(|round| (at, *round))
    }

    /// He is on his knee.
    pub(super) fn kneels(&self) -> bool {
        matches!(self.stand, Stand::Kneels(..) | Stand::Yielded)
    }

    pub(super) fn yielded(&self) -> bool {
        self.stand == Stand::Yielded
    }

    fn on_ground(&self, at: Vec3) -> bool {
        let inside = |b: &Aabb| at.cmpge(b.mins).all() && at.cmple(b.maxs).all();
        self.ground.is_empty() || self.ground.iter().any(inside)
    }
}

/// The encounter's name a post of the map goes by. Every post of a trial's own creature is a
/// post of that trial's fight, whatever the map calls it (`TrialDef::creature`): men whose name
/// a player reads on both are one man to the rules too. The Yard's `spar` is `yard#spar`.
pub fn post_name(content: &ContentPack, map: &str, creature: &str, encounter: &str) -> String {
    let of_it = |t: &&TrialDef| t.map == map && !t.creature.is_empty() && t.creature == creature;
    match content.trials.iter().find(of_it) {
        Some(t) if encounter_base(encounter) != t.encounter => {
            format!("{}#{encounter}", t.encounter)
        }
        _ => encounter.to_string(),
    }
}

/// The teacher of the fight `encounter` on `map`, if a trial makes one of its creature.
pub(super) fn teacher_of(zone: &Zone, map: &str, encounter: &str) -> Option<Teacher> {
    let base = encounter_base(encounter);
    let of_it = |t: &&TrialDef| !t.rounds.is_empty() && t.map == map && t.encounter == base;
    let trial = zone.content.trials.iter().find(of_it)?;
    let stages = &zone.content.stages;
    let at = stages.iter().position(|s| s.trial == trial.key);
    Some(Teacher {
        after: at.filter(|&i| i > 0).map(|i| stages[i - 1].trial.clone()),
        rounds: trial.rounds.clone(),
        blows: trial.blows,
        knee: zone.rate.ms_to_ticks(u32::from(trial.knee_s) * 1000),
        ..Teacher::default()
    })
}

/// The boxes of `areas` that hang together with the one `at` stands in: they touch it (or
/// overlap it), or one that does. None where it stands in none. A box among them that wholly
/// holds another of them is a region round it, not his ground, and nothing hangs together
/// through it; nor when his post stands in both, unless it holds no box his post stands in
/// (2026-12-31: the Yard inside the monastery's box, START.md 5).
fn ground_of(areas: &[Aabb], at: Vec3) -> Vec<Aabb> {
    let touch = |a: &Aabb, b: &Aabb| a.mins.cmple(b.maxs).all() && b.mins.cmple(a.maxs).all();
    let holds =
        |a: &Aabb, b: &Aabb| a != b && a.mins.cmple(b.mins).all() && b.maxs.cmple(a.maxs).all();
    let inside = |b: &Aabb| at.cmpge(b.mins).all() && at.cmple(b.maxs).all();
    let hang = |mut ground: Vec<Aabb>, mut rest: Vec<Aabb>| loop {
        let hangs = |b: &Aabb| ground.iter().any(|g| touch(g, b));
        let (more, left): (Vec<Aabb>, Vec<Aabb>) = rest.into_iter().partition(hangs);
        rest = left;
        if more.is_empty() {
            return ground;
        }
        ground.extend(more);
    };
    let (posts, rest): (Vec<Aabb>, Vec<Aabb>) = areas.iter().partition(|b| inside(b));
    let start: Vec<Aabb> = posts
        .iter()
        .filter(|a| !posts.iter().any(|b| holds(a, b)))
        .copied()
        .collect();
    let all = hang(posts.clone(), rest);
    let between: Vec<Aabb> = all
        .iter()
        .filter(|a| !posts.contains(a) && !all.iter().any(|b| holds(a, b)))
        .copied()
        .collect();
    hang(start, between)
}

fn guard_up(p: &Player) -> bool {
    matches!(p.mover.guard, GuardState::Block | GuardState::Parry { .. })
}

/// The body's own skill is running (`Build`'s first active: a body's), or it has none to use.
fn uses_skill(content: &ContentPack, p: &Player) -> bool {
    let Some(body) = p.sheet.build.body_def(content) else {
        // (A preset has no body: its first active stands for the skill.)
        let kit = &p.sheet.kit;
        let active = |a: &gm_core::vocab::Ability| {
            let def = content.abilities.get(usize::from(a.id.0).wrapping_sub(1));
            def.is_some_and(|d| d.slot == Slot::Active)
        };
        let running = p.mover.script.map(|s| &kit.abilities[s.ability as usize]);
        return !kit.abilities.iter().any(active) || running.is_some_and(active);
    };
    p.mover.script.is_some_and(|s| {
        usize::from(p.sheet.kit.abilities[s.ability as usize].id.0) == usize::from(body.skill) + 1
    })
}

impl Director {
    /// The map's areas, as boxes, once: a teacher's ground is the one he is posted in and what
    /// hangs together with it.
    pub fn set_grounds(&mut self, areas: &[Aabb]) {
        for enc in 0..self.encounters.len() {
            let anchor = self.encounters[enc].anchor;
            if let Some(teacher) = &mut self.encounters[enc].teacher {
                teacher.ground = ground_of(areas, anchor);
            }
        }
    }

    fn teacher(&self, enc: usize) -> Option<&Teacher> {
        self.encounters[enc].teacher.as_ref()
    }

    fn teacher_mut(&mut self, enc: usize) -> &mut Teacher {
        self.encounters[enc].teacher.as_mut().expect("he teaches")
    }

    /// The teacher's encounter a creature belongs to.
    fn teaches(&self, creature: EntityId) -> Option<usize> {
        let slot = *self.creature_ids.get(&creature)?;
        let enc = self.creatures[slot].encounter;
        self.encounters[enc].teacher.is_some().then_some(enc)
    }

    /// The teacher's body of an encounter.
    fn master(&self, enc: usize) -> EntityId {
        let first = self.encounters[enc].creatures[0];
        self.creatures[first].id
    }

    /// A human and its companions.
    fn with_squad(&self, human: EntityId) -> Vec<EntityId> {
        let squad = self.squad(human).iter().map(|m| m.id);
        std::iter::once(human).chain(squad).collect()
    }

    /// Whoever a blow is of: a companion's is its commander's.
    fn human_of(&self, id: EntityId) -> EntityId {
        self.owners.get(&id).copied().unwrap_or(id)
    }

    /// Whether `human` has the stage before the teacher's to pass. (Of a human nothing is known
    /// of, a zone without a hub's, nothing is asked.)
    fn behind(&self, enc: usize, human: EntityId) -> bool {
        let after = self.teacher(enc).and_then(|t| t.after.as_ref());
        let passed = self.passed.get(&human);
        after
            .zip(passed)
            .is_some_and(|(after, passed)| !passed.contains(after))
    }

    /// The teacher's body whose pupil `human` is now: in his lesson, in any round of it,
    /// standing or on his knee (not once he has yielded). START.md 5, "Toma's questions": the
    /// Body skill is judged at its start while a Sparring Master has its body as his pupil,
    /// the moment he himself takes for "used".
    pub fn master_of(&self, human: EntityId) -> Option<EntityId> {
        (0..self.encounters.len()).find_map(|enc| {
            let teacher = self.teacher(enc)?;
            let on = matches!(teacher.stand, Stand::Fights(_) | Stand::Kneels(..));
            let his = teacher.pupil.is_some_and(|p| p.id == human);
            (on && his).then(|| self.master(enc))
        })
    }

    /// The round a human's fight with a teacher is in, for its tracker.
    pub fn round_of(&self, encounter: &str, human: EntityId) -> Option<RoundNow> {
        let e = self.encounters.iter().find(|e| e.name == encounter)?;
        let teacher = e.teacher.as_ref()?;
        teacher.pupil.filter(|p| p.id == human)?;
        let (at, round) = teacher.round()?;
        Some(RoundNow {
            n: at + 1,
            of: teacher.rounds.len(),
            asks: round,
            blows: (teacher.count, teacher.blows),
        })
    }

    /// Before the step: the teachers get up when it is time, and their manners are said.
    pub(super) fn teachers_before(&mut self, zone: &mut Zone) {
        for enc in 0..self.encounters.len() {
            let Some(teacher) = &mut self.encounters[enc].teacher else {
                continue;
            };
            let up = match teacher.stand {
                Stand::Kneels(at, until) if tick_delta(zone.tick, until) >= 0 => {
                    teacher.stand = Stand::Fights(at);
                    true
                }
                _ => false,
            };
            let (pupil, rests) = (teacher.pupil.map(|p| p.id), teacher.kneels());
            let id = self.master(enc);
            if up && let Some(p) = zone.player_mut(id) {
                p.health = p.max_health();
            }
            let slot = self.creature_ids[&id];
            self.creatures[slot].mind.spars = true;
            let def = self.creatures[slot].def as usize;
            let refuses = match pupil {
                Some(_) => Vec::new(),
                None => self.refused_by(zone, enc),
            };
            let manners = Sparring {
                pupil: pupil.map_or_else(Vec::new, |h| self.with_squad(h)),
                refuses,
                rests,
                spares: zone.content.creatures[def].spares,
            };
            zone.set_sparring(id, Some(manners));
        }
    }

    /// Whose blows a teacher without a pupil takes nothing from: who has the stage before his
    /// to pass, and whoever stands off his ground.
    fn refused_by(&self, zone: &Zone, enc: usize) -> Vec<EntityId> {
        let teacher = self.teacher(enc).expect("he teaches");
        let off = |p: &&Player| {
            !self.creature_ids.contains_key(&p.id)
                && (!teacher.on_ground(p.mover.mv.origin) || self.behind(enc, self.human_of(p.id)))
        };
        zone.players().filter(off).map(|p| p.id).collect()
    }

    /// Something said to `human`, no sooner than `AGAIN_MS` after the same was. (Why a guard
    /// failed is said every time: the next one is another try.)
    fn teach(&mut self, zone: &Zone, enc: usize, human: EntityId, lesson: Lesson) {
        let (now, wait) = (zone.tick, zone.rate.ms_to_ticks(AGAIN_MS) as i32);
        let creature = self.master(enc);
        let told = &mut self.teacher_mut(enc).told;
        told.retain(|(_, _, at)| tick_delta(now, *at) < wait);
        if told
            .iter()
            .any(|(who, said, _)| *who == human && *said == lesson)
        {
            return;
        }
        if matches!(
            lesson,
            Lesson::NotYet | Lesson::Busy | Lesson::Rests | Lesson::Outside
        ) {
            told.push((human, lesson, now));
        }
        self.events.push(DirectorEvent::Teaches {
            human,
            creature,
            lesson,
        });
    }

    /// `ZoneEvent::Refused`: he takes no blow of this body's now.
    pub(super) fn lesson_refused(&mut self, zone: &Zone, by: EntityId, creature: EntityId) {
        let human = self.human_of(by);
        let Some(enc) = self.teaches(creature) else {
            return;
        };
        let teacher = self.teacher(enc).expect("he teaches");
        // (His own pupil's blows while he is on his knee: he has said what comes next.)
        if teacher.pupil.is_some_and(|p| p.id == human) {
            return;
        }
        let lesson = if teacher.pupil.is_some() {
            Lesson::Busy
        } else if teacher.kneels() {
            Lesson::Rests
        } else if self.behind(enc, human) {
            Lesson::NotYet
        } else {
            Lesson::Outside
        };
        self.teach(zone, enc, human, lesson);
    }

    /// A blow of `by`'s landed on a teacher, or a guard was raised at him: with no pupil yet he
    /// takes that body for one, and the first round begins.
    pub(super) fn lesson_begins(&mut self, zone: &Zone, by: EntityId, creature: EntityId) {
        let Some(enc) = self.teaches(creature) else {
            return;
        };
        let human = self.human_of(by);
        let (now, at) = (zone.tick, zone.player(human).map(|p| p.mover.mv.origin));
        let teacher = self.teacher_mut(enc);
        if teacher.pupil.is_some() || teacher.kneels() {
            return;
        }
        teacher.over();
        teacher.pupil = Some(Pupil::new(human, at.unwrap_or(Vec3::ZERO), now));
        teacher.stand = Stand::Fights(0);
        let round = teacher.rounds[0];
        self.teach(zone, enc, human, Lesson::Asks { round, after: None });
    }

    /// The round's thing is done: he goes down on his knee and asks for the next, or yields.
    fn round_done(&mut self, zone: &Zone, enc: usize, after: Option<Turned>) {
        let now = zone.tick;
        let teacher = self.teacher_mut(enc);
        let (Stand::Fights(at), Some(pupil)) = (teacher.stand, teacher.pupil) else {
            return;
        };
        // (What he would ask for and has seen in this fight he does not ask for again: a skill
        // that is long in coming back.)
        let next = (at + 1..teacher.rounds.len())
            .find(|&i| !(teacher.rounds[i] == Round::Skill && pupil.skilled));
        teacher.swing = None;
        let lesson = match next {
            Some(i) => {
                teacher.stand = Stand::Kneels(i, now.wrapping_add(teacher.knee));
                Lesson::Asks {
                    round: teacher.rounds[i],
                    after,
                }
            }
            None => {
                teacher.stand = Stand::Yielded;
                Lesson::Yields
            }
        };
        self.teach(zone, enc, pupil.id, lesson);
        if lesson == Lesson::Yields {
            // The fight is won by who fought it: the last blow is his.
            let creature = self.master(enc);
            self.encounters[enc].ledger.felled(creature, pupil.id);
        }
    }

    /// A blow of `by`'s landed on a teacher (no pulse of a poison's or a fire's).
    pub(super) fn lesson_struck(&mut self, zone: &Zone, by: EntityId, creature: EntityId) {
        let human = self.human_of(by);
        if let Some(enc) = self.teaches(creature)
            && self.teacher(enc).and_then(|t| t.pupil()) == Some(human)
        {
            self.count_blows(zone, enc, 1);
        }
    }

    /// So many more for the round of striking, if that is on.
    fn count_blows(&mut self, zone: &Zone, enc: usize, more: u8) {
        let teacher = self.teacher_mut(enc);
        if !matches!(teacher.round(), Some((_, Round::Strike))) {
            return;
        }
        teacher.count = (teacher.count + more).min(teacher.blows);
        if teacher.count == teacher.blows {
            self.round_done(zone, enc, None);
        }
    }

    /// A shown blow of a teacher's was turned by `by`.
    pub(super) fn lesson_turned(
        &mut self,
        zone: &Zone,
        creature: EntityId,
        by: EntityId,
        how: Turned,
    ) {
        let Some(enc) = self.teaches(creature) else {
            return;
        };
        let teacher = self.teacher_mut(enc);
        let Some(pupil) = teacher.pupil.as_mut().filter(|p| p.id == by) else {
            return;
        };
        pupil.struck = None;
        match teacher.round() {
            Some((_, Round::Strike)) => self.count_blows(zone, enc, TURNED_COUNTS),
            Some((_, Round::Turn)) => self.round_done(zone, enc, Some(how)),
            _ => {}
        }
    }

    /// `ZoneEvent::Missed`: his swing touched nobody. Its pupil has left it, or it fell short.
    pub(super) fn lesson_left(&mut self, zone: &Zone, creature: EntityId) {
        let Some(enc) = self.teaches(creature) else {
            return;
        };
        let teacher = self.teacher_mut(enc);
        let (Some(swing), Some(pupil)) = (teacher.swing, teacher.pupil) else {
            return;
        };
        let left = |p: &Player| p.alive && swing.left_by(p);
        if zone.player(pupil.id).is_some_and(left) {
            self.lesson_turned(zone, creature, pupil.id, Turned::Left);
        }
    }

    /// His blow landed on `on`, whole: why its guard did not turn it, if it tried one.
    pub(super) fn lesson_landed(&mut self, zone: &Zone, creature: EntityId, on: EntityId) {
        let (Some(p), Some(enc)) = (zone.player(on), self.teaches(creature)) else {
            return;
        };
        let now = zone.tick;
        let early = zone.rate.ms_to_ticks(EARLY_MS) as i32;
        let lately = |at: Tick| tick_delta(now, at) <= early;
        let teacher = self.teacher_mut(enc);
        let Some(pupil) = teacher.pupil.as_mut().filter(|p| p.id == on) else {
            return;
        };
        let (open, guard) = (guard_up(p), p.sheet.kit.guard_verb());
        // (A shield that was up and is not any more broke under it: that is told as such.)
        let broke = pupil.up && !open && matches!(guard, Some(Guard::Block(_)));
        let pressed = pupil.pressed.is_some_and(lately);
        let why = if guard.is_none() || broke {
            return;
        } else if open {
            Missed::Aside
        } else if p.mover.script.is_some() && (pupil.held || pressed) {
            Missed::Striking
        } else if pressed || (pupil.pressed.is_some() && !pupil.up && lately(pupil.since)) {
            Missed::Early
        } else {
            pupil.struck = Some(now);
            return;
        };
        self.teach(zone, enc, on, Lesson::Missed(why));
    }

    /// After the step's events: his swings and his pupil's guard are watched, a skill used ends
    /// its round, a pupil who is gone ends the fight, and one who dares him begins one.
    pub(super) fn teachers_after(&mut self, zone: &Zone) {
        for enc in 0..self.encounters.len() {
            if self.teacher(enc).is_none() {
                continue;
            }
            let id = self.master(enc);
            let Some(master) = zone.player(id).filter(|p| p.alive) else {
                continue;
            };
            match self.encounters[enc].phase {
                Phase::Engaged => {
                    self.watch(zone, enc, master);
                    let round = self.teacher(enc).and_then(|t| t.round());
                    let pupil = self.teacher(enc).and_then(|t| t.pupil);
                    if let Some((_, Round::Skill)) = round
                        && pupil.is_some_and(|p| p.skilled)
                    {
                        self.round_done(zone, enc, None);
                    }
                }
                Phase::Idle => self.take_a_dare(zone, enc, master),
                Phase::Cleared => {}
            }
        }
    }

    fn watch(&mut self, zone: &Zone, enc: usize, master: &Player) {
        let now = zone.tick;
        let late = zone.rate.ms_to_ticks(LATE_MS) as i32;
        let teacher = self.teacher_mut(enc);
        let Some(pupil) = teacher.pupil.as_mut() else {
            return;
        };
        let Some(p) = zone.player(pupil.id) else {
            return;
        };
        let at = p.mover.mv.origin;
        if let Some(script) = master.mover.script
            && teacher.swing.is_none_or(|s| s.started != script.started)
        {
            teacher.swing = Swing::of(script, master, at);
        }
        pupil.skilled |= uses_skill(&zone.content, p);
        let up = guard_up(p);
        if up != pupil.up {
            (pupil.up, pupil.since) = (up, now);
        }
        let thrown = tick_delta(now, p.last_hit_tick) < zone.rate.ms_to_ticks(THROWN_MS) as i32;
        // (Whoever turns the view is there, though a wall behind it lets it go nowhere.)
        let looks = (p.mover.yaw, p.mover.pitch);
        let looked = std::mem::replace(&mut pupil.looks, looks) != looks;
        let walked = !thrown && (at - pupil.at).length() > WALKS;
        if up || looked || walked || p.mover.script.is_some() {
            (pupil.acted, pupil.at) = (now, at);
        } else if thrown {
            pupil.at = at;
        }
        let held = p.mover.buttons_prev & buttons::GUARD != 0;
        let pressed = held && !pupil.held;
        pupil.held = held;
        if !pressed {
            return;
        }
        pupil.pressed = Some(now);
        let too_late = pupil.struck.take();
        if too_late.is_some_and(|at| tick_delta(now, at) <= late) {
            let id = pupil.id;
            self.teach(zone, enc, id, Lesson::Missed(Missed::Late));
        }
    }

    /// Whether a teacher breaks the fight off that is on: its pupil has left the zone, has been
    /// off his ground for `out`, or has done nothing for `IDLE_MS`. The pupil is told so.
    pub(super) fn breaks_off(&mut self, zone: &Zone, enc: usize, out: Tick) -> bool {
        let now = zone.tick;
        let teacher = self.teacher_mut(enc);
        let Some(pupil) = teacher.pupil else {
            return true;
        };
        let body = zone.player(pupil.id).filter(|p| p.alive && !p.ghost);
        let here = body.is_some_and(|p| teacher.on_ground(p.mover.mv.origin));
        teacher.gone = match here {
            true => None,
            false => teacher.gone.or(Some(now)),
        };
        let gone = teacher
            .gone
            .is_some_and(|at| tick_delta(now, at) >= out as i32);
        let idle = zone.rate.ms_to_ticks(IDLE_MS) as i32;
        let off = gone || tick_delta(now, pupil.acted) >= idle;
        if off {
            self.teach(zone, enc, pupil.id, Lesson::BreaksOff);
        }
        off
    }

    /// A teacher stands where he is again, whole, with nobody to fight: after a rest, and when a
    /// fight was broken off. He walks to his post by himself. False: the encounter has none.
    pub(super) fn teacher_stands(&mut self, zone: &mut Zone, enc: usize) -> bool {
        let Some(teacher) = &mut self.encounters[enc].teacher else {
            return false;
        };
        teacher.over();
        let id = self.master(enc);
        let Some(p) = zone.player_mut(id).filter(|p| p.alive) else {
            return false;
        };
        p.health = p.max_health();
        let slot = self.creature_ids[&id];
        self.creatures[slot].mind.calm();
        true
    }

    /// Somebody stands before an idle teacher with its guard raised at him: he takes it for a
    /// challenge, as he takes a blow.
    fn take_a_dare(&mut self, zone: &Zone, enc: usize, master: &Player) {
        let (now, at) = (zone.tick, master.mover.mv.origin);
        let dares = |p: &&Player| {
            let to = (at - p.mover.mv.origin).truncate();
            let (fwd, _) = yaw_vectors(p.mover.yaw);
            let looks = fwd.truncate().dot(to.normalize_or_zero()) >= DARES_DEG.to_radians().cos();
            p.alive
                && !p.ghost
                && p.id != master.id
                && guard_up(p)
                && looks
                && to.length() <= DARES_NEAR
        };
        let Some(p) = zone.players().find(dares) else {
            self.teacher_mut(enc).dare = None;
            return;
        };
        let teacher = self.teacher_mut(enc);
        let since = match teacher.dare {
            Some((id, since)) if id == p.id => since,
            _ => now,
        };
        teacher.dare = Some((p.id, since));
        let parry = matches!(p.sheet.kit.guard_verb(), Some(Guard::Parry(_)));
        if !parry && tick_delta(now, since) < zone.rate.ms_to_ticks(DARES_MS) as i32 {
            return;
        }
        let human = self.human_of(p.id);
        if self.refused_by(zone, enc).contains(&human) {
            self.lesson_refused(zone, human, master.id);
            return;
        }
        let slot = self.creature_ids[&master.id];
        self.creatures[slot].mind.alert(human);
        self.engage(zone, enc);
        self.lesson_begins(zone, human, master.id);
        if let Some(who) = self.who(zone, human) {
            self.encounters[enc].ledger.acted(&who, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `gm_area` as the land writes it: its middle and its whole size (units).
    fn area(o: [f32; 3], s: [f32; 3]) -> Aabb {
        let (o, h) = (Vec3::from(o), Vec3::from(s) * 0.5);
        Aabb::new(o - h, o + h)
    }

    /// Which of `named` a ground is, by name, in their order.
    fn names(ground: &[Aabb], named: &[(&'static str, Aabb)]) -> Vec<&'static str> {
        named
            .iter()
            .filter(|(_, b)| ground.contains(b))
            .map(|(n, _)| *n)
            .collect()
    }

    /// The Spar Master's post and the three ring masters', at a site whose boxes are `named`.
    fn grounds(named: &[(&'static str, Aabb)], posts: &[[f32; 3]]) -> Vec<Vec<&'static str>> {
        let boxes: Vec<Aabb> = named.iter().map(|(_, b)| *b).collect();
        posts
            .iter()
            .map(|p| names(&ground_of(&boxes, Vec3::from(*p)), named))
            .collect()
    }

    /// The monastery's three boxes (`assets/land/valley/entities.map.txt`).
    fn precinct() -> Vec<(&'static str, Aabb)> {
        vec![
            (
                "church",
                area([104256.0, 115008.0, 9792.0], [2944.0, 1408.0, 1280.0]),
            ),
            (
                "cloister",
                area([96000.0, 115712.0, 9824.0], [2048.0, 2048.0, 1280.0]),
            ),
            (
                "monastery",
                area([99120.0, 114000.0, 9773.0], [15840.0, 14880.0, 2876.0]),
            ),
        ]
    }

    #[test]
    fn inside_the_monastery_his_ground_is_the_yard_and_not_the_precinct() {
        // The training ground inside the wall (2026-12-31, TB-199): its four boxes, the Yard
        // touching the range and the Gateway, inside the monastery's box, listed before it.
        let mut named = vec![
            (
                "gateway",
                area([94528.0, 109536.0, 9452.0], [896.0, 512.0, 1384.0]),
            ),
            (
                "yard",
                area([94095.0, 111137.0, 9504.0], [2530.0, 2690.0, 1280.0]),
            ),
            (
                "range",
                area([95792.0, 111137.0, 9504.0], [864.0, 2690.0, 1280.0]),
            ),
            (
                "yard_ring",
                area([94528.0, 113474.0, 9604.0], [2560.0, 960.0, 1295.0]),
            ),
        ];
        named.extend(precinct());
        let posts = [
            [93183.0, 111777.0, 9160.0], // spar
            [94528.0, 113442.0, 9256.0], // yard
            [93632.0, 113442.0, 9256.0], // yard#2
            [95424.0, 113442.0, 9256.0], // yard#3
        ];
        let g = grounds(&named, &posts);
        assert_eq!(g[0], ["gateway", "yard", "range"]);
        for ring in &g[1..] {
            assert_eq!(ring, &["yard_ring"]);
        }
    }

    #[test]
    fn at_the_old_site_his_ground_is_what_it_was() {
        // The heart's boxes as the land had them before the move: the Yard's box misses the
        // range's and the Gateway's by half a unit (their edges rounded), so the Spar Master's
        // ground is the Yard's box alone; the rings touch nothing. No box holds another here.
        let mut named = vec![
            (
                "gateway",
                area([77760.0, 68000.0, 6795.0], [896.0, 512.0, 1355.0]),
            ),
            (
                "yard",
                area([77328.0, 69601.0, 6832.0], [2529.0, 2689.0, 1280.0]),
            ),
            (
                "range",
                area([79025.0, 69601.0, 6832.0], [864.0, 2689.0, 1280.0]),
            ),
            (
                "yard_ring",
                area([77760.0, 71938.0, 6848.0], [2561.0, 960.0, 1280.0]),
            ),
            (
                "smithy",
                area([75583.0, 74691.0, 6873.0], [1281.0, 1217.0, 1304.0]),
            ),
            (
                "market",
                area([80033.0, 74563.0, 6866.0], [1345.0, 2753.0, 1284.0]),
            ),
            (
                "green",
                area([77760.0, 74595.0, 6869.0], [2689.0, 3074.0, 1301.0]),
            ),
        ];
        named.extend(precinct());
        let posts = [
            [76415.0, 70241.0, 6488.0],
            [77760.0, 71906.0, 6504.0],
            [76864.0, 71906.0, 6504.0],
            [78656.0, 71906.0, 6504.0],
        ];
        let g = grounds(&named, &posts);
        assert_eq!(g[0], ["yard"]);
        for ring in &g[1..] {
            assert_eq!(ring, &["yard_ring"]);
        }
    }

    #[test]
    fn a_box_that_touches_or_overlaps_his_is_his_ground_as_before() {
        // As before the rule: a box that shares a face with one of his, or overlaps one without
        // holding it, hangs together with it; so does a second box the same as his.
        let b = |x0: f32, x1: f32| Aabb::new(Vec3::new(x0, 0.0, 0.0), Vec3::new(x1, 100.0, 100.0));
        let named = [
            ("his", b(0.0, 100.0)),
            ("touching", b(100.0, 200.0)),
            ("overlapping", b(150.0, 300.0)),
            ("apart", b(301.0, 400.0)),
            ("the same", b(0.0, 100.0)),
        ];
        assert_eq!(
            grounds(&named, &[[50.0, 50.0, 50.0]])[0],
            ["his", "touching", "overlapping", "the same"]
        );
        // A box round a box of his ground is not taken in, whether his post stands in it or not.
        let named = [
            ("his", b(0.0, 100.0)),
            ("round his", b(-50.0, 120.0)),
            ("beside", b(100.0, 200.0)),
            (
                "round beside",
                Aabb::new(
                    Vec3::new(90.0, -10.0, -10.0),
                    Vec3::new(250.0, 110.0, 110.0),
                ),
            ),
        ];
        assert_eq!(grounds(&named, &[[50.0, 50.0, 50.0]])[0], ["his", "beside"]);
    }
}
