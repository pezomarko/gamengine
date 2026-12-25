//! The world's tiles (CONTENT.md 15): `assets/textures/textures.toml` and the pictures
//! beside it, and the pack `art build` makes of them (`world/<name>.gmt` and its three
//! siblings, `world/world.gmw`). `wad make` reads the same table for the stand-ins.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use gm_model::format::TextureFormat;
use gm_model::worldpack::{self, Entry, FileRef, Pack, Tile};
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// The side of a committed picture.
pub const SOURCE_SIDE: u32 = 512;
/// The spans a tile may have: the pixel size of its stand-in in the wad, which the
/// compilers take for its size in the world.
pub const SPANS: [u16; 4] = [64, 128, 192, 256];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub name: String,
    pub span: u16,
    pub source: String,
    pub from: String,
    pub licence: String,
    pub pixels_sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alias {
    pub name: String,
    pub tile: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub tile: Vec<Row>,
    #[serde(default)]
    pub alias: Vec<Alias>,
}

/// Names the compilers and the client keep for themselves: no tile may take one.
pub fn is_tool_name(name: &str) -> bool {
    ["sky", "clip", "skip", "trigger"]
        .iter()
        .any(|t| name.starts_with(t))
}

impl Table {
    pub fn load(dir: &Path) -> Result<Table> {
        let path = dir.join("textures.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }

    /// What is wrong with the table by itself: an empty list when nothing is.
    pub fn problems(&self) -> Vec<String> {
        let mut bad = Vec::new();
        let mut names = BTreeSet::new();
        if self.tile.len() > worldpack::MAX_TILES {
            bad.push(format!(
                "{} tiles: the pack holds {}",
                self.tile.len(),
                worldpack::MAX_TILES
            ));
        }
        for row in &self.tile {
            let n = &row.name;
            if n.is_empty()
                || n.len() > worldpack::MAX_NAME
                || !n
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            {
                bad.push(format!(
                    "{n}: a tile's name is 1 to 15 of a-z, 0-9 and _ (a BSP texture name)"
                ));
            }
            if is_tool_name(n) {
                bad.push(format!(
                    "{n}: sky, clip, skip and trigger are the tools' names"
                ));
            }
            if !names.insert(n.as_str()) {
                bad.push(format!("{n}: named twice"));
            }
            if !SPANS.contains(&row.span) {
                bad.push(format!("{n}: span {} is none of {SPANS:?}", row.span));
            }
            if row.licence != "CC0-1.0" {
                bad.push(format!(
                    "{n}: licence {} (the world's tiles are CC0)",
                    row.licence
                ));
            }
            if row.source.is_empty() || row.from.is_empty() {
                bad.push(format!("{n}: no source"));
            }
        }
        for a in &self.alias {
            if !self.tile.iter().any(|t| t.name == a.tile) {
                bad.push(format!("alias {}: no tile {}", a.name, a.tile));
            }
            if !names.insert(a.name.as_str()) {
                bad.push(format!("alias {}: the name is taken", a.name));
            }
            if a.name.len() > worldpack::MAX_NAME || is_tool_name(&a.name) {
                bad.push(format!("alias {}: not a name a map may use", a.name));
            }
        }
        bad
    }

    /// Every name a map may wear with the tile's row behind it: tiles, then older names.
    pub fn names(&self) -> Vec<(&str, &Row)> {
        let mut out: Vec<(&str, &Row)> = self.tile.iter().map(|t| (t.name.as_str(), t)).collect();
        for a in &self.alias {
            if let Some(t) = self.tile.iter().find(|t| t.name == a.tile) {
                out.push((a.name.as_str(), t));
            }
        }
        out
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A tile's committed picture, held to the table's hash of its pixels.
pub fn picture(dir: &Path, row: &Row) -> Result<image::RgbImage> {
    let path = dir.join("src").join(format!("{}.png", row.name));
    let img = image::open(&path)
        .with_context(|| format!("reading {}", path.display()))?
        .to_rgb8();
    if img.dimensions() != (SOURCE_SIDE, SOURCE_SIDE) {
        bail!(
            "{}: {}x{}, a tile's picture is {SOURCE_SIDE} a side",
            path.display(),
            img.width(),
            img.height()
        );
    }
    let sha = hex(&Sha256::digest(img.as_raw()));
    if sha != row.pixels_sha256 {
        bail!(
            "{}: its pixels are not the table's (scripts/art/build.py textures writes both)",
            path.display()
        );
    }
    Ok(img)
}

fn file_ref(bytes: &[u8]) -> FileRef {
    FileRef {
        bytes: bytes.len() as u32,
        sha256: Sha256::digest(bytes).into(),
    }
}

/// The pack's files by name, as they lie in `world/`.
pub fn build(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let table = Table::load(dir)?;
    let bad = table.problems();
    if !bad.is_empty() {
        bail!("textures.toml:\n  {}", bad.join("\n  "));
    }
    let mut files = BTreeMap::new();
    let mut tiles = Vec::new();
    let hi_bytes = worldpack::chain_bytes(worldpack::HI_SIDE, 1);
    for row in &table.tile {
        let img = image::DynamicImage::ImageRgb8(picture(dir, row)?).to_rgba8();
        let atlas = gm_ingest::texture::build_capped(&img, [1.0; 4], None, worldpack::HI_SIDE);
        let etc2 = atlas
            .etc2
            .context("a tile has no cutout: it has an ETC2 chain")?;
        let mut refs = [FileRef::default(); 4];
        for (k, (format, chain)) in [
            (TextureFormat::Bc1Srgb, &atlas.bc1),
            (TextureFormat::Etc2Srgb, &etc2),
        ]
        .into_iter()
        .enumerate()
        {
            let base = Tile {
                format,
                side: worldpack::BASE_SIDE,
                levels: worldpack::levels_down(worldpack::BASE_SIDE),
                data: chain[hi_bytes..].to_vec(),
            };
            let hi = Tile {
                format,
                side: worldpack::HI_SIDE,
                levels: 1,
                data: chain[..hi_bytes].to_vec(),
            };
            for (hi_file, tile) in [(false, base), (true, hi)] {
                let bytes = tile.encode();
                // What is written is read back the way the client reads it.
                Tile::decode(&bytes).with_context(|| format!("{}: its own file", row.name))?;
                refs[k * 2 + hi_file as usize] = file_ref(&bytes);
                files.insert(worldpack::file_name(&row.name, hi_file, format), bytes);
            }
        }
        tiles.push(Entry {
            name: row.name.clone(),
            span: row.span,
            average: [atlas.average[0], atlas.average[1], atlas.average[2]],
            files: refs,
        });
    }
    tiles.sort_by(|a, b| a.name.cmp(&b.name));
    let mut aliases: Vec<(String, String)> = table
        .alias
        .iter()
        .map(|a| (a.name.clone(), a.tile.clone()))
        .collect();
    aliases.sort();
    let pack = Pack { tiles, aliases };
    let index = pack.encode();
    if Pack::decode(&index).ok().as_ref() != Some(&pack) {
        bail!("the index does not read back as it was written");
    }
    files.insert(worldpack::FILE.to_string(), index);
    Ok(files)
}

/// Whether `name` in `world/` is one of the pack's files (and not, say, a directory of
/// scenery).
pub fn is_pack_file(name: &str) -> bool {
    name.ends_with(".gmt") || name == worldpack::FILE
}

/// Write the pack into `out`, removing a tile's file that is no longer made.
pub fn write(files: &BTreeMap<String, Vec<u8>>, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    for entry in std::fs::read_dir(out)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_file() && is_pack_file(&name) && !files.contains_key(&name) {
            std::fs::remove_file(entry.path())?;
        }
    }
    for (name, bytes) in files {
        let path = out.join(name);
        std::fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

/// The committed pack against what the pictures build: the same files, the same bytes.
pub fn compare(files: &BTreeMap<String, Vec<u8>>, committed: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    for (name, bytes) in files {
        match std::fs::read(committed.join(name)) {
            Ok(theirs) if theirs == *bytes => {}
            Ok(_) => wrong.push(format!("{name}: differs from what the pictures build")),
            Err(_) => wrong.push(format!("{name}: missing")),
        }
    }
    if let Ok(dir) = std::fs::read_dir(committed) {
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_file() && is_pack_file(&name) && !files.contains_key(&name) {
                wrong.push(format!("{name}: not made by the pictures"));
            }
        }
    }
    wrong
}

/// The table, the pictures and the credits: what `art check` holds the tiles to.
/// `licenses` is the text of `assets/content/LICENSES.md`.
pub fn check(dir: &Path, licenses: &str) -> Result<Vec<String>> {
    let table = Table::load(dir)?;
    let mut bad = table.problems();
    for row in &table.tile {
        if let Err(e) = picture(dir, row) {
            bad.push(format!("{e:#}"));
        }
    }
    // Every picture in the directory is a tile's.
    if let Ok(entries) = std::fs::read_dir(dir.join("src")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".png").unwrap_or("");
            if !table.tile.iter().any(|t| t.name == stem) {
                bad.push(format!("src/{name}: no tile of that name in textures.toml"));
            }
        }
    }
    // Every source is credited in the tiles' section of the licences.
    let section = licenses
        .split("\n## ")
        .find(|s| s.starts_with("The world's tiles"))
        .unwrap_or("");
    if section.is_empty() {
        bad.push("LICENSES.md has no section \"## The world's tiles\"".to_string());
    }
    let sources: BTreeSet<&str> = table.tile.iter().map(|t| t.source.as_str()).collect();
    for source in sources {
        let title = source.split(", by ").next().unwrap_or(source);
        if !section.is_empty() && !section.contains(title) {
            bad.push(format!(
                "LICENSES.md, the world's tiles: no credit for \"{title}\""
            ));
        }
    }
    Ok(bad)
}

/// A line for `art build` and `art check` to print.
pub fn summary(files: &BTreeMap<String, Vec<u8>>) -> String {
    let of = |hi: bool, etc: bool| -> usize {
        files
            .iter()
            .filter(|(n, _)| {
                n.ends_with(".gmt") && n.contains(".hi.") == hi && n.contains(".etc.") == etc
            })
            .map(|(_, b)| b.len())
            .sum()
    };
    let tiles = files.keys().filter(|n| n.ends_with(".hi.gmt")).count();
    format!(
        "{tiles} tiles: desktop {} bytes (BC1, both levels), phone {} bytes (ETC2, the base); the index {} bytes",
        of(false, false) + of(true, false),
        of(false, true),
        files.get(worldpack::FILE).map_or(0, |b| b.len())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, span: u16) -> Row {
        Row {
            name: name.to_string(),
            span,
            source: "a kit, by somebody".to_string(),
            from: "a sheet".to_string(),
            licence: "CC0-1.0".to_string(),
            pixels_sha256: String::new(),
        }
    }

    #[test]
    fn the_table_refuses_what_a_map_could_not_name() {
        let good = Table {
            tile: vec![row("cobble", 192), row("brick_red", 192)],
            alias: vec![Alias {
                name: "wall_brick".to_string(),
                tile: "brick_red".to_string(),
            }],
        };
        assert_eq!(good.problems(), Vec::<String>::new());
        assert_eq!(good.names().len(), 3);
        let bad = Table {
            tile: vec![
                row("a_name_far_too_long", 192),
                row("sky_night", 192),
                row("odd", 100),
                row("cobble", 64),
                row("cobble", 64),
            ],
            alias: vec![Alias {
                name: "old".to_string(),
                tile: "gone".to_string(),
            }],
        };
        let said = bad.problems().join("\n");
        for part in [
            "15 of",
            "tools' names",
            "span 100",
            "named twice",
            "no tile gone",
        ] {
            assert!(said.contains(part), "{part}: {said}");
        }
    }

    /// A table holds as many tiles as an index (CONTENT.md 15.6): all of them pass, one
    /// more is refused.
    #[test]
    fn the_table_holds_as_many_tiles_as_an_index() {
        let table = |n: usize| Table {
            tile: (0..n).map(|i| row(&format!("t{i:02}"), 64)).collect(),
            alias: Vec::new(),
        };
        assert_eq!(table(worldpack::MAX_TILES).problems(), Vec::<String>::new());
        assert_eq!(
            table(worldpack::MAX_TILES + 1).problems(),
            [format!(
                "{} tiles: the pack holds {}",
                worldpack::MAX_TILES + 1,
                worldpack::MAX_TILES
            )]
        );
    }

    #[test]
    fn the_committed_tiles_are_what_the_table_says() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = root.join("assets/textures");
        let licenses = std::fs::read_to_string(root.join("assets/content/LICENSES.md")).unwrap();
        assert_eq!(check(&dir, &licenses).unwrap(), Vec::<String>::new());
    }
}
