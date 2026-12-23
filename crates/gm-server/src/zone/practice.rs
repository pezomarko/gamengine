//! The practice ground (START.md 3.3): inside a `gm_area` marked `practice` a body
//! may lift the ladder's locks, take a weapon from a `gm_rack` in place of its own and
//! try that weapon's Essence form, all of it the zone's alone: nothing is made at the
//! hub, so nothing can leave.
//!
//! Not built yet: every ask is answered `words::NOT_BUILT`.

use super::*;
use gm_net::control::PracticeAsk;

impl Run {
    /// `ClientEvent::Practice`.
    pub(super) fn on_practice(&mut self, id: EntityId, _ask: PracticeAsk) {
        if let Some(session) = self.sessions.get(&id) {
            session.send_control(FromZone::Practice(Err(words::NOT_BUILT.into())));
        }
    }
}
