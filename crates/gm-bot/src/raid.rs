//! The raid leader (COMPANIONS.md 14): the bot as a lone player with a squad. It walks the
//! creature posts of the map with `gm_ai::Raider` and commands from the stance. What it knows
//! of the world is what a client knows: its snapshots, the zone's control messages, the map
//! and the content.

use std::collections::HashMap;

use glam::Vec3;
use gm_ai::{AreaSight, Body, Mate, NavGrid, Raider, Request, Role, Senses, objectives};
use gm_bsp::Bsp;
use gm_core::build::ContentPack;
use gm_core::sim::Input;
use gm_core::vocab::{ArchetypeFrame, EntityId, Verb};
use gm_net::client::{ClientState, RenderEntity};
use gm_net::control::{BodyKind, FromClient, Order, SquadEntry};
use gm_net::snapshot::SpawnInfo;

pub struct Raid {
    nav: NavGrid,
    raider: Option<Raider>,
    posts: Vec<(String, Vec3)>,
    shrines: Vec<Vec3>,
    /// Who drives each body, as the zone announced it.
    pub kinds: HashMap<EntityId, BodyKind>,
    /// The people of the zone by name, and the names of its party: whom it goes in with.
    pub people: HashMap<EntityId, String>,
    pub party: Vec<String>,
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

/// The nav grid flooded from the map's spawns and creature posts, as the zone does.
pub fn flood(world: &Bsp) -> NavGrid {
    let seeds: Vec<Vec3> = world
        .entities
        .iter()
        .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
        .filter_map(|e| e.origin())
        .chain(world.creature_posts().into_iter().map(|p| p.origin))
        .collect();
    NavGrid::build(world, &seeds)
}

impl Raid {
    pub fn new(world: &Bsp, seed: u64) -> Raid {
        Raid::of(world, seed, None)
    }

    /// A raid on the posts of one encounter alone (`only`: its name before any `#`, as a
    /// trial names it): the Yard's masters, say, among a town's dummies and people.
    pub fn of(world: &Bsp, seed: u64, only: Option<&str>) -> Raid {
        let of_it: Vec<_> = world
            .creature_posts()
            .into_iter()
            .filter(|p| only.is_none_or(|name| gm_ai::encounter_base(&p.encounter) == name))
            .collect();
        let only = only.map(|_| of_it.iter().map(|p| p.creature.clone()).collect());
        let posts: Vec<(String, Vec3)> =
            of_it.into_iter().map(|p| (p.encounter, p.origin)).collect();
        Raid {
            nav: flood(world),
            raider: None,
            posts,
            shrines: world.points("gm_shrine"),
            kinds: HashMap::new(),
            people: HashMap::new(),
            party: Vec::new(),
            squad: Vec::new(),
            bodies: Vec::new(),
            areas: Vec::new(),
            seed,
            only,
            fights: true,
            silent: false,
        }
    }

    /// Every encounter of the map is cleared.
    pub fn done(&self) -> bool {
        self.raider.as_ref().is_some_and(|r| r.done())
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
                } => {
                    // The own kit says whether an own shockwave spares its caster.
                    let spares_owner = owner == me
                        && client
                            .sheet
                            .kit
                            .abilities
                            .get(def as usize)
                            .is_some_and(|ab| {
                                ab.steps.iter().any(
                                    |st| matches!(&st.verb, Verb::AreaEffect(a) if a.exclude_actor),
                                )
                            });
                    self.areas.push(AreaSight {
                        id: e.id,
                        pos: e.pos,
                        radius: radius as f32,
                        owner,
                        harmful,
                        spares_owner,
                    });
                }
                SpawnInfo::Projectile { .. } => {}
            }
        }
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
            world,
            nav: &self.nav,
            pack,
        };
        let (fights, silent) = (self.fights, self.silent);
        let raider = self.raider.get_or_insert_with(|| {
            let mut r = Raider::new(
                self.seed,
                &client.sheet,
                client.mover.yaw,
                objectives(&self.nav, client.mover.mv.origin, &self.posts),
            );
            (r.fights, r.silent) = (fights, silent);
            r.shrines.clone_from(&self.shrines);
            r
        });
        let with = |(id, name): (&EntityId, &String)| {
            (*id != me && self.party.contains(name)).then_some(*id)
        };
        raider.partners = self.people.iter().filter_map(with).collect();
        let mates: Vec<Mate> = self
            .squad
            .iter()
            .enumerate()
            .map(|(slot, m)| Mate {
                id: m.id,
                slot: slot as u8,
                role: Role::from_index(m.role),
                attacking: match m.order {
                    Order::Attack(id) => Some(id),
                    _ => None,
                },
            })
            .collect();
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
                    gm_ai::Order::Follow => Order::Follow,
                    gm_ai::Order::Hold => Order::Hold,
                    gm_ai::Order::MoveTo(p) => Order::MoveTo(p.into()),
                    gm_ai::Order::Attack(id) => Order::Attack(id),
                },
            },
            Request::Wash => FromClient::Shrine,
        });
        (input, control)
    }
}
