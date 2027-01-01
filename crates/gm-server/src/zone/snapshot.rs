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
        let world = fixtures::walled(&self.world, &self.fixed);
        for p in self.zone.players() {
            if p.id == s.id || !s.sees(p.id) {
                continue;
            }
            let (centre, head) = (p.mover.mv.origin + Vec3::Z * 8.0, p.mover.eye());
            self.probed.0 += 1;
            let own = p.aabb();
            let seen = [centre, head]
                .iter()
                .any(|&to| gm_core::sim::sees(&world, eye, to, &own));
            self.probed.1 += u64::from(!seen);
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use gm_core::sim::HitKind;
    use gm_land::file::TileData;
    use gm_land::{Source, Tile};
    use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};

    /// A session's link: a real connection on loopback, never written to here.
    pub(in crate::zone) async fn a_link()
    -> (gm_net::link::Link, Vec<quinn::Endpoint>, quinn::Connection) {
        let identity = Identity::generate(&["localhost"]).unwrap();
        let server = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let addr = server.local_addr().unwrap();
        let mut client = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
        client.set_default_client_config(
            client_config(std::slice::from_ref(&identity.cert)).unwrap(),
        );
        let connecting = client.connect(addr, SERVER_NAME).unwrap();
        let (theirs, ours) = tokio::join!(
            async { server.accept().await.unwrap().await.unwrap() },
            async { connecting.await.unwrap() }
        );
        (theirs.into(), vec![server, client], ours)
    }

    /// A zone's run on a level land of one tile, nobody in it.
    fn a_run_on_land() -> Run {
        a_run_on_land_as(
            "fights",
            ZoneConfig {
                wild: true,
                ..ZoneConfig::default()
            },
        )
    }

    /// The same with `cfg` (its land written under a directory named for `name`).
    fn a_run_on_land_as(name: &str, cfg: ZoneConfig) -> Run {
        let dir = std::env::temp_dir().join(format!("gm-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let places = "{\n\"classname\" \"info_player_start\"\n\"origin\" \"1000 1000 40\"\n}\n";
        Source {
            side: 4096,
            spacing: 64,
            tiles: vec![(
                Tile::flat([0, 0], 4096, 64, 0).unwrap(),
                TileData::default(),
            )],
            places: places.into(),
            ..Source::default()
        }
        .write(&dir)
        .unwrap();
        let (world, _) = ZoneWorld::load_land(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        Run::start(cfg, Arc::new(world), endpoint, None)
    }

    fn blow(attacker: EntityId, target: EntityId) -> ZoneEvent {
        ZoneEvent::Hit {
            attacker,
            target,
            amount: 5,
            kind: HitKind::Melee,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
            ability: 0,
        }
    }

    /// Review RW2, N1: what the open sky's fight list is made of had no test.
    #[tokio::test]
    async fn on_land_a_blow_is_a_fight_of_both_until_the_lock_runs_out() {
        let mut run = a_run_on_land();
        let (link, _endpoints, _ours) = a_link().await;
        let (control, _rx) = mpsc::channel(8);
        let build = run.zone.content.build("blade").unwrap().clone();
        let [a, b, c] = [1000.0, 1100.0, 1200.0].map(|x| {
            run.zone
                .add_player_at(build.clone(), 1, Vec3::new(x, 1000.0, 40.0), 0.0)
        });
        for id in [a, b, c] {
            let session = Session::new(id, format!("p{id}"), link.clone(), control.clone());
            run.sessions.insert(id, session);
        }
        // Tick 1 (no whole second, when the old fights are forgotten): `a` strikes `b`, and
        // `c` strikes itself (a pulse of its own area), which is nobody's fight.
        run.scheduler.advance();
        run.note_fights(&[blow(a, b), blow(c, c)]);
        assert_eq!(run.fights[&a], [(b, 1)]);
        assert_eq!(run.fights[&b], [(a, 1)], "a blow is a fight of both");
        assert!(!run.fights.contains_key(&c));
        // A blow back at tick 9 makes it later, not a second fight.
        for _ in 1..9 {
            run.scheduler.advance();
        }
        run.note_fights(&[blow(b, a)]);
        assert_eq!((run.fights[&a].len(), run.fights[&b][0].1), (1, 9));
        // The fight lock is ten seconds (640 ticks): kept at the whole second within it,
        // forgotten at the first after it.
        let lock = 640;
        while run.scheduler.tick() < 9 + lock {
            run.scheduler.advance();
            run.note_fights(&[]);
            assert!(run.fights.contains_key(&a), "kept within the lock");
        }
        while !run.scheduler.tick().is_multiple_of(64) || run.scheduler.tick() <= 9 + lock {
            run.scheduler.advance();
        }
        run.note_fights(&[]);
        assert!(run.fights.is_empty(), "forgotten after the lock");
    }

    /// On land the tiles a renewal picks are built by the zone's worker (docs/WORLD.md 7, "As
    /// built: tiles built off the tick's thread"), started with a zone that has minds: they
    /// come into use at the renewal after the one that picked them, one a renewal, and the
    /// worker is joined when the run is dropped.
    #[tokio::test]
    async fn on_land_a_renewal_s_tiles_are_the_worker_s_and_taken_in_at_the_next() {
        let cfg = ZoneConfig {
            squads: true,
            ..ZoneConfig::default()
        };
        let mut run = a_run_on_land_as("worker", cfg);
        let build = run.zone.content.build("blade").unwrap().clone();
        let commander = run
            .zone
            .add_player_at(build, 1, Vec3::new(1000.0, 1000.0, 40.0), 0.0);
        let spec = gm_ai::director::CompanionSpec {
            name: "tank".into(),
            build: run.zone.content.build("ironclad").unwrap().clone(),
            recruit: true,
            hire: None,
        };
        let world = Arc::clone(&run.world);
        let squad = run
            .director
            .add_companion(&mut run.zone, world.collision(), commander, spec);
        assert!(squad.is_some());
        // Each renewal: how many tiles it took in, and whether the land's tile is held.
        let mut renewals: Vec<(u64, usize, bool)> = Vec::new();
        for _ in 0..run.rate.hz() * 4 {
            run.scheduler.advance();
            run.simulate();
            let grid = run.director.land().expect("on land");
            let now = (
                grid.stats.renewals,
                grid.stats.built_renewing,
                grid.tiles().held([0, 0]).is_some(),
            );
            if renewals.last().map(|r| r.0) != Some(now.0) {
                renewals.push(now);
            }
        }
        println!("renewals (count, taken in, the land's tile held): {renewals:?}");
        // The first renewal picked the commander's tile and built nothing on the tick; the
        // second took it in; each after took in the one picked before.
        assert!(renewals.len() >= 4, "{renewals:?}");
        assert_eq!(renewals[0], (1, 0, false));
        assert_eq!(renewals[1], (2, 1, true));
        assert_eq!(renewals[3].1, 3, "{renewals:?}");
        drop(run);
    }
}
