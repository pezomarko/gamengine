//! `gm-tools scene-pack`: the scene table as a zone would send it, for the scenes' bench
//! (docs/SCENES.md 8.1). A client reads no content: it is sent the pack by its zone. The
//! bench has no zone, so the rows are written here, in the wire's own coding, and the
//! offline client is handed the file (`gm-client --scene KEY --scene-pack FILE`).

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use gm_core::tick::TickRate;

/// Write the scenes of the content in `dir` to `out`, and the kinds of its fixtures (START.md
/// 5, "Doors") beside them as `out` ending in `.kinds`; and say what was written.
pub fn run(dir: &Path, out: &Path) -> Result<()> {
    let pack = gm_content::load_dir(dir, TickRate::COMBAT)
        .map_err(|e| anyhow!("{e}"))
        .context("the tables")?;
    let bytes = bitcode::encode(&pack.scenes);
    std::fs::write(out, &bytes).with_context(|| format!("writing {}", out.display()))?;
    let kinds = out.with_extension("kinds");
    std::fs::write(&kinds, bitcode::encode(&pack.fixtures))
        .with_context(|| format!("writing {}", kinds.display()))?;
    let keys: Vec<&str> = pack.scenes.iter().map(|s| s.key.as_str()).collect();
    println!(
        "scene-pack: {} rows ({}), {} bytes, {}",
        keys.len(),
        keys.join(", "),
        bytes.len(),
        out.display()
    );
    Ok(())
}
