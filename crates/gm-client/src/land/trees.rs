//! Trees (WORLD.md 8 and 13, LOOK.md 16.8): the scenery a land places by rule, a tile's
//! `inst` with the manifest's `modl`, drawn in instances, culled with their tile, in bands
//! by distance.
//!
//! - **A model of the land** is a scenery model of the pack by its key (`bo_pine`). Near
//!   the eye its instances are drawn as that model; further off as its **crown**, the
//!   model `<key>_crown` where the pack has one (an opaque stand-in of a few dozen
//!   triangles); past the crown's band not at all (a wood's far canopy is a shell its
//!   generator makes, not built yet). A model without a crown is its own, and one draw
//!   spans both bands.
//! - **The bands are numbers by adapter** (`Bands`), measured on the pair's densest wood.
//! - **By tile and block**: a tile's instances are kept by model and by block (a 64 m
//!   square of the tile). A frame takes the blocks within the crown band's end that are in
//!   view, each whole where it lies wholly in one band, and looks at the trees one by one
//!   only in the blocks a band's line crosses (some hundreds of a wood's thousands): a
//!   band's edge is then a circle about the eye and not the blocks' squares, and no tree
//!   is sent to the GPU that is not drawn. What is taken is written into one buffer, a
//!   run a draw.
//! - **Lit as a solid is**: by the land's sun and dome on each corner's own normal, over
//!   the model's atlas; no shadow under it yet.

use glam::{DVec3, DVec4};
use gm_model::Model;

use super::{Depth, gap, in_view};
use crate::characters::Characters;
use crate::render::{DEPTH_FORMAT, Gpu};

/// The side of a block, units: 64 m (W4 3.5).
const BLOCK: u32 = 2048;

/// Where a model's band ends and where its crown's does, units from the eye to a tree's
/// foot (WORLD.md 8, measured there). A model gives way to its crown at `model`, or
/// nearer: at `heights` times the tree's own height (the model's, at the instance's
/// scale), where that is less.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bands {
    pub model: f32,
    pub crown: f32,
    pub heights: f32,
}

/// The share of that distance by which the change from a model to its crown is scattered
/// from tree to tree, so that a wood does not change along a line (LOOK.md 16.8).
const SCATTER: f32 = 0.1;

impl Bands {
    /// A GPU: the model to 150 m and no further than seven of its heights (LOOK.md 16.8:
    /// where a tree and its crown cover the same pixels), its crown to 2.4 km: measured in
    /// the pair's densest wood, the crown's band costs the integrated GPU a tenth of a
    /// millisecond more to 2.4 km than to 600 m, and a wood then stands at a kilometre
    /// without a canopy shell (WORLD.md 8).
    pub const GPU: Bands = Bands {
        model: 4800.0,
        crown: 76_800.0,
        heights: 7.0,
    };
    /// An adapter that is a CPU: 24 m and 96 m (twice as far is over its frame's line
    /// with a tree of two thousand triangles).
    pub const CPU: Bands = Bands {
        model: 768.0,
        crown: 3072.0,
        heights: f32::INFINITY,
    };

    pub fn of(cpu: bool) -> Bands {
        if cpu { Bands::CPU } else { Bands::GPU }
    }

    /// `change_within` at the band's own end (an ordinary model's).
    #[cfg(test)]
    fn change(&self, by_height: f32, i: &Instance) -> f32 {
        self.change_within(self.model, by_height, i)
    }

    /// How far off the tree `i` changes from its model to its crown, `by_height` being
    /// where a tree of its model does at scale 1: the nearer of `cap` (the band's end; a
    /// giant's none on a GPU) and that many heights, a twentieth nearer or farther by where
    /// the tree stands (the same for a tree in every frame and on every machine).
    fn change_within(&self, cap: f32, by_height: f32, i: &Instance) -> f32 {
        let mixed = i.at[0].to_bits().wrapping_mul(0x9E37_79B1)
            ^ i.at[1].to_bits().wrapping_mul(0x85EB_CA77);
        let share = (mixed >> 16) as f32 / 65535.0;
        cap.min(by_height * i.at[3]) * (1.0 - SCATTER / 2.0 + SCATTER * share)
    }
}

/// A tree as the shader is told of it (land.wgsl `TreeIn`): 20 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Instance {
    /// Its foot in the land's frame (quarter units: an f32 holds them exactly as far as
    /// a land reaches), and its scale.
    at: [f32; 4],
    /// The cosine and the sine of its yaw.
    turn: [i16; 2],
}

impl Instance {
    /// A thing grown by the client (`cover`): its foot in the land's frame, units, its
    /// scale and its yaw, radians.
    pub fn grown(foot: [f32; 3], scale: f32, yaw: f32) -> Instance {
        let (sin, cos) = yaw.sin_cos();
        Instance {
            at: [foot[0], foot[1], foot[2], scale],
            turn: [
                (cos * 32767.0).round() as i16,
                (sin * 32767.0).round() as i16,
            ],
        }
    }

    /// Its scale.
    #[cfg(test)]
    pub fn scale(&self) -> f32 {
        self.at[3]
    }
}

const INSTANCE_BYTES: u64 = std::mem::size_of::<Instance>() as u64;

/// A run of a tile's instances: those of one model and one reach that stand in one block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub model: u8,
    pub first: u32,
    pub count: u32,
    /// How far from the eye they are drawn, units, as their whole models and no further
    /// (the tile's `near`: a building's model, ground cover, a strewn rock); 0 by their
    /// model's own bands.
    reach: f32,
    /// What their feet reach, the land's frame, and their largest and smallest scale.
    low: [f32; 3],
    high: [f32; 3],
    scale: f32,
    least: f32,
}

/// A tile's trees, by model and block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grove {
    pub instances: Vec<Instance>,
    pub blocks: Vec<Block>,
}

impl Grove {
    /// The instances of a tile's file whose corner is `corner` and side `side`, with their
    /// reaches in metres (`TileData::within_m`: none, or one each; 0 their model's bands).
    pub fn of(
        corner: [i64; 2],
        side: u32,
        placed: &[gm_land::file::Instance],
        within_m: &[u16],
    ) -> Grove {
        let across = (side / BLOCK).max(1) as i64;
        let block_of = |i: &gm_land::file::Instance| {
            let cell = |a: usize| {
                let units = i64::from(i.at[a]).div_euclid(4) - corner[a];
                (units * across)
                    .div_euclid(i64::from(side))
                    .clamp(0, across - 1)
            };
            (cell(1) * across + cell(0)) as u32
        };
        let reach_of = |k: usize| within_m.get(k).copied().unwrap_or(0);
        let mut order: Vec<(u8, u32, u16, &gm_land::file::Instance)> = placed
            .iter()
            .enumerate()
            .map(|(k, i)| (i.model, block_of(i), reach_of(k), i))
            .collect();
        order.sort_by_key(|&(model, block, reach, i)| (model, block, reach, *i));
        let mut grove = Grove::default();
        let mut last = None;
        for (model, block, reach, i) in order {
            let at = i.at.map(|q| q as f32 * 0.25);
            let scale = f32::from(i.scale) * 0.001;
            let (sin, cos) = (f32::from(i.yaw) * 0.1).to_radians().sin_cos();
            if last != Some((model, block, reach)) {
                last = Some((model, block, reach));
                grove.blocks.push(Block {
                    model,
                    first: grove.instances.len() as u32,
                    count: 0,
                    reach: f32::from(reach) * gm_content::wear::UNITS_PER_METRE,
                    low: at,
                    high: at,
                    scale,
                    least: scale,
                });
            }
            let run = grove.blocks.last_mut().expect("a block was begun");
            run.count += 1;
            run.scale = run.scale.max(scale);
            run.least = run.least.min(scale);
            for (a, at) in at.iter().enumerate() {
                run.low[a] = run.low[a].min(*at);
                run.high[a] = run.high[a].max(*at);
            }
            grove.instances.push(Instance {
                at: [at[0], at[1], at[2], scale],
                turn: [
                    (cos * 32767.0).round() as i16,
                    (sin * 32767.0).round() as i16,
                ],
            });
        }
        grove
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }
}

/// What a model reaches about its foot, in its own units: how far aside, how far down
/// and up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Extent {
    aside: f32,
    down: f32,
    up: f32,
}

impl Extent {
    fn of(model: &Model) -> Extent {
        let mut e = Extent::default();
        for i in 0..model.vertices.len() {
            let p = model.position(i);
            e.aside = e.aside.max(p.truncate().length());
            e.down = e.down.min(p.z);
            e.up = e.up.max(p.z);
        }
        e
    }

    fn with(self, other: Extent) -> Extent {
        Extent {
            aside: self.aside.max(other.aside),
            down: self.down.min(other.down),
            up: self.up.max(other.up),
        }
    }
}

/// The block a draw's shader reads (land.wgsl `Growth`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Growth {
    /// The model's size along each axis as stored.
    scale: [f32; 4],
}

/// A model on the GPU.
struct Drawable {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    bind: wgpu::BindGroup,
    /// Which pipeline draws it: whether its atlas is cut out, whether both its sides show.
    pipeline: usize,
    triangles: u32,
}

/// A model of the land's list as it is drawn.
struct Kind {
    /// The model itself: to the model band's end, or to the crown band's where it has no
    /// crown of its own.
    near: Drawable,
    crown: Option<Drawable>,
}

/// What choosing a frame's trees needs of a model of the land's list.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    /// What the model and its crown reach about a foot.
    extent: Extent,
    /// How far off a tree of scale 1 changes from the model to its crown by its height.
    change: f32,
    has_crown: bool,
    /// Where its model gives way to its crown at the farthest, units: the band's end, or on a
    /// GPU none for a giant (`<key>` ending in `_giant`): a giant is drawn as its model to
    /// seven of its heights, uncapped (LOOK.md 16.8, WORLD.md 16).
    cap: f32,
}

/// What a frame drew of the trees.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The trees drawn as their models, and as crowns.
    pub models: u32,
    pub crowns: u32,
    pub draws: u32,
    pub triangles: u32,
    /// The trees looked at one by one, in the blocks a band's line crosses.
    pub looked_at: u32,
}

/// One draw of a frame: a model or its crown, and its run of the instance buffer.
struct Run {
    kind: usize,
    crown: bool,
    first: u32,
    count: u32,
}

/// The land's trees on the GPU, and what the next frame draws of them.
pub struct Trees {
    /// By whether the atlas is cut out (1) and whether both sides show (2).
    pipelines: [Option<wgpu::RenderPipeline>; 4],
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    maker: Maker,
    /// The models not drawn whatever comes (`hide`).
    hidden: Vec<bool>,
    /// A model of the land's list each; `None` where the pack has no such model.
    kinds: Vec<Option<Kind>>,
    shapes: Vec<Option<Shape>>,
    /// The models' keys, in the land's list.
    keys: Vec<String>,
    pub bands: Bands,
    instances: wgpu::Buffer,
    capacity: usize,
    staging: Vec<Instance>,
    uploaded: Vec<Instance>,
    /// The trees taken this frame, by model: those drawn as the model, those as its crown.
    taken: Vec<[Vec<Instance>; 2]>,
    looked_at: u32,
    runs: Vec<Run>,
    pub seen: Seen,
}

fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("land trees"),
        size: capacity as u64 * INSTANCE_BYTES,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// How far the farthest point of a box is from a point.
fn reach(point: DVec3, low: DVec3, high: DVec3) -> f64 {
    (point - low).abs().max((point - high).abs()).length()
}

/// The trees of `grove` a frame draws, for an eye at `eye` seeing through `planes`, both
/// relative to `anchor` (the land's frame less the corner of the eye's tile): those of its
/// blocks in view whose feet stand within the crown band's end, into `taken` by model,
/// each as its model (0) or as its crown (1) by how far it stands. A block that lies
/// wholly in one band is taken whole; the trees of one a band's line crosses are looked at
/// one by one, and how many were is returned.
fn pick(
    grove: &Grove,
    shapes: &[Option<Shape>],
    bands: &Bands,
    (anchor, eye, planes): ([f64; 2], DVec3, &[DVec4; 6]),
    taken: &mut [[Vec<Instance>; 2]],
) -> u32 {
    let crown_end = bands.crown as f64;
    let mut looked_at = 0;
    for block in &grove.blocks {
        let Some(Some(shape)) = shapes.get(block.model as usize) else {
            continue;
        };
        // What its trees' feet reach, and what the trees do: each model's own size about
        // its foot.
        let foot = |at: [f32; 3]| {
            DVec3::new(
                at[0] as f64 - anchor[0],
                at[1] as f64 - anchor[1],
                at[2] as f64,
            )
        };
        let (feet_low, feet_high) = (foot(block.low), foot(block.high));
        let e = shape.extent;
        let aside = (e.aside * block.scale) as f64;
        let low = feet_low - DVec3::new(aside, aside, -(e.down * block.scale) as f64);
        let high = feet_high + DVec3::new(aside, aside, (e.up * block.scale) as f64);
        let nearest = gap(eye, feet_low, feet_high);
        if nearest > crown_end || !in_view(planes, low, high) {
            continue;
        }
        let farthest = reach(eye, feet_low, feet_high);
        let run = &grove.instances[block.first as usize..(block.first + block.count) as usize];
        let of_model = &mut taken[block.model as usize];
        // A reach of its own (WORLD.md 14, "Drawn near, drawn far"): its whole model within
        // it, nothing past it (and no further than the crown band's end, which is an
        // adapter's, a CPU's 96 m).
        if block.reach > 0.0 {
            let within = block.reach.min(crown_end as f32) as f64;
            if nearest > within {
                continue;
            }
            if farthest <= within {
                of_model[0].extend_from_slice(run);
                continue;
            }
            looked_at += run.len() as u32;
            for i in run {
                if foot([i.at[0], i.at[1], i.at[2]]).distance(eye) <= within {
                    of_model[0].push(*i);
                }
            }
            continue;
        }
        // Where its trees change from the model to the crown: no nearer than the smallest
        // of them does, no farther than the largest, the scatter with both.
        let change = |scale: f32| shape.cap.min(shape.change * scale) as f64;
        let all_models =
            !shape.has_crown || farthest <= change(block.least) * (1.0 - SCATTER as f64 / 2.0);
        let all_crowns =
            shape.has_crown && nearest > change(block.scale) * (1.0 + SCATTER as f64 / 2.0);
        if farthest <= crown_end && (all_models || all_crowns) {
            of_model[all_crowns as usize].extend_from_slice(run);
            continue;
        }
        // A band's line crosses the block: its trees one by one.
        looked_at += run.len() as u32;
        for i in run {
            let d = foot([i.at[0], i.at[1], i.at[2]]).distance(eye);
            if d > crown_end {
                continue;
            }
            let as_crown =
                shape.has_crown && d > bands.change_within(shape.cap, shape.change, i) as f64;
            of_model[as_crown as usize].push(*i);
        }
    }
    looked_at
}

/// What putting a model of the list on the GPU needs, kept for models that come later (a
/// browser's, fetched behind the frames: WORLD.md 8, "The land in a browser").
struct Maker {
    layout: wgpu::PipelineLayout,
    growth_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    shader: wgpu::ShaderModule,
    color_format: wgpu::TextureFormat,
}

impl Maker {
    /// The pipeline of a model whose atlas is cut out or not, whose both sides show or not.
    fn pipeline(
        &self,
        device: &wgpu::Device,
        cutout: bool,
        two_sided: bool,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("land trees"),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: &self.shader,
                entry_point: Some("vs_tree"),
                compilation_options: Default::default(),
                buffers: &[
                    // A .gmm vertex; its bones (the last eight bytes) are not read.
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<gm_model::format::Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Snorm16x4, 1 => Snorm8x4, 2 => Unorm16x2
                        ],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_BYTES,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![3 => Float32x4, 4 => Snorm16x2],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: (!two_sided).then_some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(Depth::of_world().nearer()),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &self.shader,
                entry_point: Some(if cutout { "fs_tree_cut" } else { "fs_tree" }),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.color_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// A model's vertices and atlas on the GPU, its pipeline made where it is the first.
    fn put(
        &self,
        gpu: &Gpu,
        pipelines: &mut [Option<wgpu::RenderPipeline>; 4],
        model: &Model,
    ) -> Drawable {
        let which = model.cutout() as usize | (model.two_sided() as usize) << 1;
        if pipelines[which].is_none() {
            pipelines[which] = Some(self.pipeline(&gpu.device, model.cutout(), model.two_sided()));
        }
        let levels: Vec<(u32, u32, &[u8])> = model.mips().collect();
        let texture =
            Characters::upload_chain(gpu, model.tex_w, model.tex_h, &levels, model.texture_format);
        let growth = Growth {
            scale: [model.scale[0], model.scale[1], model.scale[2], 0.0],
        };
        let block = gpu.buffer(
            "land tree",
            wgpu::BufferUsages::UNIFORM,
            bytemuck::bytes_of(&growth),
        );
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("land tree"),
            layout: &self.growth_layout,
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
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: block.as_entire_binding(),
                },
            ],
        });
        Drawable {
            vertices: gpu.buffer(
                "land tree vertices",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&model.vertices),
            ),
            indices: gpu.buffer(
                "land tree indices",
                wgpu::BufferUsages::INDEX,
                bytemuck::cast_slice(&model.indices),
            ),
            index_count: model.indices.len() as u32,
            bind,
            pipeline: which,
            triangles: model.triangles() as u32,
        }
    }
}

/// A model of the list and its crown on the GPU, and what choosing a frame's trees needs of
/// them.
fn shaped(
    maker: &Maker,
    gpu: &Gpu,
    pipelines: &mut [Option<wgpu::RenderPipeline>; 4],
    bands: &Bands,
    tree: &Model,
    crown: Option<&Model>,
    giant: bool,
) -> (Kind, Shape) {
    let extent = Extent::of(tree);
    let shape = Shape {
        extent: crown.map_or(extent, |c| extent.with(Extent::of(c))),
        change: bands.heights * extent.up,
        has_crown: crown.is_some(),
        cap: if giant && bands.heights.is_finite() {
            f32::INFINITY
        } else {
            bands.model
        },
    };
    let kind = Kind {
        near: maker.put(gpu, pipelines, tree),
        crown: crown.map(|c| maker.put(gpu, pipelines, c)),
    };
    (kind, shape)
}

/// A scenery model from its file's bytes, checked to be scenery (said where it is not).
fn scenery_model(key: &str, bytes: &[u8]) -> Option<Model> {
    match Model::decode(bytes) {
        Ok(model) if model.is_scenery() => Some(model),
        Ok(_) => {
            log::warn!("land tree `{key}`: the file is not a scenery model");
            None
        }
        Err(e) => {
            log::warn!("land tree `{key}`: {e}");
            None
        }
    }
}

impl Trees {
    /// Whether each model of the land's list is drawn (the pack has it).
    pub fn drawable(&self) -> Vec<bool> {
        self.shapes.iter().map(Option::is_some).collect()
    }

    /// The models `keys` (the manifest's list) read from the pack's scenery (`file` gives
    /// a file of it by its name, `oak.gmm`) and put on the GPU, each with its crown where
    /// the pack has one. In a browser none is read here: each comes later (`came`).
    pub fn new(
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        block_layout: &wgpu::BindGroupLayout,
        keys: &[String],
        file: &dyn Fn(&str) -> Option<Vec<u8>>,
        bands: Bands,
    ) -> Trees {
        let device = &gpu.device;
        let growth_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("land tree"),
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
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("land trees"),
            bind_group_layouts: &[Some(block_layout), Some(&growth_layout)],
            immediate_size: 0,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("land tree atlas"),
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
        });
        let maker = Maker {
            layout,
            growth_layout,
            sampler,
            shader: shader.clone(),
            color_format,
        };
        let mut pipelines: [Option<wgpu::RenderPipeline>; 4] = [None, None, None, None];
        // A model of the pack by its key: read and checked to be scenery.
        let etc = gpu.wanted == gm_model::format::TextureFormat::Etc2Srgb;
        let read = |key: &str| -> Option<Model> {
            let bytes = etc
                .then(|| file(&format!("{key}.etc.gmm")))
                .flatten()
                .or_else(|| file(&format!("{key}.gmm")))?;
            scenery_model(key, &bytes)
        };
        let (kinds, shapes): (Vec<Option<Kind>>, Vec<Option<Shape>>) = keys
            .iter()
            .map(|key| {
                let Some(tree) = read(key) else {
                    if !cfg!(target_arch = "wasm32") {
                        log::warn!("land tree `{key}`: not in the pack; its trees are not drawn");
                    }
                    return (None, None);
                };
                // Its crown is the pack's `<key>_crown`; a model without one is its own.
                let crown = read(&format!("{key}_crown"));
                let (kind, shape) = shaped(
                    &maker,
                    gpu,
                    &mut pipelines,
                    &bands,
                    &tree,
                    crown.as_ref(),
                    key.ends_with("_giant"),
                );
                (Some(kind), Some(shape))
            })
            .unzip();
        log::info!(
            "land trees: {} of {} models from the pack, {} with a crown of their own; the model to {} units and to {} of its heights, its crown to {}",
            kinds.iter().flatten().count(),
            keys.len(),
            kinds.iter().flatten().filter(|k| k.crown.is_some()).count(),
            bands.model,
            bands.heights,
            bands.crown
        );
        let capacity = 1024;
        Trees {
            hidden: vec![false; keys.len()],
            maker,
            pipelines,
            taken: kinds.iter().map(|_| Default::default()).collect(),
            kinds,
            shapes,
            keys: keys.to_vec(),
            bands,
            instances: instance_buffer(device, capacity),
            capacity,
            staging: Vec::new(),
            uploaded: Vec::new(),
            looked_at: 0,
            runs: Vec::new(),
            seen: Seen::default(),
        }
    }

    /// A frame begins: nothing is taken yet.
    pub fn begin(&mut self) {
        for of_model in &mut self.taken {
            of_model.iter_mut().for_each(Vec::clear);
        }
        self.looked_at = 0;
    }

    /// The trees of `grove` this frame draws ([`pick`]).
    pub fn take(&mut self, grove: &Grove, anchor: [f64; 2], eye: DVec3, planes: &[DVec4; 6]) {
        self.looked_at += pick(
            grove,
            &self.shapes,
            &self.bands,
            (anchor, eye, planes),
            &mut self.taken,
        );
    }

    /// A run of grown things (`cover::Grown`) this frame draws as their whole model,
    /// where its box is in view: `anchor`, `eye` and `planes` as `take`'s.
    pub fn take_grown(&mut self, run: &super::cover::Grown, anchor: [f64; 2], planes: &[DVec4; 6]) {
        let Some(Some(shape)) = self.shapes.get(run.model as usize) else {
            return;
        };
        let e = shape.extent;
        let (aside, down, up) = (e.aside as f64 * 1.5, e.down as f64 * 1.5, e.up as f64 * 1.5);
        let low = DVec3::new(
            run.low[0] as f64 - anchor[0] - aside,
            run.low[1] as f64 - anchor[1] - aside,
            run.low[2] as f64 + down,
        );
        let high = DVec3::new(
            run.high[0] as f64 - anchor[0] + aside,
            run.high[1] as f64 - anchor[1] + aside,
            run.high[2] as f64 + up,
        );
        if in_view(planes, low, high) {
            self.taken[run.model as usize][0].extend_from_slice(&run.things);
        }
    }

    /// The models `keys` are not drawn from the land's instances: the client grows them.
    pub fn hide(&mut self, keys: &[String]) {
        for (k, kind) in self.kinds.iter_mut().enumerate() {
            if keys.iter().any(|key| self.keys.get(k) == Some(key)) {
                *kind = None;
                self.shapes[k] = None;
                self.hidden[k] = true;
            }
        }
    }

    /// The models of the list, by their keys.
    #[cfg(target_arch = "wasm32")]
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    /// A model of the list that came later (in a browser, fetched behind the frames), and
    /// its crown where the pack has one: drawn from the next frame on.
    #[cfg(target_arch = "wasm32")]
    pub fn came(&mut self, gpu: &Gpu, key: &str, tree: &[u8], crown: Option<&[u8]>) {
        let Some(k) = self.keys.iter().position(|kk| kk == key) else {
            return;
        };
        if self.hidden[k] || self.kinds[k].is_some() {
            return;
        }
        let Some(tree) = scenery_model(key, tree) else {
            return;
        };
        let crown = crown.and_then(|c| scenery_model(&format!("{key}_crown"), c));
        let (kind, shape) = shaped(
            &self.maker,
            gpu,
            &mut self.pipelines,
            &self.bands,
            &tree,
            crown.as_ref(),
            key.ends_with("_giant"),
        );
        self.kinds[k] = Some(kind);
        self.shapes[k] = Some(shape);
    }

    /// The frame's instances written to their buffer, a run a draw.
    pub fn finish(&mut self, gpu: &Gpu) {
        self.staging.clear();
        self.runs.clear();
        let mut seen = Seen {
            looked_at: self.looked_at,
            ..Seen::default()
        };
        for (k, of_model) in self.taken.iter().enumerate() {
            let Some(kind) = &self.kinds[k] else { continue };
            for (crown, trees) in of_model.iter().enumerate() {
                let drawable = match (crown, &kind.crown) {
                    (1, Some(crown)) => crown,
                    _ => &kind.near,
                };
                if trees.is_empty() {
                    continue;
                }
                self.runs.push(Run {
                    kind: k,
                    crown: crown == 1,
                    first: self.staging.len() as u32,
                    count: trees.len() as u32,
                });
                self.staging.extend_from_slice(trees);
                seen.draws += 1;
                seen.triangles += trees.len() as u32 * drawable.triangles;
                if crown == 1 {
                    seen.crowns += trees.len() as u32;
                } else {
                    seen.models += trees.len() as u32;
                }
            }
        }
        self.seen = seen;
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

    /// The frame's trees, after the ground and the solids; `land` is the land's block.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, land: &wgpu::BindGroup) {
        let mut bound = None;
        for run in &self.runs {
            let Some(kind) = &self.kinds[run.kind] else {
                continue;
            };
            let drawable = match (&kind.crown, run.crown) {
                (Some(crown), true) => crown,
                _ => &kind.near,
            };
            let Some(pipeline) = &self.pipelines[drawable.pipeline] else {
                continue;
            };
            if bound != Some(drawable.pipeline) {
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, land, &[]);
                bound = Some(drawable.pipeline);
            }
            pass.set_bind_group(1, &drawable.bind, &[]);
            pass.set_vertex_buffer(0, drawable.vertices.slice(..));
            // The run from its start: no first instance, which not every backend has.
            let (first, end) = (run.first as u64, (run.first + run.count) as u64);
            pass.set_vertex_buffer(
                1,
                self.instances
                    .slice(first * INSTANCE_BYTES..end * INSTANCE_BYTES),
            );
            pass.set_index_buffer(drawable.indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..drawable.index_count, 0, 0..run.count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_land::file::Instance as Placed;

    /// The bands the tests reckon with: 150 m and seven heights, 600 m.
    const BANDS: Bands = Bands {
        model: 4800.0,
        crown: 19_200.0,
        heights: 7.0,
    };

    #[test]
    fn a_tiles_trees_are_kept_by_model_and_by_block() {
        // A tile of 8,192 units at column 1, row -1: sixteen blocks of 2,048. Four trees:
        // two pines in the south-west block, a broadleaf there too, a pine in the
        // north-east block.
        let (corner, side) = ([8192i64, -8192i64], 8192u32);
        let at = |x: i32, y: i32, z: i32| [(8192 + x) * 4, (-8192 + y) * 4, z * 4 + 1];
        let placed = [
            Placed {
                model: 0,
                at: at(7000, 8000, 300),
                yaw: 900,
                scale: 2500,
            },
            Placed {
                model: 1,
                at: at(100, 200, 40),
                yaw: 0,
                scale: 2000,
            },
            Placed {
                model: 0,
                at: at(2000, 10, 50),
                yaw: 1800,
                scale: 1500,
            },
            Placed {
                model: 0,
                at: at(5, 2047, 60),
                yaw: 2700,
                scale: 2000,
            },
        ];
        let grove = Grove::of(corner, side, &placed, &[]);
        assert_eq!(grove.instances.len(), 4);
        // The pines' two blocks, then the broadleaf's: each a run of the instances.
        assert_eq!(
            grove
                .blocks
                .iter()
                .map(|b| (b.model, b.first, b.count))
                .collect::<Vec<_>>(),
            [(0, 0, 2), (0, 2, 1), (1, 3, 1)]
        );
        // A foot is where the file says, to the quarter unit, and the turn is its yaw's.
        let first = grove.instances[0];
        assert_eq!(first.at, [8192.0 + 5.0, -8192.0 + 2047.0, 60.25, 2.0]);
        assert_eq!(first.turn, [0, -32767]);
        assert_eq!(grove.instances[1].turn, [-32767, 0]);
        assert_eq!(grove.instances[2].at[3], 2.5);
        assert_eq!(grove.instances[2].turn, [0, 32767]);
        // A block holds what its trees' feet reach and their largest scale.
        let south_west = grove.blocks[0];
        assert_eq!(south_west.low, [8192.0 + 5.0, -8192.0 + 10.0, 50.25]);
        assert_eq!(south_west.high, [8192.0 + 2000.0, -8192.0 + 2047.0, 60.25]);
        assert_eq!(south_west.scale, 2.0);
        // The same trees given in another order are the same grove.
        let mut turned = placed;
        turned.reverse();
        assert_eq!(Grove::of(corner, side, &turned, &[]), grove);
        assert!(Grove::of(corner, side, &[], &[]).is_empty());
        // A tile smaller than a block is one block.
        let small = Grove::of(
            [0, 0],
            1024,
            &[Placed {
                model: 0,
                at: [4000, 4000, 0],
                yaw: 0,
                scale: 1000,
            }],
            &[],
        );
        assert_eq!(small.blocks.len(), 1);
    }

    /// A row of trees along x on one tile of 32,768 units (sixteen blocks across): one
    /// every 100 units from x = 50, at y = 500, their feet at z = 0, at scale 2.
    fn row(count: i32) -> Grove {
        let placed: Vec<Placed> = (0..count)
            .map(|k| Placed {
                model: 0,
                at: [(50 + k * 100) * 4, 500 * 4, 0],
                yaw: 0,
                scale: 2000,
            })
            .collect();
        Grove::of([0, 0], 32_768, &placed, &[])
    }

    /// An eye 100 units over the row's start, looking along `towards`.
    fn view(towards: glam::Vec3) -> (DVec3, [DVec4; 6]) {
        let eye = glam::Vec3::new(0.0, 500.0, 100.0);
        let vp = (glam::camera::rh::proj::directx::perspective(1.3, 16.0 / 9.0, 160_000.0, 4.0)
            * glam::camera::rh::view::look_to_mat4(eye, towards, glam::Vec3::Z))
        .as_dmat4();
        let (r0, r1, r2, r3) = (vp.row(0), vp.row(1), vp.row(2), vp.row(3));
        (
            eye.as_dvec3(),
            [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2],
        )
    }

    /// A pine 230 units tall as stored, with a crown of its own or without.
    fn pine(has_crown: bool) -> Shape {
        Shape {
            extent: Extent {
                aside: 60.0,
                down: 0.0,
                up: 230.0,
            },
            change: BANDS.heights * 230.0,
            has_crown,
            cap: BANDS.model,
        }
    }

    fn picked(shape: Option<Shape>, towards: glam::Vec3) -> (usize, usize, u32) {
        let (eye, planes) = view(towards);
        let mut taken = [[Vec::new(), Vec::new()]];
        let looked_at = pick(
            &row(327),
            &[shape],
            &BANDS,
            ([0.0, 0.0], eye, &planes),
            &mut taken,
        );
        (taken[0][0].len(), taken[0][1].len(), looked_at)
    }

    #[test]
    fn a_giant_keeps_its_model_past_the_band_s_end_to_seven_of_its_heights() {
        // A tree 1,200 units tall at scale 2 (600 as stored): seven of its heights are 8,400
        // units, past the band's 4,800. An ordinary model gives way to its crown at the band's
        // end, a giant's at seven of its heights (a twentieth either way from tree to tree).
        let tall = |cap: f32| Shape {
            extent: Extent {
                aside: 60.0,
                down: 0.0,
                up: 600.0,
            },
            change: BANDS.heights * 600.0,
            has_crown: true,
            cap,
        };
        let (ordinary, _, _) = picked(Some(tall(BANDS.model)), glam::Vec3::X);
        let (giant, _, _) = picked(Some(tall(f32::INFINITY)), glam::Vec3::X);
        assert!((44..=51).contains(&ordinary), "{ordinary}");
        assert!((78..=89).contains(&giant), "{giant}");
    }

    #[test]
    fn a_frames_trees_are_those_in_view_within_the_crowns_band_each_in_its_band() {
        // A model that is its own crown: every tree to the crown band's end (19,200 units:
        // the 192 whose feet stand within it) as the model; only the block the band's end
        // crosses is looked at tree by tree (its 21).
        assert_eq!(picked(Some(pine(false)), glam::Vec3::X), (192, 0, 21));
        // With a crown: the model to seven of the tree's heights (3,220 units at scale 2,
        // a twentieth either way from tree to tree), its crown from there on. The block
        // that line crosses is looked at too.
        let (models, crowns, looked_at) = picked(Some(pine(true)), glam::Vec3::X);
        assert!((31..=34).contains(&models), "{models}");
        assert_eq!((models + crowns, looked_at), (192, 42));
        // Looking the other way only the block the eye stands at the end of is in view
        // (its trees reach round the eye), whole; a model the pack lacks is not drawn.
        assert_eq!(picked(Some(pine(true)), -glam::Vec3::X), (20, 0, 0));
        assert_eq!(picked(None, glam::Vec3::X), (0, 0, 0));
        // An adapter that is a CPU: the model to 768 units whatever the tree's height,
        // its crown to 3,072.
        let (eye, planes) = view(glam::Vec3::X);
        let mut taken = [[Vec::new(), Vec::new()]];
        let shape = Shape {
            change: Bands::CPU.heights * 230.0,
            cap: Bands::CPU.model,
            ..pine(true)
        };
        pick(
            &row(327),
            &[Some(shape)],
            &Bands::CPU,
            ([0.0, 0.0], eye, &planes),
            &mut taken,
        );
        assert!(
            (7..=8).contains(&taken[0][0].len()),
            "{}",
            taken[0][0].len()
        );
        assert_eq!(taken[0][0].len() + taken[0][1].len(), 31);
    }

    #[test]
    fn the_change_to_a_crown_is_scattered_by_a_tenth_from_tree_to_tree() {
        let grove = row(200);
        let far: Vec<f32> = grove
            .instances
            .iter()
            .map(|i| BANDS.change(1610.0, i))
            .collect();
        // Seven heights of 230 at scale 2 are 3,220 units: each tree's own change is
        // within a twentieth of that, the same every time it is asked, and they differ.
        assert!(far.iter().all(|d| (3059.0..=3381.0).contains(d)), "{far:?}");
        assert_eq!(far[7], BANDS.change(1610.0, &grove.instances[7]));
        let (least, most) = far
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), d| (lo.min(*d), hi.max(*d)));
        assert!(most - least > 250.0, "{least} {most}");
        // A tall tree changes at the band's end and no further.
        let at_end = BANDS.change(100_000.0, &grove.instances[0]);
        assert!((4560.0..=5040.0).contains(&at_end), "{at_end}");
    }

    #[test]
    fn a_box_is_as_far_as_its_farthest_corner() {
        let (low, high) = (DVec3::new(0.0, 0.0, 0.0), DVec3::new(100.0, 100.0, 10.0));
        assert_eq!(reach(DVec3::new(-30.0, 50.0, 0.0), low, high), {
            DVec3::new(130.0, 50.0, 10.0).length()
        });
        assert_eq!(
            reach(DVec3::new(50.0, 50.0, 5.0), low, high),
            DVec3::new(50.0, 50.0, 5.0).length()
        );
    }

    /// WORLD.md 14, "Drawn near, drawn far": an instance with a reach of 100 m is drawn as
    /// its whole model within it and not at all past it, its crown never; one without
    /// keeps its model's bands.
    #[test]
    fn an_instance_with_a_reach_is_drawn_within_it_as_its_model_and_not_past_it() {
        // Two trees on the row's line, one 50 m from the eye and one 150 m, both with a
        // reach of 100 m, and a third at 150 m without one.
        let placed = [50, 150, 150].map(|m| Placed {
            model: 0,
            at: [m * 32 * 4, 500 * 4, 0],
            yaw: 0,
            scale: 2000,
        });
        let grove = Grove::of([0, 0], 32_768, &placed, &[100, 100, 0]);
        let (eye, planes) = view(glam::Vec3::X);
        let mut taken = [[Vec::new(), Vec::new()]];
        pick(
            &grove,
            &[Some(pine(true))],
            &BANDS,
            ([0.0, 0.0], eye, &planes),
            &mut taken,
        );
        let feet = |k: usize| taken[0][k].iter().map(|i| i.at[0]).collect::<Vec<_>>();
        // The near one as its model; of those at 150 m only the one without a reach, and
        // as its crown (past seven of its heights).
        assert_eq!(feet(0), [50.0 * 32.0]);
        assert_eq!(feet(1), [150.0 * 32.0]);
    }

    /// Review RV4, finding 1: a house as WORLD.md 14 has it, its model an instance with a
    /// reach of 256 m and its box a solid drawn only past 256 m at the same foot, is drawn
    /// at every distance as one of the two, on a GPU and on an adapter that is a CPU
    /// (whose model is cut to its crown band's 96 m: the box shows from there).
    #[test]
    fn a_house_is_drawn_at_every_distance_whatever_the_adapter() {
        use super::super::{FarSolid, shown_runs};
        let metres = 32.0;
        for (bands, adapter) in [(Bands::GPU, "a GPU"), (Bands::CPU, "a CPU")] {
            for m in [50.0f32, 90.0, 100.0, 150.0, 250.0, 260.0, 400.0] {
                let x = m * metres;
                let placed = [Placed {
                    model: 0,
                    at: [(x as i32) * 4, 500 * 4, 100 * 4],
                    yaw: 0,
                    scale: 1000,
                }];
                let grove = Grove::of([0, 0], 32_768, &placed, &[256]);
                let (eye, planes) = view(glam::Vec3::X);
                let mut taken = [[Vec::new(), Vec::new()]];
                pick(
                    &grove,
                    &[Some(pine(false))],
                    &bands,
                    ([0.0, 0.0], eye, &planes),
                    &mut taken,
                );
                let model = taken[0][0].len() + taken[0][1].len();
                let far = [FarSolid {
                    first: 0,
                    count: 36,
                    at: [x, 500.0, 100.0],
                    beyond: 256.0 * metres,
                    model: Some(0),
                }];
                let boxes = shown_runs(0, &far, eye, |_| bands.crown).len();
                assert_eq!(
                    model + boxes,
                    1,
                    "on {adapter}, {m} m off: the model {model} times, the box {boxes} times"
                );
                // With no model drawn (no trees, a model the pack lacks), the box always.
                assert_eq!(shown_runs(0, &far, eye, |_| 0.0).len(), 1);
            }
        }
    }
}
