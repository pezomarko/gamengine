//! The library of generated models (docs/CONTENT.md 7.9): its `.glb` files held to the kind
//! they are for and written as the client reads them, without a row in any of the game's
//! tables: what the fitting room (`gm-client --headless --pieces`) stands and pictures.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Subcommand;
use gm_ingest::scenery::{Class, bounds, ingest_scenery};
use gm_ingest::source::Fit;

#[derive(Subcommand)]
pub enum Gen3dCmd {
    /// Ingest loose models: `<out>/<name>.gmm` each, and a line of JSON with what it costs.
    Ingest {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        /// Held in a hand (CONTENT.md 3.1) and not standing in a map (14.3).
        #[arg(long)]
        prop: bool,
        /// Scenery of the large class (3,000 triangles, a 512 atlas).
        #[arg(long)]
        hero: bool,
    },
}

pub fn run(cmd: Gen3dCmd) -> Result<()> {
    let Gen3dCmd::Ingest {
        files,
        out,
        prop,
        hero,
    } = cmd;
    std::fs::create_dir_all(&out).with_context(|| out.display().to_string())?;
    let mut refused = 0;
    for file in &files {
        if let Err(e) = ingest(file, &out, prop, hero) {
            refused += 1;
            eprintln!("{}: {e:#}", file.display());
        }
    }
    if refused > 0 {
        bail!("{refused} of {} models refused", files.len());
    }
    Ok(())
}

fn ingest(file: &Path, out: &Path, prop: bool, hero: bool) -> Result<()> {
    let bytes = std::fs::read(file)?;
    let (report, made) = if prop {
        gm_ingest::ingest_prop(&bytes, Fit::default())
    } else {
        ingest_scenery(&bytes, Class { hero })
    };
    let Some(made) = made else {
        bail!("{}", report.violations.join("; "));
    };
    let name = file
        .file_stem()
        .context("a file without a name")?
        .to_string_lossy();
    std::fs::write(out.join(format!("{name}.gmm")), &made.gmm)?;
    let size = bounds(&made.model);
    println!(
        "{}",
        serde_json::json!({
            "key": name,
            "triangles": report.facts.triangles,
            "vertices": report.facts.vertices,
            "bytes": made.gmm.len(),
            "etc_bytes": made.etc.as_ref().map(Vec::len),
            "mins": size.min,
            "maxs": size.max,
        })
    );
    Ok(())
}
