//! What a body wears and runs on: wearing, the hub's readings, the game masters' tuning
//! (GM.md). A change of build is `zone/build.rs`.

use gm_core::build::opens;

use super::*;

impl Run {
    /// `ClientEvent::Gm`: a game master's act (GM.md 2); anyone else's is refused. A change
    /// of the tuning is tried on the content as loaded; what content would refuse is
    /// refused here, and the tuning stands as it was.
    pub(super) fn on_gm(&mut self, id: EntityId, op: GmOp) {
        let Some(s) = self.sessions.get(&id) else {
            return;
        };
        if !s.gm {
            s.send_control(FromZone::Gm(GmNews::Refused("not a game master".into())));
            return;
        }
        let name = s.name.clone();
        let (result, tuned) = self.gm_act(id, &name, op);
        let result = match tuned {
            Some(next) if result.is_ok() => self.retune(next, &name),
            _ => result,
        };
        if let (Err(e), Some(s)) = (result, self.sessions.get(&id)) {
            s.send_control(FromZone::Gm(GmNews::Refused(e)));
        }
    }

    /// The act: a heal or a respec is done here; a change of the tuning is only made up
    /// (`retune` makes it stand).
    fn gm_act(
        &mut self,
        id: EntityId,
        name: &str,
        op: GmOp,
    ) -> (Result<(), String>, Option<Tuning>) {
        let mut tuned = None;
        let result: Result<(), String> = match op {
            GmOp::Tempo(t) => {
                let (lo, hi) = gm_core::tuning::TEMPO_RANGE;
                if !(lo..=hi).contains(&t) {
                    Err(format!("the tempo is between {lo} and {hi}"))
                } else {
                    let mut next = self.tuning.clone();
                    next.tempo = t;
                    tuned = Some(next);
                    Ok(())
                }
            }
            GmOp::Ability(a) => {
                if !self.cfg.content.abilities.iter().any(|d| d.key == a.key) {
                    Err(format!("no ability {}", a.key))
                } else {
                    let mut next = self.tuning.clone();
                    next.set(a);
                    tuned = Some(next);
                    Ok(())
                }
            }
            GmOp::ResetTuning => {
                tuned = Some(self.tuning.reset());
                Ok(())
            }
            GmOp::Heal { everyone } => {
                let ids: Vec<EntityId> = if everyone {
                    self.zone.players().map(|p| p.id).collect()
                } else {
                    vec![id]
                };
                for who in ids {
                    self.zone.make_whole(who);
                }
                info!(%name, everyone, "gm: healed");
                Ok(())
            }
            GmOp::Respec(build) => {
                let r = self.zone.respec_now(id, build).map_err(|e| e.to_string());
                if r.is_ok() {
                    info!(%name, "gm: respec now");
                }
                r
            }
            GmOp::Scene { key } => self.gm_scene(id, &key),
            GmOp::Fixture { fixture, state } => self.gm_fixture(fixture, state),
            GmOp::Pace(pace) => {
                let (lo, hi) = gm_core::tuning::PACE_RANGE;
                if !(lo..=hi).contains(&pace) {
                    Err(format!("the pace is between {lo} and {hi}"))
                } else {
                    tuned = Some(Tuning {
                        pace,
                        ..self.tuning.clone()
                    });
                    Ok(())
                }
            }
        };
        (result, tuned)
    }

    /// A tuning content accepts stands: the zone runs the new numbers, the file keeps
    /// them, everyone gets a new `Content`, and the game masters the tuning as it is.
    fn retune(&mut self, next: Tuning, name: &str) -> Result<(), String> {
        let next_pack = next.apply(&self.cfg.content, self.rate);
        if let Err(e) = next_pack.validate(self.rate) {
            return Err(format!("content refuses that: {e}"));
        }
        self.tuning = next;
        // (A change of the pace alone leaves the simulation as it is.)
        if next_pack != *self.pack {
            self.pack = Arc::new(next_pack);
            self.zone.retune((*self.pack).clone());
        }
        self.keep_pace();
        info!(
            %name,
            tempo = self.tuning.tempo,
            pace = self.tuning.pace,
            abilities = self.tuning.abilities.len(),
            "gm: content tuned"
        );
        if let Some(path) = &self.cfg.tuning_file
            && let Err(e) = gm_content::tuning::write(path, &self.tuning)
        {
            warn!(path = %path.display(), "tuning not written: {e}");
        }
        for (sid, s) in &self.sessions {
            let Some(p) = self.zone.player(*sid) else {
                continue;
            };
            s.send_control(FromZone::Content {
                pack: (*self.pack).clone(),
                own: p.sheet.build.clone(),
                team: p.team(),
                props: self.cfg.looks.props.clone(),
                worn: p.worn.clone(),
                pace: self.tuning.pace,
            });
            if s.gm {
                s.send_control(FromZone::Gm(GmNews::Tuning(self.tuning.clone())));
            }
        }
        Ok(())
    }

    /// What goes by the wall clock follows the tuning's pace: when the ticks are due, what
    /// a tick may take, what is recorded of it.
    fn keep_pace(&mut self) {
        self.scheduler.set_pace(self.tuning.pace);
        self.metrics.set_period(self.scheduler.period());
        if let Some(rec) = &mut self.recorder {
            rec.set_pace(self.tuning.pace);
        }
    }

    /// `ClientEvent::Wear`.
    pub(super) fn on_wear(&mut self, id: EntityId, item: i64, on: bool, place: Option<u8>) {
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        let refuse = |session: &Session, why: &str| {
            session.send_control(FromZone::WearResult {
                item,
                result: Err(why.to_string()),
            });
        };
        // A hand that holds a weapon of the rack takes nothing else (START.md 3.3).
        if self.hub_slots.get(&id).is_some_and(|slot| slot.lent()) {
            refuse(session, words::w(words::W::SaidPracticeWearText));
            return;
        }
        if !session.begin_gear_request() {
            refuse(session, w(W::SaidOneAtATimeText));
            return;
        }
        // What a body wears changes while it stands alive and in person, and
        // not in a fight (ITEMS.md 5): only the zone knows either.
        let request = (|| {
            let link = self.cfg.hub.clone().ok_or(w(W::SaidWearNotHereText))?;
            let slot = self.hub_slots.get(&id).ok_or(w(W::SaidWearNotHereText))?;
            let p = self
                .zone
                .player(id)
                .filter(|p| p.alive && !p.ghost)
                .ok_or(w(W::SaidNotNowText))?;
            let fight = self
                .zone
                .rate
                .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32);
            if p.fought_within(self.zone.tick, fight) {
                return Err(w(W::SaidNotInFightText));
            }
            Ok((link, slot.character))
        })();
        match request {
            Ok((link, character)) => {
                let tx = self.event_tx.clone();
                tokio::spawn(async move {
                    let worn = |result, tell| ClientEvent::Worn {
                        id,
                        character,
                        item,
                        result,
                        tell,
                    };
                    let asked = link.wear(character, item, on, place);
                    tokio::pin!(asked);
                    match tokio::time::timeout(HUB_PATIENCE, &mut asked).await {
                        Ok(result) => {
                            let _ = tx.send(worn(result, true)).await;
                        }
                        Err(_) => {
                            // The player is told and may ask again; what the
                            // hub answers in the end is still what the
                            // character wears, and is applied when it comes.
                            let silent = Err(w(W::SaidNoAnswerText).to_string());
                            let _ = tx.send(worn(silent, true)).await;
                            let late = asked.await;
                            if late.is_ok() {
                                let _ = tx.send(worn(late, false)).await;
                            }
                        }
                    }
                });
            }
            Err(why) => {
                session.cancel_gear_request();
                refuse(session, why);
            }
        }
    }

    /// What a body's worn things bring to its kit (GEAR.md 2), from the hub's six template
    /// keys: into the body at once (`Zone::set_worn`, which rearms it), and told to its
    /// client when it changed, so that both compile the one sheet. Asked at the claim,
    /// after every reading, and after a respawn applied a build (the staff's bolt is the
    /// build's choice).
    pub(super) fn refit(&mut self, body: EntityId, templates: &[String]) {
        // In the practice ground (START.md 3.3) a weapon of the rack that the build's
        // style no longer holds goes back first: the kit is of the hands it ends with.
        let put_back = self.lent_fits(body);
        let templates = put_back.as_ref().map_or(templates, |hands| &hands[..]);
        let Some(p) = self.zone.player(body) else {
            return;
        };
        let mut worn =
            gm_content::worn::worn_of(&self.cfg.looks, &self.pack, &p.sheet.build, templates);
        // The ladder's locks and the Essence (SKILLS.md 4, 5) are the hub's reading; in
        // the practice ground the locks are lifted and the form may be the weapon's.
        if let Some(slot) = self.hub_slots.get(&body) {
            worn.locked = slot.locked_played();
            if let Some((form, in_hand)) = slot.essence_played(&self.cfg.looks, templates) {
                gm_content::worn::essence_of(
                    &mut worn,
                    &self.cfg.looks,
                    &self.pack,
                    templates,
                    &form,
                    in_hand,
                );
            }
        }
        // The frames' stamina (GEAR.md 6) is the hub's reading of the materials, set into
        // the body before this is asked; the client predicts with it, so it rides in `Worn`.
        worn.stamina_blows = p.gear.stamina_blows;
        worn.stamina_block = p.gear.stamina_block;
        if self.zone.set_worn(body, worn.clone()) {
            info!(body, primary = ?worn.primary, guard = ?worn.guard, "worn");
            // The body was rearmed and its guns are as issued: what it carries is counted
            // again, for the guns it holds now.
            self.restock(body);
            if let Some(s) = self.sessions.get(&body) {
                s.send_control(FromZone::Worn(worn));
            }
        }
    }

    /// `Unlocked` (START.md 5), one for each thing a reading opened (`opened`: bits of
    /// `opens`), after the kit was fitted with it: the stage that opens it (the first
    /// stage of the journey whose `opens` names it), the one bit, and the ability that
    /// now sits there, as an index into the pack (the second move: what the kit plays,
    /// the weapon's or the bare hands'; the spell and the signature: the weapon's);
    /// `None` when this weapon and this body's element bring nothing to the cell (a
    /// musket has no spell and no form), and always for the arena.
    fn tell_unlocked(&mut self, body: EntityId, opened: u8) {
        if opened == 0 {
            return;
        }
        let (Some(s), Some(p)) = (self.sessions.get(&body), self.zone.player(body)) else {
            return;
        };
        let (worn, kit) = (&p.worn, &p.sheet.kit);
        // What the fitted kit plays on the second button, as an index into the pack.
        let second = kit
            .secondary
            .and_then(|i| kit.abilities.get(i as usize))
            .map(|a| a.id.0 - 1);
        for bit in [opens::SECOND, opens::SPELL, opens::SIGNATURE, opens::ARENA] {
            if opened & bit == 0 {
                continue;
            }
            let Some(stage) = self.pack.stages.iter().find(|st| st.opens & bit != 0) else {
                continue;
            };
            let ability = match bit {
                opens::SECOND => second,
                opens::SPELL => worn.spell,
                opens::SIGNATURE => worn.signature,
                _ => None,
            };
            info!(body, stage = %stage.key, cell = bit, ?ability, "unlocked");
            s.send_control(FromZone::Unlocked {
                stage: stage.key.clone(),
                cell: bit,
                ability,
            });
        }
    }

    /// The stacks the hub last read for `body`, put into it again (`Zone::set_stacks`):
    /// the reserve behind each gun it holds and the item bar. After whatever rearmed the
    /// body, made a new one of it or changed what its hands hold; a body without a slot
    /// of the hub carries nothing to count. In the practice ground shot is free: the
    /// reserve is the stack's cap (`practice_reserve`).
    pub(super) fn restock(&mut self, body: EntityId) {
        if let Some(slot) = self.hub_slots.get(&body) {
            self.zone.set_stacks(body, &slot.carried(), &slot.bar);
            self.practice_reserve(body);
        }
    }

    /// A reading of the hub taken into the body `body` of `character` (ITEMS.md 3.3): what
    /// it wears and carries, its Essence, its journey and the ladder's locks, the kit they
    /// make, and what everybody sees it hold. The caller has seen that it is newer than
    /// what the body has.
    pub(super) fn take_reading(
        &mut self,
        body: EntityId,
        character: CharacterId,
        reading: &GearReading,
    ) {
        // What it held before the reading, then the reading
        // (Gemini's review: measured after, the look never
        // changed and nobody was told).
        let before = look_of(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            &self.hub_slots,
            &self.sheaths,
            body,
        );
        // What the reading opens that the body did not have (START.md 5), bits of
        // `opens`: told as facts once the kit is fitted, below.
        let mut opened = 0u8;
        let mut moved = false;
        // What the body plays of the reading: in the practice ground the rack's weapon
        // stays in the hand and has no make (START.md 3.3).
        let mut played = (reading.gear, reading.templates.clone());
        let keeps_the_peace = self.keeps_the_peace();
        if let Some(slot) = self.hub_slots.get_mut(&body) {
            slot.gear_seq = reading.seq;
            slot.worn = reading.templates.clone();
            played = (
                slot.read_gear(&self.cfg.looks, reading.gear),
                slot.templates().clone(),
            );
            slot.stacks = reading.stacks.clone();
            slot.bar = reading.bar.clone();
            if slot.essence.is_none() && reading.essence.is_some() {
                opened |= opens::SIGNATURE;
            }
            if !slot.journey.bound && reading.journey.bound {
                opened |= opens::ARENA;
            }
            slot.essence = reading.essence.clone();
            // Where it stands on its journey (START.md 5): told when
            // the reading changed it.
            if slot.journey != reading.journey {
                slot.journey = reading.journey.clone();
                self.director.set_passed(body, &slot.journey.passed);
                // (Bound: at war with the other players from now on, WORLD.md 16.)
                if keeps_the_peace {
                    self.zone.set_peaceful(body, !reading.journey.bound);
                }
                moved = true;
                if let Some(s) = self.sessions.get(&body) {
                    s.send_control(FromZone::Journey(reading.journey.clone()));
                }
            }
            let cells = slot.locked & !reading.locked;
            opened |= cells & (opens::SECOND | opens::SPELL);
            slot.locked = reading.locked;
        }
        if moved {
            self.keep_order(body);
        }
        self.zone.set_gear(body, played.0);
        // The kit first, then the stacks: a gun's reserve is the stack of the gun the body
        // holds now, not of what it held before the reading.
        self.refit(body, &played.1);
        match self.hub_slots.contains_key(&body) {
            true => self.restock(body),
            false => self
                .zone
                .set_stacks(body, &stacks_of(reading), &reading.bar),
        }
        self.tell_unlocked(body, opened);
        info!(
            character,
            dealt = ?reading.gear.dealt,
            taken = ?reading.gear.taken,
            "gear"
        );
        // What it holds may have changed with it (LOOK.md 6.2).
        let look = look_of(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            &self.hub_slots,
            &self.sheaths,
            body,
        );
        if look != before {
            info!(character, body, held = look.held, "look");
            for s in self.sessions.values() {
                s.send_control(FromZone::Look { id: body, look });
            }
        }
        // And the build, when the reading says the hub holds a newer one than the body
        // wears (MATRIX.md 25.2).
        self.catch_up_build(body, character, reading.build_seq);
    }

    /// `ClientEvent::Worn`.
    pub(super) fn on_worn(
        &mut self,
        id: EntityId,
        character: CharacterId,
        item: i64,
        result: Result<GearReading, String>,
        tell: bool,
    ) {
        // What the hub holds is what the body has, at once. It goes to the body
        // the *character* has now (it may have joined again since it asked), and
        // only if it is newer than what that has.
        if let Ok(reading) = &result {
            let here = self
                .hub_slots
                .iter()
                .find(|(_, slot)| slot.character == character)
                .map(|(body, slot)| (*body, slot.gear_seq));
            match here {
                Some((body, gear_seq)) => {
                    if reading.seq > gear_seq {
                        self.take_reading(body, character, reading);
                    }
                }
                None => {
                    // No body at the moment: kept for the one a join in
                    // flight is about to make.
                    self.gear_kept.retain(|_, (_, at)| at.elapsed() < GEAR_KEPT);
                    let newer = self
                        .gear_kept
                        .get(&character)
                        .is_none_or(|(known, _)| reading.seq > known.seq);
                    if newer {
                        self.gear_kept
                            .insert(character, (reading.clone(), Instant::now()));
                    }
                }
            }
        }
        if tell
            && let Some(s) = self.sessions.get_mut(&id)
            && s.end_gear_request()
        {
            s.send_control(FromZone::WearResult {
                item,
                result: result.map(|_| ()),
            });
        }
    }
}
