// Scenery (LOOK.md 16): the models that stand in a map, drawn instanced: one draw a model,
// an instance a prop. A prop is lit by the map's own light where it stands (sampled once
// when the map is loaded: the instance's `light`) under the pass's key, the same wrap the
// bodies take, so a barrel sits in its street and a crate in the dungeon's dark is dark.
// Fogged per vertex, as bodies are.

// `Globals` and `fog_at` are globals.wgsl, compiled before this text (scenery.rs).
@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var atlas: texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler: sampler;

struct VsIn {
    // The model's vertex as the .gmm has it (the bones are not read).
    @location(0) pos: vec4<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) uv: vec2<f32>,
    // The instance: three rows of the matrix that takes the vertex (as stored, -1 to 1 an
    // axis) to the world, and the light where the prop stands.
    @location(3) row0: vec4<f32>,
    @location(4) row1: vec4<f32>,
    @location(5) row2: vec4<f32>,
    @location(6) light: vec4<f32>,
    // rgb: what the model's dyed cloth is dyed; w: 1 when it is.
    @location(7) dye: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // The shade of the side the normal is on, and of the other: a cloth, a leaf and an
    // awning are one layer seen from both sides.
    @location(1) front: vec3<f32>,
    @location(2) back: vec3<f32>,
    @location(3) fog: f32,
    @location(4) @interpolate(flat) dye: vec4<f32>,
};

// Half-lambert against the pass's key, the side it does not reach in the fill's colour:
// the bodies' own arithmetic (characters.rs), so a prop and a body side by side agree.
fn lit(n: vec3<f32>) -> vec3<f32> {
    let wrap = 0.5 + 0.5 * dot(n, globals.key_dir.xyz);
    return 0.45 * globals.fill_color.rgb + 0.55 * wrap * wrap * globals.key_color.rgb;
}

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let p = vec4<f32>(in.pos.xyz, 1.0);
    let world = vec3<f32>(dot(in.row0, p), dot(in.row1, p), dot(in.row2, p));
    // The matrix's columns are the prop's axes times the model's size along each: the
    // normal turns with the axes alone.
    let x = normalize(vec3<f32>(in.row0.x, in.row1.x, in.row2.x));
    let y = normalize(vec3<f32>(in.row0.y, in.row1.y, in.row2.y));
    let z = normalize(vec3<f32>(in.row0.z, in.row1.z, in.row2.z));
    let n = normalize(x * in.normal.x + y * in.normal.y + z * in.normal.z);
    var out: VsOut;
    out.clip = globals.view_proj * vec4<f32>(world, 1.0);
    out.uv = in.uv;
    out.front = in.light.rgb * lit(n);
    out.back = in.light.rgb * lit(-n);
    out.fog = fog_at(world, globals.eye.xyz, globals.params.y);
    out.dye = in.dye;
    return out;
}

@fragment
fn fs_main(in: VsOut, @builtin(front_facing) facing: bool) -> @location(0) vec4<f32> {
    let albedo = textureSample(atlas, atlas_sampler, in.uv);
    if (albedo.a < 0.5) { discard; }
    let shade = select(in.back, in.front, facing);
    var paint = albedo.rgb;
    if (in.dye.w > 0.5) {
        // A stall's banners are the one pure red of its atlas (in linear light nothing
        // else of it is past nine tenths red over green): they take the stall's colour,
        // their folds kept.
        let red = (albedo.r - albedo.g) / max(albedo.r, 0.001);
        let cloth = clamp((red - 0.9) * 15.0, 0.0, 1.0);
        paint = mix(paint, in.dye.rgb * min(albedo.r * 3.0, 1.0), cloth);
    }
    return vec4<f32>(mix(paint * shade, globals.fog_color.rgb, in.fog), 1.0);
}
