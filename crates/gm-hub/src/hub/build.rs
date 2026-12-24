//! A character's build, changed while it plays (MATRIX.md 25, START.md 3.1): until the
//! rite binds it, its points, its elements and its mode are its own to change, as often
//! as wanted; its body never is. The zone it plays in asks, having seen it alive and out
//! of a fight; the hub keeps the body, lets nothing be bought, and refuses the bound.

use super::*;
use crate::hands::Refused;

/// `HubRequest::SetBuild`, from the zone the character plays in. Of the build it is
/// given the hub takes the mode, the attributes and the aspects, and makes the build of
/// the character's own body from them (`Build::of_body`): the frame, the body skill and
/// the bare hands are the body's and the content's, whatever was sent. Answered `Build`:
/// the build as it was saved, its number, and the reading after the change.
///
/// The write is one transaction (`Economy::change_build`, `hands.rs`): the build, its
/// number, the hands that follow the style when its class changes, and the starter's
/// first grant. Once it is written the answer is that it was: a reading that fails after
/// the write is answered with none, never with an error, or the zone would tell its
/// player "refused" of a build the character now has. The build the character has
/// already is taken and nothing is written.
pub(super) async fn set_build(
    hub: &Arc<Hub>,
    auth: &ConnAuth,
    character: CharacterId,
    build: Build,
) -> Result<HubResponse, HubError> {
    let zone = hub.zone_of_conn(auth)?;
    let row = hub
        .db
        .character(character)
        .await?
        .ok_or(HubError::NotFound)?;
    if row.location_kind != "zone" || row.location_zone.as_ref() != Some(&zone) {
        return Err(HubError::Unauthorized);
    }
    if row.bound() {
        return Err(HubError::Bound);
    }
    // A preset's character (a bot's) has no body to keep and nothing of its own to change.
    let body = row
        .build
        .body
        .ok_or_else(|| HubError::Invalid(w(W::SaidBuildNoBodyText).into()))?;
    if build.body != Some(body) {
        return Err(HubError::Invalid(w(W::SaidBuildBodyKeptText).into()));
    }
    if !build.actives.is_empty() {
        return Err(HubError::Invalid(w(W::SaidBuildNothingBoughtText).into()));
    }
    let content = &hub.cfg.content;
    let rebuilt = Build::of_body(
        content,
        body,
        build.mode,
        build.attributes,
        build.aspects,
        Vec::new(),
    )
    .map_err(|e| words::build(content, &build, &e))?;
    rebuilt
        .validate(content)
        .map_err(|e| words::build(content, &rebuilt, &e))?;
    let starter = crate::starter::Starter::of(&hub.cfg);
    let changed = hub
        .econ
        .change_build(character, &zone, body, &rebuilt, &starter)
        .await
        .map_err(|why| match why {
            // Between the reading above and the write: a handoff, the rite.
            Refused::Elsewhere => HubError::NotFound,
            Refused::Bound => HubError::Bound,
            Refused::OtherBody => HubError::Invalid(w(W::SaidBuildBodyKeptText).into()),
            Refused::Full => HubError::Full,
            Refused::Other(e) => econ_err(e),
        })?;
    if changed.wrote {
        hub.db
            .log(
                &zone,
                "build",
                &format!("{character} {}", rebuilt.mode.name()),
            )
            .await;
    }
    Ok(answer(hub, character, changed.seq, rebuilt).await)
}

/// `HubRequest::Build`: the build of a character playing in the asking zone, as the hub
/// holds it now, for a zone whose body wears an older one (MATRIX.md 25.2).
pub(super) async fn build(
    hub: &Arc<Hub>,
    auth: &ConnAuth,
    character: CharacterId,
) -> Result<HubResponse, HubError> {
    let zone = hub.zone_of_conn(auth)?;
    let row = hub
        .db
        .character(character)
        .await?
        .ok_or(HubError::NotFound)?;
    if row.location_kind != "zone" || row.location_zone.as_ref() != Some(&zone) {
        return Err(HubError::Unauthorized);
    }
    Ok(answer(hub, character, row.build_seq, row.build).await)
}

/// The build with its number and the reading made now, or none when it cannot be read:
/// said in the log, and the build is the character's all the same. The zone applies the
/// build and keeps the reading it has; the next one (any change of what the character
/// carries, the next claim) brings the rest.
async fn answer(hub: &Arc<Hub>, character: CharacterId, seq: u64, build: Build) -> HubResponse {
    let reading = match hub.econ.gear(character, &hub.cfg.items).await {
        Ok(r) => Some(reading(r)),
        Err(e) => {
            warn!(
                character,
                mode = build.mode.name(),
                "the build is saved and the reading after it failed: {e:?}"
            );
            None
        }
    };
    HubResponse::Build {
        seq,
        build,
        reading,
    }
}
