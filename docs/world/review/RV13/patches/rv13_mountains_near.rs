
/// Review RV13 (not for the repository): how near the ground the country's mountains make
/// walkable lies to ground the land check's flood reaches. A cell is new when a node of it
/// moved, either of its triangles is a floor of the mover's now (a gradient of 1.0202 at
/// most: a normal's z of 0.7) and neither was before, and the flood does not reach it.
/// Prints the count, the least distance and the nearest pairs; judges nothing.
#[test]
#[ignore = "review RV13: builds the country twice"]
fn rv13_how_near_the_mountains_new_walkable_ground_lies_to_what_is_reached() {
    let (base, b) = (
        country_with_six_mountains(false),
        country_with_six_mountains(true),
    );
    let s = &b.ground.sheet;
    let reached = reached_cells(&b);
    let floor = |q: &[i32], i: usize, j: usize| -> bool {
        let z = |a: usize, c: usize| f64::from(q[s.idx(a, c)]) / 128.0;
        let (z00, z10, z01, z11) = (z(i, j), z(i + 1, j), z(i, j + 1), z(i + 1, j + 1));
        let g = |dx: f64, dy: f64| (dx * dx + dy * dy).sqrt() / s.step;
        g(z10 - z00, z11 - z10) <= 1.0202 || g(z11 - z01, z01 - z00) <= 1.0202
    };
    let mean = |q: &[i32], n: usize| -> f64 {
        let (i, j) = (n % s.w, n / s.w);
        [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)]
            .iter()
            .map(|&(a, c)| f64::from(q[s.idx(a, c)]) / 128.0)
            .sum::<f64>()
            / 4.0
    };
    let mut new = vec![false; s.w * s.h];
    let mut count = 0usize;
    for j in 0..s.h - 1 {
        for i in 0..s.w - 1 {
            let n = s.idx(i, j);
            let moved = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)]
                .iter()
                .any(|&(a, c)| base.heights.q[s.idx(a, c)] != b.heights.q[s.idx(a, c)]);
            new[n] = moved
                && !reached[n]
                && floor(&b.heights.q, i, j)
                && !floor(&base.heights.q, i, j);
            count += usize::from(new[n]);
        }
    }
    // The distance from the reached cells, and which one (8 neighbours, two passes), metres.
    let mut dist: Vec<(f64, usize)> = (0..s.w * s.h)
        .map(|n| if reached[n] { (0.0, n) } else { (f64::INFINITY, usize::MAX) })
        .collect();
    let (d1, d2) = (s.step, s.step * std::f64::consts::SQRT_2);
    let (w, h) = (s.w as i64, s.h as i64);
    for pass in 0..2 {
        let sgn: i64 = if pass == 0 { -1 } else { 1 };
        for k in 0..s.w * s.h {
            let n = if pass == 0 { k } else { s.w * s.h - 1 - k };
            let (i, j) = ((n % s.w) as i64, (n / s.w) as i64);
            for (di, dj, d) in [(sgn, 0, d1), (0, sgn, d1), (sgn, sgn, d2), (-sgn, sgn, d2)] {
                let (a, c) = (i + di, j + dj);
                if a < 0 || c < 0 || a >= w || c >= h {
                    continue;
                }
                let from = dist[(c * w + a) as usize];
                if from.0 + d < dist[n].0 {
                    dist[n] = (from.0 + d, from.1);
                }
            }
        }
    }
    let mut near: Vec<(f64, usize)> = (0..s.w * s.h)
        .filter(|&n| new[n])
        .map(|n| (dist[n].0, n))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let within = |m: f64| near.iter().filter(|p| p.0 <= m).count();
    println!(
        "{count} cells newly a floor that the flood does not reach; the nearest {:.1} m from a reached cell; within 8 m {}, 12 m {}, 16 m {}, 20 m {}, 24 m {}, 32 m {}, 48 m {}",
        near.first().map_or(f64::NAN, |p| p.0),
        within(8.0),
        within(12.0),
        within(16.0),
        within(20.0),
        within(24.0),
        within(32.0),
        within(48.0)
    );
    for &(d, n) in near.iter().take(16) {
        let from = dist[n].1;
        println!(
            "  ({:.0}, {:.0}) m, {d:.1} m from the reached cell ({:.0}, {:.0}) m; its ground {:.1} m, the reached one's {:.1} m ({:+.1} m); before the rule {:.1} m",
            s.x(n % s.w),
            s.y(n / s.w),
            s.x(from % s.w),
            s.y(from / s.w),
            mean(&b.heights.q, n),
            mean(&b.heights.q, from),
            mean(&b.heights.q, n) - mean(&b.heights.q, from),
            mean(&base.heights.q, n)
        );
    }
}
