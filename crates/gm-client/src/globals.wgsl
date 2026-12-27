// One block for every pass that draws into the world (render.rs `Globals`): the world's,
// the characters' and the entities' shaders are each compiled with this text before them.
struct Globals {
    view_proj: mat4x4<f32>,
    // x = lightmap scale, y = fog density per unit, z = 1 when the map draws a sky, w = 1 for
    // a piece standing on a land (shader.wgsl `land_air`).
    params: vec4<f32>,
    // The eye, in the world.
    eye: vec4<f32>,
    // Linear rgb.
    fog_color: vec4<f32>,
    // xyz towards the sun; w = 1 when the map has one.
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    // The sky's two colours as the screen stores them: the square roots of their light.
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    // The bodies' light (characters.rs): the direction towards the key, its colour, the
    // colour of the side it does not reach, and a rim (rgb; w = its exponent, 0 = none).
    key_dir: vec4<f32>,
    key_color: vec4<f32>,
    fill_color: vec4<f32>,
    rim: vec4<f32>,
};

// The share of fog between the eye and a point of the world.
fn fog_at(world: vec3<f32>, globals_eye: vec3<f32>, density: f32) -> f32 {
    return 1.0 - exp(-density * distance(world, globals_eye));
}
