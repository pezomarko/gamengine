//! A player's stand-in (the headless client and the offline acceptance): it walks to the
//! creatures a map posts, commands its squad from the stance, keeps itself out of what it
//! cannot fight, and moves on when a post is cleared. It plays the leader: its squad does
//! the work, under its orders.

use glam::Vec3;
use gm_core::build::Sheet;
use gm_core::sim::{Input, anim, buttons, tick_delta};
use gm_core::tick::Tick;
use gm_core::vocab::{EntityId, Status};

use crate::companion::Order;
use crate::fighter::{Engage, Fighter};
use crate::kit::{KitPlan, Role, Use};
use crate::nav::Nav;
use crate::sense::{Body, Senses};

/// How long the stance is held for one round of orders, when in it the first order is sent,
/// and how long after it the second.
const STANCE_MS: u32 = 800;
const ORDER_AT_MS: u32 = 350;
const SECOND_ORDER_MS: u32 = 200;
/// A post counts as cleared when nothing lives near it for this long.
const CLEAR_MS: u32 = 1500;
/// And for this long when it is near the post and has it in view now and then at most: the
/// Antechamber's is a gallery, and a leader below its edge walked round and round there till
/// the creatures came back, in one run of six (2026-12-24, 100 seeds a body).
const BLIND_CLEAR_MS: u32 = 6000;
/// The raider judges a post from this near, with the post in view.
const POST_RADIUS: f32 = 640.0;
/// The squad is ordered again this often while it has members without an order.
const REORDER_MS: u32 = 4000;
/// A second creature seen after the orders went out is answered no sooner than this.
const RESPLIT_MS: u32 = 1000;
/// Where a leader whose Attack is a shot fights from: nearer than a companion of its kind
/// (380). Past a squad in the way few shots land from there (COMPANIONS.md 11, 100 seeds a
/// body: from 380 the ranged bodies did their part at the Gate in 88 to 95, from 250 in 99 to
/// 100).
const RANGE: f32 = 250.0;
/// A companion with less than this of its health (per mille) is mended by a leader who can.
const HURT: u16 = 800;
/// A leader who fights leaves the fight with this much of its health, sits out of sight, and
/// comes back with that much.
const HURT_SELF: f32 = 0.45;
const WELL: f32 = 0.8;
/// One that stays in its fights (`Raider::stays`) drinks from the first cell of its item bar (a
/// bandage) under this much of its health, a press every `DRINK_MS`.
const DRINK: f32 = 0.5;
const DRINK_MS: u32 = 600;
/// After a post falls the leader sits, and its squad with it (SKILLS.md 2): until the
/// wounds it is shown have closed and its own MP is back, no sooner than `REST_MIN_MS` (a
/// caster's MP comes back slower than health, and the leader is not shown it) and no later
/// than `REST_MAX_MS`.
const REST_MIN_MS: u32 = 15_000;
const REST_MAX_MS: u32 = 60_000;
const MATE_GOES: f32 = 256.0;
/// One that was put somewhere else between two frames, this far off, fell and rose again.
const RISEN: f32 = 512.0;
/// After a lost try it goes in again when its squad stands within this of it, all of it, and
/// everybody is well.
const TOGETHER: f32 = 500.0;
/// A shrine this near a post is that room's: who took part in the fight washes there once it
/// is won (START.md 5: the Antechamber's lesson), standing this near it, and gives the walk
/// up after this long. (The way in is 92 units wide: one body that stands in it shuts it.)
const SHRINE_NEAR: f32 = 800.0;
const SHRINE_REACH: f32 = 80.0;
const WASH_MS: u32 = 45_000;

/// What the raider asks of its zone besides its input frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    Order {
        slots: u8,
        order: Order,
    },
    /// It stands at a shrine and washes.
    Wash,
    /// It stands at a door or a chest and presses `E` (START.md 5, "Doors"): the fixture,
    /// by its number in the map.
    Use(usize),
}

/// What a raider has to do at a fixture before it goes on (START.md 5, "Doors"): where to
/// stand, and which fixture to press there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Errand {
    pub stand: Vec3,
    pub fixture: usize,
    /// A door (a chest otherwise).
    pub door: bool,
    /// `E` would be taken now: a chest is ready; the raid holds a door's key (the lid that
    /// showed it is up).
    pub ready: bool,
}

/// How near its standing place a raider presses, and how often it presses again: at a
/// chest soon; at a door after as long as a player waits for a mate who is not at it (the
/// zone refuses the first press then and names him, and the second goes on without him).
const ERRAND_REACH: f32 = 24.0;
const ERRAND_EVERY_MS: u32 = 700;
pub const DOOR_AGAIN_MS: u32 = 8_000;
/// How many ticks after a lid has come to rest a raider takes the key for held.
const LID_MARGIN: Tick = 24;

/// The errand the fixtures of a map set a raider at `tick`: of the first door that is still
/// shut, in the map's order, the chest that holds its key once that is ready, then the door
/// itself once the raid holds the key. None while that door's chest is still guarded (the
/// room is to be fought first), while a lid or a leaf is on its way, and when every door is
/// open.
pub fn errand(fixtures: &gm_core::fixture::Fixtures, tick: Tick) -> Option<Errand> {
    use gm_core::fixture::{FixtureIs, chest, door};
    let shut = |i: &usize| {
        fixtures.is(*i) == Some(FixtureIs::Door) && fixtures.state(*i) == Some(door::SHUT)
    };
    let first = (0..fixtures.len()).find(shut)?;
    // (A door whose chest's lid is still on its way is the errand already, and not ready.)
    let fixture = match fixtures.opened_by(first).map(|c| (c, fixtures.state(c))) {
        Some((chest, Some(chest::READY))) => chest,
        Some((_, Some(chest::OPEN))) | None => first,
        _ => return None,
    };
    // Before a door's sill, on its party's side; before a chest's front.
    let before = match fixtures.is(fixture) {
        Some(FixtureIs::Door) => Vec3::new(-40.0, 0.0, 0.0),
        _ => Vec3::new(44.0, 0.0, 0.0),
    };
    let door = fixture == first;
    Some(Errand {
        stand: fixtures.placed()[fixture].to_map(before),
        fixture,
        door,
        // (A client's reckoning of the zone's tick runs a few ticks ahead of the zone: a press
        // in the tick the lid comes to rest is refused there, and a door is not asked again
        // for long.)
        ready: !door || fixtures.key_held(first, tick.wrapping_sub(LID_MARGIN)),
    })
}

/// A companion as its commander knows it (the zone's `Squad` message).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mate {
    pub id: EntityId,
    /// Its squad slot: the bit an order names it by.
    pub slot: u8,
    pub role: Role,
    /// The body its `Attack` order names, if it has one.
    pub attacking: Option<EntityId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Advance,
    Command {
        since: Tick,
        /// The creature the squad kills first.
        target: EntityId,
        /// Another one for the tanks to keep busy meanwhile.
        other: Option<EntityId>,
        /// Orders sent in this stance.
        sent: u8,
    },
    Watch,
    Rest {
        since: Tick,
    },
    Done,
}

/// The creature posts of a map as a raider's objectives: one per encounter (the middle of
/// its posts), in the order a walk from `from` reaches them.
pub fn objectives(nav: &dyn Nav, from: Vec3, posts: &[(String, Vec3)]) -> Vec<Vec3> {
    let mut groups: Vec<(&str, Vec3, f32)> = Vec::new();
    for (encounter, at) in posts {
        match groups.iter_mut().find(|g| g.0 == encounter) {
            Some(g) => {
                g.1 += *at;
                g.2 += 1.0;
            }
            None => groups.push((encounter, *at, 1.0)),
        }
    }
    let mut out: Vec<(f32, Vec3)> = groups
        .into_iter()
        .map(|(_, sum, n)| {
            let at = sum / n;
            let walk = nav.path_between(from, at).map_or(f32::MAX, |path| {
                path.windows(2).map(|w| (w[1] - w[0]).length()).sum()
            });
            (walk, at)
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|(_, at)| at).collect()
}

/// How a leader takes part once its orders are given, beside `fights` and `stands`: the
/// manners the measure of taking part needs (COMPANIONS.md 11). None of them attacks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Manner {
    /// As `fights` and `stands` say.
    #[default]
    Leads,
    /// A pure tank: it walks up to the foe, keeps its guard up (a shield held, a parry
    /// pressed again and again), and uses its body skill when that is no blow (the
    /// Veteran's bellow).
    Tanks,
    /// A pure healer: it mends whoever of its squad is hurt and uses its body skill on
    /// them when that is no blow (the Elder's purify).
    Mends,
    /// One press of the guard when it first stands before the foe, and nothing after.
    Once,
    /// A bystander who drinks: it stands in the foe's swings and uses the first cell of
    /// its item bar (a kit) whenever it is hurt. Nothing else.
    Sips,
}

pub struct Raider {
    fighter: Fighter,
    /// The kit the fighter's plan was made of, by its abilities' ids: a kit that changes
    /// under it (a cell the ladder opened, a weapon put on) is planned again.
    kit: Vec<u16>,
    /// Creature posts to clear, in order.
    objectives: Vec<Vec3>,
    at: usize,
    phase: Phase,
    /// Where it came from: the way back out of trouble.
    home: Option<Vec3>,
    target: Option<EntityId>,
    /// Since when nothing has lived at the post, seen from before it; and from near it.
    clear_since: Option<Tick>,
    empty_since: Option<Tick>,
    last_order: Tick,
    /// Fight with its own kit after ordering, instead of staying back.
    pub fights: bool,
    /// Walk into the fight after ordering and do nothing there (for measuring what an
    /// idle body that is merely hit ends with, START.md 5); `fights` wins.
    pub stands: bool,
    /// A manner of taking part without attacking; anything but `Leads` wins over both.
    pub manner: Manner,
    /// The objective at which `Manner::Once` has pressed its one button.
    pressed: Option<usize>,
    /// The map's shrines, and the one it has still to wash at, with the ticks it may yet
    /// spend walking there.
    pub shrines: Vec<Vec3>,
    wash: Option<(Vec3, Tick)>,
    /// Where it sits once it has washed: at the post it won. Beside the shrine it and its
    /// squad would be in the way of the next one who has to wash.
    aside: Option<Vec3>,
    /// It has left the fight hurt (`HURT_SELF`) and is not well again.
    hurt: bool,
    /// It lost this try (it fell, or its whole squad did) at that tick, and has not got its
    /// squad together again. (Until 2026-12-25 it went back in at once, hurt and one by one:
    /// a second try was lost in 70 of 170, and gathered first in 49 of 169: COMPANIONS.md 14.)
    lost: Option<Tick>,
    /// What the map's fixtures set it to do before it goes on, as whoever drives it reads
    /// them each frame ([`errand`]); and when it pressed last.
    pub errand: Option<Errand>,
    pressed_at: Option<(Tick, usize)>,
    /// Where it was a frame ago.
    was: Option<Vec3>,
    /// It has just been turned back to a room (`turn_to`): what that stage lacks may be the
    /// wash alone.
    turned: bool,
    /// It gives no orders: a player has no key for any (COMPANIONS.md 5.3), and its squad
    /// does what it does by itself.
    pub silent: bool,
    /// It strikes and shoots whoever stands in the way, as a beginner does: the minds spare a
    /// friend who is in the line, and a player's hands do not (B-48).
    pub careless: bool,
    /// It stays in the fight however hurt (`HURT_SELF` is not for it): one without a squad,
    /// whose leaving only resets the fight to whole (the valley's fights, W6 4.8). It drinks
    /// what the first cell of its item bar holds when it is hurt (`DRINK`): a bound newcomer's
    /// bandages; with nothing there the press does nothing.
    pub stays: bool,
    /// One that gives no orders: how long it does nothing once a post's creatures can see
    /// it (a newcomer who reads, turns and looks for the key), in milliseconds.
    pub late_ms: u32,
    /// The objective whose creatures could first see it, and when.
    met: Option<(usize, Tick)>,
    /// Against two creatures, send the tanks to the second while the rest kill the first
    /// (otherwise everybody on the first).
    pub split: bool,
    /// Orders asked for so far.
    pub orders: u32,
}

impl Raider {
    pub fn new(seed: u64, sheet: &Sheet, yaw: f32, objectives: Vec<Vec3>) -> Raider {
        Raider {
            fighter: Fighter::new(seed, KitPlan::of(&sheet.kit), yaw),
            kit: sheet.kit.abilities.iter().map(|a| a.id.0).collect(),
            objectives,
            at: 0,
            phase: Phase::Advance,
            home: None,
            target: None,
            clear_since: None,
            empty_since: None,
            last_order: 0,
            fights: false,
            stands: false,
            manner: Manner::Leads,
            pressed: None,
            shrines: Vec::new(),
            wash: None,
            aside: None,
            hurt: false,
            lost: None,
            errand: None,
            pressed_at: None,
            was: None,
            turned: false,
            silent: false,
            careless: false,
            stays: false,
            late_ms: 0,
            met: None,
            split: true,
            orders: 0,
        }
    }

    /// Every objective is cleared.
    /// To the place before a fixture, and `E` there: when it stands, and again every
    /// `ERRAND_EVERY_MS` until the fixture's state has changed and the errand with it.
    fn at_fixture(&mut self, s: &Senses<'_>, errand: Errand) -> (Input, Option<Request>) {
        let feet = s.pos() + Vec3::Z * gm_core::trace::Hull::Player.mins().z;
        if (feet - errand.stand).truncate().length() >= ERRAND_REACH {
            return (self.fighter.go(s, errand.stand, ERRAND_REACH * 0.5).0, None);
        }
        let every = match errand.door {
            true => DOOR_AGAIN_MS,
            false => ERRAND_EVERY_MS,
        };
        let every = (every * s.hz / 1000) as i32;
        let due = self.pressed_at.is_none_or(|(at, fixture)| {
            fixture != errand.fixture || gm_core::sim::tick_delta(s.tick, at) >= every
        });
        let still = s.me.mv.velocity.truncate().length() <= 10.0;
        let ask = (errand.ready && due && still).then(|| {
            self.pressed_at = Some((s.tick, errand.fixture));
            Request::Use(errand.fixture)
        });
        (self.fighter.idle(s, None), ask)
    }

    pub fn done(&self) -> bool {
        self.phase == Phase::Done
    }

    pub fn objective(&self) -> usize {
        self.at
    }

    /// Turn to another objective: the one it was on is behind a room that is shut to it
    /// (START.md 5, "In order"), and this is the one that opens it. (It rests out first,
    /// after a fight: the pass may still be on its way to the books.)
    pub fn turn_to(&mut self, at: usize) {
        if at != self.at && !matches!(self.phase, Phase::Rest { .. }) {
            self.at = at;
            self.turned = true;
            self.phase = Phase::Advance;
            self.target = None;
            (self.clear_since, self.empty_since) = (None, None);
        }
    }

    /// The shrine of a post's room, for one who takes part in its fight and has its venom
    /// on him, and the ticks he may spend walking there.
    fn shrine(&self, s: &Senses<'_>, post: Vec3) -> Option<(Vec3, Tick)> {
        let takes_part = self.fights || matches!(self.manner, Manner::Tanks | Manner::Mends);
        let takes_part = takes_part && s.me.statuses.has(Status::Venom);
        let far = |at: &Vec3| (*at - post).length();
        let near = |at: &Vec3| takes_part && far(at) < SHRINE_NEAR;
        let shrines = self.shrines.iter().copied().filter(near);
        let nearest = shrines.min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.map(|at| (at, s.ticks(WASH_MS)))
    }

    /// The objectives, in the order it takes them.
    pub fn objectives(&self) -> &[Vec3] {
        &self.objectives
    }

    /// What it is doing, for logs.
    pub fn describe(&self) -> String {
        format!(
            "objective {} of {} {:?} target {:?}",
            self.at,
            self.objectives.len(),
            self.phase,
            self.target
        )
    }

    /// One frame. `squad`: the companions it commands, as the zone's `Squad` message lists
    /// them.
    pub fn think(&mut self, s: &Senses<'_>, squad: &[Mate]) -> (Input, Option<Request>) {
        self.fighter.lanes = self.fights;
        let me = s.pos();
        let home = *self.home.get_or_insert(me);
        let kit = &s.sheet.kit;
        if !self
            .kit
            .iter()
            .copied()
            .eq(kit.abilities.iter().map(|a| a.id.0))
        {
            self.kit = kit.abilities.iter().map(|a| a.id.0).collect();
            self.fighter.plan = KitPlan::of(kit);
        }
        let Some(&objective) = self.objectives.get(self.at) else {
            // Every post is cleared: what the last room's chest holds, and its door, are
            // still to be opened before the raid is done.
            if let Some(errand) = self.errand {
                return self.at_fixture(s, errand);
            }
            self.phase = Phase::Done;
            return (self.fighter.idle(s, None), None);
        };
        // What lives at this post and can be seen, by the raider or through its squad: a
        // creature belongs to the post nearest to it.
        // (Among the posts still to clear: the creatures of a cleared post are dead, and
        // a boss that another leader's fight has drawn towards an earlier room is still
        // this post's. The people gate of 2026-12-24: one of two leaders took the
        // Warden's post for cleared while the other fought him by the antechamber, and
        // walked out of the raid.)
        let ahead = &self.objectives[self.at..];
        let near_post = |b: &Body| {
            let d = (b.pos - objective).length();
            d < 1400.0 && ahead.iter().all(|o| (b.pos - *o).length() >= d)
        };
        // One the fight is on belongs to this post wherever the fight has carried it (a
        // boss that followed a leader who fights toward the last room is not gone).
        let target = self.target;
        let fought =
            |b: &Body| target == Some(b.id) || squad.iter().any(|m| m.attacking == Some(b.id));
        let living: Vec<&Body> = s
            .bodies
            .iter()
            .filter(|b| b.alive && b.creature.is_some() && (near_post(b) || fought(b)))
            .collect();
        let squad_bodies: Vec<&Body> = s
            .bodies
            .iter()
            .filter(|b| b.alive && squad.iter().any(|m| m.id == b.id))
            .collect();
        // A living companion without an `Attack` order, or with one that names a body
        // known to be dead: new, risen again, or its target fell. (A target the leader is
        // not shown is not known to be dead: the zone ends an order with its target.)
        let unordered = !self.silent
            && squad_bodies.iter().any(|b| {
                squad.iter().any(|m| {
                    m.id == b.id
                        && m.attacking
                            .is_none_or(|t| s.body(t).is_some_and(|t| !t.alive))
                })
            });

        let tanks: u8 = squad
            .iter()
            .filter(|m| self.split && m.role == Role::Tank)
            .fold(0, |mask, m| mask | 1 << m.slot);
        let seen_by_squad = |b: &Body| {
            squad_bodies.iter().any(|m| {
                (m.pos - b.pos).length() < 1400.0
                    && s.world
                        .trace(
                            gm_core::trace::Hull::Point,
                            m.pos + Vec3::Z * 22.0,
                            b.centre(),
                        )
                        .fraction
                        >= 1.0
            })
        };
        let mut seen: Vec<&Body> = living
            .iter()
            .copied()
            .filter(|b| s.sees(b) || seen_by_squad(b))
            .collect();
        seen.sort_by(|a, b| s.dist(a).total_cmp(&s.dist(b)));
        // What the squad's damage dealers are on already is what they stay on.
        let focus = squad
            .iter()
            .filter(|m| m.role != Role::Tank)
            .filter_map(|m| m.attacking)
            .find_map(|id| seen.iter().find(|b| b.id == id).copied());
        // A creature that can see the raider within its sight: time to be elsewhere.
        let sight_of = |b: &Body| {
            b.creature
                .and_then(|c| s.pack.creatures.get(c as usize))
                .map_or(800.0, |d| d.sight)
        };
        let exposed_to = |b: &Body| s.dist(b) < sight_of(b) + 80.0 && s.sees(b);
        let hostile = |b: &Body| b.creature.is_some();
        let party = s.party;
        let my_id = s.id;
        let careless = self.careless;
        let ally = move |b: &Body| b.party == party && b.id != my_id && !careless;

        // The post is cleared when the raider stands before it, looks at it, and nothing has
        // lived there for a while. (From afar an empty view proves nothing: a client is not
        // shown what is round the corner.)
        let near = (me - objective).truncate().length() < POST_RADIUS;
        let in_view = near
            && s.world
                .trace(
                    gm_core::trace::Hull::Point,
                    s.eye(),
                    objective + Vec3::Z * 24.0,
                )
                .fraction
                >= 1.0;
        // Nor while one of its squad is on a creature that is not known to be dead: the zone
        // ends an order with its target. (A leader who sat hurt before the Warden's post, his
        // squad and he round the corner, walked out of the raid.)
        let on_one = |m: &Mate| {
            m.attacking
                .is_some_and(|t| s.body(t).is_none_or(|b| b.alive))
        };
        let nobody = living.is_empty() && !squad.iter().any(on_one);
        let lasts = |since: &mut Option<Tick>, holds: bool, ms: u32| {
            if !holds {
                *since = None;
                return false;
            }
            tick_delta(s.tick, *since.get_or_insert(s.tick)) >= s.ticks(ms) as i32
        };
        let seen_empty = lasts(&mut self.clear_since, nobody && in_view, CLEAR_MS);
        if lasts(&mut self.empty_since, nobody && near, BLIND_CLEAR_MS) || seen_empty {
            self.at += 1;
            (self.clear_since, self.empty_since) = (None, None);
            self.target = None;
            self.phase = Phase::Rest { since: s.tick };
            self.aside = None;
            self.home = Some(me);
            // (One that a foe kept it from is still owed.)
            self.wash = self.shrine(s, objective).or(self.wash);
        }
        if std::mem::take(&mut self.turned) {
            self.wash = self.shrine(s, objective).or(self.wash);
        }
        // To the shrine first, unless something is there to fight.
        if let Some((at, left)) = self.wash
            && matches!(self.phase, Phase::Advance | Phase::Rest { .. })
            && !s
                .bodies
                .iter()
                .any(|b| b.alive && hostile(b) && exposed_to(b))
        {
            if (me - at).truncate().length() < SHRINE_REACH {
                // It stops, and presses then: the word is quicker than the steps before it,
                // and the zone would still have the body too far off.
                if s.me.mv.velocity.truncate().length() > 10.0 {
                    return (self.fighter.idle(s, None), None);
                }
                self.wash = None;
                self.aside = self.at.checked_sub(1).map(|won| self.objectives[won]);
                return (self.fighter.idle(s, None), Some(Request::Wash));
            }
            self.wash = left.checked_sub(1).map(|left| (at, left));
            return (self.fighter.go(s, at, SHRINE_REACH * 0.75).0, None);
        }

        // A chest that is ready, then the door the raid holds the key of: before the next
        // room, unless something is there to fight or it has still to wash.
        if let Some(errand) = self.errand
            && !s
                .bodies
                .iter()
                .any(|b| b.alive && hostile(b) && exposed_to(b))
        {
            return self.at_fixture(s, errand);
        }

        // A lost try: out of sight, till all of them stand together again and are well.
        let risen = self
            .was
            .replace(me)
            .is_some_and(|was| (was - me).length() > RISEN);
        let fighting = matches!(self.phase, Phase::Watch | Phase::Command { .. });
        if risen || fighting && !squad.is_empty() && squad_bodies.is_empty() {
            self.lost.get_or_insert(s.tick);
        }
        if let Some(since) = self.lost {
            let well = |b: &&Body| {
                (b.pos - me).length() < TOGETHER && b.health_for(party).is_none_or(|h| h >= 950)
            };
            let together = squad_bodies.len() == squad.len() && squad_bodies.iter().all(well);
            let own = s.health_frac() >= 0.95 && s.me.focus >= s.sheet.derived.focus * 0.95;
            if together && own || tick_delta(s.tick, since) >= s.ticks(REST_MAX_MS) as i32 {
                self.lost = None;
                self.target = None;
                self.phase = Phase::Advance;
            } else if seen.iter().any(|b| exposed_to(b)) {
                return (self.fighter.go(s, home, 48.0).0, None);
            } else {
                return (self.fighter.sit(s), None);
            }
        }

        // Without orders its squad waits for it, so one that does not go in to strike walks
        // up until they notice it; and a slow one then looks on for a while.
        if self.silent && matches!(self.phase, Phase::Advance | Phase::Watch) {
            let here = self.met.is_some_and(|(at, _)| at == self.at);
            if !here && seen.iter().any(|b| s.sees(b) && s.dist(b) < sight_of(b)) {
                self.met = Some((self.at, s.tick));
            }
            let walks_in = self.late_ms > 0
                || self.manner == Manner::Mends
                || self.manner == Manner::Leads && !self.fights && !self.stands;
            match (self.met, seen.first()) {
                (Some((at, since)), first)
                    if at == self.at
                        && tick_delta(s.tick, since) < s.ticks(self.late_ms) as i32 =>
                {
                    return (self.fighter.idle(s, first.map(|b| b.centre())), None);
                }
                (_, Some(first)) if !here && walks_in => {
                    return (self.fighter.go(s, first.pos, 64.0).0, None);
                }
                _ => {}
            }
        }

        match self.phase {
            Phase::Done => (self.fighter.idle(s, None), None),
            Phase::Rest { since } => {
                let rested = tick_delta(s.tick, since);
                let wounded = s.health_frac() < 0.95
                    || s.me.focus < s.sheet.derived.focus * 0.95
                    || squad_bodies
                        .iter()
                        .any(|b| b.health_for(party).is_some_and(|h| h < 950));
                let threat = s
                    .bodies
                    .iter()
                    .any(|b| b.alive && hostile(b) && exposed_to(b));
                let ahead = (me - objective).length() - MATE_GOES;
                let mate_goes = s.bodies.iter().any(|b| {
                    b.alive
                        && ally(b)
                        && b.commander == 0
                        && b.creature.is_none()
                        && b.anim != anim::SIT
                        && (b.pos - objective).length() < ahead
                });
                if threat
                    || mate_goes
                    || rested >= s.ticks(REST_MAX_MS) as i32
                    || (rested >= s.ticks(REST_MIN_MS) as i32 && !wounded)
                {
                    self.phase = Phase::Advance;
                    return (self.fighter.idle(s, None), None);
                }
                if let Some(post) = self.aside {
                    let (input, there) = self.fighter.go(s, post, 100.0);
                    if !there {
                        return (input, None);
                    }
                    self.aside = None;
                }
                (self.fighter.sit(s), None)
            }
            Phase::Advance => {
                // A tank goes in first, so that the foe turns on it, and orders its squad
                // in once it holds (the order is due `REORDER_MS` from now). So does a leader
                // who fights, but for a boss: sent in at first sight, a squad (and two of them
                // all the more) can win a small room before its leader is there, and then it
                // is not the leader's.
                let boss = |b: &Body| {
                    let def = b.creature.and_then(|c| s.pack.creatures.get(c as usize));
                    def.is_some_and(|d| d.boss)
                };
                let first_in = |b: &&Body| match self.manner {
                    Manner::Tanks => true,
                    Manner::Leads => self.fights && !self.silent && !boss(b),
                    _ => false,
                };
                if let Some(first) = focus.or(seen.first().copied()).filter(first_in) {
                    self.phase = Phase::Watch;
                    self.target = Some(first.id);
                    self.last_order = s.tick;
                    if self.manner == Manner::Leads {
                        return (self.fighter.idle(s, Some(first.centre())), None);
                    }
                    return (self.take_part(s, first, squad, &hostile), None);
                }
                if self.silent
                    && let Some(first) = seen.first()
                {
                    self.phase = Phase::Watch;
                    self.target = Some(first.id);
                    return (self.fighter.idle(s, Some(first.centre())), None);
                }
                if let Some(first) = focus.or(seen.first().copied()) {
                    self.phase = Phase::Command {
                        since: s.tick,
                        target: first.id,
                        other: seen.iter().find(|b| b.id != first.id).map(|b| b.id),
                        sent: 0,
                    };
                    return (self.stance(s), None);
                }
                (self.fighter.go(s, objective, 300.0).0, None)
            }
            Phase::Command {
                since,
                target,
                other,
                sent,
            } => {
                // Dead is a body seen dead; one not shown at all may well be alive.
                let dead = s.body(target).is_some_and(|b| !b.alive);
                // The stance begins when the blow under way is over; an order out of the
                // stance is refused.
                let since = match s.me.script {
                    Some(_) if sent == 0 => s.tick,
                    _ => since,
                };
                self.phase = Phase::Command {
                    since,
                    target,
                    other,
                    sent,
                };
                let held = tick_delta(s.tick, since);
                if dead || held >= s.ticks(STANCE_MS) as i32 {
                    self.phase = if dead { Phase::Advance } else { Phase::Watch };
                    self.target = (!dead).then_some(target);
                    return (self.fighter.idle(s, None), None);
                }
                // Two creatures and a tank: the tank keeps the second one busy while the
                // rest kill the first; otherwise everybody on the one.
                let split = other.filter(|_| tanks != 0 && tanks != 0b1_1111);
                let due = [ORDER_AT_MS, ORDER_AT_MS + SECOND_ORDER_MS];
                let mut request = None;
                if !squad.is_empty()
                    && (sent as usize) < 1 + split.is_some() as usize
                    && held >= s.ticks(due[sent as usize]) as i32
                    && s.me.commanding(s.tick)
                {
                    request = Some(match (sent, split) {
                        (0, Some(_)) => Request::Order {
                            slots: 0b1_1111 & !tanks,
                            order: Order::Attack(target),
                        },
                        (0, None) => Request::Order {
                            slots: 0b1_1111,
                            order: Order::Attack(target),
                        },
                        (_, second) => Request::Order {
                            slots: tanks,
                            order: Order::Attack(second.unwrap_or(target)),
                        },
                    });
                    self.phase = Phase::Command {
                        since,
                        target,
                        other,
                        sent: sent + 1,
                    };
                    self.orders += 1;
                    self.last_order = s.tick;
                }
                (self.stance(s), request)
            }
            Phase::Watch => {
                let Some(id) = self.target else {
                    self.phase = Phase::Advance;
                    return (self.fighter.idle(s, None), None);
                };
                // The target is gone when it is seen dead, or, while it is out of the
                // leader's view, when no companion's order names it any more.
                let known = s.body(id);
                let gone = match known {
                    Some(b) => !b.alive,
                    None => !squad.iter().any(|m| m.attacking == Some(id)),
                };
                if gone {
                    // The next one, if any is in sight.
                    self.target = None;
                    self.phase = Phase::Advance;
                    return (self.fighter.idle(s, None), None);
                }
                let since_order = tick_delta(s.tick, self.last_order);
                self.hurt =
                    !self.stays && s.health_frac() <= if self.hurt { WELL } else { HURT_SELF };
                let Some(t) = known else {
                    // Fought where the leader is not shown it: the squad's eyes are a stance
                    // away when somebody needs an order.
                    if unordered
                        && !squad_bodies.is_empty()
                        && since_order >= s.ticks(REORDER_MS) as i32
                    {
                        self.phase = Phase::Command {
                            since: s.tick,
                            target: id,
                            other: None,
                            sent: 0,
                        };
                        return (self.stance(s), None);
                    }
                    // One who fights goes back to it: it fell, say, and rose at the entry.
                    if self.fights && !self.hurt {
                        return (self.fighter.go(s, objective, 300.0).0, None);
                    } else if self.fights {
                        return (self.fighter.sit(s), None);
                    }
                    return (self.fighter.idle(s, None), None);
                };
                // Companions without an order (new, risen again, or their target fell): order
                // them again, not more often than every few seconds.
                // A second creature came into view after the orders went out: the tanks are
                // sent to it.
                let split_due = !self.silent
                    && tanks != 0
                    && tanks != 0b1_1111
                    && seen.iter().any(|b| b.id != t.id)
                    && squad.iter().any(|m| {
                        m.role == Role::Tank
                            && m.attacking == Some(t.id)
                            && squad_bodies.iter().any(|b| b.id == m.id)
                    })
                    && since_order >= s.ticks(RESPLIT_MS) as i32;
                if (split_due || (unordered && since_order >= s.ticks(REORDER_MS) as i32))
                    && !squad_bodies.is_empty()
                {
                    self.phase = Phase::Command {
                        since: s.tick,
                        target: t.id,
                        other: seen.iter().find(|b| b.id != t.id).map(|b| b.id),
                        sent: 0,
                    };
                    return (self.stance(s), None);
                }
                if self.manner != Manner::Leads {
                    return (self.take_part(s, t, squad, &hostile), None);
                }
                if self.fights && !self.hurt {
                    // A kit whose Attack is a shot (a wand, a bow, a crossbow, a musket)
                    // fights from `RANGE`; one that swings
                    // closes in, whatever it can also throw (a dagger's knife).
                    let shoots = matches!(self.fighter.plan.primary, Some((_, Use::Shot { .. })));
                    let range = if shoots { RANGE } else { 0.0 };
                    if let Some(ally) = self.patient(s, &squad_bodies) {
                        return (self.fighter.mend(s, &ally, &hostile), None);
                    }
                    let mut input = self.fighter.fight(
                        s,
                        &Engage {
                            lane: None,
                            target: t,
                            tether: None,
                            within: &[],
                            flank: true,
                            range,
                            artillery: None,
                            ally: &ally,
                            hostile: &hostile,
                        },
                    );
                    // `USE` is a press: two ticks down, then up (as `Manner::Sips`).
                    if self.stays
                        && s.health_frac() < DRINK
                        && s.tick % s.ticks(DRINK_MS).max(1) < 2
                    {
                        input.buttons |= buttons::USE;
                        input.use_slot = 1;
                    }
                    return (input, None);
                }
                if self.stands {
                    return (self.fighter.go(s, t.pos, 70.0).0, None);
                }
                // The leader's place is out of every creature's sight.
                let exposed = seen.iter().any(|b| exposed_to(b));
                if exposed {
                    (self.fighter.go(s, home, 48.0).0, None)
                } else if self.fights {
                    (self.fighter.sit(s), None)
                } else {
                    (self.fighter.idle(s, Some(t.centre())), None)
                }
            }
        }
    }

    /// A frame of a manner that takes part without attacking (`Manner`).
    fn take_part(
        &mut self,
        s: &Senses<'_>,
        t: &Body,
        squad: &[Mate],
        hostile: &dyn Fn(&Body) -> bool,
    ) -> Input {
        // The body skill, when it is no blow of its own: the first active.
        let skill = s
            .sheet
            .kit
            .actives
            .first()
            .copied()
            .flatten()
            .filter(|&slot| {
                !matches!(
                    self.fighter.plan.actives[0],
                    Some((_, Use::Swing { .. } | Use::Shot { mends: false, .. }))
                ) && s.ready(slot)
            });
        match self.manner {
            Manner::Tanks => {
                let near = s.dist(t) < 110.0;
                let (mut input, _) = self.fighter.go(s, t.pos, 64.0);
                if near {
                    input = self.fighter.idle(s, Some(t.centre()));
                }
                input.buttons &= !(buttons::PRIMARY | buttons::SECONDARY);
                input.ability = 0;
                if s.dist(t) < 220.0 && skill.is_some() && s.me.script.is_none() {
                    // The roar: the guard comes down for the moment it takes.
                    input.ability = 1;
                } else if s.dist(t) < 260.0 {
                    input.buttons |= self.fighter.guarding(s);
                }
                input
            }
            Manner::Mends => {
                // Whoever of the squad is hurt most; nobody hurt: stay by the first.
                let ally = s
                    .bodies
                    .iter()
                    .filter(|b| b.alive && squad.iter().any(|m| m.id == b.id))
                    .min_by_key(|b| b.health_for(s.party).unwrap_or(1000));
                let Some(ally) = ally else {
                    return self.fighter.idle(s, Some(t.centre()));
                };
                // Somebody who only mends mends a scratch too; its cleansing when one of
                // the squad beside it carries something a cleanse takes off.
                self.fighter.mends_below = 1000;
                let ailing = |b: &Body| {
                    [
                        Status::Venom,
                        Status::Bleed,
                        Status::Burn,
                        Status::Slow,
                        Status::Chill,
                    ]
                    .iter()
                    .any(|&st| b.has(st))
                };
                let patient = s.bodies.iter().find(|b| {
                    b.alive && squad.iter().any(|m| m.id == b.id) && ailing(b) && s.dist(b) < 140.0
                });
                if let Some(patient) = patient
                    && skill.is_some()
                    && s.me.script.is_none()
                {
                    let mut input = self.fighter.idle(s, Some(patient.centre()));
                    input.ability = 1;
                    return input;
                }
                let mut input = self.fighter.mend(s, ally, hostile);
                input.buttons &= !buttons::PRIMARY;
                input
            }
            Manner::Once => {
                let near = s.dist(t) < 110.0;
                let (mut input, _) = self.fighter.go(s, t.pos, 64.0);
                if near {
                    input = self.fighter.idle(s, Some(t.centre()));
                    if self.pressed != Some(self.at) {
                        self.pressed = Some(self.at);
                        input.buttons |= buttons::GUARD;
                    }
                }
                input
            }
            Manner::Sips => {
                let (mut input, _) = self.fighter.go(s, t.pos, 70.0);
                // `USE` is a press: two ticks down, then up, every 600 ms.
                if s.health_frac() < 0.95 && s.tick % s.ticks(600).max(1) < 2 {
                    input.buttons |= buttons::USE;
                    input.use_slot = 1;
                }
                input
            }
            Manner::Leads => self.fighter.idle(s, Some(t.centre())),
        }
    }

    /// The companion to mend now, for a kit whose second move or spell mends another: the
    /// one it is casting at, else the worst hurt it has a mend ready for.
    fn patient(&self, s: &Senses<'_>, squad: &[&Body]) -> Option<Body> {
        let Some((slot, Use::Shot { mends: true, .. })) = self.fighter.plan.secondary else {
            return None;
        };
        let casting = s.me.script.as_ref().is_some_and(|r| r.ability == slot);
        if s.me.script.is_some() && !casting || !casting && !s.ready(slot) {
            return None;
        }
        let hurt = |b: &Body| b.health_for(s.party).unwrap_or(1000);
        squad
            .iter()
            .filter(|b| casting || (hurt(b) < HURT && !b.has(gm_core::vocab::Status::Regen)))
            .filter(|b| s.dist(b) < 700.0 && s.sees(b))
            .min_by_key(|b| hurt(b))
            .map(|b| **b)
    }

    /// A frame in the command stance: the button held, nothing else.
    fn stance(&mut self, s: &Senses<'_>) -> Input {
        let mut input = self.fighter.idle(s, None);
        input.buttons = buttons::COMMAND;
        input.forward = 0.0;
        input.side = 0.0;
        input.ability = 0;
        input
    }
}
