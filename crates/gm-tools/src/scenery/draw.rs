//! Pictures of scenery (`art look`, `art sheet`): the ingested models drawn by the game's
//! own orthographic rasteriser, the striker's mannequin standing beside each for its
//! height, and a row's boxes as outlines over the model they were fitted to.

use glam::Vec3;
use gm_model::raster::{self, ModelSoup, Soup, Window};
use gm_model::{Model, mannequin, rig, smallfont};

use super::{Built, Mount, Row, Solid, Table};

const BACKDROP: [u8; 3] = [104, 108, 116];
const PANEL: [u8; 3] = [28, 30, 36];
const BODY: [f32; 3] = [168.0, 172.0, 182.0];
const TEXT: [u8; 3] = [232, 232, 232];
const DIM: [u8; 3] = [150, 154, 162];
/// Tiles are drawn this many times finer and averaged down: the rasteriser takes one
/// texel a pixel, and a picture to judge blur by must not add its own shimmer.
const FINER: usize = 2;

/// Where the camera stands and where the light comes from.
#[derive(Clone, Copy)]
struct View {
    right: Vec3,
    up: Vec3,
    toward: Vec3,
    light: Vec3,
}

/// A view from `yaw` degrees round from the model's front (+X) towards its left (+Y),
/// `pitch` degrees above the ground.
fn view(yaw: f32, pitch: f32) -> View {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let toward = Vec3::new(p.cos() * y.cos(), p.cos() * y.sin(), p.sin());
    let right = Vec3::new(-y.sin(), y.cos(), 0.0);
    let up = toward.cross(right);
    View {
        right,
        up,
        toward,
        light: (toward * 0.55 + Vec3::Z * 0.75 - right * 0.35).normalize(),
    }
}

/// Straight down, the model's front towards the bottom of the picture.
fn from_above() -> View {
    View {
        right: Vec3::Y,
        up: Vec3::NEG_X,
        toward: Vec3::Z,
        light: Vec3::new(0.3, -0.2, 0.9).normalize(),
    }
}

/// Something to draw: triangles, and a texture or one colour.
struct Thing<'a> {
    soup: ModelSoup,
    texture: Option<&'a Model>,
}

impl Thing<'_> {
    fn corners(&self) -> [Vec3; 2] {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for p in &self.soup.positions {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        [lo, hi]
    }
}

fn model_thing(model: &Model) -> Thing<'_> {
    Thing {
        soup: ModelSoup::new(model),
        texture: Some(model),
    }
}

/// The striker's mannequin standing idle at `at`, facing as the model does.
fn body(at: Vec3) -> Thing<'static> {
    let mesh = mannequin::build(
        gm_core::vocab::ArchetypeFrame::Striker,
        &mannequin::Shape::MANNEQUIN,
    );
    let pose = gm_model::anim::pose(&gm_model::anim::AnimInput {
        state: gm_core::sim::anim::IDLE,
        t: 0.0,
        cycle: 0.0,
        speed: gm_model::anim::FULL_SPEED,
        pitch: 0.0,
        hips_z: mesh.pivots[rig::bone::HIPS].z,
        weight: 0.0,
        crouched: false,
    });
    let skin = gm_model::skin_matrices(&mesh.pivots, mesh.bone_mask, &pose);
    let n = mesh.positions.len();
    let positions = (0..n)
        .map(|i| {
            let mut p = Vec3::ZERO;
            for k in 0..4 {
                p += skin[mesh.joints[i][k] as usize].transform_point3(mesh.positions[i])
                    * mesh.weights[i][k];
            }
            p + at
        })
        .collect();
    let normals = (0..n)
        .map(|i| skin[mesh.joints[i][0] as usize].transform_vector3(mesh.normals[i]))
        .collect();
    Thing {
        soup: ModelSoup {
            positions,
            normals,
            uvs: mesh.uvs,
            indices: mesh.indices,
            two_sided: false,
        },
        texture: None,
    }
}

/// A line in the world to draw over a tile.
type Line = (Vec3, Vec3, [u8; 3]);

/// The twelve edges of each of a row's boxes, coloured by what the box is.
fn box_lines(row: &Row) -> Vec<Line> {
    let mut lines = Vec::new();
    for b in &row.boxes {
        let colour = match b.solid {
            Solid::Shadowed => [255, 80, 60],
            Solid::Plain => [255, 150, 60],
            Solid::Clip => [255, 230, 60],
            Solid::ShadowOnly => [80, 170, 255],
        };
        let (lo, hi) = (b.mins.map(|v| v as f32), b.maxs.map(|v| v as f32));
        let corner = |i: usize| {
            Vec3::new(
                if i & 1 == 0 { lo[0] } else { hi[0] },
                if i & 2 == 0 { lo[1] } else { hi[1] },
                if i & 4 == 0 { lo[2] } else { hi[2] },
            )
        };
        for i in 0..8usize {
            for bit in [1usize, 2, 4] {
                if i & bit == 0 {
                    lines.push((corner(i), corner(i | bit), colour));
                }
            }
        }
    }
    lines
}

/// The window that holds every thing and line from `v`, with a margin, in the shape of a
/// `w` by `h` tile.
fn fit(things: &[Thing<'_>], lines: &[Line], v: &View, w: usize, h: usize) -> Window {
    let mut points = Vec::new();
    for t in things {
        let [lo, hi] = t.corners();
        for i in 0..8 {
            points.push(Vec3::new(
                if i & 1 == 0 { lo.x } else { hi.x },
                if i & 2 == 0 { lo.y } else { hi.y },
                if i & 4 == 0 { lo.z } else { hi.z },
            ));
        }
    }
    for (a, b, _) in lines {
        points.push(*a);
        points.push(*b);
    }
    let span = |axis: Vec3| {
        points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p.dot(axis)), hi.max(p.dot(axis)))
        })
    };
    let ((x0, x1), (z0, z1)) = (span(v.right), span(v.up));
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    // Units a pixel: the tighter of the two sides, and a twelfth of margin.
    let scale = ((x1 - x0) / w as f32).max((z1 - z0) / h as f32).max(1e-3) * 1.09;
    Window {
        x0: cx - scale * w as f32 / 2.0,
        x1: cx + scale * w as f32 / 2.0,
        z0: cz - scale * h as f32 / 2.0,
        z1: cz + scale * h as f32 / 2.0,
        width: w * FINER,
        height: h * FINER,
    }
}

/// One tile, `w` by `h`, RGB: the things from `v`, nearest first, then the lines over them.
fn tile(things: &[Thing<'_>], lines: &[Line], v: &View, w: usize, h: usize) -> Vec<u8> {
    let window = fit(things, lines, v, w, h);
    let (fw, fh) = (window.width, window.height);
    let mut depth = vec![f32::MIN; fw * fh];
    let mut fine = vec![[0f32; 3]; fw * fh];
    for px in fine.iter_mut() {
        *px = BACKDROP.map(f32::from);
    }
    for t in things {
        let cut = t.texture.is_some_and(Model::cutout);
        let opaque = |u: f32, s: f32| match t.texture {
            Some(m) if cut => raster::sample(m, u, s)[3] >= 128,
            _ => true,
        };
        let r = raster::draw_axes(
            &Soup {
                positions: &t.soup.positions,
                normals: &t.soup.normals,
                uvs: &t.soup.uvs,
                indices: &t.soup.indices,
                two_sided: t.soup.two_sided,
            },
            v.right,
            v.up,
            v.toward,
            v.light,
            window,
            &opaque,
        );
        for at in 0..fw * fh {
            if r.depth[at] > depth[at] {
                depth[at] = r.depth[at];
                let [u, s, shade] = r.frag[at];
                let base = match t.texture {
                    Some(m) => {
                        let c = raster::sample(m, u, s);
                        [c[0] as f32, c[1] as f32, c[2] as f32]
                    }
                    None => BODY,
                };
                // The game lights scenery with a half-lambert: nothing goes to black.
                fine[at] = base.map(|c| c * (0.35 + 0.65 * shade));
            }
        }
    }
    let mut out = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0f32; 3];
            for dy in 0..FINER {
                for dx in 0..FINER {
                    let px = fine[(y * FINER + dy) * fw + x * FINER + dx];
                    for k in 0..3 {
                        sum[k] += px[k];
                    }
                }
            }
            let o = (y * w + x) * 3;
            for k in 0..3 {
                out[o + k] = (sum[k] / (FINER * FINER) as f32).clamp(0.0, 255.0) as u8;
            }
        }
    }
    let project = |p: Vec3| {
        (
            (p.dot(v.right) - window.x0) / (window.x1 - window.x0) * w as f32,
            (window.z1 - p.dot(v.up)) / (window.z1 - window.z0) * h as f32,
        )
    };
    for (a, b, colour) in lines {
        segment(&mut out, w, h, project(*a), project(*b), *colour);
    }
    out
}

fn segment(buf: &mut [u8], w: usize, h: usize, a: (f32, f32), b: (f32, f32), colour: [u8; 3]) {
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        if x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h {
            let o = (y as usize * w + x as usize) * 3;
            buf[o..o + 3].copy_from_slice(&colour);
        }
    }
}

/// A picture being put together: RGB.
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Canvas {
        let mut px = vec![0u8; w * h * 3];
        for p in px.chunks_exact_mut(3) {
            p.copy_from_slice(&PANEL);
        }
        Canvas { w, h, px }
    }

    fn paste(&mut self, x0: usize, y0: usize, w: usize, h: usize, rgb: &[u8]) {
        for y in 0..h {
            let o = ((y0 + y) * self.w + x0) * 3;
            self.px[o..o + w * 3].copy_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
        }
    }

    /// A line of the small font at twice its size.
    fn text(&mut self, x0: usize, y0: usize, text: &str, colour: [u8; 3]) {
        const DOT: usize = 2;
        for (n, c) in text.chars().enumerate() {
            let rows = smallfont::GLYPHS
                .iter()
                .find(|g| g.0 == c)
                .map(|g| g.1)
                .unwrap_or([0; smallfont::GLYPH_ROWS]);
            for (gy, row) in rows.iter().enumerate() {
                for gx in 0..5 {
                    if row & (0b10000 >> gx) == 0 {
                        continue;
                    }
                    for d in 0..DOT * DOT {
                        let x = x0 + (n * 6 + gx) * DOT + d % DOT;
                        let y = y0 + gy * DOT + d / DOT;
                        if x < self.w && y < self.h {
                            let o = (y * self.w + x) * 3;
                            self.px[o..o + 3].copy_from_slice(&colour);
                        }
                    }
                }
            }
        }
    }

    fn rgba(self) -> (u32, u32, Vec<u8>) {
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        for p in self.px.chunks_exact(3) {
            out.extend_from_slice(&[p[0], p[1], p[2], 255]);
        }
        (self.w as u32, self.h as u32, out)
    }
}

/// Where the body stands beside a model: at its left, a step clear of it, and a step out
/// from the wall when the thing hangs on one. Its feet are at the height of the model's
/// origin: a thing on a wall is drawn as if hung with its foot on the floor.
fn beside(row: &Row) -> Vec3 {
    let x = if row.mount == Mount::Wall { 12.0 } else { 0.0 };
    Vec3::new(x, row.maxs[1] as f32 + 22.0, 0.0)
}

fn labels(row: &Row) -> [String; 2] {
    let size = [0, 1, 2].map(|k| row.maxs[k] - row.mins[k]);
    [
        format!(
            "{}{}{}",
            row.key,
            if row.hero { " (hero)" } else { "" },
            if row.cutout { " (cutout)" } else { "" }
        ),
        format!(
            "{} tris  {}  {} B  {}x{}x{} u",
            row.triangles, row.texture, row.bytes, size[0], size[1], size[2]
        ),
    ]
}

/// Every model in a grid: beside the body from its front left (with its boxes), and alone
/// and close from the same side.
pub fn sheet(table: &Table, built: &[Built], cols: usize) -> (u32, u32, Vec<u8>) {
    const SIDE: usize = 300;
    const LABEL: usize = 40;
    let rows = built.len().div_ceil(cols);
    let (cw, ch) = (SIDE * 2 + 8, SIDE + LABEL + 8);
    let mut canvas = Canvas::new(cols * cw + 8, rows * ch + 8);
    let v = view(35.0, 22.0);
    for (n, (row, b)) in table.model.iter().zip(built).enumerate() {
        let (x0, y0) = (8 + (n % cols) * cw, 8 + (n / cols) * ch);
        let with_body = [model_thing(&b.model), body(beside(row))];
        canvas.paste(
            x0,
            y0,
            SIDE,
            SIDE,
            &tile(&with_body, &box_lines(row), &v, SIDE, SIDE),
        );
        let alone = [model_thing(&b.model)];
        canvas.paste(
            x0 + SIDE,
            y0,
            SIDE,
            SIDE,
            &tile(&alone, &[], &v, SIDE, SIDE),
        );
        let [first, second] = labels(row);
        canvas.text(x0 + 2, y0 + SIDE + 4, &first, TEXT);
        canvas.text(x0 + 2, y0 + SIDE + 22, &second, DIM);
    }
    canvas.rgba()
}

/// One model, large: from its front left with the body, from its back right, alone and
/// close; then from above, from the front and from its left with its boxes drawn.
pub fn look(row: &Row, model: &Model) -> (u32, u32, Vec<u8>) {
    const SIDE: usize = 512;
    let mut canvas = Canvas::new(SIDE * 3 + 32, SIDE * 2 + 64);
    let lines = box_lines(row);
    let with_body = [model_thing(model), body(beside(row))];
    let alone = [model_thing(model)];
    let panels: [(&[Thing<'_>], &[Line], View); 6] = [
        (&with_body, &[], view(35.0, 22.0)),
        (&with_body, &[], view(215.0, 22.0)),
        (&alone, &[], view(35.0, 22.0)),
        (&alone, &lines, from_above()),
        (&alone, &lines, view(0.0, 0.0)),
        (&alone, &lines, view(90.0, 0.0)),
    ];
    for (n, (things, lines, v)) in panels.iter().enumerate() {
        let (x0, y0) = (8 + (n % 3) * (SIDE + 8), 8 + (n / 3) * (SIDE + 8));
        canvas.paste(x0, y0, SIDE, SIDE, &tile(things, lines, v, SIDE, SIDE));
    }
    let [first, second] = labels(row);
    canvas.text(10, SIDE * 2 + 28, &first, TEXT);
    canvas.text(10 + 12 * (first.len() + 2), SIDE * 2 + 28, &second, DIM);
    canvas.text(
        10,
        SIDE * 2 + 46,
        "above (front down), front, left; boxes: red shadowed, orange plain, yellow clip, blue shadow only",
        DIM,
    );
    canvas.rgba()
}
