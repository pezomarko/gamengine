//! The squad's card: who is lent at the Dungeon's door, said once a character (CLIENT.md
//! 4.10). Until 2026-12-25 three bodies with names stood there, and one sentence said that
//! they follow.

use super::*;
use crate::cards::squad::{Facts, Mate};
use crate::notice::CARD_SQUAD;
use crate::teach::SQUAD;

impl App {
    /// The first time the character has companions the zone lends it, in peace: the card.
    /// (Whom it hired itself it knows.) Called while nothing is over the game.
    pub(in crate::app) fn meet_squad(&mut self) {
        let who = self.opts.name.as_str();
        if !self.screens.lessons.calm() || self.settings.taught.had(who, SQUAD) {
            return;
        }
        let Some(o) = self.online.as_ref().filter(|o| o.pack.is_some()) else {
            return;
        };
        let manifest = self.content.manifest.as_ref();
        let mates: Vec<Mate> = o
            .squad
            .iter()
            .filter(|m| m.recruit)
            .map(|m| {
                let key = m.name.to_lowercase();
                Mate::of(&key, role_word(m.role), face_of(o, manifest, m.id))
            })
            .collect();
        if mates.is_empty() {
            return;
        }
        // One who has passed a stage here has fought beside them, on whatever machine.
        let stages = o.pack.iter().flat_map(|pack| &pack.stages);
        let mut here = stages.filter(|s| s.zone == o.zone_name);
        if here.any(|s| o.hud.journey.as_ref().is_some_and(|j| j.has(&s.trial))) {
            self.settings.taught.learn(&self.opts.name, SQUAD);
            return;
        }
        let card = self.screens.notices.card("squad", CARD_SQUAD, "");
        self.screens
            .cards
            .hold(card, cards::Body::Squad(Facts { mates }));
    }

    /// The card was answered: the character knows them.
    pub(super) fn squad_met(&mut self, card: Card) {
        if self.screens.cards.name(card) == Some("squad") {
            self.settings.taught.learn(&self.opts.name, SQUAD);
        }
    }
}
