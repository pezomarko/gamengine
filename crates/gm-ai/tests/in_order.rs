//! The dungeon is walked in order (START.md 5, "In order"), on a scene of its own: a
//! corridor of three rooms after a camp. Who is shut out of a room, what its creatures and
//! he are to each other, when a room that is down stands again for somebody who needs it,
//! and that nobody earns anything by that.

mod common;

use common::rooms::{G, GATE, H, HALL, K, KEEP, Scene, forward, room};
use gm_ai::director::DirectorEvent;
use gm_core::sim::{Input, ZoneEvent, buttons};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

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
    // Two of one party: the one ahead fights in the Hall, the other is held at its edge.
    let held = s.human(HALL.0 - 60.0, H | K, G);
    let ahead = s.human(HALL.0 + 100.0, K, H);
    s.zone.set_party(ahead, held);
    let (stay, go) = (s.squad(held), s.squad(ahead));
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

/// The Antechamber is won and its wash is left (START.md 5): his stage is not passed, and
/// nobody is raised over his head while he looks for the shrine: in a raid nothing stands
/// up by itself (START.md 5, "Doors"; the dungeon's creatures have no return of their own).
#[test]
fn who_owes_only_the_wash_is_owed_it_and_nothing_stands_up() {
    let mut s = Scene::new(TickRate::COMBAT, &[("venomer", "antechamber", 1500.0)]);
    let rooms = vec![
        room("gate", GATE),
        room("antechamber", HALL),
        room("warden", KEEP),
    ];
    s.director.set_rooms(&mut s.zone, rooms);
    let me = s.human(1300.0, K, H);
    let venomer = s.director.creatures_of(&s.zone, "antechamber")[0].0;
    common::poison(&mut s.zone, me, venomer);
    s.fell(me, "antechamber");
    assert!(s.director.owes(me, "antechamber"));
    assert_eq!(s.director.returns_for(&s.zone, me, "antechamber"), None);
    assert_eq!(s.back_after("antechamber", 60.0), None);
    assert!(s.director.returning(&s.zone).is_empty());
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
