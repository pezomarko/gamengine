//! What the land wears, drawn (WORLD.md 8, "The land wears its tiles"; CONTENT.md 16): the
//! table `assets/content/wear.toml`, compiled in, resolved against a land's palette and the
//! pack's index. For every paint: what a cell of it wears as ground, and what a solid's
//! walls and roof of it wear: a layer of the land's texture array (or none: its flat
//! colour), the units one repeat covers, the tint, the macro, the edge's softness, and the
//! flat colour, which is what the ground wears far off. And the land's rule for open
//! ground, rock and snow.

use gm_content::wear::{Rule, Table, UNITS_PER_METRE, Wear};
use gm_land::land::Paint;
use gm_model::worldpack::Pack;

use crate::world::Surface;

/// The table, read and encoded when the client is built (build.rs): the client decodes
/// it and links no TOML reader.
const TABLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wear.bin"));

/// The most layers the land's array has (`[art] max_zone_textures`, a map's own; `gm-tools
/// content check` holds every land's table to it).
pub const MAX_LAYERS: usize = gm_content::wear::MAX_TILES;
/// Where the ground's tiles begin to fade into its flat colours, and where they are gone,
/// units: 256 and 512 m.
pub const TILES_FROM: f32 = 8192.0;
pub const TILES_TO: f32 = 16384.0;
/// The paints a cell's kind can name: a byte's.
pub const PAINTS: usize = 256;
/// A solid's vertex says "no layer" so (`SolidVertex::paint`'s last byte).
pub const NO_LAYER: u8 = 255;
/// A tint is stored in a byte as this many to the one (two at the most).
pub const TINT_ONE: f32 = 128.0;
/// A macro is read at the level of the land's tiles that has this many texels a side.
const MACRO_TEXELS: u32 = 32;
/// The most wears the steep rule lays over the ground: the rule's rock and the rows' own
/// (a quarry's pale faces, chalk).
pub const STEEPS: usize = 8;
/// A kind whose steep faces keep its own tile (`Worn::steep`).
pub const KEEP: u8 = 255;
/// The slope's noise on where snow is taken off a face, degrees (the designer's 4).
const SNOW_OFF_NOISE_DEG: f32 = 4.0;

/// What a paint wears, resolved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Worn {
    /// The layer of the land's array, or none: the flat colour.
    pub layer: Option<u8>,
    /// The units one repeat covers.
    pub repeat: f32,
    /// Factors on the tile's colour, in linear light.
    pub tint: [f32; 3],
    /// The flat colour, in linear light.
    pub flat: [f32; 3],
    /// The macro's repeat, units (none at 0), and its power.
    pub macro_repeat: f32,
    pub macro_k: f32,
    /// How soft its edge is against another kind.
    pub soft: f32,
    /// The picture a quarter turned.
    pub turn: bool,
    /// Open ground: its own below the rule's line, the high above it.
    pub open: bool,
    /// Laid over the steep: how strongly the rule's bands show on it.
    pub strata: f32,
    /// Wet low down (the rule's `wet`).
    pub wet: bool,
    /// What a cell of it wears in its place (another kind's entry of the table).
    pub under: Option<u8>,
    /// What the steep rule lays over it: the steep table's entry, or `KEEP`.
    pub steep: u8,
}

impl Worn {
    /// A paint drawn as before: its own colour, flat.
    pub fn paint(rgb: [u8; 3]) -> Worn {
        Worn {
            layer: None,
            repeat: 256.0,
            tint: [1.0; 3],
            flat: rgb.map(super::to_light),
            macro_repeat: 0.0,
            macro_k: 1.0,
            soft: 0.12,
            turn: false,
            open: false,
            strata: 1.0,
            wet: false,
            under: None,
            steep: 0,
        }
    }

    /// As land.wgsl's `Wear`.
    fn gpu(&self) -> GpuWear {
        GpuWear {
            tint: [
                self.tint[0],
                self.tint[1],
                self.tint[2],
                self.layer.map_or(-1.0, f32::from),
            ],
            flat: [self.flat[0], self.flat[1], self.flat[2], self.repeat],
            more: [
                if self.layer.is_some() {
                    self.macro_repeat
                } else {
                    0.0
                },
                self.macro_k,
                self.soft,
                f32::from_bits(
                    self.open as u32
                        | (self.wet as u32) << 1
                        | self.under.map_or(0, |u| u32::from(u) + 1) << 8
                        | u32::from(self.steep) << 16,
                ),
            ],
        }
    }

    /// As land.wgsl's `Wear` of the steep table: its strata in the softness's place.
    fn gpu_steep(&self) -> GpuWear {
        let mut g = self.gpu();
        g.more[2] = self.strata;
        g
    }

    /// A solid's vertex's paint: the tint and the layer, or the flat colour and no layer.
    pub fn vertex_paint(&self) -> [u8; 4] {
        match self.layer {
            Some(layer) => {
                let t = self
                    .tint
                    .map(|t| (t * TINT_ONE).round().clamp(0.0, 255.0) as u8);
                [t[0], t[1], t[2], layer]
            }
            None => {
                let c = self.flat.map(super::to_byte);
                [c[0], c[1], c[2], NO_LAYER]
            }
        }
    }
}

/// A wear as land.wgsl takes it (`Wear` there): 48 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuWear {
    /// rgb: the tint; a: the layer, or -1 for none.
    tint: [f32; 4],
    /// rgb: the flat colour, linear; a: the units one repeat covers.
    flat: [f32; 4],
    /// x: the macro's repeat, units (0: none); y: its power; z: the edge's softness (in the
    /// steep table, the strata's strength); w: bits: 1 open ground, 2 wet, 8 to 15 the entry
    /// it wears under the rule plus one, 16 to 23 its steep wear (`KEEP`: its own).
    more: [f32; 4],
}

/// What the land wears, as land.wgsl takes it (`Wears` there).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Block {
    /// Rock: from and to which slope, degrees; the slope's noise, degrees; the strata's
    /// height, units (0: none).
    rock_rule: [f32; 4],
    /// Snow: from and to which height, units; the height's noise, units.
    snow_rule: [f32; 4],
    /// Snow taken off: from and to which slope, degrees; the slope's noise.
    snow_off: [f32; 4],
    /// Open ground: high from and to which height, units; the height's noise, units.
    high_rule: [f32; 4],
    /// x, y: where the tiles begin to fade and where they are gone, units (both 0: no
    /// tile is read); z: the cells a tile's side; w: 1 where tiles are read.
    reach: [f32; 4],
    /// 1 where the land has rock, snow and open ground; w: the level of the land's tiles a
    /// macro is read at.
    rules: [f32; 4],
    /// The wet ground's tint; from and to which height it is wet, units.
    wet: [f32; 4],
    wet_range: [f32; 4],
    snow: GpuWear,
    high: GpuWear,
    /// What the steep rule lays over the ground: 0 the rule's rock, then the rows' own.
    steep: [GpuWear; STEEPS],
    /// By paint, what a cell of it wears.
    ground: [GpuWear; PAINTS],
    /// By layer: the tile's average colour, linear, and its luminance.
    means: [[f32; 4]; MAX_LAYERS],
}

/// The luminance of a colour in linear light.
fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// What a land wears.
#[derive(Clone, Debug)]
pub struct Wears {
    /// The land's tiles, a layer each.
    pub layers: Vec<Surface>,
    /// Each layer's average colour, linear.
    means: Vec<[f32; 3]>,
    /// By paint (`PAINTS` of them; those past the palette wear `super::NO_PAINT`): what a
    /// cell of it wears, and a solid's walls and roof of it.
    pub ground: Vec<Worn>,
    pub walls: Vec<Worn>,
    pub roof: Vec<Worn>,
    /// What open ground wears above its line; the high ground.
    pub high: Option<Worn>,
    pub snow: Option<Worn>,
    /// What the steep rule lays over the ground: the rule's rock first (where the land has
    /// one), then the rows' own.
    pub steep: Vec<Worn>,
    rock: bool,
    pub rule: Rule,
}

impl Wears {
    /// What the land named `land` (its directory's name) wears, by the compiled-in table.
    pub fn of_land(land: &str, palette: &[Paint], pack: Option<&Pack>) -> Wears {
        let table = Table::decode(TABLE).unwrap_or_else(|e| {
            log::warn!("{e}: the land is drawn in its paints");
            Table::default()
        });
        Wears::of(&table, land, palette, pack)
    }

    /// What the land named `land` wears by `table`. A tile the pack does not have (or no
    /// pack) leaves its wear in the paint's own colour.
    pub fn of(table: &Table, land: &str, palette: &[Paint], pack: Option<&Pack>) -> Wears {
        let mut layers: Vec<Surface> = Vec::new();
        let mut means: Vec<[f32; 3]> = Vec::new();
        let mut full = false;
        let mut resolve = |wear: &Wear, paint: [u8; 3]| -> Worn {
            if let Some(c) = wear.colour {
                return Worn::paint(c);
            }
            let Some(name) = &wear.tile else {
                return Worn::paint(paint);
            };
            let Some(entry) = pack.and_then(|p| p.find(name)) else {
                return Worn::paint(paint);
            };
            let layer = match layers
                .iter()
                .position(|l| matches!(l, Surface::Tile { name: n, .. } if *n == entry.name))
            {
                Some(k) => Some(k as u8),
                None if layers.len() < MAX_LAYERS => {
                    layers.push(Surface::Tile {
                        name: entry.name.clone(),
                        average: entry.average,
                    });
                    means.push(entry.average.map(super::to_light));
                    Some(layers.len() as u8 - 1)
                }
                None => {
                    if !full {
                        log::warn!(
                            "the land wears more than {MAX_LAYERS} tiles: {name} and those after it are drawn flat"
                        );
                        full = true;
                    }
                    None
                }
            };
            let mean = entry.average.map(super::to_light);
            Worn {
                layer,
                repeat: wear
                    .metres
                    .map_or(f32::from(entry.span), |m| m * UNITS_PER_METRE),
                tint: wear.tint,
                flat: [0, 1, 2].map(|c| mean[c] * wear.tint[c]),
                macro_repeat: wear.macro_m.map_or(0.0, |m| m * UNITS_PER_METRE),
                macro_k: wear.macro_k,
                soft: wear.soft,
                turn: wear.turn,
                open: false,
                strata: wear.strata,
                wet: false,
                under: None,
                steep: 0,
            }
        };
        let none = Worn::paint(super::NO_PAINT);
        let (mut ground, mut walls, mut roof) =
            (vec![none; PAINTS], vec![none; PAINTS], vec![none; PAINTS]);
        let rule = table.rule_of(land);
        let key_of = |k: usize| palette.get(k).map(|p| p.key.as_str());
        for (k, p) in palette.iter().enumerate().take(PAINTS) {
            ground[k] = match table.ground(&p.key) {
                Some(w) => resolve(w, p.rgb),
                None => Worn::paint(p.rgb),
            };
            ground[k].open = rule.open.contains(&p.key);
            ground[k].wet = rule.wet.contains(&p.key);
        }
        for (k, p) in palette.iter().enumerate().take(PAINTS) {
            (walls[k], roof[k]) = match table.solid(&p.key) {
                Some(s) => (resolve(&s.walls, p.rgb), resolve(&s.roof, p.rgb)),
                None => (Worn::paint(p.rgb), Worn::paint(p.rgb)),
            };
        }
        let mut taken = |key: &Option<String>| {
            let key = key.as_ref()?;
            let paint = palette.iter().find(|p| &p.key == key).map(|p| p.rgb);
            Some(resolve(
                table.ground(key)?,
                paint.unwrap_or(super::NO_PAINT),
            ))
        };
        let high = taken(&rule.high);
        let rock = taken(&rule.rock);
        let snow = taken(&rule.snow);
        // The steep table: the rule's rock, then each row's own steep wear.
        let mut steep: Vec<Worn> = rock.into_iter().collect();
        let mut spare = PAINTS - 2;
        for k in 0..palette.len().min(PAINTS) {
            let Some(row) = key_of(k).and_then(|key| table.ground.iter().find(|g| g.kind == key))
            else {
                continue;
            };
            if row.keep {
                ground[k].steep = KEEP;
            } else if let Some(w) = &row.steep
                && steep.len() < STEEPS
                && !steep.is_empty()
            {
                steep.push(resolve(w, palette[k].rgb));
                ground[k].steep = steep.len() as u8 - 1;
            }
            // What a cell of it wears under the rule: the under kind's entry, or one of the
            // table's spare entries (past the palette) where the land has no such paint.
            if let Some(under) = &row.under {
                let at = palette.iter().position(|p| &p.key == under);
                let entry = match at {
                    Some(at) if at < PAINTS => Some(at),
                    _ if spare > palette.len() => {
                        let w = table.ground(under).map(|w| resolve(w, super::NO_PAINT));
                        w.map(|mut w| {
                            w.open = rule.open.contains(under);
                            ground[spare] = w;
                            spare -= 1;
                            spare + 1
                        })
                    }
                    _ => None,
                };
                ground[k].under = entry.map(|e| e as u8);
            }
        }
        // Open ground is open only where the rule says what it wears above its line.
        if high.is_none() {
            for g in &mut ground {
                g.open = false;
            }
        }
        Wears {
            layers,
            means,
            ground,
            walls,
            roof,
            high,
            snow,
            steep,
            rock: rock.is_some(),
            rule,
        }
    }

    /// The flat colour of a cell of paint `k` whose ground stands at `z` units, linear
    /// (without the noise the pixels have): what it wears under the rule; open ground by
    /// the height; wet ground by its height over the sea.
    pub fn flat_at(&self, k: usize, z: f32) -> [f32; 3] {
        let g = &self.ground[k.min(PAINTS - 1)];
        let d = g.under.map_or(g, |u| &self.ground[u as usize]);
        let smooth = |from: f32, to: f32| {
            let t = ((z - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let mut c = match (d.open, &self.high) {
            (true, Some(high)) => {
                let u = UNITS_PER_METRE;
                let r = &self.rule;
                let t = smooth(r.high_from_m * u, (r.high_from_m + r.high_over_m) * u);
                [0, 1, 2].map(|c| d.flat[c] + (high.flat[c] - d.flat[c]) * t)
            }
            _ => d.flat,
        };
        if g.wet {
            let (r, u) = (&self.rule, UNITS_PER_METRE);
            let t = smooth(r.wet_from_m * u, r.wet_to_m * u);
            for (q, c) in c.iter_mut().enumerate() {
                *c *= r.wet_tint[q] + (1.0 - r.wet_tint[q]) * t;
            }
        }
        c
    }

    /// What the steep rule lays over a cell of paint `k`: an entry of the steep table, or
    /// `KEEP`.
    pub fn steep_of(&self, k: usize) -> u8 {
        self.ground[k.min(PAINTS - 1)].steep
    }

    /// The block land.wgsl reads; `tiles` says whether the tiles are read at all (not on
    /// an adapter that is a CPU), `cells` how many cells a tile has a side, `side` how
    /// many texels a side the land's tiles have (a macro is read at 32 a repeat).
    pub fn block(&self, tiles: bool, cells: u32, side: u32) -> Block {
        let r = &self.rule;
        let u = UNITS_PER_METRE;
        let none = Worn::paint(super::NO_PAINT);
        let mut means = [[0.0; 4]; MAX_LAYERS];
        for (m, mean) in means.iter_mut().zip(&self.means) {
            *m = [mean[0], mean[1], mean[2], luminance(*mean).max(1e-4)];
        }
        let reach = if tiles {
            [TILES_FROM, TILES_TO, cells as f32, 1.0]
        } else {
            [0.0, 0.0, cells as f32, 0.0]
        };
        let open = self.high.is_some();
        let mut steep = [none.gpu_steep(); STEEPS];
        for (g, w) in steep.iter_mut().zip(&self.steep) {
            *g = w.gpu_steep();
        }
        Block {
            rock_rule: [
                r.rock_from_deg,
                r.rock_from_deg + r.rock_over_deg,
                r.rock_noise_deg,
                r.strata_m * u,
            ],
            snow_rule: [
                r.snow_from_m * u,
                (r.snow_from_m + r.snow_over_m) * u,
                r.snow_noise_m * u,
                0.0,
            ],
            snow_off: [
                r.snow_off_from_deg,
                r.snow_off_from_deg + r.snow_off_over_deg,
                SNOW_OFF_NOISE_DEG,
                0.0,
            ],
            high_rule: [
                r.high_from_m * u,
                (r.high_from_m + r.high_over_m) * u,
                r.high_noise_m * u,
                0.0,
            ],
            reach,
            rules: [
                self.rock as u32 as f32,
                self.snow.is_some() as u32 as f32,
                open as u32 as f32,
                (side.max(32) / MACRO_TEXELS).ilog2() as f32,
            ],
            wet: [r.wet_tint[0], r.wet_tint[1], r.wet_tint[2], 0.0],
            wet_range: [r.wet_from_m * u, r.wet_to_m * u, 0.0, 0.0],
            snow: self.snow.unwrap_or(none).gpu(),
            high: self.high.unwrap_or(none).gpu(),
            steep,
            ground: std::array::from_fn(|k| self.ground[k].gpu()),
            means,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::worldpack::{Entry, FileRef};

    fn pack() -> Pack {
        let entry = |name: &str, span, average| Entry {
            name: name.into(),
            span,
            average,
            files: [FileRef::default(); 4],
        };
        Pack {
            tiles: vec![
                entry("meadow", 256, [107, 128, 61]),
                entry("rock", 256, [136, 129, 123]),
                entry("stone_rough", 192, [135, 128, 119]),
            ],
            aliases: Vec::new(),
        }
    }

    fn paint(key: &str, rgb: [u8; 3]) -> Paint {
        Paint {
            key: key.into(),
            rgb,
        }
    }

    #[test]
    fn a_paint_wears_its_rows_tile_and_a_paint_without_a_row_its_own_colour() {
        let table = Table::parse(
            r#"
            [[ground]]
            kind = "bo_grass"
            tile = "meadow"
            metres = 6.0
            tint = [1.0, 0.5, 1.0]
            macro_m = 42.0
            [[ground]]
            kind = "bo_rough"
            tile = "meadow"
            tint = [2.0, 2.0, 2.0]
            [[ground]]
            kind = "bo_rock"
            under = "bo_grass"
            tile = "rock"
            [[ground]]
            kind = "bo_snow"
            colour = [236, 238, 240]
            [[ground]]
            kind = "bo_mud"
            tile = "mud"
            keep = true
            [[ground]]
            kind = "bo_quarry"
            tile = "rock"
            steep = { tile = "rock", tint = [1.25, 1.25, 1.25], strata = 0.5 }
            [[ground]]
            kind = "bo_flats"
            colour = [200, 200, 200]
            [[solid]]
            colour = "bo_stone"
            walls = { tile = "stone_rough", turn = true }
            roof = { tile = "meadow" }
            [rule]
            open = ["bo_grass"]
            high = "bo_rough"
            wet = ["bo_flats"]
            wet_tint = [0.5, 0.5, 0.5]
            wet_from_m = 1.0
            wet_to_m = 2.0
            high_from_m = 400.0
            high_over_m = 50.0
            rock = "bo_rock"
            snow = "bo_snow"
            [[land]]
            name = "first"
            snow_from_m = 700.0
            "#,
        )
        .unwrap();
        let palette = [
            paint("bo_grass", [112, 140, 72]),
            paint("bo_road", [176, 156, 120]),
            paint("bo_stone", [140, 140, 144]),
            paint("bo_mud", [96, 84, 64]),
            paint("bo_rock", [138, 134, 128]),
            paint("bo_quarry", [186, 180, 168]),
            paint("bo_flats", [196, 180, 140]),
        ];
        let w = Wears::of(&table, "first", &palette, Some(&pack()));
        // The grass wears the meadow at 6 m, its flat colour the meadow's mean times the
        // tint, its macro at 42 m; it is open ground.
        let grass = w.ground[0];
        assert_eq!((grass.layer, grass.repeat), (Some(0), 192.0));
        assert_eq!(grass.macro_repeat, 42.0 * 32.0);
        let mean = [107u8, 128, 61].map(super::super::to_light);
        assert!((grass.flat[1] - mean[1] * 0.5).abs() < 1e-6);
        assert!(grass.open && !w.ground[4].open);
        // The generator's rock cell wears the grass under it: its own below the line, the
        // high ground's over it.
        assert_eq!(w.ground[4].under, Some(0));
        assert_eq!(w.flat_at(4, 399.0 * 32.0), grass.flat);
        assert!((w.flat_at(4, 451.0 * 32.0)[0] - mean[0] * 2.0).abs() < 1e-6);
        // The flats are wet low down: half their colour under 1 m, their own from 2 m.
        let flats = w.ground[6].flat;
        assert!((w.flat_at(6, 0.0)[0] - flats[0] * 0.5).abs() < 1e-6);
        assert_eq!(w.flat_at(6, 3.0 * 32.0), flats);
        // A paint without a row, and one whose tile the pack lacks: their own colours.
        assert_eq!(w.ground[1], Worn::paint([176, 156, 120]));
        assert_eq!(w.ground[3].flat, Worn::paint([96, 84, 64]).flat);
        // The steep rule: the rule's rock first, the quarry's pale rock second; the mud
        // keeps its own tile.
        assert_eq!(w.steep.len(), 2);
        assert_eq!((w.steep[0].layer, w.steep[1].layer), (Some(1), Some(1)));
        assert_eq!((w.steep_of(5), w.steep_of(3), w.steep_of(0)), (1, KEEP, 0));
        // A solid's walls and roof; the meadow is one layer however often it is worn; a
        // tile's span is its repeat when the row says none.
        assert_eq!((w.walls[2].layer, w.walls[2].repeat), (Some(2), 192.0));
        assert!(w.walls[2].turn);
        assert_eq!(w.roof[2].layer, Some(0));
        assert_eq!(w.walls[0], Worn::paint([112, 140, 72]));
        assert_eq!(w.layers.len(), 3);
        // Snow is a flat colour; the land's own snow line.
        assert_eq!(w.snow.unwrap(), Worn::paint([236, 238, 240]));
        let block = w.block(true, 64, 512);
        assert_eq!(block.snow_rule[0], 700.0 * 32.0);
        assert_eq!(block.high_rule[..2], [400.0 * 32.0, 450.0 * 32.0]);
        assert_eq!(block.rules, [1.0, 1.0, 1.0, 4.0]);
        assert_eq!(block.ground[0].tint[3], 0.0);
        assert_eq!(block.ground[1].tint[3], -1.0);
        assert_eq!(block.steep[1].more[2], 0.5);
        assert_eq!(block.wet_range[..2], [32.0, 64.0]);
        // The bits a kind carries: open; under the first entry; wet; its own steep.
        let bits = |k: usize| block.ground[k].more[3].to_bits();
        assert_eq!((bits(0), bits(4), bits(6)), (1, 1 << 8, 2));
        assert_eq!((bits(3) >> 16, bits(5) >> 16), (255, 1));
        assert_eq!(block.reach, [TILES_FROM, TILES_TO, 64.0, 1.0]);
        // An adapter that is a CPU reads no tile.
        assert_eq!(w.block(false, 64, 512).reach, [0.0, 0.0, 64.0, 0.0]);
        // Without a pack every paint is its own colour, flat.
        let bare = Wears::of(&table, "first", &palette, None);
        assert!(bare.layers.is_empty());
        assert_eq!(bare.ground[1], Worn::paint([176, 156, 120]));
        // A solid's vertex carries the tint and the layer, or the flat colour.
        assert_eq!(grass.vertex_paint(), [128, 64, 128, 0]);
        assert_eq!(
            Worn::paint([10, 20, 30]).vertex_paint(),
            [10, 20, 30, NO_LAYER]
        );
    }

    #[test]
    fn the_committed_table_is_what_the_build_encoded_and_the_blocks_size_is_the_shaders() {
        let committed = include_str!("../../../../assets/content/wear.toml");
        assert_eq!(Table::decode(TABLE), Table::parse(committed));
        // land.wgsl's `Wears`: eight vectors, two wears, the steep table, 256 wears, 32
        // means.
        assert_eq!(
            std::mem::size_of::<Block>(),
            8 * 16 + 2 * 48 + STEEPS * 48 + PAINTS * 48 + MAX_LAYERS * 16
        );
    }
}
