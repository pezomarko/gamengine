//! A change of build (MATRIX.md 25, START.md 3.1). In the world a character changes its
//! own build, its points, its elements and its mode, as often as it wants until the rite
//! binds it: alive, in person, out of a fight; the hub holds the build and says whether;
//! the body takes it where it stands, at once, with the pools it had. In a team zone a
//! build is worn at the next respawn and is a costume for the visit: nothing of it is
//! saved, whoever wears it.

use super::*;

impl Run {
    /// `ClientEvent::Respec`.
    pub(super) fn on_respec(&mut self, id: EntityId, build: BuildChoice) {
        if !self.cfg.wild {
            // The arena's keys, a bot's counter-pick: worn at the next respawn, here.
            let result = resolve_build(&self.cfg, &self.zone, Some(&build))
                .and_then(|b| self.zone.request_respec(id, b).map_err(|e| e.to_string()));
            if let Some(s) = self.sessions.get(&id) {
                s.send_control(FromZone::RespecResult(result));
            }
            return;
        }
        let (build, hub) = match self.world_build(id, &build) {
            Ok(ok) => ok,
            Err(why) => {
                if let Some(s) = self.sessions.get(&id) {
                    s.send_control(FromZone::RespecResult(Err(why)));
                }
                return;
            }
        };
        let Some((link, character)) = hub else {
            // A zone without a hub (a development zone): the build is the body's own.
            let result = self.apply_build(id, build);
            if let Some(s) = self.sessions.get(&id) {
                s.send_control(FromZone::RespecResult(result));
            }
            return;
        };
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        if !session.begin_gear_request() {
            session.send_control(FromZone::RespecResult(Err(words::BUSY.into())));
            return;
        }
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            let asked = link.set_build(character, build.clone());
            let result = tokio::time::timeout(HUB_PATIENCE, asked)
                .await
                .unwrap_or_else(|_| Err(HUB_SILENT.to_string()));
            let _ = tx
                .send(ClientEvent::BuildSet {
                    id,
                    character,
                    build,
                    result,
                })
                .await;
        });
    }

    /// What a body of the world may ask for, and of whom: its own body's build, alive,
    /// in person and out of a fight; of the hub, when it is a hub's character (and then
    /// not once the rite has bound it). `Err`: the words for the player.
    #[allow(clippy::type_complexity)]
    fn world_build(
        &self,
        id: EntityId,
        choice: &BuildChoice,
    ) -> Result<(Build, Option<(Arc<HubLink>, CharacterId)>), String> {
        let BuildChoice::Body(choice) = choice else {
            return Err(words::OWN_BUILD_ONLY.into());
        };
        let p = self
            .zone
            .player(id)
            .filter(|p| p.alive && !p.ghost)
            .ok_or(words::NOT_NOW)?;
        let fight = self
            .zone
            .rate
            .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32);
        if p.fought_within(self.zone.tick, fight) {
            return Err(words::IN_FIGHT.into());
        }
        let hub = match (&self.cfg.hub, self.hub_slots.get(&id)) {
            (Some(link), Some(slot)) => {
                if slot.journey.bound {
                    return Err(words::BOUND.into());
                }
                Some((link.clone(), slot.character))
            }
            (Some(_), None) => return Err(words::NOT_NOW.into()),
            (None, _) => None,
        };
        let build = choice.build(&self.zone.content)?;
        if p.sheet.build.body.is_none() || build.body != p.sheet.build.body {
            return Err(words::BODY_FOR_KEEPS.into());
        }
        if !build.actives.is_empty() {
            return Err(words::NOTHING_BOUGHT.into());
        }
        build
            .validate(&self.zone.content)
            .map_err(|e| e.to_string())?;
        Ok((build, hub))
    }

    /// The build into the body where it stands (`Zone::respec_now`: the client's
    /// prediction and everybody's picture switch as at a respawn), with the health, the
    /// stamina, the focus and the rounds it had: a change of build is no rest and no
    /// reload. The cooldowns start ready, as the kit is another.
    fn apply_build(&mut self, id: EntityId, build: Build) -> Result<(), String> {
        let before = self
            .zone
            .player(id)
            .map(|p| (p.health, p.mover.stamina, p.mover.focus, p.mover.guns));
        self.zone
            .respec_now(id, build)
            .map_err(|e| e.to_string())?;
        if let (Some((health, stamina, focus, guns)), Some(p)) =
            (before, self.zone.player_mut(id))
        {
            p.health = health.min(p.max_health()).max(1);
            p.mover.stamina = stamina.min(p.sheet.derived.stamina);
            p.mover.focus = focus.min(p.sheet.derived.focus);
            for (g, had) in p.mover.guns.iter_mut().zip(guns) {
                g.magazine = had.magazine.min(g.magazine);
            }
        }
        Ok(())
    }

    /// `ClientEvent::BuildSet`: the hub's answer to a change of build. Taken: the build
    /// goes into the body the character has now, and the reading that came with it.
    pub(super) fn on_build_set(
        &mut self,
        id: EntityId,
        character: CharacterId,
        build: Build,
        result: Result<GearReading, String>,
    ) {
        let result = result.and_then(|reading| {
            let Some(body) = self.body_of(character) else {
                // Gone meanwhile: the hub holds the build, and the next claim brings it.
                return Ok(());
            };
            let mode = build.mode;
            self.apply_build(body, build)?;
            info!(character, body, mode = mode.name(), "build set");
            let newer = self
                .hub_slots
                .get(&body)
                .is_some_and(|slot| reading.seq > slot.gear_seq);
            if newer {
                self.take_reading(body, character, &reading);
            }
            Ok(())
        });
        if let Some(s) = self.sessions.get_mut(&id)
            && s.end_gear_request()
        {
            s.send_control(FromZone::RespecResult(result));
        }
    }
}
