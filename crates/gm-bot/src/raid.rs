//! The raid leader (COMPANIONS.md 14): the bot as a lone player with a squad. It walks the
//! creature posts of the map with `gm_ai::Raider` and commands from the stance. What it knows
//! of the world is what a client knows: its snapshots, the zone's control messages, the map
//! and the content.

use std::collections::HashMap;

use glam::Vec3;
use gm_ai::{AreaSight, Body, Manner, Mate, NavGrid, Raider, Request, Role, Senses, objectives};
use gm_bsp::Bsp;
use gm_core::build::ContentPack;
use gm_core::collide::Aabb;
use gm_core::fixture::{FixtureKind, FixtureWorld, Fixtures};
use gm_core::sim::Input;
use gm_core::vocab::{ArchetypeFrame, AreaEffect, EntityId, Verb};
use gm_net::client::{ClientState, RenderEntity};
use gm_net::control::{self, BodyKind, FromClient, Journey, SquadEntry};
use gm_net::snapshot::SpawnInfo;

/// What the journey's order says of a bot on its map (START.md 5, "In order"), by the
/// same rule the zone and a player's client have it by.
#[derive(Clone, Debug, Default)]
pub struct Order {
    /// The boxes of the rooms shut to it, walls to its own body, and each one's place.
    pub wards: Vec<(Aabb, String)>,
    /// The encounters of those rooms.
    shut: Vec<String>,
    /// The encounter it has to pass next, when that is fought here.
    needs: Option<String>,
}

/// A fixture's state as the zone said it.
pub(crate) fn now(wire: &control::FixtureNow) -> gm_core::fixture::Now {
    gm_core::fixture::Now {
        state: wire.state,
        since: wire.since,
        over: wire.over,
        ease: wire.ease,
    }
}

impl Order {
    pub fn needs(&self) -> Option<&str> {
        self.needs.as_deref()
    }

    pub fn of(world: &Bsp, map: &str, pack: &ContentPack, journey: &Journey) -> Order {
        // A map with doors shuts no room to one body (START.md 5, "Doors"): its doors are
        // everybody's, nothing comes back, and a missed stage is made up in another raid.
        if !world.fixtures().is_empty() {
            return Order::default();
        }
        let rooms = world.rooms(pack, map);
        let shut = gm_bsp::shut_rooms(&rooms, pack, &journey.passed, journey.bound);
        let shut: Vec<&gm_bsp::Room> = shut.iter().map(|(i, _)| &rooms[*i]).collect();
        let boxes = |r: &&gm_bsp::Room| -> Vec<(Aabb, String)> {
            r.boxes.iter().map(|b| (*b, r.place.clone())).collect()
        };
        Order {
            wards: shut.iter().flat_map(boxes).collect(),
            shut: shut.iter().map(|r| r.encounter.clone()).collect(),
            needs: gm_bsp::needed_room(&rooms, pack, &journey.passed)
                .filter(|_| !journey.bound)
                .map(|i| rooms[i].encounter.clone()),
        }
    }
}

/// How long a bot waits for creatures that were on their way back to be fought, in ticks
/// of the combat rate: ten seconds.
const STAY_TICKS: u32 = 640;

struct Stays {
    encounter: String,
    /// They are not fought by this tick: nobody came.
    until: Option<u32>,
}

pub struct Raid {
    /// What is shut to it, and what comes first.
    pub order: Order,
    /// An encounter it stays for, though it may be past it: its creatures are coming back
    /// for it or for one of its party (`called`), until they have fallen again.
    stays: Option<Stays>,
    nav: NavGrid,
    raider: Option<Raider>,
    posts: Vec<(String, Vec3)>,
    shrines: Vec<Vec3>,
    /// Who drives each body, as the zone announced it.
    pub kinds: HashMap<EntityId, BodyKind>,
    /// The own squad, as the zone last told it.
    pub squad: Vec<SquadEntry>,
    bodies: Vec<Body>,
    areas: Vec<AreaSight>,
    seed: u64,
    /// A raid on one encounter alone (`Raid::of`): the creatures its posts name. Any
    /// other creature of the map (a town's dummies, its people) is nobody to fight.
    only: Option<Vec<String>>,
    /// Fight beside the squad instead of leading from the back. A raid's leader does
    /// (START.md 5: a step is not cleared for somebody who does nothing: a leader that
    /// never acts passes none, and the gates measure a party whose leader takes part).
    pub fights: bool,
    /// How one that does not fight takes its place in a fight: it stands in it (`stands`),
    /// or does one thing there (`gm_ai::Manner`).
    pub stands: bool,
    pub manner: Manner,
    /// It gives its squad no orders, as a player (who has no key for any): the squad lets
    /// it open every fight of a stage it has not passed (COMPANIONS.md 9.2).
    pub silent: bool,
}

pub(crate) fn frame_of(index: u8) -> ArchetypeFrame {
    match index {
        0 => ArchetypeFrame::Colossus,
        1 => ArchetypeFrame::Striker,
        2 => ArchetypeFrame::Caster,
        _ => ArchetypeFrame::Infiltrator,
    }
}

/// The nav grid flooded from the map's spawns and creature posts, as the zone does: over the
/// map and what is solid of its fixtures whatever their state (a chest, the posts of a wide
/// door; `kinds`: the pack's). A door is not in it: a way through a shut one ends at its
/// wall, and none is planned round it.
pub fn flood(world: &Bsp, kinds: &[FixtureKind]) -> NavGrid {
    let seeds: Vec<Vec3> = world
        .entities
        .iter()
        .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
        .filter_map(|e| e.origin())
        .chain(world.creature_posts().into_iter().map(|p| p.origin))
        .collect();
    let placed = gm_bsp::fixtures::placed(&world.fixtures(), kinds);
    let open = Fixtures::new(placed, kinds).solids_ways();
    let ways = FixtureWorld {
        base: world,
        solids: &open,
    };
    NavGrid::build(&ways, &seeds)
}

impl Raid {
    pub fn new(world: &Bsp, kinds: &[FixtureKind], seed: u64) -> Raid {
        Raid::of(world, kinds, seed, None)
    }

    /// The posts of one encounter alone (`only`: its name before any `#`, as a trial names
    /// it), or all, and the creatures on them where it is one alone.
    fn posts_of(world: &Bsp, only: Option<&str>) -> (Vec<(String, Vec3)>, Option<Vec<String>>) {
        let of_it: Vec<_> = world
            .creature_posts()
            .into_iter()
            .filter(|p| only.is_none_or(|name| gm_ai::encounter_base(&p.encounter) == name))
            .collect();
        let only = only.map(|_| of_it.iter().map(|p| p.creature.clone()).collect());
        (
            of_it.into_iter().map(|p| (p.encounter, p.origin)).collect(),
            only,
        )
    }

    /// From here on it is on one encounter alone.
    pub(crate) fn turn_to(&mut self, world: &Bsp, encounter: &str) {
        (self.posts, self.only) = Raid::posts_of(world, Some(encounter));
        self.raider = None;
    }

    pub(crate) fn nav(&self) -> &NavGrid {
        &self.nav
    }

    /// A raid on the posts of one encounter alone: the Yard's masters, say, among a town's
    /// dummies and people.
    pub fn of(world: &Bsp, kinds: &[FixtureKind], seed: u64, only: Option<&str>) -> Raid {
        let (posts, only) = Raid::posts_of(world, only);
        Raid {
            order: Order::default(),
            stays: None,
            nav: flood(world, kinds),
            raider: None,
            posts,
            shrines: world.points("gm_shrine"),
            kinds: HashMap::new(),
            squad: Vec::new(),
            bodies: Vec::new(),
            areas: Vec::new(),
            seed,
            only,
            fights: true,
            stands: false,
            manner: Manner::Leads,
            silent: false,
        }
    }

    /// Every encounter of the map is cleared, and none of them is still to be passed.
    pub fn done(&self) -> bool {
        self.raider
            .as_ref()
            .is_some_and(|r| r.done() && self.first(r).is_none())
    }

    /// The objective an encounter is: the middle of its posts.
    fn objective_of(&self, raider: &Raider, encounter: &str) -> Option<usize> {
        let of_it = |(name, _): &&(String, Vec3)| gm_ai::encounter_base(name) == encounter;
        let posts = self.posts.iter().filter(of_it);
        let (sum, n) = posts.fold((Vec3::ZERO, 0), |(s, n), (_, at)| (s + *at, n + 1));
        let at = sum / n.max(1) as f32;
        let near = |o: &Vec3| (*o - at).length() < 1.0;
        raider.objectives().iter().position(near).filter(|_| n > 0)
    }

    /// The objective that comes before the one the raider is on, if one does: a room it
    /// stays for; else, with its own behind a shut room or everything cleared, the stage it
    /// has not passed (its squad or a partner cleared that one without it).
    fn first(&self, raider: &Raider) -> Option<usize> {
        if let Some(stays) = &self.stays {
            return self.objective_of(raider, &stays.encounter);
        }
        let mut shut = self.order.shut.iter();
        let behind = shut.any(|e| self.objective_of(raider, e) == Some(raider.objective()));
        let needs = self
            .order
            .needs
            .as_deref()
            .filter(|_| behind || raider.done());
        needs.and_then(|e| self.objective_of(raider, e))
    }

    /// The zone's word that a room's creatures are on their way back for this bot or one of
    /// its party (`Some`: the encounter), or no longer on their way.
    pub fn called(&mut self, encounter: Option<String>, tick: u32) {
        match (encounter, &mut self.stays) {
            (Some(encounter), _) => {
                self.stays = Some(Stays {
                    encounter,
                    until: None,
                });
            }
            // They stand there now, or nobody comes: a little while tells which.
            (None, Some(stays)) => stays.until = Some(tick.wrapping_add(STAY_TICKS)),
            (None, None) => {}
        }
    }

    /// News of an encounter: the one it stays for is fought, or has fallen again.
    pub fn news(&mut self, name: &str, state: control::EncounterState) {
        if let Some(stays) = self.stays.as_mut().filter(|s| s.encounter == name) {
            match state {
                control::EncounterState::Engaged => stays.until = None,
                control::EncounterState::Reset => {}
                control::EncounterState::Cleared { .. } => self.stays = None,
            }
        }
    }

    /// Encounters cleared so far, by the raider's own count.
    pub fn objective(&self) -> usize {
        self.raider.as_ref().map_or(0, |r| r.objective())
    }

    /// One frame: the input, and an order for the zone when the leader gives one.
    pub fn think(
        &mut self,
        client: &ClientState,
        others: &[RenderEntity],
        world: &Bsp,
        pack: &ContentPack,
        team: u8,
    ) -> (Input, Option<FromClient>) {
        let me = client.my_id;
        if !client.own_alive || client.newest_tick == 0 {
            // The dead wait (COMPANIONS.md 9); and before the first snapshot the body is
            // nowhere yet: the raid starts from where the zone put it.
            return (
                Input {
                    yaw: client.mover.yaw,
                    pitch: client.mover.pitch,
                    ..Input::default()
                },
                None,
            );
        }
        // A post behind a shut room waits for the one that opens it, and one the bot is past
        // is taken again for itself or a partner (START.md 5, "In order").
        let over = |s: &Stays| {
            s.until
                .is_some_and(|t| gm_core::sim::tick_delta(client.tick, t) >= 0)
        };
        if self.stays.as_ref().is_some_and(over) {
            self.stays = None;
        }
        if let Some(first) = self.raider.as_ref().and_then(|r| self.first(r))
            && let Some(raider) = self.raider.as_mut()
        {
            raider.turn_to(first);
        }
        self.bodies.clear();
        self.areas.clear();
        for e in others {
            match e.spawn {
                SpawnInfo::Player { frame, team, .. } => {
                    let kind = self.kinds.get(&e.id).copied().unwrap_or_default();
                    let (party, creature, max_health) = match kind {
                        BodyKind::Human => (e.id, None, None),
                        BodyKind::Companion { owner } => (
                            owner,
                            None,
                            self.squad
                                .iter()
                                .find(|m| m.id == e.id)
                                .map(|m| m.max_health),
                        ),
                        // A creature this raid is not for is a body in the way.
                        BodyKind::Creature { def }
                            if self.only.as_ref().is_some_and(|keys| {
                                pack.creatures
                                    .get(def as usize)
                                    .is_none_or(|c| !keys.contains(&c.key))
                            }) =>
                        {
                            (0, None, None)
                        }
                        BodyKind::Creature { def } => (
                            0,
                            Some(def),
                            pack.creatures.get(def as usize).map(|c| c.health),
                        ),
                    };
                    self.bodies.push(Body {
                        id: e.id,
                        pos: e.pos,
                        vel: e.vel,
                        yaw: e.yaw,
                        frame: frame_of(frame),
                        team,
                        party,
                        commander: match kind {
                            BodyKind::Companion { owner } => owner,
                            _ => 0,
                        },
                        alive: e.alive(),
                        anim: e.anim,
                        crouched: e.flags & gm_net::snapshot::flags::CROUCHED != 0,
                        status: e.status,
                        // Per mille of its maximum, where the zone sends health at all.
                        health: e.health.zip(max_health).map(|(h, max)| {
                            (h as u32 * 1000 / (max as u32).max(1)).min(1000) as u16
                        }),
                        creature,
                        // A stealthed body the zone still sends is one within its radius.
                        stealth: f32::INFINITY,
                    });
                }
                SpawnInfo::Area {
                    owner,
                    def,
                    radius,
                    harmful,
                    ..
                } => {
                    // The own kit says whether an own shockwave spares its caster, and an
                    // own patch the caster's side.
                    let mine = client.sheet.kit.abilities.get(def as usize);
                    let says = |what: fn(&AreaEffect) -> bool| {
                        owner == me
                            && mine.is_some_and(|ab| {
                                ab.steps
                                    .iter()
                                    .any(|st| matches!(&st.verb, Verb::AreaEffect(a) if what(a)))
                            })
                    };
                    let spares_owner = says(|a| a.exclude_actor);
                    let spares_side = says(AreaEffect::spares_its_side);
                    self.areas.push(AreaSight {
                        id: e.id,
                        pos: e.pos,
                        radius: radius as f32,
                        owner,
                        harmful,
                        spares_owner,
                        spares_side,
                    });
                }
                SpawnInfo::Projectile { .. } => {}
            }
        }
        // Its mind walks against what its body walks against: the map and what is solid of
        // its doors and chests now, as the zone told it (a straight line of the bare map
        // runs through a chest, and through the post of a wide door).
        let shut = client.fixtures().solids_at(client.zone_tick());
        let walled = FixtureWorld {
            base: world,
            solids: &shut,
        };
        let senses = Senses {
            tick: client.tick.wrapping_add(1),
            hz: client.rate.hz(),
            id: me,
            me: &client.mover,
            sheet: &client.sheet,
            health: client.own_health,
            team,
            party: me,
            bodies: &self.bodies,
            areas: &self.areas,
            world: &walled,
            nav: &self.nav,
            pack,
        };
        let (fights, silent) = (self.fights, self.silent);
        let (stands, manner) = (self.stands, self.manner);
        let raider = self.raider.get_or_insert_with(|| {
            let mut r = Raider::new(
                self.seed,
                &client.sheet,
                client.mover.yaw,
                objectives(&self.nav, client.mover.mv.origin, &self.posts),
            );
            (r.fights, r.silent) = (fights, silent);
            (r.stands, r.manner) = (stands, manner);
            r.shrines.clone_from(&self.shrines);
            r
        });
        let mates: Vec<Mate> = self
            .squad
            .iter()
            .enumerate()
            .map(|(slot, m)| Mate {
                id: m.id,
                slot: slot as u8,
                role: Role::from_index(m.role),
                attacking: match m.order {
                    control::Order::Attack(id) => Some(id),
                    _ => None,
                },
            })
            .collect();
        // A room's chest when it is ready, then the door the raid holds the key of.
        raider.errand = gm_ai::raider::errand(client.fixtures(), client.zone_tick());
        let (input, request) = raider.think(&senses, &mates);
        if client.tick.is_multiple_of(client.rate.hz()) {
            tracing::debug!(
                at = ?client.mover.mv.origin.round(),
                health = client.own_health,
                bodies = self.bodies.len(),
                creatures = self
                    .bodies
                    .iter()
                    .filter(|b| b.alive && b.creature.is_some())
                    .count(),
                squad = self.squad.len(),
                "raid: {}",
                raider.describe()
            );
        }
        let control = request.map(|request| match request {
            Request::Order { slots, order } => FromClient::Order {
                slots,
                order: match order {
                    gm_ai::Order::Follow => control::Order::Follow,
                    gm_ai::Order::Hold => control::Order::Hold,
                    gm_ai::Order::MoveTo(p) => control::Order::MoveTo(p.into()),
                    gm_ai::Order::Attack(id) => control::Order::Attack(id),
                },
            },
            Request::Wash => FromClient::Shrine,
            Request::Use(fixture) => FromClient::Use {
                fixture: fixture as u8,
            },
        });
        (input, control)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::build::Sheet;
    use gm_core::sim::test_content;
    use gm_core::tick::TickRate;
    use gm_net::control::EncounterState;

    /// A raid on a corridor of four posts, its raider on the objective `at`.
    fn raid(at: usize) -> Raid {
        let names = ["gate", "hall", "antechamber", "warden"];
        let posts: Vec<(String, Vec3)> = names
            .iter()
            .enumerate()
            .map(|(i, name)| (name.to_string(), Vec3::X * (i as f32 * 500.0)))
            .collect();
        let pack = test_content::pack(TickRate::COMBAT);
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
        let objectives = posts.iter().map(|p| p.1).collect();
        let mut raider = Raider::new(1, &sheet, 0.0, objectives);
        raider.turn_to(at);
        Raid {
            order: Order::default(),
            stays: None,
            nav: NavGrid::default(),
            raider: Some(raider),
            posts,
            kinds: HashMap::new(),
            squad: Vec::new(),
            bodies: Vec::new(),
            areas: Vec::new(),
            seed: 1,
            only: None,
            fights: true,
            stands: false,
            manner: Manner::Leads,
            silent: false,
            shrines: Vec::new(),
        }
    }

    fn first(raid: &Raid) -> Option<usize> {
        raid.first(raid.raider.as_ref().unwrap())
    }

    /// START.md 5, "In order", as a player has to do it: a room that is shut sends the bot
    /// back to the stage that opens it (the people gate of 2026-12-24: one of two partners
    /// missed the Hall and ran on to the Warden), and one that comes back for a partner
    /// keeps it there until it has fallen again.
    #[test]
    fn a_bot_goes_back_for_a_stage_it_missed_and_stays_for_a_partner() {
        let shut = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
        // Before the antechamber with the Hall not passed: back to the Hall.
        let mut r = raid(2);
        assert_eq!(first(&r), None, "nothing is shut to it");
        r.order.shut = shut(&["antechamber", "warden"]);
        r.order.needs = Some("hall".into());
        assert_eq!(first(&r), Some(1));
        // At the Hall itself nothing comes first.
        assert_eq!(first(&raid(1)), None);
        // The Yard is on no post of this map: nowhere to go back to.
        r.order.needs = None;
        assert_eq!(first(&r), None);

        // Past the Hall, which comes back for a partner: it stays till it has fallen.
        let mut r = raid(2);
        r.called(Some("hall".into()), 100);
        assert_eq!(first(&r), Some(1));
        r.called(None, 400);
        r.news("hall", EncounterState::Engaged);
        assert_eq!(first(&r), Some(1));
        r.news("gate", EncounterState::Cleared { secs: 9 });
        assert_eq!(first(&r), Some(1), "another room's news");
        r.news("hall", EncounterState::Cleared { secs: 9 });
        assert_eq!(first(&r), None);
    }
}
