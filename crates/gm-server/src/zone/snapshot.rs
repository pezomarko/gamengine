//! What goes out every tick: the snapshots over the pool and their datagrams.

use super::*;

impl Run {
    /// The snapshots (PROTOCOL.md 3): the shared table and the PVS rows once, each session's
    /// delta on the pool, the datagrams out.
    pub(super) fn snapshots(&mut self) {
        let tick = self.zone.tick;
        let t_snap = Instant::now();
        self.table.rebuild(&self.zone, &self.world, &|id| {
            wire_kind(self.director.kind_of(id))
        });
        // The PVS rows, on a map (a land has none: WORLD.md 6).
        for s in self.sessions.values() {
            let Some(bsp) = self.world.map() else {
                break;
            };
            if let Some(leaf) = s.eye_leaf(&self.zone, &self.world) {
                self.pvs.prepare(bsp, leaf);
            }
            // Squad sight: the rows of a commanding client's companions (COMPANIONS.md 5.2).
            if self
                .zone
                .player(s.id)
                .is_some_and(crate::session::commanding)
            {
                for m in self.director.squad(s.id) {
                    if let Some(p) = self.zone.player(m.id).filter(|p| p.alive) {
                        self.pvs.prepare(bsp, bsp.leaf_for_point(p.mover.eye()));
                    }
                }
            }
        }
        // On land: who fought whom within the fight lock, for the open sky (WORLD.md 6).
        let lock = self
            .rate
            .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32) as u64;
        let now = self.scheduler.tick();
        let fought: HashMap<EntityId, Vec<EntityId>> = self
            .fights
            .iter()
            .map(|(id, v)| {
                let ids = v.iter().filter(|f| now - f.1 <= lock).map(|f| f.0);
                (*id, ids.collect())
            })
            .collect();
        // Each session's snapshot only reads the zone, the table and the PVS rows; the
        // per-session history is its own. Spread them over the pool (rayon).
        let outgoing: Vec<(EntityId, Vec<u8>)> = {
            let zone = &self.zone;
            let world = &*self.world;
            let table = &self.table;
            let pvs = &self.pvs;
            let sky = &self.cfg.sky;
            let fought = &fought;
            let mut slots: Vec<&mut Session> = self.sessions.values_mut().collect();
            slots
                .par_iter_mut()
                .filter_map(|s| {
                    let mine = fought.get(&s.id).map_or(&[][..], |v| v.as_slice());
                    s.build_snapshot(zone, world, table, pvs, tick, (sky, mine))
                        .map(|bytes| (s.id, bytes))
                })
                .collect()
        };
        self.probe_sky();
        self.phases.snapshot += t_snap.elapsed();
        let t_send = Instant::now();
        for (id, bytes) in outgoing {
            if let Some(s) = self.sessions.get_mut(&id)
                && s.conn.send_datagram(Bytes::from(bytes)).is_err()
            {
                s.send_failures += 1;
            }
        }
        self.phases.send += t_send.elapsed();
    }

    /// On land, whom each body fought this tick (both ways), and the old fights forgotten.
    pub(super) fn note_fights(&mut self, events: &[ZoneEvent]) {
        if self.world.land().is_none() {
            return;
        }
        let now = self.scheduler.tick();
        for ev in events {
            if let ZoneEvent::Hit {
                attacker, target, ..
            } = *ev
                && attacker != target
            {
                for (a, b) in [(attacker, target), (target, attacker)] {
                    let list = self.fights.entry(a).or_default();
                    match list.iter_mut().find(|f| f.0 == b) {
                        Some(f) => f.1 = now,
                        None => list.push((b, now)),
                    }
                }
            }
        }
        if now.is_multiple_of(self.rate.hz() as u64) {
            let lock = self
                .rate
                .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32)
                as u64;
            for list in self.fights.values_mut() {
                list.retain(|f| now - f.1 <= lock);
            }
            self.fights
                .retain(|id, list| !list.is_empty() && self.sessions.contains_key(id));
        }
    }

    /// The sky's probe (`ZoneConfig::sky_probe`): one client a tick, in turn; of the bodies
    /// in its last snapshot, those whose centre and head no line of sight from its eye
    /// reaches.
    fn probe_sky(&mut self) {
        if !self.cfg.sky_probe || self.world.land().is_none() || self.sessions.is_empty() {
            return;
        }
        let k = self.scheduler.tick() as usize % self.sessions.len();
        let Some(s) = self.sessions.values().nth(k) else {
            return;
        };
        let Some(me) = self.zone.player(s.id) else {
            return;
        };
        let eye = me.mover.eye();
        let world = self.world.collision();
        for p in self.zone.players() {
            if p.id == s.id || !s.sees(p.id) {
                continue;
            }
            let (centre, head) = (p.mover.mv.origin + Vec3::Z * 8.0, p.mover.eye());
            self.probed.0 += 1;
            let seen =
                gm_core::sim::sees(world, eye, centre) || gm_core::sim::sees(world, eye, head);
            self.probed.1 += u64::from(!seen);
        }
    }
}
