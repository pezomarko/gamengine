//! The palette and the stand-in WAD (CONTENT.md 15).
//!
//! Quake BSPs name 8-bit palette-indexed textures and the palette lives outside the BSP. We
//! generate our own 256-colour palette (16 hue ramps x 16 shades), and `base.wad` holds a
//! stand-in for every tile of `assets/textures/textures.toml`: the tile's picture shrunk to
//! its span in pixels and matched to the palette. The stand-in's size is the tile's size in
//! the world to the compilers and to the editor (one texel a unit), and its pixels are what
//! the editor shows; the game draws the tile itself, from the pack. Nothing from id
//! Software's data is needed and the pipeline works from a fresh checkout.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

/// The side of a tool texture: what the compilers look up by name and nobody sees.
pub const TOOL_SIZE: u32 = 64;
const MIPTEX_HEADER: u32 = 40;
const WAD_MIPTEX_TYPE: u8 = 0x44;

pub struct Palette(pub Vec<[u8; 3]>);

impl Palette {
    pub fn generate() -> Palette {
        const RAMPS: [[f32; 3]; 16] = [
            [0.93, 0.93, 0.93], // neutral gray
            [0.90, 0.85, 0.75], // warm plaster
            [0.75, 0.80, 0.90], // cool slate
            [0.60, 0.42, 0.25], // wood brown
            [0.72, 0.36, 0.28], // brick red
            [0.85, 0.65, 0.30], // ochre
            [0.45, 0.50, 0.25], // olive
            [0.30, 0.55, 0.35], // moss
            [0.25, 0.55, 0.55], // teal
            [0.35, 0.40, 0.70], // blue
            [0.55, 0.35, 0.65], // purple
            [0.80, 0.45, 0.55], // rose
            [0.90, 0.80, 0.55], // sand
            [0.95, 0.90, 0.80], // bone
            [1.00, 0.60, 0.20], // accent orange
            [0.30, 0.80, 1.00], // accent cyan
        ];
        let dark = [0.02f32, 0.02, 0.03];
        let mut colors = Vec::with_capacity(256);
        for ramp in RAMPS {
            for i in 0..16 {
                let shade = ((i as f32 + 1.0) / 16.0).powf(1.3);
                let c = |k: usize| ((dark[k] + (ramp[k] - dark[k]) * shade) * 255.0).round() as u8;
                colors.push([c(0), c(1), c(2)]);
            }
        }
        Palette(colors)
    }

    pub fn nearest(&self, rgb: [u8; 3]) -> u8 {
        let mut best = 0usize;
        let mut best_d = u32::MAX;
        for (i, c) in self.0.iter().enumerate() {
            let d = (0..3)
                .map(|k| (c[k] as i32 - rgb[k] as i32).pow(2) as u32)
                .sum::<u32>();
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        best as u8
    }

    pub fn to_lmp(&self) -> Vec<u8> {
        self.0.iter().flatten().copied().collect()
    }
}

pub struct Texture {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// Palette indices for mip levels 0..4 (full, 1/2, 1/4, 1/8).
    pub mips: [Vec<u8>; 4],
}

/// What the compilers look up by name: a name starting with `sky` is a sky surface to
/// qbsp and light; `skip`, `clip` and `trigger` are theirs too. Flat colours, for the editor.
pub const TOOLS: [(&str, [u8; 3]); 4] = [
    ("sky_day", [120, 163, 230]),
    ("skip", [140, 140, 51]),
    ("clip", [140, 51, 140]),
    ("trigger", [51, 140, 140]),
];

/// A square picture shrunk to `to` a side: every pixel of the result the plain mean of
/// the source's that lie under it, in whole numbers, so every machine makes the same.
fn shrink(rgb: &[u8], from: u32, to: u32) -> Vec<[u8; 3]> {
    fn gcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { gcd(b, a % b) }
    }
    // The source seen `m` times finer divides into `to` boxes of `k` a side.
    let m = to / gcd(from, to);
    let k = from * m / to;
    let mut out = Vec::with_capacity((to * to) as usize);
    for y in 0..to {
        for x in 0..to {
            let mut sum = [0u32; 3];
            for v in y * k..(y + 1) * k {
                for u in x * k..(x + 1) * k {
                    let at = (((v / m) * from + u / m) * 3) as usize;
                    for c in 0..3 {
                        sum[c] += rgb[at + c] as u32;
                    }
                }
            }
            let n = k * k;
            out.push([
                ((sum[0] + n / 2) / n) as u8,
                ((sum[1] + n / 2) / n) as u8,
                ((sum[2] + n / 2) / n) as u8,
            ]);
        }
    }
    out
}

/// A stand-in from its colours at full size: the four levels a WAD keeps, in the palette.
pub fn stand_in(name: &str, side: u32, level: Vec<[u8; 3]>, pal: &Palette) -> Texture {
    assert!(
        side.is_multiple_of(16),
        "{name}: a WAD texture's side is a multiple of 16"
    );
    let flat: Vec<u8> = level.iter().flatten().copied().collect();
    let mut mips: [Vec<u8>; 4] = Default::default();
    for (i, mip) in mips.iter_mut().enumerate() {
        let s = side >> i;
        *mip = shrink(&flat, side, s)
            .into_iter()
            .map(|c| pal.nearest(c))
            .collect();
    }
    Texture {
        name: name.to_owned(),
        width: side,
        height: side,
        mips,
    }
}

/// Every texture of the WAD: a stand-in for each tile and for each older name, then the
/// tools'.
pub fn textures(dir: &Path, pal: &Palette) -> Result<Vec<Texture>> {
    let table = crate::tiles::Table::load(dir)?;
    let bad = table.problems();
    if !bad.is_empty() {
        bail!("textures.toml:\n  {}", bad.join("\n  "));
    }
    let mut made: std::collections::BTreeMap<&str, Vec<[u8; 3]>> = Default::default();
    let mut out = Vec::new();
    for (name, row) in table.names() {
        let side = row.span as u32;
        if !made.contains_key(row.name.as_str()) {
            let img = crate::tiles::picture(dir, row)?;
            made.insert(
                &row.name,
                shrink(img.as_raw(), crate::tiles::SOURCE_SIDE, side),
            );
        }
        out.push(stand_in(name, side, made[row.name.as_str()].clone(), pal));
    }
    for (name, colour) in TOOLS {
        let level = vec![colour; (TOOL_SIZE * TOOL_SIZE) as usize];
        out.push(stand_in(name, TOOL_SIZE, level, pal));
    }
    Ok(out)
}

fn name16(name: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    let bytes = name.as_bytes();
    assert!(
        bytes.len() <= 15,
        "texture name {name} longer than 15 bytes"
    );
    out[..bytes.len()].copy_from_slice(bytes);
    out
}

/// Serialize textures into a WAD2 archive.
pub fn write_wad(textures: &[Texture]) -> Vec<u8> {
    let mut out = vec![0u8; 12];
    let mut entries: Vec<(u32, u32, [u8; 16])> = Vec::new();
    for t in textures {
        let filepos = out.len() as u32;
        let (w, h) = (t.width, t.height);
        let mut mip = Vec::new();
        mip.extend_from_slice(&name16(&t.name));
        mip.extend_from_slice(&w.to_le_bytes());
        mip.extend_from_slice(&h.to_le_bytes());
        let mut ofs = MIPTEX_HEADER;
        for level in 0..4u32 {
            mip.extend_from_slice(&ofs.to_le_bytes());
            ofs += (w >> level) * (h >> level);
        }
        for level in &t.mips {
            mip.extend_from_slice(level);
        }
        out.extend_from_slice(&mip);
        entries.push((filepos, mip.len() as u32, name16(&t.name)));
    }
    let infotableofs = out.len() as u32;
    for (filepos, size, name) in &entries {
        out.extend_from_slice(&(*filepos as i32).to_le_bytes());
        out.extend_from_slice(&(*size as i32).to_le_bytes());
        out.extend_from_slice(&(*size as i32).to_le_bytes());
        out.push(WAD_MIPTEX_TYPE);
        out.push(0);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name);
    }
    out[0..4].copy_from_slice(b"WAD2");
    out[4..8].copy_from_slice(&(entries.len() as i32).to_le_bytes());
    out[8..12].copy_from_slice(&(infotableofs as i32).to_le_bytes());
    out
}

pub fn make(out: &Path, palette_path: &Path, tiles: &Path) -> Result<()> {
    let pal = Palette::generate();
    let textures = textures(tiles, &pal)?;
    let wad = write_wad(&textures);
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir)?;
    }
    if let Some(dir) = palette_path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(palette_path, pal.to_lmp())
        .with_context(|| format!("writing {}", palette_path.display()))?;
    fs::write(out, &wad).with_context(|| format!("writing {}", out.display()))?;
    println!(
        "wad make: {} textures (each its tile's span a side), {} bytes -> {}; palette -> {}",
        textures.len(),
        wad.len(),
        out.display(),
        palette_path.display()
    );
    Ok(())
}

fn le_i32(b: &[u8], at: usize) -> Result<i32> {
    let s: [u8; 4] = b.get(at..at + 4).context("truncated WAD")?.try_into()?;
    Ok(i32::from_le_bytes(s))
}

pub fn list(path: &Path) -> Result<()> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    if bytes.len() < 12 || &bytes[0..4] != b"WAD2" {
        bail!("{} is not a WAD2 file", path.display());
    }
    let n = le_i32(&bytes, 4)? as usize;
    let table = le_i32(&bytes, 8)? as usize;
    for i in 0..n {
        let e = table + i * 32;
        let filepos = le_i32(&bytes, e)? as usize;
        let size = le_i32(&bytes, e + 4)?;
        let name_bytes = bytes
            .get(e + 16..e + 32)
            .context("truncated WAD info table")?;
        let name = String::from_utf8_lossy(name_bytes)
            .trim_end_matches('\0')
            .to_owned();
        let w = le_i32(&bytes, filepos + 16)?;
        let h = le_i32(&bytes, filepos + 20)?;
        println!("{name:<16} {w:>4}x{h:<4} {size} bytes");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_has_256_distinct_entries_and_is_deterministic() {
        let a = Palette::generate();
        let b = Palette::generate();
        assert_eq!(a.0.len(), 256);
        assert_eq!(a.to_lmp(), b.to_lmp());
        let mut sorted = a.0.clone();
        sorted.sort();
        sorted.dedup();
        assert!(
            sorted.len() > 240,
            "palette has too many duplicate colours: {}",
            sorted.len()
        );
    }

    #[test]
    fn a_picture_shrinks_to_the_mean_of_what_lies_under_each_pixel() {
        // 4 a side to 2: each result pixel is the mean of a 2x2 box.
        let mut src = Vec::new();
        for i in 0..16u8 {
            src.extend_from_slice(&[i * 10, 0, 255]);
        }
        let out = shrink(&src, 4, 2);
        assert_eq!(out[0], [25, 0, 255]); // (0 + 10 + 40 + 50) / 4
        assert_eq!(out[3], [125, 0, 255]);
        // 8 a side to 3 (as 512 to 192): flat stays flat, and the size is right.
        let flat = vec![77u8; 8 * 8 * 3];
        let out = shrink(&flat, 8, 3);
        assert_eq!(out.len(), 9);
        assert!(out.iter().all(|c| *c == [77; 3]));
        assert_eq!(shrink(&vec![9u8; 512 * 512 * 3], 512, 192).len(), 192 * 192);
    }

    #[test]
    fn the_wad_holds_a_stand_in_for_every_name_a_map_may_use() {
        let pal = Palette::generate();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/textures");
        let textures = textures(&dir, &pal).unwrap();
        let table = crate::tiles::Table::load(&dir).unwrap();
        assert_eq!(
            textures.len(),
            table.tile.len() + table.alias.len() + TOOLS.len()
        );
        for (name, row) in table.names() {
            let t = textures.iter().find(|t| t.name == name).unwrap();
            assert_eq!(
                t.width, row.span as u32,
                "{name}: its stand-in is its span a side"
            );
            assert_eq!(t.mips[0].len(), (t.width * t.width) as usize);
            assert_eq!(t.mips[3].len(), ((t.width / 8) * (t.width / 8)) as usize);
        }
        for old in ["wall_brick", "floor_stone", "trim_dark", "sky_day", "clip"] {
            assert!(textures.iter().any(|t| t.name == old), "{old}");
        }
        let wad = write_wad(&textures);
        assert_eq!(&wad[0..4], b"WAD2");
        let n = i32::from_le_bytes(wad[4..8].try_into().unwrap());
        assert_eq!(n as usize, textures.len());
        let table = i32::from_le_bytes(wad[8..12].try_into().unwrap()) as usize;
        assert_eq!(table + 32 * textures.len(), wad.len());
        let committed = std::fs::read(dir.join("base.wad")).unwrap();
        assert!(
            wad == committed,
            "assets/textures/base.wad is not what `gm-tools wad make` writes"
        );
    }
}
