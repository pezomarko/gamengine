//! Bodies that come and go: a join, a leave, a claim by another zone, the hub's kicks.

use gm_core::trace::CollisionWorld as _;

use super::*;

/// A client's `Join` as the network delivered it (`ClientEvent::Join`).
pub(super) struct Arrival {
    pub name: String,
    pub build: Option<BuildChoice>,
    pub team: u8,
    pub hub: Option<HubJoin>,
    pub conn: Link,
    pub control: mpsc::Sender<FromZone>,
    pub reply: oneshot::Sender<Result<JoinInfo, String>>,
}

impl Run {
    /// `ClientEvent::Join`: room made for the body, the body placed, the hub's reading
    /// adopted, the session admitted and announced, its squad raised, the joiner told what
    /// is here.
    pub(super) fn on_join(&mut self, a: Arrival) {
        let Arrival {
            name,
            build,
            team,
            hub,
            conn,
            control,
            reply,
        } = a;
        let placed = match self.make_room(hub.as_ref(), &name) {
            Ok(()) => self.place_arrival(build.as_ref(), team, hub.as_ref()),
            Err(why) => Err(why),
        };
        let (id, build, team) = match placed {
            Ok(p) => p,
            Err(why) => {
                let _ = reply.send(Err(why));
                return;
            }
        };
        // Its player sees the world only once the client has it (seconds in a browser on
        // land): until its first frame the body is not hurt, not seen and passed through
        // (docs/WORLD.md 16, "Not yet in"); `session::FIRST_INPUT_SECS` bounds the wait.
        self.zone.set_waits(id, true);
        self.revoked.retain(|(_, at)| at.elapsed() < REVOKED_MEMORY);
        let model = hub
            .as_ref()
            .and_then(|h| h.model)
            .filter(|m| !self.revoked.iter().any(|(id, _)| *id == m.id));
        let hired = hub.as_ref().map(|h| h.squad.clone()).unwrap_or_default();
        let hub_gm = hub.as_ref().is_some_and(|h| h.gm);
        if let Some(h) = hub {
            self.adopt_reading(id, h, &name);
        }
        let worn = self
            .zone
            .player(id)
            .map(|p| p.worn.clone())
            .unwrap_or_default();
        let _ = reply.send(Ok(JoinInfo {
            entity: id,
            server_tick: self.zone.tick,
            build,
            team,
            worn,
            pack: self.pack.clone(),
            pace: self.tuning.pace,
        }));
        let session = Session::new(id, name, conn, control);
        self.admit(session, team, model, hub_gm);
        self.raise_squad(id, hired);
        self.welcome(id);
        self.raid_joined(id);
        self.report.joins += 1;
    }

    /// Room for a character's new body: its old body here goes (a reconnect the hub
    /// allowed), unless a fight holds it or the fight it left is not over; the zone is not
    /// full; and a dungeon is the one he belongs in (`raid.rs`).
    fn make_room(&mut self, hub: Option<&HubJoin>, name: &str) -> Result<(), String> {
        // The same character again: drop the old body first, so that it does not count
        // against the room it frees. Not while that body is in a fight (PARTY.md 2): a
        // new body would be alive where it is dead and held, so the fight goes on with
        // the body it has (its own connection, or nobody's until it is kicked), and the
        // newcomer is turned away.
        if let Some(h) = hub
            && let Some(old) = self.body_of(h.character)
        {
            if self.director.engaged(old) {
                return Err(w(W::SaidEnterFightNotOverText).into());
            }
            self.drop_rejoined(old, h.character);
        }
        // Nobody who left a fight comes back into it (PARTY.md 2): a new body would be
        // alive where the old one was dead and held.
        self.left_fights
            .retain(|_, old| self.director.in_encounter(*old));
        if let Some(h) = hub
            && self.left_fights.contains_key(&h.character)
        {
            return Err(w(W::SaidEnterFightNotOverText).into());
        }
        if self.sessions.len() >= self.cfg.max_players {
            return Err(w(W::SaidPlaceFullText).into());
        }
        self.raid_door(hub, name)
    }

    /// The old body of a character that joins again: what it wore is kept for the new
    /// one (the claim's reading may be the older of the two), and it leaves.
    pub(super) fn drop_rejoined(&mut self, old: EntityId, character: CharacterId) {
        if let (Some(slot), Some(p)) = (self.hub_slots.get(&old), self.zone.player(old)) {
            let reading = GearReading {
                seq: slot.gear_seq,
                gear: slot.hub_gear(p.gear),
                templates: slot.worn.clone(),
                stacks: slot.stacks.clone(),
                bar: slot.bar.clone(),
                essence: slot.essence.clone(),
                locked: slot.locked,
                journey: slot.journey.clone(),
                build_seq: slot.build_seq,
            };
            self.gear_kept.insert(character, (reading, Instant::now()));
            // And its build, with its number: the new body's claim may have been read
            // before the hub wrote a change this body has already been given.
            let build = p
                .pending_build
                .clone()
                .unwrap_or_else(|| p.sheet.build.clone());
            self.keep_build(character, slot.build_seq, build);
        }
        // (Its party's reading is kept the same way, by `parties`.)
        let leaver = self.raid_leaver(old);
        self.parties.left(character, Instant::now());
        self.human_gone(old, None);
        self.raid_lost(leaver);
        self.zone.remove_player(old);
        if let Some(s) = self.sessions.remove(&old) {
            s.kick(w(W::SaidKickedTakenText), 4);
        }
        self.forget_body(old);
        // (The old session's own leave finds nothing left to announce.)
        for s in self.sessions.values() {
            s.send_control(FromZone::PlayerLeft(old));
        }
        depart(
            &mut self.recorder,
            self.cfg.hub.as_ref(),
            &mut self.recent_left,
            old,
            Some(character),
        );
    }

    /// The zone's own books of a body that is gone: its hub slot, its looks, what it
    /// waited for.
    pub(super) fn forget_body(&mut self, id: EntityId) {
        self.hub_slots.remove(&id);
        self.hands_seen.remove(&id);
        self.sheaths.remove(&id);
        self.armed.remove(&id);
        self.party_waits.remove(&id);
        self.fell_at.remove(&id);
        self.fell_rest.remove(&id);
        self.trade_asks
            .retain(|asker, (asked, _)| *asker != id && *asked != id);
    }

    /// Peace for the unbound (W6's D4, WORLD.md 16): on land, in a wild zone, a character that
    /// has not performed the Rite neither hurts nor is hurt by another player's body (gm-core's
    /// `Player::peaceful`; a creature's blows land as always). In a wild zone that is a map
    /// only when it was started with `--peace-for-unbound` (the Dungeon on the land's journey
    /// stack); in a zone of teams nothing is set.
    pub(super) fn keep_the_peace(&mut self, body: EntityId, bound: bool) {
        if self.keeps_the_peace() {
            self.zone.set_peaceful(body, !bound);
        }
    }

    /// Whether this zone keeps peace for the unbound ([`Run::keep_the_peace`]).
    pub(super) fn keeps_the_peace(&self) -> bool {
        self.cfg.wild && (self.world.land().is_some() || self.cfg.peace_for_unbound)
    }

    /// On land, the spawns of the door a body coming from the zone `from` stands at (W6's E4,
    /// WORLD.md 16): those keyed `from:<zone>` (the valley's `from:dungeon`), or, for a zone
    /// that is a copy (`dungeon-soldier` of a gate), `from:<its id to the first '-'>`; in the
    /// places' order. None on a map, or for a zone with no door here.
    pub(super) fn door_spawns(&self, from: &str) -> Vec<gm_core::sim::Spawn> {
        use gm_core::sim::Spawn;
        let Some(land) = self.world.land() else {
            return Vec::new();
        };
        let keyed = |key: &str| -> Vec<Spawn> {
            land.places()
                .iter()
                .filter(|e| e.classname() == "gm_spawn")
                .filter(|e| e.get("rest").map(str::trim) == Some(key))
                .filter_map(|e| {
                    Some(Spawn {
                        origin: e.origin()?,
                        yaw: e.f32("angle").unwrap_or(0.0),
                        team: e.f32("team").unwrap_or(0.0) as u8,
                    })
                })
                .collect()
        };
        let own = keyed(&format!("from:{from}"));
        match from.split_once('-') {
            Some((stem, _)) if own.is_empty() => keyed(&format!("from:{stem}")),
            _ => own,
        }
    }

    /// The build resolved, the team, and the body placed: at its saved position when that
    /// is still a place to stand (the map may have been rebuilt since), else at a spawn.
    pub(super) fn place_arrival(
        &mut self,
        build: Option<&BuildChoice>,
        team: u8,
        hub: Option<&HubJoin>,
    ) -> Result<(EntityId, Build, u8), String> {
        let build = resolve_build(&self.cfg, &self.zone, build)?;
        let team = if self.cfg.wild {
            1
        } else if team == 0 || team > 2 {
            self.zone.smallest_team()
        } else {
            team
        };
        let on_land = self.world.land().is_some();
        let saved = hub
            .and_then(|h| h.origin)
            .filter(|(origin, _)| !self.cfg.arrive_at_entry && origin.is_finite());
        // A map resumes a saved place when it is open space, whoever stands there, as before.
        let resume = saved.filter(|(origin, _)| {
            let walled = fixtures::walled(&self.world, &self.fixed);
            !on_land && walled.point_contents(Hull::Player, *origin) == Contents::Empty
        });
        // On land (WORLD.md 5): where it stood when a body can stand there now, beside it
        // when only a body is in the way, else the rest place nearest to it; not where a
        // newcomer or a stranger arrives.
        let returned = saved.filter(|_| on_land).and_then(|s| self.land_return(s));
        let rest = returned.map(|(at, _)| at);
        // A character that has passed nothing yet and has no place of its own here
        // arrives where the journey begins (START.md 4: a `gm_spawn` keyed `first`), beside
        // whoever stands there already. Any passed trial ends that: until the first blow
        // is reported as the trial `arrival` (not built yet), "has not passed `arrival`"
        // was every character made since migration 0022, for ever, and each return to
        // the town from another zone landed it at the Yard's gateway again.
        let first = hub
            .filter(|h| resume.is_none() && rest.is_none() && h.gear.journey.passed.is_empty())
            .and_then(|_| {
                let spawns = &self.world.first_spawns;
                let n = self.report.joins as usize % spawns.len().max(1);
                let s = spawns.get(n)?;
                let walled = fixtures::walled(&self.world, &self.fixed);
                // On land spread over the first spawns and the ground round them (review
                // RW2, F3); on a map round the one spawn, as before.
                if on_land
                    && let Some(spot) = crate::world::free_spot(&self.zone, &walled, spawns, n)
                {
                    return Some(spot);
                }
                let at = self.zone.spot_near(&walled, s.origin, Hull::Player);
                Some((at, s.yaw))
            });
        // On land, one that comes from a zone behind a door stands at that door (W6's E4: the
        // spawns keyed `from:<zone>`), spread over them as arrivals are (WORLD.md 16).
        let door = hub
            .filter(|_| on_land && resume.is_none() && rest.is_none() && first.is_none())
            .and_then(|h| h.from.as_deref())
            .and_then(|from| {
                let spawns = self.door_spawns(from);
                let n = self.report.joins as usize % spawns.len().max(1);
                let s = *spawns.get(n)?;
                let walled = fixtures::walled(&self.world, &self.fixed);
                Some(
                    crate::world::free_spot(&self.zone, &walled, &spawns, n)
                        .unwrap_or((s.origin, s.yaw)),
                )
            });
        // On land, a character with no place of its own here that comes from no door arrives
        // where newcomers arrive when the zone was told of no other place (WORLD.md 16): at
        // the land's `first` spawns, the valley's Gateway, and not round the land's first
        // spawn (the first build's is the pair's, Quarry Hills' West Pass).
        let gateway = hub
            .filter(|_| on_land && self.cfg.arrive_at.is_empty())
            .filter(|_| resume.is_none() && rest.is_none() && first.is_none() && door.is_none())
            .and_then(|_| {
                let spawns = &self.world.first_spawns;
                let n = self.report.joins as usize % spawns.len().max(1);
                let s = *spawns.get(n)?;
                let walled = fixtures::walled(&self.world, &self.fixed);
                Some(
                    crate::world::free_spot(&self.zone, &walled, spawns, n)
                        .unwrap_or((s.origin, s.yaw)),
                )
            });
        // On land, the place the zone was told to put arrivals at, or its first spawn
        // (WORLD.md 5); on a map nothing, and a free spawn of the team below.
        let land = || {
            let n = self.report.joins as usize;
            self.world.land_arrival_spot(
                &self.zone,
                &fixtures::walled(&self.world, &self.fixed),
                &self.cfg.arrive_at,
                n,
            )
        };
        // (Keys for the log: where it left, the rest place nearest to that, a first spawn, a
        // spawn of the land's.)
        let how = match (resume, returned, first, door, gateway) {
            (Some(_), ..) => "left",
            (None, Some((_, how)), ..) => how,
            (None, None, Some(_), ..) => "first",
            (None, None, None, Some(_), _) => "door",
            (None, None, None, None, Some(_)) => "no place",
            _ => "spawn",
        };
        let id = match resume.or(rest).or(first).or(door).or(gateway).or_else(land) {
            Some((origin, yaw)) => {
                build.validate(&self.zone.content).map_err(|e| unfit(&e))?;
                if on_land {
                    let left =
                        saved.map(|(o, y)| format!("{:.1},{:.1},{:.1},yaw={y:.1}", o.x, o.y, o.z));
                    let from = hub.and_then(|h| h.from.as_deref());
                    info!(
                        at = format_args!("{:.1},{:.1},{:.1}", origin.x, origin.y, origin.z),
                        yaw = format_args!("{yaw:.1}"),
                        left = left.as_deref().unwrap_or("-"),
                        from = from.unwrap_or("-"),
                        how,
                        "an arrival on land"
                    );
                }
                self.zone.add_player_at(build.clone(), team, origin, yaw)
            }
            None => self
                .zone
                .add_player(
                    &fixtures::walled(&self.world, &self.fixed),
                    build.clone(),
                    team,
                )
                .map_err(|e| unfit(&e))?,
        };
        Ok((id, build, team))
    }

    /// What it wears (ITEMS.md 3.3): the hub's reading at the claim, or a later one this
    /// zone already has for the character (the answer to a change its last body asked
    /// for); from here on it changes only through this zone. Its party (PARTY.md 4): the
    /// claim's reading, or a newer one the zone was told of before the body was here; the
    /// number its body carries follows before this tick is simulated, unless its party is
    /// in a fight here. The slot keeps the hub's books from here on.
    fn adopt_reading(&mut self, id: EntityId, h: HubJoin, name: &str) {
        let mut reading = h.gear.clone();
        if let Some((kept, _)) = self.gear_kept.remove(&h.character)
            && kept.seq > reading.seq
        {
            reading = kept;
        }
        self.zone.set_gear(id, reading.gear);
        self.parties.joined(h.character, h.party);
        let templates = reading.templates.clone();
        self.hub_slots.insert(
            id,
            HubSlot {
                gear_seq: reading.seq,
                worn: reading.templates.clone(),
                stacks: reading.stacks.clone(),
                bar: reading.bar.clone(),
                essence: reading.essence.clone(),
                locked: reading.locked,
                journey: reading.journey.clone(),
                arrival_reported: false,
                rite_card: None,
                rounds: Vec::new(),
                practice: None,
                build_seq: h.build_seq,
                character: h.character,
                joined: Instant::now(),
                play_seconds_before: h.play_seconds,
                // Staggered so a zone full of players never saves at once.
                last_save: Instant::now()
                    - Duration::from_secs((id % SAVE_EVERY.as_secs() as u32) as u64),
                ghost_since: None,
                claimed_elsewhere: false,
                // A trader is drawn as a trader (the zone's `keeper_looks`): the hub's
                // character of that name, at its stall and away from it.
                look: self
                    .cfg
                    .keeper_looks
                    .iter()
                    .find(|(who, _)| who == name)
                    .map_or(Look::NONE, |(_, key)| self.cfg.looks.prop_index(key)),
            },
        );
        // The kit its worn things bring (GEAR.md 2), before the client is greeted with it.
        self.refit(id, &templates);
        // Then the stacks: a gun's reserve is the stack of the gun it holds.
        self.zone.set_stacks(id, &stacks_of(&reading), &reading.bar);
        // The rooms its journey has not opened are shut to it from its first step.
        self.keep_order(id);
        // On land, peace with the other players until the Rite (WORLD.md 16).
        self.keep_the_peace(id, reading.journey.bound);
        // Its build, when the claim's is not the hub's any more (MATRIX.md 25.2): one
        // this zone was given for the character while it had no body here, or the one
        // the reading's number says the hub has by now.
        self.catch_up_build(id, h.character, reading.build_seq);
    }

    /// The session admitted: a game master's word (GM.md 1, the hub's or the zone's own
    /// list), the model it wears, and everybody told of the new body.
    fn admit(&mut self, mut session: Session, team: u8, model: Option<ModelRef>, hub_gm: bool) {
        let id = session.id;
        session.last_input_at = self.scheduler.tick();
        session.gm = hub_gm || self.cfg.gm_names.contains(&session.name);
        if session.gm {
            info!(entity = id, name = %session.name, "game master");
            session.send_control(FromZone::Gm(GmNews::Granted));
            if !self.tuning.is_default() {
                session.send_control(FromZone::Gm(GmNews::Tuning(self.tuning.clone())));
            }
        }
        session.model = model;
        session.announced = self.zone.player(id).and_then(|p| session.wears(p.frame()));
        let look = look_of(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            &self.hub_slots,
            &self.sheaths,
            id,
        );
        let body = self.zone.player(id).and_then(|p| p.body());
        for s in self.sessions.values() {
            s.send_control(FromZone::PlayerInfo {
                id,
                name: session.name.clone(),
                team,
                model: session.announced,
                kind: BodyKind::Human,
                look,
                body,
            });
        }
        self.sessions.insert(id, session);
        // The states of the map's doors and chests (START.md 5, "Doors"), before the body's
        // first step: its prediction walks against the same walls as the zone's mover.
        self.tell_fixtures(id);
        self.owes_again(id);
    }

    /// The squad (COMPANIONS.md 3.2): hired avatars first, then the zone's recruits for
    /// the slots left.
    fn raise_squad(&mut self, id: EntityId, hired: Vec<gm_hub_proto::protocol::HiredAvatar>) {
        if !self.cfg.squads {
            return;
        }
        for h in hired {
            let spec = CompanionSpec {
                name: h.name.clone(),
                build: h.build.clone(),
                recruit: false,
                hire: Some(h.hire),
            };
            if let Some(c) = self.director.add_companion(
                &mut self.zone,
                &fixtures::walled(&self.world, &self.fixed),
                id,
                spec,
            ) {
                self.hire_expiry.insert(c, h.expires_at);
                if let Some(m) = h.model.filter(|m| {
                    m.frame == crate::session::frame_index(h.build.frame)
                        && !self.revoked.iter().any(|(r, _)| *r == m.id)
                }) {
                    self.companion_models.insert(c, m);
                }
            }
        }
        for preset in &self.cfg.recruits {
            let Some(build) = self.zone.content.build(preset).cloned() else {
                continue;
            };
            let spec = CompanionSpec {
                name: recruit_name(preset),
                build,
                recruit: true,
                hire: None,
            };
            self.director.add_companion(
                &mut self.zone,
                &fixtures::walled(&self.world, &self.fixed),
                id,
                spec,
            );
        }
    }

    /// The joiner learns everyone, itself included, in one message (a town of hundreds
    /// must not overflow its control queue); then its party, whoever invited it while it
    /// was on its way, and the market.
    fn welcome(&mut self, id: EntityId) {
        let mut roster: Vec<PlayerEntry> = self
            .sessions
            .values()
            .map(|s| PlayerEntry {
                id: s.id,
                name: s.name.clone(),
                team: self.zone.player(s.id).map_or(0, |p| p.team()),
                model: s.announced,
                kind: BodyKind::Human,
                look: look_of(
                    &self.cfg.looks,
                    &self.pack,
                    &self.zone,
                    &self.hub_slots,
                    &self.sheaths,
                    s.id,
                ),
                body: self.zone.player(s.id).and_then(|p| p.body()),
            })
            .collect();
        roster.extend(
            self.director
                .driven()
                .into_iter()
                .map(|(body, name, kind)| PlayerEntry {
                    id: body,
                    name,
                    team: self.zone.player(body).map_or(0, |p| p.team()),
                    model: self.companion_models.get(&body).map(|m| m.id),
                    kind: wire_kind(kind),
                    look: self.driven_look(body, kind),
                    body: self.zone.player(body).and_then(|p| p.body()),
                }),
        );
        self.sessions[&id].send_control(FromZone::Roster(roster));
        if let Some(slot) = self.hub_slots.get(&id) {
            // Where it stands on its journey (START.md 5), as the hub read it at the claim.
            self.sessions[&id].send_control(FromZone::Journey(slot.journey.clone()));
            self.director.set_passed(id, &slot.journey.passed);
            if self.parties.of(slot.character).is_some() {
                let names = self.parties.names(slot.character);
                self.sessions[&id].send_control(FromZone::Party(names));
            }
            let character = slot.character;
            self.invites_kept.retain(|(to, from, at)| {
                let waits = at.elapsed() < INVITE_KEPT;
                if waits && *to == character {
                    self.sessions[&id].send_control(FromZone::Invited { from: from.clone() });
                }
                waits && *to != character
            });
        }
        if !self.stalls.is_empty() {
            self.sessions[&id].send_control(FromZone::Stalls(
                self.stalls
                    .values()
                    .filter_map(|s| {
                        stall_entry(
                            &self.cfg.looks,
                            &self.cfg.keeper_looks,
                            &self.world,
                            s,
                            &self.revoked,
                        )
                    })
                    .collect(),
            ));
        }
    }

    /// `ClientEvent::HubClaimed`.
    pub(super) fn on_hub_claimed(&mut self, character: CharacterId) {
        if let Some(id) = self.body_of(character) {
            if let Some(slot) = self.hub_slots.get_mut(&id) {
                slot.claimed_elsewhere = true;
            }
            if self.director.engaged(id) {
                self.left_fights.insert(character, id);
            }
            self.human_gone(id, None);
            self.zone.remove_player(id);
            if let Some(s) = self.sessions.remove(&id) {
                s.kick(w(W::SaidKickedElsewhereText), 0);
            }
            self.hub_slots.remove(&id);
            self.hands_seen.remove(&id);
            self.sheaths.remove(&id);
            self.armed.remove(&id);
            self.parties.left(character, Instant::now());
            self.party_waits.remove(&id);
            self.fell_at.remove(&id);
            self.fell_rest.remove(&id);
            self.trade_asks
                .retain(|asker, (asked, _)| *asker != id && *asked != id);
            depart(
                &mut self.recorder,
                self.cfg.hub.as_ref(),
                &mut self.recent_left,
                id,
                Some(character),
            );
            // The body leaves here: said once, counted once (the `Leave` that
            // follows the closed connection finds nothing left to announce).
            for s in self.sessions.values() {
                s.send_control(FromZone::PlayerLeft(id));
            }
            self.report.leaves += 1;
        }
    }

    /// `ClientEvent::HubKick`.
    pub(super) fn on_hub_kick(&mut self, character: CharacterId, reason: String) {
        let here = self
            .hub_slots
            .iter()
            .find(|(_, s)| s.character == character)
            .and_then(|(id, _)| self.sessions.get(id));
        match here {
            Some(s) => s.kick(&reason, 3),
            // The hub has the character here and the zone has no body for
            // it. If it has just left, the save it left with is on its way
            // and says so itself (a logout races its own leaving save, and
            // that save must not find the character gone). Otherwise the hub
            // is told, or the character would stay "here" until this zone
            // restarts. (A client of its that is still on the way in gets a
            // body all the same; the hub refuses its first save, and that
            // ends it: `SaveRefused`.)
            None if self.leaving_saves.contains(&character) => {}
            None => {
                if let Some(link) = self.cfg.hub.clone() {
                    tokio::spawn(async move { link.release(character).await });
                }
            }
        }
    }

    /// `ClientEvent::LeftSaved`.
    pub(super) fn on_left_saved(&mut self, character: CharacterId) {
        self.leaving_saves.remove(&character);
    }

    /// `ClientEvent::SaveRefused`.
    pub(super) fn on_save_refused(&mut self, character: CharacterId) {
        // The hub does not have this character here (it was logged out or
        // banned while its client was on the way in, or the hub lost track):
        // what the hub does not know of does not play on. Not a traveller on
        // its way out, whose character is the other zone's by now.
        let here = self
            .hub_slots
            .iter()
            .find(|(_, s)| {
                s.character == character && s.ghost_since.is_none() && !s.claimed_elsewhere
            })
            .and_then(|(id, _)| self.sessions.get(id));
        if let Some(s) = here {
            warn!(
                character,
                "the hub does not have this character here: it leaves"
            );
            s.kick(w(W::SaidKickedElsewhereText), 3);
        }
    }

    /// `ClientEvent::HubModelRevoked`.
    pub(super) fn on_hub_model_revoked(&mut self, model: ModelId) {
        self.revoked.retain(|(_, at)| at.elapsed() < REVOKED_MEMORY);
        self.revoked.push((model, Instant::now()));
        for s in self.sessions.values_mut() {
            if s.model.is_some_and(|m| m.id == model) {
                s.model = None;
                s.announced = None;
            }
        }
        for stall in self.stalls.values_mut() {
            if stall.model.is_some_and(|m| m.id == model) {
                stall.model = None;
            }
        }
        // Everyone forgets it, whoever wore it.
        for s in self.sessions.values() {
            s.send_control(FromZone::ModelRevoked(model));
        }
    }

    /// `ClientEvent::Leave`.
    pub(super) fn on_leave(&mut self, id: EntityId) {
        let leaving_character = self.hub_slots.get(&id).map(|s| s.character);
        // A ghost's connection ends with its `Bye` on the way to another zone: the
        // body and the hub's transit stay until the claim or the timeout (HUB.md 3.3).
        if self
            .hub_slots
            .get(&id)
            .is_some_and(|s| s.ghost_since.is_some())
        {
            if let Some(s) = self.sessions.remove(&id) {
                fold_session(&mut self.report, &s);
            }
            // The body is still here: it leaves at the claim or the timeout.
            return;
        }
        // What a chest still holds for him goes to the hub before his leaving does.
        self.settle_for(id);
        let leaver = self.raid_leaver(id);
        if let (Some(link), Some(slot)) = (&self.cfg.hub, self.hub_slots.remove(&id))
            && !slot.claimed_elsewhere
            && let Some(state) = character_state(&self.zone, link, id, &slot, &self.fell_rest)
        {
            let (link, tx) = (link.clone(), self.event_tx.clone());
            let character = slot.character;
            self.leaving_saves.insert(character);
            tokio::spawn(async move {
                let _ = link.save(character, state, true).await;
                let _ = tx.send(ClientEvent::LeftSaved { character }).await;
            });
        }
        if let Some(character) = leaving_character {
            self.parties.left(character, Instant::now());
            if self.director.engaged(id) {
                self.left_fights.insert(character, id);
            }
        }
        self.party_waits.remove(&id);
        self.fell_at.remove(&id);
        self.fell_rest.remove(&id);
        self.trade_asks
            .retain(|asker, (asked, _)| *asker != id && *asked != id);
        self.fell.remove(&id);
        self.human_gone(id, leaving_character);
        self.raid_lost(leaver);
        let body = self.zone.remove_player(id);
        if body.is_some() {
            depart(
                &mut self.recorder,
                self.cfg.hub.as_ref(),
                &mut self.recent_left,
                id,
                leaving_character,
            );
        }
        if let Some(p) = &body {
            info!(
                entity = id,
                executed = p.executed_frames,
                starved = p.starved_ticks,
                dropped = p.dropped_frames,
                queued = p.queued_frames(),
                kills = p.kills,
                deaths = p.deaths,
                "player stats at leave"
            );
            self.report.executed_frames += p.executed_frames;
            self.report.starved_ticks += p.starved_ticks;
            self.report.dropped_frames += p.dropped_frames;
        }
        let session = self.sessions.remove(&id);
        if let Some(s) = &session {
            fold_session(&mut self.report, s);
            let st = s.conn.stats();
            info!(
                entity = id,
                name = %s.name,
                web = s.conn.is_web(),
                damage_dealt = s.damage_dealt,
                damage_taken = s.damage_taken,
                hits_landed = s.hits_landed,
                udp_tx_bytes = st.udp_tx.bytes,
                udp_rx_bytes = st.udp_rx.bytes,
                rtt_ms = format_args!("{:.1}", s.conn.rtt().as_secs_f64() * 1000.0),
                "session at leave"
            );
        }
        // Claimed by another zone a moment ago: that said and counted it.
        if body.is_none() && session.is_none() {
            return;
        }
        for s in self.sessions.values() {
            s.send_control(FromZone::PlayerLeft(id));
        }
        self.report.leaves += 1;
    }
}

/// A build the zone's content does not take: what broke is the log's, the player is told
/// what to do about it (WORDS.md 5.4).
fn unfit(e: &impl std::fmt::Display) -> String {
    warn!("an arriving build is not valid: {e}");
    w(W::SaidBuildOldText).to_string()
}
