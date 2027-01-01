//! Handoffs to another zone (HUB.md 3.3).

use super::*;

impl Run {
    /// `ClientEvent::Travel`.
    pub(super) fn on_travel(&mut self, id: EntityId, to_zone: String) {
        let Some(link) = self.cfg.hub.clone() else {
            if let Some(s) = self.sessions.get(&id) {
                s.send_control(FromZone::TravelRefused(w(W::SaidNotHereText).into()));
            }
            return;
        };
        // A chest that still holds his share gives it first, and the hub's answer is waited
        // for (START.md 5, "Doors"): the travel is asked again when it has come.
        if self.travel_waits(id, &to_zone) {
            return;
        }
        let Some(slot) = self.hub_slots.get(&id) else {
            return;
        };
        if slot.ghost_since.is_some() {
            return;
        }
        if !self.at_its_door(id, &to_zone) {
            if let Some(s) = self.sessions.get(&id) {
                // (The place of the door, not of a copy's id: review RV8, finding 8.)
                let door = self.doors_to(&to_zone).into_iter().next().map(|t| t.to);
                let named = door.as_deref().unwrap_or(&to_zone);
                let place = gm_words::in_sentence(&gm_content::words::place(named));
                let why = words::said(W::SaidTravelAtTheDoorText, &[("place", (&place).into())]);
                s.send_control(FromZone::TravelRefused(why));
            }
            return;
        }
        let Some(state) =
            character_state(&self.zone, &link, id, slot, &self.fell_rest, &self.wading)
        else {
            return;
        };
        // One handoff request per player at the hub, and no more than one a
        // second: the rest of a flood is dropped here.
        if !self
            .sessions
            .get_mut(&id)
            .is_some_and(|s| s.begin_travel_request())
        {
            return;
        }
        let character = slot.character;
        let web = self.sessions.get(&id).is_some_and(|s| s.conn.is_web());
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            let result = link.handoff(character, state, to_zone, web).await;
            let _ = tx.send(ClientEvent::TravelResult { id, result }).await;
        });
    }

    /// Whether body `id` may travel to `to` from where it stands: on land, a zone behind a door
    /// (a `gm_travel` of the land into it, or into the zone its id is a copy of: `dungeon` for
    /// `dungeon-2`) is entered at that door, within its reach on the ground's plane as the
    /// client's prompt is (W6's D6, WORLD.md 16); on a map, and into a zone the land has no
    /// door to, from anywhere, as before.
    pub(super) fn at_its_door(&self, id: EntityId, to: &str) -> bool {
        let doors = self.doors_to(to);
        if doors.is_empty() {
            return true;
        }
        let Some(p) = self.zone.player(id) else {
            return false;
        };
        let at = p.mover.mv.origin.truncate();
        doors
            .iter()
            .any(|t| t.origin.truncate().distance(at) <= t.radius)
    }

    /// The land's doors into `to`, or into the zone its id is a copy of (`dungeon` for
    /// `dungeon-2`); none on a map.
    pub(super) fn doors_to(&self, to: &str) -> Vec<gm_bsp::Travel> {
        let Some(land) = self.world.land() else {
            return Vec::new();
        };
        let stem = to.split_once('-').map_or(to, |(stem, _)| stem);
        gm_bsp::marks::travels_in(land.places())
            .into_iter()
            .filter(|t| t.to == to || t.to == stem)
            .collect()
    }

    /// `ClientEvent::TravelResult`.
    pub(super) fn on_travel_result(&mut self, id: EntityId, result: Result<ZoneTicket, String>) {
        let Some(s) = self.sessions.get_mut(&id) else {
            return;
        };
        s.end_travel_request();
        match result {
            Ok(ticket) => {
                s.send_control(FromZone::TravelTicket {
                    zone: ticket.zone,
                    addr: ticket.addr.to_string(),
                    cert_der: ticket.cert_der,
                    token: bitcode::encode(&ticket.token),
                    web: ticket.web,
                });
                self.zone.set_ghost(id, true);
                self.human_gone(id, None);
                if let Some(slot) = self.hub_slots.get_mut(&id) {
                    slot.ghost_since = Some(Instant::now());
                }
                self.raid_left(id);
            }
            Err(e) => {
                if self.raid_refusal_told(id)
                    && let Some(s) = self.sessions.get(&id)
                {
                    s.send_control(FromZone::TravelRefused(e));
                }
            }
        }
    }
}
