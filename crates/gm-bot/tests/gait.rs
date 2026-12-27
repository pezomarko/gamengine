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

/// What a stroller by itself did, a tick at a time: the way it faced and its speed.
fn walk(seed: u64) -> Vec<(f32, f32)> {
    let rate = TickRate::new(HZ);
    let world = square();
    let pack = test_content::pack(rate);
    let home = Vec3::new(-100.0, 100.0, 24.0);
    let mut zone = Zone::new(rate, seed, Vec::new(), pack.clone());
    let blade = pack.build("blade").expect("blade").clone();
    let id = zone.add_player_at(blade, 1, home, 0.0);
    let mut brain = Brain::new(seed, Behaviour::Stroll);
    brain.hz = HZ;
    let mut stroll = Stroll::among(NavGrid::build(&world, &[home]), Vec::new(), seed);
    let mut told = Vec::new();
    for t in 1..=SECS * HZ {
        let p = zone.player(id).expect("player");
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
        zone.queue_input(id, t, input, 0);
        zone.step(&world);
        zone.events.clear();
        // (The first second is the arrival's: it is put down some way and faces another.)
        if t > HZ {
            let m = &zone.player(id).expect("player").mover;
            told.push((m.yaw, m.mv.velocity.truncate().length()));
        }
    }
    told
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
    for seed in 1..=12 {
        let (told, who) = (walk(seed), format!("stroller {seed}"));
        let twitched = twitches(told.iter().map(|(yaw, _)| *yaw));
        if let Some(&at) = twitched.first() {
            let round = &told[at.saturating_sub(10)..(at + 10).min(told.len())];
            panic!("{who} turned and turned back at tick {twitched:?}: {round:.1?}");
        }
        // A walk is not broken off for a tick or two, as it was between any two legs (once
        // in three minutes a turn against a wall may; twice since 2026-12-27, when a blade came
        // to run 310 units a second and not 306, MATRIX.md 6: no walk of these twelve is broken
        // off more often at any speed from 256 to 358).
        let (mut stood, mut breaks) = (0, 0);
        for (_, speed) in &told {
            if *speed < 10.0 {
                stood += 1;
            } else {
                breaks += (1..HZ * 2 / 5).contains(&stood) as u32;
                stood = 0;
            }
        }
        assert!(breaks <= 2, "{who} broke off its walk {breaks} times");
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
