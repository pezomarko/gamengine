//! The lent healer after a fight (the blind players of 2026-12-25, B-12: "Mender heals Ironclad",
//! for minutes, in four fights of six, and his bar did not move). Her commander stands and reads
//! his card; the squad is wounded, and she has spent her MP or has not. She says that she heals
//! only while somebody is healed; without MP she says that she sits for it; and before long
//! everybody is well. In the real rooms, where the squad is in each other's way.

mod common;

use std::path::Path;

use common::content;
use glam::Vec3;
use gm_ai::Doing;
use gm_ai::director::{CompanionSpec, Director};
use gm_bsp::Bsp;
use gm_core::build::Sheet;
use gm_core::sim::{Driver, Input, Zone, ZoneEvent};
use gm_core::vocab::EntityId;

const SQUAD: [&str; 3] = ["ironclad", "mender", "frostweaver"];

struct Quiet {
    zone: Zone,
    director: Director,
    world: Bsp,
    me: EntityId,
    squad: Vec<EntityId>,
}

impl Quiet {
    /// He and his squad where the stage `key` is, nobody else in the dungeon.
    fn at(key: &str, seed: u64) -> Quiet {
        let world = Bsp::load(&Path::new(common::MAPS).join("dungeon.bsp")).unwrap();
        let goals = world.goals();
        let at = goals.iter().find(|g| g.key == key).unwrap().origin;
        let pack = content();
        let mut zone = Zone::new(common::RATE, seed, vec![], pack.clone());
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
        let me = zone.add_body(sheet, at, 0.0, Driver::Mind);
        let mut director = Director::new(&mut zone, &world, "dungeon", &[at], &[], seed);
        let squad = SQUAD
            .iter()
            .map(|name| {
                let spec = CompanionSpec {
                    name: name.to_string(),
                    build: pack.build(name).unwrap().clone(),
                    recruit: true,
                    hire: None,
                };
                let id = director.add_companion(&mut zone, &world, me, spec);
                id.unwrap()
            })
            .collect();
        let mut quiet = Quiet {
            zone,
            director,
            world,
            me,
            squad,
        };
        // They find their places round him.
        quiet.run(3000);
        quiet
    }

    fn run(&mut self, ms: u32) -> Vec<ZoneEvent> {
        let mut all = Vec::new();
        for _ in 0..common::RATE.ms_to_ticks(ms) {
            self.zone.drive(self.me, Input::default());
            self.director.pre_step(&mut self.zone, &self.world);
            self.zone.step(&self.world);
            let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
            self.director
                .post_step(&mut self.zone, &self.world, &events);
            all.extend(events);
        }
        all
    }

    fn share(&self, id: EntityId) -> f32 {
        let p = self.zone.player(id).unwrap();
        p.health as f32 / p.max_health() as f32
    }

    fn wound(&mut self, id: EntityId, to: f32) {
        let p = self.zone.player_mut(id).unwrap();
        p.health = (p.max_health() as f32 * to) as i32;
    }

    fn doing(&self) -> Doing {
        let squad = self.director.squad(self.me);
        squad
            .iter()
            .find(|m| m.id == self.squad[1])
            .unwrap()
            .mind
            .doing()
    }
}

#[test]
fn a_healer_says_she_heals_while_she_heals_and_everybody_is_well_after_a_fight() {
    for (key, seed) in [("gate", 1), ("hall", 2), ("antechamber", 3), ("warden", 4)] {
        for focus in [0.0, 1.0] {
            let mut q = Quiet::at(key, seed);
            let [tank, healer, shot] = q.squad[..] else {
                unreachable!()
            };
            q.wound(tank, 0.4);
            q.wound(shot, 0.6);
            q.zone.player_mut(healer).unwrap().mover.focus *= focus;
            let what = format!("{key}, MP {focus}");
            // How long her line has said that she heals somebody nothing heals.
            let (mut lied, mut most) = (0, 0);
            let mut well = None;
            for sec in 0..150 {
                let healed = q
                    .run(1000)
                    .into_iter()
                    .any(|e| matches!(e, ZoneEvent::Healed { source, .. } if source == healer));
                match q.doing() {
                    Doing::Heal(_) if !healed => lied += 1,
                    _ => lied = 0,
                }
                most = most.max(lied);
                if std::env::var("GM_VERBOSE").is_ok() {
                    let of = |id: EntityId| {
                        let p = q.zone.player(id).unwrap();
                        let (at, mp) = (p.mover.mv.origin.round(), p.mover.focus);
                        format!("{} hp {} mp {mp:.0} yaw {:.0}", at, p.health, p.mover.yaw)
                    };
                    println!(
                        "{what} {sec:3}: {:?} healed {healed} | tank {} | healer {} | caster {} | he {}",
                        q.doing(),
                        of(tank),
                        of(healer),
                        of(shot),
                        of(q.me)
                    );
                }
                if q.squad.iter().all(|&id| q.share(id) >= 0.8) {
                    well.get_or_insert(sec);
                }
            }
            println!("{what}: well after {well:?} s; the longest empty word {most} s");
            // (A dart takes a second and a half to throw and to fly, and one may miss.)
            assert!(
                most <= 6,
                "{what}: she says she heals, for {most} s, and heals nobody"
            );
            assert!(well.is_some_and(|s| s <= 90), "{what}: well after {well:?}");
        }
    }
}

/// He walks on: she does not stay behind to sit.
#[test]
fn a_healer_who_rests_gets_up_when_her_commander_goes() {
    let mut q = Quiet::at("gate", 5);
    let (tank, healer) = (q.squad[0], q.squad[1]);
    q.wound(tank, 0.4);
    q.zone.player_mut(healer).unwrap().mover.focus = 0.0;
    q.run(2000);
    assert_eq!(q.doing(), Doing::Rests);
    let away = q.zone.player(q.me).unwrap().mover.mv.origin - Vec3::X * 700.0;
    q.zone.player_mut(q.me).unwrap().mover.mv.origin = away;
    q.run(500);
    assert_ne!(q.doing(), Doing::Rests);
}
