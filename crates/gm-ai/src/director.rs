//! The zone's side of minds (COMPANIONS.md 3, 8–11): which bodies are driven by what, the
//! encounters and their ledgers, loot and trial verdicts. Pure: it works on a
//! `gm_core::sim::Zone` and says what happened in [`DirectorEvent`]s; the zone process tells
//! clients and the hub. The offline acceptance drives it with no network at all.

use std::collections::BTreeMap;

use glam::Vec3;
use gm_core::build::{Build, Sheet};
use gm_core::collide::Aabb;
use gm_core::encounter::{Ledger, Rules, Who};
use gm_core::loot;
use gm_core::sim::{
    Driver, GuardState, HitKind, Input, Player, TEAM_WILD, Zone, ZoneEvent, buttons, tick_delta,
};
use gm_core::tick::Tick;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_core::trial::{Failure, Standing, judge, owes_the_wash};
use gm_core::vocab::{EntityId, Status};

use crate::companion::{ARRIVALS, Companion, Order, PICK_EVERY, Squad, beside};
use crate::creature::{CHASE_MARGIN, Creature};
use crate::kit::Role;
use crate::nav::{Nav, NavGrid};
use crate::sense::Body;
use crate::view::ZoneView;

mod land;
mod order;
mod worker;
pub use land::{
    BODY_HOLD, BUILDS_A_RENEWAL, Ground, LandGrid, LandStats, MIND_EXPANSIONS, MindsNav, Roads,
};
pub use order::{CALL_MS, DOWN_MS, Returning, Room};
use order::{Call, InOrder, Lent};
pub use worker::{Collider, TileWorker};
mod people;
pub use people::{Stop, StopInAWay};
mod teacher;
use teacher::Teacher;
pub use teacher::{Lesson, Missed, RoundNow, Turned, post_name};

/// A party with no living participant in the leash for this long is out (COMPANIONS.md 9).
pub const OUT_MS: u32 = 5000;
/// No creature dealt or took damage for this long: the encounter resets.
pub const QUIET_MS: u32 = 15_000;
/// An encounter lasts this long at most.
pub const MAX_ENCOUNTER_MS: u32 = 15 * 60 * 1000;
/// A companion that died outside an encounter is back this long after.
pub const COMPANION_RESPAWN_MS: u32 = 10_000;
/// Released by an encounter, it is back this long after.
pub const RELEASE_RESPAWN_MS: u32 = 3000;
/// A party keeps fighting whoever hurt it for this long.
pub const GRIEVANCE_MS: u32 = 10_000;
/// A commander in a boss's view within this has faced it (COMPANIONS.md 9.1): the Warden's
/// own sight.
pub const BOSS_FACED: f32 = 900.0;
/// A boss this near one of a squad is fought whoever has seen it.
const BOSS_UPON_US: f32 = 350.0;
/// Between the wash at the shrine and the stage's card (START.md 5): he sees the venom go.
pub const WASHED_MS: u32 = 1000;
/// So many of a zone's companions look for their places in one tick, and the others in the
/// next (more where there are more than eight times as many: an eighth of them, so that
/// everybody's turn comes round). One look is some hundreds of sweeps in a narrow place, and
/// companions that came together looked together for ever after: all 48 of sixteen leaders in
/// one tick took the zone 13 to 14 ms of its 15.6 (2026-12-26). Two squads are never held up.
const LOOKS: usize = 6;
/// Orders a commander may give per second (COMPANIONS.md 5.3).
pub const ORDERS_PER_S: u8 = 8;
/// A `MoveTo` point may be this far from its commander, and this far from a standable cell.
pub const MOVE_TO_RANGE: f32 = 4096.0;
pub const MOVE_TO_SNAP: f32 = 64.0;

/// A creature post from the map (`gm_creature`).
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureSpawn {
    pub creature: String,
    pub encounter: String,
    pub origin: Vec3,
    pub yaw: f32,
}

/// A companion to add to a squad.
#[derive(Clone, Debug, PartialEq)]
pub struct CompanionSpec {
    pub name: String,
    pub build: Build,
    /// Lent by the zone (free, lives only here) rather than hired.
    pub recruit: bool,
    /// The hub's hire id.
    pub hire: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Human,
    Companion { owner: EntityId },
    Creature { def: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterState {
    Engaged,
    Reset,
    Cleared { secs: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LootGrant {
    pub human: EntityId,
    pub items: Vec<String>,
    pub coin: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DirectorEvent {
    /// A body the director drives appeared (rosters follow).
    Spawned {
        id: EntityId,
        name: String,
        kind: BodyKind,
    },
    Removed {
        id: EntityId,
    },
    /// A commander's squad changed: its members, their orders or what they do.
    Squad {
        commander: EntityId,
    },
    Encounter {
        name: String,
        state: EncounterState,
        /// The humans to tell.
        tell: Vec<EntityId>,
    },
    /// A boss died: what each recipient gets. `kill` is unique within the zone process.
    Loot {
        encounter: String,
        kill: u64,
        grants: Vec<LootGrant>,
    },
    Trial {
        human: EntityId,
        /// The encounter that was cleared, by its post's own name (`yard#2`).
        encounter: String,
        key: String,
        name: String,
        verdict: Result<(), Failure>,
        /// What the ledger said of the candidate.
        standing: Standing,
        /// Itself and who of its party fought beside it (`Ledger::side`).
        side: Vec<gm_core::encounter::OfSide>,
        secs: u32,
    },
    /// A human was found in a room that is shut to it and was put back outside (START.md 5,
    /// "In order"): the room, its place in what `set_rooms` was given.
    PutBack {
        human: EntityId,
        room: usize,
    },
    /// The fight of a stage that asks for the wash is won, and this candidate lacks nothing
    /// else (`gm_core::trial::owes_the_wash`): its verdict waits (`Director::washed`).
    Owes {
        human: EntityId,
        encounter: String,
        key: String,
    },
    /// A sparring partner stands again (`TrialDef::rest_s`), to those who beat him.
    Rested {
        encounter: String,
        tell: Vec<EntityId>,
    },
    /// A teacher (`TrialDef::rounds`) has something to say to one body.
    Teaches {
        human: EntityId,
        creature: EntityId,
        lesson: Lesson,
    },
    /// News of an encounter for one human (START.md 5: an encounter's news is for who
    /// fights it): `Engaged` when its party got onto the ledger of an engaged encounter
    /// (it dealt or took a blow there, or one of its party or of its squad did); `Reset`
    /// when its party went out of a fight that others carry on. Never for an encounter
    /// of creatures that only stand (a dummy's).
    Told {
        name: String,
        human: EntityId,
        state: EncounterState,
    },
}

/// The encounter a post's name stands for: `yard#2` is another post of `yard` (START.md
/// 5: a step with several masters, so that newcomers do not queue). Trials name the part
/// before the `#`, and so does everything a client is told.
pub fn encounter_base(name: &str) -> &str {
    name.split_once('#').map_or(name, |(base, _)| base)
}

/// The trial of the journey's stage whose fight on `map` is `encounter`.
fn stage_trial(zone: &Zone, map: &str, encounter: &str) -> Option<String> {
    let base = encounter_base(encounter);
    let of = |key: &str| zone.content.trials.iter().find(|t| t.key == key);
    zone.content
        .stages
        .iter()
        .filter_map(|stage| of(&stage.trial))
        .find(|t| t.map == map && t.encounter == base)
        .map(|t| t.key.clone())
}

/// A body acts this tick (COMPANIONS.md 11): an ability of its own is running, or its
/// guard is up (a block held, a parry's window open).
fn acting(zone: &Zone, id: EntityId) -> bool {
    zone.player(id).is_some_and(|p| {
        p.alive
            && (p.mover.script.is_some()
                || matches!(p.mover.guard, GuardState::Block | GuardState::Parry { .. }))
    })
}

/// Whether a body carries what only a shrine takes off.
fn carries_venom(zone: &Zone, id: EntityId) -> bool {
    zone.player(id)
        .is_some_and(|p| p.alive && p.mover.statuses.has(Status::Venom))
}

/// What a creature puts on a body that a shrine or a cleanse takes off: a poison, a fire, a
/// cold (not a stagger, a throw or a taunt, which are over by themselves).
fn washes_off(status: Status) -> bool {
    !status.is_boon()
        && !status.is_instant()
        && !status.downs()
        && !matches!(status, Status::Stagger | Status::Taunt)
}

/// What put on a foe is support (COMPANIONS.md 11): the controls and the banes, and a
/// dispel that takes its boons. (A bleed or a burn is damage, and counted as that.)
fn hinders(status: Status) -> bool {
    matches!(
        status,
        Status::Slow
            | Status::Root
            | Status::Chill
            | Status::Shock
            | Status::Silence
            | Status::Stagger
            | Status::Weaken
            | Status::Expose
            | Status::Knockdown
            | Status::Launched
            | Status::Taunt
            | Status::Dispel
    )
}

/// A human's own part in a fight, as a client is told it (`Director::taking_part`).
pub struct Part<'a> {
    pub human: EntityId,
    /// The encounter, by its post's own name.
    pub encounter: &'a str,
    pub standing: Standing,
    /// The blows aimed at it count this tick.
    pub holding: bool,
    /// The fight is won and the stage waits for the wash.
    pub over: bool,
}

/// A candidate who owes only the wash: the verdict that waits.
struct Owed {
    human: EntityId,
    /// The trial, an index into the pack's.
    trial: usize,
    standing: Standing,
    side: Vec<gm_core::encounter::OfSide>,
    secs: u32,
    /// Since when the venom is off it.
    clean: Option<Tick>,
}

/// The washes somebody who left still owed, by encounter (START.md 5, "Doors"): the raid
/// keeps them for his return (`Director::owes_again`), or a dropped line between the
/// Antechamber's fight and its shrine would cost him the raid.
#[derive(Default)]
pub struct OwedWash(Vec<(String, Owed)>);

impl OwedWash {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// How near a fight's room one who still learns in it holds his party's squads: in it, or on
/// the stair down to it (the dungeon's are 256 long). A mate at the campfire, or a room
/// behind, holds nobody.
const LEARNS_WITHIN: f32 = 320.0;

/// A commander whose squad holds back in a fight that is on for him (`Director::held_back`).
#[derive(Clone, Copy)]
struct Hold {
    commander: EntityId,
    since: Tick,
    /// Since when he has been out of the fight's reach.
    away: Option<Tick>,
}

/// One companion of a squad.
pub struct Member {
    pub id: EntityId,
    pub name: String,
    pub mind: Companion,
    pub recruit: bool,
    pub hire: Option<i64>,
    /// Server tick it may stand up again at; `None` while it lives.
    back_at: Option<Tick>,
    /// The encounter that holds it while it is dead.
    held_by: Option<usize>,
}

impl Member {
    pub fn role(&self) -> Role {
        self.mind.role
    }
}

struct CreatureSlot {
    id: EntityId,
    def: u16,
    name: String,
    encounter: usize,
    /// The journey's room its encounter is fought in, as a bit (0: none), and those it may
    /// not enter now, whoever it fights being kept out of them (`draw_lines`).
    room: u32,
    lines: u32,
    home: Vec3,
    yaw: f32,
    mind: Creature,
    /// On land, the fight it is in as far as it went (`Chase`): whom it turned on first,
    /// and how far from its post it came.
    first: Option<EntityId>,
    farthest: f32,
    /// A person at his post: the player he is turned to (`people::faces`).
    faces: Option<EntityId>,
    /// Its place among the spawns the director was made with, and a person's round of stops
    /// where he has one (`walk_rounds`).
    spawn: usize,
    round: Option<people::Round>,
    /// A person held in a stance at his post, seated or on his knees (`pose_posts`; a row
    /// that kneels gives the kneel), who turns to nobody and walks nowhere.
    pose: Option<u8>,
}

/// One creature's part in a fight that ended, on land (docs/WORLD.md 7, "Minds on land"):
/// who pulled it, how far it chased and where it stood when the fight was over (a reset
/// then puts it back on its post at once, COMPANIONS.md 8.2).
#[derive(Clone, Debug, PartialEq)]
pub struct Chase {
    /// The encounter, by its post's own name, and how its fight ended.
    pub encounter: String,
    pub state: EncounterState,
    pub creature: EntityId,
    pub name: String,
    /// The first body it turned on.
    pub first: Option<EntityId>,
    /// How far from its post it came, and how far from it it stood at the end.
    pub farthest: f32,
    pub at_end: f32,
    /// Its post.
    pub post: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Engaged,
    Cleared,
}

struct Encounter {
    name: String,
    creatures: Vec<usize>,
    /// The boss's post, or the middle of the posts; with the largest leash of its creatures.
    anchor: Vec3,
    leash: f32,
    boss: Option<usize>,
    phase: Phase,
    ledger: Ledger,
    last_damage: Tick,
    /// When somebody of the fight last stood in its room (`somebody_is_in_there`).
    last_there: Tick,
    /// Parties with nobody alive in the leash, and since when.
    out_since: Vec<(u32, Tick)>,
    /// Humans whose respawn this encounter holds.
    held: Vec<EntityId>,
    /// When its creatures stand on their posts again after a clear.
    respawn_at: Option<Tick>,
    /// Its creatures only stand (dummies): nobody is told of what happens to it.
    quiet: bool,
    /// The humans told that this fight is theirs (`DirectorEvent::Told`): who hears of
    /// its reset or its clearing.
    told: Vec<EntityId>,
    /// The journey's room it is fought in, as a bit (0: none), and when it was cleared
    /// last (`order`).
    room: u32,
    cleared_at: Tick,
    /// Cleared: somebody who needs it stands in its room, and it is on its way back.
    call: Option<Call>,
    /// It stands before its time and carries nothing.
    lent: Option<Lent>,
    /// The trial of the journey's stage this encounter is, if it is one's (START.md 5).
    stage: Option<String>,
    /// The commanders whose squads may fight it: they have taken part in it, or have done
    /// nothing for long (COMPANIONS.md 9.2).
    opened: Vec<EntityId>,
    /// The commanders it is on for whose squads still hold back.
    holds: Vec<Hold>,
    /// Who beat this sparring partner (`TrialDef::rest_s`): he does not strike first at
    /// them again.
    beaten_by: Vec<EntityId>,
    /// Who has won this fight and owes the wash.
    owed: Vec<Owed>,
    /// It proves nothing (`Director::spoil`), until it is cleared or reset.
    spoiled: bool,
    /// Its creature is a teacher.
    teacher: Option<Teacher>,
}

impl Encounter {
    /// The commander has taken part, or the hold is over: its squad may fight.
    fn open(&mut self, commander: EntityId) {
        if !self.opened.contains(&commander) {
            self.opened.push(commander);
        }
        self.holds.retain(|h| h.commander != commander);
    }

    /// Whether this fight is on for a commander whose squad holds back in it.
    fn holds_for(&self, commander: EntityId) -> bool {
        self.holds.iter().any(|h| h.commander == commander)
    }
}

pub struct Director {
    /// A map's grid, flooded whole; empty on land, whose grid is `land`'s tiles.
    pub nav: NavGrid,
    /// On land (docs/WORLD.md 7): the tiles its minds walk, and what it holds of them.
    land: Option<LandGrid>,
    /// On land, the creatures' parts in the fights that ended since the zone last took
    /// them (`Director::take_chases`).
    chased: Vec<Chase>,
    map: String,
    squads: BTreeMap<EntityId, Vec<Member>>,
    /// Companion → commander.
    owners: BTreeMap<EntityId, EntityId>,
    creatures: Vec<CreatureSlot>,
    creature_ids: BTreeMap<EntityId, usize>,
    encounters: Vec<Encounter>,
    /// `(party, foe, until)`: whom a party is fighting besides its encounters.
    foes: Vec<(u32, EntityId, Tick)>,
    /// Orders given in the running second, per commander.
    order_budget: BTreeMap<EntityId, (Tick, u8)>,
    /// The journey's rooms on this map, and who may be in which (START.md 5).
    in_order: InOrder,
    view: ZoneView,
    /// The players of this tick, whom a person at his post may turn to (`people::players`).
    players: Vec<(EntityId, Vec3)>,
    kills: u64,
    seed: u64,
    /// The trials each human has passed, as far as the zone knows its journey
    /// (`set_passed`).
    passed: BTreeMap<EntityId, Vec<String>>,
    /// The fights somebody still learns in, by encounter and party (START.md 5, "Doors":
    /// who is behind his party): a human whose journey lacks the encounter's stage stands in
    /// its room and has not taken part yet. Every lent squad of that party holds the line
    /// for him, not his own alone. And each commander's party, as last seen.
    learners: Vec<(usize, u32)>,
    parties_seen: BTreeMap<EntityId, u32>,
    pub events: Vec<DirectorEvent>,
    /// The gap and the sustain of holding a fight, in milliseconds
    /// (`gm_core::encounter::Rules`): the constants, but for the measure that set them.
    pub hold_ms: (u32, u32),
}

/// Whether a party faces a boss: one of its people is on the boss's threat table, or the
/// squad's commander and the boss can see each other within [`BOSS_FACED`].
fn led_against(
    world: &dyn CollisionWorld,
    view: &ZoneView,
    mind: &Creature,
    boss: &Body,
    party: u32,
    commander: Option<&Body>,
) -> bool {
    let person = |id: EntityId| {
        view.bodies
            .iter()
            .any(|b| b.id == id && b.party == party && b.alive && b.commander == 0)
    };
    commander.is_some_and(|c| {
        c.alive
            && (c.pos - boss.pos).length() <= BOSS_FACED
            && world
                .trace(Hull::Point, c.centre() + Vec3::Z * 18.0, boss.centre())
                .fraction
                >= 1.0
    }) || mind.table().iter().any(|(id, _)| person(*id))
}

/// Where a companion stands up beside a commander at `at` who faces `yaw`: the first of the
/// arrival places that is free, on a floor and in a straight line from him; else wherever
/// there is room.
fn spot_beside(
    zone: &Zone,
    world: &dyn CollisionWorld,
    at: Vec3,
    yaw: f32,
    wards: &[Aabb],
) -> Vec3 {
    let in_a_shut_room = |p: &Vec3| {
        let there = Aabb::around(*p, Hull::Player);
        wards.iter().any(|w| there.overlaps(w))
    };
    ARRIVALS
        .iter()
        .map(|p| beside(at, yaw, *p))
        .filter(|p| !in_a_shut_room(p))
        .filter(|p| world.trace(Hull::Point, at, *p).fraction >= 1.0)
        .find_map(|p| {
            let spot = zone.spot_near(world, p, Hull::Player);
            let there = world.point_contents(Hull::Player, spot) == Contents::Empty
                && (spot - p).truncate().length() < 1.0
                && !zone
                    .players()
                    .any(|b| b.alive && b.aabb().overlaps(&Aabb::around(spot, Hull::Player)));
            there.then_some(spot)
        })
        .unwrap_or_else(|| zone.spot_near(world, at, Hull::Player))
}

impl Director {
    /// Build the nav grid from `seeds` and the creature posts, and put the creatures on
    /// their posts. `map` is the map's name (trials name the map they belong to).
    pub fn new(
        zone: &mut Zone,
        world: &dyn CollisionWorld,
        map: &str,
        seeds: &[Vec3],
        spawns: &[CreatureSpawn],
        seed: u64,
    ) -> Director {
        let mut all: Vec<Vec3> = seeds.to_vec();
        all.extend(spawns.iter().map(|s| s.origin));
        Director::with_grid(
            zone,
            world,
            map,
            NavGrid::build(world, &all),
            None,
            spawns,
            seed,
        )
    }

    /// The director of a zone on land (docs/WORLD.md 7, "Minds on land"): the creatures on
    /// their posts as on a map, the same minds, orders and numbers; the grid `land`'s tiles
    /// (seeded at the land's spawns and at the posts), each post's held from the start as
    /// far as its creature's leash and a chase's margin past it.
    pub fn on_land(
        zone: &mut Zone,
        world: &dyn CollisionWorld,
        map: &str,
        land: LandGrid,
        spawns: &[CreatureSpawn],
        seed: u64,
    ) -> Director {
        let mut d = Director::with_grid(
            zone,
            world,
            map,
            NavGrid::default(),
            Some(land),
            spawns,
            seed,
        );
        let posts: Vec<(Vec3, f32)> = d
            .creatures
            .iter()
            .filter(|c| !zone.content.creatures[c.def as usize].still)
            .map(|c| (c.home, c.mind.leash + CHASE_MARGIN))
            .collect();
        if let Some(l) = &mut d.land {
            for c in &d.creatures {
                l.add_place(c.home);
            }
            l.hold_posts(world, &posts);
        }
        d
    }

    /// The persons posted in a stance (the land's `pose` on a `gm_creature`, docs/WORLD.md
    /// 16, "A person who sits"): each by its place among the spawns, with the stance (seated,
    /// `anim::SIT`; on his knees, `anim::KNEEL`). Only a still `npc` is held so; call it
    /// before `walk_rounds`, which leaves a posed person where he is.
    pub fn pose_posts(&mut self, zone: &Zone, poses: Vec<(usize, u8)>) {
        for (spawn, stance) in poses {
            let Some(c) = self.creatures.iter_mut().find(|c| c.spawn == spawn) else {
                continue;
            };
            let def = zone.content.creatures.get(c.def as usize);
            if def.is_some_and(|d| d.still && d.npc) {
                (c.pose, c.round) = (Some(stance), None);
            }
        }
    }

    /// The persons who walk round their stops (the land's `stops` on a `gm_creature`,
    /// docs/WORLD.md 16, "A person who walks"): each by its place among the spawns this
    /// director was made with, with his stops in order, the first his post. Only a still
    /// `npc` who is not posed (`pose_posts`) walks; anybody else, or a round of fewer than
    /// two stops, is left as he stands. On land the ground of each round is held for the minds: a circle
    /// round his post out to his farthest stop and a margin, his stops places of the grid.
    /// What it gives back are the stops at which a body shuts a narrow way, for the zone to
    /// say once in its log (TB-346: a fault of the land's row; he stands there as written).
    pub fn walk_rounds(
        &mut self,
        zone: &Zone,
        world: &dyn CollisionWorld,
        rounds: Vec<(usize, Vec<Stop>)>,
    ) -> Vec<StopInAWay> {
        let mut held: Vec<(Vec3, f32)> = Vec::new();
        let mut in_a_way = Vec::new();
        for (spawn, stops) in rounds {
            let Some(c) = self.creatures.iter_mut().find(|c| c.spawn == spawn) else {
                continue;
            };
            let def = zone.content.creatures.get(c.def as usize);
            if !def.is_some_and(|d| d.still && d.npc) || c.pose.is_some() || stops.len() < 2 {
                continue;
            }
            let round = people::Round::new(stops, self.seed, c.id);
            held.push((c.home, round.reach(c.home) + people::ROUND_MARGIN));
            if let Some(l) = &mut self.land {
                round.stops().iter().for_each(|s| l.add_place(s.at));
            }
            in_a_way.extend(
                round
                    .stops_in_a_way(world)
                    .into_iter()
                    .map(|stop| StopInAWay {
                        person: c.name.clone(),
                        stop,
                        at: round.stops()[stop].at,
                    }),
            );
            c.round = Some(round);
        }
        if let Some(l) = &mut self.land {
            l.hold_posts(world, &held);
        }
        in_a_way
    }

    fn with_grid(
        zone: &mut Zone,
        world: &dyn CollisionWorld,
        map: &str,
        nav: NavGrid,
        land: Option<LandGrid>,
        spawns: &[CreatureSpawn],
        seed: u64,
    ) -> Director {
        let mut d = Director {
            nav,
            land,
            chased: Vec::new(),
            map: map.to_string(),
            squads: BTreeMap::new(),
            owners: BTreeMap::new(),
            creatures: Vec::new(),
            creature_ids: BTreeMap::new(),
            encounters: Vec::new(),
            foes: Vec::new(),
            order_budget: BTreeMap::new(),
            in_order: InOrder::default(),
            view: ZoneView::default(),
            players: Vec::new(),
            kills: 0,
            seed,
            passed: BTreeMap::new(),
            learners: Vec::new(),
            parties_seen: BTreeMap::new(),
            events: Vec::new(),
            hold_ms: (
                gm_core::encounter::HOLD_GAP_MS,
                gm_core::encounter::HOLD_SUSTAIN_MS,
            ),
        };
        for (spawn, sp) in spawns.iter().enumerate() {
            let Some((def_index, def)) = zone.content.creature(&sp.creature) else {
                continue;
            };
            let def = def.clone();
            let sheet = Sheet::creature(&def, &zone.content, TEAM_WILD);
            // Stand it on the floor under its map entity.
            let down = world.trace(Hull::Player, sp.origin, sp.origin - Vec3::Z * 256.0);
            let home = if down.start_solid {
                sp.origin
            } else {
                down.end
            };
            let id = zone.add_body(sheet.clone(), home, sp.yaw, Driver::Mind);
            zone.set_party(id, 0);
            zone.set_hold(id, true);
            zone.set_unhurt(id, def.npc);
            let named = post_name(&zone.content, map, &sp.creature, &sp.encounter);
            let encounter = match d.encounters.iter().position(|e| e.name == named) {
                Some(i) => i,
                None => {
                    d.encounters.push(Encounter {
                        stage: stage_trial(zone, map, &named),
                        teacher: teacher::teacher_of(zone, map, &named),
                        name: named,
                        creatures: Vec::new(),
                        anchor: home,
                        leash: def.leash,
                        boss: None,
                        phase: Phase::Idle,
                        ledger: Ledger::new(0),
                        last_damage: 0,
                        last_there: 0,
                        out_since: Vec::new(),
                        held: Vec::new(),
                        respawn_at: None,
                        quiet: true,
                        told: Vec::new(),
                        room: 0,
                        cleared_at: 0,
                        call: None,
                        lent: None,
                        opened: Vec::new(),
                        holds: Vec::new(),
                        beaten_by: Vec::new(),
                        owed: Vec::new(),
                        spoiled: false,
                    });
                    d.encounters.len() - 1
                }
            };
            let slot = d.creatures.len();
            d.creatures.push(CreatureSlot {
                id,
                def: def_index,
                name: def.name.clone(),
                encounter,
                room: 0,
                lines: 0,
                home,
                yaw: sp.yaw,
                mind: Creature::new(
                    seed ^ (id as u64) << 20,
                    &sheet,
                    home,
                    sp.yaw,
                    def.sight,
                    def.leash,
                ),
                first: None,
                farthest: 0.0,
                faces: None,
                spawn,
                round: None,
                pose: def.kneels.then_some(gm_core::sim::anim::KNEEL),
            });
            d.creature_ids.insert(id, slot);
            d.creatures[slot].mind.teaches = !def.boss;
            let e = &mut d.encounters[encounter];
            // One creature with a mind makes the encounter a fight somebody is told of.
            e.quiet &= def.still;
            e.creatures.push(slot);
            e.leash = e.leash.max(def.leash);
            if def.boss && e.boss.is_none() {
                e.boss = Some(slot);
            }
            d.events.push(DirectorEvent::Spawned {
                id,
                name: def.name.clone(),
                kind: BodyKind::Creature { def: def_index },
            });
        }
        // An encounter is anchored at its boss, or at the middle of its posts.
        for e in &mut d.encounters {
            e.anchor = match e.boss {
                Some(b) => d.creatures[b].home,
                None => {
                    e.creatures
                        .iter()
                        .map(|&c| d.creatures[c].home)
                        .sum::<Vec3>()
                        / e.creatures.len().max(1) as f32
                }
            };
        }
        d
    }

    pub fn kind_of(&self, id: EntityId) -> BodyKind {
        if let Some(&slot) = self.creature_ids.get(&id) {
            BodyKind::Creature {
                def: self.creatures[slot].def,
            }
        } else if let Some(&owner) = self.owners.get(&id) {
            BodyKind::Companion { owner }
        } else {
            BodyKind::Human
        }
    }

    /// Every body the director drives: `(id, name, kind)` (a joiner's roster).
    pub fn driven(&self) -> Vec<(EntityId, String, BodyKind)> {
        let mut out: Vec<(EntityId, String, BodyKind)> = self
            .creatures
            .iter()
            .map(|c| (c.id, c.name.clone(), BodyKind::Creature { def: c.def }))
            .collect();
        for (&owner, members) in &self.squads {
            out.extend(
                members
                    .iter()
                    .map(|m| (m.id, m.name.clone(), BodyKind::Companion { owner })),
            );
        }
        out
    }

    pub fn squad(&self, commander: EntityId) -> &[Member] {
        self.squads.get(&commander).map_or(&[], |m| m.as_slice())
    }

    pub fn commander_of(&self, companion: EntityId) -> Option<EntityId> {
        self.owners.get(&companion).copied()
    }

    /// Squad slots of a commander (COMPANIONS.md 3.2).
    pub fn capacity(&self, zone: &Zone, commander: EntityId) -> usize {
        zone.player(commander)
            .map_or(0, |p| p.sheet.build.squad_capacity(&zone.content))
    }

    /// Whether a companion is on the ledger of an engaged encounter (a hire does not end in
    /// the middle of a fight, COMPANIONS.md 3.3).
    pub fn in_encounter(&self, id: EntityId) -> bool {
        self.encounters
            .iter()
            .any(|e| e.phase == Phase::Engaged && e.ledger.is_participant(id))
    }

    /// Put a companion beside its commander. `None` when the commander is not here, the
    /// squad is full or the build is not a valid one.
    pub fn add_companion(
        &mut self,
        zone: &mut Zone,
        world: &dyn CollisionWorld,
        commander: EntityId,
        spec: CompanionSpec,
    ) -> Option<EntityId> {
        let cap = self.capacity(zone, commander);
        let slot = self.squad(commander).len();
        if slot >= cap || spec.build.validate(&zone.content).is_err() {
            return None;
        }
        let (at, yaw, team, party) = {
            let c = zone.player(commander)?;
            (c.mover.mv.origin, c.mover.yaw, c.team(), c.party)
        };
        let (shut, wards) = zone.player(commander).map(|c| (c.shut, c.wards.clone()))?;
        let sheet = Sheet::new(spec.build, &zone.content, team);
        let spot = spot_beside(zone, world, at, yaw, &wards);
        let id = zone.add_body(sheet.clone(), spot, yaw, Driver::Mind);
        zone.set_party(id, party);
        zone.set_commander(id, commander);
        zone.set_shut(id, shut, wards);
        zone.set_hold(id, true);
        self.owners.insert(id, commander);
        self.squads.entry(commander).or_default().push(Member {
            id,
            name: spec.name.clone(),
            mind: Companion::new(self.seed ^ (id as u64) << 24, &sheet, yaw),
            recruit: spec.recruit,
            hire: spec.hire,
            back_at: None,
            held_by: None,
        });
        self.events.push(DirectorEvent::Spawned {
            id,
            name: spec.name,
            kind: BodyKind::Companion { owner: commander },
        });
        self.events.push(DirectorEvent::Squad { commander });
        Some(id)
    }

    fn drop_member(&mut self, zone: &mut Zone, id: EntityId) {
        self.owners.remove(&id);
        zone.remove_player(id);
        for c in &mut self.creatures {
            c.mind.forget(id);
        }
        self.events.push(DirectorEvent::Removed { id });
    }

    /// The recruits a zone lent `commander` leave (it walked out of where the land lends,
    /// COMPANIONS.md 3.4); its hires stay. How many left. Whoever calls sees to it that the
    /// commander is in no engaged encounter ([`Director::engaged`]): a ledger never loses a
    /// participant in the middle of a fight.
    pub fn dismiss_recruits(&mut self, zone: &mut Zone, commander: EntityId) -> usize {
        let Some(members) = self.squads.get_mut(&commander) else {
            return 0;
        };
        let (lent, kept): (Vec<Member>, Vec<Member>) =
            std::mem::take(members).into_iter().partition(|m| m.recruit);
        *members = kept;
        if members.is_empty() {
            self.squads.remove(&commander);
        }
        for m in &lent {
            self.drop_member(zone, m.id);
        }
        if !lent.is_empty() {
            self.events.push(DirectorEvent::Squad { commander });
        }
        lent.len()
    }

    /// Whether `commander` has a recruit in its squad, standing or down.
    pub fn has_recruits(&self, commander: EntityId) -> bool {
        self.squad(commander).iter().any(|m| m.recruit)
    }

    /// One companion leaves (its hire ended).
    pub fn remove_companion(&mut self, zone: &mut Zone, id: EntityId) {
        let Some(commander) = self.owners.get(&id).copied() else {
            return;
        };
        if let Some(members) = self.squads.get_mut(&commander) {
            members.retain(|m| m.id != id);
        }
        self.drop_member(zone, id);
        self.events.push(DirectorEvent::Squad { commander });
    }

    /// A human's party changes (PARTY.md 2): the number its body carries, and its
    /// companions' with it. Whoever calls sees to it that the body is in no engaged
    /// encounter ([`Director::engaged`]): a ledger never sees a body change sides.
    pub fn set_party(&mut self, zone: &mut Zone, human: EntityId, party: u32) {
        zone.set_party(human, party);
        for m in self.squads.get(&human).into_iter().flatten() {
            zone.set_party(m.id, party);
        }
    }

    /// Whether a human, or any of its squad, is on the ledger of an engaged encounter.
    pub fn engaged(&self, human: EntityId) -> bool {
        self.in_encounter(human) || self.squad(human).iter().any(|m| self.in_encounter(m.id))
    }

    /// Whether a human, or any of its squad, is in a fight with something that fights
    /// back: on the ledger of an engaged encounter whose creatures do more than stand. A
    /// blow on a training dummy engages the dummies' encounter and is no such fight
    /// (START.md 3.3: the practice ground asks this, not [`Director::engaged`]).
    pub fn fighting(&self, human: EntityId) -> bool {
        let on = |id: EntityId| {
            self.encounters
                .iter()
                .any(|e| e.phase == Phase::Engaged && !e.quiet && e.ledger.is_participant(id))
        };
        on(human) || self.squad(human).iter().any(|m| on(m.id))
    }

    /// The encounter a creature belongs to, by its post's own name (`yard#2`).
    pub fn encounter_of(&self, creature: EntityId) -> Option<&str> {
        let slot = *self.creature_ids.get(&creature)?;
        Some(
            self.encounters[self.creatures[slot].encounter]
                .name
                .as_str(),
        )
    }

    /// The engaged encounters a body is on the ledger of, by their posts' own names.
    pub fn fights_of(&self, id: EntityId) -> impl Iterator<Item = &str> {
        self.encounters
            .iter()
            .filter(move |e| e.phase == Phase::Engaged && e.ledger.is_participant(id))
            .map(|e| e.name.as_str())
    }

    /// Whether a party is on the ledger of an engaged encounter: the roster of its fight
    /// is closed, and nobody takes its number until the fight is over (PARTY.md 2).
    pub fn party_engaged(&self, party: u32) -> bool {
        self.encounters.iter().any(|e| {
            e.phase == Phase::Engaged
                && e.ledger.participants().any(|(_, line)| line.party == party)
        })
    }

    /// The trials a human has passed, as the hub says (START.md 5): told at its arrival and
    /// whenever that changes. In the room of a stage it has not passed its squad lets it
    /// open the fight (`held_back`). Of a human nothing was said of (a zone without a hub)
    /// nothing is held back.
    pub fn set_passed(&mut self, human: EntityId, passed: &[String]) {
        for e in &mut self.encounters {
            let done = e.stage.as_ref().is_some_and(|s| passed.contains(s));
            e.owed.retain(|o| !(done && o.human == human));
        }
        self.passed.insert(human, passed.to_vec());
    }

    /// Whether a commander's squad holds back in this encounter (COMPANIONS.md 9.2): it
    /// is a stage's fight, the commander has not passed that stage and has not taken part in
    /// the fight yet (a blow of his own, one turned on his guard, somebody mended or
    /// helped), whoever began it; nobody was sent in by an order; and he has not stood by
    /// for as long as the stage allows (`TrialDef::hold_s`), nor fallen, nor gone away
    /// (`end_holds`).
    fn held_back(&self, enc: usize, commander: EntityId) -> bool {
        let e = &self.encounters[enc];
        let passed = self.passed.get(&commander);
        let own = match (&e.stage, passed) {
            (Some(stage), Some(passed)) => {
                !passed.contains(stage) && !e.opened.contains(&commander)
            }
            _ => false,
        };
        // Or somebody of his party learns in this fight (`learns`).
        let party = self.parties_seen.get(&commander);
        own || party.is_some_and(|p| self.learners.contains(&(enc, *p)))
    }

    /// Who still learns in which fight, and whose party each commander is of, for this
    /// tick (`held_back`): a human, alive and in person, whose journey the zone told and
    /// lacks the encounter's stage, who stands in its room and has not taken part.
    fn learns(&mut self, zone: &Zone) {
        self.parties_seen = (self.squads.keys())
            .filter_map(|c| Some((*c, zone.player(*c)?.party)))
            .collect();
        let mut learners = Vec::new();
        for (enc, e) in self.encounters.iter().enumerate() {
            let Some(stage) = e.stage.as_ref().filter(|_| e.room != 0) else {
                continue;
            };
            for (human, passed) in &self.passed {
                if !passed.contains(stage)
                    && !e.opened.contains(human)
                    && self.within(zone, *human, e.room, LEARNS_WITHIN)
                    && let Some(p) = zone.player(*human)
                {
                    learners.push((enc, p.party));
                }
            }
        }
        self.learners = learners;
    }

    /// Seconds until the creatures of a cleared encounter stand on their posts again;
    /// `None` while they stand there, and when they do not come back. In their own time, or
    /// sooner, when somebody who needs them has called them (`order`).
    pub fn returns_in(&self, zone: &Zone, encounter: &str) -> Option<u32> {
        let e = self.encounters.iter().find(|e| e.name == encounter)?;
        let left = |at: Tick| tick_delta(at, zone.tick).max(0) as u32;
        let itself = e.respawn_at.map(left);
        let called = e.call.map(|call| left(call.at));
        let soonest = itself.into_iter().chain(called).min()?;
        Some(soonest.div_ceil(zone.rate.hz().max(1)))
    }

    /// Whether a human has won this encounter's fight and owes only the wash: it does not
    /// need the creatures again.
    pub fn owes(&self, human: EntityId, encounter: &str) -> bool {
        self.encounters
            .iter()
            .any(|e| e.name == encounter && e.owed.iter().any(|o| o.human == human))
    }

    /// The fight that is on, or beginning, at this post proves nothing (START.md 3.3:
    /// somebody practises in it): its clearing leaves nobody a debt, and a sparring partner
    /// is back after his creature's own time.
    pub fn spoil(&mut self, encounter: &str) {
        for e in self.encounters.iter_mut().filter(|e| e.name == encounter) {
            e.spoiled = true;
        }
    }

    /// Venom was washed off a human at a shrine: its squad is washed with it. Returns whether
    /// a stage was waiting for it (`washed_off`).
    pub fn washed(&mut self, zone: &mut Zone, human: EntityId) -> bool {
        for m in self.squads.get(&human).into_iter().flatten() {
            if let Some(p) = zone.player_mut(m.id) {
                p.mover.statuses.cleanse();
            }
        }
        self.washed_off(human)
    }

    /// Venom is off a human, by the shrine or by a person's cleanse: the fight that is on
    /// notes it, and a stage that waited for it (`TrialDef::wash`) is judged in a moment
    /// (`settle_washed`). Returns whether one was waiting.
    fn washed_off(&mut self, human: EntityId) -> bool {
        let mut waited = false;
        for e in &mut self.encounters {
            if e.phase == Phase::Engaged {
                e.ledger.washed(human);
            }
            for o in e.owed.iter_mut().filter(|o| o.human == human) {
                o.standing.washed = true;
                waited = true;
            }
        }
        waited
    }

    /// The stages that wait for a clean body: their verdict comes a moment
    /// ([`WASHED_MS`]) after the venom is off, by the shrine, or with the life it took.
    fn settle_washed(&mut self, zone: &Zone, now: Tick, moment: Tick) {
        for e in &mut self.encounters {
            for o in &mut e.owed {
                let carries = carries_venom(zone, o.human);
                o.clean = (!carries).then(|| o.clean.unwrap_or(now));
            }
            let (done, rest) = std::mem::take(&mut e.owed).into_iter().partition(|o| {
                o.clean
                    .is_some_and(|at| tick_delta(now, at) >= moment as i32)
            });
            e.owed = rest;
            for o in done as Vec<Owed> {
                let human = o.human;
                let trial = &zone.content.trials[o.trial];
                let standing = Standing {
                    venom: false,
                    ..o.standing
                };
                self.events.push(DirectorEvent::Trial {
                    human,
                    encounter: e.name.clone(),
                    key: trial.key.clone(),
                    name: trial.name.clone(),
                    verdict: judge(trial, &standing),
                    standing,
                    side: o.side,
                    secs: o.secs,
                });
            }
        }
    }

    /// A human left the zone: its squad goes with it and nothing waits for it any more.
    /// What it still owed of a wash comes back to the caller.
    pub fn human_left(&mut self, zone: &mut Zone, human: EntityId) -> OwedWash {
        let mut kept = OwedWash::default();
        if let Some(members) = self.squads.remove(&human) {
            for m in members {
                self.drop_member(zone, m.id);
            }
        }
        for e in &mut self.encounters {
            e.held.retain(|h| *h != human);
            e.opened.retain(|h| *h != human);
            e.holds.retain(|h| h.commander != human);
            e.beaten_by.retain(|h| *h != human);
            let (his, rest): (Vec<Owed>, Vec<Owed>) = std::mem::take(&mut e.owed)
                .into_iter()
                .partition(|o| o.human == human);
            e.owed = rest;
            kept.0.extend(his.into_iter().map(|o| (e.name.clone(), o)));
            if let Some(teacher) = &mut e.teacher {
                teacher.forget(human);
            }
        }
        self.passed.remove(&human);
        for c in &mut self.creatures {
            c.mind.forget(human);
        }
        self.order_budget.remove(&human);
        self.forget_order(human);
        kept
    }

    /// The body somebody came back in owes what the one he left in owed: the wash of a
    /// fight he had won, with its standing. The venom is the zone's to put on him again.
    pub fn owes_again(&mut self, human: EntityId, owed: OwedWash) {
        for (encounter, o) in owed.0 {
            if let Some(e) = self.encounters.iter_mut().find(|e| e.name == encounter) {
                e.owed.push(Owed {
                    human,
                    clean: None,
                    ..o
                });
            }
        }
    }

    /// An order from `commander` for the squad slots in `slots` (COMPANIONS.md 5.3).
    /// `visible`: whether the commander's client is being sent that body. With no world: on
    /// land a `MoveTo` is refused, as it always was there ([`Director::order_on`] asks the
    /// land's tiles).
    pub fn order(
        &mut self,
        zone: &Zone,
        commander: EntityId,
        slots: u8,
        order: Order,
        visible: &dyn Fn(EntityId) -> bool,
    ) -> Result<(), String> {
        self.order_in(zone, None, commander, slots, order, visible)
    }

    /// [`Director::order`] with the zone's world: on land a `MoveTo` is checked and snapped on
    /// the held tiles (docs/WORLD.md 7, "Orders on land"); on a map as `order`.
    pub fn order_on(
        &mut self,
        zone: &Zone,
        world: &dyn CollisionWorld,
        commander: EntityId,
        slots: u8,
        order: Order,
        visible: &dyn Fn(EntityId) -> bool,
    ) -> Result<(), String> {
        self.order_in(zone, Some(world), commander, slots, order, visible)
    }

    fn order_in(
        &mut self,
        zone: &Zone,
        world: Option<&dyn CollisionWorld>,
        commander: EntityId,
        slots: u8,
        order: Order,
        visible: &dyn Fn(EntityId) -> bool,
    ) -> Result<(), String> {
        let c = zone.player(commander).ok_or("you are not here")?;
        let in_stance = c.alive
            && c.mover.commanding(c.last_input_tick)
            && c.mover.buttons_prev & buttons::COMMAND != 0;
        if !in_stance {
            return Err("orders are given from the command stance".into());
        }
        let hz = zone.rate.hz();
        let budget = self.order_budget.entry(commander).or_insert((zone.tick, 0));
        if tick_delta(zone.tick, budget.0) >= hz as i32 {
            *budget = (zone.tick, 0);
        }
        if budget.1 >= ORDERS_PER_S {
            return Err("too many orders".into());
        }
        budget.1 += 1;
        let members = self.squads.get(&commander).ok_or("you command nobody")?;
        let addressed: Vec<usize> = (0..members.len())
            .filter(|i| slots & (1 << i) != 0)
            .collect();
        if addressed.is_empty() {
            return Err("no such companion".into());
        }
        // On land, the floor of the held tiles a `MoveTo` goes to.
        let mut on_tiles: Option<Vec3> = None;
        match order {
            Order::MoveTo(point) => {
                if !point.is_finite() || (point - c.mover.mv.origin).length() > MOVE_TO_RANGE {
                    return Err("too far".into());
                }
                if let (Some(land), Some(world)) = (&self.land, world) {
                    let from: Vec<Vec3> = addressed
                        .iter()
                        .map(|&i| {
                            zone.player(members[i].id)
                                .map_or(point, |p| p.mover.mv.origin)
                        })
                        .collect();
                    on_tiles = Some(land.move_to(world, point, &from)?);
                } else {
                    let node = self
                        .nav
                        .nearest(point)
                        .filter(|&n| (self.nav.pos(n) - point).truncate().length() <= MOVE_TO_SNAP)
                        .ok_or("nobody can stand there")?;
                    for &i in &addressed {
                        let from = zone
                            .player(members[i].id)
                            .map_or(point, |p| p.mover.mv.origin);
                        let reachable = self
                            .nav
                            .nearest(from)
                            .is_some_and(|a| self.nav.reachable_node(a, node));
                        if !reachable {
                            return Err("there is no way there".into());
                        }
                    }
                }
            }
            Order::Attack(target) => {
                let ok = zone.player(target).is_some_and(|t| t.alive && !t.apart(c))
                    && target != commander
                    && self.owners.get(&target) != Some(&commander)
                    && visible(target);
                if !ok {
                    return Err("no such target in sight".into());
                }
                // Who sends his squad at a creature has opened that fight (9.2).
                if let Some(&slot) = self.creature_ids.get(&target) {
                    self.encounters[self.creatures[slot].encounter].open(commander);
                }
            }
            Order::Follow | Order::Hold => {}
        }
        let now = zone.tick;
        let members = self.squads.get_mut(&commander).expect("checked");
        for i in addressed {
            let m = &mut members[i];
            let here = zone.player(m.id).map_or(Vec3::ZERO, |p| p.mover.mv.origin);
            let frame_now = zone
                .player(m.id)
                .map_or(now, |p| p.last_input_tick.wrapping_add(1));
            // A `MoveTo` goes to the standable spot nearest the point (on land, the held
            // tiles' floor found above).
            let order =
                match order {
                    Order::MoveTo(point) => Order::MoveTo(on_tiles.unwrap_or_else(|| {
                        self.nav.nearest(point).map_or(point, |n| self.nav.pos(n))
                    })),
                    o => o,
                };
            m.mind.set_order(order, here, frame_now);
        }
        self.events.push(DirectorEvent::Squad { commander });
        Ok(())
    }

    fn who(&self, zone: &Zone, id: EntityId) -> Option<Who> {
        if self.creature_ids.contains_key(&id) {
            return None;
        }
        match self.owners.get(&id) {
            Some(&owner) => Some(Who {
                id,
                party: zone.player(owner).map_or(owner, |p| p.party),
                owner,
                human: false,
            }),
            None => zone.player(id).map(|p| Who {
                id,
                party: p.party,
                owner: id,
                human: true,
            }),
        }
    }

    fn in_one_fight(&self, a: u32, b: u32) -> bool {
        self.land.is_none()
            && self.encounters.iter().any(|e| {
                let on = |party: u32| e.ledger.participants().any(|(_, e)| e.party == party);
                e.phase == Phase::Engaged && !e.quiet && on(a) && on(b)
            })
    }

    /// Before the simulation step: every mind thinks and hands its frame over.
    pub fn pre_step(&mut self, zone: &mut Zone, world: &dyn CollisionWorld) {
        // A zone without minds (a town, an arena of humans) pays nothing for having a
        // director.
        if self.squads.is_empty() && self.creatures.is_empty() {
            return;
        }
        let now = zone.tick;
        let mut foes = std::mem::take(&mut self.foes);
        foes.retain(|(party, foe, until)| {
            tick_delta(*until, now) > 0
                && !self
                    .who(zone, *foe)
                    .is_some_and(|foe| self.in_one_fight(*party, foe.party))
        });
        self.foes = foes;
        {
            let (ids, creatures) = (&self.creature_ids, &self.creatures);
            self.view
                .refresh(zone, &|id| ids.get(&id).map(|&i| creatures[i].def));
        }
        self.renew_land(zone, world);
        self.teachers_before(zone);
        self.learns(zone);
        let mut frames: Vec<(EntityId, gm_core::sim::Input)> = Vec::new();
        self.draw_lines(zone);
        let any_line = self.any_line();
        // Which squads wait for their commander, and in whose fight (`held_back`).
        let waiting: Vec<(EntityId, usize)> = self
            .squads
            .keys()
            .flat_map(|&c| (0..self.encounters.len()).map(move |enc| (c, enc)))
            .filter(|&(c, enc)| self.held_back(enc, c))
            .collect();
        let Director {
            view,
            squads,
            creatures,
            encounters,
            foes,
            nav,
            land,
            events,
            players,
            ..
        } = self;
        people::players(&view.bodies, players);
        // The grid its minds walk: the map's, or on land the tiles, of which they read only
        // what is held (`LandGrid::thinking`).
        let unheld_before = land.as_ref().map(LandGrid::thinking);
        let tiled = land.as_ref().map(|l| l.nav(world, now, zone.rate.hz()));
        let on_land = tiled.is_some();
        let nav: &dyn Nav = match &tiled {
            Some(t) => t,
            None => &*nav,
        };
        let companions: usize = squads.values().map(Vec::len).sum();
        let looks = LOOKS.max(companions.div_ceil(PICK_EVERY as usize));
        let mut looked = 0;
        for (&commander, members) in squads.iter_mut() {
            let party = zone.player(commander).map_or(commander, |p| p.party);
            let commander_body = view.bodies.iter().find(|b| b.id == commander && b.alive);
            // Whom the party fights: grievances, and every creature that has one of the
            // party on its threat table.
            let mut party_foes: Vec<EntityId> = foes
                .iter()
                .filter(|(p, _, _)| *p == party)
                .map(|(_, f, _)| *f)
                .collect();
            let own = zone.player(commander);
            // Whom the squad would fight and holds back from (`Doing::Wait`), and who of
            // them is in a fight with its commander (`Doing::Holds`).
            let mut held: Vec<EntityId> = Vec::new();
            let mut on_him: Vec<EntityId> = Vec::new();
            for c in creatures.iter() {
                // (A fight in a room that is shut to its commander, or beyond a line that
                // is, is not a squad's.)
                if any_line && own.zip(zone.player(c.id)).is_some_and(|(p, c)| p.apart(c)) {
                    continue;
                }
                // (In a stage's room the commander has not passed, it opens the fight.)
                if waiting.contains(&(commander, c.encounter)) {
                    held.push(c.id);
                    if encounters[c.encounter].holds_for(commander) {
                        on_him.push(c.id);
                    }
                    continue;
                }
                if c.mind
                    .table()
                    .iter()
                    .any(|(id, _)| view.bodies.iter().any(|b| b.id == *id && b.party == party))
                {
                    // (A boss its commander has not faced is not the squad's to open.)
                    let boss = view
                        .bodies
                        .iter()
                        .find(|b| b.id == c.id && zone.content.creatures[c.def as usize].boss);
                    if boss.is_none_or(|b| {
                        led_against(world, view, &c.mind, b, party, commander_body)
                            || members.iter().any(|m| {
                                view.bodies.iter().any(|x| {
                                    x.id == m.id
                                        && x.alive
                                        && (x.pos - b.pos).length() < BOSS_UPON_US
                                })
                            })
                    }) {
                        party_foes.push(c.id);
                    } else {
                        held.push(c.id);
                    }
                }
            }
            let mut changed = false;
            let mut places: Vec<Option<u8>> = members.iter().map(|m| m.mind.place()).collect();
            for (i, m) in members.iter_mut().enumerate() {
                // (One that is down has no place.)
                places[i] = None;
                if !zone.player(m.id).is_some_and(|p| p.alive) {
                    continue;
                }
                let taken: Vec<u8> = places.iter().flatten().copied().collect();
                let Some(s) = view.senses(zone, m.id, world, nav) else {
                    continue;
                };
                let before = (m.mind.order(), m.mind.doing());
                // One that is beyond a line its commander may not cross (it was there when the
                // line came to be) has nothing to do there: it comes back to him.
                if any_line
                    && zone.player(m.id).is_some_and(Player::over_a_line)
                    && let Some(c) = commander_body
                {
                    frames.push((m.id, m.mind.come_back(&s, c)));
                    changed |= (m.mind.order(), m.mind.doing()) != before;
                    continue;
                }
                let input = m.mind.think(
                    &s,
                    &Squad {
                        commander: commander_body,
                        foes: &party_foes,
                        held: &held,
                        on_him: &on_him,
                        taken: &taken,
                        may_look: looked < looks,
                    },
                );
                looked += m.mind.looked() as usize;
                places[i] = m.mind.place();
                frames.push((m.id, input));
                // An order that ended by itself (its target fell, or was lost) is news to
                // the commander as much as one it gave, and so is what it does.
                changed |= (m.mind.order(), m.mind.doing()) != before;
            }
            if changed {
                events.push(DirectorEvent::Squad { commander });
            }
        }
        // On land the minds share one budget of search a tick: they think from another one each
        // tick, so that the same ones are not the last, held back, every tick (review RV6, 7).
        let n = creatures.len();
        let first = if on_land { now as usize % n.max(1) } else { 0 };
        let mut posed: Vec<(EntityId, u8)> = Vec::new();
        for k in 0..n {
            let c = &mut creatures[(first + k) % n];
            let Some(at) = zone
                .player(c.id)
                .filter(|p| p.alive)
                .map(|p| p.mover.mv.origin)
            else {
                continue;
            };
            if on_land {
                c.farthest = c.farthest.max((at - c.home).truncate().length());
            }
            // One that stands still (the dummy) has no mind: an empty frame
            // a tick, facing its post, so that it stands on the floor like everybody. A
            // person (an `npc`) turns to the player before him (`people`); one posed (seated,
            // or on his knees) is held so, as a scene holds its cast, and turns to nobody.
            if let Some(d) = zone.content.creatures.get(c.def as usize)
                && d.still
            {
                if let Some(stance) = c.pose {
                    if zone.player(c.id).is_some_and(|p| p.staged.is_none()) {
                        posed.push((c.id, stance));
                    }
                    continue;
                }
                let mut yaw = c.yaw;
                if let Some(p) = zone.player(c.id).filter(|_| d.npc) {
                    let faced = people::faces(players, at, c.faces);
                    c.faces = faced.map(|(id, _)| id);
                    let face = faced.map(|(_, them)| them);
                    let (was, dt) = (p.mover.yaw, zone.rate.dt());
                    // One going round his stops: stopped by the player before him where he
                    // shuts no narrow way, standing his time at a stop, or on his way at a
                    // walk (`people::Round::doing`).
                    if let Some(round) = c.round.as_mut()
                        && let Some(s) = view.senses(zone, c.id, world, nav)
                    {
                        let speed = p.mover.mv.velocity.truncate().length();
                        let sees = people::Sees {
                            id: c.id,
                            at,
                            yaw: was,
                            speed,
                            faced,
                            bodies: s.bodies,
                        };
                        let input = match round.doing(&sees, s.world, now, zone.rate.hz()) {
                            people::Doing::Face(them) => c
                                .mind
                                .stand_at(&s, people::turned(at, was, Some(them), was, dt)),
                            people::Doing::Stand(way) => {
                                let way = way.unwrap_or(c.yaw);
                                c.mind.stand_at(&s, people::turned(at, was, None, way, dt))
                            }
                            people::Doing::Walk(goal) => {
                                let pace = people::pace(speed, p.sheet.derived.max_speed);
                                c.mind.amble(&s, goal, people::AT_STOP * 0.5, pace)
                            }
                        };
                        frames.push((c.id, input));
                        continue;
                    }
                    yaw = people::turned(at, was, face, c.yaw, dt);
                }
                frames.push((
                    c.id,
                    Input {
                        yaw,
                        ..Input::default()
                    },
                ));
                continue;
            }
            // Whom it does not notice by sight: the companions of a commander who has not
            // faced it (a boss) or whose squad holds back in the stage's fight, and who beat
            // it, for a sparring partner. (Each until they strike it, or are sent at it; the
            // tank of a squad that holds the line for its commander is there to be seen.)
            c.mind.overlooks.clear();
            let boss = view
                .bodies
                .iter()
                .find(|b| b.id == c.id && zone.content.creatures[c.def as usize].boss);
            let beaten_by = &encounters[c.encounter].beaten_by;
            c.mind.overlooks.extend(beaten_by);
            for (&commander, members) in squads.iter() {
                let unfaced = |b: &Body| {
                    let leader = view.bodies.iter().find(|x| x.id == commander);
                    let party = zone.player(commander).map_or(commander, |p| p.party);
                    !led_against(world, view, &c.mind, b, party, leader)
                };
                if beaten_by.contains(&commander)
                    || waiting.contains(&(commander, c.encounter))
                    || boss.is_some_and(unfaced)
                {
                    let on_line = waiting.contains(&(commander, c.encounter))
                        && encounters[c.encounter].holds_for(commander);
                    let sent = |m: &&Member| {
                        m.mind.attack_order() == Some(c.id) || on_line && m.role() == Role::Tank
                    };
                    let quiet = members.iter().filter(|m| !sent(m)).map(|m| m.id);
                    c.mind.overlooks.extend(quiet);
                }
            }
            // Whom its room is shut to, and who stands beyond a line, it is not shown.
            c.mind.shut_out.clear();
            if any_line && let Some(me) = zone.player(c.id) {
                let apart = |b: &&Body| {
                    b.creature.is_none() && zone.player(b.id).is_some_and(|p| p.apart(me))
                };
                c.mind
                    .shut_out
                    .extend(view.bodies.iter().filter(apart).map(|b| b.id));
            }
            let Some(s) = view.senses(zone, c.id, world, nav) else {
                continue;
            };
            // A teacher on his knee, and one whose pupil has walked off his ground.
            let teacher = encounters[c.encounter].teacher.as_ref();
            let input = match teacher.map(|t| (t.kneels(), t.stays(), t.pupil())) {
                Some((true, _, _)) => c.mind.kneel(&s),
                Some((_, true, Some(pupil))) => c.mind.watch(&s, pupil),
                _ => c.mind.think(&s),
            };
            frames.push((c.id, input));
            if on_land && c.first.is_none() {
                c.first = c.mind.target();
            }
        }
        for (id, input) in frames {
            zone.drive(id, input);
        }
        // (Posed from the first tick, on the floor under his post, turned as it is; the
        // stance is the zone's word to every client, as a scene's is.)
        for (id, stance) in posed {
            zone.stage(world, id, stance);
        }
        let searches = tiled.as_ref().map_or((0, 0, 0), |t| t.searches());
        if let (Some(l), Some(before)) = (land.as_mut(), unheld_before) {
            l.thought(before, searches);
        }
        self.measure_harm(zone);
    }

    /// What a lent squad's blows do to a stage's creatures while somebody of its party who is
    /// here has not passed that stage (`TrialDef::squad_harm`): the room is theirs to win.
    fn measure_harm(&self, zone: &mut Zone) {
        for (&commander, members) in &self.squads {
            let party = zone.player(commander).map_or(commander, |p| p.party);
            for m in members {
                let stage = m
                    .mind
                    .target()
                    .and_then(|id| self.creature_ids.get(&id))
                    .and_then(|&c| self.encounters[self.creatures[c].encounter].stage.as_ref());
                let trial =
                    stage.and_then(|key| zone.content.trials.iter().find(|t| t.key == *key));
                let harm = trial.filter(|t| t.squad_harm < 1000).and_then(|t| {
                    let learns = zone.players().any(|p| {
                        p.party == party
                            && self
                                .passed
                                .get(&p.id)
                                .is_some_and(|passed| !passed.contains(&t.key))
                    });
                    learns.then_some(t.squad_harm as f32 / 1000.0)
                });
                if let Some(p) = zone.player_mut(m.id) {
                    p.harm = harm.unwrap_or(1.0);
                }
            }
        }
    }

    /// On land, the renewal of the tiles' holds when one is due (once a second), any tile it
    /// builds flooded against `world`. The zone calls it before [`Director::pre_step`] with the
    /// world its posts' tiles were flooded against, every door open, so that all its tiles
    /// keep one rule (review RV2, F7); `pre_step` then finds the renewal done. Without that call
    /// `pre_step` renews against the world it is given, as before.
    /// It reads the bodies as they stand this tick: the view is refreshed first when a renewal
    /// is due (it was the tick before's: review RV6, 8).
    pub fn renew_tiles(&mut self, zone: &Zone, world: &dyn CollisionWorld) {
        if !self.renewal_due(zone) {
            return;
        }
        let (ids, creatures) = (&self.creature_ids, &self.creatures);
        self.view
            .refresh(zone, &|id| ids.get(&id).map(|&i| creatures[i].def));
        self.renew_land(zone, world);
    }

    /// Whether a renewal of the tiles' holds is due this tick: on land, with minds, once a
    /// second. The zone asks before it lists the world a renewal floods against (review RV6, 8).
    pub fn renewal_due(&self, zone: &Zone) -> bool {
        !(self.squads.is_empty() && self.creatures.is_empty())
            && self
                .land
                .as_ref()
                .is_some_and(|l| l.due(zone.tick, zone.rate.hz()))
    }

    /// On land, once a second (docs/WORLD.md 7, "Minds on land"): the tiles round every body
    /// a mind is near held anew (within the sight and a chase's margin of a living creature
    /// with a mind; the nearest to a mind first), and round every commander with a squad as
    /// far as a `MoveTo` reaches; the rest dropped. A body a creature knows that is farther
    /// is not held for it: a search towards it ends at once where its tiles are not held
    /// (and the creature, leashed, goes no farther than its tether whichever way).
    fn renew_land(&mut self, zone: &Zone, world: &dyn CollisionWorld) {
        let Some(land) = &mut self.land else {
            return;
        };
        if !land.due(zone.tick, zone.rate.hz()) {
            return;
        }
        let minds: Vec<(Vec3, &Creature)> = self
            .creatures
            .iter()
            .filter(|c| !zone.content.creatures[c.def as usize].still)
            .filter_map(|c| {
                let p = zone.player(c.id).filter(|p| p.alive)?;
                Some((p.mover.mv.origin, &c.mind))
            })
            .collect();
        let mut near: Vec<(f32, Vec3, f32)> = Vec::new();
        for b in self
            .view
            .bodies
            .iter()
            .filter(|b| b.alive && b.creature.is_none())
        {
            let nearest = minds
                .iter()
                .filter_map(|(at, mind)| {
                    let d = (*at - b.pos).length();
                    (d <= mind.sight + CHASE_MARGIN).then_some(d)
                })
                .fold(f32::MAX, f32::min);
            if nearest < f32::MAX {
                near.push((nearest, b.pos, BODY_HOLD));
            }
        }
        for (&commander, members) in &self.squads {
            let led = self
                .view
                .bodies
                .iter()
                .find(|b| b.id == commander && b.alive);
            if let Some(b) = led.filter(|_| !members.is_empty()) {
                near.push((0.0, b.pos, MOVE_TO_RANGE));
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let bodies: Vec<(Vec3, f32)> = near.into_iter().map(|(_, p, r)| (p, r)).collect();
        land.renew(world, zone.tick, &bodies);
    }

    /// On land: each creature's part in encounter `enc`'s fight, which ends now (before a
    /// reset puts them back on their posts).
    fn record_chases(&mut self, zone: &Zone, enc: usize, state: EncounterState) {
        if self.land.is_none() {
            return;
        }
        let name = self.encounters[enc].name.clone();
        for &c in &self.encounters[enc].creatures {
            let slot = &mut self.creatures[c];
            let at = zone.player(slot.id).map(|p| p.mover.mv.origin);
            self.chased.push(Chase {
                encounter: name.clone(),
                state,
                creature: slot.id,
                name: slot.name.clone(),
                first: slot.first.take(),
                farthest: std::mem::take(&mut slot.farthest),
                at_end: at.map_or(0.0, |p| (p - slot.home).truncate().length()),
                post: slot.home,
            });
        }
    }

    /// On land, the creatures' parts in the fights that ended since this was last asked.
    pub fn take_chases(&mut self) -> Vec<Chase> {
        std::mem::take(&mut self.chased)
    }

    /// The land's grid, where the zone runs on land.
    pub fn land(&self) -> Option<&LandGrid> {
        self.land.as_ref()
    }

    /// After the simulation step: the ledgers, the encounters, the dead.
    pub fn post_step(&mut self, zone: &mut Zone, world: &dyn CollisionWorld, events: &[ZoneEvent]) {
        self.put_back(zone, world);
        if self.squads.is_empty() && self.creatures.is_empty() {
            self.foes.clear();
            return;
        }
        let now = zone.tick;
        let hz = zone.rate.hz();
        let ticks = |ms: u32| -> Tick { (ms as u64 * hz as u64).div_ceil(1000) as Tick };
        for ev in events {
            match *ev {
                ZoneEvent::Hit {
                    attacker,
                    target,
                    amount,
                    kind,
                    absorbed,
                    ..
                } => {
                    let a_slot = self.creature_ids.get(&attacker).copied();
                    let t_slot = self.creature_ids.get(&target).copied();
                    match (a_slot, t_slot) {
                        // Somebody hurt a creature.
                        (None, Some(slot)) => {
                            let Some(who) = self.who(zone, attacker) else {
                                continue;
                            };
                            let ordered = !who.human
                                && self.squads.get(&who.owner).is_some_and(|ms| {
                                    ms.iter().any(|m| {
                                        m.id == attacker && m.mind.attack_order() == Some(target)
                                    })
                                });
                            let enc = self.creatures[slot].encounter;
                            self.creatures[slot].mind.hurt_by(attacker, amount as f32);
                            self.engage(zone, enc);
                            self.lesson_begins(zone, attacker, target);
                            if kind != HitKind::Dot {
                                self.lesson_struck(zone, attacker, target);
                            }
                            let e = &mut self.encounters[enc];
                            if who.human {
                                e.open(who.id);
                            }
                            e.ledger.dealt(&who, target, amount.max(0) as u32, ordered);
                            // A blow of its own is an act (a poison's pulse is not), and
                            // whoever was given a boon has now fought with it.
                            if kind != HitKind::Dot {
                                e.ledger.landed(&who, kind == HitKind::Area, now);
                                e.ledger.acted(&who, now);
                                e.ledger.fought(attacker, now);
                            }
                            e.last_damage = now;
                        }
                        // A creature hurt somebody.
                        (Some(slot), None) => {
                            let Some(who) = self.who(zone, target) else {
                                continue;
                            };
                            let enc = self.creatures[slot].encounter;
                            // (A guard that is up holds its eye by the whole blow, whatever
                            // came through: a shield that stops half is no less in its way.)
                            let up = zone.player(target).is_some_and(|p| {
                                matches!(
                                    p.mover.guard,
                                    GuardState::Block | GuardState::Parry { .. }
                                )
                            });
                            // In a room that is a lesson it is the person before it whose eye it
                            // meets: a blow he takes while he holds the fight does it too (a
                            // Veteran with a crossbow has no guard to take one on), and a
                            // companion's guard does not take it from him.
                            let lesson = self.creatures[slot].mind.teaches;
                            let holds = self.encounters[enc].ledger.holding(target, now);
                            let whole = match lesson {
                                true => who.human && (up || holds),
                                false => up,
                            };
                            let on_guard = match (whole, lesson && !who.human) {
                                (true, _) => absorbed + amount,
                                (_, true) => 0,
                                _ => absorbed,
                            };
                            if on_guard > 0 {
                                self.creatures[slot]
                                    .mind
                                    .blocked_by(target, on_guard as f32);
                            }
                            self.creatures[slot].mind.alert(target);
                            self.engage(zone, enc);
                            let blow = matches!(kind, HitKind::Melee | HitKind::Projectile);
                            let acting = acting(zone, target);
                            let e = &mut self.encounters[enc];
                            // (One turned on his guard is his part; one that merely fell
                            // on him, or on his squad, is not.)
                            if who.human && absorbed > 0 {
                                e.open(who.id);
                            }
                            if acting {
                                e.ledger.acted(&who, now);
                            }
                            e.ledger.struck(
                                &who,
                                amount.max(0) as u32,
                                (amount + absorbed).max(0) as u32,
                                blow,
                                now,
                            );
                            if blow {
                                e.ledger.fought(target, now);
                            }
                            e.last_damage = now;
                            if blow && absorbed > 0 {
                                self.lesson_turned(zone, attacker, target, Turned::Blocked);
                            } else if blow {
                                self.lesson_landed(zone, attacker, target);
                            }
                        }
                        // Bodies that are not creatures: a party remembers who hurt it.
                        (None, None) => {
                            let (Some(a), Some(t)) =
                                (self.who(zone, attacker), self.who(zone, target))
                            else {
                                continue;
                            };
                            if a.party != t.party {
                                if self.in_one_fight(a.party, t.party) {
                                    continue;
                                }
                                let until = now.wrapping_add(ticks(GRIEVANCE_MS));
                                self.foes
                                    .retain(|(p, f, _)| !(*p == t.party && *f == attacker));
                                self.foes.push((t.party, attacker, until));
                            } else if attacker != target {
                                for e in &mut self.encounters {
                                    if e.phase == Phase::Engaged {
                                        e.ledger.wounded(attacker, amount.max(0) as u32);
                                    }
                                }
                            }
                        }
                        (Some(_), Some(_)) => {}
                    }
                }
                // A creature's blow parried: the defender's work in full, as much as a
                // blow taken (COMPANIONS.md 11), and an act of its own.
                ZoneEvent::Parried {
                    defender,
                    attacker,
                    raw,
                } => {
                    let (Some(&slot), Some(who)) =
                        (self.creature_ids.get(&attacker), self.who(zone, defender))
                    else {
                        continue;
                    };
                    let enc = self.creatures[slot].encounter;
                    self.creatures[slot]
                        .mind
                        .blocked_by(defender, raw.max(0) as f32);
                    self.engage(zone, enc);
                    let e = &mut self.encounters[enc];
                    if who.human {
                        e.open(who.id);
                    }
                    e.ledger.acted(&who, now);
                    e.ledger.struck(&who, 0, raw.max(0) as u32, true, now);
                    e.ledger.fought(defender, now);
                    self.lesson_turned(zone, attacker, defender, Turned::Parried);
                }
                ZoneEvent::Missed { attacker } => self.lesson_left(zone, attacker),
                ZoneEvent::Refused { attacker, target } => {
                    self.lesson_refused(zone, attacker, target)
                }
                ZoneEvent::StatusApplied {
                    target,
                    status,
                    source,
                    fresh,
                } => {
                    self.touched(zone, target, status, source, fresh);
                    self.supported(zone, target, status, source, fresh);
                    if status == Status::Regen && source != 0 {
                        for e in &mut self.encounters {
                            if e.phase == Phase::Engaged {
                                e.ledger.mends(source, target);
                            }
                        }
                    }
                }
                ZoneEvent::Healed {
                    target,
                    source,
                    amount,
                } => {
                    // Self-applied Regen has no source: it is the target's own.
                    let healer = if source == 0 { target } else { source };
                    let Some(who) = self.who(zone, healer) else {
                        continue;
                    };
                    for enc in 0..self.encounters.len() {
                        // (Whoever mends into a room that is shut to it is no part of the
                        // fight in there.)
                        if self.shut_out(enc, who.owner) {
                            continue;
                        }
                        let e = &mut self.encounters[enc];
                        if e.phase != Phase::Engaged || !e.ledger.is_participant(target) {
                            continue;
                        }
                        let credit = e.ledger.healed(&who, target, amount.max(0) as u32);
                        if credit > 0 {
                            // Mending oneself is no act of the fight (a kit, one's Regen).
                            if healer != target {
                                e.ledger.acted(&who, now);
                                if who.human {
                                    e.open(who.id);
                                }
                            }
                            // (A teacher fights who fights him, and nobody who mends.)
                            let teaches = e.teacher.is_some();
                            for &c in e.creatures.iter().filter(|_| !teaches) {
                                if self.creatures[c].mind.knows(target) {
                                    self.creatures[c].mind.healing_by(healer, credit as f32);
                                }
                            }
                        }
                    }
                }
                ZoneEvent::Killed { victim, killer, .. } => {
                    if let Some(&slot) = self.creature_ids.get(&victim) {
                        // Whose blow felled it (START.md 5: the last blow).
                        let e = &mut self.encounters[self.creatures[slot].encounter];
                        if e.phase == Phase::Engaged {
                            e.ledger.felled(victim, killer);
                        }
                        continue;
                    }
                    // The dead wait while their party is still in the encounter.
                    let holder = self
                        .encounters
                        .iter()
                        .position(|e| e.phase == Phase::Engaged && e.ledger.is_participant(victim));
                    if let Some(enc) = holder {
                        self.encounters[enc].ledger.died(victim);
                    }
                    match self.owners.get(&victim).copied() {
                        Some(owner) => {
                            if let Some(m) = self
                                .squads
                                .get_mut(&owner)
                                .and_then(|ms| ms.iter_mut().find(|m| m.id == victim))
                            {
                                m.held_by = holder;
                                m.back_at = Some(now.wrapping_add(ticks(COMPANION_RESPAWN_MS)));
                            }
                        }
                        None => {
                            if let Some(enc) = holder {
                                zone.set_hold(victim, true);
                                self.encounters[enc].held.push(victim);
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        self.teachers_after(zone);
        self.note_acts(zone);
        self.end_holds(zone, now, hz);
        self.settle_washed(zone, now, ticks(WASHED_MS));
        self.tell_participants(zone);
        for enc in 0..self.encounters.len() {
            self.run_encounter(zone, world, enc, now, hz);
        }
        self.raise_companions(zone, world, now);
    }

    /// The squads that hold back in a fight that is on for their commanders (`held_back`):
    /// each joins it once he has stood by for as long as the stage allows
    /// (`TrialDef::hold_s`), and at once when he is down or has gone out of the fight's
    /// reach: nobody's idleness, fall or flight freezes a fight.
    fn end_holds(&mut self, zone: &Zone, now: Tick, hz: u32) {
        let commanders: Vec<EntityId> = self.squads.keys().copied().collect();
        for enc in 0..self.encounters.len() {
            let e = &self.encounters[enc];
            let trial = zone
                .content
                .trials
                .iter()
                .find(|t| e.stage.as_ref() == Some(&t.key));
            let Some(trial) = trial.filter(|_| e.phase == Phase::Engaged) else {
                continue;
            };
            let allowed = trial.hold_s as Tick * hz;
            for &commander in &commanders {
                if !self.held_back(enc, commander) {
                    continue;
                }
                let mine =
                    |id: EntityId| id == commander || self.owners.get(&id) == Some(&commander);
                let e = &self.encounters[enc];
                let on = e.creatures.iter().any(|&c| {
                    let table = self.creatures[c].mind.table();
                    table.iter().any(|(id, _)| mine(*id))
                });
                let body = zone.player(commander).filter(|p| p.alive && !p.ghost);
                let near = body
                    .is_some_and(|p| (p.mover.mv.origin - e.anchor).length() <= e.leash + 256.0);
                let known = e.holds.iter().find(|h| h.commander == commander).copied();
                if !on && known.is_none() {
                    continue;
                }
                let hold = known.unwrap_or(Hold {
                    commander,
                    since: now,
                    away: None,
                });
                let hold = Hold {
                    away: (!near).then(|| hold.away.unwrap_or(now)),
                    ..hold
                };
                let away = hold.away.is_some_and(|since| {
                    tick_delta(now, since) >= (OUT_MS as u64 * hz as u64).div_ceil(1000) as i32
                });
                let e = &mut self.encounters[enc];
                e.holds.retain(|h| h.commander != commander);
                if body.is_none() || away || tick_delta(now, hold.since) >= allowed as i32 {
                    e.open(commander);
                } else {
                    e.holds.push(hold);
                }
            }
        }
    }

    /// Who holds its fight this tick (COMPANIONS.md 11): every body on an engaged
    /// encounter's ledger that has an ability running or its guard up, and whoever has a
    /// taunt standing on one of the encounter's creatures. The ledger makes streaks of it.
    fn note_acts(&mut self, zone: &Zone) {
        let now = zone.tick;
        for enc in 0..self.encounters.len() {
            if self.encounters[enc].phase != Phase::Engaged || self.encounters[enc].quiet {
                continue;
            }
            let mut active: Vec<EntityId> = self.encounters[enc]
                .ledger
                .participants()
                .map(|(id, _)| id)
                .filter(|&id| acting(zone, id))
                .collect();
            for &c in &self.encounters[enc].creatures {
                let taunter = zone
                    .player(self.creatures[c].id)
                    .filter(|p| p.alive)
                    .and_then(|p| p.mover.statuses.get(Status::Taunt))
                    .map(|slot| slot.source);
                if let Some(id) = taunter
                    && !active.contains(&id)
                {
                    active.push(id);
                }
            }
            for id in active {
                if let Some(who) = self.who(zone, id) {
                    self.encounters[enc].ledger.acted(&who, now);
                }
            }
        }
    }

    /// `StatusApplied`, for the lesson of the wash and for who took part in a fight: a
    /// creature put something on a body that washes off, or that only a shrine takes off; a
    /// human put something on a creature.
    fn touched(
        &mut self,
        zone: &Zone,
        target: EntityId,
        status: Status,
        source: EntityId,
        fresh: bool,
    ) {
        let encounter_of =
            |d: &Director, id| d.creature_ids.get(&id).map(|&c| d.creatures[c].encounter);
        if let Some(enc) = encounter_of(self, source) {
            if washes_off(status)
                && let Some(who) = self.who(zone, target)
            {
                self.engage(zone, enc);
                let e = &mut self.encounters[enc];
                if e.phase == Phase::Engaged && status.lingers() {
                    e.ledger.afflicted(&who);
                }
            }
        } else if let Some(enc) = encounter_of(self, target)
            && let Some(who) = self.who(zone, source).filter(|who| who.human)
        {
            self.encounters[enc].open(who.id);
        }
        // (A cleanse that took something; of venom, when none is left and it had some.)
        if status == Status::Cleanse
            && fresh
            && !self.owners.contains_key(&target)
            && !carries_venom(zone, target)
        {
            self.washed_off(target);
        }
    }

    /// `StatusApplied`: support, when it mattered (COMPANIONS.md 11). A control or a bane
    /// put new on a creature of an engaged encounter, or a boon taken off it; a cleanse
    /// that took something off an ally; a boon put new on an ally, counted when the ally
    /// then fights. One's own boons and one's own cleansing are not support.
    fn supported(
        &mut self,
        zone: &Zone,
        target: EntityId,
        status: Status,
        source: EntityId,
        fresh: bool,
    ) {
        if !fresh || source == 0 || source == target {
            return;
        }
        let Some(who) = self.who(zone, source) else {
            return;
        };
        let now = zone.tick;
        if let Some(&slot) = self.creature_ids.get(&target) {
            let e = &mut self.encounters[self.creatures[slot].encounter];
            if e.phase == Phase::Engaged && hinders(status) {
                e.ledger.helped(&who);
                e.ledger.acted(&who, now);
            }
            return;
        }
        let ally = zone.player(target).is_some_and(|p| p.party == who.party);
        if !ally {
            return;
        }
        let fight = self.encounters.iter().position(|e| {
            e.phase == Phase::Engaged
                && (e.ledger.is_participant(target) || e.ledger.is_participant(source))
        });
        let Some(enc) = fight.filter(|&enc| !self.shut_out(enc, who.owner)) else {
            return;
        };
        let e = &mut self.encounters[enc];
        match status {
            Status::Cleanse => {
                e.ledger.helped(&who);
                e.ledger.acted(&who, now);
                if who.human {
                    e.open(who.id);
                }
            }
            Status::Haste | Status::Fortify | Status::Fury => e.ledger.boon(&who, target, now),
            _ => {}
        }
    }

    /// The humans of every party that got onto an engaged encounter's ledger since it was
    /// last looked at are told the fight is theirs (`Told`, `Engaged`), once. News of an
    /// encounter is for the parties that fight it, wherever their people stand, and for
    /// nobody who merely stands near (START.md 5).
    fn tell_participants(&mut self, zone: &Zone) {
        for e in &mut self.encounters {
            if e.quiet || e.phase != Phase::Engaged || e.ledger.is_empty() {
                continue;
            }
            let parties = e.ledger.parties();
            for p in zone.players() {
                if !parties.contains(&p.party)
                    || e.told.contains(&p.id)
                    || p.shut & e.room != 0
                    || self.creature_ids.contains_key(&p.id)
                    || self.owners.contains_key(&p.id)
                {
                    continue;
                }
                e.told.push(p.id);
                self.events.push(DirectorEvent::Told {
                    name: e.name.clone(),
                    human: p.id,
                    state: EncounterState::Engaged,
                });
            }
        }
    }

    /// An idle encounter becomes engaged.
    fn engage(&mut self, zone: &Zone, enc: usize) {
        let e = &mut self.encounters[enc];
        if e.phase != Phase::Idle {
            return;
        }
        e.phase = Phase::Engaged;
        // What support is worth goes by the size of the fight: the health of its
        // creatures together (COMPANIONS.md 11).
        let health: u64 = e
            .creatures
            .iter()
            .filter_map(|&c| zone.player(self.creatures[c].id))
            .map(|p| p.max_health().max(0) as u64)
            .sum();
        let (gap, sustain) = self.hold_ms;
        e.ledger = Ledger::with_rules(
            zone.tick,
            Rules::holding(zone.rate.hz(), health, gap, sustain),
        );
        (e.last_damage, e.last_there) = (zone.tick, zone.tick);
        e.out_since.clear();
        e.told.clear();
        // Nobody is on the ledger yet: who fights it is told as it gets there
        // (`tell_participants`), wherever it stands, and nobody else is told at all.
        self.events.push(DirectorEvent::Encounter {
            name: e.name.clone(),
            state: EncounterState::Engaged,
            tell: Vec::new(),
        });
    }

    fn run_encounter(
        &mut self,
        zone: &mut Zone,
        world: &dyn CollisionWorld,
        enc: usize,
        now: Tick,
        hz: u32,
    ) {
        let ticks = |ms: u32| -> Tick { (ms as u64 * hz as u64).div_ceil(1000) as Tick };
        match self.encounters[enc].phase {
            Phase::Idle => {
                self.settle_lent(enc, now);
                // A creature that perceived somebody engages the whole encounter.
                let seen = self.encounters[enc]
                    .creatures
                    .iter()
                    .any(|&c| self.creatures[c].mind.engaged());
                if seen {
                    self.engage(zone, enc);
                }
            }
            Phase::Engaged => {
                // Pull one, fight all.
                let known: Vec<EntityId> = self.encounters[enc]
                    .creatures
                    .iter()
                    .flat_map(|&c| self.creatures[c].mind.table())
                    .map(|(id, _)| id)
                    .collect();
                for &c in &self.encounters[enc].creatures.clone() {
                    for &id in &known {
                        self.creatures[c].mind.alert(id);
                    }
                }
                let all_dead = self.encounters[enc]
                    .creatures
                    .iter()
                    .all(|&c| !zone.player(self.creatures[c].id).is_some_and(|p| p.alive));
                let teacher = self.encounters[enc].teacher.as_ref();
                if all_dead || teacher.is_some_and(|t| t.yielded()) {
                    self.clear(zone, enc, now, hz);
                    return;
                }
                if teacher.is_some() {
                    let long = tick_delta(now, self.encounters[enc].ledger.engaged)
                        >= ticks(MAX_ENCOUNTER_MS) as i32;
                    if self.breaks_off(zone, enc, ticks(OUT_MS)) || long {
                        self.reset(zone, world, enc, now, hz);
                    }
                    return;
                }
                // Parties with nobody alive in the leash go out after a while.
                let (anchor, leash) = (self.encounters[enc].anchor, self.encounters[enc].leash);
                let parties = self.encounters[enc].ledger.parties();
                for party in parties {
                    let present = self.encounters[enc].ledger.participants().any(|(id, e)| {
                        e.party == party
                            && zone.player(id).is_some_and(|p| {
                                p.alive
                                    && !p.ghost
                                    && (p.mover.mv.origin - anchor).length() <= leash + 256.0
                            })
                    });
                    let e = &mut self.encounters[enc];
                    if present {
                        e.out_since.retain(|(p, _)| *p != party);
                        continue;
                    }
                    let since = match e.out_since.iter().find(|(p, _)| *p == party) {
                        Some((_, t)) => *t,
                        None => {
                            e.out_since.push((party, now));
                            now
                        }
                    };
                    if tick_delta(now, since) >= ticks(OUT_MS) as i32 {
                        self.party_out(zone, enc, party, now, hz);
                    }
                }
                // (No quiet while somebody it is fought by stands in its room: a chase, or a
                // long breath behind a pillar, threw a whole fight away until 2026-12-25.)
                if self.somebody_is_in_there(zone, enc) {
                    self.encounters[enc].last_there = now;
                }
                let e = &self.encounters[enc];
                let still = |since: Tick| tick_delta(now, since) >= ticks(QUIET_MS) as i32;
                let quiet = still(e.last_damage) && still(e.last_there);
                let long = tick_delta(now, e.ledger.engaged) >= ticks(MAX_ENCOUNTER_MS) as i32;
                // The last party went out, nothing has happened for a while, or it has
                // gone on too long.
                let nobody = e.ledger.is_empty()
                    && e.creatures
                        .iter()
                        .all(|&c| !self.creatures[c].mind.engaged());
                if quiet || long || nobody {
                    self.reset(zone, world, enc, now, hz);
                }
            }
            Phase::Cleared => {
                let due = self.encounters[enc]
                    .respawn_at
                    .is_some_and(|at| tick_delta(now, at) >= 0);
                // (Or before that, for somebody who needs them: `order`.)
                if !due && !self.called_back(zone, enc, now, hz) {
                    return;
                }
                // Not onto a body: a post that is stood on waits. (A teacher gets up where he
                // knelt.)
                let teaches = self.encounters[enc].teacher.is_some();
                let free = teaches
                    || self.encounters[enc].creatures.iter().all(|&c| {
                        let home = self.creatures[c].home;
                        !zone
                            .players()
                            .any(|p| p.alive && (p.mover.mv.origin - home).length() < 64.0)
                    });
                if free || self.waited_enough(enc, now, hz) {
                    self.restore(zone, world, enc);
                    self.stands_again(enc, !due);
                    self.tell_rested(zone, enc);
                }
            }
        }
    }

    /// A sparring partner is up again: who beat him and is still by hears of it.
    fn tell_rested(&mut self, zone: &Zone, enc: usize) {
        let e = &self.encounters[enc];
        let by = |id: &EntityId| {
            zone.player(*id)
                .is_some_and(|p| (p.mover.mv.origin - e.anchor).length() <= e.leash + 256.0)
        };
        let tell: Vec<EntityId> = e.beaten_by.iter().copied().filter(by).collect();
        if !tell.is_empty() {
            self.events.push(DirectorEvent::Rested {
                encounter: e.name.clone(),
                tell,
            });
        }
    }

    /// Put every creature of an encounter back on its post, whole. One whose post somebody
    /// stands on is put beside it and walks there when it can: two bodies a hair's breadth
    /// in each other held each other for good until 2026-12-24
    /// (`gm_core::collide::sweep_bodies`), and nobody is raised inside somebody.
    fn restore(&mut self, zone: &mut Zone, world: &dyn CollisionWorld, enc: usize) {
        if self.teacher_stands(zone, enc) {
            return;
        }
        let creatures = self.encounters[enc].creatures.clone();
        let own: Vec<EntityId> = creatures.iter().map(|&c| self.creatures[c].id).collect();
        let stood_on = |&c: &usize| {
            let post = Aabb::around(self.creatures[c].home, Hull::Player);
            let mut others = zone.players().filter(|p| p.alive && !own.contains(&p.id));
            others.any(|p| p.aabb().overlaps(&post))
        };
        let (beside, on): (Vec<usize>, Vec<usize>) = creatures.into_iter().partition(stood_on);
        for &c in on.iter().chain(&beside) {
            let slot = &mut self.creatures[c];
            let at = if beside.contains(&c) {
                zone.spot_near(world, slot.home, Hull::Player)
            } else {
                slot.home
            };
            zone.revive(slot.id, at, slot.yaw, true);
            slot.mind.reset();
        }
    }

    /// Let an encounter's dead go.
    fn release(&mut self, zone: &mut Zone, enc: usize, party: Option<u32>, now: Tick, hz: u32) {
        let back = now.wrapping_add((RELEASE_RESPAWN_MS as u64 * hz as u64).div_ceil(1000) as Tick);
        let held = std::mem::take(&mut self.encounters[enc].held);
        let mut keep = Vec::new();
        for id in held {
            let of_party = zone.player(id).map(|p| p.party);
            if party.is_none() || of_party == party {
                zone.set_hold(id, false);
            } else {
                keep.push(id);
            }
        }
        self.encounters[enc].held = keep;
        for (&owner, members) in self.squads.iter_mut() {
            let owner_party = zone.player(owner).map(|p| p.party);
            if party.is_some() && owner_party != party {
                continue;
            }
            for m in members.iter_mut().filter(|m| m.held_by == Some(enc)) {
                m.held_by = None;
                m.back_at = Some(back);
            }
        }
    }

    /// A party goes out (COMPANIONS.md 9): its damage is undone and its dead are released.
    fn party_out(&mut self, zone: &mut Zone, enc: usize, party: u32, now: Tick, hz: u32) {
        let members: Vec<EntityId> = self.encounters[enc]
            .ledger
            .participants()
            .filter(|(_, e)| e.party == party)
            .map(|(id, _)| id)
            .collect();
        let back = self.encounters[enc].ledger.remove_party(party);
        // Its people are out of the fight: when others carry it on, for them it is reset
        // (when nobody does, the encounter's own reset tells them).
        if !self.encounters[enc].ledger.is_empty() {
            let e = &mut self.encounters[enc];
            let (gone, stay): (Vec<EntityId>, Vec<EntityId>) = e
                .told
                .iter()
                .partition(|id| zone.player(**id).is_none_or(|p| p.party == party));
            e.told = stay;
            for human in gone {
                self.events.push(DirectorEvent::Told {
                    name: e.name.clone(),
                    human,
                    state: EncounterState::Reset,
                });
            }
        }
        for (creature, amount) in back {
            if let Some(p) = zone.player_mut(creature)
                && p.alive
            {
                p.health = (p.health as i64 + amount as i64).min(p.max_health() as i64) as i32;
            }
        }
        for &c in &self.encounters[enc].creatures.clone() {
            for &id in &members {
                self.creatures[c].mind.forget(id);
            }
        }
        self.encounters[enc].out_since.retain(|(p, _)| *p != party);
        self.release(zone, enc, Some(party), now, hz);
    }

    /// The venom goes out of a squad with the fight it came from: the shrine is its
    /// commander's lesson, and a companion does not press `E`.
    fn squads_clean(&mut self, zone: &mut Zone, enc: usize) {
        let fought: Vec<EntityId> = self.encounters[enc]
            .ledger
            .participants()
            .filter(|(_, line)| !line.human)
            .map(|(id, _)| id)
            .collect();
        for id in fought {
            if let Some(p) = zone.player_mut(id) {
                p.mover.statuses.remove(Status::Venom);
            }
        }
    }

    fn reset(
        &mut self,
        zone: &mut Zone,
        world: &dyn CollisionWorld,
        enc: usize,
        now: Tick,
        hz: u32,
    ) {
        let tell = std::mem::take(&mut self.encounters[enc].told);
        self.record_chases(zone, enc, EncounterState::Reset);
        self.restore(zone, world, enc);
        self.release(zone, enc, None, now, hz);
        self.squads_clean(zone, enc);
        let e = &mut self.encounters[enc];
        e.phase = Phase::Idle;
        e.ledger = Ledger::new(now);
        e.out_since.clear();
        e.opened.clear();
        e.holds.clear();
        e.spoiled = false;
        self.events.push(DirectorEvent::Encounter {
            name: e.name.clone(),
            state: EncounterState::Reset,
            tell,
        });
    }

    fn clear(&mut self, zone: &mut Zone, enc: usize, now: Tick, hz: u32) {
        let tell = std::mem::take(&mut self.encounters[enc].told);
        let (anchor, leash) = (self.encounters[enc].anchor, self.encounters[enc].leash);
        let secs = (tick_delta(now, self.encounters[enc].ledger.engaged).max(0) as u32) / hz.max(1);
        self.record_chases(zone, enc, EncounterState::Cleared { secs });
        // Loot (COMPANIONS.md 10): bosses only, and nothing from one that was called back
        // before its time (START.md 5, "In order").
        let lent = self.encounters[enc].lent.take();
        let boss = self.encounters[enc].boss.filter(|_| lent.is_none());
        let boss_loot = boss.and_then(|b| {
            zone.content.creatures[self.creatures[b].def as usize]
                .loot
                .clone()
        });
        let ledger = &self.encounters[enc].ledger;
        if let Some(l) = boss_loot.filter(|l| l.components > 0) {
            let present = |party: u32| {
                ledger.participants().any(|(id, e)| {
                    e.party == party
                        && zone.player(id).is_some_and(|p| {
                            p.alive && (p.mover.mv.origin - anchor).length() <= leash + 256.0
                        })
                })
            };
            // A fight that does not count for him pays him nothing (START.md 5, "Doors"):
            // with doors a friend who is behind walks to the Warden through rooms he has
            // not won, and the books will refuse him the stage. The drop is shared among
            // those of the ledger whose turn this stage is, by the journey the zone told;
            // one nothing was told of (a zone without a hub) is asked nothing.
            let stage = self.encounters[enc].stage.as_ref();
            let at = stage.and_then(|key| zone.content.stages.iter().position(|s| &s.trial == key));
            let in_turn = |human: EntityId| match (at, self.passed.get(&human)) {
                (Some(at), Some(passed)) => zone.content.shut_by(at, passed).is_none(),
                _ => true,
            };
            let here = |human: EntityId| zone.player(human).is_some() && in_turn(human);
            let parties = ledger.loot_parties(present, here);
            let split = loot::split(l.components as u32, &parties);
            let mut grants: Vec<LootGrant> = Vec::new();
            let mut next = [0usize; 2];
            for (member, count) in &split {
                let human = *member as EntityId;
                let party = zone.player(human).map_or(human, |p| p.party);
                // The ceiling: a party that brought companions draws from the standard list.
                let (list, cursor) = if ledger.has_companions(party) {
                    (&l.standard, &mut next[0])
                } else {
                    (&l.top, &mut next[1])
                };
                let items = (0..*count)
                    .map(|_| {
                        let item = list[*cursor % list.len()].clone();
                        *cursor += 1;
                        item
                    })
                    .collect();
                grants.push(LootGrant {
                    human,
                    items,
                    coin: 0,
                });
            }
            if !grants.is_empty() {
                // The coin is the whole party's (ECONOMY.md 12: a boss drops a silver or
                // two): evenly, and what is left over a silver each to the first in the
                // split's order, so that two silver among three is 1, 1, 0 and not 2, 0, 0.
                let each = l.coin / grants.len() as u32;
                let rest = (l.coin - each * grants.len() as u32) as usize;
                for (i, g) in grants.iter_mut().enumerate() {
                    g.coin = each + u32::from(i < rest);
                    // And one of each thing the kill gives everybody it pays (a
                    // bandage: ECONOMY.md 12.2), after the parts.
                    g.items.extend(l.each.iter().cloned());
                }
                self.kills += 1;
                self.events.push(DirectorEvent::Loot {
                    encounter: self.encounters[enc].name.clone(),
                    kill: self.kills,
                    grants,
                });
            }
        }
        // Trials (COMPANIONS.md 11): every human participant against every trial of this
        // encounter.
        let name = self.encounters[enc].name.clone();
        // (A teacher's fight is his pupil's alone: who mended that one was taught nothing.)
        let pupil = self.encounters[enc].teacher.as_ref().map(|t| t.pupil());
        let humans: Vec<EntityId> = ledger
            .participants()
            .filter(|(id, e)| e.human && pupil.is_none_or(|p| p == Some(*id)))
            .map(|(id, _)| id)
            .collect();
        // (Those of this fight who won it before and still owed the wash: this one counts.)
        let spoiled = self.encounters[enc].spoiled;
        let mut owed: Vec<Owed> = Vec::new();
        let (mut rest, mut winners): (u16, Vec<EntityId>) = (0, Vec::new());
        for (index, trial) in zone
            .content
            .trials
            .iter()
            .enumerate()
            .filter(|(_, t)| t.map == self.map && t.encounter == encounter_base(&name))
        {
            for &human in &humans {
                let Some(mut standing) = ledger.standing(human, secs) else {
                    continue;
                };
                // (Who has passed it has learned it: no wash is asked of him again.)
                let his = self.passed.get(&human);
                let learned = his.is_some_and(|p| p.contains(&trial.key));
                standing.venom = !learned && carries_venom(zone, human);
                // Beside somebody of his party who has this stage already (START.md 5,
                // "Doors"): what is asked of him then is the trial's `beside`.
                let party = zone.player(human).map(|p| p.party);
                let has_it = |mate: &EntityId| {
                    *mate != human
                        && zone.player(*mate).map(|p| p.party) == party
                        && self.passed.get(mate).is_none_or(|p| p.contains(&trial.key))
                };
                standing.beside = his.is_some() && !learned && humans.iter().any(has_it);
                let (verdict, side) = (judge(trial, &standing), ledger.side(human));
                // All but the wash: its verdict waits for that (START.md 5).
                if owes_the_wash(trial, &standing) && !spoiled {
                    owed.push(Owed {
                        human,
                        trial: index,
                        standing,
                        side,
                        secs,
                        clean: None,
                    });
                    self.events.push(DirectorEvent::Owes {
                        human,
                        encounter: name.clone(),
                        key: trial.key.clone(),
                    });
                    continue;
                }
                if trial.rest_s > 0 && verdict.is_ok() && !spoiled {
                    rest = rest.max(trial.rest_s);
                    winners.push(human);
                }
                self.events.push(DirectorEvent::Trial {
                    human,
                    encounter: name.clone(),
                    key: trial.key.clone(),
                    name: trial.name.clone(),
                    verdict,
                    standing,
                    side,
                    secs,
                });
            }
        }
        self.release(zone, enc, None, now, hz);
        self.squads_clean(zone, enc);
        let respawn = self.encounters[enc]
            .creatures
            .iter()
            .map(|&c| zone.content.creatures[self.creatures[c].def as usize].respawn_s)
            .max()
            .unwrap_or(0)
            .max(rest);
        let teaches = self.encounters[enc].teacher.is_some();
        for &c in &self.encounters[enc].creatures.clone() {
            match teaches {
                true => self.creatures[c].mind.calm(),
                false => self.creatures[c].mind.reset(),
            }
        }
        let e = &mut self.encounters[enc];
        e.phase = Phase::Cleared;
        if let Some(teacher) = &mut e.teacher {
            teacher.rests();
        }
        e.out_since.clear();
        e.opened.clear();
        e.holds.clear();
        e.spoiled = false;
        e.owed.retain(|o| !humans.contains(&o.human));
        e.owed.extend(owed);
        e.beaten_by.retain(|h| !winners.contains(h));
        e.beaten_by.extend(winners);
        e.cleared_at = now;
        let ordinary = (respawn > 0).then_some(respawn as Tick * hz);
        e.respawn_at = Director::returns_at(lent, ordinary, now, hz);
        self.events.push(DirectorEvent::Encounter {
            name,
            state: EncounterState::Cleared { secs },
            tell,
        });
    }

    /// The whole map made new (START.md 5, "Doors": a dungeon when it is empty, for the
    /// next raiders): every encounter back on its posts and whole, whatever its phase,
    /// and nothing left of what was fought: no ledger, no wash owed, nobody a sparring
    /// partner remembers, no return on its way. Whoever is still there is told that his
    /// fight is over, as at any reset. The zone calls it; nothing in here does.
    pub fn renew(&mut self, zone: &mut Zone, world: &dyn CollisionWorld) {
        let (now, hz) = (zone.tick, zone.rate.hz());
        for enc in 0..self.encounters.len() {
            self.reset(zone, world, enc, now, hz);
            let e = &mut self.encounters[enc];
            e.respawn_at = None;
            e.call = None;
            e.lent = None;
            e.owed.clear();
            e.beaten_by.clear();
            (e.last_damage, e.last_there, e.cleared_at) = (now, now, now);
        }
    }

    /// Companions that are due stand up beside their commander.
    fn raise_companions(&mut self, zone: &mut Zone, world: &dyn CollisionWorld, now: Tick) {
        let mut due: Vec<(EntityId, EntityId)> = Vec::new();
        for (&owner, members) in &self.squads {
            if !zone.player(owner).is_some_and(|p| p.alive && !p.ghost) {
                continue;
            }
            for m in members {
                if m.held_by.is_none()
                    && m.back_at.is_some_and(|at| tick_delta(now, at) >= 0)
                    && zone.player(m.id).is_some_and(|p| !p.alive)
                {
                    due.push((owner, m.id));
                }
            }
        }
        for (owner, id) in due {
            let (at, yaw) = {
                let c = zone.player(owner).expect("checked");
                (c.mover.mv.origin, c.mover.yaw)
            };
            let wards = zone
                .player(owner)
                .map_or_else(Vec::new, |c| c.wards.clone());
            let spot = spot_beside(zone, world, at, yaw, &wards);
            zone.revive(id, spot, yaw, false);
            if let Some(m) = self
                .squads
                .get_mut(&owner)
                .and_then(|ms| ms.iter_mut().find(|m| m.id == id))
            {
                m.back_at = None;
            }
        }
    }

    /// The state of an encounter by name, for reports and tests.
    pub fn encounter_engaged(&self, name: &str) -> bool {
        self.encounters
            .iter()
            .any(|e| e.name == name && e.phase == Phase::Engaged)
    }

    /// The own part of every human on the ledger of an engaged encounter, now (START.md
    /// 5: a client is told its part while a rule applies to its fight), and of those who
    /// have won one and owe the wash. Never for an encounter of creatures that only stand.
    pub fn taking_part(&self, zone: &Zone) -> Vec<Part<'_>> {
        let hz = zone.rate.hz().max(1);
        let mut out = Vec::new();
        for e in self.encounters.iter().filter(|e| !e.quiet) {
            let on = e.phase == Phase::Engaged;
            out.extend(
                e.owed
                    .iter()
                    .filter(|o| !(on && e.ledger.is_participant(o.human)))
                    .map(|o| Part {
                        human: o.human,
                        encounter: e.name.as_str(),
                        standing: Standing {
                            venom: o.clean.is_none(),
                            ..o.standing
                        },
                        holding: false,
                        over: true,
                    }),
            );
            if !on {
                continue;
            }
            let secs = (tick_delta(zone.tick, e.ledger.engaged).max(0) as u32) / hz;
            let pupil = e.teacher.as_ref().map(|t| t.pupil());
            let fights = |id: EntityId| pupil.is_none_or(|p| p == Some(id));
            let humans = e.ledger.participants().filter(|(_, entry)| entry.human);
            for (id, _) in humans.filter(|(id, _)| fights(*id)) {
                if let Some(standing) = e.ledger.standing(id, secs) {
                    out.push(Part {
                        human: id,
                        encounter: e.name.as_str(),
                        standing: Standing {
                            venom: carries_venom(zone, id),
                            ..standing
                        },
                        holding: e.ledger.holding(id, zone.tick),
                        over: false,
                    });
                }
            }
        }
        out
    }

    /// The ledger of an engaged encounter.
    pub fn ledger(&self, name: &str) -> Option<&Ledger> {
        self.encounters
            .iter()
            .find(|e| e.name == name && e.phase == Phase::Engaged)
            .map(|e| &e.ledger)
    }

    /// The living creatures of an encounter: `(id, health)`.
    pub fn creatures_of(&self, zone: &Zone, name: &str) -> Vec<(EntityId, i32)> {
        self.encounters
            .iter()
            .filter(|e| e.name == name)
            .flat_map(|e| e.creatures.iter())
            .filter_map(|&c| {
                let p = zone.player(self.creatures[c].id)?;
                p.alive.then_some((p.id, p.health))
            })
            .collect()
    }

    /// Whom a creature is fighting.
    pub fn creature_target(&self, id: EntityId) -> Option<EntityId> {
        self.creature_ids
            .get(&id)
            .and_then(|&slot| self.creatures[slot].mind.target())
    }

    /// Where the creatures of an encounter are posted: its anchor.
    pub fn anchor(&self, name: &str) -> Option<Vec3> {
        self.encounters
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.anchor)
    }

    /// Minds the director runs right now (for the per-mind time budget).
    pub fn minds(&self) -> usize {
        self.creatures.len() + self.squads.values().map(|m| m.len()).sum::<usize>()
    }
}
