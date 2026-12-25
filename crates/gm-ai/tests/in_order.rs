//! The dungeon is walked in order (START.md 5, "In order"), on a scene of its own: a
//! corridor of three rooms after a camp. Who is shut out of a room, what its creatures and
//! he are to each other, when a room that is down stands again for somebody who needs it,
//! and that nobody earns anything by that.

mod common;

use common::content;
use glam::Vec3;
use gm_ai::director::{CALL_MS, CompanionSpec, CreatureSpawn, DOWN_MS, Director, DirectorEvent};
use gm_ai::{EncounterState, Room};
use gm_core::build::Sheet;
use gm_core::collide::{Aabb, BoxWorld};
use gm_core::sim::{Driver, HitKind, Input, Spawn, Zone, ZoneEvent, buttons};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

/// The rooms, each from its first x to its last; between them a stretch that is nobody's.
const GATE: (f32, f32) = (400.0, 1000.0);
const HALL: (f32, f32) = (1200.0, 1800.0);
const KEEP: (f32, f32) = (2000.0, 3000.0);
/// As bits, in the order `set_rooms` is given them.
const G: u32 = 1;
const H: u32 = 2;
const K: u32 = 4;
const CAMP: Vec3 = Vec3::new(0.0, 0.0, 24.0);

fn at(x: f32) -> Vec3 {
    Vec3::new(x, 0.0, 24.0)
}

struct Scene {
    rate: TickRate,
    world: BoxWorld,
    zone: Zone,
    director: Director,
    /// What the simulation and the director said since the last look.
    events: Vec<ZoneEvent>,
    news: Vec<DirectorEvent>,
}

impl Scene {
    fn new(rate: TickRate, posts: &[(&str, &str, f32)]) -> Scene {
        let pack = content();
        let world = BoxWorld::floor();
        let spawn = Spawn {
            origin: CAMP,
            yaw: 0.0,
            team: 1,
        };
        let mut zone = Zone::new(rate, 1, vec![spawn], pack);
        let posts: Vec<CreatureSpawn> = posts
            .iter()
            .map(|&(creature, encounter, x)| CreatureSpawn {
                creature: creature.into(),
                encounter: encounter.into(),
                origin: at(x),
                yaw: 180.0,
            })
            .collect();
        let mut director = Director::new(&mut zone, &world, "dungeon", &[CAMP], &posts, 1);
        let room = |encounter: &str, (from, to): (f32, f32)| Room {
            encounter: encounter.into(),
            boxes: vec![Aabb::new(
                Vec3::new(from, -400.0, 0.0),
                Vec3::new(to, 400.0, 256.0),
            )],
        };
        let rooms = vec![room("gate", GATE), room("hall", HALL), room("warden", KEEP)];
        director.set_rooms(&mut zone, rooms);
        director.events.clear();
        Scene {
            rate,
            world,
            zone,
            director,
            events: Vec::new(),
            news: Vec::new(),
        }
    }

    /// A human at `x`, with what the order says of it.
    fn human(&mut self, x: f32, shut: u32, needs: u32) -> EntityId {
        let build = self.zone.content.build("blade").unwrap().clone();
        let sheet = Sheet::new(build, &self.zone.content, 1);
        let id = self.zone.add_body(sheet, at(x), 0.0, Driver::Mind);
        self.director.set_order(&mut self.zone, id, shut, needs);
        id
    }

    fn step(&mut self, inputs: &[(EntityId, Input)]) {
        for (id, input) in inputs {
            self.zone.drive(*id, *input);
        }
        self.director.pre_step(&mut self.zone, &self.world);
        self.zone.step(&self.world);
        let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
        self.settle(events);
    }

    /// The director's part of a tick, over `events`.
    fn settle(&mut self, events: Vec<ZoneEvent>) {
        self.director
            .post_step(&mut self.zone, &self.world, &events);
        self.events.extend(events);
        self.news.append(&mut self.director.events);
    }

    fn run(&mut self, secs: f32, inputs: &[(EntityId, Input)]) {
        for _ in 0..(secs * self.rate.hz() as f32).round() as u32 {
            self.step(inputs);
        }
    }

    fn x(&self, id: EntityId) -> f32 {
        self.zone.player(id).unwrap().mover.mv.origin.x
    }

    fn health(&self, id: EntityId) -> i32 {
        self.zone.player(id).unwrap().health
    }

    fn stand(&mut self, id: EntityId, x: f32) {
        self.zone.player_mut(id).unwrap().mover.mv.origin = at(x);
    }

    fn stands(&self, encounter: &str) -> bool {
        !self.director.creatures_of(&self.zone, encounter).is_empty()
    }

    /// `by` strikes everybody of an encounter once.
    fn strike(&mut self, by: EntityId, encounter: &str) -> Vec<(EntityId, i32)> {
        let hit = |&(target, _): &(EntityId, i32)| ZoneEvent::Hit {
            attacker: by,
            target,
            amount: 50,
            kind: HitKind::Melee,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
        };
        let living = self.director.creatures_of(&self.zone, encounter);
        self.settle(living.iter().map(hit).collect());
        living
    }

    /// `by` fells everybody of an encounter with one blow each.
    fn fell(&mut self, by: EntityId, encounter: &str) {
        for (id, _) in self.strike(by, encounter) {
            let p = self.zone.player_mut(id).unwrap();
            (p.alive, p.health) = (false, 0);
        }
        self.settle(Vec::new());
        assert!(!self.stands(encounter), "{encounter} is down");
    }

    /// Seconds until an encounter stands again, `None` if it does not within `most`.
    fn back_after(&mut self, encounter: &str, most: f32) -> Option<f32> {
        let hz = self.rate.hz();
        for tick in 0..(most * hz as f32) as u32 {
            if self.stands(encounter) {
                return Some(tick as f32 / hz as f32);
            }
            self.step(&[]);
        }
        None
    }

    fn loot(&self) -> usize {
        let paid = |e: &&DirectorEvent| matches!(e, DirectorEvent::Loot { .. });
        self.news.iter().filter(paid).count()
    }

    fn clears(&self, encounter: &str) -> usize {
        let cleared = |e: &&DirectorEvent| {
            matches!(e, DirectorEvent::Encounter { name, state: EncounterState::Cleared { .. }, .. }
                if name == encounter)
        };
        self.news.iter().filter(cleared).count()
    }
}

fn forward(buttons: u16, ability: u8) -> Input {
    Input {
        forward: 1.0,
        buttons,
        ability,
        ..Input::default()
    }
}

#[test]
fn a_body_goes_no_further_than_the_room_of_its_own_stage() {
    let mut s = Scene::new(TickRate::COMBAT, &[]);
    let id = s.human(0.0, H | K, G);
    // Running, jumping, dashing: through the Gate's room and up to the edge of the next.
    for (buttons, ability) in [(0, 0), (buttons::JUMP, 0), (0, 1), (0, 2), (0, 3)] {
        s.stand(id, 0.0);
        s.run(8.0, &[(id, forward(buttons, ability))]);
        let x = s.x(id);
        assert!((HALL.0 - 18.0..=HALL.0 - 15.0).contains(&x), "at {x}");
    }
    // It is not stuck there: along the edge, and back.
    let along = Input {
        side: 1.0,
        ..Input::default()
    };
    let y = |s: &Scene| s.zone.player(id).unwrap().mover.mv.origin.y;
    s.run(1.0, &[(id, along)]);
    assert!(y(&s).abs() > 100.0, "held at the edge: {}", y(&s));
    s.run(
        1.0,
        &[(
            id,
            Input {
                forward: -1.0,
                ..Input::default()
            },
        )],
    );
    assert!(s.x(id) < HALL.0 - 100.0);
    // Put into the room all the same: back where it last stood outside, and said so.
    let outside = s.x(id);
    s.stand(id, 1500.0);
    s.run(0.1, &[]);
    assert!(
        (s.x(id) - outside).abs() < 32.0,
        "{} and {outside}",
        s.x(id)
    );
    let put_back =
        |e: &DirectorEvent| matches!(e, DirectorEvent::PutBack { human, room: 1 } if *human == id);
    assert_eq!(s.news.iter().filter(|e| put_back(e)).count(), 1);
    // One that never stood anywhere outside: where a new one stands.
    let other = s.human(1500.0, H | K, G);
    s.run(0.1, &[]);
    assert!(s.x(other) < GATE.0, "at {}", s.x(other));
    // The Gate is passed: the next room is open to it, the one after it is not.
    s.director.set_order(&mut s.zone, id, K, H);
    s.run(12.0, &[(id, forward(0, 0))]);
    let x = s.x(id);
    assert!((KEEP.0 - 18.0..=KEEP.0 - 15.0).contains(&x), "at {x}");
    s.director.set_order(&mut s.zone, id, 0, 0);
    s.run(2.0, &[(id, forward(0, 0))]);
    assert!(s.x(id) > KEEP.0 + 100.0);
}

#[test]
fn a_creature_and_whoever_is_shut_out_of_its_room_are_nothing_to_each_other() {
    let mut s = Scene::new(TickRate::COMBAT, &[("cutthroat", "hall", 1300.0)]);
    let foe = s.director.creatures_of(&s.zone, "hall")[0].0;
    // Held at the edge, in the cutthroat's plain sight: he does not stir.
    let held = s.human(HALL.0 - 17.0, H | K, G);
    s.run(5.0, &[]);
    assert_eq!(s.director.creature_target(foe), None);
    assert!(!s.director.encounter_engaged("hall"));
    // Within reach of each other, and the held one strikes: it lands for nothing, and says
    // so.
    s.stand(foe, HALL.0 + 25.0);
    let whole = (s.health(foe), s.health(held));
    let strike = Input {
        buttons: buttons::PRIMARY,
        ..Input::default()
    };
    for _ in 0..4 {
        s.step(&[(held, strike)]);
        s.run(1.0, &[]);
    }
    assert_eq!((s.health(foe), s.health(held)), whole);
    let shut = |e: &ZoneEvent| matches!(e, ZoneEvent::Shut { attacker, .. } if *attacker == held);
    assert!(s.events.iter().any(shut), "nothing says why");
    assert!(!s.events.iter().any(|e| matches!(e, ZoneEvent::Hit { .. })));

    // Somebody the Hall is open to: he is fought, beside the held one, who is not.
    let open = s.human(HALL.0 + 80.0, K, H);
    s.zone.set_party(open, held);
    s.run(6.0, &[]);
    assert_eq!(s.director.creature_target(foe), Some(open));
    assert!(s.health(open) < whole.1, "he is struck at");
    assert_eq!(s.health(held), whole.1);
    // What the held one does for him makes the fight nobody's of the held one's.
    s.settle(vec![ZoneEvent::Healed {
        target: open,
        source: held,
        amount: 5,
    }]);
    let ledger = s.director.ledger("hall").expect("engaged");
    assert!(ledger.is_participant(open) && !ledger.is_participant(held));
    let told: Vec<EntityId> = s
        .news
        .iter()
        .filter_map(|e| match e {
            DirectorEvent::Told { human, .. } => Some(*human),
            _ => None,
        })
        .collect();
    assert_eq!(told, [open], "one party, and the fight is one's");
}

#[test]
fn a_squad_stays_with_a_commander_who_is_held() {
    let mut s = Scene::new(TickRate::COMBAT, &[("cutthroat", "hall", 1500.0)]);
    let squad = |s: &mut Scene, commander: EntityId| -> Vec<EntityId> {
        ["ironclad", "mender"]
            .into_iter()
            .map(|preset| {
                let spec = CompanionSpec {
                    name: preset.into(),
                    build: s.zone.content.build(preset).unwrap().clone(),
                    recruit: true,
                    hire: None,
                };
                s.director
                    .add_companion(&mut s.zone, &s.world, commander, spec)
                    .unwrap()
            })
            .collect()
    };
    // Two of one party: the one ahead fights in the Hall, the other is held at its edge.
    let held = s.human(HALL.0 - 60.0, H | K, G);
    let ahead = s.human(HALL.0 + 100.0, K, H);
    s.zone.set_party(ahead, held);
    let (stay, go) = (squad(&mut s, held), squad(&mut s, ahead));
    let foe = s.director.creatures_of(&s.zone, "hall")[0].0;
    let mut furthest = f32::MIN;
    let mut struck = Vec::new();
    // (The one held still needs the Hall: twenty seconds after its fight it stands again.)
    let mut fell = false;
    for _ in 0..80 {
        s.run(0.5, &[]);
        fell |= !s.stands("hall");
        furthest = stay.iter().map(|&id| s.x(id)).fold(furthest, f32::max);
        for e in s.events.drain(..) {
            if let ZoneEvent::Hit {
                attacker, target, ..
            } = e
                && target == foe
            {
                struck.push(attacker);
            }
        }
    }
    assert!(fell, "two companions fell one cutthroat");
    assert!(struck.iter().any(|id| go.contains(id)), "{struck:?}");
    assert!(!struck.iter().any(|id| stay.contains(id)), "{struck:?}");
    // (Its place beside him may lie a step over the edge; the fight was 300 units in.)
    assert!(
        furthest < HALL.0 + 100.0,
        "the held one's went to {furthest}"
    );
}

#[test]
fn a_room_that_is_down_stands_again_for_one_who_needs_it() {
    let mut s = Scene::new(TickRate::COMBAT, &[("cutthroat", "hall", 1700.0)]);
    let done = s.human(1300.0, K, 0);
    s.fell(done, "hall");
    // Somebody who has it behind him stands there: they take their time, ten minutes.
    assert_eq!(s.back_after("hall", 60.0), None);
    // Somebody who needs it, outside: nothing yet. In it: a few seconds.
    let needs = s.human(1100.0, K, H);
    assert_eq!(s.back_after("hall", 10.0), None);
    assert!(s.director.returning(&s.zone).is_empty());
    s.stand(needs, 1300.0);
    s.step(&[]);
    {
        let returning = s.director.returning(&s.zone);
        let [r] = returning.as_slice() else {
            panic!("{returning:?}")
        };
        assert_eq!((r.encounter, r.by, r.bare), ("hall", needs, false));
        assert_eq!(r.here, [(done, false), (needs, true)]);
        let left = r.at.wrapping_sub(s.zone.tick);
        assert_eq!(left, s.rate.ms_to_ticks(CALL_MS));
    }
    // He goes away again before they are there: nobody comes.
    s.run(3.0, &[]);
    s.stand(needs, 500.0);
    assert_eq!(s.back_after("hall", 10.0), None);
    s.stand(needs, 1300.0);
    let secs = s.back_after("hall", 10.0).expect("they come back");
    assert!((secs - CALL_MS as f32 / 1000.0).abs() < 0.1, "{secs} s");
    assert!(s.director.returning(&s.zone).is_empty());

    // He has run through the empty room to the door it opens: they come back behind him.
    s.fell(done, "hall");
    s.run(30.0, &[]);
    s.stand(needs, 500.0);
    s.fell(done, "hall");
    s.run(30.0, &[]);
    s.stand(needs, KEEP.0 - 17.0);
    let secs = s.back_after("hall", 10.0).expect("they come back");
    assert!((secs - CALL_MS as f32 / 1000.0).abs() < 0.1, "{secs} s");
    s.stand(needs, 1300.0);

    // Right after a fight whoever did not pass has time to read why, and no longer; and what
    // he reads says how soon.
    s.fell(done, "hall");
    let told = |id| s.director.returns_for(&s.zone, id, "hall");
    assert_eq!(told(needs), Some(DOWN_MS / 1000));
    let ordinary = told(done);
    assert!(ordinary > Some(300), "{ordinary:?} s: he calls nobody");
    let secs = s.back_after("hall", 60.0).expect("they come back");
    assert!((secs - DOWN_MS as f32 / 1000.0).abs() < 0.1, "{secs} s");
    // A body on the post keeps them waiting, but not for ever; and what comes stands beside
    // it, not in it (half a unit in each other, both were held there until one of them died).
    for on in [1700.0, 1700.0 - 31.5] {
        s.fell(done, "hall");
        s.stand(done, on);
        let secs = s.back_after("hall", 60.0).expect("they come back");
        assert!((29.0..=31.0).contains(&secs), "{secs} s");
        let foe = s.director.creatures_of(&s.zone, "hall")[0].0;
        let own = |id: EntityId| s.zone.player(id).unwrap().aabb();
        let off = own(foe).gap(&own(done));
        assert!(
            (0.0..=64.0).contains(&off),
            "{off} from whoever is on its post"
        );
    }
}

/// The Antechamber is won and its wash is left (START.md 5): his stage is not passed, and
/// the venomers are not raised over his head while he looks for the shrine. For another who
/// has not fought them they are.
#[test]
fn who_owes_only_the_wash_needs_nobody_again() {
    let mut s = Scene::new(TickRate::COMBAT, &[("venomer", "antechamber", 1500.0)]);
    let room = |encounter: &str, (from, to): (f32, f32)| Room {
        encounter: encounter.into(),
        boxes: vec![Aabb::new(
            Vec3::new(from, -400.0, 0.0),
            Vec3::new(to, 400.0, 256.0),
        )],
    };
    let rooms = vec![
        room("gate", GATE),
        room("antechamber", HALL),
        room("warden", KEEP),
    ];
    s.director.set_rooms(&mut s.zone, rooms);
    let me = s.human(1300.0, K, H);
    s.fell(me, "antechamber");
    assert!(s.director.owes(me, "antechamber"));
    assert_eq!(
        s.director.returns_for(&s.zone, me, "antechamber"),
        Some(600)
    );
    assert_eq!(s.back_after("antechamber", 60.0), None);
    let other = s.human(1250.0, K, H);
    let secs = s.back_after("antechamber", 10.0).expect("they come back");
    assert!((secs - CALL_MS as f32 / 1000.0).abs() < 0.1, "{secs} s");
    assert!(!s.director.owes(other, "antechamber"));
}

/// "No farm" (START.md 5): an hour of somebody who fells the Warden whenever he stands, and
/// beside him one who needs the Warden's stage and never lifts a hand. The Warden falls far
/// more often, and pays no more often than he would have paid the one alone.
#[test]
fn nobody_earns_by_standing_beside_one_who_needs_the_room() {
    let hour = |beside: bool, fight_s: f32| -> (usize, usize) {
        let rate = TickRate::new(10);
        let mut s = Scene::new(rate, &[("warden", "warden", 2500.0)]);
        let by = s.human(2100.0, 0, 0);
        // (Nobody is to die of it: neither is looked for by him.)
        for id in std::iter::once(by).chain(beside.then(|| s.human(2150.0, 0, K))) {
            s.zone.set_unhurt(id, true);
        }
        let warden = s.director.creatures_of(&s.zone, "warden")[0].0;
        s.zone.set_unhurt(warden, true);
        let end = 3600 * rate.hz();
        let mut stood = 0;
        while s.zone.tick < end {
            s.step(&[]);
            if !s.stands("warden") {
                stood = 0;
                continue;
            }
            // He is at him from the moment he stands, a blow a second, and fells him with
            // the last.
            if stood % rate.hz() == 0 {
                s.strike(by, "warden");
            }
            stood += 1;
            if stood as f32 >= fight_s * rate.hz() as f32 {
                s.fell(by, "warden");
            }
        }
        (s.clears("warden"), s.loot())
    };
    let mut often = Vec::new();
    for fight_s in [1.0, 45.0, 150.0] {
        let (alone, with) = (hour(false, fight_s), hour(true, fight_s));
        println!(
            "a fight of {fight_s} s: alone {alone:?} (kills, drops), beside one who needs it {with:?}"
        );
        assert_eq!(alone.0, alone.1, "alone every kill pays");
        assert!(with.0 >= alone.0, "{with:?} against {alone:?}");
        assert!(with.1 <= alone.1, "{with:?} against {alone:?}");
        often.push((with.0, alone.0));
    }
    let (with, alone) = often[0];
    assert!(
        with > 2 * alone,
        "he is called back: {with} times and not {alone}"
    );
}
