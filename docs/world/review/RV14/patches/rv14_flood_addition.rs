
// ---------------------------------------------------------------------------------------
// RV14 (review, 2026-12-27): appended, after the two additions before it, to a copy of
// `crates/gm-land/tests/ways_out.rs` of `95d5c505` for one command.
//
// Is the valley closed to a body on foot with both gates shut? Two steps:
// 1. A flood of where a body stands, from a rest place inside (`RV14_FROM`, the Narrows'
//    `r3` spawn 83185,49058): cells of 32 units; from a cell to a neighbour (eight ways)
//    when the body stands in both (a player hull let down from 64 units over the ground
//    does not start in solid), the neighbour is not in a gate's bar, and the step up is no
//    more than 0.9 of the way across (under a floor's 45 degrees; any step down is taken:
//    a body walks off a ledge). No jump, no skill. It over-reaches where a thin solid lies
//    between two cells, so it proves nothing by itself: it finds candidates.
// 2. For the nearest way out of each stretch it finds: the zone's own mover, a newcomer
//    with nothing pressed but forward (a jump when it stands still), walks the flood's way
//    from the rest place, the bars set. What the mover does is the finding.

use std::collections::VecDeque;

const CELL: f32 = 32.0;

struct Flood {
    x0: f32,
    y0: f32,
    nx: usize,
    #[allow(dead_code)]
    ny: usize,
    /// Where a body stands in each cell: its origin's z; NaN: not asked yet; -inf: nowhere.
    stand: Vec<f32>,
    /// The cell each was reached from (itself: the start; u32::MAX: not reached).
    from: Vec<u32>,
}

impl Flood {
    fn at(&self, k: usize) -> Vec2 {
        Vec2::new(
            self.x0 + (k % self.nx) as f32 * CELL,
            self.y0 + (k / self.nx) as f32 * CELL,
        )
    }

    fn stand(&mut self, land: &LandWorld, bars: &[Aabb], k: usize) -> f32 {
        if !self.stand[k].is_nan() {
            return self.stand[k];
        }
        let p = self.at(k);
        let z = (|| {
            let h = land.ground().height_at(p.x, p.y)?;
            let high = Vec3::new(p.x, p.y, h + 24.0 + 64.0);
            let down = land.trace(Hull::Player, high, high - Vec3::Z * 96.0);
            if down.start_solid || down.all_solid || down.fraction >= 1.0 {
                return None;
            }
            let o = down.end;
            let barred = bars.iter().any(|b| {
                o.x + 16.0 > b.mins.x
                    && o.x - 16.0 < b.maxs.x
                    && o.y + 16.0 > b.mins.y
                    && o.y - 16.0 < b.maxs.y
                    && o.z + 32.0 > b.mins.z
                    && o.z - 24.0 < b.maxs.z
            });
            (!barred).then_some(o.z)
        })();
        self.stand[k] = z.unwrap_or(f32::NEG_INFINITY);
        self.stand[k]
    }
}

#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_is_the_valley_closed_on_foot() {
    let land = country();
    let bars = bars(&land);
    let valley = land
        .zones()
        .iter()
        .position(|z| z.key == VALLEY)
        .expect("the country has Monastery Valley");
    let zone = &land.zones()[valley];
    let o = &zone.outline;
    let pad = 4096;
    let (x0, x1) = (
        o.iter().map(|p| p[0]).min().unwrap() - pad,
        o.iter().map(|p| p[0]).max().unwrap() + pad,
    );
    let (y0, y1) = (
        o.iter().map(|p| p[1]).min().unwrap() - pad,
        o.iter().map(|p| p[1]).max().unwrap() + pad,
    );
    let (nx, ny) = (
        ((x1 - x0) as f32 / CELL) as usize + 1,
        ((y1 - y0) as f32 / CELL) as usize + 1,
    );
    let from = std::env::var("RV14_FROM").unwrap_or("83185,49058".into());
    let mut it = from.split(',').map(|s| s.trim().parse::<f32>().unwrap());
    let from = Vec2::new(it.next().unwrap(), it.next().unwrap());
    let mut f = Flood {
        x0: x0 as f32,
        y0: y0 as f32,
        nx,
        ny,
        stand: vec![f32::NAN; nx * ny],
        from: vec![u32::MAX; nx * ny],
    };
    let cell_of = |p: Vec2| {
        ((p.y - y0 as f32) / CELL).round() as usize * nx + ((p.x - x0 as f32) / CELL).round() as usize
    };
    let first = cell_of(from);
    assert!(
        f.stand(&land, &bars, first).is_finite(),
        "no body stands at {from}"
    );
    println!(
        "{} gates, {} bars; the flood from {from} (in the valley: {}), {nx} x {ny} cells of {CELL} u",
        land.gates().len(),
        bars.len(),
        zone.holds(from.x, from.y)
    );
    let far_out: f64 = std::env::var("RV14_OUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1024.0);
    // Places the flood is kept out of (`RV14_BLOCK`: x,y,radius;...): where the mover showed
    // that a solid holds a body and the flood, which asks cell by cell, went through.
    let blocks: Vec<(Vec2, f32)> = std::env::var("RV14_BLOCK")
        .unwrap_or_default()
        .split(';')
        .filter(|s| !s.is_empty())
        .map(|b| {
            let v: Vec<f32> = b.split(',').map(|s| s.trim().parse().unwrap()).collect();
            (Vec2::new(v[0], v[1]), v[2])
        })
        .collect();
    for k in 0..nx * ny {
        let p = f.at(k);
        if blocks.iter().any(|(c, r)| p.distance(*c) < *r) {
            f.stand[k] = f32::NEG_INFINITY;
        }
    }
    println!("{} places the flood is kept out of", blocks.len());
    f.from[first] = first as u32;
    let mut queue = VecDeque::from([first]);
    let mut reached = 0usize;
    // The cells reached that are out: more than 64 units past the valley's line.
    let mut out: Vec<usize> = Vec::new();
    while let Some(k) = queue.pop_front() {
        reached += 1;
        let p = f.at(k);
        // Out: farther past the valley's line than `far_out` (1,024 units: not a body
        // standing on the line's own slope). The flood goes on past the line, to the grid's
        // edge 4,096 units round the valley.
        let is_out = !zone.holds(p.x, p.y) && zone.distance(p.x, p.y) > far_out;
        if is_out {
            out.push(k);
            continue;
        }
        let z = f.stand[k];
        let (cx, cy) = ((k % nx) as i64, (k / nx) as i64);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (x, y) = (cx + dx, cy + dy);
            if x < 0 || y < 0 || x >= nx as i64 || y >= ny as i64 {
                continue;
            }
            let n = y as usize * nx + x as usize;
            if f.from[n] != u32::MAX {
                continue;
            }
            let zn = f.stand(&land, &bars, n);
            let across = CELL * ((dx * dx + dy * dy) as f32).sqrt();
            if !zn.is_finite() || zn - z > 0.9 * across {
                continue;
            }
            f.from[n] = k as u32;
            queue.push_back(n);
        }
    }
    println!(
        "{reached} cells reached ({:.1} km2), {} of them more than {far_out} u past the valley's line",
        reached as f32 * CELL * CELL / (32.0 * 1000.0 * 32.0 * 1000.0),
        out.len()
    );
    // The place named (`RV14_AT`), if the flood reached it: walked to first, and from it the
    // ring's cycle at its face (as `rv14_the_place_that_let_a_dash_out`).
    let mut targets: Vec<(String, usize, Option<Vec2>)> = Vec::new();
    for at in std::env::var("RV14_AT").unwrap_or_default().split(';').filter(|s| !s.is_empty()) {
        let mut it = at.split(',').map(|s| s.trim().parse::<f32>().unwrap());
        let at = Vec2::new(it.next().unwrap(), it.next().unwrap());
        let k = cell_of(at);
        let reached = f.from[k] != u32::MAX;
        println!(
            "the place {at}: {} by the flood",
            if reached { "REACHED" } else { "not reached" }
        );
        let out_dir = approaches(&land, valley, false)
            .into_iter()
            .find(|p| p.at.distance(at) < 48.0)
            .map(|p| p.out);
        if reached {
            targets.push((format!("the place {at}"), k, out_dir));
        }
    }
    // The first out of each stretch of 4,096 units (the flood is breadth first: the first is
    // the fewest cells from the start).
    let mut stretches: Vec<([i32; 2], usize)> = Vec::new();
    for &k in &out {
        let p = f.at(k);
        let s = [(p.x / 4096.0).floor() as i32, (p.y / 4096.0).floor() as i32];
        if !stretches.iter().any(|(t, _)| *t == s) {
            stretches.push((s, k));
        }
    }
    println!("{} stretches of 4,096 u with a way out by the flood", stretches.len());
    let tries: usize = std::env::var("RV14_TRIES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6);
    for (_, k) in stretches.iter().take(tries) {
        let end = f.at(*k);
        targets.push((
            format!(
                "a way out by the flood at {:.0},{:.0} ({:.0} u past the line, in {})",
                end.x,
                end.y,
                zone.distance(end.x, end.y),
                land.zone_at(end.x, end.y)
                    .map_or("no zone", |z| land.zones()[z.zone].key.as_str())
            ),
            *k,
            None,
        ));
    }
    for (what, k, then_out) in &targets {
        // The way, from the start.
        let mut way = vec![*k];
        while f.from[*way.last().unwrap()] as usize != *way.last().unwrap() {
            way.push(f.from[*way.last().unwrap()] as usize);
        }
        way.reverse();
        let most_up = way
            .windows(2)
            .map(|w| f.stand[w[1]] - f.stand[w[0]])
            .fold(f32::MIN, f32::max);
        println!(
            "\n{what}: {} cells, {:.0} u, its steepest step up {most_up:.1} u a cell",
            way.len(),
            way.len() as f32 * CELL
        );
        if then_out.is_some() || what.starts_with("the place") {
            // The way's line, every sixteenth cell: where a body stands (x, y, its origin's z).
            let line: Vec<String> = way
                .iter()
                .step_by(16)
                .map(|&c| {
                    let p = f.at(c);
                    format!("{:.0},{:.0},{:.0}", p.x, p.y, f.stand[c])
                })
                .collect();
            println!("  the way: {}", line.join(" > "));
        }
        // The mover: a newcomer walks it, forward held, aimed at the way's next cell; a jump
        // when it stands still. Given up when it has passed no cell of the way for 60 s.
        let start = Vec3::new(from.x, from.y, f.stand[first] + 0.03125);
        let mut b = Body1::new(&land, Body::Walker, start, 0.0, &bars);
        let mut j = 1usize;
        let (mut last, mut still) = (start, 0u32);
        let limit = ((way.len() as f32 * CELL / 15.0 + 600.0) / RATE.dt()) as usize;
        let (mut left_at, mut frames, mut jumps) = (None, 0usize, 0u32);
        let (mut passed_at, mut top) = (0usize, f32::MIN);
        let mut gave_up = false;
        let mut arrived = false;
        // The first frame the body stands outside the valley's zone at all: where main's net
        // (`Run::keep_inside`, once a second, on a land with the gates' rows) would find it.
        let mut first_outside: Option<(usize, Vec3)> = None;
        for i in 0..limit {
            frames = i;
            let at = b.at();
            top = top.max(at.z);
            if first_outside.is_none() && !zone.holds(at.x, at.y) {
                first_outside = Some((i, at));
            }
            if !zone.holds(at.x, at.y) && zone.distance(at.x, at.y) > far_out {
                left_at = Some(at);
                break;
            }
            while j + 1 < way.len() && (f.at(way[j]) - at.truncate()).length() < 56.0 {
                j += 1;
                passed_at = i;
            }
            if j + 1 >= way.len() && (f.at(way[j]) - at.truncate()).length() < 56.0 {
                arrived = true;
                break;
            }
            if i - passed_at > 64 * 60 {
                gave_up = true;
                break;
            }
            let aim = f.at(way[j.min(way.len() - 1)]);
            let d = aim - at.truncate();
            let yaw = d.y.atan2(d.x).to_degrees();
            still = if at.distance(last) < 0.5 { still + 1 } else { 0 };
            last = at;
            let jump = still > 16 && i % 32 == 0;
            jumps += u32::from(jump);
            b.step(input(yaw, 1.0, jump, false));
        }
        let at = b.at();
        let secs = frames as f32 * RATE.dt();
        match first_outside {
            Some((i, o)) => println!(
                "  first outside the valley's zone after {:.0} s at {:.0},{:.0},{:.0} (the net would find it there within a second)",
                i as f32 * RATE.dt(), o.x, o.y, o.z
            ),
            None => println!("  never outside the valley's zone on this way"),
        }
        if let Some(o) = left_at {
            println!(
                "  THE MOVER IS OUT: a newcomer on foot from {from}, both bars set, is {:.0} u past the valley's line at {:.0},{:.0},{:.0} after {secs:.0} s ({jumps} jumps where it stood still); the highest it stood {top:.0}",
                zone.distance(o.x, o.y), o.x, o.y, o.z
            );
            continue;
        }
        println!(
            "  the mover {} at {:.0},{:.0},{:.0} ({}{:.0} u of the line, cell {j} of {}) after {secs:.0} s, {jumps} jumps; the highest it stood {top:.0}",
            if arrived { "ARRIVED" } else if gave_up { "passed no cell of the way for 60 s: held" } else { "ran out of time" },
            at.x, at.y, at.z,
            if zone.holds(at.x, at.y) { "inside, " } else { "OUTSIDE, " },
            zone.distance(at.x, at.y), way.len()
        );
        let (true, Some(out_dir)) = (arrived, then_out) else {
            continue;
        };
        // From the place: the ring's cycle at its face, 90 s.
        let face_yaw = out_dir.y.atan2(out_dir.x).to_degrees();
        let back_yaw = face_yaw + 180.0;
        let cycle = (4.0 / RATE.dt()) as usize;
        let (mut last, mut still) = (at, 0u32);
        let mut left: Option<(usize, Vec3)> = None;
        let mut first_outside: Option<(usize, Vec3)> = None;
        for i in 0..(90.0 / RATE.dt()) as usize {
            let (k, c) = (i % cycle, i / cycle);
            let p = b.at();
            if first_outside.is_none() && !zone.holds(p.x, p.y) {
                first_outside = Some((i, p));
            }
            if !zone.holds(p.x, p.y) && zone.distance(p.x, p.y) > far_out {
                left = Some((i, p));
                break;
            }
            still = if p.distance(last) < 0.5 { still + 1 } else { 0 };
            last = p;
            let run_at = 64 + 6 * (c % 6);
            let fr = if k < 64 {
                input(back_yaw, 1.0, false, false)
            } else {
                let jump = match c % 3 {
                    0 => false,
                    1 => k == run_at,
                    _ => k == run_at + 12,
                };
                input(face_yaw, 1.0, jump || (still > 16 && k % 32 == 0), false)
            };
            b.step(fr);
        }
        let p = b.at();
        if let Some((i, o)) = first_outside {
            println!(
                "  from the place: first outside the valley's zone after {:.0} s at {:.0},{:.0},{:.0} (the net would find it there within a second)",
                i as f32 * RATE.dt(), o.x, o.y, o.z
            );
        }
        match left {
            Some((i, o)) => println!(
                "  THEN, running at its face on foot: OUT, {:.0} u past the valley's line at {:.0},{:.0},{:.0} ({}) after {:.0} s more",
                zone.distance(o.x, o.y), o.x, o.y, o.z,
                land.zone_at(o.x, o.y).map_or("no zone", |z| land.zones()[z.zone].key.as_str()),
                i as f32 * RATE.dt()
            ),
            None => println!(
                "  then, running at its face on foot for 90 s: stayed, at {:.0},{:.0},{:.0} ({}{:.0} u of the line)",
                p.x, p.y, p.z,
                if zone.holds(p.x, p.y) { "inside, " } else { "OUTSIDE, " },
                zone.distance(p.x, p.y)
            ),
        }
    }
}
