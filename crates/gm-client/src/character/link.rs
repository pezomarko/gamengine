//! How a change of build travels (START.md 3.1, MATRIX.md 25): what the player wants of
//! its points, its elements and its control style is shown at once and asked of the zone
//! one ask at a time; the zone's answer is the build. The page draws `shown`; the app
//! sends what `poll` hands it and tells this of every `RespecResult` and `BuildApplied`.
//!
//! The zone takes one ask of the kind in a second and answers each exactly once
//! (MATRIX.md 25.1): presses that come faster are gathered into the next ask. An answer
//! that is late (`no answer yet: ...`) is pending, not refused: nothing more is asked
//! until the build arrives.

use gm_core::build::{Build, ContentPack};
use gm_core::matrix::{Aspects, Attributes};
use gm_core::vocab::Mode;
use gm_net::control::{BodyChoice, BuildChoice};
use gm_words::{W, w};
use web_time::{Duration, Instant};

/// The zone takes one ask of a kind in a second (gm-server `STALL_REQUEST_GAP`).
const GAP: Duration = Duration::from_millis(1100);
/// An ask the zone never answered is given up after this (its own patience with the hub
/// is ten seconds, and it says so when that is over).
const PATIENCE: Duration = Duration::from_secs(14);
/// An answer the zone called late is waited for this long.
const LATE_PATIENCE: Duration = Duration::from_secs(40);
/// How long after the own body's last blow, given or taken, the zone holds it to be in a
/// fight: the fight lock's ten seconds (ITEMS.md 5), and the fifteen an encounter stays
/// engaged after the last blow (the Yard's dummies are one).
pub const FIGHT: Duration = Duration::from_secs(15);
/// After the zone refused for a fight the client did not know of (its squad's): how long
/// the page holds its controls before it lets the player ask again.
const REFUSED_HOLD: Duration = Duration::from_secs(5);

/// The three things of a build a player changes; the rest is the body's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub mode: Mode,
    pub attributes: Attributes,
    pub aspects: Aspects,
}

impl Choice {
    pub fn of(build: &Build) -> Choice {
        Choice {
            mode: build.mode,
            attributes: build.attributes,
            aspects: build.aspects,
        }
    }

    /// The build this choice is for the body of `own` (`Build::of_body`, as the zone and
    /// the hub make it): the numbers a page shows before the zone has answered are this
    /// build's, by the code the zone runs.
    pub fn build(&self, pack: &ContentPack, own: &Build) -> Build {
        own.body
            .and_then(|body| {
                Build::of_body(
                    pack,
                    body,
                    self.mode,
                    self.attributes,
                    self.aspects,
                    Vec::new(),
                )
                .ok()
            })
            .unwrap_or_else(|| own.clone())
    }
}

/// What the zone says when a change is refused, in its own old voice (gm-server
/// `zone/words.rs`), and the table's sentence for each (`said.*`: the servers' sweep
/// makes them one). A sentence that is not here is shown as the zone said it.
const ZONE_SAYS: &[(&str, W)] = &[
    ("not in a fight: wait a moment", W::SaidNotInFightText),
    (
        "not while the fight goes on: you or your squad are in it",
        W::SaidBuildFightGoesOnText,
    ),
    (
        "one thing at a time: try again in a moment",
        W::SaidOneAtATimeText,
    ),
    ("not now", W::SaidNotNowText),
    (
        "your inventory is full: make room for two things and change again",
        W::SaidBuildNoRoomText,
    ),
    (
        "your build was bound at the rite and cannot change",
        W::SaidBuildBoundText,
    ),
];

/// The zone's patience with the hub is over: the change is pending, not refused.
fn is_late(said: &str) -> bool {
    said.starts_with("no answer yet") || said == w(W::SaidBuildLateText)
}

/// A refusal for a fight: the own body's or its squad's.
fn is_fight(said: &str) -> bool {
    [ZONE_SAYS[0], ZONE_SAYS[1]]
        .iter()
        .any(|(zone, table)| said == *zone || said == w(*table))
}

/// A refusal as the page says it: the table's sentence where the zone's is known, else
/// the zone's own with a capital and a full stop.
fn said_of(said: &str) -> String {
    if let Some((_, table)) = ZONE_SAYS.iter().find(|(zone, _)| *zone == said) {
        return w(*table).to_string();
    }
    let mut out = String::with_capacity(said.len() + 1);
    let mut chars = said.chars();
    if let Some(first) = chars.next() {
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
    }
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// The live build between a page and its zone.
#[derive(Default)]
pub struct BuildLink {
    /// What the player wants that has not been asked yet.
    want: Option<Choice>,
    /// What the zone was asked and has not answered.
    asked: Option<Choice>,
    asked_at: Option<Instant>,
    /// What the zone took for a body that is down: worn when it stands up
    /// (`BuildApplied` comes at the respawn).
    taken: Option<Choice>,
    /// The zone said the answer is late, and when.
    late: Option<Instant>,
    /// What to say under the strip (WORDS.md 3.7: until the next action), and whether it
    /// is a refusal.
    said: Option<(String, bool)>,
    /// The own body's last blow, given or taken.
    fought: Option<Instant>,
    /// The zone refused for a fight this client did not see: the controls rest until then.
    held: Option<Instant>,
}

impl BuildLink {
    /// The choice the page shows: what is wanted, else what is asked or taken, else the
    /// zone's own.
    pub fn shown(&self, zone: &Build) -> Choice {
        self.want
            .or(self.asked)
            .or(self.taken)
            .unwrap_or_else(|| Choice::of(zone))
    }

    /// A change is on its way: wanted or asked, and not answered.
    pub fn changing(&self) -> bool {
        self.want.is_some() || self.asked.is_some()
    }

    /// The player set the build to `to` (a press on the page): shown from now on, asked
    /// when the zone takes the next ask. What was said of the last change is said no more.
    pub fn change(&mut self, to: Choice, zone: &Build) {
        self.said = None;
        let settled = self
            .asked
            .or(self.taken)
            .unwrap_or_else(|| Choice::of(zone));
        self.want = (to != settled).then_some(to);
    }

    /// What to send the zone now, if anything: the wanted choice, once the last ask is
    /// answered and a second has passed since it was made.
    pub fn poll(&mut self, body: &str, now: Instant) -> Option<BuildChoice> {
        if self.asked.is_some() || self.late.is_some() {
            return None;
        }
        if self
            .asked_at
            .is_some_and(|at| now.saturating_duration_since(at) < GAP)
        {
            return None;
        }
        let want = self.want.take()?;
        self.asked = Some(want);
        self.asked_at = Some(now);
        Some(BuildChoice::Body(BodyChoice {
            body: body.to_string(),
            mode: want.mode,
            attributes: want.attributes,
            aspects: want.aspects,
            actives: Vec::new(),
        }))
    }

    /// `RespecResult`: the zone's one answer to the ask. `false`: nothing was asked from
    /// here (the arena's keys ask for presets), and the answer is somebody else's to say.
    pub fn answered(&mut self, result: &Result<(), String>, zone: &Build, now: Instant) -> bool {
        let Some(asked) = self.asked else {
            return false;
        };
        match result {
            Ok(()) => {
                self.asked = None;
                // A body that is down wears it when it stands up: shown until then.
                self.taken = (Choice::of(zone) != asked).then_some(asked);
                if self.want.is_none() {
                    self.said = Some((w(W::SaidBuildSavedText).to_string(), false));
                }
            }
            Err(why) if is_late(why) => {
                self.late = Some(now);
                self.said = Some((w(W::SaidBuildLateText).to_string(), false));
            }
            Err(why) => {
                self.asked = None;
                self.want = None;
                if is_fight(why) {
                    self.held = Some(now + REFUSED_HOLD);
                }
                self.said = Some((said_of(why), true));
            }
        }
        true
    }

    /// `BuildApplied`: the body wears a build. What was taken for later is worn now, and
    /// an answer that was late has come.
    pub fn applied(&mut self) {
        self.taken = None;
        if self.late.take().is_some() {
            self.asked = None;
            if self.want.is_none() {
                self.said = Some((w(W::SaidBuildSavedText).to_string(), false));
            }
        }
    }

    /// The own body gave or took a blow.
    pub fn fought(&mut self, now: Instant) {
        self.fought = Some(now);
    }

    /// Once a frame: an ask nobody answered is given up, and said.
    pub fn tick(&mut self, now: Instant) {
        let since = |at: Option<Instant>| at.map(|at| now.saturating_duration_since(at));
        if self.late.is_some() {
            if since(self.late).is_some_and(|d| d > LATE_PATIENCE) {
                self.late = None;
                self.asked = None;
                self.want = None;
                self.said = Some((w(W::SaidBuildLateRefusedText).to_string(), true));
            }
        } else if self.asked.is_some() && since(self.asked_at).is_some_and(|d| d > PATIENCE) {
            self.asked = None;
            self.want = None;
            self.said = Some((w(W::SaidNoAnswerText).to_string(), true));
        }
    }

    /// Why the page's controls are off now, as far as the travel knows: a late answer is
    /// waited for, or the body is in a fight (the zone would refuse: MATRIX.md 25.1).
    pub fn why_off(&self, now: Instant) -> Option<&'static str> {
        if self.late.is_some() {
            return Some(w(W::UiMeWait));
        }
        let fighting = self
            .fought
            .is_some_and(|at| now.saturating_duration_since(at) < FIGHT)
            || self.held.is_some_and(|until| now < until);
        fighting.then(|| w(W::BuildInFight))
    }

    /// What is said under the strip, and whether it is a refusal.
    pub fn said(&self) -> Option<(&str, bool)> {
        self.said.as_ref().map(|(text, bad)| (text.as_str(), *bad))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::sim::test_content;
    use gm_core::tick::TickRate;

    fn body_build(pack: &ContentPack) -> Build {
        let body = pack.bodies.first().expect("a body");
        Build::of_body(
            pack,
            0,
            body.mode,
            body.suggested,
            Aspects::NONE,
            Vec::new(),
        )
        .expect("the body's own build")
    }

    fn more(c: Choice) -> Choice {
        let [s, a, co, i, sp] = c.attributes.as_array();
        Choice {
            attributes: Attributes::new(s - 1, a, co, i, sp),
            ..c
        }
    }

    /// Presses faster than the zone takes asks are one ask each second, each the latest
    /// wish; what is shown is the wish all along, and the answer leaves nothing pending.
    #[test]
    fn presses_are_gathered_into_one_ask_at_a_time() {
        let pack = test_content::pack(TickRate::TOWN);
        let mut zone = body_build(&pack);
        let mut link = BuildLink::default();
        let t0 = Instant::now();
        let first = more(Choice::of(&zone));
        link.change(first, &zone);
        assert_eq!(link.shown(&zone), first);
        let sent = link
            .poll("brute", t0)
            .expect("the first press is asked at once");
        let BuildChoice::Body(choice) = &sent else {
            panic!("{sent:?}")
        };
        assert_eq!(choice.attributes, first.attributes);
        assert!(choice.actives.is_empty());
        // Two more presses before the answer: shown, not asked.
        let third = more(more(first));
        link.change(more(first), &zone);
        link.change(third, &zone);
        assert_eq!(link.shown(&zone), third);
        assert_eq!(link.poll("brute", t0 + Duration::from_millis(200)), None);
        // The answer: `BuildApplied`, then `RespecResult`.
        zone = first.build(&pack, &zone);
        link.applied();
        assert!(link.answered(&Ok(()), &zone, t0 + Duration::from_millis(300)));
        assert_eq!(link.shown(&zone), third);
        // Not within the zone's second.
        assert_eq!(link.poll("brute", t0 + Duration::from_millis(900)), None);
        let again = link.poll("brute", t0 + Duration::from_millis(1200));
        let Some(BuildChoice::Body(choice)) = again else {
            panic!("{again:?}")
        };
        assert_eq!(choice.attributes, third.attributes);
        zone = third.build(&pack, &zone);
        link.applied();
        assert!(link.answered(&Ok(()), &zone, t0 + Duration::from_millis(1300)));
        assert!(!link.changing());
        assert_eq!(link.shown(&zone), Choice::of(&zone));
        assert_eq!(link.said(), Some((w(W::SaidBuildSavedText), false)));
    }

    /// A refusal puts the page back on the zone's build and is said in the table's
    /// sentence; a fight the client did not see holds the controls for a moment.
    #[test]
    fn a_refusal_is_the_zones_build_again_and_a_sentence() {
        let pack = test_content::pack(TickRate::TOWN);
        let zone = body_build(&pack);
        let mut link = BuildLink::default();
        let t0 = Instant::now();
        link.change(more(Choice::of(&zone)), &zone);
        link.poll("brute", t0).expect("asked");
        let refusal = Err("not while the fight goes on: you or your squad are in it".to_string());
        assert!(link.answered(&refusal, &zone, t0));
        assert_eq!(link.shown(&zone), Choice::of(&zone));
        assert_eq!(link.said(), Some((w(W::SaidBuildFightGoesOnText), true)));
        assert_eq!(link.why_off(t0), Some(w(W::BuildInFight)));
        assert_eq!(link.why_off(t0 + REFUSED_HOLD + GAP), None);
        // The next press clears what was said.
        link.change(more(Choice::of(&zone)), &zone);
        assert_eq!(link.said(), None);
    }

    /// "No answer yet" is pending: the wish stays shown, nothing more is asked, and the
    /// build that arrives ends the wait.
    #[test]
    fn a_late_answer_is_waited_for_and_not_asked_again() {
        let pack = test_content::pack(TickRate::TOWN);
        let mut zone = body_build(&pack);
        let mut link = BuildLink::default();
        let t0 = Instant::now();
        let wish = more(Choice::of(&zone));
        link.change(wish, &zone);
        link.poll("brute", t0).expect("asked");
        let late = Err("no answer yet: your build changes when it comes".to_string());
        assert!(link.answered(&late, &zone, t0 + Duration::from_secs(10)));
        assert_eq!(link.shown(&zone), wish);
        assert_eq!(
            link.why_off(t0 + Duration::from_secs(11)),
            Some(w(W::UiMeWait))
        );
        assert_eq!(link.said(), Some((w(W::SaidBuildLateText), false)));
        link.change(more(wish), &zone);
        assert_eq!(link.poll("brute", t0 + Duration::from_secs(12)), None);
        zone = wish.build(&pack, &zone);
        link.applied();
        assert_eq!(link.why_off(t0 + Duration::from_secs(13)), None);
        assert!(link.poll("brute", t0 + Duration::from_secs(13)).is_some());
        assert_eq!(link.shown(&zone), more(wish));
    }

    /// An answer to nothing this page asked (the arena's keys) is not its to say; a body
    /// that is down wears what the zone took when it stands up; an own blow holds the
    /// controls for as long as the zone holds the body to be fighting.
    #[test]
    fn the_rest_of_the_travel() {
        let pack = test_content::pack(TickRate::TOWN);
        let zone = body_build(&pack);
        let mut link = BuildLink::default();
        let t0 = Instant::now();
        assert!(!link.answered(&Ok(()), &zone, t0));
        let wish = more(Choice::of(&zone));
        link.change(wish, &zone);
        link.poll("brute", t0).expect("asked");
        // Down: `Ok` and no `BuildApplied` yet.
        assert!(link.answered(&Ok(()), &zone, t0));
        assert_eq!(link.shown(&zone), wish);
        assert!(!link.changing());
        assert_eq!(link.poll("brute", t0 + Duration::from_secs(5)), None);
        link.applied();
        assert_eq!(link.shown(&zone), Choice::of(&zone));
        link.fought(t0);
        assert_eq!(
            link.why_off(t0 + Duration::from_secs(14)),
            Some(w(W::BuildInFight))
        );
        assert_eq!(link.why_off(t0 + Duration::from_secs(16)), None);
        // An ask nobody answers is given up and said.
        link.change(wish, &zone);
        link.poll("brute", t0 + Duration::from_secs(20))
            .expect("asked");
        link.tick(t0 + Duration::from_secs(36));
        assert_eq!(link.said(), Some((w(W::SaidNoAnswerText), true)));
        assert_eq!(link.shown(&zone), Choice::of(&zone));
    }
}
