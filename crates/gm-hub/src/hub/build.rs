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
///
/// Once the build is written the answer is that it was: a reading that fails after the
/// write is answered `Done` (saved, nothing read), never an error, or the zone would tell
/// its player "refused" of a build the character now has (`saved`). The build the
/// character has already is taken and nothing is written.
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
    if rebuilt == row.build {
        return Ok(saved(hub, character, &rebuilt).await);
    }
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
        .or_else(|e| Ok(unread(character, &rebuilt, &e)))
}

/// The answer to a `SetBuild` whose build the character has: the reading as it is now,
/// or `Done` when it cannot be read.
async fn saved(hub: &Arc<Hub>, character: CharacterId, build: &Build) -> HubResponse {
    match hub.econ.gear(character, &hub.cfg.items).await {
        Ok(r) => HubResponse::Econ(EconReply::Gear(reading(r))),
        Err(e) => unread(character, build, &e),
    }
}

/// The build is the character's and the reading after it failed: said in the log, and
/// answered as saved with nothing read. The zone applies the build and keeps the reading
/// it has; the next one (any change of what the character carries, the next claim)
/// brings the rest.
fn unread(character: CharacterId, build: &Build, e: &EconError) -> HubResponse {
    warn!(
        character,
        mode = build.mode.name(),
        "the build is saved and the reading after it failed: {e:?}"
    );
    HubResponse::Econ(EconReply::Done)
}
