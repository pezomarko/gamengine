//! The Square and what opens on it: the well, the signposts, the altar under the Bell
//! Tower, the tavern's front, the lanterns; the smithy (ITEMS.md 6.6); the market
//! (ECONOMY.md 7).
//!
//! What the pack has a model of (the well's roof, a signpost, a lantern, a hanging sign,
//! the anvil, the smith's tools: `props`) is built here all the same, of the brushes it
//! was before the client drew models, and unseen (`unseen`): they are what a body walks
//! into and what shadows the ground, so nothing of the town moved when the models came
//! (LOOK.md 17).

use super::props::core_texture as unseen;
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
/// The well's roof as the pack's model: its posts 32 units either side of its middle
/// stand, at this size, where the well's own do (46 either side).
pub const WELL_ROOF: f32 = 1.45;
/// The tavern's sign, north of a wall that faces north; the smithy's, east of one that
/// faces east: where the bracket leaves the wall.
pub const TAVERN_SIGN: [f32; 2] = [252.0, -448.0];
pub const SMITHY_SIGN: [f32; 2] = [-512.0, 244.0];
/// The smithy's back wall (it faces east) and its anvil.
pub const SMITHY_BACK: f32 = -960.0;
pub const ANVIL: [f32; 2] = [-712.0, -60.0];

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

/// The well at the origin: an eight-sided ring of stone, water in it, a roof on two posts
/// (the model's posts stand where these do: `WELL_ROOF`).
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
        // The posts, the windlass and the roof: `well_roof` is drawn over them.
        let (wood, roof) = (unseen(surf::WOOD), unseen(surf::ROOF));
        for x in [-50.0, 42.0] {
            block(m, [x, -4.0, 36.0], [x + 8.0, 4.0, 112.0], wood);
        }
        block(m, [-42.0, -3.0, 88.0], [42.0, 3.0, 94.0], wood);
        m.gable_x(-62.0, 62.0, -36.0, 36.0, 112.0, 144.0, roof, wood);
    });
}

/// How high the foot of a signpost's `i`th arm is: a board 10 high and 40 long, from 2
/// units off the post's axis the way its `gm_sign` points; the words belong on it.
pub fn arm_foot(i: usize) -> f32 {
    80.0 - 12.0 * (i % 4) as f32
}

fn signpost(m: &mut Map, s: &Signpost) {
    let [x, y] = s.at;
    // (A `sign_post` and a `sign_arm` an arm are drawn over these.)
    let (wood, beam) = (unseen(surf::WOOD), unseen(surf::BEAM));
    m.detail(|m| {
        block(m, [x - 3.0, y - 3.0, 0.0], [x + 3.0, y + 3.0, 96.0], wood);
        for (i, (yaw, _)) in s.arms.iter().enumerate() {
            let yaw = *yaw as f32;
            let (sin, cos) = yaw.to_radians().sin_cos();
            m.obb(
                [
                    x + (22.0 * cos).round(),
                    y + (22.0 * sin).round(),
                    arm_foot(i),
                ],
                [20.0, 1.5],
                10.0,
                yaw,
                wood,
                beam,
                beam,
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
    hanging_sign(m, TAVERN_SIGN, true);
    // The smithy's hangs at the corner of the house north of it.
    hanging_sign(m, SMITHY_SIGN, false);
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
    // (A `sign_hanging` is drawn over these.)
    put([-2.0, 2.0], [0.0, 56.0], [116.0, 120.0], unseen(surf::IRON));
    put([-2.0, 2.0], [16.0, 52.0], [82.0, 112.0], unseen(surf::WOOD));
}

/// A lantern on a post in each corner of the Square but the altar's, which has its fires:
/// where each stands and the way its lamp hangs, towards the well. The post is drawn by
/// `lantern_post`, `LANTERN_SCALE` times the pack's size, and the fire burns in its lamp.
pub const LANTERNS: [([f32; 2], f32); 3] = [
    ([496.0, 432.0], 225.0),
    ([496.0, -432.0], 135.0),
    ([-496.0, -432.0], 45.0),
];
pub const LANTERN_SCALE: f32 = 1.3;
/// The lamp of a `lantern_post` at that size: out from the post, and up.
const LAMP: [f32; 2] = [43.0, 96.0];

fn lanterns(m: &mut Map) {
    let cap = unseen(surf::CAP);
    for ([x, y], yaw) in LANTERNS {
        m.detail(|m| {
            block(
                m,
                [x - 4.0, y - 4.0, 0.0],
                [x + 4.0, y + 4.0, 104.0],
                unseen(surf::WOOD),
            );
            block(m, [x - 7.0, y - 7.0, 104.0], [x + 7.0, y + 7.0, 108.0], cap);
            for (dx, dy) in [(-7.0, -7.0), (5.0, -7.0), (-7.0, 5.0), (5.0, 5.0)] {
                let (px, py) = (x + dx, y + dy);
                block(m, [px, py, 108.0], [px + 2.0, py + 2.0, 124.0], cap);
            }
            m.pyramid(
                [x - 9.0, y - 9.0],
                [x + 9.0, y + 9.0],
                124.0,
                134.0,
                cap,
                cap,
            );
        });
        let (sin, cos) = yaw.to_radians().sin_cos();
        m.fire(&Fire {
            at: [
                x + (LAMP[0] * cos).round(),
                y + (LAMP[0] * sin).round(),
                LAMP[1],
            ],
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
    let (back, front) = (SMITHY_BACK, -736.0);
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
        // Tools on the back wall (`tool_rack`s are drawn over them).
        for i in 0..6 {
            let y = -184.0 + i as f32 * 22.0;
            let z = 60.0 - 8.0 * (i % 3) as f32;
            let iron = unseen(surf::IRON);
            block(m, [back, y, z], [back + 3.0, y + 4.0, 92.0], iron);
        }
        block(
            m,
            [back, -196.0, 88.0],
            [back + 5.0, -56.0, 94.0],
            unseen(surf::WOOD),
        );
    });
    hearth(m, back, 64.0);
    anvil(m, ANVIL[0], ANVIL[1]);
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

/// The anvil on its log (`anvil_log` is drawn over it, its horn to the south). The iron
/// is the brushes it was, 72 units long with the horn where the model is 30: cut to the
/// model's length the nav grid gained three nodes (3,919 for 3,916), so it is not cut,
/// and a body meets iron it does not see for 15 units north of the model and 27 south, at
/// the knee. (The log was a brush of the world and is a detail now: unseen, it would cut
/// a hole in the floor it stands on.)
fn anvil(m: &mut Map, x: f32, y: f32) {
    let (wood, iron) = (unseen(surf::WOOD), unseen(surf::IRON));
    m.detail(|m| {
        block(
            m,
            [x - 14.0, y - 14.0, 0.0],
            [x + 14.0, y + 14.0, 16.0],
            wood,
        );
        block(
            m,
            [x - 10.0, y - 22.0, 16.0],
            [x + 10.0, y + 30.0, 30.0],
            iron,
        );
        block(
            m,
            [x - 6.0, y - 42.0, 20.0],
            [x + 6.0, y - 22.0, 28.0],
            iron,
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
    // Awnings on the houses round it, over their doors. None over a tile: a stall brings
    // its own roof.
    for x in [672.0, 928.0, 1200.0, 1472.0] {
        awning(m, |a, d, z| [x + a, 1056.0 - d, z]);
    }
    for y in [416.0, 672.0, 928.0] {
        awning(m, |a, d, z| [1600.0 - d, y + a, z]);
    }
    for y in [744.0, 952.0] {
        awning(m, |a, d, z| [512.0 + d, y + a, z]);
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

/// A striped awning on a wall: `at` turns a place along the wall, the way out from it and a
/// height into the map's. Cloth, with a hem at its low edge.
fn awning(m: &mut Map, at: impl Fn(f32, f32, f32) -> [f32; 3]) {
    let (wall, edge, low, high) = (0.0, 52.0, 100.0, 124.0);
    m.cloth(|m| {
        for i in 0..4 {
            let (a, b) = (-64.0 + i as f32 * 32.0, -32.0 + i as f32 * 32.0);
            let tex = surf::AWNING[i % 2];
            let faces = [
                (at(a, edge, low), at(b, edge, low), at(a, wall, high), tex),
                (
                    at(a, edge, low + 3.0),
                    at(b, edge, low + 3.0),
                    at(a, wall, high + 3.0),
                    tex,
                ),
                (at(a, wall, 0.0), at(a, edge, 0.0), at(a, wall, 64.0), tex),
                (at(b, wall, 0.0), at(b, edge, 0.0), at(b, wall, 64.0), tex),
                (at(a, wall, 0.0), at(b, wall, 0.0), at(a, wall, 64.0), tex),
                (at(a, edge, 0.0), at(b, edge, 0.0), at(a, edge, 64.0), tex),
            ];
            m.convex(&faces, at((a + b) * 0.5, 26.0, 113.5));
            let (p, q) = (at(a, edge, low - 10.0), at(b, edge + 2.0, low + 3.0));
            let least = [0, 1, 2].map(|k| p[k].min(q[k]));
            let most = [0, 1, 2].map(|k| p[k].max(q[k]));
            block(m, least, most, tex);
        }
    });
}
