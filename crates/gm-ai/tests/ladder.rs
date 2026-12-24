//! The ladder's own rules in the director (START.md 5): whom an encounter's news is for,
//! a step posted more than once, and the player's own hand.

mod common;

use common::{Setup, content, play, report};
use glam::Vec3;
use gm_ai::director::{CreatureSpawn, Director, DirectorEvent, EncounterState, encounter_base};
use gm_core::build::Sheet;
use gm_core::collide::BoxWorld;
use gm_core::sim::{Driver, HitKind, Spawn, Zone, ZoneEvent};
use gm_core::vocab::EntityId;

fn post(creature: &str, encounter: &str, x: f32) -> CreatureSpawn {
    CreatureSpawn {
        creature: creature.into(),
        encounter: encounter.into(),
        origin: Vec3::new(x, 0.0, 24.0),
        yaw: 180.0,
    }
}

fn hit(attacker: EntityId, target: EntityId) -> ZoneEvent {
    ZoneEvent::Hit {
        attacker,
        target,
        amount: 3,
        kind: HitKind::Melee,
        absorbed: 0,
        at: Vec3::ZERO,
        matchup: None,
    }
}

/// Who was told what of which encounter, in this step's events.
fn told(director: &Director) -> Vec<(String, EntityId, EncounterState)> {
    director
        .events
        .iter()
        .filter_map(|e| match e {
            DirectorEvent::Told { name, human, state } => Some((name.clone(), *human, *state)),
            _ => None,
        })
        .collect()
}

/// The live town, 2026-12-24: a newcomer in the gateway read "yard: engaged", "yard:
/// reset" and "yard#2: engaged" while others fought. An encounter's news is for the
/// parties on its ledger; a dummy's encounter has none for anybody.
#[test]
fn an_encounters_news_is_for_who_fights_it() {
    let pack = content();
    let world = BoxWorld::floor();
    let at = Vec3::new(0.0, 0.0, 24.0);
    let spawn = Spawn {
        origin: at,
        yaw: 0.0,
        team: 1,
    };
    let mut zone = Zone::new(common::RATE, 1, vec![spawn], pack.clone());
    let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 1);
    let mut body = |y: f32| zone.add_body(sheet.clone(), at + Vec3::Y * y, 0.0, Driver::Mind);
    // The fighter, and a newcomer who stands beside it and does nothing.
    let (fighter, newcomer) = (body(0.0), body(64.0));
    let posts = [
        post("dummy", "dummy", 200.0),
        post("yard_master", "yard#2", 2000.0),
    ];
    let mut director = Director::new(&mut zone, &world, "town", &[at], &posts, 1);
    director.events.clear();
    let dummy = director.creatures_of(&zone, "dummy")[0].0;
    let master = director.creatures_of(&zone, "yard#2")[0].0;

    // A dummy struck: its encounter engages for the books, and nobody is told.
    director.post_step(&mut zone, &world, &[hit(fighter, dummy)]);
    assert!(
        director.ledger("dummy").is_some(),
        "the dummy's ledger runs"
    );
    assert_eq!(told(&director), []);
    for e in &director.events {
        if let DirectorEvent::Encounter { name, tell, .. } = e {
            assert!(tell.is_empty(), "{name}: {tell:?}");
        }
    }
    director.events.clear();

    // The master struck: the one who struck him is told, once; the newcomer is not.
    director.post_step(&mut zone, &world, &[hit(fighter, master)]);
    assert_eq!(
        told(&director),
        [("yard#2".to_string(), fighter, EncounterState::Engaged)]
    );
    director.events.clear();
    director.post_step(&mut zone, &world, &[hit(fighter, master)]);
    assert_eq!(told(&director), [], "told once; the newcomer is {newcomer}");
    // What a client reads of it is the step's name, never the post's number.
    assert_eq!(encounter_base("yard#2"), "yard");
    assert_eq!(encounter_base("yard"), "yard");
}

/// START.md 5: the Yard posts three masters so that newcomers do not queue, and any of
/// them is the trial `yard`. A newcomer alone has all the damage and the last blow.
#[test]
fn a_second_master_counts_for_the_yard() {
    let world = BoxWorld::floor();
    let o = play(&Setup {
        world: &world,
        map: "town",
        spawn: Vec3::new(0.0, 0.0, 24.0),
        yaw: 0.0,
        posts: vec![post("yard_master", "yard#2", 500.0)],
        squad: &[],
        commander: "body:soldier",
        fights: true,
        stands: false,
        manner: Default::default(),
        seed: 3,
        max_secs: 120,
        boss_health: None,
        tune: None,
        split: true,
        verbose: std::env::var("GM_VERBOSE").is_ok(),
        ally: None,
        shrines: Vec::new(),
        silent: false,
        late_ms: 0,
    });
    report("yard#2", &o);
    assert!(o.cleared_in("yard#2").is_some(), "the master stands");
    assert!(o.passed("yard"), "{:?}", o.trials);
    let (_, standing) = &o.standings[0];
    assert_eq!((standing.damage, standing.own), (1000, 1000));
    assert!(standing.last_blow);
}
