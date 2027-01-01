
// ---------------------------------------------------------------------------------------
// RV14 (review, 2026-12-27): appended to a copy of `crates/gm-land/tests/ways_out.rs` of
// `95d5c505` for one command (the copy is `rv14_ring.rs`, taken out by the same command).
// The package's ring runs straight at the steepest walked approach of twelve stretches. This
// one takes, of each of `RV14_PLACES` stretches (24), the steepest approach and the one under
// the lowest face, and runs at each straight and 35 degrees to either side, 24 s each, the
// same cycle of presses. It prints who left the valley and judges nothing.

#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_the_ring_wider_and_at_a_slant() {
    let land = country();
    let bars = bars(&land);
    let valley = land
        .zones()
        .iter()
        .position(|z| z.key == VALLEY)
        .expect("the country has Monastery Valley");
    let n: usize = std::env::var("RV14_PLACES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(24);
    let list = approaches(&land, valley, false);
    let mut places: Vec<(&str, Approach, Vec3)> = Vec::new();
    for i in 0..n {
        let (a, b) = (list.len() * i / n, list.len() * (i + 1) / n);
        let mut part: Vec<&Approach> = list[a..b].iter().filter(|p| p.face > 64.0).collect();
        part.sort_by(|p, q| q.steep.total_cmp(&p.steep));
        if let Some((p, at)) = part
            .iter()
            .find_map(|p| stands(&land, &bars, p).map(|at| (**p, at)))
        {
            places.push(("steepest", p, at));
        }
        part.sort_by(|p, q| p.face.total_cmp(&q.face));
        if let Some((p, at)) = part
            .iter()
            .find_map(|p| stands(&land, &bars, p).map(|at| (**p, at)))
        {
            places.push(("lowest face", p, at));
        }
    }
    println!(
        "{} approaches along the valley's line, {} places tried",
        list.len(),
        places.len()
    );
    println!("| place | which | approach (slope) | face (u) | slant | skill | highest over the start (u) | left the valley |");
    println!("|---|---|---|---|---|---|---|---|");
    let (mut runs, mut left) = (0, 0);
    let mut tops: Vec<(f32, String)> = Vec::new();
    for (which, p, start) in &places {
        let start = *start;
        for slant in [0.0f32, 35.0, -35.0] {
            let face_yaw = p.out.y.atan2(p.out.x).to_degrees() + slant;
            let back_yaw = face_yaw + 180.0;
            for body in Body::ALL {
                if body == Body::Walker && slant != 0.0 {
                    continue;
                }
                let mut b = Body1::new(&land, body, start, face_yaw, &bars);
                let (mut top, mut left_zone) = (f32::MIN, false);
                let mut first_out: Option<Vec3> = None;
                let (mut last, mut still) = (start, 0u32);
                let cycle = (4.0 / RATE.dt()) as usize;
                for i in 0..(24.0 / RATE.dt()) as usize {
                    let (k, c) = (i % cycle, i / cycle);
                    let at = b.at();
                    top = top.max(at.z - start.z);
                    let zones = land.zones();
                    if !zones[p.zone].holds(at.x, at.y) && zones[p.zone].distance(at.x, at.y) > OUT_U
                    {
                        left_zone = true;
                        first_out.get_or_insert(at);
                    }
                    still = if at.distance(last) < 0.5 { still + 1 } else { 0 };
                    last = at;
                    let run_at = 64 + 6 * (c % 6);
                    let fr = if k < 64 {
                        input(back_yaw, 1.0, false, false)
                    } else {
                        let skill = body != Body::Walker;
                        let (jump, press) = match c % 3 {
                            0 => (false, skill && k == run_at),
                            1 => (k == run_at, skill && k == run_at + 1),
                            _ => (k == run_at + 12, skill && k == run_at),
                        };
                        input(face_yaw, 1.0, jump || (still > 16 && k % 32 == 0), press)
                    };
                    b.step(fr);
                }
                runs += 1;
                left += usize::from(left_zone);
                let line = format!(
                    "| {:.0},{:.0} | {which} | {:.2} | {:.0} | {slant} | {} | {top:.0} | {} |",
                    p.at.x,
                    p.at.y,
                    p.steep,
                    p.face,
                    body.skill(),
                    match first_out {
                        Some(o) => format!("LEFT (first at {:.0},{:.0},{:.0})", o.x, o.y, o.z - start.z),
                        None => "no".into(),
                    }
                );
                if left_zone {
                    println!("{line}");
                }
                tops.push((top / p.face.max(1.0), line));
            }
        }
    }
    println!("{runs} runs, {left} left the valley");
    // The runs that came nearest the top of their face.
    tops.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("the ten that rose the largest part of their face:");
    for (part, line) in tops.iter().take(10) {
        println!("{part:.2} of the face: {line}");
    }
}
