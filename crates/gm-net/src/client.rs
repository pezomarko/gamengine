//! Client-side netcode shared by `gm-client` and `gm-bot` (PROTOCOL.md 7): prediction ring,
//! reconciliation, reconstructed snapshot store, interpolation tracks and input datagrams.
//! Pure state machine: no sockets, no clocks. The caller feeds ticks and datagrams.

use std::collections::{BTreeMap, VecDeque};

use glam::Vec3;
use gm_core::build::Sheet;
use gm_core::collide::{Aabb, Composite};
use gm_core::fixture::{FixtureWorld, Fixtures, Now};
use gm_core::matrix::Derived;
use gm_core::sim::{
    Action, Company, GuardState, Input, Mover, Nearby, other_side, step_mover, tick_delta,
};
use gm_core::status::{StatusSlot, Statuses};
use gm_core::tick::{TickRate, ms_ticks};
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::{EntityId, Status};

use crate::NetError;
use crate::input::{InputDatagram, InputFrame, MAX_FRAMES};
use crate::quant;
use crate::snapshot::{EntityKind, EntityState, OwnState, Snapshot, SpawnInfo, flags};

pub const PREDICTION_RING: usize = 128;
pub const SNAPSHOT_RING: usize = 64;
/// Reconciliation tolerances (PROTOCOL.md 7.2).
pub const POS_TOLERANCE: f32 = 2.0;
/// Stamina and focus come in whole points, rounded: the zone has no more and no less than
/// this beside its word.
const POOL_ROUNDING: f32 = 0.5;
/// Further from the word than this a pool was changed by something the prediction did not
/// know of (a blocked blow): it is put to the word and the frames since are replayed.
const POOL_TOLERANCE: f32 = 1.5;
/// So many points of corrections one way are no rounding: the forecast of what the zone
/// alone gives (`zone_gives`) is wrong.
const GIFT_ASTRAY: f32 = 0.75;
/// A rest that gives more than was forecast began to deepen earlier than was thought: by
/// this much at a time.
const DEEPER_MS: u32 = 1250;
pub const VEL_TOLERANCE: f32 = 16.0;
/// Interpolation delay (PROTOCOL.md 7.3).
/// The own clock and the zone's (PROTOCOL.md 7.1). The margin a snapshot tells is 1 while
/// the own frames come in time, one in reserve; this many, still there after a second of
/// snapshots, is a frame more than the zone needs (and where its own drain begins, which
/// costs a credit): the clock waits for what is over `MARGIN_KEPT`.
pub const MARGIN_HELD: i32 = 3;
pub const MARGIN_KEPT: i32 = 2;
/// How far past where its frames come in time the own clock is put when they came for
/// numbers the zone had lived (PROTOCOL.md 7.1): the zone waited `SILENCE_TICKS` before it
/// lived the body's ticks itself and has as many credits to make them up with; two fewer,
/// so that the first frames after the jump find a credit each.
pub const MADE_UP: u32 = gm_core::sim::SILENCE_TICKS as u32 - 2;
/// The most numbers one jump of the own clock is predicted through with idle frames; what
/// is past them the next snapshot puts right.
pub const JUMP_PREDICTED: u32 = 64;

pub const BASE_DELAY_TICKS: u32 = 6;
pub const MAX_DELAY_TICKS: u32 = 13;

/// The interpolation delay floor at `rate`. The constants above are ticks of the combat
/// rate; another rate keeps the same time, not the same count (six ticks are 94 ms at 64 Hz
/// and would be 300 ms in a 20 Hz town), and never less than two ticks, since interpolation
/// needs a snapshot on each side.
pub fn base_delay(rate: TickRate) -> u32 {
    (BASE_DELAY_TICKS * rate.hz())
        .div_ceil(TickRate::COMBAT.hz())
        .max(2)
}

/// The most the delay grows to under loss, at `rate`.
pub fn max_delay(rate: TickRate) -> u32 {
    (MAX_DELAY_TICKS * rate.hz())
        .div_ceil(TickRate::COMBAT.hz())
        .max(base_delay(rate) + 2)
}
const TRACK_SAMPLES: usize = 64;
/// How much farther off than it is here the zone may have a body when it picks its band: the
/// own body is predicted, the other's place may be the baseline's.
const BAND_DOUBT: f32 = 128.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClientStats {
    pub inputs_sent: u64,
    pub snapshots: u64,
    pub stale_snapshots: u64,
    pub unknown_baseline: u64,
    pub decode_errors: u64,
    /// Reconciliations above tolerance after the initial sync (any cause).
    pub corrections: u64,
    /// Corrections with no visible cause: no health, status or guard change, no death or
    /// respawn, no body within blocking distance, no positional ability, and a real position
    /// disagreement. These are the ones that indicate a prediction bug.
    pub corrections_unexplained: u64,
    /// Corrections where only the velocity disagreed: wall contact resolved on the server a
    /// frame earlier or later than on the client because of the quarter-unit rounding.
    pub corrections_velocity_only: u64,
    pub max_correction: f32,
    pub gaps: u64,
    pub max_gap: u32,
    pub predicted_ticks: u64,
    pub replayed_ticks: u64,
    /// The own clock put forward to the zone's (PROTOCOL.md 7.1): after a hidden tab or a
    /// long hitch, when the zone had lived the body's ticks itself.
    pub clock_jumps: u64,
    /// Ticks the own clock was asked to wait, a fast clock's (`ClientState::take_slip`).
    pub clock_slips: u64,
}

/// An entity's record at a server tick.
pub type Told = (u32, EntityState);

/// Samples of one other entity (PROTOCOL.md 7.3): the record at each tick it changed on the
/// wire, never the carry-forward of a tick its distance band skipped. Interpolating between
/// two real updates is what makes a far body glide; between a real update and its five
/// carried copies it would stand for five ticks and cross the whole gap in one.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub samples: VecDeque<Told>,
    /// The newest server tick whose table held the entity, changed or not. A body standing
    /// still gets no samples, and this is what keeps it shown.
    pub seen: u32,
    /// Server tick at which the entity was removed for us (leaves at render time).
    pub removed_at: Option<u32>,
}

impl Track {
    /// The newest sample at or before `t`, and the oldest after it.
    fn around(&self, t: f64) -> (Option<&Told>, Option<&Told>) {
        let after = self.samples.partition_point(|s| s.0 as f64 <= t);
        let before = after.checked_sub(1).and_then(|i| self.samples.get(i));
        (before, self.samples.get(after))
    }

    /// Where the entity is at `t`, between the samples round it.
    fn place(&self, t: f64) -> Option<Vec3> {
        let at = |s: &EntityState| Vec3::from(quant::dequantize_pos3(s.pos));
        match self.around(t) {
            // (A body the zone put somewhere else is there at once, not on its way there.)
            (Some((_, a)), Some((_, b))) if put_between(a, b) => Some(at(a)),
            (Some((ta, a)), Some((tb, b))) => Some(at(a).lerp(at(b), share(*ta, *tb, t))),
            (Some((_, s)), None) | (None, Some((_, s))) => Some(at(s)),
            (None, None) => None,
        }
    }
}

/// Whether the zone put the body somewhere else between two of its records (docs/SCENES.md
/// 4.4): the bit is a parity, so a record its distance band left out loses nothing.
fn put_between(a: &EntityState, b: &EntityState) -> bool {
    (a.flags ^ b.flags) & flags::PLACED != 0
}

/// How far `t` is from tick `a` to tick `b`, 0 to 1.
fn share(a: u32, b: u32, t: f64) -> f32 {
    ((t - a as f64) / (b as f64 - a as f64).max(1.0)).clamp(0.0, 1.0) as f32
}

/// The tick others are shown at, from one frame to the next (PROTOCOL.md 7.3). What
/// [`ClientState::wanted_tick`] says steps: a snapshot is read up to a frame after it came,
/// it comes early or late by what the line and the zone's own clock wander, and the delay
/// itself is grown and shrunk by whole ticks. Shown as it is said, every body jumped by as
/// much as often as a snapshot came, twenty times a second in a town. Here time runs at the
/// frames' own pace, a little faster or slower until it is where it should be.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shown {
    tick: Option<f64>,
}

/// An error in the shown tick is made good over this long,
const SHOWN_SECS: f64 = 0.5;
/// at a pace no further from the true one than this share of it,
const SHOWN_PACE: f64 = 0.25;
/// and one longer than this at once: the line was away, there is nothing to glide over.
const SHOWN_RESET_SECS: f64 = 0.25;

impl Shown {
    /// The tick to show `secs` after the last call, where the client's word for it is
    /// `want` and the newest snapshot is of `newest`: never past it, since nothing is known
    /// of a body there.
    pub fn after(&mut self, secs: f32, want: f64, newest: u32, rate: TickRate) -> f64 {
        let hz = rate.hz() as f64;
        let t = match self.tick {
            Some(t) => {
                let passed = secs as f64 * hz;
                let off = want - (t + passed);
                if off.abs() > SHOWN_RESET_SECS * hz {
                    want
                } else {
                    let pace = (off / hz / SHOWN_SECS).clamp(-SHOWN_PACE, SHOWN_PACE);
                    t + passed * (1.0 + pace)
                }
            }
            None => want,
        };
        let t = t.min(newest as f64);
        self.tick = Some(t);
        t
    }
}

/// Half of the time a body's travel is read over ([`ClientState::travel`]): a little under
/// the interpolation delay, so that both ends are known.
const TRAVEL_SECS: f64 = 0.09;
/// A body that went faster than this was put there, and did not travel.
const TRAVEL_MOST: f32 = 2000.0;

/// An interpolated view of another entity: its place and angles between two samples, the
/// rest of it as the sample the render tick has reached says (`ClientState::others_at`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderEntity {
    pub id: EntityId,
    pub kind: EntityKind,
    pub spawn: SpawnInfo,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub anim: u8,
    /// The ability the stance belongs to (`AbilityId`; 0: none).
    pub acting: u16,
    pub flags: u16,
    /// Active statuses, a bit per `Status` index.
    pub status: u32,
    /// Health, for the bodies whose health the zone sends: the own party and creatures.
    pub health: Option<u16>,
    /// Velocity as the two snapshots around the render time show it.
    pub vel: Vec3,
}

impl RenderEntity {
    pub fn alive(&self) -> bool {
        self.flags & flags::ALIVE != 0
    }

    pub fn team(&self) -> u8 {
        match self.spawn {
            SpawnInfo::Player { team, .. } => team,
            _ => 0,
        }
    }

    pub fn has_status(&self, s: Status) -> bool {
        self.status & (1 << s.index()) != 0
    }
}

pub struct ClientState {
    pub my_id: EntityId,
    pub rate: TickRate,
    /// The own character (kit and derived stats), from `FromZone::Content`.
    pub sheet: Sheet,
    /// Client input tick counter.
    pub tick: u32,
    pub mover: Mover,
    ring: VecDeque<(u32, Input, Mover)>,
    /// The own rest is forecast to deepen (SKILLS.md 2.1) as one that nothing disturbs
    /// since its start or this frame tick, whichever came later. The zone alone knows who
    /// of the party rests and who fought whom: where its word differs, this moves.
    calm_from: u32,
    /// The ground is taken for friendly (SKILLS.md 2.2): a zone at the town's rate is,
    /// unless its keeper said otherwise, and no other; the zone's words put it right.
    soothed: bool,
    /// What the zone's words have put right of the own ST and MP, points, since the body
    /// began or ended a rest, which is `rested`.
    astray: [f32; 2],
    rested: bool,
    frames: VecDeque<InputFrame>,
    snapshots: VecDeque<Snapshot>,
    pub newest_tick: u32,
    pub last_acked_input: u32,
    tracks: BTreeMap<EntityId, Track>,
    gap_ticks: VecDeque<u32>,
    pub delay_ticks: u32,
    last_shrink: u32,
    pub own_health: i32,
    pub own_alive: bool,
    pub own_anim: u8,
    /// The own animation state of every snapshot since this was last taken, in order,
    /// with the snapshot's server tick: what the zone said the body did, and when (a
    /// client that reads it once a frame would miss a state between two snapshots of one
    /// frame, and would time a state by its frames rather than the zone's clock).
    pub own_anims: Vec<(u32, u8)>,
    pub stats: ClientStats,
    synced: bool,
    /// The own companions (`FromZone::Squad`): bodies the own one walks through.
    squad: Vec<EntityId>,
    unhurt: Vec<EntityId>,
    /// The rooms shut to the own body (START.md 5, "In order"): walls to it alone, here as
    /// in the zone.
    wards: Vec<Aabb>,
    /// The doors and chests of the map as the zone told them (START.md 5, "Doors"): solid
    /// to the prediction at the ticks they are to the zone's movers.
    fixtures: Fixtures,
    /// The yaw the zone last put the own body down with, until it is taken.
    placed_yaw: Option<f32>,
    /// A scene holds the own body (docs/SCENES.md 4.4): the zone consumes its frames and
    /// runs none, so the prediction runs none, and the frames sent are neutral and carry
    /// the facing the zone gave the body.
    held: bool,
    /// Server tick until which corrections count as explained by a hit, death or respawn.
    explained_until: u32,
    /// Actions the local prediction produced this tick (for cosmetic previews).
    pub actions: Vec<Action>,
    /// The own clock's keeping (PROTOCOL.md 7.1).
    clock: Clock,
}

/// What the own clock is kept to the zone's by (PROTOCOL.md 7.1): the zone lives a body's
/// numbers in order, one a tick of its own, and tells with every snapshot how far the
/// newest number it has from this client is past the body's clock.
#[derive(Clone, Copy, Debug, Default)]
struct Clock {
    /// The newest own number the zone had, as the last snapshot told it.
    newest: Option<u32>,
    /// The own tick at the last change of the clock: what a snapshot says of numbers up
    /// to it is of the clock before.
    changed_at: u32,
    /// The own numbers on the way, there and back, when the frames came in time: the own
    /// tick less the newest number the zone had.
    flight: u32,
    /// A frame was made since the last snapshot.
    ticked: bool,
    /// The least margin of the snapshots counted, and how many.
    least: i32,
    counted: u32,
    /// Ticks the caller is to wait before its next frame.
    slip: u32,
    /// The zone's clock for the body, where the newest snapshot had it at or past the
    /// own: the next frame is made from there.
    passed: Option<u32>,
    /// Ticks of the caller's time that no frame was made for, not yet skipped.
    lost: u32,
}

/// The world hull a body's record says it is in: crouched or standing (MODES.md 3.5).
fn hull_of(bits: u16) -> Hull {
    if bits & flags::CROUCHED != 0 {
        Hull::Crouch
    } else {
        Hull::Player
    }
}

/// Whether a predicted pool is another than the zone's whole points say.
fn pool_differs(predicted: f32, word: u16) -> bool {
    (word as f32 - predicted).abs() > POOL_TOLERANCE
}

fn later(a: u32, b: u32) -> u32 {
    if tick_delta(a, b) > 0 { a } else { b }
}

/// What the zone alone gives of ST and MP in frame `now`, beside what `step_mover` does, as
/// the client forecasts it: the zone's `Player::rest`. A rest's depth (SKILLS.md 2.1), or
/// what friendly ground gives a body that does not rest (2.2, `ClientState::soothed`).
fn zone_gives(m: &mut Mover, d: &Derived, (calm_from, soothed): (u32, bool), now: u32, dt: f32) {
    let rests = m.rests_from(dt).filter(|from| tick_delta(now, *from) >= 0);
    let Some(rests) = rests else {
        if soothed && tick_delta(now, calm_from) >= 0 {
            m.soothe(d, now, dt);
        }
        return;
    };
    let shared = tick_delta(now, later(calm_from, rests)) + 1;
    if shared > 0 {
        m.deepen(d, gm_core::sim::deep_rest(shared as f32 * dt), now, dt);
    }
}

impl ClientState {
    pub fn new(my_id: EntityId, rate: TickRate, sheet: Sheet) -> ClientState {
        let mover = Mover::spawn(Vec3::ZERO, 0.0, &sheet);
        ClientState {
            my_id,
            rate,
            sheet,
            tick: 0,
            mover,
            ring: VecDeque::with_capacity(PREDICTION_RING),
            calm_from: 0,
            soothed: rate == TickRate::TOWN,
            astray: [0.0; 2],
            rested: false,
            frames: VecDeque::with_capacity(MAX_FRAMES),
            snapshots: VecDeque::with_capacity(SNAPSHOT_RING),
            newest_tick: 0,
            last_acked_input: 0,
            tracks: BTreeMap::new(),
            gap_ticks: VecDeque::new(),
            delay_ticks: base_delay(rate),
            last_shrink: 0,
            own_health: 0,
            own_alive: false,
            own_anim: 0,
            own_anims: Vec::new(),
            stats: ClientStats::default(),
            synced: false,
            squad: Vec::new(),
            unhurt: Vec::new(),
            wards: Vec::new(),
            fixtures: Fixtures::default(),
            placed_yaw: None,
            held: false,
            explained_until: 0,
            actions: Vec::new(),
            clock: Clock::default(),
        }
    }

    pub fn synced(&self) -> bool {
        self.synced
    }

    /// The way the zone faced the own body when it put it somewhere: at the first snapshot
    /// (a login, a travel, a reconnect) and at a respawn. Once each; `None` between. The
    /// zone turns the body by the input frames, so it is the zone's own word only while no
    /// frame was sent before the first snapshot.
    pub fn take_placed_yaw(&mut self) -> Option<f32> {
        self.placed_yaw.take()
    }

    /// A scene holds the own body, or has let it go: said by whoever reads the zone's
    /// `Scene` and `SceneEnd`; the own record's `STAGED` says it too, a snapshot later.
    pub fn hold(&mut self, held: bool) {
        self.held = held;
    }

    /// Whether a scene holds the own body.
    pub fn held(&self) -> bool {
        self.held
    }

    /// The own squad as the zone last told it: the zone lets a commander and its companions
    /// walk through each other (PROTOCOL.md 7.5), and the prediction must do the same.
    pub fn set_squad(&mut self, ids: impl IntoIterator<Item = EntityId>) {
        self.squad = ids.into_iter().collect();
    }

    pub fn set_unhurt(&mut self, ids: impl IntoIterator<Item = EntityId>) {
        self.unhurt = ids.into_iter().collect();
    }

    pub fn is_unhurt(&self, id: EntityId) -> bool {
        self.unhurt.contains(&id)
    }

    pub fn is_enemy(&self, id: EntityId, team: u8) -> bool {
        !self.is_unhurt(id) && other_side((self.sheet.team, 0), (team, 0))
    }

    /// The rooms of the map shut to the own body (`gm_bsp::shut_rooms`, from the journey the
    /// zone told): the zone's mover meets the same boxes, so the prediction must.
    pub fn set_wards(&mut self, wards: Vec<Aabb>) {
        self.wards = wards;
    }

    /// The shut room the own body is nearest to, an index into what `set_wards` was given,
    /// and how far its edge is; `None` with nothing shut.
    pub fn nearest_ward(&self) -> Option<(usize, f32)> {
        let own = self.mover.aabb();
        let gaps = self.wards.iter().map(|w| own.gap(w)).enumerate();
        gaps.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The fixtures of the map the body is on, in their first states.
    pub fn set_fixtures(&mut self, fixtures: Fixtures) {
        self.fixtures = fixtures;
    }

    /// `FromZone::Fixtures`: all of them, as they are.
    pub fn on_fixtures(&mut self, all: &[Now]) {
        self.fixtures.put_all(all, self.zone_tick());
    }

    /// `FromZone::Fixture`: one changed, or begins to.
    pub fn on_fixture(&mut self, fixture: usize, now: Now) {
        self.fixtures.put(fixture, now, self.zone_tick());
    }

    pub fn fixtures(&self) -> &Fixtures {
        &self.fixtures
    }

    /// The tick of the zone's that runs the newest own frame, as far as is known here: a
    /// frame a tick from the one the newest snapshot had run. A motion is told as it
    /// begins, so the prediction knows the tick at which a door stops being a wall before
    /// it comes, and meets the zone's own wall on either side of it.
    pub fn zone_tick(&self) -> u32 {
        self.zone_tick_of(self.tick)
    }

    fn zone_tick_of(&self, frame: u32) -> u32 {
        if self.last_acked_input == 0 {
            return self.newest_tick;
        }
        let ahead = tick_delta(frame, self.last_acked_input);
        self.newest_tick.wrapping_add_signed(ahead)
    }

    /// Switch to a new build (a respec took effect at the respawn). Only the sheet changes:
    /// the respawn snapshot resets the pools and the ring replays against the new numbers.
    /// Dropping the ring here would re-synchronise a round trip behind the server.
    pub fn set_sheet(&mut self, sheet: Sheet) {
        self.sheet = sheet;
    }

    /// What the own body wears, or its build, changed where it stands (GEAR.md 2, MATRIX.md
    /// 25): the zone's body was rearmed for the new kit, and so is the prediction, with
    /// every frame of it still in flight. A frame's state names abilities by the kit's
    /// slots (the chain, the script, the cooldowns), and the next snapshot replays from one
    /// of them: left with the old kit's slots, it brought them back under the new kit.
    pub fn rearm(&mut self, sheet: Sheet) {
        let was = std::mem::replace(&mut self.sheet, sheet);
        self.mover.rearm(&was.kit, &self.sheet, self.tick);
        for (tick, _, mover) in &mut self.ring {
            mover.rearm(&was.kit, &self.sheet, *tick);
        }
    }

    /// Server tick the client displays for other entities, `extra_ticks` past the newest
    /// snapshot (the caller's sub-tick progress since it arrived, at most about one tick).
    pub fn render_tick(&self, extra_ticks: f32) -> f32 {
        self.wanted_tick(extra_ticks) as f32
    }

    /// [`Self::render_tick`] as a client that draws reads it, through a [`Shown`], which does
    /// not jump when a snapshot comes early or late. (A double: a zone's ticks are counted
    /// from its start, and after a day a single has only half ticks left for them.)
    pub fn wanted_tick(&self, extra_ticks: f32) -> f64 {
        if self.newest_tick == 0 {
            return 0.0;
        }
        self.newest_tick as f64 + extra_ticks.clamp(0.0, 1.5) as f64 - self.delay_ticks as f64
    }

    /// `view_tick` for the next input datagram (PROTOCOL.md 4).
    pub fn view_tick(&self) -> u32 {
        let t = self.wanted_tick(0.0);
        if t < 1.0 { 0 } else { t.floor() as u32 }
    }

    /// Advance the own entity by one client tick and build the input datagram to send.
    /// Prediction runs on the **dequantized wire input**, exactly what the server will run
    /// (PROTOCOL.md 2); predicting with the raw float yaw drifts about a unit every few seconds.
    pub fn local_tick(&mut self, world: &dyn CollisionWorld, input: Input) -> InputDatagram {
        // Held by a scene: whatever is pressed, the frame is neutral and looks the way the
        // zone turned the body, so that the first frames the zone runs again after the
        // scene (those sent before its end was known) move and turn nothing.
        let input = if self.held {
            Input {
                yaw: self.mover.yaw,
                pitch: self.mover.pitch,
                ..Input::default()
            }
        } else {
            input
        };
        let frame = InputFrame::from_sim(&input);
        let input = frame.to_sim();
        self.actions.clear();
        self.catch_up(world);
        self.step_own(world, input);
        self.clock.ticked = true;
        self.stats.predicted_ticks += 1;
        self.frames.push_back(frame);
        while self.frames.len() > MAX_FRAMES {
            self.frames.pop_front();
        }
        let first = self.tick.wrapping_sub(self.frames.len() as u32 - 1);
        let mut d = InputDatagram::new(self.newest_tick, self.view_tick(), first);
        for f in &self.frames {
            d.push(*f);
        }
        self.stats.inputs_sent += 1;
        d
    }

    /// The own entity's next number, lived with `input`: the prediction's step and its
    /// place in the ring. What `local_tick` makes a frame of, and what a jump of the clock
    /// lives with idle frames (`skip`).
    fn step_own(&mut self, world: &dyn CollisionWorld, input: Input) {
        self.tick = self.tick.wrapping_add(1);
        if self.tick == 0 {
            // Tick 0 means "none" on the wire; skip it and start a fresh consecutive run of
            // frames so the datagram's `first_tick + i` labelling stays exact across the wrap.
            self.tick = 1;
            self.frames.clear();
        }
        let dt = self.rate.dt();
        let solids = self.solids();
        let shut = self.fixtures.solids_at(self.zone_tick());
        let composite = Composite {
            world: &FixtureWorld {
                base: world,
                solids: &shut,
            },
            solids: &solids,
            own: Some(self.mover.aabb()),
            wards: &self.wards,
        };
        if self.held {
            self.mover.buttons_prev = input.buttons;
        } else if self.own_alive || !self.synced {
            let nearby = self.latest_nearby();
            step_mover(
                &composite,
                &self.sheet,
                &mut self.mover,
                &input,
                self.tick,
                dt,
                Company {
                    bodies: &nearby,
                    team: self.sheet.team,
                    party: 0,
                    camera_frames: true,
                },
                &mut self.actions,
            );
            let calm = (self.calm_from, self.soothed);
            zone_gives(&mut self.mover, &self.sheet.derived, calm, self.tick, dt);
        } else {
            self.mover.yaw = input.yaw;
            self.mover.pitch = input.pitch;
            self.mover.buttons_prev = input.buttons;
        }
        self.ring.push_back((self.tick, input, self.mover));
        while self.ring.len() > PREDICTION_RING {
            self.ring.pop_front();
        }
    }

    /// The own clock goes `numbers` forward without a frame for them (PROTOCOL.md 7.1):
    /// the zone lives a number no frame came for with an idle one, and so does the
    /// prediction, for as many as `JUMP_PREDICTED`. The frames sent begin anew after it.
    fn skip(&mut self, world: &dyn CollisionWorld, numbers: u32) {
        let lived = numbers.min(JUMP_PREDICTED);
        self.tick = self.tick.wrapping_add(numbers - lived);
        let actions = std::mem::take(&mut self.actions);
        for _ in 0..lived {
            self.step_own(world, self.mover.idle_input());
        }
        self.actions = actions;
        self.frames.clear();
        self.clock.changed_at = self.tick;
        self.clock.least = i32::MAX;
        self.clock.counted = 0;
        self.stats.clock_jumps += 1;
        // What the zone lived in the client's place comes back as corrections that are
        // explained, until the first frames made after the jump are answered.
        let answered = 2 * self.clock.flight + 16;
        self.explained_until = self.newest_tick.wrapping_add(answered);
    }

    /// Time went by that no frame was made for (PROTOCOL.md 7.1): a hitch or a hidden
    /// tab, `ticks` over what the caller still makes frames for. The zone waits no longer
    /// than `SILENCE_TICKS` for a body's frames and lives its numbers idle from then on,
    /// so the frames made now are numbered after the time lost, and the client says so
    /// before the zone's word of it could come: the numbers in between are skipped before
    /// the next frame, lived idle here as they are there.
    pub fn lost(&mut self, ticks: u32) {
        if self.tick != 0 {
            self.clock.lost = self.clock.lost.saturating_add(ticks);
        }
    }

    /// The own clock put forward before a frame is made (PROTOCOL.md 7.1). Where a
    /// snapshot had the zone's clock past the own, to the zone's: as far ahead of it as
    /// the own frames in flight were, and one (the zone's word is of all the time lost
    /// but the way there and back). Else by the time the caller lost. No further: the
    /// zone waited `SILENCE_TICKS` before it lived the body's ticks itself, and a client
    /// back from a hitch makes as many frames at once for the time it lost (gm-client's
    /// eight a frame), which are those.
    fn catch_up(&mut self, world: &dyn CollisionWorld) {
        let lost = std::mem::take(&mut self.clock.lost);
        match self.clock.passed.take() {
            Some(passed) if tick_delta(passed, self.tick) > 0 => {
                self.tick = passed;
                self.skip(world, self.clock.flight + 1);
            }
            _ if lost > 0 => self.skip(world, lost),
            _ => {}
        }
    }

    /// Ticks to wait before the next frame is made, once: a clock that runs faster than
    /// the zone's has more frames waiting there than the zone needs (PROTOCOL.md 7.1),
    /// and whoever calls `local_tick` by a clock puts that clock back by as many ticks.
    /// Not taken, the frames wait at the zone as they did before v60.
    pub fn take_slip(&mut self) -> u32 {
        std::mem::take(&mut self.clock.slip)
    }

    /// The own clock kept to the zone's (PROTOCOL.md 7.1), with a snapshot's
    /// `last_input_tick` and its frames to spare.
    fn keep_time(&mut self, world: &dyn CollisionWorld, last_input_tick: u32, spare: i8) {
        let ticked = std::mem::take(&mut self.clock.ticked);
        if last_input_tick == 0 {
            return;
        }
        // The zone has lived past the own clock (a hidden tab, a long hitch): every frame
        // made now would be for a number that is over. The next frame is made from the
        // zone's clock (`catch_up`): the newest snapshot's, when several came at once.
        if tick_delta(last_input_tick, self.tick) > 0 {
            self.clock.passed = Some(last_input_tick);
            self.clock.newest = None;
            return;
        }
        if spare == i8::MIN || spare == i8::MAX {
            self.clock.newest = None;
            return;
        }
        let margin = spare as i32 + 1;
        let newest = last_input_tick.wrapping_add_signed(margin);
        let fresh = self
            .clock
            .newest
            .is_some_and(|was| tick_delta(newest, was) > 0)
            && tick_delta(newest, self.clock.changed_at) > 0;
        self.clock.newest = Some(newest);
        if !fresh {
            return;
        }
        if margin <= 0 {
            // Frames made after the clock was last changed come for numbers the zone has
            // lived: the clock is behind by that much, and by what the zone can make up.
            self.skip(world, (1 - margin) as u32 + MADE_UP);
            return;
        }
        if ticked {
            self.clock.flight = tick_delta(self.tick, newest).max(0) as u32;
        }
        self.clock.least = self.clock.least.min(margin);
        self.clock.counted += 1;
        if self.clock.counted >= self.rate.hz() {
            if self.clock.least >= MARGIN_HELD {
                let slip = (self.clock.least - MARGIN_KEPT) as u32;
                self.clock.slip += slip;
                self.stats.clock_slips += slip as u64;
                self.clock.changed_at = self.tick;
            }
            self.clock.least = i32::MAX;
            self.clock.counted = 0;
        }
    }

    /// Decode a snapshot datagram, store it, reconcile the own entity, update tracks.
    pub fn on_snapshot(
        &mut self,
        world: &dyn CollisionWorld,
        bytes: &[u8],
    ) -> Result<(), NetError> {
        let snap = match Snapshot::decode(bytes, |t| {
            self.snapshots.iter().find(|s| s.server_tick == t)
        }) {
            Ok(s) => s,
            Err(NetError::UnknownBaseline(t)) => {
                self.stats.unknown_baseline += 1;
                return Err(NetError::UnknownBaseline(t));
            }
            Err(e) => {
                self.stats.decode_errors += 1;
                return Err(e);
            }
        };
        if self.newest_tick != 0 && tick_delta(snap.server_tick, self.newest_tick) <= 0 {
            self.stats.stale_snapshots += 1;
            return Ok(());
        }
        self.stats.snapshots += 1;
        if self.newest_tick != 0 {
            let gap = tick_delta(snap.server_tick, self.newest_tick) - 1;
            if gap > 0 {
                self.stats.gaps += 1;
                self.stats.max_gap = self.stats.max_gap.max(gap as u32);
                self.gap_ticks.push_back(snap.server_tick);
            }
        }
        self.newest_tick = snap.server_tick;
        self.adapt_delay();

        let my_eye = self.mover.eye();
        let base = self
            .snapshots
            .iter()
            .find(|s| s.server_tick == snap.baseline_tick);
        for e in &snap.entities {
            if e.id == self.my_id {
                continue;
            }
            let track = self.tracks.entry(e.id).or_default();
            track.removed_at = None;
            let seen_before = std::mem::replace(&mut track.seen, snap.server_tick);
            // A record that is the baseline's own was not on the wire. It says how the body
            // is now if its band lists it this tick; else it says nothing, and is older
            // than what is known: the baseline is what was acked, some ticks ago.
            let carried = base.and_then(|b| b.find(e.id)).is_some_and(|b| b == e);
            let listed = || {
                let dist = (Vec3::from(quant::dequantize_pos3(e.pos)) - my_eye).length();
                crate::bands::band_scheduled(self.rate, snap.server_tick, e.id, dist + BAND_DOUBT)
            };
            if carried && !track.samples.is_empty() && !listed() {
                continue;
            }
            match track.samples.back() {
                // Carried forward, or truly unchanged: either way nothing new is known.
                Some(&(_, last)) if last == *e => {}
                Some(&(t_last, last)) => {
                    // The first change in a while. The body was where it was through the
                    // last tick its band listed it, which is at most one interval back:
                    // a rest sample there makes the move start late and slow rather than
                    // snap to where it already is. (No later than a snapshot that said so:
                    // a tick that was lost on the way is not a tick of rest, and a runner
                    // stood for it.)
                    let dist = (Vec3::from(quant::dequantize_pos3(last.pos)) - my_eye).length();
                    let interval = crate::bands::band_interval(self.rate, dist + BAND_DOUBT);
                    let listed = snap.server_tick.wrapping_sub(interval);
                    let rest = if tick_delta(listed, seen_before) > 0 {
                        seen_before
                    } else {
                        listed
                    };
                    if tick_delta(rest, t_last) > 0 {
                        track.samples.push_back((rest, last));
                    }
                    track.samples.push_back((snap.server_tick, *e));
                }
                None => track.samples.push_back((snap.server_tick, *e)),
            }
            while track.samples.len() > TRACK_SAMPLES {
                track.samples.pop_front();
            }
        }
        for &id in &snap.removed {
            if let Some(track) = self.tracks.get_mut(&id) {
                track.removed_at = Some(snap.server_tick);
            }
        }
        if let Some(own) = snap.find(self.my_id) {
            let own = *own;
            let own_state = snap.own.clone();
            self.reconcile(
                world,
                snap.server_tick,
                snap.last_input_tick,
                &own,
                &own_state,
            );
            self.keep_time(world, snap.last_input_tick, snap.input_spare);
        }
        self.snapshots.push_back(snap);
        while self.snapshots.len() > SNAPSHOT_RING {
            self.snapshots.pop_front();
        }
        Ok(())
    }

    fn adapt_delay(&mut self) {
        let hz = self.rate.hz();
        while self
            .gap_ticks
            .front()
            .is_some_and(|&t| tick_delta(self.newest_tick, t) > hz as i32)
        {
            self.gap_ticks.pop_front();
        }
        let target =
            (base_delay(self.rate) + self.gap_ticks.len() as u32).min(max_delay(self.rate));
        if target > self.delay_ticks {
            self.delay_ticks = target;
            self.last_shrink = self.newest_tick;
        } else if self.delay_ticks > target
            && tick_delta(self.newest_tick, self.last_shrink) >= hz as i32
        {
            self.delay_ticks -= 1;
            self.last_shrink = self.newest_tick;
        }
    }

    fn reconcile(
        &mut self,
        world: &dyn CollisionWorld,
        server_tick: u32,
        last_input_tick: u32,
        own: &EntityState,
        own_state: &OwnState,
    ) {
        let was_alive = self.own_alive;
        let prev_health = self.own_health;
        self.own_health = own.health.map_or(self.own_health, |h| h as i32);
        if self.own_health < prev_health && self.synced {
            // Hurt: no rest deepens for `REST_MS`, and then from its start.
            let quiet = ms_ticks(gm_core::sim::REST_MS, self.rate.dt());
            self.calm_from = last_input_tick.wrapping_add(quiet);
        }
        self.own_alive = own.flags & flags::ALIVE != 0;
        self.own_anim = own.anim;
        if self.own_anims.len() < 64 {
            self.own_anims.push((server_tick, own.anim));
        }
        let respawned = !was_alive && self.own_alive && self.synced;
        if respawned || !self.synced {
            self.placed_yaw = Some(quant::wire_to_yaw(own.yaw));
        }
        // A scene's (docs/SCENES.md 4.4): the own record says whether the zone holds the
        // body. Held, its place and its facing are the zone's (told as a placed yaw each
        // time the zone turns it), and what the prediction had run of its own frames
        // since the zone's call comes back as a correction that is explained.
        let staged = own.flags & flags::STAGED != 0;
        if staged || self.held {
            self.explained_until = server_tick.wrapping_add(8);
        }
        if staged {
            let yaw = quant::wire_to_yaw(own.yaw);
            if !self.held || (yaw - self.mover.yaw).abs() > 0.2 {
                self.placed_yaw = Some(yaw);
            }
            self.mover.yaw = yaw;
            self.mover.pitch = quant::wire_to_pitch(own.pitch);
        }
        self.held = staged;
        // A hit (knockback), a death or a status the server put on us (a parry's stagger, a
        // freeze) lands on a server tick; the frame whose comparison reveals it may only run a
        // few ticks later (dejitter reserve, starvation), so the explanation stays valid for a
        // short window.
        let acked = self.ring.iter().find(|(t, _, _)| *t == last_input_tick);
        let status_changed = acked.is_some_and(|(_, _, m)| m.statuses.mask() != own.status);
        let guard_changed = acked.is_some_and(|(_, _, m)| {
            let server_parry = own.flags & flags::PARRY != 0;
            let server_block = own.flags & flags::GUARDING != 0;
            let client_parry =
                matches!(m.guard, GuardState::Parry { .. } | GuardState::Whiff { .. });
            let client_block = m.guard == GuardState::Block;
            server_parry != client_parry || server_block != client_block
        });
        if self.own_health != prev_health
            || was_alive != self.own_alive
            || status_changed
            || guard_changed
        {
            self.explained_until = server_tick.wrapping_add(8);
        }
        let explained = tick_delta(self.explained_until, server_tick) >= 0;
        let dt = self.rate.dt();
        let server_pos = Vec3::from(quant::dequantize_pos3(own.pos));
        let server_vel = own.vel.map(|v| Vec3::from(quant::dequantize_vel3(v)));
        // Statuses arrive relative to the acknowledged frame; rebuild them in our frame clock.
        let server_statuses = {
            let mut st = Statuses::default();
            for (slot, w) in st.slots.iter_mut().zip(&own_state.statuses) {
                *slot = StatusSlot {
                    status: Status::from_index(w.status),
                    until: last_input_tick.wrapping_add(w.remaining),
                    magnitude: w.magnitude,
                    stacks: w.stacks,
                    source: w.source,
                    // Cleanse and Dispel are the zone's: the flag is not on the wire.
                    dispellable: true,
                };
            }
            st
        };
        let shut = self.fixtures.solids_at(server_tick);
        let at = FixtureWorld {
            base: world,
            solids: &shut,
        };
        let apply = |m: &mut Mover| {
            // The posture first (MODES.md 3.5): it is the hull the position is nudged in.
            let crouched = own.flags & flags::CROUCHED != 0;
            if crouched != m.crouched {
                m.crouched = crouched;
                m.mv.hull = hull_of(own.flags);
                m.duck = 0.0;
            }
            // The wire position is rounded to 1/4 u and can sit exactly on a clip plane, where
            // the tracer would report solid and freeze the mover; nudge out first.
            m.mv.origin = gm_core::movement::nudge_position(&at, m.mv.hull, server_pos);
            if let Some(v) = server_vel {
                m.mv.velocity = v;
            }
            m.mv.on_ground = own.flags & flags::ON_GROUND != 0;
            m.mv.jump_held = own.flags & flags::JUMP_HELD != 0;
            // Resources and statuses are the server's (block costs, enemy debuffs); a script
            // the server interrupted is dropped; a broken block is released.
            // (A pool whose own word agrees keeps its fraction: put to the whole point
            // because of the other, or of a status, it fell back by up to one.)
            if pool_differs(m.stamina, own_state.stamina) {
                m.stamina = own_state.stamina as f32;
            }
            if pool_differs(m.focus, own_state.focus) {
                m.focus = own_state.focus as f32;
            }
            // The firearms' rounds are the zone's too (MODES.md 3.8); a reload the zone
            // does not see is dropped, one it sees and we do not runs on its word.
            if let Some(g) = own_state.guns {
                for i in 0..2 {
                    m.guns[i].magazine = g.magazine[i];
                    m.guns[i].reserve = g.reserve[i];
                }
                let held = m.held.min(1) as usize;
                if !g.reloading {
                    m.guns[held].reload_until = None;
                }
            }
            // The item bar likewise (MODES.md 11.3): a use the zone refused (full health)
            // or does not see is dropped.
            m.bar = own_state.bar;
            if own_state.using == 0 {
                m.use_until = None;
            }
            let immune = (
                m.statuses.chill_immune_until,
                m.statuses.stagger_immune_until,
            );
            m.statuses = server_statuses;
            m.statuses.chill_immune_until = immune.0;
            m.statuses.stagger_immune_until = immune.1;
            if own.flags & flags::SCRIPT == 0 {
                m.script = None;
            }
            if own.flags & flags::GUARDING == 0 && m.guard == GuardState::Block {
                m.guard = GuardState::None;
            }
            // A parry that landed: the server closed the window, no whiff recovery follows.
            if own.flags & flags::PARRY == 0
                && matches!(m.guard, GuardState::Parry { .. } | GuardState::Whiff { .. })
            {
                m.guard = GuardState::None;
            }
            // The command stance: the server's word when the prediction disagrees (a stagger
            // the client had not seen kept a script alive a frame longer, or the reverse).
            let commanding = own.flags & flags::COMMANDING != 0;
            if commanding != m.commanding(last_input_tick) {
                m.command_until = if commanding {
                    last_input_tick
                        .wrapping_add(gm_core::sim::command_exit_ticks(dt))
                        .wrapping_add(1)
                } else {
                    last_input_tick
                };
            }
            // Seated or not: the server's word (SKILLS.md 2). A stance a scene gives a held
            // body is a picture: it seats nobody.
            let seated = gm_core::sim::anim::sits(own.anim) && !staged;
            if staged {
                m.yaw = quant::wire_to_yaw(own.yaw);
                m.pitch = quant::wire_to_pitch(own.pitch);
            }
            if seated != m.seated() {
                m.seat = if seated {
                    gm_core::sim::Seat::Down(last_input_tick)
                } else {
                    gm_core::sim::Seat::Up
                };
            }
        };
        // A respawn resets the ability state exactly as the server does (cooldowns survive).
        let derived = self.sheet.derived;
        let reset_abilities = |m: &mut Mover| {
            m.reset_actions();
            m.stamina = derived.stamina;
            m.focus = derived.focus;
        };
        if last_input_tick != 0 {
            self.last_acked_input = last_input_tick;
        }
        let idx = if last_input_tick == 0 {
            None
        } else {
            self.ring.iter().position(|(t, _, _)| *t == last_input_tick)
        };

        if !self.own_alive && self.synced {
            // Dead: the server owns the body and has dropped everything running.
            apply(&mut self.mover);
            self.mover.reset_actions();
            self.drop_acked(last_input_tick);
            return;
        }

        let (m, replay_from) = match idx {
            Some(i) => {
                if self.synced && !respawned {
                    self.near_pools(i, own_state);
                }
                let predicted = self.ring[i].2;
                let dpos = (server_pos - predicted.mv.origin).length();
                let dvel = server_vel.map_or(0.0, |v| (v - predicted.mv.velocity).length());
                let mismatch = dpos > POS_TOLERANCE || dvel > VEL_TOLERANCE;
                // Resources, statuses, scripts and guards the server changed without moving
                // us (a blocked hit's stamina, a Bleed, a landed parry) are adopted and
                // replayed too; they are not position corrections and are not counted.
                let soft = pool_differs(predicted.stamina, own_state.stamina)
                    || pool_differs(predicted.focus, own_state.focus)
                    || predicted.statuses.mask() != own.status
                    || (own.flags & flags::SCRIPT == 0) != predicted.script.is_none()
                    || (own.flags & flags::GUARDING != 0) != (predicted.guard == GuardState::Block)
                    || (own.flags & flags::PARRY != 0)
                        != matches!(
                            predicted.guard,
                            GuardState::Parry { .. } | GuardState::Whiff { .. }
                        )
                    || (own.flags & flags::COMMANDING != 0)
                        != predicted.commanding(last_input_tick)
                    // A crouch the zone saw done or undone a frame apart (MODES.md 3.5).
                    || (own.flags & flags::CROUCHED != 0) != predicted.crouched
                    // The stacks (MODES.md 11): kits bought at a stall, rounds the zone
                    // read after a buy, a use it refused at full health; the HUD counts
                    // them and the prediction begins a use only with a kit in hand.
                    || own_state.bar != predicted.bar
                    || (own_state.using == 0 && predicted.using_item(last_input_tick).is_some())
                    || own_state.guns.is_some_and(|g| {
                        (0..2).any(|i| {
                            g.magazine[i] != predicted.guns[i].magazine
                                || g.reserve[i] != predicted.guns[i].reserve
                        })
                    });
                if self.synced && !respawned {
                    if !mismatch && !soft {
                        self.drop_acked(last_input_tick);
                        return;
                    }
                    if !mismatch {
                        let mut m = predicted;
                        apply(&mut m);
                        self.ring[i].2 = m;
                        self.replay_from(world, i + 1, m);
                        self.drop_acked(last_input_tick);
                        return;
                    }
                    self.stats.corrections += 1;
                    self.stats.max_correction = self.stats.max_correction.max(dpos);
                    // Another body within reach of a block, given a few ticks of staleness
                    // (bodies within 128 u are always sent, PROTOCOL.md 5).
                    let near_other = self
                        .latest_boxes()
                        .iter()
                        .any(|b| (b.center() - predicted.mv.origin).truncate().length() < 128.0);
                    // A dash, charge or blink resolves against bodies the client only had
                    // interpolated; its landing spot is the server's call.
                    let moving_self = predicted.evading(last_input_tick);
                    // Same place, different velocity: wall contact landed on the clip plane
                    // on one side and a quarter unit short on the other; harmless.
                    let velocity_only = dpos <= POS_TOLERANCE;
                    if velocity_only {
                        self.stats.corrections_velocity_only += 1;
                    }
                    if !explained && !near_other && !moving_self && !velocity_only {
                        self.stats.corrections_unexplained += 1;
                        tracing::debug!(
                            me = self.my_id,
                            server_tick,
                            last_input_tick,
                            dpos = format_args!("{dpos:.2}"),
                            dvel = format_args!("{dvel:.1}"),
                            predicted = ?predicted.mv.origin,
                            server = ?server_pos,
                            pred_vel = ?predicted.mv.velocity,
                            server_vel = ?server_vel,
                            pred_ground = predicted.mv.on_ground,
                            server_ground = own.flags & flags::ON_GROUND != 0,
                            script = ?predicted.script,
                            dash = predicted.dash.is_some(),
                            guard = ?predicted.guard,
                            pred_stamina = format_args!("{:.0}", predicted.stamina),
                            server_stamina = own_state.stamina,
                            pred_focus = format_args!("{:.0}", predicted.focus),
                            server_focus = own_state.focus,
                            pred_status = predicted.statuses.mask(),
                            server_status = own.status,
                            server_flags = own.flags,
                            speed_scale = format_args!("{:.2}", predicted.statuses.speed_scale()),
                            anim = own.anim,
                            nearest = format_args!("{:.0}", self
                                .latest_boxes()
                                .iter()
                                .map(|b| (b.center() - predicted.mv.origin).truncate().length())
                                .fold(f32::INFINITY, f32::min)),
                            ring = self.ring.len(),
                            "unexplained correction"
                        );
                    }
                }
                let mut m = predicted;
                if respawned {
                    reset_abilities(&mut m);
                }
                apply(&mut m);
                self.ring[i].2 = m;
                (m, i + 1)
            }
            None if last_input_tick == 0 || !self.synced || respawned => {
                // The server has run none of our frames yet (first contact, respawn, or a lost
                // reference): rebuild from its state and replay everything still in flight.
                let mut m = self.mover;
                if respawned || !self.synced {
                    reset_abilities(&mut m);
                }
                apply(&mut m);
                (m, 0)
            }
            None if tick_delta(last_input_tick, self.tick) > 0 => {
                // The zone has lived past the own clock (PROTOCOL.md 7.1): the body is
                // where the zone has it, and nothing made here is still to come.
                apply(&mut self.mover);
                self.ring.clear();
                return;
            }
            None => {
                // Acked tick older than the ring: drop what we cannot compare.
                self.drop_acked(last_input_tick);
                return;
            }
        };
        self.replay_from(world, replay_from, m);
        self.synced = true;
        self.drop_acked(last_input_tick);
    }

    /// Bring the own ST and MP to where the zone's whole points at frame `ring[i]` allow
    /// them, by no more than that asks: a hair a word, where waiting until they were a
    /// point apart made the bar leap by it. It is a sum's difference, so the frames since
    /// have it too and nothing is replayed. What it comes to says whether the forecast of
    /// what the zone gives is right.
    fn near_pools(&mut self, i: usize, word: &OwnState) {
        let (at, _, m) = self.ring[i];
        let by = [(m.stamina, word.stamina), (m.focus, word.focus)].map(|(have, word)| {
            let over = have - word as f32;
            if over.abs() > POOL_TOLERANCE {
                return 0.0;
            }
            over.clamp(-POOL_ROUNDING, POOL_ROUNDING) - over
        });
        if by != [0.0; 2] {
            let most = [self.sheet.derived.stamina, self.sheet.derived.focus];
            let rest = self.ring.range_mut(i..).map(|(_, _, m)| m);
            for m in rest.chain([&mut self.mover]) {
                m.stamina = (m.stamina + by[0]).clamp(0.0, most[0].max(m.stamina));
                m.focus = (m.focus + by[1]).clamp(0.0, most[1].max(m.focus));
            }
        }
        self.weigh_gifts(&m, at, by);
    }

    /// The forecast of what the zone alone gives (`zone_gives`), after its word at frame
    /// `at` moved the pools `by`. Of a rest: the zone gives less, so it is not deep and may
    /// deepen from now; or it gives more, so it has been deepening for longer. Of a body
    /// that does not rest and does nothing: the ground is friendly, or it is not.
    fn weigh_gifts(&mut self, m: &Mover, at: u32, by: [f32; 2]) {
        let dt = self.rate.dt();
        let rests = m.rests_from(dt).filter(|from| tick_delta(at, *from) >= 0);
        let idle = m.script.is_none() && m.guard == GuardState::None;
        let quiet = tick_delta(at, self.calm_from) >= 0;
        if rests.is_some() != self.rested || (rests.is_none() && !(idle && quiet)) {
            self.rested = rests.is_some();
            self.astray = [0.0; 2];
            return;
        }
        for (sum, by) in self.astray.iter_mut().zip(by) {
            *sum += by;
        }
        let less = self.astray.iter().any(|sum| *sum < -GIFT_ASTRAY);
        let more = self.astray.iter().any(|sum| *sum > GIFT_ASTRAY);
        if !less && !more {
            return;
        }
        self.astray = [0.0; 2];
        self.calm_from = match rests {
            None => {
                self.soothed = !less;
                return;
            }
            Some(_) if less => at.wrapping_add(1),
            Some(rests) => later(self.calm_from, rests).wrapping_sub(ms_ticks(DEEPER_MS, dt)),
        };
    }

    /// Re-run the ring from index `from` starting at state `m`; the result is the new mover.
    fn replay_from(&mut self, world: &dyn CollisionWorld, from: usize, mut m: Mover) {
        let solids = self.solids();
        let nearby = self.latest_nearby();
        let dt = self.rate.dt();
        let mut sink = Vec::new();
        for j in from..self.ring.len() {
            let (tick, input, _) = self.ring[j];
            // Held by a scene: the zone runs none of these frames.
            if self.held {
                self.ring[j].2 = m;
                continue;
            }
            let shut = self.fixtures.solids_at(self.zone_tick_of(tick));
            let composite = Composite {
                world: &FixtureWorld {
                    base: world,
                    solids: &shut,
                },
                solids: &solids,
                own: Some(m.aabb()),
                wards: &self.wards,
            };
            step_mover(
                &composite,
                &self.sheet,
                &mut m,
                &input,
                tick,
                dt,
                Company {
                    bodies: &nearby,
                    team: self.sheet.team,
                    party: 0,
                    camera_frames: true,
                },
                &mut sink,
            );
            let calm = (self.calm_from, self.soothed);
            zone_gives(&mut m, &self.sheet.derived, calm, tick, dt);
            self.ring[j].2 = m;
            self.stats.replayed_ticks += 1;
        }
        self.mover = m;
    }

    /// Everything before the acknowledged frame is settled. The acknowledged frame itself stays:
    /// a later snapshot with the same `last_input_tick` (a tick in which none of our frames ran)
    /// can still change our state there (knockback), and must be compared again.
    fn drop_acked(&mut self, last_input_tick: u32) {
        if last_input_tick == 0 {
            return;
        }
        while self
            .ring
            .front()
            .is_some_and(|(t, _, _)| tick_delta(*t, last_input_tick) < 0)
        {
            self.ring.pop_front();
        }
    }

    /// Other entities interpolated at `t` (a value from `render_tick`). The place and the
    /// angles glide between the two samples around `t`; everything else (the stance, the
    /// acted ability, the flags, the statuses, the health) is the sample's at or before
    /// `t`: a sample's state takes effect when the render tick reaches its tick, for the
    /// picture as for the sound, which reads it then (FEEL.md 3.1). It took the nearer of
    /// the two until 2026-12-24, half a band's interval before it was heard.
    pub fn others_at(&self, t: impl Into<f64>) -> Vec<RenderEntity> {
        let t = t.into();
        let mut out = Vec::with_capacity(self.tracks.len());
        for (&id, track) in &self.tracks {
            if track.removed_at.is_some_and(|r| t >= r as f64) {
                continue;
            }
            let Some(&(_, last)) = track.samples.back() else {
                continue;
            };
            if (track.seen as f64) < t - 4.0 * max_delay(self.rate) as f64 {
                continue; // long stale, nothing to show
            }
            // A bolt is never drawn at rest (PROTOCOL.md 7.3): not before the tick it was let
            // go at, nor past the last tick that still had it.
            if last.spawn.kind() == EntityKind::Projectile
                && let Some(&(first, _)) = track.samples.front()
                && (t < first as f64 || (track.seen < self.newest_tick && t > track.seen as f64))
            {
                continue;
            }
            let (a, b) = track.around(t);
            let mut vel = Vec3::ZERO;
            let (pos, yaw, pitch, state) = match (a, b) {
                (Some(&(ta, sa)), Some(&(tb, sb))) => {
                    // A body that was put stands where it stood until the shown tick is
                    // at the put, and is there from then on: no glide, and no speed.
                    let put = put_between(&sa, &sb);
                    let alpha = if put { 0.0 } else { share(ta, tb, t) };
                    let pa = Vec3::from(quant::dequantize_pos3(sa.pos));
                    let pb = Vec3::from(quant::dequantize_pos3(sb.pos));
                    if !put {
                        vel = (pb - pa) / ((tb as f32 - ta as f32).max(1.0) * self.rate.dt());
                    }
                    (
                        pa.lerp(pb, alpha),
                        lerp_angle(
                            quant::wire_to_yaw(sa.yaw),
                            quant::wire_to_yaw(sb.yaw),
                            alpha,
                        ),
                        quant::wire_to_pitch(sa.pitch) * (1.0 - alpha)
                            + quant::wire_to_pitch(sb.pitch) * alpha,
                        // The later sample's state is not reached until `t` is at its tick.
                        sa,
                    )
                }
                (Some(&(_, sa)), None) => (
                    Vec3::from(quant::dequantize_pos3(sa.pos)),
                    quant::wire_to_yaw(sa.yaw),
                    quant::wire_to_pitch(sa.pitch),
                    sa,
                ),
                (None, Some(&(_, sb))) => {
                    // Not yet in the past: it spawned after our render time; show it where it is.
                    let _ = last;
                    (
                        Vec3::from(quant::dequantize_pos3(sb.pos)),
                        quant::wire_to_yaw(sb.yaw),
                        quant::wire_to_pitch(sb.pitch),
                        sb,
                    )
                }
                (None, None) => continue,
            };
            out.push(RenderEntity {
                id,
                kind: state.spawn.kind(),
                spawn: state.spawn,
                pos,
                yaw,
                pitch,
                anim: state.anim,
                acting: state.acting,
                flags: state.flags,
                status: state.status,
                health: state.health,
                vel,
            });
        }
        out
    }

    /// The way a body goes round `t` and how fast, for turning its drawing (LOOK.md 13.9):
    /// from where it was `TRAVEL_SECS` before to where it is as long after. `vel` of
    /// [`RenderEntity`] is what one tick covered, and a place is told to a quarter of a
    /// unit: of the three units a stroller goes in a town's tick that is five degrees either
    /// way, another five every tick. `None`: nobody of that id is known.
    pub fn travel(&self, id: EntityId, t: f64) -> Option<Vec3> {
        let track = self.tracks.get(&id)?;
        let half = TRAVEL_SECS * self.rate.hz() as f64;
        let (from, to) = (t - half, (t + half).min(track.seen as f64).max(t));
        let secs = ((to - from) * self.rate.dt() as f64) as f32;
        let went = (track.place(to)? - track.place(from)?) / secs;
        Some(if went.length() > TRAVEL_MOST {
            Vec3::ZERO
        } else {
            went
        })
    }

    pub fn pose_yaw(&self, id: EntityId, t: f64) -> Option<f32> {
        match self.tracks.get(&id)?.around(t) {
            (Some((_, a)), Some((_, b))) if a.anim != b.anim => Some(quant::wire_to_yaw(a.yaw)),
            _ => None,
        }
    }

    /// Boxes of living other players at `t`, for drawing.
    pub fn other_boxes(&self, t: impl Into<f64>) -> Vec<Aabb> {
        self.others_at(t)
            .into_iter()
            .filter(|e| e.kind == EntityKind::Player && e.alive())
            .map(|e| Aabb::around(e.pos, hull_of(e.flags)))
            .collect()
    }

    /// Boxes of living other players at their newest known positions, for predicting
    /// body-blocks: fresher than the render time by the whole interpolation delay.
    pub fn latest_boxes(&self) -> Vec<Aabb> {
        self.boxes(|_| true).into_iter().map(|(_, b)| b).collect()
    }

    /// What the camera's aim meets (the client's `re_aim`): the latest boxes but those the
    /// zone says the own body passes for peace (`snapshot::PASSES`, docs/WORLD.md 16), which
    /// the zone's aim passes over too.
    pub fn aimed_boxes(&self) -> Vec<Aabb> {
        let boxes = self.boxes(|_| true).into_iter();
        let met = boxes.filter(|(status, _)| status & crate::snapshot::PASSES == 0);
        met.map(|(_, b)| b).collect()
    }

    /// The boxes that hold the own body: everybody's but its companions' and those the
    /// zone says it walks through for peace (`snapshot::PASSES`, docs/WORLD.md 16).
    fn solids(&self) -> Vec<Aabb> {
        self.boxes(|id| !self.squad.contains(&id))
            .into_iter()
            .filter(|(status, _)| status & crate::snapshot::PASSES == 0)
            .map(|(_, b)| b)
            .collect()
    }

    /// The boxes of living other players, each with its status mask.
    fn boxes(&self, of: impl Fn(EntityId) -> bool) -> Vec<(u32, Aabb)> {
        self.tracks
            .iter()
            .filter(|(id, t)| t.removed_at.is_none() && of(**id))
            .map(|(_, t)| t)
            .filter_map(|t| t.samples.back())
            .filter(|(_, e)| e.spawn.kind() == EntityKind::Player && e.flags & flags::ALIVE != 0)
            .map(|(_, e)| {
                let pos = Vec3::from(quant::dequantize_pos3(e.pos));
                (e.status, Aabb::around(pos, hull_of(e.flags)))
            })
            .collect()
    }

    /// The living other bodies at their newest known positions, as the magnet and a
    /// target-action read them (MODES.md 4.2, 5.3). The party is not on the wire: in the
    /// wild everybody is read as an enemy here, and the zone's own reading decides.
    pub fn latest_nearby(&self) -> Vec<Nearby> {
        self.tracks
            .iter()
            .filter(|(_, t)| t.removed_at.is_none())
            .filter_map(|(id, t)| t.samples.back().map(|(_, e)| (*id, e)))
            .filter(|(_, e)| e.spawn.kind() == EntityKind::Player && e.flags & flags::ALIVE != 0)
            .map(|(id, e)| {
                let team = match e.spawn {
                    SpawnInfo::Player { team, .. } => team,
                    _ => 0,
                };
                let pos = Vec3::from(quant::dequantize_pos3(e.pos));
                let hull = hull_of(e.flags);
                Nearby {
                    id,
                    centre: pos + Vec3::Z * (hull.mins().z + hull.maxs().z) * 0.5,
                    bounds: Aabb::around(pos, hull),
                    velocity: Vec3::ZERO,
                    team,
                    party: 0,
                    unhurt: self.unhurt.contains(&id),
                }
            })
            .collect()
    }

    /// Forget tracks that left before `t` and have nothing newer.
    pub fn prune(&mut self, t: impl Into<f64>) {
        let t = t.into();
        self.tracks.retain(|_, tr| {
            !tr.removed_at
                .is_some_and(|r| t >= r as f64 && tr.samples.back().is_none_or(|(ts, _)| *ts < r))
        });
    }

    pub fn tracks(&self) -> &BTreeMap<EntityId, Track> {
        &self.tracks
    }

    pub fn snapshots(&self) -> &VecDeque<Snapshot> {
        &self.snapshots
    }
}

/// Shortest-arc interpolation of angles in degrees.
pub fn lerp_angle(a: f32, b: f32, alpha: f32) -> f32 {
    let mut d = (b - a).rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    (a + d * alpha).rem_euclid(360.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::collide::BoxWorld;
    use gm_core::sim::{buttons, test_content};

    fn client(id: EntityId) -> ClientState {
        ClientState::new(
            id,
            TickRate::COMBAT,
            test_content::phase2_sheet(TickRate::COMBAT),
        )
    }

    fn own_state(pos: Vec3, vel: Vec3, alive: bool, on_ground: bool) -> EntityState {
        let mut f = flags::ON_GROUND * on_ground as u16;
        if alive {
            f |= flags::ALIVE;
        }
        EntityState {
            id: 1,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: 1,
                aspects: 1,
            },
            pos: quant::quantize_pos3(pos.into()),
            yaw: 0,
            pitch: 900,
            vel: Some(quant::quantize_vel3(vel.into())),
            anim: 0,
            acting: 0,
            health: Some(100),
            flags: f,
            status: 0,
        }
    }

    fn snap(tick: u32, baseline: u32, last_input: u32, entities: Vec<EntityState>) -> Snapshot {
        let mut s = Snapshot::new(tick);
        s.baseline_tick = baseline;
        s.last_input_tick = last_input;
        // The Phase 2 test character's full pools (MATRIX.md 6 v12 on flat attributes of
        // 10: ST 6 + 0.3·20, MP 4 + 0.5·10; a tenth of v2's since MATRIX.md 23).
        s.own = OwnState {
            stamina: 12,
            focus: 9,
            statuses: Vec::new(),
            guns: None,
            bar: [0; gm_core::sim::BAR_CELLS],
            using: 0,
        };
        s.entities = entities;
        s.normalize(None);
        s
    }

    #[test]
    fn first_snapshot_adopts_the_server_state_then_predicts_locally() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let s = snap(
            10,
            0,
            0,
            vec![own_state(
                Vec3::new(100.0, 0.0, 24.0),
                Vec3::ZERO,
                true,
                true,
            )],
        );
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        assert!(c.synced());
        assert_eq!(c.mover.mv.origin, Vec3::new(100.0, 0.0, 24.0));
        let input = Input {
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..32 {
            let d = c.local_tick(&world, input);
            assert_eq!(d.ack_tick, 10);
        }
        assert!(c.mover.mv.origin.x > 130.0, "{:?}", c.mover.mv.origin);
        assert_eq!(c.stats.inputs_sent, 32);
    }

    #[test]
    fn the_placed_yaw_is_told_at_the_first_snapshot_and_at_a_respawn_once_each() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        assert_eq!(
            c.take_placed_yaw(),
            None,
            "nothing is known before a snapshot"
        );
        let mut at = |tick: u32, alive: bool, yaw: f32| {
            let mut own = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, alive, true);
            own.yaw = quant::yaw_to_wire(yaw);
            let s = snap(tick, 0, 0, vec![own]);
            c.on_snapshot(&world, &s.encode(None)).unwrap();
            c.take_placed_yaw()
        };
        assert_eq!(at(10, true, 90.0), Some(90.0), "the entry");
        // The body turning under the player's own frames is no placing.
        assert_eq!(at(11, true, 45.0), None);
        assert_eq!(at(12, false, 45.0), None, "the death");
        assert_eq!(at(13, false, 45.0), None);
        assert_eq!(at(14, true, 270.0), Some(270.0), "the respawn");
        assert_eq!(at(15, true, 270.0), None);
    }

    /// MODES.md 5.3, 2026-12-28: the prediction turns to the one picked as the zone does,
    /// whoever stands between.
    #[test]
    fn a_breath_is_predicted_toward_the_one_picked_behind_another() {
        use gm_core::build::Sheet;
        use gm_core::vocab::Mode;
        let world = BoxWorld::floor();
        let pack = test_content::pack(TickRate::COMBAT);
        let mut build = pack.build("frostweaver").unwrap().clone();
        build.mode = Mode::Rpg;
        let mut c = ClientState::new(1, TickRate::COMBAT, Sheet::new(build, &pack, 1));
        let foe = |id, y| EntityState {
            id,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: 2,
                aspects: 1,
            },
            ..own_state(Vec3::new(0.0, y, 24.0), Vec3::ZERO, true, true)
        };
        let own = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true);
        let s = snap(10, 0, 0, vec![own, foe(7, 90.0), foe(8, 186.0)]);
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        for buttons in [0, buttons::SECONDARY, 0, 0] {
            c.local_tick(
                &world,
                Input {
                    buttons,
                    target: 8,
                    ..Default::default()
                },
            );
        }
        assert!(c.mover.script.is_some(), "begun");
        assert!((c.mover.yaw - 90.0).abs() < 0.5, "{}", c.mover.yaw);
    }

    #[test]
    fn a_classic_guard_is_predicted_toward_the_enemy_and_an_action_one_is_not() {
        use gm_core::build::Sheet;
        use gm_core::vocab::Mode;
        let world = BoxWorld::floor();
        let pack = test_content::pack(TickRate::COMBAT);
        for (mode, faces) in [(Mode::Rpg, 90.0), (Mode::Action, 0.0)] {
            let mut build = pack.build("ironclad").unwrap().clone();
            build.mode = mode;
            let mut c = ClientState::new(1, TickRate::COMBAT, Sheet::new(build, &pack, 1));
            let foe = EntityState {
                id: 7,
                spawn: SpawnInfo::Player {
                    frame: 1,
                    team: 2,
                    aspects: 1,
                },
                ..own_state(Vec3::new(0.0, 60.0, 24.0), Vec3::ZERO, true, true)
            };
            let own = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true);
            let s = snap(10, 0, 0, vec![own, foe]);
            c.on_snapshot(&world, &s.encode(None)).unwrap();
            for target in [7, 0] {
                let guard = Input {
                    buttons: buttons::GUARD,
                    target,
                    ..Default::default()
                };
                for _ in 0..4 {
                    c.local_tick(&world, guard);
                }
                assert_eq!(c.mover.guard, GuardState::Block, "{mode:?} {target}");
                assert!((c.mover.yaw - faces).abs() < 0.5, "{mode:?} {target}");
                assert_eq!(c.mover.lock_yaw.is_some(), mode == Mode::Rpg);
                c.local_tick(&world, Input::default());
                assert_eq!((c.mover.yaw, c.mover.lock_yaw), (0.0, None));
            }
        }
    }

    #[test]
    fn a_classic_guard_is_not_predicted_toward_one_that_nothing_hurts() {
        use gm_core::build::Sheet;
        use gm_core::vocab::Mode;
        let world = BoxWorld::floor();
        let pack = test_content::pack(TickRate::COMBAT);
        let mut build = pack.build("ironclad").unwrap().clone();
        build.mode = Mode::Rpg;
        let mut c = ClientState::new(1, TickRate::COMBAT, Sheet::new(build, &pack, 1));
        let smith = EntityState {
            id: 7,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: gm_core::sim::TEAM_WILD,
                aspects: 1,
            },
            ..own_state(Vec3::new(0.0, 60.0, 24.0), Vec3::ZERO, true, true)
        };
        let own = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true);
        let s = snap(10, 0, 0, vec![own, smith]);
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        for (unhurt, target, faces) in [(None, 0, 90.0), (Some(7), 0, 0.0), (Some(7), 7, 0.0)] {
            c.set_unhurt(unhurt);
            assert_eq!(c.is_enemy(7, gm_core::sim::TEAM_WILD), unhurt.is_none());
            let guard = Input {
                buttons: buttons::GUARD,
                target,
                ..Default::default()
            };
            c.local_tick(&world, guard);
            assert_eq!(c.mover.guard, GuardState::Block);
            assert!((c.mover.yaw - faces).abs() < 0.5, "{unhurt:?} {target}");
            c.local_tick(&world, Input::default());
        }
        assert!(c.is_enemy(8, 2) && !c.is_enemy(8, 1));
    }

    #[test]
    fn matching_server_state_causes_no_correction_and_mismatch_replays() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let s = snap(
            10,
            0,
            0,
            vec![own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true)],
        );
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        let input = Input {
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..20 {
            c.local_tick(&world, input);
        }
        // The server agrees with our prediction at tick 10: replay the same physics to get it.
        let mut shadow = client(1);
        shadow.on_snapshot(&world, &s.encode(None)).unwrap();
        for _ in 0..10 {
            shadow.local_tick(&world, input);
        }
        let agreed = own_state(shadow.mover.mv.origin, shadow.mover.mv.velocity, true, true);
        let s2 = snap(11, 0, 10, vec![agreed]);
        let before = c.mover;
        c.on_snapshot(&world, &s2.encode(None)).unwrap();
        assert_eq!(c.stats.corrections, 0);
        assert_eq!(c.mover, before);
        // A server that disagrees by more than the tolerance pulls us back and replays.
        let moved = own_state(
            shadow.mover.mv.origin + Vec3::new(-50.0, 0.0, 0.0),
            shadow.mover.mv.velocity,
            true,
            true,
        );
        let s3 = snap(12, 0, 10, vec![moved]);
        // Ring entries up to tick 10 were dropped; feed a replayable ring first.
        for _ in 0..5 {
            c.local_tick(&world, input);
        }
        let s3 = Snapshot {
            last_input_tick: 21,
            ..s3
        };
        let x_before = c.mover.mv.origin.x;
        c.on_snapshot(&world, &s3.encode(None)).unwrap();
        assert_eq!(c.stats.corrections, 1);
        assert!(
            c.mover.mv.origin.x < x_before - 30.0,
            "{} vs {}",
            c.mover.mv.origin.x,
            x_before
        );
        assert!(c.stats.replayed_ticks >= 4);
    }

    /// A door across the way at x = 100, and a zone `delay` ticks away that opens it over
    /// `over` ticks: the own body has run into it and goes on running. How often the
    /// prediction was corrected, and the frames in which the client and the zone took it
    /// past the door.
    fn run_through_a_door(delay: u32, over: u16) -> (u64, [Option<u32>; 2]) {
        use gm_core::fixture::{Ease, FixtureIs, FixtureKind, Motion, Placed, door};
        const OPENS: u32 = 400;
        let kind = FixtureKind {
            is: FixtureIs::Door,
            opening: [192.0, 160.0],
            ..Default::default()
        };
        let placed = Placed {
            origin: Vec3::new(100.0, 0.0, 0.0),
            scale: 1.0,
            ..Default::default()
        };
        let mut zone = Fixtures::new(vec![placed], &[kind]);
        let floor = BoxWorld::floor();
        let mut c = client(1);
        c.set_fixtures(zone.clone());
        let start = Vec3::new(0.0, 0.0, 24.0);
        let mut body = Mover::spawn(start, 0.0, &c.sheet);
        let (mut ran, mut tick) = (0, 100);
        let first = snap(tick, 0, 0, vec![own_state(start, Vec3::ZERO, true, true)]);
        c.on_snapshot(&floor, &first.encode(None)).unwrap();
        let mut frames = VecDeque::new();
        let mut words = VecDeque::new();
        let mut past = [None, None];
        let input = Input {
            forward: 1.0,
            ..Default::default()
        };
        while tick < OPENS + 200 {
            // The client's frame, and the zone's word of `delay` ticks ago.
            c.local_tick(&floor, input);
            if past[0].is_none() && c.mover.mv.origin.x > 100.0 {
                past[0] = Some(c.tick);
            }
            frames.push_back((tick + delay, InputFrame::from_sim(&input).to_sim()));
            tick += 1;
            if tick == OPENS {
                let motion = Motion {
                    ticks: over,
                    ease: Ease::Smooth,
                };
                zone.set(0, door::OPEN, motion, tick);
                words.push_back((tick + delay, None, Some(zone.now()[0])));
            }
            zone.step(tick);
            while frames.front().is_some_and(|(at, _)| *at < tick) {
                let (_, frame) = frames.pop_front().unwrap();
                ran += 1;
                let company = Company {
                    bodies: &[],
                    team: c.sheet.team,
                    party: 0,
                    camera_frames: true,
                };
                let dt = c.rate.dt();
                let world = zone.world(&floor);
                let mut out = Vec::new();
                step_mover(
                    &world, &c.sheet, &mut body, &frame, ran, dt, company, &mut out,
                );
                if past[1].is_none() && body.mv.origin.x > 100.0 {
                    past[1] = Some(ran);
                }
            }
            let own = own_state(body.mv.origin, body.mv.velocity, true, body.mv.on_ground);
            words.push_back((tick + delay, Some(snap(tick, 0, ran, vec![own])), None));
            while words.front().is_some_and(|(at, ..)| *at <= tick) {
                let (_, snapshot, now) = words.pop_front().unwrap();
                if let Some(now) = now {
                    c.on_fixture(0, now);
                }
                if let Some(s) = snapshot {
                    c.on_snapshot(&floor, &s.encode(None)).unwrap();
                }
            }
        }
        assert!(c.mover.mv.origin.x > 200.0, "{:?}", c.mover.mv.origin);
        (c.stats.corrections, past)
    }

    /// Bodies at peace walk through each other (PROTOCOL.md 7.5, docs/WORLD.md 16): the zone
    /// moves its body and the client predicts it through a body at peace alike, with no
    /// correction, the zone's `passes_through` told by the status mask's last bit; one at
    /// war stops both.
    /// docs/WORLD.md 16: the camera's aim meets no body the own one passes for peace (the
    /// zone's aim passes over it), and every other; a block still counts them all.
    #[test]
    fn the_aim_meets_no_body_the_own_one_passes_for_peace() {
        let floor = BoxWorld::floor();
        let mut c = client(1);
        let own = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true);
        let body = |id: u32, x: f32, passes: bool| {
            let mut e = own_state(Vec3::new(x, 0.0, 24.0), Vec3::ZERO, true, true);
            (e.id, e.vel, e.health) = (id, None, None);
            if passes {
                e.status |= crate::snapshot::PASSES;
            }
            e
        };
        let all = vec![own, body(2, 200.0, true), body(3, 400.0, false)];
        c.on_snapshot(&floor, &snap(0, 0, 0, all).encode(None))
            .unwrap();
        assert_eq!(c.latest_boxes().len(), 2);
        let aimed = c.aimed_boxes();
        assert_eq!(aimed.len(), 1);
        assert!((aimed[0].center().x - 400.0).abs() < 1.0, "{aimed:?}");
    }

    #[test]
    fn a_walk_through_a_body_at_peace_is_predicted_as_the_zone_walks_it() {
        use gm_core::sim::{Zone, test_content::phase2_build};
        let rate = TickRate::COMBAT;
        let floor = BoxWorld::floor();
        for peace in [false, true] {
            let pack = test_content::pack(rate);
            let mut zone = Zone::new(rate, 7, Vec::new(), test_content::pack(rate));
            let start = Vec3::new(0.0, 0.0, 24.03125);
            let a = zone.add_player_at(phase2_build(&pack), 1, start, 0.0);
            let b =
                zone.add_player_at(phase2_build(&pack), 1, Vec3::new(120.0, 0.0, 24.03125), 0.0);
            assert_eq!(a, 1, "the own record's id");
            zone.set_peaceful(b, peace);
            let records = |zone: &Zone| {
                let me = zone.player(a).unwrap();
                let (pos, vel) = (me.mover.mv.origin, me.mover.mv.velocity);
                let mut own = own_state(pos, vel, true, me.mover.mv.on_ground);
                own.yaw = quant::yaw_to_wire(me.mover.yaw);
                let other = zone.player(b).unwrap();
                let mut theirs = own_state(other.mover.mv.origin, Vec3::ZERO, true, true);
                (theirs.id, theirs.vel, theirs.health) = (b, None, None);
                if zone.passes_through(a, b) {
                    theirs.status |= crate::snapshot::PASSES;
                }
                (me.last_input_tick, vec![own, theirs])
            };
            let mut c = client(a);
            let (_, first) = records(&zone);
            c.on_snapshot(&floor, &snap(zone.tick, 0, 0, first).encode(None))
                .unwrap();
            let walk = Input {
                forward: 1.0,
                ..Default::default()
            };
            for _ in 0..90 {
                c.local_tick(&floor, walk);
                zone.queue_input(a, c.tick, walk, 0);
                zone.step(&floor);
                let (ran, entities) = records(&zone);
                c.on_snapshot(&floor, &snap(zone.tick, 0, ran, entities).encode(None))
                    .unwrap();
            }
            let (own, zone_x) = (
                c.mover.mv.origin.x,
                zone.player(a).unwrap().mover.mv.origin.x,
            );
            assert_eq!(
                c.stats.corrections, 0,
                "at peace {peace}: {own} against {zone_x}"
            );
            assert_eq!(own > 160.0, peace, "at peace {peace}: predicted at {own}");
            assert_eq!(
                zone_x > 160.0,
                peace,
                "at peace {peace}: the zone at {zone_x}"
            );
        }
    }

    /// START.md 5, "Doors": a shut door is a wall to the prediction as it is to the zone, and
    /// it goes for both in the same frame, told of as the motion began.
    #[test]
    fn a_door_is_walked_into_shut_and_through_at_the_tick_it_opens() {
        for delay in [0, 5, 12] {
            let (corrections, [own, zone]) = run_through_a_door(delay, 77);
            assert_eq!(corrections, 0, "{delay} ticks each way");
            assert!(own.is_some() && own == zone, "{own:?} {zone:?}");
        }
        // One that opens at once is known of a trip late: he is let through that much later,
        // and put right once at the most, forwards.
        let (corrections, [own, zone]) = run_through_a_door(5, 0);
        println!("at once: {corrections} corrections, {own:?} {zone:?}");
        assert!(own >= zone);
    }

    /// The review build of 2026-12-24: the Yard's pass put a second move into the kit in the
    /// middle of a sword's chain, and for most of a second the first cell of the bar said
    /// "Shield Wall": the chain had come back from a frame in flight with the old kit's
    /// slots.
    #[test]
    fn a_rearm_reaches_the_frames_in_flight() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let at = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true);
        c.on_snapshot(&world, &snap(10, 0, 0, vec![at]).encode(None))
            .unwrap();
        // In a chain's window, one skill cooling, eight frames not acknowledged yet.
        let was = c.sheet.kit.clone();
        let cooling = was.abilities[1].id;
        c.mover.chain = Some((0, 1, 9999));
        c.mover.cooldowns[1] = 9999;
        for _ in 0..8 {
            c.local_tick(&world, Input::default());
        }
        let mut sheet = c.sheet.clone();
        sheet.kit.abilities.rotate_left(1);
        let now = sheet
            .kit
            .abilities
            .iter()
            .position(|a| a.id == cooling)
            .unwrap();
        c.rearm(sheet);
        assert_eq!(c.mover.chain, None);
        // The zone's word on a frame in flight, with a stamina the prediction did not have.
        let mut s = snap(12, 0, 4, vec![at]);
        s.own.stamina = 6;
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        assert_eq!(c.stats.corrections, 0);
        assert!(c.stats.replayed_ticks >= 4, "replayed from the frame");
        assert_eq!(c.mover.chain, None, "the old kit's chain came back");
        assert_eq!(c.mover.cooldowns[now], 9999);
        let cooling = c.mover.cooldowns.iter().filter(|&&t| t == 9999).count();
        assert_eq!(cooling, 1, "the cooldown is with its ability alone");
    }

    /// The zone's whole points put the prediction right by what they must and no more: a
    /// pool that agrees keeps its fraction when the other one is set, and one within a
    /// point is moved to the nearest the rounding allows, with nothing replayed.
    #[test]
    fn a_pool_is_moved_no_further_than_the_zone_s_whole_points_ask() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let at = own_state(Vec3::new(0.0, 0.0, 24.0), Vec3::ZERO, true, true);
        let mut s = snap(10, 0, 0, vec![at]);
        (s.own.stamina, s.own.focus) = (3, 5);
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        c.local_tick(&world, Input::default());
        let set = |c: &mut ClientState, focus: f32| {
            c.ring[0].2.focus = focus;
            c.mover.focus = focus;
        };
        set(&mut c, 5.4);
        // A blocked blow took two points of ST: that is set, and MP stays.
        let mut s = snap(11, 0, c.tick, vec![at]);
        (s.own.stamina, s.own.focus) = (1, 5);
        c.on_snapshot(&world, &s.encode(None)).unwrap();
        assert_eq!((c.mover.stamina, c.mover.focus), (1.0, 5.4));
        // MP a little under what the zone's 6 can be, and a little over its 5.
        for (tick, had, word, has) in [(12, 5.25, 6, 5.5), (13, 5.75, 5, 5.5)] {
            set(&mut c, had);
            let replayed = c.stats.replayed_ticks;
            let mut s = snap(tick, 0, c.tick, vec![at]);
            (s.own.stamina, s.own.focus) = (1, word);
            c.on_snapshot(&world, &s.encode(None)).unwrap();
            assert_eq!(c.mover.focus, has);
            assert_eq!(c.stats.replayed_ticks, replayed);
        }
        assert_eq!(c.stats.corrections, 0);
    }

    #[test]
    fn others_are_interpolated_and_removed_at_render_time() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let mk = |tick: u32, x: f32| {
            let mut other = own_state(Vec3::new(x, 0.0, 24.0), Vec3::ZERO, true, true);
            other.id = 2;
            other.vel = None;
            other.health = None;
            snap(
                tick,
                0,
                0,
                vec![own_state(Vec3::ZERO, Vec3::ZERO, true, true), other],
            )
        };
        c.on_snapshot(&world, &mk(100, 0.0).encode(None)).unwrap();
        c.on_snapshot(&world, &mk(101, 10.0).encode(None)).unwrap();
        c.on_snapshot(&world, &mk(102, 20.0).encode(None)).unwrap();
        let t = c.render_tick(0.0);
        assert_eq!(t, 96.0, "6 ticks behind");
        // Before the first sample: shown at the first sample.
        let e = &c.others_at(t)[0];
        assert_eq!(e.pos.x, 0.0);
        let e = &c.others_at(100.5)[0];
        assert!((e.pos.x - 5.0).abs() < 1e-3);
        let e = &c.others_at(101.75)[0];
        assert!((e.pos.x - 17.5).abs() < 1e-3);
        // Removal takes effect at render time, not on arrival.
        let mut gone = snap(
            103,
            0,
            0,
            vec![own_state(Vec3::ZERO, Vec3::ZERO, true, true)],
        );
        gone.removed = vec![2];
        c.on_snapshot(&world, &gone.encode(None)).unwrap();
        assert_eq!(c.others_at(101.0).len(), 1);
        assert_eq!(c.others_at(103.0).len(), 0);
        c.prune(103.0);
        assert!(c.tracks().is_empty());
    }

    /// PROTOCOL.md 7.3: the zone steps a new bolt forward by what its shooter's view was
    /// behind, and the client draws the world a delay in the past. A bolt shown before its
    /// tick, or after the last one, hung still in the air (the owner's Illusion Slash,
    /// 2026-12-24: a tenth of a second at its first place, more at its last).
    #[test]
    fn a_bolt_is_shown_flying_or_not_at_all() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let me = own_state(Vec3::ZERO, Vec3::ZERO, true, true);
        let snap_of = |tick: u32, bolt: Option<f32>| {
            let mut entities = vec![me];
            if let Some(x) = bolt {
                let mut e = own_state(Vec3::new(x, 0.0, 40.0), Vec3::ZERO, true, true);
                (e.id, e.vel, e.health) = (2, None, None);
                e.spawn = SpawnInfo::Projectile {
                    owner: 1,
                    def: 0,
                    input_tick: 7,
                    ability: 0,
                };
                entities.push(e);
            }
            snap(tick, 0, 0, entities)
        };
        // Three ticks of flight. Then a table without it, which does not say "removed": its
        // baseline is older than the bolt.
        let flight = [None, Some(360.0), Some(420.0), Some(480.0), None, None];
        let mut told = Vec::new();
        for (i, at) in flight.into_iter().enumerate() {
            let tick = 100 + i as u32;
            c.on_snapshot(&world, &snap_of(tick, at).encode(None))
                .unwrap();
            // Every quarter of a tick anywhere near it, as frames fall.
            for q in 0..60 {
                let t = 95.0 + q as f64 * 0.25;
                if t <= tick as f64
                    && let Some(e) = c.others_at(t).first()
                {
                    told.push((t, e.pos.x as f64));
                }
            }
        }
        assert!(told.iter().any(|(t, _)| *t == 101.25), "it is shown");
        for (t, x) in told {
            assert!((101.0..=103.0).contains(&t), "shown at {t}, at {x}");
            let flown = 360.0 + (t - 101.0) * 60.0;
            assert!((x - flown).abs() < 1.0, "at {t}: {x}, not {flown}");
        }
    }

    /// A body the zone put 300 units away (docs/SCENES.md 4.4). Without the bit it is drawn
    /// half way there between its two records; with the bit flipped it stands where it
    /// stood until the shown tick is at the put, and is there from then on.
    #[test]
    fn a_body_the_zone_put_is_not_glided() {
        let world = BoxWorld::floor();
        for flip in [false, true] {
            let mut c = client(1);
            let mk = |tick: u32, x: f32, placed: bool| {
                let mut other = own_state(Vec3::new(x, 0.0, 24.0), Vec3::ZERO, true, true);
                other.id = 2;
                other.vel = None;
                other.health = None;
                if placed {
                    other.flags |= flags::PLACED;
                }
                snap(
                    tick,
                    0,
                    0,
                    vec![own_state(Vec3::ZERO, Vec3::ZERO, true, true), other],
                )
            };
            for t in 100..110 {
                c.on_snapshot(&world, &mk(t, 100.0, false).encode(None))
                    .unwrap();
            }
            for t in 110..112 {
                c.on_snapshot(&world, &mk(t, 400.0, flip).encode(None))
                    .unwrap();
            }
            let at = |t: f64| c.others_at(t).iter().find(|e| e.id == 2).unwrap().pos.x;
            if flip {
                assert!((at(109.5) - 100.0).abs() < 0.1 && (at(109.9) - 100.0).abs() < 0.1);
                assert_eq!(c.others_at(109.5)[0].vel, Vec3::ZERO);
            } else {
                assert!((at(109.5) - 250.0).abs() < 1.0, "it glides: {}", at(109.5));
            }
            assert!((at(110.0) - 400.0).abs() < 0.1 && (at(110.5) - 400.0).abs() < 0.1);
        }
    }

    /// A scene holds the own body (docs/SCENES.md 4.4): the zone's record says so. Held,
    /// the prediction runs no frame whatever is pressed, the frames sent are neutral and
    /// look the way the zone turned the body, the stance it is shown in seats nobody, and
    /// the jump to its mark is no unexplained correction. Let go, it walks again.
    #[test]
    fn a_held_body_runs_no_frame_and_sends_neutral_ones() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let rest = Vec3::new(0.0, 0.0, 24.0);
        let own = |pos: Vec3, staged: bool, yaw: f32| {
            let mut e = own_state(pos, Vec3::ZERO, true, true);
            if staged {
                e.flags |= flags::STAGED | flags::PLACED;
                e.anim = gm_core::sim::anim::KNEEL;
            }
            e.yaw = quant::yaw_to_wire(yaw);
            e.pitch = quant::pitch_to_wire(0.0);
            e
        };
        c.on_snapshot(
            &world,
            &snap(10, 0, 0, vec![own(rest, false, 0.0)]).encode(None),
        )
        .unwrap();
        let walk = Input {
            forward: 1.0,
            yaw: 0.0,
            buttons: buttons::PRIMARY,
            ..Input::default()
        };
        for _ in 0..8 {
            c.local_tick(&world, walk);
        }
        assert!(c.mover.mv.origin.x > 10.0, "he walks");
        let _ = c.take_placed_yaw();
        // The zone held him at his frame 4 and put him on a mark, facing 90.
        let mark = Vec3::new(300.0, 120.0, 24.0);
        c.on_snapshot(
            &world,
            &snap(20, 0, 4, vec![own(mark, true, 90.0)]).encode(None),
        )
        .unwrap();
        assert!(c.held());
        assert!(
            (c.mover.mv.origin - mark).length() < 0.5,
            "{:?}",
            c.mover.mv.origin
        );
        assert_eq!(c.take_placed_yaw().map(f32::round), Some(90.0));
        assert_eq!(c.stats.corrections_unexplained, 0);
        assert!(!c.mover.seated(), "a scene's kneel is a picture");
        let sent = c.local_tick(&world, walk);
        let last = sent.frames().last().unwrap().1.to_sim();
        assert_eq!((last.buttons, last.forward, last.side), (0, 0.0, 0.0));
        assert!((last.yaw - 90.0).abs() < 0.2 && last.pitch.abs() < 0.2);
        for _ in 0..8 {
            c.local_tick(&world, walk);
        }
        assert!(
            (c.mover.mv.origin - mark).length() < 0.5,
            "held: no frame is run"
        );
        assert!(c.actions.is_empty());
        // The scene turns him; that is told once. Then it lets him go.
        let acked = c.tick;
        c.on_snapshot(
            &world,
            &snap(30, 0, acked, vec![own(mark, true, 180.0)]).encode(None),
        )
        .unwrap();
        assert_eq!(c.take_placed_yaw().map(f32::round), Some(180.0));
        c.on_snapshot(
            &world,
            &snap(31, 0, acked, vec![own(mark, true, 180.0)]).encode(None),
        )
        .unwrap();
        assert_eq!(c.take_placed_yaw(), None);
        let mut free = own(mark, false, 180.0);
        free.flags |= flags::PLACED;
        c.on_snapshot(&world, &snap(40, 0, acked, vec![free]).encode(None))
            .unwrap();
        assert!(!c.held());
        for _ in 0..8 {
            c.local_tick(&world, walk);
        }
        assert!((c.mover.mv.origin - mark).length() > 10.0, "he walks again");
        assert_eq!(c.stats.corrections_unexplained, 0);
    }

    #[test]
    fn far_bodies_glide_between_their_real_updates() {
        // A body beyond 1,536 u is listed every sixth tick; the snapshots between carry its
        // last record forward. The track keeps only the real updates and glides between them.
        let world = BoxWorld::floor();
        let mut c = client(1);
        let mk = |tick: u32, x: f32| {
            let mut other = own_state(Vec3::new(x, 0.0, 24.0), Vec3::ZERO, true, true);
            other.id = 2;
            other.vel = None;
            other.health = None;
            snap(
                tick,
                0,
                0,
                vec![own_state(Vec3::ZERO, Vec3::ZERO, true, true), other],
            )
        };
        let feed = |c: &mut ClientState, tick: u32, x: f32| {
            c.on_snapshot(&world, &mk(tick, x).encode(None)).unwrap();
        };
        feed(&mut c, 100, 3000.0);
        for t in 101..106 {
            feed(&mut c, t, 3000.0);
        }
        feed(&mut c, 106, 3060.0);
        for t in 107..112 {
            feed(&mut c, t, 3060.0);
        }
        feed(&mut c, 112, 3120.0);
        assert_eq!(
            c.tracks()[&2].samples.len(),
            3,
            "one sample per real update"
        );
        let e = &c.others_at(103.0)[0];
        assert!((e.pos.x - 3030.0).abs() < 0.1, "{}", e.pos.x);
        assert!(e.vel.x > 0.0, "walking, not standing");
        let e = &c.others_at(109.0)[0];
        assert!((e.pos.x - 3090.0).abs() < 0.1, "{}", e.pos.x);

        // Standing still for a long while: no samples, but still shown where it is.
        for t in 113..=300 {
            feed(&mut c, t, 3120.0);
        }
        assert_eq!(c.tracks()[&2].samples.len(), 3);
        let e = &c.others_at(290.0)[0];
        assert!((e.pos.x - 3120.0).abs() < 0.1);
        // The first move after the rest starts from a rest sample one interval back (six
        // ticks in the far band), not from the sample of the stop long ago.
        for t in 301..306 {
            feed(&mut c, t, 3120.0);
        }
        feed(&mut c, 306, 3180.0);
        let samples: Vec<u32> = c.tracks()[&2].samples.iter().map(|s| s.0).collect();
        assert_eq!(samples, [100, 106, 112, 300, 306]);
        let e = &c.others_at(303.0)[0];
        assert!((e.pos.x - 3150.0).abs() < 0.1, "{}", e.pos.x);
    }

    /// A body `far` away as a zone tells of it at the combat rate to a client whose acks are
    /// three ticks old: by its band, and carried forward from the baseline on the ticks
    /// between (`Session::build_snapshot`). `body` is it at a tick, `each` sees the client
    /// after every tick.
    fn told_by_band(
        far: f32,
        ticks: u32,
        body: impl Fn(u32) -> EntityState,
        mut each: impl FnMut(u32, &ClientState),
    ) {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let own = own_state(Vec3::Z * 24.0, Vec3::ZERO, true, true);
        let mut sent: Vec<Snapshot> = Vec::new();
        for tick in 100..100 + ticks {
            let base = sent.iter().rev().nth(2);
            let carried = base
                .and_then(|b| b.find(2))
                .filter(|_| !crate::bands::band_scheduled(c.rate, tick, 2, far));
            let record = carried.copied().unwrap_or_else(|| body(tick));
            let told = snap(
                tick,
                base.map_or(0, |b| b.server_tick),
                0,
                vec![own, record],
            );
            c.on_snapshot(&world, &told.encode(base)).unwrap();
            sent.push(told);
            each(tick, &c);
        }
    }

    #[test]
    fn a_body_its_band_leaves_out_of_a_tick_is_not_put_back_to_the_baseline() {
        // A runner in each band (512 units, 1536, beyond), and one the zone has over the
        // first line and the client this side of it.
        for (far, zone_has_it) in [
            (300.0, 300.0),
            (1000.0, 1000.0),
            (3000.0, 3000.0),
            (480.0, 520.0),
        ] {
            let body = |tick: u32| EntityState {
                id: 2,
                vel: None,
                health: None,
                yaw: (tick % 3600) as u16,
                ..own_state(
                    Vec3::new(far, (tick - 100) as f32 * 4.5, 24.0),
                    Vec3::ZERO,
                    true,
                    true,
                )
            };
            let mut last = 0.0;
            told_by_band(zone_has_it, 200, body, |tick, c| {
                let e = c.others_at(c.render_tick(0.0))[0];
                let went = e.pos.y - last;
                last = e.pos.y;
                assert!(
                    tick < 120 || (went - 4.5).abs() < 0.3,
                    "{far} away, tick {tick}: it went {went:.2} units"
                );
            });
        }
    }

    #[test]
    fn a_body_that_is_again_as_the_baseline_had_it_is_shown_so() {
        // It reels for two ticks and stands as before: the zone has nothing to list then,
        // its baseline being from before the blow.
        use gm_core::sim::anim;
        for far in [300.0, 1000.0, 3000.0] {
            let body = |tick: u32| EntityState {
                id: 2,
                vel: None,
                health: None,
                anim: if (150..152).contains(&tick) {
                    anim::STAGGER
                } else {
                    anim::IDLE
                },
                ..own_state(Vec3::new(far, 0.0, 24.0), Vec3::ZERO, true, true)
            };
            let known = |c: &ClientState| c.tracks()[&2].samples.back().unwrap().1.anim;
            let mut reeled = 0;
            told_by_band(far, 80, body, |tick, c| {
                reeled += (known(c) == anim::STAGGER) as u32;
                assert!(
                    tick < 158 || known(c) == anim::IDLE,
                    "{far} away, tick {tick}"
                );
            });
            assert!(reeled <= 8, "{far} away: {reeled} ticks");
        }
    }

    /// A stroller of a 20 Hz town as frames of `fps` show it: walking `way` degrees at
    /// `speed`, its snapshots read by the first frame after they came, each `late(tick)`
    /// seconds after its tick, or never (`None`). A row a frame: how far time went on
    /// against the clock, where the body is, the way it goes (by its travel, and by the one
    /// tick's velocity).
    fn stroll(
        fps: f32,
        way: f32,
        speed: f32,
        late: impl Fn(u32) -> Option<f32>,
    ) -> Vec<(f64, Vec3, f32, f32)> {
        let world = BoxWorld::floor();
        let rate = TickRate::TOWN;
        let mut c = ClientState::new(1, rate, test_content::phase2_sheet(rate));
        let own = own_state(Vec3::ZERO, Vec3::ZERO, true, true);
        let (sin, cos) = way.to_radians().sin_cos();
        let at = |tick: u32| Vec3::new(cos, sin, 0.0) * (speed * tick as f32 * rate.dt());
        let degrees = |v: Vec3| v.y.atan2(v.x).to_degrees();
        let (mut shown, mut read_at, mut tick) = (Shown::default(), 0.0_f32, 0);
        let (mut last, mut rows) = (None, Vec::new());
        for frame in 0..(20.0 * fps) as u32 {
            let now = frame as f32 / fps;
            while late(tick + 1).map_or(now, |l| (tick + 1) as f32 * rate.dt() + l) <= now
                && (tick + 1) as f32 * rate.dt() <= now
            {
                tick += 1;
                if late(tick).is_none() {
                    continue;
                }
                let body = EntityState {
                    id: 2,
                    vel: None,
                    health: None,
                    anim: gm_core::sim::anim::RUN,
                    ..own_state(at(tick) + Vec3::Z * 24.0, Vec3::ZERO, true, true)
                };
                c.on_snapshot(&world, &snap(tick, 0, 0, vec![own, body]).encode(None))
                    .unwrap();
                read_at = now;
            }
            if tick == 0 {
                continue;
            }
            let extra = (now - read_at) / rate.dt();
            let t = shown.after(1.0 / fps, c.wanted_tick(extra), c.newest_tick, rate);
            let others = c.others_at(t);
            let e = others.first().expect("the stroller");
            if let Some(last) = last.replace(t) {
                let went = (t - last) * rate.dt() as f64 * fps as f64;
                let travel = c.travel(2, t).expect("known");
                rows.push((went, e.pos, degrees(travel), degrees(e.vel)));
            }
        }
        // (The first three seconds: the clock finds its place, the body its first travel.)
        rows.split_off((3.0 * fps) as usize)
    }

    #[test]
    fn a_walker_is_shown_at_one_pace_whenever_its_snapshots_come() {
        // On time but read by the next frame; up to twelve milliseconds late, now more and
        // now less; and one in forty lost, which has the delay grow and shrink by a tick.
        let wander = |tick: u32| (tick.wrapping_mul(2_654_435_761) >> 20) as f32 / 4096.0 * 0.012;
        for fps in [60.0, 75.0, 144.0] {
            for (what, most) in [("on time", 0.05), ("late", 0.05), ("lost", 0.26)] {
                let rows = stroll(fps, 33.0, 60.0, |tick| match what {
                    "on time" => Some(0.0),
                    "lost" if tick % 40 == 7 => None,
                    _ => Some(wander(tick)),
                });
                for (went, ..) in &rows {
                    assert!(
                        (went - 1.0).abs() < most,
                        "{what} at {fps} fps: a frame's time went {went:.2} times as fast"
                    );
                }
                // And the body goes as far as time does: it does not stand for a snapshot
                // that was lost.
                for w in rows.windows(2) {
                    let pace = (w[1].1 - w[0].1).length() * fps / 60.0;
                    assert!(
                        (0.6..1.5).contains(&pace),
                        "{what} at {fps} fps: it went {pace:.2} times as fast"
                    );
                }
            }
        }
    }

    #[test]
    fn the_way_a_walker_goes_is_read_over_more_than_a_tick() {
        for way in [3.0, 17.0, 33.0, 59.0, 80.0] {
            let rows = stroll(144.0, way, 60.0, |_| Some(0.0));
            let worst = |of: fn(&(f64, Vec3, f32, f32)) -> f32| {
                rows.iter().map(|r| (of(r) - way).abs()).fold(0.0, f32::max)
            };
            let (travel, tick) = (worst(|r| r.2), worst(|r| r.3));
            assert!(travel < 3.0, "at {way} degrees: off by {travel:.1}");
            assert!(
                tick > travel,
                "{tick:.1} by a tick, {travel:.1} by the travel"
            );
        }
        // Whoever stands goes nowhere, and whoever was put elsewhere did not travel there.
        assert!(
            stroll(60.0, 0.0, 0.0, |_| Some(0.0))
                .iter()
                .all(|r| r.2 == 0.0)
        );
    }

    #[test]
    fn a_zone_that_has_run_for_a_week_is_shown_as_smoothly_as_one_begun_now() {
        let rate = TickRate::COMBAT;
        let start = 7 * 86_400 * rate.hz();
        let (mut shown, mut last) = (Shown::default(), start as f64);
        for frame in 0..1000 {
            let ticks = frame as f64 / 144.0 * rate.hz() as f64;
            let t = shown.after(1.0 / 144.0, start as f64 + ticks, start + 10_000, rate);
            if frame > 0 {
                assert!((t - last - rate.hz() as f64 / 144.0).abs() < 1e-3, "{t}");
            }
            last = t;
        }
    }

    /// FEEL.md 3.1: a body's stance, its acted ability and its flags change when the render
    /// tick reaches the sample that changes them, the tick its sound is read at; only the
    /// place glides. (The nearer sample was drawn until 2026-12-24: the swing of a far body
    /// showed three ticks, 47 ms, before it was heard.)
    #[test]
    fn a_sample_s_state_takes_effect_at_its_own_tick() {
        use gm_core::sim::anim;
        let world = BoxWorld::floor();
        let mut c = client(1);
        let mk = |tick: u32, x: f32, anim: u8, acting: u16, crouched: bool| {
            let mut other = own_state(Vec3::new(x, 0.0, 24.0), Vec3::ZERO, true, true);
            (other.id, other.vel, other.health) = (2, None, None);
            (other.anim, other.acting) = (anim, acting);
            if crouched {
                other.flags |= flags::CROUCHED;
            }
            snap(
                tick,
                0,
                0,
                vec![own_state(Vec3::ZERO, Vec3::ZERO, true, true), other],
            )
        };
        // Far (every sixth tick): standing, then winding up as it steps, then crouched.
        for (tick, x, a, acting, crouched) in [
            (100, 3000.0, anim::IDLE, 0, false),
            (106, 3060.0, anim::WINDUP, 7, false),
            (112, 3120.0, anim::WINDUP, 7, true),
        ] {
            c.on_snapshot(&world, &mk(tick, x, a, acting, crouched).encode(None))
                .unwrap();
        }
        let at = |t: f32| c.others_at(t)[0];
        for t in [100.0, 103.0, 105.5, 105.99] {
            let e = at(t);
            assert_eq!((e.anim, e.acting), (anim::IDLE, 0), "at {t}");
            assert!(
                (e.pos.x - (3000.0 + (t - 100.0) * 10.0)).abs() < 0.1,
                "glides"
            );
        }
        let e = at(106.0);
        assert_eq!((e.anim, e.acting), (anim::WINDUP, 7));
        assert!(e.flags & flags::CROUCHED == 0);
        assert!(
            at(111.9).flags & flags::CROUCHED == 0,
            "not before its tick"
        );
        assert!(at(112.0).flags & flags::CROUCHED != 0);
    }

    #[test]
    fn the_delay_is_a_time_not_a_tick_count() {
        // The combat rate keeps its numbers exactly.
        assert_eq!(base_delay(TickRate::COMBAT), BASE_DELAY_TICKS);
        assert_eq!(max_delay(TickRate::COMBAT), MAX_DELAY_TICKS);
        // A 20 Hz town shows others 100 ms behind (not 300), at most 250 ms under loss.
        assert_eq!(base_delay(TickRate::TOWN), 2);
        assert_eq!(max_delay(TickRate::TOWN), 5);
        for hz in [1, 10, 20, 30, 64, 128] {
            let rate = TickRate::new(hz);
            assert!(base_delay(rate) >= 2 && max_delay(rate) >= base_delay(rate) + 2);
        }
    }

    #[test]
    fn gaps_widen_the_delay_and_it_shrinks_back() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let own = own_state(Vec3::ZERO, Vec3::ZERO, true, true);
        c.on_snapshot(&world, &snap(1, 0, 0, vec![own]).encode(None))
            .unwrap();
        c.on_snapshot(&world, &snap(4, 0, 0, vec![own]).encode(None))
            .unwrap();
        assert_eq!(c.stats.gaps, 1);
        assert_eq!(c.stats.max_gap, 2);
        assert_eq!(c.delay_ticks, 7);
        for t in 5..200 {
            c.on_snapshot(&world, &snap(t, 0, 0, vec![own]).encode(None))
                .unwrap();
        }
        assert_eq!(c.delay_ticks, BASE_DELAY_TICKS);
        // Stale and duplicate snapshots are ignored.
        c.on_snapshot(&world, &snap(150, 0, 0, vec![own]).encode(None))
            .unwrap();
        assert_eq!(c.stats.stale_snapshots, 1);
    }

    /// A client that makes `made` frames, each answered at once by a snapshot that says
    /// the zone has run the frame before it and has `spare` to spare.
    fn played(c: &mut ClientState, floor: &BoxWorld, server: &mut u32, made: u32, spare: i8) {
        let at = Vec3::new(0.0, 0.0, 24.0);
        for _ in 0..made {
            c.local_tick(floor, Input::default());
            *server += 1;
            let mut s = snap(
                *server,
                0,
                c.tick - 1,
                vec![own_state(at, Vec3::ZERO, true, true)],
            );
            s.input_spare = spare;
            c.on_snapshot(floor, &s.encode(None)).unwrap();
        }
    }

    /// PROTOCOL.md 7.1: the zone lived the body's ticks itself while the client made no
    /// frame (a hidden tab). The first frame made after a snapshot that says so has a
    /// number past the zone's clock, the body is where the zone has it, and the datagram
    /// begins a new run of frames.
    #[test]
    fn the_clock_is_the_zones_after_the_zone_has_lived_past_it() {
        let floor = BoxWorld::floor();
        let mut c = client(1);
        let mut server = 100;
        played(&mut c, &floor, &mut server, 40, 0);
        assert_eq!((c.tick, c.stats.clock_jumps), (40, 0));
        // Two snapshots at once, as a page shown again hears them: the newer one counts.
        let fell = Vec3::new(0.0, 0.0, 24.0) + Vec3::X * 64.0;
        for (tick, lived) in [(700, 600), (740, 640)] {
            let mut s = snap(
                tick,
                0,
                lived,
                vec![own_state(fell, Vec3::ZERO, true, true)],
            );
            s.input_spare = -100;
            c.on_snapshot(&floor, &s.encode(None)).unwrap();
        }
        assert_eq!(c.tick, 40, "not before a frame is made");
        assert!(
            (c.mover.mv.origin - fell).length() < 0.5,
            "the body is the zone's"
        );
        let d = c.local_tick(&floor, Input::default());
        // No number was in flight (every frame above was answered as it was made): the
        // zone's clock and one, and the frame after it.
        assert_eq!(c.tick, 640 + 1 + 1);
        assert_eq!(c.stats.clock_jumps, 1);
        assert_eq!(d.frames().map(|(t, _)| t).collect::<Vec<_>>(), [642]);
        // The numbers jumped were lived idle here as in the zone: its word for them is
        // what was predicted.
        let before = c.stats.corrections;
        let mut s = snap(741, 0, 641, vec![own_state(fell, Vec3::ZERO, true, true)]);
        s.input_spare = 0;
        c.on_snapshot(&floor, &s.encode(None)).unwrap();
        assert_eq!(c.stats.corrections, before);
    }

    /// PROTOCOL.md 7.1: a client that lost time (a hitch of a fifth of a second) numbers
    /// the frames it makes now after the time lost, before any word of the zone's: the
    /// numbers in between are lived idle here as the zone lives them, the run of frames
    /// begins anew, and the zone's word, where it has one, counts before the client's.
    #[test]
    fn time_lost_is_skipped_before_the_next_frame() {
        let floor = BoxWorld::floor();
        let mut c = client(1);
        c.lost(500);
        assert_eq!(c.local_tick(&floor, Input::default()).frames().count(), 1);
        assert_eq!(
            (c.tick, c.stats.clock_jumps),
            (1, 0),
            "no clock yet to lose"
        );
        let mut server = 100;
        played(&mut c, &floor, &mut server, 39, 0);
        assert_eq!(c.tick, 40);
        c.lost(12);
        c.lost(0);
        assert_eq!(c.tick, 40, "not before a frame is made");
        let d = c.local_tick(&floor, Input::default());
        assert_eq!((c.tick, c.stats.clock_jumps), (53, 1));
        assert_eq!(d.frames().map(|(t, _)| t).collect::<Vec<_>>(), [53]);
        assert_eq!(c.local_tick(&floor, Input::default()).frames().count(), 2);
        assert_eq!((c.tick, c.stats.clock_jumps), (54, 1), "once");
        // The zone lived the numbers idle too: its word for one of them corrects nothing.
        let before = c.stats.corrections;
        let at = Vec3::new(0.0, 0.0, 24.0);
        let s = snap(141, 0, 47, vec![own_state(at, Vec3::ZERO, true, true)]);
        c.on_snapshot(&floor, &s.encode(None)).unwrap();
        assert_eq!(c.stats.corrections, before);
        // The zone's word of a longer silence than the client knew of is taken first.
        let mut s = snap(300, 0, 200, vec![own_state(at, Vec3::ZERO, true, true)]);
        s.input_spare = -100;
        c.on_snapshot(&floor, &s.encode(None)).unwrap();
        c.lost(20);
        c.local_tick(&floor, Input::default());
        assert_eq!((c.tick, c.stats.clock_jumps), (200 + 1 + 1, 2));
    }

    /// PROTOCOL.md 7.1: frames that come for numbers the zone has lived (a hitch not long
    /// enough for the zone's clock to pass the own, a way grown longer) put the clock
    /// forward, once; one snapshot about an old number does not.
    #[test]
    fn frames_that_come_too_late_put_the_clock_forward_once() {
        let floor = BoxWorld::floor();
        let mut c = client(1);
        let mut server = 100;
        played(&mut c, &floor, &mut server, 40, 0);
        // Ten frames on their way, slowly. The zone's clock went on meanwhile (it waited,
        // then lived the ticks): the newest number it has is the same.
        for _ in 0..10 {
            c.local_tick(&floor, Input::default());
        }
        let at = Vec3::new(0.0, 0.0, 24.0);
        let mut told = |c: &mut ClientState, lived: u32, newest: u32| {
            server += 1;
            let mut s = snap(
                server,
                0,
                lived,
                vec![own_state(at, Vec3::ZERO, true, true)],
            );
            s.input_spare = (newest as i32 - lived as i32 - 1) as i8;
            c.on_snapshot(&floor, &s.encode(None)).unwrap();
        };
        told(&mut c, 44, 40);
        assert_eq!(
            (c.tick, c.stats.clock_jumps),
            (50, 0),
            "nothing new came late"
        );
        // The first of the ten came, four numbers late: by them and one, and what the
        // zone makes up.
        told(&mut c, 45, 41);
        assert_eq!(c.stats.clock_jumps, 1);
        assert_eq!(c.tick, 50 + 5 + MADE_UP);
        // What the zone says of numbers made before the jump is of the old clock.
        told(&mut c, 46, 42);
        told(&mut c, 47, 43);
        assert_eq!(c.stats.clock_jumps, 1);
    }

    /// PROTOCOL.md 7.1: a clock that runs fast has more frames waiting at the zone than
    /// it needs; after a second of snapshots that say so it is asked to wait, and not
    /// for less.
    #[test]
    fn a_clock_with_frames_to_spare_is_asked_to_wait() {
        let floor = BoxWorld::floor();
        let mut c = client(1);
        let mut server = 100;
        played(&mut c, &floor, &mut server, 200, 1);
        assert_eq!(c.take_slip(), 0, "one to spare is a cushion");
        played(&mut c, &floor, &mut server, 64, 3);
        assert_eq!(c.take_slip(), 0, "not for a second that began with less");
        played(&mut c, &floor, &mut server, 64, 3);
        assert_eq!(c.take_slip(), 2, "down to one to spare");
        assert_eq!(c.take_slip(), 0, "asked once");
        assert_eq!(c.stats.clock_jumps, 0);
    }

    #[test]
    fn input_datagrams_carry_the_last_four_frames() {
        let world = BoxWorld::floor();
        let mut c = client(1);
        let d = c.local_tick(&world, Input::default());
        assert_eq!((d.first_tick, d.count), (1, 1));
        for i in 0..6 {
            let d = c.local_tick(
                &world,
                Input {
                    buttons: if i == 5 { buttons::JUMP } else { 0 },
                    ..Default::default()
                },
            );
            assert_eq!(d.last_tick(), c.tick);
        }
        let d = c.local_tick(&world, Input::default());
        assert_eq!(d.count, 4);
        assert_eq!(d.first_tick, 5);
        assert_eq!(d.frames[2].buttons, buttons::JUMP);
    }

    #[test]
    fn angle_lerp_takes_the_short_way() {
        assert!((lerp_angle(350.0, 10.0, 0.5) - 0.0).abs() < 1e-4);
        assert!((lerp_angle(10.0, 350.0, 0.5) - 0.0).abs() < 1e-4);
        assert!((lerp_angle(0.0, 180.0, 0.25) - 45.0).abs() < 1e-4);
    }
}
