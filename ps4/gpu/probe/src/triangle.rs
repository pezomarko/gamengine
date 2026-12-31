//! Step B: a wgpu triangle on the TV. wgpu 30's Vulkan backend on ps4-kit's RADV (the patched
//! wgpu-hal takes the kit's `vkGetInstanceProcAddr` and makes its headless surface from a DRM
//! handle pair), presenting through the kit's swapchain on VideoOut. One presented frame, drawn
//! with the triangle unturned, is copied back and saved as `triangle.ppm`; the PC draws the same
//! frame offscreen (`probe-host`) for the comparison.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::{Cfg, DIR, say};

const SHADER: &str = r#"
struct U { angle: f32, aspect: f32, pad0: f32, pad1: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
    var p = array<vec2<f32>, 3>(vec2(0.0, 0.7), vec2(-0.6062, -0.35), vec2(0.6062, -0.35));
    var c = array<vec3<f32>, 3>(vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0));
    let s = sin(u.angle);
    let k = cos(u.angle);
    let q = p[i];
    var o: VsOut;
    o.pos = vec4((q.x * k - q.y * s) / u.aspect, q.x * s + q.y * k, 0.0, 1.0);
    o.color = c[i];
    return o;
}

@fragment
fn fs(v: VsOut) -> @location(0) vec4<f32> {
    return vec4(v.color, 1.0);
}
"#;

/// The clear colour (linear; drawn into an sRGB view).
pub const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.02,
    g: 0.02,
    b: 0.08,
    a: 1.0,
};

/// What draws the triangle into a colour target of one format.
pub struct Scene {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

impl Scene {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Scene {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("triangle"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("triangle"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("triangle"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("triangle"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Scene {
            pipeline,
            uniform,
            bind,
        }
    }

    /// One frame into `view`: the triangle turned by `angle` radians.
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        angle: f32,
        aspect: f32,
    ) {
        let u = [angle, aspect, 0.0, 0.0];
        let bytes: Vec<u8> = u.iter().flat_map(|f| f.to_le_bytes()).collect();
        queue.write_buffer(&self.uniform, 0, &bytes);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("triangle"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// A texture's pixels copied into a buffer the CPU reads (rows padded to wgpu's alignment).
pub struct Readback {
    pub buffer: wgpu::Buffer,
    pub bytes_per_row: u32,
    pub width: u32,
    pub height: u32,
}

impl Readback {
    pub fn copy(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
    ) -> Readback {
        let (width, height) = (texture.width(), texture.height());
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let bytes_per_row = (width * 4).div_ceil(align) * align;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(bytes_per_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        Readback {
            buffer,
            bytes_per_row,
            width,
            height,
        }
    }

    /// Waits for the copy and writes a binary PPM; `bgra` swaps the channels back to RGB.
    /// Returns a summary (a few pixels and a checksum) for the results file.
    pub fn save(&self, device: &wgpu::Device, bgra: bool, path: &str) -> Result<String, String> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.buffer.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = tx.send(r);
        });
        gpu_wait(device, "the copy of the saved frame")?;
        rx.recv_timeout(WAIT)
            .map_err(|e| format!("map: {e}"))?
            .map_err(|e| format!("map: {e}"))?;
        let (w, h) = (self.width, self.height);
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        let mut sum: u64 = 0;
        let at = |x: u32, y: u32, data: &[u8]| -> [u8; 3] {
            let i = (y * self.bytes_per_row + x * 4) as usize;
            let p = &data[i..i + 4];
            if bgra {
                [p[2], p[1], p[0]]
            } else {
                [p[0], p[1], p[2]]
            }
        };
        let probes;
        {
            let data = self
                .buffer
                .get_mapped_range(..)
                .map_err(|e| format!("map range: {e}"))?;
            for y in 0..h {
                for x in 0..w {
                    let px = at(x, y, &data);
                    sum = sum.wrapping_mul(31).wrapping_add(
                        u64::from(px[0]) << 16 | u64::from(px[1]) << 8 | u64::from(px[2]),
                    );
                    out.extend_from_slice(&px);
                }
            }
            probes = [(w / 2, h / 2), (w / 2, h / 5), (8, 8), (w - 8, h - 8)]
                .iter()
                .map(|&(x, y)| {
                    let p = at(x, y, &data);
                    format!("({x},{y})=#{:02x}{:02x}{:02x}", p[0], p[1], p[2])
                })
                .collect::<Vec<_>>()
                .join(" ");
        }
        self.buffer.unmap();
        std::fs::write(path, &out).map_err(|e| format!("write {path}: {e}"))?;
        Ok(format!("{w}x{h}, pixels {probes}, hash {sum:016x}"))
    }
}

/// The longest the probe waits for the GPU at one time.
const WAIT: Duration = Duration::from_secs(10);

/// Waits for the GPU's work so far, at most `WAIT`, saying first what for.
pub fn gpu_wait(device: &wgpu::Device, what: &str) -> Result<(), String> {
    say(&format!(
        "INFO waiting for the GPU ({what}), {} s at most",
        WAIT.as_secs()
    ));
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: Some(WAIT),
        })
        .map(|_| ())
        .map_err(|e| format!("waiting for the GPU ({what}): {e}"))
}

/// The adapter's facts that matter for the client's renderer.
pub fn describe(adapter: &wgpu::Adapter) {
    let info = adapter.get_info();
    say(&format!(
        "INFO adapter: {} ({:?}, {:?}), driver {} / {}, vendor {:#x} device {:#x}",
        info.name,
        info.backend,
        info.device_type,
        info.driver,
        info.driver_info,
        info.vendor,
        info.device
    ));
    let f = adapter.features();
    say(&format!("INFO adapter features: {f:?}"));
    let d = adapter.get_downlevel_capabilities();
    say(&format!(
        "INFO adapter downlevel: flags {:?}, shader model {:?}",
        d.flags, d.shader_model
    ));
    let l = adapter.limits();
    say(&format!(
        "INFO adapter limits: texture 2D {}, array layers {}, bind groups {}, uniform buffer {}, storage buffer {}, color attachments {}",
        l.max_texture_dimension_2d,
        l.max_texture_array_layers,
        l.max_bind_groups,
        l.max_uniform_buffer_binding_size,
        l.max_storage_buffer_binding_size,
        l.max_color_attachments
    ));
}

/// The device the client asks for (gm-client's render.rs `Gpu::request`): the downlevel limits
/// at the adapter's resolution, BC compression where there is some.
pub fn device(adapter: &wgpu::Adapter) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let mut features = wgpu::Features::empty();
    if adapter
        .features()
        .contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
    {
        features |= wgpu::Features::TEXTURE_COMPRESSION_BC;
    }
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("gm-gpu-probe"),
        required_features: features,
        required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
    }))
    .map_err(|e| format!("request_device: {e}"))?;
    device.on_uncaptured_error(Arc::new(|e| say(&format!("FAIL wgpu error: {e}"))));
    device.set_device_lost_callback(|reason, msg| {
        say(&format!("FAIL device lost: {reason:?}: {msg}"))
    });
    Ok((device, queue))
}

pub fn run(cfg: &Cfg) -> Result<(), String> {
    say("INFO triangle: wgpu::Instance::new");
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    // The console's screen, as the patched wgpu-hal knows it: a DRM display and plane.
    let display =
        raw_window_handle::RawDisplayHandle::Drm(raw_window_handle::DrmDisplayHandle::new(-1));
    let window =
        raw_window_handle::RawWindowHandle::Drm(raw_window_handle::DrmWindowHandle::new(0));
    say("INFO triangle: create_surface (headless, VideoOut)");
    let surface = unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(display),
            raw_window_handle: window,
        })
    }
    .map_err(|e| format!("create_surface: {e}"))?;
    say("INFO triangle: request_adapter");
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
        ..Default::default()
    }))
    .map_err(|e| format!("request_adapter: {e}"))?;
    describe(&adapter);
    say("INFO triangle: request_device");
    let (device, queue) = device(&adapter)?;
    say("PASS triangle.device: made with the downlevel limits");

    let caps = surface.get_capabilities(&adapter);
    say(&format!(
        "INFO surface caps: formats {:?}, present modes {:?}, alpha {:?}, usages {:?}",
        caps.formats, caps.present_modes, caps.alpha_modes, caps.usages
    ));
    let mut config = surface
        .get_default_config(&adapter, 1920, 1080)
        .ok_or("surface not supported by the adapter")?;
    // As the client does (app/window.rs): an sRGB format, or the sRGB view of the first one.
    let view_format = match caps.formats.iter().copied().find(|f| f.is_srgb()) {
        Some(format) => {
            config.format = format;
            format
        }
        None => {
            config.format = caps.formats[0];
            let srgb = config.format.add_srgb_suffix();
            if srgb != config.format {
                config.view_formats.push(srgb);
            }
            srgb
        }
    };
    config.present_mode = match cfg.present.as_str() {
        "mailbox" => wgpu::PresentMode::Mailbox,
        "immediate" => wgpu::PresentMode::Immediate,
        _ => wgpu::PresentMode::Fifo,
    };
    if caps.usages.contains(wgpu::TextureUsages::COPY_SRC) {
        config.usage |= wgpu::TextureUsages::COPY_SRC;
    }
    config.desired_maximum_frame_latency = 2;
    say("INFO triangle: configure");
    surface.configure(&device, &config);
    say(&format!(
        "PASS triangle.surface: {}x{} {:?} drawn as {:?}, {:?}, usage {:?}",
        config.width, config.height, config.format, view_format, config.present_mode, config.usage
    ));

    say("INFO triangle: pipeline (shaders compiled by the driver)");
    let scene = Scene::new(&device, view_format);
    say("INFO triangle: frames start");
    let aspect = config.width as f32 / config.height as f32;
    let bgra = matches!(
        config.format,
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
    );
    let start = Instant::now();
    let seconds = Duration::from_secs_f32(cfg.triangle_seconds.max(1.0));
    let mut frames: u32 = 0;
    let mut longest = Duration::ZERO;
    let mut last = Instant::now();
    let mut not_ready = 0u32;
    let mut saved = false;
    while start.elapsed() < seconds {
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            other => {
                not_ready += 1;
                if not_ready <= 5 {
                    say(&format!("INFO triangle: get_current_texture: {other:?}"));
                }
                if not_ready > 100 {
                    return Err(format!("no surface texture 100 times (last {other:?})"));
                }
                continue;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(view_format),
            ..Default::default()
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame"),
        });
        // The saved frame is unturned (the PC draws the same one); the others turn.
        let save = !saved && frames == cfg.triangle_save_frame;
        let angle = if save {
            0.0
        } else {
            start.elapsed().as_secs_f32() * 1.5
        };
        scene.draw(&queue, &mut encoder, &view, angle, aspect);
        let readback = (save && config.usage.contains(wgpu::TextureUsages::COPY_SRC))
            .then(|| Readback::copy(&device, &mut encoder, &frame.texture));
        queue.submit([encoder.finish()]);
        queue.present(frame);
        if let Some(r) = readback {
            saved = true;
            match r.save(&device, bgra, &format!("{DIR}/triangle.ppm")) {
                Ok(s) => say(&format!(
                    "PASS triangle.saved: frame {frames} in {DIR}/triangle.ppm, {s}"
                )),
                Err(e) => say(&format!("FAIL triangle.saved: {e}")),
            }
        }
        frames += 1;
        let now = Instant::now();
        if frames > 1 {
            longest = longest.max(now - last);
        }
        last = now;
        if frames == 1 || frames.is_multiple_of(120) {
            say(&format!("INFO triangle: {frames} frames presented"));
        }
    }
    gpu_wait(&device, "the last frames")?;
    let secs = start.elapsed().as_secs_f64();
    say(&format!(
        "PASS triangle.frames: {frames} presented in {secs:.1} s ({:.1} a second), longest {:.1} ms, {not_ready} not ready",
        f64::from(frames) / secs,
        longest.as_secs_f64() * 1000.0
    ));
    if !saved {
        say(
            "INFO triangle.saved: no frame saved (the surface cannot be copied from, or too few frames)",
        );
    }
    Ok(())
}
