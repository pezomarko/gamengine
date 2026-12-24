//! The shrine (SKILLS.md 5): `E` beside a `gm_shrine` post, by the stall's rule of reach,
//! washes every harmful status off a living body. Always answered with a line. A stage whose
//! lesson it is (the Antechamber: `TrialDef::wash`) passes by it: `Director::washed`.

use super::words::{W, w};
use super::*;

impl Run {
    /// `ClientEvent::Shrine`.
    pub(super) fn on_shrine(&mut self, id: EntityId) {
        let shrines = &self.world.shrines;
        let text = match self.zone.player_mut(id).filter(|p| p.alive && !p.ghost) {
            None => w(W::SaidNotNowText),
            Some(p) => {
                let feet = p.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
                if !shrines
                    .iter()
                    .any(|&s| stall_in_reach(s.into(), feet.into()))
                {
                    w(W::SaidShrineFarText)
                } else {
                    let took = p.mover.statuses.cleanse();
                    let owed = self.director.washed(&self.zone, id, took);
                    w(match (owed, took) {
                        (true, _) => W::SaidShrineOwedText,
                        (_, true) => W::SaidShrineDoneText,
                        _ => W::SaidShrineCleanText,
                    })
                }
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
