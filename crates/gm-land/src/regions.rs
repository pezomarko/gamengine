//! Zones and water (docs/WORLD.md 2.3, 2.4 and 14): regions of the land's frame, each an
//! outline of whole units, and the lookups everybody needs: which zone a point is in and how
//! far it is from the zone's line; the water over a point.
//!
//! An outline is a closed polygon (its last corner joins its first), in either turning, of
//! at least three corners. Whether a point is inside is decided exactly: the point is taken
//! to the nearest 1/256 of a unit, and each crossing of a ray to the east is decided by the
//! sign of a product of whole numbers. So a point on the line two zones share is in exactly
//! one of them (the one east of the line, or north of it where it runs level), the same on
//! every machine and whichever way either outline turns. Distances are f64 `sqrt`. None of
//! this is the collider's: what a zone changes is the air, the sound and where a character
//! is saved (docs/WORLD.md 5).

use gm_bsp::Entity;

/// A zone: a named region of the land with its air.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    /// The zone's key (`quarry_hills`, `city`): its words are `place.<key>.name`.
    pub key: String,
    /// Its outline in the land's frame, in whole units.
    pub outline: Vec<[i32; 2]>,
    /// Its air: the keys a map's worldspawn has today (docs/HANDOVER.md 1.6:
    /// `gm_sky_zenith`, `gm_sky_horizon`, `_sunlight`, `_sunlight_mangle`,
    /// `_sunlight_color`, `gm_sun_color`, `gm_fog_density`, `gm_fog_color`, `gm_ambience`,
    /// and any other), as key and value text.
    pub air: Vec<(String, String)>,
}

/// A body of water: a level and an outline (docs/WORLD.md 2.3). Stored and looked up; what a
/// body may do in it is not decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Water {
    pub key: String,
    /// The water's level, in quarter units.
    pub level: i32,
    /// Its outline in the land's frame, in whole units.
    pub outline: Vec<[i32; 2]>,
}

/// Which zone a point is in, and how far it is from that zone's line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InZone {
    /// The zone's place in the land's list.
    pub zone: usize,
    /// How far the point is from the zone's outline, in units.
    pub distance: f64,
}

/// The water over a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterAt {
    /// The body's place in the land's list.
    pub water: usize,
    /// Its level, in units (exact).
    pub level: f32,
}

impl Zone {
    /// The zone's air as a map's worldspawn holds it: `gm_bsp::atmosphere::atmosphere_in`
    /// reads it as it reads a map's.
    pub fn worldspawn(&self) -> Entity {
        let mut props = vec![("classname".to_string(), "worldspawn".to_string())];
        props.extend(self.air.iter().cloned());
        Entity { props }
    }

    /// Whether `(x, y)` is inside the zone's outline.
    pub fn holds(&self, x: f32, y: f32) -> bool {
        inside(&self.outline, x, y)
    }

    /// How far `(x, y)` is from the zone's outline, in units.
    pub fn distance(&self, x: f32, y: f32) -> f64 {
        distance(&self.outline, x, y)
    }
}

impl Water {
    pub fn holds(&self, x: f32, y: f32) -> bool {
        inside(&self.outline, x, y)
    }

    /// The level in units: a whole number of quarter units, exact.
    pub fn level_units(&self) -> f32 {
        self.level as f32 / 4.0
    }
}

/// The first zone, in the land's order, whose outline holds `(x, y)`, with the point's
/// distance from its line; `None` outside every zone.
pub fn zone_at(zones: &[Zone], x: f32, y: f32) -> Option<InZone> {
    zones.iter().position(|z| z.holds(x, y)).map(|zone| InZone {
        zone,
        distance: zones[zone].distance(x, y),
    })
}

/// The highest water whose outline holds `(x, y)`, ties to the first in the land's order;
/// `None` where there is none.
pub fn water_at(waters: &[Water], x: f32, y: f32) -> Option<WaterAt> {
    let mut best: Option<WaterAt> = None;
    for (k, w) in waters.iter().enumerate() {
        if w.holds(x, y) && best.is_none_or(|b| w.level_units() > b.level) {
            best = Some(WaterAt {
                water: k,
                level: w.level_units(),
            });
        }
    }
    best
}

/// The waist (docs/WORLD.md 2.3): a body wades in water that stands up to this many units
/// over its feet, and deeper water carries it back. The six zones' `[water] waist_u`, by
/// which the generator shapes every shelf and `land check` closes the deep (a test of the
/// generator holds the two to one number).
pub const WAIST: f32 = 30.0;

/// Each water's bounds, in the waters' order: the least x and y of its outline and the most,
/// in whole units. Made once, for [`deep_at`].
pub fn bounds(waters: &[Water]) -> Vec<[i32; 4]> {
    let of = |w: &Water| {
        w.outline
            .iter()
            .fold([i32::MAX, i32::MAX, i32::MIN, i32::MIN], |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            })
    };
    waters.iter().map(of).collect()
}

/// Whether a body whose feet stand at the height `feet` over `(x, y)` is in deep water
/// (docs/WORLD.md 2.3): more than [`WAIST`] under the level of the highest water whose
/// outline holds the point, which is to say under the level of any that holds it. `bounds`
/// are the waters' ([`bounds`]): a water is asked for its outline only when it stands high
/// enough over the feet and its bounds hold the point, so a body on dry land costs a
/// comparison a water.
pub fn deep_at(waters: &[Water], bounds: &[[i32; 4]], x: f32, y: f32, feet: f32) -> bool {
    waters.iter().zip(bounds).any(|(w, b)| {
        w.level_units() - feet > WAIST
            && x >= b[0] as f32
            && y >= b[1] as f32
            && x <= b[2] as f32
            && y <= b[3] as f32
            && w.holds(x, y)
    })
}

/// Whether `(x, y)` is inside a closed outline, by the crossings of a ray to the east: an
/// edge counts when it spans the point's y, its lower end included and its upper end not,
/// and the point is west of it, not on it. So a point on a line belongs to what lies east of
/// the line (north of it, where it runs level), whichever way the outline turns: of two
/// outlines that share the line, exactly one holds it. In 256ths of a unit, whole numbers:
/// exact.
pub fn inside(outline: &[[i32; 2]], x: f32, y: f32) -> bool {
    let snap = |v: f32| (f64::from(v) * 256.0).round() as i128;
    let (px, py) = (snap(x), snap(y));
    let n = outline.len();
    let mut odd = false;
    for k in 0..n {
        let (a, b) = (outline[k], outline[(k + 1) % n]);
        let (ax, ay, bx, by) = (
            i128::from(a[0]) * 256,
            i128::from(a[1]) * 256,
            i128::from(b[0]) * 256,
            i128::from(b[1]) * 256,
        );
        if (ay <= py) == (by <= py) {
            continue;
        }
        // West of the edge: the sign of the cross product, the edge taken upward. On the
        // edge (no sign) is not west of it, whichever way the edge runs.
        let cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
        let west = if by > ay { cross > 0 } else { cross < 0 };
        if west {
            odd = !odd;
        }
    }
    odd
}

/// The distance from `(x, y)` to the nearest point of a closed outline, in units.
pub fn distance(outline: &[[i32; 2]], x: f32, y: f32) -> f64 {
    let (px, py) = (f64::from(x), f64::from(y));
    let n = outline.len();
    let mut best = f64::MAX;
    for k in 0..n {
        let (a, b) = (outline[k], outline[(k + 1) % n]);
        let (ax, ay) = (f64::from(a[0]), f64::from(a[1]));
        let (dx, dy) = (f64::from(b[0]) - ax, f64::from(b[1]) - ay);
        let len2 = dx * dx + dy * dy;
        let t = if len2 == 0.0 {
            0.0
        } else {
            (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
        };
        let (qx, qy) = (ax + dx * t - px, ay + dy * t - py);
        best = best.min(qx * qx + qy * qy);
    }
    best.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(key: &str, outline: &[[i32; 2]]) -> Zone {
        Zone {
            key: key.into(),
            outline: outline.to_vec(),
            air: vec![("gm_fog_density".into(), "0.0001".into())],
        }
    }

    #[test]
    fn a_point_on_the_line_two_zones_share_is_in_one_of_them() {
        // Two squares sharing the line x = 0, the east one turning the other way.
        let west = zone("west", &[[-100, -100], [0, -100], [0, 100], [-100, 100]]);
        let east = zone("east", &[[0, -100], [0, 100], [100, 100], [100, -100]]);
        let zones = [west, east];
        for y in [-99.0f32, -50.25, 0.0, 33.0, 99.5] {
            for x in [-0.25f32, 0.0, 0.25] {
                let holders = zones.iter().filter(|z| z.holds(x, y)).count();
                assert_eq!(holders, 1, "{x} {y}");
            }
        }
        let at = zone_at(&zones, -10.0, 20.0).unwrap();
        assert_eq!(at.zone, 0);
        assert_eq!(at.distance, 10.0);
        let at = zone_at(&zones, 70.0, -95.0).unwrap();
        assert_eq!((at.zone, at.distance), (1, 5.0));
        assert_eq!(zone_at(&zones, 0.0, 101.0), None);
        assert_eq!(zone_at(&zones, 150.0, 0.0), None);
    }

    #[test]
    fn a_point_on_the_line_two_zones_share_is_in_one_of_them_whichever_way_they_turn() {
        // Review RW1, F5: with both outlines turning one way a point on their line was in
        // both (clockwise) or in neither (counter-clockwise). The line is the zone's east
        // of it, or north of it where it runs level, whichever way either turns.
        let turned = |outline: &[[i32; 2]]| outline.iter().rev().copied().collect::<Vec<_>>();
        // Each pair: the two outlines counter-clockwise, points on the line they share, and
        // which of the two holds them.
        let upright = (
            vec![[-100, -100], [0, -100], [0, 100], [-100, 100]],
            vec![[0, -100], [100, -100], [100, 100], [0, 100]],
            vec![[0.0f32, -50.25], [0.0, 0.0], [0.0, 33.0], [0.0, -100.0]],
            1,
        );
        let level = (
            vec![[-100, -100], [100, -100], [100, 0], [-100, 0]],
            vec![[-100, 0], [100, 0], [100, 100], [-100, 100]],
            vec![[-50.25, 0.0], [0.0, 0.0], [33.0, 0.0], [-100.0, 0.0]],
            1,
        );
        // A line at a slant, from (0, -100) to (50, 100), with a corner on it at (25, 0).
        let slant = (
            vec![[-100, -100], [0, -100], [25, 0], [50, 100], [-100, 100]],
            vec![[0, -100], [200, -100], [200, 100], [50, 100], [25, 0]],
            vec![[25.0, 0.0], [12.5, -50.0], [37.5, 50.0], [6.25, -75.0]],
            1,
        );
        for (first, second, points, holder) in [upright, level, slant] {
            for (name, a, b) in [
                ("both counter-clockwise", first.clone(), second.clone()),
                ("both clockwise", turned(&first), turned(&second)),
                ("the first clockwise", turned(&first), second.clone()),
                ("the second clockwise", first.clone(), turned(&second)),
            ] {
                let zones = [zone("first", &a), zone("second", &b)];
                for p in &points {
                    let holders: Vec<usize> =
                        (0..2).filter(|&k| zones[k].holds(p[0], p[1])).collect();
                    assert_eq!(holders, [holder], "{name}: {p:?}");
                    assert_eq!(zone_at(&zones, p[0], p[1]).map(|z| z.zone), Some(holder));
                }
            }
        }
    }

    #[test]
    fn the_highest_water_over_a_point_is_its_water() {
        let sea = Water {
            key: "sea".into(),
            level: 0,
            outline: vec![[-1000, -1000], [1000, -1000], [1000, 1000], [-1000, 1000]],
        };
        let lake = Water {
            key: "lake".into(),
            level: 30 * 32 * 4,
            outline: vec![[0, 0], [100, 0], [50, 80]],
        };
        let waters = [sea, lake];
        assert_eq!(
            water_at(&waters, 50.0, 10.0),
            Some(WaterAt {
                water: 1,
                level: 960.0
            })
        );
        assert_eq!(
            water_at(&waters, -500.0, 10.0),
            Some(WaterAt {
                water: 0,
                level: 0.0
            })
        );
        assert_eq!(water_at(&waters, 5000.0, 10.0), None);
    }

    /// docs/WORLD.md 2.3: deep is more than the waist under the level of the water that
    /// holds the place, asked of the feet.
    #[test]
    fn deep_is_more_than_the_waist_under_the_water_that_holds_the_place() {
        let sea = Water {
            key: "sea".into(),
            level: 0,
            outline: vec![[-1000, -1000], [1000, -1000], [1000, 1000], [-1000, 1000]],
        };
        let lake = Water {
            key: "lake".into(),
            level: 960 * 4,
            outline: vec![[0, 0], [100, 0], [50, 80]],
        };
        let waters = [sea, lake];
        let b = bounds(&waters);
        assert_eq!(b, [[-1000, -1000, 1000, 1000], [0, 0, 100, 80]]);
        let deep = |x, y, feet| deep_at(&waters, &b, x, y, feet);
        // In the sea: waded to the waist, deep beyond it; over the surface, not at all.
        assert!(!deep(-500.0, 10.0, -WAIST));
        assert!(deep(-500.0, 10.0, -WAIST - 0.25));
        assert!(!deep(-500.0, 10.0, 40.0));
        // Under the lake's outline the lake's level is asked, the sea's bed far under it.
        assert!(deep(50.0, 10.0, 900.0));
        assert!(!deep(50.0, 10.0, 931.0));
        // Inside the lake's bounds and outside its outline, the sea alone.
        assert!(!deep(5.0, 70.0, 900.0));
        assert!(deep(5.0, 70.0, -31.0));
        // Beyond every outline no depth is deep.
        assert!(!deep(5000.0, 10.0, -500.0));
        // The same answer as the highest water's level gives.
        for (x, y, feet) in [
            (50.0, 10.0, 931.0),
            (-500.0, 10.0, -31.0),
            (50.0, 10.0, -31.0),
        ] {
            let by_level = water_at(&waters, x, y).is_some_and(|w| w.level - feet > WAIST);
            assert_eq!(deep(x, y, feet), by_level, "{x} {y} {feet}");
        }
    }

    #[test]
    fn a_zone_s_air_is_read_as_a_map_s_worldspawn() {
        let z = Zone {
            key: "city".into(),
            outline: vec![[0, 0], [1, 0], [0, 1]],
            air: vec![
                ("gm_sky_zenith".into(), "58 112 190".into()),
                ("gm_sky_horizon".into(), "232 200 160".into()),
                ("gm_fog_density".into(), "0.00006".into()),
                ("gm_fog_color".into(), "232 200 160".into()),
            ],
        };
        let air = gm_bsp::atmosphere::atmosphere_in(&[z.worldspawn()]);
        assert!(air.sky.is_some());
        assert_eq!(air.fog.unwrap().density, 0.00006);
    }
}
