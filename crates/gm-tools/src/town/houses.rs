//! The town's houses: two storeys, the upper one timbered and leaning out over the street,
//! a gable roof, a door and windows on the sides that face somebody. What stands behind the
//! front rows is a plain block no eye reaches.

use super::{DEEP, block, surf};
use crate::mapgen::Map;

/// The sides of a house that get a jetty, doors and windows.
const N: u8 = 1;
const S: u8 = 2;
const E: u8 = 4;
const W: u8 = 8;

/// The lower storey's height, and how far the upper storey leans out.
const STOREY: f32 = 128.0;
const JETTY: f32 = 8.0;
/// The top of what stands behind the rows: under every eaves.
pub const BEHIND_TOP: f32 = 216.0;
/// A roof's overhang at the eaves and at a gable, and its rise for each unit from the eaves to the ridge.
const EAVES: f32 = 16.0;
const VERGE: f32 = 4.0;
const PITCH: f32 = 0.7;

struct House {
    /// West, south, east, north.
    rect: [f32; 4],
    eaves: f32,
    /// The ridge runs along x (the eaves face north and south).
    along_x: bool,
    fronts: u8,
    /// The sides nobody ever sees (the roof over them is not drawn).
    unseen: u8,
    lower: &'static str,
    upper: &'static str,
}

impl House {
    const fn unseen(self, unseen: u8) -> House {
        House { unseen, ..self }
    }
}

const fn house(
    rect: [f32; 4],
    eaves: f32,
    along_x: bool,
    fronts: u8,
    lower: &'static str,
    upper: &'static str,
) -> House {
    House {
        rect,
        eaves,
        along_x,
        fronts,
        unseen: 0,
        lower,
        upper,
    }
}

const P: &str = surf::PLASTER;
const T: &str = surf::TIMBER;
const B: &str = surf::BRICK;
const F: &str = surf::PLINTH;

/// Every house with a face somebody sees, by the street it stands on.
const HOUSES: &[House] = &[
    // The Dungeon Road's west side; the first turns a blank wall to the Square, for the
    // altar stands against it.
    house([-544.0, 448.0, -288.0, 704.0], 224.0, true, E, P, T),
    house([-544.0, 704.0, -288.0, 960.0], 272.0, false, E, F, T).unseen(W),
    house([-544.0, 960.0, -288.0, 1216.0], 240.0, false, E, B, P).unseen(W),
    // Its east side, which is also the market's west.
    house([160.0, 640.0, 512.0, 848.0], 256.0, true, S | E | W, F, T),
    house([160.0, 848.0, 512.0, 1056.0], 224.0, true, N | E | W, P, T),
    // North of the smithy, the last also the Square's west.
    house([-960.0, 224.0, -736.0, 448.0], 240.0, true, S, B, P),
    house([-736.0, 224.0, -512.0, 448.0], 224.0, false, S | E, P, T),
    // Behind the smithy, and south of it.
    house([-1216.0, -224.0, -960.0, 224.0], 288.0, false, E, F, T).unseen(W),
    house([-960.0, -448.0, -736.0, -224.0], 256.0, true, N, P, T),
    house([-736.0, -448.0, -512.0, -224.0], 224.0, false, N | E, B, P),
    // Between the Square and the Yard, west of the arch and east of it: the tavern.
    house([-704.0, -640.0, -400.0, -448.0], 240.0, true, N, P, T),
    house([-400.0, -640.0, -96.0, -448.0], 224.0, true, N, F, T),
    house([96.0, -640.0, 512.0, -448.0], 240.0, true, N, B, T),
    // The Arena Road's south side, the first also the Square's east.
    house([512.0, -448.0, 768.0, -160.0], 256.0, false, N | W, P, T),
    house([768.0, -416.0, 1024.0, -160.0], 224.0, true, N, B, P),
    house([1024.0, -416.0, 1248.0, -160.0], 272.0, false, N, F, T).unseen(S),
    house([1248.0, -416.0, 1504.0, -160.0], 240.0, true, N, P, T).unseen(S),
    house([1504.0, -416.0, 1728.0, -160.0], 256.0, false, N, B, T).unseen(S),
    // The market's north side, the first also the gate's, and its east side.
    house([288.0, 1056.0, 544.0, 1312.0], 256.0, false, S | W, P, T).unseen(N),
    house([544.0, 1056.0, 800.0, 1312.0], 224.0, true, S, F, T).unseen(N),
    house([800.0, 1056.0, 1056.0, 1312.0], 272.0, false, S, B, P).unseen(N),
    house([1056.0, 1056.0, 1344.0, 1312.0], 240.0, true, S, P, T).unseen(N),
    house([1344.0, 1056.0, 1600.0, 1312.0], 256.0, false, S, F, T).unseen(N),
    house([1600.0, 288.0, 1856.0, 544.0], 240.0, false, W, B, T).unseen(E),
    house([1600.0, 544.0, 1856.0, 800.0], 272.0, true, W, P, T).unseen(E),
    house([1600.0, 800.0, 1856.0, 1056.0], 224.0, false, W, F, P).unseen(E),
    // Seen over the Yard's walls: west, east, and north of the range.
    house([-1024.0, -1728.0, -768.0, -1440.0], 256.0, false, 0, P, T).unseen(W),
    house([-1024.0, -1440.0, -768.0, -1168.0], 224.0, true, 0, P, T).unseen(W),
    house([-1024.0, -1168.0, -768.0, -896.0], 272.0, false, 0, P, T).unseen(W),
    house([-1024.0, -896.0, -768.0, -640.0], 240.0, true, 0, P, T).unseen(W),
    house([768.0, -1728.0, 1024.0, -1456.0], 224.0, true, 0, P, T).unseen(E),
    house([768.0, -1456.0, 1024.0, -1184.0], 272.0, false, 0, P, T).unseen(E),
    house([768.0, -1184.0, 1024.0, -912.0], 240.0, true, 0, P, T).unseen(E),
    house([768.0, -912.0, 1024.0, -640.0], 256.0, false, 0, P, T).unseen(E),
    house([512.0, -640.0, 768.0, -448.0], 224.0, true, 0, P, T),
];

/// What stands behind the rows, where no eye reaches: solid ground as high as a storey and
/// a half, drawn by nobody (`surf::UNSEEN`), up to the sky on every side. It keeps the views
/// short and the file small; trees outside the town stand on it and show over the roofs.
const BEHIND: &[[f32; 4]] = &[
    // West of everything, and north of it as far as the gate.
    [-1632.0, -2208.0, -1216.0, 1760.0],
    [-1216.0, 640.0, -704.0, 1760.0],
    [-1216.0, 448.0, -704.0, 640.0],
    [-704.0, 640.0, -544.0, 1760.0],
    [-544.0, 1216.0, -288.0, 1760.0],
    [-288.0, 1344.0, -160.0, 1760.0],
    [160.0, 1344.0, 288.0, 1760.0],
    [-160.0, 1424.0, 160.0, 1760.0],
    // North of the market, and east of everything.
    [288.0, 1312.0, 1856.0, 1760.0],
    [1600.0, 1056.0, 1856.0, 1312.0],
    [1856.0, 160.0, 2272.0, 1760.0],
    [1936.0, -160.0, 2272.0, 160.0],
    [1856.0, -416.0, 2272.0, -160.0],
    [768.0, -640.0, 2272.0, -416.0],
    [1024.0, -2208.0, 2272.0, -640.0],
    // Round the smithy and the Yard, and south of the town.
    [-1216.0, 224.0, -960.0, 448.0],
    [-1216.0, -640.0, -960.0, -224.0],
    [-960.0, -640.0, -704.0, -448.0],
    [-1216.0, -2208.0, -1024.0, -640.0],
    [-1024.0, -2208.0, -224.0, -1744.0],
    [224.0, -2208.0, 1024.0, -1744.0],
    [-224.0, -2208.0, 224.0, -1856.0],
];

pub fn build(m: &mut Map) {
    for h in HOUSES {
        body(m, h);
        m.detail(|m| {
            roof(m, h);
            doors(m, h);
        });
        windows(m, h);
    }
    for [x0, y0, x1, y1] in BEHIND {
        block(m, [*x0, *y0, DEEP], [*x1, *y1, BEHIND_TOP], surf::UNSEEN);
    }
    // Between the Yard's walls and the houses that look over them.
    for x in [-768.0, 720.0] {
        block(
            m,
            [x, -1744.0, DEEP],
            [x + 48.0, -640.0, 192.0],
            surf::UNSEEN,
        );
    }
    // A garden wall fills the corner between the market's last house and the Arena Gate.
    m.boxb(
        [1600.0, 224.0, DEEP],
        [1728.0, 288.0, 232.0],
        surf::BRICK,
        surf::CAP,
        surf::CAP,
    );
    over_the_arch(m);
    for (x, y, z) in [
        (-352.0, 640.0, 288.0),
        (-624.0, 288.0, 256.0),
        (-176.0, -512.0, 256.0),
        (432.0, -512.0, 272.0),
        (896.0, -256.0, 256.0),
        (1440.0, -256.0, 272.0),
        (240.0, 912.0, 256.0),
        (720.0, 1152.0, 256.0),
        (1216.0, 1152.0, 272.0),
    ] {
        chimney(m, x, y, z);
    }
}

fn chimney(m: &mut Map, x: f32, y: f32, z: f32) {
    m.detail(|m| {
        m.boxb(
            [x - 14.0, y - 14.0, z],
            [x + 14.0, y + 14.0, z + 104.0],
            surf::CHIMNEY,
            surf::CAP,
            surf::CHIMNEY,
        );
    });
}

/// The rectangle leaned out by `by` over the fronts.
fn leaned(h: &House, by: f32) -> [f32; 4] {
    let out = |side: u8| if h.fronts & side != 0 { by } else { 0.0 };
    let [x0, y0, x1, y1] = h.rect;
    [x0 - out(W), y0 - out(S), x1 + out(E), y1 + out(N)]
}

fn body(m: &mut Map, h: &House) {
    let [x0, y0, x1, y1] = h.rect;
    m.boxb([x0, y0, DEEP], [x1, y1, STOREY], h.lower, h.lower, h.lower);
    let [x0, y0, x1, y1] = leaned(h, JETTY);
    m.boxb(
        [x0, y0, STOREY],
        [x1, y1, h.eaves],
        h.upper,
        h.upper,
        surf::BEAM,
    );
}

fn roof(m: &mut Map, h: &House) {
    let [x0, y0, x1, y1] = leaned(h, JETTY);
    let half = if h.along_x { y1 - y0 } else { x1 - x0 } * 0.5 + EAVES;
    let ridge = h.eaves + (half * PITCH / 8.0).round() * 8.0;
    let tex = |side: u8, drawn: &'static str| {
        if h.unseen & side != 0 {
            surf::UNSEEN
        } else {
            drawn
        }
    };
    let (roof, end) = (surf::ROOF, h.upper);
    let [x0, y0, x1, y1] = if h.along_x {
        [x0 - VERGE, y0 - EAVES, x1 + VERGE, y1 + EAVES]
    } else {
        [x0 - EAVES, y0 - VERGE, x1 + EAVES, y1 + VERGE]
    };
    let z = h.eaves;
    // The ridge's two ends, and the texture of each side: a slope or a gable.
    let (xm, ym) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let (a, b, [n, s, e, w]) = if h.along_x {
        ([x0, ym, ridge], [x1, ym, ridge], [roof, roof, end, end])
    } else {
        ([xm, y0, ridge], [xm, y1, ridge], [end, end, roof, roof])
    };
    // (The west and south sides meet the ridge's first end, the east and north its last;
    // a slope holds both.)
    let faces = [
        ([x0, y0, z], [x1, y0, z], [x1, y1, z], end),
        ([x0, y1, z], [x1, y1, z], b, tex(N, n)),
        ([x0, y0, z], [x1, y0, z], a, tex(S, s)),
        ([x1, y0, z], [x1, y1, z], b, tex(E, e)),
        ([x0, y0, z], [x0, y1, z], a, tex(W, w)),
    ];
    m.convex(&faces, [xm, ym, z + (ridge - z) * 0.25]);
}

/// A panel on side `side` of `rect`: `along` the wall, over `z`, standing `out` from it and
/// going 4 into it (nought: flush, its face in the wall's own).
fn panel(m: &mut Map, rect: [f32; 4], side: u8, along: [f32; 2], z: [f32; 2], out: f32) {
    let ([x0, y0, x1, y1], [a, b]) = (rect, along);
    let (mins, maxs) = match side {
        N => ([a, y1 - 4.0], [b, y1 + out]),
        S => ([a, y0 - out], [b, y0 + 4.0]),
        E => ([x1 - 4.0, a], [x1 + out, b]),
        _ => ([x0 - out, a], [x0 + 4.0, b]),
    };
    let tex = if out > 0.0 { surf::WOOD } else { surf::BEAM };
    block(m, [mins[0], mins[1], z[0]], [maxs[0], maxs[1], z[1]], tex);
}

/// The middles of a front's bays, and which of them has the door.
fn bays(h: &House, side: u8) -> (Vec<f32>, usize) {
    let (a, b) = if side == N || side == S {
        (h.rect[0], h.rect[2])
    } else {
        (h.rect[1], h.rect[3])
    };
    let n = ((b - a) / 88.0).floor().max(1.0);
    let mids: Vec<f32> = (0..n as u32)
        .map(|i| (a + (b - a) * (i as f32 + 0.5) / n).round())
        .collect();
    let door = mids.len() / 2;
    (mids, door)
}

fn fronts(h: &House) -> impl Iterator<Item = u8> {
    let fronts = h.fronts;
    [N, S, E, W].into_iter().filter(move |s| fronts & s != 0)
}

/// A door in the middle bay of each front.
fn doors(m: &mut Map, h: &House) {
    for side in fronts(h) {
        let (mids, door) = bays(h, side);
        let along = [mids[door] - 22.0, mids[door] + 22.0];
        panel(m, h.rect, side, along, [0.0, 86.0], 5.0);
    }
}

/// Shutters in the other bays and over them all, flush with the wall. (Later world brushes
/// win a shared face; a proud box would cost four more faces each for two units of depth.)
fn windows(m: &mut Map, h: &House) {
    let upper = leaned(h, JETTY);
    for side in fronts(h) {
        let (mids, door) = bays(h, side);
        for (i, mid) in mids.into_iter().enumerate() {
            let along = [mid - 18.0, mid + 18.0];
            panel(m, upper, side, along, [152.0, 200.0], 0.0);
            if i != door {
                panel(m, h.rect, side, along, [44.0, 92.0], 0.0);
            }
        }
    }
}

/// The house over the arch: the way from the Yard into the Square runs under it.
fn over_the_arch(m: &mut Map) {
    let a = super::ARCH;
    m.boxb(
        [-a, -640.0, super::ARCH_TOP],
        [a, -448.0, 272.0],
        surf::TIMBER,
        surf::TIMBER,
        surf::BEAM,
    );
    m.gable_y(
        -a - 8.0,
        a + 8.0,
        -652.0,
        -436.0,
        272.0,
        352.0,
        surf::ROOF,
        surf::TIMBER,
    );
}
