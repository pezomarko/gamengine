//! Monastery Valley's three fights measured (W6 4.8; COMPANIONS.md 11, "The valley's fights"):
//! on the first build itself (`GM_LAND` names its directory: `gm-tools land build first --out
//! DIR`), a bound newcomer of each of the eight bodies alone, with its own weapon, every cell
//! of its bar open and its Signature woken, no squad, played by the raider brain, as the
//! journey's measure plays one (`dungeon.rs`); and for the Captain also two of them together.
//! The director runs the land's tiles as a zone on land does; the newcomers walk tiles of their
//! own, as a bot does. Each starts at its fight's own goal (`gm_goal` of the encounter's
//! name: where the stage leads it). Not a gate: it prints a table and judges nothing.
//!
//! `GM_LAND=DIR cargo test --release -p gm-ai --test valley -- --ignored --nocapture`, with
//! `GM_FIGHTS` (default `orchard,ridge,spring,spring2`), `GM_BODIES`, `GM_SEEDS` (8),
//! `GM_CAPTAIN=HEALTH,MIGHT,STAGGER` (the only numbers the measure may tune), `GM_KITS` (the
//! bandages each newcomer carries, 3), `GM_SQUAD` (a lent squad beside each, none) and
//! `GM_LEAVE=CREATURE[,CREATURE]` (a camp with a post of each fewer) and `GM_SWAP=FROM:TO`
//! (a post of one creature held by another: the other leader): make-ups tried.
//! Lines that begin with `F` are for a script: `F <fight> <who> <seed> <passed 0|1>
//! <seconds of the fight> <deaths> <resets> <won after a reset 0|1>`.

mod common;

use std::sync::OnceLock;

use common::{Ally, OnLand, Outcome, Setup, play};
use glam::Vec3;
use gm_ai::director::CreatureSpawn;
use gm_ai::encounter_base;
use gm_core::build::ContentPack;
use gm_land::LandWorld;

/// The eight bodies a new character is one of.
const BODIES: &str = "brute,veteran,soldier,huntress,sorceress,elder,whelp,thief";

/// The bandages a bound newcomer carries (`GM_KITS`, default 3: the Hall fills a body's up to
/// three; the Warden gives one more to each he pays).
fn kits() -> u32 {
    std::env::var("GM_KITS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3)
}

/// The first build, read once.
fn land() -> OnLand {
    static LAND: OnceLock<(LandWorld, u32)> = OnceLock::new();
    let (world, side) = LAND.get_or_init(|| {
        let dir = std::env::var("GM_LAND").expect("GM_LAND names the first build's directory");
        let found = gm_land::LandDir::open(std::path::Path::new(&dir)).expect("the land");
        (found.world().expect("its world"), found.manifest.side)
    });
    OnLand { side: *side, world }
}

/// One of the valley's fights: its posts, its goal and the shrines of the land.
struct Fight {
    posts: Vec<CreatureSpawn>,
    start: Vec3,
    yaw: f32,
    shrines: Vec<Vec3>,
}

fn fight(on: OnLand, encounter: &str, leave: Option<&str>, swap: Option<&str>) -> Fight {
    let places = on.world.places();
    let mut posts: Vec<CreatureSpawn> = gm_bsp::creature_posts_in(places)
        .into_iter()
        .filter(|p| encounter_base(&p.encounter) == encounter)
        .map(|p| CreatureSpawn {
            creature: p.creature,
            encounter: p.encounter,
            origin: p.origin,
            yaw: p.yaw,
        })
        .collect();
    assert!(!posts.is_empty(), "the land has no post of {encounter}");
    for gone in leave.into_iter().flat_map(|l| l.split(',')) {
        if let Some(i) = posts.iter().position(|p| p.creature == gone) {
            posts.remove(i);
        }
    }
    if let Some((from, to)) = swap.and_then(|s| s.split_once(':'))
        && let Some(p) = posts.iter_mut().find(|p| p.creature == from)
    {
        p.creature = to.to_string();
    }
    let goal = gm_bsp::areas::goals_in(places)
        .into_iter()
        .find(|g| g.key == encounter)
        .unwrap_or_else(|| panic!("the land has no goal {encounter}"))
        .origin;
    let ground = on.world.ground_at(goal.x, goal.y).expect("ground").height;
    let start = Vec3::new(goal.x, goal.y, ground + 40.0);
    let middle = posts.iter().map(|p| p.origin).sum::<Vec3>() / posts.len() as f32;
    let to = middle - start;
    Fight {
        posts,
        start,
        yaw: to.y.atan2(to.x).to_degrees(),
        shrines: gm_bsp::points_in(places, "gm_shrine"),
    }
}

/// What one run came to: whether the fight was won at its first go (no reset: with a squad a
/// companion may fall and the fight go on; alone a death is a reset), the fight's seconds
/// (engaged to cleared), the party's deaths and the resets, and whether it was won only after a
/// reset.
struct Run {
    passed: bool,
    secs: Option<u32>,
    deaths: u32,
    resets: u32,
    late: bool,
}

fn run(
    fight: &Fight,
    encounter: &str,
    who: &[String],
    squad: &[&str],
    seed: u64,
    captain: Option<(u16, f32, u16)>,
) -> Run {
    let on = land();
    let tune = move |pack: &mut ContentPack| {
        if let Some((health, might, stagger)) = captain {
            for c in pack.creatures.iter_mut().filter(|c| c.key == "captain") {
                c.health = health;
                c.might = might;
                c.stagger_threshold = stagger;
            }
        }
    };
    let o: Outcome = play(&Setup {
        world: on.world,
        fixtures: &[],
        map: "valley",
        spawn: fight.start,
        yaw: fight.yaw,
        posts: fight.posts.clone(),
        squad,
        commander: &who[0],
        fights: true,
        stands: false,
        manner: gm_ai::Manner::Leads,
        seed,
        // A camp's measure asks for 90 s, the Captain's for 300: room past both, and the walk.
        max_secs: 420,
        boss_health: None,
        tune: Some(&tune),
        split: true,
        verbose: std::env::var("GM_VERBOSE").is_ok(),
        ally: who.get(1).map(|second| Ally {
            commander: second,
            squad,
            party: true,
            new: false,
        }),
        shrines: fight.shrines.clone(),
        silent: false,
        late_ms: 0,
        land: Some(on),
        bound: true,
        kits: kits(),
    });
    let secs = o.cleared_in(encounter);
    Run {
        passed: secs.is_some() && o.resets == 0,
        secs,
        deaths: o.party_deaths,
        resets: o.resets,
        late: secs.is_some() && o.resets > 0,
    }
}

fn range(v: &[u32]) -> String {
    match (v.iter().min(), v.iter().max()) {
        (Some(lo), Some(hi)) => format!("{lo} to {hi}"),
        _ => "-".into(),
    }
}

fn median(mut v: Vec<u32>) -> Option<u32> {
    v.sort_unstable();
    (!v.is_empty()).then(|| v[v.len() / 2])
}

#[test]
#[ignore = "a measurement that prints a table and judges nothing; needs the first build (GM_LAND): run by hand, in release"]
fn the_valley_s_three_fights_for_a_bound_newcomer() {
    let fights =
        std::env::var("GM_FIGHTS").unwrap_or_else(|_| "orchard,ridge,spring,spring2".into());
    let bodies = std::env::var("GM_BODIES").unwrap_or_else(|_| BODIES.into());
    let bodies: Vec<&str> = bodies.split(',').collect();
    let seeds: u64 = std::env::var("GM_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    let captain = std::env::var("GM_CAPTAIN").ok().map(|v| {
        let n: Vec<&str> = v.split(',').collect();
        (
            n[0].parse().unwrap(),
            n[1].parse().unwrap(),
            n[2].parse().unwrap(),
        )
    });
    // `GM_SQUAD=ironclad,mender,frostweaver`: the squad the Dungeon lends (its zone's
    // `--recruits`, the journey's measure's), beside each newcomer; none by default.
    let squad = std::env::var("GM_SQUAD").unwrap_or_default();
    let squad: Vec<&str> = squad.split(',').filter(|k| !k.is_empty()).collect();
    let leave = std::env::var("GM_LEAVE").ok();
    let swap = std::env::var("GM_SWAP").ok();
    let mut table = Vec::new();
    for name in fights.split(',') {
        // `spring2`: the Captain's fight for two newcomers, each body with the next in the list.
        let (encounter, two) = match name.strip_suffix('2') {
            Some(base) => (base, true),
            None => (name, false),
        };
        let f = fight(land(), encounter, leave.as_deref(), swap.as_deref());
        for (i, body) in bodies.iter().enumerate() {
            let mut who = vec![format!("body:{body}")];
            if two {
                who.push(format!("body:{}", bodies[(i + 1) % bodies.len()]));
            }
            let (mut passed, mut late, mut times) = (0, 0, Vec::new());
            for seed in 1..=seeds {
                let r = run(&f, encounter, &who, &squad, seed, captain);
                println!(
                    "F {name} {} {seed} {} {} {} {} {}",
                    who.join("+").replace("body:", ""),
                    r.passed as u8,
                    r.secs.map_or("-".into(), |s| s.to_string()),
                    r.deaths,
                    r.resets,
                    r.late as u8
                );
                if r.passed {
                    passed += 1;
                    times.push(r.secs.unwrap_or(0));
                }
                late += r.late as u32;
            }
            let line = format!(
                "{name} {}: passed {passed} of {seeds}, median {} s ({}), won after a reset {late}",
                who.join("+").replace("body:", ""),
                median(times.clone()).map_or("-".into(), |s| s.to_string()),
                range(&times)
            );
            println!("{line}");
            table.push(line);
        }
    }
    println!("== the valley's fights ==");
    for line in table {
        println!("{line}");
    }
}
