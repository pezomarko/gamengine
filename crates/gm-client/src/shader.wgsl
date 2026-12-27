// World shader (LOOK.md 14): the diffuse texture array modulated by the lightmap atlas, the
// map's sky drawn where a face is sky, and its fog over everything else. No dynamic lighting.
// Two pairs of entry points: `vs_main`/`fs_main` work the air out at every pixel;
// `vs_plain`/`fs_plain` at every vertex, for an adapter that is a CPU (LOOK.md 14.6).

// `Globals` and `fog_at` are globals.wgsl, compiled before this text (render.rs).
// A piece standing on a land (WORLD.md 8; `params.w` 1) takes the land's air: the same share
// and colour of fog, and the lightness kept as the land keeps it (`land_air`); a map drawn
// alone (`params.w` 0) is drawn as it always was.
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

// The sky along a direction: the horizon's colour rising to the zenith's (both given as
// the screen stores them, their square roots, and blended so), with a grain of less than
// one step of an 8-bit channel by pixel, so that the slow gradient shows no bands; and the
// sun, a disc in a glow. Below the horizon it is the horizon's colour.
fn sky(dir: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let up = clamp(dir.z, 0.0, 1.0);
    let n = fract(sin(dot(floor(pixel), vec2<f32>(12.9898, 78.233))) * 43758.5453) - 0.5;
    let stored = mix(globals.sky_horizon.rgb, globals.sky_zenith.rgb, pow(up, 0.45))
        + vec3<f32>(n / 255.0);
    let s = max(dot(dir, globals.sun_dir.xyz), 0.0) * globals.sun_dir.w;
    return stored * stored + globals.sun_color.rgb * (pow(s, 180.0) * 1.2 + pow(s, 10.0) * 0.18);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let albedo = textureSample(diffuse, diffuse_sampler, in.uv, i32(in.layer & ~SKY_FLAG));
    let light = textureSample(lightmap, lightmap_sampler, in.lm_uv).rgb * globals.params.x;
    let to = in.world - globals.eye.xyz;
    let dist = length(to);
    if ((in.layer & SKY_FLAG) != 0u && globals.params.z > 0.5) {
        return vec4<f32>(sky(to / max(dist, 0.001), in.clip.xy), 1.0);
    }
    let fog = fog_at(in.world, globals.eye.xyz, globals.params.y);
    if (globals.params.w > 0.5) {
        return vec4<f32>(land_air(albedo.rgb * light, fog), 1.0);
    }
    return vec4<f32>(mix(albedo.rgb * light, globals.fog_color.rgb, fog), 1.0);
}

// A lit colour of a piece on a land under `f` of the fog, as land.wgsl `fogged` has the land's
// (LOOK.md 15.5, "The far faces"): its colour goes to the fog's by the share, its lightness
// half of that way and half by the ratio, so that a church and the hill it stands on keep the
// same difference of light and shade over the kilometres.
fn land_air(c: vec3<f32>, f: f32) -> vec3<f32> {
    let m = mix(c, globals.fog_color.rgb, f);
    if (f < 0.02) {
        return m;
    }
    let y = vec3<f32>(0.2126, 0.7152, 0.0722);
    let lm = max(dot(m, y), 1e-5);
    let lc = max(dot(c, y), 1e-4);
    let kept = lc * pow(max(dot(globals.fog_color.rgb, y), 1e-4) / lc, f);
    return m * (mix(lm, kept, 0.5) / lm);
}

// The plain air (LOOK.md 14.6): what a CPU adapter draws. The fog is worked out at each
// vertex and the pixels between take what lies between: nothing is added to a pixel of a
// wall or a floor but a blend. A pixel of sky costs two roots: its two colours blended by
// how high it is, with no sun and no grain.
struct VsPlain {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) lm_uv: vec2<f32>,
    @location(2) @interpolate(flat) layer: u32,
    // xyz: from the eye to this vertex; w: the fog over it.
    @location(3) mist: vec4<f32>,
};

@vertex
fn vs_plain(in: VsIn) -> VsPlain {
    var out: VsPlain;
    out.clip = globals.view_proj * vec4<f32>(in.pos, 1.0);
    out.uv = in.uv;
    out.lm_uv = in.lm_uv;
    out.layer = in.layer;
    let to = in.pos - globals.eye.xyz;
    out.mist = vec4<f32>(to, 1.0 - exp(-globals.params.y * length(to)));
    return out;
}

@fragment
fn fs_plain(in: VsPlain) -> @location(0) vec4<f32> {
    let albedo = textureSample(diffuse, diffuse_sampler, in.uv, i32(in.layer & ~SKY_FLAG));
    let light = textureSample(lightmap, lightmap_sampler, in.lm_uv).rgb * globals.params.x;
    if ((in.layer & SKY_FLAG) != 0u && globals.params.z > 0.5) {
        let to = in.mist.xyz;
        let up = clamp(to.z * inverseSqrt(max(dot(to, to), 0.000001)), 0.0, 1.0);
        let stored = mix(globals.sky_horizon.rgb, globals.sky_zenith.rgb, sqrt(up));
        return vec4<f32>(stored * stored, 1.0);
    }
    if (globals.params.w > 0.5) {
        return vec4<f32>(land_air(albedo.rgb * light, in.mist.w), 1.0);
    }
    return vec4<f32>(mix(albedo.rgb * light, globals.fog_color.rgb, in.mist.w), 1.0);
}
