//! What the director did this tick (COMPANIONS.md): rosters, squads, encounters, loot, trials.

use gm_core::trial::Failure;

use super::*;

impl Run {
    /// The director's own step after the simulation's, and what it did.
    pub(super) fn direct(&mut self, events: &[ZoneEvent]) {
        let t_minds = Instant::now();
        self.director.post_step(
            &mut self.zone,
            &fixtures::walled(&self.world, &self.fixed),
            events,
        );
        self.phases.minds += t_minds.elapsed();
        // On land, each creature's part in a fight that ended: who pulled it, how far it
        // chased, where it stood when the fight was over (docs/WORLD.md 7).
        for c in self.director.take_chases() {
            info!(
                encounter = %c.encounter,
                state = ?c.state,
                creature = c.creature,
                name = %c.name,
                first = ?c.first,
                farthest = format_args!("{:.0}", c.farthest),
                at_end = format_args!("{:.0}", c.at_end),
                post = format_args!("{:.0} {:.0} {:.0}", c.post.x, c.post.y, c.post.z),
                "a creature's chase"
            );
        }
        for ev in std::mem::take(&mut self.director.events) {
            match ev {
                DirectorEvent::Spawned { id, name, kind } => self.directed_spawned(id, name, kind),
                DirectorEvent::Removed { id } => self.directed_removed(id),
                DirectorEvent::Squad { commander } => self.directed_squad(commander),
                DirectorEvent::Encounter { name, state, tell } => {
                    self.directed_encounter(name, state, tell)
                }
                DirectorEvent::Loot {
                    encounter,
                    kill,
                    grants,
                } => self.directed_loot(encounter, kill, grants),
                DirectorEvent::Told { name, human, state } => {
                    self.directed_told(name, human, state)
                }
                DirectorEvent::PutBack { human, room } => self.directed_put_back(human, room),
                DirectorEvent::Trial {
                    human,
                    encounter,
                    key,
                    name,
                    verdict,
                    standing,
                    side,
                    secs,
                } => self.directed_trial(
                    human,
                    Judged {
                        // A fight a practising body took part in passes no trial, its
                        // own or anybody's (START.md 3.3).
                        practised: self.practised.marked(&encounter),
                        key,
                        name,
                        verdict,
                        standing,
                        side,
                        secs,
                        encounter,
                    },
                ),
                DirectorEvent::Owes {
                    human,
                    encounter,
                    key,
                } => self.directed_owes(human, &encounter, &key),
                DirectorEvent::Teaches {
                    human,
                    creature,
                    lesson,
                } => self.directed_lesson(human, creature, lesson),
                DirectorEvent::Rested { tell, .. } => {
                    for id in tell {
                        if let Some(s) = self.sessions.get(&id) {
                            zone_line(s, words::w(words::W::SaidMasterUpText));
                        }
                    }
                }
            }
        }
        self.tell_parts();
        self.tell_returning();
        self.tell_squads();
    }

    /// `FromZone::Squad`: the commanders of the squads that changed are told, once, what
    /// the squad is now. Who is in it and what they were ordered goes out at once; what
    /// they do (`SquadEntry::doing`) four times a second at most: it is read, not played by.
    fn tell_squads(&mut self) {
        let doing_too = self
            .zone
            .tick
            .is_multiple_of((self.zone.rate.hz() / 4).max(1));
        self.squads_dirty.retain(|&commander| {
            let Some(s) = self.sessions.get_mut(&commander) else {
                return false;
            };
            let entries = squad_entries(&self.director, &self.zone, commander);
            let same_but_doing = s.squad_told.len() == entries.len()
                && s.squad_told.iter().zip(&entries).all(|(told, now)| {
                    *told
                        == SquadEntry {
                            doing: told.doing,
                            ..now.clone()
                        }
                });
            if same_but_doing && !doing_too {
                return s.squad_told != entries;
            }
            if s.squad_told != entries {
                s.squad_told = entries.clone();
                s.send_control(FromZone::Squad(entries));
            }
            false
        });
    }

    /// `FromZone::Part` (START.md 5, COMPANIONS.md 11): every body on the ledger of an
    /// engaged encounter that a trial of this map with `own` above 0 judges is told its
    /// own part, four times a second at most and only when it changed; `None` once no
    /// such rule applies to it any more. The measure is the ledger's: a client cannot
    /// make it from the hits it sees. While a stage waits for the wash it stands on, the
    /// fight being over.
    fn tell_parts(&mut self) {
        let every = (self.zone.rate.hz() / 4).max(1);
        if !self.zone.tick.is_multiple_of(every) {
            return;
        }
        let pm = |v: u32| v.min(1000) as u16;
        let mut now: BTreeMap<EntityId, control::TakingPart> = BTreeMap::new();
        for part in self.director.taking_part(&self.zone) {
            // A fight somebody practised in passes no trial (START.md 5): no part is told.
            if self.practised.marked(part.encounter).is_some() {
                continue;
            }
            let (standing, base) = (part.standing, encounter_base(part.encounter));
            let asks = self
                .pack
                .trials
                .iter()
                .find(|t| t.own > 0 && t.map == self.world.name && t.encounter == base);
            if let Some(trial) = asks {
                let (need, acts) = trial.asks(standing.humans);
                let told = control::TakingPart {
                    key: trial.key.clone(),
                    part: pm(standing.own),
                    need,
                    mix: standing.mix.into(),
                    acts: control::Acts::of(standing.acts, acts),
                    holding: part.holding,
                    role: role_of(&self.zone, part.human),
                    wash: control::Wash::of(trial.wash, &standing),
                    over: part.over,
                    round: self.director.round_of(part.encounter, part.human).map(|r| {
                        control::Round {
                            n: r.n as u8,
                            of: r.of as u8,
                            asks: r.asks,
                            done: r.blows.0,
                            need: r.blows.1,
                        }
                    }),
                };
                // (Who goes on to the next fight with the wash still owed is told of the
                // debt: that is the stage he stands at.)
                if part.over || !now.contains_key(&part.human) {
                    now.insert(part.human, told);
                }
            }
        }
        for (id, s) in self.sessions.iter_mut() {
            let part = now.remove(id);
            if s.part_told != part {
                s.part_told = part.clone();
                s.send_control(FromZone::Part(part));
            }
        }
    }

    /// The look of a body the director drives, as it stands now.
    pub(super) fn driven_look(&self, id: EntityId, kind: gm_ai::BodyKind) -> Look {
        let hired = matches!(kind, gm_ai::BodyKind::Companion { owner }
            if self.director.squad(owner).iter().any(|m| m.id == id && !m.recruit));
        directed_look_as(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            id,
            (kind, hired),
            Some(&self.sheaths),
        )
    }

    /// `DirectorEvent::Spawned`.
    pub(super) fn directed_spawned(&mut self, id: EntityId, name: String, kind: gm_ai::BodyKind) {
        let team = self.zone.player(id).map_or(0, |p| p.team());
        let model = self.companion_models.get(&id).map(|m| m.id);
        let look = self.driven_look(id, kind);
        let body = self.zone.player(id).and_then(|p| p.body());
        for s in self.sessions.values() {
            s.send_control(FromZone::PlayerInfo {
                id,
                name: name.clone(),
                team,
                model,
                kind: wire_kind(kind),
                look,
                body,
            });
        }
    }

    /// `DirectorEvent::Removed`.
    pub(super) fn directed_removed(&mut self, id: EntityId) {
        self.companion_models.remove(&id);
        self.hire_expiry.remove(&id);
        for s in self.sessions.values() {
            s.send_control(FromZone::PlayerLeft(id));
        }
    }

    /// `DirectorEvent::Squad`.
    pub(super) fn directed_squad(&mut self, commander: EntityId) {
        if !self.squads_dirty.contains(&commander) {
            self.squads_dirty.push(commander);
        }
    }

    /// `DirectorEvent::Encounter`: an encounter changed its state. The news is for who
    /// fights it (START.md 5): `tell` is the humans the director told it was theirs
    /// (`directed_told`), nobody at the engaging itself, and never anybody for creatures
    /// that only stand. A post's number (`yard#2`) is not a client's to read.
    pub(super) fn directed_encounter(
        &mut self,
        name: String,
        state: EncounterState,
        tell: Vec<EntityId>,
    ) {
        let wire = match state {
            EncounterState::Engaged => {
                self.report.encounters_engaged += 1;
                control::EncounterState::Engaged
            }
            EncounterState::Reset => {
                self.report.encounters_reset += 1;
                control::EncounterState::Reset
            }
            EncounterState::Cleared { secs } => {
                self.report.encounters_cleared += 1;
                self.report.last_clear_secs = secs;
                control::EncounterState::Cleared { secs }
            }
        };
        info!(encounter = %name, ?state, "encounter");
        if matches!(state, EncounterState::Cleared { .. }) {
            self.chest_ready(&name);
            self.raid_cleared(&name);
        }
        // Its fight is over: so are the marks of who practised in it (the trials of a
        // clearing were judged before this, `directed_trial`).
        if state != EncounterState::Engaged {
            self.practised.over(&name);
        }
        let base = encounter_base(&name);
        for id in tell {
            if let Some(s) = self.sessions.get(&id) {
                s.send_control(FromZone::Encounter {
                    name: base.to_string(),
                    state: wire,
                });
            }
            if state == EncounterState::Reset {
                self.say_again(id, base, false);
            }
        }
    }

    /// The fight a human was in is thrown away, and it is told so in a sentence (B-19: the
    /// Warden was whole again, and nobody had said it). Not of a room that is behind it, when
    /// it ran past those who stand there again; a boss is worth the word every time.
    fn say_again(&self, human: EntityId, encounter: &str, goes_on: bool) {
        let passed = |slot: &HubSlot| self.order.passed(&self.pack, encounter, &slot.journey);
        if self.hub_slots.get(&human).is_some_and(passed) && !self.director.has_boss(encounter) {
            return;
        }
        let squad = !self.director.squad(human).is_empty();
        let said = self
            .order
            .again_words(&self.pack, encounter, squad, goes_on);
        if let (Some(s), Some(said)) = (self.sessions.get(&human), said) {
            zone_line(s, said);
        }
    }

    /// `DirectorEvent::Told`: news of an encounter for one human: the fight became its
    /// own (its party got onto the ledger), or its party went out of one that goes on.
    pub(super) fn directed_told(&mut self, name: String, human: EntityId, state: EncounterState) {
        let Some(s) = self.sessions.get(&human) else {
            return;
        };
        let base = encounter_base(&name);
        s.send_control(FromZone::Encounter {
            name: base.to_string(),
            state: match state {
                EncounterState::Engaged => control::EncounterState::Engaged,
                EncounterState::Reset => control::EncounterState::Reset,
                EncounterState::Cleared { secs } => control::EncounterState::Cleared { secs },
            },
        });
        if state == EncounterState::Reset {
            self.say_again(human, base, true);
            return;
        }
        // One that came back before its time carries nothing (START.md 5, "In order"): said
        // to whoever begins the fight, who may not have been there when it was called.
        if state == EncounterState::Engaged && self.director.bare(&self.zone, &name) {
            zone_line(s, self.order.bare_words(base));
        }
        // A fight whose stage is not his yet (START.md 5, "Doors": he walked through a door
        // somebody opened, and an earlier room is still before him): it will not count for
        // him and pays him nothing, and he is told so as it begins, not on its card.
        if state == EncounterState::Engaged
            && let Some(first) = self.out_of_his_turn(human, base)
        {
            zone_line(s, gm_words::fixture::not_yours(&first));
        }
        // A fight that has role trials: they are for one player and a squad, and a
        // party of people is told so when it begins, not after the kill. (The ladder's
        // steps have no such condition and pass everyone who did its part: START.md 5.)
        let trials = state == EncounterState::Engaged
            && self
                .zone
                .content
                .trials
                .iter()
                .any(|t| t.map == self.world.name && t.encounter == base && t.max_humans == 1);
        let of_a_party = self
            .hub_slots
            .get(&human)
            .is_some_and(|slot| self.parties.of(slot.character).is_some());
        if trials && of_a_party {
            zone_line(s, words::w(words::W::SaidTrialsForOneText));
        }
    }

    /// The stage that comes first for a human, by its key, when the fight of `encounter` is
    /// a later stage's than his journey has reached (the books would refuse its pass).
    fn out_of_his_turn(&self, human: EntityId, encounter: &str) -> Option<String> {
        let journey = &self.hub_slots.get(&human)?.journey;
        if journey.bound {
            return None;
        }
        let pack = &self.zone.content;
        let fight =
            |t: &&gm_core::trial::TrialDef| t.map == self.world.name && t.encounter == encounter;
        let at = (pack.stages.iter())
            .position(|s| pack.trials.iter().filter(fight).any(|t| t.key == s.trial))?;
        Some(pack.shut_by(at, &journey.passed)?.key.clone())
    }

    /// `DirectorEvent::Loot`.
    pub(super) fn directed_loot(
        &mut self,
        encounter: String,
        kill: u64,
        grants: Vec<gm_ai::director::LootGrant>,
    ) {
        // The kill's reference: unique across restarts of this zone process.
        let reference = ((self.started_unix & 0xffff_ffff) << 24) as i64 | kill as i64;
        // A chest its creatures guarded holds the drop until it is opened (START.md 5,
        // "Doors"): the same grants, by character, told and reported then.
        let grants = match self.hold_loot(&encounter, reference, grants) {
            Ok(()) => return,
            Err(grants) => grants,
        };
        let mut items: Vec<(CharacterId, String)> = Vec::new();
        let mut coins: Vec<(CharacterId, i64)> = Vec::new();
        for g in &grants {
            self.report.loot_items += g.items.len() as u64;
            info!(encounter = %encounter, human = g.human, items = ?g.items, coin = g.coin, "loot");
            if let Some(s) = self.sessions.get(&g.human) {
                s.send_control(FromZone::Loot {
                    encounter: encounter_base(&encounter).to_string(),
                    items: g.items.clone(),
                    coin: g.coin,
                });
            }
            if let Some(slot) = self.hub_slots.get(&g.human) {
                items.extend(g.items.iter().map(|m| (slot.character, m.clone())));
                if g.coin > 0 {
                    coins.push((slot.character, g.coin as i64));
                }
            }
        }
        // One report per kill, repeated until the hub answers; the hub pays a
        // reference once (ECONOMY.md 9).
        self.report_kill(reference, items, coins);
    }

    /// `DirectorEvent::Trial`: a trial judged its candidate. The client is told the
    /// verdict as facts (`TrialResult`, START.md 5) and, right after it, the sentence
    /// its old handler prints (`Trial`). A failure is told at once. A pass of a hub's
    /// character is told once the hub has it (`on_trial_answered`): the hub records it,
    /// pays the stage's reward at the first one and says whether it was the first.
    pub(super) fn directed_trial(&mut self, human: EntityId, judged: Judged) {
        let Judged {
            practised,
            key,
            name,
            verdict,
            standing,
            side,
            secs,
            encounter,
        } = judged;
        let passed = verdict.is_ok() && practised.is_none();
        info!(
            human,
            trial = %key,
            passed,
            %standing,
            own = standing.own,
            last_blow = standing.last_blow,
            "trial"
        );
        if passed {
            self.report.trials_passed += 1;
        }
        // The fight is over for it: the live part goes before the verdict comes.
        if let Some(s) = self.sessions.get_mut(&human)
            && s.part_told.take().is_some()
        {
            s.send_control(FromZone::Part(None));
        }
        let trial = self.pack.trials.iter().find(|t| t.key == key);
        let back = match passed {
            true => self.director.returns_in(&self.zone, &encounter),
            // (He needs them: they come back for him, START.md 5, "In order".)
            false => self.director.returns_for(&self.zone, human, &encounter),
        };
        let pm = |v: u32| v.min(1000) as u16;
        let side = side
            .iter()
            .take(control::MAX_SIDE)
            .map(|of| control::OfSide {
                name: self.name_of(of.id),
                companion: !of.human,
                did: of.did.into(),
            })
            .collect();
        let (need, acts) = trial.map(|t| t.asks(standing.humans)).unwrap_or_default();
        let result = control::TrialResult {
            key: key.clone(),
            passed,
            // The hub's to say, with what it paid.
            first: false,
            secs,
            own_part: pm(standing.own),
            need,
            mix: standing.mix.into(),
            acts: control::Acts::of(standing.acts, acts),
            last_blow: standing.last_blow,
            party_deaths: standing.party_deaths.min(u8::MAX as u32) as u8,
            own_side: standing.wounded.min(u16::MAX as u32) as u16,
            side,
            reward: Default::default(),
            failure: match (practised, verdict) {
                (Some(_), _) => Some(control::TrialFailure::Practised),
                (_, Err(Failure::OwnShare { .. })) if !standing.there => {
                    Some(control::TrialFailure::NotThere)
                }
                _ => verdict.err().map(Into::into),
            },
            role: role_of(&self.zone, human),
            wash: control::Wash::of(trial.is_some_and(|t| t.wash), &standing),
            back: back.map(|secs| secs.min(u16::MAX as u32) as u16),
        };
        // Why not, in a player's words; or, for a pass, what the ledger said.
        let detail = match practised {
            Some(who) if who == human => {
                words::w(words::W::SaidPracticeProvesNothingText).to_string()
            }
            Some(_) => words::w(words::W::SaidPracticeHelpedText).to_string(),
            None => match verdict {
                Ok(()) => standing.to_string(),
                Err(Failure::OwnShare { .. }) => {
                    let own = gm_words::part::Own {
                        part: result.own_part,
                        need: result.need,
                        acts: result.acts.did(),
                        asked: result.acts.need(),
                    };
                    gm_words::part::not_passed(standing.there, &own, result.role, back)
                }
                Err(f) => f.to_string(),
            },
        };
        let card = Box::new((result, name, detail));
        let reported = passed && self.report_pass(human, key.clone(), secs, Some(card.clone()));
        if !reported && let Some(s) = self.sessions.get(&human) {
            tell_verdict(s, *card, self.rests(&key));
        }
    }

    /// Whether a trial's creature rests after a pass (START.md 5, the Yard).
    fn rests(&self, trial: &str) -> bool {
        self.pack
            .trials
            .iter()
            .any(|t| t.key == trial && t.rest_s > 0)
    }

    /// `DirectorEvent::Teaches`: a teacher has something to say to one who fights him (START.md
    /// 5, the Yard). A fight begun with something of the practice ground's proves nothing, and
    /// he says so at once, not after it.
    fn directed_lesson(&mut self, human: EntityId, creature: EntityId, lesson: gm_ai::Lesson) {
        use gm_ai::{Lesson as L, Missed, Turned};
        use gm_core::trial::Round;
        let practice = |run: &Run| {
            let fight = run.director.encounter_of(creature);
            fight.is_some_and(|name| run.practised.marked(name).is_some())
        };
        let told = match lesson {
            L::NotYet => control::Lesson::NotYet,
            L::Busy => control::Lesson::Busy,
            L::Rests => control::Lesson::Rests,
            L::Outside => control::Lesson::Outside,
            L::Yields => control::Lesson::Yields,
            L::BreaksOff => control::Lesson::BreaksOff,
            L::Asks { round, after } => match round {
                Round::Strike => control::Lesson::Strike {
                    practice: practice(self),
                },
                Round::Turn => control::Lesson::Turn,
                Round::Skill => control::Lesson::Skill {
                    after: match after {
                        None => control::Turned::No,
                        Some(Turned::Blocked) => control::Turned::Blocked,
                        Some(Turned::Parried) => control::Turned::Parried,
                        Some(Turned::Left) => control::Turned::Left,
                    },
                },
            },
            L::Missed(Missed::Early) => control::Lesson::Early,
            L::Missed(Missed::Late) => control::Lesson::Late,
            L::Missed(Missed::Striking) => control::Lesson::Striking,
            L::Missed(Missed::Aside) => control::Lesson::Aside,
        };
        if let Some(s) = self.sessions.get(&human) {
            s.send_control(FromZone::Teaches {
                by: creature,
                lesson: told,
            });
        }
    }

    /// `DirectorEvent::Owes`: the fight is won and its stage waits for the wash. The live
    /// part stands on (`tell_parts`: `over`) and one line says what is left; the verdict
    /// comes with the wash.
    fn directed_owes(&mut self, human: EntityId, encounter: &str, trial: &str) {
        info!(human, encounter, trial, "won; the wash is owed");
        let stage = self.pack.stages.iter().find(|s| s.trial == trial);
        let left = stage.and_then(|s| gm_words::find("stage", &s.key, "do_2"));
        if let (Some(s), Some(left)) = (self.sessions.get(&human), left) {
            zone_line(s, left);
        }
    }

    /// A character passed `trial`: the hub is told, again and again until it answers
    /// (`HubLink::trial`), and its answer comes back as `ClientEvent::TrialAnswered`.
    /// False: no hub, or the body is no character of one.
    pub(super) fn report_pass(
        &mut self,
        id: EntityId,
        trial: String,
        secs: u32,
        card: Option<Box<(control::TrialResult, String, String)>>,
    ) -> bool {
        let (Some(link), Some(slot)) = (self.cfg.hub.clone(), self.hub_slots.get(&id)) else {
            return false;
        };
        let character = slot.character;
        self.passing(character, &trial, true);
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            let result = link.trial(character, trial.clone(), secs).await;
            let answered = ClientEvent::TrialAnswered {
                character,
                trial,
                card,
                result,
            };
            let _ = tx.send(answered).await;
        });
        true
    }

    /// `ClientEvent::TrialAnswered`: the hub has the pass, or could not be given it.
    /// With it on the books the candidate is told its verdict (`first` and the reward
    /// are the hub's), and then the reading that came with the answer is taken: the
    /// journey, the kit and what the pass opened follow the verdict, never precede it.
    pub(super) fn on_trial_answered(
        &mut self,
        character: CharacterId,
        trial: String,
        card: Option<Box<(control::TrialResult, String, String)>>,
        result: Result<gm_hub_proto::protocol::TrialPass, String>,
    ) {
        self.passing(character, &trial, false);
        // The body the character has now (it may have left, or come back as another).
        let body = self.body_of(character);
        let pass = match result {
            Ok(pass) => pass,
            Err(why) => {
                warn!(character, trial = %trial, "a pass was not recorded: {why}");
                if self.is_question(&trial) {
                    self.question_answered(body, &trial, false);
                    return;
                }
                // The first blow is reported again by the next one.
                if trial == control::ARRIVAL
                    && let Some(slot) = body.and_then(|b| self.hub_slots.get_mut(&b))
                {
                    slot.arrival_reported = false;
                }
                if let (Some(card), Some(s)) = (card, body.and_then(|b| self.sessions.get(&b))) {
                    zone_line(s, words::pass_not_recorded(&card.1));
                }
                return;
            }
        };
        if let Some(first) = &pass.waits_for {
            warn!(character, trial = %trial, %first, "a pass out of its turn: the hub did not write it");
            if let Some(body) = body {
                self.out_of_turn(body, first, card);
                self.read_with_pass(body, character, &pass.gear);
            }
            return;
        }
        info!(character, trial = %trial, first = pass.first, paid = ?pass.paid, "trial recorded");
        if self.is_question(&trial) {
            self.question_answered(body, &trial, true);
            return;
        }
        let Some(body) = body else {
            return;
        };
        if let (Some(mut card), Some(s)) = (card, self.sessions.get(&body)) {
            card.0.first = pass.first;
            card.0.reward = pass.paid;
            // A stage's coin is an account's, once (ECONOMY.md 9.2): a pass that is paid
            // none for that says whose it was, in the verdict's sentence: the client puts
            // it where the pay would stand (`cards/pay.rs`).
            if let Some(who) = pass.coin_went_to.as_deref().filter(|_| pass.first) {
                card.2 = words::said(words::W::SaidStageCoinHadText, &[("who", who.into())]);
            }
            tell_verdict(s, *card, self.rests(&trial));
        }
        self.read_with_pass(body, character, &pass.gear);
    }

    /// The reading that came with the hub's answer to a pass, when it is newer than what
    /// the body has.
    fn read_with_pass(
        &mut self,
        body: EntityId,
        character: CharacterId,
        reading: &Option<GearReading>,
    ) {
        if let Some(reading) = reading
            && self
                .hub_slots
                .get(&body)
                .is_some_and(|slot| reading.seq > slot.gear_seq)
        {
            self.take_reading(body, character, reading);
        }
    }

    /// What a body is called: a player's name, a companion's.
    fn name_of(&self, id: EntityId) -> String {
        if let Some(s) = self.sessions.get(&id) {
            return s.name.clone();
        }
        self.director
            .commander_of(id)
            .and_then(|owner| self.director.squad(owner).iter().find(|m| m.id == id))
            .map_or_else(String::new, |m| m.name.clone())
    }
}

/// A verdict told to its candidate: the facts, then the sentence of before them; and after
/// a pass, when the sparring partner he beat (`rests`: `TrialDef::rest_s`) is up again.
pub(super) fn tell_verdict(
    s: &Session,
    (result, name, detail): (control::TrialResult, String, String),
    rests: bool,
) {
    let (key, passed, secs) = (result.key.clone(), result.passed, result.secs);
    let up_in = result.back.filter(|_| rests && passed);
    s.send_control(FromZone::TrialResult(result));
    s.send_control(FromZone::Trial {
        key,
        name,
        passed,
        detail,
        secs,
    });
    if let Some(up_in) = up_in {
        let secs = gm_words::num::secs(u32::from(up_in) * 1000);
        let facts = [("secs", secs.as_str().into())];
        zone_line(s, words::said(words::W::SaidMasterRestsText, &facts));
    }
}

/// What a trial said of its candidate (`DirectorEvent::Trial`).
pub(super) struct Judged {
    /// Who practised in this fight, the candidate or another: no pass, whatever the
    /// ledger says.
    pub practised: Option<EntityId>,
    pub key: String,
    pub name: String,
    pub verdict: Result<(), gm_core::trial::Failure>,
    pub standing: gm_core::trial::Standing,
    pub side: Vec<gm_core::encounter::OfSide>,
    pub secs: u32,
    /// The encounter, by its post's own name (`yard#2`).
    pub encounter: String,
}

/// What a body's kit makes it (`gm_ai::Role`), as `SquadEntry::role` says it; a tank that has
/// no guard to take a blow on (a Veteran with a crossbow) is one of its own.
fn role_of(zone: &Zone, body: EntityId) -> u8 {
    let Some(p) = zone.player(body) else {
        return gm_ai::Role::Dps as u8;
    };
    match gm_ai::Role::of(&p.sheet) {
        gm_ai::Role::Tank if p.sheet.kit.guard.is_none() => gm_words::part::UNGUARDED,
        role => role as u8,
    }
}
