//! RV16 (a review's harness, not for the repository's tests): the world walk's walker
//! (`gm_bot::walk::Walker`) on the legs the gate cuts, with a body that goes where the walker
//! faces at its run (no mover, no land: only how the walker reads its way). Each leg's way is
//! the file the gate's own Python writes (`leg-N.txt`, `x y` a line), from `RV16_LEGS`.
//! Prints every tick where the walker's progress along its way jumps by more than a
//! body's step and aim (it skipped a stretch of its way), the leg's metres of way, the
//! metres the body went, and when it was done. Judges nothing.

use glam::{Vec2, Vec3};
use gm_bot::walk::{Walker, Way};

const RUN: f32 = 306.0; // the legs' bodies (WORLD.md 11, K22)
const HZ: f32 = 64.0;

fn read(path: &str) -> Vec<Vec2> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| {
            let mut it = l.split_whitespace().map(|v| v.parse::<f32>().unwrap());
            Vec2::new(it.next().unwrap(), it.next().unwrap())
        })
        .collect()
}

/// One leg walked: lateral is a fixed offset of the body from where it would go, units,
/// across its heading (a body is never on the line to the hundredth of a unit).
fn walk(k: usize, pts: &[Vec2], lateral: f32) {
    let way = Way::new(pts).unwrap();
    let mut me = pts[0].extend(0.0);
    let mut w = Walker::new(&way, me, false, false, 48.0);
    w.from_its_start();
    let (mut went, mut last) = (0.0f32, 0.0f32);
    let mut jumps = Vec::new();
    let mut side = Vec2::ZERO;
    for t in 0..(way.length() / RUN * HZ * 3.0) as u32 {
        // What the walker is asked with: the body, `lateral` left of its last heading.
        let (yaw, push) = w.step(me + (side * lateral).extend(0.0), &[]);
        let (p, _) = w.progress();
        if p - last > 64.0 {
            jumps.push(format!(
                "tick {t}: progress {:.0} -> {:.0} u (+{:.0} m of way) at {:.0},{:.0}",
                last,
                p,
                (p - last) / 32.0,
                me.x,
                me.y
            ));
        }
        last = p;
        if w.done() {
            println!(
                "leg {k} lateral {lateral}: done at tick {t}; way {:.0} m, the body went {:.0} m; skips: {}",
                way.length() / 32.0,
                went / 32.0,
                if jumps.is_empty() { "none".into() } else { jumps.join("; ") }
            );
            return;
        }
        let d = Vec2::from_angle(yaw.to_radians());
        side = Vec2::new(-d.y, d.x);
        let before = me.truncate();
        me = (before + d * RUN / HZ * push).extend(0.0);
        went += me.truncate().distance(before);
    }
    println!("leg {k} lateral {lateral}: NOT done; progress {:.0} of {:.0}", last, way.length());
}

#[test]
#[ignore = "RV16's harness: needs RV16_LEGS, a directory of the gate's leg-N.txt"]
fn rv16_the_walker_on_the_gate_s_legs() {
    let dir = std::env::var("RV16_LEGS").expect("RV16_LEGS");
    for k in 1..=8 {
        let pts = read(&format!("{dir}/leg-{k}.txt"));
        for lateral in [0.0, 1.0, -1.0] {
            walk(k, &pts, lateral);
        }
    }
    // The point itself: on leg 2's way in to the Great Square, a body one unit either side
    // of the line, set there and asked once.
    let pts = read(&format!("{dir}/leg-2.txt"));
    let way = Way::new(&pts).unwrap();
    let probe = Vec2::new(4222.0, -73.0); // the loop's point at 9,781 m (leg 2: about 4,494 m in)
    let (_, s) = way.nearest(probe);
    for off in [-2.0f32, -1.0, -0.2, 0.0, 0.2, 1.0, 2.0] {
        let along = (way.at(s + 64.0) - way.at(s)).normalize();
        let me = (probe + Vec2::new(-along.y, along.x) * off).extend(0.0);
        let mut w = Walker::new(&way, Vec3::new(pts[0].x, pts[0].y, 0.0), false, false, 48.0);
        w.from_its_start();
        // Walk it there first along the line, then put it off the line.
        for i in 0..((s / 4.0) as usize) {
            let on = way.at(i as f32 * 4.0);
            let _ = w.step(on.extend(0.0), &[]);
        }
        let before = w.progress().0;
        let _ = w.step(me, &[]);
        println!(
            "off the line by {off:+.1} u (left +): progress {:.0} -> {:.0} u",
            before,
            w.progress().0
        );
    }
}
