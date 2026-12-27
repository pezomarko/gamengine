//! What the land wears (`assets/content/wear.toml`, CONTENT.md 16) and the cover it grows
//! (`cover.toml`, CONTENT.md 17) read with gm-content and
//! encoded for the native client, which includes the bytes and decodes them (`land::wear`):
//! the table's one reader stays gm-content's, and the client links no TOML reader. The
//! table's numbers are held to their ranges here too.
//! `gm-tools content check` holds the table to the world's tiles and the lands' palettes.
//!
//! The shaders go into the client without their comments and their indentation (WORLD.md 8,
//! "The land in a browser": a browser fetches every byte of the module; the comments were
//! 12 KB of the land's 28 KB). WGSL has no strings, so a `//` begins a comment wherever it
//! is; the sources in `src/` are what is read and changed.

fn main() {
    let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo says"));
    let path = dir
        .join("../../assets/content")
        .join(gm_content::wear::FILE);
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let table = gm_content::wear::Table::parse(&text).unwrap_or_else(|e| panic!("{e}"));
    // Its numbers held to their ranges before they are encoded (review RV4, F3: a repeat
    // of 0 m parsed, and the shader divided by it); which tiles and paints exist is
    // `gm-tools content check`'s to say.
    let bad = table.problems(|_| true, |_| true);
    assert!(bad.is_empty(), "{}: {}", path.display(), bad.join("; "));
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("cargo says"));
    std::fs::write(out.join("wear.bin"), table.encode()).expect("the build's own directory");
    // The ground cover grown round the eye (CONTENT.md 17), the same way.
    let path = dir
        .join("../../assets/content")
        .join(gm_content::cover::FILE);
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let cover = gm_content::cover::Table::parse(&text).unwrap_or_else(|e| panic!("{e}"));
    let bad = cover.problems(|_| true, |_| true);
    assert!(bad.is_empty(), "{}: {}", path.display(), bad.join("; "));
    std::fs::write(out.join("cover.bin"), cover.encode()).expect("the build's own directory");
    for shader in ["land", "shader", "scenery", "globals"] {
        let path = dir.join("src").join(format!("{shader}.wgsl"));
        println!("cargo:rerun-if-changed={}", path.display());
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        assert!(
            !text.contains("/*"),
            "{}: a block comment is not stripped",
            path.display()
        );
        let mut bare = String::with_capacity(text.len());
        for line in text.lines() {
            let code = line.split("//").next().unwrap_or("").trim();
            if !code.is_empty() {
                bare.push_str(code);
                bare.push('\n');
            }
        }
        std::fs::write(out.join(format!("{shader}.wgsl")), bare)
            .expect("the build's own directory");
    }
}
