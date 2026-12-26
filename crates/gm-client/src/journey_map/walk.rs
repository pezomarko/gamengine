//! What is said of a character's journey: which stages are passed, where it stands, what
//! a stage gives and why the way to one is not shown. The map and the Journey tab of my
//! character's window (`character/journey.rs`) both say it from here, so they cannot say
//! two things of one stage.

use gm_core::build::{AbilityDef, Build, ContentPack, StageDef, Worn, opens};
use gm_core::trial::TrialDef;
use gm_net::control::Journey;
use gm_words::{W, find, say};

/// How a stage stands to the character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Done,
    Now,
    Later,
}

/// The journey as the zone and the pack say it.
#[derive(Clone, Copy)]
pub(crate) struct Walk<'a> {
    /// The stages, their trials and the abilities: the pack's.
    pub pack: &'a ContentPack,
    /// `None`: the zone has not said.
    pub journey: Option<&'a Journey>,
    /// The own hand has landed a blow here: the first stage is that, and the zone's word
    /// of it may be a moment behind.
    pub struck: bool,
    pub build: &'a Build,
    pub worn: &'a Worn,
}

impl<'a> Walk<'a> {
    pub fn stages(&self) -> &'a [StageDef] {
        &self.pack.stages
    }

    pub fn passed(&self, stage: &StageDef) -> bool {
        self.journey.is_some_and(|j| j.has(&stage.trial))
            || (self.struck && stage.trial == gm_net::control::ARRIVAL)
    }

    /// Where the character stands: the first stage not passed.
    pub fn now(&self) -> Option<usize> {
        self.stages().iter().position(|s| !self.passed(s))
    }

    /// How many of the stages are passed.
    pub fn done(&self) -> usize {
        self.stages().iter().filter(|s| self.passed(s)).count()
    }

    pub fn bound(&self) -> bool {
        self.journey.is_some_and(|j| j.bound)
    }

    pub fn state(&self, stage: usize) -> State {
        match self.stages().get(stage) {
            Some(s) if self.passed(s) => State::Done,
            _ if self.now() == Some(stage) => State::Now,
            _ => State::Later,
        }
    }

    /// The cell of the bar a stage's pass opens (the table's key for it, and the kind
    /// whose glyph stands for it) and the ability these hands would find there, where
    /// that is known: the signature's is not before the Rite.
    pub fn opens(
        &self,
        stage: &StageDef,
    ) -> Option<(&'static str, &'static str, Option<&'a AbilityDef>)> {
        let (cell, kind, index) = if stage.opens & opens::SECOND != 0 {
            let second = self.worn.secondary.unwrap_or(self.build.secondary);
            ("secondary", "second", Some(second))
        } else if stage.opens & opens::SPELL != 0 {
            ("weapon", "spell", self.worn.spell)
        } else if stage.opens & opens::SIGNATURE != 0 {
            ("signature", "signature", self.worn.essence)
        } else {
            return None;
        };
        Some((
            cell,
            kind,
            index.and_then(|i| self.pack.abilities.get(i as usize)),
        ))
    }

    /// What a stage gives, in the table's line for it (`stage.<key>.gives`), with the
    /// cell it opens and the ability that will stand there; the cell's name alone while
    /// the ability is not known (`Signature. The Arena opens.`).
    pub fn gives(&self, stage: &StageDef) -> String {
        let line = find("stage", &stage.key, "gives").unwrap_or("");
        let Some((cell, _, unlock)) = self.opens(stage) else {
            return line.to_string();
        };
        let cell = find("cell", cell, "name").unwrap_or("");
        match unlock {
            Some(def) => {
                let name = crate::words::ability_name(&def.key, &def.ability.name);
                gm_words::fill(
                    line,
                    &[("cell", cell.into()), ("unlock", name.as_str().into())],
                )
            }
            None if find("stage", &stage.key, "gives_none").is_some() => {
                find("stage", &stage.key, "gives_none")
                    .unwrap_or("")
                    .to_string()
            }
            None => gm_words::fill(&line.replace(": {unlock}", ""), &[("cell", cell.into())]),
        }
    }

    /// The trial whose pass completes a stage.
    pub fn trial(&self, stage: &StageDef) -> Option<&'a TrialDef> {
        self.pack.trials.iter().find(|t| t.key == stage.trial)
    }

    /// What makes a stage's fight one's own, in words (START.md 5); `None` where it asks for
    /// no part.
    pub fn part_rule(&self, stage: &StageDef) -> Option<String> {
        let trial = self.trial(stage)?;
        let acts = [trial.acts.struck, trial.acts.guarded, trial.acts.mended];
        (trial.own > 0).then(|| gm_words::part::rule(trial.own, acts, trial.wash))
    }

    /// Why the way to a stage is not shown: it is done, or another comes first (a room
    /// is shut to whoever has not passed the ones before it, and the objective's line
    /// never names what cannot be done yet). `None`: it is the stage to go to.
    pub fn way_off(&self, stage: usize) -> Option<String> {
        let def = self.stages().get(stage)?;
        match self.state(stage) {
            State::Now => None,
            State::Done => find("stage", &def.key, "done").map(str::to_string),
            State::Later => Some(self.opens_after(stage)),
        }
    }

    /// When a later stage opens, as a sentence: after the one before it. (It said the one
    /// the character stands at until 2026-12-25, and the Rite "opens after Arrival" is not so.)
    pub fn opens_after(&self, stage: usize) -> String {
        let before = stage.checked_sub(1).and_then(|i| self.stages().get(i));
        let first = before.map_or("", |s| stage_name(s));
        let first = gm_words::in_sentence(first);
        say(W::UiTravelLockStage, &[("stage", first.as_str().into())])
    }
}

/// A stage's name for a player.
pub(crate) fn stage_name(stage: &StageDef) -> &str {
    find("stage", &stage.key, "name").unwrap_or(&stage.name)
}
