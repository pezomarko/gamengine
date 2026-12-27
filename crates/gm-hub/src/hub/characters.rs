//! A session's characters (HUB.md 3): the list, a new one, its build, the content, the
//! zones, entering one, its trials.

use super::*;

/// `HubRequest::Characters`.
pub(super) async fn characters(
    hub: &Arc<Hub>,
    session: SessionId,
) -> Result<HubResponse, HubError> {
    let account = hub.session_account(session)?;
    let rows = hub.db.characters_of(account).await?;
    Ok(HubResponse::Characters(
        rows.iter().map(|r| r.summary()).collect(),
    ))
}

/// `HubRequest::CreateCharacter`.
pub(super) async fn create_character(
    hub: &Arc<Hub>,
    session: SessionId,
    name: String,
    build: BuildChoice,
) -> Result<HubResponse, HubError> {
    let account = hub.session_account(session)?;
    // What every client can draw, and no name another could be taken for.
    let name = gm_hub_proto::names::check_name(&name)
        .map_err(|fault| HubError::Invalid(words::name(fault).into()))?;
    let key = gm_hub_proto::names::skeleton(&name);
    // The presets are the bots' (HUB.md 2.1): their abilities are bought like any.
    if matches!(build, BuildChoice::Preset(_)) && !hub.db.is_bot(account).await? {
        return Err(HubError::Invalid(w(W::SaidBuildNothingBoughtText).into()));
    }
    let build = hub.resolve_build(build)?;
    let row = hub
        .db
        .create_character(account, &name, &key, &build)
        .await?;
    // A body arrives with its starter kit (START.md 4). The character stands either way:
    // what was not given now is given when it first enters. Read again, so that the list
    // shows what it holds.
    let row = if give_starter(hub, row.id).await {
        hub.db.character(row.id).await?.unwrap_or(row)
    } else {
        row
    };
    Ok(HubResponse::Character(row.summary()))
}

/// Whatever a character is still owed of the starter kit (START.md 4: `starter.rs`);
/// whether anything was given. A failure is logged and stops nothing: the next entry
/// asks again.
pub(super) async fn give_starter(hub: &Arc<Hub>, character: CharacterId) -> bool {
    let starter = crate::starter::Starter::of(&hub.cfg);
    match hub.econ.grant_starter(character, &starter).await {
        Ok(given) => given != crate::starter::Granted::default(),
        Err(e) => {
            warn!(character, "the starter kit was not granted: {e}");
            false
        }
    }
}

/// `HubRequest::NameFree`: what `create_character` would say of the name, without making
/// anybody. A name is taken when a character has its skeleton (`names::skeleton`).
pub(super) async fn name_free(
    hub: &Arc<Hub>,
    session: SessionId,
    name: String,
) -> Result<HubResponse, HubError> {
    use gm_hub_proto::protocol::NameAnswer;
    let account = hub.session_account(session)?;
    if !hub.name_allowed(account) {
        return Err(HubError::Busy);
    }
    let answer = match gm_hub_proto::names::check_name(&name) {
        Err(fault) => NameAnswer::Invalid(fault),
        Ok(name) => {
            let key = gm_hub_proto::names::skeleton(&name);
            if hub.db.name_taken(&name, &key).await? {
                NameAnswer::Taken
            } else {
                NameAnswer::Free
            }
        }
    };
    Ok(HubResponse::Name(answer))
}

/// `HubRequest::PlayHere`: the zone that has the character is told to drop it, and saves
/// it as whoever played it goes. Where it is on its way into a zone there is nobody to
/// send away: the ticket runs out by itself (HUB.md 3.3).
pub(super) async fn play_here(
    hub: &Arc<Hub>,
    session: SessionId,
    character: CharacterId,
) -> Result<HubResponse, HubError> {
    let account = hub.session_account(session)?;
    let owner = hub.db.character(character).await?.map(|r| r.account_id);
    if owner != Some(account) {
        return Err(HubError::NotFound);
    }
    if let Some(zone) = hub.db.zone_of(character).await? {
        let reason = w(W::SaidKickedTakenText).into();
        hub.notify(&zone, HubNotice::Kick { character, reason })
            .await;
    }
    Ok(HubResponse::Ok)
}

/// `HubRequest::Content`.
pub(super) async fn content(hub: &Arc<Hub>, session: SessionId) -> Result<HubResponse, HubError> {
    hub.session_account(session)?;
    // A blurb for every preset, whatever the configuration gave.
    let mut blurbs = hub.cfg.blurbs.clone();
    blurbs.resize(hub.cfg.content.builds.len(), String::new());
    Ok(HubResponse::Content {
        pack: hub.cfg.content.clone(),
        blurbs,
    })
}

/// `HubRequest::ListZones`.
pub(super) async fn list_zones(
    hub: &Arc<Hub>,
    session: SessionId,
) -> Result<HubResponse, HubError> {
    hub.session_account(session)?;
    let st = hub.state.lock().unwrap();
    let mut zones: Vec<ZoneSummary> = st
        .zones
        .iter()
        .filter(|(_, z)| z.last_heartbeat.elapsed() < ZONE_STALE)
        .map(|(id, z)| ZoneSummary {
            id: id.clone(),
            map: z.map.clone(),
            players: z.players,
            max_players: z.max_players,
            web: z.web.is_some(),
            min_trust: z.min_trust,
            requires: z.requires.clone(),
            addr: z.addr,
            cert_hash: fnv1a64(&z.cert_der),
            up_secs: z.since.elapsed().as_secs(),
        })
        .collect();
    zones.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(HubResponse::Zones(zones))
}

/// The refusal of a zone behind a door to one whose place is not in it (HUB.md 3.5): the
/// zone's own sentence for a travel asked away from the door.
fn at_the_door(zone: &str) -> HubError {
    let place = gm_words::in_sentence(&gm_content::words::place(zone));
    HubError::Invalid(say(
        W::SaidTravelAtTheDoorText,
        &[("place", (&place).into())],
    ))
}

/// `HubRequest::Enter`.
pub(super) async fn enter(
    hub: &Arc<Hub>,
    conn: &Link,
    session: SessionId,
    character: CharacterId,
    zone: ZoneId,
) -> Result<HubResponse, HubError> {
    let account = hub.session_account(session)?;
    let row = hub
        .db
        .character(character)
        .await?
        .filter(|r| r.account_id == account)
        .ok_or(HubError::NotFound)?;
    // Somebody's zone still has him: nothing is decided from a row that its save is about to
    // change. (Until 2026-12-26 one who lost his line and was quick to log in could be sent to
    // the start zone: where he had been was written between this read and his entry.)
    if row.location_kind == "zone" {
        return Err(HubError::Busy);
    }
    // A build the content no longer takes is repaired here (MATRIX.md 9.1) and
    // stored, so that a character outlives a change of the rules; one nothing can
    // be made of is refused in words, and not at a zone's door after the claim.
    let row = match row.build.repaired(&hub.cfg.content) {
        None => row,
        Some(build) => {
            info!(character = row.id, "build repaired to the current rules");
            hub.db.set_build(account, row.id, &build).await?;
            crate::db::CharacterRow { build, ..row }
        }
    };
    row.build.validate(&hub.cfg.content).map_err(|e| {
        // What broke is the log's; the player is told what to do about it.
        warn!(character = row.id, "a stored build is no longer valid: {e}");
        HubError::Invalid(w(W::SaidBuildOldText).into())
    })?;
    let web = conn.is_web();
    // A dungeon whose raid is over takes nobody but who was in it (START.md 5, "Doors"); a
    // zone behind a door nobody but whose saved place is in it (HUB.md 3.5): the others walk
    // up to its door.
    let of_it = |zone: &ZoneId| match row.pos_zone.as_ref() == Some(zone) {
        true => Ok(()),
        false => hub.not_closing(zone).and_then(|()| {
            let st = hub.state.lock().unwrap();
            match st.zones.get(zone).is_some_and(|z| z.behind_a_door) {
                true => Err(at_the_door(zone)),
                false => Ok(()),
            }
        }),
    };
    let zone = if zone.is_empty() {
        // Where it was, else the start zone, else whatever will have it: the
        // first of them whose gate the character passes. With none, the refusal
        // of the first is the one to tell.
        let mut refusal = HubError::NotFound;
        let mut found = None;
        for (i, candidate) in hub
            .default_zones(row.pos_zone.as_deref(), row.home_zone.as_deref(), web)
            .into_iter()
            .enumerate()
        {
            let open = match hub.zone_open(&candidate, web, character).await {
                Ok(()) => hub.gate(&candidate, character).await,
                Err(e) => Err(e),
            };
            let open = open.and_then(|()| of_it(&candidate));
            match open {
                Ok(()) => {
                    found = Some(candidate);
                    break;
                }
                Err(e) if i == 0 => refusal = e,
                Err(_) => {}
            }
        }
        found.ok_or(refusal)?
    } else {
        hub.zone_open(&zone, web, character).await?;
        hub.gate(&zone, character).await?;
        of_it(&zone)?;
        zone
    };
    hub.db.begin_enter(account, character, &zone).await?;
    hub.at_home_in(character, &zone).await;
    // Before the ticket is out: the zone's claim reads what the character wears.
    give_starter(hub, character).await;
    Ok(HubResponse::Ticket(
        hub.ticket_for(&zone, account, character)?,
    ))
}

/// `HubRequest::Trials`.
pub(super) async fn trials(
    hub: &Arc<Hub>,
    session: SessionId,
    character: CharacterId,
) -> Result<HubResponse, HubError> {
    let account = hub.session_account(session)?;
    hub.db
        .character(character)
        .await?
        .filter(|r| r.account_id == account)
        .ok_or(HubError::NotFound)?;
    Ok(HubResponse::Trials(hub.db.trials_of(character).await?))
}
