//! A change of build (MATRIX.md 25, START.md 3.1). In the world a character changes its
//! own build, its points, its elements and its mode, as often as it wants until the rite
//! binds it: alive, in person, out of a fight; the hub holds the build and says whether;
//! the body takes it where it stands, at once, with the pools it had. In a team zone a
//! build is worn at the next respawn and is a costume for the visit: nothing of it is
//! saved, whoever wears it.
//!
//! What the hub has taken is the character's build, whenever its answer comes: an answer
//! that is late is waited for and applied all the same, a body that died meanwhile wears
//! it when it stands up, and nothing else is asked for the character until the answer is
//! in, so that the zone and the hub do not come to hold two builds.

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
        // One ask at a time, of the session (the gate it shares with wearing) and of the
        // character: an ask the hub has not answered holds both, however long it takes.
        if self.build_asks.contains(&character) || !session.begin_gear_request() {
            session.send_control(FromZone::RespecResult(Err(words::BUSY.into())));
            return;
        }
        self.build_asks.insert(character);
        let tx = self.event_tx.clone();
        let patience = self.cfg.build_patience;
        tokio::spawn(async move {
            let set = |result, tell| ClientEvent::BuildSet {
                id,
                character,
                build: build.clone(),
                result,
                tell,
            };
            let asked = link.set_build(character, build.clone());
            tokio::pin!(asked);
            match tokio::time::timeout(patience, &mut asked).await {
                Ok(result) => {
                    let _ = tx.send(set(result, true)).await;
                }
                Err(_) => {
                    // The player is told, once. The hub may have taken the build or may
                    // take it yet: what it answers in the end is the character's build,
                    // and is applied when it comes.
                    let _ = tx.send(ClientEvent::BuildLate { id }).await;
                    let late = asked.await;
                    let _ = tx.send(set(late, false)).await;
                }
            }
        });
    }

    /// What a body of the world may ask for, and of whom: its own body's build, alive,
    /// in person and out of a fight, its own and its squad's; of the hub, when it is a
    /// hub's character (and then not once the rite has bound it). `Err`: the words for
    /// the player.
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
        // The fight lock is damage dealt or taken. Whoever stands back in an encounter
        // that is engaged, or commands a squad that is in one, has neither and is in
        // the fight all the same.
        if self.director.engaged(id) {
            return Err(words::ENGAGED.into());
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

    /// The build into the body, as the body is now. Standing: where it stands, at once
    /// (`Zone::set_build`: the client's prediction and everybody's picture switch as at a
    /// respawn), with the health, the stamina, the focus, the item bar, the reserve and
    /// the rounds it had, and each cooldown running on with its ability: a change of
    /// build is no rest, no reload and no reset. The build it has already: nothing at
    /// all. Down, or on its way to another zone: the build waits in the body
    /// (`pending_build`), which wears it when it stands up (`Zone::respawn`, `revive`) or
    /// comes back (`wear_waiting`); nobody is raised by a change of build.
    pub(super) fn apply_build(&mut self, id: EntityId, build: Build) -> Result<(), String> {
        let Some(p) = self.zone.player(id) else {
            return Ok(());
        };
        if !p.alive || p.ghost {
            return self
                .zone
                .request_respec(id, build)
                .map_err(|e| e.to_string());
        }
        self.note_rounds(id);
        if !self.zone.set_build(id, build).map_err(|e| e.to_string())? {
            return Ok(());
        }
        self.keep_rounds(id);
        // The kit its worn things bring to this build (GEAR.md 2: another mode's hands
        // hold other things), now and not when the respawn's event is read, so that the
        // stacks are counted for the guns it ends with.
        let templates = self
            .hub_slots
            .get(&id)
            .map(|h| h.templates().clone())
            .unwrap_or_default();
        self.refit(id, &templates);
        self.restock(id);
        Ok(())
    }

    /// A body is in play again without having respawned (its travel came to nothing): a
    /// build the hub took meanwhile is worn now.
    pub(super) fn wear_waiting(&mut self, id: EntityId) {
        if !self.cfg.wild {
            return;
        }
        let waiting = self
            .zone
            .player_mut(id)
            .filter(|p| p.alive && !p.ghost)
            .and_then(|p| p.pending_build.take());
        if let Some(build) = waiting
            && let Err(why) = self.apply_build(id, build)
        {
            warn!(body = id, %why, "a build that waited was not applied");
        }
    }

    /// `ClientEvent::BuildLate`: the zone's patience with the hub is over. The player is
    /// told; the gates stay shut until the answer is in (`on_build_set`).
    pub(super) fn on_build_late(&mut self, id: EntityId) {
        if let Some(s) = self.sessions.get(&id) {
            s.send_control(FromZone::RespecResult(Err(words::LATE.into())));
        }
    }

    /// `ClientEvent::BuildSet`: the hub's answer to a change of build, in time (`tell`)
    /// or after the player was told that it is late. Taken: the build goes into the body
    /// the character has now, and the reading that came with it. Late: applied without
    /// a `RespecResult` (the one of this ask was `LATE`), a refusal said in a line.
    pub(super) fn on_build_set(
        &mut self,
        id: EntityId,
        character: CharacterId,
        build: Build,
        result: Result<Option<GearReading>, String>,
        tell: bool,
    ) {
        self.build_asks.remove(&character);
        let result = result.and_then(|reading| {
            let Some(body) = self.body_of(character) else {
                // Gone meanwhile: the hub holds the build, and the next claim brings it.
                return Ok(());
            };
            let mode = build.mode;
            self.apply_build(body, build)?;
            info!(
                character,
                body,
                mode = mode.name(),
                late = !tell,
                "build set"
            );
            // The reading after the change, unless the body has a newer one (it keeps
            // what it carries either way: `apply_build` wiped nothing).
            if let Some(reading) = reading
                && self
                    .hub_slots
                    .get(&body)
                    .is_some_and(|slot| reading.seq > slot.gear_seq)
            {
                self.take_reading(body, character, &reading);
            }
            Ok(())
        });
        let Some(s) = self.sessions.get_mut(&id) else {
            return;
        };
        if !s.end_gear_request() {
            return;
        }
        match (tell, result) {
            (true, result) => {
                s.send_control(FromZone::RespecResult(result));
            }
            // Applied without a word: `BuildApplied` says it. A refusal that came late is
            // said in a line, since the player was told the build would change.
            (false, Ok(())) => {}
            (false, Err(why)) => zone_line(s, format!("{}: {why}", words::LATE_REFUSED)),
        }
    }
}
