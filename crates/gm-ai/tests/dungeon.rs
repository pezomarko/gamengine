//! Phase 7 acceptance, step 1 (COMPANIONS.md 14): on the real tutorial dungeon, a lone
//! player with three companions clears the ladder's steps (SKILLS.md 5) and the Warden,
//! without a network. The same run goes over the protocol in `gm-server/tests/dungeon.rs`.

mod common;

use std::path::Path;

use common::{MAPS, Outcome, Setup, play, report};
use glam::Vec3;
use gm_ai::director::CreatureSpawn;
use gm_bsp::Bsp;
use gm_core::build::ContentPack;

const REFERENCE: [&str; 3] = ["ironclad", "mender", "frostweaver"];

fn dungeon() -> (Bsp, Vec3, f32, Vec<CreatureSpawn>) {
    let bsp = Bsp::load(&Path::new(MAPS).join("dungeon.bsp")).expect("dungeon built");
    let start = bsp
        .entities
        .iter()
        .find(|e| e.classname() == "info_player_start")
        .expect("a start");
    let (spawn, yaw) = (start.origin().unwrap(), start.f32("angle").unwrap_or(0.0));
    let posts = bsp
        .creature_posts()
        .into_iter()
        .map(|p| CreatureSpawn {
            creature: p.creature,
            encounter: p.encounter,
            origin: p.origin,
            yaw: p.yaw,
        })
        .collect();
    (bsp, spawn, yaw, posts)
}

fn run(squad: &[&str], commander: &str, fights: bool, seed: u64, max_secs: u32) -> Outcome {
    let split = std::env::var("GM_FOCUS").is_err();
    run_tuned(squad, commander, fights, seed, max_secs, None, split)
}

fn run_tuned(
    squad: &[&str],
    commander: &str,
    fights: bool,
    seed: u64,
    max_secs: u32,
    tune: Option<&dyn Fn(&mut ContentPack)>,
    split: bool,
) -> Outcome {
    let (bsp, spawn, yaw, posts) = dungeon();
    play(&Setup {
        world: &bsp,
        map: "dungeon",
        spawn,
        yaw,
        posts,
        squad,
        commander,
        fights,
        seed,
        max_secs,
        boss_health: None,
        tune,
        split,
        verbose: std::env::var("GM_VERBOSE").is_ok(),
        ally: None,
    })
}

/// Tuning aid, not a gate: how the gate goes for a range of the shield-bearer's health and
/// both of the leader's tactics. `cargo test -p gm-ai --release --test dungeon -- --ignored
/// --nocapture`.
#[test]
#[ignore]
fn gate_tuning_matrix() {
    for health in [240u16, 200, 160, 120] {
        for split in [false, true] {
            let tune = move |pack: &mut ContentPack| {
                for c in pack
                    .creatures
                    .iter_mut()
                    .filter(|c| c.key == "shieldbearer")
                {
                    c.health = health;
                }
            };
            let (mut clean, mut deaths, mut resets, mut secs) = (0, 0, 0, 0);
            let seeds = 24;
            for seed in 1..=seeds {
                let o = run_tuned(&REFERENCE, "blade", false, seed, 150, Some(&tune), split);
                // The gate alone: what happened before the Warden was engaged.
                let gate = o.cleared_in("gate");
                if gate.is_some() && o.resets == 0 {
                    clean += 1;
                }
                resets += o.resets;
                deaths += o.party_deaths;
                secs += gate.unwrap_or(0);
            }
            println!(
                "shield-bearer {health} split {split}: {clean}/{seeds} without a reset, {resets} resets, {deaths} deaths, mean clear {:.1} s",
                secs as f32 / seeds as f32
            );
        }
    }
}

/// The ladder's steps and the Warden, in the order a run meets them.
const STEPS: [&str; 4] = ["gate", "hall", "antechamber", "warden"];

/// The measure behind `own` (START.md 5, 15): a new character of each body, with the
/// weapon it was given and no armour, fighting beside the three lent recruits: its share
/// of the damage and whether the last blow was its own, per step, over seeds. Not a
/// gate: `GM_BODIES=soldier,elder GM_SEEDS=16 cargo test -p gm-ai --test dungeon --
/// --ignored --nocapture own_share`.
#[test]
#[ignore]
fn own_share_of_a_starter_beside_three_recruits() {
    let bodies = std::env::var("GM_BODIES").unwrap_or_else(|_| "soldier,elder".into());
    let seeds: u64 = std::env::var("GM_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    for body in bodies.split(',') {
        // Per step: runs judged, passes, by share, by the last blow, the shares.
        let mut rows: [(u32, u32, u32, u32, Vec<u32>); 4] = Default::default();
        let (mut done, mut deaths) = (0, 0);
        for seed in 1..=seeds {
            // `preset:blade`: a preset's full kit in place of a new character's.
            let who = body
                .strip_prefix("preset:")
                .map_or_else(|| format!("body:{body}"), str::to_string);
            let o = run(&REFERENCE, &who, true, seed, 900);
            done += o.done as u32;
            deaths += o.party_deaths;
            let mut line = format!("{body} seed {seed}:");
            for (i, step) in STEPS.iter().enumerate() {
                let Some((_, s)) = o.standings.iter().find(|(k, _)| k == step) else {
                    line.push_str(&format!(" {step} -"));
                    continue;
                };
                let passed = o.passed(step);
                let row = &mut rows[i];
                row.0 += 1;
                row.1 += passed as u32;
                row.2 += (s.own >= 250) as u32;
                row.3 += s.last_blow as u32;
                row.4.push(s.own);
                line.push_str(&format!(
                    " {step} {:.1}%{}{} {}s",
                    s.own as f32 / 10.0,
                    if s.last_blow { " last" } else { "" },
                    if passed { "" } else { " FAILED" },
                    s.secs
                ));
            }
            println!(
                "{line} | done {} resets {} deaths {} leader's trial {}",
                o.done,
                o.resets,
                o.party_deaths,
                o.passed("warden_leader")
            );
        }
        for (i, step) in STEPS.iter().enumerate() {
            let (n, passed, by_share, by_blow, shares) = &mut rows[i];
            shares.sort_unstable();
            let mid = shares.get(shares.len() / 2).copied().unwrap_or(0);
            println!(
                "{body} {step}: judged {n} of {seeds}, passed {passed}, a quarter or more {by_share}, the last blow {by_blow}, share min {:.1}% median {:.1}% max {:.1}%",
                shares.first().copied().unwrap_or(0) as f32 / 10.0,
                mid as f32 / 10.0,
                shares.last().copied().unwrap_or(0) as f32 / 10.0,
            );
        }
        println!("{body}: {done} of {seeds} runs cleared the dungeon, {deaths} party deaths");
    }
}

#[test]
fn a_lone_player_with_three_companions_clears_the_dungeon() {
    let seeds: Vec<u64> = match std::env::var("GM_SEED").ok().and_then(|v| v.parse().ok()) {
        Some(seed) => vec![seed],
        None => (1..=8).collect(),
    };
    let mut cleared = 0;
    let mut slowest = 0;
    for &seed in &seeds {
        let o = run(&REFERENCE, "blade", false, seed, 720);
        report(&format!("dungeon seed {seed}"), &o);
        // The steps always fall; they give no loot. This leader stands back and commands:
        // its squad's work is not its own hand's, and no step passes it (START.md 5).
        for step in ["gate", "hall", "antechamber"] {
            assert!(
                o.cleared_in(step).is_some(),
                "seed {seed}: the {step} stands"
            );
            let verdict = o.trials.iter().find(|(k, _, _)| k == step);
            assert!(
                verdict.is_some_and(|(_, ok, why)| !ok && why.contains("last blow")),
                "seed {seed}: {step}: {:?}",
                o.trials
            );
        }
        let Some(secs) = o.cleared_in("warden") else {
            continue;
        };
        if !o.done {
            continue;
        }
        cleared += 1;
        slowest = slowest.max(secs);
        // The kill: three components from the standard list (a party with companions never
        // draws from the top list) and the coin, all to the one human.
        assert_eq!(o.loot.len(), 1, "seed {seed}: one recipient");
        let (_, items, coin) = &o.loot[0];
        assert_eq!(
            items,
            &["core/iron", "frame/ash", "catalyst/basalt"],
            "seed {seed}"
        );
        assert_eq!(*coin, 30, "seed {seed}");
        assert!(!o.passed("warden"), "seed {seed}: {:?}", o.trials);
        // A leader who stayed back and commanded passes the leader's trial and no other.
        if o.party_deaths <= 1 && secs <= 300 {
            assert!(o.passed("warden_leader"), "seed {seed}: {:?}", o.trials);
        }
        for other in ["warden_vanguard", "warden_striker", "warden_mender"] {
            assert!(!o.passed(other), "seed {seed}: {other} for a leader");
        }
        // The squad's discipline: next to nothing lands on its own.
        assert!(
            o.friendly_hits <= 12,
            "seed {seed}: {} friendly hits",
            o.friendly_hits
        );
        #[cfg(not(debug_assertions))]
        assert!(
            o.minds_us / (o.minds as f64) < 25.0,
            "seed {seed}: {:.1} us per mind per tick",
            o.minds_us / o.minds as f64
        );
    }
    println!(
        "cleared on {cleared} of {} seeds, slowest Warden kill {slowest} s",
        seeds.len()
    );
    // The acceptance (PLAN.md 11.8 Phase 7): the reference squad clears it, reliably.
    assert!(
        cleared * 4 >= seeds.len() * 3,
        "cleared on {cleared} of {} seeds",
        seeds.len()
    );
    assert!(
        (45..=300).contains(&slowest),
        "the slowest kill took {slowest} s"
    );
}

#[test]
fn roles_matter() {
    // Without a healer, or with three of the same, the Warden is not beaten in ten minutes
    // (COMPANIONS.md 14: a squad is a tank, a healer and damage, or it is a wipe).
    for (label, squad) in [
        ("no healer", ["ironclad", "blade", "frostweaver"]),
        ("three blades", ["blade", "blade", "blade"]),
    ] {
        let mut kills = 0;
        for seed in 1..=3 {
            let o = run(&squad, "blade", false, seed, 600);
            report(&format!("{label} seed {seed}"), &o);
            if o.cleared_in("warden").is_some() {
                kills += 1;
            }
        }
        assert_eq!(kills, 0, "{label} beat the Warden {kills} times of 3");
    }
}
