//! The Yard: a walled court of two grounds. The south one is for practice: the gateway a
//! new character arrives in, the dummies, the racks, the crouch course, and the range,
//! whose lane runs on north along the east wall. The north one has the masters' three rings.

use super::props::core_texture as unseen;
use super::{ARCH, ARCH_TOP, DEEP, MARK, block, surf};
use crate::mapgen::{Fire, Map};

/// The range's three lanes, side by side so that no target hides the next: where each
/// dummy stands, 8, 16 and 24 m from the firing line at y -1600.
pub const LANES: [[f32; 2]; 3] = [[496.0, -1344.0], [576.0, -1088.0], [656.0, -832.0]];
/// The Yard's wall.
const WALL: f32 = 192.0;
/// The fence between the range and the rings, and where it begins: the way in is south of it.
pub const FENCE: f32 = 448.0;
pub const FENCE_FROM: f32 = -1536.0;
pub const BUTTS: f32 = -704.0;
/// The long rack: its ends along X, and where it stands.
pub const RACK: [f32; 3] = [194.0, 374.0, -1300.0];

/// The crouch course (MODES.md 12), in the south-west corner: a little court behind a
/// wall `COURSE_WALL` high, with a crawl hole 40 high that only a crouch (28) goes through,
/// and against the wall a stack of crates `CRATES` high, which a jump (45.6) does not reach
/// and a crouch-jump (59.6) does; from the crates a crouch-jump clears the wall (52 more).
/// `gm-bsp/tests/crouch_yard.rs` runs both, coming from the east.
const COURSE_WALL: f32 = 104.0;
const CRATES: f32 = 52.0;
const HOLE: [f32; 2] = [-1600.0, -1536.0];

pub fn build(m: &mut Map) {
    walls(m);
    rings(m);
    range(m);
    racks(m);
    crouch_course(m);
}

fn walls(m: &mut Map) {
    for (x0, y0, x1, y1) in [
        (-720.0, -1744.0, -704.0, -640.0),
        (704.0, -1744.0, 720.0, -640.0),
        (-704.0, -1744.0, -ARCH, -1728.0),
        (ARCH, -1744.0, 704.0, -1728.0),
        (-704.0, -656.0, -ARCH, -640.0),
        (ARCH, -656.0, 704.0, -640.0),
    ] {
        m.boxb(
            [x0, y0, DEEP],
            [x1, y1, WALL],
            surf::YARD_WALL,
            surf::CAP,
            surf::CAP,
        );
    }
    // The arch in the north wall: a lintel, two pillars, a torch on each, a banner beside.
    block(
        m,
        [-ARCH, -664.0, ARCH_TOP],
        [ARCH, -640.0, ARCH_TOP + 24.0],
        surf::YARD_WALL,
    );
    for s in [-1.0f32, 1.0] {
        let x = |a: f32, b: f32| ((a * s).min(b * s), (a * s).max(b * s));
        let (x0, x1) = x(ARCH, ARCH + 24.0);
        m.boxb(
            [x0, -668.0, 0.0],
            [x1, -656.0, ARCH_TOP + 24.0],
            surf::GATE,
            surf::CAP,
            surf::CAP,
        );
        m.detail(|m| {
            let at = 108.0 * s;
            block(
                m,
                [at - 2.0, -673.0, 80.0],
                [at + 2.0, -668.0, 92.0],
                surf::WOOD,
            );
        });
        m.fire(&Fire {
            at: [108.0 * s, -676.0, 95.0],
            light: 220,
            color: [255, 170, 90],
            size: 1.0,
        });
        let (x0, x1) = x(144.0, 192.0);
        m.cloth(|m| {
            for (z0, z1, tex) in super::BANNER {
                let (z0, z1) = (72.0 + 104.0 * z0, 72.0 + 104.0 * z1);
                block(m, [x0, -660.0, z0], [x1, -658.0, z1], tex);
            }
        });
    }
}

/// Three rings of sand edged with wood, the middle one on the axis.
fn rings(m: &mut Map) {
    for (x, r) in [(0.0, 176.0), (-336.0, 120.0), (320.0, 112.0)] {
        m.detail(|m| {
            m.disc([x, -928.0], r, 16, [0.0, 5.0], surf::KERB, surf::KERB);
            m.disc([x, -928.0], r - 8.0, 16, [0.0, 6.0], surf::SAND, surf::SAND);
        });
    }
}

/// The range: a firing line, a fence along the lane, a straw target behind each dummy, and
/// a boarded shed at the end that stops what misses.
fn range(m: &mut Map) {
    m.detail(|m| {
        block(m, [456.0, -1572.0, 0.0], [696.0, -1564.0, 2.0], surf::KERB);
        // The fence: eight lengths of `fence` are drawn over these posts and rails.
        let wood = unseen(surf::WOOD);
        let mut y = FENCE_FROM;
        while y <= BUTTS {
            block(
                m,
                [FENCE - 4.0, y - 4.0, 0.0],
                [FENCE + 4.0, y + 4.0, 44.0],
                wood,
            );
            y += 64.0;
        }
        for z in [16.0, 34.0] {
            block(
                m,
                [FENCE - 2.0, FENCE_FROM, z],
                [FENCE + 2.0, BUTTS, z + 6.0],
                wood,
            );
        }
        for [x, y] in LANES.map(|[x, y]| [x, y + 44.0]) {
            block(
                m,
                [x - 26.0, y - 8.0, 0.0],
                [x + 26.0, y + 8.0, 72.0],
                surf::SAND,
            );
            for px in [x - 30.0, x + 26.0] {
                block(m, [px, y - 9.0, 0.0], [px + 4.0, y + 9.0, 80.0], surf::WOOD);
            }
            block(
                m,
                [x - 9.0, y - 10.0, 34.0],
                [x + 9.0, y - 8.0, 52.0],
                surf::TARGET,
            );
        }
    });
    m.boxb(
        [FENCE, BUTTS, DEEP],
        [704.0, -656.0, 120.0],
        surf::WOOD,
        surf::WOOD,
        surf::WOOD,
    );
    m.ramp_y(
        BUTTS - 12.0,
        -656.0,
        FENCE - 8.0,
        704.0,
        128.0,
        160.0,
        surf::ROOF,
    );
}

/// The weapons to try: a long rack of blades and staves, against two rails.
fn racks(m: &mut Map) {
    // (`rack_long` is drawn over all of it.)
    let [x0, x1, y] = RACK;
    let (wood, beam, iron) = (unseen(surf::WOOD), unseen(surf::BEAM), unseen(surf::IRON));
    m.detail(|m| {
        block(m, [x0, y - 4.0, 0.0], [x1, y + 4.0, 12.0], wood);
        for x in [x0, 284.0, x1 - 8.0] {
            block(m, [x, y - 4.0, 12.0], [x + 8.0, y + 4.0, 84.0], wood);
        }
        for z in [36.0, 64.0] {
            block(m, [x0, y - 1.0, z], [x1, y + 3.0, z + 6.0], beam);
        }
        for i in 0..12 {
            let x = x0 + 18.0 + i as f32 * 13.0;
            let (top, tex) = [(74.0, iron), (88.0, wood), (66.0, iron)][i % 3];
            if (280.0..294.0).contains(&x) {
                continue;
            }
            block(m, [x - 1.5, y - 5.0, 12.0], [x + 1.5, y - 1.0, top], tex);
        }
    });
    m.rack([288.0, -1328.0, MARK], None);
}

fn crouch_course(m: &mut Map) {
    let (x0, x1) = (-576.0, -560.0);
    let [h0, h1] = HOLE;
    let mut wall = |mins: [f32; 3], maxs: [f32; 3]| {
        m.boxb(mins, maxs, surf::BRICK, surf::CAP, surf::CAP);
    };
    wall([x0, -1728.0, 0.0], [x1, h0, COURSE_WALL]);
    wall([x0, h0, 40.0], [x1, h1, COURSE_WALL]);
    wall([-704.0, h1, 0.0], [x1, h1 + 16.0, COURSE_WALL]);
    block(
        m,
        [x1, -1720.0, 0.0],
        [x1 + 96.0, -1624.0, CRATES],
        surf::WOOD,
    );
}
