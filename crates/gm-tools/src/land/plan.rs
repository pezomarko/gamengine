//! `gm-tools land plan DIR --out FILE.png --tiles c0,c1,r0,r1 [--scale M]`: the plan of a
//! window of a land's tiles, drawn as `land picture` draws it (docs/WORLD.md 15) but from the
//! window's tiles alone (and every piece and place), so that a small window of a large land
//! costs what the window is and not the reading of every tile: the land editor (docs/EDITOR.md
//! 2) asks for windows of two tiles by two as its view moves, and `land picture` read all
//! 1,482 tiles of the first build for each of them (about 2.4 s a window on this machine).
//! The frame, the scale and the drawing are `picture.rs`'s; nothing is drawn differently.

use std::path::Path;

use anyhow::{Context, Result, bail};

use super::check::View;
use super::picture;

/// The window's plan written to `out`.
pub fn run(dir: &Path, out: &Path, scale: f64, tiles: [i32; 4]) -> Result<()> {
    let t0 = std::time::Instant::now();
    let [c0, c1, r0, r1] = tiles;
    if c0 > c1 || r0 > r1 {
        bail!("land plan: an empty window of tiles ({c0}..{c1}, {r0}..{r1})");
    }
    let land = gm_land::LandDir::open(dir)
        .with_context(|| format!("reading the land in {}", dir.display()))?;
    let mut held = Vec::new();
    let mut refused = Vec::new();
    // The window's tiles and one tile round them: a crown or a shell whose origin stands on
    // a neighbour reaches into the window, and the picture is then the same as the whole
    // land's (`land picture`) pixel for pixel.
    for t in &land.manifest.tiles {
        let [c, r] = t.at;
        if c < c0 - 1 || c > c1 + 1 || r < r0 - 1 || r > r1 + 1 {
            continue;
        }
        match land.tile(t.at) {
            Ok(read) => held.push((read.tile, read.data, t.file)),
            Err(e) => refused.push(e.to_string()),
        }
    }
    if held.is_empty() {
        bail!("land plan: no tile of the land lies in the window ({c0}..{c1}, {r0}..{r1})");
    }
    let pieces = land
        .manifest
        .pieces
        .iter()
        .map(|p| land.piece(&p.name))
        .collect::<Result<Vec<_>, _>>()?;
    let places = land.manifest.entities()?;
    let view = View {
        manifest: land.manifest,
        tiles: held,
        pieces,
        places,
        refused,
    };
    let img = picture::draw(&view, scale, Some(tiles))?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    img.save(out)
        .with_context(|| format!("writing {}", out.display()))?;
    println!(
        "land plan: {} by {} pixels at {scale} m a pixel of the tiles {c0}..{c1}, {r0}..{r1} ({} read) into {}, {:.1} s",
        img.width(),
        img.height(),
        view.tiles.len(),
        out.display(),
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
