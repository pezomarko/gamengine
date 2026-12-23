//! Generator for the town map (PLAN.md 11.8 Phase 6): a cobbled square under an open sky,
//! half-timbered houses around it, four gated streets, a well, a town board and the market:
//! a grid of stall tiles (ECONOMY.md 7), and the smithy (ITEMS.md 6.6). One open space on purpose: everyone in the square
//! sees everyone else, which is the worst case the avatar budget is measured in.

use crate::mapgen::{Air, Bake, Map, Sun};

/// Half extents of the square.
const HALF_X: f32 = 1024.0;
const HALF_Y: f32 = 768.0;
/// Depth of the ring of houses around it.
const RING: f32 = 256.0;
const WALL: f32 = 16.0;
const SKY: f32 = 704.0;
/// Half width of a street.
const STREET: f32 = 160.0;

/// The market: `COLS × ROWS` tiles of `TILE` units, `PITCH` apart, the first tile's corner at
/// `MARKET`. `gm_stall_grid` carries the same numbers to the zone.
pub const COLS: u32 = 6;
pub const ROWS: u32 = 5;
pub const TILE: f32 = 128.0;
pub const PITCH: f32 = 160.0;
const MARKET: [f32; 2] = [48.0, -384.0];
/// The smithy (ITEMS.md 6.6): the middle of the hearth's back, against the south houses.
const SMITHY: [f32; 2] = [268.0, -764.0];

/// A house: a half-timbered box with a tiled roof leaning towards the square.
/// `side` 0 north, 1 south, 2 east, 3 west; `a..b` along the wall.
fn house(m: &mut Map, side: u8, a: f32, b: f32, height: f32, timber: bool) {
    let wall = if timber {
        "timber_wall"
    } else {
        "plaster_wall"
    };
    let rise = 96.0;
    let eave = 24.0;
    match side {
        0 | 1 => {
            let s = if side == 0 { 1.0 } else { -1.0 };
            let (front, back) = (s * HALF_Y, s * (HALF_Y + RING));
            let (y0, y1) = if front < back {
                (front, back)
            } else {
                (back, front)
            };
            m.boxb(
                [a, y0, 0.0],
                [b, y1, height],
                wall,
                "trim_dark",
                "trim_dark",
            );
            // A stone plinth so the walls do not start at the cobbles.
            m.boxb(
                [a, if s > 0.0 { y0 - 4.0 } else { y1 }, 0.0],
                [b, if s > 0.0 { y0 } else { y1 + 4.0 }, 24.0],
                "floor_stone",
                "floor_stone",
                "floor_stone",
            );
            m.ramp_y(
                front - s * eave,
                back,
                a - 8.0,
                b + 8.0,
                height + 16.0,
                height + 16.0 + rise,
                "roof_tile",
            );
        }
        _ => {
            let s = if side == 2 { 1.0 } else { -1.0 };
            let (front, back) = (s * HALF_X, s * (HALF_X + RING));
            let (x0, x1) = if front < back {
                (front, back)
            } else {
                (back, front)
            };
            m.boxb(
                [x0, a, 0.0],
                [x1, b, height],
                wall,
                "trim_dark",
                "trim_dark",
            );
            m.boxb(
                [if s > 0.0 { x0 - 4.0 } else { x1 }, a, 0.0],
                [if s > 0.0 { x0 } else { x1 + 4.0 }, b, 24.0],
                "floor_stone",
                "floor_stone",
                "floor_stone",
            );
            m.ramp_x(
                front - s * eave,
                back,
                a - 8.0,
                b + 8.0,
                height + 16.0,
                height + 16.0 + rise,
                "roof_tile",
            );
        }
    }
}

/// Houses along one side between `from` and `to`, leaving the street in the middle open.
fn row(m: &mut Map, side: u8, from: f32, to: f32, seed: usize) {
    let widths = [320.0f32, 256.0, 288.0, 224.0];
    let heights = [224.0f32, 176.0, 256.0, 208.0, 192.0];
    let mut at = from;
    let mut i = seed;
    while at < to - 1.0 {
        let mut w = widths[i % widths.len()];
        // Stop at the street, and do not leave a sliver at the corner.
        let limit = if at < -STREET { -STREET } else { to };
        if at + w > limit - 96.0 {
            w = limit - at;
        }
        house(m, side, at, at + w, heights[i % heights.len()], i % 3 != 1);
        at += w;
        if (at - (-STREET)).abs() < 1.0 {
            at = STREET;
        }
        i += 1;
    }
}

/// The smithy's hearth, anvil and trough, the hearth's back against `y` and its mouth
/// opening towards +Y, centred on `x`.
fn smithy(m: &mut Map, x: f32, y: f32) {
    let stone = |m: &mut Map, mins: [f32; 3], maxs: [f32; 3]| {
        m.boxb(mins, maxs, "soot_stone", "floor_stone", "floor_stone");
    };
    // The hearth's floor, its bed of coals, two cheeks, the back, the lintel, the chimney.
    stone(m, [x - 48.0, y, 0.0], [x + 48.0, y + 64.0, 16.0]);
    m.boxb(
        [x - 32.0, y + 12.0, 16.0],
        [x + 32.0, y + 52.0, 20.0],
        "coals",
        "coals",
        "coals",
    );
    stone(m, [x - 48.0, y, 16.0], [x - 32.0, y + 64.0, 72.0]);
    stone(m, [x + 32.0, y, 16.0], [x + 48.0, y + 64.0, 72.0]);
    stone(m, [x - 32.0, y, 16.0], [x + 32.0, y + 12.0, 72.0]);
    stone(m, [x - 48.0, y, 72.0], [x + 48.0, y + 64.0, 88.0]);
    m.boxb(
        [x - 20.0, y, 88.0],
        [x + 20.0, y + 40.0, 168.0],
        "wall_brick",
        "trim_dark",
        "wall_brick",
    );
    // The anvil: an iron block with its horn, on an oak stump, before the hearth.
    let (ax, ay) = (x - 8.0, y + 124.0);
    m.boxb(
        [ax - 14.0, ay - 14.0, 0.0],
        [ax + 14.0, ay + 14.0, 16.0],
        "trim_dark",
        "ramp_wood",
        "trim_dark",
    );
    m.boxb(
        [ax - 30.0, ay - 10.0, 16.0],
        [ax + 22.0, ay + 10.0, 30.0],
        "metal_panel",
        "metal_panel",
        "metal_panel",
    );
    m.boxb(
        [ax + 22.0, ay - 6.0, 20.0],
        [ax + 42.0, ay + 6.0, 28.0],
        "metal_panel",
        "metal_panel",
        "metal_panel",
    );
    // The quench trough at the hearth's west cheek.
    m.boxb(
        [x - 84.0, y + 16.0, 0.0],
        [x - 52.0, y + 56.0, 22.0],
        "trim_dark",
        "metal_panel",
        "trim_dark",
    );
}

/// The smithy's entities (after the brushes: the world is one block): the fire's light
/// inside the mouth, and the `gm_forge` at it.
fn smithy_entities(m: &mut Map, x: f32, y: f32) {
    m.light(x, y + 32.0, 44.0, 110, [255, 130, 40]);
    m.entity(&[
        ("classname", "gm_forge".into()),
        ("origin", format!("{x} {} 0", y + 72.0)),
        ("angle", "90".into()),
    ]);
}

/// The crouch yard (MODES.md 12, 2026-10-22), in the gated north street: a garden wall
/// across it, `YARD_WALL` high, with a crawl hole 40 u high that only a crouch (28 u) goes
/// through, and before the wall a stack of crates `YARD_CRATES` high, which a jump (45.6 u)
/// does not reach and a crouch-jump (59.6 u) does; from the crates a crouch-jump clears
/// the wall (52 u more).
const YARD_WALL: f32 = 104.0;
const YARD_CRATES: f32 = 52.0;

fn crouch_yard(m: &mut Map) {
    let (y0, y1) = (896.0f32, 912.0f32);
    let (hole0, hole1, hole_top) = (-112.0f32, -48.0f32, 40.0f32);
    m.boxb(
        [-STREET, y0, 0.0],
        [hole0, y1, YARD_WALL],
        "wall_brick",
        "floor_stone",
        "wall_brick",
    );
    m.boxb(
        [hole1, y0, 0.0],
        [STREET, y1, YARD_WALL],
        "wall_brick",
        "floor_stone",
        "wall_brick",
    );
    m.boxb(
        [hole0, y0, hole_top],
        [hole1, y1, YARD_WALL],
        "wall_brick",
        "floor_stone",
        "trim_dark",
    );
    m.boxb(
        [32.0, 784.0, 0.0],
        [128.0, y0, YARD_CRATES],
        "ramp_wood",
        "ramp_wood",
        "ramp_wood",
    );
}

/// The afternoon sun over the square, the blue dome in its shadows.
const BAKE: Bake = Bake {
    sun: Some(Sun {
        light: 230,
        mangle: [38.0, -52.0, 0.0],
        color: [255, 242, 214],
        dome: 70,
        dome_color: [170, 195, 255],
        penumbra: 0,
    }),
    ..Bake::indoors(18, [170, 185, 220])
};

/// A clear sky warm at the horizon, and a haze a notch darker than it: a quarter of it at
/// 2,900 units. (The horizon's own colour at 0.00012 washed out every dark wall a street
/// away: seen in the first captures, LOOK.md 14.4.)
const AIR: Air = Air {
    sky: Some(([58, 112, 190], [232, 200, 160])),
    sun_color: Some([255, 226, 178]),
    fog: Some((0.0001, [196, 172, 142])),
};

/// The town as `.map` text.
pub fn generate() -> String {
    let mut m = Map::new();
    m.comment(&[
        "gamengine town: the market square. Generated by `gm-tools map gen-town`:",
        "edit the generator (crates/gm-tools/src/town.rs), not this file.",
    ]);
    m.worldspawn("town", &BAKE, &AIR);

    // The shell: the ground, and sky on every side and above. The houses stand inside it.
    let (ox, oy) = (HALF_X + RING, HALF_Y + RING);
    m.boxb(
        [-ox - WALL, -oy - WALL, -WALL],
        [ox + WALL, oy + WALL, 0.0],
        "cobble",
        "cobble",
        "cobble",
    );
    m.boxb(
        [-ox - WALL, -oy - WALL, SKY],
        [ox + WALL, oy + WALL, SKY + WALL],
        "sky_day",
        "sky_day",
        "sky_day",
    );
    m.boxb(
        [-ox - WALL, -oy - WALL, 0.0],
        [-ox, oy + WALL, SKY],
        "sky_day",
        "sky_day",
        "sky_day",
    );
    m.boxb(
        [ox, -oy - WALL, 0.0],
        [ox + WALL, oy + WALL, SKY],
        "sky_day",
        "sky_day",
        "sky_day",
    );
    m.boxb(
        [-ox, -oy - WALL, 0.0],
        [ox, -oy, SKY],
        "sky_day",
        "sky_day",
        "sky_day",
    );
    m.boxb(
        [-ox, oy, 0.0],
        [ox, oy + WALL, SKY],
        "sky_day",
        "sky_day",
        "sky_day",
    );

    // Houses on all four sides; the corners belong to the north and south rows.
    row(&mut m, 0, -ox, ox, 0);
    row(&mut m, 1, -ox, ox, 2);
    row(&mut m, 2, -HALF_Y, HALF_Y, 1);
    row(&mut m, 3, -HALF_Y, HALF_Y, 3);

    // A gate closes each street at the town wall.
    for (x0, y0, x1, y1) in [
        (-STREET, oy - 24.0, STREET, oy),
        (-STREET, -oy, STREET, -oy + 24.0),
        (ox - 24.0, -STREET, ox, STREET),
        (-ox, -STREET, -ox + 24.0, STREET),
    ] {
        m.boxb(
            [x0, y0, 0.0],
            [x1, y1, 208.0],
            "ramp_wood",
            "trim_dark",
            "trim_dark",
        );
        // The arch over it.
        m.boxb(
            [x0, y0, 208.0],
            [x1, y1, 256.0],
            "wall_brick",
            "floor_stone",
            "wall_brick",
        );
    }

    // The well, west of the middle: a low stone ring.
    let (wx, wy, r, t) = (-352.0f32, 64.0f32, 56.0f32, 12.0f32);
    for (x0, y0, x1, y1) in [
        (wx - r, wy - r, wx + r, wy - r + t),
        (wx - r, wy + r - t, wx + r, wy + r),
        (wx - r, wy - r + t, wx - r + t, wy + r - t),
        (wx + r - t, wy - r + t, wx + r, wy + r - t),
    ] {
        m.boxb(
            [x0, y0, 0.0],
            [x1, y1, 36.0],
            "floor_stone",
            "floor_stone",
            "floor_stone",
        );
    }
    m.boxb(
        [wx - r + t, wy - r + t, 0.0],
        [wx + r - t, wy + r - t, 6.0],
        "trim_dark",
        "metal_panel",
        "trim_dark",
    );
    // Its roof on two posts.
    for px in [wx - r + 2.0, wx + r - 10.0] {
        m.boxb(
            [px, wy - 4.0, 36.0],
            [px + 8.0, wy + 4.0, 120.0],
            "ramp_wood",
            "ramp_wood",
            "ramp_wood",
        );
    }
    m.boxb(
        [wx - r - 8.0, wy - 28.0, 120.0],
        [wx + r + 8.0, wy + 28.0, 128.0],
        "roof_tile",
        "roof_tile",
        "ramp_wood",
    );

    // The crouch yard in the north street (MODES.md 12).
    crouch_yard(&mut m);

    // The town board, by the market: two posts and the board between them.
    let (bx, by) = (-64.0f32, -560.0f32);
    for px in [bx - 56.0, bx + 48.0] {
        m.boxb(
            [px, by - 4.0, 0.0],
            [px + 8.0, by + 4.0, 104.0],
            "ramp_wood",
            "ramp_wood",
            "ramp_wood",
        );
    }
    m.boxb(
        [bx - 48.0, by - 3.0, 32.0],
        [bx + 48.0, by + 3.0, 96.0],
        "ramp_wood",
        "ramp_wood",
        "ramp_wood",
    );

    // The smithy (ITEMS.md 6.6, 2026-10-19): on the square by the mouth of the dummies'
    // street, against the south houses, so a body that has counted its damage walks out
    // of the street into it. The hearth: a stone block whose mouth opens north, with a
    // bed of coals and a chimney; the anvil on its stump before it; a quench trough at
    // its side. The `gm_forge` marks the mouth: a craft is made within FORGE_REACH of it.
    smithy(&mut m, SMITHY[0], SMITHY[1]);

    // The market: one marked flagstone per stall tile.
    for row in 0..ROWS {
        for col in 0..COLS {
            m.tile(
                [
                    MARKET[0] + col as f32 * PITCH,
                    MARKET[1] + row as f32 * PITCH,
                ],
                TILE,
                0.0,
                1.0,
                "trim_dark",
                "market_tile",
            );
        }
    }

    // A few lamps under the eaves: the sun does the rest.
    for (x, y) in [
        (-960.0f32, 700.0f32),
        (960.0, 700.0),
        (-960.0, -700.0),
        (960.0, -700.0),
    ] {
        m.light(x, y, 150.0, 200, [255, 190, 120]);
    }
    m.light(wx, wy, 100.0, 120, [255, 220, 170]);
    smithy_entities(&mut m, SMITHY[0], SMITHY[1]);

    m.entity(&[
        ("classname", "gm_stall_grid".into()),
        // The centre of tile (0, 0), on the ground.
        (
            "origin",
            format!("{} {} 0", MARKET[0] + TILE / 2.0, MARKET[1] + TILE / 2.0),
        ),
        ("cols", COLS.to_string()),
        ("rows", ROWS.to_string()),
        ("pitch", PITCH.to_string()),
        ("tile", TILE.to_string()),
        // Stall keepers face west, towards the open half of the square.
        ("angle", "180".into()),
    ]);

    // Arrivals: a grid over the open western half, clear of the well.
    for iy in 0..11 {
        for ix in 0..12 {
            let (x, y) = (-960.0 + ix as f32 * 80.0, -700.0 + iy as f32 * 140.0);
            if (x - wx).abs() < r + 40.0 && (y - wy).abs() < r + 40.0 {
                continue;
            }
            m.spawn(x, y, 40.0, 0, 0);
        }
    }
    // The town's people (COMPANIONS.md 8.1, 2026-10-06): three training dummies in the
    // gated south street behind the board, a triangle with its point towards the square,
    // facing whoever walks in from it, to count one's damage on (the director,
    // 2026-10-06: the one dummy on the green north of the market was out of the way).
    // The trainer stood beside the board until 2026-10-20 (MATRIX.md 20).
    // The smith stands north-east of his anvil, facing it, out of the forge's reach so
    // that E by him is his shop and E at the hearth the forge (ITEMS.md 6.6).
    // The sparring master (SKILLS.md 5) stands at the street's south end: the yard, the
    // ladder's first step.
    for (creature, encounter, x, y, yaw) in [
        ("dummy", "dummy", 0.0f32, -830.0f32, 90),
        ("dummy", "dummy", -90.0, -940.0, 90),
        ("dummy", "dummy", 90.0, -940.0, 90),
        ("smith", "smith", 376.0, -616.0, 205),
        ("yard_master", "yard", 0.0, -960.0, 90),
    ] {
        m.entity(&[
            ("classname", "gm_creature".into()),
            ("origin", format!("{x} {y} 40")),
            ("angle", yaw.to_string()),
            ("creature", creature.into()),
            ("encounter", encounter.into()),
        ]);
    }

    // The start of the offline client and of the benchmarks: the south-west corner, looking
    // across the square.
    m.entity(&[
        ("classname", "info_player_start".into()),
        ("origin", "-940 -660 40".into()),
        ("angle", "32".into()),
    ]);
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_town_has_its_market_its_spawns_and_balanced_blocks() {
        let text = generate();
        assert_eq!(text.matches("{\n").count(), text.matches("}\n").count());
        assert_eq!(text.matches("market_tile").count(), (COLS * ROWS) as usize);
        assert_eq!(text.matches("\"gm_stall_grid\"").count(), 1);
        assert!(text.matches("\"gm_spawn\"").count() >= 120);
        assert_eq!(text.matches("\"info_player_start\"").count(), 1);
        assert_eq!(text.matches("\"gm_creature\"").count(), 5);
        assert_eq!(text.matches("\"gm_forge\"").count(), 1);
        assert!(text.contains("\"creature\" \"smith\""));
        assert!(text.contains("\"creature\" \"yard_master\""));
        assert!(text.contains("\"_sunlight\" \"230\""));
        // Exactly one worldspawn block, closed before the first entity.
        let ws = text.find("\"classname\" \"worldspawn\"").unwrap();
        let first = text.find("\"classname\" \"light\"").unwrap();
        assert!(ws < first);
        assert_eq!(text, generate(), "the generator is deterministic");
    }
}
