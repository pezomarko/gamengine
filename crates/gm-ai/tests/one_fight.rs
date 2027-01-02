mod common;

use common::content;
use glam::Vec3;
use gm_ai::director::{CompanionSpec, CreatureSpawn, Director};
use gm_ai::{Doing, Order};
use gm_core::build::Sheet;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Driver, HitKind, Input, Spawn, Zone, ZoneEvent, buttons};
use gm_core::vocab::{DamageType, EntityId};

const HOME: Vec3 = Vec3::new(0.0, 0.0, 24.0);
const POST: Vec3 = Vec3::new(700.0, 0.0, 24.0);

struct Two {
    world: BoxWorld,
    zone: Zone,
    director: Director,
    a: EntityId,
    b: EntityId,
    of_a: EntityId,
    of_b: EntityId,
    foe: EntityId,
}

impl Two {
    fn strangers() -> Two {
        let pack = content();
        let world = BoxWorld::floor();
        let spawn = Spawn {
            origin: HOME,
            yaw: 0.0,
            team: 1,
        };
        let mut zone = Zone::new(common::RATE, 1, vec![spawn], pack.clone());
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
        let [a, b] = [-150.0, 150.0].map(|y| {
            let at = HOME + Vec3::Y * y;
            zone.add_body(sheet.clone(), at, 0.0, Driver::Mind)
        });
        let post = CreatureSpawn {
            creature: "cutthroat".into(),
            encounter: "hall".into(),
            origin: POST,
            yaw: 180.0,
        };
        let mut director = Director::new(&mut zone, &world, "dungeon", &[HOME], &[post], 1);
        let passed = ["yard", "gate", "hall"].map(String::from);
        let [of_a, of_b] = [a, b].map(|commander| {
            director.set_passed(commander, &passed);
            let spec = CompanionSpec {
                name: "tank".into(),
                build: pack.build("ironclad").unwrap().clone(),
                recruit: true,
                hire: None,
            };
            director
                .add_companion(&mut zone, &world, commander, spec)
                .unwrap()
        });
        let foe = director.creatures_of(&zone, "hall")[0].0;
        for id in [a, b, of_a, of_b, foe] {
            zone.player_mut(id).unwrap().health = 20_000;
        }
        Two {
            world,
            zone,
            director,
            a,
            b,
            of_a,
            of_b,
            foe,
        }
    }

    fn at_the_same_foe() -> Two {
        let mut two = Two::strangers();
        two.blow(two.a, two.foe);
        two.blow(two.b, two.foe);
        two
    }

    fn told(&mut self, events: &[ZoneEvent]) {
        self.director.post_step(&mut self.zone, &self.world, events);
    }

    fn blow(&mut self, attacker: EntityId, target: EntityId) {
        self.told(&[ZoneEvent::Hit {
            kind: HitKind::Melee,
            attacker,
            target,
            amount: 3,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
            ability: 0,
        }]);
    }

    fn think(&mut self) {
        for _ in 0..common::RATE.ms_to_ticks(400) {
            let input = Input {
                buttons: buttons::COMMAND,
                ..Input::default()
            };
            for id in [self.a, self.b] {
                self.zone.drive(id, input);
            }
            self.director.pre_step(&mut self.zone, &self.world);
            self.zone.step(&self.world);
            self.zone.events.clear();
            self.told(&[]);
        }
    }

    fn doing(&self, commander: EntityId) -> Doing {
        self.director.squad(commander)[0].mind.doing()
    }

    fn foe_falls(&mut self) {
        let foe = self.zone.player_mut(self.foe).unwrap();
        foe.health = 0;
        foe.alive = false;
        self.told(&[ZoneEvent::Killed {
            victim: self.foe,
            killer: self.a,
            kind: HitKind::Melee,
            dtype: DamageType::Slash,
            heavy: false,
            hurt_for: 0,
        }]);
    }
}

#[test]
fn a_blow_between_strangers_out_of_a_common_fight_is_remembered() {
    let mut two = Two::strangers();
    two.blow(two.a, two.b);
    two.think();
    assert_eq!(two.doing(two.b), Doing::Fight(two.a));
    assert_eq!(two.doing(two.a), Doing::Follow);

    let mut two = Two::strangers();
    two.blow(two.a, two.foe);
    two.blow(two.b, two.a);
    two.think();
    assert_eq!(two.doing(two.a), Doing::Fight(two.b), "he only walks by");
}

#[test]
fn in_a_common_fight_no_blow_makes_a_foe_of_a_stranger() {
    for (person, meets_person) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut two = Two::at_the_same_foe();
        let by = if person { two.a } else { two.of_a };
        let on = if meets_person { two.b } else { two.of_b };
        two.blow(by, on);
        two.think();
        for commander in [two.a, two.b] {
            assert_eq!(two.doing(commander), Doing::Fight(two.foe));
        }
    }
}

#[test]
fn a_grievance_ends_with_the_common_fight_and_nothing_of_it_is_left_after() {
    let mut two = Two::strangers();
    two.blow(two.a, two.b);
    two.think();
    assert_eq!(two.doing(two.b), Doing::Fight(two.a));
    two.blow(two.a, two.foe);
    two.blow(two.b, two.foe);
    two.think();
    assert_eq!(two.doing(two.b), Doing::Fight(two.foe));

    two.blow(two.of_a, two.b);
    two.foe_falls();
    two.think();
    assert_eq!(two.doing(two.b), Doing::Follow);
    two.blow(two.of_a, two.b);
    two.think();
    assert_eq!(two.doing(two.b), Doing::Fight(two.of_a), "as ever again");
}

#[test]
fn an_order_onto_a_stranger_is_obeyed_and_his_squad_does_not_answer() {
    let mut two = Two::strangers();
    two.think();
    let order = Order::Attack(two.b);
    two.director
        .order(&two.zone, two.a, 1, order, &|_| true)
        .unwrap();
    two.blow(two.a, two.foe);
    two.blow(two.b, two.foe);
    two.blow(two.of_a, two.b);
    two.think();
    assert_eq!(two.doing(two.a), Doing::Fight(two.b));
    assert_eq!(two.doing(two.b), Doing::Fight(two.foe));
}
