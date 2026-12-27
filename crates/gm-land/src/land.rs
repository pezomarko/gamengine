//! The land on disk (docs/WORLD.md 14): a directory a generator writes and a zone, a client
//! and a bot read.
//!
//! ```text
//! <land>/land.gmlm                   the manifest
//! <land>/tiles/c<column>_r<row>.gmlt a tile's file each (crate::file)
//! <land>/pieces/<name>.bsp           a piece's map each, and its .lit beside it if it has one
//! ```
//!
//! The manifest is a header of 12 bytes in the clear (`GMLM`, version 1, flags, none defined,
//! the sections' inflated length), then tagged sections deflated together, as a tile's file
//! is: a tag in capitals is needed (a reader that does not know it refuses the land), one in
//! small letters is not (it is skipped and listed). Little-endian; a text is its length (u16)
//! and its UTF-8.
//!
//! - `GRID` (needed): the tiles' side and spacing (u32 each), then the tiles: their count
//!   (u32) and each one's column and row (i32), its file's length (u32) and its file's hash
//!   (FNV-1a 64), by row, then column.
//! - `PIEC` (needed): the pieces: their count (u32) and each one's name, offset (3 i32,
//!   whole units), inner bounds (6 i32: the lowest corner, then the highest), its `.bsp`'s
//!   length and hash, and its `.lit`'s (both 0 when it has none), by name.
//! - `ZONE` (needed): the zones: their count (u32) and each one's key, its outline (a count,
//!   u32, then x and y, i32, whole units) and its air (a count, u16, then each key and value).
//! - `WATR` (needed): the bodies of water: their count (u32) and each one's key, its level
//!   (i32, quarter units) and its outline.
//! - `PLAC` (needed): the places, as a map's entity text (docs/BUILDING.md "The vocabulary").
//! - `pale` (not needed: the drawing): the palette the tiles' kinds and the solids' paints
//!   index: a count (u16) and each paint's key and colour (3 u8, sRGB).
//! - `modl` (not needed: the drawing): the scenery models the tiles' instances index
//!   (`file::Instance::model`): a count (u16) and each model's key (a key of the scenery
//!   table, `bo_pine`).
//!
//! **The land's hash** is the FNV-1a 64 of the manifest's bytes, as a map's is of its
//! `.bsp`'s (PROTOCOL.md 8). The manifest holds every file's length and hash, so the land's
//! hash changes when any byte of any of its files does, and a reader that fetches a tile can
//! check it against the manifest before it reads it.

use std::path::{Path, PathBuf};

use gm_bsp::{Bsp, Entity};
use thiserror::Error;

use crate::file::{self, FileError, Instance, Look, TileData};
use crate::piece::{Piece, PieceError};
use crate::regions::{Water, Zone};
use crate::solid::Solid;
use crate::tile::{Tile, TileError, check_grid};
use crate::world::{LandWorld, Parts, WorldError};

/// The manifest's file name in a land's directory.
pub const MANIFEST: &str = "land.gmlm";
pub const MAGIC: [u8; 4] = *b"GMLM";
pub const VERSION: u16 = 1;
pub const HEADER_BYTES: usize = 12;
/// The most bytes a manifest's sections may inflate to, and so the most a damaged manifest
/// can make a reader hold: 4 MiB, 43 times the pair's 97,073 bytes (docs/WORLD.md 14). A
/// manifest that would hold more is not written.
pub const MAX_BODY_BYTES: u32 = 4 << 20;
pub const GRID: [u8; 4] = *b"GRID";
pub const PIECES: [u8; 4] = *b"PIEC";
pub const ZONES: [u8; 4] = *b"ZONE";
pub const WATERS: [u8; 4] = *b"WATR";
pub const PLACES: [u8; 4] = *b"PLAC";
pub const PALETTE: [u8; 4] = *b"pale";
pub const MODELS: [u8; 4] = *b"modl";
const LEVEL: u8 = 9;

/// FNV-1a 64: a map's hash and a land's (gm-net's `fnv1a64`).
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LandError {
    #[error("The land's file {path} cannot be read: {error}.")]
    Read { path: String, error: String },
    #[error("The land's file {path} cannot be written: {error}.")]
    Write { path: String, error: String },
    #[error("The manifest is {0} bytes long; its header alone is 12.")]
    Short(usize),
    #[error("The manifest does not begin with GMLM, so it is not a land's.")]
    Magic,
    #[error("The manifest's format is version {0}; this build reads version 1.")]
    Version(u16),
    #[error("The manifest's header sets flags {0:#06x}, which this build does not know.")]
    Flags(u16),
    #[error("The manifest's sections are {0} bytes; a manifest holds at most 4,194,304.")]
    BodyLength(u32),
    #[error("The manifest's sections do not inflate: the file is cut short or damaged.")]
    Inflate,
    #[error("The manifest's sections inflate to {got} bytes where its header says {said}.")]
    BodySize { said: u32, got: usize },
    #[error("A section of the manifest runs past the end of its sections, at byte {0}.")]
    SectionLength(usize),
    #[error("A section's tag in the manifest, {0:?}, is not four letters.")]
    Tag([u8; 4]),
    #[error("The manifest has two {0} sections.")]
    Twice(String),
    #[error(
        "The manifest has a section {0} that this build does not know; its tag begins with a \
         capital, so it is needed, and the land is refused."
    )]
    Needed(String),
    #[error("The manifest has no GRID section, so the land has no tiles.")]
    NoGrid,
    #[error("Section {0} of the manifest is cut short, or holds bytes past its end.")]
    Cut(String),
    #[error("A text in section {0} of the manifest is not UTF-8.")]
    Utf8(String),
    #[error("{0}")]
    Grid(#[from] TileError),
    #[error("The manifest lists the tile at column {0}, row {1} twice, or out of order.")]
    TileTwice(i32, i32),
    #[error(
        "A piece's name, {0:?}, must be small letters, digits and underscores, and is the \
         stem of its files."
    )]
    PieceName(String),
    #[error("The manifest lists the piece {0} twice, or out of order.")]
    PieceTwice(String),
    #[error("Zone {0:?} of the manifest has no key or an outline of fewer than 3 corners.")]
    Zone(String),
    #[error("Water {0:?} of the manifest has no key or an outline of fewer than 3 corners.")]
    Water(String),
    #[error("The land's places are not entity text: {0}.")]
    Places(String),
    #[error("The manifest's palette has {0} paints; the tiles index at most 256.")]
    Palette(usize),
    #[error("The manifest lists {0} models; the tiles' instances index at most 256.")]
    Models(usize),
    #[error(
        "The land's solid {0} touches none of its tiles, so no tile's file would carry it; \
         a land holds only what stands on its tiles."
    )]
    SolidOff(usize),
    #[error(
        "The land's instance {0} stands on none of its tiles, so no tile's file would carry \
         it."
    )]
    InstanceOff(usize),
    #[error(
        "The land gives {solids} solids of its own and paints for {looks}: paints for none \
         of them, or for each."
    )]
    Looks { solids: usize, looks: usize },
    #[error(
        "The land gives {solids} solids of its own and distances to be drawn beyond for {got}: \
         for none of them, or for each."
    )]
    Away { solids: usize, got: usize },
    #[error(
        "The land gives {instances} instances of its own and reaches for {got}: for none of \
         them, or for each."
    )]
    Near { instances: usize, got: usize },
    #[error("The land's tile at column {0}, row {1} is refused. {2}")]
    Tile(i32, i32, FileError),
    #[error(
        "The file of the tile at column {column}, row {row} is {got} bytes with hash \
         {got_hash:#018x}; the manifest says {want} bytes and {want_hash:#018x}."
    )]
    TileFile {
        column: i32,
        row: i32,
        got: usize,
        got_hash: u64,
        want: u32,
        want_hash: u64,
    },
    #[error(
        "The file of the tile at column {0}, row {1} holds another tile, or a tile of another \
         side or spacing than the land's."
    )]
    TileGrid(i32, i32),
    #[error(
        "Cell {cell} of the tile at column {column}, row {row} is of ground kind {kind}; the \
         land's palette has {paints} paints."
    )]
    TileKind {
        column: i32,
        row: i32,
        cell: usize,
        kind: u8,
        paints: usize,
    },
    #[error(
        "Solid {solid} of the tile at column {column}, row {row} is painted {paint}; the \
         land's palette has {paints} paints."
    )]
    TilePaint {
        column: i32,
        row: i32,
        solid: usize,
        paint: u8,
        paints: usize,
    },
    #[error(
        "Instance {instance} of the tile at column {column}, row {row} is of model {model}; \
         the land lists {models} models."
    )]
    TileModel {
        column: i32,
        row: i32,
        instance: usize,
        model: u8,
        models: usize,
    },
    #[error("The tile at column {0}, row {1} is not in the land's manifest.")]
    NoTile(i32, i32),
    #[error("The piece {0} is not in the land's manifest.")]
    NoPiece(String),
    #[error(
        "The file {file} of piece {name} is {got} bytes with hash {got_hash:#018x}; the \
         manifest says {want} bytes and {want_hash:#018x}."
    )]
    PieceFile {
        name: String,
        file: String,
        got: usize,
        got_hash: u64,
        want: u32,
        want_hash: u64,
    },
    #[error("The map of piece {0} cannot be read: {1}.")]
    PieceMap(String, String),
    #[error("{0}")]
    Piece(#[from] PieceError),
    #[error("{0}")]
    World(#[from] WorldError),
}

/// A tile in the manifest: where it is and what its file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileEntry {
    pub at: [i32; 2],
    pub file: FileEntry,
}

/// A file's length and hash, as the manifest holds them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileEntry {
    pub bytes: u32,
    pub hash: u64,
}

impl FileEntry {
    pub fn of(bytes: &[u8]) -> FileEntry {
        FileEntry {
            bytes: bytes.len() as u32,
            hash: fnv1a64(bytes),
        }
    }
}

/// A piece in the manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceEntry {
    pub name: String,
    pub offset: [i32; 3],
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
    pub bsp: FileEntry,
    pub lit: Option<FileEntry>,
}

/// A paint of the palette: a key (`bo_paving`) and its colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paint {
    pub key: String,
    pub rgb: [u8; 3],
}

/// What a land's manifest holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub side: u32,
    pub spacing: u32,
    /// By row, then column, each once.
    pub tiles: Vec<TileEntry>,
    /// By name, each once.
    pub pieces: Vec<PieceEntry>,
    pub zones: Vec<Zone>,
    pub waters: Vec<Water>,
    /// The places as entity text.
    pub places: String,
    pub palette: Vec<Paint>,
    /// The scenery models the tiles' instances index, by their keys.
    pub models: Vec<String>,
}

/// Entities as the entity text a land's places are (and a map's entity lump is): each a block
/// of `"key" "value"` lines. A key or a value cannot hold a `"`; a key cannot be empty.
pub fn places_text(entities: &[Entity]) -> Result<String, LandError> {
    let mut out = String::new();
    for e in entities {
        out.push_str("{\n");
        for (k, v) in &e.props {
            if k.is_empty() || k.contains('"') || v.contains('"') {
                return Err(LandError::Places(format!(
                    "the key {k:?} or its value {v:?} cannot be written as entity text"
                )));
            }
            out.push_str(&format!("\"{k}\" \"{v}\"\n"));
        }
        out.push_str("}\n");
    }
    Ok(out)
}

/// The path of a tile's file in a land's directory.
pub fn tile_file(at: [i32; 2]) -> String {
    format!("tiles/c{}_r{}.gmlt", at[0], at[1])
}

/// The paths of a piece's files in a land's directory: its `.bsp` and its `.lit`.
pub fn piece_files(name: &str) -> [String; 2] {
    [format!("pieces/{name}.bsp"), format!("pieces/{name}.lit")]
}

impl Manifest {
    /// Whether the manifest is a land's: its grid, its tiles in order, its pieces' names,
    /// its zones' and water's outlines, its places, its palette; each refused with a sentence.
    pub fn check(&self) -> Result<(), LandError> {
        check_grid([0, 0], self.side, self.spacing)?;
        for w in self.tiles.windows(2) {
            let (a, b) = (w[0].at, w[1].at);
            if (a[1], a[0]) >= (b[1], b[0]) {
                return Err(LandError::TileTwice(b[0], b[1]));
            }
        }
        for t in &self.tiles {
            check_grid(t.at, self.side, self.spacing)?;
        }
        for p in &self.pieces {
            let ok = !p.name.is_empty()
                && p.name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
            if !ok {
                return Err(LandError::PieceName(p.name.clone()));
            }
        }
        if let Some(w) = self.pieces.windows(2).find(|w| w[0].name >= w[1].name) {
            return Err(LandError::PieceTwice(w[1].name.clone()));
        }
        if let Some(z) = self
            .zones
            .iter()
            .find(|z| z.key.is_empty() || z.outline.len() < 3)
        {
            return Err(LandError::Zone(z.key.clone()));
        }
        if let Some(w) = self
            .waters
            .iter()
            .find(|w| w.key.is_empty() || w.outline.len() < 3)
        {
            return Err(LandError::Water(w.key.clone()));
        }
        self.entities()?;
        if self.palette.len() > 256 {
            return Err(LandError::Palette(self.palette.len()));
        }
        if self.models.len() > 256 {
            return Err(LandError::Models(self.models.len()));
        }
        Ok(())
    }

    /// The places, read as a map's entities are.
    pub fn entities(&self) -> Result<Vec<Entity>, LandError> {
        gm_bsp::entity::parse_entities(&self.places).map_err(|e| {
            let e = e.to_string();
            LandError::Places(e.trim_end_matches('.').to_string())
        })
    }

    /// The manifest's file; the same manifest always writes the same bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, LandError> {
        self.check()?;
        let mut body = Vec::new();
        let mut grid = Vec::new();
        grid.extend_from_slice(&self.side.to_le_bytes());
        grid.extend_from_slice(&self.spacing.to_le_bytes());
        grid.extend_from_slice(&(self.tiles.len() as u32).to_le_bytes());
        for t in &self.tiles {
            for v in t.at {
                grid.extend_from_slice(&v.to_le_bytes());
            }
            put_file(&mut grid, t.file);
        }
        section(&mut body, GRID, &grid);
        if !self.pieces.is_empty() {
            let mut b = Vec::new();
            b.extend_from_slice(&(self.pieces.len() as u32).to_le_bytes());
            for p in &self.pieces {
                put_text(&mut b, &p.name);
                for v in p.offset.iter().chain(&p.mins).chain(&p.maxs) {
                    b.extend_from_slice(&v.to_le_bytes());
                }
                put_file(&mut b, p.bsp);
                put_file(&mut b, p.lit.unwrap_or_default());
            }
            section(&mut body, PIECES, &b);
        }
        if !self.zones.is_empty() {
            let mut b = Vec::new();
            b.extend_from_slice(&(self.zones.len() as u32).to_le_bytes());
            for z in &self.zones {
                put_text(&mut b, &z.key);
                put_outline(&mut b, &z.outline);
                b.extend_from_slice(&(z.air.len() as u16).to_le_bytes());
                for (k, v) in &z.air {
                    put_text(&mut b, k);
                    put_text(&mut b, v);
                }
            }
            section(&mut body, ZONES, &b);
        }
        if !self.waters.is_empty() {
            let mut b = Vec::new();
            b.extend_from_slice(&(self.waters.len() as u32).to_le_bytes());
            for w in &self.waters {
                put_text(&mut b, &w.key);
                b.extend_from_slice(&w.level.to_le_bytes());
                put_outline(&mut b, &w.outline);
            }
            section(&mut body, WATERS, &b);
        }
        section(&mut body, PLACES, self.places.as_bytes());
        if !self.palette.is_empty() {
            let mut b = Vec::new();
            b.extend_from_slice(&(self.palette.len() as u16).to_le_bytes());
            for p in &self.palette {
                put_text(&mut b, &p.key);
                b.extend_from_slice(&p.rgb);
            }
            section(&mut body, PALETTE, &b);
        }
        if !self.models.is_empty() {
            let mut b = Vec::new();
            b.extend_from_slice(&(self.models.len() as u16).to_le_bytes());
            for m in &self.models {
                put_text(&mut b, m);
            }
            section(&mut body, MODELS, &b);
        }
        // What no reader would read is not written.
        let length = u32::try_from(body.len()).unwrap_or(u32::MAX);
        if length > MAX_BODY_BYTES {
            return Err(LandError::BodyLength(length));
        }
        let mut out = Vec::with_capacity(HEADER_BYTES + body.len() / 2);
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&body, LEVEL));
        Ok(out)
    }

    /// A manifest from its file, with the sections in small letters it skipped; or the
    /// sentence that says why the file is refused.
    pub fn from_bytes(file: &[u8]) -> Result<(Manifest, Vec<[u8; 4]>), LandError> {
        if file.len() < HEADER_BYTES {
            return Err(LandError::Short(file.len()));
        }
        if file[..4] != MAGIC {
            return Err(LandError::Magic);
        }
        let u16_at = |k: usize| u16::from_le_bytes([file[k], file[k + 1]]);
        if u16_at(4) != VERSION {
            return Err(LandError::Version(u16_at(4)));
        }
        if u16_at(6) != 0 {
            return Err(LandError::Flags(u16_at(6)));
        }
        let said = u32::from_le_bytes([file[8], file[9], file[10], file[11]]);
        if said > MAX_BODY_BYTES {
            return Err(LandError::BodyLength(said));
        }
        let body = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(
            &file[HEADER_BYTES..],
            said as usize,
        )
        .map_err(|_| LandError::Inflate)?;
        if body.len() != said as usize {
            return Err(LandError::BodySize {
                said,
                got: body.len(),
            });
        }
        let mut found: Vec<([u8; 4], &[u8])> = Vec::new();
        let mut skipped = Vec::new();
        let mut k = 0;
        while k < body.len() {
            let head = body.get(k..k + 8).ok_or(LandError::SectionLength(k))?;
            let tag: [u8; 4] = [head[0], head[1], head[2], head[3]];
            let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
            // Compared with what is left, so that no sum passes a 32-bit `usize`.
            let left = body.len() - (k + 8);
            let len = usize::try_from(len)
                .ok()
                .filter(|&n| n <= left)
                .ok_or(LandError::SectionLength(k))?;
            let bytes = &body[k + 8..k + 8 + len];
            if !tag.iter().all(u8::is_ascii_alphanumeric) || !tag[0].is_ascii_alphabetic() {
                return Err(LandError::Tag(tag));
            }
            match tag {
                GRID | PIECES | ZONES | WATERS | PLACES | PALETTE | MODELS => {
                    if found.iter().any(|(t, _)| *t == tag) {
                        return Err(LandError::Twice(name(tag)));
                    }
                    found.push((tag, bytes));
                }
                t if t[0].is_ascii_uppercase() => return Err(LandError::Needed(name(t))),
                t => skipped.push(t),
            }
            k += 8 + len;
        }
        let get = |tag: [u8; 4]| found.iter().find(|(t, _)| *t == tag).map(|(_, b)| *b);
        let mut m = Manifest::default();
        let grid = get(GRID).ok_or(LandError::NoGrid)?;
        let mut c = Reader::new(grid, GRID);
        (m.side, m.spacing) = (c.u32()?, c.u32()?);
        check_grid([0, 0], m.side, m.spacing)?;
        let count = c.count(16)?;
        for _ in 0..count {
            let at = [c.i32()?, c.i32()?];
            m.tiles.push(TileEntry {
                at,
                file: c.file()?,
            });
        }
        c.end()?;
        if let Some(b) = get(PIECES) {
            let mut c = Reader::new(b, PIECES);
            for _ in 0..c.count(63)? {
                let name = c.text()?;
                let mut v = [0i32; 9];
                for x in &mut v {
                    *x = c.i32()?;
                }
                let (bsp, lit) = (c.file()?, c.file()?);
                m.pieces.push(PieceEntry {
                    name,
                    offset: [v[0], v[1], v[2]],
                    mins: [v[3], v[4], v[5]],
                    maxs: [v[6], v[7], v[8]],
                    bsp,
                    lit: (lit != FileEntry::default()).then_some(lit),
                });
            }
            c.end()?;
        }
        if let Some(b) = get(ZONES) {
            let mut c = Reader::new(b, ZONES);
            for _ in 0..c.count(8)? {
                let key = c.text()?;
                let outline = c.outline()?;
                let n = usize::from(c.u16()?);
                let air = (0..n)
                    .map(|_| Ok((c.text()?, c.text()?)))
                    .collect::<Result<Vec<_>, LandError>>()?;
                m.zones.push(Zone { key, outline, air });
            }
            c.end()?;
        }
        if let Some(b) = get(WATERS) {
            let mut c = Reader::new(b, WATERS);
            for _ in 0..c.count(10)? {
                let key = c.text()?;
                let level = c.i32()?;
                let outline = c.outline()?;
                m.waters.push(Water {
                    key,
                    level,
                    outline,
                });
            }
            c.end()?;
        }
        if let Some(b) = get(PLACES) {
            m.places = String::from_utf8(b.to_vec()).map_err(|_| LandError::Utf8(name(PLACES)))?;
        }
        if let Some(b) = get(PALETTE) {
            let mut c = Reader::new(b, PALETTE);
            let n = usize::from(c.u16()?);
            for _ in 0..n {
                let key = c.text()?;
                let rgb = [c.u8()?, c.u8()?, c.u8()?];
                m.palette.push(Paint { key, rgb });
            }
            c.end()?;
        }
        if let Some(b) = get(MODELS) {
            let mut c = Reader::new(b, MODELS);
            let n = usize::from(c.u16()?);
            for _ in 0..n {
                m.models.push(c.text()?);
            }
            c.end()?;
        }
        m.check()?;
        Ok((m, skipped))
    }
}

/// The checks a tile's or a piece's bytes pass against the manifest, however they came: read
/// from a land's directory ([`LandDir`]) or fetched. One function each, so that no reader
/// makes them a second time, or not at all (docs/WORLD.md 14).
impl Manifest {
    fn tile_entry(&self, at: [i32; 2]) -> Result<&TileEntry, LandError> {
        self.tiles
            .iter()
            .find(|t| t.at == at)
            .ok_or(LandError::NoTile(at[0], at[1]))
    }

    fn piece_entry(&self, name: &str) -> Result<&PieceEntry, LandError> {
        self.pieces
            .iter()
            .find(|p| p.name == name)
            .ok_or(LandError::NoPiece(name.to_string()))
    }

    /// The tile at `at` from the bytes of its file (`tile_file(at)` in the land's directory,
    /// or wherever it is fetched from). Before anything is read of them, their length and
    /// hash must be the manifest's; then the file is read; then it must hold the tile asked
    /// for, of the land's side and spacing, its ground kinds and its solids' paints within
    /// the palette and its instances' models among the land's. Each refused with a sentence.
    pub fn tile_from(&self, at: [i32; 2], bytes: &[u8]) -> Result<file::Read, LandError> {
        let entry = self.tile_entry(at)?;
        let got = FileEntry::of(bytes);
        if got != entry.file {
            return Err(LandError::TileFile {
                column: at[0],
                row: at[1],
                got: bytes.len(),
                got_hash: got.hash,
                want: entry.file.bytes,
                want_hash: entry.file.hash,
            });
        }
        let read = file::read(bytes).map_err(|e| LandError::Tile(at[0], at[1], e))?;
        let t = &read.tile;
        if t.at() != at || (t.side(), t.spacing()) != (self.side, self.spacing) {
            return Err(LandError::TileGrid(at[0], at[1]));
        }
        check_indices(at, &read.data, self.palette.len(), self.models.len())?;
        Ok(read)
    }

    /// The piece `name` from the bytes of its map and of its light (`piece_files(name)`):
    /// each must be of the length and hash the manifest lists, the light given exactly when
    /// the manifest lists one; then the map is read and placed.
    pub fn piece_from(
        &self,
        name: &str,
        bsp: &[u8],
        lit: Option<&[u8]>,
    ) -> Result<Piece, LandError> {
        let entry = self.piece_entry(name)?;
        let [bsp_path, lit_path] = piece_files(name);
        let check = |path: String, bytes: &[u8], got: FileEntry, want: FileEntry| {
            if got == want {
                return Ok(());
            }
            Err(LandError::PieceFile {
                name: name.to_string(),
                file: path,
                got: bytes.len(),
                got_hash: got.hash,
                want: want.bytes,
                want_hash: want.hash,
            })
        };
        check(bsp_path, bsp, FileEntry::of(bsp), entry.bsp)?;
        let mut map =
            Bsp::parse(bsp).map_err(|e| LandError::PieceMap(name.to_string(), e.to_string()))?;
        // A light that is not listed, or a listed one that is not given, is no file of the
        // land's: the manifest's entry for none is a length and a hash of 0.
        let none = FileEntry::default();
        check(
            lit_path,
            lit.unwrap_or_default(),
            lit.map_or(none, FileEntry::of),
            entry.lit.unwrap_or(none),
        )?;
        if let Some(bytes) = lit {
            map.attach_lit(bytes)
                .map_err(|e| LandError::PieceMap(name.to_string(), e.to_string()))?;
        }
        Ok(Piece::new(name, map, entry.offset, entry.mins, entry.maxs)?)
    }
}

/// Whether what a tile's file holds besides its ground names only what the land has: each
/// cell's ground kind and each solid's two paints a paint of the palette, each instance one
/// of the models. A drawing indexes them without a look.
fn check_indices(
    at: [i32; 2],
    data: &TileData,
    paints: usize,
    models: usize,
) -> Result<(), LandError> {
    let [column, row] = at;
    if let Some(cell) = data.kinds.iter().position(|&k| usize::from(k) >= paints) {
        return Err(LandError::TileKind {
            column,
            row,
            cell,
            kind: data.kinds[cell],
            paints,
        });
    }
    let off = |l: &Look| usize::from(l.walls.max(l.roof)) >= paints;
    if let Some(solid) = data.looks.iter().position(off) {
        return Err(LandError::TilePaint {
            column,
            row,
            solid,
            paint: data.looks[solid].walls.max(data.looks[solid].roof),
            paints,
        });
    }
    let unlisted = |i: &Instance| usize::from(i.model) >= models;
    if let Some(instance) = data.instances.iter().position(unlisted) {
        return Err(LandError::TileModel {
            column,
            row,
            instance,
            model: data.instances[instance].model,
            models,
        });
    }
    Ok(())
}

fn section(body: &mut Vec<u8>, tag: [u8; 4], bytes: &[u8]) {
    body.extend_from_slice(&tag);
    body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    body.extend_from_slice(bytes);
}

fn name(tag: [u8; 4]) -> String {
    tag.iter().map(|&b| b.escape_ascii().to_string()).collect()
}

fn put_text(b: &mut Vec<u8>, text: &str) {
    b.extend_from_slice(&(text.len() as u16).to_le_bytes());
    b.extend_from_slice(text.as_bytes());
}

fn put_file(b: &mut Vec<u8>, f: FileEntry) {
    b.extend_from_slice(&f.bytes.to_le_bytes());
    b.extend_from_slice(&f.hash.to_le_bytes());
}

fn put_outline(b: &mut Vec<u8>, outline: &[[i32; 2]]) {
    b.extend_from_slice(&(outline.len() as u32).to_le_bytes());
    for p in outline {
        b.extend_from_slice(&p[0].to_le_bytes());
        b.extend_from_slice(&p[1].to_le_bytes());
    }
}

/// Reads a section of the manifest, or says it is cut short.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    tag: [u8; 4],
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8], tag: [u8; 4]) -> Reader<'a> {
        Reader { bytes, at: 0, tag }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], LandError> {
        let b = self
            .bytes
            .get(self.at..self.at + n)
            .ok_or(LandError::Cut(name(self.tag)))?;
        self.at += n;
        Ok(b)
    }

    fn u8(&mut self) -> Result<u8, LandError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, LandError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, LandError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Result<i32, LandError> {
        Ok(self.u32()? as i32)
    }

    fn u64(&mut self) -> Result<u64, LandError> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes(b.try_into().expect("8 bytes")))
    }

    /// A count of things of at least `each` bytes: refused if the section cannot hold them.
    fn count(&mut self, each: usize) -> Result<usize, LandError> {
        let n = self.u32()? as usize;
        if n.saturating_mul(each) > self.bytes.len() - self.at {
            return Err(LandError::Cut(name(self.tag)));
        }
        Ok(n)
    }

    fn file(&mut self) -> Result<FileEntry, LandError> {
        Ok(FileEntry {
            bytes: self.u32()?,
            hash: self.u64()?,
        })
    }

    fn text(&mut self) -> Result<String, LandError> {
        let n = usize::from(self.u16()?);
        let b = self.take(n)?;
        String::from_utf8(b.to_vec()).map_err(|_| LandError::Utf8(name(self.tag)))
    }

    fn outline(&mut self) -> Result<Vec<[i32; 2]>, LandError> {
        let n = self.count(8)?;
        (0..n).map(|_| Ok([self.i32()?, self.i32()?])).collect()
    }

    fn end(&self) -> Result<(), LandError> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(LandError::Cut(name(self.tag)))
        }
    }
}

/// A piece as a generator gives it: where it stands and its files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceSource {
    pub name: String,
    pub offset: [i32; 3],
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
    pub bsp: Vec<u8>,
    pub lit: Option<Vec<u8>>,
}

/// A land as a generator gives it, to be written.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub side: u32,
    pub spacing: u32,
    /// Each tile with what its file holds (the solids that touch it, each whole).
    pub tiles: Vec<(Tile, TileData)>,
    /// Solids of the land as a whole: each is written into the file of every tile it touches
    /// (`Solid::touches`), after that tile's own, and one that touches none is refused.
    pub solids: Vec<Solid>,
    /// Their paints: none, or one a solid. The tiles' own paints must then be given too.
    pub looks: Vec<Look>,
    /// Each one's distance in metres beyond which alone it is drawn (`TileData::beyond_m`):
    /// none, or one a solid.
    pub beyond_m: Vec<u16>,
    /// Scenery placed by rule: each is written into the file of the tile its origin stands on
    /// (`Instance::on`), after that tile's own, and one that stands on none is refused.
    pub instances: Vec<Instance>,
    /// Each one's reach in metres (`TileData::within_m`): none, or one an instance.
    pub within_m: Vec<u16>,
    pub pieces: Vec<PieceSource>,
    pub zones: Vec<Zone>,
    pub waters: Vec<Water>,
    /// The places as entity text.
    pub places: String,
    pub palette: Vec<Paint>,
    /// The scenery models the instances index.
    pub models: Vec<String>,
}

/// A land's files: each one's path in the land's directory and its bytes.
pub type Files = Vec<(String, Vec<u8>)>;

/// For each tile, which of the land's own solids (or instances) its file carries.
type Spread = Vec<Vec<usize>>;

impl Source {
    /// Every file of the land, the manifest last; and the land's hash. The same land always
    /// makes the same files.
    pub fn files(&self) -> Result<(Files, u64), LandError> {
        let mut files = Vec::new();
        let mut tiles: Vec<&(Tile, TileData)> = self.tiles.iter().collect();
        tiles.sort_by_key(|(t, _)| (t.at()[1], t.at()[0]));
        let (solid_tiles, instance_tiles) = self.spread(&tiles)?;
        let mut entries = Vec::new();
        for (k, (tile, data)) in tiles.into_iter().enumerate() {
            let at = tile.at();
            if (tile.side(), tile.spacing()) != (self.side, self.spacing) {
                return Err(LandError::TileGrid(at[0], at[1]));
            }
            let mut data = data.clone();
            // The distances and reaches of the tile's own things, 0 where it gives none (a
            // tile may have none of its own: whether to carry them is the land's or the
            // tile's, not whether the tile's list is empty).
            let (away, near) = (
                !self.beyond_m.is_empty() || !data.beyond_m.is_empty(),
                !self.within_m.is_empty() || !data.within_m.is_empty(),
            );
            if away && data.beyond_m.is_empty() {
                data.beyond_m = vec![0; data.solids.len()];
            }
            if near && data.within_m.is_empty() {
                data.within_m = vec![0; data.instances.len()];
            }
            for &s in &solid_tiles[k] {
                data.solids.push(self.solids[s].clone());
                if let Some(&look) = self.looks.get(s) {
                    data.looks.push(look);
                }
                if away {
                    data.beyond_m
                        .push(self.beyond_m.get(s).copied().unwrap_or(0));
                }
            }
            for &i in &instance_tiles[k] {
                data.instances.push(self.instances[i]);
                if near {
                    data.within_m
                        .push(self.within_m.get(i).copied().unwrap_or(0));
                }
            }
            // What a reader would refuse is not written.
            check_indices(at, &data, self.palette.len(), self.models.len())?;
            let bytes =
                file::write_with(tile, &data).map_err(|e| LandError::Tile(at[0], at[1], e))?;
            entries.push(TileEntry {
                at,
                file: FileEntry::of(&bytes),
            });
            files.push((tile_file(at), bytes));
        }
        let mut pieces: Vec<&PieceSource> = self.pieces.iter().collect();
        pieces.sort_by(|a, b| a.name.cmp(&b.name));
        let mut listed = Vec::new();
        for p in pieces {
            let [bsp, lit] = piece_files(&p.name);
            listed.push(PieceEntry {
                name: p.name.clone(),
                offset: p.offset,
                mins: p.mins,
                maxs: p.maxs,
                bsp: FileEntry::of(&p.bsp),
                lit: p.lit.as_deref().map(FileEntry::of),
            });
            files.push((bsp, p.bsp.clone()));
            if let Some(l) = &p.lit {
                files.push((lit, l.clone()));
            }
        }
        let manifest = Manifest {
            side: self.side,
            spacing: self.spacing,
            tiles: entries,
            pieces: listed,
            zones: self.zones.clone(),
            waters: self.waters.clone(),
            places: self.places.clone(),
            palette: self.palette.clone(),
            models: self.models.clone(),
        };
        let bytes = manifest.to_bytes()?;
        let hash = fnv1a64(&bytes);
        files.push((MANIFEST.to_string(), bytes));
        Ok((files, hash))
    }

    /// Which of the land's own solids each tile (in `tiles`' order) carries, and which of its
    /// instances; or the first that no tile would carry.
    fn spread(&self, tiles: &[&(Tile, TileData)]) -> Result<(Spread, Spread), LandError> {
        if !self.looks.is_empty() && self.looks.len() != self.solids.len() {
            return Err(LandError::Looks {
                solids: self.solids.len(),
                looks: self.looks.len(),
            });
        }
        if !self.beyond_m.is_empty() && self.beyond_m.len() != self.solids.len() {
            return Err(LandError::Away {
                solids: self.solids.len(),
                got: self.beyond_m.len(),
            });
        }
        if !self.within_m.is_empty() && self.within_m.len() != self.instances.len() {
            return Err(LandError::Near {
                instances: self.instances.len(),
                got: self.within_m.len(),
            });
        }
        let index: std::collections::BTreeMap<[i32; 2], usize> = tiles
            .iter()
            .enumerate()
            .map(|(k, (t, _))| (t.at(), k))
            .collect();
        let side = i64::from(self.side);
        let mut solids = vec![Vec::new(); tiles.len()];
        for (k, s) in self.solids.iter().enumerate() {
            // The tiles its bounds may reach (one more on the low side, for a solid that ends
            // on a tile's edge), each kept by the rule a tile's file is checked by.
            let (lo, hi) = s.bounds_quarters();
            let first = |q: i64| q.div_euclid(4 * side) - 1;
            let last = |q: i64| q.div_euclid(4 * side);
            let mut any = false;
            for row in first(lo[1])..=last(hi[1]) {
                for column in first(lo[0])..=last(hi[0]) {
                    let at = [column as i32, row as i32];
                    if let Some(&t) = index.get(&at)
                        && s.touches(tiles[t].0.corner(), self.side)
                    {
                        solids[t].push(k);
                        any = true;
                    }
                }
            }
            if !any {
                return Err(LandError::SolidOff(k));
            }
        }
        let mut instances = vec![Vec::new(); tiles.len()];
        for (k, i) in self.instances.iter().enumerate() {
            let at = [0, 1].map(|a| i64::from(i.at[a]).div_euclid(4 * side) as i32);
            match index.get(&at) {
                Some(&t) => instances[t].push(k),
                None => return Err(LandError::InstanceOff(k)),
            }
        }
        Ok((solids, instances))
    }

    /// Write the land into the directory `dir` (its `tiles` and `pieces` made as needed);
    /// the land's hash.
    pub fn write(&self, dir: &Path) -> Result<u64, LandError> {
        let (files, hash) = self.files()?;
        for (path, bytes) in files {
            let full = dir.join(&path);
            let fail = |e: std::io::Error| LandError::Write {
                path: full.display().to_string(),
                error: e.to_string(),
            };
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).map_err(fail)?;
            }
            std::fs::write(&full, bytes).map_err(fail)?;
        }
        Ok(hash)
    }
}

/// A land's directory, its manifest read and checked.
#[derive(Clone, Debug)]
pub struct LandDir {
    root: PathBuf,
    pub manifest: Manifest,
    /// The land's hash: the FNV-1a 64 of the manifest's bytes.
    pub hash: u64,
    /// The manifest's sections in small letters that this build does not know.
    pub skipped: Vec<[u8; 4]>,
}

fn read_file(path: &Path) -> Result<Vec<u8>, LandError> {
    std::fs::read(path).map_err(|e| LandError::Read {
        path: path.display().to_string(),
        error: e.to_string(),
    })
}

impl LandDir {
    /// The land in the directory `root`: its manifest, read and checked.
    pub fn open(root: &Path) -> Result<LandDir, LandError> {
        let bytes = read_file(&root.join(MANIFEST))?;
        let (manifest, skipped) = Manifest::from_bytes(&bytes)?;
        Ok(LandDir {
            root: root.to_path_buf(),
            manifest,
            hash: fnv1a64(&bytes),
            skipped,
        })
    }

    /// A tile's file, read from the directory and checked as [`Manifest::tile_from`] checks
    /// any tile's bytes.
    pub fn tile(&self, at: [i32; 2]) -> Result<file::Read, LandError> {
        self.manifest.tile_entry(at)?;
        let bytes = read_file(&self.root.join(tile_file(at)))?;
        self.manifest.tile_from(at, &bytes)
    }

    /// A piece, its map (and its light, if the manifest lists one) read from the directory
    /// and checked and placed as [`Manifest::piece_from`] does any piece's bytes.
    pub fn piece(&self, name: &str) -> Result<Piece, LandError> {
        let entry = self.manifest.piece_entry(name)?;
        let [bsp_path, lit_path] = piece_files(name);
        let bsp = read_file(&self.root.join(bsp_path))?;
        let lit = match entry.lit {
            Some(_) => Some(read_file(&self.root.join(lit_path))?),
            None => None,
        };
        self.manifest.piece_from(name, &bsp, lit.as_deref())
    }

    /// The land as one world: every tile and every piece.
    pub fn world(&self) -> Result<LandWorld, LandError> {
        let all: Vec<[i32; 2]> = self.manifest.tiles.iter().map(|t| t.at).collect();
        self.world_of(&all)
    }

    /// The land as one world with only the tiles `at` of its ground (and every piece): what
    /// a client holds around a body. A solid that crosses into a tile not held is whole. The
    /// world is told the tiles the land lists (`LandWorld::with_listed`): those not held
    /// stop a sweep at their sides until they come.
    pub fn world_of(&self, at: &[[i32; 2]]) -> Result<LandWorld, LandError> {
        let tiles = at
            .iter()
            .map(|&a| self.tile(a).map(|r| (r.tile, r.data)))
            .collect::<Result<Vec<_>, LandError>>()?;
        let pieces = self
            .manifest
            .pieces
            .iter()
            .map(|p| self.piece(&p.name))
            .collect::<Result<Vec<_>, LandError>>()?;
        let world = LandWorld::from_parts(Parts {
            tiles,
            pieces,
            zones: self.manifest.zones.clone(),
            waters: self.manifest.waters.clone(),
            places: self.manifest.entities()?,
        })?;
        Ok(world.with_listed(self.manifest.tiles.iter().map(|t| t.at)))
    }
}
