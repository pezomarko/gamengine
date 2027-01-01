
// ---------------------------------------------------------------------------------------
// RV14 (review, 2026-12-27): appended, after `rv14_ring_addition.rs`, to a copy of
// `crates/gm-land/tests/ways_out.rs` of `95d5c505` for one command. The place of the wider
// ring where the Dash and the Leap left the valley (50805,46710, its south-west corner):
// every body, straight and at a slant, 60 s; the track of each that leaves, and where the
// others end. `RV14_AT` (x,y) names another place.

#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_the_place_that_let_a_dash_out() {
    let land = country();
    let bars = bars(&land);
    let valley = land
        .zones()
        .iter()
        .position(|z| z.key == VALLEY)
        .expect("the country has Monastery Valley");
    let want = std::env::var("RV14_AT").unwrap_or("50805,46710".into());
    let mut it = want.split(',').map(|s| s.trim().parse::<f32>().unwrap());
    let want = Vec2::new(it.next().unwrap(), it.next().unwrap());
    let list = approaches(&land, valley, false);
    let Some((p, start)) = list
        .iter()
        .filter(|p| p.at.distance(want) < 48.0)
        .find_map(|p| stands(&land, &bars, p).map(|at| (*p, at)))
    else {
        println!("no approach where a body stands within 48 units of {want}");
        return;
    };
    let zone = &land.zones()[p.zone];
    println!(
        "the place {:.0},{:.0},{:.0}: approach slope {:.2}, face {:.0}, outward {:.2},{:.2}; from the valley's line {:.0} u",
        start.x, start.y, start.z, p.steep, p.face, p.out.x, p.out.y,
        zone.distance(start.x, start.y)
    );
    for slant in [0.0f32, -35.0, 35.0] {
        let face_yaw = p.out.y.atan2(p.out.x).to_degrees() + slant;
        let back_yaw = face_yaw + 180.0;
        for body in Body::ALL {
            let mut b = Body1::new(&land, body, start, face_yaw, &bars);
            let (mut top, mut low) = (f32::MIN, f32::MAX);
            let mut first_out: Option<(usize, Vec3)> = None;
            let (mut last, mut still) = (start, 0u32);
            let cycle = (4.0 / RATE.dt()) as usize;
            let mut track = String::new();
            // The last frame it pressed its skill, and where; the last frame on the ground.
            let mut pressed: Option<(usize, Vec3)> = None;
            let mut air_run = 0u32;
            let mut longest_air = (0u32, Vec3::ZERO);
            for i in 0..(60.0 / RATE.dt()) as usize {
                let (k, c) = (i % cycle, i / cycle);
                let at = b.at();
                top = top.max(at.z - start.z);
                low = low.min(at.z - start.z);
                let inside = zone.holds(at.x, at.y);
                let off = zone.distance(at.x, at.y) as f32;
                let m = b.zone.player(b.id).unwrap().mover.mv;
                if m.on_ground {
                    air_run = 0;
                } else {
                    air_run += 1;
                    if air_run > longest_air.0 {
                        longest_air = (air_run, at);
                    }
                }
                if first_out.is_none() && i % 16 == 0 {
                    track += &format!(
                        "    {:5.2} s: {:.0},{:.0},{:.0} ({}{:.0} u of the line) {} v {:.0} u/s across, {:.0} up\n",
                        i as f32 * RATE.dt(),
                        at.x, at.y, at.z - start.z,
                        if inside { "inside, " } else { "OUTSIDE, " },
                        off,
                        if m.on_ground { "ground" } else { "air" },
                        m.velocity.truncate().length(),
                        m.velocity.z
                    );
                }
                if !inside && off > OUT_U as f32 && first_out.is_none() {
                    first_out = Some((i, at));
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
                    if press {
                        pressed = Some((i, at));
                    }
                    input(face_yaw, 1.0, jump || (still > 16 && k % 32 == 0), press)
                };
                b.step(fr);
            }
            let end = b.at();
            println!(
                "- slant {slant}, {}: {}; ends {:.0},{:.0},{:.0} ({}{:.0} u of the line), highest {top:.0}, lowest {low:.0}; longest in the air {} frames (at {:.0},{:.0},{:.0})",
                body.skill(),
                match first_out {
                    Some((i, o)) => format!(
                        "LEFT at {:.2} s at {:.0},{:.0},{:.0}; last press {:?}",
                        i as f32 * RATE.dt(), o.x, o.y, o.z - start.z,
                        pressed.map(|(f, at)| (f as f32 * RATE.dt(), at.x.round(), at.y.round(), (at.z - start.z).round()))
                    ),
                    None => "stayed".into(),
                },
                end.x, end.y, end.z - start.z,
                if zone.holds(end.x, end.y) { "inside, " } else { "OUTSIDE, " },
                zone.distance(end.x, end.y),
                longest_air.0, longest_air.1.x, longest_air.1.y, longest_air.1.z - start.z
            );
            if first_out.is_some() && slant == 0.0 {
                print!("{track}");
            }
        }
    }
}
