//! The vocabulary's proving ground (docs/BUILDING.md, "Maps"): a small sunlit court with one
//! of everything a generator can write, compiled and committed like a game map. Nobody
//! plays in it. `gm-bsp`'s tests read it back to prove what the pinned compiler makes of
//! each helper (which hulls a collider is solid in, where its shadow falls, that a roof and
//! a stair are what they look like), and `gm-tools map check` is tested on it.

use crate::mapgen::{Air, Bake, Collider, Fire, Map, Prop, Solid, Sun};

/// Half the court's side, its walls' height and their thickness.
const HALF: f32 = 640.0;
const WALL: f32 = 384.0;
const THICK: f32 = 16.0;

/// Where the row of props stands (y) and the first of them (x); they are `STEP` apart, in
/// the sun, clear of the walls' shadows (`crates/gm-bsp/tests/vocab.rs` knows these).
const ROW_Y: f32 = 160.0;
const ROW_X: f32 = -320.0;
const STEP: f32 = 160.0;

/// A prop's box in its own space: 48 wide and deep, 64 high.
const BOX: ([f32; 3], [f32; 3]) = ([-24.0, -24.0, 0.0], [24.0, 24.0, 64.0]);

/// The raised floor the two flights of steps climb to.
const PLATFORM: ([f32; 2], [f32; 2], f32) = ([448.0, -608.0], [608.0, -432.0], 96.0);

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

const AIR: Air = Air {
    sky: Some(([58, 112, 190], [232, 200, 160])),
    sun_color: Some([255, 226, 178]),
    fog: Some((0.00006, [196, 172, 142])),
};

fn shell(m: &mut Map) {
    let h = HALF;
    m.boxb([-h, -h, -THICK], [h, h, 0.0], "cobble", "cobble", "cobble");
    m.boxb(
        [-h, -h, WALL],
        [h, h, WALL + THICK],
        "sky_day",
        "sky_day",
        "sky_day",
    );
    for (mins, maxs) in [
        ([-h - THICK, -h, 0.0], [-h, h, WALL]),
        ([h, -h, 0.0], [h + THICK, h, WALL]),
        ([-h, -h - THICK, 0.0], [h, -h, WALL]),
        ([-h, h, 0.0], [h, h + THICK, WALL]),
    ] {
        m.boxb(mins, maxs, "wall_brick", "wall_brick", "wall_brick");
    }
}

/// One prop of each kind of solidity, a turned one, and the two faces of a gate.
fn props(m: &mut Map) {
    let boxed = |solid| {
        [Collider {
            solid,
            mins: BOX.0,
            maxs: BOX.1,
        }]
    };
    for (i, (model, solid)) in [
        ("barrel", Solid::Shadowed),
        ("crate", Solid::Plain),
        ("fence", Solid::Clip),
        ("banner_red", Solid::ShadowOnly),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [ROW_X + STEP * i as f32, ROW_Y, 0.0];
        m.prop(&Prop::new(model, at, 0.0), &boxed(solid));
    }
    // A cart turned 30 degrees: its box is 96 long.
    m.prop(
        &Prop::new("cart", [ROW_X + STEP * 4.5, ROW_Y, 0.0], 30.0),
        &[Collider {
            solid: Solid::Shadowed,
            mins: [-48.0, -24.0, 0.0],
            maxs: [48.0, 24.0, 48.0],
        }],
    );
    let gate = [ROW_X + STEP * 5.5, ROW_Y, 0.0];
    for (model, when) in [
        ("portcullis_chained", "locked:arena"),
        ("portcullis", "open:arena"),
    ] {
        m.prop(
            &Prop {
                when: Some(when),
                ..Prop::new(model, gate, 90.0)
            },
            &[],
        );
    }
    m.prop(
        &Prop {
            detail: true,
            scale: 1.5,
            ..Prop::new("bucket", [-560.0, -560.0, 0.0], 0.0)
        },
        &[],
    );
}

/// A house with a gable roof each way, and a platform with a flight of steps each way.
fn building(m: &mut Map) {
    m.boxb(
        [-432.0, 400.0, 0.0],
        [-176.0, 560.0, 160.0],
        "plaster_wall",
        "trim_dark",
        "trim_dark",
    );
    m.gable_x(
        -448.0,
        -160.0,
        384.0,
        576.0,
        160.0,
        240.0,
        "roof_tile",
        "plaster_wall",
    );
    m.boxb(
        [-96.0, 400.0, 0.0],
        [64.0, 560.0, 160.0],
        "timber_wall",
        "trim_dark",
        "trim_dark",
    );
    m.gable_y(
        -112.0,
        80.0,
        384.0,
        576.0,
        160.0,
        240.0,
        "roof_tile",
        "timber_wall",
    );
    let ([x0, y0], [x1, y1], top) = PLATFORM;
    m.boxb(
        [x0, y0, 0.0],
        [x1, y1, top],
        "floor_stone",
        "floor_stone",
        "floor_stone",
    );
    m.stairs_x(x0 - 192.0, x0, y0, y1, 0.0, top, "floor_stone", "ramp_wood");
    m.stairs_y(y1 + 192.0, y1, x0, x1, 0.0, top, "floor_stone", "ramp_wood");
}

fn marks(m: &mut Map) {
    let ([x0, y0], [x1, y1], top) = PLATFORM;
    let on_top = [(x0 + x1) * 0.5, (y0 + y1) * 0.5, top + 24.0];
    m.spawn_first([0.0, -560.0, 40.0], 90);
    m.spawn(96.0, -560.0, 40.0, 90, 0);
    m.entity(&[
        ("classname", "info_player_start".into()),
        ("origin", "-100 -380 40".into()),
        ("angle", "90".into()),
    ]);
    // The practice ground is the row of props; the square is the rest of the court.
    m.area("yard", [-600.0, 64.0, 0.0], [600.0, 256.0, 256.0], true);
    m.area("square", [-HALF, -HALF, 0.0], [HALF, 64.0, 256.0], false);
    m.goal("arrival", [0.0, -400.0, 24.0]);
    m.goal("to:dungeon", [0.0, 560.0, 24.0]);
    m.goal("rite", on_top);
    m.altar(on_top);
    m.rack([-560.0, 0.0, 24.0], Some("bow"));
    m.sign("sign.dungeon", [64.0, 0.0, 0.0], 90);
    m.travel("dungeon", [0.0, 560.0, 24.0], 96.0);
    m.camera(
        "title",
        [0.0, -600.0, 60.0],
        90.0,
        -4.0,
        1.0,
        Some(([0.0, -200.0, 70.0], 40.0)),
    );
    m.camera("creation", [-300.0, -300.0, 60.0], 150.0, 4.0, 1.0, None);
    m.stage("creation", [-400.0, -200.0, 0.0], 330);
    // A torch on the house's wall: the prop, and the fire that is its light and its flame.
    m.prop(&Prop::new("torch", [-304.0, 392.0, 96.0], 270.0), &[]);
    m.fire(&Fire {
        at: [-304.0, 380.0, 112.0],
        light: 200,
        color: [255, 170, 90],
        size: 1.0,
    });
}

/// The court as `.map` text.
pub fn generate() -> String {
    let mut m = Map::new();
    m.comment(&[
        "gamengine vocab: one of everything a map generator can write, for the tests.",
        "Generated by `gm-tools map gen-vocab`: edit crates/gm-tools/src/vocab.rs, not this file.",
    ]);
    m.worldspawn("vocab", &BAKE, &AIR);
    shell(&mut m);
    props(&mut m);
    building(&mut m);
    marks(&mut m);
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_court_has_one_of_everything_and_balanced_blocks() {
        let text = generate();
        assert_eq!(text.matches("{\n").count(), text.matches("}\n").count());
        for class in [
            "gm_prop",
            "gm_area",
            "gm_goal",
            "gm_altar",
            "gm_rack",
            "gm_sign",
            "gm_travel",
            "gm_camera",
            "gm_stage",
            "gm_flame",
            "gm_spawn",
            "func_detail_wall",
            "func_detail_illusionary",
        ] {
            assert!(
                text.contains(&format!("\"classname\" \"{class}\"")),
                "{class}"
            );
        }
        assert_eq!(text.matches("\"gm_prop\"").count(), 9);
        assert_eq!(text, generate(), "the generator is deterministic");
    }
}
