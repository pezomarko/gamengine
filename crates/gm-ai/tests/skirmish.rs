//! Minds against minds on a bare floor (COMPANIONS.md 4, 8–11): a commander with a squad
//! against the Warden alone, on open ground. The dungeon test repeats it on the real map;
//! this one keeps the fight itself measurable without walls in the way.

mod common;

use common::{Outcome, Setup, play, report};
use glam::Vec3;
use gm_ai::director::CreatureSpawn;
use gm_core::collide::BoxWorld;

/// A hall 2,400 by 1,600 with walls, the party at the west end, the Warden at the east.
fn hall() -> BoxWorld {
    let mut w = BoxWorld::floor();
    w.push(
        Vec3::new(-1216.0, -816.0, 0.0),
        Vec3::new(-1200.0, 816.0, 300.0),
    );
    w.push(
        Vec3::new(1200.0, -816.0, 0.0),
        Vec3::new(1216.0, 816.0, 300.0),
    );
    w.push(
        Vec3::new(-1216.0, -816.0, 0.0),
        Vec3::new(1216.0, -800.0, 300.0),
    );
    w.push(
        Vec3::new(-1216.0, 800.0, 0.0),
        Vec3::new(1216.0, 816.0, 300.0),
    );
    w
}

fn run(squad: &[&str], commander: &str, fights: bool, seed: u64) -> Outcome {
    let world = hall();
    play(&Setup {
        world: &world,
        fixtures: &[],
        map: "dungeon",
        spawn: Vec3::new(-900.0, 0.0, 24.0),
        yaw: 0.0,
        posts: vec![CreatureSpawn {
            creature: "warden".into(),
            encounter: "warden".into(),
            origin: Vec3::new(700.0, 0.0, 24.0),
            yaw: 180.0,
        }],
        squad,
        commander,
        fights,
        stands: false,
        manner: Default::default(),
        seed,
        // Six minutes: the fighting leader's squad kills the Warden in 258–300 s on the
        // reference machine (one seed of three ran out at 300 before and after the gear
        // work of 2026-10-16, GEAR.md), and the sum of a fight's floats differs from one
        // machine to the next, so a cap at 300 flipped seeds on the shared runner. The
        // squads that must not clear are at 9,000–15,000 of the Warden's health at 300 s.
        max_secs: 360,
        boss_health: std::env::var("GM_BOSS_HEALTH")
            .ok()
            .and_then(|v| v.parse().ok()),
        tune: None,
        split: true,
        verbose: std::env::var("GM_VERBOSE").is_ok(),
        ally: None,
        shrines: Vec::new(),
        silent: false,
        late_ms: 0,
        land: None,
        bound: false,
        kits: 0,
    })
}

const REFERENCE: [&str; 3] = ["ironclad", "mender", "frostweaver"];

#[test]
fn the_reference_squad_kills_the_warden_on_open_ground() {
    let seeds: Vec<u64> = match std::env::var("GM_SEED").ok().and_then(|v| v.parse().ok()) {
        Some(seed) => vec![seed],
        None => (1..=6).collect(),
    };
    for &seed in &seeds {
        let o = run(&REFERENCE, "blade", false, seed);
        report(&format!("reference seed {seed}"), &o);
        let secs = o
            .cleared_in("warden")
            .unwrap_or_else(|| panic!("seed {seed}: the Warden has {} health", o.boss_health));
        assert!((45..=300).contains(&secs), "seed {seed}: {secs} s");
        assert!(
            o.party_deaths <= 1,
            "seed {seed}: {} deaths",
            o.party_deaths
        );
        assert!(o.passed("warden_leader"), "seed {seed}: {:?}", o.trials);
        assert_eq!(o.orders, 1, "seed {seed}: one order was enough");
    }
}

#[test]
fn other_squads_and_other_leaders() {
    // A leader who fights beside the squad, and an infiltrator leading the reference
    // squad: both clear. (Until MATRIX.md v2 the second was a squad of shades around one:
    // the shade's shadow dart was its 2× into the Warden's stone; with a dagger and a
    // knife, slash into plate at the Warden's armour is a quarter of a blow and two
    // shades beside the tank and the healer take 330–480 s, and the Warden at twice a
    // player's blows kills them first in two seeds of three. That is the matrix.)
    for (label, squad, commander, fights) in [
        ("fighting leader", REFERENCE, "blade", true),
        ("shade leader", REFERENCE, "shade", false),
    ] {
        let mut kills = 0;
        for seed in 1..=3 {
            let o = run(&squad, commander, fights, seed);
            report(&format!("{label} seed {seed}"), &o);
            if o.cleared_in("warden").is_some() {
                kills += 1;
            }
        }
        assert!(kills >= 2, "{label}: {kills} kills of 3");
    }
    // No tank and no healer: no kill. With a tank and no healer hardly ever: 3 seeds of the
    // first 24, after 2 to 9 deaths, before a body's run followed its agility twice as much
    // (MATRIX.md 6, 2026-12-27) and 3 of them since; seed 3 is one of today's.
    for (label, squad, most) in [
        ("no healer", ["ironclad", "blade", "frostweaver"], 1),
        ("three blades", ["blade", "blade", "blade"], 0),
    ] {
        let mut kills = 0;
        for seed in 1..=3 {
            let o = run(&squad, "blade", false, seed);
            report(&format!("{label} seed {seed}"), &o);
            kills += o.cleared_in("warden").is_some() as u32;
        }
        assert!(kills <= most, "{label}: {kills} kills of 3");
    }
}
