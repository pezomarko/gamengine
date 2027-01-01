//! The ground cover a client grows round the eye (`assets/content/cover.toml`, CONTENT.md
//! 17, WORLD.md 8 "Ground cover grown round the eye"): what grows on a kind of ground, how
//! thickly at the feet, at 30 m and to where it thins to none, and the models it grows.
//! Read here, encoded at build time for the native client as the wear table is (`wear`),
//! and held by `gm-tools content check` to the lands' palettes and the pack's scenery.

use serde::Deserialize;

/// The table's file in the content directory.
pub const FILE: &str = "cover.toml";
/// The most things a square metre a row may ask for.
pub const DENSITY: (f32, f32) = (0.0, 2.0);
/// Where a row's cover may end, metres from the eye.
pub const GONE_M: (f32, f32) = (1.0, 200.0);
/// A model's scale.
pub const SCALE: (f32, f32) = (0.1, 4.0);
/// A cell's side, metres: one thing at most stands in a cell.
pub const CELL_M: (f32, f32) = (0.25, 4.0);

/// How far a thing keeps off a kind of ground that grows nothing (a way, a bank, a bed),
/// metres.
pub const KEEP_OFF_M: f32 = 1.5;
/// Over how many metres nearer than the distance it grows to a thing rises from the ground
/// to its whole size.
pub const GROW_M: f32 = 4.0;
/// The salts of a cell's draws (`cell_hash`): whether it grows, where in the cell, which
/// model, its scale and its yaw. The client grows by them and the land's tests reckon
/// with what it grows by them (2027-01-01, board card TB-209).
pub const SALT_SHARE: u32 = 0x434F_5645;
pub const SALT_X: u32 = 1;
pub const SALT_Y: u32 = 2;
pub const SALT_PICK: u32 = 3;
pub const SALT_SCALE: u32 = 4;
pub const SALT_YAW: u32 = 5;

/// A hash of a cell's indices and a salt: the same on every machine.
pub fn cell_hash(i: i32, j: i32, salt: u32) -> u32 {
    let mut h = (i as u32).wrapping_mul(0x8DA6_B343)
        ^ (j as u32).wrapping_mul(0xD816_3841)
        ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// A hash as a share of one, from 0 to under 1.
pub fn cell_unit(h: u32) -> f32 {
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// A model the cover grows: the pack's scenery model `key`, at a scale from `scale[0]` to
/// `scale[1]`. The land's own instances of a model the cover grows are not drawn, unless
/// `keeps_land` (2027-01-01, board card TB-263: the gardens' flowering bushes, which the land
/// places by its tables, stay where the client also grows the model in the woods).
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub key: String,
    pub scale: [f32; 2],
    #[serde(default)]
    pub keeps_land: bool,
}

/// What grows on the kind of ground `kind`: the models by their shares of the count, the
/// things a square metre to `feet_m` from the eye (`feet`) and at `mid_m` (`at_30`),
/// falling linearly between them and on to none at `gone_m`.
#[derive(Clone, Debug, PartialEq, Deserialize, bitcode::Encode, bitcode::Decode)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub kind: String,
    pub grows: Vec<(String, f32)>,
    pub feet: f32,
    pub at_30: f32,
    pub gone_m: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    on: bool,
    cell_m: f32,
    steep_deg: f32,
    feet_m: f32,
    mid_m: f32,
    #[serde(default)]
    model: Vec<Model>,
    #[serde(default)]
    ground: Vec<Ground>,
}

/// The table.
#[derive(Clone, Debug, PartialEq, bitcode::Encode, bitcode::Decode)]
pub struct Table {
    /// Whether the client grows it: off while the land still strews the same models.
    pub on: bool,
    pub cell_m: f32,
    /// Nothing grows on ground steeper than this, degrees.
    pub steep_deg: f32,
    pub feet_m: f32,
    pub mid_m: f32,
    pub models: Vec<Model>,
    pub ground: Vec<Ground>,
}

impl Table {
    /// The table in `text`, or what is wrong with it as TOML.
    pub fn parse(text: &str) -> Result<Table, String> {
        let f: File = toml::from_str(text).map_err(|e| format!("{FILE}: {e}"))?;
        Ok(Table {
            on: f.on,
            cell_m: f.cell_m,
            steep_deg: f.steep_deg,
            feet_m: f.feet_m,
            mid_m: f.mid_m,
            models: f.model,
            ground: f.ground,
        })
    }

    /// The table as the native client takes it in (gm-client's build script).
    pub fn encode(&self) -> Vec<u8> {
        bitcode::encode(self)
    }

    /// The table from `encode`'s bytes.
    pub fn decode(bytes: &[u8]) -> Result<Table, String> {
        bitcode::decode(bytes).map_err(|e| format!("{FILE}, encoded: {e}"))
    }

    /// How many things a square metre of `row` grow `metres` from the eye.
    pub fn density(&self, row: &Ground, metres: f32) -> f32 {
        if metres <= self.feet_m {
            row.feet
        } else if metres <= self.mid_m {
            let t = (metres - self.feet_m) / (self.mid_m - self.feet_m).max(1e-3);
            row.feet + (row.at_30 - row.feet) * t
        } else if metres < row.gone_m {
            let t = (metres - self.mid_m) / (row.gone_m - self.mid_m).max(1e-3);
            row.at_30 * (1.0 - t)
        } else {
            0.0
        }
    }

    /// How far from the eye a thing of `row` whose share is `of_density` (its share over a
    /// cell's area) grows, metres: the distance at which the row's density falls to it (the
    /// density falls with the distance, `density`); 0 where it grows nowhere.
    pub fn appears_m(&self, row: &Ground, of_density: f32) -> f32 {
        let grows = |d: f32| of_density < self.density(row, d);
        if !grows(0.0) {
            return 0.0;
        }
        let (mut near, mut far) = (0.0f32, row.gone_m.max(0.0));
        if grows(far) {
            return far;
        }
        for _ in 0..24 {
            let mid = 0.5 * (near + far);
            if grows(mid) {
                near = mid;
            } else {
                far = mid;
            }
        }
        near
    }

    /// What is wrong with the table: a sentence a problem. `paint` says whether some
    /// land's palette has a paint of that key; `model` whether the pack's scenery has a
    /// model of that key the cover may grow (a detail model, or one that stops nobody).
    pub fn problems(
        &self,
        paint: impl Fn(&str) -> bool,
        model: impl Fn(&str) -> bool,
    ) -> Vec<String> {
        let mut bad = Vec::new();
        let within = |v: f32, (lo, hi): (f32, f32)| (lo..=hi).contains(&v);
        if !within(self.cell_m, CELL_M) {
            bad.push(format!(
                "a cell of {} m (from {} to {})",
                self.cell_m, CELL_M.0, CELL_M.1
            ));
        }
        if !within(self.steep_deg, (0.0, 90.0)) {
            bad.push(format!("steep_deg {} (from 0 to 90)", self.steep_deg));
        }
        if !(self.feet_m >= 0.0 && self.feet_m < self.mid_m && within(self.mid_m, GONE_M)) {
            bad.push(format!(
                "feet_m {} and mid_m {}: 0 <= feet_m < mid_m <= {}",
                self.feet_m, self.mid_m, GONE_M.1
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for m in &self.models {
            if !seen.insert(&m.key) {
                bad.push(format!("model {}: named twice", m.key));
            }
            if !model(&m.key) {
                bad.push(format!(
                    "model {}: no detail model of the pack's scenery, nor one that stops nobody (assets/scenery/scenery.toml)",
                    m.key
                ));
            }
            if !(within(m.scale[0], SCALE) && within(m.scale[1], SCALE) && m.scale[0] <= m.scale[1])
            {
                bad.push(format!("model {}: a scale of {:?}", m.key, m.scale));
            }
        }
        let mut kinds = std::collections::BTreeSet::new();
        for g in &self.ground {
            let row = format!("ground {}", g.kind);
            if !kinds.insert(&g.kind) {
                bad.push(format!("{row}: named twice"));
            }
            if !paint(&g.kind) {
                bad.push(format!(
                    "{row}: no land's palette has the paint {:?}",
                    g.kind
                ));
            }
            if g.grows.is_empty() || g.grows.iter().any(|(_, s)| !(*s > 0.0 && *s <= 1.0)) {
                bad.push(format!("{row}: grows nothing, or a share not in (0, 1]"));
            }
            for (key, _) in &g.grows {
                if !self.models.iter().any(|m| &m.key == key) {
                    bad.push(format!("{row}: {key} is no [[model]] of the table"));
                }
            }
            if !(within(g.feet, DENSITY) && within(g.at_30, DENSITY) && g.at_30 <= g.feet) {
                bad.push(format!(
                    "{row}: {} at the feet and {} at {} m (each from {} to {}, falling)",
                    g.feet, g.at_30, self.mid_m, DENSITY.0, DENSITY.1
                ));
            }
            if !(within(g.gone_m, GONE_M) && g.gone_m > self.mid_m) {
                bad.push(format!(
                    "{row}: gone by {} m (past mid_m, at most {})",
                    g.gone_m, GONE_M.1
                ));
            }
        }
        bad
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"
on = true
cell_m = 1.0
steep_deg = 35.0
feet_m = 8.0
mid_m = 30.0
[[model]]
key = "grass_tuft"
scale = [0.8, 1.3]
[[ground]]
kind = "bo_grass"
grows = [["grass_tuft", 1.0]]
feet = 0.4
at_30 = 0.15
gone_m = 60.0
"#;

    #[test]
    fn the_table_reads_encodes_and_thins_to_none_at_its_reach() {
        let t = Table::parse(TEXT).unwrap();
        assert_eq!(Table::decode(&t.encode()).unwrap(), t);
        assert!(t.problems(|_| true, |_| true).is_empty());
        let row = &t.ground[0];
        assert_eq!(t.density(row, 2.0), 0.4);
        assert!((t.density(row, 19.0) - 0.275).abs() < 1e-6);
        assert!((t.density(row, 30.0) - 0.15).abs() < 1e-6);
        assert!((t.density(row, 45.0) - 0.075).abs() < 1e-6);
        assert_eq!(t.density(row, 60.0), 0.0);
        // A kind no palette has, a model the pack lacks, a density that rises: said.
        let said = t.problems(|_| false, |_| false).join("; ");
        assert!(said.contains("no land's palette") && said.contains("no detail model"));
        let mut rising = t.clone();
        rising.ground[0].at_30 = 0.5;
        assert_eq!(rising.problems(|_| true, |_| true).len(), 1);
    }
}
