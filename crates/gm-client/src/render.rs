//! wgpu device setup and the renderer: the world in one draw call with PVS-culled indices,
//! entity boxes in one more, and one per character (`characters`).

use glam::{Mat4, Vec3};
use gm_model::format::TextureFormat;

use crate::Error;
use crate::characters::{CharacterDraw, Characters};
use crate::hud::Hud;
use crate::world::{FaceRange, Surface, TEXTURE_SIZE, Vertex, WorldMesh};

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const FOV_Y_DEG: f32 = 75.0;
pub(crate) const NEAR: f32 = 4.0;
const FAR: f32 = 8192.0;

/// Which way the depth runs and where the far plane stands: the world's own (WORLD.md 8,
/// LOOK.md 14.8). A map is what it was: near at 0, far at 1, 8,192 units off. Land is
/// drawn with the range reversed, near at 1 and far at 0, where a 32-bit float keeps two
/// faces a hand apart at 5 km, and with a far plane of its own (`land::FAR` on a GPU).
/// Every pipeline that writes or tests the depth of a frame asks this, and so do the
/// clears and the projection: one renderer, one way, in the browser builds too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Depth {
    #[default]
    Map,
    Land,
}

static LAND_FAR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

impl Depth {
    /// The depth of the world this client draws: land's once `--land` (a page's `land`)
    /// opened one.
    pub fn of_world() -> Depth {
        if LAND_FAR.load(std::sync::atomic::Ordering::Relaxed) == 0 {
            Depth::Map
        } else {
            Depth::Land
        }
    }

    /// The world is land from here on, drawn as far as `far` units: said before the
    /// renderer is made, as `--air` is.
    pub fn land(far: f32) {
        LAND_FAR.store(
            far.max(NEAR * 2.0).to_bits(),
            std::sync::atomic::Ordering::Relaxed,
        );
    }

    /// The world is a map again, as at the start: said when a zone on a map is entered
    /// from one on land, before the renderer is told (`Renderer::set_depth`).
    pub fn map() {
        LAND_FAR.store(0, std::sync::atomic::Ordering::Relaxed);
    }

    /// What passes the test in front of what is there.
    pub const fn nearer(self) -> wgpu::CompareFunction {
        match self {
            Depth::Map => wgpu::CompareFunction::Less,
            Depth::Land => wgpu::CompareFunction::Greater,
        }
    }

    /// The same, and what lies at the very depth that is there (the effects on a floor).
    pub const fn nearer_or_same(self) -> wgpu::CompareFunction {
        match self {
            Depth::Map => wgpu::CompareFunction::LessEqual,
            Depth::Land => wgpu::CompareFunction::GreaterEqual,
        }
    }

    /// The depth of a frame nothing is drawn on yet: the far plane's.
    pub const fn clear(self) -> f32 {
        match self {
            Depth::Map => 1.0,
            Depth::Land => 0.0,
        }
    }

    /// How far the world is drawn, units.
    pub fn far(self) -> f32 {
        match self {
            Depth::Map => FAR,
            Depth::Land => f32::from_bits(LAND_FAR.load(std::sync::atomic::Ordering::Relaxed)),
        }
    }

    /// The projection of a view `fov` radians high: a right-handed one into wgpu's clip
    /// space, the depth 0 to 1 from near to far, or from far to near on land.
    fn projection(self, fov: f32, aspect: f32) -> Mat4 {
        match self {
            Depth::Map => glam::camera::rh::proj::directx::perspective(fov, aspect, NEAR, FAR),
            // The same matrix with its two planes changed over: the near one comes out at 1.
            Depth::Land => reversed(fov, aspect, self.far()),
        }
    }
}

/// A projection whose depth runs from 1 at the near plane to 0 at `far`: the usual matrix
/// with its two planes changed over.
fn reversed(fov: f32, aspect: f32, far: f32) -> Mat4 {
    glam::camera::rh::proj::directx::perspective(fov, aspect, far, NEAR)
}
/// The world's textures' anisotropy on a GPU.
pub(crate) const ANISOTROPY: u16 = 8;

pub struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub info: wgpu::AdapterInfo,
    /// BC texture compression is available: BC1 atlases upload as they are (MODELS.md 8).
    pub bc: bool,
    /// ETC2 texture compression is available: ETC2 atlases upload as they are.
    pub etc2: bool,
    /// The atlas encoding this client fetches (MODELS.md 5.2): BC1 where the GPU samples
    /// it, ETC2 where only ETC2 is sampled (nearly every phone), BC1 decoded on the CPU
    /// where neither is. `--texture-format` overrides it for the fitting room and the gates.
    pub wanted: TextureFormat,
}

/// What `--texture-format` asks for (BUILDING.md): the path a GPU would choose on its own,
/// or one of the three forced, so that each is seen on one machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextureChoice {
    #[default]
    Auto,
    /// BC1 fetched; uploaded as BC1 where the GPU has BC, decoded otherwise.
    Bc1,
    /// ETC2 fetched; uploaded as ETC2 where the GPU has ETC2, decoded otherwise.
    Etc2,
    /// BC1 fetched and decoded on the CPU, as a GPU with neither does.
    Rgba,
}

impl TextureChoice {
    pub fn parse(s: &str) -> Option<TextureChoice> {
        match s {
            "auto" => Some(TextureChoice::Auto),
            "bc1" => Some(TextureChoice::Bc1),
            "etc2" => Some(TextureChoice::Etc2),
            "rgba" => Some(TextureChoice::Rgba),
            _ => None,
        }
    }
}

/// The longest the client waits for the GPU to finish what it was given (a picture read back, a
/// headless frame): a GPU that takes longer has hung, and the run ends in words instead of
/// waiting for ever (the PS4's rule for unattended runs, docs/PS4.md 9; no frame of a gate's
/// software GPU comes near it).
pub const GPU_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

impl Gpu {
    /// Wait for everything submitted so far, `GPU_WAIT` at most.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wait(&self) -> Result<(), String> {
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(GPU_WAIT),
            })
            .map(drop)
            .map_err(|e| format!("the GPU did not finish in {} s: {e}", GPU_WAIT.as_secs()))
    }

    /// Whether a chain in `format` goes up as it is (or is decoded on the CPU first).
    pub fn uploads(&self, format: TextureFormat) -> bool {
        match format {
            TextureFormat::Bc1Srgb => self.bc,
            TextureFormat::Etc2Srgb => self.etc2,
        }
    }

    /// Blocking, for programs with a thread to block (everything but a browser).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        software: bool,
        choice: TextureChoice,
    ) -> Result<Gpu, Error> {
        pollster::block_on(Gpu::request(instance, surface, software, choice))
    }

    pub async fn request(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        software: bool,
        choice: TextureChoice,
    ) -> Result<Gpu, Error> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::from_env()
                    .unwrap_or(wgpu::PowerPreference::HighPerformance),
                force_fallback_adapter: software,
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .map_err(|e| {
                format!("no compatible GPU adapter (is a Vulkan driver installed?): {e}")
            })?;
        let info = adapter.get_info();
        log::info!(
            "adapter: {} ({:?}, {:?}, driver {} {})",
            info.name,
            info.backend,
            info.device_type,
            info.driver,
            info.driver_info
        );
        let has_bc = adapter
            .features()
            .contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let has_etc2 = adapter
            .features()
            .contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2);
        // What is uploaded as it is, and what is fetched (MODELS.md 5.2 and 8): the GPU's
        // own formats, unless the flag forces one path.
        let (bc, etc2, wanted) = match choice {
            TextureChoice::Auto => (
                has_bc,
                has_etc2,
                if has_bc || !has_etc2 {
                    TextureFormat::Bc1Srgb
                } else {
                    TextureFormat::Etc2Srgb
                },
            ),
            TextureChoice::Bc1 => (has_bc, false, TextureFormat::Bc1Srgb),
            TextureChoice::Etc2 => (false, has_etc2, TextureFormat::Etc2Srgb),
            TextureChoice::Rgba => (false, false, TextureFormat::Bc1Srgb),
        };
        log::info!(
            "texture compression: BC {} ETC2 {}; atlases fetched as {}, uploaded {}",
            if has_bc { "yes" } else { "no" },
            if has_etc2 { "yes" } else { "no" },
            wanted.name(),
            match (bc, etc2) {
                (true, _) if wanted == TextureFormat::Bc1Srgb => "as BC1",
                (_, true) if wanted == TextureFormat::Etc2Srgb => "as ETC2",
                _ => "decoded on the CPU",
            }
        );
        // The renderer stays inside the downlevel limits (PLAN.md 11.2); WebGL2 has a
        // smaller set of its own (no storage buffers, no compute), and asking it for more
        // fails the request.
        let limits = if info.backend == wgpu::Backend::Gl {
            wgpu::Limits::downlevel_webgl2_defaults()
        } else {
            wgpu::Limits::downlevel_defaults()
        }
        .using_resolution(adapter.limits());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("gm-client"),
                required_features: {
                    let mut f = wgpu::Features::empty();
                    if bc {
                        f |= wgpu::Features::TEXTURE_COMPRESSION_BC;
                    }
                    if etc2 {
                        f |= wgpu::Features::TEXTURE_COMPRESSION_ETC2;
                    }
                    f
                },
                required_limits: limits,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await
            .map_err(|e| format!("device creation failed: {e}"))?;
        Ok(Gpu {
            adapter,
            device,
            queue,
            info,
            bc,
            etc2,
            wanted,
        })
    }
}

/// The block every pass that draws into the world shares (`globals.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    /// x = lightmap scale, y = fog density per unit, z = 1 when the map draws a sky, w = 1
    /// for a piece standing on a land.
    params: [f32; 4],
    eye: [f32; 4],
    fog_color: [f32; 4],
    /// xyz towards the sun; w = 1 when the map has one.
    sun_dir: [f32; 4],
    sun_color: [f32; 4],
    sky_zenith: [f32; 4],
    sky_horizon: [f32; 4],
    key_dir: [f32; 4],
    key_color: [f32; 4],
    fill_color: [f32; 4],
    /// rgb, and its exponent in w (0: no rim).
    rim: [f32; 4],
}

/// The text every world shader starts with: the block above and the fog.
pub const GLOBALS_WGSL: &str = include_str!(concat!(env!("OUT_DIR"), "/globals.wgsl"));

/// How the world's air is worked out (LOOK.md 14.6): at every pixel, or at every vertex.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AirChoice {
    /// By pixel on a GPU, by vertex on a CPU adapter.
    #[default]
    Auto,
    Full,
    Plain,
}

static AIR_CHOICE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

impl AirChoice {
    pub fn parse(s: &str) -> Option<AirChoice> {
        match s {
            "auto" => Some(AirChoice::Auto),
            "full" => Some(AirChoice::Full),
            "plain" => Some(AirChoice::Plain),
            _ => None,
        }
    }

    /// `--air` (and the page's `air`): the choice for every renderer made after it.
    pub fn force(self) {
        AIR_CHOICE.store(self as u8, std::sync::atomic::Ordering::Relaxed);
    }

    fn forced() -> AirChoice {
        match AIR_CHOICE.load(std::sync::atomic::Ordering::Relaxed) {
            1 => AirChoice::Full,
            2 => AirChoice::Plain,
            _ => AirChoice::Auto,
        }
    }

    /// Whether the air is the plain one on this adapter.
    pub fn plain(cpu_adapter: bool) -> bool {
        match AirChoice::forced() {
            AirChoice::Auto => cpu_adapter,
            AirChoice::Full => false,
            AirChoice::Plain => true,
        }
    }
}

/// An sRGB colour (0 to 1 a channel) as the shaders reckon with it.
fn linear(srgb: [f32; 3]) -> [f32; 3] {
    srgb.map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// What a frame is before anything is drawn on it: near black, and under a sky the sky's
/// middle. A sky is many faces, and a software GPU leaves a pixel open here and there where
/// one's edge meets another's middle: a black spark as the camera moves.
fn clear_of(air: &Air) -> wgpu::Color {
    let [r, g, b] = air.sky.map_or([0.02, 0.02, 0.03], |(zenith, horizon)| {
        // Blended as the sky's own shader does it (LOOK.md 14.3).
        [0, 1, 2].map(|i| ((zenith[i].sqrt() + horizon[i].sqrt()) * 0.5).powi(2))
    });
    wgpu::Color {
        r: r as f64,
        g: g as f64,
        b: b as f64,
        a: 1.0,
    }
}

/// A map's air as the renderer draws it (LOOK.md 14), colours linear. Public and plain,
/// so that whoever knows more than the map (the fog of the room the eye is in) may change
/// it between frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// Fog per world unit (0: none) and its colour.
    pub fog_density: f32,
    pub fog_color: [f32; 3],
    /// The sky straight up and at the horizon; `None` draws sky faces by their texture.
    pub sky: Option<([f32; 3], [f32; 3])>,
    /// The unit vector towards the sun and its colour.
    pub sun: Option<(Vec3, [f32; 3])>,
}

/// How long the air takes to become a room's, about: its time constant, in seconds.
const ROOM_AIR_SECONDS: f32 = 0.25;

/// The fog an eye should see: the first room's with fog of its own that it is in, or the
/// map's. Density per unit and linear colour.
fn fog_at_eye(map: &Air, rooms: &[gm_bsp::RoomFog], eye: Vec3) -> (f32, [f32; 3]) {
    match rooms.iter().find(|r| r.contains(eye)) {
        Some(room) => (room.fog.density, linear(room.fog.color)),
        None => (map.fog_density, map.fog_color),
    }
}

impl Air {
    /// No sky, no sun, no fog: a map that says nothing is drawn as maps always were.
    pub const NONE: Air = Air {
        fog_density: 0.0,
        fog_color: [0.0; 3],
        sky: None,
        sun: None,
    };

    pub fn of(a: &gm_bsp::Atmosphere) -> Air {
        Air {
            fog_density: a.fog.map_or(0.0, |f| f.density),
            fog_color: a.fog.map_or([0.0; 3], |f| linear(f.color)),
            sky: a.sky.map(|s| (linear(s.zenith), linear(s.horizon))),
            sun: a.sun.map(|s| (s.towards, linear(s.color))),
        }
    }
}

/// The light on bodies in one pass (the character shader): where the key comes from and
/// its colour, the colour of the side it does not reach, and a rim (rgb and its exponent;
/// an exponent of 0 is no rim). The world's is the map's ([`BodyLight::of`]); the
/// paperdoll's is `Renderer::doll_light`, whoever draws a doll's to set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyLight {
    pub key_dir: Vec3,
    pub key_color: [f32; 3],
    pub fill_color: [f32; 3],
    pub rim: [f32; 4],
}

impl BodyLight {
    /// The key every body had before maps had air: high, a little to the front and left.
    pub const PLAIN: BodyLight = BodyLight {
        key_dir: Vec3::new(0.35, 0.25, 0.9),
        key_color: [1.0; 3],
        fill_color: [1.0; 3],
        rim: [0.0; 4],
    };

    /// The bodies' light under a map's air: the key from where the baked sun is (never
    /// lower than half way up: a body lit from the horizon is a black shape from the other
    /// side), and under a sky the unlit side tinted a little by it. The key's own colour
    /// stays white: the baked light at the body's feet already has the sun's.
    pub fn of(air: &Air) -> BodyLight {
        let mut light = BodyLight::PLAIN;
        if let Some((towards, _)) = air.sun {
            let lifted = Vec3::new(towards.x, towards.y, towards.z.max(0.5));
            light.key_dir = lifted.normalize_or(BodyLight::PLAIN.key_dir);
        }
        if let Some((zenith, _)) = air.sky {
            // The hue as the eye sees it (the square root, nearly), not as light adds up:
            // a blue sky's red is a twentieth of its blue in light and a third to the eye.
            let seen = zenith.map(f32::sqrt);
            let top = seen.iter().cloned().fold(1e-3, f32::max);
            light.fill_color = seen.map(|c| 1.0 + (c / top - 1.0) * SKY_FILL);
        }
        light
    }
}

/// How far the unlit side of a body takes the sky's hue.
const SKY_FILL: f32 = 0.2;

/// Where a view-projection's eye is: the point its clip space's `(0, 0, 1, 0)` comes from.
/// (The origin for a projection without one, an orthographic's.)
pub(crate) fn eye_of(view_proj: Mat4) -> Vec3 {
    let e = view_proj.inverse() * glam::Vec4::new(0.0, 0.0, 1.0, 0.0);
    if e.w.abs() > 1e-9 && e.is_finite() {
        e.truncate() / e.w
    } else {
        Vec3::ZERO
    }
}

impl Globals {
    fn new(view_proj: Mat4, lightmap_scale: f32, air: &Air, body: &BodyLight) -> Globals {
        let v4 = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        let eye = eye_of(view_proj);
        let (zenith, horizon) = air.sky.unwrap_or(([0.0; 3], [0.0; 3]));
        let (sun_dir, sun_color) = air.sun.unwrap_or((Vec3::Z, [0.0; 3]));
        let key = body.key_dir.normalize_or(Vec3::Z);
        Globals {
            view_proj: view_proj.to_cols_array_2d(),
            params: [
                lightmap_scale,
                air.fog_density,
                air.sky.is_some() as u32 as f32,
                0.0,
            ],
            eye: [eye.x, eye.y, eye.z, 1.0],
            fog_color: v4(air.fog_color, 1.0),
            sun_dir: [
                sun_dir.x,
                sun_dir.y,
                sun_dir.z,
                air.sun.is_some() as u32 as f32,
            ],
            sun_color: v4(sun_color, 1.0),
            // The shader blends the sky's two colours as the screen stores them (their
            // square roots, nearly): half way between a blue and a warm white is then a
            // pale blue, as a painter mixes them, and not the mauve their light adds up to.
            sky_zenith: v4(zenith.map(f32::sqrt), 1.0),
            sky_horizon: v4(horizon.map(f32::sqrt), 1.0),
            key_dir: [key.x, key.y, key.z, 0.0],
            key_color: v4(body.key_color, 1.0),
            fill_color: v4(body.fill_color, 1.0),
            rim: body.rim,
        }
    }
}

/// View-projection for a Quake-convention camera (Z up, yaw counter-clockwise from +X, positive
/// pitch looks down), producing wgpu clip space.
impl Gpu {
    /// A buffer filled from `contents` through the queue, never mapped at creation: Chrome's
    /// software WebGPU (the CPU adapter the browser gates run on, 2026-10-15) refuses
    /// `mappedAtCreation` above a few tens of kilobytes ("too large for the implementation"),
    /// and a model's vertices are more. The copy costs nothing a frame later.
    pub fn buffer(&self, label: &str, usage: wgpu::BufferUsages, contents: &[u8]) -> wgpu::Buffer {
        // A copy through the queue is four-byte aligned (COPY_BUFFER_ALIGNMENT): an odd run of
        // 16-bit indices is padded with zeros nobody indexes.
        let size = (contents.len() as u64).next_multiple_of(4);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if contents.len() as u64 == size {
            self.queue.write_buffer(&buffer, 0, contents);
        } else {
            let mut padded = contents.to_vec();
            padded.resize(size as usize, 0);
            self.queue.write_buffer(&buffer, 0, &padded);
        }
        buffer
    }
}

pub fn view_proj(eye: Vec3, yaw_deg: f32, pitch_deg: f32, aspect: f32) -> Mat4 {
    view_proj_zoomed(eye, yaw_deg, pitch_deg, aspect, 1.0)
}

/// As [`view_proj`], with the field of view divided by `zoom` (a scope, MODES.md 3.2).
pub fn view_proj_zoomed(eye: Vec3, yaw_deg: f32, pitch_deg: f32, aspect: f32, zoom: f32) -> Mat4 {
    let (sy, cy) = yaw_deg.to_radians().sin_cos();
    let (sp, cp) = pitch_deg.to_radians().sin_cos();
    let forward = Vec3::new(cp * cy, cp * sy, -sp);
    let fov = (FOV_Y_DEG / zoom.max(1.0)).to_radians();
    let proj = Depth::of_world().projection(fov, aspect);
    proj * glam::camera::rh::view::look_to_mat4(eye, forward, Vec3::Z)
}

/// Half the near plane of an unzoomed view, across and up, units.
pub fn near_half(aspect: f32) -> glam::Vec2 {
    let up = NEAR * (FOV_Y_DEG.to_radians() * 0.5).tan();
    glam::Vec2::new(up * aspect, up)
}

/// The vertical field of view in degrees, for what the HUD draws in angles.
pub const fn fov_y_deg() -> f32 {
    FOV_Y_DEG
}

/// A solid box: projectiles, areas, markers. Players are `characters::CharacterDraw`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityDraw {
    pub mins: Vec3,
    pub maxs: Vec3,
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct EntityVertex {
    pos: [f32; 3],
    color: [f32; 4],
}

/// The boxes' and the effects' shader, after `GLOBALS_WGSL`: a colour a vertex, and the fog
/// between it and the eye.
const ENTITY_SHADER: &str = r#"
@group(0) @binding(0) var<uniform> globals: Globals;
struct VsIn { @location(0) pos: vec3<f32>, @location(1) color: vec4<f32> };
struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) fog: f32,
};
@vertex fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip = globals.view_proj * vec4<f32>(in.pos, 1.0);
    out.color = in.color;
    out.fog = fog_at(in.pos, globals.eye.xyz, globals.params.y);
    return out;
}
@fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(mix(in.color.rgb, globals.fog_color.rgb, in.fog), in.color.a);
}
"#;

/// 36 vertices of a box, faces shaded by orientation so edges read without lighting.
fn box_vertices(out: &mut Vec<EntityVertex>, d: &EntityDraw) {
    let (a, b) = (d.mins, d.maxs);
    let c = |p: Vec3| [p.x, p.y, p.z];
    let shade = |f: f32| [d.color[0] * f, d.color[1] * f, d.color[2] * f, d.color[3]];
    // Each face: 4 corners counter-clockwise seen from outside, and a shade.
    let faces: [([Vec3; 4], f32); 6] = [
        // +z top
        (
            [
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(b.x, b.y, b.z),
                Vec3::new(a.x, b.y, b.z),
            ],
            1.0,
        ),
        // -z bottom
        (
            [
                Vec3::new(a.x, b.y, a.z),
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(a.x, a.y, a.z),
            ],
            0.35,
        ),
        // +x
        (
            [
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(b.x, b.y, b.z),
                Vec3::new(b.x, a.y, b.z),
            ],
            0.8,
        ),
        // -x
        (
            [
                Vec3::new(a.x, b.y, a.z),
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(a.x, b.y, b.z),
            ],
            0.6,
        ),
        // +y
        (
            [
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(a.x, b.y, a.z),
                Vec3::new(a.x, b.y, b.z),
                Vec3::new(b.x, b.y, b.z),
            ],
            0.7,
        ),
        // -y
        (
            [
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(a.x, a.y, b.z),
            ],
            0.5,
        ),
    ];
    for (corners, f) in faces {
        let col = shade(f);
        for &i in &[0usize, 1, 2, 0, 2, 3] {
            out.push(EntityVertex {
                pos: c(corners[i]),
                color: col,
            });
        }
    }
}

/// GPU resources of one map.
struct WorldGpu {
    textures_bg: wgpu::BindGroup,
    /// What a browser's stream needs to put a file on the GPU when it comes (WEB.md 4.1).
    #[cfg(target_arch = "wasm32")]
    art: ArtTarget,
    vertex_buf: wgpu::Buffer,
    index_buf: wgpu::Buffer,
    index_count: u32,
    face_ranges: Vec<FaceRange>,
    all_indices: Vec<u32>,
    scratch: Vec<u32>,
    faces_drawn: usize,
}

/// A piece of a land on the GPU (WORLD.md 2.2 and 8): a small map drawn as a map is, by
/// the map's own pipeline, in its own coordinates, under its own baked light, with a
/// block of its own that places it on the land.
struct PieceGpu {
    world: WorldGpu,
    globals_buf: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    place: crate::land::PiecePlace,
    /// Whether this frame draws it.
    seen: bool,
}

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    entity_pipeline: wgpu::RenderPipeline,
    entity_buf: wgpu::Buffer,
    entity_capacity: usize,
    entity_vertices: Vec<EntityVertex>,
    /// The fight's effects (LOOK.md 13): see-through triangles drawn after the bodies,
    /// blended, tested against the depth and not written to it. The frame fills `fx`.
    fx_pipeline: wgpu::RenderPipeline,
    fx_buf: wgpu::Buffer,
    fx_capacity: usize,
    pub fx: crate::fx::FxMesh,
    fx_drawn: u32,
    /// The shadows under the paperdoll's bodies, in its own space (LOOK.md 14).
    doll_fx: crate::fx::FxMesh,
    doll_fx_buf: wgpu::Buffer,
    doll_fx_capacity: usize,
    globals_buf: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    /// The paperdoll's camera (LOOK.md 5), its own globals.
    doll_globals_buf: wgpu::Buffer,
    doll_globals_bg: wgpu::BindGroup,
    textures_layout: wgpu::BindGroupLayout,
    diffuse_sampler: wgpu::Sampler,
    lightmap_sampler: wgpu::Sampler,
    world: WorldGpu,
    depth_view: wgpu::TextureView,
    depth_size: (u32, u32),
    /// Models, mannequins and this frame's skinning blocks.
    pub characters: Characters,
    /// The map's props (LOOK.md 16), drawn after the world and before the bodies.
    pub scenery: crate::scenery::Scenery,
    /// Text and bars over the frame; filled by the caller before `render`.
    pub hud: Hud,
    pub lightmap_scale: f32,
    /// Which way the depth of this renderer's frames runs (WORLD.md 8): what its
    /// pipelines were made for, and what its passes are cleared to.
    depth: Depth,
    /// The air of the map being drawn (LOOK.md 14), set with the map.
    pub air: Air,
    /// The map's own air, and its rooms that have fog of their own (LOOK.md 14.7): what
    /// `air` is eased between by where the eye is (`air_at`).
    map_air: Air,
    rooms: Vec<gm_bsp::RoomFog>,
    /// The light on the paperdoll's bodies; the world's is the map's.
    pub doll_light: BodyLight,
    pub faces_drawn: usize,
    /// Draw calls of the last frame: the world, the boxes, one per character, the HUD.
    pub draw_calls: usize,
    /// The land this renderer draws in place of a map's faces (WORLD.md 8), when the
    /// world is one.
    pub land: Option<crate::land::Drawn>,
    /// The land's pieces, each a map of its own at its offset.
    pieces: Vec<PieceGpu>,
}

fn make_depth(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d {
                width: size.0.max(1),
                height: size.1.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// Box-filter mip chain for an RGBA image.
pub fn mip_chain(rgba: &[u8], mut w: u32, mut h: u32) -> Vec<(u32, u32, Vec<u8>)> {
    let mut levels = vec![(w, h, rgba.to_vec())];
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let src = &levels.last().unwrap().2;
        let mut dst = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let mut acc = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(w - 1);
                        let sy = (y * 2 + dy).min(h - 1);
                        acc += src[((sy * w + sx) * 4 + c) as usize] as u32;
                    }
                    dst[((y * nw + x) * 4 + c) as usize] = (acc / 4) as u8;
                }
            }
        }
        levels.push((nw, nh, dst));
        w = nw;
        h = nh;
    }
    levels
}

fn upload_layer(
    queue: &wgpu::Queue,
    tex: &wgpu::Texture,
    layer: u32,
    mips: &[(u32, u32, Vec<u8>)],
) {
    for (level, (w, h, data)) in mips.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: level as u32,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(*h),
            },
            wgpu::Extent3d {
                width: *w,
                height: *h,
                depth_or_array_layers: 1,
            },
        );
    }
}

/// How many layers the texture array of a map with `textures` textures gets. wgpu's GL
/// backend (WebGL2) cannot be told what a texture will be viewed as and guesses from the
/// count: one layer is a plain texture, six a cube, a larger multiple of six a cube array,
/// and the array view of any of those draws nothing (the town, with its twelve textures,
/// was black in that build). So the array never has such a count: a layer nobody samples
/// is added.
fn array_layers(textures: usize) -> u32 {
    let n = textures.max(2) as u32;
    if n.is_multiple_of(6) { n + 1 } else { n }
}

/// One level of one layer, as its bytes are: RGBA rows, or rows of 4x4 blocks.
fn write_level(
    queue: &wgpu::Queue,
    tex: &wgpu::Texture,
    layer: u32,
    level: u32,
    side: u32,
    blocks: bool,
    data: &[u8],
) {
    let (bytes_per_row, rows) = if blocks {
        (side.div_ceil(4) * 8, side.div_ceil(4))
    } else {
        (side * 4, side)
    };
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: level,
            origin: wgpu::Origin3d {
                x: 0,
                y: 0,
                z: layer,
            },
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(bytes_per_row),
            rows_per_image: Some(rows),
        },
        wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
    );
}

/// How a map's texture array is laid out (CONTENT.md 15): a map that wears tiles gets
/// them at the tier's side in the GPU's own format, or decoded at the base side where it
/// takes neither; a map of its own pixels alone gets them as before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayPlan {
    pub side: u32,
    pub levels: u32,
    /// The files' format, and whether they go up as they are.
    pub format: TextureFormat,
    pub compressed: bool,
    /// Whether the level above the base chain is used.
    pub hi: bool,
    pub tiles: bool,
}

impl ArrayPlan {
    pub fn of(
        surfaces: &[Surface],
        format: TextureFormat,
        uploads: bool,
        tier: crate::art::Tier,
    ) -> ArrayPlan {
        if !surfaces.iter().any(|s| matches!(s, Surface::Tile { .. })) {
            return ArrayPlan {
                side: TEXTURE_SIZE,
                levels: TEXTURE_SIZE.ilog2() + 1,
                format,
                compressed: false,
                hi: false,
                tiles: false,
            };
        }
        let hi = uploads && tier == crate::art::Tier::Hi;
        let side = if hi {
            crate::art::Tier::Hi.side()
        } else {
            crate::art::Tier::Base.side()
        };
        ArrayPlan {
            side,
            levels: gm_model::worldpack::levels_down(side as u16) as u32,
            format,
            compressed: uploads,
            hi,
            tiles: true,
        }
    }

    pub fn texture_format(&self) -> wgpu::TextureFormat {
        match (self.compressed, self.format) {
            (false, _) => wgpu::TextureFormat::Rgba8UnormSrgb,
            (true, TextureFormat::Bc1Srgb) => wgpu::TextureFormat::Bc1RgbaUnormSrgb,
            (true, TextureFormat::Etc2Srgb) => wgpu::TextureFormat::Etc2Rgb8UnormSrgb,
        }
    }

    /// A level of one colour, in the array's format.
    pub fn flat(&self, side: u32, c: [u8; 3]) -> Vec<u8> {
        let px = [c[0], c[1], c[2], 255];
        if !self.compressed {
            return px.repeat((side * side) as usize);
        }
        let block: [u8; 8] = match self.format {
            TextureFormat::Bc1Srgb => {
                let c565 =
                    ((c[0] as u16 >> 3) << 11) | ((c[1] as u16 >> 2) << 5) | (c[2] as u16 >> 3);
                let b = c565.to_le_bytes();
                [b[0], b[1], b[0], b[1], 0, 0, 0, 0]
            }
            TextureFormat::Etc2Srgb => gm_model::etc::encode_block_rgba(&[px; 16]),
        };
        block.repeat((side.div_ceil(4) * side.div_ceil(4)) as usize)
    }
}

/// The mean colour of RGBA pixels.
fn mean_colour(rgba: &[u8]) -> [u8; 3] {
    let n = (rgba.len() / 4).max(1) as u64;
    let mut sum = [0u64; 3];
    for px in rgba.chunks_exact(4) {
        for c in 0..3 {
            sum[c] += px[c] as u64;
        }
    }
    [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8]
}

/// The map's texture array, a layer a texture. Every layer of a map that wears tiles is
/// first its average colour at every level, then each level of its files that is there.
fn diffuse_array(gpu: &Gpu, world: &WorldMesh) -> (wgpu::Texture, ArrayPlan) {
    tile_array(gpu, &world.surfaces, "world tiles")
}

/// A texture array of `surfaces`, a layer each, laid out as a map's is (`ArrayPlan`): the
/// map's, and the land's tiles (WORLD.md 8).
pub(crate) fn tile_array(
    gpu: &Gpu,
    surfaces: &[Surface],
    label: &str,
) -> (wgpu::Texture, ArrayPlan) {
    let format = gpu.wanted;
    let cpu = gpu.info.device_type == wgpu::DeviceType::Cpu;
    // A CPU adapter is given the tiles decoded: it has the formats, and samples them a
    // texel at a time through a decoder (measured on lavapipe at 720p: the town 52.6 ms
    // a frame from BC1 and 42.2 decoded, where the stand-ins took 41.3; CONTENT.md 15.6).
    let uploads = gpu.uploads(format) && !cpu;
    let plan = ArrayPlan::of(surfaces, format, uploads, crate::art::tier(cpu));
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: plan.side,
            height: plan.side,
            depth_or_array_layers: array_layers(surfaces.len()),
        },
        mip_level_count: plan.levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: plan.texture_format(),
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    if !plan.tiles {
        for (i, surface) in surfaces.iter().enumerate() {
            let rgba = match surface {
                Surface::Pixels(rgba) => rgba.clone(),
                Surface::Flat(c) => plan.flat(TEXTURE_SIZE, *c),
                Surface::Tile { .. } | Surface::Missing => crate::world::checkerboard(),
            };
            upload_layer(
                &gpu.queue,
                &tex,
                i as u32,
                &mip_chain(&rgba, TEXTURE_SIZE, TEXTURE_SIZE),
            );
        }
        return (tex, plan);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let mut drawn = 0;
    for (i, surface) in surfaces.iter().enumerate() {
        let layer = i as u32;
        let colour = match surface {
            Surface::Tile { average, .. } => *average,
            // A map that wears tiles and carries pixels too: those are drawn as their mean.
            Surface::Pixels(rgba) => mean_colour(rgba),
            Surface::Flat(c) => *c,
            Surface::Missing => [255, 0, 255],
        };
        for level in 0..plan.levels {
            let side = plan.side >> level;
            write_level(
                &gpu.queue,
                &tex,
                layer,
                level,
                side,
                plan.compressed,
                &plan.flat(side, colour),
            );
        }
        // A native client reads the files now; a browser's come in behind the frames
        // (`Renderer::pump_art`).
        #[cfg(not(target_arch = "wasm32"))]
        if let Surface::Tile { name, .. } = surface {
            if plan.hi
                && let Some(file) = crate::art::file(name, true, plan.format)
            {
                write_file(&gpu.queue, &tex, &plan, layer, &file, true);
            }
            if let Some(base) = crate::art::file(name, false, plan.format) {
                drawn += 1;
                write_file(&gpu.queue, &tex, &plan, layer, &base, false);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let files = crate::art::progress();
    #[cfg(not(target_arch = "wasm32"))]
    log::info!(
        "{label}: {drawn} of {} layers from the pack, {} a side, {}; {} of {} files asked for are here",
        surfaces.len(),
        plan.side,
        if plan.compressed {
            plan.format.name()
        } else {
            "decoded"
        },
        files.arrived,
        files.wanted
    );
    (tex, plan)
}

/// One file of a tile onto its layer: the level above the base chain is the array's
/// first, and the base chain follows it (or begins the array where that level is not
/// drawn), as blocks or decoded by what the array is.
fn write_file(
    queue: &wgpu::Queue,
    tex: &wgpu::Texture,
    plan: &ArrayPlan,
    layer: u32,
    file: &gm_model::worldpack::Tile,
    hi: bool,
) {
    if hi && !plan.hi {
        return;
    }
    let first = if hi { 0 } else { plan.hi as u32 };
    for k in 0..file.levels {
        let level = first + k as u32;
        if level >= plan.levels {
            break;
        }
        if plan.compressed {
            let Some((side, blocks)) = file.level(k) else {
                break;
            };
            write_level(queue, tex, layer, level, side as u32, true, blocks);
        } else {
            let Some((side, rgba)) = file.level_rgba(k) else {
                break;
            };
            write_level(queue, tex, layer, level, side as u32, false, &rgba);
        }
    }
}

/// What the stream's files are written into: the array, how it is laid out, which layers
/// wear which tile, and what the bind group is made of again when the level above the
/// base chain has come for every tile and the view can begin at it.
#[cfg(target_arch = "wasm32")]
struct ArtTarget {
    diffuse: wgpu::Texture,
    lightmap_view: wgpu::TextureView,
    plan: ArrayPlan,
    /// A tile's own name and a layer that wears it.
    layers: Vec<(String, u32)>,
    /// The level the view begins at: 1 while the level above the base chain is on its way.
    from_level: u32,
    /// The tiles whose level above the base chain has come.
    hi_came: std::collections::HashSet<String>,
}

/// The files that came that a texture array of tiles wears, written into it (`layers`: a
/// tile's name and a layer that wears it): a map's, a piece's, the land's.
#[cfg(target_arch = "wasm32")]
pub(crate) fn write_arrived(
    gpu: &Gpu,
    tex: &wgpu::Texture,
    plan: &ArrayPlan,
    layers: &[(String, u32)],
    arrived: &[crate::art::Arrived],
) {
    for a in arrived {
        for (name, layer) in layers {
            if *name == a.tile {
                write_file(&gpu.queue, tex, plan, *layer, &a.file, a.hi);
            }
        }
    }
}

fn textures_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    diffuse: &wgpu::Texture,
    from_level: u32,
    diffuse_sampler: &wgpu::Sampler,
    lightmap_view: &wgpu::TextureView,
    lightmap_sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    let diffuse_view = diffuse.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        base_mip_level: from_level,
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("textures"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&diffuse_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(diffuse_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(lightmap_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(lightmap_sampler),
            },
        ],
    })
}

/// Upload one map: its texture array, its lightmap atlas, its vertices and indices. In a
/// browser its tiles are asked of the stream: in place of what was asked (a new map), or
/// besides it (a land's piece, `fresh` false).
fn world_gpu(
    gpu: &Gpu,
    textures_layout: &wgpu::BindGroupLayout,
    diffuse_sampler: &wgpu::Sampler,
    lightmap_sampler: &wgpu::Sampler,
    world: &WorldMesh,
    fresh: bool,
) -> WorldGpu {
    let device = &gpu.device;
    let (diffuse, plan) = diffuse_array(gpu, world);
    // In a browser the level above the base chain comes last: until it is there for
    // every tile the array is looked at from the level below it, a whole 256 array.
    let from_level = (cfg!(target_arch = "wasm32") && plan.hi) as u32;
    // Lightmap atlas, linear (not sRGB): light values multiply the albedo.
    let lm = &world.lightmap;
    let lightmap = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("lightmap atlas"),
        size: wgpu::Extent3d {
            width: lm.width,
            height: lm.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    upload_layer(
        &gpu.queue,
        &lightmap,
        0,
        &[(lm.width, lm.height, lm.rgba.clone())],
    );
    let lightmap_view = lightmap.create_view(&wgpu::TextureViewDescriptor::default());
    let textures_bg = textures_bind_group(
        device,
        textures_layout,
        &diffuse,
        from_level,
        diffuse_sampler,
        &lightmap_view,
        lightmap_sampler,
    );
    #[cfg(target_arch = "wasm32")]
    let art = {
        let layers: Vec<(String, u32)> = world
            .surfaces
            .iter()
            .enumerate()
            .filter_map(|(i, s)| match s {
                Surface::Tile { name, .. } => Some((name.clone(), i as u32)),
                _ => None,
            })
            .collect();
        if plan.tiles {
            let names: Vec<String> = layers.iter().map(|(n, _)| n.clone()).collect();
            if fresh {
                crate::art::stream(&names, plan.format, plan.hi);
            } else {
                crate::art::stream_more(&names, plan.format, plan.hi);
            }
            let asked = crate::art::progress();
            log::info!(
                "world tiles: {} files ({} bytes) asked of the store and the site, {} a side, {}",
                asked.wanted,
                asked.wanted_bytes,
                plan.side,
                if plan.compressed {
                    plan.format.name()
                } else {
                    "decoded"
                }
            );
        }
        ArtTarget {
            diffuse,
            lightmap_view,
            plan,
            layers,
            from_level,
            hi_came: Default::default(),
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (plan, fresh);
    let vertex_buf = gpu.buffer(
        "world vertices",
        wgpu::BufferUsages::VERTEX,
        bytemuck::cast_slice(&world.vertices),
    );
    let index_buf = gpu.buffer(
        "world indices",
        wgpu::BufferUsages::INDEX,
        bytemuck::cast_slice(&world.indices),
    );
    WorldGpu {
        textures_bg,
        #[cfg(target_arch = "wasm32")]
        art,
        vertex_buf,
        index_buf,
        index_count: world.indices.len() as u32,
        face_ranges: world.face_ranges.clone(),
        all_indices: world.indices.clone(),
        scratch: Vec::with_capacity(world.indices.len()),
        faces_drawn: world
            .face_ranges
            .iter()
            .filter(|r| r.index_count > 0)
            .count(),
    }
}

/// The renderer's own pipelines that write or test a frame's depth, made for `depth`: the
/// world's (a map's faces, a land's pieces), the entities' boxes and the effects. They are
/// made with the renderer, and again when the world's depth turns (`Renderer::set_depth`:
/// a zone on land entered from a map, or the other way).
fn depth_pipelines(
    gpu: &Gpu,
    color_format: wgpu::TextureFormat,
    depth: Depth,
    plain_air: bool,
    globals_layout: &wgpu::BindGroupLayout,
    textures_layout: &wgpu::BindGroupLayout,
) -> [wgpu::RenderPipeline; 3] {
    let device = &gpu.device;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("world"),
        source: wgpu::ShaderSource::Wgsl(
            format!(
                "{GLOBALS_WGSL}{}",
                include_str!(concat!(env!("OUT_DIR"), "/shader.wgsl"))
            )
            .into(),
        ),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("world"),
        bind_group_layouts: &[Some(globals_layout), Some(textures_layout)],
        immediate_size: 0,
    });
    let vertex_layout = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x2, 3 => Uint32],
    };
    let (world_vs, world_fs) = if plain_air {
        ("vs_plain", "fs_plain")
    } else {
        ("vs_main", "fs_main")
    };
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("world"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some(world_vs),
            compilation_options: Default::default(),
            buffers: &[Some(vertex_layout)],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(depth.nearer()),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(world_fs),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });

    let entity_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("entities"),
        source: wgpu::ShaderSource::Wgsl(format!("{GLOBALS_WGSL}{ENTITY_SHADER}").into()),
    });
    let entity_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("entities"),
        bind_group_layouts: &[Some(globals_layout)],
        immediate_size: 0,
    });
    let entity_vertex_layout = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<EntityVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
    };
    let entity_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("entities"),
        layout: Some(&entity_layout),
        vertex: wgpu::VertexState {
            module: &entity_shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(entity_vertex_layout)],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(depth.nearer()),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &entity_shader,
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
    });
    // The effects: the entities' shader and vertex, blended over what is there.
    let fx_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("effects"),
        layout: Some(&entity_layout),
        vertex: wgpu::VertexState {
            module: &entity_shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<crate::fx::FxVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(depth.nearer_or_same()),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &entity_shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    [pipeline, entity_pipeline, fx_pipeline]
}

impl Renderer {
    pub fn new(
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        world: &WorldMesh,
        size: (u32, u32),
    ) -> Renderer {
        let device = &gpu.device;
        // Which way the depth of this renderer's frames runs: the world's (WORLD.md 8).
        let depth = Depth::of_world();
        // Anisotropy keeps a floor seen at a low angle sharp. Not on a CPU adapter: on the
        // software GPU of the gates it doubled the town's frame (measured 2026-12-23).
        let anisotropy = if gpu.info.device_type == wgpu::DeviceType::Cpu {
            1
        } else {
            ANISOTROPY
        };
        let diffuse_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("diffuse"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            lod_min_clamp: 0.0,
            lod_max_clamp: 32.0,
            compare: None,
            anisotropy_clamp: anisotropy,
            border_color: None,
        });
        let lightmap_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lightmap"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let tex_entry = |binding, dim| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: dim,
                multisampled: false,
            },
            count: None,
        };
        let sampler_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let textures_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textures"),
            entries: &[
                tex_entry(0, wgpu::TextureViewDimension::D2Array),
                sampler_entry(1),
                tex_entry(2, wgpu::TextureViewDimension::D2),
                sampler_entry(3),
            ],
        });

        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        let doll_globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("paperdoll globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let doll_globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("paperdoll globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: doll_globals_buf.as_entire_binding(),
            }],
        });

        // The air by pixel, or by vertex where the adapter is a CPU (LOOK.md 14.6).
        let plain_air = AirChoice::plain(gpu.info.device_type == wgpu::DeviceType::Cpu);
        log::info!(
            "air: {}",
            if plain_air {
                "plain (by vertex)"
            } else {
                "full (by pixel)"
            }
        );
        let [pipeline, entity_pipeline, fx_pipeline] = depth_pipelines(
            gpu,
            color_format,
            depth,
            plain_air,
            &globals_layout,
            &textures_layout,
        );
        let fx_capacity = 3 * 2048;
        let fx_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("effect vertices"),
            size: (fx_capacity * std::mem::size_of::<crate::fx::FxVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let doll_fx_capacity = 3 * 64;
        let doll_fx_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("paperdoll effect vertices"),
            size: (doll_fx_capacity * std::mem::size_of::<crate::fx::FxVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entity_capacity = 36 * 64;
        let entity_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("entity vertices"),
            size: (entity_capacity * std::mem::size_of::<EntityVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let characters = Characters::new(gpu, color_format, &globals_layout);
        let scenery = crate::scenery::Scenery::new(gpu, color_format, &globals_layout);
        let hud = Hud::new(gpu, color_format);
        let air = Air::of(&world.air);
        let rooms = world.rooms.clone();
        crate::marks::mark("pipelines");
        let world = world_gpu(
            gpu,
            &textures_layout,
            &diffuse_sampler,
            &lightmap_sampler,
            world,
            true,
        );
        crate::marks::mark("world_gpu");
        Renderer {
            depth,
            air,
            map_air: air,
            rooms,
            doll_light: BodyLight::PLAIN,
            doll_fx: Default::default(),
            doll_fx_buf,
            doll_fx_capacity,
            pipeline,
            entity_pipeline,
            entity_buf,
            entity_capacity,
            entity_vertices: Vec::new(),
            fx_pipeline,
            fx_buf,
            fx_capacity,
            fx: Default::default(),
            fx_drawn: 0,
            globals_buf,
            globals_bg,
            doll_globals_buf,
            doll_globals_bg,
            textures_layout,
            diffuse_sampler,
            lightmap_sampler,
            faces_drawn: world.faces_drawn,
            world,
            depth_view: make_depth(device, size),
            depth_size: size,
            characters,
            scenery,
            hud,
            lightmap_scale: 2.0,
            draw_calls: 0,
            land: None,
            pieces: Vec::new(),
        }
    }

    /// Replace the map; loaded models and mannequins stay (a zone change keeps its avatars).
    /// Put on the GPU the tiles' files that have come since the last frame (WEB.md 4.1),
    /// and begin the array at its first level once every tile has its own.
    #[cfg(target_arch = "wasm32")]
    pub fn pump_art(&mut self, gpu: &Gpu) {
        let arrived = crate::art::take_arrived();
        // A land's trees' models come too (WORLD.md 8, "The land in a browser").
        if arrived.is_empty() {
            if let Some(land) = &mut self.land {
                land.pump_art(gpu, &arrived);
            }
            return;
        }
        // The map's, each piece's of a land, and the land's own (WORLD.md 8).
        let worlds =
            std::iter::once(&mut self.world).chain(self.pieces.iter_mut().map(|p| &mut p.world));
        for world in worlds {
            let art = &mut world.art;
            write_arrived(gpu, &art.diffuse, &art.plan, &art.layers, &arrived);
            for a in arrived.iter().filter(|a| a.hi) {
                if art.layers.iter().any(|(n, _)| *n == a.tile) {
                    art.hi_came.insert(a.tile.clone());
                }
            }
            let mut tiles: Vec<&str> = art.layers.iter().map(|(n, _)| n.as_str()).collect();
            tiles.sort_unstable();
            tiles.dedup();
            if art.from_level > 0 && art.hi_came.len() >= tiles.len() {
                art.from_level = 0;
                world.textures_bg = textures_bind_group(
                    &gpu.device,
                    &self.textures_layout,
                    &art.diffuse,
                    0,
                    &self.diffuse_sampler,
                    &art.lightmap_view,
                    &self.lightmap_sampler,
                );
            }
        }
        if let Some(land) = &mut self.land {
            land.pump_art(gpu, &arrived);
        }
    }

    /// The world's depth turned since this renderer's pipelines were made (`Depth::land`
    /// for a zone on land, `Depth::map` for a map again; WORLD.md 8): every pipeline that
    /// writes or tests a frame's depth is made again for it, and the passes are cleared
    /// to its far plane. What is on the GPU stays: the bodies' models, the props, the
    /// HUD's atlas. A land that was drawn is let go; the next is told with `set_land`.
    /// Nothing is done when the depth is what it was.
    pub fn set_depth(&mut self, gpu: &Gpu, color_format: wgpu::TextureFormat) {
        self.land = None;
        self.pieces.clear();
        let depth = Depth::of_world();
        if depth == self.depth {
            return;
        }
        self.depth = depth;
        let globals_layout = self.pipeline.get_bind_group_layout(0);
        let plain_air = AirChoice::plain(gpu.info.device_type == wgpu::DeviceType::Cpu);
        [self.pipeline, self.entity_pipeline, self.fx_pipeline] = depth_pipelines(
            gpu,
            color_format,
            depth,
            plain_air,
            &globals_layout,
            &self.textures_layout,
        );
        self.characters
            .set_depth(gpu, color_format, &globals_layout);
        self.scenery.set_depth(gpu, color_format, &globals_layout);
    }

    /// Draw `land` in place of a map's faces from here on: its meshes go on the GPU. The
    /// renderer is one for a land's depth: made after `Depth::land` was said, or told
    /// since (`set_depth`).
    pub fn set_land(
        &mut self,
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        land: &mut crate::land::Land,
        palette: &crate::world::Palette,
        cell_pixels: Option<f32>,
    ) {
        let Some(mesh) = land.mesh.take() else { return };
        let mut drawn =
            crate::land::Drawn::new(gpu, color_format, mesh, land.airs.clone(), self.depth.far());
        if let Some(pixels) = cell_pixels {
            drawn.cell_pixels = pixels.max(0.5);
        }
        self.land = Some(drawn);
        // The pieces: each its map's mesh and lightmap, and a block that says where it
        // stands (the map's pipeline reads the block every pass shares).
        self.pieces.clear();
        for (place, mesh) in land.piece_meshes(palette) {
            self.add_piece(gpu, place, &mesh);
        }
    }

    /// A piece of the land put on the GPU and drawn from here on (at the start, or in a
    /// browser when it has come: WORLD.md 8, "The land in a browser").
    pub fn add_piece(&mut self, gpu: &Gpu, place: crate::land::PiecePlace, mesh: &WorldMesh) {
        let globals_layout = self.pipeline.get_bind_group_layout(0);
        let globals_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("piece globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("piece globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        self.pieces.push(PieceGpu {
            world: world_gpu(
                gpu,
                &self.textures_layout,
                &self.diffuse_sampler,
                &self.lightmap_sampler,
                mesh,
                false,
            ),
            globals_buf,
            globals_bg,
            place,
            seen: false,
        });
    }

    /// What this frame draws of the land's pieces: each whose bounds are in view, with
    /// its block (the view of its own coordinates, the land's fog at its distance).
    fn prepare_pieces(&mut self, gpu: &Gpu, view_proj: Mat4) {
        let Some(land) = &mut self.land else { return };
        for piece in &mut self.pieces {
            piece.seen = false;
            let Some((own, density)) = land.piece_view(view_proj, &piece.place, &self.air) else {
                continue;
            };
            piece.seen = piece.world.index_count > 0;
            let air = Air {
                fog_density: density,
                ..self.air
            };
            let mut globals =
                Globals::new(own, self.lightmap_scale, &air, &BodyLight::of(&self.air));
            // It stands on a land: the land's air (shader.wgsl `land_air`).
            globals.params[3] = 1.0;
            gpu.queue
                .write_buffer(&piece.globals_buf, 0, bytemuck::bytes_of(&globals));
            if piece.seen {
                land.seen.pieces += 1;
                land.seen.triangles += piece.world.index_count / 3;
                land.seen.draws += 1;
            }
        }
    }

    pub fn set_world(&mut self, gpu: &Gpu, world: &WorldMesh) {
        self.air = Air::of(&world.air);
        self.map_air = self.air;
        self.rooms = world.rooms.clone();
        self.world = world_gpu(
            gpu,
            &self.textures_layout,
            &self.diffuse_sampler,
            &self.lightmap_sampler,
            world,
            true,
        );
        self.faces_drawn = self.world.faces_drawn;
    }

    /// Move the air towards that of the room the eye is in, or the map's outside every
    /// room with its own (LOOK.md 14.7): the fog's density and colour, over about half a
    /// second, so that a doorway is walked through and not switched at. `dt` of infinity
    /// is there at once (a still picture).
    pub fn air_at(&mut self, eye: Vec3, dt: f32) {
        // On land the air is the eye's zone's, blended across a zone's line (WORLD.md 2.4).
        if let Some(land) = &self.land {
            self.air = land.air_at(eye);
            self.map_air = self.air;
            return;
        }
        let (density, color) = fog_at_eye(&self.map_air, &self.rooms, eye);
        let k = 1.0 - (-dt.max(0.0) / ROOM_AIR_SECONDS).exp();
        self.air.fog_density += (density - self.air.fog_density) * k;
        for (have, want) in self.air.fog_color.iter_mut().zip(color) {
            *have += (want - *have) * k;
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: (u32, u32)) {
        if size != self.depth_size && size.0 > 0 && size.1 > 0 {
            self.depth_view = make_depth(&gpu.device, size);
            self.depth_size = size;
        }
    }

    /// Restrict drawing to `faces` (from the PVS), or to everything with `None`.
    pub fn set_visible_faces(&mut self, gpu: &Gpu, faces: Option<&[u32]>) {
        let w = &mut self.world;
        w.scratch.clear();
        let mut drawn = 0;
        match faces {
            None => {
                w.scratch.extend_from_slice(&w.all_indices);
                drawn = w.face_ranges.iter().filter(|r| r.index_count > 0).count();
            }
            Some(faces) => {
                for &f in faces {
                    let r = w.face_ranges[f as usize];
                    if r.index_count > 0 {
                        drawn += 1;
                        let start = r.first_index as usize;
                        w.scratch.extend_from_slice(
                            &w.all_indices[start..start + r.index_count as usize],
                        );
                    }
                }
            }
        }
        w.index_count = w.scratch.len() as u32;
        w.faces_drawn = drawn;
        self.faces_drawn = drawn;
        if !w.scratch.is_empty() {
            gpu.queue
                .write_buffer(&w.index_buf, 0, bytemuck::cast_slice(&w.scratch));
        }
    }

    /// Record and submit one frame into `target`: the world, `entities` and `characters`.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        view_proj: Mat4,
        entities: &[EntityDraw],
        characters: &[CharacterDraw],
    ) {
        self.render_with_doll(gpu, target, view_proj, entities, characters, None);
    }

    /// The same with a paperdoll (LOOK.md 5): bodies drawn into a rectangle of the screen
    /// (pixels, from the top left) with a camera of their own, between the HUD's plates
    /// and its ink, in a second pass whose depth is cleared.
    pub fn render_with_doll(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        view_proj: Mat4,
        entities: &[EntityDraw],
        characters: &[CharacterDraw],
        doll: Option<(crate::ui::Rect, Mat4, &[CharacterDraw])>,
    ) {
        let globals = Globals::new(
            view_proj,
            self.lightmap_scale,
            &self.air,
            &BodyLight::of(&self.air),
        );
        gpu.queue
            .write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&globals));
        self.doll_fx.clear();
        if let Some((_, doll_vp, dolls)) = &doll {
            // The paperdoll stands in no map: no air, and a light of its own.
            let g = Globals::new(*doll_vp, self.lightmap_scale, &Air::NONE, &self.doll_light);
            gpu.queue
                .write_buffer(&self.doll_globals_buf, 0, bytemuck::bytes_of(&g));
            crate::fx::doll_blobs(dolls, &mut self.doll_fx);
        }
        if self.doll_fx.verts.len() > self.doll_fx_capacity {
            self.doll_fx_capacity = self.doll_fx.verts.len().next_power_of_two();
            self.doll_fx_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("paperdoll effect vertices"),
                size: (self.doll_fx_capacity * std::mem::size_of::<crate::fx::FxVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !self.doll_fx.verts.is_empty() {
            gpu.queue.write_buffer(
                &self.doll_fx_buf,
                0,
                bytemuck::cast_slice(&self.doll_fx.verts),
            );
        }
        self.entity_vertices.clear();
        for e in entities {
            box_vertices(&mut self.entity_vertices, e);
        }
        if self.entity_vertices.len() > self.entity_capacity {
            self.entity_capacity = self.entity_vertices.len().next_power_of_two();
            self.entity_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("entity vertices"),
                size: (self.entity_capacity * std::mem::size_of::<EntityVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !self.entity_vertices.is_empty() {
            gpu.queue.write_buffer(
                &self.entity_buf,
                0,
                bytemuck::cast_slice(&self.entity_vertices),
            );
        }
        // The frame's effects, uploaded and forgotten: the next frame makes its own.
        if self.fx.verts.len() > self.fx_capacity {
            self.fx_capacity = self.fx.verts.len().next_power_of_two();
            self.fx_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("effect vertices"),
                size: (self.fx_capacity * std::mem::size_of::<crate::fx::FxVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        self.fx_drawn = self.fx.verts.len() as u32;
        if self.fx_drawn > 0 {
            gpu.queue
                .write_buffer(&self.fx_buf, 0, bytemuck::cast_slice(&self.fx.verts));
        }
        self.fx.clear();
        self.scenery.prepare(gpu, view_proj);
        self.characters
            .prepare_with_dolls(gpu, characters, doll.map_or(&[][..], |d| d.2));
        self.hud.prepare(gpu);
        if let Some(land) = &mut self.land {
            land.prepare(gpu, view_proj, &self.air, self.depth_size.1);
        }
        self.prepare_pieces(gpu, view_proj);
        self.draw_calls = (self.world.index_count > 0) as usize
            + self.scenery.drawn.draws
            + (self.fx_drawn > 0) as usize
            + !self.entity_vertices.is_empty() as usize
            + self.characters.drawn
            + !self.hud.is_empty() as usize;
        if let Some(land) = &self.land {
            self.draw_calls += land.seen.draws as usize;
        }
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("world"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_of(&self.air)),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.depth.clear()),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if self.world.index_count > 0 {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.globals_bg, &[]);
                pass.set_bind_group(1, &self.world.textures_bg, &[]);
                pass.set_vertex_buffer(0, self.world.vertex_buf.slice(..));
                pass.set_index_buffer(self.world.index_buf.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.world.index_count, 0, 0..1);
            }
            if let Some(land) = &self.land {
                land.draw(&mut pass);
                // The pieces, as a map is drawn: each by its own block and textures.
                for piece in self.pieces.iter().filter(|p| p.seen) {
                    pass.set_pipeline(&self.pipeline);
                    pass.set_bind_group(0, &piece.globals_bg, &[]);
                    pass.set_bind_group(1, &piece.world.textures_bg, &[]);
                    pass.set_vertex_buffer(0, piece.world.vertex_buf.slice(..));
                    pass.set_index_buffer(
                        piece.world.index_buf.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    pass.draw_indexed(0..piece.world.index_count, 0, 0..1);
                }
            }
            self.scenery.draw(&mut pass, &self.globals_bg);
            self.characters.draw(&mut pass, &self.globals_bg);
            if !self.entity_vertices.is_empty() {
                pass.set_pipeline(&self.entity_pipeline);
                pass.set_bind_group(0, &self.globals_bg, &[]);
                pass.set_vertex_buffer(0, self.entity_buf.slice(..));
                pass.draw(0..self.entity_vertices.len() as u32, 0..1);
            }
            // The land's sky, behind everything solid and before what is seen through.
            if let Some(land) = &self.land {
                land.draw_sky(&mut pass);
            }
            if self.fx_drawn > 0 {
                pass.set_pipeline(&self.fx_pipeline);
                pass.set_bind_group(0, &self.globals_bg, &[]);
                pass.set_vertex_buffer(0, self.fx_buf.slice(..));
                pass.draw(0..self.fx_drawn, 0..1);
            }
            match &doll {
                // The plates, then the doll (its own pass), then the rest.
                Some(_) => self.hud.draw_layers(&mut pass, 0, 0),
                None => self.hud.draw(&mut pass),
            }
        }
        if let Some((rect, _, draws)) = &doll
            && !draws.is_empty()
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("paperdoll"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.depth.clear()),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let (fw, fh) = (self.depth_size.0 as f32, self.depth_size.1 as f32);
            let x = rect.x.clamp(0.0, fw - 1.0).round();
            let y = rect.y.clamp(0.0, fh - 1.0).round();
            let w = rect.w.min(fw - x).max(1.0).round();
            let h = rect.h.min(fh - y).max(1.0).round();
            pass.set_viewport(x, y, w, h, 0.0, 1.0);
            pass.set_scissor_rect(x as u32, y as u32, w as u32, h as u32);
            self.characters.draw_dolls(&mut pass, &self.doll_globals_bg);
            // Their shadows after them: blended, and under the feet in the depth.
            if !self.doll_fx.verts.is_empty() {
                pass.set_pipeline(&self.fx_pipeline);
                pass.set_bind_group(0, &self.doll_globals_bg, &[]);
                pass.set_vertex_buffer(0, self.doll_fx_buf.slice(..));
                pass.draw(0..self.doll_fx.verts.len() as u32, 0..1);
            }
            // Back to the whole frame for the HUD's ink (LOOK.md 5).
            pass.set_viewport(0.0, 0.0, fw, fh, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, self.depth_size.0, self.depth_size.1);
            self.hud.draw_layers(&mut pass, 1, crate::hud::LAYERS - 1);
        } else if doll.is_some() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hud ink"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.depth.clear()),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.hud.draw_layers(&mut pass, 1, crate::hud::LAYERS - 1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_is_the_shaders_block_and_the_eye_is_found_in_the_matrix() {
        // globals.wgsl: a mat4x4 and eleven vec4, no padding between them.
        assert_eq!(std::mem::size_of::<Globals>(), 64 + 11 * 16);
        let fields = GLOBALS_WGSL.matches(": vec4<f32>,").count();
        assert_eq!(
            fields, 11,
            "globals.wgsl and `Globals` name the same vectors"
        );
        for (eye, yaw, pitch) in [
            (Vec3::new(-940.0, -660.0, 62.0), 32.0, 0.0),
            (Vec3::new(1100.0, 352.0, -300.0), 270.0, 40.0),
            (Vec3::ZERO, 0.0, -89.0),
        ] {
            let found = eye_of(view_proj(eye, yaw, pitch, 16.0 / 9.0));
            assert!((found - eye).length() < 0.05, "{eye} came back as {found}");
            let zoomed = eye_of(view_proj_zoomed(eye, yaw, pitch, 4.0 / 3.0, 4.0));
            assert!(
                (zoomed - eye).length() < 0.05,
                "{eye} zoomed came back as {zoomed}"
            );
        }
        // A projection with no eye (the paperdoll's may be flat) gives the origin, not NaN.
        let flat = glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -1.0, 1.0, 0.1, 9.0);
        assert_eq!(eye_of(flat), Vec3::ZERO);
    }

    #[test]
    fn a_maps_depth_is_what_it_was_and_lands_runs_the_other_way() {
        let map = Depth::Map;
        assert_eq!(
            (map.nearer(), map.nearer_or_same(), map.clear(), map.far()),
            (
                wgpu::CompareFunction::Less,
                wgpu::CompareFunction::LessEqual,
                1.0,
                8192.0
            )
        );
        let land = Depth::Land;
        assert_eq!(
            (land.nearer(), land.nearer_or_same(), land.clear()),
            (
                wgpu::CompareFunction::Greater,
                wgpu::CompareFunction::GreaterEqual,
                0.0
            )
        );
        // The map's projection is the one it always had.
        let fov = FOV_Y_DEG.to_radians();
        assert_eq!(
            map.projection(fov, 16.0 / 9.0),
            glam::camera::rh::proj::directx::perspective(fov, 16.0 / 9.0, 4.0, 8192.0)
        );
        // Land's: 1 at the near plane, 0 at the far one, and two faces a unit apart 4 km
        // off are still two depths (a map's range holds them 250 units apart there).
        let far = 160_000.0;
        let p = reversed(fov, 16.0 / 9.0, far);
        let depth = |d: f32| {
            let c = p * glam::Vec4::new(0.0, 0.0, -d, 1.0);
            c.z / c.w
        };
        assert!((depth(NEAR) - 1.0).abs() < 1e-6 && depth(far).abs() < 1e-9);
        for d in [3_200.0f32, 32_000.0, 128_000.0, 159_000.0] {
            assert!(
                depth(d) > depth(d + 1.0),
                "{d}: {} {}",
                depth(d),
                depth(d + 1.0)
            );
            assert!(depth(d) > 0.0 && depth(d) < 1.0);
        }
        // The eye is found in a land's matrix as it is in a map's.
        let eye = Vec3::new(-2208.0, 82880.0, 3904.0);
        let (sy, cy) = 271.5f32.to_radians().sin_cos();
        let vp = p * glam::camera::rh::view::look_to_mat4(eye, Vec3::new(cy, sy, 0.0), Vec3::Z);
        assert!((eye_of(vp) - eye).length() < 4.0, "{}", eye_of(vp));
    }

    #[test]
    fn a_map_without_air_is_drawn_as_before_and_one_with_it_lights_bodies_from_its_sun() {
        let none = Air::of(&gm_bsp::Atmosphere::default());
        assert_eq!(none, Air::NONE);
        assert_eq!(BodyLight::of(&none), BodyLight::PLAIN);
        let g = Globals::new(Mat4::IDENTITY, 2.0, &none, &BodyLight::PLAIN);
        assert_eq!(g.params, [2.0, 0.0, 0.0, 0.0]);
        assert_eq!((g.sun_dir[3], g.rim), (0.0, [0.0; 4]));

        let town = Air::of(&gm_bsp::Atmosphere {
            sky: Some(gm_bsp::atmosphere::Sky {
                zenith: [58.0 / 255.0, 112.0 / 255.0, 190.0 / 255.0],
                horizon: [232.0 / 255.0, 200.0 / 255.0, 160.0 / 255.0],
            }),
            sun: Some(gm_bsp::atmosphere::Sun {
                towards: gm_bsp::atmosphere::towards_sun(38.0, -52.0),
                color: [1.0, 226.0 / 255.0, 178.0 / 255.0],
            }),
            fog: Some(gm_bsp::atmosphere::Fog {
                density: 0.00012,
                color: [232.0 / 255.0, 200.0 / 255.0, 160.0 / 255.0],
            }),
        });
        // sRGB bytes become linear light: 232 of 255 is 0.807, not 0.910.
        assert!(
            (town.fog_color[0] - 0.807).abs() < 0.002,
            "{:?}",
            town.fog_color
        );
        let body = BodyLight::of(&town);
        let sun = gm_bsp::atmosphere::towards_sun(38.0, -52.0);
        assert!((body.key_dir - sun).length() < 1e-5, "the key is the sun");
        // The unlit side leans to the sky's blue, and no channel is brightened.
        assert!(body.fill_color[2] > body.fill_color[0] && body.fill_color[2] <= 1.0);
        // A sun on the horizon (the dusk of the title) still lights a body from above.
        let dusk = Air {
            sun: Some((gm_bsp::atmosphere::towards_sun(200.0, -12.0), [1.0; 3])),
            ..town
        };
        let key = BodyLight::of(&dusk).key_dir;
        assert!(key.z > 0.45 && (key.length() - 1.0).abs() < 1e-5, "{key}");
        let g = Globals::new(Mat4::IDENTITY, 2.0, &town, &body);
        assert_eq!(
            (g.params[1], g.params[2], g.sun_dir[3]),
            (0.00012, 1.0, 1.0)
        );
    }

    #[test]
    fn a_texture_array_never_has_a_count_the_gl_backend_takes_for_something_else() {
        for textures in 0..200usize {
            let layers = array_layers(textures);
            assert!(
                layers as usize >= textures,
                "{textures}: room for every texture"
            );
            assert!(
                layers >= 2,
                "{textures}: one layer is a plain texture there"
            );
            assert!(
                !layers.is_multiple_of(6),
                "{textures}: {layers} is a cube's count"
            );
            assert!(
                layers as usize <= textures.max(2) + 1,
                "{textures}: at most one spare"
            );
        }
        // The arena's seven stay seven; the town's twelve become thirteen.
        assert_eq!((array_layers(7), array_layers(12)), (7, 13));
    }

    #[test]
    fn the_array_is_laid_out_by_what_the_map_wears_and_what_the_gpu_takes() {
        use crate::art::Tier;
        let tile = Surface::Tile {
            name: "cobble".to_string(),
            average: [1, 2, 3],
        };
        let own = Surface::Pixels(vec![0; (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize]);
        let bc1 = TextureFormat::Bc1Srgb;
        // A map of its own pixels alone: 64 a side, RGBA, every level, as it always was.
        let p = ArrayPlan::of(std::slice::from_ref(&own), bc1, true, Tier::Hi);
        assert_eq!(
            (p.side, p.levels, p.compressed, p.tiles),
            (64, 7, false, false)
        );
        assert_eq!(p.texture_format(), wgpu::TextureFormat::Rgba8UnormSrgb);
        // A map that wears a tile, on a GPU that takes the files as they are.
        let wears = [tile, own];
        let p = ArrayPlan::of(&wears, bc1, true, Tier::Hi);
        assert_eq!((p.side, p.levels, p.compressed, p.hi), (512, 8, true, true));
        assert_eq!(p.texture_format(), wgpu::TextureFormat::Bc1RgbaUnormSrgb);
        let p = ArrayPlan::of(&wears, TextureFormat::Etc2Srgb, true, Tier::Hi);
        assert_eq!(p.texture_format(), wgpu::TextureFormat::Etc2Rgb8UnormSrgb);
        // The base tier (a CPU adapter, a browser today): the base chain alone.
        let p = ArrayPlan::of(&wears, bc1, true, Tier::Base);
        assert_eq!(
            (p.side, p.levels, p.compressed, p.hi),
            (256, 7, true, false)
        );
        // A GPU that takes neither format, or `--texture-format rgba`: the base chain
        // decoded, whatever the tier.
        let p = ArrayPlan::of(&wears, bc1, false, Tier::Hi);
        assert_eq!(
            (p.side, p.levels, p.compressed, p.hi),
            (256, 7, false, false)
        );
        assert_eq!(p.texture_format(), wgpu::TextureFormat::Rgba8UnormSrgb);
        assert_eq!(p.flat(4, [9, 8, 7]), [9, 8, 7, 255].repeat(16));
    }

    #[test]
    fn a_layer_of_one_colour_is_that_colour_in_either_format() {
        let colour = [200u8, 100, 48];
        for format in [TextureFormat::Bc1Srgb, TextureFormat::Etc2Srgb] {
            let plan = ArrayPlan {
                side: 256,
                levels: 7,
                format,
                compressed: true,
                hi: false,
                tiles: true,
            };
            let blocks = plan.flat(8, colour);
            assert_eq!(blocks.len(), 4 * 8);
            let rgba = match format {
                TextureFormat::Bc1Srgb => gm_model::bc1::decode(&blocks, 8, 8),
                TextureFormat::Etc2Srgb => gm_model::etc::decode(&blocks, 8, 8),
            };
            for px in rgba.chunks_exact(4) {
                for c in 0..3 {
                    assert!(px[c].abs_diff(colour[c]) <= 8, "{format:?}: {px:?}");
                }
                assert_eq!(px[3], 255);
            }
        }
        assert_eq!(
            mean_colour(&[10, 20, 30, 255, 30, 40, 50, 255]),
            [20, 30, 40]
        );
    }

    #[test]
    fn the_fog_is_the_rooms_the_eye_is_in_and_the_maps_outside() {
        let map = Air {
            fog_density: 0.0007,
            fog_color: [0.1, 0.1, 0.2],
            ..Air::NONE
        };
        let rooms = [gm_bsp::RoomFog {
            min: Vec3::new(0.0, 0.0, 0.0),
            max: Vec3::new(100.0, 100.0, 100.0),
            fog: gm_bsp::atmosphere::Fog {
                density: 0.002,
                color: [1.0, 1.0, 1.0],
            },
        }];
        assert_eq!(
            fog_at_eye(&map, &rooms, Vec3::new(50.0, 50.0, 50.0)),
            (0.002, [1.0; 3])
        );
        assert_eq!(
            fog_at_eye(&map, &rooms, Vec3::new(150.0, 50.0, 50.0)),
            (0.0007, [0.1, 0.1, 0.2])
        );
        assert_eq!(fog_at_eye(&map, &[], Vec3::ZERO), (0.0007, [0.1, 0.1, 0.2]));
    }

    /// The Classic style's pointer on a map and on land. The frame's
    /// view-projection is what a click is unprojected through (`View::last_vp`,
    /// `Rpg::ray`). Through a map's and through a land's the ray of the frame's middle
    /// begins at the eye and goes into the picture, the body in the middle of the frame
    /// is the one picked, and a click on the ground beside it is a walk to that ground.
    #[test]
    fn a_click_is_at_what_is_under_the_pointer_on_a_map_and_on_land() {
        use crate::rpg::{Body, Rpg};
        let world = gm_core::collide::BoxWorld::floor();
        let size = (1920.0f32, 1080.0f32);
        let fov = FOV_Y_DEG.to_radians();
        // A third person's eye 300 units up, a body 600 units off in the frame's middle.
        let eye = Vec3::new(0.0, 0.0, 300.0);
        let body = Body {
            id: 7,
            origin: Vec3::new(600.0, 0.0, 24.0),
            frame: gm_core::vocab::ArchetypeFrame::Striker,
            crouched: false,
            enemy: true,
            unhurt: false,
        };
        let towards = (body.capsule().center() - eye).normalize();
        let view = glam::camera::rh::view::look_to_mat4(eye, towards, Vec3::Z);
        let views = [
            ("map", Depth::Map.projection(fov, size.0 / size.1) * view),
            ("land", reversed(fov, size.0 / size.1, 160_000.0) * view),
        ];
        let mid = (size.0 * 0.5, size.1 * 0.5);
        let mut wrong = Vec::new();
        for (name, vp) in views {
            let (from, dir) = Rpg::ray(vp, size, mid).unwrap();
            let picked = Rpg::pick(&world, from, dir, &[body]).map(|b| b.id);
            // A click on the floor to the right of the body and nearer than it.
            let mut rpg = Rpg::new();
            let (g_from, g_dir) = Rpg::ray(vp, size, (mid.0 + 500.0, mid.1 + 300.0)).unwrap();
            rpg.press_on(&world, g_from, g_dir, None);
            let walk = rpg.walk;
            println!(
                "{name}: the ray begins {:.0} units from the eye and goes {:+.3} of the way the eye looks; picked {picked:?}; a click on the ground is a walk to {walk:?}",
                (from - eye).length(),
                dir.dot(towards),
            );
            if (from - eye).length() > 16.0 || dir.dot(towards) < 0.99 {
                wrong.push(format!("{name}: the ray"));
            }
            if picked != Some(7) {
                wrong.push(format!("{name}: the body under the pointer is not picked"));
            }
            if !walk.is_some_and(|g| g.distance(eye) < 1200.0 && g.z.abs() < 64.0) {
                wrong.push(format!("{name}: the walk goes to {walk:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
