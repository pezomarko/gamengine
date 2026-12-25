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
    /// The room of its fight.
    room: Vec<Aabb>,
    /// A place inside the room that is shut to it, by the map's mark for it.
    ahead: Vec3,
    door: Travel,
    first_seen: Vec<(EntityId, Vec3)>,
    /// Where it was half a second ago, and the way round somebody in its way: right or left,
    /// for another half second.
    was: (Tick, Vec3),
    round: f32,
    last_round: f32,
    pub report: LureReport,
}

impl Lure {
    /// `None` where the map gives it no fight to begin, no room that is shut, or no way out.
    pub fn new(world: &Bsp, map: &str, pack: &ContentPack, raid: &mut Raid) -> Option<Lure> {
        let fight = raid.order.needs()?.to_string();
        let shut = raid.order.wards.first()?.0;
        let within = |at: Vec3| (0..3).all(|i| shut.mins[i] <= at[i] && at[i] <= shut.maxs[i]);
        let goals = world.goals().into_iter().map(|g| g.origin);
        let ahead = goals.into_iter().find(|at| within(*at))?;
        let rooms = world.rooms(pack, map);
        let room = rooms.iter().find(|r| r.encounter == fight)?.boxes.clone();
        raid.turn_to(world, &fight);
        Some(Lure {
            doing: Doing::Fights,
            since: None,
            navigator: Navigator::default(),
            room,
            ahead,
            door: world.doors().into_iter().next()?,
            first_seen: Vec::new(),
            was: (0, Vec3::ZERO),
            round: 0.0,
            last_round: 0.0,
            report: LureReport::default(),
        })
    }

    /// Its fight is on (the zone's word).
    pub fn engaged(&mut self, tick: Tick) {
        self.since.get_or_insert(tick);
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
        let held = client.nearest_ward().is_some_and(|(_, gap)| gap <= 1.5);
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
        self.report.at_the_door = self.doing == Doing::Leaves && off <= self.door.radius;
        if self.report.at_the_door {
            return Some(Input::default());
        }
        let steer = self
            .navigator
            .steer(raid.nav(), world, me, goal, 12.0, tick, hz);
        // (Whoever comes after it stands in its way back, in a doorway as like as not.)
        if gm_core::sim::tick_delta(tick, self.was.0) >= hz as i32 / 2 {
            let stuck = (me - self.was.1).truncate().length() < 48.0;
            let other = if self.last_round > 0.0 { -1.0 } else { 1.0 };
            self.round = if stuck { other } else { 0.0 };
            if stuck {
                self.last_round = other;
            }
            self.was = (tick, me);
        }
        Some(Input {
            yaw: heading(steer.toward - me),
            forward: if self.round == 0.0 { 1.0 } else { 0.3 },
            side: self.round,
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
            let deep = raid.order.wards.iter().map(|(ward, _)| -there.gap(ward));
            self.report.over = deep.fold(self.report.over, f32::max);
        }
    }
}
