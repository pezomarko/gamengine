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

use thiserror::Error;

use crate::tile::{Scale, Tile, TileError, check_grid, samples};

pub const MAGIC: [u8; 4] = *b"GMLT";
pub const VERSION: u16 = 1;
pub const HEADER_BYTES: usize = 28;
/// The header's flag for a tile whose heights are half units.
pub const FLAG_HALF: u16 = 1;
/// Every flag this build knows.
const FLAGS_KNOWN: u16 = FLAG_HALF;
/// The most bytes a tile's sections may inflate to.
pub const MAX_BODY_BYTES: u32 = 16 << 20;
/// The heights (needed).
pub const HEIGHTS: [u8; 4] = *b"HGHT";
/// The hole mask (needed: the collider leaves holes out).
pub const HOLES: [u8; 4] = *b"HOLE";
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
        "The tile's header says its sections are {0} bytes; this build reads at most \
         16,777,216."
    )]
    BodyLength(u32),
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
}

/// What [`read`] found in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub tile: Tile,
    /// The sections in small letters that this build does not know, skipped, in file order.
    pub skipped: Vec<[u8; 4]>,
}

/// The tile's file.
pub fn write(tile: &Tile) -> Vec<u8> {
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
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&body, LEVEL));
    out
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
    if said > MAX_BODY_BYTES {
        return Err(FileError::BodyLength(said));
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
    let mut k = 0;
    while k < body.len() {
        let Some(head) = body.get(k..k + 8) else {
            return Err(FileError::SectionHeader(k));
        };
        let tag: [u8; 4] = [head[0], head[1], head[2], head[3]];
        let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        let Some(bytes) = body.get(k + 8..k + 8 + len as usize) else {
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
            t if t[0].is_ascii_uppercase() => return Err(FileError::Needed(name(t))),
            t => {
                skipped.push(t);
                k += 8 + len as usize;
                continue;
            }
        };
        if slot.replace(bytes).is_some() {
            return Err(FileError::Twice(name(tag)));
        }
        k += 8 + len as usize;
    }
    let heights = heights.ok_or(FileError::NoHeights)?;
    let quarters = decode_heights(heights, cells, scale)?;
    let mut tile = Tile::scaled(at, side, spacing, scale, &quarters)?;
    if let Some(bytes) = holes {
        decode_holes(&mut tile, bytes)?;
    }
    Ok(Read { tile, skipped })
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
        assert!(matches!(with(27, 0x7f), Err(FileError::BodyLength(_))));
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
