//! What the land wears (`assets/content/wear.toml`, CONTENT.md 16) read with gm-content and
//! encoded for the native client, which includes the bytes and decodes them (`land::wear`):
//! the table's one reader stays gm-content's, and the client links no TOML reader.
//! `gm-tools content check` holds the table to the world's tiles and the lands' palettes.

fn main() {
    let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo says"));
    let path = dir
        .join("../../assets/content")
        .join(gm_content::wear::FILE);
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let table = gm_content::wear::Table::parse(&text).unwrap_or_else(|e| panic!("{e}"));
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("cargo says"));
    std::fs::write(out.join("wear.bin"), table.encode()).expect("the build's own directory");
}
