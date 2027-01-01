
// ---------------------------------------------------------------------------------------
// RV14 (review, 2026-12-27): appended, after the additions before it, to a copy of
// `crates/gm-land/tests/ways_out.rs` of `95d5c505` for one command.
//
// RV13's finding 2 had two halves: the Whelp's Dash up the slopes at the Narrows' wall's
// ends (K18's cure: the package's own test), and the Huntress's jump with the Leap over the
// walls and piers beside both gates. This is the second half on today's land, with K18's
// mover: from 560 units inside each wall stretch and pier within 700 units of a gate, a
// newcomer Huntress runs at it, jumps `d` units before its line and presses the Leap in the
// next frame. Out: 40 units beyond the line after 4 s.

#[test]
#[ignore = "RV14: needs a built country in GM_TEST_LAND"]
fn rv14_the_leap_at_the_walls_beside_the_gates() {
    let land = country();
    let bars = bars(&land);
    let boxes = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/land/valley/boxes.csv"
    ))
    .unwrap();
    let rows: Vec<Vec<&str>> = boxes.lines().map(|l| l.split(',').collect()).collect();
    let num = |f: &Vec<&str>, i: usize| f[i].parse::<f32>().unwrap();
    for post in ["Narrows watch post", "West Pass watch post"] {
        let piers: Vec<Vec2> = rows
            .iter()
            .filter(|f| f[0] == post && f[1] == "gate pier")
            .map(|f| Vec2::new(num(f, 3), num(f, 4)))
            .collect();
        let inside = piers.iter().fold(Vec2::ZERO, |a, p| a + *p) / piers.len().max(1) as f32;
        let (mut tried, mut out, mut places, mut places_out) = (0, 0, 0, 0);
        let mut lines = Vec::new();
        for f in rows.iter().filter(|f| {
            f[0] == post && (f[1] == "wall stretch" || f[1] == "gate pier")
        }) {
            let (c, yaw, z0, z1) = (Vec2::new(num(f, 3), num(f, 4)), num(f, 7), num(f, 8), num(f, 9));
            if !piers.iter().any(|p| p.distance(c) < 700.0) {
                continue;
            }
            // The wall's normal, toward the valley: the side the nearest rest place is on
            // (r3 north of the Narrows' wall, r10 east of the West Pass's).
            let mut n = Vec2::from_angle(yaw.to_radians()).perp();
            let valley_side = if post.starts_with("Narrows") {
                Vec2::new(83185.0, 49058.0)
            } else {
                Vec2::new(50860.0, 95725.0)
            };
            if (valley_side - inside).dot(n) < 0.0 {
                n = -n;
            }
            let Some(start) = ground_under(&land, c + n * 560.0, z1 + 900.0) else {
                continue;
            };
            places += 1;
            let mut any = false;
            for d in [100.0f32, 130.0, 153.0, 180.0, 220.0, 260.0] {
                let look = (-n.y).atan2(-n.x).to_degrees();
                let mut b = Body1::new(&land, Body::Huntress, start, look, &bars);
                let (mut jumped, mut pressed, mut top) = (None::<usize>, false, f32::MIN);
                for i in 0..(4.0 / RATE.dt()) as usize {
                    let at = b.at();
                    top = top.max(at.z - start.z);
                    let gap = (at.truncate() - c).dot(n) - 19.0 - 16.0;
                    let mut fr = input(look, 1.0, false, false);
                    if jumped.is_none() && gap <= d {
                        fr.buttons |= buttons::JUMP;
                        jumped = Some(i);
                    } else if !pressed && jumped.is_some_and(|j| i > j) {
                        fr.ability = 1;
                        pressed = true;
                    }
                    b.step(fr);
                }
                let s = (b.at().truncate() - c).dot(n);
                tried += 1;
                if s < -40.0 {
                    out += 1;
                    if !any {
                        lines.push(format!(
                            "  {} at {:.0},{:.0} (its top {:.0} u over its foot): a jump {d} u before it and the Leap: ends {:.0} u beyond its line, rose {top:.0}",
                            f[1], c.x, c.y, z1 - z0, -s
                        ));
                    }
                    any = true;
                }
            }
            places_out += usize::from(any);
        }
        println!(
            "{post}: {places} stretches and piers within 700 u of the gate, {places_out} of them with a way over for a Huntress ({out} of {tried} ways)"
        );
        for l in lines.iter().take(8) {
            println!("{l}");
        }
    }
}
