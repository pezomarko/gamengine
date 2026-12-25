//! The scenes' runner (docs/SCENES.md 4): the zone picks a cast, holds it, puts it on the
//! marks behind a short dark, fires the zone's beats and lets it go.

use super::*;

impl Run {
    /// A game master's word `scene KEY` (docs/SCENES.md 8.1).
    pub(super) fn gm_scene(&mut self, _id: EntityId, key: &str) -> Result<(), String> {
        Err(format!("the zone plays no scene yet ({key})"))
    }
}
