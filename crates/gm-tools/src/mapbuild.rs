//! `gm-tools map build`: the ericw-tools wrapper (qbsp -> vis -> light), and `map info`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

pub struct Tools {
    pub qbsp: PathBuf,
    pub vis: PathBuf,
    pub light: PathBuf,
}

fn exe(dir: &Path, name: &str) -> Option<PathBuf> {
    [dir.join(name), dir.join(format!("{name}.exe"))]
        .into_iter()
        .find(|candidate| candidate.is_file())
}

fn tools_in(dir: &Path) -> Option<Tools> {
    Some(Tools {
        qbsp: exe(dir, "qbsp")?,
        vis: exe(dir, "vis")?,
        light: exe(dir, "light")?,
    })
}

/// Locate qbsp/vis/light: explicit dir, `$ERICW_TOOLS_DIR`, `tools/ericw-tools` (relative to the
/// working directory and to the workspace root), then `PATH`.
pub fn find_tools(explicit: Option<&Path>) -> Result<Tools> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = explicit {
        dirs.push(d.to_owned());
    }
    if let Ok(d) = std::env::var("ERICW_TOOLS_DIR") {
        dirs.push(PathBuf::from(d));
    }
    dirs.push(PathBuf::from("tools/ericw-tools"));
    dirs.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/ericw-tools"));
    if let Ok(path) = std::env::var("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    for d in &dirs {
        if let Some(t) = tools_in(d) {
            return Ok(t);
        }
    }
    bail!(
        "ericw-tools (qbsp, vis, light) not found. Run scripts/fetch-ericw-tools.sh, set \
         ERICW_TOOLS_DIR, or pass --tools-dir."
    )
}

pub struct BuildOptions {
    pub out_dir: PathBuf,
    pub wad_dir: PathBuf,
    pub bsp2: bool,
    pub fast: bool,
    pub no_light: bool,
}

pub(crate) fn run(exe: &Path, args: &[&str]) -> Result<()> {
    println!("+ {} {}", exe.display(), args.join(" "));
    let status = Command::new(exe)
        .args(args)
        .status()
        .with_context(|| format!("running {}", exe.display()))?;
    if !status.success() {
        bail!("{} failed with {status}", exe.display());
    }
    Ok(())
}

/// Whether a map's source asks for its textures' pixels inside the BSP.
pub fn embeds_textures(map_source: &str) -> bool {
    map_source
        .lines()
        .take_while(|l| !l.trim_start().starts_with('('))
        .any(|l| {
            let mut words = l.split('"').filter(|w| !w.trim().is_empty());
            words.next() == Some("gm_embed_textures") && words.next() == Some("1")
        })
}

/// A BSP with every texture's pixels taken out: its name and its size stay, and the four
/// offsets to its levels are zero, which is how a BSP says a texture lies elsewhere.
pub fn strip_textures(bsp: &[u8]) -> Result<Vec<u8>> {
    const LUMPS: usize = 15;
    const TEXTURES: usize = 2;
    const HEADER: usize = 4 + LUMPS * 8;
    const MIPTEX: usize = 40;
    let u32_at = |b: &[u8], at: usize| -> Result<usize> {
        let s: [u8; 4] = b.get(at..at + 4).context("truncated BSP")?.try_into()?;
        Ok(u32::from_le_bytes(s) as usize)
    };
    if bsp.len() < HEADER {
        bail!("truncated BSP");
    }
    let mut lumps = [(0usize, 0usize); LUMPS];
    for (i, l) in lumps.iter_mut().enumerate() {
        *l = (u32_at(bsp, 4 + i * 8)?, u32_at(bsp, 8 + i * 8)?);
        if l.0 + l.1 > bsp.len() {
            bail!("BSP lump {i} runs past the end of the file");
        }
    }
    let old = &bsp[lumps[TEXTURES].0..lumps[TEXTURES].0 + lumps[TEXTURES].1];
    let mut textures = Vec::new();
    if !old.is_empty() {
        let count = u32_at(old, 0)?;
        let mut heads = Vec::new();
        let mut offsets = Vec::new();
        for i in 0..count {
            let at = u32_at(old, 4 + i * 4)?;
            // A texture the compiler did not find has no entry at all.
            if at == u32::MAX as usize {
                offsets.push(u32::MAX);
                continue;
            }
            let head = old.get(at..at + 24).context("truncated BSP texture")?;
            offsets.push((4 + count * 4 + heads.len()) as u32);
            heads.extend_from_slice(head);
            heads.extend_from_slice(&[0u8; MIPTEX - 24]);
        }
        textures.extend_from_slice(&(count as u32).to_le_bytes());
        for o in offsets {
            textures.extend_from_slice(&o.to_le_bytes());
        }
        textures.extend_from_slice(&heads);
    }
    // Every lump where it was in the order of the file, the textures rewritten.
    let mut order: Vec<usize> = (0..LUMPS).collect();
    order.sort_by_key(|&i| lumps[i].0);
    let mut out = vec![0u8; HEADER];
    out[0..4].copy_from_slice(&bsp[0..4]);
    for i in order {
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
        let data: &[u8] = if i == TEXTURES {
            &textures
        } else {
            &bsp[lumps[i].0..lumps[i].0 + lumps[i].1]
        };
        let ofs = out.len();
        out[4 + i * 8..8 + i * 8].copy_from_slice(&(ofs as u32).to_le_bytes());
        out[8 + i * 8..12 + i * 8].copy_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
    }
    Ok(out)
}

/// Compile `map` into `<out_dir>/<stem>.bsp` (+ `.lit`). Returns the BSP path.
pub fn build(map: &Path, opts: &BuildOptions, tools: &Tools) -> Result<PathBuf> {
    if !map.is_file() {
        bail!("map source {} does not exist", map.display());
    }
    fs::create_dir_all(&opts.out_dir)?;
    let stem = map.file_stem().context("map path has no file name")?;
    let bsp = opts.out_dir.join(stem).with_extension("bsp");
    let bsp_s = bsp.to_str().context("non-UTF-8 output path")?;
    let map_s = map.to_str().context("non-UTF-8 map path")?;
    let wad_s = opts.wad_dir.to_str().context("non-UTF-8 wad dir")?;

    let mut qbsp = vec!["-log", "0", "-nopercent", "-leaktest", "-wadpath", wad_s];
    if opts.bsp2 {
        qbsp.push("-bsp2");
    }
    qbsp.extend([map_s, bsp_s]);
    run(&tools.qbsp, &qbsp)?;

    // One thread: a portal is cut short by what the portals finished before it already know,
    // so with several the order they finish in shows in the bytes (measured 2026-12-23 on
    // the town: three runs on sixteen threads, three different lumps; on one, one).
    let mut vis = vec!["-log", "0", "-nopercent", "-threads", "1"];
    if opts.fast {
        vis.push("-fast");
    }
    vis.push(bsp_s);
    run(&tools.vis, &vis)?;

    if !opts.no_light {
        // Sixteen samples a luxel and a soft filter; one thread, because `light` lays the
        // lightmaps out in the order its threads finish: on one thread a map is the same
        // bytes every time on one machine, and the same but for a few light samples on
        // another (BUILDING.md, "First build": measured 2026-12-23).
        run(
            &tools.light,
            &[
                "-log",
                "0",
                "-nopercent",
                "-threads",
                "1",
                "-extra4",
                "-soft",
                "-lit",
                bsp_s,
            ],
        )?;
    }
    // Last, so vis and light never see it: the crouched hull (MODES.md 3.5).
    crate::crouch::add(map, &bsp, &opts.wad_dir, tools)?;
    // A game map names its tiles and carries no pixels: the client draws them from the
    // pack (CONTENT.md 15), and the WAD's stand-ins are for the compilers and the editor.
    // They are taken out here and not by `qbsp -notex`, because `light` reads each
    // texture's colour for the light it bounces. A map whose worldspawn says
    // `"gm_embed_textures" "1"` keeps them and is drawn from them: the test room, which
    // every renderer test loads by itself.
    let source = fs::read_to_string(map).with_context(|| format!("reading {}", map.display()))?;
    if !embeds_textures(&source) {
        let with = fs::read(&bsp).with_context(|| format!("reading {}", bsp.display()))?;
        let without = strip_textures(&with)?;
        fs::write(&bsp, &without).with_context(|| format!("writing {}", bsp.display()))?;
    }
    let size = fs::metadata(&bsp)?.len();
    let lit = bsp.with_extension("lit");
    let lit_size = fs::metadata(&lit).map(|m| m.len()).unwrap_or(0);
    println!(
        "map build: {} ({size} bytes), {} ({lit_size} bytes)",
        bsp.display(),
        lit.display()
    );
    Ok(bsp)
}

/// Print what the loader sees in a compiled map.
pub fn info(bsp_path: &Path) -> Result<()> {
    let bsp =
        gm_bsp::Bsp::load(bsp_path).with_context(|| format!("loading {}", bsp_path.display()))?;
    let world = bsp.models.first().context("BSP has no models")?;
    println!("{}: {:?}", bsp_path.display(), bsp.version);
    println!(
        "  planes {}  vertices {}  edges {}  faces {}  nodes {}  leaves {}  clipnodes {}  models {}",
        bsp.planes.len(),
        bsp.vertices.len(),
        bsp.edges.len(),
        bsp.faces.len(),
        bsp.nodes.len(),
        bsp.leaves.len(),
        bsp.clipnodes.len(),
        bsp.models.len()
    );
    println!("  world bounds {:?} .. {:?}", world.mins, world.maxs);
    println!(
        "  crouched hull {}",
        if bsp.has_crouch_hull() {
            "yes"
        } else {
            "NO (gm-tools map crouch)"
        }
    );
    println!(
        "  lighting {} bytes, lit {}, visdata {} bytes, entities {}",
        bsp.lighting.len(),
        if bsp.lit.is_some() { "yes" } else { "no" },
        bsp.visdata.len(),
        bsp.entities.len()
    );
    let lm = bsp.lightmap_stats();
    println!(
        "  lightmapped faces {} of {}, {} luxels, largest {}x{}",
        lm.lit_faces,
        bsp.faces.len(),
        lm.luxels,
        lm.max_width,
        lm.max_height
    );
    for t in &bsp.textures {
        println!(
            "  texture {:<16} {}x{} {}",
            t.name,
            t.width,
            t.height,
            if t.pixels.is_some() {
                "embedded"
            } else {
                "no data"
            }
        );
    }
    let mut classes: Vec<&str> = bsp.entities.iter().map(|e| e.classname()).collect();
    classes.sort_unstable();
    classes.dedup();
    for c in classes {
        let n = bsp.entities.iter().filter(|e| e.classname() == c).count();
        println!("  entity {c} x{n}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_asks_for_its_pixels_in_its_worldspawn_and_nowhere_else() {
        let asks = "{\n\"classname\" \"worldspawn\"\n\"gm_embed_textures\" \"1\"\n{\n( 0 0 0 ) ( 1 0 0 ) ( 0 1 0 ) cobble 0 0 0 1 1\n";
        assert!(embeds_textures(asks));
        assert!(!embeds_textures(&asks.replace("\"1\"", "\"0\"")));
        let later = "{\n\"classname\" \"worldspawn\"\n{\n( 0 0 0 ) ( 1 0 0 ) ( 0 1 0 ) cobble 0 0 0 1 1\n}\n}\n{\n\"gm_embed_textures\" \"1\"\n}\n";
        assert!(!embeds_textures(later));
    }

    #[test]
    fn a_map_without_its_pixels_is_the_same_map() {
        // The test room carries its stand-ins: taken out, everything else reads the same.
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps/built/test_room.bsp");
        let with = fs::read(path).unwrap();
        let before = gm_bsp::Bsp::parse(&with).unwrap();
        assert!(before.textures.iter().all(|t| t.pixels.is_some()));
        let without = strip_textures(&with).unwrap();
        assert!(without.len() < with.len() / 2);
        let after = gm_bsp::Bsp::parse(&without).unwrap();
        assert_eq!(after.textures.len(), before.textures.len());
        for (a, b) in after.textures.iter().zip(&before.textures) {
            assert_eq!((&a.name, a.width, a.height), (&b.name, b.width, b.height));
            assert!(a.pixels.is_none());
        }
        assert_eq!(after.faces.len(), before.faces.len());
        assert_eq!(after.vertices, before.vertices);
        assert_eq!(after.entities.len(), before.entities.len());
        // And taking them out of a map that has none changes nothing.
        assert_eq!(strip_textures(&without).unwrap(), without);
    }
}
