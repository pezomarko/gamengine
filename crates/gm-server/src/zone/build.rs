//! A change of build (MATRIX.md 25, START.md 3.1). In the world a character changes its
//! own build, its points, its elements and its mode, as often as it wants until the rite
//! binds it: alive, in person, out of a fight; the hub holds the build and says whether;
//! the body takes it where it stands, at once, with the pools it had. In a team zone a
//! preset of the content is worn at the next respawn and is a costume for the visit:
//! nothing of it is saved, whoever wears it.
//!
//! What the hub has taken is the character's build, whenever its answer comes: an answer
//! that is late is waited for and applied all the same, a body that died meanwhile wears
//! it when it stands up, and nothing else is asked for the character until the answer is
//! in, so that the zone and the hub do not come to hold two builds.
//!
//! A build has a number (MATRIX.md 25.2), raised by the hub at every write. The body
//! wears the hub's build as the hub made it, only when its number is newer than the one
//! it wears; an answer that finds no body is kept for the body that arrives; and a
//! reading that names a newer build than the body wears makes the zone ask for it.

use super::*;
use crate::hub_link::BuildAnswer;
use gm_core::build::BuildError;

impl Run {
    /// `ClientEvent::Respec`.
    pub(super) fn on_respec(&mut self, id: EntityId, build: BuildChoice) {
        if !self.cfg.wild {
            // The arena's keys, a bot's counter-pick: worn at the next respawn, here.
            // Under a hub one of the content's presets and nothing else: a build sent whole
            // is any that adds up, with abilities no player's has.
            let result = if self.cfg.hub.is_some() && !matches!(build, BuildChoice::Preset(_)) {
                Err(words::w(words::W::SaidBuildArenaText).to_string())
            } else {
                resolve_build(&self.cfg, &self.zone, Some(&build)).and_then(|b| {
                    self.zone
                        .request_respec(id, b.clone())
                        .map_err(|e| self.build_refused(&b, &e))
                })
            };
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
            session.send_control(FromZone::RespecResult(Err(w(W::SaidOneAtATimeText).into())));
            return;
        }
        self.build_asks.insert(character);
        let tx = self.event_tx.clone();
        let patience = self.cfg.build_patience;
        tokio::spawn(async move {
            let set = |result, tell| ClientEvent::BuildSet {
                id,
                character,
                result,
                tell,
            };
            let asked = link.set_build(character, build);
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
            return Err(w(W::SaidBuildOwnOnlyText).into());
        };
        let p = self
            .zone
            .player(id)
            .filter(|p| p.alive && !p.ghost)
            .ok_or(w(W::SaidNotNowText))?;
        let fight = self
            .zone
            .rate
            .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32);
        // A practising body tries a build between two blows at a dummy (START.md 3.3):
        // what only stands locks nothing there, and a fight with something that fights
        // back does, as it locks the rack.
        let practising = self.hub_slots.get(&id).is_some_and(|s| s.practising());
        if practising && self.director.fighting(id) {
            return Err(w(W::SaidBuildFightGoesOnText).into());
        }
        if !practising && p.fought_within(self.zone.tick, fight) {
            return Err(w(W::SaidNotInFightText).into());
        }
        // The fight lock is damage dealt or taken. Whoever stands back in an encounter
        // that is engaged, or commands a squad that is in one, has neither and is in
        // the fight all the same.
        if !practising && self.director.engaged(id) {
            return Err(w(W::SaidBuildFightGoesOnText).into());
        }
        let hub = match (&self.cfg.hub, self.hub_slots.get(&id)) {
            (Some(link), Some(slot)) => {
                if slot.journey.bound {
                    return Err(w(W::SaidBuildBoundText).into());
                }
                Some((link.clone(), slot.character))
            }
            (Some(_), None) => return Err(w(W::SaidNotNowText).into()),
            (None, _) => None,
        };
        // (A body nobody has: no page of the game asks for one.)
        let build = choice.build(&self.zone.content).map_err(|e| {
            info!(id, "a build that is none: {e}");
            w(W::SaidNotPossibleText).to_string()
        })?;
        if p.sheet.build.body.is_none() || build.body != p.sheet.build.body {
            return Err(w(W::SaidBuildBodyKeptText).into());
        }
        if !build.actives.is_empty() {
            return Err(w(W::SaidBuildNothingBoughtText).into());
        }
        build
            .validate(&self.zone.content)
            .map_err(|e| self.build_refused(&build, &e))?;
        Ok((build, hub))
    }

    /// Why the rules refuse a build, in the player's words; in their own for the log.
    fn build_refused(&self, build: &Build, why: &BuildError) -> String {
        info!("a build refused: {why}");
        gm_content::words::build_refused(&self.zone.content, build, why)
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
        if self.put_build(id, build)? {
            self.settle_hands(id);
        }
        Ok(())
    }

    /// `apply_build` without its second half: the build is in the body and its client
    /// is told (`BuildApplied`, before the `Worn` and the `Look` that follow from it, so
    /// that no client compiles the new hands into the old build), and what the worn
    /// things bring to it is still to be asked (`settle_hands`). `Ok(false)`: nothing
    /// more to do (the build it has, or a body that is down or away and wears it later).
    fn put_build(&mut self, id: EntityId, build: Build) -> Result<bool, String> {
        let Some(p) = self.zone.player(id) else {
            return Ok(false);
        };
        if !p.alive || p.ghost {
            self.zone
                .request_respec(id, build.clone())
                .map_err(|e| self.build_refused(&build, &e))?;
            return Ok(false);
        }
        self.note_rounds(id);
        if !self
            .zone
            .set_build(id, build.clone())
            .map_err(|e| self.build_refused(&build, &e))?
        {
            return Ok(false);
        }
        if let Some(s) = self.sessions.get(&id) {
            s.send_control(FromZone::BuildApplied(build));
        }
        Ok(true)
    }

    /// After a build went into a living body (`put_build`), and after any reading that
    /// came with it: the kit its worn things bring to this build (GEAR.md 2: another
    /// mode's hands hold other things), now and not when the respawn's event is read, so
    /// that the stacks are counted for the guns it ends with, and no gun it held before
    /// has more rounds in it than it had.
    fn settle_hands(&mut self, id: EntityId) {
        let templates = self
            .hub_slots
            .get(&id)
            .map(|h| h.templates().clone())
            .unwrap_or_default();
        self.refit(id, &templates);
        self.restock(id);
        self.keep_rounds(id);
    }

    /// Before a change of build: the rounds in the firearms the body holds are
    /// remembered, by ability (`HubSlot::rounds`).
    fn note_rounds(&mut self, body: EntityId) {
        let (Some(p), Some(slot)) = (self.zone.player(body), self.hub_slots.get_mut(&body)) else {
            return;
        };
        let kit = &p.sheet.kit;
        for (g, hand) in p.mover.guns.iter().zip([kit.primary, kit.secondary]) {
            let Some(a) = hand.map(|i| &kit.abilities[i as usize]) else {
                continue;
            };
            if a.firearm.is_none() {
                continue;
            }
            match slot.rounds.iter_mut().find(|(id, _)| *id == a.id.0) {
                Some(known) => known.1 = g.magazine,
                None => slot.rounds.push((a.id.0, g.magazine)),
            }
        }
    }

    /// After a change of build: no firearm the body holds has more rounds in it than it
    /// had when a change last found it in a hand (`note_rounds`): a change of build is no
    /// reload, through however many builds the gun was away. One the body never held
    /// through a change comes as the refit left it: loaded, as a gun is issued.
    fn keep_rounds(&mut self, body: EntityId) {
        let (Some(p), Some(slot)) = (self.zone.player_mut(body), self.hub_slots.get(&body)) else {
            return;
        };
        let kit = &p.sheet.kit;
        for (g, hand) in p.mover.guns.iter_mut().zip([kit.primary, kit.secondary]) {
            let Some(a) = hand.map(|i| &kit.abilities[i as usize]) else {
                continue;
            };
            if let Some((_, had)) = slot.rounds.iter().find(|(id, _)| *id == a.id.0) {
                g.magazine = g.magazine.min(*had);
            }
        }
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
            s.send_control(FromZone::RespecResult(Err(w(W::SaidBuildLateText).into())));
        }
    }

    /// `ClientEvent::BuildSet`: the hub's word on a character's build: its answer to a
    /// change, in time (`tell`) or after the player was told that it is late, or to the
    /// zone's own asking. Newer than what the body wears: the build goes into the body
    /// the character has now, as the hub made it, and the reading that came with it. No
    /// body at the moment: kept for the one that arrives. Late: applied without a
    /// `RespecResult` (the one of this ask was `LATE`), a refusal said in a line.
    pub(super) fn on_build_set(
        &mut self,
        id: EntityId,
        character: CharacterId,
        result: Result<BuildAnswer, String>,
        tell: bool,
    ) {
        self.build_asks.remove(&character);
        let result = result.and_then(|answer| self.take_build(character, answer, !tell));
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
            (false, Err(why)) => zone_line(s, words::because(W::SaidBuildLateRefusedText, &why)),
        }
    }

    /// The hub's build for `character` into the body it has, if its number is the newer.
    fn take_build(
        &mut self,
        character: CharacterId,
        answer: BuildAnswer,
        late: bool,
    ) -> Result<(), String> {
        let BuildAnswer {
            seq,
            build,
            reading,
        } = answer;
        let Some(body) = self.body_of(character) else {
            // Gone meanwhile. The hub holds the build; the body that arrives wears it
            // if its claim was read before the hub wrote (`catch_up_build`).
            self.keep_build(character, seq, build);
            return Ok(());
        };
        let wears = self.hub_slots.get(&body).map_or(0, |slot| slot.build_seq);
        let styles = self
            .zone
            .player(body)
            .filter(|_| seq > wears)
            .map(|p| (p.sheet.build.mode, build.mode));
        let mut put = false;
        if seq > wears {
            if let Some(slot) = self.hub_slots.get_mut(&body) {
                slot.build_seq = seq;
            }
            let mode = build.mode;
            put = self.put_build(body, build)?;
            info!(character, body, seq, mode = mode.name(), late, "build set");
        }
        // The reading after the change, unless the body has a newer one (it keeps what
        // it carries either way: the change wiped nothing). The hub changes the hands
        // with the style, so the reading is taken before the kit is asked for: the
        // client is told one `Worn`, of the hands the body ends with. What the reading
        // puts into them is no reload either (`settle_hands`).
        let read = reading.is_some();
        if let Some(reading) = reading
            && self
                .hub_slots
                .get(&body)
                .is_some_and(|slot| reading.seq > slot.gear_seq)
        {
            self.take_reading(body, character, &reading);
        }
        // (Only after a build went in: the rounds were noted for that, and a reading by
        // itself rearms as any reading does.)
        if put {
            self.settle_hands(body);
        }
        // The hub changed the hands with the style (MATRIX.md 25.2). Where it found
        // nothing to put into them, the player is told what to do about it.
        if let Some((was, now)) = styles
            && read
            && (was == gm_core::vocab::Mode::Fps) != (now == gm_core::vocab::Mode::Fps)
        {
            self.say_empty_hands(body);
        }
        Ok(())
    }

    /// After a change of style: a living body whose weapon hand brings nothing is told,
    /// in a line, what to put on.
    fn say_empty_hands(&self, body: EntityId) {
        let Some(p) = self.zone.player(body).filter(|p| p.alive && !p.ghost) else {
            return;
        };
        if p.worn.primary.is_some() {
            return;
        }
        let line = match p.sheet.build.mode {
            gm_core::vocab::Mode::Fps => w(W::SaidBuildHandsEmptyGunText),
            _ => w(W::SaidBuildHandsEmptyText),
        };
        if let Some(s) = self.sessions.get(&body) {
            zone_line(s, line);
        }
    }

    /// The hub's build for a character that has no body here at the moment: kept for the
    /// one that arrives, the newest of them, for as long as a reading is.
    pub(super) fn keep_build(&mut self, character: CharacterId, seq: u64, build: Build) {
        self.build_kept
            .retain(|_, (_, _, at)| at.elapsed() < GEAR_KEPT);
        let newer = self
            .build_kept
            .get(&character)
            .is_none_or(|(known, _, _)| seq > *known);
        if newer {
            self.build_kept
                .insert(character, (seq, build, Instant::now()));
        }
    }

    /// The body `body` of `character` is brought to the hub's build when it wears an
    /// older one (MATRIX.md 25.2): a build kept for the character is worn at once; and
    /// when a reading names a number (`named`) newer than what the body then wears, the
    /// hub is asked for the build, unless an ask for the character is out already (its
    /// answer brings it).
    pub(super) fn catch_up_build(&mut self, body: EntityId, character: CharacterId, named: u64) {
        let wears = |run: &Run| run.hub_slots.get(&body).map(|slot| slot.build_seq);
        let Some(had) = wears(self) else {
            return;
        };
        if let Some((seq, build, _)) = self.build_kept.remove(&character)
            && seq > had
        {
            if let Some(slot) = self.hub_slots.get_mut(&body) {
                slot.build_seq = seq;
            }
            match self.apply_build(body, build) {
                Ok(()) => info!(character, body, seq, "build kept for the arrival"),
                Err(why) => warn!(character, body, %why, "a kept build was not applied"),
            }
        }
        if wears(self).is_some_and(|has| named > has)
            && let Some(link) = self.cfg.hub.clone()
            && self.build_asks.insert(character)
        {
            let tx = self.event_tx.clone();
            tokio::spawn(async move {
                let result = link.build(character).await;
                if let Err(why) = &result {
                    warn!(character, %why, "the hub was asked for a build");
                }
                let _ = tx
                    .send(ClientEvent::BuildSet {
                        id: 0,
                        character,
                        result,
                        tell: false,
                    })
                    .await;
            });
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use gm_hub_proto::protocol::StackReading;
    use gm_net::transport::{Identity, server_config};

    const ROOM: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    /// The character the tests' body is.
    const WHO: CharacterId = 7;

    /// A wild zone of the test room with no hub behind it and nobody connected, and in it
    /// a musketeer of the test content with a hub's slot (thirty balls and three kits in
    /// its last reading, number 10): what the hub's answers to a change of build meet.
    fn a_zone() -> (Run, EntityId, Build) {
        a_zone_of(ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        })
    }

    pub(in crate::zone) fn a_zone_of(cfg: ZoneConfig) -> (Run, EntityId, Build) {
        let world = ZoneWorld::load(std::path::Path::new(ROOM)).expect("the test room is built");
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let mut run = Run::start(cfg, Arc::new(world), endpoint, None);
        let build = run.zone.content.build("musketeer").unwrap().clone();
        let id = a_body(&mut run, &build, 0);
        (run, id, build)
    }

    /// A body of `WHO` in `build`, as a claim that said the build's number is `seq`
    /// makes it.
    fn a_body(run: &mut Run, build: &Build, seq: u64) -> EntityId {
        let spawn = run.world.spawns[0];
        let id = run
            .zone
            .add_player_at(build.clone(), 1, spawn.origin, spawn.yaw);
        let stack = |item, template: &str, quantity, heals| StackReading {
            item,
            template: template.into(),
            quantity,
            heals,
        };
        run.hub_slots.insert(
            id,
            HubSlot {
                arrival_reported: false,
                rite_card: None,
                character: WHO,
                joined: Instant::now(),
                play_seconds_before: 0,
                last_save: Instant::now(),
                ghost_since: None,
                claimed_elsewhere: false,
                gear_seq: 10,
                build_seq: seq,
                worn: Default::default(),
                stacks: vec![stack(1, "ball", 30, None), stack(2, "kit", 3, Some(50))],
                bar: vec![Some("kit".into()), None, None, None],
                essence: None,
                locked: 0,
                journey: Default::default(),
                rounds: Vec::new(),
                look: Look::NONE,
                practice: None,
                answering: Vec::new(),
                skill_judged: None,
            },
        );
        run.restock(id);
        id
    }

    /// The hub's answer to a change to `build`: its first (number 1), with a reading or
    /// with none.
    fn the_hub_s(build: &Build, reading: Option<GearReading>) -> BuildAnswer {
        BuildAnswer {
            seq: 1,
            build: build.clone(),
            reading,
        }
    }

    /// Two points from agility to constitution: eight more health to have.
    fn sturdier(build: &Build) -> Build {
        let mut wanted = build.clone();
        wanted.attributes.agi -= 2;
        wanted.attributes.con += 2;
        wanted
    }

    /// J-08: the hub's answer finds a body that fell after it asked. Nobody is raised by
    /// a change of build, and no health is made of none: the build waits in the body,
    /// which wears it when it stands up.
    #[tokio::test]
    async fn a_build_answered_for_a_body_that_fell_waits_until_it_stands_up() {
        let (mut run, id, was) = a_zone();
        let wanted = sturdier(&was);
        let p = run.zone.player_mut(id).unwrap();
        (p.alive, p.health) = (false, 0);
        run.zone.events.clear();
        run.build_asks.insert(WHO);

        run.on_build_set(id, WHO, Ok(the_hub_s(&wanted, None)), false);
        let p = run.zone.player(id).unwrap();
        assert!(!p.alive, "nobody is raised by a change of build");
        assert_eq!(p.health, 0);
        assert_eq!(p.sheet.build, was);
        assert_eq!(p.pending_build.as_ref(), Some(&wanted));
        assert!(run.zone.events.is_empty(), "nobody is told it stood up");
        assert!(run.build_asks.is_empty(), "the answer is in");

        // It stands up (so an encounter raises its dead; the timed respawn takes a
        // pending build the same way).
        let (origin, yaw) = (p.mover.mv.origin, p.mover.yaw);
        run.zone.revive(id, origin, yaw, false);
        assert_eq!(run.zone.player(id).unwrap().mover.bar[0], 0, "a new body");
        run.happened_respawned(id);
        let p = run.zone.player(id).unwrap();
        assert!(p.alive);
        assert_eq!(p.sheet.build, wanted);
        assert_eq!(p.pending_build, None);
        // And it carries what it carried: the body that was raised is a new one, and
        // its kits and the balls behind its musket are counted again from the hub's
        // last reading (until 2026-12-24 a raised body had neither until the next one).
        assert_eq!((p.mover.bar[0], p.mover.guns[0].reserve), (3, 30));
    }

    /// The same for a body on its way to another zone: it takes nothing while it is a
    /// ghost (a claim there brings the build from the hub), and wears the build if it
    /// comes back unclaimed, with the pools it had.
    #[tokio::test]
    async fn a_build_answered_for_a_body_on_its_way_is_worn_if_it_comes_back() {
        let (mut run, id, was) = a_zone();
        let wanted = sturdier(&was);
        run.zone.set_ghost(id, true);
        run.zone.player_mut(id).unwrap().health = 31;

        run.on_build_set(id, WHO, Ok(the_hub_s(&wanted, None)), false);
        let p = run.zone.player(id).unwrap();
        assert_eq!(p.sheet.build, was);
        assert_eq!(p.pending_build.as_ref(), Some(&wanted));
        run.wear_waiting(id);
        assert_eq!(
            run.zone.player(id).unwrap().sheet.build,
            was,
            "a ghost still"
        );

        run.zone.set_ghost(id, false);
        run.wear_waiting(id);
        let p = run.zone.player(id).unwrap();
        assert_eq!(p.sheet.build, wanted);
        assert_eq!((p.pending_build.as_ref(), p.health), (None, 31));
    }

    /// J-05: the reading that comes with the answer is skipped when the body has a newer
    /// one, and the body carries what it carried all the same: its kits on the bar, the
    /// balls behind its musket, the rounds in it. (Until 2026-12-24 the change made a
    /// new body of it and only a reading put the bar and the reserve back.)
    #[tokio::test]
    async fn a_build_set_without_its_reading_leaves_the_bar_and_the_reserve() {
        let (mut run, id, was) = a_zone();
        let wanted = sturdier(&was);
        let p = run.zone.player_mut(id).unwrap();
        p.mover.guns[0].magazine = 0;
        let carried = (p.mover.guns, p.mover.bar);
        assert_eq!((carried.0[0].reserve, carried.1[0]), (30, 3));
        // The reading of the answer: older than the body's (5 before 10), and of a
        // character that carries nothing.
        let older = GearReading {
            seq: 5,
            gear: p.gear,
            templates: Default::default(),
            stacks: Vec::new(),
            bar: vec![None; 4],
            essence: None,
            locked: 0,
            journey: Default::default(),
            build_seq: 1,
        };

        run.on_build_set(id, WHO, Ok(the_hub_s(&wanted, Some(older))), true);
        let p = run.zone.player(id).unwrap();
        assert_eq!(p.sheet.build, wanted);
        assert_eq!((p.mover.guns, p.mover.bar), carried);
        assert_eq!(run.hub_slots[&id].gear_seq, 10);
    }

    /// MATRIX.md 25.2, the window a build's number closes: the hub's answer to a change
    /// comes while the character has no body in the zone (it hung up and is entering
    /// again), and the body that arrives was claimed before the hub wrote. The answer is
    /// kept, and the arrival wears it without another claim; a kept build that is no
    /// newer than the claim's is not worn; and a build is applied once, whatever is
    /// said twice.
    #[tokio::test]
    async fn an_answer_that_found_no_body_is_worn_by_the_one_that_arrives() {
        let (mut run, old, was) = a_zone();
        let wanted = sturdier(&was);
        run.forget_body(old);
        run.zone.remove_player(old);

        // The answer (the build's number 1) finds nobody.
        run.build_asks.insert(WHO);
        run.on_build_set(old, WHO, Ok(the_hub_s(&wanted, None)), false);
        assert!(run.build_asks.is_empty());
        // The body of a claim read before the write: the old build, number 0.
        let id = a_body(&mut run, &was, 0);
        run.catch_up_build(id, WHO, 0);
        let p = run.zone.player(id).unwrap();
        assert_eq!(
            p.sheet.build, wanted,
            "the hub's build, with no further claim"
        );
        assert_eq!(run.hub_slots[&id].build_seq, 1);
        assert!(run.build_kept.is_empty());

        // Said again, the same number: nothing is applied twice.
        run.zone.events.clear();
        run.on_build_set(id, WHO, Ok(the_hub_s(&was, None)), false);
        assert_eq!(run.zone.player(id).unwrap().sheet.build, wanted);
        assert!(run.zone.events.is_empty());

        // A kept build that the claim already has (number 1 against a claim of 1 or
        // later) is not worn over it.
        run.forget_body(id);
        run.zone.remove_player(id);
        run.keep_build(WHO, 1, was.clone());
        let id = a_body(&mut run, &wanted, 1);
        run.catch_up_build(id, WHO, 1);
        assert_eq!(run.zone.player(id).unwrap().sheet.build, wanted);
    }

    /// The same window with the old body still there: the answer was given to it, and
    /// the character joins again with a claim read before the hub wrote. The old body's
    /// build goes to the new one with its number.
    #[tokio::test]
    async fn a_body_that_is_replaced_hands_its_build_on() {
        let (mut run, old, was) = a_zone();
        let wanted = sturdier(&was);
        run.on_build_set(old, WHO, Ok(the_hub_s(&wanted, None)), false);
        assert_eq!(run.zone.player(old).unwrap().sheet.build, wanted);

        // Whoever still looks through the old body has read why it goes.
        let (link, _endpoints, _ours) = snapshot::tests::a_link().await;
        let (control, mut said) = mpsc::channel(8);
        let session = Session::new(old, "Old".into(), link, control);
        run.sessions.insert(old, session);

        run.drop_rejoined(old, WHO);
        assert!(run.zone.player(old).is_none());
        assert!(run.sessions.is_empty());
        let FromZone::Kick(why) = said.try_recv().expect("it is told") else {
            panic!("something else is said first");
        };
        assert_eq!(why, words::w(W::SaidKickedTakenText));
        let id = a_body(&mut run, &was, 0);
        run.catch_up_build(id, WHO, 0);
        assert_eq!(run.zone.player(id).unwrap().sheet.build, wanted);
        assert_eq!(run.hub_slots[&id].build_seq, 1);
    }
}
