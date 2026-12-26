//! The shrine (SKILLS.md 5): `E` beside a `gm_shrine` post, by the stall's rule of reach,
//! washes every harmful status off a living body and its squad, venom too, which does not pass
//! by itself. Always answered with a line. A stage that waits for a clean body (the Antechamber:
//! `TrialDef::wash`) is his a moment after: `Director::washed`. A press on the run waits for
//! the steps before it (`press.rs`).

use super::press::Press;
use super::words::{W, w};
use super::*;
use gm_core::vocab::Status;

impl Run {
    /// `ClientEvent::Shrine`.
    pub(super) fn on_shrine(&mut self, id: EntityId) {
        if !self.early(id, Press::Shrine) {
            self.wash(id);
        }
    }

    /// The press itself, where the body stands now.
    pub(super) fn wash(&mut self, id: EntityId) {
        let here = self.short_of(id, Press::Shrine) == Some(0.0);
        let text = match self.zone.player_mut(id).filter(|p| p.alive && !p.ghost) {
            None => w(W::SaidNotNowText),
            Some(_) if !here => w(W::SaidShrineFarText),
            Some(p) => {
                let venom = p.mover.statuses.has(Status::Venom);
                let took = p.mover.statuses.cleanse();
                // (One who came back in a new body owes the wash of the one he left in.)
                let owes = venom || self.came_back_owing(id);
                let owed = owes && self.director.washed(&mut self.zone, id);
                w(match (owed, took) {
                    (true, _) => W::SaidShrineOwedText,
                    (_, true) => W::SaidShrineDoneText,
                    _ => W::SaidShrineCleanText,
                })
            }
        };
        if let Some(session) = self.sessions.get(&id) {
            session.send_control(FromZone::ChatFrom {
                from: 0,
                text: text.to_string(),
            });
        }
    }
}
