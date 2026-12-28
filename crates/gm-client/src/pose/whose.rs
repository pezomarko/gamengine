//! Whose a carry and a guard are. A hold has one of each, and every weapon of the hold has
//! it: what is set for the scythe is set for the great axe. A weapon that is to be carried
//! otherwise has its own (`[prop.KEY]`'s `stance` and `guard`, in the place of its hold's),
//! and from then on what is set here is no other weapon's.

use gm_content::grips::StanceRow;

use super::desk::{Desk, What};
use super::panel::words_of;
use super::table::Rows;
use super::verdict::Word;

/// Names in a row as they are said: `the Greataxe, Maul and Scythe`.
pub fn listed(keys: &[String]) -> String {
    let names: Vec<String> = keys.iter().map(|k| words_of(k)).collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => format!("the {one}"),
        [most @ .., last] => format!("the {} and {last}", most.join(", ")),
    }
}

/// A sentence's first letter made a capital.
pub fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// The carry (the guard) a weapon has in these rows: its own where it has one, else its
/// hold's.
fn stance_in<'a>(rows: &'a Rows, hold: &str, weapon: &str, guard: bool) -> Option<&'a StanceRow> {
    let own = rows.props.get(weapon).and_then(|p| match guard {
        true => p.guard.as_ref(),
        false => p.stance.as_ref(),
    });
    let held = rows.holds.get(hold).and_then(|h| match guard {
        true => h.guard.as_ref(),
        false => h.stance.as_ref(),
    });
    own.or(held)
}

impl Desk {
    /// Whether what is looked at is a guard, a carry, or neither.
    fn stood(&self) -> Option<bool> {
        match self.what {
            What::Carry => Some(false),
            What::Guard => Some(true),
            _ => None,
        }
    }

    /// The carry, or the guard, of the weapon on the screen.
    pub(super) fn stance_row(&self, guard: bool) -> Option<&StanceRow> {
        stance_in(&self.table.rows, &self.hold, &self.weapon, guard)
    }

    /// The same as the file has it: the weapon's own where the weapon has one now (none where
    /// the file has none of it yet), else its hold's.
    pub(super) fn stance_saved(&self, guard: bool) -> Option<&StanceRow> {
        let saved = &self.table.saved;
        match self.has_own(&self.weapon, guard) {
            true => saved.props.get(&self.weapon).and_then(|p| match guard {
                true => p.guard.as_ref(),
                false => p.stance.as_ref(),
            }),
            false => saved.holds.get(&self.hold).and_then(|h| match guard {
                true => h.guard.as_ref(),
                false => h.stance.as_ref(),
            }),
        }
    }

    /// The row that is set: the weapon's own, or its hold's.
    pub(super) fn stance_mut(&mut self, guard: bool) -> Option<&mut StanceRow> {
        let own = self.has_own_in(guard);
        let rows = &mut self.table.rows;
        if own {
            let row = rows.props.get_mut(&self.weapon)?;
            return match guard {
                true => row.guard.as_mut(),
                false => row.stance.as_mut(),
            };
        }
        let row = rows.holds.get_mut(&self.hold)?;
        match guard {
            true => row.guard.as_mut(),
            false => row.stance.as_mut(),
        }
    }

    fn has_own_in(&self, guard: bool) -> bool {
        self.has_own(&self.weapon, guard)
    }

    fn has_own(&self, weapon: &str, guard: bool) -> bool {
        self.table
            .rows
            .props
            .get(weapon)
            .is_some_and(|p| match guard {
                true => p.guard.is_some(),
                false => p.stance.is_some(),
            })
    }

    /// Whether the carry (the guard) that is looked at is the weapon's own. None where
    /// neither is looked at, or the hold has it not.
    pub fn own(&self) -> Option<bool> {
        let guard = self.stood()?;
        self.stance_row(guard)?;
        Some(self.has_own_in(guard))
    }

    /// The weapons of the hold that have the hold's carry (its guard): all but those with one
    /// of their own. Empty where neither is looked at.
    pub fn sharers(&self) -> Vec<String> {
        let Some(guard) = self.stood() else {
            return Vec::new();
        };
        let all = self.weapons().into_iter();
        all.filter(|w| !self.has_own(w, guard)).collect()
    }

    /// Whether there is anything to choose: a hold of one weapon has one carry whatever is said.
    pub fn shares(&self) -> bool {
        self.own().is_some() && self.weapons().len() > 1
    }

    /// Whose what is set is, in a sentence.
    pub fn words_of_whose(&self) -> String {
        let what = if self.what == What::Guard {
            "guard"
        } else {
            "carry"
        };
        let this = words_of(&self.weapon);
        let mut others = self.sharers();
        others.retain(|w| *w != self.weapon);
        match (self.own(), others.is_empty()) {
            (Some(true), true) => format!("The {this}'s own {what}."),
            (Some(true), false) => {
                let keep = if others.len() == 1 { "keeps" } else { "keep" };
                let theirs = if others.len() == 1 { "its" } else { "theirs" };
                let others = listed(&others);
                let others = capital(&others);
                format!("The {this}'s own {what}. {others} {keep} {theirs}.")
            }
            (_, true) => format!("The {what} of the {this}."),
            (_, false) => {
                let all = listed(&self.sharers());
                format!("One {what} for {all}: set here, it is set for all of them.")
            }
        }
    }

    /// The weapon on the screen has a carry (a guard) of its own from here on: the one it is
    /// seen with. What was changed of the hold's and not saved goes with it, so that the
    /// others of the hold have what the file has again.
    pub fn take_own(&mut self) {
        let Some(guard) = self.stood() else { return };
        if self.own() != Some(false) || !self.shares() {
            return;
        }
        let Some(seen) = self.stance_row(guard).cloned() else {
            return;
        };
        let saved = self.table.saved.holds.get(&self.hold);
        let saved = saved.and_then(|h| match guard {
            true => h.guard.clone(),
            false => h.stance.clone(),
        });
        let moved = saved.as_ref().is_some_and(|s| *s != seen);
        self.keep();
        let rows = &mut self.table.rows;
        if let Some(row) = rows.props.get_mut(&self.weapon) {
            match guard {
                true => row.guard = Some(seen),
                false => row.stance = Some(seen),
            }
        }
        if let (true, Some(hold)) = (moved, rows.holds.get_mut(&self.hold)) {
            match guard {
                true => hold.guard = saved,
                false => hold.stance = saved,
            }
        }
        self.changed();
        let what = if guard { "guard" } else { "carry" };
        let this = words_of(&self.weapon);
        let others = match moved {
            true => "the others of the hold have theirs as it was saved",
            false => "what is set here is no other weapon's",
        };
        self.say(
            format!("The {this} has a {what} of its own now: {others}"),
            false,
        );
    }

    /// The weapon's own carry (guard) taken away: it has its hold's again.
    pub fn give_own(&mut self) {
        let Some(guard) = self.stood() else { return };
        if self.own() != Some(true) {
            return;
        }
        self.keep();
        if let Some(row) = self.table.rows.props.get_mut(&self.weapon) {
            match guard {
                true => row.guard = None,
                false => row.stance = None,
            }
        }
        self.changed();
        let what = if guard { "guard" } else { "carry" };
        let this = words_of(&self.weapon);
        let words = format!("The {this} has the {what} of its hold again: its own is taken away");
        self.say(words, false);
    }

    /// The weapons that have this carry (this guard) with the one on the screen and that the
    /// game's build refuses, while it takes the one on the screen: what is seen is fine, and
    /// what is wrong is another weapon in the same pose. Empty where the weapon's is its own,
    /// where it is refused itself, and where something else is wrong.
    pub fn refused_with_it(&self) -> Vec<String> {
        let Some(guard) = self.stood() else {
            return Vec::new();
        };
        if self.own() != Some(false) || !self.wrong.is_empty() || !self.refused_now().is_empty() {
            return Vec::new();
        }
        let Word::Refuses(all) = self.build.word() else {
            return Vec::new();
        };
        if all.iter().any(|r| r.over.weapon == self.weapon) {
            return Vec::new();
        }
        let sharers = self.sharers();
        let mut out: Vec<String> = Vec::new();
        for r in all.iter().filter(|r| r.who.is_none()) {
            let stance = r.stance.strip_prefix("running ").unwrap_or(&r.stance);
            let guards = matches!(stance, "guard" | "parry");
            let put_away = matches!(stance, "idle_back" | "run_back");
            let weapon = &r.over.weapon;
            if guards == guard && !put_away && sharers.contains(weapon) && !out.contains(weapon) {
                out.push(weapon.clone());
            }
        }
        out
    }

    /// The bench turned to another weapon of the hold, what is looked at kept.
    pub fn turn_to(&mut self, weapon: &str) {
        if self.weapons().iter().any(|w| w == weapon) {
            let what = self.what;
            self.take_weapon(weapon);
            if self.what != what {
                self.set_what(what);
            }
        }
    }
}
