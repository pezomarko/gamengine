//! What the browser's page takes from the game's own data (docs/WEB.md 5): its strings, as a
//! small JSON of the words table's page sections, and its two faces, as subsets of the
//! interface's TrueType files holding the characters the game's own faces draw.
//!
//! The subsetter is small because it does one thing: a TrueType file with `glyf` outlines in,
//! the same file out with the glyphs of the wanted characters only (and the parts of the
//! composite ones), renumbered, a `cmap` of its own, no hinting programs and none of the
//! tables a browser can do without (`GPOS`, `GSUB`, `hdmx` and the like). The atlas's
//! rasteriser neither hints nor kerns, so the page's text and the canvas's are set alike.

use ab_glyph::{Font, FontRef};
use anyhow::{Context, Result, anyhow, bail};
use std::collections::BTreeMap;
use std::path::Path;

use crate::content::{Chars, FACES, charset};

/// The sections of the words table the page speaks from, whole: a line the native login
/// gains is the page's by its key, with no list to keep.
const SECTIONS: [&str; 3] = ["ui.login.", "ui.login_error.", "ui.web."];
/// And the single lines from elsewhere.
const LINES: [&str; 1] = ["game.name"];

/// The page's faces: the file under `assets/fonts/`, and the face of `skin.toml` it is cut
/// from, with that face's own characters (`FACES`).
pub const PAGE_FACES: [(&str, &str); 2] = [("gm-text.ttf", "text"), ("gm-title.ttf", "display")];

/// Writes `page.en.json` and `fonts/*.ttf` under `out` and says their sizes.
pub fn run(words: &Path, ui: &Path, out: &Path) -> Result<()> {
    let text =
        std::fs::read_to_string(words).with_context(|| format!("reading {}", words.display()))?;
    let entries =
        gm_words::source::flatten(&text).map_err(|e| anyhow!("{}: {e}", words.display()))?;
    let json = page_json(&entries);
    std::fs::create_dir_all(out.join("fonts"))
        .with_context(|| format!("creating {}", out.display()))?;
    let file = out.join("page.en.json");
    std::fs::write(&file, &json).with_context(|| format!("writing {}", file.display()))?;
    println!("web: page_words_bytes={} in {}", json.len(), file.display());
    let skin = std::fs::read_to_string(ui.join("skin.toml"))
        .with_context(|| format!("reading {}", ui.join("skin.toml").display()))?;
    let skin: toml::Table = skin.parse().context("skin.toml")?;
    for (name, face) in PAGE_FACES {
        let source = skin
            .get("font")
            .and_then(|f| f.get(face))
            .and_then(|f| f.get("file"))
            .and_then(|f| f.as_str())
            .ok_or_else(|| anyhow!("skin.toml names no file for the face {face:?}"))?;
        let font = std::fs::read(ui.join(source))
            .with_context(|| format!("reading {}", ui.join(source).display()))?;
        let cut = subset(&font, &charset(chars_of(face)?))
            .with_context(|| format!("cutting {source}"))?;
        let file = out.join("fonts").join(name);
        std::fs::write(&file, &cut.font).with_context(|| format!("writing {}", file.display()))?;
        println!(
            "web: font {name} bytes={} of {} ({source}), {} characters, {} glyphs",
            cut.font.len(),
            font.len(),
            cut.chars,
            cut.glyphs
        );
    }
    Ok(())
}

fn chars_of(face: &str) -> Result<Chars> {
    FACES
        .iter()
        .find(|(name, _, _)| *name == face)
        .map(|(_, _, chars)| *chars)
        .ok_or_else(|| anyhow!("no face {face:?}"))
}

/// The page's strings: `{"key": "text", ...}`, sorted by key.
pub fn page_json(entries: &[(String, String)]) -> String {
    let map: BTreeMap<&str, &str> = entries
        .iter()
        .filter(|(key, _)| {
            LINES.contains(&key.as_str()) || SECTIONS.iter().any(|s| key.starts_with(s))
        })
        .map(|(key, text)| (key.as_str(), text.as_str()))
        .collect();
    serde_json::to_string(&map).expect("strings")
}

/// A subset and what it holds.
pub struct Cut {
    pub font: Vec<u8>,
    /// The wanted characters the font had a glyph for.
    pub chars: usize,
    /// Glyphs kept, `.notdef` and the parts of composite glyphs among them.
    pub glyphs: usize,
}

fn be16(bytes: &[u8], at: usize) -> Result<u16> {
    bytes
        .get(at..at + 2)
        .map(|b| u16::from_be_bytes([b[0], b[1]]))
        .ok_or_else(|| {
            anyhow!(
                "the font ends at {} of a table, {at} was asked",
                bytes.len()
            )
        })
}

fn be32(bytes: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from(be16(bytes, at)?) << 16 | u32::from(be16(bytes, at + 2)?))
}

fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
}

/// The tables of an sfnt file by tag.
fn tables(font: &[u8]) -> Result<BTreeMap<[u8; 4], &[u8]>> {
    let mut out = BTreeMap::new();
    for i in 0..usize::from(be16(font, 4)?) {
        let at = 12 + 16 * i;
        let tag: [u8; 4] = font
            .get(at..at + 4)
            .and_then(|t| t.try_into().ok())
            .ok_or_else(|| anyhow!("the table directory is cut short"))?;
        let (from, len) = (be32(font, at + 8)? as usize, be32(font, at + 12)? as usize);
        let data = font
            .get(from..from + len)
            .ok_or_else(|| anyhow!("a table lies outside the file"))?;
        out.insert(tag, data);
    }
    Ok(out)
}

// Flags of a composite glyph's component (the OpenType `glyf` table).
const WORDS: u16 = 0x0001;
const SCALE: u16 = 0x0008;
const MORE: u16 = 0x0020;
const XY_SCALE: u16 = 0x0040;
const TWO_BY_TWO: u16 = 0x0080;
const INSTRUCTIONS: u16 = 0x0100;

/// The components of a composite glyph: where each one's flags stand in `glyph` and the
/// glyph it names; and where the components end. A simple glyph has none.
fn parts(glyph: &[u8]) -> Result<(Vec<(usize, u16)>, usize)> {
    let mut out = Vec::new();
    if glyph.is_empty() || (be16(glyph, 0)? as i16) >= 0 {
        return Ok((out, glyph.len()));
    }
    let mut at = 10;
    loop {
        let flags = be16(glyph, at)?;
        out.push((at, be16(glyph, at + 2)?));
        at += 4 + if flags & WORDS != 0 { 4 } else { 2 };
        at += match flags {
            f if f & SCALE != 0 => 2,
            f if f & XY_SCALE != 0 => 4,
            f if f & TWO_BY_TWO != 0 => 8,
            _ => 0,
        };
        if flags & MORE == 0 {
            return Ok((out, at));
        }
    }
}

/// A glyph without its hinting program, its components renamed by `new_of`.
fn rewritten(glyph: &[u8], new_of: &BTreeMap<u16, u16>) -> Result<Vec<u8>> {
    if glyph.is_empty() {
        return Ok(Vec::new());
    }
    let contours = be16(glyph, 0)? as i16;
    if contours >= 0 {
        // Header, the contours' ends, the program's length, the program, the points.
        let ends = 10 + 2 * contours as usize;
        let program = usize::from(be16(glyph, ends)?);
        let rest = glyph
            .get(ends + 2 + program..)
            .ok_or_else(|| anyhow!("a glyph's program runs past its end"))?;
        let mut out = glyph[..ends].to_vec();
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(rest);
        return Ok(out);
    }
    let (parts, end) = parts(glyph)?;
    let mut out = glyph
        .get(..end)
        .ok_or_else(|| anyhow!("a composite glyph is cut short"))?
        .to_vec();
    for (at, old) in parts {
        let flags = be16(&out, at)?;
        put16(&mut out, at, flags & !INSTRUCTIONS);
        let new = new_of
            .get(&old)
            .ok_or_else(|| anyhow!("a part of a glyph was not kept"))?;
        put16(&mut out, at + 2, *new);
    }
    Ok(out)
}

/// A `cmap` of one format 4 subtable, for Unicode and for Windows, from `(code, glyph)`
/// pairs sorted by code.
fn cmap(pairs: &[(u16, u16)]) -> Vec<u8> {
    // A segment is a run of codes whose glyphs run with them.
    let mut segments: Vec<(u16, u16, u16)> = Vec::new();
    for &(code, glyph) in pairs {
        let delta = glyph.wrapping_sub(code);
        match segments.last_mut() {
            Some((_, end, d)) if *d == delta && end.checked_add(1) == Some(code) => *end = code,
            _ => segments.push((code, code, delta)),
        }
    }
    segments.push((0xffff, 0xffff, 1));
    let n = segments.len() as u16;
    let log = 15 - n.leading_zeros() as u16;
    let mut out: Vec<u16> = vec![0, 2, 0, 3, 0, 20, 3, 1, 0, 20];
    out.extend([4, 16 + 8 * n, 0, 2 * n, 2 << log, log, 2 * n - (2 << log)]);
    out.extend(segments.iter().map(|s| s.1));
    out.push(0);
    out.extend(segments.iter().map(|s| s.0));
    out.extend(segments.iter().map(|s| s.2));
    out.extend(segments.iter().map(|_| 0));
    out.iter().flat_map(|v| v.to_be_bytes()).collect()
}

/// A table's checksum: its bytes as big-endian words, summed.
fn checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// The file of these tables (sorted by tag, as the map is), with its checksums.
fn sfnt(tables: &BTreeMap<[u8; 4], Vec<u8>>) -> Vec<u8> {
    let n = tables.len() as u16;
    let log = 15 - n.leading_zeros() as u16;
    let mut out = vec![0, 1, 0, 0];
    for v in [n, 16 << log, log, 16 * n - (16 << log)] {
        out.extend(v.to_be_bytes());
    }
    let mut at = 12 + 16 * tables.len();
    let mut body = Vec::new();
    let mut head_at = 0;
    for (tag, data) in tables {
        if tag == b"head" {
            head_at = at;
        }
        out.extend(tag);
        for v in [checksum(data), at as u32, data.len() as u32] {
            out.extend(v.to_be_bytes());
        }
        body.extend_from_slice(data);
        body.resize(body.len().next_multiple_of(4), 0);
        at = 12 + 16 * tables.len() + body.len();
    }
    out.extend(body);
    // The whole file's sum, with the adjustment itself as zero (`head` was given so).
    let adjustment = 0xb1b0_afbau32.wrapping_sub(checksum(&out));
    out[head_at + 8..head_at + 12].copy_from_slice(&adjustment.to_be_bytes());
    out
}

/// The font with the glyphs of `chars` only. A character the font has no glyph for is left
/// out, as the atlas leaves it out; one outside the basic plane is refused.
pub fn subset(font: &[u8], chars: &[char]) -> Result<Cut> {
    let face = FontRef::try_from_slice(font).map_err(|e| anyhow!("not a font: {e}"))?;
    let all = tables(font)?;
    let table = |tag: &[u8; 4]| {
        all.get(tag).copied().ok_or_else(|| {
            anyhow!(
                "the font has no {:?} table (TrueType outlines are asked for)",
                String::from_utf8_lossy(tag)
            )
        })
    };
    let (head, maxp, hhea, hmtx) = (
        table(b"head")?,
        table(b"maxp")?,
        table(b"hhea")?,
        table(b"hmtx")?,
    );
    let (loca, glyf) = (table(b"loca")?, table(b"glyf")?);
    let long = be16(head, 50)? != 0;
    let offset = |glyph: usize| -> Result<usize> {
        Ok(if long {
            be32(loca, 4 * glyph)? as usize
        } else {
            2 * usize::from(be16(loca, 2 * glyph)?)
        })
    };
    let outline = |glyph: u16| -> Result<&[u8]> {
        let (from, to) = (offset(usize::from(glyph))?, offset(usize::from(glyph) + 1)?);
        glyf.get(from..to)
            .ok_or_else(|| anyhow!("glyph {glyph} lies outside the outlines"))
    };

    // The glyphs kept, in the order of their characters (so that codes and glyphs run
    // together and the `cmap` is short): `.notdef`, each character's, then the parts.
    let mut order: Vec<u16> = vec![0];
    let mut new_of: BTreeMap<u16, u16> = BTreeMap::from([(0, 0)]);
    let mut keep = |old: u16, order: &mut Vec<u16>| -> u16 {
        *new_of.entry(old).or_insert_with(|| {
            order.push(old);
            order.len() as u16 - 1
        })
    };
    let mut sorted = chars.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut pairs = Vec::new();
    for c in sorted {
        let code = u16::try_from(u32::from(c))
            .ok()
            .filter(|code| *code != 0xffff)
            .ok_or_else(|| anyhow!("{c:?} is outside what this subsetter maps"))?;
        match face.glyph_id(c).0 {
            0 => {}
            old => pairs.push((code, keep(old, &mut order))),
        }
    }
    let mut next = 0;
    while next < order.len() {
        for (_, part) in parts(outline(order[next])?)?.0 {
            keep(part, &mut order);
        }
        next += 1;
    }

    // Outlines and where each starts; the widths, a full entry for every glyph.
    let metrics = usize::from(be16(hhea, 34)?).max(1);
    let (mut new_glyf, mut new_loca, mut new_hmtx) = (Vec::new(), Vec::new(), Vec::new());
    for &old in &order {
        new_loca.extend((new_glyf.len() as u32).to_be_bytes());
        new_glyf.extend(rewritten(outline(old)?, &new_of)?);
        new_glyf.resize(new_glyf.len().next_multiple_of(4), 0);
        let old = usize::from(old);
        let (advance, bearing) = if old < metrics {
            (be16(hmtx, 4 * old)?, be16(hmtx, 4 * old + 2)?)
        } else {
            let shared = be16(hmtx, 4 * (metrics - 1))?;
            (shared, be16(hmtx, 4 * metrics + 2 * (old - metrics))?)
        };
        new_hmtx.extend(advance.to_be_bytes());
        new_hmtx.extend(bearing.to_be_bytes());
    }
    new_loca.extend((new_glyf.len() as u32).to_be_bytes());

    let count = order.len() as u16;
    let mut out: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    // What says who made the face and under which licence goes with it, whole.
    for tag in [b"OS/2", b"name", b"gasp"] {
        if let Some(data) = all.get(tag) {
            out.insert(*tag, data.to_vec());
        }
    }
    let mut head = head.to_vec();
    head[8..12].fill(0);
    put16(&mut head, 50, 1);
    let mut maxp = maxp.to_vec();
    put16(&mut maxp, 4, count);
    let mut hhea = hhea.to_vec();
    put16(&mut hhea, 34, count);
    // `post` without the glyphs' names: version 3, the header alone.
    let mut post = table(b"post")?
        .get(..32)
        .ok_or_else(|| anyhow!("the post table is cut short"))?
        .to_vec();
    post[..4].copy_from_slice(&[0, 3, 0, 0]);
    if new_glyf.is_empty() || pairs.is_empty() {
        bail!("nothing of the font was asked for");
    }
    out.insert(*b"head", head);
    out.insert(*b"maxp", maxp);
    out.insert(*b"hhea", hhea);
    out.insert(*b"post", post);
    out.insert(*b"hmtx", new_hmtx);
    out.insert(*b"loca", new_loca);
    out.insert(*b"glyf", new_glyf);
    out.insert(*b"cmap", cmap(&pairs));
    Ok(Cut {
        font: sfnt(&out),
        chars: pairs.len(),
        glyphs: order.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ui() -> std::path::PathBuf {
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/content/ui"
        ))
        .to_path_buf()
    }

    /// Each of the page's faces, cut: every character of the game's own face is there with
    /// the width and the outline it has in the whole font, nothing else is, and the file
    /// is a small part of the whole.
    #[test]
    fn a_cut_face_draws_what_the_whole_one_draws() {
        for (file, chars, most) in [
            ("fira_sans_medium.ttf", Chars::All, 60_000),
            ("gm_title.ttf", Chars::Headline, 30_000),
        ] {
            let whole = std::fs::read(ui().join(file)).unwrap();
            let wanted = charset(chars);
            let cut = subset(&whole, &wanted).unwrap();
            assert!(cut.font.len() < most, "{file}: {} bytes", cut.font.len());
            let (was, is) = (
                FontRef::try_from_slice(&whole).unwrap(),
                FontRef::try_from_slice(&cut.font).unwrap(),
            );
            let mut drawn = 0;
            for &c in &wanted {
                let (old, new) = (was.glyph_id(c), is.glyph_id(c));
                if old.0 == 0 {
                    assert_eq!(new.0, 0, "{file}: {c:?} came from nowhere");
                    continue;
                }
                assert_ne!(new.0, 0, "{file}: {c:?} was lost");
                assert_eq!(
                    was.h_advance_unscaled(old),
                    is.h_advance_unscaled(new),
                    "{file}: the width of {c:?}"
                );
                let (a, b) = (was.outline(old), is.outline(new));
                assert_eq!(
                    a.as_ref().map(|o| (o.bounds, o.curves.len())),
                    b.as_ref().map(|o| (o.bounds, o.curves.len())),
                    "{file}: the outline of {c:?}"
                );
                drawn += 1;
            }
            assert_eq!(drawn, cut.chars);
            assert_eq!(is.glyph_id('Ω').0, 0, "{file}: a letter nobody asked for");
            assert_eq!(is.glyph_count(), cut.glyphs);
            // The file sums to the magic number, as a font's must.
            assert_eq!(checksum(&cut.font), 0xb1b0_afba, "{file}");
        }
    }

    #[test]
    fn a_cmap_runs_codes_and_glyphs_together() {
        // Three runs and the closing one: A-C, a with a jump of glyph, é alone.
        let bytes = cmap(&[(65, 1), (66, 2), (67, 3), (97, 9), (233, 10)]);
        let word = |i: usize| u16::from_be_bytes([bytes[2 * i], bytes[2 * i + 1]]);
        assert_eq!(word(10), 4, "format");
        assert_eq!(usize::from(word(11)), bytes.len() - 20, "length");
        assert_eq!(word(13), 8, "four segments, doubled");
        assert_eq!(
            [word(17), word(18), word(19), word(20)],
            [67, 97, 233, 0xffff]
        );
    }

    #[test]
    fn the_page_s_json_holds_its_sections_and_no_other() {
        let entries: Vec<(String, String)> = [
            ("game.name", "Gamengine"),
            ("ui.login.account", "Account name"),
            ("ui.login_error.wrong", "Wrong \"name\"."),
            ("ui.web.loading", "Loading..."),
            ("ui.characters.play", "Play"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let json: BTreeMap<String, String> = serde_json::from_str(&page_json(&entries)).unwrap();
        assert_eq!(json.len(), 4);
        assert_eq!(json["ui.login_error.wrong"], "Wrong \"name\".");
        assert!(!json.contains_key("ui.characters.play"));
    }
}
