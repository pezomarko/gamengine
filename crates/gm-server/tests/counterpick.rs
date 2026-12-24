//! Phase 3 acceptance over the real protocol (PLAN.md 11.8, MATRIX.md 11): eight ironclads
//! against eight blades in the arena at 150 ms round trip and 3% loss. The blades
//! counter-pick: after ten seconds they look at the enemy's aspects and ask the zone for the
//! preset that beats them (`FromClient::Respec`, applied at their next respawn).
//!
//! Two claims, apart since 2026-12-24. That the counter-pick *works* over the wire is every
//! pull request's: one match, nothing of it left to luck. That it *pays* is a rate, and one
//! match does not hold it: the share of the kills before the turn rests on some fifteen kills
//! and after it on fifty, and a fixed seed only fixes which way they fall on one kind of
//! machine (on GitHub the opening was even, 7 : 7, on the box 12 : 4, and "the share must
//! rise" failed a quarter of the pull requests' runs). So `the_counter_pick_pays` plays
//! `SEEDS` matches with the counter-pick and as many without it and compares, in the nightly
//! lane (`scripts/check-matrix.sh`). By how much each build beats the other, without a
//! network, is still asked of every pull request (`gm-bot/tests/arena.rs`).

mod common;

use std::time::Duration;

use common::{ARENA, Match, Outcome, play, summarize};
use gm_bot::Behaviour;

/// How long a match is: a fight is two to three times longer since MATRIX.md v2, and every
/// blade has to die once to come back as what it asked for.
const SECS: u64 = 120;

fn ironclads_against_blades(seed: u64, counter_pick: bool) -> Outcome {
    play(Match {
        map: ARENA,
        bots: 16,
        seconds: SECS,
        loss: common::net_budget("test_loss"),
        one_way_ms: (65, 85),
        behaviours: vec![Behaviour::Duelist],
        seed,
        builds: vec![Some("ironclad".into()), Some("blade".into())],
        teams: vec![1, 2],
        counter_pick_teams: if counter_pick { vec![2] } else { Vec::new() },
        report_every: Duration::from_secs(5),
        squads: false,
        recruits: Vec::new(),
    })
}

/// The kills of each team after the first thirty seconds, when most blades have turned.
fn late_kills(o: &Outcome) -> [u64; 3] {
    // (A window's report comes a tick after its last.)
    let early = o
        .windows
        .iter()
        .rev()
        .find(|w| w.tick <= 30 * 64 + 1)
        .map_or([0; 3], |w| w.team_kills);
    let all = o.server.team_kills;
    [all[0] - early[0], all[1] - early[1], all[2] - early[2]]
}

/// Team 2's share of the kills.
fn share(k: [u64; 3]) -> f64 {
    k[2] as f64 / (k[1] + k[2]).max(1) as f64
}

#[test]
fn blades_counter_pick_into_frostweavers_over_the_wire() {
    let o = ironclads_against_blades(21, true);
    let text = summarize(&o);
    println!("{text}");
    for w in &o.windows {
        println!(
            "window tick {} team_kills {:?} tx {:.0} rx {:.0}",
            w.tick, w.team_kills, w.tx_bytes_per_player_s, w.rx_bytes_per_player_s
        );
    }
    assert_eq!(o.bots.len(), 16);
    // Every blade asked for a re-spec; a build applies at the next respawn (MATRIX.md 9), so a
    // blade that never died again legitimately stays a blade. Most must have turned.
    let blades: Vec<_> = o.bots.iter().filter(|b| b.team == 2).collect();
    assert_eq!(blades.len(), 8);
    for b in &blades {
        assert!(b.respecs >= 1, "{} never counter-picked", b.name);
        assert!(
            b.final_build == "frostweaver" || b.final_build == "blade",
            "{}: {}",
            b.name,
            b.final_build
        );
    }
    let turned = blades
        .iter()
        .filter(|b| b.final_build == "frostweaver")
        .count();
    assert!(turned >= 6, "only {turned} of 8 blades became frostweavers");
    for b in o.bots.iter().filter(|b| b.team == 1) {
        assert_eq!(b.final_build, "ironclad", "{}", b.name);
    }
    // What they turned into fights: a frostweaver whose new kit the zone or the client did
    // not take up kills nobody. (Over nine seeds they had 17 kills and more.)
    let late = late_kills(&o);
    println!("team 2 kill share after 30 s {:.2} ({late:?})", share(late));
    assert!(late[2] >= 5, "the frostweavers do not fight: {late:?}");
    assert!(late[1] >= 5, "the ironclads do not fight: {late:?}");
    // The richer kits must still fit the budget.
    let budget = common::net_budget("max_bytes_per_player_s");
    assert!(o.server.max_tx_bytes_per_player_s < budget, "{text}");
    assert!(o.server.max_rx_bytes_per_player_s < budget, "{text}");
    for b in &o.bots {
        assert_eq!(b.client.decode_errors, 0, "{}", b.name);
        assert!(
            b.client.corrections_unexplained <= 6,
            "{}: {} unexplained corrections",
            b.name,
            b.client.corrections_unexplained
        );
    }
}

/// The counter tilts a match over the wire (MATRIX.md 19): over `SEEDS` matches the team
/// that turns into frostweavers takes a larger share of the kills than the same team left
/// as blades
#[test]
#[ignore = "sixteen matches a side: the nightly matrix gate runs it"]
fn the_counter_pick_pays() {
    const SEEDS: u64 = 16;
    let total = |counter_pick: bool| -> [u64; 3] {
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
        let next = std::sync::atomic::AtomicU64::new(1);
        let sum = std::sync::Mutex::new([0u64; 3]);
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    loop {
                        let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if seed > SEEDS {
                            break;
                        }
                        let k = late_kills(&ironclads_against_blades(seed, counter_pick));
                        println!(
                            "counter-pick {counter_pick}, seed {seed}: {}:{} ({:.2})",
                            k[1],
                            k[2],
                            share(k)
                        );
                        let mut sum = sum.lock().unwrap();
                        for (t, k) in sum.iter_mut().zip(k) {
                            *t += k;
                        }
                    }
                });
            }
        });
        sum.into_inner().unwrap()
    };
    let (with, without) = (total(true), total(false));
    println!(
        "team 2's share after 30 s over {SEEDS} matches: {:.3} with the counter-pick ({with:?}), {:.3} without ({without:?})",
        share(with),
        share(without)
    );
    assert!(
        share(with) > share(without),
        "the counter-pick does not pay: {with:?} against {without:?}"
    );
}
