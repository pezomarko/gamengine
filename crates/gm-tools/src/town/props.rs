//! The models that stand in the town (`assets/scenery/scenery.toml`), each with the
//! colliders its row gives.
//!
//! A solid model's own box is its `core`: a brush inside the model, in the place of the
//! row's `shadowed` box. While no client drew scenery (until 2026-12-24) a core wore a
//! texture, so that nobody walked into a thing nobody saw; now that the models are drawn
//! (LOOK.md 16) it is unseen, as a row's box is: an open thing (a rack, a table, a cart)
//! would show its core between its legs. The brush is the same either way, and so is what
//! a body walks into.

use super::{places, surf, yard};
use crate::mapgen::{Collider, Map, Prop, Solid};
use crate::scenery::{self, Tier};

const SCENERY: &str = include_str!("../../../../assets/scenery/scenery.toml");

/// Whether the client draws `gm_prop`s (the dungeon's generator has the same switch).
pub(super) const SCENERY_IS_DRAWN: bool = true;

/// What a core wears: its texture while nothing is drawn over it, else the unseen
/// `trigger` of a row's `shadowed` box (solid, and it shadows the ground).
pub(super) fn core_texture(texture: &'static str) -> &'static str {
    if SCENERY_IS_DRAWN { "trigger" } else { texture }
}

struct Things(Vec<scenery::Row>);

/// The part of a model that is solid, as a brush: a box in the model's own space.
struct Core([f32; 3], [f32; 3]);

impl Things {
    fn row(&self, model: &str) -> &scenery::Row {
        let row = self.0.iter().find(|r| r.key == model);
        row.unwrap_or_else(|| panic!("no model `{model}` in scenery.toml"))
    }

    /// The boxes of a model's row; without the `shadowed` ones when a core stands for them.
    fn boxes(&self, model: &str, cored: bool) -> Vec<Collider> {
        let rows = self.row(model).boxes.iter();
        rows.filter(|b| !(cored && b.solid == scenery::Solid::Shadowed))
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

    fn put(&self, m: &mut Map, model: &str, at: [f32; 3], yaw: f32) {
        self.bare(m, model, at, yaw, None, &self.boxes(model, false));
    }

    /// The model alone, or only while `when` holds: what blocks there is the caller's.
    fn bare(
        &self,
        m: &mut Map,
        model: &str,
        at: [f32; 3],
        yaw: f32,
        when: Option<&str>,
        boxes: &[Collider],
    ) {
        let prop = Prop {
            detail: self.row(model).tier == Tier::Detail,
            when,
            ..Prop::new(model, at, yaw)
        };
        m.prop(&prop, boxes);
    }

    /// The model alone, `scale` times the pack's size, over brushes its place builds
    /// unseen: what blocks and shadows there is theirs.
    fn over(&self, m: &mut Map, model: &str, at: [f32; 3], yaw: f32, scale: f32) {
        let prop = Prop {
            detail: self.row(model).tier == Tier::Detail,
            scale,
            ..Prop::new(model, at, yaw)
        };
        m.prop(&prop, &[]);
    }

    fn cored(&self, m: &mut Map, model: &str, at: [f32; 3], yaw: f32, core: &Core) {
        self.bare(m, model, at, yaw, None, &self.boxes(model, true));
        let (solid, mins, maxs) = (Solid::Shadowed, core.0, core.1);
        let part = Collider { solid, mins, maxs };
        m.detail(|m| m.collider(&Prop::new(model, at, yaw), &part, core_texture(surf::WOOD)));
    }
}

const BARREL: Core = Core([-8.0, -8.0, 0.0], [8.0, 8.0, 27.0]);
const CRATE: Core = Core([-12.0, -12.0, 0.0], [12.0, 12.0, 27.0]);
const CRATE_BIG: Core = Core([-16.0, -15.0, 0.0], [16.0, 15.0, 36.0]);
const BENCH: Core = Core([-7.0, -43.0, 12.0], [7.0, 43.0, 16.0]);
const TABLE: Core = Core([-15.0, -43.0, 21.0], [15.0, 43.0, 25.0]);
const STAND: Core = Core([-9.0, -20.0, 2.0], [9.0, 20.0, 28.0]);
const WORKBENCH: Core = Core([-14.0, -30.0, 2.0], [14.0, 30.0, 27.0]);
const CART: Core = Core([-60.0, -24.0, 20.0], [12.0, 24.0, 36.0]);
const TRUNK: Core = Core([-6.0, -6.0, 0.0], [6.0, 6.0, 92.0]);

pub fn build(m: &mut Map) {
    let t = Things(scenery::parse(SCENERY).expect("the scenery table").model);
    yard(&t, m);
    square(&t, m);
    gates(&t, m);
    // Pines outside the town, on the ground nobody sees: their tops over the roofs. No body
    // gets there, so they have no colliders.
    for (i, (x, y)) in [
        (-1440.0, 600.0),
        (-1400.0, -300.0),
        (-1300.0, -1300.0),
        (2060.0, 800.0),
        (2060.0, -700.0),
        (600.0, 1600.0),
        (-560.0, 1560.0),
        (1240.0, -1000.0),
    ]
    .into_iter()
    .enumerate()
    {
        let model = ["pine_a", "pine_b"][i % 2];
        let at = [x, y, super::houses::BEHIND_TOP];
        t.bare(m, model, at, i as f32 * 50.0, None, &[]);
    }
}

fn yard(t: &Things, m: &mut Map) {
    // At either end of the rack.
    for x in [160.0, 408.0] {
        t.cored(m, "weapon_stand", [x, -1304.0, 0.0], 270.0, &STAND);
    }
    // In the crouch course's court, for whoever gets in.
    t.cored(m, "barrel", [-688.0, -1712.0, 0.0], 0.0, &BARREL);
    t.cored(m, "barrel", [-662.0, -1712.0, 0.0], 0.0, &BARREL);
    t.cored(m, "crate_big", [-684.0, -1676.0, 0.0], 0.0, &CRATE_BIG);
    // Along the north wall, to watch the rings from.
    for x in [-480.0, 296.0] {
        t.cored(m, "bench", [x, -670.0, 0.0], 90.0, &BENCH);
    }
    // The long rack, its weapons to the south where the newcomer comes from; the range's
    // fence, eight lengths of 104 from the firing line's end to the butts.
    let [x0, x1, y] = yard::RACK;
    t.over(m, "rack_long", [(x0 + x1) / 2.0, y, 0.0], 270.0, 1.0);
    let length = (yard::BUTTS - yard::FENCE_FROM) / 8.0;
    for i in 0..8 {
        let y = yard::FENCE_FROM + length * (i as f32 + 0.5);
        t.over(m, "fence", [yard::FENCE, y, 0.0], 0.0, length / 64.0);
    }
    let [x, y] = places::YARD_TREE;
    t.cored(m, "tree_bare", [x, y, 0.0], 20.0, &TRUNK);
    for s in [-1.0f32, 1.0] {
        torch(t, m, [108.0 * s, -668.0]);
    }
}

fn square(t: &Things, m: &mut Map) {
    for (i, [x, y]) in places::TREES.iter().enumerate() {
        t.cored(m, "tree_bare", [*x, *y, 0.0], 140.0 * i as f32, &TRUNK);
    }
    // The well's roof on its two posts, which stand east and west of the ring.
    t.over(m, "well_roof", [0.0, 0.0, 0.0], 90.0, places::WELL_ROOF);
    // A post a signpost and an arm a place it names, each the way its `gm_sign` points.
    for s in places::SIGNPOSTS {
        let [x, y] = s.at;
        t.over(m, "sign_post", [x, y, 0.0], 0.0, 1.0);
        for (i, (yaw, _)) in s.arms.iter().enumerate() {
            let at = [x, y, places::arm_foot(i)];
            t.over(m, "sign_arm", at, *yaw as f32, 1.0);
        }
    }
    for ([x, y], yaw) in places::LANTERNS {
        t.over(m, "lantern_post", [x, y, 0.0], yaw, places::LANTERN_SCALE);
    }
    // The tavern's sign stands out north from its wall, the smithy's east.
    let [x, y] = places::TAVERN_SIGN;
    t.over(m, "sign_hanging", [x, y, 70.0], 90.0, 1.0);
    let [x, y] = places::SMITHY_SIGN;
    t.over(m, "sign_hanging", [x, y, 70.0], 0.0, 1.0);
    // Before the tavern.
    let [x, y] = places::TABLE;
    t.cored(m, "table", [x, y, 0.0], 90.0, &TABLE);
    t.cored(m, "bench", [x, y + 29.0, 0.0], 90.0, &BENCH);
    t.put(m, "altar_cloth", [-432.0, 408.0, 44.0], 270.0);
    // The smithy: the anvil before the shed, the tools on its back wall.
    let [x, y] = places::ANVIL;
    t.over(m, "anvil_log", [x, y, 0.0], 180.0, 1.0);
    for y in [-162.0, -96.0] {
        t.over(m, "tool_rack", [places::SMITHY_BACK, y, 56.0], 0.0, 1.0);
    }
    t.cored(m, "workbench", [-940.0, -128.0, 0.0], 0.0, &WORKBENCH);
    t.put(m, "bucket", [-900.0, 192.0, 0.0], 0.0);
    // The market's edges; nothing stands before the first row, where the buyers do. The
    // cart is by the house wall in the lane between the Square and the market.
    t.cored(m, "cart", [420.0, 604.0, 0.0], 0.0, &CART);
    t.cored(m, "barrel", [604.0, 1036.0, 0.0], 0.0, &BARREL);
    t.cored(m, "crate", [632.0, 1036.0, 0.0], 0.0, &CRATE);
    t.cored(m, "crate_big", [528.0, 700.0, 0.0], 0.0, &CRATE_BIG);
    t.put(m, "sack", [530.0, 730.0, 0.0], 15.0);
    t.put(m, "apple_crate", [664.0, 1040.0, 0.0], 90.0);
}

/// A torch on a wall that faces south, its cup where the generator's fire burns: 8 out
/// from the wall and 17 up.
fn torch(t: &Things, m: &mut Map, [x, wall]: [f32; 2]) {
    t.put(m, "torch", [x, wall, 78.0], 270.0);
}

/// The Dungeon Gate's torches, braziers and raised portcullis; the Arena Gate's portcullis
/// twice: chained while the character may not go there, raised once it may.
fn gates(t: &Things, m: &mut Map) {
    let (north, east) = (1216.0, 1728.0);
    for s in [-1.0f32, 1.0] {
        torch(t, m, [176.0 * s, north]);
        // (Its core, with the coals, is the gate's.)
        let at = [224.0 * s, north - 36.0, 0.0];
        t.bare(m, "brazier", at, 270.0, None, &[]);
    }
    // Three bays of 64 fill a mouth of 192.
    for v in [-64.0, 0.0, 64.0] {
        t.bare(m, "portcullis", [v, north + 46.0, 120.0], 270.0, None, &[]);
        let foot = |z: f32| [east + 46.0, v, z];
        let locked = Some("locked:arena");
        t.bare(m, "portcullis_chained", foot(0.0), 180.0, locked, &[]);
        let open = Some("open:arena");
        t.bare(m, "portcullis", foot(120.0), 180.0, open, &[]);
    }
}
