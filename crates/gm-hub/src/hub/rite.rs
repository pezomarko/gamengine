//! The rite, as a zone asks for it (START.md 3.2): the card, and the bind. The zone saw
//! the body at an altar, alive and out of a fight; the hub does the rest
//! (`crate::rite`): what the card shows, and the one transaction.

use super::*;
use crate::economy::{Holding, fits};
use crate::rite::{Refused, others_of};
use gm_core::vocab::Mode;

/// A refusal of the rite as the zone is answered it: a sentence for its player
/// (`words::rite`), or what any request is refused with.
fn refused(hub: &Hub, why: Refused) -> HubError {
    match crate::words::rite(&why, &hub.cfg.content) {
        Some(sentence) => HubError::Invalid(sentence),
        None => match why {
            Refused::Other(e) => econ_err(e),
            // Between the zone's look at the body and the row's lock: a handoff, a
            // leaving save.
            _ => HubError::Unauthorized,
        },
    }
}

/// What the Essence becomes in a weapon of a template for a character of a control style: the
/// form of its model (SKILLS.md 4), when the hands of that style take it (GEAR.md 5.1).
fn wakes_in(hub: &Hub) -> impl Fn(Mode, &str) -> Result<String, Refused> {
    let (firearms, shooters) = (firearm_props(&hub.cfg), shooter_props(&hub.cfg));
    move |mode, template| {
        let form = form_of(hub, template).ok_or(Refused::NoForm)?;
        let holding = Holding {
            mode,
            firearms: &firearms,
            shooters: &shooters,
        };
        fits(&hub.cfg.items, holding, template, Some(Place::Weapon)).map_err(Refused::NotHeld)?;
        Ok(form)
    }
}

/// `ZoneEconOp::RiteView`: the card, and the number of the build it shows.
pub(super) async fn view(
    hub: &Hub,
    zone: &ZoneId,
    character: CharacterId,
) -> Result<EconReply, HubError> {
    if hub.db.zone_of(character).await?.as_ref() != Some(zone) {
        return Err(HubError::Unauthorized);
    }
    let mut shown = hub
        .econ
        .rite_view(character, wakes_in(hub))
        .await
        .map_err(econ_err)?;
    let card = &mut shown.card;
    if card.essence.is_none() {
        let kinds = hub.cfg.items.templates.iter().filter(|t| !t.retired);
        let kinds = kinds.map(|t| t.id.as_str());
        card.others = others_of(kinds, card.build.mode, &card.forms, wakes_in(hub));
    }
    Ok(EconReply::Rite {
        card: shown.card,
        build_seq: shown.build_seq,
    })
}

/// `ZoneEconOp::Bind`: the rite. Once its transaction is committed the answer is that
/// it was: a reading that fails after it is answered as none, never as an error, or the
/// zone would tell its player "refused" of a rite that is done.
pub(super) async fn bind(
    hub: &Hub,
    zone: &ZoneId,
    character: CharacterId,
    item: Option<i64>,
    build_seq: u64,
) -> Result<EconReply, HubError> {
    let bound = hub
        .econ
        .bind(character, zone, item, build_seq, wakes_in(hub))
        .await
        .map_err(|why| refused(hub, why))?;
    if bound.first {
        hub.db
            .log(zone, "rite", &format!("{character} build {build_seq}"))
            .await;
    }
    if let Some(form) = &bound.woke {
        hub.db
            .log(zone, "essence", &format!("{character} {form}"))
            .await;
    }
    let reading = match hub.econ.gear(character, &hub.cfg.items).await {
        Ok(r) => Some(reading(r)),
        Err(e) => {
            warn!(
                character,
                "the rite is done and the reading after it failed: {e:?}"
            );
            None
        }
    };
    Ok(EconReply::Bound {
        form: bound.form,
        reading,
    })
}
