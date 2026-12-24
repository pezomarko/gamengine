//! The shrine (SKILLS.md 5): `E` beside a `gm_shrine` post, by the stall's rule of reach,
//! washes every harmful status off a living body. Always answered with a line.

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
                } else if p.mover.statuses.cleanse() {
                    w(W::SaidShrineDoneText)
                } else {
                    w(W::SaidShrineCleanText)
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
