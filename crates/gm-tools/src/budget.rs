//! Asset budgets (PLAN.md 2.6): parse `budgets.toml`, lint models and maps, and the self-test
//! that proves the gate rejects an over-budget asset. What a session streams is `art`.

mod art;

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Budgets {
    pub character: CharacterBudget,
    pub map: MapBudget,
    #[allow(dead_code)]
    pub client: ClientBudget,
    pub content: ContentBudget,
    pub art: art::ArtBudget,
    pub sound: SoundBudget,
}

/// What `[sound]` caps of a file under `assets/` (the rest of it is the sound gate's).
#[derive(Debug, Deserialize)]
pub struct SoundBudget {
    /// The music's bank (MUSIC.md 4.3): its own line, outside a first session's files.
    pub max_music_bank_bytes: u64,
    /// The recorded sounds' bank (SOUND.md 2.3), and the same decoded at 16 bits a sample.
    pub max_samples_bytes: u64,
    pub max_samples_held_bytes: u64,
}

#[derive(Debug, Deserialize)]
pub struct CharacterBudget {
    pub max_triangles: u64,
    pub max_bones: u64,
    pub max_texture_size: u32,
    pub max_textures: u64,
    pub max_payload_bytes: u64,
}

#[derive(Debug, Deserialize)]
pub struct MapBudget {
    pub max_bsp_bytes: u64,
    pub max_lightmap_bytes: u64,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct ClientBudget {
    pub max_binary_bytes: u64,
    pub max_regression_bytes: u64,
    pub max_rss_bytes: u64,
    pub min_fps: u32,
}

/// What `[content]` says of the bundle as a whole; `check-look.sh` reads the caps of one file.
#[derive(Debug, Deserialize)]
pub struct ContentBudget {
    /// The interface's share (`art::Share::Interface`): the one definition of what this cap
    /// holds. The look gate reads this tool's verdict.
    pub max_bundle_bytes: u64,
}

pub fn load_budgets(path: &Path) -> Result<Budgets> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

#[derive(Debug)]
pub struct Report {
    pub path: PathBuf,
    pub summary: String,
    pub violations: Vec<String>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.violations.is_empty()
    }
}

/// Facts the checker extracts from a model.
#[derive(Debug, Default)]
pub struct ModelFacts {
    pub triangles: u64,
    pub bones: u64,
    pub textures: Vec<(u32, u32)>,
    pub payload_bytes: u64,
}

fn decode_base64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return None,
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn image_dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
    let reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    Ok(reader.into_dimensions()?)
}

/// Resolve a glTF URI to bytes: `data:` URIs inline, everything else relative to `base`.
fn resolve_uri(uri: &str, base: &Path) -> Result<Vec<u8>> {
    if let Some(rest) = uri.strip_prefix("data:") {
        let (_, payload) = rest.split_once(',').context("malformed data URI")?;
        return decode_base64(payload).context("malformed base64 in data URI");
    }
    let path = base.join(uri);
    fs::read(&path).with_context(|| format!("reading external glTF resource {}", path.display()))
}

pub fn model_facts(path: &Path) -> Result<ModelFacts> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let gltf::Gltf { document, blob } =
        gltf::Gltf::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))?;

    let mut facts = ModelFacts {
        payload_bytes: bytes.len() as u64,
        ..Default::default()
    };

    // Buffers: the GLB blob or external files. External bytes count toward the payload.
    let mut buffers: Vec<Vec<u8>> = Vec::new();
    for buffer in document.buffers() {
        match buffer.source() {
            gltf::buffer::Source::Bin => buffers.push(blob.clone().unwrap_or_default()),
            gltf::buffer::Source::Uri(uri) => {
                let data = resolve_uri(uri, base)?;
                if !uri.starts_with("data:") {
                    facts.payload_bytes += data.len() as u64;
                }
                buffers.push(data);
            }
        }
    }

    for mesh in document.meshes() {
        for prim in mesh.primitives() {
            let count = prim
                .indices()
                .map(|a| a.count())
                .or_else(|| prim.get(&gltf::Semantic::Positions).map(|a| a.count()))
                .unwrap_or(0) as u64;
            facts.triangles += match prim.mode() {
                gltf::mesh::Mode::Triangles => count / 3,
                gltf::mesh::Mode::TriangleStrip | gltf::mesh::Mode::TriangleFan => {
                    count.saturating_sub(2)
                }
                _ => 0,
            };
        }
    }

    facts.bones = document
        .skins()
        .map(|s| s.joints().count() as u64)
        .max()
        .unwrap_or(0);

    for image in document.images() {
        let data: Vec<u8> = match image.source() {
            gltf::image::Source::View { view, .. } => {
                let buf = buffers
                    .get(view.buffer().index())
                    .context("image buffer view out of range")?;
                buf.get(view.offset()..view.offset() + view.length())
                    .context("image buffer view out of range")?
                    .to_vec()
            }
            gltf::image::Source::Uri { uri, .. } => {
                let data = resolve_uri(uri, base)?;
                if !uri.starts_with("data:") {
                    facts.payload_bytes += data.len() as u64;
                }
                data
            }
        };
        facts.textures.push(
            image_dimensions(&data)
                .with_context(|| format!("decoding image header in {}", path.display()))?,
        );
    }
    Ok(facts)
}

pub fn check_model(path: &Path, b: &CharacterBudget) -> Result<Report> {
    let f = model_facts(path)?;
    let mut v = Vec::new();
    if f.triangles > b.max_triangles {
        v.push(format!("{} triangles > {}", f.triangles, b.max_triangles));
    }
    if f.bones > b.max_bones {
        v.push(format!("{} bones > {}", f.bones, b.max_bones));
    }
    if f.textures.len() as u64 > b.max_textures {
        v.push(format!(
            "{} textures > {}",
            f.textures.len(),
            b.max_textures
        ));
    }
    for (w, h) in &f.textures {
        if *w > b.max_texture_size || *h > b.max_texture_size {
            v.push(format!(
                "texture {w}x{h} exceeds {0}x{0}",
                b.max_texture_size
            ));
        }
    }
    if f.payload_bytes > b.max_payload_bytes {
        v.push(format!(
            "{} payload bytes > {}",
            f.payload_bytes, b.max_payload_bytes
        ));
    }
    let tex = f
        .textures
        .iter()
        .map(|(w, h)| format!("{w}x{h}"))
        .collect::<Vec<_>>()
        .join(",");
    Ok(Report {
        path: path.to_owned(),
        summary: format!(
            "tris={} bones={} textures=[{tex}] bytes={}",
            f.triangles, f.bones, f.payload_bytes
        ),
        violations: v,
    })
}

/// An ingested avatar (MODELS.md 5). The container's own reader is the check the hub and the
/// client run; the budget numbers are compared again here so that a change to `budgets.toml`
/// alone is enough to fail an asset.
pub fn check_gmm(path: &Path, b: &CharacterBudget) -> Result<Report> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mut v = Vec::new();
    let summary = match gm_model::Model::decode(&bytes) {
        Ok(m) => {
            let triangles = m.triangles() as u64;
            if triangles > b.max_triangles {
                v.push(format!("{triangles} triangles > {}", b.max_triangles));
            }
            if u32::from(m.tex_w.max(m.tex_h)) > b.max_texture_size {
                v.push(format!(
                    "texture {}x{} exceeds {2}x{2}",
                    m.tex_w, m.tex_h, b.max_texture_size
                ));
            }
            format!(
                "tris={triangles} frame={} texture={}x{} gpu_bytes={} bytes={}",
                gm_model::rig::frame_from_index(m.frame)
                    .map(gm_model::rig::frame_name)
                    .unwrap_or("?"),
                m.tex_w,
                m.tex_h,
                m.gpu_bytes(),
                bytes.len()
            )
        }
        Err(e) => {
            v.push(format!("not a valid .gmm: {e}"));
            format!("bytes={}", bytes.len())
        }
    };
    if bytes.len() as u64 > b.max_payload_bytes {
        v.push(format!(
            "{} payload bytes > {}",
            bytes.len(),
            b.max_payload_bytes
        ));
    }
    Ok(Report {
        path: path.to_owned(),
        summary,
        violations: v,
    })
}

pub fn check_bsp(path: &Path, b: &MapBudget) -> Result<Report> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let header =
        gm_bsp::Bsp::parse_header(&bytes).with_context(|| format!("parsing {}", path.display()))?;
    let lighting = header.lumps[gm_bsp::LUMP_LIGHTING].len as u64;
    let lit = fs::metadata(path.with_extension("lit"))
        .map(|m| m.len().saturating_sub(8))
        .unwrap_or(0);
    let lightmap_bytes = lighting + lit;
    let mut v = Vec::new();
    if bytes.len() as u64 > b.max_bsp_bytes {
        v.push(format!("{} bsp bytes > {}", bytes.len(), b.max_bsp_bytes));
    }
    if lightmap_bytes > b.max_lightmap_bytes {
        v.push(format!(
            "{lightmap_bytes} lightmap bytes (bsp + lit) > {}",
            b.max_lightmap_bytes
        ));
    }
    Ok(Report {
        path: path.to_owned(),
        summary: format!(
            "{:?} bytes={} lightmap_bytes={lightmap_bytes}",
            header.version,
            bytes.len()
        ),
        violations: v,
    })
}

/// The frame a model source's name ends or starts with (MODELS.md 4): a frame's name, or,
/// since content v32 (CONTENT.md 3.2), a body's key, whose frame the `bodies.toml` at the
/// content root (two directories above `models/armour` and `models/avatars`) names.
fn frame_of(path: &Path, name: &str) -> Result<gm_core::vocab::ArchetypeFrame> {
    if let Some(frame) = gm_model::rig::frame_by_name(name) {
        return Ok(frame);
    }
    #[derive(Deserialize)]
    struct BodyRow {
        key: String,
        frame: String,
    }
    #[derive(Deserialize)]
    struct BodiesFile {
        #[serde(default)]
        body: Vec<BodyRow>,
    }
    let bodies = path
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(|root| root.join("bodies.toml"))
        .filter(|p| p.exists());
    if let Some(bodies) = bodies {
        let text =
            fs::read_to_string(&bodies).with_context(|| format!("reading {}", bodies.display()))?;
        let file: BodiesFile =
            toml::from_str(&text).with_context(|| format!("parsing {}", bodies.display()))?;
        if let Some(body) = file.body.iter().find(|b| b.key == name) {
            return gm_model::rig::frame_by_name(&body.frame).with_context(|| {
                format!(
                    "{}: body `{name}` has no frame `{}`",
                    bodies.display(),
                    body.frame
                )
            });
        }
    }
    bail!(
        "{}: `{name}` is neither a frame nor a body of bodies.toml",
        path.display()
    )
}

/// An armour overlay source, `models/armour/<model>_<frame>.glb` or, for a body's own cut,
/// `<model>_<body>.glb` (CONTENT.md 3.3), judged as `gm-tools content build` will ingest
/// it (the overlay row of the budgets, no envelope, the standard rig's bones).
pub fn check_overlay(path: &Path) -> Result<Report> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let name = stem.rsplit_once('_').map_or(stem, |(_, f)| f);
    let frame = frame_of(path, name)?;
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let (report, _) = gm_ingest::ingest_overlay(&bytes, frame);
    let f = &report.facts;
    Ok(Report {
        path: path.to_owned(),
        summary: format!(
            "overlay tris={} bones={} textures=[{}x{}] bytes={}",
            f.triangles, f.bones, f.texture[0], f.texture[1], f.bytes
        ),
        violations: report.violations,
    })
}

/// An official avatar's source, `models/avatars/<frame>_<armour>.glb` or a body's
/// `<body>.glb` (CONTENT.md 3.2), judged as `gm-tools content build` will ingest it (the avatar rules: the envelope, the pose, the budgets, the
/// standard rig's bones). Since 2026-10-15 the file keeps the pack's whole armature, as the
/// armour sources do: the bake of a cloth patch (CONTENT.md 3.3) wants the body exactly as
/// the cuts were made on it, and the ingestion keeps the bones it knows.
pub fn check_avatar(path: &Path) -> Result<Report> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let name = stem.split_once('_').map_or(stem, |(f, _)| f);
    let frame = frame_of(path, name)?;
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let (report, _) = gm_ingest::ingest(&bytes, frame);
    let f = &report.facts;
    Ok(Report {
        path: path.to_owned(),
        summary: format!(
            "avatar tris={} bones={} textures=[{}x{}] bytes={}",
            f.triangles, f.bones, f.texture[0], f.texture[1], f.bytes
        ),
        violations: report.violations,
    })
}

/// The frame of one of the cast (CONTENT.md 3.2, 7.3): `models/creatures/<model>.glb` is
/// ingested for the frame of the row that names it, a creature's or a preset's (by its
/// `model`, or by the row's own name), or a `[[look]]` of avatars.toml (a trader's).
fn cast_frame(path: &Path, name: &str) -> Result<Option<gm_core::vocab::ArchetypeFrame>> {
    // (A creature is named by its `key`, a preset by its `name`.)
    #[derive(Deserialize)]
    struct Row {
        key: Option<String>,
        name: Option<String>,
        frame: String,
        model: Option<String>,
    }
    #[derive(Deserialize)]
    struct File {
        #[serde(default)]
        creature: Vec<Row>,
        #[serde(default)]
        build: Vec<Row>,
        #[serde(default)]
        look: Vec<Row>,
    }
    let Some(root) = path.parent().and_then(Path::parent).and_then(Path::parent) else {
        return Ok(None);
    };
    let mut rows = Vec::new();
    for table in ["creatures.toml", "builds.toml", "avatars.toml"] {
        let file = root.join(table);
        if !file.exists() {
            continue;
        }
        let text =
            fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
        let parsed: File =
            toml::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
        rows.extend(parsed.creature);
        rows.extend(parsed.build);
        rows.extend(parsed.look);
    }
    // (A model made before its row names it is still the row's of its own name.)
    let named = rows
        .iter()
        .find(|r| r.model.as_deref() == Some(name))
        .or_else(|| {
            rows.iter()
                .find(|r| r.key.as_deref().or(r.name.as_deref()) == Some(name))
        });
    Ok(named.and_then(|r| gm_model::rig::frame_by_name(&r.frame)))
}

/// One of the cast's source, `models/creatures/<model>.glb` (CONTENT.md 3.2): an avatar's
/// source in everything (the pack's whole armature until ingestion), judged as the content
/// build will ingest it, for the frame of the row that names it. A model no row names yet
/// (somebody made before the row that will wear it) must be a model of some frame.
pub fn check_creature(path: &Path) -> Result<Report> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let (frame, note) = match cast_frame(path, stem)? {
        Some(frame) => (frame, String::new()),
        None => {
            let fits = gm_model::rig::FRAMES
                .into_iter()
                .find(|f| gm_ingest::ingest(&bytes, *f).0.violations.is_empty());
            let frame = fits.unwrap_or(gm_core::vocab::ArchetypeFrame::Striker);
            (
                frame,
                format!(" (no row names it yet: it fits a {frame:?})"),
            )
        }
    };
    let (report, _) = gm_ingest::ingest(&bytes, frame);
    let f = &report.facts;
    Ok(Report {
        path: path.to_owned(),
        summary: format!(
            "cast tris={} bones={} textures=[{}x{}] bytes={}{note}",
            f.triangles, f.bones, f.texture[0], f.texture[1], f.bytes
        ),
        violations: report.violations,
    })
}

/// The music's bank (MUSIC.md 4): a `GMB1` file within `[sound] max_music_bank_bytes`.
pub fn check_music_bank(path: &Path, b: &SoundBudget) -> Result<Report> {
    let bytes = fs::metadata(path)
        .with_context(|| format!("reading {}", path.display()))?
        .len();
    let mut head = [0u8; 4];
    let read = fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut head))?;
    let mut violations = Vec::new();
    if read < 4 || &head != b"GMB1" {
        violations.push("not a music bank: it does not begin with GMB1".to_string());
    }
    if bytes > b.max_music_bank_bytes {
        violations.push(format!(
            "music bank of {bytes} bytes exceeds [sound] max_music_bank_bytes = {}",
            b.max_music_bank_bytes
        ));
    }
    Ok(Report {
        path: path.to_path_buf(),
        summary: format!("music bank, {bytes} bytes of {}", b.max_music_bank_bytes),
        violations,
    })
}

/// The recorded sounds' bank (SOUND.md 2.3): a `GSB1` file within `[sound]
/// max_samples_bytes`, its takes decoded within `max_samples_held_bytes`.
pub fn check_samples_bank(path: &Path, b: &SoundBudget) -> Result<Report> {
    let data = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let bytes = data.len() as u64;
    let mut violations = Vec::new();
    let held = match gm_model::sound::bank::Table::read(&data) {
        Ok(t) => 2 * t.samples() as u64,
        Err(e) => {
            violations.push(format!("not a bank of recorded sounds: {e}"));
            0
        }
    };
    for (what, n, line, most) in [
        ("the bank", bytes, "max_samples_bytes", b.max_samples_bytes),
        (
            "its takes decoded",
            held,
            "max_samples_held_bytes",
            b.max_samples_held_bytes,
        ),
    ] {
        if n > most {
            violations.push(format!(
                "{what}, {n} bytes, exceeds [sound] {line} = {most}"
            ));
        }
    }
    Ok(Report {
        path: path.to_path_buf(),
        summary: format!(
            "recorded sounds, {bytes} bytes of {}, {held} decoded of {}",
            b.max_samples_bytes, b.max_samples_held_bytes
        ),
        violations,
    })
}

pub fn check_paths(paths: &[PathBuf], budgets: &Budgets) -> Result<Vec<Report>> {
    let mut reports = Vec::new();
    for root in paths {
        if !root.exists() {
            bail!("{} does not exist", root.display());
        }
        let walker = walkdir::WalkDir::new(root).sort_by_file_name();
        for entry in walker {
            let entry = entry?;
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase());
            let parent = p.parent().and_then(|d| d.file_name());
            let armour = parent.is_some_and(|d| d == "armour");
            let avatar = parent.is_some_and(|d| d == "avatars");
            let cast = parent.is_some_and(|d| d == "creatures");
            match ext.as_deref() {
                // An armour source (CONTENT.md 3.3) is cut on the pack's whole armature and keeps
                // it until ingestion: it is checked by the overlay rules the content build applies.
                Some("glb") | Some("gltf") if armour => reports.push(check_overlay(p)?),
                Some("glb") | Some("gltf") if avatar => reports.push(check_avatar(p)?),
                Some("glb") | Some("gltf") if cast => reports.push(check_creature(p)?),
                Some("glb") | Some("gltf") => reports.push(check_model(p, &budgets.character)?),
                // The world's scenery has limits of its own (`art::check`).
                Some("gmm") if p.components().any(|c| c.as_os_str() == "world") => {}
                Some("gmm") => reports.push(check_gmm(p, &budgets.character)?),
                Some("bsp") => reports.push(check_bsp(p, &budgets.map)?),
                Some("gmb") => reports.push(check_music_bank(p, &budgets.sound)?),
                Some("gsb") => reports.push(check_samples_bank(p, &budgets.sound)?),
                _ => {}
            }
        }
    }
    Ok(reports)
}

pub fn check_cli(paths: &[PathBuf], budgets_path: &Path) -> Result<()> {
    let budgets = load_budgets(budgets_path)?;
    let mut reports = check_paths(paths, &budgets)?;
    let assets = reports.len();
    // A whole assets directory is also weighed as a session; single files are not one.
    for root in paths.iter().filter(|p| p.join("built/content").is_dir()) {
        reports.extend(art::check(root, &budgets)?);
    }
    let mut failed = 0;
    for r in &reports {
        if r.ok() {
            println!("OK    {} ({})", r.path.display(), r.summary);
        } else {
            failed += 1;
            println!("FAIL  {} ({})", r.path.display(), r.summary);
            for v in &r.violations {
                println!("      - {v}");
            }
        }
    }
    println!(
        "budget check: {assets} assets, {} lines of [art], {failed} over budget",
        reports.len() - assets
    );
    if failed > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// Generate an over-budget and an in-budget model, and an art pack of each kind, run the checker
/// on all, and fail unless the verdicts are exactly "rejected" and "accepted".
pub fn self_test(budgets_path: &Path) -> Result<()> {
    let budgets = load_budgets(budgets_path)?;
    let b = &budgets.character;
    let dir = std::env::temp_dir().join(format!("gm-tools-selftest-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let result = (|| -> Result<()> {
        let over = dir.join("over_budget.glb");
        fs::write(
            &over,
            crate::glb::synthetic(&crate::glb::Spec {
                triangles: (b.max_triangles + 1500) as u32,
                bones: (b.max_bones + 8) as u32,
                textures: vec![(b.max_texture_size * 2, b.max_texture_size * 2), (64, 64)],
            })?,
        )?;
        let within = dir.join("in_budget.glb");
        fs::write(
            &within,
            crate::glb::synthetic(&crate::glb::Spec {
                triangles: (b.max_triangles / 3) as u32,
                bones: (b.max_bones - 8) as u32,
                textures: vec![(b.max_texture_size / 2, b.max_texture_size / 2)],
            })?,
        )?;
        let over_report = check_model(&over, b)?;
        let within_report = check_model(&within, b)?;
        println!(
            "over-budget model:  {} -> {} violations",
            over_report.summary,
            over_report.violations.len()
        );
        for v in &over_report.violations {
            println!("  - {v}");
        }
        println!(
            "in-budget model:    {} -> {} violations",
            within_report.summary,
            within_report.violations.len()
        );
        if over_report.violations.len() < 4 {
            bail!(
                "self-test FAIL: expected the over-budget model to violate triangles, bones, texture count and texture size"
            );
        }
        if !within_report.ok() {
            bail!(
                "self-test FAIL: the in-budget model was rejected: {:?}",
                within_report.violations
            );
        }
        // A music bank one byte over its line fails; one at it passes.
        let bank = dir.join("over.gmb");
        let mut bytes = b"GMB1".to_vec();
        bytes.resize(budgets.sound.max_music_bank_bytes as usize + 1, 0);
        fs::write(&bank, &bytes)?;
        let over = check_music_bank(&bank, &budgets.sound)?;
        bytes.pop();
        fs::write(&bank, &bytes)?;
        let at = check_music_bank(&bank, &budgets.sound)?;
        println!(
            "over-budget bank:   {} -> {} violations",
            over.summary,
            over.violations.len()
        );
        if over.ok() || !at.ok() {
            bail!("self-test FAIL: the music bank's line did not judge a bank one byte over it");
        }
        art::self_test(&dir, &budgets)?;
        println!(
            "self-test OK: the over-budget asset fails the gate and the in-budget asset passes"
        );
        Ok(())
    })();
    let _ = fs::remove_dir_all(&dir);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of the cast is an avatar's source (the pack's whole armature) judged for the
    /// frame of the row that names it; one no row names yet must fit some frame.
    #[test]
    fn a_creatures_model_is_judged_as_the_content_build_will_ingest_it() {
        let dir =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content/models/creatures");
        // The Warden is a creature's row, a colossus; the Ironclad a preset's.
        for key in ["warden", "dummy", "ironclad", "cutthroat"] {
            let report = check_creature(&dir.join(format!("{key}.glb"))).expect("the file reads");
            assert!(
                report.violations.is_empty(),
                "{key}: {:?}",
                report.violations
            );
            // (The straw dummy's hands are its post's: no finger of it moves a vertex.)
            let bones = if key == "dummy" {
                "bones=24"
            } else {
                "bones=54"
            };
            assert!(report.summary.contains(bones), "{}", report.summary);
            assert!(
                !report.summary.contains("no row names it"),
                "{}",
                report.summary
            );
        }
        let frame = |key: &str| cast_frame(&dir.join(format!("{key}.glb")), key).unwrap();
        assert_eq!(
            frame("warden"),
            Some(gm_core::vocab::ArchetypeFrame::Colossus)
        );
        assert_eq!(
            frame("cutthroat"),
            Some(gm_core::vocab::ArchetypeFrame::Infiltrator)
        );
        assert_eq!(
            frame("ironclad"),
            Some(gm_core::vocab::ArchetypeFrame::Colossus)
        );
        // A trader's is a `[[look]]` of avatars.toml; a model no row names has no frame.
        assert_eq!(
            frame("keeper"),
            Some(gm_core::vocab::ArchetypeFrame::Striker)
        );
        assert_eq!(frame("nobody"), None);
        let report = check_creature(&dir.join("keeper.glb")).expect("the file reads");
        assert!(report.violations.is_empty(), "{:?}", report.violations);
    }
}
