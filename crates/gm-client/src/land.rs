//! Land in the native client (WORLD.md 8, LOOK.md 14.8): a land's directory opened, its
//! ground and the solids standing on it drawn under the eye's zone's sky and fog, and the
//! world a body walks on. `--land DIR` in place of `--map`; a browser build holds none of it.
//!
//! - **What is read**: every tile, once, at the start, for the world a body walks on;
//!   those whose squares lie within the far plane of the start are meshed and drawn
//!   (WORLD.md 8: loading by the eye's place is a package of its own). A zone's land is
//!   meshed whole.
//! - **The ground** is a mesh a tile, at four steps: every node, every second, fourth and
//!   eighth, each step with vertices of its own (the mean flat colour of the cells about a
//!   node, the normals of the coarse surface) and an index buffer all tiles share. A step
//!   is chosen by how many pixels a cell of it covers. Round every step hangs a skirt as
//!   deep as the tile's edges ever stand off a coarser neighbour's, so no crack shows sky.
//! - **What it wears** (`wear`, CONTENT.md 16): near the eye a pixel reads the kinds of the
//!   four cells about it from one texture of every tile's kinds and blends their tiles from
//!   the land's texture array; rock and snow are laid over by steepness and height; past
//!   512 m only the flat colours are drawn, by a pipeline of their own.
//! - **The solids** are one mesh a tile: the faces `gm_land::shape` makes of each, in the
//!   paints of its look; one that crosses a tile's edge is drawn by the first tile that
//!   carries it.
//! - **Water** is each body's flat surface at its level, cut to the tiles whose ground
//!   dips under it, and a fall under an edge that stands over a lower body (`water`); it
//!   is part of its tile's solid mesh, in a paint of the palette, lit as level ground is.
//! - **A piece** is its map's own mesh and lightmap, drawn by the renderer as a map is
//!   (`Land::piece_meshes`, `Drawn::piece_view`).
//! - **The trees** are the tiles' instances of the manifest's models, drawn in bands by
//!   distance (`trees`).
//! - **The sky** is one triangle at the far depth, drawn after what is solid.
//! - **Positions** are a tile's own, and a tile is placed relative to the corner of the tile
//!   the eye is in (WORLD.md 3): 147,000 units from the origin an f32 is a 64th of a unit.
//! - **A map of nothing** stands where the client expects a map: no face, no leaf to be in,
//!   its entities the land's places, so every reader of a map's entities reads the land's
//!   (WORLD.md 2.5).

use std::collections::HashMap;
use std::path::Path;

use glam::{DMat4, DVec3, DVec4, Mat4, Vec3};
use gm_bsp::{Bsp, Entity};
use gm_land::file::{Look, TileData};
use gm_land::regions::{distance, inside};
use gm_land::{LandDir, LandWorld, Parts, Solid, Tile};

use crate::Error;
use crate::render::{Air, AirChoice, DEPTH_FORMAT, Depth, Gpu};
use crate::world::WorldMesh;

mod trees;
mod water;
mod wear;

/// How far land is drawn on a GPU, units: 5 km, the Bell Tower from the corner zones'
/// landmarks (WORLD.md 8).
pub const FAR: f32 = 160_000.0;
/// And on an adapter that is a CPU (WORLD.md 8, measured there).
pub const FAR_CPU: f32 = 96_000.0;
/// The frames' far plane is this many times the range the land is drawn in detail to,
/// and on a GPU the land is drawn on to it, a last ring of its coarsest step fogged into
/// the horizon (WORLD.md 8; the review's finding 3, the architect's decision of
/// 2026-12-26): no edge of it stands against the sky, and turning the head cuts nothing.
pub const RING: f32 = 1.8;
/// The share of the far plane's distance from which the fog closes on its own colour.
const CLOSING: f32 = 0.8;
/// The stretch of ground across a zone's line over which the air becomes the next zone's
/// (WORLD.md 2.4): 400 m, half of it either side.
const BAND: f64 = 12_800.0;
/// How high over the horizon the sky is still the fog's colour, as a sine: about 7 degrees.
const HAZE: f32 = 0.12;
/// A cell of the ground is drawn at the first step at which it covers this many pixels.
pub const CELL_PIXELS: f32 = 8.0;
/// The steps a tile's ground is drawn at: every node, every second, fourth, eighth.
const STEPS: usize = 4;
/// What a skirt hangs below the worst its edge stands off a coarser one, units.
const SKIRT_MARGIN: f32 = 8.0;
/// How far a tree may reach past its tile's square and over its ground, units: the
/// tallest model at the largest scale a file holds stands well within it.
const TREE_REACH: f64 = 4096.0;
/// The most cells a tile's side may have to be drawn: a step's corners and its skirts'
/// are named by a u16 (`step_indices`), (n + 1)² + 4 (n + 1) of them, which 254 cells pass
/// (review RV1, finding 6: they were taken to 255 and drawn wrong).
const MAX_CELLS: u32 = 253;
/// The paint of what has none: a tile without kinds, a solid without a look.
const NO_PAINT: [u8; 3] = [150, 150, 150];
/// How far inside a zone's line a body stands before it is in that zone for what the
/// game says (`zone_said`), units: four metres.
const ZONE_EDGE: f64 = 128.0;

/// The zone a body at `(x, y)` is in for what the game says of it (WORLD.md 2.4: its name
/// in a banner on entering, the corner's line): the key of the zone that holds the point,
/// once the point is `ZONE_EDGE` units inside that zone's line. Nearer a line than that,
/// or outside every zone, the body is where it `was`, if that is a zone of this land: a
/// body that stands on a line or walks along it is in one zone, and a zone's name is
/// said once on entering. With no zone to have been in, the one that holds the point;
/// `None` outside every zone.
pub fn zone_said<'a>(
    zones: &'a [gm_land::regions::Zone],
    x: f32,
    y: f32,
    was: &str,
) -> Option<&'a str> {
    let was = zones.iter().find(|z| z.key == was);
    match gm_land::regions::zone_at(zones, x, y) {
        Some(at) if at.distance >= ZONE_EDGE || was.is_none() => Some(&zones[at.zone].key),
        _ => was.map(|z| z.key.as_str()),
    }
}

/// The world's one sun and its dome as they light a face nothing shades (WORLD.md 8): what
/// `light` bakes from the same keys on a piece (`_sunlight`, `_sunlight2`, `light` and their
/// colours), as multipliers of a face's colour (a lightmap's byte over 127.5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub towards: Vec3,
    pub sun: [f32; 3],
    pub dome: [f32; 3],
    pub least: [f32; 3],
    /// What the lit ground gives back to a face that looks down on all of it.
    pub bounce: [f32; 3],
}

/// The share of its light that the ground gives back to what stands on it: `light`'s one
/// bounce at its scale of 1.5 (the maps' `_bouncescale`) off a ground a third bright. It
/// is what lifts a wall turned from the sun off the least light; on a piece `light` adds
/// it only where the ground beside the wall is in the sun, and land has no shadow yet.
const BOUNCE: f32 = 0.5;

/// `light` gives a face turned to the sun at least half the sun and one turned from it
/// none: on rounded ground that is a hard line along the cells where the land turns away.
/// The sun comes in over this much of the cosine either side of that line instead.
const TERMINATOR: f32 = 0.1;

/// How much of a dome over an axis a face is open to (land.wgsl `open_to`).
fn open_to(along: f32) -> f32 {
    let along = along.clamp(-1.0, 1.0);
    (std::f32::consts::PI - along.acos()) / std::f32::consts::TAU + (1.0 + along) * 0.125
}

impl Light {
    /// Nothing said: every face at its own colour.
    const PLAIN: Light = Light {
        towards: Vec3::Z,
        sun: [0.0; 3],
        dome: [0.0; 3],
        least: [1.0; 3],
        bounce: [0.0; 3],
    };

    /// From an air's keys (a zone's, as a map's worldspawn has them).
    fn of(air: &Entity) -> Option<Light> {
        let sun = gm_bsp::atmosphere::atmosphere_in(std::slice::from_ref(air)).sun?;
        let rgb = |key: &str, or: [f32; 3]| -> [f32; 3] {
            let n: Vec<f32> = air
                .get(key)
                .map(|v| {
                    v.split_whitespace()
                        .filter_map(|p| p.parse().ok())
                        .collect()
                })
                .unwrap_or_default();
            match n[..] {
                [r, g, b] => [r / 255.0, g / 255.0, b / 255.0],
                _ => or,
            }
        };
        // `light` halves every value it is given (its range scale), and a lightmap's byte
        // is doubled when it is drawn: a value over 255 is the multiplier.
        let scaled = |value: f32, colour: [f32; 3]| colour.map(|c| c * value / 255.0);
        let mut light = Light {
            towards: sun.towards,
            sun: scaled(
                air.f32("_sunlight").unwrap_or(0.0),
                rgb("_sunlight_color", [1.0; 3]),
            ),
            dome: scaled(
                air.f32("_sunlight2").unwrap_or(0.0),
                rgb("_sunlight2_color", [1.0; 3]),
            ),
            // The least light is not halved (it is no light's: it is where the map stops).
            least: scaled(
                2.0 * air.f32("light").unwrap_or(0.0),
                rgb("_minlight_color", [1.0; 3]),
            ),
            bounce: [0.0; 3],
        };
        light.bounce = light.on(Vec3::Z).map(|c| c * BOUNCE);
        Some(light)
    }

    /// The light on a face of unit normal `n`: the shader's `land_light`.
    pub fn on(&self, n: Vec3) -> [f32; 3] {
        let c = n.dot(self.towards);
        let edge = ((c + TERMINATOR) / (2.0 * TERMINATOR)).clamp(0.0, 1.0);
        let sun = (0.5 + 0.5 * c) * edge * edge * (3.0 - 2.0 * edge);
        let (open, below) = (open_to(n.z), open_to(-n.z));
        [0, 1, 2].map(|k| {
            (self.sun[k] * sun + self.dome[k] * open + self.bounce[k] * below).max(self.least[k])
        })
    }
}

/// The zones' lines and airs, and the world's light.
#[derive(Clone, Debug)]
pub struct Airs {
    zones: Vec<(Vec<[i32; 2]>, Air)>,
    pub light: Light,
}

impl Airs {
    fn of(zones: &[gm_land::regions::Zone]) -> Airs {
        let light = zones
            .iter()
            .find_map(|z| Light::of(&z.worldspawn()))
            .unwrap_or(Light::PLAIN);
        let zones = zones
            .iter()
            .map(|z| {
                let air = gm_bsp::atmosphere::atmosphere_in(&[z.worldspawn()]);
                (z.outline.clone(), Air::of(&air))
            })
            .collect();
        Airs { zones, light }
    }

    /// The air over `(x, y)` (WORLD.md 2.4): the zone's the point is in; within the band
    /// about a line, a blend with the zone across it by the distance from the line, half
    /// and half on the line itself; outside every zone, the nearest zone's.
    pub fn at(&self, x: f32, y: f32) -> Air {
        let mut nearest: Option<(f64, &Air)> = None;
        let mut parts: Vec<(f64, &Air)> = Vec::new();
        for (outline, air) in &self.zones {
            let d = distance(outline, x, y);
            let signed = if inside(outline, x, y) { -d } else { d };
            if nearest.is_none_or(|(n, _)| signed < n) {
                nearest = Some((signed, air));
            }
            let weight = (0.5 - signed / BAND).clamp(0.0, 1.0);
            if weight > 0.0 {
                parts.push((weight, air));
            }
        }
        match (parts.is_empty(), nearest) {
            (false, _) => blend(&parts),
            (true, Some((_, air))) => *air,
            (true, None) => Air::NONE,
        }
    }
}

/// Airs blended by their weights: the fog, the sky's two colours and the sun's colour as
/// light; the sun's place is the first's (the world has one sun).
fn blend(parts: &[(f64, &Air)]) -> Air {
    let total: f64 = parts.iter().map(|(w, _)| w).sum();
    let mean = |of: &dyn Fn(&Air) -> Option<[f32; 3]>| -> Option<[f32; 3]> {
        let mut sum = [0f64; 3];
        for (w, air) in parts {
            let c = of(air)?;
            for k in 0..3 {
                sum[k] += w * c[k] as f64;
            }
        }
        Some(sum.map(|c| (c / total) as f32))
    };
    let density: f64 = parts.iter().map(|(w, a)| w * a.fog_density as f64).sum();
    let sky = mean(&|a| a.sky.map(|s| s.0)).zip(mean(&|a| a.sky.map(|s| s.1)));
    let sun = parts[0]
        .1
        .sun
        .map(|s| s.0)
        .zip(mean(&|a| a.sun.map(|s| s.1)));
    Air {
        fog_density: (density / total) as f32,
        fog_color: mean(&|a| Some(a.fog_color)).unwrap_or([0.0; 3]),
        sky,
        sun,
    }
}

/// The air's sound of the zone `key` (SOUND.md 3), as the zone's air names it: the
/// `gm_ambience` a map's worldspawn has (`wind`, `murmur,wind`). What is heard while a body
/// stands in that zone; `None` where the zone names none, or is none of these.
pub fn zone_ambience<'a>(zones: &'a [gm_land::regions::Zone], key: &str) -> Option<&'a str> {
    let zone = zones.iter().find(|z| z.key == key)?;
    let named = zone.air.iter().find(|(k, _)| k == "gm_ambience")?;
    Some(named.1.as_str())
}

/// The music of the zone `key` (MUSIC.md 11), as the zone's air names it: the `gm_music`
/// and `gm_danger` a map's worldspawn has, read by the map's own reader. A zone that names
/// none, or is none of these, has none.
pub fn zone_music(zones: &[gm_land::regions::Zone], key: &str) -> gm_bsp::MapMusic {
    zones
        .iter()
        .find(|z| z.key == key)
        .map(|z| gm_bsp::music::music_in(&[z.worldspawn()]))
        .unwrap_or_default()
}

/// How long a body takes to dissolve in when the zone first sends it, and out when the
/// zone lets it go, seconds.
const DISSOLVE_SECS: f32 = 0.25;

/// The other bodies of a zone on land at the edge of what the zone sends (WORLD.md 6 and
/// 8). Under an open sky a client is sent the nearest bodies within a radius; one that
/// comes into that or goes out of it would stand there, or be gone, from one frame to the
/// next. Here each body has a share of itself that is drawn: it rises to the whole over
/// `DISSOLVE_SECS` from the frame the body is first sent, and falls to nothing as fast
/// once the body is sent no more, while what was last kept of it (`T`: its drawing, its
/// way) is still handed back; a body sent again while it dissolves goes on from the share
/// it has. What the zone sends is not changed: a body is not kept longer than its
/// dissolve, and a pop becomes a dissolve, no more.
#[derive(Clone, Debug)]
pub struct Edge<T> {
    stays: HashMap<u32, Stay<T>>,
    frame: u64,
}

#[derive(Clone, Debug)]
struct Stay<T> {
    share: f32,
    kept: T,
    /// The frame it was last sent in, and the seconds since.
    seen: u64,
    gone_for: f32,
}

impl<T> Default for Edge<T> {
    fn default() -> Edge<T> {
        Edge {
            stays: HashMap::new(),
            frame: 0,
        }
    }
}

impl<T: Clone> Edge<T> {
    /// A frame of the zone begins.
    pub fn begin(&mut self) {
        self.frame += 1;
    }

    /// Nobody is kept: the zone was left, or is not a land's.
    pub fn clear(&mut self) {
        self.stays.clear();
    }

    /// The body `key` is sent in this frame, `dt` seconds after the last: what is kept
    /// of it, and the share of it that is drawn.
    pub fn sent(&mut self, key: u32, kept: T, dt: f32) -> f32 {
        let stay = self.stays.entry(key).or_insert_with(|| Stay {
            share: 0.0,
            kept: kept.clone(),
            seen: 0,
            gone_for: 0.0,
        });
        stay.share = (stay.share + dt / DISSOLVE_SECS).min(1.0);
        stay.kept = kept;
        stay.seen = self.frame;
        stay.gone_for = 0.0;
        stay.share
    }

    /// The bodies that were sent and are not in this frame: for each what was kept of
    /// it, the seconds since it was last sent and the share of it still drawn. One whose
    /// share has come to nothing is forgotten.
    pub fn gone(&mut self, dt: f32) -> Vec<(u32, T, f32, f32)> {
        let frame = self.frame;
        let mut out = Vec::new();
        self.stays.retain(|&key, stay| {
            if stay.seen == frame {
                return true;
            }
            stay.share -= dt / DISSOLVE_SECS;
            stay.gone_for += dt;
            if stay.share <= 0.0 {
                return false;
            }
            out.push((key, stay.kept.clone(), stay.gone_for, stay.share));
            true
        });
        out.sort_by_key(|g| g.0);
        out
    }
}

/// A corner of a tile's ground at one step (land.wgsl `GroundIn`): 12 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct GroundVertex {
    /// Its height in the tile's steps over the tile's base.
    rise: u16,
    /// Its column and row among the tile's nodes, a byte each.
    node: u16,
    /// The x and y of its unit normal, which points up.
    slope: [i16; 2],
    /// The mean flat colour of the cells about it at this step, sRGB; the last byte's low
    /// bit is 1 on a skirt's lower corner, its others what the steep rule lays over the
    /// cells about it (`wear::Wears::steep_of`, 127 for their own tile).
    paint: [u8; 4],
}

/// A corner of a solid's face (land.wgsl `SolidIn`): 28 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct SolidVertex {
    /// x and y from the corner of the tile that draws it, z as it is.
    pos: [f32; 3],
    normal: [i8; 4],
    /// The tint (`wear::TINT_ONE` to the one) and the layer of the land's tiles it wears;
    /// or its flat colour, sRGB, and `wear::NO_LAYER`.
    paint: [u8; 4],
    /// Where it is on its tile, in repeats.
    uv: [f32; 2],
}

/// A tile as the shader is told of it, an instance: 32 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct TileInstance {
    /// Its corner's x and y, its base and its height step, units.
    corner: [f32; 4],
    /// How far its skirts hang, and how far apart its nodes are.
    more: [f32; 4],
}

/// A solid drawn only when the eye is farther than its distance (WORLD.md 14, "Drawn near,
/// drawn far": a building's box, its model drawn near).
#[derive(Clone, Copy, Debug, PartialEq)]
struct FarSolid {
    /// Its run of its tile's solid indices.
    first: u32,
    count: u32,
    /// The middle of its footprint at its base: x and y from the tile's corner, z as it is.
    at: [f32; 3],
    /// From how far off it is drawn, units.
    beyond: f32,
    /// The model that stands for it near: that of the instance with a reach whose foot is
    /// at its point (within `SAME_FOOT`); none where no instance is.
    model: Option<u8>,
}

/// How near a model's foot must stand to a solid drawn only far for the model to be
/// what stands for the solid near, units: 2 m.
const SAME_FOOT: f32 = 64.0;

/// The runs of a tile's solid indices a frame draws for an eye at `eye` (relative to the
/// tile's corner): those drawn at every distance, then each solid drawn only far whose
/// point the eye is farther from than its distance, runs that meet made one. `reach`
/// says how far a solid's model is drawn this frame (no further than the adapter's
/// crown band; none where the model is not drawn: no trees, a model the pack lacks, no
/// model at its foot): a solid is hidden only where its model stands for it (review RV4,
/// finding 1: between the two neither was drawn).
fn push_shown_runs(
    always: u32,
    far: &[FarSolid],
    eye: DVec3,
    reach: impl Fn(Option<u8>) -> f32,
    mut push: impl FnMut(u32, u32),
) {
    // A run is pushed once the next does not meet it (review RV4, F6: no list a tile a
    // frame).
    let mut run: Option<(u32, u32)> = (always > 0).then_some((0, always));
    for f in far {
        let at = DVec3::new(f.at[0] as f64, f.at[1] as f64, f.at[2] as f64);
        if at.distance(eye) <= f.beyond.min(reach(f.model)) as f64 {
            continue;
        }
        run = match run {
            Some((first, count)) if first + count == f.first => Some((first, count + f.count)),
            Some((first, count)) => {
                push(first, count);
                Some((f.first, f.count))
            }
            None => Some((f.first, f.count)),
        };
    }
    if let Some((first, count)) = run {
        push(first, count);
    }
}

/// The same runs as a list (the tests').
#[cfg(test)]
fn shown_runs(
    always: u32,
    far: &[FarSolid],
    eye: DVec3,
    reach: impl Fn(Option<u8>) -> f32,
) -> Vec<(u32, u32)> {
    let mut runs = Vec::new();
    push_shown_runs(always, far, eye, reach, |first, count| {
        runs.push((first, count))
    });
    runs
}

/// One tile's meshes, before they are on the GPU.
struct TileMesh {
    at: [i32; 2],
    instance: TileInstance,
    /// The lowest and the highest its ground reaches, its skirts with it.
    low: f32,
    high: f32,
    /// The vertices of its four steps, one step after the other, and where each begins.
    ground: Vec<GroundVertex>,
    first: [u32; STEPS],
    /// Its own indices at each step, where it has holes: the cells a piece stands in are
    /// not drawn.
    holed: Option<[Vec<u16>; STEPS]>,
    solids: Vec<SolidVertex>,
    solid_indices: Vec<u32>,
    /// How many of those indices are drawn at every distance (the solids drawn at every
    /// distance, the water), and the solids after them drawn only far.
    always: u32,
    far: Vec<FarSolid>,
    /// What its solids reach: x and y from its corner, z as it is.
    solid_bounds: ([f32; 3], [f32; 3]),
    solids_made: usize,
    /// The triangles of water among them, and how many falls they hold.
    water_triangles: usize,
    falls: usize,
    /// The scenery placed by rule that stands on it.
    grove: trees::Grove,
    /// Its cells' kinds with a ring of its neighbours' round them, (cells + 2) a side,
    /// row by row from the south-west (a kind of no tile held: the nearest of its own).
    kinds: Vec<u8>,
    /// A tile of the last ring: meshed and drawn at its coarsest step alone.
    coarse: bool,
}

/// A land's meshes, until the renderer takes them.
pub struct Mesh {
    side: u32,
    spacing: u32,
    tiles: Vec<TileMesh>,
    /// The scenery models the tiles' instances index (the manifest's `modl`), the pack's
    /// scenery they are read from (none: no tree is drawn), and the bands' ends where
    /// they are not the adapter's own (`--land-trees`).
    models: Vec<String>,
    pack: Option<std::path::PathBuf>,
    bands: Option<trees::Bands>,
    /// What the land wears (CONTENT.md 16).
    wears: wear::Wears,
}

/// What opening a land came to, for whoever measures it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Opened {
    pub tiles: usize,
    pub tiles_of_land: usize,
    pub solids_drawn: usize,
    /// The triangles of water made, falls with them, and the falls.
    pub water_triangles: usize,
    pub falls: usize,
    /// The instances of scenery placed by rule on the tiles held.
    pub trees: usize,
    pub read_ms: f32,
    pub mesh_ms: f32,
    pub world_ms: f32,
    pub vertex_bytes: usize,
}

/// A land opened by `--land DIR`: the world a body walks on, and what is drawn of it.
pub struct Land {
    pub world: LandWorld,
    /// The land's hash, as a map's (WORLD.md 14).
    pub hash: u64,
    /// The far plane of its frames, units (`Depth::land`): `RING` times the range it is
    /// drawn in detail to. A land opened about a start holds its tiles as far as it is
    /// drawn; one opened whole holds all.
    pub far: f32,
    places: Vec<Entity>,
    pub airs: Airs,
    pub mesh: Option<Mesh>,
    pub opened: Opened,
}

impl Land {
    /// The land in `dir`: its world whole, and its meshes as far as `far` units about
    /// where the body starts: at `start`, else at the land's first spawn.
    pub fn open(dir: &Path, start: Option<[f32; 4]>, far: f32) -> Result<Land, Error> {
        Land::open_ring(dir, start, far, far)
    }

    /// The same, the tiles past `detail` units of the start meshed at their coarsest step
    /// alone: the last ring, which is drawn at no other (WORLD.md 8).
    pub fn open_ring(
        dir: &Path,
        start: Option<[f32; 4]>,
        detail: f32,
        far: f32,
    ) -> Result<Land, Error> {
        let land = LandDir::open(dir).map_err(|e| format!("--land {}: {e}", dir.display()))?;
        Land::read(&land, dir, start, (detail, far))
    }

    /// The tiles of `land` (the directory `dir`, its manifest read) read and the world
    /// made of them all; those whose squares come within `far` units of where the body
    /// starts meshed, at their coarsest step alone past `detail`.
    fn read(
        land: &LandDir,
        dir: &Path,
        start: Option<[f32; 4]>,
        (detail, far): (f32, f32),
    ) -> Result<Land, Error> {
        let began = web_time::Instant::now();
        if land.manifest.side / land.manifest.spacing.max(1) > MAX_CELLS {
            return Err(format!(
                "--land {}: a tile of {} cells a side cannot be drawn ({MAX_CELLS} at most).",
                dir.display(),
                land.manifest.side / land.manifest.spacing.max(1)
            )
            .into());
        }
        let places = land
            .manifest
            .entities()
            .map_err(|e| format!("--land {}: {e}", dir.display()))?;
        let from = match start {
            Some([x, y, ..]) => [x, y],
            None => gm_bsp::player_start_in(&places).map_or([0.0; 2], |(at, _)| [at.x, at.y]),
        };
        // Every tile is read, for the world a body walks on: where the land ends is the
        // land's to say and not the far plane's (WORLD.md 4). The tiles that are drawn are
        // those whose squares come within the far plane of the start.
        let side = land.manifest.side as f64;
        let gap_of = |at: [i32; 2]| {
            let gap = |a: usize| {
                let low = at[a] as f64 * side;
                (low - from[a] as f64)
                    .max(from[a] as f64 - (low + side))
                    .max(0.0)
            };
            gap(0).hypot(gap(1))
        };
        let within = |at: [i32; 2]| gap_of(at) <= far as f64;
        let wanted: Vec<[i32; 2]> = land.manifest.tiles.iter().map(|t| t.at).collect();
        if !wanted.iter().any(|&at| within(at)) {
            return Err(format!(
                "--land {}: no tile of the land lies within {far} units of the start {from:?}",
                dir.display()
            )
            .into());
        }
        let threads = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .min(16);
        let share = wanted.len().div_ceil(threads).max(1);
        let read: Result<Vec<Vec<(Tile, TileData)>>, gm_land::LandError> =
            std::thread::scope(|scope| {
                let jobs: Vec<_> = wanted
                    .chunks(share)
                    .map(|chunk| {
                        scope.spawn(move || {
                            chunk
                                .iter()
                                .map(|&at| land.tile(at).map(|r| (r.tile, r.data)))
                                .collect::<Result<Vec<_>, _>>()
                        })
                    })
                    .collect();
                jobs.into_iter()
                    .map(|j| j.join().expect("a tile's reader does not panic"))
                    .collect()
            });
        let tiles: Vec<(Tile, TileData)> = read
            .map_err(|e| format!("--land {}: {e}", dir.display()))?
            .into_iter()
            .flatten()
            .collect();
        let read_ms = began.elapsed().as_secs_f32() * 1000.0;

        let meshing = web_time::Instant::now();
        // What the land wears (CONTENT.md 16), by its name: its directory's.
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let wears =
            wear::Wears::of_land(&name, &land.manifest.palette, crate::art::pack().as_deref());
        let unseen = land.manifest.palette.iter().position(|p| p.key == "unseen");
        let paints: Vec<(String, [u8; 3])> = land
            .manifest
            .palette
            .iter()
            .map(|p| (p.key.clone(), p.rgb))
            .collect();
        // (Where all of the land is drawn nothing is copied.)
        let drawn: Vec<(Tile, TileData)> = if tiles.iter().all(|(t, _)| within(t.at())) {
            Vec::new()
        } else {
            let near = tiles.iter().filter(|(t, _)| within(t.at()));
            near.cloned().collect()
        };
        let drawn = if drawn.is_empty() { &tiles } else { &drawn };
        let coarse: std::collections::HashSet<[i32; 2]> = drawn
            .iter()
            .map(|(t, _)| t.at())
            .filter(|&at| gap_of(at) > detail as f64)
            .collect();
        let mut mesh = Mesh::build(
            drawn,
            wears,
            unseen,
            (&land.manifest.waters, &paints),
            (threads, &coarse),
        );
        mesh.models = land.manifest.models.clone();
        let mesh_ms = meshing.elapsed().as_secs_f32() * 1000.0;

        let making = web_time::Instant::now();
        let pieces = land
            .manifest
            .pieces
            .iter()
            .map(|p| land.piece(&p.name))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("--land {}: {e}", dir.display()))?;
        let opened = Opened {
            tiles: drawn.len(),
            tiles_of_land: land.manifest.tiles.len(),
            solids_drawn: mesh.solids_drawn(),
            water_triangles: mesh.tiles.iter().map(|t| t.water_triangles).sum(),
            falls: mesh.tiles.iter().map(|t| t.falls).sum(),
            trees: mesh.tiles.iter().map(|t| t.grove.instances.len()).sum(),
            read_ms,
            mesh_ms,
            world_ms: 0.0,
            vertex_bytes: mesh.vertex_bytes(),
        };
        let world = LandWorld::from_parts(Parts {
            tiles,
            pieces,
            zones: land.manifest.zones.clone(),
            waters: land.manifest.waters.clone(),
            places: places.clone(),
        })
        .map_err(|e| format!("--land {}: {e}", dir.display()))?
        // The world is told the tiles the land lists (WORLD.md 4): it holds them all
        // today, and a world that one day holds fewer stops a body at the side of a tile
        // that has not come, as at a wall, where it would walk off the land's end.
        .with_listed(land.manifest.tiles.iter().map(|t| t.at));
        let opened = Opened {
            world_ms: making.elapsed().as_secs_f32() * 1000.0,
            ..opened
        };
        log::info!(
            "land {}: {} of {} tiles within {far} units of the start are drawn (the world a body walks on holds them all), {} solids drawn, {} triangles of water with {} falls, {} trees, {} bytes of vertices; read in {:.0} ms, meshed in {:.0} ms, the world made in {:.0} ms",
            dir.display(),
            opened.tiles,
            opened.tiles_of_land,
            opened.solids_drawn,
            opened.water_triangles,
            opened.falls,
            opened.trees,
            opened.vertex_bytes,
            opened.read_ms,
            opened.mesh_ms,
            opened.world_ms
        );
        Ok(Land {
            airs: Airs::of(world.zones()),
            world,
            hash: land.hash,
            far,
            places,
            mesh: Some(mesh),
            opened,
        })
    }

    /// The land `--land DIR` names, as far as the adapter draws it, a CPU less far
    /// (`--land-far` in its place): the world's depth is land's from here on, so this
    /// comes before the renderer.
    pub fn open_for(dir: &Path, opts: &crate::Options, cpu: bool) -> Result<Land, Error> {
        let detail = opts.land_far.unwrap_or(if cpu { FAR_CPU } else { FAR });
        Depth::land(detail * RING);
        // The pack's index is read for what the land wears, from where the client reads
        // a map's tiles.
        crate::art::set_root(&crate::install_root().join(&opts.assets));
        // (An adapter that is a CPU draws no ring: its tiles as far as it draws.)
        let mut land = if cpu {
            Land::open(dir, opts.start, detail)?
        } else {
            Land::open_ring(dir, opts.start, detail, Depth::of_world().far())?
        };
        land.far = Depth::of_world().far();
        land.dress(opts);
        Ok(land)
    }

    /// Where the land a zone names is, if this machine has one of that name: the
    /// directory `<lands>/<name>`, found as a map's file is found under the maps'
    /// directory (WORLD.md 8).
    pub fn named(lands: &Path, name: &str) -> Option<std::path::PathBuf> {
        let dir = lands.join(name);
        dir.join(gm_land::land::MANIFEST).is_file().then_some(dir)
    }

    /// The land a zone runs on, whole (WORLD.md 5 and 8): every tile read and meshed,
    /// wherever the zone puts the body, and drawn as far as the adapter draws a land
    /// (`--land-far` in its place). `hash` is the zone's, from its `Welcome`: a directory
    /// whose land is another is refused, with a sentence that names both, before a tile
    /// is read. The world's depth is not touched here: the frame that takes the land
    /// says it (`App::switch_land`).
    pub fn open_whole(
        dir: &Path,
        hash: u64,
        opts: &crate::Options,
        cpu: bool,
    ) -> Result<Land, Error> {
        let found =
            LandDir::open(dir).map_err(|e| format!("the land in {}: {e}", dir.display()))?;
        if found.hash != hash {
            return Err(format!(
                "the zone's land has the hash {hash:016x} and the land in {} has {:016x}: another build of the land",
                dir.display(),
                found.hash
            )
            .into());
        }
        crate::art::set_root(&crate::install_root().join(&opts.assets));
        let mut land = Land::read(&found, dir, None, (f32::INFINITY, f32::INFINITY))?;
        land.far = opts
            .land_far
            .unwrap_or(if cpu { FAR_CPU } else { FAR })
            .max(crate::render::NEAR * 2.0)
            * RING;
        land.dress(opts);
        Ok(land)
    }

    /// What the command line says of how a land is drawn: where its trees' models are,
    /// and their bands.
    fn dress(&mut self, opts: &crate::Options) {
        let land = self;
        if let Some(mesh) = &mut land.mesh {
            // The trees' models are the pack's scenery (LOOK.md 16); `--no-scenery`
            // draws none of them, as it draws no prop.
            mesh.pack = (!opts.no_scenery).then(|| {
                crate::install_root()
                    .join(&opts.assets)
                    .join(crate::content::DIR)
                    .join(crate::scenery::DIR)
            });
            mesh.bands = opts.land_trees.map(|[model, crown, heights]| trees::Bands {
                model,
                crown,
                heights,
            });
        }
    }

    /// What a run on the land says of it at its end: what was opened, and what the last
    /// frame drew.
    pub fn bench_line(&self, drawn: &Drawn) -> String {
        let (o, s) = (&self.opened, &drawn.seen);
        let bands = drawn.tree_bands().unwrap_or((0.0, 0.0));
        format!(
            "bench: land tiles_held={} tiles_of_land={} solids={} water_triangles={} vertex_bytes={} read_ms={:.0} mesh_ms={:.0} world_ms={:.0} far={} cell_pixels={} tiles_drawn={} by_step={}/{}/{}/{} solid_meshes={} pieces={} trees_held={} trees_drawn={}+{} trees_looked_at={} tree_draws={} tree_bands={}/{} triangles={} draws={}",
            o.tiles,
            o.tiles_of_land,
            o.solids_drawn,
            o.water_triangles,
            o.vertex_bytes,
            o.read_ms,
            o.mesh_ms,
            o.world_ms,
            drawn.far,
            drawn.cell_pixels,
            s.tiles,
            s.by_step[0],
            s.by_step[1],
            s.by_step[2],
            s.by_step[3],
            s.solid_meshes,
            s.pieces,
            o.trees,
            s.trees[0],
            s.trees[1],
            s.trees_looked_at,
            s.tree_draws,
            bands.0,
            bands.1,
            s.triangles,
            s.draws
        )
    }

    /// The map of nothing that stands where the client expects a map, its entities the
    /// land's places and, where each stands on the land, what a piece's map stands in it
    /// for the eye: its props and its flames. (A piece's spawns and lights are its map's
    /// own: the land's places are the land's.)
    pub fn bare_map(&self) -> Bsp {
        let mut entities = self.places.clone();
        for piece in self.world.pieces() {
            let offset = Vec3::from(piece.offset.map(|v| v as f32));
            for e in &piece.bsp.entities {
                let (Some(at), "gm_prop" | "gm_flame") = (e.origin(), e.classname()) else {
                    continue;
                };
                let at = at + offset;
                let mut moved = e.clone();
                for (key, value) in &mut moved.props {
                    if key == "origin" {
                        *value = format!("{} {} {}", at.x, at.y, at.z);
                    }
                }
                entities.push(moved);
            }
        }
        bare_map(entities)
    }

    /// The land's pieces as they are drawn (WORLD.md 8): where each stands, and its map's
    /// own mesh with its lightmap, as a map's is built, less its sky (the land's sky is
    /// behind it) and what lies outside its inner bounds (where the piece is not).
    pub fn piece_meshes(&self, palette: &crate::world::Palette) -> Vec<(PiecePlace, WorldMesh)> {
        self.world
            .pieces()
            .iter()
            .map(|piece| {
                let place = PiecePlace {
                    offset: piece.offset,
                    low: piece.mins.map(|v| v as f32),
                    high: piece.maxs.map(|v| v as f32),
                };
                let mut mesh = crate::world::build(&piece.bsp, palette);
                let kept: Vec<u32> = mesh
                    .indices
                    .chunks_exact(3)
                    .filter(|tri| {
                        let corner = |k: usize| &mesh.vertices[tri[k] as usize];
                        let sky = corner(0).layer & crate::world::SKY_FLAG != 0;
                        let outside = (0..3).any(|a| {
                            (0..3).all(|k| corner(k).pos[a] <= place.low[a])
                                || (0..3).all(|k| corner(k).pos[a] >= place.high[a])
                        });
                        !sky && !outside
                    })
                    .flatten()
                    .copied()
                    .collect();
                log::info!(
                    "piece {}: {} of {} triangles drawn at {:?}",
                    piece.name,
                    kept.len() / 3,
                    mesh.indices.len() / 3,
                    piece.offset
                );
                mesh.indices = kept;
                mesh.face_ranges.clear();
                (place, mesh)
            })
            .collect()
    }

    /// The light of a body at `origin`: within a piece, what its map's lightmap gives
    /// under the body's feet, as on a map; in the open, level ground's in the sun.
    pub fn body_light_at(&self, origin: Vec3) -> [f32; 3] {
        for piece in self.world.pieces() {
            let own = origin - Vec3::from(piece.offset.map(|v| v as f32));
            let within =
                (0..3).all(|a| own[a] >= piece.mins[a] as f32 && own[a] <= piece.maxs[a] as f32);
            if within && piece.bsp.light_point(own, own - Vec3::Z * 512.0).is_some() {
                return crate::avatars::light_at(&piece.bsp, own);
            }
        }
        self.body_light()
    }

    /// Where a body that starts at `at` stands: there, or as little above it as frees it.
    /// A start given at the ground's own height (a view's eye less its height, a spawn)
    /// is in the ground by a rounding on a slope, and a body that starts in the ground
    /// neither falls nor walks.
    pub fn free_start(&self, at: Vec3) -> Vec3 {
        use gm_core::trace::{CollisionWorld, Contents, Hull};
        // A start under the ground (a height read off a plan, a guess) is brought up to
        // the ground first, whatever its depth: lifted by quarter units alone, one more
        // than 64 units under stayed in the ground for good.
        let standing = Hull::Player.mins().z.abs();
        let at = match self.world.ground_at(at.x, at.y) {
            Some(ground) if at.z < ground.height + standing => {
                Vec3::new(at.x, at.y, ground.height + standing)
            }
            _ => at,
        };
        (0..256)
            .map(|k| at + Vec3::Z * (k as f32 * 0.25))
            .find(|&p| self.world.point_contents(Hull::Player, p) != Contents::Solid)
            .unwrap_or(at)
    }

    /// The light of a body standing on level ground in the sun, as a map gives it from the
    /// lightmap under its feet (`avatars::light_at`).
    pub fn body_light(&self) -> [f32; 3] {
        self.airs.light.on(Vec3::Z).map(|c| c.clamp(0.35, 1.6))
    }
}

/// Where a piece stands and what of it is there (WORLD.md 2.2): its origin on the land in
/// whole units, and its inner bounds in its own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PiecePlace {
    pub offset: [i32; 3],
    pub low: [f32; 3],
    pub high: [f32; 3],
}

/// A map with no face and nothing solid in it, as BSP29's bytes: one plane far below
/// everything, one node on it, the solid leaf every map begins with and one empty leaf,
/// one clip node, the world's model. (gm-bsp makes a map from bytes only.)
pub fn bare_map(entities: Vec<Entity>) -> Bsp {
    const LUMPS: usize = 15;
    let mut lumps: Vec<Vec<u8>> = vec![Vec::new(); LUMPS];
    let le = |out: &mut Vec<u8>, v: &[i32]| v.iter().for_each(|x| out.extend(x.to_le_bytes()));
    let short = |out: &mut Vec<u8>, v: &[i16]| v.iter().for_each(|x| out.extend(x.to_le_bytes()));
    // Planes: z = -4,000,000, facing up.
    for v in [0.0f32, 0.0, 1.0, -4.0e6] {
        lumps[1].extend(v.to_le_bytes());
    }
    le(&mut lumps[1], &[2]);
    // Nodes: above the plane the empty leaf (1), below it the solid one (0).
    le(&mut lumps[5], &[0]);
    short(&mut lumps[5], &[-2, -1, 0, 0, 0, 0, 0, 0, 0, 0]);
    // Clip nodes: the same for a body's hulls (-1 empty, -2 solid).
    le(&mut lumps[9], &[0]);
    short(&mut lumps[9], &[-1, -2]);
    // Leaves: solid, then empty with everything in sight.
    for contents in [-2, -1] {
        le(&mut lumps[10], &[contents, -1]);
        short(&mut lumps[10], &[0; 8]);
        lumps[10].extend([0u8; 4]);
    }
    // Models: the world.
    lumps[14].extend([0u8; 36]);
    le(&mut lumps[14], &[0, 0, 0, 0, 1, 0, 0]);
    let mut file = Vec::new();
    le(&mut file, &[29]);
    let mut at = 4 + LUMPS * 8;
    for lump in &lumps {
        le(&mut file, &[at as i32, lump.len() as i32]);
        at += lump.len();
    }
    for lump in &lumps {
        file.extend(lump);
    }
    let mut map = Bsp::parse(&file).expect("the map of nothing is a map");
    map.entities = entities;
    map
}

/// The heights of the tiles held, by a node's place among all the land's nodes.
struct Heights<'a> {
    cells: i64,
    tiles: HashMap<[i32; 2], &'a Tile>,
}

impl Heights<'_> {
    /// The height at node `(i, j)` of the land, units, where a tile that holds it is held.
    fn at(&self, i: i64, j: i64) -> Option<f32> {
        let n = self.cells;
        let (c, r) = (i.div_euclid(n), j.div_euclid(n));
        let (a, b) = (i - c * n, j - r * n);
        // A node on a tile's west or south edge is its neighbour's east or north one too.
        for (dc, dr) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
            if (dc != 0 && a != 0) || (dr != 0 && b != 0) {
                continue;
            }
            if let Some(t) = self.tiles.get(&[(c + dc) as i32, (r + dr) as i32]) {
                return Some(t.height((a - dc * n) as u32, (b - dr * n) as u32));
            }
        }
        None
    }
}

/// The feet of the instances with a reach of their own, by blocks of 64 m: where a solid
/// drawn only far finds the model that stands for it near.
struct Feet {
    blocks: HashMap<[i64; 2], Vec<([f64; 2], u8)>>,
}

impl Feet {
    const BLOCK: f64 = 2048.0;

    fn of(tiles: &[(Tile, TileData)]) -> Feet {
        let mut blocks: HashMap<[i64; 2], Vec<([f64; 2], u8)>> = HashMap::new();
        for (_, data) in tiles {
            for (k, i) in data.instances.iter().enumerate() {
                if data.within(k) == 0 {
                    continue;
                }
                let at = [i.at[0] as f64 / 4.0, i.at[1] as f64 / 4.0];
                let key = at.map(|v| (v / Feet::BLOCK).floor() as i64);
                blocks.entry(key).or_default().push((at, i.model));
            }
        }
        Feet { blocks }
    }

    /// The model of the instance with a reach whose foot is nearest `at` and within
    /// `SAME_FOOT` of it, the land's frame.
    fn model_at(&self, at: [f64; 2]) -> Option<u8> {
        let key = at.map(|v| (v / Feet::BLOCK).floor() as i64);
        let mut best: Option<(f64, u8)> = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                for (foot, model) in self
                    .blocks
                    .get(&[key[0] + dx, key[1] + dy])
                    .into_iter()
                    .flatten()
                {
                    let d = (foot[0] - at[0]).hypot(foot[1] - at[1]);
                    if d <= SAME_FOOT as f64 && best.is_none_or(|(b, _)| d < b) {
                        best = Some((d, *model));
                    }
                }
            }
        }
        best.map(|(_, m)| m)
    }
}

/// The kinds of the tiles held, by a cell's place among all the land's cells.
struct Kinds<'a> {
    cells: i64,
    tiles: HashMap<[i32; 2], &'a [u8]>,
}

impl Kinds<'_> {
    /// The kind of cell `(i, j)` of the land, where a tile that holds it is held: none
    /// where none is, `NO_KIND` where the tile has no kinds.
    fn at(&self, i: i64, j: i64) -> Option<u8> {
        let n = self.cells;
        let (c, r) = (i.div_euclid(n), j.div_euclid(n));
        let kinds = self.tiles.get(&[c as i32, r as i32])?;
        Some(
            kinds
                .get(((j - r * n) * n + (i - c * n)) as usize)
                .copied()
                .unwrap_or(NO_KIND),
        )
    }
}

/// The kind of a cell of a tile that has none: past every palette (`wear::PAINTS`' last),
/// so it wears `NO_PAINT`.
const NO_KIND: u8 = 255;

/// The index of a step's shared buffer: the cells' two triangles each, the cell's
/// south-west corner first (its paint is the triangle's), then the four skirts. `hole` says
/// which cells of the step are not drawn.
fn step_indices(cells: u32, hole: impl Fn(u32, u32) -> bool) -> Vec<u16> {
    let row = cells + 1;
    let mut out = Vec::with_capacity((6 * cells * cells + 24 * cells) as usize);
    for b in 0..cells {
        for a in 0..cells {
            if hole(a, b) {
                continue;
            }
            let sw = b * row + a;
            let (se, nw, ne) = (sw + 1, sw + row, sw + row + 1);
            out.extend([sw, se, ne, sw, ne, nw].map(|v| v as u16));
        }
    }
    // A skirt's lower corners follow the grid's, edge by edge: south, east, north, west.
    for edge in 0..4u32 {
        for t in 0..cells {
            let (top, next, beside) = match edge {
                0 => (t, t + 1, (t, 0)),
                1 => (t * row + cells, (t + 1) * row + cells, (cells - 1, t)),
                2 => (cells * row + t, cells * row + t + 1, (t, cells - 1)),
                _ => (t * row, (t + 1) * row, (0, t)),
            };
            if hole(beside.0, beside.1) {
                continue;
            }
            let low = row * row + edge * row + t;
            out.extend([low, next, top, low, low + 1, next].map(|v| v as u16));
        }
    }
    out
}

/// How far a tile's skirts hang: the most any of its four edges stands off the straight
/// lines a coarser step draws between every second, fourth or eighth of its nodes, and a
/// margin. Two tiles that share an edge find the same there, so whichever stands higher
/// along it covers the gap.
fn skirt_drop(tile: &Tile) -> f32 {
    let n = tile.cells();
    let mut worst = 0f32;
    for edge in 0..4 {
        let h = |t: u32| match edge {
            0 => tile.height(t, 0),
            1 => tile.height(n, t),
            2 => tile.height(t, n),
            _ => tile.height(0, t),
        };
        for step in 1..STEPS {
            let k = 1u32 << step;
            if !n.is_multiple_of(k) {
                continue;
            }
            for t in 0..=n {
                let a = t / k * k;
                if a == t {
                    continue;
                }
                let line = h(a) + (h(a + k) - h(a)) * (t - a) as f32 / k as f32;
                worst = worst.max((h(t) - line).abs());
            }
        }
    }
    worst + SKIRT_MARGIN
}

/// sRGB bytes as light, and back.
fn to_light(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_byte(l: f32) -> u8 {
    let c = if l <= 0.0031308 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round().clamp(0.0, 255.0) as u8
}

impl Mesh {
    fn build(
        tiles: &[(Tile, TileData)],
        wears: wear::Wears,
        unseen: Option<usize>,
        (waters, paints): (&[gm_land::regions::Water], &[(String, [u8; 3])]),
        (threads, coarse): (usize, &std::collections::HashSet<[i32; 2]>),
    ) -> Mesh {
        let (side, spacing) = (tiles[0].0.side(), tiles[0].0.spacing());
        let heights = Heights {
            cells: (side / spacing) as i64,
            tiles: tiles.iter().map(|(t, _)| (t.at(), t)).collect(),
        };
        let feet = Feet::of(tiles);
        let kinds = Kinds {
            cells: (side / spacing) as i64,
            tiles: tiles
                .iter()
                .map(|(t, d)| (t.at(), d.kinds.as_slice()))
                .collect(),
        };
        // The water, cut once: its falls ask the ground of the tiles held.
        let wet = water::Wet::of(waters, paints, side, |x, y| {
            let at = [x, y].map(|v| (v / side as f64).floor());
            let tile = heights.tiles.get(&[at[0] as i32, at[1] as i32])?;
            tile.height_at(
                (x - at[0] * side as f64) as f32,
                (y - at[1] * side as f64) as f32,
            )
        });
        let held: Vec<[i32; 2]> = {
            let mut held: Vec<[i32; 2]> = tiles.iter().map(|(t, _)| t.at()).collect();
            held.sort_by_key(|at| (at[1], at[0]));
            held
        };
        let share = tiles.len().div_ceil(threads.max(1)).max(1);
        let mut meshes: Vec<TileMesh> = std::thread::scope(|scope| {
            let jobs: Vec<_> = tiles
                .chunks(share)
                .map(|chunk| {
                    let (heights, kinds, held, wet, wears, feet) =
                        (&heights, &kinds, &held, &wet, &wears, &feet);
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .map(|(tile, data)| {
                                let around = (heights, kinds, held.as_slice(), feet);
                                let coarse = coarse.contains(&tile.at());
                                TileMesh::build(tile, data, around, (wears, coarse), unseen, wet)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().expect("a tile's mesh does not panic"))
                .collect()
        });
        meshes.sort_by_key(|m| (m.at[1], m.at[0]));
        Mesh {
            side,
            spacing,
            tiles: meshes,
            models: Vec::new(),
            pack: None,
            bands: None,
            wears,
        }
    }

    fn vertex_bytes(&self) -> usize {
        self.tiles
            .iter()
            .map(|t| {
                std::mem::size_of_val(&t.ground[..])
                    + std::mem::size_of_val(&t.solids[..])
                    + std::mem::size_of_val(&t.solid_indices[..])
            })
            .sum()
    }

    fn solids_drawn(&self) -> usize {
        self.tiles.iter().map(|t| t.solids_made).sum()
    }
}

impl TileMesh {
    fn build(
        tile: &Tile,
        data: &TileData,
        (heights, kinds, held, feet): (&Heights<'_>, &Kinds<'_>, &[[i32; 2]], &Feet),
        (wears, coarse): (&wear::Wears, bool),
        unseen: Option<usize>,
        wet: &water::Wet,
    ) -> TileMesh {
        let n = tile.cells();
        let [cx, cy] = tile.corner();
        let (node_x, node_y) = (
            tile.at()[0] as i64 * n as i64,
            tile.at()[1] as i64 * n as i64,
        );
        let step_quarters = tile.scale().quarters();
        let drop = skirt_drop(tile);
        // The cells about the tile as far as a coarse node's mean reaches, its neighbours'
        // where they are held: each one's kind, and its flat colour (as light) at the
        // height of its middle (open ground's colour goes by the height).
        const RING: i64 = 1 << (STEPS - 1);
        let span = n as i64 + 2 * RING;
        let mut around_kind: Vec<Option<u8>> = Vec::with_capacity((span * span) as usize);
        let mut around_colour: Vec<Option<[f32; 3]>> = Vec::with_capacity((span * span) as usize);
        for j in -RING..n as i64 + RING {
            for i in -RING..n as i64 + RING {
                let inside = (0..n as i64).contains(&i) && (0..n as i64).contains(&j);
                let kind = if inside {
                    Some(
                        data.kinds
                            .get((j * n as i64 + i) as usize)
                            .copied()
                            .unwrap_or(NO_KIND),
                    )
                } else {
                    kinds.at(node_x + i, node_y + j)
                };
                let colour = kind.and_then(|k| {
                    let h = |di: i64, dj: i64| {
                        if inside {
                            Some(tile.height((i + di) as u32, (j + dj) as u32))
                        } else {
                            heights.at(node_x + i + di, node_y + j + dj)
                        }
                    };
                    let z = (h(0, 0)? + h(1, 0)? + h(0, 1)? + h(1, 1)?) * 0.25;
                    Some(wears.flat_at(k as usize, z))
                });
                around_kind.push(kind);
                around_colour.push(colour);
            }
        }
        let around = |i: i64, j: i64| ((j + RING) * span + (i + RING)) as usize;
        // A node's colour at a step of `k` cells: the mean of the cells about it (two by
        // two of the step's), so that kinds blend across their borders far off too.
        let node_paint = |i: i64, j: i64, k: i64| -> [u8; 3] {
            let (mut sum, mut count) = ([0f32; 3], 0);
            for dj in -k..k {
                for di in -k..k {
                    if let Some(c) = around_colour[around(i + di, j + dj)] {
                        for q in 0..3 {
                            sum[q] += c[q];
                        }
                        count += 1;
                    }
                }
            }
            if count == 0 {
                NO_PAINT
            } else {
                sum.map(|c| to_byte(c / count as f32))
            }
        };
        // What the steep rule lays over the cells about a node (what the far ground takes):
        // the highest entry of the steep table they name, 127 where any keeps its own tile.
        let node_steep = |i: i64, j: i64| -> u8 {
            let mut most = 0u8;
            for dj in -1..1 {
                for di in -1..1 {
                    if let Some(k) = around_kind[around(i + di, j + dj)] {
                        most = most.max(wears.steep_of(k as usize));
                    }
                }
            }
            if most == wear::KEEP {
                127
            } else {
                most.min(126)
            }
        };
        // The kinds a pixel reads: the tile's cells and a ring of its neighbours'.
        let side_block = n as i64 + 2;
        let mut kind_block = Vec::with_capacity((side_block * side_block) as usize);
        for bj in 0..side_block {
            for bi in 0..side_block {
                let (i, j) = (bi - 1, bj - 1);
                let own = || {
                    let (i, j) = (i.clamp(0, n as i64 - 1), j.clamp(0, n as i64 - 1));
                    data.kinds
                        .get((j * n as i64 + i) as usize)
                        .copied()
                        .unwrap_or(NO_KIND)
                };
                kind_block.push(around_kind[around(i, j)].unwrap_or_else(own));
            }
        }
        let mut ground = Vec::new();
        let mut first = [0u32; STEPS];
        let mut holes: [Vec<bool>; STEPS] = Default::default();
        for step in 0..STEPS {
            let k = 1u32 << step;
            // A grid that this step does not divide is drawn at its finest step again.
            let k = if n.is_multiple_of(k) && n / k >= 1 {
                k
            } else {
                1
            };
            let m = n / k;
            first[step] = ground.len() as u32;
            // A tile of the last ring is drawn at its coarsest step alone.
            if coarse && step + 1 < STEPS {
                continue;
            }
            // A cell of this step is a hole when half of the cells it covers are.
            for b in 0..m {
                for a in 0..m {
                    let mut gone = 0;
                    for j in b * k..(b + 1) * k {
                        for i in a * k..(a + 1) * k {
                            gone += tile.is_hole(i, j) as u32;
                        }
                    }
                    holes[step].push(gone * 2 >= k * k);
                }
            }
            let corner = |a: u32, b: u32, skirt: bool| -> GroundVertex {
                let (i, j) = (a * k, b * k);
                let paint = node_paint(i as i64, j as i64, k as i64);
                // The slope of the surface this step draws: across two of its cells, or
                // one where the land ends.
                let h = |di: i64, dj: i64| {
                    heights.at(
                        node_x + i as i64 + di * k as i64,
                        node_y + j as i64 + dj * k as i64,
                    )
                };
                let here = tile.height(i, j);
                let run = (k * tile.spacing()) as f32;
                let fall = |low: Option<f32>, high: Option<f32>| match (low, high) {
                    (Some(l), Some(h)) => (h - l) / (2.0 * run),
                    (Some(l), None) => (here - l) / run,
                    (None, Some(h)) => (h - here) / run,
                    (None, None) => 0.0,
                };
                let normal =
                    Vec3::new(-fall(h(-1, 0), h(1, 0)), -fall(h(0, -1), h(0, 1)), 1.0).normalize();
                GroundVertex {
                    rise: ((tile.quarters(i, j) - tile.base()) / step_quarters) as u16,
                    node: (i | (j << 8)) as u16,
                    slope: [
                        (normal.x * 32767.0).round() as i16,
                        (normal.y * 32767.0).round() as i16,
                    ],
                    paint: [
                        paint[0],
                        paint[1],
                        paint[2],
                        skirt as u8 | node_steep(i as i64, j as i64) << 1,
                    ],
                }
            };
            for b in 0..=m {
                for a in 0..=m {
                    ground.push(corner(a, b, false));
                }
            }
            // The skirts' lower corners, in the order `step_indices` names them.
            for edge in 0..4 {
                for t in 0..=m {
                    let (a, b) = match edge {
                        0 => (t, 0),
                        1 => (m, t),
                        2 => (t, m),
                        _ => (0, t),
                    };
                    ground.push(corner(a, b, true));
                }
            }
        }
        let holed = tile.has_holes().then(|| {
            std::array::from_fn(|step| {
                let m = (holes[step].len() as f64).sqrt().round() as u32;
                step_indices(m, |a, b| holes[step][(b * m + a) as usize])
            })
        });
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for j in 0..=n {
            for i in 0..=n {
                let h = tile.height(i, j);
                (low, high) = (low.min(h), high.max(h));
            }
        }

        // The solids this tile draws: those no tile held before it carries.
        let side = tile.side();
        let mut solids = Vec::new();
        let mut solid_indices = Vec::new();
        let mut bounds = ([f32::MAX; 3], [f32::MIN; 3]);
        let mut solids_made = 0;
        // The solids drawn only far (WORLD.md 14, "Drawn near, drawn far"): kept apart, and
        // put after the others and the water, each a run of indices of its own.
        let (mut far_vertices, mut far_indices, mut far) = (Vec::new(), Vec::new(), Vec::new());
        for (index, solid) in data.solids.iter().enumerate() {
            let look = data.looks.get(index).copied();
            if look.is_some_and(|l| Some(l.walls as usize) == unseen) {
                continue;
            }
            if first_to_carry(solid, held, side) != Some(tile.at()) {
                continue;
            }
            let beyond = data.beyond(index);
            // A collider only: never drawn.
            if beyond == gm_land::file::NEVER {
                continue;
            }
            solids_made += 1;
            let (vertices, indices): (&mut Vec<SolidVertex>, &mut Vec<u32>) = if beyond > 0 {
                (&mut far_vertices, &mut far_indices)
            } else {
                (&mut solids, &mut solid_indices)
            };
            let first_index = indices.len() as u32;
            let worn = |list: &[wear::Worn], index: Option<u8>| {
                index
                    .and_then(|i| list.get(i as usize))
                    .copied()
                    .unwrap_or(wear::Worn::paint(NO_PAINT))
            };
            let (walls, roof) = (
                worn(&wears.walls, look.map(|l: Look| l.walls)),
                worn(&wears.roof, look.map(|l: Look| l.roof)),
            );
            let origin = [
                (solid.at[0] as i64 - cx) as f32,
                (solid.at[1] as i64 - cy) as f32,
                solid.at[2] as f32,
            ];
            for face in gm_land::shape::faces(solid) {
                let n = gm_land::shape::normal(&face);
                let w = if face.roof { roof } else { walls };
                let paint = w.vertex_paint();
                // Its tile in the world's own metres (WORLD.md 8): across the face and up
                // it (a roof: along its eaves and up its slope), from the land's origin,
                // so a long wall repeats its tile along its length; the whole repeats
                // below the face's least are taken off, which the tile does not see.
                let (across, up) = face_axes(n);
                let at = |v: &[f32; 3]| {
                    DVec3::new(
                        solid.at[0] as f64 + v[0] as f64,
                        solid.at[1] as f64 + v[1] as f64,
                        solid.at[2] as f64 + v[2] as f64,
                    )
                };
                let uv: Vec<[f64; 2]> = face
                    .corners
                    .iter()
                    .map(|v| {
                        let (u, t) = (at(v).dot(across), -at(v).dot(up));
                        let uv = if w.turn { [t, u] } else { [u, t] };
                        uv.map(|c| c / w.repeat as f64)
                    })
                    .collect();
                let least = |a: usize| {
                    uv.iter()
                        .map(|c| c[a])
                        .fold(f64::INFINITY, f64::min)
                        .floor()
                };
                let (least_u, least_v) = (least(0), least(1));
                let base = vertices.len() as u32;
                for (v, uv) in face.corners.iter().zip(&uv) {
                    let pos = [origin[0] + v[0], origin[1] + v[1], origin[2] + v[2]];
                    for (a, at) in pos.iter().enumerate() {
                        bounds.0[a] = bounds.0[a].min(*at);
                        bounds.1[a] = bounds.1[a].max(*at);
                    }
                    vertices.push(SolidVertex {
                        pos,
                        normal: [
                            (n[0] * 127.0).round() as i8,
                            (n[1] * 127.0).round() as i8,
                            (n[2] * 127.0).round() as i8,
                            0,
                        ],
                        paint,
                        uv: [(uv[0] - least_u) as f32, (uv[1] - least_v) as f32],
                    });
                }
                for k in 1..face.corners.len() as u32 - 1 {
                    indices.extend([base, base + k, base + k + 1]);
                }
            }
            if beyond > 0 {
                // Measured to the middle of its footprint at its base, where the model
                // that stands for it near has its foot.
                let (lo, hi) = solid.bounds_quarters();
                let middle = [(lo[0] + hi[0]) as f64 / 8.0, (lo[1] + hi[1]) as f64 / 8.0];
                far.push(FarSolid {
                    first: first_index,
                    count: indices.len() as u32 - first_index,
                    at: [
                        (middle[0] - cx as f64) as f32,
                        (middle[1] - cy as f64) as f32,
                        lo[2] as f32 / 4.0,
                    ],
                    beyond: f32::from(beyond) * gm_content::wear::UNITS_PER_METRE,
                    model: feet.model_at(middle),
                });
            }
        }
        // The water: each body whose level stands over the tile's lowest ground, as far
        // as its outline lies within the tile's square; and the falls that stand on it.
        let mut water_triangles = 0;
        let mut flat = |corners: &[[f32; 3]], normal: [i8; 4], paint: [u8; 3]| {
            let base = solids.len() as u32;
            for pos in corners {
                for (a, at) in pos.iter().enumerate() {
                    bounds.0[a] = bounds.0[a].min(*at);
                    bounds.1[a] = bounds.1[a].max(*at);
                }
                solids.push(SolidVertex {
                    pos: *pos,
                    normal,
                    paint: [paint[0], paint[1], paint[2], wear::NO_LAYER],
                    uv: [0.0; 2],
                });
            }
            for k in 1..corners.len() as u32 - 1 {
                solid_indices.extend([base, base + k, base + k + 1]);
            }
            water_triangles += corners.len() - 2;
        };
        let square = (
            [cx as f64, cy as f64],
            [(cx + side as i64) as f64, (cy + side as i64) as f64],
        );
        for body in &wet.bodies {
            let apart = (0..2).any(|a| {
                f64::from(body.low[a]) >= square.1[a] || f64::from(body.high[a]) <= square.0[a]
            });
            if apart || body.level <= low {
                continue;
            }
            for tri in &body.triangles {
                let part = water::within(
                    tri.map(|p| [f64::from(p[0]), f64::from(p[1])]),
                    square.0,
                    square.1,
                );
                if part.len() < 3 {
                    continue;
                }
                let corners: Vec<[f32; 3]> = part
                    .iter()
                    .map(|p| {
                        [
                            (p[0] - cx as f64) as f32,
                            (p[1] - cy as f64) as f32,
                            body.level,
                        ]
                    })
                    .collect();
                flat(&corners, [0, 0, 127, 0], body.paint);
            }
        }
        for fall in wet.falls.get(&tile.at()).into_iter().flatten() {
            let (a, b) = (
                [fall.a[0] - cx as f32, fall.a[1] - cy as f32],
                [fall.b[0] - cx as f32, fall.b[1] - cy as f32],
            );
            // It faces the lower water: to the right of its edge.
            let along = Vec3::new(b[0] - a[0], b[1] - a[1], 0.0).normalize_or_zero();
            let normal = [
                (along.y * 127.0).round() as i8,
                (-along.x * 127.0).round() as i8,
                0,
                0,
            ];
            flat(
                &[
                    [a[0], a[1], fall.foot],
                    [b[0], b[1], fall.foot],
                    [b[0], b[1], fall.top],
                    [a[0], a[1], fall.top],
                ],
                normal,
                fall.paint,
            );
        }
        let always = solid_indices.len() as u32;
        let offset = solids.len() as u32;
        solids.extend(far_vertices);
        solid_indices.extend(far_indices.iter().map(|k| k + offset));
        for f in &mut far {
            f.first += always;
        }
        TileMesh {
            at: tile.at(),
            instance: TileInstance {
                corner: [
                    cx as f32,
                    cy as f32,
                    tile.base() as f32 / 4.0,
                    tile.scale().units(),
                ],
                more: [drop, tile.spacing() as f32, 0.0, 0.0],
            },
            low: low - drop,
            high,
            ground,
            first,
            holed,
            solids,
            solid_indices,
            always,
            far,
            solid_bounds: bounds,
            solids_made,
            water_triangles,
            falls: wet.falls.get(&tile.at()).map_or(0, Vec::len),
            grove: trees::Grove::of(tile.corner(), tile.side(), &data.instances, &data.within_m),
            kinds: kind_block,
            coarse,
        }
    }
}

/// The axes a solid's face wears its tile along, unit: across it, level (on a wall the way
/// a viewer facing it sees to the right; on a roof along its eaves), and up it (on a wall
/// straight up, on a roof up its slope, on a level face to the north).
fn face_axes(n: [f32; 3]) -> (DVec3, DVec3) {
    let n = DVec3::new(n[0] as f64, n[1] as f64, n[2] as f64);
    let level = DVec3::new(-n.y, n.x, 0.0);
    let across = if level.length() > 1e-4 {
        level.normalize()
    } else {
        DVec3::X
    };
    (across, n.cross(across).normalize_or_zero())
}

/// The first tile, in the land's order (by row, then column), among those held that carry
/// `solid`: the one that draws it.
fn first_to_carry(solid: &Solid, held: &[[i32; 2]], side: u32) -> Option<[i32; 2]> {
    let (lo, hi) = solid.bounds_quarters();
    let tile_of = |q: i64| q.div_euclid(side as i64 * 4) as i32;
    for row in tile_of(lo[1]) - 1..=tile_of(hi[1]) {
        for column in tile_of(lo[0]) - 1..=tile_of(hi[0]) {
            let at = [column, row];
            let corner = [column as i64 * side as i64, row as i64 * side as i64];
            if solid.touches(corner, side)
                && held
                    .binary_search_by_key(&(row, column), |h| (h[1], h[0]))
                    .is_ok()
            {
                return Some(at);
            }
        }
    }
    None
}

/// The block land.wgsl's shaders share (`Land` there).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Block {
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    anchor: [f32; 4],
    fog_color: [f32; 4],
    reach: [f32; 4],
    sun_dir: [f32; 4],
    sun_light: [f32; 4],
    dome_light: [f32; 4],
    min_light: [f32; 4],
    bounce_light: [f32; 4],
    sun_disc: [f32; 4],
    sky_zenith: [f32; 4],
    sky_horizon: [f32; 4],
    sky_forward: [f32; 4],
    sky_right: [f32; 4],
    sky_up: [f32; 4],
}

struct SolidsGpu {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// The indices drawn at every distance, and the solids drawn only far after them.
    always: u32,
    far: Vec<FarSolid>,
    /// What they reach: x and y from the tile's corner, z as it is.
    low: [f32; 3],
    high: [f32; 3],
}

struct TileGpu {
    /// The tile's corner, units.
    corner: [f64; 2],
    /// The lowest and the highest its ground reaches.
    low: f32,
    high: f32,
    ground: wgpu::Buffer,
    first: [u32; STEPS],
    /// Its own indices where it has holes.
    holed: Option<[(wgpu::Buffer, u32); STEPS]>,
    solids: Option<SolidsGpu>,
    /// Its trees, as the file placed them: a frame takes them a block at a time.
    grove: trees::Grove,
    /// A tile of the last ring: drawn at its coarsest step alone.
    coarse: bool,
}

/// What a frame drew of the land.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The tiles whose ground was drawn, and how many at each step.
    pub tiles: u32,
    pub by_step: [u32; STEPS],
    /// The tiles whose solids were drawn.
    pub solid_meshes: u32,
    /// The pieces drawn (by the renderer, as maps are).
    pub pieces: u32,
    /// The trees drawn, as their models and as crowns; those looked at one by one (in
    /// the blocks a band's line crosses); their draws.
    pub trees: [u32; 2],
    pub trees_looked_at: u32,
    pub tree_draws: u32,
    pub triangles: u32,
    pub draws: u32,
}

/// A land on the GPU, and what the next frame draws of it.
pub struct Drawn {
    ground_pipeline: wgpu::RenderPipeline,
    /// The ground of the tiles wholly past `tiles_reach` (units; below 0 where no tile is
    /// read, as on an adapter that is a CPU): the flat colours only.
    ground_far_pipeline: wgpu::RenderPipeline,
    tiles_reach: f64,
    solid_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    block: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// Every tile as an instance, in the tiles' order.
    instances: wgpu::Buffer,
    /// Each step's indices, shared by every tile without a hole.
    steps: [(wgpu::Buffer, u32); STEPS],
    tiles: Vec<TileGpu>,
    side: f64,
    spacing: f32,
    airs: Airs,
    /// How far it is drawn, and how many pixels a cell covers before the next step is taken.
    far: f32,
    pub cell_pixels: f32,
    /// This frame's: the tiles whose ground is drawn, whether past the tiles' reach, and
    /// their step; the tiles whose solids are.
    ground_draws: Vec<(u32, bool, u8)>,
    /// A tile and a run of its solid indices.
    solid_draws: Vec<(u32, u32, u32)>,
    /// The trees, where the land has any and the pack their models.
    trees: Option<trees::Trees>,
    pub seen: Seen,
}

/// Whether a box reaches into a view's six planes (each `a x + b y + c z + d >= 0` inside).
fn in_view(planes: &[DVec4; 6], low: DVec3, high: DVec3) -> bool {
    planes.iter().all(|p| {
        let far = DVec3::new(
            if p.x >= 0.0 { high.x } else { low.x },
            if p.y >= 0.0 { high.y } else { low.y },
            if p.z >= 0.0 { high.z } else { low.z },
        );
        p.truncate().dot(far) + p.w >= 0.0
    })
}

/// How far a point is from a box.
fn gap(point: DVec3, low: DVec3, high: DVec3) -> f64 {
    (low - point).max(point - high).max(DVec3::ZERO).length()
}

/// How a piece at `place` is seen through a land's `view_proj`, drawn as far as `far`,
/// in fog of `density` a unit (`Drawn::piece_view`).
fn piece_view(view_proj: Mat4, place: &PiecePlace, far: f32, density: f32) -> Option<(Mat4, f32)> {
    let offset = DVec3::from(place.offset.map(f64::from));
    let own = view_proj.as_dmat4() * DMat4::from_translation(offset);
    let eye = {
        let e = own.inverse() * DVec4::new(0.0, 0.0, 1.0, 0.0);
        e.truncate() / e.w
    };
    let (low, high) = (
        Vec3::from(place.low).as_dvec3(),
        Vec3::from(place.high).as_dvec3(),
    );
    let (r0, r1, r2, r3) = (own.row(0), own.row(1), own.row(2), own.row(3));
    let planes = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2];
    let far = far as f64;
    if gap(eye, low, high) > far || !in_view(&planes, low, high) {
        return None;
    }
    // The land's fog at the middle of the piece (land.wgsl `land_fog`), as a density
    // over that distance.
    let d = eye.distance((low + high) * 0.5).max(1.0);
    let t = ((d - far * CLOSING as f64) / (far * (1.0 - CLOSING as f64))).clamp(0.0, 1.0);
    let closing = t * t * (3.0 - 2.0 * t);
    let density = density as f64 - (1.0 - closing).max(1e-6).ln() / d;
    Some((own.as_mat4(), density as f32))
}

/// How many indices a tile's ground is drawn with at `step`: its own list's where it has
/// holes (`own`), else the steps' shared list's. None where every cell of that step is a
/// hole: the tile's ground is not drawn there, for an empty list cannot be bound (review
/// RV1, finding 2: wgpu panics, "buffer slice can not be empty").
fn ground_indices(own: Option<&[u32; STEPS]>, shared: &[u32; STEPS], step: usize) -> Option<u32> {
    let count = own.map_or(shared[step], |own| own[step]);
    (count > 0).then_some(count)
}

/// The step a tile's ground is drawn at, `distance` units from the eye: the first whose
/// cells cover `cell_pixels` pixels there, `pixels` being those a unit covers one unit off.
fn step_at(distance: f64, spacing: f64, pixels: f64, cell_pixels: f64) -> usize {
    (0..STEPS - 1)
        .find(|&step| distance * cell_pixels < spacing * (1u32 << step) as f64 * pixels)
        .unwrap_or(STEPS - 1)
}

/// A texture array of two layers of white where the land reads no tile (an adapter that
/// is a CPU, a land that wears none): the bind group must have one.
fn no_tiles(gpu: &Gpu) -> wgpu::Texture {
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("land no tiles"),
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 2,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        tex.as_image_copy(),
        &[255u8; 4 * 4 * 4 * 2],
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(16),
            rows_per_image: Some(4),
        },
        wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 2,
        },
    );
    tex
}

/// The side of the noise the ground's blends and rules read (land.wgsl `noise4`).
const NOISE_SIDE: u32 = 256;

/// A value of 0 to 1 at a whole point of the plane and a channel, the same on every machine.
fn hash01(x: u32, y: u32, c: u32) -> f32 {
    let mut h =
        x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ c.wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// Value noise of cells of `cell` texels at texel `(x, y)`, tiling every `NOISE_SIDE`.
fn value_noise(x: u32, y: u32, cell: u32, c: u32) -> f32 {
    let period = NOISE_SIDE / cell;
    let (fx, fy) = (
        (x % cell) as f32 / cell as f32,
        (y % cell) as f32 / cell as f32,
    );
    let (ix, iy) = (x / cell, y / cell);
    let at = |dx: u32, dy: u32| hash01((ix + dx) % period, (iy + dy) % period, c);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(fx), ease(fy));
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    low + (high - low) * v
}

/// The noise the ground reads (land.wgsl `noise`, `noise3`), RGBA bytes, `NOISE_SIDE` a
/// side: red a value at each texel (filtered, value noise of a cell a texel), green three
/// octaves of value noise summed (cells of four, two and one texels, weighed 4, 2, 1).
fn noise_bytes() -> Vec<u8> {
    let mut out = Vec::with_capacity((NOISE_SIDE * NOISE_SIDE * 4) as usize);
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    for y in 0..NOISE_SIDE {
        for x in 0..NOISE_SIDE {
            let octaves = (4.0 * value_noise(x, y, 4, 1)
                + 2.0 * value_noise(x, y, 2, 2)
                + value_noise(x, y, 1, 3))
                / 7.0;
            out.extend([byte(hash01(x, y, 0)), byte(octaves), 0, 255]);
        }
    }
    out
}

fn noise_texture(gpu: &Gpu) -> wgpu::Texture {
    let size = wgpu::Extent3d {
        width: NOISE_SIDE,
        height: NOISE_SIDE,
        depth_or_array_layers: 1,
    };
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("land noise"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        tex.as_image_copy(),
        &noise_bytes(),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(NOISE_SIDE * 4),
            rows_per_image: Some(NOISE_SIDE),
        },
        size,
    );
    tex
}

/// Every tile's kinds in one picture of bytes: a block of (cells + 2) a side a tile, in
/// rows of `columns` blocks (WORLD.md 8, "The land wears its tiles").
struct KindAtlas {
    columns: u32,
    block: u32,
    width: u32,
    height: u32,
    bytes: Vec<u8>,
}

impl KindAtlas {
    /// The blocks of `kinds` (one a tile, in the tiles' order) laid out within a side of
    /// `max_side`; where they do not fit, none (the ground is then its flat colours: the
    /// shader reads a block of nothing).
    fn of<'a>(
        kinds: impl ExactSizeIterator<Item = &'a [u8]>,
        cells: u32,
        max_side: u32,
    ) -> KindAtlas {
        let count = kinds.len().max(1) as u32;
        let block = cells + 2;
        let columns = (count as f64).sqrt().ceil() as u32;
        let rows = count.div_ceil(columns.max(1));
        let (width, height) = (columns * block, rows * block);
        if width > max_side || height > max_side {
            log::warn!(
                "the land's kinds take {width} x {height} texels, more than this adapter's {max_side}: its ground is drawn in flat colours"
            );
            return KindAtlas {
                columns: 1,
                block: 0,
                width: 1,
                height: 1,
                bytes: vec![NO_KIND],
            };
        }
        let mut bytes = vec![NO_KIND; (width * height) as usize];
        for (k, tile) in kinds.enumerate() {
            let (c, r) = (k as u32 % columns, k as u32 / columns);
            for (j, row) in tile.chunks_exact(block as usize).enumerate() {
                let at = ((r * block + j as u32) * width + c * block) as usize;
                bytes[at..at + block as usize].copy_from_slice(row);
            }
        }
        KindAtlas {
            columns,
            block,
            width,
            height,
            bytes,
        }
    }

    /// Where tile `k`'s block begins, texels.
    fn origin(&self, k: usize) -> [u32; 2] {
        let k = k as u32;
        [k % self.columns * self.block, k / self.columns * self.block]
    }

    fn texture(&self, gpu: &Gpu) -> wgpu::Texture {
        let size = wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("land kinds"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        gpu.queue.write_texture(
            tex.as_image_copy(),
            &self.bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width),
                rows_per_image: Some(self.height),
            },
            size,
        );
        tex
    }
}

impl Drawn {
    pub fn new(
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        mesh: Mesh,
        airs: Airs,
        far: f32,
    ) -> Drawn {
        let device = &gpu.device;
        let depth = Depth::of_world();
        // How far the land is drawn: on a GPU on to the far plane, less a tile's diagonal
        // so that no tile drawn reaches past it (the last ring, at the coarsest step its
        // distance takes); on an adapter that is a CPU its detailed range alone.
        let far = {
            let cpu = gpu.info.device_type == wgpu::DeviceType::Cpu;
            let ring = far - mesh.side as f32 * std::f32::consts::SQRT_2;
            if cpu {
                far / RING
            } else {
                ring.max(far / RING)
            }
        };
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("land"),
            source: wgpu::ShaderSource::Wgsl(include_str!("land.wgsl").into()),
        });
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let uniform = |binding: u32, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let block_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("land"),
            entries: &[
                uniform(0, both),
                // What the land wears, its tiles, each tile's kinds and the noise its rules
                // read (WORLD.md 8).
                uniform(1, both),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: fragment,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: both,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: fragment,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: both,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: fragment,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
            ],
        });
        let block = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("land"),
            size: std::mem::size_of::<Block>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let cpu = gpu.info.device_type == wgpu::DeviceType::Cpu;
        let cells = mesh.side / mesh.spacing;
        // Each tile's kinds in one texture of bytes, a block a tile, side by side.
        let atlas = KindAtlas::of(
            mesh.tiles.iter().map(|t| t.kinds.as_slice()),
            cells,
            device.limits().max_texture_dimension_2d,
        );
        // An adapter that is a CPU reads no tile: its ground is the flat colours; and so
        // is every adapter's where the kinds do not fit its largest texture (the review's
        // RV4, F6: what was drawn near was one grey).
        let tiles_on = !cpu && !mesh.wears.layers.is_empty() && atlas.block > 0;
        let (tiles_texture, side) = if tiles_on {
            let (texture, plan) = crate::render::tile_array(gpu, &mesh.wears.layers, "land tiles");
            (texture, plan.side)
        } else {
            (no_tiles(gpu), 4)
        };
        let worn = gpu.buffer(
            "land wears",
            wgpu::BufferUsages::UNIFORM,
            bytemuck::bytes_of(&mesh.wears.block(tiles_on, cells, side)),
        );
        let tiles_view = tiles_texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let tile_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("land tiles"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            lod_min_clamp: 0.0,
            lod_max_clamp: 32.0,
            compare: None,
            anisotropy_clamp: if cpu { 1 } else { crate::render::ANISOTROPY },
            border_color: None,
        });
        let kinds_texture = atlas.texture(gpu);
        let kinds_view = kinds_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let noise_view = noise_texture(gpu).create_view(&wgpu::TextureViewDescriptor::default());
        let kind_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("land kinds"),
            ..Default::default()
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("land"),
            layout: &block_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: block.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: worn.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&tiles_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&tile_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&kinds_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&noise_view),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::Sampler(&kind_sampler),
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("land"),
            bind_group_layouts: &[Some(&block_layout)],
            immediate_size: 0,
        });
        let tile_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<TileInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![3 => Float32x4, 4 => Float32x4],
        };
        let target = [Some(wgpu::ColorTargetState {
            format: color_format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let pipeline = |label: &str,
                        vertex: &str,
                        fragment: &str,
                        buffers: &[Option<wgpu::VertexBufferLayout>],
                        cull: Option<wgpu::Face>,
                        write: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: cull,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(if write {
                        depth.nearer()
                    } else {
                        depth.nearer_or_same()
                    }),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &target,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        // A skirt is seen from either side of the crack it closes: the ground is not culled.
        let ground_buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GroundVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Uint16x2, 1 => Snorm16x2, 2 => Uint8x4],
            }),
            Some(tile_layout.clone()),
        ];
        let ground_pipeline = pipeline(
            "land ground",
            "vs_ground",
            "fs_ground",
            &ground_buffers,
            None,
            true,
        );
        // The ground past the tiles' reach: the flat colours only (WORLD.md 8).
        let ground_far_pipeline = pipeline(
            "land ground far",
            "vs_ground",
            "fs_ground_far",
            &ground_buffers,
            None,
            true,
        );
        let solid_pipeline = pipeline(
            "land solids",
            "vs_solid",
            "fs_solid",
            &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<SolidVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Uint8x4, 5 => Float32x2],
                }),
                Some(tile_layout),
            ],
            Some(wgpu::Face::Back),
            true,
        );
        // The plain air's sky on an adapter that is a CPU (LOOK.md 14.6).
        let plain = AirChoice::plain(gpu.info.device_type == wgpu::DeviceType::Cpu);
        let sky_pipeline = pipeline(
            "land sky",
            "vs_sky",
            if plain { "fs_sky_plain" } else { "fs_sky" },
            &[],
            None,
            false,
        );

        // The trees: the models of the land's list from the pack, where any tile held
        // has a tree.
        let trees = match &mesh.pack {
            Some(pack) if mesh.tiles.iter().any(|t| !t.grove.is_empty()) => {
                Some(trees::Trees::new(
                    gpu,
                    color_format,
                    &shader,
                    &block_layout,
                    &mesh.models,
                    pack,
                    mesh.bands.unwrap_or(trees::Bands::of(cpu)),
                ))
            }
            _ => None,
        };

        let steps = std::array::from_fn(|step| {
            let k = 1u32 << step;
            let m = if cells.is_multiple_of(k) {
                cells / k
            } else {
                cells
            };
            let indices = step_indices(m, |_, _| false);
            (
                gpu.buffer(
                    "land step indices",
                    wgpu::BufferUsages::INDEX,
                    bytemuck::cast_slice(&indices),
                ),
                indices.len() as u32,
            )
        });
        // Each tile is told where its kinds' block lies.
        let instances: Vec<TileInstance> = mesh
            .tiles
            .iter()
            .enumerate()
            .map(|(k, t)| {
                let mut instance = t.instance;
                let at = atlas.origin(k);
                (instance.more[2], instance.more[3]) = (at[0] as f32, at[1] as f32);
                instance
            })
            .collect();
        let instances = gpu.buffer(
            "land tiles",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(&instances),
        );
        let side = mesh.side as f64;
        // A tile's vertices are let go as soon as they are on their way to the GPU, and the
        // copies on their way are sent every few tiles: all of them at once were three
        // times the land's vertices in memory on an adapter that is a CPU.
        let tiles = mesh
            .tiles
            .into_iter()
            .enumerate()
            .map(|(k, t)| {
                if k % 32 == 31 {
                    gpu.queue.submit(std::iter::empty());
                    let _ = gpu.device.poll(wgpu::PollType::Poll);
                }
                t
            })
            .map(|t| TileGpu {
                corner: [t.at[0] as f64 * side, t.at[1] as f64 * side],
                low: t.low,
                high: t.high,
                ground: gpu.buffer(
                    "land ground",
                    wgpu::BufferUsages::VERTEX,
                    bytemuck::cast_slice(&t.ground),
                ),
                first: t.first,
                holed: t.holed.as_ref().map(|own| {
                    std::array::from_fn(|step| {
                        (
                            gpu.buffer(
                                "land holed indices",
                                wgpu::BufferUsages::INDEX,
                                bytemuck::cast_slice(&own[step]),
                            ),
                            own[step].len() as u32,
                        )
                    })
                }),
                solids: (!t.solid_indices.is_empty()).then(|| SolidsGpu {
                    vertices: gpu.buffer(
                        "land solids",
                        wgpu::BufferUsages::VERTEX,
                        bytemuck::cast_slice(&t.solids),
                    ),
                    indices: gpu.buffer(
                        "land solid indices",
                        wgpu::BufferUsages::INDEX,
                        bytemuck::cast_slice(&t.solid_indices),
                    ),
                    always: t.always,
                    far: t.far,
                    low: t.solid_bounds.0,
                    high: t.solid_bounds.1,
                }),
                grove: t.grove,
                coarse: t.coarse,
            })
            .collect();
        Drawn {
            ground_pipeline,
            ground_far_pipeline,
            tiles_reach: if tiles_on {
                wear::TILES_TO as f64
            } else {
                -1.0
            },
            solid_pipeline,
            sky_pipeline,
            block,
            bind,
            instances,
            steps,
            tiles,
            side,
            spacing: mesh.spacing as f32,
            airs,
            far,
            cell_pixels: CELL_PIXELS,
            ground_draws: Vec::new(),
            solid_draws: Vec::new(),
            trees,
            seen: Seen::default(),
        }
    }

    /// Where the trees' bands end, units: the model's and the crown's.
    pub fn tree_bands(&self) -> Option<(f32, f32)> {
        self.trees.as_ref().map(|t| (t.bands.model, t.bands.crown))
    }

    /// The air an eye at `eye` sees the land through.
    pub fn air_at(&self, eye: Vec3) -> Air {
        self.airs.at(eye.x, eye.y)
    }

    /// How a piece is seen through `view_proj` (the land's): nothing when its bounds are
    /// out of the view or past the far plane; else the view-projection of its own
    /// coordinates, and the fog density with which a map's fog (`fog_at`, by the distance
    /// alone) comes to the land's at the piece's distance, where the land's closes on its
    /// colour before the far plane.
    pub fn piece_view(
        &self,
        view_proj: Mat4,
        place: &PiecePlace,
        air: &Air,
    ) -> Option<(Mat4, f32)> {
        piece_view(view_proj, place, self.far, air.fog_density)
    }

    /// What the frame through `view_proj` (a land's, `Depth::Land`) draws: the tiles in
    /// its six planes and within the far plane, each at its step; the block's numbers.
    /// `height` is the frame's, in pixels.
    pub fn prepare(&mut self, gpu: &Gpu, view_proj: Mat4, air: &Air, height: u32) {
        let vp = view_proj.as_dmat4();
        let eye = {
            let e = vp.inverse() * DVec4::new(0.0, 0.0, 1.0, 0.0);
            e.truncate() / e.w
        };
        // Everything from here on is relative to the corner of the eye's tile.
        let anchor = [
            (eye.x / self.side).floor() * self.side,
            (eye.y / self.side).floor() * self.side,
        ];
        let rel = vp * DMat4::from_translation(DVec3::new(anchor[0], anchor[1], 0.0));
        let back = rel.inverse();
        let eye = {
            let e = back * DVec4::new(0.0, 0.0, 1.0, 0.0);
            e.truncate() / e.w
        };
        let (r0, r1, r2, r3) = (rel.row(0), rel.row(1), rel.row(2), rel.row(3));
        let planes = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2];
        // The view's direction through the frame's middle, its right edge and its top.
        let towards = |x: f64, y: f64| {
            let p = back * DVec4::new(x, y, 0.5, 1.0);
            p.truncate() / p.w - eye
        };
        let forward = towards(0.0, 0.0);
        let (right, up) = (towards(1.0, 0.0) - forward, towards(0.0, 1.0) - forward);
        // The pixels a unit covers one unit off, at the frame's middle.
        let pixels = r1.truncate().length() * height.max(1) as f64 * 0.5;

        self.ground_draws.clear();
        self.solid_draws.clear();
        let mut seen = Seen::default();
        let far = self.far as f64;
        if let Some(trees) = &mut self.trees {
            trees.begin();
        }
        let shared = self.steps.each_ref().map(|s| s.1);
        // How far each model that stands for a solid drawn only far is drawn this frame:
        // the crown band's end where the pack has it, else nothing (the box at every
        // distance).
        let (crown, drawable) = match &self.trees {
            Some(t) => (t.bands.crown, t.drawable()),
            None => (0.0, Vec::new()),
        };
        let reach = |model: Option<u8>| match model {
            Some(m) if drawable.get(m as usize).copied().unwrap_or(false) => crown,
            _ => 0.0,
        };
        for (k, tile) in self.tiles.iter().enumerate() {
            let corner = DVec3::new(tile.corner[0] - anchor[0], tile.corner[1] - anchor[1], 0.0);
            let low = corner + DVec3::new(0.0, 0.0, tile.low as f64);
            let high = corner + DVec3::new(self.side, self.side, tile.high as f64);
            let distance = gap(eye, low, high);
            if distance <= far && in_view(&planes, low, high) {
                let step = if tile.coarse {
                    STEPS - 1
                } else {
                    step_at(
                        distance,
                        self.spacing as f64,
                        pixels,
                        self.cell_pixels as f64,
                    )
                };
                let own = tile.holed.as_ref().map(|own| own.each_ref().map(|l| l.1));
                if let Some(count) = ground_indices(own.as_ref(), &shared, step) {
                    let past = distance > self.tiles_reach;
                    self.ground_draws.push((k as u32, past, step as u8));
                    seen.tiles += 1;
                    seen.by_step[step] += 1;
                    seen.triangles += count / 3;
                }
            }
            if let Some(solids) = &tile.solids {
                let low = corner + Vec3::from(solids.low).as_dvec3();
                let high = corner + Vec3::from(solids.high).as_dvec3();
                if gap(eye, low, high) <= far && in_view(&planes, low, high) {
                    seen.solid_meshes += 1;
                    let draws = &mut self.solid_draws;
                    let at = eye - corner;
                    push_shown_runs(solids.always, &solids.far, at, reach, |first, count| {
                        draws.push((k as u32, first, count));
                        seen.triangles += count / 3;
                    });
                }
            }
            // Its trees, where the tile comes within the crown band's end (a crown
            // reaches over its tile's edge and over its ground by less than `TREE_REACH`).
            if let Some(trees) = &mut self.trees
                && !tile.grove.is_empty()
                && distance <= trees.bands.crown as f64 + TREE_REACH
            {
                trees.take(&tile.grove, anchor, eye, &planes);
            }
        }
        // The near ground first, then by step, so that a pipeline is set once and a step's
        // indices are bound once.
        self.ground_draws
            .sort_by_key(|&(k, past, step)| (past, step, k));
        seen.draws = seen.tiles + self.solid_draws.len() as u32 + 1;
        if let Some(trees) = &mut self.trees {
            trees.finish(gpu);
            seen.trees = [trees.seen.models, trees.seen.crowns];
            seen.trees_looked_at = trees.seen.looked_at;
            seen.tree_draws = trees.seen.draws;
            seen.triangles += trees.seen.triangles;
            seen.draws += trees.seen.draws;
        }
        self.seen = seen;

        let v4 = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        let dir = |v: DVec3| [v.x as f32, v.y as f32, v.z as f32, 0.0];
        let light = &self.airs.light;
        let (zenith, horizon) = air.sky.unwrap_or((air.fog_color, air.fog_color));
        let (_, disc) = air.sun.unwrap_or((Vec3::Z, [0.0; 3]));
        let block = Block {
            view_proj: rel.as_mat4().to_cols_array_2d(),
            eye: [eye.x as f32, eye.y as f32, eye.z as f32, 1.0],
            anchor: [anchor[0] as f32, anchor[1] as f32, 0.0, 0.0],
            fog_color: v4(air.fog_color, air.fog_density),
            reach: [self.far * CLOSING, self.far, HAZE, TERMINATOR],
            sun_dir: [
                light.towards.x,
                light.towards.y,
                light.towards.z,
                air.sun.is_some() as u32 as f32,
            ],
            sun_light: v4(light.sun, 0.0),
            dome_light: v4(light.dome, 0.0),
            min_light: v4(light.least, 0.0),
            bounce_light: v4(light.bounce, 0.0),
            sun_disc: v4(disc, 0.0),
            sky_zenith: v4(zenith.map(f32::sqrt), 0.0),
            sky_horizon: v4(horizon.map(f32::sqrt), 0.0),
            sky_forward: dir(forward),
            sky_right: dir(right),
            sky_up: dir(up),
        };
        gpu.queue
            .write_buffer(&self.block, 0, bytemuck::bytes_of(&block));
    }

    /// The ground and the solids of the frame `prepare` was told of.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if !self.ground_draws.is_empty() {
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(1, self.instances.slice(..));
            let mut bound = None;
            let mut far = None;
            for &(k, past, step) in &self.ground_draws {
                if far != Some(past) {
                    pass.set_pipeline(if past {
                        &self.ground_far_pipeline
                    } else {
                        &self.ground_pipeline
                    });
                    far = Some(past);
                }
                let tile = &self.tiles[k as usize];
                let step = step as usize;
                let count = match &tile.holed {
                    Some(own) => {
                        pass.set_index_buffer(own[step].0.slice(..), wgpu::IndexFormat::Uint16);
                        bound = None;
                        own[step].1
                    }
                    None => {
                        if bound != Some(step) {
                            pass.set_index_buffer(
                                self.steps[step].0.slice(..),
                                wgpu::IndexFormat::Uint16,
                            );
                            bound = Some(step);
                        }
                        self.steps[step].1
                    }
                };
                pass.set_vertex_buffer(0, tile.ground.slice(..));
                pass.draw_indexed(0..count, tile.first[step] as i32, k..k + 1);
            }
        }
        if !self.solid_draws.is_empty() {
            pass.set_pipeline(&self.solid_pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(1, self.instances.slice(..));
            let mut bound = None;
            for &(k, first, count) in &self.solid_draws {
                if let Some(solids) = &self.tiles[k as usize].solids {
                    if bound != Some(k) {
                        pass.set_vertex_buffer(0, solids.vertices.slice(..));
                        pass.set_index_buffer(solids.indices.slice(..), wgpu::IndexFormat::Uint32);
                        bound = Some(k);
                    }
                    pass.draw_indexed(first..first + count, 0, k..k + 1);
                }
            }
        }
        if let Some(trees) = &self.trees {
            trees.draw(pass, &self.bind);
        }
    }

    /// The sky, where the frame's depth is still the far plane's.
    pub fn draw_sky(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.sky_pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::trace::{CollisionWorld, Hull};
    use gm_land::land::Paint;
    use gm_land::regions::Zone;

    /// The pair's air (W5 8): the one sun's keys with Quarry Hills' sky and fog.
    fn air(fog: &str) -> Vec<(String, String)> {
        [
            ("_sunlight", "230"),
            ("_sunlight_mangle", "20 -38 0"),
            ("_sunlight_color", "255 236 200"),
            ("_sunlight2", "80"),
            ("_sunlight2_color", "170 195 255"),
            ("light", "18"),
            ("_minlight_color", "170 185 220"),
            ("gm_sky_zenith", "60 110 182"),
            ("gm_sky_horizon", "226 206 172"),
            ("gm_sun_color", "255 232 196"),
            ("gm_fog_density", fog),
            ("gm_fog_color", "190 173 144"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .to_vec()
    }

    fn zone(key: &str, outline: &[[i32; 2]], fog: &str) -> Zone {
        Zone {
            key: key.into(),
            outline: outline.to_vec(),
            air: air(fog),
        }
    }

    #[test]
    fn the_map_of_nothing_is_a_map_with_nothing_in_it_but_the_places() {
        let place = Entity {
            props: vec![
                ("classname".to_string(), "info_player_start".to_string()),
                ("origin".to_string(), "-2208 82880 3882".to_string()),
                ("angle".to_string(), "270".to_string()),
            ],
        };
        let map = bare_map(vec![place]);
        assert_eq!((map.faces.len(), map.leaves.len()), (0, 2));
        assert_eq!(
            map.player_start(),
            Some((Vec3::new(-2208.0, 82880.0, 3882.0), 270.0))
        );
        for at in [Vec3::ZERO, Vec3::new(-150_000.0, 150_000.0, 30_000.0)] {
            // The eye is in the empty leaf, from which nothing of the map is drawn.
            assert_eq!(map.leaf_for_point(at), 1);
            assert!(map.visible_faces(1).is_empty());
            let t = map.trace(Hull::Player, at, at - Vec3::Z * 4096.0);
            assert!(!t.start_solid && t.fraction == 1.0);
            assert_eq!(map.light_point(at, at - Vec3::Z * 512.0), None);
        }
        let mesh = crate::world::build(&map, &crate::world::palette_from_bytes(None));
        assert!(mesh.indices.is_empty() && mesh.surfaces.is_empty());
        assert_eq!(mesh.air, gm_bsp::Atmosphere::default());
    }

    #[test]
    fn a_steps_triangles_take_their_cells_paint_and_its_skirts_hang_from_its_edges() {
        for cells in [8u32, 4, 2, 1] {
            let row = cells + 1;
            let all = step_indices(cells, |_, _| false);
            assert_eq!(all.len() as u32, 6 * cells * cells + 24 * cells);
            // The ground: both triangles of a cell begin at its south-west corner, whose
            // paint is the cell's (the first corner's is the triangle's).
            for (k, tri) in all[..(6 * cells * cells) as usize].chunks(3).enumerate() {
                let cell = k as u32 / 2;
                assert_eq!(tri[0] as u32, cell / cells * row + cell % cells);
            }
            // The skirts: each triangle begins at a lower corner and reaches the grid.
            for tri in all[(6 * cells * cells) as usize..].chunks(3) {
                assert!(tri[0] as u32 >= row * row);
                assert!(tri.iter().any(|&v| (v as u32) < row * row));
                assert!(tri.iter().all(|&v| (v as u32) < row * row + 4 * row));
            }
            // A cell that is a hole is not drawn, nor the skirt beside it.
            let holed = step_indices(cells, |a, b| (a, b) == (0, 0));
            let gone = 6 + if cells == 1 { 24 } else { 12 };
            assert_eq!(holed.len() + gone, all.len());
        }
    }

    #[test]
    fn a_tiles_skirts_hang_as_far_as_its_edges_stand_off_any_coarser_step() {
        // Rough ground: a ridge every third node, 70 units high.
        let tile = Tile::from_fn([2, -1], 1024, 16, |x, y| {
            (((x / 16) % 3) * 140 + ((y / 16) % 5) * 60) as i32
        })
        .unwrap();
        let drop = skirt_drop(&tile);
        let n = tile.cells();
        for step in 1..STEPS {
            let k = 1 << step;
            for t in 0..=n {
                let a = t / k * k;
                let b = (a + k).min(n);
                let line = |h: &dyn Fn(u32) -> f32| {
                    h(a) + (h(b) - h(a)) * (t - a) as f32 / (b - a).max(1) as f32
                };
                let south = |t: u32| tile.height(t, 0);
                let east = |t: u32| tile.height(n, t);
                assert!((south(t) - line(&south)).abs() + SKIRT_MARGIN <= drop + 1e-3);
                assert!((east(t) - line(&east)).abs() + SKIRT_MARGIN <= drop + 1e-3);
            }
        }
        // Level ground needs the margin and no more.
        let level = Tile::flat([0, 0], 1024, 16, 400).unwrap();
        assert_eq!(skirt_drop(&level), SKIRT_MARGIN);
    }

    #[test]
    fn the_step_is_the_first_whose_cells_cover_eight_pixels() {
        // 1080 lines at 75 degrees: 703.7 pixels a unit, one unit off. A cell of 128 units
        // covers eight pixels 11,259 units off (352 m), one of 256 twice as far.
        let pixels = 540.0 / (37.5f64).to_radians().tan();
        let step = |d: f64| step_at(d, 128.0, pixels, CELL_PIXELS as f64);
        assert_eq!((step(0.0), step(11_200.0), step(11_300.0)), (0, 0, 1));
        assert_eq!((step(22_500.0), step(22_600.0), step(45_000.0)), (1, 2, 2));
        assert_eq!((step(45_100.0), step(160_000.0)), (3, 3));
        // On a frame of 720 lines every step comes sooner by the lines' share.
        let step = |d: f64| step_at(d, 128.0, pixels * 720.0 / 1080.0, CELL_PIXELS as f64);
        assert_eq!((step(7_500.0), step(7_600.0)), (0, 1));
    }

    #[test]
    fn the_air_is_the_zones_the_eye_is_in_and_becomes_the_next_zones_across_the_line() {
        // Two zones that share the line x = 0, each 64,000 units wide.
        let west = zone(
            "west",
            &[[-64000, 0], [0, 0], [0, 64000], [-64000, 64000]],
            "0.00001",
        );
        let east = zone(
            "east",
            &[[0, 0], [64000, 0], [64000, 64000], [0, 64000]],
            "0.00003",
        );
        let airs = Airs::of(&[west, east]);
        let fog = |x: f32| airs.at(x, 32000.0).fog_density;
        let near = |a: f32, b: f32| (a - b).abs() < 1e-9;
        // Deep in a zone the air is its own; on the line half of each; 3,200 units (100 m)
        // inside, three parts of its own to one of the next.
        assert!(near(fog(-32000.0), 0.00001) && near(fog(32000.0), 0.00003));
        assert!(near(fog(-6400.0), 0.00001) && near(fog(6400.0), 0.00003));
        assert!(near(fog(0.0), 0.00002), "{}", fog(0.0));
        assert!(near(fog(-3200.0), 0.000015) && near(fog(3200.0), 0.000025));
        // Nowhere does it jump: a step of a unit moves it by a 12,800th of the difference.
        let mut x = -7000.0f32;
        while x < 7000.0 {
            assert!((fog(x + 1.0) - fog(x)).abs() < 2.0e-9, "{x}");
            x += 13.0;
        }
        // Outside every zone the air is the nearest zone's; with no zone there is none.
        assert!(near(airs.at(-70000.0, 32000.0).fog_density, 0.00001));
        assert!(near(airs.at(90000.0, -500.0).fog_density, 0.00003));
        assert_eq!(Airs::of(&[]).at(0.0, 0.0), Air::NONE);
        // The sky and the sun are the zones' too.
        let here = airs.at(-32000.0, 32000.0);
        assert!(here.sky.is_some() && here.sun.is_some());
    }

    #[test]
    fn a_zones_name_is_said_once_a_body_stands_inside_its_line() {
        // Two zones that share the line x = 0.
        let zones = [
            zone(
                "quarry_hills",
                &[[-64000, 0], [0, 0], [0, 64000], [-64000, 64000]],
                "0.00001",
            ),
            zone(
                "city",
                &[[0, 0], [64000, 0], [64000, 64000], [0, 64000]],
                "0.00003",
            ),
        ];
        let said = |x: f32, was: &str| zone_said(&zones, x, 32000.0, was);
        // A body put down anywhere in a zone is in it at once, on the line's very edge
        // too, whatever place it came from.
        assert_eq!(said(-5000.0, ""), Some("quarry_hills"));
        assert_eq!(said(-1.0, "town"), Some("quarry_hills"));
        assert_eq!(said(0.0, ""), Some("city"));
        // Walking east across the line: still the hills until four metres inside the
        // City, then the City; and back the same way.
        let mut here = "quarry_hills".to_string();
        let mut entered = Vec::new();
        for step in -100..=100 {
            let x = step as f32 * 4.0;
            let now = said(x, &here).unwrap().to_string();
            if now != here {
                entered.push((x, now.clone()));
                here = now;
            }
        }
        assert_eq!(entered, [(128.0, "city".to_string())]);
        // A body that walks along the line, a step to either side of it, stays where it
        // is: no name is said again.
        for k in 0..200 {
            let x = if k % 2 == 0 { -40.0 } else { 90.0 };
            assert_eq!(said(x, "city"), Some("city"));
            assert_eq!(said(x, "quarry_hills"), Some("quarry_hills"));
        }
        assert_eq!(said(-128.0, "city"), Some("quarry_hills"));
        // Outside every zone the body is where it was; with nowhere to have been, nowhere.
        assert_eq!(said(-70000.0, "quarry_hills"), Some("quarry_hills"));
        assert_eq!(said(-70000.0, ""), None);
        assert_eq!(zone_said(&[], 0.0, 0.0, "city"), None);
        // A zone's air names what is heard in it, as a map's worldspawn does.
        let mut zones = zones;
        zones[1]
            .air
            .push(("gm_ambience".to_string(), "murmur,wind".to_string()));
        assert_eq!(zone_ambience(&zones, "city"), Some("murmur,wind"));
        assert_eq!(zone_ambience(&zones, "quarry_hills"), None);
        assert_eq!(zone_ambience(&zones, "town"), None);
    }

    #[test]
    fn a_body_at_the_edge_of_what_the_zone_sends_dissolves_in_and_out() {
        let mut edge: Edge<&str> = Edge::default();
        let dt = 1.0 / 64.0;
        // First sent: a sixteenth of it in the first frame, all of it a quarter of a
        // second on, and all of it from then on.
        edge.begin();
        assert_eq!(edge.sent(7, "at the gate", dt), 1.0 / 16.0);
        assert!(edge.gone(dt).is_empty());
        let mut share = 0.0;
        for _ in 0..15 {
            edge.begin();
            share = edge.sent(7, "on the road", dt);
            assert!(edge.gone(dt).is_empty());
        }
        assert_eq!(share, 1.0);
        edge.begin();
        assert_eq!(edge.sent(7, "by the well", dt), 1.0);
        // Sent no more: what was last kept of it is handed back for a quarter of a
        // second, less of it in every frame, and then it is forgotten.
        let mut shares = Vec::new();
        for frame in 1..=20 {
            edge.begin();
            let gone = edge.gone(dt);
            if let [(key, kept, secs, share)] = gone[..] {
                assert_eq!((key, kept), (7, "by the well"));
                assert!((secs - frame as f32 * dt).abs() < 1e-6);
                shares.push(share);
            } else {
                assert!(gone.is_empty());
            }
        }
        assert_eq!(shares.len(), 15);
        assert!(shares.windows(2).all(|w| w[1] < w[0]) && shares[0] == 15.0 / 16.0);
        // A body that comes and goes with every snapshot (two about as far as each other
        // changing rank) is never whole and never pops: its share goes up and down by a
        // frame's worth, from where it was.
        let mut edge: Edge<u8> = Edge::default();
        let mut last = 0.0;
        for frame in 0..64 {
            edge.begin();
            let share = if frame % 8 < 4 {
                edge.sent(9, 0, dt)
            } else {
                edge.gone(dt).first().map_or(0.0, |g| g.3)
            };
            assert!(
                (share - last).abs() <= 1.0 / 16.0 + 1e-6,
                "{frame}: {last} {share}"
            );
            last = share;
        }
        // Two bodies let go in one frame come back in the order of their keys; nobody is
        // kept once the zone is left.
        let mut edge: Edge<u8> = Edge::default();
        edge.begin();
        edge.sent(5, 0, 1.0);
        edge.sent(3, 0, 1.0);
        edge.begin();
        let keys: Vec<u32> = edge.gone(dt).iter().map(|g| g.0).collect();
        assert_eq!(keys, [3, 5]);
        edge.clear();
        edge.begin();
        assert!(edge.gone(dt).is_empty());
    }

    #[test]
    fn level_ground_in_the_sun_is_lit_as_light_bakes_a_pieces_floor() {
        let z = zone("city", &[[0, 0], [1, 0], [0, 1]], "0.00001");
        let light = Light::of(&z.worldspawn()).unwrap();
        // The plateaus of the gate piece's lightmaps, bytes: its floor in the sun, and a
        // wall turned from it over ground in shade (the least light).
        let floor = light.on(Vec3::Z);
        for (k, baked) in [113.8f32, 109.4, 102.5].into_iter().enumerate() {
            assert!(
                (floor[k] * 127.5 - baked).abs() < 2.0,
                "{k}: {}",
                floor[k] * 127.5
            );
        }
        assert!((light.least[0] * 127.5 - 12.0).abs() < 0.1);
        // A wall turned from the sun stands on lit ground here: over the least light by
        // what the ground gives back, and well under the ground itself.
        let away = light.on(Vec3::new(1.0, 0.0, 0.0));
        assert!(
            away[0] > 2.0 * light.least[0] && away[0] < 0.5 * floor[0],
            "{away:?}"
        );
        // The west wall takes the sun at 0.74: about what the floor takes, as on the piece.
        let west = light.on(Vec3::new(-1.0, 0.0, 0.0));
        assert!((west[0] - floor[0]).abs() < 0.2, "{west:?} {floor:?}");
        // A body's light is the floor's.
        assert_eq!(light.on(Vec3::Z), floor);
    }

    /// A land of two tiles of eight cells with a house across their shared edge, a tower
    /// on the east one and an unseen trunk, in one zone; written and opened.
    fn small_land(name: &str) -> (std::path::PathBuf, Land) {
        use gm_land::make;
        let tiles = [[0, 0], [1, 0]]
            .map(|at| {
                let tile = Tile::from_fn(at, 1024, 128, |x, y| ((x + y) / 8) as i32).unwrap();
                let kinds = (0..64).map(|k| (k % 2) as u8).collect();
                (
                    tile,
                    TileData {
                        kinds,
                        ..TileData::default()
                    },
                )
            })
            .to_vec();
        let solids = vec![
            make::house(
                [1024.0, 500.0],
                [96.0, 64.0],
                17.0,
                200.0,
                296.0,
                true,
                48.0,
            )
            .unwrap(),
            make::block([1600.0, 300.0], [40.0, 40.0], 0.0, 200.0, 900.0).unwrap(),
            make::block([300.0, 300.0], [8.0, 8.0], 0.0, 100.0, 300.0).unwrap(),
        ];
        let looks = vec![
            Look { walls: 2, roof: 3 },
            Look { walls: 2, roof: 2 },
            Look { walls: 4, roof: 4 },
        ];
        let paint = |key: &str, rgb| Paint {
            key: key.into(),
            rgb,
        };
        let source = gm_land::Source {
            side: 1024,
            spacing: 128,
            tiles,
            solids,
            looks,
            zones: vec![zone(
                "hills",
                &[[0, 0], [2048, 0], [2048, 1024], [0, 1024]],
                "0.00001",
            )],
            places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"512 512 200\"\n}\n"
                .into(),
            palette: vec![
                paint("bo_hills", [130, 136, 90]),
                paint("bo_road", [176, 156, 120]),
                paint("bo_wall", [200, 190, 170]),
                paint("bo_roof", [170, 80, 60]),
                paint("unseen", [255, 0, 255]),
            ],
            // Two pines by rule, one on each tile.
            instances: [300, 1600]
                .map(|x| gm_land::file::Instance {
                    model: 0,
                    at: [x * 4, 300 * 4, 100 * 4],
                    yaw: 450,
                    scale: 2000,
                })
                .to_vec(),
            models: vec!["bo_pine".into()],
            ..Default::default()
        };
        let dir =
            std::env::temp_dir().join(format!("gm-client-land-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        source.write(&dir).unwrap();
        let land = Land::open(&dir, None, 4096.0).unwrap();
        (dir, land)
    }

    #[test]
    fn a_land_is_opened_about_its_start_and_meshed_tile_by_tile() {
        let (dir, land) = small_land("opened");
        let mesh = land.mesh.as_ref().unwrap();
        assert_eq!((mesh.tiles.len(), mesh.side, mesh.spacing), (2, 1024, 128));
        // Four steps: 8, 4, 2 and 1 cells a side, each with its grid and its skirts.
        let per_tile: u32 = [8u32, 4, 2, 1]
            .iter()
            .map(|m| (m + 1) * (m + 1) + 4 * (m + 1))
            .sum();
        for tile in &mesh.tiles {
            assert_eq!(tile.ground.len() as u32, per_tile);
            assert_eq!(tile.first, [0, 117, 117 + 45, 117 + 45 + 21]);
            assert!(tile.holed.is_none());
        }
        // The house crosses the edge and is in both tiles' files: the west tile, first in
        // the land's order, draws it; the tower is the east tile's; the trunk is unseen.
        assert_eq!(land.opened.solids_drawn, 2);
        assert_eq!(
            (mesh.tiles[0].solids_made, mesh.tiles[1].solids_made),
            (1, 1)
        );
        // Each tile keeps the trees that stand on it, and the land's list of their models
        // goes to the renderer with the meshes.
        assert_eq!(land.opened.trees, 2);
        assert_eq!(mesh.models, ["bo_pine"]);
        for tile in &mesh.tiles {
            assert_eq!(
                (tile.grove.instances.len(), tile.grove.blocks.len()),
                (1, 1)
            );
        }
        // A house: four walls, two roof planes, two gable ends, an underside.
        assert_eq!(mesh.tiles[0].solids.len(), 4 * 4 + 2 * 4 + 2 * 3 + 4);
        assert_eq!(
            mesh.tiles[0].solid_indices.len(),
            3 * (4 * 2 + 2 * 2 + 2 + 2)
        );
        // Its bounds reach past the tile it is drawn with.
        assert!(mesh.tiles[0].solid_bounds.1[0] > 1024.0);
        // A corner of the ground wears the mean of the cells about it (no pack here, so
        // each paint its own colour): the land's corner its one cell's, the next corner
        // along half the hills' and half the road's, in light; the coarser steps likewise.
        let first = &mesh.tiles[0].ground;
        assert_eq!(&first[0].paint[..3], &[130, 136, 90]);
        let half = [0, 1, 2]
            .map(|c| to_byte((to_light([130, 136, 90][c]) + to_light([176, 156, 120][c])) / 2.0));
        assert_eq!(&first[1].paint[..3], &half);
        let coarse = &first[117].paint;
        assert!(coarse[0] > 130 && coarse[0] < 176, "{coarse:?}");
        // Each tile's kinds go to the GPU with a ring of its neighbours': the west tile's
        // east ring is the east tile's west column, its west ring (no tile) its own.
        let (n, block) = (8usize, 10usize);
        let kinds = &mesh.tiles[0].kinds;
        assert_eq!(kinds.len(), block * block);
        for j in 1..=n {
            assert_eq!(kinds[j * block + n + 1], 0, "the east tile's first column");
            assert_eq!(kinds[j * block], 0, "its own first column again");
            assert_eq!(kinds[j * block + 2], 1);
        }
        // A corner's height is its node's, and its normal leans against the slope.
        let v = first[9 + 1];
        assert_eq!((v.node, v.rise), (1 | (1 << 8), 128 * 2 / 8));
        assert!(v.slope[0] < 0 && v.slope[1] < 0);
        // The body starts at the land's spawn, on its ground; the air is the zone's.
        let map = land.bare_map();
        assert_eq!(
            map.player_start(),
            Some((Vec3::new(512.0, 512.0, 200.0), 0.0))
        );
        let down = land.world.trace(
            Hull::Player,
            Vec3::new(512.0, 512.0, 200.0),
            Vec3::new(512.0, 512.0, -200.0),
        );
        assert!(
            down.fraction < 1.0 && (down.end.z - (32.0 + 24.0)).abs() < 2.0,
            "{down:?}"
        );
        // A start at the ground's own height is in it on this slope; it is lifted clear by
        // less than a unit, and a start in the air is left where it is.
        use gm_core::trace::Contents;
        let rest = Vec3::new(512.0, 512.0, 32.0 + 24.0);
        assert_eq!(
            land.world.point_contents(Hull::Player, rest),
            Contents::Solid
        );
        let freed = land.free_start(rest);
        assert!(freed.z > rest.z && freed.z - rest.z <= 1.5, "{freed}");
        assert_ne!(
            land.world.point_contents(Hull::Player, freed),
            Contents::Solid
        );
        assert_eq!(
            land.free_start(rest + Vec3::Z * 40.0),
            rest + Vec3::Z * 40.0
        );
        // A start far under the ground is brought up to it, whatever the depth: 40, 500
        // and 9,000 units under all stand where the start at the ground's height stands.
        for under in [40.0, 500.0, 9000.0] {
            assert_eq!(land.free_start(rest - Vec3::Z * under), freed, "{under}");
        }
        assert!(land.airs.at(512.0, 512.0).sky.is_some());
        assert!(land.body_light()[0] > 0.8);
        // Opened too far from every tile, a land is refused with a sentence.
        let far_off = Land::open(&dir, Some([900_000.0, 0.0, 0.0, 0.0]), 4096.0);
        assert!(
            far_off
                .err()
                .unwrap()
                .to_string()
                .contains("no tile of the land")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_body_walks_past_what_is_drawn_on_a_world_that_is_whole() {
        use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
        let (dir, whole) = small_land("past");
        assert_eq!(whole.opened.tiles, 2);
        // Opened 300 units about a start in the west tile: the west tile alone is meshed
        // and drawn; the world a body walks on holds both, whatever is drawn.
        let land = Land::open(&dir, Some([100.0, 512.0, 200.0, 0.0]), 300.0).unwrap();
        assert_eq!((land.opened.tiles, land.opened.tiles_of_land), (1, 2));
        assert_eq!(land.mesh.as_ref().map(|m| m.tiles.len()), Some(1));
        let walk = |world: &LandWorld, from: Vec3, yaw: f32| {
            let mut body = PlayerState::new(from);
            let input = MoveInput {
                yaw,
                forward: 1.0,
                ..Default::default()
            };
            // Four seconds at 320 units a second: 1,280 units if nothing stops it.
            for _ in 0..64 * 4 {
                player_move(world, &MoveVars::QUAKE, &mut body, &input, 1.0 / 64.0);
            }
            body
        };
        // East, past the far plane and over the tile that is not drawn: the body walks on,
        // on the ground, to the bit where it walks on the land opened whole. (It fell for
        // ever there while the world held only what was drawn.)
        let from = Vec3::new(700.0, 512.0, 100.0);
        let (east, on) = (walk(&land.world, from, 0.0), walk(&whole.world, from, 0.0));
        assert!(east.origin.x > 1800.0 && east.on_ground, "{east:?}");
        assert_eq!(east.origin.to_array(), on.origin.to_array());
        // West, where the land lists no tile, is the land's end, as it was.
        let west = walk(&land.world, Vec3::new(300.0, 512.0, 100.0), 180.0);
        assert!(west.origin.x < -16.0 && !west.on_ground, "{west:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zones_land_is_found_by_its_name_and_opened_whole_if_it_is_the_zones() {
        let (dir, about) = small_land("zones");
        let lands = dir.parent().unwrap();
        let name = dir.file_name().unwrap().to_str().unwrap();
        // Found by its name under the lands' directory, as a map's file is under the
        // maps'; a name with no land there is not.
        assert_eq!(Land::named(lands, name).as_deref(), Some(dir.as_path()));
        assert_eq!(Land::named(lands, "no-such-land"), None);
        // The zone's hash is this land's: it is opened whole, wherever its start is, and
        // drawn as far as the adapter draws a land.
        let opts = crate::Options::default();
        let land = Land::open_whole(&dir, about.hash, &opts, false).unwrap();
        assert_eq!((land.opened.tiles, land.opened.tiles_of_land), (2, 2));
        assert_eq!((land.hash, land.far), (about.hash, FAR * RING));
        assert!(land.mesh.as_ref().is_some_and(|m| m.tiles.len() == 2));
        let cpu = Land::open_whole(&dir, about.hash, &opts, true).unwrap();
        assert_eq!(cpu.far, FAR_CPU * RING);
        let asked = crate::Options {
            land_far: Some(20_000.0),
            ..crate::Options::default()
        };
        let near = Land::open_whole(&dir, about.hash, &asked, false).unwrap();
        assert_eq!((near.far, near.opened.tiles), (20_000.0 * RING, 2));
        // A land of that name that is another build is refused before a tile is read,
        // in a sentence that names both hashes.
        let other = Land::open_whole(&dir, about.hash ^ 1, &opts, false)
            .err()
            .unwrap()
            .to_string();
        assert!(
            other.contains("another build of the land")
                && other.contains(&format!("{:016x}", about.hash))
                && other.contains(&format!("{:016x}", about.hash ^ 1)),
            "{other}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_land_opened_whole_is_the_zones_own_collider_to_the_bit() {
        use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
        let (dir, about) = small_land("bits");
        let land = Land::open_whole(&dir, about.hash, &crate::Options::default(), false).unwrap();
        // What a zone makes of the same directory (gm-server's `ZoneWorld::load_land`).
        let zone = LandDir::open(&dir).unwrap().world().unwrap();
        let bits = |t: gm_core::trace::Trace| {
            (
                t.fraction.to_bits(),
                t.end.to_array().map(f32::to_bits),
                t.plane_normal.to_array().map(f32::to_bits),
                t.plane_dist.to_bits(),
                t.start_solid,
                t.all_solid,
            )
        };
        // Sweeps of a body and of a point: down onto the ground, level through the house
        // on the tiles' shared edge and the tower, slanting off the land's end.
        let (mut swept, mut stopped) = (0, 0);
        for i in 0..42 {
            for j in 0..21 {
                let from = Vec3::new(i as f32 * 49.7 + 3.3, j as f32 * 48.9 + 1.7, 260.0);
                let ends = [
                    from - Vec3::Z * 400.0,
                    from + Vec3::new(700.0, 90.0, -120.0),
                    from + Vec3::new(-900.0, -400.0, -200.0),
                ];
                for to in ends {
                    for hull in [Hull::Player, Hull::Point] {
                        let (ours, theirs) =
                            (land.world.trace(hull, from, to), zone.trace(hull, from, to));
                        assert_eq!(bits(ours), bits(theirs), "{hull:?} {from} to {to}");
                        swept += 1;
                        stopped += (ours.fraction < 1.0) as u32;
                    }
                }
            }
        }
        assert!(swept == 5292 && stopped > 2000, "{stopped} of {swept}");
        // A body walked by the zone's own movement over both tiles, round the tower and
        // into the house's wall: the same place and speed on both, every tick.
        let mut bodies = [PlayerState::new(Vec3::new(200.0, 300.0, 120.0)); 2];
        for tick in 0..64 * 8 {
            let input = MoveInput {
                yaw: (tick / 96) as f32 * 37.0,
                forward: 1.0,
                jump: tick % 160 == 0,
                ..Default::default()
            };
            player_move(
                &land.world,
                &MoveVars::QUAKE,
                &mut bodies[0],
                &input,
                1.0 / 64.0,
            );
            player_move(&zone, &MoveVars::QUAKE, &mut bodies[1], &input, 1.0 / 64.0);
            let place =
                |b: &PlayerState| (b.origin.to_array().map(f32::to_bits), b.velocity.to_array());
            assert_eq!(place(&bodies[0]), place(&bodies[1]), "tick {tick}");
        }
        assert!(bodies[0].origin.distance(Vec3::new(200.0, 300.0, 120.0)) > 300.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn water_is_drawn_with_the_tiles_whose_ground_dips_under_it() {
        // Two tiles: a channel 100 units deep along the west one, the east one level at
        // the banks' height; a reach across both, 50 units over the channel's bed.
        let ground = |x: i64, y: i64| {
            if x < 1024 && (384..=640).contains(&y) {
                0
            } else {
                400
            }
        };
        let channel = Tile::from_fn([0, 0], 1024, 128, ground).unwrap();
        let level = Tile::from_fn([1, 0], 1024, 128, ground).unwrap();
        let source = gm_land::Source {
            side: 1024,
            spacing: 128,
            tiles: vec![(channel, TileData::default()), (level, TileData::default())],
            zones: vec![zone(
                "hills",
                &[[0, 0], [2048, 0], [2048, 1024], [0, 1024]],
                "0.00001",
            )],
            waters: vec![gm_land::regions::Water {
                key: "river.00".into(),
                level: 200,
                outline: vec![[100, 300], [1900, 300], [1900, 700], [100, 700]],
            }],
            places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"512 100 200\"\n}\n"
                .into(),
            palette: vec![Paint {
                key: "bo_water".into(),
                rgb: [64, 104, 132],
            }],
            ..Default::default()
        };
        let dir = std::env::temp_dir().join(format!("gm-client-land-water-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        source.write(&dir).unwrap();
        let land = Land::open(&dir, None, 4096.0).unwrap();
        let mesh = land.mesh.as_ref().unwrap();
        let (west, east) = (&mesh.tiles[0], &mesh.tiles[1]);
        // The east tile's ground stands over the water everywhere: nothing of it there.
        assert_eq!((east.water_triangles, east.solid_indices.len()), (0, 0));
        // The west tile draws the reach as far as its own square: flat at the level, in
        // the water's paint, facing up, its area the outline's within the tile.
        assert!(west.water_triangles >= 2);
        assert_eq!(west.solid_indices.len(), 3 * west.water_triangles);
        assert_eq!(land.opened.water_triangles, west.water_triangles);
        let mut area = 0.0;
        for tri in west.solid_indices.chunks(3) {
            let c = [0, 1, 2].map(|k| west.solids[tri[k] as usize]);
            for v in &c {
                assert_eq!(
                    (v.pos[2], v.normal, v.paint),
                    (50.0, [0, 0, 127, 0], [64, 104, 132, wear::NO_LAYER])
                );
                assert!(
                    (100.0..=1024.0).contains(&v.pos[0]) && (300.0..=700.0).contains(&v.pos[1])
                );
            }
            let (a, b, c) = (c[0].pos, c[1].pos, c[2].pos);
            let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            assert!(
                twice > 0.0,
                "a triangle of water turns left seen from above"
            );
            area += twice * 0.5;
        }
        assert_eq!(area, (1024.0 - 100.0) * 400.0);
        // What it reaches is in the tile's bounds, for the view's test.
        assert_eq!(
            west.solid_bounds,
            ([100.0, 300.0, 50.0], [1024.0, 700.0, 50.0])
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One level tile with the North Gate's own map standing on it as a piece.
    fn land_with_the_gate(name: &str) -> (std::path::PathBuf, Land) {
        let maps = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps/built");
        let tile = Tile::flat([0, 0], 8192, 128, 1088 * 4).unwrap();
        let source = gm_land::Source {
            side: 8192,
            spacing: 128,
            tiles: vec![(tile, TileData::default())],
            pieces: vec![gm_land::land::PieceSource {
                name: "north_gate".into(),
                offset: [4096, 4096, 1088],
                mins: [-1024, -448, -128],
                maxs: [1024, 576, 800],
                bsp: std::fs::read(maps.join("north_gate.bsp")).unwrap(),
                lit: Some(std::fs::read(maps.join("north_gate.lit")).unwrap()),
            }],
            zones: vec![zone(
                "city",
                &[[0, 0], [8192, 0], [8192, 8192], [0, 8192]],
                "0.00001",
            )],
            places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"4096 6000 1112\"\n}\n"
                .into(),
            ..Default::default()
        };
        let dir =
            std::env::temp_dir().join(format!("gm-client-land-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        source.write(&dir).unwrap();
        let land = Land::open(&dir, None, 16_000.0).unwrap();
        (dir, land)
    }

    #[test]
    fn a_piece_is_its_maps_mesh_without_its_sky_and_its_props_stand_on_the_land() {
        let (dir, land) = land_with_the_gate("piece");
        let pieces = land.piece_meshes(&crate::world::palette_from_bytes(None));
        assert_eq!(pieces.len(), 1);
        let (place, mesh) = &pieces[0];
        assert_eq!(
            (place.offset, place.low, place.high),
            (
                [4096, 4096, 1088],
                [-1024.0, -448.0, -128.0],
                [1024.0, 576.0, 800.0]
            )
        );
        // The gate's own faces, none of its sealing sky (64 units outside its bounds):
        // every corner drawn lies within the bounds, and the floor reaches their edges.
        assert_eq!(mesh.indices.len(), 3 * 1152);
        let drawn: Vec<Vec3> = mesh
            .indices
            .iter()
            .map(|&i| Vec3::from(mesh.vertices[i as usize].pos))
            .collect();
        for p in &drawn {
            assert!(
                (0..3).all(|a| p[a] >= place.low[a] && p[a] <= place.high[a]),
                "{p}"
            );
        }
        assert!(
            mesh.indices
                .iter()
                .all(|&i| mesh.vertices[i as usize].layer & crate::world::SKY_FLAG == 0)
        );
        let reach = |a: usize| {
            let on = drawn.iter().filter(|p| p.z == 0.0).map(|p| p[a]);
            (
                on.clone().fold(f32::MAX, f32::min),
                on.fold(f32::MIN, f32::max),
            )
        };
        assert_eq!((reach(0), reach(1)), ((-1024.0, 1024.0), (-448.0, 576.0)));
        // Its lightmap came with it: an atlas of more than the two plain blocks.
        assert!(mesh.lightmap.width * mesh.lightmap.height > 16);
        // The map of nothing holds the land's start and the piece's props and flames where
        // they stand on the land, and not the piece's own spawn.
        let map = land.bare_map();
        let props = map.props();
        assert_eq!((props.len(), map.flames().len()), (12, 6));
        let grille = props.iter().find(|p| p.model == "portcullis").unwrap();
        assert_eq!(grille.origin.y, 4096.0 + 288.0);
        assert_eq!(grille.origin.z, 1088.0 + 224.0);
        assert_eq!(
            map.player_start(),
            Some((Vec3::new(4096.0, 6000.0, 1112.0), 0.0))
        );
        assert!(map.entities.iter().all(|e| e.classname() != "gm_spawn"));
        // A body in the passage stands in the piece's shade; outside the bounds, and over
        // the towers' tops where the map has no floor under it, in the land's sun.
        let open = land.body_light();
        let passage = land.body_light_at(Vec3::new(4096.0, 4096.0, 1088.0 + 24.0));
        assert!(passage[0] < 0.7 * open[0], "{passage:?} {open:?}");
        assert_eq!(land.body_light_at(Vec3::new(4096.0, 7000.0, 1112.0)), open);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_piece_is_seen_in_its_own_coordinates_through_the_lands_fog() {
        let place = PiecePlace {
            offset: [0, 47_552, 1088],
            low: [-1024.0, -448.0, -128.0],
            high: [1024.0, 576.0, 800.0],
        };
        let far = 160_000.0f32;
        let view = |eye: Vec3, towards: Vec3| {
            reversed_for_test(far) * glam::camera::rh::view::look_to_mat4(eye, towards, Vec3::Z)
        };
        // From the road outside, looking south at it: seen, and a corner of the piece
        // comes out where the land's own matrix puts that corner of the land.
        let eye = Vec3::new(0.0, 50_432.0, 1272.0);
        let vp = view(eye, -Vec3::Y);
        let (own, density) = piece_view(vp, &place, far, 0.000_011).unwrap();
        let corner = Vec3::new(512.0, 448.0, 704.0);
        let (a, b) = (
            own * corner.extend(1.0),
            vp.as_dmat4() * DVec3::new(512.0, 47_552.0 + 448.0, 1088.0 + 704.0).extend(1.0),
        );
        for k in 0..4 {
            assert!((a[k] as f64 - b[k]).abs() < 2e-3 * b.w.abs(), "{a} {b}");
        }
        // Near it the fog is the zone's own, to the bit.
        assert_eq!(density, 0.000_011);
        // Looking away from it, and from beyond the far plane: not drawn.
        assert!(piece_view(view(eye, Vec3::Y), &place, far, 0.000_011).is_none());
        let beyond = Vec3::new(0.0, 47_552.0 + 161_000.0, 1272.0);
        assert!(piece_view(view(beyond, -Vec3::Y), &place, far, 0.000_011).is_none());
        // In the last fifth before the far plane the land's fog closes on its colour: the
        // density a map's fog needs for the same share there is the land's fog's.
        for d in [100_000.0f32, 130_000.0, 144_000.0, 158_000.0] {
            let eye = Vec3::new(0.0, 47_552.0 + 64.0 + d, 1088.0 + 336.0);
            let (_, density) = piece_view(view(eye, -Vec3::Y), &place, far, 0.000_011).unwrap();
            let map_fog = 1.0 - (-density * d).exp();
            let t = ((d - far * CLOSING) / (far * (1.0 - CLOSING))).clamp(0.0, 1.0);
            let land_fog = 1.0 - (-0.000_011 * d).exp() * (1.0 - t * t * (3.0 - 2.0 * t));
            assert!(
                (map_fog - land_fog).abs() < 1e-4,
                "{d}: {map_fog} {land_fog}"
            );
        }
    }

    /// A land's projection (render.rs `reversed`): the depth 1 at the near plane.
    fn reversed_for_test(far: f32) -> Mat4 {
        glam::camera::rh::proj::directx::perspective(1.3, 16.0 / 9.0, far, 4.0)
    }

    #[test]
    fn a_frames_tiles_are_those_in_view_and_within_the_far_plane() {
        // A box in front of an eye that looks along x, one behind it, one past the far plane.
        let eye = DVec3::new(0.0, 0.0, 100.0);
        let p = glam::camera::rh::proj::directx::perspective(1.3, 16.0 / 9.0, 4000.0, 4.0);
        let vp =
            (p * glam::camera::rh::view::look_to_mat4(eye.as_vec3(), Vec3::X, Vec3::Z)).as_dmat4();
        let (r0, r1, r2, r3) = (vp.row(0), vp.row(1), vp.row(2), vp.row(3));
        let planes = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2];
        let cube = |x: f64, y: f64| {
            (
                DVec3::new(x, y, 0.0),
                DVec3::new(x + 100.0, y + 100.0, 50.0),
            )
        };
        let seen = |x: f64, y: f64| in_view(&planes, cube(x, y).0, cube(x, y).1);
        assert!(seen(500.0, -50.0) && seen(3000.0, 1000.0));
        assert!(!seen(-700.0, -50.0), "behind the eye");
        assert!(!seen(500.0, 5000.0), "off to the side");
        assert!(!seen(4500.0, -50.0), "past the far plane");
        assert_eq!(
            gap(eye, cube(500.0, -50.0).0, cube(500.0, -50.0).1),
            502.4937810560445
        );
        assert_eq!(
            gap(
                DVec3::new(50.0, 50.0, 25.0),
                cube(0.0, 0.0).0,
                cube(0.0, 0.0).1
            ),
            0.0
        );
    }

    /// The Classic style's click on a land's own collider, through
    /// the view-projection a land's frame has (`render::reversed`: `Depth::Land`). A row
    /// of 24 level tiles of 8,192 units, so that the land is longer than the far plane,
    /// as the pair is. A body stands 600 units in front of an eye that
    /// looks down at it; the pointer is in the frame's middle, on the body, and then on
    /// the ground beside it.
    #[test]
    fn on_land_a_click_picks_the_body_under_the_pointer_and_walks_to_the_ground() {
        use crate::rpg::{Body, Rpg};
        let tiles = (0..24)
            .map(|i| {
                (
                    Tile::flat([i, 0], 8192, 128, 0).unwrap(),
                    TileData::default(),
                )
            })
            .collect();
        let world = LandWorld::from_parts(Parts {
            tiles,
            pieces: Vec::new(),
            zones: Vec::new(),
            waters: Vec::new(),
            places: Vec::new(),
        })
        .unwrap();
        let size = (1920.0f32, 1080.0f32);
        let eye = Vec3::new(1000.0, 4096.0, 300.0);
        let body = Body {
            id: 7,
            origin: Vec3::new(1600.0, 4096.0, 24.0),
            frame: gm_core::vocab::ArchetypeFrame::Striker,
            crouched: false,
            enemy: true,
        };
        let towards = (body.capsule().center() - eye).normalize();
        let vp = glam::camera::rh::proj::directx::perspective(
            75f32.to_radians(),
            size.0 / size.1,
            FAR,
            crate::render::NEAR,
        ) * glam::camera::rh::view::look_to_mat4(eye, towards, Vec3::Z);
        let mid = (size.0 * 0.5, size.1 * 0.5);
        let (from, dir) = Rpg::ray(vp, size, mid).unwrap();
        let picked = Rpg::pick(&world, from, dir, &[body]).map(|b| b.id);
        let mut rpg = Rpg::new();
        rpg.on_land = true;
        let (from, dir) = Rpg::ray(vp, size, (mid.0 + 300.0, mid.1 + 100.0)).unwrap();
        rpg.press_on(&world, from, dir, None);
        println!(
            "on land: picked {picked:?}; the click on the ground 600 units off is a walk to {:?}, {:.0} units from the body's place",
            rpg.walk,
            rpg.walk.map_or(f32::NAN, |g| g.distance(body.origin)),
        );
        assert_eq!(picked, Some(7), "the body under the pointer");
        assert!(
            rpg.walk.is_some_and(|g| g.distance(body.origin) < 1200.0),
            "a click on the ground beside the body is a walk to {:?}",
            rpg.walk
        );
    }

    /// A land of two tiles of 64 cells, the west one level ground and every cell of the
    /// east one a hole (a piece as large as a tile stands there); its start in the west.
    fn holed_land() -> gm_land::Source {
        let west = Tile::flat([0, 0], 8192, 128, 0).unwrap();
        let mut east = Tile::flat([1, 0], 8192, 128, 0).unwrap();
        for j in 0..64 {
            for i in 0..64 {
                east.set_hole(i, j, true);
            }
        }
        gm_land::Source {
            side: 8192,
            spacing: 128,
            tiles: vec![(west, TileData::default()), (east, TileData::default())],
            zones: vec![zone(
                "hills",
                &[[0, 0], [16384, 0], [16384, 8192], [0, 8192]],
                "0.00001",
            )],
            places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"4096 4096 200\"\n}\n"
                .into(),
            ..Default::default()
        }
    }

    /// Review RV1, finding 2: a tile whose every cell is a hole has empty lists of its own
    /// at every step, and a frame does not draw its ground at any (binding an empty list
    /// ended the client the moment the tile came into view).
    #[test]
    fn a_tile_that_is_all_hole_is_drawn_at_no_step() {
        let dir = std::env::temp_dir().join(format!("gm-client-land-holed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        holed_land().write(&dir).unwrap();
        let land = Land::open(&dir, None, FAR).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mesh = land.mesh.as_ref().unwrap();
        let shared: [u32; STEPS] = std::array::from_fn(|step| {
            let m = 64 >> step;
            step_indices(m, |_, _| false).len() as u32
        });
        let counts = |at: [i32; 2]| {
            let tile = mesh.tiles.iter().find(|t| t.at == at).unwrap();
            let own = tile
                .holed
                .as_ref()
                .map(|own| own.each_ref().map(|l| l.len() as u32));
            (0..STEPS)
                .map(|step| ground_indices(own.as_ref(), &shared, step))
                .collect::<Vec<_>>()
        };
        assert_eq!(counts([1, 0]), [None; STEPS]);
        assert_eq!(
            counts([0, 0]),
            shared.map(Some).to_vec(),
            "the level tile is drawn at every step"
        );
    }

    /// The same land written where `GM_HOLED_LAND` says, for a run of the client itself:
    /// `gm-client --offline --headless --land $GM_HOLED_LAND --start 4096,4096,200,0 ..`
    /// looks east at the tile that is all hole.
    #[test]
    #[ignore = "writes a land for a run of the client"]
    fn write_the_land_with_a_tile_that_is_all_hole() {
        let dir = std::path::PathBuf::from(std::env::var("GM_HOLED_LAND").expect("GM_HOLED_LAND"));
        let _ = std::fs::remove_dir_all(&dir);
        holed_land().write(&dir).unwrap();
    }

    /// Review RV1, finding 6: a step's corners and skirts are named by a u16, so a grid of
    /// more than 253 cells a side is refused with a sentence, not drawn wrong.
    #[test]
    fn a_grid_finer_than_its_corners_can_be_named_is_refused() {
        let corners = |n: u32| (n + 1) * (n + 1) + 4 * (n + 1);
        assert!(corners(MAX_CELLS) <= 65_536 && corners(MAX_CELLS + 1) > 65_536);
        let indices = step_indices(MAX_CELLS, |_, _| false);
        assert_eq!(
            indices.iter().map(|&v| v as u32).max(),
            Some(corners(MAX_CELLS) - 1)
        );
        let dir = std::env::temp_dir().join(format!("gm-client-land-fine-{}", std::process::id()));
        for (cells, refused) in [(MAX_CELLS, false), (MAX_CELLS + 1, true)] {
            let _ = std::fs::remove_dir_all(&dir);
            gm_land::Source {
                side: cells * 4,
                spacing: 4,
                tiles: vec![(
                    Tile::flat([0, 0], cells * 4, 4, 0).unwrap(),
                    TileData::default(),
                )],
                places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"8 8 200\"\n}\n"
                    .into(),
                ..Default::default()
            }
            .write(&dir)
            .unwrap();
            let opened = Land::open(&dir, None, FAR);
            assert_eq!(opened.is_err(), refused, "{cells} cells");
            if refused {
                let said = opened.err().unwrap().to_string();
                assert!(said.contains("253 at most"), "{said}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Review RV1, finding 5: a land whose lake's outline is the square of two thousand
    /// million units each way (gm-land writes it, reads it and answers for it) is opened,
    /// its water cut to the tiles held, and nothing panics.
    #[test]
    fn a_land_whose_water_reaches_to_the_ends_of_i32_is_opened() {
        let far = 2_000_000_000;
        let dir =
            std::env::temp_dir().join(format!("gm-client-land-wide-water-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        gm_land::Source {
            side: 1024,
            spacing: 128,
            tiles: [[0, 0], [1, 0]]
                .map(|at| (Tile::flat(at, 1024, 128, 400).unwrap(), TileData::default()))
                .to_vec(),
            waters: vec![gm_land::regions::Water {
                key: "lake".into(),
                level: 200 * 4,
                outline: vec![[-far, -far], [far, -far], [far, far], [-far, far]],
            }],
            places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"512 512 300\"\n}\n"
                .into(),
            ..Default::default()
        }
        .write(&dir)
        .unwrap();
        let land = Land::open(&dir, None, 4096.0).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        // Each tile's square is two triangles' parts at the lake's level.
        assert!(land.opened.water_triangles >= 2, "{:?}", land.opened);
        assert!(land.world.water_at(10.0, 10.0).is_some());
    }

    /// WORLD.md 14, "Drawn near, drawn far": a solid with a distance of 100 m is drawn
    /// only when the eye is farther than that from it (at 150 m, not at 50), one that is
    /// a collider only is never drawn, one without a distance always is.
    #[test]
    fn a_solid_drawn_only_far_is_drawn_past_its_distance_and_never_near() {
        use gm_land::make;
        let tiles = vec![(
            Tile::flat([0, 0], 8192, 128, 0).unwrap(),
            TileData::default(),
        )];
        // A house at x 4,096 drawn only past 100 m, a shed beside it always, a collider
        // that is never drawn.
        let house = make::block([4096.0, 4096.0], [96.0, 64.0], 0.0, 0.0, 200.0).unwrap();
        let shed = make::block([4600.0, 4096.0], [32.0, 32.0], 0.0, 0.0, 100.0).unwrap();
        let gate = make::block([3600.0, 4096.0], [32.0, 32.0], 0.0, 0.0, 100.0).unwrap();
        // A barn's box drawn only far too, with no model at its foot.
        let barn = make::block([6000.0, 6000.0], [64.0, 64.0], 0.0, 0.0, 150.0).unwrap();
        // The house's model at its foot (a unit off), drawn within 100 m.
        let model = gm_land::file::Instance {
            model: 0,
            at: [4097 * 4, 4096 * 4, 0],
            yaw: 0,
            scale: 1000,
        };
        let dir = std::env::temp_dir().join(format!("gm-client-land-away-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        gm_land::Source {
            side: 8192,
            spacing: 128,
            tiles,
            solids: vec![house, shed, gate, barn],
            beyond_m: vec![100, 0, gm_land::file::NEVER, 100],
            instances: vec![model],
            within_m: vec![100],
            models: vec!["bo_pine".into()],
            places: "{\n\"classname\" \"info_player_start\"\n\"origin\" \"4096 2000 200\"\n}\n"
                .into(),
            ..Default::default()
        }
        .write(&dir)
        .unwrap();
        let land = Land::open(&dir, None, FAR).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let tile = &land.mesh.as_ref().unwrap().tiles[0];
        // The collider is not drawn; the house and the barn are drawn only far, after the
        // shed's indices; the house's model stands at its foot, the barn has none.
        assert_eq!((tile.solids_made, tile.far.len()), (3, 2));
        let (house, barn) = (tile.far[0], tile.far[1]);
        assert_eq!(
            (house.first, house.at),
            (tile.always, [4096.0, 4096.0, 0.0])
        );
        assert_eq!((house.model, barn.model), (Some(0), None));
        assert_eq!(barn.first + barn.count, tile.solid_indices.len() as u32);
        let eye_at = |metres: f64| DVec3::new(4096.0, 4096.0 - metres * 32.0, 56.0);
        // A model drawn to 2.4 km where it stands: 50 m off the house's box is hidden;
        // 150 m off it is drawn, one run with the shed's.
        let drawn = |m: Option<u8>| if m.is_some() { 76_800.0 } else { 0.0 };
        assert_eq!(
            shown_runs(tile.always, &tile.far[..1], eye_at(50.0), drawn),
            [(0, tile.always)]
        );
        assert_eq!(
            shown_runs(tile.always, &tile.far[..1], eye_at(150.0), drawn),
            [(0, barn.first)]
        );
        // The barn, with no model at its foot, is drawn at every distance.
        let barn_at = DVec3::new(6000.0, 6000.0 - 32.0, 56.0);
        assert!(shown_runs(0, &tile.far, barn_at, drawn).contains(&(barn.first, barn.count)));
    }
    /// The solids wear their colours' tiles in the world's own metres (WORLD.md 8): a
    /// wall's picture runs along it a repeat every so many metres and up it, a roof's along
    /// its eaves and up its slope; a face's axes are level across it and up it.
    #[test]
    fn a_solids_faces_wear_their_tiles_in_the_worlds_metres() {
        // Across a wall facing east is north and up is up; up a roof is up its slope; a
        // level face's up is north.
        let (across, up) = face_axes([1.0, 0.0, 0.0]);
        assert!((across - DVec3::Y).length() < 1e-9 && (up - DVec3::Z).length() < 1e-9);
        let (across, up) = face_axes([0.6, 0.0, 0.8]);
        assert!((across - DVec3::Y).length() < 1e-9);
        assert!(up.z > 0.0 && up.x < 0.0 && (up.length() - 1.0).abs() < 1e-9);
        let (across, up) = face_axes([0.0, 0.0, 1.0]);
        assert!((across - DVec3::X).length() < 1e-9 && (up - DVec3::Y).length() < 1e-9);
        // A pack that has the house's tiles: its walls wear plaster at 8 m, its roof tiles
        // at 6 m (the committed table's rows for bo_wall and bo_roof).
        let entry = |name: &str, span| gm_model::worldpack::Entry {
            name: name.into(),
            span,
            average: [128, 128, 128],
            files: [gm_model::worldpack::FileRef::default(); 4],
        };
        let pack = gm_model::worldpack::Pack {
            tiles: vec![entry("plaster_warm", 256), entry("roof_tile", 192)],
            aliases: Vec::new(),
        };
        crate::art::set_pack(Some(&pack.encode()));
        let (dir, land) = small_land("worn");
        let _ = std::fs::remove_dir_all(&dir);
        crate::art::set_pack(None);
        let mesh = land.mesh.as_ref().unwrap();
        let house = &mesh.tiles[0].solids;
        // Its first face is a wall of four corners, the second too.
        for face in [&house[0..4], &house[4..8]] {
            assert!(
                face.iter().all(|v| v.paint[3] != wear::NO_LAYER),
                "{face:?}"
            );
            let span = |a: usize| {
                let (lo, hi) = face.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
                    (lo.min(v.uv[a]), hi.max(v.uv[a]))
                });
                hi - lo
            };
            let (low, high) = face.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
                (lo.min(v.pos[2]), hi.max(v.pos[2]))
            });
            let length = face
                .iter()
                .flat_map(|a| {
                    face.iter()
                        .map(move |b| (a.pos[0] - b.pos[0]).hypot(a.pos[1] - b.pos[1]))
                })
                .fold(0.0, f32::max);
            assert!(
                (span(0) - length / 256.0).abs() < 1e-3,
                "{} {}",
                span(0),
                length
            );
            assert!((span(1) - (high - low) / 256.0).abs() < 1e-3);
            // The whole repeats under the face's least are taken off.
            assert!(
                face.iter()
                    .all(|v| (0.0..1.0).contains(&v.uv[0].min(v.uv[1])))
            );
        }
        // The roof's corners wear the roof's layer, another than the walls'.
        let layers: std::collections::BTreeSet<u8> = house.iter().map(|v| v.paint[3]).collect();
        assert_eq!(layers.len(), 2, "{layers:?}");
    }

    /// WORLD.md 8, the last ring: a tile past the detailed range of the start is meshed at
    /// its coarsest step alone, and a frame draws it at no other.
    #[test]
    fn a_tile_of_the_last_ring_is_meshed_at_its_coarsest_step_alone() {
        let (dir, _) = small_land("ring");
        // The start is the spawn at (512, 512): the west tile within 100 units, the east
        // one 512 off.
        let land = Land::open_ring(&dir, None, 100.0, 4096.0).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mesh = land.mesh.as_ref().unwrap();
        let (west, east) = (&mesh.tiles[0], &mesh.tiles[1]);
        assert!(!west.coarse && east.coarse);
        assert_eq!(west.first, [0, 117, 117 + 45, 117 + 45 + 21]);
        // Eight cells a side at a step of eight: one cell, four corners and the skirts'.
        assert_eq!((east.first, east.ground.len()), ([0; STEPS], 4 + 4 * 2));
    }
}
