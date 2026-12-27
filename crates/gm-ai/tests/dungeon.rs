//! Phase 7 acceptance, step 1 (COMPANIONS.md 14): on the real tutorial dungeon, a lone
//! player with three companions clears the ladder's steps (SKILLS.md 5) and the Warden,
//! without a network. The same run goes over the protocol in `gm-server/tests/dungeon.rs`.

mod common;

use std::path::Path;

use common::{Ally, MAPS, Outcome, Setup, play, report};
use glam::Vec3;
use gm_ai::director::CreatureSpawn;
use gm_bsp::Bsp;
use gm_core::build::ContentPack;
use gm_core::vocab::EntityId;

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

/// What the leader does once its orders are given.
#[derive(Clone, Copy, PartialEq)]
enum Leader {
    /// Keeps out of sight and commands.
    Back,
    /// Fights with its own kit.
    Fights,
    /// Walks into the fight and does nothing there.
    Stands,
    /// Takes part without attacking (`gm_ai::Manner`): a pure tank, a pure healer, one
    /// press of the guard.
    Tanks,
    Mends,
    Once,
    /// A bystander who stands in the swings and drinks its kits.
    Sips,
}

fn run(squad: &[&str], commander: &str, fights: bool, seed: u64, max_secs: u32) -> Outcome {
    let leader = if fights { Leader::Fights } else { Leader::Back };
    run_as(squad, commander, leader, seed, max_secs)
}

fn run_as(squad: &[&str], commander: &str, leader: Leader, seed: u64, max_secs: u32) -> Outcome {
    let split = std::env::var("GM_FOCUS").is_err();
    run_tuned(squad, commander, leader, seed, max_secs, None, split)
}

fn run_tuned(
    squad: &[&str],
    commander: &str,
    leader: Leader,
    seed: u64,
    max_secs: u32,
    tune: Option<&dyn Fn(&mut ContentPack)>,
    split: bool,
) -> Outcome {
    let (bsp, spawn, yaw, posts) = dungeon();
    let beside = std::env::var("GM_BESIDE").ok();
    let fixtures = bsp.fixtures();
    play(&Setup {
        world: &bsp,
        fixtures: &fixtures,
        map: "dungeon",
        spawn,
        yaw,
        posts,
        squad,
        commander,
        fights: leader == Leader::Fights,
        stands: leader == Leader::Stands,
        manner: match leader {
            Leader::Tanks => gm_ai::Manner::Tanks,
            Leader::Mends => gm_ai::Manner::Mends,
            Leader::Once => gm_ai::Manner::Once,
            Leader::Sips => gm_ai::Manner::Sips,
            _ => gm_ai::Manner::Leads,
        },
        seed,
        max_secs,
        boss_health: None,
        tune,
        split,
        verbose: std::env::var("GM_VERBOSE").is_ok(),
        // `GM_BESIDE`: a second person of the same party, with the same squad of its own
        // (a preset's name; it fights when the first one takes part without attacking), or
        // `body:<key>`, a new character as the first one is.
        ally: beside.as_deref().map(|commander| Ally {
            commander,
            squad,
            party: true,
            new: commander.starts_with("body:"),
        }),
        // `GM_SILENT`: no orders, as a player; `GM_LATE_MS`: how long it looks on first.
        shrines: bsp.points("gm_shrine"),
        silent: std::env::var("GM_SILENT").is_ok(),
        late_ms: std::env::var("GM_LATE_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        land: None,
        bound: false,
        kits: 0,
    })
}

/// Tuning aid, not a gate: how the gate goes for a range of the shield-bearer's health and
/// both of the leader's tactics. `cargo test -p gm-ai --release --test dungeon -- --ignored
/// --nocapture`.
#[test]
#[ignore = "a tuning aid that prints a table and judges nothing: run by hand"]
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
                let o = run_tuned(
                    &REFERENCE,
                    "blade",
                    Leader::Back,
                    seed,
                    150,
                    Some(&tune),
                    split,
                );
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

/// The eight bodies a new character is one of.
const BODIES: &str = "brute,veteran,soldier,huntress,sorceress,elder,whelp,thief";

/// The measure behind `own` (START.md 5): a new character of each body, with the weapon
/// it was given and no armour, beside the three lent recruits: its part of its party's
/// work (`Standing::own`: damage dealt, healing credited, blows taken) and whether the
/// last blow was its own, per step, over seeds; and the same of a leader who never acts,
/// standing back and standing in the fight. Not a gate. Lines that begin with `M` are
/// for a script: `M <who> <leader> <step> <seed> <part per mille> <last blow 0|1>
/// <secs>`; `V`: whether the step was passed (the Antechamber asks for the wash too); `R`:
/// the run as a whole.
///
/// `GM_BODIES=soldier,elder GM_LEADERS=fights,stands,back GM_SEEDS=8 cargo test -p gm-ai
/// --test dungeon -- --ignored --nocapture own_part`; `preset:blade` among the bodies
/// is a preset's full kit.
#[test]
#[ignore = "a measurement that prints a table and judges nothing: run by hand"]
fn own_part_of_a_starter_beside_three_recruits() {
    let bodies = std::env::var("GM_BODIES").unwrap_or_else(|_| BODIES.into());
    let leaders = std::env::var("GM_LEADERS").unwrap_or_else(|_| "fights".into());
    let seeds: u64 = std::env::var("GM_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    // `GM_FIRST`: from this seed on (one raid looked at again).
    let first: u64 = std::env::var("GM_FIRST")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    // `GM_MAX_SECS`: a run's time (900; 150 is enough for the Gate alone).
    let max_secs: u32 = std::env::var("GM_MAX_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(900);
    for how in leaders.split(',') {
        let leader = match how {
            "fights" => Leader::Fights,
            "stands" => Leader::Stands,
            "back" => Leader::Back,
            "tanks" => Leader::Tanks,
            "mends" => Leader::Mends,
            "once" => Leader::Once,
            "sips" => Leader::Sips,
            other => panic!("GM_LEADERS: {other:?}"),
        };
        for body in bodies.split(',') {
            let who = body
                .strip_prefix("preset:")
                .map_or_else(|| format!("body:{body}"), str::to_string);
            let (mut done, mut deaths, mut led) = (0, 0, 0);
            for seed in first..=seeds {
                let o = run_as(&REFERENCE, &who, leader, seed, max_secs);
                done += o.done as u32;
                deaths += o.party_deaths;
                led += o.passed("warden_leader") as u32;
                let mut line = format!("{body} {how} seed {seed}:");
                for step in STEPS {
                    let Some((_, s)) = o.standings.iter().find(|(k, _)| k == step) else {
                        line.push_str(&format!(" {step} -"));
                        continue;
                    };
                    println!(
                        "M {body} {how} {step} {seed} {} {} {}",
                        s.own, s.last_blow as u8, s.secs
                    );
                    println!("V {body} {how} {step} {seed} {}", o.passed(step) as u8);
                    // What the part was made of: fought, guarded, mended, helped; and how
                    // much of what was aimed at it counted.
                    println!(
                        "X {body} {how} {step} {seed} {} {} {} {} {}",
                        s.mix[0], s.mix[1], s.mix[2], s.mix[3], s.held
                    );
                    // Its acts that told: blows landed, blows taken holding, heals, support; the
                    // wounds it gave its own side; and whether it had venom.
                    let a = s.acts;
                    println!(
                        "A {body} {how} {step} {seed} {} {} {} {} {} {}",
                        a[0], a[1], a[2], a[3], s.wounded, s.afflicted as u8
                    );
                    line.push_str(&format!(
                        " {step} {:.1}%{} {}s",
                        s.own as f32 / 10.0,
                        if s.last_blow { " last" } else { "" },
                        s.secs
                    ));
                }
                // The last fight each time it was lost: the part when it ended.
                for s in &o.lost {
                    println!(
                        "L {body} {how} warden {seed} {} {} {} {} {} {}",
                        s.own, s.mix[0], s.mix[1], s.mix[2], s.mix[3], s.held
                    );
                }
                // A last fight the run did not win: the part so far (no verdict).
                if let Some(s) = o.unfinished {
                    println!(
                        "U {body} {how} warden {seed} {} {} {} {} {} {}",
                        s.own, s.mix[0], s.mix[1], s.mix[2], s.mix[3], s.held
                    );
                    line.push_str(&format!(" (warden unfinished {:.1}%)", s.own as f32 / 10.0));
                }
                println!(
                    "{line} | done {} resets {} deaths {}",
                    o.done, o.resets, o.party_deaths
                );
                // Every verdict, by whose it was (0 the measured one, 1 the one beside it).
                for (human, key, ok, why) in &o.verdicts {
                    let who = o.humans.iter().position(|h| h == human).unwrap_or(9);
                    println!(
                        "W {body} {how} {key} {seed} {who} {} {}",
                        *ok as u8,
                        why.replace(' ', "_")
                    );
                }
                println!("C {body} {how} {seed} {:?}", o.courtesy);
                // The run as a whole: seconds, resets, party deaths, whether it cleared.
                println!(
                    "R {body} {how} {seed} {:.1} {} {} {}",
                    o.secs, o.resets, o.party_deaths, o.done as u8
                );
            }
            println!(
                "{body} {how}: {done} of {seeds} runs cleared the dungeon, {deaths} party deaths, the leader's trial passed in {led}"
            );
        }
    }
}

/// Who plays his part to the end passes at every stage (START.md 5; the owner, 2026-12-24:
/// "Tank and healer should really not have to deal damage for 'pass'"): a new character of
/// every body played by the raider brain, an Elder who only heals, a Soldier and a Veteran who
/// only guard, each in at least seven of eight of the fights that were won. A few seconds a
/// row in release, minutes in debug: the journey gate runs it (`scripts/check-journey.sh`).
#[test]
#[ignore = "minutes in debug: the nightly journey gate runs it in release (check-journey.sh)"]
fn every_starter_who_plays_his_part_passes_every_stage() {
    let mut short = Vec::new();
    let fighters = BODIES
        .split(',')
        .map(|body| (body, "fights", Leader::Fights));
    let others = [
        ("elder", "only heals", Leader::Mends),
        ("soldier", "only guards", Leader::Tanks),
        ("veteran", "only guards", Leader::Tanks),
    ];
    for (body, how, leader) in fighters.chain(others) {
        let mut line = format!("{body} {how}:");
        let seeds = if leader == Leader::Fights { 8 } else { 64 };
        let runs: Vec<Outcome> = (1..=seeds)
            .map(|seed| run_as(&REFERENCE, &format!("body:{body}"), leader, seed, 900))
            .collect();
        for step in STEPS {
            let won = |o: &&Outcome| o.standings.iter().any(|(k, _)| k == step);
            let won: Vec<&Outcome> = runs.iter().filter(won).collect();
            let passed = won.iter().filter(|o| o.passed(step)).count();
            line.push_str(&format!(" {step} {passed} of {}", won.len()));
            // (A squad whose commander never strikes is a fighter short and seldom fells the
            // Warden: the three rooms before him are won in every run.)
            let few = step != "warden" && won.len() * 8 < runs.len() * 7;
            if few || passed * 8 < won.len() * 7 {
                short.push(format!("{body} {how} {step}: {passed} of {}", won.len()));
            }
        }
        println!("{line}");
    }
    assert!(short.is_empty(), "under seven of eight: {short:?}");
}

/// And who does nothing passes nothing (the reviews of 2026-12-24, S-01, S-12, S-14): a
/// Soldier who stands in the swings and drinks its kits, one who stands there, one who
/// presses its guard once, and one who stays back while its squad fights: no part in any
/// fight judged, whatever was aimed at it, and no pass where a part is asked. The journey
/// gate runs it with the test above (the same filter).
#[test]
#[ignore = "minutes in debug: the nightly journey gate runs it in release (check-journey.sh)"]
fn every_starter_who_does_nothing_passes_nothing() {
    let mut wrong = Vec::new();
    for (how, leader) in [
        ("sips", Leader::Sips),
        ("stands", Leader::Stands),
        ("once", Leader::Once),
        ("back", Leader::Back),
    ] {
        let (mut judged, mut drank) = (0, 0);
        for seed in 1..=8 {
            let o = run_as(&REFERENCE, "body:soldier", leader, seed, 900);
            drank += o.kits_used;
            // The stages' trials (a role trial asks for its lens, not for a part).
            let stages = ["gate", "hall", "antechamber", "warden"];
            for (step, s) in o
                .standings
                .iter()
                .filter(|(k, _)| stages.contains(&k.as_str()))
            {
                judged += 1;
                if s.own != 0 || o.passed(step) {
                    wrong.push(format!("{how} seed {seed} {step}: {} per mille", s.own));
                }
            }
        }
        println!("{how}: {judged} fights judged, {drank} kits drunk");
        assert!(judged >= 8, "{how}: the Gate was not judged in every run");
        assert!(
            how != "sips" || drank >= 8,
            "the bystander did not drink: {drank}"
        );
    }
    assert!(wrong.is_empty(), "a part for nothing: {wrong:?}");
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
        // its squad's work is not its own, and no room passes it (START.md 5): the Gate
        // asks for a part, the Hall and the Antechamber for any work at all.
        for step in ["gate", "hall", "antechamber"] {
            assert!(
                o.cleared_in(step).is_some(),
                "seed {seed}: the {step} stands"
            );
            let verdict = o.trials.iter().find(|(k, _, _)| k == step);
            let as_asked = verdict.is_some_and(|(_, ok, why)| !ok && why.contains("last blow"));
            assert!(as_asked, "seed {seed}: {step}: {:?}", o.trials);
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
        // draws from the top list), a bandage after them (what he gives everybody he pays,
        // ECONOMY.md 12.2) and the coin, all to the one human.
        // START.md 5, "Doors": a room's chest is opened when the room is won, then the
        // door its key is for, in the order of the rooms; none before its room's fight.
        let opened: Vec<&str> = o.opened.iter().map(|(key, _)| key.as_str()).collect();
        let in_order = [
            "chest_gate",
            "door_hall",
            "chest_hall",
            "door_antechamber",
            "chest_antechamber",
            "door_warden",
            "chest_warden",
            "door_altar",
        ];
        assert_eq!(opened, in_order, "seed {seed}");
        assert!(
            o.opened[6].1 > o.secs - 30.0,
            "seed {seed}: the Warden's chest was opened {:?} of {} s",
            o.opened[6],
            o.secs
        );
        assert_eq!(o.loot.len(), 1, "seed {seed}: one recipient");
        let (_, items, coin) = &o.loot[0];
        assert_eq!(
            items,
            &["core/iron", "frame/ash", "catalyst/basalt", "kit"],
            "seed {seed}"
        );
        // (Two silver since 2026-12-24, the owner's scale, ECONOMY.md 12; it was 30.)
        assert_eq!(*coin, 2, "seed {seed}");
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
fn a_squad_minds_a_commander_who_fights_beside_it() {
    let runs = |seed| run_as(&REFERENCE, "body:soldier", Leader::Fights, seed, 900);
    let blows: Vec<u32> = (1..=4).map(|seed| runs(seed).squad_on_commander).collect();
    assert!(
        blows.iter().sum::<u32>() <= 8,
        "its blows on him: {blows:?}"
    );
}

/// The people gate, 2026-12-24 (the lane's first run with leaders who fight): two people
/// in one party, each with a squad, both fighting. One of them pulls the Warden off his
/// post; the other, arriving at the post, must not take it for cleared and walk out of
/// the fight: nobody calls the raid done while the Warden lives, and the Warden's fall
/// is both people's. And both are new to the dungeon, as that gate's two are: each takes
/// its part in every room and washes where that is asked, so that the rooms are both
/// people's too (START.md 5). `GM_SEEDS=100` measures it: who missed a room, and why.
#[test]
fn two_people_who_fight_stay_until_the_warden_falls() {
    let (bsp, spawn, yaw, posts) = dungeon();
    let seeds: u64 = std::env::var("GM_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);
    let (mut fell, mut all_four) = (0, 0);
    for seed in 1..=seeds {
        let o = play(&Setup {
            world: &bsp,
            fixtures: &bsp.fixtures(),
            map: "dungeon",
            spawn,
            yaw,
            posts: posts.clone(),
            squad: &REFERENCE,
            commander: "blade",
            fights: true,
            stands: false,
            manner: Default::default(),
            seed,
            max_secs: 600,
            boss_health: None,
            tune: None,
            split: true,
            verbose: std::env::var("GM_VERBOSE").is_ok(),
            ally: Some(Ally {
                commander: "blade",
                squad: &REFERENCE,
                party: true,
                new: true,
            }),
            shrines: bsp.points("gm_shrine"),
            silent: false,
            late_ms: 0,
            land: None,
            bound: false,
            kits: 0,
        });
        report(&format!("two people, seed {seed}"), &o);
        assert!(
            o.left_early.is_empty(),
            "seed {seed}: a leader called the raid done while the Warden lived: {:?}",
            o.left_early
        );
        let mut missed = Vec::new();
        for (i, human) in o.humans.iter().enumerate() {
            for room in STEPS {
                let of_it = |v: &&(EntityId, String, bool, String)| v.0 == *human && v.1 == room;
                let mut told = o.verdicts.iter().filter(of_it);
                if !told.clone().any(|v| v.2) {
                    let why = told.next_back().map_or("no word", |v| v.3.as_str());
                    missed.push(format!("{} {room}: {why}", ["first", "second"][i]));
                }
            }
        }
        all_four += missed.is_empty() as u64;
        println!(
            "two people, seed {seed}: {:.0} s, resets {}, missed {missed:?}",
            o.secs, o.resets
        );
        if o.cleared_in("warden").is_some() {
            fell += 1;
            let passes = o.trials.iter().filter(|(k, ok, _)| k == "warden" && *ok);
            assert_eq!(passes.count(), 2, "seed {seed}: {:?}", o.trials);
        }
    }
    assert!(
        fell * 4 >= seeds * 3,
        "the Warden fell to the two in {fell} of {seeds} runs"
    );
    println!("both had all four rooms in {all_four} of {seeds} raids");
    assert!(
        all_four * 4 >= seeds * 3,
        "both had all four rooms in {all_four} of {seeds} raids"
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
        // `GM_SEEDS`: more of them, for the number in COMPANIONS.md 14.
        let seeds: u64 = std::env::var("GM_SEEDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);
        let (mut kills, mut first) = (0, 0);
        for seed in 1..=seeds {
            let o = run(&squad, "blade", false, seed, 600);
            report(&format!("{label} seed {seed}"), &o);
            if o.cleared_in("warden").is_some() {
                kills += 1;
                first += u64::from(o.resets == 0);
            }
        }
        println!("{label}: the Warden beaten in {kills} of {seeds}, {first} at the first try");
        // (Until the dungeon had doors, 2026-12-26, none of them ever was: offline no room
        // was shut, and the Warden came up his stair into the Antechamber's fight. Behind
        // his door he is met alone, and one such squad in a few gets him down: without a
        // healer 3 of 12 seeds, none at the first try, and 1 of 16, at the first try, since
        // the ways keep clear of his door's posts; three blades 0 of 12. So "not at the
        // first try" is no rule; "seldom" is.)
        assert!(
            kills * 2 <= seeds,
            "{label} beat the Warden {kills} times of {seeds}"
        );
    }
}
