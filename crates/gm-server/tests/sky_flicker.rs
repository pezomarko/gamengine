//! Review RW2: what a client sees at the edge of the open sky's count (docs/WORLD.md 6: no
//! hysteresis). A model crowd and the rule itself (`gm_server::sky::chosen`), no network: who
//! is sent a tick, who drops out, and how soon the same body is back.

use glam::Vec3;
use gm_core::rng::Rng;
use gm_net::snapshot::{EntityState, SpawnInfo};
use gm_server::session::TableEntry;
use gm_server::sky::{OpenSky, Viewer, chosen};

const HZ: u32 = 64;

fn entry(id: u32, at: Vec3) -> TableEntry {
    TableEntry {
        id,
        origin: at,
        leaf: 0,
        leaf_top: 0,
        state: EntityState {
            id,
            spawn: SpawnInfo::Player {
                frame: 0,
                team: 0,
                aspects: 0,
            },
            pos: [0; 3],
            yaw: 0,
            pitch: 0,
            vel: None,
            anim: 0,
            acting: 0,
            health: None,
            flags: 0,
            status: 0,
        },
        stealth: f32::INFINITY,
        is_player: true,
        health: 100,
        party: id,
        creature: false,
        owner: 0,
    }
}

/// `n` bodies in a disc of `radius` units, each walking straight legs of two to six seconds
/// at `speed` and turning back at the rim, for `secs` seconds; the first `viewers` of them
/// are clients. Per client and second: bodies that came into what it is sent, and of the
/// bodies that dropped out, how many were back within 6 ticks (the client's interpolation
/// delay: it never stops drawing them), within a second, within five, and later or never;
/// and how far away the drop-outs were, on average.
fn churn(n: u32, radius: f32, speed: f32, sky: OpenSky, secs: u32, viewers: u32) -> [f64; 6] {
    let mut rng = Rng::new(0x5eed_0001);
    let mut at: Vec<Vec3> = Vec::new();
    let mut dir: Vec<Vec3> = Vec::new();
    let mut turn: Vec<u32> = Vec::new();
    for _ in 0..n {
        let (r, a) = (
            radius * rng.next_f32().sqrt(),
            rng.range_f32(0.0, std::f32::consts::TAU),
        );
        at.push(Vec3::new(r * a.cos(), r * a.sin(), 0.0));
        let h = rng.range_f32(0.0, std::f32::consts::TAU);
        dir.push(Vec3::new(h.cos(), h.sin(), 0.0));
        turn.push(rng.below(6 * HZ));
    }
    let ticks = secs * HZ;
    // For each viewer and body: the tick it was last sent, and whether it is sent now.
    let mut sent_now = vec![vec![false; n as usize]; viewers as usize];
    let mut left_at = vec![vec![None::<u32>; n as usize]; viewers as usize];
    let (mut entries, mut exits, mut back) = (0u64, 0u64, [0u64; 3]);
    let mut exit_dist = 0.0f64;
    let (mut pick, mut out) = (Vec::new(), Vec::new());
    for tick in 0..ticks {
        for k in 0..n as usize {
            if tick >= turn[k] {
                let h = rng.range_f32(0.0, std::f32::consts::TAU);
                dir[k] = Vec3::new(h.cos(), h.sin(), 0.0);
                turn[k] = tick + (2 + rng.below(5)) * HZ;
            }
            let next = at[k] + dir[k] * (speed / HZ as f32);
            if next.length() > radius {
                dir[k] = -at[k].normalize_or_zero();
            } else {
                at[k] = next;
            }
        }
        let entries_now: Vec<TableEntry> = (0..n).map(|k| entry(k + 1, at[k as usize])).collect();
        for v in 0..viewers as usize {
            let viewer = Viewer {
                id: v as u32 + 1,
                eye: at[v] + Vec3::Z * 46.0,
                party: v as u32 + 1,
                target: 0,
                fought: &[],
                last: None,
            };
            chosen(&viewer, &entries_now, &sky, &mut pick, &mut out);
            for k in 0..n as usize {
                if k == v {
                    continue;
                }
                match (sent_now[v][k], out[k]) {
                    (false, true) => {
                        // (The first second fills the picture: not counted.)
                        if tick >= HZ {
                            entries += 1;
                            if let Some(t) = left_at[v][k].take() {
                                let gone = tick - t;
                                if gone <= 6 {
                                    back[0] += 1;
                                } else if gone <= HZ {
                                    back[1] += 1;
                                } else if gone <= 5 * HZ {
                                    back[2] += 1;
                                }
                            }
                        }
                    }
                    (true, false) if tick >= HZ => {
                        exits += 1;
                        exit_dist += (at[k] - at[v]).length() as f64;
                        left_at[v][k] = Some(tick);
                    }
                    _ => {}
                }
                sent_now[v][k] = out[k];
            }
        }
    }
    let per = (viewers * (secs - 1)) as f64;
    [
        entries as f64 / per,
        exits as f64 / per,
        back[0] as f64 / per,
        back[1] as f64 / per,
        back[2] as f64 / per,
        exit_dist / exits.max(1) as f64,
    ]
}

#[test]
#[ignore = "a measurement for the review (a minute of a model crowd), not a check"]
fn what_a_client_sees_at_the_edge_of_the_count() {
    for (n, radius, speed, k) in [
        (600u32, 2000.0f32, 217.0f32, 96usize),
        (600, 2000.0, 217.0, 48),
        (200, 2000.0, 217.0, 96),
        (600, 2000.0, 306.0, 96),
    ] {
        let sky = OpenSky {
            k,
            far: 6144.0,
            ..OpenSky::default()
        };
        let [entries, exits, soon, second, five, dist] = churn(n, radius, speed, sky, 61, 8);
        println!(
            "{n} bodies in a disc of {radius:.0} u at {speed:.0} u/s, K {k}: a client a second \
             is sent {entries:.1} bodies it was not sent the tick before and loses {exits:.1}, \
             {dist:.0} u away on average; of those lost, {soon:.1} are back within 6 ticks \
             (never seen to go), {second:.1} within a second, {five:.1} within five seconds"
        );
    }
}
