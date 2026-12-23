// World shader (LOOK.md 14): the diffuse texture array modulated by the lightmap atlas, the
// map's sky drawn where a face is sky, and its fog over everything else. No dynamic lighting.

// `Globals` and `fog_at` are globals.wgsl, compiled before this text (render.rs).
@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var diffuse: texture_2d_array<f32>;
@group(1) @binding(1) var diffuse_sampler: sampler;
@group(1) @binding(2) var lightmap: texture_2d<f32>;
@group(1) @binding(3) var lightmap_sampler: sampler;

// The high bit of a vertex's layer: the face is sky (world.rs `SKY_FLAG`).
const SKY_FLAG: u32 = 0x80000000u;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) lm_uv: vec2<f32>,
    @location(3) layer: u32,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) lm_uv: vec2<f32>,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) world: vec3<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip = globals.view_proj * vec4<f32>(in.pos, 1.0);
    out.uv = in.uv;
    out.lm_uv = in.lm_uv;
    out.layer = in.layer;
    out.world = in.pos;
    return out;
}

// The sky along a direction: the horizon's colour rising to the zenith's, and the sun, a
// disc in a glow. Below the horizon it is the horizon's colour, which is the fog's.
fn sky(dir: vec3<f32>) -> vec3<f32> {
    let up = clamp(dir.z, 0.0, 1.0);
    var c = mix(globals.sky_horizon.rgb, globals.sky_zenith.rgb, pow(up, 0.45));
    let s = max(dot(dir, globals.sun_dir.xyz), 0.0) * globals.sun_dir.w;
    c += globals.sun_color.rgb * (pow(s, 180.0) * 1.2 + pow(s, 10.0) * 0.18);
    return c;
}

// A grain of less than one step of an 8-bit channel, by pixel, laid on the colour as the
// screen stores it (its square root, nearly): a slow gradient shows no bands.
fn grained(c: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let n = fract(sin(dot(floor(pixel), vec2<f32>(12.9898, 78.233))) * 43758.5453) - 0.5;
    let stored = sqrt(max(c, vec3<f32>(0.0))) + vec3<f32>(n / 255.0);
    return stored * stored;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let albedo = textureSample(diffuse, diffuse_sampler, in.uv, i32(in.layer & ~SKY_FLAG));
    let light = textureSample(lightmap, lightmap_sampler, in.lm_uv).rgb * globals.params.x;
    let to = in.world - globals.eye.xyz;
    let dist = length(to);
    if ((in.layer & SKY_FLAG) != 0u && globals.params.z > 0.5) {
        return vec4<f32>(grained(sky(to / max(dist, 0.001)), in.clip.xy), 1.0);
    }
    let fog = fog_at(in.world, globals.eye.xyz, globals.params.y);
    return vec4<f32>(mix(albedo.rgb * light, globals.fog_color.rgb, fog), 1.0);
}
