//! A character's build, changed while it plays (MATRIX.md 25, START.md 3.1): until the
//! rite binds it, its points, its elements and its mode are its own to change; its body
//! never is.
//!
//! Not built yet: the request is refused in words.

use super::*;

/// `HubRequest::SetBuild`, from the zone the character plays in.
pub(super) async fn set_build(
    hub: &Arc<Hub>,
    auth: &ConnAuth,
    character: CharacterId,
    _build: Build,
) -> Result<HubResponse, HubError> {
    let zone = hub.zone_of_conn(auth)?;
    if hub.db.zone_of(character).await?.as_ref() != Some(&zone) {
        return Err(HubError::Unauthorized);
    }
    Err(HubError::Invalid(crate::words::NOT_BUILT.into()))
}
