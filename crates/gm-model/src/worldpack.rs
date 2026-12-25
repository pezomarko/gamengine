//! The world's tiles as the client reads them (CONTENT.md 15): a tile is a square picture
//! that repeats over the faces of a map which name it, kept as compressed mip levels.
//!
//! - `<name>.gmt`, `<name>.etc.gmt`: the base chain, [`BASE_SIDE`] a side down to 4, in
//!   BC1 and in ETC2. All a phone fetches.
//! - `<name>.hi.gmt`, `<name>.hi.etc.gmt`: the one level above it, [`HI_SIDE`] a side.
//!   The desktop tier fetches both and stacks them.
//! - `world.gmw`: the index: every tile's span and average colour (what its faces wear
//!   until its file has arrived), each file's size and SHA-256, and the names maps used
//!   before there were tiles with the tile each wears.

use crate::format::{TextureFormat, bc1_level_bytes};

pub const TILE_MAGIC: [u8; 4] = *b"GMT1";
pub const PACK_MAGIC: [u8; 4] = *b"GMW1";
/// The side of the base chain's first level.
pub const BASE_SIDE: u16 = 256;
/// The side of the level the `.hi` file holds.
pub const HI_SIDE: u16 = 512;
/// The smallest level a file holds: one block.
pub const SMALLEST: u16 = 4;
/// A BSP texture name holds fifteen characters.
pub const MAX_NAME: usize = 15;
/// The tiles an index holds, and so the pack (CONTENT.md 15.6): `[art] max_textures`, to
/// which a test ties it. The count is a u16 on disk; a client refuses an index of more.
pub const MAX_TILES: usize = 64;
pub const FILE: &str = "world.gmw";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PackError {
    #[error("not a tile file")]
    NotATile,
    #[error("not a pack index")]
    NotAPack,
    #[error("truncated")]
    Truncated,
    #[error("a tile of side {0} with {1} levels")]
    BadShape(u16, u8),
    #[error("a name of {0} bytes")]
    BadName(usize),
    #[error("{0} tiles")]
    TooMany(usize),
    #[error("trailing bytes")]
    Trailing,
}

/// One file: some levels of one tile, the largest first, each half the side of the one
/// before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    pub format: TextureFormat,
    /// The side of the first level.
    pub side: u16,
    pub levels: u8,
    pub data: Vec<u8>,
}

/// Bytes of `levels` levels from `side` down (BC1 and ETC2 both: eight bytes a block).
pub fn chain_bytes(side: u16, levels: u8) -> usize {
    (0..levels)
        .map(|i| {
            let s = (side >> i) as usize;
            bc1_level_bytes(s, s)
        })
        .sum()
}

/// Levels from `side` down to [`SMALLEST`].
pub fn levels_down(side: u16) -> u8 {
    (side.ilog2() - SMALLEST.ilog2() + 1) as u8
}

impl Tile {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + self.data.len());
        out.extend_from_slice(&TILE_MAGIC);
        out.push(self.format as u8);
        out.push(self.levels);
        out.extend_from_slice(&self.side.to_le_bytes());
        out.extend_from_slice(&self.data);
        out
    }

    pub fn decode(file: &[u8]) -> Result<Tile, PackError> {
        if file.len() < 8 || file[..4] != TILE_MAGIC {
            return Err(PackError::NotATile);
        }
        let format = TextureFormat::from_byte(file[4]).ok_or(PackError::NotATile)?;
        let levels = file[5];
        let side = u16::from_le_bytes([file[6], file[7]]);
        if !side.is_power_of_two()
            || !(SMALLEST..=HI_SIDE).contains(&side)
            || levels == 0
            || levels > levels_down(side)
        {
            return Err(PackError::BadShape(side, levels));
        }
        let data = &file[8..];
        match data.len().cmp(&chain_bytes(side, levels)) {
            std::cmp::Ordering::Less => Err(PackError::Truncated),
            std::cmp::Ordering::Greater => Err(PackError::Trailing),
            std::cmp::Ordering::Equal => Ok(Tile {
                format,
                side,
                levels,
                data: data.to_vec(),
            }),
        }
    }

    /// Level `i`: its side and its blocks.
    pub fn level(&self, i: u8) -> Option<(u16, &[u8])> {
        if i >= self.levels {
            return None;
        }
        let at = chain_bytes(self.side, i);
        let side = self.side >> i;
        let len = bc1_level_bytes(side as usize, side as usize);
        Some((side, &self.data[at..at + len]))
    }

    /// Level `i` as RGBA8, for a GPU that takes neither format.
    pub fn level_rgba(&self, i: u8) -> Option<(u16, Vec<u8>)> {
        let (side, blocks) = self.level(i)?;
        let s = side as usize;
        Some((
            side,
            match self.format {
                TextureFormat::Bc1Srgb => crate::bc1::decode(blocks, s, s),
                TextureFormat::Etc2Srgb => crate::etc::decode(blocks, s, s),
            },
        ))
    }
}

/// The name of a tile's file: the base chain or the level above it, in a format.
pub fn file_name(tile: &str, hi: bool, format: TextureFormat) -> String {
    let hi = if hi { ".hi" } else { "" };
    let etc = match format {
        TextureFormat::Bc1Srgb => "",
        TextureFormat::Etc2Srgb => ".etc",
    };
    format!("{tile}{hi}{etc}.gmt")
}

/// What the index knows of a file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileRef {
    pub bytes: u32,
    pub sha256: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    /// The world units one repeat covers.
    pub span: u16,
    /// The tile's average colour, sRGB.
    pub average: [u8; 3],
    /// The base chain and the level above it in BC1, then the same two in ETC2.
    pub files: [FileRef; 4],
}

impl Entry {
    pub fn file(&self, hi: bool, format: TextureFormat) -> &FileRef {
        let at = match format {
            TextureFormat::Bc1Srgb => 0,
            TextureFormat::Etc2Srgb => 2,
        };
        &self.files[at + hi as usize]
    }
}

/// `world.gmw`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pack {
    /// Sorted by name.
    pub tiles: Vec<Entry>,
    /// An older name and the tile it wears, sorted by the older name.
    pub aliases: Vec<(String, String)>,
}

fn put_name(out: &mut Vec<u8>, name: &str) {
    out.push(name.len() as u8);
    out.extend_from_slice(name.as_bytes());
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], PackError> {
        if self.0.len() < n {
            return Err(PackError::Truncated);
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    fn u16(&mut self) -> Result<u16, PackError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn name(&mut self) -> Result<String, PackError> {
        let n = self.take(1)?[0] as usize;
        if n == 0 || n > MAX_NAME {
            return Err(PackError::BadName(n));
        }
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| PackError::BadName(n))
    }
}

impl Pack {
    /// The tile a map's texture name wears: its own, or the one an older name stands for.
    pub fn find(&self, name: &str) -> Option<&Entry> {
        let name = self
            .aliases
            .binary_search_by(|(old, _)| old.as_str().cmp(name))
            .map(|i| self.aliases[i].1.as_str())
            .unwrap_or(name);
        self.tiles
            .binary_search_by(|t| t.name.as_str().cmp(name))
            .ok()
            .map(|i| &self.tiles[i])
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&PACK_MAGIC);
        out.extend_from_slice(&(self.tiles.len() as u16).to_le_bytes());
        for t in &self.tiles {
            put_name(&mut out, &t.name);
            out.extend_from_slice(&t.span.to_le_bytes());
            out.extend_from_slice(&t.average);
            for f in &t.files {
                out.extend_from_slice(&f.bytes.to_le_bytes());
                out.extend_from_slice(&f.sha256);
            }
        }
        out.extend_from_slice(&(self.aliases.len() as u16).to_le_bytes());
        for (old, tile) in &self.aliases {
            put_name(&mut out, old);
            put_name(&mut out, tile);
        }
        out
    }

    pub fn decode(file: &[u8]) -> Result<Pack, PackError> {
        if file.len() < 4 || file[..4] != PACK_MAGIC {
            return Err(PackError::NotAPack);
        }
        let mut r = Reader(&file[4..]);
        let count = r.u16()? as usize;
        if count > MAX_TILES {
            return Err(PackError::TooMany(count));
        }
        let mut tiles = Vec::with_capacity(count);
        for _ in 0..count {
            let name = r.name()?;
            let span = r.u16()?;
            let a = r.take(3)?;
            let average = [a[0], a[1], a[2]];
            let mut files = [FileRef::default(); 4];
            for f in &mut files {
                let b = r.take(4)?;
                f.bytes = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                f.sha256.copy_from_slice(r.take(32)?);
            }
            tiles.push(Entry {
                name,
                span,
                average,
                files,
            });
        }
        let count = r.u16()? as usize;
        if count > MAX_TILES * 4 {
            return Err(PackError::TooMany(count));
        }
        let mut aliases = Vec::with_capacity(count);
        for _ in 0..count {
            aliases.push((r.name()?, r.name()?));
        }
        if !r.0.is_empty() {
            return Err(PackError::Trailing);
        }
        tiles.sort_by(|a, b| a.name.cmp(&b.name));
        aliases.sort();
        Ok(Pack { tiles, aliases })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(side: u16, levels: u8) -> Tile {
        Tile {
            format: TextureFormat::Bc1Srgb,
            side,
            levels,
            data: (0..chain_bytes(side, levels)).map(|i| i as u8).collect(),
        }
    }

    #[test]
    fn a_tile_round_trips_and_its_levels_are_where_they_are() {
        let base = tile(BASE_SIDE, levels_down(BASE_SIDE));
        assert_eq!(base.levels, 7);
        assert_eq!(base.data.len(), 43_688);
        let back = Tile::decode(&base.encode()).unwrap();
        assert_eq!(back, base);
        let (side, blocks) = back.level(1).unwrap();
        assert_eq!((side, blocks.len()), (128, 8192));
        assert_eq!(blocks[0], (32_768 % 256) as u8);
        assert_eq!(back.level(6).unwrap().1.len(), 8);
        assert!(back.level(7).is_none());
        let hi = tile(HI_SIDE, 1);
        assert_eq!(hi.encode().len(), 8 + 131_072);
        assert_eq!(Tile::decode(&hi.encode()).unwrap(), hi);
    }

    #[test]
    fn a_tile_that_is_not_one_is_refused() {
        let good = tile(64, 2).encode();
        assert_eq!(
            Tile::decode(&good[..good.len() - 1]),
            Err(PackError::Truncated)
        );
        let mut long = good.clone();
        long.push(0);
        assert_eq!(Tile::decode(&long), Err(PackError::Trailing));
        let mut bad = good.clone();
        bad[0] = b'X';
        assert_eq!(Tile::decode(&bad), Err(PackError::NotATile));
        let mut bad = good.clone();
        bad[6..8].copy_from_slice(&100u16.to_le_bytes());
        assert_eq!(Tile::decode(&bad), Err(PackError::BadShape(100, 2)));
        let mut bad = good;
        bad[5] = 9;
        assert_eq!(Tile::decode(&bad), Err(PackError::BadShape(64, 9)));
    }

    #[test]
    fn the_index_round_trips_and_finds_a_tile_by_an_older_name() {
        let entry = |name: &str, n: u8| Entry {
            name: name.to_string(),
            span: 192,
            average: [n, n, n],
            files: [FileRef {
                bytes: n as u32,
                sha256: [n; 32],
            }; 4],
        };
        let pack = Pack {
            tiles: vec![entry("brick_red", 1), entry("cobble", 2)],
            aliases: vec![("wall_brick".to_string(), "brick_red".to_string())],
        };
        let back = Pack::decode(&pack.encode()).unwrap();
        assert_eq!(back, pack);
        assert_eq!(back.find("cobble").unwrap().average, [2; 3]);
        assert_eq!(back.find("wall_brick").unwrap().name, "brick_red");
        assert!(back.find("nothing").is_none());
        assert_eq!(
            file_name("cobble", false, TextureFormat::Bc1Srgb),
            "cobble.gmt"
        );
        assert_eq!(
            file_name("cobble", true, TextureFormat::Etc2Srgb),
            "cobble.hi.etc.gmt"
        );
        let bytes = pack.encode();
        assert_eq!(
            Pack::decode(&bytes[..bytes.len() - 3]),
            Err(PackError::Truncated)
        );
    }

    /// The index holds the names `[art]` lets the pack have (CONTENT.md 15.6), as the
    /// scenery's limits are `[art]`'s: an index of that many tiles is read, one of a tile
    /// more is refused.
    #[test]
    fn the_index_holds_what_the_art_budget_names() {
        let text =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../budgets.toml"))
                .expect("budgets.toml");
        let mut in_art = false;
        let mut names = None;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_art = line == "[art]";
            } else if in_art
                && let Some((key, value)) = line.split_once('=')
                && key.trim() == "max_textures"
            {
                names = value
                    .split('#')
                    .next()
                    .unwrap()
                    .trim()
                    .parse::<usize>()
                    .ok();
            }
        }
        assert_eq!(Some(MAX_TILES), names, "budgets.toml [art] max_textures");
        let pack = |n: usize| Pack {
            tiles: (0..n)
                .map(|i| Entry {
                    name: format!("t{i:02}"),
                    span: 64,
                    average: [0; 3],
                    files: [FileRef::default(); 4],
                })
                .collect(),
            aliases: Vec::new(),
        };
        let held = Pack::decode(&pack(MAX_TILES).encode()).unwrap();
        assert_eq!(held.tiles.len(), MAX_TILES);
        assert_eq!(
            Pack::decode(&pack(MAX_TILES + 1).encode()),
            Err(PackError::TooMany(MAX_TILES + 1))
        );
    }
}
