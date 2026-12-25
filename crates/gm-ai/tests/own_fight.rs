//! The fight is the player's (START.md 5, COMPANIONS.md 9.2; the owner's review of
//! 2026-12-24, the blind players of 2026-12-25): in a stage he has not passed a lent squad
//! holds the line and does no harm until its commander has taken part, whoever opened the
//! fight; the Antechamber's venom stays until the shrine, and the room is his with his part
//! and a clean body; a sparring master who is beaten rests, and does not strike first at who
//! beat him. On open ground, with the content's creatures and trials.

mod common;

use common::content;
use glam::Vec3;
use gm_ai::Doing;
use gm_ai::director::{CompanionSpec, CreatureSpawn, Director, DirectorEvent, EncounterState};
use gm_core::build::Sheet;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Driver, Input, Spawn, Zone, ZoneEvent, buttons};
use gm_core::trial::Failure;
use gm_core::vocab::{EntityId, Status};

const HOME: Vec3 = Vec3::new(0.0, 0.0, 24.0);
/// A creature's post: far out of anybody's sight at `HOME`.
const POST: Vec3 = Vec3::new(1500.0, 0.0, 24.0);
/// Before it, in its sight and well within its leash.
const BEFORE: Vec3 = Vec3::new(1360.0, 0.0, 24.0);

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

/// The creature's blow, turned on his guard.
fn guarded(attacker: EntityId, target: EntityId, absorbed: i32) -> ZoneEvent {
    ZoneEvent::Hit {
        kind: gm_core::sim::HitKind::Melee,
        attacker,
        target,
        amount: 1,
        absorbed,
        at: Vec3::ZERO,
        matchup: None,
    }
}

/// Before the Hall's cutthroat, in its sight and in the fight: he on one side, the lent
/// tank on the other.
fn both_before_the_pack() -> Scene {
    let mut s = Scene::new("dungeon", "cutthroat", "hall", &["yard", "gate"], true);
    s.zone.player_mut(s.me).unwrap().health = 20_000;
    s.put(s.me, BEFORE + Vec3::Y * 60.0);
    s.put(s.mate, BEFORE - Vec3::Y * 60.0);
    s
}

/// The squad stands before the Hall's cutthroat and its commander is not there yet: nobody
/// fights. He comes and is struck first: the squad holds the line for him and says so, and
/// does no harm, until he has struck a blow of his own.
#[test]
fn a_squad_holds_the_line_until_its_commander_has_struck() {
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
    let mut s = both_before_the_pack();
    s.run(8000, 0);
    let first = s.hits.first().copied();
    assert_eq!(first, Some((s.foe, s.me)), "the enemy opened, on him");
    assert!(!s.struck(s.mate, s.foe), "and still the fight is his");
    assert_eq!(s.doing(), Doing::Holds(s.foe));
    let near = |s: &Scene, id: EntityId| s.zone.player(id).unwrap().mover.mv.origin;
    let off = (near(&s, s.mate) - near(&s, s.foe)).truncate().length();
    assert!(off < 130.0, "the tank stands up to it: {off}");
    s.event(hit(s.me, s.foe, 3));
    s.run(4000, 0);
    assert!(s.struck(s.mate, s.foe), "he struck, and his squad with him");
    assert_eq!(s.doing(), Doing::Fight(s.foe));
}

/// A blow turned on his guard opens the fight as his own does; one that merely fell on him
/// does not, nor one that fell on his squad.
#[test]
fn a_blow_on_his_guard_is_his_part_and_a_blow_on_his_back_is_not() {
    let mut s = both_before_the_pack();
    s.run(500, 0);
    s.event(hit(s.foe, s.me, 5));
    s.event(hit(s.foe, s.mate, 5));
    s.event(guarded(s.foe, s.mate, 5));
    s.run(4000, 0);
    assert!(!s.struck(s.mate, s.foe));
    s.event(guarded(s.foe, s.me, 5));
    s.run(4000, 0);
    assert!(s.struck(s.mate, s.foe));
}

/// Nobody's idleness, fall or flight freezes a fight: the hold ends after the stage's own
/// time, and at once when he is down, and soon after he has gone away.
#[test]
fn the_hold_ends_with_its_time_with_his_fall_and_with_his_flight() {
    let hold = content()
        .trials
        .iter()
        .find(|t| t.key == "hall")
        .unwrap()
        .hold_s as u32;
    assert!(hold >= 20, "a new player finds his reach in it: {hold}");
    let mut s = both_before_the_pack();
    s.zone.player_mut(s.mate).unwrap().health = 20_000;
    // (Their blows push him about: he goes back to his spot, and stands there.)
    let stands = |s: &mut Scene, secs: u32| {
        for _ in 0..secs {
            s.put(s.me, BEFORE + Vec3::Y * 60.0);
            s.run(1000, 0);
        }
    };
    stands(&mut s, hold - 2);
    assert!(s.hits.iter().all(|(by, _)| *by != s.mate));
    assert!(matches!(s.doing(), Doing::Holds(_)), "{:?}", s.doing());
    stands(&mut s, 8);
    // (Whether it strikes in these few seconds hangs on where he is pushed to: it swings
    // at nobody he stands beside.)
    assert!(matches!(s.doing(), Doing::Fight(_)), "{:?}", s.doing());
    let mut s = both_before_the_pack();
    s.run(3000, 0);
    let now = s.zone.tick;
    let me = s.zone.player_mut(s.me).unwrap();
    // (Down, and not up again within these seconds.)
    (me.alive, me.health) = (false, 0);
    me.respawn_at = now + common::RATE.ms_to_ticks(20_000);
    s.run(3000, 0);
    assert!(
        matches!(s.doing(), Doing::Fight(_)),
        "he is down: {:?}",
        s.doing()
    );
    let mut s = both_before_the_pack();
    s.run(3000, 0);
    s.put(s.me, POST + Vec3::Y * 1500.0);
    s.run(3000, 0);
    assert!(!s.struck(s.mate, s.foe));
    s.put(s.mate, BEFORE - Vec3::Y * 60.0);
    s.run(3500, 0);
    assert_ne!(s.doing(), Doing::Holds(s.foe), "he has gone");
}

/// The stage is behind him, or the zone knows of no journey: the squad fights at sight, as
/// it always did; and an order sends it in.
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

/// In a room that is a lesson for one a lent squad's blows do a part of what they would, for
/// as long as the room is its commander's to win, and all of it after (`squad_harm`).
#[test]
fn a_lent_squad_does_little_harm_in_a_room_that_is_his_to_win() {
    let gate = content()
        .trials
        .iter()
        .find(|t| t.key == "gate")
        .unwrap()
        .squad_harm;
    assert!(gate < 1000);
    let harm = |passed: &[&str]| {
        let mut s = Scene::new("dungeon", "shieldbearer", "gate", passed, true);
        s.put(s.me, BEFORE);
        s.put(s.mate, BEFORE - Vec3::Y * 60.0);
        s.event(hit(s.me, s.foe, 1));
        s.run(3000, 0);
        s.zone.player(s.mate).unwrap().harm
    };
    assert_eq!(harm(&["yard"]), gate as f32 / 1000.0);
    assert_eq!(harm(&["yard", "gate"]), 1.0);
}

impl Scene {
    /// A venomer's thorn has met `who`: the content's own venom, and the zone's word of it.
    fn poison(&mut self, who: EntityId) {
        let pack = content();
        let thorn = pack.abilities.iter().find(|a| a.key == "venom_thorn");
        let venom = thorn.unwrap().ability.steps.iter().find_map(|step| {
            let gm_core::vocab::Verb::Projectile(p) = &step.verb else {
                return None;
            };
            p.on_hit.iter().find_map(|t| match t {
                gm_core::vocab::Trigger::Status(st) => Some(*st),
                _ => None,
            })
        });
        self.zone.apply_status(who, self.foe, &venom.unwrap());
        let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
        self.director
            .post_step(&mut self.zone, &self.world, &events);
        self.told.append(&mut self.director.events);
    }

    fn carries(&self, who: EntityId) -> bool {
        let p = self.zone.player(who).unwrap();
        p.mover.statuses.has(Status::Venom)
    }

    /// `E` at the shrine, as the zone does it.
    fn wash(&mut self, who: EntityId) -> bool {
        let p = self.zone.player_mut(who).unwrap();
        let venom = p.mover.statuses.has(Status::Venom);
        p.mover.statuses.cleanse();
        venom && self.director.washed(&mut self.zone, who)
    }
}

fn the_antechamber() -> Scene {
    Scene::new("dungeon", "venomer", "antechamber", &["yard"], true)
}

/// The venom: two layers of one thing, on him for as long as the fight and after. The lent
/// healer's cleanse leaves it; the shrine takes it off, and so does his own.
#[test]
fn venom_stays_until_the_shrine() {
    let mut s = the_antechamber();
    s.poison(s.me);
    s.poison(s.me);
    s.poison(s.me);
    let stacks = |s: &Scene| {
        s.zone
            .player(s.me)
            .unwrap()
            .mover
            .statuses
            .stacks(Status::Venom)
    };
    assert_eq!(stacks(&s), 2);
    let whole = s.zone.player(s.me).unwrap().health;
    s.run(20_000, 0);
    let lost = whole - s.zone.player(s.me).unwrap().health;
    // (Two doses; and grass bites a body of water harder.)
    assert!(s.carries(s.me) && (40..=62).contains(&lost), "{lost}");
    let cleanse = gm_core::vocab::ApplyStatus {
        status: Status::Cleanse,
        duration: 0,
        magnitude: 0.0,
        max_stacks: 1,
        stacking: gm_core::vocab::StackRule::Refresh,
        target: gm_core::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    s.zone.apply_status(s.me, s.mate, &cleanse);
    assert!(s.carries(s.me), "it is not his squad's to take off");
    s.zone.apply_status(s.me, s.me, &cleanse);
    assert!(!s.carries(s.me));
    s.poison(s.me);
    s.wash(s.me);
    assert!(!s.carries(s.me));
}

/// The Antechamber: a squad's work passes nobody, poisoned or not. Who had his part and
/// carries the venom has won it and owes the wash; the shrine gives it, a moment after, and
/// once. Who was never touched by it has nothing to wash off, and passes with their fall.
#[test]
fn the_antechamber_is_his_with_his_part_and_a_clean_body() {
    let verdict = |s: &Scene| s.verdicts().last().map(|(_, v)| *v);
    // His squad did it all while he stood there and was poisoned.
    let mut s = the_antechamber();
    s.poison(s.me);
    s.event(hit(s.foe, s.me, 2));
    s.event(hit(s.mate, s.foe, 50));
    s.fell(s.mate);
    let short = Some(Err(Failure::OwnShare { have: 0, need: 100 }));
    assert_eq!(verdict(&s), short);
    assert!(!s.owes() && !s.wash(s.me), "a wash is no part in a fight");
    s.run(2000, 0);
    assert_eq!(s.verdicts().len(), 1);
    // He struck, and carries it: won, and no verdict yet.
    let mut s = the_antechamber();
    s.poison(s.me);
    s.poison(s.mate);
    s.event(hit(s.me, s.foe, 20));
    s.event(hit(s.mate, s.foe, 30));
    s.fell(s.mate);
    assert!(s.owes() && s.verdicts().is_empty(), "{:?}", s.told);
    assert!(!s.carries(s.mate), "his squad's goes with the fight");
    assert!(s.director.owes(s.me, "antechamber"));
    let parts = s.director.taking_part(&s.zone);
    assert!(parts.len() == 1 && parts[0].over && parts[0].standing.venom);
    drop(parts);
    s.run(5000, 0);
    assert!(s.verdicts().is_empty(), "it waits for him");
    assert!(s.wash(s.me));
    s.run(500, 0);
    assert!(s.verdicts().is_empty(), "he sees it go first");
    s.run(1000, 0);
    assert_eq!(verdict(&s), Some(Ok(())));
    s.run(2000, 0);
    assert_eq!(s.verdicts().len(), 1, "once");
    assert!(s.director.taking_part(&s.zone).is_empty());
    // Washed while they still stood: the pass comes with their fall.
    let mut s = the_antechamber();
    s.poison(s.me);
    s.event(hit(s.me, s.foe, 20));
    assert!(!s.wash(s.me), "no stage waits yet");
    s.fell(s.mate);
    assert!(!s.owes());
    assert_eq!(verdict(&s), Some(Ok(())));
    // Never touched by it.
    let mut s = the_antechamber();
    s.event(hit(s.me, s.foe, 20));
    s.fell(s.mate);
    assert!(!s.owes());
    assert_eq!(verdict(&s), Some(Ok(())));
}

/// The venom took him before he came to the shrine: it is off him with the life, and the
/// stage he had won is his when he is up again.
#[test]
fn who_dies_of_the_venom_has_paid_for_the_wash() {
    let mut s = the_antechamber();
    s.poison(s.me);
    s.event(hit(s.me, s.foe, 20));
    s.fell(s.me);
    assert!(s.director.owes(s.me, "antechamber"));
    s.zone.player_mut(s.me).unwrap().alive = false;
    s.run(1500, 0);
    assert_eq!(s.verdicts(), [("antechamber", Ok(()))]);
}

/// Who leaves takes his debt with him, and a pass that came another way settles it.
#[test]
fn a_debt_ends_with_the_pass_or_the_leaving() {
    let won = |passed: &[&str]| {
        let mut s = Scene::new("dungeon", "venomer", "antechamber", passed, true);
        s.poison(s.me);
        s.event(hit(s.me, s.foe, 20));
        s.fell(s.me);
        s
    };
    let mut s = won(&["yard"]);
    assert!(s.director.owes(s.me, "antechamber"));
    s.director
        .set_passed(s.me, &["yard".into(), "antechamber".into()]);
    assert!(!s.director.owes(s.me, "antechamber"));
    let mut s = won(&["yard"]);
    s.director.human_left(&mut s.zone, s.me);
    assert!(!s.director.owes(s.me, "antechamber"));
    // Who has passed the room is asked for no wash again.
    let s = won(&["yard", "antechamber"]);
    assert!(!s.owes());
    assert_eq!(s.verdicts(), [("antechamber", Ok(()))]);
}

/// The Yard (the owner's review build: beaten, the master stood again after five seconds
/// and struck the winner while he read).
#[test]
fn a_beaten_master_rests_and_does_not_strike_first_at_who_beat_him() {
    let mut s = Scene::new("town", "yard_master", "yard#2", &["arrival"], false);
    s.put(s.me, POST - Vec3::X * 120.0);
    s.event(hit(s.me, s.foe, 29));
    s.fell(s.me);
    assert_eq!(s.verdicts(), [("yard", Ok(()))]);
    assert_eq!(s.director.returns_in(&s.zone, "yard#2"), Some(30));
    s.run(29_000, 0);
    let up = |s: &Scene| s.zone.player(s.foe).is_some_and(|p| p.alive);
    assert!(!up(&s), "he rests");
    s.told.clear();
    s.run(2_000, 0);
    assert!(up(&s), "and is up again");
    let rested =
        |e: &DirectorEvent| matches!(e, DirectorEvent::Rested { tell, .. } if tell.contains(&s.me));
    assert!(s.told.iter().any(rested), "{:?}", s.told);
    // The winner stands in his face for twenty seconds.
    s.put(s.me, POST - Vec3::X * 60.0);
    s.hits.clear();
    s.run(20_000, 0);
    assert!(s.hits.is_empty(), "he struck first: {:?}", s.hits);
    // Struck, he fights as ever.
    s.event(hit(s.me, s.foe, 1));
    s.run(5_000, 0);
    assert!(s.struck(s.foe, s.me));
    // Somebody who has not beaten him he goes for at sight, as before.
    let mut s = Scene::new("town", "yard_master", "yard#2", &["arrival"], false);
    s.put(s.me, POST - Vec3::X * 60.0);
    s.run(5_000, 0);
    assert!(s.struck(s.foe, s.me));
}

/// One who did not pass has not beaten him: up again after his creature's own time.
#[test]
fn a_master_felled_for_somebody_else_is_back_soon() {
    let mut s = Scene::new("town", "yard_master", "yard", &["arrival"], true);
    s.event(hit(s.mate, s.foe, 29));
    s.fell(s.mate);
    assert!(matches!(
        s.verdicts()[..],
        [("yard", Err(Failure::OwnShare { have: 0, .. }))]
    ));
    assert_eq!(s.director.returns_in(&s.zone, "yard"), Some(5));
    let cleared = |e: &DirectorEvent| {
        matches!(
            e,
            DirectorEvent::Encounter {
                state: EncounterState::Cleared { .. },
                ..
            }
        )
    };
    assert!(s.told.iter().any(cleared));
    // Nor has one whose fight proves nothing, because somebody practised in it (3.3): the
    // master is back at once for the next try, and goes for him at sight.
    let mut s = Scene::new("town", "yard_master", "yard", &["arrival"], false);
    s.director.spoil("yard");
    s.event(hit(s.me, s.foe, 29));
    s.fell(s.me);
    assert_eq!(s.director.returns_in(&s.zone, "yard"), Some(5));
    s.run(6_000, 0);
    s.put(s.me, POST - Vec3::X * 60.0);
    s.run(5_000, 0);
    assert!(s.struck(s.foe, s.me));
}
