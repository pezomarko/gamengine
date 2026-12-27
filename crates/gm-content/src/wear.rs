//! What the land wears (CONTENT.md 16, WORLD.md 8): `wear.toml`, a tile for each kind of
//! ground a land's palette names and for each colour of a solid, and a land's rule for
//! open ground by height, rock by steepness and snow by height. A look, not a rule of the
//! game: the native client draws it, nothing else reads it. Every problem is listed, each
//! in a sentence that names its row.
//!
//! ```toml
//! [[ground]]
//! kind = "bo_grass"
//! tile = "meadow"
//! metres = 8.0
//! macro_m = 42.0
//!
//! [[solid]]
//! colour = "bo_timber"
//! walls = { tile = "wood_plank", metres = 2.0, turn = true }
//! roof = { tile = "wood_plank", metres = 2.0 }
//!
//! [rule]
//! open = ["bo_grass", "bo_hills"]
//! high = "bo_rough"
//! rock = "bo_rock"
//! snow = "bo_snow"
//! ```

use serde::Deserialize;

/// The table, in the content directory.
pub const FILE: &str = "wear.toml";
/// What one repeat of a tile may cover, metres (a macro's too).
pub const METRES: (f32, f32) = (0.25, 256.0);
/// What a tint's factor may be.
pub const TINT: (f32, f32) = (0.0, 4.0);
/// What a macro's power may be.
pub const MACRO_K: (f32, f32) = (0.0, 4.0);
/// How soft a kind's edge against another may be.
pub const SOFT: (f32, f32) = (0.01, 1.0);
/// The most tiles one land wears: its texture array's layers (`budgets.toml` `[art]
/// max_zone_textures`, a map's own).
pub const MAX_TILES: usize = 32;
/// The world's units in a metre (docs/VOCABULARY.md).
pub const UNITS_PER_METRE: f32 = 32.0;

/// What a surface wears: a tile of the pack, or a flat colour.
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
pub struct Wear {
    /// A tile of the pack, by its own name (CONTENT.md 15.1).
    #[serde(default)]
    pub tile: Option<String>,
    /// A flat colour, sRGB, where no tile is worn.
    #[serde(default)]
    pub colour: Option<[u8; 3]>,
    /// What one repeat covers, metres; the tile's span when not said.
    #[serde(default)]
    pub metres: Option<f32>,
    /// Factors on the tile's colour, in linear light.
    #[serde(default = "plain")]
    pub tint: [f32; 3],
    /// The macro: the same tile sampled again at this repeat, metres, its luminance over
    /// its mean raised to `macro_k` and held to 0.5 to 1.5, times the colour; none when
    /// not said.
    #[serde(default)]
    pub macro_m: Option<f32>,
    #[serde(default = "macro_k")]
    pub macro_k: f32,
    /// How soft its edge is against another kind of ground (the areas' blend).
    #[serde(default = "soft")]
    pub soft: f32,
    /// The picture a quarter turned (a plank's boards upright on a wall).
    #[serde(default)]
    pub turn: bool,
    /// Laid over the steep by the rule: how strongly the rule's bands show on it (1;
    /// chalk, whose beds are in its tile, 0.5).
    #[serde(default = "one")]
    pub strata: f32,
}

fn one() -> f32 {
    1.0
}

fn plain() -> [f32; 3] {
    [1.0; 3]
}
fn macro_k() -> f32 {
    1.25
}
fn soft() -> f32 {
    0.12
}

/// A kind of ground and what it wears.
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    /// A paint's key in a land's palette.
    pub kind: String,
    /// What a cell of this kind wears on its flat parts and under the rule's rock and
    /// snow, by the key of another ground row: the generator's rock and snow cells wear
    /// the grass under them, its chalk cells the downs.
    #[serde(default)]
    pub under: Option<String>,
    /// What the steep rule lays over this kind in the rule's rock's place (a quarry's pale
    /// cut faces, chalk); none: the rule's rock.
    #[serde(default)]
    pub steep: Option<Wear>,
    /// A steep face of this kind keeps its own tile: a kind cut by hand or by water (a
    /// peat cut, a bank), where any of a pixel's four cells is one.
    #[serde(default)]
    pub keep: bool,
    #[serde(flatten)]
    pub wear: Wear,
}

/// A colour of a solid and what its walls and its roof wear.
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
pub struct Solid {
    /// A paint's key in a land's palette.
    pub colour: String,
    pub walls: Wear,
    pub roof: Wear,
}

/// Open ground by height, rock by steepness and snow by height: the keys of ground rows
/// whose wears they take, and where.
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// The kinds that are open ground: drawn in their own wear below the line and in
    /// `high` above it, rock and snow then laid over by their rules.
    #[serde(default)]
    pub open: Vec<String>,
    #[serde(default)]
    pub high: Option<String>,
    #[serde(default = "high_from")]
    pub high_from_m: f32,
    #[serde(default = "high_over")]
    pub high_over_m: f32,
    #[serde(default = "high_noise")]
    pub high_noise_m: f32,
    #[serde(default)]
    pub rock: Option<String>,
    #[serde(default = "rock_from")]
    pub rock_from_deg: f32,
    #[serde(default = "rock_over")]
    pub rock_over_deg: f32,
    #[serde(default = "rock_noise")]
    pub rock_noise_deg: f32,
    /// Bands in the rock every this many metres of height (none at 0).
    #[serde(default = "strata")]
    pub strata_m: f32,
    #[serde(default)]
    pub snow: Option<String>,
    #[serde(default = "snow_from")]
    pub snow_from_m: f32,
    #[serde(default = "snow_over")]
    pub snow_over_m: f32,
    #[serde(default = "snow_noise")]
    pub snow_noise_m: f32,
    /// Snow is taken off faces steeper than this, over this many degrees.
    #[serde(default = "snow_off_from")]
    pub snow_off_from_deg: f32,
    #[serde(default = "snow_off_over")]
    pub snow_off_over_deg: f32,
    /// The kinds that are wet low down (a beach, the flats): times `wet_tint` under
    /// `wet_from_m` over the sea, blended to their own colour by `wet_to_m`.
    #[serde(default)]
    pub wet: Vec<String>,
    #[serde(default = "plain")]
    pub wet_tint: [f32; 3],
    #[serde(default = "wet_from")]
    pub wet_from_m: f32,
    #[serde(default = "wet_to")]
    pub wet_to_m: f32,
}

fn wet_from() -> f32 {
    0.5
}
fn wet_to() -> f32 {
    2.0
}

fn high_from() -> f32 {
    370.0
}
fn high_over() -> f32 {
    60.0
}
fn high_noise() -> f32 {
    30.0
}
fn rock_from() -> f32 {
    34.0
}
fn rock_over() -> f32 {
    8.0
}
fn rock_noise() -> f32 {
    5.0
}
fn strata() -> f32 {
    20.0
}
fn snow_from() -> f32 {
    830.0
}
fn snow_over() -> f32 {
    60.0
}
fn snow_noise() -> f32 {
    40.0
}
fn snow_off_from() -> f32 {
    46.0
}
fn snow_off_over() -> f32 {
    10.0
}

impl Default for Rule {
    fn default() -> Rule {
        Rule {
            open: Vec::new(),
            high: None,
            high_from_m: high_from(),
            high_over_m: high_over(),
            high_noise_m: high_noise(),
            rock: None,
            rock_from_deg: rock_from(),
            rock_over_deg: rock_over(),
            rock_noise_deg: rock_noise(),
            strata_m: strata(),
            snow: None,
            snow_from_m: snow_from(),
            snow_over_m: snow_over(),
            snow_noise_m: snow_noise(),
            snow_off_from_deg: snow_off_from(),
            snow_off_over_deg: snow_off_over(),
            wet: Vec::new(),
            wet_tint: plain(),
            wet_from_m: wet_from(),
            wet_to_m: wet_to(),
        }
    }
}

/// A land's own rule: the numbers it names replace the table's `[rule]` for that land.
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
struct LandRow {
    name: String,
    high_from_m: Option<f32>,
    rock_from_deg: Option<f32>,
    snow_from_m: Option<f32>,
    snow_off_from_deg: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    ground: Vec<Ground>,
    #[serde(default)]
    solid: Vec<Solid>,
    #[serde(default)]
    rule: Rule,
    #[serde(default)]
    land: Vec<LandRow>,
}

/// The table.
#[derive(Clone, Debug, Default, PartialEq, bitcode::Encode, bitcode::Decode)]
pub struct Table {
    pub ground: Vec<Ground>,
    pub solids: Vec<Solid>,
    pub rule: Rule,
    lands: Vec<LandRow>,
}

/// A key a land's palette may hold: small letters, digits and underscores.
fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 48
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl Table {
    /// The table in `text`, or what is wrong with it as TOML.
    pub fn parse(text: &str) -> Result<Table, String> {
        let file: File = toml::from_str(text).map_err(|e| format!("{FILE}: {e}"))?;
        Ok(Table {
            ground: file.ground,
            solids: file.solid,
            rule: file.rule,
            lands: file.land,
        })
    }

    /// The table as the native client takes it in: bytes made when the client is built
    /// (gm-client's build script), so that the client links no TOML reader.
    pub fn encode(&self) -> Vec<u8> {
        bitcode::encode(self)
    }

    /// The table from `encode`'s bytes.
    pub fn decode(bytes: &[u8]) -> Result<Table, String> {
        bitcode::decode(bytes).map_err(|e| format!("{FILE}, encoded: {e}"))
    }

    /// What a cell of the kind `key` wears, where the table says.
    pub fn ground(&self, key: &str) -> Option<&Wear> {
        self.ground.iter().find(|g| g.kind == key).map(|g| &g.wear)
    }

    /// What the walls and the roof of a solid of the colour `key` wear, where the table says.
    pub fn solid(&self, key: &str) -> Option<&Solid> {
        self.solids.iter().find(|s| s.colour == key)
    }

    /// The rule of the land named `land` (its directory's name): the table's, with the
    /// numbers of that land's own row in their places.
    pub fn rule_of(&self, land: &str) -> Rule {
        let mut rule = self.rule.clone();
        if let Some(row) = self.lands.iter().find(|l| l.name == land) {
            let take = |to: &mut f32, from: Option<f32>| {
                if let Some(v) = from {
                    *to = v;
                }
            };
            take(&mut rule.high_from_m, row.high_from_m);
            take(&mut rule.rock_from_deg, row.rock_from_deg);
            take(&mut rule.snow_from_m, row.snow_from_m);
            take(&mut rule.snow_off_from_deg, row.snow_off_from_deg);
        }
        rule
    }

    /// Every tile the table names.
    pub fn tiles(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self
            .ground
            .iter()
            .flat_map(|g| std::iter::once(&g.wear).chain(g.steep.as_ref()))
            .chain(self.solids.iter().flat_map(|s| [&s.walls, &s.roof]))
            .filter_map(|w| w.tile.as_deref())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The tiles a land whose palette holds `keys` wears by this table: its ground rows'
    /// own, their steep wears' and what they wear under the rule; its solids' walls and
    /// roofs; the rule's high ground, rock and snow.
    pub fn tiles_for(&self, keys: &[&str]) -> std::collections::BTreeSet<&str> {
        let grounds = self
            .ground
            .iter()
            .filter(|g| keys.contains(&g.kind.as_str()))
            .flat_map(|g| {
                let under = g.under.as_deref().and_then(|u| self.ground(u));
                std::iter::once(&g.wear).chain(&g.steep).chain(under)
            });
        let solids = self
            .solids
            .iter()
            .filter(|s| keys.contains(&s.colour.as_str()))
            .flat_map(|s| [&s.walls, &s.roof]);
        let rules = [&self.rule.high, &self.rule.rock, &self.rule.snow]
            .into_iter()
            .flatten()
            .filter_map(|k| self.ground(k));
        grounds
            .chain(solids)
            .chain(rules)
            .filter_map(|w| w.tile.as_deref())
            .collect()
    }

    /// What is wrong with the table: a sentence a problem, none when nothing is. `tile`
    /// says whether the pack has a tile of that name (its own, not an older one); `paint`
    /// whether some land's palette has a paint of that key.
    pub fn problems(
        &self,
        tile: impl Fn(&str) -> bool,
        paint: impl Fn(&str) -> bool,
    ) -> Vec<String> {
        let mut bad = Vec::new();
        let within = |v: f32, (lo, hi): (f32, f32)| (lo..=hi).contains(&v);
        let wear = |row: &str, w: &Wear, bad: &mut Vec<String>| {
            match (&w.tile, &w.colour) {
                (Some(_), Some(_)) => bad.push(format!(
                    "{row}: a tile and a colour (a wear is one or the other)"
                )),
                (None, None) => bad.push(format!("{row}: neither a tile nor a colour")),
                (Some(t), None) if !tile(t) => bad.push(format!(
                    "{row}: tile {t:?} is no row of the world's tiles (assets/textures/textures.toml)"
                )),
                _ => {}
            }
            for (what, m) in [("a repeat", w.metres), ("a macro", w.macro_m)] {
                if let Some(m) = m
                    && !within(m, METRES)
                {
                    bad.push(format!(
                        "{row}: {what} of {m} m (from {} to {} m)",
                        METRES.0, METRES.1
                    ));
                }
            }
            if w.colour.is_some()
                && (w.metres.is_some() || w.tint != plain() || w.macro_m.is_some() || w.turn)
            {
                bad.push(format!(
                    "{row}: a flat colour has no repeat, tint, macro or turn"
                ));
            }
            if w.tint.iter().any(|&t| !within(t, TINT)) {
                bad.push(format!(
                    "{row}: a tint of {:?} (each factor from {} to {})",
                    w.tint, TINT.0, TINT.1
                ));
            }
            if !within(w.macro_k, MACRO_K) {
                bad.push(format!(
                    "{row}: a macro's power of {} (from {} to {})",
                    w.macro_k, MACRO_K.0, MACRO_K.1
                ));
            }
            if !within(w.soft, SOFT) {
                bad.push(format!(
                    "{row}: an edge {} soft (from {} to {})",
                    w.soft, SOFT.0, SOFT.1
                ));
            }
            if !within(w.strata, (0.0, 2.0)) {
                bad.push(format!("{row}: strata of {} (from 0 to 2)", w.strata));
            }
        };
        let key = |row: &str, k: &str, bad: &mut Vec<String>| {
            if !valid_key(k) {
                bad.push(format!(
                    "{row}: {k:?} is not a paint's key (small letters, digits, _)"
                ));
            } else if !paint(k) {
                bad.push(format!("{row}: no land's palette has the paint {k:?}"));
            }
        };
        let mut seen = std::collections::BTreeSet::new();
        for g in &self.ground {
            let row = format!("ground {}", g.kind);
            key(&row, &g.kind, &mut bad);
            if !seen.insert(&g.kind) {
                bad.push(format!("{row}: named twice"));
            }
            wear(&row, &g.wear, &mut bad);
            if let Some(steep) = &g.steep {
                wear(&format!("{row}, its steep"), steep, &mut bad);
                if g.keep {
                    bad.push(format!(
                        "{row}: a steep of its own and kept (one or the other)"
                    ));
                }
            }
            if let Some(u) = &g.under {
                match self.ground.iter().find(|o| &o.kind == u) {
                    None => bad.push(format!("{row}: under {u:?}, no ground row of the table")),
                    Some(o) if o.under.is_some() || o.kind == g.kind => bad.push(format!(
                        "{row}: under {u:?}, which is under another (one step at the most)"
                    )),
                    _ => {}
                }
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for s in &self.solids {
            let row = format!("solid {}", s.colour);
            key(&row, &s.colour, &mut bad);
            if !seen.insert(&s.colour) {
                bad.push(format!("{row}: named twice"));
            }
            wear(&format!("{row}, its walls"), &s.walls, &mut bad);
            wear(&format!("{row}, its roof"), &s.roof, &mut bad);
        }
        let mut names = std::collections::BTreeSet::new();
        for l in &self.lands {
            if !names.insert(&l.name) {
                bad.push(format!("land {}: named twice", l.name));
            }
        }
        // The table's rule, then each land's as it comes out; a land's row is told only
        // of what is wrong beyond the table's own rule.
        let general = self.rule_problems(&self.rule);
        bad.extend(general.iter().map(|p| format!("rule: {p}")));
        for l in &self.lands {
            for p in self.rule_problems(&self.rule_of(&l.name)) {
                if !general.contains(&p) {
                    bad.push(format!("land {}: {p}", l.name));
                }
            }
        }
        bad
    }

    /// What is wrong with one rule, each without its row.
    fn rule_problems(&self, r: &Rule) -> Vec<String> {
        let mut bad = Vec::new();
        let named = [("high", &r.high), ("rock", &r.rock), ("snow", &r.snow)];
        for (what, k) in named {
            if let Some(k) = k
                && self.ground(k).is_none()
            {
                bad.push(format!("its {what} {k:?} is no ground row of the table"));
            }
        }
        for k in &r.open {
            if self.ground(k).is_none() {
                bad.push(format!(
                    "its open ground {k:?} is no ground row of the table"
                ));
            }
        }
        if !r.open.is_empty() && r.high.is_none() {
            bad.push("open ground without a high wear".to_string());
        }
        for k in &r.wet {
            if self.ground(k).is_none() {
                bad.push(format!(
                    "its wet ground {k:?} is no ground row of the table"
                ));
            }
        }
        let rising = r.wet_from_m < r.wet_to_m;
        if r.wet_tint.iter().any(|t| !(TINT.0..=TINT.1).contains(t)) || !rising {
            bad.push(format!(
                "wet ground's tint {:?} from {} to {} m (a tint from {} to {}, the heights rising)",
                r.wet_tint, r.wet_from_m, r.wet_to_m, TINT.0, TINT.1
            ));
        }
        let degrees = |v: f32| (0.0..=90.0).contains(&v);
        let positive = |v: f32| v > 0.0;
        let height = |v: f32| (-1000.0..=10_000.0).contains(&v);
        let slopes = [
            ("rock", r.rock_from_deg, r.rock_over_deg),
            ("snow off", r.snow_off_from_deg, r.snow_off_over_deg),
        ];
        for (what, from, over) in slopes {
            if !degrees(from) || !positive(over) || !degrees(from + over) {
                bad.push(format!(
                    "{what} from {from} deg over {over} deg is not a slope (0 to 90 deg, over more than none)"
                ));
            }
        }
        let heights = [
            ("high ground", r.high_from_m, r.high_over_m),
            ("snow", r.snow_from_m, r.snow_over_m),
        ];
        for (what, from, over) in heights {
            if !height(from) || !positive(over) {
                bad.push(format!(
                    "{what} from {from} m over {over} m is not a height (over more than none)"
                ));
            }
        }
        let noises = [
            ("high ground's noise", r.high_noise_m, 500.0),
            ("rock's noise", r.rock_noise_deg, 45.0),
            ("snow's noise", r.snow_noise_m, 500.0),
            ("strata", r.strata_m, 500.0),
        ];
        for (what, v, most) in noises {
            if !(0.0..=most).contains(&v) {
                bad.push(format!("{what} of {v} (from 0 to {most})"));
            }
        }
        bad
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMITTED: &str = include_str!("../../../assets/content/wear.toml");

    /// The names of the world's tiles, read from their table as plain TOML.
    fn tiles() -> Vec<String> {
        let text = include_str!("../../../assets/textures/textures.toml");
        let v: toml::Value = toml::from_str(text).unwrap();
        v["tile"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect()
    }

    /// Every paint's key in the lands' palettes.
    fn paints() -> Vec<String> {
        let mut keys = Vec::new();
        for text in [
            include_str!("../../../assets/land/pair/palette.csv"),
            include_str!("../../../assets/land/valley/palette.csv"),
            include_str!("../../../assets/land/six/palette.csv"),
        ] {
            keys.extend(
                text.lines()
                    .skip(1)
                    .filter_map(|l| l.split(',').next())
                    .map(str::to_string),
            );
        }
        keys
    }

    #[test]
    fn the_committed_table_names_tiles_of_the_pack_and_paints_of_the_lands() {
        let table = Table::parse(COMMITTED).unwrap();
        let (tiles, paints) = (tiles(), paints());
        let bad = table.problems(
            |t| tiles.iter().any(|x| x == t),
            |k| paints.iter().any(|x| x == k),
        );
        assert!(bad.is_empty(), "{bad:#?}");
        assert!(table.ground("bo_grass").is_some());
        let r = &table.rule;
        assert!(r.rock.is_some() && r.snow.is_some() && r.high.is_some() && !r.open.is_empty());
    }

    #[test]
    fn every_problem_of_a_table_is_said_with_its_row() {
        let text = r#"
            [[ground]]
            kind = "bo_grass"
            tile = "meadow"
            colour = [1, 2, 3]

            [[ground]]
            kind = "bo_grass"

            [[ground]]
            kind = "Bo Road"
            tile = "no_such_tile"
            metres = 300.0
            tint = [1.0, 5.0, 1.0]
            macro_k = 9.0
            soft = 0.0

            [[ground]]
            kind = "bo_nowhere"
            colour = [1, 2, 3]
            metres = 2.0

            [[solid]]
            colour = "bo_stone"
            walls = { tile = "stone_rough" }
            roof = {}

            [rule]
            open = ["bo_grass"]
            rock = "bo_rock"
            rock_from_deg = 85.0
            rock_over_deg = 10.0
            snow_over_m = 0.0
            strata_m = -1.0

            [[land]]
            name = "pair"
            snow_off_from_deg = 95.0
        "#;
        let table = Table::parse(text).unwrap();
        let bad = table.problems(
            |t| ["meadow", "stone_rough"].contains(&t),
            |k| ["bo_grass", "bo_stone"].contains(&k),
        );
        let said = |s: &str| bad.iter().any(|b| b.contains(s));
        for s in [
            "ground bo_grass: a tile and a colour",
            "ground bo_grass: named twice",
            "ground bo_grass: neither a tile nor a colour",
            "ground Bo Road: \"Bo Road\" is not a paint's key",
            "ground Bo Road: tile \"no_such_tile\" is no row",
            "ground Bo Road: a repeat of 300 m",
            "ground Bo Road: a tint of",
            "ground Bo Road: a macro's power of 9",
            "ground Bo Road: an edge 0 soft",
            "ground bo_nowhere: no land's palette has the paint",
            "ground bo_nowhere: a flat colour has no repeat",
            "solid bo_stone, its roof: neither a tile nor a colour",
            "rule: its rock \"bo_rock\" is no ground row",
            "rule: open ground without a high wear",
            "rule: rock from 85 deg over 10 deg is not a slope",
            "rule: snow from 830 m over 0 m is not a height",
            "rule: strata of -1",
            "land pair: snow off from 95 deg over 10 deg is not a slope",
        ] {
            assert!(said(s), "{s:?} not in {bad:#?}");
        }
        assert_eq!(bad.len(), 18, "{bad:#?}");
        // An unknown field is refused as TOML.
        assert!(Table::parse("[[ground]]\nkind = \"a\"\nshade = 1\n").is_err());
    }

    #[test]
    fn a_lands_tiles_are_its_rows_and_its_rules_and_fit_its_array() {
        let table = Table::parse(COMMITTED).unwrap();
        let paints = paints();
        let all: Vec<&str> = paints.iter().map(String::as_str).collect();
        let tiles = table.tiles_for(&all);
        assert!(tiles.len() <= MAX_TILES, "{} tiles: {tiles:?}", tiles.len());
        // The rule's rock and snow are worn whatever the palette; a paint's own rows only
        // where the palette has it.
        let bare = table.tiles_for(&[]);
        assert!(bare.contains("rock") && bare.contains("snow") && bare.contains("meadow"));
        assert!(!bare.contains("heather") && table.tiles_for(&["bo_moor"]).contains("heather"));
    }

    #[test]
    fn the_table_encoded_is_the_table() {
        let table = Table::parse(COMMITTED).unwrap();
        assert_eq!(Table::decode(&table.encode()).unwrap(), table);
        assert!(Table::decode(&[1, 2, 3]).is_err());
    }

    #[test]
    fn a_lands_own_row_replaces_the_numbers_it_names() {
        let table = Table::parse(
            "[rule]\nsnow_from_m = 800.0\nrock_from_deg = 35.0\n[[land]]\nname = \"pair\"\nsnow_from_m = 900.0\n",
        )
        .unwrap();
        let (pair, first) = (table.rule_of("pair"), table.rule_of("first"));
        assert_eq!((pair.snow_from_m, pair.rock_from_deg), (900.0, 35.0));
        assert_eq!((first.snow_from_m, first.rock_from_deg), (800.0, 35.0));
        assert_eq!(first.snow_over_m, 60.0);
    }
}
