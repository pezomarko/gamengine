//! A tile's file (docs/WORLD.md 2.1): a header in the clear, then tagged sections deflated
//! together. The same tile always writes the same bytes.
//!
//! The header is 28 bytes, little-endian: `GMLT`, the format's version (u16), flags (u16),
//! the tile's column and row (i32), its side and spacing in units (u32), and the length of
//! the sections once inflated (u32). One flag is defined: [`FLAG_HALF`], the heights are
//! half units (a tile that rises more than 512 m); a reader refuses a tile with a flag it
//! does not know, so a reader of quarter units never misreads a tile of half units. Then
//! comes the zlib stream of the
//! sections, each a four-letter tag, its length (u32) and its bytes. A tag whose first letter
//! is a capital is needed to read the tile: a reader that does not know it refuses the tile.
//! A tag in small letters is not: a reader that does not know it skips it and says so in
//! [`Read::skipped`]. Sections are written in one order; a reader takes any.
//!
//! - `HGHT` (needed): the base in the tile's steps (i32: quarter units, or half units with
//!   [`FLAG_HALF`]), then every corner's rise over it in steps, row by row from the
//!   south-west, as what is left after a guess from the
//!   corners before it (west + south − south-west; west alone in the first row, south alone
//!   in the first column), wrapping in u16: the low bytes of all of them, then the high.
//! - `HOLE` (needed, written only when a cell is a hole): one bit a cell, row by row from the
//!   south-west, the lowest bit first.
//! - `SOLD` (needed, written only when a solid touches the tile): the solids whose bounds
//!   reach into the tile, each whole, so that a solid crossing a tile's edge is in the files
//!   of both tiles and arrives with either (docs/WORLD.md 14). A count (u32), then each
//!   solid: flags (u8: 1 clip; the roof in bits 1 and 2, 0 flat, 1 gable, 2 apex), its number
//!   of corners (u8), its origin (3 i32, units), its base and top (2 i32, quarter units),
//!   the roof's numbers (a gable: its eaves' side, u8, and its rise, i32; an apex: its place,
//!   2 i32, and its rise, i32; quarter units), then its corners (2 i32 each, quarter units).
//! - `kind` (not needed: the drawing and the lookups): each cell's ground kind, an index of
//!   the land's palette (u8), row by row from the south-west.
//! - `look` (not needed: the drawing): each solid's paints in the order of `SOLD`, its walls'
//!   and its roof's, indices of the land's palette (2 u8).
//! - `inst` (not needed: the drawing): the scenery placed by rule whose origin stands on the
//!   tile (a tree of a wood), each an instance of a model: a count (u32), then each one's
//!   model, an index of the land's models (u8), its origin in the land's frame (3 i32,
//!   quarter units), its yaw in tenths of a degree (u16, under 3,600) and its scale in
//!   thousandths (u16, not 0). What of it stops a body (a trunk) is a solid in `SOLD`.
//! - `shel` (not needed: the drawing, since 2026-12-25): a wood's far canopy shell over the
//!   tile's blocks of 64 m, the blocks the drawing's trees go by, so that a block's shell is
//!   drawn exactly when the block's trees are not (docs/WORLD.md 16): a count (u32), then each
//!   block's: its column and row within the tile (2 u8, from the south-west), its paint, an
//!   index of the land's palette (u8), which of its 8 by 8 cells of 8 m the shell covers (u64,
//!   row by row from the south-west, the lowest bit first), and its top at every corner of
//!   those cells, 9 by 9 (81 i32, quarter units in the land's frame, row by row from the
//!   south-west; a corner of no covered cell holds 0). Along the covered cells' outline the
//!   shell has a skirt down to the ground less 1 m, which the drawing makes from the tile's
//!   ground.
//! - `away` (not needed: the drawing, since 2026-12-26; written only when a solid of the tile
//!   has one that is not 0): each solid's distance in metres beyond which alone it is drawn,
//!   in the order of `SOLD` (u16 each): 0 drawn at every distance (as a solid without one),
//!   [`NEVER`] never drawn (a collider only). A box that a building's model stands over is
//!   drawn only beyond the model's reach, where the model is not (docs/WORLD.md 14).
//! - `near` (not needed: the drawing, since 2026-12-26; written only when an instance of the
//!   tile has one that is not 0): each instance's reach in metres, in the order of `inst`
//!   (u16 each): 0 the model's own rule (a tree's bands), else the instance is drawn only
//!   within it.

use thiserror::Error;

use crate::solid::{Roof, Solid, SolidError};
use crate::tile::{Scale, Tile, TileError, check_grid, samples};

pub const MAGIC: [u8; 4] = *b"GMLT";
pub const VERSION: u16 = 1;
pub const HEADER_BYTES: usize = 28;
/// The header's flag for a tile whose heights are half units.
pub const FLAG_HALF: u16 = 1;
/// Every flag this build knows.
const FLAGS_KNOWN: u16 = FLAG_HALF;
/// The most bytes what stands on a tile may add to its sections: its solids, their paints,
/// its scenery, and any section this build does not know. 1 MiB, 21 times what the pair's
/// densest tile holds (48,564 bytes for 666 trunks: docs/WORLD.md 14).
pub const MAX_EXTRA_BYTES: u32 = 1 << 20;

/// The most bytes the sections of a tile of `cells` cells a side may inflate to, and so the
/// most a damaged tile can make a reader hold: what its grid's own sections are (its
/// heights, holes and kinds: 13,062 bytes at 64 cells a side, 3.3 MB at the 1,024 a tile may
/// have) and [`MAX_EXTRA_BYTES`]. A tile that would hold more is not written.
pub fn max_body_bytes(cells: u32) -> u32 {
    let grid = 4 + 2 * samples(cells) + hole_bytes(cells) + (cells as usize).pow(2);
    grid as u32 + MAX_EXTRA_BYTES
}
/// The heights (needed).
pub const HEIGHTS: [u8; 4] = *b"HGHT";
/// The hole mask (needed: the collider leaves holes out).
pub const HOLES: [u8; 4] = *b"HOLE";
/// The solids that touch the tile (needed: they collide).
pub const SOLIDS: [u8; 4] = *b"SOLD";
/// Each cell's ground kind (not needed: a zone that does not know it skips it).
pub const KINDS: [u8; 4] = *b"kind";
/// Each solid's paints (not needed).
pub const LOOKS: [u8; 4] = *b"look";
/// The scenery placed by rule on the tile (not needed).
pub const INSTANCES: [u8; 4] = *b"inst";
/// The far canopy shells (not needed).
pub const SHELLS: [u8; 4] = *b"shel";
/// Each solid's distance beyond which alone it is drawn (not needed).
pub const AWAY: [u8; 4] = *b"away";
/// Each instance's reach (not needed).
pub const NEAR: [u8; 4] = *b"near";
/// A solid's distance of `away` that it is never drawn within: a collider only.
pub const NEVER: u16 = u16::MAX;
/// A shell's block: 64 m, of 8 by 8 cells of 8 m, and so 9 by 9 corners.
pub const SHELL_BLOCK_U: u32 = 2048;
pub const SHELL_CELLS: usize = 8;
pub const SHELL_CORNERS: usize = (SHELL_CELLS + 1) * (SHELL_CELLS + 1);
/// The bytes of one instance in `inst`.
const INSTANCE_BYTES: usize = 17;
/// miniz_oxide's level: a tile is written once and fetched many times.
const LEVEL: u8 = 9;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FileError {
    #[error("The file is {0} bytes long; a land tile's header alone is 28.")]
    Short(usize),
    #[error("The file does not begin with GMLT, so it is not a land tile.")]
    Magic,
    #[error("The tile's format is version {0}; this build reads version 1.")]
    Version(u16),
    #[error("The tile's header sets flags {0:#06x}, which this build does not know.")]
    Flags(u16),
    #[error(
        "The tile's sections are {said} bytes; a tile of {cells} cells a side holds at most \
         {most}: its heights, holes and kinds, and 1,048,576 for what stands on it."
    )]
    BodyLength { said: u32, cells: u32, most: u32 },
    #[error("The tile's sections do not inflate: the file is cut short or damaged.")]
    Inflate,
    #[error("The tile's sections inflate to {got} bytes where its header says {said}.")]
    BodySize { said: u32, got: usize },
    #[error("The section header at byte {0} of the tile's sections runs past their end.")]
    SectionHeader(usize),
    #[error("Section {tag} at byte {at} says it holds {len} bytes, more than are left.")]
    SectionLength { tag: String, at: usize, len: u32 },
    #[error("A section's tag, {0:?}, is not four letters.")]
    Tag([u8; 4]),
    #[error("The tile has two {0} sections.")]
    Twice(String),
    #[error("The tile has no HGHT section, so it has no ground.")]
    NoHeights,
    #[error(
        "The tile has a section {0} that this build does not know; its tag begins with a \
         capital, so it is needed to read the tile, and the tile is refused."
    )]
    Needed(String),
    #[error("Section {tag} holds {got} bytes where a tile of {cells} cells a side needs {want}.")]
    SectionSize {
        tag: String,
        cells: u32,
        got: usize,
        want: usize,
    },
    #[error("Section HOLE marks cells past the tile's last one.")]
    HolePadding,
    #[error("{0}")]
    Tile(#[from] TileError),
    #[error("Solid {index} of the tile cannot be made. {error}")]
    Solid { index: usize, error: SolidError },
    #[error("Solid {0} of the tile lies wholly outside the tile.")]
    SolidOutside(usize),
    #[error("Solid {index} of the tile has flags {flags:#04x}, which this build does not know.")]
    SolidFlags { index: usize, flags: u8 },
    #[error("Section SOLD is cut short in solid {0}, or holds bytes after its last.")]
    SolidCut(usize),
    #[error("The tile holds {solids} solids but paints for {looks}.")]
    Looks { solids: usize, looks: usize },
    #[error(
        "Instance {0} of the tile has its origin outside the tile, a yaw of 3,600 tenths or \
         more, or a scale of 0."
    )]
    Instance(usize),
    #[error("Section inst is cut short, or holds bytes after its last instance.")]
    InstancesCut,
    #[error(
        "Shell {0} of the tile is of a block outside the tile, or holds a top at other than \
         its 81 corners."
    )]
    Shell(usize),
    #[error("Section shel is cut short, or holds bytes after its last shell.")]
    ShellsCut,
    #[error(
        "The tile holds {solids} solids but distances to be drawn beyond for {got}: none of \
         them, or one each."
    )]
    Away { solids: usize, got: usize },
    #[error(
        "The tile holds {instances} instances but reaches for {got}: none of them, or one each."
    )]
    Near { instances: usize, got: usize },
}

/// A wood's far canopy shell over one block of 64 m of a tile (`shel`, docs/WORLD.md 16).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Shell {
    /// The block's column and row within the tile, from the south-west.
    pub block: [u8; 2],
    /// Its paint: an index of the land's palette.
    pub paint: u8,
    /// Which of the block's 8 by 8 cells of 8 m it covers, row by row from the south-west, the
    /// lowest bit first.
    pub cells: u64,
    /// Its top at every corner of the block's cells, 9 by 9, row by row from the south-west,
    /// in quarter units in the land's frame (0 at a corner of no covered cell).
    pub top: Vec<i32>,
}

/// A model placed by rule (a tree of a wood): what the drawing needs of it. What of it stops
/// a body is a solid of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instance {
    /// An index of the land's models (`Manifest::models`).
    pub model: u8,
    /// Its origin in the land's frame, in quarter units: the model's foot.
    pub at: [i32; 3],
    /// Its yaw in tenths of a degree, counter-clockwise from east: under 3,600.
    pub yaw: u16,
    /// Its scale in thousandths: not 0.
    pub scale: u16,
}

impl Instance {
    /// Whether the instance's origin stands on the tile whose south-west corner is `corner`
    /// (units) and side `side`: its west and south edges included, its east and north not, so
    /// that every instance is on one tile.
    pub fn on(&self, corner: [i64; 2], side: u32) -> bool {
        (0..2).all(|a| {
            let q = i64::from(self.at[a]);
            q >= corner[a] * 4 && q < (corner[a] + i64::from(side)) * 4
        })
    }
}

/// What a tile's file holds besides its ground.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TileData {
    /// The solids that touch the tile, each whole (`Solid::touches`).
    pub solids: Vec<Solid>,
    /// Each solid's paints, in the order of `solids`: none, or one each.
    pub looks: Vec<Look>,
    /// Each cell's ground kind, row by row from the south-west: none, or one a cell.
    pub kinds: Vec<u8>,
    /// The scenery placed by rule whose origin stands on the tile (`Instance::on`).
    pub instances: Vec<Instance>,
    /// The far canopy shells over the tile's blocks of 64 m.
    pub shells: Vec<Shell>,
    /// Each solid's distance in metres beyond which alone it is drawn, in the order of
    /// `solids`: none (every one drawn at every distance), or one each; 0 drawn at every
    /// distance, [`NEVER`] never drawn (a collider only). Read back as none when every one is
    /// 0.
    pub beyond_m: Vec<u16>,
    /// Each instance's reach in metres, in the order of `instances`: none, or one each; 0 the
    /// model's own rule, else the instance is drawn only within it. Read back as none when
    /// every one is 0.
    pub within_m: Vec<u16>,
}

impl TileData {
    /// The distance in metres beyond which alone solid `k` is drawn (0: at every distance).
    pub fn beyond(&self, k: usize) -> u16 {
        self.beyond_m.get(k).copied().unwrap_or(0)
    }

    /// The reach in metres of instance `k` (0: its model's own rule).
    pub fn within(&self, k: usize) -> u16 {
        self.within_m.get(k).copied().unwrap_or(0)
    }
}

/// A solid's paints: indices of the land's palette.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Look {
    pub walls: u8,
    pub roof: u8,
}

/// What [`read`] found in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub tile: Tile,
    pub data: TileData,
    /// The sections in small letters that this build does not know, skipped, in file order.
    pub skipped: Vec<[u8; 4]>,
}

/// The file of a tile with nothing on it.
pub fn write(tile: &Tile) -> Vec<u8> {
    write_with(tile, &TileData::default()).expect("a tile with nothing on it is always written")
}

/// The file of a tile and what it holds, or why they cannot be written: a solid that breaks
/// a rule or does not touch the tile, or paints or kinds that do not match.
pub fn write_with(tile: &Tile, data: &TileData) -> Result<Vec<u8>, FileError> {
    check_data(tile, data)?;
    let cells = tile.cells();
    let mut heights = Vec::with_capacity(4 + 2 * samples(cells));
    heights.extend_from_slice(&tile.base_steps().to_le_bytes());
    let rise = tile.rises();
    let left: Vec<u16> = (0..rise.len())
        .map(|k| rise[k].wrapping_sub(guess(rise, k, cells)))
        .collect();
    heights.extend(left.iter().map(|&r| r as u8));
    heights.extend(left.iter().map(|&r| (r >> 8) as u8));
    let mut body = Vec::new();
    section(&mut body, HEIGHTS, &heights);
    if tile.has_holes() {
        let bytes: Vec<u8> = tile
            .hole_words()
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .take(hole_bytes(cells))
            .collect();
        section(&mut body, HOLES, &bytes);
    }
    if !data.solids.is_empty() {
        section(&mut body, SOLIDS, &encode_solids(&data.solids));
    }
    if !data.kinds.is_empty() {
        section(&mut body, KINDS, &data.kinds);
    }
    if !data.looks.is_empty() {
        let bytes: Vec<u8> = data.looks.iter().flat_map(|l| [l.walls, l.roof]).collect();
        section(&mut body, LOOKS, &bytes);
    }
    if !data.instances.is_empty() {
        let mut bytes = Vec::with_capacity(4 + INSTANCE_BYTES * data.instances.len());
        bytes.extend_from_slice(&(data.instances.len() as u32).to_le_bytes());
        for i in &data.instances {
            bytes.push(i.model);
            for v in i.at {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            bytes.extend_from_slice(&i.yaw.to_le_bytes());
            bytes.extend_from_slice(&i.scale.to_le_bytes());
        }
        section(&mut body, INSTANCES, &bytes);
    }
    if !data.shells.is_empty() {
        let mut bytes = Vec::with_capacity(4 + (11 + 4 * SHELL_CORNERS) * data.shells.len());
        bytes.extend_from_slice(&(data.shells.len() as u32).to_le_bytes());
        for s in &data.shells {
            bytes.extend_from_slice(&s.block);
            bytes.push(s.paint);
            bytes.extend_from_slice(&s.cells.to_le_bytes());
            for v in &s.top {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        section(&mut body, SHELLS, &bytes);
    }
    for (tag, list) in [(AWAY, &data.beyond_m), (NEAR, &data.within_m)] {
        if list.iter().any(|&m| m != 0) {
            let bytes: Vec<u8> = list.iter().flat_map(|m| m.to_le_bytes()).collect();
            section(&mut body, tag, &bytes);
        }
    }
    // What no reader would read is not written.
    let (said, most) = (
        u32::try_from(body.len()).unwrap_or(u32::MAX),
        max_body_bytes(cells),
    );
    if said > most {
        return Err(FileError::BodyLength { said, cells, most });
    }
    let mut out = Vec::with_capacity(HEADER_BYTES + body.len() / 2);
    let flags = match tile.scale() {
        Scale::Quarter => 0,
        Scale::Half => FLAG_HALF,
    };
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&tile.at()[0].to_le_bytes());
    out.extend_from_slice(&tile.at()[1].to_le_bytes());
    out.extend_from_slice(&tile.side().to_le_bytes());
    out.extend_from_slice(&tile.spacing().to_le_bytes());
    out.extend_from_slice(&said.to_le_bytes());
    out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&body, LEVEL));
    Ok(out)
}

/// Whether what a tile's file is to hold can be written with it.
fn check_data(tile: &Tile, data: &TileData) -> Result<(), FileError> {
    for (index, s) in data.solids.iter().enumerate() {
        s.check()
            .map_err(|error| FileError::Solid { index, error })?;
        if !s.touches(tile.corner(), tile.side()) {
            return Err(FileError::SolidOutside(index));
        }
    }
    if !data.looks.is_empty() && data.looks.len() != data.solids.len() {
        return Err(FileError::Looks {
            solids: data.solids.len(),
            looks: data.looks.len(),
        });
    }
    let cells = (tile.cells() as usize).pow(2);
    if !data.kinds.is_empty() && data.kinds.len() != cells {
        return Err(FileError::SectionSize {
            tag: name(KINDS),
            cells: tile.cells(),
            got: data.kinds.len(),
            want: cells,
        });
    }
    if !data.beyond_m.is_empty() && data.beyond_m.len() != data.solids.len() {
        return Err(FileError::Away {
            solids: data.solids.len(),
            got: data.beyond_m.len(),
        });
    }
    if !data.within_m.is_empty() && data.within_m.len() != data.instances.len() {
        return Err(FileError::Near {
            instances: data.instances.len(),
            got: data.within_m.len(),
        });
    }
    if let Some(k) = data
        .instances
        .iter()
        .position(|i| !i.on(tile.corner(), tile.side()) || i.yaw >= 3600 || i.scale == 0)
    {
        return Err(FileError::Instance(k));
    }
    let blocks = tile.side() / SHELL_BLOCK_U;
    if let Some(k) = data.shells.iter().position(|s| {
        u32::from(s.block[0]) >= blocks
            || u32::from(s.block[1]) >= blocks
            || s.top.len() != SHELL_CORNERS
    }) {
        return Err(FileError::Shell(k));
    }
    Ok(())
}

/// A tile from its file, or the sentence that says why the file is refused.
pub fn read(file: &[u8]) -> Result<Read, FileError> {
    if file.len() < HEADER_BYTES {
        return Err(FileError::Short(file.len()));
    }
    if file[..4] != MAGIC {
        return Err(FileError::Magic);
    }
    let u16_at = |k: usize| u16::from_le_bytes([file[k], file[k + 1]]);
    let u32_at = |k: usize| u32::from_le_bytes([file[k], file[k + 1], file[k + 2], file[k + 3]]);
    if u16_at(4) != VERSION {
        return Err(FileError::Version(u16_at(4)));
    }
    if u16_at(6) & !FLAGS_KNOWN != 0 {
        return Err(FileError::Flags(u16_at(6)));
    }
    let scale = if u16_at(6) & FLAG_HALF != 0 {
        Scale::Half
    } else {
        Scale::Quarter
    };
    let at = [u32_at(8) as i32, u32_at(12) as i32];
    let (side, spacing) = (u32_at(16), u32_at(20));
    let cells = check_grid(at, side, spacing)?;
    let said = u32_at(24);
    let most = max_body_bytes(cells);
    if said > most {
        return Err(FileError::BodyLength { said, cells, most });
    }
    let body = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(
        &file[HEADER_BYTES..],
        said as usize,
    )
    .map_err(|_| FileError::Inflate)?;
    if body.len() != said as usize {
        return Err(FileError::BodySize {
            said,
            got: body.len(),
        });
    }
    let (mut heights, mut holes, mut skipped) = (None, None, Vec::new());
    let (mut solids, mut kinds, mut looks, mut instances) = (None, None, None, None);
    let (mut shells, mut away, mut near) = (None, None, None);
    let mut k = 0;
    while k < body.len() {
        let Some(head) = body.get(k..k + 8) else {
            return Err(FileError::SectionHeader(k));
        };
        let tag: [u8; 4] = [head[0], head[1], head[2], head[3]];
        let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        // What is left after the header, compared with the length, so that no sum can pass
        // a 32-bit `usize` (a damaged length near 4 GiB on a browser's build).
        let left = body.len() - (k + 8);
        let Some(bytes) = usize::try_from(len)
            .ok()
            .filter(|&n| n <= left)
            .map(|n| &body[k + 8..k + 8 + n])
        else {
            return Err(FileError::SectionLength {
                tag: name(tag),
                at: k,
                len,
            });
        };
        if !tag.iter().all(u8::is_ascii_alphanumeric) || !tag[0].is_ascii_alphabetic() {
            return Err(FileError::Tag(tag));
        }
        let slot = match tag {
            HEIGHTS => &mut heights,
            HOLES => &mut holes,
            SOLIDS => &mut solids,
            KINDS => &mut kinds,
            LOOKS => &mut looks,
            INSTANCES => &mut instances,
            SHELLS => &mut shells,
            AWAY => &mut away,
            NEAR => &mut near,
            t if t[0].is_ascii_uppercase() => return Err(FileError::Needed(name(t))),
            t => {
                skipped.push(t);
                k += 8 + bytes.len();
                continue;
            }
        };
        if slot.replace(bytes).is_some() {
            return Err(FileError::Twice(name(tag)));
        }
        k += 8 + bytes.len();
    }
    let heights = heights.ok_or(FileError::NoHeights)?;
    let quarters = decode_heights(heights, cells, scale)?;
    let mut tile = Tile::scaled(at, side, spacing, scale, &quarters)?;
    if let Some(bytes) = holes {
        decode_holes(&mut tile, bytes)?;
    }
    let mut data = TileData::default();
    if let Some(bytes) = solids {
        data.solids = decode_solids(bytes)?;
    }
    if let Some(bytes) = kinds {
        data.kinds = bytes.to_vec();
    }
    if let Some(bytes) = looks {
        if bytes.len() % 2 != 0 {
            return Err(FileError::Looks {
                solids: data.solids.len(),
                looks: bytes.len() / 2,
            });
        }
        data.looks = bytes
            .chunks(2)
            .map(|p| Look {
                walls: p[0],
                roof: p[1],
            })
            .collect();
    }
    if let Some(bytes) = instances {
        data.instances = decode_instances(bytes)?;
    }
    if let Some(bytes) = shells {
        data.shells = decode_shells(bytes)?;
    }
    let metres = |bytes: &[u8]| -> Vec<u16> {
        bytes
            .chunks(2)
            .map(|p| u16::from_le_bytes([p[0], p.get(1).copied().unwrap_or(0)]))
            .collect()
    };
    if let Some(bytes) = away {
        if bytes.len() % 2 != 0 {
            return Err(FileError::Away {
                solids: data.solids.len(),
                got: bytes.len() / 2,
            });
        }
        data.beyond_m = metres(bytes);
    }
    if let Some(bytes) = near {
        if bytes.len() % 2 != 0 {
            return Err(FileError::Near {
                instances: data.instances.len(),
                got: bytes.len() / 2,
            });
        }
        data.within_m = metres(bytes);
    }
    // Every one 0 is none (as it is written).
    if data.beyond_m.iter().all(|&m| m == 0) {
        data.beyond_m.clear();
    }
    if data.within_m.iter().all(|&m| m == 0) {
        data.within_m.clear();
    }
    check_data(&tile, &data)?;
    Ok(Read {
        tile,
        data,
        skipped,
    })
}

/// The roof's kind in a solid's flags.
const ROOF_SHIFT: u8 = 1;
const FLAG_CLIP: u8 = 1;

fn encode_solids(solids: &[Solid]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(solids.len() as u32).to_le_bytes());
    for s in solids {
        let roof = match s.roof {
            Roof::Flat => 0,
            Roof::Gable { .. } => 1,
            Roof::Apex { .. } => 2,
        };
        out.push((u8::from(s.clip) * FLAG_CLIP) | (roof << ROOF_SHIFT));
        out.push(s.corners.len() as u8);
        for v in s.at.iter().chain([&s.base, &s.top]) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        match s.roof {
            Roof::Flat => {}
            Roof::Gable { eaves, rise } => {
                out.push(eaves);
                out.extend_from_slice(&rise.to_le_bytes());
            }
            Roof::Apex { at, rise } => {
                for v in [at[0], at[1], rise] {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        for c in &s.corners {
            out.extend_from_slice(&c[0].to_le_bytes());
            out.extend_from_slice(&c[1].to_le_bytes());
        }
    }
    out
}

/// Reads whole numbers off a section, or says where it is cut short.
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
    solid: usize,
}

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], FileError> {
        let b = self
            .bytes
            .get(self.at..self.at + N)
            .ok_or(FileError::SolidCut(self.solid))?;
        self.at += N;
        Ok(b.try_into().expect("N bytes"))
    }

    fn u8(&mut self) -> Result<u8, FileError> {
        Ok(self.take::<1>()?[0])
    }

    fn i32(&mut self) -> Result<i32, FileError> {
        Ok(i32::from_le_bytes(self.take::<4>()?))
    }
}

fn decode_solids(bytes: &[u8]) -> Result<Vec<Solid>, FileError> {
    let mut c = Cursor {
        bytes,
        at: 0,
        solid: 0,
    };
    let count = u32::from_le_bytes(c.take::<4>()?) as usize;
    // Each solid is at least 3 corners and 22 bytes more: a count past what the bytes can
    // hold is refused before anything is made of it.
    if count > bytes.len() / 46 + 1 {
        return Err(FileError::SolidCut(0));
    }
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        c.solid = index;
        let flags = c.u8()?;
        let corners = usize::from(c.u8()?);
        if flags & !(FLAG_CLIP | 3 << ROOF_SHIFT) != 0 || flags >> ROOF_SHIFT == 3 {
            return Err(FileError::SolidFlags { index, flags });
        }
        let at = [c.i32()?, c.i32()?, c.i32()?];
        let (base, top) = (c.i32()?, c.i32()?);
        let roof = match flags >> ROOF_SHIFT {
            0 => Roof::Flat,
            1 => Roof::Gable {
                eaves: c.u8()?,
                rise: c.i32()?,
            },
            _ => Roof::Apex {
                at: [c.i32()?, c.i32()?],
                rise: c.i32()?,
            },
        };
        let corners = (0..corners)
            .map(|_| Ok([c.i32()?, c.i32()?]))
            .collect::<Result<Vec<_>, FileError>>()?;
        out.push(Solid {
            at,
            corners,
            base,
            top,
            roof,
            clip: flags & FLAG_CLIP != 0,
        });
    }
    if c.at != bytes.len() {
        return Err(FileError::SolidCut(count));
    }
    Ok(out)
}

fn decode_instances(bytes: &[u8]) -> Result<Vec<Instance>, FileError> {
    let count = bytes
        .get(..4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .ok_or(FileError::InstancesCut)?;
    if count.checked_mul(INSTANCE_BYTES) != Some(bytes.len() - 4) {
        return Err(FileError::InstancesCut);
    }
    Ok(bytes[4..]
        .chunks(INSTANCE_BYTES)
        .map(|b| {
            let i32_at = |k: usize| i32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
            Instance {
                model: b[0],
                at: [i32_at(1), i32_at(5), i32_at(9)],
                yaw: u16::from_le_bytes([b[13], b[14]]),
                scale: u16::from_le_bytes([b[15], b[16]]),
            }
        })
        .collect())
}

fn decode_shells(bytes: &[u8]) -> Result<Vec<Shell>, FileError> {
    let one = 11 + 4 * SHELL_CORNERS;
    let count = bytes
        .get(..4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .ok_or(FileError::ShellsCut)?;
    if count.checked_mul(one) != Some(bytes.len() - 4) {
        return Err(FileError::ShellsCut);
    }
    Ok(bytes[4..]
        .chunks(one)
        .map(|c| Shell {
            block: [c[0], c[1]],
            paint: c[2],
            cells: u64::from_le_bytes([c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10]]),
            top: c[11..]
                .chunks(4)
                .map(|v| i32::from_le_bytes([v[0], v[1], v[2], v[3]]))
                .collect(),
        })
        .collect())
}

fn section(body: &mut Vec<u8>, tag: [u8; 4], bytes: &[u8]) {
    body.extend_from_slice(&tag);
    body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    body.extend_from_slice(bytes);
}

fn name(tag: [u8; 4]) -> String {
    tag.iter().map(|&b| b.escape_ascii().to_string()).collect()
}

/// The guess for corner `k` from the corners before it: west + south − south-west, wrapping.
fn guess(rise: &[u16], k: usize, cells: u32) -> u16 {
    let row = cells as usize + 1;
    match (k % row, k / row) {
        (0, 0) => 0,
        (_, 0) => rise[k - 1],
        (0, _) => rise[k - row],
        _ => rise[k - 1]
            .wrapping_add(rise[k - row])
            .wrapping_sub(rise[k - row - 1]),
    }
}

fn hole_bytes(cells: u32) -> usize {
    (cells as usize).pow(2).div_ceil(8)
}

/// Every corner's height in quarter units from a `HGHT` section of the given scale.
fn decode_heights(bytes: &[u8], cells: u32, scale: Scale) -> Result<Vec<i32>, FileError> {
    let n = samples(cells);
    if bytes.len() != 4 + 2 * n {
        return Err(FileError::SectionSize {
            tag: name(HEIGHTS),
            cells,
            got: bytes.len(),
            want: 4 + 2 * n,
        });
    }
    let base = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let (low, high) = bytes[4..].split_at(n);
    let mut rise: Vec<u16> = Vec::with_capacity(n);
    for k in 0..n {
        let left = u16::from_le_bytes([low[k], high[k]]);
        rise.push(guess(&rise, k, cells).wrapping_add(left));
    }
    // In i64, then clamped: a height out of range is refused by `Tile::scaled` with a
    // sentence, never wrapped into one that is not.
    let step = i64::from(scale.quarters());
    Ok(rise
        .iter()
        .map(|&r| {
            let q = (i64::from(base) + i64::from(r)) * step;
            q.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
        })
        .collect())
}

fn decode_holes(tile: &mut Tile, bytes: &[u8]) -> Result<(), FileError> {
    let cells = tile.cells();
    if bytes.len() != hole_bytes(cells) {
        return Err(FileError::SectionSize {
            tag: name(HOLES),
            cells,
            got: bytes.len(),
            want: hole_bytes(cells),
        });
    }
    let count = (cells as usize).pow(2);
    for (k, &b) in bytes.iter().enumerate() {
        for bit in 0..8 {
            if (b >> bit) & 1 == 0 {
                continue;
            }
            let cell = k * 8 + bit;
            if cell >= count {
                return Err(FileError::HolePadding);
            }
            tile.set_hole(cell as u32 % cells, cell as u32 / cells, true);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::{ONE, ValueNoise};

    /// Rolling ground over 3 km of fractal relief, with a hole.
    fn hills(at: [i32; 2]) -> Tile {
        let noise = ValueNoise::new(11);
        let mut t = Tile::from_fn(at, 8192, 128, |x, y| {
            (noise.fractal(x, y, 4096, 5) * 4 * 1200 / ONE) as i32 + 4 * 2000
        })
        .unwrap();
        t.set_hole(10, 20, true);
        t.set_hole(63, 63, true);
        t
    }

    fn is_sentence(e: &FileError) -> bool {
        let s = e.to_string();
        s.starts_with(char::is_uppercase) && s.ends_with('.')
    }

    #[test]
    fn a_tile_s_canopy_shells_are_read_back_and_an_older_reader_passes_them_over() {
        // `shel` (docs/WORLD.md 16): shells over the tile's blocks of 64 m come back as they
        // were written; a tile without shells writes the bytes it always did; a shell of a
        // block outside the tile, or of other than 81 corners, is refused; and a tile whose
        // shells this build did not know would be skipped by name (a tag in small letters).
        let tile = hills([2, -3]);
        let shell = |b: [u8; 2]| Shell {
            block: b,
            paint: 7,
            cells: 0x00ff_00ff_00ff_00ff,
            top: (0..SHELL_CORNERS as i32).map(|k| 4 * 200 + k).collect(),
        };
        let data = TileData {
            shells: vec![shell([0, 0]), shell([3, 2])],
            ..TileData::default()
        };
        let bytes = write_with(&tile, &data).unwrap();
        let back = read(&bytes).unwrap();
        assert_eq!(back.data.shells, data.shells);
        assert!(back.skipped.is_empty());
        assert_eq!(
            write_with(&tile, &TileData::default()).unwrap(),
            write(&tile),
            "no shell, the same bytes"
        );
        for bad in [
            shell([4, 0]),
            Shell {
                top: vec![0; 80],
                ..shell([1, 1])
            },
        ] {
            let e = write_with(
                &tile,
                &TileData {
                    shells: vec![bad],
                    ..TileData::default()
                },
            )
            .unwrap_err();
            assert_eq!(e, FileError::Shell(0));
            assert!(is_sentence(&e), "{e}");
        }
        // A reader that knew no `shel` would pass over it: a small-letter section it does not
        // know is skipped (the same rule, a tag of its own).
        let other = sections(
            &tile,
            &[(HEIGHTS, heights_of(&tile)), (*b"shem", vec![1, 2, 3])],
        );
        assert_eq!(read(&other).unwrap().skipped, vec![*b"shem"]);
    }

    #[test]
    fn a_solid_s_distance_and_an_instance_s_reach_are_read_back_and_older_lands_unchanged() {
        // `away` and `near` (docs/WORLD.md 14, 2026-12-26): a building's box drawn only beyond
        // its model's reach, a collider never drawn, a building's model drawn within 256 m:
        // read back as written; every one 0 (or none) writes the bytes a tile always had and
        // reads back as none; a count that is not the solids' or the instances' is refused
        // with a sentence; and a reader that did not know them passes them over (a tag in
        // small letters).
        let tile = hills([1, 1]);
        let [x0, y0] = tile.corner().map(|c| c as i32 * 4);
        let c = tile.corner();
        let block = |dx: i32| Solid {
            at: [c[0] as i32 + 100 + dx, c[1] as i32 + 100, 300],
            corners: vec![[-40, -40], [40, -40], [40, 40], [-40, 40]],
            base: 0,
            top: 400,
            roof: Roof::Flat,
            clip: false,
        };
        let house = Instance {
            model: 2,
            at: [x0 + 400, y0 + 400, 1200],
            yaw: 900,
            scale: 1000,
        };
        let data = TileData {
            solids: vec![block(0), block(200), block(400)],
            beyond_m: vec![256, 0, NEVER],
            instances: vec![house, Instance { model: 0, ..house }],
            within_m: vec![256, 0],
            ..TileData::default()
        };
        let bytes = write_with(&tile, &data).unwrap();
        let back = read(&bytes).unwrap();
        assert_eq!(back.data, data);
        assert!(back.skipped.is_empty());
        assert_eq!(
            (
                back.data.beyond(0),
                back.data.beyond(1),
                back.data.beyond(2)
            ),
            (256, 0, NEVER)
        );
        assert_eq!((back.data.within(0), back.data.within(1)), (256, 0));
        let plain = TileData {
            beyond_m: Vec::new(),
            within_m: Vec::new(),
            ..data.clone()
        };
        let zeros = TileData {
            beyond_m: vec![0; 3],
            within_m: vec![0; 2],
            ..data.clone()
        };
        assert_eq!(
            write_with(&tile, &zeros).unwrap(),
            write_with(&tile, &plain).unwrap()
        );
        assert_eq!(
            read(&write_with(&tile, &zeros).unwrap()).unwrap().data,
            plain
        );
        for (bad, want) in [
            (
                TileData {
                    beyond_m: vec![1, 2],
                    ..data.clone()
                },
                FileError::Away { solids: 3, got: 2 },
            ),
            (
                TileData {
                    within_m: vec![1, 2, 3],
                    ..data.clone()
                },
                FileError::Near {
                    instances: 2,
                    got: 3,
                },
            ),
        ] {
            let e = write_with(&tile, &bad).unwrap_err();
            assert_eq!(e, want);
            assert!(is_sentence(&e), "{e}");
        }
        // Damaged: an odd length, a count off by one.
        let body = inflate(&bytes);
        for tag in [AWAY, NEAR] {
            let at = body.windows(4).position(|w| w == tag).unwrap();
            let len = u32::from_le_bytes(body[at + 4..at + 8].try_into().unwrap()) as usize;
            for cut in [len - 1, len - 2] {
                let mut b = body[..at].to_vec();
                section(&mut b, tag, &body[at + 8..at + 8 + cut]);
                b.extend_from_slice(&body[at + 8 + len..]);
                let mut f = bytes[..HEADER_BYTES].to_vec();
                f[24..28].copy_from_slice(&(b.len() as u32).to_le_bytes());
                f.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&b, LEVEL));
                let e = read(&f).unwrap_err();
                assert!(
                    matches!(e, FileError::Away { .. } | FileError::Near { .. }),
                    "{e}"
                );
                assert!(is_sentence(&e), "{e}");
            }
        }
        // An older reader: the same sections under tags it does not know, skipped.
        let other = sections(
            &tile,
            &[
                (HEIGHTS, heights_of(&tile)),
                (*b"awaz", vec![1, 0]),
                (*b"neaz", vec![1, 0]),
            ],
        );
        assert_eq!(read(&other).unwrap().skipped, vec![*b"awaz", *b"neaz"]);
    }

    #[test]
    fn a_tile_written_and_read_back_is_the_same() {
        for tile in [
            hills([3, -2]),
            Tile::flat([-1, 7], 4800, 96, -37).unwrap(),
            Tile::from_fn([0, 0], 64, 1, |x, y| ((x * 7 + y * 13) % 100) as i32).unwrap(),
        ] {
            let read = read(&write(&tile)).unwrap();
            assert_eq!(read.tile, tile);
            assert!(read.skipped.is_empty());
        }
    }

    #[test]
    fn the_same_land_written_twice_is_the_same_bytes() {
        let (a, b) = (write(&hills([3, -2])), write(&hills([3, -2])));
        assert_eq!(a, b);
        // And the bytes are pinned: a change here is a change of the format or the land.
        assert_eq!((a.len(), fnv(&a)), PINNED, "{} {:#x}", a.len(), fnv(&a));
    }

    const PINNED: (usize, u64) = (5046, 0xe28d_bbd9_0233_7eec);

    fn fnv(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    }

    #[test]
    fn a_truncated_file_is_refused_with_a_sentence() {
        let file = write(&hills([0, 0]));
        for len in 0..file.len() {
            let e = read(&file[..len]).expect_err("a cut file must be refused");
            assert!(is_sentence(&e), "{len}: {e}");
        }
    }

    #[test]
    fn a_wrong_file_is_refused_with_a_sentence() {
        let file = write(&hills([0, 0]));
        let with = |k: usize, v: u8| {
            let mut f = file.clone();
            f[k] = v;
            read(&f)
        };
        assert_eq!(with(0, b'X'), Err(FileError::Magic));
        assert_eq!(with(4, 2), Err(FileError::Version(2)));
        // Flag 1 is half units (FLAG_HALF); flag 2 is nothing this build knows.
        assert_eq!(with(6, 2), Err(FileError::Flags(2)));
        assert!(matches!(with(19, 0x7f), Err(FileError::Tile(_))));
        assert!(matches!(with(27, 0x7f), Err(FileError::BodyLength { .. })));
        // A damaged stream fails its checksum.
        for k in [HEADER_BYTES + 10, file.len() / 2, file.len() - 1] {
            let mut f = file.clone();
            f[k] ^= 0x55;
            let e = read(&f).expect_err("a damaged file must be refused");
            assert!(is_sentence(&e), "{e}");
        }
        // Sections that do not add up.
        let tile = Tile::flat([0, 0], 64, 32, 0).unwrap();
        let short_heights = sections(&tile, &[(HEIGHTS, vec![0; 6])]);
        assert!(matches!(
            read(&short_heights),
            Err(FileError::SectionSize { .. })
        ));
        let none = sections(&tile, &[(*b"note", vec![1, 2, 3])]);
        assert_eq!(read(&none), Err(FileError::NoHeights));
        let h = heights_of(&tile);
        let twice = sections(&tile, &[(HEIGHTS, h.clone()), (HEIGHTS, h.clone())]);
        assert_eq!(read(&twice), Err(FileError::Twice("HGHT".into())));
        let padded = sections(&tile, &[(HEIGHTS, h.clone()), (HOLES, vec![0x10])]);
        assert_eq!(read(&padded), Err(FileError::HolePadding));
        let bad_tag = sections(&tile, &[(HEIGHTS, h), (*b"h g ", vec![])]);
        assert!(matches!(read(&bad_tag), Err(FileError::Tag(_))));
        for e in [
            FileError::NoHeights,
            FileError::HolePadding,
            FileError::Magic,
        ] {
            assert!(is_sentence(&e), "{e}");
        }
    }

    #[test]
    fn an_unknown_tag_is_skipped_in_small_letters_and_refused_in_capitals() {
        let tile = hills([1, 1]);
        let h = heights_of(&tile);
        let holes: Vec<u8> = write_holes(&tile);
        // A later package's light texture, in small letters: skipped, and said so.
        let light = sections(
            &tile,
            &[
                (*b"lite", vec![9; 40]),
                (HEIGHTS, h.clone()),
                (HOLES, holes.clone()),
            ],
        );
        let r = read(&light).unwrap();
        assert_eq!(r.tile, tile);
        assert_eq!(r.skipped, vec![*b"lite"]);
        // A section that changes the ground, in capitals: refused with a sentence.
        let kind = sections(
            &tile,
            &[(HEIGHTS, h), (HOLES, holes), (*b"KIND", vec![1; 9])],
        );
        let e = read(&kind).unwrap_err();
        assert_eq!(e, FileError::Needed("KIND".into()));
        assert!(is_sentence(&e), "{e}");
    }

    #[test]
    fn a_section_that_says_it_holds_nearly_4_gib_is_refused_with_a_sentence() {
        // TW1: a length near 4 GiB once made `k + 8 + len` overflow a 32-bit `usize` (a
        // debug browser build panicked; a release one wrapped). Now it is compared with what
        // is left, whatever the platform.
        let tile = Tile::flat([0, 0], 64, 32, 0).unwrap();
        for len in [u32::MAX, u32::MAX - 7, 1 << 31] {
            let mut body = Vec::new();
            body.extend_from_slice(&HEIGHTS);
            body.extend_from_slice(&len.to_le_bytes());
            body.extend_from_slice(&[0; 22]);
            let mut f = write(&tile)[..HEADER_BYTES].to_vec();
            f[24..28].copy_from_slice(&(body.len() as u32).to_le_bytes());
            f.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&body, LEVEL));
            let e = read(&f).unwrap_err();
            assert!(
                matches!(e, FileError::SectionLength { at: 0, .. }),
                "{len}: {e}"
            );
            assert!(is_sentence(&e), "{e}");
        }
    }

    #[test]
    fn instances_are_written_read_back_and_kept_on_their_tile() {
        let tile = hills([2, -1]);
        let [x0, y0] = tile.corner().map(|c| c as i32 * 4);
        let side = tile.side() as i32 * 4;
        let instances = vec![
            Instance {
                model: 0,
                at: [x0, y0, 9000],
                yaw: 0,
                scale: 1500,
            },
            Instance {
                model: 3,
                at: [x0 + side - 1, y0 + side - 1, -40],
                yaw: 3599,
                scale: 1,
            },
        ];
        let data = TileData {
            instances: instances.clone(),
            ..TileData::default()
        };
        let bytes = write_with(&tile, &data).unwrap();
        let back = read(&bytes).unwrap();
        assert_eq!(back.data.instances, instances);
        assert!(back.skipped.is_empty());
        // The east and north edges are the neighbours': an instance there is refused, as is
        // a yaw of a whole turn or a scale of nothing.
        for bad in [
            Instance {
                at: [x0 + side, y0, 0],
                ..instances[0]
            },
            Instance {
                at: [x0, y0 - 1, 0],
                ..instances[0]
            },
            Instance {
                yaw: 3600,
                ..instances[0]
            },
            Instance {
                scale: 0,
                ..instances[0]
            },
        ] {
            let data = TileData {
                instances: vec![instances[0], bad],
                ..TileData::default()
            };
            let e = write_with(&tile, &data).unwrap_err();
            assert_eq!(e, FileError::Instance(1));
            assert!(is_sentence(&e), "{e}");
        }
        // Cut at every length within the section: refused with a sentence, never a panic.
        let body = inflate(&bytes);
        let at = body.windows(4).position(|w| w == INSTANCES).unwrap();
        for cut in 0..4 + 2 * INSTANCE_BYTES {
            let mut b = body[..at].to_vec();
            section(&mut b, INSTANCES, &body[at + 8..at + 8 + cut]);
            let mut f = bytes[..HEADER_BYTES].to_vec();
            f[24..28].copy_from_slice(&(b.len() as u32).to_le_bytes());
            f.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&b, LEVEL));
            let e = read(&f).unwrap_err();
            assert!(is_sentence(&e), "{cut}: {e}");
        }
    }

    #[test]
    fn a_tile_of_rolling_land_is_small() {
        // 28 m of relief, four octaves from 256 m down to 32 m: a file of 3,200 bytes when
        // the guess was chosen; rows as differences made the heights alone 5,152 bytes
        // where the guess makes them 3,161 (WORLD.md 2.1).
        let noise = ValueNoise::new(11);
        let rolling = Tile::from_fn([0, 0], 8192, 128, |x, y| {
            (noise.fractal(x, y, 8192, 4) * 4 * 1200 / ONE) as i32 + 4 * 2000
        })
        .unwrap();
        let raw = 4 + 2 * samples(64);
        let packed = write(&rolling).len();
        assert!(packed * 5 < raw * 2, "{packed} bytes packed of {raw} raw");
    }

    fn heights_of(tile: &Tile) -> Vec<u8> {
        let body = inflate(&write(tile));
        let len = u32::from_le_bytes([body[4], body[5], body[6], body[7]]) as usize;
        body[8..8 + len].to_vec()
    }

    fn write_holes(tile: &Tile) -> Vec<u8> {
        let body = inflate(&write(tile));
        let len = u32::from_le_bytes([body[4], body[5], body[6], body[7]]) as usize;
        body[8 + len + 8..].to_vec()
    }

    fn inflate(file: &[u8]) -> Vec<u8> {
        miniz_oxide::inflate::decompress_to_vec_zlib(&file[HEADER_BYTES..]).unwrap()
    }

    /// A file of `tile`'s header with the given sections.
    fn sections(tile: &Tile, list: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
        let mut body = Vec::new();
        for (tag, bytes) in list {
            section(&mut body, *tag, bytes);
        }
        let mut out = write(tile)[..HEADER_BYTES].to_vec();
        out[24..28].copy_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&body, LEVEL));
        out
    }
}
