//! The frames of a take as pictures: read and decoded one at a time as the time line comes to
//! them, the last few kept; and drawn beside the bodies over the bench's screen. (No video
//! library: a frame is a JPEG file, and the only new thing the bench links is its decoder.)

use std::collections::VecDeque;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use super::take;
use crate::render::Gpu;
use crate::ui::Rect;

/// So many frames are kept decoded: a scrub goes back and forth over the same few. (2 MB each
/// at 540 by 960.)
const KEPT: usize = 24;
/// The largest side of a frame, pixels.
const SIDE: usize = 4096;

/// A frame as it goes to the GPU: four bytes a pixel, sRGB.
pub struct Picture {
    pub size: (u32, u32),
    pub pixels: Vec<u8>,
}

/// A frame, or why it is none.
pub type Seen = Result<Arc<Picture>, String>;

#[derive(Default)]
pub struct Film {
    kept: VecDeque<(usize, Seen)>,
    /// Frames read and decoded, their milliseconds, and the longest one's.
    pub cost: (u32, f32, f32),
}

impl Film {
    /// A frame, from 0, of the take in the folder `dir`.
    pub fn at(&mut self, dir: &Path, frame: usize) -> Seen {
        if let Some(i) = self.kept.iter().position(|(f, _)| *f == frame)
            && let Some(kept) = self.kept.remove(i)
        {
            let seen = kept.1.clone();
            self.kept.push_back(kept);
            return seen;
        }
        let began = Instant::now();
        let seen = read(dir, frame).map(Arc::new);
        let took = began.elapsed().as_secs_f32() * 1e3;
        self.cost = (self.cost.0 + 1, self.cost.1 + took, self.cost.2.max(took));
        if self.kept.len() >= KEPT {
            self.kept.pop_front();
        }
        self.kept.push_back((frame, seen.clone()));
        seen
    }
}

fn read(dir: &Path, frame: usize) -> Result<Picture, String> {
    let path = take::file(dir, frame);
    let bad = |why: String| {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        format!("The frame {file} of this take cannot be shown: {why}")
    };
    let bytes = std::fs::read(&path).map_err(|e| bad(e.to_string()))?;
    let options = DecoderOptions::default()
        .set_max_width(SIDE)
        .set_max_height(SIDE)
        .jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    let pixels = decoder.decode().map_err(|e| bad(e.to_string()))?;
    let info = decoder.info().ok_or_else(|| bad("it has no size".into()))?;
    let size = (u32::from(info.width), u32::from(info.height));
    match pixels.len() == size.0 as usize * size.1 as usize * 4 && !pixels.is_empty() {
        true => Ok(Picture { size, pixels }),
        false => Err(bad("it is no colour picture".into())),
    }
}

const SHADER: &str = "
@group(0) @binding(0) var film: texture_2d<f32>;
@group(0) @binding(1) var smooth_: sampler;
struct Out { @builtin(position) at: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> Out {
    // One triangle over the whole viewport, which is the film's place on the screen.
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Out(vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}
@fragment fn fs_main(in: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(film, smooth_, in.uv).rgb, 1.0);
}";

/// The film on the GPU: one picture, that of the frame that is shown.
pub struct Screen {
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    shown: Option<Shown>,
}

struct Shown {
    picture: Arc<Picture>,
    texture: wgpu::Texture,
    group: wgpu::BindGroup,
}

impl Screen {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Screen {
        let shader = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("film"),
                source: wgpu::ShaderSource::Wgsl(SHADER.into()),
            });
        let pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("film"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                multiview_mask: None,
                cache: None,
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("film"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Screen {
            pipeline,
            sampler,
            shown: None,
        }
    }

    /// The picture on the GPU: nothing is sent while it is the one that is there.
    fn put(&mut self, gpu: &Gpu, picture: &Arc<Picture>) {
        if (self.shown.as_ref()).is_some_and(|s| Arc::ptr_eq(&s.picture, picture)) {
            return;
        }
        let extent = wgpu::Extent3d {
            width: picture.size.0,
            height: picture.size.1,
            depth_or_array_layers: 1,
        };
        let same = self.shown.take().filter(|s| s.texture.size() == extent);
        let (texture, group) = match same {
            Some(s) => (s.texture, s.group),
            None => self.place(gpu, extent),
        };
        gpu.queue.write_texture(
            texture.as_image_copy(),
            &picture.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(picture.size.0 * 4),
                rows_per_image: None,
            },
            extent,
        );
        self.shown = Some(Shown {
            picture: picture.clone(),
            texture,
            group,
        });
    }

    fn place(&self, gpu: &Gpu, size: wgpu::Extent3d) -> (wgpu::Texture, wgpu::BindGroup) {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("film"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("film"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        (texture, group)
    }

    /// The picture drawn into `at`, pixels of `target`, over what is there.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        picture: &Arc<Picture>,
        at: Rect,
    ) {
        self.put(gpu, picture);
        let Some(shown) = &self.shown else { return };
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("film"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &shown.group, &[]);
            pass.set_viewport(at.x, at.y, at.w, at.h, 0.0, 1.0);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}
