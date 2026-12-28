//! What a movement does with every weapon that plays it, not only with the one on the screen:
//! where one is still in a body though the game moves it out. `gm-tools content build` counts
//! such frames on every body and refuses the table for more than a few; here the three on the
//! screen are looked at, a few places a frame, once the time line's own marks are done.

use super::bodies::{Arms, Doing, Scene};
use super::desk::Desk;
use super::moves::{Asked, Move};
use super::panel::words_of;
use super::plays::Who;

/// Less than this is the margin that is kept round a body, and the box a head or a trunk is
/// taken for: today's table has the maul at 8 on the Whelp, and the build counts none of it.
const IN: f32 = 9.0;
/// So many places of a movement are looked at.
const PLACES: usize = 31;

/// A weapon in a body: which, whose, at which moment, how far.
#[derive(Clone, Debug, PartialEq)]
pub struct Through {
    pub weapon: String,
    pub body: String,
    pub at: f32,
    pub cm: f32,
}

/// The weapons that are looked at, and how far that has come.
#[derive(Default)]
pub struct Scan {
    /// None: to be begun anew.
    all: Option<Vec<(String, Move)>>,
    next: usize,
    found: Vec<Through>,
}

impl Scan {
    pub fn stale(&mut self) {
        *self = Scan::default();
    }

    pub fn done(&self) -> bool {
        (self.all.as_ref()).is_some_and(|all| self.next >= all.len() * PLACES)
    }

    /// The worst place of each weapon that goes through somebody.
    pub fn found(&self) -> &[Through] {
        &self.found
    }

    fn put(&mut self, new: Through) {
        match self.found.iter_mut().find(|t| t.weapon == new.weapon) {
            Some(old) if old.cm < new.cm => *old = new,
            Some(_) => {}
            None => self.found.push(new),
        }
    }
}

impl Desk {
    /// Every weapon that plays the movement on the screen, and as whose.
    fn played_with(&self) -> Vec<(String, Move)> {
        let Some(key) = self.movement() else {
            return Vec::new();
        };
        let names: Vec<String> = self.table.rows.blows.keys().cloned().collect();
        let mut out: Vec<(String, Move)> = Vec::new();
        for player in self.players_of(&key) {
            let weapons = match &player.who {
                Who::Hold(hold) => self.weapons_of(hold),
                _ => {
                    let known = self.abilities.iter();
                    let known = known
                        .clone()
                        .find(|a| Some(a.key.as_str()) == player.ability());
                    known.map_or(Vec::new(), |a| a.with.clone())
                }
            };
            for weapon in weapons {
                let there = self.set.holds.iter().any(|(k, _)| *k == weapon);
                if !there || out.iter().any(|(w, _)| *w == weapon) {
                    continue;
                }
                let asked = Asked {
                    weapon: &weapon,
                    hands: (self.set.hold_of(&weapon), gm_model::clips::hold::EMPTY),
                    ..self.asked(&names)
                };
                let m = asked.played(&player);
                if m.name == key {
                    out.push((weapon, m));
                }
            }
        }
        out
    }

    /// Look on for `secs` seconds.
    pub(super) fn look_through(&mut self, secs: f32) {
        let began = std::time::Instant::now();
        if self.scan.done() {
            return;
        }
        let mut scan = std::mem::take(&mut self.scan);
        let all = scan.all.take().unwrap_or_else(|| self.played_with());
        while scan.next < all.len() * PLACES && began.elapsed().as_secs_f32() < secs {
            let (weapon, m) = &all[scan.next / PLACES];
            let at = (scan.next % PLACES) as f32 * 0.1;
            let arms = Arms {
                right: weapon.clone(),
                off: None,
            };
            let scene = Scene {
                set: &self.set,
                arms: &arms,
                doing: Doing::Strikes(m),
                running: self.running,
            };
            for body in self.shown() {
                let cm = scene.stays(body, at);
                if cm >= IN {
                    scan.put(Through {
                        weapon: weapon.clone(),
                        body: body.key.clone(),
                        at,
                        cm,
                    });
                }
            }
            scan.next += 1;
        }
        scan.all = Some(all);
        self.scan = scan;
    }

    /// What goes through whom, in words.
    pub fn words_through(&self) -> Option<String> {
        let all: Vec<String> = (self.scan.found().iter())
            .map(|t| {
                let (weapon, body) = (words_of(&t.weapon), words_of(&t.body));
                format!("{weapon} in the {body} at {:.1}", t.at)
            })
            .collect();
        (!all.is_empty()).then(|| format!("Still goes through: {}", all.join(", ")))
    }
}
