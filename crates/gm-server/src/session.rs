//! Per-client state on the server: acked baselines, reconstructed snapshot history, PVS and
//! distance-band scheduling, delta encoding within the datagram budget (PROTOCOL.md 5).
//!
//! Everything that does not depend on the client is computed once per tick into a
//! [`TickTable`] (wire records, leaves, stealth radii) and shared by every session; a session
//! then does one PVS bit test and one record copy per entity.

use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::sim::{Area, GuardState, Player, Projectile, Zone};
use gm_core::vocab::{ArchetypeFrame, EntityId, Status};
use gm_hub_proto::protocol::{ModelId, ModelRef};
use gm_net::MAX_DATAGRAM_PAYLOAD;
use gm_net::control::{BodyKind, FromZone};
use gm_net::input::InputFrame;
use gm_net::quant;
use gm_net::snapshot::{EntityState, GunsWire, OwnState, Snapshot, SpawnInfo, StatusWire, flags};
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::sky::{OpenSky, Viewer};
use crate::world::ZoneWorld;

/// Snapshots kept per client; acks older than this get a full snapshot.
pub const HISTORY: usize = 64;
pub const MAX_BASELINE_AGE: i32 = 60;
pub use gm_net::bands::{FULL_RATE_DIST, HALF_RATE_DIST, band_scheduled};
/// Bodies this close are always sent, PVS or not: they can block the client's movement and
/// its prediction must know about them (PROTOCOL.md 5).
pub const TOUCH_DIST: f32 = 128.0;

/// Whether a body that may be hiding is shown to a client `dist` away that it stands in sight
/// of (MATRIX.md 8): within its stealth radius as ever; beyond it only while it casts, and only
/// to a client that had it a snapshot ago (`last`). That is the cast in which it hid: the client
/// sees the cast begin, draws the smoke where the body stood, and loses the body with the next
/// snapshot. Without it the body left in the tick of its cast and a watcher farther off than
/// the radius saw no smoke, only a body gone.
pub fn shown(e: &TableEntry, dist: f32, last: Option<&Snapshot>) -> bool {
    dist <= e.stealth
        || (e.state.anim == gm_core::sim::anim::CAST
            && last.is_some_and(|l| l.find(e.id).is_some()))
}

/// Decompressed PVS rows by leaf, shared by all sessions within a tick loop. Rows are filled
/// before the parallel snapshot pass (`prepare`) so the pass only reads.
#[derive(Default)]
pub struct PvsCache {
    rows: HashMap<usize, Vec<u8>>,
}

impl PvsCache {
    pub fn prepare(&mut self, bsp: &Bsp, leaf: usize) {
        self.rows
            .entry(leaf)
            .or_insert_with(|| bsp.decompress_pvs(leaf));
    }

    pub fn row(&self, leaf: usize) -> Option<&[u8]> {
        self.rows.get(&leaf).map(|r| r.as_slice())
    }
}

/// One entity as every session sees it this tick, plus what the visibility test needs.
#[derive(Clone, Copy, Debug)]
pub struct TableEntry {
    pub id: EntityId,
    pub origin: Vec3,
    /// Leaves of the origin and of the eye (or the origin again for things without eyes).
    pub leaf: usize,
    pub leaf_top: usize,
    /// The non-own wire record.
    pub state: EntityState,
    /// Stealth radius (MATRIX.md 8); `f32::INFINITY` when not stealthed.
    pub stealth: f32,
    pub is_player: bool,
    /// For bodies: health, party, whether it is a creature, and the commander of a
    /// companion (0 for anybody else). Health goes to the body's own party and, for
    /// creatures, to everyone (COMPANIONS.md 13).
    pub health: u16,
    pub party: u32,
    pub creature: bool,
    pub owner: EntityId,
}

/// The shared per-tick view of the zone, ascending by entity id.
#[derive(Default)]
pub struct TickTable {
    pub entries: Vec<TableEntry>,
}

impl TickTable {
    /// Rebuild from the zone after its step; one leaf lookup per point, once per tick.
    /// `kind` says who drives a body (the director knows).
    pub fn rebuild(&mut self, zone: &Zone, world: &ZoneWorld, kind: &dyn Fn(EntityId) -> BodyKind) {
        self.entries.clear();
        // Leaves are a map's; elsewhere every point is in leaf 0, which sees everything.
        let map = world.map();
        let leaf_of = |p: Vec3| map.map_or(0, |bsp| bsp.leaf_for_point(p));
        for p in zone.players() {
            let origin = p.mover.mv.origin;
            let kind = kind(p.id);
            self.entries.push(TableEntry {
                health: p.health.clamp(0, u16::MAX as i32) as u16,
                party: p.party,
                creature: matches!(kind, BodyKind::Creature { .. }),
                owner: match kind {
                    BodyKind::Companion { owner } => owner,
                    _ => 0,
                },
                id: p.id,
                origin,
                leaf: leaf_of(origin),
                leaf_top: leaf_of(p.mover.eye()),
                state: player_state(p, false),
                stealth: if p.mover.statuses.has(Status::Stealth) {
                    p.mover.statuses.magnitude(Status::Stealth)
                } else {
                    f32::INFINITY
                },
                is_player: true,
            });
        }
        for pr in zone.projectiles() {
            let leaf = leaf_of(pr.pos);
            self.entries.push(TableEntry {
                id: pr.id,
                origin: pr.pos,
                leaf,
                leaf_top: leaf,
                state: projectile_state(pr),
                stealth: f32::INFINITY,
                is_player: false,
                health: 0,
                party: 0,
                creature: false,
                owner: 0,
            });
        }
        for ar in zone.areas() {
            self.entries.push(TableEntry {
                id: ar.id,
                origin: ar.origin,
                leaf: leaf_of(ar.origin),
                leaf_top: leaf_of(ar.origin + Vec3::new(0.0, 0.0, 32.0)),
                state: area_state(ar),
                stealth: f32::INFINITY,
                is_player: false,
                health: 0,
                party: 0,
                creature: false,
                owner: 0,
            });
        }
        // Players, projectiles and areas each come out ascending; ids are monotonic across
        // kinds, so a merge would do, but a sort of a nearly sorted list is just as cheap.
        self.entries.sort_unstable_by_key(|e| e.id);
    }
}

pub struct Session {
    pub id: EntityId,
    pub name: String,
    /// A game master (GM.md 1): the hub's word at the claim, or the zone's own list.
    pub gm: bool,
    /// The avatar model the hub named at the claim, and the id last announced to clients
    /// (present only while the player's frame is the model's, MODELS.md 7).
    pub model: Option<ModelRef>,
    pub announced: Option<ModelId>,
    pub conn: gm_net::link::Link,
    /// Bounded: a client that stops reading its control stream is kicked, not buffered forever.
    pub control: mpsc::Sender<FromZone>,
    history: VecDeque<Snapshot>,
    pub acked: u32,
    pub snapshots_sent: u64,
    pub snapshot_bytes: u64,
    pub oversize_drops: u64,
    pub send_failures: u64,
    pub malformed: u32,
    pub last_udp_tx: u64,
    pub last_udp_rx: u64,
    stall_gate: RequestGate,
    gear_gate: RequestGate,
    party_gate: RequestGate,
    travel_gate: RequestGate,
    report_gate: RequestGate,
    /// Squad entries last told to this client, so an unchanged squad is not sent again.
    pub squad_told: Vec<gm_net::control::SquadEntry>,
    /// The own part last told (`FromZone::Part`, START.md 5): what the client holds.
    pub part_told: Option<gm_net::control::TakingPart>,
    /// The zone tick at which the last input datagram arrived (or the join), and whether
    /// any has arrived yet.
    pub last_input_at: u64,
    pub had_input: bool,
    /// When its player last did something (a key, a turn, a press: a client sends a frame
    /// every tick whoever sits before it), and his last frame.
    pub played_at: Instant,
    last_frame: Option<InputFrame>,
    /// Damage this client's body dealt and took, and the hits it landed.
    pub damage_dealt: u64,
    pub damage_taken: u64,
    pub hits_landed: u32,
    /// Who it was sent, over the report's window: the snapshots counted, the other bodies
    /// in them, those of them it was not sent the tick before, and (on land) those within
    /// the far radius that the open sky's count cut (WORLD.md 6).
    pub interest: Interest,
    /// The open sky's room for its choice, kept between ticks.
    sky_pick: Vec<(u8, f32, EntityId, usize)>,
    sky_sent: Vec<bool>,
    /// On land, of the bodies sent: those the datagram's cap drops last (the sky's first
    /// class, its party, its target and whoever it fought, and those it always sends), one
    /// flag an entry of the table.
    sky_last: Vec<bool>,
}

/// What a client was sent, summed over a report's window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Interest {
    pub snapshots: u64,
    pub others: u64,
    pub new: u64,
    pub cut: u64,
    /// Records the datagram's cap carried forward stale or left out.
    pub dropped: u64,
    /// Other bodies sent within the full-rate band (before the cap), and of them those the
    /// full band by rank (`OpenSky::full`) listed at the half band's interval.
    pub full: u64,
    pub halved: u64,
}

/// A client that sends no input for this long is kicked (WEB.md 3.3): a QUIC connection
/// stays alive on keep-alives alone, so a hidden browser tab or a frozen client would
/// otherwise stand in the world for good. Two minutes: a player who answers a message in
/// another tab comes back to his character where it stood. (Ten seconds until 2026-12-25;
/// a client whose line is gone is still dropped after `transport::IDLE_TIMEOUT`.)
pub const INPUT_IDLE_SECS: u64 = 120;
/// A client that has joined may take this long to send its first input: a browser fetches
/// the zone's map after `Welcome` and predicts nothing until it has it.
pub const FIRST_INPUT_SECS: u64 = 120;
/// How long a kicked client has to read its `Kick` before the connection is closed.
pub const KICK_GRACE: Duration = Duration::from_millis(500);

/// A player's stall and travel requests go to the hub: one of a kind at a time, and at most
/// one in this long.
pub const STALL_REQUEST_GAP: Duration = Duration::from_secs(1);
pub const TRAVEL_REQUEST_GAP: Duration = Duration::from_secs(1);
/// A report writes a replay: one per client in this long (ANTICHEAT.md 5).
pub const REPORT_GAP: Duration = Duration::from_secs(30);

/// What a client may ask of the hub through the zone: one request at a time and at most one
/// per gap, so that a flood of messages costs the hub one request per gap and not one each.
#[derive(Default)]
pub struct RequestGate {
    busy: bool,
    last: Option<Instant>,
    /// What `last` was before the request that holds the gate.
    before: Option<Instant>,
}

impl RequestGate {
    /// `true` reserves the gate until `end`.
    pub fn begin(&mut self, now: Instant, gap: Duration) -> bool {
        if self.busy || self.last.is_some_and(|t| now.duration_since(t) < gap) {
            return false;
        }
        self.busy = true;
        self.before = self.last;
        self.last = Some(now);
        true
    }

    /// The answer is in. `false`: nothing was being waited for (it was answered already).
    pub fn end(&mut self) -> bool {
        std::mem::take(&mut self.busy)
    }

    /// The zone refused the request itself and the hub was never asked: it does not count
    /// against the next one (a person told to walk up to the stall may buy as soon as
    /// they have).
    pub fn cancel(&mut self) {
        if self.busy {
            self.busy = false;
            self.last = self.before;
        }
    }
}

impl Session {
    pub fn new(
        id: EntityId,
        name: String,
        conn: gm_net::link::Link,
        control: mpsc::Sender<FromZone>,
    ) -> Session {
        Session {
            id,
            name,
            gm: false,
            model: None,
            announced: None,
            conn,
            control,
            history: VecDeque::with_capacity(HISTORY),
            acked: 0,
            snapshots_sent: 0,
            snapshot_bytes: 0,
            oversize_drops: 0,
            send_failures: 0,
            malformed: 0,
            last_udp_tx: 0,
            last_udp_rx: 0,
            stall_gate: RequestGate::default(),
            gear_gate: RequestGate::default(),
            party_gate: RequestGate::default(),
            travel_gate: RequestGate::default(),
            report_gate: RequestGate::default(),
            squad_told: Vec::new(),
            part_told: None,
            last_input_at: 0,
            had_input: false,
            played_at: Instant::now(),
            last_frame: None,
            damage_dealt: 0,
            damage_taken: 0,
            hits_landed: 0,
            interest: Interest::default(),
            sky_pick: Vec::new(),
            sky_sent: Vec::new(),
            sky_last: Vec::new(),
        }
    }

    /// Tell the client why, then close: the close waits a moment, because a connection
    /// closed in the same instant can take the unread `Kick` with it (a browser discards
    /// what its stream had queued when the session errors).
    pub fn kick(&self, reason: &str, code: u32) {
        self.send_control(FromZone::Kick(reason.to_string()));
        let conn = self.conn.clone();
        let why = reason.as_bytes().to_vec();
        tokio::spawn(async move {
            tokio::time::sleep(KICK_GRACE).await;
            conn.close(code, &why);
        });
    }

    /// Whether the client is being sent `id` (it was in the last snapshot built for it):
    /// an `Attack` order may only name such a body (COMPANIONS.md 5.3).
    pub fn sees(&self, id: EntityId) -> bool {
        self.history.back().is_some_and(|s| s.find(id).is_some())
    }

    /// A frame of its player's: he plays when it is not the one before it. (Whom the frame is
    /// aimed at may change by itself, as others walk by.)
    pub fn plays(&mut self, frame: &InputFrame) {
        let frame = InputFrame {
            target: 0,
            ..*frame
        };
        if self.last_frame != Some(frame) {
            self.last_frame = Some(frame);
            self.played_at = Instant::now();
        }
    }

    /// May this player make a stall request now? `true` reserves it: `end_stall_request`
    /// releases it when the answer is in.
    pub fn begin_stall_request(&mut self) -> bool {
        self.stall_gate.begin(Instant::now(), STALL_REQUEST_GAP)
    }

    pub fn end_stall_request(&mut self) -> bool {
        self.stall_gate.end()
    }

    pub fn cancel_stall_request(&mut self) {
        self.stall_gate.cancel();
    }

    /// The same for putting an item on or taking it off: a gate of its own, so that a
    /// buy and what follows it do not wait for each other.
    pub fn begin_gear_request(&mut self) -> bool {
        self.gear_gate.begin(Instant::now(), STALL_REQUEST_GAP)
    }

    pub fn end_gear_request(&mut self) -> bool {
        self.gear_gate.end()
    }

    pub fn cancel_gear_request(&mut self) {
        self.gear_gate.cancel();
    }

    /// And for what a player asks about its party, and for asking somebody to trade
    /// (PARTY.md 4): a third gate of the same size.
    pub fn begin_party_request(&mut self) -> bool {
        self.party_gate.begin(Instant::now(), STALL_REQUEST_GAP)
    }

    pub fn end_party_request(&mut self) -> bool {
        self.party_gate.end()
    }

    pub fn cancel_party_request(&mut self) {
        self.party_gate.cancel();
    }

    /// May this player report somebody now (one report in `REPORT_GAP`)?
    pub fn may_report(&mut self) -> bool {
        let ok = self.report_gate.begin(Instant::now(), REPORT_GAP);
        self.report_gate.end();
        ok
    }

    /// The same for `Travel`: a handoff is a hub transaction.
    pub fn begin_travel_request(&mut self) -> bool {
        self.travel_gate.begin(Instant::now(), TRAVEL_REQUEST_GAP)
    }

    pub fn end_travel_request(&mut self) {
        self.travel_gate.end();
    }

    /// The model id to announce for a player whose current frame is `frame`: a model is shown
    /// only on the frame it was ingested for.
    pub fn wears(&self, frame: ArchetypeFrame) -> Option<ModelId> {
        self.model
            .filter(|m| m.frame == frame_index(frame))
            .map(|m| m.id)
    }

    /// Queue a reliable message. A client whose queue is full is not draining its stream:
    /// it is disconnected, because a reliable message is never silently lost (a missed
    /// `PlayerInfo` or `ModelRevoked` would leave it drawing the wrong thing for good).
    pub fn send_control(&self, msg: FromZone) -> bool {
        match self.control.try_send(msg) {
            Ok(()) => true,
            Err(mpsc::error::TrySendError::Full(_)) => {
                self.conn.close(3, b"control stream not read");
                false
            }
            Err(mpsc::error::TrySendError::Closed(_)) => false,
        }
    }

    /// Queue a message that may be lost: a chat line. A client whose queue is half full
    /// misses it and stays connected: the room that is left is for what must arrive.
    pub fn send_droppable(&self, msg: FromZone) -> bool {
        self.control.capacity() > self.control.max_capacity() / 2
            && self.control.try_send(msg).is_ok()
    }

    /// Record an ack; anything we did not send (or no longer hold) counts as no ack.
    pub fn on_ack(&mut self, ack: u32) {
        self.acked = if ack != 0 && self.history.iter().any(|s| s.server_tick == ack) {
            ack
        } else {
            0
        };
    }

    fn baseline_index(&self, tick: u32) -> Option<usize> {
        if self.acked == 0 {
            return None;
        }
        self.history
            .iter()
            .position(|s| s.server_tick == self.acked)
            .filter(|&i| tick.wrapping_sub(self.history[i].server_tick) as i32 <= MAX_BASELINE_AGE)
    }

    /// Build this tick's snapshot for the client: PVS filter, distance bands, carry-forward of
    /// unscheduled entities, delta encoding, and the datagram budget. `None` when the client's
    /// entity is gone.
    /// The leaf whose PVS row this session needs (so the cache can be filled before the
    /// parallel pass).
    pub fn eye_leaf(&self, zone: &Zone, world: &ZoneWorld) -> Option<usize> {
        let bsp = world.map()?;
        let me = zone.player(self.id)?;
        Some(bsp.leaf_for_point(me.mover.eye()))
    }

    /// On land, `sky` is the open sky's numbers and whoever the client's body fought within
    /// the fight lock (WORLD.md 6); on a map it is not read.
    pub fn build_snapshot(
        &mut self,
        zone: &Zone,
        world: &ZoneWorld,
        table: &TickTable,
        pvs: &PvsCache,
        tick: u32,
        sky: (&OpenSky, &[EntityId]),
    ) -> Option<Vec<u8>> {
        let me = zone.player(self.id)?;
        let eye = me.mover.eye();
        // On land the open sky's rule says who is sent; on a map the PVS, below.
        let land = world.land().is_some();
        if land {
            let viewer = Viewer {
                id: self.id,
                eye,
                party: me.party,
                target: me.target,
                fought: sky.1,
                last: self.history.back(),
            };
            self.interest.cut += crate::sky::chosen(
                &viewer,
                &table.entries,
                sky.0,
                &mut self.sky_pick,
                &mut self.sky_sent,
            ) as u64;
            // The cap undoes the choice from its end (review RW2, F4): the count's nearest go
            // first, and those the sky put before them last.
            self.sky_last.clone_from(&self.sky_sent);
            for &(nearest, _, _, i) in &self.sky_pick {
                if nearest == 1 {
                    self.sky_last[i] = false;
                }
            }
        }
        let last = self.history.back();
        let my_leaf = world.map().map_or(0, |bsp| bsp.leaf_for_point(eye));
        let see_all = my_leaf == 0;
        // A missing row (not prepared) is treated as "see everything": never hide a body by
        // accident.
        let row: &[u8] = if see_all {
            &[]
        } else {
            pvs.row(my_leaf).unwrap_or(&[])
        };
        let see_all = see_all || row.is_empty();
        let my_party = me.party;
        let my_target = me.target;
        // Squad sight (COMPANIONS.md 5.2): in the command stance with the button held, the
        // client also sees through each living companion's eyes.
        let commanding = commanding(me);
        let mut squad_eyes: Vec<(Vec3, &[u8])> = Vec::new();
        if commanding {
            for e in table.entries.iter().filter(|e| e.owner == self.id) {
                if e.state.flags & flags::ALIVE != 0
                    && let Some(r) = pvs.row(e.leaf_top)
                {
                    squad_eyes.push((e.origin, r));
                }
            }
        }

        let base_idx = self.baseline_index(tick);
        let baseline_tick = base_idx.map_or(0, |i| self.history[i].server_tick);
        let mut snap = Snapshot::new(tick);
        snap.baseline_tick = baseline_tick;
        snap.last_input_tick = me.last_input_tick;
        snap.input_spare = spare_to_wire(me.input_margin());
        snap.own = own_state(me);
        // Room for what it is sent: every entry on a map (the PVS of an open map sends nearly
        // all), what the open sky chose on land (some 97 of 600 in a crowd). The history keeps
        // 64 of these a client: reserved for every body, 600 clients held 1.6 GB of it.
        snap.entities.reserve(if land {
            self.sky_sent.iter().filter(|&&s| s).count()
        } else {
            table.entries.len()
        });
        // (id, distance, dropped last) of droppable (other player) records for the size
        // budget.
        let mut droppable: Vec<(EntityId, f32, bool)> = Vec::new();
        // On land with the full band by rank (`OpenSky::full`): how near a sent body must be
        // to be listed every tick.
        let full_within = match land {
            true => crate::sky::full_within(
                table
                    .entries
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| self.sky_sent[*i] && e.is_player && e.id != self.id)
                    .map(|(_, e)| (e.origin - eye).length()),
                sky.0.full,
            ),
            false => FULL_RATE_DIST,
        };

        {
            let base = base_idx.map(|i| &self.history[i]);
            let base_entities: &[EntityState] = base.map_or(&[], |b| &b.entities);
            // The table and the baseline both ascend by id: one merged walk pairs them.
            let mut j = 0;
            for (i, e) in table.entries.iter().enumerate() {
                while j < base_entities.len() && base_entities[j].id < e.id {
                    j += 1;
                }
                let base_rec = (j < base_entities.len() && base_entities[j].id == e.id)
                    .then(|| &base_entities[j]);
                if e.id == self.id {
                    snap.entities.push(player_state(me, true));
                    continue;
                }
                let mut dist = (e.origin - eye).length();
                let sent = if land {
                    self.sky_sent[i]
                } else {
                    let mut visible = see_all
                        || Bsp::leaf_in_pvs(row, e.leaf)
                        || Bsp::leaf_in_pvs(row, e.leaf_top);
                    for (at, squad_row) in &squad_eyes {
                        if Bsp::leaf_in_pvs(squad_row, e.leaf)
                            || Bsp::leaf_in_pvs(squad_row, e.leaf_top)
                        {
                            visible = true;
                            // The band is taken from the nearest squad member.
                            dist = dist.min((e.origin - *at).length());
                        }
                    }
                    if e.is_player {
                        // The client's own companions are always sent, wherever they are.
                        let mine = e.owner == self.id;
                        mine || dist <= TOUCH_DIST || (visible && shown(e, dist, last))
                    } else {
                        visible
                    }
                };
                if !sent {
                    continue;
                }
                if e.is_player {
                    let band = crate::sky::band_distance(dist, full_within);
                    self.interest.full += u64::from(dist <= FULL_RATE_DIST);
                    self.interest.halved += u64::from(band != dist);
                    // (One that hides and is sent beyond its radius is sent as it is now: its
                    // cast is this tick's, and the next has it no more.)
                    let scheduled = base_rec.is_none()
                        || dist > e.stealth
                        || band_scheduled(zone.rate, tick, e.id, band);
                    let mut rec = match base_rec {
                        Some(b) if !scheduled => *b,
                        // Health rides along for the client's own party, for creatures,
                        // and for the body it targets (MODES.md 5.2).
                        _ if e.creature
                            || (my_party != 0 && e.party == my_party)
                            || e.id == my_target =>
                        {
                            EntityState {
                                health: Some(e.health),
                                ..e.state
                            }
                        }
                        _ => e.state,
                    };
                    // A body this client's own walks through for peace (PROTOCOL.md 5:
                    // the status mask's bit 23; docs/WORLD.md 16).
                    if scheduled && zone.passes_through(self.id, e.id) {
                        rec.status |= gm_net::snapshot::PASSES;
                    }
                    droppable.push((e.id, dist, land && self.sky_last[i]));
                    snap.entities.push(rec);
                } else {
                    snap.entities.push(e.state);
                }
            }
            snap.normalize(base);
        }

        let base_tick = baseline_tick;
        let bytes = {
            let base = base_idx.map(|i| &self.history[i]);
            snap.encode(base)
        };
        let others: Vec<EntityId> = droppable.iter().map(|d| d.0).collect();
        let (bytes, drops) = {
            let base = base_idx.map(|i| &self.history[i]);
            fit_the_cap(&mut snap, base, bytes, droppable, land)
        };
        debug_assert_eq!(snap.baseline_tick, base_tick);
        self.oversize_drops += drops;
        self.interest.dropped += drops;

        // Who it carries, counted after the cap (a body left out was not sent; one carried
        // forward stale is the client's still), by one merged walk: the others, this
        // snapshot and the last ascend by id (on a map too, where it was two searches a body
        // a client a tick: review RW2, N4).
        let before: &[EntityState] = last.map_or(&[], |l| &l.entities);
        let (mut j, mut k) = (0, 0);
        for id in others {
            while j < snap.entities.len() && snap.entities[j].id < id {
                j += 1;
            }
            if j == snap.entities.len() || snap.entities[j].id != id {
                continue;
            }
            self.interest.others += 1;
            while k < before.len() && before[k].id < id {
                k += 1;
            }
            self.interest.new += u64::from(k == before.len() || before[k].id != id);
        }
        self.interest.snapshots += 1;
        self.history.push_back(snap);
        while self.history.len() > HISTORY {
            self.history.pop_front();
        }
        self.snapshots_sent += 1;
        self.snapshot_bytes += bytes.len() as u64;
        Some(bytes)
    }
}

/// The datagram's cap (PROTOCOL.md 1): records of `droppable` (another body's id, its distance,
/// whether the land's sky puts it last) go from `snap`, the farthest first, until the snapshot
/// fits in `MAX_DATAGRAM_PAYLOAD`: one the client has (in `base`) is carried forward stale, one
/// it never had is left out; `bytes` is the snapshot as encoded so far. On land a dropped record
/// frees what it cost, 6 bytes carried and 16 left out (review RW2, F1), and the sky's order
/// holds (F4). On a map the cap is main's, byte for byte: `excess / 6 + 1` records an encode,
/// whatever they free, by distance alone; there a client with no baseline of some 80 bodies or
/// more is sent none of them, the fault F1 cured on land (WORLD.md 13, an open point). Returns
/// the bytes and how many records went.
pub fn fit_the_cap(
    snap: &mut Snapshot,
    base: Option<&Snapshot>,
    mut bytes: Vec<u8>,
    mut droppable: Vec<(EntityId, f32, bool)>,
    land: bool,
) -> (Vec<u8>, u64) {
    // The farthest first; on land the count's nearest before the sky's first class and those
    // it always sends (on a map every record is of one class: by distance alone).
    droppable.sort_by(|a, b| a.2.cmp(&b.2).then(b.1.total_cmp(&a.1)));
    let mut drops = 0u64;
    let mut drop_iter = droppable.into_iter();
    while bytes.len() > MAX_DATAGRAM_PAYLOAD {
        // Drop enough of the farthest records at once to fit, then re-encode once; loop only
        // if the estimate was short.
        let excess = bytes.len() - MAX_DATAGRAM_PAYLOAD;
        let (mut freed, mut dropped) = (0usize, 0usize);
        let enough = |freed: usize, dropped: usize| match land {
            true => freed > excess,
            false => dropped > excess / 6,
        };
        while !enough(freed, dropped) {
            let Some((id, _, _)) = drop_iter.next() else {
                break;
            };
            // (`normalize` left them ascending by id: a search, not a walk, for every record
            // dropped; a crowded map's cap drops hundreds a snapshot.)
            let idx = snap
                .entities
                .binary_search_by_key(&id, |e| e.id)
                .expect("droppable entity is listed");
            match base.and_then(|b| b.find(id)) {
                // Carry the stale record forward: costs nothing on the wire.
                Some(rec) => {
                    snap.entities[idx] = *rec;
                    freed += 6;
                }
                // Never seen: leave it out entirely; it is first-sight again next tick.
                None => {
                    snap.entities.remove(idx);
                    freed += 16;
                }
            }
            dropped += 1;
        }
        if dropped == 0 {
            break;
        }
        drops += dropped as u64;
        bytes = snap.encode(base);
    }
    (bytes, drops)
}

/// In the command stance with the button held: what grants squad sight and lets orders
/// through (COMPANIONS.md 5.1).
pub fn commanding(p: &Player) -> bool {
    p.alive
        && p.mover.commanding(p.last_input_tick)
        && p.mover.buttons_prev & gm_core::sim::buttons::COMMAND != 0
}

pub fn frame_index(frame: ArchetypeFrame) -> u8 {
    match frame {
        ArchetypeFrame::Colossus => 0,
        ArchetypeFrame::Striker => 1,
        ArchetypeFrame::Caster => 2,
        ArchetypeFrame::Infiltrator => 3,
    }
}

pub fn frame_from_index(i: u8) -> ArchetypeFrame {
    match i {
        0 => ArchetypeFrame::Colossus,
        2 => ArchetypeFrame::Caster,
        3 => ArchetypeFrame::Infiltrator,
        _ => ArchetypeFrame::Striker,
    }
}

/// Wire state of a player; `own` adds velocity, health and the jump and script flags
/// (PROTOCOL.md 5).
pub fn player_state(p: &Player, own: bool) -> EntityState {
    let mut f = 0u16;
    if p.alive {
        f |= flags::ALIVE;
    }
    if p.mover.mv.on_ground {
        f |= flags::ON_GROUND;
    }
    if p.mover.dash.is_some() {
        f |= flags::DASHING;
    }
    if p.mover.guard == GuardState::Block {
        f |= flags::GUARDING;
    }
    if matches!(
        p.mover.guard,
        GuardState::Parry { .. } | GuardState::Whiff { .. }
    ) {
        f |= flags::PARRY;
    }
    if own && p.mover.mv.jump_held {
        f |= flags::JUMP_HELD;
    }
    if own && p.mover.script.is_some() {
        f |= flags::SCRIPT;
    }
    if own && p.mover.commanding(p.last_input_tick) {
        f |= flags::COMMANDING;
    }
    // Everyone sees a crouch (MODES.md 3.5): the body squats and its hitbox is shorter.
    if p.mover.crouched {
        f |= flags::CROUCHED;
    }
    // Everyone sees an RPG body stand the way it was left (MODES.md 5.1): its frames'
    // yaw is its camera's, which is nothing to draw it by.
    if p.sheet.kit.mode == gm_core::vocab::Mode::Rpg {
        f |= flags::RPG;
    }
    // A scene's (docs/SCENES.md 4.3, 4.4): a body the zone put somewhere else is not
    // glided there, and one it holds is no target and shows the scene's stance.
    if p.placed {
        f |= flags::PLACED;
    }
    if p.staged.is_some() {
        f |= flags::STAGED;
    }
    EntityState {
        id: p.id,
        spawn: SpawnInfo::Player {
            frame: frame_index(p.frame()),
            team: p.team(),
            aspects: p.sheet.build.aspects.0,
        },
        pos: quant::quantize_pos3(p.mover.mv.origin.into()),
        yaw: quant::yaw_to_wire(p.mover.yaw),
        pitch: quant::pitch_to_wire(p.mover.pitch),
        vel: own.then(|| quant::quantize_vel3(p.mover.mv.velocity.into())),
        anim: p.staged.unwrap_or(p.anim),
        acting: if p.staged.is_some() { 0 } else { p.acting },
        health: own.then_some(p.health.clamp(0, u16::MAX as i32) as u16),
        flags: f,
        status: p.mover.statuses.mask(),
    }
}

/// A body's input margin as the snapshot carries it (PROTOCOL.md 5, v60): the frames to
/// spare beside the one in reserve, in a byte, the nearest it holds.
pub fn spare_to_wire(margin: i32) -> i8 {
    (margin - 1).clamp(i8::MIN as i32, i8::MAX as i32) as i8
}

/// The own block (PROTOCOL.md 5): resources and statuses relative to the acknowledged frame.
pub fn own_state(p: &Player) -> OwnState {
    let now = p.last_input_tick;
    let guns = (p.sheet.kit.mode == gm_core::vocab::Mode::Fps).then(|| GunsWire {
        magazine: [p.mover.guns[0].magazine, p.mover.guns[1].magazine],
        reserve: [p.mover.guns[0].reserve, p.mover.guns[1].reserve],
        reloading: p.mover.reloading(now),
    });
    OwnState {
        guns,
        bar: p.mover.bar,
        using: p.mover.using_item(now).map_or(0, |c| c + 1),
        stamina: p.mover.stamina.round().clamp(0.0, u16::MAX as f32) as u16,
        focus: p.mover.focus.round().clamp(0.0, u16::MAX as f32) as u16,
        statuses: p
            .mover
            .statuses
            .active()
            .filter_map(|s| {
                Some(StatusWire {
                    status: s.status?.index(),
                    remaining: s.until.wrapping_sub(now),
                    magnitude: s.magnitude,
                    stacks: s.stacks,
                    source: s.source,
                })
            })
            .collect(),
    }
}

pub fn area_state(a: &Area) -> EntityState {
    EntityState {
        id: a.id,
        spawn: SpawnInfo::Area {
            owner: a.owner,
            def: a.ability as u32,
            radius: a.radius().round() as u32,
            harmful: a.def.harmful(),
            ability: a.source,
        },
        pos: quant::quantize_pos3(a.origin.into()),
        yaw: quant::yaw_to_wire(a.dir.y.atan2(a.dir.x).to_degrees()),
        pitch: 900,
        vel: None,
        anim: 0,
        acting: 0,
        health: None,
        flags: flags::ALIVE,
        status: 0,
    }
}

pub fn projectile_state(pr: &Projectile) -> EntityState {
    let dir = pr.vel.normalize_or_zero();
    let yaw = dir.y.atan2(dir.x).to_degrees();
    let pitch = (-dir.z).asin().to_degrees();
    EntityState {
        id: pr.id,
        spawn: SpawnInfo::Projectile {
            owner: pr.owner,
            def: pr.ability as u32,
            input_tick: pr.input_tick,
            ability: pr.source,
        },
        pos: quant::quantize_pos3(pr.pos.into()),
        yaw: quant::yaw_to_wire(yaw),
        pitch: quant::pitch_to_wire(pitch),
        vel: None,
        anim: 0,
        acting: 0,
        health: None,
        flags: flags::ALIVE,
        status: 0,
    }
}

#[cfg(test)]
mod tests {

    /// The cap of main as it stood before the zone on land (9f4b85e5, session.rs 590 to 625),
    /// line for line: the reference a map's cap is held to.
    fn mains_cap(
        snap: &mut Snapshot,
        base: Option<&Snapshot>,
        mut bytes: Vec<u8>,
        mut droppable: Vec<(EntityId, f32)>,
    ) -> (Vec<u8>, u64) {
        let mut oversize_drops = 0;
        droppable.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut drop_iter = droppable.into_iter();
        while bytes.len() > MAX_DATAGRAM_PAYLOAD {
            let excess = bytes.len() - MAX_DATAGRAM_PAYLOAD;
            let mut to_drop = excess / 6 + 1;
            let mut dropped_any = false;
            while to_drop > 0 {
                let Some((id, _)) = drop_iter.next() else {
                    break;
                };
                let idx = snap
                    .entities
                    .iter()
                    .position(|e| e.id == id)
                    .expect("droppable entity is listed");
                match base.and_then(|b| b.find(id)) {
                    Some(rec) => snap.entities[idx] = *rec,
                    None => {
                        snap.entities.remove(idx);
                    }
                }
                oversize_drops += 1;
                to_drop -= 1;
                dropped_any = true;
            }
            if !dropped_any {
                break;
            }
            bytes = snap.encode(base);
        }
        (bytes, oversize_drops)
    }

    /// A body's record at `(x, y)`, facing `yaw` (tenths of a degree).
    fn record(id: u32, x: f32, y: f32, yaw: u16) -> EntityState {
        EntityState {
            id,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: 1,
                aspects: 0,
            },
            pos: quant::quantize_pos3([x, y, 40.0]),
            yaw,
            pitch: 0,
            vel: None,
            anim: 0,
            acting: 0,
            health: None,
            flags: flags::ALIVE,
            status: 0,
        }
    }

    /// A client at the origin (id 1) and a crowd of `n` from id `from`, on rings round it 3,000
    /// units and farther out (so that a record is 17 bytes or more), the first `known` of them
    /// in the baseline at tick 1 where each stood a step away and faced elsewhere: the snapshot
    /// of tick 2 as encoded, its baseline, and what the cap may drop.
    fn a_crowd(
        n: u32,
        from: u32,
        known: u32,
    ) -> (Snapshot, Snapshot, Vec<u8>, Vec<(EntityId, f32)>) {
        let at = |k: u32| {
            let a = k as f32 * 0.37;
            let r = 3000.0 + 40.0 * k as f32;
            (r * a.cos(), r * a.sin(), r)
        };
        let mut base = Snapshot::new(1);
        base.entities.push(record(1, 0.0, 0.0, 0));
        for k in 0..known {
            let (x, y, _) = at(k);
            base.entities.push(record(from + k, x + 8.0, y, 900));
        }
        base.normalize(None);
        let mut snap = Snapshot::new(2);
        snap.baseline_tick = 1;
        snap.entities.push(record(1, 0.0, 0.0, 0));
        let mut droppable = Vec::new();
        for k in 0..n {
            let (x, y, r) = at(k);
            snap.entities.push(record(from + k, x, y, 1800));
            droppable.push((from + k, r));
        }
        snap.normalize(Some(&base));
        let bytes = snap.encode(Some(&base));
        (snap, base, bytes, droppable)
    }

    #[test]
    fn on_a_map_the_cap_drops_as_main_s_did_byte_for_byte() {
        // (crowd, its first id, how many of it the client has): nobody known (the fault F1),
        // everybody known and changed, half and half; ids of one byte and of two.
        for (n, from, known) in [(120, 300, 0), (150, 300, 150), (120, 20, 60), (90, 2, 0)] {
            let (snap, base, bytes, droppable) = a_crowd(n, from, known);
            assert!(
                bytes.len() > MAX_DATAGRAM_PAYLOAD,
                "the crowd is over the cap"
            );
            let mains = {
                let mut snap = snap.clone();
                let out = mains_cap(&mut snap, Some(&base), bytes.clone(), droppable.clone());
                (out, snap.entities)
            };
            let ours = {
                let mut snap = snap.clone();
                let on_map = droppable.iter().map(|&(id, d)| (id, d, false)).collect();
                let out = fit_the_cap(&mut snap, Some(&base), bytes.clone(), on_map, false);
                (out, snap.entities)
            };
            assert_eq!(ours, mains, "crowd {n} from {from}, {known} known");
        }
    }

    #[test]
    fn on_land_the_cap_sends_what_fits_of_a_crowd_the_client_never_had() {
        // 120 bodies the client never had: main's arithmetic (a map's) leaves out every one,
        // the land's sends the nearest that fit.
        let (snap, base, bytes, droppable) = a_crowd(120, 300, 0);
        let kept = |land: bool| {
            let mut snap = snap.clone();
            let d = droppable.iter().map(|&(id, d)| (id, d, false)).collect();
            let (out, _) = fit_the_cap(&mut snap, Some(&base), bytes.clone(), d, land);
            assert!(out.len() <= MAX_DATAGRAM_PAYLOAD);
            snap.entities.len() - 1
        };
        assert_eq!(kept(false), 0, "on a map, as on main: nobody");
        assert!(kept(true) >= 50, "on land: {} of 120", kept(true));
    }
    use super::*;

    #[test]
    fn a_request_the_zone_refused_itself_does_not_cost_the_second() {
        let gap = Duration::from_secs(1);
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let mut gate = RequestGate::default();
        // Told to walk up to the stall: the hub was never asked, and the next request
        // (a moment later, at the counter) passes.
        assert!(gate.begin(t0, gap));
        gate.cancel();
        assert!(gate.begin(at(100), gap));
        // That one went to the hub: its second counts, whatever is cancelled after it.
        assert!(gate.end());
        assert!(!gate.begin(at(600), gap));
        gate.cancel();
        assert!(!gate.begin(at(900), gap));
        assert!(gate.begin(at(1100), gap));
        // Cancelled after one that counted: the earlier second still stands.
        gate.cancel();
        assert!(!gate.begin(at(1099), gap));
        // An answer nobody is waiting for any more is known as such.
        assert!(!gate.end());
    }

    #[test]
    fn a_flood_of_requests_reaches_the_hub_once_per_gap() {
        let gap = Duration::from_secs(1);
        let t0 = Instant::now();
        let mut gate = RequestGate::default();
        assert!(gate.begin(t0, gap));
        // In flight: nothing else passes, however long it takes.
        assert!(!gate.begin(t0, gap));
        assert!(!gate.begin(t0 + Duration::from_secs(5), gap));
        gate.end();
        // Answered at once: the next one still waits out the gap.
        assert!(!gate.begin(t0 + Duration::from_millis(999), gap));
        assert!(gate.begin(t0 + gap, gap));
        // A thousand messages in the following second: none passes.
        let passed = (0..1000)
            .filter(|i| {
                gate.end();
                gate.begin(t0 + gap + Duration::from_micros(999 * i), gap)
            })
            .count();
        assert_eq!(passed, 0);
    }
}
