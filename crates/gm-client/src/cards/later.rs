//! Results that wait for calm (CLIENT.md 4.8). A squad runs on into the next room, and a card
//! that took the pointer and the keys there killed its reader. While another fight goes on
//! the news of a result is a banner, said once; when it is calm it is the card, and what is
//! left of the banner goes. A moment's wait (the last blow has only just fallen) says
//! nothing: the card is there before a banner could be read.

use super::result::Facts;
use super::unlock;
use crate::notice::Banner;

/// How things stand around the reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Now {
    /// Nothing is fought: a card may take the pointer and the keys.
    Calm,
    /// Nothing goes on, and a blow fell a moment ago.
    Soon,
    /// Another fight is on, or the reader is down.
    Busy,
}

/// What to do about a result that waits.
#[derive(Debug, PartialEq)]
pub(crate) enum Tell {
    /// The banner, by the id it is said under.
    News(String, Box<Banner>),
    Card(Box<Facts>),
}

/// The results that wait, each with whether its news was told.
#[derive(Default)]
pub(crate) struct Later {
    held: Vec<(Facts, bool)>,
}

/// What the banner of a stage's news is said under.
pub(crate) fn news_id(stage: &str) -> String {
    format!("result.{stage}")
}

impl Later {
    /// A stage has one result that waits, the last: one fought again before it was calm and
    /// passed is passed.
    pub(crate) fn wait(&mut self, facts: Facts) {
        self.held.retain(|(f, _)| f.stage != facts.stage);
        self.held.push((facts, false));
    }

    pub(crate) fn facts(&mut self) -> impl Iterator<Item = &mut Facts> {
        self.held.iter_mut().map(|(facts, _)| facts)
    }

    /// What the pass of `stage` opened, told a moment after it: its news says it (again, if
    /// it was told without: the skill is good for the fight that is on). `false`: no result
    /// of that stage waits.
    pub(crate) fn unlocked(&mut self, stage: &str, unlock: &unlock::Facts) -> bool {
        let mut passes = self.held.iter_mut().filter(|(f, _)| f.passed);
        let Some((facts, told)) = passes.find(|(f, _)| f.stage == stage) else {
            return false;
        };
        facts.unlock = Some(unlock.clone());
        *told = false;
        true
    }

    /// Once a frame.
    pub(crate) fn step(&mut self, now: Now) -> Vec<Tell> {
        match now {
            Now::Calm => std::mem::take(&mut self.held)
                .into_iter()
                .map(|(facts, _)| Tell::Card(Box::new(facts)))
                .collect(),
            Now::Soon => Vec::new(),
            Now::Busy => self
                .held
                .iter_mut()
                .filter(|(_, told)| !told)
                .map(|(facts, told)| {
                    *told = true;
                    Tell::News(news_id(&facts.stage), Box::new(facts.news()))
                })
                .collect(),
        }
    }
}
