//! How a stroller walks (the owner, 2026-12-24: "they stutter a bit, erratic micro turning
//! of character is present"): on a floor this test builds, with houses to go round, through
//! the zone's own movement, for three minutes. No map is named: a town is replaced.

use glam::Vec3;
use gm_ai::NavGrid;
use gm_bot::stroll::Stroll;
use gm_bot::{Behaviour, Brain, View};
use gm_core::collide::BoxWorld;
use gm_core::sim::{Zone, test_content};
use gm_core::tick::TickRate;

const HZ: u32 = 20;
const SECS: u32 = 180;
/// A turn of more than this that is taken back within this many ticks (300 ms) is a twitch.
const TWITCH_DEG: f32 = 0.5;
const TWITCH_TICKS: usize = 6;

/// A walled square with houses, a well and a pair of stalls, a kerb across it.
fn square() -> BoxWorld {
    let mut w = BoxWorld::floor();
    let mut block = |x: f32, y: f32, half: (f32, f32), high: f32| {
        w.push(
            Vec3::new(x - half.0, y - half.1, 0.0),
            Vec3::new(x + half.0, y + half.1, high),
        );
    };
    for side in [-1.0, 1.0] {
        block(side * 620.0, 0.0, (20.0, 640.0), 200.0);
        block(0.0, side * 620.0, (640.0, 20.0), 200.0);
    }
    block(-260.0, 200.0, (90.0, 70.0), 160.0);
    block(250.0, 240.0, (70.0, 110.0), 160.0);
    block(210.0, -230.0, (120.0, 50.0), 160.0);
    block(-230.0, -210.0, (60.0, 60.0), 160.0);
    block(0.0, 0.0, (40.0, 40.0), 48.0);
    block(-420.0, 0.0, (30.0, 50.0), 40.0);
    block(420.0, 10.0, (30.0, 60.0), 40.0);
    w
}

/// What one stroller did, a tick at a time: the way it faced and its speed.
fn walk(seed: u64) -> Vec<Vec<(f32, f32)>> {
    let rate = TickRate::new(HZ);
    let world = square();
    let pack = test_content::pack(rate);
    let homes = [(-100.0, 100.0), (120.0, 60.0), (0.0, -160.0)];
    let mut zone = Zone::new(rate, seed, Vec::new(), pack.clone());
    let blade = pack.build("blade").expect("blade").clone();
    let nav = NavGrid::build(&world, &[Vec3::new(0.0, 100.0, 24.0)]);
    let mut bots: Vec<_> = (0u64..)
        .zip(homes)
        .map(|(i, (x, y))| {
            let id = zone.add_player_at(blade.clone(), 1, Vec3::new(x, y, 24.0), 0.0);
            let mut brain = Brain::new(seed * 10 + i, Behaviour::Stroll);
            brain.hz = HZ;
            let stroll = Stroll::among(nav.clone(), Vec::new(), seed * 10 + i);
            (id, brain, stroll, Vec::new())
        })
        .collect();
    for t in 1..=SECS * HZ {
        for (id, brain, stroll, _) in &mut bots {
            let p = zone.player(*id).expect("player");
            brain.stride = Some(stroll.step(&world, p.mover.mv.origin, brain.yaw(), t, HZ));
            let input = brain.think(&View {
                me: &p.mover,
                kit: &p.sheet.kit,
                frame: p.sheet.build.frame,
                team: 1,
                alive: p.alive,
                health: p.health,
                others: &[],
                tick: t,
            });
            zone.queue_input(*id, t, input, 0);
        }
        zone.step(&world);
        zone.events.clear();
        for (id, _, _, told) in &mut bots {
            let m = &zone.player(*id).expect("player").mover;
            told.push((m.yaw, m.mv.velocity.truncate().length()));
        }
    }
    bots.into_iter().map(|b| b.3).collect()
}

/// Every tick a body had turned some way and turned back from within `TWITCH_TICKS`.
fn twitches(yaws: impl Iterator<Item = f32>) -> Vec<usize> {
    let mut line: Vec<f32> = Vec::new();
    for yaw in yaws {
        let last = line.last().copied().unwrap_or(yaw);
        line.push(last + (yaw - last + 180.0).rem_euclid(360.0) - 180.0);
    }
    (1..line.len())
        .filter(|&at| {
            (at.saturating_sub(TWITCH_TICKS)..at).any(|a| {
                (at + 1..=(a + TWITCH_TICKS).min(line.len() - 1)).any(|c| {
                    let (there, back) = (line[at] - line[a], line[at] - line[c]);
                    there * back > 0.0 && there.abs().min(back.abs()) > TWITCH_DEG
                })
            })
        })
        .collect()
}

#[test]
fn a_stroller_turns_only_when_it_means_to_and_walks_in_one_go() {
    for seed in 1..=4 {
        for (n, told) in walk(seed).into_iter().enumerate() {
            let who = format!("seed {seed}, stroller {n}");
            let twitched = twitches(told.iter().map(|(yaw, _)| *yaw));
            assert!(
                twitched.is_empty(),
                "{who} turned and turned back at tick {twitched:?}"
            );
            // A walk is not broken off for a tick or two.
            let mut stood = 0;
            for (i, (_, speed)) in told.iter().enumerate() {
                if *speed < 10.0 {
                    stood += 1;
                } else {
                    let secs = stood as f32 / HZ as f32;
                    assert!(
                        stood == 0 || secs >= 0.4 || i == stood,
                        "{who} stood for {secs:.2} s at {:.1} s",
                        i as f32 / HZ as f32
                    );
                    stood = 0;
                }
            }
            // Nor does it spin: a turn takes its time.
            let fastest = told
                .windows(2)
                .map(|w| ((w[1].0 - w[0].0 + 180.0).rem_euclid(360.0) - 180.0).abs())
                .fold(0.0, f32::max);
            assert!(
                fastest * HZ as f32 <= 151.0,
                "{who} turned {fastest} degrees in a tick"
            );
            let gone: f32 = told.iter().map(|(_, v)| v / HZ as f32).sum();
            assert!(gone > 3000.0, "{who} went {gone:.0} u in three minutes");
        }
    }
}
