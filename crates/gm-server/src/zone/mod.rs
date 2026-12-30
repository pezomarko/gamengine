//! The zone process: tick loop over `gm_core::sim::Zone`, sessions, snapshots and reports.

mod arrivals;
mod build;
mod conduct;
mod events;
mod fixtures;
mod gear;
mod lend;
#[cfg(test)]
mod look_tests;
mod market;
mod minds;
mod order;
mod outcomes;
mod practice;
mod press;
mod questions;
mod raid;
mod rest;
mod rite;
mod run;
mod scenes;
mod shrine;
mod smithy;
mod snapshot;
mod social;
mod step;
mod travel;
mod water;
pub mod words;
use words::{W, w};

use run::Run;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use glam::Vec3;
use gm_ai::director::{
    CompanionSpec, CreatureSpawn, Director, DirectorEvent, EncounterState, encounter_base,
};
use gm_core::build::{Build, ContentPack};
use gm_core::sim::{HitKind, MAX_CLAIMED_VIEW_LAG, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::trace::{Contents, Hull};
use gm_core::tuning::Tuning;
use gm_core::vocab::EntityId;
use gm_net::control::{
    self, BodyKind, BuildChoice, FromZone, GmNews, GmOp, Look, PlayerEntry, SquadEntry, StallEntry,
    stall_in_reach, trade_in_reach,
};
use rayon::prelude::*;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;
use tracing::{info, warn};

use crate::hub_link::HubLink;
use crate::net::{ClientEvent, EVENT_CHANNEL, HubJoin, JoinInfo, NetConfig, PartyAsk, accept_loop};
use crate::party::ZoneParties;
use crate::recorder::{Recorder, RecorderConfig, Written};
use crate::session::{PvsCache, Session, TickTable};
use gm_hub_proto::protocol::{
    CharacterId, CharacterState, GearReading, ModelId, ModelRef, PartyNews, PartyReading,
    PartyReply, PartyState, SayTo, StackReading, StallSummary, ZonePartyOp, ZoneTicket, now_secs,
};
use gm_net::input::InputDatagram;
use gm_net::link::Link;
use gm_replay::RosterEntry;

/// Zones save every character this often (HUB.md 3.2).
pub const SAVE_EVERY: Duration = Duration::from_secs(30);
/// A ghost waits this long for the other zone's claim (HUB.md 3.3).
pub const GHOST_TIMEOUT: Duration = Duration::from_secs(10);
/// A revoked model is remembered this long, so a claim that raced the takedown cannot bring
/// it back (MODELS.md 7).
pub const REVOKED_MEMORY: Duration = Duration::from_secs(60);
use crate::tick::{TickMetrics, TickScheduler};
use crate::world::ZoneWorld;

pub struct ZoneConfig {
    pub rate: TickRate,
    pub open: bool,
    pub seed: u64,
    pub max_players: usize,
    pub report_every: Duration,
    /// Stop after this many ticks (tests and benchmarks).
    pub max_ticks: Option<u64>,
    /// Latest report, for tests and dashboards.
    pub report_tx: Option<watch::Sender<ZoneReport>>,
    /// Abilities and preset builds (MATRIX.md 10).
    pub content: ContentPack,
    /// The looks of the content (CONTENT.md 6): the prop keys a `Look` indexes, and what
    /// each template and primary is held as. Empty: nobody holds anything.
    pub looks: gm_content::looks::Looks,
    /// Preset given to clients that ask for none.
    pub default_build: String,
    /// The hub this zone runs under (HUB.md); `None` = open development zone.
    pub hub: Option<Arc<HubLink>>,
    /// A wild zone (COMPANIONS.md 3.1): every human is team 1 and the map's creatures stand
    /// on their posts. Otherwise a team zone, as the arena.
    pub wild: bool,
    /// Peace for the unbound in a wild zone that is a map (`--peace-for-unbound`, WORLD.md
    /// 16): the Dungeon on the land's journey stack. On land a wild zone keeps it anyway.
    pub peace_for_unbound: bool,
    /// The whole zone is friendly ground (SKILLS.md 2.2): a town. A place of any zone can
    /// be, by its map (`gm_area` with `friendly`, a land's zone with `gm_friendly`).
    pub friendly: bool,
    /// Companions come along with their commanders (COMPANIONS.md 3.2).
    pub squads: bool,
    /// Preset builds the zone lends to fill squad slots hires left empty (tutorial zones).
    pub recruits: Vec<String>,
    /// On land, the zones of the land (by key) inside which the recruits are lent, and let go
    /// past `LEND_MARGIN` (`zone/lend.rs`) outside every one of them (COMPANIONS.md 3.4).
    /// None on a map, which lends everywhere.
    pub lend_in: Vec<String>,
    /// With `lend_in`: the trials a commander's journey has passed before it is lent there
    /// (`rite`, a bound character, on the journey's stack: COMPANIONS.md 3.4). A body the
    /// zone has no reading of (no hub) is lent.
    pub lend_after: Vec<String>,
    /// With `lend_in`: the most squads lent there at once (`--lend-most`, COMPANIONS.md 3.4,
    /// 2026-12-27); a bound character who comes while that many are out waits, in the order
    /// it came, and is told so once. None: no bound.
    pub lend_most: Option<usize>,
    /// With `lend_most`: how long a commander's player does nothing (no frame that differs
    /// from the one before it) before its lent recruits go to one who waits (`--lend-idle`,
    /// seconds; three minutes).
    pub lend_idle: Duration,
    /// Every arrival starts at the map's spawns; a saved position is not resumed. For
    /// dungeons: nobody logs out past the gate and comes back at the boss's feet.
    pub arrive_at_entry: bool,
    /// On land (docs/WORLD.md 5): the places an arrival that has no place of its own is put
    /// at, in turn, by name (a zone of the land or a `gm_area`'s key); none: the first spawn.
    /// A map's arrivals take a free spawn of their team, as before.
    pub arrive_at: Vec<String>,
    /// On land: who is sent whom under the open sky (WORLD.md 6), its numbers.
    pub sky: crate::sky::OpenSky,
    /// On land: every tick one client's sent bodies are looked at, each by a line of sight
    /// from its eye (the game's own, `sees`), and those that none reaches are counted: what
    /// the open sky sends through hills and walls (WORLD.md 6, 11). Costs traces; off but
    /// for that measurement.
    pub sky_probe: bool,
    /// Record fights between players and reports as replays (ANTICHEAT.md 3); the live aim
    /// statistics run with it.
    pub replay: Option<ReplayConfig>,
    /// What a body wears does not change until it has neither dealt nor taken damage for
    /// this long (ITEMS.md 5).
    pub gear_after_fight: Duration,
    /// Characters that are game masters here whatever the hub says (GM.md 1): an open
    /// zone's way, and a hand for tests.
    pub gm_names: Vec<String>,
    /// Whose stall's keeper is drawn in which official look (CONTENT.md 3.2: a trader's):
    /// the owner's name and the look's key. Everybody else's keeper is the owner.
    pub keeper_looks: Vec<(String, String)>,
    /// Where the game masters' tuning is read from at the start and written after every
    /// change (GM.md 3); none: a tuning lives as long as the zone.
    pub tuning_file: Option<std::path::PathBuf>,
    /// How long a lost raider's place is kept, in seconds, in place of what the raid's row
    /// says (START.md 5, "Doors"; `--raid-empty-secs`): 0, a dungeon whose last raider's
    /// line dropped is new at once.
    pub raid_empty: Option<u16>,
    /// How long the zone waits for the hub's answer to a change of build before it tells
    /// the player that the answer is late (`HUB_PATIENCE`, as for a buy or a wear; a test
    /// does not wait ten seconds).
    pub build_patience: Duration,
}

/// Where replays go and how much of them an hour may hold.
#[derive(Clone, Debug)]
pub struct ReplayConfig {
    pub dir: std::path::PathBuf,
    /// Bytes of fight files per hour, before compression; reports are always written.
    pub bytes_per_hour: u64,
    /// The zone's name in file names and headers.
    pub zone: String,
}

impl Default for ZoneConfig {
    fn default() -> Self {
        ZoneConfig {
            rate: TickRate::COMBAT,
            open: true,
            seed: 1,
            max_players: 64,
            report_every: Duration::from_secs(5),
            max_ticks: None,
            report_tx: None,
            content: gm_core::sim::test_content::pack(TickRate::COMBAT),
            looks: Default::default(),
            default_build: "blade".into(),
            hub: None,
            wild: false,
            peace_for_unbound: false,
            friendly: false,
            squads: false,
            recruits: Vec::new(),
            lend_in: Vec::new(),
            lend_after: Vec::new(),
            lend_most: None,
            lend_idle: Duration::from_secs(180),
            arrive_at_entry: false,
            arrive_at: Vec::new(),
            sky: Default::default(),
            sky_probe: false,
            replay: None,
            gear_after_fight: GEAR_AFTER_FIGHT,
            keeper_looks: Vec::new(),
            gm_names: Vec::new(),
            tuning_file: None,
            raid_empty: None,
            build_patience: HUB_PATIENCE,
        }
    }
}

/// A body that left can still be reported for this long (ANTICHEAT.md 5).
const REPORTABLE_AFTER_LEAVE: Duration = Duration::from_secs(120);
/// Chat lines a zone relays: this many a second over time, this many at once
/// (PROTOCOL.md 8). Past it lines are dropped.
const ZONE_CHAT_PER_SEC: f32 = 10.0;
const ZONE_CHAT_BURST: f32 = 30.0;

/// What a replay keeps of a simulation event (ANTICHEAT.md 3.1).
fn replay_event(ev: &ZoneEvent) -> Option<gm_replay::Event> {
    use gm_replay::{Event, Hit};
    Some(match *ev {
        ZoneEvent::Hit {
            attacker,
            target,
            amount,
            kind,
            absorbed,
            ..
        } => Event::Hit {
            attacker,
            target,
            amount,
            kind: match kind {
                HitKind::Melee => Hit::Melee,
                HitKind::Projectile => Hit::Projectile,
                HitKind::Area => Hit::Area,
                HitKind::Dot => Hit::Dot,
            },
            absorbed,
        },
        ZoneEvent::Killed { victim, killer, .. } => Event::Killed { victim, killer },
        ZoneEvent::Parried {
            defender, attacker, ..
        } => Event::Parried { defender, attacker },
        ZoneEvent::GuardBroken { defender: id, .. } => Event::GuardBroken(id),
        ZoneEvent::Respawned(id) => Event::Respawned(id),
        ZoneEvent::ProjectileSpawned {
            id,
            owner,
            view_lag: lag,
            lag: honoured,
            speed,
            gravity,
            lifetime,
            origin,
            ..
        } => Event::Shot {
            projectile: id,
            owner,
            origin: origin.into(),
            speed,
            gravity,
            lifetime,
            lag,
            honoured,
        },
        _ => return None,
    })
}

/// Say what a replay file holds: one line for the file, one per participant.
/// A client's body leaves the zone for good (its session ended, another zone claimed it,
/// its ghost ran out, it joined again): its aim numbers are logged and go to the hub
/// (ANTICHEAT.md 4.3), and it can still be reported for a while.
fn depart(
    recorder: &mut Option<Recorder>,
    hub: Option<&Arc<HubLink>>,
    recent_left: &mut Vec<(EntityId, CharacterId, Instant)>,
    id: EntityId,
    character: Option<CharacterId>,
) {
    recent_left.retain(|(_, _, at)| at.elapsed() < REPORTABLE_AFTER_LEAVE);
    recent_left.push((id, character.unwrap_or(0), Instant::now()));
    let Some(rec) = recorder else {
        return;
    };
    let name = rec.entry(id).map_or_else(String::new, |e| e.name.clone());
    let aim = rec.analyser.take(id);
    info!(entity = id, name = %name, "aim at leave: {}", aim.line());
    if let (Some(link), Some(character)) = (hub, character)
        && !aim.is_empty()
    {
        let link = link.clone();
        tokio::spawn(async move { link.aim(character, aim).await });
    }
}

fn replay_written(w: &Written) {
    info!(
        path = %w.path.display(),
        reason = ?w.header.reason,
        bytes = w.bytes.len(),
        seconds = format_args!("{:.1}", w.seconds),
        kills = w.kills,
        damage = w.damage,
        participants = w.participants.len(),
        "replay written"
    );
    for (who, aim) in &w.participants {
        info!(file = %w.path.display(), name = %who.name, "replay aim: {}", aim.line());
    }
}

/// What a body holds (LOOK.md 6.1): the model of the weapon it wears, else the prop of
/// its primary ability, else nothing; as an index into the pack's prop list. In the gun
/// mode (MODES.md 3.7) the hand is the weapon switched to, `1 2 3`, whatever is worn:
/// the prop of the ability in hand.
/// The stacks of a reading, as the simulation takes them (MODES.md 11.2).
fn stacks_of(reading: &GearReading) -> Vec<(String, u32, Option<i32>)> {
    reading
        .stacks
        .iter()
        .map(|s| (s.template.clone(), s.quantity, s.heals))
        .collect()
}

/// The body `id` spent `quantity` of its stacks that `which` picks (MODES.md 11.2), the
/// first first: the zone's copy is lowered at once (the next spend picks the right rows),
/// and the hub is told once per row; each reading comes back as a `Worn` nobody waits for.
/// The simulation's reserve is the sum of the stacks, so a spend may span two of them;
/// asked of one row for more than it holds, the hub would refuse and its reading would
/// hand the rounds back.
fn consume_stack(
    cfg: &ZoneConfig,
    hub_slots: &mut BTreeMap<EntityId, HubSlot>,
    event_tx: &mpsc::Sender<ClientEvent>,
    id: EntityId,
    which: impl Fn(&StackReading) -> bool,
    quantity: u32,
) {
    let Some(link) = cfg.hub.clone() else {
        return;
    };
    let Some(slot) = hub_slots.get_mut(&id) else {
        return;
    };
    let character = slot.character;
    let mut left = quantity;
    for stack in slot
        .stacks
        .iter_mut()
        .filter(|s| s.quantity > 0 && which(s))
    {
        if left == 0 {
            break;
        }
        let take = left.min(stack.quantity);
        let item = stack.item;
        stack.quantity -= take;
        left -= take;
        let link = link.clone();
        let tx = event_tx.clone();
        tokio::spawn(async move {
            let result = link.consume(character, item, take).await;
            if let Err(why) = &result {
                warn!(character, item, quantity = take, %why, "consume");
            }
            let _ = tx
                .send(ClientEvent::Worn {
                    id,
                    character,
                    item: 0,
                    result,
                    tell: false,
                })
                .await;
        });
    }
    if left > 0 {
        warn!(
            character,
            quantity, left, "consume: more spent than the stacks carried"
        );
    }
}

fn look_of(
    looks: &gm_content::looks::Looks,
    pack: &ContentPack,
    zone: &Zone,
    hub_slots: &std::collections::BTreeMap<u32, HubSlot>,
    sheaths: &HashMap<EntityId, bool>,
    body: u32,
) -> Look {
    let player = zone.player(body);
    if let Some(p) = player
        && p.sheet.kit.mode == gm_core::vocab::Mode::Fps
    {
        let in_hand = p
            .mover
            .in_hand(&p.sheet.kit)
            .and_then(|slot| p.sheet.kit.abilities.get(slot as usize))
            .map(|a| a.id.0.saturating_sub(1));
        let dressed = hub_slots.get(&body).map_or(Look::EMPTY, |slot| Look {
            off: gm_content::worn::left_beside(looks, pack, in_hand, &slot.templates()[1]),
            body: slot.look,
            ..worn_look(looks, slot.templates(), false)
        });
        return Look {
            held: looks.held(None, in_hand.map(usize::from)),
            sheathed: false,
            ..dressed
        };
    }
    // Out of a fight the weapon rests on the back (LOOK.md 6.7): the sheath pass of the
    // tick loop keeps the state; a body it has not judged yet stands as it entered, armed.
    let sheathed = sheaths.get(&body).copied().unwrap_or(false);
    match hub_slots.get(&body) {
        Some(slot) => Look {
            body: slot.look,
            ..worn_look(looks, slot.templates(), sheathed)
        },
        None => Look {
            sheathed,
            ..Look::EMPTY
        },
    }
}

/// The look of a character by the templates it wears. The hands hold what is worn in them
/// and nothing else (LOOK.md 6.1, 6.5): no sword in the inventory, no sword in the hand.
/// The body (LOOK.md 6.6, EQUIPMENT.md 5.2): an overlay a place, in the wire's order.
fn worn_look(
    looks: &gm_content::looks::Looks,
    worn: &[String; gm_hub_proto::protocol::PLACES],
    sheathed: bool,
) -> Look {
    let at = |place: usize| Some(worn[place].as_str()).filter(|t| !t.is_empty());
    Look {
        held: looks.held(at(0), None),
        worn: std::array::from_fn(|i| looks.worn(at(gm_hub_proto::protocol::BODY_INDICES[i]))),
        off: looks.off(at(1)),
        sheathed,
        body: Look::NONE,
    }
}

/// Whether a directed body's weapon rests on its back out of a fight, as a player's does
/// (LOOK.md 6.7): a lent companion's always, a creature's when its row says `sheathes`
/// (the sparring masters). The Warden's people stand ready.
fn rests(looks: &gm_content::looks::Looks, pack: &ContentPack, kind: gm_ai::BodyKind) -> bool {
    match kind {
        gm_ai::BodyKind::Creature { def } => pack
            .creatures
            .get(def as usize)
            .and_then(|d| looks.creatures.iter().find(|c| c.key == d.key))
            .is_some_and(|c| c.worn.sheathes),
        gm_ai::BodyKind::Companion { .. } => true,
        gm_ai::BodyKind::Human => false,
    }
}

/// The look of a body the director drives, which no hub dresses (CONTENT.md 3.2): its
/// creature's row, or the preset a companion's build is, says who it is drawn as and what
/// its hands hold; without a word there it holds the prop of its primary. One that rests
/// (`rests`) is announced at ease, its weapon on its back: the sheath pass draws it.
#[cfg(test)]
fn directed_look(
    looks: &gm_content::looks::Looks,
    pack: &ContentPack,
    zone: &Zone,
    body: u32,
    kind: gm_ai::BodyKind,
) -> Look {
    directed_look_as(looks, pack, zone, body, (kind, false), None)
}

/// `directed_look`, with whether it is somebody hired and what the sheath pass knows of it
/// (`sheaths`). One hired is a character and has a face of their own (PARTY.md 7): they are
/// drawn as the body they are, not as the preset their build may be, whose `model` is for
/// the companions the zone lends (CONTENT.md 3.2).
fn directed_look_as(
    looks: &gm_content::looks::Looks,
    pack: &ContentPack,
    zone: &Zone,
    body: u32,
    (kind, hired): (gm_ai::BodyKind, bool),
    sheaths: Option<&HashMap<EntityId, bool>>,
) -> Look {
    let Some(p) = zone.player(body) else {
        return Look::EMPTY;
    };
    let (named, wears) = match kind {
        gm_ai::BodyKind::Creature { def } => {
            let def = pack.creatures.get(def as usize);
            let row = def.and_then(|d| looks.creatures.iter().find(|c| c.key == d.key));
            (row.map(|c| &c.worn), def.map(|d| &d.wears))
        }
        _ => {
            let preset = pack.builds.iter().find(|b| b.build == p.sheet.build);
            let row = preset.and_then(|n| looks.builds.iter().find(|b| b.name == n.name));
            (row.map(|b| &b.worn), None)
        }
    };
    let primary = p.sheet.kit.abilities.first();
    let primary = primary.map(|a| a.id.0.saturating_sub(1) as usize);
    let wear = |i: usize| wears.map(|w| w[i].as_str()).filter(|t| !t.is_empty());
    Look {
        held: match named.and_then(|n| n.holds.as_deref()) {
            Some(template) => looks.held(Some(template), None),
            None => looks.held(None, primary),
        },
        worn: std::array::from_fn(|i| looks.worn(wear(i))),
        off: looks.off(named.and_then(|n| n.off.as_deref())),
        sheathed: rests(looks, pack, kind)
            && sheaths.and_then(|s| s.get(&body)).copied().unwrap_or(true),
        body: named
            .filter(|_| !hired)
            .and_then(|n| n.model.as_deref())
            .map_or(Look::NONE, |m| looks.prop_index(m)),
    }
}

/// Whether a body's weapon rests on its back (LOOK.md 6.7, EQUIPMENT.md 5.3): it has
/// neither dealt nor taken damage nor begun a swing or a cast for the fight lock's ten
/// seconds (`GEAR_AFTER_FIGHT`, ITEMS.md 5: the one timer the body keeps). `armed_at` is
/// the tick it last did either, as the pass remembers it; a dead body keeps its state.
fn sheathed_now(
    p: &gm_core::sim::Player,
    armed_at: &mut Option<gm_core::tick::Tick>,
    now: gm_core::tick::Tick,
    fight: gm_core::tick::Tick,
) -> bool {
    if p.acting != 0 {
        *armed_at = Some(now);
    }
    if let Some(at) = p.fought_at
        && armed_at.is_none_or(|a| gm_core::sim::tick_delta(at, a) > 0)
    {
        *armed_at = Some(at);
    }
    !armed_at.is_some_and(|at| (gm_core::sim::tick_delta(now, at).max(0) as u32) < fight)
}

fn wire_kind(kind: gm_ai::BodyKind) -> BodyKind {
    match kind {
        gm_ai::BodyKind::Human => BodyKind::Human,
        gm_ai::BodyKind::Companion { owner } => BodyKind::Companion { owner },
        gm_ai::BodyKind::Creature { def } => BodyKind::Creature { def },
    }
}

fn wire_order(order: gm_ai::Order) -> control::Order {
    match order {
        gm_ai::Order::Follow => control::Order::Follow,
        gm_ai::Order::Hold => control::Order::Hold,
        gm_ai::Order::MoveTo(p) => control::Order::MoveTo(p.into()),
        gm_ai::Order::Attack(id) => control::Order::Attack(id),
    }
}

fn ai_order(order: control::Order) -> gm_ai::Order {
    match order {
        control::Order::Follow => gm_ai::Order::Follow,
        control::Order::Hold => gm_ai::Order::Hold,
        control::Order::MoveTo(p) => gm_ai::Order::MoveTo(p.into()),
        control::Order::Attack(id) => gm_ai::Order::Attack(id),
    }
}

/// A commander's squad as its client is told.
fn squad_entries(director: &Director, zone: &Zone, commander: EntityId) -> Vec<SquadEntry> {
    director
        .squad(commander)
        .iter()
        .map(|m| SquadEntry {
            id: m.id,
            name: m.name.clone(),
            role: m.role() as u8,
            order: wire_order(m.mind.order()),
            max_health: zone
                .player(m.id)
                .map_or(0, |p| p.max_health().clamp(0, u16::MAX as i32) as u16),
            recruit: m.recruit,
            doing: match m.mind.doing() {
                gm_ai::Doing::Follow => control::Doing::Follow,
                gm_ai::Doing::Hold => control::Doing::Hold,
                gm_ai::Doing::Move => control::Doing::Move,
                gm_ai::Doing::Fight(id) => control::Doing::Fight(id),
                gm_ai::Doing::Heal(id) => control::Doing::Heal(id),
                gm_ai::Doing::Wait(id) => control::Doing::Wait(id),
                gm_ai::Doing::Holds(id) => control::Doing::Holds(id),
                gm_ai::Doing::Spent => control::Doing::Spent,
                gm_ai::Doing::Rests => control::Doing::Rests,
            },
        })
        .collect()
}

/// A recruit's name: the preset's, capitalised.
fn recruit_name(preset: &str) -> String {
    let mut c = preset.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => "Recruit".into(),
    }
}

/// Hub bookkeeping of one session.
struct HubSlot {
    character: CharacterId,
    joined: Instant,
    play_seconds_before: u32,
    last_save: Instant,
    /// Set when a travel ticket went out; the body is a ghost until the claim or the timeout.
    ghost_since: Option<Instant>,
    /// Another zone claimed the character: no save on leave.
    claimed_elsewhere: bool,
    /// The number of the hub's reading of its gear that the body has (ITEMS.md 3.3): a
    /// reading with a smaller number that arrives later changes nothing.
    gear_seq: u64,
    /// The number of the build the body wears, or waits to wear (MATRIX.md 25.2): a
    /// build of the hub's is applied only when its number is larger, and a reading that
    /// names a larger one makes the zone ask for the build.
    build_seq: u64,
    /// The templates worn by place (`PLACE_NAMES`), from the same reading (LOOK.md 6.2):
    /// what it holds and wears.
    worn: [String; gm_hub_proto::protocol::PLACES],
    /// The stacks it carries, from the same reading (MODES.md 11.2): the firearms'
    /// reserves and the kits, and which item row each is, for the hub's books.
    stacks: Vec<StackReading>,
    /// Its item bar, from the same reading (LOOK.md 3.2): the template on each cell.
    bar: Vec<Option<String>>,
    /// Its Essence, from the same reading (SKILLS.md 4).
    essence: Option<gm_hub_proto::protocol::Essence>,
    /// The cells it has not earned, from the same reading (SKILLS.md 5).
    locked: u8,
    /// Where it stands on its journey, from the same reading (START.md 5): told to its
    /// client at the join and whenever a reading changes it.
    journey: gm_net::control::Journey,
    /// Its first blow was reported to the hub from here (the trial `arrival`): the
    /// reading that carries the pass is on its way.
    arrival_reported: bool,
    /// The number of the build the rite's card last showed this body (START.md 3.2):
    /// what its bind names, so that the hub fixes the build that was shown or nothing.
    /// None: no card was shown to it here.
    rite_card: Option<u64>,
    /// The rounds in each firearm this body had in a hand when its build changed, by
    /// ability (`AbilityId`), as the last change found them (`zone/build.rs`): a gun that
    /// a change of mode takes out of the hands and another brings back has no more rounds
    /// in it than it left with. One no change ever found in a hand comes loaded, as a gun
    /// is issued (MODES.md 11.2).
    rounds: Vec<(u16, u8)>,
    /// The official look the zone says it is drawn in (`ZoneConfig::keeper_looks`: a
    /// trader's), an index into the props list; `Look::NONE` for everybody else.
    look: u16,
    /// What it tries in the practice ground (START.md 3.3), the zone's alone: the locks
    /// lifted, a weapon of the rack in place of its own, that weapon's form. `None`: it
    /// is not practising.
    practice: Option<practice::Practice>,
    /// The questions whose answer was reported from here and is not on the books yet
    /// (START.md 5, "Toma's questions"): none is reported twice while it is on its way.
    answering: Vec<String>,
    /// When the last script of its body skill that the questions judged began: the Body
    /// skill is judged at its start, once a script (`questions::skills_begun`).
    skill_judged: Option<gm_core::tick::Tick>,
}

impl HubSlot {
    /// The stacks it carries, as the simulation takes them (`Zone::set_stacks`).
    fn carried(&self) -> Vec<(String, u32, Option<i32>)> {
        self.stacks
            .iter()
            .map(|s| (s.template.clone(), s.quantity, s.heals))
            .collect()
    }

    /// The templates the body holds and wears, by place, as the zone plays and shows
    /// them: the hub's reading, and in the practice ground the hands as the rack lent
    /// them (START.md 3.3: one place for the kit and for the look).
    fn templates(&self) -> &[String; gm_hub_proto::protocol::PLACES] {
        self.practice_hands().unwrap_or(&self.worn)
    }
}

/// An invitation for a character that has no body here yet is kept this long (the
/// invitation's own life, PARTY.md 3.2).
const INVITE_KEPT: Duration = Duration::from_secs(gm_hub_proto::protocol::INVITE_SECS);

/// A reading of gear for a character that has no body here at the moment is kept this
/// long: an answer to the body it had, arriving while it joins again.
const GEAR_KEPT: Duration = Duration::from_secs(120);
/// How long the zone waits for the hub on a player's buy or wear before it says so and
/// lets the player ask again.
pub const HUB_PATIENCE: Duration = Duration::from_secs(10);

/// What a body wears does not change in a fight (ITEMS.md 5): not until it has neither
/// dealt nor taken damage for this long.
pub const GEAR_AFTER_FIGHT: Duration = Duration::from_secs(10);
/// What a player is told when the hub did not answer in `HUB_PATIENCE`.
use gm_net::control::NPC_REACH;

/// A line of the zone itself to one client (a refusal, a notice): it is not lost.
fn zone_line(session: &Session, text: impl Into<String>) {
    session.send_control(FromZone::ChatFrom {
        from: 0,
        text: text.into(),
    });
}

/// The session of the body a character has here.
fn session_of<'a>(
    hub_slots: &BTreeMap<EntityId, HubSlot>,
    sessions: &'a BTreeMap<EntityId, Session>,
    character: CharacterId,
) -> Option<&'a Session> {
    let (id, _) = hub_slots.iter().find(|(_, s)| s.character == character)?;
    sessions.get(id)
}

/// The hub's news of a party (PARTY.md 3.2), from an answer or a notice: every character
/// here that it changes something for is told what its party is now, and, when it is in
/// one or out of one by this, in a line. (The number its body fights under follows when
/// the body is in no fight.)
fn party_news(
    parties: &mut ZoneParties,
    news: &PartyNews,
    hub_slots: &BTreeMap<EntityId, HubSlot>,
    sessions: &BTreeMap<EntityId, Session>,
) {
    let was: Vec<(CharacterId, bool)> = news
        .party
        .members
        .iter()
        .map(|(c, _)| *c)
        .chain(news.left.iter().copied())
        .map(|c| (c, parties.of(c).is_some()))
        .collect();
    for character in parties.news(news, Instant::now()) {
        let Some(s) = session_of(hub_slots, sessions, character) else {
            continue;
        };
        let names = parties.names(character);
        let before = was.iter().any(|(c, in_one)| *c == character && *in_one);
        match (before, names.is_empty()) {
            (false, false) => zone_line(
                s,
                words::said(W::SaidPartyNowText, &[("who", (&names.join(", ")).into())]),
            ),
            (true, true) if news.party.members.is_empty() => zone_line(s, w(W::SaidPartyOverText)),
            (true, true) => zone_line(s, w(W::SaidPartyOutText)),
            _ => {}
        }
        s.send_control(FromZone::Party(names));
    }
}

/// A stall as clients see it: the tile's centre, the keeper's looks. `None` when the tile is
/// not on this map (a stall left over from another build of it).
fn stall_entry(
    looks: &gm_content::looks::Looks,
    keepers: &[(String, String)],
    world: &ZoneWorld,
    s: &StallSummary,
    revoked: &[(ModelId, Instant)],
) -> Option<StallEntry> {
    // A trader's stall is kept by a trader (the zone's `keeper_looks`), anybody else's by
    // its owner.
    let trader = keepers
        .iter()
        .find(|(name, _)| *name == s.owner_name)
        .map_or(Look::NONE, |(_, key)| looks.prop_index(key));
    let (grid, centre) = world
        .stall_grids
        .iter()
        .find_map(|g| Some((g, g.centre(s.tile_x, s.tile_y)?)))?;
    Some(StallEntry {
        id: s.id,
        pos: centre.into(),
        yaw: grid.yaw,
        owner: s.owner_name.clone(),
        frame: s.frame,
        model: s
            .model
            .filter(|m| m.frame == s.frame && !revoked.iter().any(|(id, _)| *id == m.id))
            .map(|m| m.id),
        body: s.body,
        // Minding a stall and in no fight: what it is armed with is on its back.
        look: Look {
            body: trader,
            ..worn_look(looks, &s.worn, true)
        },
    })
}

fn character_state(
    zone: &Zone,
    link: &HubLink,
    id: EntityId,
    slot: &HubSlot,
    fell_rest: &HashMap<EntityId, (Vec3, f32)>,
    wading: &water::Wading,
) -> Option<CharacterState> {
    let p = zone.player(id)?;
    let (position, yaw) = rest::saved_place(p, fell_rest, wading);
    // The build the character chose (MATRIX.md 9.1): in a team zone one it asked for is
    // worn at the next respawn, and is what it wears when it next enters anywhere.
    let build = p
        .pending_build
        .clone()
        .unwrap_or_else(|| p.sheet.build.clone());
    Some(CharacterState {
        build,
        zone: Some(link.zone.clone()),
        position: position.into(),
        yaw,
        viewport: 0,
        play_seconds: slot.play_seconds_before + slot.joined.elapsed().as_secs() as u32,
    })
}

/// Counters over one report window plus running totals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoneReport {
    pub tick: u64,
    pub players: usize,
    pub window_secs: f64,
    /// UDP bytes per connected player per second, from QUIC's own counters.
    pub tx_bytes_per_player_s: f64,
    pub rx_bytes_per_player_s: f64,
    pub snapshot_payload_per_player_s: f64,
    pub tick_mean_us: f64,
    pub tick_p50_us: f64,
    pub tick_p99_us: f64,
    pub tick_max_us: f64,
    pub late_max_us: f64,
    /// Who the clients were sent over the window (WORLD.md 6): other bodies in a snapshot,
    /// on average; bodies a client was sent that it was not sent the tick before, a client
    /// a second; on land, bodies within the far radius the open sky's count cut, a
    /// snapshot; and of the bodies the sky's probe looked at, the share no line of sight
    /// from the eye reached (`ZoneConfig::sky_probe`; 0 without it).
    pub others_mean: f64,
    pub others_new_per_s: f64,
    pub sky_cut_mean: f64,
    /// Records the datagram's cap carried forward stale or left out, a client a second.
    pub cap_drops_per_s: f64,
    /// Other bodies sent within the full-rate band, a snapshot, and of them those listed at
    /// the half band's interval by the full band by rank (`OpenSky::full`; 0 without it).
    pub full_band_mean: f64,
    pub full_halved_mean: f64,
    pub sky_hidden_share: f64,
    pub sky_probed: u64,
    /// Ticks longer than the period by the wall; the most of its own thread's time a tick
    /// took, and the ticks that took more of that than the period.
    pub overruns: u64,
    pub own_max_us: f64,
    pub own_overruns: u64,
    /// Where the tick went, mean microseconds over the window: network events, the
    /// simulation step, snapshot building, datagram sends.
    pub events_us_mean: f64,
    pub sim_us_mean: f64,
    pub snapshot_us_mean: f64,
    pub send_us_mean: f64,
    // Totals since start.
    pub joins: u64,
    pub leaves: u64,
    pub executed_frames: u64,
    pub starved_ticks: u64,
    pub dropped_frames: u64,
    pub oversize_drops: u64,
    pub send_failures: u64,
    /// Snapshots built for the clients whose session is over, and how many of them QUIC put
    /// on the wire (its own count of frames). The rest waited in the send buffer until newer
    /// ones pushed them out (PROTOCOL.md 1): a line that does not take a tick's datagrams.
    pub snapshots_built: u64,
    pub snapshots_left: u64,
    pub malformed: u64,
    pub hits_melee: u64,
    pub hits_projectile: u64,
    pub hits_area: u64,
    pub hits_dot: u64,
    pub parries: u64,
    pub guard_breaks: u64,
    pub staggers: u64,
    pub statuses_applied: u64,
    pub kills: u64,
    /// Kills per team (index 0 = team 0 / none, 1, 2).
    pub team_kills: [u64; 3],
    pub max_tx_bytes_per_player_s: f64,
    pub max_rx_bytes_per_player_s: f64,
    /// Counters of the players connected right now (not yet folded into the totals).
    pub live_executed_frames: u64,
    pub live_starved_ticks: u64,
    /// Minds the zone runs (companions and creatures) and what they cost, mean microseconds
    /// per tick over the window (COMPANIONS.md 14).
    pub minds: usize,
    pub minds_us_mean: f64,
    /// On land (docs/WORLD.md 7, "Minds on land"): the tiles the minds' grid holds now and
    /// their bytes, the most bytes it held at once, the tiles built since the start, the
    /// tiles a mind's search asked for that nobody held yet (read as without a floor), and
    /// the longest renewal of the holds, milliseconds.
    pub tiles_held: usize,
    pub tiles_bytes: usize,
    pub tiles_peak_bytes: usize,
    pub tiles_built: usize,
    pub tiles_unheld: usize,
    pub tiles_renew_max_ms: f64,
    /// On land, the renewals that waited for the tiles' worker since the start, and the
    /// longest wait, milliseconds (docs/WORLD.md 7, "As built: tiles built off the tick's
    /// thread").
    pub tiles_waits: u64,
    pub tiles_wait_max_ms: f64,
    /// On land, the minds' searches since the start, and those that gave up at what was left
    /// of the tick's budget (`gm_ai::director::MIND_EXPANSIONS`).
    pub mind_searches: u64,
    pub mind_searches_gave_up: u64,
    /// Searches not made: nothing was left of the tick's budget, or one for the same goal
    /// from near there gave up lately (review RV6, 7).
    pub mind_searches_held_back: u64,
    /// Encounters, totals since start.
    pub encounters_engaged: u64,
    pub encounters_reset: u64,
    pub encounters_cleared: u64,
    /// The time the last cleared encounter took, seconds.
    pub last_clear_secs: u32,
    pub loot_items: u64,
    pub trials_passed: u64,
    /// Answers to brother Toma's questions the zone reported (START.md 5), totals since start.
    pub questions_answered: u64,
    pub orders: u64,
    pub orders_refused: u64,
    /// The recorder and the aim analysis (ANTICHEAT.md 10): mean microseconds per tick over
    /// the window, frames and their bytes since start, files written, what the ring holds.
    /// Chat lines relayed, and lines dropped by the zone's ceiling.
    pub chat_lines: u64,
    pub chat_dropped: u64,
    pub record_us_mean: f64,
    /// The part of it that is the line-of-sight sweep (ANTICHEAT.md 4.2).
    pub sight_us_mean: f64,
    pub replay_frames: u64,
    pub replay_frame_bytes: u64,
    pub replays_written: u64,
    pub replay_ring_bytes: usize,
}

/// Run the zone until `shutdown` resolves or `max_ticks` is reached. The endpoint must already
/// be bound; it is closed on exit.
pub async fn run(
    cfg: ZoneConfig,
    world: Arc<ZoneWorld>,
    endpoint: quinn::Endpoint,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<ZoneReport> {
    run_with_web(cfg, world, endpoint, None, shutdown).await
}

/// `run`, with a WebTransport listener beside the QUIC endpoint (WEB.md 2.1).
///
/// A zone under a hub ends when its connection to the hub does (`HubLink::lost`), with
/// an error: nothing it does after that is saved or reported, nobody new can be sent to
/// it, and no hub that starts again knows it. Everybody is told and sent away
/// (`Run::finish`; the last saves find no hub), and the process ends unwell, so that
/// what runs the stack starts it again whole (`scripts/dev/play.sh run`).
pub async fn run_with_web(
    cfg: ZoneConfig,
    world: Arc<ZoneWorld>,
    endpoint: quinn::Endpoint,
    web: Option<crate::net::WebListener>,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<ZoneReport> {
    let hub = cfg.hub.clone();
    let mut run = Run::start(cfg, world, endpoint, web);
    let shutdown = std::pin::pin!(shutdown);
    let mut shutdown = shutdown.fuse_once();
    let mut hub_lost = std::pin::pin!(async {
        match &hub {
            Some(link) => link.lost().await,
            None => std::future::pending().await,
        }
    });
    info!(
        hz = run.rate.hz(),
        map = %run.world.name,
        spawns = run.world.spawns.len(),
        "zone running"
    );
    let lost = loop {
        let deadline = run.scheduler.next_deadline();
        tokio::select! {
            _ = &mut shutdown => {
                info!("shutdown requested");
                break None;
            }
            why = &mut hub_lost => break Some(why),
            _ = tokio::time::sleep_until(deadline) => {}
        }
        if !run.tick(deadline) {
            break None;
        }
    };
    if let Some(why) = &lost {
        tracing::error!(
            %why,
            "the connection to the hub is lost: the zone ends (nothing would be saved from here on)"
        );
    }
    let report = run.finish().await;
    match lost {
        Some(why) => Err(anyhow::anyhow!(
            "the connection to the hub is lost ({why}): the zone ended"
        )),
        None => Ok(report),
    }
}

/// The build a joiner or a respec asks for (MATRIX.md 9.1): a preset of the content, the
/// zone's default, or a custom one.
fn resolve_build(
    cfg: &ZoneConfig,
    zone: &Zone,
    choice: Option<&BuildChoice>,
) -> Result<Build, String> {
    match choice {
        None => zone
            .content
            .build(&cfg.default_build)
            .cloned()
            .ok_or_else(|| format!("no default build {:?}", cfg.default_build)),
        Some(BuildChoice::Preset(name)) => zone
            .content
            .build(name)
            .cloned()
            .ok_or_else(|| format!("unknown preset {name:?}")),
        Some(BuildChoice::Custom(b)) => Ok(b.clone()),
        Some(BuildChoice::Body(choice)) => choice.build(&zone.content),
    }
}

/// A session's counters into the totals, when it is over.
fn fold_session(report: &mut ZoneReport, s: &Session) {
    report.oversize_drops += s.oversize_drops;
    report.send_failures += s.send_failures;
    report.snapshots_built += s.snapshots_sent;
    report.snapshots_left += s.conn.stats().frame_tx.datagram;
}

fn fill_report(
    report: &mut ZoneReport,
    sessions: &mut BTreeMap<EntityId, Session>,
    zone: &Zone,
    metrics: &TickMetrics,
    secs: f64,
    tick: u64,
) {
    let mut tx = 0u64;
    let mut rx = 0u64;
    let mut payload = 0u64;
    let mut seen = crate::session::Interest::default();
    for s in sessions.values_mut() {
        let i = std::mem::take(&mut s.interest);
        seen.snapshots += i.snapshots;
        seen.others += i.others;
        seen.new += i.new;
        seen.cut += i.cut;
        seen.dropped += i.dropped;
        seen.full += i.full;
        seen.halved += i.halved;
        let st = s.conn.stats();
        tx += st.udp_tx.bytes.saturating_sub(s.last_udp_tx);
        rx += st.udp_rx.bytes.saturating_sub(s.last_udp_rx);
        s.last_udp_tx = st.udp_tx.bytes;
        s.last_udp_rx = st.udp_rx.bytes;
        payload += s.snapshot_bytes;
        s.snapshot_bytes = 0;
    }
    let n = sessions.len().max(1) as f64;
    let secs = secs.max(1e-3);
    let sm = metrics.summary();
    report.tick = tick;
    report.players = sessions.len();
    report.window_secs = secs;
    report.tx_bytes_per_player_s = tx as f64 / n / secs;
    report.rx_bytes_per_player_s = rx as f64 / n / secs;
    report.snapshot_payload_per_player_s = payload as f64 / n / secs;
    if !sessions.is_empty() {
        report.max_tx_bytes_per_player_s = report
            .max_tx_bytes_per_player_s
            .max(report.tx_bytes_per_player_s);
        report.max_rx_bytes_per_player_s = report
            .max_rx_bytes_per_player_s
            .max(report.rx_bytes_per_player_s);
    }
    report.tick_mean_us = sm.mean_us;
    report.tick_p50_us = sm.p50_us;
    report.tick_p99_us = sm.p99_us;
    let snaps = seen.snapshots.max(1) as f64;
    report.others_mean = seen.others as f64 / snaps;
    report.others_new_per_s = seen.new as f64 / n / secs;
    report.sky_cut_mean = seen.cut as f64 / snaps;
    report.cap_drops_per_s = seen.dropped as f64 / n / secs;
    report.full_band_mean = seen.full as f64 / snaps;
    report.full_halved_mean = seen.halved as f64 / snaps;
    report.tick_max_us = sm.max_us;
    report.late_max_us = sm.late_max_us;
    report.overruns = sm.overruns;
    report.own_max_us = sm.own_max_us;
    report.own_overruns = sm.own_overruns;
    // Live players' counters (folded into the totals when they leave).
    report.live_executed_frames = zone.players().map(|p| p.executed_frames).sum();
    report.live_starved_ticks = zone.players().map(|p| p.starved_ticks).sum();
}

/// Where the ticks of a report window went.
#[derive(Clone, Default)]
struct Phases {
    ticks: u64,
    events: Duration,
    minds: Duration,
    sim: Duration,
    snapshot: Duration,
    send: Duration,
    record: Duration,
    sight: Duration,
}

impl Phases {
    fn fill(&self, report: &mut ZoneReport) {
        let n = self.ticks.max(1) as f64;
        report.events_us_mean = self.events.as_secs_f64() * 1e6 / n;
        report.sim_us_mean = self.sim.as_secs_f64() * 1e6 / n;
        report.snapshot_us_mean = self.snapshot.as_secs_f64() * 1e6 / n;
        report.send_us_mean = self.send.as_secs_f64() * 1e6 / n;
        report.minds_us_mean = self.minds.as_secs_f64() * 1e6 / n;
        report.record_us_mean = (self.record + self.sight).as_secs_f64() * 1e6 / n;
        report.sight_us_mean = self.sight.as_secs_f64() * 1e6 / n;
    }
}

/// A future that stays pending after it first resolved, so `select!` can poll it repeatedly.
trait FuseOnce: Future<Output = ()> + Sized {
    fn fuse_once(self) -> Fused<Self> {
        Fused { inner: Some(self) }
    }
}

impl<F: Future<Output = ()>> FuseOnce for F {}

struct Fused<F> {
    inner: Option<F>,
}

impl<F: Future<Output = ()> + Unpin> Future for Fused<F> {
    type Output = ();
    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        match &mut self.inner {
            Some(f) => match std::pin::Pin::new(f).poll(cx) {
                std::task::Poll::Ready(()) => {
                    self.inner = None;
                    std::task::Poll::Ready(())
                }
                std::task::Poll::Pending => std::task::Poll::Pending,
            },
            None => std::task::Poll::Pending,
        }
    }
}
