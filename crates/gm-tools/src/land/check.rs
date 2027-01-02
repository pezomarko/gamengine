//! `gm-tools land check DIR`: study W5's own checks (its reference's `diag.mjs` and
//! `edgecheck.mjs`) on what a land's directory holds, and what a body can do on it: every
//! tile read and of the smallest step that holds it; neighbours that agree along every edge;
//! every hole under a piece; no way out of the pair but the tunnel's notch, for a body that
//! walks, crouches, drops off a ledge, or runs, jumps and crouches at a barrier or walks into
//! its joints; every spawn and the start a place a body stands and comes to rest on reached
//! ground, every post, sign and goal by reached ground; the roads' grades; the counts of W5
//! section 10. What is checked is read from the files alone; what the specification fixes
//! (the roads' lines, the fork, the notch, the counts) comes from the land's inputs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use glam::Vec3;
use gm_bsp::Entity;
use gm_core::sim::Mover;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::file::{self, TileData};
use gm_land::land::{FileEntry, Manifest};
use gm_land::regions::{Zone, zone_at};
use gm_land::tile::MAX_RISE;
use gm_land::{Ground, LandWorld, Parts, Piece, Scale, Solid, Tile};

use super::geom::{P, arcs, dist};
use super::ground::crossing;
use super::inputs::Inputs;
use super::probe::{self, Lines};

/// What the specification counts (W5 section 10), as this land carries it: one solid a house
/// (walls and gable), the civic buildings 4 solids for 7 boxes, eight stretches more of the
/// City's wall and eight of its parapet (docs/WORLD.md 15).
pub struct Counts {
    pub tiles: usize,
    pub solids: usize,
    pub unseen: usize,
    /// The instances of each of the land's models, in the manifest's order.
    pub instances: &'static [usize],
    pub pieces: usize,
    pub zones: usize,
    pub waters: usize,
    pub areas: usize,
    pub signs: usize,
    pub goals: usize,
    pub spawns: usize,
    pub starts: usize,
    pub stalls: usize,
    pub props: usize,
}

pub const PAIR: Counts = Counts {
    tiles: 1482,
    // 8,654 row houses (the drawn 1,552 parts cut in rows, G16), 255 + 255 of the wall, 20 towers, 12 + 6 of the gates, 154 landmarks (the
    // tavern's eleven solids in the place of the drawn block's walls and roof, the forge's
    // lean-to, hearth and chimney in the place of its chimney: G8), 227 of the
    // test's edge, 227 rocks.
    solids: 9810,
    // 14,085 trunks and 63 colliders of props (G8's eleven sign posts in the City and before
    // the North Gate).
    unseen: 14_148,
    instances: &[13_433, 652],
    pieces: 1,
    zones: 2,
    waters: 15,
    areas: 20,
    signs: 51,
    goals: 5,
    spawns: 115,
    starts: 1,
    stalls: 1,
    props: 115,
};

/// What the first build counts (docs/WORLD.md 16): the pair's, the West Pass's 22 stretches
/// and 4 gate boxes of the test edge left out, and the valley's (W10 10 as this land carries
/// it): its 1,140 solids less the 39 its dressing replaces, its weirs' 96 sills, the trees'
/// trunks and the bushes' boxes, the ten models' instances, its dressing's placed and strewn
/// things and their colliders, its buildings over their boxes, its places but the goal beyond the shut Narrows and the 14 props the dressing
/// replaces.
pub const FIRST: Counts = Counts {
    tiles: 1482,
    // The pair's 9,810 less the test edge's 26 West Pass rows; the valley's 1,369 of its
    // table's 1,400 rows (a roof on its walls' footprint one solid with them; the passes'
    // climbing stretches in pieces since 2026-12-27) less the 53 its dressing replaces (the
    // Narrows' shut gate and 14 stretches on the walls' unwalkable ends among them, which
    // stay as colliders, unseen), and its 96 weirs' sills. 32 more since the training ground
    // stands inside the monastery's wall (2026-12-31, TB-199): its Yard's 23 wall stretches,
    // the Gateway's 2 posts, the crouch course's 5, the range's butt and the masters' shelter;
    // and the old site's 32 fewer since Monastery 11 cleared it from the heart (TB-200). 18
    // more since the herb garden's eight beds are stepped down the slope in 26 lengths
    // (TB-285, 2027-01-01). One fewer since the porter's lodge is a piece (TB-298,
    // 2027-01-02): its walls' box; one fewer each since the masters' shelter, the infirmary
    // and the barn are (TB-299, TB-301, TB-300).
    solids: 11_211,
    // The pair's 14,148; the valley's 22,911 trunks and bushes' boxes, its 14 props'
    // colliders (the stands, the carts...: the ten benches gone), the Narrows' shut gate
    // and the 14 wall stretches under the crags,
    // the boxes of the dressing's placed models and the 724 of its strewn ones (rocks
    // and haystacks) that stop a body. Since 2026-12-27 (G19) 39 fewer: the trees and
    // bushes wood.04 lost to the Old Quarry's hill and steep faces; 169 more since the stand
    // on the hill's top (G25): its 76 trunks and the boxes of 93 of its 121 of scrub; one
    // more since the stream's bed was widened to a cell (TB-88): an alder. 235 more since the
    // new ground (2026-12-30, TB-194 to TB-196): the strewn rocks of the slopes and the trees
    // follow its slopes and the foothills' feet of the faces, ground a tree grows on. 460 fewer
    // since the strong hills (2026-12-31, TB-198): no tree or bush grows on their rock sides
    // (over 35 deg), and more rocks of the slopes lie on them (boulders 157, crags 84, rock_b
    // 724, rock_small 889). Two more since the training ground stands in the monastery's wall
    // (TB-199): four clips (the Gateway's two posts, the shelter's roof, the moved S7's post), one tree fewer (the
    // monastery garden's in the range, 4.5 m from its wall). 127 fewer since the old site is
    // cleared from the heart (TB-200): the boxes of its dressing's models (the rings' and the
    // range's rails, the benches, the stores, the cart), and the strewn rocks the open ground
    // there takes in place of its banks'. 120 more since the training ground is dressed in the
    // monastery's wall (TB-201, 2026-12-31): the boxes of its dressing's models (the old
    // site's carried, the arrival's cart, stores, fires and shrine) and two clips against the
    // Leap (over the rack and the shrine). With TB-242's clips (merged 2026-12-31): the gate's
    // leaves, the court well's roof and the signpost S6 (`boxes.csv`, painted unseen; S7's
    // own is TB-199's); five over the roofs of the porter's lodge, the guest hall, the
    // infirmary and the barn, and over the smithy's piece past its top; the precinct's 148
    // caps, a clip over each of the wall's 146 stretches and the east gate's two piers; and
    // the gate's beam's cap (TB-242's tester). 970 more since the forest by default (TB-207,
    // 2026-12-31, on that ground): the forest's 16,746 trees and the edge band's 1,404 trees and
    // 1,773 bushes' boxes, the forest's 1,888 bushes inside it (the five woods' understorey and
    // edge gone), and the rocks of the woods over the whole forest (rock_b 1,444, rock_small
    // 2,154). 14,689 more since the clumps (TB-208, 2026-12-31): 61 living trees a hectare
    // where 43 stood, an old tree's three boxes and a giant's two (`trunk_u` a list), the edge
    // band's 6,000 trees and no bush, the woods' rocks on the forest's floor alone. One more
    // since the Dungeon's portcullis is two bays (TB-57): the second bay's clip box. 20 fewer
    // since the hills' tops and views and the giants' rings (TB-261, 2026-12-31): the old trees
    // and the pines drawn elsewhere, fewer of them on the slopes.
    // One more since TB-262: S14's post. 106 fewer since the woods' rocks are thinned to their
    // table (TB-209, 2027-01-01): rock_b's boxes. 57 more since the stands' ages (TB-261,
    // 2027-01-01): the young stands' closer trees and the bushes and rocks about them. One
    // more since the herb garden's scarecrow (TB-285, 2027-01-01): its post's clip. 81 more
    // since the precinct's orchard (TB-287, 2027-01-01): its trees' trunks. 11 more since the
    // builders' yard at the church (TB-290, 2027-01-02): the boxes of its three cut blocks, two
    // timber stacks, cart, bench and the crane's mast, the scaffold's clip, and the two caps
    // over the scaffold and the mast (`boxes.csv`). 17 more since the outer court is dressed
    // (TB-290): the boxes of its five benches, four barrels, two crates, two carts and four
    // woodpiles. 43 more since the church road and the way to the cloister are marked
    // (TB-290): the boxes of 18 lantern posts, two wayside crosses (their steps and shafts) and a
    // bench, and the 20 caps over the posts and the crosses (`boxes.csv`). One more since the
    // scarecrow is remade (TB-329, 2027-01-02): the cap over its post. 74 more since the
    // house's fields (TB-288, 2027-01-02): the fences' 58 clips, the scarecrows' posts and
    // their two caps, the twelve haystacks' and the two carts' boxes, five meadow rocks fewer.
    // Two fewer since the gate's fields (TB-289): the rocks of the abbey meadow's plots.
    // Three fewer since the orchard keeps off the worn track to the cloister (TB-288's cure):
    // three orchard trees' trunks.
    // One fewer since the porter's lodge is a piece (TB-298, 2027-01-02): its roof's clip box;
    // one fewer each since the masters' shelter, the infirmary and the barn are (TB-299,
    // TB-301, TB-300): theirs. Five more since the court's first view is alive (TB-351,
    // 2027-01-02): the boxes of the salt cart, its two barrels and its crate, and of the fire's
    // logs (a prop).
    unseen: 54054,
    // bo_pine, bo_tree (the pair's), then the valley's nineteen models in `[trees] models`'
    // order (nine more since TB-208: oak_old, ash_old, birch, edge_tree, fir, snag, log_fallen,
    // oak_giant, lime_giant),
    // then the dressing's models in the order of their first row in `dressing.csv`: shrine,
    // camp_tripod, log_seat, mill_wheel, sluice, haystack, trough, beehives, gate_leaf,
    // well_ring, glag_year (the bell tower's date stone since 2026-12-30, TB-214), beacon,
    // crane, cut_blocks, spoil_heap, tent, palisade, boulder, crag, reeds, war_banner,
    // brazier, crate_big, barrel, anvil_log, crate, rock_b (the placed ones, and the strewn
    // haystacks, boulders, crags and rocks; the camps' and the Spring's since 2026-12-27,
    // G11), banner_yard and torch (the arch's and the Yard's Gateway's), bucket, lantern_post,
    // bench, cart, sack and apple_crate (the Green's and the market's), fence, rock_small
    // (the Yard's two at its walls' feet, the rest strewn), rack_long, weapon_stand,
    // hay_target (the Yard's, since TB-201), herb_row and cabbage_row (the herb garden's
    // beds, four rows each, since TB-286), bean_row, grain_strip, sheaf, scarecrow, barrow and
    // basket (its beds 7 and 8 and its walks, TB-285), scaffold, timber_stack and workbench
    // (the builders' yard at the church, TB-290), woodpile (the court's, TB-290),
    // wayside_cross (the church road's and the cloister way's, TB-290); then the
    // strewn ones' in the order of their first
    // thing: vine_row (the ground cover the client grows since 2026-12-26, CONTENT.md 17, is
    // none of the land's); then the buildings' in the order of their first row in
    // `buildings.csv`: cottage, cottage_b, farmhouse, byre, barn, mill_house, porter_lodge,
    // gatehouse, watch_tower, dungeon_front, mill_bridge, street_arch, guest_hall, infirmary,
    // monastery_barn, quarry_shelter (the quarry's and the masters' by the rings),
    // footbridge, bell_tower, range_butt, crate_stack (the training ground's in the
    // monastery's wall). Since 2026-12-31 (TB-199) one orchard_tree fewer (the monastery
    // garden's that stood in the range); 81 more since the precinct's orchard along the way
    // from the court to the church (TB-287, 2027-01-01). The old site's dressing went from the
    // heart with it (TB-200), and its training ground's rows came back in the monastery's wall
    // (TB-201): the
    // weeds at the walls' feet (196 reeds, 2 rocks), the rack and its stands, the range's
    // targets, rail and stores, the rings' rails, the benches, the stores, the straw and four
    // braziers; with the arrival's own: a cart and its load, stores, two fires and a shrine.
    // Since 2027-01-01 (TB-286) the herb garden planted: 231 rows of herbs and 218 of
    // cabbages on its beds, 32 reeds in the fishpond's margins, two hives; 352 of each since
    // the beds are stepped down the slope, a row runs its bed's whole length and beds 7 and 8
    // are planted too (TB-285); 264 of each since beds 7 and 8 have their own crops (TB-285):
    // bean_row 44, grain_strip 28, sheaf 29, scarecrow 1, barrow 1 and basket 2 after them.
    // Since 2027-01-02 (TB-290) the builders' yard at the church: crane 2, cut_blocks 9,
    // bucket 6, cart 4, sack 14, and scaffold 1, timber_stack 2 and workbench 1 after basket;
    // the outer court's doors and well (TB-290): trough 6, crate_big 9, barrel 24, crate 7,
    // bucket 7, bench 14, cart 6, sack 19, and woodpile 4 after workbench; the church road
    // and the way to the cloister (TB-290): lantern_post 22, bench 15, and wayside_cross 2
    // after woodpile. Three orchard trees fewer since the orchard keeps off the worn track to the
    // cloister (TB-288's cure, 2027-01-02: 78 of the precinct orchard's places). Since TB-288 (2027-01-02) the house's fields in the precinct's north
    // strip, by their rule: haystack 12, cart 2, fence 58, grain_strip 42, sheaf 86,
    // scarecrow 2, vine_row 120 more, and grain_stand 200 after vine_row; two rock_b and
    // five rock_small fewer (the meadows' rocks leave the plots). Since TB-289 the gate's
    // fields outside the wall: grain_strip 20, sheaf 18, grain_stand 48 more; two rock_b and
    // one rock_small fewer.
    // Since 2027-01-02 (TB-298) no porter_lodge: the lodge is a piece, its model placed
    // nowhere; one quarry_shelter (the quarry's) since the masters' shelter is (TB-299); no
    // infirmary and no monastery_barn since they are (TB-301, TB-300), their models placed
    // nowhere. Since TB-351 (2027-01-02) the court's salt cart and its fire: camp_tripod 3,
    // barrel 26, crate 8, bucket 8, cart 9, sack 22.
    instances: &[
        13433, 652, 7366, 4700, 2798, 5031, 999, 229, 1149, 1895, 54, 0, 2064, 1490, 3333, 1489,
        745, 262, 133, 9, 1, 5, 3, 28, 1, 1, 29, 6, 4, 10, 2, 1, 2, 2, 9, 3, 5, 8, 69, 40, 774, 10,
        11, 9, 26, 2, 8, 972, 4, 4, 8, 22, 15, 9, 22, 1, 152, 1422, 1, 2, 3, 264, 264, 44, 90, 133,
        3, 1, 2, 1, 2, 1, 4, 2, 2046, 248, 4, 4, 2, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ],
    // The North Gate and the valley's church, cloister and smithy; the porter's lodge since
    // 2027-01-02 (TB-298), the masters' shelter, the infirmary and the barn since the same day
    // (TB-299, TB-301, TB-300).
    pieces: 8,
    zones: 3,
    // The pair's 15 and the valley's 122 (W10 10's 102 bodies, some in pieces on the land's
    // 4 m cells; 34 fewer since the stream's beds were widened to a cell, TB-88).
    waters: 137,
    // 43 since the cloister's kitchen and refectory are rooms (2027-01-02, TB-297), 45
    // since its cellar and storeroom are, 46 since its chapter house is, 48 since its writing
    // room and library are; 49 since the porter's lodge is (TB-298), 50 since the masters'
    // shelter is (TB-299), 51 since the infirmary is (TB-301), 52 since the barn is (TB-300).
    areas: 52,
    // 91 since S7's arm to the Training Yard (2026-12-31, TB-199).
    // 95 since TB-262 (2026-12-31): the Dungeon on S6, S7 and S14, the Monastery on S14. 96
    // since its follow-up (2027-01-01): the Dungeon on S4. 97 since S7's arm to the
    // cloister (2027-01-02, TB-297).
    signs: 97,
    // The pair's 5 (W5's 3, G8's `hire` and `to:arena`) and the valley's 19 but to:lake_country;
    // 23 since brother Krševan's place of the ringed stone in the Old Quarry (2027-01-02, TB-309).
    goals: 23,
    spawns: 256,
    starts: 1,
    stalls: 2,
    // The valley's props less the ten benches and four shrines' bowls its dressing replaces.
    // Since 2026-12-27 (G18) two more signposts (S12, S13: 2 posts, 7 arms; 7 signs) and two
    // more rest places (r12, r13: a fire's logs and 9 spawns each, 4 log seats; 2 standards at
    // the Dungeon's cutting: 6 colliders more). One more since 2026-12-31 (TB-199): S7's arm
    // to the Training Yard; two fewer since the old site is cleared (TB-200): the old
    // Gateway's two banners. One more since the Dungeon's door's portcullis is two bays drawn up
    // into the arch (TB-57, 2026-12-31), where one stood edge on.
    // Five more since TB-262 (2026-12-31): S14's post and two arms, S6's and S7's Dungeon arms.
    // One more since its follow-up (2027-01-01): S4's Dungeon arm. One more since TB-297
    // (2027-01-02): S7's Cloister arm. One more since TB-351 (2027-01-02): the court's fire's
    // logs.
    props: 221,
};

/// The reach of the valley's south-west tip about the City's north-east corner tower (W8
/// 15.7: "of the tip's walkable cells within 400 m of it").
const TIP_M: f64 = 400.0;

/// How far past a zone's line, outside every zone, a body may stand under the edge's faces in
/// a build of the country (W8 15.1: the farthest 44 m past the mountain line, a dead pocket).
const EDGE_M: f64 = 48.0;

/// What the build `lake` counts (docs/WORLD.md 17): the first build's, the Narrows open, and
/// Lake Country's table, places and water.
pub const LAKE: Counts = Counts {
    // The first build's 3,879, Lake Country's 24 (the Ferry House's 12 with its walls and
    // roof one solid, the East Tunnel's 7, the Beacon road's bridge 5); the Narrows' shut
    // block gives way to its two open leaves, which the dressing's leaves replace; the City's
    // three other gates' 12 shut boxes give way to their pieces.
    solids: 11_223,
    // The first build's 37,932 less the Narrows' shut gate kept as its leaves' collider, and
    // the boxes of the four open leaves' models; and the first build's TB-242 clips (and the
    // forest's, TB-207, and its clumps', TB-208, as the first build's).
    unseen: 62426,
    // The first build's, and Lake Country's woods by rule: 8,365 more broadleaves.
    instances: &[
        13433, 9017, 7366, 4700, 2798, 5031, 999, 229, 1149, 1895, 54, 0, 2064, 1490, 3333, 1489,
        745, 262, 133, 9, 1, 5, 3, 28, 1, 1, 29, 6, 4, 10, 2, 1, 2, 2, 9, 3, 5, 8, 69, 40, 774, 10,
        11, 9, 26, 2, 8, 972, 4, 4, 8, 22, 15, 9, 22, 1, 152, 1422, 1, 2, 3, 264, 264, 44, 90, 133,
        3, 1, 2, 1, 2, 1, 4, 2, 2046, 248, 4, 4, 2, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ],
    zones: 4,
    // The North Gate, the valley's seven, the East, South and West Gates.
    pieces: 11,
    // The first build's 137; the six zones' tarn, the stream's and Forest Brook's reaches and
    // the six pans (W8 1.5: the whole country's water, whichever zones a build opens).
    waters: 283,
    // Lake Country's four and the three gates'.
    areas: 59,
    signs: 109,
    // The first build's 20, the valley's goal beyond the Narrows (now in a zone of the land)
    // Lake Country's two and the three gates'.
    // 29 since the ringed stone's place (TB-309).
    goals: 29,
    spawns: 260,
    // The first build's and the six zones' (the Dungeon's two bays since TB-57).
    props: 237,
    ..FIRST
};

/// What the build `country` counts (docs/WORLD.md 17).
pub const COUNTRY: Counts = Counts {
    // The first build's 3,879 less the test edge's 201 rows that stood beside the West Pass's
    // (the beck's, the moor road gate's, the north-east corner's: W8 1.3), and the six zones'
    // 295 (their table's 293 rows, a house's walls and roof one solid, the Broken Bridge's and
    // the Sea Bridge's long parapets cut in lengths of 128 m), less the 12 shut boxes of the
    // three gates that stand as their pieces; since 2026-12-27 the six zones' 228, the three
    // ways out over the void broken at their second span, and the Dead Oak's and the Beacon's
    // two more boxes, and the City's row houses in the place of its drawn parts (docs/WORLD.md
    // 17).
    solids: 11_228,
    // With the first build's TB-242 clips and its forest (TB-207, TB-208).
    unseen: 117897,
    // The first build's, and the six zones' woods by rule: 63,826 more broadleaves (one fewer
    // since the landmarks' footprints grew on 2026-12-27: a tree keeps 8 m off one).
    instances: &[
        13433, 64478, 7366, 4700, 2798, 5031, 999, 229, 1149, 1895, 54, 0, 2064, 1490, 3333, 1489,
        745, 262, 133, 9, 1, 5, 3, 28, 1, 1, 29, 6, 4, 10, 2, 1, 2, 2, 9, 3, 5, 8, 69, 40, 774, 10,
        11, 9, 26, 2, 8, 972, 4, 4, 8, 22, 15, 9, 22, 1, 152, 1422, 1, 2, 3, 264, 264, 44, 90, 133,
        3, 1, 2, 1, 2, 1, 4, 2, 2046, 248, 4, 4, 2, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ],
    zones: 9,
    pieces: 11,
    waters: 283,
    // The Broken Bridge's, the Sea Bridge's and the Old Causeway's areas and the last two's
    // goals stand at their decks' feet inside their zones (docs/WORLD.md 17, 2026-12-27).
    areas: 73,
    signs: 139,
    // 37 since the ringed stone's place (TB-309).
    goals: 37,
    spawns: 280,
    // The Dungeon's two bays since TB-57.
    props: 277,
    ..FIRST
};

/// The steepest grade each road may have where it is built (W5 2.4: 8.9% designed on the North
/// Road, 7.8% to the West Pass, 10.6% to High Moor), within 30 m of the fork the junction's
/// 9.3% (where each node takes its nearest road's template), and a margin for the whole-unit
/// samples.
const GRADES: [(&str, f64); 3] = [
    ("road.north", 0.089),
    ("road.qhE", 0.078),
    ("road.qhW", 0.106),
];
const FORK_GRADE: f64 = 0.093;
const FORK_M: f64 = 30.0;
const GRADE_MARGIN: f64 = 0.003;
/// How far outside its zone's line a reached triangle may lie and be the line's own: the
/// plan's water gates stand 3.6 and 8.2 m off the wall's line (the river's control points),
/// and the strip of river between the line and a grille is the City's side of it.
const BY_THE_LINE_M: f64 = 12.0;
/// The mark of a triangle the flood reached outside the pair: it is a way out, and the
/// flood does not go on from it (so the rest of the check still judges the pair).
const OUT_MARK: u8 = u8::MAX;

/// Where a reached triangle lies.
enum Where {
    Inside,
    Notch,
    ByTheLine,
    Bare,
    /// Outside every zone in a build of the country, where W8 15.1 lets a body stand: a deck,
    /// the wading strip, the last cells under the edge's faces.
    Beyond,
    Out([f64; 2]),
}

/// A floor's least upward normal (docs/WORLD.md 4, point 3).
const FLOOR: f32 = 0.7;
/// The bodies a step of the flood tries, each a hull with its feet over the ground: standing
/// at a step's height (18) and at a jump's and a step's (45.6 + 18), crouched at a step's
/// and just over the ground (a crouched body is 28 units tall: it walks under what stands
/// 28 units over a level floor). A step is open when any of them clears what stands there.
const BODIES: [(Hull, f32); 4] = [
    (Hull::Player, 18.0),
    (Hull::Player, 64.0),
    (Hull::Crouch, 18.0),
    (Hull::Crouch, 2.0),
];
/// How many rounds of bodies dropped off ledges the flood takes at most.
const DROP_ROUNDS: u8 = 12;

/// A land as read: its manifest, every tile with what its file holds, its pieces.
pub struct View {
    pub manifest: Manifest,
    pub tiles: Vec<(Tile, TileData, FileEntry)>,
    pub pieces: Vec<Piece>,
    pub places: Vec<Entity>,
    /// Tiles refused on reading, with why.
    pub refused: Vec<String>,
}

impl View {
    /// The land in a directory.
    pub fn open(dir: &Path) -> Result<View> {
        let land = gm_land::LandDir::open(dir)?;
        let mut tiles = Vec::new();
        let mut refused = Vec::new();
        for t in &land.manifest.tiles {
            match land.tile(t.at) {
                Ok(r) => tiles.push((r.tile, r.data, t.file)),
                Err(e) => refused.push(e.to_string()),
            }
        }
        let pieces = land
            .manifest
            .pieces
            .iter()
            .map(|p| land.piece(&p.name))
            .collect::<Result<Vec<_>, _>>()?;
        let places = land.manifest.entities()?;
        Ok(View {
            manifest: land.manifest,
            tiles,
            pieces,
            places,
            refused,
        })
    }

    /// A land's files as a writer makes them, read back from their bytes.
    #[cfg(test)]
    pub fn of_files(files: &[(String, Vec<u8>)]) -> Result<View> {
        let get = |path: &str| {
            files
                .iter()
                .find(|(p, _)| p == path)
                .map(|(_, b)| b.as_slice())
                .ok_or_else(|| anyhow!("no file {path}"))
        };
        let (manifest, _) = Manifest::from_bytes(get(gm_land::land::MANIFEST)?)?;
        let mut tiles = Vec::new();
        let mut refused = Vec::new();
        for t in &manifest.tiles {
            let bytes = get(&gm_land::land::tile_file(t.at))?;
            match file::read(bytes) {
                Ok(r) => tiles.push((r.tile, r.data, FileEntry::of(bytes))),
                Err(e) => refused.push(format!(
                    "The land's tile at column {}, row {} is refused. {e}",
                    t.at[0], t.at[1]
                )),
            }
        }
        let mut pieces = Vec::new();
        for p in &manifest.pieces {
            let [bsp, lit] = gm_land::land::piece_files(&p.name);
            let mut map = gm_bsp::Bsp::parse(get(&bsp)?)?;
            if p.lit.is_some() {
                map.attach_lit(get(&lit)?)?;
            }
            pieces.push(Piece::new(&p.name, map, p.offset, p.mins, p.maxs)?);
        }
        let places = manifest.entities()?;
        Ok(View {
            manifest,
            tiles,
            pieces,
            places,
            refused,
        })
    }
}

/// What a check found: lines to print and faults.
#[derive(Default)]
pub struct Report {
    pub lines: Vec<String>,
    pub faults: Vec<String>,
}

impl Report {
    fn say(&mut self, s: String) {
        self.lines.push(s);
    }

    fn fault(&mut self, s: String) {
        self.lines.push(format!("FAULT: {s}"));
        self.faults.push(s);
    }
}

/// The pair's tiles: those a node of every 16 m of which lies in Quarry Hills or the City.
fn pair_tiles(view: &View) -> Vec<[i32; 2]> {
    let zones = &view.manifest.zones;
    view.tiles
        .iter()
        .filter(|(t, _, _)| {
            let [cx, cy] = t.corner();
            let step = (t.spacing() * 4) as i64;
            (0..=t.side() as i64).step_by(step as usize).any(|b| {
                (0..=t.side() as i64)
                    .step_by(step as usize)
                    .any(|a| zone_at(zones, (cx + a) as f32, (cy + b) as f32).is_some())
            })
        })
        .map(|(t, _, _)| t.at())
        .collect()
}

/// Every check of the land against its inputs.
pub fn check(view: &View, inp: &Inputs, want: &Counts) -> Report {
    check_parts(view, inp, want, true)
}

/// Every check of a land whose zones meet at open gateways: each a box (units: west, east,
/// south, north) where a body crosses from one zone into another by design, as it does
/// through the North Gate's piece (the first build's West Pass, docs/WORLD.md 16).
pub fn check_gated(view: &View, inp: &Inputs, want: &Counts, gates: &[[f64; 4]]) -> Report {
    check_all(view, inp, want, gates, true, None)
}

/// Every check of a build of the country (docs/WORLD.md 17): as `check_gated`, deep water
/// closed and the zones the build does not hold counted apart.
pub fn check_country(
    view: &View,
    inp: &Inputs,
    want: &Counts,
    gates: &[[f64; 4]],
    country: &Country,
) -> Report {
    check_all(view, inp, want, gates, true, Some(country))
}

/// The land as one world, as a zone reads it.
pub fn world(view: &View) -> Result<LandWorld, gm_land::WorldError> {
    LandWorld::from_parts(Parts {
        tiles: view
            .tiles
            .iter()
            .map(|(t, d, _)| (t.clone(), d.clone()))
            .collect(),
        pieces: view.pieces.clone(),
        zones: view.manifest.zones.clone(),
        waters: view.manifest.waters.clone(),
        places: view.places.clone(),
    })
}

/// Every check, the barriers' shots only when asked (the tests of the other checks leave
/// them out: they are most of the check's time in a test's build).
pub fn check_parts(view: &View, inp: &Inputs, want: &Counts, shots: bool) -> Report {
    check_all(view, inp, want, &[], shots, None)
}

fn check_all(
    view: &View,
    inp: &Inputs,
    want: &Counts,
    gates: &[[f64; 4]],
    shots: bool,
    country: Option<&Country>,
) -> Report {
    let mut r = Report::default();
    tiles(view, &mut r);
    let ground = match Ground::new(view.tiles.iter().map(|(t, _, _)| t.clone()).collect()) {
        Ok(g) => {
            r.say(format!(
                "seams: the {} tiles meet along every edge",
                view.tiles.len()
            ));
            Some(g)
        }
        Err(e) => {
            r.fault(format!("seams: {e}"));
            None
        }
    };
    counts(view, want, &mut r);
    if ground.is_none() {
        r.say("not checked: the way out, the places, the roads (the land does not meet)".into());
        return r;
    }
    let world = match world(view) {
        Ok(w) => w,
        Err(e) => {
            r.fault(format!("world: {e}"));
            return r;
        }
    };
    holes(view, &mut r);
    gate_rows(&view.places, &mut r);
    gate_bars(&world, &mut r);
    gate_piers(&world, &mut r);
    match reach_with(
        view,
        &world,
        inp,
        [-75.0f32 * 32.0, 2550.0 * 32.0],
        country,
        &mut r,
    ) {
        Ok(flood) => {
            places(&view.places, &world, &flood, &mut r);
            waters(&world, &flood, &mut r);
            if shots {
                // In a build of the country only the City's wall and the valley's edge close
                // a zone with solids: the world's edge is the gorge's and the cliffs' falls into
                // deep water and the mountains' slope (W8 11), which the flood judges, and the
                // outer zones meet over open borders (W8 10).
                let closed: Vec<&Zone> = view
                    .manifest
                    .zones
                    .iter()
                    .filter(|z| z.key == "city" || z.key == "monastery_valley")
                    .collect();
                let keep = |f: &probe::Face| {
                    country.is_none() || {
                        let (x, y) = (
                            ((f.a[0] + f.b[0]) / 2.0) as f32,
                            ((f.a[1] + f.b[1]) / 2.0) as f32,
                        );
                        closed.iter().any(|z| z.distance(x, y) <= 400.0)
                    }
                };
                barriers_gated(view, &world, &flood, keep, gates, &mut r);
            }
        }
        Err(e) => r.fault(format!("the way out: {e:#}")),
    }
    if let Err(e) = grades(&world, inp, &mut r) {
        r.fault(format!("roads: {e:#}"));
    }
    r
}

/// Every gate's bar is clear of the land (docs/WORLD.md 16, "A gate that opens by the
/// journey"): the bar is the collider for whom the gate is shut, and a solid that stands in
/// it shuts the road to everybody (review RV13: a gate's leaves made solids of the land).
/// Asked along the bar's long middle every 16 units, a standing body's knee and chest high
/// over the ground there.
pub fn gate_bars(world: &LandWorld, r: &mut Report) {
    let gates = world.gates();
    for fault in strange_insides(gates, world.zones()) {
        r.fault(fault);
    }
    for g in gates {
        let (lo, hi) = (g.bar.mins, g.bar.maxs);
        let along = if hi.x - lo.x >= hi.y - lo.y { 0 } else { 1 };
        let mid = (lo + hi) * 0.5;
        let steps = ((hi[along] - lo[along]) / 16.0).floor() as usize;
        let shut = (1..steps).find_map(|k| {
            let mut p = mid;
            p[along] = lo[along] + 16.0 * k as f32;
            let ground = world.ground_at(p.x, p.y)?.height;
            [24.0, 56.0].into_iter().find_map(|up| {
                let at = Vec3::new(p.x, p.y, ground + up);
                (world.point_contents(Hull::Point, at) == Contents::Solid).then_some(at)
            })
        });
        match shut {
            Some(at) => r.fault(format!(
                "gates: a solid of the land stands in the bar of the gate {} at ({:.0}, {:.0}, {:.0})",
                g.key, at.x, at.y, at.z
            )),
            None => r.say(format!("gates: the bar of the gate {} is clear of the land", g.key)),
        }
    }
}

/// How far beyond each end of a gate's bar its piers are looked for (units): a body's width,
/// the narrowest way round.
const PIER_GAP: f32 = 32.0;

/// Every gate's bar as high as its piers (TB-125, review RV16 finding 6; docs/WORLD.md 16:
/// "the bar of each gate must cover the opening up to the piers' tops"): the bar is the only
/// thing over the opening, and the piers beside it stand by the closing barriers' rule, so
/// a bar under a pier's top is cleared by a jump or the Leap between them while the flood
/// and the net call the gate shut. Its piers are the solids of the land whose footprint
/// meets the strip `PIER_GAP` beyond either end of the bar, as wide as the bar. A bar that
/// meets no solid at an end is said: the ground closes it there or the flood finds the way
/// round (a land with no gate's row says nothing here).
pub fn gate_piers(world: &LandWorld, r: &mut Report) {
    for g in world.gates() {
        let (lo, hi) = (g.bar.mins, g.bar.maxs);
        let along = if hi.x - lo.x >= hi.y - lo.y { 0 } else { 1 };
        let across = 1 - along;
        let mut tops: Vec<(f32, [f32; 2])> = Vec::new();
        for (end, out) in [(lo[along], -1.0f32), (hi[along], 1.0)] {
            // The solids beside the bar at this end that reach out past it (not one that
            // stands in the bar), each with how far its near side stands off the end (0 or
            // less: the end lies in it), its top and its middle in metres.
            let beside: Vec<(f32, f32, [f32; 2])> = world
                .solids()
                .iter()
                .filter_map(|s| {
                    let (x0, x1, y0, y1) = solid_bounds(s);
                    let (s0, s1, c0, c1) = if along == 0 {
                        (x0, x1, y0, y1)
                    } else {
                        (y0, y1, x0, x1)
                    };
                    let (near, far) = if out > 0.0 { (s0, s1) } else { (-s1, -s0) };
                    let off = near - out * end;
                    let past = far > out * end;
                    (past && off < PIER_GAP && c1 > lo[across] && c0 < hi[across]).then(|| {
                        let top = s.at[2] as f32 + s.top as f32 / 4.0;
                        (off, top, [(x0 + x1) / 64.0, (y0 + y1) / 64.0])
                    })
                })
                .collect();
            // Its pier: the solids the end lies in, else the nearest beyond it.
            let nearest = beside.iter().map(|b| b.0.max(0.0)).fold(f32::MAX, f32::min);
            let pier = beside
                .iter()
                .filter(|b| b.0.max(0.0) <= nearest)
                .map(|b| (b.1, b.2));
            match pier.max_by(|a, b| a.0.total_cmp(&b.0)) {
                Some(t) => tops.push(t),
                None => {
                    let mut p = (lo + hi) * 0.5;
                    p[along] = end;
                    r.say(format!(
                        "gates: the bar of the gate {} meets no solid within {PIER_GAP} u of its \
                         end at ({:.0}, {:.0} m)",
                        g.key,
                        p.x / 32.0,
                        p.y / 32.0
                    ));
                }
            }
        }
        let piers = tops
            .iter()
            .map(|(t, at)| format!("{t:.0} u at ({:.1}, {:.1} m)", at[0], at[1]))
            .collect::<Vec<_>>()
            .join(" and ");
        match tops.iter().map(|t| t.0).max_by(f32::total_cmp) {
            Some(top) if hi.z < top => r.fault(format!(
                "gates: the bar of the gate {} tops at {:.0} u, under its pier's top at {top:.0} \
                 u (its piers: {piers}): a jump or the Leap between the piers clears the bar",
                g.key, hi.z
            )),
            Some(_) => r.say(format!(
                "gates: the bar of the gate {} tops at {:.0} u, at or over its piers' tops \
                 ({piers})",
                g.key, hi.z
            )),
            None => {}
        }
    }
}

/// A solid's footprint bounds (units): west, east, south, north.
fn solid_bounds(s: &Solid) -> (f32, f32, f32, f32) {
    let (x, y) = (s.at[0] as f32, s.at[1] as f32);
    s.corners.iter().fold(
        (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
        |(x0, x1, y0, y1), c| {
            let (cx, cy) = (x + c[0] as f32 / 4.0, y + c[1] as f32 / 4.0);
            (x0.min(cx), x1.max(cx), y0.min(cy), y1.max(cy))
        },
    )
}

/// A gate whose `inside` is written and names no zone of the land keeps nobody in, and
/// nothing said so (review RV16, 3). One with no `inside` takes the zone its bar's middle
/// stands in (docs/WORLD.md 16); where that is no zone it has none, and is a bar alone.
fn strange_insides(gates: &[gm_land::gate::Gate], zones: &[Zone]) -> Vec<String> {
    gates
        .iter()
        .filter(|g| !g.inside.is_empty() && !zones.iter().any(|z| z.key == g.inside))
        .map(|g| {
            format!(
                "gates: the gate {} names the inside {:?}, which is no zone of the land",
                g.key, g.inside
            )
        })
        .collect()
}

/// Every `gm_gate` row of the land's places is a gate (review RV16, 3): the zone leaves a row
/// without a key, an origin or a size of some depth on every axis out without a word
/// (`gm_land::gate::gates_in`), and takes the first `MAX_GATES`; a row written wrong would
/// shut nobody in and no check would say so.
pub fn gate_rows(places: &[Entity], r: &mut Report) {
    let rows: Vec<&Entity> = places
        .iter()
        .filter(|e| e.classname() == "gm_gate")
        .collect();
    for (k, e) in rows.iter().enumerate() {
        let key = e.get("key").unwrap_or("");
        let why = if key.is_empty() {
            "it has no key"
        } else if e.origin().is_none() {
            "it has no origin"
        } else if !e.vec3("size").is_some_and(|s| s.min_element() > 0.0) {
            "its size has no depth on every axis"
        } else {
            continue;
        };
        r.fault(format!(
            "gates: the gm_gate row {} ({key:?}) is no gate: {why}",
            k + 1
        ));
    }
    if rows.len() > gm_land::gate::MAX_GATES {
        r.fault(format!(
            "gates: {} gm_gate rows, and a land takes the first {}",
            rows.len(),
            gm_land::gate::MAX_GATES
        ));
    }
}

/// Every hole of the ground under a piece: a hole is a piece's floor (docs/WORLD.md 2.2), and
/// where no piece's bounds cover it a body falls out of the world.
pub fn holes(view: &View, r: &mut Report) {
    let bounds: Vec<([f32; 3], [f32; 3])> = view.pieces.iter().map(Piece::bounds).collect();
    let (mut n, mut open) = (0usize, Vec::new());
    for (t, _, _) in &view.tiles {
        let [cx, cy] = t.corner();
        let s = i64::from(t.spacing());
        for j in 0..t.cells() {
            for i in 0..t.cells() {
                if !t.is_hole(i, j) {
                    continue;
                }
                n += 1;
                let (x, y) = (cx + i64::from(i) * s, cy + i64::from(j) * s);
                let covered = bounds.iter().any(|(lo, hi)| {
                    f64::from(lo[0]) <= x as f64
                        && (x + s) as f64 <= f64::from(hi[0])
                        && f64::from(lo[1]) <= y as f64
                        && (y + s) as f64 <= f64::from(hi[1])
                });
                if !covered {
                    open.push([x as f64 / 32.0, y as f64 / 32.0]);
                }
            }
        }
    }
    r.say(format!(
        "holes: {n} cells of the ground are holes, {} of them under no piece",
        open.len()
    ));
    if let Some(p) = open.first() {
        r.fault(format!(
            "holes: {} cells are holes that no piece's bounds cover (a body falls out of the \
             world there), first at ({:.0}, {:.0} m)",
            open.len(),
            p[0],
            p[1]
        ));
    }
}

/// Every tile read, of the smallest step that holds it; their bytes.
fn tiles(view: &View, r: &mut Report) {
    for e in &view.refused {
        r.fault(e.clone());
    }
    let (mut half, mut wrong) = (0, Vec::new());
    for (t, _, _) in &view.tiles {
        let q = t.to_quarters();
        let rise =
            i64::from(*q.iter().max().unwrap_or(&0)) - i64::from(*q.iter().min().unwrap_or(&0));
        let needs = if rise > i64::from(MAX_RISE) {
            Scale::Half
        } else {
            Scale::Quarter
        };
        if t.scale() == Scale::Half {
            half += 1;
        }
        if t.scale() != needs {
            wrong.push(t.at());
        }
    }
    r.say(format!(
        "tiles: {} read, {} of half units, every rise within its step",
        view.tiles.len(),
        half
    ));
    for at in wrong {
        r.fault(format!(
            "the tile at column {}, row {} is not of the step that holds it",
            at[0], at[1]
        ));
    }
    let pair = pair_tiles(view);
    let (mut packed, mut raw) = ([0u64; 2], [0u64; 2]);
    for (t, d, f) in &view.tiles {
        let k = usize::from(!pair.contains(&t.at()));
        packed[k] += u64::from(f.bytes);
        raw[k] += raw_bytes(t, d);
    }
    r.say(format!(
        "bytes: the pair's {} tiles {} packed ({} raw), the bare land's {} tiles {} packed ({} raw)",
        pair.len(),
        packed[0],
        raw[0],
        view.tiles.len() - pair.len(),
        packed[1],
        raw[1]
    ));
}

/// A tile's sections' bytes before they are deflated.
pub fn raw_bytes(t: &Tile, d: &TileData) -> u64 {
    let bytes = file::write_with(t, d).unwrap_or_default();
    u64::from(u32::from_le_bytes([
        bytes[24], bytes[25], bytes[26], bytes[27],
    ])) + 28
}

/// The counts of W5 10.
fn counts(view: &View, want: &Counts, r: &mut Report) {
    let unseen = view
        .manifest
        .palette
        .iter()
        .position(|p| p.key == super::things::UNSEEN)
        .map(|k| k as u8);
    let mut solids: Vec<(gm_land::Solid, bool)> = Vec::new();
    let mut instances = vec![0usize; view.manifest.models.len().max(want.instances.len())];
    for (_, d, _) in &view.tiles {
        for (k, s) in d.solids.iter().enumerate() {
            let hidden = d.looks.get(k).is_some_and(|l| Some(l.walls) == unseen);
            solids.push((s.clone(), hidden));
        }
        for i in &d.instances {
            if let Some(n) = instances.get_mut(usize::from(i.model)) {
                *n += 1;
            }
        }
    }
    solids.sort();
    solids.dedup();
    let shown = solids.iter().filter(|s| !s.1).count();
    let hidden = solids.len() - shown;
    let class = |c: &str| view.places.iter().filter(|e| e.classname() == c).count();
    let names: Vec<String> = (0..instances.len())
        .map(|k| match view.manifest.models.get(k).map(String::as_str) {
            Some("bo_pine") => "pines".to_string(),
            Some("bo_tree") => "broadleaves".to_string(),
            Some(m) => format!("{m} instances"),
            None => format!("instances of model {k}"),
        })
        .collect();
    let mut got = vec![
        ("tiles", view.tiles.len(), want.tiles),
        ("solids drawn as themselves", shown, want.solids),
        ("colliders of models (unseen)", hidden, want.unseen),
    ];
    for (k, n) in instances.iter().enumerate() {
        got.push((
            names[k].as_str(),
            *n,
            want.instances.get(k).copied().unwrap_or(0),
        ));
    }
    got.extend([
        ("pieces", view.pieces.len(), want.pieces),
        ("zones", view.manifest.zones.len(), want.zones),
        ("bodies of water", view.manifest.waters.len(), want.waters),
        ("areas", class("gm_area"), want.areas),
        ("signs", class("gm_sign"), want.signs),
        ("goals", class("gm_goal"), want.goals),
        ("spawns", class("gm_spawn"), want.spawns),
        ("starts", class("info_player_start"), want.starts),
        ("stall grids", class("gm_stall_grid"), want.stalls),
        ("props", class("gm_prop"), want.props),
    ]);
    let line: Vec<String> = got.iter().map(|(k, n, _)| format!("{n} {k}")).collect();
    r.say(format!("counts: {}", line.join(", ")));
    for (k, n, w) in got {
        if n != w {
            r.fault(format!("counts: {n} {k}, where W5 10 has {w}"));
        }
    }
}

/// The triangles of the ground, numbered over the land's tiles: tile, cell, upper.
struct Mesh<'a> {
    tiles: BTreeMap<[i32; 2], &'a Tile>,
    cells: i64,
    spacing: f32,
}

impl Mesh<'_> {
    /// A cell of the land, by its global column and row, and its tile.
    fn tile_of(&self, ci: i64, cj: i64) -> Option<(&Tile, u32, u32)> {
        let at = [
            ci.div_euclid(self.cells) as i32,
            cj.div_euclid(self.cells) as i32,
        ];
        let t = self.tiles.get(&at)?;
        Some((
            t,
            ci.rem_euclid(self.cells) as u32,
            cj.rem_euclid(self.cells) as u32,
        ))
    }

    /// Whether a triangle is ground a body stands on: a floor, or a hole (a piece's floor).
    fn walkable(&self, ci: i64, cj: i64, upper: bool) -> bool {
        match self.tile_of(ci, cj) {
            Some((t, i, j)) => t.is_hole(i, j) || t.normal(i, j, upper).z >= FLOOR,
            None => false,
        }
    }

    /// A point of a cell (`u`, `v` fractions of it) and the ground there on the triangle.
    fn at(&self, ci: i64, cj: i64, u: f32, v: f32) -> Vec3 {
        let (t, i, j) = self.tile_of(ci, cj).expect("a cell of the land");
        let [h00, h10, h01, h11] = t.cell_corners(i, j);
        let z = if u >= v {
            h00 + (h10 - h00) * u + (h11 - h10) * v
        } else {
            h00 + (h11 - h01) * u + (h01 - h00) * v
        };
        let s = self.spacing;
        Vec3::new((ci as f32 + u) * s, (cj as f32 + v) * s, z)
    }
}

/// What the flood reached, by where it lies.
#[derive(Default)]
struct Tally {
    inside: usize,
    notch: usize,
    by_line: usize,
    /// In a zone of the country that this build does not hold yet (docs/WORLD.md 17: the
    /// build `lake` and the five zones round it): not gone on from, not a way out.
    bare: usize,
    beyond: usize,
    out: Vec<[f64; 2]>,
}

/// The flood of walkable triangles from the fork (W5's `edgecheck.mjs`), each step from a
/// triangle into its neighbour across their shared edge open unless every one of the
/// `BODIES`, at its height over the ground, is stopped going from the one's middle to the
/// edge's middle and on to the other's (traced only where a solid or a piece stands within
/// reach); and, round by round, the triangles a body walked off a ledge comes down on
/// (`probe::descend`), flooded on from. Each triangle keeps the round that reached it.
pub struct Flood<'a> {
    mesh: Mesh<'a>,
    c0: i64,
    r0: i64,
    c1: i64,
    r1: i64,
    seen: Vec<u8>,
    /// Buckets of 16 cells where something stands that may stop a body.
    stands: BTreeSet<(i64, i64)>,
    bucket: i64,
    /// Each triangle row's crossings of every zone's outline (W5's scanline rule).
    rows: Vec<Vec<Vec<f64>>>,
    zones: &'a [Zone],
    notch: [[f64; 2]; 2],
    /// Each triangle row's crossings of the zones of the country the build does not hold.
    bare_rows: Vec<Vec<Vec<f64>>>,
    /// Triangles under water deeper than the waist and under no deck (W8 2.4, the architect's
    /// answer 1 to W8: the water rule carries a body back from them; until it is built the
    /// check closes them): empty where nothing is closed (the pair, the first build).
    deep: Vec<bool>,
    /// Triangles under any water (its middle under the level), and under a solid's top over
    /// water (a deck): outside every zone a body may stand there (W8 15.1: the decks and the
    /// wading strip).
    wet: Vec<bool>,
    decked: Vec<bool>,
    /// Which crossings between zones a barrier's shot may not make (a build of the country):
    /// none in the pair and the first build, where every crossing away from a gate is one.
    pub crossings: Option<probe::Crossings>,
    tally: Tally,
    /// The triangle the flood began on.
    start: Tri,
}

/// A third, the fractions of a triangle's middle.
const THIRD: f32 = 1.0 / 3.0;

/// A triangle of the land's ground: its cell's global column and row, and whether it is the
/// cell's upper triangle (north-west of the diagonal).
pub type Tri = (i64, i64, bool);

impl<'a> Flood<'a> {
    fn new(view: &'a View, world: &LandWorld, inp: &Inputs) -> Result<Flood<'a>> {
        let side = i64::from(view.manifest.side);
        let spacing = i64::from(view.manifest.spacing);
        let cells = side / spacing;
        let mesh = Mesh {
            tiles: view.tiles.iter().map(|(t, _, _)| (t.at(), t)).collect(),
            cells,
            spacing: spacing as f32,
        };
        let bucket = 16 * spacing;
        let mut stands = BTreeSet::new();
        let mut mark = |lo: [f32; 2], hi: [f32; 2]| {
            let (x0, y0) = (
                (lo[0] as i64 - 48).div_euclid(bucket),
                (lo[1] as i64 - 48).div_euclid(bucket),
            );
            let (x1, y1) = (
                (hi[0] as i64 + 48).div_euclid(bucket),
                (hi[1] as i64 + 48).div_euclid(bucket),
            );
            for bx in x0..=x1 {
                for by in y0..=y1 {
                    stands.insert((bx, by));
                }
            }
        };
        for s in world.solids() {
            let (lo, hi) = s.bounds_quarters();
            mark(
                [lo[0] as f32 / 4.0, lo[1] as f32 / 4.0],
                [hi[0] as f32 / 4.0, hi[1] as f32 / 4.0],
            );
        }
        for p in world.pieces() {
            let (lo, hi) = p.bounds();
            mark([lo[0], lo[1]], [hi[0], hi[1]]);
        }
        let c0 = mesh.tiles.keys().map(|a| a[0]).min().unwrap_or(0) as i64 * cells;
        let r0 = mesh.tiles.keys().map(|a| a[1]).min().unwrap_or(0) as i64 * cells;
        let c1 = (mesh.tiles.keys().map(|a| a[0]).max().unwrap_or(0) as i64 + 1) * cells;
        let r1 = (mesh.tiles.keys().map(|a| a[1]).max().unwrap_or(0) as i64 + 1) * cells;
        let zones = &view.manifest.zones;
        let notch_x = inp.f64s(&["north_tunnel", "notch", "x_m"])?;
        let notch_y = inp.f64s(&["north_tunnel", "notch", "y_m"])?;
        let outlines: Vec<Vec<P>> = zones
            .iter()
            .map(|z| {
                z.outline
                    .iter()
                    .map(|p| [f64::from(p[0]), f64::from(p[1])])
                    .collect()
            })
            .collect();
        let rows: Vec<Vec<Vec<f64>>> = (r0..r1)
            .flat_map(|cj| [false, true].map(move |up| (cj, up)))
            .map(|(cj, up)| {
                let v = if up { 2.0 * THIRD } else { THIRD };
                let y = f64::from((cj as f32 + v) * mesh.spacing);
                outlines
                    .iter()
                    .map(|o| super::geom::crossings(o, y))
                    .collect()
            })
            .collect();
        Ok(Flood {
            seen: vec![0; ((c1 - c0) * (r1 - r0) * 2) as usize],
            mesh,
            c0,
            r0,
            c1,
            r1,
            stands,
            bucket,
            rows,
            zones,
            notch: [[notch_x[0], notch_x[1]], [notch_y[0], notch_y[1]]],
            bare_rows: Vec::new(),
            deep: Vec::new(),
            wet: Vec::new(),
            decked: Vec::new(),
            crossings: None,
            tally: Tally::default(),
            start: (0, 0, false),
        })
    }

    /// Whether a cell is one of the land's (within its tiles' bounds, its tile held: a tile
    /// the land leaves out is no ground).
    pub fn on_land(&self, ci: i64, cj: i64) -> bool {
        ci >= self.c0
            && cj >= self.r0
            && ci < self.c1
            && cj < self.r1
            && self.mesh.tile_of(ci, cj).is_some()
    }

    fn id(&self, ci: i64, cj: i64, up: bool) -> usize {
        (((cj - self.r0) * (self.c1 - self.c0) + (ci - self.c0)) * 2 + i64::from(up)) as usize
    }

    /// Whether the flood reached a triangle.
    pub fn seen(&self, ci: i64, cj: i64, up: bool) -> bool {
        self.on_land(ci, cj) && self.seen[self.id(ci, cj, up)] != 0
    }

    pub fn walkable(&self, ci: i64, cj: i64, up: bool) -> bool {
        self.mesh.walkable(ci, cj, up)
            && (self.deep.is_empty() || !self.on_land(ci, cj) || !self.deep[self.id(ci, cj, up)])
    }

    /// Whether a triangle's ground is a floor (or a piece's hole), deep water or not.
    pub fn walkable_ground(&self, ci: i64, cj: i64, up: bool) -> bool {
        self.mesh.walkable(ci, cj, up)
    }

    /// Close the triangles under deep water (`deep`): those whose middle lies more than
    /// `waist` units under the level of the highest water whose outline holds it, and under no
    /// solid whose top stands within `waist` of that level or over it (a deck, a jetty).
    pub fn close_deep(&mut self, world: &LandWorld, waist: f32) {
        let n = self.seen.len();
        let mut lvl = vec![f32::NEG_INFINITY; n];
        let s = self.mesh.spacing;
        let mid = |ci: i64, cj: i64, up: bool| {
            let (u, v) = if up {
                (THIRD, 2.0 * THIRD)
            } else {
                (2.0 * THIRD, THIRD)
            };
            ((ci as f32 + u) * s, (cj as f32 + v) * s)
        };
        let cells = |x0: f32, x1: f32, y0: f32, y1: f32| {
            (
                ((x0 / s).floor() as i64).max(self.c0),
                ((x1 / s).floor() as i64).min(self.c1 - 1),
                ((y0 / s).floor() as i64).max(self.r0),
                ((y1 / s).floor() as i64).min(self.r1 - 1),
            )
        };
        for w in world.waters() {
            let xs = w.outline.iter().map(|p| p[0] as f32);
            let ys = w.outline.iter().map(|p| p[1] as f32);
            let (x0, x1) = xs.fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            let (y0, y1) = ys.fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            let (i0, i1, j0, j1) = cells(x0, x1, y0, y1);
            let level = w.level_units();
            for cj in j0..=j1 {
                for ci in i0..=i1 {
                    if !self.on_land(ci, cj) {
                        continue;
                    }
                    for up in [false, true] {
                        let k = self.id(ci, cj, up);
                        if level <= lvl[k] {
                            continue;
                        }
                        let (x, y) = mid(ci, cj, up);
                        if w.holds(x, y) {
                            lvl[k] = level;
                        }
                    }
                }
            }
        }
        let mut deep = vec![false; n];
        let mut wet = vec![false; n];
        let mut decked = vec![false; n];
        for cj in self.r0..self.r1 {
            for ci in self.c0..self.c1 {
                if !self.on_land(ci, cj) {
                    continue;
                }
                for up in [false, true] {
                    let k = self.id(ci, cj, up);
                    let z = self.middle(ci, cj, up).z;
                    if lvl[k] > f32::NEG_INFINITY && lvl[k] > z {
                        wet[k] = true;
                    }
                    if lvl[k] > f32::NEG_INFINITY && lvl[k] - z > waist {
                        deep[k] = true;
                    }
                }
            }
        }
        for sd in world.solids() {
            let (lo, hi) = sd.bounds_quarters();
            let top = hi[2] as f32 / 4.0;
            let (i0, i1, j0, j1) = cells(
                lo[0] as f32 / 4.0,
                hi[0] as f32 / 4.0,
                lo[1] as f32 / 4.0,
                hi[1] as f32 / 4.0,
            );
            let poly: Vec<[f32; 2]> = sd
                .corners
                .iter()
                .map(|c| {
                    [
                        sd.at[0] as f32 + c[0] as f32 / 4.0,
                        sd.at[1] as f32 + c[1] as f32 / 4.0,
                    ]
                })
                .collect();
            for cj in j0..=j1 {
                for ci in i0..=i1 {
                    if !self.on_land(ci, cj) {
                        continue;
                    }
                    for up in [false, true] {
                        let k = self.id(ci, cj, up);
                        if !wet[k] || top < lvl[k] - waist {
                            continue;
                        }
                        let (x, y) = mid(ci, cj, up);
                        if in_footprint(&poly, x, y) {
                            deep[k] = false;
                            decked[k] = true;
                        }
                    }
                }
            }
        }
        self.deep = deep;
        self.wet = wet;
        self.decked = decked;
    }

    /// Whether the triangle under a point is closed under deep water.
    pub fn is_deep(&self, x: f32, y: f32) -> bool {
        let (ci, cj, up) = self.triangle(x, y);
        !self.deep.is_empty() && self.on_land(ci, cj) && self.deep[self.id(ci, cj, up)]
    }

    /// The zones of the country the build does not hold (outlines in units): a triangle the
    /// flood reaches in one is counted and not gone on from.
    pub fn set_bare(&mut self, outlines: &[Vec<P>]) {
        let s = self.mesh.spacing;
        self.bare_rows = (self.r0..self.r1)
            .flat_map(|cj| [false, true].map(move |up| (cj, up)))
            .map(|(cj, up)| {
                let v = if up { 2.0 * THIRD } else { THIRD };
                let y = f64::from((cj as f32 + v) * s);
                outlines
                    .iter()
                    .map(|o| super::geom::crossings(o, y))
                    .collect()
            })
            .collect();
    }

    /// A triangle's middle on the ground.
    pub fn middle(&self, ci: i64, cj: i64, up: bool) -> Vec3 {
        if up {
            self.mesh.at(ci, cj, THIRD, 2.0 * THIRD)
        } else {
            self.mesh.at(ci, cj, 2.0 * THIRD, THIRD)
        }
    }

    /// The triangle a point stands over.
    pub fn triangle(&self, x: f32, y: f32) -> (i64, i64, bool) {
        let s = self.mesh.spacing;
        let (ci, cj) = ((x / s).floor() as i64, (y / s).floor() as i64);
        (ci, cj, y / s - cj as f32 > x / s - ci as f32)
    }

    /// Whether the flood reached the triangle under a point within the pair (or by its
    /// line), not as a way out.
    pub fn reached(&self, x: f32, y: f32) -> bool {
        let (ci, cj, up) = self.triangle(x, y);
        self.on_land(ci, cj) && !matches!(self.seen[self.id(ci, cj, up)], 0 | OUT_MARK)
    }

    /// Whether either triangle of the land's cell under `(x, y)` is reached within the pair
    /// (or by its line), not as a way out: what `land nav` asks of a random place.
    pub fn at(&self, x: f32, y: f32) -> bool {
        let s = self.mesh.spacing;
        let (ci, cj) = ((x / s).floor() as i64, (y / s).floor() as i64);
        self.on_land(ci, cj)
            && [false, true]
                .iter()
                .any(|&up| !matches!(self.seen[self.id(ci, cj, up)], 0 | OUT_MARK))
    }

    /// The three triangles across a triangle's edges, with the edge's middle (fractions of
    /// the triangle's own cell).
    fn across(ci: i64, cj: i64, up: bool) -> [(f32, f32, i64, i64, bool); 3] {
        if up {
            [
                (0.5, 0.5, ci, cj, false),
                (0.5, 1.0, ci, cj + 1, false),
                (0.0, 0.5, ci - 1, cj, false),
            ]
        } else {
            [
                (0.5, 0.5, ci, cj, true),
                (0.5, 0.0, ci, cj - 1, true),
                (1.0, 0.5, ci + 1, cj, true),
            ]
        }
    }

    pub fn neighbours(&self, ci: i64, cj: i64, up: bool) -> [(i64, i64, bool); 3] {
        Self::across(ci, cj, up).map(|(_, _, i, j, u)| (i, j, u))
    }

    /// The triangles a round reached.
    pub fn of_round(&self, round: u8) -> Vec<(i64, i64, bool)> {
        let w = self.c1 - self.c0;
        self.seen
            .iter()
            .enumerate()
            .filter(|(_, r)| **r == round)
            .map(|(k, _)| {
                let k = k as i64;
                (self.c0 + (k / 2) % w, self.r0 + (k / 2) / w, k % 2 == 1)
            })
            .collect()
    }

    /// The highest ground of a triangle the flood reached within `reach` units of the
    /// segment from `a` to `b`, on the side its normal `n` points to (and along it).
    pub fn highest_near(&self, a: P, b: P, n: P, reach: f64) -> Option<f32> {
        let s = f64::from(self.mesh.spacing);
        let (x0, x1) = (a[0].min(b[0]) - reach, a[0].max(b[0]) + reach);
        let (y0, y1) = (a[1].min(b[1]) - reach, a[1].max(b[1]) + reach);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
        let mut best: Option<f32> = None;
        for cj in (y0 / s).floor() as i64..=(y1 / s).floor() as i64 {
            for ci in (x0 / s).floor() as i64..=(x1 / s).floor() as i64 {
                for up in [false, true] {
                    if !self.seen(ci, cj, up) {
                        continue;
                    }
                    let m = self.middle(ci, cj, up);
                    let q = [f64::from(m.x) - a[0], f64::from(m.y) - a[1]];
                    if q[0] * n[0] + q[1] * n[1] < -16.0 {
                        continue;
                    }
                    let t = ((q[0] * d[0] + q[1] * d[1]) / l2).clamp(0.0, 1.0);
                    let e = [q[0] - d[0] * t, q[1] - d[1] * t];
                    if e[0].hypot(e[1]) > reach {
                        continue;
                    }
                    let Some((tile, i, j)) = self.mesh.tile_of(ci, cj) else {
                        continue;
                    };
                    if tile.is_hole(i, j) {
                        continue;
                    }
                    let [h00, h10, h01, h11] = tile.cell_corners(i, j);
                    let top = h00.max(h11).max(if up { h01 } else { h10 });
                    best = Some(best.map_or(top, |b| b.max(top)));
                }
            }
        }
        best
    }

    /// Where a triangle is, by its middle: in a zone, in the tunnel's notch (or by it: the
    /// faces' walkable toes, W5 2.3), within a few metres of a zone's line (a cell the line
    /// crosses can hold a triangle reached on either side of a thin barrier on the line, the
    /// water gates' grilles), or out. Which zone holds a point is found row by row from each
    /// outline's crossings (W5's scanline rule; a point within 1/256 of a line may fall the
    /// other way than `regions::inside` puts it, which a triangle's middle never is here).
    fn place(&self, ci: i64, cj: i64, up: bool) -> Where {
        let (u, v) = if up {
            (THIRD, 2.0 * THIRD)
        } else {
            (2.0 * THIRD, THIRD)
        };
        let s = self.mesh.spacing;
        let (x, y) = ((ci as f32 + u) * s, (cj as f32 + v) * s);
        let row = &self.rows[((cj - self.r0) * 2 + i64::from(up)) as usize];
        if row
            .iter()
            .any(|xs| xs.partition_point(|&c| c < f64::from(x)) % 2 == 1)
        {
            return Where::Inside;
        }
        if let Some(bare) = self
            .bare_rows
            .get(((cj - self.r0) * 2 + i64::from(up)) as usize)
            && bare
                .iter()
                .any(|xs| xs.partition_point(|&c| c < f64::from(x)) % 2 == 1)
        {
            return Where::Bare;
        }
        let (mx, my) = (f64::from(x) / 32.0, f64::from(y) / 32.0);
        let [nx, ny] = self.notch;
        if mx >= nx[0] - 8.0 && mx <= nx[1] + 8.0 && my >= ny[0] - 8.0 && my <= ny[1] + 8.0 {
            Where::Notch
        } else if self
            .zones
            .iter()
            .any(|z| z.distance(x, y) <= BY_THE_LINE_M * 32.0)
        {
            Where::ByTheLine
        } else if !self.wet.is_empty() && {
            let k = self.id(ci, cj, up);
            self.wet[k]
                || self.decked[k]
                || self.zones.iter().any(|z| z.distance(x, y) <= EDGE_M * 32.0)
        } {
            Where::Beyond
        } else {
            Where::Out([mx, my])
        }
    }

    /// Whether something that may stop a body stands in a bucket the way from `p` to `q`
    /// touches.
    fn near(&self, p: Vec3, q: Vec3) -> bool {
        let bucket = self.bucket;
        let (x0, x1) = (p.x.min(q.x) as i64, p.x.max(q.x) as i64);
        let (y0, y1) = (p.y.min(q.y) as i64, p.y.max(q.y) as i64);
        (x0.div_euclid(bucket)..=x1.div_euclid(bucket)).any(|bx| {
            (y0.div_euclid(bucket)..=y1.div_euclid(bucket))
                .any(|by| self.stands.contains(&(bx, by)))
        })
    }

    /// Whether a step from a triangle across one of its edges (`across`'s) into the
    /// neighbour there is open: nothing stands near, or one of `bodies`, at its height over
    /// the ground, goes from the one's middle to the edge's middle and on to the other's.
    fn open(
        &self,
        world: &LandWorld,
        bodies: &[(Hull, f32)],
        (ci, cj, up): Tri,
        (u, v, ni, nj, nup): (f32, f32, i64, i64, bool),
    ) -> bool {
        let clear = |from: Vec3, to: Vec3| {
            bodies.iter().any(|&(hull, lift)| {
                let up = Vec3::Z * (lift + 24.0);
                let t = world.trace(hull, from + up, to + up);
                !t.start_solid && t.fraction >= 1.0
            })
        };
        let mid = self.middle(ci, cj, up);
        let edge = self.mesh.at(ci, cj, u, v);
        let there = self.middle(ni, nj, nup);
        !self.near(mid, there) || (clear(mid, edge) && clear(edge, there))
    }

    /// Flood on from `seeds` (each walkable and not yet reached), marking `round`; how many
    /// triangles it reached. A triangle outside the pair is marked and not gone on from.
    fn walk(&mut self, world: &LandWorld, seeds: &[(i64, i64, bool)], round: u8) -> usize {
        let mut stack = Vec::new();
        let mut n = 0;
        for &(ci, cj, up) in seeds {
            if self.on_land(ci, cj) && !self.seen(ci, cj, up) && self.walkable(ci, cj, up) {
                n += 1;
                if self.mark(ci, cj, up, round) {
                    stack.push((ci, cj, up));
                }
            }
        }
        while let Some((ci, cj, up)) = stack.pop() {
            for step in Self::across(ci, cj, up) {
                let (_, _, ni, nj, nup) = step;
                if !self.on_land(ni, nj) || self.seen(ni, nj, nup) || !self.walkable(ni, nj, nup) {
                    continue;
                }
                if !self.open(world, &BODIES, (ci, cj, up), step) {
                    continue;
                }
                n += 1;
                if self.mark(ni, nj, nup, round) {
                    stack.push((ni, nj, nup));
                }
            }
        }
        n
    }

    /// Whether the flood reached a triangle within the pair (or by its line), not as a way
    /// out.
    pub fn reached_triangle(&self, (ci, cj, up): Tri) -> bool {
        self.on_land(ci, cj) && !matches!(self.seen[self.id(ci, cj, up)], 0 | OUT_MARK)
    }

    /// Mark a triangle reached in `round` and count it by where it lies; whether the flood
    /// goes on from it (not from outside the pair).
    fn mark(&mut self, ci: i64, cj: i64, up: bool, round: u8) -> bool {
        let k = self.id(ci, cj, up);
        self.seen[k] = round;
        match self.place(ci, cj, up) {
            Where::Inside => self.tally.inside += 1,
            Where::Notch => self.tally.notch += 1,
            Where::ByTheLine => self.tally.by_line += 1,
            Where::Beyond => self.tally.beyond += 1,
            Where::Bare => {
                self.tally.bare += 1;
                self.seen[k] = OUT_MARK;
                return false;
            }
            Where::Out(p) => {
                self.tally.out.push(p);
                self.seen[k] = OUT_MARK;
                return false;
            }
        }
        true
    }
}

/// The land's check's flood alone (`land nav` asks it which places a body walks to): what
/// `reach` reaches from the fork, walking and dropping off ledges, its report dropped.
pub fn reached<'a>(view: &'a View, world: &LandWorld, inp: &Inputs) -> Result<Flood<'a>> {
    reach(view, world, inp, &mut Report::default())
}

/// The flood from the fork, walking and dropping off ledges (`Flood`): no triangle reached
/// outside Quarry Hills and the City but in the tunnel's notch and within 12 m of a zone's
/// line.
pub fn reach<'a>(
    view: &'a View,
    world: &LandWorld,
    inp: &Inputs,
    r: &mut Report,
) -> Result<Flood<'a>> {
    reach_from(view, world, inp, [-75.0f32 * 32.0, 2550.0 * 32.0], r)
}

/// The flood from a place of the land (units), as `reach` floods from the fork: the first
/// build's places on foot from the valley's first spawns (docs/WORLD.md 16).
pub fn reach_from<'a>(
    view: &'a View,
    world: &LandWorld,
    inp: &Inputs,
    fork: [f32; 2],
    r: &mut Report,
) -> Result<Flood<'a>> {
    reach_with(view, world, inp, fork, None, r)
}

/// What the check of a build of the country (docs/WORLD.md 17) adds to the flood: the waist
/// (units) under which water closes, and the zones of the country the build does not hold
/// (their outlines in units).
pub struct Country {
    pub waist_u: f32,
    pub bare: Vec<Vec<P>>,
    /// The City's north-east corner tower (units) and the reach about it of the valley's
    /// south-west tip, open ground by decision 11 (W8 1.3, 15.7: reached from Quarry Hills and
    /// Lake Country, leading nowhere): a body that crosses into the valley there crosses no
    /// barrier.
    pub tip: [f64; 2],
    pub tip_u: f64,
}

/// The flood from a place, as `reach_from`, and for a build of the country with deep water
/// closed and the zones it does not hold counted apart.
pub fn reach_with<'a>(
    view: &'a View,
    world: &LandWorld,
    inp: &Inputs,
    fork: [f32; 2],
    country: Option<&Country>,
    r: &mut Report,
) -> Result<Flood<'a>> {
    let mut flood = Flood::new(view, world, inp)?;
    if let Some(c) = country {
        flood.close_deep(world, c.waist_u);
        flood.set_bare(&c.bare);
        let at = |k: &str| view.manifest.zones.iter().position(|z| z.key == k);
        if let (Some(city), Some(valley)) = (at("city"), at("monastery_valley")) {
            flood.crossings = Some(probe::Crossings {
                city,
                valley,
                tip: c.tip,
                tip_u: c.tip_u,
            });
        }
        r.say(format!(
            "the way out: {} triangles under water deeper than the waist ({} u) closed (the \
             water rule carries a body back from them, W8 2.4)",
            flood.deep.iter().filter(|d| **d).count(),
            c.waist_u
        ));
    }
    let s = flood.mesh.spacing;
    let start = (
        (fork[0] / s).floor() as i64,
        (fork[1] / s).floor() as i64,
        false,
    );
    flood.start = start;
    let walked = flood.walk(world, &[start], 1);
    let (mut drops, mut landed, mut round) = (0usize, 0usize, 1u8);
    while round < DROP_ROUNDS {
        let d = probe::descend(world, &flood, round);
        drops += d.walked;
        round += 1;
        let n = flood.walk(world, &d.seeds, round);
        landed += n;
        if n == 0 {
            break;
        }
    }
    let t = &flood.tally;
    if country.is_some() {
        r.say(format!(
            "the way out: {} triangles reached across an open border in a zone of the country \
             this build does not hold yet (not gone on from); {} outside every zone where a body \
             may stand (a deck, the wading strip, within {EDGE_M} m of a zone's line under the \
             edge's faces: W8 15.1)",
            t.bare, t.beyond
        ));
    }
    r.say(format!(
        "the way out: from the fork {} triangles reached in Quarry Hills and the City, {} in \
         the tunnel's notch, {} within {BY_THE_LINE_M} m of a zone's line (the river between \
         the City's line and its water gates' grilles), {} anywhere else (not gone on from); \
         {walked} of them walking (standing, or crouched under what stands low), {landed} more \
         in {} rounds of bodies walked off {drops} ledges",
        t.inside,
        t.notch,
        t.by_line,
        t.out.len(),
        round - 1
    ));
    if !t.out.is_empty() {
        let first: Vec<String> = t
            .out
            .iter()
            .take(5)
            .map(|p| format!("({:.0}, {:.0} m)", p[0], p[1]))
            .collect();
        r.fault(format!(
            "the way out: {} triangles outside the pair are reached, first {}",
            t.out.len(),
            first.join(", ")
        ));
    }
    Ok(flood)
}

/// How far past the valley's line the shut valley's flood may go before a cell is a way
/// out (metres): a body pressed against a wall on the line, the slope under the line's own
/// stretch, as the flood of the way out allows by every zone's line (`BY_THE_LINE_M`).
pub const SHUT_BY_LINE_M: f64 = BY_THE_LINE_M;
/// The shut valley's flood's cell (units): a body's width.
const SHUT_CELL: f32 = 32.0;
/// How far round the valley's outline the shut valley's flood looks (units).
const SHUT_PAD: f32 = 4096.0;

/// The valley shut (G22, review RV14): with both gateways barred, as they stand to a
/// character that has not performed the Rite nor passed the Spring's trial, a flood of where
/// a body stands and walks from every spawn of the valley reaches no ground more than
/// `SHUT_BY_LINE_M` past the valley's line. Its cells are a body's width (32 units); a body
/// stands in a cell where gm-core's player hull let down onto the land (from 64 units over
/// its ground) comes to rest on a floor, a plane whose normal's z is 0.7 or more (the
/// mover's `categorize_position`); it goes on to each of the eight cells round it where it
/// stands, up no more than a step (18 units) and a floor's rise across the cells, down by
/// any height (a body walks off a ledge). The bars: each `gm_gate`'s, and while a land has
/// none the box of each gateway's two piers (`boxes.csv`); no body stands in them. Every
/// cell reached beyond is a fault, counted in places of 64 m.
pub fn valley_shut(
    view: &View,
    world: &LandWorld,
    _inp: &Inputs,
    v: &super::valley::Valley,
    flying: &super::flights::Asked,
    r: &mut Report,
) -> Result<()> {
    // The flood within the flight's top (a fault), and on the flights' whole range (said
    // until TB-86, `WHOLE_RANGE_FAULTS`).
    let flights = [Some(Flight::leap()), Some(Flight::leap().whole())];
    let [mut floor, mut whole] = two(valley_shut_with(view, world, v, FLOOR, &[], &flights)?);
    // The low places between faces that a slide off reached ground ends in: the flood has
    // no cell there, so the body is asked. Where it slides on to a floor the flood has not
    // reached, the flood goes on from there.
    let mut asked: BTreeSet<(i64, i64)> = BTreeSet::new();
    let (mut stood, mut walked_out, mut flooded_on) = (0usize, 0usize, 0usize);
    let mut held: Vec<Vec3> = Vec::new();
    let mut seeds: Vec<(f32, f32)> = Vec::new();
    for _ in 0..LOW_ROUNDS {
        let new: Vec<(f32, f32)> = floor
            .lows
            .iter()
            .copied()
            .filter(|p| asked.insert((p.0 as i64, p.1 as i64)))
            .collect();
        let before = seeds.len();
        for low in probe::shared(&new, |&(x, y)| low_place(world, x, y)) {
            match low {
                Low::Stood(p) => {
                    stood += 1;
                    if !floor.reached_at(p.x, p.y) {
                        seeds.push((p.x, p.y));
                    }
                }
                Low::Out => walked_out += 1,
                Low::Held(p) => held.push(p),
            }
        }
        if seeds.len() == before {
            break;
        }
        flooded_on += seeds.len() - before;
        [floor, whole] = two(valley_shut_with(view, world, v, FLOOR, &seeds, &flights)?);
    }
    let climb = valley_shut_with(view, world, v, AIR_CLIMB_NZ, &[], &[None])?
        .pop()
        .ok_or_else(|| anyhow!("the valley shut: no flood with the air's climb"))?;
    // What the flood's "0 beyond" is worth (review RV16, 3). With no gate's row the flood
    // bars the piers' boxes in the gates' place: the land itself shuts nobody in, and the
    // line says so. Rows that are there and do not make the valley's two gates are a fault.
    let rows = view
        .places
        .iter()
        .filter(|e| e.classname() == "gm_gate")
        .count();
    let of_valley = world
        .gates()
        .iter()
        .filter(|g| g.inside == "monastery_valley")
        .count();
    if rows == 0 {
        r.say(
            "the valley shut: NOT SHUT BY GATES: the land has no gm_gate row, and the flood \
             bars the box of each gateway's piers in their place (the switch-over's rows, \
             docs/world/switch-over/NOTES.md); until they are there a stack keeps nobody in"
                .to_string(),
        );
    }
    for fault in shut_faults(rows, of_valley, &floor) {
        r.fault(fault);
    }
    for (s, what) in [
        (
            &floor,
            "on gm-core's floors, walking and flying within the flight's top",
        ),
        (
            &whole,
            "on gm-core's floors, walking and flying the whole range",
        ),
        (&climb, "with the air's climb, walking"),
    ] {
        r.say(format!(
            "the valley shut ({what}): from {} of its spawns, {} gateways barred, {} cells of \
             {SHUT_CELL} u reached ({} of the {} inside its line where a body stands), {} of \
             them within {SHUT_BY_LINE_M} m past its line, {} \
             beyond it, in {} places of 64 m{}",
            s.seeds,
            s.bars,
            s.reached,
            s.reached_inside,
            s.standing,
            s.by_line,
            s.out,
            s.places.len(),
            if s.places.is_empty() {
                String::new()
            } else {
                format!(": {}", places_text(&s.places))
            }
        ));
    }
    // The flights (TB-125, review RV16 finding 5), and those past the line on the mover.
    let Some(k) = view
        .manifest
        .zones
        .iter()
        .position(|z| z.key == "monastery_valley")
    else {
        return Err(anyhow!("the valley shut: no zone monastery_valley"));
    };
    let zone = &view.manifest.zones[k];
    for (s, f) in [(&floor, flights[0]), (&whole, flights[1])] {
        let Some(f) = f else { continue };
        for l in flight_lines(world, zone, s, f) {
            r.say(l);
        }
    }
    if whole.out > 0 && !WHOLE_RANGE_FAULTS {
        r.say(format!(
            "the valley shut: NOT A FAULT YET: on the flights' whole range a body leaves the \
             valley with both gates shut, {} cells beyond its line in {} places of 64 m: {}; \
             the board card TB-86 (the valley's closing walls) turns it into a fault \
             (check.rs WHOLE_RANGE_FAULTS)",
            whole.out,
            whole.places.len(),
            places_text(&whole.places)
        ));
    }
    // The flights on gm-core's mover with the content's kits (TB-233), from the held flood's
    // cells: said; the ways out that cross within the held flights' reach are a fault only
    // when `flights::MOVER_FAULTS` is turned.
    let bars = shut_bars(world, v)?;
    let ground = super::flights::Ground {
        world,
        line: super::flights::Line::new(zone),
        bars: &bars,
    };
    let said = super::flights::shut_on_mover(
        &ground,
        floor.reached(),
        flying.kits,
        Flight::leap().reach_u(),
        flying.scan,
    );
    if let Some(path) = flying.ways {
        std::fs::write(path, &said.csv)
            .with_context(|| format!("writing the ways out to {}", path.display()))?;
    }
    for l in said.lines {
        r.say(l);
    }
    for (l, fault) in mover_faults(&said.held, super::flights::MOVER_FAULTS) {
        if fault {
            r.fault(l);
        } else {
            r.say(l);
        }
    }
    held.sort_by(|a, b| {
        (a.y, a.x)
            .partial_cmp(&(b.y, b.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut folds: BTreeMap<(i64, i64), (usize, Vec3)> = BTreeMap::new();
    for p in &held {
        let e = folds
            .entry(((p.x / 512.0).floor() as i64, (p.y / 512.0).floor() as i64))
            .or_insert((0, *p));
        e.0 += 1;
    }
    r.say(format!(
        "the valley's low places: {} cells between faces that a slide off reached ground ends \
         in; gm-core's own movement (64 ticks a second): from {stood} the body slides on to a \
         floor ({flooded_on} of them where the flood had not been: it went on from there), \
         from {walked_out} a walk or a jump takes it to one, in {} it is held, in {} places \
         of 16 m{}",
        asked.len(),
        held.len(),
        folds.len(),
        if folds.is_empty() {
            String::new()
        } else {
            format!(
                ": {}",
                folds
                    .values()
                    .take(16)
                    .map(|(n, p)| format!("({:.0}, {:.0}, {:.0} u) {n}", p.x, p.y, p.z))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    ));
    if !held.is_empty() {
        r.fault(format!(
            "the valley's low places: a body that slides off ground it walks comes to rest on \
             no floor and neither a walk nor a jump takes it out: {} cells in {} places",
            held.len(),
            folds.len()
        ));
    }
    for fault in flight_faults(&floor, &whole, WHOLE_RANGE_FAULTS) {
        r.fault(fault);
    }
    Ok(())
}

/// Whether the shut valley's flood on the flights' whole range is a fault (TB-125, the
/// orchestrator's decision of 2026-12-30): until the valley's closing walls are sized for it
/// (board card TB-86) it is said, as a line that names this switch; TB-86 turns it.
pub const WHOLE_RANGE_FAULTS: bool = false;

/// The two floods of a land: within the flight's top and on its whole range.
fn two(mut floods: Vec<Shut>) -> [Shut; 2] {
    let whole = floods.pop().unwrap_or_default();
    let near = floods.pop().unwrap_or_default();
    [near, whole]
}

/// Places of 64 m in words.
fn places_text(places: &BTreeMap<(i64, i64), usize>) -> String {
    places
        .iter()
        .map(|((x, y), n)| format!("({}, {} m) {n}", x * 64 + 32, y * 64 + 32))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The shut valley's faults of its flights (TB-125): a body that walks or flies out within
/// the flight's top (`near`) always; on the flights' whole range (`whole`) only when
/// `whole_faults` (`WHOLE_RANGE_FAULTS`, said until then).
pub fn flight_faults(near: &Shut, whole: &Shut, whole_faults: bool) -> Vec<String> {
    [
        (near, "within the flight's top", true),
        (whole, "on the flights' whole range", whole_faults),
    ]
    .into_iter()
    .filter(|(s, _, on)| *on && s.out > 0)
    .map(|(s, what, _)| {
        format!(
            "the valley shut: a body walks or flies out of it with both gates shut, {what}: \
             {} cells beyond its line in {} places of 64 m ({} by walking alone): {}",
            s.out,
            s.places.len(),
            s.walked.1,
            places_text(&s.places)
        )
    })
    .collect()
}

/// The shut valley's ways out on gm-core's mover that cross the line within the held flights'
/// reach of where they leave (TB-233; `held`, a line a kit): each a fault when `on`
/// (`flights::MOVER_FAULTS`), else said as NOT A FAULT YET, naming the switch.
pub fn mover_faults(held: &[String], on: bool) -> Vec<(String, bool)> {
    held.iter()
        .map(|l| {
            if on {
                (l.clone(), true)
            } else {
                (
                    format!(
                        "the valley shut: NOT A FAULT YET (flights.rs MOVER_FAULTS): {l}; the \
                         held flights' rule applied where the body crosses"
                    ),
                    false,
                )
            }
        })
        .collect()
}

/// A flood's flights in words: what the walk alone reached, how the flight flies, how many
/// cells it landed on; the flights past the valley's line by where they land (places of
/// 64 m: how many, the box they leave from and how high its ground lies, metres); and how
/// many of them bring gm-core's own mover to stand more than `SHUT_BY_LINE_M` past the line,
/// and where.
fn flight_lines(world: &LandWorld, zone: &Zone, s: &Shut, f: Flight) -> [String; 2] {
    let how = if f.whole {
        format!(
            "at its top within {:.1} m, falling as far as {:.1} m to places no higher",
            f.reach_u() / 32.0,
            f.range_u() / 32.0
        )
    } else {
        format!("within {:.1} m, at its top", f.reach_u() / 32.0)
    };
    let mut by: BTreeMap<(i64, i64), (usize, [f32; 6])> = BTreeMap::new();
    for (a, b) in &s.over {
        let e = by
            .entry(((b.x / 2048.0).floor() as i64, (b.y / 2048.0).floor() as i64))
            .or_insert((
                0,
                [f32::MAX, f32::MIN, f32::MAX, f32::MIN, f32::MAX, f32::MIN],
            ));
        e.0 += 1;
        let g = (a.z - 24.0) / 32.0;
        let m = &mut e.1;
        *m = [
            m[0].min(a.x / 32.0),
            m[1].max(a.x / 32.0),
            m[2].min(a.y / 32.0),
            m[3].max(a.y / 32.0),
            m[4].min(g),
            m[5].max(g),
        ];
    }
    let flights = format!(
        "the valley shut (flights, {}): walking alone the flood reached {} cells, {} beyond \
         the line; then a jump and the Leap, hasted ({:.0} u/s forward, {:.0} up, {how}, up \
         to {:.1} u over the floor left, tucked), from the edges of what it reached, landed on \
         {} cells more in {} rounds{}, {} of the flights from inside the valley's line to \
         past it{}",
        if f.whole {
            "the whole range"
        } else {
            "within the top"
        },
        s.walked.0,
        s.walked.1,
        f.speed,
        f.up,
        f.top_u(),
        s.landed,
        s.rounds,
        if s.rounds == FLIGHT_ROUNDS {
            " (the last round's landings walked on, no more flown)"
        } else {
            ""
        },
        s.over.len(),
        if by.is_empty() {
            String::new()
        } else {
            format!(
                ", landing in places of 64 m: {}",
                by.iter()
                    .map(|((x, y), (n, m))| format!(
                        "({}, {} m) {n} from ({:.0}-{:.0}, {:.0}-{:.0} m) at {:.1}-{:.1} m",
                        x * 64 + 32,
                        y * 64 + 32,
                        m[0],
                        m[1],
                        m[2],
                        m[3],
                        m[4],
                        m[5]
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    );
    let on_mover: Vec<Vec3> = probe::shared(&s.over, |&ab| flown_out(world, zone, ab, f))
        .into_iter()
        .flatten()
        .collect();
    let mut stood: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for p in &on_mover {
        *stood
            .entry(((p.x / 2048.0).floor() as i64, (p.y / 2048.0).floor() as i64))
            .or_default() += 1;
    }
    let far = on_mover
        .iter()
        .filter(|p| zone.distance(p.x, p.y) > SHUT_BY_LINE_M * 32.0)
        .count();
    let mover = format!(
        "the valley shut (flights, {}, on gm-core's mover): of the {} flights from inside \
         the line to past it, {} bring a body to stand more than 2 m past it ({far} of them \
         more than {SHUT_BY_LINE_M} m){}",
        if f.whole {
            "the whole range"
        } else {
            "within the top"
        },
        s.over.len(),
        on_mover.len(),
        if stood.is_empty() {
            String::new()
        } else {
            format!(", in places of 64 m: {}", places_text(&stood))
        }
    );
    [flights, mover]
}

/// What makes the shut valley's "0 beyond" worth nothing (review RV16, 3): gates' rows that
/// are there and do not make the valley's two gates (`rows` of the land, `of_valley` of them
/// gates whose inside is the valley; with no row the piers' boxes stand in and the check
/// says so); no spawn to start from; a flood that reached under half of the cells inside the
/// valley's line where a body stands: its spawns are shut in a pocket (on the first build it
/// reaches 6,000,694 of 6,085,130).
fn shut_faults(rows: usize, of_valley: usize, floor: &Shut) -> Vec<String> {
    let mut faults = Vec::new();
    if rows > 0 && of_valley < 2 {
        faults.push(format!(
            "the valley shut: the land has {rows} gm_gate rows and {of_valley} of them are \
             gates whose inside is monastery_valley: its two gateways need one each"
        ));
    }
    if floor.seeds == 0 {
        faults.push(
            "the valley shut: no spawn of the land lies in the valley where a body stands: \
             the flood starts nowhere and proves nothing"
                .to_string(),
        );
    } else if floor.reached_inside * 2 < floor.standing {
        faults.push(format!(
            "the valley shut: the flood reached {} of the {} cells inside the valley's line \
             where a body stands, under half: its spawns are shut in a pocket, and it proves \
             nothing of the rest",
            floor.reached_inside, floor.standing
        ));
    }
    faults
}

/// How often the shut valley's flood goes on from where a body slid on to a floor it had
/// not reached (each round asks the new low places only).
const LOW_ROUNDS: usize = 4;

/// What gm-core's mover says of a body at a low place of faces.
enum Low {
    /// It slid on and stands on a floor.
    Stood(Vec3),
    /// It came to rest on no floor, and a walk or a jump took it to one.
    Out,
    /// It came to rest on no floor and no walk or jump took it to one.
    Held(Vec3),
}

/// A body let down at a low place of faces, by gm-core's own movement at 64 ticks a second
/// (`probe::tick`, as the zone moves it): with no key for 20 s, or until it has not moved
/// for a second; if it then stands on no floor, forward held in eight headings, each with
/// and without a jump every 20 frames, 6 s each (review RV15's sixteen ways).
fn low_place(world: &LandWorld, x: f32, y: f32) -> Low {
    const HZ: usize = 64;
    let dt = 1.0 / HZ as f32;
    let g = world.ground_at(x, y).map_or(0.0, |g| g.height);
    let high = Vec3::new(x, y, g + 24.0 + 64.0);
    let t = world.trace(Hull::Player, high, high - Vec3::Z * 128.0);
    let mut m = Mover::new(t.end + Vec3::Z * 0.031_25, 0.0);
    let mut still = 0;
    for _ in 0..20 * HZ {
        let was = m.mv.origin;
        probe::tick(world, &mut m, probe::Keys::default(), dt);
        if m.mv.on_ground {
            return Low::Stood(m.mv.origin);
        }
        // Not by its speed: a body wedged between faces gathers speed and goes nowhere.
        still = if m.mv.origin.distance(was) < 0.01 {
            still + 1
        } else {
            0
        };
        if still >= HZ {
            break;
        }
    }
    let rest = m;
    for heading in 0..8 {
        for jumps in [false, true] {
            let mut m = rest;
            for k in 0..6 * HZ {
                let keys = probe::Keys {
                    yaw: 45.0 * heading as f32,
                    forward: 1.0,
                    jump: jumps && k % 20 == 0,
                    crouch: false,
                };
                probe::tick(world, &mut m, keys, dt);
                if m.mv.on_ground {
                    return Low::Out;
                }
            }
        }
    }
    Low::Held(rest.mv.origin)
}

/// The face a body in the air climbs (the normal's z, G22): pressing forward into a face it
/// cannot stand on, its air control (30 u/s) clipped into the face lifts it by
/// `30 tan - 12.5 tan^2` u/s each 64th of a second against gravity, up while the face's
/// tangent is under 30 / 12.5 (67.4 degrees; measured on gm-core's mover: 18 u/s up a face
/// of 50 degrees). Until the mover stops it the shut valley's flood reports what this opens,
/// as information; once the mover's cure (`world/no-air-climb`, 2026-12-27) is on `main`
/// this flood is a fault too.
pub const AIR_CLIMB_NZ: f32 = 0.385;

/// What the shut valley's flood found.
#[derive(Default)]
pub struct Shut {
    pub seeds: usize,
    pub bars: usize,
    pub reached: usize,
    pub by_line: usize,
    pub out: usize,
    pub places: BTreeMap<(i64, i64), usize>,
    /// Where a slide off reached ground ends on no floor (a cell's x and y): a low place
    /// between faces.
    pub lows: Vec<(f32, f32)>,
    /// The cells inside the valley's line where a body stands, and those of them reached.
    pub standing: usize,
    pub reached_inside: usize,
    /// With a flight (TB-125): what the walk alone reached (cells, and of them beyond the
    /// line), the rounds flown, the cells landed on, and each flight that landed past the
    /// valley's line (its launch and landing, the origin's place).
    pub walked: (usize, usize),
    pub rounds: usize,
    pub landed: usize,
    pub over: Vec<(Vec3, Vec3)>,
    /// The flood's cells: the first's x and y, the count across, and which were reached.
    grid: (f32, f32, usize),
    seen: Vec<bool>,
}

impl Shut {
    /// The cell nearest to a place, and the eight round it.
    fn cells_at(&self, x: f32, y: f32) -> impl Iterator<Item = usize> + '_ {
        let (x0, y0, nx) = self.grid;
        let ny = self.seen.len().checked_div(nx).unwrap_or(0);
        let (i, j) = (
            ((x - x0) / SHUT_CELL).round() as i64,
            ((y - y0) / SHUT_CELL).round() as i64,
        );
        (-1..=1)
            .flat_map(move |dj| (-1..=1).map(move |di| (i + di, j + dj)))
            .filter(move |&(a, b)| a >= 0 && b >= 0 && a < nx as i64 && b < ny as i64)
            .map(move |(a, b)| b as usize * nx + a as usize)
    }

    /// Whether the flood reached the cell a body at this place stands in, or one beside it.
    pub fn reached_at(&self, x: f32, y: f32) -> bool {
        self.cells_at(x, y).any(|k| self.seen[k])
    }

    /// The places of the cells the flood reached (x and y, units).
    pub fn reached(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        let (x0, y0, nx) = self.grid;
        self.seen
            .iter()
            .enumerate()
            .filter(|(_, hit)| **hit)
            .map(move |(k, _)| {
                (
                    x0 + (k % nx) as f32 * SHUT_CELL,
                    y0 + (k / nx) as f32 * SHUT_CELL,
                )
            })
    }
}

/// A bar the shut valley's flood meets (units): its footprint (west, east, south, north) and
/// the heights it stands between; none for the box of a gateway's two piers that stands in
/// for a land with no gate's row (every height).
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub b: [f32; 4],
    pub z: Option<[f32; 2]>,
}

impl Bar {
    /// Whether it bars a body whose origin stands at (x, y, z): its footprint within the
    /// body's half width, and its heights meeting the body's (gm-core's standing hull). A
    /// gate's bar is a box; a body over its top or under its bottom passes (TB-125, review
    /// RV16 finding 6: the flood barred every height in the bar's footprint).
    pub fn bars(&self, x: f32, y: f32, z: f32) -> bool {
        let b = self.b;
        let plan = x + 16.0 > b[0] && x - 16.0 < b[1] && y + 16.0 > b[2] && y - 16.0 < b[3];
        plan && self
            .z
            .is_none_or(|[z0, z1]| z + Hull::Player.maxs().z > z0 && z + Hull::Player.mins().z < z1)
    }
}

/// The flight the shut valley's flood gives a body (TB-125, review RV16 finding 5): its speed
/// forward and up as it leaves the ground (units a second), with gm-core's gravity and tuck.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub speed: f32,
    pub up: f32,
    /// Whether it flies its whole range (`range_u`) or only within its top (`reach_u`).
    pub whole: bool,
}

impl Flight {
    /// The fastest body with the Leap, hasted, jumping and pressing the Leap in the next
    /// frame (`probe::flight`): it reaches farther and as high as every other jump.
    pub fn leap() -> Flight {
        let (speed, up) = probe::flight(true, true);
        Flight {
            speed,
            up,
            whole: false,
        }
    }

    /// The same flight on its whole range: falling on past its top to places no higher.
    pub fn whole(self) -> Flight {
        Flight {
            whole: true,
            ..self
        }
    }

    /// How high its origin rises at the top of its flight (units).
    pub fn apex_u(&self) -> f32 {
        self.up * self.up / (2.0 * gm_core::movement::MoveVars::QUAKE.gravity)
    }

    /// How high its feet get over the floor it left: the top of its flight, tucked.
    pub fn top_u(&self) -> f32 {
        self.apex_u() + gm_core::sim::CROUCH_TUCK
    }

    /// How far off it is at the top of its flight, a body's half width added (units:
    /// `probe::flight_top_u`, the barrier shots' farthest launch): nearer, a body that runs
    /// slower comes over a place at its flight's top; farther, it comes to it falling.
    pub fn reach_u(&self) -> f32 {
        16.0 + self.speed * self.up / gm_core::movement::MoveVars::QUAKE.gravity
    }

    /// How high over the floor it left its origin is when it comes over a place `d` units
    /// off (a body's half width taken off): its top within `reach_u` (a body that runs
    /// slower comes over a nearer place at its top), farther its falling flight at its whole
    /// speed.
    pub fn height_at(&self, d: f32) -> f32 {
        let g = gm_core::movement::MoveVars::QUAKE.gravity;
        let x = (d - 16.0).max(0.0);
        if x <= self.speed * self.up / g {
            self.apex_u()
        } else {
            let t = x / self.speed;
            self.up * t - 0.5 * g * t * t
        }
    }

    /// How far off (units, a body's half width added) its feet, tucked, come back down to
    /// the height of the floor it left: the farthest it flies to a place no higher.
    pub fn range_u(&self) -> f32 {
        let g = gm_core::movement::MoveVars::QUAKE.gravity;
        let tuck = gm_core::sim::CROUCH_TUCK;
        let t = (self.up + (self.up * self.up + 2.0 * g * tuck).sqrt()) / g;
        16.0 + self.speed * t
    }
}

/// How many times the shut valley's flood flies from the edges of what it reached and walks
/// on from where it landed.
const FLIGHT_ROUNDS: usize = 8;
/// How many flights to one cell the flood tries in a round (from reached cells).
const FLIGHT_TRIES: usize = 32;

/// The shut valley's flood, a body standing where the plane under it has a normal's z of
/// `min_nz` or more (`valley_shut`), from the valley's spawns and from the places `more`;
/// one flood for each of `flights` (with one, a body that jumps and flies too).
pub fn valley_shut_with(
    view: &View,
    world: &LandWorld,
    v: &super::valley::Valley,
    min_nz: f32,
    more: &[(f32, f32)],
    flights: &[Option<Flight>],
) -> Result<Vec<Shut>> {
    let Some(k) = view
        .manifest
        .zones
        .iter()
        .position(|z| z.key == "monastery_valley")
    else {
        return Err(anyhow!(
            "the valley shut: the land has no zone monastery_valley"
        ));
    };
    let zone = &view.manifest.zones[k];
    let bars = shut_bars(world, v)?;
    let spawns: Vec<Vec3> = view
        .places
        .iter()
        .filter(|e| e.classname() == "gm_spawn")
        .filter_map(Entity::origin)
        .collect();
    Ok(shut_flood(
        zone, &spawns, world, &bars, min_nz, more, flights,
    ))
}

/// The bars of the shut valley (`valley_shut`): each `gm_gate`'s, or while a land has none,
/// the box of each gateway's two piers (`boxes.csv`), every height.
pub fn shut_bars(world: &LandWorld, v: &super::valley::Valley) -> Result<Vec<Bar>> {
    let mut bars: Vec<Bar> = world
        .gates()
        .iter()
        .map(|g| Bar {
            b: [g.bar.mins.x, g.bar.maxs.x, g.bar.mins.y, g.bar.maxs.y],
            z: Some([g.bar.mins.z, g.bar.maxs.z]),
        })
        .collect();
    if bars.is_empty() {
        let rows = v.boxes()?;
        for post in ["West Pass watch post", "Narrows watch post"] {
            let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
            for row in rows.iter().filter(|row| {
                row.get("thing").ok() == Some(post) && row.get("part").ok() == Some("gate pier")
            }) {
                let e = super::valley::things::Footprint::of_row(row)?.bbox(0.0);
                b = [
                    b[0].min(e[0]),
                    b[1].max(e[1]),
                    b[2].min(e[2]),
                    b[3].max(e[3]),
                ];
            }
            if b[0] < b[1] {
                bars.push(Bar {
                    b: b.map(|x| (x * 32.0) as f32),
                    z: None,
                });
            }
        }
    }
    Ok(bars)
}

/// The shut valley's flood over `zone` from `spawns` (those in it) and `more`, `bars` barred
/// (`valley_shut`), one for each of `flights` on the same cells. With a flight, when the
/// walk has reached all it can, a body jumps and flies from the edges of what it reached to
/// cells where a body stands within the flight's reach or range (`fly`), where gm-core's
/// player hull passes along the flight and no bar stands in it; and walks on from there.
pub fn shut_flood(
    zone: &Zone,
    spawns: &[Vec3],
    world: &LandWorld,
    bars: &[Bar],
    min_nz: f32,
    more: &[(f32, f32)],
    flights: &[Option<Flight>],
) -> Vec<Shut> {
    let o = &zone.outline;
    let x0 = o.iter().map(|p| p[0]).min().unwrap_or(0) as f32 - SHUT_PAD;
    let x1 = o.iter().map(|p| p[0]).max().unwrap_or(0) as f32 + SHUT_PAD;
    let y0 = o.iter().map(|p| p[1]).min().unwrap_or(0) as f32 - SHUT_PAD;
    let y1 = o.iter().map(|p| p[1]).max().unwrap_or(0) as f32 + SHUT_PAD;
    let nx = ((x1 - x0) / SHUT_CELL) as usize + 1;
    let ny = ((y1 - y0) / SHUT_CELL) as usize + 1;
    let at = |k: usize| {
        (
            x0 + (k % nx) as f32 * SHUT_CELL,
            y0 + (k / nx) as f32 * SHUT_CELL,
        )
    };
    // Where a body stands in each cell (its origin's z), row by row on the threads.
    let rows: Vec<usize> = (0..ny).collect();
    // Where a body stands in each cell (its origin's z) and the ground's height there.
    let cells: Vec<(f32, f32)> = probe::shared(&rows, |&j| {
        (0..nx)
            .map(|i| {
                let (x, y) = at(j * nx + i);
                let Some(g) = world.ground_at(x, y) else {
                    return (f32::NEG_INFINITY, f32::NAN);
                };
                let high = Vec3::new(x, y, g.height + 24.0 + 64.0);
                let t = world.trace(Hull::Player, high, high - Vec3::Z * 128.0);
                if t.start_solid
                    || t.all_solid
                    || t.fraction >= 1.0
                    || bars.iter().any(|b| b.bars(x, y, t.end.z))
                {
                    (f32::NEG_INFINITY, f32::NAN)
                } else if t.plane_normal.z < min_nz {
                    (f32::NEG_INFINITY, g.height)
                } else {
                    (t.end.z, g.height)
                }
            })
            .collect::<Vec<(f32, f32)>>()
    })
    .into_iter()
    .flatten()
    .collect();
    let stand: Vec<f32> = cells.iter().map(|c| c.0).collect();
    let ground: Vec<f32> = cells.iter().map(|c| c.1).collect();
    // The valley's cells: inside its outline, by each row's crossings.
    let outline: Vec<P> = o
        .iter()
        .map(|p| [f64::from(p[0]), f64::from(p[1])])
        .collect();
    let crossings: Vec<Vec<f64>> = (0..ny)
        .map(|j| super::geom::crossings(&outline, f64::from(y0 + j as f32 * SHUT_CELL)))
        .collect();
    let inside = |k: usize| {
        let (x, _) = at(k);
        crossings[k / nx].partition_point(|&c| c < f64::from(x)) % 2 == 1
    };
    flights
        .iter()
        .map(|&flight| {
            let mut seen = vec![false; nx * ny];
            let mut queue = std::collections::VecDeque::new();
            let mut n_seeds = 0;
            for p in spawns {
                if !zone.holds(p.x, p.y) {
                    continue;
                }
                let (i, j) = (
                    ((p.x - x0) / SHUT_CELL).round() as usize,
                    ((p.y - y0) / SHUT_CELL).round() as usize,
                );
                let k = j * nx + i;
                if stand[k].is_finite() && !seen[k] {
                    seen[k] = true;
                    queue.push_back(k);
                    n_seeds += 1;
                }
            }
            // And from where a body let slide came to stand (`valley_shut`): the cell nearest to it
            // a body stands in, of the nine there.
            for &(x, y) in more {
                let (i, j) = (
                    ((x - x0) / SHUT_CELL).round() as i64,
                    ((y - y0) / SHUT_CELL).round() as i64,
                );
                let near = (-1..=1)
                    .flat_map(|dj| (-1..=1).map(move |di| (i + di, j + dj)))
                    .filter(|&(a, b)| a >= 0 && b >= 0 && a < nx as i64 && b < ny as i64)
                    .map(|(a, b)| b as usize * nx + a as usize)
                    .find(|&k| stand[k].is_finite() && !seen[k]);
                if let Some(k) = near {
                    seen[k] = true;
                    queue.push_back(k);
                }
            }
            let rise = |across: f32| 18.0 + across * 1.02;
            let mut lows: BTreeSet<usize> = BTreeSet::new();
            let (mut reached, mut by_line) = (0usize, 0usize);
            let mut out: Vec<(f32, f32)> = Vec::new();
            // A cell more than `SHUT_BY_LINE_M` past the line: a way out, gone on from by no walk
            // and no flight.
            let beyond = |k: usize| {
                let (x, y) = at(k);
                !inside(k) && zone.distance(x, y) > SHUT_BY_LINE_M * 32.0
            };
            let (mut walked, mut rounds, mut landed) = ((0, 0), 0usize, 0usize);
            let mut over: Vec<(Vec3, Vec3)> = Vec::new();
            let mut launched = vec![false; nx * ny];
            loop {
                while let Some(k) = queue.pop_front() {
                    reached += 1;
                    if !inside(k) {
                        if beyond(k) {
                            out.push(at(k));
                            continue;
                        }
                        by_line += 1;
                    }
                    let z = stand[k];
                    let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
                    for (dx, dy) in [
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                        (1, 1),
                        (1, -1),
                        (-1, 1),
                        (-1, -1),
                    ] {
                        let (i, j) = (ci + dx, cj + dy);
                        if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                            continue;
                        }
                        let n = j as usize * nx + i as usize;
                        if seen[n] {
                            continue;
                        }
                        if !stand[n].is_finite() {
                            // Ground a body cannot stand on that lies lower: it slides down it, the
                            // steepest way, to where it stands (a count of cells, at most 1,024).
                            if ground[n].is_nan() || ground[n] >= z - 24.0 {
                                continue;
                            }
                            let mut c = n;
                            for _ in 0..1024 {
                                if stand[c].is_finite() {
                                    break;
                                }
                                let (si, sj) = ((c % nx) as i64, (c / nx) as i64);
                                let mut low = (ground[c], c);
                                for (ex, ey) in [
                                    (1, 0),
                                    (-1, 0),
                                    (0, 1),
                                    (0, -1),
                                    (1, 1),
                                    (1, -1),
                                    (-1, 1),
                                    (-1, -1),
                                ] {
                                    let (a, b) = (si + ex, sj + ey);
                                    if a < 0 || b < 0 || a >= nx as i64 || b >= ny as i64 {
                                        continue;
                                    }
                                    let m = b as usize * nx + a as usize;
                                    if !ground[m].is_nan() && ground[m] < low.0 {
                                        low = (ground[m], m);
                                    }
                                }
                                if low.1 == c {
                                    break;
                                }
                                c = low.1;
                            }
                            if stand[c].is_finite() {
                                if !seen[c] {
                                    seen[c] = true;
                                    queue.push_back(c);
                                }
                            } else {
                                // A low place of faces: the body is asked (`valley_shut`).
                                lows.insert(c);
                            }
                            continue;
                        }
                        let across = SHUT_CELL * ((dx * dx + dy * dy) as f32).sqrt();
                        if stand[n] - z > rise(across) {
                            continue;
                        }
                        seen[n] = true;
                        queue.push_back(n);
                    }
                }
                // The walk has reached all it can: fly from its edges (TB-125, review RV16 finding 5).
                let Some(f) = flight else { break };
                if rounds == 0 {
                    walked = (reached, out.len());
                }
                if rounds == FLIGHT_ROUNDS {
                    break;
                }
                rounds += 1;
                let grid = (x0, y0, nx, ny);
                let new = fly(
                    world,
                    bars,
                    f,
                    grid,
                    (&stand, &seen),
                    &mut launched,
                    &beyond,
                );
                if new.is_empty() {
                    break;
                }
                for (l, t) in new {
                    if seen[t] {
                        continue;
                    }
                    seen[t] = true;
                    queue.push_back(t);
                    landed += 1;
                    // A flight from inside the line to past it (a flight from the strip
                    // within `SHUT_BY_LINE_M` past it went out by an earlier one).
                    if !inside(t) && inside(l) {
                        let ((ax, ay), (bx, by)) = (at(l), at(t));
                        over.push((Vec3::new(ax, ay, stand[l]), Vec3::new(bx, by, stand[t])));
                    }
                }
            }
            let mut places: BTreeMap<(i64, i64), usize> = BTreeMap::new();
            for (x, y) in &out {
                *places
                    .entry(((x / 2048.0).floor() as i64, (y / 2048.0).floor() as i64))
                    .or_default() += 1;
            }
            Shut {
                seeds: n_seeds,
                bars: bars.len(),
                reached,
                by_line,
                out: out.len(),
                places,
                lows: lows.into_iter().map(at).collect(),
                standing: (0..nx * ny)
                    .filter(|&k| stand[k].is_finite() && inside(k))
                    .count(),
                reached_inside: (0..nx * ny).filter(|&k| seen[k] && inside(k)).count(),
                walked,
                rounds,
                landed,
                over,
                grid: (x0, y0, nx),
                seen,
            }
        })
        .collect()
}

/// One round of the shut valley's flights (`shut_flood`): to every cell not reached where a
/// body stands within the flight's range of the walk's edge (a reached cell beside one not
/// reached, not flown from before), from reached cells where a body stands, not beyond the
/// line, in 16 headings at shares of the range (a body takes its run-up from farther back
/// than the edge: from beside a wall its flight is low at the wall), where the flight comes
/// over the cell no lower than it (`Flight::height_at`, tucked), at most `FLIGHT_TRIES` of
/// them to a cell; the launch and the landing of each flight that passes (`flies`).
fn fly(
    world: &LandWorld,
    bars: &[Bar],
    f: Flight,
    (x0, y0, nx, ny): (f32, f32, usize, usize),
    (stand, seen): (&[f32], &[bool]),
    launched: &mut [bool],
    beyond: &(impl Fn(usize) -> bool + Sync),
) -> Vec<(usize, usize)> {
    let at = |k: usize| {
        (
            x0 + (k % nx) as f32 * SHUT_CELL,
            y0 + (k / nx) as f32 * SHUT_CELL,
        )
    };
    let cell = |i: i64, j: i64| {
        (i >= 0 && j >= 0 && i < nx as i64 && j < ny as i64).then(|| j as usize * nx + i as usize)
    };
    let edge: Vec<usize> = (0..nx * ny)
        .filter(|&k| {
            seen[k] && stand[k].is_finite() && !launched[k] && !beyond(k) && {
                let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                (-1..=1).any(|dj| (-1..=1).any(|di| cell(i + di, j + dj).is_some_and(|n| !seen[n])))
            }
        })
        .collect();
    if edge.is_empty() {
        return Vec::new();
    }
    for &k in &edge {
        launched[k] = true;
    }
    // The cells to fly to: not reached, a body stands there, within the flight's range of
    // the edge, by a chamfer distance (5 a cell across, 7 corner to corner: within 2%).
    let range = if f.whole { f.range_u() } else { f.reach_u() };
    let far = (range / SHUT_CELL * 5.0 * 1.03).ceil() as u16;
    let mut dist = vec![u16::MAX; nx * ny];
    for &e in &edge {
        dist[e] = 0;
    }
    for k in 0..nx * ny {
        let (i, j) = (k % nx, k / nx);
        let mut d = dist[k];
        if i > 0 {
            d = d.min(dist[k - 1].saturating_add(5));
        }
        if j > 0 {
            d = d.min(dist[k - nx].saturating_add(5));
            if i > 0 {
                d = d.min(dist[k - nx - 1].saturating_add(7));
            }
            if i + 1 < nx {
                d = d.min(dist[k - nx + 1].saturating_add(7));
            }
        }
        dist[k] = d;
    }
    for k in (0..nx * ny).rev() {
        let (i, j) = (k % nx, k / nx);
        let mut d = dist[k];
        if i + 1 < nx {
            d = d.min(dist[k + 1].saturating_add(5));
        }
        if j + 1 < ny {
            d = d.min(dist[k + nx].saturating_add(5));
            if i + 1 < nx {
                d = d.min(dist[k + nx + 1].saturating_add(7));
            }
            if i > 0 {
                d = d.min(dist[k + nx - 1].saturating_add(7));
            }
        }
        dist[k] = d;
    }
    let targets: Vec<usize> = (0..nx * ny)
        .filter(|&t| dist[t] <= far && !seen[t] && stand[t].is_finite())
        .collect();
    // Where a flight to a cell may leave from, as offsets in cells: first where its flight
    // is at its top over the cell, then farther and nearer.
    let (top_d, most) = (f.reach_u() - 16.0, range - 16.0);
    let mut shares: Vec<f32> = Vec::new();
    for k in [1.0f32, 1.4, 0.7, 1.7, 1.95, 0.4, 0.15] {
        let d = (k * top_d).min(most);
        if !shares.iter().any(|e| (e - d).abs() < SHUT_CELL) {
            shares.push(d);
        }
    }
    let from: Vec<(i64, i64)> = shares
        .iter()
        .flat_map(|&d| {
            (0..16).map(move |h| {
                let (s, c) = (h as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                (
                    (c * d / SHUT_CELL).round() as i64,
                    (s * d / SHUT_CELL).round() as i64,
                )
            })
        })
        .collect();
    let tuck = gm_core::sim::CROUCH_TUCK;
    let chunks: Vec<&[usize]> = targets.chunks(64).collect();
    probe::shared(&chunks, |chunk| {
        let mut got = Vec::new();
        for &t in *chunk {
            let (ti, tj) = ((t % nx) as i64, (t / nx) as i64);
            let mut tries = 0;
            for &(di, dj) in &from {
                let Some(l) = cell(ti + di, tj + dj) else {
                    continue;
                };
                if !seen[l] || !stand[l].is_finite() || beyond(l) {
                    continue;
                }
                let d = SHUT_CELL * ((di * di + dj * dj) as f32).sqrt();
                if d > range || stand[t] - stand[l] > f.height_at(d) + tuck {
                    continue;
                }
                tries += 1;
                if flies(world, bars, f, (at(l), stand[l]), (at(t), stand[t])) {
                    got.push((l, t));
                    break;
                }
                if tries == FLIGHT_TRIES {
                    break;
                }
            }
        }
        got
    })
    .into_iter()
    .flatten()
    .collect()
}

/// Whether a body whose origin stands at `a` flies to stand at `b`: within the flight's
/// reach up to its top over the place it lands (or as high as that place, the tuck's), on a
/// flight that slows as it rises (a body that runs slower to come over a place at its top);
/// farther, on its falling flight at its whole speed; in six pieces, then down onto it.
/// gm-core's player hull passes along every piece and no bar stands in its way.
fn flies(
    world: &LandWorld,
    bars: &[Bar],
    f: Flight,
    a: ((f32, f32), f32),
    b: ((f32, f32), f32),
) -> bool {
    const PIECES: usize = 6;
    let g = gm_core::movement::MoveVars::QUAKE.gravity;
    let (((ax, ay), za), ((bx, by), zb)) = (a, b);
    let d = (bx - ax).hypot(by - ay);
    let near = d - 16.0 <= f.speed * f.up / g;
    let top = f.apex_u().max(zb - za);
    let over = |s: f32| {
        if near {
            top * s * (2.0 - s)
        } else {
            let t = d * s / f.speed;
            f.up * t - 0.5 * g * t * t
        }
    };
    let mut p = Vec3::new(ax, ay, za);
    for k in 1..=PIECES {
        let s = k as f32 / PIECES as f32;
        let z = if k == PIECES {
            over(s).max(zb - za)
        } else {
            over(s)
        };
        let q = Vec3::new(ax + (bx - ax) * s, ay + (by - ay) * s, za + z);
        if !passes(world, bars, p, q) {
            return false;
        }
        p = q;
    }
    passes(world, bars, p, Vec3::new(bx, by, zb + 1.0))
}

/// A flight of the flood put to gm-core's own mover (review RV16, 5: "the ways it adds go to
/// the mover"): the body at rest where the flight leaves, facing where it lands, jumps with
/// the horizontal speed that brings it over that place at its flight's top (the run before
/// it and the Leap's forward, at most the flight's speed), the Leap's up added in the jump's
/// next frame and the crouch held in the air, at 64 ticks a second for up to 3 s with no
/// other key. Where it comes to stand, if that is past the zone's line by more than half a
/// body pressed against a wall on it (2 m, the barrier shots' own out): the flight is a way
/// out on the mover too.
fn flown_out(world: &LandWorld, zone: &Zone, (a, b): (Vec3, Vec3), f: Flight) -> Option<Vec3> {
    const HZ: u32 = 64;
    let dt = 1.0 / HZ as f32;
    let d = (b - a).truncate();
    let dir = d.normalize_or_zero().extend(0.0);
    let v = (d.length() * gm_core::movement::MoveVars::QUAKE.gravity / f.up).min(f.speed);
    let yaw = d.y.atan2(d.x).to_degrees();
    let mut m = Mover::new(a + Vec3::Z * 0.031_25, yaw);
    gm_core::movement::categorize_position(world, &mut m.mv);
    if !m.mv.on_ground {
        return None;
    }
    let jump = probe::Keys {
        yaw,
        jump: true,
        ..probe::Keys::default()
    };
    probe::tick(world, &mut m, jump, dt);
    if m.mv.on_ground {
        return None;
    }
    // The Leap in the jump's next frame: its forward and the run before it make `v`.
    m.mv.velocity = dir * v + Vec3::Z * (m.mv.velocity.z + probe::LEAP_UP);
    let tucked = probe::Keys {
        yaw,
        crouch: true,
        ..probe::Keys::default()
    };
    for _ in 0..3 * HZ {
        probe::tick(world, &mut m, tucked, dt);
        if m.mv.on_ground {
            break;
        }
    }
    let p = m.mv.origin;
    (m.mv.on_ground && !zone.holds(p.x, p.y) && zone.distance(p.x, p.y) > 64.0).then_some(p)
}

/// Whether gm-core's player hull passes from `p` to `q`, and no bar stands in its way (looked
/// at every 16 units).
fn passes(world: &LandWorld, bars: &[Bar], p: Vec3, q: Vec3) -> bool {
    let t = world.trace(Hull::Player, p, q);
    if t.start_solid || t.all_solid || t.fraction < 1.0 {
        return false;
    }
    let steps = ((q - p).length() / 16.0).ceil().max(1.0) as usize;
    !(0..=steps).any(|k| {
        let c = p.lerp(q, k as f32 / steps as f32);
        bars.iter().any(|bar| bar.bars(c.x, c.y, c.z))
    })
}

/// Every spawn and the start a place where a body stands: its body put there is in nothing,
/// comes to rest on a floor within 48 units under it (gm-core's own movement, 2 s) and rests
/// on or beside a triangle the flood reached; every sign post, sign and goal on a reached
/// cell or beside one.
pub fn places(places: &[Entity], world: &LandWorld, flood: &Flood, r: &mut Report) {
    let reached_by = |x: f32, y: f32| {
        let s = flood.mesh.spacing;
        let (ci, cj) = ((x / s).floor() as i64, (y / s).floor() as i64);
        (-1..=1).any(|a| {
            (-1..=1).any(|b| flood.seen(ci + a, cj + b, false) || flood.seen(ci + a, cj + b, true))
        })
    };
    let (mut checked, mut bodies, mut missed) = (0, 0, Vec::new());
    for e in places {
        let class = e.classname();
        let post = class == "gm_prop" && e.get("model") == Some("sign_post");
        let body = ["gm_spawn", "info_player_start"].contains(&class);
        if !(post || body || ["gm_sign", "gm_goal"].contains(&class)) {
            continue;
        }
        let Some(o) = e.origin() else { continue };
        checked += 1;
        let what = format!("{class} at {} {} {}", o.x, o.y, o.z);
        if body {
            bodies += 1;
            match probe::rest(world, o) {
                Err(why) => missed.push(format!("{what}: {why}")),
                Ok(at) if !reached_by(at.x, at.y) => missed.push(format!(
                    "{what}: its body comes to rest at ({:.0}, {:.0}, {:.0}), where no body walks \
                     from the fork",
                    at.x, at.y, at.z
                )),
                Ok(_) => {}
            }
        } else if !reached_by(o.x, o.y) {
            missed.push(format!("{what}: no body walks from the fork to it"));
        }
    }
    r.say(format!(
        "places: {} of {checked} spawns, the start, posts, signs and goals stand where a body \
         walks from the fork ({bodies} spawns and the start each a body put at its place that \
         stands clear and comes to rest on reached ground)",
        checked - missed.len()
    ));
    for m in missed {
        r.fault(format!("places: the {m}"));
    }
}

/// Every barrier by the mover (`probe::faces`, `probe::shots`): a run-up, a jump and a crouch,
/// and a jump with the Leap in its next frame (G19), at every side of every solid that closes
/// a zone, from ground the flood reaches, and walks
/// into its joints, at 64 and 20 ticks a second; no body leaves the pair or goes deep into
/// the other zone away from the North Gate. What each side's top stands over the ground
/// within 12 m of it is said beside (the architect's rule: 96 units).
#[cfg_attr(not(test), allow(dead_code))]
pub fn barriers(
    view: &View,
    world: &LandWorld,
    flood: &Flood,
    keep: impl Fn(&probe::Face) -> bool,
    r: &mut Report,
) {
    barriers_gated(view, world, flood, keep, &[], r)
}

/// `barriers`, a body that crosses into another zone within an open gateway's box (units)
/// going through it, as through a piece.
pub fn barriers_gated(
    view: &View,
    world: &LandWorld,
    flood: &Flood,
    keep: impl Fn(&probe::Face) -> bool,
    gates: &[[f64; 4]],
    r: &mut Report,
) {
    let t0 = std::time::Instant::now();
    let lines = Lines::new(world.zones());
    let faces: Vec<probe::Face> = probe::faces(world, &lines, flood)
        .into_iter()
        .filter(|f| keep(f))
        .collect();
    let keys: Vec<&str> = view
        .manifest
        .palette
        .iter()
        .map(|p| p.key.as_str())
        .collect();
    let mut paint: BTreeMap<&Solid, &str> = BTreeMap::new();
    for (_, d, _) in &view.tiles {
        for (k, s) in d.solids.iter().enumerate() {
            let key = d
                .looks
                .get(k)
                .and_then(|l| keys.get(usize::from(l.walls)))
                .copied()
                .unwrap_or("?");
            paint.entry(s).or_insert(key);
        }
    }
    let g = probe::Ground {
        w: world,
        lines: &lines,
        flood,
        gates,
    };
    let jobs: Vec<(usize, u32)> = (0..faces.len())
        .flat_map(|k| probe::RATES.map(|rate| (k, rate)))
        .collect();
    // The valley's ways out hold a body leaving it only (G22, the architect's decision (A)
    // of 2026-12-27): whoever stands outside its pass walls and field walls is bound and
    // walks in through the Narrows' gate at will, so a shot that comes down in the valley
    // from another zone is no fault. Every other barrier of every zone keeps both ways.
    let valley = view
        .manifest
        .zones
        .iter()
        .position(|z| z.key == "monastery_valley");
    let into_valley = std::sync::atomic::AtomicUsize::new(0);
    let tallies = probe::shared(&jobs, |&(k, rate)| {
        let f = &faces[k];
        let mut t = probe::Tally::default();
        for s in probe::shots(f, rate) {
            let mut end = probe::shoot(&g, f, &s, rate);
            if let (probe::End::Other(_, q), Some(v)) = (&end, valley)
                && f.zone != v
                && lines.zone(f64::from(q.x), f64::from(q.y)) == Some(v)
            {
                into_valley.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                end = probe::End::Held;
            }
            match end {
                probe::End::Unfair => continue,
                probe::End::Held => {}
                probe::End::Pocket(..) => t.pockets += 1,
                probe::End::Out(..) => t.out += 1,
                probe::End::Other(..) => t.other += 1,
            }
            t.fair += 1;
            if t.first.is_none() && matches!(end, probe::End::Out(..) | probe::End::Other(..)) {
                t.first = Some((s, rate, end));
            }
        }
        t
    });
    let ruled = faces.iter().filter(|f| f.over >= probe::CLEAR_U).count();
    let least = faces
        .iter()
        .min_by(|a, b| a.over.total_cmp(&b.over))
        .map(|f| (f.over, f.a, f.b));
    let (mut fair, mut out, mut other, mut pockets) = ([0u64; 2], [0u64; 2], [0u64; 2], [0u64; 2]);
    let mut crossed: Vec<(usize, &probe::Tally)> = Vec::new();
    for (&(k, rate), t) in jobs.iter().zip(&tallies) {
        let i = usize::from(rate != probe::RATES[0]);
        fair[i] += u64::from(t.fair);
        out[i] += u64::from(t.out);
        other[i] += u64::from(t.other);
        pockets[i] += u64::from(t.pockets);
        if t.out + t.other > 0 {
            crossed.push((k, t));
        }
    }
    let solids: BTreeSet<usize> = faces.iter().map(|f| f.solid).collect();
    r.say(format!(
        "barriers: {} sides of {} solids close a zone; {ruled} of them stand {} u or more over \
         the ground the flood reaches within 12 m of them{}",
        faces.len(),
        solids.len(),
        probe::CLEAR_U,
        least.map_or(String::new(), |(over, a, b)| format!(
            ", the least {over:.0} u at ({:.0}, {:.0} m)",
            (a[0] + b[0]) / 64.0,
            (a[1] + b[1]) / 64.0
        ))
    ));
    for (i, rate) in probe::RATES.iter().enumerate() {
        r.say(format!(
            "barriers: at {rate} ticks a second (a body's feet {:.1} u over the floor it jumps \
             from, crouched) {} shots from reached ground, {} out of the pair, {} deep into the \
             other zone away from the gate; {} came down past a line where the flood does not \
             reach and walked no farther than 12 m past it (the river before a water gate's \
             grille)",
            probe::jump_height(*rate),
            fair[i],
            out[i],
            other[i],
            pockets[i]
        ));
    }
    if valley.is_some() {
        r.say(format!(
            "barriers: {} shots came down in the valley from another zone over its ways out \
             (no fault: they hold a body leaving it, the architect's decision (A))",
            into_valley.load(std::sync::atomic::Ordering::Relaxed)
        ));
    }
    for (k, t) in crossed {
        let f = &faces[k];
        let s = &world.solids()[f.solid];
        let Some((shot, rate, end)) = t.first else {
            continue;
        };
        let (how, at) = match end {
            probe::End::Out(by, at) => (format!("{by:.0} u out of the pair"), at),
            probe::End::Other(by, at) => (format!("{by:.0} u into the other zone"), at),
            _ => continue,
        };
        let mid = [(f.a[0] + f.b[0]) / 64.0, (f.a[1] + f.b[1]) / 64.0];
        r.fault(format!(
            "barriers: a body crosses the {} solid's side at ({:.0}, {:.0} m), its top at {:.0} \
             u, {:.0} u over the ground within 12 m: {} of {} shots at {rate} ticks a second \
             leave the pair or its zone; the first, {}, ends {how} at ({:.0}, {:.0} m)",
            paint.get(s).copied().unwrap_or("?"),
            mid[0],
            mid[1],
            f.top,
            f.over,
            t.out + t.other,
            t.fair,
            shot_text(&shot),
            at.x / 32.0,
            at.y / 32.0
        ));
    }
    r.say(format!(
        "barriers: {:.1} s on {} threads",
        t0.elapsed().as_secs_f64(),
        std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(8)
    ));
}

/// A shot in words.
fn shot_text(s: &probe::Shot) -> String {
    let at = format!(
        "at {:.0}% along, {:+.0} degrees off square",
        s.t * 100.0,
        s.angle
    );
    let leap = if s.leap { " and the Leap" } else { "" };
    let run = if s.hasted {
        "a hasted run-up"
    } else {
        "a run-up"
    };
    match (s.launch, s.crouch) {
        (None, None) => format!("a walk {at}"),
        (None, Some(_)) => format!("a crouched walk {at}"),
        (Some(l), None) => format!("{run} and a jump{leap} {l:.0} u before the side {at}"),
        (Some(l), Some(k)) => format!(
            "{run}, a jump{leap} {l:.0} u before the side and a crouch {k} ticks into the air \
             {at}"
        ),
    }
}

/// The body that walks out of a water: standing, its feet a step over the ground (no jump,
/// no crouch).
const WALKER: [(Hull, f32); 1] = [(Hull::Player, 18.0)];
/// How many rings of triangles round a water's reached bed are looked at for its banks.
const BANK_RINGS: usize = 6;

/// What the water check found of one water (or of the reaches of one line).
#[derive(Default, Debug)]
pub struct WaterTally {
    /// Its bed's triangles the flood reached (no solid over them).
    pub wet: usize,
    /// How many of them a body walked out of, at 64 and at 20 ticks a second.
    pub out: [usize; 2],
    /// Dry triangles round it that are no floor.
    pub steep_banks: usize,
    pub longest_m: f32,
    pub slowest_s: f32,
    /// Bed triangles with no way of open steps out, walked straight.
    pub straight: usize,
    pub stuck: Vec<String>,
}

/// From every triangle of a water's bed the flood reached a body walks out (the architect's
/// answer 4 of 2026-12-25, after TW3: the order's water is waded, its banks walked up): a
/// triangle is of a water's bed when its middle lies under the level of a water whose outline
/// holds it; from each the way out is the fewest steps over reached triangles, each step open
/// to a body that walks (`WALKER`), to a reached triangle out of the water, and gm-core's own
/// movement (`keys_move`, no jump, no crouch) walks a body set on the bed's triangle along
/// it, steered a step and a half ahead, at 64 and at 20 ticks a second (and where that
/// fails, straight in 16 headings for 6 s): it is out when it stands over a dry triangle
/// of the land a body walks back from to where the flood began (flooded back from there by
/// the walker's own steps: a kerb stepped over going in and not coming out keeps the
/// ground it encloses out of that land) within its time (3 s and a second for every 250
/// units of the way). Not of a bed: a triangle where a body set on it is in a solid (it
/// stands on the solid's top: a weir's sill, a pier). The banks' triangles that are no floor (within `BANK_RINGS` rings of a
/// reached bed) are counted: a table's wall or a cliff, never the way out.
pub fn waters(world: &LandWorld, flood: &Flood, r: &mut Report) -> BTreeMap<String, WaterTally> {
    use gm_core::movement::{MoveInput, MoveVars, PlayerState};
    use gm_core::sim::keys_move;
    use std::collections::{HashMap, HashSet, VecDeque};
    let t0 = std::time::Instant::now();
    let waters = world.waters();
    let s = flood.mesh.spacing;
    let boxes: Vec<[f32; 4]> = waters
        .iter()
        .map(|w| {
            let mut b = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
            for p in &w.outline {
                b[0] = b[0].min(p[0] as f32);
                b[1] = b[1].max(p[0] as f32);
                b[2] = b[2].min(p[1] as f32);
                b[3] = b[3].max(p[1] as f32);
            }
            b
        })
        .collect();
    // The water a triangle's middle lies under (the highest that holds it and stands over it).
    let under = |t: Tri| -> Option<usize> {
        let m = flood.middle(t.0, t.1, t.2);
        let mut best: Option<usize> = None;
        for (k, w) in waters.iter().enumerate() {
            let b = boxes[k];
            if m.x < b[0] || m.x > b[1] || m.y < b[2] || m.y > b[3] {
                continue;
            }
            let lv = w.level_units();
            if m.z < lv && best.is_none_or(|e| waters[e].level_units() < lv) && w.holds(m.x, m.y) {
                best = Some(k);
            }
        }
        best
    };
    // The reached beds, water by water's box (and every reached triangle under a water, a
    // solid over it or not, where the banks' rings begin).
    let mut bed: HashMap<Tri, usize> = HashMap::new();
    let mut wet: HashMap<Tri, usize> = HashMap::new();
    for b in &boxes {
        let (c0, c1) = ((b[0] / s).floor() as i64, (b[1] / s).floor() as i64);
        let (r0, r1) = ((b[2] / s).floor() as i64, (b[3] / s).floor() as i64);
        for cj in r0.max(flood.r0)..=r1.min(flood.r1 - 1) {
            for ci in c0.max(flood.c0)..=c1.min(flood.c1 - 1) {
                for up in [false, true] {
                    let t = (ci, cj, up);
                    if wet.contains_key(&t) || !flood.reached_triangle(t) {
                        continue;
                    }
                    if let Some(k) = under(t) {
                        wet.insert(t, k);
                        // Not where a solid stands (a weir's sill, a pier): a body stands on
                        // its top, not on the bed under it.
                        let m = flood.middle(t.0, t.1, t.2);
                        let g = probe::feet_ground(world, m.x, m.y).unwrap_or(m.z);
                        let body = Vec3::new(m.x, m.y, g + 24.031_25);
                        if world.point_contents(Hull::Player, body) != Contents::Solid {
                            bed.insert(t, k);
                        }
                    }
                }
            }
        }
    }
    // The banks: the rings round the beds, each triangle wet or dry, with its ring.
    let mut near: HashMap<Tri, (bool, usize)> = wet.keys().map(|t| (*t, (true, 0))).collect();
    let mut ring: Vec<Tri> = wet.keys().copied().collect();
    for k in 1..=BANK_RINGS {
        let mut next = Vec::new();
        for t in &ring {
            for n in flood.neighbours(t.0, t.1, t.2) {
                if !flood.on_land(n.0, n.1) || near.contains_key(&n) {
                    continue;
                }
                near.insert(n, (under(n).is_some(), k));
                next.push(n);
            }
        }
        ring = next;
    }
    // The land a body walks back from: the reached triangles from which steps open to a
    // body that walks lead to where the flood began (flooded back from there, each step
    // asked from the far triangle into the near one). A kerb a body steps over going in and
    // not coming out keeps what it encloses out of it.
    let mut home = vec![false; flood.seen.len()];
    let mut stack = vec![flood.start];
    home[flood.id(flood.start.0, flood.start.1, flood.start.2)] = true;
    while let Some(t) = stack.pop() {
        for step in Flood::across(t.0, t.1, t.2) {
            let n = (step.2, step.3, step.4);
            if !flood.reached_triangle(n) || home[flood.id(n.0, n.1, n.2)] {
                continue;
            }
            let back = Flood::across(n.0, n.1, n.2)
                .into_iter()
                .find(|b| (b.2, b.3, b.4) == t)
                .expect("a neighbour's neighbour");
            if flood.walkable(n.0, n.1, n.2) && flood.open(world, &WALKER, n, back) {
                home[flood.id(n.0, n.1, n.2)] = true;
                stack.push(n);
            }
        }
    }
    let is_home = |t: Tri| flood.on_land(t.0, t.1) && home[flood.id(t.0, t.1, t.2)];
    // The way out: from the reached dry triangles a bed's triangle walks into, back over the
    // bed's triangles that walk into those.
    let mut to: HashMap<Tri, Tri> = HashMap::new();
    let mut q = VecDeque::new();
    let mut beds: Vec<Tri> = bed.keys().copied().collect();
    beds.sort_unstable();
    for &t in &beds {
        for step in Flood::across(t.0, t.1, t.2) {
            let n = (step.2, step.3, step.4);
            if near.get(&n).is_some_and(|(wet, _)| !wet)
                && is_home(n)
                && flood.open(world, &WALKER, t, step)
                && !to.contains_key(&t)
            {
                to.insert(t, n);
                q.push_back(t);
            }
        }
    }
    while let Some(t) = q.pop_front() {
        for step in Flood::across(t.0, t.1, t.2) {
            let n = (step.2, step.3, step.4);
            if !bed.contains_key(&n) || to.contains_key(&n) {
                continue;
            }
            // The step back, from `n` into `t`.
            let back = Flood::across(n.0, n.1, n.2)
                .into_iter()
                .find(|b| (b.2, b.3, b.4) == t)
                .expect("a neighbour's neighbour");
            if flood.open(world, &WALKER, n, back) {
                to.insert(n, t);
                q.push_back(n);
            }
        }
    }
    // Walk each out with gm-core's own movement: along its way, else straight in one of 16
    // headings (a body steps onto a sill and down beyond it, where the steps of triangles
    // see no way).
    // Out: on a dry triangle of that land, and over it (nothing between the body and the
    // triangle's middle: a body pressed against a kerb's inner face may stand on the edge of
    // a triangle whose middle lies beyond the kerb).
    let out_at = |p: Vec3| {
        let tri = flood.triangle(p.x, p.y);
        let dry = match near.get(&tri) {
            Some((wet, _)) => !wet,
            None => under(tri).is_none(),
        };
        if !dry || !is_home(tri) {
            return false;
        }
        let m = flood.middle(tri.0, tri.1, tri.2);
        let tr = world.trace(Hull::Player, p + Vec3::Z * 18.0, m + Vec3::Z * 42.0);
        !tr.start_solid && tr.fraction >= 1.0
    };
    let walk = |p0: Vec3, path: &[Vec3], yaw: Option<f32>, hz: f32| -> Result<f32, Vec3> {
        let dt = 1.0 / hz;
        let g = probe::feet_ground(world, p0.x, p0.y).unwrap_or(p0.z);
        let mut st = PlayerState::new(Vec3::new(p0.x, p0.y, g + 24.031_25));
        let len: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
        let limit = if yaw.is_some() {
            6.0
        } else {
            3.0 + len / 250.0
        };
        let (mut k, mut time) = (1.min(path.len().saturating_sub(1)), 0.0f32);
        while time < limit {
            let p = st.origin.truncate();
            let yaw = match yaw {
                Some(y) => y,
                None => {
                    while k + 1 < path.len() && p.distance(path[k].truncate()) < 48.0 {
                        k += 1;
                    }
                    let aim = path[k].truncate() - p;
                    aim.y.atan2(aim.x).to_degrees()
                }
            };
            let input = MoveInput {
                yaw,
                forward: 1.0,
                ..Default::default()
            };
            keys_move(world, &MoveVars::QUAKE, &mut st, &input, dt);
            time += dt;
            if st.on_ground && out_at(st.origin) {
                return Ok(time);
            }
        }
        Err(st.origin)
    };
    let found = probe::shared(&beds, |t| {
        let start = flood.middle(t.0, t.1, t.2);
        let mut path = vec![start];
        let mut c = *t;
        let mut steps = 0;
        while let Some(n) = to.get(&c) {
            path.push(flood.middle(n.0, n.1, n.2));
            c = *n;
            steps += 1;
            if !bed.contains_key(&c) || steps > 100_000 {
                break;
            }
        }
        let len: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
        let times = probe::RATES.map(|rate| {
            let hz = rate as f32;
            let along = if path.len() >= 2 {
                walk(start, &path, None, hz)
            } else {
                Err(start)
            };
            along.or_else(|end| {
                (0..16)
                    .find_map(|h| walk(start, &[], Some(h as f32 * 22.5), hz).ok())
                    .ok_or(end)
            })
        });
        (path.len() >= 2, len, times)
    });
    // By water: a line's reaches together (`river.03` of `river`), the others by key.
    let family = |k: usize| {
        let key = &waters[k].key;
        let parts: Vec<&str> = key.split('.').collect();
        let n = parts
            .iter()
            .position(|p| p.starts_with(|c: char| c.is_ascii_digit()))
            .unwrap_or(parts.len());
        parts[..n.max(1)].join(".")
    };
    let mut by: BTreeMap<String, WaterTally> = BTreeMap::new();
    for (t, f) in beds.iter().zip(&found) {
        let k = bed[t];
        let e = by.entry(family(k)).or_default();
        e.wet += 1;
        let m = flood.middle(t.0, t.1, t.2);
        let at = format!(
            "{} at ({:.1}, {:.1} m), {:.2} m under its level",
            waters[k].key,
            m.x / 32.0,
            m.y / 32.0,
            (waters[k].level_units() - m.z) / 32.0
        );
        {
            let (way, len, times) = f;
            if !way {
                e.straight += 1;
            }
            {
                for (j, tm) in times.iter().enumerate() {
                    match tm {
                        Ok(x) => {
                            e.out[j] += 1;
                            e.slowest_s = e.slowest_s.max(*x);
                        }
                        Err(end) => e.stuck.push(format!(
                            "{at}: not out at {} ticks a second (along {}, nor straight in 16 \
                             headings), at ({:.1}, {:.1} m) at its time, its feet at {:.2} m",
                            probe::RATES[j],
                            if *way {
                                format!("its way of {:.1} m", len / 32.0)
                            } else {
                                "no way of steps".to_string()
                            },
                            end.x / 32.0,
                            end.y / 32.0,
                            (end.z - 24.0) / 32.0
                        )),
                    }
                }
                e.longest_m = e.longest_m.max(len / 32.0);
            }
        }
    }
    let mut steep: HashSet<Tri> = HashSet::new();
    for (t, (wet, _)) in &near {
        if !wet && !flood.walkable(t.0, t.1, t.2) && !bed.contains_key(t) {
            steep.insert(*t);
        }
    }
    for t in &steep {
        // The water of the nearest bed (by the middles), for the count.
        let m = flood.middle(t.0, t.1, t.2);
        if let Some((_, k)) = beds
            .iter()
            .map(|b| {
                (
                    flood
                        .middle(b.0, b.1, b.2)
                        .truncate()
                        .distance(m.truncate()),
                    bed[b],
                )
            })
            .filter(|(d, _)| *d < (BANK_RINGS as f32 + 1.0) * s)
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            by.entry(family(k)).or_default().steep_banks += 1;
        }
    }
    let parts: Vec<String> = by
        .iter()
        .map(|(k, e)| {
            format!(
                "{k} {} triangles, out {} and {} ({} of them with no way of steps, walked \
                 straight), the longest way {:.1} m, the slowest {:.1} s, {} bank triangles no \
                 floor",
                e.wet, e.out[0], e.out[1], e.straight, e.longest_m, e.slowest_s, e.steep_banks
            )
        })
        .collect();
    r.say(format!(
        "waters: from every reached triangle of a water's bed a body walks out (gm-core's own \
         movement, no jump, at 64 and 20 ticks a second): {}; {:.1} s",
        parts.join("; "),
        t0.elapsed().as_secs_f64()
    ));
    let stuck: Vec<&String> = by.values().flat_map(|e| &e.stuck).collect();
    for e in by.values() {
        for s in e.stuck.iter().take(12) {
            r.say(format!("waters: {s}"));
        }
    }
    if !stuck.is_empty() {
        r.fault(format!(
            "waters: {} times a body on a water's bed does not walk out, first {}",
            stuck.len(),
            stuck
                .iter()
                .take(6)
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    by
}

/// The roads' grades where they are built (W5 2.4, `diag.mjs` 5): along each road's line,
/// between its samples more than 3 m apart, on the land's ground; at least two cells inside
/// Quarry Hills, the road to the West Pass two cells short of the test's edge. (Where a road
/// meets the zone's line its cell holds formed and unformed nodes: W5's own `diag.mjs`
/// finds 20.1% at the West Pass gate and 13.0% past the beck there; its table's grades are
/// the roads' own.)
fn grades(world: &LandWorld, inp: &Inputs, r: &mut Report) -> Result<()> {
    let qh = world
        .zones()
        .iter()
        .position(|z| z.key == "quarry_hills")
        .ok_or_else(|| anyhow!("the land has no zone quarry_hills"))?;
    let pass = crossing(&inp.pts("road.qhE")?, &inp.pts("border.qh_mv")?)
        .ok_or_else(|| anyhow!("road.qhE does not cross border.qh_mv"))?;
    let mut said = Vec::new();
    let fork = [-75.0, 2550.0];
    for (id, designed) in GRADES {
        let pts = inp.pts(id)?;
        let s = arcs(&pts);
        let ground = |p: P| {
            world
                .ground_at((p[0] * 32.0) as f32, (p[1] * 32.0) as f32)
                .map(|g| g.height)
        };
        let inside = |p: P| {
            world
                .zone_at((p[0] * 32.0) as f32, (p[1] * 32.0) as f32)
                .is_some_and(|z| z.zone == qh && z.distance > 8.0 * 32.0)
        };
        let (mut steepest, mut at, mut over) = (0.0f64, [0.0, 0.0], 0.0f64);
        for k in 1..pts.len() {
            let (a, b) = (pts[k - 1], pts[k]);
            if !inside(a) || !inside(b) || (id == "road.qhE" && s[k] > pass.1 - 8.0) {
                continue;
            }
            let (Some(za), Some(zb)) = (ground(a), ground(b)) else {
                continue;
            };
            let ds = dist(a, b);
            let g = (f64::from(zb) - f64::from(za)).abs() / 32.0 / ds;
            if ds <= 3.0 {
                continue;
            }
            if g > steepest {
                steepest = g;
                at = b;
            }
            let most = if dist(a, fork) < FORK_M || dist(b, fork) < FORK_M {
                FORK_GRADE
            } else {
                designed
            };
            if g > most + GRADE_MARGIN && g - most > over {
                over = g - most;
                r.fault(format!(
                    "roads: {id} rises {:.1}% at ({:.0}, {:.0} m), where W5 2.4 has {:.1}% at most",
                    g * 100.0,
                    b[0],
                    b[1],
                    most * 100.0
                ));
            }
        }
        said.push(format!(
            "{id} {:.1}% at ({:.0}, {:.0} m)",
            steepest * 100.0,
            at[0],
            at[1]
        ));
    }
    r.say(format!("roads: the steepest grades {}", said.join("; ")));
    Ok(())
}

/// The first build's bridges (docs/WORLD.md 16, 2026-12-26): no ground stands above a deck of
/// `boxes.csv` (the ground under it sampled every half metre over its footprint), so that none
/// shows through it.
pub fn decks(world: &LandWorld, v: &super::valley::Valley, r: &mut Report) -> Result<()> {
    let decks = super::valley::ground::deck_boxes(v)?;
    let mut said = Vec::new();
    for d in &decks {
        let (sn, c) = d.yaw.sin_cos();
        let (mut worst, mut at) = (f64::NEG_INFINITY, [0.0; 2]);
        let n = |h: f64| (2.0 * h).ceil() as i64;
        for a in -n(d.hl)..=n(d.hl) {
            for b in -n(d.hw)..=n(d.hw) {
                let (u, w) = (
                    (a as f64 / 2.0).clamp(-d.hl, d.hl),
                    (b as f64 / 2.0).clamp(-d.hw, d.hw),
                );
                let p = [d.c[0] + u * c - w * sn, d.c[1] + u * sn + w * c];
                let Some(g) = world.ground_at((p[0] * 32.0) as f32, (p[1] * 32.0) as f32) else {
                    continue;
                };
                let over = f64::from(g.height) - d.top * 32.0;
                if over > worst {
                    (worst, at) = (over, p);
                }
            }
        }
        if worst > 0.01 {
            r.fault(format!(
                "bridges: the ground stands {worst:.1} u above the deck at ({:.1}, {:.1} m)",
                at[0], at[1]
            ));
        }
        said.push(format!("{:.1} u", -worst));
    }
    r.say(format!(
        "bridges: {} decks, the ground under each at the highest under its top by {}",
        decks.len(),
        said.join(" and ")
    ));
    Ok(())
}

/// The first build's dressing (docs/WORLD.md 16, `valley::dressing::check`): no thing of it
/// inside a solid that is drawn, on a way, in the water or inside another thing.
pub fn dressing(
    view: &View,
    inp: &Inputs,
    v: &super::valley::Valley,
    table: &crate::scenery::Table,
    r: &mut Report,
) -> Result<()> {
    use super::valley::dressing::{Boxed, Seen, check, model};
    let world = world(view)?;
    let unseen = view
        .manifest
        .palette
        .iter()
        .position(|p| p.key == super::things::UNSEEN)
        .map(|k| k as u8);
    let mut drawn = Vec::new();
    let mut instances = Vec::new();
    for (_, d, _) in &view.tiles {
        for (k, s) in d.solids.iter().enumerate() {
            if !d.looks.get(k).is_some_and(|l| Some(l.walls) == unseen) {
                drawn.push(s.clone());
            }
        }
        instances.extend(d.instances.iter().copied());
    }
    drawn.sort();
    drawn.dedup();
    let seen = Seen {
        models: &view.manifest.models,
        instances,
        props: view
            .places
            .iter()
            .filter(|e| e.classname() == "gm_prop")
            .collect(),
        drawn,
        houses: super::valley::dressing::buildings(v)?
            .into_iter()
            .map(|r| r.model)
            .collect(),
        world: &world,
    };
    // A tree's footprint is its trunk: the pair's by its model's box, the valley's by `[trees]
    // models`' boxes at its rule's scale (the placed one over the model's stored scale: half
    // it, a quarter for an old tree, a sixth for a giant, a bush's and a fern's its own).
    let trees = super::valley::trees::models(v)?;
    let trunks = |key: &str, placed: f64| -> Option<(Vec<Boxed>, f64)> {
        if key == "bo_pine" || key == "bo_tree" {
            let row = model(table, key).ok()?;
            let boxes = row
                .boxes
                .iter()
                .filter(|b| b.solid.blocks())
                .map(|b| (b.mins.map(f64::from), b.maxs.map(f64::from)))
                .collect();
            return Some((boxes, placed));
        }
        let m = trees.iter().find(|m| m.key == key)?;
        let rule = placed / m.stored;
        let boxes = m
            .boxes
            .iter()
            .map(|b| ([b[0], b[2], b[4]], [b[1], b[3], b[5]]))
            .collect();
        Some((boxes, rule))
    };
    let (lines, faults) = check(&seen, inp, v, table, &trunks)?;
    for l in lines {
        r.say(l);
    }
    for f in faults {
        r.fault(f);
    }
    Ok(())
}

/// `gm-tools land check DIR`.
pub fn run(
    dir: &Path,
    inputs: &Path,
    scenery: &Path,
    content: &Path,
    band: Option<f64>,
    every_kit: bool,
    ways: Option<&Path>,
) -> Result<()> {
    let t0 = std::time::Instant::now();

    let inp = Inputs::load(inputs)?;
    // The kits a body moves with, from the content (TB-233): the shut valley's flights.
    let kits = super::kits::read(content)?;
    let asked = super::flights::Asked {
        kits: &kits,
        scan: super::flights::Scan {
            every_kit,
            ..band.map_or(super::flights::Scan::EVERYDAY, super::flights::Scan::long)
        },
        ways,
    };
    let view = View::open(dir).with_context(|| format!("reading the land in {}", dir.display()))?;
    let known = super::creatures(content)?;
    // The first build (docs/WORLD.md 16): the valley's zone; its inputs beside the pair's.
    let keys: Vec<&str> = view.manifest.zones.iter().map(|z| z.key.as_str()).collect();
    let report = if keys.contains(&"lake_country") {
        // A build of the country (docs/WORLD.md 17): the six zones' inputs beside the pair's.
        let open: Vec<&str> = super::six::ZONES
            .iter()
            .filter(|(_, k)| keys.contains(k))
            .map(|(id, _)| *id)
            .collect();
        let six = super::six::Six::load(&inputs.join("../six"), &open)?;
        let mut v = super::valley::Valley::load(&inputs.join("../valley"))?;
        v.narrows_open = true;
        let mut gates = super::valley::open_gateways(&v)?;
        // The City's two water gates: their grilles stand off the City's line (3.6 and 8.2 m),
        // so the river's strip between the line and a grille lies in the outer zone and is
        // reached from the City's side; a body that walks from it into the City crosses no
        // barrier (the grilles are the pair's check's, from the City's side, and W13's rule).
        gates.extend(water_gates(&inp)?);
        let bare = super::six::ZONES
            .iter()
            .filter(|(id, _)| !six.opens(id))
            .map(|(id, _)| {
                inp.zone(id)
                    .map(|z| z.iter().map(|p| [p[0] * 32.0, p[1] * 32.0]).collect())
            })
            .collect::<Result<Vec<Vec<P>>>>()?;
        let corner = inp.pts("border.mv_lc")?[0];
        let country = Country {
            waist_u: six.f64(&["water", "waist_u"])? as f32,
            bare,
            tip: [corner[0] * 32.0, corner[1] * 32.0],
            tip_u: TIP_M * 32.0,
        };
        let want = if open.len() == 1 { &LAKE } else { &COUNTRY };
        let mut report = check_country(&view, &inp, want, &gates, &country);
        match world(&view) {
            Ok(w) => {
                if let Err(e) = decks(&w, &v, &mut report) {
                    report.fault(format!("bridges: {e:#}"));
                }
                if let Err(e) = valley_shut(&view, &w, &inp, &v, &asked, &mut report) {
                    report.fault(format!("the valley shut: {e:#}"));
                }
            }
            Err(e) => report.fault(format!("bridges: {e}")),
        }
        let table = crate::scenery::load(scenery)?;
        if let Err(e) = dressing(&view, &inp, &v, &table, &mut report) {
            report.fault(format!("dressing: {e:#}"));
        }
        report
    } else if keys.contains(&"monastery_valley") {
        let v = super::valley::Valley::load(&inputs.join("../valley"))?;
        let gates = super::valley::open_gateways(&v)?;
        let mut report = check_gated(&view, &inp, &FIRST, &gates);
        match world(&view) {
            Ok(w) => {
                if let Err(e) = decks(&w, &v, &mut report) {
                    report.fault(format!("bridges: {e:#}"));
                }
                if let Err(e) = valley_shut(&view, &w, &inp, &v, &asked, &mut report) {
                    report.fault(format!("the valley shut: {e:#}"));
                }
            }
            Err(e) => report.fault(format!("bridges: {e}")),
        }
        let table = crate::scenery::load(scenery)?;
        if let Err(e) = dressing(&view, &inp, &v, &table, &mut report) {
            report.fault(format!("dressing: {e:#}"));
        }
        report
    } else {
        check(&view, &inp, &PAIR)
    };
    let mut report = report;
    posts(&view.places, &known, &mut report);
    let roads: Vec<u8> = (0..)
        .zip(&view.manifest.palette)
        .filter(|(_, p)| gm_nav::tiles::ROAD_KINDS.contains(&p.key.as_str()))
        .map(|(k, _)| k)
        .collect();
    match world(&view) {
        Ok(w) => camps_clear(&view.places, &w, &roads, &sighted(content)?, &mut report),
        Err(e) => report.fault(format!("camps: {e}")),
    }
    for l in &report.lines {
        println!("land check: {l}");
    }
    println!("land check: {:.1} s", t0.elapsed().as_secs_f64());
    if !report.faults.is_empty() {
        anyhow::bail!(
            "{} things are wrong with the land in {}",
            report.faults.len(),
            dir.display()
        );
    }
    Ok(())
}

/// Every post's creature is one the content has (`creatures.toml`): a zone refuses a land
/// whose post names another.
pub fn posts(places: &[Entity], known: &[String], r: &mut Report) {
    let posts: Vec<&Entity> = places
        .iter()
        .filter(|e| e.classname() == "gm_creature")
        .collect();
    let unknown: Vec<String> = posts
        .iter()
        .filter_map(|e| e.get("creature"))
        .filter(|c| !known.iter().any(|k| k == c))
        .map(str::to_string)
        .collect();
    if unknown.is_empty() {
        r.say(format!(
            "posts: {} posts, every creature one the content has",
            posts.len()
        ));
    } else {
        r.fault(format!(
            "posts: {} of {} posts name a creature the content does not have: {}",
            unknown.len(),
            posts.len(),
            unknown.join(", ")
        ));
    }
}

/// How far past a camp's leash a traveller's places stand clear of it (study W6 5.3: a creature
/// chases no farther than its leash less 256 units; a party is out of a fight beyond its leash
/// and 256 units of the camp's middle).
pub const CAMP_CLEAR: f32 = 256.0;

/// The creatures that come for whoever they see (a sight above none: not a dummy, a person or a
/// Sparring Master, who fight only who strikes them): key, sight and leash, from the content.
pub fn sighted(content: &Path) -> Result<Vec<(String, f32, f32)>> {
    let path = content.join("creatures.toml");
    let t: toml::Table = std::fs::read_to_string(&path)
        .with_context(|| format!("reading {}", path.display()))?
        .parse()
        .with_context(|| format!("parsing {}", path.display()))?;
    let num = |c: &toml::Value, k: &str| {
        c.get(k)
            .and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)))
            .unwrap_or(0.0) as f32
    };
    Ok(t.get("creature")
        .and_then(|c| c.as_array())
        .ok_or_else(|| anyhow!("{} has no creatures", path.display()))?
        .iter()
        .filter_map(|c| {
            let key = c.get("key")?.as_str()?.to_string();
            let sight = num(c, "sight");
            (sight > 0.0).then(|| (key, sight, num(c, "leash")))
        })
        .collect())
}

/// The valley's places held clear of its camps (study W6 7, E19; docs/WORLD.md 16): no spawn
/// (a newcomer's, a rest place's, a door's) or goal within the sight of a post of a creature
/// that comes for whoever it sees, or within its camp's leash and [`CAMP_CLEAR`] of the camp's
/// anchor (where the director anchors the encounter: the middle of its posts, which for the one
/// post of a boss alone, the Captain's, is his post); nor any ground of a road's kind (`roads`, the palette's indices). A camp is the posts
/// of one encounter (its name to the first `#`); a goal of the camp's own name is its stage's
/// and stands by it. (That every goal, rest place and spawn is reached on foot from the first
/// spawns is the places' check, above.)
pub fn camps_clear(
    places: &[Entity],
    world: &LandWorld,
    roads: &[u8],
    sighted: &[(String, f32, f32)],
    r: &mut Report,
) {
    struct Camp {
        name: String,
        posts: Vec<(Vec3, f32)>,
        leash: f32,
    }
    let mut camps: Vec<Camp> = Vec::new();
    for p in gm_bsp::creature_posts_in(places) {
        let Some((_, sight, leash)) = sighted.iter().find(|(k, ..)| *k == p.creature) else {
            continue;
        };
        let name = p.encounter.split('#').next().unwrap_or("").to_string();
        match camps.iter_mut().find(|c| c.name == name) {
            Some(c) => {
                c.posts.push((p.origin, *sight));
                c.leash = c.leash.max(*leash);
            }
            None => camps.push(Camp {
                name,
                posts: vec![(p.origin, *sight)],
                leash: *leash,
            }),
        }
    }
    let flat = |a: Vec3, b: Vec3| (a - b).truncate().length();
    // What of a camp a point is within: a post's sight, or the camp's leash and the margin.
    // (A camp of a boss and men would be anchored at the boss by the director and is measured
    // here from the middle: to cure when the first such camp is placed. Today's camps are men
    // alone, or a boss alone.)
    let within = |c: &Camp, at: Vec3| -> Option<String> {
        let n = c.posts.len() as f32;
        let middle = c.posts.iter().map(|(o, _)| *o).sum::<Vec3>() / n;
        if let Some((o, sight)) = c.posts.iter().find(|(o, sight)| flat(*o, at) <= *sight) {
            return Some(format!(
                "{:.0} units from a post (its sight {sight:.0})",
                flat(*o, at)
            ));
        }
        let reach = c.leash + CAMP_CLEAR;
        (flat(middle, at) <= reach).then(|| {
            format!(
                "{:.0} units from the camp's anchor (its leash and {CAMP_CLEAR:.0}: {reach:.0})",
                flat(middle, at)
            )
        })
    };
    let (mut spawns, mut goals, mut faults) = (0, 0, Vec::new());
    for e in places {
        let class = e.classname();
        let spawn = ["gm_spawn", "info_player_start"].contains(&class);
        if !(spawn || class == "gm_goal") {
            continue;
        }
        let Some(at) = e.origin() else { continue };
        let key = e.get("key").unwrap_or("");
        if spawn {
            spawns += 1;
        } else {
            goals += 1;
        }
        for c in camps.iter().filter(|c| spawn || c.name != key) {
            if let Some(how) = within(c, at) {
                faults.push(format!(
                    "{class}{} at {:.0} {:.0}: {how} of the camp {}",
                    if key.is_empty() {
                        String::new()
                    } else {
                        format!(" {key}")
                    },
                    at.x,
                    at.y,
                    c.name
                ));
            }
        }
    }
    // The roads: the ground of every 64 units round each camp, as far as its reach goes.
    let mut road_points = 0;
    for c in &camps {
        let n = c.posts.len() as f32;
        let middle = c.posts.iter().map(|(o, _)| *o).sum::<Vec3>() / n;
        let far = c
            .posts
            .iter()
            .map(|(o, sight)| flat(*o, middle) + sight)
            .fold(c.leash + CAMP_CLEAR, f32::max);
        let steps = (far / 64.0).ceil() as i32;
        let mut first: Option<String> = None;
        for i in -steps..=steps {
            for j in -steps..=steps {
                let (x, y) = (middle.x + i as f32 * 64.0, middle.y + j as f32 * 64.0);
                let Some(g) = world.ground_at(x, y) else {
                    continue;
                };
                if !g.kind.is_some_and(|k| roads.contains(&k)) {
                    continue;
                }
                road_points += 1;
                let at = Vec3::new(x, y, g.height);
                if let (None, Some(how)) = (&first, within(c, at)) {
                    first = Some(format!("a road's ground at {x:.0} {y:.0}: {how}"));
                }
            }
        }
        if let Some(f) = first {
            faults.push(format!("{f} of the camp {}", c.name));
        }
    }
    let posts: usize = camps.iter().map(|c| c.posts.len()).sum();
    r.say(format!(
        "camps: {} camps ({posts} posts of creatures that come for whoever they see); {spawns} \
         spawns, {goals} goals and the roads round them ({road_points} points of a road's ground \
         looked at) clear of each post's sight and each camp's leash and {CAMP_CLEAR:.0} units of \
         its anchor",
        camps.len()
    ));
    for f in faults {
        r.fault(format!("camps: the {f}"));
    }
}

/// Whether a point lies inside a solid's footprint (a convex outline in either turning), by
/// the crossings of a ray to the east.
fn in_footprint(poly: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut c = false;
    let n = poly.len();
    let mut b = n - 1;
    for a in 0..n {
        let ([x1, y1], [x2, y2]) = (poly[a], poly[b]);
        if (y1 > y) != (y2 > y) && x < x1 + (y - y1) * (x2 - x1) / (y2 - y1) {
            c = !c;
        }
        b = a;
    }
    c
}

/// The City's water gates (the pair's `wall.csv`, its two towers each): the box of each pair
/// of towers (units: west, east, south, north).
fn water_gates(inp: &Inputs) -> Result<Vec<[f64; 4]>> {
    let towers: Vec<[f64; 2]> = super::things::table_in(&inp.dir, "wall.csv")?
        .iter()
        .filter(|r| r.get("kind").ok() == Some("water gate tower"))
        .map(|r| Ok([r.num("cx")?, r.num("cy")?]))
        .collect::<Result<_>>()?;
    Ok(towers
        .chunks(2)
        .filter(|t| t.len() == 2)
        .map(|t| {
            [
                t[0][0].min(t[1][0]) - 192.0,
                t[0][0].max(t[1][0]) + 192.0,
                t[0][1].min(t[1][1]) - 192.0,
                t[0][1].max(t[1][1]) + 192.0,
            ]
        })
        .collect())
}

#[cfg(test)]
mod camp_tests {
    use super::*;

    /// A level land of one tile with no road, and the places given.
    fn flat() -> LandWorld {
        let tile = Tile::flat([0, 0], 8192, 64, 0).unwrap();
        LandWorld::new(Ground::new(vec![tile]).unwrap(), Vec::new()).unwrap()
    }

    /// A spawn within a post's sight and a goal within its camp's leash are faults; a goal of
    /// the camp's own name, a spawn beyond both, and a person (no sight) are not.
    #[test]
    fn the_places_stand_clear_of_the_camps() {
        let places = gm_bsp::entity::parse_entities(
            r#"{ "classname" "gm_creature" "creature" "cutthroat" "encounter" "wood" "origin" "4000 4000 40" }
            { "classname" "gm_creature" "creature" "cutthroat" "encounter" "wood#2" "origin" "4100 4000 40" }
            { "classname" "gm_creature" "creature" "smith" "encounter" "smith" "origin" "1000 1000 40" }
            { "classname" "gm_spawn" "origin" "4400 4000 40" }
            { "classname" "gm_spawn" "origin" "1100 1000 40" }
            { "classname" "gm_spawn" "origin" "6000 6000 40" }
            { "classname" "gm_goal" "key" "near" "origin" "4050 4650 40" }
            { "classname" "gm_goal" "key" "wood" "origin" "4050 4100 40" }"#,
        )
        .unwrap();
        let sighted = vec![("cutthroat".to_string(), 520.0, 400.0)];
        let mut r = Report::default();
        camps_clear(&places, &flat(), &[], &sighted, &mut r);
        println!("{:?}\n{:?}", r.lines, r.faults);
        assert_eq!(r.faults.len(), 2, "{:?}", r.faults);
        assert!(
            r.faults[0].contains("gm_spawn at 4400 4000") && r.faults[0].contains("from a post")
        );
        assert!(r.faults[1].contains("gm_goal near") && r.faults[1].contains("camp's anchor"));
        assert!(r.lines[0].starts_with("camps: 1 camps (2 posts"));
    }
}

#[cfg(test)]
mod low_tests {
    use super::*;

    /// Ground of heights `h(x, y)` in quarter units, 128 units between its corners.
    fn land(h: impl Fn(i64, i64) -> i32 + Copy) -> LandWorld {
        let tiles = (-1..=0)
            .flat_map(|x| (-1..=0).map(move |y| [x, y]))
            .map(|at| Tile::from_fn(at, 4096, 128, h).unwrap())
            .collect();
        LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
    }

    /// The mover's word on a low place (review RV15, finding 1): at the point of a pit of
    /// four faces that fall 3 in 2 (56 degrees: no floor) a body is held, by no walk or jump
    /// out; on the same face where it ends on level ground the body slides on and stands.
    #[test]
    fn a_pit_of_faces_holds_a_body_and_a_face_over_a_floor_does_not() {
        let pit = land(|x, y| (6 * x.abs().max(y.abs())).min(4 * 576) as i32);
        match low_place(&pit, 0.0, 0.0) {
            Low::Held(p) => assert!(p.truncate().length() < 64.0 && p.z < 200.0, "{p}"),
            Low::Stood(p) => panic!("it stands at {p}"),
            Low::Out => panic!("it got out"),
        }
        let bank = land(|x, _| (6 * x.max(0)).min(4 * 576) as i32);
        match low_place(&bank, 128.0, 0.0) {
            Low::Stood(p) => assert!(p.x < 16.0 && (p.z - 24.0).abs() < 1.0, "{p}"),
            Low::Held(p) => panic!("held at {p}"),
            Low::Out => panic!("at rest on the face"),
        }
    }
}

#[cfg(test)]
mod shut_tests {
    use super::*;

    fn flood(seeds: usize, reached_inside: usize, standing: usize) -> Shut {
        Shut {
            seeds,
            reached_inside,
            standing,
            ..Shut::default()
        }
    }

    /// Review RV16, 3: what stood for "the valley is shut" was green with gates' rows that
    /// are no gates, with no spawn, and with a flood shut in a pocket. Each is a fault; a
    /// land with no row at all, the valley's two gates, and today's flood are none.
    #[test]
    fn an_empty_proof_of_the_shut_valley_is_a_fault() {
        let whole = flood(140, 6_000_694, 6_085_130);
        assert!(
            shut_faults(0, 0, &whole).is_empty(),
            "no row: the piers stand in"
        );
        assert!(
            shut_faults(2, 2, &whole).is_empty(),
            "the valley's two gates"
        );
        assert!(
            shut_faults(3, 2, &whole).is_empty(),
            "and a gate of another zone's"
        );
        for (rows, of_valley) in [(1, 1), (2, 1), (2, 0)] {
            let faults = shut_faults(rows, of_valley, &whole);
            assert_eq!(
                faults.len(),
                1,
                "{rows} rows, {of_valley} of the valley: {faults:?}"
            );
            assert!(faults[0].contains("two gateways"), "{faults:?}");
        }
        let none = shut_faults(2, 2, &flood(0, 0, 6_085_130));
        assert!(none.len() == 1 && none[0].contains("no spawn"), "{none:?}");
        let pocket = shut_faults(2, 2, &flood(3, 40_000, 6_085_130));
        assert!(
            pocket.len() == 1 && pocket[0].contains("pocket"),
            "{pocket:?}"
        );
        assert!(
            shut_faults(2, 2, &flood(3, 3_042_565, 6_085_130)).is_empty(),
            "half"
        );
    }

    /// A gate whose `inside` names no zone of the land (a misspelling) is a fault; one that
    /// names a zone, and one with no `inside` at all (a bar alone), are none.
    #[test]
    fn a_gate_that_names_no_zone_of_the_land_is_a_fault() {
        let gate = |key: &str, inside: &str| gm_land::gate::Gate {
            key: key.into(),
            bar: gm_core::collide::Aabb::new(Vec3::ZERO, Vec3::ONE),
            needs: String::new(),
            inside: inside.into(),
        };
        let zones = [Zone {
            key: "monastery_valley".into(),
            outline: Vec::new(),
            air: Vec::new(),
        }];
        let gates = [
            gate("narrows", "monastery_valley"),
            gate("pass", "monastery_vally"),
            gate("door", ""),
        ];
        let faults = strange_insides(&gates, &zones);
        assert_eq!(faults.len(), 1, "{faults:?}");
        assert!(
            faults[0].contains("gate pass") && faults[0].contains("monastery_vally"),
            "{faults:?}"
        );
    }

    /// A `gm_gate` row the zone would leave out without a word is a fault of the check, and
    /// so is a seventeenth; a row that is a gate is none.
    #[test]
    fn a_gate_s_row_that_is_no_gate_is_a_fault() {
        let row = |fields: &str| format!("{{\n\"classname\" \"gm_gate\"\n{fields}}}\n");
        let good = row(
            "\"key\" \"narrows\"\n\"inside\" \"monastery_valley\"\n\"origin\" \"0 0 72\"\n\"size\" \"16 256 144\"\n",
        );
        let text = [
            good.clone(),
            row(
                "\"inside\" \"monastery_valley\"\n\"origin\" \"0 0 72\"\n\"size\" \"16 256 144\"\n",
            ),
            row("\"key\" \"pass\"\n\"size\" \"16 256 144\"\n"),
            row("\"key\" \"pass\"\n\"origin\" \"0 0 72\"\n\"size\" \"16 0 144\"\n"),
        ]
        .concat();
        let places = gm_bsp::entity::parse_entities(&text).unwrap();
        let mut r = Report::default();
        gate_rows(&places, &mut r);
        assert_eq!(r.faults.len(), 3, "{:?}", r.faults);
        assert!(
            r.faults[0].contains("row 2") && r.faults[0].contains("no key"),
            "{:?}",
            r.faults
        );
        assert!(
            r.faults[1].contains("row 3") && r.faults[1].contains("no origin"),
            "{:?}",
            r.faults
        );
        assert!(
            r.faults[2].contains("row 4") && r.faults[2].contains("no depth"),
            "{:?}",
            r.faults
        );
        assert_eq!(
            gm_land::gate::gates_in(&places).len(),
            1,
            "the zone takes the one"
        );
        let many = gm_bsp::entity::parse_entities(&good.repeat(17)).unwrap();
        let mut r = Report::default();
        gate_rows(&many, &mut r);
        assert!(
            r.faults.len() == 1 && r.faults[0].contains("17 gm_gate rows"),
            "{:?}",
            r.faults
        );
    }
}

#[cfg(test)]
mod gate_tests {
    use super::*;

    /// Four flat tiles about the origin at height 0, the solids in the one south-east of it,
    /// with `places` (a gate's row).
    fn land(places: &str, solids: Vec<Solid>) -> LandWorld {
        let places = gm_bsp::entity::parse_entities(places).unwrap();
        let tiles = (-1..=0)
            .flat_map(|x| (-1..=0).map(move |y| [x, y]))
            .map(|at| {
                let data = TileData {
                    solids: if at == [0, -1] {
                        solids.clone()
                    } else {
                        Vec::new()
                    },
                    ..Default::default()
                };
                (Tile::flat(at, 8192, 128, 0).unwrap(), data)
            })
            .collect();
        LandWorld::from_parts(Parts {
            tiles,
            places,
            ..Default::default()
        })
        .unwrap()
    }

    /// A gate's row: its bar 16 by 512 units across the road at x 300 from y -856 to -344, on
    /// the ground, `top` units tall.
    fn gate(top: f32) -> String {
        format!(
            r#"{{ "classname" "gm_gate" "key" "pass" "origin" "300 -600 {}" "size" "16 512 {top}" }}"#,
            top / 2.0
        )
    }

    /// Its two piers, 300 units tall, against the bar's ends.
    fn piers() -> Vec<Solid> {
        [-900.0, -300.0]
            .map(|y| gm_land::make::block([300.0, y], [32.0, 44.0], 0.0, 0.0, 300.0).unwrap())
            .to_vec()
    }

    /// TB-125 (review RV16, 6): a gate's bar under its piers' tops is a fault (the tests'
    /// rows were 144 u tall, the valley's piers stand 6,172 and 8,133 u high); one that
    /// reaches them is none, and a bar with no pier at its ends is said, not faulted.
    #[test]
    fn a_gate_s_bar_under_its_piers_tops_is_a_fault_of_the_land() {
        let mut low = Report::default();
        gate_piers(&land(&gate(144.0), piers()), &mut low);
        assert!(
            low.faults
                .iter()
                .any(|f| f.contains("gate pass tops at 144 u, under its pier's top at 300 u")),
            "{:?}",
            low.faults
        );
        let mut high = Report::default();
        gate_piers(&land(&gate(320.0), piers()), &mut high);
        assert!(high.faults.is_empty(), "{:?}", high.faults);
        let mut alone = Report::default();
        gate_piers(&land(&gate(144.0), Vec::new()), &mut alone);
        assert!(alone.faults.is_empty(), "{:?}", alone.faults);
        let said = alone.lines.iter().filter(|l| l.contains("meets no solid"));
        assert_eq!(said.count(), 2, "{:?}", alone.lines);
    }

    /// TB-125 (review RV16, 6): the shut valley's flood bars a body with a gate's bar only
    /// where the bar meets it: not over its top nor under its bottom nor beside it. The box of
    /// a gateway's piers that stands in for a land with no gate's row bars every height.
    #[test]
    fn a_gate_s_bar_bars_the_flood_only_where_it_meets_the_body() {
        let bar = Bar {
            b: [292.0, 308.0, -856.0, -344.0],
            z: Some([0.0, 144.0]),
        };
        // A body on the ground in it (its origin 24 over its feet), and on top of it.
        assert!(bar.bars(300.0, -600.0, 24.0));
        assert!(!bar.bars(300.0, -600.0, 144.0 + 24.0 + 1.0));
        // Beside it, and under a bar that hangs 200 units over the ground.
        assert!(!bar.bars(340.0, -600.0, 24.0));
        let hung = Bar {
            z: Some([200.0, 400.0]),
            ..bar
        };
        assert!(!hung.bars(300.0, -600.0, 24.0));
        let piers = Bar { z: None, ..bar };
        assert!(piers.bars(300.0, -600.0, 10_000.0));
    }

    /// TB-125 (review RV16, 5): the shut valley's flood flies too. A square valley 96 m
    /// across (x 1,024 to 4,096, y -4,096 to -1,024) walled in round its line on flat ground,
    /// a spawn in its middle; in the north wall a gap of 10 m closed by a gate's bar. Walking
    /// never gets out; a jump and the Leap clear a wall or a bar of 150 u (the top of the
    /// flight is 217.6 u, 231.6 tucked) and not one of 300 or 400.
    #[test]
    fn a_jump_and_the_leap_over_a_low_wall_or_bar_leave_the_shut_valley() {
        let zone = Zone {
            key: "monastery_valley".to_string(),
            outline: vec![[1024, -4096], [4096, -4096], [4096, -1024], [1024, -1024]],
            air: Vec::new(),
        };
        let spawns = [Vec3::new(2560.0, -2560.0, 24.0)];
        let flood = |walls: f64, bar: Option<f32>, flight: Option<Flight>| {
            let block = |c: [f64; 2], half: [f64; 2]| {
                gm_land::make::block(c, half, 0.0, 0.0, walls).unwrap()
            };
            let mut solids = vec![
                block([1056.0, -2560.0], [32.0, 1536.0]),
                block([4064.0, -2560.0], [32.0, 1536.0]),
                block([2560.0, -4064.0], [1536.0, 32.0]),
            ];
            if bar.is_some() {
                solids.push(block([1712.0, -1056.0], [688.0, 32.0]));
                solids.push(block([3408.0, -1056.0], [688.0, 32.0]));
            } else {
                solids.push(block([2560.0, -1056.0], [1536.0, 32.0]));
            }
            let bars: Vec<Bar> = bar
                .map(|h| Bar {
                    b: [2400.0, 2720.0, -1088.0, -1024.0],
                    z: Some([0.0, h]),
                })
                .into_iter()
                .collect();
            let world = land("", solids);
            shut_flood(&zone, &spawns, &world, &bars, FLOOR, &[], &[flight])
                .pop()
                .unwrap()
        };
        let walked = flood(150.0, None, None);
        assert_eq!((walked.seeds, walked.out), (1, 0));
        assert_eq!(flood(400.0, Some(150.0), None).out, 0);
        for leap in [Some(Flight::leap()), Some(Flight::leap().whole())] {
            let low = flood(150.0, None, leap);
            assert!(
                low.out > 0 && low.walked.1 == 0 && !low.over.is_empty(),
                "{} out, {} by walking",
                low.out,
                low.walked.1
            );
            assert_eq!(flood(300.0, None, leap).out, 0);
            assert!(flood(400.0, Some(150.0), leap).out > 0);
            assert_eq!(flood(400.0, Some(400.0), leap).out, 0);
        }
    }

    /// TB-125 (the orchestrator's decision of 2026-12-30): the flood within the flight's top
    /// faults; the whole range's is said until `WHOLE_RANGE_FAULTS` is turned (TB-86), then
    /// it faults too. Both sides of the switch.
    #[test]
    fn the_whole_range_s_ways_out_fault_only_once_the_switch_is_turned() {
        let out = |n: usize| Shut {
            out: n,
            places: [((0, 0), n)].into_iter().filter(|_| n > 0).collect(),
            ..Shut::default()
        };
        assert!(flight_faults(&out(0), &out(0), false).is_empty());
        assert!(flight_faults(&out(0), &out(9), false).is_empty());
        assert_eq!(flight_faults(&out(0), &out(9), true).len(), 1);
        assert_eq!(flight_faults(&out(3), &out(9), false).len(), 1);
        assert_eq!(flight_faults(&out(3), &out(9), true).len(), 2);
        let said = flight_faults(&out(0), &out(9), true);
        assert!(said[0].contains("whole range"), "{said:?}");
    }

    /// TB-233: the ways out on gm-core's mover that cross within the held reach are said,
    /// naming the switch, while `MOVER_FAULTS` is off, and are faults when it is turned; none
    /// is neither.
    #[test]
    fn the_mover_s_ways_out_fault_only_when_the_switch_is_turned() {
        const {
            assert!(
                !super::super::flights::MOVER_FAULTS,
                "off until a card turns it"
            )
        };
        let held = vec!["kit 1: 3 ways out".to_string()];
        let said = mover_faults(&held, false);
        assert!(said.len() == 1 && !said[0].1, "{said:?}");
        assert!(
            said[0].0.contains("NOT A FAULT YET") && said[0].0.contains("MOVER_FAULTS"),
            "{said:?}"
        );
        let faults = mover_faults(&held, true);
        assert!(
            faults.len() == 1 && faults[0].1 && faults[0].0 == held[0],
            "{faults:?}"
        );
        assert!(mover_faults(&[], true).is_empty());
    }

    /// The switch-over's first two rows (docs/world/switch-over/NOTES.md, "The test land's
    /// rows"), whose bars top out at 6,100 and 8,000 u, on a built first build: both are under
    /// today's piers (about 6,172 and 8,133 u), as the notes say.
    #[test]
    #[ignore = "needs a built first build: GM_TEST_LAND=DIR, its absolute path"]
    fn the_switch_over_s_first_rows_are_under_today_s_piers() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND");
        let mut view = View::open(Path::new(&dir)).unwrap();
        view.places.extend(
            gm_bsp::entity::parse_entities(concat!(
                r#"{ "classname" "gm_gate" "key" "narrows" "inside" "monastery_valley" "#,
                r#""origin" "83473 48867 5900" "size" "258 42 400" }"#,
                r#"{ "classname" "gm_gate" "key" "pass" "inside" "monastery_valley" "#,
                r#""needs" "spring" "origin" "50464 96003 7800" "size" "32 260 400" }"#,
            ))
            .unwrap(),
        );
        let mut r = Report::default();
        gate_piers(&world(&view).unwrap(), &mut r);
        for l in &r.lines {
            println!("{l}");
        }
        assert_eq!(r.faults.len(), 2, "{:?}", r.lines);
    }
}
