//! The North Gate as a piece of the land (study W5 5; docs/WORLD.md 2.2 and 15): the City's
//! gatehouse on the North Road, a small BSP map placed on the land at a whole-unit offset,
//! the land holed under its footprint and level with its floor round it. Its passage is 8 m
//! wide and 11 m high between two towers to 24 m, a round arch at each face, the portcullis
//! raised in the outer arch, the leaves open against the passage's walls, six torches and
//! two banners.
//!
//! In the piece's own frame, x east and y north as the land's, z 0 at the sill (34.0 m):
//! its origin is land (0, 47,552, 1,088) and its inner bounds x -1,024 to 1,024, y -448 to
//! 576, z -128 to 800. W5's two wall stubs (from the towers' sides along the wall's line to
//! the bounds) are not here: the land's wall runs on into the towers (docs/WORLD.md 15), so
//! that the wall's faces are one solid's across the bounds' edge, and the piece is sealed with
//! sky 64 units outside its bounds.

use crate::mapgen::{Air, Bake, Collider, Fire, Map, Prop, Solid, Sun};
use crate::scenery;

/// Where the piece stands on the land, and its inner bounds in its own frame.
pub const OFFSET: [i32; 3] = [0, 47_552, 1088];
pub const MINS: [i32; 3] = [-1024, -448, -128];
pub const MAXS: [i32; 3] = [1024, 576, 800];
/// The piece's name: its files are `north_gate.bsp` and `.lit`.
pub const NAME: &str = "north_gate";

const SCENERY: &str = include_str!("../../../assets/scenery/scenery.toml");

/// The one sun of the land (W5 8), which bakes the piece too.
const BAKE: Bake = Bake {
    minlight: 18,
    minlight_color: [170, 185, 220],
    sun: Some(Sun {
        light: 230,
        mangle: [20.0, -38.0, 0.0],
        color: [255, 236, 200],
        dome: 80,
        dome_color: [170, 195, 255],
        penumbra: 3,
    }),
    bounce_scale: 1.5,
    dirt_depth: 96,
};

/// The City's air (W5 8): the piece's own, should it be drawn as a map.
const AIR: Air = Air {
    sky: Some(([58, 112, 190], [232, 200, 160])),
    sun_color: Some([255, 226, 178]),
    fog: Some((0.000_011, [196, 172, 142])),
};

const WALL: &str = "stone_wall";
const TRIM: &str = "stone_trim";

fn colliders(row: &scenery::Row) -> Vec<Collider> {
    row.boxes
        .iter()
        .map(|b| Collider {
            solid: match b.solid {
                scenery::Solid::Shadowed => Solid::Shadowed,
                scenery::Solid::Plain => Solid::Plain,
                scenery::Solid::Clip => Solid::Clip,
                scenery::Solid::ShadowOnly => Solid::ShadowOnly,
            },
            mins: b.mins.map(|v| v as f32),
            maxs: b.maxs.map(|v| v as f32),
        })
        .collect()
}

/// A box `x0..x1` by `y0..y1` by `z0..z1` of one texture.
fn block(m: &mut Map, x: [f32; 2], y: [f32; 2], z: [f32; 2], tex: &str) {
    m.boxb([x[0], y[0], z[0]], [x[1], y[1], z[1]], tex, tex, tex);
}

/// The eight voussoirs of an arch between radius 128 and 192 about (x 0, z 224), the face
/// `y0..y1` thick; each corner rounded to a sixteenth of a unit (W5 5.2).
pub fn voussoirs() -> Vec<[[f32; 2]; 4]> {
    let snap = |v: f64| ((v * 16.0).round() / 16.0) as f32;
    let (r0, r1, spring) = (128.0f64, 192.0f64, 224.0f64);
    (0..8)
        .map(|k| {
            let (a0, a1) = (
                k as f64 * std::f64::consts::PI / 8.0,
                (k + 1) as f64 * std::f64::consts::PI / 8.0,
            );
            let p = |r: f64, a: f64| [snap(r * a.cos()), snap(spring + r * a.sin())];
            [p(r0, a0), p(r1, a0), p(r1, a1), p(r0, a1)]
        })
        .collect()
}

fn arch(m: &mut Map, y: [f32; 2]) {
    for v in voussoirs() {
        let at = |p: [f32; 2], y: f32| [p[0], y, p[1]];
        let mut faces = Vec::new();
        for k in 0..4 {
            let (a, b) = (v[k], v[(k + 1) % 4]);
            faces.push((at(a, y[0]), at(b, y[0]), at(a, y[1]), TRIM));
        }
        let c = [
            (v[0][0] + v[1][0] + v[2][0] + v[3][0]) / 4.0,
            (v[0][1] + v[1][1] + v[2][1] + v[3][1]) / 4.0,
        ];
        for yy in y {
            faces.push((at(v[0], yy), at(v[1], yy), at(v[2], yy), TRIM));
        }
        m.convex(&faces, [c[0], (y[0] + y[1]) / 2.0, c[1]]);
    }
}

pub fn generate() -> String {
    let rows = scenery::parse(SCENERY).expect("the scenery table").model;
    let row = |key: &str| {
        rows.iter()
            .find(|r| r.key == key)
            .unwrap_or_else(|| panic!("no model `{key}` in scenery.toml"))
    };
    let mut m = Map::new();
    m.comment(&[
        "The North Gate, a piece of the land (study W5 5): written by `gm-tools map gen-north-gate`.",
        "Origin at land (0, 47552, 1088); inner bounds x -1024..1024, y -448..576, z -128..800.",
    ]);
    m.worldspawn("The North Gate", &BAKE, &AIR);
    // The floor over the whole footprint: the land is holed under it.
    m.boxb(
        [-1024.0, -448.0, -64.0],
        [1024.0, 576.0, 0.0],
        "skip",
        "cobble_worn",
        "skip",
    );
    // The towers, their parapets.
    for (x0, x1) in [(-512.0f32, -128.0f32), (128.0, 512.0)] {
        block(&mut m, [x0, x1], [-320.0, 448.0], [-128.0, 704.0], WALL);
        block(&mut m, [x0, x1], [416.0, 448.0], [704.0, 768.0], TRIM);
        block(&mut m, [x0, x1], [-320.0, -288.0], [704.0, 768.0], TRIM);
        block(
            &mut m,
            [x0, x0 + 32.0],
            [-288.0, 416.0],
            [704.0, 768.0],
            TRIM,
        );
        block(
            &mut m,
            [x1 - 32.0, x1],
            [-288.0, 416.0],
            [704.0, 768.0],
            TRIM,
        );
    }
    // The block over the passage, its underside the passage's ceiling, its parapets.
    m.boxb(
        [-128.0, -320.0, 352.0],
        [128.0, 320.0, 576.0],
        WALL,
        WALL,
        "wood_dark",
    );
    block(
        &mut m,
        [-128.0, 128.0],
        [288.0, 320.0],
        [576.0, 640.0],
        TRIM,
    );
    block(
        &mut m,
        [-128.0, 128.0],
        [-320.0, -288.0],
        [576.0, 640.0],
        TRIM,
    );
    // The two arches, outer and inner.
    arch(&mut m, [256.0, 320.0]);
    arch(&mut m, [-320.0, -256.0]);
    // The leaves, open against the passage's walls, and their iron bands.
    m.detail(|m| {
        for (x0, x1, b0, b1) in [
            (-128.0f32, -112.0f32, -112.0f32, -108.0f32),
            (112.0, 128.0, 108.0, 112.0),
        ] {
            block(m, [x0, x1], [96.0, 224.0], [0.0, 224.0], "wood_dark");
            for z in [[48.0, 64.0], [160.0, 176.0]] {
                block(m, [b0, b1], [96.0, 224.0], z, "metal_iron");
            }
        }
    });
    // The sky round it, 64 units outside the bounds: a compiled map's outside is solid.
    let (x0, x1, y0, y1, z0, z1) = (-1088.0, 1088.0, -512.0, 640.0, -192.0, 864.0);
    let t = 16.0;
    for (mins, maxs) in [
        ([x0 - t, y0 - t, z0 - t], [x1 + t, y1 + t, z0]),
        ([x0 - t, y0 - t, z1], [x1 + t, y1 + t, z1 + t]),
        ([x0 - t, y0 - t, z0], [x0, y1 + t, z1]),
        ([x1, y0 - t, z0], [x1 + t, y1 + t, z1]),
        ([x0, y0 - t, z0], [x1, y0, z1]),
        ([x0, y1, z0], [x1, y1 + t, z1]),
    ] {
        m.boxb(mins, maxs, "sky_day", "sky_day", "sky_day");
    }
    // The portcullis, raised in the outer arch: its lower 128 units show under the arch.
    for x in [-96.0f32, -32.0, 32.0, 96.0] {
        m.prop(
            &Prop::new("portcullis", [x, 288.0, 224.0], 90.0),
            &colliders(row("portcullis")),
        );
    }
    // Six torches, each with its light and flame (8 units out, 17 up), and two banners.
    for (x, y, a) in [
        (-128.0f32, 384.0f32, 0.0f32),
        (128.0, 384.0, 180.0),
        (-128.0, 0.0, 0.0),
        (128.0, 0.0, 180.0),
        (-192.0, -320.0, 270.0),
        (192.0, -320.0, 270.0),
    ] {
        m.prop(
            &Prop::new("torch", [x, y, 160.0], a),
            &colliders(row("torch")),
        );
        let (s, c) = (a.to_radians().sin(), a.to_radians().cos());
        m.fire(&Fire {
            at: [x + (c * 8.0).round(), y + (s * 8.0).round(), 177.0],
            light: 220,
            color: [255, 170, 90],
            size: 1.0,
        });
    }
    for x in [-320.0f32, 320.0] {
        m.prop(
            &Prop::new("banner_red", [x, 448.0, 448.0], 90.0),
            &colliders(row("banner_red")),
        );
    }
    // A spawn of its own on the passage's floor, which `map check` asks of every map; the
    // land's spawns are its places (W5 4.7), and nothing on land reads a piece's.
    m.spawn(0.0, 0.0, 40.0, 270, 0);
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arches_are_w5_s_voussoirs() {
        // north-gate.csv's eight, to the sixteenth.
        let want = [
            [
                [128.0, 224.0],
                [192.0, 224.0],
                [177.375, 297.5],
                [118.25, 273.0],
            ],
            [
                [118.25, 273.0],
                [177.375, 297.5],
                [135.75, 359.75],
                [90.5, 314.5],
            ],
            [
                [90.5, 314.5],
                [135.75, 359.75],
                [73.5, 401.375],
                [49.0, 342.25],
            ],
            [[49.0, 342.25], [73.5, 401.375], [0.0, 416.0], [0.0, 352.0]],
            [
                [0.0, 352.0],
                [0.0, 416.0],
                [-73.5, 401.375],
                [-49.0, 342.25],
            ],
            [
                [-49.0, 342.25],
                [-73.5, 401.375],
                [-135.75, 359.75],
                [-90.5, 314.5],
            ],
            [
                [-90.5, 314.5],
                [-135.75, 359.75],
                [-177.375, 297.5],
                [-118.25, 273.0],
            ],
            [
                [-118.25, 273.0],
                [-177.375, 297.5],
                [-192.0, 224.0],
                [-128.0, 224.0],
            ],
        ];
        assert_eq!(voussoirs(), want);
    }

    #[test]
    fn the_gate_holds_its_brushes_and_its_entities() {
        let text = generate();
        for want in [
            "\"_sunlight_mangle\" \"20 -38 0\"",
            "\"model\" \"portcullis\"",
            "\"model\" \"torch\"",
            "\"model\" \"banner_red\"",
            "\"classname\" \"gm_spawn\"",
        ] {
            assert!(text.contains(want), "{want}");
        }
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 6);
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 6);
        assert_eq!(text.matches("\"model\" \"portcullis\"").count(), 4);
        assert!(!text.contains("stub"));
        assert_eq!(text, generate(), "the same text twice");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/maps/src/north_gate.map");
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            text,
            "assets/maps/src/north_gate.map is the generator's output"
        );
    }
}
