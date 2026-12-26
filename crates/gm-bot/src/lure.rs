//! Somebody who runs from the fight it has begun (START.md 5, "In order"; COMPANIONS.md 9.4):
//! it opens the fight of its own stage, runs on to the edge of the next room, which is shut to
//! it, stands there with everybody after it, and then goes back to the way in and out by the
//! door. On the way it writes down who was seen on the wrong side of a line, for on
//! 2026-12-25 a Warden and a whole squad fought on in a room their player could not enter.
//! It knows what a client knows: its snapshots, the zone's words, the map and the content.

use glam::Vec3;
use gm_ai::Navigator;
use gm_bsp::{Bsp, Travel};
use gm_core::build::ContentPack;
use gm_core::collide::Aabb;
use gm_core::fixture::{FixtureIs, Fixtures, chest};
use gm_core::sim::Input;
use gm_core::tick::Tick;
use gm_core::trace::Hull;
use gm_core::vocab::EntityId;
use gm_net::client::{ClientState, RenderEntity};
use gm_net::control::BodyKind;

use crate::raid::Raid;
use crate::stroll::heading;

/// It turns its back on a fight that has gone on for this long.
const FIGHTS_S: u32 = 2;
/// It stands at the line for this long.
const STANDS_S: u32 = 15;

/// A body this near and before it is in its way, and it turns this far off, in degrees.
const IN_THE_WAY: f32 = 110.0;
const ROUND: f32 = 65.0;

/// What it saw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LureReport {
    /// Seconds it has stood at the edge of the shut room.
    pub stood: f32,
    /// The most a living creature or companion was seen inside a room that is shut to it, in
    /// units (0: nobody was).
    pub over: f32,
    /// The farthest the creature it fights was seen from its own room, and from where it had
    /// stood at first.
    pub out: f32,
    pub came: f32,
    /// Nearest the way out it has been on its way back, in units; and whether it stood at
    /// that door.
    pub nearest: f32,
    pub at_the_door: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Doing {
    /// Its fight, until it is one.
    Fights,
    Runs,
    Stands,
    Leaves,
}

pub struct Lure {
    doing: Doing,
    since: Option<Tick>,
    navigator: Navigator,
    /// Its fight, and the room of it.
    fight: String,
    room: Vec<Aabb>,
    /// A place inside the room that is shut to it, by the map's mark for it; beyond the
    /// shut door, where the map has doors.
    ahead: Vec3,
    /// What it runs up against: the room that is shut to it alone, or the shut door's wall.
    line: Vec<Aabb>,
    door: Travel,
    first_seen: Vec<(EntityId, Vec3)>,
    pub report: LureReport,
}

impl Lure {
    /// `None` where the map gives it no fight to begin, no room that is shut, or no way out.
    pub fn new(
        world: &Bsp,
        map: &str,
        pack: &ContentPack,
        raid: &mut Raid,
        fixtures: &Fixtures,
    ) -> Option<Lure> {
        let (fight, shut, ahead) = match fixtures.is_empty() {
            true => {
                let fight = raid.order.needs()?.to_string();
                let shut = raid.order.wards.first()?.0;
                let within =
                    |at: Vec3| (0..3).all(|i| shut.mins[i] <= at[i] && at[i] <= shut.maxs[i]);
                let goals = world.goals().into_iter().map(|g| g.origin);
                (fight, shut, goals.into_iter().find(|at| within(*at))?)
            }
            // A map with doors (START.md 5, "Doors"): its fight is the first room whose chest
            // is still guarded, and its line the door that chest's key is for.
            false => {
                let guarded = |door: &usize| {
                    let chest = fixtures.opened_by(*door);
                    fixtures.is(*door) == Some(FixtureIs::Door)
                        && chest.is_some_and(|c| fixtures.state(c) == Some(chest::GUARDED))
                };
                let door = (0..fixtures.len()).find(guarded)?;
                let (placed, chest) = (&fixtures.placed()[door], fixtures.opened_by(door)?);
                let [across, up] = pack.fixtures.get(placed.kind)?.opening;
                let half = gm_core::fixture::DOOR_THICK * 0.5;
                let wall = placed.boxed([-half, -across * 0.5, 0.0], [half, across * 0.5, up]);
                let fight = fixtures.placed()[chest].encounter.clone();
                (fight, wall, placed.to_map(Vec3::new(96.0, 0.0, 24.0)))
            }
        };
        let rooms = world.rooms(pack, map);
        let room = rooms.iter().find(|r| r.encounter == fight)?.boxes.clone();
        raid.turn_to(world, &fight);
        Some(Lure {
            doing: Doing::Fights,
            since: None,
            fight,
            navigator: Navigator::default(),
            room,
            ahead,
            line: vec![shut],
            door: world.doors().into_iter().next()?,
            first_seen: Vec::new(),
            report: LureReport::default(),
        })
    }

    /// A fight is on (the zone's word); its own is what it runs from, and not one it passes on
    /// the way.
    pub fn engaged(&mut self, encounter: &str, tick: Tick) {
        if encounter == self.fight {
            self.since.get_or_insert(tick);
        }
    }

    /// The zone it asks for, standing at that zone's door.
    pub fn asks(&self) -> Option<&str> {
        self.report.at_the_door.then_some(self.door.to.as_str())
    }

    /// One tick: what it sees is written down, and where it goes. `None` while the raid's
    /// mind fights for it.
    pub fn think(
        &mut self,
        client: &ClientState,
        others: &[RenderEntity],
        world: &Bsp,
        raid: &Raid,
    ) -> Option<Input> {
        let (tick, hz) = (client.tick, client.rate.hz());
        self.look(others, raid);
        let me = client.mover.mv.origin;
        let own = Aabb::around(me, Hull::Player);
        let held = self.line.iter().any(|wall| own.gap(wall) <= 1.5);
        let gone = |since: Option<Tick>, secs: u32| {
            since.is_some_and(|at| gm_core::sim::tick_delta(tick, at) >= (secs * hz) as i32)
        };
        match self.doing {
            Doing::Fights if gone(self.since, FIGHTS_S) => self.doing = Doing::Runs,
            Doing::Runs if held => (self.doing, self.since) = (Doing::Stands, Some(tick)),
            Doing::Stands if gone(self.since, STANDS_S) => self.doing = Doing::Leaves,
            _ => {}
        }
        if !client.own_alive || !client.synced() {
            return Some(Input::default());
        }
        let goal = match self.doing {
            Doing::Fights => return None,
            Doing::Stands => {
                self.report.stood += 1.0 / hz as f32;
                // (Its back to the line, as somebody who waits for what comes.)
                let back = self.room[0].mins.lerp(self.room[0].maxs, 0.5);
                return Some(Input {
                    yaw: heading(back - me),
                    ..Input::default()
                });
            }
            Doing::Runs => self.ahead,
            Doing::Leaves => self.door.origin,
        };
        let feet = me + Vec3::Z * Hull::Player.mins().z;
        let off = (self.door.origin - feet).truncate().length();
        if self.doing == Doing::Leaves && (self.report.nearest == 0.0 || off < self.report.nearest)
        {
            self.report.nearest = off;
        }
        self.report.at_the_door |= self.doing == Doing::Leaves && off <= self.door.radius;
        if self.report.at_the_door {
            return Some(Input::default());
        }
        // (Against the map and what is solid of its fixtures now: the way back runs past the
        // posts of the Warden's door.)
        let shut = client.fixtures().solids_at(client.zone_tick());
        let walled = gm_core::fixture::FixtureWorld {
            base: world,
            solids: &shut,
        };
        let steer = self
            .navigator
            .steer(raid.nav(), &walled, me, goal, 12.0, tick, hz);
        // Whoever comes after it stands in its way back, in a doorway as like as not: round
        // him, on the side he is not, and on the other when that is a wall.
        let way = (steer.toward - me) * Vec3::new(1.0, 1.0, 0.0);
        let way = way.normalize_or_zero();
        let before = |off: &Vec3| off.length() < IN_THE_WAY && off.dot(way) > 0.5 * off.length();
        let offs = others.iter().filter(|e| e.alive() && e.id != client.my_id);
        let offs = offs.map(|e| (e.pos - me) * Vec3::new(1.0, 1.0, 0.0));
        let nearest = offs
            .filter(before)
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        let round = nearest.map_or(0.0, |off| {
            let left = way.x * off.y - way.y * off.x > 0.0;
            let stuck = self.navigator.sidestep(tick) != 0.0;
            if left != stuck { -ROUND } else { ROUND }
        });
        Some(Input {
            yaw: heading(way) + round,
            forward: 1.0,
            ..Input::default()
        })
    }

    fn look(&mut self, others: &[RenderEntity], raid: &Raid) {
        for e in others.iter().filter(|e| e.alive()) {
            let there = Aabb::around(e.pos, Hull::Player);
            match raid.kinds.get(&e.id) {
                Some(BodyKind::Companion { .. }) => {}
                Some(BodyKind::Creature { .. }) => {
                    let gaps = self.room.iter().map(|b| there.gap(b));
                    let out = gaps.fold(f32::INFINITY, f32::min);
                    let seen = self.first_seen.iter().find(|(id, _)| *id == e.id);
                    // One of its fight is one it first saw in that room. (Another room's own
                    // are at home behind the line.)
                    let from = match seen {
                        Some((_, at)) => *at,
                        None if out < 0.0 => {
                            self.first_seen.push((e.id, e.pos));
                            e.pos
                        }
                        None => continue,
                    };
                    self.report.out = self.report.out.max(out);
                    self.report.came = self.report.came.max((e.pos - from).length());
                }
                _ => continue,
            }
            // (Beyond a door: past its wall, on the far side from its own room.)
            let deep = self.line.iter().map(|wall| -there.gap(wall));
            self.report.over = deep.fold(self.report.over, f32::max);
        }
    }
}
