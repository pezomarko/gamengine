// Land (WORLD.md 8, LOOK.md 14.8): the ground of a tile, the solids standing on it and the
// sky behind them. One block for the three (land.rs `Block`); positions are taken relative
// to the corner of the tile the eye is in, so that an f32 holds them 5 km from the origin.

struct Land {
    // The view-projection of positions relative to `anchor`, the depth reversed.
    view_proj: mat4x4<f32>,
    // The eye: x and y relative to `anchor`, z as it is.
    eye: vec4<f32>,
    // xy: the corner of the eye's tile, whole units.
    anchor: vec4<f32>,
    // rgb: the fog's colour, linear; w: its density a unit.
    fog_color: vec4<f32>,
    // x: where the fog begins to close on its own colour; y: where it has (the far plane);
    // z: how high over the horizon the sky is still the fog's colour (a sine); w: the
    // share of the sun's cosine over which a face that turns from the sun loses it.
    reach: vec4<f32>,
    // xyz towards the sun; w = 1 when the land has one.
    sun_dir: vec4<f32>,
    // What a face square to the sun takes of it, what one open to the whole dome takes of
    // the dome, and the least any face has: times the face's colour.
    sun_light: vec4<f32>,
    dome_light: vec4<f32>,
    min_light: vec4<f32>,
    // What the lit ground gives back to a face that looks down on all of it.
    bounce_light: vec4<f32>,
    // The drawn sun's colour, and the sky's two as the screen stores them (LOOK.md 14.3).
    sun_disc: vec4<f32>,
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    // The view's direction at the middle of the frame, and what a step to its right edge
    // and to its top edge add to it.
    sky_forward: vec4<f32>,
    sky_right: vec4<f32>,
    sky_up: vec4<f32>,
};

@group(0) @binding(0) var<uniform> land: Land;

// How much of a dome over the axis a face is open to, by its normal's share along that
// axis: three quarters when it faces it, three eighths when it stands square to it,
// nothing when it faces away (each of the dome's lights by half its cosine and a half).
fn open_to(along: f32) -> f32 {
    return (3.14159265 - acos(along)) / 6.2831853 + (1.0 + along) * 0.125;
}

// The world's one sun and its dome on a face of this normal, as `light` bakes them on a
// piece's face that nothing shades (WORLD.md 8): the sun by half its cosine and a half, on
// the faces turned to it (coming in over a few degrees, where `light` has a hard line); the dome by how much of it the face is open to; what the lit
// ground gives back by how much of the ground it looks down on; never less than the least
// light.
fn land_light(n: vec3<f32>) -> vec3<f32> {
    let c = dot(n, land.sun_dir.xyz);
    let turned = smoothstep(-land.reach.w, land.reach.w, c);
    let sun = land.sun_light.rgb * ((0.5 + 0.5 * c) * turned * land.sun_dir.w);
    let up = clamp(n.z, -1.0, 1.0);
    let lit = sun + land.dome_light.rgb * open_to(up) + land.bounce_light.rgb * open_to(-up);
    return max(lit, land.min_light.rgb);
}

// The share of fog over a point (relative to the anchor): the zone's thin fog, closing on
// its own colour over the last stretch before the far plane, so that the edge of what is
// drawn is never a line.
fn land_fog(rel: vec3<f32>) -> f32 {
    let d = distance(rel, land.eye.xyz);
    let thin = exp(-land.fog_color.w * d);
    return 1.0 - thin * (1.0 - smoothstep(land.reach.x, land.reach.y, d));
}

// A paint's sRGB bytes as light.
fn paint_light(bytes: vec3<u32>) -> vec3<f32> {
    let c = vec3<f32>(bytes) / 255.0;
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

struct LandOut {
    @builtin(position) clip: vec4<f32>,
    // The cell's or the face's colour: the first corner's, the same over the triangle.
    @location(0) @interpolate(flat) albedo: vec3<f32>,
    @location(1) light: vec3<f32>,
    @location(2) fog: f32,
};

// A corner of a tile's ground at one of its steps (land.rs `GroundVertex`), and the tile.
struct GroundIn {
    // x: its height in the tile's steps over the tile's base; y: its column and row among
    // the tile's nodes, a byte each.
    @location(0) at: vec2<u32>,
    // The x and y of its normal, which points up.
    @location(1) slope: vec2<f32>,
    // rgb: the paint of the cell north-east of it, sRGB; a: 1 on a skirt's lower corner.
    @location(2) paint: vec4<u32>,
    // The tile (an instance): its corner's x and y, its base, its height step.
    @location(3) corner: vec4<f32>,
    // x: how far its skirts hang; y: how far apart its nodes are.
    @location(4) more: vec4<f32>,
};

@vertex
fn vs_ground(in: GroundIn) -> LandOut {
    let node = vec2<f32>(f32(in.at.y & 255u), f32(in.at.y >> 8u));
    let z = in.corner.z + f32(in.at.x) * in.corner.w - f32(in.paint.a & 1u) * in.more.x;
    let rel = vec3<f32>((in.corner.xy - land.anchor.xy) + node * in.more.y, z);
    let n = vec3<f32>(in.slope, sqrt(max(1.0 - dot(in.slope, in.slope), 0.0)));
    var out: LandOut;
    out.clip = land.view_proj * vec4<f32>(rel, 1.0);
    out.albedo = paint_light(in.paint.rgb);
    out.light = land_light(n);
    out.fog = land_fog(rel);
    return out;
}

// A corner of a face of a solid (land.rs `SolidVertex`), and the tile that draws it.
struct SolidIn {
    // x and y from the tile's corner, z as it is.
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) paint: vec4<u32>,
    @location(3) corner: vec4<f32>,
    @location(4) more: vec4<f32>,
};

@vertex
fn vs_solid(in: SolidIn) -> LandOut {
    let rel = vec3<f32>((in.corner.xy - land.anchor.xy) + in.pos.xy, in.pos.z);
    var out: LandOut;
    out.clip = land.view_proj * vec4<f32>(rel, 1.0);
    out.albedo = paint_light(in.paint.rgb);
    out.light = land_light(normalize(in.normal.xyz));
    out.fog = land_fog(rel);
    return out;
}

@fragment
fn fs_land(in: LandOut) -> @location(0) vec4<f32> {
    return vec4<f32>(mix(in.albedo * in.light, land.fog_color.rgb, in.fog), 1.0);
}

// A tree (land/trees.rs): a scenery model of the pack drawn in instances, one draw a
// model or a model's crown. The model's block says how large it is as stored.
struct Growth {
    // xyz: the model's size along each axis, as stored (-1 to 1).
    scale: vec4<f32>,
};

@group(1) @binding(0) var tree_atlas: texture_2d<f32>;
@group(1) @binding(1) var tree_sampler: sampler;
@group(1) @binding(2) var<uniform> growth: Growth;

struct TreeIn {
    // The model's vertex as the .gmm has it (the bones are not read).
    @location(0) pos: vec4<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) uv: vec2<f32>,
    // The instance (trees.rs `Instance`): xyz its foot in the land's frame, w its scale;
    // the cosine and the sine of its yaw.
    @location(3) at: vec4<f32>,
    @location(4) turn: vec2<f32>,
};

struct TreeOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // The light on the side the normal is on, and on the other: a leaf is one layer seen
    // from both sides (scenery.wgsl).
    @location(1) front: vec3<f32>,
    @location(2) back: vec3<f32>,
    @location(3) fog: f32,
};

@vertex
fn vs_tree(in: TreeIn) -> TreeOut {
    let foot = vec3<f32>(in.at.xy - land.anchor.xy, in.at.z);
    let p = in.pos.xyz * growth.scale.xyz * in.at.w;
    let rel = foot + vec3<f32>(
        in.turn.x * p.x - in.turn.y * p.y,
        in.turn.y * p.x + in.turn.x * p.y,
        p.z,
    );
    let n = normalize(vec3<f32>(
        in.turn.x * in.normal.x - in.turn.y * in.normal.y,
        in.turn.y * in.normal.x + in.turn.x * in.normal.y,
        in.normal.z,
    ));
    var out: TreeOut;
    out.clip = land.view_proj * vec4<f32>(rel, 1.0);
    out.uv = in.uv;
    out.front = land_light(n);
    out.back = land_light(-n);
    out.fog = land_fog(rel);
    return out;
}

// An opaque model (a crown, a placeholder): no pixel is thrown away, so the depth test
// spares the hidden ones their shading.
@fragment
fn fs_tree(in: TreeOut, @builtin(front_facing) facing: bool) -> @location(0) vec4<f32> {
    let albedo = textureSample(tree_atlas, tree_sampler, in.uv);
    let light = select(in.back, in.front, facing);
    return vec4<f32>(mix(albedo.rgb * light, land.fog_color.rgb, in.fog), 1.0);
}

// A model whose atlas is cut out (leaf cards): clear where the atlas is.
@fragment
fn fs_tree_cut(in: TreeOut, @builtin(front_facing) facing: bool) -> @location(0) vec4<f32> {
    let albedo = textureSample(tree_atlas, tree_sampler, in.uv);
    if (albedo.a < 0.5) { discard; }
    let light = select(in.back, in.front, facing);
    return vec4<f32>(mix(albedo.rgb * light, land.fog_color.rgb, in.fog), 1.0);
}

// The sky: one triangle over the whole frame at the far depth, drawn where nothing else
// was. At the horizon and below it is the fog's colour, as the land's far edge is, and
// it becomes the sky's own over the first degrees above.
struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) dir: vec3<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: SkyOut;
    out.clip = vec4<f32>(p, 0.0, 1.0);
    out.dir = land.sky_forward.xyz + p.x * land.sky_right.xyz + p.y * land.sky_up.xyz;
    return out;
}

// The map's sky (shader.wgsl `sky`), by the land's block: the horizon's colour rising to
// the zenith's, the sun as a disc in a glow, and a grain against bands. The grain is the
// land's own. A land's sky is half the frame and rises slowly, so a step of the screen's
// eight bits is a band tens of pixels wide, and the sun's glow is rings of them. The map's
// grain (a sine of the pixel's place, half a step, added before the sun) left bands
// standing: its sine has lost its last digits a thousand pixels in, and what is added
// after it is not grained at all. Here the whole of the sky, haze and glow with it, is
// grained once, as the screen stores it, by a little over a step, with a noise that
// is even at any pixel.
@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.dir);
    let up = clamp(dir.z, 0.0, 1.0);
    let stored = mix(land.sky_horizon.rgb, land.sky_zenith.rgb, pow(up, 0.45));
    let s = max(dot(dir, land.sun_dir.xyz), 0.0) * land.sun_dir.w;
    let sky = stored * stored + land.sun_disc.rgb * (pow(s, 180.0) * 1.2 + pow(s, 10.0) * 0.18);
    let hazed = mix(land.fog_color.rgb, sky, smoothstep(0.0, land.reach.z, dir.z));
    let pixel = floor(in.clip.xy);
    let n = fract(52.9829189 * fract(dot(pixel, vec2<f32>(0.06711056, 0.00583715)))) - 0.5;
    let grained = max(sqrt(hazed) + vec3<f32>(n * 1.2 / 255.0), vec3<f32>(0.0));
    return vec4<f32>(grained * grained, 1.0);
}

// The plain air's sky (LOOK.md 14.6): the two colours by height, no sun, no grain.
@fragment
fn fs_sky_plain(in: SkyOut) -> @location(0) vec4<f32> {
    let up = clamp(in.dir.z * inverseSqrt(max(dot(in.dir, in.dir), 0.000001)), 0.0, 1.0);
    let stored = mix(land.sky_horizon.rgb, land.sky_zenith.rgb, sqrt(up));
    return vec4<f32>(mix(land.fog_color.rgb, stored * stored, smoothstep(0.0, land.reach.z, up)), 1.0);
}
