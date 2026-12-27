
/// Review RV13 (not for the repository): what the land itself holds across the two gateways,
/// with no bar of anybody's: a standing hull swept from 300 units on the valley's side to 300
/// beyond, across the opening. `GM_TEST_LANDS`: directories of built lands, separated by ':'.
#[cfg(test)]
mod rv13_gate_probe {
    use super::*;
    use crate::ZoneWorld;
    use std::path::Path;

    #[test]
    #[ignore = "review RV13: needs built lands in GM_TEST_LANDS"]
    fn what_the_land_holds_across_the_two_gateways() {
        let dirs = std::env::var("GM_TEST_LANDS").expect("GM_TEST_LANDS");
        let posts = [
            ("Narrows", Vec2::new(83473.0, 48867.0), -5.53f32, Vec2::Y, 5771.0f32),
            ("West Pass", Vec2::new(50448.0, 96003.0), -87.05, Vec2::X, 7743.0),
        ];
        for dir in dirs.split(':') {
            let (world, _) = ZoneWorld::load_land(Path::new(dir)).unwrap();
            let land = world.land().unwrap();
            let props = land.places().iter().filter(|e| e.classname() == "gm_prop");
            let whens: Vec<String> = props
                .filter_map(|e| e.get("when").map(|w| format!("{} {w}", e.get("model").unwrap_or("?"))))
                .collect();
            println!("{dir}: {} gates; props with a `when`: {whens:?}", land.gates().len());
            let w = world.collision();
            for (post, mid, wall_yaw, valley, sill) in posts {
                let along = Vec2::from_angle(wall_yaw.to_radians());
                let mut n = along.perp();
                if n.dot(valley) < 0.0 {
                    n = -n;
                }
                for off in [-100.0f32, -50.0, 0.0, 50.0, 100.0] {
                    let c = mid + along * off;
                    let (a, b) = (c + n * 300.0, c - n * 300.0);
                    // The ground under the start, then the sweep a step over it.
                    let high = Vec3::new(a.x, a.y, sill + 600.0);
                    let down = w.trace(Hull::Player, high, high - Vec3::Z * 2000.0);
                    let z = down.end.z + 20.0;
                    let t = w.trace(Hull::Player, Vec3::new(a.x, a.y, z), Vec3::new(b.x, b.y, z));
                    let s = (t.end.truncate() - c).dot(n);
                    println!(
                        "  {post} {off:+.0} along the opening: the sweep goes {:.0} of 600 u, stops {s:.1} u on the valley's side of the line (normal {:.2},{:.2},{:.2}; start in a solid: {})",
                        t.fraction * 600.0,
                        t.plane_normal.x,
                        t.plane_normal.y,
                        t.plane_normal.z,
                        t.start_solid
                    );
                }
            }
        }
    }
}
