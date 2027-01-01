//! Scenery drawn (LOOK.md 16): the `gm_prop`s of a map, each a model of the world's pack
//! (`<assets>/built/content/world/scenery/<key>.gmm`, CONTENT.md 14). One draw a model, an
//! instance a prop: 80 bytes a prop in a vertex buffer, no uniform block and no draw call
//! of its own. What is drawn each frame is what the eye's leaf can see, what stands in
//! the view, what the adapter is asked to carry (a processor that plays the GPU draws
//! small things only from near) and what the character's journey shows (`when`).
//!
//! A prop is never waited for: one whose model has not arrived, or which the pack lacks,
//! is not drawn, and the lack is logged once.
//!
//! The fixtures' models (a chest, its lid, a door's leaf, a key: CONTENT.md 14.8) are drawn
//! here too, each frame where whoever moves them says ([`Scenery::thing`]).

use std::collections::HashMap;

use glam::{Affine3A, Mat4, Vec3, Vec4};
use gm_bsp::scenery::props_in;
use gm_bsp::{Bsp, Entity, PropPost, When};
use gm_core::trace::{Contents, Hull};
use gm_model::Model;
use gm_model::format::{TextureFormat, Vertex};

use crate::characters::Characters;
use crate::render::{DEPTH_FORMAT, GLOBALS_WGSL, Gpu, eye_of};

/// The pack's scenery under the content bundle's directory.
pub const DIR: &str = "world/scenery";
/// And its fixtures' models: a key that begins so is a file there.
const FIXTURES: &str = "fixtures/";

/// The file of a model under the bundle's directory, without its ending.
fn path_of(key: &str) -> String {
    if key.starts_with(FIXTURES) {
        format!("world/{key}")
    } else {
        format!("{DIR}/{key}")
    }
}

/// The lightmap is stored at half brightness (`Renderer::lightmap_scale`).
const LIGHT_SCALE: f32 = 2.0;
/// A prop is no brighter than a body may be (avatars.rs `MAX_LIGHT`). It has no floor: a
/// crate in the dark is dark.
const MAX_LIGHT: f32 = 1.6;
/// Where the light around a prop is read: rings of points about its foot, each cast down
/// to the ground. Not under the prop itself: there lies its own baked shadow.
const LIGHT_RINGS: [(f32, usize); 2] = [(24.0, 6), (56.0, 8)];
/// A tall thing (a tree: a ball of more than `TALL` holds it) stands in more light than
/// its foot does: its crown is over the shade of the house it stands by. Its rings.
const LIGHT_RINGS_WIDE: [(f32, usize); 3] = [(56.0, 8), (112.0, 10), (176.0, 12)];
const TALL: f32 = 96.0;
/// Heights over a prop's foot whose leaves it is seen through, with a ring at the first:
/// a pine shows over a roof though its foot is behind the house.
const SEEN_AT: [f32; 5] = [8.0, 48.0, 96.0, 160.0, 240.0];

/// One prop on the GPU: three rows of its matrix and its light.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Instance {
    rows: [[f32; 4]; 3],
    light: [f32; 4],
    /// The colour a stall's banners are dyed (rgb; w = 1 when it has one).
    dye: [f32; 4],
}

const INSTANCE_BYTES: u64 = std::mem::size_of::<Instance>() as u64;

/// How far things are drawn from, by what draws them (LOOK.md 16.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// No prop is drawn from further than this.
    pub far: f32,
    /// Nor from further than this many times its own radius, though always from `near`.
    pub per_radius: f32,
    pub near: f32,
    /// A `detail` prop's limit (0: never drawn).
    pub detail: f32,
}

impl Reach {
    /// A GPU: everything the map's far plane holds; dressing from across a square.
    pub const GPU: Reach = Reach {
        far: 8192.0,
        per_radius: f32::INFINITY,
        near: 8192.0,
        detail: 3072.0,
    };
    /// A GPU that samples ETC2 and not BC (nearly every phone): no dressing at all.
    pub const PHONE: Reach = Reach {
        far: 4096.0,
        per_radius: f32::INFINITY,
        near: 4096.0,
        detail: 0.0,
    };
    /// A processor playing the GPU (the gates' lavapipe, a browser's software GL): every
    /// triangle is paid for in full, so a thing is drawn from as far as its size is worth:
    /// a barrel from 24 m, a tree from across a square.
    pub const CPU: Reach = Reach {
        far: 3072.0,
        per_radius: 10.0,
        near: 768.0,
        detail: 384.0,
    };

    pub fn of(gpu: &Gpu) -> Reach {
        if gpu.info.device_type == wgpu::DeviceType::Cpu {
            Reach::CPU
        } else if gpu.wanted == TextureFormat::Etc2Srgb {
            Reach::PHONE
        } else {
            Reach::GPU
        }
    }

    fn of_prop(&self, radius: f32, detail: bool) -> f32 {
        let by_size = (radius * self.per_radius).max(self.near).min(self.far);
        if detail {
            by_size.min(self.detail)
        } else {
            by_size
        }
    }
}

/// What the drawing needs of a model without the GPU: its size along each axis as stored,
/// and the ball that holds it, in its own space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub scale: [f32; 3],
    pub centre: Vec3,
    pub radius: f32,
    pub triangles: u32,
}

impl Shape {
    pub fn of(model: &Model) -> Shape {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for i in 0..model.vertices.len() {
            let p = model.position(i);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Shape {
            scale: model.scale,
            centre: (lo + hi) / 2.0,
            radius: (hi - lo).length() / 2.0,
            triangles: model.triangles() as u32,
        }
    }
}

/// A prop of the map being drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// Index of its model among the map's keys.
    pub model: usize,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub detail: bool,
    pub when: Option<When>,
    /// The map's light around it, linear, as the shader multiplies it in; and further
    /// about it, which is a tall thing's (`TALL`).
    pub light: [f32; 3],
    pub light_wide: [f32; 3],
    /// A colour for the model's dyed cloth (a stall's banners), linear; the map's own
    /// props have none.
    pub dye: Option<[f32; 3]>,
}

/// A thing of the pack that a map does not place and the game does: a keeper's stall
/// (ECONOMY.md 7), told every frame by whoever knows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Extra {
    pub model: &'static str,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub dye: Option<[f32; 3]>,
}

/// A fixture's model where it is this frame (`Scenery::thing`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Thing {
    /// Index among the things' keys.
    model: usize,
    at: Affine3A,
    light: [f32; 3],
}

impl Thing {
    fn instance(&self, shape: &Shape) -> Instance {
        let m = Mat4::from(self.at) * Mat4::from_scale(Vec3::from(shape.scale));
        let [r, g, b] = self.light;
        Instance {
            rows: [m.row(0).into(), m.row(1).into(), m.row(2).into()],
            light: [r, g, b, 1.0],
            dye: [0.0; 4],
        }
    }

    /// Whether any of it is in the view of `viewer`, and near enough to be drawn.
    fn seen_by(&self, shape: &Shape, viewer: &Viewer) -> bool {
        let centre = self.at.transform_point3(shape.centre);
        let m = self.at.matrix3;
        let scale = [m.x_axis, m.y_axis, m.z_axis].map(|a| a.length());
        let radius = shape.radius * scale.into_iter().fold(0.0, f32::max);
        // How a door or a chest stands is read from across a room, whatever draws it.
        centre.distance(viewer.eye) - radius <= viewer.reach.far
            && (viewer.planes.iter()).all(|pl| pl.truncate().dot(centre) + pl.w >= -radius)
    }
}

/// The models a map with a market draws without placing them: a stall is opened by its
/// keeper, on any tile of the map's `gm_stall_grid`s.
pub const STALLS: [&str; 2] = ["stall", "stall_cart"];

impl Placed {
    fn instance(&self, shape: &Shape) -> Instance {
        let (s, c) = self.yaw.to_radians().sin_cos();
        let k = shape.scale.map(|v| v * self.scale);
        let tall = shape.radius * self.scale > TALL;
        let light = if tall { self.light_wide } else { self.light };
        Instance {
            rows: [
                [c * k[0], -s * k[1], 0.0, self.at.x],
                [s * k[0], c * k[1], 0.0, self.at.y],
                [0.0, 0.0, k[2], self.at.z],
            ],
            light: [light[0], light[1], light[2], 1.0],
            dye: self.dye.map_or([0.0; 4], |d| [d[0], d[1], d[2], 1.0]),
        }
    }

    /// The ball that holds it in the world.
    fn ball(&self, shape: &Shape) -> (Vec3, f32) {
        let (s, c) = self.yaw.to_radians().sin_cos();
        let m = shape.centre * self.scale;
        let centre = self.at + Vec3::new(c * m.x - s * m.y, s * m.x + c * m.y, m.z);
        (centre, shape.radius * self.scale)
    }
}

fn place(keys: &mut Vec<String>, placed: &mut Vec<Placed>, posts: Vec<PropPost>, bsp: &Bsp) {
    let mut all = keys.clone();
    all.extend(posts.iter().map(|p| p.model.clone()));
    all.sort();
    all.dedup();
    let of = |key: &String| all.binary_search(key).unwrap_or(0);
    for p in placed.iter_mut() {
        p.model = of(&keys[p.model]);
    }
    placed.extend(posts.into_iter().map(|p| Placed {
        model: of(&p.model),
        at: p.origin,
        yaw: p.yaw,
        scale: p.scale,
        detail: p.detail,
        light: light_around(bsp, p.origin, &LIGHT_RINGS),
        light_wide: light_around(bsp, p.origin, &LIGHT_RINGS_WIDE),
        when: p.when,
        dye: None,
    }));
    // By model, so that a model's instances are one run of the buffer; a stable sort,
    // so that the same map gives the same order.
    placed.sort_by_key(|p| p.model);
    *keys = all;
}

fn light_from(placed: &mut [Placed], piece: &gm_land::Piece) {
    let offset = Vec3::from(piece.offset.map(|v| v as f32));
    for p in placed {
        let own = p.at - offset;
        if (0..3).all(|a| own[a] >= piece.mins[a] as f32 && own[a] <= piece.maxs[a] as f32) {
            p.light = light_around(&piece.bsp, own, &LIGHT_RINGS);
            p.light_wide = light_around(&piece.bsp, own, &LIGHT_RINGS_WIDE);
        }
    }
}

/// The frame's extras as props, by model (`keys`: the map's models): each in the light of
/// the nearest place whose light was read (`spots`: a market's tiles), full light where
/// there is none. One whose model the map does not have is left out.
pub fn stood(extras: &[Extra], keys: &[String], spots: &[(Vec3, [f32; 3])]) -> Vec<Placed> {
    let mut stood: Vec<Placed> = extras
        .iter()
        .filter_map(|e| {
            let model = keys.iter().position(|k| k == e.model)?;
            let far = |s: &(Vec3, [f32; 3])| s.0.distance_squared(e.at);
            let near = spots.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
            let light = near.map_or([1.0; 3], |s| s.1);
            Some(Placed {
                model,
                at: e.at,
                yaw: e.yaw,
                scale: e.scale,
                detail: false,
                when: None,
                light,
                light_wide: light,
                dye: e.dye,
            })
        })
        .collect();
    stood.sort_by_key(|p| p.model);
    stood
}

/// One draw of a frame: a model and its instances in the buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub model: usize,
    pub first: u32,
    pub count: u32,
}

/// The six planes of a view, each `(normal, distance)` with the inside positive.
pub fn frustum(view_proj: Mat4) -> [Vec4; 6] {
    let (r0, r1, r2, r3) = (
        view_proj.row(0),
        view_proj.row(1),
        view_proj.row(2),
        view_proj.row(3),
    );
    [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2].map(|p| {
        let len = p.truncate().length();
        if len > 1e-9 { p / len } else { p }
    })
}

/// Who looks: where from, through which planes, and how far the adapter is asked to draw.
pub struct Viewer {
    pub eye: Vec3,
    pub planes: [Vec4; 6],
    pub reach: Reach,
}

/// What of `placed` (sorted by model) is drawn for `viewer`: each prop whose model is
/// ready (`shapes`), whom `seen` lets through (its index: the eye's leaf), whose `when`
/// holds (`holds`: by the ways open and the journey passed), who is within its reach and
/// whose ball touches the view. The instances in order, and a range a model.
pub fn cull(
    placed: &[Placed],
    shapes: &[Option<Shape>],
    seen: impl Fn(usize) -> bool,
    holds: impl Fn(&When) -> bool,
    viewer: &Viewer,
    out: &mut Vec<Instance>,
) -> Vec<Range> {
    out.clear();
    let mut ranges: Vec<Range> = Vec::new();
    for (i, p) in placed.iter().enumerate() {
        let Some(shape) = shapes.get(p.model).and_then(Option::as_ref) else {
            continue;
        };
        if !seen(i) || !p.when.as_ref().is_none_or(&holds) {
            continue;
        }
        let (centre, radius) = p.ball(shape);
        // A prop with a `when` says how the world stands (a gate barred or raised): it is
        // drawn from as far as anything is, whatever its size.
        let reach = match p.when {
            Some(_) => viewer.reach.far,
            None => viewer.reach.of_prop(radius, p.detail),
        };
        if centre.distance(viewer.eye) - radius > reach {
            continue;
        }
        if viewer
            .planes
            .iter()
            .any(|pl| pl.truncate().dot(centre) + pl.w < -radius)
        {
            continue;
        }
        match ranges.last_mut() {
            Some(r) if r.model == p.model => r.count += 1,
            _ => ranges.push(Range {
                model: p.model,
                first: out.len() as u32,
                count: 1,
            }),
        }
        out.push(p.instance(shape));
    }
    ranges
}

/// The map's light around a prop's foot: the mean of what `rings` of points find on the
/// ground about it, without the darkest third: that is the prop's own baked shadow and
/// the foot of the wall it stands against.
pub fn light_around(bsp: &Bsp, at: Vec3, rings: &[(f32, usize)]) -> [f32; 3] {
    let mut found: Vec<[f32; 3]> = Vec::new();
    for (k, (radius, n)) in rings.iter().enumerate() {
        for i in 0..*n {
            let a = std::f32::consts::TAU * (i as f32 + 0.5 * k as f32) / *n as f32;
            let p = at + Vec3::new(a.cos() * radius, a.sin() * radius, 12.0);
            if bsp.hull_point_contents(0, Hull::Point, p) == Contents::Solid {
                continue;
            }
            if let Some(l) = bsp.light_point(p, p - Vec3::Z * 512.0) {
                found.push(l);
            }
        }
    }
    if found.is_empty() {
        // Walled in: what is under it, or a map without light.
        let up = at + Vec3::Z * 12.0;
        found.extend(bsp.light_point(up, up - Vec3::Z * 512.0));
    }
    if found.is_empty() {
        return [1.0; 3];
    }
    found.sort_by(|a, b| (b[0] + b[1] + b[2]).total_cmp(&(a[0] + a[1] + a[2])));
    let kept = &found[..(found.len() * 2).div_ceil(3)];
    let mut sum = [0f32; 3];
    for l in kept {
        for k in 0..3 {
            sum[k] += l[k];
        }
    }
    sum.map(|c| (c / kept.len() as f32 * LIGHT_SCALE).min(MAX_LIGHT))
}

/// The map's light about a thing that stands at `at`, as a prop's is read.
pub fn light_at(bsp: &Bsp, at: Vec3) -> [f32; 3] {
    light_around(bsp, at, &LIGHT_RINGS)
}

/// Which props each leaf of the map sees: a row of bits a leaf, a bit a prop. A prop is
/// seen from a leaf whose PVS holds any of the leaves the prop stands in (`SEEN_AT`).
struct Sight {
    words: usize,
    rows: Vec<u64>,
    /// The world's tree, to find the eye's leaf without the map: `(normal, dist, children)`.
    nodes: Vec<(Vec3, f32, [i32; 2])>,
    head: i32,
}

impl Sight {
    fn none() -> Sight {
        Sight {
            words: 0,
            rows: Vec::new(),
            nodes: Vec::new(),
            head: -1,
        }
    }

    fn of(bsp: &Bsp, placed: &[Placed]) -> Sight {
        let words = placed.len().div_ceil(64);
        // The leaves each prop stands in.
        let stands: Vec<Vec<usize>> = placed
            .iter()
            .map(|p| {
                let mut leaves = Vec::new();
                let mut at = |q: Vec3| {
                    let leaf = bsp.leaf_for_point(q);
                    if leaf != 0 && !leaves.contains(&leaf) {
                        leaves.push(leaf);
                    }
                };
                for (n, h) in SEEN_AT.iter().enumerate() {
                    at(p.at + Vec3::Z * h * p.scale);
                    if n == 0 {
                        for (dx, dy) in [(24.0, 0.0), (-24.0, 0.0), (0.0, 24.0), (0.0, -24.0)] {
                            at(p.at + Vec3::new(dx, dy, *h) * p.scale);
                        }
                    }
                }
                leaves
            })
            .collect();
        let mut rows = vec![0u64; bsp.leaves.len() * words];
        for leaf in 1..bsp.leaves.len() {
            let pvs = bsp.decompress_pvs(leaf);
            for (i, leaves) in stands.iter().enumerate() {
                // A prop wholly in the rock is anybody's to see: the map put it there.
                if leaves.is_empty() || leaves.iter().any(|l| Bsp::leaf_in_pvs(&pvs, *l)) {
                    rows[leaf * words + i / 64] |= 1 << (i % 64);
                }
            }
        }
        Sight {
            words,
            rows,
            nodes: bsp
                .nodes
                .iter()
                .map(|n| {
                    let plane = &bsp.planes[n.plane as usize];
                    (plane.normal, plane.dist, n.children)
                })
                .collect(),
            head: bsp.world().head_nodes[0],
        }
    }

    fn leaf(&self, point: Vec3) -> usize {
        let mut num = self.head;
        loop {
            if num < 0 {
                return (-1 - num) as usize;
            }
            let Some((normal, dist, children)) = self.nodes.get(num as usize) else {
                return 0;
            };
            num = children[if normal.dot(point) - dist >= 0.0 {
                0
            } else {
                1
            }];
        }
    }

    /// Whether prop `i` is seen from `leaf`; from the rock (leaf 0), everything is.
    fn sees(&self, leaf: usize, i: usize) -> bool {
        if leaf == 0 {
            return true;
        }
        self.rows
            .get(leaf * self.words + i / 64)
            .is_none_or(|w| w & (1 << (i % 64)) != 0)
    }
}

struct GpuModel {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    texture: wgpu::BindGroup,
    two_sided: bool,
}

/// A model of the pack as the client has it.
enum Slot {
    /// Asked for and not here yet (a fetch in flight in a browser).
    #[allow(dead_code)]
    Loading,
    Ready(Box<GpuModel>, Shape),
    /// The pack has no such file, or it is no scenery: said once, never asked again.
    Missing,
}

/// What the last frame drew, for the bench line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    /// Models of the pack on the GPU.
    pub models: usize,
    pub instances: usize,
    pub triangles: usize,
    pub draws: usize,
}

/// Where the browser's fetches land: the key, the bytes (`None`: not on the site), and
/// whether that was the ETC2 file.
#[cfg(target_arch = "wasm32")]
type Inbox = std::rc::Rc<std::cell::RefCell<Vec<(String, Option<Vec<u8>>, bool)>>>;

pub struct Scenery {
    pipeline: wgpu::RenderPipeline,
    pipeline_two_sided: wgpu::RenderPipeline,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// The pack's models by key: what was ever asked for stays (a zone change keeps it).
    slots: HashMap<String, Slot>,
    /// The keys of the map being drawn, in order; `Placed::model` indexes this.
    keys: Vec<String>,
    /// The fixtures' models ever asked for, and where they are this frame. (A `Range` of
    /// them counts on from the map's keys.)
    thing_keys: Vec<String>,
    things: Vec<Thing>,
    placed: Vec<Placed>,
    sight: Sight,
    instances: wgpu::Buffer,
    capacity: usize,
    staging: Vec<Instance>,
    staging_more: Vec<Instance>,
    uploaded: Vec<Instance>,
    ranges: Vec<Range>,
    reach: Reach,
    /// Where the pack is: a directory natively, a URL prefix in a browser.
    base: String,
    #[cfg(target_arch = "wasm32")]
    inbox: Inbox,
    /// The light at each place an `Extra` may stand (a market's tiles), read at load.
    spots: Vec<(Vec3, [f32; 3])>,
    /// What the game stands in the map this frame (the open stalls): whoever knows says.
    pub extras: Vec<Extra>,
    /// The zones the character may travel to (the `when` of a prop): none until whoever
    /// knows the journey says, so a gate stands locked.
    pub open: Vec<String>,
    /// The trials and questions the character has passed (`passed:`, `unpassed:`): none
    /// until the zone has said its journey, so a letter stands plain.
    pub passed: Vec<String>,
    pub drawn: Drawn,
}

fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scenery instances"),
        size: capacity as u64 * INSTANCE_BYTES,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The two pipelines of the props, made for the depth of the world that is drawn
/// (`render::Depth::of_world`): with the scenery, and again when that depth turns
/// (`Scenery::set_depth`).
fn pipelines(
    gpu: &Gpu,
    color_format: wgpu::TextureFormat,
    globals_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
) -> [wgpu::RenderPipeline; 2] {
    let device = &gpu.device;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scenery"),
        source: wgpu::ShaderSource::Wgsl(
            format!(
                "{GLOBALS_WGSL}{}",
                include_str!(concat!(env!("OUT_DIR"), "/scenery.wgsl"))
            )
            .into(),
        ),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("scenery"),
        bind_group_layouts: &[Some(globals_layout), Some(texture_layout)],
        immediate_size: 0,
    });
    let pipeline = |cull: Option<wgpu::Face>, label: &str| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    // A .gmm vertex; its bones (the last eight bytes) are not read.
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Snorm16x4, 1 => Snorm8x4, 2 => Unorm16x2
                        ],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_BYTES,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4,
                            7 => Float32x4
                        ],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: cull,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(crate::render::Depth::of_world().nearer()),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    [
        pipeline(Some(wgpu::Face::Back), "scenery"),
        pipeline(None, "scenery two-sided"),
    ]
}

impl Scenery {
    pub fn new(
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        globals_layout: &wgpu::BindGroupLayout,
    ) -> Scenery {
        let device = &gpu.device;
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scenery atlas"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let [pipeline, pipeline_two_sided] =
            pipelines(gpu, color_format, globals_layout, &texture_layout);
        let capacity = 64;
        Scenery {
            pipeline,
            pipeline_two_sided,
            texture_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("scenery atlas"),
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                lod_min_clamp: 0.0,
                lod_max_clamp: 32.0,
                compare: None,
                anisotropy_clamp: 1,
                border_color: None,
            }),
            slots: HashMap::new(),
            keys: Vec::new(),
            thing_keys: Vec::new(),
            things: Vec::new(),
            placed: Vec::new(),
            sight: Sight::none(),
            instances: instance_buffer(device, capacity),
            capacity,
            staging: Vec::new(),
            staging_more: Vec::new(),
            uploaded: Vec::new(),
            ranges: Vec::new(),
            reach: Reach::of(gpu),
            base: String::new(),
            #[cfg(target_arch = "wasm32")]
            inbox: Default::default(),
            spots: Vec::new(),
            extras: Vec::new(),
            open: Vec::new(),
            passed: Vec::new(),
            drawn: Drawn::default(),
        }
    }

    /// The world's depth turned (a land in a map's place, or back: `Renderer::set_depth`):
    /// the pipelines are made again for it. The models that were read stay.
    pub fn set_depth(
        &mut self,
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        globals_layout: &wgpu::BindGroupLayout,
    ) {
        [self.pipeline, self.pipeline_two_sided] =
            pipelines(gpu, color_format, globals_layout, &self.texture_layout);
    }

    /// The props of `bsp` are what is drawn from here on, their models read from the pack
    /// under `base` (the content bundle's directory, or its URL in a browser): natively at
    /// once, in a browser as they arrive. The light around each is read here, once.
    pub fn set_map(&mut self, gpu: &Gpu, bsp: &Bsp, base: &str) {
        self.base = base.to_string();
        self.things.clear();
        self.keys.clear();
        self.placed.clear();
        // A market's stalls stand where their keepers open them: the light of every tile
        // is read now, and the stalls' models are the map's as its props' are.
        self.spots.clear();
        self.extras.clear();
        for grid in bsp.stall_grids() {
            for row in 0..grid.rows {
                for col in 0..grid.cols {
                    if let Some(at) = grid.centre(grid.base_x + col, grid.base_y + row) {
                        self.spots.push((at, light_around(bsp, at, &LIGHT_RINGS)));
                    }
                }
            }
        }
        if !self.spots.is_empty() {
            self.keys.extend(STALLS.map(String::from));
        }
        place(&mut self.keys, &mut self.placed, bsp.props(), bsp);
        self.show(gpu, bsp);
    }

    /// On land (WORLD.md 8) a piece's props stand with it, whether it is there when the land
    /// opens or comes later (in a browser). They take their light from the piece's own map,
    /// as a map's props do from theirs: the land's map of nothing (`map`, which holds them
    /// already) has no light to give them.
    pub fn stand_piece(&mut self, gpu: &Gpu, map: &Bsp, came: &[Entity], piece: &gm_land::Piece) {
        place(&mut self.keys, &mut self.placed, props_in(came), map);
        light_from(&mut self.placed, piece);
        self.show(gpu, map);
    }

    /// Loose models stood in the map in the place of its own props (`pieces.rs`): a post's
    /// model is a key of the pack or the path of a scenery `.gmm`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stand(&mut self, gpu: &Gpu, bsp: &Bsp, posts: Vec<PropPost>) {
        for post in &posts {
            if self.slots.contains_key(&post.model) {
                continue;
            }
            if post.model.ends_with(".gmm") {
                let bytes = std::fs::read(&post.model).ok();
                self.arrived(gpu, &post.model, bytes.as_deref());
            } else {
                self.ask(gpu, &post.model);
            }
        }
        self.keys.clear();
        self.placed.clear();
        place(&mut self.keys, &mut self.placed, posts, bsp);
        self.sight = Sight::of(bsp, &self.placed);
        self.uploaded.clear();
    }

    fn show(&mut self, gpu: &Gpu, bsp: &Bsp) {
        self.sight = Sight::of(bsp, &self.placed);
        self.uploaded.clear();
        for (i, key) in self.keys.clone().iter().enumerate() {
            // A model that only `detail` props are of is never drawn where none is (a
            // phone): it is not fetched there.
            let mut of_it = self.placed.iter().filter(|p| p.model == i);
            let dressing = self.reach.detail == 0.0
                && !STALLS.contains(&key.as_str())
                && of_it.all(|p| p.detail);
            if !dressing && !self.slots.contains_key(key) {
                self.ask(gpu, key);
            }
        }
    }

    /// Start a model's load: read and put on the GPU natively, fetched in a browser.
    fn ask(&mut self, gpu: &Gpu, key: &str) {
        let etc = gpu.wanted == TextureFormat::Etc2Srgb;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let file = std::path::Path::new(&self.base).join(path_of(key));
            let read = |ending| std::fs::read(file.with_extension(ending)).ok();
            // The ETC2 variant where the GPU samples it and the pack has one (a cutout
            // has none: its BC1 file is decoded).
            let bytes = etc
                .then(|| read("etc.gmm"))
                .flatten()
                .or_else(|| read("gmm"));
            self.arrived(gpu, key, bytes.as_deref());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = gpu;
            self.slots.insert(key.to_string(), Slot::Loading);
            self.fetch(key, etc);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn fetch(&self, key: &str, etc: bool) {
        let ending = if etc { "etc.gmm" } else { "gmm" };
        let url = format!("{}/{}.{ending}", self.base, path_of(key));
        let (inbox, key) = (self.inbox.clone(), key.to_string());
        wasm_bindgen_futures::spawn_local(async move {
            let bytes = crate::web::fetch_bytes(&url).await.unwrap_or_else(|e| {
                log::warn!("{e}");
                None
            });
            inbox.borrow_mut().push((key, bytes, etc));
        });
    }

    /// A model's file is here (or is not): decoded, checked to be scenery, and uploaded.
    fn arrived(&mut self, gpu: &Gpu, key: &str, bytes: Option<&[u8]>) {
        let slot = match bytes.map(Model::decode) {
            Some(Ok(model)) if model.is_scenery() => {
                Slot::Ready(Box::new(self.upload(gpu, &model)), Shape::of(&model))
            }
            Some(Ok(_)) => {
                log::warn!("scenery `{key}`: the file is not a scenery model");
                Slot::Missing
            }
            Some(Err(e)) => {
                log::warn!("scenery `{key}`: {e}");
                Slot::Missing
            }
            None => {
                log::warn!("scenery `{key}`: not in the pack ({})", self.base);
                Slot::Missing
            }
        };
        self.slots.insert(key.to_string(), slot);
        self.uploaded.clear();
    }

    fn upload(&self, gpu: &Gpu, model: &Model) -> GpuModel {
        let levels: Vec<(u32, u32, &[u8])> = model.mips().collect();
        let texture =
            Characters::upload_chain(gpu, model.tex_w, model.tex_h, &levels, model.texture_format);
        GpuModel {
            vertices: gpu.buffer(
                "scenery vertices",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&model.vertices),
            ),
            indices: gpu.buffer(
                "scenery indices",
                wgpu::BufferUsages::INDEX,
                bytemuck::cast_slice(&model.indices),
            ),
            index_count: model.indices.len() as u32,
            texture: gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scenery atlas"),
                layout: &self.texture_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(
                            &texture.create_view(&wgpu::TextureViewDescriptor::default()),
                        ),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }),
            two_sided: model.two_sided(),
        }
    }

    /// One fetch that landed since the last frame goes on the GPU (one a frame, as props
    /// and avatars do: WEB.md 4). An ETC2 file the site lacks is asked for again as BC1.
    #[cfg(target_arch = "wasm32")]
    fn poll(&mut self, gpu: &Gpu) {
        let Some((key, bytes, etc)) = ({
            let mut inbox = self.inbox.borrow_mut();
            (!inbox.is_empty()).then(|| inbox.remove(0))
        }) else {
            return;
        };
        if bytes.is_none() && etc {
            self.fetch(&key, false);
            return;
        }
        self.arrived(gpu, &key, bytes.as_deref());
    }

    /// Whether `model` would be drawn standing at `at` for an eye at `eye`: it is on the
    /// GPU and within the adapter's reach. Whoever stands an [`Extra`] asks first, and
    /// draws its own stand-in when not (a stall's boxes: far off on a processor, or while
    /// the model is on its way).
    pub fn shows(&self, model: &str, at: Vec3, scale: f32, eye: Vec3) -> bool {
        match self.slots.get(model) {
            Some(Slot::Ready(_, shape)) => {
                let radius = shape.radius * scale;
                at.distance(eye) - radius <= self.reach.of_prop(radius, false)
            }
            _ => false,
        }
    }

    /// The fixtures' models `keys` are on the GPU, or on their way, from here on.
    pub fn want<'k>(&mut self, gpu: &Gpu, keys: impl IntoIterator<Item = &'k str>) {
        for key in keys {
            self.thing_model(gpu, key);
        }
    }

    /// A fixture's model by its key in `assets/fixtures/models.toml`, asked for the first
    /// time it is named.
    fn thing_model(&mut self, gpu: &Gpu, key: &str) -> usize {
        let named = |k: &String| k.strip_prefix(FIXTURES) == Some(key);
        if let Some(i) = self.thing_keys.iter().position(named) {
            return i;
        }
        let key = format!("{FIXTURES}{key}");
        self.ask(gpu, &key);
        self.thing_keys.push(key);
        self.thing_keys.len() - 1
    }

    /// The fixture's model `key` stands at `at` in this frame, in the light `light`: any
    /// matrix, in the map's units. `false` while its file is not here, or if the pack has
    /// none: whoever asked draws what it has in its place.
    pub fn thing(&mut self, gpu: &Gpu, key: &str, at: Affine3A, light: [f32; 3]) -> bool {
        let model = self.thing_model(gpu, key);
        self.things.push(Thing { model, at, light });
        matches!(
            self.slots.get(&self.thing_keys[model]),
            Some(Slot::Ready(..))
        )
    }

    /// A new frame: nothing of the last one's things stands.
    pub fn clear_things(&mut self) {
        self.things.clear();
    }

    /// The things of this frame that `viewer` sees, after what is staged: a draw a model.
    fn stage_things(&mut self, viewer: &Viewer) {
        self.things.sort_by_key(|t| t.model);
        for t in &self.things {
            let Some(Slot::Ready(_, shape)) = self.slots.get(&self.thing_keys[t.model]) else {
                continue;
            };
            if !t.seen_by(shape, viewer) {
                continue;
            }
            let model = self.keys.len() + t.model;
            match self.ranges.last_mut() {
                Some(r) if r.model == model => r.count += 1,
                _ => self.ranges.push(Range {
                    model,
                    first: self.staging.len() as u32,
                    count: 1,
                }),
            }
            self.staging.push(t.instance(shape));
        }
    }

    /// The model a range is of.
    fn model_of(&self, r: &Range) -> Option<(&GpuModel, &Shape)> {
        let key = match r.model.checked_sub(self.keys.len()) {
            Some(thing) => self.thing_keys.get(thing),
            None => self.keys.get(r.model),
        };
        match self.slots.get(key?) {
            Some(Slot::Ready(m, shape)) => Some((m, shape)),
            _ => None,
        }
    }

    /// What this frame draws, seen through `view_proj`, written to the instance buffer.
    pub fn prepare(&mut self, gpu: &Gpu, view_proj: Mat4) {
        #[cfg(target_arch = "wasm32")]
        self.poll(gpu);
        self.drawn = Drawn {
            models: self
                .slots
                .values()
                .filter(|s| matches!(s, Slot::Ready(..)))
                .count(),
            ..Drawn::default()
        };
        if self.placed.is_empty() && self.extras.is_empty() && self.things.is_empty() {
            self.ranges.clear();
            return;
        }
        let shapes: Vec<Option<Shape>> = self
            .keys
            .iter()
            .map(|k| match self.slots.get(k) {
                Some(Slot::Ready(_, shape)) => Some(*shape),
                _ => None,
            })
            .collect();
        let viewer = Viewer {
            eye: eye_of(view_proj),
            planes: frustum(view_proj),
            reach: self.reach,
        };
        let leaf = self.sight.leaf(viewer.eye);
        let (sight, open, passed) = (&self.sight, &self.open, &self.passed);
        let has = |list: &[String], key: &str| list.iter().any(|k| k == key);
        self.ranges = cull(
            &self.placed,
            &shapes,
            |i| sight.sees(leaf, i),
            |w| w.shows(|zone| has(open, zone), |key| has(passed, key)),
            &viewer,
            &mut self.staging,
        );
        // What the game stands in the map, after the map's own: a model may be two runs.
        let stood = stood(&self.extras, &self.keys, &self.spots);
        let more = cull(
            &stood,
            &shapes,
            |_| true,
            |_| false,
            &viewer,
            &mut self.staging_more,
        );
        let first = self.staging.len() as u32;
        self.staging.extend_from_slice(&self.staging_more);
        self.ranges.extend(more.into_iter().map(|r| Range {
            first: r.first + first,
            ..r
        }));
        self.stage_things(&viewer);
        for i in 0..self.ranges.len() {
            let r = self.ranges[i];
            let triangles = self.model_of(&r).map_or(0, |(_, s)| s.triangles) as usize;
            self.drawn.instances += r.count as usize;
            self.drawn.triangles += triangles * r.count as usize;
        }
        self.drawn.draws = self.ranges.len();
        if self.staging.is_empty() || self.staging == self.uploaded {
            return;
        }
        if self.staging.len() > self.capacity {
            self.capacity = self.staging.len().next_power_of_two();
            self.instances = instance_buffer(&gpu.device, self.capacity);
        }
        gpu.queue
            .write_buffer(&self.instances, 0, bytemuck::cast_slice(&self.staging));
        self.uploaded.clone_from(&self.staging);
    }

    /// The frame's props into the world's pass: after the world, before the bodies.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, globals: &wgpu::BindGroup) {
        let mut two_sided = None;
        for r in &self.ranges {
            let Some((m, _)) = self.model_of(r) else {
                continue;
            };
            if two_sided != Some(m.two_sided) {
                pass.set_pipeline(if m.two_sided {
                    &self.pipeline_two_sided
                } else {
                    &self.pipeline
                });
                pass.set_bind_group(0, globals, &[]);
                two_sided = Some(m.two_sided);
            }
            pass.set_bind_group(1, &m.texture, &[]);
            pass.set_vertex_buffer(0, m.vertices.slice(..));
            // The model's own run of the buffer, from its start: no first instance, which
            // not every backend has.
            let (first, end) = (r.first as u64, (r.first + r.count) as u64);
            pass.set_vertex_buffer(
                1,
                self.instances
                    .slice(first * INSTANCE_BYTES..end * INSTANCE_BYTES),
            );
            pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..m.index_count, 0, 0..r.count);
        }
    }

    /// The props of the map and how many of their models the pack gave.
    pub fn placed(&self) -> usize {
        self.placed.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BALL: Shape = Shape {
        scale: [16.0, 16.0, 32.0],
        centre: Vec3::new(0.0, 0.0, 16.0),
        radius: 28.0,
        triangles: 100,
    };

    fn prop(model: usize, x: f32) -> Placed {
        Placed {
            model,
            at: Vec3::new(x, 0.0, 0.0),
            yaw: 0.0,
            scale: 1.0,
            detail: false,
            when: None,
            light: [0.5, 0.4, 0.3],
            light_wide: [0.9, 0.8, 0.7],
            dye: None,
        }
    }

    #[test]
    fn a_piece_that_comes_later_stands_its_props_as_one_that_was_there() {
        let (dir, land) = crate::land::tests::land_with_the_gate("later");
        let piece = &land.world.pieces()[0];
        let tree = |model: &str, x: f32| PropPost {
            model: model.into(),
            origin: Vec3::new(x, 7000.0, 1088.0),
            yaw: 0.0,
            scale: 1.0,
            detail: false,
            when: None,
        };
        let own = [
            tree("zelkova", 100.0),
            tree("banner", 200.0),
            tree("oak", 300.0),
        ];
        let mut map = land.bare_map();
        let came = crate::land::stand(&mut map, piece);
        let gates = props_in(&came);
        assert_eq!(gates.len(), 12);

        let (mut keys, mut placed) = (Vec::new(), Vec::new());
        place(&mut keys, &mut placed, own.to_vec(), &map);
        place(&mut keys, &mut placed, gates.clone(), &map);
        light_from(&mut placed, piece);

        let (mut all, mut at_once) = (Vec::new(), Vec::new());
        place(&mut all, &mut at_once, [&own[..], &gates].concat(), &map);
        light_from(&mut at_once, piece);
        assert_eq!((&keys, &placed), (&all, &at_once));

        let mut stands: Vec<_> = placed.iter().map(|p| (&keys[p.model], p.at)).collect();
        for p in own.iter().chain(&gates) {
            let i = stands.iter().position(|s| *s == (&p.model, p.origin));
            stands.remove(i.unwrap_or_else(|| panic!("{} is missing", p.model)));
        }
        assert_eq!(stands, []);
        let dark = |p: &&Placed| keys[p.model] == "portcullis" && p.light != [1.0; 3];
        assert!(placed.iter().any(|p| dark(&p)), "in the gate's own light");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A view from the origin's side along +X, wide enough for what the tests place.
    fn view() -> (Vec3, [Vec4; 6]) {
        let eye = Vec3::new(-200.0, 0.0, 40.0);
        let vp = crate::render::view_proj(eye, 0.0, 0.0, 16.0 / 9.0);
        (eye, frustum(vp))
    }

    fn run(
        placed: &[Placed],
        shapes: &[Option<Shape>],
        seen: impl Fn(usize) -> bool,
        open: &[&str],
        reach: &Reach,
    ) -> (Vec<Range>, Vec<Instance>) {
        let (eye, planes) = view();
        let viewer = Viewer {
            eye,
            planes,
            reach: *reach,
        };
        let mut out = Vec::new();
        let ranges = cull(
            placed,
            shapes,
            seen,
            |w| w.shows(|z| open.contains(&z), |k| open.contains(&k)),
            &viewer,
            &mut out,
        );
        (ranges, out)
    }

    #[test]
    fn instances_are_in_order_and_a_model_is_one_range() {
        // Two models, their props sorted by model as `set_map` leaves them.
        let placed = [
            prop(0, 0.0),
            prop(0, 100.0),
            prop(1, 50.0),
            prop(1, 150.0),
            prop(1, 250.0),
        ];
        let shapes = [Some(BALL), Some(BALL)];
        let (ranges, out) = run(&placed, &shapes, |_| true, &[], &Reach::GPU);
        assert_eq!(
            ranges,
            [
                Range {
                    model: 0,
                    first: 0,
                    count: 2
                },
                Range {
                    model: 1,
                    first: 2,
                    count: 3
                }
            ]
        );
        assert_eq!(out.len(), 5);
        // An instance is the prop's matrix (its model's size along each axis in the
        // columns, where it stands in the last) and its light.
        assert_eq!(out[1].rows[0], [16.0, 0.0, 0.0, 100.0]);
        assert_eq!(out[1].rows[1], [0.0, 16.0, 0.0, 0.0]);
        assert_eq!(out[1].rows[2], [0.0, 0.0, 32.0, 0.0]);
        assert_eq!(out[1].light, [0.5, 0.4, 0.3, 1.0]);
        // Turned a quarter and half as large: the axes turn, the sizes halve.
        let turned = Placed {
            yaw: 90.0,
            scale: 0.5,
            ..prop(0, 0.0)
        };
        let i = turned.instance(&BALL);
        assert!((i.rows[0][1] + 8.0).abs() < 1e-4 && i.rows[0][0].abs() < 1e-4);
        assert!((i.rows[1][0] - 8.0).abs() < 1e-4 && (i.rows[2][2] - 16.0).abs() < 1e-4);
        // What the leaf does not see leaves the ranges whole and in order.
        let (ranges, out) = run(&placed, &shapes, |i| i != 1 && i != 2, &[], &Reach::GPU);
        assert_eq!(
            ranges,
            [
                Range {
                    model: 0,
                    first: 0,
                    count: 1
                },
                Range {
                    model: 1,
                    first: 1,
                    count: 2
                }
            ]
        );
        assert_eq!(out.len(), 3);
    }

    #[test]
    fn a_model_the_pack_lacks_draws_nothing_and_takes_no_range() {
        let placed = [prop(0, 0.0), prop(1, 50.0), prop(2, 100.0)];
        // The middle model has not arrived, or never will.
        let (ranges, out) = run(
            &placed,
            &[Some(BALL), None, Some(BALL)],
            |_| true,
            &[],
            &Reach::GPU,
        );
        assert_eq!(
            ranges,
            [
                Range {
                    model: 0,
                    first: 0,
                    count: 1
                },
                Range {
                    model: 2,
                    first: 1,
                    count: 1
                }
            ]
        );
        assert_eq!(out.len(), 2);
        let (ranges, out) = run(&placed, &[None, None, None], |_| true, &[], &Reach::GPU);
        assert!(ranges.is_empty() && out.is_empty());
    }

    /// START.md 5: a cloister's letter, plain under `unpassed:` and lit under `passed:`; one of
    /// the two is drawn, the plain one for nobody's journey (offline, or before the zone said
    /// it), the lit one once the question is passed, whatever ways are open.
    #[test]
    fn a_letter_is_drawn_plain_or_lit_by_the_journey() {
        let plain = Placed {
            when: When::parse("unpassed:toma_attack"),
            ..prop(0, 0.0)
        };
        let lit = Placed {
            when: When::parse("passed:toma_attack"),
            ..prop(1, 0.0)
        };
        let placed = [plain, lit];
        let shapes = [Some(BALL), Some(BALL)];
        let drawn = |passed: &[&str], open: &[&str]| {
            let (eye, planes) = view();
            let viewer = Viewer {
                eye,
                planes,
                reach: Reach::GPU,
            };
            let ranges = cull(
                &placed,
                &shapes,
                |_| true,
                |w| w.shows(|z| open.contains(&z), |k| passed.contains(&k)),
                &viewer,
                &mut Vec::new(),
            );
            ranges.iter().map(|r| r.model).collect::<Vec<_>>()
        };
        assert_eq!(drawn(&[], &[]), [0]);
        assert_eq!(drawn(&["arrival", "yard"], &["arena"]), [0]);
        assert_eq!(drawn(&["arrival", "toma_attack"], &[]), [1]);
        assert_eq!(drawn(&["toma_attack"], &["arena"]), [1]);
    }

    #[test]
    fn a_gate_s_two_states_are_never_both_drawn_and_locked_is_the_one_unknown() {
        let chained = Placed {
            when: When::parse("locked:arena"),
            ..prop(0, 0.0)
        };
        let raised = Placed {
            when: When::parse("open:arena"),
            ..prop(1, 0.0)
        };
        let placed = [chained, raised];
        let shapes = [Some(BALL), Some(BALL)];
        // Nobody has said what is open: the chained one.
        let (ranges, _) = run(&placed, &shapes, |_| true, &[], &Reach::GPU);
        assert_eq!(
            ranges,
            [Range {
                model: 0,
                first: 0,
                count: 1
            }]
        );
        let (ranges, _) = run(&placed, &shapes, |_| true, &["arena"], &Reach::GPU);
        assert_eq!(
            ranges,
            [Range {
                model: 1,
                first: 0,
                count: 1
            }]
        );
        let (ranges, _) = run(&placed, &shapes, |_| true, &["dungeon"], &Reach::GPU);
        assert_eq!(
            ranges,
            [Range {
                model: 0,
                first: 0,
                count: 1
            }]
        );
        // A gate's state is read from across a square on a processor too, where a thing
        // of its size without a `when` is not drawn from 1,200 units.
        let far_gate = Placed {
            when: When::parse("locked:arena"),
            ..prop(0, 1000.0)
        };
        assert_eq!(
            run(&[far_gate], &shapes, |_| true, &[], &Reach::CPU)
                .0
                .len(),
            1
        );
        assert!(
            run(&[prop(0, 1000.0)], &shapes, |_| true, &[], &Reach::CPU)
                .0
                .is_empty()
        );
    }

    #[test]
    fn what_is_behind_the_eye_or_past_its_reach_is_not_drawn() {
        let shapes = [Some(BALL)];
        // Behind the eye (which looks along +X from -200), and far to the side.
        for at in [Vec3::new(-600.0, 0.0, 0.0), Vec3::new(0.0, 4000.0, 0.0)] {
            let p = Placed { at, ..prop(0, 0.0) };
            assert!(
                run(&[p], &shapes, |_| true, &[], &Reach::GPU).0.is_empty(),
                "{at}"
            );
        }
        // 1,200 units from the eye: a GPU draws it, a processor does not draw so small a thing
        // from there, and draws a tree of five times its size.
        let far = prop(0, 1000.0);
        assert_eq!(
            run(
                std::slice::from_ref(&far),
                &shapes,
                |_| true,
                &[],
                &Reach::GPU
            )
            .0
            .len(),
            1
        );
        assert!(
            run(
                std::slice::from_ref(&far),
                &shapes,
                |_| true,
                &[],
                &Reach::CPU
            )
            .0
            .is_empty()
        );
        let tree = Shape {
            radius: 140.0,
            ..BALL
        };
        assert_eq!(
            run(
                std::slice::from_ref(&far),
                &[Some(tree)],
                |_| true,
                &[],
                &Reach::CPU
            )
            .0
            .len(),
            1
        );
        // Dressing: from near on a processor, never on a phone, from across a square on a GPU.
        let near = Placed {
            detail: true,
            ..prop(0, 200.0)
        };
        let across = Placed {
            detail: true,
            ..prop(0, 500.0)
        };
        for (reach, near_drawn, across_drawn) in
            [(Reach::GPU, 1, 1), (Reach::CPU, 1, 0), (Reach::PHONE, 0, 0)]
        {
            assert_eq!(
                run(std::slice::from_ref(&near), &shapes, |_| true, &[], &reach)
                    .0
                    .len(),
                near_drawn
            );
            assert_eq!(
                run(
                    std::slice::from_ref(&across),
                    &shapes,
                    |_| true,
                    &[],
                    &reach
                )
                .0
                .len(),
                across_drawn
            );
        }
    }

    #[test]
    fn the_view_s_planes_hold_what_is_ahead() {
        let (eye, planes) = view();
        let inside = |p: Vec3| planes.iter().all(|pl| pl.truncate().dot(p) + pl.w >= 0.0);
        assert!(inside(eye + Vec3::X * 100.0));
        assert!(inside(eye + Vec3::new(1000.0, 300.0, -100.0)));
        assert!(!inside(eye - Vec3::X * 100.0));
        assert!(!inside(eye + Vec3::new(100.0, 1000.0, 0.0)));
        assert!(!inside(eye + Vec3::X * 9000.0));
    }

    #[test]
    fn a_stall_stands_in_its_tile_s_light_and_wears_its_dye() {
        let keys = ["barrel", "stall", "stall_cart"].map(String::from);
        let spots = [
            (Vec3::new(0.0, 0.0, 0.0), [0.2, 0.2, 0.2]),
            (Vec3::new(160.0, 0.0, 0.0), [0.9, 0.8, 0.7]),
        ];
        let stand = |model, x: f32, dye| Extra {
            model,
            at: Vec3::new(x, 30.0, 0.0),
            yaw: 270.0,
            scale: 1.15,
            dye,
        };
        let extras = [
            stand("stall_cart", 10.0, None),
            stand("stall", 150.0, Some([0.1, 0.3, 1.0])),
            stand("well_roof", 0.0, None),
        ];
        // By model, the one the map has no model of left out.
        let placed = stood(&extras, &keys, &spots);
        assert_eq!(placed.iter().map(|p| p.model).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(placed[0].light, [0.9, 0.8, 0.7]);
        assert_eq!(placed[1].light, [0.2, 0.2, 0.2]);
        let shapes = [None, Some(BALL), Some(BALL)];
        let (ranges, instances) = run(&placed, &shapes, |_| true, &[], &Reach::GPU);
        assert_eq!(ranges.len(), 2);
        assert_eq!(instances[0].dye, [0.1, 0.3, 1.0, 1.0]);
        assert_eq!(instances[1].dye, [0.0; 4]);
        assert_eq!(instances[0].light, [0.9, 0.8, 0.7, 1.0]);
        // Without a tile's light (a map with no market): full light.
        assert_eq!(stood(&extras, &keys, &[])[0].light, [1.0; 3]);
    }

    #[test]
    fn a_tall_thing_takes_the_light_from_further_about_it() {
        let p = prop(0, 0.0);
        let tree = Shape {
            radius: 150.0,
            ..BALL
        };
        assert_eq!(p.instance(&BALL).light, [0.5, 0.4, 0.3, 1.0]);
        assert_eq!(p.instance(&tree).light, [0.9, 0.8, 0.7, 1.0]);
    }

    #[test]
    fn a_thing_stands_as_a_prop_of_the_same_place_and_is_seen_as_one() {
        let at = Vec3::new(40.0, 8.0, 3.0);
        let p = Placed {
            at,
            yaw: 30.0,
            scale: 1.5,
            ..prop(0, 0.0)
        };
        let turn = glam::Quat::from_rotation_z(30f32.to_radians());
        let t = Thing {
            model: 0,
            at: Affine3A::from_scale_rotation_translation(Vec3::splat(1.5), turn, at),
            light: p.light,
        };
        let (a, b) = (p.instance(&BALL), t.instance(&BALL));
        for (row, own) in a.rows.iter().flatten().zip(b.rows.iter().flatten()) {
            assert!((row - own).abs() < 1e-3, "{a:?} {b:?}");
        }
        assert_eq!((a.light, a.dye), (b.light, b.dye));
        let (eye, planes) = view();
        // (From across a room on a processor too, where a prop of its size is left out.)
        let viewer = Viewer {
            eye,
            planes,
            reach: Reach::CPU,
        };
        assert!(t.seen_by(&BALL, &viewer));
        let moved = |x: f32| Thing {
            at: Affine3A::from_translation(Vec3::new(x, 0.0, 0.0)),
            ..t
        };
        assert!(moved(1000.0).seen_by(&BALL, &viewer));
        assert!(!moved(-600.0).seen_by(&BALL, &viewer), "behind the eye");
    }

    #[test]
    fn a_fixture_s_model_is_a_file_of_the_fixtures() {
        assert_eq!(path_of("barrel"), "world/scenery/barrel");
        assert_eq!(path_of("fixtures/key_brass"), "world/fixtures/key_brass");
    }

    #[test]
    fn an_instance_is_eighty_bytes() {
        assert_eq!(std::mem::size_of::<Instance>(), 80);
    }
}
