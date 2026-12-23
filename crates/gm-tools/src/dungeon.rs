//! Generator for the tutorial dungeon (COMPANIONS.md 12, SKILLS.md 5, BUILDING.md "Maps"): a
//! staged descent. Five rooms from west to east, each 2 to 4 m lower than the last and each
//! built like the lesson it teaches, joined by stairs: the Threshold (the camp), the Gate (a
//! wall with one portal and a man in it), the Hall (pillars and overturned tables, a pack of
//! three), the Antechamber (low and green, two venomers on a gallery, the shrine in an alcove
//! they cannot see into) and the Warden's Chamber; behind its dais a passage goes down to the
//! altar, out of the Warden's sight and leash.
//!
//! The rooms are rectangles cut out of rock on a 32-unit grid (`SPACES`, `ROCK`); what stands
//! in them is written after. North is +y, and all heights are absolute.

use crate::mapgen::{Air, Bake, Collider, Fire, Map, Prop, Solid};
use crate::scenery::{self, Tier};

/// What each surface wears. The textures are today's (`assets/textures/base.wad`): the
/// true-colour tiles replace them here and nowhere else. The director's art direction for
/// that remap (2026-12-23): worn flagstones through the whole descent; cracked, glowing
/// ground around the Warden's dais (`CRACKED`) and nowhere else.
mod tex {
    /// Worn flagstones: every floor and every tread.
    pub const FLAGS: &str = "dungeon_floor";
    /// The cracked, glowing ground: the dais and the ring round it.
    pub const CRACKED: &str = "rune_stone";
    /// Walls: the rough rock of the camp and the Chamber, the gate's dressed blocks, the
    /// Hall's pale ashlar, the black damp stone of the Antechamber and the altar room.
    pub const ROUGH: &str = "dungeon_wall";
    pub const BLOCKS: &str = "cobble";
    pub const ASHLAR: &str = "floor_stone";
    pub const DAMP: &str = "soot_stone";
    pub const CEILING: &str = "dungeon_wall";
    /// Pillars: the Hall's, and the Warden's Chamber's.
    pub const PILLAR: &str = "dungeon_wall";
    pub const GREAT_PILLAR: &str = "soot_stone";
    /// The shrine, the altar and the frame of the way to it.
    pub const CARVED: &str = "floor_stone";
    /// Door frames, bases, cornices, risers.
    pub const TRIM: &str = "trim_dark";
    pub const IRON: &str = "metal_panel";
    pub const WOOD: &str = "ramp_wood";
    pub const CLOTH: &str = "roof_tile";
    pub const COALS: &str = "coals";
    /// What glows behind a grate: daylight, or the pale light over the altar.
    pub const GLOW: &str = "light_panel";
}

/// A rectangle on the ground: x0, y0, x1, y1, in units, on the 32 grid.
type Rect = [i32; 4];

/// A space cut out of the rock: a room, or a stretch of a stair with its own ceiling. The
/// floor is its lowest; steps and platforms stand on it.
struct Space {
    /// The room's `gm_area` key, or nothing for a stair.
    key: Option<&'static str>,
    rect: Rect,
    floor: f32,
    ceiling: f32,
    wall: &'static str,
}

const fn room(
    key: &'static str,
    rect: Rect,
    floor: f32,
    ceiling: f32,
    wall: &'static str,
) -> Space {
    Space {
        key: Some(key),
        rect,
        floor,
        ceiling,
        wall,
    }
}

const fn link(rect: Rect, floor: f32, ceiling: f32, wall: &'static str) -> Space {
    Space {
        key: None,
        rect,
        floor,
        ceiling,
        wall,
    }
}

const THRESHOLD: Space = room(
    "threshold",
    [-2048, -320, -1472, 320],
    0.0,
    288.0,
    tex::ROUGH,
);
const GATE: Space = room("gate", [-1472, -256, -832, 256], -64.0, 256.0, tex::BLOCKS);
const HALL: Space = room("hall", [-576, -448, 320, 448], -160.0, 128.0, tex::ASHLAR);
const ANTECHAMBER: Space = room(
    "antechamber",
    [576, -64, 1088, 576],
    -256.0,
    -96.0,
    tex::DAMP,
);
const CHAMBER: Space = room("warden", [576, -1280, 1728, -320], -384.0, 0.0, tex::ROUGH);
const ALTAR_ROOM: Space = room(
    "altar_room",
    [832, -2176, 1472, -1664],
    -448.0,
    -128.0,
    tex::DAMP,
);

/// The rooms in the order they are met, then the stairs between them.
const SPACES: [Space; 13] = [
    THRESHOLD,
    GATE,
    HALL,
    ANTECHAMBER,
    CHAMBER,
    ALTAR_ROOM,
    // The way out: a stair up to daylight behind the camp.
    link([-2304, -64, -2048, 64], 0.0, 256.0, tex::ROUGH),
    // Gate to Hall, its ceiling coming down with it.
    link([-832, -96, -704, 96], -160.0, 96.0, tex::BLOCKS),
    link([-704, -96, -576, 96], -160.0, 32.0, tex::BLOCKS),
    // Hall to Antechamber.
    link([320, 160, 448, 352], -256.0, 0.0, tex::ASHLAR),
    link([448, 160, 576, 352], -256.0, -96.0, tex::DAMP),
    // The broad stair to the Chamber, and the passage behind the dais.
    link([704, -320, 960, -64], -384.0, -96.0, tex::DAMP),
    link([1056, -1664, 1248, -1280], -448.0, -176.0, tex::ROUGH),
];

/// Rock left standing inside the rooms, floor to ceiling.
const ROCK: [Rect; 9] = [
    // Between the Threshold and the Gate, an opening of 6 m.
    [-1504, -320, -1472, -96],
    [-1504, 96, -1472, 320],
    // The gate's wall, its portal 5 m wide.
    [-1120, -256, -1056, -80],
    [-1120, 80, -1056, 256],
    // The Antechamber's north end is the shrine's alcove: rock west and east of it, and a
    // screen before the shrine that the gallery cannot see round. It opens to the south-west,
    // towards whoever comes down the stair.
    [576, 448, 704, 576],
    [928, 416, 1088, 576],
    [800, 416, 928, 448],
    // The Antechamber's south wall is the rock's own; these two narrow the way out of it.
    [576, -64, 640, -32],
    [1024, -64, 1088, -32],
];

/// The gate's portal: how high it stands, and the opening from the camp.
const PORTAL_TOP: f32 = 96.0;
const MOUTH_TOP: f32 = 176.0;

/// The gallery in the Antechamber: 2 m up along its east wall beside the way out, its flight
/// of steps at the NORTH end. With the steps to the south (built first) whoever keeps his
/// distance from the venomers backed down the stair and woke the Warden in the middle of
/// this fight: on 5 of 32 offline runs.
const GALLERY: Rect = [928, 0, 1088, 256];
const GALLERY_TOP: f32 = ANTECHAMBER.floor + 64.0;

/// The dais the Warden stands before, steps along its whole front.
const DAIS: Rect = [896, -1280, 1408, -1088];
const DAIS_TOP: f32 = CHAMBER.floor + 48.0;

/// The middles of the pillars, each 2 m square.
const HALL_PILLARS: [(f32, f32); 6] = [
    (-384.0, -256.0),
    (-384.0, 256.0),
    (-128.0, -288.0),
    (-128.0, 288.0),
    (128.0, -256.0),
    (128.0, 256.0),
];
const CHAMBER_PILLARS: [(f32, f32); 6] = [
    (832.0, -640.0),
    (1472.0, -640.0),
    (832.0, -896.0),
    (1472.0, -896.0),
    (832.0, -1088.0),
    (1472.0, -1088.0),
];

/// A standing body's origin above its floor.
const STAND: f32 = 25.0;

/// Posts of the creatures: `(creature, encounter, x, y, z, yaw)`, the Warden last.
const POSTS: [(&str, &str, f32, f32, f32, i32); 7] = [
    (
        "shieldbearer",
        "gate",
        -1152.0,
        0.0,
        GATE.floor + STAND,
        180,
    ),
    ("cutthroat", "hall", -64.0, -160.0, HALL.floor + STAND, 180),
    ("cutthroat", "hall", -64.0, 160.0, HALL.floor + STAND, 180),
    ("cutthroat", "hall", 128.0, 0.0, HALL.floor + STAND, 180),
    (
        "venomer",
        "antechamber",
        992.0,
        64.0,
        GALLERY_TOP + STAND,
        180,
    ),
    (
        "venomer",
        "antechamber",
        992.0,
        192.0,
        GALLERY_TOP + STAND,
        180,
    ),
    (
        "warden",
        "warden",
        1152.0,
        -960.0,
        CHAMBER.floor + STAND,
        90,
    ),
];

/// Where a body stands to use the fire, the shrine and the altar; the shrine's and the
/// altar's stones are behind these points.
const CAMPFIRE: [f32; 3] = [-1856.0, 192.0, THRESHOLD.floor];
const SHRINE: [f32; 3] = [832.0, 528.0, ANTECHAMBER.floor];
const ALTAR: [f32; 3] = [1152.0, -2080.0, ALTAR_ROOM.floor];

/// The markers: a stage's own key, the shrine, and the way back to the town.
const GOALS: [(&str, f32, f32, f32); 7] = [
    ("to:town", -2000.0, 0.0, THRESHOLD.floor),
    ("gate", -1152.0, 0.0, GATE.floor),
    ("hall", -128.0, 0.0, HALL.floor),
    ("antechamber", 832.0, 256.0, ANTECHAMBER.floor),
    ("shrine", 832.0, 480.0, ANTECHAMBER.floor),
    ("warden", 1152.0, -860.0, CHAMBER.floor),
    ("rite", 1152.0, -2032.0, ALTAR_ROOM.floor),
];

const BAKE: Bake = Bake::indoors(11, [150, 160, 200]);

/// No sky; a near-black fog, so a far wall is a glow and not a surface.
const AIR: Air = Air {
    sky: None,
    sun_color: None,
    fog: Some((0.0011, [5, 5, 8])),
};
/// The Antechamber's own air: a green haze.
const HAZE: (f32, [u8; 3]) = (0.002, [14, 30, 12]);

const WARM: [u8; 3] = [255, 170, 90];
const EMBER: [u8; 3] = [255, 140, 60];
const RED: [u8; 3] = [255, 84, 44];
const COLD: [u8; 3] = [150, 190, 255];
const PALE: [u8; 3] = [214, 226, 255];
const GREEN: [u8; 3] = [130, 230, 90];
const TEAL: [u8; 3] = [90, 235, 215];

/// The grid the rock is cut on, and the rock's own bottom and top.
const CELL: i32 = 32;
const BOTTOM: f32 = -480.0;
const TOP: f32 = 320.0;

fn holds(r: &Rect, x: i32, y: i32) -> bool {
    (r[0]..r[2]).contains(&x) && (r[1]..r[3]).contains(&y)
}

/// Whether the cell with its corner at (x, y) is cut out of the rock.
fn open(x: i32, y: i32) -> bool {
    SPACES.iter().any(|s| holds(&s.rect, x, y)) && !ROCK.iter().any(|r| holds(r, x, y))
}

/// The space a cell of rock faces: the nearest within one cell, whose wall it wears. Rock
/// that faces nothing is left out.
fn faces(x: i32, y: i32) -> Option<usize> {
    let gap = |a0: i32, a1: i32, v: i32| (a0 - v - CELL).max(v - a1).max(-CELL);
    let near = |r: &Rect| {
        let (dx, dy) = (gap(r[0], r[2], x), gap(r[1], r[3], y));
        (dx <= 0 && dy <= 0).then_some((dx.max(dy), dx + dy))
    };
    (0..SPACES.len())
        .filter_map(|i| near(&SPACES[i].rect).map(|d| (d, i)))
        .min()
        .map(|(_, i)| i)
}

/// The scenery table, as this program was built with it: a prop's boxes and tier.
const SCENERY: &str = include_str!("../../../assets/scenery/scenery.toml");

/// Whether the client draws `gm_prop`s. It does not yet (2026-12-23), and nobody should walk
/// into a thing nobody sees: until it does, a prop's own collider boxes are written with a
/// texture instead of `trigger`, and a few small brushes stand for what has no box (the
/// torches, the beds, the fire). The package that draws scenery turns this on and builds the
/// map again; collision is the same either way.
const SCENERY_IS_DRAWN: bool = false;

/// The models that stand in the dungeon, written with their colliders (`Map::prop`).
struct Things(Vec<scenery::Row>);

impl Things {
    fn read() -> Things {
        Things(scenery::parse(SCENERY).expect("the scenery table").model)
    }

    fn put(&self, m: &mut Map, model: &str, at: [f32; 3], yaw: f32) {
        let row = self.0.iter().find(|r| r.key == model);
        let row = row.unwrap_or_else(|| panic!("no model `{model}` in scenery.toml"));
        let prop = Prop {
            detail: row.tier == Tier::Detail,
            ..Prop::new(model, at, yaw)
        };
        let boxes = row.boxes.iter().map(|b| Collider {
            solid: match b.solid {
                scenery::Solid::Shadowed => Solid::Shadowed,
                scenery::Solid::Plain => Solid::Plain,
                scenery::Solid::Clip => Solid::Clip,
                scenery::Solid::ShadowOnly => Solid::ShadowOnly,
            },
            mins: b.mins.map(|v| v as f32),
            maxs: b.maxs.map(|v| v as f32),
        });
        let (seen, boxes): (Vec<Collider>, Vec<Collider>) = boxes
            .partition(|c| !SCENERY_IS_DRAWN && matches!(c.solid, Solid::Shadowed | Solid::Plain));
        m.prop(&prop, &boxes);
        let (side, top) = match model {
            "brazier" => (tex::IRON, tex::COALS),
            "campfire_logs" => (tex::DAMP, tex::COALS),
            _ => (tex::WOOD, tex::WOOD),
        };
        for c in seen {
            // Turned as `Map::prop` turns it; to a sixteenth, as `Map::obb` rounds.
            let (sin, cos) = yaw.to_radians().sin_cos();
            let mid = [0, 1].map(|i| (c.mins[i] + c.maxs[i]) * 0.5);
            let half = [0, 1].map(|i| (c.maxs[i] - c.mins[i]) * 0.5);
            let snap = |v: f32| (v * 16.0).round() / 16.0;
            let centre = [
                at[0] + snap(mid[0] * cos - mid[1] * sin),
                at[1] + snap(mid[0] * sin + mid[1] * cos),
                at[2] + c.mins[2],
            ];
            let high = c.maxs[2] - c.mins[2];
            detail(m, |m| m.obb(centre, half, high, yaw, side, top, side));
        }
    }
}

/// Small brushes for models without a collider, while nobody draws the models.
fn stand_in(m: &mut Map, brushes: impl FnOnce(&mut Map)) {
    if !SCENERY_IS_DRAWN {
        detail(m, brushes);
    }
}

/// A box of one texture.
fn solid(m: &mut Map, mins: [f32; 3], maxs: [f32; 3], tex: &str) {
    m.boxb(mins, maxs, tex, tex, tex);
}

/// Brushes that stop bodies and arrows, cut neither the visibility nor the floor and the
/// walls they touch (as `func_detail` this map had 3,147 faces, not 2,422).
fn detail(m: &mut Map, brushes: impl FnOnce(&mut Map)) {
    m.brush_entity(&[("classname", "func_detail_wall".into())], brushes);
}

/// The rock between the spaces, and each space's floor and ceiling.
fn rock(m: &mut Map) {
    let bound = |i: usize, far: fn(i32, i32) -> i32| {
        SPACES.iter().map(|s| s.rect[i]).reduce(far).unwrap_or(0)
    };
    let (x0, y0) = (bound(0, i32::min) - CELL, bound(1, i32::min) - CELL);
    let (x1, y1) = (bound(2, i32::max) + CELL, bound(3, i32::max) + CELL);
    // Cells in rows, equal rows into slabs: x0, x1, y0, y1 and the space they face.
    let mut slabs: Vec<([i32; 4], usize)> = Vec::new();
    for y in (y0..y1).step_by(CELL as usize) {
        let at = |x: i32| faces(x, y).filter(|_| !open(x, y));
        let mut x = x0;
        while x < x1 {
            let Some(face) = at(x) else {
                x += CELL;
                continue;
            };
            let start = x;
            while x < x1 && at(x) == Some(face) {
                x += CELL;
            }
            let grows = |s: &&mut ([i32; 4], usize)| {
                s.1 == face && s.0[0] == start && s.0[1] == x && s.0[3] == y
            };
            match slabs.iter_mut().find(grows) {
                Some(s) => s.0[3] = y + CELL,
                None => slabs.push(([start, x, y, y + CELL], face)),
            }
        }
    }
    for ([x0, x1, y0, y1], face) in slabs {
        solid(
            m,
            [x0 as f32, y0 as f32, BOTTOM],
            [x1 as f32, y1 as f32, TOP],
            SPACES[face].wall,
        );
    }
    for s in &SPACES {
        let [x0, y0, x1, y1] = s.rect.map(|v| v as f32);
        m.boxb(
            [x0, y0, BOTTOM],
            [x1, y1, s.floor],
            tex::TRIM,
            tex::FLAGS,
            tex::TRIM,
        );
        m.boxb(
            [x0, y0, s.ceiling],
            [x1, y1, TOP],
            s.wall,
            tex::TRIM,
            tex::CEILING,
        );
    }
}

/// The flights: each runs at least twice its rise (`Map::stairs_x`).
fn stairs(m: &mut Map) {
    let (side, top) = (tex::TRIM, tex::FLAGS);
    // The way out, up to a landing in the daylight.
    m.stairs_x(-2048.0, -2240.0, -64.0, 64.0, 0.0, 96.0, side, top);
    m.boxb(
        [-2304.0, -64.0, 0.0],
        [-2240.0, 64.0, 96.0],
        side,
        top,
        side,
    );
    m.stairs_x(-1344.0, -1472.0, -96.0, 96.0, -64.0, 0.0, side, top);
    m.stairs_x(-576.0, -832.0, -96.0, 96.0, -160.0, -64.0, side, top);
    m.stairs_x(576.0, 320.0, 160.0, 352.0, -256.0, -160.0, side, top);
    m.stairs_y(-320.0, -64.0, 704.0, 960.0, -384.0, -256.0, side, top);
    m.stairs_y(
        -1664.0, -1280.0, 1056.0, 1248.0, -448.0, DAIS_TOP, side, top,
    );
}

/// The wedge that rounds an opening's upper corner: a right triangle in the plane across the
/// way, `reach` along each leg, its square corner at `corner` (y and z), towards +y or -y,
/// `x0..x1` thick.
fn spandrel(m: &mut Map, x0: f32, x1: f32, corner: (f32, f32), reach: f32, tex: &str) {
    let (y, z) = corner;
    let (yt, zt) = (y + reach, z - reach.abs());
    let faces = [
        ([x0, y, z], [x0, yt, z], [x0, y, zt], tex),
        ([x1, y, z], [x1, yt, z], [x1, y, zt], tex),
        ([x0, y, z], [x1, y, z], [x1, yt, z], tex),
        ([x0, y, z], [x1, y, z], [x1, y, zt], tex),
        ([x0, yt, z], [x1, yt, z], [x1, y, zt], tex),
    ];
    let inside = [(x0 + x1) * 0.5, y + reach * 0.25, z - reach.abs() * 0.25];
    m.convex(&faces, inside);
}

/// A pillar 2 m square from floor to ceiling, with a base and a capital.
fn pillar(m: &mut Map, (x, y): (f32, f32), room: &Space, tex: &str) {
    let square = |half: f32, z0: f32, z1: f32| ([x - half, y - half, z0], [x + half, y + half, z1]);
    let (a, b) = square(32.0, room.floor, room.ceiling);
    solid(m, a, b, tex);
    detail(m, |m| {
        let (a, b) = square(40.0, room.floor, room.floor + 16.0);
        solid(m, a, b, tex::TRIM);
        let (a, b) = square(40.0, room.ceiling - 24.0, room.ceiling);
        solid(m, a, b, tex::TRIM);
    });
}

/// Pilasters against a room's west or east wall (`x` the wall's face, `out` +1 or -1 into
/// the room) or, turned, its south or north wall.
fn pilasters(m: &mut Map, room: &Space, wall: f32, out: f32, turned: bool, along: &[f32]) {
    detail(m, |m| {
        for &c in along {
            let (n0, n1) = (wall.min(wall + 16.0 * out), wall.max(wall + 16.0 * out));
            let (a0, a1) = (c - 16.0, c + 16.0);
            let (mins, maxs) = if turned {
                ([a0, n0, room.floor], [a1, n1, room.ceiling])
            } else {
                ([n0, a0, room.floor], [n1, a1, room.ceiling])
            };
            solid(m, mins, maxs, tex::TRIM);
        }
    });
}

/// A torch on a wall, reaching out towards `out`: its foot at `wall`, the flame at its cup.
fn torch(m: &mut Map, things: &Things, wall: [f32; 3], out: [f32; 2], light: u32) {
    let [x, y, z] = wall;
    let yaw = match out {
        [1.0, _] => 0.0,
        [-1.0, _] => 180.0,
        [_, 1.0] => 90.0,
        _ => 270.0,
    };
    things.put(m, "torch", wall, yaw);
    let (cx, cy) = (x + 8.0 * out[0], y + 8.0 * out[1]);
    stand_in(m, |m| {
        let arm = [x.min(cx), y.min(cy), x.max(cx), y.max(cy)];
        solid(
            m,
            [arm[0] - 1.0, arm[1] - 1.0, z + 8.0],
            [arm[2] + 1.0, arm[3] + 1.0, z + 10.0],
            tex::IRON,
        );
        solid(
            m,
            [cx - 2.0, cy - 2.0, z + 2.0],
            [cx + 2.0, cy + 2.0, z + 16.0],
            tex::WOOD,
        );
    });
    m.fire(&Fire {
        at: [cx, cy, z + 22.0],
        light,
        color: WARM,
        size: 1.0,
    });
}

/// A brazier: an iron bowl of coals on a stone foot.
fn brazier(m: &mut Map, things: &Things, at: [f32; 3], light: u32, color: [u8; 3]) {
    let [x, y, z] = at;
    things.put(m, "brazier", at, 0.0);
    m.fire(&Fire {
        at: [x, y, z + 40.0],
        light,
        color,
        size: 1.8,
    });
}

/// A grate in a ceiling with light behind it: a shaft falls from here.
fn grate(m: &mut Map, x: f32, y: f32, ceiling: f32, light: u32, color: [u8; 3]) {
    let (h, z) = (64.0, ceiling);
    detail(m, |m| {
        solid(m, [x - h, y - h, z - 2.0], [x + h, y + h, z], tex::GLOW);
        for (a, b) in [
            ([-h - 8.0, -h - 8.0], [h + 8.0, -h]),
            ([-h - 8.0, h], [h + 8.0, h + 8.0]),
            ([-h - 8.0, -h], [-h, h]),
            ([h, -h], [h + 8.0, h]),
        ] {
            solid(
                m,
                [x + a[0], y + a[1], z - 12.0],
                [x + b[0], y + b[1], z],
                tex::IRON,
            );
        }
        for i in [-32.0, 0.0, 32.0] {
            solid(
                m,
                [x + i - 3.0, y - h, z - 8.0],
                [x + i + 3.0, y + h, z - 2.0],
                tex::IRON,
            );
        }
    });
    m.light(x, y, z - 24.0, light, color);
}

/// 1: the camp, a fire in it, and the stair up to the day behind.
fn threshold(m: &mut Map, things: &Things) {
    let r = &THRESHOLD;
    // The opening down to the Gate, framed, and a torch each side of it: the way on.
    solid(
        m,
        [-1504.0, -96.0, MOUTH_TOP],
        [-1472.0, 96.0, r.ceiling],
        r.wall,
    );
    spandrel(m, -1504.0, -1472.0, (-96.0, MOUTH_TOP), 40.0, r.wall);
    spandrel(m, -1504.0, -1472.0, (96.0, MOUTH_TOP), -40.0, r.wall);
    for y in [-136.0, 136.0] {
        torch(m, things, [-1504.0, y, 96.0], [-1.0, 0.0], 320);
    }
    pilasters(m, r, -2048.0, 1.0, false, &[-200.0, -96.0, 96.0, 200.0]);
    pilasters(m, r, -1504.0, -1.0, false, &[-200.0, 200.0]);
    // Three timbers hold the roof.
    detail(m, |m| {
        for x in [-1952.0, -1760.0, -1568.0] {
            solid(
                m,
                [x - 12.0, -320.0, r.ceiling - 28.0],
                [x + 12.0, 320.0, r.ceiling],
                tex::WOOD,
            );
        }
    });
    // Daylight at the head of the way out.
    detail(m, |m| {
        solid(m, [-2304.0, -48.0, 96.0], [-2300.0, 48.0, 224.0], tex::GLOW);
        for y in [-32.0, 0.0, 32.0] {
            solid(
                m,
                [-2300.0, y - 3.0, 96.0],
                [-2292.0, y + 3.0, 224.0],
                tex::IRON,
            );
        }
    });
    m.light(-2264.0, 0.0, 200.0, 420, COLD);
    m.light(-1984.0, 0.0, 200.0, 300, COLD);

    // The fire.
    let [x, y, z] = CAMPFIRE;
    things.put(m, "campfire_logs", CAMPFIRE, 0.0);
    stand_in(m, |m| {
        // The ring of stones, low enough to walk over.
        for (dx, dy) in [
            (22.0, 0.0),
            (16.0, 16.0),
            (0.0, 22.0),
            (-16.0, 16.0),
            (-22.0, 0.0),
            (-16.0, -16.0),
            (0.0, -22.0),
            (16.0, -16.0),
        ] {
            solid(
                m,
                [x + dx - 5.0, y + dy - 5.0, z],
                [x + dx + 5.0, y + dy + 5.0, z + 9.0],
                tex::DAMP,
            );
        }
    });
    m.fire(&Fire {
        at: [x, y, z + 28.0],
        light: 620,
        color: EMBER,
        size: 2.0,
    });
    camp(m, things);
}

/// The camp's things: three bedrolls round the fire, stores along the walls, a rock.
fn camp(m: &mut Map, things: &Things) {
    for (x, y, yaw) in [
        (-1936.0, 240.0, 330.0),
        (-1776.0, 240.0, 210.0),
        (-1856.0, 280.0, 270.0),
    ] {
        things.put(m, "bedroll", [x, y, 0.0], yaw);
        stand_in(m, |m| {
            let cloth = tex::CLOTH;
            m.obb([x, y, 0.0], [26.0, 10.0], 3.0, yaw, cloth, cloth, cloth);
        });
    }
    for (model, x, y, z, yaw) in [
        ("crate_big", -1608.0, 296.0, 0.0, 0.0),
        ("crate_big", -1572.0, 300.0, 0.0, 0.0),
        ("crate", -1606.0, 298.0, 37.0, 20.0),
        ("barrel", -1540.0, 304.0, 0.0, 0.0),
        ("crate_big", -1968.0, -296.0, 0.0, 0.0),
        ("barrel", -1938.0, -302.0, 0.0, 0.0),
        ("barrel", -1916.0, -304.0, 0.0, 40.0),
    ] {
        things.put(m, model, [x, y, z], yaw);
    }
    for (model, x, y, yaw) in [
        ("sack", -1644.0, 304.0, 80.0),
        ("sack", -1624.0, 268.0, 20.0),
        ("bucket", -1892.0, 160.0, 0.0),
        ("apple_crate", -1890.0, -296.0, 90.0),
    ] {
        things.put(m, model, [x, y, 0.0], yaw);
    }
}

/// 2: a wall across the room with one portal, a torch each side of it, the portcullis up.
fn gate(m: &mut Map, things: &Things) {
    let r = &GATE;
    solid(
        m,
        [-1120.0, -80.0, PORTAL_TOP],
        [-1056.0, 80.0, r.ceiling],
        r.wall,
    );
    spandrel(m, -1120.0, -1056.0, (-80.0, PORTAL_TOP), 48.0, r.wall);
    spandrel(m, -1120.0, -1056.0, (80.0, PORTAL_TOP), -48.0, r.wall);
    detail(m, |m| {
        // Jambs and a head stand out of the wall on the side one comes from.
        for (y0, y1) in [(-104.0, -80.0), (80.0, 104.0)] {
            solid(
                m,
                [-1132.0, y0, r.floor],
                [-1120.0, y1, PORTAL_TOP + 24.0],
                tex::TRIM,
            );
        }
        solid(
            m,
            [-1132.0, -80.0, PORTAL_TOP],
            [-1120.0, 80.0, PORTAL_TOP + 24.0],
            tex::TRIM,
        );
        // The portcullis: its teeth show under the head of the arch (the two bays below).
        for y in [-60.0, -20.0, 20.0, 60.0] {
            solid(
                m,
                [-1089.0, y - 1.0, PORTAL_TOP - 28.0],
                [-1087.0, y + 1.0, PORTAL_TOP],
                tex::IRON,
            );
        }
    });
    // Two bays, each 80 wide so that they fill the mouth, drawn up into the wall. (No
    // collider: what is down is over everybody's head.)
    for y in [-40.0, 40.0] {
        let bay = Prop {
            scale: 1.25,
            ..Prop::new("portcullis", [-1088.0, y, PORTAL_TOP - 32.0], 0.0)
        };
        m.prop(&bay, &[]);
    }
    for y in [-128.0, 128.0] {
        torch(m, things, [-1120.0, y, 24.0], [-1.0, 0.0], 440);
    }
    pilasters(m, r, -256.0, 1.0, true, &[-1296.0, -944.0]);
    pilasters(m, r, 256.0, -1.0, true, &[-1296.0, -944.0]);
    // Beyond it is dark but for two low torches at the head of the stair and one down it.
    for y in [-136.0, 136.0] {
        torch(m, things, [-832.0, y, 16.0], [-1.0, 0.0], 210);
    }
    torch(m, things, [-720.0, 96.0, -8.0], [0.0, -1.0], 230);
}

/// 3: six pillars, a brazier in each corner, a cold grate overhead, and what the pack threw
/// over to stand behind.
fn hall(m: &mut Map, things: &Things) {
    let r = &HALL;
    for at in HALL_PILLARS {
        pillar(m, at, r, tex::PILLAR);
    }
    for x in [-448.0, 192.0] {
        for y in [-384.0, 384.0] {
            brazier(m, things, [x, y, r.floor], 420, EMBER);
        }
    }
    grate(m, -128.0, 0.0, r.ceiling, 400, COLD);
    pilasters(m, r, -448.0, 1.0, true, &[-256.0, 0.0]);
    pilasters(m, r, 448.0, -1.0, true, &[-256.0, 0.0]);
    pilasters(m, r, -576.0, 1.0, false, &[-120.0, 120.0]);
    pilasters(m, r, 320.0, -1.0, false, &[-256.0, 0.0]);
    // The way on, a torch each side of it.
    for y in [128.0, 384.0] {
        torch(m, things, [320.0, y, -56.0], [-1.0, 0.0], 260);
    }
    for y in [-160.0, 160.0] {
        things.put(m, "table_tipped", [-160.0, y, r.floor], 180.0);
    }
    for (model, x, y, yaw) in [
        ("crate_big", 32.0, -96.0, 0.0),
        ("crate_big", 240.0, -176.0, 20.0),
        ("crate_big", -480.0, -208.0, 35.0),
        ("crate", 32.0, 400.0, 10.0),
    ] {
        things.put(m, model, [x, y, r.floor], yaw);
    }
    // What has come off the pillars.
    for (x, y, yaw) in [
        (-336.0, -300.0, 40.0),
        (-176.0, 330.0, 160.0),
        (176.0, -300.0, 280.0),
        (84.0, 300.0, 10.0),
    ] {
        things.put(m, "rubble", [x, y, r.floor], yaw);
    }
}

/// 4: low and green; the gallery along the east wall; the shrine behind its screen.
fn antechamber(m: &mut Map, things: &Things) {
    let r = &ANTECHAMBER;
    let [x0, y0, x1, y1] = GALLERY.map(|v| v as f32);
    m.boxb(
        [x0, y0, r.floor],
        [x1, y1, GALLERY_TOP],
        r.wall,
        tex::FLAGS,
        tex::TRIM,
    );
    m.stairs_y(
        y1 + 128.0,
        y1,
        x0,
        x1,
        r.floor,
        GALLERY_TOP,
        tex::TRIM,
        tex::FLAGS,
    );
    detail(m, |m| {
        // A lip along the gallery's edge, and the two posts that carry the ceiling over it.
        solid(
            m,
            [x0 - 4.0, y0, GALLERY_TOP - 8.0],
            [x0, y1, GALLERY_TOP],
            tex::TRIM,
        );
        for y in [y0, 120.0, y1 - 16.0] {
            solid(
                m,
                [x0 - 4.0, y, r.floor],
                [x0 + 12.0, y + 16.0, r.ceiling],
                tex::TRIM,
            );
        }
        // Two basins the haze rises from.
        for (x, y) in [(656.0, 32.0), (672.0, 400.0)] {
            m.boxb(
                [x - 24.0, y - 24.0, r.floor],
                [x + 24.0, y + 24.0, r.floor + 14.0],
                tex::TRIM,
                tex::DAMP,
                tex::TRIM,
            );
        }
    });
    m.light(656.0, 32.0, r.floor + 56.0, 330, GREEN);
    m.light(672.0, 400.0, r.floor + 56.0, 230, GREEN);
    m.light(1008.0, 128.0, r.ceiling - 24.0, 420, GREEN);
    // The shrine: a stone against the alcove's back wall, a bowl of clean light on it.
    let [x, y, z] = SHRINE;
    solid(
        m,
        [x - 32.0, y + 16.0, z],
        [x + 32.0, y + 48.0, z + 40.0],
        tex::CARVED,
    );
    things.put(m, "shrine_bowl", [x, y + 32.0, z + 40.0], 270.0);
    stand_in(m, |m| {
        solid(
            m,
            [x - 6.0, y + 26.0, z + 40.0],
            [x + 6.0, y + 38.0, z + 48.0],
            tex::GLOW,
        );
    });
    m.light(x, y + 8.0, z + 84.0, 330, TEAL);
    // Torches in the way down to the Chamber: the only warm light here is the way on.
    for (wall, out) in [(704.0, 1.0), (960.0, -1.0)] {
        torch(m, things, [wall, -112.0, -176.0], [out, 0.0], 320);
    }
}

/// 5: six pillars, the dais on cracked ground, red fires at its corners, and behind it the
/// doorway to the altar with pale light at its end.
fn chamber(m: &mut Map, things: &Things) {
    let r = &CHAMBER;
    for at in CHAMBER_PILLARS {
        pillar(m, at, r, tex::GREAT_PILLAR);
    }
    let [x0, y0, x1, y1] = DAIS.map(|v| v as f32);
    m.boxb(
        [x0, y0, r.floor],
        [x1, y1, DAIS_TOP],
        tex::TRIM,
        tex::CRACKED,
        tex::TRIM,
    );
    m.stairs_y(
        y1 + 96.0,
        y1,
        x0,
        x1,
        r.floor,
        DAIS_TOP,
        tex::TRIM,
        tex::CRACKED,
    );
    // The ring of cracked ground the Warden stands on: a sheet the feet do not notice.
    m.boxb(
        [x0, y1 + 96.0, r.floor],
        [x1, y1 + 320.0, r.floor + 1.0],
        tex::CRACKED,
        tex::CRACKED,
        tex::CRACKED,
    );
    for x in [704.0, 1600.0] {
        brazier(m, things, [x, -1232.0, r.floor], 520, RED);
        brazier(m, things, [x, -768.0, r.floor], 460, RED);
    }
    for x in [640.0, 1024.0] {
        torch(m, things, [x, -320.0, r.floor + 104.0], [0.0, -1.0], 420);
    }
    torch(
        m,
        things,
        [1408.0, -320.0, r.floor + 104.0],
        [0.0, -1.0],
        420,
    );
    // The glow of the cracked ground.
    m.light(1152.0, -1184.0, DAIS_TOP + 40.0, 380, RED);
    // The way to the altar, framed.
    detail(m, |m| {
        for (a, b) in [(1032.0, 1056.0), (1248.0, 1272.0)] {
            solid(m, [a, -1280.0, DAIS_TOP], [b, -1264.0, -152.0], tex::CARVED);
        }
        solid(
            m,
            [1056.0, -1280.0, -176.0],
            [1248.0, -1264.0, -152.0],
            tex::CARVED,
        );
    });
    for (x, y, yaw) in [
        (784.0, -690.0, 40.0),
        (1522.0, -600.0, 160.0),
        (1420.0, -940.0, 280.0),
        (780.0, -1040.0, 200.0),
    ] {
        things.put(m, "rubble", [x, y, r.floor], yaw);
    }
    pilasters(m, r, 576.0, 1.0, false, &[-1088.0, -896.0, -640.0]);
    pilasters(m, r, 1728.0, -1.0, false, &[-1088.0, -896.0, -640.0]);
    pilasters(m, r, -1280.0, 1.0, true, &[832.0, 1472.0]);
}

/// 6: small and still; one pale shaft on the altar.
fn altar_room(m: &mut Map, things: &Things) {
    let r = &ALTAR_ROOM;
    let [x, y, z] = ALTAR;
    m.light(1152.0, -1500.0, -232.0, 260, PALE);
    grate(m, x, y, r.ceiling, 720, PALE);
    // The altar: a block on a low plinth, the size the cloth is cut for, its face to whoever
    // comes in.
    solid(
        m,
        [x - 64.0, y - 80.0, z],
        [x + 64.0, y - 16.0, z + 8.0],
        tex::TRIM,
    );
    solid(
        m,
        [x - 32.0, y - 64.0, z + 8.0],
        [x + 32.0, y - 32.0, z + 48.0],
        tex::CARVED,
    );
    things.put(m, "altar_cloth", [x, y - 48.0, z + 48.0], 90.0);
    detail(m, |m| {
        // Four slim posts at the corners of the ground it stands on.
        for (dx, dy) in [
            (-160.0, -48.0),
            (160.0, -48.0),
            (-160.0, 176.0),
            (160.0, 176.0),
        ] {
            solid(
                m,
                [x + dx - 12.0, y + dy - 12.0, z],
                [x + dx + 12.0, y + dy + 12.0, r.ceiling],
                tex::CARVED,
            );
        }
    });
    pilasters(m, r, 832.0, 1.0, false, &[-2048.0, -1792.0]);
    pilasters(m, r, 1472.0, -1.0, false, &[-2048.0, -1792.0]);
}

/// Where people arrive, who stands where, the places' names and the markers.
fn entities(m: &mut Map) {
    m.entity(&[
        ("classname", "info_player_start".into()),
        ("origin", "-1920 0 40".into()),
        ("angle", "0".into()),
    ]);
    for iy in 0..3 {
        for ix in 0..3 {
            m.spawn(
                -1872.0 + ix as f32 * 96.0,
                -96.0 + iy as f32 * 96.0,
                40.0,
                0,
                0,
            );
        }
    }
    for (creature, encounter, x, y, z, yaw) in POSTS {
        m.entity(&[
            ("classname", "gm_creature".into()),
            ("origin", format!("{x} {y} {z}")),
            ("angle", yaw.to_string()),
            ("creature", creature.into()),
            ("encounter", encounter.into()),
        ]);
    }
    for (class, [x, y, z]) in [("gm_campfire", CAMPFIRE), ("gm_shrine", SHRINE)] {
        m.entity(&[
            ("classname", class.into()),
            ("origin", format!("{x} {y} {z}")),
        ]);
    }
    m.altar(ALTAR);
    for (key, x, y, floor) in GOALS {
        m.goal(key, [x, y, floor + 24.0]);
    }
    for s in &SPACES {
        let Some(key) = s.key else { continue };
        let [x0, y0, x1, y1] = s.rect.map(|v| v as f32);
        let (mins, maxs) = ([x0, y0, s.floor], [x1, y1, s.ceiling]);
        if key == ANTECHAMBER.key.unwrap_or_default() {
            // The one place with an air of its own (`Map::area` writes no fog).
            let mid = [0, 1, 2].map(|i| (mins[i] + maxs[i]) * 0.5);
            let (density, [r, g, b]) = HAZE;
            m.entity(&[
                ("classname", "gm_area".into()),
                ("origin", format!("{} {} {}", mid[0], mid[1], mid[2])),
                ("key", key.into()),
                (
                    "size",
                    format!(
                        "{} {} {}",
                        maxs[0] - mins[0],
                        maxs[1] - mins[1],
                        maxs[2] - mins[2]
                    ),
                ),
                ("fog_density", density.to_string()),
                ("fog_color", format!("{r} {g} {b}")),
            ]);
        } else {
            m.area(key, mins, maxs, false);
        }
    }
}

/// The dungeon as `.map` text.
pub fn generate() -> String {
    let mut m = Map::new();
    m.comment(&[
        "gamengine dungeon: the tutorial, a staged descent. Generated by",
        "`gm-tools map gen-dungeon`: edit the generator (crates/gm-tools/src/dungeon.rs),",
        "not this file.",
    ]);
    m.worldspawn("dungeon", &BAKE, &AIR);
    let things = Things::read();
    rock(&mut m);
    stairs(&mut m);
    threshold(&mut m, &things);
    gate(&mut m, &things);
    hall(&mut m, &things);
    antechamber(&mut m, &things);
    chamber(&mut m, &things);
    altar_room(&mut m, &things);
    entities(&mut m);
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dungeon_has_its_posts_its_places_and_balanced_blocks() {
        let text = generate();
        assert_eq!(text.matches("{\n").count(), text.matches("}\n").count());
        for (key, n) in [
            ("\"creature\" \"shieldbearer\"", 1),
            ("\"creature\" \"cutthroat\"", 3),
            ("\"creature\" \"venomer\"", 2),
            ("\"creature\" \"warden\"", 1),
            ("\"gm_creature\"", 7),
            ("\"gm_shrine\"", 1),
            ("\"gm_campfire\"", 1),
            ("\"gm_altar\"", 1),
            ("\"gm_spawn\"", 9),
            ("\"info_player_start\"", 1),
            ("\"gm_area\"", 6),
            ("\"model\" \"table_tipped\"", 2),
            ("\"model\" \"brazier\"", 8),
            ("\"gm_goal\"", 7),
            // Nothing is practised here.
            ("\"practice\"", 0),
        ] {
            assert_eq!(text.matches(key).count(), n, "{key}");
        }
        assert_eq!(text, generate(), "the generator is deterministic");
    }

    #[test]
    fn everything_a_body_walks_to_is_in_the_open_and_the_rock_closes_round_it() {
        let cell = |v: f32| (v as i32).div_euclid(CELL) * CELL;
        let marks = POSTS
            .iter()
            .map(|p| (p.2, p.3))
            .chain(GOALS.iter().map(|g| (g.1, g.2)))
            .chain([CAMPFIRE, SHRINE, ALTAR].map(|p| (p[0], p[1])));
        for (x, y) in marks {
            assert!(open(cell(x), cell(y)), "in rock: {x} {y}");
        }
        // Every open cell's neighbours are open or rock that is written, so nothing leaks.
        let mut cells = 0;
        for x in (-2400..1824).step_by(CELL as usize) {
            for y in (-2272..672).step_by(CELL as usize) {
                if !open(x, y) {
                    continue;
                }
                cells += 1;
                for (dx, dy) in [(CELL, 0), (-CELL, 0), (0, CELL), (0, -CELL)] {
                    let (nx, ny) = (x + dx, y + dy);
                    assert!(open(nx, ny) || faces(nx, ny).is_some(), "a hole: {nx} {ny}");
                }
            }
        }
        assert!(cells > 2000, "{cells} open cells");
    }

    #[test]
    fn each_room_is_lower_than_the_last_by_two_to_four_metres() {
        for pair in SPACES[..6].windows(2) {
            let down = pair[0].floor - pair[1].floor;
            assert!((64.0..=128.0).contains(&down), "{:?}: {down}", pair[1].key);
        }
    }

    #[test]
    fn the_altar_is_outside_the_wardens_leash_and_sight() {
        // creatures.toml: his sight is 900, his leash 1,100.
        let warden = POSTS[6];
        let away = ((warden.2 - ALTAR[0]).powi(2) + (warden.3 - ALTAR[1]).powi(2)).sqrt();
        assert!(away > 1100.0, "{away}");
    }
}
