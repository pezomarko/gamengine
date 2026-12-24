//! The gates and the towers: the Dungeon Gate at the end of the north road (its portcullis
//! up over a dark mouth), the Arena Gate at the end of the east road (its portcullis down
//! and chained until the rite: both are models, `props`), the Yard's south gate (shut behind whoever arrives), the Bell Tower.
//! Nobody walks through any of them: a journey's prompt stands in front (`gm_travel`).

use super::{ARCH, DEEP, ROAD, block, surf};
use crate::mapgen::{Fire, Map};

/// How high the towers stand, the wall between them, and the mouth in it.
const TOWER: f32 = 448.0;
const WALL: f32 = 320.0;
/// (A bay of the portcullis is 162 high and 64 wide: three fill the mouth.)
const MOUTH: f32 = 160.0;
/// The outer side of a tower, across the road.
const FLANK: f32 = 288.0;

/// Which way a road runs out of the town.
#[derive(Clone, Copy, PartialEq)]
enum Out {
    North,
    East,
}

/// A gatehouse at the end of a road: `u` runs out along the road, `v` across it.
struct Gatehouse {
    out: Out,
    /// Where the towers' faces stand.
    face: f32,
    stone: &'static str,
}

impl Gatehouse {
    fn at(&self, u: f32, v: f32, z: f32) -> [f32; 3] {
        match self.out {
            Out::North => [v, self.face + u, z],
            Out::East => [self.face + u, v, z],
        }
    }

    fn put(&self, m: &mut Map, u: [f32; 2], v: [f32; 2], z: [f32; 2], tex: &str) {
        block(m, self.at(u[0], v[0], z[0]), self.at(u[1], v[1], z[1]), tex);
    }

    /// The two towers, the wall between, its mouth, and the dark behind it.
    fn walls(&self, m: &mut Map) {
        for v in [[-FLANK, -ROAD], [ROAD, FLANK]] {
            self.put(m, [0.0, 128.0], v, [DEEP, TOWER - 32.0], self.stone);
            let wide = [v[0] - 8.0, v[1] + 8.0];
            self.put(m, [-8.0, 136.0], wide, [TOWER - 32.0, TOWER], surf::CAP);
            m.detail(|m| {
                for i in 0..3 {
                    let at = wide[0] + i as f32 * 56.0;
                    self.put(
                        m,
                        [-8.0, 16.0],
                        [at, at + 32.0],
                        [TOWER, TOWER + 32.0],
                        self.stone,
                    );
                }
            });
        }
        for v in [[-ROAD, -ARCH], [ARCH, ROAD]] {
            self.put(m, [32.0, 208.0], v, [DEEP, WALL], self.stone);
        }
        let mouth = [-ARCH, ARCH];
        self.put(m, [32.0, 208.0], mouth, [MOUTH, WALL], self.stone);
        self.put(m, [176.0, 208.0], mouth, [DEEP, MOUTH], surf::DARK);
        m.detail(|m| {
            for i in 0..5 {
                let at = -144.0 + i as f32 * 64.0;
                let z = [WALL, WALL + 28.0];
                self.put(m, [32.0, 56.0], [at, at + 32.0], z, self.stone);
            }
            // The mouth's frame.
            for v in [[-ARCH - 16.0, -ARCH], [ARCH, ARCH + 16.0]] {
                self.put(m, [26.0, 32.0], v, [0.0, MOUTH + 16.0], surf::CAP);
            }
            self.put(m, [26.0, 32.0], mouth, [MOUTH, MOUTH + 16.0], surf::CAP);
        });
    }

    /// Nothing that walks gets into the mouth, whatever hangs in it.
    fn barred(&self, m: &mut Map) {
        self.put(m, [44.0, 52.0], [-ARCH, ARCH], [0.0, MOUTH], "clip");
    }

    /// A torch on each tower, by the mouth, and a brazier before each.
    fn fires(&self, m: &mut Map) {
        for s in [-1.0f32, 1.0] {
            let (v, b) = (176.0 * s, 224.0 * s);
            let bracket = [v - 2.0, v + 2.0];
            let wood = super::props::core_texture(surf::WOOD);
            m.detail(|m| self.put(m, [-5.0, 0.0], bracket, [80.0, 92.0], wood));
            m.fire(&Fire {
                at: self.at(-8.0, v, 95.0),
                light: 260,
                color: [255, 170, 90],
                size: 1.0,
            });
            // The brazier's core: the model stands over it (`props`).
            let (bowl, bed) = ([b - 10.0, b + 10.0], [b - 8.0, b + 8.0]);
            let (iron, coals) = (
                super::props::core_texture(surf::IRON),
                super::props::core_texture(surf::COALS),
            );
            m.detail(|m| {
                self.put(m, [-46.0, -26.0], bowl, [0.0, 26.0], iron);
                self.put(m, [-44.0, -28.0], bed, [26.0, 30.0], coals);
            });
            m.fire(&Fire {
                at: self.at(-36.0, b, 32.0),
                light: 260,
                color: [255, 150, 70],
                size: 1.6,
            });
        }
    }

    /// A banner on either side of the mouth, each in its team's colour (the arena's own).
    /// (On the towers' faces the road saw one of the two: houses stand before the other.)
    fn banners(&self, m: &mut Map, colours: [&str; 2]) {
        for (v, colour) in [(-136.0f32, colours[0]), (136.0, colours[1])] {
            m.cloth(|m| {
                for (z0, z1, tex) in [(116.0, 134.0, surf::CLOTH), (134.0, 292.0, colour)] {
                    self.put(m, [26.0, 28.0], [v - 21.0, v + 21.0], [z0, z1], tex);
                }
            });
            m.detail(|m| {
                let rod = [v - 24.0, v + 24.0];
                self.put(m, [24.0, 32.0], rod, [292.0, 298.0], surf::WOOD);
            });
        }
    }
}

pub fn build(m: &mut Map) {
    let dungeon = Gatehouse {
        out: Out::North,
        face: 1216.0,
        stone: surf::GATE,
    };
    dungeon.walls(m);
    dungeon.barred(m);
    dungeon.fires(m);
    let arena = Gatehouse {
        out: Out::East,
        face: 1728.0,
        stone: surf::ARENA_GATE,
    };
    arena.walls(m);
    arena.barred(m);
    arena.banners(m, surf::TEAMS);
    south_gate(m);
    bell_tower(m);
}

/// The gate a new character came in by: two low towers and oak doors, shut.
fn south_gate(m: &mut Map) {
    for x in [-224.0, 96.0] {
        m.boxb(
            [x, -1856.0, DEEP],
            [x + 128.0, -1728.0, 288.0],
            surf::YARD_WALL,
            surf::CAP,
            surf::CAP,
        );
        m.boxb(
            [x - 8.0, -1864.0, 288.0],
            [x + 136.0, -1720.0, 320.0],
            surf::CAP,
            surf::CAP,
            surf::CAP,
        );
    }
    // Flush with the Yard's wall: whoever arrives has the camera at their back, and in a
    // recess it stood under the lintel, a black band over the first thing they saw.
    block(
        m,
        [-ARCH, -1776.0, DEEP],
        [ARCH, -1730.0, 160.0],
        surf::WOOD,
    );
    block(
        m,
        [-ARCH, -1776.0, 160.0],
        [ARCH, -1728.0, 256.0],
        surf::YARD_WALL,
    );
    m.detail(|m| {
        for z in [32.0, 112.0] {
            block(
                m,
                [-ARCH, -1730.0, z],
                [ARCH, -1728.0, z + 10.0],
                surf::IRON,
            );
        }
        block(m, [-2.0, -1730.0, 0.0], [2.0, -1729.0, 160.0], surf::DARK);
        block(m, [-64.0, -1730.0, 68.0], [64.0, -1726.0, 80.0], surf::BEAM);
    });
}

/// The Bell Tower: 20 m to its top, the tallest thing in the town, its bell in the open.
fn bell_tower(m: &mut Map) {
    let ([x0, y0], [x1, y1]) = ([-704.0, 480.0], [-544.0, 640.0]);
    m.boxb(
        [x0, y0, DEEP],
        [x1, y1, 496.0],
        surf::TOWER,
        surf::CAP,
        surf::CAP,
    );
    block(
        m,
        [x0 - 8.0, y0 - 8.0, 496.0],
        [x1 + 8.0, y1 + 8.0, 512.0],
        surf::CAP,
    );
    m.detail(|m| {
        for x in [x0, x1 - 28.0] {
            for y in [y0, y1 - 28.0] {
                block(m, [x, y, 512.0], [x + 28.0, y + 28.0, 624.0], surf::TOWER);
            }
        }
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        m.disc([cx, cy], 34.0, 8, [548.0, 564.0], surf::IRON, surf::IRON);
        m.disc([cx, cy], 26.0, 8, [564.0, 600.0], surf::IRON, surf::IRON);
        block(
            m,
            [x0 + 28.0, cy - 5.0, 600.0],
            [x1 - 28.0, cy + 5.0, 612.0],
            surf::WOOD,
        );
        // Two slits up the stair, on the sides the Square and the road see.
        for z in [280.0, 400.0] {
            block(
                m,
                [cx - 8.0, y0 - 2.0, z],
                [cx + 8.0, y0, z + 48.0],
                surf::DARK,
            );
            block(
                m,
                [x1, cy - 8.0, z],
                [x1 + 2.0, cy + 8.0, z + 48.0],
                surf::DARK,
            );
        }
    });
    block(
        m,
        [x0 - 8.0, y0 - 8.0, 624.0],
        [x1 + 8.0, y1 + 8.0, 640.0],
        surf::CAP,
    );
    m.pyramid(
        [x0 - 20.0, y0 - 20.0],
        [x1 + 20.0, y1 + 20.0],
        640.0,
        784.0,
        surf::ROOF,
        surf::CAP,
    );
}
