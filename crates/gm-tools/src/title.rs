//! Generator for the title scene (BUILDING.md, "Maps"): the road at dusk outside the Yard's
//! south gate, which is what a player sees before the game knows who they are. The login
//! stands in front of a slow walk up the road (`gm_camera title`); whoever makes a body sees
//! it by the camp's fire with the open gate behind it (`gm_stage` and `gm_camera creation`).
//! Nobody plays here. A browser fetches it before its first frame: it is kept small.
//!
//! The road runs north, the gate stands across it at `WALL_Y` in the measures of the town's
//! own (towers 128 wide, a mouth of 192), lit from behind the viewer's left by the last of
//! the sun. What is behind the wall is only what shows over it.

use crate::mapgen::{Air, Bake, Collider, Fire, Map, Prop, Solid, Sun};
use crate::scenery::{self, Tier};

/// What each surface wears: tiles of `assets/textures/textures.toml`.
mod tex {
    pub const GRASS: &str = "grass";
    pub const VERGE: &str = "dirt";
    pub const ROAD: &str = "cobble_worn";
    /// The Yard's wall and its towers, as in the town.
    pub const WALL: &str = "stone_wall";
    pub const CAP: &str = "stone_trim";
    pub const ROOF: &str = "roof_tile";
    pub const HOUSE: &str = "timber_wall";
    /// A window with a lamp behind it.
    pub const LAMP: &str = "light_panel";
    pub const WOOD: &str = "wood_plank";
    pub const IRON: &str = "metal_iron";
    pub const STONE: &str = "soot_stone";
    pub const COALS: &str = "coals";
    pub const CLOTH: &str = "cloth_red";
    pub const BEDDING: &str = "cloth_cream";
    pub const SKY: &str = "sky_day";
    pub const UNSEEN: &str = "skip";
}

/// Whether the client draws `gm_prop`s (as in `dungeon.rs` and `town/props.rs`): until it
/// does, brushes stand for the models. The package that draws scenery turns this on and
/// builds the map again.
const SCENERY_IS_DRAWN: bool = false;
const SCENERY: &str = include_str!("../../../assets/scenery/scenery.toml");

/// The scene's edges, where the sky begins.
const EDGE: f32 = 1408.0;
const SOUTH: f32 = -1216.0;
const NORTH: f32 = 1152.0;
const SKY: f32 = 1024.0;
const DEEP: f32 = -16.0;

/// The gate: the wall's face, the towers' and the mouth.
const WALL_Y: f32 = 480.0;
const WALL_TOP: f32 = 224.0;
const TOWER_Y: f32 = 432.0;
const TOWER_TOP: f32 = 344.0;
const MOUTH: f32 = 96.0;
const MOUTH_TOP: f32 = 160.0;
const FLANK: f32 = 224.0;
/// Where the way through ends, in the light of the Yard.
const COURT: f32 = 864.0;

/// Where the body being made stands, facing whoever looks, three quarters; the fire is
/// behind it to the left (nearer, its few glints through the long lens are blots).
const STAGE: [f32; 3] = [-250.0, -60.0, 0.0];
const STAGE_YAW: i32 = 273;
const FIRE: [f32; 3] = [-238.0, 76.0, 0.0];
/// The views of it, through a long lens (the paperdoll's), the gate's mouth beyond: the
/// name, how far off, how far to the right of the stage it looks and how far down (degrees).
/// Each puts the stage where its screen draws the body: in the middle; low and small under
/// the three styles' cards; large, left of the name's window (`app/backdrop.rs` holds them).
const VIEWS: [(&str, f32, f32, f32); 3] = [
    ("creation", 201.0, 0.0, 1.4),
    ("creation_style", 333.0, 0.0, -5.5),
    ("creation_name", 165.0, 11.3, -1.1),
];
const VIEW_YAW: f32 = 65.0;
const VIEW_EYE: f32 = 30.0;
const VIEW_ZOOM: f32 = 2.5;

/// The eye of a view `off` units from the stage, to a sixteenth of a unit.
fn view_eye(off: f32) -> [f32; 3] {
    let (sin, cos) = VIEW_YAW.to_radians().sin_cos();
    let snap = |v: f32| (v * 16.0).round() / 16.0;
    [
        snap(STAGE[0] - off * cos),
        snap(STAGE[1] - off * sin),
        STAGE[2] + VIEW_EYE,
    ]
}

/// The walk up the road: from, to, in how many seconds; the way it looks (a little left of
/// the gate, which so stands right of the middle: the game's name has the left, the login
/// the right), a little up; its lens.
const WALK: ([f32; 3], [f32; 3], f32) = ([56.0, -960.0, 62.0], [24.0, -540.0, 72.0], 40.0);
const WALK_VIEW: (f32, f32, f32) = (94.5, -6.0, 1.3);

/// The pines: x, y, how large.
const PINES: [(f32, f32, f32); 10] = [
    (-430.0, -430.0, 1.0),
    (430.0, -420.0, 1.1),
    (-400.0, 130.0, 1.0),
    (430.0, 90.0, 1.15),
    (-690.0, 230.0, 1.3),
    (-860.0, -140.0, 1.2),
    (720.0, 280.0, 1.25),
    (930.0, -120.0, 1.3),
    (700.0, -200.0, 1.0),
    (-620.0, -250.0, 0.9),
];

/// Dusk: the last sun low behind the viewer's left, along the road, and a blue dome.
const BAKE: Bake = Bake {
    sun: Some(Sun {
        light: 140,
        mangle: [45.0, -10.0, 0.0],
        color: [255, 158, 88],
        dome: 54,
        dome_color: [120, 140, 214],
        penumbra: 3,
    }),
    bounce_scale: 1.5,
    ..Bake::indoors(9, [130, 140, 200])
};

/// From deep blue to ember; the haze a good notch darker than the horizon.
const AIR: Air = Air {
    sky: Some(([20, 40, 108], [255, 170, 96])),
    sun_color: Some([255, 176, 110]),
    fog: Some((0.00014, [150, 98, 88])),
};

const TORCH: [u8; 3] = [255, 170, 90];
const EMBER: [u8; 3] = [255, 146, 66];
const LAMPLIGHT: [u8; 3] = [255, 158, 74];

fn block(m: &mut Map, mins: [f32; 3], maxs: [f32; 3], tex: &str) {
    m.boxb(mins, maxs, tex, tex, tex);
}

/// The sky round everything, and the ground: fine by the road, coarse far off, and unseen
/// behind the wall.
fn land(m: &mut Map) {
    let t = 16.0;
    block(
        m,
        [-EDGE, SOUTH, DEEP - t],
        [EDGE, NORTH, DEEP],
        tex::UNSEEN,
    );
    for (mins, maxs) in [
        ([-EDGE, SOUTH, SKY], [EDGE, NORTH, SKY + t]),
        ([-EDGE - t, SOUTH, DEEP - t], [-EDGE, NORTH, SKY]),
        ([EDGE, SOUTH, DEEP - t], [EDGE + t, NORTH, SKY]),
        ([-EDGE, SOUTH - t, DEEP - t], [EDGE, SOUTH, SKY]),
        ([-EDGE, NORTH, DEEP - t], [EDGE, NORTH + t, SKY]),
    ] {
        block(m, mins, maxs, tex::SKY);
    }
    for (x0, x1, tex, scale) in [
        (-EDGE, -512.0, tex::GRASS, 8.0),
        (-512.0, -120.0, tex::GRASS, 2.0),
        (-120.0, -96.0, tex::VERGE, 2.0),
        (-96.0, 96.0, tex::ROAD, 1.5),
        (96.0, 120.0, tex::VERGE, 2.0),
        (120.0, 512.0, tex::GRASS, 2.0),
        (512.0, EDGE, tex::GRASS, 8.0),
    ] {
        m.box_scaled([x0, SOUTH, DEEP], [x1, WALL_Y, 0.0], tex, scale);
    }
    m.box_scaled([-MOUTH, WALL_Y, DEEP], [MOUTH, COURT, 0.0], tex::ROAD, 1.5);
}

/// The wall, the two towers with their pointed roofs, and the mouth between them.
fn gate(m: &mut Map) {
    for s in [-1.0f32, 1.0] {
        let span = |a: f32, b: f32| ((a * s).min(b * s), (a * s).max(b * s));
        let (x0, x1) = span(FLANK, EDGE);
        m.box_scaled(
            [x0, WALL_Y, DEEP],
            [x1, WALL_Y + 64.0, WALL_TOP],
            tex::WALL,
            2.0,
        );
        m.detail(|m| {
            for i in 0..7 {
                let (a, b) = span(
                    FLANK + 40.0 + 128.0 * i as f32,
                    FLANK + 104.0 + 128.0 * i as f32,
                );
                m.box_scaled(
                    [a, WALL_Y, WALL_TOP],
                    [b, WALL_Y + 24.0, WALL_TOP + 28.0],
                    tex::WALL,
                    2.0,
                );
            }
        });
        let (x0, x1) = span(MOUTH, FLANK);
        block(m, [x0, TOWER_Y, DEEP], [x1, 560.0, TOWER_TOP], tex::WALL);
        block(
            m,
            [x0 - 8.0, TOWER_Y - 8.0, TOWER_TOP],
            [x1 + 8.0, 568.0, TOWER_TOP + 24.0],
            tex::CAP,
        );
        m.pyramid(
            [x0 - 16.0, TOWER_Y - 16.0],
            [x1 + 16.0, 576.0],
            TOWER_TOP + 24.0,
            TOWER_TOP + 176.0,
            tex::ROOF,
            tex::CAP,
        );
        // A lit window high in each tower.
        let mid = (x0 + x1) * 0.5;
        m.detail(|m| {
            block(
                m,
                [mid - 10.0, TOWER_Y - 1.0, 284.0],
                [mid + 10.0, TOWER_Y, 320.0],
                tex::LAMP,
            );
        });
        // The way through, and the Yard's houses either side of its end.
        let (x0, x1) = span(MOUTH, MOUTH + 32.0);
        m.box_scaled([x0, 560.0, DEEP], [x1, COURT, WALL_TOP], tex::WALL, 2.0);
    }
    block(
        m,
        [-MOUTH, WALL_Y, MOUTH_TOP],
        [MOUTH, 560.0, WALL_TOP + 40.0],
        tex::WALL,
    );
    m.detail(|m| {
        block(
            m,
            [-MOUTH, WALL_Y - 8.0, MOUTH_TOP],
            [MOUTH, WALL_Y, MOUTH_TOP + 16.0],
            tex::CAP,
        );
        for i in 0..3 {
            let x = -80.0 + 64.0 * i as f32;
            block(
                m,
                [x, WALL_Y, WALL_TOP + 40.0],
                [x + 32.0, WALL_Y + 24.0, WALL_TOP + 68.0],
                tex::WALL,
            );
        }
    });
}

/// What shows over the wall and through the gate: a house front with its lamps lit, roofs,
/// the Bell Tower.
fn town(m: &mut Map) {
    block(
        m,
        [-MOUTH - 32.0, COURT, DEEP],
        [MOUTH + 32.0, COURT + 32.0, 200.0],
        tex::HOUSE,
    );
    m.detail(|m| {
        for (x, w, z0, z1, t) in [
            (0.0, 24.0, 0.0, 84.0, tex::WOOD),
            (-60.0, 16.0, 44.0, 84.0, tex::LAMP),
            (60.0, 16.0, 44.0, 84.0, tex::LAMP),
        ] {
            block(m, [x - w, COURT - 2.0, z0], [x + w, COURT, z1], t);
        }
    });
    for (x0, x1, y0, y1, z0, z1) in [
        (-620.0, -330.0, 640.0, 800.0, 236.0, 340.0),
        (-1040.0, -760.0, 700.0, 860.0, 216.0, 316.0),
        (290.0, 600.0, 660.0, 820.0, 250.0, 352.0),
        (760.0, 1040.0, 700.0, 860.0, 220.0, 312.0),
    ] {
        block(
            m,
            [x0 + 16.0, y0 + 16.0, 160.0],
            [x1 - 16.0, y1 - 16.0, z0],
            tex::HOUSE,
        );
        m.gable_x(x0, x1, y0, y1, z0, z1, tex::ROOF, tex::HOUSE);
    }
    // The Bell Tower, nearer than it is and as much smaller: the tallest thing there is.
    let ([x0, y0], [x1, y1]) = ([-330.0, 900.0], [-220.0, 1010.0]);
    m.box_scaled([x0, y0, 160.0], [x1, y1, 500.0], tex::WALL, 2.0);
    m.detail(|m| {
        for x in [x0, x1 - 18.0] {
            for y in [y0, y1 - 18.0] {
                block(m, [x, y, 500.0], [x + 18.0, y + 18.0, 570.0], tex::WALL);
            }
        }
        let mid = (x0 + x1) * 0.5;
        block(
            m,
            [mid - 9.0, y0 - 1.0, 420.0],
            [mid + 9.0, y0, 452.0],
            tex::LAMP,
        );
    });
    block(
        m,
        [x0 - 6.0, y0 - 6.0, 570.0],
        [x1 + 6.0, y1 + 6.0, 582.0],
        tex::CAP,
    );
    m.pyramid(
        [x0 - 14.0, y0 - 14.0],
        [x1 + 14.0, y1 + 14.0],
        582.0,
        690.0,
        tex::ROOF,
        tex::CAP,
    );
}

/// The models, written with their colliders; and what stands for them meanwhile.
struct Things(Vec<scenery::Row>);

impl Things {
    fn put(&self, m: &mut Map, model: &str, at: [f32; 3], yaw: f32, scale: f32) {
        let row = self.0.iter().find(|r| r.key == model);
        let row = row.unwrap_or_else(|| panic!("no model `{model}` in scenery.toml"));
        let prop = Prop {
            detail: row.tier == Tier::Detail,
            scale,
            ..Prop::new(model, at, yaw)
        };
        // Nobody walks here: a box is there for its shadow.
        let boxes = row
            .boxes
            .iter()
            .filter(|b| b.solid != scenery::Solid::Plain);
        let boxes: Vec<Collider> = boxes
            .map(|b| Collider {
                solid: match b.solid {
                    scenery::Solid::Clip => Solid::Clip,
                    scenery::Solid::ShadowOnly => Solid::ShadowOnly,
                    _ => Solid::Shadowed,
                },
                mins: b.mins.map(|v| v as f32),
                maxs: b.maxs.map(|v| v as f32),
            })
            .collect();
        if SCENERY_IS_DRAWN {
            return m.prop(&prop, &boxes);
        }
        m.prop(&prop, &[]);
        for c in boxes.iter().filter(|c| c.solid == Solid::Shadowed) {
            m.detail(|m| m.collider(&prop, c, tex::WOOD));
        }
    }
}

fn stand_in(m: &mut Map, brushes: impl FnOnce(&mut Map)) {
    if !SCENERY_IS_DRAWN {
        m.detail(brushes);
    }
}

fn pines(m: &mut Map, things: &Things) {
    for (i, (x, y, k)) in PINES.into_iter().enumerate() {
        let model = ["pine_a", "pine_b"][i % 2];
        things.put(m, model, [x, y, 0.0], 47.0 * i as f32, k);
        stand_in(m, |m| {
            // Those far off have two tiers of branches, not three.
            let tiers = [
                (74.0, 44.0, 150.0),
                (56.0, 104.0, 200.0),
                (38.0, 160.0, 250.0),
            ];
            let far = [(78.0, 44.0, 170.0), (50.0, 130.0, 250.0)];
            let tiers: &[(f32, f32, f32)] = if k >= 1.2 { &far } else { &tiers };
            for &(r, z0, z1) in tiers {
                let (r, z0, z1) = ((r * k).round(), (z0 * k).round(), (z1 * k).round());
                let ([x0, y0], [x1, y1]) = ([x - r, y - r], [x + r, y + r]);
                m.pyramid([x0, y0], [x1, y1], z0, z1, tex::GRASS, tex::GRASS);
            }
        });
    }
}

/// The camp by the road, the cart that stopped across from it, the signpost, and what
/// hangs on the gate.
fn things(m: &mut Map, things: &Things) {
    for (model, x, y, yaw) in [
        ("cart", 262.0, 60.0, 205.0),
        ("signpost", 164.0, -190.0, 20.0),
        ("crate_big", -372.0, 40.0, 15.0),
        ("barrel", -344.0, 72.0, 0.0),
        ("crate", -400.0, 4.0, 50.0),
        ("barrel", 252.0, 404.0, 0.0),
        ("crate_big", 292.0, 408.0, 0.0),
    ] {
        things.put(m, model, [x, y, 0.0], yaw, 1.0);
    }
    for (x, y, yaw) in [(-296.0, 108.0, 100.0), (-196.0, 118.0, 200.0)] {
        things.put(m, "bedroll", [x, y, 0.0], yaw, 1.0);
        stand_in(m, |m| {
            let c = tex::BEDDING;
            m.obb([x, y, 0.0], [26.0, 10.0], 4.0, yaw, c, c, c);
        });
    }
    let [x, y, z] = FIRE;
    things.put(m, "campfire_logs", FIRE, 0.0, 1.0);
    stand_in(m, |m| {
        block(
            m,
            [x - 9.0, y - 9.0, z],
            [x + 9.0, y + 9.0, z + 8.0],
            tex::COALS,
        );
        for (dx, dy) in [
            (20.0, 0.0),
            (14.0, 14.0),
            (0.0, 20.0),
            (-14.0, 14.0),
            (-20.0, 0.0),
            (-14.0, -14.0),
            (0.0, -20.0),
            (14.0, -14.0),
        ] {
            let (x, y) = (x + dx, y + dy);
            block(
                m,
                [x - 5.0, y - 5.0, z],
                [x + 5.0, y + 5.0, z + 8.0],
                tex::STONE,
            );
        }
    });
    m.fire(&Fire {
        at: [x, y, z + 18.0],
        light: 330,
        color: EMBER,
        size: 1.4,
    });
    // Three bays of the portcullis, drawn up into the wall.
    for i in -1..=1 {
        let at = [64.0 * i as f32, WALL_Y + 40.0, MOUTH_TOP - 36.0];
        m.prop(&Prop::new("portcullis", at, 90.0), &[]);
    }
    stand_in(m, |m| {
        for i in 0..6 {
            let x = -80.0 + 32.0 * i as f32;
            block(
                m,
                [x - 1.5, WALL_Y + 38.0, MOUTH_TOP - 32.0],
                [x + 1.5, WALL_Y + 42.0, MOUTH_TOP],
                tex::IRON,
            );
        }
    });
    for s in [-1.0f32, 1.0] {
        // A torch by the mouth and a banner beside it on each tower, a brazier before it.
        let x = 118.0 * s;
        things.put(m, "torch", [x, TOWER_Y, 84.0], 270.0, 1.0);
        stand_in(m, |m| {
            block(
                m,
                [x - 2.0, TOWER_Y - 10.0, 86.0],
                [x + 2.0, TOWER_Y - 6.0, 102.0],
                tex::WOOD,
            );
            block(
                m,
                [x - 1.0, TOWER_Y - 8.0, 92.0],
                [x + 1.0, TOWER_Y, 94.0],
                tex::IRON,
            );
        });
        m.fire(&Fire {
            at: [x, TOWER_Y - 8.0, 108.0],
            light: 300,
            color: TORCH,
            size: 1.3,
        });
        let x = 172.0 * s;
        things.put(m, "banner_yard", [x, TOWER_Y, 170.0], 270.0, 1.0);
        if !SCENERY_IS_DRAWN {
            m.cloth(|m| {
                block(
                    m,
                    [x - 24.0, TOWER_Y - 5.0, 140.0],
                    [x + 24.0, TOWER_Y - 3.0, 256.0],
                    tex::CLOTH,
                );
            });
        }
        let at = [156.0 * s, TOWER_Y - 48.0, 0.0];
        things.put(m, "brazier", at, 0.0, 1.0);
        m.fire(&Fire {
            at: [at[0], at[1], 40.0],
            light: 260,
            color: EMBER,
            size: 1.8,
        });
    }
}

/// The title scene as `.map` text.
pub fn generate() -> String {
    let mut m = Map::new();
    m.comment(&[
        "gamengine title: the road at dusk outside the Yard's gate, behind the front",
        "screens. Generated by `gm-tools map gen-title`: edit the generator",
        "(crates/gm-tools/src/title.rs), not this file.",
    ]);
    m.worldspawn("title", &BAKE, &AIR);
    let models = Things(scenery::parse(SCENERY).expect("the scenery table").model);
    land(&mut m);
    gate(&mut m);
    town(&mut m);
    pines(&mut m, &models);
    things(&mut m, &models);
    // The light of the Yard, through the gate.
    for y in [620.0, 780.0] {
        m.light(0.0, y, 120.0, 270, LAMPLIGHT);
    }
    m.entity(&[
        ("classname", "info_player_start".into()),
        ("origin", "0 -900 40".into()),
        ("angle", "90".into()),
    ]);
    m.entity(&[
        ("classname", "gm_campfire".into()),
        ("origin", format!("{} {} {}", FIRE[0], FIRE[1], FIRE[2])),
    ]);
    let (from, to, secs) = WALK;
    let (yaw, pitch, zoom) = WALK_VIEW;
    m.camera("title", from, yaw, pitch, zoom, Some((to, secs)));
    for (name, off, right, down) in VIEWS {
        m.camera(name, view_eye(off), VIEW_YAW - right, down, VIEW_ZOOM, None);
    }
    m.stage("creation", STAGE, STAGE_YAW);
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_has_its_views_its_stage_and_its_fires() {
        let text = generate();
        assert_eq!(text.matches("{\n").count(), text.matches("}\n").count());
        for (key, n) in [
            ("\"gm_camera\"", 4),
            ("\"name\" \"title\"", 1),
            ("\"name\" \"creation\"", 2),
            ("\"gm_stage\"", 1),
            ("\"gm_flame\"", 5),
            ("\"gm_campfire\"", 1),
            ("\"info_player_start\"", 1),
            // Nobody plays here.
            ("\"gm_creature\"", 0),
            ("\"gm_goal\"", 0),
        ] {
            assert_eq!(text.matches(key).count(), n, "{key}");
        }
        assert_eq!(text, generate(), "the generator is deterministic");
    }

    #[test]
    fn no_pine_stands_in_the_road_or_before_the_stage() {
        for (x, y, k) in PINES {
            let r = 74.0 * k;
            assert!(x.abs() - r > 160.0, "in the road: {x} {y}");
            // The eye to the stage and on to the gate: the line the creation looks along.
            let [ex, ey, _] = view_eye(333.0);
            let (sin, cos) = VIEW_YAW.to_radians().sin_cos();
            let along = (x - ex) * cos + (y - ey) * sin;
            let beside = (-(x - ex) * sin + (y - ey) * cos).abs();
            assert!(along < 0.0 || beside > r + along * 0.12, "in view: {x} {y}");
        }
    }
}
