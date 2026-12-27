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
    // x: the seconds since the land was opened, an hour round: the falls run by them.
    motion: vec4<f32>,
};

@group(0) @binding(0) var<uniform> land: Land;

// What a paint wears (land/wear.rs `GpuWear`; WORLD.md 8, "The land wears its tiles").
struct Wear {
    // rgb: the tint on the tile; a: the layer of `tiles`, or below 0 for none.
    tint: vec4<f32>,
    // rgb: the flat colour, linear; a: the units one repeat covers.
    flat: vec4<f32>,
    // x: the macro's repeat, units (0: none); y: its power; z: the edge's softness against
    // another kind (in the steep table, the strata's strength); w: bits: 1 open ground (its
    // own below the line, the high above), 2 wet low down, 8 to 15 the entry it wears under
    // the rule plus one, 16 to 23 its steep wear (255: its own tile).
    more: vec4<f32>,
};

// What the land wears (land/wear.rs `Block`).
struct Wears {
    // Rock: from and to which slope, degrees; the slope's noise; the strata's height.
    rock_rule: vec4<f32>,
    // Snow: from and to which height, units; the height's noise.
    snow_rule: vec4<f32>,
    // Snow off the steep: from and to which slope, degrees; the slope's noise.
    snow_off: vec4<f32>,
    // Open ground: high from and to which height, units; the height's noise.
    high_rule: vec4<f32>,
    // x, y: where the tiles fade into the flat colours, units (0, 0: never read); z: the
    // cells a tile's side; w: 1 where tiles are read.
    reach: vec4<f32>,
    // 1 where the land has rock, snow, open ground; w: the level of `tiles` a macro is
    // read at (32 texels a repeat).
    rules: vec4<f32>,
    // The wet ground's tint; from and to which height it is wet, units.
    wet: vec4<f32>,
    wet_range: vec4<f32>,
    snow: Wear,
    high: Wear,
    // What the steep rule lays over the ground: 0 the rule's rock, then the rows' own.
    steep: array<Wear, 8>,
    // By paint: what a cell of it wears.
    ground: array<Wear, 256>,
    // By layer: the tile's average colour, linear, and its luminance.
    means: array<vec4<f32>, 32>,
};

@group(0) @binding(1) var<uniform> wears: Wears;
@group(0) @binding(2) var tiles: texture_2d_array<f32>;
@group(0) @binding(3) var tile_sampler: sampler;
// Each tile's cells' kinds, a block a tile with a ring of its neighbours' (land.rs `KindAtlas`).
@group(0) @binding(4) var kinds: texture_2d<u32>;
// Noise, tiling every 256 texels (land.rs `noise_bytes`): x a value of 0 to 1 at each
// texel, y three octaves of such noise summed, its largest cell four texels: a noise is
// one filtered read, not a run of hashes.
@group(0) @binding(5) var noise_tex: texture_2d<f32>;
// The kinds are gathered four at a time, not filtered.
@group(0) @binding(6) var kind_sampler: sampler;
// Each tile's relief from the full heights, a block a tile (land.rs `relief_block`).
@group(0) @binding(7) var relief: texture_2d<f32>;
// The heights under the water of the tiles near the eye, a block a tile, a node a texel
// (land.rs `TileMesh::bed`, `Drawn::beds`; LOOK.md 15.9).
@group(0) @binding(8) var water_beds: texture_2d<u32>;

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// Value noise, 0 to 1, a cell of it a unit of `p`.
fn noise(p: vec2<f32>) -> f32 {
    return textureSampleLevel(noise_tex, tile_sampler, (p + 0.5) / 256.0, 0.0).x;
}

// Three octaves of value noise, 0 to 1, its largest cell a unit of `p`.
fn noise3(p: vec2<f32>) -> f32 {
    return textureSampleLevel(noise_tex, tile_sampler, (p * 4.0 + 0.5) / 256.0, 0.0).y;
}

// A tile seen from above at `at` (relative to the anchor), at a repeat of `repeat` units,
// `dx` and `dy` what `at` moves by across the pixel: the picture's x along x, its top to
// the north, as qbsp lays a floor.
fn from_above(layer: i32, repeat: f32, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let s = 1.0 / repeat;
    let o = fract(land.anchor.xy * s);
    let uv = vec2<f32>(at.x * s + o.x, -(at.y * s + o.y));
    let gx = vec2<f32>(dx.x, -dx.y) * s;
    let gy = vec2<f32>(dy.x, -dy.y) * s;
    return textureSampleGrad(tiles, tile_sampler, uv, layer, gx, gy).rgb;
}

// What `w` wears from above: its tile times its tint, times its macro (the same tile at a
// larger repeat, its luminance over its mean to a power, 0.5 to 1.5); or its flat colour.
fn worn(w: Wear, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    if (w.tint.a < 0.0) {
        return w.flat.rgb;
    }
    let layer = i32(w.tint.a);
    var c = from_above(layer, w.flat.a, at, dx, dy) * w.tint.rgb;
    if (w.more.x > 0.0) {
        c *= macro_of(layer, w, from_above_uv(w.more.x, at));
    }
    return c;
}

// Where a tile seen from above at a repeat of `repeat` units is read at `at`.
fn from_above_uv(repeat: f32, at: vec2<f32>) -> vec2<f32> {
    let s = 1.0 / repeat;
    let o = fract(land.anchor.xy * s);
    return vec2<f32>(at.x * s + o.x, -(at.y * s + o.y));
}

// A macro's factor: the tile's luminance at `uv` over its mean, to the wear's power, held
// to 0.5 to 1.5. It wants the tile's large light and dark alone, so it is read at a fixed
// coarse level (32 texels a repeat): no anisotropy, a few texels in the cache.
fn macro_of(layer: i32, w: Wear, uv: vec2<f32>) -> f32 {
    let t = textureSampleLevel(tiles, tile_sampler, uv, layer, wears.rules.w).rgb;
    return clamp(pow(luminance(t) / wears.means[layer].a, w.more.y), 0.5, 1.5);
}

// What a cell of paint `k` wears at height `z`: the entry it wears under the rule where
// it names one; open ground its own and the high by `high` (0 to 1); wet ground darker low
// down.
fn ground_worn(k: u32, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, high: f32, z: f32) -> vec3<f32> {
    let w = wears.ground[k];
    let bits = bitcast<u32>(w.more.w);
    let under = (bits >> 8u) & 255u;
    var d = w;
    if (under > 0u) {
        d = wears.ground[under - 1u];
    }
    var c: vec3<f32>;
    if ((bitcast<u32>(d.more.w) & 1u) != 0u && wears.rules.z > 0.0) {
        c = vec3<f32>(0.0);
        if (high < 1.0) {
            c += worn(d, at, dx, dy) * (1.0 - high);
        }
        if (high > 0.0) {
            c += worn(wears.high, at, dx, dy) * high;
        }
    } else {
        c = worn(d, at, dx, dy);
    }
    if ((bits & 2u) != 0u) {
        c *= mix(wears.wet.rgb, vec3<f32>(1.0), smoothstep(wears.wet_range.x, wears.wet_range.y, z));
    }
    return c;
}

// What the steep rule lays over a cell of paint `k`: an entry of the steep table, or 255.
fn steep_of(k: u32) -> u32 {
    return (bitcast<u32>(wears.ground[k].more.w) >> 16u) & 255u;
}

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

// A lit colour under `f` of the fog (LOOK.md 15.5, "The far faces"): its colour goes to the
// fog's as the share says, so that the far is cooler or greener as the zone's air is, and is
// that colour at the edge of what is drawn; its lightness goes half of that way and half by
// the ratio (the logarithms mixed), so that a face in the sun and one in the shade, or a pale
// tower and the dark wall behind it, keep more of their difference over the kilometres.
fn fogged(c: vec3<f32>, f: f32) -> vec3<f32> {
    let m = mix(c, land.fog_color.rgb, f);
    // (Within the first hundred metres or so the two ways differ by less than a level: the
    // grown cover and the near ground, most of a frame's pixels, are spared the power.)
    if (f < 0.02) {
        return m;
    }
    let lm = max(luminance(m), 1e-5);
    let lc = max(luminance(c), 1e-4);
    let kept = lc * pow(max(luminance(land.fog_color.rgb), 1e-4) / lc, f);
    return m * (mix(lm, kept, 0.5) / lm);
}

// A paint's sRGB bytes as light.
fn paint_light(bytes: vec3<u32>) -> vec3<f32> {
    let c = vec3<f32>(bytes) / 255.0;
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

// A corner of a tile's ground at one of its steps (land.rs `GroundVertex`), and the tile.
struct GroundIn {
    // x: its height in the tile's steps over the tile's base; y: its column and row among
    // the tile's nodes, a byte each.
    @location(0) at: vec2<u32>,
    // The x and y of its normal, which points up.
    @location(1) slope: vec2<f32>,
    // rgb: the paint of the cell north-east of it, sRGB; a: bit 0 1 on a skirt's lower
    // corner, bits 1 to 4 the steep rule's entry (15: their own tile), bits 5 to 7 how wet
    // it is beside water (land.rs `GroundVertex`).
    @location(2) paint: vec4<u32>,
    // The tile (an instance): its corner's x and y, its base, its height step.
    @location(3) corner: vec4<f32>,
    // x: how far its skirts hang; y: how far apart its nodes are.
    @location(4) more: vec4<f32>,
    // xy: where its relief's block begins, texels; z: 1 where it has one.
    @location(6) relief: vec4<f32>,
};

struct GroundOut {
    @builtin(position) clip: vec4<f32>,
    // The flat colour of the cells about the corner, blended across the triangle.
    @location(0) paint: vec3<f32>,
    @location(1) light: vec3<f32>,
    @location(2) fog: f32,
    // Where it is, relative to the anchor; its normal; where it is among the tile's cells.
    @location(3) rel: vec3<f32>,
    @location(4) normal: vec3<f32>,
    @location(5) cell: vec2<f32>,
    // Where the tile's block of kinds begins.
    @location(6) @interpolate(flat) block: vec2<f32>,
    // The rules' slow noises, read at the corners: the slope's (-1 to 1), how far the high
    // ground's line and the snow line move there, and how far the rock's beds are folded
    // up or down there, units.
    @location(7) wobble: vec4<f32>,
    // What the steep rule lays over the cells about the corner (far off): the steep
    // table's entry, or 255 where a cell keeps its own tile.
    @location(8) @interpolate(flat) steep: u32,
    // The rock's far macro at the corner: x its light (about 0.7 to 1.3), y how warm it is
    // (0 cool, 1 warm).
    @location(9) mass: vec2<f32>,
    // Where the relief is read, and 1 where the tile has one.
    @location(10) relief: vec3<f32>,
    // How wet it is beside water, 0 to 1 (LOOK.md 15.9).
    @location(11) wet: f32,
};

@vertex
fn vs_ground(in: GroundIn) -> GroundOut {
    let node = vec2<f32>(f32(in.at.y & 255u), f32(in.at.y >> 8u));
    let z = in.corner.z + f32(in.at.x) * in.corner.w - f32(in.paint.a & 1u) * in.more.x;
    let rel = vec3<f32>((in.corner.xy - land.anchor.xy) + node * in.more.y, z);
    let n = vec3<f32>(in.slope, sqrt(max(1.0 - dot(in.slope, in.slope), 0.0)));
    var out: GroundOut;
    out.clip = land.view_proj * vec4<f32>(rel, 1.0);
    out.paint = paint_light(in.paint.rgb);
    out.light = land_light(n);
    out.fog = land_fog(rel);
    out.rel = rel;
    out.normal = n;
    out.cell = node;
    out.block = in.more.zw;
    let steep = (in.paint.a >> 1u) & 15u;
    out.steep = select(steep, 255u, steep == 15u);
    out.wet = f32(in.paint.a >> 5u) / 7.0;
    let world = rel.xy + land.anchor.xy;
    // The beds are folded by two slow noises, of 600 m and of 2 km, by up to a bed and a
    // bed and a half: over a wall they dip and bend, and a level line is rare.
    let fold = (2.0 * noise(world / 19200.0 + 5.1) - 1.0) + 1.5 * (2.0 * noise(world / 64000.0 + 9.7) - 1.0);
    out.wobble = vec4<f32>(
        2.0 * noise(world / 1280.0) - 1.0,
        (2.0 * noise(world / 1920.0 + 7.7) - 1.0) * wears.high_rule.z,
        (2.0 * noise(world / 3840.0 + 3.3) - 1.0) * wears.snow_rule.z,
        fold * wears.rock_rule.w,
    );
    // The rock's far macro (LOOK.md 15.5, "The far faces"): its light by three octaves of
    // 700 m and its warmth by a noise of 1.5 km, in the land's frame, so that two walls, or
    // two buttresses of one, are not the same grey where the tiles are not read.
    out.mass = vec2<f32>(1.0 + 1.3 * (noise3(world / 22400.0 + 1.3) - 0.5), noise(world / 48000.0 + 4.4));
    // Texel `a` of the block stands at node 2a - 1.
    out.relief = vec3<f32>((in.relief.xy + node * 0.5 + 1.0) / vec2<f32>(textureDimensions(relief)), in.relief.z);
    return out;
}

// The kinds of the four cells whose middles surround the pixel, blended (the designer's
// rule for areas): each kind's weight by the pixel's place between the cells, raised or
// lowered by a noise of 3 m of its own, and worn as far as it comes within its softness
// of the strongest. Where all four are one kind, that kind.
// The relief at the pixel (LOOK.md 15.5, "The far faces"): the normal of the full heights
// across 16 m, and how far the ground lies under its surroundings 16 m off, units (a hollow
// above 0, a rib below); the vertices' normal and nothing where the tile has no relief.
fn relief_at(in: GroundOut, n: vec3<f32>) -> vec4<f32> {
    if (in.relief.z < 0.5) {
        return vec4<f32>(n, 0.0);
    }
    let t = textureSampleLevel(relief, tile_sampler, in.relief.xy, 0.0);
    let xy = t.xy * 2.0 - 1.0;
    return vec4<f32>(xy, sqrt(max(1.0 - dot(xy, xy), 0.0)), (t.z * 255.0 - 128.0) * 8.0);
}

// How much of the relief's hollows darken the rock at a distance: none within 256 m (a
// cut's notch near to read as a dark patch with an edge; the tile and the light carry the
// near), all of it from 768 m.
fn hollow_share(d: f32) -> f32 {
    return smoothstep(8192.0, 24576.0, d);
}

// What `areas` gives: the colour, and what the steep rule lays over the cells there (255
// where any of them keeps its own tile, else the highest entry they name).
struct Areas {
    colour: vec3<f32>,
    steep: u32,
};

fn areas(cell: vec2<f32>, block: vec2<f32>, at: vec2<f32>, world: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, high: f32, z: f32) -> Areas {
    let c = cell - 0.5;
    let i = floor(c);
    let f = c - i;
    let n = i32(wears.reach.z);
    let b = vec2<i32>(block) + clamp(vec2<i32>(i), vec2<i32>(-1), vec2<i32>(n - 1)) + vec2<i32>(1);
    // The four cells in one read: at the corner they share, (w, z, x, y) are the cells at
    // b, b + x, b + y and b + x + y.
    let g = textureGather(0, kinds, kind_sampler, (vec2<f32>(b) + 1.0) / vec2<f32>(textureDimensions(kinds)));
    let k0 = g.w;
    let k1 = g.z;
    let k2 = g.x;
    let k3 = g.y;
    if (k0 == k1 && k0 == k2 && k0 == k3) {
        return Areas(ground_worn(k0, at, dx, dy, high, z), steep_of(k0));
    }
    let steep = max(max(steep_of(k0), steep_of(k1)), max(steep_of(k2), steep_of(k3)));
    // A kind's weights together at its first corner; `live` where a corner is a kind's first.
    var w0 = (1.0 - f.x) * (1.0 - f.y);
    var w1 = f.x * (1.0 - f.y);
    var w2 = (1.0 - f.x) * f.y;
    var w3 = f.x * f.y;
    let live1 = k1 != k0;
    if (!live1) {
        w0 += w1;
    }
    var live2 = false;
    if (k2 == k0) {
        w0 += w2;
    } else if (live1 && k2 == k1) {
        w1 += w2;
    } else {
        live2 = true;
    }
    var live3 = false;
    if (k3 == k0) {
        w0 += w3;
    } else if (live1 && k3 == k1) {
        w1 += w3;
    } else if (live2 && k3 == k2) {
        w2 += w3;
    } else {
        live3 = true;
    }
    // Each kind's weight raised or lowered by a noise of 3 m of its own.
    let p = world / 96.0;
    let s0 = w0 + 0.55 * (noise3(p + seed(k0)) - 0.5);
    var s1 = -10.0;
    var s2 = -10.0;
    var s3 = -10.0;
    if (live1) {
        s1 = w1 + 0.55 * (noise3(p + seed(k1)) - 0.5);
    }
    if (live2) {
        s2 = w2 + 0.55 * (noise3(p + seed(k2)) - 0.5);
    }
    if (live3) {
        s3 = w3 + 0.55 * (noise3(p + seed(k3)) - 0.5);
    }
    let best = max(max(s0, s1), max(s2, s3));
    // A kind is worn as far as it comes within its softness of the strongest.
    var sum = vec3<f32>(0.0);
    var total = 0.0;
    let x0 = max(0.0, s0 - best + wears.ground[k0].more.z);
    if (x0 > 0.0) {
        sum += x0 * ground_worn(k0, at, dx, dy, high, z);
        total += x0;
    }
    if (live1) {
        let x1 = max(0.0, s1 - best + wears.ground[k1].more.z);
        if (x1 > 0.0) {
            sum += x1 * ground_worn(k1, at, dx, dy, high, z);
            total += x1;
        }
    }
    if (live2) {
        let x2 = max(0.0, s2 - best + wears.ground[k2].more.z);
        if (x2 > 0.0) {
            sum += x2 * ground_worn(k2, at, dx, dy, high, z);
            total += x2;
        }
    }
    if (live3) {
        let x3 = max(0.0, s3 - best + wears.ground[k3].more.z);
        if (x3 > 0.0) {
            sum += x3 * ground_worn(k3, at, dx, dy, high, z);
            total += x3;
        }
    }
    return Areas(sum / max(total, 1e-6), steep);
}

// Where a kind's own noise is read from.
fn seed(k: u32) -> vec2<f32> {
    return vec2<f32>(f32(k) * 17.13, f32(k) * 31.71);
}

// The rock's tile projected along the three axes and blended by the normal (sharpness 4),
// so that it does not stretch down a face; its macro along the axis the face looks most.
fn rock_worn(w: Wear, rel: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> vec3<f32> {
    if (w.tint.a < 0.0) {
        return w.flat.rgb;
    }
    let layer = i32(w.tint.a);
    let s = 1.0 / w.flat.a;
    let o = fract(land.anchor.xy * s);
    var b = abs(n);
    b = b * b;
    b = b * b;
    b = b / (b.x + b.y + b.z);
    var c = vec3<f32>(0.0);
    var used = 0.0;
    // Seen along x: the picture's x along y, its top up (the rock's streaks are upright).
    if (b.x > 0.02) {
        let uv = vec2<f32>(rel.y * s + o.y, -rel.z * s);
        c += b.x * textureSampleGrad(tiles, tile_sampler, uv, layer, vec2<f32>(dx.y, -dx.z) * s, vec2<f32>(dy.y, -dy.z) * s).rgb;
        used += b.x;
    }
    if (b.y > 0.02) {
        let uv = vec2<f32>(rel.x * s + o.x, -rel.z * s);
        c += b.y * textureSampleGrad(tiles, tile_sampler, uv, layer, vec2<f32>(dx.x, -dx.z) * s, vec2<f32>(dy.x, -dy.z) * s).rgb;
        used += b.y;
    }
    if (b.z > 0.02) {
        c += b.z * from_above(layer, w.flat.a, rel.xy, dx.xy, dy.xy);
        used += b.z;
    }
    c = c / max(used, 1e-6) * w.tint.rgb;
    if (w.more.x > 0.0) {
        let sm = 1.0 / w.more.x;
        var uv: vec2<f32>;
        if (b.z >= b.x && b.z >= b.y) {
            uv = from_above_uv(w.more.x, rel.xy);
        } else if (b.x >= b.y) {
            uv = vec2<f32>(rel.y * sm + fract(land.anchor.y * sm), -rel.z * sm);
        } else {
            uv = vec2<f32>(rel.x * sm + fract(land.anchor.x * sm), -rel.z * sm);
        }
        c *= macro_of(layer, w, uv);
    }
    return c;
}

// The rock's light by its beds and its runnels, 0.5 to 1.5 or so (LOOK.md 15.5, "The far
// faces"): the beds the rule's height apart, folded (`wobble.w`) and broken along the face
// every 400 m, at `strength` near and at two fifths of it from 3.5 km, so that they become
// a broad variation and not stripes; the runnels lighter ribs and darker gullies down the
// fall line, 24 m across and 180 m long, read along the axis the face looks least.
fn beds(in: GroundOut, n: vec3<f32>, world: vec2<f32>, strength: f32) -> f32 {
    let d = distance(in.rel, land.eye.xyz);
    let fade = 1.0 - 0.6 * smoothstep(32000.0, 112000.0, d);
    let along = dot(world, vec2<f32>(0.6, 0.8)) / 12800.0;
    let bed = noise3(vec2<f32>((in.rel.z + in.wobble.w) / wears.rock_rule.w, along));
    var b = n.xy * n.xy;
    b = b / max(b.x + b.y, 1e-4);
    let down = in.rel.z / 5760.0;
    let runnel = b.x * noise3(vec2<f32>(world.y / 768.0, down)) + b.y * noise3(vec2<f32>(world.x / 768.0, down + 0.37));
    return (1.0 + strength * fade * (bed - 0.5)) * (1.0 + 0.8 * (runnel - 0.5));
}

// Rock by steepness (banded by height) and snow by height, off the steepest faces, laid
// over `base`: their tiles as far as `far` (0 to 1) is under 1, their flat colours past it.
fn laid_over(base: vec3<f32>, in: GroundOut, n: vec3<f32>, world: vec2<f32>, far: f32, dx: vec3<f32>, dy: vec3<f32>, steep: u32, hollow: f32) -> vec3<f32> {
    var albedo = base;
    let slope = degrees(acos(clamp(n.z, -1.0, 1.0)));
    let jitter = in.wobble.x;
    // (A cell cut by hand or by water keeps its own tile on a steep face.)
    if (wears.rules.x > 0.0 && steep != 255u) {
        let r = smoothstep(wears.rock_rule.x, wears.rock_rule.y, slope + wears.rock_rule.z * jitter);
        if (r > 0.0) {
            let w = wears.steep[min(steep, 7u)];
            var rock = w.flat.rgb;
            if (far < 1.0) {
                rock = mix(rock_worn(w, in.rel, n, dx, dy), rock, far);
            }
            if (wears.rock_rule.w > 0.0) {
                rock *= beds(in, n, world, w.more.z);
            }
            // Its far macro, and darker as it steepens: ledges and slabs catch the light
            // and hold scree, sheer faces and the gullies' sides do not.
            let warmth = mix(vec3<f32>(0.94, 0.98, 1.06), vec3<f32>(1.07, 1.0, 0.9), in.mass.y);
            rock *= warmth * (in.mass.x * (1.12 - 0.3 * smoothstep(42.0, 78.0, slope)));
            // A gully's floor darker, a rib's crest lighter, by how far it lies under or over
            // the ground 16 m about it (to 12 m), far off (`hollow_share`).
            rock *= 1.0 - 0.3 * smoothstep(0.0, 384.0, hollow) + 0.1 * smoothstep(0.0, 384.0, -hollow);
            albedo = mix(albedo, rock, r);
        }
    }
    if (wears.rules.y > 0.0) {
        let off = smoothstep(wears.snow_off.x, wears.snow_off.y, slope + wears.snow_off.z * jitter);
        // Snow lies lower on what faces north and on what is gentle, higher on what faces the
        // sun and is steep (by up to 80 m and 50 m): the two sides of a rib, or of a gully,
        // keep it to different heights, and its edge is not a level line along a wall.
        let lie = 2560.0 * n.y + 4000.0 * (n.z - 0.6);
        let s = smoothstep(wears.snow_rule.x, wears.snow_rule.y, in.rel.z + in.wobble.z + lie) * (1.0 - off);
        if (s > 0.0) {
            var snow = wears.snow.flat.rgb;
            if (far < 1.0) {
                snow = mix(worn(wears.snow, in.rel.xy, dx.xy, dy.xy), snow, far);
            }
            albedo = mix(albedo, snow, s);
        }
    }
    return albedo;
}

// What wet ground is of its dry colour (LOOK.md 15.9): darker, a little cooler.
const WET_GROUND: vec3<f32> = vec3<f32>(0.56, 0.58, 0.63);

// The ground within the tiles' reach: its kinds' tiles blended, fading into the flat
// colours from `reach.x` to `reach.y`, rock and snow over them.
@fragment
fn fs_ground(in: GroundOut) -> @location(0) vec4<f32> {
    let dx = dpdx(in.rel);
    let dy = dpdy(in.rel);
    let world = in.rel.xy + land.anchor.xy;
    let d = distance(in.rel, land.eye.xyz);
    // The relief takes over from the vertices' normals from 64 to 256 m, where the steps
    // drawn grow coarser than its texels; the light with it, worked out at the pixel.
    let near_n = normalize(in.normal);
    let r = relief_at(in, near_n);
    let w = smoothstep(2048.0, 8192.0, d) * in.relief.z;
    let n = normalize(mix(near_n, r.xyz, w));
    var light = in.light;
    if (w > 0.0) {
        light = mix(in.light, land_light(n), w);
    }
    // 0 where the tiles are read, 1 where only the flat colours are.
    let far = select(1.0, smoothstep(wears.reach.x, wears.reach.y, d), wears.reach.w > 0.0);
    // Open ground: low below its line, high above it.
    var high = 0.0;
    if (wears.rules.z > 0.0) {
        high = smoothstep(wears.high_rule.x, wears.high_rule.y, in.rel.z + in.wobble.y);
    }
    var albedo = in.paint;
    var steep = in.steep;
    if (far < 1.0) {
        let a = areas(in.cell, in.block, in.rel.xy, world, dx.xy, dy.xy, high, in.rel.z);
        albedo = mix(a.colour, albedo, far);
        steep = a.steep;
    }
    albedo = laid_over(albedo, in, n, world, far, dx, dy, steep, r.w * hollow_share(d) * in.relief.z);
    albedo *= mix(vec3<f32>(1.0), WET_GROUND, in.wet);
    return vec4<f32>(fogged(albedo * light, in.fog), 1.0);
}

// The ground of a tile wholly past the tiles' reach (and all of it on an adapter that is
// a CPU): the flat colours, rock and snow over them, and nothing read but the noise. A
// pipeline of its own, so that its pixels do not pay for the near ground's registers.
@fragment
fn fs_ground_far(in: GroundOut) -> @location(0) vec4<f32> {
    let world = in.rel.xy + land.anchor.xy;
    // Lit by the relief of the full heights at the pixel, where the tile has one.
    let r = relief_at(in, normalize(in.normal));
    var light = in.light;
    if (in.relief.z > 0.5) {
        light = land_light(r.xyz);
    }
    let d = distance(in.rel, land.eye.xyz);
    let albedo = laid_over(in.paint, in, r.xyz, world, 1.0, vec3<f32>(0.0), vec3<f32>(0.0), in.steep, r.w * hollow_share(d));
    return vec4<f32>(fogged(albedo * mix(vec3<f32>(1.0), WET_GROUND, in.wet) * light, in.fog), 1.0);
}

// A corner of a face of a solid (land.rs `SolidVertex`), and the tile that draws it.
struct SolidIn {
    // x and y from the tile's corner, z as it is.
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec4<f32>,
    // rgb: the tint, 128 to the one, and a: the layer it wears; or rgb: its flat colour,
    // sRGB, and a: 255.
    @location(2) paint: vec4<u32>,
    @location(3) corner: vec4<f32>,
    @location(4) more: vec4<f32>,
    // Where it is on its tile, in repeats.
    @location(5) uv: vec2<f32>,
    // The tile's relief (unread here) and, in w, where its block of beds begins (land.rs
    // `BED_ROW`: x plus y times 8192, plus one; 0 where it has none).
    @location(6) relief: vec4<f32>,
};

struct SolidOut {
    @builtin(position) clip: vec4<f32>,
    // The flat colour, or the tint on the tile: the same over the face.
    @location(0) @interpolate(flat) colour: vec3<f32>,
    @location(1) light: vec3<f32>,
    @location(2) fog: f32,
    @location(3) uv: vec2<f32>,
    // The layer it wears, or below 0 for none.
    @location(4) @interpolate(flat) layer: i32,
    // What it is: a solid's face, still water, a fall, the pool broken at a fall's foot.
    @location(5) @interpolate(flat) kind: u32,
    // Where it is, relative to the anchor.
    @location(6) rel: vec3<f32>,
    // Of falling water: how steep its face is (0 level, 1 upright), and how far its face
    // runs from its lip to its foot, units.
    @location(7) @interpolate(flat) fallen: vec2<f32>,
    // Of water: where its tile's block of beds begins (x below 0: none), and the tile's base
    // and height step; where it is among the tile's nodes.
    @location(8) @interpolate(flat) bed: vec4<f32>,
    @location(9) node: vec2<f32>,
};

// What a corner is, by the last byte of its normal (land.rs `WATER`, `FOAM`, `SPRAY`); water
// whose face is steeper than 14 degrees is falling (whiter the steeper, a fall in full from
// about 60).
const SOLID: u32 = 0u;
const WATER: u32 = 1u;
const FOAM: u32 = 2u;
const FALL: u32 = 4u;
const STRIP: u32 = 5u;
// White water, linear: a little cool, never quite white.
const WHITE_WATER: vec3<f32> = vec3<f32>(0.80, 0.85, 0.88);

@vertex
fn vs_solid(in: SolidIn) -> SolidOut {
    let rel = vec3<f32>((in.corner.xy - land.anchor.xy) + in.pos.xy, in.pos.z);
    var out: SolidOut;
    out.clip = land.view_proj * vec4<f32>(rel, 1.0);
    out.kind = u32(round(in.normal.w * 127.0));
    // A strip of a low step's face is water, falling where it is steep (LOOK.md 15.9).
    let strip = out.kind == STRIP;
    if (strip) {
        out.kind = WATER;
    }
    // (Water wears no tile: its paint's last byte is free, and a fall's holds how far its
    // face runs from its lip to its foot, in half metres.)
    out.fallen = vec2<f32>(1.0 - abs(normalize(in.normal.xyz).z), f32(in.paint.a) * 16.0);
    if (out.kind == WATER && out.fallen.x > 0.03) {
        out.kind = FALL;
    }
    if (in.paint.a == 255u || out.kind != SOLID) {
        out.colour = paint_light(in.paint.rgb);
        out.layer = select(-1, -2, strip);
    } else {
        out.colour = vec3<f32>(in.paint.rgb) / 128.0;
        out.layer = i32(in.paint.a);
    }
    out.light = land_light(normalize(in.normal.xyz));
    out.fog = land_fog(rel);
    out.uv = in.uv;
    out.rel = rel;
    out.bed = vec4<f32>(-1.0, 0.0, in.corner.z, in.corner.w);
    let code = u32(in.relief.w + 0.5);
    if (code > 0u) {
        out.bed.x = f32((code - 1u) % 8192u);
        out.bed.y = f32((code - 1u) / 8192u);
    }
    out.node = in.pos.xy / in.more.y;
    return out;
}

// Falling water and the pool it breaks (LOOK.md 15.8), unlit by the tiles: a fall's face is
// streaks of white running down over dark glassy water, more of it white as it goes down and
// nearly all at its foot; the pool round the foot boils white, the white thinning out to the
// water's own colour at the edge of its band, so that the band has no edge on the pool.
// How white the pool is at a fall's foot (LOOK.md 15.8): never more than the band's cover
// times the boil, nowhere a sheet of it, and nothing at every edge of the band. Seen
// through over the water since LOOK.md 15.9.
fn foam_white(in: SolidOut) -> f32 {
    let t = land.motion.x;
    let cover = in.uv.x * pow(max(1.0 - in.uv.y, 0.0), 1.5);
    let p = (in.rel.xy + land.anchor.xy) / 40.0;
    let boil = 0.6 * noise(p + vec2<f32>(t * 0.23, -t * 0.19)) + 0.4 * noise(p * 2.3 - vec2<f32>(t * 0.31, t * 0.27));
    let broken = clamp(0.5 + 1.8 * (boil - 0.5), 0.0, 1.0);
    return clamp(cover * (0.3 + 1.1 * broken), 0.0, 1.0) * smoothstep(0.0, 0.3, cover);
}

fn falling(in: SolidOut) -> vec3<f32> {
    let t = land.motion.x;
    let water = in.colour * in.light;
    // White water is rough: it takes the dome and the sun as level ground does, whichever
    // way the fall faces.
    let rough = land_light(vec3<f32>(0.0, 0.0, 1.0));
    // Down the face: `uv.x` is how far round the outline, `uv.y` how far down from the lip,
    // units; the streaks run down at 6 to 8 m a second, and more of the water is white as it
    // goes down, most of it 10 m under the lip (or at the foot of a lower fall), dark threads
    // left between; rapids by how steep they are.
    let down = in.uv.y;
    let s1 = noise3(vec2<f32>(in.uv.x / 20.0, (t * 190.0 - down) / 150.0));
    let s2 = noise3(vec2<f32>(in.uv.x / 10.0 + 17.0, (t * 260.0 - down) / 70.0));
    let streak = clamp(0.5 + 2.2 * (0.65 * s1 + 0.35 * s2 - 0.5), 0.0, 1.0);
    let w = smoothstep(0.0, min(320.0, 0.8 * in.fallen.y), down);
    // The lip breaks white in tufts over its first metre, so that the top is no ruler's line.
    let lip = (1.0 - smoothstep(0.0, 40.0, down)) * smoothstep(0.4, 0.8, s2);
    let white = max(smoothstep(0.75 - 0.45 * w, 1.0 - 0.3 * w, streak), 0.8 * lip) * mix(0.25, 1.0, smoothstep(0.03, 0.5, in.fallen.x));
    // (The glassy water between the streaks gives back a little of the pale sky, as running
    // water on the flat does, LOOK.md 15.9: an opaque dark plate among it read as a board;
    // four tenths of it everywhere took the Spring's fall's streaks.)
    let horizon = land.sky_horizon.rgb * land.sky_horizon.rgb;
    let glassy = mix(water * (0.8 + 0.4 * s1), horizon, 0.15 * (1.0 - streak));
    return mix(glassy, WHITE_WATER * mix(in.light, rough, 0.6), white);
}

// A solid's face: its tile times its tint where tiles are read, the tile's average times
// the tint where they are not, or its flat colour.
@fragment
fn fs_solid(in: SolidOut) -> @location(0) vec4<f32> {
    let dx = dpdx(in.uv);
    let dy = dpdy(in.uv);
    if (in.kind == FALL) {
        return vec4<f32>(fogged(falling(in), in.fog), 1.0);
    }
    var albedo = in.colour;
    if (in.layer >= 0) {
        if (wears.reach.w > 0.0) {
            albedo = textureSampleGrad(tiles, tile_sampler, in.uv, in.layer, dx, dy).rgb * in.colour;
        } else {
            albedo = wears.means[in.layer].rgb * in.colour;
        }
    }
    return vec4<f32>(fogged(albedo * in.light, in.fog), 1.0);
}

// How deep the water at a pixel is, units: its level over the bed its tile's ground is
// drawn with, by the same two triangles a cell (land.rs `step_indices`); very deep where
// the tile's bed is not near enough to be read.
fn depth_at(in: SolidOut) -> f32 {
    if (in.bed.x < 0.0) {
        return 1.0e5;
    }
    let n = wears.reach.z;
    let i = clamp(floor(in.node), vec2<f32>(0.0), vec2<f32>(n - 1.0));
    let f = clamp(in.node - i, vec2<f32>(0.0), vec2<f32>(1.0));
    let b = vec2<i32>(in.bed.xy + i);
    let sw = f32(textureLoad(water_beds, b, 0).x);
    let se = f32(textureLoad(water_beds, b + vec2<i32>(1, 0), 0).x);
    let nw = f32(textureLoad(water_beds, b + vec2<i32>(0, 1), 0).x);
    let ne = f32(textureLoad(water_beds, b + vec2<i32>(1, 1), 0).x);
    var rise: f32;
    if (f.x >= f.y) {
        rise = sw + (se - sw) * f.x + (ne - se) * f.y;
    } else {
        rise = sw + (ne - nw) * f.x + (nw - sw) * f.y;
    }
    return in.rel.z - (in.bed.z + rise * in.bed.w);
}

// How much of the light from the bed the water takes a metre of the way through it.
const WATER_ABSORB: f32 = 2.4;
// The most of the sky the surface gives back, at the most glancing look: the water's own
// colour always stays in it, so that it is never paler than the sky it gives back.
const SKY_MOST: f32 = 0.65;
// How long one phase of the flow is carried along before it fades into the other, seconds.
const FLOW_PERIOD: f32 = 2.0;

// The lines of flow at `q` (the land's frame), drawn out along `along`: a noise read three
// times a metre and a half apart up the flow, averaged (not turned to the flow: a turned
// noise read 100 km from the frame's origin jumps where the way turns by a hair); 0 to 1.
fn flow_lines(q: vec2<f32>, along: vec2<f32>) -> f32 {
    let p = q / 24.0;
    let step = along * 2.0;
    return (noise3(p) + noise3(p - step) + noise3(p - 2.0 * step)) / 3.0;
}

// The slope of the water's ripple at `q`, x and y, about -0.5 to 0.5.
fn ripple(q: vec2<f32>, t: f32) -> vec2<f32> {
    let p = q / 56.0;
    return vec2<f32>(
        noise(p + vec2<f32>(t * 0.11, t * 0.07)) - noise(p * 1.7 - vec2<f32>(t * 0.09, -t * 0.13)),
        noise(p.yx + vec2<f32>(3.1, t * 0.1)) - noise(p.yx * 1.7 + vec2<f32>(-t * 0.12, 5.3)),
    );
}

// Still and running water, and the white at a fall's foot, seen through (LOOK.md 15.9).
// The bank: the water's own colour by how much of it there is between the eye and the bed
// (its depth, longer at a glancing look, bent by the surface so less than the eye's own
// slant), nothing where the bed comes up to its level, the line wavering by a few
// centimetres. Running water (its velocity in `uv`, units a second) carries lighter threads
// along its flow, faster where it runs faster, in two phases each carried for a stretch and
// faded into the other, so that no line shears where the speed changes; still water a slow
// ripple. The surface gives back the sky by the angle it is seen at (pale and much of it at
// a glancing look, little and deep looking down) and the sun in glints off its ripple; no
// reflection of the world.
@fragment
fn fs_water(in: SolidOut) -> @location(0) vec4<f32> {
    // What a pixel covers of the surface, units: the threads and the ripple fade as it
    // grows, where they would only shimmer.
    let footprint = length(fwidth(in.rel.xy));
    let fine = 1.0 - smoothstep(6.0, 24.0, footprint);
    let rough_light = land_light(vec3<f32>(0.0, 0.0, 1.0));
    if (in.kind == FOAM) {
        return vec4<f32>(fogged(WHITE_WATER * rough_light, in.fog), foam_white(in));
    }
    let t = land.motion.x;
    let world = in.rel.xy + land.anchor.xy;
    let waver = 0.05 * (noise(world / 48.0 + vec2<f32>(t * 0.07, 0.0)) - 0.5);
    let d = max(depth_at(in) / 32.0 + waver, 0.0);
    // A low step's strip lies a film over the lowest ground across it: where it stands well
    // over the ground at its sides (a low bank), nothing of it (G23's review: plates).
    let kept = select(1.0, 1.0 - smoothstep(0.45, 0.8, d), in.layer == -2);
    if (in.kind == FALL) {
        return vec4<f32>(fogged(falling(in), in.fog), kept);
    }
    let to_eye = land.eye.xyz - in.rel;
    let v = to_eye / max(length(to_eye), 1e-3);
    let path = d / mix(max(abs(v.z), 0.05), 1.0, 0.45);
    let own = (1.0 - exp(-WATER_ABSORB * path)) * smoothstep(0.0, 0.06, d);
    // The flow.
    let flow = in.uv;
    let speed = length(flow);
    let runs = speed > 1.0;
    let along = select(vec2<f32>(1.0, 0.0), flow / max(speed, 1.0), runs);
    let ph = fract(vec2<f32>(t / FLOW_PERIOD, t / FLOW_PERIOD + 0.5));
    let w = 1.0 - abs(2.0 * ph.x - 1.0);
    let q0 = world - flow * (ph.x * FLOW_PERIOD);
    let q1 = world - flow * (ph.y * FLOW_PERIOD) + vec2<f32>(371.0, 113.0);
    var threads = 0.0;
    var slope = ripple(world, t) * 0.12;
    if (runs) {
        let lines = mix(flow_lines(q1, along), flow_lines(q0, along), w);
        let fast = smoothstep(16.0, 48.0, speed);
        threads = smoothstep(0.54 - 0.06 * fast, 0.7, lines) * (0.3 + 0.4 * fast) * fine;
        slope = mix(ripple(q1, t), ripple(q0, t), w) * (0.2 + 0.2 * fast);
    }
    let edge = smoothstep(0.0, 0.12, d);
    let n = normalize(vec3<f32>(slope * edge * (0.3 + 0.7 * fine), 1.0));
    // The sky it gives back, and the sun's glints (none seen from under the water).
    let r = reflect(-v, n);
    // (The sky's own colour at the mirrored view's height, not the haze at the horizon's
    // foot: the pond at a glancing look read as ice, paler than the sky over it.)
    let stored = mix(land.sky_horizon.rgb, land.sky_zenith.rgb, pow(clamp(r.z, 0.0, 1.0), 0.45));
    let sky = stored * stored;
    let above = select(0.0, 1.0, to_eye.z > 0.0);
    // (A thread is where the running surface is ridged and catches more of the sky.)
    let sheen = 0.02 + 0.98 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0);
    let fresnel = min(sheen * 0.9 + threads * 0.3, SKY_MOST) * edge * above;
    let glint = pow(max(dot(r, land.sun_dir.xyz), 0.0), 300.0) * 3.0 * land.sun_dir.w * edge * above;
    // The water's own colour, a little white in the threads of fast water (they are on its
    // surface: as much of them shows over a shallow bed as over a deep one).
    let body = mix(in.colour * in.light, WHITE_WATER * rough_light * 0.75, threads * 0.4);
    let seen = max(own, threads * edge * 0.5);
    let a = 1.0 - (1.0 - seen) * (1.0 - fresnel);
    let c = (body * seen * (1.0 - fresnel) + sky * fresnel + land.sun_disc.rgb * glint) / max(a, 1e-3);
    return vec4<f32>(fogged(min(c, vec3<f32>(4.0)), in.fog), clamp(a + glint, 0.0, 1.0) * kept);
}

// The spray over a fall's foot (land.rs `SPRAY`): sheets standing crossed, seen through,
// a pale haze that is thickest low in the middle and gone at every edge, rising and
// billowing by the clock, lit as level ground and fogged as the land is.
struct SprayOut {
    @builtin(position) clip: vec4<f32>,
    // x: -1 to 1 across the sheet; y: 0 at its foot to 1 at its top.
    @location(0) uv: vec2<f32>,
    @location(1) light: vec3<f32>,
    @location(2) fog: f32,
    @location(3) rel: vec3<f32>,
};

@vertex
fn vs_spray(in: SolidIn) -> SprayOut {
    let rel = vec3<f32>((in.corner.xy - land.anchor.xy) + in.pos.xy, in.pos.z);
    var out: SprayOut;
    out.clip = land.view_proj * vec4<f32>(rel, 1.0);
    out.uv = in.uv;
    out.light = land_light(vec3<f32>(0.0, 0.0, 1.0));
    out.fog = land_fog(rel);
    out.rel = rel;
    return out;
}

@fragment
fn fs_spray(in: SprayOut) -> @location(0) vec4<f32> {
    let t = land.motion.x;
    let across = 1.0 - in.uv.x * in.uv.x;
    let shape = across * across * pow(max(1.0 - in.uv.y, 0.0), 1.6);
    let world = in.rel.xy + land.anchor.xy;
    let billow = noise3(vec2<f32>((world.x + world.y) / 96.0, (in.rel.z - t * 40.0) / 96.0));
    let a = clamp(shape * (0.75 + 1.1 * (billow - 0.5)), 0.0, 1.0) * 0.55;
    return vec4<f32>(fogged(WHITE_WATER * in.light, in.fog), a);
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
    return vec4<f32>(fogged(albedo.rgb * light, in.fog), 1.0);
}

// A model whose atlas is cut out (leaf cards): clear where the atlas is.
@fragment
fn fs_tree_cut(in: TreeOut, @builtin(front_facing) facing: bool) -> @location(0) vec4<f32> {
    let albedo = textureSample(tree_atlas, tree_sampler, in.uv);
    if (albedo.a < 0.5) { discard; }
    let light = select(in.back, in.front, facing);
    return vec4<f32>(fogged(albedo.rgb * light, in.fog), 1.0);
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
