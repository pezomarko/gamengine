//! Scenery (CONTENT.md 14): a model that stands in a map. The file is read as a prop's is
//! (rigid geometry, one atlas, everything on bone 0) with no fit: it is already in the
//! map's scale, standing on its origin, as `scripts/art/scenery.py` writes it. What is
//! checked here is what a map generator and the renderer rely on.

use gm_model::format::{self, FLAG_CUTOUT, FLAG_SCENERY, FLAG_TWO_SIDED, TextureFormat, limits};
use gm_model::{Model, rig};

use crate::{Ingested, MAX_UPLOAD_BYTES, Report, UV_SLACK, source, texture, variant_of};
// Where a model's origin is (the ground under it, the wall behind it, the block it lies
// on) is its row's word in the table, and is checked there against the bounds.

/// The class a model is held to: its row's in `assets/scenery/scenery.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class {
    pub hero: bool,
}

impl Class {
    pub fn max_triangles(self) -> usize {
        if self.hero {
            limits::SCENERY_HERO_MAX_TRIANGLES
        } else {
            limits::SCENERY_MAX_TRIANGLES
        }
    }

    pub fn max_texture(self) -> u16 {
        if self.hero {
            limits::SCENERY_HERO_MAX_TEXTURE
        } else {
            limits::SCENERY_MAX_TEXTURE
        }
    }
}

/// The box a model fills, in units, as the map sees it at yaw 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

pub fn bounds(model: &Model) -> Bounds {
    let mut b = Bounds {
        min: [f32::MAX; 3],
        max: [f32::MIN; 3],
    };
    for i in 0..model.vertices.len() {
        for (k, v) in model.position(i).to_array().into_iter().enumerate() {
            b.min[k] = b.min[k].min(v);
            b.max[k] = b.max[k].max(v);
        }
    }
    b
}

/// Validate a scenery model's file under its class and re-encode it. The report's `frame`
/// says `scenery`; `facts.top` is its height.
pub fn ingest_scenery(upload: &[u8], class: Class) -> (Report, Option<Ingested>) {
    let mut report = Report {
        frame: "scenery".to_string(),
        ..Default::default()
    };
    if upload.len() > MAX_UPLOAD_BYTES {
        report.violations.push(format!(
            "the file is {} bytes; the limit is {MAX_UPLOAD_BYTES}",
            upload.len()
        ));
        return (report, None);
    }
    let src = match source::read_prop(upload, source::Fit::default()) {
        Ok(s) => s,
        Err(violations) => {
            report.violations = violations;
            return (report, None);
        }
    };
    report.notes = src.notes.clone();
    let facts = &mut report.facts;
    facts.triangles = src.mesh.triangles() as u32;
    facts.vertices = src.mesh.positions.len() as u32;
    facts.bones = 1;
    facts.source_texture = [src.texture.width(), src.texture.height()];
    facts.cutout = src.cutout.is_some();
    facts.two_sided = src.two_sided;
    let dropped = src.source_triangles - src.mesh.triangles();
    if dropped > 0 {
        report
            .notes
            .push(format!("{dropped} degenerate triangles were dropped"));
    }
    check_source(&src, class, &mut report);
    if !report.violations.is_empty() {
        return (report, None);
    }
    let atlas = texture::build_capped(
        &src.texture,
        src.base_color,
        src.cutout,
        class.max_texture(),
    );
    let n = src.mesh.positions.len();
    let (scale, vertices) = format::quantize_vertices(
        &src.mesh.positions,
        &src.mesh.normals,
        &src.mesh.uvs,
        &vec![[0u8; 4]; n],
        &vec![[1.0, 0.0, 0.0, 0.0]; n],
    );
    let model = Model {
        flags: FLAG_SCENERY
            | if src.cutout.is_some() { FLAG_CUTOUT } else { 0 }
            | if src.two_sided { FLAG_TWO_SIDED } else { 0 },
        frame: format::PROP_FRAME,
        scale,
        average: atlas.average,
        bone_mask: 1,
        pivots: [[0.0; 3]; rig::BONES],
        vertices,
        indices: src.mesh.indices.iter().map(|i| *i as u16).collect(),
        tex_w: atlas.w,
        tex_h: atlas.h,
        texture: atlas.bc1,
        texture_format: TextureFormat::Bc1Srgb,
        base: None,
    };
    report.facts.texture = [atlas.w as u32, atlas.h as u32];
    let Some((gmm, model)) = store(&model, &mut report) else {
        return (report, None);
    };
    let id = format::model_id(&gmm);
    let etc = variant_of(&model, &id, atlas.etc2, &mut report.notes);
    report.ok = true;
    report.id = format::id_hex(&id);
    (
        report,
        Some(Ingested {
            id,
            gmm,
            etc,
            preview: Vec::new(),
            model,
        }),
    )
}

/// The `.gmm` and the model as the strict reader gives it back: what is written is what is
/// read, and it is scenery. `None` with the reason in the report.
fn store(model: &Model, report: &mut Report) -> Option<(Vec<u8>, Model)> {
    let gmm = match model.encode() {
        Ok(bytes) => bytes,
        Err(e) => {
            report
                .violations
                .push(format!("the model cannot be stored: {e}"));
            return None;
        }
    };
    report.facts.bytes = gmm.len() as u32;
    match Model::decode(&gmm) {
        Ok(m) if m.is_scenery() && m.encode().ok().as_deref() == Some(&gmm[..]) => Some((gmm, m)),
        Ok(_) => {
            report
                .violations
                .push("the model is not in its canonical encoding".into());
            None
        }
        Err(e) => {
            report
                .violations
                .push(format!("the model cannot be stored: {e}"));
            None
        }
    }
}

/// The budgets of the class and what the format holds: triangles, coordinates inside the
/// atlas, the vertex count, an atlas at its final size, the cube.
fn check_source(src: &source::Source, class: Class, report: &mut Report) {
    let v = &mut report.violations;
    let triangles = src.mesh.triangles();
    if triangles == 0 {
        v.push("the file has no triangles".into());
        return;
    }
    if triangles > class.max_triangles() {
        v.push(format!(
            "{triangles} triangles; the budget is {}{}",
            class.max_triangles(),
            if class.hero {
                " (a hero model's)"
            } else {
                " (mark the row `hero` for 3,000, or decimate)"
            }
        ));
    }
    if src.mesh.positions.len() > limits::MAX_VERTICES {
        v.push(format!(
            "{} vertices; the format holds {}",
            src.mesh.positions.len(),
            limits::MAX_VERTICES
        ));
    }
    let stray = src
        .mesh
        .uvs
        .iter()
        .filter(|uv| {
            uv.iter()
                .any(|c| !c.is_finite() || *c < -UV_SLACK || *c > 1.0 + UV_SLACK)
        })
        .count();
    if stray > 0 {
        v.push(format!(
            "{stray} vertices have texture coordinates outside [0, 1]; the atlas does not tile"
        ));
    }
    let (w, h) = (src.texture.width(), src.texture.height());
    if w != h || !w.is_power_of_two() || w > class.max_texture() as u32 {
        v.push(format!(
            "the atlas is {w} x {h}; it is a square power of two of at most {} (the pipeline bakes it at its final size)",
            class.max_texture()
        ));
    }
    let reach = src
        .mesh
        .positions
        .iter()
        .fold(0f32, |m, p| m.max(p.x.abs()).max(p.y.abs()).max(p.z.abs()));
    if reach > limits::MAX_EXTENT {
        v.push(format!(
            "the model reaches {reach:.1} units from its origin; the limit is {}",
            limits::MAX_EXTENT
        ));
    }
    report.facts.top = src.mesh.positions.iter().fold(f32::MIN, |m, p| m.max(p.z));
}
