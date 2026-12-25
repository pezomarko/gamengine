//! A line holds everybody in the fight, a room keeps its own, and whoever has beaten a boss
//! walks on in peace (START.md 5; COMPANIONS.md 9.3 to 9.5): what a new player met on the
//! morning of 2026-12-25, on a scene of three rooms. There the Warden and the whole squad had
//! gone past him into the room behind his line and fought on inside it, and struck him
//! through it (B-18); a chase up the stairs had begun his fight again from nothing (B-19); and
//! the Warden had stood up on his way to the altar and killed him (B-29).

mod common;

use std::path::Path;

use common::rooms::{CAMP, G, GATE, H, HALL, K, KEEP, Scene, at, room};
use common::{MAPS, content, rooms_of, set_order, set_rooms, starter};
use glam::Vec3;
use gm_ai::director::{DirectorEvent, QUIET_MS};
use gm_ai::{EncounterState, Room};
use gm_core::collide::Aabb;
use gm_core::sim::{Input, ZoneEvent, buttons};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

/// The scene with one creature, whose room ends where the next begins: with nothing between
/// the two its own edge is the line.
fn side_by_side(creature: &str, x: f32) -> Scene {
    let mut s = Scene::new(TickRate::COMBAT, &[(creature, "gate", x)]);
    let rooms = vec![
        room("gate", (400.0, HALL.0)),
        room("hall", HALL),
        room("warden", KEEP),
    ];
    s.director.set_rooms(&mut s.zone, rooms);
    s
}

fn foe(s: &Scene, encounter: &str) -> EntityId {
    s.director.creatures_of(&s.zone, encounter)[0].0
}

/// How far a body has its box over the edge at `x` (less than nothing: it is not).
fn over(s: &Scene, id: EntityId, x: f32) -> f32 {
    s.zone.player(id).unwrap().aabb().maxs.x - x
}

/// Whether one of the two has struck the other lately.
fn struck(s: &Scene, a: EntityId, b: EntityId) -> bool {
    s.events.iter().any(|e| {
        matches!(e, ZoneEvent::Hit { attacker, target, .. }
            if (*attacker, *target) == (a, b) || (*attacker, *target) == (b, a))
    })
}

/// B-18: he stands at the line with his squad, and the creature that fights him comes to him
/// there. Nobody of them all goes past it.
#[test]
fn a_line_that_is_shut_to_a_player_is_shut_to_his_whole_fight() {
    let mut s = side_by_side("warden", 900.0);
    let he = s.human(HALL.0 - 17.0, H | K, G);
    s.zone.set_unhurt(he, true);
    let warden = foe(&s, "gate");
    s.zone.set_unhurt(warden, true);
    let squad = s.squad(he);
    let (mut furthest, mut nearest) = (f32::MIN, f32::MAX);
    for _ in 0..60 {
        s.run(0.5, &[]);
        for id in squad.iter().copied().chain([warden]) {
            if s.zone.player(id).unwrap().alive {
                furthest = furthest.max(over(&s, id, HALL.0));
            }
        }
        nearest = nearest.min((s.x(warden) - s.x(he)).abs());
    }
    assert!(nearest < 160.0, "the Warden came to him: {nearest}");
    assert!(furthest <= 1.0, "{furthest} units past the line");
}

/// Its own legs do not take a creature out of its room, whatever it fights: with nobody left
/// in there it stands at the mouth; and once somebody is, it turns to him. A shove takes it
/// out, and it walks back.
#[test]
fn a_creature_keeps_to_its_room_and_the_fight_goes_on() {
    let mut s = Scene::new(TickRate::COMBAT, &[("warden", "gate", 900.0)]);
    let warden = foe(&s, "gate");
    s.zone.set_unhurt(warden, true);
    let he = s.human(700.0, 0, 0);
    let other = s.human(1100.0, 0, 0);
    for id in [he, other] {
        s.zone.set_unhurt(id, true);
    }
    // The other one is the one he hates, and stands on the stairs, out of his reach.
    s.settle(vec![ZoneEvent::Hit {
        attacker: other,
        target: warden,
        amount: 400,
        kind: gm_core::sim::HitKind::Melee,
        absorbed: 0,
        at: Vec3::ZERO,
        matchup: None,
    }]);
    s.run(8.0, &[]);
    assert!(s.x(warden) < GATE.1, "he left: {}", s.x(warden));
    assert_eq!(
        s.director.creature_target(warden),
        Some(he),
        "who is in there"
    );
    // Everybody gone from the room: he waits at its mouth, and is not whole again for a
    // while; then he is, and it is told.
    s.stand(he, 1150.0);
    s.news.clear();
    s.run(QUIET_MS as f32 / 1000.0 - 2.0, &[]);
    assert!(s.x(warden) < GATE.1 && s.director.encounter_engaged("gate"));
    // Shoved out, he walks back.
    s.stand(warden, 1080.0);
    s.run(1.5, &[]);
    assert!(s.x(warden) < GATE.1, "still out: {}", s.x(warden));
}

/// One that is posted outside the room its stage is named after keeps to none: the Yard's
/// masters stand beside the practice ground, and were pinned to their posts by an earlier
/// draft of this.
#[test]
fn a_creature_posted_outside_its_stages_room_goes_where_its_fight_is() {
    let mut s = Scene::new(TickRate::COMBAT, &[("cutthroat", "gate", GATE.1 + 100.0)]);
    let thug = foe(&s, "gate");
    let he = s.human(GATE.1 + 400.0, 0, 0);
    for id in [thug, he] {
        s.zone.set_unhurt(id, true);
    }
    s.strike(he, "gate");
    s.run(3.0, &[]);
    let gap = (s.x(thug) - s.x(he)).abs();
    assert!(gap < 200.0, "{gap} units from him, 300 at first");
}

/// B-19: fifteen seconds without a blow threw the fight away, with the player in the room.
#[test]
fn a_fight_does_not_begin_again_over_somebody_who_stands_in_it() {
    let mut s = Scene::new(TickRate::COMBAT, &[("warden", "gate", 900.0)]);
    let warden = foe(&s, "gate");
    let he = s.human(600.0, H | K, G);
    s.strike(he, "gate");
    // (Nobody can hurt anybody from here on: not a blow is counted.)
    for id in [he, warden] {
        s.zone.set_unhurt(id, true);
    }
    let resets = |s: &Scene| {
        let reset = |e: &&DirectorEvent| {
            matches!(
                e,
                DirectorEvent::Encounter {
                    state: EncounterState::Reset,
                    ..
                }
            )
        };
        s.news.iter().filter(reset).count()
    };
    s.run(3.0 * QUIET_MS as f32 / 1000.0, &[]);
    assert_eq!(resets(&s), 0, "with him in the room");
    assert!(s.director.ledger("gate").unwrap().is_participant(he));
    // He leaves it: after a while with no blow the Warden is whole again, and he is told.
    s.stand(he, -200.0);
    s.run(QUIET_MS as f32 / 1000.0 - 1.0, &[]);
    assert_eq!(resets(&s), 0, "at once");
    s.run(2.0, &[]);
    assert_eq!(resets(&s), 1);
    let told = |e: &DirectorEvent| {
        matches!(e, DirectorEvent::Encounter { state: EncounterState::Reset, tell, .. }
            if tell == &[he])
    };
    assert!(s.news.iter().any(told), "{:?}", s.news);
}

/// Two at different stages in one fight: the line is shut to the one and open to the other.
/// It holds the creature for the sake of the one; who goes beyond it is out of the fight,
/// both ways, and in it again when he comes back. With the one gone nothing holds it.
#[test]
fn a_line_shut_to_one_of_two_holds_the_creature_for_both() {
    let mut s = side_by_side("cutthroat", 1000.0);
    let thug = foe(&s, "gate");
    s.zone.set_unhurt(thug, true);
    let held = s.human(1000.0, H | K, G);
    let free = s.human(1100.0, K, H);
    s.zone.set_party(free, held);
    for id in [held, free] {
        s.zone.set_unhurt(id, true);
    }
    s.strike(held, "gate");
    s.strike(free, "gate");
    s.run(2.0, &[]);
    // He steps over the line, right behind it, and strikes from there.
    s.stand(free, HALL.0 + 20.0);
    s.stand(thug, HALL.0 - 20.0);
    s.run(0.2, &[]);
    s.events.clear();
    let strike = Input {
        buttons: buttons::PRIMARY,
        yaw: 180.0,
        ..Input::default()
    };
    for _ in 0..5 {
        s.step(&[(free, strike)]);
        s.stand(thug, HALL.0 - 20.0);
        s.run(0.6, &[]);
    }
    assert!(!struck(&s, thug, free), "nothing lands across the line");
    let shut = |e: &ZoneEvent| matches!(e, ZoneEvent::Shut { attacker, .. } if *attacker == free);
    assert!(
        s.events.iter().any(shut),
        "a blow that lands for nothing says so"
    );
    assert_ne!(s.director.creature_target(thug), Some(free));
    assert!(over(&s, thug, HALL.0) <= 1.0);
    // Back on this side he is somebody again.
    s.stand(held, 500.0);
    s.stand(free, HALL.0 - 60.0);
    s.run(0.5, &[]);
    s.strike(free, "gate");
    s.run(1.0, &[]);
    assert_eq!(s.director.creature_target(thug), Some(free));
    // The one it was held for leaves the dungeon: the line is nobody's in this fight.
    let to_the_hall = |s: &Scene| {
        let wards = &s.zone.player(thug).unwrap().wards;
        wards.iter().any(|w| w.mins.x == HALL.0)
    };
    assert!(to_the_hall(&s));
    s.director.human_left(&mut s.zone, held);
    s.zone.remove_player(held);
    s.run(0.5, &[]);
    assert!(!to_the_hall(&s));
}

/// Somebody of the fight is beyond the line already when it becomes one: he walks out of it,
/// and does not get back in. A companion to its commander, a creature to its room.
#[test]
fn who_is_beyond_a_line_when_it_shuts_walks_out_of_it() {
    let mut s = side_by_side("warden", 900.0);
    let he = s.human(HALL.0 - 40.0, 0, 0);
    s.zone.set_unhurt(he, true);
    let squad = s.squad(he);
    let warden = foe(&s, "gate");
    s.zone.set_unhurt(warden, true);
    s.run(1.0, &[]);
    for id in squad.iter().copied().chain([warden]) {
        s.stand(id, HALL.0 + 120.0);
    }
    s.director.set_order(&mut s.zone, he, H | K, G);
    s.run(6.0, &[]);
    for id in squad.iter().copied().chain([warden]) {
        assert!(over(&s, id, HALL.0) <= 1.0, "{id} at {}", s.x(id));
    }
}

/// A creature pulled to the line by somebody who then steps back goes after him, and home
/// when he is gone.
#[test]
fn a_creature_at_the_line_follows_who_steps_back_from_it() {
    let mut s = side_by_side("shieldbearer", 900.0);
    let bearer = foe(&s, "gate");
    let he = s.human(HALL.0 - 17.0, H | K, G);
    for id in [bearer, he] {
        s.zone.set_unhurt(id, true);
    }
    s.strike(he, "gate");
    s.run(5.0, &[]);
    assert!(s.x(bearer) > 1040.0, "it came to the line: {}", s.x(bearer));
    let back = Input {
        forward: -1.0,
        ..Input::default()
    };
    s.run(2.0, &[(he, back)]);
    s.run(3.0, &[]);
    let gap = (s.x(bearer) - s.x(he)).abs();
    assert!(gap < 120.0, "{gap} units from him");
    s.stand(he, CAMP.x);
    s.run(QUIET_MS as f32 / 1000.0 + 6.0, &[]);
    assert!((s.x(bearer) - 900.0).abs() < 30.0, "home: {}", s.x(bearer));
}

/// The Warden in the last room, a passage and the altar's room behind it.
fn a_wardens_end(rate: TickRate) -> (Scene, u32, u32) {
    let posts = &[("warden", "warden", 2500.0)];
    let mut s = Scene::new(rate, posts);
    let altar = Room {
        encounter: String::new(),
        boxes: vec![Aabb::new(
            Vec3::new(3300.0, -400.0, 0.0),
            Vec3::new(3900.0, 400.0, 256.0),
        )],
        stage: "rite".into(),
    };
    let rooms = vec![room("gate", GATE), room("warden", KEEP), altar];
    s.director.set_rooms(&mut s.zone, rooms);
    (s, 2, 4)
}

fn passed(upto: &str) -> Vec<String> {
    let all = ["arrival", "yard", "gate", "hall", "antechamber", "warden"];
    let n = all.iter().position(|t| *t == upto).unwrap();
    all[..=n].iter().map(|t| t.to_string()).collect()
}

/// B-29: he has beaten the Warden and takes his time over the altar. In his own time the
/// Warden does not stand up while he is by; for somebody who still needs him he does, and
/// leaves the victor, his squad and what he does alone until he strikes him.
#[test]
fn who_has_beaten_the_warden_walks_to_the_altar_in_peace() {
    let mut s = a_wardens_end(TickRate::new(20)).0;
    let victor = s.human(2300.0, 0, 0);
    s.fell(victor, "warden");
    s.director.set_passed(victor, &passed("warden"));
    let squad = s.squad(victor);
    // Eleven minutes in the chamber, in the passage and before the altar: he stays down.
    for x in [2300.0, 3150.0, 3600.0] {
        s.stand(victor, x);
        assert_eq!(
            s.back_after("warden", 220.0),
            None,
            "he stood up with him at {x}"
        );
    }
    // Bound, he has nothing left to do there, and waits for him like anybody else; or gone
    // back to the camp: the Warden's own time has come long ago.
    let mut bound = passed("warden");
    bound.push("rite".into());
    s.director.set_passed(victor, &bound);
    assert!(s.back_after("warden", 5.0).is_some());
    // He comes back: the Warden sees him and his, and lets them pass.
    let warden = foe(&s, "warden");
    for id in squad.iter().copied().chain([victor]) {
        s.stand(id, 2350.0);
    }
    s.run(10.0, &[]);
    assert_eq!(s.director.creature_target(warden), None);
    assert!(!s.director.encounter_engaged("warden"));
    // He dies on another way down and gets up at the camp: it is the same to the Warden. So it
    // is when he has left and comes back, as the hub reads his journey then.
    s.zone.player_mut(victor).unwrap().alive = false;
    s.run(1.0, &[]);
    s.zone.revive(victor, at(CAMP.x), 0.0, false);
    s.stand(victor, 2400.0);
    s.run(6.0, &[]);
    assert_eq!(s.director.creature_target(warden), None);
    s.director.human_left(&mut s.zone, victor);
    s.zone.remove_player(victor);
    let victor = s.human(2400.0, 0, 0);
    s.director.set_passed(victor, &passed("warden"));
    let squad = s.squad(victor);
    s.run(6.0, &[]);
    assert_eq!(s.director.creature_target(warden), None);
    assert!(!s.director.encounter_engaged("warden"));
    for id in squad {
        assert!(s.zone.player(id).unwrap().alive);
    }
    // He strikes him: then he has a fight, and his squad with him.
    s.strike(victor, "warden");
    s.run(1.0, &[]);
    assert_eq!(s.director.creature_target(warden), Some(victor));
}

/// The same with a second one who still needs the Warden, of his party: he comes in while
/// the victor is in the room, and has his fight.
#[test]
fn a_victor_is_not_drawn_into_the_fight_of_one_who_needs_it() {
    let (mut s, chamber, altar) = a_wardens_end(TickRate::COMBAT);
    let victor = s.human(2700.0, 0, 0);
    s.fell(victor, "warden");
    s.director.set_passed(victor, &passed("warden"));
    let squad = s.squad(victor);
    s.run(30.0, &[]);
    let needs = s.human(2250.0, altar, chamber);
    s.zone.set_unhurt(needs, true);
    s.director.set_passed(needs, &passed("antechamber"));
    s.zone.set_party(needs, victor);
    let secs = s.back_after("warden", 10.0).expect("he is called back");
    assert!(secs < 6.0, "{secs} s");
    let warden = foe(&s, "warden");
    s.zone.set_unhurt(warden, true);
    s.strike(needs, "warden");
    s.events.clear();
    s.run(12.0, &[]);
    assert_eq!(s.director.creature_target(warden), Some(needs));
    for id in squad.iter().copied().chain([victor]) {
        let his = |e: &ZoneEvent| matches!(e, ZoneEvent::Hit { attacker, .. } if *attacker == id);
        assert!(!s.events.iter().any(his), "{id} is in it");
    }
    let mended = |e: &ZoneEvent| {
        matches!(e, ZoneEvent::Healed { source, target, .. }
            if squad.contains(source) && *target == needs)
    };
    assert!(!s.events.iter().any(mended), "his healer is in it");
    // It is not his by what he does for the other, nor by a blow that was meant for her: he
    // may begin the rite beside it.
    let mended = ZoneEvent::Healed {
        source: victor,
        target: needs,
        amount: 20,
    };
    let stray = ZoneEvent::Hit {
        attacker: warden,
        target: victor,
        amount: 3,
        kind: gm_core::sim::HitKind::Area,
        absorbed: 0,
        at: Vec3::ZERO,
        matchup: None,
    };
    s.settle(vec![mended, stray]);
    s.run(3.0, &[]);
    assert_eq!(s.director.creature_target(warden), Some(needs));
    assert!(!s.director.in_a_fight_of_its_own(victor));
    assert!(s.director.in_a_fight_of_its_own(needs));
    // He joins it.
    s.strike(victor, "warden");
    assert!(s.director.in_a_fight_of_its_own(victor));
    s.run(8.0, &[]);
    let helps = |e: &ZoneEvent| {
        matches!(e, ZoneEvent::Hit { attacker, target, .. }
            if squad.contains(attacker) && *target == warden)
            || matches!(e, ZoneEvent::Shut { .. })
    };
    let sent = squad
        .iter()
        .any(|&id| (s.x(id) - s.x(warden)).abs() < 200.0);
    assert!(
        sent || s.events.iter().any(helps),
        "his squad goes with him"
    );
}

/// What was seen of the Warden's fight by one who ran from it to the altar room's edge.
#[derive(Debug, Default)]
struct Seen {
    /// Seconds (summed over them) that he and the squad's living ones stood beyond the line.
    warden_beyond: f32,
    squad_beyond: f32,
    /// Blows that landed across it, either way.
    across: u32,
    resets: u32,
    /// Seconds a second blow or none was taken by anybody: how long the fight stood still.
    still: f32,
    alive: bool,
}

/// B-18 on the dungeon itself: a new character of `body` with the lent squad, whose stage is
/// the Warden, strikes him, runs to the altar room's edge and waits there for 45 s.
fn at_the_altars_mouth(body: &str, seed: u64) -> Seen {
    let world = gm_bsp::Bsp::load(&Path::new(MAPS).join("dungeon.bsp")).expect("dungeon built");
    let (rate, pack) = (TickRate::COMBAT, content());
    let rooms = rooms_of("dungeon", &pack);
    let of = |place: &str| {
        rooms
            .iter()
            .find(|r| r.place == place)
            .expect("a room")
            .boxes[0]
    };
    let (chamber, altar) = (of("warden"), of("altar_room"));
    let goals = world.goals();
    let goal = |key: &str| goals.iter().find(|g| g.key == key).expect("a goal").origin;
    let posts: Vec<gm_ai::director::CreatureSpawn> = world
        .creature_posts()
        .into_iter()
        .filter(|p| p.encounter == "warden")
        .map(|p| gm_ai::director::CreatureSpawn {
            creature: p.creature,
            encounter: p.encounter,
            origin: p.origin,
            yaw: p.yaw,
        })
        .collect();
    let spawn = goal("antechamber") + Vec3::Z * 32.0;
    let spawns = vec![gm_core::sim::Spawn {
        origin: spawn,
        yaw: 270.0,
        team: 1,
    }];
    let mut zone = gm_core::sim::Zone::new(rate, seed, spawns, pack.clone());
    let trials = ["arrival", "yard", "gate", "hall", "antechamber"].map(String::from);
    let (build, worn) = starter(&pack, body, &trials);
    let sheet = gm_core::build::Sheet::wearing(build, worn.clone(), &pack, 1);
    let he = zone.add_body(sheet, spawn, 270.0, gm_core::sim::Driver::Mind);
    zone.set_worn(he, worn);
    let mut director =
        gm_ai::director::Director::new(&mut zone, &world, "dungeon", &[spawn], &posts, seed);
    set_rooms(&mut director, &mut zone, &rooms);
    director.set_passed(he, &trials);
    set_order(&mut director, &mut zone, &rooms, he, &trials);
    for preset in ["ironclad", "mender", "frostweaver"] {
        let spec = gm_ai::director::CompanionSpec {
            name: preset.into(),
            build: pack.build(preset).unwrap().clone(),
            recruit: true,
            hire: None,
        };
        director.add_companion(&mut zone, &world, he, spec).unwrap();
    }
    let warden = director.creatures_of(&zone, "warden")[0].0;
    // They stand at the altar room's edge, he in their middle, and the Warden comes out of
    // his chamber's mouth.
    let standing = |x: f32, y: f32| {
        use gm_core::trace::CollisionWorld;
        let hull = gm_core::trace::Hull::Player;
        let above = Vec3::new(x, y, altar.maxs.z - 64.0);
        world.trace(hull, above, above - Vec3::Z * 400.0).end
    };
    let (middle, edge) = (altar.center().x, altar.maxs.y + 17.0);
    let ids: Vec<EntityId> = director.squad(he).iter().map(|m| m.id).collect();
    let beside = [(-48.0, 0.0), (48.0, 0.0), (0.0, 48.0), (0.0, 0.0)];
    for (id, (x, y)) in ids.iter().copied().chain([he]).zip(beside) {
        zone.player_mut(id).unwrap().mover.mv.origin = standing(middle + x, edge + y);
    }
    let mouth = standing(middle, chamber.mins.y + 40.0);
    zone.player_mut(warden).unwrap().mover.mv.origin = mouth;
    // The first blow is his; then he runs.
    let opens = [ZoneEvent::Hit {
        attacker: he,
        target: warden,
        amount: 5,
        kind: gm_core::sim::HitKind::Melee,
        absorbed: 0,
        at: Vec3::ZERO,
        matchup: None,
    }];
    director.post_step(&mut zone, &world, &opens);
    let mut way = gm_ai::Navigator::default();
    let (mut seen, hz) = (Seen::default(), rate.hz());
    let dt = 1.0 / hz as f32;
    let mut last_blow = 0;
    let mut turned = false;
    for t in 0..50 * hz {
        let me = zone.player(he).unwrap().mover.mv.origin;
        let to = goal("rite");
        let steer = way.steer(&director.nav, &world, me, to, 12.0, zone.tick, hz);
        let to = steer.toward - me;
        let run = Input {
            yaw: to.y.atan2(to.x).to_degrees(),
            forward: 1.0,
            ..Input::default()
        };
        // At the line he turns round to see who comes, and waits.
        let held = zone.player(he).unwrap().aabb().gap(&altar) <= 2.0;
        turned |= held;
        let waits = Input {
            yaw: 90.0,
            ..Input::default()
        };
        zone.drive(he, if turned { waits } else { run });
        director.pre_step(&mut zone, &world);
        zone.step(&world);
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        let beyond = |zone: &gm_core::sim::Zone, id: EntityId| {
            let p = zone.player(id).filter(|p| p.alive);
            p.is_some_and(|p| p.aabb().gap(&altar) < -1.0)
        };
        for e in &events {
            if let ZoneEvent::Hit {
                attacker,
                target,
                amount,
                ..
            } = e
            {
                last_blow = if *amount > 0 { t } else { last_blow };
                let side = beyond(&zone, *attacker) != beyond(&zone, *target);
                seen.across += u32::from(side && *amount > 0);
            }
        }
        director.post_step(&mut zone, &world, &events);
        let again = director.events.drain(..).filter(|e| {
            matches!(
                e,
                DirectorEvent::Encounter {
                    state: EncounterState::Reset,
                    ..
                }
            )
        });
        seen.resets += again.count() as u32;
        seen.warden_beyond += if beyond(&zone, warden) { dt } else { 0.0 };
        let of_them = ids.iter().filter(|id| beyond(&zone, **id)).count();
        seen.squad_beyond += of_them as f32 * dt;
        seen.still = seen.still.max((t - last_blow) as f32 * dt);
    }
    seen.alive = zone.player(he).unwrap().alive;
    seen
}

/// The same, many times: nobody of the fight beyond the line, and no blow across it.
/// (`GM_SEEDS`: how many runs a body; the table is the proof before and after.)
#[test]
fn at_the_altars_mouth_the_wardens_fight_stays_on_this_side() {
    let seeds = std::env::var("GM_SEEDS").map_or(2, |v| v.parse().unwrap());
    let mut wrong = Vec::new();
    for body in ["soldier", "huntress", "elder"] {
        let runs: Vec<Seen> = (1..=seeds).map(|s| at_the_altars_mouth(body, s)).collect();
        let with = |f: &dyn Fn(&Seen) -> bool| runs.iter().filter(|r| f(r)).count();
        let sum = |f: &dyn Fn(&Seen) -> f32| runs.iter().map(f).sum::<f32>();
        println!(
            "{body}: {} runs | the Warden beyond the line in {} ({:.0} s) | the squad in {} ({:.0} s) | blows across {} | begun again {} | he lives {}",
            runs.len(),
            with(&|r| r.warden_beyond > 0.0),
            sum(&|r| r.warden_beyond),
            with(&|r| r.squad_beyond > 0.0),
            sum(&|r| r.squad_beyond),
            sum(&|r| r.across as f32),
            sum(&|r| r.resets as f32),
            with(&|r| r.alive),
        );
        if with(&|r| r.warden_beyond + r.squad_beyond + r.across as f32 > 0.0) > 0 {
            wrong.push(body);
        }
    }
    assert!(wrong.is_empty(), "past the line: {wrong:?}");
}
