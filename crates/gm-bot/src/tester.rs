//! "Test, then commit" (START.md 3.1): a newcomer at the rack changes its build, one thing
//! after the other: a point from its strongest attribute to its weakest, the element, the
//! style. Each is asked of the zone as the character screen asks it, and counts when the
//! zone said yes and the body wears what was asked. `journey::Newcomer` runs it between the
//! rack's weapon and the end of the practice.

use gm_core::build::{Build, ContentPack};
use gm_core::matrix::{Aspects, Attributes, Element};
use gm_core::vocab::Mode;
use gm_net::control::{BodyChoice, BuildChoice, FromClient};

/// What is changed, in this order, by the word the report has for it.
const CHANGES: [&str; 3] = ["point", "element", "style"];
/// An ask that is not answered, or whose build does not come, is given up after this.
const ANSWER_S: u32 = 6;
/// Between two asks (the zone takes one a second), and how often a refusal is asked again.
const BETWEEN_S: u32 = 2;
const TRIES: u8 = 3;

/// A build in one word, as the gate reads it off the hub's books: the style, the five
/// attributes (STR, AGI, CON, INT, SPR), the elements' bits.
pub fn word_of(build: &Build) -> String {
    let points = build.attributes.as_array().map(|v| v.to_string());
    format!(
        "{}/{}/{}",
        build.mode.name(),
        points.join("."),
        build.aspects.0
    )
}

#[derive(Debug, Default)]
pub struct Tester {
    /// How many of [`CHANGES`] are made.
    made: usize,
    /// The ask that is out: when, and the build it is for.
    asked: Option<(u32, Build)>,
    /// The zone said yes to it.
    granted: bool,
    /// No ask before this tick.
    not_before: u32,
    refused: u8,
    /// What was refused, and why; nothing more is asked after it.
    pub failed: Option<String>,
}

impl Tester {
    /// Nothing is left to change, or a change was refused for good.
    pub fn done(&self) -> bool {
        self.made == CHANGES.len() || self.failed.is_some()
    }

    /// What was changed, one word each.
    pub fn changed(&self) -> &'static [&'static str] {
        &CHANGES[..self.made]
    }

    /// `FromZone::RespecResult`: the zone's one answer to the ask.
    pub fn hear(&mut self, answer: &Result<(), String>) {
        match answer {
            Ok(()) => self.granted = self.asked.is_some(),
            Err(why) => self.refuse(why),
        }
    }

    fn refuse(&mut self, why: &str) {
        self.asked = None;
        self.refused += 1;
        if self.refused >= TRIES {
            self.failed = Some(format!("{}: {why}", CHANGES[self.made]));
        }
    }

    /// One tick: the ask that is due, if one is. `wears`: the build of its body now.
    pub fn think(
        &mut self,
        tick: u32,
        hz: u32,
        wears: &Build,
        pack: &ContentPack,
    ) -> Option<FromClient> {
        if self.done() {
            return None;
        }
        if let Some((since, build)) = &self.asked {
            if self.granted && word_of(build) == word_of(wears) {
                (self.asked, self.granted, self.refused) = (None, false, 0);
                self.made += 1;
                self.not_before = tick + BETWEEN_S * hz;
            } else if tick - since >= ANSWER_S * hz {
                let why = match self.granted {
                    true => format!("granted, and it wears {}", word_of(wears)),
                    false => "no answer".into(),
                };
                self.refused = TRIES;
                self.refuse(&why);
            }
            return None;
        }
        if tick < self.not_before {
            return None;
        }
        self.not_before = tick + BETWEEN_S * hz;
        let choice = change(CHANGES[self.made], wears, pack);
        match choice.as_ref().map(|c| c.build(pack)) {
            Some(Ok(build)) => {
                (self.asked, self.granted) = (Some((tick, build)), false);
                choice.map(|c| FromClient::Respec(BuildChoice::Body(c)))
            }
            Some(Err(why)) => {
                self.failed = Some(why);
                None
            }
            None => {
                self.failed = Some("its build is of no body".into());
                None
            }
        }
    }
}

/// The body's build with one thing of it changed.
fn change(what: &str, wears: &Build, pack: &ContentPack) -> Option<BodyChoice> {
    let body = pack.bodies.get(wears.body? as usize)?;
    let mut to = BodyChoice {
        body: body.key.clone(),
        mode: wears.mode,
        attributes: wears.attributes,
        aspects: wears.aspects,
        actives: Vec::new(),
    };
    match what {
        "point" => {
            // From where the most of its own points lie to where the fewest do.
            let (mut points, floors) = (wears.attributes.as_array(), body.floors.as_array());
            let own = |i: &usize| points[*i] - floors[*i];
            let (from, onto) = ((0..5).max_by_key(own)?, (0..5).min_by_key(own)?);
            points[from] -= 1;
            points[onto] += 1;
            let [str_, agi, con, int, spr] = points;
            to.attributes = Attributes {
                str_,
                agi,
                con,
                int,
                spr,
            };
        }
        "element" => {
            let other = Element::ALL
                .into_iter()
                .find(|e| wears.aspects.0 & Aspects::one(*e).0 == 0)?;
            to.aspects = Aspects::one(other);
        }
        _ => {
            to.mode = match wears.mode {
                Mode::Rpg => Mode::Action,
                _ => Mode::Rpg,
            }
        }
    }
    Some(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");

    /// Every body can make the three changes: each is another valid build of the same body,
    /// and a change that is refused, or granted and not worn, is written down as such.
    #[test]
    fn a_tester_changes_three_things_and_says_what_was_refused() {
        let rate = gm_core::tick::TickRate::COMBAT;
        let pack = gm_content::load_dir(&Path::new(ASSETS).join("content"), rate).expect("content");
        for body in &pack.bodies {
            let first = BodyChoice {
                body: body.key.clone(),
                mode: body.mode,
                attributes: body.suggested,
                aspects: body.element.map_or(Aspects::NONE, Aspects::one),
                actives: Vec::new(),
            };
            let mut wears = first.build(&pack).expect("a build");
            let (mut t, mut asks) = (Tester::default(), 0);
            for tick in 0..2000 {
                if let Some(FromClient::Respec(BuildChoice::Body(c))) =
                    t.think(tick, 20, &wears, &pack)
                {
                    let next = c.build(&pack).expect("a build");
                    next.validate(&pack)
                        .unwrap_or_else(|e| panic!("{}: {e}", body.key));
                    assert_ne!(word_of(&next), word_of(&wears), "{}", body.key);
                    asks += 1;
                    t.hear(&Ok(()));
                    wears = next;
                }
            }
            assert_eq!((t.changed(), asks), (&CHANGES[..], 3), "{}", body.key);
            assert!(t.done() && t.failed.is_none());

            // Refused three times; and granted, but the body goes on in the old one.
            for (granted, what) in [(false, "point: not now"), (true, "point: granted, and")] {
                let mut t = Tester::default();
                for tick in 0..2000 {
                    if t.think(tick, 20, &wears, &pack).is_some() {
                        t.hear(&if granted {
                            Ok(())
                        } else {
                            Err("not now".into())
                        });
                    }
                }
                let why = t.failed.clone().expect("it failed");
                assert!(
                    t.done() && t.changed().is_empty() && why.starts_with(what),
                    "{why}"
                );
            }
        }
    }
}
