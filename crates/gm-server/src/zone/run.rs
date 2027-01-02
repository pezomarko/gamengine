//! The zone's run: everything the tick loop carries from one tick to the next, and the
//! run's start and finish.

use super::*;

/// The loop's state (one zone process; `run_with_web` drives it).
pub(super) struct Run {
    pub(super) cfg: ZoneConfig,
    pub(super) world: Arc<ZoneWorld>,
    pub(super) rate: TickRate,
    pub(super) rx: mpsc::Receiver<ClientEvent>,
    pub(super) event_tx: mpsc::Sender<ClientEvent>,
    pub(super) endpoint: quinn::Endpoint,
    pub(super) acceptor: tokio::task::JoinHandle<()>,
    pub(super) web_acceptor: Option<tokio::task::JoinHandle<()>>,
    pub(super) hub_stats: Arc<std::sync::Mutex<(u32, f32)>>,
    /// Hub bookkeeping per body.
    pub(super) hub_slots: BTreeMap<EntityId, HubSlot>,
    /// The gun hand each player was last seen with (MODES.md 3.7): a change is a `Look`.
    pub(super) hands_seen: HashMap<EntityId, Option<u8>>,
    /// Whether each player's weapon rests on its back (LOOK.md 6.7), and the tick it last
    /// fought or swung: a change of the first is a `Look`.
    pub(super) sheaths: HashMap<EntityId, bool>,
    pub(super) armed: HashMap<EntityId, Option<gm_core::tick::Tick>>,
    pub(super) revoked: Vec<(ModelId, Instant)>,
    /// The market: open stalls by id (the hub is their owner; this is its mirror).
    pub(super) stalls: BTreeMap<i64, StallSummary>,
    /// Readings of gear for characters that have no body here at the moment.
    pub(super) gear_kept: HashMap<CharacterId, (GearReading, Instant)>,
    /// Characters whose change of build the hub has been asked for and has not answered
    /// (MATRIX.md 25): nothing more is asked for one of them until it has, whichever
    /// body or session it has by then, so that two answers cannot cross.
    pub(super) build_asks: HashSet<CharacterId>,
    /// The hub's build for a character that has no body here at the moment, with its
    /// number (MATRIX.md 25.2): the answer to a change its last body asked for, or what
    /// that body wore when the character joined again. The body that arrives wears it
    /// when its claim's build is the older.
    pub(super) build_kept: HashMap<CharacterId, (u64, Build, Instant)>,
    /// The hub's parties as this zone has them (PARTY.md 2), the humans whose body does
    /// not carry its party's number yet because it is in a fight, and the requests to
    /// trade that wait for the other's: who asked whom, and when.
    pub(super) parties: ZoneParties,
    pub(super) party_waits: HashSet<EntityId>,
    pub(super) trade_asks: HashMap<EntityId, (EntityId, Instant)>,
    /// Whom a request to trade was told to, and when: once per pair in the time it waits.
    pub(super) trade_told: HashMap<(EntityId, EntityId), Instant>,
    /// Invitations for characters that are on their way here: told when the body is.
    pub(super) invites_kept: Vec<(CharacterId, String, Instant)>,
    /// Characters whose body left while it was in a fight, and that body: nobody who left
    /// a fight comes back into it (PARTY.md 2).
    pub(super) left_fights: HashMap<CharacterId, EntityId>,
    /// The fights a practising body took part in (START.md 3.3): they pass it no trial.
    pub(super) practised: practice::Marks,
    /// Who pressed `E` a few steps before the body was there for the zone, and until which
    /// tick the press waits for them (`press.rs`).
    pub(super) early_presses: BTreeMap<(EntityId, press::Press), gm_core::tick::Tick>,
    /// The scenes that are being played, and who has seen which (docs/SCENES.md 4).
    pub(super) scenes: scenes::Scenes,
    /// The hub's characters who fell and are not up again.
    pub(super) fell: std::collections::BTreeSet<EntityId>,
    /// Where the zone lends at most `--lend-most` squads at once: the commanders who came
    /// while that many were out, in the order they came, each told once (`lend.rs`).
    pub(super) lend_waiting: Vec<EntityId>,
    /// The commanders let go of their lent recruits because their players did nothing while
    /// others waited, and when: none is lent again until he has played since (`lend.rs`).
    pub(super) lend_idled: HashMap<EntityId, Instant>,
    /// The journey's rooms on this map, and what was told of them (START.md 5, "In order").
    pub(super) order: order::Order,
    /// The map's doors and chests, and what its chests hold (START.md 5, "Doors").
    pub(super) fixed: fixtures::Fixed,
    /// The raid this dungeon is in: its clock, and whose places are kept.
    pub(super) raid: raid::Raid,
    /// The content as loaded, and as a game master tuned it (GM.md 3).
    pub(super) tuning: Tuning,
    pub(super) pack: Arc<ContentPack>,
    pub(super) zone: Zone,
    pub(super) director: Director,
    /// The avatar models hired companions wear, and when their hires run out.
    pub(super) companion_models: BTreeMap<EntityId, ModelRef>,
    pub(super) hire_expiry: BTreeMap<EntityId, u64>,
    pub(super) squads_dirty: Vec<EntityId>,
    pub(super) started_unix: u64,
    pub(super) sessions: BTreeMap<EntityId, Session>,
    /// On land: whom each body struck or was struck by, and the tick of the last blow
    /// between the two; the open sky sends them first while the fight lock holds (WORLD.md 6).
    pub(super) fights: HashMap<EntityId, Vec<(EntityId, u64)>>,
    /// On land: where each dead body fell, until it gets up (WORLD.md 5: at the rest place
    /// nearest to it).
    pub(super) fell_at: HashMap<EntityId, Vec3>,
    /// On land: the rest spot and facing a dead body is saved at until it gets up (WORLD.md
    /// 5; review RV2, F5): a character that leaves while down comes back where it would have
    /// got up, not where it fell.
    pub(super) fell_rest: HashMap<EntityId, (Vec3, f32)>,
    /// On land: the waters as the zone asks them, each body's dry place and since when it
    /// is deep (WORLD.md 2.3: deep water carries a body back).
    pub(super) wading: water::Wading,
    /// The sky's probe: the bodies looked at, and those no line of sight reached.
    pub(super) probed: (u64, u64),
    pub(super) pvs: PvsCache,
    pub(super) table: TickTable,
    pub(super) scheduler: TickScheduler,
    pub(super) metrics: TickMetrics,
    pub(super) phases: Phases,
    /// The recorder (ANTICHEAT.md 3) and what it measures as it records.
    pub(super) recorder: Option<Recorder>,
    pub(super) sight: crate::sight::Sight,
    pub(super) written_tx: mpsc::UnboundedSender<Written>,
    pub(super) written_rx: mpsc::UnboundedReceiver<Written>,
    pub(super) writing: Vec<tokio::task::JoinHandle<()>>,
    /// Characters whose leaving save is on its way to the hub.
    pub(super) leaving_saves: HashSet<CharacterId>,
    /// The zone's chat ceiling: lines it may still relay, and as of when.
    pub(super) chat_lines: f32,
    pub(super) chat_at: Instant,
    /// Bodies that left a moment ago can still be reported: entity, character, when.
    pub(super) recent_left: Vec<(EntityId, CharacterId, Instant)>,
    pub(super) report: ZoneReport,
    pub(super) last_report: Instant,
}

impl Run {
    /// The zone's setup: the listeners, the hub link, the content and its tuning, the
    /// minds, the recorder. The endpoint must already be bound.
    pub(super) fn start(
        cfg: ZoneConfig,
        world: Arc<ZoneWorld>,
        endpoint: quinn::Endpoint,
        web: Option<crate::net::WebListener>,
    ) -> Run {
        let rate = cfg.rate;
        let (tx, rx) = mpsc::channel::<ClientEvent>(EVENT_CHANNEL);
        let net_cfg = Arc::new(NetConfig {
            hz: rate.hz() as u16,
            map_name: world.name.clone(),
            map_hash: world.hash,
            open: cfg.open,
            props: Arc::new(cfg.looks.props.clone()),
            hub: cfg.hub.clone(),
            chat: Default::default(),
        });
        let web_acceptor =
            web.map(|w| tokio::spawn(crate::net::accept_loop_web(w, tx.clone(), net_cfg.clone())));
        let acceptor = tokio::spawn(accept_loop(endpoint.clone(), tx.clone(), net_cfg));
        let hub_stats: Arc<std::sync::Mutex<(u32, f32)>> =
            Arc::new(std::sync::Mutex::new((0, 0.0)));
        if let Some(link) = &cfg.hub {
            link.spawn_heartbeat(hub_stats.clone());
            link.spawn_notice_reader(tx.clone());
        }
        let event_tx = tx.clone();
        drop(tx);
        load_stalls(&cfg, &world, &event_tx);
        let (tuning, pack) = tuned_content(&cfg, rate);
        let mut zone = Zone::new(rate, cfg.seed, world.spawns.clone(), (*pack).clone());
        let fixed = fixtures::Fixed::of(&world, &pack, zone.tick);
        let mut director = minds(&cfg, &world, &fixed, &mut zone);
        let order = order::Order::of(&cfg, &world, &pack, &mut zone, &mut director);
        let raid = raid::Raid::of(&pack, &world.name, cfg.raid_empty);
        let recorder = recorder_of(&cfg, &world, rate);
        let wading = water::Wading::of(&world);
        let (written_tx, written_rx) = mpsc::unbounded_channel::<Written>();
        upload_leftovers(&cfg);
        let now = Instant::now();
        Run {
            cfg,
            world,
            rate,
            rx,
            event_tx,
            endpoint,
            acceptor,
            web_acceptor,
            hub_stats,
            hub_slots: BTreeMap::new(),
            hands_seen: HashMap::new(),
            sheaths: HashMap::new(),
            armed: HashMap::new(),
            revoked: Vec::new(),
            stalls: BTreeMap::new(),
            gear_kept: HashMap::new(),
            build_asks: HashSet::new(),
            build_kept: HashMap::new(),
            parties: ZoneParties::default(),
            party_waits: HashSet::new(),
            trade_asks: HashMap::new(),
            trade_told: HashMap::new(),
            invites_kept: Vec::new(),
            left_fights: HashMap::new(),
            practised: Default::default(),
            early_presses: BTreeMap::new(),
            scenes: Default::default(),
            fell: Default::default(),
            lend_waiting: Vec::new(),
            lend_idled: HashMap::new(),
            order,
            fixed,
            raid,
            tuning,
            pack,
            zone,
            director,
            companion_models: BTreeMap::new(),
            hire_expiry: BTreeMap::new(),
            squads_dirty: Vec::new(),
            started_unix: now_secs(),
            sessions: BTreeMap::new(),
            fights: HashMap::new(),
            fell_at: HashMap::new(),
            fell_rest: HashMap::new(),
            wading,
            probed: (0, 0),
            pvs: PvsCache::default(),
            table: TickTable::default(),
            scheduler: TickScheduler::new(rate, now),
            metrics: TickMetrics::new(rate.period()),
            phases: Phases::default(),
            recorder,
            sight: crate::sight::Sight::default(),
            written_tx,
            written_rx,
            writing: Vec::new(),
            leaving_saves: HashSet::new(),
            chat_lines: ZONE_CHAT_BURST,
            chat_at: now,
            recent_left: Vec::new(),
            report: ZoneReport::default(),
            last_report: now,
        }
    }

    /// The zone stops: the last report, everyone saved (HUB.md 3.2), the replays written
    /// and sent, the sessions closed, the listeners gone.
    pub(super) async fn finish(mut self) -> ZoneReport {
        let secs = self.last_report.elapsed().as_secs_f64().max(1e-3);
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
        self.settle_at_the_end().await;
        self.save_everyone().await;
        self.last_replays().await;
        self.tell_everyone().await;
        // Fold the live sessions' counters into the totals.
        for p in self.zone.players() {
            self.report.executed_frames += p.executed_frames;
            self.report.starved_ticks += p.starved_ticks;
            self.report.dropped_frames += p.dropped_frames;
        }
        for s in self.sessions.values() {
            fold_session(&mut self.report, s);
        }
        if let Some(w) = &self.cfg.report_tx {
            let _ = w.send(self.report.clone());
        }
        self.endpoint.close(0u32.into(), b"zone stopped");
        self.acceptor.abort();
        // The web listener closes with its task: the sessions were closed one by one above.
        if let Some(task) = &self.web_acceptor {
            task.abort();
        }
        info!(ticks = self.report.tick, "zone stopped");
        self.report
    }

    /// Everybody still here is told why, and has read it before the connection is closed (as
    /// in `Session::kick`). Whoever has read it hangs up, so the zone waits as long as the
    /// slowest of them takes, and `KICK_GRACE` at most.
    async fn tell_everyone(&self) {
        for s in self.sessions.values() {
            s.send_control(FromZone::Kick(w(W::SaidKickedStoppedText).into()));
        }
        let read = async {
            for s in self.sessions.values() {
                s.conn.closed().await;
            }
        };
        let _ = tokio::time::timeout(crate::session::KICK_GRACE, read).await;
        for s in self.sessions.values() {
            s.conn.close(0, b"zone stopped");
        }
    }

    /// Save everyone before the lights go out (HUB.md 3.2).
    async fn save_everyone(&self) {
        let Some(link) = &self.cfg.hub else {
            return;
        };
        for (&id, slot) in &self.hub_slots {
            if !slot.claimed_elsewhere
                && let Some(state) =
                    character_state(&self.zone, link, id, slot, &self.fell_rest, &self.wading)
            {
                let _ = link.save(slot.character, state, true).await;
            }
        }
    }

    /// What the recorder still holds is written before the zone goes, and everybody still
    /// here gets the line a leaver gets. The hub gets one try at each: a zone that stops
    /// does not wait an hour for a hub that is away, and what it could not send stays on
    /// disk for the next zone.
    async fn last_replays(&mut self) {
        let Some(rec) = &mut self.recorder else {
            return;
        };
        // Files still being written when the loop ended.
        for task in self.writing.drain(..) {
            let _ = task.await;
        }
        let mut last: Vec<Written> = Vec::new();
        while let Ok(w) = self.written_rx.try_recv() {
            last.push(w);
        }
        for finished in rec.flush() {
            match finished.write() {
                Ok(w) => last.push(w),
                Err(e) => warn!("writing a replay: {e}"),
            }
        }
        // Sent side by side: each has its own five seconds, and the zone waits for the
        // slowest of them, not for their sum.
        let mut last_words = Vec::new();
        for w in last {
            replay_written(&w);
            if let Some(link) = &self.cfg.hub {
                let link = link.clone();
                last_words.push(tokio::spawn(async move { link.replay_once(w).await }));
            }
        }
        // Everybody still here, and the bodies waiting for another zone to claim them.
        let present: std::collections::BTreeSet<EntityId> = self
            .sessions
            .keys()
            .chain(self.hub_slots.keys())
            .copied()
            .collect();
        for id in present {
            let name = rec.entry(id).map_or_else(String::new, |e| e.name.clone());
            let aim = rec.analyser.take(id);
            info!(entity = id, name = %name, "aim at leave: {}", aim.line());
            if let (Some(link), Some(slot)) = (&self.cfg.hub, self.hub_slots.get(&id))
                && !aim.is_empty()
            {
                let (link, character) = (link.clone(), slot.character);
                last_words.push(tokio::spawn(
                    async move { link.aim_once(character, aim).await },
                ));
            }
        }
        for task in last_words {
            let _ = task.await;
        }
    }

    /// The body a character has here.
    pub(super) fn body_of(&self, character: CharacterId) -> Option<EntityId> {
        self.hub_slots
            .iter()
            .find(|(_, s)| s.character == character)
            .map(|(id, _)| *id)
    }
}

/// The stalls of a market zone, asked of the hub once; they arrive as a `StallsLoaded`.
fn load_stalls(cfg: &ZoneConfig, world: &ZoneWorld, event_tx: &mpsc::Sender<ClientEvent>) {
    let Some(link) = cfg.hub.clone().filter(|_| !world.stall_grids.is_empty()) else {
        return;
    };
    let tx = event_tx.clone();
    tokio::spawn(async move {
        match link.stalls().await {
            Ok(list) => {
                let _ = tx.send(ClientEvent::StallsLoaded(list)).await;
            }
            Err(e) => warn!("loading the zone's stalls: {e}"),
        }
    });
}

/// The content as loaded, and as a game master tuned it (GM.md 3): the tuning of the last
/// run is read back; one that content refuses is dropped with a warning.
fn tuned_content(cfg: &ZoneConfig, rate: TickRate) -> (Tuning, Arc<ContentPack>) {
    let mut tuning = match &cfg.tuning_file {
        Some(path) => match gm_content::tuning::read(path) {
            Ok(t) => t,
            Err(e) => {
                warn!(path = %path.display(), "tuning not read: {e}");
                Tuning::default()
            }
        },
        None => Tuning::default(),
    };
    let mut pack = Arc::new(tuning.apply(&cfg.content, rate));
    if let Err(e) = pack.validate(rate) {
        warn!("the tuning read is not valid content, dropped: {e}");
        tuning = Tuning::default();
        pack = Arc::new(cfg.content.clone());
    }
    if !tuning.is_default() {
        info!(
            tempo = tuning.tempo,
            abilities = tuning.abilities.len(),
            "tuned content"
        );
    }
    (tuning, pack)
}

/// The land's collider as the tiles' worker keeps it: the zone's world, shared. It answers as
/// `ZoneWorld::collision` does, every question passed on, so that a tile the worker builds is
/// the tile the zone's thread would have built (the fixture boxes come with each job).
struct LandCollider(Arc<ZoneWorld>);

impl gm_core::trace::CollisionWorld for LandCollider {
    fn trace(&self, hull: Hull, start: glam::Vec3, end: glam::Vec3) -> gm_core::trace::Trace {
        self.0.collision().trace(hull, start, end)
    }

    fn point_contents(&self, hull: Hull, point: glam::Vec3) -> Contents {
        self.0.collision().point_contents(hull, point)
    }

    fn slide_steps_off(&self) -> bool {
        self.0.collision().slide_steps_off()
    }

    fn fixture_boxes(&self) -> &[gm_core::collide::Aabb] {
        self.0.collision().fixture_boxes()
    }
}

/// Minds (COMPANIONS.md): the nav grid, the creatures on their posts, the squads. On land
/// the grid is the land's tiles, each post's held from the start (docs/WORLD.md 7), and the
/// tiles its renewals build are built by a worker of its own.
fn minds(
    cfg: &ZoneConfig,
    world: &Arc<ZoneWorld>,
    fixed: &fixtures::Fixed,
    zone: &mut Zone,
) -> Director {
    let seeds: Vec<glam::Vec3> = world.spawns.iter().map(|s| s.origin).collect();
    let posts: Vec<CreatureSpawn> = if cfg.wild {
        world
            .creature_posts
            .iter()
            .map(|p| CreatureSpawn {
                creature: p.creature.clone(),
                encounter: p.encounter.clone(),
                origin: p.origin,
                yaw: p.yaw,
            })
            .collect()
    } else {
        Vec::new()
    };
    let minded = cfg.squads || !posts.is_empty();
    let nav_started = std::time::Instant::now();
    // The minds' ways are planned with every door open (a way through a shut door ends at
    // its wall; none is planned round it) and with what is solid of a fixture whatever its
    // state: a chest, the posts of a wide door.
    let open = fixed.all.solids_ways();
    let ways = gm_core::fixture::FixtureWorld {
        base: world.collision(),
        solids: &open,
    };
    if let Some(land) = world.land() {
        let w = Arc::clone(world);
        let ground =
            move |x: f32, y: f32| w.land().and_then(|l| l.ground_at(x, y)).map(|g| g.height);
        let mut grid = gm_ai::LandGrid::new(land.ground().side(), seeds, Box::new(ground))
            .expect("a land's tiles are a grid's: ZoneWorld::load_land refuses one that is not");
        if !world.road_kinds.is_empty() {
            let (w, kinds) = (Arc::clone(world), world.road_kinds.clone());
            grid = grid.with_roads(Box::new(move |x: f32, y: f32| {
                w.land()
                    .and_then(|l| l.ground_at(x, y))
                    .and_then(|g| g.kind)
                    .is_some_and(|k| kinds.contains(&k))
            }));
        }
        if minded {
            // The renewals' tiles are built on a thread of their own, which lives as long as
            // the director, and so the zone (docs/WORLD.md 7, "As built: tiles built off the
            // tick's thread"); the posts' below are built here, before the zone serves.
            let collider: Arc<gm_ai::director::Collider> =
                Arc::new(LandCollider(Arc::clone(world)));
            grid = grid.with_worker(gm_ai::TileWorker::start(collider));
        }
        let mut director = Director::on_land(zone, &ways, &world.name, grid, &posts, cfg.seed);
        // The persons who walk round their stops, their ground held with the posts'
        // (docs/WORLD.md 16, "A person who walks").
        if cfg.wild {
            director.pose_posts(zone, world.poses.clone());
            for s in director.walk_rounds(zone, &ways, world.rounds.clone()) {
                let (person, stop, at) = (&s.person, s.stop, s.at);
                warn!(%person, stop, ?at, "a stop of a round shuts a way: the land's row");
            }
        }
        if minded {
            let grid = director.land().expect("on land");
            let (held, bytes) = grid.held();
            info!(
                tiles_held = held,
                tiles_mb = format_args!("{:.1}", bytes as f64 / 1048576.0),
                tiles_ms = format_args!("{:.0}", grid.stats.posts_ms),
                creatures = director.minds(),
                "minds ready on land"
            );
        }
        director.events.clear();
        return director;
    }
    let mut director = Director::new(
        zone,
        &ways,
        &world.name,
        if minded { &seeds } else { &[] },
        &posts,
        cfg.seed,
    );
    if cfg.wild {
        director.pose_posts(zone, world.poses.clone());
        for s in director.walk_rounds(zone, &ways, world.rounds.clone()) {
            let (person, stop, at) = (&s.person, s.stop, s.at);
            warn!(%person, stop, ?at, "a stop of a round shuts a way: the land's row");
        }
    }
    if minded {
        info!(
            nav_nodes = director.nav.len(),
            nav_ms = format_args!("{:.1}", nav_started.elapsed().as_secs_f64() * 1000.0),
            creatures = director.minds(),
            "minds ready"
        );
    }
    director.events.clear();
    director
}

/// The recorder (ANTICHEAT.md 3), when the zone keeps replays.
fn recorder_of(cfg: &ZoneConfig, world: &ZoneWorld, rate: TickRate) -> Option<Recorder> {
    cfg.replay.as_ref().map(|r| {
        Recorder::new(RecorderConfig {
            dir: r.dir.clone(),
            zone: r.zone.clone(),
            map: world.name.clone(),
            map_hash: world.hash,
            hz: rate.hz() as u16,
            teams: !cfg.wild,
            content_hash: gm_net::fnv1a64(&bitcode::encode(&cfg.content)),
            bytes_per_hour: r.bytes_per_hour,
        })
    })
}

/// What an earlier zone left in the replay directory goes to the hub now: listed before
/// this zone writes anything of its own, read and sent one at a time.
fn upload_leftovers(cfg: &ZoneConfig) {
    let (Some(link), Some(r)) = (&cfg.hub, &cfg.replay) else {
        return;
    };
    let (link, left) = (link.clone(), Written::leftovers(&r.dir));
    if left.is_empty() {
        return;
    }
    tokio::spawn(async move {
        for path in left {
            match tokio::task::spawn_blocking(move || Written::read(path)).await {
                Ok(Ok(w)) => {
                    info!(file = %w.path.display(), "a replay left by an earlier zone");
                    link.replay(w).await;
                }
                Ok(Err(e)) => warn!("a leftover replay is not uploaded: {e}"),
                Err(_) => {}
            }
        }
    });
}
