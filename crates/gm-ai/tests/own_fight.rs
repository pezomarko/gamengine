//! The fight is the player's (START.md 5, COMPANIONS.md 9.2; the owner's review of
//! 2026-12-24): a lent squad lets its commander open the fight of a stage he has not passed;
//! the Antechamber's lesson is the wash. On open ground, with the content's creatures and
//! trials. (The Yard's master: `yard.rs`.)

mod common;

use common::content;
use glam::Vec3;
use gm_ai::Doing;
use gm_ai::director::{CompanionSpec, CreatureSpawn, Director, DirectorEvent};
use gm_core::build::Sheet;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Driver, Input, Spawn, Zone, ZoneEvent, buttons};
use gm_core::trial::Failure;
use gm_core::vocab::{EntityId, Status};

const HOME: Vec3 = Vec3::new(0.0, 0.0, 24.0);
/// A creature's post: far out of anybody's sight at `HOME`.
const POST: Vec3 = Vec3::new(1500.0, 0.0, 24.0);
/// Before it, in its sight.
const BEFORE: Vec3 = Vec3::new(1300.0, 0.0, 24.0);

struct Scene {
    world: BoxWorld,
    zone: Zone,
    director: Director,
    me: EntityId,
    /// The lent companion, when there is one.
    mate: EntityId,
    foe: EntityId,
    told: Vec<DirectorEvent>,
    hits: Vec<(EntityId, EntityId)>,
}

impl Scene {
    /// One `creature` of `encounter` on `map`; a Soldier who has passed `passed`, with an
    /// ironclad lent to him if `squad`.
    fn new(map: &str, creature: &str, encounter: &str, passed: &[&str], squad: bool) -> Scene {
        let pack = content();
        let world = BoxWorld::floor();
        let spawn = Spawn {
            origin: HOME,
            yaw: 0.0,
            team: 1,
        };
        let mut zone = Zone::new(common::RATE, 1, vec![spawn], pack.clone());
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
        let me = zone.add_body(sheet, HOME, 0.0, Driver::Mind);
        let post = CreatureSpawn {
            creature: creature.into(),
            encounter: encounter.into(),
            origin: POST,
            yaw: 180.0,
        };
        let mut director = Director::new(&mut zone, &world, map, &[HOME], &[post], 1);
        let mut mate = 0;
        if squad {
            let spec = CompanionSpec {
                name: "tank".into(),
                build: pack.build("ironclad").unwrap().clone(),
                recruit: true,
                hire: None,
            };
            mate = director.add_companion(&mut zone, &world, me, spec).unwrap();
        }
        let passed: Vec<String> = passed.iter().map(|p| p.to_string()).collect();
        director.set_passed(me, &passed);
        let foe = director.creatures_of(&zone, encounter)[0].0;
        director.events.clear();
        Scene {
            world,
            zone,
            director,
            me,
            mate,
            foe,
            told: Vec::new(),
            hits: Vec::new(),
        }
    }

    fn put(&mut self, id: EntityId, at: Vec3) {
        self.zone.player_mut(id).unwrap().mover.mv.origin = at;
    }

    /// `ms` of the zone, the commander pressing `buttons`.
    fn run(&mut self, ms: u32, buttons: u16) {
        for _ in 0..common::RATE.ms_to_ticks(ms) {
            let input = Input {
                buttons,
                ..Input::default()
            };
            self.zone.drive(self.me, input);
            self.director.pre_step(&mut self.zone, &self.world);
            self.zone.step(&self.world);
            let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
            self.hits.extend(events.iter().filter_map(|e| match e {
                ZoneEvent::Hit {
                    attacker, target, ..
                } => Some((*attacker, *target)),
                _ => None,
            }));
            self.director
                .post_step(&mut self.zone, &self.world, &events);
            self.told.append(&mut self.director.events);
        }
    }

    /// The creature falls to a blow of `by`'s.
    fn fell(&mut self, by: EntityId) {
        self.zone.player_mut(self.foe).unwrap().health = 0;
        self.zone.player_mut(self.foe).unwrap().alive = false;
        let events = [
            hit(by, self.foe, 30),
            ZoneEvent::Killed {
                victim: self.foe,
                killer: by,
                kind: gm_core::sim::HitKind::Melee,
                dtype: gm_core::vocab::DamageType::Slash,
                heavy: false,
                hurt_for: 0,
            },
        ];
        self.director
            .post_step(&mut self.zone, &self.world, &events);
        self.told.append(&mut self.director.events);
    }

    fn event(&mut self, event: ZoneEvent) {
        self.director
            .post_step(&mut self.zone, &self.world, &[event]);
        self.told.append(&mut self.director.events);
    }

    /// What the lent companion does, as its commander is told.
    fn doing(&self) -> Doing {
        self.director.squad(self.me)[0].mind.doing()
    }

    fn struck(&self, by: EntityId, target: EntityId) -> bool {
        self.hits.contains(&(by, target))
    }

    /// The verdicts so far: the trial, and why not.
    fn verdicts(&self) -> Vec<(&str, Result<(), Failure>)> {
        let of = |e: &'_ DirectorEvent| match e {
            DirectorEvent::Trial { verdict, .. } => Some(*verdict),
            _ => None,
        };
        self.told
            .iter()
            .filter_map(|e| match e {
                DirectorEvent::Trial { key, .. } => Some((key.as_str(), of(e)?)),
                _ => None,
            })
            .collect()
    }

    fn owes(&self) -> bool {
        self.told
            .iter()
            .any(|e| matches!(e, DirectorEvent::Owes { human, .. } if *human == self.me))
    }
}

fn hit(attacker: EntityId, target: EntityId, amount: i32) -> ZoneEvent {
    ZoneEvent::Hit {
        kind: gm_core::sim::HitKind::Melee,
        attacker,
        target,
        amount,
        absorbed: 0,
        at: Vec3::ZERO,
        matchup: None,
    }
}

fn poisoned(by: EntityId, target: EntityId) -> ZoneEvent {
    ZoneEvent::StatusApplied {
        target,
        status: Status::Bleed,
        source: by,
        fresh: true,
    }
}

/// The squad stands before the Hall's cutthroat and its commander is not there yet: nobody
/// fights. He comes and is struck: now it does.
#[test]
fn a_squad_waits_for_its_commander_to_open_a_stage_he_has_not_passed() {
    let mut s = Scene::new("dungeon", "cutthroat", "hall", &["yard", "gate"], true);
    s.put(s.mate, BEFORE);
    // It says so while it stands before the pack (LOOK.md 3.1).
    s.run(100, 0);
    assert_eq!(s.doing(), Doing::Wait(s.foe));
    s.run(1400, 0);
    assert!(
        s.director.creature_target(s.foe).is_none(),
        "the pack does not turn on a squad alone"
    );
    assert!(!s.struck(s.mate, s.foe) && !s.struck(s.foe, s.mate));
    s.put(s.me, BEFORE + Vec3::Y * 60.0);
    s.put(s.mate, BEFORE - Vec3::Y * 60.0);
    s.run(6000, 0);
    let first = s.hits.first().copied();
    assert_eq!(first, Some((s.foe, s.me)), "he is struck first");
    assert!(s.struck(s.mate, s.foe), "and then his squad fights");
}

/// The stage is behind him, or the zone knows of no journey: the squad fights at sight, as
/// it always did.
#[test]
fn a_squad_does_not_wait_in_a_room_its_commander_has_passed() {
    let passed = ["yard", "gate", "hall"];
    let mut s = Scene::new("dungeon", "cutthroat", "hall", &passed, true);
    s.put(s.mate, BEFORE);
    s.run(4000, 0);
    assert!(s.struck(s.mate, s.foe));
    let mut s = Scene::new("dungeon", "cutthroat", "nobodys", &["yard"], true);
    s.put(s.mate, BEFORE);
    s.run(4000, 0);
    assert!(s.struck(s.mate, s.foe), "a fight that is no stage's");
}

/// A companion that is struck defends itself, and the whole squad's wait is over; an order
/// opens the fight too.
#[test]
fn a_squad_that_is_struck_or_sent_fights_whoever_opened() {
    let mut s = Scene::new("dungeon", "cutthroat", "hall", &["yard", "gate"], true);
    s.put(s.mate, BEFORE);
    s.run(500, 0);
    s.event(hit(s.foe, s.mate, 1));
    s.run(4000, 0);
    assert!(s.struck(s.mate, s.foe), "it defends itself");
    assert!(!matches!(s.doing(), Doing::Wait(_)), "{:?}", s.doing());
    let mut s = Scene::new("dungeon", "cutthroat", "hall", &["yard", "gate"], true);
    s.run(1000, buttons::COMMAND);
    s.put(s.mate, BEFORE);
    let order = gm_ai::Order::Attack(s.foe);
    s.director
        .order(&s.zone, s.me, 1, order, &|_| true)
        .expect("an order from the stance");
    s.run(4000, 0);
    assert!(s.struck(s.mate, s.foe), "it was sent");
}

/// The Antechamber: a squad's work passes nobody; who took part has won it and owes the
/// wash; the wash passes it, and only once.
#[test]
fn the_antechamber_is_passed_by_the_wash() {
    let scene = || Scene::new("dungeon", "venomer", "antechamber", &["yard"], true);
    // His squad did it all, and he was not there.
    let mut s = scene();
    s.event(hit(s.mate, s.foe, 20));
    s.fell(s.mate);
    let short = Err(Failure::OwnShare { have: 0, need: 1 });
    assert_eq!(s.verdicts(), [("antechamber", short)]);
    assert!(!s.owes() && !s.director.washed(&s.zone, s.me, false));
    // He struck: won, and no verdict yet; the shrine gives it.
    let mut s = scene();
    s.event(hit(s.me, s.foe, 20));
    s.fell(s.mate);
    assert!(s.owes() && s.verdicts().is_empty(), "{:?}", s.told);
    assert!(s.director.owes(s.me, "antechamber"));
    let parts = s.director.taking_part(&s.zone);
    assert!(parts.len() == 1 && parts[0].over && parts[0].standing.own > 0);
    drop(parts);
    assert!(s.director.washed(&s.zone, s.me, false));
    s.told.append(&mut s.director.events);
    assert_eq!(s.verdicts(), [("antechamber", Ok(()))]);
    assert!(!s.director.washed(&s.zone, s.me, true), "paid once");
    assert!(s.director.taking_part(&s.zone).is_empty());
}

/// What he was poisoned with he washes off: while they still stand, and the pass comes with
/// their fall; or after, for one who did nothing else (the review build's two probes).
#[test]
fn venom_washed_off_is_the_lesson_learned() {
    let scene = || Scene::new("dungeon", "venomer", "antechamber", &["yard"], true);
    let mut s = scene();
    s.event(poisoned(s.foe, s.me));
    s.event(hit(s.me, s.foe, 5));
    // (A press at the shrine with nothing on one teaches nothing while they live.)
    assert!(!s.director.washed(&s.zone, s.me, false));
    s.fell(s.mate);
    assert!(s.owes());
    let mut s = scene();
    s.event(poisoned(s.foe, s.me));
    s.event(hit(s.foe, s.me, 2));
    // A friend's cleanse is as good as the shrine's.
    s.event(ZoneEvent::StatusApplied {
        target: s.me,
        status: Status::Cleanse,
        source: s.mate,
        fresh: true,
    });
    s.fell(s.mate);
    assert_eq!(s.verdicts(), [("antechamber", Ok(()))]);
    let mut s = scene();
    s.event(poisoned(s.foe, s.me));
    s.event(hit(s.foe, s.me, 2));
    s.fell(s.mate);
    assert!(s.owes(), "he stood there and was poisoned");
    assert!(s.director.washed(&s.zone, s.me, true));
    s.told.append(&mut s.director.events);
    assert_eq!(s.verdicts(), [("antechamber", Ok(()))]);
}

/// Who leaves takes his debt with him, and a pass that came another way settles it.
#[test]
fn a_debt_ends_with_the_pass_or_the_leaving() {
    let mut s = Scene::new("dungeon", "venomer", "antechamber", &["yard"], true);
    s.event(hit(s.me, s.foe, 20));
    s.fell(s.me);
    assert!(s.director.owes(s.me, "antechamber"));
    s.director
        .set_passed(s.me, &["yard".into(), "antechamber".into()]);
    assert!(!s.director.owes(s.me, "antechamber"));
    let mut s = Scene::new("dungeon", "venomer", "antechamber", &["yard"], true);
    s.event(hit(s.me, s.foe, 20));
    s.fell(s.me);
    s.director.human_left(&mut s.zone, s.me);
    assert!(!s.director.owes(s.me, "antechamber"));
    // Who has passed the room is asked for no wash again.
    let passed = ["yard", "antechamber"];
    let mut s = Scene::new("dungeon", "venomer", "antechamber", &passed, true);
    s.event(hit(s.me, s.foe, 20));
    s.fell(s.me);
    assert!(!s.owes());
    assert_eq!(s.verdicts(), [("antechamber", Ok(()))]);
}
