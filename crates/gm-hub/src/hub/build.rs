//! A character's build, changed while it plays (MATRIX.md 25, START.md 3.1): until the
//! rite binds it, its points, its elements and its mode are its own to change, as often
//! as wanted; its body never is. The zone it plays in asks, having seen it alive and out
//! of a fight; the hub keeps the body, lets nothing be bought, and refuses the bound.

use super::*;

/// `HubRequest::SetBuild`, from the zone the character plays in. Of the build it is
/// given the hub takes the mode, the attributes and the aspects, and makes the build of
/// the character's own body from them (`Build::of_body`): the frame, the body skill and
/// the bare hands are the body's and the content's, whatever was sent. Answered with
/// the reading after the change.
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
        .ok_or_else(|| HubError::Invalid(crate::words::NO_BODY.into()))?;
    if build.body != Some(body) {
        return Err(HubError::Invalid(crate::words::BODY_FOR_KEEPS.into()));
    }
    if !build.actives.is_empty() {
        return Err(HubError::Invalid(crate::words::NOTHING_BOUGHT.into()));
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
    .and_then(|b| b.validate(content).map(|()| b))
    .map_err(|e| HubError::Invalid(e.to_string()))?;
    if !hub
        .db
        .set_build_unbound(character, &zone, body, &rebuilt)
        .await?
    {
        // Between the reading above and the write: the rite, a handoff.
        let now = hub
            .db
            .character(character)
            .await?
            .ok_or(HubError::NotFound)?;
        return Err(if now.bound() {
            HubError::Bound
        } else {
            HubError::NotFound
        });
    }
    hub.db
        .log(
            &zone,
            "build",
            &format!("{character} {}", rebuilt.mode.name()),
        )
        .await;
    // The first switch to the FPS mode brings its firearm and shot (START.md 4), in the
    // reading this answers with.
    characters::give_starter(hub, character).await;
    hub.econ
        .gear(character, &hub.cfg.items)
        .await
        .map(|r| HubResponse::Econ(EconReply::Gear(reading(r))))
        .map_err(econ_err)
}
