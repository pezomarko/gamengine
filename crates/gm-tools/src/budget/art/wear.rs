//! What a map makes a client fetch of the world's pack (CONTENT.md 4.1): the tiles its
//! texture list names and the scenery models its props and its market stand. The map is read
//! with the parsers the client reads it with (gm-bsp, and gm-model's index); the rules that
//! put them together are the client's, in `world::surface` (crates/gm-client/src/world.rs)
//! and `Scenery::set_map` (crates/gm-client/src/scenery.rs), and are written again here
//! because no other crate can call a program's code. A test holds the stalls to the client's.

use std::collections::{BTreeMap, BTreeSet};

use gm_bsp::Bsp;
use gm_model::worldpack::Pack;

/// The models a map with a market stands without placing them (gm-client `scenery::STALLS`):
/// a keeper opens a stall on a tile of the map's `gm_stall_grid`.
pub const STALLS: [&str; 2] = ["stall", "stall_cart"];

/// What a map makes a client fetch of `world/`, besides the index every client reads first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wears {
    /// Tiles, by their own names.
    pub tiles: BTreeSet<String>,
    /// Scenery models by key, each with whether a phone asks for it too.
    pub models: BTreeMap<String, bool>,
}

impl Wears {
    /// As the client builds the map (`pack`: the index as it reads it, `None` where it has none).
    pub fn of(bsp: &Bsp, pack: Option<&Pack>) -> Wears {
        // `world::surface`, for every texture of the list (not only those a face wears): one
        // whose pixels the map carries is drawn from them; one the index finds, by its name or
        // an older one, is that tile; anything else (a sky, a tool's name, an unknown name)
        // is drawn without a file.
        let tiles = bsp
            .textures
            .iter()
            .filter(|t| t.pixels.is_none())
            .filter_map(|t| pack?.find(&t.name))
            .map(|entry| entry.name.clone())
            .collect();
        // `Scenery::set_map`: every prop's model, and the stalls where the map has a market. A
        // phone draws no dressing (`Reach::PHONE`), so it does not ask for a model that only
        // `tier "detail"` props are of; a stall is never dressing, wherever it stands.
        let mut models: BTreeMap<String, bool> = BTreeMap::new();
        for prop in bsp.props() {
            let stall = STALLS.contains(&prop.model.as_str());
            *models.entry(prop.model).or_default() |= stall || !prop.detail;
        }
        if !bsp.stall_grids().is_empty() {
            for stall in STALLS {
                models.insert(stall.to_owned(), true);
            }
        }
        Wears { tiles, models }
    }
}

/// An index naming `tiles` (files of no size) and `aliases` (an older name, its tile), sorted
/// as `art build` writes it. For the self-test and the tests.
pub fn index(tiles: &[&str], aliases: &[(&str, &str)]) -> Pack {
    use gm_model::worldpack::{Entry, FileRef};
    let mut tiles: Vec<Entry> = tiles
        .iter()
        .map(|name| Entry {
            name: name.to_string(),
            span: 64,
            average: [128; 3],
            files: [FileRef::default(); 4],
        })
        .collect();
    tiles.sort_by(|a, b| a.name.cmp(&b.name));
    let mut aliases: Vec<(String, String)> = aliases
        .iter()
        .map(|(old, tile)| (old.to_string(), tile.to_string()))
        .collect();
    aliases.sort();
    Pack { tiles, aliases }
}

/// A map a client loads: its texture list (a name and whether the map carries its pixels)
/// and its entities, at least `bytes` long. One plane, one node over one leaf and the world
/// model are what a parser asks of a world; the rest is zeros. For the self-test and the
/// tests, which weigh a map by what it wears.
pub fn bsp(textures: &[(&str, bool)], entities: &str, bytes: u64) -> Vec<u8> {
    use gm_bsp::{LUMP_ENTITIES, LUMP_LEAVES, LUMP_MODELS, LUMP_NODES, LUMP_PLANES, LUMP_TEXTURES};
    let le = |values: &[i32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_le_bytes()).collect() };
    let mut entity_lump = entities.as_bytes().to_vec();
    entity_lump.push(0);
    // A plane: the normal (0, 0, 1), the distance 0, its kind (along z).
    let mut plane: Vec<u8> = [0f32, 0.0, 1.0, 0.0]
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    plane.extend(le(&[2]));
    // A BSP29 node: its plane, both children the leaf 0, a box and no faces.
    let mut node = le(&[0]);
    node.extend((-1i16).to_le_bytes());
    node.extend((-1i16).to_le_bytes());
    node.extend([0u8; 16]);
    // The leaf: empty, seen from everywhere.
    let mut leaf = le(&[-1, -1]);
    leaf.extend([0u8; 20]);
    // The world model: its box and origin, hull 0 at the node, no faces.
    let mut model = vec![0u8; 36];
    model.extend(le(&[0, -1, -1, -1, 0, 0, 0]));
    // The textures: a count, an offset each, then each one's header and, where the map
    // carries them, the pixels of a 4 x 4 picture.
    const HEAD: usize = 40;
    const PIXELS: usize = 16;
    let mut at = 4 + 4 * textures.len();
    let mut offsets = Vec::new();
    let mut heads = Vec::new();
    for (name, pixels) in textures {
        offsets.push(at as i32);
        let mut field = [0u8; 16];
        let n = name.len().min(15);
        field[..n].copy_from_slice(&name.as_bytes()[..n]);
        heads.extend(field);
        heads.extend(le(&[4, 4]));
        let first = if *pixels { HEAD as i32 } else { 0 };
        heads.extend(le(&[first, 0, 0, 0]));
        at += HEAD;
        if *pixels {
            heads.extend([7u8; PIXELS]);
            at += PIXELS;
        }
    }
    let mut texture_lump = le(&[textures.len() as i32]);
    texture_lump.extend(le(&offsets));
    texture_lump.extend(heads);
    let mut out = vec![0u8; 4 + gm_bsp::NUM_LUMPS * 8];
    out[..4].copy_from_slice(&29u32.to_le_bytes());
    for (lump, data) in [
        (LUMP_ENTITIES, entity_lump),
        (LUMP_PLANES, plane),
        (LUMP_TEXTURES, texture_lump),
        (LUMP_NODES, node),
        (LUMP_LEAVES, leaf),
        (LUMP_MODELS, model),
    ] {
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
        let (entry, at) = (4 + lump * 8, out.len() as i32);
        out[entry..entry + 8].copy_from_slice(&le(&[at, data.len() as i32]));
        out.extend(data);
    }
    if (out.len() as u64) < bytes {
        out.resize(bytes as usize, 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop(model: &str, detail: bool) -> String {
        let tier = if detail { r#" "tier" "detail""# } else { "" };
        format!(r#"{{ "classname" "gm_prop" "origin" "0 0 0" "model" "{model}"{tier} }}"#)
    }

    /// Each of the client's rules, on a map made for it.
    #[test]
    fn a_map_wears_what_the_client_asks_for() {
        let pack = index(
            &["brick_red", "cobble", "dirt"],
            &[("wall_brick", "brick_red")],
        );
        let textures = [
            // An older name wears its tile, under the tile's own name.
            ("wall_brick", false),
            // A map's own pixels win over the pack: no file is asked for.
            ("cobble", true),
            ("dirt", false),
            // A sky, a tool's name and a name the pack lacks wear no file.
            ("sky_day", false),
            ("clip", false),
            ("nothing", false),
        ];
        let mut entities = vec![r#"{ "classname" "worldspawn" }"#.to_owned()];
        entities.extend([
            prop("barrel", false),
            // A phone asks for a model if any of its props is not dressing...
            prop("sack", true),
            prop("sack", false),
            // ... and not for one only dressing props are of.
            prop("bucket", true),
            prop("bucket", true),
            // A stall is never dressing, even placed as such and without a market.
            prop("stall", true),
        ]);
        let bare = bsp(&textures, &entities.join("\n"), 0);
        let wears = Wears::of(&Bsp::parse(&bare).unwrap(), Some(&pack));
        assert_eq!(
            wears.tiles,
            BTreeSet::from(["brick_red", "dirt"].map(String::from))
        );
        let models = |w: &Wears| -> Vec<(String, bool)> {
            w.models.iter().map(|(k, p)| (k.clone(), *p)).collect()
        };
        let phone = |k: &str, p: bool| (k.to_owned(), p);
        assert_eq!(
            models(&wears),
            [
                phone("barrel", true),
                phone("bucket", false),
                phone("sack", true),
                phone("stall", true),
            ]
        );
        // A market: both stalls, which a phone always asks for.
        entities.push(r#"{ "classname" "gm_stall_grid" "origin" "0 0 0" "cols" "2" }"#.into());
        let market = bsp(&textures, &entities.join("\n"), 4096);
        assert_eq!(market.len(), 4096);
        let wears = Wears::of(&Bsp::parse(&market).unwrap(), Some(&pack));
        assert_eq!(
            models(&wears),
            [
                phone("barrel", true),
                phone("bucket", false),
                phone("sack", true),
                phone("stall", true),
                phone("stall_cart", true),
            ]
        );
        // A client without an index wears no tile; its props are the same.
        let without = Wears::of(&Bsp::parse(&market).unwrap(), None);
        assert!(without.tiles.is_empty());
        assert_eq!(without.models, wears.models);
    }

    /// The stalls are the client's: if gm-client's list changes, this one must (CONTENT.md 4.1).
    #[test]
    fn the_stalls_are_the_clients() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gm-client/src/scenery.rs");
        let source = std::fs::read_to_string(&path).unwrap();
        let line = source
            .lines()
            .find(|l| l.starts_with("pub const STALLS"))
            .expect("gm-client's scenery.rs has `pub const STALLS`: if it moved, follow it here");
        let theirs: Vec<&str> = line
            .split_once('=')
            .unwrap()
            .1
            .split('"')
            .skip(1)
            .step_by(2)
            .collect();
        assert_eq!(theirs, STALLS);
    }
}
