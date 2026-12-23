//! The Square and what opens on it: the well, the signposts, the altar under the Bell
//! Tower, the tavern's front, the lanterns; the smithy (ITEMS.md 6.6); the market
//! (ECONOMY.md 7).

use super::{COLS, MARK, MARKET, PITCH, ROWS, TILE, block, surf};
use crate::mapgen::{Fire, Map};

/// A signpost: where it stands, and its arms: the way each points and the words key of the
/// place it names (`assets/words/en.toml`).
pub struct Signpost {
    pub at: [f32; 2],
    pub arms: &'static [(i32, &'static str)],
}

/// At the well an arm for each way out; one at the arch, one at the head of each road.
pub const SIGNPOSTS: &[Signpost] = &[
    Signpost {
        at: [80.0, -80.0],
        arms: &[
            (90, "place.dungeon_road.name"),
            (0, "place.arena_gate.name"),
            (180, "place.smithy.name"),
            (270, "place.yard.name"),
        ],
    },
    Signpost {
        at: [144.0, -400.0],
        arms: &[(150, "place.smithy.name"), (55, "place.market.name")],
    },
    Signpost {
        at: [448.0, 96.0],
        arms: &[(0, "place.arena_gate.name"), (60, "place.market.name")],
    },
    Signpost {
        at: [96.0, 400.0],
        arms: &[(90, "place.dungeon_road.name")],
    },
];

/// Where the trees stand, and the table before the tavern (the models are `props`').
pub const TREES: &[[f32; 2]] = &[[-430.0, -370.0], [440.0, -280.0]];
pub const YARD_TREE: [f32; 2] = [-620.0, -720.0];
pub const TABLE: [f32; 2] = [392.0, -400.0];

pub fn build(m: &mut Map) {
    well(m);
    for s in SIGNPOSTS {
        signpost(m, s);
    }
    altar(m);
    tavern(m);
    lanterns(m);
    smithy(m);
    market(m);
}

/// The well at the origin: an eight-sided ring of stone, water in it, a roof on two posts.
fn well(m: &mut Map) {
    m.detail(|m| {
        let (r, half) = (50.0f32, 22.0);
        for i in 0..8 {
            let yaw = i as f32 * 45.0;
            let (sin, cos) = yaw.to_radians().sin_cos();
            let snap = |v: f32| (v * 16.0).round() / 16.0;
            m.obb(
                [snap(r * cos), snap(r * sin), 0.0],
                [6.0, half],
                36.0,
                yaw,
                surf::HEARTH,
                surf::PLINTH,
                surf::PLINTH,
            );
        }
        m.disc([0.0, 0.0], 48.0, 8, [0.0, 10.0], surf::DARK, surf::IRON);
        for x in [-50.0, 42.0] {
            block(m, [x, -4.0, 36.0], [x + 8.0, 4.0, 112.0], surf::WOOD);
        }
        block(m, [-42.0, -3.0, 88.0], [42.0, 3.0, 94.0], surf::WOOD);
        m.gable_x(
            -62.0,
            62.0,
            -36.0,
            36.0,
            112.0,
            144.0,
            surf::ROOF,
            surf::WOOD,
        );
    });
}

fn signpost(m: &mut Map, s: &Signpost) {
    let [x, y] = s.at;
    m.detail(|m| {
        block(
            m,
            [x - 3.0, y - 3.0, 0.0],
            [x + 3.0, y + 3.0, 96.0],
            surf::WOOD,
        );
        for (i, (yaw, _)) in s.arms.iter().enumerate() {
            let yaw = *yaw as f32;
            let (sin, cos) = yaw.to_radians().sin_cos();
            m.obb(
                [
                    x + (22.0 * cos).round(),
                    y + (22.0 * sin).round(),
                    80.0 - 12.0 * (i % 4) as f32,
                ],
                [20.0, 1.5],
                10.0,
                yaw,
                surf::WOOD,
                surf::BEAM,
                surf::BEAM,
            );
        }
    });
    // A sign an arm, all at the post: `angle` is the way the arm points.
    for (yaw, text) in s.arms {
        m.sign(text, [x, y, MARK], *yaw);
    }
}

/// The altar in the Square's north-west corner: a stone table on a low step, a fire at
/// either end, room before it to kneel.
fn altar(m: &mut Map) {
    let (x, y) = (-432.0, 400.0);
    m.boxb(
        [x - 72.0, y - 40.0, 0.0],
        [x + 72.0, 448.0, 8.0],
        surf::PLINTH,
        surf::GATE,
        surf::PLINTH,
    );
    m.boxb(
        [x - 32.0, y - 8.0, 8.0],
        [x + 32.0, y + 24.0, 44.0],
        surf::GATE,
        surf::ALTAR,
        surf::GATE,
    );
    // The slab behind it, tall enough to be found from across the Square.
    m.boxb(
        [x - 40.0, 436.0, 8.0],
        [x + 40.0, 444.0, 136.0],
        surf::ALTAR,
        surf::CAP,
        surf::CAP,
    );
    for s in [-1.0f32, 1.0] {
        let bx = x + 56.0 * s;
        block(
            m,
            [bx - 9.0, y - 1.0, 8.0],
            [bx + 9.0, y + 17.0, 44.0],
            surf::IRON,
        );
        m.fire(&Fire {
            at: [bx, y + 8.0, 56.0],
            light: 160,
            color: [150, 200, 255],
            size: 1.0,
        });
    }
    m.altar([x, 368.0, 8.0 + MARK]);
}

/// The tavern's door on the Square's south side, lit windows beside it, a sign over it.
fn tavern(m: &mut Map) {
    let y = -448.0;
    m.detail(|m| {
        for x in [212.0, 356.0] {
            block(m, [x, y, 40.0], [x + 36.0, y + 6.0, 92.0], surf::LAMP);
        }
    });
    hanging_sign(m, [252.0, y], true);
    // The smithy's hangs at the corner of the house north of it.
    hanging_sign(m, [-512.0, 244.0], false);
}

/// A board on a bracket, standing out from a wall: north of a wall that faces north,
/// else east of one that faces east.
fn hanging_sign(m: &mut Map, [x, y]: [f32; 2], north: bool) {
    let mut put = |a: [f32; 2], b: [f32; 2], z: [f32; 2], tex: &str| {
        let (mins, maxs) = if north {
            ([x + a[0], y + b[0], z[0]], [x + a[1], y + b[1], z[1]])
        } else {
            ([x + b[0], y + a[0], z[0]], [x + b[1], y + a[1], z[1]])
        };
        m.detail(|m| block(m, mins, maxs, tex));
    };
    put([-2.0, 2.0], [0.0, 56.0], [116.0, 120.0], surf::IRON);
    put([-2.0, 2.0], [16.0, 52.0], [82.0, 112.0], surf::WOOD);
}

/// A lantern on a post in each corner of the Square but the altar's, which has its fires.
fn lanterns(m: &mut Map) {
    for (x, y) in [(496.0, 432.0), (496.0, -432.0), (-496.0, -432.0)] {
        m.detail(|m| {
            block(
                m,
                [x - 4.0, y - 4.0, 0.0],
                [x + 4.0, y + 4.0, 104.0],
                surf::WOOD,
            );
            block(
                m,
                [x - 7.0, y - 7.0, 104.0],
                [x + 7.0, y + 7.0, 108.0],
                surf::CAP,
            );
            for (dx, dy) in [(-7.0, -7.0), (5.0, -7.0), (-7.0, 5.0), (5.0, 5.0)] {
                let (px, py) = (x + dx, y + dy);
                block(m, [px, py, 108.0], [px + 2.0, py + 2.0, 124.0], surf::CAP);
            }
            m.pyramid(
                [x - 9.0, y - 9.0],
                [x + 9.0, y + 9.0],
                124.0,
                134.0,
                surf::CAP,
                surf::CAP,
            );
        });
        m.fire(&Fire {
            at: [x, y, 114.0],
            light: 180,
            color: [255, 190, 120],
            size: 0.5,
        });
    }
}

/// The smithy: a shed open to the east, the hearth against its back with the mouth to the
/// Square, the anvil before the shed. The `gm_forge` marks the mouth: a craft is made
/// within FORGE_REACH of it, and the smith stands out of that, so that E by him is his
/// shop and E at the hearth the forge.
fn smithy(m: &mut Map) {
    let (back, front) = (-960.0, -736.0);
    m.ramp_x(front + 24.0, back, -224.0, 224.0, 152.0, 216.0, surf::ROOF);
    m.detail(|m| {
        for y in [-220.0, -78.0, 70.0, 212.0] {
            block(
                m,
                [front, y, 0.0],
                [front + 8.0, y + 8.0, 136.0],
                surf::WOOD,
            );
        }
        m.boxb(
            [front, -224.0, 124.0],
            [front + 8.0, 224.0, 136.0],
            surf::BEAM,
            surf::BEAM,
            surf::BEAM,
        );
        // Tools on the back wall.
        for i in 0..6 {
            let y = -184.0 + i as f32 * 22.0;
            let z = 60.0 - 8.0 * (i % 3) as f32;
            block(m, [back, y, z], [back + 3.0, y + 4.0, 92.0], surf::IRON);
        }
        block(
            m,
            [back, -196.0, 88.0],
            [back + 5.0, -56.0, 94.0],
            surf::WOOD,
        );
    });
    hearth(m, back, 64.0);
    anvil(m, -712.0, -60.0);
    // The quench trough by the hearth.
    m.boxb(
        [back + 8.0, 136.0, 0.0],
        [back + 40.0, 184.0, 22.0],
        surf::WOOD,
        surf::IRON,
        surf::WOOD,
    );
    m.entity(&[
        ("classname", "gm_forge".into()),
        ("origin", "-800 64 0".into()),
        ("angle", "0".into()),
    ]);
}

/// The hearth, its back at `x` and its mouth towards +X, its middle at `y`.
fn hearth(m: &mut Map, x: f32, y: f32) {
    let mut stone = |mins: [f32; 3], maxs: [f32; 3]| {
        m.boxb(mins, maxs, surf::HEARTH, surf::PLINTH, surf::PLINTH);
    };
    // (The client's fire burns 40 behind the `gm_forge`, 9 to either side.)
    let (w, front, bed) = (56.0, x + 152.0, x + 72.0);
    stone([x, y - w, 0.0], [front, y + w, 20.0]);
    stone([bed, y - w, 20.0], [front, y - w + 16.0, 80.0]);
    stone([bed, y + w - 16.0, 20.0], [front, y + w, 80.0]);
    stone([x, y - w, 20.0], [bed, y + w, 80.0]);
    stone([x, y - w, 80.0], [front, y + w, 100.0]);
    m.boxb(
        [bed, y - w + 16.0, 20.0],
        [front - 12.0, y + w - 16.0, 26.0],
        surf::COALS,
        surf::COALS,
        surf::COALS,
    );
    // The chimney, through the shed's roof and over the house behind.
    m.boxb(
        [x + 16.0, y - 28.0, 100.0],
        [x + 72.0, y + 28.0, 360.0],
        surf::CHIMNEY,
        surf::CAP,
        surf::CHIMNEY,
    );
    m.fire(&Fire {
        at: [front - 32.0, y, 48.0],
        light: 640,
        color: [255, 130, 40],
        size: 1.4,
    });
}

fn anvil(m: &mut Map, x: f32, y: f32) {
    m.boxb(
        [x - 14.0, y - 14.0, 0.0],
        [x + 14.0, y + 14.0, 16.0],
        surf::WOOD,
        surf::WOOD,
        surf::WOOD,
    );
    m.detail(|m| {
        block(
            m,
            [x - 10.0, y - 22.0, 16.0],
            [x + 10.0, y + 30.0, 30.0],
            surf::IRON,
        );
        block(
            m,
            [x - 6.0, y - 42.0, 20.0],
            [x + 6.0, y - 22.0, 28.0],
            surf::IRON,
        );
    });
}

/// The market: one marked flag a stall tile, awnings over some of them, the grid.
fn market(m: &mut Map) {
    let centre = |col: u32, row: u32| {
        (
            MARKET[0] + col as f32 * PITCH,
            MARKET[1] + row as f32 * PITCH,
        )
    };
    for row in 0..ROWS {
        for col in 0..COLS {
            let (x, y) = centre(col, row);
            let corner = [x - TILE / 2.0, y - TILE / 2.0];
            m.tile(corner, TILE, -1.0, 0.0, surf::CAP, surf::TILE);
        }
    }
    for (col, row) in [(0, 0), (2, 0), (4, 0), (3, 2), (5, 2), (0, 4)] {
        let (x, y) = centre(col, row);
        awning(m, x, y);
    }
    m.entity(&[
        ("classname", "gm_stall_grid".into()),
        ("origin", format!("{} {} 0", MARKET[0], MARKET[1])),
        ("cols", COLS.to_string()),
        ("rows", ROWS.to_string()),
        ("pitch", PITCH.to_string()),
        ("tile", TILE.to_string()),
        // Keepers face south, to the Arena Road and the Square.
        ("angle", "270".into()),
    ]);
}

/// A striped awning over a tile, higher at the back: cloth, and posts nobody bumps into.
fn awning(m: &mut Map, x: f32, y: f32) {
    m.cloth(|m| {
        for i in 0..4 {
            let x0 = x - 64.0 + i as f32 * 32.0;
            let tex = surf::AWNING[i % 2];
            let (low, high, front, back) = (92.0, 112.0, y - 60.0, y + 60.0);
            let faces = [
                (
                    [x0, front, low],
                    [x0 + 32.0, front, low],
                    [x0, back, high],
                    tex,
                ),
                (
                    [x0, front, low + 3.0],
                    [x0 + 32.0, front, low + 3.0],
                    [x0, back, high + 3.0],
                    tex,
                ),
                ([x0, front, low], [x0, back, high], [x0, front, high], tex),
                (
                    [x0 + 32.0, front, low],
                    [x0 + 32.0, back, high],
                    [x0 + 32.0, front, high],
                    tex,
                ),
                (
                    [x0, front, low],
                    [x0 + 32.0, front, low],
                    [x0, front, high],
                    tex,
                ),
                (
                    [x0, back, low],
                    [x0 + 32.0, back, low],
                    [x0, back, high],
                    tex,
                ),
            ];
            m.convex(&faces, [x0 + 16.0, y, (low + high + 3.0) * 0.5]);
            // Its hem.
            block(
                m,
                [x0, front - 2.0, low - 10.0],
                [x0 + 32.0, front, low + 3.0],
                tex,
            );
        }
        for (dx, dy, top) in [
            (-66.0, -60.0, 92.0),
            (62.0, -60.0, 92.0),
            (-66.0, 56.0, 112.0),
            (62.0, 56.0, 112.0),
        ] {
            let (px, py) = (x + dx, y + dy);
            block(m, [px, py, 0.0], [px + 4.0, py + 4.0, top], surf::WOOD);
        }
    });
}
