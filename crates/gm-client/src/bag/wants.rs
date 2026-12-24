//! What was asked of the inventory faster than the zone takes it (ITEMS.md 5 and 6.1). A
//! zone takes one wear or take-off a session at a time and one a second, and answers any
//! other with "one thing at a time"; a player who drags a helm and then a jerkin within a
//! second would lose the second without a word. So nothing is asked of the zone while an
//! ask is out or the second has not passed: it waits here, in the order it was asked,
//! shown as waiting on its cell and in the place it goes to, and is sent when it may go.
//! Nothing is asked twice; what is not sent yet is dropped when the window is left or the
//! body dies. The bar's cells go to the hub the same way: the last arrangement asked for
//! while an answer was out is the one sent.

use std::collections::VecDeque;

use super::*;

/// The most that waits to be sent: the last few asks.
pub(super) const WANTS: usize = 4;
/// How often a wear the zone turned away as too soon is sent again before its refusal is
/// said. (The zone's second and this screen's are two clocks.)
const AGAIN: u8 = 2;
/// The zone's words for an ask that came while another was out or inside its second
/// (`gm-server` `zone/words.rs` `BUSY`, and the table's `said.one_at_a_time` once the zone
/// says it from there): not a refusal of the thing, only of the moment. They begin so.
const TOO_SOON: &str = "one thing at a time";

/// A thing to put on or take off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Want {
    /// Into its own place, or a named one (`PLACE_*`: a sword into the left hand).
    Wear {
        item: i64,
        place: Option<u8>,
    },
    TakeOff {
        item: i64,
    },
}

impl Want {
    pub fn item(self) -> i64 {
        match self {
            Want::Wear { item, .. } | Want::TakeOff { item } => item,
        }
    }

    /// What is said of the thing while this waits: `Wearing...`, `Taking off...`.
    pub fn words(self) -> &'static str {
        w(match self {
            Want::Wear { .. } => W::UiInventoryWearing,
            Want::TakeOff { .. } => W::UiInventoryTakingOff,
        })
    }
}

/// The asks that wait, and the one that is out.
#[derive(Default)]
pub(super) struct Wants {
    waiting: VecDeque<Want>,
    /// The one the zone has been asked and has not answered.
    out: Option<Want>,
    /// How often the one out was sent again after the zone called it too soon.
    again: u8,
}

impl Wants {
    /// What is wanted of this thing and not answered yet: waiting, or out.
    pub fn of(&self, item: i64) -> Option<Want> {
        self.out
            .into_iter()
            .chain(self.waiting.iter().copied())
            .find(|w| w.item() == item)
    }

    /// Everything wanted and not answered yet, the one out first.
    pub fn all(&self) -> impl Iterator<Item = Want> + '_ {
        self.out.into_iter().chain(self.waiting.iter().copied())
    }

    /// No more can wait.
    pub fn full(&self) -> bool {
        self.waiting.len() >= WANTS
    }

    /// Ask for it: it waits its turn. `false`: something is wanted of that thing already,
    /// or no more can wait, and nothing was added.
    pub fn ask(&mut self, want: Want) -> bool {
        if self.of(want.item()).is_some() || self.full() {
            return false;
        }
        self.waiting.push_back(want);
        true
    }

    /// What is not sent yet is forgotten (the window was left, the body died).
    pub fn drop_unsent(&mut self) {
        self.waiting.clear();
    }

    /// The next to send, now that the zone would take one: the first that is still true
    /// of what is carried (a thing that went, or is worn already, wants nothing). It is
    /// out from now on.
    fn next(&mut self, items: &[ItemSummary]) -> Option<(Want, ItemSummary)> {
        while let Some(want) = self.waiting.pop_front() {
            let Some(item) = items.iter().find(|i| i.id == want.item()) else {
                continue;
            };
            let moot = match want {
                Want::Wear { place, .. } => item.worn && place.is_none_or(|p| p == item.worn_in),
                Want::TakeOff { .. } => !item.worn,
            };
            if !moot {
                self.out = Some(want);
                return Some((want, item.clone()));
            }
        }
        None
    }

    /// The zone answered the one that was out. `true`: it called it too soon, and it
    /// waits again at the head of the line to be sent once more; nothing is to be said.
    fn answered(&mut self, result: &Result<(), String>) -> bool {
        let out = self.out.take();
        let too_soon =
            matches!(result, Err(why) if why.trim().to_lowercase().starts_with(TOO_SOON));
        match out {
            Some(want) if too_soon && self.again < AGAIN => {
                self.again += 1;
                self.waiting.push_front(want);
                true
            }
            _ => {
                self.again = 0;
                false
            }
        }
    }
}

impl Bag {
    /// What is not sent yet is forgotten: the body died (the app says so), or the page
    /// was left.
    pub fn drop_unsent(&mut self) {
        self.wants.drop_unsent();
        self.bar_wanted = None;
    }

    /// Why nothing more can be asked of this thing now, or of anything: something is
    /// wanted of it already, the line is full, or what is shown may be out of date.
    pub(super) fn may_not_want(&self, item: &ItemSummary) -> Option<&'static str> {
        if self.old.contains(&true) && self.asks.is_empty() {
            Some(w(W::UiInventoryStale))
        } else if self.wants.of(item.id).is_some() || self.wants.full() {
            Some(w(W::UiInventoryWhyWait))
        } else {
            None
        }
    }

    /// Put it in the line, if it may be.
    pub(super) fn want(&mut self, want: Want, items: &[ItemSummary]) {
        let known = items.iter().find(|i| i.id == want.item());
        if known.is_some_and(|i| self.may_not_want(i).is_none()) && self.wants.ask(want) {
            self.notice.clear();
        }
    }

    /// The pending wear into a place of the body, if there is one: the thing, for the
    /// place to show it before the zone has answered.
    pub(super) fn wanted_in<'i>(
        &self,
        place: u8,
        items: &'i [ItemSummary],
    ) -> Option<&'i ItemSummary> {
        self.wants.all().find_map(|want| {
            let Want::Wear { item, place: named } = want else {
                return None;
            };
            let item = items.iter().find(|i| i.id == item)?;
            (named.unwrap_or(item.place) == place).then_some(item)
        })
    }

    /// Send the next wear or take-off, when the zone would take it: nothing is out, its
    /// second has passed, and what is shown is the hub's latest word.
    pub(super) fn send_next(&mut self, items: &[ItemSummary]) -> Option<BagAction> {
        if !(self.ready() && self.wearing.free(self.now)) {
            return None;
        }
        let (want, item) = self.wants.next(items)?;
        self.wearing.begin(item.id, self.now);
        Some(match want {
            Want::TakeOff { item } => BagAction::TakeOff { item },
            Want::Wear { item: id, place } => match place.filter(|p| *p != item.place) {
                Some(place) => BagAction::WearIn { item: id, place },
                None => BagAction::Wear { item: id },
            },
        })
    }

    /// Send the bar's cells as last arranged, when the hub would take them.
    pub(super) fn send_bar(&mut self, hub: &dyn HubApi) {
        if self.ready()
            && let Some(cells) = self.bar_wanted.take()
        {
            self.ask(
                hub,
                Ask::Change(w(W::UiInventoryBarSet)),
                PlayerEcon::SetBar { cells },
            );
            self.notice.clear();
        }
    }

    /// The zone answered the wear that was out: `true` when it only called it too soon,
    /// and it goes again by itself.
    pub(super) fn wear_answered(&mut self, result: &Result<(), String>) -> bool {
        self.wants.answered(result)
    }
}
