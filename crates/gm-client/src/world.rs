//! Turns a loaded BSP into GPU-ready data: one vertex/index buffer for the world with per-face
//! index ranges (so PVS culling is an index-buffer rebuild), a lightmap atlas, and what each
//! of the map's textures is drawn from: a tile of the pack, or the map's own palette pixels
//! expanded to RGBA (CONTENT.md 15).

use glam::Vec3;
use gm_bsp::Bsp;

/// Every embedded texture is resampled to this size so a single `texture_2d_array` holds them.
pub const TEXTURE_SIZE: u32 = 64;
/// What a sky face wears in a map that says nothing of its air and carries no pixels.
const PLAIN_SKY: [u8; 3] = [120, 163, 230];
const LUXEL: f32 = 16.0;
/// The high bit of a vertex's `layer`: its face is sky, drawn by the map's air where it
/// has one (LOOK.md 14) and by its texture where it has none.
pub const SKY_FLAG: u32 = 0x8000_0000;

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub lm_uv: [f32; 2],
    pub layer: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FaceRange {
    pub first_index: u32,
    pub index_count: u32,
}

pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct WorldMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// Indexed by BSP face; `index_count == 0` for faces that are not drawn.
    pub face_ranges: Vec<FaceRange>,
    pub lightmap: Atlas,
    /// What each BSP texture is drawn from, in the map's order: a layer of the array each.
    pub surfaces: Vec<Surface>,
    /// The map's air (LOOK.md 14): its sky, its sun and its fog.
    pub air: gm_bsp::Atmosphere,
    /// The rooms that have fog of their own (LOOK.md 14.7).
    pub rooms: Vec<gm_bsp::RoomFog>,
}

/// What a texture of the map is drawn from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Surface {
    /// A tile of the pack, by its own name (never an older one): its files as far as they
    /// are there, its average colour where they are not.
    Tile { name: String, average: [u8; 3] },
    /// The map's own pixels, RGBA, `TEXTURE_SIZE` a side.
    Pixels(Vec<u8>),
    /// One colour: a sky nobody described.
    Flat([u8; 3]),
    /// Neither the pack nor the map has it: the checkerboard.
    Missing,
}

/// What draws a texture: the map's own pixels where it carries them (a map that embeds
/// its textures is drawn as it was made, whatever the pack holds), a tile of the pack by
/// its name or an older one, a plain sky, and failing all of them the checkerboard.
pub fn surface(
    tex: &gm_bsp::MipTex,
    pal: &Palette,
    pack: Option<&gm_model::worldpack::Pack>,
) -> Surface {
    if tex.pixels.is_some() {
        return Surface::Pixels(texture_layer(tex, pal));
    }
    if let Some(entry) = pack.and_then(|p| p.find(&tex.name)) {
        return Surface::Tile {
            name: entry.name.clone(),
            average: entry.average,
        };
    }
    if tex.name.starts_with("sky") {
        return Surface::Flat(PLAIN_SKY);
    }
    Surface::Missing
}

/// The checkerboard a missing texture is drawn as, RGBA, `TEXTURE_SIZE` a side.
pub fn checkerboard() -> Vec<u8> {
    texture_layer(
        &gm_bsp::MipTex {
            name: String::new(),
            width: 0,
            height: 0,
            pixels: None,
        },
        &[[0; 3]; 256],
    )
}

pub type Palette = [[u8; 3]; 256];

/// Load a 768-byte palette; a neutral ramp when the file is missing.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_palette(path: &std::path::Path) -> Palette {
    let bytes = std::fs::read(path).ok();
    if bytes.as_ref().is_none_or(|b| b.len() < 768) {
        log::warn!(
            "palette {} missing or short; using a gray ramp",
            path.display()
        );
    }
    palette_from_bytes(bytes.as_deref())
}

/// A palette from its 768 bytes; a neutral ramp without them.
pub fn palette_from_bytes(bytes: Option<&[u8]>) -> Palette {
    let mut pal = [[0u8; 3]; 256];
    match bytes {
        Some(bytes) if bytes.len() >= 768 => {
            for (i, c) in pal.iter_mut().enumerate() {
                c.copy_from_slice(&bytes[i * 3..i * 3 + 3]);
            }
        }
        _ => {
            for (i, c) in pal.iter_mut().enumerate() {
                *c = [i as u8; 3];
            }
        }
    }
    pal
}

/// Shelf packer: returns `(atlas_w, atlas_h, positions)` for rectangles `(w, h)`.
fn pack(rects: &[(u32, u32)]) -> (u32, u32, Vec<(u32, u32)>) {
    let mut order: Vec<usize> = (0..rects.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(rects[i].1));
    for width in [256u32, 512, 1024, 2048] {
        let mut pos = vec![(0u32, 0u32); rects.len()];
        let (mut x, mut y, mut shelf_h) = (0u32, 0u32, 0u32);
        let mut ok = true;
        for &i in &order {
            let (w, h) = rects[i];
            if w > width {
                ok = false;
                break;
            }
            if x + w > width {
                x = 0;
                y += shelf_h;
                shelf_h = 0;
            }
            pos[i] = (x, y);
            x += w;
            shelf_h = shelf_h.max(h);
        }
        let height = (y + shelf_h).next_power_of_two().max(1);
        if ok && height <= 2048 {
            return (width, height, pos);
        }
    }
    panic!("lightmaps do not fit a 2048x2048 atlas");
}

fn newell_normal(points: &[Vec3]) -> Vec3 {
    let mut n = Vec3::ZERO;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        n += Vec3::new(
            (a.y - b.y) * (a.z + b.z),
            (a.z - b.z) * (a.x + b.x),
            (a.x - b.x) * (a.y + b.y),
        );
    }
    n
}

fn texture_layer(tex: &gm_bsp::MipTex, pal: &Palette) -> Vec<u8> {
    let n = (TEXTURE_SIZE * TEXTURE_SIZE) as usize;
    let mut out = vec![0u8; n * 4];
    match &tex.pixels {
        Some(px) if tex.width > 0 && tex.height > 0 => {
            for y in 0..TEXTURE_SIZE {
                for x in 0..TEXTURE_SIZE {
                    let sx = (x * tex.width / TEXTURE_SIZE) as usize;
                    let sy = (y * tex.height / TEXTURE_SIZE) as usize;
                    let idx = px.get(sy * tex.width as usize + sx).copied().unwrap_or(0) as usize;
                    let c = pal[idx];
                    let o = ((y * TEXTURE_SIZE + x) * 4) as usize;
                    out[o..o + 3].copy_from_slice(&c);
                    out[o + 3] = 255;
                }
            }
        }
        _ => {
            // Missing texture: magenta/black checkerboard, impossible to miss.
            for y in 0..TEXTURE_SIZE {
                for x in 0..TEXTURE_SIZE {
                    let on = ((x / 8) + (y / 8)) % 2 == 0;
                    let o = ((y * TEXTURE_SIZE + x) * 4) as usize;
                    out[o..o + 4].copy_from_slice(if on {
                        &[255, 0, 255, 255]
                    } else {
                        &[0, 0, 0, 255]
                    });
                }
            }
        }
    }
    out
}

pub fn build(bsp: &Bsp, pal: &Palette) -> WorldMesh {
    // Lightmap atlas: one rectangle per lit face, plus two 2x2 blocks: white for faces the
    // compiler left unlit, and half grey for sky, which is drawn at its texture's own
    // brightness (the shader doubles the lightmap).
    let world = bsp.world();
    let face_ids: Vec<usize> = (world.first_face..world.first_face + world.num_faces)
        .map(|f| f as usize)
        .collect();
    let lightmaps: Vec<Option<gm_bsp::FaceLightmap<'_>>> =
        face_ids.iter().map(|&f| bsp.face_lightmap(f)).collect();
    let mut rects = vec![(2u32, 2u32), (2u32, 2u32)];
    rects.extend(lightmaps.iter().flatten().map(|lm| (lm.width, lm.height)));
    let (aw, ah, pos) = pack(&rects);
    let mut rgba = vec![0u8; (aw * ah * 4) as usize];
    for (block, level) in [(0usize, 255u8), (1, 128)] {
        let (bx, by) = pos[block];
        for y in 0..2 {
            for x in 0..2 {
                let o = (((by + y) * aw + bx + x) * 4) as usize;
                rgba[o..o + 4].copy_from_slice(&[level, level, level, 255]);
            }
        }
    }
    // The middle of each block, in atlas coordinates.
    let block_uv = |block: usize| {
        let (bx, by) = pos[block];
        [(bx as f32 + 1.0) / aw as f32, (by as f32 + 1.0) / ah as f32]
    };
    let mut rect_of_face = vec![None; lightmaps.len()];
    let mut next_rect = 2;
    for (i, lm) in lightmaps.iter().enumerate() {
        let Some(lm) = lm else { continue };
        let (ax, ay) = pos[next_rect];
        rect_of_face[i] = Some((ax, ay));
        next_rect += 1;
        for ly in 0..lm.height {
            for lx in 0..lm.width {
                let s = (ly * lm.width + lx) as usize;
                let o = (((ay + ly) * aw + ax + lx) * 4) as usize;
                let c = match lm.rgb {
                    Some(rgb) => [rgb[s * 3], rgb[s * 3 + 1], rgb[s * 3 + 2]],
                    None => [lm.gray[s]; 3],
                };
                rgba[o..o + 3].copy_from_slice(&c);
                rgba[o + 3] = 255;
            }
        }
    }

    let pack = crate::art::pack();
    let surfaces: Vec<Surface> = bsp
        .textures
        .iter()
        .map(|t| surface(t, pal, pack.as_deref()))
        .collect();
    for (tex, s) in bsp.textures.iter().zip(&surfaces) {
        let tool = ["skip", "clip", "trigger"]
            .iter()
            .any(|t| tex.name.starts_with(t));
        if *s == Surface::Missing && !tool {
            log::warn!("texture {}: not in the map and not in the pack", tex.name);
        }
    }

    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut face_ranges = vec![FaceRange::default(); bsp.faces.len()];
    let mut points: Vec<Vec3> = Vec::new();
    for (i, &f) in face_ids.iter().enumerate() {
        let face = &bsp.faces[f];
        let ti = &bsp.texinfo[face.texinfo as usize];
        let tex = &bsp.textures[ti.miptex as usize];
        if tex.name.starts_with("skip")
            || tex.name.starts_with("clip")
            || tex.name.starts_with("trigger")
        {
            continue;
        }
        points.clear();
        points.extend(bsp.face_vertices(f));
        if points.len() < 3 {
            continue;
        }
        if newell_normal(&points).dot(bsp.face_normal(f)) < 0.0 {
            points.reverse();
        }
        let (tw, th) = (tex.width.max(1) as f32, tex.height.max(1) as f32);
        let sky = if tex.name.starts_with("sky") {
            SKY_FLAG
        } else {
            0
        };
        let lm = lightmaps[i];
        let base = vertices.len() as u32;
        for &p in &points {
            let (s, t) = Bsp::texcoord(ti, p);
            let lm_uv = match (lm, rect_of_face[i]) {
                (Some(lm), Some((ax, ay))) => [
                    (ax as f32 + (s - lm.mins[0] as f32) / LUXEL + 0.5) / aw as f32,
                    (ay as f32 + (t - lm.mins[1] as f32) / LUXEL + 0.5) / ah as f32,
                ],
                _ if tex.name.starts_with("sky") => block_uv(1),
                _ => block_uv(0),
            };
            vertices.push(Vertex {
                pos: p.to_array(),
                uv: [s / tw, t / th],
                lm_uv,
                layer: ti.miptex | sky,
            });
        }
        let first_index = indices.len() as u32;
        for k in 1..points.len() as u32 - 1 {
            indices.extend_from_slice(&[base, base + k, base + k + 1]);
        }
        face_ranges[f] = FaceRange {
            first_index,
            index_count: indices.len() as u32 - first_index,
        };
    }
    log::info!(
        "world mesh: {} vertices, {} triangles, lightmap atlas {aw}x{ah}, {} textures",
        vertices.len(),
        indices.len() / 3,
        surfaces.len()
    );
    WorldMesh {
        vertices,
        indices,
        face_ranges,
        lightmap: Atlas {
            width: aw,
            height: ah,
            rgba,
        },
        surfaces,
        air: bsp.atmosphere(),
        rooms: bsp.room_fogs(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::worldpack::{Entry, FileRef, Pack};

    fn tex(name: &str, pixels: bool) -> gm_bsp::MipTex {
        gm_bsp::MipTex {
            name: name.to_string(),
            width: 128,
            height: 128,
            pixels: pixels.then(|| vec![7u8; 128 * 128]),
        }
    }

    #[test]
    fn a_texture_is_drawn_from_the_map_then_the_pack_then_not_at_all() {
        let pack = Pack {
            tiles: vec![Entry {
                name: "brick_red".to_string(),
                span: 192,
                average: [150, 90, 60],
                files: [FileRef::default(); 4],
            }],
            aliases: vec![("wall_brick".to_string(), "brick_red".to_string())],
        };
        let mut pal = [[0u8; 3]; 256];
        pal[7] = [10, 20, 30];
        let tile = Surface::Tile {
            name: "brick_red".to_string(),
            average: [150, 90, 60],
        };
        // By its own name and by the older one.
        assert_eq!(surface(&tex("brick_red", false), &pal, Some(&pack)), tile);
        assert_eq!(surface(&tex("wall_brick", false), &pal, Some(&pack)), tile);
        // A map that carries the pixels is drawn from them, whatever the pack holds.
        match surface(&tex("brick_red", true), &pal, Some(&pack)) {
            Surface::Pixels(rgba) => {
                assert_eq!(rgba.len(), (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize);
                assert_eq!(&rgba[..4], &[10, 20, 30, 255]);
            }
            other => panic!("{other:?}"),
        }
        // A name the pack lacks, and a client without a pack: the checkerboard, but for sky.
        assert_eq!(
            surface(&tex("no_such_tile", false), &pal, Some(&pack)),
            Surface::Missing
        );
        assert_eq!(
            surface(&tex("brick_red", false), &pal, None),
            Surface::Missing
        );
        assert_eq!(
            surface(&tex("sky_day", false), &pal, None),
            Surface::Flat(PLAIN_SKY)
        );
        let board = checkerboard();
        assert_eq!(&board[..4], &[255, 0, 255, 255]);
        assert_eq!(board.len(), (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize);
    }
}
