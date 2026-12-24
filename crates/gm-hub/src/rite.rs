//! The rite as an act (START.md 3.2): what its card shows, and the one transaction that
//! binds a character's build, wakes its Essence in a weapon it carries and opens the
//! arena (the trial `rite`).
//!
//! Not built yet: both answer `words::NOT_BUILT`, so nobody is bound by play (the
//! Warden's fall binds nobody: `hub::zones::trial`, HUB.md 3.9). Until the bind is built
//! the Essence still wakes at the Warden's fall, in the weapon in hand.

use gm_hub_proto::protocol::RiteCard;

use crate::economy::{EconError, Economy};
use crate::words;

impl Economy {
    /// The rite's card for `character`: whether the Warden has fallen to it, whether it
    /// is bound, the build the rite would fix, and the weapons it carries that take a
    /// form (`form_of`: the form of a template, if any), the one in hand first.
    pub async fn rite_view(
        &self,
        _character: i64,
        _form_of: impl Fn(&str) -> Option<String>,
    ) -> Result<RiteCard, EconError> {
        Err(EconError::State(words::NOT_BUILT.into()))
    }

    /// The rite: `character` is bound, and its Essence wakes in the carried weapon
    /// `item`, in that weapon's form (none: bound without an Essence).
    pub async fn bind(
        &self,
        _character: i64,
        _item: Option<i64>,
        _form_of: impl Fn(&str) -> Option<String>,
    ) -> Result<(), EconError> {
        Err(EconError::State(words::NOT_BUILT.into()))
    }
}
