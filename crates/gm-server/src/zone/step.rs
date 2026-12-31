//! The tick (PROTOCOL.md 2): its stages in order, each a method, timed into `Phases`.

use super::words::{W, w};
use super::*;

impl Run {
    /// One tick: what came in, the stages of the simulation, what goes out. `false` when
    /// `max_ticks` is reached.
    pub(super) fn tick(&mut self, deadline: Instant) -> bool {
        let started = Instant::now();
        let own = crate::tick::own_time();
        let before = self.phases.clone();
        if let Some(behind) = self.scheduler.resync_if_behind(started) {
            warn!(
                behind_ms = behind.as_millis(),
                "fell behind; resynchronising"
            );
        }
        // Network events since the last tick, and the once-a-second bookkeeping.
        let t_events = Instant::now();
        while let Ok(ev) = self.rx.try_recv() {
            self.handle_event(ev);
        }
        self.settle_parties();
        self.quiet_clients();
        self.hub_bookkeeping();
        self.step_raid();
        self.practice_bounds();
        self.expire_hires();
        self.lend_by_place();
        self.deep_water();
        self.refresh_lag();
        self.phases.events += t_events.elapsed();
        self.simulate();
        self.early_presses();
        let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
        let recorded: Vec<gm_replay::Event> = match &self.recorder {
            Some(_) => events.iter().filter_map(replay_event).collect(),
            None => Vec::new(),
        };
        self.practice_marks(&events);
        self.note_fights(&events);
        self.skills_used();
        self.direct(&events);
        self.skills_used();
        self.deeds(&events);
        self.scenes_step(&events);
        self.outcomes(events);
        self.snapshots();
        self.record(recorded);
        self.phases.ticks += 1;
        let (wall, own) = (started.elapsed(), crate::tick::own_time() - own);
        self.metrics
            .record(started.saturating_duration_since(deadline), wall, own);
        if wall > self.scheduler.period() {
            self.overran(wall, own, &before);
        }
        self.scheduler.advance();
        if self.last_report.elapsed() >= self.cfg.report_every {
            self.report_if_due();
        }
        !self
            .cfg
            .max_ticks
            .is_some_and(|n| self.scheduler.tick() >= n)
    }

    /// A tick longer than its period: which one, and where it went. A stage that takes long
    /// while `own_us` is small was waiting for the processor, not working.
    fn overran(&self, wall: Duration, own: Duration, before: &Phases) {
        let us = |now: Duration, then: Duration| (now - then).as_micros() as u64;
        warn!(
            tick = self.scheduler.tick(),
            wall_us = wall.as_micros() as u64,
            own_us = own.as_micros() as u64,
            events_us = us(self.phases.events, before.events),
            minds_us = us(self.phases.minds, before.minds),
            sim_us = us(self.phases.sim, before.sim),
            snapshot_us = us(self.phases.snapshot, before.snapshot),
            send_us = us(self.phases.send, before.send),
            record_us = us(self.phases.record, before.record),
            "a tick overran"
        );
    }

    /// The party a body fights under (PARTY.md 2), made what the hub says it is when no fight holds it.
    pub(super) fn settle_parties(&mut self) {
        for (&id, slot) in &self.hub_slots {
            let want = self.parties.number(slot.character, id);
            if self.zone.player(id).is_none_or(|p| p.party == want) {
                self.party_waits.remove(&id);
                continue;
            }
            let wait = if self.director.engaged(id) {
                Some(w(W::SaidPartyAfterFightText))
            } else if want != id && self.director.party_engaged(want) {
                Some(w(W::SaidPartyAfterTheirFightText))
            } else {
                None
            };
            match wait {
                Some(why) => {
                    if self.party_waits.insert(id)
                        && let Some(s) = self.sessions.get(&id)
                    {
                        zone_line(s, why);
                    }
                }
                None => {
                    self.director.set_party(&mut self.zone, id, want);
                    // Somebody who was told to wait is told when the wait is over.
                    if self.party_waits.remove(&id)
                        && let Some(s) = self.sessions.get(&id)
                    {
                        zone_line(
                            s,
                            if want == id {
                                w(W::SaidPartyLeftText)
                            } else {
                                w(W::SaidPartyJoinedText)
                            },
                        );
                    }
                }
            }
        }
    }

    /// Once a second: the body of a client that has gone quiet lets go of what it was doing
    /// (`QUIET_SECS`), and a client that sent no input leaves (`INPUT_IDLE_SECS`,
    /// `FIRST_INPUT_SECS`).
    pub(super) fn quiet_clients(&mut self) {
        if self.scheduler.tick().is_multiple_of(self.rate.hz() as u64) {
            let hz = self.rate.hz() as u64;
            for (id, s) in &self.sessions {
                let secs = if s.had_input {
                    crate::session::INPUT_IDLE_SECS
                } else {
                    crate::session::FIRST_INPUT_SECS
                };
                let ghost = self
                    .hub_slots
                    .get(id)
                    .is_some_and(|h| h.ghost_since.is_some());
                let idle = self.scheduler.tick().saturating_sub(s.last_input_at);
                let quiet = crate::session::QUIET_SECS;
                if !ghost && s.had_input && (quiet * hz..(quiet + 1) * hz).contains(&idle) {
                    self.zone
                        .quiet(*id, &fixtures::walled(&self.world, &self.fixed));
                }
                if !ghost && (secs * hz..(secs + 1) * hz).contains(&idle) {
                    info!(entity = *id, name = %s.name, "kicked: no input");
                    s.kick(w(W::SaidKickedIdleText), 5);
                }
            }
            self.keep_inside();
        }
    }

    /// Once a second under a hub: the periodic saves (staggered) and the ghosts that timed out.
    pub(super) fn hub_bookkeeping(&mut self) {
        let mut back: Vec<EntityId> = Vec::new();
        if let Some(link) = &self.cfg.hub
            && self.scheduler.tick().is_multiple_of(self.rate.hz() as u64)
        {
            let now = Instant::now();
            let mut expired_ghosts: Vec<EntityId> = Vec::new();
            for (&id, slot) in self.hub_slots.iter_mut() {
                if let Some(since) = slot.ghost_since
                    && now.duration_since(since) >= GHOST_TIMEOUT
                {
                    slot.ghost_since = None;
                    match self.sessions.get(&id) {
                        Some(s) => {
                            // The other zone never claimed: the player plays on here. The
                            // hub still has the character on its way, and learns that it
                            // is here again from a save: at once (the block below), not in
                            // up to half a minute.
                            slot.last_save = now - SAVE_EVERY;
                            self.zone.set_ghost(id, false);
                            back.push(id);
                            s.send_control(FromZone::TravelRefused(
                                w(W::SaidTravelNotTakenText).into(),
                            ));
                        }
                        // The client is gone too: the body leaves and the character goes
                        // offline (the hub accepts the origin's leaving save of a transit).
                        None => expired_ghosts.push(id),
                    }
                }
                if slot.ghost_since.is_none()
                    && now.duration_since(slot.last_save) >= SAVE_EVERY
                    && let Some(state) =
                        character_state(&self.zone, link, id, slot, &self.fell_rest, &self.wading)
                {
                    slot.last_save = now;
                    let link = link.clone();
                    let character = slot.character;
                    let tx = self.event_tx.clone();
                    tokio::spawn(async move {
                        let said = match link.save(character, state, false).await {
                            // What the hub holds of its party, by number: the zone looks
                            // whether it is behind (PARTY.md 3.2).
                            Ok(seq) => ClientEvent::PartySeq { character, seq },
                            Err(()) => ClientEvent::SaveRefused { character },
                        };
                        let _ = tx.send(said).await;
                    });
                }
            }
            for id in expired_ghosts {
                let slot = self.hub_slots.remove(&id);
                if let Some(slot) = &slot {
                    self.parties.left(slot.character, Instant::now());
                    if self.director.engaged(id) {
                        self.left_fights.insert(slot.character, id);
                    }
                }
                self.party_waits.remove(&id);
                self.trade_asks
                    .retain(|asker, (asked, _)| *asker != id && *asked != id);
                depart(
                    &mut self.recorder,
                    Some(link),
                    &mut self.recent_left,
                    id,
                    slot.as_ref().map(|s| s.character),
                );
                if let Some(slot) = slot
                    && let Some(state) =
                        character_state(&self.zone, link, id, &slot, &self.fell_rest, &self.wading)
                {
                    let (link, tx) = (link.clone(), self.event_tx.clone());
                    let character = slot.character;
                    self.leaving_saves.insert(character);
                    tokio::spawn(async move {
                        let _ = link.save(character, state, true).await;
                        let _ = tx.send(ClientEvent::LeftSaved { character }).await;
                    });
                }
                // (What he owed of a wash was kept when he became a ghost: `Run::human_gone`.)
                let _ = self.director.human_left(&mut self.zone, id);
                self.zone.remove_player(id);
                for s in self.sessions.values() {
                    s.send_control(FromZone::PlayerLeft(id));
                }
                self.report.leaves += 1;
            }
        }
        // A build the hub took while a body was on its way and came back (MATRIX.md 25).
        for id in back {
            self.raid_stays(id);
            self.wear_waiting(id);
        }
    }

    /// Hires that ran out or ended early: the companion leaves once out of its encounter (COMPANIONS.md 3.3).
    pub(super) fn expire_hires(&mut self) {
        if self.scheduler.tick().is_multiple_of(self.rate.hz() as u64)
            && !self.hire_expiry.is_empty()
        {
            let now = now_secs();
            let due: Vec<EntityId> = self
                .hire_expiry
                .iter()
                .filter(|(id, at)| **at <= now && !self.director.in_encounter(**id))
                .map(|(id, _)| *id)
                .collect();
            for id in due {
                self.hire_expiry.remove(&id);
                self.director.remove_companion(&mut self.zone, id);
            }
        }
    }

    /// Latency-bounded lag compensation (PROTOCOL.md 4), refreshed once a second.
    pub(super) fn refresh_lag(&mut self) {
        if self.scheduler.tick().is_multiple_of(self.rate.hz() as u64) {
            for s in self.sessions.values() {
                let half_rtt = s.conn.rtt() / 2;
                let ticks = half_rtt.as_secs_f64() / self.rate.period().as_secs_f64();
                self.zone.set_half_rtt_ticks(s.id, ticks.ceil() as u32);
            }
        }
    }

    /// Who stands on friendly ground (SKILLS.md 2.2), told to the simulation once a second:
    /// everybody in a zone that is a town, else whoever is at a place the map marks so.
    pub(super) fn friendly_ground(&mut self) {
        if !self.scheduler.tick().is_multiple_of(self.rate.hz() as u64) {
            return;
        }
        for s in self.sessions.values() {
            let Some(at) = self.zone.player(s.id).map(|p| p.mover.mv.origin) else {
                continue;
            };
            let friendly = self.cfg.friendly || self.world.friendly_at(at);
            self.zone.set_friendly(s.id, friendly);
        }
    }

    /// The minds' pre-step, the simulation step, and the looks that follow it: the gun hand (MODES.md 3.7) and the sheath (LOOK.md 6.7).
    pub(super) fn simulate(&mut self) {
        self.friendly_ground();
        let t_minds = Instant::now();
        if self.world.land().is_some() && self.director.renewal_due(&self.zone) {
            // On land the tiles a renewal builds are flooded as the posts' were at the start,
            // every door open (run.rs; review RV2, F7), not against the doors as they stand;
            // the open solids are listed only when a renewal is due (review RV6, 8).
            let open = self.fixed.all.solids_ways();
            let ways = gm_core::fixture::FixtureWorld {
                base: self.world.collision(),
                solids: &open,
            };
            self.director.renew_tiles(&self.zone, &ways);
            // The renewal took in the tiles its worker built since the last one, and waited
            // for them if they were not finished: a stall (docs/WORLD.md 7, "As built: tiles
            // built off the tick's thread", rule 4).
            if let Some(stats) = self.director.land().map(|l| l.stats)
                && stats.wait_last_ms > 5.0
            {
                warn!(
                    tick = self.zone.tick,
                    wait_ms = format_args!("{:.1}", stats.wait_last_ms),
                    waits = stats.waits,
                    "a renewal waited for its tiles"
                );
            }
        }
        self.director
            .pre_step(&mut self.zone, &fixtures::walled(&self.world, &self.fixed));
        self.phases.minds += t_minds.elapsed();
        let t_sim = Instant::now();
        self.zone.step(&fixtures::walled(&self.world, &self.fixed));
        self.step_fixtures();
        self.phases.sim += t_sim.elapsed();
        // The weapon switched to in the gun mode (MODES.md 3.7) is what the hand shows
        // (LOOK.md 6.2): everyone is told when it changes.
        for s in self.sessions.values() {
            let Some(p) = self.zone.player(s.id) else {
                continue;
            };
            if p.sheet.kit.mode != gm_core::vocab::Mode::Fps {
                continue;
            }
            let held = p.mover.in_hand(&p.sheet.kit);
            if self.hands_seen.insert(s.id, held) != Some(held) {
                let look = look_of(
                    &self.cfg.looks,
                    &self.pack,
                    &self.zone,
                    &self.hub_slots,
                    &self.sheaths,
                    s.id,
                );
                for other in self.sessions.values() {
                    other.send_control(FromZone::Look { id: s.id, look });
                }
            }
        }
        // The sheath (LOOK.md 6.7, EQUIPMENT.md 5.3): an RPG body's weapon rests on its
        // back once it has neither fought nor swung for the fight lock's ten seconds, and
        // is in its fist again the tick it does either; everyone is told when that
        // changes and the body holds something. (A gun build's hand is its own, above.)
        let fight = self
            .rate
            .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32);
        for s in self.sessions.values() {
            let Some(p) = self.zone.player(s.id) else {
                continue;
            };
            if p.sheet.kit.mode == gm_core::vocab::Mode::Fps || !p.alive || p.ghost {
                continue;
            }
            let now = sheathed_now(
                p,
                self.armed.entry(s.id).or_default(),
                self.zone.tick,
                fight,
            );
            if self.sheaths.insert(s.id, now) != Some(now) {
                let look = look_of(
                    &self.cfg.looks,
                    &self.pack,
                    &self.zone,
                    &self.hub_slots,
                    &self.sheaths,
                    s.id,
                );
                if look.held == Look::NONE {
                    continue;
                }
                for other in self.sessions.values() {
                    other.send_control(FromZone::Look { id: s.id, look });
                }
            }
        }
        // And the directed bodies that rest (a lent squad, the sparring masters): judged
        // ten times a second, which is as often as anybody could tell.
        if !self.zone.tick.is_multiple_of(self.rate.hz().max(10) / 10) {
            return;
        }
        for (id, _, kind) in self.director.driven() {
            if !rests(&self.cfg.looks, &self.pack, kind) {
                continue;
            }
            let Some(p) = self.zone.player(id).filter(|p| p.alive) else {
                continue;
            };
            let now = sheathed_now(p, self.armed.entry(id).or_default(), self.zone.tick, fight);
            // (Announced at ease: only a change from that is news.)
            if self.sheaths.insert(id, now).unwrap_or(true) != now {
                let look = self.driven_look(id, kind);
                for other in self.sessions.values() {
                    other.send_control(FromZone::Look { id, look });
                }
            }
        }
    }

    /// The recorder's tick (ANTICHEAT.md 3): the frame, the reactions in sight, the aim analysis; files written off the loop.
    pub(super) fn record(&mut self, mut recorded: Vec<gm_replay::Event>) {
        let tick = self.zone.tick;
        if let Some(rec) = &mut self.recorder {
            let t_sight = Instant::now();
            self.sight.tick(
                &self.zone,
                &fixtures::walled(&self.world, &self.fixed),
                !self.cfg.wild,
                &|id| self.sessions.contains_key(&id),
                &mut recorded,
            );
            self.phases.sight += t_sight.elapsed();
            let t_record = Instant::now();
            let describe = |id: EntityId| -> Option<RosterEntry> {
                let p = self.zone.player(id)?;
                let (name, kind) = match self.sessions.get(&id) {
                    Some(s) => (s.name.clone(), BodyKind::Human),
                    None => self
                        .director
                        .driven()
                        .into_iter()
                        .find(|(body, _, _)| *body == id)
                        .map(|(_, name, kind)| (name, wire_kind(kind)))?,
                };
                Some(RosterEntry {
                    id,
                    name,
                    team: p.team(),
                    kind,
                    party: p.party,
                    build: self
                        .cfg
                        .content
                        .builds
                        .iter()
                        .find(|b| b.build == p.sheet.build)
                        .map_or_else(|| "custom".to_string(), |b| b.name.clone()),
                    character: self.hub_slots.get(&id).map_or(0, |h| h.character),
                    mode: p.sheet.build.mode as u8,
                })
            };
            // How far behind this tick each client's frames say they look.
            let view_lag = |id: EntityId| -> Option<u8> {
                self.sessions.contains_key(&id).then_some(())?;
                let p = self.zone.player(id)?;
                Some(tick.wrapping_sub(p.view_claimed).min(MAX_CLAIMED_VIEW_LAG) as u8)
            };
            let done = rec.tick(
                tick,
                &self.table,
                std::mem::take(&mut recorded),
                &describe,
                &view_lag,
            );
            self.phases.record += t_record.elapsed();
            for finished in done {
                let tx = self.written_tx.clone();
                // Compressing and writing a file is not the tick loop's work.
                self.writing.retain(|t| !t.is_finished());
                self.writing.push(tokio::task::spawn_blocking(move || {
                    match finished.write() {
                        Ok(w) => {
                            let _ = tx.send(w);
                        }
                        Err(e) => warn!("writing a replay: {e}"),
                    }
                }));
            }
        }
        while let Ok(w) = self.written_rx.try_recv() {
            replay_written(&w);
            if let Some(link) = &self.cfg.hub {
                let link = link.clone();
                tokio::spawn(async move { link.replay(w).await });
            }
        }
    }

    /// The zone report, every `report_every` (and once at the end).
    pub(super) fn report_if_due(&mut self) {
        let secs = self.last_report.elapsed().as_secs_f64();
        fill_report(
            &mut self.report,
            &mut self.sessions,
            &self.zone,
            &self.metrics,
            secs,
            self.scheduler.tick(),
        );
        self.phases.fill(&mut self.report);
        self.report.minds = self.director.minds();
        if let Some(grid) = self.director.land() {
            let (held, bytes) = grid.held();
            let stats = grid.tiles().stats();
            self.report.tiles_held = held;
            self.report.tiles_bytes = bytes;
            self.report.tiles_peak_bytes = stats.peak_bytes;
            self.report.tiles_built = stats.built;
            self.report.tiles_unheld = grid.stats.unheld;
            self.report.tiles_renew_max_ms = grid.stats.renew_max_ms;
            self.report.tiles_waits = grid.stats.waits;
            self.report.tiles_wait_max_ms = grid.stats.wait_max_ms;
            self.report.mind_searches = grid.stats.searches;
            self.report.mind_searches_gave_up = grid.stats.gave_up;
            self.report.mind_searches_held_back = grid.stats.held_back;
        }
        let (probed, hidden) = std::mem::take(&mut self.probed);
        self.report.sky_probed = probed;
        self.report.sky_hidden_share = hidden as f64 / probed.max(1) as f64;
        if let Some(rec) = &self.recorder {
            self.report.replay_frames = rec.stats.frames;
            self.report.replay_frame_bytes = rec.stats.frame_bytes;
            self.report.replays_written = rec.stats.fights_written + rec.stats.reports_written;
            self.report.replay_ring_bytes = rec.stats.ring_bytes;
        }
        self.phases = Phases::default();
        *self.hub_stats.lock().unwrap() =
            (self.report.players as u32, self.report.tick_mean_us as f32);
        info!(
            tick = self.report.tick,
            players = self.report.players,
            tx_bps = format_args!("{:.0}", self.report.tx_bytes_per_player_s),
            rx_bps = format_args!("{:.0}", self.report.rx_bytes_per_player_s),
            snap_bps = format_args!("{:.0}", self.report.snapshot_payload_per_player_s),
            tick_us_mean = format_args!("{:.1}", self.report.tick_mean_us),
            tick_us_p50 = format_args!("{:.1}", self.report.tick_p50_us),
            tick_us_p99 = format_args!("{:.1}", self.report.tick_p99_us),
            tick_us_max = format_args!("{:.1}", self.report.tick_max_us),
            late_us_max = format_args!("{:.1}", self.report.late_max_us),
            overruns = self.report.overruns,
            own_us_max = format_args!("{:.1}", self.report.own_max_us),
            own_overruns = self.report.own_overruns,
            events_us = format_args!("{:.0}", self.report.events_us_mean),
            sim_us = format_args!("{:.0}", self.report.sim_us_mean),
            snapshot_us = format_args!("{:.0}", self.report.snapshot_us_mean),
            send_us = format_args!("{:.0}", self.report.send_us_mean),
            minds = self.report.minds,
            minds_us = format_args!("{:.0}", self.report.minds_us_mean),
            tiles_held = self.report.tiles_held,
            tiles_mb = format_args!("{:.1}", self.report.tiles_bytes as f64 / 1048576.0),
            tiles_built = self.report.tiles_built,
            tiles_unheld = self.report.tiles_unheld,
            tiles_renew_ms = format_args!("{:.0}", self.report.tiles_renew_max_ms),
            tiles_waits = self.report.tiles_waits,
            tiles_wait_ms = format_args!("{:.0}", self.report.tiles_wait_max_ms),
            searches = self.report.mind_searches,
            gave_up = self.report.mind_searches_gave_up,
            held_back = self.report.mind_searches_held_back,
            record_us = format_args!("{:.0}", self.report.record_us_mean),
            sight_us = format_args!("{:.0}", self.report.sight_us_mean),
            replay_ring_bytes = self.report.replay_ring_bytes,
            replay_frame_bytes = self.report.replay_frame_bytes,
            replays = self.report.replays_written,
            starved = self.report.starved_ticks + self.report.live_starved_ticks,
            executed = self.report.executed_frames + self.report.live_executed_frames,
            hits = self.report.hits_melee + self.report.hits_projectile + self.report.hits_area,
            kills = self.report.kills,
            others = format_args!("{:.1}", self.report.others_mean),
            others_new_s = format_args!("{:.1}", self.report.others_new_per_s),
            sky_cut = format_args!("{:.1}", self.report.sky_cut_mean),
            cap_drops_s = format_args!("{:.1}", self.report.cap_drops_per_s),
            full_band = format_args!("{:.1}", self.report.full_band_mean),
            full_halved = format_args!("{:.1}", self.report.full_halved_mean),
            sky_hidden = format_args!("{:.3}", self.report.sky_hidden_share),
            sky_probed = self.report.sky_probed,
            "zone report"
        );
        if let Some(w) = &self.cfg.report_tx {
            let _ = w.send(self.report.clone());
        }
        self.metrics.reset_window();
        self.last_report = Instant::now();
    }
}
