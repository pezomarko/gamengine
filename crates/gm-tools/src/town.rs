//! Generator for the town map (PLAN.md 11.8 Phase 6; the plan of 2026-12-23, drawn to
//! scale before it was built): a small walled town a new character reads at a glance. It
//! arrives in the Yard's south gateway, facing north, and the whole first hour lies on one
//! line ahead: the dummies, a sparring master in a ring of sand, the arch, the well, and at
//! the end of the road the towers of the Dungeon Gate. The Square has the smithy to its
//! west, the market to its north-east, the barred Arena Gate at the end of its east road,
//! and in its north-west corner the altar, under the Bell Tower.
//!
//! 32 units are a metre, north is +Y, the well is the origin. The parts are in `town/`:
//! `yard`, `places` (the square, the smithy, the market), `gates` (the two gates and the
//! towers), `houses`, `props` (the models that stand in it all).

mod gates;
mod houses;
mod places;
mod props;
mod yard;

use crate::mapgen::{Air, Bake, Map, Sun};

/// Which tile each surface wears (the tiles of assets/textures/textures.toml, CONTENT.md
/// 15): the one place a new set of tiles is put in.
mod surf {
    /// The roads and the market's ground, and the smooth way down the middle of a road.
    pub const ROAD: &str = "cobble";
    pub const WAY: &str = "cobble_worn";
    /// The Square's flags.
    pub const SQUARE: &str = "paving";
    /// The practice ground and the range.
    pub const EARTH: &str = "dirt";
    /// The masters' rings, and the wood that edges them.
    pub const SAND: &str = "yard_sand";
    pub const KERB: &str = "wood_plank";
    /// The Yard's wall, and what caps a wall.
    pub const YARD_WALL: &str = "stone_wall";
    pub const CAP: &str = "stone_trim";
    /// The gatehouses, the Bell Tower, the dark inside a gate.
    pub const GATE: &str = "dng_block";
    pub const ARENA_GATE: &str = "brick_red";
    pub const TOWER: &str = "stone_wall";
    pub const DARK: &str = "soot_stone";
    /// Houses: the lower storey, the timbered upper one, the plastered one, a brick one.
    pub const PLASTER: &str = "plaster_warm";
    pub const TIMBER: &str = "timber_wall";
    pub const BRICK: &str = "brick_red";
    pub const PLINTH: &str = "stone_wall";
    pub const ROOF: &str = "roof_tile";
    /// Beams, shutters; doors, posts and planks; a window with a lamp behind it.
    pub const BEAM: &str = "wood_dark";
    pub const WOOD: &str = "wood_plank";
    pub const LAMP: &str = "light_panel";
    /// Iron: bars, the anvil, the bell.
    pub const IRON: &str = "metal_iron";
    /// The smithy.
    pub const HEARTH: &str = "soot_stone";
    pub const COALS: &str = "coals";
    pub const CHIMNEY: &str = "brick_red";
    /// The market's marked tiles, and the awnings' two stripes of cloth.
    pub const TILE: &str = "market_tile";
    pub const AWNING: [&str; 2] = ["cloth_cream", "cloth_red"];
    /// Cloth: a plain one, and the band across it. The two teams' colours, either side
    /// of the Arena Gate's mouth. A target's middle.
    pub const CLOTH: &str = "cloth_cream";
    pub const BAND: &str = "cloth_red";
    pub const TEAMS: [&str; 2] = ["cloth_red", "cloth_blue"];
    pub const TARGET: &str = "cloth_red";
    /// The altar's top.
    pub const ALTAR: &str = "altar_stone";
    pub const SKY: &str = "sky_day";
    /// Never drawn: the ground nobody can see.
    pub const UNSEEN: &str = "skip";
}

/// The town with its outer houses: west, south, east, north.
const BOUNDS: [f32; 4] = [-1344.0, -1920.0, 1984.0, 1472.0];
/// The sky stands this far outside, with room for trees between.
const OUTSIDE: f32 = 288.0;
const SKY: f32 = 832.0;
/// Ground brushes go this far down; what stands on the ground starts there too.
const DEEP: f32 = -16.0;
/// Half the width of the roads, the arch and the mouths of the gates.
const ROAD: f32 = 160.0;
const ARCH: f32 = 96.0;
/// How high the way under the arch is: from the gateway the towers show through it.
const ARCH_TOP: f32 = 208.0;
/// A body's middle over the ground: where marks stand.
const MARK: f32 = 24.0;
/// A spawn: a little higher, so nobody starts in the floor.
const SPAWN: f32 = 40.0;

/// The market: `COLS × ROWS` tiles of `TILE` units, `PITCH` apart, the first tile's centre
/// at `MARKET`. `gm_stall_grid` carries the same numbers to the zone.
pub const COLS: u32 = 6;
pub const ROWS: u32 = 5;
pub const TILE: f32 = 128.0;
pub const PITCH: f32 = 160.0;
const MARKET: [f32; 2] = [656.0, 304.0];

/// A banner's cloth from its foot (0) to its rod (1): plain, a dark band, plain.
const BANNER: [(f32, f32, &str); 3] = [
    (0.0, 0.125, surf::BAND),
    (0.125, 0.75, surf::CLOTH),
    (0.75, 1.0, surf::BAND),
];

/// General spawns in the Square: how many of the lattice's points are used.
const SPAWNS: usize = 128;

/// Late afternoon: the sun from the west-south-west, 38 degrees up, its edges soft; the
/// blue dome in its shadows.
const BAKE: Bake = Bake {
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
    ..Bake::indoors(18, [170, 185, 220])
};

/// A clear sky warm at the horizon, and a thin haze a notch darker than it: a seventh of
/// it from where a new player arrives to the far gate, 2,800 units. (The horizon's own
/// colour at 0.00012, and this one at 0.0001 in the town as built, lifted every shadow
/// across a yard to a brown mist: seen in the captures, LOOK.md 14.4.)
const AIR: Air = Air {
    sky: Some(([58, 112, 190], [232, 200, 160])),
    sun_color: Some([255, 226, 178]),
    fog: Some((0.00006, [196, 172, 142])),
};

/// A box of one texture.
fn block(m: &mut Map, mins: [f32; 3], maxs: [f32; 3], tex: &str) {
    m.boxb(mins, maxs, tex, tex, tex);
}

/// The town as `.map` text.
pub fn generate() -> String {
    let mut m = Map::new();
    m.comment(&[
        "gamengine town: the Yard, the Square and its roads. Generated by",
        "`gm-tools map gen-town`: edit the generator (crates/gm-tools/src/town.rs), not",
        "this file.",
    ]);
    m.worldspawn("town", &BAKE, &AIR);
    // The valley's piece: the town is where the valley's first half hour is played until the
    // valley takes it over (MUSIC.md 11).
    m.world_key("gm_music", "valley");
    // Its air (SOUND.md 3.3): today's crowd and wind, as the town has always sounded.
    m.world_key("gm_ambience", "murmur,wind");
    shell(&mut m);
    ground(&mut m);
    houses::build(&mut m);
    gates::build(&mut m);
    yard::build(&mut m);
    places::build(&mut m);
    props::build(&mut m);
    areas(&mut m);
    goals(&mut m);
    spawns(&mut m);
    people(&mut m);
    m.finish()
}

/// The sky on every side and above, and the ground nobody sees.
fn shell(m: &mut Map) {
    let [w, s, e, n] = BOUNDS;
    let (x0, y0, x1, y1) = (w - OUTSIDE, s - OUTSIDE, e + OUTSIDE, n + OUTSIDE);
    let t = 16.0;
    block(m, [x0, y0, DEEP - t], [x1, y1, DEEP], surf::UNSEEN);
    for (mins, maxs) in [
        ([x0, y0, SKY], [x1, y1, SKY + t]),
        ([x0 - t, y0, DEEP - t], [x0, y1, SKY]),
        ([x1, y0, DEEP - t], [x1 + t, y1, SKY]),
        ([x0, y0 - t, DEEP - t], [x1, y0, SKY]),
        ([x0, y1, DEEP - t], [x1, y1 + t, SKY]),
    ] {
        block(m, mins, maxs, surf::SKY);
    }
}

/// The ground of every place a body can stand: rectangles that meet and never overlap.
fn ground(m: &mut Map) {
    let way = 64.0;
    for (x0, y0, x1, y1, tex) in [
        // The Yard: earth in the south and along the range, cobbles round the rings.
        (-720.0, -1760.0, 720.0, -1216.0, surf::EARTH),
        (448.0, -1216.0, 720.0, -640.0, surf::EARTH),
        (-720.0, -1216.0, 448.0, -752.0, surf::ROAD),
        (-720.0, -752.0, -way, -640.0, surf::ROAD),
        (way, -752.0, 448.0, -640.0, surf::ROAD),
        (-way, -752.0, way, -640.0, surf::WAY),
        (-ARCH, -640.0, ARCH, -448.0, surf::WAY),
        (-512.0, -448.0, 512.0, 448.0, surf::SQUARE),
        // The smithy: its yard, and the shed's floor.
        (-736.0, -224.0, -512.0, 224.0, surf::ROAD),
        (-960.0, -224.0, -736.0, 224.0, surf::HEARTH),
        // The Dungeon Road and the ground before its gate.
        (-288.0, 448.0, -way, 1216.0, surf::ROAD),
        (-way, 448.0, way, 1216.0, surf::WAY),
        (way, 448.0, ROAD, 1216.0, surf::ROAD),
        (ROAD, 448.0, 512.0, 640.0, surf::ROAD),
        (ROAD, 1056.0, 288.0, 1216.0, surf::ROAD),
        (-ROAD, 1216.0, ROAD, 1424.0, surf::DARK),
        // The Arena Road.
        (512.0, -ROAD, 1728.0, -way, surf::ROAD),
        (512.0, -way, 1728.0, way, surf::WAY),
        (512.0, way, 1728.0, ROAD, surf::ROAD),
        (1728.0, -ROAD, 1936.0, ROAD, surf::DARK),
        // The market.
        (512.0, ROAD, 1600.0, 1056.0, surf::ROAD),
        (1600.0, ROAD, 1728.0, 224.0, surf::ROAD),
    ] {
        block(m, [x0, y0, DEEP], [x1, y1, 0.0], tex);
    }
}

/// The places by name (`gm_area`): what the corner's label says, and where the zone lets a
/// body try what it has not earned (the practice ground and the range). The masters stand
/// outside both: a practising body passes no trial.
fn areas(m: &mut Map) {
    for (key, [x0, y0, x1, y1], practice) in [
        ("yard", [-704.0, -1728.0, 704.0, -1216.0], true),
        ("range", [448.0, -1216.0, 704.0, -704.0], true),
        ("yard_ring", [-704.0, -1216.0, 448.0, -640.0], false),
        ("square", [-512.0, -448.0, 512.0, 448.0], false),
        ("smithy", [-960.0, -224.0, -512.0, 224.0], false),
        ("market", [576.0, 224.0, 1600.0, 1056.0], false),
        ("dungeon_road", [-288.0, 448.0, 160.0, 1248.0], false),
        ("arena_road", [512.0, -160.0, 1760.0, 160.0], false),
    ] {
        m.area(key, [x0, y0, DEEP], [x1, y1, 384.0], practice);
    }
}

/// Where a stage or a place of interest is, and the two ways out.
fn goals(m: &mut Map) {
    for (key, x, y) in [
        ("arrival", -192.0, -1376.0),
        ("yard", 0.0, -1040.0),
        ("rite", -432.0, 320.0),
        ("to:dungeon", 0.0, 1152.0),
        ("to:arena", 1664.0, 0.0),
        ("rack", 288.0, -1392.0),
        ("range", 560.0, -1600.0),
        ("well", 0.0, -96.0),
        ("smith", -576.0, -32.0),
        ("market", 560.0, 336.0),
    ] {
        m.goal(key, [x, y, MARK]);
    }
    m.travel("dungeon", [0.0, 1184.0, MARK], 96.0);
    m.travel("arena", [1696.0, 0.0, MARK], 96.0);
}

/// Whether a spawn at `x`, `y` of the Square is clear of what stands there.
fn clear(x: f32, y: f32) -> bool {
    let near = |cx: f32, cy: f32, r: f32| (x - cx).abs() < r && (y - cy).abs() < r;
    !(near(0.0, 0.0, 104.0)
        || near(-432.0, 368.0, 88.0)
        || near(-320.0, -256.0, 40.0)
        || near(places::TABLE[0], places::TABLE[1] + 16.0, 72.0)
        || places::SIGNPOSTS
            .iter()
            .any(|s| near(s.at[0], s.at[1], 32.0))
        || places::TREES.iter().any(|t| near(t[0], t[1], 48.0)))
}

/// The eight first spawns in the Yard's gateway, 128 more across the Square, and the start
/// of the offline client and of the crowd gates.
fn spawns(m: &mut Map) {
    for (x, y) in [
        (0.0, -1632.0),
        (-64.0, -1632.0),
        (64.0, -1632.0),
        (-128.0, -1600.0),
        (128.0, -1600.0),
        (-40.0, -1688.0),
        (40.0, -1688.0),
        (0.0, -1576.0),
    ] {
        m.spawn_first([x, y, SPAWN], 90);
    }
    let lattice: Vec<(f32, f32)> = (0..13)
        .flat_map(|iy| (0..15).map(move |ix| (ix, iy)))
        .map(|(ix, iy)| (-448.0 + ix as f32 * 64.0, -384.0 + iy as f32 * 64.0))
        .filter(|&(x, y)| clear(x, y))
        .collect();
    assert!(lattice.len() >= SPAWNS, "{} clear points", lattice.len());
    for i in 0..SPAWNS {
        let (x, y) = lattice[i * lattice.len() / SPAWNS];
        m.spawn(x, y, SPAWN, 90, 0);
    }
    m.entity(&[
        ("classname", "info_player_start".into()),
        ("origin", format!("-320 -256 {SPAWN}")),
        ("angle", "30".into()),
    ]);
}

/// The town's people. The masters of the one trial `yard` have three posts (`yard#2` and
/// `yard#3` are the same trial's), so three newcomers need not wait for each other; the
/// partner `spar` and the dummies prove nothing.
fn people(m: &mut Map) {
    for (creature, encounter, x, y, yaw) in [
        ("yard_master", "yard", 0.0, -896.0, 270),
        ("yard_master", "yard#2", -336.0, -896.0, 270),
        ("yard_master", "yard#3", 320.0, -896.0, 270),
        ("yard_master", "spar", -512.0, -1344.0, 0),
        ("dummy", "dummy", -288.0, -1312.0, 270),
        ("dummy", "dummy", -192.0, -1312.0, 270),
        ("dummy", "dummy", -96.0, -1312.0, 270),
        ("dummy", "range", yard::LANES[0][0], yard::LANES[0][1], 270),
        ("dummy", "range", yard::LANES[1][0], yard::LANES[1][1], 270),
        ("dummy", "range", yard::LANES[2][0], yard::LANES[2][1], 270),
        ("smith", "smith", -640.0, -32.0, 0),
    ] {
        m.entity(&[
            ("classname", "gm_creature".into()),
            ("origin", format!("{x} {y} {SPAWN}")),
            ("angle", yaw.to_string()),
            ("creature", creature.into()),
            ("encounter", encounter.into()),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(text: &str, class: &str) -> usize {
        text.matches(&format!("\"classname\" \"{class}\"")).count()
    }

    #[test]
    fn the_town_has_its_places_its_people_and_balanced_blocks() {
        let text = generate();
        assert_eq!(text.matches("{\n").count(), text.matches("}\n").count());
        assert_eq!(text.matches(surf::TILE).count(), (COLS * ROWS) as usize);
        for (class, n) in [
            ("gm_stall_grid", 1),
            ("info_player_start", 1),
            ("gm_spawn", 8 + SPAWNS),
            ("gm_creature", 11),
            ("gm_forge", 1),
            ("gm_altar", 1),
            ("gm_rack", 1),
            ("gm_travel", 2),
            ("gm_area", 8),
            ("gm_goal", 10),
            (
                "gm_sign",
                places::SIGNPOSTS.iter().map(|s| s.arms.len()).sum(),
            ),
        ] {
            assert_eq!(count(&text, class), n, "{class}");
        }
        // The Arena Gate's portcullis hangs twice, three bays each: chained, and open.
        assert_eq!(text.matches("\"when\" \"locked:arena\"").count(), 3);
        assert_eq!(text.matches("\"when\" \"open:arena\"").count(), 3);
        assert_eq!(text.matches("\"first\" \"1\"").count(), 8);
        assert_eq!(text.matches("\"practice\" \"1\"").count(), 2);
        // A light nobody can see the source of is a fault of the map: every one but the
        // sun has its flame.
        assert_eq!(count(&text, "light"), count(&text, "gm_flame"));
        assert_eq!(text, generate(), "the generator is deterministic");
    }

    #[test]
    fn a_post_of_a_trial_stands_outside_every_practice_box() {
        // (A practising body passes no trial.) The masters are at y -896 and the
        // practice boxes end at y -1216, or begin at x 448.
        let text = generate();
        for block in text.split("{\n").filter(|b| b.contains("\"gm_creature\"")) {
            let value = |key: &str| {
                let at = block.find(&format!("\"{key}\" \"")).unwrap() + key.len() + 4;
                block[at..].split('"').next().unwrap().to_string()
            };
            if value("encounter").split('#').next() != Some("yard") {
                continue;
            }
            let at: Vec<f32> = value("origin")
                .split(' ')
                .map(|v| v.parse().unwrap())
                .collect();
            assert!(at[1] > -1216.0 && at[0] < 448.0, "{at:?}");
        }
    }
}
