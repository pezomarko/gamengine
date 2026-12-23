//! The rite as an act (START.md 3.2): `E` at a `gm_altar` asks the hub for the rite's
//! card; the bind fixes the build, wakes the Essence in the weapon chosen and opens the
//! arena. The zone vouches for the place and the moment (alive, in person, at an altar,
//! out of a fight); the hub does the rest in one transaction.
//!
//! Not built yet: both asks are answered `words::NOT_BUILT`.

use super::*;

impl Run {
    /// `ClientEvent::Altar`.
    pub(super) fn on_altar(&mut self, id: EntityId) {
        if let Some(session) = self.sessions.get(&id) {
            session.send_control(FromZone::Rite(Err(words::NOT_BUILT.into())));
        }
    }

    /// `ClientEvent::Bind`.
    pub(super) fn on_bind(&mut self, id: EntityId, _item: Option<i64>) {
        if let Some(session) = self.sessions.get(&id) {
            session.send_control(FromZone::Rite(Err(words::NOT_BUILT.into())));
        }
    }
}
