//! The pin of a generated land (docs/WORLD.md 15): the land is not committed, its pin is,
//! the land's hash and each file's length and FNV-1a 64, so that a rebuild proves the same
//! inputs still give the same bytes (`gm-tools land build pair --check`, and the generator's
//! test). Written by `gm-tools land build pair --pin`, never by hand.

use std::path::Path;

use anyhow::{Context, Result, bail};
use gm_land::land::{FileEntry, Files};

/// The pin's text of a land's files and hash.
pub fn text(files: &Files, hash: u64) -> String {
    let mut out = String::from(
        "# The land as `gm-tools land build` writes it from its inputs (docs/WORLD.md 15): the\n\
         # land's hash, then each file's length and FNV-1a 64. Written by `land build --pin`;\n\
         # `land build --check` and the generator's test rebuild it and compare.\n",
    );
    out.push_str(&format!("land {hash:#018x}\n"));
    let mut lines: Vec<String> = files
        .iter()
        .map(|(path, bytes)| {
            let f = FileEntry::of(bytes);
            format!("{path} {} {:#018x}", f.bytes, f.hash)
        })
        .collect();
    lines.sort();
    for l in lines {
        out.push_str(&l);
        out.push('\n');
    }
    out
}

/// What differs between a pin and a land's files: each line of the one that is not the
/// other's, at most `most` of them.
pub fn differences(pin: &str, files: &Files, hash: u64, most: usize) -> Vec<String> {
    let want: Vec<&str> = pin.lines().filter(|l| !l.starts_with('#')).collect();
    let got_text = text(files, hash);
    let got: Vec<&str> = got_text.lines().filter(|l| !l.starts_with('#')).collect();
    let mut out = Vec::new();
    for l in &want {
        if !got.contains(l) {
            out.push(format!("pinned, not built: {l}"));
        }
    }
    for l in &got {
        if !want.contains(l) {
            out.push(format!("built, not pinned: {l}"));
        }
    }
    out.truncate(most);
    out
}

/// Write the pin, or with `check` fail unless the land is the pinned one.
pub fn pin(path: &Path, files: &Files, hash: u64, check: bool) -> Result<()> {
    if check {
        let pinned =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let diff = differences(&pinned, files, hash, 12);
        if !diff.is_empty() {
            bail!(
                "the land is not its pin {}: {}\n(rebuild, look, then `land build --pin` and commit the pin with what changed it)",
                path.display(),
                diff.join("\n")
            );
        }
        println!(
            "land pin: {} files, the land {hash:#018x}, as {} says",
            files.len(),
            path.display()
        );
        return Ok(());
    }
    std::fs::write(path, text(files, hash))
        .with_context(|| format!("writing {}", path.display()))?;
    println!(
        "land pin: {} files, the land {hash:#018x}, into {}",
        files.len(),
        path.display()
    );
    Ok(())
}
